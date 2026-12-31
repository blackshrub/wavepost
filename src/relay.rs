//! A device whose messages go to a program of yours in place of WhatsApp, and come from it: the chat of a web page, SMS, or
//! any other way to people. Its connection is a `Link` like any other, so queue, bots, webhooks and Chatwoot work the same.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use async_trait::async_trait;
use rusqlite::{Connection, OptionalExtension, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::content::Content;
use crate::core::{ApiError, Core, now};
use crate::engine::{Inbound, Link, LinkEvent, Mark, Outgoing, Sealed, SendFailure, Sink, Talk, Wires};
use crate::ops::types::{Address, Facts, Key};
use crate::ops::whatsapp::Action;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS relays (
    device_id TEXT PRIMARY KEY REFERENCES devices(id) ON DELETE CASCADE,
    config TEXT NOT NULL,
    since INTEGER NOT NULL
) STRICT;
";

/// How long the program may take to answer.
const PATIENCE: Duration = Duration::from_secs(30);

/// It has no `Debug`, so the secret cannot end up in a log.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RelayWish {
    /// Where your program takes messages. Each one arrives as a POST with a JSON body.
    pub url: String,
    /// The phone number that this device stands for, with country code.
    pub number: Address,
    /// The name of the device as others see it.
    #[serde(default)]
    pub name: Option<String>,
    /// Signs every request in the header `X-Hub-Signature-256`, as webhooks are signed. WavePost makes one when you give none.
    #[serde(default)]
    pub secret: Option<String>,
    /// Where your program reaches this gateway, such as `https://wavepost.example.com`. It stands in front of the links to files.
    #[serde(default)]
    pub gateway: Option<String>,
}

/// The program that carries the messages of a device.
#[derive(Serialize, JsonSchema)]
pub struct Relay {
    pub url: String,
    pub number: String,
    pub name: Option<String>,
    pub gateway: Option<String>,
    pub since: i64,
    /// Only in the answer to `relay.connect`. Nothing shows it again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
}

/// A message that somebody wrote to this device.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RelayMessage {
    /// Your own id of the message, up to 128 characters. The same id is taken once, so you can safely send it again.
    #[serde(default)]
    pub id: Option<String>,
    /// Who wrote it: a phone number with country code.
    pub from: Address,
    /// The address of the group it was written in. Left out for a message to this device alone.
    #[serde(default)]
    pub group: Option<Address>,
    /// The name of the person who wrote it.
    #[serde(default)]
    pub name: Option<String>,
    /// What it says, in the form that messages have everywhere here, such as `{"type": "text", "text": "Hi"}`.
    pub content: Content,
    /// The id of the message it answers.
    #[serde(default)]
    pub reply_to: Option<String>,
    /// When it was written, in unix seconds. Now when left out.
    #[serde(default)]
    pub at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RelayState {
    Delivered,
    Read,
    /// A voice note or a video that was played.
    Played,
    Failed,
}

/// How far messages of this device got.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RelayStatus {
    /// The ids that WavePost gave with the messages, up to 100.
    pub ids: Vec<String>,
    /// What became of them.
    pub state: RelayState,
    /// Why a message failed, in a sentence.
    #[serde(default)]
    pub reason: Option<String>,
    /// Who got or read it. Needed for a message in a group.
    #[serde(default)]
    pub from: Option<Address>,
    /// When it happened, in unix seconds. Now when left out.
    #[serde(default)]
    pub at: Option<i64>,
}

/// The id a message has here.
#[derive(Debug, Serialize, JsonSchema)]
pub struct RelayTaken {
    pub id: String,
}

fn wrong(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

fn not_here(what: &str) -> ApiError {
    let text = format!("A device that hands its messages to your program cannot do this ({what}).");
    ApiError::new(422, "NOT_ON_RELAY", text)
}

fn web(address: &str) -> bool {
    reqwest::Url::parse(address).is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.has_host())
}

