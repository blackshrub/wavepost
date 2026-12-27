//! The way to WhatsApp through a proxy of the device's own: HTTP, HTTPS or SOCKS5.

use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use base64::prelude::*;
use reqwest::Url;
use schemars::JsonSchema;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::rustls::ClientConfig;
use tokio_rustls::rustls::pki_types::ServerName;
use whatsapp_rust::http::UreqHttpClient;
use whatsapp_rust_tokio_transport::{BoxedStream, StreamDialer, TokioTransportError};

use crate::core::ApiError;

const WHATSAPP: &str = "https://web.whatsapp.com/";
const MIRROR: &str = "https://www.cloudflare.com/cdn-cgi/trace";
const PATIENCE: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 10 });

/// Holds a password, so it is never printed as a whole.
#[derive(Clone, PartialEq)]
pub struct Proxy(Url);

/// Whether WhatsApp can be reached.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Reach {
    pub reachable: bool,
    /// The HTTP status WhatsApp Web answered with.
    pub status: Option<u16>,
    pub took_ms: u64,
    pub error: Option<String>,
}

fn io(text: impl Into<String>) -> io::Error {
    io::Error::other(text.into())
}

fn plain(text: &str) -> String {
    percent_encoding::percent_decode_str(text).decode_utf8_lossy().into_owned()
}

impl Proxy {
    pub fn parse(text: &str) -> Result<Self, ApiError> {
        let known = |u: &Url| matches!(u.scheme(), "http" | "https" | "socks5" | "socks5h") && u.has_host();
        // The address can hold a password, so the answer does not repeat it.
        let wrong = "proxy: write an http, https or socks5 address, such as socks5://user:password@host:1080.";
        let url = Url::parse(text.trim()).ok().filter(known);
        url.map(Self).ok_or_else(|| ApiError::new(400, "VALIDATION_ERROR", wrong))
    }

    /// One address, or several with a space, a comma or a line between them.
    pub fn several(text: &str) -> Result<Vec<Self>, ApiError> {
        let parts = text.split(|c: char| c == ',' || c.is_whitespace()).filter(|p| !p.is_empty());
        parts.map(Self::parse).collect()
    }

    /// The one that a device uses. It stays the same as long as that proxy is in the list, whatever happens to the others.
    pub fn of<'a>(all: &'a [Self], device: &str) -> Option<&'a Self> {
        if all.len() < 2 { all.first() } else { all.iter().max_by_key(|p| p.weight(device)) }
    }

    /// A device goes through the one where this is highest.
    pub fn weight(&self, device: &str) -> [u8; 32] {
        Sha256::digest(format!("{device}\n{}", self.whole())).into()
    }

    /// The address as it is stored.
    pub fn whole(&self) -> &str {
        self.0.as_str()
    }

    /// The address without the name and the password.
    pub fn shown(&self) -> String {
        let mut url = self.0.clone();
        if !url.username().is_empty() || url.password().is_some() {
            let _ = url.set_password(None);
            let _ = url.set_username("***");
        }
        url.as_str().trim_end_matches('/').to_owned()
    }

    fn login(&self) -> Option<(String, String)> {
        let (name, password) = (plain(self.0.username()), plain(self.0.password().unwrap_or_default()));
        (!name.is_empty() || !password.is_empty()).then_some((name, password))
    }

    /// For files and for the version of WhatsApp Web.
    pub(super) fn http(&self) -> anyhow::Result<UreqHttpClient> {
        // The library knows only "socks5", where the proxy looks up the name either way.
        let url = self.0.as_str().trim_end_matches('/').replacen("socks5h://", "socks5://", 1);
        let agent = ureq::Agent::config_builder()
            .proxy(Some(ureq::Proxy::new(&url).map_err(|_| anyhow::anyhow!("the proxy address cannot be used"))?))
            .timeout_connect(Some(PATIENCE))
            .tls_config(UreqHttpClient::tls_config_builder().build())
            .build()
            .new_agent();
        Ok(UreqHttpClient::with_agent(agent))
    }

    /// A connection to `host` with nothing on it yet.
    async fn tunnel(&self, tls: ClientConfig, host: &str, port: u16) -> io::Result<BoxedStream> {
        let at = self.0.host_str().unwrap_or_default().trim_matches(['[', ']']).to_owned();
        let own_port = self.0.port_or_known_default().unwrap_or(1080);
        let mut stream = TcpStream::connect((at.as_str(), own_port)).await?;
        stream.set_nodelay(true)?;
        match self.0.scheme() {
            "http" => connect(&mut stream, host, port, self.login()).await?,
            "https" => {
                let name = ServerName::try_from(at).map_err(io::Error::other)?;
                let mut stream = tokio_rustls::TlsConnector::from(Arc::new(tls)).connect(name, stream).await?;
                connect(&mut stream, host, port, self.login()).await?;
                return Ok(Box::new(stream));
            }
            _ => socks(&mut stream, host, port, self.login()).await?,
        }
        Ok(Box::new(stream))
    }
}

