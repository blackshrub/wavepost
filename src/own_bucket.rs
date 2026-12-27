//! A bucket of one number's own: a copy of every file of its messages goes there, under a name that people can read.

use std::collections::HashMap;
use std::sync::{Arc, Weak};
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::bucket::{Place, Remote};
use crate::core::{ApiError, Core, now};
use crate::outbox::WITH_FILES;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS device_buckets (
    device_id TEXT PRIMARY KEY REFERENCES devices(id) ON DELETE CASCADE,
    config TEXT NOT NULL,
    since INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS device_bucket_files (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    message TEXT NOT NULL,
    chat TEXT NOT NULL,
    name TEXT NOT NULL,
    gone INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (device_id, message)
) STRICT, WITHOUT ROWID;
";

/// A file that could not go for so long stays only here.
const TRIES_FOR: i64 = 14 * 86_400;
const PAUSE: Duration = Duration::from_secs(if cfg!(debug_assertions) { 1 } else { 15 });

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BucketWish {
    /// The name of the bucket.
    pub bucket: String,
    /// The address of the server, such as `https://minio.example.com`. Amazon S3 when left out.
    #[serde(default)]
    pub endpoint: Option<String>,
    /// Such as `ap-southeast-3`. Your own server rarely needs one.
    #[serde(default)]
    pub region: Option<String>,
    /// In front of the name of every file, such as `whatsapp/shop`.
    #[serde(default)]
    pub prefix: String,
    /// The id of the access key.
    pub key_id: String,
    /// The secret of the access key. Nothing shows it again.
    pub secret: String,
    /// The name of the bucket always stands in the path of the address.
    #[serde(default)]
    pub in_path: bool,
}

impl BucketWish {
    fn open(&self) -> anyhow::Result<Remote> {
        Remote::open(&Place {
            bucket: self.bucket.clone(),
            endpoint: self.endpoint.clone().filter(|e| !e.trim().is_empty()),
            region: self.region.clone().filter(|r| !r.trim().is_empty()),
            prefix: self.prefix.clone(),
            key_id: self.key_id.clone(),
            secret: self.secret.clone(),
            in_path: self.in_path,
        })
    }
}

/// The bucket of a device, without its secret.
#[derive(Debug, Serialize, JsonSchema)]
pub struct OwnBucket {
    pub bucket: Option<String>,
    pub endpoint: Option<String>,
    pub region: Option<String>,
    pub prefix: Option<String>,
    pub key_id: Option<String>,
    /// Files of messages since this moment are copied.
    pub since: Option<i64>,
    /// How many files went there so far.
    pub files: i64,
    /// Why the last copy failed. Missing while all is well.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Why the bucket of a device did not take the last file.
pub(crate) type Troubles = parking_lot::Mutex<HashMap<String, String>>;

struct Due {
    message: String,
    chat: String,
    file: String,
    name: String,
}

fn read(c: &Connection, device: &str) -> rusqlite::Result<Option<(BucketWish, i64)>> {
    let sql = "SELECT unseal(config) AS config, since FROM device_buckets WHERE device_id = ?1";
    let found: Option<(String, i64)> =
        c.prepare_cached(sql)?.query_row([device], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
    Ok(found.and_then(|(text, since)| Some((serde_json::from_str(&text).ok()?, since))))
}

/// The year, the month, the person and the message, so that a person finds a file without a list.
fn named(chat: &str, message: &str, at: i64, mime: &str) -> String {
    let month = jiff::Timestamp::from_second(at).unwrap_or_default().strftime("%Y/%m").to_string();
    let plain = |t: &str| -> String {
        t.chars().map(|c| if c.is_ascii_alphanumeric() || "-_".contains(c) { c } else { '-' }).collect()
    };
    let who = chat.split('@').next().unwrap_or_default();
    format!("{month}/{}/{}.{}", plain(who), plain(message), crate::media::extension(mime))
}

impl Core {
    pub async fn own_bucket(&self, device: &str) -> Result<OwnBucket, ApiError> {
        let row = device.to_owned();
        let (found, files) = self
            .store
            .read(move |c| {
                let sql = "SELECT count(*) FROM device_bucket_files WHERE device_id = ?1 AND gone = 0";
                Ok((read(c, &row)?, c.query_row(sql, [&row], |r| r.get(0))?))
            })
            .await?;
        let error = self.bucket_troubles.lock().get(device).cloned();
        let (wish, since) = found.unzip();
        Ok(OwnBucket {
            bucket: wish.as_ref().map(|w| w.bucket.clone()),
            endpoint: wish.as_ref().and_then(|w| w.endpoint.clone()),
            region: wish.as_ref().and_then(|w| w.region.clone()),
            prefix: wish.as_ref().map(|w| w.prefix.clone()).filter(|p| !p.is_empty()),
            key_id: wish.map(|w| w.key_id),
            since,
            files,
            error,
        })
    }

    /// Only a bucket that takes, gives back and removes a small file is kept.
    pub async fn set_own_bucket(&self, device: &str, wish: BucketWish) -> Result<OwnBucket, ApiError> {
        try_it(&wish).await?;
        let (row, text) = (device.to_owned(), json!(wish).to_string());
        self.store
            .write(move |c| {
                c.execute(
                    "INSERT INTO device_buckets (device_id, config, since) VALUES (?1, seal(?2), ?3)
                     ON CONFLICT DO UPDATE SET config = ?2",
                    params![row, text, now()],
                )
            })
            .await?;
        self.bucket_troubles.lock().remove(device);
        self.own_bucket(device).await
    }

    pub async fn try_own_bucket(&self, device: &str) -> Result<(), ApiError> {
        let row = device.to_owned();
        let none = || ApiError::new(404, "NO_BUCKET", "This device has no bucket of its own.");
        try_it(&self.store.read(move |c| read(c, &row)).await?.ok_or_else(none)?.0).await
    }

    /// The files stay in the bucket.
    pub async fn remove_own_bucket(&self, device: &str) -> Result<(), ApiError> {
        let row = device.to_owned();
        self.store
            .write(move |c| {
                c.execute("DELETE FROM device_bucket_files WHERE device_id = ?1", [&row])?;
                c.execute("DELETE FROM device_buckets WHERE device_id = ?1", [&row])
            })
            .await?;
        self.bucket_troubles.lock().remove(device);
        Ok(())
    }

    async fn fill_buckets(&self) -> anyhow::Result<()> {
        let sql = "SELECT device_id FROM device_buckets";
        let all: Vec<String> =
            self.store.read(|c| c.prepare_cached(sql)?.query_map([], |r| r.get(0))?.collect()).await?;
        for device in all {
            let done = self.fill_bucket(&device).await;
            let mut troubles = self.bucket_troubles.lock();
            match done {
                Ok(()) => drop(troubles.remove(&device)),
                Err(e) => {
                    let text = format!("{e:#}");
                    if troubles.get(&device) != Some(&text) {
                        tracing::warn!(device, error = text, "the bucket of this device does not take its files");
                    }
                    troubles.insert(device, text);
                }
            }
        }
        Ok(())
    }

    async fn fill_bucket(&self, device: &str) -> anyhow::Result<()> {
        let row = device.to_owned();
        let find = move |c: &Connection| {
            let Some((wish, since)) = read(c, &row)? else { return Ok(None) };
            let sql = "SELECT id, chat, created_at, content ->> '$.file.id', coalesce(content ->> '$.file.mime', '')
                FROM messages m WHERE device_id = ?1 AND created_at >= ?2 AND kind IN (SELECT value FROM json_each(?3))
                    AND content ->> '$.file.id' IS NOT NULL
                    AND NOT EXISTS (SELECT 1 FROM device_bucket_files f WHERE f.device_id = ?1 AND f.message = m.id)
                ORDER BY created_at, seq LIMIT 100";
            let from = since.max(now() - TRIES_FOR);
            let due = c
                .prepare_cached(sql)?
                .query_map(params![row, from, json!(WITH_FILES).to_string()], |r| {
                    let (message, chat): (String, String) = (r.get(0)?, r.get(1)?);
                    let name = named(&chat, &message, r.get(2)?, &r.get::<_, String>(4)?);
                    Ok(Due { message, chat, file: r.get(3)?, name })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let sql = "SELECT message, name FROM device_bucket_files WHERE device_id = ?1 AND gone = 1 LIMIT 100";
            let gone = c
                .prepare_cached(sql)?
                .query_map([&row], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
            Ok(Some((wish, due, gone)))
        };
        let Some((wish, due, gone)) = self.store.read(find).await? else { return Ok(()) };
        if due.is_empty() && gone.is_empty() {
            return Ok(());
        }
        let remote = wish.open()?;
        for (message, name) in gone {
            remote.delete(&name).await?;
            let row = device.to_owned();
            let sql = "DELETE FROM device_bucket_files WHERE device_id = ?1 AND message = ?2";
            self.store.write(move |c| c.execute(sql, [row, message])).await?;
        }
        for Due { message, chat, file, name } in due {
            // A file that was removed here in the meantime has nothing left to copy.
            if let Some(path) = self.media.here(&file).await.map_err(|e| anyhow::anyhow!(e.message))? {
                remote.put(&name, &file, &path).await?;
            }
            let row = device.to_owned();
            let sql =
                "INSERT OR IGNORE INTO device_bucket_files (device_id, message, chat, name) VALUES (?1, ?2, ?3, ?4)";
            self.store.write(move |c| c.execute(sql, [row, message, chat, name])).await?;
        }
        Ok(())
    }
}

async fn try_it(wish: &BucketWish) -> Result<(), ApiError> {
    let failed = |e: anyhow::Error| {
        // The words of the settings of the whole server would only confuse here.
        let text = format!("{e:#}").replace("WAVEPOST_S3_", "");
        ApiError::new(422, "BUCKET_REFUSED", format!("The bucket cannot be used: {text}."))
    };
    wish.open().map_err(failed)?.try_it().await.map_err(failed)
}

/// Copies what is new, for ever.
pub async fn run(core: Weak<Core>) {
    loop {
        let Some(here) = core.upgrade() else { return };
        if let Err(e) = here.fill_buckets().await {
            tracing::warn!(error = %e, "could not look for files that go into a bucket");
        }
        drop::<Arc<Core>>(here);
        tokio::time::sleep(PAUSE).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_has_a_name_that_people_can_read() {
        let name = named("6281234567890@s.whatsapp.net", "3EB0/../A", 1_798_329_600, "image/jpeg");
        assert_eq!(name, "2026/12/6281234567890/3EB0----A.jpg");
    }
}
