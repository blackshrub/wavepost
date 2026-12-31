//! Messages on disk and the queue that brings them to WhatsApp.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};
use std::time::Duration;

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, Row, params, params_from_iter};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::sync::broadcast;
use tokio::task::JoinSet;
use tokio::time::{Instant, timeout, timeout_at};

use crate::cluster::{self, through::News};
use crate::content::{Content, Extras};
use crate::core::{ApiError, Core, Line, STATUS, Settings, now, recipient};
use crate::engine::{Link, Outgoing, Quote, SendFailure};
use crate::guard;
use crate::health::Counts;
use crate::inbox::{self, Reaction};
use crate::limits::{self, Bound, WAITS};
use crate::ops::numbers::{Incident, NewChatDay, NewChats};
use crate::ops::types::{Address, Key, Media, Origin};
use crate::ops::whatsapp::{ChannelRaw, CommunityGroups, GroupGet};
use crate::{convert, other_way, people, preview, rules, webhook};

pub const FAILED: i64 = -1;
pub const QUEUED: i64 = 0;
pub const SENDING: i64 = 1;
pub const ACCEPTED: i64 = 2;
pub const DELIVERED: i64 = 3;
pub const READ: i64 = 4;

const BATCH: i64 = 64;
const MAX_ATTEMPTS: i64 = 6;
/// Chats that are served at the same moment. One slow upload then holds up its own chat only.
const CHATS_AT_ONCE: usize = 16;
/// Chats that show "typing" for a while need nothing else, so more of them fit.
const CHATS_TYPING: usize = 200;
const MOST_TYPING: u32 = 60;
/// An answer goes out at any hour: to someone who wrote within this time.
const TALKING: i64 = 86_400;
/// Why a message waits for the morning.
const CLOSED: &str = "OUTSIDE_SEND_HOURS";
const YEAR: i64 = 366 * 86_400;

pub fn state_name(state: i64) -> &'static str {
    match state {
        FAILED => "failed",
        QUEUED => "queued",
        SENDING => "sending",
        ACCEPTED => "accepted",
        DELIVERED => "delivered",
        _ => "read",
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Message {
    pub id: String,
    pub device_id: String,
    pub chat: String,
    /// WhatsApp's hidden id of the person in this chat, when it is known. Only on one message at a time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_lid: Option<String>,
    pub sender: Option<String>,
    pub from_me: bool,
    /// What it was written on, as far as its id tells: `android`, `iphone`, `web` or `desktop`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub written_on: Option<&'static str>,
    /// The type of `content`, such as `text`, `image` or `poll`.
    pub kind: String,
    /// The text, the caption or the question.
    pub text: Option<String>,
    /// Everything in the message, in the shape the send operations take.
    pub content: Option<Content>,
    pub reply_to: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mentions: Vec<Address>,
    /// For a received message: the ad, the album or the message it came from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<Origin>,
    /// `queued`, `sending`, `accepted`, `delivered`, `read` or `failed`.
    pub state: &'static str,
    pub error_code: Option<String>,
    pub error: Option<String>,
    /// The device that carried it, when it went another way than through this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    /// Your own data from the request that sent it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_at: Option<i64>,
    /// Set when it was deleted for everyone. Its content is gone then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<i64>,
    /// The messages of an album.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<String>,
    /// For a status: how many people it was sent to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience: Option<usize>,
    /// Who reacted to it, and with what.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reactions: Vec<Reaction>,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(skip)]
    pub seq: i64,
}

pub const MESSAGE: &str = "id, device_id, chat, sender, from_me, kind, body, state, error_code, error, created_at, \
    updated_at, seq, content, reply_to, metadata, send_at, edited_at, deleted_at, extras";

fn from_json<T: serde::de::DeserializeOwned>(text: Option<String>) -> Option<T> {
    text.and_then(|t| serde_json::from_str(&t).ok())
}

/// Each of WhatsApp's programs makes its ids in its own way.
pub(crate) fn written_on(id: &str) -> Option<&'static str> {
    if !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    match (id.get(..2)?, id.len()) {
        ("3A", 20) => Some("iphone"),
        ("3E", 22) => Some("web"),
        ("3F", _) | (_, 18) => Some("desktop"),
        (_, 21 | 32) => Some("android"),
        _ => None,
    }
}

pub fn message(r: &Row) -> rusqlite::Result<Message> {
    let extras = from_json::<Extras>(r.get(19)?).unwrap_or_default();
    let id: String = r.get(0)?;
    Ok(Message {
        written_on: written_on(&id),
        id,
        device_id: r.get(1)?,
        chat: r.get(2)?,
        chat_lid: None,
        sender: r.get(3)?,
        from_me: r.get(4)?,
        kind: r.get(5)?,
        text: r.get(6)?,
        state: state_name(r.get(7)?),
        error_code: r.get(8)?,
        error: r.get(9)?,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
        seq: r.get(12)?,
        content: from_json(r.get(13)?),
        reply_to: r.get(14)?,
        metadata: from_json(r.get(15)?),
        send_at: r.get(16)?,
        edited_at: r.get(17)?,
        deleted_at: r.get(18)?,
        audience: Some(extras.audience.len()).filter(|people| *people > 0),
        mentions: extras.mentions,
        origin: extras.origin,
        via: extras.via,
        parts: Vec::new(),
        reactions: Vec::new(),
    })
}

#[derive(Debug)]
pub struct NewMessage {
    /// The caller's own id for it.
    pub id: Option<String>,
    pub device: String,
    pub chat: String,
    pub content: Content,
    pub extras: Extras,
    pub reply_to: Option<String>,
    pub idempotency_key: Option<String>,
    pub send_at: Option<i64>,
    pub metadata: Option<Value>,
}

pub fn new_message_id() -> String {
    let random = uuid::Uuid::new_v4().simple().to_string().to_uppercase();
    format!("3EB0{}", &random[..18])
}

fn json_text(value: &impl Serialize) -> Result<String, ApiError> {
    serde_json::to_string(value).map_err(|e| anyhow::Error::from(e).into())
}

/// A row that is ready to be written.
struct Fresh {
    id: String,
    kind: String,
    text: Option<String>,
    content: String,
    extras: String,
}

impl Fresh {
    fn of(id: String, content: &Content, extras: &Extras) -> Result<Self, ApiError> {
        let text = content.text().map(str::to_owned);
        Ok(Self { id, kind: content.kind().into(), text, content: json_text(content)?, extras: json_text(extras)? })
    }
}

fn reused() -> ApiError {
    let text = "This idempotency key was already used for a different message.";
    ApiError::new(409, "IDEMPOTENCY_KEY_REUSED", text)
}

/// The messages that wait or are on their way. Without the name SQLite may take an index with all messages of the number.
/// The time of a new message. The clock here may be a little behind the one of WhatsApp, and an answer still stands below
/// its question.
const BELOW: &str = "max(?13, coalesce((SELECT max(created_at) FROM messages
    WHERE device_id = ?2 AND chat = ?3 AND created_at <= ?13 + 60), 0))";

pub(crate) const WAITING: &str = "messages INDEXED BY messages_queue";

/// The kinds of messages that carry a file.
pub(crate) const WITH_FILES: [&str; 8] =
    ["image", "video", "gif", "video_note", "voice", "audio", "document", "sticker"];

/// How far a message got.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Failed,
    Queued,
    Sending,
    Accepted,
    Delivered,
    Read,
}

impl State {
    const fn code(self) -> i64 {
        match self {
            Self::Failed => FAILED,
            Self::Queued => QUEUED,
            Self::Sending => SENDING,
            Self::Accepted => ACCEPTED,
            Self::Delivered => DELIVERED,
            Self::Read => READ,
        }
    }
}

