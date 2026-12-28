//! OpenWA. Its sessions and webhooks lie in SQLite or PostgreSQL. With the engine Baileys the keys of each session lie in a
//! folder of their own. The other engine is a browser that keeps its keys to itself, so its numbers need one QR code.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value;

use super::{Copy, Number, Old, Stores, baileys, gowa, maybe};
use crate::engine::moved::Keys;
use crate::openwa;
use crate::rules::DeviceSettings;
use crate::webhook::Wish;

pub(super) const TABLES: &[&str] = &["sessions", "webhooks", "migrations"];

/// The number in the name of the newest change of its tables that a test moves.
const TESTED: i64 = 1_793_400_000_000;

struct Session {
    id: String,
    name: String,
    config: Value,
    proxy: Option<String>,
    linked_at: Option<i64>,
    phone: String,
    own_name: String,
}

/// Whether these settings are the ones of OpenWA.
pub(super) fn is(env: &HashMap<String, String>) -> bool {
    env.contains_key("ENGINE_TYPE") && (env.contains_key("DATABASE_TYPE") || env.contains_key("BAILEYS_AUTH_DIR"))
}

/// Its database in a folder.
pub(super) fn files(folder: &Path) -> Vec<PathBuf> {
    let places = [folder.join("openwa.sqlite"), folder.join("data/openwa.sqlite")];
    places.into_iter().find(|file| file.is_file()).into_iter().collect()
}

pub(super) fn read(stores: &Stores, env: &HashMap<String, String>) -> Result<Option<Old>> {
    let ours = |own: &&Copy| own.has_column("sessions", "pushName").unwrap_or_default();
    let Some(own) = stores.with("webhooks").filter(ours) else { return Ok(None) };
    let changes = own.all("migrations", "WHERE ?1 = ''", "", |r| r.get::<_, i64>("timestamp"))?;
    let newer =
        changes.into_iter().max().filter(|newest| *newest > TESTED).map(|newest| {
            format!("OpenWA changed its tables in step {newest}. WavePost was tested up to step {TESTED}.")
        });
    let mut left = vec![
        "The paths of OpenWA that fewer apps use. docs/openwa.md lists the ones that answer here, behind /openwa."
            .to_owned(),
        "Its API keys. It keeps only a print of them, so make new ones here.".to_owned(),
        "Old messages. They stay in its database.".to_owned(),
    ];
    let sessions = own.all("sessions", "WHERE ?1 = '' ORDER BY createdAt, id", "", |r| {
        let config = maybe::<String>(r, "config").and_then(|text| serde_json::from_str(&text).ok());
        Ok(Session {
            id: r.get("id")?,
            name: r.get("name")?,
            config: config.unwrap_or_default(),
            proxy: maybe::<String>(r, "proxyUrl").filter(|url| !url.trim().is_empty()),
            linked_at: gowa::seconds(r, "createdAt"),
            phone: maybe(r, "phone").unwrap_or_default(),
            own_name: maybe(r, "pushName").unwrap_or_default(),
        })
    })?;
    // Inside a container the folder has another path, but the same name.
    let folder = env.get("BAILEYS_AUTH_DIR").and_then(|at| Path::new(at.trim()).file_name()?.to_str());
    let folder = folder.unwrap_or("baileys");
    let homes = stores.folder.iter().flat_map(|at| [at.join(folder), at.join("data").join(folder)]);
    let homes: Vec<PathBuf> = homes.collect();
    let mut numbers = Vec::new();
    for Session { id, name, config, proxy, linked_at, phone, own_name } in sessions {
        // Older versions named the folder after the session.
        let mut places = homes.iter().flat_map(|home| [home.join(&id), home.join(&name)]);
        let place = places.find(|place| place.join("creds.json").is_file());
        let unlinked = place.is_none();
        let (keys, business) = if let Some(place) = place {
            let mut others = baileys::files(&place)?;
            let creds = others.remove("creds").context("the keys were there a moment ago")?;
            let creds = baileys::opened(&creds).with_context(|| format!("the keys of {name}"))?;
            if !creds["me"]["id"].is_string() {
                left.push(format!("{name}, because no number is linked to it."));
                continue;
            }
            baileys::read(&creds, others).with_context(|| format!("the keys of {name}"))?
        } else {
            if env.get("ENGINE_TYPE").is_some_and(|engine| engine.trim() == "baileys") {
                left.push(format!("The link of {name}. Name the folder with {folder} in it, and it comes along too."));
            }
            (Keys { jid: phone, name: own_name, ..Keys::default() }, false)
        };
        let mut webhooks = webhooks(own, &id, &name, &mut left)?.into_iter();
        if !config["quietHours"].is_null() {
            left.push(format!("The quiet hours of {name}. Set them again in the settings of the device."));
        }
        let rejects = config["autoRejectCalls"] == true;
        numbers.push(Number {
            webhook: webhooks.next(),
            more_webhooks: webhooks.collect(),
            settings: rejects.then(|| DeviceSettings { reject_calls: true, ..DeviceSettings::default() }),
            address: Some(env.get("BASE_URL").map(|at| at.trim().trim_end_matches('/').to_owned()).unwrap_or_default()),
            old_id: Some(id),
            id: name,
            keys,
            unlinked,
            business,
            proxy,
            linked_at,
            ..Number::default()
        });
    }
    Ok(Some(Old { name: "OpenWA", numbers, left, newer: newer.into_iter().collect(), ..Old::default() }))
}

