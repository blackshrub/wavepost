//! The button that updates. It fetches the newest release, checks that we signed it, lets it open a copy of the data, and
//! starts it. The program that Docker or systemd starts stays as it is: a newer one lies in the data folder, and every
//! start hands over to it. One that does not come up is left behind, and the version before goes on. So does one with which
//! the numbers do not come back. A release that only follows WhatsApp is installed without anybody pressing the button.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Weak;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use rusqlite::{Connection, OpenFlags};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::core::{ApiError, Core, now};
use crate::former;
use crate::update::{Alone, Release, newer, running};

const FOLDER: &str = "program";
const STATE: &str = "state.json";
const PROGRAM: &str = "wavepost";
const SUMS: &str = "SHA256SUMS";
const SEAL: &str = "SHA256SUMS.sig";
const COPY: &str = "before-the-update.db";
const DATABASE: &str = "wavepost.db";
const SESSIONS: &str = "sessions.db";
/// Whoever holds the other half of this key makes our releases. It is not on GitHub.
const SIGNERS: &str = include_str!("../docs/release-signers");
const LARGEST: usize = 200 << 20;
/// A big database takes its time to be copied and opened.
const TRIAL: Duration = Duration::from_secs(300);
/// So long the numbers have to connect again with a new version.
const PATIENCE: Duration = Duration::from_secs(300);
/// Not every gateway fetches a release in the same hour.
const SPREAD: Duration = Duration::from_secs(6 * 3600);
const DAY: Duration = Duration::from_secs(86_400);
/// A release that only follows WhatsApp has a file with this name and the version it builds on in its signed list.
const FOLLOWS: &str = "follows-whatsapp-after-";

/// An update that was tried here and did not come up.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Failed {
    pub version: String,
    /// When the version before took over again.
    pub at: i64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    /// The version every start hands over to.
    now: Option<String>,
    /// The one before it, when that lies here too.
    before: Option<String>,
    /// It never said that it is ready.
    trying: bool,
    /// It was started once.
    started: bool,
    /// It changes the tables, so the database is copied first. The version before could not read them.
    copies: bool,
    failed: Option<Failed>,
    /// The numbers that were connected before. The update stays when they are connected again.
    connected: Vec<String>,
    /// The program that ran before, and after going back the one to start.
    by: Option<PathBuf>,
    /// The version that could not work with a copy of the data. Nobody but the button tries it again.
    refused: Option<String>,
}

impl State {
    fn read(data: &Path) -> Result<Self> {
        let path = data.join(FOLDER).join(STATE);
        match std::fs::read(&path) {
            Ok(text) => serde_json::from_slice(&text).with_context(|| format!("cannot read {}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    fn write(&self, data: &Path) -> Result<()> {
        let to = data.join(FOLDER).join(STATE);
        let new = to.with_extension("new");
        let mut file = std::fs::File::create(&new)?;
        file.write_all(&serde_json::to_vec(self)?)?;
        file.sync_all()?;
        std::fs::rename(new, to)?;
        Ok(crate::store::sync_dir(&data.join(FOLDER))?)
    }
}

fn place(data: &Path, version: &str) -> PathBuf {
    data.join(FOLDER).join(version)
}

/// What a release calls the program for this computer.
fn kind() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("amd64"),
        ("linux", "aarch64") => Some("arm64"),
        ("linux", "arm") => Some("armv7"),
        _ => None,
    }
}

/// Whether the button does anything here.
pub fn is_possible(core: &Core) -> bool {
    kind().is_some() && core.settings.releases.is_some()
}

pub fn failed(data: &Path) -> Option<Failed> {
    State::read(data).ok()?.failed
}

/// The next piece of the way SSH writes: four bytes with the length, then the piece.
fn piece<'a>(rest: &mut &'a [u8]) -> Result<&'a [u8]> {
    let (size, after) = rest.split_first_chunk::<4>().context("it ends too early")?;
    let size = u32::from_be_bytes(*size) as usize;
    ensure!(after.len() >= size, "it ends too early");
    let (piece, after) = after.split_at(size);
    *rest = after;
    Ok(piece)
}

