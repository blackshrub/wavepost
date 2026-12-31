//! The door of a machine. It takes every request for the whole cluster, finds the number it is about and passes it on to
//! the shard where that number lives, here or on another machine. While a shard moves its requests wait in the door.

use std::collections::HashSet;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, OnceLock};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{Path, Request, State};
use axum::http::uri::{PathAndQuery, Uri};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Version, header, request};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get, post};
use futures_util::{Stream, StreamExt};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioIo};
use serde::{Deserialize, Serialize};

use super::shared::fault;
use super::{Cluster, Place, TOKEN};

/// Another machine says with it that the shard is not there, and that nothing happened with the request.
const MOVING: HeaderName = HeaderName::from_static("x-wavepost-moving");
/// How long a request waits for a shard that is on its way.
const PATIENCE: Duration = Duration::from_secs(60);
/// A request up to this size is kept until it is answered, so it can go to the next machine.
const KEPT: usize = 4 << 20;
/// The largest request that has to be read to know which number it means.
const READ: usize = 256 << 20;
/// Unknown names are asked for this often at most.
const AGAIN: Duration = Duration::from_millis(300);

/// A machine without power says nothing at all, not even that the connection is over. After this time it is.
const NOTHING: Duration = Duration::from_secs(10);
/// So long a connection may be quiet before it is asked whether it still lives, and between two such questions.
const QUIET: Duration = Duration::from_secs(3);

/// Asks without the proxy of the environment, because the other machines are close.
pub(super) fn plain() -> reqwest::Result<&'static reqwest::Client> {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }
    // Even for local HTTP, reqwest needs the same TLS provider as the rest of the gateway.
    let client = crate::tls::client(crate::tls::trusting()).no_proxy().connect_timeout(Duration::from_secs(2));
    let client = client.tcp_keepalive(QUIET).tcp_keepalive_interval(QUIET).tcp_keepalive_retries(3);
    #[cfg(target_os = "linux")]
    let client = client.tcp_user_timeout(NOTHING);
    let client = client.build()?;
    Ok(CLIENT.get_or_init(|| client))
}

/// What the door needs to pass requests on.
pub(crate) struct Way {
    pub plain: &'static reqwest::Client,
    client: Client<HttpConnector, Body>,
    asked: tokio::sync::Mutex<Option<Instant>>,
}

impl Way {
    pub(super) fn new() -> Result<Self> {
        let mut connector = HttpConnector::new();
        connector.set_connect_timeout(Some(Duration::from_secs(2)));
        connector.set_nodelay(true);
        connector.set_keepalive(Some(QUIET));
        connector.set_keepalive_interval(Some(QUIET));
        connector.set_keepalive_retries(Some(3));
        #[cfg(target_os = "linux")]
        connector.set_tcp_user_timeout(Some(NOTHING));
        let client = Client::builder(TokioExecutor::new()).pool_idle_timeout(Duration::from_secs(20)).build(connector);
        Ok(Self { plain: plain()?, client, asked: tokio::sync::Mutex::default() })
    }

    /// Asks a shard for `/inside/WHAT`, or gives it something when there is a body.
    pub async fn inside<T: Serialize + ?Sized>(
        &self,
        cluster: &Cluster,
        shard: u16,
        what: &str,
        body: Option<&T>,
    ) -> Result<reqwest::Response> {
        let map = cluster.map.read().clone();
        let to = match map.places.get(&shard).with_context(|| format!("shard {shard} is on its way"))? {
            Place::Here(port, _) => format!("http://127.0.0.1:{port}{}/inside/{what}", cluster.base),
            Place::There(address) => format!("http://{address}/inside/to/{shard}/{what}"),
        };
        let ask = match body {
            Some(body) => self.plain.put(to).json(body),
            None => self.plain.get(to),
        };
        Ok(ask.header(TOKEN, &cluster.token).timeout(Duration::from_secs(10)).send().await?.error_for_status()?)
    }
}

/// Where a request goes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum To {
    /// The shard of the number with this name.
    Of(String),
    /// The shard with the fewest numbers.
    Fewest,
    /// The number is named in the body, or it is the one that the key stands for.
    Body,
    /// A new number, which may have a name in the body.
    New,
    /// Nobody knows by the address, so each shard is asked until one does.
    Each,
    /// All of them have to hear it.
    All,
    /// Each lists its own numbers in the words of another gateway, and the lists become one.
    Join,
    First,
}

