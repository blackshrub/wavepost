//! Files that are sent or received, stored once by the hash of their content.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use axum::body::Bytes;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use futures_util::{Stream, StreamExt};
use parking_lot::Mutex;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};

use crate::bucket::Bucket;
use crate::convert::kind_in;
use crate::core::ApiError;
use crate::ops::types::Media;

/// WhatsApp takes documents up to 2 GB. A gateway that fetches them for others needs a lower bound.
pub(crate) const LARGEST: u64 = 512 * 1024 * 1024;

fn bad(message: impl Into<String>) -> ApiError {
    ApiError::new(400, "MEDIA_INVALID", message)
}

/// Addresses inside this machine or its network. A caller must not reach them through the gateway.
fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_multicast()
                || v4 == Ipv4Addr::UNSPECIFIED
                || a == 0
                || a >= 240
                || (a == 100 && (64..128).contains(&b))
                || (a == 192 && b == 0)
                || (a == 198 && (18..20).contains(&b))
        }
        IpAddr::V6(v6) => {
            let first = v6.segments()[0];
            let inner = v6.to_ipv4_mapped().or_else(|| match v6.segments() {
                // Carriers and 6to4 put an IPv4 address inside an IPv6 one.
                [0x64, 0xff9b, 0, 0, 0, 0, a, b] | [0x2002, a, b, ..] => {
                    Some(Ipv4Addr::from((u32::from(a) << 16) | u32::from(b)))
                }
                _ => None,
            });
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (first & 0xfe00) == 0xfc00
                || (first & 0xffc0) == 0xfe80
                || inner.is_some_and(|v4| is_private(v4.into()))
        }
    }
}

/// The hosts inside the own network that the owner allows by name.
type Trusted = Arc<Vec<String>>;

/// Looks names up like the system does and drops private answers, so the check and the connection use one address.
struct PublicOnly(Trusted);

impl Resolve for PublicOnly {
    fn resolve(&self, name: Name) -> Resolving {
        let trusted = self.0.iter().any(|h| h.eq_ignore_ascii_case(name.as_str()));
        Box::pin(async move {
            let found = tokio::net::lookup_host((name.as_str(), 0)).await?;
            let public: Vec<SocketAddr> = found.filter(|a| trusted || !is_private(a.ip())).collect();
            if public.is_empty() {
                return Err(format!("{} is inside a private network", name.as_str()).into());
            }
            Ok(Box::new(public.into_iter()) as Addrs)
        })
    }
}

fn allowed(url: &reqwest::Url, trusted: &Trusted) -> Result<(), String> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err("only http and https addresses work".into());
    }
    let host = url.host_str().unwrap_or_default().trim_matches(['[', ']']);
    match host.parse::<IpAddr>() {
        Ok(ip) if is_private(ip) && !trusted.iter().any(|h| h == host) => {
            Err(format!("{host} is inside a private network"))
        }
        _ => Ok(()),
    }
}

/// Keeps what calls an address of somebody's choice, such as a webhook, out of the own network. Empty when it may go there.
#[derive(Debug, Clone, Default)]
pub struct Guard(Option<Trusted>);

impl Guard {
    pub fn new(inside: bool, trusted: &[String]) -> Self {
        Self((!inside).then(|| Arc::new(trusted.to_vec())))
    }

    pub fn put_on(&self, client: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
        let Some(trusted) = self.0.clone() else { return client };
        let known = trusted.clone();
        // A bare IP address is never looked up. Port 9 of this computer takes nothing, so the call ends there.
        let wall = move |url: &reqwest::Url| allowed(url, &known).is_err().then_some("http://127.0.0.1:9");
        client.dns_resolver(Arc::new(PublicOnly(trusted))).proxy(reqwest::Proxy::custom(wall))
    }

