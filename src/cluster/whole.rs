//! One operation for the whole cluster. The shard that is asked knows which shards the answer comes from, asks them
//! through its parent and joins what they say. So every way in, from REST to MCP and the forms of other gateways, gives
//! the answer of all machines.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use futures_util::{Stream, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tokio::sync::mpsc;

use super::{TOKEN, others, shard, token};
use crate::core::{ApiError, Core, now};
use crate::events::Event;
use crate::ops::{Caller, Op, Registry, Scope, Verb};

/// The address of the parent of this shard, and how many shards there are.
static PARENT: LazyLock<(String, u16)> = LazyLock::new(|| {
    let read = |name: &str| std::env::var(name).unwrap_or_default();
    (read("WAVEPOST_SHARD_DOOR"), read("WAVEPOST_SHARDS").parse().unwrap_or(1))
});
/// Events of another shard may be a moment late, and a client names one number for all of them.
const LATE: i64 = 5_000_000;
/// The list of events ends this long ago, so that nothing comes later with a smaller number.
const SETTLED: i64 = 1_500_000;

/// Where an operation runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Way {
    /// Where the number with this name lives.
    Of(String),
    /// Where the only number is.
    Only,
    /// In the first shard, which has what all share.
    First,
    /// Where the fewest numbers are.
    Fewest,
    /// In the first shard that knows it.
    Whoever,
    /// In all of them, and the answers become one.
    All,
}

/// Who asks. The other shard knows the same keys, with their limits. A plugin has none, so what it may do goes along.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Who {
    id: Option<String>,
    name: String,
    address: Option<std::net::IpAddr>,
    scopes: Vec<Scope>,
    devices: Vec<String>,
    limited: bool,
}

impl Who {
    fn of(caller: &Caller) -> Self {
        let Caller { id, name, address, scopes, devices, bound, .. } = caller.clone();
        Self { id, name, address, scopes, devices, limited: bound.is_some() }
    }

    pub(super) fn here(self, core: &Core) -> Result<Caller, ApiError> {
        let Self { id, name, address, scopes, devices, limited } = self;
        if let Some(known) = core.access.caller_of(id.as_deref()) {
            return Ok(Caller { address, ..known });
        }
        if limited {
            return Err(away("this key is new"));
        }
        Ok(Caller { id, name, address, scopes, devices, bound: None, key: None })
    }
}

/// Goes from one shard to another.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Asked {
    pub op: String,
    pub who: Who,
    pub again: Option<String>,
    pub input: Map<String, Value>,
    /// Whether it writes down who did it. Of several that do the same, one does.
    pub noted: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Fault {
    status: u16,
    code: String,
    message: String,
}

fn away(e: impl std::fmt::Display) -> ApiError {
    ApiError::new(503, "SHARD_AWAY", format!("A part of the cluster does not answer: {e}. Try again in a moment."))
}

/// A code is a word of the program, and from another shard it comes as a text. There are few of them, so each is kept once.
pub(super) fn word(text: String) -> &'static str {
    static WORDS: LazyLock<parking_lot::Mutex<std::collections::HashSet<&'static str>>> =
        LazyLock::new(Default::default);
    let mut words = WORDS.lock();
    if let Some(known) = words.get(text.as_str()) {
        return known;
    }
    if words.len() > 5000 {
        return "FAULT";
    }
    let word: &'static str = text.leak();
    words.insert(word);
    word
}

/// Asks the parent, which passes it on to where `to` lives: a number, `first`, `fewest`, `only`, `each` or `of-NAME`.
async fn send(
    verb: reqwest::Method,
    to: &str,
    what: &str,
    body: Option<&Value>,
) -> Result<reqwest::Response, ApiError> {
    let (door, _) = &*PARENT;
    let url = format!("http://{door}/inside/to/{to}/{what}");
    let mut ask = super::door::plain().map_err(away)?.request(verb, url).header(TOKEN, token().unwrap_or_default());
    if let Some(body) = body {
        ask = ask.json(body);
    }
    ask.send().await.map_err(away)
}

pub(super) fn fault_of(e: &ApiError) -> Value {
    json!({ "status": e.status, "code": e.code, "message": e.message })
}

async fn ask(to: &str, asked: &Asked) -> Result<Value, ApiError> {
    tell_one(to, "op", asked).await
}