/// Paths of other gateways where the number stands in a header, in the query or in the body.
const NAMELESS: [&str; 15] = [
    "app",
    "call",
    "chat",
    "chats",
    "group",
    "instance",
    "labels",
    "message",
    "newsletter",
    "send",
    "user",
    "ws",
    "api",
    "openwa",
    "wuzapi",
];

/// The names in the query that stand for a number.
const NAMES: [&str; 4] = ["device_id", "device", "session", "instanceName"];

/// Paths of Evolution API end with the name of the number.
fn ends_with_name(first: &str, second: &str) -> bool {
    static PATHS: LazyLock<HashSet<(&str, &str)>> = LazyLock::new(|| {
        crate::evolution_api::named().filter_map(|path| path.trim_start_matches('/').split_once('/')).collect()
    });
    PATHS.contains(&(first, second))
}

fn to(method: &Method, path: &str, query: &str, headers: &HeaderMap) -> To {
    let decode = |s: &str| percent_encoding::percent_decode_str(s).decode_utf8_lossy().into_owned();
    let parts: Vec<String> = path.split('/').skip(1).filter(|p| !p.is_empty()).map(decode).collect();
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    let of = |name: &str| To::Of(name.to_owned());
    let creates = method == Method::POST;
    match parts.as_slice() {
        ["v1", "devices"] if creates => return To::New,
        ["v1", "devices", "import"] if creates => return To::Fewest,
        ["v1", "devices", "stop" | "start" | "purge"] => return To::First,
        ["v1", "devices", name, ..] | ["devices", name, ..] => return of(name),
        ["devices"] | ["instance", "create"] | ["api", "sessions"] | ["openwa", "api", "sessions"] if creates => {
            return To::New;
        }
        ["wuzapi", "admin", "users"] => return if creates { To::New } else { To::Join },
        ["wuzapi", "admin", "users", name, ..] => return of(name),
        ["api", "sessions", "start"] if creates => return To::New,
        ["api", "sessions", "stop" | "logout"] => return To::Body,
        ["api", "sessions", name, ..] | ["openwa", "api", "sessions", name, ..] => return of(name),
        ["chatwoot", "webhook", name] | ["cloud", "flow", name] | ["statics", "media", name, _] => return of(name),
        [first, second, name] if ends_with_name(first, second) => return of(name),
        ["cloud", "webhook"] if creates => return To::All,
        ["in", _] | ["cloud" | "chatwoot", "webhook"] | ["statics", "qrcode", _] | ["files", ..] => return To::Each,
        ["link", ..] if creates => return To::Each,
        ["v1", "media", _] if method == Method::GET || method == Method::HEAD => return To::Each,
        ["mcp" | "oauth" | "dashboard" | ".well-known", ..] | [] => return To::First,
        _ => {}
    }
    let own = parts[0] == "v1";
    if !own
        && let Some(name) =
            headers.get("x-device-id").and_then(|v| v.to_str().ok()).map(str::trim).filter(|n| !n.is_empty())
    {
        return of(name);
    }
    let query: Vec<(String, String)> = serde_urlencoded::from_str(query).unwrap_or_default();
    if let Some((_, name)) = query.iter().find(|(name, value)| NAMES.contains(&name.as_str()) && !value.is_empty()) {
        return of(name);
    }
    match parts.as_slice() {
        // The name of a session of WAHA, or one of its actions.
        ["api", _, _, ..] => of(parts[1]),
        ["instance", "fetchInstances"] | ["api", "sessions"] | ["openwa", "api", "sessions"] => To::Join,
        ["app", "info" | "metrics"] | ["api", "health"] | ["openwa", "api", "health"] => To::First,
        [first, ..] if NAMELESS.contains(first) => To::Body,
        _ => To::First,
    }
}

/// The names of a number that a body may have. Everything else in it is passed over.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Named {
    session: Option<String>,
    device_id: Option<String>,
    id: Option<String>,
    name: Option<String>,
    #[serde(rename = "instanceName")]
    instance: Option<String>,
}

