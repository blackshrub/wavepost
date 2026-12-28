//! `wavepost bench` measures on the computer it runs on what docs/comparison.md says: this program, or another gateway
//! in Docker. The other gateways and their settings are those of bench/gateways, and the kill test is bench/crash.mjs.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, anyhow, bail, ensure};
use reqwest::{Client, Method, StatusCode};
use serde_json::{Map, Value, json};
use tokio::process::{Child, Command};
use tokio::time::{Instant, sleep, sleep_until, timeout};

use crate::cli::grouped;
use crate::outbox::{ACCEPTED, QUEUED, SENDING};

const HELP: &str = "Measure on this computer how fast a gateway is and what it needs

  wavepost bench                 This WavePost: first answer, memory, speed, and what is lost when it is killed again
                                 and again. It works in a folder of its own with practice numbers, so nothing is sent
  wavepost bench <gateway>       Another gateway, started in Docker with an empty database and removed afterwards:
                                 {names}
  wavepost bench --compose <file> --url <address> [--header \"name: value\"]
                                 The gateway of a Compose file. The address is one that needs the key, such as
                                 http://127.0.0.1:8080/devices, and the header holds the key. It uses the settings in
                                 that file, so take out the address of every database you work with

  --json                         For programs
  --messages <n>, --kills <n>    How large the kill test is (10000 messages, 20 kills)
  --rest <seconds>               How long a gateway rests before its memory is read (20)";

/// Practice numbers, chats for each, and connections that stay open. As in bench/practice.mjs.
const NUMBERS: u32 = 40;
const PEOPLE: u32 = 25;
const CONNECTIONS: u32 = 32;

/// How a gateway of bench/gateways/field.yml is asked for its list of devices. A test compares it with field.mjs.
struct Known {
    name: &'static str,
    port: u16,
    post: bool,
    route: &'static str,
    header: (&'static str, &'static str),
    /// It refuses everything with 503 until it is registered online, so that refusal is its first answer.
    registers: bool,
    /// What has to run first, and the command that says when it does.
    helpers: &'static [(&'static str, &'static [&'static str])],
}

const fn known(name: &'static str, port: u16, route: &'static str, header: (&'static str, &'static str)) -> Known {
    Known { name, port, post: false, route, header, registers: false, helpers: &[] }
}

const KNOWN: &[Known] = &[
    known("gowa", 3000, "/devices", ("authorization", "Basic YmVuY2g6YmVuY2gtcGFzc3dvcmQ=")),
    known("wuzapi", 8080, "/admin/users", ("authorization", "bench-password")),
    Known {
        registers: true,
        helpers: &[
            ("evolution-postgres", &["pg_isready", "-h", "127.0.0.1", "-U", "evolution"]),
            ("evolution-redis", &["redis-cli", "ping"]),
        ],
        ..known("evolution", 8080, "/instance/fetchInstances", ("apikey", "bench-password"))
    },
    Known {
        registers: true,
        helpers: &[("evolution-go-postgres", &["pg_isready", "-h", "127.0.0.1", "-U", "postgres"])],
        ..known("evolution-go", 4000, "/instance/all", ("apikey", "bench-password"))
    },
    known("waha", 3000, "/api/sessions?all=true", ("x-api-key", "bench-password")),
    known("waha-gows", 3000, "/api/sessions?all=true", ("x-api-key", "bench-password")),
    known("openwa", 2785, "/api/sessions", ("x-api-key", "bench-password-bench-password-bench-password")),
    known("waxum", 3451, "/api/v1/sessions", ("authorization", "Bearer bench-password")),
    Known { post: true, ..known("wppconnect", 21465, "/api/show-all-sessions", ("x-secret-key", "bench-password")) },
];

/// The name people know it by, where field.yml has a shorter one.
fn shown(name: &str) -> &str {
    if name == "evolution" { "evolution-api" } else { name }
}

#[derive(Default)]
struct Wish {
    gateway: Option<String>,
    compose: Option<PathBuf>,
    url: Option<String>,
    header: Option<String>,
    json: bool,
    messages: u32,
    kills: u32,
    rest: u32,
}

