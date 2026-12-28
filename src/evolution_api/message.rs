//! A message in the form Evolution API gives it, which is WhatsApp's own with a few fields around it.

use serde_json::{Map, Value, json};

use super::word;
use crate::gowa::{known, rows};

/// What stands around the content, wherever it comes from.
#[derive(Default)]
pub(crate) struct About {
    pub id: String,
    pub chat: String,
    pub from_me: bool,
    pub sender: String,
    pub name: Option<String>,
    pub at: i64,
    pub status: &'static str,
    pub source: &'static str,
    pub reply_to: Option<String>,
    pub quoted_sender: Option<String>,
    pub quoted_body: Option<String>,
    pub mentions: Vec<Value>,
}

/// Where a message stands, in the words of Evolution API.
pub(crate) fn status(state: &str) -> &'static str {
    match state {
        "failed" => "ERROR",
        "accepted" | "sent" => "SERVER_ACK",
        "delivered" => "DELIVERY_ACK",
        "read" => "READ",
        "played" => "PLAYED",
        _ => "PENDING",
    }
}

/// The program a message was written with, which its id gives away.
pub(crate) fn source(written_on: Option<&str>) -> &'static str {
    match written_on {
        Some("iphone") => "ios",
        Some("android") => "android",
        Some("web") => "web",
        Some("desktop") => "desktop",
        _ => "unknown",
    }
}

pub(crate) fn key(chat: &str, from_me: bool, id: &str, sender: &str) -> Value {
    let shared = chat.ends_with("@g.us") || chat == crate::core::STATUS;
    let participant = Some(sender).filter(|s| shared && !s.is_empty());
    known(json!({ "remoteJid": chat, "fromMe": from_me, "id": id, "participant": participant }))
}

impl About {
    /// One message as `messages.get` and `messages.send` give it.
    pub(crate) fn of(m: &Value) -> Self {
        let text = |v: &Value| v.as_str().map(str::to_owned);
        let state = word(&m["state"]);
        Self {
            id: word(&m["id"]).into(),
            chat: word(&m["chat"]).into(),
            from_me: m["from_me"] == true,
            sender: word(&m["sender"]).into(),
            name: None,
            at: m["created_at"].as_i64().unwrap_or(0),
            status: if m["deleted_at"].is_null() { status(state) } else { "DELETED" },
            source: source(m["written_on"].as_str()),
            reply_to: text(&m["reply_to"]),
            quoted_sender: text(&m["origin"]["replied_to_sender"]),
            quoted_body: text(&m["origin"]["quoted_body"]),
            mentions: rows(m["mentions"].clone()),
        }
    }

    /// `raw` is the message as WhatsApp sent it. Without it the message is written anew from what we know.
    pub(crate) fn told(self, device: &str, content: &Value, raw: Option<Value>) -> Value {
        let (kind, message, context) = raw.and_then(from_raw).unwrap_or_else(|| {
            let (kind, message) = written(content);
            (kind.to_owned(), message, self.context())
        });
        // Evolution API calls the owner of the number this when it has no name.
        let name = self.name.filter(|n| !n.is_empty()).or_else(|| self.from_me.then(|| "Você".to_owned()));
        json!({
            "key": key(&self.chat, self.from_me, &self.id, &self.sender), "pushName": name.unwrap_or_default(),
            "status": self.status, "message": message, "contextInfo": context, "messageType": kind,
            "messageTimestamp": self.at, "instanceId": device, "source": self.source,
        })
    }

    fn context(&self) -> Value {
        let quoted = self.quoted_body.as_ref().map(|body| json!({ "conversation": body }));
        let mentions = Some(&self.mentions).filter(|m| !m.is_empty());
        let context = known(json!({
            "stanzaId": self.reply_to, "participant": self.quoted_sender, "quotedMessage": quoted,
            "mentionedJid": mentions,
        }));
        if context.as_object().is_some_and(Map::is_empty) { Value::Null } else { context }
    }
}

