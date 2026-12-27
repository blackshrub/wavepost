//! Who may use the API: the owner's secrets from the configuration, and API keys with permissions and devices.

use std::borrow::Cow;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use axum::extract::ConnectInfo;
use axum::http::{Extensions, HeaderMap, header};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use parking_lot::{Mutex, RwLock};
use rusqlite::{OptionalExtension, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::watch;

use crate::core::{ApiError, Core, now};
use crate::https::Visitor;
use crate::limits::{self, Bound, Limits};
use crate::ops::{Caller, Scope};
use crate::session::Sessions;
use crate::store::Store;

pub(crate) type Hash = [u8; 32];

struct Known {
    id: Option<String>,
    caller: Caller,
    expires_at: Option<i64>,
    /// When it was used last, in seconds. 0 for never.
    used: AtomicI64,
    /// Lives as long as the key does, see `Caller::over`.
    _here: Option<watch::Sender<()>>,
}

/// A shorter secret can be guessed, a longer one cannot, and whoever has one never waits here.
const LONG: usize = 24;
/// Wrong secrets that one address may send in a minute.
const GUESSES: u32 = 10;
/// The same for a proxy that everybody comes through. Whoever writes the header of a proxy could name a new address
/// each time.
const GUESSES_OF_PROXY: u32 = 100;

/// Where a request comes from: the address at the other end, and the one that a proxy next to it named.
#[derive(Debug, Clone, Copy)]
pub(crate) struct From {
    peer: IpAddr,
    named: Option<IpAddr>,
}

/// Nothing when the server was started in a way that does not tell, as the tests do.
pub(crate) fn from(extensions: &Extensions, headers: &HeaderMap) -> Option<From> {
    let peer = extensions.get::<ConnectInfo<Visitor>>()?.0.0.ip().to_canonical();
    let near = match peer {
        IpAddr::V4(ip) => ip.is_loopback() || ip.is_private(),
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local(),
    };
    // The last address is the one that the proxy itself saw. Those before it are what the caller claims.
    let said = headers.get_all("x-forwarded-for").into_iter().next_back().and_then(|v| v.to_str().ok());
    let named = said.and_then(|v| v.rsplit(',').next()?.trim().parse::<IpAddr>().ok()).filter(|_| near);
    Some(From { peer, named })
}

/// Different wrong secrets by address in the last minute. A program that sends the same wrong one again and again is
/// not guessing.
#[derive(Default)]
struct Guesses(Mutex<HashMap<(bool, IpAddr), Tried>>);

struct Tried {
    times: u32,
    since: Instant,
    last: Hash,
}

impl Guesses {
    /// Somebody with IPv6 has more addresses than there are guesses, so a whole network counts as one.
    fn counted(from: From) -> impl Iterator<Item = ((bool, IpAddr), u32)> {
        let whole = |ip: IpAddr| match ip.to_canonical() {
            IpAddr::V6(ip) => IpAddr::V6((u128::from(ip) >> 64 << 64).into()),
            v4 => v4,
        };
        let proxy = from.named.map(|_| ((true, whole(from.peer)), GUESSES_OF_PROXY));
        [Some(((false, whole(from.named.unwrap_or(from.peer))), GUESSES)), proxy].into_iter().flatten()
    }

    /// Seconds until the next try.
    fn wait(&self, from: From) -> Option<u64> {
        let all = self.0.lock();
        let left = |(who, most)| {
            let tried = all.get(&who)?;
            let left = Duration::from_secs(60).checked_sub(tried.since.elapsed()).filter(|_| tried.times >= most)?;
            Some(left.as_secs() + 1)
        };
        Self::counted(from).filter_map(left).max()
    }

    fn wrong(&self, from: From, last: Hash) {
        let over = |tried: &Tried| tried.since.elapsed().as_secs() >= 60;
        let mut all = self.0.lock();
        // What is over goes, so that the list stays as short as the last minute.
        if all.len() > 1000 {
            all.retain(|_, tried| !over(tried));
        }
        for (who, _) in Self::counted(from) {
            let new = || Tried { times: 1, since: Instant::now(), last };
            match all.get_mut(&who) {
                Some(tried) if over(tried) => *tried = new(),
                Some(tried) if tried.last == last => {}
                Some(tried) => (tried.times, tried.last) = (tried.times + 1, last),
                None => drop(all.insert(who, new())),
            }
        }
    }
}

/// The answer to somebody who guesses. It does not say whether this one was right.
#[derive(Debug)]
pub(crate) struct Wait(u64);

impl Wait {
    pub fn error(&self) -> ApiError {
        let text = format!("Too many wrong passwords from your address. Try again in {} s.", self.0);
        ApiError::new(429, "TOO_MANY_TRIES", text)
    }
}

impl IntoResponse for Wait {
    fn into_response(self) -> Response {
        ([(header::RETRY_AFTER, self.0.to_string())], self.error()).into_response()
    }
}

/// The secrets of a request. `Authorization` comes first, and then the headers that other gateways use.
fn given(headers: &HeaderMap) -> impl Iterator<Item = Cow<'_, str>> {
    let text = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).map(str::trim).filter(|v| !v.is_empty());
    let own = text("authorization").and_then(|value| match value.split_once(' ') {
        Some((scheme, key)) if scheme.eq_ignore_ascii_case("bearer") => Some(Cow::Borrowed(key.trim())),
        Some((scheme, pair)) if scheme.eq_ignore_ascii_case("basic") => {
            let pair = base64::prelude::BASE64_STANDARD.decode(pair.trim()).ok()?;
            String::from_utf8(pair).ok().map(Cow::Owned)
        }
        _ => Some(Cow::Borrowed(value)),
    });
    let page = text("sec-websocket-protocol").and_then(|list| {
        let (name, key) = list.split_once(',')?;
        (name.trim() == crate::http::PROTOCOL).then(|| Cow::Borrowed(key.trim()))
    });
    own.into_iter().chain(page).chain(["x-api-key", "apikey", "token"].into_iter().filter_map(text).map(Cow::Borrowed))
}