fn read(args: &[String]) -> Result<Wish> {
    let mut wish = Wish { messages: 10_000, kills: 20, rest: 20, ..Wish::default() };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut next = || args.next().cloned().with_context(|| format!("{arg} needs a value after it"));
        let number = |text: String| text.parse::<u32>().with_context(|| format!("{arg} needs a number, not {text}"));
        match arg.as_str() {
            "--json" => wish.json = true,
            "--compose" => wish.compose = Some(next()?.into()),
            "--url" => wish.url = Some(next()?),
            "--header" => wish.header = Some(next()?),
            "--messages" => wish.messages = number(next()?)?.max(1),
            "--kills" => wish.kills = number(next()?)?,
            "--rest" => wish.rest = number(next()?)?,
            name if !name.starts_with('-') && wish.gateway.is_none() => wish.gateway = Some(name.to_owned()),
            other => bail!("wavepost bench does not know {other}. `wavepost bench --help` says what it knows"),
        }
    }
    ensure!(wish.gateway.is_none() || wish.compose.is_none(), "Give a name or --compose, not both");
    ensure!(wish.compose.is_some() == wish.url.is_some(), "--compose and --url belong together");
    Ok(wish)
}

/// What was measured, in the order in which it is shown. A null is something that could not be measured here.
struct Report {
    gateway: String,
    rows: Vec<(&'static str, &'static str, Value)>,
    notes: Vec<String>,
}

impl Report {
    fn new(gateway: String) -> Self {
        Self { gateway, rows: Vec::new(), notes: Vec::new() }
    }

    fn add(&mut self, key: &'static str, label: &'static str, value: impl Into<Value>) {
        self.rows.push((key, label, value.into()));
    }

    fn note(&mut self, note: impl Into<String>) {
        self.notes.push(note.into());
    }

    fn json(&self) -> Value {
        let mut all = Map::from_iter([("gateway".into(), json!(self.gateway)), ("machine".into(), json!(machine()))]);
        all.extend(self.rows.iter().map(|(key, _, value)| ((*key).to_owned(), value.clone())));
        all.insert("notes".into(), json!(self.notes));
        Value::Object(all)
    }

    fn table(&self) -> String {
        let mut out = format!("{} on this computer: {}\n\n", self.gateway, machine());
        for (key, label, value) in &self.rows {
            let value = match value {
                Value::Null => "not measured".to_owned(),
                Value::Bool(yes) => if *yes { "yes" } else { "no" }.to_owned(),
                n if key.ends_with("_seconds") => format!("{:.2} s", n.as_f64().unwrap_or_default()),
                n if key.ends_with("_mb") => format!("{:.0} MB", n.as_f64().unwrap_or_default()),
                n => grouped(n.as_u64().unwrap_or_default() as usize),
            };
            out += &format!("  {label:<38}{value:>12}\n");
        }
        for note in &self.notes {
            out += &format!("\n{note}\n");
        }
        out
    }
}

/// The computer in a few words, because a number means nothing without it.
fn machine() -> String {
    let line = |file: &str, name: &str| {
        let text = std::fs::read_to_string(file).ok()?;
        let line = text.lines().find(|line| line.starts_with(name))?;
        Some(line.split_once(':')?.1.trim().to_owned())
    };
    let memory = line("/proc/meminfo", "MemTotal").and_then(|m| m.trim_end_matches(" kB").parse::<u64>().ok());
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let mut words: Vec<String> = line("/proc/cpuinfo", "model name").into_iter().collect();
    words.push(format!("{cores} {}", if cores == 1 { "core" } else { "cores" }));
    words.extend(memory.map(|kb| format!("{} GB of memory", kb.div_ceil(1 << 20))));
    words.push(format!("{} {}", std::env::consts::OS, std::env::consts::ARCH));
    words.join(", ")
}

/// The memory of one process in MB. A page that several processes use counts for each with its share only.
fn memory(process: u32) -> Option<f64> {
    let text = std::fs::read_to_string(format!("/proc/{process}/smaps_rollup")).ok()?;
    let kb: f64 = text.lines().find_map(|l| l.strip_prefix("Pss:"))?.trim().trim_end_matches(" kB").parse().ok()?;
    Some(kb / 1024.0)
}

fn tenth(n: f64) -> f64 {
    (n * 10.0).round() / 10.0
}

