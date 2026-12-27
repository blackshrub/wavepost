//! Everything that happens, live and without gaps. Lasting events have a number and are read from disk in order, so a
//! client that was away names the last number it saw and gets the rest.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use futures_util::{Stream, StreamExt};
use rusqlite::params;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::broadcast::error::RecvError;

use crate::core::{ApiError, Core, Notice, now};
use crate::ops::Caller;

/// Told live only: worthless a minute later, or already part of a stored event.
const PASSING: [&str; 3] = ["device.qr", "device.qr_expired", "message.state"];
const PAGE: i64 = 500;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Event {
    /// Counts up. Nothing for events that are not stored, such as a new QR code.
    pub id: Option<i64>,
    pub event: String,
    pub device: String,
    pub at: i64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<String>,
    pub data: Value,
}

#[derive(Debug, Clone, Default)]
pub struct Filter {
    /// Only these event names, with `message.*` for a group of them.
    pub events: Vec<String>,
    pub device: Option<String>,
}

impl Filter {
    /// From names with commas between them, as they stand in an address.
    pub fn of(events: Option<&str>, device: Option<String>) -> Self {
        let names = events.unwrap_or_default().split(',').map(str::trim).filter(|e| !e.is_empty());
        Self { events: names.map(str::to_owned).collect(), device: device.filter(|d| !d.is_empty()) }
    }

    fn wants(&self, caller: &Caller, event: &str, device: &str) -> bool {
        let named = |w: &String| w.strip_suffix('*').map_or(w == event, |start| event.starts_with(start));
        caller.may_use(device).is_ok()
            && self.device.as_deref().is_none_or(|d| d == device)
            && (self.events.is_empty() || self.events.iter().any(named))
    }
}

struct Reader {
    core: Arc<Core>,
    caller: Caller,
    filter: Filter,
    last: i64,
    ready: VecDeque<Event>,
    notices: tokio::sync::broadcast::Receiver<Arc<Notice>>,
    behind: bool,
}

impl Reader {
    fn catch_up(&mut self) {
        let found = self.core.events_after(self.last, PAGE).unwrap_or_default();
        self.behind = found.len() as i64 == PAGE;
        for event in found {
            self.last = event.id.unwrap_or(self.last);
            if self.filter.wants(&self.caller, &event.event, &event.device) {
                self.ready.push_back(event);
            }
        }
    }

    async fn next(&mut self) -> Option<Event> {
        loop {
            if let Some(event) = self.ready.pop_front() {
                return Some(event);
            }
            if self.behind {
                self.catch_up();
                continue;
            }
            match self.notices.recv().await {
                Ok(n) if PASSING.contains(&n.event) => {
                    // A new state is often stored as an event as well, and nothing else tells of that one.
                    self.behind = n.event == "message.state";
                    if self.filter.wants(&self.caller, n.event, &n.device_id) {
                        self.ready.push_back(Event {
                            id: None,
                            event: n.event.into(),
                            device: n.device_id.clone(),
                            at: now(),
                            ids: n.ids.clone(),
                            data: n.data.clone(),
                        });
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => self.catch_up(),
                Err(RecvError::Closed) => return None,
            }
        }
    }
}

fn event(r: &rusqlite::Row<'_>) -> rusqlite::Result<Event> {
    Ok(Event {
        id: r.get(0)?,
        event: r.get(1)?,
        device: r.get(2)?,
        at: r.get(3)?,
        ids: Vec::new(),
        data: serde_json::from_str(&r.get::<_, String>(4)?).unwrap_or_default(),
    })
}

impl Core {
    pub fn events_after(&self, after: i64, limit: i64) -> Result<Vec<Event>, ApiError> {
        let sql = "SELECT seq, event, device_id, at, data FROM events WHERE seq > ?1 ORDER BY seq LIMIT ?2";
        let found = self
            .store
            .read_now(|c| c.prepare_cached(sql)?.query_map(params![after, limit.clamp(1, 1000)], event)?.collect());
        Ok(found?)
    }

    /// At most `limit` stored events after that one. When there are none, the first that come within `wait`.
    pub async fn events_since(
        self: &Arc<Self>,
        caller: Caller,
        filter: Filter,
        after: Option<i64>,
        limit: usize,
        wait: Duration,
    ) -> Result<Vec<Event>, ApiError> {
        let from = if wait.is_zero() { Some(after.unwrap_or(0)) } else { after };
        // It listens before it reads, so that nothing falls between the two.
        let mut coming = std::pin::pin!(self.events(caller.clone(), filter.clone(), from));
        if let Some(from) = from {
            let found = self.stored_events(caller, filter, from, limit).await?;
            if !found.is_empty() || wait.is_zero() {
                return Ok(found);
            }
        }
        let mut found = Vec::new();
        let until = tokio::time::Instant::now() + wait;
        while found.len() < limit {
            // What belongs together is stored together, so a moment is enough for the rest.
            let until = if found.is_empty() { until } else { tokio::time::Instant::now() + Duration::from_millis(30) };
            match tokio::time::timeout_at(until, coming.next()).await {
                Ok(Some(event)) if event.id.is_some() => found.push(event),
                Ok(Some(_)) => {}
                Ok(None) | Err(_) => break,
            }
        }
        Ok(found)
    }

    async fn stored_events(
        &self,
        caller: Caller,
        filter: Filter,
        after: i64,
        limit: usize,
    ) -> Result<Vec<Event>, ApiError> {
        let sql = "SELECT seq, event, device_id, at, data FROM events WHERE seq > ?1 ORDER BY seq";
        let found = self.store.read(move |c| {
            let mut stored = c.prepare_cached(sql)?;
            let mut rows = stored.query([after])?;
            let mut found = Vec::new();
            while found.len() < limit
                && let Some(row) = rows.next()?
            {
                if filter.wants(&caller, row.get_ref(1)?.as_str()?, row.get_ref(2)?.as_str()?) {
                    found.push(event(row)?);
                }
            }
            Ok(found)
        });
        Ok(found.await?)
    }

    /// Starts after the event `after`, or with whatever happens from now on.
    pub fn events(
        self: &Arc<Self>,
        caller: Caller,
        filter: Filter,
        after: Option<i64>,
    ) -> impl Stream<Item = Event> + use<> {
        // Subscribed before reading, so nothing falls between the two.
        let notices = self.subscribe();
        let newest =
            || self.store.read_now(|c| c.query_row("SELECT coalesce(max(seq), 0) FROM events", [], |r| r.get(0)));
        let last = after.unwrap_or_else(|| newest().unwrap_or(0));
        let over = caller.clone().over();
        let reader = Reader {
            core: self.clone(),
            caller,
            filter,
            last,
            ready: VecDeque::new(),
            notices,
            behind: after.is_some(),
        };
        futures_util::stream::unfold(reader, |mut reader| async { reader.next().await.map(|event| (event, reader)) })
            .take_until(over)
    }
}
