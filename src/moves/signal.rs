//! The keys of a conversation as whatsmeow keeps them. It writes JSON, everybody else the protobuf of Signal.
//!
//! Only the form changes here. No key is made or derived.

use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use whatsapp_rust::wacore::libsignal::engine::{CryptoProvider as _, RustCrypto};

/// Bytes the way Go writes them: base64, or `null` for none.
#[derive(Default)]
struct Bytes(Option<Vec<u8>>);

impl<'de> Deserialize<'de> for Bytes {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = Option::<String>::deserialize(from)?.filter(|t| !t.is_empty());
        text.map(|t| STANDARD.decode(t)).transpose().map(Self).map_err(|_| de::Error::custom("a key is not base64"))
    }
}

impl Serialize for Bytes {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        self.0.as_ref().map(|bytes| STANDARD.encode(bytes)).serialize(to)
    }
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
struct Session {
    session_state: Option<State>,
    previous_states: Option<Vec<State>>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
struct State {
    local_identity_public: Bytes,
    #[serde(rename = "LocalRegistrationID")]
    local_registration_id: u32,
    #[serde(default)]
    needs_refresh: bool,
    pending_pre_key: Option<Pending>,
    previous_counter: u32,
    receiver_chains: Option<Vec<Chain>>,
    remote_identity_public: Bytes,
    #[serde(rename = "RemoteRegistrationID")]
    remote_registration_id: u32,
    root_key: Bytes,
    sender_base_key: Bytes,
    sender_chain: Option<Chain>,
    session_version: u32,
}

#[derive(Default, Deserialize, Serialize)]
struct Pending {
    #[serde(rename = "PreKeyID")]
    pre_key: Option<Maybe>,
    #[serde(rename = "SignedPreKeyID")]
    signed_pre_key: u32,
    #[serde(rename = "BaseKey")]
    base_key: Bytes,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
struct Maybe {
    value: u32,
    is_empty: bool,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
struct Chain {
    sender_ratchet_key_public: Bytes,
    sender_ratchet_key_private: Bytes,
    chain_key: Option<ChainKey>,
    message_keys: Option<Vec<MessageKey>>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
struct ChainKey {
    key: Bytes,
    index: u32,
}

#[derive(Default, Deserialize, Serialize)]
struct MessageKey {
    #[serde(rename = "CipherKey")]
    cipher: Bytes,
    #[serde(rename = "MacKey")]
    mac: Bytes,
    #[serde(rename = "IV")]
    iv: Bytes,
    #[serde(rename = "Index")]
    index: u32,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
struct Group {
    sender_key_states: Option<Vec<GroupState>>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
struct GroupState {
    keys: Option<Vec<GroupKey>>,
    #[serde(rename = "KeyID")]
    key_id: u32,
    sender_chain_key: GroupChain,
    signing_key_private: Bytes,
    signing_key_public: Bytes,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
struct GroupKey {
    iteration: u32,
    seed: Bytes,
    /// Both follow from the seed, but whatsmeow reads them as they are.
    #[serde(default)]
    cipher_key: Bytes,
    #[serde(rename = "IV", default)]
    iv: Bytes,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
struct GroupChain {
    iteration: u32,
    chain_key: Bytes,
}

/// A protobuf message in the making.
#[derive(Default)]
pub(super) struct Message(pub(super) Vec<u8>);

impl Message {
    pub(super) fn varint(&mut self, mut n: u64) {
        while n > 127 {
            self.0.push(n as u8 | 128);
            n >>= 7;
        }
        self.0.push(n as u8);
    }

    pub(super) fn number(mut self, field: u32, n: u32) -> Self {
        self.varint(u64::from(field << 3));
        self.varint(n.into());
        self
    }

    pub(super) fn bytes(mut self, field: u32, bytes: &[u8]) -> Self {
        self.varint(u64::from(field << 3 | 2));
        self.varint(bytes.len() as u64);
        self.0.extend_from_slice(bytes);
        self
    }

    fn key(self, field: u32, key: &Bytes) -> Self {
        match &key.0 {
            Some(bytes) => self.bytes(field, bytes),
            None => self,
        }
    }