/// A folder that goes when the measuring is over.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Result<Self> {
        // The container of WavePost has no folder for temporary files, only the one for its data.
        let above = Some(std::env::temp_dir()).filter(|t| t.is_dir()).unwrap_or_else(crate::cli::data);
        let folder = above.join(format!("wavepost-bench-{}", uuid::Uuid::new_v4().simple()));
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut make = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
        make.create(&folder).with_context(|| format!("make the folder {}", folder.display()))?;
        Ok(Self(folder))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One route that needs a key.
#[derive(Clone)]
struct Route {
    http: Client,
    method: Method,
    url: String,
    header: Option<(String, String)>,
}

impl Route {
    async fn ask(&self) -> Result<StatusCode> {
        let mut request = self.http.request(self.method.clone(), &self.url);
        if let Some((name, value)) = &self.header {
            request = request.header(name, value);
        }
        if self.method == Method::POST {
            request = request.json(&json!({}));
        }
        let answer = request.send().await?;
        let status = answer.status();
        answer.bytes().await?;
        Ok(status)
    }

    /// Waits for the first answer that is not a failure. With `refusal` a 503 is one too.
    async fn first(&self, refusal: bool, patience: Duration) -> Result<StatusCode> {
        let mut last = "nothing answered".to_owned();
        let asking = async {
            loop {
                match self.ask().await {
                    Ok(status) if status.is_success() || refusal && status == 503 => return status,
                    Ok(status) => last = format!("the last answer was {status}"),
                    Err(_) => {}
                }
                sleep(Duration::from_millis(5)).await;
            }
        };
        let answer = timeout(patience, asking).await;
        answer.map_err(|_| anyhow!("{} did not answer in {} seconds: {last}", self.url, patience.as_secs()))
    }

    /// Answers per second over 16 connections that stay open, for three seconds.
    async fn rate(&self) -> Result<u64> {
        const SECONDS: u32 = 3;
        let end = Instant::now() + Duration::from_secs(SECONDS.into());
        let mut asking = tokio::task::JoinSet::new();
        for _ in 0..16 {
            let route = self.clone();
            asking.spawn(async move {
                let mut answers = 0;
                while Instant::now() < end {
                    let status = route.ask().await?;
                    ensure!(status.is_success(), "{} answered {status} under load", route.url);
                    answers += 1;
                }
                Ok::<u64, anyhow::Error>(answers)
            });
        }
        let answers: Result<Vec<u64>> = asking.join_all().await.into_iter().collect();
        Ok(answers?.iter().sum::<u64>() / u64::from(SECONDS))
    }
}

fn client() -> Result<Client> {
    let http = crate::tls::client(crate::tls::accepting_anything()).no_proxy();
    Ok(http.timeout(Duration::from_secs(10)).build()?)
}

/// A second copy of this program with practice numbers, in an empty folder.
struct Own {
    child: Child,
    folder: Folder,
    base: String,
    route: Route,
}

impl Own {
    /// Starts it for the first time and says how long the first answer took.
    async fn start() -> Result<(Self, Duration)> {
        let folder = Folder::new()?;
        // Below the ports that the system gives to programs that call, so that nobody takes it between two starts.
        let mut any = std::iter::repeat_with(|| 20_000 + (uuid::Uuid::new_v4().as_u128() % 12_000) as u16);
        let port = any.find(|port| std::net::TcpListener::bind(("127.0.0.1", *port)).is_ok()).unwrap_or(20_000);
        let base = format!("http://127.0.0.1:{port}");
        let began = Instant::now();
        let child = Self::spawn(&folder.0, port)?;
        let route = Route { http: client()?, method: Method::GET, url: format!("{base}/v1/devices"), header: None };
        let mut own = Self { child, folder, base, route };
        own.answers().await?;
        Ok((own, began.elapsed()))
    }

    fn spawn(folder: &Path, port: u16) -> Result<Child> {
        // Not one setting of the gateway that may run here, such as its database or its webhooks.
        const KEPT: [&str; 7] = ["PATH", "HOME", "TMPDIR", "TEMP", "TMP", "SYSTEMROOT", "USERPROFILE"];
        let kept = std::env::vars_os().filter(|(name, _)| KEPT.iter().any(|k| name.eq_ignore_ascii_case(k)));
        let mut program = Command::new(std::env::current_exe()?);
        program.arg("--demo").env_clear().envs(kept);
        program.env("WAVEPOST_DATA", folder).env("WAVEPOST_LISTEN", format!("127.0.0.1:{port}"));
        program.env("WAVEPOST_LOG", "error").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        program.kill_on_drop(true).spawn().context("start a second copy of this program")
    }

