//! The linked-device engine. Only this file, `actions`, `compose` and `read` know the WhatsApp protocol library.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use async_trait::async_trait;
use parking_lot::Mutex;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::mpsc;
use whatsapp_rust::client::DeregistrationOutcome;
use whatsapp_rust::http::{HttpClient, UreqHttpClient};
use whatsapp_rust::pair_code::PairCodeOptions;
use whatsapp_rust::passkey::Assertion;
use whatsapp_rust::prelude::*;
use whatsapp_rust::store::{SqliteDatabase, SqliteDatabaseConfig, Synchronous};
use whatsapp_rust::types::events::{
    DecryptFailMode, Event, EventHandler, EventInterest, EventKind, InboundMessage, UnavailableType,
};
use whatsapp_rust::types::message::{BotEditType, EditAttribute, MessageInfo, MessageSource};
use whatsapp_rust::types::presence::ReceiptType;
use whatsapp_rust::version::fetch_latest_app_version;
use whatsapp_rust::wacore::store::DevicePropsOverride;
use whatsapp_rust::wacore::store::device::default_history_sync_config;
use whatsapp_rust::wacore::version::WA_WEB_VERSION_STR;
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::waproto::whatsapp::device_props::PlatformType;
use whatsapp_rust::{CacheConfig, Freshness, InboundDurabilityHook, Jid, PresencePolicy, StoreRelease};
use whatsapp_rust_tokio_transport::TokioWebSocketTransportFactory;

use crate::content::Content;
use crate::core::ApiError;
use crate::guard;
use crate::ops::types::{Key, Origin};
use crate::ops::whatsapp::Action;
use crate::rules::Icon;

use super::careful::Careful;
use super::compose::{Uploaded, compose};
use super::moved::{Adopted, Keys};
use super::voice::{self, Offers};
use super::{
    Change, Engine, Inbound, Link, LinkEvent, Mark, Outgoing, Proxy, Sealed, SendFailure, Shown, Sink, Talk, Wires,
};

const WATCHED: [EventKind; 32] = [
    EventKind::UnarchiveChatsSettingUpdate,
    EventKind::NoteEditUpdate,
    EventKind::FavoritesUpdate,
    EventKind::SelfPushNameUpdated,
    EventKind::PictureUpdate,
    EventKind::UserAboutUpdate,
    EventKind::ContactNumberChanged,
    EventKind::StarUpdate,
    EventKind::UndecryptableMessage,
    EventKind::ServerAck,
    EventKind::Receipt,
    EventKind::Presence,
    EventKind::ChatPresence,
    EventKind::GroupUpdate,
    EventKind::IncomingCall,
    EventKind::MissedCall,
    EventKind::CallEndedElsewhere,
    EventKind::CallLogSync,
    EventKind::CallLogHistory,
    EventKind::ContactUpdate,
    EventKind::ContactRemoved,
    EventKind::HistorySync,
    EventKind::ArchiveUpdate,
    EventKind::PinUpdate,
    EventKind::MuteUpdate,
    EventKind::MarkChatAsReadUpdate,
    EventKind::ClearChatUpdate,
    EventKind::DeleteChatUpdate,
    EventKind::DeleteMessageForMeUpdate,
    EventKind::NewsletterLiveUpdate,
    EventKind::LabelEditUpdate,
    EventKind::LabelAssociationUpdate,
];

/// What happens to the connection itself. The library closes right after some of these, and then throws away whatever its
/// callbacks have not taken. So they wait in a queue of their own, in order, and none is lost.
const OWN: [EventKind; 16] = [
    EventKind::PairingQrCode,
    EventKind::PairingQrCodesExhausted,
    EventKind::PairSuccess,
    EventKind::PairError,
    EventKind::QrScannedWithoutMultidevice,
    EventKind::PairPasskeyRequest,
    EventKind::PairPasskeyConfirmation,
    EventKind::PairPasskeyError,
    EventKind::Connected,
    EventKind::Disconnected,
    EventKind::LoggedOut,
    EventKind::StreamReplaced,
    EventKind::ConnectFailure,
    EventKind::ClientOutdated,
    EventKind::TemporaryBan,
    EventKind::ReachoutTimelockUpdate,
];

struct Lane(mpsc::UnboundedSender<Arc<Event>>);

impl EventHandler for Lane {
    fn handle_event(&self, event: Arc<Event>) {
        let _ = self.0.send(event);
    }

    fn interest(&self) -> EventInterest {
        EventInterest::of(&OWN)
    }
}

/// Ends when the library lets go of the lane, which it does together with the client.
async fn tell_own(
    mut lane: mpsc::UnboundedReceiver<Arc<Event>>,
    device: Arc<str>,
    client: Weak<Client>,
    sink: Arc<dyn Sink>,
) {
    while let Some(event) = lane.recv().await {
        let Some(client) = client.upgrade() else { return };
        if guard::task(tell(&event, &device, client, &*sink)).await.is_err() {
            sink.event(&device, LinkEvent::Broken).await;
        }
    }
}

async fn tell(event: &Event, device: &str, client: Arc<Client>, sink: &dyn Sink) {
    let connected = matches!(event, Event::Connected(_));
    // Others see the name of this number only after it was told once, which goes without being online.
    if connected || matches!(event, Event::SelfPushNameUpdated(_)) {
        // A stalled presence write must not hold up the connection or the next disconnect notice.
        let _ = tokio::time::timeout(Duration::from_secs(5), client.presence().set_unavailable()).await;
    }
    let event = translate(event, &client);
    let own = connected.then(|| client.pn().zip(client.lid())).flatten();
    // A device change can wait for storage release while this callback waits for the same device.
    drop(client);
    if let Some(event) = event {
        sink.event(device, event).await;
    }
    if let Some((own, lid)) = own {
        let (id, lid) = (own.to_non_ad().to_string(), Some(lid.to_non_ad().to_string()));
        sink.event(device, LinkEvent::People(vec![super::Known { id, lid, ..super::Known::default() }])).await;
    }
}

