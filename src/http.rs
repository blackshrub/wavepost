//! The HTTP API: GOWA's routes for existing clients, and `/v1` for new ones.

use std::io::Write;
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::ws::{Message, WebSocketUpgrade};
use axum::extract::{DefaultBodyLimit, Extension, MatchedPath, Path, Query, Request, State};
use axum::http::{Extensions, HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{Value, json};
use tower_http::cors::{AllowHeaders, AllowMethods, AllowOrigin, CorsLayer};
use tracing::Instrument;

use crate::core::{ApiError, Core};
use crate::events::Filter;
use crate::former;
use crate::guard;
use crate::ops::{Caller, Registry, Scope};
use crate::talk::Kind;

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        // `error` is what every operation answers. The other fields are what GOWA answers, whose clients come here too.
        let error = json!({ "code": self.code, "message": self.message });
        let body = json!({
            "status": self.status, "code": self.code, "message": self.message, "results": null, "error": error,
        });
        (status, Json(body)).into_response()
    }
}

type App = State<Arc<Core>>;

pub fn router(core: Arc<Core>) -> Router {
    let base = core.settings.base_path.clone();
    let below = base.clone();
    let gateway = core.clone();
    // Before a route is looked for: an app of WuzAPI says only with its token that it means one of WuzAPI's.
    let theirs = middleware::from_fn(move |mut request: Request, next: Next| {
        crate::wuzapi::theirs(&mut request, &below);
        let active = gateway.active_request();
        async move {
            let _active = match active {
                Ok(request) => request,
                Err(e) => return e.into_response(),
            };
            next.run(request).await
        }
    });
    Router::new().fallback_service(whole(core, &base)).layer(theirs)
}

fn whole(core: Arc<Core>, base: &str) -> Router {
    let (counted, seen, prefix) = (core.clone(), core.clone(), base.to_owned());
    let all = routes(core).layer(middleware::from_fn(move |request: Request, next: Next| {
        let (core, prefix) = (seen.clone(), prefix.clone());
        async move { careful(&core, &prefix, request, next).await }
    }));
    let allowed = &counted.settings.cors;
    let all = if allowed.is_empty() { all } else { all.layer(others(allowed)) };
    let all = match crate::cluster::token() {
        Some(token) => all.merge(crate::cluster::shared::router(counted.clone(), token)),
        None => all,
    };
    // A proxy or a container asks for the state without knowing the path.
    if base.is_empty() { all } else { Router::new().route("/health", get(async || "OK")).nest(base, all) }
}

const REQUEST: HeaderName = HeaderName::from_static("x-request-id");

/// The name of a request in the log and in its answer: the one that came along, or a new one.
fn named(given: Option<&HeaderValue>) -> HeaderValue {
    let plain = |v: &&HeaderValue| v.to_str().is_ok_and(|t| (1..=128).contains(&t.len()) && !t.contains([' ', '"']));
    given.filter(plain).cloned().unwrap_or_else(|| {
        let made = uuid::Uuid::new_v4().simple().to_string();
        HeaderValue::from_str(&made).expect("letters and digits")
    })
}

/// A fault in one request is an answer to that request.
async fn careful(core: &Core, prefix: &str, request: Request, next: Next) -> Response {
    let own = request.uri().path().contains("/v1/");
    let (from, verb) = (Instant::now(), request.method().clone());
    let route = request.extensions().get::<MatchedPath>().cloned();
    let name = named(request.headers().get(&REQUEST));
    let line = tracing::error_span!("api", request = name.to_str().unwrap_or_default());
    let done = guard::task(next.run(request)).instrument(line.clone()).await;
    let mut answer = done.unwrap_or_else(|broken| {
        let error = ApiError::new(500, "FAULT", broken.to_string());
        if own { crate::ops::rest::failure(&error) } else { error.into_response() }
    });
    let route = route.as_ref().map_or("other", |r| r.as_str().strip_prefix(prefix).unwrap_or(r.as_str()));
    answer.headers_mut().insert(REQUEST, name);
    line.in_scope(|| {
        tracing::debug!(%verb, route, status = answer.status().as_u16(), ms = from.elapsed().as_millis(), "answered");
    });
    core.health.requests.count(verb.as_str(), route, answer.status().as_u16(), from.elapsed());
    answer
}

