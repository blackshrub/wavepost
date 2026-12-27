//! What this gateway remembers for a device: contacts, chats, calls and status updates.

use std::collections::BTreeMap;
use std::time::Duration;

use rusqlite::params;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::types::{Address, Media, Sent};
use super::whatsapp::{AskHistory, StatusRevoke};
use super::{Context, DONE, Done, Op, Scope, Verb, op};
use crate::calls::Call;
use crate::content::{Content, Extras, Font, Style};
use crate::core::{ApiError, Message, NewMessage, STATUS};
use crate::engine::Change;
use crate::outbox::{Found, Which};
use crate::people::{Chat, ChatKind, Contact, Wanted, Whom};
use crate::typing::Seen;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListContacts {
    /// Part of a name, a username, a number or a hidden id.
    query: Option<String>,
    /// Only people in the address book of the phone, or only people who are not in it.
    saved: Option<bool>,
    /// Only people this number blocked, or only people it did not block.
    blocked: Option<bool>,
    /// Only people with this own field, as `name=value`, such as `city=Bandung`.
    field: Option<String>,
    /// 1 to 1000, 100 when left out.
    limit: Option<i64>,
    #[serde(default)]
    offset: i64,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Contacts {
    contacts: Vec<Contact>,
    total: i64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneContact {
    contact: Address,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Export {
    contact: Address,
    /// `next` of the answer before this one.
    before: Option<i64>,
    /// Messages in one answer, at most 1000.
    limit: Option<i64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Note {
    contact: Address,
    /// An empty note removes it.
    note: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SetFields {
    contact: Address,
    /// Only the fields that change, such as `{"customer": 4711, "city": "Bandung"}`. `null` takes one away.
    fields: BTreeMap<String, Value>,
}

#[derive(Debug, Serialize, JsonSchema)]
struct AllFields {
    fields: Map<String, Value>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListChats {
    /// Part of the name or the number.
    query: Option<String>,
    /// Only archived chats, or only chats that are not archived. All chats when left out.
    archived: Option<bool>,
    /// Only pinned chats, or only chats that are not pinned.
    pinned: Option<bool>,
    /// Only muted chats, or only chats that make a sound.
    muted: Option<bool>,
    /// Only chats with a person, only groups or only channels.
    kind: Option<ChatKind>,
    /// Only chats with this label, by its id or its name.
    label: Option<String>,
    /// Also give the address of the picture of each chat. One that is not known yet is there the next time.
    #[serde(default)]
    pictures: bool,
    /// Only chats with unread messages.
    #[serde(default)]
    unread: bool,
    /// Only chats with a person who wrote last. An answer from the phone, a bot or your program counts, a blast does not.
    #[serde(default)]
    unanswered: bool,
    /// Only chats with pictures, videos, sounds, documents or stickers.
    #[serde(default)]
    with_files: bool,
    /// 1 to 500, 50 when left out.
    limit: Option<i64>,
    #[serde(default)]
    offset: i64,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Chats {
    /// Pinned chats first, then by the time of the newest message. A blast does not move a chat.
    chats: Vec<Chat>,
    total: i64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneChat {
    chat: Address,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct History {
    chat: Address,
    /// How many older messages to ask for, 1 to 500. 50 when left out.
    count: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Search {
    /// Words from the message. The beginning of a word is enough.
    query: String,
    chat: Option<Address>,
    /// Continue from `next_before` of the page you have.
    before: Option<i64>,
    /// 1 to 200, 50 when left out.
    limit: Option<i64>,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Hits {
    /// Newest first.
    messages: Vec<Message>,
    next_before: Option<i64>,
    /// The names that are known of the chats and senders in this answer.
    names: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListCalls {
    /// Only calls from this person or in this group.
    chat: Option<Address>,
    /// 1 to 500, 50 when left out.
    limit: Option<i64>,
    #[serde(default)]
    offset: i64,
    direction: Option<Direction>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Incoming,
    Outgoing,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Calls {
    /// Newest first.
    calls: Vec<Call>,
    total: i64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneCall {
    call: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StatusText {
    text: String,
    /// Post it in the status of this group. Its members see it, and `audience` stays empty.
    group: Option<Address>,
    /// Show the page behind the first link in the text, with its picture.
    #[serde(default)]
    link_preview: bool,
    /// The colour behind the text, such as `#1F7A5C`.
    background: Option<String>,
    /// The colour of the text. White when left out.
    color: Option<String>,
    #[serde(default)]
    font: Font,
    /// Who can see it. Everyone in the address book when left out.
    #[serde(default)]
    audience: Vec<Address>,
    /// Let the people who see it share it further.
    #[serde(default)]
    reshare: bool,
    /// Unix time in seconds to post it at. It is posted at once when left out.
    send_at: Option<i64>,
    /// Wait up to this many seconds for WhatsApp's answer.
    #[serde(default)]
    wait_seconds: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StatusFile {
    file: Media,
    caption: Option<String>,
    /// Post it in the status of this group. Its members see it, and `audience` stays empty.
    group: Option<Address>,
    /// Who can see it. Everyone in the address book when left out.
    #[serde(default)]
    audience: Vec<Address>,
    /// Let the people who see it share it further.
    #[serde(default)]
    reshare: bool,
    /// Unix time in seconds to post it at. It is posted at once when left out.
    send_at: Option<i64>,
    /// Wait up to this many seconds for WhatsApp's answer.
    #[serde(default)]
    wait_seconds: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StatusVoice {
    file: Media,
    /// Post it in the status of this group. Its members see it, and `audience` stays empty.
    group: Option<Address>,
    /// Who can hear it. Everyone in the address book when left out.
    #[serde(default)]
    audience: Vec<Address>,
    /// Let the people who see it share it further.
    #[serde(default)]
    reshare: bool,
    /// Unix time in seconds to post it at. It is posted at once when left out.
    send_at: Option<i64>,
    /// Wait up to this many seconds for WhatsApp's answer.
    #[serde(default)]
    wait_seconds: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListStatus {
    /// Only the updates of this person.
    contact: Option<Address>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneStatus {
    id: String,
}

fn color(field: &str, text: Option<&str>, otherwise: u32) -> Result<u32, ApiError> {
    let Some(text) = text else { return Ok(otherwise) };
    let digits = text.trim_start_matches('#');
    match u32::from_str_radix(digits, 16) {
        Ok(value) if digits.len() == 6 => Ok(0xFF00_0000 | value),
        _ => Err(ApiError::new(400, "VALIDATION_ERROR", format!("{field}: write a colour such as #1F7A5C."))),
    }
}

async fn post(
    cx: Context,
    group: Option<Address>,
    content: Content,
    mut extras: Extras,
    send_at: Option<i64>,
    wait: u64,
) -> Result<Message, ApiError> {
    extras.group_status = group.is_some();
    if extras.group_status && !(extras.audience.is_empty() && !extras.reshare) {
        let text = "group: the members of the group see it. Leave out audience and reshare.";
        return Err(ApiError::new(400, "VALIDATION_ERROR", text));
    }
    let new = NewMessage {
        id: None,
        device: cx.device.clone(),
        chat: group.map_or_else(|| STATUS.into(), |g| g.0),
        content,
        extras,
        reply_to: None,
        idempotency_key: cx.idempotency_key.clone(),
        send_at,
        metadata: None,
    };
    let sent = cx.core.send_by(cx.caller.bound.clone(), new).await?;
    if wait == 0 {
        return Ok(sent);
    }
    cx.core.settle(&cx.device, &sent.id, Duration::from_secs(wait.min(60))).await
}

pub(super) async fn revoke_status(cx: &Context, id: String) -> Result<Sent, ApiError> {
    let m = cx.core.message(&cx.device, &id).await?;
    if m.chat != STATUS || !m.from_me {
        return Err(ApiError::new(404, "STATUS_NOT_FOUND", "This device posted no such status update."));
    }
    let audience = cx.core.audience_of(&cx.device, &id)?;
    let sent = cx.core.act(&cx.device, StatusRevoke { id: id.clone(), audience }).await?;
    let change = Change::Revoke { target: id, by_admin: false };
    cx.core.note_change(&cx.device, sent.id.clone(), STATUS, change).await?;
    Ok(sent)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum ToAll {
    Archive,
    /// Removes the messages and keeps the chat.
    Clear,
    Delete,
    Read,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AllChats {
    /// What happens to each chat. `clear` and `delete` count on all devices of this number and cannot be undone.
    change: ToAll,
    /// Only `person` or `group` chats. All when left out.
    kind: Option<String>,
    /// Only chats whose newest message is older than this, in unix seconds.
    before: Option<i64>,
    /// Keep the messages with a star. Only for `clear`.
    #[serde(default)]
    keep_starred: bool,
    /// The `next` of the answer before.
    after: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
struct AllChanged {
    /// Chats that were changed in this call.
    changed: u32,
    failed: Vec<ChatFault>,
    /// Send this as `after` to go on. Empty when no chat is left.
    next: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
struct ChatFault {
    chat: String,
    error: String,
}

async fn change_all(cx: &Context, i: AllChats) -> Result<AllChanged, ApiError> {
    use super::whatsapp::{ChatArchive, ChatClear, ChatDelete, ChatRead};
    let ending = match i.kind.as_deref() {
        None => "%",
        Some("person") => "%@s.whatsapp.net",
        Some("group") => "%@g.us",
        Some(_) => return Err(ApiError::new(400, "VALIDATION_ERROR", "kind: person or group.")),
    };
    let sql = match i.change {
        ToAll::Archive => "AND archived = 0",
        ToAll::Read => "AND unread <> 0",
        ToAll::Clear | ToAll::Delete => "",
    };
    let sql = format!(
        "SELECT chat FROM chats WHERE device_id = ?1 AND chat > ?2 AND (chat LIKE ?3 OR ?3 LIKE '%net' AND chat LIKE '%@lid')
         AND (?4 IS NULL OR coalesce(last_at, 0) < ?4) AND chat <> 'status@broadcast' {sql} ORDER BY chat"
    );
    let (device, from, before) = (cx.device.clone(), i.after.unwrap_or_default(), i.before);
    let chats: Vec<String> = cx
        .core
        .store
        .read(move |c| c.prepare(&sql)?.query_map(params![device, from, ending, before], |r| r.get(0))?.collect())
        .await?;
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut answer = AllChanged { changed: 0, failed: Vec::new(), next: None };
    let mut left = chats.into_iter().peekable();
    while let Some(id) = left.next() {
        let (chat, keep_media) = (Address(id.clone()), false);
        let done = match i.change {
            ToAll::Archive => cx.core.act(&cx.device, ChatArchive { chat }).await,
            ToAll::Read => cx.core.act(&cx.device, ChatRead { chat }).await,
            ToAll::Clear => cx.core.act(&cx.device, ChatClear { chat, keep_starred: i.keep_starred, keep_media }).await,
            ToAll::Delete => cx.core.act(&cx.device, ChatDelete { chat, keep_media }).await,
        };
        match done {
            Ok(_) => answer.changed += 1,
            // Without a connection every other chat would fail the same way.
            Err(e) if answer.changed == 0 && answer.failed.is_empty() => return Err(e),
            Err(e) => answer.failed.push(ChatFault { chat: id.clone(), error: e.message }),
        }
        if std::time::Instant::now() > end && left.peek().is_some() {
            answer.next = Some(id);
            break;
        }
    }
    Ok(answer)
}

pub fn ops() -> Vec<Op> {
    use Scope::{Delete as Remove, Manage, Read, Send};
    use Verb::{Delete, Get, Patch, Post, Put};
    vec![
        op(
            "contacts.list",
            Get,
            "/devices/{device}/contacts",
            Read,
            "List the people this device knows by name, from the phone's address book and from chats.",
            |cx, i: ListContacts| async move {
                let field = i.field.as_deref().map(|text| {
                    let parts = text.split_once('=').map(|(name, value)| (name.to_owned(), value.to_owned()));
                    parts.ok_or_else(|| ApiError::new(400, "VALIDATION_ERROR", "field: write it as name=value."))
                });
                let whom = Whom {
                    query: i.query,
                    saved: i.saved,
                    blocked: i.blocked,
                    field: field.transpose()?,
                    limit: i.limit.unwrap_or(100),
                    offset: i.offset,
                };
                let (mut contacts, total) = cx.core.contacts(&cx.device, whom).await?;
                cx.core.label_contacts(&cx.device, &mut contacts).await;
                Ok(Contacts { contacts, total })
            },
        ),
        op(
            "contacts.get",
            Get,
            "/devices/{device}/contacts/{contact}",
            Read,
            "Read what is stored about a person. `contacts.info` asks WhatsApp instead.",
            |cx, i: OneContact| async move {
                let text = "Nothing is stored about this person yet.";
                let found = cx.core.contact(&cx.device, &i.contact.0)?;
                let mut found = found.ok_or_else(|| ApiError::new(404, "CONTACT_NOT_FOUND", text))?;
                found.labels = cx.core.labels_on(&cx.device, &found.id).await;
                Ok(found)
            },
        ),
        op(
            "contacts.export",
            Get,
            "/devices/{device}/contacts/{contact}/data",
            Read,
            "Everything stored about a person: messages, reactions, votes and calls. For somebody who asks for their data.",
            |cx, i: Export| async move {
                cx.core.dossier(&cx.device, &i.contact.0, i.before, i.limit.unwrap_or(1000)).await
            },
        ),
        op(
            "contacts.erase",
            Delete,
            "/devices/{device}/contacts/{contact}/data",
            Remove,
            "Erase everything stored here about a person, also in the search index and in the log of your webhooks. Their wish to get no bulk messages stays, and so does what is on phones.",
            |cx, i: OneContact| async move { cx.core.erase(&cx.device, &i.contact.0).await },
        ),
        op(
            "contacts.set_note",
            Put,
            "/devices/{device}/contacts/{contact}/note",
            Manage,
            "Write a note about a person. It stays on this server.",
            |cx, i: Note| async move {
                cx.core.set_note(&cx.device, i.contact.0, i.note).await?;
                Ok::<Done, _>(DONE)
            },
        ),
        op(
            "contacts.set_fields",
            Patch,
            "/devices/{device}/contacts/{contact}/fields",
            Manage,
            "Keep your own fields about a person, such as a customer number. They stay on this server, come with every message of this person in your webhooks, and the list of contacts can be searched by them.",
            |cx, i: SetFields| async move {
                let fields = cx.core.set_fields(&cx.device, i.contact.0, i.fields).await?;
                Ok(AllFields { fields })
            },
        ),
        op(
            "contacts.presence",
            Get,
            "/devices/{device}/contacts/{contact}/presence",
            Read,
            "Ask whether a person is online now, or when they last were. WhatsApp answers this only to a number that shows as online itself, so this number shows as online for that moment.",
            |cx, i: OneContact| async move { cx.core.seen_online(&cx.device, i.contact).await as Result<Seen, _> },
        ),
        op(
            "contacts.report",
            Post,
            "/devices/{device}/contacts/{contact}/report",
            Manage,
            "Report a person to WhatsApp as spam, with their newest message as the proof. `contacts.block` blocks them as well.",
            |cx, i: OneContact| async move {
                cx.core.report_person(&cx.device, i.contact.0).await?;
                Ok::<Done, _>(DONE)
            },
        ),
        op(
            "chats.change_all",
            Post,
            "/devices/{device}/chats/all",
            Scope::Delete,
            "Archive, clear, delete or mark as read all chats, or those that fit. One call works for at most 20 seconds, and \
             `next` says where the next one goes on.",
            |cx, i: AllChats| async move { change_all(&cx, i).await },
        ),
        op(
            "chats.list",
            Get,
            "/devices/{device}/chats",
            Read,
            "List the chats with their newest message and the number of unread ones.",
            |cx, i: ListChats| async move {
                let wanted = Wanted {
                    query: i.query,
                    archived: i.archived,
                    pinned: i.pinned,
                    muted: i.muted,
                    kind: i.kind,
                    among: match &i.label {
                        Some(label) => Some(cx.core.labeled(&cx.device, label).await?),
                        None => None,
                    },
                    unread: i.unread,
                    unanswered: i.unanswered,
                    with_files: i.with_files,
                    limit: i.limit.unwrap_or(50),
                    offset: i.offset,
                };
                let (mut chats, total) = cx.core.chats(&cx.device, wanted).await?;
                cx.core.label_chats(&cx.device, &mut chats).await;
                if i.pictures {
                    cx.core.show_pictures(&cx.device, &mut chats)?;
                }
                Ok(Chats { chats, total })
            },
        ),
        op("chats.get", Get, "/devices/{device}/chats/{chat}", Read, "Read one chat.", |cx, i: OneChat| async move {
            let mut chat = [cx.core.chat(&cx.device, &i.chat.0)?];
            cx.core.label_chats(&cx.device, &mut chat).await;
            cx.core.show_pictures(&cx.device, &mut chat)?;
            let [chat] = chat;
            Ok(chat)
        }),
        op(
            "chats.load_history",
            Post,
            "/devices/{device}/chats/{chat}/history",
            Read,
            "Ask the phone for older messages of a chat. They arrive within seconds, with a `history.received` event.",
            |cx, i: History| async move {
                let Some((id, from_me, at)) = cx.core.oldest(&cx.device, &i.chat.0)? else {
                    let text = "No message of this chat is known yet, so the phone cannot tell what came before.";
                    return Err(ApiError::new(409, "NO_KNOWN_MESSAGE", text));
                };
                let count = i.count.unwrap_or(50).clamp(1, 500);
                cx.core.act(&cx.device, AskHistory { chat: i.chat.0, id, from_me, at, count }).await
            },
        )
        .status(202),
        op(
            "messages.search",
            Get,
            "/devices/{device}/messages/search",
            Read,
            "Find messages by their words, in one chat or in all.",
            |cx, i: Search| async move {
                if i.query.trim().is_empty() {
                    return Err(ApiError::new(400, "VALIDATION_ERROR", "query: write at least one word."));
                }
                let (chat, query) = (i.chat.map(|c| c.0), Some(i.query));
                let which = Which { chat, query, before: i.before, limit: i.limit, ..Which::default() };
                let Found { messages, next_before, names, .. } = cx.core.messages(&cx.device, which).await?;
                Ok(Hits { messages, next_before, names })
            },
        ),
        op(
            "calls.list",
            Get,
            "/devices/{device}/calls",
            Read,
            "List the calls this number got and made, newest first.",
            |cx, i: ListCalls| async move {
                let direction = i.direction.map(|d| match d {
                    Direction::Incoming => "incoming",
                    Direction::Outgoing => "outgoing",
                });
                let chat = i.chat.map(|c| c.0);
                let (calls, total) =
                    cx.core.calls(&cx.device, chat, direction, i.limit.unwrap_or(50), i.offset).await?;
                Ok(Calls { calls, total })
            },
        ),
        op(
            "calls.get",
            Get,
            "/devices/{device}/calls/{call}",
            Read,
            "Read one call and how it ended.",
            |cx, i: OneCall| async move { cx.core.call(&cx.device, &i.call) },
        ),
        op(
            "calls.reject",
            Post,
            "/devices/{device}/calls/{call}/reject",
            Send,
            "Decline a call that is ringing.",
            |cx, i: OneCall| async move { cx.core.decline(&cx.device, &i.call).await },
        ),
        op(
            "status.post_text",
            Post,
            "/devices/{device}/status/text",
            Send,
            "Post a text as a status update.",
            |cx, i: StatusText| async move {
                let style = Style {
                    background: color("background", i.background.as_deref(), 0xFF1F_7A5C)?,
                    color: color("color", i.color.as_deref(), 0xFFFF_FFFF)?,
                    font: i.font,
                };
                let content = Content::Text { text: i.text, link_preview: i.link_preview };
                let extras =
                    Extras { audience: i.audience, reshare: i.reshare, style: Some(style), ..Extras::default() };
                post(cx, i.group, content, extras, i.send_at, i.wait_seconds).await
            },
        )
        .keeps_limits()
        .status(202),
        op(
            "status.post_image",
            Post,
            "/devices/{device}/status/image",
            Send,
            "Post an image as a status update.",
            |cx, i: StatusFile| async move {
                let content = Content::Image { file: i.file, caption: i.caption, view_once: false, compress: true };
                let extras = Extras { audience: i.audience, reshare: i.reshare, ..Extras::default() };
                post(cx, i.group, content, extras, i.send_at, i.wait_seconds).await
            },
        )
        .keeps_limits()
        .status(202),
        op(
            "status.post_video",
            Post,
            "/devices/{device}/status/video",
            Send,
            "Post a video as a status update.",
            |cx, i: StatusFile| async move {
                let content = Content::Video { file: i.file, caption: i.caption, view_once: false, compress: true };
                let extras = Extras { audience: i.audience, reshare: i.reshare, ..Extras::default() };
                post(cx, i.group, content, extras, i.send_at, i.wait_seconds).await
            },
        )
        .keeps_limits()
        .status(202),
        op(
            "status.post_voice",
            Post,
            "/devices/{device}/status/voice",
            Send,
            "Post a voice note as a status update. Any audio file is converted.",
            |cx, i: StatusVoice| async move {
                let content = Content::Voice { file: i.file, view_once: false };
                let extras = Extras { audience: i.audience, reshare: i.reshare, ..Extras::default() };
                post(cx, i.group, content, extras, i.send_at, i.wait_seconds).await
            },
        )
        .keeps_limits()
        .status(202),
        op(
            "status.list",
            Get,
            "/devices/{device}/status",
            Read,
            "List the status updates of the last 24 hours, your own and those of contacts, newest first.",
            |cx, i: ListStatus| async move { cx.core.statuses(&cx.device, i.contact.map(|c| c.0)).await },
        ),
        op(
            "status.delete",
            Delete,
            "/devices/{device}/status/{id}",
            Remove,
            "Delete a status update for everyone who can see it.",
            |cx, i: OneStatus| async move { revoke_status(&cx, i.id).await },
        ),
    ]
}
