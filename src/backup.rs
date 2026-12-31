//! Everything in one file: `backup` for a new server, sealed with a password, and `export` to read with other programs.

use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use jiff::Timestamp;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags, params};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::core::now;
use crate::engine::moved;
use crate::former;
use crate::moves::counted;
use crate::schedule::Plan;
use crate::sealed::{Opened, Sealer, WORK};
use crate::settings::env;
use crate::store::{PASSING, Store};

const HELP: &str = "Everything in one file. WavePost can keep running while you make one.

  wavepost backup [file] [--without-files]
              Numbers, messages, settings and files, sealed with a password. Without a name
              it is written here as wavepost-<date>.tar.gz.age. A folder is fine too, and - writes
              to the output, for another program.
  wavepost restore <file> [--look]
              Puts a backup into the empty data folder of a new server, without a new QR code.
              With --look it only opens the file and says what is in it.
  wavepost export [file] [--without-files]
              Messages, chats, contacts and the rest as JSON Lines, to read with other programs.
              Not sealed, and without the keys of your numbers.

The password comes from WAVEPOST_BACKUP_PASSWORD, or WavePost asks for it. Nobody can open a backup
without it. The file has the format of age (https://age-encryption.org), so `age --decrypt` opens
it as well.";

pub(crate) const DATABASE: &str = "wavepost.db";
pub(crate) const SESSIONS: &str = "sessions.db";
pub(crate) const ABOUT: &str = "wavepost.json";
const RESTORING: &str = ".wavepost-restoring";
/// Shorter ones can be guessed by a program that tries them all.
const SHORTEST: usize = 12;

/// Holds the unsealed copies while a file is made. Only this user can look inside, and it goes when the work ends.
pub(crate) struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(within: &Path) -> Result<Self> {
        let folder = within.join(format!(".wavepost-{}", Uuid::new_v4().simple()));
        #[cfg_attr(windows, expect(unused_mut, reason = "only Unix sets who may look inside"))]
        let mut new = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut new, 0o700);
        new.create(&folder).with_context(|| format!("cannot write in {}", within.display()))?;
        Ok(Self(folder))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

type Archive<W> = tar::Builder<GzEncoder<W>>;

fn archive<W: Write>(to: W) -> Archive<W> {
    tar::Builder::new(GzEncoder::new(to, Compression::fast()))
}

fn add(to: &mut Archive<impl Write>, name: &str, size: u64, from: impl Read) -> Result<()> {
    let mut head = tar::Header::new_gnu();
    head.set_size(size);
    head.set_mode(0o600);
    head.set_mtime(now().unsigned_abs());
    to.append_data(&mut head, name, from).with_context(|| format!("cannot add {name}"))
}

fn add_file(to: &mut Archive<impl Write>, name: &str, path: &Path) -> Result<()> {
    let file = File::open(path)?;
    add(to, name, file.metadata()?.len(), file)
}

/// The database as it is at this moment, also while a running gateway writes to it. Deleted rows are not in the copy.
fn copy(from: &Path, to: &Path) -> Result<()> {
    let db = Connection::open_with_flags(from, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(Duration::from_secs(30))?;
    let to = to.to_str().context("the data folder needs a UTF-8 path")?;
    db.execute("VACUUM INTO ?1", [to]).with_context(|| format!("cannot copy {}", from.display()))?;
    Ok(())
}

/// Only a change of link matters here. Ordinary traffic must not keep a busy server from making a copy.
fn links(file: &Path) -> Result<Vec<(String, i32, Option<String>)>> {
    let db = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(Duration::from_secs(5))?;
    let mut read = db.prepare("SELECT id, session, jid FROM devices ORDER BY session")?;
    Ok(read.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?)
}

/// A number linked between the two snapshots would be announced by the second without keys in the first.
/// Compare the list before the keys with the one in the actual copy, before publishing any part of it.
pub(crate) fn together<T>(data: &Path, mut capture: impl FnMut(&Path) -> Result<T>) -> Result<(Scratch, T)> {
    let db = former::database(data)?;
    let keys = data.join(SESSIONS);
    for _ in 0..3 {
        let scratch = Scratch::new(data)?;
        let before = keys.try_exists()?.then(|| links(&db)).transpose()?;
        let result = capture(&scratch.0)?;
        let copied = scratch.0.join(DATABASE);
        // A standby may only have new session pages. It checks the main database version second.
        if !copied.try_exists()? || before == keys.try_exists()?.then(|| links(&copied)).transpose()? {
            return Ok((scratch, result));
        }
    }
    bail!("The linked numbers kept changing while the backup was being made. Try again when linking is finished.")
}

/// Everything in the folder besides the databases, with its name inside it.
fn others(folder: &Path, under: &str, found: &mut Vec<(String, PathBuf)>) -> Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else { continue };
        let own = name.starts_with('.') || former::is_database(&name) || name.starts_with(SESSIONS);
        // Windows lets nobody read the lock of a running gateway, and a copy of it says nothing.
        let passing = own || (under.is_empty() && PASSING.contains(&name.as_str()));
        // Earlier backups that somebody keeps in the same folder would make each one twice as large as the last.
        if passing
            || [".part", ".new", ".age", ".tar.gz", ".wavepost", former::ASIDE].iter().any(|end| name.ends_with(end))
        {
            continue;
        }
        // A file can be gone again by now.
        let about = match std::fs::metadata(entry.path()) {
            Ok(about) => about,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", entry.path().display())),
        };
        let inside = if under.is_empty() { name } else { format!("{under}/{name}") };
        if about.is_dir() {
            others(&entry.path(), &inside, found)?;
        } else if about.is_file() {
            found.push((inside, entry.path()));
        }
    }
    Ok(())
}