/// Whether the messages of a device go another way than through a linked phone.
pub(crate) fn has_own_way(c: &Connection, device: &str) -> rusqlite::Result<bool> {
    let sql = "SELECT EXISTS (SELECT 1 FROM relays WHERE device_id = ?1)";
    Ok(crate::cloud::is_official(c, device)? || c.prepare_cached(sql)?.query_row([device], |r| r.get(0))?)
}

/// The connection to the program.
struct Program {
    core: Weak<Core>,
    device: String,
    wish: RelayWish,
    sink: Arc<dyn Sink>,
}

pub(crate) fn open(core: Weak<Core>, device: &str, wish: RelayWish, sink: Arc<dyn Sink>) -> Arc<dyn Link> {
    let (id, to) = (device.to_owned(), sink.clone());
    let online = LinkEvent::Online { jid: wish.number.0.clone(), name: wish.name.clone().unwrap_or_default() };
    // Whoever opens it still holds the line.
    tokio::spawn(async move { to.event(&id, online).await });
    Arc::new(Program { core, device: device.to_owned(), wish, sink })
}

/// Hands one thing over. What the program refuses with 4xx is refused for good, and everything else is worth another try.
async fn tell(core: &Core, wish: &RelayWish, body: &Value) -> Result<(), SendFailure> {
    let body = body.to_string();
    let sign = crate::webhook::sign(wish.secret.as_deref().unwrap_or_default(), &[body.as_bytes()]);
    let ask = core.webhooks.http(false).post(&wish.url).timeout(PATIENCE);
    let ask = ask.header("Content-Type", "application/json").header("X-Hub-Signature-256", sign).body(body);
    let mut answer = match ask.send().await {
        Ok(answer) => answer,
        Err(e) => {
            return Err(SendFailure::Retry(format!("Your program did not answer. {}", crate::webhook::cause(&e))));
        }
    };
    let status = answer.status();
    if status.is_success() {
        return Ok(());
    }
    let mut said = Vec::new();
    while let Ok(Some(piece)) = answer.chunk().await {
        said.extend_from_slice(&piece);
        if said.len() > 2000 {
            break;
        }
    }
    let said: String = String::from_utf8_lossy(&said).trim().chars().take(300).collect();
    let reason = format!("Your program answered {}: {said}", status.as_u16());
    match status.as_u16() {
        408 | 425 | 429 => Err(SendFailure::Retry(reason)),
        400..500 => Err(SendFailure::Permanent { code: "RELAY_REFUSED", reason }),
        _ => Err(SendFailure::Retry(reason)),
    }
}

impl Program {
    fn core(&self) -> Result<Arc<Core>, SendFailure> {
        self.core.upgrade().ok_or_else(|| SendFailure::Retry("WavePost is stopping.".into()))
    }

    /// Something beside the messages, such as a reaction.
    async fn note(&self, mut body: Value) -> Result<Value, ApiError> {
        body["device"] = self.device.clone().into();
        let done = match self.core() {
            Ok(core) => tell(&core, &self.wish, &body).await,
            Err(e) => Err(e),
        };
        match done {
            Ok(()) => Ok(json!({ "ok": true })),
            Err(SendFailure::Retry(why)) => Err(ApiError::new(502, "RELAY_UNREACHABLE", why)),
            Err(SendFailure::Permanent { code, reason }) => Err(ApiError::new(422, code, reason)),
        }
    }
}

#[async_trait]
impl Link for Program {
    /// Files go as links that are made when the message leaves, so there is nothing to upload first.
    async fn prepare(&self, _: &Outgoing) -> Result<Vec<u8>, SendFailure> {
        Ok(b"{}".to_vec())
    }

    async fn send(&self, m: &Outgoing) -> Result<(), SendFailure> {
        let core = self.core()?;
        let mut content = m.content.clone();
        content.lighten();
        for file in content.files() {
            let Some(id) = &file.id else { continue };
            let (name, mime) = (file.name.as_deref().unwrap_or_default(), file.mime.as_deref().unwrap_or_default());
            let link = core.file_link(self.wish.gateway.as_deref().unwrap_or_default(), id, name, mime).await;
            file.url = Some(link.map_err(|e| SendFailure::Retry(e.message))?);
        }
        let body = json!({
            "type": "message", "device": self.device, "id": m.id, "chat": m.chat, "content": content,
            "reply_to": m.reply.as_ref().map(|q| &q.id), "mentions": m.extras.mentions,
        });
        tell(&core, &self.wish, &body).await?;
        self.sink.event(&self.device, LinkEvent::Ack { id: m.id.clone(), refused: None }).await;
        Ok(())
    }

