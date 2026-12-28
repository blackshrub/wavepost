//! `/messages/*`: sending, answering, reacting, changing and deleting.

use serde_json::{Value, json};

use super::{Answer, Ask, ready, word, wrong};
use crate::core::ApiError;
use crate::gowa::known;
use crate::waha::message::{bare, ours};

/// What `messages.send` and its like answered, or why the message did not go out.
fn sent(m: &Value) -> Answer {
    if m["state"] == "failed" {
        let status = if m["error_code"] == "NOT_ON_WHATSAPP" { 400 } else { 500 };
        return Err(ApiError::new(status, "SEND_FAILED", word(&m["error"]).to_owned()));
    }
    Ok(json!({ "messageId": m["id"], "timestamp": m["created_at"] }))
}

/// A chat with its server, as OpenWA wants it.
pub(super) fn chat(ask: &Ask, name: &str) -> Result<String, ApiError> {
    let id = ask.text(name).ok_or_else(|| wrong(format!("{name} should not be empty")))?;
    if !id.contains('@') {
        return Err(wrong(format!("{name} must be a valid WhatsApp id, such as 447700900123@c.us")));
    }
    Ok(ours(&id))
}

async fn deliver(ask: &Ask, content: Value) -> Answer {
    ready(ask).await?;
    let mentions: Vec<String> = ask.list("mentions").iter().map(|m| ours(m)).collect();
    let mut whole = json!({
        "to": chat(ask, "chatId")?, "wait_seconds": 60, "mentions": mentions,
        "reply_to": ask.text("quotedMessageId").map(|id| bare(&id).to_owned()),
    });
    if let (Value::Object(whole), Value::Object(content)) = (&mut whole, known(content)) {
        whole.extend(content);
    }
    sent(&ask.call("messages.send", whole).await?)
}

pub(super) async fn text(ask: Ask) -> Answer {
    let preview = ask.flag("linkPreview").unwrap_or(true);
    deliver(&ask, json!({ "type": "text", "text": ask.need("text")?, "link_preview": preview })).await
}

pub(super) async fn reply(ask: Ask) -> Answer {
    ask.need("quotedMessageId")?;
    text(ask).await
}

async fn file(ask: Ask, kind: &str) -> Answer {
    let from = match (ask.text("url"), ask.text("base64")) {
        (Some(url), _) => json!({ "url": url }),
        (None, Some(data)) => {
            json!({ "base64": data.strip_prefix("data:").and_then(|d| d.split_once(',')).map_or(&*data, |(_, bytes)| bytes) })
        }
        _ => return Err(wrong("Either url or base64 must be provided")),
    };
    let mut file = from;
    file["mime"] = ask.text("mimetype").into();
    file["name"] = ask.text("filename").into();
    let caption = ask.text("caption").filter(|_| !matches!(kind, "sticker" | "voice" | "audio"));
    deliver(&ask, json!({ "type": kind, "file": file, "caption": caption })).await
}

pub(super) async fn image(ask: Ask) -> Answer {
    file(ask, "image").await
}

pub(super) async fn video(ask: Ask) -> Answer {
    file(ask, "video").await
}

pub(super) async fn document(ask: Ask) -> Answer {
    file(ask, "document").await
}

pub(super) async fn sticker(ask: Ask) -> Answer {
    file(ask, "sticker").await
}

pub(super) async fn audio(ask: Ask) -> Answer {
    let kind = if ask.is("ptt") { "voice" } else { "audio" };
    file(ask, kind).await
}

pub(super) async fn location(ask: Ask) -> Answer {
    let degrees = |name: &str| ask.need(name)?.parse::<f64>().map_err(|_| wrong(format!("{name} must be a number")));
    let place = json!({
        "type": "location", "latitude": degrees("latitude")?, "longitude": degrees("longitude")?,
        "name": ask.text("description"), "address": ask.text("address"),
    });
    deliver(&ask, place).await
}

pub(super) async fn contact(ask: Ask) -> Answer {
    let card = json!({ "name": ask.need("contactName")?, "phone": ask.need("contactNumber")? });
    deliver(&ask, json!({ "type": "contacts", "contacts": [card] })).await
}

pub(super) async fn poll(ask: Ask) -> Answer {
    let options = ask.list("options");
    let choices = if ask.is("allowMultipleAnswers") { options.len() } else { 1 };
    deliver(&ask, json!({ "type": "poll", "question": ask.need("name")?, "options": options, "choices": choices }))
        .await
}

pub(super) async fn forward(ask: Ask) -> Answer {
    ready(&ask).await?;
    let id = ask.need("messageId")?;
    let wish = json!({ "id": bare(&id), "to": chat(&ask, "toChatId")?, "wait_seconds": 60 });
    sent(&ask.call("messages.forward", wish).await?)
}

/// The message a request names, which has to be in the chat it names.
async fn named(ask: &Ask) -> Result<String, ApiError> {
    let device = ready(ask).await?;
    let (id, within) = (ask.need("messageId")?, ask.need("chatId")?);
    let id = bare(&id).to_owned();
    match ask.core.message(&device, &id).await {
        Ok(_) => Ok(id),
        Err(e) if e.status == 404 => {
            Err(ApiError::new(404, "MESSAGE_NOT_FOUND", format!("Message {id} not found in chat {within}")))
        }
        Err(e) => Err(e),
    }
}

pub(super) async fn react(ask: Ask) -> Answer {
    let id = named(&ask).await?;
    ask.call("messages.react", json!({ "id": id, "emoji": ask.text("emoji").unwrap_or_default() })).await?;
    Ok(json!({ "success": true }))
}

pub(super) async fn delete(ask: Ask) -> Answer {
    let id = named(&ask).await?;
    let op = if ask.flag("forEveryone").unwrap_or(true) { "messages.revoke" } else { "messages.delete_for_me" };
    ask.call(op, json!({ "id": id })).await?;
    Ok(json!({ "success": true }))
}

pub(super) async fn edit(ask: Ask) -> Answer {
    let id = named(&ask).await?;
    let mentions: Vec<String> = ask.list("mentions").iter().map(|m| ours(m)).collect();
    ask.call("messages.edit", json!({ "id": id, "text": ask.need("body")?, "mentions": mentions })).await?;
    Ok(json!({ "messageId": id, "timestamp": crate::core::now() }))
}
