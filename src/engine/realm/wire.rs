//! One connection: the encrypted handshake, then stanzas both ways.

use std::sync::Arc;

use async_trait::async_trait;
use parking_lot::Mutex;
use whatsapp_rust::async_channel::{Receiver, Sender, unbounded};
use whatsapp_rust::bytes::{Bytes, BytesMut};
use whatsapp_rust::protobuf::Message;
use whatsapp_rust::transport::{Transport, TransportError, TransportEvent, TransportFactory};
use whatsapp_rust::wacore::framing;
use whatsapp_rust::wacore::handshake::{NoiseCipher, NoiseHandshake};
use whatsapp_rust::wacore::libsignal::protocol::KeyPair;
use whatsapp_rust::wacore_binary::consts::{NOISE_PATTERN_XX, WA_CONN_HEADER};
use whatsapp_rust::wacore_binary::{Node, marshal, util};
use whatsapp_rust::waproto::whatsapp::{self as wa, cert_chain::noise_certificate};
use whatsapp_rust::waproto::{codec, protobuf::MessageField};

use super::{Device, Realm};

pub struct Wire {
    realm: Arc<Realm>,
    line: Mutex<Line>,
    to_client: Sender<TransportEvent>,
    /// The number and the device at the other end, once it is known.
    who: Mutex<Option<(String, u16)>>,
    /// What a device told about itself when it asked to be linked.
    asked: Mutex<Option<wa::client_payload::DevicePairingRegistrationData>>,
}

enum Line {
    Hello,
    Finish { noise: Box<NoiseHandshake>, ephemeral: KeyPair },
    Open { read: NoiseCipher, write: NoiseCipher, received: u32, sent: u32 },
    Closed,
}

#[async_trait]
impl TransportFactory for Realm {
    async fn create_transport(&self) -> Result<(Arc<dyn Transport>, Receiver<TransportEvent>), TransportError> {
        let (to_client, events) = unbounded();
        to_client.try_send(TransportEvent::Connected)?;
        let realm = self.me.upgrade().ok_or("the stand-in is gone")?;
        let wire =
            Wire { realm, line: Mutex::new(Line::Hello), to_client, who: Mutex::default(), asked: Mutex::default() };
        Ok((Arc::new(Handle(Arc::new(wire))), events))
    }
}

/// What the client holds. The stand-in keeps the wire itself, so that it can speak first.
struct Handle(Arc<Wire>);

#[async_trait]
impl Transport for Handle {
    async fn send(&self, data: Bytes) -> Result<(), TransportError> {
        let mut rest = &data[..];
        if matches!(*self.0.line.lock(), Line::Hello) {
            rest = rest.strip_prefix(&WA_CONN_HEADER).ok_or("no greeting")?;
        }
        while let [a, b, c, after @ ..] = rest {
            let length = usize::from(*a) << 16 | usize::from(*b) << 8 | usize::from(*c);
            let (frame, next) = after.split_at_checked(length).ok_or("half a frame")?;
            self.0.frame(frame)?;
            rest = next;
        }
        Ok(())
    }

    async fn disconnect(&self) {
        self.0.close();
    }
}

impl Wire {
    pub fn who(&self) -> Option<(String, u16)> {
        self.who.lock().clone()
    }

    pub fn becomes(&self, phone: &str, device: u16) {
        *self.who.lock() = Some((phone.to_owned(), device));
    }

    pub fn close(&self) {
        *self.line.lock() = Line::Closed;
        self.to_client.close();
    }

    pub fn say(&self, node: &Node) {
        let mut line = self.line.lock();
        if let Line::Open { write, sent, .. } = &mut *line {
            let sealed = write.encrypt_with_counter(*sent, &marshal::marshal(node).unwrap()).unwrap();
            *sent += 1;
            let frame = framing::encode_frame(&sealed, None).unwrap();
            let _ = self.to_client.try_send(TransportEvent::DataReceived(frame.into()));
        }
    }

    /// The keys that a new device handed in with its wish to be linked.
    pub fn registered(&self) -> Device {
        let asked = self.asked.lock().take().expect("this connection did not ask to be linked");
        let part = |bytes: Option<_>| bytes.map(|b: Vec<u8>| b).unwrap_or_default();
        Device {
            registration: part(asked.e_regid),
            identity: part(asked.e_ident),
            signed: [part(asked.e_skey_id), part(asked.e_skey_val), part(asked.e_skey_sig)],
            keys: Default::default(),
            proof: None,
            key_index: 0,
            line: None,
            queue: Default::default(),
            met: false,
        }
    }

