//! `/api/sessions/*`: the numbers themselves, how they are linked and where their news goes.

use rusqlite::OptionalExtension;
use serde_json::{Value, json};

use super::message::{ours, theirs};
use super::{Answer, Ask, VERSION, event, object, word, wrong};
use crate::core::{ApiError, Core, Device, Login, NewDevice};
use crate::gowa::{known, rows};
use crate::ops::Scope;
use crate::webhook::{Form, Webhook, Wish, own};

/// The address its app uses and the metadata that stands in each event of a session.
pub(crate) fn kept(core: &Core, device: &str) -> (Option<String>, Value) {
    let sql = "SELECT address, metadata FROM instances WHERE device_id = ?1";
    let read = |r: &rusqlite::Row| Ok((r.get(0)?, r.get::<_, Option<String>>(1)?));
    let found = core.store.read_now(|c| c.prepare_cached(sql)?.query_row([device], read).optional());
    let (address, metadata) = found.ok().flatten().unwrap_or_default();
    (address, metadata.and_then(|m| serde_json::from_str(&m).ok()).unwrap_or_else(|| json!({})))
}

pub(crate) async fn keep(core: &Core, device: &str, address: &str, metadata: &Value) -> Result<(), ApiError> {
    let text = metadata.as_object().filter(|all| !all.is_empty()).map(|_| metadata.to_string());
    let row = (device.to_owned(), address.to_owned(), text);
    let sql = "INSERT INTO instances (device_id, address, metadata) VALUES (?1, ?2, ?3)
        ON CONFLICT DO UPDATE SET address = excluded.address, metadata = excluded.metadata";
    core.store.write(move |c| c.execute(sql, row)).await?;
    Ok(())
}

pub(super) fn status(core: &Core, d: &Device) -> &'static str {
    match d.state {
        _ if core.is_online(&d.id) => "WORKING",
        "logged_in" => "WORKING",
        _ if core.rests(&d.id) => "STOPPED",
        "connecting" if d.jid.is_none() => "SCAN_QR_CODE",
        _ if d.logged_out_at.is_some() => "FAILED",
        _ if d.jid.is_none() => "SCAN_QR_CODE",
        _ => "STARTING",
    }
}

fn me_of(d: &Device) -> Value {
    let me = |jid: &String| json!({ "id": theirs(jid), "lid": d.lid, "jid": jid, "pushName": d.name });
    d.jid.as_ref().map_or(Value::Null, me)
}

/// A webhook as it was written for WAHA. Events without a counterpart here are left out.
pub(crate) fn wished(theirs: &Value) -> Wish {
    let events: Vec<String> = serde_json::from_value(theirs["events"].clone()).unwrap_or_default();
    let every = events.iter().any(|e| e == "*");
    let retries = &theirs["retries"];
    let number = |name: &str| retries[name].as_u64().and_then(|n| u32::try_from(n).ok());
    let mut wish = Wish {
        url: word(&theirs["url"]).to_owned(),
        form: Form::Waha,
        events: events.into_iter().filter(|e| !every && event::is_event(e)).collect(),
        secret: theirs["hmac"]["key"].as_str().filter(|k| !k.is_empty()).map(str::to_owned),
        retries: number("attempts").map(|n| n.min(100)),
        retry_wait_seconds: number("delaySeconds").map(|n| n.clamp(1, 28_800)),
        retry_same_wait: retries["policy"] == "constant",
        ..Wish::default()
    };
    // Only events that never come: an empty list would mean all of them.
    wish.paused = wish.events.is_empty() && !every;
    for h in rows(theirs["customHeaders"].clone()) {
        if let (Some(name), Some(value)) = (h["name"].as_str(), h["value"].as_str()) {
            wish.headers.insert(name.to_owned(), value.to_owned());
        }
    }
    wish
}

fn webhook_told(w: &Webhook) -> Value {
    let wish = &w.wish;
    let events = if wish.events.is_empty() { json!(["*"]) } else { json!(wish.events) };
    let headers: Vec<Value> =
        wish.headers.iter().map(|(name, value)| json!({ "name": name, "value": value })).collect();
    let policy = if wish.retry_same_wait { "constant" } else { "exponential" };
    let retries = json!({ "attempts": wish.retries, "delaySeconds": wish.retry_wait_seconds, "policy": policy });
    json!({ "url": wish.url, "events": events, "hmac": null, "retries": known(retries), "customHeaders": headers })
}

