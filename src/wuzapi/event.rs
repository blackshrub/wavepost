//! Our events in the form of WuzAPI's webhooks, for a receiver that was written for them: `type`, what it says next to
//! it, and in `event` what whatsmeow tells, with the names and capitals it has there.

use serde_json::{Map, Value, json};

use super::groups::NEVER;
use super::session::id_of;
use super::word;
use crate::core::Core;
use crate::gowa::rows;
use crate::waha::event::at;
use crate::webhook::{Form, Wish, rfc3339};

/// Its names, and the events of ours that carry the same news.
pub const EVENTS: [(&str, &[&str]); 34] = [
    ("Message", &["message", "message.edited", "message.revoked", "message.reaction", "message.poll_vote"]),
    ("SendMessage", &["message.sent"]),
    ("UndecryptableMessage", &["message.unreadable"]),
    ("ReadReceipt", &["message.ack"]),
    ("PollVote", &["message.poll_vote"]),
    ("Star", &["message.starred"]),
    ("DeleteForMe", &["message.deleted"]),
    ("GroupInfo", &["group.info", "group.participants"]),
    ("JoinedGroup", &["group.joined"]),
    ("Picture", &["contact.picture", "group.info"]),
    ("UserAbout", &["contact.about"]),
    ("Blocklist", &["contact.blocked", "contact.unblocked"]),
    ("Connected", &["device.connected"]),
    ("Disconnected", &["device.disconnected"]),
    ("LoggedOut", &["device.logged_out"]),
    ("QR", &["device.qr"]),
    ("QRTimeout", &["device.qr_expired"]),
    ("PairError", &["device.link_failed"]),
    ("TemporaryBan", &["device.temporary_ban"]),
    ("AccountReachoutTimelock", &["device.reachout_timelock"]),
    ("ClientOutdated", &["device.outdated"]),
    ("CallOffer", &["call.offer"]),
    ("CallAccept", &["call.accept"]),
    ("CallReject", &["call.reject"]),
    ("CallTerminate", &["call.terminate"]),
    ("Presence", &["presence"]),
    ("ChatPresence", &["chat_presence"]),
    ("Archive", &["chat.changed"]),
    ("Pin", &["chat.changed"]),
    ("Mute", &["chat.changed"]),
    ("MarkChatAsRead", &["chat.changed"]),
    ("ClearChat", &["chat.changed"]),
    ("DeleteChat", &["chat.changed"]),
    ("LabelAssociationChat", &["label.association"]),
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

/// What whatsmeow says about every message.
fn info(own: &str, p: &Value) -> Value {
    let (chat, mine) = (word(&p["chat_id"]), p["is_from_me"] == true);
    let (group, lid) = (chat.ends_with("@g.us"), word(&p["from_lid"]));
    let sender = if mine { own } else { word(&p["from"]) };
    let kind = match word(&p["type"]) {
        "" | "text" => "text",
        "poll" => "poll",
        "reaction" => "reaction",
        _ => "media",
    };
    let media = match word(&p["type"]) {
        kind @ ("image" | "video" | "audio" | "document" | "sticker" | "location" | "list" | "order" | "product") => {
            kind
        }
        "voice" => "ptt",
        "contacts" => "vcard",
        _ => "",
    };
    json!({
        "Chat": chat, "Sender": sender, "IsFromMe": mine, "IsGroup": group, "AddressingMode": "pn", "SenderAlt": lid,
        "RecipientAlt": "", "BroadcastListOwner": "", "BroadcastRecipients": null, "ID": p["id"],
        "ServerID": p["server_id"].as_u64().unwrap_or(0), "Type": kind, "PushName": word(&p["from_name"]),
        "Timestamp": rfc3339(at(p)), "Category": "", "Multicast": false, "MediaType": media, "Edit": "",
        "MsgBotInfo": { "EditType": "", "EditTargetID": "", "EditSenderTimestampMS": NEVER },
        "MsgMetaInfo": { "TargetID": "", "TargetSender": "", "TargetChat": "", "DeprecatedLIDSession": null,
                         "ThreadMessageID": "", "ThreadMessageSenderJID": "" },
        "VerifiedName": null, "DeviceSentMeta": null,
    })
}

fn about_message(info: Value, message: &Value, p: &Value) -> Value {
    json!({
        "Info": info, "Message": message, "IsEphemeral": p["expiration"].as_u64().is_some_and(|s| s > 0),
        "IsViewOnce": p["view_once"] == true, "IsViewOnceV2": false, "IsViewOnceV2Extension": false,
        "IsDocumentWithCaption": false, "IsLottieSticker": false, "IsBotInvoke": false, "IsEdit": false,
        "SourceWebMsg": null, "UnavailableRequestID": "", "RetryCount": 0, "NewsletterMeta": null, "RawMessage": message,
    })
}

/// A message with its file next to it.
fn written(own: &str, p: &Value) -> Value {
    let message = match &p["raw"] {
        // One that WhatsApp's own form of is not kept, such as one of the official API.
        Value::Null => crate::form::go(&crate::evolution_api::message::written(&p["content"]).1),
        raw => crate::form::go(raw),
    };
    let mut told = json!({ "event": about_message(info(own, p), &message, p) });
    let file = &p["file"];
    if let Some(bytes) = file["base64"].as_str() {
        told["base64"] = bytes.into();
        told["mimeType"] = file["mime"].clone();
        let end = file["mime"].as_str().and_then(|m| m.split([';', '/']).nth(1)).unwrap_or("bin");
        told["fileName"] =
            file["name"].as_str().map_or_else(|| format!("{}.{end}", word(&p["id"])).into(), Value::from);
    }
    told
}

/// Something that happened to a message, which reaches whatsmeow as a message too.
fn happened(own: &str, p: &Value, message: &Value) -> Value {
    json!({ "event": about_message(info(own, p), message, p) })
}

/// The key of the message `id` in the chat of `p`.
fn key(p: &Value, id: &Value, mine: bool) -> Value {
    json!({ "remoteJID": p["chat_id"], "fromMe": mine, "ID": id })
}

fn call(p: &Value) -> Value {
    json!({
        "From": word(&p["from"]), "Timestamp": rfc3339(at(p)), "CallCreator": word(&p["from"]), "CallCreatorAlt": "",
        "CallID": p["call_id"], "GroupJID": word(&p["group_jid"]), "RemotePlatform": word(&p["remote_platform"]),
        "RemoteVersion": word(&p["remote_version"]), "Reason": word(&p["reason"]), "Data": null,
    })
}

/// A change of a group. What did not change is null there.
fn group(p: &Value, time: i64) -> Value {
    let by = p["by"].as_str().or(p["changed_by"].as_str());
    let mut told = json!({
        "JID": p["chat_id"], "Notify": "", "Sender": by, "SenderPN": by.filter(|by| !by.ends_with("@lid")),
        "Timestamp": rfc3339(time), "Name": null, "Topic": null, "Locked": null, "Announce": null, "Ephemeral": null,
        "MembershipApprovalMode": null, "Delete": null, "Link": null, "Unlink": null, "NewInviteLink": p["invite_link"],
        "PrevParticipantVersionID": "", "ParticipantVersionID": "", "JoinReason": "", "Join": null, "Leave": null,
        "Promote": null, "Demote": null, "Suspended": p["suspended"] == true, "Unsuspended": p["suspended"] == false,
        "UnknownChanges": null,
    });
    let who = word(&p["changed_by"]);
    if let Some(name) = p["name"].as_str() {
        told["Name"] = json!({ "Name": name, "NameSetAt": rfc3339(time), "NameSetBy": who, "NameSetByPN": "" });
    }
    if !p["description"].is_null() || rows(p["changes"].clone()).iter().any(|c| c == "description") {
        let text = word(&p["description"]);
        told["Topic"] = json!({ "Topic": text, "TopicID": "", "TopicSetAt": rfc3339(time), "TopicSetBy": who,
                                "TopicSetByPN": "", "TopicDeleted": text.is_empty() });
    }
    if let Some(locked) = p["locked"].as_bool() {
        told["Locked"] = json!({ "IsLocked": locked });
    }
    if let Some(announce) = p["announce"].as_bool() {
        told["Announce"] = json!({ "IsAnnounce": announce, "AnnounceVersionID": "" });
    }
    if let Some(asked) = p["join_approval"].as_bool() {
        told["MembershipApprovalMode"] = json!({ "IsJoinApprovalRequired": asked });
    }
    if let Some(timer) = p["disappearing_timer"].as_u64() {
        told["Ephemeral"] = json!({ "IsEphemeral": timer > 0, "DisappearingTimer": timer });
    }
    if rows(p["changes"].clone()).iter().any(|c| c == "deleted") {
        told["Delete"] = json!({ "Deleted": true, "DeleteReason": word(&p["reason"]) });
    }
    told
}

/// What this event is for WuzAPI: its type, and everything that stands next to it. One of ours can be several of its.
fn all(own: &str, event: &str, p: &Value) -> Vec<(&'static str, Value)> {
    let (chat, now) = (&p["chat_id"], at(p));
    let action = |name: &'static str, action: Value| {
        (name, json!({ "event": { "JID": chat, "Timestamp": rfc3339(now), "Action": action, "FromFullSync": false } }))
    };
    let own_id = own.split(['@', ':']).next().unwrap_or_default();
    match event {
        "message" => {
            let each = p["messages"].as_array().map_or(std::slice::from_ref(p), Vec::as_slice);
            each.iter().map(|m| ("Message", written(own, m))).collect()
        }
        "message.sent" => {
            let mut told = written(own, p);
            told["source"] = "api".into();
            told["event"]["Info"]["DeviceSentMeta"] = json!({ "DestinationJID": chat, "Phash": "" });
            let inner = told["event"]["Message"].clone();
            told["event"]["RawMessage"] = json!({ "deviceSentMessage": { "destinationJID": chat, "message": inner } });
            vec![("SendMessage", told)]
        }
        "message.edited" => {
            // Only who wrote a message can change it.
            let of = key(p, &p["original_message_id"], p["is_from_me"] == true);
            let words = p["body"].as_str().unwrap_or_default();
            let change =
                json!({ "key": of, "type": 14, "editedMessage": { "conversation": words }, "timestampMS": now * 1000 });
            let mut told = happened(own, p, &json!({ "protocolMessage": change }));
            (told["event"]["IsEdit"], told["event"]["Info"]["Edit"]) = (true.into(), "1".into());
            vec![("Message", told)]
        }
        "message.revoked" => {
            let of = key(p, &p["revoked_message_id"], p["revoked_from_me"] == true);
            let mut told = happened(own, p, &json!({ "protocolMessage": { "key": of, "type": 0 } }));
            told["event"]["Info"]["Edit"] = if p["is_from_me"] == p["revoked_from_me"] { "7" } else { "8" }.into();
            vec![("Message", told)]
        }
        "message.reaction" => {
            let of = json!({ "remoteJID": chat, "ID": p["reacted_message_id"] });
            let reaction = json!({ "key": of, "text": word(&p["reaction"]), "senderTimestampMS": now * 1000 });
            let mut told = happened(own, p, &json!({ "reactionMessage": reaction }));
            told["event"]["Info"]["Type"] = "reaction".into();
            vec![("Message", told)]
        }
        "message.poll_vote" => {
            let options = rows(p["options"].clone());
            let hash = |o: &Value| {
                use base64::Engine as _;
                use sha2::Digest as _;
                base64::prelude::BASE64_STANDARD.encode(sha2::Sha256::digest(word(o)))
            };
            let vote = json!({ "pollCreationMsgID": p["poll_message_id"], "selectedOptions": options,
                               "selectedHashesB64": options.iter().map(hash).collect::<Vec<_>>() });
            let of = json!({ "remoteJID": chat, "ID": p["poll_message_id"] });
            let update = json!({ "pollCreationMessageKey": of, "senderTimestampMS": now * 1000 });
            let mut told = happened(own, p, &json!({ "pollUpdateMessage": update }));
            told["event"]["Info"]["Type"] = "poll".into();
            told["pollVote"] = vote.clone();
            let sender = told["event"]["Info"]["Sender"].clone();
            let mut alone = json!({ "chat": chat, "sender": sender, "isFromMe": p["is_from_me"] == true, "timestamp": now,
                                    "event": null });
            if let (Value::Object(alone), Value::Object(vote)) = (&mut alone, vote) {
                alone.extend(vote);
            }
            vec![("Message", told), ("PollVote", alone)]
        }
        "message.unreadable" => {
            let told =
                json!({ "Info": info(own, p), "IsUnavailable": false, "UnavailableType": "", "DecryptFailMode": "" });
            vec![("UndecryptableMessage", json!({ "event": told }))]
        }
        "message.ack" => {
            let (state, kind) = match word(&p["receipt_type"]) {
                "read" => ("Read", "read"),
                "delivered" => ("Delivered", ""),
                // WuzAPI says nothing about one that was played.
                _ => return Vec::new(),
            };
            let told = json!({
                "Chat": chat, "Sender": p["from"], "IsFromMe": false, "IsGroup": p["is_group"] == true, "AddressingMode": "pn",
                "SenderAlt": word(&p["from_lid"]), "RecipientAlt": "", "BroadcastListOwner": "", "BroadcastRecipients": null,
                "MessageIDs": p["ids"], "Timestamp": p["at"].as_str().map_or_else(|| rfc3339(now), str::to_owned), "Type": kind,
                "MessageSender": "",
            });
            vec![("ReadReceipt", json!({ "event": told, "state": state }))]
        }
        "message.starred" => {
            let told = json!({ "ChatJID": chat, "SenderJID": "", "IsFromMe": false, "MessageID": p["id"], "Timestamp": rfc3339(now),
                               "Action": { "starred": p["starred"] == true }, "FromFullSync": false });
            vec![("Star", json!({ "event": told }))]
        }
        "message.deleted" => {
            let told = json!({ "ChatJID": chat, "SenderJID": word(&p["original_sender"]), "IsFromMe": p["was_from_me"] == true,
                               "MessageID": p["deleted_message_id"], "Timestamp": rfc3339(now),
                               "Action": { "deleteMedia": false }, "FromFullSync": false });
            vec![("DeleteForMe", json!({ "event": told }))]
        }
        "group.participants" => {
            let (mut told, kind) = (group(p, now), word(&p["type"]));
            let name = match kind {
                "join" => "Join",
                "leave" => "Leave",
                "promote" => "Promote",
                "demote" => "Demote",
                // Who asks to come in is no change of the members there.
                _ => return Vec::new(),
            };
            told[name] = p["jids"].clone();
            let mut short = json!({ "group": chat, "action": kind, "participants": p["jids"] });
            if let Some(by) = p["by"].as_str() {
                short["author"] = by.into();
            }
            vec![("GroupInfo", json!({ "event": told, "groupParticipants": [short] }))]
        }
        "group.info" => {
            let changes = rows(p["changes"].clone());
            let picture = json!({ "JID": chat, "Author": word(&p["changed_by"]), "Timestamp": rfc3339(now),
                                  "Remove": p["removed"] == true, "PictureID": "" });
            let mut out = Vec::new();
            if changes.iter().any(|c| c != "picture") {
                out.push(("GroupInfo", json!({ "event": group(p, now) })));
            }
            if changes.iter().any(|c| c == "picture") {
                out.push(("Picture", json!({ "event": picture })));
            }
            out
        }
        "group.joined" => {
            let mut told = super::groups::told(&json!({ "id": chat }));
            (told["Reason"], told["Type"], told["CreateKey"]) = ("".into(), "".into(), "".into());
            (told["Sender"], told["SenderPN"], told["Notify"]) = (p["by"].clone(), Value::Null, "".into());
            vec![("JoinedGroup", json!({ "event": told }))]
        }
        "contact.picture" => {
            let told = json!({ "JID": p["id"], "Author": p["id"], "Timestamp": rfc3339(now), "Remove": p["removed"] == true,
                               "PictureID": "" });
            vec![("Picture", json!({ "event": told }))]
        }
        "contact.about" => {
            let told = json!({ "JID": p["id"], "Status": word(&p["about"]), "Timestamp": rfc3339(now) });
            vec![("UserAbout", json!({ "event": told }))]
        }
        "contact.blocked" | "contact.unblocked" => {
            let action = if event == "contact.blocked" { "block" } else { "unblock" };
            let told = json!({ "Action": "", "DHash": "", "PrevDHash": "", "Changes": [{ "JID": p["id"], "Action": action }] });
            vec![("Blocklist", json!({ "event": told }))]
        }
        "device.connected" => vec![("Connected", json!({ "event": {} }))],
        "device.disconnected" => vec![("Disconnected", json!({ "event": {} }))],
        "device.logged_out" => {
            let told = json!({ "OnConnect": p["on_connect"] == true, "Reason": p["code"].as_u64().unwrap_or(401) });
            vec![("LoggedOut", json!({ "event": told }))]
        }
        "device.qr" => match p["code"].as_str().map(crate::http::data_url) {
            Some(Ok(qr)) => vec![("QR", json!({ "event": "code", "qrCodeBase64": qr }))],
            _ => Vec::new(),
        },
        "device.qr_expired" => vec![("QRTimeout", json!({ "event": "timeout" }))],
        "device.link_failed" => vec![("PairError", json!({ "event": "error", "error": p["message"] }))],
        "device.temporary_ban" => {
            // Go counts the time in billionths of a second.
            let long = p["expires_in_seconds"].as_i64().unwrap_or(0).saturating_mul(1_000_000_000);
            vec![("TemporaryBan", json!({ "event": { "Code": p["code"], "Expire": long } }))]
        }
        "device.reachout_timelock" => {
            let told = json!({ "IsActive": p["is_active"] == true, "TimeEnforcementEnds": p["ends_at"],
                               "EnforcementType": word(&p["reason"]) });
            vec![("AccountReachoutTimelock", json!({ "event": told }))]
        }
        "device.outdated" => vec![("ClientOutdated", json!({ "event": {} }))],
        "call.offer" => vec![("CallOffer", json!({ "event": call(p) }))],
        "call.accept" => vec![("CallAccept", json!({ "event": call(p) }))],
        "call.reject" => vec![("CallReject", json!({ "event": call(p) }))],
        "call.terminate" => vec![("CallTerminate", json!({ "event": call(p) }))],
        "presence" => {
            let (away, seen) = (p["state"] != "available", p["last_seen"].as_str());
            let told = json!({ "From": p["from"], "Unavailable": away, "LastSeen": seen.unwrap_or(NEVER) });
            let mut told =
                json!({ "event": told, "from": p["from"], "state": if away { "offline" } else { "online" } });
            if let Some(seen) = seen.filter(|_| away).and_then(|t| crate::schedule::moment(t, None).ok()) {
                told["last_seen"] = seen.into();
            }
            vec![("Presence", told)]
        }
        "chat_presence" => {
            let told = json!({
                "Chat": chat, "Sender": p["from"], "IsFromMe": word(&p["from"]).split('@').next() == Some(own_id),
                "IsGroup": p["is_group"] == true, "AddressingMode": "pn", "SenderAlt": word(&p["from_lid"]), "RecipientAlt": "",
                "BroadcastListOwner": "", "BroadcastRecipients": null, "State": p["state"], "Media": word(&p["media"]),
            });
            vec![("ChatPresence", json!({ "event": told }))]
        }
        "chat.changed" => {
            let mut out = Vec::new();
            if let Some(on) = p["archived"].as_bool() {
                out.push(action("Archive", json!({ "archived": on })));
            }
            if let Some(on) = p["pinned"].as_bool() {
                out.push(action("Pin", json!({ "pinned": on })));
            }
            if rows(p["changes"].clone()).iter().any(|c| c == "muted_until") {
                let until = p["muted_until"].as_i64();
                let end = until.map_or(0, |until| until.saturating_mul(1000));
                out.push(action(
                    "Mute",
                    json!({ "muted": until.is_some_and(|until| until > now), "muteEndTimestamp": end }),
                ));
            }
            if let Some(read) = p["read"].as_bool() {
                out.push(action("MarkChatAsRead", json!({ "read": read })));
            }
            if p["cleared"] == true {
                out.push(action("ClearChat", json!({})));
            }
            if p["deleted"] == true {
                out.push(action("DeleteChat", json!({})));
            }
            out
        }
        "label.association" => {
            let told = json!({ "JID": chat, "Timestamp": rfc3339(now), "LabelID": p["label_id"],
                               "Action": { "labeled": p["labeled"] == true }, "FromFullSync": false });
            vec![("LabelAssociationChat", json!({ "event": told }))]
        }
        // The sample that shows whether the address works.
        _ => vec![("Test", json!({ "event": p }))],
    }
}

