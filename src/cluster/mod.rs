//! Several machines as one. The numbers are divided over a fixed count of shards. A shard is a whole gateway with its own
//! folder, lease and copy in the bucket (see `stand.rs`), so it lives on one machine at a time and can go on at another.
//!
//! Every machine runs this parent. It starts the shards that belong to it, and its door knows where each number lives.
//! Who has what the machines ask each other every second. The lease in the bucket decides, whatever they believe.

mod door;
pub(crate) mod shared;
pub(crate) mod through;
pub(crate) mod whole;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use axum::http::HeaderMap;
use parking_lot::{Mutex, RwLock};
use serde::{Deserialize, Serialize};
use tokio::process::{Child, Command};
use tokio::sync::watch;

use crate::settings::env;
use crate::stand::Stand;
use shared::Names;

/// Proves that a request comes from another machine of the cluster.
pub(crate) const TOKEN: &str = "x-wavepost-inside";
const PORT: u16 = 3900;
/// How often the machines ask each other, and how long a silent one counts as there.
const EVERY: Duration = Duration::from_secs(1);
const SILENT: Duration = Duration::from_secs(5);
/// How long open requests may still take before their shard moves.
const LAST_ANSWERS: Duration = Duration::from_secs(3);
/// The file in which a shard says at which port it answers.
pub(crate) const SHARD_PORT: &str = "port";
/// How long a shard may take to end, with its last changes on their way to the bucket. `stand::finish` stays below it.
const LAST_CHANGES: Duration = Duration::from_secs(30);
/// How long a machine keeps its shards for itself after the bucket did not take the last changes of one. Every try stops
/// the numbers of a shard until the lease is over.
const KEPT: Duration = Duration::from_secs(600);

/// Which shard this program is. Nothing for a gateway of its own and for the parent.
pub fn shard() -> Option<u16> {
    static SHARD: LazyLock<Option<u16>> = LazyLock::new(|| std::env::var("WAVEPOST_SHARD").ok()?.parse().ok());
    *SHARD
}

/// How many numbers live in other shards, as the parent said last.
static OTHERS: AtomicUsize = AtomicUsize::new(0);

/// More than none means that a number this shard has alone is not the only one there is.
pub(crate) fn others() -> usize {
    OTHERS.load(Ordering::Relaxed)
}

pub(crate) use whole::next_number;

/// For a field that only shards tell each other.
#[allow(clippy::trivially_copy_pass_by_ref, reason = "serde gives a reference")]
pub(crate) fn is_alone(_: &i64) -> bool {
    shard().is_none()
}

/// The folder of the whole gateway, which is the parent's when this is a shard.
pub fn whole(folder: &Path) -> PathBuf {
    let above = shard().and_then(|_| folder.parent()?.parent());
    above.unwrap_or(folder).to_owned()
}

/// A part of the bucket for one shard, or for what all machines share.
pub(crate) fn prefix(before: &str, shard: Option<u16>) -> String {
    let part = shard.map_or_else(|| "all".into(), |n| format!("{n:02}"));
    format!("{}/cluster/{part}", before.trim_matches('/'))
}

/// Where this shard has its part of the bucket.
pub(crate) fn place(mut place: crate::bucket::Place) -> crate::bucket::Place {
    if shard().is_some() {
        place.prefix = prefix(&place.prefix, shard());
    }
    place
}

pub(crate) fn is_token(headers: &HeaderMap, token: &str) -> bool {
    // The hashes are compared, so the time says nothing about the token.
    headers
        .get(TOKEN)
        .is_some_and(|given| crate::bucket::hash_of(given.as_bytes()) == crate::bucket::hash_of(token.as_bytes()))
}

/// What the parent told this shard to expect from it.
pub(crate) fn token() -> Option<String> {
    shard().and_then(|_| std::env::var("WAVEPOST_SHARD_TOKEN").ok())
}

/// A shard tells its parent at which port it answers.
pub fn answers_at(data: &Path, port: u16) -> std::io::Result<()> {
    if shard().is_none() {
        return Ok(());
    }
    // Whoever reads it sees all of it or nothing.
    let new = data.join("port.new");
    std::fs::write(&new, port.to_string())?;
    std::fs::rename(new, data.join(SHARD_PORT))
}

