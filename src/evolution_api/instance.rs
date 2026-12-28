//! `/instance/*`, `/webhook/*` and `/settings/*`: the numbers themselves, where their news goes and how they behave.

use rusqlite::OptionalExtension;
use serde_json::{Value, json};

use super::chats::time;
use super::event;
use super::send::online;
use super::{Answer, Ask, address, object, word, wrong};
use crate::core::{ApiError, Core, Login, now};
use crate::gowa::{known, rows};
use crate::ops::Scope;
use crate::rules::DeviceSettings;
use crate::webhook::{Form, Webhook, Wish, own, rfc3339};

/// The files that its webhooks carry along go up to this size.
const FILES_MB: u32 = 50;

/// The token of an instance when it was made or moved here, and the address its app uses.
pub(crate) fn known_as(core: &Core, device: &str) -> (Option<String>, Option<String>) {
    let sql = "SELECT unseal(token), address FROM instances WHERE device_id = ?1";
    let read = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?));
    let found = core.store.read_now(|c| c.prepare_cached(sql)?.query_row([device], read).optional());
    found.ok().flatten().unwrap_or_default()
}

impl Core {
    pub(crate) async fn keep_instance(&self, device: &str, token: Option<&str>, address: &str) -> Result<(), ApiError> {
        let row = (device.to_owned(), token.map(str::to_owned), address.to_owned());
        let sql = "INSERT INTO instances (device_id, token, address) VALUES (?1, seal(?2), ?3)
            ON CONFLICT DO UPDATE SET token = coalesce(excluded.token, token), address = excluded.address";
        self.store.write(move |c| c.execute(sql, row)).await?;
        Ok(())
    }
}

/// `connecting` while a QR code waits or a connection comes back by itself.
fn doing(state: &str) -> &'static str {
    match state {
        "logged_in" => "open",
        "connecting" => "connecting",
        _ => "close",
    }
}

fn state_of(ask: &Ask, name: &str, state: &str) -> Value {
    let state = if ask.core.is_online(name) { "open" } else { doing(state) };
    json!({ "instance": { "instanceName": name, "state": state } })
}

/// How a device behaves, under the names of Evolution API.
fn habits(s: &DeviceSettings) -> Value {
    json!({
        "rejectCall": s.reject_calls, "msgCall": s.reject_call_reply.as_deref().unwrap_or_default(),
        "groupsIgnore": s.ignore_groups, "alwaysOnline": s.show_online, "readMessages": s.mark_read,
        "readStatus": !s.ignore_statuses, "syncFullHistory": s.history_days.is_some_and(|days| days >= 365),
        "wavoipToken": "",
    })
}

/// The settings of an instance on top of what a device does already.
pub(crate) fn behaving(theirs: &Value, mut s: DeviceSettings) -> DeviceSettings {
    let on = |name: &str| theirs[name] == true;
    s.reject_calls = on("rejectCall");
    s.reject_call_reply = theirs["msgCall"].as_str().filter(|t| !t.trim().is_empty()).map(str::to_owned);
    s.ignore_groups = on("groupsIgnore");
    s.show_online = on("alwaysOnline");
    s.mark_read = on("readMessages");
    s.ignore_statuses = !on("readStatus");
    // All that a phone hands over, or as much as WhatsApp chooses.
    s.history_days = on("syncFullHistory").then_some(1095);
    s
}

/// A webhook as it was written for Evolution API. Events without a counterpart here are left out.
pub(crate) fn wished(
    url: &str,
    enabled: bool,
    headers: &Value,
    by_events: bool,
    files: bool,
    events: &[String],
) -> Wish {
    let mut wish = Wish {
        url: url.to_owned(),
        paused: !enabled,
        form: Form::EvolutionApi,
        event_in_address: by_events,
        embed_files_mb: if files { FILES_MB } else { 0 },
        events: events.iter().filter(|e| event::is_event(e)).cloned().collect(),
        ..Wish::default()
    };
    // Only events that never come: an empty list would mean all of them.
    wish.paused |= wish.events.is_empty() && !events.is_empty();
    for (name, value) in headers.as_object().into_iter().flatten() {
        // It signs a token of its own with this one, which we do not have.
        if let Some(value) = value.as_str().filter(|_| name != "jwt_key") {
            wish.headers.insert(name.clone(), value.to_owned());
        }
    }
    wish
}

