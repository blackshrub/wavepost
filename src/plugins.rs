//! Plugins: small programs in JavaScript that run inside WavePost. Each hears the events it names and may use the
//! operations its owner allows. Every event starts the file afresh on a thread of its own, so nothing a plugin does can
//! hold up the numbers, and nothing but what it keeps on purpose is there the next time.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, LazyLock, OnceLock, Weak};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use parking_lot::Mutex;
use rquickjs::{CatchResultExt, Context, Ctx, Function, Module, Object, Promise, Runtime, Value as Js};
use rusqlite::{OptionalExtension, Row, params};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tokio::runtime::Handle;
use tokio::sync::{Notify, mpsc, oneshot};

use crate::core::{ApiError, Core, now};
use crate::events::{Event, Filter};
use crate::guard;
use crate::ops::{Caller, Registry, Scope};
use crate::system::thread_time;

/// `paused` is empty when the owner did it, and otherwise says why WavePost did. Events up to `since` are not for it.
pub(crate) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS plugins (
    id TEXT PRIMARY KEY,
    device_id TEXT REFERENCES devices(id) ON DELETE CASCADE,
    source TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    head TEXT NOT NULL,
    settings TEXT NOT NULL,
    permissions TEXT NOT NULL,
    paused TEXT,
    since INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    last_error TEXT,
    last_error_at INTEGER,
    sent INTEGER NOT NULL DEFAULT 0,
    last_sent_at INTEGER
) STRICT;
CREATE TABLE IF NOT EXISTS plugin_kept (
    plugin_id TEXT NOT NULL REFERENCES plugins(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    value TEXT NOT NULL,
    PRIMARY KEY (plugin_id, name)
) STRICT, WITHOUT ROWID;
";

const LONGEST: usize = 256 << 10;
const MEMORY: usize = 32 << 20;
const STACK: usize = 4 << 20;
/// Of the processor, for one event.
const WORK: Duration = Duration::from_secs(5);
/// With all the waiting for operations and other servers.
const WHOLE: Duration = Duration::from_secs(60);
const FETCH: Duration = Duration::from_secs(20);
const FETCHED: usize = 2 << 20;
const KEPT: i64 = 1 << 20;
const QUEUE: usize = 200;
const LINES: usize = 50;
const FAILURES: u32 = 20;
const DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

/// The plugins that come with WavePost. `plugins/catalog.json` lists the same ones for people.
const CATALOG: &[(&str, &str)] = &[
    ("away-calendar", include_str!("../plugins/away-calendar.js")),
    ("forward-to-group", include_str!("../plugins/forward-to-group.js")),
    ("order-status", include_str!("../plugins/order-status.js")),
];

/// What a plugin sees of WavePost. Everything goes through one function that takes and gives text.
const PRELUDE: &str = r#"((host, settings) => {
  const ask = (what, a, b) => {
    const { ok, error } = JSON.parse(host(what, String(a ?? ""), JSON.stringify(b ?? null)));
    if (error) throw Object.assign(new Error(error.message), { code: error.code });
    return ok;
  };
  const text = (one) => (typeof one === "string" || one instanceof Error ? String(one) : JSON.stringify(one) ?? String(one));
  const log = (...all) => { ask("log", all.map(text).join(" ")); };
  globalThis.console = { log, info: log, warn: log, error: log, debug: log };
  return Object.freeze({
    settings: Object.freeze(JSON.parse(settings)),
    call: async (operation, input) => ask("call", operation, input ?? {}),
    fetch: async (url, options) => {
      const answer = ask("fetch", url, options ?? {});
      const ok = answer.status >= 200 && answer.status < 300;
      return { ...answer, ok, text: async () => answer.body, json: async () => JSON.parse(answer.body) };
    },
    keep: async (name, value) => { ask("keep", name, value); },
    kept: async (name) => ask("kept", name),
    time: async (zone) => ask("time", zone),
  });
})"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Text,
    /// A text that is never told again.
    Secret,
    Number,
    YesNo,
    /// One of `choices`.
    Choice,
    /// A text such as `Europe/London`.
    Zone,
    /// A text such as `mon, tue, fri`.
    Days,
    /// A text such as `2027-01-01, 2027-03-10`.
    Dates,
    /// A text such as `08:30`.
    Time,
    /// The address of a group, which ends in `@g.us`.
    Group,
    /// A text that starts with `https://` or `http://`.
    Url,
}

/// One setting of a plugin.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "PluginField")]
pub struct Field {
    pub name: String,
    pub label: String,
    pub kind: Kind,
    #[serde(default)]
    pub choices: Vec<String>,
    /// The plugin does nothing before this is filled in.
    #[serde(default)]
    pub must: bool,
    #[serde(default)]
    pub about: Option<String>,
}

/// What a plugin says about itself.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "PluginHead")]
pub struct Head {
    pub id: String,
    pub name: String,
    pub about: String,
    pub version: String,
    /// The events it hears, with `message.*` for a group of them.
    pub events: Vec<String>,
    #[serde(default)]
    pub fields: Vec<Field>,
}

