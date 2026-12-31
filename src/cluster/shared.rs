//! What every shard has to know and only the first one changes: keys, logins of the dashboard, templates, proxies and
//! the webhooks that are for all numbers. The door copies them to the others before it answers, so what somebody just
//! made works everywhere.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Json;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use futures_util::StreamExt;
use rusqlite::types::{Value as Cell, ValueRef};
use rusqlite::{Connection, params_from_iter};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tower::ServiceExt;
use tower_http::services::ServeFile;

use super::through;
use super::whole::{self, Asked};
use crate::core::{ApiError, Core};
use crate::ops::ALL;
use crate::seal::sealed;

/// The table, the column that names a row, and which rows count. A table stands after the one it points at.
const TABLES: &[(&str, &str, &str)] = &[
    ("keys", "id", "1"),
    ("key_places", "key_id", "1"),
    ("key_paces", "key_id", "1"),
    ("key_limits", "key_id", "1"),
    ("templates", "id", "1"),
    ("webhooks", "id", "device_id IS NULL"),
    ("proxies", "id", "1"),
    ("proxy_limits", "id", "1"),
    ("sessions", "hash", "1"),
    ("choices", "key_hash", "1"),
    // Signs the links to files. Any other secret belongs to one database.
    ("secrets", "name", "name = 'links'"),
];

type Rows = Vec<Map<String, Value>>;

/// All of it at one moment, and a mark that changes with it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Shared {
    pub mark: String,
    tables: HashMap<String, Rows>,
}

fn to_json(cell: ValueRef) -> Value {
    match cell {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(n) => n.into(),
        ValueRef::Real(n) => n.into(),
        ValueRef::Text(text) => String::from_utf8_lossy(text).into(),
        ValueRef::Blob(bytes) => json!({ "bytes": BASE64_STANDARD.encode(bytes) }),
    }
}

fn to_cell(value: &Value) -> Cell {
    match value {
        Value::Null => Cell::Null,
        Value::Bool(yes) => i64::from(*yes).into(),
        Value::Number(n) => n.as_i64().map_or_else(|| n.as_f64().unwrap_or_default().into(), Cell::from),
        Value::String(text) => text.clone().into(),
        other => BASE64_STANDARD.decode(other["bytes"].as_str().unwrap_or_default()).unwrap_or_default().into(),
    }
}

fn columns(c: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    c.prepare_cached("SELECT name FROM pragma_table_info(?1)")?.query_map([table], |r| r.get(0))?.collect()
}

fn rows(c: &Connection, (table, key, which): (&str, &str, &str)) -> rusqlite::Result<Rows> {
    let names = columns(c, table)?;
    let read = names.iter().map(|n| if sealed(table, n) { format!("unseal(\"{n}\")") } else { format!("\"{n}\"") });
    let sql = format!("SELECT {} FROM {table} WHERE {which} ORDER BY {key}", read.collect::<Vec<_>>().join(", "));
    let row = |r: &rusqlite::Row| {
        names.iter().enumerate().map(|(n, name)| Ok((name.clone(), to_json(r.get_ref(n)?)))).collect()
    };
    c.prepare_cached(&sql)?.query_map([], row)?.collect()
}

pub(crate) fn read(c: &Connection) -> rusqlite::Result<Shared> {
    let (mut tables, mut mark) = (HashMap::new(), Sha256::new());
    for one in TABLES {
        let rows = rows(c, *one)?;
        mark.update(one.0);
        mark.update(serde_json::to_vec(&rows).unwrap_or_default());
        tables.insert(one.0.to_owned(), rows);
    }
    Ok(Shared { mark: hex::encode(&mark.finalize()[..16]), tables })
}

/// Makes the tables here the same. A row that stays the same is not touched, and none is replaced: that would remove
/// what points at it.
fn write(c: &Connection, new: &Shared) -> rusqlite::Result<()> {
    for one in TABLES {
        let (table, key, _) = *one;
        let Some(wanted) = new.tables.get(table) else { continue };
        let here = rows(c, *one)?;
        for old in here.iter().filter(|old| wanted.iter().all(|w| w[key] != old[key])) {
            c.execute(&format!("DELETE FROM {table} WHERE {key} = ?1"), [to_cell(&old[key])])?;
        }
        let known = columns(c, table)?;
        for row in wanted.iter().filter(|w| !here.contains(w)) {
            // A shard of another version may have a column more or less for a moment.
            let names: Vec<&String> = row.keys().filter(|name| known.contains(name)).collect();
            let place = |name: &&String| if sealed(table, name) { "seal(?)" } else { "?" };
            let marks = names.iter().map(place).collect::<Vec<_>>().join(", ");
            let list = names.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", ");
            let set = names.iter().map(|n| format!("\"{n}\" = excluded.\"{n}\"")).collect::<Vec<_>>().join(", ");
            let sql = format!("INSERT INTO {table} ({list}) VALUES ({marks}) ON CONFLICT ({key}) DO UPDATE SET {set}");
            c.execute(&sql, params_from_iter(names.iter().map(|n| to_cell(&row[*n]))))?;
        }
    }
    Ok(())
}

