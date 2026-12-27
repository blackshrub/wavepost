//! HTTPS without a proxy in front: `WAVEPOST_TLS_CERT` and `WAVEPOST_TLS_KEY` name the certificate and its key. A renewed one
//! is taken without a restart, so the files of certbot or acme.sh are named once and forgotten.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use parking_lot::RwLock;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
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

/// Takes connections and hands them on once they are encrypted.
pub struct Listener {
    ready: mpsc::Receiver<(TlsStream<TcpStream>, SocketAddr)>,
    place: SocketAddr,
}

impl Listener {
    pub fn new(socket: TcpListener, files: Files, look_every: Duration) -> Result<Self> {
        let mut seen = files.changed();
        let config = Arc::new(RwLock::new(Arc::new(files.read()?)));
        let place = socket.local_addr()?;
        let (to, ready) = mpsc::channel(WAITING);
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
    tls.accept(line).await.ok()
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
