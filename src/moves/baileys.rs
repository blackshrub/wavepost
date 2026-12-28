//! The keys as Baileys keeps them: one JSON for the linked device and one for every other key. Evolution API, OpenWA
//! and WAHA are built on it.
//!
//! Only the form changes here, see `signal.rs`. Baileys keeps the seed of a message key and derives the rest when it
//! needs it, so that one step happens here.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use sha2::Sha256;

use super::signal::Message;
use crate::engine::moved::{Keys, Peer, Signed, SyncKey};

/// What the sending side of a conversation needs to know about this device.
struct Own {
    identity: Vec<u8>,
    registration: u32,
}

#[derive(Deserialize)]
struct Record {
    #[serde(rename = "_sessions")]
    sessions: HashMap<String, Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    registration_id: Option<u32>,
    current_ratchet: Value,
    index_info: Value,
    #[serde(rename = "_chains")]
    chains: Ordered,
    pending_pre_key: Option<Value>,
}

/// The parts of an object in the order they were written. The newest chain comes last.
struct Ordered(Vec<(String, Value)>);

impl<'de> Deserialize<'de> for Ordered {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Parts;
        impl<'de> Visitor<'de> for Parts {
            type Value = Ordered;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Ordered, A::Error> {
                let mut parts = Vec::new();
                while let Some(part) = map.next_entry()? {
                    parts.push(part);
                }
                Ok(Ordered(parts))
            }
        }
        from.deserialize_map(Parts)
    }
}

/// The files of one linked number, each with its name but without `.json`.
pub(super) fn files(folder: &Path) -> Result<HashMap<String, String>> {
    let mut found = HashMap::new();
    for file in std::fs::read_dir(folder).with_context(|| format!("read {}", folder.display()))? {
        let path = file?.path();
        if let Some(name) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".json")) {
            let text = std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
            found.insert(name.to_owned(), text);
        }
    }
    Ok(found)
}

/// JSON that may stand in a string once more, as Evolution API writes it into its database.
pub(super) fn opened(text: &str) -> Result<Value> {
    let mut value: Value = serde_json::from_str(text)?;
    while let Value::String(inner) = &value {
        value = serde_json::from_str(inner)?;
    }
    Ok(value)
}

/// Bytes in every form Baileys has written them: base64, `{"type": "Buffer", "data": …}`, a list, or numbered parts.
fn bytes(from: &Value) -> Option<Vec<u8>> {
    let small = |n: &Value| n.as_u64().and_then(|n| u8::try_from(n).ok());
    let found: Option<Vec<u8>> = match from {
        Value::String(text) => STANDARD.decode(text).ok(),
        Value::Array(list) => list.iter().map(small).collect(),
        Value::Object(parts) => match parts.get("data") {
            Some(data) => bytes(data),
            None => (0..parts.len()).map(|i| parts.get(&i.to_string()).and_then(small)).collect(),
        },
        _ => None,
    };
    found.filter(|bytes| !bytes.is_empty())
}

fn need(from: &Value, what: &str) -> Result<Vec<u8>> {
    bytes(from).with_context(|| format!("the {what} is missing"))
}

fn private(from: &Value, what: &str) -> Result<[u8; 32]> {
    need(from, what)?.try_into().ok().with_context(|| format!("the {what} has another length than 32 bytes"))
}

/// A public key with the byte in front that names its kind. Baileys leaves it out in some places.
fn public(mut key: Vec<u8>) -> Vec<u8> {
    if key.len() == 32 {
        key.insert(0, 5);
    }
    key
}

/// A number that may be written as text, the way large ones are.
fn number(from: &Value) -> Option<i64> {
    from.as_i64().or_else(|| from.as_str()?.parse().ok())
}

fn small(from: &Value) -> u32 {
    number(from).and_then(|n| u32::try_from(n).ok()).unwrap_or_default()
}