/// The number that a body names. A new one may be called `id` or `name` there, which are other things elsewhere.
fn named(headers: &HeaderMap, body: &[u8], new: bool) -> Option<String> {
    let kind = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
    let found: Named = if kind.starts_with("application/x-www-form-urlencoded") {
        serde_urlencoded::from_bytes(body).unwrap_or_default()
    } else if kind.starts_with("multipart/form-data") {
        // The field stands before the file in everything that is around, or somewhere in the first part of it.
        let head = &body[..body.len().min(KEPT)];
        let at = |name: &str| {
            let mark = format!("name=\"{name}\"");
            let start = head.windows(mark.len()).position(|w| w == mark.as_bytes())? + mark.len();
            let rest = &head[start..];
            let value = &rest[rest.windows(4).position(|w| w == b"\r\n\r\n")? + 4..];
            let value = std::str::from_utf8(&value[..value.windows(2).position(|w| w == b"\r\n")?]).ok()?;
            Some(value.trim().to_owned())
        };
        Named { device_id: at("device_id"), session: at("session"), ..Named::default() }
    } else {
        serde_json::from_slice(body).unwrap_or_default()
    };
    let known = [found.session, found.device_id, found.instance].into_iter();
    let more = [found.id, found.name].into_iter().filter(|_| new);
    known.chain(more).flatten().find(|name| !name.trim().is_empty())
}

/// Counts as open until the last byte of its answer.
struct Open(Arc<AtomicUsize>);

impl Open {
    fn new(count: &Arc<AtomicUsize>) -> Self {
        count.fetch_add(1, Ordering::Relaxed);
        Self(count.clone())
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

struct Counted<S>(S, #[allow(dead_code, reason = "counts while it is here")] Open);

impl<S: Stream + Unpin> Stream for Counted<S> {
    type Item = S::Item;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<S::Item>> {
        self.0.poll_next_unpin(cx)
    }
}

/// The body of a request, whole when it is small enough to send it twice.
enum Load {
    Whole(Bytes),
    Once(Option<Body>),
}

impl Load {
    async fn of(body: Body, headers: &HeaderMap) -> Result<Self, Response> {
        let said = headers.get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()?.parse::<usize>().ok());
        let none = !headers.contains_key(header::TRANSFER_ENCODING) && said.is_none();
        if none || said.is_some_and(|n| n <= KEPT) {
            return Self::whole(body, KEPT).await;
        }
        Ok(Self::Once(Some(body)))
    }

    async fn whole(body: Body, most: usize) -> Result<Self, Response> {
        let read = axum::body::to_bytes(body, most).await;
        read.map(Self::Whole).map_err(|_| fault(413, "TOO_LARGE", "This request is too large, or it broke off."))
    }

    fn take(&mut self) -> Option<Body> {
        match self {
            Self::Whole(bytes) => Some(Body::from(bytes.clone())),
            Self::Once(body) => body.take(),
        }
    }

    fn can_again(&self) -> bool {
        matches!(self, Self::Whole(_) | Self::Once(Some(_)))
    }
}

fn wait() -> Response {
    let text = "This number moves to another machine right now. Try again in a moment.";
    let mut answer = fault(503, "SHARD_AWAY", text);
    answer.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("1"));
    answer
}

/// The shard ended while it worked on a request. Nobody knows whether it was done, so nothing here invites to repeat it.
fn broke_off() -> Response {
    let text = "The number moved or its machine was lost while it worked on this request, which may have been done. \
                Look first, or send it again with the same Idempotency-Key.";
    fault(502, "SHARD_LOST", text)
}

impl Cluster {
    /// Passes a request on to a shard, and waits for one that is on its way.
    async fn pass(
        &self,
        shard: u16,
        head: &request::Parts,
        load: &mut Load,
        mut socket: Option<hyper::upgrade::OnUpgrade>,
    ) -> Response {
        let begun = Instant::now();
        let mut changed = self.changed.subscribe();
        loop {
            let place = self.map.read().places.get(&shard).cloned();
            if let Some(place) = place {
                let (address, count) = match &place {
                    Place::Here(port, open) => (format!("127.0.0.1:{port}"), Some(Open::new(open))),
                    Place::There(address) => (address.clone(), None),
                };
                // Between looking and counting it may have begun to move.
                if count.is_none() || self.is_open(shard) {
                    let Some(body) = load.take() else { return wait() };
                    let there = count.is_none().then_some(shard);
                    match self.send(&address, there, head, body, &mut socket, count).await {
                        Ok(answer) if answer.headers().contains_key(&MOVING) => {}
                        Ok(answer) => return answer,
                        // Nothing reached it, or asking twice changes nothing.
                        Err((reached, why)) if !reached || head.method.is_safe() => {
                            tracing::debug!(shard, why, "a request waits for its shard");
                        }
                        Err((_, why)) => {
                            tracing::warn!(shard, why, "a request broke off");
                            return broke_off();
                        }
                    }
                }
            }
            if begun.elapsed() > PATIENCE || !load.can_again() {
                return wait();
            }
            // The map says when something moved. What it does not know yet it learns with the next look.
            let _ = tokio::time::timeout(Duration::from_millis(100), changed.changed()).await;
        }
    }

