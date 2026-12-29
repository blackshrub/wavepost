//! HTTPS without a proxy in front. `WAVEPOST_HTTPS` names the server, and WavePost gets and renews the certificate itself.
//! Or `WAVEPOST_TLS_CERT` and `WAVEPOST_TLS_KEY` name a certificate and its key. A renewed one is taken without a restart, so
//! the files of certbot or acme.sh are named once and forgotten.

use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail, ensure};
use futures_util::StreamExt;
use parking_lot::RwLock;
use rustls_acme::acme::ACME_TLS_ALPN_NAME;
use rustls_acme::caches::DirCache;
use rustls_acme::{AcmeConfig, CertEventError, CertEventOk, CertType, EventError, EventOk, OrderError};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::{TlsAcceptor, server::TlsStream};

/// How long a visitor may take to begin.
const PATIENCE: Duration = Duration::from_secs(10);
/// So many may begin at the same time. The next ones wait in the queue of the system.
const WAITING: usize = 256;

/// The two files.
#[derive(Debug, Clone)]
pub struct Files {
    pub certificate: PathBuf,
    pub key: PathBuf,
}

impl Files {
    fn read(&self) -> Result<ServerConfig> {
        let place = self.certificate.display();
        let chain = CertificateDer::pem_file_iter(&self.certificate).and_then(Iterator::collect::<Result<Vec<_>, _>>);
        let chain =
            chain.map_err(|e| anyhow::anyhow!("WAVEPOST_TLS_CERT names {place}, and that cannot be read: {e}"))?;
        let key = PrivateKeyDer::from_pem_file(&self.key).map_err(|e| {
            anyhow::anyhow!("WAVEPOST_TLS_KEY names {}, and that cannot be read: {e}", self.key.display())
        })?;
        crate::tls::serving(chain, key)
            .with_context(|| format!("The certificate in {place} and the key do not work together"))
    }

    fn changed(&self) -> [Option<SystemTime>; 2] {
        [&self.certificate, &self.key].map(|file| std::fs::metadata(file).and_then(|m| m.modified()).ok())
    }
}

const YES: &str = "yes";

/// A certificate that WavePost gets itself, from Let's Encrypt or another authority that speaks ACME.
#[derive(Debug, Clone, PartialEq)]
pub struct Own {
    /// What the visitor writes: one or more names, or the address of the server itself.
    pub names: Vec<String>,
    /// The authority, when it is not Let's Encrypt.
    pub authority: Option<String>,
}

/// The address that this server opened with a certificate of its own, and how far that is.
static OPEN: OnceLock<(String, watch::Receiver<Step>)> = OnceLock::new();

pub fn open() -> Option<(String, Step)> {
    OPEN.get().map(|(address, step)| (address.clone(), step.borrow().clone()))
}

/// How far the first certificate is.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Asked,
    Here,
    /// Why there is none yet. It is asked for again all the time.
    Missing(String),
}

impl Own {
    /// What somebody wrote. `yes` stands for the address that the internet sees, which [`Own::found`] looks up.
    pub fn read(text: &str, authority: Option<String>) -> Result<Self> {
        let mut names = Vec::new();
        for one in text.split(',').map(str::trim).filter(|one| !one.is_empty()) {
            let one = one.to_ascii_lowercase();
            let name = one.trim_start_matches("https://").trim_end_matches('/').trim_matches(['[', ']']);
            names.push(name.to_owned());
        }
        for name in names.iter().filter(|name| *name != YES) {
            let address = name.parse::<IpAddr>();
            ensure!(
                address.is_ok() || name.contains('.') && !name.contains(['/', ':', ' ', '*']),
                "WAVEPOST_HTTPS holds the name people open, such as wa.example.com, or the address of this server. {name} is neither."
            );
            if authority.is_none() && address.is_ok_and(|address| !is_public(address)) {
                bail!(
                    "WAVEPOST_HTTPS names {name}, an address inside a network. Let's Encrypt gives a certificate for public ones."
                );
            }
        }
        ensure!(!names.is_empty(), "WAVEPOST_HTTPS is empty.");
        Ok(Self { names, authority })
    }

    pub async fn found(mut self) -> Result<Self> {
        for name in self.names.iter_mut().filter(|name| *name == YES) {
            *name = seen_from_outside().await?;
        }
        Ok(self)
    }

    /// The address to open.
    pub fn address(&self, port: u16) -> String {
        let name = &self.names[0];
        let name = if name.contains(':') { format!("[{name}]") } else { name.clone() };
        if port == 443 { format!("https://{name}") } else { format!("https://{name}:{port}") }
    }

