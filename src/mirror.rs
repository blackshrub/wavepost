//! A live copy in PostgreSQL, MySQL or MariaDB of what reports ask about: messages, chats, contacts, calls, reactions,
//! votes and devices.
//!
//! The data folder stays the truth. Triggers write down which rows changed, in the same transaction as the change, and
//! one thread brings those rows over as they are by then. Doing that twice changes nothing, so whichever side stops,
//! the copy catches up.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::sync::{Arc, OnceLock, Weak};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use parking_lot::Mutex;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OptionalExtension, params};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::former;
use crate::moves::Address;
use crate::moves::postgres::Server;
use crate::store::Store;

pub mod mysql;

/// `mirror_waiting` needs AUTOINCREMENT: a number that came back after its row was removed would let a change that
/// arrives during a trip be removed together with the change that trip carried.
pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS mirror_waiting (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    place TEXT NOT NULL,
    key TEXT NOT NULL,
    UNIQUE (place, key)
) STRICT;
CREATE TABLE IF NOT EXISTS mirror_state (
    one INTEGER PRIMARY KEY CHECK (one = 1),
    gateway TEXT NOT NULL,
    run TEXT,
    upto INTEGER NOT NULL DEFAULT 0
) STRICT;";

/// Rows for one trip, and the size that ends it earlier.
const ROWS: usize = 1000;
const BYTES: usize = 4 << 20;
const OFTEN: Duration = Duration::from_secs(1);
/// The table that says whose copy it is and how far it is.
const OWN: &str = "wavepost_copy";
/// The schema in PostgreSQL when the settings name none.
const USUAL: &str = "wavepost";

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Text,
    /// An id or a word of ours. MySQL finds rows by these, and a key there takes no long text.
    Short,
    Whole,
    Yes,
    /// Seconds here, a time there. A negative one means always.
    Time,
    Json,
    State,
}
use Kind::{Json, Short, State, Text, Time, Whole, Yes};

impl Kind {
    const fn there(self) -> &'static str {
        match self {
            Text | Short | State => "text",
            Whole => "bigint",
            Yes => "boolean",
            Time => "timestamptz",
            Json => "jsonb",
        }
    }
}

struct Table {
    /// Its name there and here.
    name: &'static str,
    here: &'static str,
    /// How many of the first columns find a row.
    key: usize,
    /// The name there, what to read here, and what it is.
    columns: &'static [(&'static str, &'static str, Kind)],
    indexes: &'static [&'static str],
}

/// The names there are those of the API.
const TABLES: &[Table] = &[
    Table {
        name: "devices",
        here: "devices",
        key: 1,
        columns: &[
            ("id", "id", Short),
            ("jid", "jid", Short),
            ("name", "name", Text),
            ("is_business", "business", Yes),
            ("linked_at", "linked_at", Time),
            ("restricted_until", "restricted_until", Time),
            ("restricted_reason", "restricted_reason", Text),
            ("created_at", "created_at", Time),
        ],
        indexes: &[],
    },
    Table {
        name: "chats",
        here: "chats",
        key: 2,
        columns: &[
            ("device_id", "device_id", Short),
            ("id", "chat", Short),
            ("name", "name", Text),
            ("last_at", "last_at", Time),
            ("last_in_at", "last_in_at", Time),
            ("last_out_at", "last_out_at", Time),
            ("unread", "unread", Whole),
            ("archived", "archived", Yes),
            ("pinned_at", "pinned_at", Time),
            ("muted_until", "muted_until", Time),
            ("disappearing_seconds", "disappearing", Whole),
        ],
        indexes: &[],
    },
    Table {
        name: "contacts",
        here: "people",
        key: 2,
        columns: &[
            ("device_id", "device_id", Short),
            ("id", "id", Short),
            ("lid", "lid", Short),
            ("name", "coalesce(saved_name, own_name)", Text),
            ("saved_name", "saved_name", Text),
            ("own_name", "own_name", Text),
            ("username", "username", Text),
            ("note", "note", Text),
            ("updated_at", "updated_at", Time),
        ],
        indexes: &[],
    },
    Table {
        name: "messages",
        here: "messages",
        key: 1,
        columns: &[
            ("seq", "seq", Whole),
            ("device_id", "device_id", Short),
            ("id", "id", Short),
            ("chat", "chat", Short),
            ("sender", "sender", Short),
            ("from_me", "from_me", Yes),
            ("kind", "kind", Short),
            ("text", "body", Text),
            ("content", "content", Json),
            ("reply_to", "reply_to", Short),
            ("state", "state", State),
            ("error_code", "error_code", Short),
            ("error", "error", Text),
            ("metadata", "metadata", Json),
            ("send_at", "send_at", Time),
            ("edited_at", "edited_at", Time),
            ("deleted_at", "deleted_at", Time),
            ("created_at", "created_at", Time),
            ("updated_at", "updated_at", Time),
        ],
        indexes: &["device_id, chat, seq", "device_id, id", "created_at"],
    },
    Table {
        name: "calls",
        here: "calls",
        key: 2,
        columns: &[
            ("device_id", "device_id", Short),
            ("id", "id", Short),
            ("caller", "caller", Short),
            ("direction", "direction", Short),
            ("group_id", "group_id", Short),
            ("video", "video", Yes),
            ("state", "state", Short),
            ("auto_rejected", "auto_rejected", Yes),
            ("reason", "reason", Text),
            ("started_at", "started_at", Time),
            ("answered_at", "answered_at", Time),
            ("ended_at", "ended_at", Time),
            ("recording_id", "recording", Short),
        ],
        indexes: &["started_at"],
    },
    Table {
        name: "reactions",
        here: "reactions",
        key: 3,
        columns: &[
            ("device_id", "device_id", Short),
            ("message", "message", Short),
            ("sender", "sender", Short),
            ("emoji", "emoji", Text),
            ("at", "at", Time),
        ],
        indexes: &[],
    },
    Table {
        name: "votes",
        here: "votes",
        key: 3,
        columns: &[
            ("device_id", "device_id", Short),
            ("message", "message", Short),
            ("voter", "voter", Short),
            ("options", "options", Json),
            ("at", "at", Time),
        ],
        indexes: &[],
    },
];