/// The version of WhatsApp Web that the tables of this build were made from.
pub const WEB: &str = WA_WEB_VERSION_STR;

type Version = (u32, u32, u32);

pub struct Linked {
    pub(super) db: SqliteDatabase,
    releases: Mutex<HashMap<i32, StoreRelease>>,
    file: PathBuf,
    http: Arc<dyn HttpClient>,
    /// Set once WhatsApp refused a version. Until then the library reads the current one each day by itself.
    version: Mutex<Option<Version>>,
    /// Seconds in which a sent message can go out again for a phone that could not open it.
    resend_for: u64,
    /// The stand-in that tests talk to in place of WhatsApp.
    #[cfg(test)]
    pub(super) realm: Option<Arc<super::realm::Realm>>,
}

/// A phone that was off for days asks for a message again when it is back. WhatsApp itself drops a linked device after
/// two weeks without its phone.
const RESEND_FOR: i64 = 14 * 86_400;

impl Linked {
    pub async fn open(path: &Path) -> Result<Self> {
        let file = path.to_owned();
        let path = path.to_str().context("the data folder needs a UTF-8 path")?;
        let config = SqliteDatabaseConfig { synchronous: Synchronous::Full, ..Default::default() };
        let db = SqliteDatabase::open(path, config).await?;
        Ok(Self {
            db,
            releases: Mutex::default(),
            file,
            http: Arc::new(UreqHttpClient::new()),
            version: Mutex::default(),
            resend_for: RESEND_FOR as u64,
            #[cfg(test)]
            realm: None,
        })
    }

    #[cfg(test)]
    pub(super) fn on(mut self, realm: Arc<super::realm::Realm>) -> Self {
        (self.http, self.realm) = (realm.clone(), Some(realm));
        *self.version.lock() = Some((2, 3000, 1_000_000_000));
        self
    }

    /// The question for the current version of WhatsApp Web takes the way of the numbers and not the direct one.
    pub fn through(mut self, proxy: Option<&str>) -> Result<Self> {
        let all = Proxy::several(proxy.unwrap_or_default()).map_err(|e| anyhow::anyhow!(e.message))?;
        if let Some(first) = all.first() {
            self.http = Arc::new(first.http()?);
        }
        Ok(self)
    }

    /// Sent messages stay here for a repeat, but never longer than the owner keeps messages.
    pub fn keeping(mut self, keep: crate::keep::Keep) -> Self {
        let most = if keep.no_content { Some(crate::keep::SHORT) } else { keep.messages };
        self.resend_for = most.unwrap_or(RESEND_FOR).min(RESEND_FOR).unsigned_abs();
        self
    }

    /// What the library remembers, and for how long.
    fn memory(&self) -> CacheConfig {
        let mut memory = CacheConfig::default();
        memory.sent_message_ttl_secs = self.resend_for;
        memory
    }
}

/// What a real connection to WhatsApp showed. No number is linked for it.
#[derive(Debug, Serialize)]
pub struct Check {
    pub ok: bool,
    /// The version WhatsApp Web serves right now, and the one this build's protocol tables were made from.
    pub live_version: Option<String>,
    pub built_for: &'static str,
    pub qr_after_ms: Option<u128>,
    pub problem: Option<String>,
}

struct Probe(mpsc::UnboundedSender<LinkEvent>);

#[async_trait]
impl Sink for Probe {
    async fn event(&self, _device: &str, event: LinkEvent) {
        let _ = self.0.send(event);
    }

    async fn inbound(&self, _device: &str, _batch: Vec<Inbound>) -> Result<()> {
        Ok(())
    }
}

/// Connects with the version WhatsApp Web serves now and waits for a QR code. Getting one means the version was
/// accepted, the encrypted handshake works and the pairing request is still understood.
pub async fn check(folder: &Path, wait: Duration) -> Result<Check> {
    let engine = Linked::open(&folder.join("check.db")).await?;
    let mut report =
        Check { ok: false, live_version: None, built_for: WA_WEB_VERSION_STR, qr_after_ms: None, problem: None };
    match fetch_latest_app_version(&engine.http).await {
        Ok((a, b, c)) => {
            report.live_version = Some(format!("{a}.{b}.{c}"));
            *engine.version.lock() = Some((a, b, c));
        }
        Err(e) => {
            report.problem = Some(format!("could not read the WhatsApp Web version: {e:#}"));
            return Ok(report);
        }
    }
    let started = Instant::now();
    let (tx, mut events) = mpsc::unbounded_channel();
    let shown = Shown { name: "WavePost".into(), icon: Icon::default(), history_days: None, history_mb: None };
    let link = engine.open("check", engine.create().await?, None, &shown, Arc::new(Probe(tx))).await?;
    let answer = tokio::time::timeout(wait, events.recv()).await;
    match answer {
        Ok(Some(LinkEvent::Qr { .. })) => (report.ok, report.qr_after_ms) = (true, Some(started.elapsed().as_millis())),
        Ok(other) => report.problem = Some(format!("WhatsApp answered {other:?} instead of a QR code")),
        Err(_) => report.problem = Some(format!("no QR code within {} seconds", wait.as_secs())),
    }
    link.stop().await;
    Ok(report)
}