/// Checks what `ssh-keygen -Y sign -n file` made. `signers` holds our public key the way ssh-keygen reads it.
fn is_ours(text: &[u8], seal: &str, signers: &str) -> Result<()> {
    let known = signers.split_whitespace().skip_while(|w| *w != "ssh-ed25519").nth(1).context("no key")?;
    let known = base64::prelude::BASE64_STANDARD.decode(known)?;
    let inside: String = seal.lines().filter(|l| !l.starts_with("-----")).collect();
    let inside = base64::prelude::BASE64_STANDARD.decode(inside.trim())?;
    let mut rest = inside.strip_prefix(b"SSHSIG\0\0\0\x01").context("this is no signature of SSH")?;
    let (key, space, extra) = (piece(&mut rest)?, piece(&mut rest)?, piece(&mut rest)?);
    let (way, mut signed) = (piece(&mut rest)?, piece(&mut rest)?);
    ensure!(key == known, "somebody else signed it");
    ensure!(space == b"file", "it was signed for something else");
    let sum = match way {
        b"sha512" => sha2::Sha512::digest(text).to_vec(),
        b"sha256" => Sha256::digest(text).to_vec(),
        _ => bail!("it was signed in a way that is not known here"),
    };
    let mut said = b"SSHSIG".to_vec();
    for piece in [space, extra, way, &sum] {
        said.extend((piece.len() as u32).to_be_bytes());
        said.extend(piece);
    }
    let mut key = known.as_slice();
    ensure!(piece(&mut key)? == b"ssh-ed25519" && piece(&mut signed)? == b"ssh-ed25519", "it is no Ed25519 key");
    aws_lc_rs::signature::UnparsedPublicKey::new(&aws_lc_rs::signature::ED25519, piece(&mut key)?)
        .verify(&said, piece(&mut signed)?)
        .map_err(|_| anyhow::anyhow!("the signature does not fit"))
}

/// The key that releases are signed with. A test build may be told of another one, and a release never.
fn signers() -> String {
    let other = cfg!(debug_assertions).then(|| std::env::var("TRY_SIGNERS").ok()).flatten();
    other.unwrap_or_else(|| SIGNERS.into())
}

/// What the signed list says about a file.
fn sum_of<'a>(sums: &'a str, name: &str) -> Result<&'a str> {
    let line = |l: &'a str| l.split_once("  ").filter(|(_, file)| *file == name).map(|(sum, _)| sum);
    sums.lines().find_map(line).with_context(|| format!("{name} is not in the list of this release"))
}

fn name_of(version: &str) -> Result<String> {
    let kind = kind().context("there is no program for this kind of computer")?;
    Ok(format!("wavepost-{version}-linux-{kind}"))
}

/// Whether the program that lies here is still the one we signed.
fn is_whole(data: &Path, version: &str) -> Result<PathBuf> {
    let folder = place(data, version);
    let sums = std::fs::read_to_string(folder.join(SUMS))?;
    is_ours(sums.as_bytes(), &std::fs::read_to_string(folder.join(SEAL))?, &signers())?;
    let program = folder.join(PROGRAM);
    let sum = hex::encode(Sha256::digest(std::fs::read(&program)?));
    ensure!(sum == sum_of(&sums, &format!("{}/{PROGRAM}", name_of(version)?))?, "it is not the program we signed");
    Ok(program)
}

/// The newer program that has to run in place of this one. `starting` is false for a command such as `backup`, which works
/// beside a gateway that runs.
pub fn successor(data: &Path, starting: bool) -> Result<Option<PathBuf>> {
    let mut state = State::read(data)?;
    if starting && state.trying && state.started && state.now.as_deref() != Some(running()) {
        // Docker or systemd started this one again, because the new one ended before it was ready.
        go_back(data, &mut state)?;
    }
    let Some(version) = state.now.clone().filter(|version| newer(version, running())) else { return Ok(None) };
    let program = match is_whole(data, &version) {
        Ok(program) => program,
        Err(e) => {
            eprintln!("WavePost {version} in the folder \"{FOLDER}\" is left out: {e:#}. {} goes on.", running());
            return Ok(None);
        }
    };
    if starting && state.trying {
        // Also covers an external restart between preparing the update and starting it here.
        if let Err(e) = copy_first(data) {
            eprintln!("The database could not be copied, so the update waits: {e:#}");
            go_back(data, &mut state)?;
            return Ok(None);
        }
        state.started = true;
        state.write(data)?;
    }
    Ok(Some(program))
}