    /// Gets the certificate and renews it for as long as the program runs. The account and the certificate stay in the folder,
    /// so that a restart asks for nothing.
    fn keep(self, folder: PathBuf) -> (ServerConfig, watch::Receiver<Step>) {
        // Only this kind is given for an address without a name. It lives for six days and is renewed after three.
        let brief = self.names.iter().any(|name| name.parse::<IpAddr>().is_ok());
        let kind = if brief { CertType::default().with_profile("shortlived") } else { CertType::default() };
        let mut wish = AcmeConfig::new_with_client_config(&self.names, Arc::new(crate::tls::trusting())).certs([kind]);
        wish = match &self.authority {
            Some(address) => wish.directory(address),
            None => wish.directory_lets_encrypt(true),
        };
        let mut news = wish.cache(DirCache::new(folder)).state();
        let config = crate::tls::choosing(news.resolver(), ACME_TLS_ALPN_NAME);
        let (tell, step) = watch::channel(Step::Asked);
        let name = self.names.join(", ");
        tokio::spawn(async move {
            while let Some(event) = news.next().await {
                match event {
                    Ok(EventOk::Cert(_, CertEventOk::DeployedCachedCert)) => _ = tell.send(Step::Here),
                    Ok(EventOk::Cert(_, CertEventOk::DeployedNewCert)) => {
                        tracing::info!("There is a new certificate for {name}.");
                        let _ = tell.send(Step::Here);
                    }
                    Ok(_) => {}
                    Err(EventError::Cert(_, CertEventError::Order(why))) => {
                        let why = reason(&why);
                        if *tell.borrow() == Step::Here {
                            tracing::warn!("The certificate for {name} was not renewed yet, and is tried again: {why}");
                        } else {
                            let _ = tell.send(Step::Missing(why));
                        }
                    }
                    Err(e) => tracing::warn!("The certificate for {name}: {e}"),
                }
            }
        });
        (config, step)
    }
}

/// Nothing is sent. The system only says which of its addresses it would take.
pub fn address_in_network() -> Option<IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    Some(socket.local_addr().ok()?.ip())
}

fn is_public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(a) => {
            let shared = a.octets()[0] == 100 && a.octets()[1] & 0xc0 == 64;
            !(a.is_private() || a.is_loopback() || a.is_link_local() || a.is_unspecified() || shared)
        }
        IpAddr::V6(a) => a.segments()[0] & 0xe000 == 0x2000,
    }
}

/// The public address of this server. Behind the network of a cloud it does not know that itself, so somebody outside has to
/// say it.
pub async fn seen_from_outside() -> Result<String> {
    if let Some(own) = address_in_network().filter(|own| is_public(*own)) {
        return Ok(own.to_string());
    }
    let ask = async {
        let client = crate::tls::client(crate::tls::trusting()).timeout(Duration::from_secs(10)).build()?;
        let text = client.get("https://1.1.1.1/cdn-cgi/trace").send().await?.error_for_status()?.text().await?;
        let found = text.lines().find_map(|line| line.strip_prefix("ip=")).map(str::to_owned);
        found.context("there was no address in the answer")
    };
    ask.await.context("WAVEPOST_HTTPS=yes asks 1.1.1.1 for the public address of this server, and that failed. Write the address or a name instead")
}

/// What the authority itself says went wrong, in its words.
fn reason(why: &OrderError) -> String {
    let said = match why {
        OrderError::BadAuth(asked) => asked.challenges.iter().find_map(|one| one.error.as_ref()?.detail.as_deref()),
        _ => None,
    };
    said.map_or_else(|| why.to_string(), |said| said.trim_end_matches('.').to_owned())
}

/// Whether visitors reach this computer only through something that has to pass them on.
pub fn behind_a_router() -> bool {
    !address_in_network().is_some_and(is_public)
}

/// Takes connections and hands them on once they are encrypted.
pub struct Listener {
    ready: mpsc::Receiver<(TlsStream<TcpStream>, SocketAddr)>,
    place: SocketAddr,
}

impl Listener {
    /// With a certificate that WavePost gets itself.
    pub fn own(socket: TcpListener, own: Own, folder: PathBuf) -> Result<(Self, watch::Receiver<Step>)> {
        let address = own.address(socket.local_addr()?.port());
        let (config, step) = own.keep(folder);
        let _ = OPEN.set((address, step.clone()));
        Ok((Self::with(socket, Arc::new(RwLock::new(Arc::new(config))))?, step))
    }

    pub fn new(socket: TcpListener, files: Files, look_every: Duration) -> Result<Self> {
        let mut seen = files.changed();
        let config = Arc::new(RwLock::new(Arc::new(files.read()?)));
        let current = config.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(look_every).await;
                let now = files.changed();
                if now == seen {
                    continue;
                }
                seen = now;
                match files.read() {
                    Ok(new) => {
                        *config.write() = Arc::new(new);
                        tracing::info!("The renewed certificate is in use.");
                    }
                    // Two files change one after the other, and in between they do not belong together.
                    Err(e) => {
                        tracing::warn!("The certificate changed and cannot be used. The one before it stays: {e:#}")
                    }
                }
            }
        });
        Self::with(socket, current)
    }

    fn with(socket: TcpListener, current: Arc<RwLock<Arc<ServerConfig>>>) -> Result<Self> {
        let place = socket.local_addr()?;
        let (to, ready) = mpsc::channel(WAITING);
        tokio::spawn(async move {
            while let Ok(room) = to.clone().reserve_owned().await {
                let (line, from) = next(&socket).await;
                let tls = TlsAcceptor::from(current.read().clone());
                tokio::spawn(async move {
                    if let Ok(Some(line)) = tokio::time::timeout(PATIENCE, begin(tls, line)).await {
                        room.send((line, from));
                    }
                });
            }
        });
        Ok(Self { ready, place })
    }
}