/// The address that the other machines reach this one at, when the setting asks for a cluster.
pub fn wanted() -> Result<Option<String>> {
    if shard().is_some() {
        return Ok(None);
    }
    let Some(text) = env(&["WAVEPOST_CLUSTER"]).map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()) else {
        return Ok(None);
    };
    let host = match text.to_lowercase().as_str() {
        "no" | "false" | "off" | "0" => return Ok(None),
        "yes" | "true" | "on" | "1" => {
            // Nothing is sent. The system only says which of its addresses it would use.
            let socket = std::net::UdpSocket::bind("0.0.0.0:0")?;
            let found = socket.connect("192.0.2.1:9").and_then(|()| socket.local_addr());
            let found = found.context("WAVEPOST_CLUSTER: write the address of this machine instead of `yes`")?;
            return Ok(Some(format!("{}:{PORT}", found.ip())));
        }
        _ => text,
    };
    let host = host.trim_start_matches("http://").trim_end_matches('/').to_owned();
    let has_port = host.rsplit_once(':').is_some_and(|(_, port)| port.parse::<u16>().is_ok());
    Ok(Some(if has_port { host } else { format!("{host}:{PORT}") }))
}

/// Made by the first machine and the same for all.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct First {
    shards: u16,
    files: BTreeMap<String, String>,
}

const FILES: [&str; 2] = ["api-key", "webhook-secret"];

/// What a machine says about itself.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct State {
    id: String,
    address: String,
    /// It is about to end, so its shards want another place.
    leaving: bool,
    shards: BTreeMap<u16, About>,
    /// The addresses of all it knows.
    machines: BTreeSet<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct About {
    ready: bool,
    names: Names,
}

struct Peer {
    state: State,
    /// What it says is not older than this.
    asked: Instant,
    heard: Instant,
}

/// A shard that runs on this machine, or waits here for its lease.
struct Here {
    /// It opens a free one and writes it down. Nothing is there before that.
    port: Option<u16>,
    child: Child,
    since: Instant,
    ready: bool,
    /// New requests wait, because it goes to another machine.
    moving: bool,
    names: Names,
    open: Arc<AtomicUsize>,
    /// It was said why this one gives no answer.
    said: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum Place {
    /// Its port, and how many requests are open there.
    Here(u16, Arc<AtomicUsize>),
    /// The address of the machine that has it.
    There(String),
}

/// Where everything is, as the door reads it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Map {
    pub names: HashMap<String, (u16, String)>,
    pub places: BTreeMap<u16, Place>,
    pub numbers: BTreeMap<u16, usize>,
}

pub(crate) struct Cluster {
    id: String,
    address: String,
    /// Where people reach the door of this machine.
    public: String,
    data: PathBuf,
    pub shards: u16,
    pub token: String,
    base: String,
    first: First,
    root: Arc<Stand>,
    here: Mutex<BTreeMap<u16, Here>>,
    /// Shards on no list any more whose program still sends its last changes.
    ending: Mutex<BTreeSet<u16>>,
    /// When the bucket did not take the last changes of a shard.
    refused: Mutex<Option<Instant>>,
    /// When it was last said that a shard did not come here.
    told: Mutex<HashMap<u16, Instant>>,
    peers: Mutex<HashMap<String, Peer>>,
    machines: Mutex<BTreeSet<String>>,
    /// Shards on their way to this machine.
    coming: Mutex<HashSet<u16>>,
    pub map: RwLock<Arc<Map>>,
    pub changed: watch::Sender<u64>,
    leaving: AtomicBool,
    /// Held while the shared tables are copied.
    copying: tokio::sync::Mutex<String>,
    pub door: door::Way,
}

/// One shard that should go to another machine. `from` is nobody when no living machine has it.
#[derive(Debug, PartialEq, Eq)]
struct Move {
    shard: u16,
    from: Option<String>,
    to: String,
}

/// Every machine works this out from the same facts and does what concerns itself.
fn plan(shards: u16, machines: &BTreeMap<String, (bool, BTreeSet<u16>)>) -> Vec<Move> {
    let stay = || machines.iter().filter(|(_, (leaving, _))| !leaving);
    let mut held: BTreeMap<&String, BTreeSet<u16>> = stay().map(|(id, (_, held))| (id, held.clone())).collect();
    let mut moves = Vec::new();
    for shard in 1..=shards {
        if held.values().any(|h| h.contains(&shard)) {
            continue;
        }
        let Some((id, has)) = held.iter_mut().min_by_key(|(id, has)| (has.len(), id.to_string())) else { break };
        has.insert(shard);
        let from = machines.iter().find(|(_, (_, held))| held.contains(&shard)).map(|(id, _)| id.clone());
        moves.push(Move { shard, from, to: (*id).clone() });
    }
    // Only what has a place moves for the balance.
    while moves.is_empty() || moves.iter().all(|m| m.from.is_some()) {
        let Some(rich) = held.iter().max_by_key(|(id, has)| (has.len(), id.to_string())).map(|(id, _)| *id) else {
            break;
        };
        let Some(poor) = held.iter().min_by_key(|(id, has)| (has.len(), id.to_string())).map(|(id, _)| *id) else {
            break;
        };
        let shard = held[rich].iter().copied().filter(|s| moves.iter().all(|m| m.shard != *s)).max();
        let (Some(shard), true) = (shard, held[rich].len() >= held[poor].len() + 2) else { break };
        held.get_mut(rich).map(|h| h.remove(&shard));
        held.get_mut(poor).map(|h| h.insert(shard));
        moves.push(Move { shard, from: Some(rich.clone()), to: poor.clone() });
    }
    moves
}