fn read_webhook(theirs: &Value) -> Wish {
    let events: Vec<String> = serde_json::from_value(theirs["events"].clone()).unwrap_or_default();
    let on = |name: &str| theirs[name] == true;
    wished(word(&theirs["url"]), theirs["enabled"] != false, &theirs["headers"], on("byEvents"), on("base64"), &events)
}

fn webhook_told(device: &str, w: &Webhook) -> Value {
    let created = rfc3339(w.created_at);
    json!({
        "id": w.id, "url": w.wish.url, "headers": w.wish.headers, "enabled": !w.wish.paused, "events": w.wish.events,
        "webhookByEvents": w.wish.event_in_address, "webhookBase64": w.wish.embed_files_mb > 0,
        "createdAt": created, "updatedAt": created, "instanceId": device,
    })
}

/// The code to scan, or to type when a phone number was given.
async fn code(ask: &Ask, device: &str) -> Result<Option<Value>, ApiError> {
    let Login::Scan(qr) = ask.core.login(device).await? else { return Ok(None) };
    let typed = match ask.text("number") {
        Some(number) => Some(ask.core.pair_code(device, &address(&number)).await?),
        None => None,
    };
    Ok(Some(json!({ "pairingCode": typed, "code": qr.code, "base64": crate::http::data_url(&qr.code)?, "count": 1 })))
}

pub(super) async fn create(ask: Ask) -> Answer {
    ask.caller.may(Scope::Admin)?;
    let (name, kind) = (ask.need("instanceName")?, ask.text("integration").unwrap_or_default());
    if !matches!(kind.as_str(), "" | "WHATSAPP-BAILEYS") {
        return Err(wrong(format!(
            "Invalid integration. WavePost links a number of the official API with POST /v1/devices/{name}/cloud."
        )));
    }
    let given = &object(&ask, "webhook");
    let webhook = given["url"].as_str().filter(|url| !url.trim().is_empty()).map(|_| read_webhook(given));
    let proxy = ask.text("proxyHost").map(|host| {
        let part = |name: &str| ask.text(name).unwrap_or_default();
        json!({ "protocol": part("proxyProtocol"), "host": host, "port": part("proxyPort"),
                "username": part("proxyUsername"), "password": part("proxyPassword") })
    });
    let proxy = proxy.as_ref().and_then(crate::moves::proxy_address);
    let device = ask.core.add_device(crate::core::NewDevice { id: Some(name), proxy, webhook }).await?.id;
    let token = ask.text("token").unwrap_or_else(|| uuid::Uuid::new_v4().to_string().to_uppercase());
    let theirs = Value::Object(ask.fields.clone());
    let done = async {
        ask.core.access.keep(&ask.core.store, crate::access::Key::of_device(&device), &token).await?;
        ask.core.keep_instance(&device, Some(&token), &ask.base).await?;
        ask.core.set_device_settings(&device, behaving(&theirs, ask.core.device_settings(&device)?)).await
    };
    let settings = match done.await {
        Ok(settings) => settings,
        // Half an instance would keep its name in use.
        Err(e) => {
            ask.core.remove_device(&device, false).await?;
            return Err(e);
        }
    };
    if ask.text("chatwootUrl").is_some() {
        connect_chatwoot(&ask, &device).await?;
    }
    let mut answer = json!({
        "instance": {
            "instanceName": device, "instanceId": device, "integration": "WHATSAPP-BAILEYS", "webhookWaBusiness": null,
            "accessTokenWaBusiness": "", "status": "close",
        },
        "hash": token,
        "webhook": known(json!({
            "webhookUrl": given["url"], "webhookHeaders": given["headers"], "webhookByEvents": given["byEvents"],
            "webhookBase64": given["base64"],
        })),
        "websocket": {}, "rabbitmq": {}, "nats": {}, "sqs": {}, "settings": habits(&settings),
    });
    if ask.is("qrcode") {
        answer["qrcode"] = code(&ask, &device).await?.unwrap_or_default();
        answer["instance"]["status"] = "connecting".into();
    }
    Ok(answer)
}

