//! `/message/*`: sending.

use serde_json::{Value, json};

use super::message::{About, key};
use super::{Answer, Ask, address, object, word, wrong};
use crate::core::{ApiError, now};
use crate::gowa::{known, rows};

/// Evolution API answers after WhatsApp did, so nothing waits here for a connection that is away.
pub(super) fn online(ask: &Ask) -> Result<String, ApiError> {
    let device = ask.device()?;
    if ask.core.is_online(&device) {
        return Ok(device);
    }
    Err(ApiError::new(500, "DEVICE_NOT_READY", "Connection Closed"))
}

/// A file by its address, as base64 with or without the `data:` in front, or sent along in a form.
fn picked(ask: &Ask, name: &str) -> Result<Value, ApiError> {
    let sent = ask.fields.get("file").or_else(|| ask.fields.get(name)).filter(|f| f["id"].is_string());
    if let Some(sent) = sent {
        return Ok(sent.clone());
    }
    let text = ask.need(name)?;
    if text.starts_with("http://") || text.starts_with("https://") {
        return Ok(json!({ "url": text }));
    }
    let bytes = text.strip_prefix("data:").and_then(|t| t.split_once(',')).map_or(text.as_str(), |(_, bytes)| bytes);
    Ok(json!({ "base64": bytes }))
}

fn nobody() -> ApiError {
    ApiError::new(400, "NOT_ON_WHATSAPP", "This number is not on WhatsApp.")
}

/// Evolution API asks WhatsApp about a number before it sends. Here that happens before the first message of a chat.
async fn is_there(ask: &Ask, device: &str, to: &str) -> Result<(), ApiError> {
    let phone = to.split('@').next().unwrap_or_default();
    if phone.is_empty()
        || !phone.bytes().all(|b| b.is_ascii_digit())
        || (to.contains('@') && !to.ends_with("@s.whatsapp.net"))
    {
        return Ok(());
    }
    let chat = format!("{phone}@s.whatsapp.net");
    let sql = "SELECT EXISTS (SELECT 1 FROM messages WHERE device_id = ?1 AND chat = ?2)";
    if ask.core.store.read_now(|c| c.prepare_cached(sql)?.query_row([device, chat.as_str()], |r| r.get(0)))? {
        return Ok(());
    }
    // Without an answer the message goes its usual way.
    match ask.call("contacts.check", json!({ "phones": [chat] })).await {
        Ok(found) if rows(found.clone()).first().is_some_and(|one| one["on_whatsapp"] == false) => Err(nobody()),
        _ => Ok(()),
    }
}

async fn deliver(ask: &Ask, content: Value) -> Answer {
    let device = online(ask)?;
    let to = address(&ask.need("number")?);
    is_there(ask, &device, &to).await?;
    let quoted = object(ask, "quoted");
    // Without the message it quotes, one goes out without a quote.
    let reply_to = match word(&quoted["key"]["id"]) {
        "" => None,
        id => ask.core.message(&device, id).await.ok().map(|m| m.id),
    };
    let typing = ask.number("delay")?.filter(|ms| *ms > 0).map(|ms| ((ms + 999) / 1000).min(60));
    let mentions: Vec<String> = ask.list("mentioned").iter().map(|m| address(m)).collect();
    let mut whole = json!({
        "to": to, "wait_seconds": 60, "reply_to": reply_to, "typing_seconds": typing,
        "mentions": mentions, "mention_all": ask.is("mentionsEveryOne"),
    });
    if let (Value::Object(whole), Value::Object(content)) = (&mut whole, content) {
        whole.extend(content);
    }
    let sent = ask.call("messages.send", whole).await?;
    if sent["error_code"] == "NOT_ON_WHATSAPP" {
        return Err(nobody());
    }
    if sent["state"] == "failed" {
        return Err(ApiError::new(400, "SEND_FAILED", format!("Error: {}", word(&sent["error"]))));
    }
    Ok(told(ask, &device, &sent))
}

/// A stored message in their form.
pub(super) fn told(ask: &Ask, device: &str, m: &Value) -> Value {
    let raw = ask.core.whole_message(device, word(&m["id"])).ok().flatten();
    let mut about = About::of(m);
    if !about.from_me {
        about.name = ask.core.name_of(device, &about.sender);
    }
    about.told(device, &m["content"], raw)
}

pub(super) async fn text(ask: Ask) -> Answer {
    let preview = ask.flag("linkPreview").unwrap_or(true);
    deliver(&ask, json!({ "type": "text", "text": ask.need("text")?, "link_preview": preview })).await
}

pub(super) async fn media(ask: Ask) -> Answer {
    let kind = ask.need("mediatype")?;
    if !matches!(kind.as_str(), "image" | "document" | "video" | "audio") {
        return Err(wrong("mediatype must be one of: image, document, video, audio"));
    }
    let mut file = picked(&ask, "media")?;
    for (ours, theirs) in [("name", "fileName"), ("mime", "mimetype")] {
        if let Some(value) = ask.text(theirs) {
            file[ours] = value.into();
        }
    }
    let caption = ask.text("caption").filter(|_| kind != "audio");
    deliver(&ask, known(json!({ "type": kind, "file": file, "caption": caption }))).await
}