/// The kind, the message and what stands around it. Evolution API writes a plain text and a file with words the short way.
fn from_raw(raw: Value) -> Option<(String, Value, Value)> {
    let Value::Object(mut fields) = raw else { return None };
    for around in ["deviceSentMessage", "ephemeralMessage", "documentWithCaptionMessage"] {
        if let Some(Value::Object(inner)) = fields.get_mut(around).map(|m| m["message"].take()) {
            fields.remove(around);
            fields.extend(inner);
        }
    }
    let is_kind = |k: &&String| (*k == "conversation" || k.contains("Message")) && *k != "senderKeyDistributionMessage";
    let mut kind = fields.keys().find(is_kind)?.clone();
    let context = fields[&kind].get("contextInfo").cloned().unwrap_or_default();
    if kind == "extendedTextMessage" {
        let text = fields.remove(&kind)?["text"].take();
        kind = "conversation".into();
        fields.insert(kind.clone(), text);
    }
    Some((kind, Value::Object(fields), context))
}

fn file(content: &Value, more: Value) -> Value {
    let (media, facts) = (&content["file"], &content["file"]["facts"]);
    // WhatsApp's protocol has 64 bits for it, and those become text in JSON.
    let size = facts["size"].as_u64().map(|bytes| bytes.to_string());
    let mut out = json!({
        "url": media["url"], "mimetype": media["mime"], "caption": content["caption"], "fileLength": size,
        "width": facts["width"], "height": facts["height"], "seconds": facts["seconds"], "fileSha256": facts["sha256"],
        "jpegThumbnail": facts["thumbnail"],
    });
    if let (Value::Object(out), Value::Object(more)) = (&mut out, more) {
        out.extend(more);
    }
    known(out)
}

fn card(c: &Value) -> Value {
    let card: Option<crate::content::ContactCard> = serde_json::from_value(c.clone()).ok();
    json!({ "displayName": c["name"], "vcard": card.map(|c| c.vcard()) })
}

