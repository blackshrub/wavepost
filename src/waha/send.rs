//! `/api/send*` and what goes with it: sending, answering, reacting, typing.

use serde_json::{Value, json};

use super::message::{bare, id_of, ours, sent, told};
use super::{Answer, Ask, object, word, working, wrong};
use crate::core::{ApiError, now};
use crate::evolution_api::message::About;
use crate::gowa::{known, rows};

/// `{ mimetype, filename, url }` or `{ mimetype, filename, data }` with base64 in it.
pub(super) fn picked(file: &Value) -> Result<Value, ApiError> {
    let from = match (file["url"].as_str().filter(|u| !u.is_empty()), file["data"].as_str().filter(|d| !d.is_empty())) {
        (Some(url), _) => ("url", url),
        (None, Some(data)) => {
            ("base64", data.strip_prefix("data:").and_then(|d| d.split_once(',')).map_or(data, |(_, bytes)| bytes))
        }
        _ => return Err(wrong("file.url or file.data is required")),
    };
    Ok(known(json!({ (from.0): from.1, "mime": file["mimetype"], "name": file["filename"] })))
}

/// A stored message in the form of WAHA.
pub(super) fn stored(ask: &Ask, device: &str, m: &Value) -> Value {
    let raw = ask.core.whole_message(device, word(&m["id"])).ok().flatten();
    let mut about = About::of(m);
    if !about.from_me {
        about.name = ask.core.name_of(device, &about.sender);
    }
    told(device, &ask.base, about, &m["content"], raw)
}

/// What `messages.send` and its like answered, or why the message did not go out.
fn done(ask: &Ask, device: &str, m: &Value) -> Answer {
    if m["state"] == "failed" {
        return Err(ApiError::new(500, "SEND_FAILED", word(&m["error"]).to_owned()));
    }
    Ok(sent(stored(ask, device, m)))
}

async fn deliver(ask: &Ask, content: Value) -> Answer {
    let device = working(ask).await?;
    // Without the message it answers, one goes out by itself.
    let reply_to = match ask.text("reply_to").or_else(|| ask.text("replyTo")) {
        Some(id) => ask.core.message(&device, bare(&id)).await.ok().map(|m| m.id),
        None => None,
    };
    let named = ask.list("mentions");
    let all = named.iter().any(|m| m == "all");
    let mentions: Vec<String> = named.iter().filter(|m| *m != "all").map(|m| ours(m)).collect();
    let to = ask.text("chatId").or_else(|| ask.text("phone")).ok_or_else(|| wrong("chatId should not be empty"))?;
    let mut whole = json!({
        "to": ours(&to), "wait_seconds": 60, "reply_to": reply_to, "mentions": mentions, "mention_all": all,
        "id": ask.text("id"),
    });
    if let (Value::Object(whole), Value::Object(content)) = (&mut whole, known(content)) {
        whole.extend(content);
    }
    let m = ask.call("messages.send", whole).await?;
    done(ask, &device, &m)
}

pub(super) async fn text(ask: Ask) -> Answer {
    let preview = ask.flag("linkPreview").unwrap_or(true);
    deliver(&ask, json!({ "type": "text", "text": ask.need("text")?, "link_preview": preview })).await
}

/// The old way to send an address with a title above it.
pub(super) async fn link(ask: Ask) -> Answer {
    let words = [ask.text("title"), Some(ask.need("url")?)].into_iter().flatten().collect::<Vec<_>>().join("\n");
    deliver(&ask, json!({ "type": "text", "text": words, "link_preview": true })).await
}

async fn file(ask: Ask, kind: &str) -> Answer {
    let file = picked(&object(&ask, "file"))?;
    deliver(&ask, json!({ "type": kind, "file": file, "caption": ask.text("caption") })).await
}

pub(super) async fn image(ask: Ask) -> Answer {
    file(ask, "image").await
}

pub(super) async fn document(ask: Ask) -> Answer {
    file(ask, "document").await
}

pub(super) async fn sticker(ask: Ask) -> Answer {
    let file = picked(&object(&ask, "file"))?;
    deliver(&ask, json!({ "type": "sticker", "file": file })).await
}

pub(super) async fn voice(ask: Ask) -> Answer {
    let file = picked(&object(&ask, "file"))?;
    deliver(&ask, json!({ "type": "voice", "file": file })).await
}

