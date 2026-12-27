//! What happens around messages, in Wigwag's words: presence, typing, groups, calls, names, chat settings and history.

use serde_json::{Map, Value, json};
use whatsapp_rust::Jid;
use whatsapp_rust::types::call::{CallAction, IncomingCall};
use whatsapp_rust::types::events::{Event, GroupUpdate, LazyHistorySync, NewsletterLiveUpdateMessage};
use whatsapp_rust::types::presence::{ChatActivity, PresenceStatus};
use whatsapp_rust::wacore::stanza::groups::{GroupNotificationAction as G, GroupParticipantInfo};
use whatsapp_rust::wacore_binary::Node;
use whatsapp_rust::waproto::whatsapp as wa;

use super::linked::person;
use super::{CallNews, Change, ChatChange, Inbound, Known, LinkEvent, Passkey, Past, PastCall, PastChat};
use crate::content::Content;

fn plain(jid: &Jid) -> String {
    person(jid, None)
}

fn chat(jid: &Jid, change: ChatChange, old: bool) -> LinkEvent {
    LinkEvent::Chat { chat: plain(jid), change, old }
}

pub(super) fn translate(event: &Event) -> Option<LinkEvent> {
    Some(match event {
        Event::Presence(p) => LinkEvent::Presence {
            who: plain(&p.from),
            online: matches!(p.status, PresenceStatus::Available),
            last_seen: p.last_seen.as_ref().map(|t| t.as_secs()),
        },
        Event::ChatPresence(p) => LinkEvent::Typing {
            chat: person(&p.source.chat, p.source.sender_alt.as_ref().filter(|_| !p.source.is_group)),
            who: person(&p.source.sender, p.source.sender_alt.as_ref()),
            lid: super::linked::hidden(&p.source),
            state: match p.state {
                ChatActivity::Typing => "composing",
                ChatActivity::RecordingAudio => "recording",
                _ => "paused",
            },
        },
        Event::PairPasskeyRequest(p) => LinkEvent::Passkey(Passkey::Asked(p.request_options_json.clone())),
        Event::PairPasskeyConfirmation(p) => {
            LinkEvent::Passkey(Passkey::Compare { code: p.code.clone(), known: p.skip_handoff_ux })
        }
        Event::PairPasskeyError(p) => LinkEvent::Passkey(Passkey::Failed(p.error.clone())),
        Event::NewsletterLiveUpdate(u) => {
            let one = |m: &NewsletterLiveUpdateMessage| {
                let counts: Map<_, _> = m.reactions.iter().map(|r| (r.code.clone(), r.count.into())).collect();
                let votes: Vec<_> =
                    m.votes.iter().map(|v| json!({ "option": hex::encode(v.option_hash), "count": v.count })).collect();
                json!({
                    "server_id": m.server_id, "forwards_count": m.forwards_count, "reaction_counts": counts, "votes": votes,
                })
            };
            let messages: Vec<Value> = u.messages.iter().map(one).collect();
            let data = json!({ "newsletter_id": u.newsletter_jid.to_string(), "messages": messages });
            LinkEvent::Channel { event: "newsletter.message", data }
        }
        // A full sync repeats every label there is. Those did not change now.
        Event::LabelEditUpdate(l) if !l.from_full_sync => {
            let a = &l.action;
            let data = json!({
                "label_id": l.label_id, "name": a.name, "color": a.color, "deleted": a.deleted.unwrap_or(false),
                "order_index": a.order_index, "is_active": a.is_active, "predefined_id": a.predefined_id.map(|n| n.to_string()),
                "type": a.r#type.map(|t| format!("{t:?}")), "is_immutable": a.is_immutable,
                "mute_end_time_ms": a.mute_end_time_ms,
            });
            LinkEvent::Label { event: "label.edit", data }
        }
        Event::UnarchiveChatsSettingUpdate(u) => LinkEvent::Unarchives(u.unarchive_chats),
        Event::LabelEditUpdate(_) => LinkEvent::LabelsRead,
        Event::LabelAssociationUpdate(l) if l.from_full_sync => LinkEvent::LabelsRead,
        Event::LabelAssociationUpdate(l) => {
            let labeled = l.action.labeled.unwrap_or(false);
            let data = json!({ "label_id": l.label_id, "labeled": labeled, "chat_id": plain(&l.chat_jid) });
            LinkEvent::Label { event: "label.association", data }
        }
        Event::GroupUpdate(g) => return group(g),
        Event::IncomingCall(c) => return call(c),
        Event::MissedCall(m) => LinkEvent::Call(CallNews {
            id: m.call_id.clone(),
            from: plain(&m.from),
            creator: m.from.to_string(),
            by: plain(&m.from),
            group: None,
            step: "terminate",
            video: false,
            reason: Some(format!("missed_{:?}", m.reason).to_lowercase()),
            platform: None,
            version: None,
            at: m.timestamp.as_secs(),
            missed: true,
        }),
        Event::CallEndedElsewhere(c) => LinkEvent::Call(CallNews {
            id: c.call_id.clone(),
            from: plain(&c.from),
            creator: c.from.to_string(),
            by: plain(&c.from),
            group: None,
            step: "terminate",
            video: false,
            reason: Some(format!("{:?}_elsewhere", c.outcome).to_lowercase()),
            platform: None,
            version: None,
            at: c.timestamp.as_secs(),
            missed: false,
        }),
        Event::CallLogSync(c) => {
            return past_call(&c.record, Some(&c.call_id), Some(&c.call_creator_jid), c.from_me, !c.from_full_sync);
        }
        // Without its creator nobody can say who called whom.
        Event::CallLogHistory(c) => {
            return past_call(&c.record, None, c.call_creator_jid.as_ref(), c.from_me?, false);
        }
        Event::ContactUpdate(c) => {
            let phone = c.action.pn_jid.as_deref().and_then(|j| j.parse::<Jid>().ok());
            LinkEvent::People(vec![Known {
                id: person(&c.jid, phone.as_ref()),
                lid: c.action.lid_jid.clone().filter(|l| !l.is_empty()),
                saved_name: c.action.full_name.clone().or_else(|| c.action.first_name.clone()),
                username: c.action.username.clone(),
                ..Known::default()
            }])
        }
        Event::NoteEditUpdate(n) => {
            let chat = n.action.chat_jid.as_deref()?.parse::<Jid>().ok()?;
            let gone = n.action.deleted.unwrap_or(false);
            let note = n.action.unstructured_content.clone().filter(|_| !gone);
            LinkEvent::Person { event: "contact.phone_note", data: json!({ "id": plain(&chat), "note": note }) }
        }
        Event::FavoritesUpdate(f) => {
            let ids = f.action.favorites.iter().filter_map(|one| one.id.as_deref()?.parse::<Jid>().ok());
            let ids: Vec<String> = ids.map(|jid| plain(&jid)).collect();
            LinkEvent::Person { event: "contact.favorites", data: json!({ "ids": ids }) }
        }
        Event::ContactRemoved(c) => {
            LinkEvent::People(vec![Known { id: plain(&c.jid), removed: true, ..Known::default() }])
        }
        Event::ArchiveUpdate(u) => {
            chat(&u.jid, ChatChange::Archived(u.action.archived.unwrap_or(false)), u.from_full_sync)
        }
        Event::PinUpdate(u) => chat(&u.jid, ChatChange::Pinned(u.action.pinned.unwrap_or(false)), u.from_full_sync),
        Event::MuteUpdate(u) => {
            let until = match (u.action.muted, u.action.mute_end_timestamp) {
                (Some(true), Some(ms)) if ms > 0 => ms / 1000,
                (Some(true), _) => -1,
                _ => 0,
            };
            chat(&u.jid, ChatChange::Muted(until), u.from_full_sync)
        }
        Event::MarkChatAsReadUpdate(u) => {
            chat(&u.jid, ChatChange::Read(u.action.read.unwrap_or(true)), u.from_full_sync)
        }
        Event::ClearChatUpdate(u) => chat(&u.jid, ChatChange::Cleared, u.from_full_sync),
        Event::DeleteChatUpdate(u) => chat(&u.jid, ChatChange::Deleted, u.from_full_sync),
        Event::DeleteMessageForMeUpdate(d) if !d.from_full_sync => LinkEvent::Removed { id: d.message_id.clone() },
        Event::PictureUpdate(p) => {
            let id = plain(&p.jid);
            let by = p.author.as_ref().map(plain);
            if id.ends_with("@g.us") {
                let data = json!({ "chat_id": id, "changes": ["picture"], "changed_by": by, "removed": p.removed });
                LinkEvent::Group { event: "group.info", data }
            } else {
                LinkEvent::Person { event: "contact.picture", data: json!({ "id": id, "removed": p.removed }) }
            }
        }
        Event::UserAboutUpdate(a) => {
            LinkEvent::Person { event: "contact.about", data: json!({ "id": plain(&a.jid), "about": a.status }) }
        }
        Event::ContactNumberChanged(n) => {
            let data = json!({ "id": plain(&n.new_jid), "old_id": plain(&n.old_jid) });
            LinkEvent::Person { event: "contact.number_changed", data }
        }
        Event::StarUpdate(s) if !s.from_full_sync => {
            let starred = s.action.starred.unwrap_or(false);
            let data = json!({ "id": s.message_id, "chat_id": plain(&s.chat_jid), "starred": starred });
            LinkEvent::Person { event: "message.starred", data }
        }
        Event::HistorySync(h) => return Some(past(h).map_or(LinkEvent::PastLost, LinkEvent::Past)),
        _ => return None,
    })
}