    async fn answers(&mut self) -> Result<()> {
        let Self { child, folder, route, .. } = self;
        let secret = folder.0.join("api-key");
        let reading = async {
            while route.header.is_none() {
                let key = std::fs::read_to_string(&secret).unwrap_or_default();
                if !key.trim().is_empty() {
                    route.header = Some(("authorization".into(), format!("Bearer {}", key.trim())));
                }
                sleep(Duration::from_millis(5)).await;
            }
            route.first(false, Duration::from_secs(60)).await
        };
        tokio::select! {
            answer = reading => answer.map(|_| ()),
            ended = child.wait() => bail!("The second copy of this program did not start: {}", ended?),
        }
    }

    /// SIGKILL gives it no chance to finish anything. Says how long it was away.
    async fn kill_and_start(&mut self) -> Result<Duration> {
        self.child.kill().await?;
        let began = Instant::now();
        let port: u16 = self.base.rsplit(':').next().and_then(|p| p.parse().ok()).context("its port")?;
        self.child = Self::spawn(&self.folder.0, port)?;
        self.answers().await?;
        Ok(began.elapsed())
    }

    async fn call(&self, method: Method, route: &str, body: Value) -> Result<Value> {
        let (name, value) = self.route.header.as_ref().context("the key")?;
        let mut request = self.route.http.request(method, format!("{}{route}", self.base)).header(name, value);
        if !body.is_null() {
            request = request.json(&body);
        }
        Ok(request.send().await?.error_for_status()?.json().await?)
    }

    /// Links the practice numbers. New chats are not slowed down, because that is another promise.
    async fn link(&self) -> Result<()> {
        for d in 0..NUMBERS {
            self.call(Method::POST, "/v1/devices", json!({ "id": format!("d{d}") })).await?;
            let settings = json!({ "new_chats_per_minute": 0, "new_chats_per_day": 0 });
            self.call(Method::PATCH, &format!("/v1/devices/d{d}/settings"), settings).await?;
            self.call(Method::GET, &format!("/v1/devices/d{d}/qr"), Value::Null).await?;
        }
        let linked = async {
            loop {
                let devices = self.call(Method::GET, "/v1/devices", Value::Null).await?;
                if devices.as_array().is_some_and(|all| all.iter().all(|d| d["state"] == "logged_in")) {
                    return Ok::<(), anyhow::Error>(());
                }
                sleep(Duration::from_millis(100)).await;
            }
        };
        timeout(Duration::from_secs(60), linked).await.context("The practice numbers did not link in a minute")?
    }

    /// Sends messages from all numbers, one each `pace`, and gives the ids that the API promised.
    fn send(&self, messages: u32, pace: Duration) -> tokio::task::JoinSet<Result<Vec<String>>> {
        let (next, began) = (Arc::new(AtomicU32::new(0)), Instant::now());
        let mut senders = tokio::task::JoinSet::new();
        for _ in 0..CONNECTIONS {
            let (next, base, route) = (next.clone(), self.base.clone(), self.route.clone());
            senders.spawn(async move {
                let mut ids = Vec::new();
                loop {
                    let n = next.fetch_add(1, Ordering::Relaxed);
                    if n >= messages {
                        return Ok(ids);
                    }
                    sleep_until(began + pace * n).await;
                    ids.push(promised(&base, &route, n).await?);
                }
            });
        }
        senders
    }

    /// The state of every message that was sent, once none waits any more or a minute has gone by.
    async fn outcome(&self) -> Result<Vec<(String, String, i64)>> {
        let file = self.folder.0.join("wavepost.db");
        let until = Instant::now() + Duration::from_secs(60);
        loop {
            let db = rusqlite::Connection::open(&file)?;
            db.busy_timeout(Duration::from_secs(5))?;
            let mut all = db.prepare("SELECT id, coalesce(body, id), state FROM messages WHERE from_me")?;
            let rows = all.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Result<Vec<_>, _>>()?;
            let waits = rows.iter().any(|(_, _, state): &(_, _, i64)| [QUEUED, SENDING].contains(state));
            if !waits || Instant::now() > until {
                return Ok(rows);
            }
            sleep(Duration::from_millis(300)).await;
        }
    }
}

