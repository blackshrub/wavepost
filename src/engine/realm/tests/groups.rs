//! Groups between real clients: who is in, what they read, and what they are not told.

use super::*;

/// Ana made a group with Budi and Citra. All three are linked.
async fn team() -> (Town, String) {
    let town = two().await;
    town.realm.person(CITRA, "Citra");
    town.link("citra", CITRA).await;
    let made = town.call("ana", "groups.create", json!({ "name": "Team", "participants": [BUDI, CITRA] })).await;
    let group = made["id"].as_str().unwrap().to_owned();
    (town, group)
}

/// Every phone shows every message once, nothing empty, and a new member sees nothing from before.
#[tokio::test(flavor = "multi_thread")]
async fn a_group_has_no_ghosts() {
    const DEWI: &str = "628111000004";
    let (town, group) = team().await;
    town.realm.person(DEWI, "Dewi");
    for n in 1..=5 {
        town.send("ana", &group, &format!("Note {n}")).await;
        town.send("budi", &group, &format!("Answer {n}")).await;
    }
    town.realm.types(CITRA, &group, &text("From a phone"));
    for phone in [ANA, BUDI, CITRA] {
        for n in 1..=5 {
            town.shows(phone, &format!("Note {n}")).await;
            town.shows(phone, &format!("Answer {n}")).await;
        }
    }
    tokio::join!(town.reads("ana", &group, "From a phone"), town.reads("budi", &group, "From a phone"));
    town.call("ana", "groups.add", json!({ "group": group, "participants": [DEWI] })).await;
    town.send("ana", &group, "Welcome Dewi").await;
    town.send("budi", &group, "Hello Dewi").await;
    tokio::join!(town.shows(DEWI, "Welcome Dewi"), town.shows(DEWI, "Hello Dewi"));
    assert_eq!(town.realm.shows(DEWI).len(), 2, "a new member sees only what comes after");
    for (phone, count) in [(ANA, 13), (BUDI, 13), (CITRA, 12)] {
        let shows = town.realm.shows(phone);
        let texts: Vec<String> = shows.iter().map(phone::Shown::text).collect();
        assert!(texts.iter().all(|t| !t.is_empty()), "{phone}: {texts:?}");
        assert_eq!(texts.len(), count, "{phone}: {texts:?}");
        assert_eq!(town.realm.closed(phone), Vec::<String>::new());
    }
    // One stanza for everybody, and the key of the group goes out once to each device.
    let sent = town.realm.sent(ANA, "message");
    let keys = |n: &Node| n.get_optional_child("participants").map_or(0, |p| p.get_children_by_tag("to").count());
    let notes: Vec<usize> = sent.iter().filter(|n| attr(n, "to") == group).map(keys).collect();
    assert_eq!(notes.len(), 6);
    assert!(notes[0] == 5 && notes[2..5].iter().all(|n| *n <= 1), "{notes:?} {:?}", sent[4]);
}