/// A browser signs with the passkey of a number only here, so integrations/passkey-helper calls from this page.
const SIGNER: &str = "https://web.whatsapp.com";
const FOR_SIGNER: [&str; 3] = ["/link/now", "/link/passkey", "/link/passkey/confirm"];

/// Pages of other hosts call with a key of their own. The cookie of the dashboard is never taken from them.
fn others(allowed: &[HeaderValue]) -> CorsLayer {
    let allowed = allowed.to_vec();
    let fits = move |origin: &HeaderValue, asked: &axum::http::request::Parts| {
        let signs = || origin == SIGNER && FOR_SIGNER.iter().any(|to| asked.uri.path().ends_with(to));
        allowed.contains(origin) || signs()
    };
    CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(fits))
        .allow_methods(AllowMethods::mirror_request())
        .allow_headers(AllowHeaders::mirror_request())
        .expose_headers([HeaderName::from_static("x-wavepost-version"), VERSION, REQUEST, header::RETRY_AFTER])
        .max_age(Duration::from_secs(3600))
}

fn routes(core: Arc<Core>) -> Router {
    let registry = Arc::new(crate::ops::all());
    let (described, base, face) = (registry.clone(), core.settings.base_path.clone(), core.settings.face.clone());
    // Half a megabyte that is a tenth of that when packed. Made at the first request, because most starts are never asked for it.
    let description = Arc::new(LazyLock::new(move || {
        let mut text = crate::ops::openapi::document(&described, &base);
        crate::web::sign(&mut text, &face);
        let text = text.to_string();
        let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
        packed
            .write_all(text.as_bytes())
            .and_then(|()| packed.finish())
            .map(|packed| (Bytes::from(text), Bytes::from(packed)))
    }));
    let (guarded, reference, site) = (core.clone(), core.clone(), core.settings.base_path.clone());
    let pages = core.clone();
    let private = Router::new()
        .route("/v1/events", get(events).layer(Extension(registry.clone())))
        .route("/v1/session", get(crate::session::look).patch(crate::session::choose).delete(crate::session::leave))
        .route("/v1/session/link", post(crate::session::invite))
        .route("/statics/media/{device}/{file}", get(message_file))
        .route("/ws", get(crate::gowa::socket::open))
        .route("/call/audio", get(gowa_sound))
        .route("/call/video", get(gowa_pictures))
        .merge(crate::oauth::private(registry.clone()))
        .with_state(core.clone())
        .nest("/v1", crate::ops::rest::router(registry.clone(), core.clone()))
        .merge(crate::mcp::router(registry.clone(), core.clone()))
        .merge(crate::gowa::router(registry.clone(), core.clone()))
        .merge(crate::evolution_api::router(registry.clone(), core.clone()))
        .merge(crate::waha::router(registry.clone(), core.clone()))
        .merge(crate::openwa::router(registry.clone(), core.clone()))
        .merge(crate::wuzapi::router(registry, core.clone()))
        .route_layer(middleware::from_fn(move |mut request: Request, next: Next| {
            let core = guarded.clone();
            async move {
                // A key wins over the cookie of a browser. Somebody who has signed in guesses nothing.
                let known = match core.access.visitor(&request) {
                    Some(visitor) => core.access.caller(request.headers()).or(Some(visitor)),
                    None => {
                        let from = crate::access::from(request.extensions(), request.headers());
                        match core.access.known(request.headers(), from) {
                            Ok(known) => known,
                            Err(wait) => return wait.into_response(),
                        }
                    }
                };
                if let Some(caller) = known {
                    request.extensions_mut().insert(caller);
                    let mut answer = next.run(request).await;
                    // Only for somebody with a key. To others it would tell which holes to look for.
                    let version = HeaderValue::from_static(env!("CARGO_PKG_VERSION"));
                    answer.headers_mut().insert("x-wavepost-version", version.clone());
                    answer.headers_mut().insert(VERSION, version);
                    return answer;
                }
                // A browser would open its own login window, over the one of the dashboard.
                if request.uri().path().starts_with("/v1/") {
                    // Tells the dashboard that it can offer a number to somebody without a key.
                    let open = (core.settings.guests > 0).then_some([("x-wavepost-playground", "1")]);
                    return (open, core.access.refusal(request.headers())).into_response();
                }
                let (path, sent) = (request.uri().path(), request.headers());
                let theirs = crate::evolution_api::unauthorized(path, sent);
                let theirs = theirs.or_else(|| crate::waha::unauthorized(path, sent));
                let theirs = theirs.or_else(|| crate::openwa::unauthorized(path, sent));
                if let Some(answer) = theirs.or_else(|| crate::wuzapi::unauthorized(path)) {
                    return answer;
                }
                let refusal = core.access.refusal(request.headers());
                if request.uri().path() == "/mcp" {
                    let place = crate::oauth::pointer(&core, request.headers());
                    return ([(header::WWW_AUTHENTICATE, place)], refusal).into_response();
                }
                ([(header::WWW_AUTHENTICATE, "Basic realm=\"WavePost\"")], refusal).into_response()
            }
        }));
    let signer = Router::new()
        .route(FOR_SIGNER[0], post(crate::link_page::look))
        .route(FOR_SIGNER[1], post(crate::link_page::answer_passkey))
        .route(FOR_SIGNER[2], post(crate::link_page::confirm_passkey))
        .layer(others(&core.settings.cors));
    Router::new()
        .merge(signer)
        .route("/health", get(async || "OK"))
        .route("/statics/qrcode/{file}", get(qr_picture))
        .route("/files/{until}/{sign}/{id}/{name}", get(crate::links::open))
        .route("/v1/guests", post(welcome))
        .route("/chatwoot/webhook", post(crate::chatwoot::knock))
        .route("/chatwoot/webhook/{device}", post(crate::chatwoot::knock))
        .route(
            "/cloud/webhook",
            // Meta sends up to 3 MB at once.
            get(crate::cloud::knock::greet).post(crate::cloud::knock::knock).layer(DefaultBodyLimit::max(8 << 20)),
        )
        .route("/cloud/flow/{device}", post(crate::cloud::flow::ask))
        .route("/v1/session", post(crate::session::enter))
        .route("/link/begin", post(crate::link_page::begin))
        .route("/in/{code}", post(crate::incoming::knock).layer(DefaultBodyLimit::max(crate::incoming::MOST)))
        .merge(crate::oauth::open())
        .route("/v1/devices/{device}/calls/{call}/audio", get(call_sound))
        .route("/v1/devices/{device}/calls/{call}/video", get(call_pictures))
        .route("/v1/devices/{device}/bridge", get(crate::bridge::open))
        .with_state(core)
        .route(
            "/v1/openapi.json",
            get(async move |asked: Request| -> Result<Response, ApiError> {
                let core = &reference;
                if core.settings.closed_reference && core.access.visitor(&asked).is_none() {
                    let from = crate::access::from(asked.extensions(), asked.headers());
                    match core.access.known(asked.headers(), from) {
                        Ok(Some(_)) => {}
                        Ok(None) => return Err(core.access.refusal(asked.headers())),
                        Err(wait) => return Ok(wait.into_response()),
                    }
                }
                let asked = asked.headers();
                let (text, packed) = description.as_ref().as_ref().map_err(|e| anyhow::anyhow!("{e}"))?;
                let kind = [(header::CONTENT_TYPE, "application/json"), (header::VARY, "accept-encoding")];
                if !crate::web::takes(asked, "gzip") {
                    return Ok((kind, text.clone()).into_response());
                }
                Ok((kind, [(header::CONTENT_ENCODING, "gzip")], packed.clone()).into_response())
            }),
        )
        .merge(crate::web::router(&site, pages))
        .merge(private)
}