/// Asks for message `n` until there is an answer. Its key makes that safe. Gives the id.
async fn promised(base: &str, route: &Route, n: u32) -> Result<String> {
    let url = format!("{base}/v1/devices/d{}/messages/text", n % NUMBERS);
    let body = json!({ "to": format!("62812000005{:02}", n / NUMBERS % PEOPLE), "text": format!("Message {n}") });
    let (name, value) = route.header.as_ref().context("the key")?;
    loop {
        let request = route.http.post(&url).header(name, value).header("idempotency-key", format!("n{n}"));
        if let Ok(answer) = request.json(&body).send().await {
            let status = answer.status();
            let said: Value = answer.json().await.unwrap_or_default();
            match said["id"].as_str() {
                Some(id) if status.is_success() => return Ok(id.to_owned()),
                _ => ensure!(!status.is_client_error(), "message {n} was refused: {said}"),
            }
        }
        sleep(Duration::from_millis(20)).await;
    }
}

async fn all(senders: tokio::task::JoinSet<Result<Vec<String>>>) -> Result<HashSet<String>> {
    let ids: Result<Vec<_>> = senders.join_all().await.into_iter().collect();
    Ok(ids?.into_iter().flatten().collect())
}

async fn own(wish: &Wish) -> Result<Report> {
    let mut report = Report::new(format!("WavePost {}", crate::update::running()));
    let (program, first) = Own::start().await?;
    report.add("first_answer_seconds", "First answer after the start", first.as_secs_f64());
    sleep(Duration::from_secs(wish.rest.into())).await;
    report.add("memory_mb", "Memory at rest", program.child.id().and_then(memory).map(tenth));
    report.add("answers_per_second", "Answers per second", program.route.rate().await?);
    program.link().await?;
    let began = Instant::now();
    all(program.send(wish.messages, Duration::ZERO)).await?;
    let speed = f64::from(wish.messages) / began.elapsed().as_secs_f64();
    report.add("messages_per_second", "Messages per second into the outbox", speed as u64);
    drop(program);

    let (mut program, _) = Own::start().await?;
    program.link().await?;
    // Between two kills lie 0.6 seconds and a start. The messages come in a little longer than all of them take, so that
    // the last kill also falls into the middle.
    let pace = Duration::from_millis(1200) * wish.kills / wish.messages;
    let senders = program.send(wish.messages, pace);
    let mut away = Vec::new();
    for _ in 0..wish.kills {
        sleep(Duration::from_millis(220 + (uuid::Uuid::new_v4().as_u128() % 800) as u64)).await;
        away.push(program.kill_and_start().await?.as_secs_f64());
    }
    let promised = all(senders).await?;
    let went = program.outcome().await?;
    let accepted: HashSet<&str> = went.iter().filter(|(_, _, s)| *s >= ACCEPTED).map(|(id, ..)| &**id).collect();
    let texts: HashSet<&str> = went.iter().map(|(_, text, _)| &**text).collect();
    away.sort_by(f64::total_cmp);
    report.add("promised", "Messages promised in the kill test", promised.len());
    report.add("kills", "Times it was killed (kill -9)", away.len());
    report.add("back_after_kill_seconds", "Back after a kill, middle value", away.get(away.len() / 2).copied());
    report.add("lost", "Messages lost", promised.iter().filter(|id| !accepted.contains(&***id)).count());
    report.add("sent_twice", "Messages that went out twice", went.len() - texts.len());
    report.note(
        "The messages went to practice numbers, so this says nothing about how fast WhatsApp takes them. After a crash a \
         message can go to WhatsApp again under the same id, and WhatsApp drops the repeat.",
    );
    Ok(report)
}

/// Containers of our own, under a name that nobody else uses.
struct Stack {
    file: PathBuf,
    project: String,
}

