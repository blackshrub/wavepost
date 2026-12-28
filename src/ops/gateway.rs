//! Operations of the gateway itself: devices, messages, files and API keys.

use std::time::Duration;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::types::{Address, Destination, Going, Key as MessageKey, Media, Question, Sent};
use super::whatsapp::{AnswerEvent, BusinessOrder, DeleteForMe, Edit, MarkRead, PinMessage, React, Revoke, Star, Vote};
use super::{Context, DONE, Done, Nothing, Op, Scope, Verb, op};
use crate::access::{Key, NewKey};
use crate::content::{self, Content, Extras, FromChannel, SendAny};
use crate::core::{ApiError, Device, Login, Message, NewDevice, NewMessage, STATUS, now};
use crate::engine::Change;
use crate::limits::Limits;
use crate::link_page::NewLinkPage;
use crate::outbox::Which;
use crate::webhook::Wish;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CreateDevice {
    /// Your own name for it, such as `shop`. One is made up when you leave it out.
    id: Option<String>,
    /// Where to send the events of this device. More webhooks can be added later.
    webhook: Option<Wish>,
    /// Go to WhatsApp through this proxy, such as `socks5://user:password@host:1080`.
    proxy: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Scan {
    /// True when the number is linked and there is nothing to scan.
    linked: bool,
    /// The text to draw as a QR code.
    code: Option<String>,
    /// A picture of the code that needs no API key, until the code expires.
    picture: Option<String>,
    /// The same picture as an SVG, sharp at every size.
    svg: Option<String>,
    expires_at: Option<i64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Phone {
    /// The number to link, with country code.
    phone: String,
}

#[derive(Debug, Serialize, JsonSchema)]
struct PairCode {
    /// Type it on the phone under Linked devices, Link with phone number.
    code: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Forward {
    id: String,
    /// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
    to: Destination,
    /// Your own data about the new message.
    metadata: Option<serde_json::Value>,
    /// Do not wait for the sending hours of the device.
    #[serde(default)]
    any_hour: bool,
    /// Wait up to this many seconds for WhatsApp's answer.
    #[serde(default)]
    wait_seconds: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneFile {
    id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct LinkFor {
    id: String,
    /// How long the link works: 1 to 10080, a day when left out.
    #[serde(default)]
    minutes: Option<i64>,
}

#[derive(Debug, Serialize, JsonSchema)]
struct FileLink {
    /// Put it behind the address of your gateway. Whoever has it can read this one file, and nothing else.
    url: String,
    until: i64,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct FileInfo {
    id: String,
    name: Option<String>,
    mime: String,
    size: u64,
    /// Where to download it, with the same API key.
    url: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChannelFile {
    channel: Address,
    server_id: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneMessage {
    id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct EditMessage {
    id: String,
    text: String,
    /// People to mention, as in a new message. Left out, those of the message stay whose number is still in the text.
    mentions: Option<Vec<Address>>,
    /// Mention everyone in the group.
    #[serde(default)]
    mention_all: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReactToMessage {
    id: String,
    emoji: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct VoteFor {
    id: String,
    /// The answers, written exactly like in the poll. None takes the vote back.
    options: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AnswerInvitation {
    id: String,
    answer: Going,
    /// How many people come along, when the event allows that.
    guests: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PinThis {
    id: String,
    /// 86400, 604800 or 2592000. One week when left out.
    seconds: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DeleteHere {
    id: String,
    #[serde(default)]
    keep_media: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Upload {
    file: Media,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Stored {
    /// Use it as `{"id": ...}` wherever an operation takes a file.
    id: String,
    mime: String,
    size: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CreateKey {
    name: String,
    /// What the key may do. Give each key only what it needs.
    permissions: Vec<Scope>,
    /// The only devices this key may use. All devices when left out.
    #[serde(default)]
    devices: Vec<String>,
    /// Unix time in seconds. The key never expires when left out.
    expires_at: Option<i64>,
    /// For a script or an AI agent: whom it may write to, how much, when, and whether a person approves each message.
    limits: Option<Limits>,
    /// The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. All when left out.
    #[serde(default)]
    addresses: Vec<String>,
    /// So many requests a minute at most. The next one gets 429 and how long to wait. No limit when left out.
    requests_per_minute: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChangeKey {
    id: String,
    /// Everything that is left out stays as it is.
    name: Option<String>,
    /// What the key may do from now on.
    permissions: Option<Vec<Scope>>,
    /// An empty list means all devices.
    devices: Option<Vec<String>>,
    /// Unix time in seconds. 0 takes the end away.
    expires_at: Option<i64>,
    /// An empty object takes the limits away.
    limits: Option<Limits>,
    /// An empty list means all addresses.
    addresses: Option<Vec<String>>,
    /// So many requests a minute at most. 0 takes the limit away.
    requests_per_minute: Option<u32>,
}

/// Whether the one who asks may give a key like this away. Nobody can make a key that does more than their own.
pub(crate) fn may_give(caller: &super::Caller, key: &mut Key) -> Result<(), ApiError> {
    let wrong = |text: String| Err(ApiError::new(400, "VALIDATION_ERROR", text));
    if key.permissions.is_empty() {
        return wrong("permissions: give the key at least one permission.".into());
    }
    for scope in &key.permissions {
        caller.may(*scope)?;
    }
    if key.devices.is_empty() && !caller.devices.is_empty() {
        let text = "devices: your own key is limited to some devices, so name the devices of the new key.";
        return Err(ApiError::new(403, "DEVICE_NOT_ALLOWED", text));
    }
    for device in &key.devices {
        caller.may_use(device)?;
    }
    if let Some(limits) = &mut key.limits {
        limits.check()?;
        if key.permissions.iter().any(|p| !matches!(p, Scope::Read | Scope::Send | Scope::Files)) {
            let text = "limits: such a key can only read and send. Other permissions would lead around the limits.";
            return wrong(text.into());
        }
    }
    if key.requests_per_minute == Some(0) {
        return wrong("requests_per_minute: at least 1. Leave it out for no limit.".into());
    }
    if let Some(bad) = key.addresses.iter().find(|a| crate::access::Network::read(a).is_none()) {
        return wrong(format!("addresses: \"{bad}\" is no address. Write it like 203.0.113.7 or 10.0.0.0/8."));
    }
    Ok(())
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Refusal {
    id: String,
    /// For whoever wrote it. The answer of the API and the webhook carry it.
    reason: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct KeyId {
    id: String,
}

/// The device's own view of a stored message, as WhatsApp needs it to act on it.
pub(super) async fn target(cx: &Context, id: &str) -> Result<(MessageKey, Message), ApiError> {
    let m = cx.core.message(&cx.device, id).await?;
    let key = MessageKey { chat: m.chat.clone(), id: m.id.clone(), sender: m.sender.clone(), from_me: m.from_me };
    Ok((key, m))
}

/// A poll or an event with what is needed to answer it.
pub(super) async fn question(cx: &Context, id: &str) -> Result<(Question, Option<Content>), ApiError> {
    let (key, m) = target(cx, id).await?;
    let secret = cx.core.secret_of(&cx.device, id)?;
    Ok((Question { key, secret, raw: cx.core.raw_message(&cx.device, id)? }, m.content))
}

async fn vote(cx: &Context, i: VoteFor) -> Result<Sent, ApiError> {
    let wrong = |text: String| ApiError::new(400, "VALIDATION_ERROR", text);
    let (question, content) = question(cx, &i.id).await?;
    let (options, most) = match content {
        Some(Content::Poll { options, choices, .. }) => (options, choices as usize),
        Some(Content::Quiz { options, .. }) => (options, 1),
        _ => return Err(ApiError::new(400, "NOT_A_POLL", "This message is not a poll or a quiz.")),
    };
    if let Some(unknown) = i.options.iter().find(|o| !options.contains(o)) {
        return Err(wrong(format!("options: \"{unknown}\" is not an answer of this poll.")));
    }
    // WhatsApp writes 0 for a poll where every answer may be picked.
    if most > 0 && i.options.len() > most {
        return Err(wrong(format!("options: this poll takes at most {most}.")));
    }
    let sent = cx.core.act(&cx.device, Vote { question, options: i.options.clone() }).await?;
    cx.core.note_answer(&cx.device, &i.id, &i.options).await?;
    Ok(sent)
}

async fn answer_event(cx: &Context, i: AnswerInvitation) -> Result<Sent, ApiError> {
    let (question, content) = question(cx, &i.id).await?;
    let Some(Content::Event { extra_guests, .. }) = content else {
        return Err(ApiError::new(400, "NOT_AN_EVENT", "This message is not an event."));
    };
    if i.guests.is_some_and(|n| n > 0) && !(extra_guests && i.answer == Going::Going) {
        let text = "guests: only somebody who goes can bring people, and only to an event that allows it.";
        return Err(ApiError::new(400, "VALIDATION_ERROR", text));
    }
    let word = match i.answer {
        Going::Going => "going",
        Going::NotGoing => "not_going",
        Going::Maybe => "maybe",
    };
    let sent = cx.core.act(&cx.device, AnswerEvent { question, answer: i.answer, guests: i.guests }).await?;
    cx.core.note_answer(&cx.device, &i.id, &[word.into()]).await?;
    Ok(sent)
}

async fn mark(cx: Context, id: String, played: bool) -> Result<Done, ApiError> {
    let (key, _) = target(&cx, &id).await?;
    if key.from_me {
        return Err(ApiError::new(
            400,
            "OWN_MESSAGE",
            "This number sent the message itself, so there is nothing to mark.",
        ));
    }
    let sender = key.sender.filter(|_| key.chat.ends_with("@g.us"));
    cx.core.act(&cx.device, MarkRead { chat: key.chat, sender, ids: vec![key.id], played }).await
}

/// WhatsApp does not send our own changes back to us, so they are written down here.
pub(super) async fn note(cx: &Context, sent: &Sent, m: &Message, change: Change) -> Result<(), ApiError> {
    cx.core.note_change(&cx.device, sent.id.clone(), &m.chat, change).await
}

async fn react(cx: &Context, id: String, emoji: String) -> Result<Sent, ApiError> {
    let (key, m) = target(cx, &id).await?;
    let server_id = m.origin.as_ref().and_then(|o| o.server_id);
    let sent = cx.core.act(&cx.device, React { key, emoji: emoji.clone(), server_id }).await?;
    note(cx, &sent, &m, Change::Reaction { target: id, emoji }).await?;
    Ok(sent)
}

async fn forward(cx: &Context, i: Forward) -> Result<Message, ApiError> {
    let refuse = |text: &str| ApiError::new(422, "CANNOT_FORWARD", text);
    let m = cx.core.message(&cx.device, &i.id).await?;
    let mut content = m.content.ok_or_else(|| refuse("The content of this message is gone."))?;
    match &content {
        Content::Image { view_once: true, .. } | Content::Video { view_once: true, .. } => {
            return Err(refuse("A view once message cannot be forwarded."));
        }
        Content::Unreadable { .. } => return Err(refuse("Nobody here knows what this message says.")),
        Content::Album { .. } => {
            return Err(refuse("An album cannot be forwarded. Its pictures can, one by one."));
        }
        Content::Other { .. }
        | Content::Choice { .. }
        | Content::Order { .. }
        | Content::Bill { .. }
        | Content::Template { .. }
        | Content::Flow { .. }
        | Content::OrderStatus { .. }
        | Content::PaymentRequest { .. }
        | Content::ChannelInvite { .. } => {
            return Err(refuse("This kind of message is meant for one person and cannot be forwarded."));
        }
        _ => {}
    }
    if let Content::Poll { ends_at, hidden_voters, .. } = &mut content {
        (*ends_at, *hidden_voters) = (None, false);
    }
    if content.file().is_some() {
        let media = cx.core.message_file(&cx.device, &i.id).await?;
        if let Some(file) = content.files().into_iter().next() {
            *file = media;
        }
    }
    // As in the app: a post of a channel names its channel wherever it goes.
    let post = m.origin.as_ref().and_then(|o| o.server_id).filter(|_| m.chat.ends_with("@newsletter"));
    let from_channel = post.map(|server_id| FromChannel {
        name: cx.core.shown(&cx.device, &m.chat),
        channel: m.chat.clone(),
        server_id,
    });
    let new = NewMessage {
        id: None,
        device: cx.device.clone(),
        chat: i.to.0,
        content,
        extras: Extras { forwarded: true, from_channel, any_hour: i.any_hour, ..Extras::default() },
        reply_to: None,
        idempotency_key: cx.idempotency_key.clone(),
        send_at: None,
        metadata: i.metadata,
    };
    deliver(cx, new, i.wait_seconds).await
}

pub(super) async fn described(cx: &Context, media: Media) -> Result<FileInfo, ApiError> {
    let none = || ApiError::new(404, "MEDIA_NOT_FOUND", "There is no such file.");
    let id = media.id.ok_or_else(none)?;
    let path = cx.core.media.here(&id).await?.ok_or_else(none)?;
    let size = tokio::fs::metadata(&path).await.map_err(|_| none())?.len();
    let mime = match media.mime {
        Some(mime) => mime,
        None => crate::media::kind(&path).await?.unwrap_or("application/octet-stream").into(),
    };
    Ok(FileInfo { url: format!("{}/v1/media/{id}", cx.core.settings.base_path), id, name: media.name, mime, size })
}

fn devices() -> Vec<Op> {
    use Scope::{Read, Session};
    use Verb::{Delete, Get, Post};
    vec![
        op(
            "devices.list",
            Get,
            "/devices",
            Read,
            "List the devices and how each one is doing.",
            |cx, i: FindDevices| async move {
                let word = i.search.unwrap_or_default().trim().to_lowercase();
                let named = |d: &Device| {
                    let all = [Some(&d.id), d.name.as_ref(), d.jid.as_ref()];
                    all.into_iter().flatten().any(|text| text.to_lowercase().contains(&word))
                };
                let tagged = |d: &Device| i.tag.as_ref().is_none_or(|t| d.tags.contains(t));
                let fits = |d: &Device| cx.caller.may_use(&d.id).is_ok() && named(d) && tagged(d);
                let all = cx.core.devices().await?.into_iter();
                Ok(all.filter(|d| fits(d) && i.state.as_ref().is_none_or(|s| s == d.state)).collect::<Vec<Device>>())
            },
        ),
        op(
            "devices.stop_many",
            Post,
            "/devices/stop",
            Session,
            "Stop several devices in one step. They stay linked, and messages wait until they are started.",
            |cx, i: Several| async move {
                let mut all = Vec::new();
                for id in several(&cx, i).await? {
                    all.push(Switched::from(cx.core.stop_device(&id).await, id));
                }
                Ok(all)
            },
        ),
        op(
            "devices.start_many",
            Post,
            "/devices/start",
            Session,
            "Start several devices in one step, one after another.",
            |cx, i: Several| async move {
                let mut all = Vec::new();
                for id in several(&cx, i).await? {
                    all.push(Switched::from(cx.core.start_device(&id).await, id));
                }
                Ok(all)
            },
        ),
        op(
            "devices.create",
            Post,
            "/devices",
            Session,
            "Add a device. Link a number to it with the QR code or a pairing code.",
            |cx, i: CreateDevice| async move {
                match &i.id {
                    Some(id) => cx.caller.may_use(id)?,
                    None if cx.caller.devices.is_empty() => {}
                    None => {
                        let reason = "This API key is limited to some devices. Name one of them in `id`.";
                        return Err(ApiError::new(403, "DEVICE_NOT_ALLOWED", reason));
                    }
                }
                cx.core.add_device(NewDevice { id: i.id, webhook: i.webhook, proxy: i.proxy }).await
            },
        )
        .status(201),
        op(
            "devices.get",
            Get,
            "/devices/{device}",
            Read,
            "Read one device, or wait until it is connected.",
            |cx, i: OneDevice| async move {
                if i.wait_seconds > 50 {
                    return Err(ApiError::new(400, "VALIDATION_ERROR", "wait_seconds: 1 to 50."));
                }
                cx.core.line(&cx.device)?;
                // It listens before it looks, so that nothing falls between the two.
                let mut news = cx.core.subscribe();
                let connected = async {
                    while !cx.core.is_online(&cx.device) {
                        if let Err(tokio::sync::broadcast::error::RecvError::Closed) = news.recv().await {
                            break;
                        }
                    }
                };
                let _ = tokio::time::timeout(Duration::from_secs(i.wait_seconds), connected).await;
                cx.core.device(&cx.device).await
            },
        ),
        op(
            "devices.delete",
            Delete,
            "/devices/{device}",
            Session,
            "Log a device out and delete it with its messages.",
            |cx, i: DeleteDevice| async move {
                cx.core.remove_device(&cx.device, i.keep_link).await.map(unlinked)
            },
        ),
        op(
            "devices.qr",
            Get,
            "/devices/{device}/qr",
            Session,
            "Get the QR code that links a number to this device.",
            |cx, _: Nothing| async move {
                Ok(match cx.core.login(&cx.device).await? {
                    Login::AlreadyLinked => Scan { linked: true, code: None, picture: None, svg: None, expires_at: None },
                    Login::Scan(qr) => Scan {
                        linked: false,
                        code: Some(qr.code),
                        picture: Some(format!("{}/statics/qrcode/{}.png", cx.core.settings.base_path, qr.token)),
                        svg: Some(format!("{}/statics/qrcode/{}.svg", cx.core.settings.base_path, qr.token)),
                        expires_at: Some(qr.expires_at),
                    },
                })
            },
        ),
        op(
            "devices.pair_code",
            Post,
            "/devices/{device}/pair-code",
            Session,
            "Get a code to type on the phone instead of scanning.",
            |cx, i: Phone| async move { cx.core.pair_code(&cx.device, &i.phone).await.map(|code| PairCode { code }) },
        ),
        op(
            "devices.make_link_page",
            Post,
            "/devices/{device}/link-page",
            Session,
            "Make a link that somebody opens to link their own number here, without a key. It works once, and a new one ends the one before it.",
            |cx, i: NewLinkPage| async move { cx.core.new_link_page(&cx.device, i).await },
        )
        .status(201),
        op(
            "devices.link_page",
            Get,
            "/devices/{device}/link-page",
            Session,
            "Read until when the link for linking works, how many tries are left and whether a number was linked with it.",
            |cx, _: Nothing| async move { cx.core.link_page(&cx.device) },
        ),
        op(
            "devices.end_link_page",
            Delete,
            "/devices/{device}/link-page",
            Session,
            "End the link for linking before its time.",
            |cx, _: Nothing| async move { cx.core.end_link_page(&cx.device).await.map(|()| DONE) },
        ),
        op(
            "devices.logout",
            Post,
            "/devices/{device}/logout",
            Session,
            "Unlink the number and keep the device.",
            |cx, _: Nothing| async move { cx.core.logout(&cx.device).await.map(unlinked) },
        ),
    ]
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Several {
    /// The ids. Leave it out for every device that this key may use.
    devices: Option<Vec<String>>,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Switched {
    id: String,
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

impl Switched {
    fn from(result: Result<(), ApiError>, id: String) -> Self {
        let error = result.err().map(|e| e.message);
        Self { id, ok: error.is_none(), error }
    }
}

/// One that this key may not use refuses the whole request, before anything happens.
async fn several(cx: &Context, i: Several) -> Result<Vec<String>, ApiError> {
    if let Some(ids) = i.devices {
        ids.iter().try_for_each(|id| cx.caller.may_use(id))?;
        return Ok(ids);
    }
    let all = cx.core.devices().await?.into_iter();
    Ok(all.filter(|d| d.jid.is_some() && cx.caller.may_use(&d.id).is_ok()).map(|d| d.id).collect())
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneDevice {
    /// Answer once the number is connected, and after so many seconds at the latest, up to 50. `state` says which it was.
    #[serde(default)]
    wait_seconds: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DeleteDevice {
    /// Delete it here and say nothing to WhatsApp, so that the phone goes on listing it. For a number whose session runs
    /// somewhere else now.
    #[serde(default)]
    keep_link: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FindDevices {
    /// Only devices with this tag.
    tag: Option<String>,
    /// A part of the id, the name or the number.
    search: Option<String>,
    /// Such as `logged_in` or `disconnected`.
    state: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Unlinked {
    ok: bool,
    /// WhatsApp did not confirm the goodbye, because the device was offline for example. The phone goes on listing it.
    still_on_phone: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    todo: Option<&'static str>,
}

fn unlinked(still_on_phone: bool) -> Unlinked {
    let todo = "On the phone, open WhatsApp, Linked devices, tap this device and log it out there.";
    Unlinked { ok: true, still_on_phone, todo: still_on_phone.then_some(todo) }
}

pub(super) async fn deliver(cx: &Context, new: NewMessage, wait: u64) -> Result<Message, ApiError> {
    let sent = cx.core.send_by(cx.caller.bound.clone(), new).await?;
    if wait == 0 {
        return Ok(sent);
    }
    let parts = sent.parts;
    let done = cx.core.settle(&cx.device, &sent.id, Duration::from_secs(wait.min(60))).await?;
    Ok(Message { parts, ..done })
}

/// One operation for every kind of message.
fn sending() -> Vec<Op> {
    macro_rules! send {
        ($name:literal, $path:literal, $summary:literal, $Send:ident) => {
            op($name, Verb::Post, $path, Scope::Send, $summary.trim_ascii(), |cx, i: content::$Send| async move {
                let (new, wait) = i.split(cx.device.clone(), cx.idempotency_key.clone());
                deliver(&cx, new, wait).await
            })
            .keeps_limits()
            .status(202)
        };
    }
    content::each_kind!(send)
}

fn messages() -> Vec<Op> {
    use Scope::{Delete as Remove, Manage, Read, Send};
    use Verb::{Delete, Get, Post, Put};
    vec![
        op(
            "messages.send",
            Post,
            "/devices/{device}/messages",
            Send,
            "Send a message of any kind. `type` says which one.",
            |cx, i: SendAny| async move {
                let (new, wait) = i.split(cx.device.clone(), cx.idempotency_key.clone());
                deliver(&cx, new, wait).await
            },
        )
        .keeps_limits()
        .status(202)
        .not_a_tool(),
        op(
            "messages.waiting",
            Get,
            "/approvals",
            Manage,
            "List the messages that wait until a person approves them, the oldest first.",
            |cx, _: Nothing| async move {
                let all = cx.core.devices().await?.into_iter().map(|d| d.id);
                cx.core.waiting(all.filter(|id| cx.caller.may_use(id).is_ok()).collect()).await
            },
        ),
        op(
            "messages.approve",
            Post,
            "/devices/{device}/messages/{id}/approve",
            Manage,
            "Send a message that waits for a person.",
            |cx, i: OneMessage| async move { cx.core.approve(&cx.device, &i.id).await },
        ),
        op(
            "messages.refuse",
            Post,
            "/devices/{device}/messages/{id}/refuse",
            Manage,
            "End a message that waits for a person, so that it is never sent.",
            |cx, i: Refusal| async move { cx.core.refuse(&cx.device, &i.id, i.reason).await },
        ),
        op(
            "messages.cancel",
            Post,
            "/devices/{device}/messages/{id}/cancel",
            Send,
            "Take back a message that is still waiting to be sent.",
            |cx, i: OneMessage| async move { cx.core.cancel(&cx.device, &i.id).await },
        ),
        op(
            "messages.forward",
            Post,
            "/devices/{device}/messages/{id}/forward",
            Send,
            "Forward a message with its files to another chat.",
            |cx, i: Forward| async move { forward(&cx, i).await },
        )
        .keeps_limits()
        .status(202),
        op(
            "messages.file",
            Get,
            "/devices/{device}/messages/{id}/file",
            Read,
            "Download the file of a message.",
            |cx, i: OneMessage| async move {
                let media = cx.core.message_file(&cx.device, &i.id).await?;
                described(&cx, media).await
            },
        )
        .file(),
        op(
            "messages.file_link",
            Post,
            "/devices/{device}/messages/{id}/file-link",
            Read,
            "Make a link to the file of a message that works for a while without a key.",
            |cx, i: LinkFor| async move {
                let minutes = i.minutes.unwrap_or(24 * 60);
                if !(1..=7 * 24 * 60).contains(&minutes) {
                    return Err(ApiError::new(400, "VALIDATION_ERROR", "minutes: 1 to 10080, which is a week."));
                }
                let media = cx.core.message_file(&cx.device, &i.id).await?;
                let (file, until) = (described(&cx, media).await?, crate::core::now() + minutes * 60);
                let name = file.name.as_deref().unwrap_or_default();
                Ok(FileLink { url: cx.core.file_path(&file.id, name, &file.mime, until).await?, until })
            },
        ),
        op(
            "channels.file",
            Get,
            "/devices/{device}/channels/{channel}/messages/{server_id}/file",
            Read,
            "Download the file of a message in a channel.",
            |cx, i: ChannelFile| async move {
                let media = cx.core.channel_file(&cx.device, i.channel, i.server_id).await?;
                described(&cx, media).await
            },
        )
        .file(),
        op(
            "messages.reactions",
            Get,
            "/devices/{device}/messages/{id}/reactions",
            Read,
            "List who reacted to a message and with what.",
            |cx, i: OneMessage| async move {
                cx.core.message(&cx.device, &i.id).await?;
                cx.core.reactions(&cx.device, &i.id)
            },
        ),
        op(
            "messages.votes",
            Get,
            "/devices/{device}/messages/{id}/votes",
            Read,
            "Count the votes of a poll or quiz, or the answers to an event.",
            |cx, i: OneMessage| async move { cx.core.votes(&cx.device, &i.id).await },
        ),
        op(
            "messages.vote",
            Put,
            "/devices/{device}/messages/{id}/vote",
            Send,
            "Vote in a poll or a quiz. The options replace an earlier vote.",
            |cx, i: VoteFor| async move { vote(&cx, i).await },
        ),
        op(
            "messages.answer_event",
            Put,
            "/devices/{device}/messages/{id}/answer",
            Send,
            "Answer an invitation to an event.",
            |cx, i: AnswerInvitation| async move { answer_event(&cx, i).await },
        ),
        op(
            "messages.list",
            Get,
            "/devices/{device}/messages",
            Read,
            "List messages, newest first, of one chat or of all, with filters and search.",
            |cx, i: Which| async move { cx.core.messages(&cx.device, i).await },
        ),
        op(
            "messages.everywhere",
            Get,
            "/messages",
            Read,
            "List or search the messages of all your devices at once, newest first.",
            |cx, i: Which| async move { cx.core.messages_of_all(&cx.core.devices_of(&cx.caller), &i).await },
        ),
        op(
            "messages.get",
            Get,
            "/devices/{device}/messages/{id}",
            Read,
            "Read one message and how far it got.",
            |cx, i: OneMessage| async move {
                let mut found = cx.core.message(&cx.device, &i.id).await?;
                found.reactions = cx.core.reactions(&cx.device, &i.id)?;
                Ok(found)
            },
        ),
        op(
            "messages.order",
            Get,
            "/devices/{device}/messages/{id}/order",
            Read,
            "Read what somebody ordered with a message: each product with its price, and the sum.",
            |cx, i: OneMessage| async move {
                let Some(Content::Order { order, token, seller, .. }) =
                    cx.core.message(&cx.device, &i.id).await?.content
                else {
                    return Err(ApiError::new(400, "NOT_AN_ORDER", "This message is not an order."));
                };
                // Orders come to the business, so without a name it is this number.
                let own = cx.core.device(&cx.device).await?.jid;
                let business = Address(seller.or(own).unwrap_or_default());
                cx.core.act(&cx.device, BusinessOrder { business, order, token }).await
            },
        ),
        op(
            "messages.story",
            Get,
            "/devices/{device}/messages/{id}/story",
            Read,
            "Read every step of a message with its time, what your webhooks were told, and what you can do now.",
            |cx, i: OneMessage| async move { cx.core.story(&cx.device, &i.id).await },
        ),
        op(
            "messages.receipts",
            Get,
            "/devices/{device}/messages/{id}/receipts",
            Read,
            "List who got, read and played a sent message, with the times. For a status these are its viewers.",
            |cx, i: OneMessage| async move { cx.core.readers(&cx.device, &i.id).await },
        ),
        op(
            "messages.edit",
            Put,
            "/devices/{device}/messages/{id}",
            Send,
            "Change the text of a sent message. WhatsApp allows this for 15 minutes, and for 30 days in a channel.",
            |cx, i: EditMessage| async move {
                let (key, m) = target(&cx, &i.id).await?;
                if !key.from_me {
                    let text = "Only messages sent by this number can be edited.";
                    return Err(ApiError::new(403, "NOT_YOUR_MESSAGE", text));
                }
                cx.core.may_still_edit(&m).await?;
                let caption = m.content.as_ref().and_then(Content::file).is_some();
                let raw = if caption { cx.core.raw_message(&cx.device, &i.id)? } else { None };
                if i.mention_all && !m.chat.ends_with("@g.us") {
                    let text = "mention_all: only a group has everyone to mention.";
                    return Err(ApiError::new(400, "VALIDATION_ERROR", text));
                }
                let still = |a: &Address| i.text.contains(&format!("@{}", crate::people::number(&a.0)));
                let mentions = i.mentions.unwrap_or_else(|| m.mentions.iter().filter(|a| still(a)).cloned().collect());
                let edit = Edit { key, text: i.text.clone(), raw, mentions, mention_all: i.mention_all };
                let sent = cx.core.act(&cx.device, edit).await?;
                let content = Box::new(Content::Text { text: i.text, link_preview: false });
                note(&cx, &sent, &m, Change::Edit { target: i.id, content }).await?;
                Ok(sent)
            },
        ),
        op(
            "messages.revoke",
            Delete,
            "/devices/{device}/messages/{id}",
            Remove,
            "Delete a message for everyone. Group admins can delete messages of others.",
            |cx, i: OneMessage| async move {
                let (key, m) = target(&cx, &i.id).await?;
                if m.chat == STATUS {
                    return super::people::revoke_status(&cx, i.id).await;
                }
                let by_admin = !key.from_me;
                let sent = cx.core.act(&cx.device, Revoke { key }).await?;
                note(&cx, &sent, &m, Change::Revoke { target: i.id, by_admin }).await?;
                Ok(sent)
            },
        ),
        op(
            "messages.delete_for_me",
            Post,
            "/devices/{device}/messages/{id}/delete-for-me",
            Remove,
            "Delete a message on the devices of this number only.",
            |cx, i: DeleteHere| async move {
                let (key, m) = target(&cx, &i.id).await?;
                let ask = DeleteForMe { key, sent_at: m.created_at, keep_media: i.keep_media };
                let done = cx.core.act(&cx.device, ask).await?;
                cx.core.removed(&cx.device, i.id).await?;
                Ok(done)
            },
        ),
        op(
            "messages.react",
            Put,
            "/devices/{device}/messages/{id}/reaction",
            Send,
            "React to a message with an emoji.",
            |cx, i: ReactToMessage| async move { react(&cx, i.id, i.emoji).await },
        ),
        op(
            "messages.unreact",
            Delete,
            "/devices/{device}/messages/{id}/reaction",
            Send,
            "Take a reaction back.",
            |cx, i: OneMessage| async move { react(&cx, i.id, String::new()).await },
        ),
        op(
            "messages.star",
            Post,
            "/devices/{device}/messages/{id}/star",
            Manage,
            "Star a message.",
            |cx, i: OneMessage| async move {
                let (key, _) = target(&cx, &i.id).await?;
                cx.core.act(&cx.device, Star { key, on: true }).await
            },
        ),
        op(
            "messages.unstar",
            Delete,
            "/devices/{device}/messages/{id}/star",
            Manage,
            "Remove the star from a message.",
            |cx, i: OneMessage| async move {
                let (key, _) = target(&cx, &i.id).await?;
                cx.core.act(&cx.device, Star { key, on: false }).await
            },
        ),
        op(
            "messages.pin",
            Post,
            "/devices/{device}/messages/{id}/pin",
            Send,
            "Pin a message in its chat for everyone.",
            |cx, i: PinThis| async move {
                let (key, _) = target(&cx, &i.id).await?;
                cx.core.act(&cx.device, PinMessage { key, seconds: Some(i.seconds.unwrap_or(604_800)) }).await
            },
        ),
        op(
            "messages.unpin",
            Delete,
            "/devices/{device}/messages/{id}/pin",
            Send,
            "Unpin a message.",
            |cx, i: OneMessage| async move {
                let (key, _) = target(&cx, &i.id).await?;
                cx.core.act(&cx.device, PinMessage { key, seconds: None }).await as Result<Sent, _>
            },
        ),
        op(
            "messages.read",
            Post,
            "/devices/{device}/messages/{id}/read",
            Send,
            "Send the read receipt of a received message.",
            |cx, i: OneMessage| mark(cx, i.id, false),
        ),
        op(
            "messages.played",
            Post,
            "/devices/{device}/messages/{id}/played",
            Send,
            "Tell the sender that a voice note was played.",
            |cx, i: OneMessage| mark(cx, i.id, true),
        ),
    ]
}

fn files_and_keys() -> Vec<Op> {
    use Scope::{Admin, Read, Send};
    use Verb::{Delete, Get, Post};
    vec![
        op(
            "media.upload",
            Post,
            "/media",
            Send,
            "Store a file once and use its id in later requests.",
            |cx, mut i: Upload| async move {
                cx.core.media.fill(&mut i.file).await?;
                let path = i.file.file.unwrap_or_default();
                let size = tokio::fs::metadata(path).await.map_err(anyhow::Error::from)?.len();
                Ok(Stored { id: i.file.id.unwrap_or_default(), mime: i.file.mime.unwrap_or_default(), size })
            },
        )
        .keeps_limits()
        .status(201),
        op("media.get", Get, "/media/{id}", Read, "Download a stored file.", |cx, i: OneFile| async move {
            if !cx.core.may_open(&cx.core.limits_of(&cx.caller), &i.id).await? {
                return Err(ApiError::new(404, "MEDIA_NOT_FOUND", "There is no such file."));
            }
            let media = Media { id: Some(i.id), ..Media::default() };
            described(&cx, media).await
        })
        .file(),
        op(
            "keys.list",
            Get,
            "/keys",
            Admin,
            "List the API keys. Their secrets are not stored.",
            |cx, _: Nothing| async move { cx.core.access.list(&cx.core.store).await },
        ),
        op(
            "keys.create",
            Post,
            "/keys",
            Admin,
            "Create an API key with its own permissions and devices.",
            |cx, i: CreateKey| async move {
                let id = format!("key_{}", &uuid::Uuid::new_v4().simple().to_string()[..12]);
                let CreateKey { name, permissions, devices, expires_at, limits, addresses, requests_per_minute } = i;
                let mut key = Key {
                    id,
                    name,
                    permissions,
                    devices,
                    created_at: now(),
                    expires_at,
                    limits,
                    addresses,
                    requests_per_minute,
                    last_used_at: None,
                };
                may_give(&cx.caller, &mut key)?;
                cx.core.access.create(&cx.core.store, key).await as Result<NewKey, _>
            },
        )
        .status(201)
        // The secret of the new key would stand in the conversation.
        .not_a_tool(),
        op(
            "keys.change",
            Verb::Patch,
            "/keys/{id}",
            Admin,
            "Change the name, permissions, devices, end, limits, addresses or pace of an API key. Its secret stays.",
            |cx, i: ChangeKey| async move {
                let all = cx.core.access.list(&cx.core.store).await?;
                let mut key = all.into_iter().find(|k| k.id == i.id).ok_or_else(|| crate::access::missing(&i.id))?;
                // A key for some devices must not reach one that belongs to others.
                for device in &key.devices {
                    cx.caller.may_use(device)?;
                }
                // Nor may a key take something away from one that can do more.
                may_give(&cx.caller, &mut key.clone())?;
                key.name = i.name.unwrap_or(key.name);
                key.permissions = i.permissions.unwrap_or(key.permissions);
                key.devices = i.devices.unwrap_or(key.devices);
                key.expires_at = i.expires_at.map_or(key.expires_at, |at| (at > 0).then_some(at));
                key.limits = match i.limits {
                    Some(limits) => Some(limits).filter(|l| *l != Limits::default()),
                    None => key.limits,
                };
                key.addresses = i.addresses.unwrap_or(key.addresses);
                key.requests_per_minute = i.requests_per_minute.or(key.requests_per_minute).filter(|n| *n > 0);
                may_give(&cx.caller, &mut key)?;
                cx.core.access.change(&cx.core.store, key).await as Result<Key, _>
            },
        ),
        op(
            "keys.revoke",
            Delete,
            "/keys/{id}",
            Admin,
            "Revoke an API key. It stops working at once.",
            |cx, i: KeyId| async move { cx.core.access.revoke(&cx.core.store, i.id).await.map(|()| DONE) },
        ),
    ]
}

pub fn ops() -> Vec<Op> {
    [devices(), sending(), messages(), files_and_keys()].into_iter().flatten().collect()
}