/// No key is asked for here, because this is where a visitor gets one.
async fn welcome(State(core): App) -> Result<Response, ApiError> {
    Ok((StatusCode::CREATED, Json(core.welcome().await?)).into_response())
}

async fn qr_picture(State(core): App, Path(file): Path<String>) -> Result<Response, ApiError> {
    let gone = || ApiError::new(404, "QR_EXPIRED", "This code has expired. Ask for a new one.");
    let (token, lines) = file.strip_suffix(".svg").map_or((file.trim_end_matches(".png"), false), |t| (t, true));
    let qr = core.qr_by_token(token).ok_or_else(gone)?;
    let (kind, picture) = if lines { ("image/svg+xml", as_lines(&qr.code)?) } else { ("image/png", drawn(&qr.code)?) };
    Ok(([(header::CONTENT_TYPE, kind), (header::CACHE_CONTROL, "no-store")], picture).into_response())
}

/// A QR code as an SVG, which stays sharp at every size.
fn as_lines(code: &str) -> anyhow::Result<Vec<u8>> {
    use qrcode::render::svg::Color;
    Ok(qrcode::QrCode::new(code)?.render::<Color<'_>>().min_dimensions(512, 512).build().into_bytes())
}

/// A QR code as a PNG.
fn drawn(code: &str) -> anyhow::Result<Vec<u8>> {
    let picture = qrcode::QrCode::new(code)?.render::<image::Luma<u8>>().min_dimensions(512, 512).build();
    let mut png = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut png, image::ImageFormat::Png)?;
    Ok(png.into_inner())
}

