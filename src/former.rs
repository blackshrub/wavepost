//! What people have from the versions up to 1.2, when the program was called Wigwag. All its old names stand here.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Result, ensure};
use rusqlite::{Connection, params};

use crate::{backup, queue};

const SETTINGS: &str = "WIGWAG_";
const DATABASE: &str = "wigwag.db";
const ABOUT: &str = "wigwag.json";
/// The versions up to 1.2 lock this file.
pub(crate) const LOCK: &str = "wigwag.lock";
/// The end of a folder that a takeover put aside.
pub(crate) const ASIDE: &str = ".wigwag";
/// The word closed in a database as the proof of its key. It is part of the format, so it never changes.
pub(crate) const PROOF: &str = "wigwag";
/// The header with the version in each answer to a caller with a key.
pub(crate) const VERSION: &str = "x-wigwag-version";
/// The word a page names before its key when it opens a WebSocket.
pub(crate) const PROTOCOL: &str = "wigwag";
/// The schema in PostgreSQL that took the copy when the settings named none, and the table in it that says how far it is.
pub(crate) const SCHEMA: &str = "wigwag";
pub(crate) const COPY: &str = "wigwag_copy";
/// Where events went when the address of a queue server named no exchange, topic, subject or channel.
const PLACE: &str = "wigwag";

/// The name of today for a setting that has its old name.
pub(crate) fn today(name: &str) -> Option<String> {
    name.strip_prefix(SETTINGS).map(|rest| format!("WAVEPOST_{rest}"))
}

/// What the environment says for a setting. Its old name counts when the new one is not set.
pub(crate) fn var(name: &str) -> Option<String> {
    pick(name, |name| std::env::var(name).ok())
}

fn pick(name: &str, said: impl Fn(&str) -> Option<String>) -> Option<String> {
    let filled = |name: &str| said(name).filter(|v| !v.trim().is_empty());
    let old = || {
        let old = format!("{SETTINGS}{}", name.strip_prefix("WAVEPOST_")?);
        // The new name with a file of its own is set as well.
        filled(&old).filter(|_| filled(&format!("{name}_FILE")).is_none()).map(|value| meant(name, value))
    };
    filled(name).or_else(old).or_else(|| said(name))
}

/// The settings of a file under their names of today.
pub(crate) fn renamed(all: BTreeMap<String, String>) -> BTreeMap<String, String> {
    let (old, mut new): (BTreeMap<_, _>, BTreeMap<_, _>) = all.into_iter().partition(|(name, _)| today(name).is_some());
    for (name, value) in old {
        let name = today(&name).unwrap_or(name);
        let value = meant(&name, value);
        new.entry(name).or_insert(value);
    }
    new
}

/// What a file holds that a setting of the environment names, `WAVEPOST_WEBHOOK_FILE` for `WAVEPOST_WEBHOOK`.
pub(crate) fn from_file(name: &str, value: String) -> String {
    let new = std::env::var(format!("{name}_FILE")).is_ok_and(|v| !v.trim().is_empty());
    if new { value } else { meant(name, value) }
}

/// A value that was set under the old name of a setting.
fn meant(name: &str, value: String) -> String {
    if name == "WAVEPOST_WEBHOOK" { queue::placed(&value, PLACE) } else { value }
}

/// Writes into the stored webhooks where 1.2 and before took their events, because that has another name for new ones.
pub(crate) fn queues(c: &Connection) -> rusqlite::Result<()> {
    for (all, change) in [
        (
            "SELECT rowid, config ->> '$.url' FROM webhooks",
            "UPDATE webhooks SET config = json_set(config, '$.url', ?2) WHERE rowid = ?1",
        ),
        ("SELECT seq, url FROM deliveries WHERE next_at IS NOT NULL", "UPDATE deliveries SET url = ?2 WHERE seq = ?1"),
    ] {
        let found = c.prepare(all)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()?;
        for (row, url) in found {
            let (row, url): (i64, Option<String>) = (row, url);
            let url = url.unwrap_or_default();
            let placed = queue::placed(&url, PLACE);
            if placed != url {
                c.execute(change, params![row, placed])?;
            }
        }
    }
    Ok(())
}

