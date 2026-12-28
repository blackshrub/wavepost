//! A message in the form WAHA gives it. In `_data` stands the one its engine NOWEB had from WhatsApp.

use serde_json::{Value, json};

use super::word;
use crate::content::ContactCard;
use crate::core::STATUS;
use crate::evolution_api::message::About;
use crate::gowa::{known, rows};

/// `447700900123@c.us` for a person. A group, a channel and a hidden id stay as they are.
pub(crate) fn theirs(id: &str) -> String {
    match id.split_once('@') {
        Some((user, "s.whatsapp.net")) => format!("{}@c.us", user.split(':').next().unwrap_or(user)),
        Some(_) => id.to_owned(),
        None if id.is_empty() => String::new(),
        None => format!("{id}@c.us"),
    }
}

/// The same for a value that can be missing.
pub(crate) fn their(id: &Value) -> Value {
    id.as_str().map_or(Value::Null, |id| theirs(id).into())
}

/// A chat as WhatsApp writes it.
pub(crate) fn ours(id: &str) -> String {
    id.trim().strip_suffix("@c.us").map_or_else(|| id.trim().to_owned(), |user| format!("{user}@s.whatsapp.net"))
}

/// `true_447700900123@c.us_3EB0`, with the person behind it in a group.
pub(super) fn id_of(from_me: bool, chat: &str, id: &str, sender: &str) -> String {
    let shared = (chat.ends_with("@g.us") || chat == STATUS) && !sender.is_empty();
    let person = if shared { format!("_{}", theirs(sender)) } else { String::new() };
    format!("{from_me}_{}_{id}{person}", theirs(chat))
}

/// The id WhatsApp knows in one of these. It also takes that one alone, as WAHA does.
pub(crate) fn bare(id: &str) -> &str {
    let mut parts = id.splitn(3, '_');
    match (parts.next(), parts.next(), parts.next()) {
        (Some("true" | "false"), Some(chat), Some(rest)) if chat.contains('@') => {
            rest.rsplit_once('_').filter(|(_, person)| person.contains('@')).map_or(rest, |(id, _)| id)
        }
        _ => id,
    }
}

/// How far a message got, as its number and its word.
pub(super) fn ack(status: &str) -> (Value, &'static str) {
    match status {
        "ERROR" => (json!(-1), "ERROR"),
        "PENDING" => (json!(0), "PENDING"),
        "SERVER_ACK" => (json!(1), "SERVER"),
        "DELIVERY_ACK" => (json!(2), "DEVICE"),
        "READ" => (json!(3), "READ"),
        "PLAYED" => (json!(4), "PLAYED"),
        _ => (Value::Null, "UNKNOWN"),
    }
}

/// The words of a message, which for a file are its caption.
fn body(content: &Value) -> Value {
    let words = ["text", "caption", "question"].into_iter().map(|name| &content[name]);
    words.into_iter().find(|text| text.is_string()).cloned().unwrap_or_default()
}

fn place(content: &Value) -> Value {
    let live = content["type"] == "live_location";
    if !live && content["type"] != "location" {
        return Value::Null;
    }
    known(json!({
        "latitude": content["latitude"].to_string(), "longitude": content["longitude"].to_string(), "live": live,
        "name": content["name"], "address": content["address"], "url": content["url"], "description": content["caption"],
    }))
}

fn cards(content: &Value) -> Value {
    if content["type"] != "contacts" {
        return json!([]);
    }
    let card = |c: Value| serde_json::from_value::<ContactCard>(c).ok().map(|c| c.vcard());
    rows(content["contacts"].clone()).into_iter().filter_map(card).collect()
}

/// `base` is the address of this server, where the file of the message can be fetched with the same API key.
pub(super) fn told(device: &str, base: &str, about: About, content: &Value, raw: Option<Value>) -> Value {
    let (level, name) = ack(about.status);
    let id = id_of(about.from_me, &about.chat, &about.id, &about.sender);
    let (chat, shared) = (theirs(&about.chat), about.chat.ends_with("@g.us") || about.chat == STATUS);
    let person = Some(theirs(&about.sender)).filter(|p| shared && !p.is_empty());
    let file = &content["file"];
    let has_file = file.is_object();
    let end = word(&file["mime"]).split([';', ' ']).next().and_then(|m| m.split('/').nth(1)).unwrap_or("bin");
    let url = has_file.then(|| format!("{base}/statics/media/{device}/{}.{end}", about.id));
    let media = url.as_ref().map(
        |url| json!({ "url": url, "mimetype": file["mime"], "filename": file["name"], "s3": null, "error": null }),
    );
    let reply = about.reply_to.as_ref().map(|id| {
        json!({ "id": id, "participant": about.quoted_sender.as_deref().map(theirs), "body": about.quoted_body,
                "hasMedia": false, "media": null })
    });
    let mut own = json!({
        "id": id, "timestamp": about.at, "from": chat, "fromMe": about.from_me,
        // Its id tells of a message that was written on a phone. WhatsApp Web makes the same ids as we do.
        "source": if about.from_me && ["unknown", "web"].contains(&about.source) { "api" } else { "app" },
        "to": person.as_ref().map(|_| &chat), "participant": person, "body": body(content), "hasMedia": has_file,
        "media": media, "mediaUrl": url, "ack": level, "ackName": name, "location": place(content), "vCards": cards(content),
        "replyTo": reply, "isGroupStatus": false,
    });
    own["_data"] = about.told(device, content, raw);
    own
}

/// What a request to send answers: the id in front, and behind it all that NOWEB told.
pub(super) fn sent(mut whole: Value) -> Value {
    let (id, mut data) = (whole["id"].take(), whole["_data"].take());
    data["_data"] = data.clone();
    data["id"] = id;
    data
}

pub(super) fn contact(id: &str, name: &Value) -> Value {
    json!({ "id": theirs(id), "name": word(name), "pushname": word(name) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_goes_there_and_back() {
        let (person, group) = ("447700900123@s.whatsapp.net", "120363041234567890@g.us");
        assert_eq!(id_of(true, person, "3EB0", person), "true_447700900123@c.us_3EB0");
        let shared = id_of(false, group, "3EB0_A", person);
        assert_eq!(shared, "false_120363041234567890@g.us_3EB0_A_447700900123@c.us");
        for (written, id) in
            [(&*shared, "3EB0_A"), ("true_447700900123@c.us_3EB0", "3EB0"), ("3EB0", "3EB0"), ("a_b_c", "a_b_c")]
        {
            assert_eq!(bare(written), id);
        }
        assert_eq!(
            (ours("447700900123@c.us"), ours(group), theirs("447700900123:7@s.whatsapp.net")),
            (person.to_owned(), group.to_owned(), "447700900123@c.us".to_owned())
        );
    }

    #[test]
    fn the_words_of_a_photo_are_its_caption() {
        let photo = json!({ "type": "image", "file": { "mime": "image/jpeg" }, "caption": "Look" });
        let about = About {
            id: "A".into(),
            chat: "447700900123@s.whatsapp.net".into(),
            status: "DELIVERY_ACK",
            ..About::default()
        };
        let told = told("shop", "http://here", about, &photo, None);
        assert_eq!(
            (&told["body"], &told["hasMedia"], &told["ackName"]),
            (&json!("Look"), &json!(true), &json!("DEVICE"))
        );
        assert_eq!(told["media"]["url"], "http://here/statics/media/shop/A.jpeg");
    }
}
