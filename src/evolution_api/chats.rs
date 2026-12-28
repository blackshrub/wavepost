//! `/chat/*`: looking numbers up, reading what is stored and what can be done with a message.

use std::time::Duration;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use serde_json::{Value, json};

use super::message::{key, source, status, written};
use super::send::{online, told};
use super::{Answer, Ask, address, object, word, wrong};
use crate::core::{ApiError, now};
use crate::gowa::{known, rows};
use crate::schedule::moment;
use crate::webhook::rfc3339;

/// The most rows of one answer.
const MOST: usize = 1000;

/// Its kinds, and what we call them when somebody looks for one of them.
const KINDS: [(&str, &str); 16] = [
    ("conversation", "text"),
    ("imageMessage", "image"),
    ("videoMessage", "video"),
    ("ptvMessage", "video_note"),
    ("audioMessage", "voice"),
    ("audioMessage", "audio"),
    ("documentMessage", "document"),
    ("stickerMessage", "sticker"),
    ("locationMessage", "location"),
    ("liveLocationMessage", "live_location"),
    ("contactMessage", "contacts"),
    ("contactsArrayMessage", "contacts"),
    ("pollCreationMessageV3", "poll"),
    ("listMessage", "list"),
    ("listResponseMessage", "choice"),
    ("buttonsResponseMessage", "choice"),
];

/// Unix seconds as Evolution API writes times.
pub(super) fn time(value: &Value) -> Value {
    value.as_i64().map_or(Value::Null, |at| rfc3339(at).into())
}

/// Goes through a list of ours page after page until there is enough.
pub(crate) async fn gathered(
    ask: &Ask,
    op: &str,
    field: &str,
    mut wanted: Value,
    skip: usize,
    take: usize,
) -> Result<Vec<Value>, ApiError> {
    let mut all = Vec::new();
    while all.len() < take {
        let page = (take - all.len()).min(200);
        wanted["limit"] = page.into();
        wanted["offset"] = (skip + all.len()).into();
        let found = rows(ask.call(op, wanted.clone()).await?[field].take());
        let last = found.len() < page;
        all.extend(found);
        if last {
            break;
        }
    }
    Ok(all)
}

pub(super) async fn numbers(ask: Ask) -> Answer {
    online(&ask)?;
    let asked = ask.list("numbers");
    if asked.is_empty() {
        return Err(wrong("instance requires property \"numbers\""));
    }
    let device = ask.device()?;
    let (groups, people): (Vec<&String>, Vec<&String>) = asked.iter().partition(|n| address(n).ends_with("@g.us"));
    let mut out: Vec<Value> = groups
        .into_iter()
        .map(|n| (n, address(n)))
        .map(|(n, id)| json!({ "jid": id, "exists": true, "number": n, "name": ask.core.name_of(&device, &id) }))
        .collect();
    if !people.is_empty() {
        let phones: Vec<String> = people.iter().map(|n| address(n)).collect();
        let found = rows(ask.call("contacts.check", json!({ "phones": phones })).await?);
        out.extend(people.iter().zip(phones).enumerate().map(|(at, (number, phone))| {
            let digits = phone.split('@').next().unwrap_or_default().to_owned();
            // WhatsApp may leave one out, so the answer is looked up by its number first.
            let same = |c: &&Value| [&c["id"], &c["phone"]].iter().any(|v| word(v).split('@').next() == Some(&digits));
            let one = found.iter().find(same).or_else(|| found.get(at).filter(|_| found.len() == people.len()));
            let there = one.is_some_and(|c| c["on_whatsapp"] == true);
            let jid = one.and_then(|c| c["id"].as_str()).map_or(format!("{digits}@s.whatsapp.net"), str::to_owned);
            json!({
                "jid": jid, "exists": there, "number": number, "name": ask.core.name_of(&device, &jid),
                "lid": one.map(|c| c["lid"].clone()),
            })
        }));
    }
    Ok(known(out.into()))
}

/// The bounds of a time in `where`, as Unix seconds.
fn between(wanted: &Value) -> Result<(Option<i64>, Option<i64>), ApiError> {
    let read = |name: &str| wanted["messageTimestamp"][name].as_str().map(|t| moment(t, None)).transpose();
    Ok((read("gte")?, read("lte")?))
}

