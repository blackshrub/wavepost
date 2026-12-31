//! Files on their way in and out: when they are fetched, how large they may be, and what happens when one fails.

use std::path::Path;
use std::process::Command;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use axum::routing::get;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use reqwest::multipart::{Form, Part};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use wavepost::content::Content;
use wavepost::engine::Inbound;
use wavepost::ops::types::Media;

use crate::common::Api;
use crate::content::{received, sample};
use crate::payloads::media;
use crate::people::told;

const FRIEND: &str = "6281200000001";

pub fn text(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

fn base64(bytes: &[u8]) -> Value {
    json!({ "base64": text(bytes) })
}

/// Every file below a folder that a conversion or an upload left half done.
fn half_done(folder: &Path) -> Vec<String> {
    let mut left = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            left.extend(half_done(&path));
        } else if path.to_string_lossy().contains(".part") {
            left.push(path.display().to_string());
        }
    }
    left
}

#[tokio::test]
async fn a_received_file_stays_with_whatsapp_until_somebody_opens_it() {
    let mut api = Api::linked().await;
    let photo = sample("photo.jpg");
    for n in 0..10 {
        let content = Content::Image { file: media("image/jpeg"), caption: None, view_once: false, compress: false };
        let message = Inbound { raw: Some(photo.clone()), ..received(&format!("P{n}"), content, None) };
        api.whatsapp.deliver("shop", message).await.unwrap();
    }
    assert_eq!(api.call("messages.list", json!({ "limit": 20 })).await["messages"].as_array().unwrap().len(), 10);
    assert!(api.whatsapp.fetched.lock().is_empty(), "nobody opened a file yet");
    for _ in 0..2 {
        let request = api.http.get(format!("{}/v1/devices/shop/messages/P3/file", api.base)).bearer_auth("owner");
        assert_eq!(request.send().await.unwrap().bytes().await.unwrap(), photo);
    }
    assert_eq!(*api.whatsapp.fetched.lock(), ["P3"], "the second time it comes from the disk");
}

#[tokio::test]
async fn a_received_file_is_described_in_the_event() {
    let mut api = Api::linked().await;
    let (clip, paper) = (sample("clip.mp4"), sample("offer.pdf"));
    let mut film = media("video/mp4");
    film.facts.as_mut().unwrap().seconds = Some(2);
    let video = Content::Video { file: film, caption: Some("Look".into()), view_once: false, compress: false };
    let document = Content::Document { file: media("application/pdf"), caption: None };
    for (id, content, raw) in [("V1", video, &clip), ("D1", document, &paper)] {
        let message = Inbound { raw: Some(raw.clone()), ..received(id, content, None) };
        api.whatsapp.deliver("shop", message).await.unwrap();
    }
    let events = told(&mut api, "message").await;
    let (film, page) = (&events[0], &events[1]);
    assert_eq!(film["video"], json!({ "path": "statics/media/shop/V1.mp4", "caption": "Look" }));
    let about = &film["media_info"];
    assert_eq!(
        (&about["mime_type"], &about["file_length"], &about["seconds"]),
        (&json!("video/mp4"), &json!(1200), &json!(2))
    );
    assert_eq!((&about["width"], &about["height"]), (&json!(640), &json!(480)));
    assert_eq!(page["document"], "statics/media/shop/D1.pdf");
    let about = &page["media_info"];
    assert_eq!((&about["mime_type"], &about["file_name"]), (&json!("application/pdf"), &json!("a file")));
    for (path, bytes) in [("V1.mp4", &clip), ("D1.pdf", &paper)] {
        let request = api.http.get(format!("{}/statics/media/shop/{path}", api.base)).bearer_auth("owner");
        assert_eq!(&request.send().await.unwrap().bytes().await.unwrap()[..], &bytes[..], "{path}");
    }
}