fn past_call(
    record: &wa::CallLogRecord,
    id: Option<&String>,
    creator: Option<&Jid>,
    from_me: bool,
    news: bool,
) -> Option<LinkEvent> {
    use wa::call_log_record::CallResult as R;
    let state = match (record.call_result?, from_me) {
        // One that goes on, or was only planned, comes again when it is over.
        (R::ONGOING | R::UPCOMING, _) => return None,
        (R::CONNECTED | R::ACCEPTEDELSEWHERE, _) => "ended",
        (R::REJECTED, _) => "declined",
        (_, true) => "unanswered",
        (_, false) => "missed",
    };
    let address = |text: &String| text.parse::<Jid>().ok().map(|jid| plain(&jid));
    let others = record.participants.iter().filter_map(|p| p.user_jid.as_ref().and_then(address));
    Some(LinkEvent::PastCall(PastCall {
        id: id.or(record.call_id.as_ref()).filter(|id| !id.is_empty())?.clone(),
        creator: creator?.to_string(),
        others: creator.map(plain).into_iter().chain(others).collect(),
        from_me,
        group: record.group_jid.as_ref().filter(|g| !g.is_empty()).and_then(address),
        video: record.is_video.unwrap_or(false),
        state,
        // Some apps write milliseconds.
        at: record.start_time.filter(|t| *t > 0).map(|t| if t > 100_000_000_000 { t / 1000 } else { t })?,
        seconds: record.duration.unwrap_or_default().max(0),
        news,
    }))
}

