//! A second server that takes over. All of them know one bucket. The one that holds the lease there runs and sends what
//! changed, sealed. The others wait without a port, and the first to see the lease end goes on with the copy.
//!
//! No clock is compared with another. Who waits measures how long the lease stayed the same. Who holds it counts from the
//! moment before it asked for more time, and gives up after two thirds of it.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use futures_util::{StreamExt, TryStreamExt, stream};
use rusqlite::{Connection, OpenFlags};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use crate::backup::{self, DATABASE, SESSIONS, Scratch};
use crate::bucket::{Only, Place, Remote, hash_of};
use crate::cluster;
use crate::core::now;
use crate::former;
use crate::sealed::{Opened, Sealer, WORK};
use crate::settings::{self, env};
use crate::store::PASSING;

const LEASE: &str = "takeover/lease.json";
const KEY: &str = "takeover/key";
const COPY: &str = "takeover/copy";
/// Parts of a copy that came before this machine may use it.
const PARTS_AHEAD: &str = "ahead";
/// Says in the folder which holding of the lease it was filled in.
const MARK: &str = "takeover.json";
/// The key in the bucket is random and long, so guessing it needs no slowing down.
const LIGHT: u8 = 10;
/// More parts than this become one, so a takeover does not fetch hundreds of them.
const PARTS: usize = 50;
/// A larger file in the folder is not one of the settings and keys.
const SMALL: u64 = 1 << 20;

/// The only thing in the bucket that anybody can read.
#[derive(Debug, Serialize, Deserialize)]
struct Lease {
    holder: String,
    /// Counts how often the lease changed hands.
    term: u64,
    lasts_ms: u64,
    /// For people. No server decides by it.
    until: String,
    free: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Copy {
    term: u64,
    made_at: i64,
    /// Made by a server that had stopped already, so nothing happened after it.
    complete: bool,
    databases: BTreeMap<String, Pages>,
    small: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Pages {
    size: usize,
    count: usize,
    /// The first one has every page, the others what changed after it.
    parts: Vec<String>,
}

#[derive(Default, Serialize, Deserialize)]
struct Mark {
    term: u64,
}

type Hash = [u8; 16];

/// What the bucket has of one database.
struct Sent {
    watch: Connection,
    version: i64,
    base: Vec<Hash>,
    last: Vec<Hash>,
    next: Instant,
}

#[derive(Default)]
struct Sender {
    copy: Copy,
    tag: Option<String>,
    sent: BTreeMap<&'static str, Sent>,
    small: String,
}

pub struct Stand {
    remote: Remote,
    data: PathBuf,
    password: String,
    key: tokio::sync::OnceCell<String>,
    holder: String,
    lasts: Duration,
    /// Ends everything at once, because another server may start.
    stop: fn(),
    /// The term and the ETag of the lease while this server has it.
    held: tokio::sync::Mutex<Option<(u64, String)>>,
    /// When the last request that got more time was begun.
    good: parking_lot::Mutex<Instant>,
    over: AtomicBool,
    sender: tokio::sync::Mutex<Sender>,
}

/// The bucket may answer again later. Anything else has to be repaired by somebody.
fn passes(e: &anyhow::Error) -> bool {
    let text = format!("{e:#}");
    ["cannot be reached", "SlowDown", "ServiceUnavailable", "InternalError", "answered with 5"]
        .iter()
        .any(|t| text.contains(t))
}

fn seal(bytes: &[u8], key: &str, work: u8) -> Result<Vec<u8>> {
    let mut to = Sealer::new(Vec::new(), key, work)?;
    to.write_all(bytes)?;
    Ok(to.finish()?)
}

fn unseal(bytes: &[u8], key: &str) -> Result<Vec<u8>> {
    let mut text = Vec::new();
    Opened::new(bytes, key)?.read_to_end(&mut text)?;
    Ok(text)
}

fn mark(data: &Path) -> Option<Mark> {
    serde_json::from_slice(&std::fs::read(data.join(MARK)).ok()?).ok()
}

fn write_mark(data: &Path, term: u64) -> Result<()> {
    let next = data.join("takeover.json.new");
    let mut file = File::create(&next)?;
    file.write_all(&serde_json::to_vec(&Mark { term })?)?;
    file.sync_all()?;
    std::fs::rename(next, data.join(MARK))?;
    Ok(crate::store::sync_dir(data)?)
}

/// The settings and keys that lie beside the databases, by name.
fn small(data: &Path) -> Result<BTreeMap<String, String>> {
    let mut all = BTreeMap::new();
    for entry in std::fs::read_dir(data)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else { continue };
        let about = match entry.metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            found => found?,
        };
        let own = name.starts_with('.') || former::is_database(&name) || name.starts_with(SESSIONS);
        let passing = name == MARK || PASSING.contains(&name.as_str()) || name.ends_with(".new");
        if about.is_file() && about.len() < SMALL && !own && !passing {
            // It can be gone again by now.
            let bytes = match std::fs::read(entry.path()) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                found => found?,
            };
            all.insert(name, BASE64_STANDARD.encode(bytes));
        }
    }
    Ok(all)
}

