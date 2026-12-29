use crate::acme::{Identifier, LETS_ENCRYPT_PRODUCTION_DIRECTORY, LETS_ENCRYPT_STAGING_DIRECTORY};
use crate::caches::{BoxedErrCache, CompositeCache, NoCache};
use crate::UseChallenge::TlsAlpn01;
use crate::{AccountCache, Cache, CertCache};
use crate::{AcmeState, Incoming};
use core::fmt;
use futures::{AsyncRead, AsyncWrite, Stream};
#[cfg(feature = "webpki-roots")]
use futures_rustls::pki_types::TrustAnchor;
#[cfg(any(doc, feature = "webpki-roots"))]
use futures_rustls::rustls::crypto::CryptoProvider;
use futures_rustls::rustls::ClientConfig;
#[cfg(feature = "webpki-roots")]
use futures_rustls::rustls::RootCertStore;
use std::convert::Infallible;
use std::fmt::Debug;
use std::str::FromStr;
use std::sync::Arc;
use thiserror::Error;

/// End-entity certificate private key algorithm.
#[non_exhaustive]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum KeyType {
    EcdsaP256,
    #[default]
    EcdsaP384,
    Rsa2048,
    Rsa3072,
    Rsa4096,
    MlDsa44,
}

impl KeyType {
    pub(crate) const ALL: [Self; 6] = [
        Self::EcdsaP256,
        Self::EcdsaP384,
        Self::Rsa2048,
        Self::Rsa3072,
        Self::Rsa4096,
        Self::MlDsa44,
    ];

    /// Stable lowercase ASCII identifier suitable for cache keys, logs, and metrics.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EcdsaP256 => "ecdsa-p256",
            Self::EcdsaP384 => "ecdsa-p384",
            Self::Rsa2048 => "rsa-2048",
            Self::Rsa3072 => "rsa-3072",
            Self::Rsa4096 => "rsa-4096",
            Self::MlDsa44 => "ml-dsa-44",
        }
    }

    pub(crate) fn generate_key_pair(self) -> Result<rcgen::KeyPair, rcgen::Error> {
        match self {
            Self::EcdsaP256 => rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256),
            Self::EcdsaP384 => rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P384_SHA384),
            Self::Rsa2048 => rcgen::KeyPair::generate_rsa_for(&rcgen::PKCS_RSA_SHA256, rcgen::RsaKeySize::_2048),
            Self::Rsa3072 => rcgen::KeyPair::generate_rsa_for(&rcgen::PKCS_RSA_SHA256, rcgen::RsaKeySize::_3072),
            Self::Rsa4096 => rcgen::KeyPair::generate_rsa_for(&rcgen::PKCS_RSA_SHA256, rcgen::RsaKeySize::_4096),
            Self::MlDsa44 => rcgen::KeyPair::generate_for(&rcgen::PKCS_ML_DSA_44),
        }
    }
}

impl fmt::Display for KeyType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Error returned when parsing a [KeyType] or [CertType] from a string.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("unknown key type or invalid cert type {0:?}")]
pub struct ParseKeyTypeError(String);

impl FromStr for KeyType {
    type Err = ParseKeyTypeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kt| kt.as_str() == s)
            .ok_or_else(|| ParseKeyTypeError(s.to_owned()))
    }
}

/// Certificate type (`KeyType` and optional ACME profile) configured in [AcmeConfig::certs].
///
/// Displays and parses as `<key_type>[:<profile>]` (for example `"ecdsa-p384"` or
/// `"rsa-3072:shortlived"`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CertType {
    pub key_type: KeyType,
    pub profile: Option<String>,
}

impl CertType {
    #[must_use]
    pub const fn new(key_type: KeyType) -> Self {
        Self { key_type, profile: None }
    }

    #[must_use]
    pub fn with_profile(mut self, profile: impl Into<String>) -> Self {
        self.profile = Some(profile.into());
        self
    }
}

impl From<KeyType> for CertType {
    fn from(key_type: KeyType) -> Self {
        Self::new(key_type)
    }
}

impl fmt::Display for CertType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { key_type, profile } = self;
        match profile {
            Some(profile) => write!(f, "{key_type}:{profile}"),
            None => write!(f, "{key_type}"),
        }
    }
}