    fn is_open(&self, shard: u16) -> bool {
        self.here.lock().get(&shard).is_some_and(|h| !h.moving)
    }

    /// One try. The fault says whether the other side may have got the request.
    async fn send(
        &self,
        address: &str,
        there: Option<u16>,
        head: &request::Parts,
        body: Body,
        socket: &mut Option<hyper::upgrade::OnUpgrade>,
        count: Option<Open>,
    ) -> Result<Response, (bool, String)> {
        let path = head.uri.path_and_query().map_or("/", PathAndQuery::as_str);
        let path = there.map_or_else(|| path.to_owned(), |shard| format!("/inside/pass/{shard}{path}"));
        let mut request = Request::new(body);
        *request.method_mut() = head.method.clone();
        *request.uri_mut() = format!("http://{address}{path}").parse::<Uri>().map_err(|e| (false, e.to_string()))?;
        *request.version_mut() = Version::HTTP_11;
        *request.headers_mut() = head.headers.clone();
        if there.is_some() {
            let token = HeaderValue::from_str(&self.token).map_err(|e| (false, e.to_string()))?;
            request.headers_mut().insert(TOKEN, token);
        }
        let answer = self.door.client.request(request).await;
        let mut answer = answer.map_err(|e| (!e.is_connect(), format!("{e:?}")))?;
        if answer.status() == StatusCode::SWITCHING_PROTOCOLS {
            let far = hyper::upgrade::on(&mut answer);
            if let Some(near) = socket.take() {
                tokio::spawn(async move {
                    if let (Ok(near), Ok(far)) = tokio::join!(near, far) {
                        let _ = tokio::io::copy_bidirectional(&mut TokioIo::new(near), &mut TokioIo::new(far)).await;
                    }
                });
            }
            return Ok(answer.map(Body::new));
        }
        let kind = answer.headers().get(header::CONTENT_TYPE);
        // A live stream never ends, so nobody waits for it.
        let live = kind.is_some_and(|k| k.as_bytes().starts_with(b"text/event-stream"));
        let (mut parts, body) = answer.into_parts();
        for name in [header::CONNECTION, header::TRANSFER_ENCODING] {
            parts.headers.remove(name);
        }
        let body = Body::new(body);
        let body = match count.filter(|_| !live) {
            Some(open) => Body::from_stream(Counted(body.into_data_stream(), open)),
            None => body,
        };
        Ok(Response::from_parts(parts, body))
    }

    /// The shard of a number. For a name that nobody knows here the other machines are asked once more.
    fn known(&self, name: &str) -> Option<u16> {
        self.map.read().names.get(name).map(|(shard, _)| *shard)
    }

    fn all_reported(&self) -> bool {
        let map = self.map.read();
        (1..=self.shards).all(|n| map.numbers.contains_key(&n))
    }

    async fn find(&self, name: &str) -> Option<u16> {
        let known = || self.known(name);
        let (begun, mut changed) = (Instant::now(), self.changed.subscribe());
        loop {
            if let Some(shard) = known() {
                return Some(shard);
            }
            let mut asked = self.door.asked.lock().await;
            if known().is_none() && asked.is_none_or(|at| at.elapsed() > AGAIN) {
                self.news().await;
                *asked = Some(Instant::now());
            }
            drop(asked);
            // A shard that has said nothing since this machine began may have a number of this name.
            if known().is_some() || self.all_reported() || begun.elapsed() > PATIENCE {
                return known();
            }
            let _ = tokio::time::timeout(Duration::from_millis(100), changed.changed()).await;
        }
    }

    /// Asks everybody what they have now.
    pub(crate) async fn news(&self) {
        tokio::join!(self.look(), self.ask_others(true));
        self.draw();
    }

    fn fewest(&self) -> u16 {
        let map = self.map.read();
        let ready = |n: &u16| map.places.contains_key(n);
        let count = |n: &u16| (!ready(n), map.numbers.get(n).copied().unwrap_or_default(), *n);
        (1..=self.shards).min_by_key(count).unwrap_or(1)
    }