type Settings = BTreeMap<String, Value>;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Plugin {
    #[serde(flatten)]
    pub head: Head,
    /// The only device it hears and uses. Nothing for all of them.
    pub device: Option<String>,
    /// What it may do.
    pub permissions: Vec<Scope>,
    /// Without the secrets.
    pub settings: Settings,
    /// The secrets that are filled in, by name.
    pub secrets: Vec<String>,
    /// The settings that have to be filled in before it does anything.
    pub waits_for: Vec<String>,
    pub paused: bool,
    /// Why WavePost paused it. Nothing when you did.
    pub paused_because: Option<String>,
    /// Of its source.
    pub sha256: String,
    pub created_at: i64,
    pub updated_at: i64,
    /// Why its last run failed. Nothing once a run ends well again, or after its settings changed.
    pub last_error: Option<String>,
    pub last_error_at: Option<i64>,
    /// How many messages it has sent since it was installed.
    pub sent: i64,
    pub last_sent_at: Option<i64>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct WithSource {
    #[serde(flatten)]
    pub plugin: Plugin,
    pub source: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "InstallPlugin")]
pub struct Install {
    /// The id of a plugin from `plugins.catalog`.
    #[serde(default)]
    pub from: Option<String>,
    /// Or the plugin itself: one JavaScript file.
    #[serde(default)]
    pub source: Option<String>,
    /// Values for its fields, by name.
    #[serde(default)]
    pub settings: Settings,
    /// What it may do. `read` and `send` when you leave this out.
    #[serde(default)]
    pub permissions: Option<Vec<Scope>>,
    /// The only device it hears and uses. `*`, or nothing, for all of them.
    #[serde(default)]
    pub device: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "ChangePlugin")]
pub struct Change {
    pub id: String,
    /// Only the settings you send change. `null` takes one away.
    #[serde(default)]
    pub settings: Settings,
    /// What it may do from now on. Left out, this stays as it is.
    #[serde(default)]
    pub permissions: Option<Vec<Scope>>,
    #[serde(default)]
    pub paused: Option<bool>,
    /// The only device it hears and uses. `*` for all of them.
    #[serde(default)]
    pub device: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
#[schemars(rename = "PluginLine")]
pub struct Line {
    pub at: i64,
    pub text: String,
}

/// Since the start of WavePost.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(rename = "PluginLog")]
pub struct Log {
    /// The last 50 lines, the oldest first.
    pub lines: Vec<Line>,
    /// Events it never heard, because 200 others were already waiting for it.
    pub dropped: u64,
}

fn wrong(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

fn cut(text: &str, most: usize) -> String {
    text.trim_end().chars().take(most).collect()
}

/// The same `*` as in the events of a webhook.
fn named(wish: &str, event: &str) -> bool {
    wish.strip_suffix('*').map_or(wish == event, |start| event.starts_with(start))
}

impl Field {
    fn check(&self, value: &Value) -> Result<(), ApiError> {
        let text = value.as_str().unwrap_or_default();
        // Several in one text, the way the plugins that come with WavePost read them.
        let each = |fits: fn(&str) -> bool| {
            let mut all = text.split([',', ' ']).filter(|one| !one.is_empty()).peekable();
            all.peek().is_some() && all.all(fits)
        };
        let (fits, needs) = match self.kind {
            Kind::Text | Kind::Secret => (value.is_string(), "Write a text.".into()),
            Kind::Number => (value.is_number(), "Write a number.".into()),
            Kind::YesNo => (value.is_boolean(), "Send true or false.".into()),
            Kind::Choice => {
                (self.choices.iter().any(|c| value == c), format!("Choose one of these: {}.", self.choices.join(", ")))
            }
            Kind::Zone => (
                jiff::tz::TimeZone::get(text).is_ok(),
                "This time zone is unknown. Write it like Europe/London.".into(),
            ),
            Kind::Days => (
                each(|day| DAYS.iter().any(|d| d.eq_ignore_ascii_case(day))),
                format!("Name the days like this: {}.", DAYS.join(", ")),
            ),
            Kind::Dates => (
                each(|day| day.len() == 10 && day.parse::<jiff::civil::Date>().is_ok()),
                "Write each date like 2027-01-31, with a comma between two.".into(),
            ),
            Kind::Time => (
                text.len() == 5 && jiff::civil::Time::strptime("%H:%M", text).is_ok(),
                "Write the time like 08:30 or 17:00.".into(),
            ),
            Kind::Group => (
                text.strip_suffix("@g.us")
                    .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit() || b == b'-')),
                "Write the address of a group. It ends in @g.us.".into(),
            ),
            Kind::Url => (
                reqwest::Url::parse(text).is_ok_and(|url| matches!(url.scheme(), "http" | "https")),
                "Write a web address that starts with https:// or http://.".into(),
            ),
        };
        // The dashboard shows the reason beside the field that is named in front of it.
        if fits { Ok(()) } else { Err(wrong(format!("settings.{}: {needs}", self.name))) }
    }
}

impl Head {
    fn check(&self) -> Result<(), String> {
        let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        if self.id.is_empty() || self.id.len() > 40 || !self.id.bytes().all(plain) {
            return Err("id: Use 1 to 40 small letters, digits and hyphens.".into());
        }
        if self.name.trim().is_empty() || self.name.chars().count() > 60 {
            return Err("name: Use 1 to 60 characters.".into());
        }
        if self.events.is_empty() {
            return Err("events: Name at least one event.".into());
        }
        if let Some(event) = self.events.iter().find(|wish| !crate::events::names().any(|e| named(wish, e))) {
            return Err(format!("events: There is no event \"{event}\"."));
        }
        match self.fields.iter().find(|f| f.name.is_empty() || (f.kind == Kind::Choice) == f.choices.is_empty()) {
            Some(field) => Err(format!("fields: \"{}\" needs a name, and choices when it is a choice.", field.name)),
            None => Ok(()),
        }
    }