/// Holds hashes only. Looking up a hash does not leak the secret through timing.
#[derive(Default)]
pub struct Access {
    known: RwLock<HashMap<Hash, Known>>,
    guesses: Guesses,
    /// Browsers that signed in, see `session.rs`.
    pub(crate) sessions: Sessions,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Key {
    pub id: String,
    pub name: String,
    pub permissions: Vec<Scope>,
    /// The only devices this key may use. Empty means all.
    pub devices: Vec<String>,
    pub created_at: i64,
    pub expires_at: Option<i64>,
    /// What it may send, for a key that may not send everything.
    pub limits: Option<Limits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct NewKey {
    #[serde(flatten)]
    pub key: Key,
    /// Shown once. Only a hash is stored.
    pub secret: String,
}

pub(crate) fn hash(secret: &str) -> Hash {
    Sha256::digest(secret).into()
}

fn key(r: &rusqlite::Row) -> rusqlite::Result<(Hash, Key)> {
    let list = |text: String| serde_json::from_str(&text).unwrap_or_default();
    let permissions: String = r.get(3)?;
    let found = Key {
        id: r.get(1)?,
        name: r.get(2)?,
        permissions: serde_json::from_str(&permissions).unwrap_or_default(),
        devices: list(r.get(4)?),
        created_at: r.get(5)?,
        expires_at: r.get(6)?,
        limits: None,
        last_used_at: r.get(7)?,
    };
    Ok((r.get(0)?, found))
}

const KEY: &str = "hash, id, name, scopes, devices, created_at, expires_at";
const USED: &str = "(SELECT at FROM key_uses WHERE key_id = keys.id)";

impl Access {
    pub async fn open(store: &Store, owner: &[String]) -> anyhow::Result<Self> {
        let mut access = Self::default();
        // An empty secret would let in everybody who sends no password.
        for secret in owner.iter().filter(|s| !s.trim().is_empty() && !s.ends_with(':')) {
            let used = AtomicI64::new(0);
            let known = Known { id: None, caller: Caller::owner(), expires_at: None, used, _here: None };
            access.known.write().insert(hash(secret), known);
        }
        for (hash, key) in Self::rows(store).await? {
            access.learn(hash, &key);
        }
        access.sessions.open(store).await?;
        Ok(access)
    }

    async fn rows(store: &Store) -> anyhow::Result<Vec<(Hash, Key)>> {
        store
            .read(|c| {
                let mut found: Vec<(Hash, Key)> = c
                    .prepare(&format!("SELECT {KEY}, {USED} FROM keys ORDER BY created_at DESC, rowid DESC"))?
                    .query_map([], key)?
                    .collect::<rusqlite::Result<_>>()?;
                for (_, key) in &mut found {
                    key.limits = limits::of(c, &key.id)?;
                }
                Ok(found)
            })
            .await
    }

    fn learn(&self, hash: Hash, key: &Key) {
        let bound = |limits| Arc::new(Bound { key: key.id.clone(), name: key.name.clone(), limits });
        let (here, seen) = watch::channel(());
        let caller = Caller {
            name: key.name.clone(),
            scopes: key.permissions.clone(),
            devices: key.devices.clone(),
            bound: key.limits.clone().map(bound),
            key: Some((seen, key.expires_at)),
        };
        let used = AtomicI64::new(key.last_used_at.unwrap_or(0));
        let known = Known { id: Some(key.id.clone()), caller, expires_at: key.expires_at, used, _here: Some(here) };
        self.known.write().insert(hash, known);
    }

    fn find(&self, secret: &str) -> Option<Caller> {
        self.behind(&hash(secret)).map(|(caller, _)| caller)
    }

    /// Who has the secret with this hash, and until when.
    pub(crate) fn behind(&self, hash: &Hash) -> Option<(Caller, Option<i64>)> {
        let known = self.known.read();
        let found = known.get(hash)?;
        let at = now();
        // Once a second at most, so that many calls at the same time do not wait for one another here.
        if found.expires_at.is_some_and(|end| end <= at) {
            return None;
        }
        if found.used.load(Relaxed) < at {
            found.used.store(at, Relaxed);
        }
        Some((found.caller.clone(), found.expires_at))
    }

    /// Who sends this. A login is known as a whole, and an API key also as the password of any user.
    pub fn caller(&self, headers: &HeaderMap) -> Option<Caller> {
        given(headers).find_map(|secret| self.find_any(&secret))
    }

    fn find_any(&self, secret: &str) -> Option<Caller> {
        self.find(secret).or_else(|| self.find(secret.split_once(':')?.1))
    }

    /// Asks `look` who has this secret, unless somebody at this address is guessing.
    pub(crate) fn try_secret<T>(
        &self,
        secret: &str,
        from: Option<From>,
        look: impl FnOnce() -> Option<T>,
    ) -> Result<Option<T>, Wait> {
        let from = from.filter(|_| secret.len() < LONG);
        if let Some(wait) = from.and_then(|from| self.guesses.wait(from)) {
            return Err(Wait(wait));
        }
        let found = look();
        if let (None, Some(from)) = (&found, from) {
            self.guesses.wrong(from, hash(secret));
        }
        Ok(found)
    }

    /// Like `caller`, for a request from outside.
    pub(crate) fn known(&self, headers: &HeaderMap, from: Option<From>) -> Result<Option<Caller>, Wait> {
        let mut answer = Ok(None);
        for one in given(headers) {
            let secret = one.split_once(':').map_or(&*one, |(_, password)| password);
            match self.try_secret(secret, from, || self.find_any(&one)) {
                Ok(None) => {}
                Ok(found) => return Ok(found),
                Err(wait) => answer = Err(wait),
            }
        }
        answer
    }

    /// Why a request without a caller is refused. That a key has ended is told only to somebody who has it.
    pub(crate) fn refusal(&self, headers: &HeaderMap) -> ApiError {
        let mut given = given(headers).peekable();
        if given.peek().is_none() {
            return ApiError::new(401, "UNAUTHORIZED", "Send your API key as \"Authorization: Bearer <key>\".");
        }
        let known = self.known.read();
        let mut ends = given.filter_map(|secret| known.get(&hash(&secret))?.expires_at);
        if let Some(end) = ends.next() {
            let text = format!("This API key ended at {}. Make a new one.", crate::webhook::rfc3339(end));
            return ApiError::new(401, "KEY_EXPIRED", text);
        }
        ApiError::new(401, "UNKNOWN_KEY", "This API key is not known here. Check that you copied all of it.")
    }

    pub async fn list(&self, store: &Store) -> Result<Vec<Key>, ApiError> {
        let rows = Self::rows(store).await?;
        let known = self.known.read();
        let used = |hash: &Hash| known.get(hash).map(|k| k.used.load(Relaxed)).filter(|at| *at > 0);
        Ok(rows.into_iter().map(|(hash, key)| Key { last_used_at: used(&hash), ..key }).collect())
    }

    /// Writes down when each key was used last. A gateway that loses power forgets a minute of it.
    pub async fn remember(&self, store: &Store) -> Result<(), ApiError> {
        let used: Vec<(String, i64)> = {
            let known = self.known.read();
            known
                .values()
                .filter_map(|k| Some((k.id.clone()?, k.used.load(Relaxed))))
                .filter(|(_, at)| *at > 0)
                .collect()
        };
        if used.is_empty() {
            return Ok(());
        }
        let sql = "INSERT INTO key_uses (key_id, at) SELECT id, ?2 FROM keys WHERE id = ?1
            ON CONFLICT DO UPDATE SET at = excluded.at WHERE at < excluded.at";
        let write = store.write(move |c| {
            let mut keep = c.prepare_cached(sql)?;
            used.iter().try_for_each(|(id, at)| keep.execute(params![id, at]).map(drop))
        });
        Ok(write.await?)
    }

    pub async fn create(&self, store: &Store, new: Key) -> Result<NewKey, ApiError> {
        let random = [uuid::Uuid::new_v4(), uuid::Uuid::new_v4()].map(|u| u.simple().to_string()).concat();
        let secret = format!("wigwag_{random}");
        self.keep(store, new.clone(), &secret).await?;
        Ok(NewKey { key: new, secret })
    }

    /// Stores a key under a secret that exists already, such as the token of another gateway.
    pub async fn keep(&self, store: &Store, new: Key, secret: &str) -> Result<(), ApiError> {
        let (hash, row) = (hash(secret), new.clone());
        store
            .write(move |c| {
                let list = |v: serde_json::Result<String>| v.unwrap_or_else(|_| "[]".into());
                c.execute(
                    &format!("INSERT INTO keys ({KEY}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"),
                    params![
                        hash,
                        row.id,
                        row.name,
                        list(serde_json::to_string(&row.permissions)),
                        list(serde_json::to_string(&row.devices)),
                        row.created_at,
                        row.expires_at,
                    ],
                )?;
                if let Some(limits) = &row.limits {
                    let sql = "INSERT INTO key_limits (key_id, limits) VALUES (?1, ?2)";
                    c.execute(sql, params![row.id, list(serde_json::to_string(limits))])?;
                }
                Ok(())
            })
            .await?;
        self.learn(hash, &new);
        Ok(())
    }

    pub async fn revoke(&self, store: &Store, id: String) -> Result<(), ApiError> {
        let row = id.clone();
        let gone = store
            .write(move |c| {
                c.query_row("DELETE FROM keys WHERE id = ?1 RETURNING id", [row], |r| r.get::<_, String>(0)).optional()
            })
            .await?;
        self.known.write().retain(|_, known| known.id.as_deref() != Some(&id));
        gone.map(drop).ok_or_else(|| ApiError::new(404, "KEY_NOT_FOUND", format!("There is no API key \"{id}\".")))
    }
}

pub async fn run(core: Weak<Core>) {
    let mut beat = tokio::time::interval(Duration::from_secs(60));
    loop {
        beat.tick().await;
        let Some(core) = core.upgrade() else { return };
        if let Err(e) = core.access.remember(&core.store).await {
            tracing::warn!(error = %e, "could not write down when the keys were used");
        }
    }
}
