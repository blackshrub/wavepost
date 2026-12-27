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

pub(crate) fn keep(c: &Connection, device: &str, m: &Inbound) -> rusqlite::Result<()> {
    let (Some(Change::Vote { target, sealed, nonce }) | Some(Change::Answer { target, sealed, nonce })) = &m.change
    else {
        return Ok(());
    };
    c.prepare_cached("DELETE FROM late_votes WHERE at < ?1")?.execute([now() - WAIT])?;
    let is_answer = matches!(m.change, Some(Change::Answer { .. }));
    c.prepare_cached(
        "INSERT OR IGNORE INTO late_votes (device_id, id, message, chat, sender, sender_lid, from_me, name, is_answer, sealed,
            nonce, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
    )?
    .execute(params![
        device, m.id, target, m.chat, m.sender, m.sender_lid, m.from_me, m.name, is_answer, sealed, nonce, m.at
    ])?;
    Ok(())
}

/// An edit or a deletion of a message that is not here.
pub(crate) fn wait(c: &Connection, device: &str, m: &Inbound) -> rusqlite::Result<()> {
    let (target, content, by_admin) = match &m.change {
        Some(Change::Edit { target, content }) => (target, serde_json::to_string(content).ok(), false),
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
            let change = match content.and_then(|text| serde_json::from_str(&text).ok()) {
                Some(content) => Change::Edit { target, content },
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

impl Core {
    /// Counts the votes that waited for these messages.
    pub(crate) async fn count_late(&self, device: &str, messages: &[Inbound]) -> Result<()> {
        let asks = |m: &&Inbound| {
            m.change.is_none()
                && matches!(m.content, Content::Poll { .. } | Content::Quiz { .. } | Content::Event { .. })
        };
        for poll in messages.iter().filter(asks) {
            let sql = "SELECT id, chat, sender, sender_lid, from_me, name, is_answer, sealed, nonce, at FROM late_votes
                       WHERE device_id = ?1 AND message = ?2 ORDER BY at, id";
            let votes: Vec<Inbound> = self.store.read_now(|c| {
                c.prepare_cached(sql)?
                    .query_map([device, &poll.id], |r| {
                        let (target, sealed, nonce) = (poll.id.clone(), r.get(7)?, r.get(8)?);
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
            if votes.is_empty() {
                continue;
            }
            Box::pin(self.receive(device, Arc::new(votes))).await?;
            let (device, id) = (device.to_owned(), poll.id.clone());
            let gone = "DELETE FROM late_votes WHERE device_id = ?1 AND message = ?2";
            self.store.write(move |c| c.prepare_cached(gone)?.execute([device, id])).await?;
        }
        Ok(())
    }
}
