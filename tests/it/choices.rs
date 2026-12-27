//! What an owner chooses: what is kept, which files are refused, which way a number goes out, and who sees what.

use std::sync::Arc;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use wavepost::content::Content;
use wavepost::core::now;
use wavepost::engine::fake::Fake;
use wavepost::engine::{Change, ChatChange, Inbound, Known, LinkEvent, Past, PastChat};
use wavepost::ops::types::{Media, Origin};

use crate::automation::until;
use crate::common::Api;
use crate::content::{received, sample, words};
use crate::hooks::receiver;
use crate::people::told;

const FRIEND: &str = "6281234567890";
const FRIEND_JID: &str = "6281234567890@s.whatsapp.net";
const CHANNEL: &str = "120363000000000001@newsletter";

fn file(name: &str, mime: &str) -> Content {
    let file = Media { name: Some(name.into()), mime: Some(mime.into()), ..Media::default() };
    Content::Document { file, caption: Some("Look".into()) }
}

async fn key(api: &mut Api, devices: Value) -> String {
    let wish = json!({ "name": "One", "permissions": ["read", "send"], "devices": devices });
    api.call("keys.create", wish).await["secret"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn a_deleted_message_stays_when_asked() {
    let mut api = Api::linked().await;
    let mut kept = Vec::new();
    for (n, keep) in [false, true].into_iter().enumerate() {
        api.call("devices.change_settings", json!({ "keep_deleted": keep })).await;
        let (id, gone) = (format!("D{n}"), Change::Revoke { target: format!("D{n}"), by_admin: false });
        api.whatsapp.deliver("shop", received(&id, words("the price is 5"), None)).await.unwrap();
        api.whatsapp.deliver("shop", received(&format!("G{n}"), words(""), Some(gone))).await.unwrap();
        let there = api.call("messages.get", json!({ "id": id })).await;
        assert!(there["deleted_at"].is_i64(), "{there}");
        kept.push(there["text"].clone());
    }
    assert_eq!(kept, [Value::Null, json!("the price is 5")]);
    let found = api.call("messages.search", json!({ "query": "price" })).await;
    assert_eq!(found["messages"].as_array().unwrap().len(), 1, "{found}");
}

#[tokio::test]
async fn a_kind_of_file_can_be_refused() {
    let mut api = Api::linked().await;
    let wish = json!({ "refused_files": [" .EXE", "application/zip", ""], "fetch_files_mb": 20 });
    let set = api.call("devices.change_settings", wish).await;
    assert_eq!(set["refused_files"], json!(["exe", "application/zip"]));
    let files = [
        ("F0", file("offer.pdf.exe", "application/pdf"), 403),
        ("F1", file("offer.EXE. ", "application/pdf"), 403),
        ("F2", file("photos", "application/zip; x=1"), 403),
        ("F3", file("exe.pdf", "application/pdf"), 200),
    ];
    for (id, content, _) in &files {
        let message = Inbound { raw: Some(sample("photo.jpg")), ..received(id, content.clone(), None) };
        api.whatsapp.deliver("shop", message).await.unwrap();
    }
    until("the good file", async || !api.whatsapp.fetched.lock().is_empty()).await;
    for (id, _, wanted) in &files {
        let path = format!("{}/v1/devices/shop/messages/{id}/file", api.base);
        let answer = api.http.get(path).bearer_auth("owner").send().await.unwrap();
        assert_eq!(answer.status().as_u16(), *wanted, "{id}");
    }
    assert_eq!(api.whatsapp.fetched.lock().len(), 1, "only the good one was asked of WhatsApp");
    let many: Vec<String> = (0..101).map(|n| format!("x{n}")).collect();
    let (status, _) = api.ask("owner", "PATCH", "/v1/devices/shop/settings", json!({ "refused_files": many })).await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn a_file_opens_only_for_a_key_of_its_device_and_a_link_only_as_it_was_made() {
    let mut api = Api::linked().await;
    api.call("devices.create", json!({ "id": "other" })).await;
    let content =
        Content::Image { file: crate::payloads::media("image/jpeg"), caption: None, view_once: false, compress: false };
    let photo = Inbound { raw: Some(sample("photo.jpg")), ..received("P1", content, None) };
    api.whatsapp.deliver("shop", photo).await.unwrap();
    let link = api.call("messages.file_link", json!({ "id": "P1", "minutes": 5 })).await["url"].clone();
    let link = link.as_str().unwrap().to_owned();
    let id = api.call("messages.get", json!({ "id": "P1" })).await["content"]["file"]["id"].clone();
    let id = id.as_str().expect("the file is stored").to_owned();
    let (own, other) = (key(&mut api, json!(["shop"])).await, key(&mut api, json!(["other"])).await);
    let open = async |key: &str, id: &str| {
        let request = api.http.get(format!("{}/v1/media/{id}", api.base)).bearer_auth(key);
        request.send().await.unwrap().status().as_u16()
    };
    assert_eq!((open("owner", &id).await, open(&own, &id).await, open(&other, &id).await), (200, 200, 404));
    assert_eq!(open("nobody", &id).await, 401);
    // What a key uploads itself is in no message yet.
    let new = api.core.media.put(b"a new price list").await.unwrap();
    assert_eq!(open(&other, &new).await, 200);

    let follow = async |link: &str| {
        let link = if link.starts_with("http") { link.to_owned() } else { format!("{}{link}", api.base) };
        api.http.get(link).send().await.unwrap().status().as_u16()
    };
    assert_eq!(follow(&link).await, 200);
    let start = link.find("/files/").unwrap() + 7;
    let parts: Vec<&str> = link[start..].splitn(4, '/').collect();
    let [until, sign, _, name] = parts[..] else { panic!("{link}") };
    let longer = (until.parse::<i64>().unwrap() + 86_400).to_string();
    let none = "0".repeat(sign.len());
    for (until, sign, file) in [(&*longer, sign, &*id), (until, &*none, &*id), (until, sign, &*new), ("1", sign, &*id)]
    {
        assert_eq!(follow(&format!("/files/{until}/{sign}/{file}/{name}")).await, 403);
    }
}

#[tokio::test]
async fn the_description_of_the_api_can_be_closed() {
    let closed = Api::set(Arc::<Fake>::default(), |s| s.closed_reference = true).await;
    let open = Api::start().await;
    for (api, wanted) in [(open, 200), (closed, 401)] {
        let url = format!("{}/v1/openapi.json", api.base);
        assert_eq!(api.http.get(&url).send().await.unwrap().status().as_u16(), wanted);
        assert_eq!(api.http.get(&url).bearer_auth("owner").send().await.unwrap().status().as_u16(), 200);
    }
}

#[tokio::test]
async fn names_are_told_and_not_kept_when_asked() {
    let mut api = Api::set(Arc::<Fake>::default(), |s| s.no_names = true).await.link().await;
    api.whatsapp.deliver("shop", received("N1", words("Hi"), None)).await.unwrap();
    let past = Past {
        chats: vec![PastChat { id: FRIEND_JID.into(), name: Some("Ana".into()), ..PastChat::default() }],
        people: vec![
            Known { id: FRIEND_JID.into(), saved_name: Some("Ana from work".into()), ..Known::default() },
            Known { id: "6281200000033@s.whatsapp.net".into(), own_name: Some("Budi".into()), ..Known::default() },
        ],
        ..Past::default()
    };
    api.whatsapp.tell("shop", LinkEvent::Past(past)).await;
    assert_eq!(told(&mut api, "message").await[0]["from_name"], "Ana", "a program hears it");
    let sql = "SELECT (SELECT count(*) FROM people WHERE coalesce(saved_name, own_name, username) IS NOT NULL)
        + (SELECT count(*) FROM chats WHERE name IS NOT NULL)";
    let names: i64 = api.core.store.read(move |c| c.query_row(sql, [], |r| r.get(0))).await.unwrap();
    assert_eq!(names, 0);
    assert_eq!(api.call("contacts.list", json!({})).await["total"], 0);
    let chats = api.call("chats.list", json!({})).await;
    assert_eq!((&chats["total"], &chats["chats"][0]["name"]), (&json!(1), &Value::Null), "{chats}");
}

#[tokio::test]
async fn a_webhook_does_not_go_through_the_proxy_of_a_device() {
    let mut api = Api::linked().await;
    api.call("devices.set_proxy", json!({ "proxy": "http://me:pass@127.0.0.1:9" })).await;
    until("the way back", async || api.call("devices.get", json!({})).await["state"] == "logged_in").await;
    let (heard, url) = receiver().await;
    api.call("webhooks.create", json!({ "url": url, "events": ["message"] })).await;
    api.whatsapp.deliver("shop", received("W1", words("Hi"), None)).await.unwrap();
    until("the webhook", async || !heard.lock().is_empty()).await;
}

#[tokio::test]
async fn a_webhook_without_statuses_gets_no_status_in_a_group_either() {
    let mut api = Api::linked().await;
    let (heard, url) = receiver().await;
    api.call("webhooks.create", json!({ "url": url, "events": ["message"], "skip_statuses": true })).await;
    let origin = |group_status: bool, replied_to_status: bool| {
        let quoted_type = replied_to_status.then(|| "image".to_owned());
        Some(Origin { group_status, replied_to_status, quoted_type, ..Origin::default() })
    };
    for (id, of) in [("S1", origin(true, false)), ("S2", origin(false, true))] {
        api.whatsapp.deliver("shop", Inbound { origin: of, ..received(id, words("Hi"), None) }).await.unwrap();
    }
    until("the answer to a status", async || !heard.lock().is_empty()).await;
    let one = heard.lock()[0]["payload"].clone();
    assert_eq!(
        (&one["id"], &one["replied_to_status"], &one["quoted_type"]),
        (&json!("S2"), &json!(true), &json!("image"))
    );
    let kept = api.call("messages.get", json!({ "id": "S2" })).await;
    assert_eq!(kept["origin"]["replied_to_status"], true, "{kept}");
}

#[tokio::test]
async fn a_chat_is_archived_the_way_the_phone_has_it() {
    let mut api = Api::linked().await;
    let history = |archived, muted_until| {
        let chat = PastChat { id: FRIEND_JID.into(), archived, muted_until, ..PastChat::default() };
        LinkEvent::Past(Past { chats: vec![chat], ..Past::default() })
    };
    let archived = async |api: &mut Api| {
        let chat = api.call("chats.get", json!({ "chat": FRIEND })).await;
        (chat["archived"].as_bool().unwrap(), chat["muted_until"].clone())
    };
    let hello = |id: &str| received(id, words("Hi"), None);
    // The first message was here before the list of the phone.
    api.whatsapp.deliver("shop", hello("A1")).await.unwrap();
    api.whatsapp.tell("shop", history(true, Some(-1))).await;
    assert_eq!(archived(&mut api).await, (true, json!(-1)));
    // Without the setting of the phone, a message leaves it in the archive.
    api.whatsapp.deliver("shop", hello("A2")).await.unwrap();
    assert!(archived(&mut api).await.0);
    // What was changed since is newer than any history.
    let unmute = LinkEvent::Chat { chat: FRIEND_JID.into(), change: ChatChange::Muted(0), old: false };
    api.whatsapp.tell("shop", unmute).await;
    api.whatsapp.tell("shop", history(false, Some(-1))).await;
    assert_eq!(archived(&mut api).await, (true, Value::Null));
    api.whatsapp.tell("shop", LinkEvent::Unarchives(true)).await;
    api.whatsapp.deliver("shop", hello("A3")).await.unwrap();
    assert!(!archived(&mut api).await.0);
    // A muted chat stays where it is.
    api.call("chats.archive", json!({ "chat": FRIEND })).await;
    api.call("chats.mute", json!({ "chat": FRIEND, "seconds": 3600 })).await;
    api.whatsapp.deliver("shop", hello("A4")).await.unwrap();
    assert!(archived(&mut api).await.0);
}

#[tokio::test]
async fn a_poll_in_a_channel_is_counted() {
    let mut api = Api::linked().await;
    let options = vec!["Bread".to_owned(), "Rice".to_owned()];
    let poll: Content =
        serde_json::from_value(json!({ "type": "poll", "question": "Lunch?", "options": options })).unwrap();
    let post = Inbound {
        chat: CHANNEL.into(),
        origin: Some(Origin { server_id: Some(41), ..Origin::default() }),
        ..received("POLL", poll, None)
    };
    api.whatsapp.deliver("shop", post).await.unwrap();
    let hash = |option: &str| hex::encode(Sha256::digest(option));
    for (bread, rice) in [(3, 1), (12, 5)] {
        let votes = json!([{ "option": hash("Bread"), "count": bread }, { "option": hash("Rice"), "count": rice }]);
        let post = json!({ "server_id": 41, "forwards_count": 0, "reaction_counts": [], "votes": votes });
        let data = json!({ "newsletter_id": CHANNEL, "messages": [post] });
        api.whatsapp.tell("shop", LinkEvent::Channel { event: "newsletter.message", data }).await;
    }
    let news = told(&mut api, "newsletter.message").await;
    let last = &news.last().unwrap()["messages"][0];
    assert_eq!((&last["message_id"], &last["votes"][0]), (&json!("POLL"), &json!({ "option": "Bread", "count": 12 })));
    let votes = api.call("messages.votes", json!({ "id": "POLL" })).await;
    assert_eq!(votes[1], json!({ "option": "Rice", "count": 5, "voters": [] }), "{votes}");
}

#[tokio::test]
async fn somebody_becomes_an_admin_of_a_channel_by_invitation() {
    let mut api = Api::linked().await;
    let channel = api.call("channels.create", json!({ "name": "News" })).await["id"].clone();
    let invite = api.call("channels.invite_admin", json!({ "channel": channel, "user": FRIEND })).await;
    assert_eq!(invite["name"], "News");
    assert!(invite["expires_at"].as_i64().unwrap() > now());
    let mut message = invite.clone();
    message.as_object_mut().unwrap().extend([("to".into(), json!(FRIEND)), ("caption".into(), json!("Join us"))]);
    api.call("messages.send_channel_admin_invite", message).await;
    until("the invitation", async || !api.whatsapp.sent.lock().is_empty()).await;
    let sent = serde_json::to_value(&api.whatsapp.sent.lock()[0].content).unwrap();
    assert_eq!((&sent["type"], &sent["channel"]), (&json!("channel_admin_invite"), &channel));
    api.call("channels.uninvite_admin", json!({ "channel": channel, "user": FRIEND })).await;
    api.call("channels.become_admin", json!({ "channel": channel })).await;
    let wrong = json!({ "to": FRIEND, "channel": "120363000000000000@g.us", "name": "x" });
    let (status, _) = api.ask("owner", "POST", "/v1/devices/shop/messages/channel-admin-invite", wrong).await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn the_programs_linked_to_a_number_are_listed() {
    let mut api = Api::linked().await;
    let all = api.call("profile.devices", json!({})).await;
    assert_eq!(all[0], json!({ "number": 0, "phone": true, "this": false }));
    assert_eq!(all.as_array().unwrap().iter().filter(|d| d["this"] == true).count(), 1);
}

/// The pages have small tests of their own. They run here too, so a round holds everything.
#[test]
fn the_dashboard_writes_numbers_and_names_the_right_way() {
    let web = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
    let done = std::process::Command::new("node").args(["--test", "scripts/"]).current_dir(web).output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stdout));
}