struct Session {
    client: Arc<Client>,
    uploaded: Uploaded,
    offers: Arc<Offers>,
    /// Sound goes over UDP, which a proxy for the connection does not carry.
    proxied: bool,
    handle: tokio::sync::Mutex<Option<BotHandle>>,
}

struct Durable {
    device: String,
    sink: Arc<dyn Sink>,
}

/// WhatsApp names one person by phone number or by a hidden id (LID). WavePost uses the number whenever it is known, so
/// one person stays one chat.
pub(super) fn person(jid: &Jid, other: Option<&Jid>) -> String {
    let plain = jid.to_non_ad().to_string();
    match other {
        Some(other) if plain.ends_with("@lid") => other.to_non_ad().to_string(),
        _ => plain,
    }
}

pub(super) fn readable(body: &wa::Message) -> Option<String> {
    super::read::content(body).text().map(str::to_owned)
}

/// One message as WhatsApp sent it, now or long ago.
pub(super) struct Raw<'a> {
    pub id: String,
    pub chat: String,
    pub sender: String,
    pub from_me: bool,
    pub name: String,
    pub at: i64,
    pub body: &'a wa::Message,
}

/// Nothing for what people never see.
pub(super) fn read(raw: Raw) -> Option<Inbound> {
    let change = super::read::change(raw.body);
    if matches!(change, Some(Change::Nothing)) {
        return None;
    }
    let (reply_to, mentions) = super::read::reply_to(raw.body);
    Some(Inbound {
        id: raw.id,
        chat: raw.chat,
        sender: raw.sender,
        from_me: raw.from_me,
        name: raw.name,
        content: super::read::content(raw.body),
        change,
        reply_to,
        mentions,
        sender_lid: None,
        username: None,
        origin: super::read::origin(raw.body),
        raw: Some(raw.body.encode_to_vec()),
        at: raw.at,
    })
}

/// The chat a message belongs to. What somebody sends through a broadcast list belongs to the chat with that person.
fn place(source: &MessageSource) -> String {
    let chat = source.chat.to_string();
    if !source.is_from_me && chat.ends_with("@broadcast") && chat != "status@broadcast" {
        return person(&source.sender, source.sender_alt.as_ref());
    }
    let other = if source.is_from_me { source.recipient_alt.as_ref() } else { source.sender_alt.as_ref() };
    person(&source.chat, other.filter(|_| !source.is_group))
}

/// The hidden id of the writer, when WhatsApp names it.
pub(super) fn hidden(source: &MessageSource) -> Option<String> {
    let both = [Some(&source.sender), source.sender_alt.as_ref()];
    both.into_iter().flatten().map(|id| id.to_non_ad().to_string()).find(|id| id.ends_with("@lid"))
}

/// A post in a channel has a number besides its id, and channels name their posts by it.
fn with_number(origin: Option<Origin>, number: Option<u64>) -> Option<Origin> {
    match number {
        Some(_) => Some(Origin { server_id: number, ..origin.unwrap_or_default() }),
        None => origin,
    }
}

/// The envelope can say that a message belongs to the status of its group.
fn in_status(origin: Option<Origin>, info: &MessageInfo) -> Option<Origin> {
    if info.meta_info.as_ref().is_none_or(|meta| !meta.is_group_status) {
        return origin;
    }
    Some(Origin { group_status: true, ..origin.unwrap_or_default() })
}

/// Meta AI sends its answer in pieces. Each is a message of its own that holds all the words so far, and only its
/// envelope names the first one, which it replaces.
fn piece(message: &wa::Message, info: &MessageInfo) -> Option<Change> {
    let bot = info.bot_info.as_ref().filter(|b| !info.source.is_from_me && b.edit_type != Some(BotEditType::First))?;
    let target = bot.edit_target_id.as_ref().filter(|id| **id != info.id)?.to_string();
    Some(Change::Edit { target, content: Box::new(super::read::content(message)) })
}

/// Whether the answer of a bot is whole. One that comes at once names no piece.
fn with_end(origin: Option<Origin>, info: &MessageInfo) -> Option<Origin> {
    let Some(bot) = info.bot_info.as_ref().filter(|_| !info.source.is_from_me) else { return origin };
    let complete = !matches!(bot.edit_type, Some(BotEditType::First | BotEditType::Inner));
    Some(Origin { complete: Some(complete), ..origin.unwrap_or_default() })
}

fn inbound(m: &InboundMessage) -> Inbound {
    let source = &m.info.source;
    let (reply_to, mentions) = super::read::reply_to(&m.message);
    let mut change = super::read::change(&m.message).or_else(|| piece(&m.message, &m.info));
    if let Some(Change::Revoke { by_admin, .. }) = &mut change {
        *by_admin = m.info.edit == EditAttribute::AdminRevoke;
    }
    // A post that changes comes whole and under its old id. Only its envelope says that it is not a new one.
    if change.is_none() && source.chat.to_string().ends_with("@newsletter") {
        let target = m.info.id.to_string();
        change = match m.info.edit {
            EditAttribute::AdminEdit => {
                Some(Change::Edit { target, content: Box::new(super::read::content(&m.message)) })
            }
            EditAttribute::AdminRevoke => Some(Change::Revoke { target, by_admin: true }),
            _ => None,
        };
    }
    Inbound {
        id: m.info.id.to_string(),
        chat: place(source),
        sender: person(&source.sender, source.sender_alt.as_ref()),
        from_me: source.is_from_me,
        name: m.info.push_name.to_string(),
        content: super::read::content(&m.message),
        change,
        reply_to,
        mentions,
        sender_lid: hidden(source),
        username: m.info.sender_username().map(str::to_owned),
        origin: with_end(
            in_status(with_number(super::read::origin(&m.message), m.info.newsletter_server_id), &m.info),
            &m.info,
        ),
        raw: Some(m.message.encode_to_vec()),
        at: m.info.timestamp.as_secs(),
    }
}

