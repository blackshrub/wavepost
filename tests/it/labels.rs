//! Labels next to chats, pictures in the lists, and what a number shows about itself.

use std::time::Duration;

use serde_json::{Value, json};
use wavepost::engine::{Inbound, LinkEvent};
use wavepost::ops::whatsapp::Action;

use crate::common::Api;
use crate::content::{received, words};
use crate::people::told;

const ANA: &str = "6281200000001@s.whatsapp.net";
const BUDI: &str = "6281200000002@s.whatsapp.net";
const HIDDEN: &str = "77000000000009@lid";

async fn wrote(api: &Api, chat: &str, lid: Option<&str>) {
    let from = Inbound {
        chat: chat.into(),
        sender: chat.into(),
        sender_lid: lid.map(str::to_owned),
        ..received(&format!("M-{chat}"), words("Hi"), None)
    };
    api.whatsapp.deliver("shop", from).await.unwrap();
}

fn asked(api: &Api, what: fn(&Action) -> bool) -> usize {
    api.whatsapp.asked.lock().iter().filter(|a| what(a)).count()
}

#[tokio::test]
async fn labels_stand_next_to_the_chats() {
    let mut api = Api::linked().await;
    wrote(&api, ANA, Some(HIDDEN)).await;
    wrote(&api, BUDI, None).await;
    api.call("labels.save", json!({ "label": "5", "name": "Garden", "color": 4 })).await;
    api.call("labels.add", json!({ "label": "5", "chat": ANA })).await;
    let garden = json!([{ "id": "5", "name": "Garden", "color": 4 }]);
    let chats = api.call("chats.list", json!({})).await;
    let labels =
        |chat: &str| chats["chats"].as_array().unwrap().iter().find(|c| c["id"] == chat).unwrap()["labels"].clone();
    assert_eq!((labels(ANA), labels(BUDI)), (garden.clone(), Value::Null));
    for label in ["5", "garden"] {
        let some = api.call("chats.list", json!({ "label": label })).await;
        assert_eq!((&some["total"], &some["chats"][0]["id"]), (&json!(1), &json!(ANA)));
    }
    let path = "/v1/devices/shop/chats?label=none";
    assert_eq!(api.ask("owner", "GET", path, Value::Null).await.0, 404);
    assert_eq!(api.call("chats.get", json!({ "chat": ANA })).await["labels"], garden);
    assert_eq!(api.call("contacts.get", json!({ "contact": ANA })).await["labels"], garden);

    // The phone names a chat by its hidden id, and everybody else reads the number.
    api.whatsapp.world.lock().labels.get_mut("5").unwrap().chats = vec![HIDDEN.into()];
    let data = json!({ "label_id": "5", "labeled": true, "chat_id": HIDDEN });
    api.whatsapp.tell("shop", LinkEvent::Label { event: "label.association", data }).await;
    assert_eq!(told(&mut api, "label.association").await[0]["chat_id"], ANA);
    assert_eq!(api.call("labels.list", json!({})).await[0]["chats"], json!([ANA]));
    assert_eq!(api.call("chats.get", json!({ "chat": ANA })).await["labels"], garden);

    // A new name keeps the colour, the place and the chats.
    api.call("labels.save", json!({ "label": "5", "name": "Lawn" })).await;
    let all = api.call("labels.list", json!({})).await;
    assert_eq!((&all[0]["name"], &all[0]["color"], &all[0]["kind"]), (&json!("Lawn"), &json!(4), &json!("custom")));
    // Ten pages of chats are no ten questions to the phone.
    let before = asked(&api, |a| matches!(a, Action::LabelList(_)));
    for _ in 0..10 {
        api.call("chats.list", json!({})).await;
    }
    assert!(asked(&api, |a| matches!(a, Action::LabelList(_))) <= before + 1);
    // What the phone sends all at once after linking also counts.
    api.whatsapp.world.lock().labels.get_mut("5").unwrap().chats = vec![BUDI.into()];
    api.whatsapp.tell("shop", LinkEvent::LabelsRead).await;
    assert_eq!(api.call("chats.list", json!({ "label": "5" })).await["chats"][0]["id"], BUDI);
}

#[tokio::test]
async fn pictures_come_with_the_list_when_asked_for() {
    let mut api = Api::linked().await;
    let hides = "6281200000403@s.whatsapp.net";
    for chat in [ANA, BUDI, hides] {
        wrote(&api, chat, None).await;
    }
    api.whatsapp.world.lock().pictures.insert(ANA.into(), "ana".into());
    let own = |a: &Action| matches!(a, Action::ContactPicture(p) if p.contact.0.starts_with("62812000000") || p.contact.0.starts_with("62812000004"));
    assert!(!api.call("chats.list", json!({})).await.to_string().contains("picture_url"));
    assert_eq!(asked(&api, own), 0, "nobody asked for pictures");
    let mut shown = Value::Null;
    for _ in 0..500 {
        shown = api.call("chats.list", json!({ "pictures": true })).await;
        if asked(&api, own) == 3 && shown.to_string().contains("picture_url") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let of = |all: &Value, chat: &str| {
        all["chats"].as_array().unwrap().iter().find(|c| c["id"] == chat).unwrap()["picture_url"].clone()
    };
    assert_eq!((of(&shown, ANA), of(&shown, BUDI)), (json!("https://example.com/ana.jpg"), Value::Null));
    // Who has none, or hides it, is not asked again with every look at the list.
    for _ in 0..5 {
        api.call("chats.list", json!({ "pictures": true })).await;
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(asked(&api, own), 3);
    let gone = LinkEvent::Person { event: "contact.picture", data: json!({ "id": ANA, "removed": true }) };
    api.whatsapp.tell("shop", gone).await;
    assert!(of(&api.call("chats.list", json!({ "pictures": true })).await, ANA).is_null());

    let why = async |api: &mut Api, who: &str| {
        api.call("contacts.picture", json!({ "contact": who })).await["reason"].clone()
    };
    assert_eq!((why(&mut api, BUDI).await, why(&mut api, hides).await), (json!("none"), json!("hidden")));
}

#[tokio::test]
async fn a_device_shows_its_own_about_and_picture() {
    let mut api = Api::linked().await;
    let own = api.core.device("shop").await.unwrap().jid.unwrap();
    api.call("profile.set_about", json!({ "about": "Open from nine" })).await;
    api.whatsapp.world.lock().pictures.insert(own.clone(), "shop".into());
    api.call("contacts.picture", json!({ "contact": own })).await;
    let me = api.call("devices.get", json!({})).await;
    assert_eq!((&me["about"], &me["picture_url"]), (&json!("Open from nine"), &json!("https://example.com/shop.jpg")));
    api.call("profile.remove_picture", json!({})).await;
    assert!(api.call("devices.get", json!({})).await["picture_url"].is_null());
}
