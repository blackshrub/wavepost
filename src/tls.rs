//! One TLS setup for every HTTPS client. Reading the certificates of the system took a third of the start when each client
//! did it for itself. Now it happens once, at the first HTTPS request.

use std::sync::{Arc, LazyLock, OnceLock};

use tokio_rustls::rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use tokio_rustls::rustls::crypto::{CryptoProvider, aws_lc_rs, verify_tls12_signature, verify_tls13_signature};
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use tokio_rustls::rustls::server::ResolvesServerCert;
use tokio_rustls::rustls::{ClientConfig, DigitallySignedStruct, Error, RootCertStore, ServerConfig, SignatureScheme};

static PROVIDER: LazyLock<Arc<CryptoProvider>> = LazyLock::new(|| Arc::new(aws_lc_rs::default_provider()));

static TRUSTING: LazyLock<ClientConfig> = LazyLock::new(|| {
    let mut roots = RootCertStore::empty();
    // The system comes first, because a company adds its own certificates there.
    let found = rustls_native_certs::load_native_certs();
    let (added, _) = roots.add_parsable_certificates(found.certs);
    if added == 0 {
        // A container without certificates still has to reach WhatsApp.
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    }
    if let Some(own) = OWN.get() {
        roots.add_parsable_certificates(own.iter().cloned());
    }
    builder().with_root_certificates(roots).with_no_client_auth()
});

static OWN: OnceLock<Vec<CertificateDer<'static>>> = OnceLock::new();

/// Certificates that the owner trusts besides those of the system, from the file in `WAVEPOST_CA_FILE`. Called once, before
/// the first HTTPS request.
pub fn trust(file: &str) -> anyhow::Result<usize> {
    let read = CertificateDer::pem_file_iter(file).and_then(Iterator::collect::<Result<Vec<_>, _>>);
    let own = read.map_err(|e| anyhow::anyhow!("WAVEPOST_CA_FILE names {file}, and that cannot be read: {e}"))?;
    let (good, bad) = RootCertStore::empty().add_parsable_certificates(own.iter().cloned());
    anyhow::ensure!(
        good > 0 && bad == 0,
        "WAVEPOST_CA_FILE names {file}, and that holds no certificate that can be used."
    );
    let _ = OWN.set(own);
    Ok(good)
}

fn builder() -> tokio_rustls::rustls::ConfigBuilder<ClientConfig, tokio_rustls::rustls::WantsVerifier> {
    ClientConfig::builder_with_provider(PROVIDER.clone())
        .with_safe_default_protocol_versions()
        .expect("the provider knows TLS 1.2 and 1.3")
}

/// Accepts the certificates the system trusts.
pub fn trusting() -> ClientConfig {
    TRUSTING.clone()
}

/// Accepts only what these certificates vouch for.
pub fn trusting_only(certificates: Vec<CertificateDer<'static>>) -> ClientConfig {
    let mut roots = RootCertStore::empty();
    roots.add_parsable_certificates(certificates);
    builder().with_root_certificates(roots).with_no_client_auth()
}

/// Shows this certificate to visitors.
pub fn serving(chain: Vec<CertificateDer<'static>>, key: PrivateKeyDer<'static>) -> anyhow::Result<ServerConfig> {
    let config = ServerConfig::builder_with_provider(PROVIDER.clone()).with_safe_default_protocol_versions()?;
    let mut config = config.with_no_client_auth().with_single_cert(chain, key)?;
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(config)
}

/// Shows the certificate that this one chooses, and answers the question of an authority under a protocol of its own.
pub fn choosing(which: Arc<dyn ResolvesServerCert>, question: &[u8]) -> ServerConfig {
    let config = ServerConfig::builder_with_provider(PROVIDER.clone())
        .with_safe_default_protocol_versions()
        .expect("the provider knows TLS 1.2 and 1.3");
    let mut config = config.with_no_client_auth().with_cert_resolver(which);
    config.alpn_protocols = vec![b"http/1.1".to_vec(), question.to_vec()];
    config
}

/// Accepts any certificate. Only for a receiver whose owner asked for it, and for this computer itself.
pub fn accepting_anything() -> ClientConfig {
    builder().dangerous().with_custom_certificate_verifier(Arc::new(Anything)).with_no_client_auth()
}

pub fn client(config: ClientConfig) -> reqwest::ClientBuilder {
    reqwest::Client::builder().tls_backend_preconfigured(config)
}

#[derive(Debug)]
struct Anything;

impl ServerCertVerifier for Anything {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        verify_tls12_signature(message, cert, signed, &PROVIDER.signature_verification_algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        verify_tls13_signature(message, cert, signed, &PROVIDER.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        PROVIDER.signature_verification_algorithms.supported_schemes()
    }
}
