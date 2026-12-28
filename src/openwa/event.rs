//! Our events in the form of OpenWA's webhooks, for a receiver that was written for them. Names and fields are those of
//! version 0.42.0.

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::message::{About, body as words, kind, told as message};
use super::session::id_of;
use super::word;
use crate::core::{Core, STATUS};
use crate::gowa::{known, rows};
use crate::schedule::moment;
use crate::waha::event::at;
use crate::waha::message::{their, theirs};
use crate::webhook::Wish;

/// Its names, and the events of ours that carry the same news.
pub const EVENTS: [(&str, &[&str]); 25] = [
    ("message.received", &["message"]),
    ("message.sent", &["message", "message.sent"]),
    ("message.ack", &["message.ack", "message.failed"]),
    ("message.receipt", &["message.ack"]),
    ("message.failed", &["message.failed"]),
    ("message.revoked", &["message.revoked"]),
    ("message.reaction", &["message.reaction"]),
    ("message.edited", &["message.edited"]),
    ("status.received", &["message"]),
    ("session.status", &["device.connected", "device.disconnected", "device.logged_out", "device.qr"]),
    ("session.qr", &["device.qr"]),
    ("session.authenticated", &["device.connected"]),
    ("session.disconnected", &["device.disconnected", "device.logged_out"]),
    ("presence.update", &["presence", "chat_presence"]),
    ("event.response", &["message.event_answer"]),
    ("poll.vote", &["message.poll_vote"]),
    ("chat.update", &["chat.changed"]),
    ("group.join", &["group.participants"]),
    ("group.leave", &["group.participants"]),
    ("group.update", &["group.info", "group.participants"]),
    ("group.join_request", &["group.participants"]),
    ("call.received", &["call.offer"]),
    ("call.accepted", &["call.accept"]),
    ("call.rejected", &["call.reject"]),
    ("call.missed", &["call.terminate"]),
];
/// Two more that it has and nothing here says.
const OTHERS: [&str; 2] = ["session.reconnect_loop", "session.restriction"];

pub fn is_event(name: &str) -> bool {
    EVENTS.iter().any(|(theirs, _)| *theirs == name)
}

/// Whether OpenWA itself would take this name.
pub(super) fn is_known(name: &str) -> bool {
    is_event(name) || OTHERS.contains(&name)
}

/// Whether a webhook with these names wants to hear this event of ours. No names mean all of them.
pub fn wants(wanted: &[String], event: &str) -> bool {
    EVENTS
        .iter()
        .any(|(theirs, ours)| (wanted.is_empty() || wanted.iter().any(|w| w == theirs)) && ours.contains(&event))
}

/// The headers of a request, which repeat what stands in its body.
pub fn headers(body: &str, attempts: i64) -> Vec<(&'static str, String)> {
    let told: Value = serde_json::from_str(body).unwrap_or_default();
    let of = |name: &str| told[name].as_str().unwrap_or("test").to_owned();
    vec![
        ("X-OpenWA-Event", of("event")),
        ("X-OpenWA-Idempotency-Key", of("idempotencyKey")),
        ("X-OpenWA-Delivery-Id", of("deliveryId")),
        ("X-OpenWA-Retry-Count", attempts.to_string()),
    ]
}

/// A message in an event of ours.
fn written(own: &str, p: &Value) -> Value {
    let about = About {
        id: word(&p["id"]),
        chat: word(&p["chat_id"]),
        from_me: p["is_from_me"] == true,
        sender: word(&p["from"]),
        own,
        name: p["from_name"].as_str(),
        at: at(p),
        reply_to: p["replied_to_id"].as_str(),
        quoted: p["quoted_body"].as_str(),
        mentions: serde_json::from_value(p["mentions"].clone()).unwrap_or_default(),
    };
    message(&about, &p["content"], &p["file"])
}

