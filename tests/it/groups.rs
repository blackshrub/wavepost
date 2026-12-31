//! Groups: an answer that does not wait for a thousand phones, and several numbers of one server in the same group.

use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::engine::{Change, Inbound, LinkEvent};
use wavepost::ops::types::Address;
use wavepost::ops::whatsapp::Action;

use crate::common::Api;
use crate::content::{received, words};
use crate::people::told;

const GROUP: &str = "120363000000000009@g.us";
const ANA: &str = "6281200000001@s.whatsapp.net";

fn in_group(id: &str, from: &str, content: Content, change: Option<Change>) -> Inbound {
    Inbound { chat: GROUP.into(), sender: from.into(), ..received(id, content, change) }
}

#[tokio::test]
async fn a_large_group_does_not_hold_up_the_answer() {
    let mut api = Api::linked().await;
    // WhatsApp takes its time, as it does for a group with a thousand phones.
    api.whatsapp.lose_answers.store(true, Relaxed);
    let from = Instant::now();
    let now = api.call("messages.send_text", json!({ "to": GROUP, "text": "Good morning" })).await;
    assert!(from.elapsed() < Duration::from_secs(1), "{:?}", from.elapsed());
    let from = Instant::now();
    let later = api.call("messages.send_text", json!({ "to": GROUP, "text": "And lunch", "wait_seconds": 1 })).await;
    let took = from.elapsed();
    assert!(took >= Duration::from_secs(1) && took < Duration::from_secs(4), "{took:?}");
    assert!(["queued", "sending"].contains(&later["state"].as_str().unwrap()), "{later}");
    // Whoever asked has the id, and the message goes on by itself.
    for id in [&now["id"], &later["id"]] {
        let id = id.as_str().unwrap().to_owned();
        api.whatsapp.tell("shop", LinkEvent::Ack { id: id.clone(), refused: None }).await;
        assert_eq!(api.call("messages.get", json!({ "id": id })).await["state"], "accepted");
    }
}