/// The same picture inside an address, for a receiver that shows it as it comes.
pub(crate) fn data_url(code: &str) -> anyhow::Result<String> {
    Ok(format!("data:image/png;base64,{}", BASE64_STANDARD.encode(drawn(code)?)))
}

/// The address a webhook gives for the file of a message. The file comes from WhatsApp the first time.
async fn message_file(
    State(core): App,
    Extension(caller): Extension<Caller>,
    Path((device, file)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    caller.may(Scope::Read)?;
    caller.may_use(&device)?;
    let id = file.rsplit_once('.').map_or(file.as_str(), |(id, _)| id);
    let media = core.message_file(&device, id).await?;
    let about = serde_json::to_value(media).map_err(anyhow::Error::from)?;
    Ok(crate::ops::rest::file(&core, &about, &headers).await)
}

#[derive(Deserialize)]
struct Carry {
    /// How much sound may wait for its turn, 300 when left out. A program that speaks faster than real time needs more.
    buffer_ms: Option<usize>,
}

/// The largest message is one picture. Sound comes in pieces far smaller.
const LARGEST_FRAME: usize = 200 * 1024;

/// An API key opens the socket at once. A browser cannot send one, and its first message is the token of the call.
fn call_socket(
    core: &Core,
    (device, call): &(String, String),
    (extensions, headers): (&Extensions, &HeaderMap),
    socket: WebSocketUpgrade,
    kind: Kind,
    buffer_ms: Option<usize>,
) -> Result<Response, ApiError> {
    let caller = core.access.known(headers, crate::access::from(extensions, headers)).map_err(|wait| wait.error())?;
    if let Some(caller) = &caller {
        caller.may(Scope::Send)?;
        caller.is_free()?;
        caller.may_use(device)?;
    }
    let trusted = caller.is_some();
    // Without a key nobody learns which devices and calls exist.
    let live = core.talk(device, call).map_err(|e| if trusted { e } else { core.access.refusal(headers) })?;
    Ok(socket
        .max_message_size(LARGEST_FRAME)
        .protocols(PROTOCOLS)
        .on_upgrade(move |s| live.attach(kind, s, trusted, buffer_ms, caller)))
}

async fn call_sound(
    State(core): App,
    Path(call): Path<(String, String)>,
    Query(q): Query<Carry>,
    extensions: Extensions,
    headers: HeaderMap,
    socket: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    call_socket(&core, &call, (&extensions, &headers), socket, Kind::Sound, q.buffer_ms)
}

async fn call_pictures(
    State(core): App,
    Path(call): Path<(String, String)>,
    extensions: Extensions,
    headers: HeaderMap,
    socket: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    call_socket(&core, &call, (&extensions, &headers), socket, Kind::Pictures, None)
}

#[derive(Deserialize)]
struct GowaCall {
    #[serde(default)]
    device_id: String,
    call_id: String,
}

/// GOWA asks for the token of the call next to the login.
async fn gowa_sound(
    State(core): App,
    Extension(caller): Extension<Caller>,
    Query(q): Query<GowaCall>,
    socket: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    let live = crate::gowa::calls::socket(&core, &caller, &q.device_id, &q.call_id)?;
    Ok(socket
        .max_message_size(LARGEST_FRAME)
        .protocols(PROTOCOLS)
        .on_upgrade(move |s| live.attach(Kind::Sound, s, false, None, Some(caller))))
}

async fn gowa_pictures(
    State(core): App,
    Extension(caller): Extension<Caller>,
    Query(q): Query<GowaCall>,
    socket: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    let live = crate::gowa::calls::socket(&core, &caller, &q.device_id, &q.call_id)?;
    Ok(socket
        .max_message_size(LARGEST_FRAME)
        .protocols(PROTOCOLS)
        .on_upgrade(move |s| live.attach(Kind::Pictures, s, false, None, Some(caller))))
}

#[derive(Deserialize)]
struct Follow {
    /// The number of the last event the client has.
    after: Option<i64>,
    device: Option<String>,
    /// Comma separated, `message.*` for a group.
    events: Option<String>,
}

/// A page in a browser cannot send headers with a WebSocket. It names one of these protocols, and its key after it.
pub(crate) const PROTOCOLS: [&str; 3] = ["wavepost", former::PROTOCOL, "gowa.device"];
/// Programs that were written for 1.2 look for the version here.
const VERSION: HeaderName = HeaderName::from_static(former::VERSION);

/// Questions of one socket that are worked on at the same time.
const AT_ONCE: usize = 16;

/// An operation asked for over the socket of the events.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Asked {
    /// Comes back with the answer, so a client knows which one it is.
    #[serde(default)]
    id: Value,
    /// The name of the operation, such as `messages.send_text`.
    call: String,
    #[serde(default)]
    input: serde_json::Map<String, Value>,
    idempotency_key: Option<String>,
}