/// Which messages to list.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Which {
    #[schemars(with = "Option<Address>")]
    #[serde(deserialize_with = "address_text")]
    pub chat: Option<String>,
    /// Continue from `next_before` of the page you have.
    pub before: Option<i64>,
    /// 1 to 200, 50 when left out.
    pub limit: Option<i64>,
    /// Skip this many. `before` is faster on long lists.
    pub offset: i64,
    /// Only messages this number sent, or only messages it received.
    pub from_me: Option<bool>,
    /// Only messages this number sent that got exactly this far.
    pub state: Option<State>,
    /// Only pictures, videos, sounds, documents and stickers.
    pub with_files: bool,
    /// Only these kinds, such as `text`, `image`, `video`, `voice`, `document`, `location`, `contact` or `poll`.
    pub kinds: Vec<String>,
    /// Only messages with a link in them.
    pub with_links: bool,
    /// Only starred messages.
    pub starred: bool,
    /// Only what this person wrote, in a group for example.
    #[schemars(with = "Option<Address>")]
    #[serde(deserialize_with = "address_text")]
    pub sender: Option<String>,
    /// Unix seconds.
    pub since: Option<i64>,
    /// Unix seconds.
    pub until: Option<i64>,
    /// Words in the text.
    pub query: Option<String>,
    /// Also count all messages that fit.
    pub count: bool,
}

fn add_reactions(c: &Connection, device: rusqlite::types::Value, rows: &mut [Message]) -> rusqlite::Result<()> {
    let ids = json!(rows.iter().map(|m| &m.id).collect::<Vec<_>>()).to_string();
    let sql = "SELECT message, sender, emoji, at FROM reactions
        WHERE device_id = ?1 AND emoji <> '' AND message IN (SELECT value FROM json_each(?2)) ORDER BY at, sender";
    let mut found = c.prepare_cached(sql)?;
    let mut each = found.query(params![device, ids])?;
    while let Some(r) = each.next()? {
        let id: String = r.get(0)?;
        if let Some(m) = rows.iter_mut().find(|m| m.id == id) {
            m.reactions.push(Reaction { sender: r.get(1)?, emoji: r.get(2)?, at: r.get(3)? });
        }
    }
    Ok(())
}

#[derive(Debug, Default, Serialize, JsonSchema)]
pub struct Found {
    pub messages: Vec<Message>,
    pub next_before: Option<i64>,
    /// Only when you asked to count.
    pub total: Option<i64>,
    /// The names that are known of the chats and senders in this answer.
    pub names: BTreeMap<String, String>,
}

/// The name to show for each chat and sender of `rows`, for those that have one.
pub(crate) fn names(c: &Connection, device: &str, rows: &[Message]) -> rusqlite::Result<BTreeMap<String, String>> {
    let of = |m: &Message| [Some(m.chat.clone()), m.sender.clone()];
    let ids: BTreeSet<String> = rows.iter().flat_map(of).flatten().collect();
    names_of(c, device, &json!(ids).to_string())
}

/// The name to show for each of these addresses, given as a list in JSON.
pub(crate) fn names_of(c: &Connection, device: &str, ids: &str) -> rusqlite::Result<BTreeMap<String, String>> {
    // The outer SELECT is needed: beside `chats`, "name IS NOT NULL" would ask for the column chats.name.
    let sql = "SELECT id, shown FROM (SELECT j.value AS id, coalesce(p.saved_name, c.name, p.own_name) AS shown
        FROM json_each(?2) j LEFT JOIN people p ON p.device_id = ?1 AND p.id = j.value
        LEFT JOIN chats c ON c.device_id = ?1 AND c.chat = j.value) WHERE shown IS NOT NULL";
    c.prepare_cached(sql)?.query_map([device, ids], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
}

fn address_text<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<Address>::deserialize(d)?.map(|a| a.0))
}

impl Core {
    /// Puts a message on disk and returns. The device's worker takes it from there.
    pub async fn send(&self, new: NewMessage) -> Result<Message, ApiError> {
        self.send_by(None, new).await
    }

    /// Nobody can read what goes to the address of a community itself, and WhatsApp does not say so. Asked only
    /// before the first message to a group that never wrote here.
    async fn no_community(&self, device: &str, chat: &str) -> Result<(), ApiError> {
        let sql = "SELECT EXISTS (SELECT 1 FROM messages WHERE device_id = ?1 AND chat = ?2)";
        if self.store.read_now(|c| c.prepare_cached(sql)?.query_row([device, chat], |r| r.get(0)))? {
            return Ok(());
        }
        let group = Address(chat.to_owned());
        let asked = timeout(Duration::from_secs(5), self.act(device, GroupGet { group: group.clone() })).await;
        // Without an answer the message goes its usual way.
        if !matches!(&asked, Ok(Ok(found)) if found.is_community) {
            return Ok(());
        }
        let inside = self.act(device, CommunityGroups { community: group }).await.unwrap_or_default();
        let mut text = "This is the address of a community, which has no chat of its own.".to_owned();
        if let Some(place) = inside.iter().find(|g| g.is_announcement_group) {
            text += &format!(" Its announcement group is {}.", place.id);
        }
        Err(ApiError::new(422, "COMMUNITY_ADDRESS", text))
    }

    /// The same for a caller, within the limits of its key.
    pub async fn send_by(&self, by: Option<Arc<Bound>>, new: NewMessage) -> Result<Message, ApiError> {
        self.send_when(by, new, None).await
    }

