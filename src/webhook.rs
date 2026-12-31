//! Webhooks, and queue servers in their place. Every event is stored in the same transaction as the change it reports,
//! then delivered until the receiver answers 2xx or the queue server has confirmed it.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use parking_lot::RwLock;
use rusqlite::{Connection, OptionalExtension, Row, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Sha256, Sha512};
use tokio::task::JoinSet;

use crate::chatwoot::{Bridges, RECEIVER};
use crate::cluster;
use crate::core::{ApiError, Core, STATUS, Settings, now};
use crate::events;
use crate::evolution_api::event as evolution_api;
use crate::guard;
use crate::health::Counts;
use crate::limits::NEVER;
use crate::openwa::event as openwa;
use crate::ops::types::Address;
use crate::queue::{self, Queues};
use crate::waha::event as waha;
use crate::wuzapi::event as wuzapi;

const WAITS: [i64; 10] = [5, 15, 60, 300, 900, 3600, 7200, 14400, 28800, 28800];
/// Receivers served at the same time.
const LANES: usize = 64;
/// The receiver from the server's configuration. It serves devices without a webhook of their own.
const CONFIGURED: &str = "server";
/// The event of a test.
pub(crate) const SAMPLE: &str = "test";
/// Nothing more goes to this webhook.
const STOP: &str = "UPDATE deliveries SET next_at = NULL, error = ?2 WHERE webhook_id = ?1 AND next_at IS NOT NULL";
const REMOVED: &str = "The webhook or its address was removed.";

pub fn rfc3339(at: i64) -> String {
    jiff::Timestamp::from_second(at).map(|t| t.to_string()).unwrap_or_default()
}

/// What a webhook wants. Kept as JSON, so a new filter needs no change of the table.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Wish {
    /// Where to send the events. Several addresses are separated by commas. A queue server can stand here too:
    /// `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`,
    /// `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is
    /// shown as `***`, and stays as it is when you save it that way.
    pub url: String,
    /// Signs every request. The server's own secret is used when you leave it out.
    pub secret: Option<String>,
    /// Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that
    /// answers everything never answers itself.
    pub events: Vec<String>,
    /// Only events of these chats. Empty means every chat.
    pub chats: Vec<Address>,
    pub skip_groups: bool,
    /// Leave out chats with one person.
    pub skip_direct: bool,
    pub skip_channels: bool,
    pub skip_statuses: bool,
    /// Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
    pub kinds: Vec<String>,
    /// Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
    #[schemars(range(max = 50))]
    pub embed_files_mb: u32,
    /// Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives,
    /// where bytes are base64. Missing when `messages.raw` has nothing for it either.
    pub embed_raw: bool,
    /// Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is
    /// the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
    #[schemars(range(max = 60))]
    pub collect_seconds: u32,
    /// Leave out what this number sent itself.
    pub skip_own: bool,
    /// Extra headers for the receiver, such as an authorization.
    pub headers: BTreeMap<String, String>,
    /// Accept a certificate that cannot be verified. Only for a receiver on your own network.
    pub accept_invalid_certificate: bool,
    /// How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left
    /// out, it is ten times within about a day.
    #[schemars(range(max = 100))]
    pub retries: Option<u32>,
    /// Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out,
    /// the waits go from five seconds to eight hours.
    #[schemars(range(min = 1, max = 28800))]
    pub retry_wait_seconds: Option<u32>,
    /// Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
    pub retry_same_wait: bool,
    /// Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes
    /// meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken,
    /// all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
    #[schemars(range(max = 1000))]
    pub pause_after_failures: u32,
    /// Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when
    /// that event was delivered or given up.
    pub once: bool,
    /// Gone after this moment, in Unix seconds.
    pub until: Option<i64>,
    pub paused: bool,
    /// Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a
    /// change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such
    /// as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json`
    /// for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your
    /// Google Sheet: `url` is the address of the script in it and `secret` the key in that script.
    pub form: Form,
    /// Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
    pub event_in_address: bool,
}

/// The form of the events of a webhook.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    #[default]
    Wavepost,
    EvolutionApi,
    Waha,
    Openwa,
    /// As a form with the field `jsonData`, which is what WuzAPI sends unless it was told otherwise.
    Wuzapi,
    /// As JSON, which WuzAPI sends with `WEBHOOK_FORMAT=json`.
    WuzapiJson,
    /// Rows for the script in a Google Sheet. It takes the events `message` and `message.sent`, both without a wish.
    GoogleSheets,
}

impl Wish {
    /// One that goes away by itself. It comes on top of the others and takes the place of none.
    fn passing(&self) -> bool {
        self.once || self.until.is_some()
    }

