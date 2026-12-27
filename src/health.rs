//! How the server is doing: what it handled, what it uses, and what is left.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use parking_lot::{Mutex, RwLock};
use rusqlite::params;
use schemars::JsonSchema;
use serde::Serialize;

use crate::condition::{Condition, Fact, Mood};
use crate::core::{ApiError, Core, now};
use crate::log::Line;
use crate::update::Release;

/// Counted since the start of the server.
#[derive(Debug, Default)]
pub(crate) struct Counts {
    pub sent: AtomicU64,
    pub received: AtomicU64,
    pub failed: AtomicU64,
    pub unreadable: AtomicU64,
}

impl Counts {
    pub fn add(counter: &AtomicU64, n: usize) {
        counter.fetch_add(n as u64, Ordering::Relaxed);
    }
}

/// The upper ends of the groups in which the time of a request is counted, in seconds.
const TOOK: [f64; 8] = [0.001, 0.005, 0.025, 0.1, 0.5, 1.0, 5.0, 30.0];
const VERBS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];

/// How often each route was asked by each method, by the first digit of the answer from 2 to 5. A route stands here
/// with its pattern, so no number and no id is ever in it.
type Asked = [[AtomicU64; 4]; VERBS.len()];

#[derive(Debug, Default)]
pub(crate) struct Requests {
    routes: RwLock<HashMap<Box<str>, Asked>>,
    took: [AtomicU64; TOOK.len() + 1],
    micros: AtomicU64,
}

impl Requests {
    pub fn count(&self, verb: &str, route: &str, status: u16, took: Duration) {
        let Some(verb) = VERBS.iter().position(|v| *v == verb) else { return };
        let kind = usize::from(status / 100).clamp(2, 5) - 2;
        let slot = TOOK.iter().position(|end| took.as_secs_f64() <= *end).unwrap_or(TOOK.len());
        self.took[slot].fetch_add(1, Ordering::Relaxed);
        self.micros.fetch_add(took.as_micros() as u64, Ordering::Relaxed);
        if let Some(asked) = self.routes.read().get(route) {
            asked[verb][kind].fetch_add(1, Ordering::Relaxed);
            return;
        }
        self.routes.write().entry(route.into()).or_default()[verb][kind].fetch_add(1, Ordering::Relaxed);
    }

    fn metrics(&self) -> RequestMetrics {
        let read = |n: &AtomicU64| n.load(Ordering::Relaxed);
        let mut found = RequestMetrics { took: self.took.each_ref().map(read), ..RequestMetrics::default() };
        for (route, asked) in self.routes.read().iter() {
            for (verb, kinds) in VERBS.iter().zip(asked) {
                for (kind, n) in kinds.iter().map(read).enumerate().filter(|(_, n)| *n > 0) {
                    match kind {
                        0 | 1 => found.answered += n,
                        2 => found.refused += n,
                        _ => found.failed += n,
                    }
                    found.routes.push((verb, route.to_string(), kind + 2, n));
                }
            }
        }
        found.routes.sort();
        found.seconds = read(&self.micros) as f64 / 1e6;
        found
    }
}

