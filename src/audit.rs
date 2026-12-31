//! Who did what: every request that changed something, with the key that sent it and how it ended.

use std::net::IpAddr;
use std::sync::Arc;

use rusqlite::{Connection, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::core::{ApiError, Core, now};
use crate::ops::{Caller, Op, Scope};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS audit (
    seq INTEGER PRIMARY KEY,
    at INTEGER NOT NULL,
    key_id TEXT,
    who TEXT NOT NULL,
    address TEXT,
    operation TEXT NOT NULL,
    device_id TEXT,
    about TEXT,
    result TEXT
) STRICT;
CREATE INDEX IF NOT EXISTS audit_at ON audit (at);
";

/// Entries go after this many days. That is long enough to look into something that was noticed late.
const DAYS: i64 = 90;
/// Written together, so that many requests at once cost one write.
const AT_ONCE: usize = 500;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Entry {
    /// Only between the shards of a cluster.
    #[serde(skip_serializing_if = "crate::cluster::is_alone")]
    #[schemars(skip)]
    pub seq: i64,
    /// Unix seconds.
    pub at: i64,
    /// The API key. Nothing for the login of the owner.
    pub key: Option<String>,
    /// The name of the key at that time, or `owner`.
    pub who: String,
    /// The address it came from.
    pub address: Option<String>,
    /// Such as `messages.send`.
    pub operation: String,
    pub device: Option<String>,
    /// What it was done to: the id of a message, a group, a webhook and so on.
    pub about: Option<String>,
    /// The code of the error. Nothing when it went well.
    pub error: Option<String>,
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Asked {
    /// The id of an API key, or `owner`.
    pub key: Option<String>,
    /// Such as `messages.send`, or `messages` for all of that area.
    pub operation: Option<String>,
    /// Only what was done on this device.
    pub device: Option<String>,
    /// Only what was refused or failed.
    pub failed: bool,
    /// Unix seconds.
    pub since: Option<i64>,
    /// Unix seconds.
    pub until: Option<i64>,
    /// Continue from `next_before` of the page you have.
    pub before: Option<i64>,
    /// 1 to 1000, 100 when left out.
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Page {
    /// Newest first.
    pub entries: Vec<Entry>,
    pub next_before: Option<i64>,
}

impl Entry {
    /// Nothing for a request that only reads.
    pub fn of(op: &Op, caller: &Caller, input: &Map<String, Value>) -> Option<Self> {
        if op.scope == Scope::Read {
            return None;
        }
        let text = |name: &str| input.get(name).and_then(Value::as_str).filter(|t| t.len() <= 200).map(str::to_owned);
        Some(Self {
            seq: 0,
            at: now(),
            key: caller.id.clone(),
            who: caller.name.clone(),
            address: caller.address.map(|ip: IpAddr| ip.to_string()),
            operation: op.name.to_owned(),
            device: text("device"),
            about: ["id", "message", "group", "community", "channel", "chat", "to", "contact", "label", "call"]
                .into_iter()
                .find_map(text),
            error: None,
        })
    }

    pub fn ended<T>(mut self, device: &str, result: &Result<Value, T>, code: impl Fn(&T) -> &'static str) -> Self {
        if !device.is_empty() {
            self.device = Some(device.to_owned());
        }
        match result {
            // What was made has its id only now.
            Ok(made) => {
                if let Some(id) = made.get("id").and_then(Value::as_str) {
                    self.about = Some(id.to_owned());
                }
            }
            Err(e) => self.error = Some(code(e).to_owned()),
        }
        self
    }
}

fn keep(c: &Connection, entries: &[Entry]) -> rusqlite::Result<()> {
    let sql = "INSERT INTO audit (at, key_id, who, address, operation, device_id, about, result, seq)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)";
    let mut row = c.prepare_cached(sql)?;
    for e in entries {
        let seq = crate::cluster::next_number(c, "audit")?;
        row.execute(params![e.at, e.key, e.who, e.address, e.operation, e.device, e.about, e.error, seq])?;
    }
    c.prepare_cached("DELETE FROM audit WHERE seq IN (SELECT seq FROM audit WHERE at < ?1 LIMIT 1000)")?
        .execute([now() - DAYS * 86_400])?;
    Ok(())
}

impl Core {
    /// Takes no time from the request: the entries are written together a moment later.
    pub fn note_done(&self, entry: Entry) {
        let mut waiting = self.audit.lock();
        waiting.push(entry);
        if waiting.len() == 1 || waiting.len() == AT_ONCE {
            self.audit_waits.notify_one();
        }
    }

    pub async fn write_audit(&self) -> Result<(), ApiError> {
        // A reader may go away while the writer commits or rolls back the batch.
        let core = self.arc();
        self.finish(async move { core.flush_audit().await }).await
    }

    pub(crate) async fn flush_audit(&self) -> Result<(), ApiError> {
        // Whoever reads the log next waits for lines that somebody else is writing.
        let _writing = self.audit_writing.lock().await;
        let entries = std::mem::take(&mut *self.audit.lock());
        if entries.is_empty() {
            return Ok(());
        }
        let batch = Arc::new(entries);
        let writing = batch.clone();
        if let Err(error) = self.store.write(move |c| keep(c, &writing)).await {
            // Keep the original order through a temporary disk error. Limit memory if the disk stays full.
            const MAX_RETRY: usize = 10_000;
            let mut entries = Arc::unwrap_or_clone(batch);
            let mut waiting = self.audit.lock();
            entries.append(&mut waiting);
            if entries.len() > MAX_RETRY {
                tracing::warn!(lost = entries.len() - MAX_RETRY, "audit entries dropped after repeated write failures");
                entries.truncate(MAX_RETRY);
            }
            *waiting = entries;
            return Err(error.into());
        }
        Ok(())
    }

    pub async fn audit_log(&self, caller: &Caller, asked: Asked) -> Result<Page, ApiError> {
        self.write_audit().await?;
        let limit = asked.limit.unwrap_or(100).clamp(1, 1000);
        // A key for some devices sees what was done to those.
        let devices = (!caller.devices.is_empty()).then(|| serde_json::json!(self.limits_of(caller)).to_string());
        let sql = "SELECT seq, at, key_id, who, address, operation, device_id, about, result FROM audit
            WHERE (?1 IS NULL OR CASE ?1 WHEN 'owner' THEN key_id IS NULL ELSE key_id = ?1 END)
              AND (?2 IS NULL OR operation = ?2 OR substr(operation, 1, length(?2) + 1) = ?2 || '.')
              AND (?3 IS NULL OR device_id = ?3) AND (?4 = 0 OR result IS NOT NULL)
              AND at >= coalesce(?5, 0) AND (?6 IS NULL OR at <= ?6) AND (?7 IS NULL OR seq < ?7)
              AND (?8 IS NULL OR device_id IN (SELECT value FROM json_each(?8)))
            ORDER BY seq DESC LIMIT ?9";
        let entries = self
            .store
            .read(move |c| {
                let values = params![
                    asked.key,
                    asked.operation,
                    asked.device,
                    asked.failed,
                    asked.since,
                    asked.until,
                    asked.before,
                    devices,
                    limit
                ];
                c.prepare_cached(sql)?
                    .query_map(values, |r| {
                        Ok(Entry {
                            seq: r.get(0)?,
                            at: r.get(1)?,
                            key: r.get(2)?,
                            who: r.get(3)?,
                            address: r.get(4)?,
                            operation: r.get(5)?,
                            device: r.get(6)?,
                            about: r.get(7)?,
                            error: r.get(8)?,
                        })
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()
            })
            .await?;
        let next_before = (entries.len() as i64 == limit).then(|| entries.last().map(|e| e.seq)).flatten();
        Ok(Page { entries, next_before })
    }
}

pub async fn run(core: std::sync::Weak<Core>) {
    loop {
        let Some(waits) = core.upgrade().map(|c| c.audit_waits.clone()) else { return };
        // Looks up now and then, so that it ends with the gateway.
        let _ = tokio::time::timeout(std::time::Duration::from_secs(30), waits.notified()).await;
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        let Some(core) = core.upgrade() else { return };
        if let Err(e) = core.write_audit().await {
            tracing::warn!(error = e.message, "could not write down who did what");
        }
    }
}