fn call(c: &IncomingCall) -> Option<LinkEvent> {
    let (step, id, creator, video, group, reason, phone) = match &c.action {
        CallAction::Offer { call_id, call_creator, caller_pn, is_video, group_jid, .. } => {
            ("offer", call_id, call_creator, *is_video, group_jid.as_ref(), None, caller_pn.as_ref())
        }
        CallAction::OfferNotice { call_id, call_creator, is_video, .. } => {
            ("offer", call_id, call_creator, *is_video, None, None, None)
        }
        CallAction::Accept { call_id, call_creator, .. } => ("accept", call_id, call_creator, false, None, None, None),
        CallAction::Reject { call_id, call_creator, reason } => {
            ("reject", call_id, call_creator, false, None, reason.clone(), None)
        }
        CallAction::Terminate { call_id, call_creator, reason, .. } => {
            ("terminate", call_id, call_creator, false, None, reason.clone(), None)
        }
        _ => return None,
    };
    Some(LinkEvent::Call(CallNews {
        id: id.clone(),
        from: person(creator, phone),
        creator: creator.to_string(),
        by: plain(c.participant.as_ref().unwrap_or(&c.from)),
        group: group.map(plain),
        step,
        video,
        reason,
        platform: c.platform.clone(),
        version: c.version.clone(),
        at: c.timestamp.as_ref().map_or_else(crate::core::now, |t| t.as_secs()),
        missed: c.offline,
    }))
}