/// Adding, promoting, demoting and removing: one answer for each person, and the number stays online after a refusal.
#[tokio::test(flavor = "multi_thread")]
async fn people_in_a_group_change_one_by_one() {
    const DEWI: &str = "628111000004";
    const EKA: &str = "628111000005";
    let (town, group) = team().await;
    town.realm.person(DEWI, "Dewi");
    town.realm.person(EKA, "Eka");
    town.realm.keeps_out_of_groups(EKA);
    let who = |all: &[&str]| json!({ "group": group, "participants": all });
    let answer = town.call("ana", "groups.add", who(&[DEWI, EKA])).await;
    let of = |phone: &str| answer.as_array().unwrap().iter().find(|c| c["id"].as_str().unwrap().starts_with(phone));
    let (dewi, eka) = (of(DEWI).unwrap(), of(EKA).unwrap());
    assert_eq!((&dewi["ok"], &eka["ok"], &eka["error"]), (&json!(true), &json!(false), &json!("403")), "{answer:#}");
    assert_eq!(eka["invite_code"], "Private1");
    town.roles("budi", &group, &[(DEWI, "member"), (EKA, ""), (ANA, "owner")]).await;
    town.call("ana", "groups.promote", who(&[BUDI])).await;
    town.roles("citra", &group, &[(BUDI, "admin"), (CITRA, "member")]).await;
    let refused = town.ask("citra", "groups.remove", who(&[DEWI])).await;
    assert!(refused.as_ref().is_err_and(|e| e.contains("403") || e.contains("admin")), "{refused:?}");
    let nobody = town.call("ana", "groups.add", who(&["628999999999"])).await;
    assert_eq!((&nobody[0]["ok"], &nobody[0]["error"]), (&json!(false), &json!("404")), "{nobody}");
    town.call("budi", "groups.remove", who(&[DEWI])).await;
    town.call("ana", "groups.demote", who(&[BUDI])).await;
    town.roles("citra", &group, &[(DEWI, ""), (BUDI, "member")]).await;
    for device in ["ana", "budi", "citra"] {
        assert_eq!(town.call(device, "devices.get", json!({ "id": device })).await["state"], "logged_in");
    }
    town.send("citra", &group, "All still here").await;
    tokio::join!(town.shows(ANA, "All still here"), town.shows(BUDI, "All still here"));
    town.send("ana", &group, "Without Dewi").await;
    town.shows(CITRA, "Without Dewi").await;
    assert!(town.realm.shows(DEWI).is_empty(), "a removed member reads on");
}

/// The mark for everybody arrives on every phone as WhatsApp's own, with no list of numbers.
#[tokio::test(flavor = "multi_thread")]
async fn everyone_is_mentioned_without_a_list() {
    let (town, group) = team().await;
    let body = json!({ "type": "text", "to": group, "text": "Meeting at ten", "mention_all": true });
    town.call("ana", "messages.send", body).await;
    for phone in [BUDI, CITRA] {
        let shown = town.shows(phone, "Meeting at ten").await;
        let text = shown.message.extended_text_message.as_option().unwrap();
        let context = text.context_info.as_option().unwrap();
        assert_eq!((context.non_jid_mentions, context.mentioned_jid.len()), (Some(1), 0));
    }
}

/// A link lets people in, an admin approves first when the group asks for that, and a replaced link is worth nothing.
#[tokio::test(flavor = "multi_thread")]
async fn a_group_link_works_until_it_is_replaced() {
    const DEWI: &str = "628111000004";
    let (town, group) = team().await;
    town.realm.person(DEWI, "Dewi");
    town.link("dewi", DEWI).await;
    town.call("ana", "groups.remove", json!({ "group": group, "participants": [CITRA] })).await;
    let link = town.call("ana", "groups.invite", json!({ "group": group })).await["link"].clone();
    let seen = town.call("citra", "groups.preview", json!({ "invite": link })).await;
    assert_eq!((&seen["id"], &seen["name"]), (&json!(group), &json!("Team")));
    let joined = town.call("citra", "groups.join", json!({ "invite": link })).await;
    assert_eq!(joined, json!({ "group": group, "waiting": false }));
    town.roles("budi", &group, &[(CITRA, "member")]).await;
    let denied = town.ask("budi", "groups.invite", json!({ "group": group })).await;
    assert!(denied.is_err(), "{denied:?}");
    town.call("ana", "groups.settings", json!({ "group": group, "approve_members": true })).await;
    let joined = town.call("dewi", "groups.join", json!({ "invite": link })).await;
    assert_eq!(joined["waiting"], true, "{joined}");
    let asks = town.call("ana", "groups.requests", json!({ "group": group })).await;
    assert_eq!(asks.as_array().unwrap().len(), 1, "{asks:#}");
    town.call("ana", "groups.approve", json!({ "group": group, "participants": [DEWI] })).await;
    town.roles("budi", &group, &[(DEWI, "member")]).await;
    let new = town.call("ana", "groups.reset_invite", json!({ "group": group })).await["link"].clone();
    assert_ne!(new, link);
    town.call("citra", "groups.leave", json!({ "group": group })).await;
    let old = town.ask("citra", "groups.join", json!({ "invite": link })).await;
    assert!(old.is_err(), "the old link still works: {old:?}");
}