/// The successor could not even begin. Whether it was an update, which is taken back now.
pub fn did_not_start(data: &Path) -> Result<bool> {
    let mut state = State::read(data)?;
    let trying = state.trying;
    if trying {
        go_back(data, &mut state)?;
    }
    Ok(trying)
}

/// The program to start after an update was taken back while it ran.
pub fn way_back(data: &Path) -> Option<PathBuf> {
    let mut state = State::read(data).ok()?;
    let by = state.by.take().filter(|_| !state.trying && state.failed.is_some())?;
    state.write(data).ok()?;
    Some(by)
}

fn go_back(data: &Path, state: &mut State) -> Result<()> {
    let version = state.now.take().context("The update has no version to roll back.")?;
    // A failed copy may have left only part of a database. Until the new program starts,
    // the original is still authoritative and no file belonging to it may be replaced.
    if state.copies && state.started {
        let copy = data.join(FOLDER).join(COPY);
        ensure!(copy.metadata()?.len() > 0, "The database from before the update is empty.");
        let before = Connection::open_with_flags(&copy, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let check: String = before.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
        ensure!(check == "ok", "The database from before the update is damaged.");
        drop(before);
        let file = former::database(data)?;
        let restoring = file.with_extension("db.restoring");
        // Leave the rollback copy in place until the state file is durable, so this step can be retried.
        std::fs::copy(&copy, &restoring)?;
        std::fs::File::options().write(true).open(&restoring)?.sync_all()?;
        for end in ["-wal", "-shm"] {
            if let Err(e) = std::fs::remove_file(file.with_extension(format!("db{end}")))
                && e.kind() != std::io::ErrorKind::NotFound
            {
                return Err(e.into());
            }
        }
        std::fs::rename(restoring, file)?;
        crate::store::sync_dir(data)?;
    }
    eprintln!("WavePost {version} did not work here. The version before goes on with everything it had.");
    *state = State {
        now: state.before.take(),
        failed: Some(Failed { version: version.clone(), at: now() }),
        by: state.by.take(),
        ..State::default()
    };
    state.write(data)?;
    let _ = std::fs::remove_dir_all(place(data, &version));
    Ok(())
}

/// The old program would put its own copy of the database back after an interrupted
/// migration. Commit this decision before a connection or a queue can accept new work.
pub(crate) fn before_connect(data: &Path) -> Result<()> {
    let state = State::read(data)?;
    if state.trying && state.copies && state.now.as_deref() == Some(running()) {
        settle(data, state).context("Cannot confirm the database update before connecting")?;
    }
    Ok(())
}

/// True when the numbers of the previous version have to reconnect first, which `watch` waits for.
pub fn is_ready(data: &Path) -> bool {
    if !data.join(FOLDER).exists() {
        return false;
    }
    let Ok(state) = State::read(data) else {
        tracing::warn!("The update state could not be read. The previous program and backup have been kept.");
        return false;
    };
    let waits = state.trying && !state.copies && !state.connected.is_empty() && state.now.as_deref() == Some(running());
    if !waits && let Err(e) = settle(data, state) {
        tracing::warn!("The update folder could not be tidied: {e:#}");
    }
    waits
}

/// Waits until the numbers that were connected before the update are connected again. If one stays away, the version
/// before goes on.
pub async fn watch(core: Weak<Core>) {
    let until = Instant::now() + waits(PATIENCE, 20);
    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let Some(core) = core.upgrade() else { return };
        let data = &core.store.folder;
        let Ok(mut state) = State::read(data) else { return };
        if !state.trying || state.now.as_deref() != Some(running()) {
            return;
        }
        // A number that was removed or stopped since is not missed.
        let away = core.devices().await.map(|all| {
            all.iter()
                .filter(|d| !matches!(d.state, "logged_in" | "stopped") && state.connected.contains(&d.id))
                .count()
        });
        if matches!(away, Ok(0)) {
            if let Err(e) = settle(data, state) {
                tracing::warn!("The update could not be confirmed: {e:#}");
                continue;
            }
            return;
        }
        if Instant::now() < until {
            continue;
        }
        let away = away.map_or_else(|_| "The".into(), |n| format!("{n} of {}", state.connected.len()));
        tracing::warn!("{away} numbers did not connect again with WavePost {}.", running());
        if let Err(e) = go_back(data, &mut state) {
            tracing::error!(error = %e, "The previous version could not be restored");
            return;
        }
        core.again.notify_one();
        return;
    }
}