/// Only the first shard may do this, and it says how it went.
pub(crate) async fn first(what: &str, body: &impl Serialize) -> Result<(), ApiError> {
    tell_one("1", what, body).await
}

async fn tell_one<A: serde::de::DeserializeOwned>(to: &str, what: &str, body: &impl Serialize) -> Result<A, ApiError> {
    let body = serde_json::to_value(body).map_err(anyhow::Error::from)?;
    let answer = send(reqwest::Method::POST, to, what, Some(&body)).await?;
    if !answer.status().is_success() {
        return Err(away(answer.status()));
    }
    match answer.json::<Result<A, Fault>>().await.map_err(away)? {
        Ok(value) => Ok(value),
        Err(e) => Err(ApiError::new(e.status, word(e.code), e.message)),
    }
}

/// Gives something to the shard of a number, and brings back what it says.
pub(crate) async fn post<T: Serialize, A: serde::de::DeserializeOwned>(
    device: &str,
    what: &str,
    body: &T,
) -> Result<A, ApiError> {
    let name = urlencoding(device);
    let body = serde_json::to_value(body).map_err(anyhow::Error::from)?;
    let answer = send(reqwest::Method::POST, &format!("of-{name}"), &format!("{what}/{name}"), Some(&body)).await?;
    match answer.status().as_u16() {
        200 => answer.json().await.map_err(away),
        404 => Err(ApiError::new(404, "DEVICE_NOT_FOUND", format!("There is no device \"{device}\"."))),
        status => Err(away(status)),
    }
}

/// Nothing means that it runs here, as in a gateway of its own.
pub(crate) fn way(op: &Op, core: &Core, caller: &Caller, input: &Map<String, Value>) -> Option<Way> {
    let here = shard()?;
    let named = input.get("device").and_then(Value::as_str).filter(|d| !d.is_empty() && *d != "default");
    if op.takes_device() {
        let only = || caller.devices.first().filter(|d| caller.devices.len() == 1 && !d.ends_with('*'));
        return match named.map(str::to_owned).or_else(|| only().cloned()) {
            Some(name) => core.line(&name).is_err().then_some(Way::Of(name)),
            None => (others() == 1 && core.line_ids().is_empty()).then_some(Way::Only),
        };
    }
    let reads = op.verb == Verb::Get;
    let way = match op.name {
        "webhooks.create" | "webhooks.list" | "events.list" if named.is_some() => {
            let name = named.unwrap_or_default();
            return core.line(name).is_err().then(|| Way::Of(name.to_owned()));
        }
        "devices.create" | "devices.import" | "cloud.sign_up" => Way::Fewest,
        "webhooks.get" | "webhooks.update" | "webhooks.delete" | "webhooks.test" | "webhooks.resend" | "media.get" => {
            Way::Whoever
        }
        "devices.list"
        | "devices.tags"
        | "devices.stop_many"
        | "devices.start_many"
        | "devices.purge"
        | "keys.list"
        | "messages.waiting"
        | "messages.everywhere"
        | "events.list"
        | "webhooks.list"
        | "webhooks.deliveries"
        | "webhooks.resend_failed"
        | "proxies.list"
        | "chatwoot.list"
        | "server.restart"
        | "server.stats"
        | "server.audit"
        | "server.log"
        | "server.health"
        | "server.metrics"
        | "media.delete" => Way::All,
        "plugins.log" => Way::All,
        name if name.starts_with("plugins.") && !reads => Way::All,
        _ if here == 1 => return None,
        _ => Way::First,
    };
    Some(way)
}