/// The cipher key, the MAC key and the start value of one message, in this order.
fn message_key(seed: &[u8]) -> Vec<u8> {
    let sign = |key: &[u8], parts: [&[u8]; 3]| {
        let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
        parts.iter().for_each(|part| mac.update(part));
        mac.finalize().into_bytes()
    };
    let root = sign(&[0; 32], [seed, &[], &[]]);
    let mut all = Vec::with_capacity(96);
    for n in 1..=3 {
        let last = all.len().saturating_sub(32);
        let part = sign(&root, [&all[last..], b"WhisperMessageKeys", &[n]]);
        all.extend_from_slice(&part);
    }
    all.truncate(80);
    all
}

fn state(from: &Entry, own: &Own) -> Result<Message> {
    let pair = &from.current_ratchet["ephemeralKeyPair"];
    let ours = public(need(&pair["pubKey"], "own ratchet key")?);
    let (mut sending, mut receiving) = (None, Vec::new());
    for (name, chain) in &from.chains.0 {
        let key = public(STANDARD.decode(name).context("the name of a chain is not base64")?);
        // It counts from the last message, and everybody else from the next one.
        let next = u32::try_from(number(&chain["chainKey"]["counter"]).unwrap_or(-1) + 1)?;
        let seed = bytes(&chain["chainKey"]["key"]);
        if chain["chainType"] == 1 {
            if key == ours {
                let seed = seed.context("the sending chain has no key")?;
                let to = Message::default().bytes(1, &key).bytes(2, &need(&pair["privKey"], "own ratchet key")?);
                sending = Some(to.bytes(3, &Message::default().number(1, next).bytes(2, &seed).0));
            }
            continue;
        }
        // A chain that ended keeps only the keys of late messages. Nothing opens with the empty key in its place.
        let seed = seed.unwrap_or_else(|| vec![0; 32]);
        let mut to = Message::default().bytes(1, &key).bytes(3, &Message::default().number(1, next).bytes(2, &seed).0);
        for (at, seed) in chain["messageKeys"].as_object().into_iter().flatten() {
            let all = message_key(&need(seed, "key of a late message")?);
            let one = Message::default().number(1, at.parse()?).bytes(2, &all[..32]).bytes(3, &all[32..64]);
            to = to.bytes(4, &one.bytes(4, &all[64..]).0);
        }
        receiving.push(to);
    }
    let sending = sending.context("there is no sending chain")?;
    let mut to = Message::default()
        .number(1, 3)
        .bytes(2, &own.identity)
        .bytes(3, &public(need(&from.index_info["remoteIdentityKey"], "identity key of the other side")?))
        .bytes(4, &need(&from.current_ratchet["rootKey"], "root key")?)
        .number(5, small(&from.current_ratchet["previousCounter"]))
        .bytes(6, &sending.0);
    for chain in &receiving[receiving.len().saturating_sub(5)..] {
        to = to.bytes(7, &chain.0);
    }
    if let Some(pending) = from.pending_pre_key.as_ref().filter(|p| !p.is_null()) {
        let mut one = Message::default();
        if let Some(id) = number(&pending["preKeyId"]) {
            one = one.number(1, u32::try_from(id)?);
        }
        let base = public(need(&pending["baseKey"], "first key of the conversation")?);
        to = to.bytes(9, &one.bytes(2, &base).number(3, small(&pending["signedKeyId"])).0);
    }
    let base = public(need(&from.index_info["baseKey"], "first key of the conversation")?);
    Ok(to.number(10, from.registration_id.unwrap_or_default()).number(11, own.registration).bytes(13, &base))
}

/// The keys of one conversation, and the identity of the other side.
fn session(record: &str, own: &Own) -> Result<(Vec<u8>, Vec<u8>)> {
    let from: Record = serde_json::from_str(record).context("read the keys of a conversation")?;
    let mut all: Vec<Entry> = from.sessions.into_values().collect();
    let open = |entry: &Entry| entry.index_info["closed"].as_i64() == Some(-1);
    all.sort_by_key(|entry| (!open(entry), Reverse(entry.index_info["used"].as_i64())));
    let first = all.first().context("there are no keys in it")?;
    let identity = public(need(&first.index_info["remoteIdentityKey"], "identity key of the other side")?);
    let mut to = Message::default();
    for (at, entry) in all.iter().enumerate() {
        match state(entry, own) {
            Ok(one) => to = to.bytes(if at == 0 && open(entry) { 1 } else { 2 }, &one.0),
            // An earlier session only opens late messages. The one in use must be whole.
            Err(e) if at == 0 => return Err(e),
            Err(_) => {}
        }
    }
    Ok((to.0, identity[1..].to_vec()))
}

