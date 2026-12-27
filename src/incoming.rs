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
";

/// What one call may bring. A large order has a few hundred kilobytes.
pub(crate) const MOST: usize = 1 << 20;
/// The longest name a place can have.
const NAME: usize = 64;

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
    /// Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64.
    #[serde(default)]
    pub secret: Option<String>,
    /// The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or
    /// `X-Hub-Signature-256`.
    #[serde(default)]
    pub signature_header: Option<String>,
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
            recipient(&self.to)?;
        }
        if self.only_when.keys().any(|k| k.is_empty() || k.len() > NAME) {
            return Err(wrong(format!("only_when: The name of a field has 1 to {NAME} characters.")));
        }
        match (&self.secret, &self.signature_header) {
            (Some(_), None) => return Err(wrong("signature_header: Name the header that has the signature.")),
            (None, Some(_)) => return Err(wrong("secret: Without it the signature cannot be checked.")),
            (_, Some(name)) if HeaderName::try_from(name).is_err() => {
                return Err(wrong("signature_header: This is not the name of a header."));
            }
            _ => {}
        }
        self.content.check()
    }

    /// Shopify, WooCommerce, GitHub and Typeform all sign the body like this and differ only in how they write it.
    fn proven(&self, headers: &HeaderMap, body: &[u8]) -> bool {
        let (Some(secret), Some(name)) = (&self.secret, &self.signature_header) else { return true };
        let Some(given) = headers.get(name).and_then(|v| v.to_str().ok()).map(str::trim) else { return false };
        let given = given.strip_prefix("sha256=").unwrap_or(given);
        let Some(given) = hex::decode(given).ok().or_else(|| STANDARD.decode(given).ok()) else { return false };
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC takes a key of any length");
        mac.update(body);
        mac.verify_slice(&given).is_ok()
    }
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
        self.incoming_with_secret(device, id).map(shown)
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
    async fn came_in(&self, one: &Incoming, headers: &HeaderMap, body: &[u8]) -> Result<Option<String>, ApiError> {
        let wish = &one.wish;
        // WooCommerce first asks without a signature whether the address answers, and gives up when it does not.
        if is_form(headers) && body.strip_prefix(b"webhook_id=").is_some_and(|id| id.iter().all(u8::is_ascii_digit)) {
            return Ok(None);
        }
        if !wish.proven(headers, body) {
            return Err(ApiError::new(401, "UNAUTHORIZED", "The signature is missing or does not fit the secret."));
        }
        let given = fields(headers, body)?;
        if wish.only_when.iter().any(|(name, value)| template::value(&given, name) != Some(value)) {
            return Ok(None);
        }
        let mut all = json!([wish.to, wish.once_by, wish.content]);
        template::fill_all(&mut all, &given)?;
        let (to, once_by, content): (String, Option<String>, Content) =
            serde_json::from_value(all).map_err(|e| ApiError::new(422, "VALIDATION_ERROR", e.to_string()))?;
        let new = NewMessage {
            id: None,
            device: one.device.clone(),
            chat: if template::has_places(&wish.to) { person(&to)? } else { to },
            content,
            extras: Extras::default(),
            reply_to: None,
            // Hashed, because the value can be long, and can be about a person.
            idempotency_key: filled(once_by).map(|v| format!("in:{}:{}", one.id, hex::encode(hash(&v)))),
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
    let done = core.came_in(&one, &headers, &body).await;
    let (state, error) = match &done {
        Ok(Some(_)) => ("sent", None),
        Ok(None) => ("skipped", None),
        // Any other text may repeat what was sent.
        Err(e) if e.code == "VARIABLE_MISSING" => ("failed", Some(e.message.clone())),
        Err(e) => ("failed", Some(e.code.to_string())),
    };
    let last = json!(LastCall { at: now(), state: state.into(), error }).to_string();
    core.store.write(move |c| c.execute("UPDATE incoming SET last = ?2 WHERE id = ?1", [one.id, last])).await?;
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
    fn a_call_names_a_person_and_never_a_group() {
        assert_eq!(person("+62 812-3456-7890").unwrap(), "6281234567890");
        for bad in ["", "Ana", "0812 3456 7890", "120363000000000000@g.us"] {
            assert_eq!(person(bad).unwrap_err().code, "INVALID_JID", "{bad}");
        }
    }
}
