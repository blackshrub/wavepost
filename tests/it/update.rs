//! A newer version is told to whoever runs the server, and nobody is asked when that is turned off.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use parking_lot::Mutex;
use serde_json::{Value, json};
use wavepost::engine::fake::Fake;

use crate::common::Api;

/// The page of the newest release. It leads to where a test says.
#[derive(Clone, Default)]
struct Releases {
    leads: Arc<Mutex<Option<String>>>,
    asked: Arc<AtomicUsize>,
}

async fn latest(State(r): State<Releases>, headers: axum::http::HeaderMap, uri: axum::http::Uri) -> Response {
    // Other programs on a machine knock on every open port. A question of WavePost without its name would find no release.
    if headers.get("user-agent").is_none_or(|name| name != "WavePost") {
        return StatusCode::NOT_FOUND.into_response();
    }
    r.asked.fetch_add(1, Ordering::Relaxed);
    let mut told: Vec<&str> = headers.keys().map(|k| k.as_str()).collect();
    told.sort_unstable();
    assert_eq!(told, ["accept", "host", "user-agent"], "nothing about this server goes out");
    assert_eq!(uri.query(), None);
    match r.leads.lock().clone() {
        Some(to) => Redirect::to(&to).into_response(),
        None => StatusCode::BAD_GATEWAY.into_response(),
    }
}

#[tokio::test]
async fn a_newer_version_is_told_and_an_older_one_is_not() {
    let releases = Releases::default();
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let site = format!("http://{}", socket.local_addr().unwrap());
    let app = axum::Router::new().fallback(latest).with_state(releases.clone());
    tokio::spawn(async { axum::serve(socket, app).await });
    let mut api =
        Api::set(Arc::new(Fake::default()), |s| s.releases = Some(format!("{site}/one/releases/latest"))).await;

    // Nobody answered yet, and an answer without a release says nothing.
    api.core.look_for_update().await;
    let info = api.call("server.info", json!({})).await;
    assert_eq!((&info["update"], &info["update_checked_at"]), (&Value::Null, &Value::Null), "{info}");

    // Older, the same, no version, and a page of somebody else.
    for (leads, answered) in [
        ("/one/releases/tag/v0.9.0", true),
        (concat!("/one/releases/tag/v", env!("CARGO_PKG_VERSION")), true),
        ("/one/releases/tag/nightly", true),
        ("https://example.com/one/releases/tag/v99.0.0", true),
    ] {
        *releases.leads.lock() = Some(leads.into());
        api.core.look_for_update().await;
        let info = api.call("server.info", json!({})).await;
        assert_eq!((&info["update"], info["update_checked_at"].is_i64()), (&Value::Null, answered), "{leads}: {info}");
    }

    let page = format!("{site}/one/releases/tag/v99.1.0");
    *releases.leads.lock() = Some(page.clone());
    api.core.look_for_update().await;
    let told = json!({ "version": "99.1.0", "page": page });
    assert_eq!(api.call("server.info", json!({})).await["update"], told);
    // The dashboard says it to whoever can update, and not to somebody who only reads chats.
    let key = api.call("keys.create", json!({ "name": "reader", "permissions": ["read"] })).await["secret"].clone();
    let open = async |key: &str| {
        let answer =
            api.http.post(format!("{}/v1/session", api.base)).header("x-wavepost", "1").json(&json!({ "key": key }));
        answer.send().await.unwrap().json::<Value>().await.unwrap()
    };
    assert_eq!(open("owner").await["update"], told);
    let reader = open(key.as_str().unwrap()).await;
    assert_eq!((&reader["name"], &reader["update"]), (&json!("reader"), &Value::Null));

    // What is known stays when the next look fails.
    *releases.leads.lock() = None;
    api.core.look_for_update().await;
    assert_eq!(api.call("server.info", json!({})).await["update"], told);
    assert_eq!(releases.asked.load(Ordering::Relaxed), 7);

    // Turned off, nobody is asked.
    let mut quiet = Api::start().await;
    quiet.core.look_for_update().await;
    let info = quiet.call("server.info", json!({})).await;
    assert_eq!((&info["update"], &info["update_checked_at"]), (&Value::Null, &Value::Null), "{info}");
    assert_eq!(releases.asked.load(Ordering::Relaxed), 7);
}
