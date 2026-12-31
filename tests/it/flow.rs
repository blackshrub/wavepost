//! The promises in PRODUCT.md, checked against the fake engine.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::body::Bytes;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use parking_lot::Mutex;
use serde_json::{Value, json};
use tempfile::TempDir;
use wavepost::content::Content;
use wavepost::core::{Core, NewDevice, NewMessage, Settings};
use wavepost::engine::fake::Fake;
use wavepost::http::router;
use wavepost::store::Store;

fn settings() -> Settings {
    Settings {
        webhook_secret: "test-secret".into(),
        new_chats_per_minute: 100,
        answer_within: 30,
        ..Default::default()
    }
}

async fn open(dir: &TempDir, engine: Arc<Fake>, settings: Settings) -> Arc<Core> {
    Core::start(Store::open(&dir.path().join("t.db")).unwrap(), engine, settings).await.unwrap()
}

async fn linked(core: &Arc<Core>) {
    core.add_device(NewDevice { id: Some("shop".into()), ..Default::default() }).await.unwrap();
    core.login("shop").await.unwrap();
    until(|| async { core.is_online("shop") }).await;
}

/// One life of a gateway, in a runtime of its own. Its end stops all of its work in the middle, as when a process is killed.
/// Without this the old one goes on beside the next one, since its pretend WhatsApp still holds it. What its store was asked to
/// write is written before the next one starts.
async fn life<T: Send + 'static>(work: impl Future<Output = (Arc<Core>, T)> + Send + 'static) -> T {
    let own = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    let (core, told) = own.spawn(work).await.unwrap();
    tokio::task::spawn_blocking(move || own.shutdown_timeout(Duration::from_secs(20))).await.unwrap();
    core.store.write(|_| Ok(())).await.unwrap();
    told
}

async fn until<F: Future<Output = bool>>(check: impl Fn() -> F) {
    for _ in 0..3000 {
        if check().await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("it did not happen within 30 seconds");
}

fn to(chat: &str, text: &str) -> NewMessage {
    NewMessage {
        id: None,
        device: "shop".into(),
        chat: chat.into(),
        content: Content::Text { text: text.into(), link_preview: false },
        extras: Default::default(),
        reply_to: None,
        idempotency_key: None,
        send_at: None,
        metadata: None,
    }
}

async fn state(core: &Core, id: &str) -> &'static str {
    core.message("shop", id).await.unwrap().state
}

#[tokio::test]
async fn two_simultaneous_requests_cannot_assign_one_message_id_to_different_chats() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(&dir, Arc::default(), settings()).await;
    linked(&core).await;
    for key in [None, Some("order")] {
        let id = wavepost::outbox::new_message_id();
        let make = |chat| NewMessage {
            id: Some(id.clone()),
            idempotency_key: key.map(str::to_owned),
            ..to(chat, "Order confirmation")
        };
        let store = core.store.clone();
        let (writing, blocked) = tokio::sync::oneshot::channel();
        let (resume, wait) = std::sync::mpsc::channel();
        let writer = tokio::spawn(async move {
            store
                .write(move |_| {
                    writing.send(()).unwrap();
                    wait.recv_timeout(Duration::from_secs(5)).unwrap();
                    Ok(())
                })
                .await
                .unwrap();
        });
        blocked.await.unwrap();
        let mut first = std::pin::pin!(core.send(make("6281200000001")));
        let mut other = std::pin::pin!(core.send(make("6281200000002")));
        assert!(futures_util::poll!(&mut first).is_pending());
        assert!(futures_util::poll!(&mut other).is_pending());
        resume.send(()).unwrap();
        writer.await.unwrap();
        let result = tokio::join!(first, other);
        let error = match result {
            (Ok(message), Err(error)) | (Err(error), Ok(message)) if message.id == id => error,
            _ => panic!("only one request should have won"),
        };
        assert_eq!(error.status, 409);
        assert_eq!(error.code, if key.is_some() { "IDEMPOTENCY_KEY_REUSED" } else { "ID_TAKEN" });
    }
}

#[tokio::test]
async fn a_message_is_followed_until_it_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(&dir, Arc::default(), settings()).await;
    linked(&core).await;
    let m = core.send(to("6281200000001", "hello")).await.unwrap();
    assert_eq!(m.state, "queued");
    until(|| async { state(&core, &m.id).await == "read" }).await;
}

#[tokio::test]
async fn a_crash_before_the_answer_loses_nothing_and_repeats_the_same_id() {
    let dir = Arc::new(tempfile::tempdir().unwrap());
    let before = Arc::new(Fake::default());
    before.lose_answers.store(true, Ordering::Relaxed);
    let (place, engine) = (dir.clone(), before.clone());
    let ids = life(async move {
        // Even without an answer, fifty first attempts count as fifty new chats.
        let core = open(&place, engine.clone(), Settings { new_chats_per_day: Some(50), ..settings() }).await;
        linked(&core).await;
        let mut ids = Vec::new();
        for n in 0..50 {
            ids.push(core.send(to(&format!("62812000{n:05}"), "hello")).await.unwrap().id);
        }
        until(|| async { engine.seen.lock().len() == 50 }).await;
        assert_eq!(state(&core, &ids[0]).await, "sending", "no answer means it is not called accepted");
        (core, ids)
    })
    .await;

    let after = Arc::new(Fake::remembering(&before));
    let core = open(&dir, after, settings()).await;
    for id in &ids {
        until(|| async { matches!(state(&core, id).await, "accepted" | "delivered" | "read") }).await;
    }
    let seen = before.seen.lock().clone();
    assert_eq!(seen.len(), 50, "a retry must reuse the message id");
    assert!(seen.values().all(|n| *n == 2));
}

