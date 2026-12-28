//! `/api/{session}/chats/*` and `/api/contacts/*`: what is stored, and what can be done with it.

use serde_json::{Value, json};

use super::message::sent;
use super::message::{bare, contact as person, ours, their, theirs};
use super::send::{read as mark, stored, waiting};
use super::{Answer, Ask, object, word, working, wrong};
use crate::core::ApiError;
use crate::evolution_api::chats::gathered;
use crate::gowa::{known, rows};

/// `limit` and `offset`, in the query or in `pagination`.
fn page(ask: &Ask, otherwise: usize) -> Result<(usize, usize), ApiError> {
    let within = object(ask, "pagination");
    let number = |name: &str| Ok::<_, ApiError>(ask.number(name)?.or(within[name].as_i64()));
    let take = number("limit")?.map_or(otherwise, |n| n.clamp(1, 1000) as usize);
    Ok((number("offset")?.unwrap_or(0).max(0) as usize, take))
}

pub(super) async fn list(ask: Ask) -> Answer {
    let (skip, take) = page(&ask, 20)?;
    let found = gathered(&ask, "chats.list", "chats", json!({}), skip, take).await?;
    let one = |c: &Value| json!({ "id": their(&c["id"]), "name": c["name"], "conversationTimestamp": c["last_at"] });
    Ok(found.iter().map(one).collect())
}

pub(super) async fn overview(ask: Ask) -> Answer {
    let (device, (skip, take)) = (ask.device()?, page(&ask, 20)?);
    let mut ids = ask.list("ids");
    ids.extend(rows(object(&ask, "filter")["ids"].clone()).iter().map(|id| word(id).to_owned()));
    let mut found = Vec::new();
    for id in &ids {
        match ask.call("chats.get", json!({ "chat": ours(id) })).await {
            Ok(chat) => found.push(chat),
            Err(e) if e.status == 404 => {}
            Err(e) => return Err(e),
        }
    }
    if ids.is_empty() {
        found = gathered(&ask, "chats.list", "chats", json!({ "pictures": true }), skip, take).await?;
    }
    let mut out = Vec::new();
    for c in found {
        let last = ask.call("messages.list", json!({ "chat": c["id"], "limit": 1 })).await?["messages"][0].take();
        let last = if last.is_null() { Value::Null } else { stored(&ask, &device, &last) };
        out.push(json!({
            "id": their(&c["id"]), "name": c["name"], "picture": c["picture_url"], "lastMessage": last,
            "_chat": { "id": their(&c["id"]), "conversationTimestamp": c["last_at"], "unreadCount": c["unread"] },
        }));
    }
    Ok(out.into())
}

pub(super) async fn messages(ask: Ask) -> Answer {
    let (device, (skip, take)) = (ask.device()?, page(&ask, 10)?);
    let chat = ask.need("chatId")?;
    // `all` is every chat at once.
    let which = json!({
        "chat": (chat != "all").then(|| ours(&chat)), "from_me": ask.flag("filter.fromMe"),
        "since": ask.number("filter.timestamp.gte")?, "until": ask.number("filter.timestamp.lte")?,
    });
    let mut found = gathered(&ask, "messages.list", "messages", known(which), skip, take).await?;
    if ask.text("sortOrder").as_deref() == Some("asc") {
        found.reverse();
    }
    Ok(found.iter().map(|m| stored(&ask, &device, m)).collect())
}

pub(super) async fn message(ask: Ask) -> Answer {
    let (device, id) = (ask.device()?, ask.need("messageId")?);
    let found = ask.call("messages.get", json!({ "id": bare(&id) })).await?;
    Ok(stored(&ask, &device, &found))
}

pub(super) async fn edit(ask: Ask) -> Answer {
    let (device, id) = (working(&ask).await?, ask.need("messageId")?);
    ask.call("messages.edit", json!({ "id": bare(&id), "text": ask.need("text")? })).await?;
    let found = ask.call("messages.get", json!({ "id": bare(&id) })).await?;
    Ok(sent(stored(&ask, &device, &found)))
}

pub(super) async fn delete(ask: Ask) -> Answer {
    let (device, id) = (working(&ask).await?, ask.need("messageId")?);
    ask.call("messages.revoke", json!({ "id": bare(&id) })).await?;
    let found = ask.call("messages.get", json!({ "id": bare(&id) })).await?;
    Ok(sent(stored(&ask, &device, &found)))
}

pub(super) async fn read(ask: Ask) -> Answer {
    working(&ask).await?;
    let chat = ours(&ask.need("chatId")?);
    let ids = waiting(&ask, &chat).await?;
    mark(&ask, &chat, ids).await
}

/// Something that is done to one chat.
async fn change(ask: Ask, op: &str) -> Answer {
    working(&ask).await?;
    ask.call(op, json!({ "chat": ours(&ask.need("chatId")?) })).await?;
    Ok(json!({ "success": true }))
}