/// Evolution API makes the inbox together with the instance when these fields are there.
async fn connect_chatwoot(ask: &Ask, device: &str) -> Result<(), ApiError> {
    let account = ask.number("chatwootAccountId")?;
    let wish = json!({
        "url": ask.text("chatwootUrl"), "account_id": account, "token": ask.text("chatwootToken"), "gateway": ask.base,
        "inbox_name": ask.text("chatwootNameInbox").unwrap_or_else(|| device.to_owned()),
        "sign": ask.is("chatwootSignMsg"), "pending": ask.is("chatwootConversationPending"),
        "new_conversation": !ask.is("chatwootReopenConversation"),
    });
    ask.call("chatwoot.connect", wish).await.map(|_| ())
}

/// It answers with success also when this fails, and its clients look at `error`.
fn failed(e: &ApiError) -> Value {
    json!({ "error": true, "message": e.message })
}

pub(super) async fn connect(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    Ok(match code(&ask, &device).await {
        Ok(Some(code)) => code,
        Ok(None) => state_of(&ask, &device, word(&ask.call("devices.get", json!({})).await?["state"])),
        Err(e) => failed(&e),
    })
}

pub(super) async fn state(ask: Ask) -> Answer {
    let device = ask.call("devices.get", json!({})).await?;
    Ok(state_of(&ask, word(&device["id"]), word(&device["state"])))
}

pub(super) async fn list(ask: Ask) -> Answer {
    let wanted = ask.text("instanceId").or_else(|| ask.text("instanceName"));
    let number = ask.text("number").map(|n| address(&n));
    let user = |d: &Value| word(&d["jid"]).split('@').next().unwrap_or_default().to_owned();
    let mut found = rows(ask.call("devices.list", json!({})).await?);
    found.retain(|d| wanted.as_ref().is_none_or(|w| d["id"] == **w) && number.as_ref().is_none_or(|n| user(d) == *n));
    if let Some(name) = wanted.filter(|_| found.is_empty()) {
        return Err(ApiError::new(404, "INSTANCE_NOT_FOUND", format!("Instance \"{name}\" not found")));
    }
    let shows = ask.caller.may(Scope::Admin).is_ok();
    let mut out = Vec::new();
    for d in found {
        let name = word(&d["id"]).to_owned();
        let mut one = ask.clone();
        one.device = Some(name.clone());
        let count = |op: &'static str, more: Value| {
            let one = &one;
            async move { one.call(op, more).await.map(|found| found["total"].as_i64().unwrap_or(0)) }
        };
        let (messages, contacts, chats) = tokio::try_join!(
            count("messages.list", json!({ "count": true, "limit": 1 })),
            count("contacts.list", json!({ "limit": 1 })),
            count("chats.list", json!({ "limit": 1 })),
        )?;
        let created = time(&d["created_at"]);
        let mut setting = habits(&ask.core.device_settings(&name)?);
        for (field, value) in [
            ("id", json!(name)),
            ("instanceId", json!(name)),
            ("createdAt", created.clone()),
            ("updatedAt", created.clone()),
        ] {
            setting[field] = value;
        }
        out.push(json!({
            "id": name, "name": name, "connectionStatus": state_of(&ask, &name, word(&d["state"]))["instance"]["state"],
            "ownerJid": d["jid"], "profileName": d["name"], "profilePicUrl": d["picture_url"],
            "integration": if d["connection"] == "cloud" { "WHATSAPP-BUSINESS" } else { "WHATSAPP-BAILEYS" },
            "number": d["jid"].is_string().then(|| user(&d)), "businessId": null,
            "token": known_as(&ask.core, &name).0.filter(|_| shows), "clientName": "wavepost",
            "disconnectionReasonCode": d["logged_out_at"].is_i64().then_some(401), "disconnectionObject": null,
            "disconnectionAt": time(&d["logged_out_at"]), "createdAt": created, "updatedAt": created, "Chatwoot": null,
            "Proxy": null, "Rabbitmq": null, "Nats": null, "Sqs": null, "Websocket": null, "Setting": setting,
            "_count": { "Message": messages, "Contact": contacts, "Chat": chats },
        }));
    }
    Ok(out.into())
}

