//! The phone of a number: it opens what comes, says that it has it, and can write itself.

use std::collections::HashMap;

use async_trait::async_trait;
use whatsapp_rust::futures::FutureExt as _;
use whatsapp_rust::wacore::libsignal::protocol::error::Result;
use whatsapp_rust::wacore::libsignal::protocol::*;
use whatsapp_rust::wacore::proto_helpers::MessageExt as _;
use whatsapp_rust::wacore::types::jid::{JidExt as _, make_sender_key_name_for_jid};

use super::*;

/// What a phone shows of one message.
#[derive(Clone)]
pub struct Shown {
    pub id: String,
    pub chat: String,
    /// The phone number that wrote it.
    pub from: String,
    pub message: wa::Message,
    /// How it was encrypted: `pkmsg`, `msg` or `skmsg`.
    pub sealed: String,
}

pub(super) struct Phone {
    pub off: bool,
    pub shows: Vec<Shown>,
    /// Messages that came and could not be opened.
    pub closed: Vec<String>,
    /// What a linked device of this number has read, so the badge is gone here too.
    pub read: Vec<String>,
    pub sync_key: Vec<u8>,
    /// How often it asked for a message again.
    asked: HashMap<String, u8>,
    keys: Keys,
}

impl Shown {
    pub fn text(&self) -> String {
        let (m, long) = (&self.message, self.message.extended_text_message.as_option());
        m.conversation.clone().or_else(|| long.and_then(|t| t.text.clone())).unwrap_or_default()
    }
}

struct Keys {
    own: IdentityKeyPair,
    signed: SignedPreKeyRecord,
    /// A key for one greeting, handed out when it asks for a message again.
    once: Option<PreKeyRecord>,
    sessions: HashMap<String, SessionRecord>,
    known: HashMap<String, IdentityKey>,
    groups: HashMap<String, SenderKeyRecord>,
}

#[async_trait]
impl SessionStore for Keys {
    async fn load_session(&self, address: &ProtocolAddress) -> Result<Option<SessionRecord>> {
        Ok(self.sessions.get(address.as_str()).cloned())
    }

    async fn store_session(&mut self, address: &ProtocolAddress, record: SessionRecord) -> Result<()> {
        self.sessions.insert(address.as_str().into(), record);
        Ok(())
    }
}

#[async_trait]
impl IdentityKeyStore for Keys {
    async fn get_identity_key_pair(&self) -> Result<IdentityKeyPair> {
        Ok(self.own.clone())
    }

    async fn get_local_registration_id(&self) -> Result<u32> {
        Ok(7)
    }

    async fn save_identity(&mut self, address: &ProtocolAddress, identity: &IdentityKey) -> Result<IdentityChange> {
        let old = self.known.insert(address.as_str().into(), *identity);
        Ok(IdentityChange::from_changed(old.is_some_and(|old| old != *identity)))
    }

    async fn is_trusted_identity(&self, _: &ProtocolAddress, _: &IdentityKey, _: Direction) -> Result<bool> {
        Ok(true)
    }

    async fn get_identity(&self, address: &ProtocolAddress) -> Result<Option<IdentityKey>> {
        Ok(self.known.get(address.as_str()).copied())
    }
}

/// The keys that others greet this phone with.
#[derive(Clone)]
struct Greeted(SignedPreKeyRecord, Option<PreKeyRecord>);

#[async_trait]
impl PreKeyStore for Greeted {
    async fn get_pre_key(&self, _: PreKeyId) -> Result<PreKeyRecord> {
        self.1.clone().ok_or_else(|| SignalProtocolError::InvalidArgument("no such key".into()))
    }

    async fn save_pre_key(&mut self, _: PreKeyId, _: &PreKeyRecord) -> Result<()> {
        Ok(())
    }

    async fn remove_pre_key(&mut self, _: PreKeyId) -> Result<()> {
        Ok(())
    }
}

#[async_trait]
impl SignedPreKeyStore for Greeted {
    async fn get_signed_pre_key(&self, _: SignedPreKeyId) -> Result<SignedPreKeyRecord> {
        Ok(self.0.clone())
    }

    async fn save_signed_pre_key(&mut self, _: SignedPreKeyId, _: &SignedPreKeyRecord) -> Result<()> {
        Ok(())
    }
}

#[async_trait]
impl SenderKeyStore for Keys {
    async fn store_sender_key(&mut self, name: &SenderKeyName, record: SenderKeyRecord) -> Result<()> {
        self.groups.insert(name.cache_key().into(), record);
        Ok(())
    }