impl Stack {
    async fn docker(args: &[&str]) -> Result<String> {
        let output = Command::new("docker").args(args).stdin(Stdio::null()).kill_on_drop(true).output().await;
        let output =
            output.context("Docker is needed to measure another gateway, and its command `docker` was not found")?;
        let why = String::from_utf8_lossy(&output.stderr);
        ensure!(output.status.success(), "docker {} did not work: {}", args[0], why.trim());
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }

    async fn compose(&self, args: &[&str]) -> Result<String> {
        let file = self.file.to_str().context("the path of the Compose file is not readable text")?;
        let mut all = vec!["compose", "-p", &self.project, "-f", file];
        all.extend(args);
        Self::docker(&all).await
    }

    async fn inspect(id: &str, what: &str) -> Result<String> {
        Self::docker(&["inspect", "-f", what, id]).await
    }

    /// The processes of a container as this computer numbers them. The check of the group matters, because Docker may run
    /// in a virtual machine whose numbers mean other programs here.
    async fn processes(id: &str) -> Vec<u32> {
        let list = Self::docker(&["top", id, "-eo", "pid"]).await.unwrap_or_default();
        let ours = |pid: &u32| std::fs::read_to_string(format!("/proc/{pid}/cgroup")).is_ok_and(|g| g.contains(id));
        list.lines().filter_map(|line| line.trim().parse().ok()).filter(ours).collect()
    }

    /// All containers together, or nothing when one of them cannot be read.
    async fn memory(&self) -> Result<Option<f64>> {
        let mut sum = 0.0;
        for id in self.compose(&["ps", "-q"]).await?.lines() {
            let parts: Vec<f64> = Self::processes(id).await.into_iter().filter_map(memory).collect();
            if parts.is_empty() {
                return Ok(None);
            }
            sum += parts.iter().sum::<f64>();
        }
        Ok(Some(tenth(sum)))
    }

    /// Ends the first process of a container from outside, as a crash does. After `docker kill` Docker would not start
    /// it again.
    async fn crash(id: &str) -> Result<bool> {
        let main: u32 = Self::inspect(id, "{{.State.Pid}}").await?.parse()?;
        #[cfg(unix)]
        if Self::processes(id).await.contains(&main) {
            let main = rustix::process::Pid::from_raw(main.cast_signed()).context("the container has ended")?;
            return Ok(rustix::process::kill_process(main, rustix::process::Signal::KILL).is_ok());
        }
        let _ = main;
        Ok(false)
    }

    /// What is the same for each gateway once its container `id` runs.
    async fn measure(&self, id: &str, route: &Route, registers: bool, rest: u32, report: &mut Report) -> Result<()> {
        let status = route.first(registers, Duration::from_secs(180)).await?;
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?.as_secs_f64();
        let started = Self::inspect(id, "{{.State.StartedAt}}").await?;
        // SQLite is here anyway, and it reads the way Docker writes a time.
        let started: f64 =
            rusqlite::Connection::open_in_memory()?
                .query_row("SELECT unixepoch(?1, 'subsec')", [started], |r| r.get(0))?;
        report.add("first_answer_seconds", "First answer after the start", now - started);
        sleep(Duration::from_secs(rest.into())).await;
        let memory = self.memory().await?;
        report.add("memory_mb", "Memory at rest, all its containers", memory);
        let refuses = status == StatusCode::SERVICE_UNAVAILABLE;
        let rate = if refuses { None } else { Some(route.rate().await?) };
        report.add("answers_per_second", "Answers per second", rate);
        let crashed = Self::crash(id).await?;
        let killed = Instant::now();
        let back = crashed && route.first(registers, Duration::from_secs(60)).await.is_ok();
        report.add("comes_back", "Comes back by itself after kill -9", crashed.then_some(back));
        report.add("back_after_kill_seconds", "Back after the kill", back.then(|| killed.elapsed().as_secs_f64()));
        if refuses {
            report.note(
                "It refuses every request with 503 until it is registered online. That refusal is its first answer.",
            );
        }
        if memory.is_none() || !crashed {
            report.note("Its memory and the kill need Linux, Docker on this computer itself, and root (sudo).");
        }
        if crashed && !back {
            let rule = Self::inspect(id, "{{.HostConfig.RestartPolicy.Name}}").await?;
            report.note(format!(
                "It did not answer in the 60 seconds after the kill. Its restart setting is \"{rule}\"."
            ));
        }
        Ok(())
    }
}

