//! What Meta's webhook says, in the words the rest of the gateway knows.

use serde_json::{Map, Value, json};

use crate::content::{ContactCard, Content};
use crate::engine::{Change, Inbound, Known, LinkEvent, Mark, Past, PastChat};
use crate::ops::types::{Address, Facts, Media, Origin};

fn text(v: &Value) -> Option<String> {
    v.as_str().filter(|s| !s.is_empty()).map(str::to_owned)
}

/// Meta writes the time as text in one place and as a number in the next.
fn when(v: &Value) -> i64 {
    v.as_i64().or_else(|| v.as_str()?.parse().ok()).unwrap_or_default()
}

fn scoped(id: &Value) -> Option<String> {
    text(id).map(|id| format!("{id}@lid"))
}

/// A person, by phone number when Meta names it and by the business-scoped id otherwise (`US.1349...`).
pub fn person(number: &Value, scoped: &Value) -> Option<String> {
    let digits =
        text(number).map(|n| n.chars().filter(char::is_ascii_digit).collect::<String>()).filter(|n| !n.is_empty());
    digits.map(|n| format!("{n}@s.whatsapp.net")).or_else(|| self::scoped(scoped))
}

/// A file stays with Meta for 30 days. Its id is in `raw`, so it is fetched the way a file of a linked number is.
fn file(of: &Value) -> Media {
    let facts = Facts { sha256: text(&of["sha256"]), animated: of["animated"] == true, ..Facts::default() };
    Media { mime: text(&of["mime_type"]), name: text(&of["filename"]), facts: Some(facts), ..Media::default() }
}

fn contact(card: &Value) -> ContactCard {
    let name = text(&card["name"]["formatted_name"]).unwrap_or_default();
    ContactCard {
        name,
        phone: text(&card["phones"][0]["wa_id"]).or_else(|| text(&card["phones"][0]["phone"])),
        organization: text(&card["org"]["company"]),
        email: text(&card["emails"][0]["email"]),
        url: text(&card["urls"][0]["url"]),
        vcard: None,
    }
}

/// What a message says. `m` holds `type` and the field of that name.
pub fn content(m: &Value) -> Content {
    let kind = m["type"].as_str().unwrap_or_default();
    let it = &m[kind];
    let caption = text(&it["caption"]);
    let choice = |id: &Value, title: &Value, about: Option<String>, from: &str| Content::Choice {
        id: text(id).unwrap_or_default(),
        text: text(title).unwrap_or_default(),
        description: about,
        from: from.into(),
    };
    match kind {
        "text" => Content::Text { text: text(&it["body"]).unwrap_or_default(), link_preview: true },
        "image" => Content::Image { file: file(it), caption, view_once: false, compress: false },
        "video" => Content::Video { file: file(it), caption, view_once: false, compress: false },
        "audio" if it["voice"] == true => Content::Voice { file: file(it), view_once: false },
        "audio" => Content::Audio { file: file(it) },
        "document" => Content::Document { file: file(it), caption },
        "sticker" => Content::Sticker { file: file(it) },
        "location" => Content::Location {
            latitude: it["latitude"].as_f64().unwrap_or_default(),
            longitude: it["longitude"].as_f64().unwrap_or_default(),
            name: text(&it["name"]),
            address: text(&it["address"]),
            url: text(&it["url"]),
            picture: None,
        },
        "contacts" => Content::Contacts { contacts: it.as_array().into_iter().flatten().map(contact).collect() },
        "button" => choice(&it["payload"], &it["text"], None, "template"),
        "interactive" => match it["type"].as_str() {
            Some("button_reply") => choice(&it["button_reply"]["id"], &it["button_reply"]["title"], None, "buttons"),
            Some("list_reply") => {
                let row = &it["list_reply"];
                choice(&row["id"], &row["title"], text(&row["description"]), "list")
            }
            // The answers of a form, as the form named them.
            Some("nfm_reply") => {
                let form = &it["nfm_reply"];
                choice(&form["response_json"], &form["body"], None, "flow")
            }
            other => Content::Other { kind: format!("interactive.{}", other.unwrap_or("unknown")), text: None },
        },
        "order" => {
            let items = it["product_items"].as_array().cloned().unwrap_or_default();
            let sum = items
                .iter()
                .map(|i| i["item_price"].as_f64().unwrap_or_default() * i["quantity"].as_f64().unwrap_or(1.0))
                .sum::<f64>();
            Content::Order {
                order: String::new(),
                token: String::new(),
                title: None,
                text: text(&it["text"]),
                items: i32::try_from(items.len()).ok(),
                total_1000: Some((sum * 1000.0).round() as i64),
                currency: items.first().and_then(|i| text(&i["currency"])),
                seller: None,
            }
        }
        // WhatsApp keeps polls and other new kinds to the phone.
        "unsupported" => Content::Unreadable { reason: "phone_only".into() },
        other => Content::Other { kind: other.into(), text: None },
    }
}