pub(super) async fn video(ask: Ask) -> Answer {
    if !ask.is("asNote") {
        return file(ask, "video").await;
    }
    let file = picked(&object(&ask, "file"))?;
    deliver(&ask, json!({ "type": "video_note", "file": file })).await
}

pub(super) async fn location(ask: Ask) -> Answer {
    let degrees = |name: &str| ask.need(name)?.parse::<f64>().map_err(|_| wrong(format!("{name} must be a number")));
    let place = json!({
        "type": "location", "latitude": degrees("latitude")?, "longitude": degrees("longitude")?, "name": ask.text("title"),
    });
    deliver(&ask, place).await
}

/// One line of a vCard, by the name in front of its colon.
fn line<'a>(card: &'a str, name: &str) -> Option<&'a str> {
    let fits =
        |key: &str| key.split(';').next().is_some_and(|k| k.rsplit('.').next().unwrap_or(k).eq_ignore_ascii_case(name));
    card.lines().filter_map(|l| l.split_once(':')).find(|(key, _)| fits(key)).map(|(_, value)| value.trim())
}

/// A contact by its fields or as a whole vCard, of which its name and its number are read.
fn card(c: &Value) -> Value {
    let Some(card) = c["vcard"].as_str().filter(|v| !v.trim().is_empty()) else {
        let phone = c["phoneNumber"].as_str().filter(|p| !p.is_empty()).or(c["whatsappId"].as_str());
        return json!({ "name": c["fullName"], "phone": phone, "organization": c["organization"] });
    };
    // The number WhatsApp knows stands in the line of the telephone, as `waid`.
    let tel = card.lines().find(|l| l.to_ascii_uppercase().contains("TEL"));
    let known = tel.and_then(|l| l.split_once("waid=")).map(|(_, l)| l.split([':', ';']).next().unwrap_or_default());
    json!({ "name": line(card, "FN"), "phone": known.or(line(card, "TEL")), "organization": line(card, "ORG"),
            "email": line(card, "EMAIL"), "url": line(card, "URL") })
}

pub(super) async fn contacts(ask: Ask) -> Answer {
    let cards: Vec<Value> = rows(object(&ask, "contacts")).iter().map(|c| known(card(c))).collect();
    deliver(&ask, json!({ "type": "contacts", "contacts": cards })).await
}

pub(super) async fn poll(ask: Ask) -> Answer {
    let poll = object(&ask, "poll");
    let choices = if poll["multipleAnswers"] == true { rows(poll["options"].clone()).len() } else { 1 };
    deliver(&ask, json!({ "type": "poll", "question": poll["name"], "options": poll["options"], "choices": choices }))
        .await
}

pub(super) async fn list(ask: Ask) -> Answer {
    let asked = object(&ask, "message");
    let row = |r: &Value| known(json!({ "id": r["rowId"], "title": r["title"], "description": r["description"] }));
    let section = |s: &Value| {
        let all: Vec<Value> = rows(s["rows"].clone()).iter().map(row).collect();
        json!({ "title": s["title"], "rows": all })
    };
    let sections: Vec<Value> = rows(asked["sections"].clone()).iter().map(section).collect();
    let text = asked["description"].as_str().filter(|t| !t.is_empty());
    let list = json!({
        "type": "list", "title": text.map(|_| &asked["title"]), "text": text.map_or(&asked["title"], |_| &asked["description"]),
        "footer": asked["footer"], "button": asked["button"], "sections": sections,
    });
    deliver(&ask, list).await
}

pub(super) async fn buttons(ask: Ask) -> Answer {
    let button = |b: &Value| {
        let text = &b["text"];
        match word(&b["type"]) {
            "url" => json!({ "type": "url", "text": text, "url": b["url"] }),
            "call" => json!({ "type": "call", "text": text, "phone": b["phoneNumber"] }),
            "copy" => json!({ "type": "copy", "text": text, "code": b["copyCode"] }),
            _ => json!({ "type": "reply", "text": text, "id": b["id"].as_str().or(text.as_str()) }),
        }
    };
    let all: Vec<Value> = rows(object(&ask, "buttons")).iter().map(button).collect();
    let picture = object(&ask, "headerImage");
    let (title, text) = (ask.text("header"), ask.text("body"));
    let whole = json!({
        "type": "buttons", "title": title.as_ref().filter(|_| text.is_some()), "footer": ask.text("footer"), "buttons": all,
        "text": text.as_ref().or(title.as_ref()).ok_or_else(|| wrong("body should not be empty"))?,
        "file": picture.is_object().then(|| picked(&picture)).transpose()?,
    });
    deliver(&ask, whole).await
}