    async fn load_sender_key(&self, name: &SenderKeyName) -> Result<Option<SenderKeyRecord>> {
        Ok(self.groups.get(name.cache_key()).cloned())
    }
}

/// Everything is in memory, so nothing here ever waits.
fn at_once<T>(work: impl Future<Output = T>) -> T {
    work.now_or_never().expect("the keys of a phone are in memory")
}

fn unpadded(mut text: Vec<u8>) -> wa::Message {
    let padding = usize::from(*text.last().unwrap());
    text.truncate(text.len() - padding);
    wa::Message::decode_from_slice(&text).unwrap()
}

impl Phone {
    /// The phone and what others need to write to it.
    pub fn new(account: &KeyPair) -> (Self, Device) {
        let pair = KeyPair::generate(&mut rand::rng());
        let signature =
            account.private_key.calculate_signature(&pair.public_key.serialize(), &mut rand::rng()).unwrap();
        let signed = SignedPreKeyRecord::new(SignedPreKeyId(1), Timestamp::from_epoch_millis(0), &pair, &signature);
        let own = IdentityKeyPair::new(IdentityKey::new(account.public_key), account.private_key.clone());
        let keys = Keys {
            own,
            signed: signed.unwrap(),
            once: None,
            sessions: HashMap::new(),
            known: HashMap::new(),
            groups: HashMap::new(),
        };
        let device = Device {
            registration: vec![0, 0, 0, 7],
            identity: account.public_key.public_key_bytes().to_vec(),
            signed: [vec![0, 0, 1], pair.public_key.public_key_bytes().to_vec(), signature.to_vec()],
            keys: VecDeque::new(),
            proof: None,
            key_index: 0,
            line: None,
            queue: VecDeque::new(),
            met: true,
        };
        let phone = Self {
            off: false,
            shows: Vec::new(),
            closed: Vec::new(),
            read: Vec::new(),
            sync_key: vec![9; 32],
            asked: HashMap::new(),
            keys,
        };
        (phone, device)
    }

    fn open(&mut self, from: &Jid, group: &Jid, sealed: &Node) -> Result<wa::Message> {
        let (body, address) = (bytes(Some(sealed)), from.to_protocol_address());
        let message = match attr(sealed, "type").as_str() {
            "skmsg" => {
                let name = make_sender_key_name_for_jid(group, from);
                return Ok(unpadded(at_once(group_decrypt(&body, &mut self.keys, &name))?));
            }
            "pkmsg" => CiphertextMessage::PreKeySignalMessage(PreKeySignalMessage::try_from(body.as_slice())?),
            _ => CiphertextMessage::SignalMessage(SignalMessage::try_from(body.as_slice())?),
        };
        let mut keys = Greeted(self.keys.signed.clone(), self.keys.once.clone());
        let signed = keys.clone();
        let (mut sessions, mut rng) = (std::mem::take(&mut self.keys.sessions), rand::rng());
        // One store plays both parts, so the sessions are lent to a second one for the time of this call.
        let mut lent = Lent(&mut sessions);
        let opened = at_once(message_decrypt(
            &message,
            &address,
            &mut lent,
            &mut self.keys,
            &mut keys,
            &signed,
            &mut rng,
            UsePQRatchet::No,
        ));
        self.keys.sessions = sessions;
        let message = unpadded(opened?.plaintext);
        if let Some(key) = message.sender_key_distribution_message.as_option() {
            let name = make_sender_key_name_for_jid(group, from);
            let key = key.axolotl_sender_key_distribution_message.as_deref().unwrap_or_default();
            let key = SenderKeyDistributionMessage::try_from(key)?;
            at_once(process_sender_key_distribution_message(&name, &key, &mut self.keys))?;
        }
        Ok(message)
    }

    /// Encrypts for one device, and greets it first when the two have not met.
    fn seal(&mut self, to: &Jid, bundle: impl FnOnce() -> PreKeyBundle, message: &wa::Message) -> Node {
        let address = to.to_protocol_address();
        let mut sessions = std::mem::take(&mut self.keys.sessions);
        let mut lent = Lent(&mut sessions);
        if !lent.0.contains_key(address.as_str()) {
            let mut rng = rand::rng();
            at_once(process_prekey_bundle(&address, &mut lent, &mut self.keys, &bundle(), &mut rng, UsePQRatchet::No))
                .unwrap();
        }
        let text = MessageUtils::encode_and_pad(message);
        let sealed = at_once(message_encrypt(&text, &address, &mut lent, &mut self.keys)).unwrap();
        self.keys.sessions = sessions;
        let kind = if matches!(sealed, CiphertextMessage::PreKeySignalMessage(_)) { "pkmsg" } else { "msg" };
        NodeBuilder::new("enc").attr("v", "2").attr("type", kind).bytes(sealed.serialize().to_vec()).build()
    }