/// What the parent of a shard asks for all the time.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Names {
    /// Every name that a number has in an address, and the id it stands for.
    pub names: HashMap<String, String>,
    pub numbers: usize,
    /// The mark of `Shared`.
    pub shared: String,
}

fn names(c: &Connection) -> rusqlite::Result<Names> {
    let ids: Vec<String> =
        c.prepare_cached("SELECT id FROM devices")?.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
    let numbers = ids.len();
    let mut names: HashMap<String, String> = ids.into_iter().map(|id| (id.clone(), id)).collect();
    // An app that came from OpenWA goes on with the ids it had there. The name of a number comes first.
    let mut old = c.prepare_cached("SELECT old_id, device_id FROM instances WHERE old_id IS NOT NULL")?;
    for pair in old.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))? {
        let (old, id) = pair?;
        names.entry(old).or_insert(id);
    }
    Ok(Names { names, numbers, shared: read(c)?.mark })
}

impl Core {
    async fn own_names(&self) -> Result<Names, ApiError> {
        Ok(self.store.read(names).await?)
    }

    async fn take_shared(&self, new: Shared) -> Result<(), ApiError> {
        let _change = self.changing_proxies.lock().await;
        self.store
            .write(move |c| {
                let hooks = crate::webhook::Webhooks::stored(c)?;
                write(c, &new)?;
                crate::webhook::Webhooks::follow(c, &hooks)
            })
            .await?;
        self.access.again(&self.store).await?;
        let environment = crate::engine::Proxy::several(self.settings.proxy.as_deref().unwrap_or_default())?;
        let (webhooks, proxies) = self
            .store
            .read(move |c| Ok((crate::webhook::Webhooks::stored(c)?, crate::pool::open(c, environment)?)))
            .await?;
        self.webhooks.again(webhooks);
        *self.proxies.write() = proxies;
        self.follow_proxies();
        Ok(())
    }
}

/// The most that shards send each other at once. A file goes on its own.
const MOST: usize = 256 << 20;

#[derive(Deserialize)]
struct Other {
    /// How many numbers live elsewhere. The parent of this machine says it.
    others: Option<usize>,
}

/// Runs an operation that another shard was asked for.
async fn run(State(core): State<Arc<Core>>, Json(asked): Json<Asked>) -> Json<Result<Value, Value>> {
    let work = async {
        let op = ALL.find(&asked.op).ok_or_else(|| ApiError::new(404, "ROUTE_NOT_FOUND", "It has another version."))?;
        let caller = asked.who.here(&core)?;
        ALL.run(op, core.clone(), caller, asked.again, asked.input, asked.noted).await
    };
    let done = crate::guard::task(work).await;
    let done = done.unwrap_or_else(|broken| Err(ApiError::new(500, "FAULT", broken.to_string())));
    Json(done.map_err(|e| whole::fault_of(&e)))
}

#[derive(Deserialize)]
struct Follow {
    after: Option<i64>,
    key: Option<String>,
    events: Option<String>,
}

/// The live events of this shard, one in each line. An empty line says that it is still there.
async fn events(State(core): State<Arc<Core>>, Query(q): Query<Follow>) -> Response {
    let Some(caller) = core.access.caller_of(q.key.as_deref()) else { return StatusCode::GONE.into_response() };
    let line = |event| serde_json::to_string(&event).map(|text| text + "\n");
    let coming = core.events(caller, crate::events::Filter::of(q.events.as_deref(), None), q.after).map(line);
    let beat = futures_util::stream::unfold((), async |()| {
        tokio::time::sleep(std::time::Duration::from_secs(15)).await;
        Some((Ok("\n".to_owned()), ()))
    });
    // It ends with the events, when the key is gone.
    let over = futures_util::stream::once(async { Err(None) });
    let coming = coming.map(|line| line.map_err(Some)).chain(over);
    let both = futures_util::stream::select(coming, beat).take_while(|line| {
        let on = !matches!(line, Err(None));
        async move { on }
    });
    let lines = Body::from_stream(both.map(|line| line.map_err(|_| std::io::Error::other("an event"))));
    // The door knows by this that it never ends, and does not wait for its last answer when the shard moves.
    ([(axum::http::header::CONTENT_TYPE, "text/event-stream")], lines).into_response()
}

/// A stored file, for a shard that needs it before it reached the bucket.
async fn file(State(core): State<Arc<Core>>, Path(id): Path<String>) -> Response {
    let Some(path) = core.media.path(&id) else { return StatusCode::NOT_FOUND.into_response() };
    let Ok(answer) = ServeFile::new(path).oneshot(axum::extract::Request::new(Body::empty())).await;
    answer.into_response()
}

