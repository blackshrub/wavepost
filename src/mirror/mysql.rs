//! The same copy in MySQL and MariaDB, with a small client of its own: it logs in, asks, and reads short answers.

use std::borrow::Cow;
use std::fmt;
use std::io::{BufReader, Read, Write};
use std::net::TcpStream;

use anyhow::{Context, Result, bail, ensure};
use aws_lc_rs::digest::{SHA1_FOR_LEGACY_USE_ONLY, digest};
use aws_lc_rs::rsa::{OAEP_SHA1_MGF1SHA1, OaepPublicEncryptingKey, PublicEncryptingKey};
use percent_encoding::percent_decode_str;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio_rustls::rustls::pki_types::SubjectPublicKeyInfoDer;
use tokio_rustls::rustls::pki_types::pem::PemObject;

use super::{Changes, Json, Kind, OWN, Short, State, TABLES, Table, Text, Time, Whole, Yes, state};
use crate::moves::postgres::{Link, dial, wrapped};

/// Every server takes a statement of this size, whatever its `max_allowed_packet`.
const PIECE: usize = 512 << 10;
/// Letters in a `varchar`. Three of them still fit into one key.
const LONGEST: usize = 255;
/// MariaDB reads JSON 32 levels deep, and MySQL 100.
const DEEPEST: usize = 30;
/// A packet of this size says that another one follows.
const FULL: usize = 0xff_ffff;

/// Where a database is and who may open it.
#[derive(Clone, PartialEq)]
pub struct Address {
    host: String,
    port: u16,
    user: String,
    password: String,
    database: String,
    tls: Tls,
    /// A file with the certificates to trust, in place of the ones of the system.
    roots: Option<String>,
}

/// How much the connection is protected, with the names MySQL gives it.
#[derive(Clone, Copy, PartialEq)]
enum Tls {
    Disabled,
    Preferred,
    Required,
    Verify,
}

/// Never with the password, because this text ends up on screens and in logs.
impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "mysql://{}@{}:{}/{}", self.user, self.host, self.port, self.database)
    }
}

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self}")
    }
}

impl Address {
    /// Reads `mysql://user:password@host:port/database`.
    pub fn parse(text: &str) -> Result<Self> {
        let wrong = "write the address as mysql://user:password@host:3306/database";
        let rest = text.strip_prefix("mysql://").or_else(|| text.strip_prefix("mariadb://")).context(wrong)?;
        let (rest, query) = rest.split_once('?').unwrap_or((rest, ""));
        // The last one, because people forget to encode an @ in a password.
        let (who, place) = rest.rsplit_once('@').context(wrong)?;
        let (user, password) = who.split_once(':').unwrap_or((who, ""));
        let (host, database) = place.split_once('/').context(wrong)?;
        let (host, port) = match host.rsplit_once(':').filter(|(_, port)| !port.ends_with(']')) {
            Some((host, port)) => (host, port.parse().context(wrong)?),
            None => (host, 3306),
        };
        let plain = |t: &str| percent_decode_str(t).decode_utf8().map(Cow::into_owned).context(wrong);
        let mut address = Self {
            host: plain(host.trim_matches(['[', ']']))?,
            port,
            user: plain(user)?,
            password: plain(password)?,
            database: plain(database)?,
            tls: Tls::Preferred,
            roots: None,
        };
        ensure!(![&address.host, &address.user, &address.database].iter().any(|t| t.is_empty()), wrong);
        for (name, value) in serde_urlencoded::from_str::<Vec<(String, String)>>(query).context(wrong)? {
            match name.to_lowercase().replace('_', "-").as_str() {
                "ssl-mode" | "sslmode" => {
                    address.tls = match value.to_uppercase().replace('-', "_").as_str() {
                        "DISABLED" => Tls::Disabled,
                        "PREFERRED" => Tls::Preferred,
                        "REQUIRED" => Tls::Required,
                        "VERIFY_CA" | "VERIFY_IDENTITY" => Tls::Verify,
                        // A typing error may not leave the connection open to others.
                        _ => bail!("ssl-mode is DISABLED, PREFERRED, REQUIRED or VERIFY_IDENTITY, not {value:?}"),
                    }
                }
                "ssl-ca" => address.roots = Some(value),
                _ => {}
            }
        }
        Ok(address)
    }

