//! Signing in with a browser. The browser trades an API key, or the link from the first start, for a cookie that its own
//! scripts cannot read. A session ends with the key it was opened with.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Extension, State};
use axum::http::{Extensions, HeaderMap, Method, Request, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Json, body::Body};
use parking_lot::{Mutex, RwLock};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::access::{Access, Hash, hash};
use crate::core::{ApiError, Core, now};
use crate::ops::{ALL, Caller, Scope};
use crate::store::Store;

pub(crate) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS sessions (
    hash BLOB PRIMARY KEY,
    key_hash BLOB NOT NULL,
    expires_at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS choices (
    key_hash BLOB PRIMARY KEY,
    chosen TEXT NOT NULL
) STRICT, WITHOUT ROWID;
";

const STAYS: i64 = 30 * 86_400;
/// How long the link of the first start works.
const LINK_STAYS: i64 = 3600;
/// Another site can make a browser send a request here, and never with this header.
const OURS: &str = "x-wavepost";

/// How somebody wants the dashboard. It belongs to their key, so every browser they sign in with has it.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Chosen {
    /// `light` or `dark`. Without it the page looks as the computer does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) look: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) language: Option<String>,
    /// The number that was open last.
    #[serde(skip_serializing_if = "Option::is_none")]
    number: Option<String>,
    /// The programming language of the examples.
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<String>,
}

struct Session {
    key: Hash,
    expires_at: i64,
}

#[derive(Default)]
pub(crate) struct Sessions {
    open: RwLock<HashMap<Hash, Session>>,
    chosen: RwLock<HashMap<Hash, Chosen>>,
    /// Works once: the hash of its code, and whom it signs in.
    link: Mutex<Option<(Hash, Session)>>,
    /// Several gateways on one computer share their cookies, because cookies do not know ports.
    cookie: String,
}

pub(crate) fn random() -> String {
    [uuid::Uuid::new_v4(), uuid::Uuid::new_v4()].map(|u| u.simple().to_string()).concat()
}

impl Sessions {
    pub(crate) async fn open(&mut self, store: &Store) -> anyhow::Result<()> {
        // Every shard has to know the login that the first one gave.
        let folder = crate::cluster::whole(&store.folder);
        let folder = folder.canonicalize().unwrap_or(folder);
        self.cookie = format!("wavepost_{}", hex::encode(&hash(&folder.to_string_lossy())[..4]));
        self.load(store).await
    }

    pub(crate) async fn load(&self, store: &Store) -> anyhow::Result<()> {
        let rows: Vec<(Hash, Hash, i64)> = store
            .read(|c| {
                c.prepare("SELECT hash, key_hash, expires_at FROM sessions WHERE expires_at > ?1")?
                    .query_map([now()], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                    .collect()
            })
            .await?;
        let session = |(hash, key, expires_at)| (hash, Session { key, expires_at });
        *self.open.write() = rows.into_iter().map(session).collect();
        let rows: Vec<(Hash, String)> = store
            .read(|c| {
                c.prepare("SELECT key_hash, chosen FROM choices")?
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect()
            })
            .await?;
        let chosen = |(hash, text): (Hash, String)| Some((hash, serde_json::from_str(&text).ok()?));
        *self.chosen.write() = rows.into_iter().filter_map(chosen).collect();
        Ok(())
    }

    fn named(&self, headers: &HeaderMap) -> Option<Hash> {
        let all = headers.get_all(header::COOKIE).into_iter().filter_map(|v| v.to_str().ok());
        let mut pairs = all.flat_map(|v| v.split(';')).filter_map(|pair| pair.trim().split_once('='));
        pairs.find(|(name, _)| *name == self.cookie).map(|(_, secret)| hash(secret))
    }
}

impl Access {
    /// Nobody has opened the dashboard of this gateway yet.
    pub fn is_new(&self) -> bool {
        self.sessions.open.read().is_empty()
    }

    /// A code that signs in once as the owner of this secret.
    pub fn link(&self, owner: &str) -> String {
        let code = random();
        let whom = Session { key: hash(owner), expires_at: now() + LINK_STAYS };
        *self.sessions.link.lock() = Some((hash(&code), whom));
        code
    }

