//! WAHA. Two of its engines keep keys that can be read: NOWEB as Baileys writes them, and GOWS in whatsmeow's tables. They lie
//! in one folder for each session, or in one database for each session. The other two, WEBJS and WPP, run a browser that
//! keeps its keys to itself, so a number on them needs one QR code. Everything around it comes along.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use super::{Copy, Number, Old, Stores, baileys, evolution, gowa, maybe, postgres};
use crate::engine::moved::Keys;
use crate::engine::{Known, Past, PastChat};
use crate::rules::DeviceSettings;
use crate::waha;
use crate::webhook::Wish;

/// The settings of its sessions, on a server. In a folder they are files.
pub(super) const TABLES: &[&str] = &["session_config", "me", "api_key"];
/// What it keeps of one session in the database of that session, when the engine is NOWEB.
pub(super) const SESSION: &[&str] = &["auth", "contacts", "chats"];

const CONFIG: &str = ".waha.session.config.json";
const ENGINES: [&str; 4] = ["noweb", "gows", "webjs", "wpp"];

fn inside(folder: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path());
    let mut all: Vec<_> = all.filter(|path| path.is_dir()).collect();
    all.sort();
    all
}

/// The folders of its sessions, each in the folder of an engine. Other gateways keep `creds.json` in such a place too, so
/// the name of the engine or its own settings file has to be there.
fn sessions(home: &Path) -> Vec<PathBuf> {
    let engine = |at: &Path| at.file_name().is_some_and(|name| ENGINES.iter().any(|engine| name == *engine));
    let of = |at: PathBuf| {
        let known = engine(&at);
        inside(&at).into_iter().filter(move |session| known || session.join(CONFIG).is_file())
    };
    inside(home).into_iter().flat_map(of).collect()
}

/// The folder somebody named, or `.sessions` in it.
fn home(folder: &Path) -> Option<PathBuf> {
    [folder.to_owned(), folder.join(".sessions")].into_iter().find(|home| !sessions(home).is_empty())
}

/// Its databases in a folder. Its own one is open for as long as it runs.
pub(super) fn files(folder: &Path) -> Vec<PathBuf> {
    let Some(home) = home(folder) else { return Vec::new() };
    let own = inside(&home).into_iter().map(|at| at.join("waha.sqlite3"));
    let each = sessions(&home).into_iter().flat_map(|at| ["gows.db", "store.sqlite3"].map(|file| at.join(file)));
    own.chain(each).filter(|file| file.is_file()).collect()
}

/// The databases of a WAHA beside the one its address names, because it makes one for every session.
pub(super) fn databases(address: &postgres::Address) -> Result<Vec<postgres::Address>> {
    let mut server = postgres::Server::connect(address)?;
    let names = server.list("SELECT datname::text FROM pg_database WHERE datname LIKE 'waha\\_%' ORDER BY 1")?;
    Ok(names.into_iter().map(|name| address.beside(name)).filter(|other| other != address).collect())
}

/// What a session is there, before anything of it is read.
struct Session<'a> {
    name: String,
    config: Value,
    /// The keys of Baileys, each with its name.
    baileys: HashMap<String, String>,
    whatsmeow: Option<&'a Copy>,
    /// Chats and names of the engine NOWEB.
    store: Option<&'a Copy>,
}

