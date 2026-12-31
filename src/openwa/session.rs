//! `/api/sessions/*`: the numbers themselves, how they are linked, and the webhooks of each.

use rusqlite::OptionalExtension;
use serde_json::{Value, json};

use super::{Answer, Ask, VERSION, event, word, wrong};
use crate::core::{ApiError, Core, Device, Login, NewDevice, now};
use crate::gowa::{known, rows};
use crate::ops::Scope;
use crate::waha::session::{keep as keep_address, kept};
use crate::webhook::{Form, Webhook, Wish, rfc3339};

/// The id its clients use for a number that was moved here. Another one is called as the device itself.
pub(crate) fn id_of(core: &Core, device: &str) -> String {
    let sql = "SELECT old_id FROM instances WHERE device_id = ?1";
    let read = |r: &rusqlite::Row| r.get::<_, Option<String>>(0);
    let found = core.store.read_now(|c| c.prepare_cached(sql)?.query_row([device], read).optional());
    found.ok().flatten().flatten().unwrap_or_else(|| device.to_owned())
}

/// The device behind such an id.
pub(crate) fn device_of(core: &Core, id: &str) -> String {
    let sql = "SELECT device_id FROM instances WHERE old_id = ?1";
    let found = core.store.read_now(|c| c.prepare_cached(sql)?.query_row([id], |r| r.get(0)).optional());
    found.ok().flatten().unwrap_or_else(|| id.to_owned())
}

pub(crate) async fn keep(core: &Core, device: &str, old_id: String) -> Result<(), ApiError> {
    let row = (device.to_owned(), old_id);
    core.store.write(move |c| c.execute("UPDATE instances SET old_id = ?2 WHERE device_id = ?1", row)).await?;
    Ok(())
}

pub(super) fn status(d: &Device, online: bool) -> &'static str {
    match d.state {
        _ if online => "ready",
        "connecting" if d.jid.is_none() => "qr_ready",
        "connecting" => "initializing",
        _ if d.jid.is_none() && d.logged_out_at.is_none() => "created",
        _ => "disconnected",
    }
}

/// Whether somebody started it. One that shows no code and has no number waits for that.
pub(super) fn runs(core: &Core, d: &Device) -> bool {
    !core.rests(&d.id) && (d.jid.is_some() || d.state == "connecting")
}

fn told(core: &Core, d: &Device) -> Value {
    let phone = d.jid.as_deref().and_then(|jid| jid.split(['@', ':']).next());
    let made = rfc3339(d.created_at);
    let online = core.is_online(&d.id);
    known(json!({
        "id": id_of(core, &d.id), "name": d.id, "status": status(d, online), "phone": phone, "pushName": d.name,
        "lastActive": online.then(|| rfc3339(now())), "createdAt": made, "updatedAt": made,
        "engineLoaded": runs(core, d),
    }))
}

async fn found(ask: &Ask) -> Answer {
    Ok(told(&ask.core, &ask.core.device(&ask.device()?).await?))
}

pub(super) async fn health(_: Ask) -> Answer {
    Ok(json!({ "status": "ok", "timestamp": rfc3339(now()), "version": VERSION }))
}

pub(super) async fn list(mut ask: Ask) -> Answer {
    ask.device = None;
    let (skip, take) = (ask.number("offset")?.unwrap_or(0).max(0), ask.number("limit")?.unwrap_or(100).max(1));
    let name = ask.text("name");
    let mut out = Vec::new();
    for d in ask.own_devices().await? {
        if name.as_ref().is_none_or(|n| d["id"] == **n) {
            out.push(told(&ask.core, &ask.core.device(word(&d["id"])).await?));
        }
    }
    Ok(out.into_iter().skip(skip as usize).take(take as usize).collect())
}

pub(super) async fn get(ask: Ask) -> Answer {
    ask.caller.may(Scope::Read)?;
    found(&ask).await
}