    pub(crate) async fn send_when(
        &self,
        by: Option<Arc<Bound>>,
        mut new: NewMessage,
        due: Option<crate::schedule::Due>,
    ) -> Result<Message, ApiError> {
        let line = self.line(&new.device)?;
        let asked_for = recipient(&new.chat)?;
        let named = self.person_behind(&new.device, &asked_for).await?;
        let chat = self.true_number(&new.device, named.clone()).await;
        new.content.check()?;
        self.fits_way(&new.device, &chat, &new.content)?;
        let group = chat.ends_with("@g.us");
        if new.extras.mention_all && !group {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "mention_all: only a group has everyone to mention."));
        }
        if new.extras.typing_seconds.is_some_and(|s| s > MOST_TYPING) {
            let text = format!("typing_seconds: at most {MOST_TYPING}.");
            return Err(ApiError::new(400, "VALIDATION_ERROR", text));
        }
        if new.extras.group_status && !group {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "group: the address of a group ends in @g.us."));
        }
        if (chat == STATUS || new.extras.group_status) && !new.content.fits_status() {
            let text = "A status update is a text, a link, an image, a video or a voice note.";
            return Err(ApiError::new(422, "NOT_FOR_STATUS", text));
        }
        if new.send_at.is_some_and(|at| at > now() + YEAR) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "send_at: at most one year from now."));
        }
        // The request as it came. Files get their stored form later, which can differ for the same request.
        let asked = json_text(&(&chat, &new.content, &new.extras, &new.reply_to, new.send_at))?;
        let asked: Vec<u8> = Sha256::digest(asked.as_bytes()).to_vec();
        if let Some(key) = new.idempotency_key.as_deref()
            && let Some(earlier) = self.sent_before(&new.device, key, &asked)?
        {
            return Ok(earlier);
        }
        if let Some(by) = &by {
            by.allows(&[&asked_for, &named], new.send_at.unwrap_or_else(now))?;
        }
        if chat == STATUS && new.extras.audience.is_empty() {
            new.extras.audience = self.audience(&new.device).await?;
            if new.extras.audience.is_empty() {
                let text = "Nobody would see this status: the address book is empty. Name people in \"audience\".";
                return Err(ApiError::new(422, "NO_AUDIENCE", text));
            }
        }
        if group {
            self.no_community(&new.device, &chat).await?;
        }
        if let Content::Text { link_preview, .. } = &mut new.content
            && !*link_preview
        {
            *link_preview = self.device_settings(&new.device)?.link_previews;
        }
        convert::prepare(&self.media, &mut new.content).await?;
        preview::fill(&self.media, &mut new.content).await?;
        if new.extras.group_status
            || matches!(new.content, Content::Poll { .. } | Content::Quiz { .. } | Content::Event { .. })
        {
            let random = [uuid::Uuid::new_v4(), uuid::Uuid::new_v4()];
            new.extras.secret = Some(random.map(|r| r.simple().to_string()).concat());
        }
        let by_person = new.extras.by_person;
        let first = match new.id.take() {
            Some(id) => self.unused(&new, id)?,
            None => new_message_id(),
        };
        let mut rows = vec![Fresh::of(first.clone(), &new.content, &new.extras)?];
        if let Content::Album { items } = &new.content {
            for (index, item) in items.iter().enumerate() {
                let (file, caption) = (item.file.clone(), item.caption.clone());
                let one = if file.mime.as_deref().is_some_and(|m| m.starts_with("video/")) {
                    Content::Video { file, caption, view_once: false, compress: false }
                } else {
                    Content::Image { file, caption, view_once: false, compress: false }
                };
                let extras = Extras { album: Some((first.clone(), index as u32)), ..new.extras.clone() };
                rows.push(Fresh::of(new_message_id(), &one, &extras)?);
            }
        }
        let parts: Vec<String> = rows[1..].iter().map(|r| r.id.clone()).collect();
        let metadata = new.metadata.as_ref().map(json_text).transpose()?;
        let (device, key, asked_) = (new.device.clone(), new.idempotency_key.clone(), asked.clone());
        let (bound, hooks) = (by.clone(), self.webhooks.clone());
        let saved = self
            .store
            .write(move |c| {
                if let Some(key) = &new.idempotency_key {
                    let sql = format!("SELECT {MESSAGE} FROM messages WHERE device_id = ?1 AND idempotency_key = ?2");
                    let earlier = c.prepare_cached(&sql)?.query_row([&new.device, key], message).optional()?;
                    if let Some(earlier) = earlier {
                        return Ok(Some(earlier));
                    }
                }
                // Preparing files or checking a number can take long enough for a cancellation or a reply.
                if let Some(due) = due
                    && !due(c)?
                {
                    return Ok(None);
                }
                let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
                if let Some(by) = &bound
                    && !by.count(c, &new.device, &ids)?
                {
                    return Ok(None);
                }
                let not_before = bound.as_ref().map_or(new.send_at.unwrap_or(0), |by| by.not_before(new.send_at));
                let asks = bound.as_ref().filter(|by| by.limits.approval);
                let why = asks.map(|_| "A person has to approve this message first.");
                let sql = format!(
                    "INSERT INTO messages (id, device_id, chat, from_me, kind, body, content, extras, reply_to, state,
                        idempotency_key, request_hash, metadata, send_at, not_before, created_at, updated_at,
                        error_code, error, seq)
                     VALUES (?1, ?2, ?3, 1, ?4, ?5, ?6, ?7, ?8, 0, ?9, ?10, ?11, ?12, ?14, {BELOW}, ?13, ?15, ?16, ?17)
                     RETURNING {MESSAGE}"
                );
                let mut saved = None;
                for row in rows {
                    let is_first = saved.is_none();
                    let one = c.prepare_cached(&sql)?.query_row(
                        params![
                            row.id,
                            new.device,
                            chat,
                            row.kind,
                            row.text,
                            row.content,
                            row.extras,
                            new.reply_to,
                            new.idempotency_key.as_ref().filter(|_| is_first),
                            is_first.then_some(&asked_),
                            metadata,
                            new.send_at,
                            now(),
                            not_before,
                            why.map(|_| WAITS),
                            why,
                            cluster::next_number(c, "messages")?
                        ],
                        message,
                    )?;
                    saved.get_or_insert(one);
                }
                let saved = saved.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
                if let Some(by) = asks {
                    limits::ask(c, &hooks, by, &saved)?;
                }
                Ok(Some(saved))
            })
            .await?;
        let Some(mut saved) = saved else {
            return Err(by.map_or_else(crate::schedule::changed, |by| by.full()));
        };
        if saved.id == first {
            saved.parts = parts;
        } else if let Some(key) = key {
            // Another request with this key was faster.
            return self.sent_before(&device, &key, &asked)?.ok_or_else(reused);
        }
        line.wake.notify_one();
        if by_person && saved.id == first {
            let words = saved.text.as_deref().unwrap_or_default();
            if let Err(e) = self.person_wrote(&device, &saved.chat, words, now()).await {
                tracing::warn!(device, error = e.message, "the bots were not told that a person wrote");
            }
        }
        saved.chat_lid = self.lid_of(&device, &saved.chat)?;
        Ok(saved)
    }

    fn sent_before(&self, device: &str, key: &str, asked: &[u8]) -> Result<Option<Message>, ApiError> {
        let sql = format!("SELECT {MESSAGE}, request_hash FROM messages WHERE device_id = ?1 AND idempotency_key = ?2");
        let found = self.store.read_now(|c| {
            let read = |r: &Row| Ok((message(r)?, r.get::<_, Option<Vec<u8>>>(20)?));
            c.prepare_cached(&sql)?.query_row([device, key], read).optional()
        })?;
        match found {
            Some((_, hash)) if hash.as_deref() != Some(asked) => Err(reused()),
            other => Ok(other.map(|(message, _)| message)),
        }
    }

    pub async fn message(&self, device: &str, id: &str) -> Result<Message, ApiError> {
        let sql = format!("SELECT {MESSAGE} FROM messages WHERE device_id = ?1 AND id = ?2");
        let found = self.store.read_now(|c| c.prepare_cached(&sql)?.query_row([device, id], message).optional())?;
        let mut found =
            found.ok_or_else(|| ApiError::new(404, "MESSAGE_NOT_FOUND", format!("There is no message \"{id}\".")))?;
        found.chat_lid = self.lid_of(device, &found.chat)?;
        Ok(found)
    }

    /// WhatsApp's own form of a message, when it is kept.
    /// An id the caller brought along. It has to look like the ones WhatsApp's own web program makes.
    fn unused(&self, new: &NewMessage, id: String) -> Result<String, ApiError> {
        let hex = |rest: &str| rest.len() == 18 && rest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'A'..=b'F'));
        if !id.strip_prefix("3EB0").is_some_and(hex) {
            let text = "id: use one that messages.new_id made: 3EB0 and 18 more characters from 0 to 9 and A to F.";
            return Err(ApiError::new(400, "VALIDATION_ERROR", text));
        }
        let sql = "SELECT idempotency_key FROM messages WHERE device_id = ?1 AND id = ?2";
        let taken: Option<Option<String>> =
            self.store.read_now(|c| c.prepare_cached(sql)?.query_row([&new.device, &id], |r| r.get(0)).optional())?;
        // The same request once more gets the message it made the first time.
        if taken.is_some_and(|key| key.is_none() || key != new.idempotency_key) {
            return Err(ApiError::new(409, "ID_TAKEN", "id: there is a message with this id already."));
        }
        Ok(id)
    }

    pub fn raw_message(&self, device: &str, id: &str) -> Result<Option<Vec<u8>>, ApiError> {
        let sql = "SELECT raw FROM messages WHERE device_id = ?1 AND id = ?2";
        let raw = self.store.read_now(|c| c.prepare_cached(sql)?.query_row([device, id], |r| r.get(0)).optional())?;
        Ok(raw.flatten())
    }

    /// The message in WhatsApp's own form, as JSON.
    pub fn whole_message(&self, device: &str, id: &str) -> Result<Option<serde_json::Value>, ApiError> {
        let raw = self.raw_message(device, id)?;
        // A number on the official API has Meta's form, which is JSON already.
        Ok(raw.as_deref().and_then(|raw| {
            serde_json::from_slice(raw).ok().filter(serde_json::Value::is_object).or_else(|| crate::form::read(raw))
        }))
    }

    /// Newest first. `before` is the cursor returned with the previous page.
    pub async fn messages(&self, device: &str, which: Which) -> Result<Found, ApiError> {
        let limit = which.limit.unwrap_or(50).clamp(1, 200);
        // Only the conditions that were asked for, so that each question can use the index that fits it.
        let mut values: Vec<rusqlite::types::Value> = vec![device.to_owned().into()];
        let mut fits = String::from("device_id = ?1");
        let (mut from, mut row, mut order) = ("messages", "seq", "created_at DESC, seq DESC");
        // The time of the last message on the page before. When that one is gone, its neighbour stands in for it.
        let mut below = "(created_at, seq) < (coalesce((SELECT created_at FROM messages WHERE seq = ?),
            (SELECT created_at FROM messages WHERE device_id = :own AND seq < ? ORDER BY seq DESC LIMIT 1), 0), ?)";
        if let Some(state) = which.state {
            // The small indexes of waiting and of failed messages are only allowed for a question with their own words.
            let mut waits = "";
            match state {
                State::Queued | State::Sending => (from, waits) = (WAITING, " AND state IN (0, 1)"),
                State::Failed => from = "messages INDEXED BY messages_refused",
                _ => {}
            }
            fits.push_str(&format!(" AND from_me = 1{waits} AND state = {}", state.code()));
        }
        let mut and = |condition: &str, value: rusqlite::types::Value| {
            values.push(value);
            fits.push_str(" AND ");
            fits.push_str(&condition.replace('?', &format!("?{}", values.len())));
        };
        if let Some(chat) = which.chat {
            and("chat = ?", self.known_as(device, chat)?.into());
        }
        if let Some(mine) = which.from_me {
            and("from_me = ?", i64::from(mine).into());
        }
        if let Some(since) = which.since {
            and("created_at >= ?", since.into());
        }
        if let Some(until) = which.until {
            and("created_at <= ?", until.into());
        }
        if which.with_files {
            and("kind IN (SELECT value FROM json_each(?))", json!(WITH_FILES).to_string().into());
        }
        if !which.kinds.is_empty() {
            and("kind IN (SELECT value FROM json_each(?))", json!(which.kinds).to_string().into());
        }
        if which.starred {
            and("id IN (SELECT message FROM stars WHERE device_id = ?)", device.to_owned().into());
        }
        if let Some(sender) = which.sender {
            let ids = json!(self.ids_of(device, &sender)?);
            and("sender IN (SELECT value FROM json_each(?))", ids.to_string().into());
        }
        // An address is written with one of these words, and the search index has every word.
        let links = which.with_links.then_some("(\"http\" OR \"https\" OR \"www\")");
        let query = which.query.as_deref().map(people::words).filter(|q| !q.is_empty());
        let query = [query.as_deref(), links].into_iter().flatten().collect::<Vec<_>>().join(" AND ");
        if !query.is_empty() {
            // The search index gives its rows in the order of arrival, so a common word stops at the end of the page.
            (from, row) = ("words CROSS JOIN messages ON seq = words.rowid", "words.rowid");
            (order, below) = ("words.rowid DESC", "words.rowid < ?");
            and("words MATCH ?", query.into());
        }
        let count = which.count.then(|| (format!("SELECT count(*) FROM {from} WHERE {fits}"), values.clone()));
        let mut and = |condition: &str, value: i64| {
            values.push(value.into());
            fits.push_str(&condition.replace('?', &format!("?{}", values.len())));
        };
        if let Some(before) = which.before {
            and(&format!(" AND {below}"), before);
        }
        and(&format!(" ORDER BY {order} LIMIT ?"), limit);
        and(" OFFSET ?", which.offset.max(0));
        let fits = fits.replace(":own", "?1");
        // The page is found by numbers alone. Only its own messages are read in full.
        let sql = format!(
            "SELECT {MESSAGE} FROM messages WHERE seq IN (SELECT {row} FROM {from} WHERE {fits}) ORDER BY {}",
            order.replace("words.rowid", "seq")
        );
        let own = device.to_owned();
        let read = move |c: &Connection| {
            let mut found = c.prepare_cached(&sql)?;
            let mut rows =
                found.query_map(params_from_iter(values), message)?.collect::<rusqlite::Result<Vec<Message>>>()?;
            add_reactions(c, own.clone().into(), &mut rows)?;
            let names = names(c, &own, &rows)?;
            let total = match count {
                Some((sql, values)) => Some(c.prepare_cached(&sql)?.query_row(params_from_iter(values), |r| r.get(0))?),
                None => None,
            };
            Ok((rows, total, names))
        };
        let (mut rows, total, names) = self.store.read(read).await?;
        rows.iter_mut().filter_map(|m| m.content.as_mut()).for_each(Content::lighten);
        let next_before = (rows.len() as i64 == limit).then(|| rows.last().map(|m| m.seq)).flatten();
        Ok(Found { messages: rows, next_before, total, names })
    }

    /// The same over several numbers. The places in the list are the same for all of them, so one cursor is enough.
    pub async fn messages_of_all(&self, devices: &[String], which: &Which) -> Result<Found, ApiError> {
        let limit = which.limit.unwrap_or(50).clamp(1, 200);
        let mut all = Found::default();
        for device in devices {
            let found = self.messages(device, Which { limit: Some(limit), offset: 0, ..which.clone() }).await?;
            all.messages.extend(found.messages);
            all.names.extend(found.names);
            all.total = found.total.map(|n| n + all.total.unwrap_or_default());
        }
        // A search comes in the order of arrival, and a plain list by time.
        if which.with_links || which.query.as_deref().is_some_and(|q| !q.trim().is_empty()) {
            all.messages.sort_by_key(|m| std::cmp::Reverse(m.seq));
        } else {
            all.messages.sort_by_key(|m| std::cmp::Reverse((m.created_at, m.seq)));
        }
        let more = all.messages.len() as i64 >= limit;
        all.messages.truncate(usize::try_from(limit).unwrap_or(50));
        all.next_before = all.messages.last().map(|m| m.seq).filter(|_| more);
        Ok(all)
    }

    /// Remembers which messages are starred, so that they can be listed.
    pub(crate) async fn star(&self, device: &str, id: &str, on: bool) -> anyhow::Result<()> {
        let sql = if on {
            "INSERT OR IGNORE INTO stars VALUES (?1, ?2)"
        } else {
            "DELETE FROM stars WHERE device_id = ?1 AND message = ?2"
        };
        let row = [device.to_owned(), id.to_owned()];
        self.store.write(move |c| c.prepare_cached(sql)?.execute(row).map(drop)).await
    }

    /// Takes back a message that is still waiting.
    pub async fn cancel(&self, device: &str, id: &str) -> Result<Message, ApiError> {
        let current = self.message(device, id).await?;
        let (row, wanted) = (device.to_owned(), id.to_owned());
        let hooks = self.webhooks.clone();
        let done = self
            .store
            .write(move |c| {
                let changed = c.execute(
                    &format!(
                        "UPDATE {WAITING} SET state = -1, error_code = 'CANCELLED', error = 'Cancelled before it was sent.',
                            updated_at = ?3
                         WHERE device_id = ?1 AND from_me = 1 AND state IN (0, 1) AND state = 0
                            AND (id = ?2 OR iif(json_valid(extras), extras ->> '$.album[0]', NULL) = ?2)"
                    ),
                    params![row, wanted, now()],
                )?;
                if changed > 0 {
                    crate::follow_up::settle(c, &hooks, &row, &wanted)?;
                }
                Ok(changed)
            })
            .await?;
        if done == 0 {
            let text = format!("This message is {} and can no longer be cancelled.", current.state);
            return Err(ApiError::new(409, "ALREADY_SENT", text));
        }
        self.tell("message.state", device, vec![id.into()], json!({ "state": "failed", "error_code": "CANCELLED" }));
        self.hooks_due.notify_one();
        self.message(device, id).await
    }

    /// The file of a message, fetched from WhatsApp the first time someone asks for it. Whoever asks meanwhile waits for it.
    pub async fn message_file(&self, device: &str, id: &str) -> Result<Media, ApiError> {
        let turn = self.media.turn(device, id);
        let _turn = turn.lock().await;
        let mut found = self.message(device, id).await?;
        let none = || ApiError::new(404, "NO_FILE", "This message has no file.");
        let mut media = found.content.as_ref().and_then(Content::file).cloned().ok_or_else(none)?;
        if let Some(id) = &media.id
            && let Some(path) = self.media.here(id).await?
        {
            media.file = Some(path);
            return Ok(media);
        }
        if !found.from_me && self.device_settings(device)?.refuses(media.name.as_deref(), media.mime.as_deref()) {
            let text = "This kind of file is refused in the settings of the device.";
            return Err(ApiError::new(403, "FILE_REFUSED", text));
        }
        let raw = self.raw_message(device, id)?.ok_or_else(none)?;
        let of = Key { chat: found.chat.clone(), id: id.into(), sender: found.sender.clone(), from_me: found.from_me };
        let stored = self.fetch(device, &raw, Some(of)).await?;
        media.file = self.media.path(&stored);
        media.id = Some(stored.clone());
        if let Some(content) = &mut found.content {
            if let Some(file) = content.files().into_iter().next() {
                file.id = Some(stored);
            }
            let (row, id, content) = (device.to_owned(), id.to_owned(), json_text(content)?);
            let sql = "UPDATE messages SET content = ?3 WHERE device_id = ?1 AND id = ?2";
            self.store.write(move |c| c.execute(sql, [row, id, content])).await?;
        }
        Ok(media)
    }

    /// Fetches the files of the last days that are wanted before anybody opens them. A file that fails is tried again when
    /// the number connects or the next file arrives.
    pub(crate) async fn fetch_ahead(&self, device: &str) {
        let Ok(line) = self.line(device) else { return };
        let _one = line.fetching.lock().await;
        let most = self.device_settings(device).map_or(0, |s| s.fetch_files_mb);
        if most == 0 {
            return;
        }
        let find = "SELECT id FROM messages WHERE device_id = ?1 AND seq > (SELECT max(seq) - 5000 FROM messages)
            AND created_at > ?2 AND raw IS NOT NULL AND kind IN (SELECT value FROM json_each(?3))
            AND json_extract(content, '$.file.id') IS NULL
            AND coalesce(json_extract(content, '$.file.facts.size'), 0) <= ?4 ORDER BY seq DESC LIMIT 500";
        let (row, kinds) = (device.to_owned(), json!(WITH_FILES).to_string());
        let waiting = self.store.read(move |c| {
            let mut sql = c.prepare_cached(find)?;
            let ids =
                sql.query_map(params![row, now() - 3 * 86_400, kinds, i64::from(most) * 1_048_576], |r| r.get(0))?;
            ids.collect::<rusqlite::Result<Vec<String>>>()
        });
        for id in waiting.await.unwrap_or_default() {
            if let Err(e) = self.message_file(device, &id).await
                && e.code != "FILE_REFUSED"
            {
                tracing::warn!(device, message = id, error = e.message, "a file could not be fetched ahead");
            }
        }
    }

    /// Brings the file of a message from WhatsApp into the media store.
    async fn fetch(&self, device: &str, raw: &[u8], of: Option<Key>) -> Result<String, ApiError> {
        let link = self.online_link(device).await?;
        let part = crate::media::Unfinished(self.media.part());
        link.download(raw, of, part.0.clone()).await?;
        self.media.adopt(part.take()).await
    }

    /// The file behind the keys that stand in a message, which need not be stored here.
    pub(crate) async fn file_behind(&self, device: &str, message: &Value) -> Result<std::path::PathBuf, ApiError> {
        let raw = crate::form::write(message).map_err(|why| ApiError::new(400, "VALIDATION_ERROR", why))?;
        let id = self.fetch(device, &raw, None).await?;
        self.media.path(&id).ok_or_else(|| ApiError::new(404, "MEDIA_NOT_FOUND", "The file is gone."))
    }

    /// The file of a message in a channel, which need not be stored here.
    pub async fn channel_file(&self, device: &str, channel: Address, server_id: u64) -> Result<Media, ApiError> {
        let found = self.act(device, ChannelRaw { channel, server_id }).await?;
        let id = self.fetch(device, &found.raw, None).await?;
        Ok(Media { file: self.media.path(&id), id: Some(id), name: found.name, mime: found.mime, ..Media::default() })
    }

    /// Waits until WhatsApp accepted or refused the message, or until `wait` is over.
    pub async fn settle(&self, device: &str, id: &str, wait: Duration) -> Result<Message, ApiError> {
        let mut notices = self.subscribe();
        let deadline = Instant::now() + wait;
        loop {
            let current = self.message(device, id).await?;
            if !matches!(current.state, "queued" | "sending") {
                return Ok(current);
            }
            loop {
                match timeout_at(deadline, notices.recv()).await {
                    Err(_) | Ok(Err(broadcast::error::RecvError::Closed)) => return Ok(current),
                    Ok(Ok(n)) if n.device_id != device || !n.ids.iter().any(|i| i == id) => {}
                    Ok(_) => break,
                }
            }
        }
    }

    /// The first confirmation can be the receipt, if it got here before the server's answer.
    /// Store the sent event, the chat and this step together, once. A cancelled message was never handed over.
    pub(crate) fn accept(c: &Connection, hooks: &webhook::Webhooks, device: &str, id: &str) -> rusqlite::Result<bool> {
        let at = now();
        let changed = c
            .prepare_cached(
                "UPDATE messages SET state = ?3, updated_at = ?4, error = NULL, error_code = NULL
             WHERE device_id = ?1 AND id = ?2 AND from_me = 1 AND attempts > 0
                 AND (state IN (0, 1) OR (state = -1 AND error_code IN ('NO_ANSWER', 'CLOUD_NO_ANSWER', 'RESTORED', 'UNREADABLE_MESSAGE')))",
            )?
            .execute(params![device, id, ACCEPTED, at])?;
        if changed == 0 {
            return Ok(false);
        }
        let sql = format!("SELECT {MESSAGE} FROM messages WHERE device_id = ?1 AND id = ?2 AND from_me = 1");
        let m = c.prepare_cached(&sql)?.query_row([device, id], message)?;
        // A mailing answers nobody, so it leaves a chat where it stands in the list.
        let blast = m.metadata.as_ref().is_some_and(|own| !own["blast"].is_null());
        c.prepare_cached(
            "INSERT INTO chats (device_id, chat, first_out_at, last_out_at, last_at)
             SELECT device_id, chat, CASE WHEN NOT json_valid(extras) THEN NULL
                 WHEN extras ->> '$.via' IS NULL THEN ?3 END, ?3, ?3 FROM messages
             WHERE device_id = ?1 AND id = ?2 AND from_me = 1
             ON CONFLICT DO UPDATE SET first_out_at = coalesce(first_out_at, excluded.first_out_at),
                last_out_at = iif(?4 AND last_at IS NOT NULL, last_out_at, ?3), last_at = iif(?4, coalesce(last_at, ?3), ?3)",
        )?.execute(params![device, id, at, blast])?;
        let agent = m.metadata.as_ref().is_some_and(|own| !own["chatwoot"].is_null());
        let mut payload = json!({
            "id": id, "chat_id": m.chat, "is_from_me": true, "timestamp": webhook::rfc3339(at),
            "type": m.kind, "body": m.text, "content": m.content.as_ref().map(inbox::light),
            "replied_to_id": m.reply_to, "metadata": m.metadata,
            "source": if agent { "chatwoot" } else { "api" },
        });
        if let Some(via) = &m.via {
            payload["via"] = via.as_str().into();
        }
        webhook::enqueue(c, hooks, device, "message.sent", &payload)?;
        if payload["metadata"]["follow_up"].is_string() {
            crate::follow_up::settle(c, hooks, device, id)?;
        }
        Ok(true)
    }

    pub(crate) async fn accepted(&self, device: &str, id: String) -> Result<()> {
        let (row, wanted, hooks) = (device.to_owned(), id.clone(), self.webhooks.clone());
        if self.store.write(move |c| Self::accept(c, &hooks, &row, &wanted)).await? {
            self.answered(device, std::slice::from_ref(&id));
            self.tell("message.state", device, vec![id], json!({ "state": state_name(ACCEPTED) }));
            self.hooks_due.notify_one();
        }
        Ok(())
    }

    /// Whoever writes in a chat has read it, when the device is set to say so.
    pub(crate) fn answered(&self, device: &str, ids: &[String]) {
        if let Ok(line) = self.line(device) {
            Counts::add(&line.counts.sent, ids.len());
        }
        if !self.device_settings(device).is_ok_and(|s| s.read_on_answer) {
            return;
        }
        let chat = "SELECT m.chat FROM messages m JOIN chats c ON c.device_id = m.device_id AND c.chat = m.chat
            WHERE m.device_id = ?1 AND m.id = ?2 AND m.from_me = 1 AND c.unread > 0";
        let chats = ids.iter().filter_map(|id| {
            let found =
                self.store.read_now(|c| c.prepare_cached(chat)?.query_row([device, id], |r| r.get(0)).optional());
            found.ok().flatten()
        });
        let chats: std::collections::BTreeSet<String> = chats.collect();
        for chat in chats {
            let (core, device) = (self.arc(), device.to_owned());
            tokio::spawn(async move {
                if let Err(e) = core.has_read(&device, &chat).await {
                    tracing::info!(device, error = e.message, "a chat could not be marked as read");
                }
            });
        }
    }

    pub(crate) async fn fail(&self, device: &str, id: &str, code: &str, reason: &str) -> Result<()> {
        self.fail_from(device, id, code, reason, false).await
    }

    /// The official API takes a message first and says later that it did not go out. That is the only way back from
    /// "accepted".
    pub(crate) async fn fail_late(&self, device: &str, id: &str, code: &str, reason: &str) -> Result<()> {
        let news = News::Failed { id: id.to_owned(), code: code.to_owned(), reason: reason.to_owned() };
        if self.tell_far(device, news)? {
            return Ok(());
        }
        let owner = self.owner_of(device, id)?;
        self.fail_from(owner.as_deref().unwrap_or(device), id, code, reason, true).await
    }

    async fn fail_from(&self, device: &str, id: &str, code: &str, reason: &str, late: bool) -> Result<()> {
        let from = if late {
            "attempts > 0 AND (state IN (0, 1, 2) OR (state = -1 AND error_code IN ('NO_ANSWER', 'CLOUD_NO_ANSWER', 'RESTORED', 'UNREADABLE_MESSAGE')))"
        } else {
            "state IN (0, 1)"
        };
        let (row, wanted, hooks) = (device.to_owned(), id.to_owned(), self.webhooks.clone());
        let (code_, reason_) = (code.to_owned(), reason.to_owned());
        let changed = self
            .store
            .write(move |c| {
                let sql = format!(
                    "UPDATE messages SET state = -1, error_code = ?3, error = ?4, updated_at = ?5
                     WHERE device_id = ?1 AND id = ?2 AND from_me = 1 AND {from}"
                );
                let changed = c.prepare_cached(&sql)?.execute(params![row, wanted, code_, reason_, now()])?;
                if changed > 0 {
                    let payload = json!({ "id": wanted, "error_code": code_, "error": reason_ });
                    webhook::enqueue(c, &hooks, &row, "message.failed", &payload)?;
                    crate::follow_up::settle(c, &hooks, &row, &wanted)?;
                }
                Ok(changed)
            })
            .await?;
        if changed > 0 {
            if let Ok(line) = self.line(device) {
                Counts::add(&line.counts.failed, changed);
            }
            let data = json!({ "state": "failed", "error_code": code, "error": reason });
            self.tell("message.state", device, vec![id.into()], data);
            self.hooks_due.notify_one();
        }
        Ok(())
    }
}

