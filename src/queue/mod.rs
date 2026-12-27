//! Queue servers that take the events, where a web address could stand too: RabbitMQ, NATS, Kafka, Amazon SQS and Pusher.
//! The events wait in the same queue on disk as those for a webhook. One counts as delivered when the server has confirmed
//! that it holds it, and goes again under the same id otherwise.

mod amqp;
mod kafka;
mod nats;
mod web;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use percent_encoding::percent_decode_str;
use tokio::io::{AsyncRead, AsyncWrite, BufReader};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::pki_types::ServerName;

const PATIENCE: Duration = Duration::from_secs(15);
/// A connection nobody needs for so long is closed.
const IDLE: Duration = Duration::from_secs(60);
const SCHEMES: [&str; 10] =
    ["amqp", "amqps", "nats", "nats+tls", "kafka", "kafka+tls", "sqs", "sqs+http", "pusher", "pusher+http"];
const HIDDEN: &str = "***";

pub struct Event<'a> {
    /// The same for every attempt.
    pub id: &'a str,
    pub name: &'a str,
    pub device: &'a str,
    pub chat: &'a str,
    pub body: &'a str,
}

/// `amqps://user:password@host:5671/path?name=value`. A password may hold any character but a comma, also one that a web
/// address would want written as a percent sign and two digits.
#[derive(Debug, Clone, PartialEq)]
struct Address {
    scheme: String,
    user: String,
    password: String,
    host: String,
    port: Option<u16>,
    path: String,
    wishes: BTreeMap<String, String>,
}

fn plain(text: &str) -> String {
    percent_decode_str(text).decode_utf8_lossy().into_owned()
}

/// Scheme, login and the rest.
fn parts(url: &str) -> Option<(&str, Option<&str>, &str)> {
    let (scheme, rest) = url.split_once("://")?;
    let end = rest.find('?').unwrap_or(rest.len());
    Some(match rest[..end].rfind('@') {
        Some(at) => (scheme, Some(&rest[..at]), &rest[at + 1..]),
        None => (scheme, None, rest),
    })
}

impl Address {
    fn read(url: &str) -> Result<Self, String> {
        let (scheme, login, rest) = parts(url).ok_or("it has no ://")?;
        let (user, password) = login.unwrap_or_default().split_once(':').unwrap_or((login.unwrap_or_default(), ""));
        let (place, wishes) = rest.split_once('?').unwrap_or((rest, ""));
        let (host, path) = place.split_once('/').unwrap_or((place, ""));
        // An address of version 6 stands in brackets and has colons of its own.
        let (host, port) = match host.rsplit_once(':') {
            Some((name, port)) if !port.ends_with(']') => {
                (name, Some(port.parse().map_err(|_| format!("\"{port}\" is no port"))?))
            }
            _ => (host, None),
        };
        let host = host.trim_matches(['[', ']']).to_owned();
        if host.is_empty() {
            return Err("it names no server".into());
        }
        let wishes = serde_urlencoded::from_str(wishes).map_err(|e| e.to_string())?;
        let known = match scheme {
            "amqp" | "amqps" => &["exchange", "queue", "key"][..],
            "nats" | "nats+tls" => &[],
            "kafka" | "kafka+tls" => &["login"],
            "sqs" | "sqs+http" => &["region"],
            "pusher" | "pusher+http" => &["channel"],
            other => return Err(format!("\"{other}\" is no kind of server that WavePost knows")),
        };
        let this = Self {
            scheme: scheme.to_owned(),
            user: plain(user),
            password: plain(password),
            host,
            port,
            path: plain(path.trim_end_matches('/')),
            wishes,
        };
        if let Some(odd) = this.wishes.keys().find(|name| !known.contains(&name.as_str())) {
            let all = if known.is_empty() { "none".to_owned() } else { known.join(", ") };
            return Err(format!("\"{odd}\" is no setting of {scheme}. There is {all}"));
        }
        match scheme {
            "sqs" | "sqs+http" => web::queue(&this).map(drop)?,
            "pusher" | "pusher+http" => web::app(&this).map(drop)?,
            _ => {}
        }
        Ok(this)
    }

    fn wish(&self, name: &str) -> Option<&str> {
        self.wishes.get(name).map(String::as_str)
    }

    fn encrypted(&self) -> bool {
        matches!(self.scheme.as_str(), "amqps" | "nats+tls" | "kafka+tls")
    }
}

pub fn is_one(url: &str) -> bool {
    url.split_once("://").is_some_and(|(scheme, _)| SCHEMES.contains(&scheme))
}