impl Table {
    fn names(&self, columns: usize) -> String {
        self.columns[..columns].iter().map(|c| c.0).collect::<Vec<_>>().join(", ")
    }

    /// The key of a row as it is written down, for `new.`, `old.` or the table itself.
    fn key(&self, of: &str) -> String {
        let columns: Vec<_> = self.columns[..self.key].iter().map(|c| format!("{of}{}", c.1)).collect();
        format!("json_array({})", columns.join(", "))
    }

    /// Not `INSERT OR REPLACE`: inside a trigger the rule of the outer statement wins, and an outer `OR IGNORE` would
    /// keep the old number.
    fn note(&self, of: &str) -> String {
        let (name, key) = (self.name, self.key(of));
        format!(
            "DELETE FROM mirror_waiting WHERE place = '{name}' AND key = {key};
             INSERT INTO mirror_waiting (place, key) VALUES ('{name}', {key});"
        )
    }

    fn triggers(&self) -> String {
        let Self { name, here, .. } = self;
        let plain = |c: &&(&str, &'static str, Kind)| c.1.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
        let watched: Vec<_> = self.columns.iter().filter(plain).map(|c| c.1).collect();
        // The same words written again are no change, and the server hears nothing of them.
        let of = |row: &str| watched.iter().map(|c| format!("{row}.{c}")).collect::<Vec<_>>().join(", ");
        let (was, is, watched) = (of("old"), of("new"), watched.join(", "));
        let (new, old) = (self.note("new."), self.note("old."));
        let (now, before) = (self.key("new."), self.key("old."));
        format!(
            "CREATE TRIGGER mirror_{name}_new AFTER INSERT ON {here} BEGIN {new} END;
             CREATE TRIGGER mirror_{name}_changed AFTER UPDATE OF {watched} ON {here}
             WHEN ({was}) IS NOT ({is}) BEGIN {new} END;
             CREATE TRIGGER mirror_{name}_moved AFTER UPDATE ON {here} WHEN {now} <> {before} BEGIN {old} END;
             CREATE TRIGGER mirror_{name}_gone AFTER DELETE ON {here} BEGIN {old} END;"
        )
    }

    /// What makes it there.
    fn made(&self, schema: &str, own: &str) -> String {
        let columns: Vec<_> = self.columns.iter().map(|c| format!("{} {}", c.0, c.2.there())).collect();
        let (name, key) = (self.name, self.names(self.key));
        let mut sql =
            format!("CREATE TABLE IF NOT EXISTS {schema}.{name} ({}, PRIMARY KEY ({key}));", columns.join(", "));
        let ours = own.trim_end_matches("_copy");
        for (n, index) in self.indexes.iter().enumerate() {
            let _ = write!(sql, "CREATE INDEX IF NOT EXISTS {name}_{ours}_{n} ON {schema}.{name} ({index});");
        }
        sql
    }

    /// The row of a key, or nothing when it is gone.
    fn row(&self, c: &Connection, key: &str) -> rusqlite::Result<Option<Value>> {
        let read: Vec<_> = self.columns.iter().map(|c| c.1).collect();
        let mut find: Vec<_> = self.columns[..self.key]
            .iter()
            .enumerate()
            .map(|(n, column)| format!("{} = json_extract(?1, '$[{n}]')", column.1))
            .collect();
        // One that was taken back stays here without its emoji, and is gone there.
        if self.name == "reactions" {
            find.push("emoji <> ''".into());
        }
        let sql = format!("SELECT {} FROM {} WHERE {}", read.join(", "), self.here, find.join(" AND "));
        c.prepare_cached(&sql)?
            .query_row([key], |r| {
                let mut row = Map::new();
                for (n, (name, _, kind)) in self.columns.iter().enumerate() {
                    row.insert((*name).into(), value(*kind, r.get_ref(n)?));
                }
                Ok(Value::Object(row))
            })
            .optional()
    }

    /// Only the key, for a row that is gone.
    fn only(&self, key: &str) -> Value {
        let values: Vec<Value> = serde_json::from_str(key).unwrap_or_default();
        self.columns.iter().map(|c| c.0.to_owned()).zip(values.into_iter().map(clean)).collect()
    }

    fn removal(&self, schema: &str, rows: &[Value]) -> String {
        let same: Vec<_> = self.columns[..self.key].iter().map(|c| format!("t.{0} = k.{0}", c.0)).collect();
        let (name, rows) = (self.name, quoted(&Value::from(rows).to_string()));
        format!(
            "DELETE FROM {schema}.{name} t USING json_populate_recordset(NULL::{schema}.{name}, {rows}) k WHERE {};",
            same.join(" AND ")
        )
    }

    fn arrival(&self, schema: &str, rows: &[Value]) -> String {
        let set: Vec<_> = self.columns[self.key..].iter().map(|c| format!("{0} = EXCLUDED.{0}", c.0)).collect();
        let (name, rows) = (self.name, quoted(&Value::from(rows).to_string()));
        let (all, key) = (self.names(self.columns.len()), self.names(self.key));
        format!(
            "INSERT INTO {schema}.{name} ({all})
             SELECT {all} FROM json_populate_recordset(NULL::{schema}.{name}, {rows})
             ON CONFLICT ({key}) DO UPDATE SET {};",
            set.join(", ")
        )
    }
}

fn value(kind: Kind, of: ValueRef) -> Value {
    match (kind, of) {
        (Yes, ValueRef::Integer(n)) => (n != 0).into(),
        (State, ValueRef::Integer(n)) => crate::outbox::state_name(n).into(),
        (Time, ValueRef::Integer(n)) => {
            let time = Some(n).filter(|n| *n >= 0).and_then(|n| jiff::Timestamp::from_second(n).ok());
            time.map_or_else(|| "infinity".into(), |t| t.to_string().into())
        }
        (_, ValueRef::Integer(n)) => n.into(),
        (Json, ValueRef::Text(text)) => serde_json::from_slice(text).map_or(Value::Null, clean),
        (_, ValueRef::Text(text)) => clean(String::from_utf8_lossy(text).into()),
        _ => Value::Null,
    }
}

/// PostgreSQL has no place for a zero character, in text or in JSON.
fn clean(value: Value) -> Value {
    let plain = |text: String| if text.contains('\0') { text.replace('\0', "") } else { text };
    match value {
        Value::String(text) => plain(text).into(),
        Value::Array(all) => all.into_iter().map(clean).collect(),
        Value::Object(all) => all.into_iter().map(|(name, value)| (plain(name), clean(value))).collect(),
        other => other,
    }
}

/// A text inside a statement. This form means the same whatever `standard_conforming_strings` says.
fn quoted(text: &str) -> String {
    format!("E'{}'", text.replace('\\', "\\\\").replace('\'', "''"))
}

/// The rows of a trip that are gone and those that are here, by the number of their table.
type Changes = BTreeMap<usize, (Vec<Value>, Vec<Value>)>;

/// How far the copy is, from the line kept there. An error when it is the one of another gateway.
fn state(
    lines: Vec<String>,
    gateway: Option<&str>,
    (what, name): (&str, &str),
    setting: &str,
) -> Result<Option<(String, i64)>> {
    let mut state = lines.into_iter().map(|line| line.splitn(3, ' ').map(str::to_owned).collect::<Vec<_>>());
    let Some([owner, upto, run]) = state.next().and_then(|s| <[String; 3]>::try_from(s).ok()) else {
        return Ok(None);
    };
    ensure!(
        gateway.is_none_or(|g| g == owner),
        "the {what} {name} holds the copy of another gateway. Name another {what} in {setting}, or remove that one if \
         nobody needs it"
    );
    Ok(Some((run, upto.parse()?)))
}

/// Where the copy goes.
#[derive(Debug, Clone)]
pub enum Target {
    Postgres(Place),
    Mysql(mysql::Address),
}

/// Never with the password.
impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Postgres(place) => place.address.fmt(f),
            Self::Mysql(address) => address.fmt(f),
        }
    }
}