pub(crate) async fn call(
    registry: &Registry,
    op: &Op,
    core: Arc<Core>,
    caller: Caller,
    again: Option<String>,
    input: Map<String, Value>,
    way: Way,
) -> Result<Value, ApiError> {
    let asked =
        Asked { op: op.name.into(), who: Who::of(&caller), again: again.clone(), input: input.clone(), noted: true };
    if matches!(op.name, "server.change_settings" | "server.update") {
        caller.may_run(op)?;
        let text = "This gateway runs on several machines, and each has its own settings and program. \
                    Change them there, one machine after the other. Its numbers move to the others meanwhile.";
        return Err(ApiError::new(409, "SEVERAL_MACHINES", text));
    }
    match way {
        Way::Of(name) => match ask(&format!("of-{}", urlencoding(&name)), &asked).await {
            // Nobody has it, so this shard says so in the usual words.
            Err(e) if e.code == "NOWHERE" => registry.run(op, core, caller, again, input, true).await,
            done => done,
        },
        Way::Only => ask("only", &asked).await,
        Way::First => ask("first", &asked).await,
        Way::Fewest => {
            if let Some(id) = input.get("id").and_then(Value::as_str)
                && lives(id).await?
            {
                return Err(ApiError::new(409, "DEVICE_ALREADY_EXISTS", format!("device {id} already exists")));
            }
            ask("fewest", &asked).await
        }
        Way::Whoever => {
            let mut last = None;
            for n in 1..=PARENT.1 {
                match ask(&n.to_string(), &asked).await {
                    Err(e) if e.status == 404 => last = last.or(Some(e)),
                    done => return done,
                }
            }
            Err(last.unwrap_or_else(|| away("nobody")))
        }
        Way::All if op.name == "events.list" => events_list(asked).await,
        Way::All => {
            let several = asked.input.contains_key("devices") && op.name.ends_with("_many");
            let answers = all(&asked).await;
            let missing = |e: &ApiError| e.status == 404;
            let (mut found, mut gone) = (Vec::new(), None);
            for answer in answers {
                match answer {
                    Ok(value) => found.push(value),
                    Err(e) if missing(&e) => gone = gone.or(Some(e)),
                    // A list without the numbers of one machine would look complete.
                    Err(e) => return Err(e),
                }
            }
            match gone {
                Some(e) if found.is_empty() => Err(e),
                _ => Ok(join(op.name, &input, found, several)),
            }
        }
    }
}

/// Every shard at once. The answer of the first one stands first, and only that one writes down who asked.
async fn all(quiet: &Asked) -> Vec<Result<Value, ApiError>> {
    let one = |n: u16| async move { ask(&n.to_string(), &Asked { noted: n == 1, ..quiet.clone() }).await };
    futures_util::future::join_all((1..=PARENT.1).map(one)).await
}