    /// Asks for a message again, with a new key to greet it with. A phone gives up after five times.
    fn asks_again(&mut self, id: &str, told: NodeBuilder, device: &Device) -> Option<Node> {
        let count = self.asked.entry(id.to_owned()).or_default();
        *count += 1;
        if *count > 5 {
            return None;
        }
        let pair = KeyPair::generate(&mut rand::rng());
        let number = 100 + u32::from(*count);
        self.keys.once = Some(PreKeyRecord::new(PreKeyId(number), &pair));
        let part = |tag: &'static str, bytes: &[u8]| NodeBuilder::new(tag).bytes(bytes.to_vec()).build();
        let [signed, value, signature] = &device.signed;
        let once = [part("id", &number.to_be_bytes()[1..]), part("value", pair.public_key.public_key_bytes())];
        let signed = [part("id", signed), part("value", value), part("signature", signature)];
        let keys = [
            part("type", &[5]),
            part("identity", &device.identity),
            NodeBuilder::new("key").children(once).build(),
            NodeBuilder::new("skey").children(signed).build(),
        ];
        let again = NodeBuilder::new("retry").attr("v", "1").attr("id", id).attr("t", now());
        let children = [
            again.attr("count", count.to_string()).build(),
            part("registration", &device.registration),
            NodeBuilder::new("keys").children(keys).build(),
        ];
        Some(told.attr("type", "retry").children(children).build())
    }

    /// The key of this phone for a group, and one message under it.
    fn seal_group(&mut self, group: &Jid, own: &Jid, message: &wa::Message) -> (wa::Message, Node) {
        let (name, mut rng) = (make_sender_key_name_for_jid(group, own), rand::rng());
        let key = at_once(create_sender_key_distribution_message(&name, &mut self.keys, &mut rng)).unwrap();
        let text = MessageUtils::encode_and_pad(message);
        let sealed = at_once(group_encrypt(&mut self.keys, &name, &text, &mut rng)).unwrap();
        let mut told = wa::message::SenderKeyDistributionMessage::default();
        told.group_id = Some(group.to_string());
        told.axolotl_sender_key_distribution_message = Some(key.serialized().to_vec());
        let mut greeting = wa::Message::default();
        greeting.sender_key_distribution_message = told.into();
        let node = NodeBuilder::new("enc").attr("v", "2").attr("type", "skmsg").bytes(sealed.serialized().to_vec());
        (greeting, node.build())
    }
}

/// What an iPhone takes in and does not show, without a word to anybody. Seen on one in December 2026.
fn hides(message: &wa::Message, node: &Node) -> bool {
    use wa::message::interactive_message::InteractiveMessage::NativeFlowMessage;
    let biz = |tag: &str| node.get_optional_child("biz").and_then(|b| b.get_optional_child(tag));
    // A file with its words may stand around the buttons, and then the plain copy button shows.
    if message.get_base_message().list_message.is_set() {
        return biz("list").is_none_or(|l| attr(l, "type") != "product_list");
    }
    let Some(asked) = message.get_base_message().interactive_message.as_option() else { return false };
    let Some(NativeFlowMessage(flow)) = &asked.interactive_message else { return biz("interactive").is_none() };
    let named = |name: &str| flow.buttons.iter().any(|b| b.name.as_deref() == Some(name));
    let payment = named("payment_info") || named("review_and_pay") || named("review_order");
    let bare = message.document_with_caption_message.is_unset();
    named("single_select") || (named("cta_copy") && bare) || (biz("interactive").is_none() && !payment)
}

struct Lent<'a>(&'a mut HashMap<String, SessionRecord>);

#[async_trait]
impl SessionStore for Lent<'_> {
    async fn load_session(&self, address: &ProtocolAddress) -> Result<Option<SessionRecord>> {
        Ok(self.0.get(address.as_str()).cloned())
    }

    async fn store_session(&mut self, address: &ProtocolAddress, record: SessionRecord) -> Result<()> {
        self.0.insert(address.as_str().into(), record);
        Ok(())
    }
}