async fn connect<S>(stream: &mut S, host: &str, port: u16, login: Option<(String, String)>) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let to = if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") };
    let mut ask = format!("CONNECT {to} HTTP/1.1\r\nHost: {to}\r\n");
    if let Some((name, password)) = login {
        let secret = BASE64_STANDARD.encode(format!("{name}:{password}"));
        ask.push_str(&format!("Proxy-Authorization: Basic {secret}\r\n"));
    }
    ask.push_str("\r\n");
    stream.write_all(ask.as_bytes()).await?;
    stream.flush().await?;
    // One byte at a time, because what follows the empty line already belongs to WhatsApp.
    let mut answer = Vec::new();
    while !answer.ends_with(b"\r\n\r\n") {
        if answer.len() > 16 * 1024 {
            return Err(io("the proxy sent a longer answer than expected"));
        }
        answer.push(stream.read_u8().await?);
    }
    let first = String::from_utf8_lossy(&answer).lines().next().unwrap_or_default().to_owned();
    match first.split(' ').nth(1) {
        Some("200") => Ok(()),
        Some("407") => Err(io("the proxy wants another name or password")),
        _ => Err(io(format!("the proxy refused: {first}"))),
    }
}

async fn socks<S>(stream: &mut S, host: &str, port: u16, login: Option<(String, String)>) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let short = |text: &str| u8::try_from(text.len()).map_err(|_| io("a name for the proxy is too long"));
    stream.write_all(if login.is_some() { &[5, 2, 0, 2] } else { &[5, 1, 0] }).await?;
    stream.flush().await?;
    let mut chosen = [0u8; 2];
    stream.read_exact(&mut chosen).await?;
    match (chosen, login) {
        ([5, 0], _) => {}
        ([5, 2], Some((name, password))) => {
            let mut ask = vec![1, short(&name)?];
            ask.extend(name.as_bytes());
            ask.push(short(&password)?);
            ask.extend(password.as_bytes());
            stream.write_all(&ask).await?;
            stream.flush().await?;
            let mut answer = [0u8; 2];
            stream.read_exact(&mut answer).await?;
            if answer[1] != 0 {
                return Err(io("the proxy wants another name or password"));
            }
        }
        ([5, _], _) => return Err(io("the proxy asks for a name and a password")),
        _ => return Err(io("this is not a SOCKS5 proxy")),
    }
    // The name goes to the proxy as it is, so nothing here looks it up first.
    let mut ask = vec![5, 1, 0, 3, short(host)?];
    ask.extend(host.as_bytes());
    ask.extend(port.to_be_bytes());
    stream.write_all(&ask).await?;
    stream.flush().await?;
    let mut answer = [0u8; 4];
    stream.read_exact(&mut answer).await?;
    if answer[1] != 0 {
        return Err(io(format!("the proxy could not connect (SOCKS5 answer {})", answer[1])));
    }
    let rest = match answer[3] {
        1 => 4,
        4 => 16,
        _ => stream.read_u8().await?.into(),
    };
    let mut bound = vec![0u8; rest + 2];
    stream.read_exact(&mut bound).await.map(drop)
}

#[async_trait]
impl StreamDialer for Proxy {
    async fn dial(&self, host: &str, port: u16) -> Result<BoxedStream, TokioTransportError> {
        let way = tokio::time::timeout(PATIENCE, self.tunnel(crate::tls::trusting(), host, port)).await;
        way.unwrap_or_else(|_| Err(io("the proxy took the connection and says nothing")))
            .map_err(TokioTransportError::TcpConnect)
    }
}

/// Where a proxy leaves to the internet.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Exit {
    pub address: String,
    /// Two letters, such as `ID`.
    pub country: Option<String>,
}

impl Exit {
    /// Reads lines such as `ip=203.0.113.7`.
    fn read(page: &str) -> Option<Self> {
        let line = |name: &str| page.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix('=')).map(str::trim);
        let address = line("ip")?.parse::<std::net::IpAddr>().ok()?.to_string();
        Some(Self { address, country: line("loc").filter(|c| c.len() == 2).map(str::to_owned) })
    }
}