/// A key that another shard made, changed or took away.
async fn key(State(core): State<Arc<Core>>, Json(deed): Json<crate::access::Deed>) -> Json<Result<(), Value>> {
    Json(core.access.does(&core.store, deed).await.map_err(|e| whole::fault_of(&e)))
}

/// The only number that the key of this request may use. The door asks for a request that names none.
async fn means(State(core): State<Arc<Core>>, headers: HeaderMap) -> String {
    let caller = core.access.caller(&headers);
    let only = caller.as_ref().filter(|c| c.devices.len() == 1).and_then(|c| c.devices.first());
    only.filter(|d| !d.ends_with('*')).cloned().unwrap_or_default()
}

/// Only for the parent, which is the only one that has the token.
pub(crate) fn router(core: Arc<Core>, token: String) -> axum::Router {
    let names = async |State(core): State<Arc<Core>>, Query(other): Query<Other>| {
        if let Some(others) = other.others {
            super::OTHERS.store(others, std::sync::atomic::Ordering::Relaxed);
        }
        core.own_names().await.map(Json)
    };
    let look = async |State(core): State<Arc<Core>>| -> Result<Json<Shared>, ApiError> {
        // The secret of the links is made at the first link, and then every shard would have its own.
        core.link_secret().await?;
        Ok(Json(core.store.read(read).await?))
    };
    let take = async |State(core): State<Arc<Core>>, Json(new): Json<Shared>| -> Result<StatusCode, ApiError> {
        core.take_shared(new).await?;
        Ok(StatusCode::NO_CONTENT)
    };
    let only = move |request: axum::extract::Request, next: axum::middleware::Next| {
        let here = super::is_token(request.headers(), &token);
        async move { if here { next.run(request).await } else { StatusCode::NOT_FOUND.into_response() } }
    };
    axum::Router::new()
        .route("/inside/names", get(names))
        .route("/inside/shared", get(look).put(take).layer(DefaultBodyLimit::max(MOST)))
        .route("/inside/op", post(run).layer(DefaultBodyLimit::max(MOST)))
        .route("/inside/key", post(key))
        .route("/inside/events", get(events))
        .route("/inside/file/{id}", get(file))
        .route("/inside/means", get(means))
        .route("/inside/carry/{device}", post(through::carry).layer(DefaultBodyLimit::max(MOST)))
        .route("/inside/news/{device}", post(through::news))
        .route("/inside/way/{device}", post(through::is_way))
        .layer(axum::middleware::from_fn(only))
        .with_state(core)
}

/// An answer in the form of the gateway.
pub(super) fn fault(status: u16, code: &'static str, text: impl Into<String>) -> Response {
    crate::ops::rest::failure(&ApiError::new(status, code, text.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    #[tokio::test]
    async fn a_shard_takes_over_what_the_first_one_changed_and_keeps_its_own() {
        let folder = tempfile::tempdir().unwrap();
        let open = |name: &str| Store::open(&folder.path().join(name)).unwrap();
        let (first, other) = (open("a.db"), open("b.db"));
        let fill = |sql: &'static str| move |c: &Connection| c.execute_batch(sql);
        first
            .write(fill(
                "INSERT INTO keys VALUES ('k', x'01', 'shop', '[]', '[]', 1, NULL);
                INSERT INTO key_places VALUES ('k', '[\"10.0.0.0/8\"]');
                INSERT INTO webhooks VALUES ('all', NULL, '{}', 1);",
            ))
            .await
            .unwrap();
        other
            .write(fill(
                "INSERT INTO keys VALUES ('k', x'01', 'old', '[]', '[]', 1, NULL), ('gone', x'02', 'x', '[]', '[]', 1, NULL);
                INSERT INTO key_uses VALUES ('k', 7);",
            ))
            .await
            .unwrap();
        let new = first.read(read).await.unwrap();
        assert_ne!(new.mark, other.read(read).await.unwrap().mark);
        let sent = serde_json::from_value(serde_json::to_value(&new).unwrap()).unwrap();
        other.write(move |c| write(c, &sent)).await.unwrap();
        assert_eq!(new.mark, other.read(read).await.unwrap().mark);
        let used =
            other.read(|c| c.query_row("SELECT at FROM key_uses WHERE key_id = 'k'", [], |r| r.get::<_, i64>(0))).await;
        assert_eq!(used.unwrap(), 7, "a changed key keeps what this shard knows about it");
    }

    #[tokio::test]
    async fn a_number_is_found_by_the_id_it_had_in_openwa() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("a.db")).unwrap();
        let fill = "INSERT INTO devices (id, session, created_at) VALUES ('shop', 1, 1), ('bar', 2, 1);
            INSERT INTO instances (device_id, address, old_id) VALUES ('shop', '', '98049ca0'), ('bar', '', 'shop');";
        store.write(|c| c.execute_batch(fill)).await.unwrap();
        let found = store.read(names).await.unwrap();
        assert_eq!((found.numbers, found.names.len()), (2, 3));
        assert_eq!((&*found.names["98049ca0"], &*found.names["shop"]), ("shop", "shop"));
    }
}
