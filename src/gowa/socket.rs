//! `/ws`: the events of one device, live, in the frames of GOWA. The body is the one of its webhooks.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::ws::{Message, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::core::{ApiError, Core};
use crate::events::{Event, Filter};
use crate::ops::{Caller, Scope};

#[derive(Deserialize)]
pub struct Wish {
    device_id: Option<String>,
    /// Comma separated, `*` for all. Without it only questions are answered.
    #[serde(default)]
    events: String,
}

async fn frame(core: &Core, event: Event) -> Option<Message> {
    // The others are told live only, and GOWA has no such webhook.
    event.id?;
    let mut body = json!({
        "event": event.event, "device_id": event.device, "timestamp": crate::webhook::rfc3339(event.at),
        "payload": event.data,
    });
    if let Some(jid) = core.device(&event.device).await.ok().and_then(|device| device.jid) {
        body["device_jid"] = jid.into();
    }
    let text = json!({ "code": "WEBHOOK_EVENT", "message": event.event, "result": body });
    Some(Message::text(text.to_string()))
}

async fn devices(core: &Core, device: &str) -> Option<Message> {
    let found = core.device(device).await.ok()?;
    let jid = found.jid.unwrap_or_default();
    let name = found.name.filter(|n| !n.is_empty()).or_else(|| jid.split('@').next().map(str::to_owned));
    let all = json!([{ "name": name, "device": device, "jid": jid }]);
    let text = json!({ "code": "LIST_DEVICES", "message": "Device found", "result": all });
    Some(Message::text(text.to_string()))
}

pub async fn open(
    State(core): State<Arc<Core>>,
    Extension(caller): Extension<Caller>,
    Query(wish): Query<Wish>,
    socket: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Response {
    let refused = |e: ApiError| {
        let status = StatusCode::from_u16(e.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (status, Json(json!({ "code": e.code, "message": e.message }))).into_response()
    };
    let Ok(socket) = socket else {
        return refused(ApiError::new(426, "UPGRADE_REQUIRED", "Open this address as a WebSocket."));
    };
    let device = wish.device_id.as_deref().filter(|d| !d.is_empty());
    let device = match caller.may(Scope::Read).and_then(|()| core.device_for(&caller, device)) {
        Ok(device) => device,
        Err(e) => return refused(e),
    };
    let names = wish.events.to_lowercase();
    // No name at all means every event to our own filter, and none to GOWA.
    let quiet = names.split(',').all(|name| name.trim().is_empty());
    let events = core.events(caller, Filter::of(Some(&names), Some(device.clone())), None);
    socket.protocols(crate::http::PROTOCOLS).on_upgrade(async move |socket| {
        let (mut to, mut from) = socket.split();
        let mut events = std::pin::pin!(events);
        let mut beat = tokio::time::interval(Duration::from_secs(25));
        loop {
            let message = tokio::select! {
                event = events.next() => match event {
                    Some(event) if !quiet => match frame(&core, event).await {
                        Some(message) => message,
                        None => continue,
                    },
                    Some(_) => continue,
                    None => {
                        let _ = to.send(crate::talk::key_over()).await;
                        return;
                    }
                },
                _ = beat.tick() => Message::Ping(Vec::new().into()),
                read = from.next() => match read {
                    Some(Ok(Message::Text(text))) => {
                        let Ok(asked) = serde_json::from_str::<Value>(&text) else { return };
                        if asked["code"] != "FETCH_DEVICES" {
                            continue;
                        }
                        match devices(&core, &device).await {
                            Some(message) => message,
                            None => return,
                        }
                    }
                    Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                    Some(Ok(_)) => continue,
                },
            };
            if to.send(message).await.is_err() {
                return;
            }
        }
    })
}