fn version(c: &Connection) -> rusqlite::Result<i64> {
    c.query_row("PRAGMA data_version", [], |r| r.get(0))
}

/// The database as it is at one moment. Unlike a backup it keeps every page in its place, so most of them stay the same.
fn snapshot(from: &Connection, to: &Path) -> Result<()> {
    let mut to = Connection::open(to)?;
    to.execute_batch("PRAGMA synchronous = OFF")?;
    let step = rusqlite::backup::Backup::new(from, &mut to)?.step(-1)?;
    ensure!(step == rusqlite::backup::StepResult::Done, "the database is busy");
    Ok(())
}

fn hashes(file: &Path) -> Result<(usize, Vec<Hash>)> {
    let mut from = BufReader::with_capacity(1 << 20, File::open(file)?);
    let mut head = [0; 18];
    from.read_exact(&mut head)?;
    from.rewind()?;
    let size = match u16::from_be_bytes([head[16], head[17]]) {
        1 => 65_536,
        size => usize::from(size),
    };
    let bytes = std::fs::metadata(file)?.len();
    ensure!(
        (512..=65536).contains(&size) && size.is_power_of_two() && bytes.is_multiple_of(size as u64),
        "the database contains an incomplete page"
    );
    let (mut page, mut all) = (vec![0; size], Vec::new());
    for _ in 0..bytes / size as u64 {
        from.read_exact(&mut page)?;
        let hash = Sha256::digest(&page);
        all.push(hash[..16].try_into()?);
    }
    Ok((size, all))
}

fn changed(new: &[Hash], old: &[Hash]) -> Vec<usize> {
    (0..new.len()).filter(|&n| old.get(n) != Some(&new[n])).collect()
}

/// Writes these pages sealed into a file: the number of each one and what is in it.
fn write_part(from: &Path, size: usize, pages: &[usize], key: &str, to: &Path) -> Result<()> {
    let sealer = Sealer::new(BufWriter::new(File::create(to)?), key, LIGHT)?;
    let mut to = GzEncoder::new(sealer, Compression::fast());
    let (mut from, mut page) = (BufReader::new(File::open(from)?), vec![0; size]);
    for &n in pages {
        from.seek(SeekFrom::Start((n * size) as u64))?;
        from.read_exact(&mut page)?;
        to.write_all(&u32::try_from(n)?.to_be_bytes())?;
        to.write_all(&page)?;
    }
    to.finish()?.finish()?.flush()?;
    Ok(())
}

fn read_part(from: &Path, size: usize, key: &str, to: &mut File) -> Result<()> {
    let mut from = BufReader::new(GzDecoder::new(Opened::new(BufReader::new(File::open(from)?), key)?));
    let (mut n, mut page) = ([0; 4], vec![0; size]);
    loop {
        if from.read(&mut n[..1])? == 0 {
            return Ok(());
        }
        from.read_exact(&mut n[1..])?;
        from.read_exact(&mut page)?;
        to.seek(SeekFrom::Start(u64::from(u32::from_be_bytes(n)) * size as u64))?;
        to.write_all(&page)?;
    }
}

/// Moves the brought files into the folder, and what was there into a folder of its own. The database goes first and
/// comes last: without it the folder counts as empty, so a start after a cut brings the copy again.
fn put_in_place(data: &Path, from: &Path, term: u64) -> Result<()> {
    let names = |path: &Path| -> std::io::Result<Vec<String>> {
        std::fs::read_dir(path)?.map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned())).collect()
    };
    let mut old = names(data)?;
    let brought = names(from)?;
    ensure!(brought.iter().any(|n| n == DATABASE), "the copy is missing the database");
    for name in &brought {
        File::options().write(true).open(from.join(name))?.sync_all()?;
    }
    old.retain(|n| former::is_database(n) || n.starts_with(SESSIONS) || n == MARK || brought.contains(n));
    let current = former::database(data)?;
    old.sort_by_key(|n| data.join(n) != current);
    if !old.is_empty() {
        let time = jiff::Timestamp::now().strftime("%Y%m%d-%H%M%S");
        // Backups pass by a name that ends like this.
        let aside = data.join(format!("replaced-{time}-{term}.wavepost"));
        std::fs::create_dir(&aside)?;
        for name in &old {
            std::fs::rename(data.join(name), aside.join(name))?;
        }
        crate::store::sync_dir(&aside)?;
        crate::store::sync_dir(data)?;
        tracing::info!("What was in the data folder before is in {}", aside.display());
    }
    for name in brought.iter().filter(|n| *n != DATABASE) {
        std::fs::rename(from.join(name), data.join(name))?;
    }
    // No lease has term zero. If we stop before the bucket accepts this handoff,
    // a restart must check out the current copy again, even if its term did not change.
    write_mark(data, 0)?;
    std::fs::rename(from.join(DATABASE), data.join(DATABASE))?;
    Ok(crate::store::sync_dir(data)?)
}