/// A name as a part of an address.
fn urlencoding(name: &str) -> String {
    let safe = |b: u8| b.is_ascii_alphanumeric() || b"-._~".contains(&b);
    name.bytes().map(|b| if safe(b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Whether a number has this name anywhere.
async fn lives(name: &str) -> Result<bool, ApiError> {
    let answer = send(reqwest::Method::GET, &format!("of-{}", urlencoding(name)), "names", None).await?;
    found(answer.status())
}

fn found(status: reqwest::StatusCode) -> Result<bool, ApiError> {
    match status {
        reqwest::StatusCode::NOT_FOUND => Ok(false),
        status if status.is_success() => Ok(true),
        status => Err(away(status)),
    }
}

/// Tells the parent that something changed which all shards have to know, and comes back when they do.
async fn tell(what: &str) {
    if shard().is_none() {
        return;
    }
    let (door, _) = &*PARENT;
    let client = match super::door::plain() {
        Ok(client) => client,
        Err(e) => return tracing::warn!("The other shards hear of a change a little later: {e}"),
    };
    let told = client.post(format!("http://{door}/inside/{what}")).header(TOKEN, token().unwrap_or_default());
    match told.timeout(Duration::from_secs(10)).send().await.and_then(reqwest::Response::error_for_status) {
        Ok(_) => {}
        // The parent looks every second, so it only takes longer.
        Err(e) => tracing::warn!("The other shards hear of a change a little later: {e}"),
    }
}

/// After a change of what all shards share.
pub(crate) async fn shared_changed() {
    tell("spread").await;
}

/// After a number came or went.
pub(crate) async fn numbers_changed() {
    tell("look").await;
}

/// A file that another shard has and that has not reached the bucket yet.
pub(crate) async fn file(id: &str) -> Result<Option<reqwest::Response>, ApiError> {
    if shard().is_none() {
        return Ok(None);
    }
    let answer = send(reqwest::Method::GET, "each", &format!("file/{id}"), None).await?;
    Ok(found(answer.status())?.then_some(answer))
}

fn number(value: &Value, name: &str) -> i64 {
    value.get(name).and_then(Value::as_i64).unwrap_or_default()
}

fn text<'a>(value: &'a Value, name: &str) -> &'a str {
    value.get(name).and_then(Value::as_str).unwrap_or_default()
}

/// The rows of all answers. `field` is where an answer has them, when it is not a list itself.
fn rows(all: Vec<Value>, field: Option<&str>) -> Vec<Value> {
    let list = |mut v: Value| {
        let rows = match field {
            Some(name) => v.get_mut(name).map(Value::take),
            None => Some(v),
        };
        match rows {
            Some(Value::Array(rows)) => rows,
            _ => Vec::new(),
        }
    };
    all.into_iter().flat_map(list).collect()
}

/// Numbers are added, lists follow each other, and of everything else the first one stands.
fn add(into: &mut Value, more: Value) {
    match (into, more) {
        (Value::Number(a), Value::Number(b)) => {
            let whole = a.as_i64().zip(b.as_i64()).map(|(a, b)| (a + b).into());
            let sum = whole.or_else(|| serde_json::Number::from_f64(a.as_f64()? + b.as_f64()?));
            *a = sum.unwrap_or_else(|| a.clone());
        }
        (Value::Object(a), Value::Object(b)) => {
            for (name, value) in b {
                match a.get_mut(&name) {
                    Some(old) => add(old, value),
                    None => drop(a.insert(name, value)),
                }
            }
        }
        (Value::Array(a), Value::Array(b)) => a.extend(b),
        (a @ Value::Null, b) => *a = b,
        _ => {}
    }
}

/// One row for each `key`, in the order in which they came.
fn by(rows: Vec<Value>, key: &str, mut same: impl FnMut(&mut Value, Value)) -> Vec<Value> {
    let (mut all, mut places) = (Vec::<Value>::new(), BTreeMap::<String, usize>::new());
    for row in rows {
        let name = row[key].to_string();
        if let Some(place) = places.get(&name) {
            same(&mut all[*place], row);
        } else {
            places.insert(name, all.len());
            all.push(row);
        }
    }
    all
}

/// One answer out of the answers of all shards. The first shard stands first.
fn join(op: &str, input: &Map<String, Value>, all: Vec<Value>, several: bool) -> Value {
    let limit = |usual: u64| usize::try_from(input.get("limit").and_then(Value::as_u64).unwrap_or(usual)).unwrap_or(50);
    let keep_first = |_: &mut Value, _: Value| {};
    match op {
        "devices.list" | "chatwoot.list" => {
            let mut rows = rows(all, None);
            rows.sort_by(|a, b| {
                (number(a, "created_at"), text(a, "id")).cmp(&(number(b, "created_at"), text(b, "id")))
            });
            rows.into()
        }
        "messages.waiting" => {
            let mut rows = rows(all, None);
            rows.sort_by_key(|m| number(m, "created_at"));
            rows.into()
        }
        "messages.everywhere" => {
            let names = all.iter().map(|a| a["names"].clone()).reduce(|mut a, b| {
                add(&mut a, b);
                a
            });
            let total: Option<i64> = all.iter().filter_map(|a| a["total"].as_i64()).reduce(|a, b| a + b);
            let rest = all.first().cloned().unwrap_or_default();
            let mut rows = rows(all, Some("messages"));
            rows.sort_by_key(|m| Reverse(number(m, "created_at")));
            rows.truncate(limit(50).clamp(1, 200));
            let mut whole = rest;
            whole["messages"] = rows.into();
            if let Some(names) = names.filter(|n| !n.is_null()) {
                whole["names"] = names;
            }
            if let Some(total) = total {
                whole["total"] = total.into();
            }
            whole
        }
        "devices.tags" => {
            let mut tags = by(rows(all, None), "tag", |old, new| add(&mut old["devices"], new["devices"].clone()));
            tags.sort_by(|a, b| text(a, "tag").cmp(text(b, "tag")));
            for tag in &mut tags {
                if let Some(devices) = tag["devices"].as_array_mut() {
                    devices.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
                }
            }
            tags.into()
        }
        // Whoever does not have a number says that it is missing, and the one that has it says how it went.
        "devices.stop_many" | "devices.start_many" => {
            let better = |old: &mut Value, new: Value| {
                if new["ok"] == true || text(old, "error").starts_with("There is no device") {
                    *old = new;
                }
            };
            let rows = rows(all, None);
            if several { by(rows, "id", better).into() } else { rows.into() }
        }
        "keys.list" => by(rows(all, None), "id", |old, new| {
            if number(&new, "last_used_at") > number(old, "last_used_at") {
                old["last_used_at"] = new["last_used_at"].clone();
            }
        })
        .into(),
        "proxies.list" => by(rows(all, None), "id", |old, new| {
            for field in ["devices", "numbers"] {
                if let Some(more) = new.get(field) {
                    add(&mut old[field], more.clone());
                }
            }
        })
        .into(),
        "webhooks.list" => by(rows(all, None), "id", keep_first).into(),
        "webhooks.deliveries" => {
            let mut rows = rows(all, None);
            rows.sort_by_key(|d| Reverse(number(d, "id")));
            rows.truncate(limit(50));
            rows.into()
        }
        "server.log" => {
            let mut rows = rows(all, None);
            rows.sort_by_key(|l| Reverse(number(l, "at")));
            rows.truncate(300);
            rows.into()
        }
        "server.audit" => {
            let more = all.iter().any(|page| !page["next_before"].is_null());
            let mut rows = rows(all, Some("entries"));
            rows.sort_by_key(|e| Reverse(number(e, "seq")));
            let cut = rows.len() > limit(100);
            rows.truncate(limit(100).clamp(1, 1000));
            let next = rows.last().map(|e| number(e, "seq")).filter(|_| cut || more);
            for row in rows.iter_mut().filter_map(Value::as_object_mut) {
                row.remove("seq");
            }
            json!({ "entries": rows, "next_before": next })
        }
        "server.health" => health(all),
        "server.stats" => stats(all),
        "server.metrics" => {
            let first = all.first().cloned().unwrap_or_default();
            let mut whole = sum(all);
            for name in ["started_at", "uptime_seconds"] {
                whole[name] = first[name].clone();
            }
            for name in
                ["disk_total_bytes", "disk_free_bytes", "container_memory_bytes", "container_memory_limit_bytes"]
            {
                if let Some(value) = first["system"].get(name) {
                    whole["system"][name] = value.clone();
                }
            }
            whole
        }
        "webhooks.resend_failed" | "devices.purge" => sum(all),
        "plugins.log" => {
            let mut whole = sum(all);
            if let Some(lines) = whole["lines"].as_array_mut() {
                lines.sort_by_key(|l| number(l, "at"));
                let old = lines.len().saturating_sub(50);
                lines.drain(..old);
            }
            whole
        }
        // They all did the same.
        _ => all.into_iter().next().unwrap_or_default(),
    }
}

fn sum(all: Vec<Value>) -> Value {
    all.into_iter()
        .reduce(|mut a, b| {
            add(&mut a, b);
            a
        })
        .unwrap_or_default()
}

fn stats(all: Vec<Value>) -> Value {
    let since = all.first().map(|a| a["since"].clone()).unwrap_or_default();
    let hours = all.iter().fold(vec![0_i64; 24], |mut hours, a| {
        for (hour, n) in hours.iter_mut().zip(a["hours"].as_array().into_iter().flatten()) {
            *hour += n.as_i64().unwrap_or_default();
        }
        hours
    });
    let most = |name: &str| all.iter().filter_map(|a| a[name].as_array().map(Vec::len)).max().unwrap_or_default();
    let (busiest, writers) = (most("busiest"), most("writers"));
    let mut whole = sum(all);
    whole["since"] = since;
    whole["hours"] = hours.into();
    let mut times = by(rows(vec![whole["times"].take()], None), "at", |old, mut new| {
        new["at"] = 0.into();
        add(old, new);
    });
    times.sort_by_key(|t| number(t, "at"));
    whole["times"] = times.into();
    for (name, most) in [("busiest", busiest), ("writers", writers)] {
        if let Some(rows) = whole[name].as_array_mut() {
            rows.sort_by_key(|r| Reverse(number(r, "messages")));
            rows.truncate(most);
        }
    }
    whole
}

/// The worst that any shard says about each thing.
fn health(all: Vec<Value>) -> Value {
    const MOODS: [&str; 3] = ["good", "attention", "stopped"];
    let mood = |v: &Value| MOODS.iter().position(|m| *m == text(v, "state")).unwrap_or(MOODS.len());
    let worst = all.iter().max_by_key(|one| mood(one)).cloned().unwrap_or_default();
    // Of equal ones the last wins, and the first shard has the most to say.
    let worst = all.iter().find(|one| mood(one) == mood(&worst)).cloned().unwrap_or_default();
    let facts = by(rows(all, Some("facts")), "about", |old, new| {
        if mood(&new) > mood(old) {
            *old = new;
        }
    });
    let mut whole = worst;
    whole["facts"] = facts.into();
    whole
}

/// What happened in all shards since a moment, in order. It waits when nothing did.
async fn events_list(mut asked: Asked) -> Result<Value, ApiError> {
    let wait = asked.input.get("wait_seconds").and_then(Value::as_u64).unwrap_or(0).min(50);
    let until = tokio::time::Instant::now() + Duration::from_secs(wait);
    let limit = asked.input.get("limit").and_then(Value::as_u64).unwrap_or(100).clamp(1, 1000);
    asked.input.insert("wait_seconds".into(), 0.into());
    if wait > 0 && !asked.input.contains_key("after") {
        asked.input.insert("after".into(), (moment() - SETTLED).into());
    }
    loop {
        let settled = moment() - SETTLED;
        let mut found = Vec::new();
        for answer in all(&asked).await {
            found.push(answer?);
        }
        let mut found = rows(found, None);
        found.retain(|e| number(e, "id") < settled);
        if !found.is_empty() || tokio::time::Instant::now() >= until {
            found.sort_by_key(|e| number(e, "id"));
            found.truncate(usize::try_from(limit).unwrap_or(100));
            return Ok(found.into());
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// Now, as the number of an event.
fn moment() -> i64 {
    jiff::Timestamp::now().as_millisecond() * 1000
}

/// The next number for a row that is told apart in the whole cluster: the time, and the shard in the last two digits.
/// Nothing outside a cluster, where the database counts.
pub(crate) fn next_number(c: &rusqlite::Connection, table: &str) -> rusqlite::Result<Option<i64>> {
    let Some(shard) = shard() else { return Ok(None) };
    let sql = format!("SELECT coalesce(max(seq), 0) FROM {table}");
    let last: i64 = c.prepare_cached(&sql)?.query_row([], |r| r.get(0))?;
    Ok(Some((moment() / 100).max(last / 100 + 1) * 100 + i64::from(shard)))
}

/// The live events of all other shards, from a little before `after`.
pub(crate) fn events(caller: &Caller, events: Option<&str>, after: Option<i64>) -> impl Stream<Item = Event> + use<> {
    let (to, mut from) = mpsc::channel(256);
    for n in (1..=PARENT.1).filter(|n| Some(*n) != shard()) {
        let (to, key, events) = (to.clone(), caller.id.clone(), events.map(str::to_owned));
        tokio::spawn(async move {
            let hears = to.clone();
            tokio::select! {
                () = follow(n, key, events, after, to) => {}
                () = hears.closed() => {}
            }
        });
    }
    futures_util::stream::poll_fn(move |cx| from.poll_recv(cx))
}

/// Where a client goes on that names the last event it had.
pub(crate) fn earlier(after: Option<i64>) -> Option<i64> {
    after.map(|after| if shard().is_some() { after.saturating_sub(LATE) } else { after })
}

/// Reads the events of one shard line by line, also after it moved to another machine.
async fn follow(n: u16, key: Option<String>, events: Option<String>, after: Option<i64>, to: mpsc::Sender<Event>) {
    let mut last = earlier(after).unwrap_or_else(|| moment() - 1_000_000);
    let (mut first, begun) = (after.is_none(), now());
    loop {
        let mut query = vec![("after", last.to_string())];
        query.extend(key.iter().map(|k| ("key", k.clone())).chain(events.iter().map(|e| ("events", e.clone()))));
        let what = format!("events?{}", serde_urlencoded::to_string(&query).unwrap_or_default());
        let shard = n.to_string();
        let open = send(reqwest::Method::GET, &shard, &what, None);
        if let Ok(Ok(answer)) = tokio::time::timeout(Duration::from_secs(65), open).await {
            if answer.status() == reqwest::StatusCode::GONE {
                return;
            }
            let mut pieces = answer.bytes_stream();
            let mut line = Vec::new();
            // The other shard sends a blank line every 15 seconds, including on an idle number.
            while let Ok(Some(Ok(piece))) = tokio::time::timeout(Duration::from_secs(45), pieces.next()).await {
                for part in piece.split_inclusive(|b| *b == b'\n') {
                    line.extend_from_slice(part);
                    if !line.ends_with(b"\n") {
                        continue;
                    }
                    if let Ok(event) = serde_json::from_slice::<Event>(&line) {
                        last = event.id.unwrap_or(last).max(last);
                        // Somebody who begins now wants nothing from before. How late an event comes does not matter, and
                        // the clock of the other machine may be a second behind.
                        let old = first && event.at < begun - 1;
                        if !old && to.send(event).await.is_err() {
                            return;
                        }
                    }
                    line.clear();
                }
            }
        }
        first = false;
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_number_or_file_is_different_from_an_unreachable_shard() {
        use reqwest::StatusCode;
        assert!(found(StatusCode::OK).unwrap());
        assert!(!found(StatusCode::NOT_FOUND).unwrap());
        assert_eq!(found(StatusCode::SERVICE_UNAVAILABLE).unwrap_err().code, "SHARD_AWAY");
    }

    fn joined(op: &str, input: Value, all: Vec<Value>) -> Value {
        let input = input.as_object().cloned().unwrap_or_default();
        join(op, &input, all, input.contains_key("devices"))
    }

    #[test]
    fn the_answers_of_all_shards_become_one() {
        let a = json!([{ "id": "b", "created_at": 2 }]);
        let b = json!([{ "id": "a", "created_at": 1 }, { "id": "c", "created_at": 3 }]);
        let all = joined("devices.list", json!({}), vec![a, b]);
        assert_eq!(all.as_array().unwrap().iter().map(|d| text(d, "id")).collect::<String>(), "abc");
        let shared = json!([{ "id": "all", "url": "x" }]);
        let own = json!([{ "id": "all", "url": "x" }, { "id": "own", "url": "y" }]);
        assert_eq!(joined("webhooks.list", json!({}), vec![shared, own]).as_array().unwrap().len(), 2);
        let missing = json!([{ "id": "a", "ok": false, "error": "There is no device \"a\"." }]);
        let stopped = json!([{ "id": "a", "ok": true }]);
        for order in [vec![missing.clone(), stopped.clone()], vec![stopped, missing]] {
            assert_eq!(
                joined("devices.stop_many", json!({ "devices": ["a"] }), order),
                json!([{ "id": "a", "ok": true }])
            );
        }
        let page = |seq: &[i64], next: Value| json!({ "entries": seq.iter().map(|s| json!({ "seq": s, "who": "x" })).collect::<Vec<_>>(), "next_before": next });
        let whole =
            joined("server.audit", json!({ "limit": 2 }), vec![page(&[9, 3], json!(3)), page(&[7, 5], json!(5))]);
        assert_eq!(whole, json!({ "entries": [{ "who": "x" }, { "who": "x" }], "next_before": 7 }));
    }

    #[test]
    fn numbers_are_added_and_the_worst_state_counts() {
        let one = |at: i64, sent: i64| {
            json!({ "since": 5, "sent": sent, "kinds": { "text": sent }, "hours": vec![1; 24], "busiest": [{ "id": at, "messages": sent }],
                "times": [{ "at": 5, "sent": sent }, { "at": at, "sent": 1 }] })
        };
        let whole = joined("server.stats", json!({}), vec![one(6, 1), one(7, 2)]);
        assert_eq!((number(&whole, "since"), number(&whole, "sent"), number(&whole["kinds"], "text")), (5, 3, 3));
        assert_eq!(whole["times"], json!([{ "at": 5, "sent": 3 }, { "at": 6, "sent": 1 }, { "at": 7, "sent": 1 }]));
        assert_eq!((whole["hours"][3].clone(), whole["busiest"][0]["id"].clone()), (json!(2), json!(7)));
        let fact = |about: &str, state: &str| json!({ "about": about, "state": state, "text": state });
        let of = |state: &str, facts: Vec<Value>| json!({ "state": state, "summary": state, "facts": facts });
        let good = of("good", vec![fact("disk", "good"), fact("bucket", "good")]);
        let whole = health(vec![good, of("stopped", vec![fact("disk", "stopped")])]);
        assert_eq!((text(&whole, "state"), text(&whole["facts"][0], "state")), ("stopped", "stopped"));
        assert_eq!(whole["facts"].as_array().unwrap().len(), 2);
    }
}
