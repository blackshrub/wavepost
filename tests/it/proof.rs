//! What each operation changes, for those whose answer says only that it was done: either the lists show it afterwards,
//! or WhatsApp was asked for exactly that.

use serde_json::{Value, json};
use wavepost::content::{Button, Content};
use wavepost::engine::Inbound;

use crate::common::Api;
use crate::content::{received, words};
use crate::ops::PNG;

const ANA: &str = "6281200000001@s.whatsapp.net";
const BUDI: &str = "6281200000002@s.whatsapp.net";

/// Calls an operation and looks for it among what WhatsApp was asked for since. The gateway asks for pictures by itself.
async fn asks(api: &mut Api, name: &str, input: Value, wanted: &[&str]) -> Value {
    let before = api.whatsapp.asked.lock().len();
    let answer = api.call(name, input).await;
    let asked: Vec<String> = api.whatsapp.asked.lock()[before..].iter().map(|a| format!("{a:?}")).collect();
    assert!(asked.iter().any(|one| wanted.iter().all(|part| one.contains(part))), "{name}: no {wanted:?} in {asked:?}");
    answer
}

fn role<'a>(people: &'a Value, who: &str) -> Option<&'a str> {
    let list = people["participants"].as_array().or(people.as_array()).unwrap();
    list.iter().find(|p| p["id"] == who).and_then(|p| p["role"].as_str())
}

#[tokio::test]
async fn a_chat_is_marked_cleared_and_deleted() {
    let mut api = Api::linked().await;
    api.whatsapp.deliver("shop", received("A", words("Hello"), None)).await.unwrap();
    let chat = api.call("chats.list", json!({})).await["chats"][0]["id"].clone();
    let id = chat.as_str().unwrap().to_owned();
    asks(&mut api, "chats.unread", json!({ "chat": chat }), &["ChatUnread", &id]).await;
    let clear = json!({ "chat": chat, "keep_starred": true });
    asks(&mut api, "chats.clear", clear, &["ChatClear", &id, "keep_starred: true", "keep_media: false"]).await;
    let delete = json!({ "chat": chat, "keep_media": true });
    asks(&mut api, "chats.delete", delete, &["ChatDelete", &id, "keep_media: true"]).await;
}

#[tokio::test]
async fn a_message_is_pinned_for_a_time_and_deleted_only_here() {
    let mut api = Api::linked().await;
    api.whatsapp.deliver("shop", received("A", words("Hello"), None)).await.unwrap();
    asks(&mut api, "messages.pin", json!({ "id": "A" }), &["PinMessage", "\"A\""]).await;
    asks(&mut api, "messages.unpin", json!({ "id": "A" }), &["PinMessage", "\"A\""]).await;
    asks(&mut api, "messages.delete_for_me", json!({ "id": "A" }), &["DeleteForMe", "\"A\""]).await;
}

#[tokio::test]
async fn a_group_is_joined_run_and_left() {
    let mut api = Api::linked().await;
    let made = api.call("groups.create", json!({ "name": "Team", "participants": [ANA, BUDI] })).await;
    let group = made["id"].clone();
    let one = |who: &str| json!({ "group": group, "participants": [who] });
    let get = json!({ "group": group });

    api.call("groups.promote", one(ANA)).await;
    assert_eq!(role(&api.call("groups.get", get.clone()).await, ANA), Some("admin"));
    api.call("groups.demote", one(ANA)).await;
    assert_eq!(role(&api.call("groups.get", get.clone()).await, ANA), Some("member"));
    api.call("groups.remove", one(BUDI)).await;
    assert_eq!(role(&api.call("groups.get", get.clone()).await, BUDI), None);

    api.call("groups.set_picture", json!({ "group": group, "picture": { "base64": PNG } })).await;
    assert!(api.call("groups.picture", get.clone()).await["url"].is_string());
    api.call("groups.remove_picture", get.clone()).await;
    assert_eq!(api.call("groups.picture", get.clone()).await["url"], Value::Null);

    let rules = json!({ "group": group, "only_admins_edit": true, "only_admins_send": true, "approve_members": true });
    api.call("groups.settings", rules).await;
    let now = api.call("groups.get", get.clone()).await["settings"].clone();
    for rule in ["only_admins_edit", "only_admins_send", "approve_members"] {
        assert_eq!(now[rule], true, "{rule} in {now}");
    }
    let history = json!({ "group": group, "share_history": true });
    asks(&mut api, "groups.settings", history, &["GroupSettings", "share_history: Some(true)"]).await;
    asks(&mut api, "groups.approve", one(BUDI), &["GroupApprove", BUDI]).await;
    asks(&mut api, "groups.reject", one(BUDI), &["GroupReject", BUDI]).await;

    let link = api.call("groups.invite", get.clone()).await["link"].clone();
    assert_eq!(api.call("groups.join", json!({ "invite": link })).await["group"], group);
    api.call("groups.leave", get).await;
    assert!(!api.call("groups.list", json!({})).await.to_string().contains(group.as_str().unwrap()));
}