pub(super) async fn voice(ask: Ask) -> Answer {
    deliver(&ask, json!({ "type": "voice", "file": picked(&ask, "audio")? })).await
}

pub(super) async fn sticker(ask: Ask) -> Answer {
    deliver(&ask, json!({ "type": "sticker", "file": picked(&ask, "sticker")? })).await
}

pub(super) async fn location(ask: Ask) -> Answer {
    let degrees =
        |name: &str| ask.need(name)?.parse::<f64>().map_err(|_| wrong(format!("{name} is not of a type(s) number")));
    let content = json!({
        "type": "location", "latitude": degrees("latitude")?, "longitude": degrees("longitude")?,
        "name": ask.text("name"), "address": ask.text("address"),
    });
    deliver(&ask, known(content)).await
}

pub(super) async fn contact(ask: Ask) -> Answer {
    let card = |c: &Value| {
        json!({ "name": c["fullName"], "phone": c["phoneNumber"], "organization": c["organization"],
                "email": c["email"], "url": c["url"] })
    };
    let cards: Vec<Value> = rows(object(&ask, "contact")).iter().map(card).collect();
    deliver(&ask, known(json!({ "type": "contacts", "contacts": cards }))).await
}

pub(super) async fn reaction(ask: Ask) -> Answer {
    let device = online(&ask)?;
    let (target, emoji) = (object(&ask, "key"), ask.text("reaction").unwrap_or_default());
    let id = word(&target["id"]);
    if id.is_empty() {
        return Err(wrong("instance requires property \"key\""));
    }
    let sent = ask.call("messages.react", json!({ "id": id, "emoji": emoji })).await?;
    let (chat, at) = (word(&target["remoteJid"]), now());
    let inner = json!({ "key": target, "text": emoji, "senderTimestampMs": (at * 1000).to_string() });
    Ok(json!({
        "key": key(chat, true, word(&sent["id"]), ""), "pushName": "Você", "status": "SERVER_ACK",
        "message": { "reactionMessage": inner }, "contextInfo": null, "messageType": "reactionMessage",
        "messageTimestamp": at, "instanceId": device, "source": "unknown",
    }))
}

pub(super) async fn poll(ask: Ask) -> Answer {
    let options = ask.fields.get("values").cloned().unwrap_or_default();
    // Nought means as many as somebody likes.
    let choices = match ask.number("selectableCount")?.unwrap_or(0) {
        0 => rows(options.clone()).len() as i64,
        some => some,
    };
    let content = json!({ "type": "poll", "question": ask.need("name")?, "options": options, "choices": choices });
    deliver(&ask, content).await
}

pub(super) async fn list(ask: Ask) -> Answer {
    let row = |r: &Value| json!({ "id": r["rowId"], "title": r["title"], "description": r["description"] });
    let section = |s: &Value| {
        let all: Vec<Value> = rows(s["rows"].clone()).iter().map(row).collect();
        json!({ "title": s["title"], "rows": all })
    };
    let sections: Vec<Value> = rows(object(&ask, "sections")).iter().map(section).collect();
    let (title, text) = (ask.need("title")?, ask.text("description"));
    let content = json!({
        "type": "list", "title": text.is_some().then_some(&title), "text": text.as_ref().unwrap_or(&title),
        "footer": ask.text("footerText"), "button": ask.need("buttonText")?, "sections": sections,
    });
    deliver(&ask, known(content)).await
}

pub(super) async fn buttons(ask: Ask) -> Answer {
    let button = |b: &Value| {
        let text = &b["displayText"];
        match word(&b["type"]) {
            "url" => json!({ "type": "url", "text": text, "url": b["url"] }),
            "call" => json!({ "type": "call", "text": text, "phone": b["phoneNumber"] }),
            "copy" => json!({ "type": "copy", "text": text, "code": b["copyCode"] }),
            "pix" => json!({ "type": "pix", "name": b["name"], "key": b["key"], "key_type": b["keyType"] }),
            _ => json!({ "type": "reply", "text": text, "id": b["id"].as_str().or(text.as_str()) }),
        }
    };
    let all: Vec<Value> = rows(object(&ask, "buttons")).iter().map(button).collect();
    let (title, text) = (ask.text("title"), ask.text("description"));
    let content = json!({
        "type": "buttons", "title": title.as_ref().filter(|_| text.is_some()),
        "text": text.as_ref().or(title.as_ref()).ok_or_else(|| wrong("instance requires property \"title\""))?,
        "footer": ask.text("footer"), "buttons": all, "file": ask.text("thumbnailUrl").map(|url| json!({ "url": url })),
    });
    deliver(&ask, known(content)).await
}
