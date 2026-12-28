//! Our events in the form of WAHA's webhooks, for a receiver that was written for them. Names and fields are those of
//! version 2026.11.1 with the engine NOWEB.

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::groups::role;
use super::message::{ack, id_of, their, theirs, told as message};
use super::session::{environment, kept};
use super::word;
use crate::core::Core;
use crate::evolution_api::event::about;
use crate::evolution_api::message::status;
use crate::gowa::rows;
use crate::schedule::moment;
use crate::webhook::Wish;

/// Its names, and the events of ours that carry the same news.
pub const EVENTS: [(&str, &[&str]); 23] = [
    ("session.status", &["device.connected", "device.disconnected", "device.logged_out", "device.qr"]),
    ("message", &["message"]),
    ("message.any", &["message", "message.sent"]),
    ("message.reaction", &["message.reaction"]),
    ("message.ack", &["message.ack"]),
    ("message.ack.group", &["message.ack"]),
    ("message.revoked", &["message.revoked"]),
    ("message.edited", &["message.edited"]),
    ("group.v2.join", &["group.joined"]),
    ("group.v2.leave", &["group.participants"]),
    ("group.v2.update", &["group.info"]),
    ("group.v2.participants", &["group.participants"]),
    ("presence.update", &["presence", "chat_presence"]),
    ("poll.vote", &["message.poll_vote"]),
    ("chat.archive", &["chat.changed"]),
    ("call.received", &["call.offer"]),
    ("call.accepted", &["call.accept"]),
    ("call.rejected", &["call.reject", "call.terminate"]),
    ("label.upsert", &["label.edit"]),
    ("label.deleted", &["label.edit"]),
    ("label.chat.added", &["label.association"]),
    ("label.chat.deleted", &["label.association"]),
    ("message.waiting", &["message.unreadable"]),
];

/// The colours of labels, by their number.
const COLORS: [&str; 20] = [
    "#ff9485", "#64c4ff", "#ffd429", "#dfaef0", "#99b6c1", "#55ccb3", "#ff9dff", "#d3a91d", "#6d7cce", "#d7e752",
    "#00d0e2", "#ffc5c7", "#93ceac", "#f74848", "#00a0f2", "#83e422", "#ffaf04", "#b5ebff", "#9ba6ff", "#9368cf",
];

pub fn is_event(name: &str) -> bool {
    EVENTS.iter().any(|(theirs, _)| *theirs == name)
}

/// Whether a webhook with these names wants to hear this event of ours. No names mean all of them.
pub fn wants(wanted: &[String], event: &str) -> bool {
    EVENTS
        .iter()
        .any(|(theirs, ours)| (wanted.is_empty() || wanted.iter().any(|w| w == theirs)) && ours.contains(&event))
}

pub(crate) fn at(p: &Value) -> i64 {
    p["timestamp"].as_str().and_then(|t| moment(t, None).ok()).unwrap_or_else(crate::core::now)
}

/// The message something happened to, from the side of the one who sent it.
fn target(chat: &str, from_me: bool, id: &str, sender: &str) -> Value {
    let (shared, there) = (chat.ends_with("@g.us"), theirs(chat));
    let from = if from_me { json!("me") } else { json!(theirs(if shared { sender } else { chat })) };
    let to = if from_me || shared { json!(there) } else { json!("me") };
    json!({ "id": id_of(from_me, chat, id, sender), "to": to, "from": from, "fromMe": from_me })
}

fn session(device: &str, status: &str, at: i64) -> (&'static str, Value) {
    let point = json!([{ "status": status, "timestamp": at * 1000 }]);
    ("session.status", json!({ "name": device, "status": status, "statuses": point }))
}

fn presence(p: &Value) -> Value {
    let state = match (word(&p["state"]), word(&p["media"])) {
        ("composing", "audio") => "recording",
        ("composing", _) => "typing",
        ("paused", _) => "paused",
        ("available", _) => "online",
        _ => "offline",
    };
    let from = word(&p["from"]);
    let seen = p["last_seen"].as_str().and_then(|t| moment(t, None).ok());
    let one = json!({ "participant": theirs(from), "lastKnownPresence": state, "lastSeen": seen });
    json!({ "id": theirs(p["chat_id"].as_str().unwrap_or(from)), "presences": [one] })
}

