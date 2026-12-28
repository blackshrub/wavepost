//! `/group/*`.

use serde_json::{Value, json};

use super::{Answer, Ask, done, need, ready, word, wrong};
use crate::core::ApiError;
use crate::evolution_api::address;
use crate::gowa::rows;
use crate::webhook::rfc3339;

/// What Go writes for a time that is not known.
pub(super) const NEVER: &str = "0001-01-01T00:00:00Z";

pub(super) fn time(at: &Value) -> String {
    at.as_i64().map_or_else(|| NEVER.to_owned(), rfc3339)
}

fn person(p: &Value) -> Value {
    let role = word(&p["role"]);
    let first = matches!(role, "owner" | "superadmin");
    json!({ "JID": p["id"], "PhoneNumber": word(&p["phone"]), "LID": word(&p["lid"]), "IsAdmin": first || role == "admin",
            "IsSuperAdmin": first, "DisplayName": "", "Error": 0, "AddRequest": null })
}

/// A group with every field that stands in WuzAPI's.
pub(super) fn told(g: &Value) -> Value {
    let (state, people) = (&g["settings"], rows(g["participants"].clone()));
    let (owner, about) = (word(&g["owner"]), word(&g["description"]));
    let timer = state["disappearing_seconds"].as_u64().unwrap_or(0);
    let hidden = |id: &str| id.ends_with("@lid");
    json!({
        "JID": g["id"], "OwnerJID": owner, "OwnerPN": if hidden(owner) { "" } else { owner },
        "Name": word(&g["name"]), "NameSetAt": time(&g["named_at"]), "NameSetBy": "", "NameSetByPN": "",
        "Topic": about, "TopicID": "", "TopicSetAt": time(&g["described_at"]), "TopicSetBy": "", "TopicSetByPN": "",
        "TopicDeleted": false, "IsLocked": state["only_admins_edit"] == true, "IsAnnounce": state["only_admins_send"] == true,
        "AnnounceVersionID": "", "IsEphemeral": timer > 0, "DisappearingTimer": timer, "IsIncognito": g["hides_numbers"] == true,
        "IsParent": g["is_community"] == true, "DefaultMembershipApprovalMode": "", "LinkedParentJID": word(&g["community"]),
        "IsDefaultSubGroup": g["is_announcement_group"] == true, "IsJoinApprovalRequired": state["approve_members"] == true,
        "AddressingMode": if people.iter().any(|p| hidden(word(&p["id"]))) { "lid" } else { "pn" },
        "GroupCreated": time(&g["created_at"]), "CreatorCountryCode": word(&g["creator_country"]), "ParticipantVersionID": "",
        "ParticipantCount": g["participant_count"].as_u64().unwrap_or(people.len() as u64),
        "Participants": people.iter().map(person).collect::<Vec<_>>(),
        "MemberAddMode": if state["members_can_add"] == false { "admin_add" } else { "all_member_add" },
        "Suspended": g["suspended"] == true,
    })
}

pub(super) async fn list(ask: Ask) -> Answer {
    ready(&ask)?;
    let found = rows(ask.call("groups.list", json!({ "details": true })).await?);
    Ok(json!({ "Groups": found.iter().map(told).collect::<Vec<_>>() }))
}

fn asked(ask: &Ask) -> Result<String, ApiError> {
    ask.text("groupjid").map(|id| whole(&id)).ok_or_else(|| wrong("missing groupJID parameter"))
}

fn whole(id: &str) -> String {
    let id = address(id);
    if id.contains('@') { id } else { format!("{id}@g.us") }
}

fn which(ask: &Ask) -> Result<String, ApiError> {
    ask.text("groupjid").map(|id| whole(&id)).ok_or_else(|| wrong("could not parse Group JID"))
}

pub(super) async fn info(ask: Ask) -> Answer {
    ready(&ask)?;
    Ok(told(&ask.call("groups.get", json!({ "group": asked(&ask)? })).await?))
}

pub(super) async fn invite(ask: Ask) -> Answer {
    ready(&ask)?;
    let op = if ask.is("reset") { "groups.reset_invite" } else { "groups.invite" };
    let found = ask.call(op, json!({ "group": asked(&ask)? })).await?;
    Ok(json!({ "InviteLink": found["link"] }))
}

