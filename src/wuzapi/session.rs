//! `/session/*` and `/webhook`: one number, how it is linked and where its news goes.

use serde_json::{Value, json};

use super::event;
use super::{Answer, Ask, done, need, wrong};
use crate::core::{ApiError, Core, Login};
use crate::evolution_api::known_as;
use crate::ops::Scope;
use crate::webhook::{Form, Webhook, Wish, own};

/// The id its clients use for a number that was moved here. Another one is called as the device itself.
pub(super) use crate::openwa::session::{device_of, id_of};

/// Files up to this size come inside a webhook, as they do there.
const FILES_MB: u32 = 100;

/// Whether the gateway runs this number, linked or waiting for somebody to scan.
fn runs(core: &Core, device: &str) -> bool {
    !core.rests(device)
}

/// A webhook as it was written for WuzAPI. Without a chosen event it hears nothing there, and `All` means every event.
pub(crate) fn wished(url: String, events: &[String], form: Form) -> Wish {
    let every = events.iter().any(|e| e == "All");
    let known: Vec<String> = events.iter().filter(|e| !every && event::is_event(e)).cloned().collect();
    Wish { url, form, paused: known.is_empty() && !every, events: known, embed_files_mb: FILES_MB, ..Wish::default() }
}

/// How the webhooks of this gateway are written: as a form, or as JSON with `WEBHOOK_FORMAT=json`, as in WuzAPI.
pub(crate) fn form(json: bool) -> Form {
    if json { Form::WuzapiJson } else { Form::Wuzapi }
}

/// The webhook of a number, if it has one in this form.
pub(super) async fn webhook_of(core: &Core, device: &str) -> Result<Option<Webhook>, ApiError> {
    let all = core.list_webhooks(Some(device)).await?;
    Ok(all.into_iter().find(|w| matches!(w.wish.form, Form::Wuzapi | Form::WuzapiJson)))
}

/// The names of the events it hears, as WuzAPI lists them.
pub(super) fn heard(webhook: Option<&Webhook>) -> Vec<String> {
    match webhook {
        None => Vec::new(),
        Some(w) if !w.wish.events.is_empty() => w.wish.events.clone(),
        Some(w) if w.wish.paused => Vec::new(),
        Some(_) => vec!["All".into()],
    }
}

/// The words for a list, or for one text with commas.
pub(super) fn events(ask: &Ask, name: &str) -> Vec<String> {
    ask.list(name)
}

/// Writes the address, the events and the key of the webhook of a number. What is not given stays.
pub(super) async fn keep(
    ask: &Ask,
    device: &str,
    url: Option<String>,
    events: Option<Vec<String>>,
    secret: Option<Option<String>>,
) -> Result<Webhook, ApiError> {
    let before = webhook_of(&ask.core, device).await?;
    let mut wish = match &before {
        Some(before) => ask.core.webhook_wish(&before.id)?,
        None => wished(String::new(), &[], form(ask.core.settings.wuzapi_json)),
    };
    if let Some(events) = events {
        let new = wished(String::new(), &events, wish.form);
        (wish.events, wish.paused) = (new.events, new.paused);
    }
    if let Some(url) = url {
        wish.url = url;
    }
    if let Some(secret) = secret {
        wish.secret = secret;
    }
    let id = before.map_or_else(|| own(device), |b| b.id);
    ask.core.save_webhook(id, Some(device.to_owned()), wish).await
}

/// The code to scan, or why there is none, which is no reason to say "no session".
async fn login(ask: &Ask, device: &str) -> Result<Login, ApiError> {
    ask.core.login(device).await.map_err(|e| ApiError::new(500, "NO_CODE", e.message))
}