/// What this event is for WAHA. One of ours can be several of its.
fn all(core: &Core, device: &str, base: &str, jid: &Value, event: &str, p: &Value) -> Vec<(&'static str, Value)> {
    let chat = word(&p["chat_id"]);
    let group = json!({ "id": chat });
    let written =
        |one: &Value, state| message(device, base, about(one, state), &one["content"], one.get("raw").cloned());
    match event {
        "message" => {
            let each = p["messages"].as_array().map_or(std::slice::from_ref(p), Vec::as_slice);
            let mut out = Vec::new();
            for one in each {
                let told = written(one, "DELIVERY_ACK");
                if one["is_from_me"] != true {
                    out.push(("message", told.clone()));
                }
                out.push(("message.any", told));
            }
            out
        }
        "message.sent" => vec![("message.any", written(p, "SERVER_ACK"))],
        "message.unreadable" => vec![("message.waiting", written(p, "DELIVERY_ACK"))],
        "message.reaction" => {
            let mut told = written(p, "DELIVERY_ACK");
            let id = id_of(p["reacted_from_me"] == true, chat, word(&p["reacted_message_id"]), "");
            told["reaction"] = json!({ "text": p["reaction"], "messageId": id });
            vec![("message.reaction", told)]
        }
        "message.poll_vote" => {
            let (from_me, from) = (p["is_from_me"] == true, word(&p["from"]));
            let mut vote = target(chat, from_me, word(&p["id"]), from);
            vote["selectedOptions"] = p["options"].clone();
            vote["timestamp"] = (at(p) * 1000).into();
            vec![("poll.vote", json!({ "vote": vote, "poll": target(chat, true, word(&p["poll_message_id"]), "") }))]
        }
        "message.edited" => {
            let mut told = written(p, "DELIVERY_ACK");
            told["editedMessageId"] = p["original_message_id"].clone();
            vec![("message.edited", told)]
        }
        "message.revoked" => {
            let after = written(p, "DELIVERY_ACK");
            vec![(
                "message.revoked",
                json!({ "after": after, "before": null, "revokedMessageId": p["revoked_message_id"] }),
            )]
        }
        "message.ack" => {
            let (shared, (level, name)) = (chat.ends_with("@g.us"), ack(status(word(&p["receipt_type"]))));
            let one = |id: &Value| {
                let told = json!({
                    "id": id_of(true, chat, word(id), word(jid)), "from": theirs(chat), "to": shared.then(|| theirs(chat)),
                    "participant": shared.then(|| their(&p["from"])), "fromMe": true, "ack": level, "ackName": name,
                });
                (if shared { "message.ack.group" } else { "message.ack" }, told)
            };
            rows(p["ids"].clone()).iter().map(one).collect()
        }
        "presence" | "chat_presence" => vec![("presence.update", presence(p))],
        "chat.changed" if p["archived"].is_boolean() => {
            vec![("chat.archive", json!({ "id": theirs(chat), "archived": p["archived"], "timestamp": at(p) }))]
        }
        "group.joined" => {
            let known = json!({ "id": chat, "subject": core.name_of(device, chat), "participants": [] });
            vec![("group.v2.join", json!({ "timestamp": at(p) * 1000, "group": known }))]
        }
        "group.info" => {
            let mut known = json!({ "id": chat });
            for (theirs, value) in [
                ("subject", p["name"].clone()),
                ("description", p["description"].clone()),
                ("membersCanSendMessages", p["announce"].as_bool().map(|only| !only).into()),
                ("newMembersApprovalRequired", p["join_approval"].clone()),
            ] {
                if !value.is_null() {
                    known[theirs] = value;
                }
            }
            vec![("group.v2.update", json!({ "timestamp": at(p) * 1000, "group": known }))]
        }
        "group.participants" => {
            let kind = word(&p["type"]);
            let now_is = match kind {
                "join" | "demote" => "participant",
                "leave" => "left",
                "promote" => role(&json!("admin")),
                _ => return Vec::new(),
            };
            let who = rows(p["jids"].clone());
            let person = |id: &Value| {
                let phone = id.as_str().filter(|id| !id.ends_with("@lid")).map(theirs);
                json!({ "id": their(id), "pn": phone, "role": now_is })
            };
            let people: Vec<Value> = who.iter().map(person).collect();
            let time = at(p) * 1000;
            let told = json!({ "group": group, "type": kind, "timestamp": time, "participants": people });
            let mut out = vec![("group.v2.participants", told)];
            if kind == "leave" && who.iter().any(|id| theirs(word(id)) == theirs(word(jid))) {
                out.push(("group.v2.leave", json!({ "timestamp": time, "group": group })));
            }
            out
        }
        "device.connected" => vec![session(device, "WORKING", at(p))],
        "device.qr" => vec![session(device, "SCAN_QR_CODE", at(p))],
        "device.logged_out" => vec![session(device, "FAILED", at(p))],
        "device.disconnected" => {
            vec![session(device, if p["auto_reconnect"] == true { "STARTING" } else { "STOPPED" }, at(p))]
        }
        "call.offer" | "call.accept" | "call.reject" | "call.terminate" => {
            let name = match event {
                "call.offer" => "call.received",
                "call.accept" => "call.accepted",
                _ => "call.rejected",
            };
            let told = json!({
                "id": p["call_id"], "from": their(&p["from"]), "timestamp": at(p), "isVideo": p["video"] == true,
                "isGroup": p["group_jid"].is_string(), "_data": p,
            });
            vec![(name, told)]
        }
        "label.edit" => {
            let color = p["color"].as_u64().unwrap_or(0);
            let hex = COLORS.get(color as usize).unwrap_or(&"#000000");
            let told = json!({ "id": p["label_id"], "name": p["name"], "color": color, "colorHex": hex });
            vec![(if p["deleted"] == true { "label.deleted" } else { "label.upsert" }, told)]
        }
        "label.association" => {
            let told = json!({ "labelId": p["label_id"], "label": null, "chatId": theirs(chat) });
            vec![(if p["labeled"] == true { "label.chat.added" } else { "label.chat.deleted" }, told)]
        }
        "chat.changed" => Vec::new(),
        // The sample that shows whether the address works.
        _ => vec![("test", p.clone())],
    }
}