/// The place of a message nobody here can read.
/// Why a message came without its words.
const fn why_closed(kind: &UnavailableType) -> &'static str {
    match kind {
        UnavailableType::ViewOnce => "view_once",
        UnavailableType::Hosted | UnavailableType::Bot => "phone_only",
        _ => "waiting",
    }
}

fn lost(info: &MessageInfo, reason: &str) -> Inbound {
    let source = &info.source;
    Inbound {
        id: info.id.to_string(),
        chat: place(source),
        sender: person(&source.sender, source.sender_alt.as_ref()),
        from_me: source.is_from_me,
        name: info.push_name.to_string(),
        content: Content::Unreadable { reason: reason.into() },
        change: None,
        reply_to: None,
        mentions: Vec::new(),
        sender_lid: hidden(source),
        username: info.sender_username().map(str::to_owned),
        origin: None,
        raw: None,
        at: info.timestamp.as_secs(),
    }
}

#[async_trait]
impl InboundDurabilityHook for Durable {
    async fn on_messages(
        &self,
        _client: Arc<Client>,
        batch: &[InboundMessage],
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let batch = batch.iter().map(|m| guard::work(|| inbound(m)).unwrap_or_else(|_| lost(&m.info, "fault")));
        let batch = batch.collect();
        self.sink.inbound(&self.device, batch).await.map_err(|e| e.into())
    }
}

fn translate(event: &Event, client: &Client) -> Option<LinkEvent> {
    Some(match event {
        Event::PairingQrCode(qr) => LinkEvent::Qr { code: qr.code.clone(), ttl: qr.timeout },
        Event::PairingQrCodesExhausted(_) => LinkEvent::QrExpired,
        Event::PairSuccess(p) => {
            // The phone says `smba` or `smbi` for WhatsApp Business.
            LinkEvent::Paired { business: !p.business_name.is_empty() || p.platform.starts_with("smb") }
        }
        Event::PairError(e) => LinkEvent::LinkFailed {
            reason: "refused",
            message: format!("The phone scanned the code, and linking stopped: {}", e.error),
            todo: "Scan the new code. When it fails again, open WhatsApp on the phone, update it, and look under Linked devices whether four devices are linked already.",
        },
        Event::QrScannedWithoutMultidevice(_) => LinkEvent::LinkFailed {
            reason: "old_whatsapp",
            message: "The WhatsApp on this phone is too old to link devices.".into(),
            todo: "Update WhatsApp on the phone, then scan the new code.",
        },
        Event::Connected(_) => {
            LinkEvent::Online { jid: client.pn()?.to_non_ad().to_string(), name: client.push_name() }
        }
        Event::Disconnected(d) => LinkEvent::Offline { reason: d.reason.to_string() },
        Event::StreamReplaced(_) => LinkEvent::Replaced,
        Event::ConnectFailure(f) => LinkEvent::Refused { code: f.reason.code(), said: f.message.clone() },
        Event::LoggedOut(l) => {
            LinkEvent::LoggedOut { reason: format!("{:?}", l.reason), code: l.reason.code(), on_connect: l.on_connect }
        }
        Event::ClientOutdated(_) => LinkEvent::Outdated,
        Event::ServerAck(a) if a.class.as_deref() == Some("message") => {
            LinkEvent::Ack { id: a.id.clone(), refused: a.error.clone() }
        }
        Event::Receipt(r) if matches!(r.r#type, ReceiptType::ReadSelf | ReceiptType::PlayedSelf) => {
            LinkEvent::ReadElsewhere { chat: person(&r.source.chat, None) }
        }
        Event::Receipt(r) => LinkEvent::Receipt {
            mark: match r.r#type {
                ReceiptType::Delivered => Mark::Delivered,
                ReceiptType::Read => Mark::Read,
                ReceiptType::Played => Mark::Played,
                _ => return None,
            },
            ids: r.message_ids.iter().map(ToString::to_string).collect(),
            chat: person(&r.source.chat, r.source.sender_alt.as_ref().filter(|_| !r.source.is_group)),
            from: person(&r.source.sender, r.source.sender_alt.as_ref()),
            lid: hidden(&r.source),
            at: r.timestamp.as_secs(),
        },
        Event::ReachoutTimelockUpdate(u) => {
            let active = u.state.is_active.unwrap_or(false);
            let kind = u.state.enforcement_type.as_ref().map_or_else(|| "463".into(), |k| k.to_string());
            LinkEvent::Restricted {
                until: u.state.time_enforcement_ends.as_ref().and_then(|t| t.parse().ok()),
                reason: active.then_some(kind),
            }
        }
        Event::TemporaryBan(b) => {
            LinkEvent::Banned { code: b.code.code(), reason: b.code.to_string(), seconds: b.expire.as_secs() }
        }
        other => return super::news::translate(other),
    })
}

#[async_trait]
impl Engine for Linked {
    async fn create(&self) -> Result<i32> {
        Ok(self.db.create_device().await?.device_id())
    }

    async fn paired_sessions(&self) -> Result<std::collections::HashSet<i32>> {
        Ok(self.db.list_devices().await?.into_iter().filter(|d| d.linked).map(|d| d.id).collect())
    }