#[tokio::test]
async fn a_community_has_groups_members_and_an_end() {
    let mut api = Api::linked().await;
    let community = api.call("communities.create", json!({ "name": "Harbour" })).await["id"].clone();
    let group = api.call("groups.create", json!({ "name": "Team", "participants": [ANA] })).await["id"].clone();
    let both = json!({ "community": community, "groups": [group] });
    let has = |all: Value| all.as_array().unwrap().iter().any(|g| g["id"] == group);
    api.call("communities.link", both.clone()).await;
    assert!(has(api.call("communities.groups", json!({ "community": community })).await));
    api.call("communities.unlink", both).await;
    assert!(!has(api.call("communities.groups", json!({ "community": community })).await));

    let budi = json!({ "community": community, "participants": [BUDI] });
    let people = json!({ "community": community });
    for (name, now) in [
        ("communities.add", Some("member")),
        ("communities.promote", Some("admin")),
        ("communities.demote", Some("member")),
        ("communities.remove", None),
    ] {
        api.call(name, budi.clone()).await;
        assert_eq!(role(&api.call("communities.participants", people.clone()).await, BUDI), now, "after {name}");
    }
    api.call("communities.close", people).await;
    assert!(!api.call("communities.list", json!({})).await.to_string().contains(community.as_str().unwrap()));
}

#[tokio::test]
async fn a_channel_is_followed_muted_read_and_handed_over() {
    let mut api = Api::linked().await;
    let channel = api.call("channels.create", json!({ "name": "News", "description": "Daily" })).await["id"].clone();
    let at = json!({ "channel": channel });
    let id = channel.as_str().unwrap().to_owned();
    assert_eq!(api.call("channels.get", at.clone()).await["description"], "Daily");
    assert!(api.call("channels.followers", at.clone()).await[0]["id"].is_string());
    asks(&mut api, "channels.follow", at.clone(), &["ChannelFollow", &id]).await;
    asks(&mut api, "channels.unfollow", at.clone(), &["ChannelUnfollow", &id]).await;
    api.call("channels.mute", at.clone()).await;
    assert_eq!(api.call("channels.get", at.clone()).await["muted"], true);
    api.call("channels.unmute", at.clone()).await;
    assert_eq!(api.call("channels.get", at.clone()).await["muted"], false);

    let posts = api.call("channels.messages", at.clone()).await;
    assert!(posts.is_array(), "{posts}");
    let heart = json!({ "channel": channel, "server_id": 7, "emoji": "❤️" });
    asks(&mut api, "channels.react", heart, &["ChannelReact", "server_id: 7", "❤"]).await;
    let seen = json!({ "channel": channel, "posts": [7, 8] });
    asks(&mut api, "channels.seen", seen, &["ChannelSeen", "[7, 8]"]).await;
    let ana = json!({ "channel": channel, "user": ANA });
    asks(&mut api, "channels.demote", ana.clone(), &["ChannelDemote", ANA]).await;
    asks(&mut api, "channels.transfer", ana, &["ChannelTransfer", ANA]).await;
    api.call("channels.delete", at).await;
    assert!(!api.call("channels.list", json!({})).await.to_string().contains(&id));
}

