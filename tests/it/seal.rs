//! With `WAVEPOST_SEAL_KEY` no secret can be read in the files of the database, and everything works as before.

use std::path::Path;
use std::sync::Arc;

use axum::body::Bytes;
use axum::http::HeaderMap;
use hmac::{Hmac, KeyInit, Mac};
use rusqlite::Connection;
use serde_json::json;
use sha2::Sha256;
use wavepost::store::Store;

use crate::common::{Api, settings};
use crate::fleet::base64;

const KEY: &str = "a key of this test alone";

/// Every place of a secret: the table, the column, and what puts one there.
const PLACES: &[(&str, &str, &str)] = &[
    ("devices", "proxy", "INSERT INTO devices (id, session, proxy, created_at) VALUES ('shop', 1, ?1, 1)"),
    ("webhooks", "config", "INSERT INTO webhooks (id, config, created_at) VALUES ('w', ?1, 1)"),
    ("bots", "config", "INSERT INTO bots (id, device_id, config, created_at) VALUES ('b', 'shop', ?1, 1)"),
    (
        "chatwoot",
        "config",
        "INSERT INTO chatwoot (device_id, config, created_at, updated_at) VALUES ('shop', ?1, 1, 1)",
    ),
    (
        "cloud_accounts",
        "config",
        "INSERT INTO cloud_accounts (device_id, config, verify_token, since) VALUES ('shop', ?1, '', 1)",
    ),
    ("cloud_accounts", "verify_token", "UPDATE cloud_accounts SET verify_token = ?1"),
    ("cloud_flows", "key", "INSERT INTO cloud_flows (device_id, key, public_key, secret) VALUES ('shop', ?1, '', '')"),
    ("cloud_flows", "secret", "UPDATE cloud_flows SET secret = ?1"),
    (
        "deliveries",
        "url",
        "INSERT INTO deliveries (request_id, webhook_id, url, device_id, event, body, created_at)
            VALUES ('d', 'w', ?1, 'shop', 'message', '{}', 1)",
    ),
    ("device_buckets", "config", "INSERT INTO device_buckets (device_id, config, since) VALUES ('shop', ?1, 1)"),
    (
        "incoming",
        "wish",
        "INSERT INTO incoming (id, hash, device_id, wish, created_at) VALUES ('i', x'00', 'shop', ?1, 1)",
    ),
    ("incoming_calls", "call", "INSERT INTO incoming_calls (incoming_id, at, call) VALUES ('i', 1, ?1)"),
    (
        "plugins",
        "settings",
        "INSERT INTO plugins (id, source, sha256, head, settings, permissions, since, created_at, updated_at)
            VALUES ('g', '', '', '{}', ?1, '[]', 1, 1, 1)",
    ),
    ("plugin_kept", "value", "INSERT INTO plugin_kept (plugin_id, name, value) VALUES ('g', 'n', ?1)"),
    ("proxies", "address", "INSERT INTO proxies (id, address, added_at) VALUES ('p', ?1, 1)"),
    ("relays", "config", "INSERT INTO relays (device_id, config, since) VALUES ('shop', ?1, 1)"),
    ("repeats", "answer", "INSERT INTO repeats (name, asked, answer, at) VALUES ('r', x'00', ?1, 1)"),
    ("secrets", "value", "INSERT INTO secrets (name, value) VALUES ('links', ?1)"),
];

fn secret(table: &str, column: &str) -> String {
    format!("topsecret of {table} in {column}")
}

/// Whether a text stands readable in the database or in its log.
fn readable(database: &Path, text: &str) -> bool {
    let log = database.with_extension("db-wal");
    let has = |file: &Path| {
        std::fs::read(file).is_ok_and(|bytes| bytes.windows(text.len()).any(|part| part == text.as_bytes()))
    };
    has(database) || has(&log)
}

/// The thread that writes ends a moment after the store is dropped.
async fn closed(database: &Path) {
    for _ in 0..400 {
        let c = Connection::open(database).unwrap();
        let mode = c.query_row("PRAGMA journal_mode = DELETE", [], |r| r.get::<_, String>(0));
        if mode.is_ok_and(|mode| mode == "delete") {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("the database stays open");
}

/// A folder of a gateway without a key, with a secret in every place.
async fn before(database: &Path) {
    let store = Store::open_with(database, None).unwrap();
    let fill = store.write(|c| {
        for (table, column, sql) in PLACES {
            c.execute(sql, [secret(table, column)])?;
        }
        c.execute("INSERT INTO webhooks (id, config, created_at) VALUES ('old', 'topsecret of long ago', 1)", [])
    });
    fill.await.unwrap();
    store.write(|c| c.execute("DELETE FROM webhooks WHERE id = 'old'", [])).await.unwrap();
    drop(store);
    closed(database).await;
}

fn refused(database: &Path, key: Option<&str>) -> String {
    Store::open_with(database, key).err().expect("it has to be refused").to_string()
}

#[tokio::test]
async fn the_first_start_with_a_key_seals_every_secret_of_an_older_folder() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("wavepost.db");
    before(&database).await;
    for (table, column, _) in PLACES {
        assert!(readable(&database, &secret(table, column)), "{table}.{column} was not there to begin with");
    }
    // Twice, because the second start finds everything sealed.
    for _ in 0..2 {
        let store = Store::open_with(&database, Some(KEY)).unwrap();
        for (table, column, _) in PLACES {
            assert!(!readable(&database, &secret(table, column)), "{table}.{column} can be read in the file");
            let but = if *table == "secrets" { "WHERE name = 'links'" } else { "" };
            let sql = format!("SELECT {column}, unseal({column}) FROM {table} {but}");
            let row = |r: &rusqlite::Row| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?));
            let (kept, open) = store.read(move |c| c.query_row(&sql, [], row)).await.unwrap();
            assert!(kept.starts_with("sealed:1:"), "{table}.{column}: {kept}");
            assert_eq!(open, secret(table, column));
        }
        // Also what was removed before, and still stood in a free place of the file.
        assert!(!readable(&database, "topsecret"));
        drop(store);
        closed(&database).await;
    }
}

