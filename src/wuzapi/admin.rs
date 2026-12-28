//! `/admin/users`: every number of the gateway, for the admin.

use serde_json::json;

use super::session::{events, keep, told, webhook_of};
use super::{Answer, Ask, word, wrong};
use crate::core::{ApiError, NewDevice};
use crate::ops::Scope;

/// One user when the path names one, and all of them otherwise.
pub(super) async fn list(mut ask: Ask) -> Answer {
    ask.caller.may(Scope::Admin)?;
    if let Some(device) = &ask.device {
        return Ok(json!([told(&ask, device).await?]));
    }
    ask.device = None;
    let mut out = Vec::new();
    for d in ask.own_devices().await? {
        out.push(told(&ask, word(&d["id"])).await?);
    }
    Ok(out.into())
}

/// A name for the device: what WuzAPI allows there is wider than what an address can hold.
pub(crate) fn plain(name: &str) -> String {
    let kept: String = name
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '-' })
        .collect();
    kept.trim_matches(['-', '.']).chars().take(64).collect()
}

fn proxy(ask: &Ask) -> Option<String> {
    let asked = ask.fields.get("proxyconfig")?;
    let on = asked["enabled"].as_bool().unwrap_or(true);
    asked["proxyurl"].as_str().or(asked["proxy_url"].as_str()).filter(|url| on && !url.is_empty()).map(str::to_owned)
}

pub(super) async fn add(ask: Ask) -> Answer {
    ask.caller.may(Scope::Admin)?;
    let token = ask.text("token").ok_or_else(|| wrong("token is required"))?;
    let secret = ask.text("hmackey");
    if secret.as_ref().is_some_and(|key| key.len() < 32) {
        return Err(wrong("HMAC key must be at least 32 characters long"));
    }
    if ask.core.access.is_taken(&token) {
        return Err(ApiError::new(409, "TOKEN_IN_USE", "user with this token already exists"));
    }
    let id = Some(plain(&ask.text("name").unwrap_or_default())).filter(|name| !name.is_empty());
    let device = ask.core.add_device(NewDevice { id, proxy: proxy(&ask), webhook: None }).await?.id;
    let made = async {
        ask.core.access.keep(&ask.core.store, crate::access::Key::of_device(&device), &token).await?;
        ask.core.keep_instance(&device, Some(&token), &ask.base).await?;
        if let Some(url) = ask.text("webhook") {
            keep(&ask, &device, Some(url), Some(events(&ask, "events")), Some(secret)).await?;
        }
        told(&ask, &device).await
    };
    match made.await {
        Ok(mut user) => {
            user["hmac_key"] = user["hmac_configured"].clone();
            Ok(user)
        }
        // Half a user would keep its name and its token in use.
        Err(e) => {
            ask.core.remove_device(&device, false).await?;
            Err(e)
        }
    }
}

pub(super) async fn change(ask: Ask) -> Answer {
    ask.caller.may(Scope::Admin)?;
    let device = ask.device()?;
    if ask.fields.contains_key("token") {
        return Err(wrong("the token of a user cannot change here. Make a new key for the device in WavePost"));
    }
    let wanted = ask.fields.contains_key("events").then(|| events(&ask, "events"));
    let url = ask.text("webhook");
    if url.is_some() || (wanted.is_some() && webhook_of(&ask.core, &device).await?.is_some()) {
        keep(&ask, &device, url, wanted, None).await?;
    }
    if ask.fields.contains_key("proxyconfig") {
        ask.core.set_proxy(&device, proxy(&ask).as_deref()).await?;
    }
    Ok(json!({ "code": 200, "message": "user updated successfully", "success": true }))
}

async fn remove(ask: Ask, keep_link: bool) -> Answer {
    ask.caller.may(Scope::Admin)?;
    let id = ask.text("id").unwrap_or_default();
    ask.call("devices.delete", json!({ "keep_link": keep_link })).await?;
    let text = "user deleted successfully";
    Ok(json!({ "code": 200, "data": { "id": id }, "success": true, "details": text, "message": text }))
}

pub(super) async fn delete(ask: Ask) -> Answer {
    remove(ask, false).await
}

pub(super) async fn keep_link(ask: Ask) -> Answer {
    remove(ask, true).await
}
