//! Addresses that a shop, a form or a monitor calls, and what it sends becomes a message.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderName, header};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use rusqlite::{OptionalExtension, Row, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Sha256;

use crate::access::hash;
use crate::content::{Content, Extras};
use crate::core::{ApiError, Core, NewMessage, now, recipient};
use crate::template::{self, Variables};

pub(crate) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS incoming (
    id TEXT PRIMARY KEY,
    hash BLOB NOT NULL UNIQUE,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    wish TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    last TEXT
) STRICT;
CREATE INDEX IF NOT EXISTS incoming_device ON incoming (device_id);
CREATE TABLE IF NOT EXISTS incoming_calls (
    seq INTEGER PRIMARY KEY,
    incoming_id TEXT NOT NULL REFERENCES incoming(id) ON DELETE CASCADE,
    at INTEGER NOT NULL,
    call TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS incoming_calls_of ON incoming_calls (incoming_id, seq);
";

/// What one call may bring. A large order has a few hundred kilobytes.
pub(crate) const MOST: usize = 1 << 20;
/// The longest name a place can have.
const NAME: usize = 64;
/// What is kept of one call: so many fields, and so many characters of each value.
const FIELDS: usize = 200;
const VALUE: usize = 80;

/// What becomes of a call. The places are the names of its fields, such as `{{customer.phone}}` or
/// `{{items.0.name}}`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "IncomingWish")]
pub struct Wish {
    /// What you call it in lists.
    #[serde(default)]
    #[schemars(length(max = 60))]
    pub name: Option<String>,
    /// Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone
    /// number with its country code, and never a group.
    pub to: String,
    /// The message, with places in any of its texts.
    pub content: Content,
    /// Sends only when each of these fields has this value, such as `{"status": "paid"}`.
    #[serde(default)]
    pub only_when: BTreeMap<String, String>,
    /// What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept.
    #[serde(default)]
    pub once_by: Option<String>,
    /// Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts
    /// with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it.
    #[serde(default)]
    pub secret: Option<String>,
    /// The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or
    /// `X-Hub-Signature-256`.
    #[serde(default)]
    pub signature_header: Option<String>,
    /// It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted.
    #[serde(default)]
    pub important: bool,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Incoming {
    pub id: String,
    pub device: String,
    /// Put the address of your gateway in front of it. Told only once, when it is made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Without the secret.
    #[serde(flatten)]
    pub wish: Wish,
    pub has_secret: bool,
    pub created_at: i64,
    /// How the newest call went.
    pub last: Option<LastCall>,
    /// The newest 10 calls, the newest first. Only when you read one incoming webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calls: Option<Vec<Call>>,
}

/// Nothing of what was sent, because that is about a person.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct LastCall {
    pub at: i64,
    /// `sent`, `skipped` or `failed`.
    pub state: String,
    /// The code of the error, or the places that got no value.
    pub error: Option<String>,
}

/// A call that is kept, so that you see why it did not fit.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "IncomingCall")]
pub struct Call {
    #[serde(flatten)]
    pub how: LastCall,
    /// Made with `incoming.test`.
    pub test: bool,
    /// The fields it brought. A long value is cut at 80 characters.
    pub fields: Variables,
    /// How many more fields it brought than are kept.
    pub more: usize,
    /// The places of the message that got no value.
    pub missing: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct Trial {
    pub id: String,
    /// What the other program would send, such as `{"phone": "447700900123", "id": 7}`.
    pub fields: BTreeMap<String, Value>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(rename = "IncomingTried")]
pub struct Tried {
    /// The id of the message, or nothing when `only_when` does not fit.
    pub message: Option<String>,
}

fn wrong(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

fn filled(text: Option<String>) -> Option<String> {
    text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty())
}

impl Wish {
    fn check(&mut self) -> Result<(), ApiError> {
        self.name = filled(self.name.take());
        self.once_by = filled(self.once_by.take());
        self.signature_header = filled(self.signature_header.take());
        // An empty secret takes the old one away. Anybody can sign with an empty key.
        self.secret = self.secret.take().filter(|s| !s.is_empty());
        if self.name.as_ref().is_some_and(|n| n.chars().count() > 60) {
            return Err(wrong("name: Use at most 60 characters."));
        }
        if !template::has_places(&self.to) {
            recipient(&self.to).map_err(|mut e| {
                e.message = format!("to: {}", e.message);
                e
            })?;
        }
        if self.only_when.keys().any(|k| k.is_empty() || k.len() > NAME) {
            return Err(wrong(format!("only_when: The name of a field has 1 to {NAME} characters.")));
        }
        match (&self.secret, &self.signature_header) {
            (Some(secret), None) if standard(secret).is_some() => {}
            (Some(_), None) => return Err(wrong("signature_header: Name the header that has the signature.")),
            (None, Some(_)) => return Err(wrong("secret: Without it the signature cannot be checked.")),
            (_, Some(name)) if HeaderName::try_from(name).is_err() => {
                return Err(wrong("signature_header: This is not the name of a header."));
            }
            _ => {}
        }
        self.content.check()
    }

    /// The fields of a call, or nothing for the first call of WooCommerce. That one asks without a signature whether
    /// the address answers, and WooCommerce gives up when it does not.
    fn brought(&self, headers: &HeaderMap, body: &[u8]) -> Result<Option<Variables>, ApiError> {
        if is_form(headers) && body.strip_prefix(b"webhook_id=").is_some_and(|id| id.iter().all(u8::is_ascii_digit)) {
            return Ok(None);
        }
        if !self.proven(headers, body) {
            return Err(ApiError::new(401, "UNAUTHORIZED", "The signature is missing or does not fit the secret."));
        }
        fields(headers, body).map(Some)
    }

    /// Shopify, WooCommerce, GitHub and Typeform all sign the body like this and differ only in how they write it.
    fn proven(&self, headers: &HeaderMap, body: &[u8]) -> bool {
        if let Some(key) = self.secret.as_deref().filter(|_| self.signature_header.is_none()).and_then(standard) {
            return signed(&key, headers, body, now());
        }
        let (Some(secret), Some(name)) = (&self.secret, &self.signature_header) else { return true };
        let Some(given) = headers.get(name).and_then(|v| v.to_str().ok()).map(str::trim) else { return false };
        let given = given.strip_prefix("sha256=").unwrap_or(given);
        let Some(given) = hex::decode(given).ok().or_else(|| STANDARD.decode(given).ok()) else { return false };
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC takes a key of any length");
        mac.update(body);
        mac.verify_slice(&given).is_ok()
    }
}

/// The key in a secret of the Standard Webhooks, which many services share.
fn standard(secret: &str) -> Option<Vec<u8>> {
    let text = secret.strip_prefix("v1,").unwrap_or(secret).strip_prefix("whsec_")?;
    STANDARD.decode(text).ok().filter(|key| !key.is_empty())
}

/// Their signature covers the id and the time as well, so an old call cannot be sent again later.
fn signed(key: &[u8], headers: &HeaderMap, body: &[u8], at: i64) -> bool {
    let of = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    let (Some(id), Some(time), Some(all)) = (of("webhook-id"), of("webhook-timestamp"), of("webhook-signature")) else {
        return false;
    };
    if time.parse::<i64>().map_or(true, |sent| sent.abs_diff(at) > 300) {
        return false;
    }
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    [id.as_bytes(), b".", time.as_bytes(), b".", body].iter().for_each(|part| mac.update(part));
    let given = all.split_whitespace().filter_map(|one| STANDARD.decode(one.strip_prefix("v1,")?).ok());
    given.into_iter().any(|one| mac.clone().verify_slice(&one).is_ok())
}

/// Every value under its dotted name. Nothing below a name that no place can have, so that a small body with long
/// names cannot become a large one here.
fn flatten(name: String, value: Value, into: &mut Variables) {
    if name.len() > NAME {
        return;
    }
    let under = |key: &str| if name.is_empty() { key.to_owned() } else { format!("{name}.{key}") };
    match value {
        Value::Null => {}
        Value::Object(all) => all.into_iter().for_each(|(key, v)| flatten(under(&key), v, into)),
        Value::Array(all) => all.into_iter().enumerate().for_each(|(n, v)| flatten(under(&n.to_string()), v, into)),
        Value::String(text) => drop(into.insert(name, text)),
        other => drop(into.insert(name, other.to_string())),
    }
}

fn is_form(headers: &HeaderMap) -> bool {
    let kind = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
    kind.trim_start().to_ascii_lowercase().starts_with("application/x-www-form-urlencoded")
}

fn fields(headers: &HeaderMap, body: &[u8]) -> Result<Variables, ApiError> {
    let no = || ApiError::new(400, "BAD_REQUEST", "Send JSON or a form.");
    if is_form(headers) {
        return serde_urlencoded::from_bytes(body).map_err(|_| no());
    }
    let mut found = Variables::new();
    flatten(String::new(), serde_json::from_slice(body).map_err(|_| no())?, &mut found);
    Ok(found)
}

/// The number a call names. Its sender may be anybody, so it can never be a group or a channel.
fn person(text: &str) -> Result<String, ApiError> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    if !(5..=15).contains(&digits.len()) || digits.starts_with('0') {
        let text = "to: The call has no phone number with its country code there.";
        return Err(ApiError::new(422, "INVALID_JID", text));
    }
    Ok(digits)
}

const ROW: &str = "SELECT id, device_id, unseal(wish) AS wish, created_at, last FROM incoming";

/// With its secret.
fn read(r: &Row<'_>) -> rusqlite::Result<Incoming> {
    let text: String = r.get(2)?;
    let wish: Wish = serde_json::from_str(&text)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(2, rusqlite::types::Type::Text, e.into()))?;
    let last: Option<String> = r.get(4)?;
    Ok(Incoming {
        id: r.get(0)?,
        device: r.get(1)?,
        path: None,
        has_secret: wish.secret.is_some(),
        wish,
        created_at: r.get(3)?,
        last: last.and_then(|l| serde_json::from_str(&l).ok()),
        calls: None,
    })
}