/// What this event is for OpenWA. One of ours can be several of its.
fn all(session: &str, own: &str, event: &str, p: &Value) -> Vec<(&'static str, Value)> {
    let (chat, time) = (word(&p["chat_id"]), at(p));
    let status = |status: &str| ("session.status", json!({ "sessionId": session, "status": status }));
    let group = |name, who: &Value| {
        let who: Vec<Value> = rows(who.clone()).iter().map(their).collect();
        (name, known(json!({ "groupId": chat, "participantIds": who, "timestamp": time, "actorId": their(&p["by"]) })))
    };
    match event {
        "message" => {
            let each = p["messages"].as_array().map_or(std::slice::from_ref(p), Vec::as_slice);
            let one = |m: &Value| match (word(&m["chat_id"]) == STATUS, m["is_from_me"] == true) {
                (_, true) => ("message.sent", written(own, m)),
                (true, _) => {
                    let (posted, content) = (at(m), &m["content"]);
                    let caption = Some(words(content)).filter(|t| !t.is_empty());
                    let who = known(json!({ "id": their(&m["from"]), "pushName": m["from_name"] }));
                    let told = known(json!({
                        "sessionId": session, "statusId": m["id"], "contact": who, "type": kind(word(&content["type"])),
                        "caption": caption, "hasMedia": content["file"].is_object(), "mediaOmitted": true,
                        "postedAt": crate::webhook::rfc3339(posted), "expiresAt": crate::webhook::rfc3339(posted + 86_400),
                    }));
                    ("status.received", told)
                }
                _ => ("message.received", written(own, m)),
            };
            each.iter().map(one).collect()
        }
        "message.sent" => vec![("message.sent", written(own, p))],
        "message.failed" => {
            let told = json!({ "id": p["id"], "messageId": p["id"], "status": "failed", "ack": -1 });
            vec![("message.ack", told.clone()), ("message.failed", told)]
        }
        "message.ack" => {
            let receipt = word(&p["receipt_type"]);
            let (state, ack) = super::message::state(receipt);
            let mut out = Vec::new();
            for id in rows(p["ids"].clone()) {
                let told = json!({ "id": id, "messageId": id, "status": state, "ack": ack, "chatId": theirs(chat) });
                out.push(("message.ack", told));
                if chat.ends_with("@g.us") {
                    let told = json!({ "id": id, "messageId": id, "chatId": chat, "participant": their(&p["from"]),
                                       "status": receipt, "timestamp": time });
                    out.push(("message.receipt", told));
                }
            }
            out
        }
        "message.revoked" => {
            let (from, to) = if p["is_from_me"] == true { (own, chat) } else { (chat, own) };
            let told = json!({ "id": p["id"], "revokedId": p["revoked_message_id"], "chatId": theirs(chat), "from": theirs(from),
                               "to": theirs(to), "type": "revoked", "body": "", "timestamp": time });
            vec![("message.revoked", told)]
        }
        "message.reaction" => {
            let told = json!({ "messageId": p["reacted_message_id"], "chatId": theirs(chat), "reaction": p["reaction"],
                               "senderId": their(&p["from"]) });
            vec![("message.reaction", told)]
        }
        "message.edited" => {
            let whole = written(own, p);
            let mut told = json!({ "messageId": p["original_message_id"], "senderId": their(&p["from"]),
                                   "hasMedia": p["content"]["file"].is_object() });
            for name in
                ["chatId", "body", "from", "to", "fromMe", "isGroup", "type", "author", "mentionedIds", "timestamp"]
            {
                told[name] = whole[name].clone();
            }
            vec![("message.edited", known(told))]
        }
        "message.poll_vote" => {
            let told = json!({ "pollMessageId": p["poll_message_id"], "chatId": theirs(chat), "voterId": their(&p["from"]),
                               "selectedOptions": p["options"], "timestamp": time, "timestampMs": time * 1000, "sessionId": session });
            vec![("poll.vote", told)]
        }
        "message.event_answer" => {
            let told = json!({
                "sessionId": session, "eventMessageId": p["event_message_id"], "chatId": theirs(chat),
                "responderId": their(&p["from"]), "contact": known(json!({ "pushName": p["from_name"] })),
                "fromMe": p["is_from_me"] == true, "response": p["answer"].as_str().unwrap_or("unknown"),
                "responseMessageId": p["id"], "timestamp": time,
            });
            vec![("event.response", told)]
        }
        "device.qr" => {
            let mut out = vec![status("qr_ready")];
            if let Some(Ok(qr)) = p["code"].as_str().map(crate::http::data_url) {
                out.push(("session.qr", json!({ "sessionId": session, "qr": qr })));
            }
            out
        }
        "device.connected" => {
            let phone = word(&p["jid"]).split(['@', ':']).next();
            let told = json!({ "sessionId": session, "phone": phone, "pushName": word(&p["name"]) });
            vec![("session.authenticated", told), status("ready")]
        }
        "device.disconnected" | "device.logged_out" => {
            let reason = p["message"].as_str().or(p["reason"].as_str()).unwrap_or(event);
            vec![("session.disconnected", json!({ "sessionId": session, "reason": reason })), status("disconnected")]
        }
        "presence" | "chat_presence" => {
            let state = match (word(&p["state"]), word(&p["media"])) {
                ("composing", "audio") => "recording",
                ("composing", _) => "composing",
                ("paused", _) => "paused",
                ("available", _) => "available",
                _ => "unavailable",
            };
            let from = word(&p["from"]);
            let seen = p["last_seen"].as_str().and_then(|t| moment(t, None).ok());
            let one = known(json!({ "id": theirs(from), "state": state, "lastSeen": seen }));
            let within = p["chat_id"].as_str().unwrap_or(from);
            vec![("presence.update", json!({ "sessionId": session, "chatId": theirs(within), "participants": [one] }))]
        }
        "chat.changed" if p["archived"].is_boolean() || !p["muted_until"].is_null() => {
            let until = p["muted_until"].as_i64();
            let told = json!({ "chatId": theirs(chat), "muted": until.is_some_and(|until| until > time), "muteExpiration": until,
                               "archived": p["archived"] == true, "sessionId": session, "changedAt": time });
            vec![("chat.update", known(told))]
        }
        "chat.changed" => Vec::new(),
        "group.participants" => match word(&p["type"]) {
            "join" => vec![group("group.join", &p["jids"])],
            "leave" => vec![group("group.leave", &p["jids"])],
            "request" => vec![group("group.join_request", &p["jids"])],
            "promote" | "demote" => vec![group("group.update", &p["jids"])],
            _ => Vec::new(),
        },
        "group.info" => {
            let (name, mut told) = group("group.update", &json!([]));
            told["changes"] =
                known(json!({ "subject": p["name"], "description": p["description"], "announce": p["announce"],
                                            "locked": p["locked"] }));
            vec![(name, told)]
        }
        "call.offer" | "call.accept" | "call.reject" | "call.terminate" => {
            let mut told = json!({ "callId": p["call_id"], "from": their(&p["from"]), "isVideo": p["video"] == true,
                                   "isGroup": p["group_jid"].is_string(), "timestamp": time });
            let outcome = match event {
                "call.accept" => ("call.accepted", "accepted"),
                "call.reject" => ("call.rejected", "rejected"),
                "call.terminate" if p["state"] == "missed" => ("call.missed", "missed"),
                "call.terminate" => return Vec::new(),
                _ => return vec![("call.received", told)],
            };
            (told["sessionId"], told["outcome"]) = (session.into(), outcome.1.into());
            vec![(outcome.0, told)]
        }
        // The sample that shows whether the address works.
        _ => vec![("test", p.clone())],
    }
}

