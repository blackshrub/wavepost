//! Our events in the form of Evolution API's webhooks, for a receiver that was written for them. Names and fields are those
//! of version 2.3.8.

use serde_json::{Value, json};

use super::message::{About, key, source, status, written};
use super::word;
use crate::core::Core;
use crate::gowa::{known, rows};
use crate::webhook::Wish;

/// Its names, and the events of ours that carry the same news.
pub const EVENTS: [(&str, &[&str]); 19] = [
    ("MESSAGES_UPSERT", &["message", "message.reaction", "message.poll_vote"]),
    ("MESSAGES_EDITED", &["message.edited"]),
    ("MESSAGES_UPDATE", &["message.ack"]),
    ("MESSAGES_DELETE", &["message.revoked"]),
    ("SEND_MESSAGE", &["message.sent"]),
    ("CONTACTS_UPSERT", &["message"]),
    ("CONTACTS_UPDATE", &["contact.picture"]),
    ("PRESENCE_UPDATE", &["presence", "chat_presence"]),
    ("CHATS_UPSERT", &["message"]),
    ("CHATS_UPDATE", &["chat.changed"]),
    ("CHATS_DELETE", &["chat.changed"]),
    ("GROUPS_UPSERT", &["group.joined"]),
    ("GROUP_UPDATE", &["group.info"]),
    ("GROUP_PARTICIPANTS_UPDATE", &["group.participants"]),
    ("CONNECTION_UPDATE", &["device.connected", "device.disconnected", "device.logged_out"]),
    ("QRCODE_UPDATED", &["device.qr"]),
    ("CALL", &["call.offer", "call.accept", "call.reject", "call.terminate"]),
    ("LABELS_EDIT", &["label.edit"]),
    ("LABELS_ASSOCIATION", &["label.association"]),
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

fn at(payload: &Value) -> i64 {
    let read = |v: &Value| crate::schedule::moment(v.as_str()?, None).ok();
    read(&payload["timestamp"]).unwrap_or_else(crate::core::now)
}

pub(crate) fn about(p: &Value, status: &'static str) -> About {
    let text = |name: &str| p[name].as_str().map(str::to_owned);
    let id = word(&p["id"]);
    About {
        id: id.into(),
        chat: word(&p["chat_id"]).into(),
        from_me: p["is_from_me"] == true,
        sender: word(&p["from"]).into(),
        name: text("from_name"),
        at: at(p),
        status,
        source: source(crate::outbox::written_on(id)),
        reply_to: text("replied_to_id"),
        quoted_sender: text("replied_to_sender"),
        quoted_body: text("quoted_body"),
        mentions: rows(p["mentions"].clone()),
    }
}

fn message(device: &str, p: &Value, status: &'static str) -> Value {
    let mut told = about(p, status).told(device, &p["content"], p.get("raw").cloned());
    if p["file"]["base64"].is_string() {
        told["message"]["base64"] = p["file"]["base64"].clone();
    }
    told
}

/// Something about a message that WhatsApp also sends as a message.
fn aside(device: &str, p: &Value, kind: &str, inner: Value) -> Value {
    let mut told = about(p, "DELIVERY_ACK").told(device, &Value::Null, None);
    told["messageType"] = kind.into();
    told["message"] = json!({ kind: inner });
    told
}

fn presence(p: &Value) -> Value {
    let recording = p["media"] == "audio" && p["state"] == "composing";
    let state = if recording { "recording".into() } else { p["state"].clone() };
    let from = word(&p["from"]);
    let seen = p["last_seen"].as_str().and_then(|t| crate::schedule::moment(t, None).ok());
    let chat = p["chat_id"].as_str().unwrap_or(from);
    json!({ "id": chat, "presences": { from: known(json!({ "lastKnownPresence": state, "lastSeen": seen })) } })
}

/// What this event is for Evolution API. One of ours can be several of its.
fn all(core: &Core, device: &str, jid: &Value, event: &str, p: &Value) -> Vec<(&'static str, Value)> {
    let chat = &p["chat_id"];
    let name = |id: &Value| core.name_of(device, word(id)).unwrap_or_default();
    match event {
        "message" => {
            // Several of one chat that were collected come one by one, as its receivers know it.
            let each = p["messages"].as_array().map_or(std::slice::from_ref(p), Vec::as_slice);
            let mut out = Vec::new();
            if p["new_chat"] == true {
                let (name, person) = (word(&p["sender_display_name"]), word(&p["from"]));
                out.push((
                    "chats.upsert",
                    json!([{ "remoteJid": chat, "instanceId": device, "name": name, "unreadMessages": 0 }]),
                ));
                if !person.is_empty() {
                    let person = json!({ "remoteJid": person, "pushName": p["from_name"], "profilePicUrl": null, "instanceId": device });
                    out.push(("contacts.upsert", person));
                }
            }
            out.extend(each.iter().map(|one| ("messages.upsert", message(device, one, "DELIVERY_ACK"))));
            out
        }
        "message.sent" => vec![("send.message", message(device, p, "PENDING"))],
        "message.reaction" => {
            let target = key(word(chat), false, word(&p["reacted_message_id"]), "");
            let inner = json!({ "key": target, "text": p["reaction"], "senderTimestampMs": at(p) * 1000 });
            vec![("messages.upsert", aside(device, p, "reactionMessage", inner))]
        }
        "message.poll_vote" => {
            let target = key(word(chat), false, word(&p["poll_message_id"]), "");
            let inner = json!({
                "pollCreationMessageKey": target, "vote": { "selectedOptions": p["options"] },
                "senderTimestampMs": at(p) * 1000,
            });
            vec![("messages.upsert", aside(device, p, "pollUpdateMessage", inner))]
        }
        "message.edited" => {
            let target = key(word(chat), p["is_from_me"] == true, word(&p["original_message_id"]), word(&p["from"]));
            let data = json!({
                "key": target, "type": "MESSAGE_EDIT", "editedMessage": written(&p["content"]).1,
                "timestampMs": (at(p) * 1000).to_string(),
            });
            vec![("messages.edited", data)]
        }
        "message.ack" => {
            let shared = word(chat).ends_with("@g.us").then(|| p["from"].clone());
            let one = |id: &Value| {
                let data = json!({
                    "keyId": id, "remoteJid": chat, "fromMe": true, "participant": shared, "messageId": id,
                    "status": status(word(&p["receipt_type"])), "instanceId": device,
                });
                ("messages.update", known(data))
            };
            p["ids"].as_array().into_iter().flatten().map(one).collect()
        }
        "message.revoked" => {
            let (id, mine) = (word(&p["revoked_message_id"]), p["revoked_from_me"] == true);
            let mut data = key(word(&p["revoked_chat"]), mine, id, word(&p["from"]));
            data["status"] = "DELETED".into();
            vec![("messages.delete", data)]
        }
        "contact.picture" => vec![(
            "contacts.update",
            json!([{ "remoteJid": p["id"], "pushName": name(&p["id"]), "profilePicUrl": null, "instanceId": device }]),
        )],
        "presence" | "chat_presence" => vec![("presence.update", presence(p))],
        "chat.changed" if p["deleted"] == true => vec![("chats.delete", json!([chat]))],
        "chat.changed" => vec![("chats.update", json!([{ "remoteJid": chat, "instanceId": device }]))],
        "group.joined" => vec![("groups.upsert", json!([{ "id": chat, "subject": name(chat), "author": p["by"] }]))],
        "group.info" => {
            let group = json!({
                "id": chat, "subject": p["name"], "desc": p["description"], "restrict": p["locked"],
                "announce": p["announce"], "joinApprovalMode": p["join_approval"], "author": p["changed_by"],
            });
            vec![("groups.update", json!([known(group)]))]
        }
        "group.participants" => {
            let action = match word(&p["type"]) {
                "join" => "add",
                "leave" => "remove",
                "promote" => "promote",
                "demote" => "demote",
                _ => return Vec::new(),
            };
            let jids = rows(p["jids"].clone());
            let person = |jid: &Value| json!({ "jid": jid, "phoneNumber": jid, "name": name(jid) });
            let people: Vec<Value> = jids.iter().map(person).collect();
            let data = json!({
                "id": chat, "author": p["by"], "participants": jids, "action": action, "participantsData": people,
            });
            vec![("group-participants.update", known(data))]
        }
        "device.connected" => vec![(
            "connection.update",
            json!({ "instance": device, "state": "open", "statusReason": 200, "wuid": p["jid"], "profileName": p["name"] }),
        )],
        "device.disconnected" | "device.logged_out" => {
            let state = if p["auto_reconnect"] == true { "connecting" } else { "close" };
            let code = p["code"].as_i64().unwrap_or(if event == "device.logged_out" { 401 } else { 428 });
            vec![("connection.update", json!({ "instance": device, "state": state, "statusReason": code }))]
        }
        "device.qr" => {
            let code = json!({ "instance": device, "pairingCode": null, "code": p["code"], "base64": p["png"] });
            vec![("qrcode.updated", json!({ "qrcode": code }))]
        }
        "call.offer" | "call.accept" | "call.reject" | "call.terminate" => {
            let data = json!({
                "chatId": p.get("group_jid").unwrap_or(&p["from"]), "from": p["from"], "id": p["call_id"], "offline": false,
                "date": p["timestamp"], "isVideo": p["video"], "isGroup": p["group_jid"].is_string(), "groupJid": p["group_jid"],
                "status": event.trim_start_matches("call."),
            });
            vec![("call", known(data))]
        }
        "label.edit" => vec![(
            "labels.edit",
            known(json!({ "id": p["label_id"], "name": p["name"], "color": p["color"], "deleted": p["deleted"],
                          "predefinedId": p["predefined_id"], "instance": device })),
        )],
        "label.association" => vec![(
            "labels.association",
            json!({ "instance": device, "type": if p["labeled"] == true { "add" } else { "remove" }, "chatId": chat,
                    "labelId": p["label_id"] }),
        )],
        // The sample that shows whether the address works.
        _ => vec![("test", json!({ "wuid": jid, "message": p }))],
    }
}

/// The requests an event becomes: the address and the body of each.
pub fn told(core: &Core, wish: &Wish, url: &str, body: &str) -> Vec<(String, String)> {
    let Ok(body) = serde_json::from_str::<Value>(body) else { return Vec::new() };
    let (device, jid) = (word(&body["device_id"]), &body["device_jid"]);
    let (apikey, address) = super::known_as(core, device);
    let wanted = |event: &str| {
        let name = event.replace(['.', '-'], "_").to_uppercase();
        let name = if name == "GROUPS_UPDATE" { "GROUP_UPDATE" } else { &name };
        event == "test" || wish.events.is_empty() || wish.events.iter().any(|w| w == name)
    };
    let one = |(event, data): (&str, Value)| {
        let to = if wish.event_in_address {
            format!("{}/{}", url.trim_end_matches('/'), event.replace(['.', '_'], "-"))
        } else {
            url.to_owned()
        };
        let whole = json!({
            "event": event, "instance": device, "data": data, "destination": url, "date_time": body["timestamp"],
            "sender": jid, "server_url": address, "apikey": apikey,
        });
        (to, whole.to_string())
    };
    let news = all(core, device, jid, word(&body["event"]), &body["payload"]);
    news.into_iter().filter(|(event, _)| wanted(event)).map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_names_reach_our_events() {
        let one = |name: &str| vec![name.to_owned()];
        assert!(wants(&one("MESSAGES_UPSERT"), "message.reaction") && !wants(&one("MESSAGES_UPSERT"), "message.ack"));
        assert!(wants(&one("LABELS_EDIT"), "label.edit") && wants(&[], "device.qr") && !wants(&[], "bot.started"));
        assert!(is_event("CALL") && !is_event("MESSAGES_SET"));
        // Each of ours is one that we send.
        let ours: Vec<&str> = crate::events::names().collect();
        let gone: Vec<_> = EVENTS.iter().flat_map(|e| e.1).filter(|e| !ours.contains(e)).collect();
        assert!(gone.is_empty(), "{gone:?}");
    }
}