pub(super) async fn archive(ask: Ask) -> Answer {
    change(ask, "chats.archive").await
}

pub(super) async fn unarchive(ask: Ask) -> Answer {
    change(ask, "chats.unarchive").await
}

pub(super) async fn unread(ask: Ask) -> Answer {
    change(ask, "chats.unread").await
}

pub(super) async fn delete_chat(ask: Ask) -> Answer {
    change(ask, "chats.delete").await
}

/// The address of a picture. Somebody who hides it has none.
async fn picture_of(ask: &Ask, id: &str) -> Value {
    let who = ours(id);
    let (op, field) =
        if who.ends_with("@g.us") { ("groups.picture", "group") } else { ("contacts.picture", "contact") };
    ask.call(op, json!({ field: who })).await.map_or(Value::Null, |found| found["url"].clone())
}

pub(super) async fn chat_picture(ask: Ask) -> Answer {
    working(&ask).await?;
    Ok(json!({ "url": picture_of(&ask, &ask.need("chatId")?).await }))
}

pub(super) async fn picture(ask: Ask) -> Answer {
    working(&ask).await?;
    Ok(json!({ "profilePictureURL": picture_of(&ask, &ask.need("contactId")?).await }))
}

pub(super) async fn contacts(ask: Ask) -> Answer {
    let (skip, take) = page(&ask, 1000)?;
    let found = gathered(&ask, "contacts.list", "contacts", json!({}), skip, take).await?;
    Ok(found.iter().map(|c| person(word(&c["id"]), &c["name"])).collect())
}

pub(super) async fn contact(ask: Ask) -> Answer {
    ask.caller.may(crate::ops::Scope::Read)?;
    let (device, id) = (ask.device()?, ours(&ask.need("contactId")?));
    let id = if id.contains('@') { id } else { format!("{id}@s.whatsapp.net") };
    Ok(person(&id, &json!(ask.core.name_of(&device, &id))))
}

/// What WhatsApp says about one number.
async fn asked(ask: &Ask, phone: &str) -> Answer {
    working(ask).await?;
    let phone = phone.split('@').next().unwrap_or_default();
    let found = rows(ask.call("contacts.check", json!({ "phones": [phone] })).await?);
    Ok(found.into_iter().next().unwrap_or_default())
}

pub(super) async fn check(ask: Ask) -> Answer {
    let found = asked(&ask, &ask.need("phone")?).await?;
    if found["on_whatsapp"] != true {
        return Ok(json!({ "numberExists": false }));
    }
    Ok(json!({ "numberExists": true, "chatId": their(&found["id"]) }))
}

pub(super) async fn about(ask: Ask) -> Answer {
    working(&ask).await?;
    let found = ask.call("contacts.info", json!({ "contact": ours(&ask.need("contactId")?) })).await?;
    Ok(json!({ "about": found["about"] }))
}

async fn bar(ask: Ask, op: &str) -> Answer {
    working(&ask).await?;
    ask.call(op, json!({ "contact": ours(&ask.need("contactId")?) })).await?;
    Ok(Value::Null)
}

pub(super) async fn block(ask: Ask) -> Answer {
    bar(ask, "contacts.block").await
}

pub(super) async fn unblock(ask: Ask) -> Answer {
    bar(ask, "contacts.unblock").await
}

pub(super) async fn by_lid(ask: Ask) -> Answer {
    let lid = ask.need("lid")?;
    let lid = if lid.contains('@') { lid } else { format!("{lid}@lid") };
    let found = ask.call("contacts.info", json!({ "contact": lid })).await.unwrap_or_default();
    let phone = [&found["phone"], &found["id"]].into_iter().find_map(Value::as_str).filter(|p| !p.ends_with("@lid"));
    Ok(json!({ "lid": lid, "pn": phone.map(theirs) }))
}

pub(super) async fn by_phone(ask: Ask) -> Answer {
    let phone = ask.need("phoneNumber")?;
    let found = asked(&ask, &phone).await?;
    Ok(json!({ "lid": found["lid"], "pn": theirs(&ours(&phone)) }))
}

pub(super) async fn presence(ask: Ask) -> Answer {
    working(&ask).await?;
    let state = ask.need("presence")?;
    let ours_is = match state.as_str() {
        "online" | "offline" => {
            ask.call("profile.presence", json!({ "presence": state })).await?;
            return Ok(Value::Null);
        }
        "typing" => "typing",
        "recording" => "recording",
        "paused" => "stopped",
        _ => {
            return Err(wrong(
                "presence must be one of the following values: offline, online, typing, recording, paused",
            ));
        }
    };
    ask.call("chats.typing", json!({ "chat": ours(&ask.need("chatId")?), "state": ours_is })).await?;
    Ok(Value::Null)
}

pub(super) async fn watch(ask: Ask) -> Answer {
    working(&ask).await?;
    ask.call("contacts.watch", json!({ "contact": ours(&ask.need("chatId")?) })).await?;
    Ok(Value::Null)
}
