//! Every operation, called over HTTP against the engine without WhatsApp. An operation without a line here fails the test.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::common::Api;
use serde_json::{Value, json};
use wavepost::engine::LinkEvent;

pub const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

#[tokio::test]
async fn every_operation_answers() {
    let mut api = Api::start().await;
    let friend = "6281234567890";
    let friend_jid = "6281234567890@s.whatsapp.net";

    api.call("devices.create", json!({ "id": "shop" })).await;
    assert!(api.call("devices.make_link_page", json!({})).await["path"].as_str().unwrap().starts_with("/link#"));
    assert_eq!(api.call("devices.link_page", json!({})).await["tries_left"], 5);
    api.call("devices.end_link_page", json!({})).await;
    let hook = json!({ "to": "{{phone}}", "content": { "type": "text", "text": "Hi {{name}}" } });
    let hook = api.call("incoming.create", hook).await;
    assert!(hook["path"].as_str().unwrap().starts_with("/in/"));
    assert_eq!(api.call("incoming.list", json!({})).await[0]["id"], hook["id"]);
    api.call("incoming.update", json!({ "id": hook["id"], "name": "Orders" })).await;
    assert_eq!(api.call("incoming.get", json!({ "id": hook["id"] })).await["name"], "Orders");
    assert!(api.call("incoming.renew", json!({ "id": hook["id"] })).await["path"].is_string());
    let trial = json!({ "id": hook["id"], "fields": { "phone": "6281234567890", "name": "Ana", "id": 7 } });
    assert!(api.call("incoming.test", trial).await["message"].is_string());
    api.call("incoming.delete", json!({ "id": hook["id"] })).await;

    assert_eq!(api.call("plugins.catalog", json!({})).await[0]["id"], "away-calendar");
    let plugin = json!({ "from": "forward-to-group", "settings": { "words": "refund" }, "device": "*" });
    assert_eq!(api.call("plugins.install", plugin).await["waits_for"], json!(["group"]));
    let plugin = json!({ "id": "forward-to-group" });
    assert_eq!(api.call("plugins.list", json!({})).await[0]["id"], plugin["id"]);
    assert_eq!(api.call("plugins.get", plugin.clone()).await["settings"]["words"], "refund");
    api.call("plugins.update", json!({ "id": plugin["id"], "paused": true })).await;
    assert_eq!(api.call("plugins.log", plugin.clone()).await["dropped"], 0);
    api.call("plugins.delete", plugin).await;
    // Nobody scans before both ways were asked for.
    api.whatsapp.no_hands.store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(api.call("devices.qr", json!({})).await["linked"], false);
    api.call("devices.pair_code", json!({ "phone": friend })).await;
    api.whatsapp.no_hands.store(false, std::sync::atomic::Ordering::Relaxed);
    api.whatsapp.tell("shop", LinkEvent::Paired { business: true }).await;
    let jid = "15550000001@s.whatsapp.net".into();
    api.whatsapp.tell("shop", LinkEvent::Online { jid, name: "Demo".into() }).await;
    for _ in 0..100 {
        if api.call("devices.get", json!({})).await["state"] == "logged_in" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(api.call("devices.list", json!({})).await[0]["state"], "logged_in");

    let sent = api.call("messages.send_text", json!({ "to": friend, "text": "Hello", "wait_seconds": 5 })).await;
    assert_ne!(sent["state"], "queued");
    let id = sent["id"].clone();
    assert_eq!(api.call("messages.list", json!({ "chat": friend, "limit": 10 })).await["messages"][0]["id"], id);
    assert_eq!(api.call("messages.get", json!({ "id": id })).await["text"], "Hello");
    assert_eq!(api.call("messages.story", json!({ "id": id })).await["steps"][0]["state"], "queued");
    assert!(api.call("messages.receipts", json!({ "id": id })).await["people"].is_array());
    api.call("messages.edit", json!({ "id": id, "text": "Hello there" })).await;
    assert_eq!(api.call("messages.get", json!({ "id": id })).await["text"], "Hello there");
    api.call("messages.react", json!({ "id": id, "emoji": "👍" })).await;
    for name in ["unreact", "star", "unstar", "pin", "unpin", "delete_for_me", "revoke"] {
        api.call(&format!("messages.{name}"), json!({ "id": id })).await;
    }
    // These need a received message, and the refusal for an own message is the part that can be seen here.
    for name in ["read", "played"] {
        let path = format!("/v1/devices/shop/messages/{}/{name}", id.as_str().unwrap());
        let (status, answer) = api.ask("owner", "POST", &path, Value::Null).await;
        assert_eq!((status, &answer["error"]["code"]), (400, &json!("OWN_MESSAGE")));
        api.called.insert(format!("messages.{name}"));
    }

    // What each kind looks like at WhatsApp is checked in tests/content.rs.
    let file = json!({ "base64": PNG });
    let button = json!({ "type": "reply", "id": "y", "text": "Yes" });
    let card = json!({ "file": file, "text": "One", "buttons": [button] });
    for (kind, mut body) in [
        ("send", json!({ "type": "text", "text": "Hello" })),
        ("send_link", json!({ "url": "https://localhost/x", "title": "A", "description": "B" })),
        ("send_image", json!({ "file": file })),
        ("send_document", json!({ "file": file })),
        ("send_sticker", json!({ "file": file })),
        ("send_location", json!({ "latitude": 1, "longitude": 2 })),
        ("send_live_location", json!({ "latitude": 1, "longitude": 2 })),
        ("send_contacts", json!({ "contacts": [{ "name": "Ana", "phone": friend }] })),
        ("send_poll", json!({ "question": "Tea?", "options": ["Yes", "No"] })),
        ("send_quiz", json!({ "question": "1 + 1?", "options": ["2", "3"], "correct": "2" })),
        ("send_event", json!({ "name": "Opening", "starts_at": 4102444800i64 })),
        ("send_list", json!({ "text": "a", "button": "b", "sections": [{ "rows": [{ "id": "1", "title": "One" }] }] })),
        ("send_buttons", json!({ "text": "Sure?", "buttons": [button] })),
        ("send_carousel", json!({ "text": "Offers", "cards": [card, card] })),
        ("send_product", json!({ "owner": friend, "product_id": "9", "title": "Bag", "file": file })),
        ("send_album", json!({ "items": [{ "file": file }, { "file": file }] })),
        ("request_phone", json!({})),
        ("request_location", json!({ "text": "Where are you?" })),
    ] {
        body["to"] = friend.into();
        assert_eq!(api.call(&format!("messages.{kind}"), body).await["from_me"], true);
    }
    let poll =
        api.call("messages.send_poll", json!({ "to": friend, "question": "Tea?", "options": ["Yes", "No"] })).await;
    assert_eq!(api.call("messages.votes", json!({ "id": poll["id"] })).await[0]["count"], 0);
    api.call("messages.vote", json!({ "id": poll["id"], "options": ["Yes"] })).await;
    assert_eq!(api.call("messages.votes", json!({ "id": poll["id"] })).await[0]["count"], 1);
    let path = format!("/v1/devices/shop/messages/{}/vote", poll["id"].as_str().unwrap());
    for options in [json!(["Yes", "No"]), json!(["Perhaps"])] {
        assert_eq!(api.ask("owner", "PUT", &path, json!({ "options": options })).await.0, 400);
    }
    api.call("messages.vote", json!({ "id": poll["id"], "options": [] })).await;
    assert_eq!(api.call("messages.votes", json!({ "id": poll["id"] })).await[0]["count"], 0);
    let event = json!({ "to": friend, "name": "Opening", "starts_at": 4102444800i64 });
    let event = api.call("messages.send_event", event).await["id"].clone();
    api.call("messages.answer_event", json!({ "id": event, "answer": "not_going" })).await;
    assert_eq!(api.call("messages.votes", json!({ "id": event })).await[1]["count"], 1);
    assert_eq!(api.call("messages.reactions", json!({ "id": id })).await, json!([]));
    let later = json!({ "to": friend, "text": "Later", "send_at": 4102444800i64 });
    assert_eq!(api.ask("owner", "POST", "/v1/devices/shop/messages/text", later).await.0, 400, "more than a year away");
    let later = json!({ "to": friend, "text": "Later", "send_at": wavepost::core::now() + 600 });
    let later = api.call("messages.send_text", later).await["id"].clone();
    assert_eq!(api.call("messages.cancel", json!({ "id": later })).await["error_code"], "CANCELLED");
    let forwarded = api.call("messages.forward", json!({ "id": poll["id"], "to": friend })).await;
    assert_eq!(forwarded["kind"], "poll");
    let image = api.call("messages.send_image", json!({ "to": friend, "file": file })).await;
    api.call("messages.file", json!({ "id": image["id"] })).await;
    api.call("messages.file_link", json!({ "id": image["id"] })).await;
    api.call("media.get", json!({ "id": image["content"]["file"]["id"] })).await;
    // These start from sound and video, which ffmpeg makes in tests/content.rs.
    for kind in ["video", "gif", "video_note", "voice", "audio"] {
        let path = format!("/v1/devices/shop/messages/{}", kind.replace('_', "-"));
        let (status, answer) =
            api.ask("owner", "POST", &path, json!({ "to": friend, "file": { "base64": "JVBERi0=" } })).await;
        assert_eq!((status, &answer["error"]["code"]), (415, &json!("MEDIA_UNSUPPORTED")), "{kind}: {answer}");
        api.called.insert(format!("messages.send_{kind}"));
    }

    let group = api.call("groups.create", json!({ "name": "Team", "participants": [friend] })).await["id"].clone();
    assert_eq!(api.call("groups.list", json!({})).await[0]["name"], "Team");
    assert_eq!(api.call("groups.list", json!({})).await[0]["participants"], Value::Null);
    let full = api.call("groups.list", json!({ "details": true })).await;
    assert_eq!(
        full[0]["participants"].as_array().unwrap().len() as u64,
        full[0]["participant_count"].as_u64().unwrap()
    );
    let invite = json!({ "to": friend, "group": group, "code": "AbCdEf", "name": "Team" });
    api.call("messages.send_group_invite", invite).await;
    api.call("groups.rename", json!({ "group": group, "name": "Crew" })).await;
    api.call("groups.describe", json!({ "group": group, "description": "Work" })).await;
    api.call("groups.settings", json!({ "group": group, "only_admins_send": true })).await;
    api.call("groups.promote", json!({ "group": group, "participants": [friend] })).await;
    let read = api.call("groups.get", json!({ "group": group })).await;
    assert_eq!((&read["name"], &read["settings"]["only_admins_send"]), (&json!("Crew"), &json!(true)));
    assert_eq!(read["participants"][1]["role"], "admin");
    let path = format!("/groups/{}/members.csv", group.as_str().unwrap());
    let (name, table) = api.file("groups.members_file", &path, Value::Null).await;
    let table = String::from_utf8(table).unwrap();
    assert!(name.contains("Crew.csv") && table.contains("phone,name,role,label,username,id\r\n"), "{name} {table}");
    assert!(table.contains(&format!("\"{friend}\",")) && table.contains(",\"admin\","), "{table}");
    let countries = api.call("channels.countries", json!({})).await;
    assert!(countries.as_array().unwrap().contains(&json!({ "code": "ID", "name": "Indonesia" })));
    api.call("groups.demote", json!({ "group": group, "participants": [friend] })).await;
    let added =
        api.call("groups.add", json!({ "group": group, "participants": ["6281200000001", "6281200000403"] })).await;
    assert_eq!((&added[0]["ok"], &added[1]["error"]), (&json!(true), &json!("403")));
    api.call("groups.remove", json!({ "group": group, "participants": ["6281200000001"] })).await;
    api.call("groups.requests", json!({ "group": group })).await;
    api.call("groups.approve", json!({ "group": group, "participants": ["6281200000002"] })).await;
    api.call("groups.reject", json!({ "group": group, "participants": ["6281200000003"] })).await;
    let old = api.call("groups.invite", json!({ "group": group })).await["link"].clone();
    let link = api.call("groups.reset_invite", json!({ "group": group })).await["link"].clone();
    assert_ne!(old, link);
    assert_eq!(api.call("groups.preview", json!({ "invite": link })).await["name"], "Crew");
    api.call("groups.join", json!({ "invite": link })).await;
    let private = json!({ "group": group, "code": "X", "expires_at": 1, "admin": friend });
    api.call("groups.join_private", private).await;
    api.call("groups.set_picture", json!({ "group": group, "picture": { "base64": PNG } })).await;
    assert!(api.call("groups.picture", json!({ "group": group, "small": true })).await["url"].is_string());
    api.call("groups.remove_picture", json!({ "group": group })).await;
    api.call("groups.member_label", json!({ "group": group, "label": "Support" })).await;
    api.call("groups.reports", json!({ "group": group })).await;
    assert!(api.call("groups.stats", json!({ "group": group })).await["members"].is_array());
    api.call("groups.report", json!({ "group": group, "message_ids": [id] })).await;

    let community = api.call("communities.create", json!({ "name": "City" })).await["id"].clone();
    assert_eq!(api.call("communities.list", json!({})).await[0]["is_community"], true);
    let linked =
        api.call("communities.link", json!({ "community": community, "groups": [group, "120363099999@g.us"] })).await;
    assert_eq!((&linked["groups"][0], &linked["failed"][0]), (&group, &json!("120363099999@g.us")));
    assert_eq!(api.call("communities.groups", json!({ "community": community })).await[0]["id"], group);
    let added = api.call("communities.add", json!({ "community": community, "participants": [friend] })).await;
    assert_eq!(added[0]["ok"], true, "{added}");
    api.call("communities.participants", json!({ "community": community })).await;
    api.call("communities.join_group", json!({ "community": community, "group": group })).await;
    for name in ["promote", "demote"] {
        api.call(&format!("communities.{name}"), json!({ "community": community, "participants": [friend] })).await;
    }
    api.call("communities.remove", json!({ "community": community, "participants": [friend] })).await;
    api.call("communities.unlink", json!({ "community": community, "groups": [group] })).await;
    api.call("communities.close", json!({ "community": community })).await;
    api.call("groups.leave", json!({ "group": group })).await;

    let checked = api.call("contacts.check", json!({ "phones": [friend, "+62 812-0000-0404"] })).await;
    assert_eq!((&checked[0]["on_whatsapp"], &checked[1]["on_whatsapp"]), (&json!(true), &json!(false)));
    api.call("contacts.save", json!({ "contact": friend, "name": "Rina" })).await;
    api.call("contacts.block", json!({ "contact": friend })).await;
    assert_eq!(api.call("contacts.blocked", json!({})).await[0]["id"], friend_jid);
    for name in ["info", "picture", "unblock", "watch", "unwatch", "mute_status", "unmute_status", "remove"] {
        api.call(&format!("contacts.{name}"), json!({ "contact": friend })).await;
    }
    assert_eq!(api.call("contacts.by_username", json!({ "username": "demo" })).await["found"], true);

    api.call("profile.set_name", json!({ "name": "Shop" })).await;
    api.call("profile.set_about", json!({ "about": "Open until five" })).await;
    api.call("profile.set_note", json!({ "text": "Lunch", "emoji": "🍜", "ends_after_seconds": 3600 })).await;
    api.call("profile.remove_note", json!({})).await;
    api.call("profile.set_picture", json!({ "picture": { "base64": PNG } })).await;
    api.call("profile.remove_picture", json!({})).await;
    api.call("profile.presence", json!({ "presence": "online" })).await;

    let channel = api.call("channels.create", json!({ "name": "News" })).await;
    let (link, channel) = (channel["link"].clone(), channel["id"].clone());
    assert_eq!(api.call("channels.list", json!({})).await[0]["id"], channel);
    assert_eq!(api.call("channels.preview", json!({ "invite": link })).await["id"], channel);
    let renamed = api.call("channels.update", json!({ "channel": channel, "name": "Daily" })).await;
    assert_eq!(renamed["name"], "Daily");
    api.call("channels.set_picture", json!({ "channel": channel, "picture": { "base64": PNG } })).await;
    for name in
        ["get", "remove_picture", "follow", "mute", "unmute", "messages", "live", "live_stop", "followers", "unfollow"]
    {
        api.call(&format!("channels.{name}"), json!({ "channel": channel })).await;
    }
    api.call("channels.react", json!({ "channel": channel, "server_id": 7, "emoji": "👍" })).await;
    assert_eq!(api.call("channels.live_list", json!({})).await, json!([]));
    let found = api.call("channels.directory", json!({ "query": "bread", "countries": ["ID"] })).await;
    assert_eq!((&found["channels"][0]["name"], &found["next"]), (&json!("Demo bread"), &json!("page-2")));
    let counts = api.call("channels.counts", json!({ "channel": channel, "after": 7 })).await;
    assert_eq!((&counts[0]["server_id"], &counts[0]["reactions"][0]["count"]), (&json!(8), &json!(3)));
    let file = format!("{}/v1/devices/shop/channels/{}/messages/7/file", api.base, channel.as_str().unwrap());
    let file = api.http.get(file).bearer_auth("owner").send().await.unwrap();
    assert_eq!((file.status().as_u16(), file.text().await.unwrap().as_str()), (200, "news of the day"));
    api.call("channels.file", json!({ "channel": channel, "server_id": 7 })).await;
    api.call("channels.become_admin", json!({ "channel": channel })).await;
    assert_eq!(api.call("channels.admins", json!({ "channel": channel })).await["admins"], 2);
    api.call("channels.seen", json!({ "channel": channel, "posts": [7, 8] })).await;
    let invite = json!({ "to": friend, "channel": channel, "name": "Daily" });
    api.call("messages.send_channel_admin_invite", invite).await;
    api.call("profile.devices", json!({})).await;
    for name in ["invite_admin", "uninvite_admin", "demote", "transfer"] {
        api.call(&format!("channels.{name}"), json!({ "channel": channel, "user": friend })).await;
    }
    api.call("channels.delete", json!({ "channel": channel })).await;

    api.call("labels.save", json!({ "label": "7", "name": "Paid", "color": 3 })).await;
    api.call("labels.add", json!({ "label": "7", "chat": friend })).await;
    assert_eq!(api.call("labels.list", json!({})).await[0]["chats"][0], friend_jid);
    api.call("labels.take", json!({ "label": "7", "chat": friend })).await;
    crate::doings::every_operation(&mut api).await;
    api.call("labels.delete", json!({ "label": "7" })).await;
    api.call("quick_replies.save", json!({ "id": "1", "shortcut": "hi", "message": "Hello" })).await;
    api.call("quick_replies.delete", json!({ "id": "1" })).await;

    crate::people::every_operation(&mut api).await;
    crate::calls::every_operation(&mut api).await;
    api.call("chats.typing", json!({ "chat": friend, "state": "typing" })).await;
    api.call("chats.change_all", json!({ "change": "read" })).await;
    api.call("chats.mute", json!({ "chat": friend, "seconds": 3600 })).await;
    api.call("chats.disappearing", json!({ "chat": friend, "seconds": 86400 })).await;
    for name in
        ["archive", "unarchive", "pin", "unpin", "unmute", "lock", "unlock", "unread", "read", "clear", "delete"]
    {
        api.call(&format!("chats.{name}"), json!({ "chat": friend })).await;
    }

    let file = api.call("media.upload", json!({ "file": { "base64": PNG } })).await;
    assert_eq!(file["mime"], "image/png");
    let key = api.call("keys.create", json!({ "name": "Bot", "permissions": ["read"] })).await;
    let unused = api.call("keys.list", json!({})).await;
    assert_eq!((&unused[0]["name"], &unused[0]["last_used_at"]), (&json!("Bot"), &Value::Null));
    api.ask(key["secret"].as_str().unwrap(), "GET", "/v1/devices", Value::Null).await;
    api.core.access.remember(&api.core.store).await.unwrap();
    let again = wavepost::access::Access::open(&api.core.store, &[]).await.unwrap();
    assert!(again.list(&api.core.store).await.unwrap()[0].last_used_at.is_some(), "a restart keeps the last use");
    let changed = json!({ "id": key["id"], "permissions": ["read", "send"] });
    assert_eq!(api.call("keys.change", changed).await["permissions"], json!(["read", "send"]));
    api.call("keys.revoke", json!({ "id": key["id"] })).await;
    let found = api.call("messages.everywhere", json!({ "limit": 1 })).await;
    assert_eq!(found["messages"].as_array().unwrap().len(), 1);
    for stats in ["devices.stats", "server.stats"] {
        assert!(api.call(stats, json!({})).await["sent"].as_i64().unwrap() > 0);
    }
    let done = api.call("server.audit", json!({ "operation": "keys" })).await;
    assert!(!done["entries"].as_array().unwrap().is_empty());
    crate::limits::every_operation(&mut api).await;
    crate::fleet::every_operation(&mut api).await;
    crate::bucket::every_operation(&mut api).await;
    api.called.extend(crate::speech::every_operation().await);
    api.called.extend(crate::cloud::every_operation().await);
    api.called.extend(crate::relay::every_operation().await);
    assert_eq!(api.call("server.change_settings", json!({ "settings": {} })).await, json!([]));
    api.call("server.restart", json!({})).await;
    // It needs releases and the real program, see renew.rs.
    let (status, said) = api.ask("owner", "POST", "/v1/server/update", json!({})).await;
    assert_eq!((status, &said["error"]["code"]), (409, &json!("UPDATE_NOT_HERE")));
    api.called.insert("server.update".into());
    crate::automation::every_operation(&mut api).await;
    crate::bots::every_operation(&mut api).await;
    crate::chatwoot::every_operation(&mut api).await;
    crate::codes::every_operation(&mut api).await;
    crate::condition::every_operation(&mut api).await;
    crate::follow_up::every_operation(&mut api).await;
    let hello = json!({ "from": friend, "name": "Ana", "content": { "type": "text", "text": "Are you open?" } });
    assert!(api.call("messages.practice", hello).await["id"].is_string());
    crate::people::connection(&mut api).await;
    crate::shop::every_operation(&mut api).await;
    api.call("devices.logout", json!({})).await;
    api.call("devices.delete", json!({})).await;

    let all: BTreeSet<String> = wavepost::ops::all().ops().iter().map(|op| op.name.to_owned()).collect();
    let missing: Vec<_> = all.difference(&api.called).collect();
    assert!(missing.is_empty(), "not tested: {missing:?}");
}

#[tokio::test]
async fn a_key_does_only_what_it_may() {
    let mut api = Api::start().await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    api.ask("owner", "POST", "/v1/devices", json!({ "id": "office" })).await;
    let new = json!({ "name": "Bot", "permissions": ["read", "admin"], "devices": ["shop"] });
    let created = api.call("keys.create", new).await;
    let secret = created["secret"].as_str().unwrap().to_owned();

    let (status, list) = api.ask(&secret, "GET", "/v1/devices", Value::Null).await;
    assert_eq!((status, list.as_array().map(Vec::len)), (200, Some(1)));
    let code =
        |(status, answer): (u16, Value)| (status, answer["error"]["code"].as_str().unwrap_or_default().to_owned());
    let refused = code(api.ask(&secret, "GET", "/v1/devices/office", Value::Null).await);
    assert_eq!(refused, (403, "DEVICE_NOT_ALLOWED".into()));
    let refused = code(
        api.ask(&secret, "POST", "/v1/devices/shop/messages/text", json!({ "to": "6281234567890", "text": "x" })).await,
    );
    assert_eq!(refused, (403, "MISSING_PERMISSION".into()));
    // A key cannot make a stronger one.
    let refused = code(
        api.ask(&secret, "POST", "/v1/keys", json!({ "name": "Up", "permissions": ["send"], "devices": ["shop"] }))
            .await,
    );
    assert_eq!(refused, (403, "MISSING_PERMISSION".into()));
    let refused = code(api.ask(&secret, "POST", "/v1/keys", json!({ "name": "Up", "permissions": ["read"] })).await);
    assert_eq!(refused, (403, "DEVICE_NOT_ALLOWED".into()));

    api.call("keys.revoke", json!({ "id": created["id"] })).await;
    assert_eq!(api.ask(&secret, "GET", "/v1/devices", Value::Null).await.0, 401);
}

#[tokio::test]
async fn wrong_input_names_the_field() {
    let mut api = Api::start().await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    let send = "/v1/devices/shop/messages/text";
    let (status, answer) = api.ask("owner", "POST", send, json!({ "to": "0812", "text": "x" })).await;
    assert_eq!(status, 400);
    assert!(answer["error"]["message"].as_str().unwrap().starts_with("to: "), "{answer}");
    let (status, answer) = api.ask("owner", "POST", send, json!({ "to": "6281234567890", "txt": "x" })).await;
    assert_eq!(status, 400);
    assert!(answer["error"]["message"].as_str().unwrap().contains("txt"), "{answer}");
    let settings = "/v1/devices/shop/settings";
    let (status, answer) = api.ask("owner", "PATCH", settings, json!({ "new_chats_per_day": -5 })).await;
    assert_eq!(status, 400);
    assert!(answer["error"]["message"].as_str().unwrap().starts_with("new_chats_per_day: "), "{answer}");
}

#[tokio::test]
async fn a_multipart_file_is_stored() {
    let api = Api::start().await;
    let part = reqwest::multipart::Part::bytes(b"%PDF-1.7 test".to_vec()).file_name("offer.pdf");
    let form = reqwest::multipart::Form::new().part("file", part);
    let answer =
        api.http.post(format!("{}/v1/media", api.base)).bearer_auth("owner").multipart(form).send().await.unwrap();
    assert_eq!(answer.status(), 201);
    let stored: Value = answer.json().await.unwrap();
    assert_eq!((&stored["mime"], &stored["size"]), (&json!("application/pdf"), &json!(13)));
}

#[tokio::test]
async fn the_description_and_the_tools_list_every_operation() {
    let api = Api::start().await;
    let registry = wavepost::ops::all();
    let count = registry.ops().len();
    let (_, document) = api.ask("", "GET", "/v1/openapi.json", Value::Null).await;
    // The browser gets the same thing in a tenth of the bytes.
    let small =
        api.http.get(format!("{}/v1/openapi.json", api.base)).header("accept-encoding", "gzip").send().await.unwrap();
    assert_eq!(small.headers()["content-encoding"], "gzip");
    let mut unpacked = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&small.bytes().await.unwrap()[..]), &mut unpacked)
        .unwrap();
    assert_eq!(serde_json::from_str::<Value>(&unpacked).unwrap(), document);
    let described: usize = document["paths"].as_object().unwrap().values().map(|p| p.as_object().unwrap().len()).sum();
    assert_eq!(described, count + 4, "and the live streams");
    let (events, sound) = (&document["paths"]["/v1/events"], "/v1/devices/{device}/calls/{call}/audio");
    assert_eq!((&events["get"]["x-permission"], &events["get"]["operationId"]), (&json!("read"), &Value::Null));
    assert!(document["paths"][sound]["get"]["responses"]["101"].is_object());
    // Every reference in the file leads somewhere.
    let text = document.to_string();
    for name in text.split("\"#/components/schemas/").skip(1).filter_map(|r| r.split('"').next()) {
        assert!(document["components"]["schemas"].get(name).is_some(), "{name} is missing");
    }

    let rpc = |method: &str, params: Value| json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    assert_eq!(api.ask("", "POST", "/mcp", rpc("ping", json!({}))).await.0, 401);
    let (_, hello) =
        api.ask("owner", "POST", "/mcp", rpc("initialize", json!({ "protocolVersion": "2025-06-18" }))).await;
    assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
    let (_, tools) = api.ask("owner", "POST", "/mcp", rpc("tools/list", json!({}))).await;
    let tools = tools["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), registry.ops().iter().filter(|op| op.is_tool).count());
    assert!(tools.len() > count - count / 15, "nearly everything is a tool");
    for tool in tools {
        // Language models refuse a tool whose input has several forms.
        assert!(tool["inputSchema"].get("oneOf").is_none(), "{}", tool["name"]);
    }
    let (_, few) = api.ask("owner", "POST", "/mcp?areas=devices", rpc("tools/list", json!({}))).await;
    assert!(few["result"]["tools"].as_array().unwrap().len() < 60);
    let create = rpc("tools/call", json!({ "name": "devices_create", "arguments": { "id": "shop" } }));
    let (_, made) = api.ask("owner", "POST", "/mcp", create).await;
    assert_eq!(made["result"]["structuredContent"]["id"], "shop");
    let text = made["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(serde_json::from_str::<Value>(text).unwrap(), made["result"]["structuredContent"]);
    let wrong = rpc("tools/call", json!({ "name": "messages_send_text", "arguments": { "to": "0812", "text": "x" } }));
    let (_, refused) = api.ask("owner", "POST", "/mcp", wrong).await;
    assert_eq!(refused["result"]["isError"], true);
}

/// openapi.json there is the schema of the OpenAPI Initiative for version 3.1, of 2022-10-07.
#[test]
fn the_description_is_valid_openapi() {
    let rules: Value = serde_json::from_str(include_str!("openapi.json")).unwrap();
    let document = wavepost::ops::openapi::document(&wavepost::ops::all(), "");
    let rules = jsonschema::draft202012::new(&rules).unwrap();
    let wrong: Vec<String> = rules.iter_errors(&document).map(|e| format!("{}: {e}", e.instance_path())).collect();
    assert!(wrong.is_empty(), "{:#?}", &wrong[..wrong.len().min(20)]);
    // Every schema in it follows the rules for schemas too, and no two operations share a name.
    for (name, schema) in document["components"]["schemas"].as_object().unwrap() {
        assert!(jsonschema::draft202012::meta::is_valid(schema), "{name}");
    }
    let mut names = std::collections::BTreeSet::new();
    for op in document["paths"].as_object().unwrap().values().flat_map(|p| p.as_object().unwrap().values()) {
        // The live streams have no name.
        assert!(op["operationId"].as_str().is_none_or(|name| names.insert(name)), "{}", op["operationId"]);
    }
    // What a webhook sends is in it, with every field.
    let ack = &document["webhooks"]["message.ack"]["post"]["requestBody"]["content"]["application/json"]["schema"];
    let payload = &ack["properties"]["payload"];
    assert_eq!(payload["properties"]["at"]["format"], "date-time");
    assert!(payload["required"].as_array().unwrap().contains(&json!("receipt_type")), "{payload}");
    assert!(
        document["webhooks"].as_object().unwrap().len() > 60 && document["webhooks"].get("message.state").is_none()
    );
    // Where a file goes, a form is offered that takes it as it is.
    let form = |path: &str| {
        let op = &document["paths"][path];
        let body = &op.get("post").unwrap_or(&op["put"])["requestBody"]["content"];
        body["multipart/form-data"]["schema"]["properties"].clone()
    };
    for path in ["/v1/devices/{device}/messages/image", "/v1/media", "/v1/devices/{device}/groups/{group}/picture"] {
        let fields = form(path);
        let binary = |f: &Value| f["format"] == "binary";
        assert!(fields.as_object().is_some_and(|f| f.values().any(binary)), "{path}: {fields}");
    }
    assert_eq!(form("/v1/devices/{device}/messages/album")["items"]["items"]["format"], "binary");
    assert!(form("/v1/devices/{device}/messages/text").is_null());
}

#[tokio::test]
async fn mcp_follows_the_current_version() {
    let api = Api::start().await;
    let ask = async |headers: &[(&str, &str)], method: &str, mut params: Value, version: &str| {
        params["_meta"] = json!({ "io.modelcontextprotocol/protocolVersion": version });
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        let mut request = api.http.post(format!("{}/mcp", api.base)).bearer_auth("owner").json(&body);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let answer = request.send().await.unwrap();
        (answer.status().as_u16(), answer.json::<Value>().await.unwrap_or_default())
    };
    let now = "2026-07-28";
    let headers = [("mcp-protocol-version", now), ("mcp-method", "tools/list")];
    let (status, list) = ask(&headers, "tools/list", json!({}), now).await;
    assert_eq!((status, &list["result"]["resultType"]), (200, &json!("complete")));
    assert_eq!(list["result"]["cacheScope"], "private");
    let (_, found) = ask(&[headers[0], ("mcp-method", "server/discover")], "server/discover", json!({}), now).await;
    assert_eq!(found["result"]["supportedVersions"][0], now);
    let (status, refused) = ask(&[headers[0]], "tools/list", json!({}), now).await;
    assert_eq!((status, &refused["error"]["code"]), (400, &json!(-32020)));
    let (status, refused) = ask(&[], "tools/list", json!({}), "1900-01-01").await;
    assert_eq!((status, &refused["error"]["code"]), (400, &json!(-32022)));
    let (status, _) = ask(&[headers[0], ("mcp-method", "ping/pong")], "ping/pong", json!({}), now).await;
    assert_eq!(status, 404);
    let (status, _) =
        ask(&[headers[0], headers[1], ("origin", "https://evil.example")], "tools/list", json!({}), now).await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn a_path_goes_in_front_of_every_address() {
    let base = wavepost::settings::base_path("whatsapp/").unwrap();
    assert_eq!(base, "/whatsapp");
    assert!(wavepost::settings::base_path("/a b").is_err());
    let mut api = Api::set(Arc::default(), |s| s.base_path = base).await;
    // A code that was scanned is used up, and its pictures go with it.
    api.whatsapp.no_hands.store(true, std::sync::atomic::Ordering::Relaxed);
    let ask = async |api: &Api, path: &str| api.ask("owner", "GET", path, Value::Null).await;
    assert_eq!(ask(&api, "/v1/devices").await.0, 404);
    // What watches the server asks for its health without a key, and learns nothing else that way.
    let stranger = async |base: &str, path: &str| {
        let answer = reqwest::get(format!("{base}{path}")).await.unwrap();
        answer.status().as_u16()
    };
    assert_eq!(stranger(&api.base, "/health").await, 200, "a container looks here");
    api.base += "/whatsapp";
    assert_eq!(stranger(&api.base, "/health").await, 200);
    assert_eq!(stranger(&api.base, "/v1/devices").await, 401);
    assert_eq!(ask(&api, "/v1/devices").await.0, 200);
    assert_eq!(ask(&api, "/v1/openapi.json").await.1["servers"][0]["url"], "/whatsapp");
    assert_eq!(ask(&api, "/devices").await.0, 200, "the paths of GOWA too");
    api.call("devices.create", json!({ "id": "shop" })).await;
    let scan = api.call("devices.qr", json!({})).await;
    let picture = scan["picture"].as_str().unwrap();
    assert!(picture.starts_with("/whatsapp/statics/qrcode/"), "{scan}");
    let origin = api.base.trim_end_matches("/whatsapp");
    assert_eq!(api.http.get(format!("{origin}{picture}")).send().await.unwrap().status(), 200);
    let lines = api.http.get(format!("{origin}{}", scan["svg"].as_str().unwrap())).send().await.unwrap();
    assert_eq!(lines.headers()["content-type"], "image/svg+xml");
    assert!(lines.text().await.unwrap().contains("<svg"));
}

#[tokio::test]
async fn a_key_ends_on_its_day() {
    let mut api = Api::start().await;
    let now = wavepost::core::now();
    for (ends, answer) in [(now - 1, 401), (now + 60, 200)] {
        let new = json!({ "name": "Guest", "permissions": ["read"], "expires_at": ends });
        let secret = api.call("keys.create", new).await["secret"].as_str().unwrap().to_owned();
        assert_eq!(api.ask(&secret, "GET", "/v1/devices", Value::Null).await.0, answer);
    }
}
