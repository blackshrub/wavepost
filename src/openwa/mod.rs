//! OpenWA's REST contract behind `/openwa`, so its clients can switch by changing the address. WAHA has the same paths
//! with other answers, and serves them without that prefix. Every path here is a translation around the operations in
//! `ops`, which also check what the API key may do.

mod chats;
pub mod event;
mod groups;
mod message;
mod send;
pub(crate) mod session;

use std::sync::Arc;

use axum::extract::{RawPathParams, Request};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, on};
use axum::{Extension, Json, Router};
use futures_util::future::BoxFuture;
use serde_json::{Value, json};

use crate::core::{ApiError, Core};
use crate::gowa::{Ask, ask, word, wrong};
use crate::ops::{Caller, Registry};

/// The version whose contract this is.
const VERSION: &str = "0.42.0";
const PREFIX: &str = "/openwa";

type Answer = Result<Value, ApiError>;

struct Route {
    verb: MethodFilter,
    path: &'static str,
    status: u16,
    run: fn(Ask) -> BoxFuture<'static, Answer>,
}

/// `Verb "/path" status function;` for every path.
macro_rules! routes {
    ($( $verb:ident $path:literal $status:literal $run:path; )*) => {
        vec![ $( Route { verb: MethodFilter::$verb, path: $path, status: $status, run: |ask| Box::pin($run(ask)) } ),* ]
    };
}

fn all() -> Vec<Route> {
    routes! {
        GET "/api/health" 200 session::health;
        GET "/api/sessions" 200 session::list;
        POST "/api/sessions" 201 session::create;
        GET "/api/sessions/{sessionId}" 200 session::get;
        DELETE "/api/sessions/{sessionId}" 204 session::delete;
        POST "/api/sessions/{sessionId}/start" 200 session::start;
        POST "/api/sessions/{sessionId}/stop" 200 session::stop;
        POST "/api/sessions/{sessionId}/logout" 200 session::logout;
        GET "/api/sessions/{sessionId}/qr" 200 session::qr;
        POST "/api/sessions/{sessionId}/pairing-code" 201 session::code;
        POST "/api/sessions/{sessionId}/webhooks" 201 session::add_webhook;
        GET "/api/sessions/{sessionId}/webhooks" 200 session::webhooks;
        GET "/api/sessions/{sessionId}/webhooks/{id}" 200 session::webhook;
        PUT "/api/sessions/{sessionId}/webhooks/{id}" 200 session::change_webhook;
        DELETE "/api/sessions/{sessionId}/webhooks/{id}" 204 session::remove_webhook;
        POST "/api/sessions/{sessionId}/webhooks/{id}/test" 200 session::test_webhook;
        POST "/api/sessions/{sessionId}/messages/send-text" 201 send::text;
        POST "/api/sessions/{sessionId}/messages/send-image" 201 send::image;
        POST "/api/sessions/{sessionId}/messages/send-video" 201 send::video;
        POST "/api/sessions/{sessionId}/messages/send-audio" 201 send::audio;
        POST "/api/sessions/{sessionId}/messages/send-document" 201 send::document;
        POST "/api/sessions/{sessionId}/messages/send-sticker" 201 send::sticker;
        POST "/api/sessions/{sessionId}/messages/send-location" 201 send::location;
        POST "/api/sessions/{sessionId}/messages/send-contact" 201 send::contact;
        POST "/api/sessions/{sessionId}/messages/send-poll" 201 send::poll;
        POST "/api/sessions/{sessionId}/messages/reply" 201 send::reply;
        POST "/api/sessions/{sessionId}/messages/forward" 201 send::forward;
        POST "/api/sessions/{sessionId}/messages/react" 200 send::react;
        POST "/api/sessions/{sessionId}/messages/delete" 200 send::delete;
        POST "/api/sessions/{sessionId}/messages/edit" 200 send::edit;
        GET "/api/sessions/{sessionId}/messages" 200 chats::messages;
        GET "/api/sessions/{sessionId}/messages/{chatId}/history" 200 chats::history;
        GET "/api/sessions/{sessionId}/chats" 200 chats::list;
        POST "/api/sessions/{sessionId}/chats/read" 200 chats::read;
        POST "/api/sessions/{sessionId}/chats/typing" 200 chats::typing;
        GET "/api/sessions/{sessionId}/contacts" 200 chats::contacts;
        GET "/api/sessions/{sessionId}/contacts/check/{number}" 200 chats::check;
        GET "/api/sessions/{sessionId}/contacts/{contactId}/profile-picture" 200 chats::picture;
        GET "/api/sessions/{sessionId}/groups" 200 groups::list;
        POST "/api/sessions/{sessionId}/groups" 201 groups::create;
        GET "/api/sessions/{sessionId}/groups/{groupId}" 200 groups::get;
        POST "/api/sessions/{sessionId}/groups/{groupId}/participants" 200 groups::add;
        DELETE "/api/sessions/{sessionId}/groups/{groupId}/participants" 200 groups::remove;
        POST "/api/sessions/{sessionId}/groups/{groupId}/participants/promote" 200 groups::promote;
        POST "/api/sessions/{sessionId}/groups/{groupId}/participants/demote" 200 groups::demote;
    }
}