#[derive(Debug, Clone, Default, Serialize, JsonSchema)]
pub struct RequestMetrics {
    pub answered: u64,
    /// Answers from 400 to 499, for a request with a fault or without permission.
    pub refused: u64,
    /// Answers from 500 on.
    pub failed: u64,
    /// Time spent on all of them together.
    pub seconds: f64,
    #[serde(skip)]
    took: [u64; TOOK.len() + 1],
    #[serde(skip)]
    routes: Vec<(&'static str, String, usize, u64)>,
}

/// When they were measured, the bytes in each folder, and how many files are kept.
type Folders = (Instant, BTreeMap<String, u64>, u64);

#[derive(Debug)]
pub(crate) struct Health {
    started: Instant,
    pub started_at: i64,
    pub requests: Requests,
    pub webhooks_delivered: AtomicU64,
    pub webhooks_refused: AtomicU64,
    /// Walking a folder with many files is slow, so its size is kept for a minute.
    folders: Mutex<Option<Folders>>,
}

impl Default for Health {
    fn default() -> Self {
        Self {
            started: Instant::now(),
            started_at: now(),
            requests: Requests::default(),
            webhooks_delivered: AtomicU64::default(),
            webhooks_refused: AtomicU64::default(),
            folders: Mutex::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Metrics {
    pub version: &'static str,
    pub started_at: i64,
    pub uptime_seconds: u64,
    pub devices: Vec<DeviceMetrics>,
    pub webhooks: WebhookMetrics,
    pub requests: RequestMetrics,
    /// Only when files are kept in a bucket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket: Option<crate::bucket::BucketMetrics>,
    /// Only when a copy goes to PostgreSQL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postgres: Option<crate::mirror::MirrorMetrics>,
    /// Only when a copy goes to MySQL or MariaDB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mysql: Option<crate::mirror::MirrorMetrics>,
    /// Faults in Wigwag since the start. The log names the place of each.
    pub faults: u64,
    pub system: SystemMetrics,
}

/// The counters start at zero with the server.
#[derive(Debug, Clone, Serialize, JsonSchema, Default)]
pub struct DeviceMetrics {
    pub id: String,
    pub linked: bool,
    pub online: bool,
    /// Disconnected on purpose, until somebody connects it again.
    pub stopped: bool,
    /// Whether WhatsApp keeps this number from starting new chats.
    pub restricted: bool,
    /// Messages in the queue.
    pub waiting: i64,
    pub sent: u64,
    pub received: u64,
    pub failed: u64,
    /// Messages that came without their words.
    pub unreadable: u64,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct WebhookMetrics {
    pub delivered: u64,
    /// Attempts that the receiver did not accept. Most of them succeed later.
    pub refused: u64,
    pub waiting: i64,
}

#[derive(Debug, Clone, Default, Serialize, JsonSchema)]
pub struct SystemMetrics {
    /// Processor time used since the start.
    pub cpu_seconds: f64,
    pub threads: u64,
    pub memory_bytes: u64,
    /// Only inside a container.
    pub container_memory_bytes: Option<u64>,
    pub container_memory_limit_bytes: Option<u64>,
    pub disk_total_bytes: u64,
    pub disk_free_bytes: u64,
    /// The size of `database`, `sessions` and `media`, at most a minute old.
    pub folders: BTreeMap<String, u64>,
    /// How many files of messages are on this disk.
    pub files: u64,
}

fn number(path: &str) -> Option<u64> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// A line of `/proc/self/status`, where memory is in kilobytes.
fn status_of(status: &str, name: &str) -> u64 {
    let line = status.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(':'));
    line.and_then(|l| l.split_whitespace().next()?.parse().ok()).unwrap_or(0)
}

fn cpu_seconds() -> f64 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    // The name of the program stands in brackets and may hold spaces, so counting starts after it.
    let fields = stat.rsplit_once(')').map_or("", |(_, rest)| rest).split_whitespace().skip(11).take(2);
    let ticks: u64 = fields.filter_map(|t| t.parse::<u64>().ok()).sum();
    ticks as f64 / rustix::param::clock_ticks_per_second() as f64
}

/// systemd and most shells give a program 1,024 open files, and every number, webhook and visitor takes some. The system
/// lets a program raise that itself up to a second, much higher limit. Returns what holds now.
pub fn more_open_files() -> Option<u64> {
    use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
    let limit = getrlimit(Resource::Nofile);
    if setrlimit(Resource::Nofile, Rlimit { current: limit.maximum, maximum: limit.maximum }).is_err() {
        // Linux refuses every change while the second limit stands above its own highest number, so that one comes down first.
        let most = std::fs::read_to_string("/proc/sys/fs/nr_open").ok().and_then(|n| n.trim().parse().ok());
        if most > limit.current && limit.current.is_some() {
            // Other systems refuse "as many as you like" here, and then the old limit stays.
            let _ = setrlimit(Resource::Nofile, Rlimit { current: most, maximum: most });
        }
    }
    getrlimit(Resource::Nofile).current
}

fn size_of(path: &Path) -> u64 {
    let Ok(facts) = path.symlink_metadata() else { return 0 };
    if !facts.is_dir() {
        return facts.len();
    }
    let entries = std::fs::read_dir(path).into_iter().flatten().flatten();
    entries.map(|e| size_of(&e.path())).sum()
}

/// How many whole files of messages there are. Their notes and unfinished ones do not count.
fn files(folder: &Path) -> u64 {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .map(|e| {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                files(&e.path())
            } else {
                u64::from(e.file_name().to_str().is_some_and(crate::media::is_id))
            }
        })
        .sum()
}

fn folders(data: &Path) -> BTreeMap<String, u64> {
    let mut sizes = BTreeMap::new();
    for entry in std::fs::read_dir(data).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let group = match name.as_str() {
            "media" => "media",
            _ if name.starts_with("sessions.db") => "sessions",
            _ if name.contains(".db") => "database",
            _ => continue,
        };
        *sizes.entry(group.to_owned()).or_default() += size_of(&entry.path());
    }
    sizes
}

const GB: u64 = 1024 * 1024 * 1024;

/// How much room is left, and what to do before there is none.
pub(crate) fn room(free: u64) -> (Mood, String, Option<&'static str>) {
    let text = format!("{:.1} GB free on the disk.", free as f64 / GB as f64);
    match free {
        _ if free < GB / 5 => {
            (Mood::Stopped, text, Some("Make room. Without it no message can be stored, so none is accepted."))
        }
        _ if free < 2 * GB => {
            let next = "Make room soon, or let old files go with WIGWAG_KEEP_FILES_DAYS and WIGWAG_KEEP_EVENTS_DAYS.";
            (Mood::Attention, text, Some(next))
        }
        _ => (Mood::Good, text, None),
    }
}

/// How the server is doing, the troubles before the news.
fn facts(m: &Metrics, newer: Option<Release>, looked_up: Option<i64>, error: Option<&Line>) -> Vec<Fact> {
    use Mood::{Attention, Good};
    let s = &m.system;
    let mut all = Vec::new();
    let mut add = |about, (state, text, next): (Mood, String, Option<&'static str>), at| {
        all.push(Fact { about, state, text, next, at });
    };
    // A system that does not tell its size has none.
    if s.disk_total_bytes > 0 {
        add("disk", room(s.disk_free_bytes), None);
    }
    let waiting = |n: i64, what: &str| if n > 0 { format!(" {n} {what} on the way.") } else { String::new() };
    if let Some(bucket) = &m.bucket {
        let what = match &bucket.error {
            Some(e) => {
                let next = "Compare the WIGWAG_S3_ settings with your storage. Until then files stay on this disk.";
                (Attention, format!("The bucket takes no files: {}.", e.trim_end_matches('.')), Some(next))
            }
            None => (Good, format!("Files go to the bucket.{}", waiting(bucket.waiting as i64, "are")), None),
        };
        add("bucket", what, None);
    }
    let postgres = "Compare WIGWAG_POSTGRES with your server. Until then changes wait in the data folder.";
    let mysql = "Compare WIGWAG_MYSQL with your server. Until then changes wait in the data folder.";
    for (about, name, next, copy) in
        [("postgres", "PostgreSQL", postgres, &m.postgres), ("mysql", "MySQL", mysql, &m.mysql)]
    {
        let Some(copy) = copy else { continue };
        let what = match &copy.error {
            Some(e) => (Attention, format!("{name} does not take the copy: {}.", e.trim_end_matches('.')), Some(next)),
            None => (Good, format!("{name} has the copy.{}", waiting(copy.waiting, "changes are")), None),
        };
        add(about, what, None);
    }
    // What the program holds itself. The number of the container counts files that the system keeps at hand too.
    let mb = |bytes: u64| bytes / (1024 * 1024);
    let what = match s.container_memory_limit_bytes {
        Some(most) if s.memory_bytes * 10 > most * 9 => {
            let next = "Give the container more memory. At the limit the system ends Wigwag, and what was sent waits for the next start.";
            (Attention, format!("{} of {} MB of memory are in use.", mb(s.memory_bytes), mb(most)), Some(next))
        }
        Some(most) => (Good, format!("{} of {} MB of memory are in use.", mb(s.memory_bytes), mb(most)), None),
        None => (Good, format!("{} MB of memory in use.", mb(s.memory_bytes)), None),
    };
    add("memory", what, None);
    let wanted = || m.devices.iter().filter(|d| d.linked && !d.stopped);
    match (wanted().count(), wanted().filter(|d| !d.online).count()) {
        (0, _) => {}
        (all, 0) => add("numbers", (Good, format!("{all} connected."), None), None),
        (all, away) => {
            let next = "Open the page of the number. It says what to do.";
            add("numbers", (Attention, format!("{away} of {all} numbers without a connection."), Some(next)), None);
        }
    }
    let what = match (m.faults, error) {
        (0, None) => (Good, "No error in the last hour.".into(), None),
        (0, Some(e)) => {
            let next = "It is the newest error of the last hour. The last warnings have the others.";
            let times = if e.times > 1 { format!(" ({} times)", e.times) } else { String::new() };
            (Attention, format!("An error{times}: {}.", e.text.trim_end_matches('.')), Some(next))
        }
        (n, _) => {
            let times = if n == 1 { "One fault".to_owned() } else { format!("{n} faults") };
            let next = "The last warnings name the place. Please report it: github.com/blackshrub/wigwag/issues";
            (Attention, format!("{times} in Wigwag since the start. The work beside it went on."), Some(next))
        }
    };
    add("faults", what, error.map(|e| e.at));
    let what = match newer {
        Some(new) => {
            let next = "Read what is new, then update. Your numbers stay linked.";
            (Attention, format!("Wigwag {} is out. This server runs {}.", new.version, m.version), Some(next))
        }
        None if looked_up.is_some() => (Good, format!("Wigwag {}, the newest version.", m.version), None),
        None => (Good, format!("Wigwag {}. Not compared with the newest one.", m.version), None),
    };
    add("version", what, looked_up);
    all
}

impl Core {
    pub async fn server_health(&self) -> Result<Condition, ApiError> {
        let looked_up = self.update.lock().as_ref().map(|(at, _)| *at);
        let last = crate::log::last();
        let error = last.iter().filter(|l| l.level == "error" && l.at > now() - 3600).max_by_key(|l| l.at);
        let mut all = facts(&self.metrics().await?, self.update(), looked_up, error);
        let failed = crate::renew::failed(&self.store.folder);
        if let Some(failed) = failed.filter(|f| crate::update::newer(&f.version, crate::update::running())) {
            let text = format!(
                "Wigwag {} was installed and did not start here, so {} goes on.",
                failed.version,
                crate::update::running()
            );
            let next = Some("Look into the log of that moment, then try it again, or wait for the version after it.");
            all.push(Fact { about: "update", state: Mood::Attention, text, next, at: Some(failed.at) });
        }
        let sql = "SELECT count(*) FILTER (WHERE state >= 2),
                count(*) FILTER (WHERE state = -1 AND error_code NOT IN ('CANCELLED', 'REFUSED'))
             FROM messages NOT INDEXED WHERE seq > (SELECT coalesce(max(seq), 0) FROM messages) - ?2 AND from_me = 1
                AND updated_at > ?1";
        let (since, most) = (now() - 86_400, crate::condition::MOST);
        let count =
            move |c: &rusqlite::Connection| c.query_row(sql, params![since, most], |r| Ok((r.get(0)?, r.get(1)?)));
        let (sent, failed): (i64, i64) = self.store.read(count).await?;
        if failed > 0 {
            let state = if failed * 10 >= sent + failed { Mood::Attention } else { Mood::Good };
            let text = format!("{failed} of {} messages of the last day failed.", sent + failed);
            let next = Some("Open the outbox of the number. Each one has its reason and what to do.");
            all.push(Fact { about: "messages", state, text, next, at: None });
        }
        let hooks = self.list_webhooks(None).await?;
        let deaf =
            hooks.iter().filter(|h| !h.wish.paused && h.last.as_ref().is_some_and(|l| l.error.is_some())).count();
        if deaf > 0 {
            let text = match deaf {
                1 => "One webhook does not take its events.".to_owned(),
                n => format!("{n} webhooks do not take their events."),
            };
            let next = Some(
                "Open the webhooks. Each call shows what your program answered, and Wigwag tries again for a day.",
            );
            all.push(Fact { about: "webhooks", state: Mood::Attention, text, next, at: None });
        }
        Ok(Condition::of(all))
    }

