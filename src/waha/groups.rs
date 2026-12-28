//! `/api/{session}/groups/*`.

use serde_json::{Map, Value, json};

use super::message::{ours, theirs};
use super::{Answer, Ask, object, word, working};
use crate::evolution_api::groups::told;
use crate::gowa::{known, rows};

pub(super) fn role(ours: &Value) -> &'static str {
    match ours.as_str() {
        Some("owner" | "superadmin") => "superadmin",
        Some("admin") => "admin",
        _ => "participant",
    }
}

/// Its groups are written with their id in front.
pub(super) async fn list(ask: Ask) -> Answer {
    let device = working(&ask).await?;
    let people = !ask.list("exclude").iter().any(|field| field == "participants");
    let found = rows(ask.call("groups.list", json!({ "details": true })).await?);
    let one = |g: &Value| (word(&g["id"]).to_owned(), told(&ask, &device, g, people));
    Ok(Value::Object(found.iter().map(one).collect::<Map<_, _>>()))
}

fn people(ask: &Ask) -> Vec<String> {
    let named = rows(object(ask, "participants"));
    named.iter().filter_map(|p| p["id"].as_str().or(p.as_str())).map(ours).collect()
}

pub(super) async fn create(ask: Ask) -> Answer {
    let device = working(&ask).await?;
    let made = ask.call("groups.create", json!({ "name": ask.need("name")?, "participants": people(&ask) })).await?;
    Ok(told(&ask, &device, &made, true))
}

async fn found(ask: &Ask) -> Answer {
    ask.call("groups.get", json!({ "group": ask.need("id")? })).await
}

pub(super) async fn get(ask: Ask) -> Answer {
    let device = working(&ask).await?;
    Ok(told(&ask, &device, &found(&ask).await?, true))
}

pub(super) async fn participants(ask: Ask) -> Answer {
    let device = working(&ask).await?;
    Ok(told(&ask, &device, &found(&ask).await?, true)["participants"].take())
}

pub(super) async fn participants_v2(ask: Ask) -> Answer {
    working(&ask).await?;
    let one = |p: &Value| {
        let phone = [&p["phone"], &p["id"]].into_iter().find_map(Value::as_str).filter(|p| !p.ends_with("@lid"));
        json!({ "id": theirs(word(&p["id"])), "pn": phone.map(theirs), "role": role(&p["role"]) })
    };
    Ok(rows(found(&ask).await?["participants"].take()).iter().map(one).collect())
}

async fn change(ask: Ask, op: &str) -> Answer {
    working(&ask).await?;
    let done = rows(ask.call(op, json!({ "group": ask.need("id")?, "participants": people(&ask) })).await?);
    let one = |c: &Value| {
        let status = if c["ok"] == true { "200" } else { c["error"].as_str().unwrap_or("500") };
        known(json!({ "status": status, "jid": c["id"], "invite_code": c["invite_code"] }))
    };
    Ok(done.iter().map(one).collect())
}

pub(super) async fn add(ask: Ask) -> Answer {
    change(ask, "groups.add").await
}

pub(super) async fn remove(ask: Ask) -> Answer {
    change(ask, "groups.remove").await
}

pub(super) async fn promote(ask: Ask) -> Answer {
    change(ask, "groups.promote").await
}

pub(super) async fn demote(ask: Ask) -> Answer {
    change(ask, "groups.demote").await
}

pub(super) async fn leave(ask: Ask) -> Answer {
    working(&ask).await?;
    ask.call("groups.leave", json!({ "group": ask.need("id")? })).await?;
    Ok(Value::Null)
}

pub(super) async fn rename(ask: Ask) -> Answer {
    working(&ask).await?;
    ask.call("groups.rename", json!({ "group": ask.need("id")?, "name": ask.need("subject")? })).await?;
    Ok(true.into())
}

pub(super) async fn describe(ask: Ask) -> Answer {
    working(&ask).await?;
    let text = ask.text("description").unwrap_or_default();
    ask.call("groups.describe", json!({ "group": ask.need("id")?, "description": text })).await?;
    Ok(true.into())
}

/// The code alone, which stands at the end of our link.
pub(super) async fn invite(ask: Ask) -> Answer {
    working(&ask).await?;
    let found = ask.call("groups.invite", json!({ "group": ask.need("id")? })).await?;
    let link =
        [&found["code"], &found["link"], &found["invite"]].into_iter().find_map(Value::as_str).unwrap_or_default();
    Ok(link.rsplit('/').next().unwrap_or_default().into())
}