    /// The old values that still fit, with the new ones over them.
    fn settle(&self, old: Settings, new: Settings) -> Result<Settings, ApiError> {
        let field = |name: &str| self.fields.iter().find(|f| f.name == name);
        let mut all = old;
        all.retain(|name, value| field(name).is_some_and(|f| f.check(value).is_ok()));
        for (name, value) in new {
            let field = field(&name).ok_or_else(|| wrong(format!("settings: This plugin has no \"{name}\".")))?;
            if value.is_null() || value == "" {
                all.remove(&name);
            } else {
                field.check(&value)?;
                all.insert(name, value);
            }
        }
        Ok(all)
    }
}

/// How long one run may still take.
#[derive(Clone, Copy)]
struct Clock {
    work: Duration,
    until: Instant,
}

impl Clock {
    /// On the thread of the plugin, because it measures the work of that thread.
    fn start() -> Self {
        Self { work: thread_time() + WORK, until: Instant::now() + WHOLE }
    }

    fn over(self) -> Option<&'static str> {
        if thread_time() > self.work {
            Some("It used the processor for more than 5 seconds, so it was stopped.")
        } else if Instant::now() > self.until {
            Some("It took more than a minute for one event, so it was stopped.")
        } else {
            None
        }
    }

    fn check<'js, T>(self, ctx: &Ctx<'js>, done: rquickjs::Result<T>) -> Result<T, String> {
        // Out of time first: what JavaScript says about it is only "interrupted".
        done.catch(ctx).map_err(|e| self.over().map_or_else(|| cut(&e.to_string(), 500), str::to_owned))
    }

    /// Works until this promise has its answer. A loop that catches its own end can go on for ever in here, and then
    /// `apart` gives up on the thread.
    fn wait<'js>(self, ctx: &Ctx<'js>, promise: &Promise<'js>) -> Result<(), String> {
        loop {
            if let Some(why) = self.over() {
                return Err(why.into());
            }
            if let Some(done) = promise.result::<Js<'js>>() {
                return self.check(ctx, done).map(drop);
            }
            // It ends early when one of the jobs fails, and there may be others behind it.
            let all_done = ctx.drain_jobs().is_ok();
            if all_done && promise.result::<Js<'js>>().is_none() {
                return Err("It waits for something that never comes.".into());
            }
        }
    }
}

/// Starts JavaScript, loads the file and hands over what it exports.
fn inside<T>(
    source: &str,
    settings: &str,
    host: impl Fn(&str, &str, &str) -> String + 'static,
    then: impl for<'js> FnOnce(&Ctx<'js>, Clock, &Object<'js>, Js<'js>) -> Result<T, String>,
) -> Result<T, String> {
    let clock = Clock::start();
    let broken = |e: rquickjs::Error| format!("JavaScript did not start: {e}");
    let runtime = Runtime::new().map_err(broken)?;
    runtime.set_memory_limit(MEMORY);
    runtime.set_max_stack_size(STACK / 4);
    runtime.set_interrupt_handler(Some(Box::new(move || clock.over().is_some())));
    let context = Context::full(&runtime).map_err(broken)?;
    context.with(|ctx| {
        let host = move |what: String, a: String, b: String| host(&what, &a, &b);
        let host = clock.check(&ctx, Function::new(ctx.clone(), host))?;
        let prelude: Function<'_> = clock.check(&ctx, ctx.eval(PRELUDE))?;
        let wavepost: Js<'_> = clock.check(&ctx, prelude.call((host, settings)))?;
        let module = clock.check(&ctx, Module::declare(ctx.clone(), "plugin.js", source))?;
        let (module, ended) = clock.check(&ctx, module.eval())?;
        clock.wait(&ctx, &ended)?;
        let module = clock.check(&ctx, module.namespace())?;
        then(&ctx, clock, &module, wavepost)
    })
}

fn read_head(source: &str) -> Result<Head, String> {
    let nothing = |_: &str, _: &str, _: &str| r#"{"ok":null}"#.to_owned();
    let head = inside(source, "{}", nothing, |ctx, clock, module, _| {
        let on: Js<'_> = clock.check(ctx, module.get("on"))?;
        if !on.is_function() {
            return Err("It has no \"export async function on(event, wavepost)\".".into());
        }
        let head: Js<'_> = clock.check(ctx, module.get("plugin"))?;
        let text = clock.check(ctx, ctx.json_stringify(head))?.ok_or("It has no \"export const plugin\".")?;
        clock.check(ctx, text.to_string())
    })?;
    let head: Head = serde_json::from_str(&head).map_err(|e| format!("plugin: {e}"))?;
    head.check()?;
    Ok(head)
}

struct Failure {
    why: String,
    /// It did not even stop when it was told to.
    stuck: bool,
}