/// Lets go what waits for the sending hours, in one chat or in all.
pub(crate) fn open_hours(c: &Connection, device: &str, chat: Option<&str>) -> rusqlite::Result<usize> {
    c.prepare_cached(
        "UPDATE messages SET not_before = coalesce(send_at, 0), error_code = NULL, error = NULL
         WHERE device_id = ?1 AND from_me = 1 AND state IN (0, 1) AND not_before > 0 AND error_code = ?3
            AND (?2 IS NULL OR chat = ?2)",
    )?
    .execute(params![device, chat, CLOSED])
}

impl Core {
    /// Whom a number wrote to first, day by day.
    pub(crate) async fn new_chats(&self, device: &str, days: u32) -> Result<NewChats, ApiError> {
        let own = self.device_settings(device)?;
        let (row, settings) = (device.to_owned(), self.settings.clone());
        let read = move |c: &Connection| {
            let (minute, per_day) = rules::chosen_limits(c, &row, &own, &settings)?;
            let at = now();
            let linked: Option<i64> =
                c.query_row("SELECT linked_at FROM devices WHERE id = ?1", [&row], |r| r.get(0))?;
            let people = "FROM chats WHERE device_id = ?1 AND first_out_at > ?2
                AND chat NOT LIKE '%@g.us' AND chat NOT LIKE '%@newsletter' AND chat NOT LIKE '%@broadcast'";
            let unanswered = c.query_row(
                &format!("SELECT count(*) {people} AND coalesce(last_in_at, 0) = 0"),
                params![row, at - 86_400],
                |r| r.get(0),
            )?;
            // Somebody who wrote first is no new chat of ours.
            let sql = format!(
                "SELECT date(first_out_at, 'unixepoch') AS day, count(*), count(*) FILTER (WHERE last_in_at >= first_out_at)
                 {people} AND NOT EXISTS (SELECT 1 FROM messages m WHERE m.device_id = ?1 AND m.chat = chats.chat
                    AND m.from_me = 0 AND m.created_at <= first_out_at) GROUP BY day ORDER BY day DESC"
            );
            let days = c
                .prepare(&sql)?
                .query_map(params![row, at - i64::from(days) * 86_400], |r| {
                    Ok(NewChatDay { day: r.get(0)?, started: r.get(1)?, answered: r.get(2)? })
                })?
                .collect::<rusqlite::Result<_>>()?;
            let incidents = c
                .prepare(
                    "SELECT at, coalesce(data ->> 'is_active', 0), data ->> 'ends_at', data ->> 'reason' FROM events
                     WHERE device_id = ?1 AND event GLOB 'device.*' AND event = 'device.reachout_timelock'
                     ORDER BY seq DESC LIMIT 100",
                )?
                .query_map([&row], |r| {
                    Ok(Incident { at: r.get(0)?, held_back: r.get(1)?, ends_at: r.get(2)?, reason: r.get(3)? })
                })?
                .collect::<rusqlite::Result<_>>()?;
            Ok(NewChats {
                unanswered_today: unanswered,
                allowed_per_day: rules::daily_limit(per_day, linked, at),
                allowed_per_minute: minute,
                days,
                incidents,
            })
        };
        Ok(self.store.read(read).await?)
    }
}

