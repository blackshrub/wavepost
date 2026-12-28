//! Evolution API. Its numbers lie in PostgreSQL. Their keys lie there too, or in Redis, or in files, as two of its
//! settings say.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use super::postgres::{self, Link};
use super::{Copy, Number, Old, Stores, baileys, evolution, gowa, maybe};
use crate::engine::{Known, Past, PastChat};
use crate::webhook::Wish;

/// Its own tables. Prisma writes their names with a large letter.
pub(super) const TABLES: &[&str] =
    &["Instance", "Session", "Webhook", "Proxy", "Setting", "Chatwoot", "Chat", "Contact", "_prisma_migrations"];

/// The day and time in the name of the newest change of its tables that a test moves.
const TESTED: &str = "20261207220550";

/// Its events, with ours that say the same.
const EVENTS: &[(&str, &[&str])] = &[
    ("MESSAGES_UPSERT", &["message", "message.reaction"]),
    ("MESSAGES_EDITED", &["message.edited"]),
    ("MESSAGES_UPDATE", &["message.ack"]),
    ("MESSAGES_DELETE", &["message.revoked", "message.deleted"]),
    ("SEND_MESSAGE", &["message.sent"]),
    ("SEND_MESSAGE_UPDATE", &["message.state"]),
    ("MESSAGES_SET", &["history.received"]),
    ("CONTACTS_UPSERT", &["contact.*"]),
    ("CONTACTS_UPDATE", &["contact.*"]),
    ("CHATS_UPSERT", &["chat.changed"]),
    ("CHATS_UPDATE", &["chat.changed"]),
    ("CHATS_DELETE", &["chat.changed"]),
    ("GROUPS_UPSERT", &["group.*"]),
    ("GROUP_UPDATE", &["group.*"]),
    ("GROUP_PARTICIPANTS_UPDATE", &["group.*"]),
    ("CONNECTION_UPDATE", &["device.*"]),
    ("QRCODE_UPDATED", &["device.qr", "device.qr_expired"]),
    ("CALL", &["call.*"]),
    ("LABELS_EDIT", &["label.edit"]),
    ("LABELS_ASSOCIATION", &["label.association"]),
];

struct Instance {
    id: String,
    name: String,
    token: Option<String>,
    kind: String,
    linked_at: Option<i64>,
}

/// Whether these settings are the ones of Evolution API.
pub(super) fn is(env: &HashMap<String, String>) -> bool {
    env.contains_key("DATABASE_CONNECTION_URI") && env.contains_key("AUTHENTICATION_API_KEY")
}