/// One entry of `messages`. `contacts` stands beside it. `to` is the chat of a message that this number wrote itself, on the
/// phone.
pub fn message(m: &Value, contacts: &Value, to: Option<&String>) -> Option<Inbound> {
    let id = text(&m["id"])?;
    let sender = person(&m["from"], &m["from_user_id"])?;
    let who = contacts.as_array().into_iter().flatten().find(|c| {
        !c["wa_id"].is_null() && c["wa_id"] == m["from"] || !c["user_id"].is_null() && c["user_id"] == m["from_user_id"]
    });
    let chat = match (text(&m["group_id"]), to) {
        (Some(group), _) => format!("{group}@g.us"),
        (None, Some(to)) => to.clone(),
        (None, None) => sender.clone(),
    };
    let change = match m["type"].as_str() {
        Some("reaction") => Some(Change::Reaction {
            target: text(&m["reaction"]["message_id"])?,
            emoji: text(&m["reaction"]["emoji"]).unwrap_or_default(),
        }),
        Some("edit") => Some(Change::Edit {
            target: text(&m["edit"]["original_message_id"])?,
            content: Box::new(content(&m["edit"]["message"])),
        }),
        Some("revoke") => Some(Change::Revoke { target: text(&m["revoke"]["original_message_id"])?, by_admin: false }),
        _ => None,
    };
    let context = &m["context"];
    let ad = &m["referral"];
    let mut referral = Map::new();
    for (ours, theirs) in [
        ("ctwa_clid", "ctwa_clid"),
        ("source_url", "source_url"),
        ("source_id", "source_id"),
        ("source_type", "source_type"),
        ("ad_title", "headline"),
        ("ad_body", "body"),
    ] {
        if let Some(value) = text(&ad[theirs]) {
            referral.insert(ours.into(), value.into());
        }
    }
    let often = context["frequently_forwarded"] == true;
    let origin = Origin {
        referral,
        forwarded: often || context["forwarded"] == true,
        forwarding_score: often.then_some(5),
        ..Origin::default()
    };
    Some(Inbound {
        id,
        chat,
        sender,
        from_me: to.is_some(),
        name: who.and_then(|c| text(&c["profile"]["name"])).unwrap_or_default(),
        content: content(m),
        change,
        reply_to: text(&context["id"]),
        mentions: Vec::<Address>::new(),
        sender_lid: scoped(&m["from_user_id"]),
        username: who.and_then(|c| text(&c["profile"]["username"])),
        origin: Some(origin),
        raw: Some(m.to_string().into_bytes()),
        at: when(&m["timestamp"]),
    })
}

/// One entry of `statuses`. `ours` is our id of the message: `biz_opaque_callback_data`, or the row that knows Meta's id.
/// A message that failed is not among these: `failure` reads why.
pub fn status(s: &Value, ours: String) -> Option<LinkEvent> {
    let at = when(&s["timestamp"]);
    let mark = match s["status"].as_str()? {
        "sent" => return Some(LinkEvent::Ack { id: ours, refused: None }),
        "delivered" => Mark::Delivered,
        "read" => Mark::Read,
        "played" => Mark::Played,
        _ => return None,
    };
    let one = person(&s["recipient_id"], &s["recipient_user_id"]);
    let (chat, from) = if s["recipient_type"] == "group" {
        let who = person(&s["recipient_participant_id"], &s["recipient_participant_user_id"])?;
        (format!("{}@g.us", s["recipient_id"].as_str()?), who)
    } else {
        (one.clone()?, one?)
    };
    Some(LinkEvent::Receipt { ids: vec![ours], chat, from, lid: scoped(&s["recipient_user_id"]), mark, at })
}

/// A message that shows as a change of the person: a new phone number.
pub fn new_number(m: &Value) -> Option<LinkEvent> {
    let it = &m["system"];
    if m["type"] != "system" || it["type"] != "user_changed_number" {
        return None;
    }
    let (old, new) = (person(&m["from"], &it["previous_user_id"])?, person(&it["wa_id"], &it["user_id"])?);
    Some(LinkEvent::Person { event: "contact.number_changed", data: json!({ "id": new, "old_id": old }) })
}

/// Chats and messages of a phone that uses the WhatsApp Business app and the official API together.
pub fn past(part: &Value, own: &str) -> Past {
    let mut past =
        Past { progress: part["metadata"]["progress"].as_u64().and_then(|p| u32::try_from(p).ok()), ..Past::default() };
    for thread in part["threads"].as_array().into_iter().flatten() {
        let Some(chat) = person(&thread["id"], &thread["context"]["user_id"]) else { continue };
        let mut last_at = None;
        for m in thread["messages"].as_array().into_iter().flatten() {
            let from_me = person(&m["from"], &Value::Null).as_deref() == Some(own);
            let Some(mut one) = message(m, &Value::Null, from_me.then_some(&chat)) else { continue };
            // The file itself can follow in a message of its own.
            if m["type"] == "media_placeholder" {
                one.content = Content::Unreadable { reason: "phone_only".into() };
            }
            last_at = last_at.max(Some(one.at));
            past.messages.push(one);
        }
        past.chats.push(PastChat { id: chat, last_at, ..PastChat::default() });
    }
    past
}

/// The address book of the phone, one change after the other.
pub fn people(value: &Value) -> Vec<Known> {
    let one = |change: &Value| {
        let it = &change["contact"];
        Some(Known {
            id: person(&it["phone_number"], &it["user_id"])?,
            lid: scoped(&it["user_id"]),
            saved_name: text(&it["full_name"]).or_else(|| text(&it["first_name"])),
            removed: change["action"] == "remove",
            ..Known::default()
        })
    };
    value["state_sync"].as_array().into_iter().flatten().filter(|c| c["type"] == "contact").filter_map(one).collect()
}
