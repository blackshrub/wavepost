//! A request that comes again with the same `Idempotency-Key` is not done again: it gets the first answer.
//! Messages keep their key with the message itself, for as long as the message is there. See `outbox`.

use std::sync::Arc;

use rusqlite::{OptionalExtension, params};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::core::{ApiError, Core, now};

/// How long an answer is kept.
const KEPT: i64 = 86_400;

/// Who asks for what, and under which key.
pub struct Request {
    /// The caller, the operation, the device and the key in one.
    pub name: String,
    /// What was asked for, to notice a key that is used for something else.
    pub asked: Vec<u8>,
    /// A field that is shown once and never written down.
    pub secret: Option<&'static str>,
}

/// Several texts in one, so that none of them can pass for a part of another.
pub fn digest(parts: &[&str]) -> Vec<u8> {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part);
    }
    hash.finalize().to_vec()
}

impl Core {
    /// Does the work, or gives the answer of the first time. A second request that comes while the first one still
    /// works waits for it. The work goes on when the caller leaves, because the caller will ask again.
    pub async fn once<F>(self: &Arc<Self>, request: Request, work: F) -> Result<Value, ApiError>
    where
        F: Future<Output = Result<Value, ApiError>> + Send + 'static,
    {
        let core = self.clone();
        self.finish(async move {
            let name = request.name.clone();
            let turn = core.repeating.lock().entry(name.clone()).or_default().clone();
            let answer = {
                let _turn = turn.lock().await;
                core.first(request, work).await
            };
            drop(turn);
            let mut all = core.repeating.lock();
            if all.get(&name).is_some_and(|turn| Arc::strong_count(turn) == 1) {
                all.remove(&name);
            }
            answer
        })
        .await
    }

    async fn first<F>(&self, request: Request, work: F) -> Result<Value, ApiError>
    where
        F: Future<Output = Result<Value, ApiError>>,
    {
        let Request { name, asked, secret } = request;
        let sql = "SELECT asked, unseal(answer) FROM repeats WHERE name = ?1 AND at > ?2";
        let found = self.store.read_now(|c| {
            let read = |r: &rusqlite::Row| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, String>(1)?));
            c.prepare_cached(sql)?.query_row(params![name, now() - KEPT], read).optional()
        })?;
        if let Some((before, answer)) = found {
            if before != asked {
                let text = "This idempotency key was already used for a different request.";
                return Err(ApiError::new(409, "IDEMPOTENCY_KEY_REUSED", text));
            }
            if answer.is_empty() {
                return Err(ApiError::new(
                    409,
                    "REQUEST_OUTCOME_UNKNOWN",
                    "The previous request may have succeeded. Check the result before trying again.",
                ));
            }
            return serde_json::from_str(&answer).map_err(|e| anyhow::Error::from(e).into());
        }
        // Reserve the key on disk before changing anything. An empty string cannot be a JSON answer.
        let key = name.clone();
        let reserve = "INSERT OR REPLACE INTO repeats (name, asked, answer, at) VALUES (?1, ?2, seal(''), ?3)";
        self.store.write(move |c| c.execute(reserve, params![key, asked, now()])).await?;
        let answer = match work.await {
            Ok(answer) => answer,
            // A lost reply to a change is not a refusal. Retrying it can create a second group, for example.
            Err(error) if error.code == "WA_NO_ANSWER" => return Err(error),
            Err(error) => {
                // An ordinary refusal can be retried, including with corrected input.
                self.store.write(move |c| c.execute("DELETE FROM repeats WHERE name = ?1", [name])).await?;
                return Err(error);
            }
        };
        let mut kept = answer.clone();
        if let (Some(field), Some(fields)) = (secret, kept.as_object_mut()) {
            fields.remove(field);
        }
        let sql = "UPDATE repeats SET answer = seal(?2), at = ?3 WHERE name = ?1";
        let write = move |c: &rusqlite::Connection| c.execute(sql, params![name, kept.to_string(), now()]);
        if let Err(e) = self.store.write(write).await {
            tracing::warn!(error = %e, "the request succeeded but only its reservation could be kept");
        }
        Ok(answer)
    }

    pub(crate) async fn forget_repeats(&self, at: i64) -> anyhow::Result<()> {
        self.store.write(move |c| c.execute("DELETE FROM repeats WHERE at <= ?1", [at - KEPT])).await?;
        Ok(())
    }
}
