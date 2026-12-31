//! What arrives from WhatsApp: messages, and changes to earlier ones.

use std::collections::BTreeMap;
use std::sync::Arc;

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::cluster;
use crate::content::{Content, Extras};
use crate::core::{ApiError, Core, STATUS, now};
use crate::engine::{Change, Inbound, Link, Sealed};
use crate::follow_up;
use crate::gowa;
use crate::guard;
use crate::health::Counts;
use crate::late_votes;
use crate::outbox;
use crate::people::number;
use crate::person;
use crate::rules::{self, DeviceSettings};
use crate::webhook::{self, Webhooks};

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Reaction {
    pub sender: String,
    pub emoji: String,
    pub at: i64,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Tally {
    pub option: String,
    pub count: usize,
    pub voters: Vec<String>,
}

type Told = (&'static str, String, Value);

fn text_of(value: &impl Serialize) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

/// Receivers can ask for the file instead.
pub(crate) fn light(content: &Content) -> Value {
    let mut content = content.clone();
    content.lighten();
    serde_json::to_value(content).unwrap_or_default()
}

const SET_VOTE: &str = "INSERT INTO votes (device_id, message, voter, options, at) VALUES (?1, ?2, ?3, ?4, ?5)
    ON CONFLICT DO UPDATE SET options = excluded.options, at = excluded.at
    WHERE excluded.at > at OR (excluded.at = at AND excluded.options <> options)";

fn new_message(c: &Connection, device: &str, m: &mut Inbound) -> rusqlite::Result<Option<Told>> {
    let text = m.content.text();
    let extras = Extras { mentions: m.mentions.clone(), origin: m.origin.clone(), ..Extras::default() };
    let new = c
        .prepare_cached(
            "INSERT OR IGNORE INTO messages (id, device_id, chat, sender, from_me, kind, body, content, extras, reply_to,
                raw, state, created_at, updated_at, seq)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 2, ?12, ?12, ?13)",
        )?
        .execute(params![
            m.id,
            device,
            m.chat,
            m.sender,
            m.from_me,
            m.content.kind(),
            text,
            text_of(&m.content),
            text_of(&extras),
            m.reply_to,
            m.raw,
            m.at,
            cluster::next_number(c, "messages")?
        ])?;
    let known = matches!(m.content, Content::Unreadable { .. });
    let words = new == 0 && !known && c
        .prepare_cached(
            "UPDATE messages SET kind = ?3, body = ?4, content = ?5, extras = ?6, reply_to = ?7, raw = ?8, updated_at = ?9
             WHERE device_id = ?1 AND id = ?2 AND kind = 'unreadable' AND deleted_at IS NULL",
        )?
        .execute(params![
            device,
            m.id,
            m.content.kind(),
            text,
            text_of(&m.content),
            text_of(&extras),
            m.reply_to,
            m.raw,
            now()
        ])?
        > 0;
    if new == 0 && !words {
        return Ok(None);
    }
    // Just like imported history, a live message can follow its own edits or deletion.
    // Apply those before anyone sees the original or a bot acts on it.
    let mut edited = false;
    for later in late_votes::waited(c, device, m)? {
        let Some(change) = &later.change else { continue };
        match changed(c, device, &later, change, &[])? {
            Some(revoked @ ("message.revoked", _, _)) => return Ok(Some(revoked)),
            Some(("message.edited", _, _)) => edited = true,
            _ => {}
        }
    }
    if edited {
        let sql = "SELECT content FROM messages WHERE device_id = ?1 AND id = ?2";
        let kept: String = c.prepare_cached(sql)?.query_row([device, &m.id], |r| r.get(0))?;
        if let Ok(content) = serde_json::from_str(&kept) {
            m.content = content;
        }
    }
    let text = m.content.text();
    let username = m.username.as_deref().map(|u| u.trim_start_matches('@')).filter(|u| !u.is_empty());
    if !m.from_me && (!m.name.is_empty() || username.is_some()) && !m.sender.is_empty() {
        // The hidden id too, because the same person may write under either of them.
        let lid = m.sender_lid.as_ref().filter(|lid| **lid != m.sender);
        c.prepare_cached(
            "INSERT INTO people (device_id, id, own_name, updated_at, lid, username) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT DO UPDATE SET own_name = coalesce(?3, own_name), updated_at = ?4, lid = coalesce(?5, lid),
                username = coalesce(?6, username)
                WHERE updated_at <= ?4 AND (own_name IS NOT coalesce(?3, own_name) OR lid IS NOT coalesce(?5, lid)
                    OR username IS NOT coalesce(?6, username))",
        )?
        .execute(params![device, m.sender, Some(&m.name).filter(|n| !n.is_empty()), m.at, lid, username])?;
    }
    let sql = "SELECT last_at FROM chats WHERE device_id = ?1 AND chat = ?2";
    let last: Option<i64> = c.prepare_cached(sql)?.query_row([device, &m.chat], |r| r.get(0)).optional()?.flatten();
    let first = last.is_none();
    let latest = last.is_none_or(|at| at <= m.at);
    // In a group the name belongs to the writer, not to the chat.
    let named = !m.from_me && !m.chat.ends_with("@g.us") && !m.name.is_empty();
    let name = (named && latest).then_some(&m.name);
    c.prepare_cached(
        "INSERT INTO chats (device_id, chat, name, last_in_at, last_out_at, first_out_at, last_at, unread)
         VALUES (?1, ?2, ?3, iif(?5, NULL, ?4), iif(?5, ?4, NULL), iif(?5, ?4, NULL), ?4, NOT ?5)
         ON CONFLICT DO UPDATE SET
            last_in_at = coalesce(max(last_in_at, excluded.last_in_at), last_in_at, excluded.last_in_at),
            last_out_at = coalesce(max(last_out_at, excluded.last_out_at), last_out_at, excluded.last_out_at),
            first_out_at = coalesce(min(first_out_at, excluded.first_out_at), first_out_at, excluded.first_out_at),
            last_at = max(coalesce(last_at, 0), ?4), name = coalesce(?3, name),
            unread = iif(?5, iif(last_in_at > ?4, unread, 0), unread + ?6)",
    )?
    // The place of a message without its words was counted when it came.
    .execute(params![device, m.chat, name, m.at, m.from_me, !words])?;
    if !m.from_me && latest && !words {
        let sql = "UPDATE chats SET archived = 0 WHERE device_id = ?1 AND chat = ?2 AND archived
            AND (muted_until IS NULL OR (muted_until > 0 AND muted_until < ?3))
            AND EXISTS (SELECT 1 FROM devices_more WHERE device_id = ?1 AND unarchives)";
        c.prepare_cached(sql)?.execute(params![device, m.chat, now()])?;
    }
    // Every message in such a chat says how long it stays, so a timer set before the number was linked is known too.
    if latest
        && let Some(seconds) = m.origin.as_ref().and_then(|o| o.expiration)
        && m.chat != "status@broadcast"
    {
        crate::people::set_timer(c, device, &m.chat, seconds)?;
    }
    if let Content::Unreadable { reason } = &m.content {
        let mut payload = about(c, device, m)?;
        payload.insert("reason".into(), json!(reason));
        return Ok(Some(("message.unreadable", m.id.clone(), payload.into())));
    }
    let own = if m.mentions.is_empty() { Vec::new() } else { person::own_ids(c, device)? };
    let hidden: Vec<&str> = m.mentions.iter().map(|a| a.0.as_str()).filter(|a| a.ends_with("@lid")).collect();
    let mut payload = about(c, device, m)?;
    let more = json!({
        "body": text, "type": m.content.kind(), "content": light(&m.content), "replied_to_id": m.reply_to,
        "mentions": m.mentions, "mentions_lid": hidden,
    });
    if let Value::Object(more) = more {
        payload.extend(more);
    }
    if m.from_me {
        // Written by hand. What a program sends is told as `message.sent`.
        payload.insert("source".into(), "phone".into());
    }
    if first {
        payload.insert("new_chat".into(), true.into());
    }
    if !m.mentions.is_empty() {
        payload.insert("mentioned_jids".into(), json!(m.mentions));
        if m.mentions.iter().any(|a| own.contains(&a.0)) {
            payload.insert("mentions_me".into(), true.into());
        }
    }
    payload.extend(gowa::event::parts(device, m));
    Ok(Some(("message", m.id.clone(), payload.into())))
}

