//! A speech server that pretends, and everything that speaks or listens through it.

use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use parking_lot::Mutex;
use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::ops::types::Media;
use wavepost::speech::Place;

use crate::common::Api;
use crate::content::received;

/// A second of a tone, two sides, 16 kHz.
pub fn sound() -> Vec<u8> {
    let samples: Vec<u8> = (0..16_000i32)
        .flat_map(|n| {
            let one = ((n % 40 - 20) * 400) as i16;
            [one, -one]
        })
        .flat_map(i16::to_le_bytes)
        .collect();
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + samples.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1u16, 2].iter().flat_map(|v| v.to_le_bytes()));
    wav.extend([16_000u32, 64_000].iter().flat_map(|v| v.to_le_bytes()));
    wav.extend([4u16, 16].iter().flat_map(|v| v.to_le_bytes()));
    wav.extend(b"data");
    wav.extend((samples.len() as u32).to_le_bytes());
    wav.extend(samples);
    wav
}

type Heard = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

async fn answer(State(heard): State<Heard>, uri: Uri, headers: HeaderMap, body: Bytes) -> Response {
    if headers.get("authorization").is_none_or(|a| a != "Bearer quiet") {
        return (StatusCode::UNAUTHORIZED, r#"{"error":{"message":"no such key"}}"#).into_response();
    }
    heard.lock().push((uri.path().to_owned(), body.to_vec()));
    match uri.path() {
        "/v1/audio/speech" if body.windows(6).any(|w| w == b"broken") => "<html>".into_response(),
        "/v1/audio/speech" => sound().into_response(),
        "/v1/audio/voices" => {
            r#"{"voices":[{"name":"id-ID-ArdiNeural","gender":"Male","language":"id-ID"}]}"#.into_response()
        }
        "/v1/audio/transcriptions" => r#"{"text":" Good morning. "}"#.into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn server() -> (Heard, Place) {
    let heard = Heard::default();
    let app = Router::new().fallback(answer).with_state(heard.clone());
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let place = Place {
        url: format!("http://{}/v1", socket.local_addr().unwrap()),
        key: Some("quiet".into()),
        model: "tts-1".into(),
        voice: "alloy".into(),
        listens_with: "whisper-1".into(),
    };
    tokio::spawn(async { axum::serve(socket, app).await });
    (heard, place)
}

async fn start() -> (Heard, Api) {
    let (heard, place) = server().await;
    (heard, Api::set(Arc::default(), |s| s.speech = Some(place)).await.link().await)
}

#[tokio::test]
async fn words_become_sound_and_sound_becomes_words() {
    let (heard, mut api) = start().await;
    assert_eq!(api.call("server.info", json!({})).await["can_speak"], true);
    let voices = api.call("speech.voices", json!({})).await;
    assert_eq!((&voices[0]["id"], &voices[0]["language"]), (&json!("id-ID-ArdiNeural"), &json!("id-ID")));

    let said = api.call("speech.say", json!({ "text": "Your order is ready", "speed": 1.25 })).await;
    assert_eq!(said["mime"], "audio/wav");
    let asked: Value = serde_json::from_slice(&heard.lock().last().unwrap().1).unwrap();
    assert_eq!((&asked["voice"], &asked["input"]), (&json!("alloy"), &json!("Your order is ready")));
    let existing = api.core.media.put(b"<html>").await.unwrap();
    for (body, status, code) in [
        (json!({ "text": " " }), 400, "VALIDATION_ERROR"),
        (json!({ "text": "a", "speed": 9 }), 400, "VALIDATION_ERROR"),
        (json!({ "text": "broken" }), 502, "SPEECH_FAILED"),
    ] {
        let (got, no) = api.ask("owner", "POST", "/v1/speech", body).await;
        assert_eq!((got, no["error"]["code"].as_str()), (status, Some(code)), "{no}");
    }

    assert!(api.core.media.here(&existing).await.unwrap().is_some());

    // What somebody says is written down next to the message.
    let id = api.core.media.put(&sound()).await.unwrap();
    let file = Media { id: Some(id), mime: Some("audio/wav".into()), ..Media::default() };
    let voice = Content::Voice { file, view_once: false };
    api.whatsapp.deliver("shop", received("V1", voice, None)).await.unwrap();
    let words = api.call("messages.words", json!({ "id": "V1", "language": "id" })).await;
    assert_eq!(words, json!({ "text": "Good morning." }));
    let form = heard.lock().last().unwrap().1.clone();
    assert!(String::from_utf8_lossy(&form).contains("name=\"language\"\r\n\r\nid\r\n"));
    assert_eq!(api.call("messages.get", json!({ "id": "V1" })).await["metadata"]["transcript"], "Good morning.");
}

#[tokio::test]
async fn a_call_speaks_and_each_side_is_written_down() {
    let (heard, mut api) = start().await;
    let ring = json!({ "to": "6281234567890", "say": "Your parcel is here", "voice": "nova", "hang_up_after": true });
    let call = api.call("calls.start", ring).await;
    let asked: Value = serde_json::from_slice(&heard.lock().last().unwrap().1).unwrap();
    assert_eq!((&asked["voice"], &asked["input"]), (&json!("nova"), &json!("Your parcel is here")));
    let both = json!({ "file": { "base64": "AA==" }, "say": "Hello" });
    let path = format!("/v1/devices/shop/calls/{}/play", call["id"].as_str().unwrap());
    assert_eq!(api.ask("owner", "POST", &path, both).await.0, 400);
    assert_eq!(api.ask("owner", "POST", &path, json!({})).await.0, 400);

    let words = path.replace("/play", "/words");
    let (status, no) = api.ask("owner", "POST", &words, json!({})).await;
    assert_eq!((status, &no["error"]["code"]), (404, &json!("NO_RECORDING")));
    let id = api.core.media.put(&sound()).await.unwrap();
    let row = call["id"].as_str().unwrap().to_owned();
    api.core.store.write(move |c| c.execute("UPDATE calls SET recording = ?1 WHERE id = ?2", [id, row])).await.unwrap();
    let before = heard.lock().len();
    let said = api.call("calls.words", json!({ "call": call["id"] })).await;
    assert_eq!(said, json!({ "ours": "Good morning.", "theirs": "Good morning." }));
    assert_eq!(heard.lock().len(), before + 2, "each side alone");
}

#[tokio::test]
async fn without_a_server_it_says_what_to_set() {
    let api = Api::linked().await;
    let (status, no) = api.ask("owner", "POST", "/v1/speech", json!({ "text": "Hello" })).await;
    assert_eq!((status, &no["error"]["code"]), (501, &json!("SPEECH_NOT_SET")));
    assert!(no["error"]["message"].as_str().unwrap().contains("WAVEPOST_SPEECH_URL"));
}

#[tokio::test]
async fn a_file_is_made_fit_without_being_sent_and_can_be_deleted() {
    let mut api = Api::linked().await;
    let base64 = |bytes: &[u8]| base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes);
    let voice = json!({ "file": { "base64": base64(&sound()) }, "to": "voice" });
    let made = api.call("media.convert", voice).await;
    assert!(made["mime"].as_str().unwrap().starts_with("audio/ogg"), "{made}");
    assert_eq!(made["seconds"], 1);
    let sticker = api.call("media.convert", json!({ "file": { "base64": crate::ops::PNG }, "to": "sticker" })).await;
    assert_eq!((&sticker["mime"], &sticker["width"]), (&json!("image/webp"), &json!(512)));
    assert_eq!(api.call("server.info", json!({})).await["can_convert"], true);

    // A key for one device deletes the files of that device, and no others.
    let picture = json!({ "to": "6281234567890", "file": { "base64": crate::ops::PNG }, "wait_seconds": 5 });
    let sent = api.call("messages.send_image", picture).await;
    let file = sent["content"]["file"]["id"].as_str().unwrap().to_owned();
    let key = |devices: Value| json!({ "name": "one", "permissions": ["read", "delete"], "devices": devices });
    api.call("devices.create", json!({ "id": "other" })).await;
    let theirs = api.call("keys.create", key(json!(["other"]))).await["secret"].as_str().unwrap().to_owned();
    let ours = api.call("keys.create", key(json!(["shop"]))).await["secret"].as_str().unwrap().to_owned();
    let path = format!("/v1/media/{file}");
    assert_eq!(api.ask(&theirs, "DELETE", &path, json!(null)).await.0, 404);
    assert_eq!(api.ask(&ours, "DELETE", &path, json!(null)).await.0, 200);
    assert_eq!(api.ask("owner", "GET", &path, json!(null)).await.0, 404);
    api.call("media.delete", json!({ "id": sticker["id"] })).await;
}

pub async fn every_operation() -> std::collections::BTreeSet<String> {
    let (_, mut api) = start().await;
    let said = api.call("speech.say", json!({ "text": "Hello" })).await;
    api.call("speech.voices", json!({})).await;
    let voice = api.call("media.convert", json!({ "file": { "id": said["id"] }, "to": "voice" })).await;
    let file =
        Media { id: Some(voice["id"].as_str().unwrap().into()), mime: Some("audio/ogg".into()), ..Media::default() };
    api.whatsapp.deliver("shop", received("V1", Content::Voice { file, view_once: false }, None)).await.unwrap();
    api.call("messages.words", json!({ "id": "V1" })).await;
    let call = api.call("calls.start", json!({ "to": "6281234567890" })).await;
    let (id, row) = (said["id"].as_str().unwrap().to_owned(), call["id"].as_str().unwrap().to_owned());
    api.core.store.write(move |c| c.execute("UPDATE calls SET recording = ?1 WHERE id = ?2", [id, row])).await.unwrap();
    api.call("calls.words", json!({ "call": call["id"] })).await;
    api.call("media.delete", json!({ "id": said["id"] })).await;
    std::mem::take(&mut api.called)
}

/// The way an agent such as PicoClaw speaks.
#[tokio::test]
async fn an_agent_talks_over_the_bridge() {
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message;
    let mut api = Api::linked().await;
    let key = json!({ "name": "agent", "permissions": ["read", "send"], "devices": ["shop"] });
    let key = api.call("keys.create", key).await["secret"].as_str().unwrap().to_owned();
    let at = |rest: &str| format!("{}/v1/devices/{rest}", api.base.replace("http", "ws"));
    for wrong in ["shop/bridge".to_owned(), "shop/bridge?token=no".into(), format!("other/bridge?token={key}")] {
        assert!(tokio_tungstenite::connect_async(at(&wrong)).await.is_err(), "{wrong}");
    }
    let own = at(&format!("shop/bridge?token={key}&starts_with=@bot"));
    let (mut line, _) = tokio_tungstenite::connect_async(own).await.unwrap();
    let next = async |line: &mut tokio_tungstenite::WebSocketStream<_>| loop {
        match line.next().await.unwrap().unwrap() {
            Message::Text(text) => return serde_json::from_str::<Value>(&text).unwrap(),
            _ => continue,
        }
    };
    let words = crate::content::words;
    api.whatsapp.deliver("shop", received("B1", words("not for you"), None)).await.unwrap();
    api.whatsapp.deliver("shop", received("B2", words("@bot are you there?"), None)).await.unwrap();
    let heard = next(&mut line).await;
    assert_eq!(
        (&heard["type"], &heard["id"], &heard["content"], &heard["chat"], &heard["from"]),
        (
            &json!("message"),
            &json!("B2"),
            &json!("@bot are you there?"),
            &json!("6281234567890@s.whatsapp.net"),
            &json!("6281234567890@s.whatsapp.net")
        ),
        "{heard}"
    );
    line.send(Message::text(r#"{"type":"typing"}"#)).await.unwrap();
    line.send(Message::text(r#"{"type":"message","to":"nobody","content":"Hi"}"#)).await.unwrap();
    let no = next(&mut line).await;
    assert_eq!((&no["type"], &no["to"]), (&json!("error"), &json!("nobody")));
    let reply = json!({ "type": "message", "to": heard["chat"], "content": "Yes, here I am" });
    line.send(Message::text(reply.to_string())).await.unwrap();
    for _ in 0..500 {
        if !api.whatsapp.sent.lock().is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    let sent = api.whatsapp.sent.lock();
    assert!(matches!(&sent[0].content, Content::Text { text, .. } if text == "Yes, here I am"));
}
