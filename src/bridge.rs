//! A plain line for agents that speak the WhatsApp bridge of PicoClaw: one JSON object for each message, both ways.
//!
//! In: `{"type":"message","from":"628…@s.whatsapp.net","chat":"628…@s.whatsapp.net","content":"hi","id":"3EB0…","from_name":"Budi"}`
//! Out: `{"type":"message","to":"628…@s.whatsapp.net","content":"hello"}`

use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::{Extensions, HeaderMap, header};
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::content::{Content, Extras};
use crate::core::{ApiError, Core};
use crate::events::Filter;
use crate::ops::{Caller, Scope};
use crate::outbox::NewMessage;

#[derive(Deserialize)]
pub struct Ask {
    /// The API key, for programs that cannot send a header.
    token: Option<String>,
    /// Also what is written on the phone of this number.
    #[serde(default)]
    own: bool,
    /// Only messages that begin so, such as `@bot`.
    starts_with: Option<String>,
}

pub async fn open(
    State(core): State<Arc<Core>>,
    Path(device): Path<String>,
    Query(ask): Query<Ask>,
    extensions: Extensions,
    mut headers: HeaderMap,
    socket: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    if let Some(token) = &ask.token
        && !headers.contains_key(header::AUTHORIZATION)
        && let Ok(value) = format!("Bearer {token}").parse()
    {
        headers.insert(header::AUTHORIZATION, value);
    }
    let from = crate::access::from(&extensions, &headers);
    let caller = core.access.known(&headers, from).map_err(|wait| wait.error())?;
    let caller = caller.ok_or_else(|| core.access.refusal(&headers))?;
    caller.may(Scope::Read)?;
    caller.may(Scope::Send)?;
    caller.may_use(&device)?;
    core.line(&device)?;
    let events = core.events(caller.clone(), Filter::of(Some("message"), Some(device.clone())), None);
    Ok(socket.on_upgrade(async move |socket| {
        let (mut to, mut from) = socket.split();
        let mut events = std::pin::pin!(events);
        let mut beat = tokio::time::interval(Duration::from_secs(25));
        loop {
            let frame = tokio::select! {
                event = events.next() => match event {
                    Some(event) => match told(&event.data, &ask) {
                        Some(frame) => Message::text(frame.to_string()),
                        None => continue,
                    },
                    None => {
                        let _ = to.send(crate::talk::key_over()).await;
                        return;
                    }
                },
                _ = beat.tick() => Message::Ping(Vec::new().into()),
                read = from.next() => match read {
                    Some(Ok(Message::Text(text))) => match deliver(&core, &caller, &device, &text).await {
                        Some(refusal) => Message::text(refusal.to_string()),
                        None => continue,
                    },
                    Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                    Some(Ok(_)) => continue,
                },
            };
            if to.send(frame).await.is_err() {
                return;
            }
        }
    }))
}

/// A message as the agent reads it. Nothing for one without words.
fn told(data: &Value, ask: &Ask) -> Option<Value> {
    let own = data["is_from_me"].as_bool().unwrap_or_default();
    let words = data["body"].as_str().filter(|b| !b.trim().is_empty())?;
    if (own && !ask.own) || ask.starts_with.as_deref().is_some_and(|start| !words.trim_start().starts_with(start)) {
        return None;
    }
    Some(json!({
        "type": "message", "from": if own { &data["chat_id"] } else { &data["from"] }, "chat": data["chat_id"],
        "content": words, "id": data["id"], "from_name": data["from_name"],
    }))
}

/// Sends what the agent wrote. The answer is what went wrong.
async fn deliver(core: &Core, caller: &Caller, device: &str, text: &str) -> Option<Value> {
    let said: Value = serde_json::from_str(text).ok()?;
    if said["type"] != "message" {
        return None;
    }
    let wrong = |why: &str| Some(json!({ "type": "error", "to": said["to"], "error": why }));
    let (Some(to), Some(words)) = (said["to"].as_str(), said["content"].as_str().filter(|w| !w.is_empty())) else {
        return wrong("A message needs \"to\" and \"content\".");
    };
    let message = NewMessage {
        id: None,
        device: device.to_owned(),
        chat: to.to_owned(),
        content: Content::Text { text: words.to_owned(), link_preview: true },
        extras: Extras::default(),
        reply_to: None,
        idempotency_key: None,
        send_at: None,
        metadata: None,
    };
    match core.send_by(caller.bound.clone(), message).await {
        Ok(_) => None,
        Err(e) => wrong(&e.message),
    }
}