/// Groups that came into a community, or left it.
fn within(community: &str, node: &Node, linked: bool, reason: Option<&str>, by: Option<&str>) -> Option<LinkEvent> {
    let node = node.as_node_ref();
    let groups: Vec<String> = node
        .get_children_by_tag("group")
        .filter_map(|g| Some(g.get_attr("jid")?.as_str().into_owned()))
        .map(|id| if id.contains('@') { id } else { format!("{id}@g.us") })
        .collect();
    let data = json!({ "chat_id": community, "groups": groups, "linked": linked, "reason": reason, "by": by });
    (!groups.is_empty()).then_some(LinkEvent::Group { event: "community.groups", data })
}

fn group(g: &GroupUpdate) -> Option<LinkEvent> {
    let id = plain(&g.group_jid);
    let by = g.participant.as_ref().map(|p| person(p, g.participant_pn.as_ref()));
    let people = |list: &[GroupParticipantInfo]| -> Vec<String> {
        list.iter().map(|p| person(&p.jid, p.phone_number.as_ref())).collect()
    };
    let moved = |kind: &str, list: &[GroupParticipantInfo]| {
        let data = json!({ "chat_id": id, "type": kind, "jids": people(list), "by": by });
        Some(LinkEvent::Group { event: "group.participants", data })
    };
    let changed = |name: &str, field: &str, value: Value| {
        let mut data = json!({ "chat_id": id, "changes": [name], "changed_by": by });
        data[field] = value;
        if name == "name" {
            data["name_set_by"] = json!(by);
        }
        Some(LinkEvent::Group { event: "group.info", data })
    };
    match &*g.action {
        G::Add { participants, .. } => moved("join", participants),
        G::Remove { participants, .. } => moved("leave", participants),
        G::Promote { participants, .. } => moved("promote", participants),
        G::Demote { participants, .. } => moved("demote", participants),
        G::CreatedMembershipRequests { requests, .. } => moved("request", requests),
        G::RevokedMembershipRequests { participants, .. } => {
            let jids: Vec<String> = participants.iter().map(plain).collect();
            let data = json!({ "chat_id": id, "type": "request_withdrawn", "jids": jids, "by": by });
            Some(LinkEvent::Group { event: "group.participants", data })
        }
        G::Subject { subject, .. } => changed("name", "name", subject.clone().into()),
        G::Description { description, .. } => changed("description", "description", json!(description)),
        G::Locked { .. } => changed("locked", "locked", true.into()),
        G::Unlocked => changed("locked", "locked", false.into()),
        G::Announce => changed("announce", "announce", true.into()),
        G::NotAnnounce => changed("announce", "announce", false.into()),
        G::Ephemeral { expiration, .. } => changed("ephemeral", "disappearing_timer", (*expiration).into()),
        G::MembershipApprovalMode { enabled, .. } => changed("join_approval", "join_approval", (*enabled).into()),
        G::MemberAddMode { mode, .. } => changed("member_add_mode", "member_add_mode", mode.clone().into()),
        G::Invite { code, .. } => {
            changed("invite_link", "invite_link", format!("https://chat.whatsapp.com/{code}").into())
        }
        G::RevokeInvite => changed("invite_link", "invite_link", Value::Null),
        G::Suspended => changed("suspended", "suspended", true.into()),
        G::Unsuspended => changed("suspended", "suspended", false.into()),
        G::Delete { reason, .. } => changed("deleted", "reason", json!(reason)),
        // The community tells of it, and so does every group in it. One of them is enough.
        G::Link { link_type, raw, .. } if link_type == "sub_group" => within(&id, raw, true, None, by.as_deref()),
        G::Unlink { unlink_type, unlink_reason, raw, .. } if unlink_type == "sub_group" => {
            within(&id, raw, false, unlink_reason.as_deref(), by.as_deref())
        }
        G::Create { .. } => Some(LinkEvent::Group { event: "group.joined", data: json!({ "chat_id": id, "by": by }) }),
        _ => None,
    }
}