    async fn download(&self, _: &[u8], _: Option<Key>, _: PathBuf) -> Result<(), ApiError> {
        // The files of what came in were stored with it.
        Err(ApiError::new(404, "MEDIA_MISSING", "The file of this message is not here any more."))
    }

    async fn unseal(&self, _: Sealed) -> Option<Vec<String>> {
        None
    }

    async fn unseal_edit(&self, _: Sealed) -> Option<Content> {
        None
    }

    async fn act(&self, action: Action) -> Result<Value, ApiError> {
        match action {
            Action::React(wish) => {
                let id = crate::outbox::new_message_id();
                let about = json!({
                    "type": "reaction", "id": id, "chat": wish.key.chat, "message": wish.key.id, "emoji": wish.emoji,
                });
                self.note(about).await?;
                Ok(json!({ "id": id }))
            }
            Action::MarkRead(wish) => {
                self.note(json!({ "type": "read", "chat": wish.chat, "messages": wish.ids })).await
            }
            Action::ChatTyping(wish) => {
                self.note(json!({ "type": "typing", "chat": wish.chat.0, "state": wish.state })).await
            }
            other => Err(not_here(other.name())),
        }
    }

    async fn dial(&self, _: &str, _: Wires) -> Result<Arc<dyn Talk>, ApiError> {
        Err(not_here("calls"))
    }

    async fn pick_up(&self, _: &str, _: Wires) -> Result<Arc<dyn Talk>, ApiError> {
        Err(not_here("calls"))
    }

    async fn pair_code(&self, _: &str) -> Result<String> {
        bail!("This device hands its messages to a program, so no phone is linked with a code.")
    }

    async fn answer_passkey(&self, _: Vec<u8>, _: Vec<u8>) -> Result<()> {
        bail!("This device hands its messages to a program, so it has no passkey.")
    }

    async fn confirm_passkey(&self) -> Result<()> {
        bail!("This device hands its messages to a program, so it has no passkey.")
    }

    /// No phone lists this device.
    async fn logout(&self) -> bool {
        true
    }

    async fn stop(&self) {}
}

impl Core {
    /// The program of a device and since when it has it.
    pub(crate) fn relay_of(&self, device: &str) -> Result<Option<(RelayWish, i64)>, ApiError> {
        let sql = "SELECT unseal(config) AS config, since FROM relays WHERE device_id = ?1";
        let row = |r: &rusqlite::Row| Ok((r.get::<_, String>(0)?, r.get(1)?));
        let found = self.store.read_now(|c| c.prepare_cached(sql)?.query_row([device], row).optional())?;
        Ok(found.and_then(|(config, since)| Some((serde_json::from_str(&config).ok()?, since))))
    }

    fn the_relay(&self, device: &str) -> Result<(RelayWish, i64), ApiError> {
        self.line(device)?;
        let text = "This device does not hand its messages to a program. relay.connect sets that up.";
        self.relay_of(device)?.ok_or_else(|| ApiError::new(409, "NOT_A_RELAY", text))
    }

    pub(crate) fn own_way(&self, device: &str) -> Result<bool, ApiError> {
        Ok(self.store.read_now(|c| has_own_way(c, device))?)
    }

    pub async fn connect_relay(&self, device: &str, wish: RelayWish) -> Result<Relay, ApiError> {
        let (core, device) = (self.arc(), device.to_owned());
        self.finish(async move { core.set_relay(&device, wish).await }).await
    }