    /// Says before the call what is wrong with these addresses, one or several with commas between them.
    pub async fn check(&self, addresses: &str) -> Result<(), String> {
        let Some(trusted) = &self.0 else { return Ok(()) };
        for text in addresses.split(',').map(str::trim).filter(|t| !t.is_empty()) {
            let Ok(url) = reqwest::Url::parse(text) else { continue };
            let host = url.host_str().unwrap_or_default().trim_matches(['[', ']']).to_owned();
            if host.is_empty() || trusted.iter().any(|h| h.eq_ignore_ascii_case(&host)) {
                continue;
            }
            // A name that nobody knows is no fault here. The call itself will say so.
            let found: Vec<_> = tokio::net::lookup_host((&*host, 0)).await.map(Iterator::collect).unwrap_or_default();
            if found.iter().any(|a| is_private(a.ip())) {
                return Err(format!(
                    "{host} is inside a private network, and WAVEPOST_CALL_INSIDE=no keeps WavePost out of it. \
                     WAVEPOST_MEDIA_HOSTS names the hosts it may reach all the same."
                ));
            }
        }
        Ok(())
    }

    pub async fn allows(&self, addresses: &str) -> Result<(), ApiError> {
        self.check(addresses).await.map_err(|why| ApiError::new(400, "ADDRESS_NOT_ALLOWED", why))
    }
}

/// An HTTP client for addresses that callers choose.
fn outside(trusted: &Trusted) -> reqwest::Client {
    let known = trusted.clone();
    let hops = reqwest::redirect::Policy::custom(move |hop| match allowed(hop.url(), &known) {
        _ if hop.previous().len() > 5 => hop.error("too many redirects"),
        Ok(()) => hop.follow(),
        Err(why) => hop.error(why),
    });
    crate::tls::client(crate::tls::trusting())
        .dns_resolver(Arc::new(PublicOnly(trusted.clone())))
        .redirect(hops)
        .no_proxy()
        // Some hosts refuse a program that does not say its name.
        .user_agent(concat!("WavePost/", env!("CARGO_PKG_VERSION"), " (+https://wavepost.dev)"))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .build()
        .expect("the HTTP client starts")
}

/// The type of a file from its first bytes, because names and headers are often wrong.
pub fn kind_of(head: &[u8]) -> Option<&'static str> {
    let at = |offset: usize, magic: &[u8]| head.get(offset..offset + magic.len()) == Some(magic);
    Some(match head {
        _ if at(0, b"\xff\xd8\xff") => "image/jpeg",
        _ if at(0, b"\x89PNG") => "image/png",
        _ if at(0, b"GIF8") => "image/gif",
        _ if at(0, b"RIFF") && at(8, b"WEBP") => "image/webp",
        _ if at(0, b"RIFF") && at(8, b"WAVE") => "audio/wav",
        _ if at(0, b"OggS") => "audio/ogg; codecs=opus",
        _ if at(0, b"ID3") => "audio/mpeg",
        _ if at(0, b"\xff") && head.get(1).is_some_and(|b| b & 0xe6 == 0xe2) => "audio/mpeg",
        _ if at(0, b"\xff\xf1") || at(0, b"\xff\xf9") => "audio/aac",
        _ if at(0, b"#!AMR") => "audio/amr",
        _ if at(0, b"fLaC") => "audio/flac",
        _ if at(4, b"ftypM4A") => "audio/mp4",
        _ if at(4, b"ftypqt") => "video/quicktime",
        _ if at(4, b"ftyp3g") => "video/3gpp",
        _ if at(4, b"ftyp") => "video/mp4",
        _ if at(0, b"\x1aE\xdf\xa3") => "video/webm",
        _ if at(0, b"%PDF") => "application/pdf",
        _ if at(0, b"PK\x03\x04") => "application/zip",
        _ => return None,
    })
}

pub struct MediaStore {
    folder: PathBuf,
    /// Made for the first file that comes from a link.
    http: OnceLock<reqwest::Client>,
    /// For the files of a connected program, which may be next to this one.
    home: OnceLock<reqwest::Client>,
    trusted: Trusted,
    /// What web pages said about themselves.
    pub(crate) pages: crate::preview::Pages,
    /// Where files stay when they are not kept on this disk.
    pub bucket: Option<Arc<Bucket>>,
    /// The files of messages that are asked for now, so that nobody fetches one twice.
    turns: Mutex<HashMap<(String, String), Turn>>,
}

type Turn = Arc<tokio::sync::Mutex<()>>;

/// A partial write is discarded even if its task is cancelled.
pub(crate) struct Unfinished(pub PathBuf);

impl Unfinished {
    pub fn take(mut self) -> PathBuf {
        std::mem::take(&mut self.0)
    }
}