    async fn adopt(&self, keys: &Keys) -> Result<Adopted> {
        let store = self.db.create_device().await?;
        let session = store.device_id();
        match super::moved::store(keys, &store).await {
            Ok((conversations, unreadable)) => Ok(Adopted { session, conversations, unreadable }),
            Err(e) => {
                self.db.remove_device(session).await?;
                Err(e)
            }
        }
    }

    async fn hand_out(&self, session: i32, to: &Path) -> Result<()> {
        // Opening it makes the tables.
        drop(Self::open(to).await?);
        let (from, new) = (self.file.clone(), to.to_owned());
        tokio::task::spawn_blocking(move || crate::carry::session(&from, &new, session, session)).await??;
        crate::backup::closed(to).await
    }

    async fn take_in(&self, from: Option<&Path>) -> Result<i32> {
        let session = self.create().await?;
        let Some(from) = from else { return Ok(session) };
        let (from, to) = (from.to_owned(), self.file.clone());
        let put = tokio::task::spawn_blocking(move || {
            let sql = "SELECT id FROM device LIMIT 1";
            let old = rusqlite::Connection::open(&from)?.query_row(sql, [], |r| r.get(0))?;
            crate::carry::session(&from, &to, old, session)
        });
        if let Err(e) = put.await? {
            self.db.remove_device(session).await?;
            return Err(e);
        }
        Ok(session)
    }

    async fn open(
        &self,
        device: &str,
        session: i32,
        proxy: Option<&Proxy>,
        shown: &Shown,
        sink: Arc<dyn Sink>,
    ) -> Result<Arc<dyn Link>> {
        Ok(Arc::new(self.session(device, session, proxy, shown, sink).await?))
    }

    async fn remove(&self, session: i32) -> Result<()> {
        self.released(session).await?;
        Ok(self.db.remove_device(session).await?)
    }

    async fn released(&self, session: i32) -> Result<()> {
        let prior = self.releases.lock().get(&session).cloned();
        if let Some(prior) = prior {
            tokio::time::timeout(Duration::from_secs(5), prior.wait())
                .await
                .context("The previous WhatsApp connection is still saving this session. Try again shortly.")?;
            self.releases.lock().remove(&session);
        }
        Ok(())
    }

    async fn renew(&self) -> Result<bool> {
        let live = fetch_latest_app_version(&self.http).await?;
        Ok(self.version.lock().replace(live) != Some(live))
    }
}

/// How this device presents itself, and how far back it asks the phone to go.
fn introduced(shown: &Shown) -> DevicePropsOverride {
    // WhatsApp Web speaks as a browser, and an iPhone files a kind it does not know under "other devices".
    let icon = match shown.icon {
        Icon::Chrome => PlatformType::CHROME,
        Icon::Firefox => PlatformType::FIREFOX,
        Icon::Safari => PlatformType::SAFARI,
        Icon::Edge => PlatformType::EDGE,
        Icon::Opera => PlatformType::OPERA,
        Icon::Mac => PlatformType::DESKTOP,
        Icon::Windows => PlatformType::UWP,
    };
    let props = DevicePropsOverride::new().with_os(shown.name.as_str()).with_platform_type(icon);
    if shown.history_days.is_none() && shown.history_mb.is_none() {
        return props;
    }
    let mut wish = default_history_sync_config();
    if let Some(size) = shown.history_mb {
        wish.full_sync_size_mb_limit = Some(size);
        wish.storage_quota_mb = Some(size);
    }
    let Some(days) = shown.history_days else { return props.with_history_sync_config(wish) };
    // A browser asks for the last months at most. For more, WhatsApp's program for Windows asks in its own way.
    if days <= 90 {
        wish.recent_sync_days_limit = Some(days.max(1));
        return props.with_history_sync_config(wish);
    }
    wish.full_sync_days_limit = Some(days);
    wish.on_demand_ready = Some(true);
    wish.complete_on_demand_ready = Some(true);
    props.with_platform_type(PlatformType::UWP).with_require_full_sync(true).with_history_sync_config(wish)
}

