//! SQLite with one writer thread. Writes that arrive together share one commit, so each caller gets a durable
//! answer without paying for its own fsync.

use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

use anyhow::{Context, Result, anyhow};
use parking_lot::Mutex;
use rusqlite::config::DbConfig;
use rusqlite::{Connection, ffi};
use tokio::sync::oneshot;

use crate::former;
use crate::guard;
use crate::seal::{self, Seal};

const MAX_GROUP: usize = 512;
/// Questions a connection remembers the plan of. All that a busy number asks fit in.
const PLANS: usize = 256;

type Done = Box<dyn FnOnce(Result<(), String>) + Send>;
type Job = Box<dyn FnOnce(&Connection) -> Done + Send>;

#[derive(Clone)]
pub struct Store {
    /// Everything the gateway keeps lives in this one folder.
    pub folder: PathBuf,
    writer: mpsc::Sender<Job>,
    events: tokio::sync::watch::Sender<i64>,
    readers: Arc<Readers>,
    /// What the secrets in it are sealed with. See `seal`.
    key: Option<Arc<str>>,
}

const IDLE: usize = 16;

struct Readers {
    path: PathBuf,
    seal: Seal,
    idle: Mutex<Vec<Connection>>,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS devices (
    id TEXT PRIMARY KEY,
    session INTEGER NOT NULL UNIQUE,
    jid TEXT,
    name TEXT,
    business INTEGER NOT NULL DEFAULT 0,
    settings TEXT NOT NULL DEFAULT '{}',
    proxy TEXT,
    linked_at INTEGER,
    restricted_until INTEGER,
    restricted_reason TEXT,
    created_at INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS messages (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    chat TEXT NOT NULL,
    sender TEXT,
    from_me INTEGER NOT NULL,
    kind TEXT NOT NULL,
    body TEXT,
    content TEXT,
    extras TEXT,
    raw BLOB,
    metadata TEXT,
    reply_to TEXT,
    state INTEGER NOT NULL,
    error_code TEXT,
    error TEXT,
    idempotency_key TEXT,
    request_hash BLOB,
    send_at INTEGER,
    edited_at INTEGER,
    deleted_at INTEGER,
    not_before INTEGER NOT NULL DEFAULT 0,
    attempts INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE (device_id, id, chat)
) STRICT;
CREATE INDEX IF NOT EXISTS messages_queue ON messages (device_id, not_before, seq) WHERE from_me = 1 AND state IN (0, 1);
-- Lists follow the time of a message. What the phone remembers comes late and still belongs between the others.
CREATE INDEX IF NOT EXISTS messages_refused ON messages (device_id, created_at, seq) WHERE state = -1;
CREATE INDEX IF NOT EXISTS messages_of_chat ON messages (device_id, chat, created_at, seq);
-- For the lists of one number. It holds what they filter by, so that a rare kind is found without reading the messages.
CREATE INDEX IF NOT EXISTS messages_of_device ON messages (device_id, created_at, seq, from_me, kind);
-- Those of the versions before 1.3 followed the order of arrival.
DROP INDEX IF EXISTS messages_failed;
DROP INDEX IF EXISTS messages_chat;
DROP INDEX IF EXISTS messages_device;
CREATE UNIQUE INDEX IF NOT EXISTS messages_key ON messages (device_id, idempotency_key) WHERE idempotency_key IS NOT NULL;
CREATE TABLE IF NOT EXISTS chats (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    chat TEXT NOT NULL,
    name TEXT,
    first_out_at INTEGER,
    last_in_at INTEGER,
    last_out_at INTEGER,
    last_at INTEGER,
    unread INTEGER NOT NULL DEFAULT 0,
    archived INTEGER NOT NULL DEFAULT 0,
    pinned_at INTEGER,
    muted_until INTEGER,
    disappearing INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (device_id, chat)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS people (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    lid TEXT,
    saved_name TEXT,
    own_name TEXT,
    username TEXT,
    note TEXT,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (device_id, id)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS calls (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    caller TEXT NOT NULL,
    creator TEXT NOT NULL,
    group_id TEXT,
    video INTEGER NOT NULL,
    state TEXT NOT NULL,
    auto_rejected INTEGER NOT NULL,
    reason TEXT,
    platform TEXT,
    version TEXT,
    started_at INTEGER NOT NULL,
    answered_at INTEGER,
    ended_at INTEGER,
    direction TEXT NOT NULL DEFAULT 'incoming',
    recording TEXT,
    PRIMARY KEY (device_id, id)
) STRICT, WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS calls_recent ON calls (device_id, started_at DESC);
-- The words of messages, for search. It holds only the index and reads the text from the messages themselves.
CREATE VIRTUAL TABLE IF NOT EXISTS words USING fts5(body, content='messages', content_rowid='seq',
    tokenize='unicode61 remove_diacritics 2');
CREATE TRIGGER IF NOT EXISTS words_new AFTER INSERT ON messages WHEN new.body IS NOT NULL BEGIN
    INSERT INTO words (rowid, body) VALUES (new.seq, new.body);
END;
CREATE TRIGGER IF NOT EXISTS words_gone AFTER DELETE ON messages WHEN old.body IS NOT NULL BEGIN
    INSERT INTO words (words, rowid, body) VALUES ('delete', old.seq, old.body);
END;
CREATE TRIGGER IF NOT EXISTS words_changed AFTER UPDATE OF body ON messages BEGIN
    INSERT INTO words (words, rowid, body) SELECT 'delete', old.seq, old.body WHERE old.body IS NOT NULL;
    INSERT INTO words (rowid, body) SELECT new.seq, new.body WHERE new.body IS NOT NULL;
END;
CREATE TABLE IF NOT EXISTS reactions (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    message TEXT NOT NULL,
    sender TEXT NOT NULL,
    emoji TEXT NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (device_id, message, sender)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS votes (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    message TEXT NOT NULL,
    voter TEXT NOT NULL,
    options TEXT NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (device_id, message, voter)
) STRICT, WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS chats_recent ON chats (device_id, last_at DESC);
-- As the list of chats stands, so its first page is read without looking at every chat. The last two are for counting.
CREATE INDEX IF NOT EXISTS chats_listed ON chats (device_id, pinned_at IS NULL, last_at DESC, chat, archived, unread);
CREATE INDEX IF NOT EXISTS chats_unread ON chats (device_id, pinned_at IS NULL, last_at DESC, chat, archived, unread)
    WHERE unread > 0;
-- The answers to requests that came with an Idempotency-Key, for a day.
CREATE TABLE IF NOT EXISTS repeats (
    name TEXT PRIMARY KEY,
    asked BLOB NOT NULL,
    answer TEXT NOT NULL,
    at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS webhooks (
    id TEXT PRIMARY KEY,
    device_id TEXT REFERENCES devices(id) ON DELETE CASCADE,
    config TEXT NOT NULL,
    created_at INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS deliveries (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    request_id TEXT NOT NULL,
    webhook_id TEXT NOT NULL,
    url TEXT NOT NULL,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    event TEXT NOT NULL,
    body TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    next_at INTEGER,
    done_at INTEGER,
    status INTEGER,
    error TEXT,
    took_ms INTEGER,
    created_at INTEGER NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS deliveries_due ON deliveries (next_at, seq) WHERE next_at IS NOT NULL;
CREATE INDEX IF NOT EXISTS deliveries_retry ON deliveries (webhook_id, device_id, seq)
    WHERE next_at IS NOT NULL AND attempts > 0;
CREATE INDEX IF NOT EXISTS deliveries_result_retry ON deliveries
    (webhook_id, device_id, iif(json_valid(body), body ->> '$.payload.id', NULL), seq)
    WHERE next_at IS NOT NULL AND attempts > 0 AND event IN ('message.sent', 'message.failed');
CREATE INDEX IF NOT EXISTS deliveries_log ON deliveries (webhook_id, seq DESC);
CREATE TABLE IF NOT EXISTS tries (
    delivery INTEGER NOT NULL REFERENCES deliveries(seq) ON DELETE CASCADE,
    n INTEGER NOT NULL,
    at INTEGER NOT NULL,
    status INTEGER,
    error TEXT,
    took_ms INTEGER NOT NULL,
    PRIMARY KEY (delivery, n)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS events (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id TEXT NOT NULL,
    event TEXT NOT NULL,
    data TEXT NOT NULL,
    at INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS templates (
    id TEXT PRIMARY KEY,
    content TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS schedules (
    id TEXT PRIMARY KEY,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    plan TEXT NOT NULL,
    status TEXT NOT NULL,
    next_run_at INTEGER,
    runs INTEGER NOT NULL DEFAULT 0,
    last_run_at INTEGER,
    last_message_id TEXT,
    last_error TEXT,
    request_key TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS schedules_due ON schedules (next_run_at) WHERE next_run_at IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS schedules_key ON schedules (device_id, request_key) WHERE request_key IS NOT NULL;
CREATE TABLE IF NOT EXISTS blasts (
    id TEXT PRIMARY KEY,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    content TEXT NOT NULL,
    interval_seconds INTEGER NOT NULL,
    check_numbers INTEGER NOT NULL,
    status TEXT NOT NULL,
    next_at INTEGER,
    starts_at INTEGER NOT NULL,
    last_error TEXT,
    request_key TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS blast_resumes (
    blast_id TEXT PRIMARY KEY REFERENCES blasts(id) ON DELETE CASCADE,
    at INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS blast_follow_ups (
    blast_id TEXT PRIMARY KEY REFERENCES blasts(id) ON DELETE CASCADE,
    follow_up_id TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS blasts_due ON blasts (next_at) WHERE next_at IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS blasts_key ON blasts (device_id, request_key) WHERE request_key IS NOT NULL;
CREATE TABLE IF NOT EXISTS blast_people (
    blast_id TEXT NOT NULL REFERENCES blasts(id) ON DELETE CASCADE,
    n INTEGER NOT NULL,
    chat TEXT NOT NULL,
    variables TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    message_id TEXT,
    error TEXT,
    PRIMARY KEY (blast_id, n)
) STRICT, WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS blast_waiting ON blast_people (blast_id, n) WHERE status = 'pending';
CREATE INDEX IF NOT EXISTS blast_chat ON blast_people (chat, blast_id);
-- Keep the confirmed result when retention removes the original message.
CREATE TRIGGER IF NOT EXISTS blast_result AFTER DELETE ON messages
WHEN old.from_me = 1 AND old.state IN (-1, 2, 3, 4) AND old.metadata IS NOT NULL BEGIN
    UPDATE blast_people SET status = CASE old.state
        WHEN 2 THEN 'sent' WHEN 3 THEN 'delivered' WHEN 4 THEN 'read' ELSE 'failed' END
    WHERE status = 'handed' AND chat = old.chat AND message_id = old.id
        AND blast_id IN (SELECT id FROM blasts WHERE device_id = old.device_id
            AND id = iif(json_valid(old.metadata), old.metadata ->> '$.blast', NULL));
END;
CREATE TABLE IF NOT EXISTS opt_outs (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    chat TEXT NOT NULL,
    source TEXT NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (device_id, chat)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS rules (
    id TEXT PRIMARY KEY,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    config TEXT NOT NULL,
    hits INTEGER NOT NULL DEFAULT 0,
    last_at INTEGER,
    created_at INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS rule_uses (
    rule_id TEXT NOT NULL REFERENCES rules(id) ON DELETE CASCADE,
    chat TEXT NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (rule_id, chat)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS bots (
    id TEXT PRIMARY KEY,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    config TEXT NOT NULL,
    answers INTEGER NOT NULL DEFAULT 0,
    last_at INTEGER,
    last_error TEXT,
    last_error_at INTEGER,
    created_at INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS bot_talks (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    chat TEXT NOT NULL,
    bot_id TEXT REFERENCES bots(id) ON DELETE CASCADE,
    talk TEXT NOT NULL,
    memory TEXT NOT NULL,
    options TEXT NOT NULL,
    variables TEXT NOT NULL,
    quiet_until INTEGER NOT NULL,
    why TEXT,
    started_at INTEGER NOT NULL,
    last_at INTEGER NOT NULL,
    nudge_at INTEGER,
    ends_at INTEGER,
    counted_from INTEGER NOT NULL,
    counted INTEGER NOT NULL,
    PRIMARY KEY (device_id, chat)
) STRICT, WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS bot_talks_bot ON bot_talks (bot_id);
CREATE TABLE IF NOT EXISTS bot_waiting (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    chat TEXT NOT NULL,
    message TEXT NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (device_id, chat, message)
) STRICT;
CREATE TABLE IF NOT EXISTS secrets (name TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS live_channels (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    channel TEXT NOT NULL,
    since INTEGER NOT NULL,
    renewed_at INTEGER,
    next_at INTEGER NOT NULL,
    error TEXT,
    PRIMARY KEY (device_id, channel)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS stars (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    message TEXT NOT NULL,
    PRIMARY KEY (device_id, message)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS key_places (
    key_id TEXT PRIMARY KEY REFERENCES keys(id) ON DELETE CASCADE,
    addresses TEXT NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS keys (
    id TEXT PRIMARY KEY,
    hash BLOB NOT NULL UNIQUE,
    name TEXT NOT NULL,
    scopes TEXT NOT NULL,
    devices TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    expires_at INTEGER
) STRICT;
CREATE TABLE IF NOT EXISTS key_paces (
    key_id TEXT PRIMARY KEY REFERENCES keys(id) ON DELETE CASCADE,
    per_minute INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS key_uses (
    key_id TEXT PRIMARY KEY REFERENCES keys(id) ON DELETE CASCADE,
    at INTEGER NOT NULL
) STRICT;
";

/// SQLite counts the memory of the whole program behind one lock, and readers on many cores spend their time waiting for
/// it. Nobody asks for the count. It can only be switched off before the first database is opened.
pub fn count_no_memory() {
    // SAFETY: this option takes one int, and the call is refused when SQLite works already.
    let done = unsafe { ffi::sqlite3_config(ffi::SQLITE_CONFIG_MEMSTATUS, 0) };
    debug_assert_eq!(done, ffi::SQLITE_OK);
}

/// A question keeps its plan. Without this SQLite looks at the values too and plans most questions anew each time, which
/// took nine tenths of the work for a page of messages.
fn keep_plans(conn: &Connection) -> rusqlite::Result<()> {
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_QPSG, true)?;
    conn.set_prepared_statement_cache_capacity(PLANS);
    Ok(())
}

fn connect(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;")?;
    keep_plans(&conn)?;
    Ok(conn)
}

/// SQLite keeps one temporary folder for the process. A trial restore or export must never
/// point a running gateway at a scratch folder that is about to disappear.
pub fn use_temp_folder(folder: &Path) -> rusqlite::Result<()> {
    static SET: Mutex<bool> = Mutex::new(false);
    let mut set = SET.lock();
    if !*set {
        Connection::open_in_memory()?.pragma_update(None, "temp_store_directory", folder.to_string_lossy())?;
        *set = true;
    }
    Ok(())
}

/// A checkpoint may return a row successfully even though a reader kept the log open.
pub(crate) fn checkpoint(c: &Connection) -> rusqlite::Result<()> {
    let busy = c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get::<_, bool>(0))?;
    if busy {
        return Err(rusqlite::Error::SqliteFailure(
            ffi::Error::new(ffi::SQLITE_BUSY),
            Some("A reader still needs the database log. Try again after it finishes.".into()),
        ));
    }
    Ok(())
}

/// A synced file can still disappear in a power cut until its directory entry is durable.
pub fn sync_dir(folder: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    std::fs::File::open(if folder.as_os_str().is_empty() { Path::new(".") } else { folder })?.sync_all()?;
    #[cfg(not(unix))]
    let _ = folder;
    Ok(())
}

/// Files that tell about a running gateway only: its locks, the mark that it has not ended yet, and where a shard
/// answers. On another machine that port belongs to nobody, or to somebody else.
pub(crate) const PASSING: [&str; 4] = ["wavepost.lock", "running", crate::cluster::SHARD_PORT, former::LOCK];

/// The writer has set up the file. Doing it again here takes a lock, and the first readers would wait for each other.
fn reader(path: &Path, seal: &Seal) -> rusqlite::Result<Connection> {
    let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    seal.teach(&conn)?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    conn.pragma_update(None, "query_only", true)?;
    keep_plans(&conn)?;
    Ok(conn)
}

/// Two programs on one folder would both send what waits in it, and WhatsApp would throw one of them out again and again.
/// The folder is free again when the returned files are closed, also after a crash.
pub fn alone(folder: &Path) -> Result<Vec<std::fs::File>> {
    let names = std::iter::once(PASSING[0]).chain(former::lock(folder)?);
    let locks = names.map(|name| locked(folder, name)).collect::<Result<_>>()?;
    crate::backup::finish_restore(folder)?;
    Ok(locks)
}

fn locked(folder: &Path, name: &str) -> Result<std::fs::File> {
    let path = folder.join(name);
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(|e| crate::doctor::cannot_use_folder(folder, e))?;
    match file.try_lock() {
        Err(std::fs::TryLockError::WouldBlock) => anyhow::bail!(
            "Another WavePost works with the data folder {}. Stop that one, or give this one its own folder with WAVEPOST_DATA.",
            folder.display()
        ),
        // Some network disks know no locks. Then nobody can tell, and it starts as before.
        Err(std::fs::TryLockError::Error(e)) => {
            tracing::warn!(error = %e, "this disk cannot keep a second WavePost away")
        }
        Ok(()) => {}
    }
    Ok(file)
}

/// What changes in tables that older folders have already, one step after the other. A new table belongs in SCHEMA.
/// Never change a step that was released: folders remember how many they have behind them.
const STEPS: &[&str] = &[];

/// Up to 1.2 a mailing counted as an answer. This gives the questions behind it their place back, where the messages
/// still tell. No step, because then 1.2 could not open the folder again.
const QUESTIONS_BEFORE_A_MAILING: &str = "UPDATE chats SET last_at = last_in_at, last_out_at = (SELECT max(created_at)
        FROM messages m WHERE m.device_id = chats.device_id AND m.chat = chats.chat AND created_at < chats.last_in_at
        AND from_me = 1 AND state > 1 AND metadata ->> '$.blast' IS NULL)
    WHERE last_out_at >= last_in_at AND EXISTS (SELECT 1 FROM messages m WHERE m.device_id = chats.device_id AND m.chat = chats.chat
            AND created_at >= chats.last_in_at AND from_me = 0)
        AND (SELECT max(metadata ->> '$.blast' IS NULL) FROM messages m WHERE m.device_id = chats.device_id
            AND m.chat = chats.chat AND created_at >= chats.last_in_at AND from_me = 1 AND state > 1) = 0";

/// Brings an older folder up to date, in the transaction that is open. A folder of a newer WavePost is left alone.
fn upgrade(conn: &Connection, steps: &[&str], fresh: bool) -> Result<()> {
    let done: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    anyhow::ensure!(
        done <= steps.len() as i64,
        "A newer WavePost worked with this data folder. Start that version or a later one, or restore a backup of before."
    );
    // The tables of a new folder are made as they are today.
    let left = if fresh { &[] } else { &steps[done as usize..] };
    left.iter().try_for_each(|step| conn.execute_batch(step))?;
    Ok(conn.pragma_update(None, "user_version", steps.len() as i64)?)
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        Self::open_with(path, crate::settings::env(&["WAVEPOST_SEAL_KEY"]).as_deref())
    }

    /// The same with this key for its secrets, whatever the settings say.
    pub fn open_with(path: &Path, key: Option<&str>) -> Result<Self> {
        let conn = connect(path).with_context(|| format!("open {}", path.display()))?;
        let folder = match path.parent() {
            Some(folder) if folder != Path::new("") => folder.to_owned(),
            _ => PathBuf::from("."),
        };
        // SQLite needs a file for the moment in every long write, and without one it drops the whole transaction. In a
        // locked-down service or container the data folder is the only place that takes one. This counts for the program.
        use_temp_folder(&folder)?;
        let fresh = !conn.table_exists(None, "messages")?;
        // One transaction, because each statement alone would wait for the disk: 35 waits instead of one.
        conn.execute_batch("BEGIN IMMEDIATE")?;
        upgrade(&conn, STEPS, fresh)?;
        // 1.3 is the first that makes this table.
        let of_before = !fresh && !conn.table_exists(None, "key_paces")?;
        if of_before {
            conn.execute_batch(QUESTIONS_BEFORE_A_MAILING)?;
        }
        conn.execute_batch(&format!(
            "{SCHEMA} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
            crate::story::SCHEMA,
            crate::receipts::SCHEMA,
            crate::limits::SCHEMA,
            crate::session::SCHEMA,
            crate::condition::SCHEMA,
            crate::away::SCHEMA,
            crate::chatwoot::SCHEMA,
            crate::bucket::SCHEMA,
            crate::mirror::SCHEMA,
            crate::link_page::SCHEMA,
            crate::incoming::SCHEMA,
            crate::person::SCHEMA,
            crate::pictures::SCHEMA,
            crate::late_votes::SCHEMA,
            crate::audit::SCHEMA,
            crate::pool::SCHEMA,
            crate::follow_up::SCHEMA,
            crate::codes::SCHEMA,
            crate::own_bucket::SCHEMA,
            crate::cloud::SCHEMA,
            crate::relay::SCHEMA,
            crate::other_way::SCHEMA,
            crate::cluster::through::SCHEMA,
            crate::plugins::SCHEMA,
            crate::evolution_api::TABLES
        ))?;
        // Keep in-progress follow-ups and their original request keys on an upgrade.
        let generation =
            "SELECT EXISTS (SELECT 1 FROM pragma_table_info('follow_up_people') WHERE name = 'generation')";
        if !fresh && !conn.query_row(generation, [], |r| r.get::<_, bool>(0))? {
            conn.execute_batch("ALTER TABLE follow_up_people ADD COLUMN generation INTEGER NOT NULL DEFAULT 0")?;
        }
        if of_before {
            former::queues(&conn)?;
        }
        let seal = Seal::begin(&conn, key)?;
        conn.execute_batch("COMMIT")?;
        if let Err(e) = seal::clean(&conn) {
            tracing::warn!(error = %e, "the database could not be written anew, so secrets of before may still stand in free places of it. The next start tries again");
        }
        let (writer, jobs) = mpsc::channel();
        let events = tokio::sync::watch::Sender::new(0);
        let changed = events.clone();
        std::thread::Builder::new().name("store-writer".into()).spawn(move || write_loop(&conn, &jobs, &changed))?;
        let readers = Arc::new(Readers { path: path.into(), seal, idle: Mutex::default() });
        Ok(Self { folder, writer, events, readers, key: key.map(Arc::from) })
    }

    pub(crate) fn event_numbers(&self) -> tokio::sync::watch::Receiver<i64> {
        self.events.subscribe()
    }

    /// The seal of another database that was sealed with the same key, or was never sealed.
    pub(crate) fn seal_of(&self, c: &Connection) -> Result<Seal> {
        Seal::of(c, self.key.as_deref())
    }

    /// Runs `f` in a transaction shared with other waiting writes. Returns after the commit is on disk.
    /// An error undoes only this caller's changes.
    pub async fn write<T, F>(&self, f: F) -> Result<T>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    {
        let (reply, answer) = oneshot::channel();
        let job: Job = Box::new(move |conn| {
            let result = in_savepoint(conn, f);
            Box::new(move |committed| {
                let _ = reply.send(match committed {
                    Ok(()) => result,
                    // The one that ended the transaction for all knows why.
                    Err(e) => Err(result.err().unwrap_or_else(|| anyhow!("commit failed: {e}"))),
                });
            })
        });
        self.writer.send(job).map_err(|_| anyhow!("the store is closed"))?;
        answer.await.map_err(|_| anyhow!("the store could not start a transaction"))?
    }

    pub async fn read<T, F>(&self, f: F) -> Result<T>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    {
        let readers = self.readers.clone();
        tokio::task::spawn_blocking(move || guard::work(|| readers.run(f))).await??
    }

    /// Moves everything from the log into the database file and empties the log, so that nothing removed stays in it.
    pub async fn settle(&self) -> Result<()> {
        let path = self.readers.path.clone();
        let empty = move || {
            let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)?;
            conn.busy_timeout(std::time::Duration::from_secs(2))?;
            checkpoint(&conn)
        };
        Ok(tokio::task::spawn_blocking(empty).await??)
    }

    /// For a handful of rows found through an index: moving that to another thread costs more than the read itself.
    pub fn read_now<T>(&self, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T> {
        self.readers.run(f)
    }
}

impl Readers {
    fn run<T>(&self, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T> {
        let idle = self.idle.lock().pop();
        let conn = match idle {
            Some(conn) => conn,
            None => reader(&self.path, &self.seal)?,
        };
        let result = f(&conn);
        // A rush of readers may open many. They are not kept for ever, each holds memory and two files.
        let mut idle = self.idle.lock();
        if conn.is_autocommit() && idle.len() < IDLE {
            idle.push(conn);
        }
        drop(idle);
        Ok(result?)
    }
}

fn in_savepoint<T>(conn: &Connection, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T> {
    conn.execute_batch("SAVEPOINT job")?;
    let result = guard::work(|| f(conn));
    let fine = matches!(result, Ok(Ok(_)));
    let closed = conn.execute_batch(if fine { "RELEASE job" } else { "ROLLBACK TO job; RELEASE job" });
    // A fault of the disk ends the whole transaction, and then there is no savepoint left. The first error says why.
    let answer = result??;
    closed?;
    Ok(answer)
}

fn write_loop(conn: &Connection, jobs: &mpsc::Receiver<Job>, events: &tokio::sync::watch::Sender<i64>) {
    while let Ok(first) = jobs.recv() {
        if let Err(e) = conn.execute_batch("BEGIN IMMEDIATE") {
            // Dropping the job closes its reply channel, which the caller sees as an error.
            tracing::error!(error = %e, "could not start a transaction");
            continue;
        }
        let mut done = vec![first(conn)];
        // Without a transaction, a further job would be stored by itself and then be told that it was not.
        while done.len() < MAX_GROUP
            && !conn.is_autocommit()
            && let Ok(job) = jobs.try_recv()
        {
            done.push(job(conn));
        }
        let committed = conn.execute_batch("COMMIT").map_err(|e| e.to_string());
        if let Err(e) = &committed {
            tracing::error!(error = e, writes = done.len(), "a transaction was lost");
            let _ = conn.execute_batch("ROLLBACK");
        } else if events.receiver_count() > 0 {
            // The caller might have gone away before the commit. Wake all streams once per batch.
            let last = conn
                .prepare_cached("SELECT coalesce(max(seq), 0) FROM events")
                .and_then(|mut s| s.query_row([], |r| r.get::<_, i64>(0)));
            let previous = *events.borrow();
            match last {
                Ok(n) if n != previous => {
                    events.send_replace(n);
                }
                Err(_) => events.send_modify(|_| {}),
                _ => {}
            }
        }
        for reply in done {
            reply(committed.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unfinished_checkpoint_reports_the_busy_reader() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wavepost.db");
        let c = connect(&path).unwrap();
        c.busy_timeout(std::time::Duration::ZERO).unwrap();
        c.execute_batch("CREATE TABLE example(id INTEGER); INSERT INTO example VALUES(1)").unwrap();
        let reader = Connection::open(&path).unwrap();
        reader.execute_batch("BEGIN; SELECT * FROM example").unwrap();
        c.execute_batch("DELETE FROM example").unwrap();
        assert_eq!(checkpoint(&c).unwrap_err().sqlite_error_code(), Some(ffi::ErrorCode::DatabaseBusy));
        reader.execute_batch("ROLLBACK").unwrap();
        checkpoint(&c).unwrap();
    }

    #[tokio::test]
    async fn a_question_from_before_a_mailing_of_an_older_version_waits_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wavepost.db");
        // Each has a question at 10 and a mailing at 20. The second one had its answer at 15, and of the third only the
        // mailing is left.
        let then = "INSERT INTO devices (id, session, name, created_at) VALUES ('shop', 1, 'Shop', 1);
            INSERT INTO chats (device_id, chat, last_in_at, last_out_at, last_at)
                VALUES ('shop', 'a', 10, 20, 20), ('shop', 'b', 10, 20, 20), ('shop', 'c', 10, 20, 20);
            INSERT INTO messages (id, device_id, chat, from_me, kind, content, state, created_at, updated_at, metadata)
                VALUES ('1', 'shop', 'a', 1, 'text', '{}', 2, 5, 5, NULL), ('2', 'shop', 'a', 0, 'text', '{}', 2, 10, 10, NULL),
                ('3', 'shop', 'a', 1, 'text', '{}', 2, 20, 20, '{\"blast\":\"sale\"}'),
                ('4', 'shop', 'b', 0, 'text', '{}', 2, 10, 10, NULL), ('5', 'shop', 'b', 1, 'text', '{}', 2, 15, 15, NULL),
                ('6', 'shop', 'b', 1, 'text', '{}', 2, 20, 20, '{\"blast\":\"sale\"}'),
                ('7', 'shop', 'c', 1, 'text', '{}', 2, 20, 20, '{\"blast\":\"sale\"}');";
        let read = |c: &Connection| {
            let mut all = c.prepare("SELECT chat, last_out_at, last_at FROM chats ORDER BY chat")?;
            let rows = all.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            rows.collect::<rusqlite::Result<Vec<(String, i64, i64)>>>()
        };
        let as_it_was = [("a", 20, 20), ("b", 20, 20), ("c", 20, 20)].map(|(c, o, l)| (c.to_owned(), o, l));
        let store = Store::open(&path).unwrap();
        store.write(move |c| c.execute_batch(then)).await.unwrap();
        drop(store);
        // A folder that 1.3 made is left as it is.
        let store = Store::open(&path).unwrap();
        assert_eq!(store.write(move |c| read(c)).await.unwrap(), as_it_was);
        store.write(|c| c.execute_batch("DROP TABLE key_paces")).await.unwrap();
        drop(store);
        let store = Store::open(&path).unwrap();
        assert_eq!(store.write(move |c| read(c)).await.unwrap()[0], ("a".to_owned(), 5, 10));
        assert_eq!(store.write(move |c| read(c)).await.unwrap()[1..], as_it_was[1..]);
    }

    /// In a program of its own, because SQLite keeps one such folder for the whole program.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_long_write_needs_no_folder_but_the_one_with_the_data() {
        const ALONE: &str = "WAVEPOST_TEST_FOLDER";
        let Some(folder) = std::env::var_os(ALONE) else {
            let dir = tempfile::tempdir().unwrap();
            let name = "store::tests::a_long_write_needs_no_folder_but_the_one_with_the_data";
            let mut alone = std::process::Command::new(std::env::current_exe().unwrap());
            let run = alone.args(["--exact", name]).env(ALONE, dir.path()).output().unwrap();
            assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout));
            return;
        };
        let folder = PathBuf::from(folder);
        let store = Store::open(&folder.join("wavepost.db")).unwrap();
        let temporary = tempfile::tempdir_in(&folder).unwrap();
        drop(Store::open(&temporary.path().join("export.db")).unwrap());
        drop(temporary);
        let chosen =
            store.read_now(|c| c.query_row("PRAGMA temp_store_directory", [], |r| r.get::<_, String>(0))).unwrap();
        assert_eq!(Path::new(&chosen), folder);
        let fill = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 500)
            INSERT INTO devices (id, session, name, created_at) SELECT i, i, hex(zeroblob(1500)), 1 FROM n";
        store.write(move |c| c.execute(fill, [])).await.unwrap();
        let files = store.write(|c| {
            c.execute("UPDATE devices SET name = hex(randomblob(1500))", [])?;
            let open = std::fs::read_dir("/proc/self/fd").unwrap().flatten();
            Ok(open.filter_map(|f| std::fs::read_link(f.path()).ok()).collect::<Vec<_>>())
        });
        let files = files.await.unwrap();
        // SQLite takes the name away at once, so that nothing stays after a crash.
        let brief = |f: &&PathBuf| f.to_string_lossy().ends_with(" (deleted)");
        assert!(files.iter().any(|f| brief(&f)), "this write was too short to need one: {files:?}");
        assert!(files.iter().filter(brief).all(|f| f.starts_with(&folder)), "{files:?}");
    }

    /// What SQLite does by itself after some faults of the disk.
    #[tokio::test]
    async fn a_write_that_loses_the_transaction_says_why_and_the_next_one_works() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("wavepost.db")).unwrap();
        let lost = store.write(|c| {
            c.execute_batch("ROLLBACK")?;
            c.query_row("SELECT 1 FROM nowhere", [], |r| r.get::<_, i64>(0))
        });
        let why = lost.await.unwrap_err().to_string();
        assert!(why.contains("nowhere"), "{why}");
        let sql = "INSERT INTO devices (id, session, created_at) VALUES (?1, ?2, 1)";
        let add = |id: &'static str, session: i64| store.write(move |c| c.execute(sql, rusqlite::params![id, session]));
        let (one, two) = tokio::join!(add("one", 1), add("two", 2));
        assert_eq!((one.unwrap(), two.unwrap()), (1, 1));
        let count = store.read(|c| c.query_row("SELECT count(*) FROM devices", [], |r| r.get::<_, i64>(0)));
        assert_eq!(count.await.unwrap(), 2);
    }

    #[test]
    fn a_second_program_is_kept_off_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let first = alone(dir.path()).unwrap();
        let refused = alone(dir.path()).unwrap_err().to_string();
        assert!(refused.starts_with("Another WavePost works with the data folder"), "{refused}");
        drop(first);
        // A program that another test starts holds the lock for a moment, until it runs.
        let free = (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            alone(dir.path()).is_ok()
        });
        assert!(free);
    }

    #[test]
    fn an_older_folder_gets_each_step_once_and_a_newer_one_is_refused() {
        let old = Connection::open_in_memory().unwrap();
        old.execute_batch("CREATE TABLE messages (id TEXT); INSERT INTO messages VALUES ('A')").unwrap();
        let steps =
            ["ALTER TABLE messages ADD COLUMN mood TEXT DEFAULT 'calm'", "UPDATE messages SET mood = mood || '!'"];
        upgrade(&old, &steps[..1], false).unwrap();
        for _ in 0..2 {
            upgrade(&old, &steps, false).unwrap();
        }
        let mood: String = old.query_row("SELECT mood FROM messages", [], |r| r.get(0)).unwrap();
        assert_eq!(mood, "calm!");
        let refused = upgrade(&old, &steps[..1], false).unwrap_err().to_string();
        assert!(refused.starts_with("A newer WavePost worked with this data folder."), "{refused}");
        // A new folder has the tables of today, so it only learns the number.
        let new = Connection::open_in_memory().unwrap();
        upgrade(&new, &steps, true).unwrap();
        upgrade(&new, &steps, false).unwrap();
    }

    #[tokio::test]
    async fn a_failed_write_does_not_undo_its_neighbours() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("t.db")).unwrap();
        let add = |id: &'static str| {
            store.write(move |c| {
                c.execute("INSERT INTO keys (id, hash, name, scopes, devices, created_at) VALUES (?1, CAST(?1 AS BLOB), 'n', '[]', '[]', 0)", [id])
            })
        };
        let (a, b, c) = tokio::join!(add("a"), add("a"), add("c"));
        assert!(a.is_ok() && b.is_err() && c.is_ok());
        let n: i64 = store.read(|c| c.query_row("SELECT count(*) FROM keys", [], |r| r.get(0))).await.unwrap();
        assert_eq!(n, 2);
    }
}