    /// The shard of the only number there is.
    fn only(&self) -> Option<u16> {
        let map = self.map.read();
        let mut with = map.numbers.iter().filter(|(_, n)| **n > 0);
        with.next().filter(|(_, n)| **n == 1 && with.next().is_none()).map(|(shard, _)| *shard)
    }

    /// The shard of the one number that the key of a request may use.
    async fn means(&self, head: &request::Parts) -> Option<u16> {
        let map = self.map.read().clone();
        let to = match map.places.get(&1)? {
            Place::Here(port, _) => format!("http://127.0.0.1:{port}{}/inside/means", self.base),
            Place::There(address) => format!("http://{address}/inside/to/1/means"),
        };
        let mut ask = self.door.plain.get(to).header(TOKEN, &self.token).timeout(Duration::from_secs(5));
        for name in ["authorization", "x-api-key", "apikey", "token", "cookie"] {
            if let Some(value) = head.headers.get(name) {
                ask = ask.header(name, value);
            }
        }
        let name = ask.send().await.ok()?.error_for_status().ok()?.text().await.ok()?;
        if name.is_empty() { None } else { self.find(&name).await }
    }

    /// Asks one shard after the other until one of them knows what the request is about.
    async fn each(&self, head: &request::Parts, load: &mut Load) -> Response {
        let mut best: Option<Response> = None;
        let near = |n: &u16| !matches!(self.map.read().places.get(n), Some(Place::Here(..)));
        let mut all: Vec<u16> = (1..=self.shards).collect();
        all.sort_by_key(near);
        for shard in all {
            let answer = self.pass(shard, head, load, None).await;
            let status = answer.status().as_u16();
            if !(400..500).contains(&status) {
                return answer;
            }
            // Not found, not yours: another one may know it. A real complaint is worth more than those.
            let strange = |status: u16| [401, 403, 404, 410].contains(&status);
            if best.as_ref().is_none_or(|b| strange(b.status().as_u16()) && !strange(status)) {
                best = Some(answer);
            }
        }
        best.unwrap_or_else(wait)
    }

    /// Tells all shards, and answers with what went wrong or with the first that took it.
    async fn all(&self, head: &request::Parts, bytes: &Bytes) -> Response {
        let one = |shard| async move { self.pass(shard, head, &mut Load::Whole(bytes.clone()), None).await };
        let answers = futures_util::future::join_all((1..=self.shards).map(one)).await;
        let rank = |a: &Response| match a.status().as_u16() {
            500.. => 0,
            ..400 => 1,
            _ => 2,
        };
        answers.into_iter().min_by_key(rank).unwrap_or_else(wait)
    }

