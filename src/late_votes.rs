//! Votes that arrive before their poll. WhatsApp sends both on their own ways, so after a link or a long time away a vote can
//! be here first. It waits until the poll is stored, and then counts like any other. The same holds for an edit and for a
//! deletion: the phone hands over its newest messages first.

use std::sync::Arc;

use anyhow::Result;
use rusqlite::{Connection, params};

use crate::content::Content;
use crate::core::{Core, now};
use crate::engine::{Change, Inbound};

pub(crate) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS late_votes (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    message TEXT NOT NULL,
    chat TEXT NOT NULL,
    sender TEXT NOT NULL,
    sender_lid TEXT,
    from_me INTEGER NOT NULL,
    name TEXT NOT NULL,
    is_answer INTEGER NOT NULL,
    sealed BLOB NOT NULL,
    nonce BLOB NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (device_id, message, id)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS late_changes (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    message TEXT NOT NULL,
    chat TEXT NOT NULL,
    sender TEXT NOT NULL,
    from_me INTEGER NOT NULL,
    -- What the message says now. Nothing for a deletion.
    content TEXT,
    by_admin INTEGER NOT NULL,
    at INTEGER NOT NULL,
    since INTEGER NOT NULL,
    PRIMARY KEY (device_id, message, id)
) STRICT, WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS late_changes_since ON late_changes (since);
";

/// A poll that did not come within a month does not come any more.
const WAIT: i64 = 30 * 86_400;

pub(crate) fn keep(c: &Connection, device: &str, m: &Inbound) -> rusqlite::Result<bool> {
    let (Some(Change::Vote { target, sealed, nonce }) | Some(Change::Answer { target, sealed, nonce })) = &m.change
    else {
        return Ok(false);
    };
    c.prepare_cached("DELETE FROM late_votes WHERE at < ?1")?.execute([now() - WAIT])?;
    let is_answer = matches!(m.change, Some(Change::Answer { .. }));
    c.prepare_cached(
        "INSERT OR IGNORE INTO late_votes (device_id, id, message, chat, sender, sender_lid, from_me, name, is_answer, sealed,
            nonce, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
    )?
    .execute(params![
        device, m.id, target, m.chat, m.sender, m.sender_lid, m.from_me, m.name, is_answer, sealed, nonce, m.at
    ])
    .map(|rows| rows > 0)
}

/// An edit or a deletion of a message that is not here.
pub(crate) fn wait(c: &Connection, device: &str, m: &Inbound) -> rusqlite::Result<()> {
    let (target, content, by_admin) = match &m.change {
        Some(Change::Edit { target, content }) => {
            let text =
                serde_json::to_string(content).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            (target, Some(text), false)
        }
        Some(Change::Revoke { target, by_admin }) => (target, None, *by_admin),
        _ => return Ok(()),
    };
    c.prepare_cached("DELETE FROM late_changes WHERE since < ?1")?.execute([now() - WAIT])?;
    c.prepare_cached(
        "INSERT OR IGNORE INTO late_changes (device_id, id, message, chat, sender, from_me, content, by_admin, at, since)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
    )?
    .execute(params![device, m.id, target, m.chat, m.sender, m.from_me, content, by_admin, m.at, now()])?;
    Ok(())
}

/// What was changed about this message before it came, oldest first.
pub(crate) fn waited(c: &Connection, device: &str, m: &Inbound) -> rusqlite::Result<Vec<Inbound>> {
    let sql = "SELECT id, sender, from_me, content, by_admin, at FROM late_changes
        WHERE device_id = ?1 AND message = ?2 AND chat = ?3 ORDER BY at, id";
    let changes: Vec<Inbound> = c
        .prepare_cached(sql)?
        .query_map([device, &m.id, &m.chat], |r| {
            let (target, content) = (m.id.clone(), r.get::<_, Option<String>>(3)?);
            let change = match content {
                Some(text) => match serde_json::from_str(&text) {
                    Ok(content) => Change::Edit { target, content },
                    Err(_) => Change::Nothing,
                },
                None => Change::Revoke { target, by_admin: r.get(4)? },
            };
            let (id, sender) = (r.get(0)?, r.get(1)?);
            Ok(Inbound { id, sender, from_me: r.get(2)?, at: r.get(5)?, change: Some(change), ..m.clone() })
        })?
        .collect::<rusqlite::Result<_>>()?;
    if !changes.is_empty() {
        let gone = "DELETE FROM late_changes WHERE device_id = ?1 AND message = ?2 AND chat = ?3";
        c.prepare_cached(gone)?.execute([device, &m.id, &m.chat])?;
    }
    Ok(changes)
}

/// Take exactly the row being counted, in the transaction that records the answer.
pub(crate) fn take(c: &Connection, device: &str, m: &Inbound) -> rusqlite::Result<bool> {
    let Some(Change::Vote { target, .. } | Change::Answer { target, .. }) = &m.change else { return Ok(false) };
    let sql = "DELETE FROM late_votes WHERE device_id = ?1 AND message = ?2 AND id = ?3 AND chat = ?4";
    Ok(c.prepare_cached(sql)?.execute([device, target, &m.id, &m.chat])? != 0)
}

impl Core {
    /// A poll can reach disk just before a restart or while a vote waits to be written.
    pub(crate) async fn count_late(&self, device: &str) -> Result<()> {
        let sql = "SELECT v.id, v.chat, v.sender, v.sender_lid, v.from_me, v.name, v.is_answer, v.sealed, v.nonce,
                          v.at, v.message
                   FROM late_votes v JOIN messages m ON m.device_id = v.device_id AND m.id = v.message AND m.chat = v.chat
                   WHERE v.device_id = ?1 AND (v.message, v.at, v.id) > (?2, ?3, ?4)
                   ORDER BY v.message, v.at, v.id LIMIT 128";
        let mut after = (String::new(), 0_i64, String::new());
        loop {
            let votes: Vec<Inbound> = self.store.read_now(|c| {
                c.prepare_cached(sql)?
                    .query_map(params![device, after.0, after.1, after.2], |r| {
                        let (target, sealed, nonce) = (r.get(10)?, r.get(7)?, r.get(8)?);
                        let change = match r.get(6)? {
                            true => Change::Answer { target, sealed, nonce },
                            false => Change::Vote { target, sealed, nonce },
                        };
                        Ok(Inbound {
                            id: r.get(0)?,
                            chat: r.get(1)?,
                            sender: r.get(2)?,
                            sender_lid: r.get(3)?,
                            from_me: r.get(4)?,
                            name: r.get(5)?,
                            content: Content::Other { kind: "vote".into(), text: None },
                            change: Some(change),
                            reply_to: None,
                            mentions: Vec::new(),
                            username: None,
                            origin: None,
                            raw: None,
                            at: r.get(9)?,
                        })
                    })?
                    .collect()
            })?;
            let Some(last) = votes.last() else { return Ok(()) };
            let Some(Change::Vote { target, .. } | Change::Answer { target, .. }) = &last.change else { return Ok(()) };
            after = (target.clone(), last.at, last.id.clone());
            let more = votes.len() == 128;
            self.receive_batch(device, Arc::new(votes), true).await?;
            if !more {
                return Ok(());
            }
        }
    }
}