impl Target {
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Postgres(_) => "PostgreSQL",
            Self::Mysql(_) => "MySQL",
        }
    }

    /// Opens a connection and makes what is missing. Says how far the copy is, or None when it has to begin.
    fn enter(&self, gateway: &str) -> Result<(Link, Option<(String, i64)>)> {
        Ok(match self {
            Self::Postgres(place) => {
                let mut server = Server::connect(&place.address)?;
                let there = place.enter(&mut server, Some(gateway))?;
                (Link::Postgres(server), there)
            }
            Self::Mysql(address) => {
                let (server, there) = address.enter(Some(gateway), true)?;
                (Link::Mysql(server), there)
            }
        })
    }

    /// What empties the copy and gives it a new name.
    fn begin(&self, gateway: &str, run: &str, upto: i64) -> Vec<String> {
        match self {
            Self::Postgres(place) => vec![place.begin(gateway, run, upto)],
            Self::Mysql(_) => mysql::begin(gateway, run, upto),
        }
    }

    fn trip(&self, changes: Changes, last: i64) -> Vec<String> {
        match self {
            Self::Postgres(place) => vec![place.trip(changes, last)],
            Self::Mysql(_) => mysql::trip(changes, last),
        }
    }

    /// For `wavepost doctor`: everything a start does there, and nothing of it stays.
    pub fn try_it(&self, gateway: Option<&str>) -> Result<()> {
        match self {
            Self::Postgres(place) => place.try_it(gateway),
            Self::Mysql(address) => address.enter(gateway, false).map(drop),
        }
    }
}

/// An open connection to it.
enum Link {
    Postgres(Server),
    Mysql(mysql::Server),
}

impl Link {
    /// An error ends the connection, and with it what the server has not kept yet.
    fn tell(&mut self, all: &[String]) -> Result<()> {
        all.iter().try_for_each(|sql| match self {
            Self::Postgres(server) => server.list(sql).map(drop),
            Self::Mysql(server) => server.list(sql).map(drop),
        })
    }
}

/// A schema in PostgreSQL.
#[derive(Debug, Clone)]
pub struct Place {
    address: Address,
    /// The schema that the settings name.
    wish: Option<String>,
    /// The schema and the table that says how far the copy is, once the server was asked.
    names: OnceLock<(String, &'static str)>,
}

impl Place {
    pub fn new(address: Address, wish: Option<String>) -> Self {
        Self { address, wish, names: OnceLock::new() }
    }

    fn names(&self) -> (&str, &'static str) {
        let usual = (self.wish.as_deref().unwrap_or(USUAL), OWN);
        self.names.get().map_or(usual, |(schema, own)| (schema, own))
    }

    /// The schema as it stands in SQL, and the table of its own.
    fn inside(&self) -> (String, &'static str) {
        let (schema, own) = self.names();
        (format!("\"{}\"", schema.replace('"', "\"\"")), own)
    }

    /// Reports ask for a copy under its name, so one that 1.2 or before made keeps the names it has there.
    fn find(&self, server: &mut Server) -> Result<()> {
        if self.names.get().is_some() {
            return Ok(());
        }
        let mut has = |schema: &str, table: &str| {
            let sql = format!(
                "SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = {} AND c.relname = {}",
                quoted(schema),
                quoted(table)
            );
            server.list(&sql).map(|found| !found.is_empty())
        };
        let schema = match self.wish.as_deref() {
            Some(schema) => schema,
            None if !has(USUAL, OWN)? && has(former::SCHEMA, former::COPY)? => former::SCHEMA,
            None => USUAL,
        };
        let own = if !has(schema, OWN)? && has(schema, former::COPY)? { former::COPY } else { OWN };
        self.names.get_or_init(|| (schema.to_owned(), own));
        Ok(())
    }