    fn frame(self: &Arc<Self>, body: &[u8]) -> Result<(), TransportError> {
        let mut line = self.line.lock();
        match std::mem::replace(&mut *line, Line::Closed) {
            Line::Hello => {
                let hello = codec::handshake_message_decode(body)?.client_hello.into_option().ok_or("no hello")?;
                let peer = hello.ephemeral.ok_or("no key")?;
                let (own, ephemeral) = (KeyPair::generate(&mut rand::rng()), KeyPair::generate(&mut rand::rng()));
                let shown = ephemeral.public_key.public_key_bytes();
                let mut noise = NoiseHandshake::new(NOISE_PATTERN_XX, &WA_CONN_HEADER)?;
                noise.authenticate(&peer);
                noise.authenticate(shown);
                noise.mix_shared_secret(ephemeral.private_key.serialize().as_ref(), &peer)?;
                let mut said = wa::handshake_message::ServerHello::default();
                said.ephemeral = Some(shown.to_vec());
                said.r#static = Some(noise.encrypt(own.public_key.public_key_bytes())?);
                noise.mix_shared_secret(own.private_key.serialize().as_ref(), &peer)?;
                said.payload = Some(noise.encrypt(&certificate(own.public_key.public_key_bytes()))?);
                let mut answer = wa::HandshakeMessage::default();
                answer.server_hello = said.into();
                let frame = framing::encode_frame(&codec::handshake_message_to_vec(&answer), None)?;
                *line = Line::Finish { noise: Box::new(noise), ephemeral };
                self.to_client.try_send(TransportEvent::DataReceived(frame.into()))?;
            }
            Line::Finish { mut noise, ephemeral } => {
                let finish = codec::handshake_message_decode(body)?.client_finish.into_option().ok_or("no finish")?;
                let peer = noise.decrypt(&finish.r#static.ok_or("no key")?)?;
                noise.mix_shared_secret(ephemeral.private_key.serialize().as_ref(), &peer)?;
                let payload = codec::client_payload_decode(&noise.decrypt(&finish.payload.ok_or("no payload")?)?)?;
                let (read, write) = noise.finish()?;
                *line = Line::Open { read, write, received: 0, sent: 0 };
                drop(line);
                if let Some(asked) = payload.device_pairing_data.into_option() {
                    *self.asked.lock() = Some(asked);
                    self.realm.ask_to_link(self);
                } else {
                    let phone = payload.username.ok_or("no number")?.to_string();
                    let device = u16::try_from(payload.device.unwrap_or_default())?;
                    self.becomes(&phone, device);
                    self.realm.log_in(self, &phone, device);
                }
            }
            Line::Open { read, write, received, sent } => {
                let mut plain = BytesMut::from(body);
                read.decrypt_in_place_with_counter(received, &mut plain)?;
                *line = Line::Open { read, write, received: received + 1, sent };
                drop(line);
                let plain = util::unpack_bytes(plain)?;
                self.realm.hear(self, marshal::unmarshal_ref(&plain)?.to_owned());
            }
            Line::Closed => return Err("the connection is closed".into()),
        }
        Ok(())
    }
}

/// The tests tell the engine not to check who signed this. Everything else about it has to be right.
fn certificate(key: &[u8]) -> Vec<u8> {
    let one = |serial, issuer, key: &[u8]| {
        let mut details = noise_certificate::Details::default();
        details.serial = Some(serial);
        details.issuer_serial = Some(issuer);
        details.key = Some(key.to_vec());
        details.not_before = Some(1_700_000_000);
        details.not_after = Some(4_000_000_000);
        let mut signed = wa::cert_chain::NoiseCertificate::default();
        signed.details = Some(details.encode_to_vec());
        signed.signature = Some(vec![0; 64]);
        MessageField::some(signed)
    };
    let mut chain = wa::CertChain::default();
    chain.leaf = one(2, 1, key);
    chain.intermediate = one(1, 0, &[0xCC; 32]);
    chain.encode_to_vec()
}