    fn all<T>(self, field: u32, parts: &[T], write: impl Fn(&T) -> Self) -> Self {
        parts.iter().fold(self, |to, part| to.bytes(field, &write(part).0))
    }
}

fn chain(from: &Chain) -> Message {
    let to = Message::default().key(1, &from.sender_ratchet_key_public).key(2, &from.sender_ratchet_key_private);
    let to = to.all(3, from.chain_key.as_slice(), |k| Message::default().number(1, k.index).key(2, &k.key));
    to.all(4, from.message_keys.as_deref().unwrap_or_default(), |k| {
        Message::default().number(1, k.index).key(2, &k.cipher).key(3, &k.mac).key(4, &k.iv)
    })
}

fn state(from: &State) -> Message {
    Message::default()
        .number(1, from.session_version)
        .key(2, &from.local_identity_public)
        .key(3, &from.remote_identity_public)
        .key(4, &from.root_key)
        .number(5, from.previous_counter)
        .all(6, from.sender_chain.as_slice(), chain)
        .all(7, from.receiver_chains.as_deref().unwrap_or_default(), chain)
        .all(9, from.pending_pre_key.as_slice(), |p| {
            let to = Message::default();
            let to = match p.pre_key.as_ref().filter(|k| !k.is_empty) {
                Some(key) => to.number(1, key.value),
                None => to,
            };
            to.key(2, &p.base_key).number(3, p.signed_pre_key)
        })
        .number(10, from.remote_registration_id)
        .number(11, from.local_registration_id)
        .number(12, from.needs_refresh.into())
        .key(13, &from.sender_base_key)
}

/// The keys of one conversation. A record that is no JSON is in the common form already.
pub(super) fn session(record: &[u8]) -> Result<Vec<u8>> {
    if record.first() != Some(&b'{') {
        return Ok(record.to_vec());
    }
    let from: Session = serde_json::from_slice(record).context("read the keys of a conversation")?;
    let to = Message::default().all(1, from.session_state.as_slice(), state);
    Ok(to.all(2, from.previous_states.as_deref().unwrap_or_default(), state).0)
}

/// The keys of one writer in one group.
pub(super) fn group(record: &[u8]) -> Result<Vec<u8>> {
    if record.first() != Some(&b'{') {
        return Ok(record.to_vec());
    }
    let from: Group = serde_json::from_slice(record).context("read the keys of a group")?;
    let to = Message::default().all(1, from.sender_key_states.as_deref().unwrap_or_default(), |s| {
        let chain = Message::default().number(1, s.sender_chain_key.iteration).key(2, &s.sender_chain_key.chain_key);
        let signing = Message::default().key(1, &s.signing_key_public).key(2, &s.signing_key_private);
        let to = Message::default().number(1, s.key_id).bytes(2, &chain.0).bytes(3, &signing.0);
        to.all(4, s.keys.as_deref().unwrap_or_default(), |k| Message::default().number(1, k.iteration).key(2, &k.seed))
    });
    Ok(to.0)
}

/// The fields of a protobuf message: which one, and its number or its bytes.
pub(crate) fn fields(mut from: &[u8]) -> Result<Vec<(u64, u64, &[u8])>> {
    fn varint(from: &mut &[u8]) -> Result<u64> {
        let mut n = 0;
        for shift in (0..64).step_by(7) {
            let (first, rest) = from.split_first().context("a key record ends too early")?;
            *from = rest;
            n |= u64::from(first & 0x7f) << shift;
            if first & 0x80 == 0 {
                return Ok(n);
            }
        }
        bail!("a number in a key record has no end")
    }
    let mut all = Vec::new();
    while !from.is_empty() {
        let tag = varint(&mut from)?;
        match tag & 7 {
            0 => all.push((tag >> 3, varint(&mut from)?, &[][..])),
            2 => {
                let size = usize::try_from(varint(&mut from)?)?;
                let (bytes, rest) = from.split_at_checked(size).context("a key record ends too early")?;
                from = rest;
                all.push((tag >> 3, 0, bytes));
            }
            _ => bail!("a key record has a form we do not know"),
        }
    }
    Ok(all)
}

fn some(bytes: &[u8]) -> Bytes {
    Bytes(Some(bytes.to_vec()).filter(|b| !b.is_empty()))
}

/// A public key. Go wants the byte in front that names its kind.
fn point(bytes: &[u8]) -> Bytes {
    if bytes.len() == 32 { Bytes(Some([&[5], bytes].concat())) } else { some(bytes) }
}

fn chain_back(from: &[u8]) -> Result<Chain> {
    let mut to = Chain::default();
    for (field, _, bytes) in fields(from)? {
        match field {
            1 => to.sender_ratchet_key_public = point(bytes),
            2 => to.sender_ratchet_key_private = some(bytes),
            3 => {
                let mut key = ChainKey::default();
                for (field, n, bytes) in fields(bytes)? {
                    match field {
                        1 => key.index = u32::try_from(n)?,
                        2 => key.key = some(bytes),
                        _ => {}
                    }
                }
                to.chain_key = Some(key);
            }
            4 => {
                let (mut key, mut seed) = (MessageKey::default(), Bytes::default());
                for (field, n, bytes) in fields(bytes)? {
                    match field {
                        1 => key.index = u32::try_from(n)?,
                        2 => key.cipher = some(bytes),
                        3 => key.mac = some(bytes),
                        4 => key.iv = some(bytes),
                        100 => seed = some(bytes),
                        _ => {}
                    }
                }
                // The key of a message that has not come yet is kept here as what the others are made from.
                if let (None, Some(seed)) = (&key.cipher.0, &seed.0) {
                    let all = stretched::<80>(seed, b"WhisperMessageKeys")?;
                    (key.cipher, key.mac, key.iv) = (some(&all[..32]), some(&all[32..64]), some(&all[64..]));
                }
                to.message_keys.get_or_insert_default().push(key);
            }
            _ => {}
        }
    }
    ensure!(to.sender_ratchet_key_public.0.is_some() && to.chain_key.is_some(), "a chain has no key");
    Ok(to)
}

fn state_back(from: &[u8]) -> Result<State> {
    let mut to = State::default();
    for (field, n, bytes) in fields(from)? {
        match field {
            1 => to.session_version = u32::try_from(n)?,
            2 => to.local_identity_public = point(bytes),
            3 => to.remote_identity_public = point(bytes),
            4 => to.root_key = some(bytes),
            5 => to.previous_counter = u32::try_from(n)?,
            6 => to.sender_chain = Some(chain_back(bytes)?),
            7 => to.receiver_chains.get_or_insert_default().push(chain_back(bytes)?),
            9 => {
                let mut pre_key = Maybe { value: 0, is_empty: true };
                let mut pending = Pending::default();
                for (field, n, bytes) in fields(bytes)? {
                    match field {
                        1 => pre_key = Maybe { value: u32::try_from(n)?, is_empty: false },
                        2 => pending.base_key = point(bytes),
                        3 => pending.signed_pre_key = u32::try_from(n)?,
                        _ => {}
                    }
                }
                pending.pre_key = Some(pre_key);
                to.pending_pre_key = Some(pending);
            }
            10 => to.remote_registration_id = u32::try_from(n)?,
            11 => to.local_registration_id = u32::try_from(n)?,
            12 => to.needs_refresh = n != 0,
            13 => to.sender_base_key = point(bytes),
            _ => {}
        }
    }
    let needed = [&to.local_identity_public, &to.remote_identity_public, &to.root_key, &to.sender_base_key];
    ensure!(needed.iter().all(|k| k.0.is_some()) && to.sender_chain.is_some(), "a key is missing in it");
    Ok(to)
}

/// The other way round: a conversation the way whatsmeow keeps it. Fails for one that has no keys to send with.
pub(super) fn session_back(record: &[u8]) -> Result<Vec<u8>> {
    let mut to = Session::default();
    for (field, _, bytes) in fields(record)? {
        match field {
            1 => to.session_state = Some(state_back(bytes)?),
            // One broken old state would make whatsmeow refuse the whole conversation.
            2 => to.previous_states.get_or_insert_default().extend(state_back(bytes).ok()),
            _ => {}
        }
    }
    ensure!(to.session_state.is_some(), "it has no keys to send with");
    Ok(serde_json::to_vec(&to)?)
}

fn group_key(iteration: u32, seed: Bytes) -> Result<GroupKey> {
    let seed_of = seed.0.as_deref().context("a group key is empty")?;
    let (cipher_key, iv) = group_parts(seed_of)?;
    Ok(GroupKey { iteration, seed, cipher_key, iv })
}

/// What a message of a group is sealed with: the key and the start value.
fn group_parts(seed: &[u8]) -> Result<(Bytes, Bytes)> {
    let out = stretched::<48>(seed, b"WhisperGroup")?;
    Ok((some(&out[16..]), some(&out[..16])))
}

/// Several keys out of one, the way Signal makes them.
fn stretched<const N: usize>(seed: &[u8], label: &[u8]) -> Result<[u8; N]> {
    let mut out = [0; N];
    RustCrypto.hkdf_sha256_zero_salt(seed, label, &mut out).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(out)
}

/// The keys of one writer in one group the way whatsmeow keeps them.
pub(super) fn group_back(record: &[u8]) -> Result<Vec<u8>> {
    let mut states = Vec::new();
    for (_, _, bytes) in fields(record)?.into_iter().filter(|f| f.0 == 1) {
        let mut to = GroupState::default();
        for (field, n, bytes) in fields(bytes)? {
            match field {
                1 => to.key_id = u32::try_from(n)?,
                2 | 4 => {
                    let (mut iteration, mut seed) = (0, Bytes::default());
                    for (field, n, bytes) in fields(bytes)? {
                        match field {
                            1 => iteration = u32::try_from(n)?,
                            2 => seed = some(bytes),
                            _ => {}
                        }
                    }
                    if field == 2 {
                        to.sender_chain_key = GroupChain { iteration, chain_key: seed };
                    } else {
                        to.keys.get_or_insert_default().push(group_key(iteration, seed)?);
                    }
                }
                3 => {
                    for (field, _, bytes) in fields(bytes)? {
                        match field {
                            1 => to.signing_key_public = point(bytes),
                            2 => to.signing_key_private = some(bytes),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        states.push(to);
    }
    ensure!(!states.is_empty(), "there are no keys in it");
    Ok(serde_json::to_vec(&Group { sender_key_states: Some(states) })?)
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    /// Go writes nothing as `null`, as an empty list or as an empty text.
    fn bare(value: Value) -> Value {
        match value {
            Value::Object(all) => {
                let all = all.into_iter().map(|(name, v)| (name, bare(v)));
                Value::Object(all.filter(|(_, v)| !v.is_null()).collect())
            }
            Value::Array(all) if all.is_empty() => Value::Null,
            Value::Array(all) => all.into_iter().map(bare).collect(),
            Value::String(text) if text.is_empty() => Value::Null,
            other => other,
        }
    }

    /// What the real whatsmeow wrote comes out the same after the way here and back.
    #[test]
    fn records_moved_there_and_back_stay_the_same() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../../tests/moves/gowa/storages/whatsapp.sql")).unwrap();
        type Turn = fn(&[u8]) -> Result<Vec<u8>>;
        let kinds: [(&str, Turn, Turn); 2] = [
            ("SELECT session FROM whatsmeow_sessions", session, session_back),
            ("SELECT sender_key FROM whatsmeow_sender_keys", group, group_back),
        ];
        for (sql, here, back) in kinds {
            let mut all = db.prepare(sql).unwrap();
            let all: Vec<Vec<u8>> = all.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
            assert!(!all.is_empty());
            for record in all {
                assert_eq!(record[0], b'{', "whatsmeow keeps JSON");
                let again = back(&here(&record).unwrap()).unwrap();
                let [was, is] = [record, again].map(|r| bare(serde_json::from_slice(&r).unwrap()));
                assert_eq!(was, is);
            }
        }
    }
}