/// Starts the number. One without a link gets a QR code, which `/session/qr` shows.
pub(super) async fn connect(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    if ask.core.is_online(&device) {
        return Err(ApiError::new(409, "ALREADY_CONNECTED", "already connected"));
    }
    let wanted = events(&ask, "subscribe");
    if !wanted.is_empty() && webhook_of(&ask.core, &device).await?.is_some() {
        keep(&ask, &device, None, Some(wanted.clone()), None).await?;
    }
    if ask.core.rests(&device) {
        ask.call("devices.start", json!({})).await?;
    }
    let jid = ask.core.device(&device).await?.jid;
    if jid.is_none() {
        login(&ask, &device).await?;
    }
    let webhook = webhook_of(&ask.core, &device).await?;
    let heard = if webhook.is_some() { heard(webhook.as_ref()) } else { wanted };
    Ok(json!({ "webhook": webhook.map(|w| w.wish.url).unwrap_or_default(), "jid": jid.unwrap_or_default(),
               "events": heard.join(","), "details": "Connected!" }))
}

pub(super) async fn disconnect(ask: Ask) -> Answer {
    if !runs(&ask.core, &ask.device()?) {
        return Err(ApiError::new(500, "NO_SESSION", "no session"));
    }
    ask.call("devices.stop", json!({})).await?;
    Ok(done("Disconnected"))
}

pub(super) async fn logout(ask: Ask) -> Answer {
    if ask.core.device(&ask.device()?).await?.jid.is_none() {
        return Err(ApiError::new(500, "NOT_LINKED", "could not logout as it was not logged in"));
    }
    ask.call("devices.logout", json!({})).await?;
    Ok(done("Logged out"))
}

/// The QR code that waits, if there is one.
fn waiting(core: &Core, device: &str) -> Result<String, ApiError> {
    match core.waiting_qr(device) {
        Some(qr) => Ok(crate::http::data_url(&qr.code)?),
        None => Ok(String::new()),
    }
}

pub(super) async fn qr(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    if !runs(&ask.core, &device) {
        return Err(ApiError::new(500, "NO_SESSION", "no session"));
    }
    match login(&ask, &device).await? {
        Login::Scan(qr) => {
            Ok(json!({ "QRCode": crate::http::data_url(&qr.code)?, "passkeyPending": false, "publicKey": null }))
        }
        Login::AlreadyLinked => Err(ApiError::new(500, "ALREADY_LINKED", "already logged in")),
    }
}

pub(super) async fn pair(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    let phone: String = need(&ask, "Phone")?.chars().filter(char::is_ascii_digit).collect();
    if !runs(&ask.core, &device) {
        return Err(ApiError::new(500, "NO_SESSION", "no session"));
    }
    match login(&ask, &device).await? {
        Login::Scan(_) => Ok(json!({ "LinkingCode": ask.core.pair_code(&device, &phone).await? })),
        Login::AlreadyLinked => Err(wrong("already paired")),
    }
}

/// A user as `/session/status` and `/admin/users` tell it, with everything a program reads there.
pub(super) async fn told(ask: &Ask, device: &str) -> Answer {
    let core = &*ask.core;
    // With its token somebody can do everything with the number, so only who may do that already sees it.
    let shows = ask.caller.may(Scope::Session).is_ok() && ask.caller.may(Scope::Send).is_ok();
    let (about, webhook) = (core.device(device).await?, webhook_of(core, device).await?);
    let proxy = core.own_proxy(device)?.map(|p| p.shown()).unwrap_or_default();
    let linked = about.jid.is_some();
    Ok(json!({
        "id": id_of(core, device), "name": device, "token": known_as(core, device).0.filter(|_| shows).unwrap_or_default(),
        "connected": core.is_online(device) || about.state == "connecting", "loggedIn": linked && core.is_online(device),
        "jid": about.jid.unwrap_or_default(), "webhook": webhook.as_ref().map_or("", |w| &w.wish.url),
        "events": heard(webhook.as_ref()).join(","), "qrcode": waiting(core, device)?, "expiration": 0,
        "proxy_url": proxy, "proxy_pool_id": "", "history": 0, "days_to_sync_history": 0,
        "proxy_config": { "enabled": !proxy.is_empty(), "proxy_url": proxy },
        "s3_config": { "enabled": false, "endpoint": "", "region": "", "bucket": "", "access_key": "***", "path_style": true,
                       "public_url": "", "media_delivery": "base64", "retention_days": 30 },
        "hmac_configured": webhook.is_some_and(|w| w.has_secret),
        "passkeyPending": false, "passkeyConfirmationPending": false, "publicKey": null,
    }))
}