pub(super) fn read(stores: &Stores, env: &HashMap<String, String>) -> Result<Option<Old>> {
    let get = |name: &str| env.get(name).map(|v| v.trim()).filter(|v| !v.is_empty());
    let on = |name: &str| get(name) == Some("true");
    if is(env) && get("DATABASE_PROVIDER") == Some("mysql") {
        bail!("This Evolution API keeps its data in MySQL. WavePost reads it only from PostgreSQL.");
    }
    let Some(own) = stores.with("Instance").filter(|own| own.has("Session").unwrap_or_default()) else {
        return Ok(None);
    };
    if on("PROVIDER_ENABLED") {
        bail!(
            "This Evolution API keeps its keys with another service (PROVIDER_ENABLED). WavePost cannot read them there."
        );
    }
    let changes = own.all("_prisma_migrations", "WHERE ?1 = ''", "", |r| r.get::<_, String>("migration_name"))?;
    let newest = changes.iter().filter_map(|name| name.split('_').next()).max().filter(|newest| *newest > TESTED);
    let newer = newest.map(|newest| {
        format!("Evolution API changed its tables on {newest}. WavePost was tested up to the change of {TESTED}.")
    });
    let mut left = vec![
        "Its paths and the form of its webhooks. Requests and events use the ones of WavePost.".to_owned(),
        "The global API key. WavePost has logins of its own.".to_owned(),
        "Old messages. Chats and contacts come along.".to_owned(),
    ];
    let instances = own.all("Instance", "WHERE ?1 = '' ORDER BY createdAt, id", "", |r| {
        let text = |column| maybe::<String>(r, column).filter(|t| !t.trim().is_empty());
        Ok(Instance {
            id: r.get("id")?,
            name: text("name").unwrap_or_default(),
            token: text("token"),
            kind: text("integration").unwrap_or_default(),
            linked_at: gowa::seconds(r, "createdAt"),
        })
    })?;
    let mut redis = match get("CACHE_REDIS_URI").filter(|_| on("CACHE_REDIS_ENABLED")) {
        Some(uri) => Some(Redis::connect(uri).context("read the keys Evolution API keeps in Redis")?),
        None => None,
    };
    let prefix = get("CACHE_REDIS_PREFIX_KEY").unwrap_or("evolution-cache");
    let mut numbers = Vec::new();
    for Instance { id, name, token, kind, linked_at } in instances {
        if kind == "WHATSAPP-BUSINESS" {
            left.push(format!("{name}, which uses the Cloud API of Meta. Add it here with the token Meta gave you."));
            continue;
        }
        let mut others = match &mut redis {
            Some(redis) => redis.hash(&format!("{prefix}:instance:{id}"))?,
            None => stores.folder.as_deref().map(|folder| files(folder, &id)).transpose()?.unwrap_or_default(),
        };
        // With CACHE_REDIS_SAVE_INSTANCES the first part lies beside the other keys, and what the database has is old.
        let creds = match others.remove("creds") {
            Some(creds) => Some(creds),
            None => own
                .all("Session", "WHERE sessionId = ?1", &id, |r| r.get::<_, Option<String>>("creds"))?
                .pop()
                .flatten(),
        };
        let creds =
            creds.map(|creds| baileys::opened(&creds)).transpose().with_context(|| format!("the keys of {name}"))?;
        let Some(creds) = creds.filter(|creds| creds["me"]["id"].is_string()) else {
            left.push(format!("{name}, because no number is linked to it."));
            continue;
        };
        let (keys, business) = baileys::read(&creds, others).with_context(|| format!("the keys of {name}"))?;
        habits(own, &id, &name, &mut left)?;
        if own.all("Chatwoot", "WHERE instanceId = ?1", &id, |r| Ok(maybe::<bool>(r, "enabled")))?.contains(&Some(true))
        {
            left.push(format!("The inbox of Chatwoot for {name}. Connect it again in the settings of the device."));
        }
        numbers.push(Number {
            webhook: webhook(own, &id, &name, &mut left)?,
            proxy: proxy(own, &id)?,
            past: past(own, &id)?,
            id: name,
            keys,
            business,
            linked_at,
            token,
            ..Number::default()
        });
    }
    for (name, what) in
        [("RABBITMQ_ENABLED", "RabbitMQ"), ("SQS_ENABLED", "SQS"), ("NATS_ENABLED", "NATS"), ("KAFKA_ENABLED", "Kafka")]
    {
        if on(name) {
            left.push(format!("Events to {what}. Name its address in a webhook here."));
        }
    }
    let global = get("WEBHOOK_GLOBAL_URL").filter(|_| on("WEBHOOK_GLOBAL_ENABLED"));
    let settings = global.map(|url| ("WAVEPOST_WEBHOOK", url.to_owned())).into_iter().collect();
    Ok(Some(Old {
        name: "Evolution API",
        numbers,
        settings,
        left,
        newer: newer.into_iter().collect(),
        ..Old::default()
    }))
}

/// What the number did by itself.
fn habits(own: &Copy, id: &str, name: &str, left: &mut Vec<String>) -> Result<()> {
    let all = [
        ("rejectCall", "Declining calls"),
        ("readMessages", "Marking messages as read"),
        ("alwaysOnline", "Being always online"),
        ("groupsIgnore", "Ignoring groups"),
        ("readStatus", "Looking at status updates"),
    ];
    let found = own.all("Setting", "WHERE instanceId = ?1", id, |r| {
        Ok(all
            .iter()
            .filter(|(column, _)| maybe(r, column).unwrap_or(false))
            .map(|(_, what)| *what)
            .collect::<Vec<_>>())
    })?;
    left.extend(
        found
            .concat()
            .iter()
            .map(|what| format!("{what} by itself, for {name}. Turn it on in the settings of the device.")),
    );
    Ok(())
}

