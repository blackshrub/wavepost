//! The way back: the keys of one number go into whatsmeow's tables again, so the old gateway goes on without a QR code.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior, params};

use super::{Old, Temporary, files, in_use, signal};
use crate::core::now;
use crate::engine::Engine;
use crate::engine::moved::{self, Keys, Peer};

pub struct Returned {
    /// The file of the old gateway as it was before.
    pub copy: PathBuf,
    pub conversations: usize,
    /// Conversations that start with new keys, because ours cannot send any more.
    pub anew: usize,
}

/// The keys of one number as our store holds them now.
pub async fn current(engine: &dyn Engine, session: i32, scratch: &Path) -> Result<Keys> {
    let folder = Temporary::new(scratch)?;
    let file = folder.0.join("one.db");
    engine.hand_out(session, &file).await?;
    moved::keys(&file).await
}

/// Finds the file that takes the keys of this link, or says why they cannot go there. It changes nothing.
pub fn ready(old: &Old, jid: &str, stopped: bool) -> Result<PathBuf> {
    let name = old.name;
    ensure!(old.newer.is_empty(), "{} Look for an update of WavePost. Nothing was changed.", old.newer.join(" "));
    let own = old.place.env.get("DB_KEYS_URI").is_some_and(|uri| !uri.is_empty());
    let folder = old.place.folder.as_deref().filter(|_| old.place.servers.is_empty() && !own);
    let Some(folder) = folder else {
        bail!(
            "{name} keeps its keys in PostgreSQL or in a second database. WavePost cannot write into those yet, so \
             going back there needs a new QR code. Nothing was changed."
        );
    };
    let holds = |file: &PathBuf| {
        let db = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY);
        db.and_then(|db| has(&db, "whatsmeow_device")).unwrap_or_default()
    };
    // Looked at before our own look into the files, which would count as a use.
    let used = in_use(folder);
    if used == Some(true) || old.place.container.as_ref().is_some_and(|c| c.1) {
        bail!("{name} still runs. WhatsApp ends a link that two programs use at once. Stop it and run this again.");
    }
    if used.is_none() && !stopped {
        bail!("This system does not tell whether {name} still runs. Stop it, then run this again with --stopped.");
    }
    let Some(file) = files(folder).into_iter().find(holds) else {
        bail!("{} holds no SQLite file with the keys of {name}. Nothing was changed.", folder.display());
    };
    // Its own tables name the link, so it would not find one with another address.
    ensure!(
        old.numbers.iter().any(|n| n.keys.jid == jid),
        "{name} does not know the link {jid}. Only a number that came from there and was not linked again since can \
         go back. Link it there with a new QR code. Nothing was changed."
    );
    Ok(file)
}

fn has(db: &Connection, table: &str) -> rusqlite::Result<bool> {
    let sql = "SELECT count(*) > 0 FROM sqlite_master WHERE type = 'table' AND name = ?1";
    db.query_row(sql, [table], |r| r.get(0))
}

/// Writes the keys into the file of the old gateway, all or nothing. A copy of the file stays beside it.
pub fn write(keys: &Keys, file: &Path) -> Result<Returned> {
    let mut db = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_WRITE)
        .with_context(|| format!("open {}", file.display()))?;
    db.busy_timeout(Duration::from_secs(5))?;
    let copy = aside(&db, file)?;
    let mut put = || -> Result<(usize, usize)> {
        let all = db.transaction_with_behavior(TransactionBehavior::Exclusive)?;
        let counts = fill(keys, &all)?;
        all.commit()?;
        Ok(counts)
    };
    match put() {
        Ok((conversations, anew)) => Ok(Returned { copy, conversations, anew }),
        Err(e) => {
            // The file is as it was, so nobody needs a second one full of keys.
            let _ = std::fs::remove_file(&copy);
            Err(e.context(format!("{} did not take the keys. Nothing was changed there", file.display())))
        }
    }
}

/// A copy of the file as it is, which only its maker can read, because it holds keys.
fn aside(db: &Connection, file: &Path) -> Result<PathBuf> {
    let copy = file.with_extension(format!("before-{}.db", now()));
    let mut new = std::fs::OpenOptions::new();
    new.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut new, 0o600);
    new.open(&copy).with_context(|| format!("make a copy at {}", copy.display()))?;
    db.execute("VACUUM INTO ?1", [copy.to_str().context("the folder has a name that is no text")?])?;
    Ok(copy)
}