/// A message of the phone's copy. Service lines such as "Ana joined" are left out.
fn earlier(chat: &str, info: &wa::WebMessageInfo) -> Option<Inbound> {
    let key = info.key.as_option()?;
    let body = info.message.as_option()?;
    let from_me = key.from_me.unwrap_or(false);
    let sender = info.participant.as_ref().or(key.participant.as_ref()).filter(|p| !p.is_empty());
    let sender = sender.and_then(|p| p.parse::<Jid>().ok()).map_or_else(|| chat.to_owned(), |j| plain(&j));
    super::linked::read(super::linked::Raw {
        id: key.id.clone()?,
        chat: chat.to_owned(),
        sender: if from_me { String::new() } else { sender },
        from_me,
        name: info.push_name.clone().unwrap_or_default(),
        at: i64::try_from(info.message_timestamp?).ok()?,
        body,
    })
}

/// The phone keeps the reactions with their message.
fn reacted(chat: &str, to: &wa::WebMessageInfo, r: &wa::Reaction) -> Option<Inbound> {
    let (key, target) = (r.key.as_option()?, to.key.as_option()?.id.clone()?);
    let from_me = key.from_me.unwrap_or(false);
    let sender = key.participant.as_deref().filter(|p| !p.is_empty()).and_then(|p| p.parse::<Jid>().ok());
    let at = r.sender_timestamp_ms.and_then(|t| seconds(u64::try_from(t).ok()));
    Some(Inbound {
        id: key.id.clone().unwrap_or_else(|| target.clone()),
        chat: chat.to_owned(),
        sender: if from_me { String::new() } else { sender.map_or_else(|| chat.to_owned(), |j| plain(&j)) },
        from_me,
        name: String::new(),
        content: Content::Other { kind: "reaction".into(), text: None },
        change: Some(Change::Reaction { target, emoji: r.text.clone().filter(|t| !t.is_empty())? }),
        reply_to: None,
        mentions: Vec::new(),
        sender_lid: None,
        username: None,
        origin: None,
        raw: None,
        at: at.or_else(|| i64::try_from(to.message_timestamp?).ok())?,
    })
}

fn seconds(time: Option<u64>) -> Option<i64> {
    // Some fields come in milliseconds.
    let time = i64::try_from(time?).ok().filter(|t| *t > 0)?;
    Some(if time > 100_000_000_000 { time / 1000 } else { time })
}