    /// Seconds until the next try when `tried` came before the one that failed. Nothing after the last.
    fn wait(&self, tried: i64) -> Option<i64> {
        let last = WAITS[WAITS.len() - 1];
        let wait = match self.retry_wait_seconds.map(i64::from) {
            first if self.retry_same_wait => first.unwrap_or(WAITS[0]),
            Some(first) => (first << tried.min(16)).min(last),
            None => WAITS.get(tried as usize).copied().unwrap_or(last),
        };
        (tried < self.retries.map_or(WAITS.len() as i64, i64::from)).then_some(wait)
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Webhook {
    pub id: String,
    /// Nothing means every device.
    pub device: Option<String>,
    /// Without the secret and without the values of the headers.
    #[serde(flatten)]
    pub wish: Wish,
    pub has_secret: bool,
    /// Set by `WAVEPOST_WEBHOOK`, so it is changed there. It hears every device that has no webhook of its own.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub from_environment: bool,
    pub created_at: i64,
    /// How the newest call that was tried went.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<Last>,
    /// Set while it pauses by itself, see `pause_after_failures`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused_by_failures: Option<Pause>,
    /// Events in a row that failed. Counted from the start of the program.
    #[serde(skip)]
    failed: u32,
}

impl Webhook {
    pub fn new(id: String, device: Option<String>, wish: Wish, created_at: i64) -> Self {
        Self {
            id,
            device,
            has_secret: wish.secret.is_some(),
            wish,
            from_environment: false,
            created_at,
            last: None,
            paused_by_failures: None,
            failed: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Pause {
    pub since: i64,
    /// What went wrong the last time.
    pub error: String,
    /// When it is tried again.
    pub next_at: i64,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Last {
    /// `delivered`, `waiting` or `failed`.
    pub state: &'static str,
    pub status: Option<i64>,
    pub error: Option<String>,
    pub at: i64,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Delivery {
    pub id: i64,
    /// Sent along as `X-Webhook-Request-Id`, the same for every attempt.
    pub request_id: String,
    pub webhook: String,
    /// Where it was sent, without a password and without what follows a question mark.
    pub url: String,
    pub device: String,
    /// The person or group it is about, when their name is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub event: String,
    /// `delivered`, `waiting` or `failed`.
    pub state: &'static str,
    pub attempts: i64,
    /// The status code of the last answer.
    pub status: Option<i64>,
    pub error: Option<String>,
    pub took_ms: Option<i64>,
    pub created_at: i64,
    /// Nothing also while it waits for a webhook that pauses by itself.
    pub next_at: Option<i64>,
    pub body: Value,
    /// The newest 20 tries, newest first. Only there when you ask for this delivery alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tries: Option<Vec<Try>>,
}

/// One attempt to hand an event over. Without an error the receiver took it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Try {
    /// When it began, in Unix seconds.
    pub at: i64,
    /// Nothing when no answer came, and for a queue server, which knows no status codes.
    pub status: Option<i64>,
    pub error: Option<String>,
    pub took_ms: i64,
}

/// Every webhook, kept in memory because each event asks for them.
pub struct Webhooks {
    server: Wish,
    secret: String,
    all: RwLock<Vec<Webhook>>,
    editing: tokio::sync::Mutex<()>,
    pub chatwoot: Bridges,
    /// One that checks certificates and one that accepts any. Made at the first delivery.
    clients: [OnceLock<reqwest::Client>; 2],
    queues: Queues,
    pub(crate) guard: crate::media::Guard,
}

/// The webhooks of one device, or all of them.
fn stored(c: &Connection, device: Option<&str>) -> rusqlite::Result<Vec<Webhook>> {
    let sql =
        "SELECT id, device_id, unseal(config) AS config, created_at FROM webhooks WHERE ?1 IS NULL OR device_id = ?1
        ORDER BY created_at, id";
    c.prepare(sql)?
        .query_map([device], |r| {
            let wish: Wish = serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default();
            Ok(Webhook::new(r.get(0)?, r.get(1)?, wish, r.get(3)?))
        })?
        .collect()
}

/// Names that GOWA documents and that WhatsApp's library does not report. Taken, so that a list from there still works.
const FOREIGN: &[&str] = &["newsletter.joined", "newsletter.left", "newsletter.mute"];

fn is_event(wanted: &str) -> bool {
    let wanted = wanted.trim();
    match wanted.strip_suffix('*') {
        Some(start) => events::names().any(|e| e.starts_with(start)),
        None => events::names().chain(FOREIGN.iter().copied()).any(|e| e.eq_ignore_ascii_case(wanted)),
    }
}

/// What to say about a name that is none, with the one that was probably meant.
pub fn no_event(wanted: &str) -> Option<String> {
    let wanted = wanted.trim();
    if wanted.is_empty() || is_event(wanted) {
        return None;
    }
    let plain = |name: &str| name.to_lowercase().replace(|c: char| !c.is_ascii_alphanumeric(), "");
    let own = plain(wanted);
    let near = |e: &&str| {
        plain(e) == own || plain(e).strip_suffix('s') == Some(&own) || own.strip_suffix('s') == Some(&plain(e))
    };
    let kind = wanted.split(['.', '-', '_', ':']).next().unwrap_or_default().to_lowercase();
    let same: Vec<&str> = events::names().filter(|e| e.split('.').next() == Some(&kind)).collect();
    Some(match (events::names().find(near), same.is_empty()) {
        (Some(meant), _) => format!("There is no event \"{wanted}\". It is \"{meant}\"."),
        (None, false) => format!("There is no event \"{wanted}\". There are {}.", same.join(", ")),
        (None, true) => format!(
            "There is no event \"{wanted}\". The first words are bot, blast, call, chat, contact, device, follow_up, group, history, label, message, newsletter and presence, such as message.* for everything about a message."
        ),
    })
}

pub(crate) fn urls(list: &str) -> impl Iterator<Item = &str> {
    list.split(',').map(str::trim).filter(|u| !u.is_empty())
}

fn matches(wish: &Wish, event: &str, payload: &Value) -> bool {
    let chat = payload["chat_id"].as_str().unwrap_or_default();
    let named = |wanted: &String| match wanted.trim().strip_suffix('*') {
        Some(start) => event.starts_with(start),
        None => event.eq_ignore_ascii_case(wanted.trim()),
    };
    !wish.paused
        && wish.until.is_none_or(|end| end > now())
        // A bot that answers whatever it hears would answer itself, and a QR code comes every 20 seconds. Both are told
        // only when asked for.
        && match wish.form {
            Form::Wavepost if wish.events.is_empty() => {
                !matches!(event, "message.sent" | "device.qr" | "device.qr_expired")
            }
            Form::Wavepost => wish.events.iter().any(named),
            Form::EvolutionApi => evolution_api::wants(&wish.events, event),
            Form::Waha => waha::wants(&wish.events, event),
            Form::Openwa => openwa::wants(&wish.events, event),
            Form::Wuzapi | Form::WuzapiJson => wuzapi::wants(&wish.events, event),
            Form::GoogleSheets => {
                matches!(event, "message" | "message.sent") && (wish.events.is_empty() || wish.events.iter().any(named))
            }
        }
        && (wish.chats.is_empty() || wish.chats.iter().any(|c| c.0 == chat))
        && !(wish.skip_groups && chat.ends_with("@g.us"))
        && !(wish.skip_direct && (chat.ends_with("@s.whatsapp.net") || chat.ends_with("@lid")))
        && !(wish.skip_channels && (chat.ends_with("@newsletter") || event.starts_with("newsletter.")))
        && !(wish.skip_statuses && (chat == STATUS || payload["group_status"] == true))
        && (wish.kinds.is_empty()
            || payload["type"].is_null()
            || !matches!(event, "message" | "message.sent")
            || wish.kinds.iter().any(|kind| payload["type"] == kind.trim()))
        && !(wish.skip_own && payload["is_from_me"] == true)
}

impl Webhooks {
    pub(crate) fn stored(c: &Connection) -> rusqlite::Result<Vec<Webhook>> {
        stored(c, None)
    }

    /// Deliveries that wait go where a webhook of all numbers points now, after another shard changed it.
    pub(crate) fn follow(c: &Connection, before: &[Webhook]) -> rusqlite::Result<()> {
        let now = stored(c, None)?;
        for old in before.iter().filter(|w| w.device.is_none()) {
            match now.iter().find(|w| w.id == old.id) {
                Some(new) if new.wish.url != old.wish.url => readdress(c, &old.id, &old.wish.url, &new.wish.url)?,
                Some(_) => {}
                None => drop(c.execute(STOP, params![old.id, REMOVED])?),
            }
        }
        Ok(())
    }

    /// Takes the webhooks as they stand in the database now. One that is paused stays so.
    pub(crate) fn again(&self, mut new: Vec<Webhook>) {
        let mut all = self.all.write();
        for one in &mut new {
            one.paused_by_failures =
                all.iter().find(|old| old.id == one.id).and_then(|old| old.paused_by_failures.clone());
        }
        *all = new;
    }

    pub fn open(c: &Connection, settings: &Settings) -> rusqlite::Result<Self> {
        let events = settings.webhook_events.iter().flat_map(|e| e.split(',')).map(|e| e.trim().to_owned());
        let server = Wish {
            url: settings.webhook_url.clone().unwrap_or_default(),
            events: events.filter(|e| !e.is_empty()).collect(),
            ..Wish::default()
        };
        let mut all = stored(c, None)?;
        // What waits for a paused webhook says that it was paused when the program ended.
        let sql = "SELECT min(created_at), max(error) FROM deliveries INDEXED BY deliveries_due
            WHERE webhook_id = ?1 AND next_at = ?2";
        for one in all.iter_mut().filter(|w| w.wish.pause_after_failures > 0) {
            let (since, error): (Option<i64>, Option<String>) =
                c.query_row(sql, params![one.id, NEVER], |r| Ok((r.get(0)?, r.get(1)?)))?;
            one.paused_by_failures =
                since.map(|since| Pause { since, error: error.unwrap_or_default(), next_at: now() });
        }
        Ok(Self {
            server,
            secret: settings.webhook_secret.clone(),
            all: RwLock::new(all),
            editing: Default::default(),
            chatwoot: Bridges::open(c, settings.chatwoot.clone(), settings.guard())?,
            clients: Default::default(),
            queues: Queues::default(),
            guard: settings.guard(),
        })
    }

    pub(crate) fn http(&self, any_certificate: bool) -> &reqwest::Client {
        self.clients[usize::from(any_certificate)].get_or_init(|| client(any_certificate, &self.guard))
    }

    /// The client for the address of a webhook, unless the address leads into the network of the server.
    pub(crate) async fn http_for(&self, url: &str, wish: &Wish) -> Result<&reqwest::Client, String> {
        self.guard.check(url).await?;
        Ok(self.http(wish.accept_invalid_certificate))
    }

    /// One attempt to hand an event over. An error comes with the status when there is one.
    async fn hand_over(&self, url: &str, wish: &Wish, parcel: &Parcel) -> (Option<u16>, Option<String>) {
        let any = wish.accept_invalid_certificate;
        if let Err(why) = self.guard.check(url).await {
            return (None, Some(why));
        }
        if !queue::is_one(url) {
            return post(self.http(any), url, wish, &self.secret, parcel).await;
        }
        let head: Head = serde_json::from_str(&parcel.body).unwrap_or_default();
        let event = queue::Event {
            id: &parcel.request_id,
            name: &head.event,
            device: head.device_id.as_deref().unwrap_or("wavepost"),
            chat: head.payload.chat_id.as_deref().unwrap_or_default(),
            body: &parcel.body,
        };
        (None, self.queues.send(self.http(any), url, any, &event).await.err())
    }

    fn receivers(&self, device: &str, event: &str, payload: &Value) -> Vec<(String, String)> {
        if cfg!(debug_assertions) {
            events::check(event, payload);
        }
        let all = self.all.read();
        let has_own = all.iter().any(|w| w.device.as_deref() == Some(device) && !w.wish.passing());
        let mine = all.iter().filter(|w| w.device.as_deref().is_none_or(|d| d == device));
        let mut found: Vec<(&str, &Wish)> = mine.map(|w| (w.id.as_str(), &w.wish)).collect();
        if !has_own {
            found.push((CONFIGURED, &self.server));
        }
        found.retain(|(_, wish)| matches(wish, event, payload));
        let each = |(id, wish): (&str, &Wish)| -> Vec<(String, String)> {
            urls(&wish.url).map(|url| (id.to_owned(), url.to_owned())).collect()
        };
        let bridge = self.chatwoot.wants(device, event, payload).map(|url| (RECEIVER.to_owned(), url));
        found.into_iter().flat_map(each).chain(bridge).collect()
    }

    /// How the call of an event went, for a webhook that may pause by itself. It tells whether it pauses now.
    fn count(&self, id: &str, first_try: bool, error: Option<&str>) -> Option<Pause> {
        let mut all = self.all.write();
        let hook = all.iter_mut().find(|w| w.id == id && w.wish.pause_after_failures > 0)?;
        let Some(error) = error else {
            (hook.failed, hook.paused_by_failures) = (0, None);
            return None;
        };
        hook.failed = hook.failed.saturating_add(first_try.into());
        let at = now();
        let since = match &hook.paused_by_failures {
            Some(pause) => pause.since,
            None if hook.failed >= hook.wish.pause_after_failures => at,
            None => return None,
        };
        let pause = Pause { since, error: error.to_owned(), next_at: at + (at - since).clamp(5, 300) };
        hook.paused_by_failures = Some(pause.clone());
        Some(pause)
    }

    fn pauses(&self, id: &str) -> bool {
        self.all.read().iter().any(|w| w.id == id && w.paused_by_failures.is_some())
    }

    /// Forgets a pause. `GO_ON` belongs to it.
    fn go_on(&self, id: &str) {
        if let Some(hook) = self.all.write().iter_mut().find(|w| w.id == id) {
            (hook.failed, hook.paused_by_failures) = (0, None);
        }
    }

    fn has(&self, id: &str, what: impl Fn(&Wish) -> bool) -> bool {
        self.all.read().iter().any(|w| w.id == id && what(&w.wish))
    }

    pub(crate) fn wish(&self, id: &str) -> Option<Wish> {
        if id == CONFIGURED {
            return Some(self.server.clone()).filter(|w| !w.url.is_empty());
        }
        self.all.read().iter().find(|w| w.id == id).map(|w| w.wish.clone())
    }
}

/// What waited for a paused webhook is due now, in the order it came.
const GO_ON: &str =
    "UPDATE deliveries INDEXED BY deliveries_due SET next_at = ?2 WHERE webhook_id = ?1 AND next_at = ?3";
/// Only `seq` knocks at a paused webhook. The others are out of the way of the queue, however many there are.
const PARK: &str = "UPDATE deliveries INDEXED BY deliveries_due SET next_at = ?3
    WHERE webhook_id = ?1 AND next_at < ?3 AND seq <> ?2";

/// A paused receiver must still get a trial request when its first event or device was erased.
pub(crate) fn resume_waiting(c: &Connection) -> rusqlite::Result<()> {
    let sql = "UPDATE deliveries SET next_at = ?1 WHERE seq IN (
        SELECT min(p.seq) FROM deliveries p INDEXED BY deliveries_due WHERE p.next_at = ?2
        GROUP BY p.webhook_id HAVING NOT EXISTS (SELECT 1 FROM deliveries d
            WHERE d.webhook_id = p.webhook_id AND d.next_at < ?2))";
    c.prepare_cached(sql)?.execute(params![now(), NEVER]).map(drop)
}

/// The oldest of those, a thousand at a time, when they waited for a week.
const WAITED_ENOUGH: &str = "UPDATE deliveries SET next_at = NULL,
    error = coalesce(error, 'It waited a week for its receiver.') WHERE created_at < ?1 AND seq IN (SELECT seq
    FROM deliveries INDEXED BY deliveries_due WHERE next_at = ?2 ORDER BY seq LIMIT 1000)";

/// Stores an event and its deliveries.
pub fn enqueue(c: &Connection, hooks: &Webhooks, device: &str, event: &str, payload: &Value) -> rusqlite::Result<()> {
    let at = now();
    // The last events of a device may come after it was removed, and nothing of it stays then.
    let sql = "INSERT INTO events (seq, device_id, event, data, at) SELECT ?5, ?1, ?2, ?3, ?4
        WHERE EXISTS (SELECT 1 FROM devices WHERE id = ?1)";
    let seq = cluster::next_number(c, "events")?;
    if c.prepare_cached(sql)?.execute(params![device, event, payload.to_string(), at, seq])? == 0 {
        return Ok(());
    }
    address(c, hooks, device, event, payload, at, None).map(drop)
}

/// For news that is worthless a minute later: webhooks that ask for it get it, and it stands in no list of events.
pub fn pass(c: &Connection, hooks: &Webhooks, device: &str, event: &str, payload: &Value) -> rusqlite::Result<()> {
    address(c, hooks, device, event, payload, now(), None).map(drop)
}

/// Puts an event of the moment `at` into the queue of everyone who asked for it, or of `only` one of them.
pub fn address(
    c: &Connection,
    hooks: &Webhooks,
    device: &str,
    event: &str,
    payload: &Value,
    at: i64,
    only: Option<&str>,
) -> rusqlite::Result<usize> {
    let mut receivers = hooks.receivers(device, event, payload);
    receivers.retain(|(webhook, _)| only.is_none_or(|id| id == webhook));
    // One that takes a single event has it as soon as the event stands in the queue, also when the program stops here.
    let mut served = Vec::new();
    for (webhook, _) in &receivers {
        let sql = "SELECT EXISTS (SELECT 1 FROM deliveries WHERE webhook_id = ?1 AND event <> ?2)";
        if hooks.has(webhook, |w| w.once) && c.prepare_cached(sql)?.query_row([webhook, SAMPLE], |r| r.get(0))? {
            served.push(webhook.clone());
        }
    }
    receivers.retain(|(webhook, _)| !served.contains(webhook));
    if receivers.is_empty() {
        return Ok(0);
    }
    let jid: Option<Option<String>> =
        c.prepare_cached("SELECT jid FROM devices WHERE id = ?1")?.query_row([device], |r| r.get(0)).optional()?;
    let Some(jid) = jid else { return Ok(0) };
    let mut body = json!({ "event": event, "device_id": device, "timestamp": rfc3339(at), "payload": payload });
    if event.starts_with("message")
        && let Some(place) = hooks.chatwoot.place(c, device, payload)?
    {
        body["payload"]["chatwoot"] = place;
    }
    if let Some(jid) = jid {
        body["device_jid"] = jid.into();
    }
    let count = receivers.len();
    let plain = body.to_string();
    let at_once = now();
    for (webhook, url) in receivers {
        let wait = if event == "message" { hooks.wish(&webhook).map_or(0, |w| w.collect_seconds.into()) } else { 0 };
        let paused = hooks.pauses(&webhook);
        if wait > 0 && !paused && join(c, &webhook, &url, device, payload, wait)? {
            continue;
        }
        let body = if wait > 0 {
            let mut first = body.clone();
            first["payload"]["messages"] = json!([body["payload"]]);
            first.to_string()
        } else {
            plain.clone()
        };
        // Something has to knock at a paused webhook, also when the event that did was erased.
        let sql =
            "SELECT EXISTS (SELECT 1 FROM deliveries INDEXED BY deliveries_due WHERE webhook_id = ?1 AND next_at < ?2)";
        let waits = paused && c.prepare_cached(sql)?.query_row(params![webhook, NEVER], |r| r.get(0))?;
        c.prepare_cached(
            "INSERT INTO deliveries (request_id, webhook_id, url, device_id, event, body, next_at, created_at, seq)
             VALUES (?1, ?2, seal(?3), ?4, ?5, ?6, ?7, ?8, ?9)",
        )?
        .execute(params![
            uuid::Uuid::new_v4().to_string(),
            webhook,
            url,
            device,
            event,
            body,
            if waits { NEVER } else { at_once + wait },
            at_once,
            cluster::next_number(c, "deliveries")?
        ])?;
    }
    Ok(count)
}

/// Puts a message into the event of its chat that still waits for more. It stands in the queue all the time, so
/// nothing is lost when the program stops meanwhile.
fn join(c: &Connection, webhook: &str, url: &str, device: &str, message: &Value, wait: i64) -> rusqlite::Result<bool> {
    // One whose time has come may be on its way already.
    let sql =
        "SELECT seq, body, created_at FROM deliveries WHERE webhook_id = ?1 AND unseal(url) = ?2 AND device_id = ?3
        AND event = 'message' AND attempts = 0 AND next_at > ?4 AND body ->> '$.payload.chat_id' = ?5
        AND body ->> '$.payload.messages' IS NOT NULL ORDER BY seq DESC LIMIT 1";
    let found: Option<(i64, String, i64)> = c
        .prepare_cached(sql)?
        .query_row(params![webhook, url, device, now(), message["chat_id"].as_str()], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .optional()?;
    let Some((seq, body, since)) = found else { return Ok(false) };
    let Ok(mut body) = serde_json::from_str::<Value>(&body) else { return Ok(false) };
    let Some(all) = body["payload"]["messages"].as_array_mut() else { return Ok(false) };
    all.push(message.clone());
    let next = (now() + wait).min(since + MOST_COLLECT);
    c.prepare_cached("UPDATE deliveries SET body = ?2, next_at = ?3 WHERE seq = ?1")?.execute(params![
        seq,
        body.to_string(),
        next
    ])?;
    Ok(true)
}

/// The deliveries of the webhooks there are that name a message, newest first, among the last `most` since it was made.
pub fn about(c: &Connection, device: &str, id: &str, since: i64, most: i64) -> rusqlite::Result<Vec<Delivery>> {
    c.prepare_cached(&format!(
        "{DELIVERY} WHERE seq > (SELECT coalesce(max(seq), 0) FROM deliveries) - ?4 AND created_at >= ?3
            AND device_id = ?1 AND instr(body, ?2)
            AND (webhook_id IN ('{CONFIGURED}', '{RECEIVER}') OR webhook_id IN (SELECT id FROM webhooks)) ORDER BY seq DESC LIMIT 50"
    ))?
    .query_map(params![device, id, since, most], delivery)?
    .collect()
}

/// What still waits for an address that is gone goes to the one written in its place, or ends when there is none.
fn readdress(c: &Connection, webhook: &str, old: &str, new: &str) -> rusqlite::Result<()> {
    let mut instead = urls(new).filter(|url| !urls(old).any(|u| u == *url));
    for gone in urls(old).filter(|url| !urls(new).any(|u| u == *url)) {
        match instead.next() {
            Some(url) => c.execute(
                "UPDATE deliveries SET url = seal(?3) WHERE webhook_id = ?1 AND unseal(url) = ?2",
                params![webhook, gone, url],
            )?,
            None => c.execute(
                "UPDATE deliveries SET next_at = NULL, error = ?3
                 WHERE webhook_id = ?1 AND unseal(url) = ?2 AND next_at IS NOT NULL",
                params![webhook, gone, REMOVED],
            )?,
        };
    }
    Ok(())
}

/// What a queue server wants to know of an event.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Head<'a> {
    #[serde(borrow)]
    event: Cow<'a, str>,
    #[serde(borrow)]
    device_id: Option<Cow<'a, str>>,
    #[serde(borrow)]
    payload: Chat<'a>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Chat<'a> {
    #[serde(borrow)]
    chat_id: Option<Cow<'a, str>>,
}

struct Parcel {
    seq: i64,
    request_id: String,
    body: String,
    attempts: i64,
}

pub(crate) fn sign(secret: &str, parts: &[&[u8]]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC takes a key of any length");
    parts.iter().for_each(|p| mac.update(p));
    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}

async fn post(
    http: &reqwest::Client,
    url: &str,
    wish: &Wish,
    server_secret: &str,
    parcel: &Parcel,
) -> (Option<u16>, Option<String>) {
    let secret = wish.secret.as_deref().unwrap_or(server_secret);
    // WAHA counts in milliseconds.
    let at = (now() * if wish.form == Form::Waha { 1000 } else { 1 }).to_string();
    let kind = if wish.form == Form::Wuzapi { "application/x-www-form-urlencoded" } else { "application/json" };
    let mut request = http
        .post(url)
        .header("Content-Type", kind)
        .header("X-Hub-Signature-256", sign(secret, &[parcel.body.as_bytes()]))
        .header("X-Webhook-Request-Id", &parcel.request_id)
        .header("X-Webhook-Attempt", (parcel.attempts + 1).to_string())
        .header("X-Webhook-Signature-256", sign(secret, &[at.as_bytes(), b".", parcel.body.as_bytes()]))
        .header("X-Webhook-Timestamp", at);
    if wish.form == Form::Waha
        && let Some(secret) = &wish.secret
    {
        let mut mac = Hmac::<Sha512>::new_from_slice(secret.as_bytes()).expect("HMAC takes a key of any length");
        mac.update(parcel.body.as_bytes());
        request = request
            .header("X-Webhook-Hmac", hex::encode(mac.finalize().into_bytes()))
            .header("X-Webhook-Hmac-Algorithm", "sha512");
    }
    if wish.form == Form::Openwa {
        for (name, value) in openwa::headers(&parcel.body, parcel.attempts) {
            request = request.header(name, value);
        }
        if let Some(secret) = &wish.secret {
            request = request.header("X-OpenWA-Signature", sign(secret, &[parcel.body.as_bytes()]));
        }
    }
    if matches!(wish.form, Form::Wuzapi | Form::WuzapiJson)
        && let Some(secret) = &wish.secret
    {
        let signed = sign(secret, &[parcel.body.as_bytes()]);
        request = request.header("x-hmac-signature", signed.trim_start_matches("sha256="));
    }
    for (name, value) in &wish.headers {
        request = request.header(name, value);
    }
    match request.body(parcel.body.clone()).send().await {
        Ok(answer) => {
            let status = answer.status();
            if status.is_success() {
                return (Some(status.as_u16()), None);
            }
            let said = words(answer).await.map(|said| format!(" It said: {said}")).unwrap_or_default();
            (Some(status.as_u16()), Some(format!("The receiver answered {status}.{said}")))
        }
        Err(e) if e.is_timeout() => (None, Some("The receiver did not answer in 15 seconds.".into())),
        Err(e) => (None, Some(cause(&e))),
    }
}

/// The beginning of what a receiver says about its fault. A web page is made for eyes, so it is left out.
async fn words(mut answer: reqwest::Response) -> Option<String> {
    let mut said = Vec::new();
    while said.len() < 4096 {
        let Ok(Some(piece)) = answer.chunk().await else { break };
        said.extend_from_slice(&piece);
    }
    let said = String::from_utf8_lossy(&said);
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let short: String = said.chars().filter(|c| !c.is_control()).take(300).collect();
    (!short.is_empty() && !short.starts_with('<')).then_some(short)
}

/// The innermost reason, such as "connection refused". The address stays out of the log.
pub(crate) fn cause(e: &reqwest::Error) -> String {
    let mut inner: &dyn std::error::Error = e;
    while let Some(next) = inner.source() {
        inner = next;
    }
    let here = e.url().and_then(|u| u.host_str()).is_some_and(|h| matches!(h, "localhost" | "127.0.0.1" | "[::1]"));
    let boxed = || ["/.dockerenv", "/run/.containerenv"].iter().any(|mark| std::path::Path::new(mark).exists());
    explain(&inner.to_string(), here && boxed())
}

fn explain(why: &str, own_container: bool) -> String {
    if own_container {
        return "Nothing answers there. Inside a container, localhost is the container itself: use the name of the other \
                container, or host.docker.internal for a program on the server."
            .into();
    }
    if why.contains("invalid peer certificate") {
        return "The certificate of the receiver is not trusted. Renew it, name the certificate of your own authority in \
                WAVEPOST_CA_FILE, or allow it with accept_invalid_certificate."
            .into();
    }
    if why.contains("InvalidContentType") {
        return "The receiver speaks plain HTTP there. Write the address with http://.".into();
    }
    if why.contains("failed to lookup address") || why.contains("dns error") {
        return "No server with that name was found. Look at the address for a typing mistake. When every webhook says this, \
                the server of WavePost has no internet."
            .into();
    }
    format!("The receiver could not be reached: {why}")
}

fn client(any_certificate: bool, guard: &crate::media::Guard) -> reqwest::Client {
    let trust = if any_certificate { crate::tls::accepting_anything() } else { crate::tls::trusting() };
    guard
        .put_on(crate::tls::client(trust))
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("the HTTP client starts")
}

/// An event that collects messages goes out after this many seconds, however many still come.
const MOST_COLLECT: i64 = 60;

/// Webhook, address and device.
type Lane = (String, String, String);

/// The next events per webhook and device, leaving out those that are being served.
fn due(c: &Connection, busy: &str) -> rusqlite::Result<BTreeMap<Lane, Vec<Parcel>>> {
    let mut lanes: BTreeMap<Lane, Vec<Parcel>> = BTreeMap::new();
    // Each outgoing message has its own HTTP result. A failure on one cannot hold up the results
    // of every other message on that number. Keep receipts behind their results, even across restarts.
    // Queues and Chatwoot keep the whole stream in order. Parked events wait for a single trial.
    let mut rows = c.prepare_cached(
        "SELECT seq, request_id, body, attempts, webhook_id, unseal(url), device_id FROM deliveries d
         WHERE next_at <= ?1 AND webhook_id || ' ' || unseal(url) || ' ' || device_id NOT IN (SELECT value FROM json_each(?2))
         AND CASE WHEN d.event IN ('message.sent', 'message.failed') AND d.webhook_id <> ?4
                  AND (unseal(d.url) LIKE 'http://%' OR unseal(d.url) LIKE 'https://%')
             THEN NOT EXISTS (SELECT 1 FROM deliveries earlier INDEXED BY deliveries_result_retry
                 WHERE earlier.webhook_id = d.webhook_id AND earlier.device_id = d.device_id AND earlier.seq < d.seq
                 AND earlier.event IN ('message.sent', 'message.failed')
                 AND iif(json_valid(earlier.body), earlier.body ->> '$.payload.id', NULL)
                   = iif(json_valid(d.body), d.body ->> '$.payload.id', NULL)
                 AND earlier.attempts > 0 AND earlier.next_at < ?3 AND unseal(earlier.url) = unseal(d.url))
             ELSE NOT EXISTS (SELECT 1 FROM deliveries earlier INDEXED BY deliveries_retry
                 WHERE earlier.webhook_id = d.webhook_id AND earlier.device_id = d.device_id AND earlier.seq < d.seq
                 AND earlier.attempts > 0 AND earlier.next_at < ?3 AND unseal(earlier.url) = unseal(d.url)
                 AND (earlier.event NOT IN ('message.sent', 'message.failed') OR d.webhook_id = ?4
                    OR (unseal(d.url) NOT LIKE 'http://%' AND unseal(d.url) NOT LIKE 'https://%')
                    OR (d.event = 'message.ack' AND iif(json_valid(earlier.body), earlier.body ->> '$.payload.id', NULL) IN
                        (SELECT value FROM json_each(iif(json_valid(d.body), d.body, NULL), '$.payload.ids')))))
         END
         ORDER BY next_at, seq LIMIT 512",
    )?;
    let mut rows = rows.query(params![now(), busy, NEVER, RECEIVER])?;
    while let Some(r) = rows.next()? {
        let parcel = Parcel { seq: r.get(0)?, request_id: r.get(1)?, body: r.get(2)?, attempts: r.get(3)? };
        lanes.entry((r.get(4)?, r.get(5)?, r.get(6)?)).or_default().push(parcel);
    }
    Ok(lanes)
}

/// One active request per webhook, address and device. A slow receiver holds up only itself.
pub async fn deliver(core: Arc<Core>) {
    let mut busy: HashSet<String> = HashSet::new();
    let mut working: JoinSet<String> = JoinSet::new();
    let mut closing = core.closing.subscribe();
    while !*closing.borrow() {
        if working.len() < LANES {
            let taken = serde_json::to_string(&busy).unwrap_or_else(|_| "[]".into());
            let lanes = core.store.read(move |c| due(c, &taken)).await.unwrap_or_else(|e| {
                tracing::error!(error = %format!("{e:#}"), "could not read the webhook outbox");
                BTreeMap::new()
            });
            for ((webhook, url, device), parcels) in lanes.into_iter().take(LANES - working.len()) {
                let lane = format!("{webhook} {url} {device}");
                busy.insert(lane.clone());
                let core = core.clone();
                working.spawn(async move {
                    match guard::task(core.serve_receiver(&webhook, &url, &device, parcels)).await {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => {
                            tracing::error!(device, error = %e, "could not record a webhook delivery");
                            tokio::time::sleep(Duration::from_secs(2)).await;
                        }
                        Err(_) => tokio::time::sleep(Duration::from_secs(30)).await,
                    }
                    lane
                });
            }
        }
        tokio::select! {
            _ = closing.changed() => break,
            () = core.hooks_due.notified() => {}
            () = tokio::time::sleep(Duration::from_secs(2)) => {}
            Some(done) = working.join_next() => match done {
                Ok(lane) => { busy.remove(&lane); }
                Err(_) => busy.clear(),
            }
        }
    }
    while working.join_next().await.is_some() {}
}

fn state(done: Option<i64>, next: Option<i64>) -> &'static str {
    match (done, next) {
        (Some(_), _) => "delivered",
        (None, Some(_)) => "waiting",
        (None, None) => "failed",
    }
}

/// An address as anybody may see it who may read messages.
fn place(url: &str) -> String {
    if queue::is_one(url) {
        let (scheme, rest) = url.split_once("://").unwrap_or_default();
        let rest = rest.split('?').next().unwrap_or_default();
        return format!("{scheme}://{}", rest.rsplit('@').next().unwrap_or_default());
    }
    let Ok(mut url) = reqwest::Url::parse(url) else { return String::new() };
    let _ = (url.set_username(""), url.set_password(None));
    url.set_query(None);
    url.set_fragment(None);
    url.into()
}

fn delivery(r: &Row) -> rusqlite::Result<Delivery> {
    let (done, next): (Option<i64>, Option<i64>) = (r.get(7)?, r.get(8)?);
    Ok(Delivery {
        id: r.get(0)?,
        request_id: r.get(1)?,
        webhook: r.get(2)?,
        device: r.get(3)?,
        event: r.get(4)?,
        body: serde_json::from_str(&r.get::<_, String>(5)?).unwrap_or_default(),
        attempts: r.get(6)?,
        state: state(done, next),
        next_at: next.filter(|at| *at < NEVER),
        status: r.get(9)?,
        error: r.get(10)?,
        took_ms: r.get(11)?,
        created_at: r.get(12)?,
        url: place(&r.get::<_, String>(13)?),
        name: r.get(14)?,
        tries: None,
    })
}

/// Writes down how one try went, and keeps the newest 20 of its event.
fn tried(
    c: &Connection,
    delivery: i64,
    at: i64,
    (status, error): (Option<u16>, Option<&str>),
    took_ms: i64,
) -> rusqlite::Result<()> {
    let add = "INSERT INTO tries (delivery, n, at, status, error, took_ms)
        SELECT ?1, coalesce(max(n), 0) + 1, ?2, ?3, ?4, ?5 FROM tries WHERE delivery = ?1";
    c.prepare_cached(add)?.execute(params![delivery, at, status, error, took_ms])?;
    let old = "DELETE FROM tries WHERE delivery = ?1 AND n <= (SELECT max(n) FROM tries WHERE delivery = ?1) - 20";
    c.prepare_cached(old)?.execute([delivery]).map(drop)
}

fn tries(c: &Connection, delivery: i64) -> rusqlite::Result<Vec<Try>> {
    let read = |r: &Row| Ok(Try { at: r.get(0)?, status: r.get(1)?, error: r.get(2)?, took_ms: r.get(3)? });
    c.prepare_cached("SELECT at, status, error, took_ms FROM tries WHERE delivery = ?1 ORDER BY n DESC")?
        .query_map([delivery], read)?
        .collect()
}

const DELIVERY: &str = "SELECT seq, request_id, webhook_id, device_id, event, body, attempts, done_at, next_at, status,
    error, took_ms, created_at, unseal(url),
    (SELECT coalesce(p.saved_name, c.name, p.own_name) FROM chats c LEFT JOIN people p ON p.device_id = c.device_id
        AND p.id = c.chat WHERE c.device_id = deliveries.device_id AND c.chat = body ->> '$.payload.chat_id')
    FROM deliveries";

/// How it went with a receiver: the newest one that was tried, or the newest at all when a thousand wait behind a
/// receiver that is off.
pub(crate) fn last_of(c: &Connection, webhook: &str, device: Option<&str>) -> rusqlite::Result<Option<Last>> {
    let sql = "SELECT done_at, next_at, status, error, created_at FROM (SELECT * FROM deliveries WHERE webhook_id = ?1
        AND (?2 IS NULL OR device_id = ?2) ORDER BY seq DESC LIMIT 1000) ORDER BY attempts > 0 DESC, seq DESC LIMIT 1";
    let read = |r: &Row| {
        let done: Option<i64> = r.get(0)?;
        let at = done.map_or_else(|| r.get(4), Ok)?;
        Ok(Last { state: state(done, r.get(1)?), status: r.get(2)?, error: r.get(3)?, at })
    };
    c.prepare_cached(sql)?.query_row(params![webhook, device], read).optional()
}

fn fixed(id: &str) -> Result<(), ApiError> {
    let text = "This webhook comes from WAVEPOST_WEBHOOK in the settings of the server. Change it there.";
    if id == CONFIGURED { Err(ApiError::new(409, "FROM_ENVIRONMENT", text)) } else { Ok(()) }
}

pub(crate) fn missing(id: &str) -> ApiError {
    ApiError::new(404, "WEBHOOK_NOT_FOUND", format!("There is no webhook \"{id}\"."))
}

/// The webhook that belongs to a device from its creation, the only kind GOWA knows.
pub fn own(device: &str) -> String {
    format!("device:{device}")
}

pub fn check(wish: &Wish) -> Result<(), ApiError> {
    let bad = |text: String| Err(ApiError::new(400, "VALIDATION_ERROR", text));
    if urls(&wish.url).next().is_none() {
        return bad("url: write where to send the events.".into());
    }
    for url in urls(&wish.url) {
        if queue::is_one(url) {
            match queue::fault(url) {
                Some(why) => return bad(format!("url: \"{}\" cannot be used: {why}.", queue::hidden(url))),
                None => continue,
            }
        }
        if !reqwest::Url::parse(url).is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.has_host()) {
            return bad(format!("url: \"{url}\" is not a web address, nor one of a queue server that WavePost knows."));
        }
    }
    let unknown = |name: &String| match wish.form {
        Form::Wavepost => no_event(name),
        Form::EvolutionApi if evolution_api::is_event(name) => None,
        Form::Waha if waha::is_event(name) => None,
        Form::Openwa if openwa::is_event(name) => None,
        Form::Wuzapi | Form::WuzapiJson if wuzapi::is_event(name) => None,
        Form::GoogleSheets => (!matches!(name.trim(), "message" | "message.sent" | "message*" | "message.*" | "*"))
            .then(|| format!("a Google Sheet takes \"message\" and \"message.sent\", and not \"{name}\".")),
        Form::Wuzapi | Form::WuzapiJson => {
            Some(format!("WuzAPI has no event \"{name}\", or none that WavePost can send."))
        }
        Form::Openwa => Some(format!("OpenWA has no event \"{name}\", or none that WavePost can send.")),
        Form::Waha => Some(format!("WAHA has no event \"{name}\", or none that WavePost can send.")),
        Form::EvolutionApi => Some(format!("Evolution API has no event \"{name}\", or none that WavePost can send.")),
    };
    if let Some(text) = wish.events.iter().find_map(unknown) {
        return bad(format!("events: {text}"));
    }
    for (name, value) in &wish.headers {
        let fine = reqwest::header::HeaderName::from_bytes(name.as_bytes()).is_ok()
            && reqwest::header::HeaderValue::from_str(value).is_ok();
        let ours =
            name.to_ascii_lowercase().starts_with("x-webhook-") || name.eq_ignore_ascii_case("x-hub-signature-256");
        if !fine || ours {
            return bad(format!("headers: \"{name}\" cannot be used."));
        }
    }
    if i64::from(wish.collect_seconds) > MOST_COLLECT {
        return bad(format!("collect_seconds: at most {MOST_COLLECT}."));
    }
    if wish.retries.is_some_and(|n| n > 100) {
        return bad("retries: at most 100.".into());
    }
    if wish.retry_wait_seconds.is_some_and(|s| !(1..=28800).contains(&s)) {
        return bad("retry_wait_seconds: from 1 to 28800, which is eight hours.".into());
    }
    if wish.pause_after_failures > 1000 {
        return bad("pause_after_failures: at most 1000.".into());
    }
    if wish.until.is_some_and(|end| end <= now()) {
        return Err(ApiError::new(400, "VALIDATION_ERROR", "until: this moment has passed."));
    }
    Ok(())
}

impl Core {
    async fn serve_receiver(&self, webhook: &str, url: &str, device: &str, parcels: Vec<Parcel>) -> anyhow::Result<()> {
        for parcel in parcels {
            if *self.closing.borrow() {
                break;
            }
            let (seq, attempts, start, at) = (parcel.seq, parcel.attempts, Instant::now(), now());
            let answer = if webhook == RECEIVER {
                match self.webhooks.chatwoot.wish(device).filter(|w| w.url == url && !w.paused) {
                    Some(wish) => {
                        Some((self.tell_chatwoot(&wish, &parcel.body, parcel.attempts).await, Wish::default()))
                    }
                    None => None,
                }
            } else {
                let wish = {
                    let _edit = self.webhooks.editing.lock().await;
                    self.webhooks.wish(webhook).filter(|w| urls(&w.url).any(|u| u == url))
                };
                match wish {
                    Some(wish) => {
                        let parcel = self.with_file(device, &wish, parcel).await;
                        Some((self.tell_receiver(url, &wish, parcel).await, wish))
                    }
                    None => None,
                }
            };
            let Some(((status, error), wish)) = answer else {
                let sql = "UPDATE deliveries SET next_at = NULL, error = ?3 WHERE seq = ?1 AND unseal(url) = ?2 AND next_at IS NOT NULL";
                let gone = url.to_owned();
                self.store.write(move |c| c.execute(sql, params![seq, gone, REMOVED])).await?;
                continue;
            };
            let took = start.elapsed().as_millis() as i64;
            // An old receiver's late answer says nothing about delivery to its replacement.
            if webhook != RECEIVER && !self.webhooks.wish(webhook).is_some_and(|w| urls(&w.url).any(|u| u == url)) {
                break;
            }
            let failed = error.is_some();
            let health = &self.health;
            Counts::add(if failed { &health.webhooks_refused } else { &health.webhooks_delivered }, 1);
            let may_pause = wish.pause_after_failures > 0;
            let pause = self.webhooks.count(webhook, attempts == 0, error.as_deref()).filter(|_| may_pause);
            let paused = pause.is_some();
            let next = match pause {
                Some(pause) => Some(pause.next_at),
                None => wish.wait(attempts).filter(|_| failed).map(|w| now() + w),
            };
            let (id, address) = (webhook.to_owned(), url.to_owned());
            let done = (!failed).then(now);
            let saved = self.store.write(move |c| {
                let there = c.prepare_cached(
                    // The tries of a paused webhook use up none of its event.
                    "UPDATE deliveries SET attempts = iif(?7, max(attempts, 1), attempts + 1), status = ?2, error = ?3,
                        took_ms = ?4, next_at = ?5, done_at = ?6
                     WHERE seq = ?1 AND next_at IS NOT NULL AND unseal(url) = ?8 AND attempts = ?9",
                )?
                .execute(params![seq, status, error, took, next, done, paused, address, attempts])?;
                if there == 0 {
                    return Ok(false);
                }
                tried(c, seq, at, (status, error.as_deref()), took)?;
                if paused {
                    c.prepare_cached(PARK)?.execute(params![id, seq, NEVER])?;
                    c.prepare_cached(WAITED_ENOUGH)?.execute(params![now() - 7 * 86_400, NEVER])?;
                } else if may_pause && !failed {
                    c.prepare_cached(GO_ON)?.execute(params![id, now(), NEVER])?;
                }
                Ok(true)
            });
            let saved = saved.await?;
            if saved && (!failed || next.is_none()) && self.webhooks.has(webhook, |w| w.once) {
                let _ = self.end_webhook(webhook).await;
            }
            if !saved || failed {
                break;
            }
        }
        Ok(())
    }

    /// One event of ours can be several requests in the form of another gateway. All of them come again when one is refused.
    async fn tell_receiver(&self, url: &str, wish: &Wish, mut parcel: Parcel) -> (Option<u16>, Option<String>) {
        let told = match wish.form {
            Form::Wavepost => return self.webhooks.hand_over(url, wish, &parcel).await,
            Form::GoogleSheets => return self.tell_sheet(url, wish, &parcel.body).await,
            Form::EvolutionApi => evolution_api::told(self, wish, url, &parcel.body),
            Form::Waha => waha::told(self, wish, url, &parcel.body),
            Form::Openwa => openwa::told(self, wish, url, &parcel.body),
            Form::Wuzapi | Form::WuzapiJson => wuzapi::told(self, wish, url, &parcel.body),
        };
        let mut last = (None, None);
        for (address, body) in told {
            parcel.body = body;
            last = self.webhooks.hand_over(&address, wish, &parcel).await;
            if last.1.is_some() {
                break;
            }
        }
        last
    }

    /// The event with the file of its message and the original message inside, when the receiver wants them. The queue
    /// holds it without both.
    async fn with_file(&self, device: &str, wish: &Wish, mut parcel: Parcel) -> Parcel {
        let whole = wish.embed_raw || wish.form != Form::Wavepost;
        if (wish.embed_files_mb == 0 && !whole) || wish.form == Form::GoogleSheets {
            return parcel;
        }
        let Ok(mut body) = serde_json::from_str::<Value>(&parcel.body) else { return parcel };
        if !matches!(body["event"].as_str(), Some("message" | "message.sent")) {
            return parcel;
        }
        let wish = &Wish { embed_raw: whole, ..wish.clone() };
        let mut found = self.put_in(device, wish, &mut body["payload"]).await;
        if let Some(all) = body["payload"]["messages"].as_array_mut() {
            for one in all {
                found |= self.put_in(device, wish, one).await;
            }
        }
        if found {
            parcel.body = body.to_string();
        }
        parcel
    }

    async fn put_in(&self, device: &str, wish: &Wish, message: &mut Value) -> bool {
        let raw = wish.embed_raw && self.put_raw(device, message);
        let file = wish.embed_files_mb > 0 && self.put_file(device, wish.embed_files_mb, message).await;
        raw || file
    }

    fn put_raw(&self, device: &str, message: &mut Value) -> bool {
        let raw = message["id"].as_str().and_then(|id| self.whole_message(device, id).ok().flatten());
        let Some(raw) = raw else { return false };
        message["raw"] = raw;
        true
    }

    pub(crate) async fn put_file(&self, device: &str, most_mb: u32, message: &mut Value) -> bool {
        let Some(id) = message["id"].as_str().map(str::to_owned) else { return false };
        let holds = self.message(device, &id).await.ok().and_then(|m| m.content).is_some_and(|c| c.file().is_some());
        if !holds {
            return false;
        }
        let most = u64::from(most_mb) * 1024 * 1024;
        let found = async {
            let media = self.message_file(device, &id).await?;
            let path = self.media.here(media.id.as_deref().unwrap_or_default()).await?;
            let path = path.ok_or_else(|| ApiError::new(404, "MEDIA_NOT_FOUND", "The file is gone."))?;
            let size = tokio::fs::metadata(&path).await.map_err(anyhow::Error::from)?.len();
            if size > most {
                let text = format!("The file has {size} bytes, and this webhook takes {most}.");
                return Err(ApiError::new(413, "FILE_TOO_LARGE", text));
            }
            let bytes = tokio::fs::read(&path).await.map_err(anyhow::Error::from)?;
            let file = BASE64_STANDARD.encode(bytes);
            Ok::<_, ApiError>(json!({ "mime": media.mime, "name": media.name, "size": size, "base64": file }))
        };
        message["file"] = found.await.unwrap_or_else(|e| json!({ "error_code": e.code, "error": e.message }));
        true
    }

    /// The one from the settings of the server.
    fn configured(&self) -> Option<Webhook> {
        let wish = self.webhooks.server.clone();
        if wish.url.is_empty() {
            return None;
        }
        let (has_secret, created_at) = (!self.webhooks.secret.is_empty(), self.health.started_at);
        let id = CONFIGURED.to_owned();
        Some(shown(Webhook { has_secret, from_environment: true, ..Webhook::new(id, None, wish, created_at) }))
    }

    pub async fn list_webhooks(&self, device: Option<&str>) -> Result<Vec<Webhook>, ApiError> {
        let mut found: Vec<Webhook> = {
            let all = self.webhooks.all.read();
            // One whose time is over hears nothing any more, and the next cleaning takes it away.
            let there = |w: &&Webhook| w.wish.until.is_none_or(|end| end > now());
            let wanted = |w: &&Webhook| device.is_none() || w.device.as_deref() == device;
            all.iter().filter(there).filter(wanted).cloned().map(shown).collect()
        };
        if let Some(own) = self.configured().filter(|_| device.is_none()) {
            found.insert(0, own);
        }
        let with_last = self.store.read(move |c| {
            for one in &mut found {
                one.last = last_of(c, &one.id, None)?;
            }
            Ok(found)
        });
        Ok(with_last.await?)
    }

    pub fn webhook(&self, id: &str) -> Result<Webhook, ApiError> {
        if id == CONFIGURED {
            return self.configured().ok_or_else(|| missing(id));
        }
        let all = self.webhooks.all.read();
        all.iter().find(|w| w.id == id).cloned().map(shown).ok_or_else(|| missing(id))
    }

    /// With its secret, for changing only some of its fields.
    pub fn webhook_wish(&self, id: &str) -> Result<Wish, ApiError> {
        fixed(id)?;
        self.webhooks.wish(id).ok_or_else(|| missing(id))
    }

    pub async fn save_webhook(&self, id: String, device: Option<String>, wish: Wish) -> Result<Webhook, ApiError> {
        let core = self.arc();
        self.finish(async move { core.write_webhook(id, device, wish).await }).await
    }

    async fn write_webhook(&self, id: String, device: Option<String>, mut wish: Wish) -> Result<Webhook, ApiError> {
        fixed(&id)?;
        let Wish { url: before, headers, .. } = self.webhooks.wish(&id).unwrap_or_default();
        // A client that sends back what it read has only this word for them.
        for (name, value) in wish.headers.iter_mut().filter(|(_, value)| *value == "hidden") {
            headers.get(name).inspect(|known| value.clone_from(known));
        }
        wish.url = urls(&wish.url).map(|url| queue::unhidden(url, &before)).collect::<Vec<_>>().join(",");
        check(&wish)?;
        self.webhooks.guard.allows(&wish.url).await?;
        // An empty secret takes the own secret away. Signing with an empty key would protect nothing.
        wish.secret = wish.secret.filter(|s| !s.is_empty());
        let text = serde_json::to_string(&wish).map_err(anyhow::Error::from)?;
        // Resolve the address before taking the lock so a slow lookup delays no other receiver.
        let editing = self.webhooks.editing.lock().await;
        let before = self.webhooks.wish(&id).unwrap_or_default().url;
        let (row, owner, at) = (id.clone(), device.clone(), now());
        let after = wish.url.clone();
        self.store
            .write(move |c| {
                readdress(c, &row, &before, &after)?;
                c.execute(
                    "INSERT INTO webhooks (id, device_id, config, created_at) VALUES (?1, ?2, seal(?3), ?4)
                     ON CONFLICT DO UPDATE SET config = excluded.config",
                    params![row, owner, text, at],
                )?;
                c.execute(GO_ON, params![row, at, NEVER])
            })
            .await?;
        self.webhooks.go_on(&id);
        let shared = device.is_none();
        {
            let mut all = self.webhooks.all.write();
            match all.iter_mut().find(|w| w.id == id) {
                Some(known) => (known.has_secret, known.wish) = (wish.secret.is_some(), wish),
                None => all.push(Webhook::new(id.clone(), device, wish, at)),
            }
        }
        drop(editing);
        self.hooks_due.notify_one();
        if shared {
            cluster::whole::shared_changed().await;
        }
        self.webhook(&id)
    }

    /// After a number came in with webhooks and a connection with Chatwoot of its own.
    pub(crate) async fn know_webhooks(&self, device: &str) -> Result<(), ApiError> {
        let own = device.to_owned();
        let new = self.store.read(move |c| stored(c, Some(&own))).await?;
        self.webhooks.all.write().extend(new);
        self.know_chatwoot(device).await
    }

    pub async fn remove_webhook(&self, id: &str) -> Result<(), ApiError> {
        let (core, id) = (self.arc(), id.to_owned());
        self.finish(async move { core.delete_webhook(&id).await }).await
    }

    async fn delete_webhook(&self, id: &str) -> Result<(), ApiError> {
        let editing = self.webhooks.editing.lock().await;
        fixed(id)?;
        self.webhook(id)?;
        let row = id.to_owned();
        self.store
            .write(move |c| {
                c.execute(STOP, params![row, REMOVED])?;
                c.execute("DELETE FROM webhooks WHERE id = ?1", [row])
            })
            .await?;
        self.webhooks.all.write().retain(|w| w.id != id);
        drop(editing);
        cluster::whole::shared_changed().await;
        Ok(())
    }

    /// Removes a webhook that has done its work, unless something still waits to be delivered.
    async fn end_webhook(&self, id: &str) -> Result<(), ApiError> {
        let row = id.to_owned();
        let sql = "SELECT EXISTS (SELECT 1 FROM deliveries WHERE webhook_id = ?1 AND next_at IS NOT NULL)";
        if self.store.read(move |c| c.query_row(sql, [row], |r| r.get(0))).await? {
            return Ok(());
        }
        self.remove_webhook(id).await
    }

    pub(crate) async fn end_webhooks(&self, at: i64) {
        let past = |w: &&Webhook| w.wish.until.is_some_and(|end| end <= at);
        let ids: Vec<String> = self.webhooks.all.read().iter().filter(past).map(|w| w.id.clone()).collect();
        for id in ids {
            let _ = self.end_webhook(&id).await;
        }
    }

    /// Tells the webhooks that a number was removed. Its queue goes with it, so this is sent from memory.
    pub(crate) fn tell_removed(self: &Arc<Self>, device: &str) {
        const GONE: &str = "device.removed";
        let body =
            json!({ "event": GONE, "device_id": device, "timestamp": rfc3339(now()), "payload": {} }).to_string();
        for (webhook, url) in self.webhooks.receivers(device, GONE, &json!({})) {
            let Some(wish) = self.webhooks.wish(&webhook) else { continue };
            let request_id = uuid::Uuid::new_v4().to_string();
            let mut parcel = Parcel { seq: 0, request_id, body: body.clone(), attempts: 0 };
            let core = self.clone();
            tokio::spawn(async move {
                for wait in [5, 30, 0] {
                    let (_, error) = core.webhooks.hand_over(&url, &wish, &parcel).await;
                    let Some(error) = error else { return };
                    if wait == 0 || wish.wait(parcel.attempts).is_none() {
                        tracing::warn!(webhook, error, "a receiver did not hear that a number was removed");
                        return;
                    }
                    parcel.attempts += 1;
                    tokio::time::sleep(Duration::from_secs(wait)).await;
                }
            });
        }
    }

    pub(crate) fn forget_webhooks_of(&self, device: &str) {
        self.webhooks.all.write().retain(|w| w.device.as_deref() != Some(device));
        self.webhooks.chatwoot.forget(device);
    }

    /// Sends one sample event now and tells what the receiver answered. It stays in the list of deliveries.
    pub async fn test_webhook(&self, id: &str) -> Result<Tested, ApiError> {
        let wish = self.webhook_wish(id)?;
        let payload = json!({ "text": "This is a test from WavePost." });
        let body = json!({ "event": SAMPLE, "device_id": null, "timestamp": rfc3339(now()), "payload": payload });
        let parcel =
            Parcel { seq: 0, request_id: uuid::Uuid::new_v4().to_string(), body: body.to_string(), attempts: 0 };
        let device = self.webhook(id)?.device;
        let (start, at) = (Instant::now(), now());
        let first = urls(&wish.url).next().unwrap_or_default().to_owned();
        let (status, error) = self.webhooks.hand_over(&first, &wish, &parcel).await;
        let took_ms = start.elapsed().as_millis() as u64;
        let (row, why, done) = (id.to_owned(), error.clone(), error.is_none().then(now));
        // Each delivery belongs to a device. A gateway without one has nowhere to write the test down.
        let kept = self.store.write(move |c| {
            let seq = c.query_row(
                "INSERT INTO deliveries (request_id, webhook_id, url, device_id, event, body, attempts, done_at, status, error,
                    took_ms, created_at, seq)
                 SELECT ?1, ?2, seal(?3), id, ?4, ?5, 1, ?6, ?7, ?8, ?9, ?10, ?12 FROM devices WHERE id = coalesce(?11, id)
                 ORDER BY created_at LIMIT 1 RETURNING seq",
                params![
                    parcel.request_id, row, first, SAMPLE, parcel.body, done, status, why, took_ms as i64, at, device,
                    cluster::next_number(c, "deliveries")?
                ],
                |r| r.get::<_, i64>(0),
            );
            let seq = seq.optional()?;
            if let Some(seq) = seq {
                tried(c, seq, at, (status, why.as_deref()), took_ms as i64)?;
            }
            Ok(seq)
        });
        let delivery = kept.await?;
        if error.is_none() && self.webhooks.pauses(id) {
            let row = id.to_owned();
            self.store.write(move |c| c.execute(GO_ON, params![row, now(), NEVER])).await?;
            self.webhooks.go_on(id);
            self.hooks_due.notify_one();
        }
        Ok(Tested { ok: error.is_none(), status, error, took_ms, delivery })
    }

    /// A page of them, or `one` with its tries. A page has no tries, because those of a receiver that is off are many.
    pub async fn deliveries(
        &self,
        webhook: Option<String>,
        state: Option<String>,
        one: Option<i64>,
        before: Option<i64>,
        limit: i64,
    ) -> Result<Vec<Delivery>, ApiError> {
        let (from, before) = one.map_or((0, before.unwrap_or(i64::MAX)), |id| (id, id.saturating_add(1)));
        let found = self.store.read(move |c| {
            let mut found: Vec<Delivery> = c.prepare_cached(&format!(
                "{DELIVERY} WHERE seq >= ?5 AND seq < ?1 AND (?2 IS NULL OR webhook_id = ?2) AND (?3 IS NULL OR ?3 =
                    CASE WHEN done_at IS NOT NULL THEN 'delivered' WHEN next_at IS NOT NULL THEN 'waiting' ELSE 'failed' END)
                 ORDER BY seq DESC LIMIT ?4"
            ))?
            .query_map(params![before, webhook, state, limit.clamp(1, 200), from], delivery)?
            .collect::<rusqlite::Result<_>>()?;
            for it in found.iter_mut().filter(|_| one.is_some()) {
                it.tries = Some(tries(c, it.id)?);
            }
            Ok(found)
        });
        Ok(found.await?)
    }

    pub fn delivery_device(&self, id: i64) -> Result<String, ApiError> {
        let sql = "SELECT device_id FROM deliveries WHERE seq = ?1";
        let found: Option<String> = self.store.read_now(|c| c.query_row(sql, [id], |r| r.get(0)).optional())?;
        found.ok_or_else(|| ApiError::new(404, "DELIVERY_NOT_FOUND", "There is no such delivery."))
    }

    /// Sends one delivery again, or every failed one of a webhook except the tests.
    pub async fn redeliver(&self, webhook: Option<String>, id: Option<i64>) -> Result<usize, ApiError> {
        let changed = self.store.write(move |c| {
            c.execute(
                "UPDATE deliveries SET next_at = ?1, attempts = 0, done_at = NULL
                 WHERE (?2 IS NOT NULL AND seq = ?2)
                    OR (?2 IS NULL AND webhook_id = ?3 AND done_at IS NULL AND event <> ?4)",
                params![now(), id, webhook, SAMPLE],
            )
        });
        let changed = changed.await?;
        self.hooks_due.notify_one();
        Ok(changed)
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Tested {
    pub ok: bool,
    pub status: Option<u16>,
    pub error: Option<String>,
    pub took_ms: u64,
    /// Its place in the list of deliveries.
    pub delivery: Option<i64>,
}

fn shown(mut w: Webhook) -> Webhook {
    w.wish.secret = None;
    w.wish.url = urls(&w.wish.url).map(queue::hidden).collect::<Vec<_>>().join(",");
    w.wish.headers.values_mut().for_each(|v| *v = "hidden".into());
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn http_results_wait_for_their_own_message_and_queues_keep_their_order() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::store::Store::open(&dir.path().join("wavepost.db")).unwrap();
        store.write(|c| {
            c.execute("INSERT INTO devices (id, session, created_at) VALUES ('shop', 1, 1)", [])?;
            let add = |hook: &str, url: &str, event: &str, payload: Value, failed: bool| {
                let body = json!({ "event": event, "payload": payload }).to_string();
                let next = if failed { now() + 300 } else { now() };
                c.execute("INSERT INTO deliveries (request_id, webhook_id, url, device_id, event, body, attempts, next_at, created_at)
                   VALUES ('test', ?1, seal(?2), 'shop', ?3, ?4, ?5, ?6, 1)", params![hook, url, event, body, failed, next])
            };
            for (hook, url) in [("results", "https://example.org"), (RECEIVER, "https://desk.example.org"),
                                ("queue", "sqs://sqs.example.org/orders.fifo")] {
                add(hook, url, "message.sent", json!({"id": "A"}), true)?;
                add(hook, url, "message.failed", json!({"id": "A"}), false)?;
                add(hook, url, "message.ack", json!({"ids": ["A", "C"]}), false)?;
                add(hook, url, "message.sent", json!({"id": "B"}), false)?;
                add(hook, url, "message.ack", json!({"ids": ["B"]}), false)?;
            }
            let ready = due(c, "[]")?;
            assert_eq!(ready.len(), 1);
            let ((hook, _, _), packets) = ready.into_iter().next().unwrap();
            assert_eq!(hook, "results");
            assert_eq!(packets.iter().map(|p| p.seq).collect::<Vec<_>>(), [4, 5]);
            // A damaged older result must not prevent an upgrade or block other messages.
            c.execute_batch("UPDATE deliveries SET body = '{' WHERE seq = 1; REINDEX deliveries_result_retry;")?;
            let after = due(c, "[]")?;
            assert!(after.values().flatten().any(|p| p.seq == 5));
            Ok(())
        }).await.unwrap();
    }

    #[test]
    fn the_waits_are_the_ones_that_were_asked_for() {
        let waits = |wish: Wish| (0..).map_while(|tried| wish.wait(tried)).collect::<Vec<_>>();
        assert_eq!(waits(Wish::default()), WAITS);
        let four = Wish { retries: Some(4), ..Wish::default() };
        assert_eq!(waits(four.clone()), WAITS[..4]);
        let slow = Wish { retry_wait_seconds: Some(9000), ..four };
        assert_eq!(waits(slow.clone()), [9000, 18000, 28800, 28800]);
        assert_eq!(waits(Wish { retry_same_wait: true, ..slow }), [9000; 4]);
    }

    #[test]
    fn a_receiver_that_does_not_answer_is_explained() {
        assert!(explain("connection refused", true).contains("name of the other container"));
        assert!(explain("invalid peer certificate: UnknownIssuer", false).contains("accept_invalid_certificate"));
        assert_eq!(explain("connection refused", false), "The receiver could not be reached: connection refused");
        let lookup = "failed to lookup address information: Temporary failure in name resolution";
        assert!(explain(lookup, false).starts_with("No server with that name"));
    }

    #[test]
    fn filters_choose_by_name_chat_and_sender() {
        let wish = Wish { events: vec!["message.*".into(), "message".into()], skip_own: true, ..Wish::default() };
        let mine = json!({ "chat_id": "1@s.whatsapp.net", "is_from_me": true });
        let theirs = json!({ "chat_id": "1@g.us", "is_from_me": false });
        assert!(matches(&wish, "message.reaction", &theirs) && matches(&wish, "message", &theirs));
        assert!(!matches(&wish, "message", &mine) && !matches(&wish, "device.connected", &theirs));
        assert!(!matches(&Wish { skip_groups: true, ..Wish::default() }, "message", &theirs));
        let one = Wish { chats: vec![Address("2@g.us".into())], ..Wish::default() };
        assert!(!matches(&one, "message", &theirs));
        let sheet = Wish { form: Form::GoogleSheets, ..Wish::default() };
        assert!(matches(&sheet, "message", &theirs) && matches(&sheet, "message.sent", &mine));
        assert!(!matches(&sheet, "message.ack", &theirs));
        assert!(!matches(&Wish { skip_own: true, ..sheet }, "message.sent", &mine));
    }
}