/// On a thread that nothing else waits for. A few functions of JavaScript cannot be interrupted, and a thread that
/// hangs in one of them may not keep WavePost from ending.
async fn apart<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, Failure> {
    let failed = |why: String| Failure { why, stuck: false };
    let (tell, told) = oneshot::channel();
    let thread = std::thread::Builder::new().name("plugin".into()).stack_size(STACK);
    let run = move || drop(tell.send(guard::work(work).unwrap_or_else(|e| Err(e.to_string()))));
    thread.spawn(run).map_err(|e| failed(e.to_string()))?;
    match tokio::time::timeout(WHOLE + Duration::from_secs(10), told).await {
        Ok(Ok(done)) => done.map_err(failed),
        Ok(Err(_)) => Err(failed(guard::Broken.to_string())),
        Err(_) => {
            let why = "It could not be stopped, and uses the processor until WavePost starts again.";
            Err(Failure { why: why.into(), stuck: true })
        }
    }
}

/// What is known of a plugin since the start.
#[derive(Default)]
struct Book {
    lines: VecDeque<Line>,
    dropped: u64,
    /// In a row.
    failures: u32,
}

pub(crate) struct Desk {
    guard: crate::media::Guard,
    client: OnceLock<reqwest::Client>,
    changed: Notify,
    books: Mutex<HashMap<String, Book>>,
}

impl Desk {
    pub fn new(guard: crate::media::Guard) -> Self {
        Self { guard, client: OnceLock::new(), changed: Notify::new(), books: Mutex::default() }
    }

    fn book<T>(&self, id: &str, f: impl FnOnce(&mut Book) -> T) -> T {
        f(self.books.lock().entry(id.to_owned()).or_default())
    }

    fn write(&self, id: &str, text: &str) {
        let line = Line { at: now(), text: cut(text, 1000) };
        self.book(id, |book| {
            book.lines.push_back(line);
            if book.lines.len() > LINES {
                book.lines.pop_front();
            }
        });
    }

    fn client(&self) -> &reqwest::Client {
        self.client.get_or_init(|| {
            self.guard
                .put_on(crate::tls::client(crate::tls::trusting()))
                .timeout(FETCH)
                .redirect(reqwest::redirect::Policy::limited(5))
                .build()
                .expect("the HTTP client starts")
        })
    }
}

/// What one run did.
#[derive(Default)]
struct Did {
    /// It got something from WavePost. A run that did not only passed an event over, and says nothing about its health.
    used: AtomicBool,
    /// Messages.
    sent: AtomicU32,
}

/// What stands behind the `wavepost` of one event.
struct Host {
    core: Arc<Core>,
    id: String,
    caller: Caller,
    /// Of the event. An operation that names no device means this one.
    device: String,
    program: Handle,
    until: Instant,
    did: Arc<Did>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fetch {
    method: Option<String>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    #[serde(default)]
    body: Value,
}

fn input<T: DeserializeOwned>(text: &str) -> Result<T, ApiError> {
    serde_json::from_str(text).map_err(|e| wrong(e.to_string()))
}

impl Host {
    fn answer(&self, what: &str, a: &str, b: &str) -> String {
        let left = self.until.saturating_duration_since(Instant::now());
        let done = self.program.block_on(async { tokio::time::timeout(left, self.work(what, a, b)).await });
        let late = || Err(ApiError::new(504, "TIMEOUT", "The minute for this event is over."));
        match done.unwrap_or_else(|_| late()) {
            Ok(answer) => {
                self.did.used.fetch_or(what != "log", Relaxed);
                json!({ "ok": answer }).to_string()
            }
            Err(e) => json!({ "error": { "code": e.code, "message": e.message } }).to_string(),
        }
    }

    async fn work(&self, what: &str, a: &str, b: &str) -> Result<Value, ApiError> {
        match what {
            "call" => self.call(a, input(b)?).await,
            "fetch" => self.fetch(a, input(b)?).await,
            "keep" => self.keep(a, b).await,
            "kept" => {
                let sql = "SELECT unseal(value) FROM plugin_kept WHERE plugin_id = ?1 AND name = ?2";
                let one = |c: &rusqlite::Connection| c.query_row(sql, [&*self.id, a], |r| r.get::<_, String>(0));
                self.core.store.read_now(|c| one(c).optional())?.map_or(Ok(Value::Null), |text| input(&text))
            }
            "time" => {
                let here = jiff::Timestamp::now().in_tz(if a.is_empty() { "UTC" } else { a });
                let here = here.map_err(|_| wrong(format!("\"{a}\" is unknown. Write it like Europe/London.")))?;
                Ok(here.strftime("%Y-%m-%dT%H:%M:%S").to_string().into())
            }
            _ => {
                self.core.plugins.write(&self.id, a);
                Ok(Value::Null)
            }
        }
    }

    async fn call(&self, name: &str, mut input: Map<String, Value>) -> Result<Value, ApiError> {
        static ALL: LazyLock<Registry> = LazyLock::new(crate::ops::all);
        let op = ALL.find_either(name).filter(|op| !op.is_file);
        let op =
            op.ok_or_else(|| ApiError::new(404, "ROUTE_NOT_FOUND", format!("There is no operation \"{name}\".")))?;
        if op.takes_device() && !self.device.is_empty() {
            input.entry("device").or_insert_with(|| self.device.clone().into());
        }
        let answer = ALL.call(op, self.core.clone(), self.caller.clone(), None, input).await?;
        if op.name.starts_with("messages.send") {
            self.did.sent.fetch_add(1, Relaxed);
        }
        Ok(answer)
    }