    /// The caller behind the cookie of a browser. Only for the API of the dashboard, and never for a socket: a browser
    /// opens one to any address, and sends the cookie along.
    pub(crate) fn visitor(&self, request: &Request<Body>) -> Option<Caller> {
        let headers = request.headers();
        let looks = matches!(*request.method(), Method::GET | Method::HEAD);
        if !request.uri().path().starts_with("/v1/")
            || headers.contains_key(header::UPGRADE)
            // The password of a proxy in front of the gateway comes along with each request, and is not meant for us.
            || headers.get(header::AUTHORIZATION).is_some_and(|v| {
                !v.as_bytes().get(..6).is_some_and(|scheme| scheme.eq_ignore_ascii_case(b"basic "))
            })
            || !(looks || headers.contains_key(OURS))
        {
            return None;
        }
        let sessions = self.sessions.open.read();
        let session = sessions.get(&self.sessions.named(headers)?)?;
        if session.expires_at <= now() {
            return None;
        }
        self.behind(&session.key).map(|(caller, _)| caller)
    }

    /// The key behind the cookie of a browser.
    fn key_behind(&self, headers: &HeaderMap) -> Option<Hash> {
        let open = self.sessions.open.read();
        open.get(&self.sessions.named(headers)?).filter(|s| s.expires_at > now()).map(|s| s.key)
    }

    /// A key that is gone takes along what its person chose.
    pub(crate) fn unchoose(&self, key: &Hash) {
        self.sessions.chosen.write().remove(key);
    }

    /// What the person at this browser chose for the dashboard.
    pub(crate) fn chosen(&self, headers: &HeaderMap) -> Option<Chosen> {
        self.sessions.chosen.read().get(&self.key_behind(headers)?).cloned()
    }

    fn key_of(&self, wish: &Enter) -> Option<Hash> {
        if let Some(code) = &wish.code {
            let mut link = self.sessions.link.lock();
            let fits = link.as_ref().is_some_and(|(known, whom)| *known == hash(code) && whom.expires_at > now());
            return if fits { link.take().map(|(_, whom)| whom.key) } else { None };
        }
        let secret = wish.key.as_deref()?.trim();
        // A login is known as a whole, and an API key also as the password of any user.
        let password = secret.split_once(':').map(|(_, password)| password);
        [Some(secret), password].into_iter().flatten().map(hash).find(|h| self.behind(h).is_some())
    }

    async fn enter(&self, store: &Store, key: Hash) -> Result<(String, i64), ApiError> {
        let (secret, until) = (random(), self.behind(&key).and_then(|(_, until)| until));
        let expires_at = until.unwrap_or(i64::MAX).min(now() + STAYS);
        let id = hash(&secret);
        store
            .write(move |c| {
                c.execute("DELETE FROM sessions WHERE expires_at <= ?1", [now()])?;
                c.execute("INSERT INTO sessions VALUES (?1, ?2, ?3)", params![id, key, expires_at])
            })
            .await?;
        self.sessions.open.write().insert(id, Session { key, expires_at });
        crate::cluster::whole::shared_changed().await;
        Ok((secret, expires_at))
    }
}

#[derive(Deserialize)]
pub(crate) struct Enter {
    /// An API key, or `user:password`.
    key: Option<String>,
    /// From the link of the first start.
    code: Option<String>,
}

fn cookie(core: &Core, headers: &HeaderMap, secret: &str, seconds: i64) -> [(header::HeaderName, String); 1] {
    let secure = headers.get("x-forwarded-proto").is_some_and(|v| v.as_bytes().starts_with(b"https"));
    let (name, base) = (&core.access.sessions.cookie, &core.settings.base_path);
    let secure = if secure { "; Secure" } else { "" };
    let text = format!("{name}={secret}; Path={base}/; Max-Age={seconds}; HttpOnly; SameSite=Strict{secure}");
    [(header::SET_COOKIE, text)]
}

pub(crate) async fn enter(
    State(core): State<std::sync::Arc<Core>>,
    extensions: Extensions,
    headers: HeaderMap,
    Json(wish): Json<Enter>,
) -> Result<Response, ApiError> {
    if !headers.contains_key(OURS) {
        return Err(ApiError::new(400, "NOT_THE_DASHBOARD", "This address is for the dashboard. Use your API key."));
    }
    let secret = wish.key.as_deref().unwrap_or_default().trim();
    let secret = secret.split_once(':').map_or(secret, |(_, password)| password);
    // The code of a link is long, so nobody has to wait for it.
    let from = crate::access::from(&extensions, &headers).filter(|_| wish.code.is_none());
    let found = core.access.try_secret(secret, from, || core.access.key_of(&wish)).map_err(|wait| wait.error())?;
    let Some(key) = found else {
        // Slower for somebody who guesses a password.
        tokio::time::sleep(std::time::Duration::from_millis(700)).await;
        let text = match wish.code {
            Some(_) => "This link was used already, or it is older than an hour. Sign in with your API key.",
            None => "This key is not known here. Check that you copied all of it.",
        };
        return Err(ApiError::new(401, "UNKNOWN_KEY", text));
    };
    let (secret, until) = core.access.enter(&core.store, key).await?;
    let caller = core.access.behind(&key).map(|(caller, _)| caller).unwrap_or_else(Caller::owner);
    let chosen = core.access.sessions.chosen.read().get(&key).cloned().unwrap_or_default();
    let about = about(&core, &caller, chosen, &headers).await?;
    Ok((StatusCode::CREATED, cookie(&core, &headers, &secret, until - now()), Json(about)).into_response())
}

/// Everything the first screen needs, in one answer.
async fn about(
    core: &Arc<Core>,
    caller: &Caller,
    chosen: Chosen,
    headers: &HeaderMap,
) -> Result<serde_json::Value, ApiError> {
    let devices = match ALL.find("devices.list") {
        Some(op) if caller.may(Scope::Read).is_ok() => {
            ALL.call(op, core.clone(), caller.clone(), None, Default::default()).await?
        }
        _ => json!([]),
    };
    let people = crate::engine::fake::PEOPLE.iter().map(|(phone, _, about)| json!({ "phone": phone, "about": about }));
    Ok(json!({
        "name": caller.name,
        "permissions": caller.scopes,
        "all_devices": caller.devices.is_empty(),
        "limited": caller.bound.is_some(),
        "version": crate::update::running(),
        "update": core.update().filter(|_| caller.may(Scope::Admin).is_ok()),
        "demo": core.settings.demo.then(|| people.collect::<Vec<_>>()),
        "devices": devices,
        // In which language the page should stand there now. It loads itself again when it does not.
        "language": crate::web::language(&core.settings.face, chosen.language.as_deref(), headers),
        "chosen": chosen,
        "languages": core.settings.face.languages().collect::<Vec<_>>(),
        "help": core.settings.face.help,
    }))
}

/// A link that opens the dashboard once without typing the key, for `wavepost setup`.
pub(crate) async fn invite(State(core): State<Arc<Core>>, headers: HeaderMap) -> Result<Response, ApiError> {
    let Some(code) = core.access.link_for(&headers) else {
        return Err(ApiError::new(400, "NO_KEY", "Send your API key with this request."));
    };
    Ok((StatusCode::CREATED, [(header::CACHE_CONTROL, "no-store")], Json(json!({ "code": code }))).into_response())
}

pub(crate) async fn look(
    State(core): State<std::sync::Arc<Core>>,
    Extension(caller): Extension<Caller>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let chosen = core.access.chosen(&headers).unwrap_or_default();
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(about(&core, &caller, chosen, &headers).await?)).into_response())
}

