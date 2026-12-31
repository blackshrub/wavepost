//! Follow-ups: a few messages one after the other, each some time after the one before it, that end by themselves when
//! the person answers.

use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::Ordering;

use rusqlite::{Connection, OptionalExtension, Row, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::blast::{Person, RowError};
use crate::content::Content;
use crate::core::{ApiError, Core, now};
use crate::template::{self, Variables};
use crate::webhook;

pub(crate) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS follow_ups (
    id TEXT PRIMARY KEY,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    wish TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS follow_ups_device ON follow_ups (device_id, created_at);
CREATE TABLE IF NOT EXISTS follow_up_people (
    follow_up_id TEXT NOT NULL REFERENCES follow_ups(id) ON DELETE CASCADE,
    device_id TEXT NOT NULL,
    chat TEXT NOT NULL,
    variables TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'waiting',
    sent INTEGER NOT NULL DEFAULT 0,
    next_at INTEGER,
    message_id TEXT,
    error TEXT,
    started_at INTEGER NOT NULL,
    generation INTEGER NOT NULL DEFAULT 0,
    ended_at INTEGER,
    UNIQUE (follow_up_id, chat)
) STRICT;
CREATE INDEX IF NOT EXISTS follow_up_due ON follow_up_people (device_id, next_at) WHERE next_at IS NOT NULL;
CREATE INDEX IF NOT EXISTS follow_up_chat ON follow_up_people (device_id, chat);
CREATE INDEX IF NOT EXISTS follow_up_sending ON follow_up_people (device_id, message_id)
    WHERE status = 'waiting' AND next_at IS NULL;
";

const MOST_STEPS: usize = 20;
const LONGEST_WAIT: i64 = 366 * 86_400;
const MOST_AT_ONCE: usize = 10_000;
/// Seconds between two of them from one number, when many are due together.
const PAUSE: i64 = 5;
/// An answer still counts this long after the last message.
const LATE_ANSWER: i64 = 30 * 86_400;
const DAMAGED: &str = "The saved follow-up could not be read. Save its messages again.";

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "FollowUpStep")]
pub struct Step {
    /// Seconds after the message before it, or after the start. 86400 is a day.
    pub after_seconds: i64,
    /// What to send. `{{name}}` becomes the value of the person.
    pub content: Content,
}

/// A few messages that go to a person one after the other, until the person answers.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "NewFollowUp")]
pub struct Wish {
    pub name: String,
    /// 1 to 20 messages, in their order.
    pub steps: Vec<Step>,
}