fn webhooks(own: &Copy, id: &str, name: &str, left: &mut Vec<String>) -> Result<Vec<Wish>> {
    let found = own.all("webhooks", "WHERE sessionId = ?1 ORDER BY createdAt, id", id, |r| {
        let json = |column| maybe::<String>(r, column).and_then(|t| serde_json::from_str::<Value>(&t).ok());
        let events: Vec<String> = json("events").and_then(|e| serde_json::from_value(e).ok()).unwrap_or_default();
        let headers = json("headers").and_then(|h| serde_json::from_value(h).ok()).unwrap_or_default();
        let filters = json("filters").is_some_and(|f| f.as_object().is_some_and(|f| !f.is_empty()));
        let secret = maybe::<String>(r, "secret").filter(|s| !s.is_empty());
        let retries = maybe::<u32>(r, "retryCount").map(|n| n.min(100));
        Ok((r.get::<_, String>("url")?, events, headers, filters, secret, retries, maybe::<bool>(r, "active")))
    })?;
    let mut out = Vec::new();
    for (url, events, headers, filters, secret, retries, active) in found {
        if filters {
            left.push(format!("The filters of a webhook of {name}. Choose the chats and kinds again."));
        }
        let (known, gone): (Vec<_>, Vec<_>) = events.into_iter().partition(|e| e == "*" || openwa::event::is_event(e));
        if !gone.is_empty() {
            left.push(format!("The events {} of {name}.", gone.join(", ")));
        }
        let wish = openwa::session::wished(url, known);
        let paused = wish.paused || active == Some(false);
        out.push(Wish { headers, secret, retries, paused, ..wish });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moves::read;
    use crate::webhook::Form;

    #[test]
    fn a_session_comes_with_its_keys_and_webhooks() {
        let (dir, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let data = dir.path().join("data");
        baileys::tests::session(&data.join("baileys/5f0c1a52-6a0e-4a53-9f0e-1f0c5a3f7b11"));
        let db = rusqlite::Connection::open(data.join("openwa.sqlite")).unwrap();
        db.execute_batch(
            r#"CREATE TABLE migrations (id INTEGER PRIMARY KEY, timestamp bigint, name varchar);
               INSERT INTO migrations VALUES (1, 1793400000000, 'DropUnreportedLidMappings1793400000000');
               CREATE TABLE sessions (id varchar PRIMARY KEY, name varchar, status varchar, phone varchar, pushName varchar,
                   config text, proxyUrl varchar, proxyType varchar, connectedAt datetime, createdAt datetime);
               CREATE TABLE webhooks (id varchar PRIMARY KEY, sessionId varchar, url varchar, events text, secret varchar,
                   headers text, filters text, active boolean, retryCount integer, createdAt datetime);
               INSERT INTO sessions VALUES ('5f0c1a52-6a0e-4a53-9f0e-1f0c5a3f7b11', 'harbour', 'ready', '447700900001', 'Shop',
                   '{"autoRejectCalls":true}', 'http://proxy.example.com:3128', 'http', NULL, '2026-12-28 04:00:00'),
                 ('0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90', 'browser', 'ready', '447700900002', 'Browser', '{}', NULL, NULL, NULL,
                   '2026-12-28 05:00:00');
               INSERT INTO webhooks VALUES ('w1', '5f0c1a52-6a0e-4a53-9f0e-1f0c5a3f7b11', 'https://shop.example.com/openwa',
                   '["message.received","session.restriction"]', 'secret', '{"X-Shop":"1"}', NULL, 1, 3, '2026-12-28 04:00:00'),
                 ('w2', '5f0c1a52-6a0e-4a53-9f0e-1f0c5a3f7b11', 'https://shop.example.com/off', '["*"]', NULL, '{}', '{}', 0, 0,
                   '2026-12-28 04:01:00'),
                 ('w3', '0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90', 'https://shop.example.com/browser', '["*"]', NULL, '{}', NULL,
                   1, 3, '2026-12-28 05:00:00');"#,
        )
        .unwrap();
        let old = read(dir.path(), scratch.path()).unwrap();
        assert_eq!((old.name, old.numbers.len(), old.doubts().len()), ("OpenWA", 2, 0));
        let harbour = &old.numbers[0];
        assert_eq!((harbour.id.as_str(), harbour.phone()), ("harbour", "447700900001"));
        assert_eq!((harbour.unreadable().0, harbour.linked_at), (0, Some(1_798_430_400)));
        assert_eq!(harbour.proxy.as_deref(), Some("http://proxy.example.com:3128"));
        assert!(harbour.settings.as_ref().unwrap().reject_calls);
        let first = harbour.webhook.as_ref().unwrap();
        assert_eq!((first.secret.as_deref(), first.events.join(" ").as_str()), (Some("secret"), "message.received"));
        assert_eq!(
            (first.form, harbour.old_id.as_deref()),
            (Form::Openwa, Some("5f0c1a52-6a0e-4a53-9f0e-1f0c5a3f7b11"))
        );
        assert_eq!((first.headers["X-Shop"].as_str(), first.retries, first.paused), ("1", Some(3), false));
        assert!(harbour.more_webhooks[0].paused && harbour.more_webhooks[0].events.is_empty());
        assert!(old.left.iter().any(|l| l.contains("session.restriction")), "{:?}", old.left);
        let browser = &old.numbers[1];
        assert_eq!((browser.unlinked, browser.phone(), browser.keys.name.as_str()), (true, "447700900002", "Browser"));
        assert_eq!(browser.old_id.as_deref(), Some("0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90"));
        assert_eq!(browser.webhook.as_ref().unwrap().url, "https://shop.example.com/browser");
    }
}