    /// Opens a connection, makes what is missing there, and says how far the copy is. None when it has to begin.
    /// With `keep` off nothing stays: a table cannot be taken back here, so another one shows that it can be made.
    pub(super) fn enter(&self, gateway: Option<&str>, keep: bool) -> Result<(Server, Option<(String, i64)>)> {
        let mut server = Server::connect(self)?;
        let there = server.list("SELECT table_name FROM information_schema.tables WHERE table_schema = database()")?;
        let has = |name: &str| there.iter().any(|t| t == name);
        let ours = has(OWN);
        if let Some(table) = TABLES.iter().find(|t| !ours && has(t.name)) {
            bail!(
                "the database {} already has a table {} of something else. Name another database in WAVEPOST_MYSQL",
                self.database,
                table.name
            );
        }
        let whole = ours && TABLES.iter().all(|t| has(t.name));
        if !whole && keep {
            let maria = server.list("SELECT version()")?.concat().to_lowercase().contains("mariadb");
            // First, because it says that the others are ours when this stops halfway.
            server.list(&format!(
                "CREATE TABLE IF NOT EXISTS {OWN} (`gateway` varchar(255) NOT NULL PRIMARY KEY,
                 `run` varchar(255) NOT NULL, `upto` bigint NOT NULL, `copied_at` datetime) {}",
                end(maria)
            ))?;
            for table in TABLES {
                server.list(&made(table, maria))?;
            }
        } else if !whole {
            let name = format!("wavepost_try_{}", uuid::Uuid::new_v4().simple());
            server.list(&format!("CREATE TABLE {name} (one int PRIMARY KEY)"))?;
            server.list(&format!("DROP TABLE {name}"))?;
        }
        if !ours && !keep {
            return Ok((server, None));
        }
        let lines = server.list(&format!("SELECT concat_ws(' ', `gateway`, `upto`, `run`) FROM {OWN}"))?;
        let known = state(lines, gateway, ("database", &self.database), "WAVEPOST_MYSQL")?;
        Ok((server, known.filter(|_| whole)))
    }
}

/// Empties the copy. Until the last statement the other side knows whose it is, and that it is not whole.
pub(super) fn begin(gateway: &str, run: &str, upto: i64) -> Vec<String> {
    let mut all = vec![
        "START TRANSACTION".into(),
        format!("DELETE FROM {OWN}"),
        format!("INSERT INTO {OWN} (`gateway`, `run`, `upto`) VALUES ({}, '', 0)", quoted(gateway)),
        "COMMIT".into(),
    ];
    all.extend(TABLES.iter().map(|t| format!("TRUNCATE TABLE `{}`", t.name)));
    all.push(format!("UPDATE {OWN} SET `run` = {}, `upto` = {upto}", quoted(run)));
    all
}

pub(super) fn trip(changes: Changes, last: i64) -> Vec<String> {
    let mut all = vec!["START TRANSACTION".to_owned()];
    for (n, (gone, here)) in changes {
        all.extend(removal(&TABLES[n], &gone));
        all.extend(arrival(&TABLES[n], &here));
    }
    all.push(format!("UPDATE {OWN} SET `upto` = {last}, `copied_at` = utc_timestamp()"));
    all.push("COMMIT".into());
    all
}

const fn there(kind: Kind, maria: bool) -> &'static str {
    match kind {
        Text => "longtext",
        Short | State => "varchar(255)",
        Whole => "bigint",
        Yes => "boolean",
        // Not `timestamp`, which ends in 2038.
        Time => "datetime",
        Json if maria => "longtext",
        Json => "json",
    }
}

fn names(columns: &[(&str, &str, Kind)]) -> String {
    columns.iter().map(|c| format!("`{}`", c.0)).collect::<Vec<_>>().join(", ")
}