fn add_others(to: &mut Archive<impl Write>, data: &Path, media: bool, only_media: bool) -> Result<usize> {
    let mut found = Vec::new();
    others(data, "", &mut found)?;
    let mut count = 0;
    for (name, path) in found {
        let is_media = name.starts_with("media/");
        if (is_media && !media) || (!is_media && only_media) {
            continue;
        }
        match File::open(&path) {
            Ok(file) => add(to, &name, file.metadata()?.len(), file)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
        }
        count += usize::from(is_media);
    }
    Ok(count)
}

/// Seals databases that lie ready in a folder, with these files beside them.
pub(crate) fn pack(
    folder: &Path,
    to: impl Write,
    password: &str,
    work: u8,
    media: bool,
    files: &[(String, PathBuf)],
) -> Result<()> {
    let mut to = archive(Sealer::new(to, password, work)?);
    let about = json!({ "made_by": concat!("wavepost ", env!("CARGO_PKG_VERSION")), "made_at": now(), "files": media });
    let about = about.to_string();
    add(&mut to, ABOUT, about.len() as u64, about.as_bytes())?;
    for name in [SESSIONS, DATABASE] {
        let file = folder.join(name);
        if name == DATABASE || file.try_exists()? {
            add_file(&mut to, name, &file)?;
        }
    }
    for (name, path) in files {
        add_file(&mut to, name, path)?;
    }
    to.into_inner()?.finish()?.finish()?.flush()?;
    Ok(())
}

/// Opens a backup into a folder.
pub(crate) fn unpack(folder: &Path, from: impl BufRead, password: &str) -> Result<()> {
    let mut files = tar::Archive::new(GzDecoder::new(Opened::new(from, password)?));
    for file in files.entries()? {
        let mut file = file?;
        ensure!(file.header().entry_type().is_file(), "This is not a backup of WavePost.");
        ensure!(file.unpack_in(folder)?, "This is not a backup of WavePost.");
    }
    // The last part proves that nothing is missing.
    std::io::copy(&mut files.into_inner(), &mut std::io::sink())?;
    Ok(())
}

/// The files of messages in an opened backup.
pub(crate) fn media(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    others(folder, "", &mut found)?;
    Ok(found.into_iter().filter(|(name, _)| name.starts_with("media/")).map(|(_, path)| path).collect())
}

pub(crate) fn strong(password: &str) -> Result<(), crate::core::ApiError> {
    if password.chars().count() < SHORTEST {
        let text = format!("password: {SHORTEST} characters or more.");
        return Err(crate::core::ApiError::new(400, "VALIDATION_ERROR", text));
    }
    Ok(())
}

