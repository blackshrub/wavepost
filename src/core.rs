//! Devices and number health.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Weak};
use std::time::Duration;

use anyhow::Result;
use async_trait::async_trait;
use parking_lot::{Mutex, RwLock};
use rusqlite::{OptionalExtension, params};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::{Notify, broadcast, oneshot};
use tokio::task::AbortHandle;
use tokio::time::timeout;

use crate::access::Access;
use crate::away::Away;
use crate::bucket::Bucket;
use crate::engine::{ChatChange, Engine, Inbound, Link, LinkEvent, Passkey, Proxy, Reach, Shown, Sink};
use crate::guard;
use crate::health::{Counts, Health};
use crate::media::MediaStore;
use crate::ops::types::{NewChatLimit, Presence};
use crate::ops::whatsapp::{Act, Action, ContactBlocked, DeviceNewChatLimit};
use crate::outbox::run_queue;
pub use crate::outbox::{Message, NewMessage};
use crate::people::{self, Echo};
use crate::receipts::Receipt;
use crate::rules::DeviceSettings;
use crate::store::Store;
use crate::talk::Live;
use crate::webhook::{self, Webhooks};

/// WhatsApp gives no end time with error 463, so one new chat is tried again after this long.
const PROBE_AFTER: i64 = 3600;

pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

#[derive(Debug)]
pub struct ApiError {
    pub status: u16,
    pub code: &'static str,
    pub message: String,
}

