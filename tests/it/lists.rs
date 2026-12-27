//! Lists: every filter leaves out what does not fit, and pages give each row once.

use std::collections::BTreeSet;

use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::core::now;
use wavepost::engine::{Change, ChatChange, Inbound, LinkEvent};

use crate::common::Api;
use crate::content::{received, words};
use crate::payloads::media;

const ANA: &str = "6281200000001@s.whatsapp.net";
const BUDI: &str = "6281200000002@s.whatsapp.net";
const TEAM: &str = "120363000000000001@g.us";
const NEWS: &str = "120363000000000002@newsletter";
const DAY: i64 = 86_400;

fn ids(answer: &Value) -> Vec<String> {
    answer["messages"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
}

fn chats(answer: &Value) -> Vec<String> {
    answer["chats"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap().to_owned()).collect()
}

async fn write(api: &Api, id: &str, chat: &str, content: Content, at: i64) {
    let message = Inbound { chat: chat.into(), sender: chat.into(), at, ..received(id, content, None) };
    api.whatsapp.deliver("shop", message).await.unwrap();
}

async fn on_phone(api: &Api, chat: &str, change: ChatChange) {
    api.whatsapp.tell("shop", LinkEvent::Chat { chat: chat.into(), change, old: false }).await;
}

#[tokio::test]
async fn every_filter_of_the_messages_leaves_out_the_rest() {
    let mut api = Api::linked().await;
    let today = now();
    // Two chats, three days, and four messages in the same second.
    for (day, at) in [(2, today - 2 * DAY), (1, today - DAY), (0, today)] {
        for (name, chat) in [("ANA", ANA), ("BUDI", BUDI)] {
            write(&api, &format!("{name}{day}"), chat, words(&format!("bread {day}")), at).await;
            write(&api, &format!("{name}{day}B"), chat, words("tea"), at).await;
        }
    }
    let photo = Content::Image { file: media("image/jpeg"), caption: None, view_once: false, compress: false };
    write(&api, "PHOTO", ANA, photo, today).await;
    let mine = api.call("messages.send_text", json!({ "to": ANA, "text": "Fresh bread", "wait_seconds": 10 })).await;
    let mine = mine["id"].as_str().unwrap().to_owned();
    for _ in 0..500 {
        if api.call("messages.get", json!({ "id": mine })).await["state"] == "read" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }

    let mut list = async |filter: Value| {
        let mut filter = filter;
        filter["limit"] = 200.into();
        filter["count"] = true.into();
        let answer = api.call("messages.list", filter.clone()).await;
        let found: BTreeSet<String> = ids(&answer).into_iter().collect();
        assert_eq!(answer["total"], found.len(), "{filter}");
        found
    };
    let set = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<BTreeSet<String>>();
    assert_eq!(list(json!({})).await.len(), 14);
    let budi = set(&["BUDI0", "BUDI0B", "BUDI1", "BUDI1B", "BUDI2", "BUDI2B"]);
    assert_eq!(list(json!({ "chat": BUDI })).await, budi);
    assert_eq!(list(json!({ "from_me": true })).await, set(&[&mine]));
    assert_eq!(list(json!({ "from_me": false })).await.len(), 13);
    assert_eq!(list(json!({ "with_files": true })).await, set(&["PHOTO"]));
    assert_eq!(list(json!({ "state": "read" })).await, set(&[&mine]));
    assert_eq!(list(json!({ "state": "failed" })).await, set(&[]));
    // Both ends count.
    let yesterday = json!({ "since": today - DAY, "until": today - DAY });
    assert_eq!(list(yesterday).await, set(&["ANA1", "ANA1B", "BUDI1", "BUDI1B"]));
    assert_eq!(list(json!({ "until": today - DAY - 1 })).await, set(&["ANA2", "ANA2B", "BUDI2", "BUDI2B"]));
    let bread = set(&["ANA0", "ANA1", "ANA2", &mine]);
    assert_eq!(list(json!({ "chat": ANA, "query": "bread" })).await, bread);
    let all = json!({ "chat": ANA, "query": "bread", "from_me": false, "since": today });
    assert_eq!(list(all).await, set(&["ANA0"]));

    // Pages, by the place of the last row and by number.
    let whole = ids(&api.call("messages.list", json!({ "limit": 200 })).await);
    let (mut seen, mut before) = (Vec::new(), Value::Null);
    loop {
        let mut page = json!({ "limit": 4 });
        if !before.is_null() {
            page["before"] = before;
        }
        let answer = api.call("messages.list", page).await;
        seen.extend(ids(&answer));
        before = answer["next_before"].clone();
        if before.is_null() {
            break;
        }
    }
    assert_eq!(seen, whole);
    let mut seen = Vec::new();
    for offset in [0, 5, 10] {
        seen.extend(ids(&api.call("messages.list", json!({ "limit": 5, "offset": offset })).await));
    }
    assert_eq!(seen, whole);
}

#[tokio::test]
async fn every_filter_of_the_chats_leaves_out_the_rest() {
    let mut api = Api::linked().await;
    let start = now() - 100;
    let people: Vec<String> = (1..=5).map(|n| format!("628120000000{n}@s.whatsapp.net")).collect();
    for (n, chat) in people.iter().map(String::as_str).chain([TEAM, NEWS]).enumerate() {
        write(&api, &format!("M{n}"), chat, words("hello"), start + n as i64).await;
    }
    on_phone(&api, &people[0], ChatChange::Pinned(true)).await;
    on_phone(&api, &people[1], ChatChange::Archived(true)).await;
    on_phone(&api, &people[2], ChatChange::Muted(-1)).await;
    on_phone(&api, &people[3], ChatChange::Muted(now() + 3600)).await;
    // The time of this one is over, so it makes a sound again.
    on_phone(&api, &people[4], ChatChange::Muted(now() - 5)).await;
    for chat in &people[1..] {
        on_phone(&api, chat, ChatChange::Read(true)).await;
    }
    let p = |n: usize| people[n].clone();
    let order = [p(0), NEWS.into(), TEAM.into(), p(4), p(3), p(2), p(1)];

    let mut list = async |filter: Value| {
        let answer = api.call("chats.list", filter.clone()).await;
        let found = chats(&answer);
        assert_eq!(answer["total"], found.len(), "{filter}");
        found
    };
    assert_eq!(list(json!({})).await, order, "the pinned one first, then the newest");
    assert_eq!(list(json!({ "pinned": true })).await, [p(0)]);
    assert_eq!(list(json!({ "pinned": false })).await, order[1..]);
    assert_eq!(list(json!({ "archived": true })).await, [p(1)]);
    assert_eq!(list(json!({ "archived": false })).await, order[..6]);
    assert_eq!(list(json!({ "muted": true })).await, [p(3), p(2)]);
    assert_eq!(list(json!({ "muted": false })).await, [p(0), NEWS.into(), TEAM.into(), p(4), p(1)]);
    assert_eq!(list(json!({ "kind": "group" })).await, [TEAM]);
    assert_eq!(list(json!({ "kind": "channel" })).await, [NEWS]);
    assert_eq!(list(json!({ "kind": "person" })).await, [p(0), p(4), p(3), p(2), p(1)]);
    assert_eq!(list(json!({ "kind": "person", "unread": true })).await, [p(0)]);
    assert_eq!(list(json!({ "unanswered": true })).await, [p(0), p(4), p(3), p(2), p(1)]);
    assert_eq!(list(json!({ "query": "0000003" })).await, [p(2)]);
    assert_eq!(list(json!({ "query": "0000003", "pinned": true })).await, Vec::<String>::new());

    // Two pages of three do not overlap and keep the order. The total counts all of them.
    let mut seen = Vec::new();
    for offset in [0, 3, 6] {
        let page = api.call("chats.list", json!({ "limit": 3, "offset": offset })).await;
        assert_eq!(page["total"], 7);
        seen.extend(chats(&page));
    }
    assert_eq!(seen, order);
    let (status, _) = api.ask("owner", "GET", "/v1/devices/shop/chats?kind=robot", Value::Null).await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn the_list_says_who_wrote_last() {
    let mut api = Api::linked().await;
    write(&api, "Q1", ANA, words("Are you open?"), now()).await;
    let chat = api.call("chats.get", json!({ "chat": ANA })).await;
    assert_eq!((&chat["last_text"], &chat["last_from_me"]), (&json!("Are you open?"), &json!(false)));
    let yes = api.call("messages.send_text", json!({ "to": ANA, "text": "Yes", "wait_seconds": 10 })).await;
    let chat = api.call("chats.get", json!({ "chat": ANA })).await;
    assert_eq!((&chat["last_text"], &chat["last_from_me"]), (&json!("Yes"), &json!(true)));
    assert_eq!(chat["last_kind"], "text");
    assert!(chat["last_state"].is_string(), "{chat}");

    // A deleted message leaves its place without its words, and a vote is no message of its own.
    let gone = Change::Revoke { target: "Q1".into(), by_admin: false };
    let gone = Inbound { chat: ANA.into(), sender: ANA.into(), ..received("C1", words(""), Some(gone)) };
    api.whatsapp.deliver("shop", gone).await.unwrap();
    let all = api.call("messages.list", json!({ "chat": ANA })).await;
    assert_eq!(ids(&all), [yes["id"].as_str().unwrap(), "Q1"]);
    assert!(all["messages"][1]["text"].is_null() && all["messages"][1]["deleted_at"].is_i64());
    let found = api.call("messages.list", json!({ "query": "open" })).await;
    assert_eq!(ids(&found), Vec::<String>::new(), "deleted words are not found");
}