/// Writes a backup and says how many files of messages are in it.
pub fn make<W: Write>(data: &Path, to: W, password: &str, work: u8, media: bool) -> Result<(W, usize)> {
    let mut to = archive(Sealer::new(to, password, work)?);
    let about = json!({ "made_by": concat!("wavepost ", env!("CARGO_PKG_VERSION")), "made_at": now(), "files": media });
    let about = about.to_string();
    add(&mut to, ABOUT, about.len() as u64, about.as_bytes())?;
    let (scratch, ()) = together(data, |folder| {
        // The sessions first. A message that comes in between is then known, and WhatsApp may bring it again.
        let keys = data.join(SESSIONS);
        if keys.try_exists()? {
            copy(&keys, &folder.join(SESSIONS))?;
        }
        copy(&former::database(data)?, &folder.join(DATABASE))
    })?;
    for name in [SESSIONS, DATABASE] {
        let copied = scratch.0.join(name);
        if name == DATABASE || copied.try_exists()? {
            add_file(&mut to, name, &copied)?;
            std::fs::remove_file(copied)?;
        }
    }
    let files = add_others(&mut to, data, media, false)?;
    Ok((to.into_inner()?.finish()?.finish()?, files))
}

#[derive(Debug, Default, PartialEq)]
pub struct Restored {
    pub made_at: i64,
    pub made_by: String,
    pub files: bool,
    /// The name and the phone number of each device.
    pub numbers: Vec<(String, String)>,
    pub messages: i64,
    /// Messages that were on their way out, and are not sent by themselves.
    pub waiting: usize,
    pub blasts: usize,
    pub schedules: usize,
    pub follow_ups: usize,
    pub bot_requests: usize,
}

const UNSURE: &str = "It was waiting when the backup was made, so it may have gone out after that.";