pub(super) async fn chats(ask: Ask) -> Answer {
    let (device, wanted) = (ask.device()?, object(&ask, "where"));
    let (since, until) = between(&wanted)?;
    let take = ask.number("take")?.map_or(MOST, |n| n.clamp(1, MOST as i64) as usize);
    let skip = ask.number("skip")?.unwrap_or(0).max(0) as usize;
    let found = match wanted["remoteJid"].as_str().filter(|c| !c.is_empty()) {
        Some(chat) => match ask.call("chats.get", json!({ "chat": address(chat) })).await {
            Ok(chat) => vec![chat],
            Err(e) if e.status == 404 => Vec::new(),
            Err(e) => return Err(e),
        },
        None => gathered(&ask, "chats.list", "chats", json!({}), skip, take).await?,
    };
    let mut out = Vec::new();
    for chat in found {
        let at = chat["last_at"].as_i64();
        if at.is_none_or(|at| since.is_some_and(|s| at < s) || until.is_some_and(|u| at > u))
            && (since.or(until)).is_some()
        {
            continue;
        }
        let id = word(&chat["id"]);
        let last = ask.call("messages.list", json!({ "chat": id, "limit": 1 })).await?["messages"][0].take();
        let last = (!last.is_null()).then(|| {
            let mut last = told(&ask, &device, &last);
            last["id"] = last["key"]["id"].clone();
            last["participant"] = last["key"]["participant"].clone();
            last["sessionId"] = device.clone().into();
            last
        });
        // Whoever wrote within a day can be answered freely on the official API, which is what the window is about.
        let starts = at.filter(|_| chat["last_from_me"] == false);
        let mut one = json!({
            "id": id, "remoteJid": id, "pushName": chat["name"], "profilePicUrl": chat["picture_url"],
            "updatedAt": time(&chat["last_at"]), "windowStart": starts.map(rfc3339),
            "windowExpires": starts.map(|at| rfc3339(at + 86400)), "windowActive": starts.is_some_and(|at| at + 86400 > now()),
            "unreadCount": chat["unread"], "isSaved": !chat["name"].is_null(),
        });
        if let Some(last) = last {
            one["lastMessage"] = last;
        }
        out.push(one);
    }
    Ok(out.into())
}

pub(super) async fn messages(ask: Ask) -> Answer {
    let (device, wanted) = (ask.device()?, object(&ask, "where"));
    let of = &wanted["key"];
    let page = ask.number("page")?.unwrap_or(1).max(1);
    let size = ask.number("offset")?.unwrap_or(50).clamp(1, MOST as i64);
    let (since, until) = between(&wanted)?;
    let kinds: Vec<&str> = match wanted["messageType"].as_str() {
        None => Vec::new(),
        // One we have no kind for finds nothing.
        Some(kind) if !KINDS.iter().any(|(theirs, _)| *theirs == kind) => vec!["none"],
        Some(kind) => KINDS.iter().filter(|(theirs, _)| *theirs == kind).map(|(_, ours)| *ours).collect(),
    };
    let one = of["id"].as_str().or(wanted["id"].as_str()).filter(|id| !id.is_empty());
    let (total, found) = if let Some(id) = one {
        let found = match ask.call("messages.get", json!({ "id": id })).await {
            Ok(found) => vec![found],
            Err(e) if e.status == 404 => Vec::new(),
            Err(e) => return Err(e),
        };
        (found.len() as i64, found)
    } else {
        let text = |v: &Value| v.as_str().filter(|t| !t.is_empty()).map(address);
        let which = json!({
            "chat": text(&of["remoteJid"]).or_else(|| text(&of["remoteJidAlt"])), "sender": text(&of["participant"]),
            "from_me": of["fromMe"], "kinds": kinds, "since": since, "until": until,
        });
        let which = known(which);
        let mut count = which.clone();
        count["count"] = true.into();
        count["limit"] = 1.into();
        let total = ask.call("messages.list", count).await?["total"].as_i64().unwrap_or(0);
        (total, gathered(&ask, "messages.list", "messages", which, ((page - 1) * size) as usize, size as usize).await?)
    };
    let record = |m: &Value| {
        let mut one = told(&ask, &device, m);
        one["id"] = one["key"]["id"].clone();
        let state = one["status"].take();
        one["MessageUpdate"] = json!([{ "status": state }]);
        if let Some(fields) = one.as_object_mut() {
            fields.remove("status");
        }
        one
    };
    let written_on = wanted["source"].as_str();
    let records: Vec<Value> =
        found.iter().map(record).filter(|m| written_on.is_none_or(|w| m["source"] == w)).collect();
    let pages = (total + size - 1) / size;
    Ok(json!({ "messages": { "total": total, "pages": pages, "currentPage": page, "records": records } }))
}

pub(super) async fn contacts(ask: Ask) -> Answer {
    let (device, wanted) = (ask.device()?, object(&ask, "where"));
    let size = ask.number("offset")?.map_or(MOST, |n| n.clamp(1, MOST as i64) as usize);
    let page = ask.number("page")?.unwrap_or(1).max(1) as usize;
    let one = [&wanted["remoteJid"], &wanted["id"]].into_iter().find_map(Value::as_str).filter(|id| !id.is_empty());
    let one = one.map(address);
    let query = one.as_deref().or(wanted["pushName"].as_str());
    let found = gathered(&ask, "contacts.list", "contacts", json!({ "query": query }), (page - 1) * size, size).await?;
    let same = |c: &Value| {
        let user = |t: &str| t.split('@').next().unwrap_or_default().to_owned();
        one.as_ref().is_none_or(|one| user(word(&c["id"])) == user(one))
    };
    let created = time(&ask.core.device(&device).await?.created_at.into());
    let told = |c: &Value| {
        let group = word(&c["id"]).ends_with("@g.us");
        json!({
            "id": c["id"], "remoteJid": c["id"], "pushName": c["name"], "profilePicUrl": null, "createdAt": created,
            "updatedAt": created, "instanceId": device, "isGroup": group, "isSaved": c["saved"],
            "type": if group { "group" } else { "contact" },
        })
    };
    Ok(found.iter().filter(|c| same(c)).map(told).collect())
}