#[tokio::test]
async fn a_reaction_in_a_group_reaches_every_number_of_the_server() {
    let mut api = Api::linked().await;
    api.call("devices.create", json!({ "id": "till" })).await;
    let get = async |path: &str| api.ask("owner", "GET", &format!("/v1/devices/{path}"), Value::Null).await.1;
    get("till/qr").await;
    let mut own = Value::Null;
    for _ in 0..500 {
        own = get("till").await["jid"].clone();
        if own.is_string() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let till = own.as_str().expect("the second number is linked");
    for device in ["shop", "till"] {
        api.whatsapp.deliver(device, in_group("G1", ANA, words("Who opens tomorrow?"), None)).await.unwrap();
    }
    // The second number reacts on its phone. Its own device hears it as its own, the first one from a member.
    let other = Content::Other { kind: "change".into(), text: None };
    let heart = || Some(Change::Reaction { target: "G1".into(), emoji: "🙋".into() });
    let own = Inbound { from_me: true, ..in_group("R1", till, other.clone(), heart()) };
    api.whatsapp.deliver("till", own).await.unwrap();
    api.whatsapp.deliver("shop", in_group("R1", till, other, heart())).await.unwrap();

    for device in ["shop", "till"] {
        let message = get(&format!("{device}/messages/G1")).await;
        let reactions = message["reactions"].as_array().unwrap();
        assert_eq!((reactions.len(), &reactions[0]["emoji"]), (1, &json!("🙋")), "{device}: {message}");
    }
    let events = told(&mut api, "message.reaction").await;
    assert_eq!(events.len(), 2, "{events:#?}");
    assert!(events.iter().all(|e| e["chat_id"] == GROUP && e["reacted_message_id"] == "G1"), "{events:#?}");
    assert_eq!(events.iter().filter(|e| e["is_from_me"] == true).count(), 1);
}

/// How often WhatsApp was asked for something.
fn asked(api: &Api, what: fn(&Action) -> bool) -> usize {
    api.whatsapp.asked.lock().iter().filter(|a| what(a)).count()
}

#[tokio::test]
async fn a_new_group_says_who_is_missing_and_takes_its_settings() {
    let mut api = Api::linked().await;
    let wish = json!({
        "name": "Team", "participants": ["6281200000001", "6281200000403"],
        "settings": { "only_admins_send": true, "members_can_add": false },
    });
    let made = api.call("groups.create", wish.clone()).await;
    let missing = &made["not_added"];
    assert_eq!((missing.as_array().unwrap().len(), &missing[0]["id"]), (1, &json!("6281200000403@s.whatsapp.net")));
    assert_eq!((&missing[0]["error"], &missing[0]["invite_code"]), (&json!("403"), &json!("DEMOINVITE")));
    assert_eq!(made["participants"].as_array().unwrap().len(), 2, "{made}");
    assert!(made["settings_error"].is_null(), "{made}");
    let read = api.call("groups.get", json!({ "group": made["id"] })).await;
    let settings = |g: &Value| (g["settings"]["only_admins_send"].clone(), g["settings"]["members_can_add"].clone());
    assert_eq!((settings(&made), settings(&read)), ((json!(true), json!(false)), (json!(true), json!(false))));

    // The group is there although WhatsApp refused a setting, and the answer says which one.
    api.whatsapp.refuses.lock().insert("settings");
    let made = api.call("groups.create", wish).await;
    assert_eq!(made["settings_error"], "members_can_add: WhatsApp refused it.");
    assert!(made["id"].as_str().unwrap().ends_with("@g.us"));
    // A setting that does not exist is no wish that gets lost.
    let wrong = json!({ "name": "Team", "participants": [], "settings": { "only_admin_send": true } });
    assert_eq!(api.ask("owner", "POST", "/v1/devices/shop/groups", wrong).await.0, 400);
}

#[tokio::test]
async fn a_lost_answer_does_not_make_two_groups() {
    let mut api = Api::linked().await;
    api.call("groups.create", json!({ "name": "Choir", "participants": [] })).await;
    api.whatsapp.silent.lock().insert("groups.create");
    let made = api.call("groups.create", json!({ "name": "Team", "participants": ["6281200000001"] })).await;
    assert_eq!((&made["name"], made["participants"].as_array().unwrap().len()), (&json!("Team"), 2));
    let all = api.call("groups.list", json!({ "search": "team" })).await;
    assert_eq!((all.as_array().unwrap().len(), &all[0]["id"]), (1, &made["id"]));

    // Where the list does not have it, nobody is told to try again without looking.
    let gone = json!({ "name": "Band", "participants": [] });
    api.whatsapp.world.lock().loses = true;
    let (status, answer) = api.ask("owner", "POST", "/v1/devices/shop/groups", gone).await;
    let text = answer["error"]["message"].as_str().or(answer["message"].as_str()).unwrap_or_default().to_owned();
    assert_eq!(status, 504, "{answer}");
    assert!(text.contains("groups.list"), "{answer}");
}

#[tokio::test]
async fn an_unconfirmed_group_never_changes_an_older_group_or_runs_twice() {
    let mut api = Api::linked().await;
    let first = api.call("groups.create", json!({ "name": "Team", "participants": [] })).await;
    let wish = json!({ "name": "Team", "participants": [], "settings": { "only_admins_send": true } });
    let create = async || {
        let answer = api
            .http
            .post(format!("{}/v1/devices/shop/groups", api.base))
            .bearer_auth("owner")
            .header("idempotency-key", "second-team")
            .json(&wish)
            .send()
            .await
            .unwrap();
        (answer.status().as_u16(), answer.json::<Value>().await.unwrap())
    };
    api.whatsapp.silent.lock().insert("groups.create");
    api.whatsapp.world.lock().loses = true;
    let (status, answer) = create().await;
    assert_eq!((status, &answer["error"]["code"]), (504, &json!("WA_NO_ANSWER")), "{answer}");
    api.whatsapp.silent.lock().remove("groups.create");
    api.whatsapp.world.lock().loses = false;
    let (status, answer) = create().await;
    assert_eq!((status, &answer["error"]["code"]), (409, &json!("REQUEST_OUTCOME_UNKNOWN")), "{answer}");
    let all = api.call("groups.list", json!({ "search": "Team", "details": true })).await;
    assert_eq!(all.as_array().unwrap().len(), 1);
    assert_eq!(all[0]["id"], first["id"]);
    assert_ne!(all[0]["settings"]["only_admins_send"], true);
}

#[tokio::test]
async fn a_long_list_of_groups_comes_in_pages() {
    let mut api = Api::linked().await;
    for n in 0..25 {
        let people = if n % 10 == 0 { json!(["6281200000001"]) } else { json!([]) };
        api.call("groups.create", json!({ "name": format!("Shop {n:02}"), "participants": people })).await;
    }
    api.call("groups.create", json!({ "name": "Choir", "participants": ["6281200000001"] })).await;
    let names = |all: &Value| -> Vec<String> {
        all.as_array().unwrap().iter().map(|g| g["name"].as_str().unwrap().to_owned()).collect()
    };
    let page = |offset: u32| json!({ "search": "shop", "limit": 10, "offset": offset });
    assert_eq!(names(&api.call("groups.list", page(0)).await)[..2], ["Shop 00", "Shop 01"]);
    let last = api.call("groups.list", page(20)).await;
    assert_eq!(names(&last), ["Shop 20", "Shop 21", "Shop 22", "Shop 23", "Shop 24"]);
    assert!(last[0]["participants"].is_null());
    let with = api.call("groups.list", json!({ "member": "6281200000001" })).await;
    assert_eq!(names(&with), ["Choir", "Shop 00", "Shop 10", "Shop 20"]);
    assert!(with[0]["participants"].is_null(), "nobody asked for the people");
    let two =
        api.call("groups.list", json!({ "member": "6281200000001", "details": true, "limit": 2, "offset": 1 })).await;
    assert_eq!(names(&two), ["Shop 00", "Shop 10"]);
    assert_eq!(two[0]["participants"].as_array().unwrap().len(), 2);
    assert!(names(&api.call("groups.list", json!({ "search": "nobody" })).await).is_empty());
}

#[tokio::test]
async fn equal_questions_about_a_group_reach_whatsapp_once() {
    let mut api = Api::linked().await;
    let group = api.call("groups.create", json!({ "name": "Team", "participants": [] })).await["id"].clone();
    let gets = |api: &Api| asked(api, |a| matches!(a, Action::GroupGet(_)));
    let path = format!("/v1/devices/shop/groups/{}", group.as_str().unwrap());
    let before = gets(&api);
    let many = futures_util::future::join_all((0..50).map(|_| api.ask("owner", "GET", &path, Value::Null))).await;
    assert!(many.iter().all(|(status, g)| *status == 200 && g["name"] == "Team"), "{many:?}");
    assert_eq!(gets(&api) - before, 1);
    // What this number changes, and what others change, is there in the next answer.
    api.call("groups.rename", json!({ "group": group, "name": "Crew" })).await;
    assert_eq!(api.call("groups.get", json!({ "group": group })).await["name"], "Crew");
    // An empty text takes the description away.
    for (words, shown) in [("Work", json!("Work")), ("", Value::Null)] {
        api.call("groups.describe", json!({ "group": group, "description": words })).await;
        assert_eq!(api.call("groups.get", json!({ "group": group })).await["description"], shown);
    }
    let id = Address(group.as_str().unwrap().into());
    api.whatsapp.world.lock().groups.get_mut(&id.0).unwrap().name = Some("Band".into());
    let data = json!({ "chat_id": group, "changes": ["name"], "name": "Band" });
    api.whatsapp.tell("shop", LinkEvent::Group { event: "group.info", data }).await;
    assert_eq!(api.call("groups.get", json!({ "group": group })).await["name"], "Band");
}

#[tokio::test]
async fn the_list_of_chats_shows_the_names_of_groups() {
    let mut api = Api::linked().await;
    let made = api.call("groups.create", json!({ "name": "Team", "participants": [] })).await;
    let known = made["id"].as_str().unwrap().to_owned();
    // A group from before this server was linked: nobody has asked for it yet.
    let mut older = api.whatsapp.world.lock().groups[&known].clone();
    (older.id, older.name) = (GROUP.into(), Some("Family".into()));
    api.whatsapp.world.lock().groups.insert(GROUP.into(), older);
    let lists = |api: &Api| asked(api, |a| matches!(a, Action::GroupList(_)));
    api.whatsapp.deliver("shop", in_group("G1", ANA, words("Hi"), None)).await.unwrap();
    let team = Inbound { chat: known.clone(), ..in_group("G2", ANA, words("Hi"), None) };
    api.whatsapp.deliver("shop", team).await.unwrap();
    let mut shown = Vec::new();
    for _ in 0..300 {
        let all = api.call("chats.list", json!({})).await;
        shown = all["chats"].as_array().unwrap().iter().map(|c| c["name"].clone()).collect();
        if !shown.contains(&Value::Null) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    shown.sort_by_key(Value::to_string);
    assert_eq!(shown, ["Family", "Team"]);
    assert_eq!(lists(&api), 1);
    // A group that WhatsApp does not list is no reason to ask with every message.
    for n in 0..5 {
        let chat = format!("12036300000000001{n}@g.us");
        let one = Inbound { chat, ..in_group(&format!("X{n}"), ANA, words("Hi"), None) };
        api.whatsapp.deliver("shop", one).await.unwrap();
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(lists(&api), 1);
    let data = json!({ "chat_id": known, "changes": ["name"], "name": "Crew" });
    api.whatsapp.tell("shop", LinkEvent::Group { event: "group.info", data }).await;
    let all = api.call("chats.list", json!({ "query": "crew" })).await;
    assert!(all.to_string().contains(&known), "{all}");
}

#[tokio::test]
async fn a_group_says_what_this_number_may_do_in_it() {
    let mut api = Api::linked().await;
    let made = api.call("groups.create", json!({ "name": "Team", "participants": ["6281200000001"] })).await;
    assert_eq!((&made["role"], &made["can_write"]), (&json!("owner"), &json!(true)));
    let id = made["id"].as_str().unwrap().to_owned();
    let own = made["participants"][0]["id"].clone();
    api.call("groups.member_label", json!({ "group": id, "label": "Support" })).await;
    let mut look = async |change: fn(&mut wavepost::ops::types::Group)| {
        change(api.whatsapp.world.lock().groups.get_mut(&id).unwrap());
        // Another question than the last one, so that nothing kept answers it.
        api.call("groups.list", json!({ "details": true })).await[0].clone()
    };
    let g = look(|g| g.participants[0].role = "member".into()).await;
    assert_eq!((&g["role"], &g["can_write"]), (&json!("member"), &json!(true)));
    assert_eq!((&g["participants"][0]["id"], &g["participants"][0]["label"]), (&own, &json!("Support")));
    assert!(g["participants"][1]["label"].is_null());
    let g = look(|g| g.settings.get_or_insert_default().only_admins_send = true).await;
    assert_eq!(g["can_write"], false);
    let g = look(|g| g.participants[0].role = "admin".into()).await;
    assert_eq!(g["can_write"], true);
    let g = look(|g| g.suspended = true).await;
    assert_eq!(g["can_write"], false);
}

#[tokio::test]
async fn an_invite_link_shows_the_picture_before_joining() {
    let mut api = Api::linked().await;
    let made = api.call("groups.create", json!({ "name": "Team", "participants": [] })).await;
    let link = api.call("groups.invite", json!({ "group": made["id"] })).await["link"].clone();
    assert!(api.call("groups.preview", json!({ "invite": link })).await["picture_url"].is_null());
    api.whatsapp.world.lock().pictures.insert(made["id"].as_str().unwrap().into(), "team".into());
    let seen = api.call("groups.preview", json!({ "invite": link })).await;
    assert_eq!(seen["picture_url"], "https://example.com/team.jpg");
    assert!(seen["role"].is_null(), "this number is not in the group yet");
}

#[tokio::test]
async fn an_edit_keeps_and_changes_who_is_mentioned() {
    let mut api = Api::linked().await;
    let first = json!({
        "to": GROUP, "text": "@6281200000001 and @6281200000002, at nine?", "wait_seconds": 5,
        "mentions": ["6281200000001", "6281200000002"],
    });
    let id = api.call("messages.send_text", first).await["id"].clone();
    let last = |api: &Api| {
        let all = api.whatsapp.asked.lock();
        let edit = all.iter().rev().find_map(|a| if let Action::Edit(e) = a { Some(e.clone()) } else { None }).unwrap();
        (edit.mentions.into_iter().map(|a| a.0).collect::<Vec<_>>(), edit.mention_all)
    };
    // Whose number is still in the text stays mentioned, without a word about it.
    api.call("messages.edit", json!({ "id": id, "text": "@6281200000001, at ten?" })).await;
    assert_eq!(last(&api), (vec![ANA.to_owned()], false));
    let other =
        json!({ "id": id, "text": "@6281200000003, at ten?", "mentions": ["6281200000003"], "mention_all": true });
    api.call("messages.edit", other).await;
    assert_eq!(last(&api), (vec!["6281200000003@s.whatsapp.net".to_owned()], true));
    api.call("messages.edit", json!({ "id": id, "text": "At ten", "mentions": [] })).await;
    assert_eq!(last(&api), (vec![], false));
    let id = api.call("messages.send_text", json!({ "to": ANA, "text": "Hi", "wait_seconds": 5 })).await["id"].clone();
    let path = format!("/v1/devices/shop/messages/{}", id.as_str().unwrap());
    let (status, answer) = api.ask("owner", "PUT", &path, json!({ "text": "Hi all", "mention_all": true })).await;
    assert_eq!(status, 400, "{answer}");
}

#[tokio::test]
async fn a_group_from_long_ago_keeps_its_name() {
    let mut api = Api::linked().await;
    for to in ["6281200000001-1400000000", "6281200000001-1400000000@g.us"] {
        api.call("messages.send_text", json!({ "to": to, "text": "Hi", "wait_seconds": 5 })).await;
        assert_eq!(api.whatsapp.sent.lock().last().unwrap().chat, "6281200000001-1400000000@g.us");
    }
    // The way people write a phone number is still read as one.
    api.call("messages.send_text", json!({ "to": "62812-0000-0001", "text": "Hi", "wait_seconds": 5 })).await;
    assert_eq!(api.whatsapp.sent.lock().last().unwrap().chat, ANA);
}

#[tokio::test]
async fn strangers_who_are_added_to_a_group_count_as_new_chats() {
    let mut api = Api::linked().await;
    let friend = "6281200000009@s.whatsapp.net";
    let known = Inbound { chat: friend.into(), sender: friend.into(), ..received("F1", words("Hi"), None) };
    api.whatsapp.deliver("shop", known).await.unwrap();
    let today = |api: &Api| {
        let sql =
            "SELECT count(*) FROM chats WHERE device_id = 'shop' AND first_out_at > 0 AND coalesce(last_in_at, 0) = 0";
        api.core.store.read_now(|c| c.query_row(sql, [], |r| r.get::<_, i64>(0))).unwrap()
    };
    let wish = json!({ "name": "Team", "participants": [friend, "6281200000001", "6281200000403"] });
    let group = api.call("groups.create", wish).await["id"].clone();
    assert_eq!(today(&api), 1, "neither who wrote before nor who was refused counts");
    api.call("groups.add", json!({ "group": group, "participants": ["6281200000001", "6281200000002"] })).await;
    assert_eq!(today(&api), 2);
}