#[tokio::test]
async fn an_unanswered_first_message_counts_towards_the_daily_limit() {
    let dir = tempfile::tempdir().unwrap();
    let engine = Arc::new(Fake::default());
    engine.lose_answers.store(true, Ordering::Relaxed);
    let core = open(&dir, engine.clone(), Settings { new_chats_per_day: Some(1), ..settings() }).await;
    linked(&core).await;
    let first = core.send(to("6281200000001", "first")).await.unwrap();
    until(|| async { engine.seen.lock().contains_key(&first.id) }).await;
    let next = core.send(to("6281200000002", "next")).await.unwrap();
    until(|| async { core.message("shop", &next.id).await.unwrap().error_code.is_some() }).await;
    let waiting = core.message("shop", &next.id).await.unwrap();
    assert_eq!((waiting.state, waiting.error_code.as_deref()), ("queued", Some("NEW_CHATS_TODAY")));
    assert!(!engine.seen.lock().contains_key(&next.id));
}

#[tokio::test]
async fn twenty_crashes_in_a_row_lose_nothing() {
    let dir = Arc::new(tempfile::tempdir().unwrap());
    let first = Arc::new(Fake::default());
    first.lose_answers.store(true, Ordering::Relaxed);
    let (place, engine) = (dir.clone(), first.clone());
    let ids = life(async move {
        let core = open(&place, engine.clone(), settings()).await;
        linked(&core).await;
        let mut ids = Vec::new();
        for n in 0..20 {
            ids.push(core.send(to(&format!("62812000{n:05}"), "hello")).await.unwrap().id);
        }
        until(|| async { engine.seen.lock().len() == 20 }).await;
        (core, ids)
    })
    .await;
    for time in 2..=20 {
        let next = Arc::new(Fake::remembering(&first));
        next.lose_answers.store(true, Ordering::Relaxed);
        let place = dir.clone();
        life(async move {
            let core = open(&place, next.clone(), settings()).await;
            until(|| async { next.seen.lock().values().all(|n| *n >= time) }).await;
            (core, ())
        })
        .await;
    }
    let core = open(&dir, Arc::new(Fake::remembering(&first)), settings()).await;
    for id in &ids {
        until(|| async { matches!(state(&core, id).await, "accepted" | "delivered" | "read") }).await;
    }
    assert_eq!(first.seen.lock().len(), 20, "every try reuses the message id");
}

#[tokio::test]
async fn a_refused_version_is_renewed_and_the_device_comes_back_by_itself() {
    let dir = tempfile::tempdir().unwrap();
    let engine = Arc::new(Fake::default());
    engine.outdated.store(true, Ordering::Relaxed);
    let core = open(&dir, engine, settings()).await;
    linked(&core).await;
}

#[tokio::test]
async fn a_restricted_number_stops_new_chats_but_keeps_old_ones() {
    let dir = tempfile::tempdir().unwrap();
    let engine = Arc::new(Fake::default());
    let core = open(&dir, engine.clone(), settings()).await;
    linked(&core).await;
    let wait = Duration::from_secs(5);
    let known = core.send(to("6281200000001", "one")).await.unwrap();
    core.settle("shop", &known.id, wait).await.unwrap();

    let refused = core.send(to("6281200000463", "hello")).await.unwrap();
    let refused = core.settle("shop", &refused.id, wait).await.unwrap();
    assert_eq!(refused.error_code.as_deref(), Some("WA_REACHOUT_TIMELOCK"));
    until(|| async { core.device("shop").await.unwrap().restricted_until.is_some() }).await;

    let fresh = core.send(to("6281200000002", "hello")).await.unwrap();
    assert_eq!(core.settle("shop", &fresh.id, wait).await.unwrap().state, "failed");
    assert!(!engine.seen.lock().contains_key(&fresh.id), "it must not reach WhatsApp");
    let old = core.send(to("6281200000001", "two")).await.unwrap();
    assert_ne!(core.settle("shop", &old.id, wait).await.unwrap().state, "failed");
}

