//! `/group/*`.

use serde_json::{Value, json};

use super::send::online;
use super::{Answer, Ask, address, wrong};
use crate::gowa::{known, rows};

fn person(ask: &Ask, device: &str, p: &Value) -> Value {
    let role = match p["role"].as_str() {
        Some("owner" | "superadmin") => Some("superadmin"),
        Some("admin") => Some("admin"),
        _ => None,
    };
    let name = p["id"].as_str().and_then(|id| ask.core.name_of(device, id));
    json!({ "id": p["id"], "phoneNumber": p["phone"], "lid": p["lid"], "admin": role, "name": name, "imgUrl": null })
}

/// Fields that Evolution API leaves out are left out here too, except those its clients always find.
pub(crate) fn told(ask: &Ask, device: &str, g: &Value, people: bool) -> Value {
    let settings = &g["settings"];
    let members = rows(g["participants"].clone());
    let mut group = known(json!({
        "id": g["id"], "subjectTime": g["named_at"], "size": g["participant_count"].as_u64().unwrap_or(members.len() as u64),
        "creation": g["created_at"], "owner": g["owner"], "subjectOwner": g["owner"], "desc": g["description"],
        "restrict": settings["only_admins_edit"], "announce": settings["only_admins_send"], "isCommunity": g["is_community"],
        "isCommunityAnnounce": g["is_announcement_group"], "linkedParent": g["community"],
    }));
    group["subject"] = g["name"].clone();
    group["pictureUrl"] = Value::Null;
    if people {
        let known = |p| known(person(ask, device, p));
        group["participants"] = members.iter().map(known).collect();
    }
    group
}

fn which(ask: &Ask) -> Result<String, crate::core::ApiError> {
    let group = address(&ask.need("groupJid")?);
    // Its clients also send the number of a group without the end.
    Ok(if group.contains('@') { group } else { format!("{group}@g.us") })
}

pub(super) async fn create(ask: Ask) -> Answer {
    let device = online(&ask)?;
    let people: Vec<String> = ask.list("participants").iter().map(|p| address(p)).collect();
    let wish = json!({ "name": ask.need("subject")?, "participants": people, "description": ask.text("description") });
    let mut made = ask.call("groups.create", wish).await?;
    let group = made["id"].clone();
    if ask.is("promoteParticipants") && !people.is_empty() {
        ask.call("groups.promote", json!({ "group": group, "participants": people })).await?;
        for one in made["participants"].as_array_mut().into_iter().flatten().filter(|p| p["role"] == "member") {
            one["role"] = "admin".into();
        }
    }
    if let Some(picture) = ask.text("profilePicture") {
        let picture = match picture.strip_prefix("data:").and_then(|p| p.split_once(',')) {
            Some((_, bytes)) => json!({ "base64": bytes }),
            None if picture.contains("://") => json!({ "url": picture }),
            None => json!({ "base64": picture }),
        };
        ask.call("groups.set_picture", json!({ "group": group, "picture": picture })).await?;
    }
    Ok(told(&ask, &device, &made, true))
}

pub(super) async fn list(ask: Ask) -> Answer {
    let device = online(&ask)?;
    let people =
        ask.flag("getParticipants").ok_or_else(|| wrong("The getParticipants needs to be informed in the query"))?;
    let found = rows(ask.call("groups.list", json!({ "details": true })).await?);
    Ok(found.iter().map(|g| told(&ask, &device, g, people)).collect())
}

pub(super) async fn info(ask: Ask) -> Answer {
    let (device, group) = (online(&ask)?, which(&ask)?);
    let found = ask.call("groups.get", json!({ "group": group })).await?;
    let mut answer = told(&ask, &device, &found, true);
    // A group without a picture still has all the rest.
    if let Ok(picture) = ask.call("groups.picture", json!({ "group": group })).await {
        answer["pictureUrl"] = picture["url"].clone();
    }
    Ok(answer)
}

pub(super) async fn participants(ask: Ask) -> Answer {
    let (device, group) = (online(&ask)?, which(&ask)?);
    let found = ask.call("groups.get", json!({ "group": group })).await?;
    let people: Vec<Value> = rows(found["participants"].clone()).iter().map(|p| person(&ask, &device, p)).collect();
    Ok(json!({ "participants": people }))
}

pub(super) async fn update(ask: Ask) -> Answer {
    online(&ask)?;
    let op = match ask.need("action")?.as_str() {
        "add" => "groups.add",
        "remove" => "groups.remove",
        "promote" => "groups.promote",
        "demote" => "groups.demote",
        _ => return Err(wrong("action is not one of enum values: add,remove,promote,demote")),
    };
    let people: Vec<String> = ask.list("participants").iter().map(|p| address(p)).collect();
    let done = rows(ask.call(op, json!({ "group": which(&ask)?, "participants": people })).await?);
    let one = |c: &Value| {
        let status = if c["ok"] == true { "200" } else { c["error"].as_str().unwrap_or("500") };
        known(json!({ "status": status, "jid": c["id"], "invite_code": c["invite_code"] }))
    };
    Ok(json!({ "updateParticipants": done.iter().map(one).collect::<Vec<_>>() }))
}