/// Waits out what makes `accept` fail, such as too many open files.
async fn next(socket: &TcpListener) -> (TcpStream, SocketAddr) {
    loop {
        match socket.accept().await {
            Ok(found) => return found,
            Err(e) => {
                tracing::warn!(error = %e, "a connection could not be taken");
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

async fn begin(tls: TlsAcceptor, mut line: TcpStream) -> Option<TlsStream<TcpStream>> {
    let _ = line.set_nodelay(true);
    let mut first = [0u8; 1];
    line.peek(&mut first).await.ok()?;
    // 22 begins every TLS connection. A letter is somebody who wrote http:// in front of the address.
    if first[0].is_ascii_uppercase() {
        let words = "This address speaks HTTPS. Write https:// in front of it.\n";
        let answer = format!(
            "HTTP/1.1 400 Bad Request\r\ncontent-type: text/plain\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{words}",
            words.len()
        );
        let _ = line.write_all(answer.as_bytes()).await;
        let _ = line.shutdown().await;
        // What the visitor still sends is read, else the system may throw the answer away.
        let _ = tokio::io::copy(&mut line, &mut tokio::io::sink()).await;
        return None;
    }
    let mut line = tls.accept(line).await.ok()?;
    if line.get_ref().1.alpn_protocol() == Some(ACME_TLS_ALPN_NAME) {
        // The authority looked at the certificate for its question. It asks nothing more.
        let _ = line.shutdown().await;
        return None;
    }
    Some(line)
}

impl axum::serve::Listener for Listener {
    type Io = TlsStream<TcpStream>;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, SocketAddr) {
        match self.ready.recv().await {
            Some(found) => found,
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> std::io::Result<SocketAddr> {
        Ok(self.place)
    }
}

/// The address of a visitor, whichever way they came.
#[derive(Debug, Clone, Copy)]
pub struct Visitor(pub SocketAddr);

impl axum::extract::connect_info::Connected<axum::serve::IncomingStream<'_, TcpListener>> for Visitor {
    fn connect_info(line: axum::serve::IncomingStream<'_, TcpListener>) -> Self {
        Self(*line.remote_addr())
    }
}

impl axum::extract::connect_info::Connected<axum::serve::IncomingStream<'_, Listener>> for Visitor {
    fn connect_info(line: axum::serve::IncomingStream<'_, Listener>) -> Self {
        Self(*line.remote_addr())
    }
}

/// Behind this listener every request came over HTTPS. What it says itself about that does not count.
pub fn told(app: axum::Router) -> axum::Router {
    app.layer(axum::middleware::map_request(async |mut request: axum::extract::Request| {
        request.headers_mut().insert("x-forwarded-proto", axum::http::HeaderValue::from_static("https"));
        request
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_certificate_says_why_in_the_words_of_the_authority() {
        let asked = r#"{"status":"invalid","identifier":{"type":"ip","value":"203.0.113.5"},"challenges":[
            {"type":"http-01","url":"https://ca.example/1"},{"type":"tls-alpn-01","url":"https://ca.example/2",
            "error":{"type":"urn:ietf:params:acme:error:connection","detail":"203.0.113.5: Connection refused."}}]}"#;
        assert_eq!(
            reason(&OrderError::BadAuth(serde_json::from_str(asked).unwrap())),
            "203.0.113.5: Connection refused"
        );
        assert!(reason(&OrderError::TooManyAttemptsAuth("wa.example.com".into())).contains("wa.example.com"));
    }

    #[test]
    fn a_name_or_a_public_address_gets_a_certificate() {
        let read = |text: &'static str| Own::read(text, None);
        assert_eq!(read(" https://WA.example.com/ ").unwrap().names, ["wa.example.com"]);
        assert_eq!(read("wa.example.com, 203.0.113.5").unwrap().names, ["wa.example.com", "203.0.113.5"]);
        assert_eq!(read("[2001:db8::5]").unwrap().address(443), "https://[2001:db8::5]");
        assert_eq!(read("203.0.113.5").unwrap().address(8443), "https://203.0.113.5:8443");
        for wrong in ["", "localhost", "wa.example.com:443", "*.example.com", "wa.example.com/path"] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
        for inside in ["10.0.0.5", "192.168.1.5", "100.64.0.1", "127.0.0.1", "fd00::1", "::1"] {
            assert!(read(inside).unwrap_err().to_string().contains("inside a network"), "{inside}");
            assert!(Own::read(inside, Some("https://ca.example.com/dir".into())).is_ok(), "{inside}");
        }
    }
}