fn webhook(own: &Copy, id: &str, name: &str, left: &mut Vec<String>) -> Result<Option<Wish>> {
    let found = own.all("Webhook", "WHERE instanceId = ?1", id, |r| {
        let json = |column| maybe::<String>(r, column).and_then(|t| serde_json::from_str::<Value>(&t).ok());
        let on = |column| maybe::<bool>(r, column).unwrap_or_default();
        Ok((r.get::<_, String>("url")?, json("headers"), json("events"), on("enabled"), on("webhookBase64")))
    })?;
    let Some((url, headers, events, enabled, files)) = found.into_iter().find(|w| !w.0.trim().is_empty()) else {
        return Ok(None);
    };
    let events: Vec<String> = events.and_then(|e| serde_json::from_value(e).ok()).unwrap_or_default();
    let mut wish = evolution::webhook(EVENTS, url, &events, name, left);
    wish.paused |= !enabled;
    wish.embed_files_mb = if files { 50 } else { 0 };
    for (header, value) in headers.as_ref().and_then(Value::as_object).into_iter().flatten() {
        // It makes a token of its own for each event from this one, with a secret that never leaves here.
        if header == "jwt_key" {
            left.push(format!("The JWT that signs the webhook of {name}. Every event here is signed with a secret."));
        } else if let Some(value) = value.as_str() {
            wish.headers.insert(header.clone(), value.to_owned());
        }
    }
    Ok(Some(wish))
}

fn proxy(own: &Copy, id: &str) -> Result<Option<String>> {
    let found = own.all("Proxy", "WHERE instanceId = ?1", id, |r| {
        let part = |column| maybe::<String>(r, column).unwrap_or_default();
        let whole = json!({ "protocol": part("protocol"), "host": part("host"), "port": part("port"),
                            "username": part("username"), "password": part("password") });
        Ok(maybe::<bool>(r, "enabled").unwrap_or_default().then_some(whole))
    })?;
    Ok(found.into_iter().flatten().find_map(|whole| evolution::proxy(&whole)))
}

/// Its chats and the names of people.
fn past(own: &Copy, id: &str) -> Result<Past> {
    let chats = own.all("Chat", "WHERE instanceId = ?1", id, |r| {
        Ok(PastChat {
            id: r.get("remoteJid")?,
            name: maybe(r, "name"),
            last_at: gowa::seconds(r, "updatedAt"),
            unread: maybe(r, "unreadMessages").unwrap_or_default(),
            ..PastChat::default()
        })
    })?;
    let people = own.all("Contact", "WHERE instanceId = ?1 AND remoteJid NOT LIKE '%@g.us'", id, |r| {
        Ok(Known { id: r.get("remoteJid")?, own_name: maybe(r, "pushName"), ..Known::default() })
    })?;
    Ok(Past { chats, people, ..Past::default() })
}

/// The keys of one number in files, each with its name but without `.json`.
fn files(folder: &Path, id: &str) -> Result<HashMap<String, String>> {
    let places = [folder.join(id), folder.join("instances").join(id)];
    let Some(place) = places.iter().find(|place| place.is_dir()) else { return Ok(HashMap::new()) };
    let mut found = HashMap::new();
    for file in std::fs::read_dir(place).with_context(|| format!("read {}", place.display()))? {
        let path = file?.path();
        if let Some(name) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".json")) {
            let text = std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
            found.insert(name.to_owned(), text);
        }
    }
    Ok(found)
}

/// One open connection to Redis. It only asks for what one key holds.
struct Redis {
    link: BufReader<Box<dyn Link>>,
}

impl Redis {
    fn connect(uri: &str) -> Result<Self> {
        let url = reqwest::Url::parse(uri).context("write the address as redis://user:password@host:6379/0")?;
        let host = url.host_str().context("the address of Redis names no host")?.trim_matches(['[', ']']);
        let port = url.port().unwrap_or(6379);
        // Never with the password, because this text ends up on screens and in logs.
        let link = postgres::dial(host, port).with_context(|| format!("cannot reach Redis at {host}:{port}"))?;
        let link = if url.scheme() == "rediss" { postgres::wrapped(link, host, true, None)? } else { Box::new(link) };
        let mut redis = Self { link: BufReader::new(link) };
        let plain = |t: &str| percent_encoding::percent_decode_str(t).decode_utf8_lossy().into_owned();
        if let Some(password) = url.password().map(plain) {
            let user = plain(url.username());
            let words = if user.is_empty() { vec!["AUTH", &password] } else { vec!["AUTH", &user, &password] };
            redis.ask(&words).context("Redis did not let us in")?;
        }
        let database = url.path().trim_matches('/');
        if !matches!(database, "" | "0") {
            redis.ask(&["SELECT", database])?;
        }
        Ok(redis)
    }

