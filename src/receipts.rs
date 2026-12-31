//! Who got, read and played a message. A person has one state, but a group and a status have one for each person.

use std::collections::BTreeMap;

use anyhow::Result;
use rusqlite::params;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::json;

use crate::core::{ApiError, Core, now};
use crate::engine::Mark;
use crate::outbox::{DELIVERED, READ, state_name};
use crate::webhook;

/// The rows go with their message.
pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS receipts (
    message INTEGER NOT NULL REFERENCES messages(seq) ON DELETE CASCADE,
    person TEXT NOT NULL,
    delivered_at INTEGER,
    read_at INTEGER,
    played_at INTEGER,
    PRIMARY KEY (message, person)
) STRICT, WITHOUT ROWID;
";

/// One person and how far the message got with them.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Reader {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Unix seconds. Empty when WhatsApp told only a later step.
    pub delivered_at: Option<i64>,
    /// Stays empty for people who switched their read receipts off.
    pub read_at: Option<i64>,
    /// Only for voice notes.
    pub played_at: Option<i64>,
}

#[derive(Debug, Default, Serialize, JsonSchema)]
pub struct Readers {
    /// How many people the message reached, those who read it included.
    pub delivered: usize,
    /// How many people read it. For a status these are its viewers.
    pub read: usize,
    pub played: usize,
    /// The newest first.
    pub people: Vec<Reader>,
}

/// What WhatsApp told about messages of this number.
pub(crate) struct Receipt {
    pub ids: Vec<String>,
    pub chat: String,
    pub from: String,
    pub lid: Option<String>,
    pub mark: Mark,
    pub at: i64,
}

impl Core {
    /// Notes a receipt and tells about it once for each person, also when the message itself is read already.
    pub(crate) async fn receipt(&self, device: &str, r: Receipt) -> Result<()> {
        let from = self.known_as(device, r.from).unwrap_or_default();
        // A later step stands for the earlier ones, which may come after it.
        let (to, field, news, kind, means) = match r.mark {
            Mark::Delivered => (
                DELIVERED,
                "delivered_at",
                "coalesce(delivered_at, read_at, played_at) IS NULL",
                "delivered",
                "means the message was delivered to the device (but the user might not have noticed).",
            ),
            Mark::Read => (
                READ,
                "read_at",
                "coalesce(read_at, played_at) IS NULL",
                "read",
                "the user opened the chat and saw the message.",
            ),
            Mark::Played => {
                (READ, "played_at", "played_at IS NULL", "played", "the user played the voice note or the video.")
            }
        };
        let mut payload = json!({
            "chat_id": r.chat, "is_group": r.chat.ends_with("@g.us"), "from": from,
            "sender_display_name": self.shown(device, &from), "receipt_type": kind, "receipt_type_description": means,
            "at": webhook::rfc3339(r.at),
        });
        if let Some(lid) = r.lid {
            payload["from_lid"] = lid.into();
        }
        let (row, hooks) = (device.to_owned(), self.webhooks.clone());
        let (told, moved, accepted) = self
            .store
            .write(move |c| {
                let (mut told, mut moved, mut accepted) = (Vec::new(), Vec::new(), Vec::new());
                for id in r.ids {
                    if Self::accept(c, &hooks, &row, &id)? {
                        accepted.push(id.clone());
                    }
                    let note = format!(
                        "INSERT INTO receipts (message, person, {field})
                         SELECT seq, ?3, ?4 FROM messages WHERE device_id = ?1 AND id = ?2 AND from_me = 1 AND state >= 2
                         ON CONFLICT DO UPDATE SET {field} = excluded.{field} WHERE {news}"
                    );
                    let known = c.prepare_cached(&note)?.execute(params![row, id, from, r.at])?;
                    let step = "UPDATE messages SET state = ?3, updated_at = ?4, error = NULL, error_code = NULL
                         WHERE device_id = ?1 AND id = ?2 AND from_me = 1 AND state >= 2 AND state < ?3";
                    if c.prepare_cached(step)?.execute(params![row, id, to, now()])? > 0 {
                        moved.push(id.clone());
                    }
                    if known > 0 {
                        told.push(id);
                    }
                }
                if !told.is_empty() {
                    payload["ids"] = json!(told);
                    webhook::enqueue(c, &hooks, &row, "message.ack", &payload)?;
                }
                Ok((told, moved, accepted))
            })
            .await?;
        if !accepted.is_empty() {
            self.answered(device, &accepted);
        }
        if !moved.is_empty() {
            self.tell("message.state", device, moved, json!({ "state": state_name(to) }));
        }
        if !told.is_empty() {
            self.hooks_due.notify_one();
        }
        Ok(())
    }

    /// The people a message reached, and those who read it.
    pub async fn readers(&self, device: &str, id: &str) -> Result<Readers, ApiError> {
        let message = self.message(device, id).await?;
        if !message.from_me {
            let text = "Only messages of this number have receipts. For a message you received, ask its writer.";
            return Err(ApiError::new(400, "NOT_YOUR_MESSAGE", text));
        }
        type Row = (String, [Option<i64>; 3]);
        let sql = "SELECT person, delivered_at, read_at, played_at FROM receipts WHERE message = ?1";
        let rows: Vec<Row> = self
            .store
            .read(move |c| {
                let row = |r: &rusqlite::Row| Ok((r.get(0)?, [r.get(1)?, r.get(2)?, r.get(3)?]));
                c.prepare_cached(sql)?.query_map([message.seq], row)?.collect()
            })
            .await?;
        // One person may have answered under the hidden id first and under the number later.
        let mut people: BTreeMap<String, [Option<i64>; 3]> = BTreeMap::new();
        for (person, times) in rows {
            let all = people.entry(self.known_as(device, person)?).or_default();
            for (kept, new) in all.iter_mut().zip(times) {
                *kept = [*kept, new].into_iter().flatten().min();
            }
        }
        let count = |from: usize| people.values().filter(|times| times[from..].iter().any(Option::is_some)).count();
        let (delivered, read, played) = (count(0), count(1), count(2));
        let mut people: Vec<Reader> = people
            .into_iter()
            .map(|(id, [delivered_at, read_at, played_at])| Reader {
                name: self.name_of(device, &id),
                id,
                delivered_at,
                read_at,
                played_at,
            })
            .collect();
        people.sort_by_key(|p| std::cmp::Reverse(p.played_at.max(p.read_at).max(p.delivered_at)));
        Ok(Readers { delivered, read, played, people })
    }
}