/// What every payload about a message says: where, who and when.
fn about(c: &Connection, device: &str, m: &Inbound) -> rusqlite::Result<Map<String, Value>> {
    let sql = "SELECT coalesce(saved_name, own_name), username FROM people WHERE device_id = ?1 AND id = ?2";
    let known: Option<(Option<String>, Option<String>)> =
        c.prepare_cached(sql)?.query_row([device, &m.sender], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
    let (known, username) = known.unwrap_or_default();
    let fields = crate::person::fields(c, device, &m.sender)?;
    let own = Some(&m.name).filter(|n| !n.is_empty()).cloned();
    let mut out = Map::new();
    let mut put = |name: &str, value: Value| out.insert(name.into(), value);
    put("id", json!(m.id));
    put("chat_id", json!(m.chat));
    put("from", json!(m.sender));
    put("from_name", json!(m.name));
    put(
        "sender_display_name",
        known
            .or(own)
            .or_else(|| username.as_ref().map(|u| format!("@{u}")))
            .unwrap_or_else(|| number(&m.sender))
            .into(),
    );
    put("is_from_me", m.from_me.into());
    put("timestamp", webhook::rfc3339(m.at).into());
    if let Some(lid) = &m.sender_lid {
        put("from_lid", json!(lid));
    }
    if let Some(username) = username {
        put("from_username", username.into());
    }
    if !fields.is_empty() {
        put("contact_fields", fields.into());
    }
    Ok(out)
}

fn changed(
    c: &Connection,
    device: &str,
    m: &Inbound,
    change: &Change,
    votes: &[String],
) -> rusqlite::Result<Option<Told>> {
    let base = about(c, device, m)?;
    let tell = |event, target: &str, more: Value| {
        let (mut all, Value::Object(more)) = (base.clone(), more) else { return None };
        all.extend(more);
        Some((event, target.to_owned(), Value::Object(all)))
    };
    // Only its writer may change a message. WhatsApp's servers do not check this for encrypted messages.
    let author = |target: &str| {
        c.prepare_cached(
            "SELECT coalesce(sender, ''), from_me FROM messages WHERE device_id = ?1 AND id = ?2 AND chat = ?3",
        )?
        .query_row([device, target, &m.chat], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)))
        .optional()
    };
    let wrote = |found: &Option<(String, bool)>| match found {
        Some((sender, from_me)) => *from_me == m.from_me && (m.from_me || *sender == m.sender),
        None => false,
    };
    Ok(match change {
        Change::Nothing => None,
        Change::Reaction { target, emoji } => {
            // An empty reaction remembers when it was taken back, so a late copy cannot restore it.
            let sql = "INSERT INTO reactions (device_id, message, sender, emoji, at) VALUES (?1, ?2, ?3, ?4, ?5)
                ON CONFLICT DO UPDATE SET emoji = excluded.emoji, at = excluded.at
                WHERE excluded.at > at OR (excluded.at = at AND excluded.emoji <> emoji)";
            if c.prepare_cached(sql)?.execute(params![device, target, m.sender, emoji, m.at])? == 0 {
                return Ok(None);
            }
            tell("message.reaction", target, json!({ "reaction": emoji, "reacted_message_id": target }))
        }
        Change::Edit { target, content } => {
            let known = author(target)?;
            let mut more = json!({ "original_message_id": target, "body": content.text(), "content": light(content) });
            let complete = m.origin.as_ref().and_then(|o| o.complete);
            if let Some(complete) = complete {
                more["complete"] = complete.into();
            }
            if known.is_none() {
                late_votes::wait(c, device, m)?;
                // Written before this number was linked, or not kept. Whoever knows the message still hears of it.
                more["known"] = false.into();
                return Ok(tell("message.edited", target, more));
            }
            if !wrote(&known) {
                return Ok(None);
            }
            if matches!(**content, Content::Unreadable { .. }) {
                return Ok(tell("message.edited", target, more));
            }
            let sql = "SELECT content FROM messages WHERE device_id = ?1 AND id = ?2 AND chat = ?3";
            let old: Option<String> = c.prepare_cached(sql)?.query_row([device, target, &m.chat], |r| r.get(0))?;
            let old = old.and_then(|t| serde_json::from_str::<Content>(&t).ok());
            // A piece of Meta AI without words takes none away. An edit of a picture brings only its new caption.
            let wordless = complete.is_some() && matches!(**content, Content::Other { .. });
            let caption =
                |mut kept: Content| (wordless || content.text().is_some_and(|t| kept.set_caption(t))).then_some(kept);
            let after = old.and_then(caption).unwrap_or_else(|| Content::clone(content));
            let sql = "UPDATE messages SET body = ?4, content = ?5, edited_at = ?6
                WHERE device_id = ?1 AND id = ?2 AND chat = ?3 AND deleted_at IS NULL
                AND (edited_at IS NULL OR edited_at <= ?6)";
            if c.prepare_cached(sql)?.execute(params![device, target, m.chat, after.text(), text_of(&after), m.at])?
                == 0
            {
                return Ok(None);
            }
            if let Some(complete) = complete {
                let sql = "UPDATE messages SET extras = json_patch(extras, ?4) WHERE device_id = ?1 AND id = ?2 AND chat = ?3";
                let origin = json!({ "origin": { "complete": complete } }).to_string();
                c.prepare_cached(sql)?.execute(params![device, target, m.chat, origin])?;
            }
            (more["body"], more["content"]) = (json!(after.text()), json!(light(&after)));
            tell("message.edited", target, more)
        }
        Change::Revoke { target, by_admin } => {
            let found = author(target)?;
            if found.is_none() {
                late_votes::wait(c, device, m)?;
            }
            if !wrote(&found) && !(found.is_some() && *by_admin && m.chat.ends_with("@g.us")) {
                return Ok(None);
            }
            let kept =
                if rules::settings(c, device)?.keep_deleted { "" } else { "body = NULL, content = NULL, raw = NULL," };
            let sql = format!(
                "UPDATE messages SET {kept} deleted_at = ?4
                WHERE device_id = ?1 AND id = ?2 AND chat = ?3 AND deleted_at IS NULL"
            );
            if c.prepare_cached(&sql)?.execute(params![device, target, m.chat, m.at])? == 0 {
                return Ok(None);
            }
            let from_me = found.is_some_and(|(_, from_me)| from_me);
            let more = json!({ "revoked_message_id": target, "revoked_from_me": from_me, "revoked_chat": m.chat });
            tell("message.revoked", target, more)
        }
        Change::CalledOff { target } => {
            if !wrote(&author(target)?) {
                return Ok(None);
            }
            let sql = "SELECT content FROM messages WHERE device_id = ?1 AND id = ?2 AND chat = ?3";
            let old: Option<String> = c.prepare_cached(sql)?.query_row([device, target, &m.chat], |r| r.get(0))?;
            let Some(mut plan) = old.and_then(|t| serde_json::from_str::<Content>(&t).ok()) else { return Ok(None) };
            if !plan.call_off() {
                return Ok(None);
            }
            let sql = "UPDATE messages SET content = ?4, edited_at = ?5 WHERE device_id = ?1 AND id = ?2 AND chat = ?3
                AND deleted_at IS NULL AND (edited_at IS NULL OR edited_at <= ?5)";
            if c.prepare_cached(sql)?.execute(params![device, target, m.chat, text_of(&plan), m.at])? == 0 {
                return Ok(None);
            }
            let more = json!({ "original_message_id": target, "body": plan.text(), "content": light(&plan) });
            tell("message.edited", target, more)
        }
        // Opened before it comes here.
        Change::SealedEdit { .. } => None,
        // Told already. Whoever asks for the file from now on gets the better one.
        Change::Finer { target, content } => {
            if !wrote(&author(target)?) {
                return Ok(None);
            }
            let sql = "SELECT body FROM messages WHERE device_id = ?1 AND id = ?2 AND chat = ?3";
            let caption: Option<String> = c.prepare_cached(sql)?.query_row([device, target, &m.chat], |r| r.get(0))?;
            let mut finer = Content::clone(content);
            if let Some(caption) = caption {
                finer.set_caption(&caption);
            }
            c.prepare_cached(
                "UPDATE messages SET content = ?4, raw = ?5 WHERE device_id = ?1 AND id = ?2 AND chat = ?3 AND deleted_at IS NULL",
            )?
            .execute(params![device, target, m.chat, text_of(&finer), m.raw])?;
            None
        }
        Change::Timer { seconds } => {
            crate::people::set_timer(c, device, &m.chat, *seconds)?;
            let payload =
                json!({ "chat_id": m.chat, "changes": ["disappearing_seconds"], "disappearing_seconds": seconds });
            Some(("chat.changed", m.id.clone(), payload))
        }
        Change::Pin { target, on } => {
            tell("message.pinned", target, json!({ "pinned_message_id": target, "pinned": on }))
        }
        Change::Vote { target, .. } | Change::Answer { target, .. } => {
            let sql = "SELECT content FROM messages WHERE device_id = ?1 AND id = ?2 AND chat = ?3";
            let poll: Option<Option<String>> =
                c.prepare_cached(sql)?.query_row([device, target, &m.chat], |r| r.get(0)).optional()?;
            let poll = poll.flatten().and_then(|t| serde_json::from_str(&t).ok());
            // As on phones: nobody votes once a poll has ended, and what they chose before stays.
            if matches!(&poll, Some(Content::Poll { ends_at: Some(end), .. }) if m.at > *end) {
                return Ok(None);
            }
            if c.prepare_cached(SET_VOTE)?.execute(params![device, target, m.sender, text_of(&votes), m.at])? == 0 {
                return Ok(None);
            }
            if matches!(change, Change::Vote { .. }) {
                let (question, options) = match poll {
                    Some(Content::Poll { question, options, .. } | Content::Quiz { question, options, .. }) => {
                        (Some(question), options)
                    }
                    _ => (None, Vec::new()),
                };
                let (body, poll) = gowa::event::vote(target, question.as_deref(), &options, votes);
                let more = json!({ "poll_message_id": target, "options": votes, "body": body, "poll": poll });
                tell("message.poll_vote", target, more)
            } else {
                tell("message.event_answer", target, json!({ "event_message_id": target, "answer": votes.first() }))
            }
        }
    })
}