pub(super) async fn read(ask: Ask) -> Answer {
    for m in rows(object(&ask, "readMessages")).iter().filter(|m| m["fromMe"] != true) {
        match ask.call("messages.read", json!({ "id": m["id"] })).await {
            // It says success as well when it does not know the message.
            Err(e) if e.status != 404 => return Err(e),
            _ => {}
        }
    }
    Ok(json!({ "message": "Read messages", "read": "success" }))
}

pub(super) async fn presence(ask: Ask) -> Answer {
    online(&ask)?;
    let (chat, state) = (address(&ask.need("number")?), ask.need("presence")?);
    let wait = Duration::from_millis(ask.number("delay")?.unwrap_or(0).clamp(0, 600_000) as u64);
    let ours = match state.as_str() {
        "composing" => "typing",
        "recording" => "recording",
        "paused" => "stopped",
        "available" | "unavailable" => {
            let ours = if state == "available" { "online" } else { "offline" };
            ask.call("profile.presence", json!({ "presence": ours })).await?;
            tokio::time::sleep(wait).await;
            return Ok(json!({ "presence": state }));
        }
        _ => return Err(wrong("presence is not one of enum values: unavailable,available,composing,recording,paused")),
    };
    ask.call("chats.typing", json!({ "chat": chat, "state": ours })).await?;
    // Its clients count on the answer coming after that time.
    tokio::time::sleep(wait).await;
    if ours != "stopped" {
        ask.call("chats.typing", json!({ "chat": chat, "state": "stopped" })).await?;
    }
    Ok(json!({ "presence": state }))
}

pub(super) async fn file(ask: Ask) -> Answer {
    let device = ask.device()?;
    let asked = object(&ask, "message");
    let id = word(&asked["key"]["id"]);
    let m = ask.call("messages.get", json!({ "id": id })).await?;
    let media = ask.core.message_file(&device, id).await?;
    let path = ask.core.media.here(media.id.as_deref().unwrap_or_default()).await?;
    let path = path.ok_or_else(|| ApiError::new(404, "MEDIA_NOT_FOUND", "The file is gone."))?;
    let bytes = tokio::fs::read(&path).await.map_err(anyhow::Error::from)?;
    let (kind, content) = written(&m["content"]);
    let inner = &content[kind];
    let end = media.mime.as_deref().and_then(|m| m.split([';', ' ']).next()?.split('/').nth(1)).unwrap_or("bin");
    Ok(json!({
        "mediaType": kind, "fileName": media.name.unwrap_or_else(|| format!("{id}.{end}")), "caption": inner["caption"],
        "size": { "fileLength": bytes.len().to_string(), "height": inner["height"], "width": inner["width"] },
        "mimetype": media.mime, "base64": BASE64_STANDARD.encode(bytes), "buffer": null,
    }))
}

/// A change of a message, in the form of the message that carries it.
fn change(ask: &Ask, target: &Value, id: &str, inner: Value) -> Value {
    let chat = word(&target["remoteJid"]);
    json!({
        "key": key(chat, true, id, ""), "message": { "protocolMessage": inner },
        "messageTimestamp": now().to_string(), "status": status("queued"), "instanceId": ask.device,
        "source": source(None),
    })
}

pub(super) async fn delete(ask: Ask) -> Answer {
    online(&ask)?;
    let id = ask.need("id")?;
    let sent = ask.call("messages.revoke", json!({ "id": id })).await?;
    let target = key(
        &ask.text("remoteJid").unwrap_or_default(),
        ask.is("fromMe"),
        &id,
        &ask.text("participant").unwrap_or_default(),
    );
    Ok(change(&ask, &target, word(&sent["id"]), json!({ "key": target, "type": "REVOKE" })))
}

pub(super) async fn edit(ask: Ask) -> Answer {
    online(&ask)?;
    let (target, text) = (object(&ask, "key"), ask.need("text")?);
    let sent = ask.call("messages.edit", json!({ "id": target["id"], "text": text })).await?;
    let inner = json!({
        "key": target, "type": "MESSAGE_EDIT", "editedMessage": { "conversation": text },
        "timestampMs": (now() * 1000).to_string(),
    });
    Ok(change(&ask, &target, word(&sent["id"]), inner))
}

pub(super) async fn picture(ask: Ask) -> Answer {
    let who = address(&ask.need("number")?);
    let (op, field) =
        if who.ends_with("@g.us") { ("groups.picture", "group") } else { ("contacts.picture", "contact") };
    // Somebody who hides the picture has none.
    let found = ask.call(op, json!({ field: who })).await.unwrap_or_default();
    let jid = if who.contains('@') { who } else { format!("{who}@s.whatsapp.net") };
    Ok(json!({ "wuid": jid, "profilePictureUrl": found["url"] }))
}