pub(super) fn read(stores: &Stores, env: &HashMap<String, String>) -> Result<Option<Old>> {
    let get = |name: &str| env.get(name).map(|v| v.trim()).filter(|v| !v.is_empty());
    if get("WHATSAPP_SESSIONS_MONGO_URL").is_some() {
        bail!("This WAHA keeps its sessions in MongoDB. WavePost reads them from a folder or from PostgreSQL.");
    }
    let server = stores.with("session_config").filter(|own| own.has("me").unwrap_or_default());
    let sessions = match (server, stores.folder.as_deref().and_then(home)) {
        (Some(own), _) => on_a_server(stores, own, get("WAHA_SESSION_NAMESPACE").or(get("WHATSAPP_DEFAULT_ENGINE")))?,
        (None, Some(home)) => in_a_folder(stores, &home)?,
        (None, None) => return Ok(None),
    };
    let mut left = vec![
        "The paths of WAHA that fewer apps use. docs/waha.md lists the ones that answer here.".to_owned(),
        "The global API key. WavePost has logins of its own.".to_owned(),
        "Old messages. Chats and contacts come along.".to_owned(),
    ];
    let mut newer = Vec::new();
    let mut numbers = Vec::new();
    for Session { name, config, mut baileys, whatsmeow, store } in sessions {
        let mut unlinked = false;
        let (keys, business, past) = if let Some(creds) = baileys.remove("creds") {
            let creds = baileys::opened(&creds).with_context(|| format!("the keys of {name}"))?;
            if !creds["me"]["id"].is_string() {
                left.push(format!("{name}, because no number is linked to it."));
                continue;
            }
            let (keys, business) = baileys::read(&creds, baileys).with_context(|| format!("the keys of {name}"))?;
            let past = store.map(|store| past(store, &keys)).transpose()?.unwrap_or_default();
            (keys, business, past)
        } else if let Some(db) = whatsmeow {
            let keys_are = ("the keys", Some(db), "whatsmeow_version", "version", gowa::TESTED[0]);
            newer.extend(gowa::newer("WAHA", &[keys_are])?);
            let hidden = gowa::hidden(db)?;
            let Some((keys, business)) = gowa::whatsmeow(db, db, &hidden)?.into_iter().next() else {
                left.push(format!("{name}, because no number is linked to it."));
                continue;
            };
            let mut chats = BTreeMap::new();
            gowa::marks(db, &keys.jid, &hidden, &mut chats)?;
            let people = gowa::people(db, &keys.jid, &hidden)?;
            (keys, business, Past { people, chats: chats.into_values().collect(), ..Past::default() })
        } else {
            unlinked = true;
            (own_number(stores, &name)?, false, Past::default())
        };
        let mut webhooks = webhooks(&config["webhooks"], &name, &mut left).into_iter();
        numbers.push(Number {
            token: token(stores, &name)?,
            webhook: webhooks.next(),
            more_webhooks: webhooks.collect(),
            settings: habits(&config["ignore"]),
            address: Some(
                get("WHATSAPP_API_PUBLIC_URL")
                    .or(get("WAHA_PUBLIC_URL"))
                    .unwrap_or_default()
                    .trim_end_matches('/')
                    .to_owned(),
            ),
            about: Some(config["metadata"].clone()).filter(Value::is_object),
            proxy: proxy(&config["proxy"]),
            id: name,
            keys,
            unlinked,
            business,
            past,
            ..Number::default()
        });
    }
    newer.dedup();
    let global = get("WHATSAPP_HOOK_URL").map(|url| ("WAVEPOST_WEBHOOK", url.to_owned()));
    Ok(Some(Old { name: "WAHA", numbers, settings: global.into_iter().collect(), left, newer, ..Old::default() }))
}

fn in_a_folder<'a>(stores: &'a Stores, home: &Path) -> Result<Vec<Session<'a>>> {
    let copy = |at: PathBuf| stores.all.iter().find(|copy| Path::new(&copy.name) == at);
    let session = |at: PathBuf| {
        let config = std::fs::read_to_string(at.join(CONFIG)).unwrap_or_default();
        let mut baileys = HashMap::new();
        if at.join("creds.json").is_file() {
            baileys = baileys::files(&at)?;
        }
        Ok(Session {
            name: at.file_name().and_then(|name| name.to_str()).context("a session without a name")?.to_owned(),
            config: serde_json::from_str(&config).unwrap_or_default(),
            baileys,
            whatsmeow: copy(at.join("gows.db")).filter(|db| db.has("whatsmeow_device").unwrap_or_default()),
            store: copy(at.join("store.sqlite3")),
        })
    };
    sessions(home).into_iter().map(session).collect()
}

/// `space` stands in the names of the databases of the sessions. Without the settings it is the one of the main database.
fn on_a_server<'a>(stores: &'a Stores, own: &Copy, space: Option<&str>) -> Result<Vec<Session<'a>>> {
    let main = own.name.rsplit('/').next().unwrap_or_default();
    let space = space.map_or_else(|| main.trim_start_matches("waha_").to_owned(), str::to_lowercase);
    let all = own.all("session_config", "WHERE ?1 = '' ORDER BY id", "", |r| {
        Ok((r.get::<_, String>("id")?, maybe::<String>(r, "data").unwrap_or_default()))
    })?;
    let session = |(name, config): (String, String)| {
        let other = |c: char| if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' { c } else { '_' };
        let database = format!("waha_{space}_{}", name.to_lowercase().chars().map(other).collect::<String>());
        let found = stores.all.iter().find(|copy| copy.name.rsplit('/').next() == Some(&database));
        let with = |table: &str| found.filter(|db| db.has(table).unwrap_or_default());
        // Here everything lies one step deeper than in the files: {"id", "data"} and {"id", "config"}.
        let deeper = |text: &str, name: &str| {
            let mut whole: Value = serde_json::from_str(text).unwrap_or_default();
            whole.get_mut(name).map(Value::take).unwrap_or_default()
        };
        let baileys = with("auth").map(|db| {
            db.all("auth", "WHERE ?1 = ''", "", |r| {
                Ok((r.get::<_, String>("id")?, deeper(&r.get::<_, String>("data")?, "data").to_string()))
            })
        });
        Ok(Session {
            name,
            config: deeper(&config, "config"),
            baileys: baileys.transpose()?.into_iter().flatten().collect(),
            whatsmeow: with("whatsmeow_device"),
            store: with("chats"),
        })
    };
    all.into_iter().map(session).collect()
}