/// The keys of one writer in one group.
fn writer(record: &Value) -> Result<Vec<u8>> {
    let inner = bytes(record).map(|text| serde_json::from_slice(&text)).transpose()?;
    let states = inner.as_ref().unwrap_or(record).as_array().context("read the keys of a group")?;
    let mut to = Message::default();
    // The one in use stands last there, and first everywhere else.
    for state in states.iter().rev() {
        let link = |from: &Value| -> Result<Message> {
            Ok(Message::default()
                .number(1, small(&from["iteration"]))
                .bytes(2, &need(&from["seed"], "key of a group")?))
        };
        let signing = &state["senderSigningKey"];
        let mut pair = Message::default().bytes(1, &public(need(&signing["public"], "signing key of a group")?));
        if let Some(own) = bytes(&signing["private"]) {
            pair = pair.bytes(2, &own);
        }
        let chain = link(&state["senderChainKey"])?;
        let mut one = Message::default().number(1, small(&state["senderKeyId"])).bytes(2, &chain.0).bytes(3, &pair.0);
        for late in state["senderMessageKeys"].as_array().into_iter().flatten() {
            one = one.bytes(4, &link(late)?.0);
        }
        to = to.bytes(1, &one.0);
    }
    Ok(to.0)
}

/// `447700900010.0`, or `100000000001002_1.0` for a hidden id.
fn peer(address: &str) -> Option<Peer> {
    let (user, device) = address.rsplit_once('.')?;
    Peer::from_signal(&format!("{user}:{device}"))
}