/// Making a session does not start it.
pub(super) async fn create(mut ask: Ask) -> Answer {
    ask.caller.may(Scope::Admin)?;
    let name = ask.need("name")?;
    let fits = (3..=50).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    if !fits {
        return Err(wrong("name must be 3 to 50 letters, digits and hyphens"));
    }
    let new = NewDevice { id: Some(name.clone()), proxy: ask.text("proxyUrl"), webhook: None };
    let made = ask.core.add_device(new).await.map_err(|e| {
        if e.code != "DEVICE_ALREADY_EXISTS" {
            return e;
        }
        ApiError::new(409, "DEVICE_ALREADY_EXISTS", format!("Session with name '{name}' already exists"))
    })?;
    ask.device = Some(made.id.clone());
    keep_address(&ask.core, &made.id, &ask.base, &Value::Null).await?;
    if ask.fields.get("config").is_some_and(|c| c["autoRejectCalls"] == true) {
        ask.core
            .edit_device_settings(&made.id, |old| {
                let mut habits = old.clone();
                habits.reject_calls = true;
                Ok(habits)
            })
            .await?;
    }
    found(&ask).await
}

pub(super) async fn delete(ask: Ask) -> Answer {
    ask.call("devices.delete", json!({})).await.map(|_| Value::Null)
}

/// Runs it, and shows a QR code when no number is linked.
pub(super) async fn start(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    let before = ask.core.device(&device).await?;
    if ask.core.is_online(&device) {
        return Err(wrong("Session is already started"));
    }
    if ask.core.rests(&device) {
        ask.call("devices.start", json!({})).await?;
    }
    if before.jid.is_none() {
        ask.core.login(&device).await?;
    }
    found(&ask).await
}

pub(super) async fn stop(ask: Ask) -> Answer {
    ask.call("devices.stop", json!({})).await?;
    found(&ask).await
}

pub(super) async fn logout(ask: Ask) -> Answer {
    if ask.core.device(&ask.device()?).await?.jid.is_some() {
        ask.call("devices.logout", json!({})).await?;
    }
    found(&ask).await
}

/// Only a session that was started has a code to scan.
async fn scanning(ask: &Ask) -> Result<(String, String), ApiError> {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    if !runs(&ask.core, &ask.core.device(&device).await?) {
        let text = "Session is not started. Call POST /sessions/:sessionId/start first.";
        return Err(ApiError::new(400, "NOT_STARTED", text));
    }
    match ask.core.login(&device).await? {
        Login::Scan(qr) => Ok((device, qr.code)),
        _ => Err(wrong("Session is already authenticated")),
    }
}

pub(super) async fn qr(ask: Ask) -> Answer {
    let (_, code) = scanning(&ask).await?;
    Ok(json!({ "qrCode": crate::http::data_url(&code)?, "status": "qr_ready" }))
}

pub(super) async fn code(ask: Ask) -> Answer {
    let number: String = ask.need("phoneNumber")?.chars().filter(char::is_ascii_digit).collect();
    let (device, _) = scanning(&ask).await?;
    Ok(json!({ "pairingCode": ask.core.pair_code(&device, &number).await?, "status": "qr_ready" }))
}

/// A webhook as it was written for OpenWA, with the names of its events.
pub(crate) fn wished(url: String, events: Vec<String>) -> Wish {
    let every = events.iter().any(|e| e == "*");
    let events: Vec<String> = events.into_iter().filter(|e| !every && event::is_event(e)).collect();
    // Only events that never come: an empty list would mean all of them. Files up to 1 MB come inside, as they do there.
    Wish { url, form: Form::Openwa, paused: events.is_empty() && !every, events, embed_files_mb: 1, ..Wish::default() }
}