/// Our content under the names WhatsApp's protocol has for it.
pub(crate) fn written(c: &Value) -> (&'static str, Value) {
    let (kind, inner) = match word(&c["type"]) {
        "text" => return ("conversation", json!({ "conversation": c["text"] })),
        "link" => {
            let (text, url) = (word(&c["text"]), word(&c["url"]));
            let text = if text.contains(url) { text.to_owned() } else { format!("{text}\n{url}").trim().to_owned() };
            return ("conversation", json!({ "conversation": text }));
        }
        "image" => ("imageMessage", file(c, json!({ "viewOnce": c["view_once"] }))),
        "video" => ("videoMessage", file(c, json!({ "viewOnce": c["view_once"] }))),
        "gif" => ("videoMessage", file(c, json!({ "gifPlayback": true }))),
        "video_note" => ("ptvMessage", file(c, json!({}))),
        "voice" => ("audioMessage", file(c, json!({ "ptt": true }))),
        "audio" => ("audioMessage", file(c, json!({ "ptt": false }))),
        "document" => {
            let name = &c["file"]["name"];
            ("documentMessage", file(c, json!({ "fileName": name, "title": name })))
        }
        "sticker" => ("stickerMessage", file(c, json!({ "isAnimated": c["file"]["facts"]["animated"] }))),
        "location" => (
            "locationMessage",
            json!({ "degreesLatitude": c["latitude"], "degreesLongitude": c["longitude"], "name": c["name"],
                    "address": c["address"], "url": c["url"] }),
        ),
        "live_location" => (
            "liveLocationMessage",
            json!({ "degreesLatitude": c["latitude"], "degreesLongitude": c["longitude"], "caption": c["caption"] }),
        ),
        "contacts" => match &rows(c["contacts"].clone())[..] {
            [one] => ("contactMessage", card(one)),
            all => (
                "contactsArrayMessage",
                json!({ "displayName": format!("{} contacts", all.len()), "contacts": all.iter().map(card).collect::<Vec<_>>() }),
            ),
        },
        "poll" | "quiz" => {
            let options: Vec<Value> =
                rows(c["options"].clone()).into_iter().map(|o| json!({ "optionName": o })).collect();
            let choices = c["choices"].as_i64().unwrap_or(1);
            (
                "pollCreationMessageV3",
                json!({ "name": c["question"], "options": options, "selectableOptionsCount": choices }),
            )
        }
        "list" => {
            let row = |r: &Value| json!({ "title": r["title"], "description": r["description"], "rowId": r["id"] });
            let section = |s: &Value| {
                let all: Vec<Value> = rows(s["rows"].clone()).iter().map(row).collect();
                json!({ "title": s["title"], "rows": all })
            };
            let sections: Vec<Value> = rows(c["sections"].clone()).iter().map(section).collect();
            (
                "listMessage",
                json!({ "title": c["title"], "description": c["text"], "buttonText": c["button"], "footerText": c["footer"],
                        "listType": "SINGLE_SELECT", "sections": sections }),
            )
        }
        "buttons" => {
            let button = |b: &Value| json!({ "buttonId": b["id"], "buttonText": { "displayText": b["text"] }, "type": b["type"] });
            let all: Vec<Value> = rows(c["buttons"].clone()).iter().map(button).collect();
            (
                "buttonsMessage",
                json!({ "contentText": c["text"], "text": c["title"], "footerText": c["footer"], "buttons": all }),
            )
        }
        "choice" if c["from"] == "list" => (
            "listResponseMessage",
            json!({ "title": c["text"], "listType": "SINGLE_SELECT", "description": c["description"],
                    "singleSelectReply": { "selectedRowId": c["id"] } }),
        ),
        "choice" => {
            ("buttonsResponseMessage", json!({ "selectedButtonId": c["id"], "selectedDisplayText": c["text"] }))
        }
        "order" => (
            "orderMessage",
            json!({ "orderId": c["order"], "token": c["token"], "orderTitle": c["title"], "message": c["text"],
                    "itemCount": c["items"], "totalAmount1000": c["total_1000"], "totalCurrencyCode": c["currency"],
                    "sellerJid": c["seller"] }),
        ),
        "product" => (
            "productMessage",
            json!({ "businessOwnerJid": c["owner"], "product": {
                "productId": c["product_id"], "title": c["title"], "description": c["description"],
                "currencyCode": c["currency"], "url": c["url"] } }),
        ),
        "event" => {
            ("eventMessage", json!({ "name": c["name"], "description": c["description"], "joinLink": c["join_link"] }))
        }
        // It has no name there, so its words come as a text.
        _ => {
            let words = [&c["text"], &c["caption"], &c["title"], &c["name"]].into_iter().find_map(Value::as_str);
            return ("unknown", known(json!({ "conversation": words })));
        }
    };
    (kind, json!({ kind: known(inner) }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_of_whatsapp_is_told_the_short_way() {
        let raw = json!({ "messageContextInfo": {}, "extendedTextMessage": { "text": "Hi", "contextInfo": { "stanzaId": "A" } } });
        let (kind, message, context) = from_raw(raw).unwrap();
        assert_eq!(
            (kind.as_str(), &message["conversation"], &context["stanzaId"]),
            ("conversation", &json!("Hi"), &json!("A"))
        );
        assert!(message.get("extendedTextMessage").is_none());
        let file = json!({ "documentMessage": { "fileName": "a.pdf", "caption": "Read" } });
        let raw = json!({ "documentWithCaptionMessage": { "message": file } });
        assert_eq!(from_raw(raw).unwrap(), ("documentMessage".into(), file, Value::Null));
        // The official API writes messages in a form of its own.
        assert!(from_raw(json!({ "from": "447700900123", "type": "text", "text": { "body": "Hi" } })).is_none());
    }

    #[test]
    fn what_we_know_is_written_in_its_words() {
        let photo =
            json!({ "type": "image", "file": { "mime": "image/jpeg", "facts": { "size": 9 } }, "caption": "Look" });
        let (kind, message) = written(&photo);
        assert_eq!(
            (kind, &message[kind]["caption"], &message[kind]["fileLength"]),
            ("imageMessage", &json!("Look"), &json!("9"))
        );
        let poll = json!({ "type": "poll", "question": "Tea?", "options": ["Yes", "No"], "choices": 1 });
        assert_eq!(written(&poll).1["pollCreationMessageV3"]["options"][1]["optionName"], "No");
        assert_eq!(
            written(&json!({ "type": "carousel", "text": "New" })),
            ("unknown", json!({ "conversation": "New" }))
        );
    }
}