impl FromStr for CertType {
    type Err = ParseKeyTypeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_once(':') {
            Some((key_type, profile)) if !profile.is_empty() => Ok(Self::new(key_type.parse()?).with_profile(profile)),
            Some(_) | None => Ok(Self::new(s.parse()?)),
        }
    }
}

fn normalize_identifier(s: &str) -> String {
    Identifier::parse(s).to_string()
}

#[cfg(feature = "webpki-roots")]
fn default_crypto_provider() -> Arc<CryptoProvider> {
    if let Some(provider) = CryptoProvider::get_default() {
        return provider.clone();
    }
    #[cfg(feature = "aws-lc-rs")]
    {
        Arc::new(futures_rustls::rustls::crypto::aws_lc_rs::default_provider())
    }
    #[cfg(not(feature = "aws-lc-rs"))]
    {
        panic!(
            "no process-level rustls CryptoProvider installed and the `aws-lc-rs` feature is disabled; \
             call `CryptoProvider::install_default()`, `AcmeConfig::new_with_provider()`, or `AcmeConfig::new_with_client_config()`"
        );
    }
}

/// Configuration for an ACME resolver.
///
/// The type parameters represent the error types for the certificate cache and account cache.
pub struct AcmeConfig<EC: Debug, EA: Debug = EC> {
    pub(crate) client_config: Arc<ClientConfig>,
    pub(crate) directory_url: String,
    pub(crate) domains: Vec<String>,
    pub(crate) contact: Vec<String>,
    pub(crate) cache: Box<dyn Cache<EC = EC, EA = EA>>,
    pub(crate) challenge_type: UseChallenge,
    pub(crate) certs: Vec<CertType>,
}

pub enum UseChallenge {
    Http01,
    TlsAlpn01,
}

impl AcmeConfig<Infallible, Infallible> {
    /// Creates a new [AcmeConfig] instance with Web PKI root certificates.
    ///
    /// Uses the process-default [CryptoProvider] installed via [CryptoProvider::install_default]
    /// if present, otherwise falls back to `aws-lc-rs` when the `aws-lc-rs` Cargo feature is enabled.
    ///
    /// The new [AcmeConfig] instance will initially have no cache, and its type parameters for
    /// error types will be `Infallible` since the cache cannot return an error. The methods to set
    /// a cache will change the error types to match those returned by the supplied cache.
    ///
    /// ```rust,no_run
    /// # use rustls_acme::AcmeConfig;
    /// use rustls_acme::caches::DirCache;
    /// let config = AcmeConfig::new(["example.com"]).cache(DirCache::new("./rustls_acme_cache"));
    /// ```
    ///
    /// Due to limited support for type parameter inference in Rust (see
    /// [RFC213](https://github.com/rust-lang/rfcs/blob/master/text/0213-defaulted-type-params.md)),
    /// [AcmeConfig::new] is not (yet) generic over the [AcmeConfig]'s type parameters.
    /// An uncached instance of [AcmeConfig] with particular type parameters can be created using
    /// [NoCache].
    ///
    /// ```rust,no_run
    /// # use rustls_acme::AcmeConfig;
    /// use rustls_acme::caches::NoCache;
    /// # type EC = std::io::Error;
    /// # type EA = EC;
    /// let config: AcmeConfig<EC, EA> = AcmeConfig::new(["example.com"]).cache(NoCache::default());
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if the `aws-lc-rs` feature is disabled and no process-default [CryptoProvider] has
    /// been installed. Use [AcmeConfig::new_with_provider] or [AcmeConfig::new_with_client_config]
    /// to pass an explicit provider without installing a process default.
    #[cfg(feature = "webpki-roots")]
    pub fn new(domains: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        Self::new_with_provider(domains, default_crypto_provider())
    }

