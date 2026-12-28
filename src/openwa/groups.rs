//! `/groups/*`.

use serde_json::{Value, json};

use super::{Answer, Ask, ready, word};
use crate::gowa::{known, rows};
use crate::waha::message::{ours, theirs};

fn short(g: &Value) -> Value {
    known(json!({ "id": g["id"], "name": g["name"], "linkedParentJID": g["community"] }))
}

pub(super) async fn list(ask: Ask) -> Answer {
    ready(&ask).await?;
    let skip = ask.number("offset")?.unwrap_or(0).max(0) as usize;
    let take = ask.number("limit")?.map_or(usize::MAX, |n| n.max(1) as usize);
    let found = rows(ask.call("groups.list", json!({})).await?);
    Ok(found.iter().skip(skip).take(take).map(short).collect())
}

pub(super) async fn get(ask: Ask) -> Answer {
    ready(&ask).await?;
    let mut g = ask.call("groups.get", json!({ "group": ask.need("groupId")? })).await?;
    let person = |p: &Value| {
        let phone = [&p["phone"], &p["id"]].into_iter().find_map(Value::as_str).unwrap_or_default();
        let role = word(&p["role"]);
        let first = matches!(role, "owner" | "superadmin");
        known(json!({ "id": theirs(word(&p["id"])), "number": phone.split('@').next(), "name": p["name"],
                      "isAdmin": first || role == "admin", "isSuperAdmin": first }))
    };
    let people: Vec<Value> = rows(g["participants"].take()).iter().map(person).collect();
    let mut told = short(&g);
    let more = known(json!({
        "description": g["description"], "owner": g["owner"].as_str().map(theirs), "createdAt": g["created_at"],
        "participants": people, "announce": g["settings"]["only_admins_send"], "locked": g["settings"]["only_admins_edit"],
        "ephemeralSeconds": g["settings"]["disappearing_seconds"],
    }));
    if let (Value::Object(told), Value::Object(more)) = (&mut told, more) {
        told.extend(more);
    }
    Ok(told)
}

fn people(ask: &Ask) -> Vec<String> {
    ask.list("participants").iter().map(|p| ours(p)).collect()
}

pub(super) async fn create(ask: Ask) -> Answer {
    ready(&ask).await?;
    let made = ask.call("groups.create", json!({ "name": ask.need("name")?, "participants": people(&ask) })).await?;
    let mut told = short(&made);
    told["participantsCount"] = rows(made["participants"].clone()).len().into();
    told["isAdmin"] = true.into();
    Ok(told)
}

async fn change(ask: Ask, op: &str, what: &str) -> Answer {
    ready(&ask).await?;
    let done = rows(ask.call(op, json!({ "group": ask.need("groupId")?, "participants": people(&ask) })).await?);
    let one = |c: &Value| {
        let fine = c["ok"] == true;
        let status = if fine { Some(200) } else { c["error"].as_str().and_then(|e| e.parse::<u16>().ok()) };
        known(json!({ "id": theirs(word(&c["id"])), "success": fine, "status": status, "message": c["error"] }))
    };
    let results: Vec<Value> = done.iter().map(one).collect();
    let fine = results.iter().all(|r| r["success"] == true);
    let told =
        if fine { format!("Participants {what} successfully") } else { format!("Some participants were not {what}") };
    Ok(json!({ "success": fine, "message": told, "results": results }))
}

pub(super) async fn add(ask: Ask) -> Answer {
    change(ask, "groups.add", "added").await
}

pub(super) async fn remove(ask: Ask) -> Answer {
    change(ask, "groups.remove", "removed").await
}

pub(super) async fn promote(ask: Ask) -> Answer {
    change(ask, "groups.promote", "promoted").await
}

pub(super) async fn demote(ask: Ask) -> Answer {
    change(ask, "groups.demote", "demoted").await
}