impl Linked {
    async fn session(
        &self,
        device: &str,
        session: i32,
        proxy: Option<&Proxy>,
        shown: &Shown,
        sink: Arc<dyn Sink>,
    ) -> Result<Session> {
        self.released(session).await?;
        let durable = Durable { device: device.into(), sink: sink.clone() };
        let device: Arc<str> = device.into();
        let offers = Arc::new(Offers::default());
        let ringing = offers.clone();
        let (whose, whom, here) = (device.clone(), sink.clone(), tokio::runtime::Handle::current());
        let broken = Arc::new(move || {
            let (device, sink) = (whose.clone(), whom.clone());
            here.spawn(async move { sink.event(&device, LinkEvent::Broken).await });
        });
        let mut builder =
            Bot::builder().with_runtime(Careful { broken, whose: tracing::error_span!("number", %device) });
        if let Some(version) = *self.version.lock() {
            builder = builder.with_version(version);
        }
        let mut http = self.http.clone();
        if let Some(proxy) = proxy {
            http = Arc::new(proxy.http()?);
            let way = TokioWebSocketTransportFactory::new().with_dialer(proxy.clone());
            builder = builder.with_transport_factory(way);
        }
        #[cfg(test)]
        if let Some(realm) = &self.realm {
            let trust = whatsapp_rust::handshake::NoiseCertPolicy::DangerSkipCertChainVerify;
            builder = builder.with_transport_factory_arc(realm.clone()).with_noise_cert_policy(trust);
        }
        let (own, lane) = mpsc::unbounded_channel();
        let (name, ear) = (device.clone(), sink.clone());
        let bot = builder
            .with_cache_config(self.memory())
            .with_http_client_arc(http)
            .with_backend(self.db.store(session))
            .with_inbound_durability_hook(durable)
            // While a linked device shows itself as online, WhatsApp keeps the phone silent for new messages.
            .with_presence_policy(PresencePolicy::Manual)
            .with_device_props(introduced(shown))
            .on_event_for(&WATCHED, move |event, client| {
                let (device, sink) = (device.clone(), sink.clone());
                ringing.note(&event);
                async move {
                    if let Event::UndecryptableMessage(m) = &*event {
                        // Reactions, votes and the like, whose loss no phone shows either.
                        if m.decrypt_fail_mode == DecryptFailMode::Hide {
                            return;
                        }
                        let reason = why_closed(&m.unavailable_type);
                        if let Err(e) = sink.inbound(&device, vec![lost(&m.info, reason)]).await {
                            tracing::error!(device = %device, error = %format!("{e:#}"), "could not store a WhatsApp event");
                        }
                        return;
                    }
                    let _ = guard::task(tell(&event, &device, client, &*sink)).await;
                }
            })
            .with_event_handler(Lane(own))
            .build()
            .await?;
        let client = bot.client();
        self.releases.lock().insert(session, client.store_release());
        tokio::spawn(tell_own(lane, name, Arc::downgrade(&client), ear));
        Ok(Session {
            client,
            uploaded: Uploaded::default(),
            offers,
            proxied: proxy.is_some(),
            handle: tokio::sync::Mutex::new(Some(bot.spawn())),
        })
    }
}

impl Session {
    async fn send_to(&self, message: &Outgoing, devices: Freshness) -> Result<(), SendFailure> {
        let permanent = |code, reason: String| SendFailure::Permanent { code, reason };
        let to: Jid = message.chat.parse().map_err(|_| permanent("INVALID_JID", "The address is not valid.".into()))?;
        let id =
            message.id.clone().try_into().map_err(|_| permanent("INVALID_ID", "The message id is empty.".into()))?;
        let body = match &message.raw {
            Some(raw) => wa::Message::decode_from_slice(raw).map_err(|e| permanent("BROKEN_MESSAGE", e.to_string()))?,
            None => {
                let named = super::groups::for_hidden(&self.client, message).await;
                compose(&self.client, &self.uploaded, named.as_ref().unwrap_or(message)).await?
            }
        };
        if message.chat.ends_with("@newsletter") && !message.content.clone().files().is_empty() {
            return super::channel::send(&self.client, &self.uploaded, message, to, body).await;
        }
        if message.chat == "status@broadcast" {
            return super::channel::status(&self.client, message, body).await;
        }
        let direct = to.is_pn() || to.is_lid();
        let mut options = SendOptions::default().with_message_id(id);
        if direct {
            options = options.with_device_freshness(devices);
        }
        if let Some(seconds) = message.extras.disappearing_seconds.filter(|s| *s > 0) {
            options = options.with_ephemeral_expiration(seconds);
        }
        let request = SendRequest::new(&to, body).with_options(options);
        match self.client.send(request).await {
            Ok(_) => Ok(()),
            // A missing or unreachable device says nothing about registration. None of these
            // errors put the message on the wire. Let the outbox retry with the same ID.
            Err(
                SendError::NoRecipientDevice(_) | SendError::RecipientNoLid(_) | SendError::PrimaryDeviceRejected(_),
            ) if direct => {
                if let Ok(found) = super::actions::check_contacts(&self.client, std::slice::from_ref(&to)).await
                    && matches!(found.as_slice(), [one] if !one.is_registered && one.jid == to.to_non_ad())
                {
                    return Err(permanent("NOT_ON_WHATSAPP", "This number is not on WhatsApp.".into()));
                }
                Err(SendFailure::Retry("WhatsApp could not reach a device for this number yet.".into()))
            }
            Err(e @ (SendError::InvalidRequest(_) | SendError::PrimaryDeviceRejected(_))) => {
                Err(permanent("WA_REFUSED", e.to_string()))
            }
            Err(e) => Err(SendFailure::Retry(e.to_string())),
        }
    }
}

#[async_trait]
impl Link for Session {
    async fn prepare(&self, message: &Outgoing) -> Result<Vec<u8>, SendFailure> {
        let named = super::groups::for_hidden(&self.client, message).await;
        Ok(compose(&self.client, &self.uploaded, named.as_ref().unwrap_or(message)).await?.encode_to_vec())
    }

    async fn download(&self, raw: &[u8], of: Option<Key>, to: PathBuf) -> Result<(), ApiError> {
        super::fetch::download(&self.client, raw, of, to).await
    }

    async fn unseal(&self, vote: Sealed) -> Option<Vec<String>> {
        super::read::unseal(&self.client, vote).await
    }

    async fn unseal_edit(&self, edit: Sealed) -> Option<Content> {
        super::read::unseal_edit(&self.client, &edit).await
    }

    async fn send(&self, message: &Outgoing) -> Result<(), SendFailure> {
        self.send_to(message, Freshness::CachePreferred).await
    }

    async fn send_again(&self, message: &Outgoing) -> Result<(), SendFailure> {
        self.send_to(message, Freshness::Refresh).await
    }

    async fn act(&self, action: Action) -> Result<Value, ApiError> {
        super::actions::run(&self.client, action).await
    }

    async fn dial(&self, to: &str, wires: Wires) -> Result<Arc<dyn Talk>, ApiError> {
        voice::direct(self.proxied)?;
        voice::dial(&self.client, to, wires).await
    }