/// A message from before, as if it had always been here. Its number is below all others, so it is listed as older.
pub(crate) fn remember(c: &Connection, device: &str, m: &Inbound) -> rusqlite::Result<()> {
    if let Some(change) = &m.change {
        // Votes are left out: opening them needs the poll, which may come later. The chat itself says its timer.
        if !matches!(change, Change::Vote { .. } | Change::Answer { .. } | Change::Timer { .. }) {
            let own = if m.from_me && m.sender.is_empty() { person::own_ids(c, device)? } else { Vec::new() };
            match own.into_iter().next() {
                Some(sender) => changed(c, device, &Inbound { sender, ..m.clone() }, change, &[])?,
                None => changed(c, device, m, change, &[])?,
            };
        }
        return Ok(());
    }
    let extras = Extras { mentions: m.mentions.clone(), origin: m.origin.clone(), ..Extras::default() };
    let sender = Some(&m.sender).filter(|s| !s.is_empty());
    let state = if m.from_me { 3 } else { 2 };
    let stored = c.prepare_cached(
        "INSERT OR IGNORE INTO messages (seq, id, device_id, chat, sender, from_me, kind, body, content, extras, reply_to,
            raw, state, created_at, updated_at)
         VALUES ((SELECT min(0, coalesce(min(seq), 0)) - 1 FROM messages), ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
            ?12, ?13, ?13)",
    )?
    .execute(params![
        m.id,
        device,
        m.chat,
        sender,
        m.from_me,
        m.content.kind(),
        m.content.text(),
        text_of(&m.content),
        text_of(&extras),
        m.reply_to,
        m.raw,
        state,
        m.at
    ])?;
    if stored > 0 {
        for later in late_votes::waited(c, device, m)? {
            later.change.iter().try_for_each(|change| changed(c, device, &later, change, &[]).map(drop))?;
        }
    }
    Ok(())
}

