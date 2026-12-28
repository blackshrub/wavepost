//! `/chat/send/*`, `/chat/react` and `/chat/delete`.

use serde_json::{Value, json};

use super::{Answer, Ask, need, ready, word, wrong};
use crate::core::{ApiError, now};
use crate::evolution_api::address;
use crate::gowa::{known, rows};

/// What `messages.send` answered, or why the message did not go out.
fn sent(m: &Value) -> Answer {
    if m["state"] == "failed" {
        let text = format!("error sending message: {}", word(&m["error"]));
        return Err(ApiError::new(500, "SEND_FAILED", text));
    }
    Ok(json!({ "Details": "Sent", "Timestamp": m["created_at"].as_i64().unwrap_or_else(now), "Id": m["id"] }))
}

/// The people named in `ContextInfo`, and `MentionAll`.
fn mentions(ask: &Ask) -> Vec<String> {
    let context = &ask.fields.get("contextinfo").cloned().unwrap_or_default();
    let mut all: Vec<String> = rows(context["mentionedjid"].clone()).iter().map(|m| address(word(m))).collect();
    if ask.is("mentionall") {
        all.push("everyone".into());
    }
    all
}

/// Whether a message can have this id: one that WhatsApp's own program could have made.
fn usual(id: &str) -> bool {
    id.strip_prefix("3EB0")
        .is_some_and(|rest| rest.len() == 18 && rest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'A'..=b'F')))
}

async fn deliver(mut ask: Ask, to: String, content: Value) -> Answer {
    ready(&ask)?;
    let (own, other) = match ask.text("id") {
        Some(id) if usual(&id) => (Some(id), None),
        id => (None, id),
    };
    // Another id would show WhatsApp that a program writes. It still keeps a repeated request from going out twice.
    ask.key = other.or(ask.key);
    let context = ask.fields.get("contextinfo").cloned().unwrap_or_default();
    let mut whole = known(json!({
        "to": address(&to), "wait_seconds": 60, "mentions": mentions(&ask), "id": own,
        "reply_to": context["stanzaid"].as_str().filter(|id| !id.is_empty()),
    }));
    if let (Value::Object(whole), Value::Object(content)) = (&mut whole, known(content)) {
        whole.extend(content);
    }
    sent(&ask.call("messages.send", whole).await?)
}

pub(super) async fn text(ask: Ask) -> Answer {
    let (to, text) = (need(&ask, "Phone")?, need(&ask, "Body")?);
    let preview = ask.is("linkpreview") || ask.text("linkpreviewurl").is_some();
    deliver(ask, to, json!({ "type": "text", "text": text, "link_preview": preview })).await
}

/// A file as `data:...;base64,...` or as an address.
pub(super) fn file(ask: &Ask, field: &str) -> Answer {
    let from = need(ask, field)?;
    let mut file = match from.strip_prefix("data:").and_then(|d| d.split_once(',')) {
        Some((kind, bytes)) => {
            let kind = kind.split(';').next().filter(|k| k.contains('/') && *k != "application/octet-stream");
            json!({ "base64": bytes, "mime": kind })
        }
        None if from.starts_with("http://") || from.starts_with("https://") => json!({ "url": from }),
        None => return Err(wrong(format!("{field} data should start with \"data:mime/type;base64,\""))),
    };
    if let Some(kind) = ask.text("mimetype") {
        file["mime"] = kind.into();
    }
    file["name"] = ask.text("filename").into();
    Ok(known(file))
}

async fn send_file(ask: Ask, field: &str, kind: &str) -> Answer {
    let (to, file) = (need(&ask, "Phone")?, file(&ask, field)?);
    let caption = ask.text("caption").filter(|_| matches!(kind, "image" | "video" | "document"));
    deliver(ask, to, json!({ "type": kind, "file": file, "caption": caption })).await
}

pub(super) async fn image(ask: Ask) -> Answer {
    send_file(ask, "Image", "image").await
}

/// A voice note, unless the request says otherwise.
pub(super) async fn audio(ask: Ask) -> Answer {
    let kind = if ask.flag("ptt").unwrap_or(true) { "voice" } else { "audio" };
    send_file(ask, "Audio", kind).await
}

pub(super) async fn voice(ask: Ask) -> Answer {
    send_file(ask, "Audio", "voice").await
}

pub(super) async fn document(ask: Ask) -> Answer {
    need(&ask, "Phone")?;
    need(&ask, "Document")?;
    need(&ask, "FileName")?;
    send_file(ask, "Document", "document").await
}

pub(super) async fn video(ask: Ask) -> Answer {
    send_file(ask, "Video", "video").await
}

pub(super) async fn sticker(ask: Ask) -> Answer {
    send_file(ask, "Sticker", "sticker").await
}

pub(super) async fn location(ask: Ask) -> Answer {
    let to = need(&ask, "Phone")?;
    let degrees =
        |name: &str| need(&ask, name)?.parse::<f64>().map_err(|_| wrong(format!("missing {name} in Payload")));
    let place = json!({ "type": "location", "latitude": degrees("Latitude")?, "longitude": degrees("Longitude")?,
                        "name": ask.text("name") });
    deliver(ask, to, place).await
}