/// A gateway that ran alone in this folder becomes the first shard, with its numbers, messages and files.
fn take_in(data: &Path, begins: bool) -> Result<()> {
    let database = crate::former::database(data)?;
    if !database.is_file() {
        return Ok(());
    }
    let to = data.join("shards").join("01");
    ensure!(
        begins && !crate::former::database(&to)?.is_file(),
        "The data folder {} has numbers of its own, and the cluster in the bucket began without them. Give this machine \
         an empty folder with WAVEPOST_DATA, or start the cluster with this machine and another WAVEPOST_S3_PREFIX.",
        data.display()
    );
    std::fs::create_dir_all(&to)?;
    let last = database.file_name().unwrap_or_default().to_owned();
    // What belongs to the whole machine stays: the secrets, the settings, own words and pictures, models and locks.
    let moves = |name: &str| {
        crate::former::is_database(name) || name.starts_with("sessions.db") || ["media", "plugins"].contains(&name)
    };
    for entry in std::fs::read_dir(data)? {
        let name = entry?.file_name();
        if name != last && name.to_str().is_some_and(moves) {
            std::fs::rename(data.join(&name), to.join(&name))?;
        }
    }
    // The database goes last. While it is here, a start that was cut off goes on with the rest.
    std::fs::rename(&database, to.join(&last))?;
    tracing::info!("The numbers of this folder are now in {}, the first shard of the cluster", to.display());
    Ok(())
}

fn write_secret(path: &Path, text: &str) -> Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    Ok(std::io::Write::write_all(&mut options.open(path)?, text.as_bytes())?)
}

impl Cluster {
    /// Meets the others in the bucket. The first machine decides how many shards there are and makes the API key.
    pub async fn open(
        data: &Path,
        address: String,
        listen: &str,
        secrets: [String; 2],
        base: String,
    ) -> Result<Arc<Self>> {
        let own_key = secrets[0].clone();
        let root = Stand::of_cluster(data)?;
        root.conditions().await?;
        let shards = env(&["WAVEPOST_CLUSTER_SHARDS"]).map(|t| t.trim().parse::<u16>());
        let shards = shards.transpose().context("WAVEPOST_CLUSTER_SHARDS is a number")?.unwrap_or(8);
        ensure!((1..=99).contains(&shards), "WAVEPOST_CLUSTER_SHARDS is a number from 1 to 99.");
        let files = FILES.iter().map(|f| (*f).to_owned()).zip(secrets).collect();
        let first: First = root.agree("first", &First { shards, files }).await?;
        take_in(data, first.files.get("api-key") == Some(&own_key))?;
        for (name, text) in &first.files {
            write_secret(&data.join(name), text)?;
        }
        let id = uuid::Uuid::new_v4().simple().to_string();
        let http = if crate::settings::https()?.is_some() { "https" } else { "http" };
        let public = format!("{http}://{}", listen.replace("0.0.0.0", "localhost").replace("[::]", "localhost"));
        let here = Arc::new(Self {
            public,
            token: root.token("inside").await?,
            id,
            data: data.to_owned(),
            shards: first.shards,
            base,
            first,
            root,
            here: Mutex::default(),
            ending: Mutex::default(),
            refused: Mutex::default(),
            told: Mutex::default(),
            peers: Mutex::default(),
            machines: Mutex::new([address.clone()].into()),
            address,
            coming: Mutex::default(),
            map: RwLock::default(),
            changed: watch::Sender::new(0),
            leaving: AtomicBool::new(false),
            copying: tokio::sync::Mutex::default(),
            door: door::Way::default(),
        });
        here.meet().await?;
        Ok(here)
    }

    /// Adds this machine to the list in the bucket and reads who else is on it.
    async fn meet(&self) -> Result<()> {
        let own = self.address.clone();
        let all: BTreeSet<String> =
            self.root.change("machines", move |all: &mut BTreeSet<String>| all.insert(own.clone())).await?;
        self.machines.lock().extend(all);
        Ok(())
    }

