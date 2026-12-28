//! A message in the form OpenWA gives it, which is the same for the answers and the webhooks.

use serde_json::{Value, json};

use super::word;
use crate::core::STATUS;
use crate::gowa::known;
use crate::waha::message::theirs;

/// Our kinds of messages under its names.
pub(super) fn kind(ours: &str) -> &'static str {
    match ours {
        "text" => "text",
        "image" => "image",
        "video" | "gif" | "video_note" => "video",
        "audio" => "audio",
        "voice" => "voice",
        "document" => "document",
        "sticker" => "sticker",
        "location" | "live_location" => "location",
        "contacts" | "contact" => "contact",
        "poll" => "poll",
        "order" => "order",
        "product" => "product",
        "list" | "buttons" | "choice" => "text",
        _ => "unknown",
    }
}

/// What kind of chat this is.
pub(super) fn sort(chat: &str) -> &'static str {
    match chat.rsplit_once('@').map(|(_, server)| server) {
        _ if chat == STATUS => "status",
        Some("g.us") => "group",
        Some("newsletter") => "channel",
        Some("broadcast") => "broadcast",
        Some("s.whatsapp.net" | "lid" | "c.us") => "individual",
        _ => "unknown",
    }
}

/// The words of a message, which for a file are its caption.
pub(super) fn body(content: &Value) -> &str {
    ["text", "caption", "question"].into_iter().find_map(|name| content[name].as_str()).unwrap_or_default()
}

/// Who wrote what, where and when, from a stored message or from an event.
#[derive(Default)]
pub(super) struct About<'a> {
    pub id: &'a str,
    pub chat: &'a str,
    pub from_me: bool,
    pub sender: &'a str,
    /// The own number.
    pub own: &'a str,
    pub name: Option<&'a str>,
    pub at: i64,
    pub reply_to: Option<&'a str>,
    pub quoted: Option<&'a str>,
    pub mentions: Vec<String>,
}

/// `file` holds the file itself, when it was asked for.
pub(super) fn told(about: &About, content: &Value, file: &Value) -> Value {
    let (chat, own) = (theirs(about.chat), theirs(about.own));
    let (from, to) = if about.from_me { (own, chat.clone()) } else { (chat.clone(), own) };
    let shared = about.chat.ends_with("@g.us") || about.chat == STATUS;
    let phone =
        |id: &str| id.split_once('@').filter(|(_, at)| *at == "s.whatsapp.net").map(|(user, _)| user.to_owned());
    let media = content["file"].is_object().then(|| {
        let whole = file["base64"].as_str();
        known(json!({
            "mimetype": content["file"]["mime"], "filename": content["file"]["name"], "data": whole,
            "omitted": whole.is_none().then_some(true), "sizeBytes": file["size"],
        }))
    });
    let place = matches!(word(&content["type"]), "location" | "live_location").then(|| {
        known(
            json!({ "latitude": content["latitude"], "longitude": content["longitude"], "description": content["name"],
                      "address": content["address"], "url": content["url"] }),
        )
    });
    let poll = (content["type"] == "poll").then(|| {
        json!({ "name": content["question"], "options": content["options"], "allowMultipleAnswers": content["choices"] != 1 })
    });
    let contact = (!about.from_me).then(|| {
        known(json!({ "id": theirs(about.sender), "number": phone(about.sender), "name": about.name, "pushName": about.name }))
    });
    known(json!({
        "id": about.id, "from": from, "to": to, "chatId": chat, "body": body(content), "type": kind(word(&content["type"])),
        "timestamp": about.at, "fromMe": about.from_me, "isGroup": about.chat.ends_with("@g.us"), "kind": sort(about.chat),
        "isStatusBroadcast": (about.chat == STATUS).then_some(true),
        "author": (shared && !about.sender.is_empty()).then(|| theirs(about.sender)),
        "mentionedIds": (!about.mentions.is_empty()).then(|| about.mentions.iter().map(|m| theirs(m)).collect::<Vec<_>>()),
        "isLidSender": about.sender.ends_with("@lid").then_some(true), "senderPhone": phone(about.sender), "contact": contact,
        "media": media, "location": place, "poll": poll,
        "quotedMessage": about.reply_to.map(|id| json!({ "id": id, "body": about.quoted.unwrap_or_default() })),
    }))
}

/// A stored message.
pub(super) fn stored(m: &Value, own: &str, name: Option<&str>, file: &Value) -> Value {
    let from_me = m["from_me"] == true;
    let sender = m["sender"].as_str().unwrap_or(if from_me { own } else { word(&m["chat"]) });
    let mentions = serde_json::from_value(m["mentions"].clone()).unwrap_or_default();
    let at = m["created_at"].as_i64().unwrap_or(0);
    let about = About {
        id: word(&m["id"]),
        chat: word(&m["chat"]),
        reply_to: m["reply_to"].as_str(),
        quoted: m["origin"]["quoted_body"].as_str(),
        from_me,
        sender,
        own,
        name,
        at,
        mentions,
    };
    told(&about, &m["content"], file)
}

/// How far a message got, with its number.
pub(super) fn state(ours: &str) -> (&'static str, i64) {
    match ours {
        "failed" => ("failed", -1),
        "accepted" | "sent" | "server" => ("sent", 1),
        "delivered" => ("delivered", 2),
        "read" | "played" => ("read", 3),
        _ => ("pending", 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_of_a_group_names_its_author() {
        let (group, ana) = ("120363041234567890@g.us", "447700900123@s.whatsapp.net");
        let about = About { id: "A", chat: group, sender: ana, own: "447700900100@s.whatsapp.net", ..About::default() };
        let told = told(&about, &json!({ "type": "text", "text": "Hi" }), &Value::Null);
        assert_eq!(
            (&told["from"], &told["author"], &told["to"]),
            (&json!(group), &json!("447700900123@c.us"), &json!("447700900100@c.us"))
        );
        assert_eq!((&told["kind"], &told["body"]), (&json!("group"), &json!("Hi")));
        assert_eq!((sort(STATUS), sort(ana), sort("1@newsletter")), ("status", "individual", "channel"));
    }
}