fn made(table: &Table, maria: bool) -> String {
    let column = |(n, c): (usize, &(&str, &str, Kind))| {
        let null = if n < table.key { " NOT NULL" } else { "" };
        // What MariaDB calls JSON is this too, but with a collation of its own, and it joins no two texts that differ there.
        let valid = if maria && c.2 == Json { format!(" CHECK (json_valid(`{}`))", c.0) } else { String::new() };
        format!("`{}` {}{null}{valid}", c.0, there(c.2, maria))
    };
    let indexes = table.indexes.iter().enumerate();
    let indexes = indexes.map(|(n, index)| format!("KEY `{}_wavepost_{n}` ({index})", table.name));
    let key = format!("PRIMARY KEY ({})", names(&table.columns[..table.key]));
    let parts: Vec<_> = table.columns.iter().enumerate().map(column).chain([key]).chain(indexes).collect();
    format!("CREATE TABLE IF NOT EXISTS `{}` ({}) {}", table.name, parts.join(", "), end(maria))
}

/// A message and its answer meet by their names, so these are compared to the letter, also a space at the end.
fn end(maria: bool) -> String {
    let collation = if maria { "utf8mb4_nopad_bin" } else { "utf8mb4_0900_bin" };
    format!("ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE={collation}")
}

fn removal(table: &Table, rows: &[Value]) -> Vec<String> {
    let one = |row: &Value| {
        let same = table.columns[..table.key].iter().map(|c| format!("`{}` = {}", c.0, literal(c.2, &row[c.0])));
        format!("({})", same.collect::<Vec<_>>().join(" AND "))
    };
    pieces(rows.iter().map(one), " OR ", &format!("DELETE FROM `{}` WHERE ", table.name), "")
}

fn arrival(table: &Table, rows: &[Value]) -> Vec<String> {
    let one = |row: &Value| {
        let values = table.columns.iter().map(|c| literal(c.2, &row[c.0]));
        format!("({})", values.collect::<Vec<_>>().join(", "))
    };
    // Both servers know this form. The newer one of MySQL is an error in MariaDB.
    let set: Vec<_> = table.columns[table.key..].iter().map(|c| format!("`{0}` = VALUES(`{0}`)", c.0)).collect();
    let head = format!("INSERT INTO `{}` ({}) VALUES ", table.name, names(table.columns));
    pieces(rows.iter().map(one), ", ", &head, &format!(" ON DUPLICATE KEY UPDATE {}", set.join(", ")))
}

/// Several statements in place of one that is too long.
fn pieces(rows: impl Iterator<Item = String>, between: &str, head: &str, tail: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for row in rows {
        match all.last_mut() {
            Some(last) if last.len() + row.len() < PIECE => last.extend([between, &row]),
            _ => all.push(format!("{head}{row}")),
        }
    }
    all.iter_mut().for_each(|sql| sql.push_str(tail));
    all
}

fn literal(kind: Kind, value: &Value) -> String {
    match (kind, value) {
        (_, Value::Null) => "NULL".into(),
        // One value the server refuses would hold up everything behind it, so JSON that is too deep goes as a text.
        (Json, value) if depth(value) > DEEPEST => quoted(&Value::from(value.to_string()).to_string()),
        (Json, value) => quoted(&value.to_string()),
        (Time, Value::String(time)) if time == "infinity" => "'9999-12-31 23:59:59'".into(),
        (Time, Value::String(time)) => quoted(&time.trim_end_matches('Z').replace('T', " ")),
        (Short, Value::String(text)) => quoted(&short(text)),
        (_, Value::String(text)) => quoted(text),
        (_, other) => other.to_string(),
    }
}

fn depth(value: &Value) -> usize {
    match value {
        Value::Array(all) => 1 + all.iter().map(depth).max().unwrap_or(0),
        Value::Object(all) => 1 + all.values().map(depth).max().unwrap_or(0),
        _ => 0,
    }
}

/// The id of a message is up to its sender. One that does not fit gets a shorter name, the same in every table.
fn short(text: &str) -> Cow<'_, str> {
    if text.chars().count() <= LONGEST {
        return text.into();
    }
    let start: String = text.chars().take(LONGEST - 65).collect();
    format!("{start}-{}", hex::encode(Sha256::digest(text))).into()
}

/// A text inside a statement. `connect` sees to it that the backslash means the same everywhere.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\\', "\\\\").replace('\'', "''"))
}

/// One open connection.
pub(super) struct Server {
    link: BufReader<Box<dyn Link>>,
    /// The number of the next packet.
    turn: u8,
    body: Vec<u8>,
}