#[tokio::test]
async fn a_sealed_folder_opens_only_with_its_key() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("wavepost.db");
    before(&database).await;
    assert!(refused(&database, Some("too short")).contains("12 characters or more"));
    drop(Store::open_with(&database, Some(KEY)).unwrap());
    closed(&database).await;
    let wrong = refused(&database, Some("another key of this test"));
    assert!(wrong.starts_with("WAVEPOST_SEAL_KEY is not the key"), "{wrong}");
    let none = refused(&database, None);
    assert!(none.starts_with("The secrets in this database are sealed."), "{none}");
    Store::open_with(&database, Some(KEY)).unwrap();
}

#[tokio::test]
async fn without_a_key_everything_stays_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("wavepost.db");
    before(&database).await;
    let store = Store::open_with(&database, None).unwrap();
    let sql = "SELECT config, seal(config), unseal(config), seal(NULL) IS NULL FROM webhooks";
    let row = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?));
    let (kept, sealed, open, nothing): (String, String, String, bool) =
        store.read(move |c| c.query_row(sql, [], row)).await.unwrap();
    let as_it_was = secret("webhooks", "config");
    assert_eq!((&kept, &sealed, &open, nothing), (&as_it_was, &as_it_was, &as_it_was, true));
    let sql = "SELECT count(*) FROM secrets WHERE name LIKE 'seal%'";
    assert_eq!(store.read(move |c| c.query_row(sql, [], |r| r.get::<_, i64>(0))).await.unwrap(), 0);
}

#[tokio::test]
async fn a_gateway_with_a_key_works_and_writes_no_secret_readable() {
    let (told, mut heard) = tokio::sync::mpsc::unbounded_channel();
    let take = move |headers: HeaderMap, body: Bytes| {
        let _ = told.send((headers, body));
        async {}
    };
    let program = axum::Router::new().route("/", axum::routing::post(take));
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, program).await });

    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("wavepost.db");
    let store = Store::open_with(&database, Some(KEY)).unwrap();
    let mut api = Api::over(dir, store, Arc::default(), settings()).await.link().await;

    let headers = json!({ "Authorization": "Bearer topsecret-header" });
    let hook = json!({ "url": url, "events": ["message"], "secret": "topsecret-of-a-webhook", "headers": headers });
    let hook = api.call("webhooks.create", hook).await;
    assert_eq!(api.call("webhooks.test", json!({ "id": hook["id"] })).await["ok"], true);
    let (headers, body) = heard.recv().await.unwrap();
    assert_eq!(headers["authorization"], "Bearer topsecret-header");
    let mut sign = Hmac::<Sha256>::new_from_slice(b"topsecret-of-a-webhook").unwrap();
    sign.update(&body);
    let sign = format!("sha256={}", hex::encode(sign.finalize().into_bytes()));
    assert_eq!(headers["x-hub-signature-256"], sign.as_str());

    api.call("proxies.add", json!({ "address": "socks5://me:topsecret-shared@10.0.0.1:1080" })).await;
    assert_eq!(api.call("proxies.list", json!({})).await[0]["address"], "socks5://***@10.0.0.1:1080");
    let own = json!({ "proxy": "socks5://me:topsecret-own@10.0.0.2:1080" });
    assert_eq!(api.call("devices.set_proxy", own).await["proxy"], "socks5://***@10.0.0.2:1080");

    assert!(!readable(&database, "topsecret"));
    // The next start reads them again.
    let again = Store::open_with(&database, Some(KEY)).unwrap();
    let sql = "SELECT (SELECT unseal(config) FROM webhooks) || (SELECT unseal(address) FROM proxies)
        || (SELECT unseal(proxy) FROM devices)";
    let all: String = again.read(move |c| c.query_row(sql, [], |r| r.get(0))).await.unwrap();
    for word in ["topsecret-of-a-webhook", "topsecret-header", "topsecret-shared", "topsecret-own"] {
        assert!(all.contains(word), "{word}");
    }
}

async fn gateway(key: Option<&str>) -> Api {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open_with(&dir.path().join("wavepost.db"), key).unwrap();
    Api::over(dir, store, Arc::default(), settings()).await
}

#[tokio::test]
async fn one_number_goes_to_a_gateway_with_another_key_or_none() {
    let mut old = gateway(Some(KEY)).await.link().await;
    let own = json!({ "proxy": "socks5://me:topsecret-own@10.0.0.2:1080" });
    old.call("devices.set_proxy", own).await;
    let password = "correct horse battery";
    let (_, bytes) = old.file("devices.export", "/export", json!({ "password": password, "with_files": false })).await;
    for key in [Some("another key of this test"), None] {
        let mut new = gateway(key).await;
        let file = new.call("media.upload", json!({ "file": { "base64": base64(&bytes) } })).await;
        new.call("devices.import", json!({ "file": file["id"], "password": password, "id": "shop-2" })).await;
        let store = Store::open_with(&new.folder().join("wavepost.db"), key).unwrap();
        let row = |r: &rusqlite::Row| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?));
        let sql = "SELECT proxy, unseal(proxy) FROM devices WHERE id = 'shop-2'";
        let (kept, open) = store.read(move |c| c.query_row(sql, [], row)).await.unwrap();
        assert_eq!(kept.starts_with("sealed:1:"), key.is_some());
        assert!(open.contains("topsecret-own"));
    }
}