/// The requests an event becomes, all to the same address. A form unless the webhook wants JSON.
pub fn told(core: &Core, wish: &Wish, url: &str, body: &str) -> Vec<(String, String)> {
    let Ok(parsed) = serde_json::from_str::<Value>(body) else { return Vec::new() };
    let device = word(&parsed["device_id"]);
    let user = id_of(core, device);
    let wanted = |kind: &str| kind == "Test" || wish.events.is_empty() || wish.events.iter().any(|w| w == kind);
    let news = all(word(&parsed["device_jid"]), word(&parsed["event"]), &parsed["payload"]);
    let one = |(kind, more): (&str, Value)| {
        let mut whole = Map::from_iter([("type".to_owned(), Value::from(kind))]);
        if let Value::Object(more) = more {
            whole.extend(more);
        }
        let body = if wish.form == Form::WuzapiJson {
            whole.insert("userID".into(), user.clone().into());
            whole.insert("instanceName".into(), device.into());
            Value::Object(whole).to_string()
        } else {
            let data = Value::Object(whole).to_string();
            // In the order of their names, as WuzAPI writes and signs it.
            let fields = [("instanceName", device), ("jsonData", &data), ("userID", &user)];
            serde_urlencoded::to_string(fields).unwrap_or_default()
        };
        (url.to_owned(), body)
    };
    news.into_iter().filter(|(kind, _)| wanted(kind)).map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: &str = "447700900100@s.whatsapp.net";

    #[test]
    fn its_names_reach_our_events() {
        let ours: Vec<&str> = crate::events::names().collect();
        let gone: Vec<_> = EVENTS.iter().flat_map(|e| e.1).filter(|e| !ours.contains(e)).collect();
        assert!(gone.is_empty(), "{gone:?}");
        assert!(wants(&["ReadReceipt".into()], "message.ack") && !wants(&["Message".into()], "message.sent"));
    }

    #[test]
    fn a_message_has_the_names_of_whatsmeow() {
        let p = json!({ "id": "3EB0", "chat_id": "447700900123@s.whatsapp.net", "from": "447700900123@s.whatsapp.net",
                        "from_name": "Ann", "is_from_me": false, "timestamp": "2026-12-28T08:00:00Z", "type": "image",
                        "raw": { "imageMessage": { "fileSha256": "AA==" } },
                        "file": { "base64": "AAAA", "mime": "image/jpeg", "name": null } });
        let told = &all(OWN, "message", &p)[0].1;
        assert_eq!(told["event"]["Info"]["Sender"], "447700900123@s.whatsapp.net");
        assert_eq!(told["event"]["Message"]["imageMessage"]["fileSHA256"], "AA==");
        assert_eq!((&told["fileName"], &told["mimeType"]), (&json!("3EB0.jpeg"), &json!("image/jpeg")));
    }

    #[test]
    fn a_changed_and_a_deleted_message_are_messages_there() {
        let mut p = json!({ "id": "N", "chat_id": "447700900123@s.whatsapp.net", "from": "447700900123@s.whatsapp.net",
                            "is_from_me": false, "original_message_id": "3EB0", "body": "Tea", "revoked_message_id": "3EB0" });
        let told = &all(OWN, "message.edited", &p)[0].1["event"]["Message"]["protocolMessage"];
        assert_eq!((&told["type"], &told["key"]["ID"]), (&json!(14), &json!("3EB0")));
        p["revoked_from_me"] = false.into();
        let told = &all(OWN, "message.revoked", &p)[0].1["event"];
        assert_eq!((&told["Message"]["protocolMessage"]["type"], &told["Info"]["Edit"]), (&json!(0), &json!("7")));
    }
}