/// What WAHA wrote down about the number of a session.
fn own_number(stores: &Stores, name: &str) -> Result<Keys> {
    let found = noted(stores, "me", "WHERE id = ?1", name, "data")?;
    let whole: Value = found.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
    let text = |name: &str| whole["me"][name].as_str().unwrap_or_default().to_owned();
    Ok(Keys { jid: text("id").replace("@c.us", "@s.whatsapp.net"), name: text("pushName"), ..Keys::default() })
}

/// The key that opens this session and no other.
fn token(stores: &Stores, name: &str) -> Result<Option<String>> {
    noted(stores, "api_key", "WHERE session = ?1 AND isActive = 1 ORDER BY id", name, "key")
}

/// In a folder each engine that ever ran has a database of its own, so the session may stand in any of them.
fn noted(stores: &Stores, table: &str, of: &str, session: &str, column: &str) -> Result<Option<String>> {
    for own in &stores.all {
        let found = own.all(table, of, session, |r| Ok(maybe::<String>(r, column)))?;
        if let Some(text) = found.into_iter().flatten().next() {
            return Ok(Some(text));
        }
    }
    Ok(None)
}

fn webhooks(all: &Value, name: &str, left: &mut Vec<String>) -> Vec<Wish> {
    let mut one = |theirs: &Value| {
        theirs["url"].as_str().filter(|url| !url.trim().is_empty())?;
        let events = theirs["events"].as_array().into_iter().flatten().filter_map(Value::as_str);
        let gone: Vec<_> = events.filter(|e| *e != "*" && !waha::event::is_event(e)).collect();
        if !gone.is_empty() {
            left.push(format!("The events {} of {name}.", gone.join(", ")));
        }
        Some(waha::session::wished(theirs))
    };
    all.as_array().into_iter().flatten().filter_map(&mut one).collect()
}

fn habits(ignore: &Value) -> Option<DeviceSettings> {
    let on = |name: &str| ignore[name] == true;
    (on("groups") || on("channels") || on("status")).then(|| DeviceSettings {
        ignore_groups: on("groups"),
        ignore_channels: on("channels"),
        ignore_statuses: on("status"),
        ..DeviceSettings::default()
    })
}

/// `{"server": "socks5://host:port", "username": "…", "password": "…"}`, where the protocol can be missing.
pub(super) fn proxy(from: &Value) -> Option<String> {
    let server = from["server"].as_str()?.trim();
    let (protocol, place) = server.split_once("://").unwrap_or(("http", server));
    let (host, port) = place.trim_end_matches('/').rsplit_once(':')?;
    let whole = json!({ "protocol": protocol, "host": host, "port": port,
                        "username": from["username"], "password": from["password"] });
    evolution::proxy(&whole)
}

