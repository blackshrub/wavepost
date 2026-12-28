//! `/devices/{device_id}/api-key`: one key for one device, with GOWA's words for what it may do. It stands between the
//! other API keys, where the owner can also give it limits or an end.

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{Answer, Ask, Route, done, owner, routes};
use crate::access::Key;
use crate::core::{ApiError, now};
use crate::ops::Scope;

pub(super) fn routes() -> Vec<Route> {
    routes! {
        POST "/devices/{device_id}/api-key" generate;
        DELETE "/devices/{device_id}/api-key" revoke;
        POST "/devices/{device_id}/api-key/rotate" rotate;
    }
}

const SCOPES: [(&str, Scope); 7] = [
    ("whatsapp:read", Scope::Read),
    ("whatsapp:send", Scope::Send),
    ("whatsapp:manage", Scope::Manage),
    ("whatsapp:privacy", Scope::Privacy),
    ("whatsapp:delete", Scope::Delete),
    ("whatsapp:delete_chat", Scope::Delete),
    ("whatsapp:session", Scope::Session),
];

/// Always the same for a device, so there is never a second one.
fn id(device: &str) -> String {
    format!("key_device_{}", &hex::encode(Sha256::digest(device))[..24])
}

/// The permissions in GOWA's words.
pub(super) fn scopes(key: &Key) -> Vec<&'static str> {
    SCOPES.iter().filter(|(_, ours)| key.permissions.contains(ours)).map(|(theirs, _)| *theirs).collect()
}

/// The key of each of these devices, for somebody who may see keys.
pub(super) async fn of(ask: &Ask, devices: &[&str]) -> Result<Vec<Option<Key>>, ApiError> {
    owner(ask)?;
    let all = ask.core.access.list(&ask.core.store).await?;
    Ok(devices.iter().map(|device| all.iter().find(|key| key.id == id(device)).cloned()).collect())
}

fn permissions(wish: &Value) -> Result<Vec<Scope>, ApiError> {
    let wrong = |text: &str| ApiError::new(400, "INVALID_DEVICE_API_SCOPES", text);
    let named: Option<Vec<&str>> = wish.as_array().and_then(|all| all.iter().map(Value::as_str).collect());
    let named = named.filter(|n| !n.is_empty()).ok_or_else(|| wrong("scopes: a list with at least one scope."))?;
    let mut found = Vec::new();
    for (at, name) in named.iter().enumerate() {
        let known = SCOPES.iter().find(|(theirs, _)| theirs == name);
        let (_, scope) = known.ok_or_else(|| wrong(&format!("scopes: there is no \"{name}\".")))?;
        if named[..at].contains(name) {
            return Err(wrong(&format!("scopes: \"{name}\" stands there twice.")));
        }
        if !found.contains(scope) {
            found.push(*scope);
        }
    }
    // One permission here covers both. Giving more than was asked for would be wrong, so both have to be asked for.
    if named.contains(&"whatsapp:delete") != named.contains(&"whatsapp:delete_chat") {
        return Err(wrong("scopes: whatsapp:delete and whatsapp:delete_chat go together here."));
    }
    Ok(found)
}

/// The device of the path and its key.
async fn found(ask: &Ask) -> Result<(String, Option<Key>), ApiError> {
    owner(ask)?;
    let device = ask.device()?;
    let key = of(ask, &[&device]).await?.remove(0);
    Ok((device, key))
}

fn conflict(text: &str) -> ApiError {
    ApiError::new(409, "DEVICE_API_KEY_CONFLICT", text)
}

async fn issue(ask: &Ask, device: &str, mut key: Key) -> Answer {
    crate::ops::gateway::may_give(&ask.caller, &mut key)?;
    let made = ask.core.access.create(&ask.core.store, key).await?;
    let results = json!({ "device_id": device, "api_key": made.secret, "scopes": scopes(&made.key) });
    done("Device API key updated", results)
}

async fn generate(ask: Ask) -> Answer {
    let (device, key) = found(&ask).await?;
    let permissions = permissions(&ask.fields.get("scopes").cloned().unwrap_or_default())?;
    if key.is_some() {
        return Err(conflict("This device has a key. Rotate it for a new one."));
    }
    let key = Key {
        id: id(&device),
        name: format!("Device key of {device}"),
        permissions,
        devices: vec![device.clone()],
        created_at: now(),
        expires_at: None,
        limits: None,
        addresses: Vec::new(),
        requests_per_minute: None,
        last_used_at: None,
    };
    issue(&ask, &device, key).await
}

async fn rotate(ask: Ask) -> Answer {
    let (device, key) = found(&ask).await?;
    let mut key = key.ok_or_else(|| conflict("This device has no key yet."))?;
    if let Some(wish) = ask.fields.get("scopes").filter(|wish| !wish.is_null()) {
        key.permissions = permissions(wish)?;
    }
    // Checked before the old one goes, so a refusal leaves everything as it was.
    crate::ops::gateway::may_give(&ask.caller, &mut key)?;
    ask.core.access.revoke(&ask.core.store, key.id.clone()).await?;
    issue(&ask, &device, Key { created_at: now(), last_used_at: None, ..key }).await
}

async fn revoke(ask: Ask) -> Answer {
    let (device, key) = found(&ask).await?;
    let key = key.ok_or_else(|| conflict("This device has no key."))?;
    ask.core.access.revoke(&ask.core.store, key.id).await?;
    done("Device API key updated", json!({ "device_id": device }))
}

/// For a device that is gone. A new one under the same name must not open with the old key.
pub(super) async fn forget(ask: &Ask, device: &str) {
    let _ = ask.core.access.revoke(&ask.core.store, id(device)).await;
}