impl Device {
    fn greeting(&mut self, id: u16) -> PreKeyBundle {
        let number = |b: &[u8]| b.iter().fold(0u32, |n, b| n << 8 | u32::from(*b));
        let key = |b: &[u8]| PublicKey::from_djb_public_key_bytes(b).unwrap();
        let once = self.keys.pop_front().map(|(id, value)| (PreKeyId(number(&id)), key(&value)));
        let [signed, value, signature] = &self.signed;
        PreKeyBundle::new(
            number(&self.registration),
            DeviceId::from(u32::from(id)),
            once,
            SignedPreKeyId(number(signed)),
            key(value),
            signature.clone(),
            IdentityKey::new(key(&self.identity)),
        )
        .unwrap()
    }
}

impl World {
    /// One stanza of a phone for these devices, each with its own encryption.
    fn sealed_for(&mut self, phone: &str, whom: &[(String, u16)], what: impl Fn(&str) -> wa::Message) -> Vec<Node> {
        let mut own = self.people.get_mut(phone).unwrap().device0.take().unwrap();
        let mut nodes = Vec::new();
        for (number, id) in whom {
            let to = self.people[number].hidden(*id);
            let device = self.device(number, *id).unwrap();
            let sealed = own.seal(&to, || device.greeting(*id), &what(number));
            nodes.push(NodeBuilder::new("to").attr("jid", to).children([sealed]).build());
        }
        self.people.get_mut(phone).unwrap().device0 = Some(own);
        nodes
    }

    fn devices_of(&self, numbers: &[String], but: (&str, u16)) -> Vec<(String, u16)> {
        let all = numbers.iter().flat_map(|n| self.people[n].devices.keys().map(|id| (n.clone(), *id)));
        all.filter(|(n, id)| (n.as_str(), *id) != but).collect()
    }
}

impl Realm {
    pub fn power(&self, phone: &str, on: bool) {
        let mut world = self.world.lock();
        world.people.get_mut(phone).unwrap().device0.as_mut().unwrap().off = !on;
        self.phones(&mut world);
    }

    /// What the phone of this number shows, oldest first.
    pub fn shows(&self, phone: &str) -> Vec<Shown> {
        self.world.lock().people[phone].device0.as_ref().unwrap().shows.clone()
    }

    /// The messages that this phone could not open.
    pub fn closed(&self, phone: &str) -> Vec<String> {
        self.world.lock().people[phone].device0.as_ref().unwrap().closed.clone()
    }

    /// The messages that count as read on this phone, because a linked device read them.
    pub fn read(&self, phone: &str) -> Vec<String> {
        self.world.lock().people[phone].device0.as_ref().unwrap().read.clone()
    }

    /// The next message for the linked devices of this number is damaged on the way. Its phone still gets it whole.
    pub fn damages_next(&self, phone: &str) {
        self.world.lock().people.get_mut(phone).unwrap().damaged = true;
    }

    /// The phone loses the keys it had with others, as after a repair or a backup that was put back.
    pub fn forgets(&self, phone: &str) {
        let mut world = self.world.lock();
        let keys = &mut world.people.get_mut(phone).unwrap().device0.as_mut().unwrap().keys;
        keys.sessions.clear();
        keys.groups.clear();
    }

    /// Somebody looks at a message on this phone.
    pub fn looks_at(&self, phone: &str, id: &str) {
        let mut world = self.world.lock();
        let shown = world.people[phone].device0.as_ref().unwrap().shows.iter().find(|s| s.id == id).unwrap().clone();
        let told = NodeBuilder::new("receipt").attr("id", id).attr("type", "read");
        let writer = world.people[&shown.from].hidden(0);
        let many = shown.chat.ends_with("@g.us") || shown.chat.ends_with("@broadcast");
        let told =
            if many { told.attr("to", jid(&shown.chat)).attr("participant", writer) } else { told.attr("to", writer) };
        self.receipt(&mut world, phone, 0, &told.build());
    }

    /// One phone that asks for the same message over and over.
    pub fn nags(&self, phone: &str, to: &str, id: &str, times: usize) {
        let mut world = self.world.lock();
        let to = world.people[to].hidden(1);
        let mut own = world.people.get_mut(phone).unwrap().device0.take().unwrap();
        for _ in 0..times {
            own.asked.remove(id);
            let told = NodeBuilder::new("receipt").attr("id", id).attr("to", to.clone());
            let told = own.asks_again(id, told, &world.people[phone].devices[&0]).unwrap();
            self.receipt(&mut world, phone, 0, &told);
        }
        world.people.get_mut(phone).unwrap().device0 = Some(own);
    }