    async fn fetch(&self, url: &str, wish: Fetch) -> Result<Value, ApiError> {
        let desk = &self.core.plugins;
        desk.guard.allows(url).await?;
        let method = wish.method.as_deref().unwrap_or("GET").to_ascii_uppercase();
        let method =
            reqwest::Method::from_bytes(method.as_bytes()).map_err(|_| wrong("method: Use one such as POST."))?;
        let mut asked = desk.client().request(method, url);
        for (name, value) in &wish.headers {
            asked = asked.header(name, value);
        }
        asked = match wish.body {
            Value::Null => asked,
            Value::String(text) => asked.body(text),
            other => asked.json(&other),
        };
        let failed = |e: reqwest::Error| ApiError::new(502, "FETCH_FAILED", format!("No answer from there: {e}"));
        let mut answer = asked.send().await.map_err(failed)?;
        let text = |v: &reqwest::header::HeaderValue| Value::from(String::from_utf8_lossy(v.as_bytes()));
        let headers: Map<String, Value> = answer.headers().iter().map(|(k, v)| (k.to_string(), text(v))).collect();
        let mut body = Vec::new();
        while let Some(part) = answer.chunk().await.map_err(failed)? {
            if body.len() + part.len() > FETCHED {
                return Err(ApiError::new(502, "FETCH_FAILED", "The answer is larger than 2 MB."));
            }
            body.extend_from_slice(&part);
        }
        let status = answer.status().as_u16();
        Ok(json!({ "status": status, "headers": headers, "body": String::from_utf8_lossy(&body) }))
    }

    async fn keep(&self, name: &str, value: &str) -> Result<Value, ApiError> {
        let (id, name, value) = (self.id.clone(), name.to_owned(), value.to_owned());
        let sql = "INSERT INTO plugin_kept (plugin_id, name, value) SELECT ?1, ?2, seal(?3) WHERE ?4 + (
                SELECT coalesce(sum(octet_length(name) + octet_length(unseal(value))), 0)
                FROM plugin_kept WHERE plugin_id = ?1 AND name <> ?2
            ) <= ?5 ON CONFLICT (plugin_id, name) DO UPDATE SET value = excluded.value";
        let size = i64::try_from(name.len() + value.len()).unwrap_or(i64::MAX);
        let done = self.core.store.write(move |c| {
            if value == "null" {
                return c.execute("DELETE FROM plugin_kept WHERE plugin_id = ?1 AND name = ?2", [id, name]).map(|_| 1);
            }
            c.execute(sql, params![id, name, value, size.min(KEPT + 1), KEPT])
        });
        if done.await? == 0 {
            return Err(ApiError::new(413, "KEPT_TOO_MUCH", "A plugin can keep 1 MB."));
        }
        Ok(Value::Null)
    }
}

const ROW: &str = "SELECT head, device_id, permissions, unseal(settings) AS settings, paused, sha256, created_at, updated_at, last_error,
    last_error_at, since, source, sent, last_sent_at FROM plugins";

/// With its secrets among the settings.
struct Stored {
    plugin: Plugin,
    since: i64,
    source: String,
}

fn parsed<T: DeserializeOwned>(r: &Row<'_>, n: usize) -> rusqlite::Result<T> {
    let text: String = r.get(n)?;
    serde_json::from_str(&text)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(n, rusqlite::types::Type::Text, e.into()))
}

fn stored(r: &Row<'_>) -> rusqlite::Result<Stored> {
    let (head, settings): (Head, Settings) = (parsed(r, 0)?, parsed(r, 3)?);
    let paused: Option<String> = r.get(4)?;
    let filled = |f: &&Field| settings.contains_key(&f.name);
    let plugin = Plugin {
        device: r.get(1)?,
        permissions: parsed(r, 2)?,
        secrets: head.fields.iter().filter(|f| f.kind == Kind::Secret).filter(filled).map(|f| f.name.clone()).collect(),
        waits_for: head.fields.iter().filter(|f| f.must && !filled(f)).map(|f| f.name.clone()).collect(),
        settings,
        paused: paused.is_some(),
        paused_because: paused.filter(|why| !why.is_empty()),
        sha256: r.get(5)?,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
        last_error: r.get(8)?,
        last_error_at: r.get(9)?,
        sent: r.get(12)?,
        last_sent_at: r.get(13)?,
        head,
    };
    Ok(Stored { plugin, since: r.get(10)?, source: r.get(11)? })
}

impl Stored {
    fn shown(mut self) -> Plugin {
        let secrets = &self.plugin.secrets;
        self.plugin.settings.retain(|name, _| !secrets.contains(name));
        self.plugin
    }

    fn is_awake(&self) -> bool {
        !self.plugin.paused && self.plugin.waits_for.is_empty()
    }

    fn wants(&self, event: &Event) -> bool {
        event.id.is_none_or(|id| id > self.since)
            && self.plugin.device.as_ref().is_none_or(|d| *d == event.device)
            && self.plugin.head.events.iter().any(|wish| named(wish, &event.event))
    }
}

