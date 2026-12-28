//! With `WAVEPOST_SEAL_KEY`, the secrets that WavePost keeps stand sealed in the database: the keys of webhooks, the tokens of
//! Chatwoot and Meta, passwords of proxies and so on. SQL does it with `seal(text)` and `unseal(text)`. Without the
//! setting both give the text back as it is.

use std::sync::Arc;

use anyhow::{Context, Result, bail, ensure};
use aws_lc_rs::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, OptionalExtension};

/// Stands in front of every sealed text. The number is for a later way of sealing.
const MARK: &str = "sealed:1:";
/// Every start pays for this once: 32 MB and less than a tenth of a second.
const WORK: u8 = 15;
const SHORTEST: usize = 12;

/// Every table and column with a secret. A new one belongs in this list, and its SQL needs the two functions.
pub(crate) const PLACES: &[(&str, &str)] = &[
    ("bots", "config"),
    ("chatwoot", "config"),
    ("cloud_accounts", "config"),
    ("cloud_accounts", "verify_token"),
    ("cloud_flows", "key"),
    ("cloud_flows", "secret"),
    // The address of a queue has its password in it.
    ("deliveries", "url"),
    ("device_buckets", "config"),
    ("devices", "proxy"),
    ("incoming", "wish"),
    ("incoming_calls", "call"),
    ("instances", "token"),
    ("plugin_kept", "value"),
    ("plugins", "settings"),
    ("proxies", "address"),
    ("relays", "config"),
    // The answer to `relay.connect` and to a new incoming webhook has a secret in it.
    ("repeats", "answer"),
    ("secrets", "value"),
    ("webhooks", "config"),
];

pub(crate) fn sealed(table: &str, column: &str) -> bool {
    PLACES.contains(&(table, column))
}

/// What the two functions work with. Without a key they change nothing.
#[derive(Clone, Default)]
pub(crate) struct Seal(Option<Arc<LessSafeKey>>);

impl Seal {
    fn new(password: &str, salt: &str) -> Self {
        let how = scrypt::Params::new(WORK, 8, 1).expect("a possible work factor");
        let mut key = [0; 32];
        scrypt::scrypt(password.as_bytes(), salt.as_bytes(), &how, &mut key).expect("32 bytes is a possible length");
        let key = UnboundKey::new(&CHACHA20_POLY1305, &key).expect("32 bytes is a key");
        Self(Some(Arc::new(LessSafeKey::new(key))))
    }

    fn close(&self, text: String) -> String {
        let Some(key) = &self.0 else { return text };
        let mut nonce = [0; NONCE_LEN];
        aws_lc_rs::rand::fill(&mut nonce).expect("the system has random numbers");
        let mut bytes = text.into_bytes();
        key.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::empty(), &mut bytes)
            .expect("a short text can be sealed");
        format!("{MARK}{}", STANDARD_NO_PAD.encode([&nonce[..], &bytes[..]].concat()))
    }

    /// A text that was never sealed comes back as it is, so rows of before go on working.
    fn open(&self, text: String) -> Result<String, &'static str> {
        const WRONG: &str = "this secret was sealed with another WAVEPOST_SEAL_KEY";
        let Some(sealed) = text.strip_prefix(MARK) else { return Ok(text) };
        let key = self.0.as_ref().ok_or("this secret is sealed, and WAVEPOST_SEAL_KEY is not set")?;
        let mut bytes = STANDARD_NO_PAD.decode(sealed).map_err(|_| WRONG)?;
        let (nonce, rest) = bytes.split_at_mut_checked(NONCE_LEN).ok_or(WRONG)?;
        let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| WRONG)?;
        let open = key.open_in_place(nonce, Aad::empty(), rest).map_err(|_| WRONG)?;
        String::from_utf8(open.to_vec()).map_err(|_| WRONG)
    }

    /// The seal that a database has already, or none.
    pub fn of(c: &Connection, password: Option<&str>) -> Result<Self> {
        let sql = "SELECT value FROM secrets WHERE name = 'seal'";
        let Some(kept) = c.query_row(sql, [], |r| r.get::<_, String>(0)).optional()? else {
            return Ok(Self::default());
        };
        let Some(password) = password else {
            bail!("The secrets in this database are sealed. Set WAVEPOST_SEAL_KEY to the key they were sealed with.");
        };
        let (salt, proof) = kept.split_once(' ').context("the seal of this database is damaged")?;
        let seal = Self::new(password, salt);
        ensure!(
            seal.open(proof.to_owned()).is_ok(),
            "WAVEPOST_SEAL_KEY is not the key that the secrets in this database were sealed with. Set it to that one."
        );
        Ok(seal)
    }

    /// Gives the writer its two functions and seals what still stands readable, in the transaction that is open.
    pub fn begin(c: &Connection, password: Option<&str>) -> Result<Self> {
        let mut first = false;
        if let Some(password) = password {
            ensure!(
                password.chars().count() >= SHORTEST,
                "WAVEPOST_SEAL_KEY needs {SHORTEST} characters or more. `openssl rand -hex 32` makes a good one."
            );
            first = !c.prepare("SELECT 1 FROM secrets WHERE name = 'seal'")?.exists([])?;
            if first {
                let salt = uuid::Uuid::new_v4().simple().to_string();
                let proof = Self::new(password, &salt).close(crate::former::PROOF.into());
                c.execute("INSERT INTO secrets (name, value) VALUES ('seal', ?1)", [format!("{salt} {proof}")])?;
            }
        }
        let seal = Self::of(c, password)?;
        seal.teach(c)?;
        if seal.0.is_some() {
            let mut found = 0;
            // The log of deliveries is long, and going through it at every start would only find sealed ones.
            for (table, column) in PLACES.iter().filter(|(table, _)| first || *table != "deliveries") {
                // The two rows of the seal itself stay readable.
                let but = if *table == "secrets" { " AND name NOT IN ('seal', 'seal_rest')" } else { "" };
                let readable = format!("{column} NOT LIKE '{MARK}%'{but}");
                found += c.execute(&format!("UPDATE {table} SET {column} = seal({column}) WHERE {readable}"), [])?;
            }
            if found > 0 {
                c.execute("INSERT OR IGNORE INTO secrets (name, value) VALUES ('seal_rest', '')", [])?;
            }
        }
        Ok(seal)
    }

    pub fn teach(&self, c: &Connection) -> rusqlite::Result<()> {
        let (close, open) = (self.clone(), self.clone());
        c.create_scalar_function("seal", 1, FunctionFlags::SQLITE_UTF8, move |x| {
            Ok(x.get::<Option<String>>(0)?.map(|text| close.close(text)))
        })?;
        let same = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC;
        c.create_scalar_function("unseal", 1, same, move |x| {
            let text = x.get::<Option<String>>(0)?.map(|text| open.open(text)).transpose();
            text.map_err(|why| rusqlite::Error::UserFunctionError(why.into()))
        })
    }
}

/// A row that was sealed leaves its old text behind in free places of the file. Writing the file anew takes that away.
/// It happens once, after the first start with a key, and again at the next start when it could not end.
pub(crate) fn clean(c: &Connection) -> rusqlite::Result<()> {
    if c.prepare("SELECT 1 FROM secrets WHERE name = 'seal_rest'")?.exists([])? {
        tracing::info!("the secrets are sealed, and the database is written anew once so that no readable one stays");
        c.execute_batch("VACUUM; DELETE FROM secrets WHERE name = 'seal_rest'")?;
        c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    }
    Ok(())
}