/// What the old server did after the backup is not known here. So nothing that may have happened already happens again.
fn set_aside(c: &Connection, report: &mut Restored) -> rusqlite::Result<()> {
    let at = now();
    report.waiting = c.execute(
        "UPDATE messages SET state = -1, error_code = 'RESTORED', error = ?1, updated_at = ?2
         WHERE from_me = 1 AND state IN (0, 1) AND coalesce(send_at, 0) <= ?2 AND coalesce(error_code, '') <> ?3",
        params![UNSURE, at, crate::limits::WAITS],
    )?;
    report.blasts = c.execute(
        "UPDATE blasts SET status = 'paused', next_at = NULL, updated_at = ?2,
            last_error = 'It ran when the backup was made. Some of these people may have got it after that.'
         WHERE status IN ('running', 'waiting') AND starts_at <= ?2",
        params![UNSURE, at],
    )?;
    report.follow_ups = c.execute(
        "UPDATE follow_up_people SET status = 'stopped', next_at = NULL, ended_at = ?1, error = ?2
         WHERE status = 'waiting' AND (next_at <= ?1 OR (next_at IS NULL AND EXISTS
            (SELECT 1 FROM messages m WHERE m.device_id = follow_up_people.device_id AND m.id = follow_up_people.message_id
                AND m.error_code = 'RESTORED')))",
        params![at, "This step was due before the restore. Check whether it went out before starting again."],
    )?;
    // A reply or call to an outside service may have finished after the snapshot.
    // Keep the incoming messages. Only the automatic retries belong to this table.
    report.bot_requests = c.execute("DELETE FROM bot_waiting", [])?;
    let sql = "SELECT id, plan FROM schedules WHERE status = 'active' AND next_run_at <= ?1";
    let due: Vec<(String, String)> =
        c.prepare(sql)?.query_map([at], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    report.schedules = due.len();
    for (id, plan) in due {
        let next = serde_json::from_str::<Plan>(&plan).ok().and_then(|plan| plan.next(at));
        c.execute(
            "UPDATE schedules SET next_run_at = ?2, updated_at = ?3, last_error = ?4,
                status = CASE WHEN ?2 IS NULL THEN 'failed' ELSE status END WHERE id = ?1",
            params![id, next, at, "Its time passed between the backup and now, so this run was left out."],
        )?;
    }
    Ok(())
}

fn whole(file: &Path) -> Result<Connection> {
    let db = Connection::open(file)?;
    let answer: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
    ensure!(answer == "ok", "{} in this backup is damaged: {answer}", file.file_name().unwrap_or_default().display());
    Ok(db)
}

/// Waits until nothing has the database open any more and brings it into one file, so moving it cannot lose a part.
pub(crate) async fn closed(file: &Path) -> Result<()> {
    let c = Connection::open(file)?;
    c.busy_timeout(Duration::ZERO)?;
    for _ in 0..400 {
        let mode = c.query_row("PRAGMA journal_mode = DELETE", [], |r| r.get::<_, String>(0));
        if mode.is_ok_and(|mode| mode == "delete") {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    bail!("{} stays open in another program", file.display())
}

/// Opens a backup, checks all of it and makes it ready. With `look`, nothing of it stays.
pub async fn restore(data: &Path, from: impl BufRead, password: &str, look: bool) -> Result<Restored> {
    let scratch = Scratch::new(data)?;
    unpack(&scratch.0, from, password)?;
    let report = ready(&scratch.0, look).await?;
    if look {
        return Ok(report);
    }
    let _alone = crate::store::alone(data)?;
    for path in [former::database(data)?, data.join(SESSIONS)] {
        ensure!(!path.try_exists()?, "{} is there already. Choose an empty folder.", path.display());
    }
    std::fs::remove_file(scratch.0.join(ABOUT))?;
    for item in std::fs::read_dir(&scratch.0)? {
        let name = item?.file_name();
        let target = data.join(&name);
        ensure!(
            name != RESTORING && !target.try_exists()?,
            "{} is there already. Choose an empty folder.",
            target.display()
        );
    }
    #[cfg(unix)]
    rustix::fs::sync();
    // Only a complete, checked copy gets this name. With the folder lock held, the next process can finish the move.
    std::fs::rename(&scratch.0, data.join(RESTORING))?;
    crate::store::sync_dir(data)?;
    finish_restore(data)?;
    Ok(report)
}

/// Called under the data folder lock before the gateway can create an empty database or new session keys.
pub(crate) fn finish_restore(data: &Path) -> Result<()> {
    let staged = data.join(RESTORING);
    if !staged.try_exists()? {
        return Ok(());
    }
    let mut names: Vec<_> = std::fs::read_dir(&staged)?.map(|f| Ok(f?.file_name())).collect::<std::io::Result<_>>()?;
    let installed = former::database(data)?.try_exists()?;
    ensure!(
        (installed && names.is_empty()) || (!installed && staged.join(DATABASE).is_file()),
        "Cannot finish the interrupted restore in {}. The database and the remaining files disagree.",
        data.display()
    );
    names.sort_by_key(|name| name == DATABASE);
    for name in names {
        let target = data.join(&name);
        ensure!(!target.try_exists()?, "{} is there already. The restore has stopped.", target.display());
        if name == DATABASE {
            crate::store::sync_dir(&staged)?;
            crate::store::sync_dir(data)?;
        }
        std::fs::rename(staged.join(&name), target)?;
    }
    std::fs::remove_dir(staged)?;
    crate::store::sync_dir(data)?;
    Ok(())
}

/// Checks an opened backup and makes its numbers ready to go on in another place.
pub(crate) async fn ready(folder: &Path, look: bool) -> Result<Restored> {
    former::unpacked(folder)?;
    let at = |name: &str| folder.join(name);
    let about = std::fs::read(at(ABOUT)).ok().and_then(|text| serde_json::from_slice::<Value>(&text).ok());
    let about = about.filter(|_| at(DATABASE).is_file()).context("This is not a backup of WavePost.")?;
    let mut report = Restored {
        made_at: about["made_at"].as_i64().unwrap_or(0),
        made_by: about["made_by"].as_str().unwrap_or_default().into(),
        files: about["files"].as_bool().unwrap_or(false),
        ..Default::default()
    };
    // The old server had stopped before the copy was made, so everything is known.
    let complete = about["complete"] == true;
    whole(&at(DATABASE))?;
    let sessions = at(SESSIONS).is_file();
    if sessions {
        whole(&at(SESSIONS))?;
    }
    let mut report = {
        // It may come from an older version, and opening it brings it up to date.
        let store = Store::open(&at(DATABASE))?;
        store
            .write(move |c| {
                let mut list = c.prepare("SELECT id, coalesce(jid, '') FROM devices ORDER BY created_at")?;
                report.numbers =
                    list.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
                report.messages = c.query_row("SELECT count(*) FROM messages", [], |r| r.get(0))?;
                if !complete {
                    set_aside(c, &mut report)?;
                }
                Ok(report)
            })
            .await?
    };
    for (_, number) in &mut report.numbers {
        *number = number.split([':', '@']).next().unwrap_or_default().to_owned();
    }
    if look {
        return Ok(report);
    }
    if sessions {
        moved::renew(&at(SESSIONS)).await?;
        closed(&at(SESSIONS)).await?;
    }
    closed(&at(DATABASE)).await?;
    Ok(report)
}

/// Tables that hold what opens something, or only help the program.
const LEFT_OUT: &[&str] = &[
    "keys",
    "key_limits",
    "key_uses",
    "key_sends",
    "sessions",
    "link_pages",
    "incoming",
    "incoming_calls",
    "plugins",
    "plugin_kept",
];
const HIDDEN: &[&str] = &["raw", "request_hash", "idempotency_key", "request_key", "session", "proxy"];
/// Columns that hold JSON. A message that only looks like it stays text.
const JSON: &[&str] = &["settings", "content", "extras", "metadata", "options", "config", "data", "plan", "variables"];

const READ_ME: &str = "This is everything a WavePost gateway stored, for other programs.

One line of JSON for each row. Times are Unix seconds in UTC, or milliseconds when the name ends in _ms.
device_id is the name of the number in the API. The files of messages are in the folder media, and the
messages name them.

The keys of the numbers and of the API are not in here. A backup has them: wavepost backup.
This file is not sealed. Whoever has it can read the messages.
";

fn rows(c: &Connection, table: &str, to: &mut impl Write) -> Result<usize> {
    let mut statement = c.prepare(&format!("SELECT * FROM \"{table}\""))?;
    let names: Vec<String> = statement.column_names().map(str::to_owned).collect();
    let (mut rows, mut count) = (statement.query([])?, 0);
    while let Some(row) = rows.next()? {
        let mut line = Map::new();
        for (n, name) in names.iter().enumerate().filter(|(_, name)| !HIDDEN.contains(&name.as_str())) {
            let value = match row.get_ref(n)? {
                ValueRef::Null | ValueRef::Blob(_) => continue,
                ValueRef::Integer(state) if name == "state" && matches!(table, "messages" | "steps") => {
                    crate::outbox::state_name(state).into()
                }
                ValueRef::Integer(n) => n.into(),
                ValueRef::Real(n) => n.into(),
                ValueRef::Text(text) => {
                    let text = String::from_utf8_lossy(text);
                    let read = JSON.contains(&name.as_str()).then(|| serde_json::from_str(&text).ok()).flatten();
                    read.unwrap_or_else(|| text.into())
                }
            };
            line.insert(name.clone(), value);
        }
        serde_json::to_writer(&mut *to, &line)?;
        to.write_all(b"\n")?;
        count += 1;
    }
    Ok(count)
}

/// Writes the export and says how many rows and files are in it.
pub fn export<W: Write>(data: &Path, to: W, media: bool) -> Result<(W, usize, usize)> {
    let scratch = Scratch::new(data)?;
    let copied = scratch.0.join(DATABASE);
    copy(&former::database(data)?, &copied)?;
    let c = Connection::open(copied)?;
    let sql = "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT GLOB 'sqlite_*' AND name NOT GLOB 'words*' ORDER BY name";
    let tables: Vec<String> = c.prepare(sql)?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    let mut to = archive(to);
    add(&mut to, "README.txt", READ_ME.len() as u64, READ_ME.as_bytes())?;
    let mut all = 0;
    for table in tables.iter().filter(|t| !LEFT_OUT.contains(&t.as_str())) {
        let name = format!("{table}.jsonl");
        let path = scratch.0.join(&name);
        let mut lines = BufWriter::new(File::create(&path)?);
        all += rows(&c, table, &mut lines)?;
        lines.into_inner()?.sync_data()?;
        add_file(&mut to, &name, &path)?;
        std::fs::remove_file(path)?;
    }
    let files = if media { add_others(&mut to, data, true, true)? } else { 0 };
    Ok((to.into_inner()?.finish()?, all, files))
}

/// Where the file goes. It gets its name when it is complete.
enum Target {
    Output(std::io::Stdout),
    File(BufWriter<File>, PathBuf),
}

impl Target {
    fn new(named: Option<&str>, kind: &str, end: &str) -> Result<Self> {
        if named == Some("-") {
            ensure!(!std::io::stdout().is_terminal(), "The output is this terminal. Add > and a file name.");
            return Ok(Self::Output(std::io::stdout()));
        }
        let usual = format!("{kind}-{}.{end}", Timestamp::now().strftime("%Y-%m-%d-%H%M"));
        let path = match named.map(PathBuf::from) {
            Some(folder) if folder.is_dir() => folder.join(usual),
            Some(file) => file,
            None => usual.into(),
        };
        ensure!(!path.exists(), "{} is there already.", path.display());
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(false);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let part = Self::part(&path);
        let file = options.open(&part).with_context(|| format!("cannot write {}", part.display()))?;
        file.try_lock().with_context(|| format!("another backup is writing {}", part.display()))?;
        ensure!(!path.exists(), "{} is there already.", path.display());
        file.set_len(0)?;
        Ok(Self::File(BufWriter::with_capacity(1 << 18, file), path))
    }

    fn part(path: &Path) -> PathBuf {
        let mut name = path.as_os_str().to_owned();
        name.push(".part");
        name.into()
    }

    fn done(self) -> Result<String> {
        match self {
            Self::Output(mut out) => {
                out.flush()?;
                Ok("the output".into())
            }
            Self::File(file, path) => {
                let file = file.into_inner()?;
                file.sync_all()?;
                let size = file.metadata()?.len() as f64 / 1e6;
                std::fs::rename(Self::part(&path), &path)?;
                if let Some(parent) = path.parent() {
                    crate::store::sync_dir(parent)?;
                }
                Ok(format!("{} ({size:.1} MB)", path.display()))
            }
        }
    }
}

impl Write for Target {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Output(out) => out.write(bytes),
            Self::File(file, _) => file.write(bytes),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Output(out) => out.flush(),
            Self::File(file, _) => file.flush(),
        }
    }
}

/// Asks without showing what is typed.
pub(crate) fn ask(question: &str, setting: &str) -> Result<String> {
    let input = std::io::stdin();
    ensure!(input.is_terminal(), "Set {setting}, because there is no terminal to ask for it.");
    eprint!("{question}: ");
    let mut answer = String::new();
    let read = crate::system::unseen(|| input.lock().read_line(&mut answer))?;
    eprintln!();
    read?;
    Ok(answer.trim_end_matches(['\r', '\n']).to_owned())
}

fn password(new: bool) -> Result<String> {
    let given = env(&["WAVEPOST_BACKUP_PASSWORD"]);
    let asked = given.is_none();
    let password = given.map_or_else(|| ask("Password of the backup", "WAVEPOST_BACKUP_PASSWORD"), Ok)?;
    if new {
        ensure!(password.chars().count() >= SHORTEST, "The password needs {SHORTEST} characters or more.");
        ensure!(
            !asked || ask("Once more", "WAVEPOST_BACKUP_PASSWORD")? == password,
            "The two passwords are not the same."
        );
    }
    Ok(password)
}

/// `wavepost backup`, `restore` and `export`.
pub async fn run(command: &str, args: &[String], data: &Path) -> Result<()> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let flags = if command == "restore" { "--look" } else { "--without-files" };
    let named: Vec<&str> = args.iter().map(String::as_str).filter(|a| *a == "-" || !a.starts_with('-')).collect();
    if let Some(other) = args.iter().find(|a| a.starts_with('-') && *a != "-" && *a != flags) {
        bail!("There is no option {other}. `wavepost {command} --help` shows what there is.");
    }
    ensure!(named.len() <= 1, "Name one file.");
    let flag = args.iter().any(|a| a == flags);
    if command == "restore" {
        let file = *named.first().context("Name the backup: wavepost restore <file>")?;
        return put_back(data, file, flag).await;
    }
    let is_there = former::database(data)?.is_file();
    ensure!(is_there, "There is no WavePost in {}. Name its folder with WAVEPOST_DATA.", data.display());
    let started = std::time::Instant::now();
    let made = |to: Target, what: String| -> Result<()> {
        eprintln!("{} holds {what}. It took {:.1} s.", to.done()?, started.elapsed().as_secs_f64());
        Ok(())
    };
    if command == "export" {
        let to = Target::new(named.first().copied(), "wavepost-export", "tar.gz")?;
        let (to, rows, files) = export(data, to, !flag)?;
        return made(to, format!("{} and {}", counted(rows, "row"), counted(files, "file")));
    }
    let password = password(true)?;
    let to = Target::new(named.first().copied(), "wavepost", "tar.gz.age")?;
    let (to, files) = make(data, to, &password, WORK, !flag)?;
    let files = if flag { "no files of messages".into() } else { counted(files, "file") };
    made(to, format!("the numbers with their keys, the messages, the settings and {files}"))
}