fn shown(mut one: Incoming) -> Incoming {
    one.wish.secret = None;
    one
}

impl Core {
    pub fn all_incoming(&self, device: &str) -> Result<Vec<Incoming>, ApiError> {
        self.line(device)?;
        let sql = format!("{ROW} WHERE device_id = ?1 ORDER BY created_at, rowid");
        let all: Vec<Incoming> =
            self.store.read_now(|c| c.prepare_cached(&sql)?.query_map([device], read)?.collect())?;
        Ok(all.into_iter().map(shown).collect())
    }

    pub fn incoming(&self, device: &str, id: &str) -> Result<Incoming, ApiError> {
        let one = shown(self.incoming_with_secret(device, id)?);
        let sql = "SELECT unseal(call) FROM incoming_calls WHERE incoming_id = ?1 ORDER BY seq DESC";
        let calls: Vec<String> =
            self.store.read_now(|c| c.prepare_cached(sql)?.query_map([id], |r| r.get(0))?.collect())?;
        Ok(Incoming { calls: Some(calls.iter().filter_map(|c| serde_json::from_str(c).ok()).collect()), ..one })
    }

    /// For changing only some of its fields.
    pub fn incoming_with_secret(&self, device: &str, id: &str) -> Result<Incoming, ApiError> {
        self.line(device)?;
        let sql = format!("{ROW} WHERE device_id = ?1 AND id = ?2");
        let found = self.store.read_now(|c| c.prepare_cached(&sql)?.query_row([device, id], read).optional())?;
        let text = || format!("There is no incoming webhook \"{id}\".");
        found.ok_or_else(|| ApiError::new(404, "INCOMING_NOT_FOUND", text()))
    }