#[tokio::test]
async fn new_chats_go_out_slowly_unless_the_limit_is_zero() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(&dir, Arc::new(Fake::default()), settings()).await;
    linked(&core).await;
    let own = core.device_settings("shop").unwrap();
    let limit = |minute, day| wavepost::rules::DeviceSettings {
        new_chats_per_minute: Some(minute),
        new_chats_per_day: Some(day),
        ..own.clone()
    };
    core.set_device_settings("shop", limit(2, 0)).await.unwrap();
    let mut sent = Vec::new();
    for n in 1..=3 {
        sent.push(core.send(to(&format!("628120000010{n}"), "hello")).await.unwrap().id);
        if n < 3 {
            core.settle("shop", &sent[n - 1], Duration::from_secs(5)).await.unwrap();
        }
    }
    until(|| async { core.message("shop", &sent[2]).await.unwrap().error_code.is_some() }).await;
    let third = core.message("shop", &sent[2]).await.unwrap();
    assert_eq!((third.state, third.error_code.as_deref()), ("queued", Some("NEW_CHATS_PACED")));
    assert_eq!(core.message("shop", &sent[1]).await.unwrap().error_code, None);

    core.set_device_settings("shop", limit(0, 0)).await.unwrap();
    let free = core.send(to("6281200000104", "hello")).await.unwrap();
    let free = core.settle("shop", &free.id, Duration::from_secs(5)).await.unwrap();
    assert!(free.state != "queued" && free.error_code.is_none(), "{free:?}");
}

#[tokio::test]
async fn webhooks_are_signed_ordered_and_repeated_with_the_same_id() {
    type Seen = Arc<Mutex<Vec<(HeaderMap, Bytes)>>>;
    let seen = Seen::default();
    let record = seen.clone();
    let app = axum::Router::new().route(
        "/hook",
        post(move |headers: HeaderMap, body: Bytes| async move {
            let mut seen = record.lock();
            seen.push((headers, body));
            if seen.len() == 1 { StatusCode::BAD_GATEWAY } else { StatusCode::OK }
        }),
    );
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/hook", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });

    let dir = tempfile::tempdir().unwrap();
    let events = Some("message.ack".into());
    let core =
        open(&dir, Arc::default(), Settings { webhook_url: Some(url), webhook_events: events, ..settings() }).await;
    linked(&core).await;
    core.send(to("6281200000001", "hello")).await.unwrap();
    until(|| async { seen.lock().len() >= 3 }).await;

    let seen = seen.lock();
    let header = |i: usize, name: &str| seen[i].0[name].to_str().unwrap().to_owned();
    let failed = header(0, "x-webhook-request-id");
    assert_eq!(header(1, "x-webhook-request-id"), failed, "the read receipt must not overtake delivery");
    assert_eq!(header(1, "x-webhook-attempt"), "2");
    assert_eq!(seen[0].1, seen[1].1);
    assert_ne!(header(2, "x-webhook-request-id"), failed);
    use hmac::{KeyInit, Mac};
    let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(b"test-secret").unwrap();
    mac.update(&seen[0].1);
    assert_eq!(header(0, "x-hub-signature-256"), format!("sha256={}", hex::encode(mac.finalize().into_bytes())));
    let body: Value = serde_json::from_slice(&seen[0].1).unwrap();
    assert_eq!((&body["event"], &body["payload"]["receipt_type"]), (&json!("message.ack"), &json!("delivered")));
}

#[tokio::test]
async fn the_http_api_is_closed_without_a_key_and_answers_like_gowa() {
    let dir = tempfile::tempdir().unwrap();
    let owner_secrets = vec!["wavepost_test".into(), "admin:secret".into()];
    let core = open(&dir, Arc::default(), Settings { owner_secrets, ..settings() }).await;
    let app = router(core.clone());
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });
    let http = reqwest::Client::new();

    assert_eq!(http.get(format!("{base}/devices")).send().await.unwrap().status(), 401);
    assert_eq!(http.get(format!("{base}/devices")).bearer_auth("wrong").send().await.unwrap().status(), 401);
    assert_eq!(
        http.get(format!("{base}/devices")).basic_auth("admin", Some("secret")).send().await.unwrap().status(),
        200
    );

    let call = |path: &str, key: &str, body: Value| {
        http.post(format!("{base}{path}"))
            .bearer_auth("wavepost_test")
            .header("Idempotency-Key", key)
            .json(&body)
            .send()
    };
    assert_eq!(call("/devices", "", json!({ "device_id": "shop" })).await.unwrap().status(), 200);
    let offline = call("/send/message", "", json!({ "phone": "6281200000001", "message": "hello" })).await.unwrap();
    assert_eq!(offline.status(), 409);
    core.login("shop").await.unwrap();
    until(|| async { core.is_online("shop") }).await;

    let body = json!({ "phone": "6281200000001", "message": "hello" });
    let first: Value = call("/send/message", "order-1", body.clone()).await.unwrap().json().await.unwrap();
    assert_eq!(first["code"], "SUCCESS");
    assert!(first["message"].as_str().unwrap().starts_with("Message sent to 6281200000001@s.whatsapp.net"), "{first}");
    let again: Value = call("/send/message", "order-1", body).await.unwrap().json().await.unwrap();
    assert_eq!(first["results"]["message_id"], again["results"]["message_id"], "one key, one message");
    let other = call("/send/message", "order-1", json!({ "phone": "6281200000001", "message": "something else" }))
        .await
        .unwrap();
    assert_eq!(other.status(), 409);
    let local = call("/v1/devices/shop/messages/text", "", json!({ "to": "0812000", "text": "hello" })).await.unwrap();
    assert_eq!(local.status(), 400);
}