async fn put_back(data: &Path, file: &str, look: bool) -> Result<()> {
    if !look && data.join(RESTORING).try_exists()? {
        let _alone = crate::store::alone(data)?;
        println!("Finished the earlier restore in {}. No other backup was opened.", data.display());
        return Ok(());
    }
    let filled = former::database(data)?.exists() || data.join(SESSIONS).exists();
    ensure!(look || !filled, "There is a WavePost in {} already. Choose an empty folder.", data.display());
    let password = if file == "-" {
        env(&["WAVEPOST_BACKUP_PASSWORD"]).context("Set WAVEPOST_BACKUP_PASSWORD, because the input is the backup.")?
    } else {
        password(false)?
    };
    let from: Box<dyn Read> = match file {
        "-" => Box::new(std::io::stdin()),
        file => Box::new(File::open(file).with_context(|| format!("cannot open {file}"))?),
    };
    std::fs::create_dir_all(data).with_context(|| format!("create {}", data.display()))?;
    #[cfg(unix)]
    std::fs::set_permissions(data, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    let found = restore(data, BufReader::with_capacity(1 << 18, from), &password, look).await?;
    let made_at = Timestamp::from_second(found.made_at).unwrap_or_default().strftime("%Y-%m-%d %H:%M UTC").to_string();
    println!("A backup of {}, made on {made_at}.\n", found.made_by);
    for (name, number) in &found.numbers {
        println!("  {name:<20} {}", if number.is_empty() { "not linked" } else { number });
    }
    println!("\n{} in the history.", counted(usize::try_from(found.messages)?, "message"));
    if !found.files {
        println!("The files of messages were left out when it was made.");
    }
    if found.waiting + found.blasts + found.schedules + found.follow_ups + found.bot_requests > 0 {
        println!("\nWavePost skips these on restore because the old server may have handled them already.");
    }
    if found.waiting > 0 {
        println!("  - {}. The outbox shows them as failed.", counted(found.waiting, "waiting message"));
    }
    if found.blasts > 0 {
        println!("  - {} paused.", counted(found.blasts, "blast"));
    }
    if found.follow_ups > 0 {
        println!("  - {} stopped because a step was due.", counted(found.follow_ups, "follow-up"));
    }
    if found.bot_requests > 0 {
        println!("  - {}. The messages stay in the chat.", counted(found.bot_requests, "pending bot request"));
    }
    if found.schedules > 0 {
        println!("  - The missed runs of {}.", counted(found.schedules, "schedule"));
    }
    if look {
        println!("\nThe file is complete. Nothing was changed.");
        return Ok(());
    }
    println!("\nStop the old WavePost for good: WhatsApp ends a link that two programs use at once.");
    println!("Then start this one. API keys, logins and webhooks are the same as before.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_linked_during_a_backup_gets_the_matching_session() -> Result<()> {
        let data = tempfile::tempdir()?;
        let db = data.path().join(DATABASE);
        let keys = data.path().join(SESSIONS);
        let main = Connection::open(&db)?;
        main.execute_batch(
            "CREATE TABLE devices (id TEXT, session INTEGER, jid TEXT);
             INSERT INTO devices VALUES ('shop',1,'first');
             CREATE TABLE messages (n INTEGER);",
        )?;
        let sessions = Connection::open(&keys)?;
        sessions.execute_batch("CREATE TABLE device (id INTEGER); INSERT INTO device VALUES (1);")?;
        let mut rounds = 0;
        let (scratch, ()) = together(data.path(), |dir| {
            rounds += 1;
            copy(&keys, &dir.join(SESSIONS))?;
            if rounds == 1 {
                sessions.execute("INSERT INTO device VALUES (2)", [])?;
                main.execute("UPDATE devices SET session=2,jid='second'", [])?;
            }
            main.execute("INSERT INTO messages VALUES (1)", [])?;
            copy(&db, &dir.join(DATABASE))
        })?;
        assert_eq!(rounds, 2);
        assert_eq!(links(&scratch.0.join(DATABASE))?, [("shop".into(), 2, Some("second".into()))]);
        let saved = Connection::open(scratch.0.join(SESSIONS))?;
        assert!(saved.prepare("SELECT 1 FROM device WHERE id=2")?.exists([])?);
        drop(saved);
        drop(scratch);

        let mut attempts = 0;
        let moving = together(data.path(), |dir| {
            attempts += 1;
            copy(&keys, &dir.join(SESSIONS))?;
            main.execute("UPDATE devices SET session=session+1", [])?;
            copy(&db, &dir.join(DATABASE))
        });
        assert!(moving.is_err());
        assert_eq!(attempts, 3);
        assert!(std::fs::read_dir(data.path())?.all(|item| !item.unwrap().path().is_dir()));
        Ok(())
    }

    #[tokio::test]
    async fn an_interrupted_restore_never_replaces_a_file_and_can_finish_after_the_last_rename() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let data = dir.path();
        let staged = data.join(RESTORING);
        std::fs::create_dir(&staged)?;
        std::fs::write(staged.join(DATABASE), "saved")?;
        std::fs::write(staged.join(SESSIONS), "saved sessions")?;
        std::fs::write(data.join(SESSIONS), "already here")?;
        assert!(crate::store::alone(data).is_err());
        assert_eq!(std::fs::read(data.join(SESSIONS))?, b"already here");
        assert!(!data.join(DATABASE).exists());
        std::fs::remove_file(data.join(SESSIONS))?;
        put_back(data, "unopened.age", false).await?;
        assert_eq!(std::fs::read(data.join(SESSIONS))?, b"saved sessions");
        assert_eq!(std::fs::read(data.join(DATABASE))?, b"saved");
        assert!(!staged.exists());
        std::fs::create_dir(&staged)?;
        let _alone = crate::store::alone(data)?;
        assert!(!staged.exists());
        Ok(())
    }

    #[test]
    fn a_second_backup_cannot_truncate_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("copy.age");
        let open = || Target::new(path.to_str(), "backup", "age");
        let mut first = open().unwrap();
        first.write_all(b"complete").unwrap();
        first.flush().unwrap();
        assert!(open().is_err());
        first.done().unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"complete");
        assert!(open().is_err());
    }

    #[test]
    fn a_backup_leaves_out_what_only_tells_about_a_running_gateway() {
        let data = tempfile::tempdir().unwrap();
        std::fs::create_dir(data.path().join("media")).unwrap();
        for name in ["wavepost.lock", former::LOCK, "running", "port", "api-key", "media/running"] {
            std::fs::write(data.path().join(name), "x").unwrap();
        }
        let mut found = Vec::new();
        others(data.path(), "", &mut found).unwrap();
        let mut names: Vec<_> = found.into_iter().map(|(name, _)| name).collect();
        names.sort();
        assert_eq!(names, ["api-key", "media/running"]);
    }

    /// A backup with one file under a name that a normal program refuses to write.
    fn made(name: &str, kind: tar::EntryType) -> Vec<u8> {
        let mut archive = archive(Sealer::new(Vec::new(), "password", 2).unwrap());
        let mut head = tar::Header::new_gnu();
        head.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
        head.set_entry_type(kind);
        if kind.is_symlink() {
            head.set_link_name("/etc").unwrap();
        }
        head.set_size(4);
        head.set_mode(0o600);
        head.set_cksum();
        archive.append(&head, &b"evil"[..]).unwrap();
        archive.into_inner().unwrap().finish().unwrap().finish().unwrap()
    }

    #[tokio::test]
    async fn an_archive_cannot_write_outside_its_folder() {
        let place = tempfile::tempdir().unwrap();
        let data = place.path().join("data");
        std::fs::create_dir(&data).unwrap();
        let file = tar::EntryType::Regular;
        for (name, kind) in [("../evil", file), ("media/../../evil", file), ("media", tar::EntryType::Symlink)] {
            let why = restore(&data, &*made(name, kind), "password", false).await.unwrap_err();
            assert_eq!(why.to_string(), "This is not a backup of WavePost.", "{name}");
        }
        // A name from the root loses its root and lands inside.
        let root = format!("{}/evil", place.path().display());
        assert!(restore(&data, &*made(&root, file), "password", false).await.is_err());
        let left: Vec<_> = std::fs::read_dir(place.path()).unwrap().map(|f| f.unwrap().file_name()).collect();
        assert_eq!(left, ["data"]);
        assert_eq!(std::fs::read_dir(&data).unwrap().count(), 0);
    }
}