/// One of bench/gateways/field.yml, on a network with no way out.
async fn of_the_field(gateway: &Known, stack: &Stack, wish: &Wish) -> Result<Report> {
    let mut report = Report::new(shown(gateway.name).to_owned());
    for (helper, ready) in gateway.helpers {
        stack.compose(&["up", "-d", "--no-deps", helper]).await?;
        let mut tries = 0;
        let mut check = vec!["exec", "-T", *helper];
        check.extend(*ready);
        while let Err(why) = stack.compose(&check).await {
            tries += 1;
            ensure!(tries < 300, "{helper} was not ready: {why:#}");
            sleep(Duration::from_millis(50)).await;
        }
    }
    stack.compose(&["up", "-d", "--no-deps", gateway.name]).await?;
    let id = stack.compose(&["ps", "-aq", gateway.name]).await?;
    let at = Stack::inspect(&id, "{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}").await?;
    let route = Route {
        http: client()?,
        method: if gateway.post { Method::POST } else { Method::GET },
        url: format!("http://{at}:{}{}", gateway.port, gateway.route),
        header: Some((gateway.header.0.into(), gateway.header.1.into())),
    };
    Stack::docker(&["update", "--restart", "unless-stopped", &id]).await?;
    stack.measure(&id, &route, gateway.registers, wish.rest, &mut report).await?;
    report.note(format!("Image: {}", Stack::inspect(&id, "{{.Config.Image}}").await?));
    Ok(report)
}

/// The gateway of a Compose file that somebody brought.
async fn of_a_file(url: &str, stack: &Stack, wish: &Wish) -> Result<Report> {
    let plan: Value = serde_json::from_str(&stack.compose(&["config", "--format", "json"]).await?)?;
    if let Some(why) = touches_others(&plan, &stack.project) {
        bail!(
            "Nothing was started, because this file reaches things that are not ours to touch: {why}. Take that out of a copy of the file"
        );
    }
    let port = reqwest::Url::parse(url)?.port_or_known_default().context("the address has no port")?;
    let header = wish.header.as_ref().map(|h| h.split_once(':').context("--header looks like \"name: value\""));
    let header = header.transpose()?.map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()));
    stack.compose(&["up", "-d"]).await?;
    let (ours, open) = (format!("label=com.docker.compose.project={}", stack.project), format!("publish={port}"));
    let id = Stack::docker(&["ps", "-q", "--no-trunc", "--filter", &ours, "--filter", &open]).await?;
    ensure!(!id.is_empty() && !id.contains('\n'), "Not exactly one container of this file publishes port {port}");
    let mut report = Report::new(Stack::inspect(&id, "{{.Config.Image}}").await?);
    let route = Route { http: client()?, method: Method::GET, url: url.to_owned(), header };
    stack.measure(&id, &route, false, wish.rest, &mut report).await?;
    Ok(report)
}

/// Why a Compose file may not be started and removed again: it would work on data or in networks that exist already.
fn touches_others(plan: &Value, project: &str) -> Option<String> {
    let each = |what: &str| plan[what].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), v.clone()));
    // Whoever holds this socket rules every container, also when it is mounted to be read only.
    let is_docker = |m: &Value| m["source"].as_str().is_some_and(|s| s.ends_with("docker.sock"));
    for (name, service) in each("services") {
        if service["container_name"].is_string() {
            return Some(format!("{name} has a container_name"));
        }
        if service["network_mode"].is_string() || service["volumes_from"].is_array() {
            return Some(format!("{name} shares the network or the volumes of others"));
        }
        let mut mounts = service["volumes"].as_array().into_iter().flatten();
        if let Some(mount) = mounts.find(|m| m["type"] == "bind" && (m["read_only"] != true || is_docker(m))) {
            return Some(format!("{name} writes into {}", mount["source"].as_str().unwrap_or("a folder")));
        }
    }
    let own = |about: &Value| about["name"].as_str().is_some_and(|n| n.starts_with(&format!("{project}_")));
    let (name, _) = each("volumes").chain(each("networks")).find(|(_, a)| a["external"] == true || !own(a))?;
    Some(format!("{name} is a volume or a network with a name of its own"))
}