/// The requests an event becomes: the address and the body of each.
pub fn told(core: &Core, wish: &Wish, url: &str, body: &str) -> Vec<(String, String)> {
    let Ok(parsed) = serde_json::from_str::<Value>(body) else { return Vec::new() };
    let session = id_of(core, word(&parsed["device_id"]));
    let wanted = |event: &str| event == "test" || wish.events.is_empty() || wish.events.iter().any(|w| w == event);
    let one = |(row, (event, data)): (usize, (&str, Value))| {
        // The same event keeps its key when it is sent again.
        let key = hex::encode(Sha256::digest(format!("{row}{event}{url}{body}")));
        let whole = json!({ "event": event, "timestamp": parsed["timestamp"], "sessionId": session, "idempotencyKey": &key[..40],
                            "deliveryId": format!("dlv_{}", &key[40..]), "data": data });
        (url.to_owned(), whole.to_string())
    };
    let news = all(&session, word(&parsed["device_jid"]), word(&parsed["event"]), &parsed["payload"]);
    news.into_iter().filter(|(event, _)| wanted(event)).enumerate().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_names_reach_our_events() {
        let one = |name: &str| vec![name.to_owned()];
        assert!(wants(&one("message.sent"), "message.sent") && !wants(&one("message.received"), "message.sent"));
        assert!(wants(&[], "device.qr") && !is_event("session.restriction") && is_known("session.restriction"));
        let ours: Vec<&str> = crate::events::names().collect();
        let gone: Vec<_> = EVENTS.iter().flat_map(|e| e.1).filter(|e| !ours.contains(e)).collect();
        assert!(gone.is_empty(), "{gone:?}");
    }

    #[test]
    fn a_status_is_no_message() {
        let p = json!({ "id": "A", "chat_id": STATUS, "from": "447700900123@s.whatsapp.net", "timestamp": "2026-12-28T08:00:00Z",
                        "content": { "type": "text", "text": "Hi" } });
        let told = all("shop", "447700900100@s.whatsapp.net", "message", &p);
        assert_eq!((told[0].0, &told[0].1["contact"]["id"]), ("status.received", &json!("447700900123@c.us")));
        let told = headers(r#"{"event":"message.sent","idempotencyKey":"k","deliveryId":"d"}"#, 2);
        assert_eq!((told[0].1.as_str(), told[3].1.as_str()), ("message.sent", "2"));
    }
}