impl Stand {
    /// Nothing when it is not switched on. `stop` ends this program at once.
    pub fn open(data: &Path, stop: fn()) -> Result<Option<Arc<Self>>> {
        let switched =
            || Ok::<_, anyhow::Error>(env(&["WAVEPOST_STANDBY"]).is_some() && settings::yes("WAVEPOST_STANDBY")?);
        if cluster::shard().is_none() && !switched()? {
            return Ok(None);
        }
        Self::at(data, stop, cluster::place).map(Some)
    }

    /// What the machines of a cluster agree on in the bucket. It holds no lease.
    pub(crate) fn of_cluster(data: &Path) -> Result<Arc<Self>> {
        Self::at(data, || {}, |place| Place { prefix: cluster::prefix(&place.prefix, None), ..place })
    }

    /// The part of one shard in the bucket, for the parent that fetches ahead.
    pub(crate) fn of_shard(data: &Path, shard: u16) -> Result<Arc<Self>> {
        Self::at(data, || {}, |place| Place { prefix: cluster::prefix(&place.prefix, Some(shard)), ..place })
    }

    fn at(data: &Path, stop: fn(), part: impl FnOnce(Place) -> Place) -> Result<Arc<Self>> {
        let what = if cluster::shard().is_some() || env(&["WAVEPOST_CLUSTER"]).is_some() {
            "WAVEPOST_CLUSTER"
        } else {
            "WAVEPOST_STANDBY"
        };
        let place = settings::bucket().unwrap_or_default();
        let password = env(&["WAVEPOST_BACKUP_PASSWORD"]).unwrap_or_default();
        let needed = [
            ("WAVEPOST_S3_BUCKET", &place.bucket),
            ("WAVEPOST_S3_KEY_ID", &place.key_id),
            ("WAVEPOST_S3_SECRET", &place.secret),
            ("WAVEPOST_BACKUP_PASSWORD", &password),
        ];
        let missing =
            |(name, value): &(&'static str, &String)| (value.is_empty() && env(&[name]).is_none()).then_some(*name);
        let missing: Vec<&str> = needed.iter().filter_map(missing).collect();
        ensure!(missing.is_empty(), "{what} needs {} as well.", missing.join(" and "));
        ensure!(backup::strong(&password).is_ok(), "WAVEPOST_BACKUP_PASSWORD needs 12 characters or more.");
        // A test build may be faster, and a release never.
        let short = cfg!(debug_assertions).then(|| std::env::var("TRY_LEASE").ok()).flatten();
        let lasts = short.and_then(|ms| ms.parse().ok()).unwrap_or(30_000);
        Ok(Arc::new(Self {
            remote: Remote::open(&part(place))?,
            data: data.to_owned(),
            password,
            key: tokio::sync::OnceCell::new(),
            holder: Uuid::new_v4().to_string(),
            lasts: Duration::from_millis(lasts),
            stop,
            held: tokio::sync::Mutex::default(),
            good: parking_lot::Mutex::new(Instant::now()),
            over: AtomicBool::new(false),
            sender: tokio::sync::Mutex::default(),
        }))
    }

    /// What the first one wrote under this name, which is `mine` when there was nothing.
    pub(crate) async fn agree<T: Serialize + DeserializeOwned>(&self, name: &str, mine: &T) -> Result<T> {
        for _ in 0..2 {
            if let Some((sealed, _)) = self.remote.read(name).await? {
                return Ok(serde_json::from_slice(&unseal(&sealed, self.key().await?)?)?);
            }
            self.remote.set(name, seal(&serde_json::to_vec(mine)?, self.key().await?, LIGHT)?, Only::New).await?;
        }
        bail!("the bucket does not keep what it is given")
    }

    /// Changes what several machines write. `with` says whether it changed anything.
    pub(crate) async fn change<T: Serialize + DeserializeOwned + Default>(
        &self,
        name: &str,
        with: impl Fn(&mut T) -> bool,
    ) -> Result<T> {
        for _ in 0..20 {
            let old = self.remote.read(name).await?;
            let mut all = match &old {
                Some((sealed, _)) => serde_json::from_slice(&unseal(sealed, self.key().await?)?)?,
                None => T::default(),
            };
            if !with(&mut all) {
                return Ok(all);
            }
            let only = old.as_ref().map_or(Only::New, |(_, tag)| Only::Same(tag));
            if self.remote.set(name, seal(&serde_json::to_vec(&all)?, self.key().await?, LIGHT)?, only).await?.is_some()
            {
                return Ok(all);
            }
        }
        bail!("too many machines change {name} in the bucket at once")
    }

    /// A secret that only somebody with the key of the copy can work out.
    pub(crate) async fn token(&self, what: &str) -> Result<String> {
        Ok(hash_of(format!("{what} {}", self.key().await?).as_bytes()))
    }

    /// Fetches the parts of the copy that are there already, so that only the last ones are missing when this machine
    /// takes over. They stay sealed.
    pub(crate) async fn ahead(&self) -> Result<()> {
        let Some((copy, _)) = self.copy().await? else { return Ok(()) };
        let parts = self.data.join(PARTS_AHEAD);
        std::fs::create_dir_all(&parts)?;
        let named: Vec<String> = copy.databases.values().flat_map(|p| p.parts.clone()).collect();
        let name = |part: &String| part.replace('/', "-");
        for old in std::fs::read_dir(&parts)?.flatten() {
            if !named.iter().any(|part| old.file_name() == *name(part)) {
                let _ = std::fs::remove_file(old.path());
            }
        }
        let get = |part: String| {
            let to = parts.join(name(&part));
            async move { if to.exists() { Ok(()) } else { self.part(&part, &to).await } }
        };
        stream::iter(named).map(get).buffer_unordered(8).try_collect().await
    }

    /// Brings one part to `to`, which is there only when all of it is.
    async fn part(&self, part: &str, to: &Path) -> Result<()> {
        let mut answer = self.remote.get(part).await?.with_context(|| format!("{part} is missing"))?;
        let half = to.with_extension("half");
        let mut file = tokio::fs::File::create(&half).await?;
        while let Some(bytes) = answer.chunk().await? {
            file.write_all(&bytes).await?;
        }
        file.flush().await?;
        Ok(tokio::fs::rename(half, to).await?)
    }

    /// Two servers can only be kept apart by a bucket that refuses a write when something changed before it.
    pub(crate) async fn conditions(&self) -> Result<()> {
        const NEEDED: &str = "WAVEPOST_STANDBY needs a bucket that knows conditional writes (If-Match and If-None-Match), \
             and this one ignores them. Two servers could open the same number. Amazon S3, R2 and MinIO know them.";
        let name = format!("takeover/try-{}", Uuid::new_v4().simple());
        let tried = async {
            let set = |text: &str, only| self.remote.set(&name, text.into(), only);
            let first = set("1", Only::New).await?.context(NEEDED)?;
            let twice = set("2", Only::New).await?;
            let other = format!("\"{}\"", "0".repeat(32));
            let wrong = set("3", Only::Same(&other)).await?;
            Ok::<_, anyhow::Error>(twice.is_none() && wrong.is_none() && set("4", Only::Same(&first)).await?.is_some())
        };
        let tried = tried.await;
        let _ = self.remote.delete(&name).await;
        match tried {
            Ok(true) => Ok(()),
            Err(e) if !e.to_string().contains("NotImplemented") => Err(e),
            _ => bail!(NEEDED),
        }
    }

    /// The key that seals the copy. The first server makes it, and the password opens it.
    async fn key(&self) -> Result<&str> {
        let key = self.key.get_or_try_init(|| async {
            for _ in 0..2 {
                if let Some((sealed, _)) = self.remote.read(KEY).await? {
                    let key = unseal(&sealed, &self.password).context(
                        "WAVEPOST_BACKUP_PASSWORD does not open the copy in the bucket. Give every server the same one.",
                    )?;
                    return Ok(String::from_utf8(key)?);
                }
                let made = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
                self.remote.set(KEY, seal(made.as_bytes(), &self.password, WORK)?, Only::New).await?;
            }
            bail!("the bucket does not keep what it is given")
        });
        key.await.map(String::as_str)
    }

    async fn lease(&self) -> Result<Option<(Lease, String)>> {
        let Some((text, tag)) = self.remote.read(LEASE).await? else { return Ok(None) };
        Ok(Some((serde_json::from_slice(&text).context("takeover/lease.json in the bucket is not a lease")?, tag)))
    }

    async fn write_lease(&self, only: Only<'_>, term: u64, free: bool) -> Result<Option<String>> {
        let until = jiff::Timestamp::now() + if free { Duration::ZERO } else { self.lasts };
        let lease = Lease {
            holder: self.holder.clone(),
            term,
            lasts_ms: u64::try_from(self.lasts.as_millis())?,
            until: until.to_string(),
            free,
        };
        self.remote.set(LEASE, serde_json::to_vec(&lease)?, only).await
    }

    async fn copy(&self) -> Result<Option<(Copy, String)>> {
        let Some((sealed, tag)) = self.remote.read(COPY).await? else { return Ok(None) };
        Ok(Some((serde_json::from_slice(&unseal(&sealed, self.key().await?)?)?, tag)))
    }

    /// Takes the lease when it is free or stayed the same for as long as it lasts.
    async fn take(&self, seen: &mut Option<(String, Instant)>) -> Result<Option<u64>> {
        let old = self.lease().await?;
        if let Some((lease, tag)) = &old {
            if seen.as_ref().is_none_or(|(before, _)| before != tag) {
                *seen = Some((tag.clone(), Instant::now()));
            }
            let watched = seen.as_ref().map_or(Duration::ZERO, |(_, since)| since.elapsed());
            if !lease.free && watched < Duration::from_millis(lease.lasts_ms) {
                return Ok(None);
            }
        }
        // Somebody may have removed the lease by hand, so the count goes on from whatever is highest.
        let known = [
            old.as_ref().map_or(0, |(lease, _)| lease.term),
            self.copy().await?.map_or(0, |(copy, _)| copy.term),
            mark(&self.data).unwrap_or_default().term,
        ];
        let term = known.into_iter().max().unwrap_or(0) + 1;
        let begun = Instant::now();
        let only = old.as_ref().map_or(Only::New, |(_, tag)| Only::Same(tag));
        let Some(tag) = self.write_lease(only, term, false).await? else { return Ok(None) };
        *self.held.lock().await = Some((term, tag));
        *self.good.lock() = begun;
        Ok(Some(term))
    }

    /// Waits until this server may run and brings the newest copy. True when settings came with it, so it has to start
    /// once more.
    pub async fn wait(self: &Arc<Self>) -> Result<bool> {
        let (mut seen, mut tried, mut told, mut away) = (None, false, false, false);
        let began = Instant::now();
        let term = loop {
            let look = async {
                if !tried {
                    if cluster::shard().is_none() {
                        self.conditions().await?;
                    }
                    self.key().await?;
                    tried = true;
                }
                self.take(&mut seen).await
            };
            match look.await {
                Ok(Some(term)) => break term,
                Ok(None) if !told => {
                    tracing::info!(
                        "Another server has the numbers. This one waits, and opens its port when that one ends."
                    );
                    told = true;
                }
                Ok(None) => {}
                Err(e) if passes(&e) => {
                    if !std::mem::replace(&mut away, true) {
                        tracing::warn!(
                            error = format!("{e:#}"),
                            "without the bucket nobody knows which server may run, so this one waits"
                        );
                    }
                }
                Err(e) => return Err(e),
            }
            // A shard comes from a machine that is just giving it away.
            let soon = cluster::shard().is_some() && began.elapsed() < self.lasts / 2;
            tokio::time::sleep(if soon { self.lasts / 100 } else { self.lasts / 6 }).await;
        };
        self.hold();
        let brought = self.bring(term).await;
        let _ = std::fs::remove_dir_all(self.data.join(PARTS_AHEAD));
        brought
    }

    /// Asks for more time until it ends in order. A thread of its own watches that, because it also has to work when
    /// everything else hangs.
    fn hold(self: &Arc<Self>) {
        let here = self.clone();
        std::thread::spawn(move || {
            while !here.over.load(Ordering::Relaxed) {
                if here.good.lock().elapsed() >= here.lasts * 2 / 3 {
                    tracing::error!(
                        "The lease in the bucket could not be renewed, so another server may start. This one stops."
                    );
                    (here.stop)();
                }
                std::thread::sleep(here.lasts / 60);
            }
        });
        let here = self.clone();
        tokio::spawn(async move {
            let mut pause = here.lasts / 3;
            while !here.over.load(Ordering::Relaxed) {
                tokio::time::sleep(pause).await;
                let done = tokio::time::timeout(here.lasts / 3, here.renew()).await;
                let done = done.unwrap_or_else(|_| Err(anyhow::anyhow!("the bucket does not answer in time")));
                if let Err(e) = &done {
                    tracing::warn!(error = format!("{e:#}"), "the lease in the bucket was not renewed");
                }
                pause = here.lasts / if done.is_ok() { 3 } else { 15 };
            }
        });
    }

    async fn renew(&self) -> Result<()> {
        let mut held = self.held.lock().await;
        let Some((term, tag)) = held.as_mut() else { return Ok(()) };
        let begun = Instant::now();
        if let Some(new) = self.write_lease(Only::Same(tag), *term, false).await? {
            *tag = new;
            *self.good.lock() = begun;
            return Ok(());
        }
        match self.lease().await? {
            // An earlier attempt arrived after all, and only its answer was lost.
            Some((lease, new)) if lease.holder == self.holder => {
                *tag = new;
                bail!("the bucket took an earlier one")
            }
            _ => {
                tracing::error!("Another server has the lease in the bucket. This one stops.");
                (self.stop)();
                Ok(())
            }
        }
    }

    /// Decides between the folder and the copy before opening the numbers.
    async fn bring(&self, term: u64) -> Result<bool> {
        let found = self.copy().await?;
        let filled = former::database(&self.data)?.try_exists()?;
        let old = mark(&self.data);
        let take = match (&found, &old) {
            (None, _) => false,
            // The server before ended before it sent anything, so there is nothing to take over.
            (Some((copy, _)), _) if copy.databases.is_empty() => false,
            (Some(_), _) if !filled => true,
            (Some((copy, _)), Some(mark)) => copy.term > mark.term,
            // It never took part. An empty one is no loss, and with numbers nobody can say which of the two is meant.
            (Some(_), None) => {
                let c = Connection::open_with_flags(former::database(&self.data)?, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
                let numbers: i64 = c
                    .query_row("SELECT count(*) FROM devices", [], |r| r.get(0))
                    .context("Cannot establish whether the local database already has numbers")?;
                if numbers > 0 {
                    self.let_go().await;
                    bail!(
                        "The data folder {} has numbers of its own, and the bucket has the copy of another WavePost. \
                         Start with an empty folder to go on with the copy, or give this one its own WAVEPOST_S3_PREFIX.",
                        self.data.display()
                    );
                }
                true
            }
        };
        let mut sender = self.sender.lock().await;
        let (copy, tag) = found.map_or((Copy::default(), None), |(copy, tag)| (copy, Some(tag)));
        ensure!(copy.term < term, "another server has taken the copy");
        let complete = copy.complete;
        *sender = Sender { copy: Copy { term, complete: false, ..copy }, tag, ..Sender::default() };
        if !take {
            write_mark(&self.data, term)?;
            self.publish(&mut sender).await?;
            return Ok(false);
        }
        let begun = Instant::now();
        let scratch = Scratch::new(&self.data)?;
        self.fetch(&sender.copy, &scratch.0, complete).await.context("the copy in the bucket cannot be used")?;
        let report = backup::ready(&scratch.0, false).await.context("the copy in the bucket cannot be used")?;
        std::fs::remove_file(scratch.0.join(backup::ABOUT))?;
        let settings = settings::adopt(&self.data, &scratch.0)?;
        // A failed installation must not make an old copy look newer than the last server's folder.
        put_in_place(&self.data, &scratch.0, term)?;
        self.publish(&mut sender).await?;
        write_mark(&self.data, term)?;
        if !complete {
            tracing::warn!(
                copy_age_seconds = now().saturating_sub(report.made_at).max(0),
                "The last copy may be missing recent messages and idempotency keys. Check delivery records before sending again."
            );
        }
        if report.bot_requests > 0 || report.follow_ups > 0 {
            tracing::warn!(
                pending_bot_requests = report.bot_requests,
                overdue_follow_ups = report.follow_ups,
                "Check the affected chats before sending again. The previous server may already have answered."
            );
        }
        tracing::info!(
            "This server took over: {} numbers and {} messages, copied {} seconds ago, in place after {:.1} s.{}",
            report.numbers.len(),
            report.messages,
            now().saturating_sub(report.made_at).max(0),
            begun.elapsed().as_secs_f32(),
            if report.waiting > 0 {
                " Messages that were on their way out are marked and not sent by themselves."
            } else {
                ""
            }
        );
        if settings {
            self.let_go().await;
        }
        Ok(settings)
    }

    async fn fetch(&self, copy: &Copy, to: &Path, complete: bool) -> Result<()> {
        let key = self.key().await?;
        for (name, pages) in &copy.databases {
            ensure!(
                (512..=65536).contains(&pages.size)
                    && pages.size.is_power_of_two()
                    && pages.count > 0
                    && !pages.parts.is_empty(),
                "the database copy has no complete pages"
            );
            let get = |part: String| async move {
                let name = part.replace('/', "-");
                let (path, ahead) = (to.join(&name), self.data.join(PARTS_AHEAD).join(&name));
                if std::fs::rename(ahead, &path).is_err() {
                    self.part(&part, &path).await?;
                }
                Ok::<_, anyhow::Error>(path)
            };
            let parts: Vec<PathBuf> = stream::iter(pages.parts.clone()).map(get).buffered(8).try_collect().await?;
            let mut file = File::create(to.join(name))?;
            for part in parts {
                read_part(&part, pages.size, key, &mut file)?;
                std::fs::remove_file(part)?;
            }
            let bytes = pages.count.checked_mul(pages.size).context("invalid database size")? as u64;
            ensure!(file.metadata()?.len() >= bytes, "the database copy is incomplete");
            file.set_len(bytes)?;
        }
        if let Some(name) = &copy.small {
            let (sealed, _) = self.remote.read(name).await?.with_context(|| format!("{name} is missing"))?;
            let files: BTreeMap<String, String> = serde_json::from_slice(&unseal(&sealed, key)?)?;
            for (name, text) in files.iter().filter(|(name, _)| !name.contains(['/', '\\'])) {
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
                options.open(to.join(name))?.write_all(&BASE64_STANDARD.decode(text)?)?;
            }
        }
        let about = serde_json::json!({ "made_at": copy.made_at, "files": false, "complete": complete });
        Ok(std::fs::write(to.join(backup::ABOUT), about.to_string())?)
    }

    /// Writes what belongs to the copy, unless another server did so in the meantime.
    async fn publish(&self, sender: &mut Sender) -> Result<()> {
        for _ in 0..2 {
            let sealed = seal(&serde_json::to_vec(&sender.copy)?, self.key().await?, LIGHT)?;
            let only = sender.tag.as_deref().map_or(Only::New, Only::Same);
            if let Some(tag) = self.remote.set(COPY, sealed, only).await? {
                sender.tag = Some(tag);
                return Ok(());
            }
            match self.copy().await? {
                // Retry a lost reply to our own write. Never overwrite a copy that changed during a download.
                Some((copy, tag)) if copy.term == sender.copy.term => sender.tag = Some(tag),
                _ => break,
            }
        }
        tracing::error!("Another server writes the copy in the bucket. This one stops.");
        (self.stop)();
        bail!("another server writes the copy")
    }

    fn snapshots(&self, sender: &mut Sender, folder: &Path) -> Result<Vec<(&'static str, i64, PathBuf)>> {
        let mut snapshots = Vec::new();
        for name in [SESSIONS, DATABASE] {
            let file = former::place(&self.data, name)?;
            if !file.try_exists()? {
                ensure!(
                    name == SESSIONS && !sender.copy.databases.contains_key(name),
                    "the database {name} is missing"
                );
                continue;
            }
            if !sender.sent.contains_key(name) {
                let watch = Connection::open_with_flags(&file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
                watch.busy_timeout(Duration::from_secs(5))?;
                let new = Sent { watch, version: -1, base: vec![], last: vec![], next: Instant::now() };
                sender.sent.insert(name, new);
            }
            let sent = sender.sent.get(name).context("missing database connection")?;
            let version = version(&sent.watch)?;
            if version != sent.version {
                let whole = folder.join(name);
                snapshot(&sent.watch, &whole)?;
                snapshots.push((name, version, whole));
            }
        }
        Ok(snapshots)
    }

    /// Keep both snapshots close together. No upload or network wait falls between them.
    async fn stage(&self, sender: &mut Sender) -> Result<()> {
        let key = self.key().await?;
        let (scratch, snapshots) =
            tokio::task::block_in_place(|| backup::together(&self.data, |folder| self.snapshots(sender, folder)))?;
        let part = scratch.0.join("part");
        for (name, version, whole) in snapshots {
            let sent = sender.sent.get_mut(name).context("missing database connection")?;
            let begun = Instant::now();
            let mut pages = sender.copy.databases.get(name).cloned().unwrap_or_default();
            let made = tokio::task::block_in_place(|| {
                let (size, new) = hashes(&whole)?;
                let since = changed(&new, &sent.last);
                if since.is_empty() && new.len() == sent.last.len() {
                    return Ok(None);
                }
                // What this run did not send itself it does not know, so the first part of a run has every page.
                let from_base = changed(&new, &sent.base);
                let fresh = sent.base.is_empty() || size != pages.size;
                let many = pages.parts.len() > PARTS;
                let list = if fresh || (many && from_base.len() > new.len() / 2) {
                    pages.parts.clear();
                    sent.base.clone_from(&new);
                    (0..new.len()).collect()
                } else if many {
                    pages.parts.truncate(1);
                    from_base
                } else {
                    since
                };
                (pages.size, pages.count) = (size, new.len());
                write_part(&whole, size, &list, key, &part)?;
                let (mut hash, mut piece, mut from) = (Sha256::new(), vec![0; 1 << 20], File::open(&part)?);
                loop {
                    match from.read(&mut piece)? {
                        0 => break,
                        size => hash.update(&piece[..size]),
                    }
                }
                Ok::<_, anyhow::Error>(Some((new, hex::encode(hash.finalize()))))
            });
            if let Some((new, hash)) = made? {
                let id = format!("takeover/parts/{}", Uuid::new_v4().simple());
                self.remote.put(&id, &hash, &part).await?;
                pages.parts.push(id);
                sender.copy.databases.insert(name.to_owned(), pages);
                sent.last = new;
            }
            sent.version = version;
            sent.next = Instant::now() + begun.elapsed() * 20;
        }
        let files = serde_json::to_vec(&small(&self.data)?)?;
        let hash = hash_of(&files);
        if hash != sender.small {
            let id = format!("takeover/parts/{}", Uuid::new_v4().simple());
            self.remote.set(&id, seal(&files, key, LIGHT)?, Only::New).await?;
            sender.copy.small = Some(id);
            sender.small = hash;
        }
        Ok(())
    }

    /// Publish the databases and settings as one generation. A cut between uploads
    /// must leave the last usable set of files in charge.
    async fn round(&self, sender: &mut Sender, last: bool) -> Result<()> {
        if sender.copy.complete || (!last && sender.sent.values().any(|s| s.next > Instant::now())) {
            return Ok(());
        }
        let before = sender.copy.clone();
        if let Err(e) = self.stage(sender).await {
            let unfinished = std::mem::replace(&mut sender.copy, before);
            sender.sent.clear();
            sender.small.clear();
            self.discard(&unfinished, &sender.copy).await;
            return Err(e);
        }
        sender.copy.complete = last;
        if sender.copy == before {
            return Ok(());
        }
        sender.copy.made_at = now();
        if let Err(e) = self.publish(sender).await {
            // The write may have succeeded without an answer. Either set could still be in use.
            sender.copy = before;
            sender.sent.clear();
            sender.small.clear();
            return Err(e);
        }
        self.discard(&before, &sender.copy).await;
        Ok(())
    }

    async fn discard(&self, old: &Copy, kept: &Copy) {
        let parts = |copy: &Copy| -> Vec<String> {
            copy.databases.values().flat_map(|p| p.parts.clone()).chain(copy.small.clone()).collect()
        };
        let named = parts(kept);
        for old in parts(old).iter().filter(|old| !named.contains(old)) {
            // One that stays costs a little room and does no harm.
            let _ = self.remote.delete(old).await;
        }
    }

    /// Keeps the copy up to date for as long as this server runs.
    pub async fn send(self: Arc<Self>) {
        let mut away = false;
        while !self.over.load(Ordering::Relaxed) {
            let mut sender = self.sender.lock().await;
            let done = self.round(&mut sender, false).await;
            drop(sender);
            match (&done, away) {
                (Err(e), false) => tracing::warn!(error = format!("{e:#}"), "the copy in the bucket is not up to date"),
                (Ok(()), true) => tracing::info!("the copy in the bucket is up to date again"),
                _ => {}
            }
            away = done.is_err();
            tokio::time::sleep(self.lasts / 6).await;
        }
    }

    /// The last changes, and then the lease. The next server starts as soon as it sees that. Says whether they are there.
    pub async fn finish(&self) -> bool {
        let work = async {
            let mut sender = self.sender.lock().await;
            self.round(&mut sender, true).await
        };
        // Docker kills a program that takes ten seconds. A shard that moves has more time, its parent waits for it.
        let most = Duration::from_secs(if cluster::shard().is_some() { 20 } else { 5 });
        match tokio::time::timeout(most, work).await {
            Ok(Ok(())) => {
                self.let_go().await;
                return true;
            }
            Ok(Err(e)) => tracing::warn!(error = format!("{e:#}"), "the last changes are not in the bucket"),
            Err(_) => tracing::warn!("The last changes are not in the bucket, because it takes too long."),
        }
        false
    }

    /// Gives the lease back, when this server has it.
    pub async fn let_go(&self) {
        self.over.store(true, Ordering::Relaxed);
        if let Some((term, tag)) = self.held.lock().await.take() {
            let given =
                tokio::time::timeout(Duration::from_secs(2), self.write_lease(Only::Same(&tag), term, true)).await;
            if !matches!(given, Ok(Ok(Some(_)))) {
                tracing::warn!("The lease could not be given back. The next server waits until it ends.");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_pages_and_page_numbers_stop_a_copy() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("database");
        let mut page = [0; 512];
        std::fs::write(&path, page)?;
        assert!(hashes(&path).is_err());
        page[16..18].copy_from_slice(&512_u16.to_be_bytes());
        std::fs::write(&path, &page[..511])?;
        assert!(hashes(&path).is_err());
        let part = dir.path().join("part");
        let mut to = GzEncoder::new(Sealer::new(File::create(&part)?, "test", LIGHT)?, Compression::fast());
        to.write_all(&[0, 0])?;
        to.finish()?.finish()?.flush()?;
        assert!(read_part(&part, 512, "test", &mut File::create(path)?).is_err());
        Ok(())
    }
}