impl Server {
    pub fn connect(address: &Address) -> Result<Self> {
        let open = || -> Result<_> {
            let link = dial(&address.host, address.port)?;
            Ok((link.try_clone()?, link))
        };
        let (first, link) = open().with_context(|| format!("cannot reach {address}"))?;
        let mut server = Self { link: BufReader::new(Box::new(first)), turn: 0, body: Vec::new() };
        server.enter(address, link).with_context(|| format!("{address} did not let us in"))?;
        for sql in [
            "SET NAMES utf8mb4",
            // An hour without a change is no reason to hang up, and a table that a report holds is one to try later.
            "SET SESSION autocommit = 1, wait_timeout = 2147483, lock_wait_timeout = 60",
            "SET SESSION sql_mode = 'STRICT_ALL_TABLES'",
        ] {
            server.list(sql)?;
        }
        Ok(server)
    }

    fn enter(&mut self, address: &Address, link: TcpStream) -> Result<()> {
        let early = "a greeting that ends early";
        self.next()?;
        let greeting = std::mem::take(&mut self.body);
        ensure!(greeting.first() == Some(&10), "it does not speak like MySQL");
        let version = greeting.iter().position(|b| *b == 0).context(early)?;
        // Our number, 8 bytes of salt, a zero, what it can, its letters, its state, what else it can, and 11 for later.
        let (facts, rest) = greeting[version + 1..].split_first_chunk::<31>().context(early)?;
        let can = u32::from_le_bytes([facts[13], facts[14], facts[18], facts[19]]);
        let mut salt = [&facts[4..12], rest.get(..12).context(early)?].concat();
        let mut login = text(rest.get(13..).unwrap_or_default());
        if !["mysql_native_password", "caching_sha2_password"].contains(&login.as_str()) {
            // It says next which one it wants for this user.
            login = "mysql_native_password".into();
        }

        const TLS: u32 = 0x800;
        // A long password, long flags, a database, the protocol of today, transactions, a salted login, and its name.
        let mut want: u32 = 0x1 | 0x4 | 0x8 | 0x200 | 0x2000 | 0x8000 | 0x8_0000;
        let safe = address.tls != Tls::Disabled && can & TLS != 0;
        ensure!(
            safe || matches!(address.tls, Tls::Disabled | Tls::Preferred),
            "it has no TLS, and the address asks for it"
        );
        if safe {
            want |= TLS;
        }
        // 45 is utf8mb4.
        let mut hello = [&want.to_le_bytes()[..], &0x4000_0000_u32.to_le_bytes(), &[45], &[0; 23]].concat();
        if safe {
            self.send(&hello)?;
            let verify = address.tls == Tls::Verify;
            self.link = BufReader::new(wrapped(link, &address.host, verify, address.roots.as_deref())?);
        }
        let proof = answer(&login, &address.password, &salt)?;
        hello.extend([address.user.as_bytes(), &[0, proof.len() as u8], &proof].concat());
        hello.extend([address.database.as_bytes(), b"\0", login.as_bytes(), b"\0"].concat());
        self.send(&hello)?;
        loop {
            self.next()?;
            match self.body.split_first() {
                Some((0, _)) => return Ok(()),
                // Another login than the usual one of this server.
                Some((0xfe, more)) if !more.is_empty() => {
                    let login = text(more);
                    salt = more.get(login.len() + 1..).unwrap_or_default().iter().copied().take(20).collect();
                    self.send(&answer(&login, &address.password, &salt)?)?;
                }
                // It still knew the password.
                Some((1, [3])) => {}
                Some((1, [4])) => self.password(&address.password, &salt, safe)?,
                _ => bail!("it asks for a login we do not know"),
            }
        }
    }

    /// Gives the password itself, which a server asks for the first time. Without TLS only its own key opens it.
    fn password(&mut self, password: &str, salt: &[u8], safe: bool) -> Result<()> {
        let mut secret = [password.as_bytes(), b"\0"].concat();
        if !safe {
            self.send(&[2])?;
            self.next()?;
            let key = self.body.strip_prefix(&[1]).context("it asks for a password and has no key to seal it")?;
            let key = SubjectPublicKeyInfoDer::from_pem_slice(key).context("its key cannot be read")?;
            let key = PublicEncryptingKey::from_der(&key).context("its key cannot be read")?;
            let key = OaepPublicEncryptingKey::new(key).context("its key cannot be used")?;
            secret.iter_mut().zip(salt.iter().cycle()).for_each(|(b, s)| *b ^= s);
            let mut room = vec![0; key.ciphertext_size()];
            let sealed = key.encrypt(&OAEP_SHA1_MGF1SHA1, &secret, &mut room, None);
            secret = sealed.context("the password does not fit its key")?.to_vec();
        }
        self.send(&secret)
    }