fn settle(data: &Path, mut state: State) -> Result<()> {
    let folder = data.join(FOLDER);
    let mut previous = None;
    if state.now.as_deref() == Some(running()) && state.trying {
        previous = Some(state.before.take().map_or_else(|| "The one before".into(), |v| format!("WavePost {v}")));
        state = State { now: state.now, ..State::default() };
    } else if state.now.as_deref().is_some_and(|version| newer(running(), version)) {
        // Somebody updated the program itself, for example with a newer image.
        state = State::default();
    }
    state.write(data)?;
    if let Some(before) = previous {
        tracing::info!("Updated to WavePost {}. {before} is not needed any more.", running());
    }
    let kept = [state.now.as_deref(), state.before.as_deref(), Some(STATE)];
    for file in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
        if !kept.contains(&file.file_name().to_str()) {
            let _ = std::fs::remove_file(file.path()).or_else(|_| std::fs::remove_dir_all(file.path()));
        }
    }
    Ok(())
}

/// The last thing before the new version starts, when nothing works with the data any more.
fn copy_first(data: &Path) -> Result<()> {
    let state = State::read(data)?;
    if state.trying && !state.started && state.copies {
        copy(&former::database(data)?, &data.join(FOLDER).join(COPY))?;
    }
    Ok(())
}

/// A database as it is at this moment, also while somebody writes to it.
fn copy(from: &Path, to: &Path) -> Result<()> {
    let temporary = to.with_extension("db.new");
    let _ = std::fs::remove_file(&temporary);
    let open = Connection::open_with_flags(from, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    open.busy_timeout(Duration::from_secs(20))?;
    open.execute("VACUUM INTO ?1", [temporary.to_string_lossy()])?;
    std::fs::File::options().write(true).open(&temporary)?.sync_all()?;
    std::fs::rename(temporary, to)?;
    if let Some(parent) = to.parent() {
        crate::store::sync_dir(parent)?;
    }
    Ok(())
}

fn tables(database: &Path) -> Result<i64> {
    let open = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    Ok(open.query_row("PRAGMA user_version", [], |r| r.get(0))?)
}

/// `wavepost check FOLDER`, which the version before asks of a new one: whether it can work with this copy of the data and with
/// the settings.
pub async fn opens(folder: &Path) -> Result<()> {
    crate::settings::server(false, "", "")?;
    crate::store::Store::open(&former::database(folder)?)?;
    crate::engine::linked::Linked::open(&folder.join(SESSIONS)).await?;
    Ok(())
}

async fn fetch(client: &reqwest::Client, at: &str, name: &str) -> Result<Vec<u8>> {
    let mut answer = client.get(format!("{at}/{name}")).send().await?;
    ensure!(answer.status().is_success(), "{name} could not be fetched, the answer was {}", answer.status());
    let mut all = Vec::new();
    while let Some(more) = answer.chunk().await? {
        ensure!(all.len() + more.len() <= LARGEST, "{name} is too large");
        all.extend_from_slice(&more);
    }
    Ok(all)
}

/// The program out of its archive.
fn unpack(archive: &[u8], name: &str) -> Result<Vec<u8>> {
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(archive).take(LARGEST as u64));
    let wanted = format!("{name}/{PROGRAM}");
    for file in archive.entries()? {
        let mut file = file?;
        if file.path()?.to_str() == Some(&wanted) {
            let mut all = Vec::new();
            file.read_to_end(&mut all)?;
            return Ok(all);
        }
    }
    bail!("there is no program in {name}.tar.gz")
}

fn client(release: &Release) -> Result<(reqwest::Client, String)> {
    let client = crate::tls::client(crate::tls::trusting())
        .timeout(Duration::from_secs(600))
        .connect_timeout(Duration::from_secs(20))
        .user_agent("WavePost")
        .build()?;
    Ok((client, release.page.replacen("/releases/tag/", "/releases/download/", 1)))
}