/// Its chats and the names of people, each a line of JSON as Baileys told it.
fn past(store: &Copy, keys: &Keys) -> Result<Past> {
    let hidden: HashMap<String, String> = keys.hidden.iter().cloned().collect();
    let text = |v: &Value| v.as_str().filter(|t| !t.is_empty()).map(str::to_owned);
    let data = |r: &rusqlite::Row| -> rusqlite::Result<(String, Value)> {
        let data = maybe::<String>(r, "data").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Ok((r.get("id")?, data))
    };
    let mut people = Vec::new();
    for (id, one) in store.all("contacts", "WHERE id NOT LIKE '%@g.us' AND ?1 = ''", "", data)? {
        let known = Known {
            lid: id.ends_with("@lid").then(|| id.clone()).or_else(|| text(&one["lid"])),
            saved_name: text(&one["name"]),
            own_name: text(&one["notify"]).or_else(|| text(&one["verifiedName"])),
            id: gowa::person(id, &hidden),
            ..Known::default()
        };
        super::know(&mut people, known);
    }
    let at = |v: &Value| v.as_i64().filter(|at| *at > 0);
    let mut chats = BTreeMap::new();
    for (id, one) in store.all("chats", "WHERE ?1 = ''", "", data)? {
        let id = gowa::person(id, &hidden);
        chats.entry(id.clone()).or_insert_with(|| PastChat {
            id,
            name: text(&one["name"]),
            last_at: at(&one["conversationTimestamp"]),
            unread: one["unreadCount"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or_default(),
            archived: one["archived"] == true,
            pinned_at: at(&one["pinned"]),
            ..PastChat::default()
        });
    }
    Ok(Past { people, chats: chats.into_values().collect(), ..Past::default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moves::{files, read};

    /// A WAHA that ran with three engines, one after the other.
    fn folder(at: &Path) {
        let home = at.join(".sessions");
        let shop = home.join("noweb/harbour");
        baileys::tests::session(&shop);
        let config = json!({
            "webhooks": [
                { "url": "https://shop.example.com/waha", "events": ["message", "session.status", "engine.event"],
                  "hmac": { "key": "secret" }, "retries": { "policy": "constant", "delaySeconds": 2, "attempts": 15 },
                  "customHeaders": [{ "name": "X-Shop", "value": "1" }] },
                { "url": "https://shop.example.com/all", "events": ["*"] },
            ],
            "metadata": { "user.id": "7" }, "ignore": { "status": true, "groups": null },
            "proxy": { "server": "proxy.example.com:3128", "username": "shop", "password": "p@ss" },
        });
        std::fs::write(shop.join(CONFIG), config.to_string()).unwrap();
        let store = rusqlite::Connection::open(shop.join("store.sqlite3")).unwrap();
        store
            .execute_batch(
                "CREATE TABLE contacts (id TEXT PRIMARY KEY, data TEXT);
                 CREATE TABLE chats (id TEXT PRIMARY KEY, conversationTimestamp INTEGER, data TEXT);
                 INSERT INTO contacts VALUES ('447700900003@s.whatsapp.net',
                     '{\"id\":\"447700900003@s.whatsapp.net\",\"name\":\"Ana\",\"notify\":\"ana\"}');
                 INSERT INTO chats VALUES ('100000000000003@lid', 1798430400,
                     '{\"id\":\"100000000000003@lid\",\"unreadCount\":3,\"conversationTimestamp\":1798430400}');",
            )
            .unwrap();
        let own = rusqlite::Connection::open(home.join("noweb/waha.sqlite3")).unwrap();
        own.execute_batch(
            "CREATE TABLE api_key (id TEXT PRIMARY KEY, \"key\" TEXT, \"isActive\" INTEGER, session TEXT, data TEXT);
             INSERT INTO api_key VALUES ('1', 'old', 0, 'harbour', '{}'), ('2', 'open-harbour', 1, 'harbour', '{}');",
        )
        .unwrap();
        std::fs::create_dir_all(home.join("gows/second")).unwrap();
        let keys = include_str!("../../tests/moves/gowa/storages/whatsapp.sql");
        rusqlite::Connection::open(home.join("gows/second/gows.db")).unwrap().execute_batch(keys).unwrap();
        std::fs::create_dir_all(home.join("webjs/third")).unwrap();
        std::fs::write(home.join("webjs/third").join(CONFIG), config.to_string()).unwrap();
        let own = rusqlite::Connection::open(home.join("webjs/waha.sqlite3")).unwrap();
        own.execute_batch(
            "CREATE TABLE api_key (id TEXT PRIMARY KEY, \"key\" TEXT, \"isActive\" INTEGER, session TEXT, data TEXT);
             INSERT INTO api_key VALUES ('1', 'open-third', 1, 'third', '{}');
             CREATE TABLE me (id TEXT PRIMARY KEY, data TEXT);
             INSERT INTO me VALUES ('third', '{\"id\":\"third\",\"me\":{\"id\":\"447700900005@c.us\",\"pushName\":\"Third\"}}');",
        )
        .unwrap();
    }

    #[test]
    fn every_session_comes_with_what_belongs_to_it() {
        let (dir, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        folder(dir.path());
        assert_eq!(files(dir.path()).len(), 4);
        let old = read(dir.path(), scratch.path()).unwrap();
        assert_eq!((old.name, old.numbers.len(), old.doubts()), ("WAHA", 3, Vec::<String>::new()));
        let harbour = old.numbers.iter().find(|n| n.id == "harbour").unwrap();
        assert_eq!((harbour.phone(), harbour.token.as_deref()), ("447700900001", Some("open-harbour")));
        assert_eq!((harbour.unreadable().0, harbour.conversations()), (0, 3));
        assert_eq!(harbour.proxy.as_deref(), Some("http://shop:p%40ss@proxy.example.com:3128"));
        let first = harbour.webhook.as_ref().unwrap();
        assert_eq!(
            (first.secret.as_deref(), first.events.join(" ").as_str()),
            (Some("secret"), "message session.status")
        );
        assert_eq!((first.retries, first.retry_wait_seconds, first.retry_same_wait), (Some(15), Some(2), true));
        assert_eq!(first.headers["X-Shop"], "1");
        assert_eq!((harbour.more_webhooks.len(), harbour.more_webhooks[0].events.len()), (1, 0));
        assert!(!harbour.more_webhooks[0].paused);
        assert!(harbour.settings.as_ref().unwrap().ignore_statuses);
        let chat = &harbour.past.chats[0];
        assert_eq!(
            (chat.id.as_str(), chat.unread, chat.last_at),
            ("447700900003@s.whatsapp.net", 3, Some(1_798_430_400))
        );
        assert_eq!(harbour.past.people[0].saved_name.as_deref(), Some("Ana"));
        assert!(old.numbers.iter().any(|n| n.id == "second" && n.conversations() > 0));
        assert_eq!(
            (first.form, harbour.about.as_ref().unwrap()),
            (crate::webhook::Form::Waha, &json!({ "user.id": "7" }))
        );
        assert!(old.left.iter().any(|l| l.contains("engine.event")), "{:?}", old.left);
        // The browser of this one gives no keys away. Everything else is here, and it asks for a QR code.
        let third = old.numbers.iter().find(|n| n.id == "third").unwrap();
        assert_eq!((third.unlinked, third.phone(), third.token.as_deref()), (true, "447700900005", Some("open-third")));
        assert_eq!((third.more_webhooks.len(), third.webhook.as_ref().unwrap().retries), (1, Some(15)));
        assert!(!harbour.unlinked && third.proxy == harbour.proxy && third.about == harbour.about);
    }

    /// The tables that WAHA itself made in PostgreSQL, where everything lies one step deeper than in its files.
    #[test]
    fn a_session_on_a_server_comes_the_same_way() {
        let copy = |name: &str, tables: &str| {
            let conn = rusqlite::Connection::open_in_memory().unwrap();
            conn.execute_batch(&tables.replace("public.", "")).unwrap();
            let (name, busy) = (format!("postgres://db/{name}"), Vec::new());
            Copy { name, server: true, busy, conn, _folder: crate::moves::Temporary(PathBuf::new()) }
        };
        let own = copy("waha_noweb", include_str!("../../tests/moves/postgres/waha_noweb.sql"));
        let session = include_str!("../../tests/moves/postgres/waha_noweb_harbour.sql");
        let all = vec![own, copy("waha_noweb_harbour", session)];
        let stores = Stores { all, conversations: None, folder: None };
        let old = super::read(&stores, &HashMap::new()).unwrap().unwrap();
        assert_eq!(old.numbers.len(), 1, "{:?}", old.left);
        let harbour = &old.numbers[0];
        assert_eq!((harbour.phone(), harbour.token.as_deref()), ("447700900001", Some("open-harbour")));
        assert_eq!((harbour.unreadable().0, harbour.conversations()), (0, 3));
        assert_eq!((harbour.past.chats[0].unread, harbour.past.people.len()), (3, 1));
        let first = harbour.webhook.as_ref().unwrap();
        assert_eq!((first.url.as_str(), first.secret.as_deref()), ("https://shop.example.com/waha", Some("secret")));
        assert_eq!((harbour.more_webhooks.len(), harbour.about.as_ref().unwrap()), (1, &json!({ "user.id": "7" })));
    }

    #[test]
    fn a_proxy_without_a_protocol() {
        let of = |server: &str| proxy(&json!({ "server": server }));
        assert_eq!(of("socks5://10.0.0.1:1080").as_deref(), Some("socks5://10.0.0.1:1080"));
        assert_eq!(of("proxy.example.com:3128").as_deref(), Some("http://proxy.example.com:3128"));
        assert_eq!(of("proxy.example.com"), None);
    }
}