impl ApiError {
    pub fn new(status: u16, code: &'static str, message: impl Into<String>) -> Self {
        Self { status, code, message: message.into() }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ApiError {}

impl From<anyhow::Error> for ApiError {
    fn from(e: anyhow::Error) -> Self {
        tracing::error!(error = %format!("{e:#}"), "request failed");
        Self::new(500, "INTERNAL_ERROR", "The gateway could not finish this request. Its log has the cause.")
    }
}

#[derive(Debug, Clone, Default)]
pub struct Settings {
    /// `user:password` pairs and keys from the configuration. They may do everything.
    pub owner_secrets: Vec<String>,
    pub webhook_url: Option<String>,
    pub webhook_secret: String,
    pub webhook_events: Option<String>,
    /// New webhooks in the form of WuzAPI are JSON and not a form.
    pub wuzapi_json: bool,
    /// A connection with Chatwoot, for the device that is named or for the only one there is.
    pub chatwoot: crate::chatwoot::FromEnvironment,
    pub new_chats_per_minute: i64,
    /// Nothing means that it grows with the age of the link.
    pub new_chats_per_day: Option<i64>,
    /// How long to wait for WhatsApp's answer before the same id is sent again.
    pub answer_within: i64,
    /// Hosts inside the own network that files may be fetched from, such as `minio`.
    pub media_hosts: Vec<String>,
    /// Webhooks and services may only be on public addresses, or on those hosts.
    pub stay_outside: bool,
    /// Where files stay, when that is not the disk of this server.
    pub bucket: Option<crate::bucket::Place>,
    /// Where a live copy goes for reports.
    pub copy: Option<crate::mirror::Target>,
    /// Web pages of other hosts that may call the API from a browser.
    pub cors: Vec<axum::http::HeaderValue>,
    /// The proxy of every device that has none of its own. With several, each device takes one of them.
    pub proxy: Option<String>,
    /// The description of the API is only for people with a key.
    pub closed_reference: bool,
    /// Names of people and chats are told in events and not stored.
    pub no_names: bool,
    /// How many visitors a `--demo` server takes at once. None means that it is no playground.
    pub guests: usize,
    /// What phones show under Linked devices, for devices without a name of their own.
    pub name_on_phone: Option<String>,
    /// No message leaves, and the people of `PEOPLE` answer.
    pub demo: bool,
    pub keep: crate::keep::Keep,
    /// In front of every address, such as `/whatsapp`, for a server behind a proxy that shares its name. Empty for none.
    pub base_path: String,
    /// How long a request for a code waits for WhatsApp. None means 20 seconds.
    pub link_wait: Option<Duration>,
    /// The address that leads to the newest release. None means that nobody is asked.
    pub releases: Option<String>,
    /// Which of them are installed without anybody asking for it.
    pub alone: crate::update::Alone,
    /// The server that speaks texts and writes speech down.
    pub speech: Option<crate::speech::Place>,
    /// The name, the logo and the languages of the pages.
    pub face: std::sync::Arc<crate::face::Face>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Device {
    pub id: String,
    pub jid: Option<String>,
    /// WhatsApp's hidden id of this number. Others may mention it by this one.
    pub lid: Option<String>,
    pub name: Option<String>,
    /// The number uses WhatsApp Business.
    pub is_business: bool,
    /// How its messages travel: `phone` for a linked phone, `cloud` for Meta's official API, `relay` for a program of yours.
    pub connection: &'static str,
    /// `logged_in` when it works, `connecting` while a QR code waits, `stopped` when somebody stopped it, otherwise `disconnected`.
    pub state: &'static str,
    pub restricted_until: Option<i64>,
    pub restricted_reason: Option<String>,
    pub waiting: i64,
    pub created_at: i64,
    /// When its link with the phone ended, for a number that had one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logged_out_at: Option<i64>,
    /// What people read below the name of this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// The address of its picture. It works for some days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture_url: Option<String>,
    /// Your own tags for it, from `devices.change_settings`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

#[derive(Debug, Default)]
pub struct NewDevice {
    pub id: Option<String>,
    pub proxy: Option<String>,
    pub webhook: Option<webhook::Wish>,
}

/// Something that happened, for the live stream and for callers waiting on a message.
#[derive(Debug, Clone, Serialize)]
pub struct Notice {
    pub event: &'static str,
    pub device_id: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<String>,
    pub data: Value,
}

#[derive(Debug, Clone)]
pub struct Qr {
    pub code: String,
    /// Names the picture of this code. It cannot be guessed and dies with the code.
    pub token: String,
    pub expires_at: i64,
}

/// Where linking with a passkey stands.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PasskeyStep {
    /// `none`, `awaiting_response` or `awaiting_confirmation`.
    pub status: &'static str,
    /// The options for `navigator.credentials.get()` in the browser, on a page of web.whatsapp.com.
    pub challenge: Option<Value>,
    /// Compare it with the phone.
    pub code: Option<String>,
    /// True when WhatsApp needs no comparison.
    pub skip_code: bool,
    /// Why the last try failed.
    pub error: Option<String>,
}

pub(crate) const NO_PASSKEY: PasskeyStep =
    PasskeyStep { status: "none", challenge: None, code: None, skip_code: false, error: None };

const NEW_CODE: &str = "Ask for a new code and link again.";

/// A star at the end stands for many devices in the list of a key, so no device has one in its name.
pub(crate) fn check_device_id(id: &str) -> Result<(), ApiError> {
    if id.is_empty() || id.len() > 128 || id.chars().any(|c| c.is_control() || c == '/' || c == '*') {
        let text = "device_id: at most 128 characters, without a slash or a star.";
        return Err(ApiError::new(400, "VALIDATION_ERROR", text));
    }
    Ok(())
}

fn no_step() -> ApiError {
    ApiError::new(409, "NO_PASSKEY_STEP", "Linking does not wait for this step now.")
}

pub enum Login {
    Scan(Qr),
    AlreadyLinked,
}

pub(crate) struct Line {
    /// Names the keys. A link that ended leaves them behind and the next one gets new ones.
    pub(crate) session: AtomicI32,
    /// The phone took the code but we have not stored the first connected event yet.
    pub(crate) pairing: AtomicBool,
    /// Serializes device changes with connection events, without blocking message receipts.
    pub(crate) changing: tokio::sync::Mutex<()>,
    pub(crate) link: tokio::sync::Mutex<Option<Arc<dyn Link>>>,
    /// The id of the proxy in use, without its credentials.
    pub(crate) opened_with: Mutex<Option<String>>,
    pub(crate) online: AtomicBool,
    pub(crate) interrupted: tokio::sync::watch::Sender<()>,
    /// Somebody stopped it.
    pub(crate) stopped: AtomicBool,
    pub(crate) away: Mutex<Away>,
    pub(crate) qr: Mutex<Option<Qr>>,
    /// The call this device is in, or was in last.
    pub(crate) talk: Mutex<Option<Arc<Live>>>,
    pub(crate) passkey: Mutex<PasskeyStep>,
    /// Counts the connections, so that news from an earlier one is not taken for news from this one.
    pub(crate) turn: AtomicU64,
    pub(crate) wake: Notify,
    pub(crate) counts: Counts,
    /// When WhatsApp last said anything on this connection.
    pub(crate) heard: AtomicI64,
    /// When this number last showed that it is in use.
    pub(crate) shown: AtomicI64,
    /// When a connection without an answer was last replaced.
    pub(crate) revived: AtomicI64,
    /// When the next follow-up may be queued for this number.
    pub(crate) follow_up_at: AtomicI64,
    /// When a fault last broke this connection, and how many did shortly after each other.
    faults: Mutex<(i64, u32)>,
    /// The message to the own number that waits for its answer: nothing, or the code of a refusal.
    pub(crate) test: Mutex<Option<(String, oneshot::Sender<Option<String>>)>>,
    /// One test at a time.
    pub(crate) testing: Arc<tokio::sync::Mutex<()>>,
    /// One file at a time is fetched ahead.
    pub(crate) fetching: tokio::sync::Mutex<()>,
    /// What WhatsApp last said about new chats, and when it was asked.
    pub(crate) new_chats: Mutex<(i64, Option<NewChatLimit>)>,
    /// The last answers about single groups.
    pub(crate) groups: crate::groups::Answers,
    pub(crate) labels: Mutex<crate::labels::Labels>,
    /// The pictures to ask for, and whether nobody does it yet.
    pub(crate) pictures_due: Mutex<Option<(std::collections::VecDeque<String>, bool)>>,
    /// When the names of all groups were last asked for.
    pub(crate) names_asked: Mutex<i64>,
    /// Chats that show "typing" before their next message.
    pub(crate) typers: AtomicUsize,
    /// Chats in which somebody asked to keep "typing" on.
    pub(crate) typing: Mutex<HashMap<String, AbortHandle>>,
}

impl Line {
    /// End typing, uploads and sends that still belong to this connection.
    pub(crate) fn offline(&self) -> bool {
        let was = self.online.swap(false, Ordering::Relaxed);
        self.interrupted.send_replace(());
        self.wake.notify_one();
        was
    }

    pub(crate) fn passkey(&self) -> PasskeyStep {
        self.passkey.lock().clone()
    }
}

/// What one connection reports to. Closing a connection takes a moment, and the next one may be open by then.
struct Ear {
    // An engine can still hold a callback after a connection or a whole shard has ended.
    core: Weak<Core>,
    line: Weak<Line>,
    session: i32,
    turn: u64,
}

impl Ear {
    fn current(&self, device: &str, line: &Arc<Line>) -> Option<Arc<Core>> {
        let core = self.core.upgrade()?;
        (line.session.load(Ordering::Relaxed) == self.session
            && core.line(device).is_ok_and(|current| Arc::ptr_eq(line, &current)))
        .then_some(core)
    }
}

#[async_trait]
impl Sink for Ear {
    async fn event(&self, device: &str, event: LinkEvent) {
        use LinkEvent::*;
        // About the connection itself. A goodbye that comes late must not end the next link.
        let own = matches!(
            event,
            Broken
                | Online { .. }
                | Offline { .. }
                | Qr { .. }
                | QrExpired
                | Paired { .. }
                | Banned { .. }
                | Restricted { .. }
                | Passkey(_)
                | LinkFailed { .. }
                | LoggedOut { .. }
                | Replaced
                | Refused { .. }
                | Outdated
        );
        let Some(line) = self.line.upgrade() else { return };
        let _change = if own { Some(line.changing.lock().await) } else { None };
        if (!own || line.turn.load(Ordering::Relaxed) == self.turn)
            && let Some(core) = self.current(device, &line)
        {
            core.event(device, event).await;
        }
    }

    async fn inbound(&self, device: &str, batch: Vec<Inbound>) -> Result<()> {
        let Some(core) = self.line.upgrade().and_then(|line| self.current(device, &line)) else {
            anyhow::bail!("The message belongs to a previous session.");
        };
        core.inbound(device, batch).await
    }
}

pub struct Core {
    pub store: Store,
    pub settings: Settings,
    pub hooks_due: Notify,
    pub(crate) closing: tokio::sync::watch::Sender<bool>,
    pub(crate) webhooks: Arc<Webhooks>,
    /// Wakes the clock that starts schedules and blasts.
    pub(crate) clock: Arc<Notify>,
    /// Wakes the renewal of live channels.
    pub(crate) live_due: Arc<Notify>,
    pub(crate) health: Health,
    pub(crate) update: crate::update::Known,
    /// What was done and is not written down yet.
    pub(crate) audit: Mutex<Vec<crate::audit::Entry>>,
    pub(crate) audit_waits: Arc<Notify>,
    /// Programs that somebody let in and that have not picked up their key yet, see `oauth.rs`.
    pub(crate) let_in: Mutex<HashMap<crate::access::Hash, crate::oauth::Waiting>>,
    /// Held while lines of the log are on their way to the database.
    pub(crate) audit_writing: tokio::sync::Mutex<()>,
    pub(crate) bots: crate::bot::Desk,
    pub(crate) plugins: crate::plugins::Desk,
    pub media: MediaStore,
    pub mirror: Option<Arc<crate::mirror::Mirror>>,
    pub access: Access,
    pub(crate) proxies: RwLock<Vec<crate::pool::Shared>>,
    pub(crate) changing_proxies: tokio::sync::Mutex<()>,
    pub(crate) bucket_troubles: crate::own_bucket::Troubles,
    /// Tells the program to end in order and start once more.
    pub again: Arc<Notify>,
    /// Held while an update is fetched and tried.
    pub(crate) renewing: tokio::sync::Mutex<()>,
    /// The requests with a key of their own that are being worked on, each with its turn.
    pub(crate) repeating: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    pub(crate) name_on_phone: String,
    engine: Arc<dyn Engine>,
    lines: RwLock<HashMap<String, Arc<Line>>>,
    notices: broadcast::Sender<Arc<Notice>>,
    pub(crate) me: Weak<Core>,
}

/// The chat every status update belongs to.
pub const STATUS: &str = "status@broadcast";

/// Turns what people type into a WhatsApp address, the way GOWA does.
pub fn address(phone: &str) -> Result<String, ApiError> {
    let phone = phone.trim();
    let bad = || ApiError::new(400, "INVALID_JID", format!("\"{phone}\" is not a phone number or a WhatsApp address."));
    if let Some(id) = business_scoped(phone) {
        return Ok(format!("{id}@lid"));
    }
    if let Some((user, server)) = phone.split_once('@') {
        // Other gateways write `c.us` for a person, and an id can name one device of theirs, as in `62812:7@…`.
        let server = if server == "c.us" { "s.whatsapp.net" } else { server };
        if ["s.whatsapp.net", "lid"].contains(&server) {
            let digits = user.split(['.', ':']).next().unwrap_or_default().trim_start_matches('+');
            let fits = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
            return if fits { Ok(format!("{digits}@{server}")) } else { Err(bad()) };
        }
        let known = ["g.us", "newsletter", "broadcast"].contains(&server);
        return if user.is_empty() || !known { Err(bad()) } else { Ok(phone.into()) };
    }
    let digits: String = phone.chars().filter(|c| !matches!(c, '+' | ' ' | '-' | '(' | ')' | '.')).collect();
    if digits.len() < 5 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    // Groups from before 2021 are named by the number of their maker and a time.
    if digits.len() > 15 && phone.split_once('-').is_some_and(|(who, at)| who.len() + at.len() == digits.len()) {
        return Ok(format!("{phone}@g.us"));
    }
    if digits.starts_with('0') {
        return Err(ApiError::new(
            400,
            "INVALID_JID",
            "Write the number with its country code, for example 447700... and not 07700...",
        ));
    }
    Ok(format!("{digits}@{}", if digits.len() <= 15 { "s.whatsapp.net" } else { "g.us" }))
}

/// The id under which Meta shows somebody to one business who keeps the number to themselves, such as `US.13491208655302741918`
/// or `ID.ENT.11815799212886844830`.
fn business_scoped(text: &str) -> Option<&str> {
    let id = text.strip_suffix("@lid").unwrap_or(text);
    let (country, rest) = id.split_once('.')?;
    let rest = rest.strip_prefix("ENT.").unwrap_or(rest);
    let fits = country.len() == 2
        && country.bytes().all(|b| b.is_ascii_uppercase())
        && (1..=128).contains(&rest.len())
        && rest.bytes().all(|b| b.is_ascii_alphanumeric());
    fits.then_some(id)
}

/// The same for a message, which can also go to a username. WhatsApp says later who that is.
pub fn recipient(text: &str) -> Result<String, ApiError> {
    let text = text.trim();
    let Some(name) = text.strip_prefix('@') else { return address(text) };
    let fits = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_');
    if !(3..=35).contains(&name.len()) || !name.bytes().all(fits) {
        return Err(ApiError::new(400, "INVALID_JID", format!("\"{text}\" is not a WhatsApp username.")));
    }
    Ok(text.to_ascii_lowercase())
}

impl Settings {
    pub(crate) fn guard(&self) -> crate::media::Guard {
        crate::media::Guard::new(!self.stay_outside, &self.media_hosts)
    }
}

impl Core {
    pub async fn start(store: Store, engine: Arc<dyn Engine>, settings: Settings) -> Result<Arc<Self>> {
        let access = Access::open(&store, &settings.owner_secrets).await?;
        let files = store.folder.join("media");
        let bucket = settings.bucket.as_ref().map(|b| Bucket::open(b, store.clone(), files.clone())).transpose()?;
        let media = MediaStore::open(files, settings.media_hosts.clone(), bucket)?;
        let mirror = crate::mirror::Mirror::open(settings.copy.clone(), &store).await?;
        let proxies = Proxy::several(settings.proxy.as_deref().unwrap_or_default())?;
        let proxies = RwLock::new(store.read(move |c| crate::pool::open(c, proxies)).await?);
        let name_on_phone = settings.name_on_phone.clone().unwrap_or_else(|| "WavePost".into());
        let wanted = settings.clone();
        let webhooks = Arc::new(
            store
                .write(move |c| {
                    let hooks = Webhooks::open(c, &wanted)?;
                    webhook::resume_waiting(c)?;
                    Ok(hooks)
                })
                .await?,
        );
        if settings.no_names {
            store.write(|c| c.execute_batch(crate::person::NO_NAMES)).await?;
        }
        let guard = settings.guard();
        let core = Arc::new_cyclic(|me| Self {
            store,
            media,
            mirror,
            access,
            settings,
            hooks_due: Notify::new(),
            closing: tokio::sync::watch::Sender::new(false),
            webhooks,
            clock: Arc::default(),
            live_due: Arc::default(),
            health: Health::default(),
            update: Default::default(),
            audit: Mutex::default(),
            audit_waits: Arc::default(),
            let_in: Mutex::default(),
            audit_writing: tokio::sync::Mutex::default(),
            plugins: crate::plugins::Desk::new(guard.clone()),
            bots: crate::bot::Desk::new(guard),
            proxies,
            changing_proxies: Default::default(),
            bucket_troubles: Default::default(),
            again: Arc::default(),
            renewing: tokio::sync::Mutex::default(),
            repeating: Mutex::default(),
            name_on_phone,
            engine,
            lines: RwLock::default(),
            notices: broadcast::channel(4096).0,
            me: me.clone(),
        });
        struct Known {
            id: String,
            session: i32,
            linked: bool,
            stopped: bool,
            ban: Option<(i64, String)>,
        }
        let known: Vec<Known> = core
            .store
            .read(|c| {
                c.prepare(
                    "SELECT id, session, jid IS NOT NULL, id IN (SELECT device_id FROM stopped),
                    restricted_until, restricted_reason FROM devices",
                )?
                .query_map([], |r| {
                    let until: Option<i64> = r.get(4)?;
                    let why: Option<String> = r.get(5)?;
                    let ban = until
                        .filter(|at| *at > now())
                        .zip(why.and_then(|why| why.strip_prefix("temporary ban: ").map(str::to_owned)));
                    Ok(Known { id: r.get(0)?, session: r.get(1)?, linked: r.get(2)?, stopped: r.get(3)?, ban })
                })?
                .collect()
            })
            .await?;
        // Calls of this process ended with it.
        let sql = "UPDATE calls SET ended_at = ?1, reason = 'gateway_stopped',
            state = iif(answered_at IS NULL, 'unanswered', 'ended') WHERE direction = 'outgoing' AND ended_at IS NULL";
        core.store.write(|c| c.execute(sql, [now()])).await?;
        let paired =
            if known.iter().any(|d| !d.linked) { core.engine.paired_sessions().await? } else { Default::default() };
        core.mirror.as_ref().map_or(Ok(()), crate::mirror::run)?;
        crate::renew::before_connect(&core.store.folder)?;
        let mut linked = Vec::new();
        for Known { id, session, linked: is_linked, stopped, ban } in known {
            let line = core.add_line(&id, session, stopped);
            line.pairing.store(!is_linked && paired.contains(&session), Ordering::Relaxed);
            if let Some((until, reason)) = ban
                && (is_linked || paired.contains(&session))
            {
                core.wait_out_ban(&id, &line, until, &reason);
            }
            match (is_linked || paired.contains(&session), stopped) {
                (true, false) => linked.push((id, line)),
                (true, true) => tracing::info!(device = id, "stays stopped, as somebody wished"),
                _ => {}
            }
        }
        // Before the first number is online, so that a plugin hears what waited for it.
        core.background(core.me.clone(), crate::plugins::run);
        core.open_all(linked).await;
        guard::lasting(core.clone(), webhook::deliver);
        guard::lasting(core.clone(), crate::chatwoot::serve);
        if let Some(bucket) = &core.media.bucket {
            core.background(Arc::downgrade(bucket), crate::bucket::run);
        }
        core.background(core.me.clone(), crate::schedule::run_clock);
        core.background(core.me.clone(), crate::bot::run);
        core.background(core.me.clone(), crate::own_bucket::run);
        core.background(core.me.clone(), crate::live::run);
        core.background(core.me.clone(), crate::keep::run);
        core.background(core.me.clone(), crate::access::run);
        core.background(core.me.clone(), crate::audit::run);
        core.background(core.me.clone(), crate::condition::run);
        if core.settings.guests > 0 {
            core.background(core.me.clone(), crate::guests::clean);
        }
        if core.settings.releases.is_some() {
            core.background(core.me.clone(), crate::update::run);
        }
        if core.settings.alone != crate::update::Alone::No && crate::renew::is_possible(&core) {
            core.background(core.me.clone(), crate::renew::alone);
        }
        Ok(core)
    }

    pub(crate) fn arc(&self) -> Arc<Core> {
        self.me.upgrade().expect("Core is only used through its Arc")
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Arc<Notice>> {
        self.notices.subscribe()
    }

    pub(crate) fn tell(&self, event: &'static str, device: &str, ids: Vec<String>, data: Value) {
        let _ = self.notices.send(Arc::new(Notice { event, device_id: device.into(), ids, data }));
    }

    pub(crate) fn engine(&self) -> &dyn Engine {
        &*self.engine
    }

    pub(crate) fn add_line(&self, id: &str, session: i32, stopped: bool) -> Arc<Line> {
        let line = Arc::new(Line {
            session: session.into(),
            pairing: AtomicBool::new(false),
            changing: Default::default(),
            link: tokio::sync::Mutex::new(None),
            opened_with: Mutex::default(),
            online: AtomicBool::new(false),
            stopped: AtomicBool::new(stopped),
            interrupted: tokio::sync::watch::Sender::new(()),
            away: Mutex::default(),
            qr: Mutex::new(None),
            talk: Mutex::default(),
            passkey: Mutex::new(NO_PASSKEY),
            turn: AtomicU64::new(0),
            wake: Notify::new(),
            counts: Counts::default(),
            heard: AtomicI64::new(0),
            shown: AtomicI64::new(0),
            revived: AtomicI64::new(0),
            follow_up_at: AtomicI64::new(0),
            faults: Mutex::default(),
            test: Mutex::default(),
            testing: Arc::default(),
            fetching: tokio::sync::Mutex::default(),
            new_chats: Mutex::default(),
            groups: Default::default(),
            labels: Default::default(),
            pictures_due: Mutex::default(),
            names_asked: Mutex::default(),
            typers: AtomicUsize::new(0),
            typing: Mutex::default(),
        });
        self.lines.write().insert(id.into(), line.clone());
        self.background((self.me.clone(), id.to_owned(), Arc::downgrade(&line)), run_queue);
        line
    }

    pub(crate) fn line_ids(&self) -> Vec<String> {
        self.lines.read().keys().cloned().collect()
    }

    pub(crate) fn line(&self, id: &str) -> Result<Arc<Line>, ApiError> {
        self.lines.read().get(id).cloned().ok_or_else(|| {
            ApiError::new(
                404,
                "DEVICE_NOT_FOUND",
                format!("There is no device \"{id}\". Create it with POST /devices."),
            )
        })
    }

    pub(crate) async fn change<'a>(
        &self,
        id: &str,
        line: &'a Line,
    ) -> Result<tokio::sync::MutexGuard<'a, ()>, ApiError> {
        let lock = line.changing.lock().await;
        self.running()?;
        if !std::ptr::eq(&*self.line(id)?, line) {
            return Err(ApiError::new(409, "DEVICE_CHANGED", "This device was replaced. Read its state again."));
        }
        Ok(lock)
    }

    /// The device a request means: the named one, or the only one there is.
    pub fn pick_device(&self, named: Option<&str>) -> Result<String, ApiError> {
        if let Some(id) = named {
            return self.line(id).map(|_| id.to_owned());
        }
        let lines = self.lines.read();
        match (lines.len(), lines.keys().next()) {
            (1, Some(only)) if crate::cluster::others() == 0 => Ok(only.clone()),
            (0, _) if crate::cluster::others() == 0 => {
                Err(ApiError::new(404, "DEVICE_NOT_FOUND", "No device yet. Create one with POST /devices."))
            }
            _ => Err(ApiError::new(400, "DEVICE_ID_REQUIRED", "Name the device in the X-Device-Id header.")),
        }
    }

    /// The same for one caller. A key that may use a single device means that one.
    pub fn device_for(&self, caller: &crate::ops::Caller, named: Option<&str>) -> Result<String, ApiError> {
        let only = || match caller.devices.as_slice() {
            [only] if !only.ends_with('*') => Some(only.as_str()),
            _ => None,
        };
        let device = self.pick_device(named.or_else(only))?;
        caller.may_use(&device).map(|()| device)
    }

    /// The devices a caller is limited to, by name. Nothing for a caller without such a limit.
    pub fn limits_of(&self, caller: &crate::ops::Caller) -> Vec<String> {
        if !caller.devices.iter().any(|d| d.ends_with('*')) {
            return caller.devices.clone();
        }
        // The pattern stays in the list, so that a key without any device yet is not taken for one without a limit.
        [caller.devices.clone(), self.devices_of(caller)].concat()
    }

    /// Every device this caller may use.
    pub fn devices_of(&self, caller: &crate::ops::Caller) -> Vec<String> {
        let mut all: Vec<String> = self.lines.read().keys().cloned().collect();
        all.retain(|d| caller.may_use(d).is_ok());
        all.sort();
        all
    }

    pub fn is_online(&self, id: &str) -> bool {
        self.line(id).is_ok_and(|l| l.online.load(Ordering::Relaxed))
    }

    pub(crate) async fn online_link(&self, device: &str) -> Result<Arc<dyn Link>, ApiError> {
        let line = self.line(device)?;
        let link = line.link.lock().await.clone().filter(|_| line.online.load(Ordering::Relaxed));
        link.ok_or_else(|| self.not_ready(device))
    }

    /// Asks WhatsApp one thing and gives its answer the promised shape.
    pub async fn act<A: Act>(&self, device: &str, input: A) -> Result<A::Output, ApiError> {
        let link = self.online_link(device).await?;
        let mut action = input.action();
        for media in action.media() {
            self.media.fill(media).await?;
        }
        let name = action.name();
        let shows = match &action {
            Action::ProfilePresence(p) => Some(matches!(p.presence, Presence::Online)),
            _ => None,
        };
        let typing = match &action {
            Action::ChatTyping(t) if t.seconds.is_some_and(|s| s > crate::typing::LONGEST) => {
                let text = format!("seconds: at most {}.", crate::typing::LONGEST);
                return Err(ApiError::new(400, "VALIDATION_ERROR", text));
            }
            Action::ChatTyping(t) => Some(t.clone()),
            _ => None,
        };
        let block = match &action {
            Action::ContactBlock(b) => Some((b.contact.0.clone(), true)),
            Action::ContactUnblock(b) => Some((b.contact.0.clone(), false)),
            _ => None,
        };
        let echo = people::echo(&action);
        // Whoever looks a number up has somebody waiting for the answer. A group with a thousand people may take longer.
        let looks_up = matches!(
            action,
            Action::ContactCheck(_) | Action::ContactInfo(_) | Action::ContactPicture(_) | Action::BusinessGet(_)
        );
        let patience = if looks_up { (self.settings.answer_within / 2).max(1).unsigned_abs() } else { 60 };
        let asked = match &action {
            Action::GroupAdd(a) => a.participants.clone(),
            Action::GroupCreate(a) => a.participants.clone(),
            Action::CommunityAdd(a) => a.participants.clone(),
            _ => Vec::new(),
        };
        let whose = match &action {
            Action::ContactPicture(a) => Some(a.contact.0.clone()),
            Action::GroupPicture(a) => Some(a.group.0.clone()),
            _ => None,
        };
        let about = match &action {
            Action::ProfileSetAbout(a) => Some(a.about.clone()),
            _ => None,
        };
        let answer = match action {
            Action::GroupGet(a) => self.one_group(device, &link, a).await,
            Action::GroupCreate(a) => self.new_group(device, &link, a).await,
            action => crate::groups::ask(&link, action, patience).await,
        };
        let about_groups = name.starts_with("groups.") || name.starts_with("communities.");
        if (about_groups && name != "groups.get") || name == "chats.disappearing" {
            self.line(device)?.groups.forget();
        }
        let mut answer = answer?;
        if about_groups && name != "groups.preview" {
            self.know_groups(device, &mut answer).await?;
        }
        match name {
            "labels.list" => {
                for chat in
                    answer.as_array_mut().into_iter().flatten().flat_map(|l| l["chats"].as_array_mut()).flatten()
                {
                    *chat = self.known_as(device, chat.as_str().unwrap_or_default().to_owned())?.into();
                }
                let all = <Vec<_> as serde::Deserialize>::deserialize(&answer).map_err(anyhow::Error::from)?;
                self.line(device)?.labels.lock().learn(all);
            }
            _ if name.starts_with("labels.") => self.line(device)?.labels.lock().stale(),
            _ => {}
        }
        if let Some(whose) = whose {
            self.keep_picture(device, &whose, &answer).await?;
        }
        if let Some(about) = about {
            self.keep_about(device, about).await?;
        }
        if matches!(name, "profile.set_picture" | "profile.remove_picture")
            && let Some(own) = self.device(device).await?.jid
        {
            self.picture_changed(device, &own, name == "profile.remove_picture").await?;
        }
        if !asked.is_empty() {
            self.count_strangers(device, asked, &answer).await?;
        }
        if let Some(echo) = echo {
            self.apply_echo(device, echo).await?;
        }
        if let Some(show_online) = shows {
            self.change_device(device, move |core, id, _| async move {
                if !core.online_link(&id).await.is_ok_and(|active| Arc::ptr_eq(&link, &active)) {
                    return Ok(());
                }
                let own = core.device_settings(&id)?;
                if own.show_online != show_online {
                    core.keep_settings(&id, &DeviceSettings { show_online, ..own }, false).await?;
                }
                Ok(())
            })
            .await?;
        }
        if let Some(typing) = typing {
            self.keep_typing(device, typing);
        }
        if let Some((contact, on)) = block {
            self.note_block(device, contact, on).await?;
        }
        if name == "contacts.blocked" {
            self.note_blocked(device, serde_json::from_value(answer.clone()).map_err(anyhow::Error::from)?).await?;
        }
        if name == "devices.new_chat_limit" {
            self.heard_limit(device, serde_json::from_value(answer.clone()).map_err(anyhow::Error::from)?).await?;
        }
        // A group that was made with a timer, or that had one before this number came in.
        if let (Some(group), Some(seconds)) =
            (answer["id"].as_str(), answer["settings"]["disappearing_seconds"].as_u64())
            && group.ends_with("@g.us")
        {
            self.apply_echo(device, Echo::Timer(group.to_owned(), seconds.try_into().unwrap_or_default())).await?;
        }
        serde_json::from_value(answer).map_err(|e| anyhow::Error::from(e).context(name).into())
    }

    /// WhatsApp's own word about new chats counts more than what a refused message made us think.
    async fn heard_limit(&self, device: &str, limit: NewChatLimit) -> Result<()> {
        *self.line(device).map_err(|e| anyhow::anyhow!(e.message))?.new_chats.lock() = (now(), Some(limit.clone()));
        let row = device.to_owned();
        let sql = "SELECT restricted_until, restricted_reason FROM devices WHERE id = ?1";
        let (until, why): (Option<i64>, Option<String>) =
            self.store.read(move |c| c.query_row(sql, [row], |r| Ok((r.get(0)?, r.get(1)?)))).await?;
        let known = until.filter(|at| *at > now());
        let banned = known.is_some() && why.as_deref().is_some_and(|w| w.starts_with("temporary ban"));
        match limit.held_back_until.filter(|_| limit.held_back) {
            _ if banned => Ok(()),
            Some(at) if known != Some(at) => {
                self.restrict(device, Some(at), limit.held_back_reason.or(Some("REACHOUT_TIMELOCK".into()))).await
            }
            // Right after a refusal the refusal counts, or a blast would run into one after the other.
            None if !limit.held_back
                && known.is_some_and(|at| why.as_deref() != Some("463") || at - now() < PROBE_AFTER - 600) =>
            {
                self.restrict(device, None, None).await
            }
            _ => Ok(()),
        }
    }

    /// Asks again when the last answer is an hour old, as WhatsApp Web does, and never waits long for it.
    pub(crate) async fn known_limit(&self, device: &str, line: &Line) -> Option<NewChatLimit> {
        let asked = line.new_chats.lock().0;
        if self.is_online(device) && now() - asked > 3600 {
            line.new_chats.lock().0 = now();
            let _ = timeout(Duration::from_secs(2), self.act(device, DeviceNewChatLimit {})).await;
        }
        line.new_chats.lock().1.clone()
    }

    fn running(&self) -> Result<(), ApiError> {
        if *self.closing.borrow() {
            return Err(ApiError::new(503, "SHUTTING_DOWN", "The gateway is stopping. Try again after it starts."));
        }
        Ok(())
    }

    /// Subscribe before checking so shutdown cannot miss the last request writing to disk.
    pub(crate) fn active_request(&self) -> Result<tokio::sync::watch::Receiver<bool>, ApiError> {
        let request = self.closing.subscribe();
        self.running()?;
        Ok(request)
    }

    /// The queues and clocks belong to one running gateway, even if another starts on the same store.
    fn background<S, F>(&self, state: S, run: impl Fn(S) -> F + Send + 'static)
    where
        S: Clone + Send + 'static,
        F: Future<Output = ()> + Send + 'static,
    {
        guard::lasting((self.closing.subscribe(), state), move |(mut closing, state)| {
            let work = run(state);
            async move {
                tokio::select! {
                    biased;
                    _ = closing.wait_for(|end| *end) => {}
                    () = work => {}
                }
            }
        });
    }

    /// Ends every connection to WhatsApp for good, before the last copy for the server that takes over.
    pub async fn hang_up(&self) -> bool {
        self.closing.send_replace(true);
        let lines: Vec<Arc<Line>> = self.lines.read().values().cloned().collect();
        let end = lines.iter().map(|line| async move {
            let _change = line.changing.lock().await;
            line.stopped.store(true, Ordering::Relaxed);
            line.turn.fetch_add(1, Ordering::Relaxed);
            line.offline();
            let link = line.link.lock().await.take();
            let saved = match link {
                Some(link) => link.shutdown().await,
                None => true,
            };
            if self.engine.released(line.session.load(Ordering::Relaxed)).await.is_err() {
                tracing::error!("A previous connection still owns the device store at shutdown");
                return false;
            }
            saved
        });
        let saved = futures_util::future::join_all(end).await.into_iter().all(|saved| saved);
        // Requests, deliveries and any writes left by a disconnected caller must finish before the copy.
        self.closing.closed().await;
        let audited = self.flush_audit().await.is_ok();
        if !audited {
            tracing::error!("The final activity log could not be saved");
        }
        // Even a caller that went away may have left a transaction in the writer.
        if self.store.write(|_| Ok(())).await.is_err() {
            tracing::error!("The database did not finish pending writes at shutdown");
            return false;
        }
        audited && saved
    }

    /// Nothing happens to a device that is connected or stopped.
    pub(crate) async fn connect(&self, id: &str, line: &Arc<Line>) -> Result<(), ApiError> {
        let _change = self.change(id, line).await?;
        self.open_line(id, line).await
    }

    pub(crate) async fn open_line(&self, id: &str, line: &Arc<Line>) -> Result<(), ApiError> {
        let mut link = line.link.lock().await;
        if link.is_none() && !line.stopped.load(Ordering::Relaxed) && !line.away.lock().is_banned() {
            line.away.lock().trying();
            let turn = line.turn.fetch_add(1, Ordering::Relaxed) + 1;
            let session = line.session.load(Ordering::Relaxed);
            let ear = Ear { core: self.me.clone(), line: Arc::downgrade(line), turn, session };
            let proxy = self.proxy(id)?;
            *line.opened_with.lock() = proxy.as_ref().map(crate::pool::id_of);
            if let Some(account) = self.cloud_account(id)? {
                *link = Some(crate::cloud::open(self.store.clone(), &account, proxy.as_ref(), Arc::new(ear))?);
                return Ok(());
            }
            if let Some((wish, _)) = self.relay_of(id)? {
                *link = Some(crate::relay::open(self.me.clone(), id, wish, Arc::new(ear)));
                return Ok(());
            }
            let settings = self.device_settings(id)?;
            let name = settings.name_on_phone.unwrap_or_else(|| self.name_on_phone.clone());
            let (history_days, history_mb) = (settings.history_days, settings.history_mb);
            let shown = Shown { name, icon: settings.icon_on_phone, history_days, history_mb };
            *link = Some(self.engine.open(id, session, proxy.as_ref(), &shown, Arc::new(ear)).await?);
        }
        Ok(())
    }

    fn set_way(&self, id: &str) -> Result<Option<String>, ApiError> {
        let sql = "SELECT unseal(proxy) FROM devices WHERE id = ?1";
        Ok(self.store.read_now(|c| c.prepare_cached(sql)?.query_row([id], |r| r.get(0)))?)
    }

    /// Whether somebody said that this device uses no proxy at all.
    pub(crate) fn goes_directly(&self, id: &str) -> Result<bool, ApiError> {
        Ok(self.set_way(id)?.is_some_and(|way| way == crate::pool::DIRECT))
    }

    /// The proxy set for this device alone.
    pub(crate) fn own_proxy(&self, id: &str) -> Result<Option<Proxy>, ApiError> {
        self.set_way(id)?.filter(|way| way != crate::pool::DIRECT).as_deref().map(Proxy::parse).transpose()
    }

    /// The proxy a device goes through.
    pub(crate) fn proxy(&self, id: &str) -> Result<Option<Proxy>, ApiError> {
        match self.set_way(id)?.as_deref() {
            Some(crate::pool::DIRECT) => Ok(None),
            Some(own) => Proxy::parse(own).map(Some),
            None => self.shared_proxy(id),
        }
    }

    pub(crate) async fn reach(&self, proxy: Option<&Proxy>) -> Reach {
        self.engine.reach(proxy).await
    }

    pub(crate) async fn set_proxy(&self, id: &str, proxy: Option<&str>) -> Result<bool, ApiError> {
        let address = match proxy.map(str::trim).filter(|p| !p.is_empty()) {
            Some(crate::pool::DIRECT) => Some(crate::pool::DIRECT.to_owned()),
            Some(given) => Some(Proxy::parse(given)?.whole().to_owned()),
            None => None,
        };
        self.change_device(id, |core, id, line| async move {
            let row = id.clone();
            let sql = "UPDATE devices SET proxy = seal(?2) WHERE id = ?1 AND unseal(proxy) IS NOT ?2";
            let changed = core.store.write(move |c| c.execute(sql, params![row, address])).await? > 0;
            let open = line.link.lock().await.is_some();
            if changed {
                core.space_on_proxies();
                if open {
                    core.reopen(&id, &line, "proxy").await?;
                }
            }
            Ok(changed && open)
        })
        .await
    }

    /// Once the writer has a request it may commit even if the caller disconnects.
    /// Finish the corresponding change in memory as well.
    pub(crate) async fn finish<T: Send + 'static>(
        &self,
        work: impl Future<Output = Result<T, ApiError>> + Send + 'static,
    ) -> Result<T, ApiError> {
        let request = self.active_request()?;
        tokio::spawn(async move {
            let _active = request;
            work.await
        })
        .await
        .map_err(anyhow::Error::from)?
    }

    pub(crate) async fn change_device<T, F>(
        &self,
        id: &str,
        work: impl FnOnce(Arc<Core>, String, Arc<Line>) -> F + Send + 'static,
    ) -> Result<T, ApiError>
    where
        T: Send + 'static,
        F: Future<Output = Result<T, ApiError>> + Send,
    {
        let (core, id, line) = (self.arc(), id.to_owned(), self.line(id)?);
        self.finish(async move {
            let _change = core.change(&id, &line).await?;
            work(core.clone(), id, line.clone()).await
        })
        .await
    }

    /// Closes the connection and opens a new one. It starts a device that was stopped.
    pub async fn reconnect(&self, id: &str) -> Result<(), ApiError> {
        self.change_device(id, |core, id, line| async move {
            core.allow(&id, &line).await?;
            core.reopen(&id, &line, "reconnect").await
        })
        .await
    }

    pub async fn reconnect_for(&self, id: &str, reason: &str) -> Result<(), ApiError> {
        let reason = reason.to_owned();
        self.change_device(id, |core, id, line| async move { core.reopen(&id, &line, &reason).await }).await
    }

    pub(crate) async fn reopen(&self, id: &str, line: &Arc<Line>, reason: &str) -> Result<(), ApiError> {
        if line.stopped.load(Ordering::Relaxed) {
            return Ok(());
        }
        self.close(id, line, reason, true).await?;
        self.open_line(id, line).await
    }

    /// The connection, when linking waits for this step.
    async fn linking(&self, id: &str, status: &str) -> Result<Arc<dyn Link>, ApiError> {
        let line = self.line(id)?;
        let link = line.link.lock().await.clone().filter(|_| line.passkey().status == status);
        link.ok_or_else(no_step)
    }

    pub(crate) async fn answer_passkey(&self, id: &str, answer: Vec<u8>, credential: Vec<u8>) -> Result<(), ApiError> {
        let link = self.linking(id, "awaiting_response").await?;
        let refused = |e| ApiError::new(409, "PASSKEY_REFUSED", format!("WhatsApp did not take the passkey: {e}"));
        link.answer_passkey(answer, credential).await.map_err(refused)
    }

    pub(crate) async fn confirm_passkey(&self, id: &str) -> Result<(), ApiError> {
        let link = self.linking(id, "awaiting_confirmation").await?;
        let line = self.line(id)?;
        // WhatsApp hears one confirmation per try, so the step is over from here on, whatever comes of it.
        if std::mem::replace(&mut *line.passkey.lock(), NO_PASSKEY).status != "awaiting_confirmation" {
            return Err(no_step());
        }
        let turn = line.turn.load(Ordering::Relaxed);
        let (core, device, own) = (self.arc(), id.to_owned(), line.clone());
        tokio::spawn(async move {
            tokio::time::sleep(core.code_wait() * 3).await;
            if own.passkey().status == "none" && own.passkey().error.is_none() {
                let why = "WhatsApp took the passkey, but the link did not follow.";
                if let Err(e) = core.passkey_over(&device, &own, turn, why).await {
                    tracing::warn!(device, error = e.message, "could not end the passkey step");
                }
            }
        });
        let silent = |_| Err(anyhow::anyhow!("no answer in time"));
        let Err(e) = timeout(self.code_wait(), link.confirm_passkey()).await.unwrap_or_else(silent) else {
            return Ok(());
        };
        let why = format!("WhatsApp did not take the code: {e}.");
        self.passkey_over(id, &line, turn, &why).await?;
        Err(ApiError::new(409, "PASSKEY_REFUSED", format!("{why} {NEW_CODE}")))
    }

    /// A confirmation that brought no link. The next request for a code begins with a new connection.
    async fn passkey_over(&self, id: &str, line: &Line, turn: u64, why: &str) -> Result<(), ApiError> {
        let _change = self.change(id, line).await?;
        if line.turn.load(Ordering::Relaxed) != turn || self.is_linked(id)? {
            return Ok(());
        }
        self.close(id, line, "passkey", false).await?;
        Ok(self.passkey_failed(id, line, why).await?)
    }

    async fn passkey_failed(&self, id: &str, line: &Line, why: &str) -> Result<()> {
        let error = format!("{why} {NEW_CODE}");
        let data = json!({ "status": "none", "code": null, "error": error });
        *line.passkey.lock() = PasskeyStep { error: Some(error), ..NO_PASSKEY };
        self.device_event(id, "device.passkey", data).await
    }

    /// The connection that waited for a phone is gone, and its code and its passkey step with it.
    pub(crate) async fn linking_over(&self, id: &str, line: &Line, why: &str) -> Result<()> {
        *line.qr.lock() = None;
        if line.passkey().status == "none" {
            return Ok(());
        }
        self.passkey_failed(id, line, why).await
    }

    /// The engine and the device list use separate databases. Undo an allocation if the second write fails.
    pub(crate) async fn keep_session(&self, session: i32, saved: Result<usize>) -> Result<()> {
        if matches!(saved, Ok(1)) {
            return Ok(());
        }
        if let Err(e) = self.engine.remove(session).await {
            tracing::warn!(error = %e, "could not discard an unused session");
        }
        saved?;
        anyhow::bail!("the device was not saved")
    }

    pub async fn add_device(&self, new: NewDevice) -> Result<Device, ApiError> {
        let core = self.arc();
        self.finish(async move { core.create_device(new).await }).await
    }

    async fn create_device(&self, new: NewDevice) -> Result<Device, ApiError> {
        let id = new.id.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
        let id = id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        check_device_id(&id)?;
        if self.line(&id).is_ok() {
            return Err(ApiError::new(409, "DEVICE_ALREADY_EXISTS", format!("device {id} already exists")));
        }
        if let Some(webhook) = &new.webhook {
            webhook::check(webhook)?;
            self.settings.guard().allows(&webhook.url).await?;
        }
        let proxy = new.proxy.as_deref().filter(|p| !p.trim().is_empty()).map(Proxy::parse).transpose()?;
        let proxy = proxy.map(|p| p.whole().to_owned());
        let session = self.engine.create().await?;
        let row = id.clone();
        let saved = self
            .store
            .write(move |c| {
                c.execute(
                    "INSERT INTO devices (id, session, proxy, created_at) VALUES (?1, ?2, seal(?3), ?4)",
                    params![row, session, proxy, now()],
                )
            })
            .await;
        if let Err(e) = self.keep_session(session, saved).await {
            if self.is_linked(&id).is_ok() {
                return Err(ApiError::new(409, "DEVICE_ALREADY_EXISTS", format!("device {id} already exists")));
            }
            return Err(e.into());
        }
        self.add_line(&id, session, false);
        if let Some(webhook) = new.webhook {
            self.save_webhook(webhook::own(&id), Some(id.clone()), webhook).await?;
        }
        self.device_event(&id, "device.created", json!({})).await?;
        crate::cluster::whole::numbers_changed().await;
        self.device(&id).await
    }

    pub async fn devices(&self) -> Result<Vec<Device>, ApiError> {
        let rows: Vec<Device> = self.store.read_now(|c| {
            c.prepare_cached(
                "SELECT id, jid, name, restricted_until, restricted_reason, created_at,
                        (SELECT count(*) FROM messages m INDEXED BY messages_queue
                            WHERE m.device_id = d.id AND m.from_me = 1 AND m.state IN (0, 1)),
                        business, (SELECT lid FROM people p WHERE p.device_id = d.id AND p.id = d.jid),
                        (SELECT nullif(about, '') FROM abouts a WHERE a.device_id = d.id),
                        (SELECT url FROM pictures p WHERE p.device_id = d.id AND p.id = d.jid AND p.until > unixepoch()),
                        d.settings ->> 'tags',
                        EXISTS (SELECT 1 FROM cloud_accounts a WHERE a.device_id = d.id),
                        EXISTS (SELECT 1 FROM relays r WHERE r.device_id = d.id),
                        iif(d.jid IS NULL, (SELECT max(at) FROM events e WHERE e.device_id = d.id
                            AND e.event GLOB 'device.*' AND e.event = 'device.logged_out'), NULL)
                     FROM devices d ORDER BY created_at, id",
            )?
            .query_map([], |r| {
                Ok(Device {
                    id: r.get(0)?,
                    jid: r.get(1)?,
                    name: r.get(2)?,
                    state: "disconnected",
                    restricted_until: r.get(3)?,
                    restricted_reason: r.get(4)?,
                    created_at: r.get(5)?,
                    waiting: r.get(6)?,
                    is_business: r.get(7)?,
                    connection: match (r.get(12)?, r.get(13)?) {
                        (true, _) => "cloud",
                        (_, true) => "relay",
                        _ => "phone",
                    },
                    lid: r.get(8)?,
                    logged_out_at: r.get(14)?,
                    about: r.get(9)?,
                    picture_url: r.get(10)?,
                    tags: r
                        .get::<_, Option<String>>(11)?
                        .and_then(|list| serde_json::from_str(&list).ok())
                        .unwrap_or_default(),
                })
            })?
            .collect()
        })?;
        Ok(rows
            .into_iter()
            .map(|mut d| {
                if self.is_online(&d.id) {
                    d.state = "logged_in";
                } else if d.jid.is_some() && self.line(&d.id).is_ok_and(|l| l.stopped.load(Ordering::Relaxed)) {
                    d.state = "stopped";
                } else if self.line(&d.id).is_ok_and(|l| l.qr.lock().is_some()) {
                    d.state = "connecting";
                }
                if d.restricted_until.is_some_and(|t| t <= now()) {
                    (d.restricted_until, d.restricted_reason) = (None, None);
                }
                d
            })
            .collect())
    }

    pub async fn device(&self, id: &str) -> Result<Device, ApiError> {
        self.line(id)?;
        let found = self.devices().await?.into_iter().find(|d| d.id == id);
        found.ok_or_else(|| ApiError::new(404, "DEVICE_NOT_FOUND", format!("There is no device \"{id}\".")))
    }

    pub(crate) fn is_linked(&self, id: &str) -> Result<bool> {
        let sql = "SELECT jid IS NOT NULL FROM devices WHERE id = ?1";
        self.store.read_now(|c| c.query_row(sql, [id], |r| r.get(0)))
    }

    fn code_wait(&self) -> Duration {
        self.settings.link_wait.unwrap_or(Duration::from_secs(20))
    }

    pub async fn login(&self, id: &str) -> Result<Login, ApiError> {
        let line = self.line(id)?;
        if line.stopped.load(Ordering::Relaxed) {
            return Err(self.not_ready(id));
        }
        // A link that works is left alone, also while its connection is away for a moment.
        if self.is_linked(id)? {
            return Ok(Login::AlreadyLinked);
        }
        // What ended an earlier connection does not explain why this one stays silent.
        let closed = line.link.try_lock().is_ok_and(|link| link.is_none());
        let before = line.away.lock().why.clone().filter(|_| closed);
        if let Ok(done) = timeout(self.code_wait(), self.next_code(id, &line)).await {
            return done;
        }
        let why = line.away.lock().why.clone().filter(|why| Some(why) != before.as_ref());
        let why = match why {
            Some(why) => why,
            None => self.silence(id).await,
        };
        Err(ApiError::new(409, "DEVICE_NOT_READY", why))
    }

    /// Why WhatsApp says nothing, as far as this server can see.
    async fn silence(&self, id: &str) -> String {
        let proxy = self.proxy(id).ok().flatten();
        let reach = timeout(Duration::from_secs(8), self.reach(proxy.as_ref())).await;
        let why = match reach {
            Ok(reach) if reach.reachable => return "WhatsApp can be reached and gave no code. Try again.".into(),
            Ok(reach) => reach.error.map(|e| format!(": {e}")).unwrap_or_default(),
            Err(_) => String::new(),
        };
        let todo = match proxy {
            Some(_) => "Look at the proxy of this device.",
            None => "Look at the internet connection of this server and a firewall for port 443.",
        };
        format!("WhatsApp cannot be reached{why}. {todo}")
    }

    /// Waits for a code, for the end of linking, or for the reason why neither comes.
    async fn next_code(&self, id: &str, line: &Arc<Line>) -> Result<Login, ApiError> {
        let mut notices = self.subscribe();
        self.connect(id, line).await?;
        loop {
            if line.online.load(Ordering::Relaxed) {
                return Ok(Login::AlreadyLinked);
            }
            if let Some(qr) = line.qr.lock().clone().filter(|q| q.expires_at > now()) {
                return Ok(Login::Scan(qr));
            }
            if line.stopped.load(Ordering::Relaxed) {
                return Err(self.not_ready(id));
            }
            if let Some(why) = self.no_code(line).await {
                return Err(ApiError::new(409, "DEVICE_NOT_READY", why));
            }
            // The same refusal is told once, so it also looks without news.
            let news = timeout(Duration::from_millis(250), notices.recv()).await;
            let Ok(Ok(news)) = news else { continue };
            match news.event {
                "device.qr_expired" if news.device_id == id => self.connect(id, line).await?,
                "device.link_failed" if news.device_id == id => {
                    let words = |name: &str| news.data[name].as_str().unwrap_or_default().to_owned();
                    let why = format!("{} {}", words("message"), words("todo"));
                    return Err(ApiError::new(409, "DEVICE_NOT_READY", why.trim()));
                }
                _ => {}
            }
        }
    }

    /// Why no code can come any more.
    async fn no_code(&self, line: &Line) -> Option<String> {
        let open = line.link.lock().await.is_some();
        line.away.lock().no_code(open)
    }

    pub async fn pair_code(&self, id: &str, phone: &str) -> Result<String, ApiError> {
        let phone = address(phone)?.split('@').next().unwrap_or_default().to_owned();
        if let Login::AlreadyLinked = self.login(id).await? {
            return Err(ApiError::new(409, "ALREADY_LOGGED_IN", "This device is already linked."));
        }
        let line = self.line(id)?;
        let link = line.link.lock().await.clone();
        let link = link.ok_or_else(|| ApiError::new(409, "DEVICE_NOT_READY", "The device is not connected."))?;
        let refused = match timeout(self.code_wait() * 2, link.pair_code(&phone)).await {
            Ok(Ok(code)) => return Ok(code),
            Ok(Err(e)) => ApiError::new(409, "PAIR_CODE_REFUSED", format!("WhatsApp gave no code: {e}")),
            Err(_) => ApiError::new(504, "WA_NO_ANSWER", "WhatsApp did not answer in time. Try again."),
        };
        Err(self.no_code(&line).await.map_or(refused, |why| ApiError::new(409, "DEVICE_NOT_READY", why)))
    }

    /// The code that waits to be scanned for this device.
    pub(crate) fn waiting_qr(&self, id: &str) -> Option<Qr> {
        self.lines.read().get(id)?.qr.lock().clone().filter(|q| q.expires_at > now())
    }

    pub fn qr_by_token(&self, token: &str) -> Option<Qr> {
        let lines = self.lines.read();
        lines.values().find_map(|l| l.qr.lock().clone().filter(|q| q.token == token && q.expires_at > now()))
    }

    /// Says goodbye. Whether the number was linked, and whether the phone still lists it because WhatsApp did not
    /// confirm that.
    async fn unlink(&self, id: &str, line: &Line) -> Result<(bool, bool), ApiError> {
        let linked = self.is_linked(id)? || line.pairing.load(Ordering::Relaxed);
        let mut listed = linked;
        line.offline();
        line.turn.fetch_add(1, Ordering::Relaxed);
        let link = line.link.lock().await.take();
        if let Some(link) = link {
            if link.logout().await {
                listed = false;
            }
            link.stop().await;
        }
        // The next number is not the one that was banned.
        line.away.lock().forgive();
        self.linking_over(id, line, "Somebody logged this device out here.").await?;
        Ok((linked, listed))
    }

    /// Whether the phone still lists this device. Chats, settings and webhooks stay for the next link.
    pub async fn logout(&self, id: &str) -> Result<bool, ApiError> {
        self.change_device(id, |core, id, line| async move { core.logout_line(&id, &line).await }).await
    }

    async fn logout_line(&self, id: &str, line: &Line) -> Result<bool, ApiError> {
        let (linked, listed) = self.unlink(id, line).await?;
        self.forget_cloud(id).await?;
        self.forget_relay(id).await?;
        self.allow(id, line).await?;
        if linked {
            self.new_keys(id, line).await?;
            let message = "Somebody logged this device out here.";
            let data = json!({ "reason": "requested", "code": 401, "on_connect": false, "message": message });
            self.device_event(id, "device.logged_out", data).await?;
        }
        Ok(listed)
    }

    /// Like `logout`, it tells whether the phone still lists the device.
    /// `keep_link` says nothing to WhatsApp, so the phone goes on listing this device.
    pub async fn remove_device(&self, id: &str, keep_link: bool) -> Result<bool, ApiError> {
        self.change_device(id, move |core, id, line| async move { core.remove_line(&id, line, keep_link).await }).await
    }

    async fn remove_line(&self, id: &str, line: Arc<Line>, keep_link: bool) -> Result<bool, ApiError> {
        let listed = if keep_link {
            self.close(id, &line, "removed", false).await?;
            self.is_linked(id)?
        } else {
            let listed = self.unlink(id, &line).await?.1;
            self.forget_cloud(id).await?;
            listed
        };
        let row = id.to_owned();
        let files = self.store.write(move |c| {
            let files = crate::keep::files_of(c, &row)?;
            c.execute("DELETE FROM devices WHERE id = ?1", [row])?;
            webhook::resume_waiting(c)?;
            Ok(files)
        });
        let files = files.await?;
        self.lines.write().remove(id);
        self.space_on_proxies();
        self.arc().tell_removed(id);
        self.forget_webhooks_of(id);
        self.tell("device.removed", id, vec![], json!({}));
        self.engine.remove(line.session.load(Ordering::Relaxed)).await?;
        crate::cluster::whole::numbers_changed().await;
        // Looking for who else uses a file reads every message that has one, and nobody has to wait for that.
        let core = self.arc();
        tokio::spawn(async move {
            if let Err(e) = core.drop_files(files).await {
                tracing::warn!(error = %e.message, "could not remove the files of a removed number");
            }
        });
        Ok(listed)
    }

    async fn restrict(&self, device: &str, until: Option<i64>, reason: Option<String>) -> Result<()> {
        let (row, hooks) = (device.to_owned(), self.webhooks.clone());
        let until = reason.is_some().then(|| until.unwrap_or(now() + PROBE_AFTER));
        let payload =
            json!({ "is_active": reason.is_some(), "ends_at": until.map(webhook::rfc3339), "reason": reason });
        let body = payload.clone();
        let changed = self
            .store
            .write(move |c| {
                // A late answer about new chats cannot shorten a ban on the connection itself.
                let changed = c.execute(
                    "UPDATE devices SET restricted_until = ?2, restricted_reason = ?3 WHERE id = ?1 AND
                    (coalesce(?3, '') LIKE 'temporary ban:%' OR coalesce(restricted_until, 0) <= ?4
                    OR coalesce(restricted_reason, '') NOT LIKE 'temporary ban:%')",
                    params![row, until, reason, now()],
                )? > 0;
                if changed {
                    webhook::enqueue(c, &hooks, &row, "device.reachout_timelock", &body)?;
                }
                Ok(changed)
            })
            .await?;
        if !changed {
            return Ok(());
        }
        self.tell("device.reachout_timelock", device, vec![], payload);
        self.hooks_due.notify_one();
        Ok(())
    }

    pub(crate) async fn device_event(&self, device: &str, event: &'static str, payload: Value) -> Result<()> {
        let (row, hooks, body) = (device.to_owned(), self.webhooks.clone(), payload.clone());
        self.store.write(move |c| webhook::enqueue(c, &hooks, &row, event, &body)).await?;
        self.tell(event, device, vec![], payload);
        self.hooks_due.notify_one();
        Ok(())
    }

    async fn passing_event(&self, device: &str, event: &'static str, payload: Value) -> Result<()> {
        let (row, hooks) = (device.to_owned(), self.webhooks.clone());
        self.store.write(move |c| webhook::pass(c, &hooks, &row, event, &payload)).await?;
        self.hooks_due.notify_one();
        Ok(())
    }

    pub(crate) async fn handle(&self, device: &str, event: LinkEvent) -> Result<()> {
        let Ok(line) = self.line(device) else { return Ok(()) };
        if !matches!(event, LinkEvent::Offline { .. }) {
            line.heard.store(now(), Ordering::Relaxed);
        }
        if let LinkEvent::Ack { id, refused } = &event {
            let test = line.test.lock().take_if(|(sent, _)| sent == id);
            if let Some((_, reply)) = test {
                let _ = reply.send(refused.clone());
                return Ok(());
            }
            if refused.is_some() {
                // A repeated refusal from the linked number must not fail a message
                // already handed to the official API or a relay.
                let sql = "SELECT 1 FROM messages WHERE device_id = ?1 AND id = ?2 AND from_me = 1
                    AND state IN (0, 1) AND attempts > 0
                    AND CASE WHEN extras IS NULL THEN 1 WHEN json_valid(extras) THEN extras ->> '$.via' IS NULL ELSE 0 END";
                if !self.store.read_now(|c| c.prepare_cached(sql)?.exists(params![device, id]))? {
                    return Ok(());
                }
            }
        }
        if self.is_far_news(device, &event)? {
            return Ok(());
        }
        let owner = self.owner_of_news(device, &event)?;
        let device = owner.as_deref().unwrap_or(device);
        match event {
            LinkEvent::Broken => {
                let pause = {
                    let mut faults = line.faults.lock();
                    let again = now() - faults.0 < 3600;
                    *faults = (now(), if again { faults.1 + 1 } else { 0 });
                    Duration::from_secs(5 << faults.1.min(6))
                };
                let (core, device, turn) = (self.arc(), device.to_owned(), line.turn.load(Ordering::Relaxed));
                tokio::spawn(async move {
                    tokio::time::sleep(pause).await;
                    // Several parts can break at once, and one new connection cures them all.
                    let Ok(_change) = core.change(&device, &line).await else { return };
                    if line.turn.load(Ordering::Relaxed) == turn
                        && let Err(e) = core.reopen(&device, &line, "fault").await
                    {
                        tracing::warn!(device, error = e.message, "could not connect after a fault");
                    }
                });
            }
            LinkEvent::Qr { code, ttl } => {
                let token = uuid::Uuid::new_v4().to_string();
                let expires_at = now() + ttl.as_secs() as i64;
                let picture = format!("{}/statics/qrcode/{token}.png", self.settings.base_path);
                let data = json!({
                    "code": code, "picture": picture, "png": crate::http::data_url(&code)?, "expires_at": expires_at,
                });
                *line.qr.lock() = Some(Qr { code, token, expires_at });
                self.passing_event(device, "device.qr", data).await?;
                self.tell("device.qr", device, vec![], json!({ "expires_at": expires_at }));
            }
            LinkEvent::QrExpired => {
                line.away.lock().why = None;
                line.turn.fetch_add(1, Ordering::Relaxed);
                let link = line.link.lock().await.take();
                if let Some(link) = link {
                    link.stop().await;
                }
                self.linking_over(device, &line, "The time for linking ran out.").await?;
                self.passing_event(device, "device.qr_expired", json!({})).await?;
                self.tell("device.qr_expired", device, vec![], json!({}));
            }
            LinkEvent::Paired { business } => {
                // That code is used up.
                line.pairing.store(true, Ordering::Relaxed);
                *line.qr.lock() = None;
                line.away.lock().why =
                    Some("The phone took the code and is still linking. Ask again in a moment.".into());
                let row = device.to_owned();
                let sql = "UPDATE devices SET business = ?2 WHERE id = ?1";
                self.store.write(move |c| c.execute(sql, params![row, business])).await?;
            }
            LinkEvent::LinkFailed { reason, message, todo } => {
                let data = json!({ "reason": reason, "message": message, "todo": todo });
                self.could_not_link(device, data).await?;
            }
            LinkEvent::Online { jid, name } => {
                let row = device.to_owned();
                let sql = "SELECT jid FROM device_numbers WHERE device_id = ?1 AND jid <> ?2";
                let other =
                    self.store.read_now(|c| c.query_row(sql, [device, &jid], |r| r.get::<_, String>(0)).optional())?;
                if other.is_some() && !self.device_settings(device)?.allow_other_number {
                    let data = json!({
                        "reason": "other_number",
                        "message": "This device holds the chats of another number, so the new one was unlinked again.",
                        "todo": "Make a new device for this number. To hand this device over with its chats, first allow another number in its settings (allow_other_number).",
                    });
                    self.could_not_link(device, data).await?;
                    // Not in here: the connection waits for this event before it hears the answer to the goodbye.
                    line.pairing.store(true, Ordering::Relaxed);
                    let (core, device, turn) = (self.arc(), device.to_owned(), line.turn.load(Ordering::Relaxed));
                    tokio::spawn(async move {
                        let Ok(_change) = core.change(&device, &line).await else { return };
                        if line.turn.load(Ordering::Relaxed) == turn
                            && let Err(e) = core.logout_line(&device, &line).await
                        {
                            tracing::warn!(device, error = e.message, "could not unlink the other number");
                        }
                    });
                    return Ok(());
                }
                let (jid_, name_) = (jid.clone(), name.clone());
                self.store
                    .write(move |c| {
                        c.execute(
                            "UPDATE devices SET linked_at = CASE WHEN jid = ?2 AND linked_at IS NOT NULL THEN linked_at ELSE ?4 END,
                                jid = ?2, name = coalesce(nullif(?3, ''), name) WHERE id = ?1",
                            params![row, jid_, name_, now()],
                        )?;
                        c.execute("INSERT OR REPLACE INTO device_numbers (device_id, jid) VALUES (?1, ?2)", [&row, &jid_])?;
                        let used = "UPDATE link_pages SET linked_at = ?2, problem = NULL WHERE device_id = ?1 AND linked_at IS NULL";
                        c.execute(used, params![row, now()])?;
                        // Handed over before the connection dropped, never answered: send the same id again now. The lost
                        // connection is not the message's fault, so that try does not count. One stays, since the limits for new
                        // chats have counted it. After an hour tries count again, so a message that breaks the program itself
                        // cannot do so for ever.
                        c.execute(
                            "UPDATE messages INDEXED BY messages_queue SET updated_at = 0,
                                attempts = iif(created_at > ?2 - 3600, max(attempts - 1, 1), attempts)
                             WHERE device_id = ?1 AND from_me = 1 AND state IN (0, 1) AND state = 1
                                AND attempts > 0 AND error_code IS NOT 'TRIED_AGAIN'",
                            params![row, now()],
                        )
                    })
                    .await?;
                if line.stopped.load(Ordering::Relaxed) {
                    return Ok(());
                }
                *line.qr.lock() = None;
                *line.passkey.lock() = NO_PASSKEY;
                line.pairing.store(false, Ordering::Relaxed);
                let missed = line.away.lock().back();
                line.online.store(true, Ordering::Relaxed);
                line.wake.notify_one();
                self.renew_live(device).await?;
                self.say_when_linked(device);
                // Somebody may have blocked people on the phone in the meantime.
                let (core, row) = (self.arc(), device.to_owned());
                let own = jid.clone();
                tokio::spawn(async move {
                    if let Err(e) = core.count_late(&row).await {
                        tracing::warn!(device = row, error = %e, "could not count waiting votes");
                    }
                    let _ = core.act(&row, ContactBlocked {}).await;
                    let _ = core.learn_self(&row, &own).await;
                });
                if self.device_settings(device)?.show_online {
                    let (core, device) = (self.arc(), device.to_owned());
                    tokio::spawn(async move { core.appear(&device, true).await });
                }
                let (core, row) = (self.arc(), device.to_owned());
                tokio::spawn(async move { core.fetch_ahead(&row).await });
                let data = json!({ "jid": jid, "name": name });
                if missed {
                    self.device_event(device, "device.connected", data).await?;
                } else {
                    self.tell("device.connected", device, vec![], data);
                }
            }
            LinkEvent::Offline { reason } => self.lost(device, &line, reason).await?,
            LinkEvent::Replaced => self.replaced(device, &line).await?,
            LinkEvent::Refused { code, said } => self.refused(device, &line, code, said).await?,
            LinkEvent::Banned { code, reason, seconds } => {
                line.turn.fetch_add(1, Ordering::Relaxed);
                line.offline();
                let until = now().saturating_add(seconds.try_into().unwrap_or(i64::MAX));
                let why = self.wait_out_ban(device, &line, until, &reason);
                let saved = self.restrict(device, Some(until), Some(format!("temporary ban: {reason}"))).await;
                let link = line.link.lock().await.take();
                if let Some(link) = link {
                    link.stop().await;
                }
                self.linking_over(device, &line, &why).await?;
                saved?;
                let data = json!({
                    "code": code, "reason": reason, "expires_in_seconds": seconds, "expires_at": webhook::rfc3339(until),
                });
                self.device_event(device, "device.temporary_ban", data).await?;
            }
            LinkEvent::Removed { id } => self.removed(device, id).await?,
            LinkEvent::LoggedOut { reason, code, on_connect } => {
                line.offline();
                line.turn.fetch_add(1, Ordering::Relaxed);
                line.away.lock().forgive();
                let link = line.link.lock().await.take();
                if let Some(link) = link {
                    link.stop().await;
                }
                self.linking_over(device, &line, "WhatsApp ended this link.").await?;
                let linked = self.is_linked(device)?;
                self.new_keys(device, &line).await?;
                if !linked {
                    // Somebody wants a code, and only the keys of an earlier link stood in the way.
                    return Ok(self.open_line(device, &line).await?);
                }
                let data = json!({
                    "reason": reason, "code": code, "on_connect": on_connect, "message": crate::away::ended(code),
                });
                self.device_event(device, "device.logged_out", data).await?;
            }
            LinkEvent::Outdated => {
                line.offline();
                line.away.lock().why = None;
                line.turn.fetch_add(1, Ordering::Relaxed);
                let link = line.link.lock().await.take();
                if let Some(link) = link {
                    link.stop().await;
                }
                self.linking_over(device, &line, "WhatsApp refused the version that WavePost uses.").await?;
                // `renew` says true once per new version, so a refusal that a new version does not cure ends here.
                let renewed = self.engine.renew().await.unwrap_or_else(|e| {
                    tracing::error!(error = %format!("{e:#}"), "could not read the current WhatsApp version");
                    false
                });
                if renewed {
                    self.open_line(device, &line).await?;
                } else {
                    let why =
                        "WhatsApp refuses the version that WavePost uses, and no newer one is known. Update WavePost.";
                    line.away.lock().why = Some(why.into());
                }
                self.device_event(device, "device.outdated", json!({ "retrying": renewed })).await?;
            }
            LinkEvent::Ack { id, refused: None } => self.accepted(device, id).await?,
            LinkEvent::Ack { id, refused: Some(code) } if code == "463" => {
                let reason = "WhatsApp is not letting this number start new chats for now. Existing chats still work.";
                // First the number, so whoever sees the message fail also sees why.
                self.restrict(device, None, Some("463".into())).await?;
                if !self.go_other_way(device, &id).await? {
                    self.fail(device, &id, "WA_REACHOUT_TIMELOCK", reason).await?;
                }
                // WhatsApp knows when it ends.
                let (core, device) = (self.arc(), device.to_owned());
                tokio::spawn(async move { core.act(&device, DeviceNewChatLimit {}).await });
            }
            LinkEvent::Ack { id, refused: Some(code) } => {
                let why = match code.as_str() {
                    "403" => ": this number may not write in this chat",
                    "479" => ": it does not take a message of this form",
                    _ => "",
                };
                self.fail(device, &id, "WA_REFUSED", &format!("WhatsApp refused the message with code {code}{why}."))
                    .await?;
            }
            LinkEvent::Receipt { ids, chat, from, lid, mark, at } => {
                self.receipt(device, Receipt { ids, chat, from, lid, mark, at }).await?;
            }
            // The phone tells the same again as a change of the chat, and only the first of the two is news.
            LinkEvent::ReadElsewhere { chat } => {
                let chat = self.known_as(device, chat).unwrap_or_default();
                self.apply_echo(device, Echo::Chat(chat, ChatChange::Read(true))).await?;
            }
            LinkEvent::Restricted { until, reason } => {
                // What WhatsApp said about new chats before this is old now.
                if let Ok(line) = self.line(device) {
                    line.new_chats.lock().0 = 0;
                }
                self.restrict(device, until, reason).await?;
            }
            LinkEvent::Presence { who, online, last_seen } => {
                let state = if online { "available" } else { "unavailable" };
                let known = self.known_as(device, who.clone()).unwrap_or_default();
                let mut data = json!({ "from": known, "state": state });
                if who.ends_with("@lid") {
                    data["from_lid"] = who.into();
                }
                if let Some(at) = last_seen {
                    data["last_seen"] = webhook::rfc3339(at).into();
                }
                self.device_event(device, "presence", data).await?;
            }
            LinkEvent::Typing { .. } if self.device_settings(device)?.only_send => {}
            LinkEvent::Typing { chat, who, lid, state } => {
                let name = self.shown(device, &who);
                let media = if state == "recording" { "audio" } else { "" };
                let state = if state == "recording" { "composing" } else { state };
                let mut data = json!({
                    "from": who, "sender_display_name": name, "chat_id": chat, "state": state, "media": media,
                    "is_group": chat.ends_with("@g.us"),
                });
                if let Some(lid) = lid {
                    data["from_lid"] = lid.into();
                }
                self.device_event(device, "chat_presence", data).await?;
            }
            LinkEvent::Group { event, data } => {
                line.groups.forget();
                if let (Some(chat), Some(name)) = (data["chat_id"].as_str(), data["name"].as_str()) {
                    self.name_groups(device, vec![(chat.to_owned(), name.to_owned())]).await?;
                }
                if data["changes"][0] == "picture" {
                    let whose = data["chat_id"].as_str().unwrap_or_default();
                    self.picture_changed(device, whose, data["removed"] == true).await?;
                }
                if event == "group.joined" {
                    *line.names_asked.lock() = 0;
                }
                let timer = data["disappearing_timer"].as_u64().and_then(|s| u32::try_from(s).ok());
                if let (Some(seconds), Some(chat)) = (timer, data["chat_id"].as_str()) {
                    self.apply_echo(device, Echo::Timer(chat.to_owned(), seconds)).await?;
                }
                self.device_event(device, event, data).await?;
            }
            LinkEvent::Person { event, mut data } => {
                self.note_from_phone(device, event, &mut data).await?;
                if event == "contact.picture" {
                    let whose = data["id"].as_str().unwrap_or_default();
                    self.picture_changed(device, whose, data["removed"] == true).await?;
                }
                self.device_event(device, event, data).await?;
            }
            LinkEvent::Starred { chat, id, on, news } => {
                self.star(device, &id, on).await?;
                if news {
                    let data = json!({ "id": id, "chat_id": chat, "starred": on });
                    self.device_event(device, "message.starred", data).await?;
                }
            }
            LinkEvent::LabelsRead => line.labels.lock().stale(),
            LinkEvent::Label { event, mut data } => {
                line.labels.lock().stale();
                if let Some(chat) = data["chat_id"].as_str() {
                    data["chat_id"] =
                        self.known_as(device, chat.to_owned()).map_err(|e| anyhow::anyhow!(e.message))?.into();
                }
                self.device_event(device, event, data).await?;
            }
            LinkEvent::Channel { event, mut data } => {
                self.channel_votes(device, &mut data).await?;
                self.device_event(device, event, data).await?
            }
            LinkEvent::Unarchives(on) => {
                let row = device.to_owned();
                let sql = "INSERT INTO devices_more (device_id, unarchives) VALUES (?1, ?2)
                    ON CONFLICT DO UPDATE SET unarchives = excluded.unarchives";
                self.store.write(move |c| c.execute(sql, params![row, on])).await?;
            }
            LinkEvent::Passkey(news) => {
                let step = match news {
                    Passkey::Asked(options) => PasskeyStep {
                        status: "awaiting_response",
                        challenge: serde_json::from_str(&options).ok(),
                        ..NO_PASSKEY
                    },
                    Passkey::Compare { code, known } => PasskeyStep {
                        status: "awaiting_confirmation",
                        code: Some(code),
                        skip_code: known,
                        ..NO_PASSKEY
                    },
                    Passkey::Failed(error) => {
                        let why = format!("{}.", error.trim_end_matches('.'));
                        return self.passkey_failed(device, &line, &why).await;
                    }
                };
                let data = json!({ "status": step.status, "code": step.code, "error": step.error });
                *line.passkey.lock() = step;
                self.device_event(device, "device.passkey", data).await?;
            }
            LinkEvent::Call(news) => self.call_news(device, news).await?,
            LinkEvent::PastCall(call) => self.past_call(device, call).await?,
            LinkEvent::People(people) => self.learn_people(device, people).await?,
            LinkEvent::Chat { chat, change, old: true } => self.apply_old(device, chat, change).await?,
            LinkEvent::Chat { chat, change, old: false } => self.apply_echo(device, Echo::Chat(chat, change)).await?,
            LinkEvent::Past(past) => self.remember(device, past).await?,
            LinkEvent::PastLost => self.device_event(device, "history.failed", json!({})).await?,
        }
        Ok(())
    }
}

/// Whether taking in messages met a fault, here or in the store.
fn broke(done: &Result<Result<()>, guard::Broken>) -> bool {
    done.as_ref().map_or(true, |done| done.as_ref().is_err_and(|e| e.is::<guard::Broken>()))
}

#[async_trait]
impl Sink for Core {
    async fn event(&self, device: &str, event: LinkEvent) {
        let past = matches!(event, LinkEvent::Past(_));
        match guard::task(self.handle(device, event)).await {
            Ok(Ok(())) => return,
            Ok(Err(e)) => tracing::error!(device, error = %format!("{e:#}"), "could not store a WhatsApp event"),
            Err(_) => tracing::error!(device, "a WhatsApp event was left out"),
        }
        // The phone hands over its history only once, so somebody has to know that a part is missing.
        if past && let Err(e) = self.device_event(device, "history.failed", json!({})).await {
            tracing::error!(device, error = %format!("{e:#}"), "could not tell that a part of the history is missing");
        }
    }

    async fn inbound(&self, device: &str, batch: Vec<Inbound>) -> Result<()> {
        if let Ok(line) = self.line(device) {
            line.heard.store(now(), Ordering::Relaxed);
        }
        let batch = Arc::new(batch);
        let done = guard::task(self.receive(device, batch.clone())).await;
        if !broke(&done) {
            return done?;
        }
        // WhatsApp brings what is not accepted again and again, so one message must not hold up the others for ever.
        for m in batch.iter() {
            let done = guard::task(self.receive(device, Arc::new(vec![m.clone()]))).await;
            if !broke(&done) {
                done??;
                continue;
            }
            tracing::error!(device, id = m.id, "this message broke WavePost, so only its place is kept");
            let done = guard::task(self.receive(device, Arc::new(vec![m.unreadable("fault")]))).await;
            done??;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_ids_are_read_as_people_write_them() {
        let read = |text: &str| address(text).map_err(|e| e.message);
        for same in [
            "+44 7700-900 (123)",
            "447700900123",
            "447700900123@c.us",
            "+447700900123@s.whatsapp.net",
            "447700900123:12@s.whatsapp.net",
            "447700900123.0:3@s.whatsapp.net",
        ] {
            assert_eq!(read(same).unwrap(), "447700900123@s.whatsapp.net", "{same}");
        }
        // WavePost has no list of lengths. WhatsApp decides which short number exists.
        assert_eq!(read("62811234").unwrap(), "62811234@s.whatsapp.net");
        assert_eq!(read("12345678901234@lid").unwrap(), "12345678901234@lid", "also one of 14 digits");
        assert_eq!(read("12345678901234:5@lid").unwrap(), "12345678901234@lid");
        assert_eq!(read("120363000000000000@g.us").unwrap(), read("120363000000000000").unwrap());
        for wrong in ["", "Ana", "Ana@c.us", "@s.whatsapp.net", "447700900123@c.us@c.us", "447700900123@example.com"] {
            assert!(read(wrong).unwrap_err().contains("is not a phone number"), "{wrong}");
        }
        assert!(read("081234567890").unwrap_err().contains("country code"));
        assert_eq!(recipient(" @Demo.Shop ").unwrap(), "@demo.shop");
        for scoped in ["US.13491208655302741918", "ID.ENT.11815799212886844830", "BR.1349abC"] {
            assert_eq!(read(scoped).unwrap(), format!("{scoped}@lid"));
            assert_eq!(read(&format!("{scoped}@lid")).unwrap(), format!("{scoped}@lid"));
        }
        for wrong in ["us.1349", "USA.1349", "US.", "US.13 49", "US.1349@s.whatsapp.net"] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
    }
}