/// The requests an event becomes: the address and the body of each.
pub fn told(core: &Core, wish: &Wish, url: &str, body: &str) -> Vec<(String, String)> {
    let Ok(parsed) = serde_json::from_str::<Value>(body) else { return Vec::new() };
    let (device, jid) = (word(&parsed["device_id"]), &parsed["device_jid"]);
    let (base, metadata) = kept(core, device);
    let me = jid.as_str().map(|jid| json!({ "id": theirs(jid), "jid": jid, "pushName": core.name_of(device, jid) }));
    let wanted = |event: &str| event == "test" || wish.events.is_empty() || wish.events.iter().any(|w| w == event);
    let one = |(at_row, (event, payload)): (usize, (&str, Value))| {
        // The same event keeps its id when it is sent again.
        let id = hex::encode(Sha256::digest(format!("{at_row}{event}{body}")));
        let whole = json!({
            "id": format!("evt_{}", &id[..26]), "timestamp": at(&parsed) * 1000, "event": event, "session": device,
            "metadata": metadata, "me": me, "payload": payload, "engine": "NOWEB", "environment": environment(),
        });
        (url.to_owned(), whole.to_string())
    };
    let news = all(core, device, &base.unwrap_or_default(), jid, word(&parsed["event"]), &parsed["payload"]);
    news.into_iter().filter(|(event, _)| wanted(event)).enumerate().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_names_reach_our_events() {
        let one = |name: &str| vec![name.to_owned()];
        assert!(wants(&one("message.any"), "message.sent") && !wants(&one("message"), "message.sent"));
        assert!(wants(&[], "device.qr") && !wants(&[], "bot.started") && !is_event("engine.event"));
        // Each of ours is one that we send.
        let ours: Vec<&str> = crate::events::names().collect();
        let gone: Vec<_> = EVENTS.iter().flat_map(|e| e.1).filter(|e| !ours.contains(e)).collect();
        assert!(gone.is_empty(), "{gone:?}");
    }

    #[test]
    fn a_message_in_a_group_names_both() {
        let told = target("120363041234567890@g.us", false, "A", "447700900123@s.whatsapp.net");
        assert_eq!((&told["from"], &told["to"]), (&json!("447700900123@c.us"), &json!("120363041234567890@g.us")));
        assert_eq!(target("447700900123@s.whatsapp.net", true, "A", "")["from"], "me");
    }
}