    pub async fn add_incoming(&self, device: &str, mut wish: Wish) -> Result<Incoming, ApiError> {
        self.line(device)?;
        let text = self.ready(&mut wish).await?;
        let (id, code, at) = (uuid::Uuid::new_v4().to_string(), crate::session::random(), now());
        let (row, known, owner) = (id.clone(), hash(&code), device.to_owned());
        let sql = "INSERT INTO incoming (id, hash, device_id, wish, created_at) VALUES (?1, ?2, ?3, seal(?4), ?5)";
        self.store.write(move |c| c.execute(sql, params![row, known, owner, text, at])).await?;
        let path = Some(format!("{}/in/{code}", self.settings.base_path));
        Ok(Incoming { path, ..self.incoming(device, &id)? })
    }

    pub async fn change_incoming(&self, device: &str, id: &str, mut wish: Wish) -> Result<Incoming, ApiError> {
        let text = self.ready(&mut wish).await?;
        let row = id.to_owned();
        self.store.write(move |c| c.execute("UPDATE incoming SET wish = seal(?2) WHERE id = ?1", [row, text])).await?;
        self.incoming(device, id)
    }

    /// Another address. The one before it stops at once.
    pub async fn renew_incoming(&self, device: &str, id: &str) -> Result<Incoming, ApiError> {
        let one = self.incoming(device, id)?;
        let code = crate::session::random();
        let (row, known) = (id.to_owned(), hash(&code));
        self.store
            .write(move |c| c.execute("UPDATE incoming SET hash = ?2 WHERE id = ?1", params![row, known]))
            .await?;
        Ok(Incoming { path: Some(format!("{}/in/{code}", self.settings.base_path)), ..one })
    }

