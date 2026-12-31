//! Channels that are followed live. WhatsApp stops sending after a few minutes, so this asks again in time.

use std::sync::Weak;
use std::sync::atomic::Ordering;
use std::time::Duration;

use futures_util::StreamExt;
use rusqlite::params;
use schemars::JsonSchema;
use serde::Serialize;

use crate::core::{ApiError, Core, now};
use crate::ops::types::Address;
use crate::ops::whatsapp::ChannelLive;

/// How long before the end it asks again, and how long it waits after a refusal.
const EARLY: i64 = 30;
const AGAIN: i64 = 300;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct LiveChannel {
    pub channel: String,
    pub since: i64,
    /// When WhatsApp last agreed. Nothing before the first time.
    pub renewed_at: Option<i64>,
    /// When this server asks again.
    pub renews_at: i64,
    /// Why WhatsApp refused the last time.
    pub error: Option<String>,
}

const LIVE: &str = "SELECT channel, since, renewed_at, next_at, error FROM live_channels WHERE device_id = ?1";

/// The user may have stopped it, or another connection may need a new subscription.
fn renewed(
    c: &rusqlite::Connection,
    device: &str,
    channel: &str,
    due: i64,
    result: Result<i64, ApiError>,
) -> rusqlite::Result<usize> {
    let (at, next, error) = match result {
        Ok(next) => (Some(now()), next, None),
        Err(e) => (None, now() + AGAIN, Some(e.message)),
    };
    c.execute(
        "UPDATE live_channels SET renewed_at = coalesce(?4, renewed_at), next_at = ?5, error = ?6
         WHERE device_id = ?1 AND channel = ?2 AND next_at = ?3",
        params![device, channel, due, at, next, error],
    )
}

impl Core {
    pub async fn live_channels(&self, device: &str) -> Result<Vec<LiveChannel>, ApiError> {
        let rows = self.store.read_now(|c| {
            c.prepare_cached(&format!("{LIVE} ORDER BY since, channel"))?
                .query_map([device], |r| {
                    Ok(LiveChannel {
                        channel: r.get(0)?,
                        since: r.get(1)?,
                        renewed_at: r.get(2)?,
                        renews_at: r.get(3)?,
                        error: r.get(4)?,
                    })
                })?
                .collect()
        });
        Ok(rows?)
    }

    async fn live_until(&self, device: &str, channel: &str) -> Result<i64, ApiError> {
        let input = ChannelLive { channel: Address(channel.to_owned()) };
        let seconds = i64::try_from(self.act(device, input).await?.seconds).unwrap_or(i64::MAX);
        Ok(now().saturating_add((seconds - EARLY).max(EARLY)))
    }

    /// Starts now and keeps going until it is stopped, also after a restart.
    pub async fn follow_live(&self, device: &str, channel: &str) -> Result<LiveChannel, ApiError> {
        let next = self.live_until(device, channel).await?;
        let (row, name) = (device.to_owned(), channel.to_owned());
        self.store
            .write(move |c| {
                c.execute(
                    "INSERT INTO live_channels (device_id, channel, since, renewed_at, next_at) VALUES (?1, ?2, ?3, ?3, ?4)
                     ON CONFLICT DO UPDATE SET renewed_at = ?3, next_at = ?4, error = NULL",
                    params![row, name, now(), next],
                )
            })
            .await?;
        self.live_due.notify_one();
        let found = self.live_channels(device).await?.into_iter().find(|l| l.channel == channel);
        found.ok_or_else(|| anyhow::anyhow!("the live channel is gone").into())
    }

    pub async fn stop_live(&self, device: &str, channel: &str) -> Result<(), ApiError> {
        let (row, name) = (device.to_owned(), channel.to_owned());
        let sql = "DELETE FROM live_channels WHERE device_id = ?1 AND channel = ?2";
        match self.store.write(move |c| c.execute(sql, [row, name])).await? {
            0 => Err(ApiError::new(404, "NOT_LIVE", "This channel is not followed live.")),
            _ => Ok(()),
        }
    }

    /// A new connection starts with no live channels, so every one of them is due.
    pub(crate) async fn renew_live(&self, device: &str) -> anyhow::Result<()> {
        let row = device.to_owned();
        let sql = "UPDATE live_channels SET next_at = 0 WHERE device_id = ?1";
        if self.store.write(move |c| c.execute(sql, [row])).await? > 0 {
            self.live_due.notify_one();
        }
        Ok(())
    }

    async fn renew_due(&self) -> anyhow::Result<bool> {
        let sql = "SELECT device_id, channel, next_at FROM live_channels ORDER BY next_at";
        let all: Vec<(String, String, i64)> = self
            .store
            .read(move |c| c.prepare(sql)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect())
            .await?;
        let any = !all.is_empty();
        let due = all.into_iter().filter(|(d, _, next)| *next <= now() && self.is_online(d));
        let mut answers = futures_util::stream::iter(due)
            .map(|(device, channel, due)| async move {
                let Ok(line) = self.line(&device) else { return Ok(0) };
                let turn = line.turn.load(Ordering::Relaxed);
                let answer = self.live_until(&device, &channel).await;
                self.store
                    .write(move |c| {
                        if line.turn.load(Ordering::Relaxed) != turn {
                            return Ok(0);
                        }
                        renewed(c, &device, &channel, due, answer)
                    })
                    .await
            })
            .buffer_unordered(8);
        while let Some(answer) = answers.next().await {
            answer?;
        }
        Ok(any)
    }
}

pub(crate) async fn run(core: Weak<Core>) {
    loop {
        let Some(core) = core.upgrade() else { return };
        let any = core.renew_due().await.unwrap_or_else(|e| {
            tracing::error!(error = %format!("{e:#}"), "could not renew live channels");
            true
        });
        let due = core.live_due.clone();
        // Not held while waiting, so that a server that closes can drop it.
        drop(core);
        let pause = Duration::from_secs(if any { 15 } else { 3600 });
        let _ = tokio::time::timeout(pause, due.notified()).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_late_renewal_cannot_restart_a_stopped_channel() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::store::Store::open(&dir.path().join("wavepost.db")).unwrap();
        store
            .write(|c| {
                c.execute("INSERT INTO devices (id, session, created_at) VALUES ('d', 1, 1)", [])?;
                c.execute(
                    "INSERT INTO live_channels (device_id, channel, since, next_at) VALUES ('d', 'c', 1, 10)",
                    [],
                )?;
                assert_eq!(renewed(c, "d", "c", 10, Ok(20))?, 1);
                assert_eq!(renewed(c, "d", "c", 10, Ok(30))?, 0);
                c.execute("DELETE FROM live_channels", [])?;
                assert_eq!(renewed(c, "d", "c", 20, Ok(40))?, 0);
                Ok(())
            })
            .await
            .unwrap();
    }
}