    /// Somebody types a message on the phone. Gives its id.
    pub fn types(&self, phone: &str, to: &str, message: &wa::Message) -> String {
        let (mut world, id) = (self.world.lock(), format!("PHONE{}", self.id().replace('-', "")));
        let to = jid(to);
        let mut node = NodeBuilder::new("message").attr("id", id.clone()).attr("type", "text");
        if world.groups.contains_key(&to.to_string()) {
            let members: Vec<String> = world.groups[&to.to_string()].members.keys().cloned().collect();
            let whom = world.devices_of(&members, (phone, 0));
            let own = world.people[phone].hidden(0);
            let (greeting, sealed) =
                world.people.get_mut(phone).unwrap().device0.as_mut().unwrap().seal_group(&to, &own, message);
            let list = world.sealed_for(phone, &whom, |_| greeting.clone());
            let list = NodeBuilder::new("participants").children(list).build();
            node = node.attr("to", to).attr("addressing_mode", "lid").children([list, sealed]);
        } else {
            let other = world.number(&to).expect("nobody has this number");
            let to = world.people[&other].hidden(0);
            let whom = world.devices_of(&[other.clone(), phone.to_owned()], (phone, 0));
            let mut copy = wa::message::DeviceSentMessage::default();
            copy.destination_jid = Some(to.to_string());
            copy.message = message.clone().into();
            let mut own = wa::Message::default();
            own.device_sent_message = copy.into();
            let list =
                world.sealed_for(phone, &whom, |number| if number == phone { own.clone() } else { message.clone() });
            node = node.attr("to", to).children([NodeBuilder::new("participants").children(list).build()]);
        }
        self.message(&mut world, phone, 0, &node.build());
        self.phones(&mut world);
        id
    }

    /// Gives a linked device the message that it could not open itself.
    fn hands_over(
        &self,
        world: &mut World,
        phone: &str,
        to: u16,
        asked: &str,
        key: wa::MessageKey,
        message: wa::Message,
    ) {
        use wa::message::peer_data_operation_request_response_message as answer;
        let mut whole = wa::WebMessageInfo::default();
        (whole.key, whole.message) = (key.into(), message.into());
        whole.message_timestamp = now().parse().ok();
        let mut found = answer::peer_data_operation_result::PlaceholderMessageResendResponse::default();
        found.web_message_info_bytes = Some(whole.encode_to_vec());
        let mut result = answer::PeerDataOperationResult::default();
        result.placeholder_message_resend_response = found.into();
        let mut told = wa::message::PeerDataOperationRequestResponseMessage::default();
        told.peer_data_operation_request_type =
            Some(wa::message::PeerDataOperationRequestType::PLACEHOLDER_MESSAGE_RESEND);
        told.stanza_id = Some(asked.into());
        told.peer_data_operation_result = vec![result];
        let mut protocol = wa::message::ProtocolMessage::default();
        protocol.r#type = Some(wa::message::protocol_message::Type::PEER_DATA_OPERATION_REQUEST_RESPONSE_MESSAGE);
        protocol.peer_data_operation_request_response_message = told.into();
        self.tells_own(world, phone, to, protocol);
    }

    /// Hands a new device the key for what the devices of one number share: names, pins, archived chats.
    pub(super) fn share_key(&self, world: &mut World, phone: &str, device: u16) {
        use wa::message::{AppStateSyncKey, AppStateSyncKeyData, AppStateSyncKeyId, AppStateSyncKeyShare};
        let mut data = AppStateSyncKeyData::default();
        data.key_data = Some(world.people[phone].device0.as_ref().unwrap().sync_key.clone());
        data.timestamp = Some(1);
        data.fingerprint = wa::message::AppStateSyncKeyFingerprint::default().into();
        let mut id = AppStateSyncKeyId::default();
        id.key_id = Some(vec![0, 0, 0, 0, 0, 1]);
        let mut key = AppStateSyncKey::default();
        (key.key_id, key.key_data) = (id.into(), data.into());
        let mut share = AppStateSyncKeyShare::default();
        share.keys = vec![key];
        let mut told = wa::message::ProtocolMessage::default();
        told.r#type = Some(wa::message::protocol_message::Type::APP_STATE_SYNC_KEY_SHARE);
        told.app_state_sync_key_share = share.into();
        self.tells_own(world, phone, device, told);
    }