/// A key for some devices has nothing to do with the plugins of others.
fn may_touch(caller: &Caller, device: Option<&str>) -> Result<(), ApiError> {
    match device {
        Some(device) => caller.may_use(device),
        None if caller.devices.is_empty() => Ok(()),
        None => {
            let text = "This API key is for some devices, and this plugin is for all of them. Name a device.";
            Err(ApiError::new(403, "KEY_FOR_SOME_DEVICES", text))
        }
    }
}

const NEWEST: &str = "SELECT coalesce(max(seq), 0) FROM events";

impl Core {
    fn stored_plugins(&self) -> Result<Vec<Stored>, ApiError> {
        let sql = format!("{ROW} ORDER BY created_at, id");
        Ok(self.store.read_now(|c| c.prepare_cached(&sql)?.query_map([], stored)?.collect())?)
    }

    fn stored_plugin(&self, id: &str) -> Result<Option<Stored>, ApiError> {
        let sql = format!("{ROW} WHERE id = ?1");
        Ok(self.store.read_now(|c| c.prepare_cached(&sql)?.query_row([id], stored).optional())?)
    }

    fn own_plugin(&self, caller: &Caller, id: &str) -> Result<Stored, ApiError> {
        let missing = || ApiError::new(404, "PLUGIN_NOT_FOUND", format!("There is no plugin \"{id}\" here."));
        let found = self.stored_plugin(id)?.ok_or_else(missing)?;
        may_touch(caller, found.plugin.device.as_deref())?;
        Ok(found)
    }

    /// The device a plugin gets, or nothing for all of them, and what it may do. Never more than who asks may do.
    fn plugin_may(&self, caller: &Caller, device: Option<String>, all: &[Scope]) -> Result<Option<String>, ApiError> {
        if self.settings.guests > 0 {
            return Err(ApiError::new(403, "NOT_ON_A_PLAYGROUND", "A playground has no plugins."));
        }
        let device = device.filter(|d| d != "*" && !d.is_empty());
        may_touch(caller, device.as_deref())?;
        if let Some(device) = &device {
            self.line(device)?;
        }
        if all.is_empty() {
            return Err(wrong("permissions: Give the plugin at least one permission."));
        }
        all.iter().try_for_each(|scope| caller.may(*scope))?;
        Ok(device)
    }

    pub fn plugins(&self, caller: &Caller) -> Result<Vec<Plugin>, ApiError> {
        let mut all = self.stored_plugins()?;
        all.retain(|p| may_touch(caller, p.plugin.device.as_deref()).is_ok());
        Ok(all.into_iter().map(Stored::shown).collect())
    }

    pub fn plugin(&self, caller: &Caller, id: &str) -> Result<WithSource, ApiError> {
        let mut found = self.own_plugin(caller, id)?;
        let source = std::mem::take(&mut found.source);
        Ok(WithSource { plugin: found.shown(), source })
    }

    pub async fn plugin_catalog(&self) -> Result<Vec<Head>, ApiError> {
        static HEADS: tokio::sync::OnceCell<Vec<Head>> = tokio::sync::OnceCell::const_new();
        let read = || apart(|| CATALOG.iter().map(|(_, source)| read_head(source)).collect());
        let heads = HEADS.get_or_try_init(read).await;
        heads.cloned().map_err(|e| ApiError::from(anyhow::anyhow!(e.why)))
    }

    /// The same id once more is a newer version of it: the source changes, and the rest stays.
    pub async fn install_plugin(&self, caller: &Caller, wish: Install) -> Result<Plugin, ApiError> {
        let source = match (wish.from, wish.source) {
            (Some(id), None) => {
                let found = CATALOG.iter().find(|(name, _)| *name == id);
                let missing = || ApiError::new(404, "PLUGIN_NOT_FOUND", format!("The catalog has no plugin \"{id}\"."));
                found.ok_or_else(missing)?.1.to_owned()
            }
            (None, Some(source)) if source.len() <= LONGEST => source,
            (None, Some(_)) => return Err(wrong("source: A plugin has at most 256 KB.")),
            _ => return Err(wrong("Send either \"from\" or \"source\".")),
        };
        let permissions = wish.permissions.clone().unwrap_or_else(|| vec![Scope::Read, Scope::Send]);
        // Before its code runs for the first time.
        self.plugin_may(caller, wish.device.clone(), &permissions)?;
        let text = source.clone();
        let head = apart(move || read_head(&text)).await;
        let head = head.map_err(|e| ApiError::new(422, "PLUGIN_BROKEN", format!("source: {}", e.why)))?;
        let old = self.stored_plugin(&head.id)?.map(|old| old.plugin);
        if let Some(old) = &old {
            may_touch(caller, old.device.as_deref())?;
        }
        let (device, permissions, settings) = match old {
            Some(old) => (wish.device.or(old.device), wish.permissions.unwrap_or(old.permissions), old.settings),
            None => (wish.device, permissions, Settings::new()),
        };
        let device = self.plugin_may(caller, device, &permissions)?;
        let settings = head.settle(settings, wish.settings)?;
        let (id, at, sha256) = (head.id.clone(), now(), hex::encode(Sha256::digest(&source)));
        let row = [json!(head).to_string(), json!(settings).to_string(), json!(permissions).to_string()];
        let sql = format!(
            "INSERT INTO plugins (id, device_id, source, sha256, head, settings, permissions, since, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, seal(?6), ?7, ({NEWEST}), ?8, ?8)
             ON CONFLICT (id) DO UPDATE SET device_id = excluded.device_id, source = excluded.source,
                sha256 = excluded.sha256, head = excluded.head, settings = excluded.settings,
                permissions = excluded.permissions, since = excluded.since, updated_at = excluded.updated_at,
                paused = iif(paused = '', '', NULL), last_error = NULL, last_error_at = NULL"
        );
        let [head, settings, permissions] = row;
        let key = id.clone();
        let row = move |c: &rusqlite::Connection| {
            c.execute(&sql, params![key, device, source, sha256, head, settings, permissions, at])
        };
        self.store.write(row).await?;
        self.changed_plugin(caller, &id)
    }