/// Keeps what somebody chose. A field that is not named stays, and an empty one goes back to the usual.
pub(crate) async fn choose(
    State(core): State<std::sync::Arc<Core>>,
    headers: HeaderMap,
    Json(new): Json<Chosen>,
) -> Result<Response, ApiError> {
    let Some(key) = core.access.key_behind(&headers) else {
        return Err(ApiError::new(400, "NOT_THE_DASHBOARD", "This address is for the dashboard. Use your API key."));
    };
    let fields = [&new.look, &new.language, &new.number, &new.code];
    if fields.into_iter().flatten().any(|text| text.len() > 200) {
        return Err(ApiError::new(400, "VALIDATION_ERROR", "This is too long for a choice."));
    }
    let put = |old: Option<String>, new: Option<String>| match new {
        Some(new) => Some(new).filter(|new| !new.is_empty()),
        None => old,
    };
    let chosen = {
        let mut all = core.access.sessions.chosen.write();
        let old = all.remove(&key).unwrap_or_default();
        let chosen = Chosen {
            look: put(old.look, new.look),
            language: put(old.language, new.language),
            number: put(old.number, new.number),
            code: put(old.code, new.code),
        };
        all.insert(key, chosen.clone());
        chosen
    };
    let text = serde_json::to_string(&chosen).map_err(anyhow::Error::from)?;
    let sql = "INSERT INTO choices VALUES (?1, ?2) ON CONFLICT DO UPDATE SET chosen = excluded.chosen";
    core.store.write(move |c| c.execute(sql, params![key, text])).await?;
    crate::cluster::whole::shared_changed().await;
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub(crate) async fn leave(State(core): State<std::sync::Arc<Core>>, headers: HeaderMap) -> Result<Response, ApiError> {
    if let Some(id) = core.access.sessions.named(&headers) {
        core.access.sessions.open.write().remove(&id);
        core.store.write(move |c| c.execute("DELETE FROM sessions WHERE hash = ?1", [id])).await?;
        crate::cluster::whole::shared_changed().await;
    }
    Ok((cookie(&core, &headers, "", 0), StatusCode::NO_CONTENT).into_response())
}