    fn send(&mut self, body: &[u8]) -> Result<()> {
        let mut out = Vec::with_capacity(body.len() + 8);
        // One more than it fills, because a full packet at the end needs an empty one behind it.
        for n in 0..=body.len() / FULL {
            let part = &body[n * FULL..body.len().min((n + 1) * FULL)];
            out.extend(&(part.len() as u32).to_le_bytes()[..3]);
            out.push(self.turn);
            out.extend(part);
            self.turn = self.turn.wrapping_add(1);
        }
        self.link.get_mut().write_all(&out)?;
        Ok(self.link.get_mut().flush()?)
    }

    /// Reads one message into `body`. An error of the server becomes ours.
    fn next(&mut self) -> Result<()> {
        self.body.clear();
        loop {
            let mut head = [0; 4];
            self.link.read_exact(&mut head).context("it closed the connection")?;
            let length = u32::from_le_bytes([head[0], head[1], head[2], 0]) as usize;
            self.turn = head[3].wrapping_add(1);
            let read = (&mut self.link).take(length as u64).read_to_end(&mut self.body)?;
            ensure!(read == length, "it closed the connection");
            if length < FULL {
                break;
            }
        }
        if let Some((0xff, error)) = self.body.split_first() {
            // Its number, then mostly # and five letters for its kind.
            let error = error.get(2..).unwrap_or_default();
            let error = if error.first() == Some(&b'#') { error.get(6..).unwrap_or_default() } else { error };
            bail!("{}", String::from_utf8_lossy(error));
        }
        Ok(())
    }

    /// Asks one question. The first column of every row, as text.
    pub fn list(&mut self, sql: &str) -> Result<Vec<String>> {
        self.turn = 0;
        self.send(&[b"\x03", sql.as_bytes()].concat())?;
        self.next()?;
        let columns = match self.body.first() {
            Some(0) => return Ok(Vec::new()),
            // 251 asks for a file of ours.
            Some(n @ 1..=250) => *n,
            _ => bail!("an answer we cannot read"),
        };
        // What it says about each column, and a mark behind them.
        for _ in 0..=columns {
            self.next()?;
        }
        let mut all = Vec::new();
        loop {
            self.next()?;
            let value = match self.body[..] {
                [0xfe, ..] if self.body.len() < 9 => return Ok(all),
                [0xfb, ..] => continue,
                [0xfc, a, b, ref rest @ ..] => rest.get(..u16::from_le_bytes([a, b]).into()),
                [n @ 0..=250, ref rest @ ..] => rest.get(..n.into()),
                _ => None,
            };
            all.push(String::from_utf8(value.context("a row we cannot read")?.to_vec())?);
        }
    }
}

/// The text before the next zero.
fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes.split(|b| *b == 0).next().unwrap_or_default()).into_owned()
}

