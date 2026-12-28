//! `/messages`, `/chats/*` and `/contacts/*`: what is stored, and what can be done with it.

use serde_json::{Value, json};

use super::message::{kind, sort, state, stored};
use super::send::chat;
use super::session::id_of;
use super::{Answer, Ask, ready, word, wrong};
use crate::core::{ApiError, now};
use crate::evolution_api::chats::gathered;
use crate::gowa::{known, rows};
use crate::waha::message::{bare, ours, their, theirs};
use crate::webhook::rfc3339;

fn page(ask: &Ask, otherwise: usize) -> Result<(usize, usize), ApiError> {
    let take = ask.number("limit")?.map_or(otherwise, |n| n.clamp(1, 1000) as usize);
    Ok((ask.number("offset")?.unwrap_or(0).max(0) as usize, take))
}

/// The own number, which stands in `from` or `to` of each message.
async fn own(ask: &Ask, device: &str) -> Result<String, ApiError> {
    Ok(ask.core.device(device).await?.jid.unwrap_or_default())
}

pub(super) async fn messages(ask: Ask) -> Answer {
    let (device, (skip, take)) = (ask.device()?, page(&ask, 50)?);
    let (own, session) = (own(&ask, &device).await?, id_of(&ask.core, &device));
    let one = |m: &Value| {
        let told = stored(m, &own, None, &Value::Null);
        let from_me = m["from_me"] == true;
        known(json!({
            "id": m["id"], "sessionId": session, "waMessageId": m["id"], "chatId": told["chatId"], "author": told["author"],
            "from": told["from"], "to": told["to"], "body": told["body"], "type": told["type"],
            "direction": if from_me { "outgoing" } else { "incoming" }, "timestamp": told["timestamp"],
            "mediaMimetype": told["media"]["mimetype"],
            "status": if from_me { state(word(&m["state"])).0 } else { "delivered" },
            "createdAt": rfc3339(m["created_at"].as_i64().unwrap_or(0)),
        }))
    };
    if let Some(id) = ask.text("messageId") {
        let found = ask.call("messages.get", json!({ "id": bare(&id) })).await;
        let found = match found {
            Err(e) if e.status == 404 => Vec::new(),
            found => vec![one(&found?)],
        };
        return Ok(json!({ "total": found.len(), "messages": found }));
    }
    let from_me = ask.text("direction").map(|d| d == "outgoing");
    let which = known(json!({
        "chat": ask.text("chatId").map(|c| ours(&c)), "sender": ask.text("from").map(|c| ours(&c)), "from_me": from_me,
        "since": ask.number("since")?, "until": ask.number("until")?,
    }));
    let mut count = which.clone();
    (count["limit"], count["count"]) = (1.into(), true.into());
    let total = ask.call("messages.list", count).await?["total"].as_i64().unwrap_or(0);
    let found = gathered(&ask, "messages.list", "messages", which, skip, take).await?;
    Ok(json!({ "total": total, "messages": found.iter().map(one).collect::<Vec<_>>() }))
}

/// The messages of one chat as they came. With `includeMedia` their files are inside, up to 1 MB each.
pub(super) async fn history(ask: Ask) -> Answer {
    let (device, (_, take)) = (ask.device()?, page(&ask, 50)?);
    let (own, whole) = (own(&ask, &device).await?, ask.is("includeMedia"));
    let which = json!({ "chat": chat(&ask, "chatId")? });
    let mut out = Vec::new();
    for m in gathered(&ask, "messages.list", "messages", which, 0, take).await? {
        let mut with = json!({ "id": m["id"] });
        if whole {
            ask.core.put_file(&device, 1, &mut with).await;
        }
        let name = m["sender"].as_str().and_then(|who| ask.core.name_of(&device, who));
        out.push(stored(&m, &own, name.as_deref(), &with["file"]));
    }
    Ok(out.into())
}

pub(super) async fn list(ask: Ask) -> Answer {
    let (skip, take) = page(&ask, 100)?;
    let found = gathered(&ask, "chats.list", "chats", json!({}), skip, take).await?;
    let one = |c: &Value| {
        let id = word(&c["id"]);
        let user = id.split('@').next().unwrap_or_default();
        let until = c["muted_until"].as_i64();
        known(json!({
            "id": theirs(id), "name": c["name"].as_str().unwrap_or(user), "isGroup": id.ends_with("@g.us"), "kind": sort(id),
            "phone": id.ends_with("@s.whatsapp.net").then_some(user), "unreadCount": c["unread"].as_i64().unwrap_or(0).max(0),
            "timestamp": c["last_at"].as_i64().unwrap_or(0), "lastMessage": c["last_text"],
            "lastMessageType": c["last_kind"].as_str().map(kind), "archived": c["archived"], "pinned": c["pinned"],
            "muted": until.is_some_and(|until| until > now()), "muteExpiration": until,
        }))
    };
    Ok(found.iter().map(one).collect())
}

pub(super) async fn read(ask: Ask) -> Answer {
    ready(&ask).await?;
    let chat = chat(&ask, "chatId")?;
    crate::waha::send::read(&ask, &chat, ask.list("messageIds")).await?;
    Ok(json!({ "success": true }))
}

pub(super) async fn typing(ask: Ask) -> Answer {
    ready(&ask).await?;
    let state = match ask.need("state")?.as_str() {
        "typing" => "typing",
        "recording" => "recording",
        "paused" => "stopped",
        _ => return Err(wrong("state must be one of the following values: typing, recording, paused")),
    };
    ask.call("chats.typing", json!({ "chat": chat(&ask, "chatId")?, "state": state })).await?;
    Ok(json!({ "success": true }))
}

pub(super) async fn contacts(ask: Ask) -> Answer {
    let (skip, take) = page(&ask, 1000)?;
    let found = gathered(&ask, "contacts.list", "contacts", json!({}), skip, take).await?;
    let one = |c: &Value| {
        let id = word(&c["id"]);
        known(json!({
            "id": theirs(id), "name": c["name"], "pushName": c["own_name"], "number": id.split('@').next(),
            "isMyContact": c["saved"] == true, "isBlocked": c["blocked"] == true,
        }))
    };
    Ok(found.iter().map(one).collect())
}

pub(super) async fn check(ask: Ask) -> Answer {
    ready(&ask).await?;
    let number: String = ask.need("number")?.chars().filter(char::is_ascii_digit).collect();
    let found = rows(ask.call("contacts.check", json!({ "phones": [number] })).await?);
    let found = found.into_iter().next().unwrap_or_default();
    let there = found["on_whatsapp"] == true;
    let id = if there { their(&found["id"]) } else { Value::Null };
    Ok(json!({ "number": number, "exists": there, "whatsappId": id }))
}

/// The address of a picture. Somebody who hides it has none.
pub(super) async fn picture(ask: Ask) -> Answer {
    ready(&ask).await?;
    let who = chat(&ask, "contactId")?;
    let (op, field) =
        if who.ends_with("@g.us") { ("groups.picture", "group") } else { ("contacts.picture", "contact") };
    let url = ask.call(op, json!({ field: who })).await.map_or(Value::Null, |found| found["url"].clone());
    Ok(json!({ "url": url }))
}