    /// One list from the lists of all shards. The page somebody asked for is cut from the whole.
    async fn join(&self, mut head: request::Parts) -> Response {
        let query = head.uri.query().unwrap_or_default();
        let (page, rest): (Vec<(String, String)>, Vec<_>) = serde_urlencoded::from_str::<Vec<_>>(query)
            .unwrap_or_default()
            .into_iter()
            .partition(|(name, _): &(String, String)| ["offset", "limit"].contains(&name.as_str()));
        let path = format!("{}?{}", head.uri.path(), serde_urlencoded::to_string(rest).unwrap_or_default());
        if let Ok(uri) = path.trim_end_matches('?').parse() {
            head.uri = uri;
        }
        // The shards get no body. A length that stays would let them wait for one for ever.
        for name in [header::ACCEPT_ENCODING, header::CONTENT_LENGTH, header::CONTENT_TYPE, header::TRANSFER_ENCODING] {
            head.headers.remove(name);
        }
        let head = &head;
        let one = |shard| async move { self.pass(shard, head, &mut Load::Whole(Bytes::new()), None).await };
        let mut rows: Vec<serde_json::Value> = Vec::new();
        // WuzAPI puts its list into an answer with more around it.
        let mut around = None;
        for answer in futures_util::future::join_all((1..=self.shards).map(one)).await {
            if !answer.status().is_success() {
                return answer;
            }
            let Ok(bytes) = axum::body::to_bytes(answer.into_body(), READ).await else { return wait() };
            match serde_json::from_slice(&bytes) {
                Ok(serde_json::Value::Array(some)) => rows.extend(some),
                Ok(mut one) if one["data"].is_array() => {
                    if let serde_json::Value::Array(some) = one["data"].take() {
                        rows.extend(some);
                    }
                    around = Some(one);
                }
                _ => return fault(502, "SHARD_ANSWER", "A part of the cluster gave no list."),
            }
        }
        let at = |name: &str| page.iter().find(|(n, _)| n == name).and_then(|(_, v)| v.parse::<usize>().ok());
        let rows = rows.into_iter().skip(at("offset").unwrap_or(0)).take(at("limit").unwrap_or(usize::MAX));
        let rows: serde_json::Value = rows.collect();
        match around {
            Some(mut whole) => {
                whole["data"] = rows;
                axum::Json(whole).into_response()
            }
            None => axum::Json(rows).into_response(),
        }
    }
}

/// Everything that comes from outside.
async fn enter(State(cluster): State<Arc<Cluster>>, mut request: Request) -> Response {
    let base = cluster.base.clone();
    crate::wuzapi::theirs(&mut request, &base);
    let path = request.uri().path().to_owned();
    let below = path.strip_prefix(base.as_str()).unwrap_or(&path);
    if below == "/health" || path == "/health" {
        // A load balancer sends nobody here any more, while the door still answers those who come.
        if cluster.leaving() {
            return fault(503, "LEAVING", "This machine is about to end. The others have its numbers.");
        }
        return "OK".into_response();
    }
    if below.starts_with("/inside") {
        return fault(404, "ROUTE_NOT_FOUND", "There is nothing at this address.");
    }
    let from = crate::access::from(request.extensions(), request.headers()).map(|f| f.address());
    let headers = request.headers_mut();
    for name in [TOKEN, MOVING.as_str(), "x-forwarded-for"] {
        headers.remove(name);
    }
    if let Some(from) = from.and_then(|ip| HeaderValue::from_str(&ip.to_string()).ok()) {
        headers.insert("x-forwarded-for", from);
    }
    let socket = headers.contains_key(header::UPGRADE).then(|| hyper::upgrade::on(&mut request));
    if socket.is_none() {
        // What belongs to one connection only.
        for name in [header::CONNECTION, header::TE, header::TRAILER, HeaderName::from_static("keep-alive")] {
            request.headers_mut().remove(name);
        }
    }
    let mut way = to(request.method(), below, request.uri().query().unwrap_or_default(), request.headers());
    let (head, body) = request.into_parts();
    let reads = matches!(way, To::Body | To::New | To::Each | To::All);
    let load = if reads { Load::whole(body, READ).await } else { Load::of(body, &head.headers).await };
    let mut load = match load {
        Ok(load) => load,
        Err(answer) => return answer,
    };
    let new = way == To::New;
    // Read before anything waits, because a body cannot be shared between threads.
    let name = match &load {
        // WAHA calls the session `name` where it stops one.
        Load::Whole(body) if new || way == To::Body => {
            let name = named(&head.headers, body, new || below.starts_with("/api/sessions/"));
            // A user of WuzAPI may be called what no device can, and is looked for as the device it becomes.
            Some(if below.starts_with("/wuzapi/") { name.map(|n| crate::wuzapi::admin::plain(&n)) } else { name })
        }
        _ => None,
    };
    if let Some(name) = name {
        way = match name {
            Some(name) if !new || cluster.find(&name).await.is_some() => To::Of(name),
            // If a shard never answered it could already own this number.
            Some(_) if !cluster.all_reported() => return wait(),
            _ if new => To::Fewest,
            _ => To::Body,
        };
    }
    let shard = match way {
        To::Of(name) => match cluster.find(&name).await {
            Some(shard) => shard,
            // It may not be a name at all, as in `/api/{action}/...`.
            None => cluster.means(&head).await.unwrap_or(1),
        },
        To::Fewest => cluster.fewest(),
        To::Body | To::New => match cluster.only() {
            Some(shard) => shard,
            // A request to WAHA that names no session means the one called `default`.
            None if below.starts_with("/api/")
                && let Some(shard) = cluster.known("default") =>
            {
                shard
            }
            None => cluster.means(&head).await.unwrap_or(1),
        },
        To::First => 1,
        To::Each => return cluster.each(&head, &mut load).await,
        To::Join => return cluster.join(head).await,
        To::All => match load {
            Load::Whole(bytes) => return cluster.all(&head, &bytes).await,
            Load::Once(_) => return fault(413, "TOO_LARGE", "This request is too large."),
        },
    };
    let answer = cluster.pass(shard, &head, &mut load, socket).await;
    // Whoever made a number may use it at once, also through another machine.
    if (new || head.method == Method::DELETE) && answer.status().is_success() {
        cluster.news().await;
    }
    answer
}

pub(super) fn public(cluster: Arc<Cluster>) -> Router {
    Router::new().fallback(enter).with_state(cluster)
}

/// What another machine or a shard of this one passes on: `/inside/pass/SHARD/THE/WHOLE/PATH`.
async fn onward(State(cluster): State<Arc<Cluster>>, mut request: Request) -> Response {
    let gone = || (StatusCode::SERVICE_UNAVAILABLE, [(MOVING, "1")]).into_response();
    let whole = request.uri().path_and_query().map_or("", PathAndQuery::as_str).to_owned();
    let rest = whole.strip_prefix("/inside/pass/").unwrap_or_default();
    let (shard, path) = rest.find('/').map_or((rest, "/"), |at| rest.split_at(at));
    let (Ok(shard), Ok(uri)) = (shard.parse::<u16>(), path.parse::<Uri>()) else { return gone() };
    let place = cluster.map.read().places.get(&shard).cloned();
    let Some(Place::Here(port, open)) = place else { return gone() };
    let count = Open::new(&open);
    if !cluster.is_open(shard) {
        return gone();
    }
    // What one shard asks another one needs it there. From outside nothing comes with such a path, see `enter`.
    if !path.strip_prefix(cluster.base.as_str()).is_some_and(|below| below.starts_with("/inside/")) {
        request.headers_mut().remove(TOKEN);
    }
    let mut socket = request.headers().contains_key(header::UPGRADE).then(|| hyper::upgrade::on(&mut request));
    *request.uri_mut() = uri;
    let (head, body) = request.into_parts();
    match cluster.send(&format!("127.0.0.1:{port}"), None, &head, body, &mut socket, Some(count)).await {
        Ok(answer) => answer,
        Err((false, _)) => gone(),
        Err((true, why)) => {
            tracing::warn!(shard, why, "a request broke off");
            broke_off()
        }
    }
}

/// What a shard asks of others: `/inside/to/WHOM/WHAT`. It waits here while the other one moves.
async fn between(
    State(cluster): State<Arc<Cluster>>,
    Path((whom, what)): Path<(String, String)>,
    request: Request,
) -> Response {
    let nowhere = || axum::Json(serde_json::json!({ "Err": { "status": 404, "code": "NOWHERE", "message": "" } }));
    let shard = match whom.as_str() {
        "first" => Some(1),
        "fewest" => Some(cluster.fewest()),
        "only" => cluster.only(),
        "each" => None,
        name => match name.strip_prefix("of-") {
            Some(name) => match cluster.find(name).await {
                None if !cluster.all_reported() => return wait(),
                shard => shard,
            },
            None => name.parse().ok(),
        },
    };
    let (mut head, body) = request.into_parts();
    let query = head.uri.query().map(|q| format!("?{q}")).unwrap_or_default();
    let Ok(uri) = format!("{}/inside/{what}{query}", cluster.base).parse() else { return nowhere().into_response() };
    head.uri = uri;
    for name in [header::CONNECTION, header::HOST] {
        head.headers.remove(name);
    }
    let mut load = match Load::whole(body, READ).await {
        Ok(load) => load,
        Err(answer) => return answer,
    };
    if whom == "each" {
        return cluster.each(&head, &mut load).await;
    }
    let Some(shard) = shard.filter(|n| (1..=cluster.shards).contains(n)) else {
        let status = if what == "op" { StatusCode::OK } else { StatusCode::NOT_FOUND };
        return (status, nowhere()).into_response();
    };
    cluster.pass(shard, &head, &mut load, None).await
}

#[derive(Deserialize)]
struct Look {
    #[serde(default)]
    look: bool,
    /// The address of the machine that asks. A new one is known this way before it fetches anything.
    from: Option<String>,
}

/// What machines and shards of the cluster ask each other. Everything needs the token.
pub(super) fn inside(cluster: Arc<Cluster>) -> Router {
    let state = async |State(cluster): State<Arc<Cluster>>, axum::extract::Query(q): axum::extract::Query<Look>| {
        cluster.machines.lock().extend(q.from);
        if q.look {
            cluster.look().await;
        }
        axum::Json(cluster.state())
    };
    // It goes on when the other machine stops waiting for it, because half given away nobody has it.
    let give = async |State(cluster): State<Arc<Cluster>>, Path(shard): Path<u16>| match tokio::spawn(async move {
        cluster.give(shard).await
    })
    .await
    {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        _ => wait(),
    };
    let spread = async |State(cluster): State<Arc<Cluster>>| match cluster.spread(false).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => fault(503, "SHARD_AWAY", format!("{e:#}")),
    };
    let look = async |State(cluster): State<Arc<Cluster>>| cluster.news().await;
    let token = cluster.token.clone();
    let only = move |request: Request, next: axum::middleware::Next| {
        let here = super::is_token(request.headers(), &token);
        async move { if here { next.run(request).await } else { StatusCode::NOT_FOUND.into_response() } }
    };
    Router::new()
        .route("/inside/state", get(state))
        .route("/inside/give/{shard}", post(give))
        .route("/inside/spread", post(spread))
        .route("/inside/look", post(look))
        .route("/inside/pass/{*rest}", any(onward))
        .route("/inside/to/{whom}/{*what}", any(between))
        .layer(axum::extract::DefaultBodyLimit::disable())
        .layer(axum::middleware::from_fn(only))
        .with_state(cluster)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_goes_to_the_number_it_names() {
        let ask = |line: &str| {
            let (verb, path) = line.split_once(' ').unwrap();
            let (path, query) = path.split_once('?').unwrap_or((path, ""));
            to(&verb.parse().unwrap(), path, query, &HeaderMap::new())
        };
        let of = |name: &str| To::Of(name.into());
        for (line, expected) in [
            ("GET /v1/devices/my%20shop/chats", of("my shop")),
            ("POST /v1/devices", To::New),
            ("GET /v1/devices", To::First),
            ("POST /v1/devices/stop", To::First),
            ("GET /v1/events?device=shop", of("shop")),
            ("GET /v1/templates/shop", To::First),
            ("GET /v1/media/abc", To::Each),
            ("POST /message/sendText/shop", of("shop")),
            ("POST /message/ABC/revoke", To::Body),
            ("GET /instance/fetchInstances", To::Join),
            ("POST /send/message?device_id=shop", of("shop")),
            ("POST /send/message", To::Body),
            ("POST /api/sendText", To::Body),
            ("GET /api/shop/chats", of("shop")),
            ("GET /api/sessions/shop", of("shop")),
            ("GET /api/sessions", To::Join),
            ("POST /api/sessions/start", To::New),
            ("POST /api/sessions/stop", To::Body),
            ("GET /openwa/api/sessions?limit=5", To::Join),
            ("GET /openwa/api/health", To::First),
            ("POST /wuzapi/admin/users", To::New),
            ("GET /wuzapi/admin/users", To::Join),
            ("DELETE /wuzapi/admin/users/shop/full", of("shop")),
            ("POST /wuzapi/chat/send/text", To::Body),
            ("POST /openwa/api/sessions/shop/start", of("shop")),
            ("POST /in/abc", To::Each),
            ("POST /cloud/webhook", To::All),
            ("GET /cloud/webhook", To::Each),
            ("POST /mcp", To::First),
            ("GET /", To::First),
            ("GET /dashboard/", To::First),
        ] {
            assert_eq!(ask(line), expected, "{line}");
        }
        let mut headers = HeaderMap::new();
        headers.insert("x-device-id", HeaderValue::from_static("shop"));
        assert_eq!(to(&Method::POST, "/send/message", "", &headers), of("shop"));
        assert_eq!(to(&Method::GET, "/devices/other/status", "", &headers), of("other"));
    }

    #[test]
    fn a_body_names_its_number_in_the_words_of_each_gateway() {
        let with = |kind: &'static str| HeaderMap::from_iter([(header::CONTENT_TYPE, HeaderValue::from_static(kind))]);
        let json = with("application/json");
        assert_eq!(named(&json, br#"{"session":"a","text":"x"}"#, false).as_deref(), Some("a"));
        assert_eq!(named(&json, br#"{"name":"a","config":{}}"#, true).as_deref(), Some("a"));
        // The name of a group is not the name of a number.
        assert_eq!(named(&json, br#"{"name":"a"}"#, false), None);
        assert_eq!(named(&json, b"not json", false), None);
        let form = with("multipart/form-data; boundary=x");
        let body = b"--x\r\nContent-Disposition: form-data; name=\"device_id\"\r\n\r\nshop\r\n--x--";
        assert_eq!(named(&form, body, false).as_deref(), Some("shop"));
        assert_eq!(named(&with("application/x-www-form-urlencoded"), b"device_id=b", false).as_deref(), Some("b"));
    }
}