async fn answer(registry: Arc<Registry>, core: Arc<Core>, caller: Caller, text: String) -> String {
    let wrong = |id: Value, e: &ApiError| {
        json!({ "answer": id, "ok": false, "error": { "code": e.code, "message": e.message } }).to_string()
    };
    let asked: Asked = match serde_json::from_str(&text) {
        Ok(asked) => asked,
        Err(e) => {
            let id = serde_json::from_str::<Value>(&text).map_or(Value::Null, |mut v| v["id"].take());
            let text = format!("Send {{\"id\": 1, \"call\": \"messages.send_text\", \"input\": {{}}}}: {e}");
            return wrong(id, &ApiError::new(400, "VALIDATION_ERROR", text));
        }
    };
    let Some(op) = registry.find_either(&asked.call).filter(|op| !op.is_file) else {
        let text = format!("There is no operation \"{}\" here. GET /v1/openapi.json lists them.", asked.call);
        return wrong(asked.id, &ApiError::new(404, "ROUTE_NOT_FOUND", text));
    };
    let _active = match core.active_request() {
        Ok(request) => request,
        Err(e) => return wrong(asked.id, &e),
    };
    let work = registry.call(op, core, caller, asked.idempotency_key, asked.input);
    let done = guard::task(work).await;
    match done.unwrap_or_else(|broken| Err(ApiError::new(500, "FAULT", broken.to_string()))) {
        Ok(result) => json!({ "answer": asked.id, "ok": true, "result": result }).to_string(),
        Err(e) => wrong(asked.id, &e),
    }
}