    fn state(&self) -> State {
        let about = |h: &Here| About { ready: h.ready && !h.moving, names: h.names.clone() };
        State {
            id: self.id.clone(),
            address: self.address.clone(),
            leaving: self.leaving.load(Ordering::Relaxed),
            shards: self.here.lock().iter().map(|(n, h)| (*n, about(h))).collect(),
            machines: self.machines.lock().clone(),
        }
    }

    fn folder(&self, shard: u16) -> PathBuf {
        self.data.join("shards").join(format!("{shard:02}"))
    }

    fn start(&self, shard: u16) -> Result<()> {
        let mut here = self.here.lock();
        if here.contains_key(&shard) || self.leaving.load(Ordering::Relaxed) {
            return Ok(());
        }
        let folder = self.folder(shard);
        std::fs::create_dir_all(&folder)?;
        for (name, text) in self.first.files.iter().filter(|(name, _)| !folder.join(name).exists()) {
            write_secret(&folder.join(name), text)?;
        }
        // The one of the time before says nothing about this one.
        let _ = std::fs::remove_file(folder.join(SHARD_PORT));
        let mut command = Command::new(std::env::current_exe()?);
        command.args(std::env::args_os().skip(1));
        // Its folder has no file with settings, so it gets them here. What the environment says counts more, as always.
        let kept = crate::settings::kept().into_iter().filter(|(name, _)| std::env::var_os(name).is_none());
        command.envs(kept).env("WAVEPOST_SHARD_PUBLIC", &self.public);
        command.env("WAVEPOST_SHARD", shard.to_string()).env("WAVEPOST_SHARD_TOKEN", &self.token);
        command.env("WAVEPOST_DATA", &folder).env("WAVEPOST_LISTEN", "127.0.0.1:0");
        // The door speaks HTTPS, and a new version comes to the whole machine.
        for name in ["WAVEPOST_CLUSTER", "WAVEPOST_TLS_CERT", "WAVEPOST_TLS_KEY", "WAVEPOST_STANDBY"] {
            command.env_remove(name);
        }
        let door = self.address.rsplit_once(':').map_or(PORT.to_string(), |(_, port)| port.to_owned());
        command.env("WAVEPOST_SHARD_DOOR", format!("127.0.0.1:{door}")).env("WAVEPOST_SHARDS", self.shards.to_string());
        command.env("WAVEPOST_AUTO_UPDATE", "no");
        // The shard ends in order when this pipe closes, also when this program is killed.
        let child = command.stdin(Stdio::piped()).spawn().context("start a shard")?;
        let (names, open) = (Names::default(), Arc::default());
        let since = Instant::now();
        here.insert(shard, Here { port: None, child, since, ready: false, moving: false, names, open, said: false });
        Ok(())
    }

