//! One number alone in one file: out of a gateway that keeps running, and into another one that keeps running. The file
//! has the form of a backup, so `wavepost restore` opens it too.

use std::collections::HashMap;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};

use anyhow::{Context, ensure};
use rusqlite::types::Value as Cell;
use rusqlite::{Connection, OpenFlags, params, params_from_iter};
use schemars::JsonSchema;
use serde::Serialize;

use crate::backup::{self, Restored, Scratch};
use crate::core::{ApiError, Core};
use crate::sealed::WORK;
use crate::store::Store;

/// What belongs to this server or to its work of today, and not to the number.
const STAYS: &[&str] = &[
    "audit",
    "bot_waiting",
    "chatwoot_jobs",
    "deliveries",
    "device_bucket_files",
    "events",
    "key_sends",
    "login_codes",
    "link_pages",
    "mirror_waiting",
    "pictures",
    // A plugin is a program with permissions. Whoever runs the other gateway decides about its own.
    "plugin_kept",
    "plugins",
    "self_tests",
    // The import's start option decides this on the new gateway, including after its next restart.
    "stopped",
];
/// Tables that name their device through another one: the table, its column, and where that points.
const THROUGH: &[(&str, &str, &str)] = &[
    ("incoming_calls", "incoming_id", "incoming"),
    ("blast_follow_ups", "blast_id", "blasts"),
    ("blast_people", "blast_id", "blasts"),
    ("rule_uses", "rule_id", "rules"),
];
/// The same for messages, whose number is another one in every database.
const OF_MESSAGES: &[&str] = &["steps", "receipts"];

/// What came in with one number.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Carried {
    pub id: String,
    pub phone: Option<String>,
    pub messages: i64,
    pub files: usize,
    /// Messages that waited when the file was made. They are marked as failed, because they may have gone out since.
    pub not_sent: usize,
    /// Blasts that ran when the file was made. They are paused.
    pub paused_blasts: usize,
}

fn columns(c: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    c.prepare_cached("SELECT name FROM pragma_table_info(?1)")?.query_map([table], |r| r.get(0))?.collect()
}

/// Copies rows between two databases that may be of different versions. A secret is opened with the key of the one and
/// sealed with the key of the other. `change` may give a value of its own to a column.
fn copy(
    from: &Connection,
    to: &Connection,
    table: &str,
    which: (&str, &[Cell]),
    skip: &[&str],
    mut change: impl FnMut(&str, Cell) -> Cell,
    mut after: impl FnMut(&rusqlite::Row, i64) -> rusqlite::Result<()>,
) -> rusqlite::Result<usize> {
    let there = columns(to, table)?;
    let mut both = columns(from, table)?;
    both.retain(|name| there.contains(name) && !skip.contains(&name.as_str()));
    if both.is_empty() {
        return Ok(0);
    }
    let list = both.iter().map(|name| format!("\"{name}\"")).collect::<Vec<_>>().join(", ");
    let secret = |name: &String| crate::seal::sealed(table, name);
    let marks = both.iter().map(|name| if secret(name) { "seal(?)" } else { "?" }).collect::<Vec<_>>().join(", ");
    let read = both.iter().map(|name| if secret(name) { format!("unseal(\"{name}\")") } else { format!("\"{name}\"") });
    let read = read.collect::<Vec<_>>().join(", ");
    let mut put = to.prepare(&format!("INSERT INTO \"{table}\" ({list}) VALUES ({marks})"))?;
    let mut get = from.prepare(&format!("SELECT {read}, * FROM \"{table}\" WHERE {}", which.0))?;
    let mut rows = get.query(params_from_iter(which.1))?;
    let mut count = 0;
    while let Some(row) = rows.next()? {
        let cells: Vec<Cell> =
            both.iter().enumerate().map(|(n, name)| Ok(change(name, row.get(n)?))).collect::<rusqlite::Result<_>>()?;
        put.execute(params_from_iter(cells))?;
        after(row, to.last_insert_rowid())?;
        count += 1;
    }
    Ok(count)
}

/// The tables that have a column with the name of the device.
fn of_devices(c: &Connection) -> rusqlite::Result<Vec<String>> {
    let sql = "SELECT m.name FROM sqlite_master m JOIN pragma_table_info(m.name) t WHERE m.type = 'table'
        AND t.name = 'device_id' ORDER BY m.name";
    let all: Vec<String> = c.prepare(sql)?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(all.into_iter().filter(|t| !STAYS.contains(&t.as_str())).collect())
}

