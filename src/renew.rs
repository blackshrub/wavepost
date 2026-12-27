//! The button that updates. It fetches the newest release, checks that we signed it, lets it open a copy of the data, and
//! starts it. The program that Docker or systemd starts stays as it is: a newer one lies in the data folder, and every
//! start hands over to it. One that does not come up is left behind, and the version before goes on.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use rusqlite::{Connection, OpenFlags};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::core::{ApiError, Core, now};
use crate::former;
use crate::update::{newer, running};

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

/// An update that was tried here and did not come up.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Failed {
    pub version: String,
    /// When the version before took over again.
    pub at: i64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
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
}

impl State {
    fn read(data: &Path) -> Self {
        let text = std::fs::read(data.join(FOLDER).join(STATE)).unwrap_or_default();
        serde_json::from_slice(&text).unwrap_or_default()
    }

    fn write(&self, data: &Path) -> Result<()> {
        let to = data.join(FOLDER).join(STATE);
        let new = to.with_extension("new");
        std::fs::write(&new, serde_json::to_vec(self)?)?;
        Ok(std::fs::rename(new, to)?)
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
    State::read(data).failed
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
pub fn successor(data: &Path, starting: bool) -> Option<PathBuf> {
    if !data.join(FOLDER).join(STATE).exists() {
        return None;
    }
    let mut state = State::read(data);
    if starting && state.trying && state.started && state.now.as_deref() != Some(running()) {
        // Docker or systemd started this one again, because the new one ended before it was ready.
        go_back(data, &mut state);
    }
    let version = state.now.clone().filter(|version| newer(version, running()))?;
    let program = match is_whole(data, &version) {
        Ok(program) => program,
        Err(e) => {
            eprintln!("WavePost {version} in the folder \"{FOLDER}\" is left out: {e:#}. {} goes on.", running());
            return None;
        }
    };
    if starting && state.trying {
        state.started = true;
        state.write(data).ok()?;
    }
    Some(program)
}

/// The successor could not even begin. Whether it was an update, which is taken back now.
pub fn did_not_start(data: &Path) -> bool {
    let mut state = State::read(data);
    let trying = state.trying;
    if trying {
        go_back(data, &mut state);
    }
    trying
}

fn go_back(data: &Path, state: &mut State) {
    let version = state.now.take().unwrap_or_default();
    let copy = data.join(FOLDER).join(COPY);
    // Nothing ran since the copy was made but the one that never got ready.
    if state.copies && copy.exists() {
        let put_back = former::database(data).and_then(|file| {
            for end in ["-wal", "-shm"] {
                let _ = std::fs::remove_file(file.with_extension(format!("db{end}")));
            }
            Ok(std::fs::rename(&copy, file)?)
        });
        if let Err(e) = put_back {
            eprintln!("The database of before the update could not be put back, it is {}: {e:#}", copy.display());
        }
    }
    eprintln!("WavePost {version} did not start here. The version before goes on with everything it had.");
    *state = State {
        now: state.before.take(),
        failed: Some(Failed { version: version.clone(), at: now() }),
        ..State::default()
    };
    if let Err(e) = state.write(data) {
        eprintln!("This could not be written down: {e:#}");
    }
    let _ = std::fs::remove_dir_all(place(data, &version));
}

/// The gateway is ready. If it is an update, it stays, and what was kept for going back goes.
pub fn is_ready(data: &Path) {
    let folder = data.join(FOLDER);
    if !folder.exists() {
        return;
    }
    let mut state = State::read(data);
    if state.now.as_deref() == Some(running()) && state.trying {
        let before = state.before.take().map_or_else(|| "The one before".into(), |v| format!("WavePost {v}"));
        tracing::info!("Updated to WavePost {}. {before} is not needed any more.", running());
        state = State { now: state.now, ..State::default() };
    } else if state.now.as_deref().is_some_and(|version| newer(running(), version)) {
        // Somebody updated the program itself, for example with a newer image.
        state = State::default();
    }
    let kept = [state.now.as_deref(), state.before.as_deref(), Some(STATE)];
    for file in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
        if !kept.contains(&file.file_name().to_str()) {
            let _ = std::fs::remove_file(file.path()).or_else(|_| std::fs::remove_dir_all(file.path()));
        }
    }
    if let Err(e) = state.write(data) {
        tracing::warn!("The folder {} could not be tidied: {e:#}", folder.display());
    }
}

/// The last thing before the new version starts, when nothing works with the data any more.
pub fn copy_first(data: &Path) -> Result<()> {
    let state = State::read(data);
    if state.trying && !state.started && state.copies {
        copy(&former::database(data)?, &data.join(FOLDER).join(COPY))?;
    }
    Ok(())
}

/// A database as it is at this moment, also while somebody writes to it.
fn copy(from: &Path, to: &Path) -> Result<()> {
    let _ = std::fs::remove_file(to);
    let open = Connection::open_with_flags(from, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    open.busy_timeout(Duration::from_secs(20))?;
    open.execute("VACUUM INTO ?1", [to.to_string_lossy()])?;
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

/// Everything up to the moment the new version can start. Nothing that runs is touched.
async fn prepare(data: &Path, release: &crate::update::Release) -> Result<()> {
    let version = &release.version;
    let name = name_of(version)?;
    let at = release.page.replacen("/releases/tag/", "/releases/download/", 1);
    let client = crate::tls::client(crate::tls::trusting())
        .timeout(Duration::from_secs(600))
        .connect_timeout(Duration::from_secs(20))
        .user_agent("WavePost")
        .build()?;
    let archive = format!("{name}.tar.gz");
    let (sums, seal, packed) =
        tokio::try_join!(fetch(&client, &at, SUMS), fetch(&client, &at, SEAL), fetch(&client, &at, &archive))?;
    let (sums, seal) = (String::from_utf8(sums)?, String::from_utf8(seal)?);
    is_ours(sums.as_bytes(), &seal, &signers()).context("the list of files is not signed by us")?;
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
    std::fs::remove_dir_all(&trial)?;
    let before = State::read(data).now.filter(|before| before == running());
    State { now: Some(version.clone()), before, trying: true, copies, ..State::default() }.write(data)
}

impl Core {
    /// Fetches and tries the newest release. After this the program has to start again.
    pub async fn renew(&self) -> Result<crate::update::Release, ApiError> {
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
        if let Err(e) = prepare(data, &release).await {
            tracing::warn!("WavePost {} was not installed: {e:#}", release.version);
            let _ = std::fs::remove_dir_all(place(data, &release.version));
            let text = format!("WavePost {} was not installed, and nothing was changed: {e:#}.", release.version);
            return Err(ApiError::new(502, "UPDATE_FAILED", text));
        }
        Ok(release)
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
    fn a_program_that_was_changed_does_not_run() {
        let data = tempfile::tempdir().unwrap();
        assert!(successor(data.path(), true).is_none());
        let folder = place(data.path(), "99.0.0");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(PROGRAM), "#!/bin/sh\n").unwrap();
        std::fs::write(folder.join(SUMS), TEXT).unwrap();
        std::fs::write(folder.join(SEAL), GOOD).unwrap();
        State { now: Some("99.0.0".into()), ..State::default() }.write(data.path()).unwrap();
        assert!(successor(data.path(), true).is_none(), "the key of the tests is not ours");
        // An older one in the folder is not wanted either, after somebody took a newer image.
        State { now: Some("0.0.1".into()), ..State::default() }.write(data.path()).unwrap();
        assert!(successor(data.path(), true).is_none());
        is_ready(data.path());
        assert!(!folder.exists());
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
        let state = State { started: true, ..State::read(data) };
        state.write(data).unwrap();
        // The one before it lies in the folder too, and is not whole here, so this program goes on.
        assert!(successor(data, true).is_none());
        let words: String =
            Connection::open(&file).unwrap().query_row("SELECT words FROM kept", [], |r| r.get(0)).unwrap();
        assert_eq!((words.as_str(), tables(&file).unwrap()), ("from before", 0));
        let state = State::read(data);
        assert_eq!((state.now.as_deref(), state.trying), (Some("98.0.0"), false));
        assert_eq!(failed(data).unwrap().version, "99.0.0");
        assert!(!place(data, "99.0.0").exists());
        assert!(!did_not_start(data), "there is nothing more to take back");
    }
}