/// The list of files in a release and its signature, which is ours.
async fn list(client: &reqwest::Client, at: &str) -> Result<(String, String)> {
    let (sums, seal) = tokio::try_join!(fetch(client, at, SUMS), fetch(client, at, SEAL))?;
    let (sums, seal) = (String::from_utf8(sums)?, String::from_utf8(seal)?);
    is_ours(sums.as_bytes(), &seal, &signers()).context("the list of files is not signed by us")?;
    Ok((sums, seal))
}

/// Whether nothing but following WhatsApp lies between this version and the release with this list.
fn follows(sums: &str, version: &str) -> bool {
    let file = |l: &str| l.split_once("  ").map(|(_, file)| file.to_owned());
    let after = |file: String| Some(file.strip_prefix(FOLLOWS)?.strip_suffix(".txt")?.to_owned());
    sums.lines().filter_map(file).filter_map(after).any(|after| after == version || newer(version, &after))
}

/// How long something waits. A test build may be told to be quick, and a release never.
fn waits(usual: Duration, times: u32) -> Duration {
    let told = cfg!(debug_assertions).then(|| std::env::var("TRY_SOON").ok()?.parse().ok()).flatten();
    told.map_or(usual, |ms| Duration::from_millis(ms) * times)
}

/// Everything up to the moment the new version can start. Nothing that runs is touched. With `same_tables` a version that
/// changes the tables of the database is refused.
async fn prepare(data: &Path, release: &Release, same_tables: bool) -> Result<()> {
    let version = &release.version;
    let name = name_of(version)?;
    let (client, at) = client(release)?;
    let archive = format!("{name}.tar.gz");
    let ((sums, seal), packed) = tokio::try_join!(list(&client, &at), fetch(&client, &at, &archive))?;
    ensure!(hex::encode(Sha256::digest(&packed)) == sum_of(&sums, &archive)?, "{archive} is not the file we signed");

    let folder = place(data, version);
    let trial = folder.join("trial");
    let (into, from) = (trial.clone(), data.to_owned());
    let written = tokio::task::spawn_blocking(move || {
        let program = unpack(&packed, &name)?;
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&into)?;
        std::fs::write(folder.join(SUMS), sums)?;
        std::fs::write(folder.join(SEAL), seal)?;
        std::fs::write(folder.join(PROGRAM), program)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(folder.join(PROGRAM), std::fs::Permissions::from_mode(0o755))?;
            // Copies of all chats lie here for a moment.
            std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700))?;
        }
        for name in [DATABASE, SESSIONS] {
            let file = former::place(&from, name)?;
            if file.exists() {
                copy(&file, &into.join(name))?;
            }
        }
        anyhow::Ok(())
    });
    written.await??;
    let program = is_whole(data, version)?;
    // Until it has shown that it works with the copy.
    let mut state = State::read(data)?;
    state.refused = Some(version.clone());
    state.write(data)?;
    let run = tokio::process::Command::new(&program).arg("check").arg(&trial).kill_on_drop(true).output();
    let ended = match tokio::time::timeout(TRIAL, run).await.context("it did not open a copy of your data in time")? {
        Ok(ended) => ended,
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            bail!("no program may run from the data folder. Update the way you installed WavePost")
        }
        Err(e) => return Err(e.into()),
    };
    let said = String::from_utf8_lossy(&ended.stderr);
    let last = said.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("it ended without a word");
    ensure!(ended.status.success(), "it cannot work with a copy of your data: {last}");
    let copies = tables(&trial.join(DATABASE))? != tables(&former::database(data)?)?;
    ensure!(!(same_tables && copies), "it changes the tables of the database, which waits for the button");
    std::fs::remove_dir_all(&trial)?;
    let before = state.now.filter(|before| before == running());
    let by = std::env::current_exe().ok();
    State { now: Some(version.clone()), before, trying: true, copies, by, ..State::default() }.write(data)
}