pub(super) async fn contact(ask: Ask) -> Answer {
    let (to, name, card) = (need(&ask, "Phone")?, need(&ask, "Name")?, need(&ask, "Vcard")?);
    deliver(ask, to, json!({ "type": "contacts", "contacts": [{ "name": name, "vcard": card }] })).await
}

pub(super) async fn poll(ask: Ask) -> Answer {
    let to = ask.text("group").or_else(|| ask.text("phone")).ok_or_else(|| wrong("missing Group in payload"))?;
    let question = ask.text("header").ok_or_else(|| wrong("missing Header in payload"))?;
    let options = ask.list("options");
    if options.len() < 2 {
        return Err(wrong("at least 2 options are required"));
    }
    // Nought means as many as somebody likes.
    let choices = match ask.number("selectablecount")?.unwrap_or(1) {
        0 => options.len() as i64,
        some => some,
    };
    let poll = json!({ "type": "poll", "question": question, "options": options, "choices": choices });
    let sent = deliver(ask, to, poll).await?;
    Ok(json!({ "Details": "Poll sent successfully", "Id": sent["Id"] }))
}

pub(super) async fn list(ask: Ask) -> Answer {
    let to = need(&ask, "Phone")?;
    let text = ["desc", "body", "text"].into_iter().find_map(|name| ask.text(name));
    let text = text.ok_or_else(|| wrong("missing Desc/Body in Payload"))?;
    let row = |r: &Value| known(json!({ "id": r["rowid"], "title": r["title"], "description": r["desc"] }));
    let section = |s: &Value| {
        let all: Vec<Value> = rows(s["rows"].clone()).iter().map(row).collect();
        known(json!({ "title": s["title"], "rows": all }))
    };
    let of = |name: &str| rows(ask.fields.get(name).cloned().unwrap_or_default());
    let mut sections: Vec<Value> = of("sections").iter().map(section).collect();
    let flat: Vec<Value> = of("list").iter().map(row).collect();
    if sections.is_empty() && !flat.is_empty() {
        sections.push(json!({ "rows": flat }));
    }
    if sections.is_empty() {
        return Err(wrong("missing Sections (or List) in Payload"));
    }
    let list = json!({
        "type": "list", "title": ask.text("toptext"), "text": text, "footer": ask.text("footertext"),
        "button": ask.text("buttontext").unwrap_or_else(|| "Select".into()), "sections": sections,
    });
    deliver(ask, to, list).await
}

pub(super) async fn buttons(ask: Ask) -> Answer {
    let missing = || wrong("missing Phone, Body or Buttons");
    let to = ask.text("phone").ok_or_else(missing)?;
    let text = ask.text("body").or_else(|| ask.text("text")).ok_or_else(missing)?;
    let button = |b: &Value| {
        let first = |names: &[&str]| names.iter().map(|n| b[n].clone()).find(|v| !word(v).is_empty());
        let title = first(&["title", "text", "buttontext"]).unwrap_or_default();
        match word(&b["type"]) {
            "cta_url" => json!({ "type": "url", "text": title, "url": b["url"] }),
            "cta_call" => json!({ "type": "call", "text": title, "phone": b["phone_number"] }),
            "copy" => json!({ "type": "copy", "text": title, "code": b["copy_code"] }),
            _ => {
                json!({ "type": "reply", "text": title, "id": first(&["id", "buttonid"]).unwrap_or_else(|| title.clone()) })
            }
        }
    };
    let all = rows(ask.fields.get("buttons").cloned().unwrap_or_default());
    let all: Vec<Value> = all.iter().map(button).collect();
    if all.is_empty() {
        return Err(missing());
    }
    let picture = if ask.text("image").is_some() { Some(file(&ask, "Image")?) } else { None };
    let content = json!({ "type": "buttons", "title": ask.text("title"), "text": text, "footer": ask.text("footer"),
                          "buttons": all, "file": picture });
    deliver(ask, to, content).await
}

/// The id of a message. `me:` in front says that this number wrote it, which is known here.
fn message(ask: &Ask) -> Result<String, ApiError> {
    let id = need(ask, "Id")?;
    Ok(id.strip_prefix("me:").map_or(id.clone(), str::to_owned))
}

pub(super) async fn edit(ask: Ask) -> Answer {
    need(&ask, "Phone")?;
    let (text, id) = (need(&ask, "Body")?, message(&ask)?);
    ready(&ask)?;
    ask.call("messages.edit", json!({ "id": id, "text": text, "mentions": mentions(&ask) })).await?;
    Ok(json!({ "Details": "Sent", "Timestamp": now(), "Id": id }))
}

pub(super) async fn react(ask: Ask) -> Answer {
    need(&ask, "Phone")?;
    let (emoji, id) = (need(&ask, "Body")?, message(&ask)?);
    ready(&ask)?;
    let emoji = if emoji == "remove" { String::new() } else { emoji };
    ask.call("messages.react", json!({ "id": id, "emoji": emoji })).await?;
    Ok(json!({ "Details": "Sent", "Timestamp": now(), "Id": id }))
}

pub(super) async fn delete(ask: Ask) -> Answer {
    need(&ask, "Phone")?;
    let id = message(&ask)?;
    ready(&ask)?;
    ask.call("messages.revoke", json!({ "id": id })).await?;
    Ok(json!({ "Details": "Deleted", "Timestamp": now(), "Id": id }))
}
