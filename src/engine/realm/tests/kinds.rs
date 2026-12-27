//! Every kind of message, sent by one number and read by another one.

use std::process::Command;
use std::sync::LazyLock;

use whatsapp_rust::wacore::proto_helpers::MessageExt as _;

use super::*;

/// Files of the kinds that people send, as base64.
static FILES: LazyLock<HashMap<&str, String>> = LazyLock::new(|| {
    let dir = tempfile::tempdir().unwrap();
    let picture = ["-f", "lavfi", "-i", "testsrc=size=640x360:rate=10:duration=1"];
    let sound = ["-f", "lavfi", "-i", "sine=frequency=440:duration=2"];
    let both: Vec<&str> = picture.iter().chain(&sound).copied().collect();
    let film = ["-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac", "-shortest"];
    let make = |name: &'static str, input: &[&str], options: &[&str]| {
        let path = dir.path().join(name);
        let done = Command::new("ffmpeg").args(["-v", "error", "-y"]).args(input).args(options).arg(&path).status();
        assert!(done.expect("these tests need ffmpeg").success(), "{name}");
        (name, BASE64_STANDARD.encode(std::fs::read(path).unwrap()))
    };
    let made = [
        make("photo.jpg", &picture, &["-frames:v", "1"]),
        make("photo.png", &picture, &["-frames:v", "1"]),
        make("clip.mp4", &both, &film),
        make("note.ogg", &sound, &["-c:a", "libopus"]),
        make("song.mp3", &sound, &[]),
    ];
    let paper = ("offer.pdf", BASE64_STANDARD.encode(b"%PDF-1.7\n%a small one\n"));
    made.into_iter().chain([paper]).collect()
});

fn file(name: &str) -> Value {
    json!({ "base64": FILES[name], "name": name })
}

/// Where the message that came in differs from the one that went out. The number of a stored file is its own on each side.
fn differs(at: &str, sent: &Value, back: &Value) -> Vec<String> {
    match (sent, back) {
        (Value::Object(sent), Value::Object(back)) => sent
            .iter()
            // Only a document travels with the name of its file.
            .filter(|(name, _)| *name != "name" || !back.contains_key("mime") || at.starts_with("document"))
            .filter(|(name, value)| !["id", "compress", "link_preview"].contains(&name.as_str()) && !value.is_null())
            .flat_map(|(name, value)| differs(&format!("{at}.{name}"), value, back.get(name).unwrap_or(&Value::Null)))
            .collect(),
        (Value::Array(sent), Value::Array(back)) if sent.len() == back.len() => {
            sent.iter().zip(back).flat_map(|(a, b)| differs(at, a, b)).collect()
        }
        _ if sent == back => vec![],
        _ => vec![format!("{at}: {sent} became {back}")],
    }
}