/// The wish behind a request, over the one before it.
fn wish(ask: &Ask, before: Option<Wish>) -> Result<Wish, ApiError> {
    if ask.fields.get("filters").is_some_and(|f| !rows(f["conditions"].clone()).is_empty()) {
        return Err(wrong("filters are not supported. Choose events, or set the chats of the webhook in WavePost"));
    }
    let events = ask.list("events");
    if let Some(odd) = events.iter().find(|e| *e != "*" && !event::is_known(e)) {
        return Err(wrong(format!("each value in events must be one of the known events, not {odd}")));
    }
    let new = before.is_none();
    let mut wish = before.unwrap_or_else(|| wished(String::new(), vec!["message.received".into()]));
    if !events.is_empty() {
        let named = wished(String::new(), events);
        (wish.events, wish.paused) = (named.events, named.paused);
    }
    if let Some(url) = ask.text("url") {
        wish.url = url;
    } else if new {
        return Err(wrong("url must be a URL address"));
    }
    if ask.fields.contains_key("secret") {
        wish.secret = ask.text("secret");
    }
    if let Some(headers) = ask.fields.get("headers").filter(|h| h.is_object()) {
        wish.headers = serde_json::from_value(headers.clone()).map_err(|_| wrong("headers must be texts"))?;
    }
    if let Some(active) = ask.flag("active") {
        wish.paused = !active;
    }
    if let Some(most) = ask.number("retryCount")? {
        wish.retries = Some(most.clamp(0, 5) as u32);
    } else if new {
        (wish.retries, wish.retry_wait_seconds) = (Some(3), Some(5));
    }
    Ok(wish)
}

fn webhook_told(id: &str, w: &Webhook) -> Value {
    let events = if w.wish.events.is_empty() { json!(["*"]) } else { json!(w.wish.events) };
    let made = rfc3339(w.created_at);
    json!({ "id": w.id, "sessionId": id, "url": w.wish.url, "events": events, "filters": null, "active": !w.wish.paused,
            "retryCount": w.wish.retries.unwrap_or(3), "lastTriggeredAt": null, "createdAt": made, "updatedAt": made })
}

async fn own(ask: &Ask) -> Result<(String, Vec<Webhook>), ApiError> {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    let mut all = ask.core.list_webhooks(Some(&device)).await?;
    all.retain(|w| w.wish.form == Form::Openwa);
    Ok((id_of(&ask.core, &device), all))
}

/// The one a request names, if it belongs to this session.
async fn one(ask: &Ask) -> Result<(String, Webhook), ApiError> {
    let (session, all) = own(ask).await?;
    let id = ask.need("id")?;
    let found = all.into_iter().find(|w| w.id == id);
    let missing = || ApiError::new(404, "WEBHOOK_NOT_FOUND", format!("Webhook with id '{id}' not found"));
    Ok((session, found.ok_or_else(missing)?))
}

pub(super) async fn webhooks(ask: Ask) -> Answer {
    let (session, all) = own(&ask).await?;
    Ok(all.iter().map(|w| webhook_told(&session, w)).collect())
}

pub(super) async fn webhook(ask: Ask) -> Answer {
    let (session, found) = one(&ask).await?;
    Ok(webhook_told(&session, &found))
}

pub(super) async fn add_webhook(ask: Ask) -> Answer {
    let device = ask.device()?;
    let session = own(&ask).await?.0;
    let (_, metadata) = kept(&ask.core, &device);
    keep_address(&ask.core, &device, &ask.base, &metadata).await?;
    let id = uuid::Uuid::new_v4().to_string();
    let saved = ask.core.save_webhook(id, Some(device), wish(&ask, None)?).await?;
    Ok(webhook_told(&session, &saved))
}

pub(super) async fn change_webhook(ask: Ask) -> Answer {
    let (session, before) = one(&ask).await?;
    let wish = wish(&ask, Some(ask.core.webhook_wish(&before.id)?))?;
    let saved = ask.core.save_webhook(before.id, Some(ask.device()?), wish).await?;
    Ok(webhook_told(&session, &saved))
}

pub(super) async fn remove_webhook(ask: Ask) -> Answer {
    let (_, found) = one(&ask).await?;
    ask.core.remove_webhook(&found.id).await.map(|()| Value::Null)
}

pub(super) async fn test_webhook(ask: Ask) -> Answer {
    let (_, found) = one(&ask).await?;
    let heard = ask.core.test_webhook(&found.id).await?;
    Ok(known(json!({ "success": heard.ok, "statusCode": heard.status, "error": heard.error })))
}