    async fn set_relay(&self, device: &str, mut wish: RelayWish) -> Result<Relay, ApiError> {
        for text in [&mut wish.name, &mut wish.secret, &mut wish.gateway] {
            *text = text.take().map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
        }
        if !web(&wish.url) {
            return Err(wrong(
                "url: write the whole address of your program, such as https://chat.example.com/wavepost.",
            ));
        }
        self.webhooks.guard.allows(&wish.url).await?;
        if wish.gateway.as_ref().is_some_and(|g| !web(g)) {
            return Err(wrong("gateway: write the whole address, such as https://wavepost.example.com."));
        }
        if !wish.number.0.ends_with("@s.whatsapp.net") {
            return Err(wrong("number: write a phone number with country code."));
        }
        let line = self.line(device)?;
        let _change = self.change(device, &line).await?;
        let before = self.relay_of(device)?;
        if before.is_none() && (self.is_linked(device)? || line.pairing.load(Ordering::Relaxed)) {
            let text = "This device has a number already. Log it out first, or make another device for your program.";
            return Err(ApiError::new(409, "DEVICE_LINKED", text));
        }
        self.same_number(device, &wish.number.0)?;
        // A change of the address alone keeps the secret that the program knows.
        let secret = wish.secret.take().or_else(|| before.and_then(|(old, _)| old.secret));
        let secret = secret.unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string());
        wish.secret = Some(secret.clone());
        let (row, jid, config) = (device.to_owned(), wish.number.0.clone(), json!(wish).to_string());
        self.store
            .write(move |c| {
                // With its number the device opens again after a restart, like one that is linked.
                c.execute("UPDATE devices SET jid = ?2 WHERE id = ?1", [&row, &jid])?;
                let sql = "INSERT INTO relays (device_id, config, since) VALUES (?1, seal(?2), ?3)
                    ON CONFLICT DO UPDATE SET config = ?2";
                c.execute(sql, params![row, config, now()])
            })
            .await?;
        self.close(device, &line, "another program", false).await?;
        self.allow(device, &line).await?;
        self.open_line(device, &line).await?;
        Ok(Relay { secret: Some(secret), ..self.relay(device)? })
    }

    pub fn relay(&self, device: &str) -> Result<Relay, ApiError> {
        let (wish, since) = self.the_relay(device)?;
        let RelayWish { url, number, name, gateway, .. } = wish;
        Ok(Relay { url, number: number.0, name, gateway, since, secret: None })
    }

    /// Chats and messages stay. The device can be linked to a phone afterwards.
    pub async fn disconnect_relay(&self, device: &str) -> Result<(), ApiError> {
        self.the_relay(device)?;
        self.logout(device).await.map(drop)
    }

    pub(crate) async fn forget_relay(&self, device: &str) -> Result<(), ApiError> {
        let row = device.to_owned();
        self.store.write(move |c| c.execute("DELETE FROM relays WHERE device_id = ?1", [row])).await?;
        Ok(())
    }

    /// How long the program took to answer, or why it cannot be used. Nothing when the device has no program.
    pub(crate) async fn ask_program(&self, device: &str) -> Result<Option<Result<i64, String>>, ApiError> {
        let Some((wish, _)) = self.relay_of(device)? else { return Ok(None) };
        let from = Instant::now();
        Ok(Some(match tell(self, &wish, &json!({ "type": "test", "device": device })).await {
            Ok(()) => Ok(from.elapsed().as_millis() as i64),
            Err(SendFailure::Retry(why) | SendFailure::Permanent { reason: why, .. }) => Err(why),
        }))
    }

    /// Answers only when the message is on disk.
    pub async fn relay_receive(&self, device: &str, m: RelayMessage) -> Result<RelayTaken, ApiError> {
        self.the_relay(device)?;
        self.hand_in(device, m).await
    }

    /// A practice person writes to a practice number.
    pub async fn practice_receive(&self, device: &str, m: RelayMessage) -> Result<RelayTaken, ApiError> {
        let line = self.line(device)?;
        if !self.engine().practices() {
            let text = "This number is linked to WhatsApp, where people write by themselves. Start WavePost with --demo for numbers to practise with.";
            return Err(ApiError::new(409, "NOT_A_PRACTICE_NUMBER", text));
        }
        if !line.online.load(Ordering::Relaxed) {
            return Err(ApiError::new(
                409,
                "DEVICE_NOT_READY",
                "The device is not connected, so nobody can reach it. Start it first.",
            ));
        }
        self.hand_in(device, m).await
    }

    async fn hand_in(&self, device: &str, m: RelayMessage) -> Result<RelayTaken, ApiError> {
        let id = m.id.unwrap_or_else(crate::outbox::new_message_id);
        if id.is_empty() || id.chars().count() > 128 || id.chars().any(char::is_control) {
            return Err(wrong("id: write 1 to 128 characters."));
        }
        if m.from.0.ends_with("@g.us") {
            return Err(wrong("from: write the person here, and the group as group."));
        }
        if m.group.as_ref().is_some_and(|g| !g.0.ends_with("@g.us")) {
            return Err(wrong("group: write the address of a group, such as 120363025@g.us."));
        }
        let mut content = m.content;
        for file in content.files() {
            self.media.fill(file).await?;
            let path = file.file.as_deref().unwrap_or("".as_ref());
            let size = tokio::fs::metadata(path).await.map_or(0, |about| about.len());
            file.facts = Some(Facts { size, ..Default::default() });
        }
        let one = Inbound {
            id: id.clone(),
            chat: m.group.unwrap_or_else(|| m.from.clone()).0,
            sender: m.from.0,
            from_me: false,
            name: m.name.unwrap_or_default(),
            content,
            change: None,
            reply_to: m.reply_to,
            mentions: Vec::new(),
            sender_lid: None,
            username: None,
            origin: None,
            raw: None,
            // A clock that runs ahead must not keep a message on top for ever.
            at: m.at.unwrap_or_else(now).min(now()),
        };
        self.inbound(device, vec![one]).await?;
        Ok(RelayTaken { id })
    }

    pub async fn relay_status(&self, device: &str, wish: RelayStatus) -> Result<(), ApiError> {
        self.the_relay(device)?;
        if wish.ids.is_empty() || wish.ids.len() > 100 {
            return Err(wrong("ids: write 1 to 100."));
        }
        let mut chats = Vec::new();
        for id in &wish.ids {
            // It can be a message that this device carries for another one.
            let sql = "SELECT chat FROM messages WHERE id = ?2 AND from_me = 1 AND device_id =
                coalesce((SELECT device_id FROM carried WHERE via = ?1 AND id = ?2), ?1)
                UNION ALL SELECT chat FROM carried_for WHERE via = ?1 AND id = ?2 LIMIT 1";
            let chat: Option<String> = self
                .store
                .read_now(|c| c.prepare_cached(sql)?.query_row([device, id.as_str()], |r| r.get(0)).optional())?;
            let none = || ApiError::new(404, "MESSAGE_NOT_FOUND", format!("This device sent no message \"{id}\"."));
            chats.push(chat.ok_or_else(none)?);
        }
        let mark = match wish.state {
            RelayState::Delivered => Mark::Delivered,
            RelayState::Read => Mark::Read,
            RelayState::Played => Mark::Played,
            RelayState::Failed => {
                let reason = wish.reason.as_deref().unwrap_or("Your program says that the message did not arrive.");
                for id in &wish.ids {
                    self.fail_late(device, id, "RELAY_FAILED", reason).await?;
                }
                return Ok(());
            }
        };
        if wish.from.is_none() && chats.iter().any(|chat| chat.ends_with("@g.us")) {
            return Err(wrong("from: say who got or read a message in a group."));
        }
        let at = wish.at.unwrap_or_else(now).min(now());
        for (id, chat) in wish.ids.into_iter().zip(chats) {
            let from = wish.from.as_ref().map_or_else(|| chat.clone(), |who| who.0.clone());
            self.handle(device, LinkEvent::Receipt { ids: vec![id], chat, from, lid: None, mark, at }).await?;
        }
        Ok(())
    }
}
