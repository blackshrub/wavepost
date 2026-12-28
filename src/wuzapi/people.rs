//! `/user/*`, the text below the own name, and calls.

use serde_json::{Map, Value, json};

use super::{Answer, Ask, done, need, ready, word, wrong};
use crate::core::ApiError;
use crate::evolution_api::address;
use crate::evolution_api::chats::gathered;
use crate::gowa::rows;

fn user(id: &str) -> &str {
    id.split(['@', ':']).next().unwrap_or_default()
}

/// A person as an address with its end.
fn jid(text: &str) -> String {
    let id = address(text);
    if id.contains('@') { id } else { format!("{}@s.whatsapp.net", id.trim_start_matches('+')) }
}

fn phones(ask: &Ask) -> Result<Vec<String>, ApiError> {
    let all = ask.list("phone");
    if all.is_empty() { Err(wrong("missing Phone in Payload")) } else { Ok(all) }
}

pub(super) async fn check(ask: Ask) -> Answer {
    ready(&ask)?;
    let asked = phones(&ask)?;
    let wanted: Vec<String> = asked.iter().map(|p| address(p)).collect();
    let found = rows(ask.call("contacts.check", json!({ "phones": wanted })).await?);
    let one = |(at, query): (usize, &String)| {
        // WhatsApp may leave one out, so the answer is looked up by its number first.
        let same = |c: &&Value| [&c["id"], &c["phone"]].iter().any(|v| user(word(v)) == user(&wanted[at]));
        let c = found.iter().find(same).or_else(|| found.get(at).filter(|_| found.len() == asked.len()));
        let c = c.cloned().unwrap_or_default();
        json!({ "Query": query, "IsInWhatsapp": c["on_whatsapp"] == true, "VerifiedName": word(&c["business_name"]),
                "JID": c["id"].as_str().map_or_else(|| jid(query), str::to_owned) })
    };
    Ok(json!({ "Users": asked.iter().enumerate().map(one).collect::<Vec<_>>() }))
}

pub(super) async fn info(ask: Ask) -> Answer {
    ready(&ask)?;
    let mut users = Map::new();
    for phone in phones(&ask)? {
        let p = ask.call("contacts.info", json!({ "contact": address(&phone) })).await?;
        let id = word(&p["id"]);
        let device = |n: &Value| match n.as_u64() {
            None | Some(0) => jid(id),
            Some(n) => format!("{}:{n}@s.whatsapp.net", user(id)),
        };
        let name = p["business_name"].as_str().map(|name| json!({ "Details": { "verifiedName": name } }));
        let told = json!({
            "VerifiedName": name, "Status": word(&p["about"]), "PictureID": word(&p["picture_id"]),
            "Devices": rows(p["device_numbers"].clone()).iter().map(device).collect::<Vec<_>>(), "LID": word(&p["lid"]),
        });
        users.insert(id.to_owned(), told);
    }
    Ok(json!({ "Users": users }))
}

pub(super) async fn avatar(ask: Ask) -> Answer {
    ready(&ask)?;
    let (who, small) = (address(&need(&ask, "Phone")?), ask.is("preview"));
    let (op, field) =
        if who.ends_with("@g.us") { ("groups.picture", "group") } else { ("contacts.picture", "contact") };
    let found = ask.call(op, json!({ field: who, "small": small })).await?;
    let Some(url) = found["url"].as_str() else {
        return Err(ApiError::new(500, "NO_PICTURE", "no avatar found"));
    };
    let path = url.split_once("://").and_then(|(_, rest)| rest.find('/').map(|at| &rest[at..]));
    Ok(json!({ "url": url, "id": word(&found["id"]), "type": if small { "preview" } else { "image" },
               "direct_path": path.unwrap_or_default(), "hash": null }))
}

pub(super) async fn contacts(ask: Ask) -> Answer {
    ask.device()?;
    let found = gathered(&ask, "contacts.list", "contacts", json!({}), 0, usize::MAX).await?;
    let mut out = Map::new();
    for c in found.iter().filter(|c| !word(&c["id"]).ends_with("@g.us")) {
        let (name, saved) = (word(&c["name"]), c["saved"] == true);
        let full = if saved { name } else { "" };
        let told = json!({ "Found": true, "FirstName": full.split(' ').next(), "FullName": full,
                           "PushName": if saved { "" } else { name }, "BusinessName": "", "RedactedPhone": "" });
        out.insert(word(&c["id"]).to_owned(), told);
    }
    Ok(out.into())
}

pub(super) async fn lid(ask: Ask) -> Answer {
    ready(&ask)?;
    let phone = ask.text("jid").ok_or_else(|| wrong("missing jid parameter"))?;
    let p = ask.call("contacts.info", json!({ "contact": address(&phone) })).await?;
    let lid = p["lid"].as_str();
    let lid = lid.ok_or_else(|| ApiError::new(404, "NO_LID", "LID not found for this number"))?;
    Ok(json!({ "jid": p["phone"].as_str().map_or_else(|| jid(&phone), jid), "lid": lid }))
}

pub(super) async fn presence(ask: Ask) -> Answer {
    ready(&ask)?;
    let state = match ask.text("type").as_deref() {
        Some("available") => "online",
        Some("unavailable") => "offline",
        _ => return Err(wrong("invalid presence type. Allowed values: 'available', 'unavailable'")),
    };
    ask.call("profile.presence", json!({ "presence": state })).await?;
    Ok(done("Presence set successfuly"))
}

async fn all_blocked(ask: &Ask) -> Result<Vec<Value>, ApiError> {
    let found = rows(ask.call("contacts.blocked", json!({})).await?);
    Ok(found.iter().map(|b| b["id"].clone()).collect())
}

pub(super) async fn blocked(ask: Ask) -> Answer {
    ready(&ask)?;
    Ok(json!({ "Blocklist": all_blocked(&ask).await?, "DHash": "" }))
}

async fn change(ask: Ask, op: &str, text: &str) -> Answer {
    ready(&ask)?;
    let who = ask.text("jid").or_else(|| ask.text("phone"));
    let who = who.ok_or_else(|| wrong("missing Phone or JID in Payload"))?;
    ask.call(op, json!({ "contact": address(&who) })).await?;
    // Who may block does not always may read the list.
    let all = all_blocked(&ask).await.unwrap_or_default();
    Ok(json!({ "Details": text, "JID": jid(&who), "Blocklist": all, "DHash": "" }))
}

pub(super) async fn block(ask: Ask) -> Answer {
    change(ask, "contacts.block", "User blocked").await
}

pub(super) async fn unblock(ask: Ask) -> Answer {
    change(ask, "contacts.unblock", "User unblocked").await
}

pub(super) async fn about(ask: Ask) -> Answer {
    ready(&ask)?;
    ask.call("profile.set_about", json!({ "about": need(&ask, "Body")? })).await?;
    Ok(done("Set"))
}

pub(super) async fn reject(ask: Ask) -> Answer {
    ready(&ask)?;
    let missing = |name: &str| wrong(format!("missing {name} in Payload"));
    ask.text("call_from").ok_or_else(|| missing("call_from"))?;
    let call = ask.text("call_id").ok_or_else(|| missing("call_id"))?;
    ask.call("calls.reject", json!({ "call": call })).await?;
    Ok(json!({ "Details": "Call rejected", "CallID": call }))
}