fn store_one(
    c: &Connection,
    hooks: &Webhooks,
    device: &str,
    m: &mut Inbound,
    votes: &[String],
    settings: &DeviceSettings,
) -> rusqlite::Result<Option<Told>> {
    let is_here = |id: &str| {
        c.prepare_cached("SELECT EXISTS (SELECT 1 FROM messages WHERE device_id = ?1 AND id = ?2 AND chat = ?3)")?
            .query_row([device, id, &m.chat], |r| r.get::<_, bool>(0))
    };
    let told = match &m.change {
        None => new_message(c, device, m)?,
        // The first copy never came, so this one stands for itself.
        Some(Change::Finer { target, .. }) if !is_here(target)? => new_message(c, device, m)?,
        Some(change) => changed(c, device, m, change, votes)?,
    };
    if let Some((event, _, payload)) = &told {
        webhook::enqueue(c, hooks, device, event, payload)?;
        if *event == "message" {
            wishes(c, hooks, device, m, settings)?;
        }
    }
    Ok(told)
}

/// Whoever answers gets no more of a follow-up, also when this number keeps nothing or the vote cannot be read.
fn end_follow_ups(c: &Connection, hooks: &Webhooks, device: &str, m: &Inbound) -> rusqlite::Result<()> {
    // A thumbs-up is an answer too.
    let answers = match &m.change {
        None | Some(Change::Vote { .. } | Change::Answer { .. }) => true,
        Some(Change::Reaction { emoji, .. }) => !emoji.is_empty(),
        Some(_) => false,
    };
    if answers && !m.from_me {
        for ended in follow_up::answered(c, device, &m.chat, m.at)? {
            webhook::enqueue(c, hooks, device, "follow_up.answered", &ended)?;
        }
    }
    Ok(())
}

