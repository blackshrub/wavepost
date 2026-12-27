//! Links to stored files that work for a while without a key, for programs that can only follow a link.

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use hmac::{Hmac, KeyInit, Mac};
use rusqlite::OptionalExtension;
use serde::Deserialize;
use serde_json::json;
use sha2::Sha256;

use crate::core::{ApiError, Core, now};

/// How long a link works when nobody says otherwise.
pub const A_DAY: i64 = 86_400;

fn part(text: &str) -> String {
    percent_encoding::utf8_percent_encode(text, percent_encoding::NON_ALPHANUMERIC).to_string().replace("%2E", ".")
}

fn mac(secret: &str, until: i64, id: &str, mime: &str) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("a key of any length works");
    mac.update(format!("{until}\n{id}\n{mime}").as_bytes());
    mac
}

#[derive(Deserialize)]
pub struct Kind {
    #[serde(default, rename = "type")]
    mime: String,
}

pub async fn open(
    State(core): State<Arc<Core>>,
    Path((until, sign, id, name)): Path<(i64, String, String, String)>,
    Query(kind): Query<Kind>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let wrong = || ApiError::new(403, "LINK_INVALID", "This link is not complete, or its time is over.");
    let sign = hex::decode(sign).map_err(|_| wrong())?;
    let secret = core.link_secret().await?;
    if until < now() || mac(&secret, until, &id, &kind.mime).verify_slice(&sign).is_err() {
        return Err(wrong());
    }
    let about = json!({ "id": id, "name": name, "mime": kind.mime });
    Ok(crate::ops::rest::file(&core, &about, &headers).await)
}

impl Core {
    /// Made once and kept with the data, so links survive a restart.
    pub(crate) async fn link_secret(&self) -> Result<String, ApiError> {
        let sql = "SELECT unseal(value) FROM secrets WHERE name = 'links'";
        let known: Option<String> = self.store.read_now(|c| c.query_row(sql, [], |r| r.get(0)).optional())?;
        if let Some(known) = known {
            return Ok(known);
        }
        let made = [uuid::Uuid::new_v4(), uuid::Uuid::new_v4()].map(|u| u.simple().to_string()).concat();
        let kept = self.store.write(move |c| {
            c.execute("INSERT OR IGNORE INTO secrets (name, value) VALUES ('links', seal(?1))", [made])?;
            c.query_row(sql, [], |r| r.get(0))
        });
        Ok(kept.await?)
    }

    /// The path of a link, to put behind the address of this gateway.
    pub async fn file_path(&self, id: &str, name: &str, mime: &str, until: i64) -> Result<String, ApiError> {
        let sign = hex::encode(mac(&self.link_secret().await?, until, id, mime).finalize().into_bytes());
        let name = if name.is_empty() { "file" } else { name };
        Ok(format!("{}/files/{until}/{sign}/{id}/{}?type={}", self.settings.base_path, part(name), part(mime)))
    }

    pub(crate) async fn file_link(&self, home: &str, id: &str, name: &str, mime: &str) -> Result<String, ApiError> {
        let home = home.trim_end_matches('/');
        let home = home.strip_suffix(self.settings.base_path.as_str()).unwrap_or(home);
        Ok(format!("{home}{}", self.file_path(id, name, mime, now() + A_DAY).await?))
    }
}