    /// Makes what is missing there, and says how far the copy is. None when it has to begin.
    fn enter(&self, server: &mut Server, gateway: Option<&str>) -> Result<Option<(String, i64)>> {
        self.find(server)?;
        let ((name, _), (schema, own)) = (self.names(), self.inside());
        let plain = quoted(name);
        // Asked first, because making one takes a right that is not needed when it is there.
        if server.list(&format!("SELECT 1 FROM pg_namespace WHERE nspname = {plain}"))?.is_empty() {
            server.list(&format!("CREATE SCHEMA {schema}"))?;
        }
        let there = server.list(&format!(
            "SELECT c.relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname = {plain} AND c.relkind IN ('r', 'p', 'v', 'm', 'f')"
        ))?;
        let has = |name: &str| there.iter().any(|t| t == name);
        let ours = has(own);
        if let Some(table) = TABLES.iter().find(|t| !ours && has(t.name)) {
            bail!(
                "the schema {} already has a table {} of something else. Name another schema in WAVEPOST_POSTGRES_SCHEMA",
                name,
                table.name
            );
        }
        let whole = ours && TABLES.iter().all(|t| has(t.name));
        if !whole {
            let mut sql = format!(
                "CREATE TABLE IF NOT EXISTS {schema}.{own}
                 (gateway text NOT NULL, run text NOT NULL, upto bigint NOT NULL, copied_at timestamptz);"
            );
            TABLES.iter().for_each(|t| sql.push_str(&t.made(&schema, own)));
            server.list(&sql)?;
        }
        let lines = server.list(&format!("SELECT concat_ws(' ', gateway, upto, run) FROM {schema}.{own}"))?;
        let known = state(lines, gateway, ("schema", name), "WAVEPOST_POSTGRES_SCHEMA")?;
        Ok(known.filter(|_| whole))
    }

    fn begin(&self, gateway: &str, run: &str, upto: i64) -> String {
        let (schema, own) = self.inside();
        let all: Vec<_> = TABLES.iter().map(|t| format!("{schema}.{}", t.name)).collect();
        format!(
            "BEGIN; TRUNCATE {}; DELETE FROM {schema}.{own};
             INSERT INTO {schema}.{own} (gateway, run, upto) VALUES ({}, '{run}', {upto}); COMMIT",
            all.join(", "),
            quoted(gateway)
        )
    }

    fn trip(&self, changes: Changes, last: i64) -> String {
        let (schema, own) = self.inside();
        let mut sql = String::from("BEGIN;");
        for (n, (gone, here)) in changes {
            if !gone.is_empty() {
                sql.push_str(&TABLES[n].removal(&schema, &gone));
            }
            if !here.is_empty() {
                sql.push_str(&TABLES[n].arrival(&schema, &here));
            }
        }
        let _ = write!(sql, "UPDATE {schema}.{own} SET upto = {last}, copied_at = now(); COMMIT");
        sql
    }

    fn try_it(&self, gateway: Option<&str>) -> Result<()> {
        let mut server = Server::connect(&self.address)?;
        server.list("BEGIN")?;
        self.enter(&mut server, gateway)?;
        server.list("ROLLBACK")?;
        Ok(())
    }
}

/// The name of this gateway in the copy, once there is one.
pub fn gateway(c: &Connection) -> rusqlite::Result<Option<String>> {
    c.query_row("SELECT gateway FROM mirror_state", [], |r| r.get(0)).optional()
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct MirrorMetrics {
    /// Changed rows that are not in the copy yet.
    pub waiting: i64,
    /// Why the last attempt failed. Missing while all is well.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub struct Mirror {
    pub place: Target,
    store: Store,
    gateway: String,
    trouble: Mutex<Option<String>>,
}

/// Rows for one trip.
struct Batch {
    sql: Vec<String>,
    last: i64,
    full: bool,
}

impl Mirror {
    /// Begins to write down changes, or stops when there is no place for them.
    pub async fn open(place: Option<Target>, store: &Store) -> Result<Option<Arc<Self>>> {
        let noted = "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type = 'trigger' AND name GLOB 'mirror_*')";
        if place.is_none() && !store.read_now(|c| c.query_row(noted, [], |r| r.get::<_, bool>(0)))? {
            return Ok(None);
        }
        let on = place.is_some();
        let gateway = store
            .write(move |c| {
                // Made anew every time, because a new version may watch other columns.
                let old: Vec<String> = c
                    .prepare("SELECT name FROM sqlite_schema WHERE type = 'trigger' AND name GLOB 'mirror_*'")?
                    .query_map([], |r| r.get(0))?
                    .collect::<Result<_, _>>()?;
                for name in old {
                    c.execute_batch(&format!("DROP TRIGGER \"{name}\""))?;
                }
                if on {
                    TABLES.iter().try_for_each(|t| c.execute_batch(&t.triggers()))?;
                    let name = uuid::Uuid::new_v4().simple().to_string();
                    c.execute("INSERT OR IGNORE INTO mirror_state (one, gateway) VALUES (1, ?1)", [name])?;
                } else {
                    // From now on nobody writes down what changes, so a later start copies everything again.
                    c.execute_batch("DELETE FROM mirror_waiting; UPDATE mirror_state SET run = NULL")?;
                }
                gateway(c)
            })
            .await?;
        let Some(place) = place else { return Ok(None) };
        let gateway = gateway.context("the copy has no name")?;
        Ok(Some(Arc::new(Self { place, store: store.clone(), gateway, trouble: Mutex::default() })))
    }

    pub fn metrics(&self) -> Result<MirrorMetrics> {
        let waiting = self.store.read_now(|c| c.query_row("SELECT count(*) FROM mirror_waiting", [], |r| r.get(0)))?;
        Ok(MirrorMetrics { waiting, error: self.trouble.lock().clone() })
    }

    /// Opens a connection, and begins the copy again when the two sides do not belong together.
    fn connect(&self, runtime: &tokio::runtime::Handle) -> Result<Link> {
        let (mut server, there) = self.place.enter(&self.gateway)?;
        let (run, upto, newest) = self.store.read_now(|c| {
            c.query_row(
                "SELECT run, upto, coalesce((SELECT seq FROM sqlite_sequence WHERE name = 'mirror_waiting'), 0)
                 FROM mirror_state",
                [],
                |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)),
            )
        })?;
        // A side that came back from a backup is behind what the other remembers.
        let fits = |(theirs, at): &(String, i64)| run.as_ref() == Some(theirs) && (upto..=newest).contains(at);
        if there.as_ref().is_some_and(fits) {
            return Ok(server);
        }
        tracing::info!("copying everything to {}", self.place.name());
        let run = uuid::Uuid::new_v4().simple().to_string();
        let kept = run.clone();
        // This side first: if the other half fails, the names differ and it begins again.
        runtime.block_on(self.store.write(move |c| {
            c.execute("DELETE FROM mirror_waiting", [])?;
            c.execute("UPDATE mirror_state SET run = ?1, upto = ?2", params![kept, newest])?;
            for t in TABLES {
                let (key, first) = (t.key(""), t.columns[0].1);
                let sql = format!(
                    "INSERT INTO mirror_waiting (place, key) SELECT '{}', {key} FROM {} ORDER BY {first}",
                    t.name, t.here
                );
                c.execute(&sql, [])?;
            }
            Ok(())
        }))?;
        server.tell(&self.place.begin(&self.gateway, &run, newest))?;
        Ok(server)
    }