/// Tells about a vote that nobody here can read, so that a program can ask the person again.
fn unopened(c: &Connection, hooks: &Webhooks, device: &str, m: &Inbound) -> rusqlite::Result<Option<Told>> {
    let (event, target, name) = match &m.change {
        Some(Change::Vote { target, .. }) => ("message.poll_vote", target, "poll_message_id"),
        Some(Change::Answer { target, .. }) => ("message.event_answer", target, "event_message_id"),
        _ => return Ok(None),
    };
    let mut told = about(c, device, m)?;
    let field = if event == "message.poll_vote" { "options" } else { "answer" };
    told.extend([
        (name.into(), json!(target)),
        (field.into(), Value::Null),
        ("reason".into(), json!("This vote does not open with the key of its poll.")),
    ]);
    let payload = Value::Object(told);
    webhook::enqueue(c, hooks, device, event, &payload)?;
    Ok(Some((event, target.clone(), payload)))
}

/// What a message changes for the messages that go to this chat: a word that ends the blasts or starts them again, and
/// the end of a wait for the sending hours, because now they are answers.
fn wishes(
    c: &Connection,
    hooks: &Webhooks,
    device: &str,
    m: &Inbound,
    settings: &DeviceSettings,
) -> rusqlite::Result<()> {
    if settings.send_hours.is_some() && !m.from_me {
        outbox::open_hours(c, device, Some(&m.chat))?;
    }
    if let Some(event) = rules::heard(c, device, m, settings)? {
        webhook::enqueue(c, hooks, device, event, &json!({ "chat_id": m.chat }))?;
        if event == "contact.opted_out"
            && let Some(reply) = &settings.opt_out_reply
        {
            outbox::quick_text(c, device, &m.chat, reply)?;
        }
    }
    Ok(())
}

/// A reaction or a vote, for the bots.
fn sign(m: &Inbound, votes: &[String]) -> Option<crate::bot::Heard> {
    let (kind, target, text) = match m.change.as_ref()? {
        Change::Reaction { target, emoji, .. } => ("reaction", target, emoji.clone()),
        Change::Vote { target, .. } => ("poll_vote", target, votes.join(", ")),
        _ => return None,
    };
    // Taking a reaction or a vote back says nothing.
    (!text.is_empty()).then(|| crate::bot::Heard::sign(m, kind, target, text))
}

/// A message to a number that only sends leaves nothing but its time, which the limits for new chats need.
fn only_noted(c: &Connection, device: &str, m: &Inbound) -> rusqlite::Result<()> {
    c.prepare_cached(
        "INSERT INTO chats (device_id, chat, last_in_at, last_out_at, first_out_at)
         VALUES (?1, ?2, iif(?4, NULL, ?3), iif(?4, ?3, NULL), iif(?4, ?3, NULL))
         ON CONFLICT DO UPDATE SET
            last_in_at = coalesce(max(last_in_at, excluded.last_in_at), last_in_at, excluded.last_in_at),
            last_out_at = coalesce(max(last_out_at, excluded.last_out_at), last_out_at, excluded.last_out_at),
            first_out_at = coalesce(min(first_out_at, excluded.first_out_at), first_out_at, excluded.first_out_at)",
    )?
    .execute(params![device, m.chat, m.at, m.from_me])
    .map(drop)
}

