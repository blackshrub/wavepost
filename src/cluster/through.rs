//! Important messages whose other way is a number in another shard. The message stays here, with its state and its events.
//! The other shard sends it, and says what it hears about it.

use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::extract::{Path, State};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::whole;
use crate::content::{Content, Extras};
use crate::core::{ApiError, Core, now};
use crate::engine::{LinkEvent, Mark, Outgoing, SendFailure};
use crate::other_way::ImportantTemplate;
use crate::outbox::Due;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS carried_for (
    via TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    chat TEXT NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (via, id)
) STRICT, WITHOUT ROWID;
";

/// A message for a number in another shard.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Parcel {
    device: String,
    id: String,
    chat: String,
    content: Content,
    extras: Extras,
    /// The person wrote to the device in the last hours, so Meta takes any message.
    free: bool,
    template: Option<ImportantTemplate>,
}

/// How it went there.
#[derive(Debug, Serialize, Deserialize)]
pub(super) enum Went {
    Out,
    Later(String),
    Never(String, String),
}

/// What the other number hears about a message that it carried.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum News {
    Ack { id: String, refused: Option<String> },
    Receipt { id: String, chat: String, from: String, lid: Option<String>, mark: Mark, at: i64 },
    Failed { id: String, code: String, reason: String },
}

impl News {
    fn of(event: &LinkEvent) -> Option<Self> {
        match event.clone() {
            LinkEvent::Ack { id, refused } => Some(Self::Ack { id, refused }),
            LinkEvent::Receipt { ids, chat, from, lid, mark, at } if ids.len() == 1 => {
                Some(Self::Receipt { id: ids.into_iter().next()?, chat, from, lid, mark, at })
            }
            _ => None,
        }
    }

    fn id(&self) -> &str {
        match self {
            Self::Ack { id, .. } | Self::Receipt { id, .. } | Self::Failed { id, .. } => id,
        }
    }
}

impl Core {
    /// Hands a message to a number in another shard.
    pub(crate) async fn carry_far(
        &self,
        device: &str,
        via: &str,
        due: &Due,
        free: bool,
        template: Option<ImportantTemplate>,
    ) -> Result<(), SendFailure> {
        let Outgoing { id, chat, content, extras, .. } = due.out.clone();
        let parcel = Parcel { device: device.to_owned(), id, chat, content, extras, free, template };
        match whole::post::<_, Went>(via, "carry", &parcel).await {
            Ok(Went::Out) => Ok(()),
            Ok(Went::Later(reason)) => Err(SendFailure::Retry(reason)),
            Ok(Went::Never(code, reason)) => Err(SendFailure::Permanent { code: whole::word(code), reason }),
            Err(e) => Err(SendFailure::Retry(e.message)),
        }
    }

    /// Takes a message from another shard and sends it through a number of this one.
    async fn carry_for(&self, via: &str, parcel: Parcel) -> anyhow::Result<Went> {
        let Parcel { device, id, chat, content, extras, free, template } = parcel;
        let (number, message, to) = (via.to_owned(), id.clone(), chat.clone());
        let noted = self.store.write(move |c| {
            let sql = "INSERT INTO carried_for (via, id, device_id, chat, at) SELECT ?1, ?2, ?3, ?4, ?5
                WHERE NOT EXISTS (SELECT 1 FROM messages WHERE device_id = ?1 AND id = ?2)
                ON CONFLICT DO UPDATE SET at = excluded.at WHERE device_id = excluded.device_id";
            c.prepare_cached(sql)?.execute(params![number, message, device, to, now()])
        });
        if noted.await? == 0 {
            let why = format!("The device \"{via}\" has a message with this id already.");
            return Ok(Went::Never("MESSAGE_ID_TAKEN".into(), why));
        }
        // No row of this database has the number 0, so nothing is written down about it here.
        let out = Outgoing { id, chat, content, extras, reply: None, raw: None };
        let mut due = Due { out, attempts: 0, seq: 0, claimed_at: now() };
        Ok(match self.send_through(via, &mut due, free, template).await? {
            Ok(()) => Went::Out,
            Err(SendFailure::Retry(reason)) => Went::Later(reason),
            Err(SendFailure::Permanent { code, reason }) => Went::Never(code.into(), reason),
        })
    }

    /// Passes on what a number hears about a message of another shard. True when that is what it was.
    pub(crate) fn is_far_news(&self, via: &str, event: &LinkEvent) -> anyhow::Result<bool> {
        if super::shard().is_none() {
            return Ok(false);
        }
        News::of(event).map_or(Ok(false), |news| self.tell_far(via, news))
    }

    pub(crate) fn tell_far(&self, via: &str, news: News) -> anyhow::Result<bool> {
        if super::shard().is_none() {
            return Ok(false);
        }
        let sql = "SELECT device_id FROM carried_for WHERE via = ?1 AND id = ?2";
        let owner: Option<String> =
            self.store.read_now(|c| c.prepare_cached(sql)?.query_row([via, news.id()], |r| r.get(0)).optional())?;
        let Some(owner) = owner else { return Ok(false) };
        tokio::spawn(async move {
            // The other shard may be on its way to another machine, and the parent waits for it already.
            for wait in [1, 5, 30, 0] {
                match whole::post::<_, Value>(&owner, "news", &news).await {
                    Ok(_) => return,
                    Err(e) if e.status == 404 || wait == 0 => {
                        tracing::warn!(device = owner, error = e.message, "it did not hear about its message");
                        return;
                    }
                    Err(_) => tokio::time::sleep(Duration::from_secs(wait)).await,
                }
            }
        });
        Ok(true)
    }

    async fn hear_news(&self, device: &str, news: News) -> anyhow::Result<()> {
        let event = match news {
            News::Ack { id, refused } => LinkEvent::Ack { id, refused },
            News::Receipt { id, chat, from, lid, mark, at } => {
                LinkEvent::Receipt { ids: vec![id], chat, from, lid, mark, at }
            }
            News::Failed { id, code, reason } => return self.fail_late(device, &id, &code, &reason).await,
        };
        self.handle(device, event).await
    }
}

fn broken(e: impl std::fmt::Display) -> ApiError {
    ApiError::new(500, "FAULT", e.to_string())
}

pub(super) async fn carry(
    State(core): State<Arc<Core>>,
    Path(via): Path<String>,
    Json(parcel): Json<Parcel>,
) -> Result<Json<Went>, ApiError> {
    core.line(&via)?;
    core.carry_for(&via, parcel).await.map(Json).map_err(broken)
}

pub(super) async fn news(
    State(core): State<Arc<Core>>,
    Path(device): Path<String>,
    Json(news): Json<News>,
) -> Result<Json<Value>, ApiError> {
    core.line(&device)?;
    core.hear_news(&device, news).await.map(|()| Json(true.into())).map_err(broken)
}

/// Whether a number of this shard can carry the important messages of another one.
pub(super) async fn is_way(
    State(core): State<Arc<Core>>,
    Path(via): Path<String>,
    Json(()): Json<()>,
) -> Result<Json<bool>, ApiError> {
    core.line(&via)?;
    Ok(Json(core.store.read_now(|c| crate::relay::has_own_way(c, &via)).map_err(broken)?))
}