    /// Every field of one hash.
    fn hash(&mut self, key: &str) -> Result<HashMap<String, String>> {
        let mut parts = self.ask(&["HGETALL", key])?.into_iter();
        let mut found = HashMap::new();
        while let (Some(name), Some(mut value)) = (parts.next(), parts.next()) {
            // It writes the JSON into a string of JSON.
            while let Ok(inner) = serde_json::from_str::<String>(&value) {
                value = inner;
            }
            found.insert(name, value);
        }
        Ok(found)
    }

    fn ask(&mut self, words: &[&str]) -> Result<Vec<String>> {
        let mut out = format!("*{}\r\n", words.len());
        words.iter().for_each(|word| out.push_str(&format!("${}\r\n{word}\r\n", word.len())));
        self.link.get_mut().write_all(out.as_bytes())?;
        self.link.get_mut().flush()?;
        match self.line()?.split_at_checked(1) {
            Some(("+" | ":", _)) => Ok(Vec::new()),
            Some(("-", why)) => bail!("Redis says: {why}"),
            Some(("*", count)) => {
                let count: usize = count.parse().context("Redis gave no list")?;
                (0..count).map(|_| self.text()).collect()
            }
            _ => bail!("this is not Redis"),
        }
    }

    fn line(&mut self) -> Result<String> {
        let mut line = String::new();
        // An answer without an end would fill the memory.
        self.link.by_ref().take(1 << 16).read_line(&mut line)?;
        line.strip_suffix("\r\n").map(Into::into).context("Redis hung up")
    }