/// WhatsApp's servers for files are sometimes away. The message waits and goes out once, under the id it had.
#[tokio::test]
async fn a_file_that_could_not_be_uploaded_is_tried_again() {
    let mut api = Api::linked().await;
    api.whatsapp.upload_fails.store(2, Ordering::Relaxed);
    let start = Instant::now();
    let body = json!({ "to": FRIEND, "file": base64(&sample("photo.jpg")), "wait_seconds": 25 });
    let answer = api.call("messages.send_image", body).await;
    assert!(["accepted", "delivered", "read"].contains(&answer["state"].as_str().unwrap()), "{answer}");
    assert!(start.elapsed() > Duration::from_secs(2), "the second try waits a little");
    let sent = api.whatsapp.sent.lock();
    assert_eq!(sent.iter().map(|m| json!(m.id)).collect::<Vec<_>>(), [answer["id"].clone()]);
}

#[tokio::test]
async fn stopping_during_an_upload_does_not_send_on_the_closed_connection() {
    let mut api = Api::linked().await;
    api.call("devices.stop", json!({})).await;
    api.whatsapp.upload_ms.store(800, Ordering::Relaxed);
    let body = json!({ "to": FRIEND, "file": base64(&sample("photo.jpg")) });
    let photo = api.call("messages.send_image", body).await;
    let next = api.call("messages.send_text", json!({ "to": FRIEND, "text": "Another size" })).await;
    let later = next["id"].as_str().unwrap();
    api.call("devices.start", json!({})).await;
    let id = photo["id"].as_str().unwrap();
    for _ in 0..500 {
        if api.core.message("shop", id).await.unwrap().state == "sending" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(api.core.message("shop", id).await.unwrap().state, "sending");
    assert_eq!(api.core.message("shop", later).await.unwrap().state, "queued");
    let cancelled = api.call("messages.cancel", json!({ "id": later })).await;
    assert_eq!(cancelled["error_code"], "CANCELLED");
    api.call("devices.stop", json!({})).await;
    tokio::time::sleep(Duration::from_millis(1000)).await;
    assert!(api.whatsapp.seen.lock().is_empty());
    api.whatsapp.upload_ms.store(0, Ordering::Relaxed);
    api.call("devices.start", json!({})).await;
    let after = api.core.settle("shop", id, Duration::from_secs(5)).await.unwrap();
    assert!(matches!(after.state, "accepted" | "delivered" | "read"), "{after:?}");
    assert!(!api.whatsapp.seen.lock().contains_key(later));
    assert_eq!(api.whatsapp.seen.lock()[id], 1);
}

#[tokio::test]
async fn a_retry_keeps_later_messages_in_order_and_counts_one_new_chat() {
    let mut api = Api::set(Default::default(), |s| s.new_chats_per_minute = 1).await.link().await;
    api.call("devices.stop", json!({})).await;
    api.whatsapp.upload_fails.store(1, Ordering::Relaxed);
    let photo = api.call("messages.send_image", json!({ "to": FRIEND, "file": base64(&sample("photo.jpg")) })).await;
    let text = api.call("messages.send_text", json!({ "to": FRIEND, "text": "This size" })).await;
    api.call("devices.start", json!({})).await;
    let id = text["id"].as_str().unwrap();
    let after = api.core.settle("shop", id, Duration::from_secs(8)).await.unwrap();
    assert!(matches!(after.state, "accepted" | "delivered" | "read"), "{after:?}");
    let order: Vec<_> = api.whatsapp.sent.lock().iter().map(|m| json!(m.id)).collect();
    assert_eq!(order, [photo["id"].clone(), text["id"].clone()]);
}

#[tokio::test]
async fn a_file_in_the_wrong_field_is_not_sent_back_in_the_error() {
    let api = Api::linked().await;
    let request = api.http.post(format!("{}/v1/devices/shop/messages/image", api.base)).bearer_auth("owner");
    let answer = request.json(&json!({ "to": FRIEND, "file": "A".repeat(1_000_000) })).send().await.unwrap();
    assert_eq!(answer.status(), 400);
    let said = answer.text().await.unwrap();
    assert!(said.contains("file: invalid type") && said.len() < 500, "{} bytes: {:.200}", said.len(), said);
}

#[tokio::test]
async fn large_files_arrive_as_they_are() {
    let api = Api::linked().await;
    let url = format!("{}/v1/media", api.base);
    for megabytes in [9, 100] {
        // Different in every block, so that a lost or doubled piece changes the hash.
        let bytes: Vec<u8> = (0..megabytes * 1024 * 128_u64).flat_map(u64::to_le_bytes).collect();
        let hash = hex::encode(Sha256::digest(&bytes));
        let form = Form::new().part("file", Part::bytes(bytes).file_name("backup.bin"));
        let answer = api.http.post(&url).bearer_auth("owner").multipart(form).send().await.unwrap();
        assert_eq!(answer.status(), 201);
        let stored: Value = answer.json().await.unwrap();
        assert_eq!(stored["size"], megabytes * 1024 * 1024);
        let request = api.http.get(format!("{url}/{}", stored["id"].as_str().unwrap())).bearer_auth("owner");
        let back = request.send().await.unwrap().bytes().await.unwrap();
        assert_eq!(hex::encode(Sha256::digest(&back)), hash, "{megabytes} MB");
    }
    let body = json!({ "file": { "base64": "A".repeat(65 * 1024 * 1024) } });
    let (status, refused) = api.ask("owner", "POST", "/v1/media", body).await;
    assert_eq!((status, &refused["error"]["code"]), (413, &json!("BODY_TOO_LARGE")), "{refused}");
    assert_eq!(half_done(api.folder()), Vec::<String>::new());
}

#[tokio::test]
async fn a_sharp_photo_is_sent_as_it_is() {
    let mut api = Api::linked().await;
    let path = api.folder().join("large.jpg");
    let make = ["-v", "error", "-f", "lavfi", "-i", "testsrc=size=4000x3000", "-frames:v", "1", "-q:v", "2"];
    assert!(Command::new("ffmpeg").args(make).arg(&path).status().unwrap().success());
    let photo = std::fs::read(&path).unwrap();
    let body = json!({ "to": FRIEND, "file": base64(&photo), "wait_seconds": 20 });
    let id = api.call("messages.send_image", body).await["id"].clone();
    let sent = api.whatsapp.sent.lock().iter().find(|m| id == m.id.as_str()).unwrap().content.clone();
    let file: &Media = sent.file().unwrap();
    assert!(std::fs::read(file.file.as_ref().unwrap()).unwrap() == photo, "not one byte is different");
    let facts = file.facts.as_ref().unwrap();
    assert_eq!((facts.width, facts.height), (Some(4000), Some(3000)));
}

#[tokio::test]
async fn half_a_video_is_refused_and_leaves_nothing_behind() {
    let api = Api::linked().await;
    let mut clip = sample("clip.mp4");
    clip.truncate(clip.len() / 2);
    for kind in ["video", "video_note", "gif"] {
        let path = format!("/v1/devices/shop/messages/{}", kind.replace('_', "-"));
        let (status, refused) = api.ask("owner", "POST", &path, json!({ "to": FRIEND, "file": base64(&clip) })).await;
        assert_eq!((status, &refused["error"]["code"]), (422, &json!("MEDIA_BROKEN")), "{kind}: {refused}");
    }
    assert_eq!(half_done(api.folder()), Vec::<String>::new());
    assert!(api.whatsapp.sent.lock().is_empty());
}

#[tokio::test]
async fn a_status_can_be_a_video_a_voice_or_a_picture_from_the_web() {
    let mut api = Api::linked().await;
    let photo = axum::body::Bytes::from(sample("photo.jpg"));
    let web = axum::Router::new().route("/menu.jpg", get(move || async move { photo }));
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let picture = json!({ "url": format!("http://{}/menu.jpg", socket.local_addr().unwrap()) });
    tokio::spawn(async { axum::serve(socket, web).await });
    for (kind, file) in
        [("video", base64(&sample("clip.mp4"))), ("voice", base64(&sample("song.mp3"))), ("image", picture)]
    {
        let body = json!({ "file": file, "audience": [FRIEND], "wait_seconds": 20 });
        let answer = api.call(&format!("status.post_{kind}"), body).await;
        assert!(["accepted", "delivered", "read"].contains(&answer["state"].as_str().unwrap()), "{kind}: {answer}");
    }
    let sent = api.whatsapp.sent.lock();
    let kinds: Vec<&str> = sent.iter().map(|m| m.content.kind()).collect();
    assert_eq!(kinds, ["video", "voice", "image"]);
    assert!(sent.iter().all(|m| m.chat == "status@broadcast" && m.content.file().unwrap().file.is_some()));
}