fn client(proxy: Option<&Proxy>) -> reqwest::Result<reqwest::Client> {
    let mut client = crate::tls::client(crate::tls::trusting()).timeout(PATIENCE).no_proxy();
    if let Some(proxy) = proxy {
        client = client.proxy(reqwest::Proxy::all(proxy.whole())?);
    }
    client.build()
}

/// Asks a page of Cloudflare from where it was called. Only when somebody tries a proxy.
pub(super) async fn exit(proxy: Option<&Proxy>) -> Option<Exit> {
    let page = client(proxy).ok()?.get(MIRROR).send().await.ok()?.error_for_status().ok()?;
    Exit::read(&page.text().await.ok()?)
}

/// Asks WhatsApp Web for its page, the way the device would go.
pub(super) async fn reach(proxy: Option<&Proxy>) -> Reach {
    let started = Instant::now();
    let answer = async { client(proxy)?.get(WHATSAPP).send().await }.await;
    let took_ms = started.elapsed().as_millis() as u64;
    match answer {
        Ok(answer) => Reach { reachable: true, status: Some(answer.status().as_u16()), took_ms, error: None },
        Err(e) => {
            // The innermost cause, because the outer text only says that sending failed.
            let e = e.without_url();
            let mut cause: &dyn std::error::Error = &e;
            while let Some(inner) = cause.source() {
                cause = inner;
            }
            Reach { reachable: false, status: None, took_ms, error: Some(cause.to_string()) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[test]
    fn numbers_share_the_proxies_and_keep_theirs() {
        let pool = "socks5://a:pw@10.0.0.1:1080, socks5://b:pw@10.0.0.2:1080\nsocks5://c:pw@10.0.0.3:1080";
        let place = |all: &str| {
            let all = Proxy::several(all).unwrap();
            (0..60).map(|n| Proxy::of(&all, &format!("n{n}")).unwrap().whole().to_owned()).collect::<Vec<_>>()
        };
        let first = place(pool);
        for host in ["10.0.0.1", "10.0.0.2", "10.0.0.3"] {
            let count = first.iter().filter(|p| p.contains(host)).count();
            assert!((8..=36).contains(&count), "{host} has {count} of 60");
        }
        // One of them is taken out. Only its own numbers move.
        for (before, after) in first.iter().zip(place(&pool.replace(", socks5://b:pw@10.0.0.2:1080", ""))) {
            assert!(before.contains("10.0.0.2") != (*before == after), "{before} became {after}");
        }
        assert!(Proxy::several(" ,\n").unwrap().is_empty());
        assert!(Proxy::several("socks5://10.0.0.1:1080 ftp://x").is_err());
    }

    #[test]
    fn the_page_says_where_a_proxy_leaves() {
        let exit = Exit::read("fl=1\nh=x\nip=203.0.113.7\nts=1\nloc=ID\n").unwrap();
        assert_eq!(exit, Exit { address: "203.0.113.7".into(), country: Some("ID".into()) });
        assert_eq!(Exit::read("<html>ip=nothing</html>"), None);
        assert_eq!(Exit::read("ip=nothing"), None);
    }

    #[test]
    fn a_shown_address_has_no_secret() {
        let proxy = Proxy::parse("socks5://sales:s3cret@10.0.0.1:1080").unwrap();
        assert_eq!(proxy.shown(), "socks5://***@10.0.0.1:1080");
        assert_eq!(Proxy::parse("http://10.0.0.1:3128").unwrap().shown(), "http://10.0.0.1:3128");
        let refused = Proxy::parse("ftp://sales:s3cret@10.0.0.1").err().unwrap();
        assert!(!refused.message.contains("s3cret"));
    }

    /// A proxy that wants `sales` and `s3cret`, then answers as if it were the other side.
    async fn proxy(socks: bool) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = listener.accept().await {
                if socks {
                    let mut hello = [0u8; 4];
                    s.read_exact(&mut hello).await.unwrap();
                    s.write_all(&[5, 2]).await.unwrap();
                    let mut login = [0u8; 14];
                    s.read_exact(&mut login).await.unwrap();
                    let fine = &login[..] == b"\x01\x05sales\x06s3cret";
                    s.write_all(&[1, u8::from(!fine)]).await.unwrap();
                    if !fine {
                        continue;
                    }
                    let mut ask = [0u8; 4 + 1 + 15 + 2];
                    s.read_exact(&mut ask).await.unwrap();
                    assert_eq!(&ask[5..20], b"web.example.com");
                    s.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await.unwrap();
                } else {
                    let mut ask = Vec::new();
                    while !ask.ends_with(b"\r\n\r\n") {
                        ask.push(s.read_u8().await.unwrap());
                    }
                    let ask = String::from_utf8(ask).unwrap();
                    assert!(ask.starts_with("CONNECT web.example.com:443 HTTP/1.1\r\n"));
                    if !ask.contains(&BASE64_STANDARD.encode("sales:s3cret")) {
                        s.write_all(b"HTTP/1.1 407 Proxy Authentication Required\r\n\r\n").await.unwrap();
                        continue;
                    }
                    s.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n").await.unwrap();
                }
                s.write_all(b"hello").await.unwrap();
            }
        });
        port
    }

    #[tokio::test]
    async fn a_proxy_may_speak_ipv6_or_tls() {
        use tokio_rustls::rustls::pki_types::pem::PemObject;
        use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};

        async fn carries(mut line: impl AsyncRead + AsyncWrite + Unpin) {
            let mut ask = Vec::new();
            while !ask.ends_with(b"\r\n\r\n") {
                ask.push(line.read_u8().await.unwrap());
            }
            assert!(ask.starts_with(b"CONNECT web.example.com:443 HTTP/1.1\r\n"));
            line.write_all(b"HTTP/1.1 200 Connection established\r\n\r\nhello").await.unwrap();
            line.flush().await.unwrap();
        }
        let hears = async |proxy: String, tls: ClientConfig| {
            let mut stream = Proxy::parse(&proxy).unwrap().tunnel(tls, "web.example.com", 443).await.unwrap();
            let mut hello = [0u8; 5];
            stream.read_exact(&mut hello).await.unwrap();
            assert_eq!(&hello, b"hello", "{proxy}");
        };

        let listener = TcpListener::bind("[::1]:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move { carries(listener.accept().await.unwrap().0).await });
        hears(format!("http://[::1]:{port}"), crate::tls::trusting()).await;

        let dir = tempfile::tempdir().unwrap();
        let make = "req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 2 -keyout own.key -out own.pem \
                    -subj /CN=localhost -addext subjectAltName=DNS:localhost -addext basicConstraints=critical,CA:FALSE";
        let made = std::process::Command::new("openssl").current_dir(dir.path()).args(make.split_whitespace()).output();
        assert!(made.unwrap().status.success());
        let certificate = CertificateDer::from_pem_file(dir.path().join("own.pem")).unwrap();
        let secret = PrivateKeyDer::from_pem_file(dir.path().join("own.key")).unwrap();
        let provider = tokio_rustls::rustls::crypto::aws_lc_rs::default_provider();
        let config = tokio_rustls::rustls::ServerConfig::builder_with_provider(Arc::new(provider));
        let config = config.with_safe_default_protocol_versions().unwrap().with_no_client_auth();
        let config = config.with_single_cert(vec![certificate.clone()], secret).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let tls = tokio_rustls::TlsAcceptor::from(Arc::new(config));
        tokio::spawn(async move { carries(tls.accept(listener.accept().await.unwrap().0).await.unwrap()).await });
        hears(format!("https://localhost:{port}"), crate::tls::trusting_only(vec![certificate])).await;
    }

    #[tokio::test]
    async fn a_silent_proxy_is_given_up() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let way = Proxy::parse(&format!("socks5://127.0.0.1:{}", listener.local_addr().unwrap().port())).unwrap();
        // It takes the connection and never says a word.
        let asked = way.dial("web.example.com", 443);
        let answer = tokio::time::timeout(PATIENCE * 5, asked).await.expect("it is given up in time");
        assert!(answer.err().unwrap().to_string().contains("says nothing"));
    }

    #[tokio::test]
    async fn both_kinds_of_proxy_carry_the_connection() {
        for (scheme, socks) in [("http", false), ("socks5", true)] {
            let port = proxy(socks).await;
            let way = Proxy::parse(&format!("{scheme}://sales:s3cret@127.0.0.1:{port}")).unwrap();
            let mut stream = way.tunnel(crate::tls::trusting(), "web.example.com", 443).await.unwrap();
            let mut hello = [0u8; 5];
            stream.read_exact(&mut hello).await.unwrap();
            assert_eq!(&hello, b"hello", "{scheme}");
            let wrong = Proxy::parse(&format!("{scheme}://sales:wrong1@127.0.0.1:{port}")).unwrap();
            let refused = wrong.tunnel(crate::tls::trusting(), "web.example.com", 443).await.err().unwrap().to_string();
            assert!(refused.contains("another name or password"), "{scheme}: {refused}");
        }
    }
}