/// OpenWA answers after WhatsApp did, so nothing waits here for a connection that is away.
async fn ready(ask: &Ask) -> Result<String, ApiError> {
    let device = ask.device()?;
    if ask.core.is_online(&device) {
        return Ok(device);
    }
    let runs = session::runs(&ask.core, &ask.core.device(&device).await?);
    Err(if !runs {
        ApiError::new(400, "SESSION_NOT_STARTED", "is not active. Start the session first.")
    } else {
        ApiError::new(409, "SESSION_NOT_READY", "Session is not connected. The WhatsApp client is not ready.")
    })
}

fn plain(status: u16, message: &str) -> Response {
    let status = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let name = status.canonical_reason().unwrap_or("Error");
    (status, Json(json!({ "message": message, "error": name, "statusCode": status.as_u16() }))).into_response()
}

/// Our errors with the numbers and words its clients look at.
fn refused(e: &ApiError, id: &str) -> Response {
    match e.code {
        "DEVICE_NOT_FOUND" => plain(404, &format!("Session with id '{id}' not found")),
        "DEVICE_ALREADY_EXISTS" => plain(409, &e.message),
        "SESSION_NOT_STARTED" => plain(400, &format!("Session '{id}' {}", e.message)),
        "WEBHOOK_NOT_FOUND" => plain(404, &e.message),
        _ => plain(e.status, &e.message),
    }
}

/// The answer to a client of OpenWA whose key is missing or wrong.
pub fn unauthorized(path: &str, headers: &HeaderMap) -> Option<Response> {
    let sent = headers.contains_key("x-api-key") || headers.contains_key("authorization");
    path.starts_with("/openwa/").then(|| plain(401, if sent { "Invalid API key" } else { "API key is required" }))
}

/// Expects a `Caller` in the request, put there by the access check.
pub fn router(registry: Arc<Registry>, core: Arc<Core>) -> Router {
    let mut router = Router::new();
    for Route { verb, path, status, run } in all() {
        let (registry, core) = (registry.clone(), core.clone());
        let answer = move |Extension(caller): Extension<Caller>, params: RawPathParams, request: Request| {
            let (registry, core) = (registry.clone(), core.clone());
            async move {
                let mut asked = match ask(core, registry, caller, params, request).await {
                    Ok(asked) => asked,
                    Err(e) => return refused(&e, ""),
                };
                let id = asked.text("sessionId").unwrap_or_default();
                asked.device = Some(session::device_of(&asked.core, &id)).filter(|d| !d.is_empty());
                match run(asked).await {
                    Ok(Value::Null) => StatusCode::from_u16(status).unwrap_or_default().into_response(),
                    Ok(answer) => (StatusCode::from_u16(status).unwrap_or_default(), Json(answer)).into_response(),
                    Err(e) => refused(&e, &id),
                }
            }
        };
        router = router.route(&format!("{PREFIX}{path}"), on(verb, answer));
    }
    router.layer(axum::extract::DefaultBodyLimit::disable())
}