    async fn pick_up(&self, call: &str, wires: Wires) -> Result<Arc<dyn Talk>, ApiError> {
        voice::direct(self.proxied)?;
        voice::pick_up(&self.client, &self.offers, call, wires).await
    }

    async fn pair_code(&self, phone: &str) -> Result<String> {
        let options = PairCodeOptions { phone_number: phone.into(), ..Default::default() };
        self.client.pair_with_code(options).await.map_err(|e| anyhow!("{e}"))
    }

    async fn answer_passkey(&self, answer: Vec<u8>, credential: Vec<u8>) -> Result<()> {
        self.client.send_passkey_response(Assertion::new(answer, credential)).await.map_err(|e| anyhow!("{e}"))
    }

    async fn confirm_passkey(&self) -> Result<()> {
        self.client.send_passkey_confirmation().await.map_err(|e| anyhow!("{e}"))
    }

    async fn logout(&self) -> bool {
        let report = self.client.logout().await;
        tracing::debug!(?report, "logged out");
        matches!(report.deregistration, DeregistrationOutcome::Confirmed)
    }

    async fn stop(&self) {
        if !self.shutdown().await {
            tracing::warn!("The previous WhatsApp connection did not finish saving its state");
        }
    }

    async fn shutdown(&self) -> bool {
        let Some(handle) = self.handle.lock().await.take() else { return true };
        let closing = tokio::spawn(async move {
            let client = handle.client();
            let report = handle.shutdown().await.shutdown;
            // The driver can finish cleaning up the same connection while shutdown waits
            // for its turn. Once the driver has joined, ask for a fresh flush in that
            // case only. A reported failure or timeout must still prevent handover.
            if report.signal_settle == DrainOutcome::Unobserved
                && report.inbound == DrainOutcome::Completed
                && report.outbound == DrainOutcome::Completed
                && report.device.is_ok()
                && report.message_secrets.failed_batches == 0
                && report.message_secrets.first_error.is_none()
            {
                return client.shutdown().await;
            }
            report
        });
        let Ok(Ok(report)) = tokio::time::timeout(Duration::from_secs(15), closing).await else {
            tracing::error!("The WhatsApp connection did not finish closing");
            return false;
        };
        if !report.is_clean() {
            tracing::error!(
                inbound = ?report.inbound, outbound = ?report.outbound, pending = ?report.signal_settle,
                session_saved = report.device.is_ok(), failed_batches = report.message_secrets.failed_batches,
                "The WhatsApp connection did not finish saving its state"
            );
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown() -> Shown {
        Shown { name: "WavePost".into(), icon: Icon::default(), history_days: None, history_mb: None }
    }

    /// Proxies and routers forget a connection that says nothing, many of them after a minute.
    #[test]
    fn a_quiet_connection_gives_a_sign_of_life_twice_a_minute() {
        assert!(whatsapp_rust::wacore::protocol::keepalive::KEEP_ALIVE_INTERVAL_MAX.as_secs() <= 30);
    }

    /// WhatsApp keeps a photo that may be seen once on the phone. That it came is told all the same.
    #[test]
    fn a_photo_to_be_seen_once_is_told_without_its_file() {
        let m = lost(&MessageInfo::default(), why_closed(&UnavailableType::ViewOnce));
        assert!(matches!(m.content, Content::Unreadable { reason } if reason == "view_once"));
    }

    #[tokio::test]
    async fn the_version_is_asked_for_through_the_proxy() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let way = format!("http://sales:s3cret@{}", listener.local_addr().unwrap());
        let folder = tempfile::tempdir().unwrap();
        let engine = Linked::open(&folder.path().join("keys.db")).await.unwrap().through(Some(&way)).unwrap();
        let asked = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut ask = Vec::new();
            while !ask.ends_with(b"\r\n\r\n") && stream.read_buf(&mut ask).await.unwrap() > 0 {}
            stream.write_all(b"HTTP/1.1 403 Forbidden\r\n\r\n").await.unwrap();
            String::from_utf8_lossy(&ask).into_owned()
        });
        // The proxy says no, and there is no second, direct way.
        assert!(engine.renew().await.is_err());
        let ask = asked.await.unwrap();
        assert!(ask.starts_with("CONNECT web.whatsapp.com:443"), "{ask}");
        assert!(Linked::open(&folder.path().join("b.db")).await.unwrap().through(Some("ftp://x")).is_err());
    }

    /// Such a phone asks for the messages it could not open when it is back.
    #[tokio::test]
    async fn sent_messages_stay_two_weeks_for_a_phone_that_was_off() {
        let folder = tempfile::tempdir().unwrap();
        for (messages, no_content, seconds) in [(0, false, 14 * 86_400), (3, false, 3 * 86_400), (0, true, 600)] {
            let keep = crate::keep::Keep::days(30, messages, None, no_content);
            let engine = Linked::open(&folder.path().join("keys.db")).await.unwrap().keeping(keep);
            assert_eq!(engine.memory().sent_message_ttl_secs, seconds);
        }
    }

    /// The phone goes silent for new messages while a linked device shows itself as online.
    #[tokio::test]
    async fn a_linked_number_leaves_the_phone_ringing() {
        let folder = tempfile::tempdir().unwrap();
        let engine = Linked::open(&folder.path().join("keys.db")).await.unwrap();
        let session = engine.create().await.unwrap();
        // Nothing listens there, so this test never reaches WhatsApp.
        let nowhere = Proxy::parse("socks5://127.0.0.1:9").unwrap();
        let sink = Arc::new(Probe(mpsc::unbounded_channel().0));
        let link = engine.session("shop", session, Some(&nowhere), &shown(), sink).await.unwrap();
        assert_eq!(link.client.presence_policy(), PresencePolicy::Manual);
        link.stop().await;
    }

    /// The way for chats refuses a channel before it asks anybody. The way for channels only misses the connection here.
    #[tokio::test]
    async fn a_post_of_a_channel_is_changed_the_way_of_channels() {
        use crate::ops::types::Key;
        use crate::ops::whatsapp::{Edit, React, Revoke};
        let folder = tempfile::tempdir().unwrap();
        let engine = Linked::open(&folder.path().join("keys.db")).await.unwrap();
        let session = engine.create().await.unwrap();
        let nowhere = Proxy::parse("socks5://127.0.0.1:9").unwrap();
        let sink = Arc::new(Probe(mpsc::unbounded_channel().0));
        let link = engine.session("shop", session, Some(&nowhere), &shown(), sink).await.unwrap();
        let key =
            || Key { chat: "120363000000000001@newsletter".into(), id: "3EB0AA".into(), sender: None, from_me: true };
        let changes = [
            Action::Edit(Edit {
                key: key(),
                text: "New hours".into(),
                raw: None,
                mentions: vec![],
                mention_all: false,
            }),
            Action::Revoke(Revoke { key: key() }),
            Action::React(React { key: key(), emoji: "👍".into(), server_id: Some(117) }),
        ];
        for change in changes {
            let name = change.name();
            let told = link.act(change).await.unwrap_err();
            assert_eq!(told.code, "DEVICE_NOT_READY", "{name}: {told}");
        }
        link.stop().await;
    }

    #[test]
    fn a_later_piece_of_meta_ai_changes_the_first() {
        use whatsapp_rust::types::message::MsgBotInfo;
        let mut words = wa::Message::default();
        words.conversation = Some("Tea is a drink".into());
        let told = |edit_type: Option<BotEditType>, target: Option<&str>| {
            let bot = MsgBotInfo { edit_type, edit_target_id: target.map(Into::into), edit_sender_timestamp_ms: None };
            let info = MessageInfo { id: "P2".into(), bot_info: Some(Box::new(bot)), ..Default::default() };
            let target = match piece(&words, &info) {
                Some(Change::Edit { target, content }) if content.text() == Some("Tea is a drink") => Some(target),
                _ => None,
            };
            (target, with_end(None, &info).and_then(|o| o.complete))
        };
        let first = Some("P1".to_owned());
        assert_eq!(told(Some(BotEditType::First), None), (None, Some(false)));
        assert_eq!(told(Some(BotEditType::Inner), Some("P1")), (first.clone(), Some(false)));
        assert_eq!(told(Some(BotEditType::Last), Some("P1")), (first, Some(true)));
        assert_eq!(told(None, None), (None, Some(true)));
        assert_eq!(with_end(None, &MessageInfo::default()), None);
    }

    #[test]
    fn a_message_of_a_broadcast_list_belongs_to_its_writer() {
        let from = |chat: &str| MessageSource {
            chat: chat.parse().unwrap(),
            sender: "111222333@lid".parse().unwrap(),
            sender_alt: Some("447700900123@s.whatsapp.net".parse().unwrap()),
            is_group: true,
            ..Default::default()
        };
        assert_eq!(place(&from("1700000000@broadcast")), "447700900123@s.whatsapp.net");
        assert_eq!(place(&from("status@broadcast")), "status@broadcast");
        assert_eq!(place(&from("120363000000000001@g.us")), "120363000000000001@g.us");
    }

    /// The library sends only what is asked for, and a simulation cannot show that one is missing.
    #[test]
    fn every_event_we_read_is_asked_for() {
        let asked: Vec<String> = WATCHED.iter().chain(&OWN).map(|kind| format!("{kind:?}")).collect();
        for source in [include_str!("linked.rs"), include_str!("news.rs")] {
            for part in source.split(" Event::").skip(1) {
                let name: String = part.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
                assert!(name.is_empty() || asked.contains(&name), "{name} is read but neither in WATCHED nor in OWN");
            }
        }
    }

    #[test]
    fn the_phone_hands_over_as_many_days_as_you_want() {
        let wish = |history_days, history_mb| {
            introduced(&Shown { name: "Shop".into(), icon: Icon::Firefox, history_days, history_mb })
        };
        let asked = |days| wish(days, None);
        let limits = |days| {
            let wish = asked(days).history_sync_config.unwrap();
            (wish.recent_sync_days_limit, wish.full_sync_days_limit)
        };
        assert!(asked(None).history_sync_config.is_none(), "WhatsApp chooses");
        assert_eq!((limits(Some(0)), limits(Some(30))), ((Some(1), None), (Some(30), None)));
        assert_eq!((limits(Some(365)), asked(Some(365)).require_full_sync), ((None, Some(365)), Some(true)));
        assert_eq!(asked(Some(30)).platform_type, Some(PlatformType::FIREFOX));
        assert_eq!(asked(Some(365)).platform_type, Some(PlatformType::UWP), "a browser gets no whole year");
        let size = |days, most| {
            let wish = wish(days, most).history_sync_config.unwrap();
            (wish.full_sync_size_mb_limit, wish.storage_quota_mb)
        };
        assert_eq!((size(None, Some(500)), size(Some(365), Some(9))), ((Some(500), Some(500)), (Some(9), Some(9))));
        assert_eq!(size(Some(365), None), size(Some(30), None), "without a wish the size stays what WhatsApp sends");
    }
}