/// Name, description, picture and rules: what one admin sets is what the others read back.
#[tokio::test(flavor = "multi_thread")]
async fn the_settings_of_a_group_are_read_back() {
    let (town, group) = team().await;
    let with = |mut more: Value| {
        more["group"] = group.as_str().into();
        more
    };
    town.call("ana", "groups.rename", with(json!({ "name": "Shop team" }))).await;
    town.call("ana", "groups.describe", with(json!({ "description": "Every morning at ten" }))).await;
    town.call("ana", "groups.settings", with(json!({ "only_admins_send": true, "only_admins_edit": true }))).await;
    let set = |a: &Value| a["settings"]["only_admins_send"] == true && a["settings"]["only_admins_edit"] == true;
    let seen = town.until("budi", "groups.get", with(json!({})), set).await;
    assert_eq!((&seen["name"], &seen["description"]), (&json!("Shop team"), &json!("Every morning at ten")));
    town.call("ana", "groups.settings", with(json!({ "only_admins_send": false }))).await;
    town.until("budi", "groups.get", with(json!({})), |a| a["settings"]["only_admins_send"] == false).await;
    let refused = town.ask("budi", "groups.rename", with(json!({ "name": "Mine" }))).await;
    assert!(refused.is_err(), "{refused:?}");
    let mut png = Vec::new();
    let image = image::RgbImage::from_pixel(700, 500, image::Rgb([200, 30, 30]));
    image.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
    let picture = json!({ "picture": { "base64": BASE64_STANDARD.encode(&png) } });
    town.call("ana", "groups.set_picture", with(picture)).await;
    let shown = town.call("budi", "groups.picture", with(json!({}))).await;
    let got = town.realm.file(shown["url"].as_str().unwrap());
    let got = image::load_from_memory_with_format(&got, image::ImageFormat::Jpeg).unwrap();
    assert_eq!((got.width(), got.height()), (500, 500), "a square, as WhatsApp wants it");
    town.call("ana", "groups.remove_picture", with(json!({}))).await;
    let none = town.ask("budi", "groups.picture", with(json!({}))).await;
    assert!(none.as_ref().map_or(true, |a| a["url"].is_null()), "{none:?}");
}

/// An admin deletes what somebody else wrote. The phones hear whose message it was.
#[tokio::test(flavor = "multi_thread")]
async fn an_admin_deletes_the_message_of_a_member() {
    let (town, group) = team().await;
    let id = town.send("budi", &group, "Buy followers now").await;
    tokio::join!(town.reads("ana", &group, "Buy followers now"), town.reads("citra", &group, "Buy followers now"));
    town.call("ana", "messages.revoke", json!({ "id": id })).await;
    for device in ["ana", "budi", "citra"] {
        town.until(device, "messages.get", json!({ "id": id }), |m| m["deleted_at"].is_i64()).await;
    }
    let shows = town.realm.shows(CITRA);
    let key = shows.iter().find_map(|s| s.message.protocol_message.as_option()?.key.as_option()).unwrap();
    assert_eq!((key.id.as_deref(), key.from_me), (Some(id.as_str()), Some(false)));
    let writer = town.call("ana", "contacts.check", json!({ "phones": [BUDI] })).await[0].clone();
    let named = key.participant.clone().unwrap();
    assert!([&writer["id"], &writer["lid"]].iter().any(|w| **w == json!(named)), "{named} is not {writer}");
    let sent = town.realm.sent(ANA, "message");
    assert_eq!(attr(sent.last().unwrap(), "edit"), "8", "the mark of an admin");
}