    /// Same as [AcmeConfig::new], with a specific [CryptoProvider] (used for ACME API calls,
    /// certificate key loading, and default server TLS configs).
    ///
    /// To omit the default `aws-lc-rs` `rustls` provider feature, depend on `rustls-acme` with
    /// `default-features = false, features = ["tls12", "webpki-roots"]`.
    #[cfg(feature = "webpki-roots")]
    pub fn new_with_provider(domains: impl IntoIterator<Item = impl AsRef<str>>, provider: Arc<CryptoProvider>) -> Self {
        let mut root_store = RootCertStore::empty();
        root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().map(|ta| {
            let ta = ta.to_owned();
            TrustAnchor {
                subject: ta.subject,
                subject_public_key_info: ta.subject_public_key_info,
                name_constraints: ta.name_constraints,
            }
        }));
        let client_config = Arc::new(
            ClientConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .unwrap()
                .with_root_certificates(root_store)
                .with_no_client_auth(),
        );
        Self::new_with_client_config(domains, client_config)
    }

    /// Creates a new [AcmeConfig] instance with the provided TLS configuration client.
    ///
    /// The new [AcmeConfig] instance will initially have no cache, and its type parameters for
    /// error types will be `Infallible` since the cache cannot return an error. The methods to set
    /// a cache will change the error types to match those returned by the supplied cache.
    ///
    /// ```rust
    /// # use rustls_acme::AcmeConfig;
    /// use std::sync::Arc;
    /// use futures_rustls::rustls::ClientConfig;
    /// use rustls_acme::caches::DirCache;
    /// # use futures_rustls::rustls::{crypto::CryptoProvider, RootCertStore};
    /// # fn call(provider: Arc<CryptoProvider>, root_store: RootCertStore) {
    /// let client_config = Arc::new(
    ///     ClientConfig::builder_with_provider(provider)
    ///         .with_safe_default_protocol_versions()
    ///         .unwrap()
    ///         .with_root_certificates(root_store)
    ///         .with_no_client_auth(),
    /// );
    /// let config = AcmeConfig::new_with_client_config(["example.com"], client_config)
    ///     .cache(DirCache::new("./rustls_acme_cache"));
    /// # }
    /// ```
    ///
    /// Due to limited support for type parameter inference in Rust (see
    /// [RFC213](https://github.com/rust-lang/rfcs/blob/master/text/0213-defaulted-type-params.md)),
    /// [AcmeConfig::new_with_client_config] is not (yet) generic over the [AcmeConfig]'s type parameters.
    /// An uncached instance of [AcmeConfig] with particular type parameters can be created using
    /// [NoCache].
    ///
    /// ```rust
    /// # use rustls_acme::AcmeConfig;
    /// # use std::sync::Arc;
    /// # use futures_rustls::rustls::ClientConfig;
    /// use rustls_acme::caches::NoCache;
    /// # type EC = std::io::Error;
    /// # type EA = EC;
    /// # fn call(client_config: Arc<ClientConfig>) {
    /// let config: AcmeConfig<EC, EA> = AcmeConfig::new_with_client_config(["example.com"], client_config)
    ///     .cache(NoCache::default());
    /// # }
    /// ```
    pub fn new_with_client_config(domains: impl IntoIterator<Item = impl AsRef<str>>, client_config: Arc<ClientConfig>) -> Self {
        AcmeConfig {
            client_config,
            directory_url: LETS_ENCRYPT_STAGING_DIRECTORY.into(),
            domains: domains.into_iter().map(|s| normalize_identifier(s.as_ref())).collect(),
            contact: vec![],
            cache: Box::new(NoCache::default()),
            challenge_type: TlsAlpn01,
            certs: vec![CertType::default()],
        }
    }
}

impl<EC: 'static + Debug, EA: 'static + Debug> AcmeConfig<EC, EA> {
    /// Set custom `rustls::ClientConfig` for ACME API calls (its [CryptoProvider] is also used
    /// to load certificate keys and build default server TLS configs).
    pub fn client_tls_config(mut self, client_config: Arc<ClientConfig>) -> Self {
        self.client_config = client_config;
        self
    }
    pub fn directory(mut self, directory_url: impl AsRef<str>) -> Self {
        self.directory_url = directory_url.as_ref().into();
        self
    }
    pub fn directory_lets_encrypt(mut self, production: bool) -> Self {
        self.directory_url = match production {
            true => LETS_ENCRYPT_PRODUCTION_DIRECTORY,
            false => LETS_ENCRYPT_STAGING_DIRECTORY,
        }
        .into();
        self
    }
    pub fn domains(mut self, domains: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.domains = domains.into_iter().map(|s| normalize_identifier(s.as_ref())).collect();
        self
    }
    pub fn domains_push(mut self, domain: impl AsRef<str>) -> Self {
        self.domains.push(normalize_identifier(domain.as_ref()));
        self
    }