/// Everything of one device, from one database into another. Its name there may be another one.
fn device(from: &Connection, to: &Connection, id: &str, name: &str, session: Option<i32>) -> rusqlite::Result<()> {
    // `bot_talks` points at `bots`, and the order of the tables knows nothing of that.
    to.execute_batch("PRAGMA defer_foreign_keys = ON")?;
    let own = [Cell::from(id.to_owned())];
    let named = |column: &str, cell: Cell| if column == "device_id" { Cell::from(name.to_owned()) } else { cell };
    copy(
        from,
        to,
        "devices",
        ("id = ?1", &own),
        &[],
        |column, cell| match (column, session) {
            ("id", _) => Cell::from(name.to_owned()),
            ("session", Some(session)) => Cell::from(i64::from(session)),
            _ => cell,
        },
        |_, _| Ok(()),
    )?;
    let mut numbers: HashMap<i64, i64> = HashMap::new();
    let note = |row: &rusqlite::Row, new: i64| {
        numbers.insert(row.get("seq")?, new);
        Ok(())
    };
    copy(from, to, "messages", ("device_id = ?1 ORDER BY seq", &own), &["seq"], named, note)?;
    for table in of_devices(from)?.iter().filter(|t| *t != "messages") {
        copy(from, to, table, ("device_id = ?1", &own), &["seq"], named, |_, _| Ok(()))?;
    }
    // The own webhook of a device carries its name.
    let hooks = [crate::webhook::own(id), crate::webhook::own(name)];
    to.execute("UPDATE webhooks SET id = ?2 WHERE id = ?1", hooks)?;
    for (table, column, parent) in THROUGH {
        let which = format!("{column} IN (SELECT id FROM {parent} WHERE device_id = ?1)");
        copy(from, to, table, (&which, &own), &["seq"], |_, cell| cell, |_, _| Ok(()))?;
    }
    for table in OF_MESSAGES {
        let renamed = |column: &str, cell: Cell| match cell {
            Cell::Integer(old) if column == "message" => Cell::Integer(numbers.get(&old).copied().unwrap_or(old)),
            cell => cell,
        };
        let which = "message IN (SELECT seq FROM messages WHERE device_id = ?1)";
        copy(from, to, table, (which, &own), &[], renamed, |_, _| Ok(()))?;
    }
    Ok(())
}