fn people_in(ask: &Ask, name: &str) -> Vec<String> {
    ask.list(name).iter().map(|p| address(p)).collect()
}

pub(super) async fn create(ask: Ask) -> Answer {
    ready(&ask)?;
    let (name, people) = (need(&ask, "Name")?, people_in(&ask, "participants"));
    if people.is_empty() {
        return Err(wrong("missing Participants in Payload"));
    }
    let anybody = match ask.text("memberaddmode").as_deref() {
        None => None,
        Some("admin_add") => Some(false),
        Some("all_member_add") => Some(true),
        _ => return Err(wrong("invalid MemberAddMode in Payload, must be admin_add or all_member_add")),
    };
    let wish = json!({ "name": name, "participants": people, "settings": { "members_can_add": anybody } });
    Ok(told(&ask.call("groups.create", wish).await?))
}

pub(super) async fn join(ask: Ask) -> Answer {
    ready(&ask)?;
    ask.call("groups.join", json!({ "invite": need(&ask, "Code")? })).await?;
    Ok(done("Group joined successfully"))
}

pub(super) async fn preview(ask: Ask) -> Answer {
    ready(&ask)?;
    Ok(told(&ask.call("groups.preview", json!({ "invite": need(&ask, "Code")? })).await?))
}

/// Carries out one change of a group and answers with the words of WuzAPI.
async fn change(ask: Ask, op: &str, mut wish: Value, text: &str) -> Answer {
    ready(&ask)?;
    wish["group"] = which(&ask)?.into();
    ask.call(op, wish).await?;
    Ok(done(text))
}

pub(super) async fn leave(ask: Ask) -> Answer {
    change(ask, "groups.leave", json!({}), "Group left successfully").await
}

pub(super) async fn name(ask: Ask) -> Answer {
    let wish = json!({ "name": need(&ask, "Name")? });
    change(ask, "groups.rename", wish, "Group Name set successfully").await
}

pub(super) async fn topic(ask: Ask) -> Answer {
    let wish = json!({ "description": need(&ask, "Topic")? });
    change(ask, "groups.describe", wish, "Group Topic set successfully").await
}

pub(super) async fn photo(ask: Ask) -> Answer {
    let picture = super::send::file(&ask, "Image")?;
    let mut told =
        change(ask, "groups.set_picture", json!({ "picture": picture }), "Group Photo set successfully").await?;
    // WhatsApp's id of the picture is not kept here.
    told["PictureID"] = "".into();
    Ok(told)
}

pub(super) async fn remove_photo(ask: Ask) -> Answer {
    change(ask, "groups.remove_picture", json!({}), "Group Photo removed successfully").await
}

pub(super) async fn announce(ask: Ask) -> Answer {
    let wish = json!({ "only_admins_send": ask.is("announce") });
    change(ask, "groups.settings", wish, "Group Announce set successfully").await
}

pub(super) async fn locked(ask: Ask) -> Answer {
    let wish = json!({ "only_admins_edit": ask.is("locked") });
    change(ask, "groups.settings", wish, "Group Locked setting updated successfully").await
}

pub(super) async fn ephemeral(ask: Ask) -> Answer {
    let seconds = match need(&ask, "Duration")?.as_str() {
        "24h" => 86_400,
        "7d" => 604_800,
        "90d" => 7_776_000,
        "off" => 0,
        _ => return Err(wrong("invalid duration. Use: 24h, 7d, 90d, or off")),
    };
    let wish = json!({ "disappearing_seconds": seconds });
    change(ask, "groups.settings", wish, "Disappearing timer set successfully").await
}

pub(super) async fn people(ask: Ask) -> Answer {
    let people = people_in(&ask, "phone");
    if people.is_empty() {
        return Err(wrong("missing Phone in Payload"));
    }
    let op = match need(&ask, "Action")?.as_str() {
        "add" => "groups.add",
        "remove" => "groups.remove",
        "promote" => "groups.promote",
        "demote" => "groups.demote",
        _ => return Err(wrong("invalid Action in Payload")),
    };
    change(ask, op, json!({ "participants": people }), "Group Participants updated successfully").await
}