/// The same addresses with this place in those to a queue server that name none.
pub(crate) fn placed(urls: &str, place: &str) -> String {
    if !urls.split(',').any(|url| is_one(url.trim())) {
        return urls.to_owned();
    }
    let one = |url: &str| {
        let Some((scheme, login, rest)) = parts(url).filter(|_| is_one(url)) else { return url.to_owned() };
        let (at, wishes) = rest.split_once('?').unwrap_or((rest, ""));
        let has = |name: &str| wishes.split('&').any(|wish| wish.split('=').next() == Some(name));
        let wished = |name: &str| (!has(name)).then(|| (at.to_owned(), format!("{name}={place}")));
        let (host, path) = at.split_once('/').unwrap_or((at, ""));
        let missing = match scheme.split('+').next() {
            Some("amqp" | "amqps") => wished("exchange"),
            Some("pusher") => wished("channel"),
            Some("nats" | "kafka") if path.trim_matches('/').is_empty() => {
                Some((format!("{host}/{place}"), String::new()))
            }
            _ => None,
        };
        let Some((at, wish)) = missing else { return url.to_owned() };
        let login = login.map(|login| format!("{login}@")).unwrap_or_default();
        let wishes = [wishes, &wish].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join("&");
        format!("{scheme}://{login}{at}{}{wishes}", if wishes.is_empty() { "" } else { "?" })
    };
    urls.split(',').map(|url| one(url.trim())).collect::<Vec<_>>().join(",")
}

/// Why an address cannot be used.
pub fn fault(url: &str) -> Option<String> {
    Address::read(url).err()
}

/// The address without its password, as anybody may see it who may see the webhook.
pub fn hidden(url: &str) -> String {
    let Some((scheme, Some(login), rest)) = parts(url).filter(|_| is_one(url)) else { return url.to_owned() };
    match login.split_once(':') {
        Some((user, _)) => format!("{scheme}://{user}:{HIDDEN}@{rest}"),
        None => url.to_owned(),
    }
}

/// Puts the password back into an address that was read with [`hidden`] and is saved again.
pub fn unhidden(url: &str, before: &str) -> String {
    let login = |url: &str| parts(url).and_then(|(_, login, _)| login.map(str::to_owned));
    let Some((scheme, Some(new), rest)) = parts(url).filter(|_| is_one(url)) else { return url.to_owned() };
    let Some(user) = new.strip_suffix(HIDDEN).filter(|user| user.ends_with(':')) else { return url.to_owned() };
    let old = before.split(',').map(str::trim).filter_map(login).find(|old| old.starts_with(user));
    old.map_or_else(|| url.to_owned(), |old| format!("{scheme}://{old}@{rest}"))
}

/// What went wrong with a server.
enum Trouble {
    /// It answered no. The connection is good.
    Refused(String),
    /// The connection is of no use any more.
    Broken(String),
}

impl Trouble {
    fn words(self) -> String {
        match self {
            Self::Refused(why) | Self::Broken(why) => why,
        }
    }
}

impl From<std::io::Error> for Trouble {
    fn from(e: std::io::Error) -> Self {
        Self::Broken(match e.kind() {
            std::io::ErrorKind::UnexpectedEof => "The server closed the connection.".into(),
            _ => format!("The connection broke: {e}"),
        })
    }
}

type Done<T> = Result<T, Trouble>;

trait Stream: AsyncRead + AsyncWrite + Send + Sync + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Sync + Unpin> Stream for T {}

type Wire = BufReader<Box<dyn Stream>>;

async fn encrypt(plain: Box<dyn Stream>, host: &str, any_certificate: bool) -> Done<Box<dyn Stream>> {
    let config = if any_certificate { crate::tls::accepting_anything() } else { crate::tls::trusting() };
    let name = ServerName::try_from(host.to_owned())
        .map_err(|_| Trouble::Broken(format!("\"{host}\" is no name that a certificate can have.")))?;
    let made = TlsConnector::from(Arc::new(config)).connect(name, plain).await;
    Ok(Box::new(made.map_err(|e| Trouble::Broken(format!("No encrypted connection: {e}")))?))
}

async fn dial(host: &str, port: u16, encrypted: bool, any_certificate: bool) -> Done<Wire> {
    let made = TcpStream::connect((host, port)).await;
    let plain = made.map_err(|e| Trouble::Broken(format!("{host}:{port} could not be reached: {e}")))?;
    let _ = plain.set_nodelay(true);
    let plain: Box<dyn Stream> = Box::new(plain);
    Ok(BufReader::new(if encrypted { encrypt(plain, host, any_certificate).await? } else { plain }))
}

/// An open connection.
enum Line {
    Amqp(amqp::Line),
    Nats(nats::Line),
    Kafka(kafka::Line),
}

impl Line {
    async fn open(to: &Address, any_certificate: bool) -> Done<Self> {
        Ok(match to.scheme.as_str() {
            "amqp" | "amqps" => Self::Amqp(amqp::Line::open(to, any_certificate).await?),
            "nats" | "nats+tls" => Self::Nats(nats::Line::open(to, any_certificate).await?),
            _ => Self::Kafka(kafka::Line::open(to, any_certificate).await?),
        })
    }

    async fn send(&mut self, event: &Event<'_>) -> Done<()> {
        match self {
            Self::Amqp(line) => line.send(event).await,
            Self::Nats(line) => line.send(event).await,
            Self::Kafka(line) => line.send(event).await,
        }
    }
}