/// Installs a release that nobody has to press a button for, at a quiet moment.
pub(crate) async fn alone(core: Weak<Core>) {
    let mut turn: Option<(String, Instant)> = None;
    loop {
        tokio::time::sleep(waits(Duration::from_secs(60), 1)).await;
        let Some(core) = core.upgrade() else { return };
        let Some(release) = core.update() else { continue };
        let at = match &turn {
            Some((version, at)) if *version == release.version => *at,
            _ => {
                let mut some = [0; 2];
                let _ = aws_lc_rs::rand::fill(&mut some);
                let at = Instant::now() + waits(SPREAD, 1).mul_f64(f64::from(u16::from_be_bytes(some)) / 65_535.0);
                turn = Some((release.version.clone(), at));
                at
            }
        };
        if Instant::now() < at || !core.is_quiet().await {
            continue;
        }
        match core.renew_alone(&release).await {
            Ok(true) => return,
            Ok(false) => {}
            Err(e) => tracing::warn!("{}", e.message),
        }
        turn = Some((release.version, Instant::now() + waits(DAY, 1)));
    }
}

impl Core {
    /// Fetches and tries the newest release. After this the program has to start again.
    pub async fn renew(&self) -> Result<Release, ApiError> {
        if kind().is_none() || self.settings.releases.is_none() {
            let text = "This WavePost cannot update itself. Update it the way you installed it.";
            return Err(ApiError::new(409, "UPDATE_NOT_HERE", text));
        }
        let Ok(_only) = self.renewing.try_lock() else {
            return Err(ApiError::new(409, "UPDATE_RUNS", "An update is on its way already."));
        };
        self.look_for_update().await;
        let Some(release) = self.update() else {
            return Err(ApiError::new(409, "UPDATE_NONE", "No newer version is known. This is the newest one."));
        };
        self.install(&release, false).await?;
        self.remember_connected().await?;
        Ok(release)
    }

    /// The same without anybody who asked for it. False when this release is not one to take alone.
    async fn renew_alone(&self, release: &Release) -> Result<bool, ApiError> {
        let Ok(_only) = self.renewing.try_lock() else { return Ok(false) };
        let state = State::read(&self.store.folder)?;
        let tried = [state.refused.as_deref(), state.failed.as_ref().map(|f| f.version.as_str())];
        if tried.contains(&Some(release.version.as_str())) {
            return Ok(false);
        }
        let follows_only = self.settings.alone == Alone::WhatsApp;
        if follows_only {
            let (client, at) = client(release)?;
            if !follows(&list(&client, &at).await?.0, running()) {
                return Ok(false);
            }
        }
        self.install(release, follows_only).await?;
        // Fetching it took a while, and somebody may have called since.
        while !self.is_quiet().await {
            tokio::time::sleep(waits(Duration::from_secs(5), 1)).await;
        }
        self.remember_connected().await?;
        tracing::info!("WavePost {} takes over now, by itself. What is new: {}", release.version, release.page);
        self.again.notify_one();
        Ok(true)
    }

    async fn connected(&self) -> Result<Vec<String>, ApiError> {
        Ok(self.devices().await?.into_iter().filter(|d| d.state == "logged_in").map(|d| d.id).collect())
    }

    async fn remember_connected(&self) -> Result<(), ApiError> {
        let mut state = State::read(&self.store.folder)?;
        state.connected = self.connected().await?;
        Ok(state.write(&self.store.folder)?)
    }