    /// Configure the [CertType]s (`KeyType` and optional ACME profile) to acquire and serve,
    /// in descending preference order.
    ///
    /// Defaults to `[CertType::default()]` (`KeyType::EcdsaP384` with the CA's default profile,
    /// omitting `"profile"` in `newOrder`).
    ///
    /// - Multiple entries (for example
    ///   `[CertType::new(KeyType::EcdsaP384), CertType::new(KeyType::Rsa3072)]`)
    ///   are ordered sequentially and stored under separate cache entries. Incoming handshakes
    ///   select the first matching unexpired certificate, falling back to an expired matching
    ///   certificate only if all matching certificates are expired.
    /// - Duplicate [CertType] entries are deduplicated preserving first-seen order.
    /// - Passing an empty list (`.certs([])`) disables certificate acquisition and leaves the
    ///   resolver empty so client TLS handshakes fail.
    /// - All identifiers configured via `domains` share one certificate per [CertType]. On Let's
    ///   Encrypt, IPv4/IPv6 identifiers require `"shortlived"` on every configured [CertType]
    ///   (for example `.certs([CertType::default().with_profile("shortlived")])`).
    /// - Certificates valid for under 10 days renew with 1/2 of their lifetime remaining (1/3
    ///   otherwise). Let's Encrypt issues at most 5 certificates per 7 days for the same set of
    ///   identifiers, so keep total `"shortlived"` certificates per identifier set `<= 2` across
    ///   all configured [CertType]s and running replicas (replicas renew independently even with
    ///   a shared cache).
    /// - `KeyType::MlDsa44` (Let's Encrypt Staging `"mtcshortlived"`) uses signature-scheme list
    ///   order prior to TLS `trust_anchors` support in `rustls`: clients advertising `ML_DSA_44`
    ///   without trusting an MTC root will select `MlDsa44` if it is listed ahead of a classical
    ///   certificate.
    pub fn certs(mut self, certs: impl IntoIterator<Item = CertType>) -> Self {
        let mut deduped: Vec<CertType> = Vec::new();
        for cert_type in certs {
            if !deduped.contains(&cert_type) {
                deduped.push(cert_type);
            }
        }
        self.certs = deduped;
        self
    }

    /// Provide a list of contacts for the account.
    ///
    /// Note that email addresses must include a `mailto:` prefix.
    pub fn contact(mut self, contact: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.contact = contact.into_iter().map(|s| s.as_ref().into()).collect();
        self
    }

    /// Provide a contact for the account.
    ///
    /// Note that an email address must include a `mailto:` prefix.
    pub fn contact_push(mut self, contact: impl AsRef<str>) -> Self {
        self.contact.push(contact.as_ref().into());
        self
    }