pub(super) async fn restart(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    if ask.core.device(&device).await?.jid.is_none() {
        return connect(ask).await;
    }
    if let Err(e) = ask.core.reconnect(&device).await {
        return Ok(failed(&e));
    }
    let state = if ask.core.is_online(&device) { "open" } else { "connecting" };
    Ok(json!({ "instance": { "instanceName": device, "status": state } }))
}

fn over(message: &str) -> Value {
    json!({ "status": "SUCCESS", "error": false, "response": { "message": message } })
}

pub(super) async fn logout(ask: Ask) -> Answer {
    let device = ask.device()?;
    if ask.core.device(&device).await?.jid.is_none() {
        return Err(ApiError::new(400, "NOT_LINKED", format!("The \"{device}\" instance is not connected")));
    }
    ask.call("devices.logout", json!({})).await?;
    Ok(over("Instance logged out"))
}

pub(super) async fn delete(ask: Ask) -> Answer {
    ask.call("devices.delete", json!({})).await?;
    Ok(over("Instance deleted"))
}

pub(super) async fn presence(ask: Ask) -> Answer {
    online(&ask)?;
    let wanted = ask.need("presence")?;
    let ours = if wanted == "unavailable" { "offline" } else { "online" };
    ask.call("profile.presence", json!({ "presence": ours })).await?;
    Ok(json!({ "presence": wanted }))
}

/// Whoever may link a number may say where its news goes, as when a device is made.
pub(super) async fn set_webhook(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    ask.caller.may(Scope::Read)?;
    let (device, given) = (ask.device()?, object(&ask, "webhook"));
    let mut wish = read_webhook(&given);
    let id = own(&device);
    if wish.url.trim().is_empty() {
        // Without an address there is nothing to keep, but its clients turn a webhook off this way.
        if ask.core.webhook(&id).is_ok() {
            ask.core.remove_webhook(&id).await?;
        }
        return Ok(webhook_told(
            &device,
            &Webhook::new(id, Some(device.clone()), Wish { paused: true, ..wish }, now()),
        ));
    }
    // The secret that signs the events is one of ours, so a client of Evolution API cannot send it again.
    let before = ask.core.webhook_wish(&id).unwrap_or_default();
    wish.secret = before.secret.filter(|_| before.url == wish.url);
    ask.core.keep_instance(&device, None, &ask.base).await?;
    let saved = ask.core.save_webhook(id, Some(device.clone()), wish).await?;
    Ok(webhook_told(&device, &saved))
}

pub(super) async fn webhook(ask: Ask) -> Answer {
    ask.caller.may(Scope::Session)?;
    let device = ask.device()?;
    Ok(ask.core.webhook(&own(&device)).map_or(Value::Null, |w| webhook_told(&device, &w)))
}

pub(super) async fn set_settings(ask: Ask) -> Answer {
    ask.caller.may(Scope::Manage)?;
    let device = ask.device()?;
    let new = behaving(&Value::Object(ask.fields.clone()), ask.core.device_settings(&device)?);
    let settings = ask.core.set_device_settings(&device, new).await?;
    Ok(json!({ "settings": { "instanceName": device, "settings": habits(&settings) } }))
}

pub(super) async fn settings(ask: Ask) -> Answer {
    ask.caller.may(Scope::Read)?;
    Ok(habits(&ask.core.device_settings(&ask.device()?)?))
}