async fn told(ask: &Ask, d: &Device) -> Answer {
    let (_, metadata) = kept(&ask.core, &d.id);
    let mut config = json!({ "metadata": metadata, "webhooks": [] });
    if ask.caller.may(Scope::Session).is_ok() {
        let all = ask.core.list_webhooks(Some(&d.id)).await?;
        config["webhooks"] = all.iter().filter(|w| w.wish.form == Form::Waha).map(webhook_told).collect();
    }
    let online = ask.core.is_online(&d.id);
    Ok(json!({
        "name": d.id, "status": status(&ask.core, d), "config": config, "me": me_of(d),
        "presence": if online { json!("online") } else { Value::Null }, "timestamps": { "activity": null },
        "assignedWorker": "", "engine": { "engine": "NOWEB" },
    }))
}

async fn found(ask: &Ask) -> Answer {
    let device = ask.device()?;
    told(ask, &ask.core.device(&device).await?).await
}

/// All webhooks of a session as they shall be. One with the same address stays the same one, with what waits for it.
async fn set_webhooks(ask: &Ask, device: &str, theirs: &[Value]) -> Result<(), ApiError> {
    let mut before = ask.core.list_webhooks(Some(device)).await?;
    before.retain(|w| w.wish.form == Form::Waha);
    for one in theirs {
        let mut wish = wished(one);
        let id = match before.iter().position(|w| w.wish.url == wish.url) {
            Some(at) => {
                let id = before.remove(at).id;
                // The key is never told, so a client that sends back what it read cannot know it.
                wish.secret = wish.secret.or(ask.core.webhook_wish(&id)?.secret);
                id
            }
            None if ask.core.webhook(&own(device)).is_err() => own(device),
            None => uuid::Uuid::new_v4().to_string(),
        };
        ask.core.save_webhook(id, Some(device.to_owned()), wish).await?;
    }
    for gone in before {
        ask.core.remove_webhook(&gone.id).await?;
    }
    Ok(())
}

async fn configure(ask: &Ask, device: &str, config: &Value) -> Result<(), ApiError> {
    keep(&ask.core, device, &ask.base, &config["metadata"]).await?;
    set_webhooks(ask, device, &rows(config["webhooks"].clone())).await?;
    if config["ignore"].is_object() {
        let ignore = config["ignore"].clone();
        ask.core
            .edit_device_settings(device, move |old| {
                let mut habits = old.clone();
                habits.ignore_statuses = ignore["status"] == true;
                habits.ignore_groups = ignore["groups"] == true;
                habits.ignore_channels = ignore["channels"] == true;
                Ok(habits)
            })
            .await?;
    }
    Ok(())
}

pub(super) async fn ping(_: Ask) -> Answer {
    Ok(json!({ "message": "pong" }))
}

pub(super) fn environment() -> Value {
    json!({ "version": VERSION, "engine": "NOWEB", "tier": "PLUS", "browser": null, "platform": "linux/x64", "worker": { "id": null } })
}

pub(super) async fn version(_: Ask) -> Answer {
    Ok(environment())
}

/// The names of the sessions this caller may see. One request names no session, so none is in it.
pub(super) async fn list(mut ask: Ask) -> Answer {
    ask.device = None;
    let all = ask.is("all");
    let mut out = Vec::new();
    for d in ask.own_devices().await? {
        let one = told(&ask, &ask.core.device(word(&d["id"])).await?).await?;
        if all || one["status"] != "STOPPED" {
            out.push(one);
        }
    }
    Ok(out.into())
}

pub(super) async fn get(ask: Ask) -> Answer {
    ask.caller.may(Scope::Read)?;
    found(&ask).await
}

pub(super) async fn me(ask: Ask) -> Answer {
    ask.caller.may(Scope::Read)?;
    Ok(me_of(&ask.core.device(&ask.device()?).await?))
}

pub(super) async fn profile(ask: Ask) -> Answer {
    ask.caller.may(Scope::Read)?;
    let d = ask.core.device(&super::working(&ask).await?).await?;
    Ok(json!({ "id": d.jid.as_deref().map(theirs), "name": d.name, "picture": d.picture_url }))
}