async fn other(wish: &Wish) -> Result<Report> {
    let project = format!("wavepost-bench-{}", std::process::id());
    let folder = Folder::new()?;
    let (gateway, file) = match (&wish.gateway, &wish.compose) {
        (Some(name), _) => {
            let found = KNOWN.iter().find(|k| k.name == name || shown(k.name) == name);
            let found = found.with_context(|| format!("{name} is not known. These are: {}", names()))?;
            // Docker reaches the containers by their own addresses there, and the network with no way out needs that.
            ensure!(cfg!(target_os = "linux"), "Another gateway by its name needs Linux. Here --compose works");
            for (file, text) in [
                ("field.yml", include_str!("../bench/gateways/field.yml")),
                ("evolution.env", include_str!("../bench/gateways/evolution.env")),
                ("evolution-go.sql", include_str!("../bench/gateways/evolution-go.sql")),
            ] {
                std::fs::write(folder.0.join(file), text)?;
            }
            (Some(found), folder.0.join("field.yml"))
        }
        (None, Some(file)) => (None, file.canonicalize().with_context(|| format!("read {}", file.display()))?),
        (None, None) => bail!("Which gateway?"),
    };
    let stack = Stack { file, project };
    eprintln!("Docker starts it as {}. What is not here yet is downloaded, which can take minutes.", stack.project);
    let measuring = async {
        match gateway {
            Some(gateway) => of_the_field(gateway, &stack, wish).await,
            None => of_a_file(wish.url.as_deref().unwrap_or_default(), &stack, wish).await,
        }
    };
    let report = tokio::select! {
        report = measuring => report,
        _ = tokio::signal::ctrl_c() => Err(anyhow!("Stopped before the end")),
    };
    let gone = stack.compose(&["down", "-v", "--remove-orphans"]).await;
    gone.with_context(|| format!("Remove what is left with `docker compose -p {} down -v`", stack.project))?;
    let mut report = report?;
    report.note(
        "Whether it loses messages when it is killed was not measured: that needs a linked number. `wavepost bench` does \
         that test for WavePost, which has practice numbers.",
    );
    Ok(report)
}

fn names() -> String {
    KNOWN.iter().map(|k| shown(k.name)).collect::<Vec<_>>().join(", ")
}

pub async fn run(args: &[String]) -> Result<()> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", HELP.replace("{names}", &names()));
        return Ok(());
    }
    let wish = read(args)?;
    let report = if wish.gateway.is_some() || wish.compose.is_some() {
        other(&wish).await?
    } else {
        eprintln!("Measuring for about {} seconds.", 15 + wish.rest + wish.kills * 5 / 4);
        own(&wish).await?
    };
    if wish.json {
        println!("{:#}", report.json())
    } else {
        print!("{}", report.table())
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bench_asks_what_the_script_asks() {
        let (script, file) = (include_str!("../bench/gateways/field.mjs"), include_str!("../bench/gateways/field.yml"));
        for gateway in KNOWN {
            assert!(script.contains(&format!(":{}', route: '{}'", gateway.port, gateway.route)), "{}", gateway.name);
            for name in gateway.helpers.iter().map(|h| h.0).chain([gateway.name]) {
                assert!(file.contains(&format!("\n  {name}:\n")), "{name}");
            }
        }
    }

    #[test]
    fn the_bench_leaves_what_belongs_to_others_alone() {
        let why = |service: Value, volume: Value| {
            touches_others(&json!({ "services": { "app": service }, "volumes": { "data": volume } }), "b-1")
        };
        let ours = json!({ "name": "b-1_data" });
        let mount =
            |read_only: bool| json!({ "volumes": [{ "type": "bind", "source": "/srv/x", "read_only": read_only }] });
        assert_eq!(why(mount(true), ours.clone()), None);
        assert_eq!(why(mount(false), ours.clone()).unwrap(), "app writes into /srv/x");
        assert!(why(json!({ "container_name": "live" }), ours.clone()).is_some());
        assert!(why(json!({ "network_mode": "host" }), ours).is_some());
        assert!(why(json!({}), json!({ "name": "live_data" })).is_some());
        assert!(why(json!({}), json!({ "name": "b-1_data", "external": true })).is_some());
    }
}