    fn text(&mut self) -> Result<String> {
        let length =
            self.line()?.strip_prefix('$').and_then(|n| n.parse::<u64>().ok()).context("Redis gave no text")?;
        let mut text = Vec::new();
        self.link.by_ref().take(length + 2).read_to_end(&mut text)?;
        text.truncate(length as usize);
        String::from_utf8(text).context("Redis gave no text")
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use rusqlite::Connection;

    use super::*;
    use crate::moves::Temporary;

    const TABLES: &str = include_str!("../../tests/moves/evolution_api/tables.sql");
    const REDIS: &str = include_str!("../../tests/moves/evolution_api/redis.json");

    /// The made-up number as Evolution API keeps it: its keys in files, or in the Redis at this address.
    pub(crate) fn old(redis: Option<&str>) -> Old {
        changed(redis, "")
    }

    fn changed(redis: Option<&str>, change: &str) -> Old {
        let session = include_str!("../../tests/moves/evolution_api/session-row.json");
        let session: Value = serde_json::from_str(session).unwrap();
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(TABLES).unwrap();
        conn.execute_batch(change).unwrap();
        let row = [session["sessionId"].as_str(), session["creds"].as_str()];
        conn.execute("INSERT INTO Session (id, sessionId, creds) VALUES ('s1', ?1, ?2)", row).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let _folder = Temporary::new(dir.path()).unwrap();
        let copy = Copy { name: "the database".into(), server: true, busy: Vec::new(), conn, _folder };
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/moves/evolution_api");
        let stores = Stores { all: vec![copy], conversations: None, folder: Some(folder) };
        let env = redis.map(|uri| [("CACHE_REDIS_ENABLED", "true"), ("CACHE_REDIS_URI", uri)]);
        let env = env.into_iter().flatten().map(|(name, value)| (name.to_owned(), value.to_owned())).collect();
        read(&stores, &env).unwrap().unwrap()
    }

    /// A Redis that knows one key, and wants a password and its database first.
    pub(crate) fn redis() -> String {
        let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("redis://:pass%40word@{}/6", door.local_addr().unwrap());
        std::thread::spawn(move || {
            let kept: HashMap<String, String> = serde_json::from_str(REDIS).unwrap();
            let mut link = BufReader::new(door.accept().unwrap().0);
            let mut asked = Vec::new();
            loop {
                let line = |link: &mut BufReader<std::net::TcpStream>| {
                    let mut line = String::new();
                    link.read_line(&mut line).unwrap();
                    line.trim_end().to_owned()
                };
                let Ok(count) = line(&mut link).trim_start_matches('*').parse::<usize>() else { return };
                let words: Vec<String> = (0..count)
                    .map(|_| {
                        line(&mut link);
                        line(&mut link)
                    })
                    .collect();
                let bulk = |t: &String| format!("${}\r\n{t}\r\n", t.len());
                let answer = match words.join(" ").as_str() {
                    "HGETALL evolution-cache:instance:0b8f3c1e-5d2a-4c7e-9a41-6f2d8e7b1c90" => {
                        assert_eq!(asked, ["AUTH pass@word", "SELECT 6"]);
                        let all: String = kept.iter().map(|(name, value)| bulk(name) + &bulk(value)).collect();
                        format!("*{}\r\n{all}", kept.len() * 2)
                    }
                    other if other.starts_with("HGETALL") => "*0\r\n".into(),
                    other => {
                        asked.push(other.to_owned());
                        "+OK\r\n".into()
                    }
                };
                link.get_mut().write_all(answer.as_bytes()).unwrap();
            }
        });
        address
    }

    #[test]
    fn a_number_comes_with_everything_around_it() {
        let old = old(None);
        assert_eq!((old.name, old.numbers.len()), ("Evolution API", 1));
        let number = &old.numbers[0];
        assert_eq!((number.id.as_str(), number.phone()), ("harbour", "447700900001"));
        assert_eq!(number.token.as_deref(), Some("B6D711FCDE4D4FD5936544120E713976"));
        assert_eq!(number.proxy.as_deref(), Some("socks5://shop:p%40ss@proxy.example.com:1080"));
        assert_eq!(number.linked_at, Some(1_798_430_400));
        let webhook = number.webhook.as_ref().unwrap();
        assert_eq!(webhook.url, "https://shop.example.com/evolution");
        assert_eq!(webhook.events, ["message", "message.reaction", "device.*", "group.*"]);
        assert_eq!((webhook.paused, webhook.embed_files_mb), (false, 50));
        assert_eq!(
            webhook.headers.iter().collect::<Vec<_>>(),
            [(&"authorization".to_owned(), &"Bearer shop".to_owned())]
        );
        assert_eq!(number.past.chats.len(), 2);
        assert_eq!((number.past.chats[0].name.as_deref(), number.past.chats[0].unread), (Some("Ana"), 3));
        assert_eq!(number.past.people.len(), 1);
        for word in ["cloud", "empty", "PRESENCE_UPDATE", "Declining calls", "Chatwoot", "JWT"] {
            assert!(old.left.iter().any(|l| l.contains(word)), "{word} is not in {:?}", old.left);
        }
    }

    #[test]
    fn tables_newer_than_the_tested_ones_are_a_doubt() {
        assert_eq!(old(None).newer, Vec::<String>::new());
        let old = changed(None, "INSERT INTO _prisma_migrations VALUES ('20270101000000_new_keys')");
        assert!(old.doubts()[0].contains("20270101000000"), "{:?}", old.doubts());
    }

    #[test]
    fn a_database_or_a_service_we_cannot_read_is_named() {
        let env = |name: &str, value: &str| {
            let own = [("DATABASE_CONNECTION_URI", "mysql://a@b/c"), ("AUTHENTICATION_API_KEY", "x"), (name, value)];
            own.map(|(name, value)| (name.to_owned(), value.to_owned())).into()
        };
        let none = Stores { all: Vec::new(), conversations: None, folder: None };
        let said = read(&none, &env("DATABASE_PROVIDER", "mysql")).err().unwrap().to_string();
        assert!(said.contains("MySQL"), "{said}");
        assert!(read(&none, &env("DATABASE_PROVIDER", "postgresql")).unwrap().is_none());
    }
}