    fn changed_plugin(&self, caller: &Caller, id: &str) -> Result<Plugin, ApiError> {
        self.plugins.book(id, |book| book.failures = 0);
        self.plugins.changed.notify_one();
        self.own_plugin(caller, id).map(Stored::shown)
    }

    pub async fn change_plugin(&self, caller: &Caller, wish: Change) -> Result<Plugin, ApiError> {
        let old = self.own_plugin(caller, &wish.id)?;
        let permissions = wish.permissions.unwrap_or(old.plugin.permissions);
        let device = self.plugin_may(caller, wish.device.or(old.plugin.device), &permissions)?;
        // What went wrong with the old settings says nothing about the new ones.
        let fresh = !wish.settings.is_empty();
        let settings = json!(old.plugin.head.settle(old.plugin.settings, wish.settings)?).to_string();
        let (id, permissions, at) = (wish.id.clone(), json!(permissions).to_string(), now());
        // A plugin that wakes up again does not answer what came in while it slept.
        let sql = format!(
            "UPDATE plugins SET device_id = ?2, settings = seal(?3), permissions = ?4, updated_at = ?5,
                since = iif(?7, ({NEWEST}), since), paused = CASE ?6 WHEN 1 THEN '' WHEN 0 THEN NULL ELSE paused END,
                last_error = iif(?8, NULL, last_error), last_error_at = iif(?8, NULL, last_error_at)
             WHERE id = ?1"
        );
        let wakes = !old.plugin.waits_for.is_empty() || old.plugin.paused;
        let row = move |c: &rusqlite::Connection| {
            c.execute(&sql, params![id, device, settings, permissions, at, wish.paused, wakes, fresh])
        };
        self.store.write(row).await?;
        self.changed_plugin(caller, &wish.id)
    }

    pub async fn remove_plugin(&self, caller: &Caller, id: &str) -> Result<(), ApiError> {
        self.own_plugin(caller, id)?;
        let row = id.to_owned();
        self.store.write(move |c| c.execute("DELETE FROM plugins WHERE id = ?1", [row])).await?;
        self.plugins.books.lock().remove(id);
        self.plugins.changed.notify_one();
        Ok(())
    }

    pub fn plugin_log(&self, caller: &Caller, id: &str) -> Result<Log, ApiError> {
        self.own_plugin(caller, id)?;
        Ok(self.plugins.book(id, |book| Log { lines: book.lines.iter().cloned().collect(), dropped: book.dropped }))
    }

    fn awake_plugins(&self) -> Vec<Stored> {
        let mut all = self.stored_plugins().unwrap_or_else(|e| {
            tracing::error!(error = e.message, "the plugins cannot be read");
            Vec::new()
        });
        all.retain(Stored::is_awake);
        all
    }

    /// Lets one plugin work on one event.
    async fn plugin_hears(&self, one: Stored, event: Event, did: Arc<Did>) -> Result<(), Failure> {
        let Plugin { head, device, permissions, settings, .. } = one.plugin;
        let caller = Caller {
            id: Some(format!("plugin:{}", head.id)),
            name: format!("plugin {}", head.id),
            address: None,
            scopes: permissions,
            devices: device.into_iter().collect(),
            bound: None,
            key: None,
        };
        let until = Instant::now() + WHOLE;
        let host = Host {
            core: self.arc(),
            id: head.id,
            caller,
            device: event.device.clone(),
            program: Handle::current(),
            until,
            did,
        };
        let (event, settings) = (json!(event).to_string(), json!(settings).to_string());
        apart(move || {
            let host = move |what: &str, a: &str, b: &str| host.answer(what, a, b);
            inside(&one.source, &settings, host, |ctx, clock, module, wavepost| {
                let on: Function<'_> = clock.check(ctx, module.get("on"))?;
                let event = clock.check(ctx, ctx.json_parse(event))?;
                let answer: Js<'_> = clock.check(ctx, on.call((event, wavepost)))?;
                answer.as_promise().map_or(Ok(()), |promise| clock.wait(ctx, promise))
            })
        })
        .await
    }