    pub fn cache<C: 'static + Cache>(self, cache: C) -> AcmeConfig<C::EC, C::EA> {
        AcmeConfig {
            client_config: self.client_config,
            directory_url: self.directory_url,
            domains: self.domains,
            contact: self.contact,
            cache: Box::new(cache),
            challenge_type: self.challenge_type,
            certs: self.certs,
        }
    }
    pub fn cache_compose<CC: 'static + CertCache, CA: 'static + AccountCache>(self, cert_cache: CC, account_cache: CA) -> AcmeConfig<CC::EC, CA::EA> {
        self.cache(CompositeCache::new(cert_cache, account_cache))
    }
    pub fn cache_with_boxed_err<C: 'static + Cache>(self, cache: C) -> AcmeConfig<Box<dyn Debug>> {
        self.cache(BoxedErrCache::new(cache))
    }
    pub fn cache_option<C: 'static + Cache>(self, cache: Option<C>) -> AcmeConfig<C::EC, C::EA> {
        match cache {
            Some(cache) => self.cache(cache),
            None => self.cache(NoCache::<C::EC, C::EA>::default()),
        }
    }
    pub fn challenge_type(mut self, challenge_type: UseChallenge) -> Self {
        self.challenge_type = challenge_type;
        self
    }
    pub fn state(self) -> AcmeState<EC, EA> {
        AcmeState::new(self)
    }
    /// Turn a stream of TCP connections into a stream of TLS connections.
    ///
    /// Specify supported protocol names in `alpn_protocols`, most preferred first. If empty (`Vec::new()`), we don't do ALPN.
    pub fn incoming<TCP: AsyncRead + AsyncWrite + Unpin, ETCP, ITCP: Stream<Item = Result<TCP, ETCP>> + Unpin>(
        self,
        tcp_incoming: ITCP,
        alpn_protocols: Vec<Vec<u8>>,
    ) -> Incoming<TCP, ETCP, ITCP, EC, EA> {
        self.state().incoming(tcp_incoming, alpn_protocols)
    }
    #[cfg(feature = "tokio")]
    /// Tokio compatible wrapper for [Self::incoming].
    pub fn tokio_incoming<
        TokioTCP: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
        ETCP,
        TokioITCP: Stream<Item = Result<TokioTCP, ETCP>> + Unpin,
    >(
        self,
        tcp_incoming: TokioITCP,
        alpn_protocols: Vec<Vec<u8>>,
    ) -> crate::tokio::TokioIncoming<
        tokio_util::compat::Compat<TokioTCP>,
        ETCP,
        crate::tokio::TokioIncomingTcpWrapper<TokioTCP, ETCP, TokioITCP>,
        EC,
        EA,
    > {
        self.state().tokio_incoming(tcp_incoming, alpn_protocols)
    }
}

impl<EC: 'static + Debug, EA: 'static + Debug> fmt::Debug for AcmeConfig<EC, EA> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AcmeConfig")
            .field("directory", &self.directory_url)
            .field("domains", &self.domains)
            .field("contact", &self.contact)
            .field("certs", &self.certs)
            .finish_non_exhaustive()
    }
}

#[cfg(all(test, feature = "webpki-roots", feature = "aws-lc-rs"))]
mod tests {
    use super::{AcmeConfig, CertType, KeyType};

    #[test]
    fn key_type_default_and_slugs_round_trip() {
        assert_eq!(KeyType::default(), KeyType::EcdsaP384);
        assert_eq!(KeyType::EcdsaP256.as_str(), "ecdsa-p256");
        assert_eq!(KeyType::EcdsaP384.as_str(), "ecdsa-p384");
        assert_eq!(KeyType::Rsa2048.as_str(), "rsa-2048");
        assert_eq!(KeyType::Rsa3072.as_str(), "rsa-3072");
        assert_eq!(KeyType::Rsa4096.as_str(), "rsa-4096");
        assert_eq!(KeyType::MlDsa44.as_str(), "ml-dsa-44");
        for kt in KeyType::ALL {
            assert_eq!(kt.as_str().parse::<KeyType>(), Ok(kt));
        }
        assert!("unknown".parse::<KeyType>().is_err());
        assert!(":shortlived".parse::<CertType>().is_err());
        assert!("ecdsa-p384:".parse::<CertType>().is_err());
    }

    #[test]
    fn config_preserves_domain_order_and_dedups_cert_types() {
        let cfg = AcmeConfig::new(["B.Example.com", "2001:0db8::0001", "A.Example.com"])
            .domains_push("192.0.2.1")
            .certs([
                CertType::new(KeyType::EcdsaP384).with_profile("shortlived"),
                KeyType::Rsa3072.into(),
                "ecdsa-p384:shortlived".parse().unwrap(),
                CertType::default(),
            ]);
        assert_eq!(cfg.domains, vec!["b.example.com", "2001:db8::1", "a.example.com", "192.0.2.1"]);
        assert_eq!(
            cfg.certs,
            vec![
                CertType::new(KeyType::EcdsaP384).with_profile("shortlived"),
                CertType::new(KeyType::Rsa3072),
                CertType::new(KeyType::EcdsaP384),
            ]
        );
        assert_eq!(cfg.certs[0].to_string(), "ecdsa-p384:shortlived");
        assert_eq!(cfg.certs[1].to_string(), "rsa-3072");
        assert_eq!(cfg.certs[0].to_string().parse::<CertType>(), Ok(cfg.certs[0].clone()));
        assert_eq!(cfg.certs[1].to_string().parse::<CertType>(), Ok(cfg.certs[1].clone()));
    }
}