impl Drop for Unfinished {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = std::fs::remove_file(&self.0);
        }
    }
}

impl MediaStore {
    /// Files are never fetched from inside the own network, except from the hosts named in `trusted`.
    pub fn open(folder: PathBuf, trusted: Vec<String>, bucket: Option<Bucket>) -> anyhow::Result<Self> {
        std::fs::create_dir_all(&folder)?;
        let trusted = Arc::new(trusted);
        let (http, home, pages, turns) = Default::default();
        Ok(Self { folder, http, home, trusted, pages, bucket: bucket.map(Arc::new), turns })
    }

    /// The turn at the file of one message: one asks WhatsApp, the others wait and find it here.
    pub(crate) fn turn(&self, device: &str, id: &str) -> Turn {
        let mut turns = self.turns.lock();
        turns.retain(|_, turn| Arc::strong_count(turn) > 1);
        turns.entry((device.to_owned(), id.to_owned())).or_default().clone()
    }

    fn http(&self) -> &reqwest::Client {
        self.http.get_or_init(|| outside(&self.trusted))
    }

    pub fn path(&self, id: &str) -> Option<PathBuf> {
        is_id(id).then(|| place(&self.folder, id))
    }

    /// The file on this disk, brought from the bucket when it is only there. Nothing means that there is no such file.
    pub async fn here(&self, id: &str) -> Result<Option<PathBuf>, ApiError> {
        let Some(path) = self.path(id) else { return Ok(None) };
        let used = match tokio::fs::metadata(&path).await {
            Ok(m) => Some(m.modified().map_err(anyhow::Error::from)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(anyhow::Error::from(e).into()),
        };
        if let Some(used) = used {
            // The copy leaves a day after its last use, and it must not leave now.
            if used.elapsed().is_ok_and(|age| age > Duration::from_secs(3600)) {
                touch(&path);
            }
            return Ok(Some(path));
        }
        let Some(bucket) = &self.bucket else { return Ok(None) };
        let elsewhere = if bucket.has(id).await? {
            None
        } else {
            // In a cluster it may lie on another machine and be on its way to the bucket.
            let Some(answer) = crate::cluster::whole::file(id).await? else { return Ok(None) };
            Some(answer)
        };
        let failed = |e: anyhow::Error| {
            ApiError::new(
                502,
                "BUCKET_UNREACHABLE",
                format!("The file did not come: {}.", format!("{e:#}").trim_end_matches('.')),
            )
        };
        let answer = match elsewhere {
            Some(answer) => answer,
            None => match bucket.get(id).await.map_err(failed)? {
                Some(answer) => answer,
                None => return Ok(None),
            },
        };
        let pieces = answer.bytes_stream().map(|piece| piece.map_err(|e| failed(e.into())));
        let (part, got) = self.receive_part(pieces).await?;
        if got != id {
            return Err(failed(anyhow::anyhow!("the bucket holds something else under its name")));
        }
        self.keep(part, got).await?;
        Ok(Some(path))
    }

    /// Removes a file for good, here and in the bucket. True when it was on this disk.
    pub async fn remove(&self, id: &str) -> Result<bool, ApiError> {
        let Some(path) = self.path(id) else { return Ok(false) };
        if let Some(bucket) = &self.bucket {
            bucket.forget(id).await?;
        }
        match tokio::fs::remove_file(path).await {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(anyhow::Error::from(e).into()),
        }
    }

    /// Removes the files that nobody used since `before` and nothing needs. Returns how many.
    pub async fn remove_unused(&self, before: SystemTime, needed: HashSet<String>) -> anyhow::Result<usize> {
        let (folder, needed) = (self.folder.clone(), Arc::new(needed));
        let still = needed.clone();
        let gone = tokio::task::spawn_blocking(move || unused_since(&folder, before, &still)).await??;
        let Some(bucket) = &self.bucket else { return Ok(gone) };
        let before = before.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        bucket.forget_unused(before, Arc::unwrap_or_clone(needed)).await
    }

    pub async fn put(&self, bytes: &[u8]) -> Result<String, ApiError> {
        let id = hex::encode(Sha256::digest(bytes));
        let part = Unfinished(self.part());
        tokio::fs::write(&part.0, bytes).await.map_err(anyhow::Error::from)?;
        self.keep(part, id).await
    }

    pub fn part(&self) -> PathBuf {
        self.folder.join(format!("{}.part", uuid::Uuid::new_v4().simple()))
    }

    /// Takes over a file that was written next to the stored ones.
    pub async fn adopt(&self, part: PathBuf) -> Result<String, ApiError> {
        let part = Unfinished(part);
        let hashed = tokio::task::spawn_blocking(move || {
            let (mut hash, mut file) = (Sha256::new(), std::fs::File::open(&part.0)?);
            let mut piece = vec![0u8; 256 * 1024];
            loop {
                match std::io::Read::read(&mut file, &mut piece)? {
                    0 => break,
                    read => hash.update(&piece[..read]),
                }
            }
            Ok::<_, anyhow::Error>((part, hex::encode(hash.finalize())))
        });
        let (part, id) = hashed.await.map_err(anyhow::Error::from)??;
        self.keep(part, id).await
    }

    /// A file appears under its hash only when it is complete.
    pub(crate) async fn keep(&self, part: Unfinished, id: String) -> Result<String, ApiError> {
        let folder = self.folder.clone();
        let moved = tokio::task::spawn_blocking(move || {
            let path = place(&folder, &id);
            let dir = path.parent().unwrap_or(&folder);
            std::fs::create_dir_all(dir)?;
            // The next transaction can commit a reference to this file immediately.
            std::fs::OpenOptions::new().write(true).open(&part.0)?.sync_all()?;
            std::fs::rename(&part.0, &path)?;
            let _ = part.take();
            crate::store::sync_dir(dir)?;
            crate::store::sync_dir(&folder)?;
            Ok::<_, std::io::Error>(id)
        });
        let result = moved.await.map_err(anyhow::Error::from)?;
        if let (Ok(id), Some(bucket)) = (&result, &self.bucket) {
            bucket.arrived(id);
        }
        result.map_err(|e| anyhow::Error::from(e).context("could not store a file").into())
    }

    /// The file at an address and the name its server gives it. `wanted` is the type the caller expects.
    async fn fetch(&self, url: &str, wanted: Option<&str>) -> Result<(String, Option<String>), ApiError> {
        let url: reqwest::Url = url.parse().map_err(|_| bad(format!("\"{url}\" is not a web address.")))?;
        allowed(&url, &self.trusted).map_err(|why| bad(format!("This file cannot be fetched: {why}.")))?;
        let host = url.host_str().unwrap_or_default().to_owned();
        let unreachable = |e: reqwest::Error| {
            let mut why: &dyn std::error::Error = &e;
            while let Some(inner) = why.source() {
                why = inner;
            }
            ApiError::new(422, "MEDIA_UNREACHABLE", format!("The file could not be fetched from {host}: {why}."))
        };
        let begun = Instant::now();
        let mut tries = 0;
        loop {
            tries += 1;
            let (again, why) = match self.http().get(url.clone()).send().await.map(|a| a.error_for_status()) {
                Err(e) => (e.is_connect(), unreachable(e)),
                Ok(Err(e)) => (e.status().is_some_and(|s| s == 429 || s.is_server_error()), unreachable(e)),
                Ok(Ok(answer)) => {
                    let header = |name| answer.headers().get(name).map(|v| String::from_utf8_lossy(v.as_bytes()));
                    let page = header("content-type").is_some_and(|kind| kind.starts_with("text/html"));
                    if page && wanted.is_some_and(|w| w != "text/html") {
                        let why =
                            format!("{host} answered with a web page and not with the file. It may ask for a login.");
                        return Err(ApiError::new(422, "MEDIA_UNREACHABLE", why));
                    }
                    let name = header("content-disposition").and_then(|text| name_in(&text));
                    match self.receive(answer.bytes_stream().map(|piece| piece.map_err(&unreachable))).await {
                        Ok(id) => return Ok((id, name)),
                        Err(e) => (e.code == "MEDIA_UNREACHABLE", e),
                    }
                }
            };
            // A server that is busy or a line that broke is often back in a moment.
            if !again || tries == 3 || begun.elapsed() > Duration::from_secs(30) {
                return Err(why);
            }
            tokio::time::sleep(Duration::from_millis(500 * tries)).await;
        }
    }

    /// A file of a program that the owner connected. That program may be inside the own network, other hosts may not.
    pub async fn fetch_from(&self, program: &str, url: &str) -> Result<String, ApiError> {
        let home: reqwest::Url = program.parse().map_err(|_| bad(format!("\"{program}\" is not a web address.")))?;
        let mut next: reqwest::Url = url.parse().map_err(|_| bad("This file has no web address."))?;
        // Its own files are reached the way the program is, whatever name it gives itself to the world.
        let homeward = |url: &mut reqwest::Url| {
            if url.path().starts_with("/rails/active_storage/") {
                let (path, query) = (url.path().to_owned(), url.query().map(str::to_owned));
                *url = home.clone();
                url.set_path(&path);
                url.set_query(query.as_deref());
            }
        };
        let unreachable = |e: reqwest::Error| {
            let why = crate::webhook::cause(&e);
            ApiError::new(502, "MEDIA_UNREACHABLE", format!("The file could not be fetched. {why}"))
        };
        for _ in 0..5 {
            homeward(&mut next);
            if next.origin() != home.origin() {
                return self.fetch(next.as_str(), None).await.map(|(id, _)| id);
            }
            let answer = self.home().get(next.clone()).send().await.map_err(&unreachable)?;
            let to = answer.headers().get("location").and_then(|v| v.to_str().ok()).and_then(|to| next.join(to).ok());
            match to.filter(|_| answer.status().is_redirection()) {
                Some(to) => next = to,
                None => {
                    let answer = answer.error_for_status().map_err(&unreachable)?;
                    return self.receive(answer.bytes_stream().map(|piece| piece.map_err(&unreachable))).await;
                }
            }
        }
        Err(bad("The file could not be fetched: too many redirects."))
    }

    fn home(&self) -> &reqwest::Client {
        self.home.get_or_init(|| {
            crate::tls::client(crate::tls::trusting())
                .redirect(reqwest::redirect::Policy::none())
                .connect_timeout(Duration::from_secs(10))
                .timeout(Duration::from_secs(300))
                .build()
                .expect("the HTTP client starts")
        })
    }

    /// Writes a file to disk while it arrives.
    pub async fn receive(&self, body: impl Stream<Item = Result<Bytes, ApiError>>) -> Result<String, ApiError> {
        let (part, id) = self.receive_part(body).await?;
        self.keep(part, id).await
    }

    /// Allow the caller to check a download before publishing it under its content hash.
    pub(crate) async fn receive_part(
        &self,
        body: impl Stream<Item = Result<Bytes, ApiError>>,
    ) -> Result<(Unfinished, String), ApiError> {
        let mut body = std::pin::pin!(body);
        let part = Unfinished(self.part());
        let mut file = tokio::fs::File::create(&part.0).await.map_err(anyhow::Error::from)?;
        let (mut hash, mut size) = (Sha256::new(), 0u64);
        while let Some(piece) = body.next().await {
            let piece = piece?;
            size += piece.len() as u64;
            if size > LARGEST {
                return Err(ApiError::new(413, "MEDIA_TOO_LARGE", "The file is larger than 512 MB."));
            }
            hash.update(&piece);
            file.write_all(&piece).await.map_err(anyhow::Error::from)?;
        }
        file.flush().await.map_err(anyhow::Error::from)?;
        Ok((part, hex::encode(hash.finalize())))
    }

    /// A web page up to the end of its head, for its title and picture.
    pub async fn page(&self, url: &str) -> Result<(reqwest::Url, String), ApiError> {
        let address: reqwest::Url = url.parse().map_err(|_| bad(format!("\"{url}\" is not a web address.")))?;
        allowed(&address, &self.trusted).map_err(|why| bad(format!("This page cannot be read: {why}.")))?;
        let unread = |_| ApiError::new(422, "PAGE_UNREACHABLE", "The page could not be read.");
        // YouTube, Shopee, X and TikTok describe a page only to programs they know. A preview for WhatsApp is one.
        let ask = self.http().get(address).header("user-agent", "WhatsApp/2.23.20.0 WavePost");
        let answer = ask.send().await.and_then(|r| r.error_for_status()).map_err(unread)?;
        let at = answer.url().clone();
        let mut body = answer.bytes_stream();
        let mut text: Vec<u8> = Vec::new();
        let (mut titled, mut ended) = (false, false);
        while let Some(piece) = body.next().await {
            let from = text.len().saturating_sub(16);
            text.extend_from_slice(&piece.map_err(unread)?);
            let has = |word: &[u8]| text[from..].windows(word.len()).any(|w| w.eq_ignore_ascii_case(word));
            (titled, ended) = (titled || has(b"og:title"), ended || has(b"</head"));
            // Some pages describe themselves only after the head.
            if (titled && ended) || text.len() > 2 << 20 {
                break;
            }
        }
        // An old page that is not UTF-8 is nearly always Latin.
        let text = String::from_utf8(text).unwrap_or_else(|e| match e.utf8_error().error_len() {
            None => String::from_utf8_lossy(e.as_bytes()).into_owned(),
            Some(_) => e.as_bytes().iter().map(|b| char::from(*b)).collect(),
        });
        Ok((at, text))
    }

    /// The page with which a program describes itself, see `oauth.rs`.
    pub(crate) async fn document(&self, url: &str) -> Result<Vec<u8>, ApiError> {
        let no =
            |why: String| ApiError::new(400, "NOT_LET_IN", format!("The program does not describe itself: {why}."));
        let unread = |e: reqwest::Error| no(e.without_url().to_string());
        let address = reqwest::Url::parse(url).map_err(|e| no(e.to_string()))?;
        allowed(&address, &self.trusted).map_err(no)?;
        let ask = self.http().get(address).header("accept", "application/json").timeout(Duration::from_secs(10));
        let mut body = ask.send().await.and_then(|r| r.error_for_status()).map_err(unread)?.bytes_stream();
        let mut whole = Vec::new();
        while let Some(piece) = body.next().await {
            whole.extend_from_slice(&piece.map_err(unread)?);
            if whole.len() > 64 << 10 {
                return Err(no("it is longer than 64 KB".into()));
            }
        }
        Ok(whole)
    }

    /// Brings the file of a request here and fills in its id, place and type.
    pub async fn fill(&self, media: &mut Media) -> Result<(), ApiError> {
        media.facts = None;
        let asked = media.name.is_some();
        let id = match (media.url.take(), media.base64.take(), media.id.take()) {
            (None, None, Some(id)) => id,
            (Some(url), None, None) => {
                let last = || file_name(url.split(['?', '#']).next()?).filter(|n| n.contains('.'));
                let name = media.name.take().or_else(last);
                let wanted = media.mime.as_deref().or_else(|| by_name(name.as_deref()?));
                let (id, given) = self.fetch(&url, wanted).await?;
                // What the caller says stands, then what the server says.
                media.name = if asked { name } else { given.or(name) };
                id
            }
            (None, Some(text), None) => {
                // A data URL carries its type in front of the comma.
                let text = text.rsplit_once(',').map_or(text.as_str(), |(_, data)| data);
                // With line breaks, in the form for addresses, with or without the signs at its end: all of them are around.
                let plain = |b: u8| match b {
                    b'-' => b'+',
                    b'_' => b'/',
                    b => b,
                };
                let text: Vec<u8> =
                    text.bytes().filter(|b| !b.is_ascii_whitespace() && *b != b'=').map(plain).collect();
                let bytes = STANDARD_NO_PAD.decode(text).map_err(|_| bad("base64: the text is not valid base64."))?;
                self.put(&bytes).await?
            }
            _ => return Err(bad("Give the file as one of url, base64 or id.")),
        };
        let gone = || ApiError::new(404, "MEDIA_NOT_FOUND", "There is no file with this id. Upload it again.");
        let path = self.here(&id).await?.ok_or_else(gone)?;
        // A file in use counts as new, so the cleaning lets it stay.
        touch(&path);
        if media.mime.is_none() {
            let named = media.name.as_deref().and_then(by_name);
            let found = match kind(&path).await? {
                // Word, Excel and many others are ZIP files too.
                Some("application/zip") => {
                    let named = named.filter(|n| n.starts_with("application/vnd.") || n.contains("epub"));
                    in_zip(&path).await.map_err(anyhow::Error::from)?.or(named).or(Some("application/zip"))
                }
                found => found.or(named),
            };
            media.mime = Some(found.unwrap_or("application/octet-stream").into());
        }
        media.id = Some(id);
        media.file = Some(path);
        Ok(())
    }
}

/// Other names in the folder are notes about a file, or files that are still arriving.
pub fn is_id(name: &str) -> bool {
    name.len() == 64 && name.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Two letters of the hash as a folder keeps every folder small.
pub fn place(folder: &Path, id: &str) -> PathBuf {
    folder.join(&id[..2]).join(id)
}

fn touch(path: &Path) {
    let _ = std::fs::File::open(path).and_then(|f| f.set_modified(SystemTime::now()));
}

pub async fn kind(path: &Path) -> anyhow::Result<Option<&'static str>> {
    let mut head = [0u8; 64];
    let mut file = tokio::fs::File::open(path).await?;
    let read = tokio::io::AsyncReadExt::read(&mut file, &mut head).await?;
    Ok(kind_in(&head[..read]))
}

fn unused_since(folder: &Path, before: SystemTime, needed: &HashSet<String>) -> std::io::Result<usize> {
    let mut gone = 0;
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let about = match entry.metadata() {
            Ok(about) => about,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        if about.is_dir() {
            gone += unused_since(&entry.path(), before, needed)?;
        } else if about.modified()? < before && !entry.file_name().to_str().is_some_and(|n| needed.contains(n)) {
            match std::fs::remove_file(entry.path()) {
                Ok(()) => gone += 1,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(e),
            }
        }
    }
    Ok(gone)
}

/// What Word, Excel and PowerPoint write stands in the list at the end of the ZIP.
async fn in_zip(path: &Path) -> std::io::Result<Option<&'static str>> {
    let mut file = tokio::fs::File::open(path).await?;
    let size = file.metadata().await?.len();
    file.seek(std::io::SeekFrom::Start(size.saturating_sub(64 * 1024))).await?;
    let mut end = Vec::new();
    file.read_to_end(&mut end).await?;
    let holds = |name: &[u8]| end.windows(46 + name.len()).any(|w| w.starts_with(b"PK\x01\x02") && &w[46..] == name);
    let all = [("word/", "a.docx"), ("xl/", "a.xlsx"), ("ppt/", "a.pptx")];
    Ok(all.iter().find(|(folder, _)| holds(folder.as_bytes())).and_then(|(_, name)| by_name(name)))
}