    fn system(&self) -> SystemMetrics {
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let mut kept = self.health.folders.lock();
        if kept.as_ref().is_none_or(|(at, ..)| at.elapsed() > Duration::from_secs(60)) {
            *kept = Some((Instant::now(), folders(&self.store.folder), files(&self.store.folder.join("media"))));
        }
        let disk = rustix::fs::statvfs(&self.store.folder).ok();
        let blocks = |n: fn(&rustix::fs::StatVfs) -> u64| disk.as_ref().map_or(0, |d| n(d) * d.f_frsize);
        SystemMetrics {
            cpu_seconds: cpu_seconds(),
            threads: status_of(&status, "Threads"),
            memory_bytes: status_of(&status, "VmRSS") * 1024,
            container_memory_bytes: number("/sys/fs/cgroup/memory.current"),
            container_memory_limit_bytes: number("/sys/fs/cgroup/memory.max"),
            disk_total_bytes: blocks(|d| d.f_blocks),
            disk_free_bytes: blocks(|d| d.f_bavail),
            files: kept.as_ref().map_or(0, |(_, _, files)| *files),
            folders: kept.as_ref().map(|(_, sizes, _)| sizes.clone()).unwrap_or_default(),
        }
    }

    pub async fn metrics(&self) -> Result<Metrics, ApiError> {
        let read = |n: &AtomicU64| n.load(Ordering::Relaxed);
        let devices = self.devices().await?.into_iter().filter_map(|d| {
            let line = self.line(&d.id).ok()?;
            Some(DeviceMetrics {
                linked: d.jid.is_some(),
                online: line.online.load(Ordering::Relaxed),
                stopped: d.state == "stopped",
                restricted: d.restricted_until.is_some(),
                waiting: d.waiting,
                sent: read(&line.counts.sent),
                received: read(&line.counts.received),
                failed: read(&line.counts.failed),
                unreadable: read(&line.counts.unreadable),
                id: d.id,
            })
        });
        let devices = devices.collect();
        let sql = "SELECT count(*) FROM deliveries WHERE next_at IS NOT NULL";
        let waiting = self.store.read(|c| c.query_row(sql, [], |r| r.get(0))).await?;
        let core = self.arc();
        let system = tokio::task::spawn_blocking(move || core.system()).await.map_err(anyhow::Error::from)?;
        let copy = self.mirror.as_ref().map(|m| m.metrics()).transpose()?;
        let to_mysql = self.mirror.as_ref().is_some_and(|m| matches!(m.place, crate::mirror::Target::Mysql(_)));
        let (postgres, mysql) = if to_mysql { (None, copy) } else { (copy, None) };
        Ok(Metrics {
            version: crate::update::running(),
            started_at: self.health.started_at,
            uptime_seconds: self.health.started.elapsed().as_secs(),
            devices,
            webhooks: WebhookMetrics {
                delivered: read(&self.health.webhooks_delivered),
                refused: read(&self.health.webhooks_refused),
                waiting,
            },
            requests: self.health.requests.metrics(),
            bucket: self.media.bucket.as_ref().map(|b| b.metrics()),
            postgres,
            mysql,
            faults: crate::guard::FAULTS.load(Ordering::Relaxed),
            system,
        })
    }
}

impl Metrics {
    /// The text format of Prometheus.
    pub fn prometheus(&self) -> String {
        let mut out = String::new();
        let mut family = |name: &str, kind: &str, help: &str, values: Vec<(String, f64)>| {
            let _ = writeln!(out, "# HELP wigwag_{name} {help}\n# TYPE wigwag_{name} {kind}");
            for (labels, value) in values {
                let _ = writeln!(out, "wigwag_{name}{labels} {value}");
            }
        };
        let one = |value: f64| vec![(String::new(), value)];
        let each = |value: fn(&DeviceMetrics) -> f64| {
            let quoted = |id: &str| id.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
            self.devices.iter().map(|d| (format!("{{device=\"{}\"}}", quoted(&d.id)), value(d))).collect()
        };
        family("build_info", "gauge", "The running version.", vec![(format!("{{version=\"{}\"}}", self.version), 1.0)]);
        family("uptime_seconds", "gauge", "Time since the start.", one(self.uptime_seconds as f64));
        family("device_linked", "gauge", "Whether a number is linked.", each(|d| d.linked.into()));
        family("device_online", "gauge", "Whether the device is connected to WhatsApp.", each(|d| d.online.into()));
        let help = "Whether WhatsApp keeps the number from starting new chats.";
        family("device_restricted", "gauge", help, each(|d| d.restricted.into()));
        family("messages_waiting", "gauge", "Messages in the queue.", each(|d| d.waiting as f64));
        family("messages_sent_total", "counter", "Messages that WhatsApp accepted.", each(|d| d.sent as f64));
        family("messages_received_total", "counter", "Messages that came in.", each(|d| d.received as f64));
        family("messages_failed_total", "counter", "Messages that were not sent.", each(|d| d.failed as f64));
        let help = "Messages that came without their words.";
        family("messages_unreadable_total", "counter", help, each(|d| d.unreadable as f64));
        let answers = [("delivered", self.webhooks.delivered), ("refused", self.webhooks.refused)];
        let answers = answers.map(|(name, n)| (format!("{{result=\"{name}\"}}"), n as f64)).to_vec();
        family("webhook_attempts_total", "counter", "Webhook requests by result.", answers);
        family("webhook_waiting", "gauge", "Webhook requests still to be made.", one(self.webhooks.waiting as f64));
        let asked = self.requests.routes.iter().map(|(verb, route, kind, n)| {
            (format!("{{method=\"{verb}\",route=\"{route}\",status=\"{kind}xx\"}}"), *n as f64)
        });
        family("http_requests_total", "counter", "Requests by route and kind of answer.", asked.collect());
        let mut all = 0;
        let mut slots: Vec<(String, f64)> = Vec::new();
        for (n, end) in self.requests.took.iter().zip(TOOK.iter().map(f64::to_string).chain(["+Inf".into()])) {
            all += n;
            slots.push((format!("_bucket{{le=\"{end}\"}}"), all as f64));
        }
        slots.extend([("_sum".into(), self.requests.seconds), ("_count".into(), all as f64)]);
        family("http_request_duration_seconds", "histogram", "Time until a request was answered.", slots);
        if let Some(bucket) = &self.bucket {
            family("bucket_waiting", "gauge", "Files that are not in the bucket yet.", one(bucket.waiting as f64));
            let help = "Whether the last attempt to reach the bucket worked.";
            family("bucket_up", "gauge", help, one(bucket.error.is_none().into()));
        }
        for (short, name, copy) in [("postgres", "PostgreSQL", &self.postgres), ("mysql", "MySQL", &self.mysql)] {
            let Some(copy) = copy else { continue };
            let help = format!("Changed rows that are not in {name} yet.");
            family(&format!("{short}_waiting"), "gauge", &help, one(copy.waiting as f64));
            let help = format!("Whether the last attempt to copy to {name} worked.");
            family(&format!("{short}_up"), "gauge", &help, one(copy.error.is_none().into()));
        }
        let s = &self.system;
        family("faults_total", "counter", "Faults in Wigwag.", one(self.faults as f64));
        family("cpu_seconds_total", "counter", "Processor time used.", one(s.cpu_seconds));
        family("memory_bytes", "gauge", "Memory in use.", one(s.memory_bytes as f64));
        family("disk_free_bytes", "gauge", "Free space where the data is kept.", one(s.disk_free_bytes as f64));
        family("disk_total_bytes", "gauge", "Size of the disk that holds the data.", one(s.disk_total_bytes as f64));
        let folders = s.folders.iter().map(|(name, size)| (format!("{{folder=\"{name}\"}}"), *size as f64));
        family("folder_bytes", "gauge", "Space used by the data.", folders.collect());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bucket::BucketMetrics;
    use crate::mirror::MirrorMetrics;

    fn metrics(free: u64) -> Metrics {
        Metrics {
            version: "1.1.0",
            started_at: 5,
            uptime_seconds: 60,
            devices: Vec::new(),
            webhooks: WebhookMetrics { delivered: 0, refused: 0, waiting: 0 },
            requests: RequestMetrics::default(),
            bucket: None,
            postgres: None,
            mysql: None,
            faults: 0,
            system: SystemMetrics {
                memory_bytes: 70 << 20,
                disk_total_bytes: 100 * GB,
                disk_free_bytes: free,
                ..SystemMetrics::default()
            },
        }
    }

    #[test]
    fn the_server_says_what_is_wrong_and_the_trouble_comes_first() {
        let told = |m: &Metrics, newer: Option<&str>| {
            let newer = newer.map(|v| Release { version: v.into(), page: "https://example.com".into() });
            Condition::of(facts(m, newer, Some(9), None))
        };
        let well = told(&metrics(40 * GB), None);
        assert_eq!((well.state, well.summary.as_str(), well.next), (Mood::Good, "Works. Nothing needs you.", None));
        let about: Vec<_> = well.facts.iter().map(|f| f.about).collect();
        assert_eq!(about, ["disk", "memory", "faults", "version"]);
        assert_eq!(well.facts[3].text, "Wigwag 1.1.0, the newest version.");
        assert_eq!(
            facts(&metrics(40 * GB), None, None, None)[3].text,
            "Wigwag 1.1.0. Not compared with the newest one."
        );

        let line = Line { at: 7, level: "error", text: "could not read the webhook outbox".into(), times: 12 };
        let wrong = Condition::of(facts(&metrics(40 * GB), None, None, Some(&line)));
        assert_eq!(wrong.summary, "An error (12 times): could not read the webhook outbox.");
        assert_eq!((wrong.state, wrong.facts[2].at), (Mood::Attention, Some(7)));

        let old = told(&metrics(40 * GB), Some("1.2.0"));
        assert_eq!(
            (old.state, old.summary.as_str()),
            (Mood::Attention, "Wigwag 1.2.0 is out. This server runs 1.1.0.")
        );
        // A disk that fills up matters more than a new version.
        assert_eq!(told(&metrics(GB), Some("1.2.0")).summary, "1.0 GB free on the disk.");
        assert_eq!(told(&metrics(GB / 10), Some("1.2.0")).state, Mood::Stopped);

        let number = |online, stopped| DeviceMetrics { linked: true, online, stopped, ..DeviceMetrics::default() };
        let mut numbers = metrics(40 * GB);
        numbers.devices = vec![number(true, false), number(false, true)];
        assert_eq!(told(&numbers, None).facts[2].text, "1 connected.", "one that was stopped on purpose is no trouble");
        numbers.devices.push(number(false, false));
        assert_eq!(told(&numbers, None).summary, "1 of 2 numbers without a connection.");

        let mut ill = metrics(40 * GB);
        ill.faults = 2;
        ill.bucket = Some(BucketMetrics { waiting: 3, error: Some("403 Forbidden.".into()) });
        ill.postgres = Some(MirrorMetrics { waiting: 0, error: Some("password refused".into()) });
        ill.mysql = Some(MirrorMetrics { waiting: 0, error: Some("password refused".into()) });
        ill.system.container_memory_limit_bytes = Some(72 << 20);
        let ill = told(&ill, None);
        assert_eq!(ill.summary, "The bucket takes no files: 403 Forbidden.");
        let wrong: Vec<_> = ill.facts.iter().filter(|f| f.state != Mood::Good).map(|f| f.about).collect();
        assert_eq!(wrong, ["bucket", "postgres", "mysql", "memory", "faults"]);
        assert!(ill.facts.iter().all(|f| (f.state == Mood::Good) == f.next.is_none()));
    }

    #[test]
    fn the_limit_of_open_files_is_as_high_as_the_system_allows() {
        let now = more_open_files();
        assert_eq!(now, rustix::process::getrlimit(rustix::process::Resource::Nofile).maximum);
    }
}