pub(super) async fn status(ask: Ask) -> Answer {
    ask.caller.may(Scope::Read)?;
    told(&ask, &ask.device()?).await
}

pub(super) async fn set_proxy(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    if ask.core.is_online(&device) {
        return Err(wrong("cannot set proxy while connected. Please disconnect first"));
    }
    if ask.flag("enable") == Some(false) {
        ask.core.set_proxy(&device, None).await?;
        return Ok(done("Proxy disabled successfully"));
    }
    let url = ask.text("proxy_url").ok_or_else(|| wrong("missing proxy_url in payload"))?;
    ask.core.set_proxy(&device, Some(&url)).await?;
    Ok(json!({ "Details": "Proxy configured successfully", "ProxyURL": url }))
}

pub(super) async fn webhook(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let webhook = webhook_of(&ask.core, &ask.device()?).await?;
    Ok(json!({ "webhook": webhook.as_ref().map_or("", |w| &w.wish.url), "subscribe": heard(webhook.as_ref()) }))
}

/// Without a list the events stay as they are.
fn listed(ask: &Ask) -> Option<Vec<String>> {
    Some(events(ask, "events")).filter(|e| !e.is_empty())
}

pub(super) async fn set_webhook(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    let Some(url) = ask.text("webhookurl") else {
        return remove_webhook(ask).await.map(|_| json!({ "webhook": "" }));
    };
    let saved = keep(&ask, &device, Some(url), listed(&ask), None).await?;
    Ok(json!({ "webhook": saved.wish.url }))
}

pub(super) async fn change_webhook(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    let active = ask.is("active");
    let url = ask.text("webhook").filter(|_| active);
    let Some(url) = url else {
        remove_webhook(ask).await?;
        return Ok(json!({ "webhook": "", "events": null, "active": active }));
    };
    let wanted = listed(&ask);
    let saved = keep(&ask, &device, Some(url), wanted.clone(), None).await?;
    let events = wanted.map(|_| heard(Some(&saved)));
    Ok(json!({ "webhook": saved.wish.url, "events": events, "active": active }))
}

pub(super) async fn remove_webhook(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    if let Some(webhook) = webhook_of(&ask.core, &ask.device()?).await? {
        ask.core.remove_webhook(&webhook.id).await?;
    }
    Ok(done("Webhook and events deleted successfully"))
}

/// The key that signs, which needs a webhook to belong to.
async fn signs(ask: &Ask, key: Option<String>) -> Result<(), ApiError> {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    match webhook_of(&ask.core, &device).await? {
        Some(_) => keep(ask, &device, None, None, Some(key)).await.map(|_| ()),
        None if key.is_none() => Ok(()),
        None => Err(wrong("set a webhook first, the key belongs to it")),
    }
}

pub(super) async fn set_hmac(ask: Ask) -> Answer {
    let key = ask.text("hmac_key").ok_or_else(|| wrong("missing hmac_key in payload"))?;
    if key.len() < 32 {
        return Err(wrong("hmac_key must be at least 32 characters long"));
    }
    signs(&ask, Some(key)).await?;
    Ok(done("HMAC configuration saved successfully"))
}

pub(super) async fn hmac(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let webhook = webhook_of(&ask.core, &ask.device()?).await?;
    let key: Value = if webhook.is_some_and(|w| w.has_secret) { "***".into() } else { "".into() };
    Ok(json!({ "hmac_key": key }))
}

pub(super) async fn remove_hmac(ask: Ask) -> Answer {
    signs(&ask, None).await?;
    Ok(done("HMAC configuration deleted successfully"))
}