    /// What a call with these fields does, and it sends a real message. It needs no signature, because a key asks for
    /// it, and it sends each time, also what `once_by` would hold back.
    pub async fn try_incoming(&self, device: &str, trial: Trial) -> Result<Tried, ApiError> {
        let one = self.incoming_with_secret(device, &trial.id)?;
        let mut given = Variables::new();
        flatten(String::new(), Value::Object(trial.fields.into_iter().collect()), &mut given);
        let done = self.send_for(&one, &given, true).await;
        self.keep_call(&one.id, &done, given, true).await?;
        Ok(Tried { message: done? })
    }

    pub async fn remove_incoming(&self, device: &str, id: &str) -> Result<(), ApiError> {
        self.incoming(device, id)?;
        let row = id.to_owned();
        self.store.write(move |c| c.execute("DELETE FROM incoming WHERE id = ?1", [row])).await?;
        Ok(())
    }

    async fn ready(&self, wish: &mut Wish) -> Result<String, ApiError> {
        wish.check()?;
        self.keep_files(&mut wish.content).await?;
        Ok(serde_json::to_string(wish).map_err(anyhow::Error::from)?)
    }

    /// The id of the message, or nothing when this call sends none.
    async fn send_for(&self, one: &Incoming, given: &Variables, test: bool) -> Result<Option<String>, ApiError> {
        let wish = &one.wish;
        if wish.only_when.iter().any(|(name, value)| template::value(given, name) != Some(value)) {
            return Ok(None);
        }
        let mut all = json!([wish.to, wish.once_by, wish.content]);
        template::fill_all(&mut all, given)?;
        let (to, once_by, content): (String, Option<String>, Content) =
            serde_json::from_value(all).map_err(|e| ApiError::new(422, "VALIDATION_ERROR", e.to_string()))?;
        let new = NewMessage {
            id: None,
            device: one.device.clone(),
            chat: if template::has_places(&wish.to) { person(&to)? } else { to },
            content,
            extras: Extras { any_hour: wish.important, important: wish.important, ..Extras::default() },
            reply_to: None,
            // Hashed, because the value can be long, and can be about a person.
            idempotency_key: filled(once_by)
                .filter(|_| !test)
                .map(|v| format!("in:{}:{}", one.id, hex::encode(hash(&v)))),
            send_at: None,
            metadata: None,
        };
        match self.send_by(None, new).await {
            Ok(message) => Ok(Some(message.id)),
            // The same order with something changed in it.
            Err(e) if e.code == "IDEMPOTENCY_KEY_REUSED" => Ok(None),
            Err(e) => Err(e),
        }
    }