impl Core {
    /// A vote or an edit together with what opens it. Nothing when the message it is about is not known here.
    async fn sealed(&self, device: &str, m: &Inbound) -> Result<Option<(Sealed, Arc<dyn Link>)>> {
        let (target, sealed, nonce) = match &m.change {
            Some(
                Change::Vote { target, sealed, nonce }
                | Change::Answer { target, sealed, nonce }
                | Change::SealedEdit { target, sealed, nonce },
            ) => (target.clone(), sealed.clone(), nonce.clone()),
            _ => return Ok(None),
        };
        type Found = (Option<String>, bool, Option<String>, Option<String>, Option<Vec<u8>>);
        let found: Option<Found> = self.store.read_now(|c| {
            c.prepare_cached(
                "SELECT sender, from_me, content, extras, raw FROM messages WHERE device_id = ?1 AND id = ?2",
            )?
            .query_row([device, &target], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
            .optional()
        })?;
        let Some((sender, from_me, content, extras, raw)) = found else { return Ok(None) };
        let options = match content.and_then(|t| serde_json::from_str(&t).ok()) {
            Some(Content::Poll { options, .. } | Content::Quiz { options, .. }) => options,
            _ => Vec::new(),
        };
        let extras: Extras = extras.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let question = Sealed {
            message: target,
            author: sender.filter(|_| !from_me),
            voter: m.sender.clone(),
            secret: extras.secret,
            raw,
            options,
            is_event: matches!(m.change, Some(Change::Answer { .. })),
            sealed,
            nonce,
        };
        let Ok(line) = self.line(device) else { return Ok(None) };
        let link = line.link.lock().await.clone();
        Ok(link.map(|link| (question, link)))
    }

    /// The same messages, with every encrypted edit turned into a plain one.
    async fn with_open_edits(&self, device: &str, batch: Arc<Vec<Inbound>>) -> Result<Arc<Vec<Inbound>>> {
        let target = |m: &Inbound| match &m.change {
            Some(Change::SealedEdit { target, .. }) => Some(target.clone()),
            _ => None,
        };
        if !batch.iter().any(|m| target(m).is_some()) {
            return Ok(batch);
        }
        let mut open = Vec::clone(&batch);
        for m in &mut open {
            let Some(target) = target(m) else { continue };
            let content = match self.sealed(device, m).await? {
                Some((edit, link)) => link.unseal_edit(edit).await,
                None => None,
            };
            let content = Box::new(content.unwrap_or_else(|| Content::Unreadable { reason: "edit".into() }));
            m.change = Some(Change::Edit { target, content });
        }
        Ok(Arc::new(open))
    }

    /// A message deleted for this number only. Its text and file are gone here too.
    pub(crate) async fn removed(&self, device: &str, id: String) -> Result<()> {
        let (row, hooks, target) = (device.to_owned(), self.webhooks.clone(), id.clone());
        let writer = self.message(device, &id).await.ok().and_then(|m| m.sender);
        let name = writer.map(|w| self.shown(device, &w));
        let told = self
            .store
            .write(move |c| {
                type Found = (String, Option<String>, bool, Option<String>, i64);
                let found: Option<Found> = c
                    .prepare_cached(
                        "SELECT chat, sender, from_me, body, created_at FROM messages
                         WHERE device_id = ?1 AND id = ?2 AND deleted_at IS NULL",
                    )?
                    .query_row([&row, &id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
                    .optional()?;
                let Some((chat, sender, from_me, body, at)) = found else { return Ok(None) };
                c.prepare_cached(
                    "UPDATE messages SET body = NULL, content = NULL, raw = NULL, deleted_at = ?3
                     WHERE device_id = ?1 AND id = ?2",
                )?
                .execute(params![row, id, now()])?;
                let payload = json!({
                    "deleted_message_id": id, "timestamp": webhook::rfc3339(now()), "chat_id": chat, "from": sender,
                    "original_content": body, "original_sender": sender, "original_timestamp": webhook::rfc3339(at),
                    "was_from_me": from_me, "sender_display_name": name,
                });
                webhook::enqueue(c, &hooks, &row, "message.deleted", &payload)?;
                Ok(Some(payload))
            })
            .await?;
        if let Some(payload) = told {
            self.tell("message.deleted", device, vec![target], payload);
            self.hooks_due.notify_one();
        }
        Ok(())
    }

    /// Returns only after everything is on disk.
    pub(crate) async fn receive(&self, device: &str, batch: Arc<Vec<Inbound>>) -> Result<()> {
        let check = batch.iter().any(|m| {
            matches!(m.content, Content::Poll { .. } | Content::Quiz { .. } | Content::Event { .. })
                || matches!(m.change, Some(Change::Vote { .. } | Change::Answer { .. }))
        });
        self.receive_batch(device, batch, false).await?;
        if check {
            self.count_late(device).await?;
        }
        Ok(())
    }

    pub(crate) async fn receive_batch(&self, device: &str, batch: Arc<Vec<Inbound>>, waiting: bool) -> Result<()> {
        let mut opened: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        // Votes that do not open although their poll is here.
        let mut closed = std::collections::BTreeSet::new();
        let batch = self.with_open_edits(device, batch).await?;
        for (index, m) in batch.iter().enumerate() {
            let is_vote = matches!(m.change, Some(Change::Vote { .. } | Change::Answer { .. }));
            match self.sealed(device, m).await? {
                Some((vote, link)) => match link.unseal(vote).await {
                    Some(votes) => _ = opened.insert(index, votes),
                    None if is_vote => {
                        tracing::warn!(device, id = m.id, "a vote does not open with the key of its poll");
                        closed.insert(index);
                    }
                    None => {}
                },
                None if is_vote => tracing::info!(device, id = m.id, "a vote waits for its poll"),
                None => {}
            }
        }
        let (row, hooks) = (device.to_owned(), self.webhooks.clone());
        let (stored, fresh, signs) = self
            .store
            .write(move |c| {
                let settings = rules::settings(c, &row)?;
                let (mut stored, mut fresh, mut signs) = (Vec::new(), Vec::new(), Vec::new());
                for (index, mut message) in Arc::unwrap_or_clone(batch).into_iter().enumerate() {
                    let m = &mut message;
                    let votes = opened.get(&index);
                    let sealed = matches!(m.change, Some(Change::Vote { .. } | Change::Answer { .. }));
                    let ready = votes.is_some() || closed.contains(&index);
                    if waiting && !ready {
                        // The connection ended or the poll was removed again.
                        continue;
                    }
                    if sealed && ready && !late_votes::take(c, &row, m)? && waiting {
                        continue;
                    }
                    let ignored = (settings.ignore_groups && m.chat.ends_with("@g.us"))
                        || (settings.ignore_channels && m.chat.ends_with("@newsletter"))
                        || (settings.ignore_statuses
                            && (m.chat == STATUS || m.origin.as_ref().is_some_and(|o| o.group_status)));
                    if ignored {
                        continue;
                    }
                    // What this number itself changes through an operation still counts.
                    if settings.only_send && !(m.from_me && m.change.is_some()) {
                        if !waiting {
                            end_follow_ups(c, &hooks, &row, m)?;
                        }
                        if m.change.is_none() && m.chat != STATUS {
                            only_noted(c, &row, m)?;
                            wishes(c, &hooks, &row, m, &settings)?;
                        }
                        continue;
                    }
                    if sealed && votes.is_none() {
                        let first = if closed.contains(&index) {
                            stored.extend(unopened(c, &hooks, &row, m)?);
                            true
                        } else {
                            late_votes::keep(c, &row, m)?
                        };
                        if first && !waiting {
                            end_follow_ups(c, &hooks, &row, m)?;
                        }
                        continue;
                    }
                    let told = store_one(c, &hooks, &row, m, votes.map_or(&[], Vec::as_slice), &settings)?;
                    // A replay can have the same timestamp as a new follow-up. Only a new answer ends it.
                    if told.is_some() && !waiting {
                        end_follow_ups(c, &hooks, &row, m)?;
                    }
                    if told.as_ref().is_some_and(|(event, _, _)| *event != "message.revoked") && !m.from_me {
                        signs.extend(sign(m, votes.map_or(&[], Vec::as_slice)));
                    }
                    if matches!(told, Some(("message" | "message.unreadable", _, _))) && m.change.is_none() {
                        fresh.push(message);
                    }
                    stored.extend(told);
                }
                Ok((stored, fresh, signs))
            })
            .await?;
        if let Ok(line) = self.line(device) {
            let (lost, read): (Vec<_>, Vec<_>) =
                fresh.iter().partition(|m| matches!(m.content, Content::Unreadable { .. }));
            Counts::add(&line.counts.unreadable, lost.len());
            Counts::add(&line.counts.received, read.iter().filter(|m| !m.from_me).count());
        }
        for (event, id, payload) in stored {
            self.tell(event, device, vec![id], payload);
        }
        self.hooks_due.notify_one();
        self.line(device).ok().inspect(|line| line.wake.notify_one());
        let (core, device) = (self.arc(), device.to_owned());
        let mut groups: Vec<String> =
            fresh.iter().filter(|m| m.chat.ends_with("@g.us")).map(|m| m.chat.clone()).collect();
        if !groups.is_empty() {
            groups.sort_unstable();
            groups.dedup();
            let (core, device) = (core.clone(), device.clone());
            tokio::spawn(async move { core.learn_names(&device, groups).await });
        }
        if fresh.iter().any(|m| outbox::WITH_FILES.contains(&m.content.kind())) {
            let (core, device) = (core.clone(), device.clone());
            tokio::spawn(async move { core.fetch_ahead(&device).await });
        }
        tokio::spawn(async move {
            for m in fresh.into_iter().filter(|m| !matches!(m.content, Content::Unreadable { .. })) {
                let _ = guard::task(core.react_to(&device, m)).await;
            }
            for sign in signs {
                let _ = guard::task(core.bots_see(&device, sign)).await;
            }
        });
        Ok(())
    }

    /// Notes what this number itself changed through an operation, the same way as a change that arrives.
    pub async fn note_change(&self, device: &str, id: String, chat: &str, change: Change) -> Result<(), ApiError> {
        let own = self.device(device).await?.jid.unwrap_or_default();
        let m = Inbound {
            id,
            chat: chat.into(),
            sender: own,
            from_me: true,
            name: String::new(),
            content: Content::Other { kind: "change".into(), text: None },
            change: Some(change),
            reply_to: None,
            mentions: Vec::new(),
            sender_lid: None,
            username: None,
            origin: None,
            raw: None,
            at: now(),
        };
        self.receive(device, Arc::new(vec![m])).await.map_err(ApiError::from)
    }

    /// The secret of a poll or an event this number sent itself.
    pub fn secret_of(&self, device: &str, id: &str) -> Result<Option<String>, ApiError> {
        let sql = "SELECT extras ->> 'secret' FROM messages WHERE device_id = ?1 AND id = ?2";
        let found = self.store.read_now(|c| c.prepare_cached(sql)?.query_row([device, id], |r| r.get(0)).optional())?;
        Ok(found.flatten())
    }

    /// Notes the answer this number gave, which WhatsApp does not send back.
    pub async fn note_answer(&self, device: &str, id: &str, options: &[String]) -> Result<(), ApiError> {
        let own = self.device(device).await?.jid.unwrap_or_default();
        let (device, id, options) = (device.to_owned(), id.to_owned(), text_of(&options));
        let note = move |c: &Connection| c.prepare_cached(SET_VOTE)?.execute(params![device, id, own, options, now()]);
        self.store.write(note).await?;
        Ok(())
    }

    pub fn reactions(&self, device: &str, id: &str) -> Result<Vec<Reaction>, ApiError> {
        let sql = "SELECT sender, emoji, at FROM reactions WHERE device_id = ?1 AND message = ?2 AND emoji <> '' ORDER BY at, sender";
        let read = |r: &rusqlite::Row| Ok(Reaction { sender: r.get(0)?, emoji: r.get(1)?, at: r.get(2)? });
        Ok(self.store.read_now(|c| c.prepare_cached(sql)?.query_map([device, id], read)?.collect())?)
    }

    /// The votes in a channel come as numbers for each answer, never with who gave them.
    pub(crate) async fn channel_votes(&self, device: &str, data: &mut Value) -> anyhow::Result<()> {
        let Some(channel) = data["newsletter_id"].as_str().map(str::to_owned) else { return Ok(()) };
        for post in data["messages"].as_array_mut().into_iter().flatten() {
            if post["votes"].as_array().is_none_or(Vec::is_empty) {
                if let Some(post) = post.as_object_mut() {
                    post.remove("votes");
                }
                continue;
            }
            let (row, chat, number) = (device.to_owned(), channel.clone(), post["server_id"].as_i64());
            let sql = "SELECT id, content FROM messages WHERE device_id = ?1 AND chat = ?2 AND kind IN ('poll', 'quiz')
                AND iif(json_valid(extras), json_extract(extras, '$.origin.server_id'), NULL) = ?3";
            let found: Option<(String, Option<String>)> = self
                .store
                .read(move |c| {
                    c.prepare_cached(sql)?
                        .query_row(params![row, chat, number], |r| Ok((r.get(0)?, r.get(1)?)))
                        .optional()
                })
                .await?;
            let Some((id, text)) = found else { continue };
            let options = match text.and_then(|t| serde_json::from_str(&t).ok()) {
                Some(Content::Poll { options, .. } | Content::Quiz { options, .. }) => options,
                _ => continue,
            };
            let mut counts = Vec::new();
            for vote in post["votes"].as_array_mut().into_iter().flatten() {
                let hash = |option: &&String| vote["option"] == hex::encode(Sha256::digest(option.as_bytes()));
                if let Some(option) = options.iter().find(hash).cloned() {
                    counts.push((option.clone(), vote["count"].as_i64().unwrap_or(0)));
                    vote["option"] = option.into();
                }
            }
            post["message_id"] = id.clone().into();
            let row = device.to_owned();
            let sql = "INSERT INTO channel_votes (device_id, message, option, count) VALUES (?1, ?2, ?3, ?4)
                ON CONFLICT DO UPDATE SET count = excluded.count";
            let keep = move |c: &Connection| {
                counts
                    .iter()
                    .try_for_each(|(option, n)| c.prepare_cached(sql)?.execute(params![row, id, option, n]).map(drop))
            };
            self.store.write(keep).await?;
        }
        Ok(())
    }

    pub async fn votes(&self, device: &str, id: &str) -> Result<Vec<Tally>, ApiError> {
        let options = match self.message(device, id).await?.content {
            Some(Content::Poll { options, .. } | Content::Quiz { options, .. }) => options,
            Some(Content::Event { .. }) => ["going", "not_going", "maybe"].map(String::from).into(),
            _ => return Err(ApiError::new(400, "NOT_A_POLL", "This message is not a poll, a quiz or an event.")),
        };
        let sql = "SELECT voter, options FROM votes WHERE device_id = ?1 AND message = ?2 ORDER BY at, voter";
        let rows: Vec<(String, String)> = self
            .store
            .read_now(|c| c.prepare_cached(sql)?.query_map([device, id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect())?;
        let picked: Vec<(String, Vec<String>)> =
            rows.into_iter().map(|(voter, text)| (voter, serde_json::from_str(&text).unwrap_or_default())).collect();
        let sql = "SELECT option, count FROM channel_votes WHERE device_id = ?1 AND message = ?2";
        let counted: BTreeMap<String, u32> = self
            .store
            .read_now(|c| c.prepare_cached(sql)?.query_map([device, id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect())?;
        let count = |option: String| {
            let voters: Vec<String> =
                picked.iter().filter(|(_, all)| all.contains(&option)).map(|(voter, _)| voter.clone()).collect();
            let count = counted.get(&option).map_or(voters.len(), |n| *n as usize);
            Tally { option, count, voters }
        };
        Ok(options.into_iter().map(count).collect())
    }
}