    /// From the phone to one of its own linked devices.
    fn tells_own(&self, world: &mut World, phone: &str, device: u16, what: wa::message::ProtocolMessage) {
        let mut message = wa::Message::default();
        message.protocol_message = what.into();
        let sealed = world.sealed_for(phone, &[(phone.to_owned(), device)], |_| message.clone());
        let sealed = sealed[0].children().unwrap().to_vec();
        let person = &world.people[phone];
        let node = NodeBuilder::new("message").attr("id", self.id()).attr("type", "protocol").attr("category", "peer");
        let node = node.attr("from", person.hidden(0)).attr("t", now()).children(sealed).build();
        world.give(phone, device, node);
    }

    /// Every phone that is on opens what came, and tells the sender that it is there.
    pub(super) fn phones(&self, world: &mut World) {
        let numbers: Vec<String> = world.people.keys().cloned().collect();
        for number in numbers {
            let person = world.people.get_mut(&number).unwrap();
            if person.device0.as_ref().unwrap().off {
                continue;
            }
            let waiting = std::mem::take(&mut person.devices.get_mut(&0).unwrap().queue);
            for node in waiting {
                let own = world.number(&jid(&attr(&node, "from"))).is_some_and(|n| n == number);
                match &*node.tag {
                    "message" => self.phone_opens(world, &number, &node),
                    "receipt" if own && attr(&node, "type") == "read" => {
                        let more = node.get_optional_child("list");
                        let more = more.into_iter().flat_map(|l| l.get_children_by_tag("item")).map(|i| attr(i, "id"));
                        let read = [attr(&node, "id")].into_iter().chain(more);
                        world.people.get_mut(&number).unwrap().device0.as_mut().unwrap().read.extend(read);
                    }
                    _ => {}
                }
            }
        }
    }

    fn phone_opens(&self, world: &mut World, number: &str, node: &Node) {
        let (chat, id) = (jid(&attr(node, "from")), attr(node, "id"));
        let many = node.attrs.get("participant").is_some();
        let writer = if many { jid(&attr(node, "participant")) } else { chat.clone() };
        let Some(from) = world.number(&writer) else { return };
        let address = world.people[&from].hidden(writer.device);
        let told = || {
            let told = NodeBuilder::new("receipt").attr("id", id.clone()).attr("to", chat.clone());
            if many { told.attr("participant", writer.clone()) } else { told }
        };
        let mut phone = world.people.get_mut(number).unwrap().device0.take().unwrap();
        let (mut again, mut wanted) = (None, None);
        for sealed in node.get_children_by_tag("enc") {
            match phone.open(&address, &chat, sealed) {
                Ok(message) => {
                    if let Some(asked) = message.protocol_message.as_option().filter(|_| from == number)
                        && let Some(asked) = asked.peer_data_operation_request_message.as_option()
                    {
                        wanted = asked.placeholder_message_resend_request.first().and_then(|a| {
                            let key = a.message_key.as_option()?.clone();
                            let found = phone.shows.iter().find(|s| Some(&s.id) == key.id.as_ref())?;
                            Some((key, found.message.clone()))
                        });
                        continue;
                    }
                    let mut only_key = message.clone();
                    only_key.sender_key_distribution_message = Default::default();
                    only_key.message_context_info = Default::default();
                    if message.sender_key_distribution_message.is_set() && only_key == wa::Message::default() {
                        continue;
                    }
                    let copy = message.device_sent_message.as_option();
                    let place = copy.and_then(|c| c.destination_jid.clone());
                    let shown = Shown {
                        id: id.clone(),
                        chat: place.unwrap_or_else(|| chat.to_non_ad().to_string()),
                        from: from.clone(),
                        message: copy.map_or(message.clone(), |c| c.message.as_option().cloned().unwrap_or_default()),
                        sealed: attr(sealed, "type"),
                    };
                    if hides(&shown.message, node) {
                        phone.closed.push(format!("{id}: hidden, as on an iPhone"));
                        continue;
                    }
                    phone.shows.push(shown);
                }
                Err(e) => {
                    phone.closed.push(format!("{id}: {e}"));
                    again = phone.asks_again(&id, told(), &world.people[number].devices[&0]);
                }
            }
        }
        world.people.get_mut(number).unwrap().device0 = Some(phone);
        if let Some((key, message)) = wanted {
            self.hands_over(world, number, writer.device, &id, key, message);
        }
        if let Some(again) = again {
            self.receipt(world, number, 0, &again);
        } else if attr(node, "category") != "peer" && from != number {
            self.receipt(world, number, 0, &told().build());
        }
    }
}