    async fn note_plugin(&self, id: String, done: Result<(), Failure>, did: &Did, ailed: bool) -> Result<(), ApiError> {
        let failures = self.plugins.book(&id, |book| {
            book.failures = if done.is_ok() { 0 } else { book.failures + 1 };
            book.failures
        });
        let sent = did.sent.load(Relaxed);
        let heals = done.is_ok() && ailed && did.used.load(Relaxed);
        let (why, pause) = match done {
            Ok(()) if sent == 0 && !heals => return Ok(()),
            Ok(()) => (None, None),
            Err(Failure { why, stuck }) => {
                self.plugins.write(&id, &format!("Failed: {why}"));
                let pause = match failures {
                    _ if stuck => Some(why.clone()),
                    FAILURES.. => Some(format!("It failed {failures} times in a row, the last time with: {why}")),
                    _ => None,
                };
                (Some(why), pause)
            }
        };
        let stops = pause.is_some();
        let sql = "UPDATE plugins SET sent = sent + ?2, last_sent_at = iif(?2 > 0, ?3, last_sent_at),
                last_error = iif(?5, NULL, coalesce(?4, last_error)),
                last_error_at = iif(?5, NULL, iif(?4 IS NULL, last_error_at, ?3)), paused = coalesce(paused, ?6)
             WHERE id = ?1";
        self.store.write(move |c| c.execute(sql, params![id, sent, now(), why, heals, pause])).await?;
        if stops {
            self.plugins.changed.notify_one();
        }
        Ok(())
    }
}

/// One event after the other, for one plugin.
async fn work(core: Arc<Core>, id: String, mut queue: mpsc::Receiver<Event>) {
    while let Some(event) = queue.recv().await {
        // Read again for every event: its settings may be new, or it may be gone.
        let one = match core.stored_plugin(&id) {
            Ok(Some(one)) if one.is_awake() && one.wants(&event) => one,
            _ => continue,
        };
        let (did, ailed) = (Arc::new(Did::default()), one.plugin.last_error.is_some());
        let done = core.plugin_hears(one, event, did.clone()).await;
        if let Err(e) = core.note_plugin(id.clone(), done, &did, ailed).await {
            tracing::warn!(plugin = id, error = e.message, "how a plugin did could not be written down");
        }
    }
}

/// Hands every event to the plugins that wait for it. Without a plugin nothing is read.
pub(crate) async fn run(core: Weak<Core>) {
    let Some(newest) = core.upgrade().map(|c| c.store.read_now(|c| c.query_row(NEWEST, [], |r| r.get::<_, i64>(0))))
    else {
        return;
    };
    let start = newest.unwrap_or(0);
    let mut queues: HashMap<String, mpsc::Sender<Event>> = HashMap::new();
    loop {
        let Some(core) = core.upgrade() else { return };
        let mut awake = core.awake_plugins();
        let Some(since) = awake.iter().map(|p| p.since).min() else {
            queues.clear();
            core.plugins.changed.notified().await;
            continue;
        };
        let mut events = std::pin::pin!(core.events(Caller::owner(), Filter::default(), Some(since.max(start))));
        while !awake.is_empty() {
            let event = tokio::select! {
                // First, so that a new plugin hears what comes right after its installation.
                biased;
                () = core.plugins.changed.notified() => {
                    awake = core.awake_plugins();
                    queues.retain(|id, _| awake.iter().any(|p| p.plugin.head.id == *id));
                    continue;
                }
                event = events.next() => event,
            };
            let Some(event) = event else { break };
            for one in awake.iter().filter(|p| p.wants(&event)) {
                let id = &one.plugin.head.id;
                queues.retain(|_, queue| !queue.is_closed());
                let queue = queues.entry(id.clone()).or_insert_with(|| {
                    let (to, from) = mpsc::channel(QUEUE);
                    tokio::spawn(work(core.clone(), id.clone(), from));
                    to
                });
                if queue.try_send(event.clone()).is_err() {
                    core.plugins.book(id, |book| book.dropped += 1);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalog_lists_what_is_in_the_program() {
        let list: Vec<Value> = serde_json::from_str(include_str!("../plugins/catalog.json")).unwrap();
        assert_eq!(list.len(), CATALOG.len());
        for (one, (id, source)) in list.iter().zip(CATALOG) {
            let head = read_head(source).unwrap();
            assert_eq!((&*head.id, one["id"].as_str().unwrap()), (*id, *id));
            assert_eq!((one["name"].as_str(), one["about"].as_str()), (Some(&*head.name), Some(&*head.about)));
            assert_eq!(one["file"], format!("{id}.js"));
            assert_eq!(one["sha256"], hex::encode(Sha256::digest(source)), "write the new sha256 of {id}");
        }
    }

    #[test]
    fn a_head_that_is_wrong_is_told() {
        let head = |more: &str| {
            let head = format!("{{ id: 'a', name: 'A', about: '', version: '1', events: ['message'], {more} }}");
            read_head(&format!("export const plugin = {head}; export function on() {{}}"))
        };
        assert!(head("").is_ok());
        for (more, why) in [
            ("id: 'A b'", "id:"),
            ("events: ['mesage']", "mesage"),
            ("fields: [{ name: 'x', label: 'X', kind: 'choice' }]", "choices"),
            ("other: 1", "other"),
        ] {
            assert!(head(more).unwrap_err().contains(why), "{more}");
        }
        assert!(read_head("export const plugin = {};").unwrap_err().contains("export async function on"));
        assert!(read_head("import 'fs'; export function on() {}").is_err());
    }
}