/// All kinds, to a person and to a group. Each one is encrypted, opened, and says the same on the other side. The phones
/// open them too, and a file has the same bytes.
#[tokio::test(flavor = "multi_thread")]
async fn every_kind_of_message_says_the_same_on_the_other_side() {
    let town = two().await;
    let made = town.call("ana", "groups.create", json!({ "name": "Team", "participants": [BUDI] })).await;
    let group = made["id"].as_str().unwrap().to_owned();
    let invite = town.call("ana", "groups.invite", json!({ "group": group })).await;
    let code = invite["code"].as_str().unwrap_or("AbCdEfGh").to_owned();
    let buttons = json!([
        { "type": "reply", "id": "y", "text": "Yes" },
        { "type": "url", "text": "Open", "url": "https://example.com" },
        { "type": "copy", "text": "Copy", "code": "SAVE10" },
    ]);
    let card = json!({ "file": file("photo.jpg"), "title": "T", "text": "One", "footer": "F", "buttons": buttons });
    let person = json!({ "name": "Ana", "phone": "6281234567890", "email": "ana@example.com" });
    let kinds = [
        json!({ "type": "text", "text": "Hello 👋 *bold*\nsecond line" }),
        json!({ "type": "link", "url": "https://example.com", "title": "T", "description": "D", "text": "See https://example.com" }),
        json!({ "type": "image", "file": file("photo.jpg"), "caption": "C" }),
        json!({ "type": "image", "file": file("photo.png") }),
        json!({ "type": "image", "file": file("photo.jpg"), "view_once": true }),
        json!({ "type": "video", "file": file("clip.mp4"), "caption": "C" }),
        json!({ "type": "gif", "file": file("clip.mp4") }),
        json!({ "type": "video_note", "file": file("clip.mp4") }),
        json!({ "type": "voice", "file": file("note.ogg") }),
        json!({ "type": "voice", "file": file("song.mp3") }),
        json!({ "type": "audio", "file": file("song.mp3") }),
        json!({ "type": "document", "file": file("offer.pdf"), "caption": "C" }),
        json!({ "type": "sticker", "file": file("photo.png") }),
        json!({ "type": "location", "latitude": -6.2, "longitude": 106.8, "name": "Monas", "address": "Jakarta" }),
        json!({ "type": "live_location", "latitude": -6.2, "longitude": 106.8, "caption": "C" }),
        json!({ "type": "contacts", "contacts": [person] }),
        json!({ "type": "contacts", "contacts": [person, { "name": "Budi", "phone": "628111000002" }] }),
        json!({ "type": "poll", "question": "Tea?", "options": ["Yes", "No"], "choices": 1 }),
        json!({ "type": "quiz", "question": "1 + 1?", "options": ["2", "3"], "correct": "2" }),
        json!({ "type": "event", "name": "Opening", "starts_at": 1_900_000_000, "description": "D" }),
        json!({ "type": "list", "text": "Pick", "button": "Menu", "footer": "F",
            "sections": [{ "title": "S", "rows": [{ "id": "a", "title": "A", "description": "D" }] }] }),
        json!({ "type": "buttons", "text": "Sure?", "buttons": buttons, "footer": "F", "file": file("photo.jpg") }),
        json!({ "type": "buttons", "text": "Take SAVE10 today", "buttons": buttons, "title": "T" }),
        json!({ "type": "carousel", "text": "Offers", "cards": [card, card] }),
        json!({ "type": "product", "owner": ANA, "product_id": "9", "title": "Bag", "currency": "IDR", "price": 125000.0,
            "file": file("photo.jpg") }),
        json!({ "type": "group_invite", "group": group, "code": code, "name": "Team" }),
    ];
    let mut wrong = Vec::new();
    for to in [BUDI, group.as_str()] {
        let mut ids = Vec::new();
        for content in &kinds {
            let mut body = content.clone();
            body["to"] = to.into();
            match town.ask("ana", "messages.send", body).await {
                Ok(sent) => ids.push((content["type"].as_str().unwrap(), sent["id"].as_str().unwrap().to_owned())),
                Err(e) => wrong.push(format!("{} to {to}: {e}", content["type"])),
            }
        }
        for (kind, id) in ids {
            let of = json!({ "id": id });
            let back = town.until("budi", "messages.get", of.clone(), |m| m["kind"].is_string()).await;
            let sent = town
                .until("ana", "messages.get", of, |m| !["queued", "sending"].contains(&m["state"].as_str().unwrap()))
                .await;
            wrong.extend(differs(&format!("{kind} to {to}"), &sent["content"], &back["content"]));
            // The phone of the other side and the own phone show it too, once, with everything in it.
            for phone in [ANA, BUDI] {
                let shown = town.shown(phone, &id).await;
                wrong.extend(differs(&format!("{kind} to {to} on {phone}"), &sent["content"], &json!(shown)));
            }
            assert_eq!(sent["text"], back["text"], "{kind}");
            if sent["content"]["file"].is_object() {
                let one = |device: &'static str| {
                    let (core, id) = (town.core.clone(), id.clone());
                    async move { std::fs::read(core.message_file(device, &id).await.unwrap().file.unwrap()).unwrap() }
                };
                assert!(one("ana").await == one("budi").await, "the file of a {kind} is another one");
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    // Everything has arrived by now, so what a phone could not open would stand here.
    for phone in [ANA, BUDI] {
        assert_eq!(town.realm.closed(phone).len(), 0, "{phone} could not open {:?}", town.realm.closed(phone));
        let shown = town.realm.shows(phone);
        assert_eq!(shown.iter().filter(|s| s.message.protocol_message.is_unset()).count(), kinds.len() * 2);
    }
}

/// Who voted for an option, as the one who asked sees it.
fn voters(votes: &Value, option: &str) -> Vec<String> {
    let of = votes.as_array().into_iter().flatten().find(|t| t["option"] == option);
    let all = of.into_iter().flat_map(|t| t["voters"].as_array().unwrap());
    all.map(|v| v.as_str().unwrap().split('@').next().unwrap().to_owned()).collect()
}

/// A vote, another one, and none at all: in a chat, and in a group that hides the numbers.
#[tokio::test(flavor = "multi_thread")]
async fn votes_of_another_number_are_counted() {
    let town = two().await;
    let made = town.call("ana", "groups.create", json!({ "name": "Team", "participants": [BUDI] })).await;
    let ask = json!({ "type": "poll", "question": "Lunch?", "options": ["Rice", "Noodles", "Soup"], "choices": 2 });
    for to in [BUDI, made["id"].as_str().unwrap()] {
        let mut ask = ask.clone();
        ask["to"] = to.into();
        let id = town.call("ana", "messages.send", ask).await["id"].clone();
        let of = json!({ "id": id });
        town.until("budi", "messages.get", of.clone(), |m| m["kind"] == "poll").await;
        for picked in [vec!["Rice", "Soup"], vec!["Noodles"], vec![]] {
            town.call("budi", "messages.vote", json!({ "id": id, "options": picked })).await;
            for device in ["ana", "budi"] {
                let right = |a: &Value| {
                    let count =
                        |option: &&str| voters(a, option) == if picked.contains(option) { vec![BUDI] } else { vec![] };
                    a.is_array() && ["Rice", "Noodles", "Soup"].iter().all(count)
                };
                town.until(device, "messages.votes", of.clone(), right).await;
            }
        }
        // The list of messages is as long as before, and the poll is still in it.
        let all = town.call("ana", "messages.list", json!({ "chat": to })).await;
        assert_eq!(all["messages"].as_array().unwrap().iter().filter(|m| m["kind"] == "poll").count(), 1, "{all:#}");
    }
}

/// A reply with a picture and one with a voice note, to a voice note. Buttons that mention somebody keep their link.
#[tokio::test(flavor = "multi_thread")]
async fn replies_and_mentions_go_with_every_kind() {
    let town = two().await;
    let made = town.call("ana", "groups.create", json!({ "name": "Team", "participants": [BUDI] })).await;
    let group = made["id"].as_str().unwrap();
    let voice = json!({ "type": "voice", "to": group, "file": file("note.ogg") });
    let asked = town.call("ana", "messages.send", voice.clone()).await["id"].clone();
    town.until("budi", "messages.get", json!({ "id": asked }), |m| m["kind"] == "voice").await;
    // The group hides phone numbers, so the mention carries the hidden id.
    let own = json!([town.call("budi", "contacts.check", json!({ "phones": [ANA] })).await[0]["lid"]]);
    let link = json!([{ "type": "url", "text": "Open", "url": "https://example.com/cart" }]);
    for mut body in [
        json!({ "type": "image", "file": file("photo.jpg"), "caption": "Like this?" }),
        voice,
        json!({ "type": "buttons", "text": "Look, @Ana", "buttons": link }),
    ] {
        (body["to"], body["reply_to"], body["mentions"]) = (group.into(), asked.clone(), json!([ANA]));
        let id = town.call("budi", "messages.send", body.clone()).await["id"].clone();
        town.stands("budi", id.as_str().unwrap(), "delivered").await;
        let got = town.until("ana", "messages.get", json!({ "id": id }), |m| m["kind"] == body["type"]).await;
        assert_eq!(got["reply_to"], asked, "{got:#}");
        assert_eq!(got["mentions"], own, "{got:#}");
        if body["type"] == "buttons" {
            assert_eq!(got["content"]["buttons"], link, "{got:#}");
        }
        // The phone shows what was answered, and who wrote it.
        let shown = town.realm.shows(ANA).into_iter().find(|s| id == s.id.as_str()).unwrap();
        let about = shown.message.context_info().unwrap();
        assert_eq!(about.stanza_id.as_deref(), asked.as_str());
        assert!(about.quoted_message.as_option().is_some_and(|q| q.audio_message.is_set()), "{about:?}");
    }
    let all = town.call("ana", "messages.list", json!({ "chat": group })).await;
    assert_eq!(all["messages"].as_array().unwrap().len(), 4, "{all:#}");
}