/// Shows that we know the password without sending it.
fn answer(login: &str, password: &str, salt: &[u8]) -> Result<Vec<u8>> {
    let both = |a: &[u8], b: &[u8]| -> Vec<u8> { a.iter().zip(b).map(|(a, b)| a ^ b).collect() };
    match login {
        "mysql_native_password" | "caching_sha2_password" if password.is_empty() => Ok(Vec::new()),
        "mysql_native_password" => {
            let sha = |of: &[u8]| digest(&SHA1_FOR_LEGACY_USE_ONLY, of);
            let once = sha(password.as_bytes());
            let twice = sha(once.as_ref());
            Ok(both(once.as_ref(), sha(&[salt, twice.as_ref()].concat()).as_ref()))
        }
        "caching_sha2_password" => {
            let sha = |of: &[u8]| -> [u8; 32] { Sha256::digest(of).into() };
            let once = sha(password.as_bytes());
            let twice = sha(&once);
            Ok(both(&once, &sha(&[&twice[..], salt].concat())))
        }
        other => bail!(
            "it asks for the login {other}, which we do not know. Make a user with caching_sha2_password or \
             mysql_native_password"
        ),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn addresses_as_people_write_them() {
        let read = |text: &str| Address::parse(text);
        let full = read("mysql://wa%40x:p%2Fss:w@rd@db.example.com:3307/copy?ssl-mode=verify_identity").unwrap();
        assert_eq!(full.to_string(), "mysql://wa@x@db.example.com:3307/copy", "and never the password");
        assert!(full.password == "p/ss:w@rd" && full.tls == Tls::Verify);
        let short = read("mariadb://wa@[::1]/copy").unwrap();
        assert!(short.host == "::1" && short.port == 3306 && short.tls == Tls::Preferred);
        for wrong in ["postgres://a@b/c", "mysql://a@b", "mysql://a@b/", "mysql://b/c", "mysql://a@b:x/c"] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
        assert!(read("mysql://a@b/c?ssl-mode=VERIFY_IDENTTIY").unwrap_err().to_string().contains("ssl-mode is"));
    }

    #[test]
    fn the_password_stays_here() {
        let salt: Vec<u8> = (1..=20).collect();
        let shown = |login: &str| hex::encode(answer(login, "made-up", &salt).unwrap());
        assert_eq!(shown("mysql_native_password"), "ecc055a4c9de5b74c8ca2d3322c8d61f19e2c016");
        assert_eq!(shown("caching_sha2_password"), "e167adf6189627ced1fb65d8d3a3cf4d9d58d20de29eb7aaade89e941ff95856");
        assert!(answer("caching_sha2_password", "", &salt).unwrap().is_empty());
        assert!(answer("client_ed25519", "x", &salt).is_err());
    }

    #[test]
    fn values_the_server_takes() {
        assert_eq!(literal(Text, &json!("it's \\")), r"'it''s \\'");
        assert_eq!(literal(Json, &json!({ "a": "\"'" })), r#"'{"a":"\\"''"}'"#);
        assert_eq!(literal(Time, &json!("2023-11-14T22:13:20Z")), "'2023-11-14 22:13:20'");
        assert_eq!(literal(Time, &json!("infinity")), "'9999-12-31 23:59:59'");
        assert_eq!([literal(Yes, &json!(true)), literal(Whole, &json!(7))], ["true", "7"]);
        assert_eq!(literal(Short, &Value::Null), "NULL");
        let long = "é".repeat(300);
        assert_eq!(short(&long).chars().count(), LONGEST);
        assert_ne!(short(&long), short(&"é".repeat(301)));
        let deep = (0..40).fold(json!(1), |inside, _| json!([inside]));
        assert!(literal(Json, &deep).starts_with("'\"[["));
    }

    #[test]
    fn json_in_mariadb_has_the_collation_of_the_other_texts() {
        let votes = TABLES.iter().find(|t| t.name == "votes").unwrap();
        assert!(
            made(votes, false).contains("`voter` varchar(255) NOT NULL, `options` json, `at` datetime, PRIMARY KEY")
        );
        assert!(made(votes, true).contains("`options` longtext CHECK (json_valid(`options`)), `at` datetime, "));
        assert!(made(votes, true).ends_with("COLLATE=utf8mb4_nopad_bin"));
    }

    #[test]
    fn a_long_trip_is_cut_between_rows() {
        let row = |n: i64| json!({ "device_id": "d", "id": n.to_string(), "name": "x".repeat(200 << 10) });
        let chats = TABLES.iter().find(|t| t.name == "chats").unwrap();
        let all = arrival(chats, &[row(1), row(2), row(3)]);
        assert_eq!(all.len(), 2);
        assert!(
            all.iter()
                .all(|sql| sql.starts_with("INSERT INTO `chats` (`device_id`, `id`, ") && sql.len() < PIECE + 1000)
        );
        assert!(all.iter().all(|sql| sql.contains(" ON DUPLICATE KEY UPDATE `name` = VALUES(`name`), ")));
        assert!(arrival(chats, &[]).is_empty());
        let gone = removal(chats, &[json!({ "device_id": "d", "id": "a" }), json!({ "device_id": "d", "id": "b" })]);
        assert_eq!(
            gone,
            ["DELETE FROM `chats` WHERE (`device_id` = 'd' AND `id` = 'a') OR (`device_id` = 'd' AND `id` = 'b')"]
        );
    }
}