    /// Ends a shard in order: nothing new begins, what runs gets its answer, the last changes go to the bucket.
    /// Says whether they are there.
    async fn end(&self, shard: u16) -> bool {
        self.has_ended(|ending| !ending.contains(&shard)).await;
        let Some(open) = self.here.lock().get_mut(&shard).map(|h| {
            h.moving = true;
            h.open.clone()
        }) else {
            return true;
        };
        self.draw();
        let begun = Instant::now();
        while open.load(Ordering::Relaxed) > 0 && begun.elapsed() < LAST_ANSWERS {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let one = {
            let mut here = self.here.lock();
            here.remove(&shard).inspect(|_| _ = self.ending.lock().insert(shard))
        };
        let Some(mut one) = one else {
            // Somebody else ends it at the same time.
            self.has_ended(|ending| !ending.contains(&shard)).await;
            return true;
        };
        drop(one.child.stdin.take());
        let ended = tokio::time::timeout(LAST_CHANGES, one.child.wait()).await;
        if ended.is_err() {
            tracing::warn!(shard, "it did not end in order");
            let _ = one.child.kill().await;
        }
        self.ending.lock().remove(&shard);
        self.draw();
        matches!(ended, Ok(Ok(status)) if status.success())
    }

    async fn has_ended(&self, done: impl Fn(&BTreeSet<u16>) -> bool) {
        while !done(&self.ending.lock()) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// Gives a shard to a machine that asked for it and has its copy already. When the last changes did not get into
    /// the bucket they are only here, so the shard stays, and the other machine asks again later.
    pub(crate) async fn give(&self, shard: u16) -> bool {
        if !self.leaving() && self.refused.lock().is_some_and(|at| at.elapsed() < KEPT) {
            return false;
        }
        tracing::info!(shard, "goes to another machine");
        let given = self.end(shard).await;
        if !given {
            tracing::warn!(shard, "stays here, because its last changes are not in the bucket");
            *self.refused.lock() = Some(Instant::now());
            if let Err(e) = self.start(shard) {
                tracing::error!(shard, error = format!("{e:#}"), "did not start");
            }
        }
        given
    }

    /// The living machines, with this one.
    fn living(&self) -> Vec<State> {
        // Before the others are locked: whoever needs both locks takes its own first.
        let mut all = vec![self.state()];
        all.extend(self.peers.lock().values().filter(|p| p.heard.elapsed() < SILENT).map(|p| p.state.clone()));
        all
    }

    /// Draws the map for the door from what all machines say.
    pub(crate) fn draw(&self) {
        let mut map = Map::default();
        for state in self.living() {
            for (shard, about) in state.shards {
                let own = state.id == self.id;
                if about.ready {
                    let place = if own {
                        let here = self.here.lock();
                        let Some((one, port)) = here.get(&shard).and_then(|h| Some((h, h.port?))) else { continue };
                        Place::Here(port, one.open.clone())
                    } else {
                        Place::There(state.address.clone())
                    };
                    map.places.insert(shard, place);
                }
                // One that only starts has said nothing yet, so what was known about it stays.
                if about.names.shared.is_empty() {
                    continue;
                }
                map.numbers.insert(shard, about.names.numbers);
                map.names.extend(about.names.names.into_iter().map(|(name, id)| (name, (shard, id))));
            }
        }
        // A shard between two machines is on no list, and its numbers are still known.
        let old = self.map.read().clone();
        let away: Vec<u16> = (1..=self.shards).filter(|s| !map.numbers.contains_key(s)).collect();
        for shard in away {
            map.numbers.extend(old.numbers.get(&shard).map(|n| (shard, *n)));
            let gone = old.names.iter().filter(|(_, (of, _))| *of == shard);
            map.names.extend(gone.map(|(name, to)| (name.clone(), to.clone())));
        }
        *self.map.write() = Arc::new(map);
        self.changed.send_modify(|n| *n += 1);
    }

    /// Asks the shards of this machine what they have, and starts one again that ended.
    pub(crate) async fn look(&self) {
        let port = |(shard, one): (&u16, &mut Here)| {
            let kept = || std::fs::read_to_string(self.folder(*shard).join(SHARD_PORT)).ok()?.trim().parse().ok();
            one.port = one.port.or_else(kept);
            (*shard, one.port, one.since)
        };
        let all: Vec<(u16, Option<u16>, Instant)> = self.here.lock().iter_mut().map(port).collect();
        let numbers = self.map.read().numbers.clone();
        let others = |shard: u16| numbers.iter().filter(|(n, _)| **n != shard).map(|(_, count)| count).sum();
        let ask = all.into_iter().map(|(shard, port, since)| {
            let others = others(shard);
            async move {
                let names = match port {
                    Some(port) => self.names_of(port, others).await.map_err(|e| format!("port {port}: {e:#}")),
                    None => Err("it has not said at which port it answers".into()),
                };
                (shard, since, names)
            }
        });
        for (shard, since, names) in futures_util::future::join_all(ask).await {
            let mut here = self.here.lock();
            // What a program said that has ended meanwhile is not true of the one that began after it.
            let Some(one) = here.get_mut(&shard).filter(|h| h.since == since) else { continue };
            let why = names.as_ref().err().cloned();
            if let Ok(names) = names {
                one.said = false;
                if !one.ready {
                    tracing::info!(
                        shard,
                        numbers = names.numbers,
                        "is ready after {:.1} s",
                        one.since.elapsed().as_secs_f32()
                    );
                }
                (one.ready, one.names) = (true, names);
            } else if let Ok(Some(ended)) = one.child.try_wait()
                && one.since.elapsed() > Duration::from_secs(2)
            {
                tracing::warn!(shard, %ended, "ended by itself and starts again");
                here.remove(&shard);
                drop(here);
                if let Err(e) = self.start(shard) {
                    tracing::error!(shard, error = format!("{e:#}"), "did not start");
                }
            } else if let (Some(why), false, true) = (why, one.said, one.since.elapsed() > SILENT * 2) {
                one.said = true;
                tracing::warn!(shard, why, "gives no answer");
            }
        }
        self.draw();
    }

    async fn names_of(&self, port: u16, others: usize) -> Result<Names> {
        let to = format!("http://127.0.0.1:{port}{}/inside/names", self.base);
        let answer = self
            .door
            .plain
            .get(to)
            .query(&[("others", others)])
            .header(TOKEN, &self.token)
            .timeout(SILENT)
            .send()
            .await?;
        let (status, text) = (answer.status(), answer.text().await?);
        ensure!(status.is_success(), "{status} {}", text.chars().take(300).collect::<String>());
        Ok(serde_json::from_str(&text)?)
    }

    /// With `look` they ask their shards first, so the answer is of this moment.
    async fn ask_others(&self, look: bool) {
        let asked = Instant::now();
        let known = self.machines.lock().clone();
        let ask = known.into_iter().filter(|a| *a != self.address).map(|address| async move {
            let to = format!("http://{address}/inside/state");
            let ask = self
                .door
                .plain
                .get(to)
                .query(&[("look", look.to_string()), ("from", self.address.clone())])
                .header(TOKEN, &self.token)
                .timeout(EVERY * 2)
                .send()
                .await;
            ask.ok()?.error_for_status().ok()?.json::<State>().await.ok()
        });
        for state in futures_util::future::join_all(ask).await.into_iter().flatten().filter(|s| s.id != self.id) {
            self.machines.lock().extend(state.machines.iter().cloned());
            let mut peers = self.peers.lock();
            // Two may ask at the same time, and the older answer can come last.
            if peers.get(&state.id).is_some_and(|p| p.asked > asked) {
                continue;
            }
            // Started again under the same address: what it was before is gone.
            peers.retain(|id, p| *id == state.id || p.state.address != state.address);
            if peers.insert(state.id.clone(), Peer { asked, heard: Instant::now(), state: state.clone() }).is_none() {
                tracing::info!("The machine at {} is there", state.address);
            }
        }
        self.peers.lock().retain(|_, p| {
            let here = p.heard.elapsed() < SILENT * 3;
            if !here {
                tracing::warn!("The machine at {} does not answer any more", p.state.address);
            }
            here
        });
    }

    /// What this machine has to do so that every shard has a place and every machine its part.
    fn balance(self: &Arc<Self>) {
        let living = self.living();
        // One that waits here for the lease while another has it already waits in vain. What the other machine said before
        // the shard began here is from the time before it was given away.
        let vain: Vec<u16> = {
            let (here, peers) = (self.here.lock(), self.peers.lock());
            let elsewhere = |n: &u16, since: Instant| {
                let mut told = peers.values().filter(|p| p.asked > since && p.heard.elapsed() < SILENT);
                told.any(|p| p.state.shards.get(n).is_some_and(|a| a.ready))
            };
            here.iter().filter(|(n, h)| !h.ready && !h.moving && elsewhere(n, h.since)).map(|(n, _)| *n).collect()
        };
        for shard in vain {
            let here = self.clone();
            tokio::spawn(async move { here.end(shard).await });
        }
        let machines = living.iter().map(|s| (s.id.clone(), (s.leaving, s.shards.keys().copied().collect()))).collect();
        let settled = living.iter().all(|s| s.shards.values().all(|a| a.ready));
        // One that still sends its last changes is on no list, and it begins again only after that.
        let ending = self.ending.lock().clone();
        let mine = |m: &Move| m.to == self.id && !ending.contains(&m.shard);
        for one in plan(self.shards, &machines).into_iter().filter(mine) {
            // For the balance alone nothing moves while something else is on its way.
            let needed = one.from.as_ref().is_none_or(|id| living.iter().any(|s| s.id == *id && s.leaving));
            if !(needed || settled) || !self.coming.lock().insert(one.shard) {
                continue;
            }
            let here = self.clone();
            let from = living.iter().find(|s| Some(&s.id) == one.from.as_ref()).map(|s| s.address.clone());
            tokio::spawn(async move {
                if let Err(e) = here.fetch(one.shard, from).await {
                    // It is tried again all the time, and said once.
                    let before = here.told.lock().get(&one.shard).copied();
                    if before.is_none_or(|at| at.elapsed() > KEPT) {
                        here.told.lock().insert(one.shard, Instant::now());
                        tracing::warn!(shard = one.shard, error = format!("{e:#}"), "did not come to this machine");
                    }
                    tokio::time::sleep(EVERY).await;
                }
                here.coming.lock().remove(&one.shard);
            });
        }
    }

    /// Brings a shard to this machine. Its copy comes while it still works elsewhere, so only the end of it is missing then.
    async fn fetch(&self, shard: u16, from: Option<String>) -> Result<()> {
        if let Some(from) = from {
            let folder = self.folder(shard);
            std::fs::create_dir_all(&folder)?;
            Stand::of_shard(&folder, shard)?.ahead().await?;
            let to = format!("http://{from}/inside/give/{shard}");
            let most = LAST_ANSWERS + LAST_CHANGES + SILENT;
            self.door.plain.post(to).header(TOKEN, &self.token).timeout(most).send().await?.error_for_status()?;
        }
        self.start(shard)
    }

    /// Copies what the first shard changed to all others. The one where shard 1 lives also looks for it by itself.
    pub(crate) async fn spread(&self, only_if_own: bool) -> Result<()> {
        let map = self.map.read().clone();
        if only_if_own && !matches!(map.places.get(&1), Some(Place::Here(..))) {
            return Ok(());
        }
        let mut last = self.copying.lock().await;
        let behind = |mark: &str| {
            let here = self.here.lock();
            let peers = self.peers.lock();
            let others = peers.values().flat_map(|p| p.state.shards.iter());
            let all = here.iter().map(|(n, h)| (*n, h.ready, h.names.shared.clone()));
            let all = all.chain(others.map(|(n, a)| (*n, a.ready, a.names.shared.clone())));
            all.filter(|(n, ready, has)| *n != 1 && *ready && has != mark).map(|(n, ..)| n).collect::<BTreeSet<u16>>()
        };
        if only_if_own {
            let mark = self.here.lock().get(&1).map(|h| h.names.shared.clone()).unwrap_or_default();
            if behind(&mark).is_empty() {
                return Ok(());
            }
        }
        let new: shared::Shared = self.door.inside(self, 1, "shared", None::<&()>).await?.json().await?;
        if !only_if_own && *last == new.mark && behind(&new.mark).is_empty() {
            return Ok(());
        }
        let send = map.places.keys().filter(|n| **n != 1).map(|n| self.door.inside(self, *n, "shared", Some(&new)));
        for done in futures_util::future::join_all(send).await {
            if let Err(e) = done {
                // It gets it with the next look at all of them.
                tracing::warn!(error = format!("{e:#}"), "a shard did not get the shared settings");
            }
        }
        last.clone_from(&new.mark);
        Ok(())
    }

    /// Keeps the cluster in order for as long as this machine runs.
    pub(crate) async fn keep(self: Arc<Self>) {
        let (mut round, from) = (0_u32, Instant::now());
        let mut away = false;
        loop {
            tokio::join!(self.look(), self.ask_others(false));
            self.draw();
            // At the start the others get a moment to say what they have.
            if from.elapsed() > EVERY * 2 {
                self.balance();
            }
            if let Err(e) = self.spread(true).await {
                tracing::debug!(error = format!("{e:#}"), "the shared settings wait");
            }
            round += 1;
            if round.is_multiple_of(30) {
                let met = self.meet().await;
                if let (Err(e), false) = (&met, away) {
                    tracing::warn!(error = format!("{e:#}"), "the list of machines in the bucket");
                }
                away = met.is_err();
            }
            tokio::time::sleep(EVERY).await;
        }
    }

    pub(crate) fn leaving(&self) -> bool {
        self.leaving.load(Ordering::Relaxed)
    }

    /// Lets the others fetch the shards of this machine, and ends those that nobody fetched.
    pub(crate) async fn leave(&self) {
        self.leaving.store(true, Ordering::Relaxed);
        let begun = Instant::now();
        let alone = self.living().len() == 1;
        while !alone && !self.here.lock().is_empty() && begun.elapsed() < Duration::from_secs(5) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let rest: Vec<u16> = self.here.lock().keys().copied().collect();
        futures_util::future::join_all(rest.into_iter().map(|n| self.end(n))).await;
        // Those that others fetched may still send their last changes, and they end with this program.
        self.has_ended(BTreeSet::is_empty).await;
        let own = self.address.clone();
        let _ = self.root.change("machines", move |all: &mut BTreeSet<String>| all.remove(&own)).await;
    }
}

/// Runs this machine until it is told to stop.
pub async fn run(data: &Path, address: String, listen: &str, stopped: impl Future<Output = ()>) -> Result<()> {
    let base = crate::settings::base_path(&env(&["WAVEPOST_BASE_PATH"]).unwrap_or_default())?;
    let secrets = FILES.map(|name| {
        let kept = std::fs::read_to_string(data.join(name)).ok().map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
        let made = || format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
        kept.unwrap_or_else(|| if name == "api-key" { format!("wavepost_{}", made()) } else { made() })
    });
    let cluster = Cluster::open(data, address, listen, secrets, base).await?;
    let port = cluster.address.rsplit_once(':').map_or(PORT.to_string(), |(_, port)| port.to_owned());
    let inside = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await;
    let inside = inside.with_context(|| format!("listen on port {port} for the other machines"))?;
    let public = tokio::net::TcpListener::bind(listen).await.with_context(|| format!("listen on {listen}"))?;
    let within = door::inside(cluster.clone());
    tokio::spawn(async move { axum::serve(inside, within).await });
    let keeping = tokio::spawn(cluster.clone().keep());
    let app = door::public(cluster.clone());
    let (close, closing) = tokio::sync::oneshot::channel::<()>();
    let closing = async move { _ = closing.await };
    let serve = async move {
        match crate::settings::https()? {
            None => {
                let app = app.into_make_service_with_connect_info::<crate::https::Visitor>();
                axum::serve(public, app).with_graceful_shutdown(closing).await?;
            }
            Some(files) => {
                let app = crate::https::told(app).into_make_service_with_connect_info::<crate::https::Visitor>();
                let public = crate::https::Listener::new(public, files, Duration::from_secs(60))?;
                axum::serve(public, app).with_graceful_shutdown(closing).await?;
            }
        }
        anyhow::Ok(())
    };
    tracing::info!(
        "WavePost {} is one machine of a cluster with {} shards. The others reach it at {}, and everybody at {listen}",
        crate::update::running(),
        cluster.shards,
        cluster.address
    );
    tracing::info!("The API key is in {}", data.join("api-key").display());
    tokio::pin!(serve);
    // The door stays open while the shards leave: a request that comes now goes on to the machine that has its shard.
    let left = async {
        stopped.await;
        cluster.leave().await;
    };
    tokio::select! {
        ended = &mut serve => ended?,
        () = left => {
            drop(close);
            // A live stream of events never ends by itself.
            if let Ok(ended) = tokio::time::timeout(LAST_ANSWERS, serve).await {
                ended?;
            }
        }
    }
    keeping.abort();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machines(all: &[(&str, bool, &[u16])]) -> BTreeMap<String, (bool, BTreeSet<u16>)> {
        all.iter().map(|(id, leaving, held)| ((*id).to_owned(), (*leaving, held.iter().copied().collect()))).collect()
    }

    /// What every machine has when all moves are done.
    fn after(shards: u16, all: &[(&str, bool, &[u16])]) -> (usize, Vec<usize>) {
        let mut now = machines(all);
        let moves = plan(shards, &now);
        for one in &moves {
            if let Some(from) = &one.from {
                assert!(now.get_mut(from).unwrap().1.remove(&one.shard));
            }
            assert!(now.get_mut(&one.to).unwrap().1.insert(one.shard));
        }
        (moves.len(), now.values().map(|(_, held)| held.len()).collect())
    }

    #[test]
    fn a_gateway_that_ran_alone_becomes_the_first_shard() {
        let data = tempfile::tempdir().unwrap();
        let at = |name: &str| data.path().join(name);
        for name in ["wavepost.db", "wavepost.db-wal", "sessions.db", "api-key", "settings.env"] {
            std::fs::write(at(name), name).unwrap();
        }
        std::fs::create_dir(at("media")).unwrap();
        assert!(take_in(data.path(), false).is_err(), "the cluster began without it");
        take_in(data.path(), true).unwrap();
        for name in ["wavepost.db", "wavepost.db-wal", "sessions.db", "media"] {
            assert!(at("shards/01").join(name).exists() && !at(name).exists(), "{name}");
        }
        assert!(at("api-key").exists() && at("settings.env").exists());
        take_in(data.path(), false).unwrap();
    }

    #[test]
    fn every_shard_has_one_place_and_every_machine_its_part() {
        assert_eq!(after(8, &[("a", false, &[])]), (8, vec![8]));
        assert_eq!(after(8, &[("a", false, &[1, 2, 3, 4, 5, 6, 7, 8]), ("b", false, &[])]), (4, vec![4, 4]));
        let third = [("a", false, &[1, 2, 3, 4][..]), ("b", false, &[5, 6, 7, 8]), ("c", false, &[])];
        assert_eq!(after(8, &third), (2, vec![3, 3, 2]));
        // It is in balance, so nothing moves to and fro.
        assert_eq!(after(8, &[("a", false, &[1, 2, 3]), ("b", false, &[4, 5, 6]), ("c", false, &[7, 8])]).0, 0);
        // One that leaves gives away everything, and one that is lost is not on the list.
        assert_eq!(after(8, &[("a", true, &[1, 2, 3, 4]), ("b", false, &[5, 6, 7, 8])]), (4, vec![0, 8]));
        assert_eq!(after(8, &[("b", false, &[5, 6, 7, 8])]), (4, vec![8]));
        assert_eq!(after(8, &[("a", true, &[1, 2])]).0, 0);
    }
}