fn past(h: &LazyHistorySync) -> Option<Past> {
    let Some(all) = h.get() else {
        tracing::error!("a part of the history from the phone could not be read");
        return None;
    };
    let mut out = Past { progress: all.progress, ..Past::default() };
    for c in &all.conversations {
        let (Ok(jid), phone) = (c.id.parse::<Jid>(), c.pn_jid.as_deref().and_then(|j| j.parse::<Jid>().ok())) else {
            continue;
        };
        let id = person(&jid, phone.as_ref());
        for m in c.messages.iter().filter_map(|m| m.message.as_option()) {
            out.messages.extend(earlier(&id, m));
            out.messages.extend(m.reactions.iter().filter_map(|r| reacted(&id, m, r)));
        }
        if let Some(lid) = c.lid_jid.clone().filter(|_| id.ends_with("@s.whatsapp.net")) {
            out.people.push(Known { id: id.clone(), lid: Some(lid), username: c.username.clone(), ..Known::default() });
        }
        out.chats.push(PastChat {
            name: c.name.clone().or_else(|| c.display_name.clone()).filter(|n| !n.is_empty()),
            last_at: seconds(c.last_msg_timestamp.or(c.conversation_timestamp)),
            unread: c.unread_count.unwrap_or(0),
            archived: c.archived.unwrap_or(false),
            pinned_at: seconds(c.pinned.map(u64::from)),
            muted_until: match c.mute_end_time {
                Some(u64::MAX) => Some(-1),
                time => seconds(time),
            },
            disappearing: c.ephemeral_expiration.unwrap_or(0),
            id,
        });
    }
    out.messages.extend(all.status_v3_messages.iter().filter_map(|m| earlier("status@broadcast", m)));
    for name in &all.pushnames {
        let (Some(id), Some(own)) = (&name.id, &name.pushname) else { continue };
        let Ok(jid) = id.parse::<Jid>() else { continue };
        // WhatsApp writes "-" for a person without a name.
        if own != "-" {
            out.people.push(Known { id: plain(&jid), own_name: Some(own.clone()), ..Known::default() });
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use whatsapp_rust::wacore::stanza::groups::GroupNotification;
    use whatsapp_rust::wacore_binary::builder::NodeBuilder;

    use super::*;

    /// What a change of a group becomes here, read from the lines WhatsApp sends.
    fn told(change: Node) -> Vec<(&'static str, Value)> {
        let node = NodeBuilder::new("notification")
            .attr("from", "120363000000000001@g.us")
            .attr("participant", "6281200000001@s.whatsapp.net")
            .attr("t", "1700000000")
            .children([change])
            .build();
        let news = GroupNotification::try_from_node_ref(&node.as_node_ref()).unwrap();
        let one = |action: &G| {
            let update = GroupUpdate::builder()
                .group_jid(news.group_jid.clone())
                .maybe_participant(news.participant.clone())
                .timestamp(whatsapp_rust::Timestamp::from_secs(1_700_000_000).unwrap())
                .is_lid_addressing_mode(false)
                .action(Box::new(action.clone()))
                .build();
            match group(&update)? {
                LinkEvent::Group { event, data } => Some((event, data)),
                _ => None,
            }
        };
        news.actions.iter().filter_map(one).collect()
    }

    #[test]
    fn the_history_brings_reactions_edits_and_deletions() {
        use whatsapp_rust::waproto::protobuf::{Message as _, MessageField};
        use whatsapp_rust::waproto::whatsapp::message::{ProtocolMessage, protocol_message::Type};

        macro_rules! made {
            ($kind:ty { $($field:ident: $value:expr),* }) => {{
                let mut made = <$kind>::default();
                $(made.$field = $value;)*
                made
            }};
        }
        let key = |id: &str, from_me: bool, who: Option<&str>| {
            made!(wa::MessageKey { id: Some(id.into()), from_me: Some(from_me), participant: who.map(str::to_owned) })
        };
        let text = |t: &str| made!(wa::Message { conversation: Some(t.into()) });
        let info = |id: &str, message: wa::Message, reactions: Vec<wa::Reaction>| {
            let whole = made!(wa::WebMessageInfo {
                key: MessageField::some(key(id, false, Some("6281200000001@s.whatsapp.net"))),
                message: MessageField::some(message),
                message_timestamp: Some(1_700_000_000),
                reactions: reactions
            });
            made!(wa::HistorySyncMsg { message: MessageField::some(whole) })
        };
        let reaction = |key: wa::MessageKey, emoji: &str, at: Option<i64>| {
            made!(wa::Reaction { key: MessageField::some(key), text: Some(emoji.into()), sender_timestamp_ms: at })
        };
        let change = |kind: Type, new: Option<wa::Message>| {
            let mut inner =
                made!(ProtocolMessage { key: MessageField::some(key("M1", false, None)), r#type: Some(kind) });
            if let Some(new) = new {
                inner.edited_message = MessageField::some(new);
            }
            made!(wa::Message { protocol_message: MessageField::some(inner) })
        };
        let reactions = vec![
            reaction(key("R1", false, Some("6281200000002@s.whatsapp.net")), "👍", Some(1_700_000_050_000)),
            reaction(key("R2", true, None), "🙏", None),
            reaction(key("R3", false, Some("6281200000003@s.whatsapp.net")), "", None),
        ];
        let group = made!(wa::Conversation {
            id: "120363000000000001@g.us".into(),
            messages: vec![
                info("E1", change(Type::MESSAGE_EDIT, Some(text("Ten"))), Vec::new()),
                info("D1", change(Type::REVOKE, None), Vec::new()),
                info("M1", text("Nine"), reactions),
            ]
        });
        let all = made!(wa::HistorySync { conversations: vec![group] });
        let raw = all.encode_to_vec();
        let mut packed = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        std::io::Write::write_all(&mut packed, &raw).unwrap();
        let sync = LazyHistorySync::new(packed.finish().unwrap().into(), raw.len(), 0, None, Some(100));
        let told = past(&sync).unwrap().messages;
        let short: Vec<_> = told.iter().map(|m| (m.id.as_str(), m.sender.as_str(), m.from_me, m.at)).collect();
        let (ana, start) = ("6281200000001@s.whatsapp.net", 1_700_000_000);
        assert_eq!(
            short,
            [
                ("E1", ana, false, start),
                ("D1", ana, false, start),
                ("M1", ana, false, start),
                ("R1", "6281200000002@s.whatsapp.net", false, start + 50),
                ("R2", "", true, start),
            ]
        );
        let edit = |m: &Inbound| matches!(&m.change, Some(Change::Edit { target, content }) if target == "M1" && content.text() == Some("Ten"));
        assert!(edit(&told[0]) && matches!(&told[1].change, Some(Change::Revoke { target, .. }) if target == "M1"));
        assert!(matches!(&told[3].change, Some(Change::Reaction { target, emoji }) if target == "M1" && emoji == "👍"));
    }

    #[test]
    fn groups_that_join_or_leave_a_community_are_told() {
        let sub =
            || NodeBuilder::new("group").attr("jid", "120363000000000002@g.us").attr("subject", "Class 1").build();
        let news = told(NodeBuilder::new("link").attr("link_type", "sub_group").children([sub()]).build());
        let (event, data) = news.first().unwrap();
        assert_eq!(
            (*event, &data["linked"], &data["chat_id"]),
            ("community.groups", &json!(true), &json!("120363000000000001@g.us"))
        );
        assert_eq!(
            (&data["groups"], &data["by"]),
            (&json!(["120363000000000002@g.us"]), &json!("6281200000001@s.whatsapp.net"))
        );
        let out = NodeBuilder::new("unlink").attr("unlink_type", "sub_group").attr("unlink_reason", "unlink_group");
        let news = told(out.children([sub()]).build());
        assert_eq!((&news[0].1["linked"], &news[0].1["reason"]), (&json!(false), &json!("unlink_group")));
        // The group says the same about its community.
        assert!(told(NodeBuilder::new("link").attr("link_type", "parent_group").children([sub()]).build()).is_empty());
    }

    #[test]
    fn every_change_of_the_members_is_told_with_who_did_it() {
        for (line, word) in [("add", "join"), ("remove", "leave"), ("promote", "promote"), ("demote", "demote")] {
            let people = ["6281200000002@s.whatsapp.net", "6281200000003@s.whatsapp.net"];
            let people = people.map(|jid| NodeBuilder::new("participant").attr("jid", jid).build());
            let news = told(NodeBuilder::new(line).children(people).build());
            let data = json!({
                "chat_id": "120363000000000001@g.us", "type": word, "by": "6281200000001@s.whatsapp.net",
                "jids": ["6281200000002@s.whatsapp.net", "6281200000003@s.whatsapp.net"],
            });
            assert_eq!(news, [("group.participants", data)], "{line}");
        }
        // This number was added to a group it did not know.
        let group = NodeBuilder::new("group")
            .attr("id", "120363000000000001")
            .attr("creator", "6281200000001@s.whatsapp.net")
            .attr("creation", "1700000000")
            .attr("subject", "Class 1")
            .attr("s_t", "1700000000")
            .attr("s_o", "6281200000001@s.whatsapp.net");
        let news = told(NodeBuilder::new("create").children([group.build()]).build());
        let joined = json!({ "chat_id": "120363000000000001@g.us", "by": "6281200000001@s.whatsapp.net" });
        assert_eq!(news, [("group.joined", joined)]);
    }

    #[test]
    fn a_member_who_joins_through_the_community_is_told() {
        let person = NodeBuilder::new("participant").attr("jid", "6281200000009@s.whatsapp.net").build();
        let news = told(NodeBuilder::new("add").attr("reason", "linked_group_join").children([person]).build());
        assert_eq!((news[0].0, &news[0].1["type"]), ("group.participants", &json!("join")));
        assert_eq!(news[0].1["jids"], json!(["6281200000009@s.whatsapp.net"]));
    }

    #[test]
    fn a_label_changed_on_the_phone_is_told_and_the_repeat_of_all_is_not() {
        use whatsapp_rust::types::events::{LabelAssociationUpdate, LabelEditUpdate};
        use whatsapp_rust::waproto::whatsapp::sync_action_value::{LabelAssociationAction, LabelEditAction};
        let at = whatsapp_rust::Timestamp::from_secs(1_700_000_000).unwrap();
        let edit = |full| {
            let mut action = LabelEditAction::default();
            (action.name, action.color) = (Some("Paid".into()), Some(2));
            let news = LabelEditUpdate::builder().label_id("3".into()).timestamp(at).action(Box::new(action));
            translate(&Event::LabelEditUpdate(news.from_full_sync(full).build())).unwrap()
        };
        let put = |full| {
            let news = LabelAssociationUpdate::builder().label_id("3".into()).timestamp(at);
            let news = news.chat_jid("6281200000001@s.whatsapp.net".parse().unwrap());
            let mut action = LabelAssociationAction::default();
            action.labeled = Some(true);
            let news = news.action(Box::new(action)).from_full_sync(full).build();
            translate(&Event::LabelAssociationUpdate(news)).unwrap()
        };
        let LinkEvent::Label { event: "label.edit", data } = edit(false) else { panic!("no news of the label") };
        assert_eq!((&data["label_id"], &data["name"], &data["deleted"]), (&json!("3"), &json!("Paid"), &json!(false)));
        let LinkEvent::Label { event: "label.association", data } = put(false) else { panic!("no news of the chat") };
        assert_eq!((&data["labeled"], &data["chat_id"]), (&json!(true), &json!("6281200000001@s.whatsapp.net")));
        assert!(matches!((edit(true), put(true)), (LinkEvent::LabelsRead, LinkEvent::LabelsRead)));
    }

    /// The list of the phone says who called whom, and how it ended.
    #[test]
    fn the_calls_of_the_phone_are_read() {
        use wa::call_log_record::{CallResult, ParticipantInfo};
        let (own, friend): (Jid, Jid) =
            ("6281200000001@s.whatsapp.net".parse().unwrap(), "6281234567890@s.whatsapp.net".parse().unwrap());
        let read = |result: CallResult, from_me: bool, start: i64| {
            let mut other = ParticipantInfo::default();
            other.user_jid = Some(friend.to_string());
            let mut record = wa::CallLogRecord::default();
            (record.call_result, record.start_time, record.duration) = (Some(result), Some(start), Some(95));
            (record.is_video, record.participants) = (Some(true), vec![other]);
            // This mark says the opposite in what a browser wrote, so it does not count.
            record.is_incoming = Some(from_me);
            past_call(&record, Some(&"C1".to_owned()), Some(if from_me { &own } else { &friend }), from_me, true)
        };
        let state = |result, from_me| match read(result, from_me, 1_700_000_000) {
            Some(LinkEvent::PastCall(call)) => Some(call.state),
            _ => None,
        };
        assert_eq!(state(CallResult::CONNECTED, true), Some("ended"));
        assert_eq!(state(CallResult::ACCEPTEDELSEWHERE, false), Some("ended"));
        assert_eq!(state(CallResult::REJECTED, false), Some("declined"));
        assert_eq!(
            (state(CallResult::MISSED, false), state(CallResult::CANCELLED, true)),
            (Some("missed"), Some("unanswered"))
        );
        assert_eq!((state(CallResult::ONGOING, true), state(CallResult::UPCOMING, false)), (None, None));
        let Some(LinkEvent::PastCall(call)) = read(CallResult::CONNECTED, true, 1_700_000_000_123) else { panic!() };
        assert_eq!((call.at, call.seconds, call.video, call.from_me), (1_700_000_000, 95, true, true));
        assert_eq!(call.others, ["6281200000001@s.whatsapp.net", "6281234567890@s.whatsapp.net"]);
        assert!(read(CallResult::CONNECTED, true, 0).is_none(), "without a time there is no call to list");
    }
}