/// A short answer into the queue, inside a transaction that is already open.
pub(crate) fn quick_text(c: &Connection, device: &str, chat: &str, text: &str) -> rusqlite::Result<()> {
    let content = json!({ "type": "text", "text": text }).to_string();
    c.prepare_cached(
        "INSERT INTO messages (device_id, id, chat, from_me, kind, body, content, extras, state, created_at, updated_at, seq)
         VALUES (?1, ?2, ?3, 1, 'text', ?4, ?5, '{\"any_hour\":true}', 0, ?6, ?6, ?7)",
    )?
    .execute(params![device, new_message_id(), chat, text, content, now(), cluster::next_number(c, "messages")?])?;
    Ok(())
}

pub(crate) struct Due {
    pub(crate) out: Outgoing,
    pub(crate) attempts: i64,
    pub(crate) seq: i64,
    pub(crate) claimed_at: i64,
}

enum Plan {
    Send(Box<Due>),
    /// Through another device.
    Carry(Box<Due>, String),
    Refuse(String),
    Unreadable(String),
    GiveUp(String, Option<String>),
}

type Claimed = (Vec<(String, Vec<Plan>)>, Option<i64>);

/// Claims the next messages of a device, leaving out chats that are still busy with earlier ones. They are marked on
/// disk before anything is sent. Without a phone only the important ones go, through another device.
fn claim(
    c: &Connection,
    device: &str,
    settings: &Settings,
    busy: &str,
    no_phone: bool,
    slots: usize,
) -> rusqlite::Result<Claimed> {
    let at = now();
    let (blocked, linked_at): (bool, Option<i64>) = c
        .prepare_cached("SELECT coalesce(restricted_until, 0) > ?2, linked_at FROM devices WHERE id = ?1")?
        .query_row(params![device, at], |r| Ok((r.get(0)?, r.get(1)?)))?;
    let own = rules::settings(c, device)?;
    let opens = own.opens(at);
    let (per_minute, per_day) = rules::chosen_limits(c, device, &own, settings)?;
    let per_day = rules::daily_limit(per_day, linked_at, at);
    let (mut new_chats, mut today): (i64, i64) = c
        .prepare_cached(
            "SELECT count(*) FILTER (WHERE first_out_at > ?2), count(*) FROM chats
             WHERE device_id = ?1 AND first_out_at > ?3 AND coalesce(last_in_at, 0) = 0",
        )?
        .query_row(params![device, at - 60, at - 86_400], |r| Ok((r.get(0)?, r.get(1)?)))?;
    // The first outgoing message creates the chat only when confirmed. Count a pending chat once across batches.
    let mut starting = HashSet::<String>::new();
    if !no_phone && (per_minute.is_some() || per_day.is_some()) {
        let sql = "SELECT DISTINCT m.chat FROM messages m INDEXED BY messages_queue
            LEFT JOIN chats k ON k.device_id = m.device_id AND k.chat = m.chat
            WHERE m.device_id = ?1 AND m.from_me = 1 AND m.state IN (0, 1) AND m.state = 1
              AND k.chat IS NULL AND m.chat NOT LIKE '%@g.us' AND m.chat NOT LIKE '%@broadcast'
              AND iif(json_valid(m.extras), m.extras ->> '$.via', NULL) IS NULL";
        starting = c.prepare_cached(sql)?.query_map([device], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        new_chats += starting.len() as i64;
        today += starting.len() as i64;
    }
    let rows: Vec<_> = c
        .prepare_cached(
            "SELECT m.id, m.chat, m.content, m.extras, m.reply_to, m.attempts, m.seq, m.raw,
                coalesce(q.sender, q.chat), q.raw, q.body,
                m.chat NOT LIKE '%@g.us' AND m.chat NOT LIKE '%@broadcast' AND (k.chat IS NULL OR
                    (EXISTS (SELECT 1 FROM carried WHERE device_id = ?1 AND chat = m.chat AND was_new = 1)
                        AND k.first_out_at IS NULL AND k.last_in_at IS NULL)),
                nullif(k.disappearing, 0), coalesce(k.last_in_at, 0)
             FROM messages m LEFT JOIN chats k ON k.device_id = m.device_id AND k.chat = m.chat
             LEFT JOIN messages q ON m.reply_to IS NOT NULL
                AND q.seq = (SELECT seq FROM messages WHERE device_id = m.device_id AND id = m.reply_to LIMIT 1)
             WHERE m.device_id = ?1 AND m.from_me = 1 AND m.state IN (0, 1) AND m.not_before <= ?2
                AND (m.state = 0 OR m.updated_at <= ?3 OR m.error_code = 'TRIED_AGAIN') AND m.chat NOT IN (SELECT value FROM json_each(?5))
                AND m.chat NOT IN (SELECT chat FROM messages WHERE device_id = ?1 AND from_me = 1
                    AND state IN (0, 1) AND not_before > ?2 AND error_code = 'TRIED_AGAIN')
                AND (NOT ?6 OR iif(json_valid(m.extras), m.extras ->> '$.important' AND m.chat LIKE '%@s.whatsapp.net'
                    AND ((m.attempts = 0 AND ?7) OR m.extras ->> '$.via' IS NOT NULL), 0))
             ORDER BY m.seq LIMIT ?4",
        )?
        .query_map(params![device, at, at - settings.answer_within, BATCH, busy, no_phone, own.important_via.is_some()], |r| {
            let (id, chat) = (r.get::<_, String>(0)?, r.get::<_, String>(1)?);
            let extras = r.get::<_, Option<String>>(3)?.map_or(Some(Extras::default()), |s| serde_json::from_str(&s).ok());
            let (Some(content), Some(mut extras)) = (from_json(r.get(2)?), extras) else {
                return Ok(Err((chat, id)));
            };
            let (reply_to, author): (Option<String>, Option<String>) = (r.get(4)?, r.get(8)?);
            let (raw, text) = (r.get(9)?, r.get(10)?);
            // As on a phone: what goes out disappears with the rest of the chat, unless the request says otherwise.
            extras.disappearing_seconds = extras.disappearing_seconds.or(r.get(12)?);
            let out = Outgoing {
                id,
                chat,
                content,
                extras,
                reply: reply_to.zip(author).map(|(id, author)| Quote { id, author, raw, text }),
                raw: r.get(7)?,
            };
            let due = Due { out, attempts: r.get(5)?, seq: r.get(6)?, claimed_at: at };
            Ok(Ok((due, r.get::<_, bool>(11)?, r.get::<_, i64>(13)?)))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut order: Vec<(String, Vec<Plan>)> = Vec::new();
    let mut place: HashMap<String, usize> = HashMap::new();
    for row in rows {
        let chat = match &row {
            Ok((due, ..)) => &due.out.chat,
            Err((chat, _)) => chat,
        };
        if order.len() >= slots && !place.contains_key(chat) {
            continue;
        }
        let mut add = |chat: String, plan| {
            let index = *place.entry(chat.clone()).or_insert_with(|| {
                order.push((chat, Vec::new()));
                order.len() - 1
            });
            order[index].1.push(plan);
        };
        let (mut due, is_new, heard_at) = match row {
            Ok(row) => row,
            Err((chat, id)) => {
                add(chat, Plan::Unreadable(id));
                continue;
            }
        };
        let mut via = due.out.extras.via.clone();
        let may_go = due.out.extras.important && due.attempts == 0 && due.out.chat.ends_with("@s.whatsapp.net");
        if via.is_none()
            && may_go
            && (no_phone || (is_new && blocked))
            && let Some(other) = &own.important_via
            && other_way::note(c, device, &due.out.id, &due.out.chat, other, is_new)?
        {
            via = Some(other.clone());
            due.out.raw = None;
        }
        if no_phone && via.is_none() {
            continue;
        }
        let chat = due.out.chat.clone();
        let wait = |until: i64, code: &str, why: &str| {
            c.prepare_cached("UPDATE messages SET not_before = ?2, error_code = ?3, error = ?4 WHERE seq = ?1")?
                .execute(params![due.seq, until, code, why])
        };
        let plan = if due.attempts >= MAX_ATTEMPTS {
            Plan::GiveUp(due.out.id, via)
        } else if let Some(opens) = opens
            && via.is_none()
            && due.attempts == 0
            && !due.out.extras.any_hour
            && heard_at <= at - TALKING
            && chat != STATUS
        {
            let why = format!(
                "It waits for the sending hours of this number, which begin at {}. An answer or a message with any_hour goes out at once.",
                webhook::rfc3339(opens)
            );
            wait(opens, CLOSED, &why)?;
            continue;
        } else if is_new && blocked && via.is_none() {
            Plan::Refuse(due.out.id)
        } else if is_new
            && via.is_none()
            && due.attempts == 0
            && !starting.contains(&chat)
            && (per_minute.is_some_and(|most| new_chats >= most) || per_day.is_some_and(|most| today >= most))
        {
            // The caller sees why it waits.
            let (pause, code, why) = if per_day.is_some_and(|most| today >= most) {
                let why = "This number has started as many new chats today as its age allows. The message goes out later. \
                    The device setting new_chats_per_day changes this.";
                (600, "NEW_CHATS_TODAY", why)
            } else {
                (15, "NEW_CHATS_PACED", "New chats go out slowly, to keep WhatsApp from restricting this number.")
            };
            wait(at + pause, code, why)?;
            continue;
        } else {
            let counts = i64::from(is_new && due.attempts == 0 && via.is_none() && starting.insert(chat.clone()));
            (new_chats, today) = (new_chats + counts, today + counts);
            c.prepare_cached(
                "UPDATE messages SET state = 1, attempts = attempts + 1, updated_at = ?2, error = NULL, error_code = NULL
                 WHERE seq = ?1",
            )?
                .execute([due.seq, at])?;
            match via {
                Some(via) => Plan::Carry(Box::new(due), via),
                None => Plan::Send(Box::new(due)),
            }
        };
        add(chat, plan);
    }
    let next: Option<i64> = c
        .prepare_cached(
            &format!("SELECT min(CASE WHEN state = 0 OR error_code = 'TRIED_AGAIN' THEN not_before ELSE max(not_before, updated_at + ?2) END) FROM {WAITING}
             WHERE device_id = ?1 AND from_me = 1 AND state IN (0, 1) AND chat NOT IN (SELECT value FROM json_each(?3))
             AND (NOT ?4 OR iif(json_valid(extras), extras ->> '$.via', NULL) IS NOT NULL)
             AND (not_before > ?5 OR chat NOT IN (SELECT chat FROM messages WHERE device_id = ?1 AND from_me = 1
                    AND state IN (0, 1) AND not_before > ?5 AND error_code = 'TRIED_AGAIN'))"),
        )?
        .query_row(params![device, settings.answer_within, busy, no_phone, at], |r| r.get(0))?;
    Ok((order, next))
}

pub(crate) async fn run_queue((core, device, line): (Weak<Core>, String, Weak<Line>)) {
    let mut busy: HashSet<String> = HashSet::new();
    let mut working: JoinSet<String> = JoinSet::new();
    loop {
        let (Some(core), Some(line)) = (core.upgrade(), line.upgrade()) else { return };
        if !core.line(&device).is_ok_and(|current| Arc::ptr_eq(&line, &current)) {
            return;
        }
        let mut pause = Duration::from_secs(30);
        let interrupted = line.interrupted.subscribe();
        let link = line.link.lock().await.clone();
        let typing = line.typers.load(Ordering::Relaxed);
        let free = CHATS_TYPING
            .saturating_sub(working.len())
            .min(CHATS_AT_ONCE.saturating_sub(working.len().saturating_sub(typing)));
        let link = link.filter(|_| line.online.load(Ordering::Relaxed));
        // A cut that ends by itself keeps the messages here. A phone that is logged out does not come back alone.
        let no_phone =
            link.is_none() && !line.pairing.load(Ordering::Relaxed) && !core.is_linked(&device).unwrap_or(true);
        if free > 0 && !line.stopped.load(Ordering::Relaxed) && (link.is_some() || no_phone) {
            let (row, settings) = (device.clone(), core.settings.clone());
            let taken = serde_json::to_string(&busy).unwrap_or_else(|_| "[]".into());
            match core.store.write(move |c| claim(c, &row, &settings, &taken, no_phone, free)).await {
                Ok((chats, next)) => {
                    if let Some(at) = next {
                        pause = Duration::from_secs((at - now()).clamp(0, 30) as u64).max(Duration::from_millis(20));
                    }
                    for (chat, plans) in chats {
                        busy.insert(chat.clone());
                        let (core, device, link) = (core.clone(), device.clone(), link.clone());
                        let mut interrupted = interrupted.clone();
                        working.spawn(async move {
                            tokio::select! {
                                biased;
                                _ = interrupted.changed() => {}
                                done = guard::task(core.serve(&device, link.as_deref(), plans)) => {
                                    if let Err(e) = done.map_err(anyhow::Error::from).and_then(|r| r) {
                                        tracing::error!(device, error = %format!("{e:#}"), "sending stopped for a moment");
                                        tokio::time::sleep(Duration::from_secs(2)).await;
                                    }
                                }
                            }
                            chat
                        });
                    }
                }
                Err(e) => {
                    tracing::error!(device, error = %format!("{e:#}"), "the send queue stopped for a moment");
                    pause = Duration::from_secs(2);
                }
            }
        }
        drop(core);
        tokio::select! {
            () = line.wake.notified() => {}
            () = tokio::time::sleep(pause) => {}
            Some(done) = working.join_next() => match done {
                Ok(chat) => { busy.remove(&chat); }
                // Its chat is unknown now. Sending an id twice is harmless, a chat that never moves again is not.
                Err(_) => busy.clear(),
            }
        }
    }
}

impl Core {
    /// The messages of one chat, one after the other.
    async fn serve(&self, device: &str, link: Option<&dyn Link>, plans: Vec<Plan>) -> Result<()> {
        let Ok(line) = self.line(device) else { return Ok(()) };
        let mut plans = plans.into_iter();
        while let Some(plan) = plans.next() {
            let (mut due, via) = match plan {
                Plan::GiveUp(id, via) => {
                    let reason = match via {
                        Some(via) => format!("The device \"{via}\" did not take this message. It may have arrived."),
                        None => "WhatsApp never confirmed this message. It may have arrived.".into(),
                    };
                    self.fail(device, &id, "NO_ANSWER", &reason).await?;
                    continue;
                }
                Plan::Refuse(id) => {
                    let reason = "This number may not start new chats right now, so WavePost did not try. Existing chats still work.";
                    self.fail(device, &id, "WA_REACHOUT_TIMELOCK", reason).await?;
                    continue;
                }
                Plan::Unreadable(id) => {
                    let reason = "WavePost could not read the saved message or its settings. Check the original request before trying again.";
                    self.fail(device, &id, "UNREADABLE_MESSAGE", reason).await?;
                    continue;
                }
                Plan::Send(due) => (due, None),
                Plan::Carry(due, via) => (due, Some(via)),
            };
            self.tell("message.state", device, vec![due.out.id.clone()], json!({ "state": state_name(SENDING) }));
            line.typing.lock().remove(&due.out.chat).inspect(tokio::task::AbortHandle::abort);
            if let (Some(link), None, Some(seconds)) = (link, &via, due.out.extras.typing_seconds)
                && due.attempts == 0
            {
                let seconds = seconds.min(MOST_TYPING);
                let _ = timeout(Duration::from_secs(u64::from(seconds) + 5), line.type_first(link, &due.out, seconds))
                    .await;
            }
            let hand = async {
                match (&via, link) {
                    (Some(via), _) => self.carry_through(device, via, &mut due).await,
                    (None, Some(link)) => self.hand_over(link, &mut due).await,
                    (None, None) => Ok(Err(SendFailure::Retry("This number is not connected.".into()))),
                }
            };
            let handed = guard::task(hand)
                .await
                .unwrap_or_else(|broken| Ok(Err(SendFailure::Permanent { code: "FAULT", reason: broken.to_string() })));
            match handed? {
                Ok(()) => {}
                Err(SendFailure::Permanent { code, reason }) => self.fail(device, &due.out.id, code, &reason).await?,
                Err(SendFailure::Retry(reason)) => {
                    tracing::warn!(device, reason, "a message will be tried again");
                    let at = now() + (2 << due.attempts.clamp(0, 5));
                    // Keep the chat in order. The rest of the batch has not had an attempt.
                    self.store.write(move |c| {
                        let sql = "UPDATE messages SET updated_at = ?5, not_before = ?2, error_code = 'TRIED_AGAIN', error = ?3
                            WHERE seq = ?1 AND state = 1 AND attempts = ?4";
                        c.execute(sql, params![due.seq, at, reason, due.attempts + 1, now()])?;
                        for plan in plans {
                            if let Plan::Send(next) | Plan::Carry(next, _) = plan {
                                let sql = "UPDATE messages SET updated_at = 0, attempts = ?2 WHERE seq = ?1 AND state = 1";
                                c.prepare_cached(sql)?.execute([next.seq, next.attempts])?;
                            }
                        }
                        Ok(())
                    }).await?;
                    break;
                }
            }
        }
        Ok(())
    }

    pub(crate) async fn hand_over(&self, link: &dyn Link, due: &mut Due) -> Result<Result<(), SendFailure>> {
        // A channel wants the number of the upload beside the message. After a restart only a new upload has one.
        let in_channel = due.out.chat.ends_with("@newsletter");
        if (due.out.raw.is_none() || in_channel) && !due.out.content.files().is_empty() {
            for file in due.out.content.files() {
                let Some(id) = file.id.as_deref() else { continue };
                file.file = match self.media.here(id).await {
                    Ok(path) => path,
                    Err(e) => return Ok(Err(SendFailure::Retry(e.message))),
                };
            }
        }
        if due.out.raw.is_none() && !due.out.content.files().is_empty() {
            let raw = match timeout(Duration::from_secs(15 * 60), link.prepare(&due.out)).await {
                Ok(Ok(raw)) => raw,
                Ok(Err(e)) => return Ok(Err(e)),
                Err(_) => return Ok(Err(SendFailure::Retry("The upload did not finish in time.".into()))),
            };
            // Kept before it is sent, so a second try does not upload the file again.
            if due.seq != 0 {
                let (kept, seq, id) = (raw.clone(), due.seq, due.out.id.clone());
                let sql = "UPDATE messages SET raw = ?2, updated_at = ?3 WHERE seq = ?1 AND id = ?4 AND state = 1";
                if self.store.write(move |c| c.execute(sql, params![seq, kept, now(), id])).await? == 0 {
                    return Ok(Ok(()));
                }
            }
            due.out.raw = Some(raw);
        } else if due.seq != 0 {
            // An earlier attempt may have been confirmed while we waited behind another message or typed.
            let still_due = if now() - due.claimed_at > 3 {
                let (seq, id) = (due.seq, due.out.id.clone());
                let sql = "UPDATE messages SET updated_at = ?2 WHERE seq = ?1 AND state = 1 AND id = ?3";
                self.store.write(move |c| c.execute(sql, params![seq, now(), id])).await? > 0
            } else {
                let sql = "SELECT EXISTS (SELECT 1 FROM messages WHERE seq = ?1 AND state = 1 AND id = ?2)";
                self.store.read_now(|c| c.prepare_cached(sql)?.query_row(params![due.seq, due.out.id], |r| r.get(0)))?
            };
            if !still_due {
                return Ok(Ok(()));
            }
        }
        let wait = Duration::from_secs(self.settings.answer_within.max(1) as u64);
        Ok(timeout(wait, link.send(&due.out))
            .await
            .unwrap_or_else(|_| Err(SendFailure::Retry("The connection did not finish sending in time.".into()))))
    }
}