/// How many people stand where.
#[derive(Debug, Clone, Default, Serialize, JsonSchema)]
#[schemars(rename = "FollowUpCounts")]
pub struct Counts {
    pub total: i64,
    /// More messages will go to them.
    pub waiting: i64,
    pub answered: i64,
    /// WhatsApp accepted every message and the person has not answered.
    pub completed: i64,
    /// Ended by you, or because the person wants no such messages.
    pub stopped: i64,
    pub failed: i64,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct FollowUp {
    pub id: String,
    #[serde(flatten)]
    pub wish: Wish,
    pub counts: Counts,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Where one person stands in a follow-up.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct FollowUpPerson {
    /// For the next page: `before`.
    pub n: i64,
    pub chat: String,
    /// Their name, when it is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `waiting`, `answered`, `completed`, `stopped`, `opted_out` or `failed`.
    pub status: String,
    /// Messages WhatsApp accepted.
    pub sent: i64,
    pub next_at: Option<i64>,
    pub message_id: Option<String>,
    pub error: Option<String>,
    pub started_at: i64,
    pub ended_at: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, JsonSchema)]
#[schemars(rename = "FollowUpStarted")]
pub struct Started {
    pub started: usize,
    /// Were in the middle of it already. Nothing changed for them.
    pub already: usize,
    pub opted_out: usize,
    /// Why it could not start for somebody, at most 100 of them.
    pub errors: Vec<RowError>,
}

fn bad(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

impl Wish {
    fn check(&self) -> Result<(), ApiError> {
        if self.name.trim().is_empty() || self.name.len() > 200 {
            return Err(bad("name: 1 to 200 characters."));
        }
        if self.steps.is_empty() || self.steps.len() > MOST_STEPS {
            return Err(bad(format!("steps: 1 to {MOST_STEPS} messages.")));
        }
        for (i, step) in self.steps.iter().enumerate() {
            let least = if i == 0 { 0 } else { 60 };
            if !(least..=LONGEST_WAIT).contains(&step.after_seconds) {
                return Err(bad(format!("steps[{i}].after_seconds: {least} to {LONGEST_WAIT}.")));
            }
            step.content.check()?;
        }
        Ok(())
    }
}

fn follow_up(r: &Row) -> rusqlite::Result<FollowUp> {
    let broken = |_| Wish { name: "broken".into(), steps: Vec::new() };
    Ok(FollowUp {
        id: r.get(0)?,
        wish: serde_json::from_str(&r.get::<_, String>(1)?).unwrap_or_else(broken),
        counts: Counts::default(),
        created_at: r.get(2)?,
        updated_at: r.get(3)?,
    })
}

fn counts(c: &Connection, id: &str) -> rusqlite::Result<Counts> {
    let mut all = Counts::default();
    let sql = "SELECT status, count(*) FROM follow_up_people WHERE follow_up_id = ?1 GROUP BY status";
    let mut rows = c.prepare_cached(sql)?;
    let mut rows = rows.query([id])?;
    while let Some(r) = rows.next()? {
        let count: i64 = r.get(1)?;
        all.total += count;
        match r.get_ref(0)?.as_str()? {
            "waiting" => all.waiting = count,
            "answered" => all.answered = count,
            "completed" => all.completed = count,
            "failed" => all.failed = count,
            _ => all.stopped += count,
        }
    }
    Ok(all)
}

/// A waiting person without a date is waiting for WhatsApp's answer. The answer
/// can reach disk on either side of the write that remembers the message id.
pub(crate) fn settle(c: &Connection, hooks: &webhook::Webhooks, device: &str, message: &str) -> rusqlite::Result<()> {
    let sql = "SELECT p.rowid, p.follow_up_id, p.chat, p.sent, f.wish, m.state, m.error
        FROM follow_up_people p JOIN follow_ups f ON f.id = p.follow_up_id
        LEFT JOIN messages m ON m.device_id = p.device_id AND m.id = p.message_id AND m.from_me = 1
        WHERE p.device_id = ?1 AND p.message_id = ?2 AND p.status = 'waiting' AND p.next_at IS NULL";
    let mut find = c.prepare_cached(sql)?;
    let mut rows = find.query([device, message])?;
    let Some(row) = rows.next()? else { return Ok(()) };
    let state = row.get::<_, Option<i64>>(5)?.unwrap_or(crate::outbox::FAILED);
    if matches!(state, 0 | 1) {
        return Ok(());
    }
    let n: i64 = row.get(0)?;
    let id: String = row.get(1)?;
    let chat: String = row.get(2)?;
    let mut sent: i64 = row.get(3)?;
    let mut error: Option<String> = row.get(6)?;
    let mut next = None;
    let status = if state < crate::outbox::ACCEPTED {
        error.get_or_insert_with(|| "The message could not be sent.".into());
        "failed"
    } else {
        sent += 1;
        match serde_json::from_str::<Wish>(&row.get::<_, String>(4)?) {
            Ok(plan) if !plan.steps.is_empty() => match plan.steps.get(sent as usize) {
                Some(step) => {
                    next = Some(now().saturating_add(step.after_seconds));
                    "waiting"
                }
                None => "completed",
            },
            _ => {
                error = Some(DAMAGED.into());
                "failed"
            }
        }
    };
    c.execute(
        "UPDATE follow_up_people SET sent = ?2, status = ?3, next_at = ?4, error = ?5, ended_at = ?6 WHERE rowid = ?1",
        params![n, sent, status, next, error, next.is_none().then(now)],
    )?;
    if next.is_none() {
        let about = json!({ "id": id, "chat_id": chat, "status": status, "sent": sent });
        webhook::enqueue(c, hooks, device, "follow_up.ended", &about)?;
    }
    Ok(())
}

/// Somebody wrote, reacted or voted. Returns the follow-ups that end by it.
pub(crate) fn answered(c: &Connection, device: &str, chat: &str, at: i64) -> rusqlite::Result<Vec<Value>> {
    let sql = "UPDATE follow_up_people SET status = 'answered', next_at = NULL, ended_at = ?4
        WHERE device_id = ?1 AND chat = ?2 AND started_at <= ?3
            AND (status = 'waiting' OR status = 'completed' AND ended_at > ?3 - ?5)
        RETURNING follow_up_id, sent";
    c.prepare_cached(sql)?
        .query_map(params![device, chat, at, now(), LATE_ANSWER], |r| {
            Ok(json!({ "id": r.get::<_, String>(0)?, "chat_id": chat, "sent": r.get::<_, i64>(1)? }))
        })?
        .collect()
}

/// The names of these chats, for the places in a text.
pub(crate) fn name_them(core: &Core, device: &str, people: &mut [(String, Variables)]) -> Result<(), ApiError> {
    let without = |v: &Variables| template::value(v, "name").is_none();
    let ids: Vec<&String> = people.iter().filter(|(_, v)| without(v)).map(|(chat, _)| chat).collect();
    if ids.is_empty() {
        return Ok(());
    }
    let ids = json!(ids).to_string();
    let known = core.store.read_now(|c| crate::outbox::names_of(c, device, &ids))?;
    for (chat, variables) in people {
        if without(variables)
            && let Some(name) = known.get(chat)
        {
            variables.insert("name".into(), name.clone());
        }
    }
    Ok(())
}

impl Core {
    pub async fn follow_ups(&self, device: &str) -> Result<Vec<FollowUp>, ApiError> {
        let device = device.to_owned();
        let found = self.store.read(move |c| {
            let sql = "SELECT id, wish, created_at, updated_at FROM follow_ups WHERE device_id = ?1
                ORDER BY created_at DESC LIMIT 200";
            let mut all: Vec<FollowUp> =
                c.prepare_cached(sql)?.query_map([device], follow_up)?.collect::<rusqlite::Result<_>>()?;
            for one in &mut all {
                one.counts = counts(c, &one.id)?;
            }
            Ok(all)
        });
        Ok(found.await?)
    }

    pub fn follow_up(&self, device: &str, id: &str) -> Result<FollowUp, ApiError> {
        let found = self.store.read_now(|c| {
            let sql = "SELECT id, wish, created_at, updated_at FROM follow_ups WHERE device_id = ?1 AND id = ?2";
            let Some(mut one) = c.prepare_cached(sql)?.query_row([device, id], follow_up).optional()? else {
                return Ok(None);
            };
            one.counts = counts(c, id)?;
            Ok(Some(one))
        })?;
        found.ok_or_else(|| ApiError::new(404, "FOLLOW_UP_NOT_FOUND", "There is no follow-up with this id."))
    }

    /// With an id it takes the place of that one. Who is in the middle of it goes on with the new messages.
    pub async fn save_follow_up(&self, device: &str, id: Option<String>, mut wish: Wish) -> Result<FollowUp, ApiError> {
        self.line(device)?;
        wish.check()?;
        if let Some(id) = &id {
            self.follow_up(device, id)?;
        }
        for step in &mut wish.steps {
            self.keep_files(&mut step.content).await?;
        }
        let id = id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let (row, device_id) = (id.clone(), device.to_owned());
        let text = serde_json::to_string(&wish).map_err(anyhow::Error::from)?;
        self.store
            .write(move |c| {
                c.execute(
                    "INSERT INTO follow_ups (id, device_id, wish, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)
                     ON CONFLICT DO UPDATE SET wish = ?3, updated_at = ?4",
                    params![row, device_id, text, now()],
                )
            })
            .await?;
        self.follow_up(device, &id)
    }

    pub async fn remove_follow_up(&self, device: &str, id: &str) -> Result<(), ApiError> {
        self.follow_up(device, id)?;
        let id = id.to_owned();
        self.store.write(move |c| c.execute("DELETE FROM follow_ups WHERE id = ?1", [id])).await?;
        Ok(())
    }

    /// Starts it for these people. `last` is the message it follows, when there is one.
    pub async fn start_follow_up(
        &self,
        device: &str,
        id: &str,
        people: Vec<Person>,
        last: Option<String>,
    ) -> Result<Started, ApiError> {
        let wish = self.follow_up(device, id)?.wish;
        if wish.steps.is_empty() {
            return Err(bad("The saved follow-up could not be read. Save its messages again."));
        }
        let steps = wish.steps;
        if people.is_empty() || people.len() > MOST_AT_ONCE {
            return Err(bad(format!("Give 1 to {MOST_AT_ONCE} people.")));
        }
        let mut done = Started::default();
        let mut wrong = |row: usize, phone: String, e: ApiError| {
            if done.errors.len() < 100 {
                done.errors.push(RowError { row, phone, error: e.message });
            }
        };
        let (mut rows, mut ready) = (Vec::new(), Vec::new());
        for (i, person) in people.into_iter().enumerate() {
            match self.chat_named(device, &person.to) {
                Ok(chat) if chat.ends_with("@s.whatsapp.net") || chat.ends_with("@lid") => {
                    rows.push(i + 1);
                    ready.push((chat, person.variables));
                }
                Ok(_) => wrong(i + 1, person.to, bad("A follow-up goes to a person, not to a group.")),
                Err(e) => wrong(i + 1, person.to, e),
            }
        }
        name_them(self, device, &mut ready)?;
        let mut fits = Vec::new();
        for (row, (chat, mut variables)) in rows.into_iter().zip(ready) {
            let phone = chat.split('@').next().unwrap_or_default().to_owned();
            variables.entry("phone".into()).or_insert(phone);
            match steps.iter().try_for_each(|s| template::fill(&s.content, &variables)?.check()) {
                Ok(()) => fits.push((chat, serde_json::to_string(&variables).unwrap_or_default())),
                Err(e) => wrong(row, chat, e),
            }
        }
        let (row, device_id, first) = (id.to_owned(), device.to_owned(), steps[0].after_seconds);
        let (started, already, opted_out) = self
            .store
            .write(move |c| {
                let mut out = c.prepare_cached("SELECT EXISTS (SELECT 1 FROM opt_outs WHERE device_id = ?1 AND chat = ?2)")?;
                let mut add = c.prepare_cached(
                    "INSERT INTO follow_up_people (follow_up_id, device_id, chat, variables, next_at, message_id, started_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                     ON CONFLICT (follow_up_id, chat) DO UPDATE SET variables = ?4, status = 'waiting', sent = 0, next_at = ?5,
                        message_id = ?6, error = NULL, started_at = ?7, generation = generation + 1, ended_at = NULL
                        WHERE status <> 'waiting' AND (?6 IS NULL OR message_id IS NOT ?6)",
                )?;
                let (mut started, mut already, mut opted_out) = (0, 0, 0);
                for (chat, variables) in &fits {
                    if out.query_row([&device_id, chat], |r| r.get(0))? {
                        opted_out += 1;
                        continue;
                    }
                    match add.execute(params![row, device_id, chat, variables, now() + first, last, now()])? {
                        0 => already += 1,
                        _ => started += 1,
                    }
                }
                Ok((started, already, opted_out))
            })
            .await?;
        self.clock.notify_one();
        Ok(Started { started, already, opted_out, ..done })
    }

    /// Ends it for these people, or for everyone who still waits. Returns how many.
    pub async fn stop_follow_up(&self, device: &str, id: &str, to: Option<Vec<String>>) -> Result<usize, ApiError> {
        self.follow_up(device, id)?;
        let chats: Option<HashSet<String>> =
            to.map(|all| all.iter().map(|one| self.chat_named(device, one)).collect::<Result<_, _>>()).transpose()?;
        let (id, chats) = (id.to_owned(), chats.map(|all| json!(all).to_string()));
        let ended = self.store.write(move |c| {
            c.execute(
                "UPDATE follow_up_people SET status = 'stopped', next_at = NULL, ended_at = ?2
                 WHERE follow_up_id = ?1 AND status = 'waiting' AND (?3 IS NULL OR chat IN (SELECT value FROM json_each(?3)))",
                params![id, now(), chats],
            )
        });
        Ok(ended.await?)
    }

    pub async fn follow_up_people(
        &self,
        device: &str,
        id: &str,
        status: Option<String>,
        before: Option<i64>,
        limit: u32,
    ) -> Result<Vec<FollowUpPerson>, ApiError> {
        self.follow_up(device, id)?;
        let (id, device) = (id.to_owned(), device.to_owned());
        let found = self.store.read(move |c| {
            let sql = "SELECT rowid, chat, status, sent, next_at, message_id, error, started_at, ended_at
                FROM follow_up_people WHERE follow_up_id = ?1 AND (?2 IS NULL OR status = ?2) AND (?3 IS NULL OR rowid < ?3)
                ORDER BY rowid DESC LIMIT ?4";
            let mut all: Vec<FollowUpPerson> = c
                .prepare_cached(sql)?
                .query_map(params![id, status, before, limit.clamp(1, 500)], |r| {
                    Ok(FollowUpPerson {
                        n: r.get(0)?,
                        chat: r.get(1)?,
                        name: None,
                        status: r.get(2)?,
                        sent: r.get(3)?,
                        next_at: r.get(4)?,
                        message_id: r.get(5)?,
                        error: r.get(6)?,
                        started_at: r.get(7)?,
                        ended_at: r.get(8)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?;
            let ids = json!(all.iter().map(|p| &p.chat).collect::<Vec<_>>()).to_string();
            let mut names: BTreeMap<String, String> = crate::outbox::names_of(c, &device, &ids)?;
            all.iter_mut().for_each(|p| p.name = names.remove(&p.chat));
            Ok(all)
        });
        Ok(found.await?)
    }

    /// One message for each number that has something due. Returns when the next one is.
    pub(crate) async fn run_follow_ups(&self) -> anyhow::Result<Option<i64>> {
        let sql = "SELECT device_id, min(next_at) FROM follow_up_people WHERE next_at IS NOT NULL GROUP BY device_id";
        let due: Vec<(String, i64)> = self
            .store
            .read(move |c| c.prepare_cached(sql)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect())
            .await?;
        let mut next: Option<i64> = None;
        for (device, at) in due {
            let Ok(line) = self.line(&device) else { continue };
            let mut at = at.max(line.follow_up_at.load(Ordering::Relaxed));
            if at <= now() {
                at = now() + self.next_follow_up(&device).await?;
                line.follow_up_at.store(at, Ordering::Relaxed);
            }
            next = Some(next.map_or(at, |n| n.min(at)));
        }
        Ok(next)
    }

    /// Sends what is due first and says how many seconds the number rests.
    async fn next_follow_up(&self, device: &str) -> anyhow::Result<i64> {
        if !self.is_online(device) {
            return Ok(15);
        }
        if let Ok(d) = self.device(device).await
            && let Some(until) = d.restricted_until
        {
            return Ok((until - now()).clamp(60, 3600));
        }
        if let Some(opens) = self.device_settings(device).ok().and_then(|own| own.opens(now())) {
            return Ok((opens - now()).clamp(15, 3600));
        }
        type Due = (i64, String, String, String, i64, i64, String, bool, i64);
        let row = device.to_owned();
        let sql = "SELECT p.rowid, p.follow_up_id, p.chat, p.variables, p.sent, p.started_at, f.wish,
                EXISTS (SELECT 1 FROM messages m WHERE m.device_id = p.device_id AND m.id = p.message_id AND m.state = -1),
                p.generation
            FROM follow_up_people p JOIN follow_ups f ON f.id = p.follow_up_id
            WHERE p.device_id = ?1 AND p.next_at <= ?2 AND p.status = 'waiting'
                AND NOT EXISTS (SELECT 1 FROM messages m WHERE m.device_id = p.device_id AND m.id = p.message_id AND m.state IN (0,1))
            ORDER BY p.next_at, p.rowid LIMIT 1";
        let due: Option<Due> = self
            .store
            .read(move |c| {
                let all = |r: &Row| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                    ))
                };
                c.prepare_cached(sql)?.query_row(params![row, now()], all).optional()
            })
            .await?;
        let Some((n, id, chat, variables, sent, started, wish, lost, generation)) = due else { return Ok(PAUSE) };
        let steps = serde_json::from_str::<Wish>(&wish).map(|plan| plan.steps).unwrap_or_default();
        let end = |status, error: Option<String>| (status, None, error);
        // Somebody may have taken messages out in the meantime.
        let result = match steps.get(sent as usize) {
            _ if steps.is_empty() => end("failed", Some(DAMAGED.into())),
            _ if lost => end("failed", Some("The message before this one did not arrive.".into())),
            None => end("completed", None),
            Some(step) => {
                // Preserve pre-upgrade keys. A second start can be within the same second as the first.
                let mut key = format!("follow_up:{id}:{chat}:{started}:{sent}");
                if generation > 0 {
                    key.push_str(&format!(":{generation}"));
                }
                let content = serde_json::to_string(&step.content)?;
                let row = id.clone();
                let due: crate::schedule::Due = Box::new(move |c| {
                    c.prepare_cached(
                        "SELECT EXISTS (SELECT 1 FROM follow_up_people p JOIN follow_ups f ON f.id = p.follow_up_id
                        WHERE p.rowid = ?1 AND p.follow_up_id = ?2 AND p.status = 'waiting' AND p.generation = ?3
                        AND p.sent = ?4 AND p.started_at = ?5 AND f.wish = ?6)",
                    )?
                    .query_row(params![n, row, generation, sent, started, wish], |r| r.get(0))
                });
                match self
                    .send_one(device, key, &chat, &variables, &content, false, json!({ "follow_up": id }), due)
                    .await
                {
                    Ok(Some(message)) => ("waiting", Some(message), None),
                    Ok(None) => end("opted_out", None),
                    Err(e) if crate::schedule::try_later(&e) => {
                        tracing::warn!(device, follow_up = id, error = e.message, "a follow-up waits a moment");
                        return Ok(15);
                    }
                    Err(e) => end("failed", Some(e.message)),
                }
            }
        };
        let (device, hooks) = (device.to_owned(), self.webhooks.clone());
        let (status, message, error) = result;
        let ended = message.is_none().then(now);
        let changed = self.store.write(move |c| {
            // Whoever answered in this very moment keeps that state.
            let changed = c.execute(
                "UPDATE follow_up_people SET status = ?2, next_at = NULL, message_id = coalesce(?3, message_id),
                    error = ?4, ended_at = ?5 WHERE rowid = ?1 AND status = 'waiting' AND follow_up_id = ?6
                    AND generation = ?7 AND sent = ?8 AND started_at = ?9 AND next_at IS NOT NULL",
                params![n, status, message, error, ended, id, generation, sent, started],
            )?;
            if changed > 0 {
                if let Some(message) = message {
                    settle(c, &hooks, &device, &message)?;
                } else {
                    let about = json!({ "id": id, "chat_id": chat, "status": status, "sent": sent });
                    webhook::enqueue(c, &hooks, &device, "follow_up.ended", &about)?;
                }
            }
            Ok(changed)
        });
        if changed.await? > 0 {
            self.hooks_due.notify_one();
        }
        Ok(crate::blast::spread(PAUSE))
    }
}