    fn batch(&self) -> Result<Option<Batch>> {
        self.store.read_now(|c| {
            let notes: Vec<(i64, String, String)> = c
                .prepare_cached("SELECT seq, place, key FROM mirror_waiting ORDER BY seq LIMIT ?1")?
                .query_map([ROWS as i64], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<Result<_, _>>()?;
            let mut full = notes.len() == ROWS;
            let (mut last, mut size) = (0, 0);
            let mut changes = Changes::new();
            for (seq, place, key) in notes {
                last = seq;
                let Some((n, table)) = TABLES.iter().enumerate().find(|(_, t)| t.name == place) else { continue };
                let (gone, here) = changes.entry(n).or_default();
                match table.row(c, &key)? {
                    Some(row) => {
                        size += row.to_string().len();
                        here.push(row);
                    }
                    None => gone.push(table.only(&key)),
                }
                if size > BYTES {
                    full = true;
                    break;
                }
            }
            if last == 0 {
                return Ok(None);
            }
            Ok(Some(Batch { sql: self.place.trip(changes, last), last, full }))
        })
    }

    /// Brings over everything that waits.
    fn carry(&self, server: &mut Option<Link>, runtime: &tokio::runtime::Handle) -> Result<()> {
        // Not before there is a connection, because the first one decides what waits.
        let mut to = match server.take() {
            Some(server) => server,
            None => self.connect(runtime)?,
        };
        while let Some(Batch { sql, last, full }) = self.batch()? {
            to.tell(&sql)?;
            runtime.block_on(self.store.write(move |c| {
                c.execute("DELETE FROM mirror_waiting WHERE seq <= ?1", [last])?;
                c.execute("UPDATE mirror_state SET upto = ?1", params![last])
            }))?;
            if !full {
                break;
            }
        }
        *server = Some(to);
        Ok(())
    }
}

/// Runs until the gateway is gone. A thread of its own, because a server that does not answer may not keep the program
/// from stopping.
pub fn run(mirror: &Arc<Mirror>) -> Result<()> {
    let (mirror, runtime) = (Arc::downgrade(mirror), tokio::runtime::Handle::current());
    std::thread::Builder::new().name("live-copy".into()).spawn(move || work(&mirror, &runtime))?;
    Ok(())
}

fn work(mirror: &Weak<Mirror>, runtime: &tokio::runtime::Handle) {
    let mut server = None;
    let mut pause = OFTEN;
    while let Some(here) = mirror.upgrade() {
        let name = here.place.name();
        let trouble = here.carry(&mut server, runtime).err().map(|e| format!("{e:#}"));
        let before = std::mem::replace(&mut *here.trouble.lock(), trouble.clone());
        drop(here);
        match (&before, &trouble) {
            (None, Some(why)) => tracing::warn!(error = why, "{name} does not take the copy, so changes wait here"),
            (Some(_), None) => tracing::info!("{name} takes the copy again"),
            _ => {}
        }
        pause = if trouble.is_some() { (pause * 2).min(Duration::from_secs(60)) } else { OFTEN };
        std::thread::sleep(pause);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEVICE: &str = "INSERT INTO devices (id, session, created_at) VALUES ('d', 1, 0)";

    async fn opened(dir: &std::path::Path, on: bool) -> (Store, Option<Arc<Mirror>>) {
        let store = Store::open(&dir.join("t.db")).unwrap();
        let address = Address::parse("postgres://nobody@localhost:1/none").unwrap();
        let place = on.then(|| Target::Postgres(Place::new(address, Some("a\"b".into()))));
        let mirror = Mirror::open(place, &store).await.unwrap();
        (store, mirror)
    }

    fn waiting(store: &Store) -> Vec<(i64, String, String)> {
        let sql = "SELECT seq, place, key FROM mirror_waiting ORDER BY seq";
        let read = |c: &Connection| {
            c.prepare(sql)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Result<Vec<_>, _>>()
        };
        store.read_now(read).unwrap()
    }

    async fn sql(store: &Store, sql: &'static str) {
        store.write(move |c| c.execute_batch(sql)).await.unwrap();
    }

    #[tokio::test]
    async fn every_change_is_written_down_once_and_with_a_new_number() {
        let dir = tempfile::tempdir().unwrap();
        let (store, mirror) = opened(dir.path(), true).await;
        sql(&store, DEVICE).await;
        sql(&store, "INSERT OR IGNORE INTO votes VALUES ('d', 'm', 'v', '[\"a\"]', 1)").await;
        let first = waiting(&store);
        assert_eq!(first.iter().map(|n| n.1.as_str()).collect::<Vec<_>>(), ["devices", "votes"]);
        assert_eq!(first[1].2, r#"["d","m","v"]"#);

        // The number has to grow, also when the statement around the trigger says IGNORE or REPLACE.
        for change in [
            "INSERT OR REPLACE INTO votes VALUES ('d', 'm', 'v', '[\"b\"]', 2)",
            "UPDATE OR IGNORE votes SET at = 3",
            "DELETE FROM votes",
            "INSERT OR IGNORE INTO votes VALUES ('d', 'm', 'v', '[]', 4)",
        ] {
            let before = waiting(&store);
            sql(&store, change).await;
            let after = waiting(&store);
            assert_eq!(after.len(), 2, "{change}");
            assert!(after[1].0 > before[1].0, "{change}");
        }
        // A row with another key leaves the old one behind, and what goes with its device is written down too.
        sql(&store, "INSERT INTO chats (device_id, chat) VALUES ('d', 'a'); DELETE FROM mirror_waiting").await;
        sql(&store, "UPDATE chats SET chat = 'b'").await;
        let mut keys: Vec<_> = waiting(&store).into_iter().map(|n| n.2).collect();
        keys.sort();
        assert_eq!(keys, [r#"["d","a"]"#, r#"["d","b"]"#]);
        sql(&store, "DELETE FROM mirror_waiting; DELETE FROM devices").await;
        assert_eq!(waiting(&store).len(), 3);
        // What does not go there is no reason for a trip.
        sql(&store, DEVICE).await;
        sql(
            &store,
            "INSERT INTO messages (device_id, id, chat, from_me, kind, state, created_at, updated_at)
            VALUES ('d', 'm', 'c', 1, 'text', 0, 0, 0); DELETE FROM mirror_waiting; UPDATE messages SET attempts = 2",
        )
        .await;
        assert_eq!(waiting(&store), []);
        drop(mirror);

        // Without a place nothing is written down any more, and the next one begins again.
        let (store, mirror) = opened(dir.path(), false).await;
        assert!(mirror.is_none());
        sql(&store, "UPDATE mirror_state SET run = run; UPDATE messages SET state = 2").await;
        assert_eq!(waiting(&store), []);
    }

    #[tokio::test]
    async fn nothing_is_asked_of_the_server_while_nothing_changes() {
        let dir = tempfile::tempdir().unwrap();
        let (store, mirror) = opened(dir.path(), true).await;
        let mirror = mirror.unwrap();
        sql(&store, DEVICE).await;
        assert!(mirror.batch().unwrap().is_some());
        sql(&store, "DELETE FROM mirror_waiting").await;
        // What is read, and what is written in the same words as before, is no change.
        sql(&store, "SELECT * FROM devices; UPDATE devices SET created_at = created_at").await;
        assert!(mirror.batch().unwrap().is_none(), "{:?}", waiting(&store));
    }

    #[tokio::test]
    async fn a_trip_holds_rows_as_they_are_now_and_no_text_can_leave_its_place() {
        let dir = tempfile::tempdir().unwrap();
        let (store, mirror) = opened(dir.path(), true).await;
        let mirror = mirror.unwrap();
        assert!(mirror.batch().unwrap().is_none());
        sql(&store, DEVICE).await;
        sql(&store, r#"INSERT INTO messages (device_id, id, chat, from_me, kind, body, content, state, created_at, updated_at)
            VALUES ('d', 'm', 'c', 1, 'text', 'it''s \''' || char(0) || '; DROP', '{"a\u0000":"\\u0000 \u0000x"}', 3, 1700000000, 0);
            INSERT INTO chats (device_id, chat, muted_until) VALUES ('d', 'c', -1), ('d', 'gone', 0);
            DELETE FROM chats WHERE chat = 'gone';
            INSERT INTO reactions VALUES ('d', 'm', 'p', '👍', 5), ('d', 'm', 'q', '👍', 5);
            UPDATE reactions SET emoji = '' WHERE sender = 'p'"#)
        .await;
        let Batch { sql, last, full } = mirror.batch().unwrap().unwrap();
        assert!(!full && last == waiting(&store).last().unwrap().0);
        let [sql] = &sql[..] else { panic!("{sql:?}") };
        for part in [
            r#""text":"it''s \\\\''; DROP""#,
            r#""content":{"a":"\\\\u0000 x"}"#,
            r#""state":"delivered""#,
            r#""created_at":"2023-11-14T22:13:20Z""#,
            r#""muted_until":"infinity""#,
            r#"DELETE FROM "a""b".chats t USING json_populate_recordset(NULL::"a""b".chats, E'[{"device_id":"d","id":"gone"}]') k WHERE t.device_id = k.device_id AND t.id = k.id;"#,
            "ON CONFLICT (device_id, id) DO UPDATE SET name = EXCLUDED.name",
            r#".reactions, E'[{"device_id":"d","message":"m","sender":"p"}]') k WHERE"#,
        ] {
            assert!(sql.contains(part), "{part}\nis not in\n{sql}");
        }
        assert_eq!(sql.matches("👍").count(), 1, "{sql}");
        assert!(sql.starts_with("BEGIN;") && sql.ends_with("COMMIT"));
    }

    /// Runs with a server: WAVEPOST_TEST_POSTGRES=postgres://postgres:password@127.0.0.1:5432
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "needs a server, see scripts/try-servers.sh"]
    async fn a_real_server_holds_the_same_rows_whatever_happens_to_it() {
        let address = std::env::var("WAVEPOST_TEST_POSTGRES").expect("WAVEPOST_TEST_POSTGRES names a server");
        let address = Address::parse(&format!("{address}/postgres")).unwrap();
        let schema = format!("Copy '\"{}", uuid::Uuid::new_v4().simple());
        let place = Place::new(address.clone(), Some(schema.clone()));
        let inside = place.inside().0;
        let ask =
            |sql: String| Server::connect(&address).unwrap().list(&sql).unwrap_or_else(|e| panic!("{sql}: {e:#}"));
        let until = async |sql: &str, wanted: &str| {
            let sql = sql.replace("@", &inside);
            for _ in 0..80 {
                if Server::connect(&address).unwrap().list(&sql).is_ok_and(|found| found.join(",") == wanted) {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            panic!("{sql} is {:?} and not {wanted}", ask(sql.clone()));
        };
        let cut = || {
            let sql =
                "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE pid <> pg_backend_pid() AND query LIKE ";
            ask(format!("{sql}{}", quoted(&format!("%{}%", &schema[7..]))));
        };

        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("t.db")).unwrap();
        sql(&store, DEVICE).await;
        sql(&store, r#"INSERT INTO messages (device_id, id, chat, from_me, kind, body, content, metadata, state, created_at, updated_at)
            VALUES ('d', 'before', 'c', 0, 'text', 'it''s \ "é" 😀' || char(0), '{"type":"text","text":"a\u0000b"}', '{"order":7}', 3, 1700000000, 1);
            INSERT INTO people (device_id, id, own_name, updated_at) VALUES ('d', 'p', 'Ani', 1);
            INSERT INTO chats (device_id, chat, muted_until) VALUES ('d', 'c', -1)"#)
        .await;
        let mirror = Mirror::open(Some(Target::Postgres(place.clone())), &store).await.unwrap().unwrap();
        run(&mirror).unwrap();
        until("SELECT text FROM @.messages", "it's \\ \"é\" 😀").await;
        until("SELECT content->>'text' || (metadata->'order')::text || state FROM @.messages", "ab7delivered").await;
        until("SELECT (created_at = '2023-11-14 22:13:20+00' AND NOT from_me)::text FROM @.messages", "true").await;
        until("SELECT name FROM @.contacts", "Ani").await;
        until("SELECT (muted_until > now() + interval '100 years')::text FROM @.chats", "true").await;

        // Changes and removals, also in one trip.
        sql(&store, "UPDATE messages SET state = 4; UPDATE people SET id = 'q'; INSERT INTO reactions VALUES ('d', 'before', 'p', '👍', 5);
            DELETE FROM chats").await;
        until("SELECT state FROM @.messages", "read").await;
        until("SELECT id FROM @.contacts", "q").await;
        until("SELECT emoji FROM @.reactions", "👍").await;
        until("SELECT count(*) FROM @.chats", "0").await;
        for _ in 0..50 {
            tokio::time::sleep(Duration::from_millis(100)).await;
            if waiting(&store).is_empty() {
                break;
            }
        }
        assert_eq!(waiting(&store), []);

        // The connection breaks, then the server comes back from an old backup, then somebody removes a table.
        cut();
        sql(&store, "UPDATE people SET note = 'one'").await;
        until("SELECT note FROM @.contacts", "one").await;
        ask(format!(
            "UPDATE {inside}.{OWN} SET upto = 1; DELETE FROM {inside}.messages; UPDATE {inside}.contacts SET note = 'old'"
        ));
        cut();
        sql(&store, "UPDATE devices SET name = 'Shop'").await;
        until("SELECT note FROM @.contacts", "one").await;
        until("SELECT count(*) FROM @.messages", "1").await;
        ask(format!("DROP TABLE {inside}.reactions"));
        cut();
        sql(&store, "UPDATE devices SET name = 'Shop 2'").await;
        until("SELECT emoji FROM @.reactions", "👍").await;
        // The rows are there a moment before the trip has ended here.
        for _ in 0..80 {
            if mirror.metrics().unwrap().error.is_none() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert_eq!(mirror.metrics().unwrap().error, None);
        place.try_it(Some(&mirror.gateway)).unwrap();

        // Another gateway does not write over it, and neither does this one over tables of somebody else.
        let other = tempfile::tempdir().unwrap();
        let second = Store::open(&other.path().join("t.db")).unwrap();
        let mirror = Mirror::open(Some(Target::Postgres(place.clone())), &second).await.unwrap().unwrap();
        let why = |mirror: &Mirror| format!("{:#}", mirror.connect(&tokio::runtime::Handle::current()).err().unwrap());
        assert!(why(&mirror).contains("the copy of another gateway"));
        until("SELECT count(*) FROM @.messages", "1").await;
        ask(format!("DROP SCHEMA {inside} CASCADE; CREATE SCHEMA {inside}; CREATE TABLE {inside}.messages (mine int)"));
        assert!(why(&mirror).contains("already has a table messages of something else"));
        assert_eq!(ask(format!("SELECT count(*) FROM {inside}.messages")), ["0"]);
        ask(format!("DROP SCHEMA {inside} CASCADE"));

        // Without a schema in the settings: a copy that 1.2 made keeps its names, and a new one gets those of today.
        let names = || {
            let place = Place::new(address.clone(), None);
            place.try_it(Some("shop")).unwrap();
            let (schema, own) = place.names();
            format!("{schema}.{own}")
        };
        let old = format!("{}.{}", former::SCHEMA, former::COPY);
        assert_eq!(names(), "wavepost.wavepost_copy");
        ask(format!(
            "CREATE SCHEMA {}; CREATE TABLE {old} (gateway text NOT NULL, run text NOT NULL, upto bigint NOT NULL, copied_at timestamptz)",
            former::SCHEMA
        ));
        assert_eq!(names(), old);
        ask(format!("DROP SCHEMA {} CASCADE", former::SCHEMA));
    }

    /// Runs with a server: WAVEPOST_TEST_MYSQL=mysql://root:password@127.0.0.1:3306, once with MySQL and once with MariaDB.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "needs a server, see scripts/try-servers.sh"]
    async fn a_real_mysql_holds_the_same_rows_whatever_happens_to_it() {
        let server = std::env::var("WAVEPOST_TEST_MYSQL").expect("WAVEPOST_TEST_MYSQL names a server");
        let name = format!("copy-{}", uuid::Uuid::new_v4().simple());
        let at = |database: &str| mysql::Address::parse(&format!("{server}/{database}")).unwrap();
        let (root, address) = (at("mysql"), at(&name));
        let ask = |to: &mysql::Address, sql: &str| {
            mysql::Server::connect(to).and_then(|mut s| s.list(sql)).unwrap_or_else(|e| panic!("{sql}: {e:#}"))
        };
        let until = async |sql: &str, wanted: &str| {
            for _ in 0..150 {
                let found = mysql::Server::connect(&address).and_then(|mut s| s.list(sql));
                if found.is_ok_and(|found| found.join(",") == wanted) {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            panic!("{sql} is {:?} and not {wanted}", ask(&address, sql));
        };
        let cut = || {
            let others = "SELECT id FROM information_schema.processlist WHERE id <> connection_id() AND db = ";
            for id in ask(&root, &format!("{others}'{name}'")) {
                // One that has just left is no trouble.
                let _ = mysql::Server::connect(&root).and_then(|mut s| s.list(&format!("KILL {id}")));
            }
        };
        ask(&root, &format!("CREATE DATABASE `{name}`"));

        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("t.db")).unwrap();
        sql(&store, DEVICE).await;
        // Ids that differ in a letter or in a space at the end, one that is too long, and JSON that is too deep.
        sql(&store, r#"INSERT INTO messages (device_id, id, chat, from_me, kind, body, content, metadata, state, created_at, updated_at)
            VALUES ('d', 'before', 'c', 0, 'text', 'it''s \ "é" 😀' || char(0), '{"type":"text","text":"a\u0000b"}', '{"order":7}', 3, 1700000000, 1);
            INSERT INTO people (device_id, id, own_name, updated_at) VALUES ('d', 'p', 'Ani', 1), ('d', 'P', 'Ben', 1);
            INSERT INTO reactions VALUES ('d', 'm', 'p', 'a', 5), ('d', 'm ', 'p', 'b', 5), ('d', printf('%0400d', 1), 'p', 'c', 5);
            INSERT INTO votes VALUES ('d', 'm', 'v', printf('%.*c', 50, '[') || printf('%.*c', 50, ']'), 1);
            INSERT INTO chats (device_id, chat, muted_until) VALUES ('d', 'c', -1)"#)
        .await;
        let target = Target::Mysql(address.clone());
        target.try_it(None).unwrap();
        assert_eq!(ask(&address, "SHOW TABLES"), Vec::<String>::new(), "the doctor leaves nothing");
        let mirror = Mirror::open(Some(target.clone()), &store).await.unwrap().unwrap();
        run(&mirror).unwrap();
        until("SELECT text FROM messages", "it's \\ \"é\" 😀").await;
        let parts = "json_unquote(json_extract(content, '$.text')), json_extract(metadata, '$.order'), state, from_me";
        until(&format!("SELECT concat({parts}) FROM messages"), "ab7delivered0").await;
        until("SELECT created_at FROM messages", "2023-11-14 22:13:20").await;
        until("SELECT name FROM contacts ORDER BY id", "Ben,Ani").await;
        until("SELECT emoji FROM reactions ORDER BY emoji", "a,b,c").await;
        until("SELECT json_type(options) FROM votes", "STRING").await;
        until("SELECT muted_until > utc_timestamp() + INTERVAL 100 YEAR FROM chats", "1").await;

        // Changes and removals, also in one trip.
        sql(
            &store,
            "UPDATE messages SET state = 4; UPDATE people SET id = 'q' WHERE id = 'p'; UPDATE votes SET options = '[]';
            DELETE FROM reactions WHERE message <> 'm'; DELETE FROM chats",
        )
        .await;
        until("SELECT state FROM messages", "read").await;
        until("SELECT id FROM contacts ORDER BY id", "P,q").await;
        until("SELECT emoji FROM reactions", "a").await;
        until("SELECT json_type(options) FROM votes", "ARRAY").await;
        until("SELECT count(*) FROM chats", "0").await;
        for _ in 0..50 {
            tokio::time::sleep(Duration::from_millis(100)).await;
            if waiting(&store).is_empty() {
                break;
            }
        }
        assert_eq!(waiting(&store), []);

        // The connection breaks, then the server comes back from an old backup, then somebody removes a table.
        cut();
        sql(&store, "UPDATE people SET note = 'one'").await;
        until("SELECT note FROM contacts", "one,one").await;
        ask(&address, "UPDATE wavepost_copy SET upto = 1");
        ask(&address, "DELETE FROM messages");
        cut();
        sql(&store, "UPDATE devices SET name = 'Shop'").await;
        until("SELECT count(*) FROM messages", "1").await;
        until("SELECT name FROM devices", "Shop").await;
        ask(&address, "DROP TABLE reactions");
        cut();
        sql(&store, "UPDATE devices SET name = 'Shop 2'").await;
        until("SELECT emoji FROM reactions", "a").await;
        until("SELECT name FROM devices", "Shop 2").await;
        target.try_it(Some(&mirror.gateway)).unwrap();

        // Another gateway does not write over it, and neither does this one over tables of somebody else.
        let other = tempfile::tempdir().unwrap();
        let second = Store::open(&other.path().join("t.db")).unwrap();
        let mirror = Mirror::open(Some(target), &second).await.unwrap().unwrap();
        let why = |mirror: &Mirror| format!("{:#}", mirror.connect(&tokio::runtime::Handle::current()).err().unwrap());
        assert!(why(&mirror).contains("the copy of another gateway"));
        until("SELECT count(*) FROM messages", "1").await;
        ask(&root, &format!("DROP DATABASE `{name}`"));
        ask(&root, &format!("CREATE DATABASE `{name}`"));
        ask(&address, "CREATE TABLE messages (mine int)");
        assert!(why(&mirror).contains("already has a table messages of something else"));
        ask(&root, &format!("DROP DATABASE `{name}`"));
    }
}