    /// Nobody is on the phone, and no message is on its way or due.
    async fn is_quiet(&self) -> bool {
        let Ok(connected) = self.connected().await else { return false };
        let connected = serde_json::json!(connected).to_string();
        let sql = "SELECT NOT EXISTS (SELECT 1 FROM calls WHERE state IN ('ringing', 'answered') AND ended_at IS NULL
                    AND started_at > unixepoch() - 14400)
                AND NOT EXISTS (SELECT 1 FROM messages WHERE from_me = 1 AND state IN (0, 1)
                    AND not_before <= unixepoch() AND device_id IN (SELECT value FROM json_each(?1)))";
        self.store.read_now(|c| c.query_row(sql, [&connected], |r| r.get(0))).unwrap_or(false)
    }

    async fn install(&self, release: &Release, same_tables: bool) -> Result<(), ApiError> {
        let data = &self.store.folder;
        let size = |name: &str| {
            let about = former::place(data, name).ok().and_then(|file| std::fs::metadata(file).ok());
            about.map_or(0, |about| about.len())
        };
        // The copy to try with, the one to go back to, and the program.
        let wanted = 2 * size(DATABASE) + size(SESSIONS) + (200 << 20);
        let free = crate::system::disk(data).map_or(u64::MAX, |d| d.free);
        if free < wanted {
            let text = format!(
                "An update needs {} MB of free disk space for a moment, and {} are left.",
                wanted >> 20,
                free >> 20
            );
            return Err(ApiError::new(507, "DISK_FULL", text));
        }
        if let Err(e) = prepare(data, release, same_tables).await {
            tracing::warn!("WavePost {} was not installed: {e:#}", release.version);
            let _ = std::fs::remove_dir_all(place(data, &release.version));
            let text = format!("WavePost {} was not installed, and nothing was changed: {e:#}.", release.version);
            return Err(ApiError::new(502, "UPDATE_FAILED", text));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Made with `ssh-keygen -Y sign -n file`, and a key that signs nothing else.
    const SIGNER: &str = include_str!("../tests/release/try-signers");
    const TEXT: &[u8] = include_bytes!("../tests/release/signed.txt");
    const GOOD: &str = include_str!("../tests/release/signed.txt.sig");

    #[test]
    fn only_what_we_signed_is_ours() {
        is_ours(TEXT, GOOD, SIGNER).unwrap();
        let no = |text: &[u8], seal: &str, signers: &str| is_ours(text, seal, signers).unwrap_err().to_string();
        assert_eq!(no(b"other", GOOD, SIGNER), "the signature does not fit");
        assert_eq!(no(TEXT, GOOD, SIGNERS), "somebody else signed it");
        for broken in ["", "-----BEGIN SSH SIGNATURE-----\nU1NIU0lH\n-----END SSH SIGNATURE-----", "????"] {
            assert!(is_ours(TEXT, broken, SIGNER).is_err(), "{broken}");
        }
        // Cut off anywhere, it is refused and nothing falls over.
        let inside: String = GOOD.lines().filter(|l| !l.starts_with('-')).collect();
        for end in (0..inside.len()).step_by(4) {
            assert!(is_ours(TEXT, &inside[..end], SIGNER).is_err());
        }
    }

    #[test]
    fn a_release_says_from_which_version_on_it_only_follows_whatsapp() {
        let sums = "00  wavepost-1.4.2-linux-amd64.tar.gz\n00  follows-whatsapp-after-1.4.0.txt\n";
        assert!(follows(sums, "1.4.0") && follows(sums, "1.4.1"));
        assert!(!follows(sums, "1.3.9"), "what came with 1.4.0 is more than following");
        for odd in ["", "00  follows-whatsapp-after-.txt\n", "follows-whatsapp-after-1.4.0.txt\n"] {
            assert!(!follows(odd, "1.4.0"), "{odd}");
        }
    }

    #[test]
    fn what_a_version_before_this_one_wrote_down_is_still_read() {
        let data = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(data.path().join(FOLDER)).unwrap();
        let old = r#"{"now":"1.3.1","before":null,"trying":true,"started":true,"copies":false,"failed":null}"#;
        std::fs::write(data.path().join(FOLDER).join(STATE), old).unwrap();
        let state = State::read(data.path()).unwrap();
        assert!(state.now.as_deref() == Some("1.3.1") && state.trying && state.connected.is_empty());
    }

    #[test]
    fn a_program_that_was_changed_does_not_run() {
        let data = tempfile::tempdir().unwrap();
        assert!(successor(data.path(), true).unwrap().is_none());
        let folder = place(data.path(), "99.0.0");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(PROGRAM), "#!/bin/sh\n").unwrap();
        std::fs::write(folder.join(SUMS), TEXT).unwrap();
        std::fs::write(folder.join(SEAL), GOOD).unwrap();
        State { now: Some("99.0.0".into()), ..State::default() }.write(data.path()).unwrap();
        assert!(successor(data.path(), true).unwrap().is_none(), "the key of the tests is not ours");
        // An older one in the folder is not wanted either, after somebody took a newer image.
        State { now: Some("0.0.1".into()), ..State::default() }.write(data.path()).unwrap();
        assert!(successor(data.path(), true).unwrap().is_none());
        is_ready(data.path());
        assert!(!folder.exists());
    }

    #[tokio::test]
    async fn a_migration_is_confirmed_before_the_first_number_connects() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let data = dir.path();
        let folder = data.join(FOLDER);
        std::fs::create_dir(&folder)?;
        let store = crate::store::Store::open(&data.join(DATABASE))?;
        let engine = std::sync::Arc::new(crate::engine::fake::Fake::default());
        store
            .write(|c| {
                c.execute(
            "INSERT INTO devices (id, session, jid, created_at) VALUES ('shop', 1, '15550000001@s.whatsapp.net', 0)",
            [],
        )
            })
            .await?;
        copy(&data.join(DATABASE), &folder.join(COPY))?;
        State { now: Some(running().into()), trying: true, copies: true, started: true, ..State::default() }
            .write(data)?;
        let blocked = folder.join(STATE).with_extension("new");
        std::fs::create_dir(&blocked)?;
        assert!(Core::start(store.clone(), engine.clone(), Default::default()).await.is_err());
        assert!(engine.opened.lock().is_empty());
        assert!(State::read(data)?.trying && folder.join(COPY).exists());
        std::fs::remove_dir(blocked)?;
        let gateway = Core::start(store, engine.clone(), Default::default()).await?;
        assert_eq!(engine.opened.lock().get("shop"), Some(&1));
        assert!(!State::read(data)?.trying && !folder.join(COPY).exists());
        assert!(gateway.hang_up().await);
        Ok(())
    }

    #[test]
    fn an_incomplete_update_copy_never_replaces_the_database() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path();
        let file = data.join(DATABASE);
        Connection::open(&file).unwrap().execute_batch("PRAGMA user_version = 42").unwrap();
        let folder = data.join(FOLDER);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(COPY), b"partial").unwrap();
        for started in [true, false] {
            let state = State { now: Some("99.0.0".into()), trying: true, started, copies: true, ..State::default() };
            state.write(data).unwrap();
            if started {
                assert!(successor(data, true).is_err());
                assert!(State::read(data).unwrap().trying);
            } else {
                assert!(did_not_start(data).unwrap());
                assert!(!State::read(data).unwrap().trying);
            }
            assert_eq!(tables(&file).unwrap(), 42);
        }
        std::fs::write(folder.join(STATE), b"{").unwrap();
        assert!(successor(data, true).is_err());
        assert_eq!(std::fs::read(folder.join(STATE)).unwrap(), b"{");
        assert_eq!(tables(&file).unwrap(), 42);
    }

    /// The version before could not read tables of the new one, so it gets back the database of the moment in between.
    #[test]
    fn going_back_brings_the_database_of_before() {
        let dir = tempfile::tempdir().unwrap();
        let (data, file) = (dir.path(), dir.path().join(DATABASE));
        let run = |sql: &str| Connection::open(&file).unwrap().execute_batch(sql).unwrap();
        run("PRAGMA journal_mode = WAL; CREATE TABLE kept (words TEXT); INSERT INTO kept VALUES ('from before');");
        std::fs::create_dir_all(place(data, "99.0.0")).unwrap();
        State {
            now: Some("99.0.0".into()),
            before: Some("98.0.0".into()),
            trying: true,
            copies: true,
            ..State::default()
        }
        .write(data)
        .unwrap();
        copy_first(data).unwrap();
        run("DROP TABLE kept; PRAGMA user_version = 9;");
        let state = State { started: true, ..State::read(data).unwrap() };
        state.write(data).unwrap();
        // The one before it lies in the folder too, and is not whole here, so this program goes on.
        assert!(successor(data, true).unwrap().is_none());
        let words: String =
            Connection::open(&file).unwrap().query_row("SELECT words FROM kept", [], |r| r.get(0)).unwrap();
        assert_eq!((words.as_str(), tables(&file).unwrap()), ("from before", 0));
        let state = State::read(data).unwrap();
        assert_eq!((state.now.as_deref(), state.trying), (Some("98.0.0"), false));
        assert_eq!(failed(data).unwrap().version, "99.0.0");
        assert!(!place(data, "99.0.0").exists());
        assert!(!did_not_start(data).unwrap(), "there is nothing more to take back");
    }
}