pub(super) async fn forward(ask: Ask) -> Answer {
    let device = working(&ask).await?;
    let (id, to) = (ask.need("messageId")?, ask.need("chatId")?);
    let wish = json!({ "id": bare(&id), "to": ours(&to), "wait_seconds": 60 });
    let m = ask.call("messages.forward", wish).await?;
    done(&ask, &device, &m)
}

pub(super) async fn reaction(ask: Ask) -> Answer {
    let device = working(&ask).await?;
    let (target, emoji) = (ask.need("messageId")?, ask.text("reaction").unwrap_or_default());
    let id = bare(&target);
    let answer = ask.call("messages.react", json!({ "id": id, "emoji": emoji })).await?;
    let m = ask.core.message(&device, id).await?;
    let inner = json!({ "reactionMessage": { "key": { "id": id }, "text": emoji } });
    let id = id_of(true, &m.chat, word(&answer["id"]), "");
    Ok(json!({ "id": id, "_data": { "message": inner, "messageTimestamp": now() } }))
}

pub(super) async fn star(ask: Ask) -> Answer {
    working(&ask).await?;
    let id = ask.need("messageId")?;
    let op = if ask.is("star") { "messages.star" } else { "messages.unstar" };
    ask.call(op, json!({ "id": bare(&id) })).await?;
    Ok(Value::Null)
}

/// The messages of a chat that wait to be read, up to so many of the last days.
pub(super) async fn waiting(ask: &Ask, chat: &str) -> Result<Vec<String>, ApiError> {
    let most = ask.number("messages")?.unwrap_or(200).clamp(1, 200);
    let since = now() - ask.number("days")?.unwrap_or(7).clamp(1, 3650) * 86_400;
    let wish = json!({ "chat": chat, "from_me": false, "since": since, "limit": most });
    let found = rows(ask.call("messages.list", wish).await?["messages"].take());
    Ok(found.iter().map(|m| word(&m["id"]).to_owned()).collect())
}

pub(crate) async fn read(ask: &Ask, chat: &str, ids: Vec<String>) -> Answer {
    // WhatsApp takes the last one for all before it, and the chat loses its number of unread messages.
    for id in &ids {
        match ask.call("messages.read", json!({ "id": bare(id) })).await {
            Err(e) if e.status != 404 => return Err(e),
            _ => {}
        }
    }
    ask.call("chats.read", json!({ "chat": chat })).await?;
    Ok(json!({ "ids": ids }))
}

pub(super) async fn seen(ask: Ask) -> Answer {
    working(&ask).await?;
    let chat = ours(&ask.need("chatId")?);
    let mut ids = ask.list("messageIds");
    ids.extend(ask.text("messageId"));
    if ids.is_empty() {
        ids = waiting(&ask, &chat).await?;
    }
    read(&ask, &chat, ids).await
}

async fn typing(ask: Ask, state: &str) -> Answer {
    working(&ask).await?;
    ask.call("chats.typing", json!({ "chat": ours(&ask.need("chatId")?), "state": state })).await?;
    Ok(json!({ "result": true }))
}

pub(super) async fn start_typing(ask: Ask) -> Answer {
    typing(ask, "typing").await
}

pub(super) async fn stop_typing(ask: Ask) -> Answer {
    typing(ask, "stopped").await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vcard_becomes_a_contact() {
        let whole = "BEGIN:VCARD\nVERSION:3.0\nFN:Ana Shop\nORG:Shop;\nTEL;type=CELL;waid=447700900123:+44 7700 900123\nEND:VCARD";
        let read = card(&json!({ "vcard": whole }));
        assert_eq!((&read["name"], &read["phone"]), (&json!("Ana Shop"), &json!("447700900123")));
        let read = card(&json!({ "fullName": "Ana", "phoneNumber": "+44 7700 900123" }));
        assert_eq!(read["phone"], "+44 7700 900123");
    }

    #[test]
    fn a_file_comes_by_its_address_or_whole() {
        assert_eq!(
            picked(&json!({ "url": "http://a/b.jpg", "mimetype": "image/jpeg" })).unwrap()["url"],
            "http://a/b.jpg"
        );
        assert_eq!(picked(&json!({ "data": "data:image/png;base64,AAAA" })).unwrap()["base64"], "AAAA");
        assert!(picked(&json!({ "mimetype": "image/png" })).is_err());
    }
}