/// The database of a data folder. One of 1.2 or before keeps its name, so that version can start on the folder again.
pub fn database(folder: &Path) -> Result<PathBuf> {
    let (old, new) = (folder.join(DATABASE), folder.join(backup::DATABASE));
    if !old.is_file() {
        return Ok(new);
    }
    ensure!(
        !new.exists(),
        "The data folder {} has two databases, {DATABASE} of version 1.2 or before and {}. Move the one you do not need \
         out of the folder, together with its -wal and -shm files.",
        folder.display(),
        backup::DATABASE
    );
    Ok(old)
}

/// The file of a data folder that a copy calls by this name.
pub(crate) fn place(folder: &Path, name: &str) -> Result<PathBuf> {
    if name == backup::DATABASE { database(folder) } else { Ok(folder.join(name)) }
}

/// Whether a file is the database, or one that SQLite keeps beside it.
pub(crate) fn is_database(name: &str) -> bool {
    name.starts_with(backup::DATABASE) || name.starts_with(DATABASE)
}

/// The second lock of a folder of 1.2 or before. With both, neither program starts while the other one runs.
pub(crate) fn lock(folder: &Path) -> Result<Option<&'static str>> {
    Ok(database(folder)?.ends_with(DATABASE).then_some(LOCK))
}

/// Gives an opened backup of 1.2 or before the names of today, because it goes into a new folder.
pub(crate) fn unpacked(folder: &Path) -> std::io::Result<()> {
    for (old, new) in [(ABOUT, backup::ABOUT), (DATABASE, backup::DATABASE)] {
        if folder.join(old).is_file() && !folder.join(new).exists() {
            std::fs::rename(folder.join(old), folder.join(new))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use flate2::{Compression, read::GzDecoder, write::GzEncoder};

    use super::*;
    use crate::sealed::{Opened, Sealer};
    use crate::store::Store;

    const PASSWORD: &str = "one long password";

    #[test]
    fn the_new_name_of_a_setting_wins() {
        let picked = |set: &[(&str, &str)], name: &str| {
            pick(name, |name| set.iter().find(|(n, _)| *n == name).map(|(_, value)| (*value).to_owned()))
        };
        let old = ("WIGWAG_LISTEN", "old");
        assert_eq!(picked(&[old], "WAVEPOST_LISTEN").as_deref(), Some("old"));
        assert_eq!(picked(&[old, ("WAVEPOST_LISTEN", "new")], "WAVEPOST_LISTEN").as_deref(), Some("new"));
        assert_eq!(picked(&[old, ("WAVEPOST_LISTEN", "")], "WAVEPOST_LISTEN").as_deref(), Some("old"));
        assert_eq!(picked(&[old, ("WAVEPOST_LISTEN_FILE", "/new")], "WAVEPOST_LISTEN"), None);
        assert_eq!(picked(&[("WIGWAG_KEY_FILE", "/old")], "WAVEPOST_KEY_FILE").as_deref(), Some("/old"));
        assert_eq!(picked(&[("WIGWAG_PORT", "1")], "PORT"), None);
        let hook = ("WIGWAG_WEBHOOK", "amqp://shop:pw@host/");
        assert_eq!(picked(&[hook], "WAVEPOST_WEBHOOK").as_deref(), Some("amqp://shop:pw@host/?exchange=wigwag"));
        assert_eq!(picked(&[("WAVEPOST_WEBHOOK", hook.1)], "WAVEPOST_WEBHOOK").as_deref(), Some(hook.1));
        let file = [("WIGWAG_GUESTS", "1"), ("WAVEPOST_GUESTS", "2"), ("WIGWAG_PROXY", "p"), ("APP_OS", "x")];
        let file = renamed(file.map(|(n, v)| (n.to_owned(), v.to_owned())).into());
        let file: Vec<_> = file.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
        assert_eq!(file, [("APP_OS", "x"), ("WAVEPOST_GUESTS", "2"), ("WAVEPOST_PROXY", "p")]);
    }

    #[test]
    fn a_folder_keeps_the_name_of_its_database() {
        let dir = tempfile::tempdir().unwrap();
        let (old, new) = (dir.path().join(DATABASE), dir.path().join(backup::DATABASE));
        assert_eq!((database(dir.path()).unwrap(), lock(dir.path()).unwrap()), (new.clone(), None));
        std::fs::write(&old, "").unwrap();
        assert_eq!((database(dir.path()).unwrap(), lock(dir.path()).unwrap()), (old, Some(LOCK)));
        std::fs::write(new, "").unwrap();
        assert!(database(dir.path()).unwrap_err().to_string().contains("two databases"));
    }

    #[test]
    fn the_word_that_proves_a_key_stays() {
        let dir = tempfile::tempdir().unwrap();
        let key = Some("a key that is long enough for a seal");
        let store = Store::open_with(&dir.path().join(backup::DATABASE), key).unwrap();
        let sql = "SELECT unseal(substr(value, instr(value, ' ') + 1)) FROM secrets WHERE name = 'seal'";
        assert_eq!(store.read_now(|c| c.query_row(sql, [], |r| r.get::<_, String>(0))).unwrap(), "wigwag");
    }

    #[tokio::test]
    async fn webhooks_of_before_go_on_to_the_same_place() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(DATABASE);
        let read = |c: &Connection| {
            let sql = "SELECT config ->> '$.url' || ' ' || (config ->> '$.paused') FROM webhooks
                UNION ALL SELECT url FROM deliveries ORDER BY 1";
            c.prepare(sql)?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<Vec<String>>>()
        };
        let made = "INSERT INTO devices (id, session, created_at) VALUES ('shop', 1, 1);
            INSERT INTO webhooks (id, device_id, config, created_at) VALUES
                ('a', 'shop', '{\"url\":\"kafka://host, https://a.example/in\",\"paused\":true}', 1),
                ('b', NULL, '{\"url\":\"kafka://host/orders\",\"paused\":false}', 1);
            INSERT INTO deliveries (request_id, webhook_id, url, device_id, event, body, next_at, created_at) VALUES
                ('1', 'a', 'kafka://host', 'shop', 'message', '{}', 1, 1), ('2', 'a', 'kafka://host', 'shop', 'message', '{}', NULL, 1);
            DROP TABLE key_paces";
        let store = Store::open_with(&path, None).unwrap();
        store.write(move |c| c.execute_batch(made)).await.unwrap();
        drop(store);
        let after = [
            "kafka://host",
            "kafka://host/orders 0",
            "kafka://host/wigwag",
            "kafka://host/wigwag,https://a.example/in 1",
        ];
        for _ in 0..2 {
            let store = Store::open_with(&path, None).unwrap();
            assert_eq!(store.read(read).await.unwrap(), after);
        }
    }

    /// The same backup with the names that 1.2 wrote into it.
    fn as_before(file: &[u8]) -> Vec<u8> {
        let mut files = tar::Archive::new(GzDecoder::new(Opened::new(file, PASSWORD).unwrap()));
        let to = Sealer::new(Vec::new(), PASSWORD, 4).unwrap();
        let mut old = tar::Builder::new(GzEncoder::new(to, Compression::fast()));
        for file in files.entries().unwrap() {
            let mut file = file.unwrap();
            let name = file.path().unwrap().to_str().unwrap().replace("wavepost.", "wigwag.");
            let mut head = file.header().clone();
            old.append_data(&mut head, name, &mut file).unwrap();
        }
        old.into_inner().unwrap().finish().unwrap().finish().unwrap()
    }

    #[tokio::test]
    async fn a_backup_of_before_goes_into_a_new_folder() {
        let (dir, new) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let _store = Store::open_with(&dir.path().join(DATABASE), None).unwrap();
        std::fs::write(dir.path().join("api-key"), "k").unwrap();
        std::fs::create_dir(dir.path().join(format!("replaced-1{ASIDE}"))).unwrap();
        std::fs::write(dir.path().join(format!("replaced-1{ASIDE}/api-key")), "older").unwrap();
        let (file, _) = backup::make(dir.path(), Vec::new(), PASSWORD, 4, true).unwrap();
        backup::restore(new.path(), &*as_before(&file), PASSWORD, false).await.unwrap();
        let mut names: Vec<_> =
            std::fs::read_dir(new.path()).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        assert_eq!(names, ["api-key", backup::DATABASE, "wavepost.lock"]);
    }
}