    async fn keep_call(
        &self,
        id: &str,
        done: &Result<Option<String>, ApiError>,
        given: Variables,
        test: bool,
    ) -> Result<(), ApiError> {
        let mut missing = Vec::new();
        let (state, error) = match done {
            Ok(Some(_)) => ("sent", None),
            Ok(None) => ("skipped", None),
            // Any other text may repeat what was sent.
            Err(e) if e.code == "VARIABLE_MISSING" => {
                let names = e.message.trim_start_matches("No value for ").trim_end_matches('.');
                missing.extend(names.split(", ").map(str::to_owned));
                ("failed", Some(e.message.clone()))
            }
            Err(e) => ("failed", Some(e.code.to_string())),
        };
        let mut fields: Vec<(String, String)> = given.into_iter().filter(|(name, _)| name.len() <= NAME).collect();
        let more = fields.len().saturating_sub(FIELDS);
        // An order can bring a thousand fields. Those that lie deep in it are left out first.
        fields.sort_by_key(|(name, _)| name.matches('.').count());
        fields.truncate(FIELDS);
        let short = |value: String| match value.char_indices().nth(VALUE) {
            Some(_) => value.chars().take(VALUE - 1).chain(['…']).collect(),
            None => value,
        };
        let fields = fields.into_iter().map(|(name, value)| (name, short(value))).collect();
        let how = LastCall { at: now(), state: state.into(), error };
        let (row, at, last) = (id.to_owned(), how.at, json!(how).to_string());
        let call = json!(Call { how, test, fields, more, missing }).to_string();
        let write = move |c: &rusqlite::Connection| {
            if !test {
                c.execute("UPDATE incoming SET last = ?2 WHERE id = ?1", [&row, &last])?;
            }
            // Adds nothing when somebody has just deleted the incoming webhook.
            let add = "INSERT INTO incoming_calls (incoming_id, at, call) SELECT id, ?2, seal(?3) FROM incoming WHERE id = ?1";
            c.execute(add, params![row, at, call])?;
            let old = "DELETE FROM incoming_calls WHERE incoming_id = ?1 AND seq NOT IN
                (SELECT seq FROM incoming_calls WHERE incoming_id = ?1 ORDER BY seq DESC LIMIT 10)";
            c.execute(old, [&row])
        };
        self.store.write(write).await?;
        Ok(())
    }
}

/// No key is asked for: whoever knows the address may send what it was made for, and nothing else.
pub(crate) async fn knock(
    State(core): State<Arc<Core>>,
    Path(code): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let (sql, known) = (format!("{ROW} WHERE hash = ?1"), hash(&code));
    let one = core.store.read_now(|c| c.prepare_cached(&sql)?.query_row([known], read).optional())?;
    let one = one.ok_or_else(|| ApiError::new(404, "INCOMING_NOT_FOUND", "This address does not exist."))?;
    let mut given = Variables::new();
    let done = match one.wish.brought(&headers, &body) {
        Ok(Some(came)) => {
            given = came;
            core.send_for(&one, &given, false).await
        }
        Ok(None) => Ok(None),
        // Nothing is kept of what came without the right signature.
        Err(e) => Err(e),
    };
    core.keep_call(&one.id, &done, given, false).await?;
    Ok(Json(match done? {
        Some(id) => json!({ "ok": true, "message": id }),
        None => json!({ "ok": true, "skipped": true }),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_becomes_dotted_names() {
        let mut found = Variables::new();
        let long = "n".repeat(NAME);
        let body = json!({ "id": 7, "paid": true, "note": null, "items": [{ "name": "Bag" }], &long: { "x": "y" } });
        flatten(String::new(), body, &mut found);
        let found: Vec<(&str, &str)> = found.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert_eq!(found, [("id", "7"), ("items.0.name", "Bag"), ("paid", "true")]);
    }

    #[test]
    fn a_standard_signature_covers_the_time_and_the_body() {
        // The example of the Standard Webhooks.
        let key = standard("v1,whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw").unwrap();
        let body = br#"{"test": 2432232314}"#;
        let headers = |signature: &str| {
            let all = [("webhook-id", "msg_p5jXN8AQM9LWM0D4loKWxJek"), ("webhook-timestamp", "1614265330")];
            let all = all.into_iter().chain([("webhook-signature", signature)]);
            all.map(|(k, v)| (HeaderName::try_from(k).unwrap(), v.parse().unwrap())).collect::<HeaderMap>()
        };
        let good = headers("v1,bm9ldHU5eTlhZXVmZXVr v1,g0hM9SsE+OTPJTGt/tmIKtSyZlE3uFJELVlNIOLJ1OE=");
        assert!(signed(&key, &good, body, 1_614_265_330 + 299));
        assert!(!signed(&key, &good, body, 1_614_265_330 + 301));
        assert!(!signed(&key, &good, b"{}", 1_614_265_330));
        assert!(!signed(&key, &headers("v1,"), body, 1_614_265_330));
        assert!(standard("a secret of my own").is_none());
    }

    #[test]
    fn a_call_names_a_person_and_never_a_group() {
        assert_eq!(person("+44 7700-900-123").unwrap(), "447700900123");
        for bad in ["", "Ana", "0812 3456 7890", "120363000000000000@g.us"] {
            assert_eq!(person(bad).unwrap_err().code, "INVALID_JID", "{bad}");
        }
    }
}