/// The rows of one session, from one store of sessions into another.
pub(crate) fn session(from: &Path, to: &Path, old: i32, new: i32) -> anyhow::Result<()> {
    let from = Connection::open_with_flags(from, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut to = Connection::open(to)?;
    for c in [&from, &to] {
        c.busy_timeout(std::time::Duration::from_secs(10))?;
    }
    // Both reads and writes see one moment, also while the number goes on.
    let from = from.unchecked_transaction()?;
    let all = to.transaction()?;
    all.execute_batch("PRAGMA defer_foreign_keys = ON")?;
    all.execute("DELETE FROM device WHERE id = ?1", [new])?;
    let own = [Cell::from(i64::from(old))];
    let named =
        |name: &'static str| move |column: &str, cell: Cell| if column == name { i64::from(new).into() } else { cell };
    ensure!(
        copy(&from, &all, "device", ("id = ?1", &own), &[], named("id"), |_, _| Ok(()))? == 1,
        "there are no keys of this number"
    );
    let sql = "SELECT m.name FROM sqlite_master m JOIN pragma_table_info(m.name) t WHERE m.type = 'table'
        AND t.name = 'device_id'";
    let tables: Vec<String> = from.prepare(sql)?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    for table in tables {
        // Numbers that a table gives by itself are new ones there.
        let counted = "SELECT name FROM pragma_table_info(?1) WHERE pk = 1 AND type = 'INTEGER' AND name = 'id'
            AND (SELECT count(*) FROM pragma_table_info(?1) WHERE pk > 0) = 1";
        let counted: Vec<String> =
            from.prepare(counted)?.query_map([&table], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        let skip: Vec<&str> = counted.iter().map(String::as_str).collect();
        copy(&from, &all, &table, ("device_id = ?1", &own), &skip, named("device_id"), |_, _| Ok(()))?;
    }
    Ok(all.commit()?)
}

fn internal(e: anyhow::Error) -> ApiError {
    ApiError::from(e)
}

impl Core {
    /// Writes one number into a sealed file and returns where it is.
    pub async fn hand_out(&self, id: &str, password: &str, files: bool) -> Result<PathBuf, ApiError> {
        backup::strong(password)?;
        let line = self.line(id)?;
        let change = self.change(id, &line).await?;
        let scratch = Scratch::new(&self.store.folder).map_err(internal)?;
        let session = line.session.load(std::sync::atomic::Ordering::Relaxed);
        self.engine().hand_out(session, &scratch.0.join(backup::SESSIONS)).await?;
        let place = scratch.0.join(backup::DATABASE);
        // Opening it makes the tables. It closes before the rows go in.
        // Its secrets go in readable, because the password seals the whole file and the other gateway has a key of its own.
        drop(Store::open_with(&place, None)?);
        backup::closed(&place).await?;
        let own = id.to_owned();
        let needed = self
            .store
            .read(move |from| {
                let mut to = Connection::open(&place)?;
                crate::seal::Seal::default().teach(&to)?;
                let all = to.transaction()?;
                // One moment of the database for all tables.
                let from = from.unchecked_transaction()?;
                device(&from, &all, &own, &own, None)?;
                all.commit()?;
                crate::keep::files_of(&from, &own)
            })
            .await?;
        drop(change);
        let mut found = Vec::new();
        for file in needed.into_iter().filter(|_| files) {
            // One that WhatsApp never gave us, or that was removed since, is no reason to leave the number here.
            if let Some(path) = self.media.here(&file).await? {
                found.push((format!("media/{}/{file}", &file[..2]), path));
            }
        }
        let (part, password) = (crate::media::Unfinished(self.media.part()), password.to_owned());
        let made = tokio::task::spawn_blocking(move || {
            let out = BufWriter::new(std::fs::File::create(&part.0)?);
            backup::pack(&scratch.0, out, &password, WORK, files, &found)?;
            Ok::<_, anyhow::Error>(part)
        });
        Ok(made.await.map_err(|e| internal(e.into()))??.take())
    }

    /// Brings one number in from such a file. Its connection opens with `start`.
    pub async fn take_in(
        &self,
        file: &Path,
        password: &str,
        name: Option<String>,
        start: bool,
    ) -> Result<Carried, ApiError> {
        let refused = |e: anyhow::Error| ApiError::new(400, "NOT_A_NUMBER_FILE", format!("{e:#}"));
        let scratch = Scratch::new(&self.store.folder).map_err(internal)?;
        let from = BufReader::new(std::fs::File::open(file).context("the file is not here").map_err(internal)?);
        let (folder, password) = (scratch.0.clone(), password.to_owned());
        let opened = tokio::task::spawn_blocking(move || backup::unpack(&folder, from, &password));
        opened.await.map_err(|e| internal(e.into()))?.map_err(refused)?;
        let report: Restored = backup::ready(&scratch.0, false).await.map_err(refused)?;
        let [(old, jid)] = &report.numbers[..] else {
            let text = "This file holds a whole gateway and not one number. Use `wavepost restore` for it.";
            return Err(ApiError::new(400, "NOT_A_NUMBER_FILE", text));
        };
        let name = name.unwrap_or_else(|| old.clone());
        crate::core::check_device_id(&name)?;
        let taken = |text: String| ApiError::new(409, "DEVICE_ALREADY_EXISTS", text);
        if self.line(&name).is_ok() {
            return Err(taken(format!("The device \"{name}\" is here already. Choose another id for the new one.")));
        }
        let phone = Some(jid.clone()).filter(|jid| !jid.is_empty());
        let same =
            |d: &crate::core::Device| d.jid.as_ref().and_then(|j| j.split([':', '@']).next()) == phone.as_deref();
        if let Some(there) = self.devices().await?.iter().find(|d| phone.is_some() && same(d)) {
            return Err(taken(format!("This number is linked here already, as \"{}\".", there.id)));
        }
        let place = scratch.0.join(backup::DATABASE);
        let from =
            Connection::open_with_flags(place, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| internal(e.into()))?;
        self.store.seal_of(&from).map_err(refused)?.teach(&from).map_err(|e| internal(e.into()))?;
        // A failed file copy must leave the id available for a retry. Identical files share their content hash.
        let mut files = 0;
        for file in backup::media(&scratch.0).map_err(internal)? {
            let expected = file.file_name().unwrap_or_default().to_owned();
            let id = self.media.adopt(file).await?;
            if expected != id.as_str() {
                return Err(refused(anyhow::anyhow!("A media file in this backup is damaged.")));
            }
            files += 1;
        }
        let sessions = scratch.0.join(backup::SESSIONS);
        let session = self.engine().take_in(sessions.is_file().then_some(sessions.as_path())).await?;
        let (old, new) = (old.clone(), name.clone());
        let put = self
            .store
            .write(move |to| {
                device(&from, to, &old, &new, Some(session))?;
                if !start {
                    let sql = "INSERT OR IGNORE INTO stopped (device_id, at) VALUES (?1, ?2)";
                    to.execute(sql, params![new, crate::core::now()])?;
                }
                Ok(())
            })
            .await;
        if let Err(e) = put {
            self.engine().remove(session).await?;
            return Err(ApiError::new(409, "NUMBER_NOT_TAKEN", format!("The number did not come in: {e:#}")));
        }
        // Before its queue starts to run.
        let line = self.add_line(&name, session, !start);
        self.know_webhooks(&name).await?;
        if start && phone.is_some() {
            self.connect(&name, &line).await?;
        }
        Ok(Carried {
            id: name,
            phone,
            messages: report.messages,
            files,
            not_sent: report.waiting,
            paused_blasts: report.blasts,
        })
    }
}