pub(super) async fn create(mut ask: Ask) -> Answer {
    ask.caller.may(Scope::Admin)?;
    let (name, config) = (ask.text("name"), object(&ask, "config"));
    let proxy = crate::moves::waha_proxy(&config["proxy"]);
    ask.device = name.clone();
    let d = ask.core.add_device(NewDevice { id: name, proxy, webhook: None }).await?;
    ask.device = Some(d.id.clone());
    // Half a session would keep its name in use.
    if let Err(e) = configure(&ask, &d.id, &config).await {
        ask.core.remove_device(&d.id, false).await?;
        return Err(e);
    }
    if ask.flag("start") == Some(false) {
        ask.call("devices.stop", json!({})).await?;
    } else {
        ask.core.login(&d.id).await?;
    }
    found(&ask).await
}

pub(super) async fn update(ask: Ask) -> Answer {
    ask.caller.may(Scope::Admin)?;
    let (device, config) = (ask.device()?, object(&ask, "config"));
    configure(&ask, &device, &config).await?;
    if let Some(proxy) = crate::moves::waha_proxy(&config["proxy"]) {
        ask.call("devices.set_proxy", json!({ "proxy": proxy })).await?;
    }
    found(&ask).await
}

pub(super) async fn delete(ask: Ask) -> Answer {
    match ask.call("devices.delete", json!({})).await {
        // It says the same whether there was one or not.
        Err(e) if e.code != "DEVICE_NOT_FOUND" => Err(e),
        _ => Ok(Value::Null),
    }
}

/// Runs it, and shows a QR code when no number is linked.
pub(super) async fn start(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    if ask.core.rests(&device) {
        ask.call("devices.start", json!({})).await?;
    }
    if ask.core.device(&device).await?.jid.is_none() {
        ask.core.login(&device).await?;
    }
    found(&ask).await
}

pub(super) async fn stop(ask: Ask) -> Answer {
    ask.call("devices.stop", json!({})).await?;
    found(&ask).await
}

pub(super) async fn restart(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let d = ask.core.device(&ask.device()?).await?;
    if d.jid.is_none() || ask.core.rests(&d.id) {
        return start(ask).await;
    }
    ask.core.reconnect(&d.id).await?;
    found(&ask).await
}

pub(super) async fn logout(ask: Ask) -> Answer {
    let d = ask.core.device(&ask.device()?).await?;
    if d.jid.is_some() {
        ask.call("devices.logout", json!({})).await?;
    }
    found(&ask).await
}

/// The old paths have the name of the session in the body.
fn named(mut ask: Ask) -> Result<Ask, ApiError> {
    ask.device = Some(ask.text("name").ok_or_else(|| wrong("Session name is required"))?);
    Ok(ask)
}

pub(super) async fn start_named(ask: Ask) -> Answer {
    let ask = named(ask)?;
    match ask.device() {
        Err(e) if e.code == "DEVICE_NOT_FOUND" => create(ask).await,
        _ => {
            if object(&ask, "config").is_object() {
                configure(&ask, &ask.device()?, &object(&ask, "config")).await?;
            }
            start(ask).await
        }
    }
}

pub(super) async fn stop_named(ask: Ask) -> Answer {
    let ask = named(ask)?;
    if ask.is("logout") {
        return delete(ask).await;
    }
    stop(ask).await.map(|_| Value::Null)
}

pub(super) async fn logout_named(ask: Ask) -> Answer {
    delete(named(ask)?).await
}

pub(super) async fn qr(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let d = ask.core.device(&ask.device()?).await?;
    let no_code = || ApiError::new(422, "SESSION_NOT_SCANNING", status(&ask.core, &d));
    if ask.core.rests(&d.id) {
        return Err(no_code());
    }
    let Login::Scan(qr) = ask.core.login(&d.id).await? else { return Err(no_code()) };
    if ask.text("format").as_deref() == Some("raw") {
        return Ok(json!({ "value": qr.code }));
    }
    let picture = crate::http::data_url(&qr.code)?;
    Ok(json!({ "mimetype": "image/png", "data": picture.split_once(',').map(|(_, bytes)| bytes) }))
}

pub(super) async fn code(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let (device, number) = (ask.device()?, ask.need("phoneNumber")?);
    ask.core.login(&device).await?;
    let number = ours(&number);
    let code = ask.core.pair_code(&device, number.split('@').next().unwrap_or(&number)).await?;
    Ok(json!({ "code": code }))
}