/// The last part of an address or a path, as people read it.
fn file_name(text: &str) -> Option<String> {
    let last = text.trim_end_matches('/').rsplit('/').next()?;
    let whole = percent_encoding::percent_decode_str(last).decode_utf8_lossy().into_owned();
    let name: String = whole.rsplit(['/', '\\']).next()?.chars().filter(|c| !c.is_control()).collect();
    Some(name.trim().to_owned()).filter(|n| !n.is_empty())
}

/// The name in a `Content-Disposition` header, in its newer form when both are there.
fn name_in(header: &str) -> Option<String> {
    let find = |key: &str| header.split(';').find_map(|part| part.trim().strip_prefix(key));
    match find("filename*=").and_then(|v| v.splitn(3, '\'').nth(2)) {
        Some(name) => file_name(name),
        None => file_name(find("filename=")?.trim_matches('"')),
    }
}

/// Endings and their types. The first ending of a type is the usual one.
const ENDINGS: &[(&str, &str)] = &[
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("png", "image/png"),
    ("webp", "image/webp"),
    // A sticker that is drawn anew for each frame.
    ("was", "application/was"),
    ("gif", "image/gif"),
    ("svg", "image/svg+xml"),
    ("mp4", "video/mp4"),
    ("webm", "video/webm"),
    ("mov", "video/quicktime"),
    ("3gp", "video/3gpp"),
    ("ogg", "audio/ogg"),
    ("mp3", "audio/mpeg"),
    ("m4a", "audio/mp4"),
    ("wav", "audio/wav"),
    ("aac", "audio/aac"),
    ("amr", "audio/amr"),
    ("flac", "audio/flac"),
    ("pdf", "application/pdf"),
    ("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
    ("xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
    ("pptx", "application/vnd.openxmlformats-officedocument.presentationml.presentation"),
    ("doc", "application/msword"),
    ("xls", "application/vnd.ms-excel"),
    ("ppt", "application/vnd.ms-powerpoint"),
    ("odt", "application/vnd.oasis.opendocument.text"),
    ("ods", "application/vnd.oasis.opendocument.spreadsheet"),
    ("odp", "application/vnd.oasis.opendocument.presentation"),
    ("rtf", "application/rtf"),
    ("epub", "application/epub+zip"),
    ("apk", "application/vnd.android.package-archive"),
    ("zip", "application/zip"),
    ("rar", "application/vnd.rar"),
    ("7z", "application/x-7z-compressed"),
    ("was", "application/was"),
    ("json", "application/json"),
    ("xml", "application/xml"),
    ("txt", "text/plain"),
    ("log", "text/plain"),
    ("csv", "text/csv"),
    ("md", "text/markdown"),
    ("html", "text/html"),
    ("htm", "text/html"),
    ("vcf", "text/vcard"),
    ("ics", "text/calendar"),
];

/// Some files say nothing about their kind inside, so their name decides.
fn by_name(name: &str) -> Option<&'static str> {
    let end = name.rsplit_once('.')?.1.to_ascii_lowercase();
    ENDINGS.iter().find(|(e, _)| *e == end).map(|(_, mime)| *mime)
}

pub fn extension(mime: &str) -> &'static str {
    let mime = mime.split(';').next().unwrap_or_default().trim();
    ENDINGS.iter().find(|(_, m)| *m == mime).map_or("bin", |(e, _)| e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_inside_a_network_are_private() {
        for ip in [
            "127.0.0.1",
            "10.0.0.8",
            "169.254.169.254",
            "100.64.0.1",
            "::1",
            "fd00::1",
            "::ffff:10.0.0.1",
            "64:ff9b::a00:1",
            "2002:a00:1::",
            "0.0.0.0",
        ] {
            assert!(is_private(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["1.1.1.1", "2606:4700::1111", "100.128.0.1", "64:ff9b::101:101"] {
            assert!(!is_private(ip.parse().unwrap()), "{ip}");
        }
    }

    #[tokio::test]
    async fn an_interrupted_upload_leaves_no_partial_file() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("media");
        let store = MediaStore::open(folder.clone(), Vec::new(), None).unwrap();
        let (sent, written) = tokio::sync::oneshot::channel();
        let body = futures_util::stream::once(async { Ok(Bytes::from_static(b"first part")) }).chain(
            futures_util::stream::once(async {
                sent.send(()).unwrap();
                std::future::pending().await
            }),
        );
        tokio::select! {
            status = store.receive(body) => panic!("finished early: {status:?}"),
            _ = written => (),
        }
        assert_eq!(folder.read_dir().unwrap().count(), 0);
    }

    #[tokio::test]
    async fn a_file_is_kept_once_and_private_addresses_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let store = MediaStore::open(dir.path().join("media"), Vec::new(), None).unwrap();
        let mut first = Media { base64: Some("data:image/png;base64,iVBORw0KGgo=".into()), ..Media::default() };
        store.fill(&mut first).await.unwrap();
        assert_eq!(first.mime.as_deref(), Some("image/png"));
        let name = Some("Prices.CSV".into());
        let mut text = Media { base64: Some("YSxiCg==".into()), name, ..Media::default() };
        store.fill(&mut text).await.unwrap();
        assert_eq!(text.mime.as_deref(), Some("text/csv"));
        let mut again = Media { id: first.id.clone(), ..Media::default() };
        store.fill(&mut again).await.unwrap();
        assert_eq!(again.file, first.file);
        for url in ["http://127.0.0.1:9/a.png", "http://localhost:9/a.png", "http://[::1]/a.png", "file:///etc/passwd"]
        {
            let mut media = Media { url: Some(url.into()), ..Media::default() };
            let refused = store.fill(&mut media).await.unwrap_err();
            assert!(
                refused.message.contains("private") || refused.message.contains("only http"),
                "{url}: {}",
                refused.message
            );
        }
        let mut climbing = Media { id: Some("../../wavepost.db".into()), ..Media::default() };
        assert_eq!(store.fill(&mut climbing).await.unwrap_err().code, "MEDIA_NOT_FOUND");
    }
}