/// Everything that happens, live. A WebSocket when the client asks for one, otherwise server-sent events. Both start
/// after the last event the client names, so a lost connection loses nothing.
async fn events(
    State(core): App,
    Extension(caller): Extension<Caller>,
    Extension(registry): Extension<Arc<Registry>>,
    Query(q): Query<Follow>,
    headers: HeaderMap,
    socket: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Result<Response, ApiError> {
    caller.may(Scope::Read)?;
    if let Some(device) = &q.device {
        caller.may_use(device)?;
        core.line(device)?;
    }
    let last = headers.get("last-event-id").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok());
    // In a cluster the other shards tell theirs as well, unless it is about one number.
    let others = crate::cluster::shard().filter(|_| q.device.is_none());
    let after = if others.is_some() { crate::cluster::whole::earlier(last.or(q.after)) } else { last.or(q.after) };
    let others = match others {
        Some(_) => crate::cluster::whole::events(&caller, q.events.as_deref(), after).boxed(),
        None => futures_util::stream::empty().boxed(),
    };
    let own = core.events(caller.clone(), Filter::of(q.events.as_deref(), q.device), after).map(Some);
    // It ends when the own one does: that says the key is gone.
    let own = own.chain(futures_util::stream::once(async { None }));
    let stream = futures_util::stream::select(own, others.map(Some));
    let stream = stream.take_while(|e| std::future::ready(e.is_some())).filter_map(std::future::ready);
    let Ok(socket) = socket else {
        let stream = stream.map(|e| {
            let event = Event::default().event(&e.event);
            let event = if let Some(id) = e.id { event.id(id.to_string()) } else { event };
            event.json_data(&e).map_err(std::io::Error::other)
        });
        // Said at once, because many proxies hold back the answer until its first bytes.
        let hello = futures_util::stream::once(async { Ok(Event::default().comment("ready")) });
        let sse = Sse::new(hello.chain(stream)).keep_alive(KeepAlive::default());
        // Proxies such as nginx would otherwise collect events before passing them on.
        return Ok(([("x-accel-buffering", "no")], sse).into_response());
    };
    Ok(socket.protocols(PROTOCOLS).on_upgrade(async move |socket| {
        let (mut to, mut from) = socket.split();
        let mut stream = std::pin::pin!(stream);
        let mut beat = tokio::time::interval(Duration::from_secs(25));
        let mut asked = tokio::task::JoinSet::new();
        loop {
            let message = tokio::select! {
                event = stream.next() => match event.map(|e| serde_json::to_string(&e)) {
                    Some(Ok(text)) => Message::text(text),
                    Some(Err(_)) => continue,
                    None => {
                        let _ = to.send(crate::talk::key_over()).await;
                        return;
                    }
                },
                _ = beat.tick() => Message::Ping(Vec::new().into()),
                Some(Ok(answer)) = asked.join_next() => Message::text(answer),
                // While many answers are out, the next question waits in the line.
                read = from.next(), if asked.len() < AT_ONCE => match read {
                    Some(Ok(Message::Text(text))) => {
                        asked.spawn(answer(registry.clone(), core.clone(), caller.clone(), text.to_string()));
                        continue;
                    }
                    Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                    Some(Ok(_)) => continue,
                },
            };
            if to.send(message).await.is_err() {
                return;
            }
        }
    }))
}
