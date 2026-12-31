//! One person under all their ids: phone number, hidden id and username. And what you, or the phone, keep on them besides
//! the names.

use std::collections::{BTreeMap, HashSet};

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Map, Value, json};

use crate::core::{ApiError, Core, Message, address, now};
use crate::ops::types::{Blocked, Reported};
use crate::ops::whatsapp::{ContactByUsername, ReportSpam};
use crate::outbox::{MESSAGE, message};

/// A new table instead of new columns, so that a database of an earlier version needs no change.
pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS people_more (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    fields TEXT,
    blocked_at INTEGER,
    phone_note TEXT,
    favorite INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (device_id, id)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS devices_more (
    device_id TEXT PRIMARY KEY REFERENCES devices(id) ON DELETE CASCADE,
    unarchives INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS chats_set (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    chat TEXT NOT NULL,
    PRIMARY KEY (device_id, chat)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS channel_votes (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    message TEXT NOT NULL,
    option TEXT NOT NULL,
    count INTEGER NOT NULL,
    PRIMARY KEY (device_id, message, option)
) STRICT, WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS messages_hidden ON messages (device_id, sender) WHERE sender GLOB '*@lid';
CREATE INDEX IF NOT EXISTS people_lid ON people (device_id, lid) WHERE lid IS NOT NULL;
";

/// Takes every name away in the moment it is written, wherever that happens. The connection that writes keeps these rules,
/// and what an earlier start stored goes too.
pub(crate) const NO_NAMES: &str = "
UPDATE people SET saved_name = NULL, own_name = NULL, username = NULL
    WHERE coalesce(saved_name, own_name, username) IS NOT NULL;
UPDATE chats SET name = NULL WHERE name IS NOT NULL;
CREATE TEMP TRIGGER no_new_name AFTER INSERT ON main.people
    WHEN coalesce(new.saved_name, new.own_name, new.username) IS NOT NULL BEGIN
    UPDATE people SET saved_name = NULL, own_name = NULL, username = NULL
        WHERE device_id = new.device_id AND id = new.id;
END;
CREATE TEMP TRIGGER no_other_name AFTER UPDATE OF saved_name, own_name, username ON main.people
    WHEN coalesce(new.saved_name, new.own_name, new.username) IS NOT NULL BEGIN
    UPDATE people SET saved_name = NULL, own_name = NULL, username = NULL
        WHERE device_id = new.device_id AND id = new.id;
END;
CREATE TEMP TRIGGER no_new_chat_name AFTER INSERT ON main.chats WHEN new.name IS NOT NULL BEGIN
    UPDATE chats SET name = NULL WHERE device_id = new.device_id AND chat = new.chat;
END;
CREATE TEMP TRIGGER no_other_chat_name AFTER UPDATE OF name ON main.chats WHEN new.name IS NOT NULL BEGIN
    UPDATE chats SET name = NULL WHERE device_id = new.device_id AND chat = new.chat;
END;
";

const MOST_FIELDS: usize = 50;
const LONGEST_FIELDS: usize = 16_384;
/// The row that says the list of blocked people was read once. Before that, nobody on it is news.
const LISTED: &str = "";

fn wrong(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

/// The own fields of a person, by the id their messages come under.
pub(crate) fn fields(c: &Connection, device: &str, id: &str) -> rusqlite::Result<Map<String, Value>> {
    let sql = "SELECT fields FROM people_more WHERE device_id = ?1 AND id = ?2";
    let text: Option<Option<String>> = c.prepare_cached(sql)?.query_row([device, id], |r| r.get(0)).optional()?;
    Ok(text.flatten().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default())
}

fn each_field<'a>(all: impl IntoIterator<Item = (&'a String, &'a Value)>) -> Result<(), ApiError> {
    for (name, value) in all {
        if name.trim().is_empty() || name.chars().count() > 60 || name.contains('=') {
            return Err(wrong("fields: a name has 1 to 60 characters and no \"=\"."));
        }
        if value.is_array() || value.is_object() {
            return Err(wrong(format!("fields.{name}: give a text, a number, true, false or null.")));
        }
    }
    Ok(())
}

/// Your own fields, given all at once.
pub(crate) fn check_fields(all: &Map<String, Value>) -> Result<(), ApiError> {
    each_field(all)?;
    if all.len() > MOST_FIELDS || Value::from(all.clone()).to_string().len() > LONGEST_FIELDS {
        return Err(wrong(format!("fields: at most {MOST_FIELDS} fields and {} KB.", LONGEST_FIELDS / 1024)));
    }
    Ok(())
}

/// The phone number and the hidden id of the device itself.
pub(crate) fn own_ids(c: &Connection, device: &str) -> rusqlite::Result<Vec<String>> {
    let sql =
        "SELECT jid, (SELECT lid FROM people p WHERE p.device_id = d.id AND p.id = d.jid) FROM devices d WHERE id = ?1";
    let found: Option<[Option<String>; 2]> =
        c.prepare_cached(sql)?.query_row([device], |r| Ok([r.get(0)?, r.get(1)?])).optional()?;
    Ok(found.into_iter().flatten().flatten().collect())
}

/// Two rows become one when the phone number behind a hidden id comes out: everything kept under the hidden id moves over.
pub(crate) fn same_person(c: &Connection, device: &str, id: &str, lid: &str) -> rusqlite::Result<()> {
    let two = "SELECT EXISTS (SELECT 1 FROM people WHERE device_id = ?1 AND id = ?2)
        OR EXISTS (SELECT 1 FROM chats WHERE device_id = ?1 AND chat = ?2)
        OR EXISTS (SELECT 1 FROM opt_outs WHERE device_id = ?1 AND chat = ?2)
        OR EXISTS (SELECT 1 FROM follow_up_people WHERE device_id = ?1 AND chat = ?2)
        OR EXISTS (SELECT 1 FROM blast_people p JOIN blasts b ON b.id = p.blast_id WHERE b.device_id = ?1 AND p.chat = ?2)
        OR EXISTS (SELECT 1 FROM login_codes WHERE device_id = ?1 AND chat = ?2)
        OR EXISTS (SELECT 1 FROM messages WHERE device_id = ?1 AND chat = ?2)";
    if id == lid || !c.prepare_cached(two)?.query_row([device, lid], |r| r.get::<_, bool>(0))? {
        return Ok(());
    }
    for sql in [
        "UPDATE people SET note = coalesce(people.note, h.note), saved_name = coalesce(people.saved_name, h.saved_name),
            own_name = coalesce(people.own_name, h.own_name), username = coalesce(people.username, h.username)
         FROM people h WHERE people.device_id = ?1 AND people.id = ?2 AND h.device_id = ?1 AND h.id = ?3",
        "INSERT INTO chats SELECT device_id, ?2, name, first_out_at, last_in_at, last_out_at, last_at, unread, archived,
            pinned_at, muted_until, disappearing FROM chats WHERE device_id = ?1 AND chat = ?3
         ON CONFLICT DO UPDATE SET name = coalesce(name, excluded.name), unread = unread + excluded.unread,
            first_out_at = coalesce(min(first_out_at, excluded.first_out_at), first_out_at, excluded.first_out_at),
            last_in_at = coalesce(max(last_in_at, excluded.last_in_at), last_in_at, excluded.last_in_at),
            last_out_at = coalesce(max(last_out_at, excluded.last_out_at), last_out_at, excluded.last_out_at),
            last_at = coalesce(max(last_at, excluded.last_at), last_at, excluded.last_at)",
        "INSERT OR IGNORE INTO chats_set SELECT device_id, ?2 FROM chats_set WHERE device_id = ?1 AND chat = ?3",
        "UPDATE OR IGNORE messages SET chat = ?2 WHERE device_id = ?1 AND chat = ?3",
        "UPDATE messages SET sender = ?2 WHERE device_id = ?1 AND sender = ?3 AND sender GLOB '*@lid'",
        "UPDATE OR IGNORE reactions SET sender = ?2 WHERE device_id = ?1 AND sender = ?3",
        "UPDATE OR IGNORE votes SET voter = ?2 WHERE device_id = ?1 AND voter = ?3",
        "UPDATE calls SET caller = ?2 WHERE device_id = ?1 AND caller = ?3",
        "INSERT INTO opt_outs (device_id, chat, source, at)
            SELECT device_id, ?2, source, at FROM opt_outs WHERE device_id = ?1 AND chat = ?3
            ON CONFLICT DO UPDATE SET source = excluded.source, at = excluded.at WHERE excluded.at > opt_outs.at",
        // Two entries can turn out to be one person after the list was prepared.
        "UPDATE blast_people AS p SET status = 'skipped', error = 'This person is already on the list.'
         WHERE p.chat IN (?2, ?3) AND p.status = 'pending' AND p.blast_id IN (SELECT id FROM blasts WHERE device_id = ?1)
            AND EXISTS (SELECT 1 FROM blast_people q WHERE q.blast_id = p.blast_id AND q.chat IN (?2, ?3)
                AND (q.status IN ('handed', 'sent', 'delivered', 'read') OR (q.status = 'pending' AND q.n < p.n)))",
        "UPDATE blast_people SET chat = ?2 WHERE chat = ?3 AND blast_id IN (SELECT id FROM blasts WHERE device_id = ?1)",
        "UPDATE OR IGNORE follow_up_people SET chat = ?2 WHERE device_id = ?1 AND chat = ?3",
        "UPDATE OR IGNORE login_codes SET chat = ?2 WHERE device_id = ?1 AND chat = ?3",
        "UPDATE OR IGNORE rule_uses SET chat = ?2 WHERE chat = ?3 AND rule_id IN (SELECT id FROM rules WHERE device_id = ?1)",
        "UPDATE OR IGNORE people_more SET id = ?2 WHERE device_id = ?1 AND id = ?3",
    ]
    .into_iter()
    .chain(crate::bot::SAME_PERSON)
    {
        c.prepare_cached(sql)?.execute([device, id, lid])?;
    }
    // What is left was there under the number as well.
    for sql in [
        "DELETE FROM people WHERE device_id = ?1 AND id = ?2",
        "DELETE FROM chats WHERE device_id = ?1 AND chat = ?2",
        "DELETE FROM messages WHERE device_id = ?1 AND chat = ?2",
        "DELETE FROM opt_outs WHERE device_id = ?1 AND chat = ?2",
        "DELETE FROM follow_up_people WHERE device_id = ?1 AND chat = ?2",
        "DELETE FROM people_more WHERE device_id = ?1 AND id = ?2",
    ] {
        c.prepare_cached(sql)?.execute([device, lid])?;
    }
    Ok(())
}

fn row_of(c: &Connection, device: &str, id: &str) -> rusqlite::Result<()> {
    c.prepare_cached("INSERT OR IGNORE INTO people (device_id, id, updated_at) VALUES (?1, ?2, ?3)")?
        .execute(params![device, id, now()])?;
    c.prepare_cached("INSERT OR IGNORE INTO people_more (device_id, id) VALUES (?1, ?2)")?.execute([device, id])?;
    Ok(())
}

impl Core {
    /// The id a person is filed under. A hidden id becomes the phone number as soon as that is known, so one person is
    /// one chat.
    pub fn known_as(&self, device: &str, id: String) -> Result<String, ApiError> {
        if !id.ends_with("@lid") {
            return Ok(id);
        }
        // A number can change hands, so the newest match counts.
        let sql =
            "SELECT id FROM people WHERE device_id = ?1 AND lid = ?2 AND id <> lid ORDER BY updated_at DESC LIMIT 1";
        let found =
            self.store.read_now(|c| c.prepare_cached(sql)?.query_row([device, &id], |r| r.get(0)).optional())?;
        Ok(found.unwrap_or(id))
    }

    /// The chat that somebody means who writes a phone number, a hidden id or a group.
    pub(crate) fn chat_named(&self, device: &str, named: &str) -> Result<String, ApiError> {
        self.known_as(device, address(named)?)
    }

    /// The hidden id of a person, when it is known here.
    pub fn lid_of(&self, device: &str, id: &str) -> Result<Option<String>, ApiError> {
        if id.ends_with("@lid") {
            return Ok(Some(id.to_owned()));
        }
        if !id.ends_with("@s.whatsapp.net") {
            return Ok(None);
        }
        let sql = "SELECT lid FROM people WHERE device_id = ?1 AND id = ?2";
        let found = self.store.read_now(|c| c.prepare_cached(sql)?.query_row([device, id], |r| r.get(0)).optional())?;
        Ok(found.flatten())
    }

    /// Who is meant by an address. A username is asked for each time, because its owner can give it up and another person
    /// can take it.
    pub(crate) async fn person_behind(&self, device: &str, named: &str) -> Result<String, ApiError> {
        let Some(name) = named.strip_prefix('@') else { return self.known_as(device, named.to_owned()) };
        let found = self.act(device, ContactByUsername { username: name.to_owned(), key: None }).await?;
        if found.needs_key {
            let text = format!(
                "The username {named} is protected with a key. Ask its owner for the key, read the id with it (contacts.by_username), and send to that id."
            );
            return Err(ApiError::new(409, "USERNAME_NEEDS_KEY", text));
        }
        let Some(id) = found.id.filter(|_| found.found) else {
            return Err(ApiError::new(404, "USERNAME_NOT_FOUND", format!("Nobody on WhatsApp is called {named}.")));
        };
        self.known_as(device, found.phone.unwrap_or(id))
    }

    /// Changes your own fields of a person. An empty value takes one away.
    pub async fn set_fields(
        &self,
        device: &str,
        id: String,
        new: BTreeMap<String, Value>,
    ) -> Result<Map<String, Value>, ApiError> {
        each_field(&new)?;
        let (row, id) = (device.to_owned(), self.known_as(device, id)?);
        let saved = self.store.write(move |c| {
            let mut all = fields(c, &row, &id)?;
            for (name, value) in new {
                if value.is_null() {
                    all.remove(&name);
                } else {
                    all.insert(name, value);
                }
            }
            let text = Value::from(all.clone()).to_string();
            if all.len() > MOST_FIELDS || text.len() > LONGEST_FIELDS {
                return Ok(None);
            }
            let text = (!all.is_empty()).then_some(text);
            row_of(c, &row, &id)?;
            c.prepare_cached("UPDATE people_more SET fields = ?3 WHERE device_id = ?1 AND id = ?2")?
                .execute(params![row, id, text])?;
            Ok(Some(all))
        });
        let full = format!("fields: at most {MOST_FIELDS} fields and {} KB for one person.", LONGEST_FIELDS / 1024);
        saved.await?.ok_or_else(|| wrong(full))
    }

    /// Takes over the list of blocked people and tells what is new on it.
    pub(crate) async fn note_blocked(&self, device: &str, list: Vec<Blocked>) -> Result<()> {
        let mut now_on: BTreeMap<String, i64> = BTreeMap::new();
        for one in list {
            let id = self.known_as(device, one.id).map_err(|e| anyhow::anyhow!(e.message))?;
            now_on.insert(id, one.blocked_at.map_or_else(now, |at| at as i64));
        }
        let row = device.to_owned();
        let news = self.store.write(move |c| {
            let sql = "SELECT id FROM people_more WHERE device_id = ?1 AND (blocked_at IS NOT NULL OR id = ?2)";
            let mut before: HashSet<String> =
                c.prepare_cached(sql)?.query_map([&row, LISTED], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            let listed = before.remove(LISTED);
            let mut news = Vec::new();
            for (id, at) in &now_on {
                if !before.remove(id) {
                    set_blocked(c, &row, id, Some(*at))?;
                    news.push((id.clone(), true));
                }
            }
            for id in before {
                set_blocked(c, &row, &id, None)?;
                news.push((id, false));
            }
            c.prepare_cached("INSERT OR IGNORE INTO people_more (device_id, id) VALUES (?1, ?2)")?
                .execute([&row, LISTED])?;
            Ok(if listed { news } else { Vec::new() })
        });
        for (id, on) in news.await? {
            self.tell_blocked(device, id, on).await?;
        }
        Ok(())
    }

    /// The same for one person whom this number blocked or let go through an operation.
    pub(crate) async fn note_block(&self, device: &str, id: String, on: bool) -> Result<()> {
        let id = self.known_as(device, id).map_err(|e| anyhow::anyhow!(e.message))?;
        let (row, one) = (device.to_owned(), id.clone());
        let changed = self.store.write(move |c| set_blocked(c, &row, &one, on.then(now)));
        if changed.await? { self.tell_blocked(device, id, on).await } else { Ok(()) }
    }

    async fn tell_blocked(&self, device: &str, id: String, on: bool) -> Result<()> {
        let event = if on { "contact.blocked" } else { "contact.unblocked" };
        self.device_event(device, event, json!({ "id": id })).await
    }

    /// Keeps the note and the favourites of the WhatsApp Business app.
    pub(crate) async fn note_from_phone(&self, device: &str, event: &str, data: &mut Value) -> Result<()> {
        let mut known = |v: &mut Value| -> Result<String> {
            let id = self
                .known_as(device, v.as_str().unwrap_or_default().to_owned())
                .map_err(|e| anyhow::anyhow!(e.message))?;
            *v = id.clone().into();
            Ok(id)
        };
        let row = device.to_owned();
        match event {
            "contact.phone_note" => {
                let (id, note) = (known(&mut data["id"])?, data["note"].as_str().map(str::to_owned));
                self.store
                    .write(move |c| {
                        row_of(c, &row, &id)?;
                        c.execute(
                            "UPDATE people_more SET phone_note = ?3 WHERE device_id = ?1 AND id = ?2",
                            params![row, id, note],
                        )
                    })
                    .await?;
            }
            "contact.favorites" => {
                let ids: Vec<String> = match data["ids"].as_array_mut() {
                    Some(all) => all.iter_mut().map(&mut known).collect::<Result<_>>()?,
                    None => Vec::new(),
                };
                self.store
                    .write(move |c| {
                        c.execute("UPDATE people_more SET favorite = 0 WHERE device_id = ?1 AND favorite", [&row])?;
                        for id in &ids {
                            row_of(c, &row, id)?;
                            c.prepare_cached("UPDATE people_more SET favorite = 1 WHERE device_id = ?1 AND id = ?2")?
                                .execute([&row, id])?;
                        }
                        Ok(())
                    })
                    .await?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Reports a person to WhatsApp with their newest message, as the app does.
    pub async fn report_person(&self, device: &str, contact: String) -> Result<(), ApiError> {
        let contact = self.known_as(device, contact)?;
        let sql = format!(
            "SELECT {MESSAGE} FROM messages WHERE device_id = ?1 AND chat = ?2 AND from_me = 0 AND raw IS NOT NULL
             ORDER BY created_at DESC, seq DESC LIMIT 1"
        );
        let newest =
            self.store.read_now(|c| c.prepare_cached(&sql)?.query_row([device, &contact], message).optional())?;
        let Some(m) = newest else {
            let text = "A report needs a message of this person, and none is stored here.";
            return Err(ApiError::new(409, "NO_KNOWN_MESSAGE", text));
        };
        self.report(device, m, Reported::Person).await
    }

    /// Reports a group with the newest message that somebody else wrote in it.
    pub async fn report_group(&self, device: &str, group: String) -> Result<(), ApiError> {
        let sql = format!(
            "SELECT {MESSAGE} FROM messages WHERE device_id = ?1 AND chat = ?2 AND from_me = 0 AND raw IS NOT NULL
             ORDER BY created_at DESC, seq DESC LIMIT 1"
        );
        let newest =
            self.store.read_now(|c| c.prepare_cached(&sql)?.query_row([device, &group], message).optional())?;
        let text = "A report needs a message that somebody else wrote in this group, and none is stored here.";
        let m = newest.ok_or_else(|| ApiError::new(409, "NO_KNOWN_MESSAGE", text))?;
        self.report(device, m, Reported::Group).await
    }

    pub async fn report(&self, device: &str, m: Message, what: Reported) -> Result<(), ApiError> {
        if m.from_me {
            return Err(ApiError::new(400, "OWN_MESSAGE", "This number wrote the message itself."));
        }
        let raw = self.raw_message(device, &m.id)?;
        let group = m.chat.ends_with("@g.us").then(|| m.chat.clone());
        let group_name = group.as_ref().map(|g| self.shown(device, g));
        let contact = m.sender.unwrap_or(m.chat);
        self.act(device, ReportSpam { contact, id: m.id, at: m.created_at, raw, group, group_name, what })
            .await
            .map(drop)
    }
}

fn set_blocked(c: &Connection, device: &str, id: &str, at: Option<i64>) -> rusqlite::Result<bool> {
    row_of(c, device, id)?;
    let sql = "UPDATE people_more SET blocked_at = ?3
        WHERE device_id = ?1 AND id = ?2 AND (blocked_at IS NULL) = (?3 IS NOT NULL)";
    Ok(c.prepare_cached(sql)?.execute(params![device, id, at])? > 0)
}