#[tokio::test]
async fn labels_go_and_messages_and_quick_replies_have_them() {
    let mut api = Api::linked().await;
    api.whatsapp.deliver("shop", received("A", words("Hello"), None)).await.unwrap();
    api.call("labels.save", json!({ "label": "21", "name": "Paid", "color": 3 })).await;
    let on = json!({ "label": "21", "id": "A" });
    asks(&mut api, "labels.add_message", on.clone(), &["\"21\"", "\"A\""]).await;
    asks(&mut api, "labels.take_message", on, &["\"21\"", "\"A\""]).await;
    api.call("labels.delete", json!({ "label": "21" })).await;
    assert!(!api.call("labels.list", json!({})).await.to_string().contains("Paid"));
    let hours = json!({ "id": "hours", "shortcut": "hours", "message": "Open from 9 to 5", "keywords": ["open"] });
    asks(&mut api, "quick_replies.save", hours, &["QuickReplySave", "Open from 9 to 5", "[\"open\"]"]).await;
    asks(&mut api, "quick_replies.delete", json!({ "id": "hours" }), &["QuickReplyDelete", "hours"]).await;
}

#[tokio::test]
async fn another_business_shows_its_profile_and_catalog() {
    let mut api = Api::linked().await;
    let shown = api.call("business.get", json!({ "business": ANA })).await;
    assert_eq!((&shown["id"], &shown["description"]), (&json!(ANA), &json!("Bread and cake")));
    let ask = json!({ "business": ANA, "limit": 5 });
    asks(&mut api, "business.products", ask, &["BusinessProducts", ANA, "limit: Some(5)"]).await;
    asks(&mut api, "business.remove_cover", json!({ "photo": "77" }), &["BusinessRemoveCover", "\"77\""]).await;
}

#[tokio::test]
async fn the_own_profile_and_the_timer_of_new_chats_change() {
    let mut api = Api::linked().await;
    asks(&mut api, "profile.set_name", json!({ "name": "Harbour Bakery" }), &["ProfileSetName", "Harbour Bakery"])
        .await;
    asks(&mut api, "profile.set_about", json!({ "about": "Open" }), &["ProfileSetAbout", "Open"]).await;
    let picture = json!({ "picture": { "base64": PNG } });
    asks(&mut api, "profile.set_picture", picture, &["ProfileSetPicture", "id: Some("]).await;
    let week = json!({ "seconds": 604_800 });
    asks(&mut api, "privacy.new_chats_disappear", week, &["PrivacyNewChats", "604800"]).await;
}

#[tokio::test]
async fn the_status_of_a_contact_is_listed() {
    let mut api = Api::linked().await;
    let post =
        Inbound { chat: "status@broadcast".into(), sender: ANA.into(), ..received("S1", words("Fresh bread"), None) };
    api.whatsapp.deliver("shop", post).await.unwrap();
    let list = api.call("status.list", json!({})).await;
    assert_eq!((&list[0]["text"], &list[0]["sender"]), (&json!("Fresh bread"), &json!(ANA)), "{list}");
}

#[tokio::test]
async fn buttons_of_every_kind_and_a_bill_with_pix_go_out() {
    let mut api = Api::linked().await;
    let buttons = json!([
        { "type": "url", "text": "Open the shop", "url": "https://shop.example" },
        { "type": "copy", "text": "Copy the code", "code": "SAVE10" },
    ]);
    let ask = json!({ "to": ANA, "text": "Ten percent off", "buttons": buttons, "wait_seconds": 10 });
    api.call("messages.send_buttons", ask).await;
    let pay = json!([{ "type": "pix", "name": "Shop", "key": "39580525000189", "key_type": "cnpj" }]);
    let bill = json!({ "reference": "A-7", "currency": "BRL", "items": [{ "name": "Mug", "price": 20 }], "pay": pay });
    api.call("messages.send_bill", json!({ "to": ANA, "text": "Thank you", "bill": bill, "wait_seconds": 10 })).await;
    let sent = api.whatsapp.sent.lock();
    let Content::Buttons { buttons, .. } = &sent[0].content else { panic!("{:?}", sent[0].content) };
    assert!(matches!(&buttons[0], Button::Url { url, .. } if url == "https://shop.example"));
    assert!(matches!(&buttons[1], Button::Copy { code, .. } if code == "SAVE10"));
    let told = json!(sent[1].content);
    assert_eq!((&told["type"], &told["bill"]["pay"][0]["key"]), (&json!("bill"), &json!("39580525000189")), "{told}");
}