/// One linked number. `others` are the other keys by their name, such as `pre-key-12`, each with its JSON. In the name
/// of a file `/` is written `__` and `:` is written `-`. The second value says whether it is a WhatsApp Business.
pub(super) fn read(creds: &Value, others: impl IntoIterator<Item = (String, String)>) -> Result<(Keys, bool)> {
    let (me, account) = (&creds["me"], &creds["account"]);
    let jid = me["id"].as_str().context("it was never linked")?.to_owned();
    let signed = &creds["signedPreKey"];
    let own = Own {
        identity: public(need(&creds["signedIdentityKey"]["public"], "identity key")?),
        registration: small(&creds["registrationId"]),
    };
    let mut keys = Keys {
        jid,
        lid: me["lid"].as_str().filter(|lid| !lid.is_empty()).map(Into::into),
        name: me["name"].as_str().unwrap_or_default().into(),
        registration_id: own.registration,
        noise: private(&creds["noiseKey"]["private"], "noise key")?,
        identity: private(&creds["signedIdentityKey"]["private"], "identity key")?,
        signed_pre_key: private(&signed["keyPair"]["private"], "signed key")?,
        signed_pre_key_id: small(&signed["keyId"]),
        signed_pre_key_signature: need(&signed["signature"], "signature of the signed key")?,
        adv_secret: need(&creds["advSecretKey"], "linking secret")?,
        account: Signed {
            details: need(&account["details"], "proof of the link")?,
            account_signature: need(&account["accountSignature"], "proof of the link")?,
            account_key: need(&account["accountSignatureKey"], "proof of the link")?,
            device_signature: need(&account["deviceSignature"], "proof of the link")?,
        },
        ..Keys::default()
    };
    let fresh = number(&creds["firstUnuploadedPreKeyId"]).unwrap_or_default();
    for (name, text) in others {
        // The longer names come first, because `sender-key-memory` begins like `sender-key`.
        let kinds = [
            "pre-key-",
            "session-",
            "sender-key-memory-",
            "sender-key-",
            "app-state-sync-key-",
            "app-state-sync-version-",
            "lid-mapping-",
            "tctoken-",
        ];
        let Some((kind, id)) = kinds.iter().find_map(|kind| Some((*kind, name.strip_prefix(kind)?))) else { continue };
        if kind == "session-" {
            let Some(peer) = peer(id) else {
                keys.strangers += 1;
                continue;
            };
            match session(&text, &own) {
                Ok((record, identity)) => {
                    keys.identities.push((peer.clone(), identity));
                    keys.sessions.push((peer, record));
                }
                // It stays as it is. The session store counts it and leaves it out.
                Err(_) => keys.sessions.push((peer, text.into_bytes())),
            }
            continue;
        }
        let value: Value = serde_json::from_str(&text).with_context(|| format!("read {name}"))?;
        match kind {
            "pre-key-" => {
                let (id, key) = (id.parse::<u32>()?, need(&value["private"], "pre-key")?);
                keys.pre_keys.push((id, key, i64::from(id) < fresh));
            }
            "sender-key-" => {
                let id = id.replace("::", "--");
                let mut parts = id.rsplitn(3, "--");
                let (device, user, group) = (parts.next(), parts.next(), parts.next());
                let Some((group, (user, device))) = group.zip(user.zip(device)) else { continue };
                let Some(peer) = Peer::from_signal(&format!("{user}:{device}")) else { continue };
                keys.sender_keys.push((group.into(), peer, writer(&value).unwrap_or_else(|_| text.into_bytes())));
            }
            "app-state-sync-key-" => {
                let print = &value["fingerprint"];
                let mut list = Message::default();
                print["deviceIndexes"].as_array().into_iter().flatten().for_each(|n| list.varint(small(n).into()));
                let print =
                    Message::default().number(1, small(&print["rawId"])).number(2, small(&print["currentIndex"]));
                keys.sync_keys.push(SyncKey {
                    id: STANDARD.decode(id.replace("__", "/")).with_context(|| format!("read {name}"))?,
                    data: need(&value["keyData"], "key of the settings")?,
                    fingerprint: print.bytes(3, &list.0).0,
                    at: number(&value["timestamp"]).unwrap_or_default(),
                });
            }
            "app-state-sync-version-" => {
                let version = number(&value["version"]).and_then(|n| u64::try_from(n).ok()).unwrap_or_default();
                for (index, mac) in value["indexValueMap"].as_object().into_iter().flatten() {
                    let index = STANDARD.decode(index).with_context(|| format!("read {name}"))?;
                    keys.macs.push((id.into(), version, index, need(&mac["valueMac"], "check of a setting")?));
                }
                keys.collections.push((id.into(), version, need(&value["hash"], "check of the settings")?));
            }
            "lid-mapping-" if !id.ends_with("_reverse") => {
                if let Some(hidden) = value.as_str() {
                    keys.hidden.push((hidden.into(), id.into()));
                }
            }
            "tctoken-" => {
                if let Some(token) = bytes(&value["token"]) {
                    keys.tokens.push((id.into(), token, number(&value["timestamp"]).unwrap_or_default()));
                }
            }
            _ => {}
        }
    }
    // Baileys writes to the hidden id of a person as soon as it knows one.
    keys.hidden_ids = keys.lid.is_some() && !keys.hidden.is_empty();
    let business = creds["platform"].as_str().is_some_and(|platform| platform.starts_with("smb"));
    Ok((keys, business))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// The made-up number of Evolution API as files, the way every other gateway on Baileys keeps one.
    pub(in crate::moves) fn session(at: &Path) {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/moves/evolution_api");
        let row = std::fs::read_to_string(from.join("session-row.json")).unwrap();
        let row: Value = serde_json::from_str(&row).unwrap();
        std::fs::create_dir_all(at).unwrap();
        std::fs::write(at.join("creds.json"), opened(row["creds"].as_str().unwrap()).unwrap().to_string()).unwrap();
        for file in std::fs::read_dir(from.join("instances").join(row["sessionId"].as_str().unwrap())).unwrap() {
            let file = file.unwrap();
            std::fs::copy(file.path(), at.join(file.file_name())).unwrap();
        }
    }
}