struct Slot {
    line: tokio::sync::Mutex<Option<Line>>,
    used: Mutex<Instant>,
}

/// The connections that are open, one for each address.
#[derive(Default)]
pub struct Queues {
    open: Mutex<HashMap<(String, bool), Arc<Slot>>>,
}

impl Queues {
    /// Hands an event over and waits until the server has it. An error is a sentence for people.
    pub async fn send(
        &self,
        http: &reqwest::Client,
        url: &str,
        any_certificate: bool,
        event: &Event<'_>,
    ) -> Result<(), String> {
        let to = Address::read(url)?;
        match to.scheme.as_str() {
            "sqs" | "sqs+http" => return web::to_sqs(http, &to, event).await,
            "pusher" | "pusher+http" => return web::to_pusher(http, &to, event).await,
            _ => {}
        }
        let slot = self.slot(url, any_certificate);
        let mut line = slot.line.lock().await;
        let sent = tokio::time::timeout(PATIENCE, hand_over(&mut line, &to, any_certificate, event)).await;
        *slot.used.lock() = Instant::now();
        sent.unwrap_or_else(|_| {
            // An answer that comes later would be taken for the one to the next event.
            *line = None;
            Err("The server did not confirm the event in 15 seconds.".into())
        })
    }

    fn slot(&self, url: &str, any_certificate: bool) -> Arc<Slot> {
        let mut open = self.open.lock();
        let slot = open.entry((url.to_owned(), any_certificate)).or_insert_with(|| {
            let slot = Arc::new(Slot { line: tokio::sync::Mutex::new(None), used: Mutex::new(Instant::now()) });
            tokio::spawn(close_when_idle(slot.clone()));
            slot
        });
        // The connection was closed, and the one who closes is gone with it.
        if Arc::strong_count(slot) == 1 {
            tokio::spawn(close_when_idle(slot.clone()));
        }
        *slot.used.lock() = Instant::now();
        slot.clone()
    }
}

async fn close_when_idle(slot: Arc<Slot>) {
    loop {
        let quiet = slot.used.lock().elapsed();
        if quiet >= IDLE
            && let Ok(mut line) = slot.line.try_lock()
        {
            *line = None;
            return;
        }
        tokio::time::sleep(IDLE.saturating_sub(quiet).max(Duration::from_secs(1))).await;
    }
}

async fn hand_over(
    line: &mut Option<Line>,
    to: &Address,
    any_certificate: bool,
    event: &Event<'_>,
) -> Result<(), String> {
    // A connection that was open may have died without a word, so its failure says nothing about the server yet.
    if let Some(open) = line {
        match open.send(event).await {
            Ok(()) => return Ok(()),
            Err(Trouble::Refused(why)) => return Err(why),
            Err(Trouble::Broken(_)) => *line = None,
        }
    }
    let fresh = line.insert(Line::open(to, any_certificate).await.map_err(Trouble::words)?);
    match fresh.send(event).await {
        Ok(()) => Ok(()),
        Err(Trouble::Refused(why)) => Err(why),
        Err(Trouble::Broken(why)) => {
            *line = None;
            Err(why)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_of_a_queue_is_read_and_a_wrong_one_explained() {
        let read = |url: &str| Address::read(url).unwrap();
        let full = read("amqps://shop:p/w@d%21@rabbit.example:5671/%2Fsales/?queue=orders&key=a.{event}");
        assert_eq!((full.user.as_str(), full.password.as_str()), ("shop", "p/w@d!"));
        assert_eq!((full.host.as_str(), full.port, full.path.as_str()), ("rabbit.example", Some(5671), "/sales"));
        assert_eq!((full.wish("queue"), full.encrypted()), (Some("orders"), true));
        assert_eq!((read("nats://[::1]:4222").host.as_str(), read("nats://[::1]").port), ("::1", None));
        let why = |url: &str| fault(url).unwrap();
        assert!(why("amqp://rabbit/?queu=a").contains("There is exchange, queue, key"));
        assert!(why("amqp://rabbit:abc/").contains("no port"));
        assert!(why("mqtt://host/").contains("\"mqtt\""));
        assert!(why("amqp:///").contains("no server"));
        assert!(why("sqs://sqs.eu-west-1.amazonaws.com/1/orders").contains("key"));
        assert!(why("pusher://key:secret@api-eu.pusher.com/").contains("app"));
    }

    #[test]
    fn a_password_is_hidden_and_comes_back_when_saved() {
        let url = "amqp://shop:secret@rabbit/?queue=a";
        assert_eq!(hidden(url), "amqp://shop:***@rabbit/?queue=a");
        assert_eq!(hidden("https://a:b@example.com/x"), "https://a:b@example.com/x");
        assert_eq!(unhidden("amqp://shop:***@rabbit/?queue=b", url), "amqp://shop:secret@rabbit/?queue=b");
        assert_eq!(unhidden("amqp://other:***@rabbit/", url), "amqp://other:***@rabbit/");
        assert_eq!(unhidden("amqp://shop:new@rabbit/", url), "amqp://shop:new@rabbit/");
    }
}