/// Removes the rows of this number, but keeps those of addresses that never came here.
fn clear(all: &Transaction, table: &str, who: &str, jid: &str) -> Result<()> {
    let sql = format!("SELECT DISTINCT {who} FROM {table} WHERE our_jid = ?1");
    let known: Vec<String> = all.prepare(&sql)?.query_map([jid], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    for id in known.iter().filter(|id| Peer::from_signal(id).is_some()) {
        all.execute(&format!("DELETE FROM {table} WHERE our_jid = ?1 AND {who} = ?2"), [jid, id])?;
    }
    Ok(())
}

/// Returns how many conversations go on, and how many start with new keys.
fn fill(keys: &Keys, all: &Transaction) -> Result<(usize, usize)> {
    let (jid, signed) = (keys.jid.as_str(), &keys.account);
    // The row stays, because deleting it would take everything else of the number along.
    let changed = all.execute(
        "UPDATE whatsmeow_device SET lid = ?2, registration_id = ?3, noise_key = ?4, identity_key = ?5,
             signed_pre_key = ?6, signed_pre_key_id = ?7, signed_pre_key_sig = ?8, adv_key = ?9, adv_details = ?10,
             adv_account_sig = ?11, adv_account_sig_key = ?12, adv_device_sig = ?13, push_name = ?14
         WHERE jid = ?1",
        params![
            jid,
            keys.lid,
            keys.registration_id,
            keys.noise,
            keys.identity,
            keys.signed_pre_key,
            keys.signed_pre_key_id,
            keys.signed_pre_key_signature,
            keys.adv_secret,
            signed.details,
            signed.account_signature,
            signed.account_key,
            signed.device_signature,
            keys.name,
        ],
    )?;
    ensure!(changed == 1, "it does not know the link {jid}");
    let sql = "SELECT count(*) > 0 FROM pragma_table_info('whatsmeow_device') WHERE name = 'lid_migration_ts'";
    if keys.hidden_ids && all.query_row(sql, [], |r| r.get(0))? {
        let sql = "UPDATE whatsmeow_device SET lid_migration_ts = ?2 WHERE jid = ?1 AND lid_migration_ts = 0";
        all.execute(sql, params![jid, now()])?;
    }

    clear(all, "whatsmeow_sessions", "their_id", jid)?;
    let (mut going, mut anew) = (0, 0);
    for (peer, record) in &keys.sessions {
        match signal::session_back(record) {
            Ok(record) => {
                let sql = "INSERT OR REPLACE INTO whatsmeow_sessions (our_jid, their_id, session) VALUES (?1, ?2, ?3)";
                all.execute(sql, params![jid, peer.to_signal(), record])?;
                going += 1;
            }
            // whatsmeow stops at a record like this. Without one, WhatsApp makes new keys with the next message.
            Err(e) => {
                anew += 1;
                tracing::warn!(error = %e, "left out a conversation that needs new keys");
            }
        }
    }
    clear(all, "whatsmeow_identity_keys", "their_id", jid)?;
    for (peer, key) in &keys.identities {
        let sql = "INSERT OR REPLACE INTO whatsmeow_identity_keys (our_jid, their_id, identity) VALUES (?1, ?2, ?3)";
        all.execute(sql, params![jid, peer.to_signal(), key])?;
    }
    clear(all, "whatsmeow_sender_keys", "sender_id", jid)?;
    for (group, writer, record) in &keys.sender_keys {
        let Ok(record) = signal::group_back(record) else { continue };
        let sql = "INSERT OR REPLACE INTO whatsmeow_sender_keys (our_jid, chat_id, sender_id, sender_key)
             VALUES (?1, ?2, ?3, ?4)";
        all.execute(sql, params![jid, group, writer.to_signal(), record])?;
    }
    for table in ["pre_keys", "app_state_sync_keys", "app_state_mutation_macs", "app_state_version"] {
        all.execute(&format!("DELETE FROM whatsmeow_{table} WHERE jid = ?1"), [jid])?;
    }
    for (id, key, uploaded) in &keys.pre_keys {
        let sql = "INSERT INTO whatsmeow_pre_keys (jid, key_id, key, uploaded) VALUES (?1, ?2, ?3, ?4)";
        all.execute(sql, params![jid, id, key, uploaded])?;
    }
    for key in &keys.sync_keys {
        let sql = "INSERT INTO whatsmeow_app_state_sync_keys (jid, key_id, key_data, timestamp, fingerprint)
             VALUES (?1, ?2, ?3, ?4, ?5)";
        all.execute(sql, params![jid, key.id, key.data, key.at, key.fingerprint])?;
    }
    for (name, version, hash) in &keys.collections {
        let sql = "INSERT INTO whatsmeow_app_state_version (jid, name, version, hash) VALUES (?1, ?2, ?3, ?4)";
        all.execute(sql, params![jid, name, *version as i64, hash])?;
    }
    for (name, version, index, value) in &keys.macs {
        let sql = "INSERT INTO whatsmeow_app_state_mutation_macs (jid, name, version, index_mac, value_mac)
             VALUES (?1, ?2, ?3, ?4, ?5)";
        all.execute(sql, params![jid, name, *version as i64, index, value])?;
    }
    extras(keys, all)?;
    Ok((going, anew))
}

/// What older versions of whatsmeow have no table for.
fn extras(keys: &Keys, all: &Transaction) -> Result<()> {
    let jid = keys.jid.as_str();
    if has(all, "whatsmeow_lid_map")? {
        // All numbers there share this table, so it only gets what is missing.
        for (lid, number) in &keys.hidden {
            all.execute("INSERT OR IGNORE INTO whatsmeow_lid_map (lid, pn) VALUES (?1, ?2)", [lid, number])?;
        }
    }
    if has(all, "whatsmeow_message_secrets")? {
        for (chat, writer, message, secret) in &keys.secrets {
            let sql = "INSERT OR IGNORE INTO whatsmeow_message_secrets (our_jid, chat_jid, sender_jid, message_id, key)
                 VALUES (?1, ?2, ?3, ?4, ?5)";
            all.execute(sql, params![jid, chat, writer, message, secret])?;
        }
    }
    if has(all, "whatsmeow_privacy_tokens")? {
        for (person, token, at) in &keys.tokens {
            let sql = "INSERT INTO whatsmeow_privacy_tokens (our_jid, their_jid, token, timestamp)
                 VALUES (?1, ?2, ?3, ?4) ON CONFLICT (our_jid, their_jid)
                 DO UPDATE SET token = excluded.token, timestamp = excluded.timestamp";
            all.execute(sql, params![jid, person, token, at])?;
        }
    }
    if let Some(salt) = keys.nct_salt.as_ref().filter(|_| has(all, "whatsmeow_nct_salt").unwrap_or_default()) {
        let sql = "INSERT OR REPLACE INTO whatsmeow_nct_salt (our_jid, salt) VALUES (?1, ?2)";
        all.execute(sql, params![jid, salt])?;
    }
    Ok(())
}
