use crate::acceptor::AcmeAcceptor;
use crate::acme::{Account, AcmeError, Auth, AuthStatus, Directory, Order, OrderStatus, ACME_TLS_ALPN_NAME};
use crate::{AcmeConfig, CertType, Incoming, ResolvesServerCertAcme, UseChallenge};
use async_io::Timer;
use blocking::unblock;
use core::fmt;
use futures::future;
use futures::prelude::*;
use futures::stream::{self, BoxStream};
use futures_rustls::pki_types::{CertificateDer as RustlsCertificate, PrivateKeyDer, PrivatePkcs8KeyDer};
use futures_rustls::rustls::crypto::CryptoProvider;
use futures_rustls::rustls::sign::CertifiedKey;
use futures_rustls::rustls::ServerConfig;
use rcgen::{CertificateParams, DistinguishedName};
use std::convert::Infallible;
use std::fmt::Debug;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::{Duration, Instant, SystemTime};
use thiserror::Error;
use x509_parser::parse_x509_certificate;

#[cfg(doc)]
use crate::is_tls_alpn_challenge;
#[cfg(doc)]
use crate::rustls;

struct Slot {
    due: Instant,
    backoff_cnt: usize,
}

enum AccountState {
    Load,
    Generate,
    Ready(Vec<u8>),
}

struct Worker<EC: Debug, EA: Debug> {
    config: Arc<AcmeConfig<EC, EA>>,
    resolver: Arc<ResolvesServerCertAcme>,
    slots: Vec<Slot>,
    next_cache_load: usize,
    pending_cert_store: Option<(usize, Vec<u8>)>,
    account: AccountState,
}

pub struct AcmeState<EC: Debug = Infallible, EA: Debug = EC> {
    config: Arc<AcmeConfig<EC, EA>>,
    resolver: Arc<ResolvesServerCertAcme>,
    events: BoxStream<'static, Event<EC, EA>>,
}

impl<EC: 'static + Debug, EA: 'static + Debug> fmt::Debug for AcmeState<EC, EA> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AcmeState").field("config", &self.config).finish_non_exhaustive()
    }
}

pub type Event<EC, EA> = Result<EventOk, EventError<EC, EA>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventOk {
    Cert(CertType, CertEventOk),
    AccountCacheStore,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CertEventOk {
    DeployedCachedCert,
    DeployedNewCert,
    CacheStore,
}

#[derive(Error, Debug)]
pub enum EventError<EC: Debug, EA: Debug> {
    #[error("cert {0}: {1}")]
    Cert(CertType, CertEventError<EC>),
    #[error("account cache load: {0}")]
    AccountCacheLoad(EA),
    #[error("account cache store: {0}")]
    AccountCacheStore(EA),
}

#[derive(Error, Debug)]
pub enum CertEventError<EC: Debug> {
    #[error("cache load: {0}")]
    CacheLoad(EC),
    #[error("cache store: {0}")]
    CacheStore(EC),
    #[error("cached cert parse: {0}")]
    CachedCertParse(CertParseError),
    #[error("order: {0}")]
    Order(OrderError),
    #[error("new cert parse: {0}")]
    NewCertParse(CertParseError),
}

#[derive(Error, Debug)]
pub enum OrderError {
    #[error("acme error: {0}")]
    Acme(#[from] AcmeError),
    #[error("certificate generation error: {0}")]
    Rcgen(#[from] rcgen::Error),
    #[error("bad order object: {0:?}")]
    BadOrder(Order),
    #[error("bad auth object: {0:?}")]
    BadAuth(Auth),
    #[error("authorization for {0} failed too many times")]
    TooManyAttemptsAuth(String),
    #[error("order status stayed on processing too long")]
    ProcessingTimeout(Order),
}

#[derive(Error, Debug)]
pub enum CertParseError {
    #[error("X509 parsing error: {0}")]
    X509(#[from] x509_parser::nom::Err<x509_parser::error::X509Error>),
    #[error("PEM parsing error: {0}")]
    Pem(#[from] pem::PemError),
    #[error("expected 2 or more pem, got: {0}")]
    TooFewPem(usize),
    #[error("unexpected pem tag: {0:?}")]
    UnexpectedPemTag(String),
    #[error("unsupported or mismatched private key")]
    InvalidPrivateKey,
}

fn renewal_time([not_before, not_after]: [SystemTime; 2]) -> SystemTime {
    let validity = not_after.duration_since(not_before).unwrap_or_default();
    let renew_window = if validity < Duration::from_secs(10 * 86_400) {
        validity / 2
    } else {
        validity / 3
    };
    not_after - renew_window
}

fn parse_cert(pem: &[u8], provider: &CryptoProvider) -> Result<(CertifiedKey, [SystemTime; 2]), CertParseError> {
    let mut pems = pem::parse_many(pem)?;
    if pems.len() < 2 {
        return Err(CertParseError::TooFewPem(pems.len()));
    }
    let key_pem = pems.remove(0);
    if key_pem.tag() != "PRIVATE KEY" {
        return Err(CertParseError::UnexpectedPemTag(key_pem.tag().to_owned()));
    }
    let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pem.into_contents()));
    let Ok(pk) = provider.key_provider.load_private_key(key_der) else {
        return Err(CertParseError::InvalidPrivateKey);
    };
    let mut cert_chain = Vec::with_capacity(pems.len());
    for block in pems {
        if block.tag() != "CERTIFICATE" {
            return Err(CertParseError::UnexpectedPemTag(block.tag().to_owned()));
        }
        cert_chain.push(RustlsCertificate::from(block.into_contents()));
    }
    let (_, cert) = parse_x509_certificate(&cert_chain[0])?;
    if pk.public_key().is_some_and(|spki| spki.as_ref() != cert.public_key().raw) {
        return Err(CertParseError::InvalidPrivateKey);
    }
    let validity = cert.validity();
    let validity = [validity.not_before, validity.not_after].map(|t| SystemTime::UNIX_EPOCH + Duration::from_secs(t.timestamp().max(0) as u64));
    Ok((CertifiedKey::new(cert_chain, pk), validity))
}

impl<EC: 'static + Debug, EA: 'static + Debug> AcmeState<EC, EA> {
    pub(crate) fn server_config(&self, alpn_protocols: Vec<Vec<u8>>) -> Arc<ServerConfig> {
        let provider = self.config.client_config.crypto_provider().clone();
        let mut rustls_config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_cert_resolver(self.resolver());
        rustls_config.alpn_protocols = alpn_protocols;
        Arc::new(rustls_config)
    }

    pub fn incoming<TCP: AsyncRead + AsyncWrite + Unpin, ETCP, ITCP: Stream<Item = Result<TCP, ETCP>> + Unpin>(
        self,
        tcp_incoming: ITCP,
        alpn_protocols: Vec<Vec<u8>>,
    ) -> Incoming<TCP, ETCP, ITCP, EC, EA> {
        #[allow(deprecated)]
        let acceptor = self.acceptor();
        Incoming::new(tcp_incoming, self, acceptor, alpn_protocols)
    }

    #[deprecated(note = "please use high-level API via `AcmeState::incoming()` instead or refer to updated low-level API examples")]
    pub fn acceptor(&self) -> AcmeAcceptor {
        AcmeAcceptor::new(self.challenge_rustls_config())
    }

    #[cfg(feature = "tokio")]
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
        let tcp_incoming = crate::tokio::TokioIncomingTcpWrapper::from(tcp_incoming);
        crate::tokio::TokioIncoming::from(self.incoming(tcp_incoming, alpn_protocols))
    }

    #[cfg(feature = "axum")]
    pub fn axum_acceptor(&self, rustls_config: Arc<ServerConfig>) -> crate::axum::AxumAcceptor {
        #[allow(deprecated)]
        crate::axum::AxumAcceptor::new(self.acceptor(), rustls_config)
    }

    #[cfg(feature = "tower")]
    pub fn http01_challenge_tower_service(&self) -> crate::tower::TowerHttp01ChallengeService {
        crate::tower::TowerHttp01ChallengeService(self.resolver.clone())
    }

    pub fn resolver(&self) -> Arc<ResolvesServerCertAcme> {
        self.resolver.clone()
    }

    /// Creates a [rustls::ServerConfig] for TLS-ALPN-01 challenge connections. Use this if [is_tls_alpn_challenge] returns `true`.
    pub fn challenge_rustls_config(&self) -> Arc<ServerConfig> {
        self.server_config(vec![ACME_TLS_ALPN_NAME.to_vec()])
    }

    /// Creates a default [rustls::ServerConfig] for accepting regular tls connections. Use this if [is_tls_alpn_challenge] returns `false`.
    /// If you need a [rustls::ServerConfig], which uses the certificates acquired by this [AcmeState],
    /// you may build your own using the output of [AcmeState::resolver].
    pub fn default_rustls_config(&self) -> Arc<ServerConfig> {
        self.server_config(Vec::new())
    }

    pub fn new(config: AcmeConfig<EC, EA>) -> Self {
        let config = Arc::new(config);
        let resolver = ResolvesServerCertAcme::new();
        let now = Instant::now();
        let slots = (0..config.certs.len()).map(|_| Slot { due: now, backoff_cnt: 0 }).collect();
        let worker = Worker {
            config: config.clone(),
            resolver: resolver.clone(),
            slots,
            next_cache_load: 0,
            pending_cert_store: None,
            account: AccountState::Load,
        };
        let events = stream::unfold(worker, |mut worker| async move {
            let event = worker.next_event().await;
            Some((event, worker))
        })
        .boxed();
        Self { config, resolver, events }
    }
}

#[allow(clippy::result_large_err)]
impl<EC: 'static + Debug, EA: 'static + Debug> Worker<EC, EA> {
    fn cert_event(cert_type: CertType, result: Result<CertEventOk, CertEventError<EC>>) -> Event<EC, EA> {
        match result {
            Ok(ok) => Ok(EventOk::Cert(cert_type, ok)),
            Err(err) => Err(EventError::Cert(cert_type, err)),
        }
    }

    fn deploy_cert(&mut self, index: usize, pem: &[u8]) -> Result<(), CertParseError> {
        let (cert, validity) = parse_cert(pem, self.config.client_config.crypto_provider())?;
        self.resolver.set_cert(index, Arc::new(cert), validity[1]);
        let wait_duration = renewal_time(validity).duration_since(SystemTime::now()).unwrap_or_default();
        self.slots[index] = Slot {
            due: Instant::now() + wait_duration,
            backoff_cnt: 0,
        };
        Ok(())
    }

    fn finish_order(&mut self, index: usize, result: Result<Vec<u8>, OrderError>) -> Event<EC, EA> {
        let event = match result {
            Ok(pem) => match self.deploy_cert(index, &pem) {
                Ok(()) => {
                    self.pending_cert_store = Some((index, pem));
                    Ok(CertEventOk::DeployedNewCert)
                }
                Err(err) => Err(CertEventError::NewCertParse(err)),
            },
            Err(err) => Err(CertEventError::Order(err)),
        };
        if event.is_err() {
            let slot = &mut self.slots[index];
            slot.due = Instant::now() + Duration::from_secs(1 << slot.backoff_cnt);
            slot.backoff_cnt = (slot.backoff_cnt + 1).min(14);
        }
        Self::cert_event(self.config.certs[index].clone(), event)
    }

    async fn create_account(&mut self) -> Event<EC, EA> {
        let key_pair = Account::generate_key_pair();
        self.account = AccountState::Ready(key_pair.clone());
        self.config
            .cache
            .store_account(&self.config.contact, &self.config.directory_url, &key_pair)
            .await
            .map(|()| EventOk::AccountCacheStore)
            .map_err(EventError::AccountCacheStore)
    }

    async fn next_event(&mut self) -> Event<EC, EA> {
        if let Some((index, pem)) = self.pending_cert_store.take() {
            let cert_type = &self.config.certs[index];
            let res = self
                .config
                .cache
                .store_cert(&self.config.domains, &self.config.directory_url, cert_type, &pem)
                .await
                .map(|()| CertEventOk::CacheStore)
                .map_err(CertEventError::CacheStore);
            return Self::cert_event(cert_type.clone(), res);
        }

        while self.next_cache_load < self.config.certs.len() {
            let index = self.next_cache_load;
            self.next_cache_load += 1;
            let event = match self
                .config
                .cache
                .load_cert(&self.config.domains, &self.config.directory_url, &self.config.certs[index])
                .await
            {
                Ok(Some(pem)) => self
                    .deploy_cert(index, &pem)
                    .map(|()| CertEventOk::DeployedCachedCert)
                    .map_err(CertEventError::CachedCertParse),
                Ok(None) => continue,
                Err(err) => Err(CertEventError::CacheLoad(err)),
            };
            return Self::cert_event(self.config.certs[index].clone(), event);
        }

        let Some((index, due)) = self.slots.iter().map(|slot| slot.due).enumerate().min_by_key(|(_, due)| *due) else {
            match future::pending::<Infallible>().await {}
        };
        Timer::at(due).await;

        let key_pair = match std::mem::replace(&mut self.account, AccountState::Generate) {
            AccountState::Load => match self.config.cache.load_account(&self.config.contact, &self.config.directory_url).await {
                Ok(key_pair) => key_pair,
                Err(err) => return Err(EventError::AccountCacheLoad(err)),
            },
            AccountState::Generate => None,
            AccountState::Ready(key_pair) => Some(key_pair),
        };
        let Some(key_pair) = key_pair else {
            return self.create_account().await;
        };
        self.account = AccountState::Ready(key_pair.clone());
        let result = Self::order(&self.config, &self.resolver, &key_pair, index).await;
        self.finish_order(index, result)
    }

    async fn order(config: &AcmeConfig<EC, EA>, resolver: &ResolvesServerCertAcme, key_pair: &[u8], index: usize) -> Result<Vec<u8>, OrderError> {
        let cert_type = &config.certs[index];
        let key_type = cert_type.key_type;
        let domains = config.domains.clone();
        let (cert_key_pair, csr) = unblock(move || -> Result<_, rcgen::Error> {
            let mut params = CertificateParams::new(domains)?;
            params.distinguished_name = DistinguishedName::new();
            let cert_key_pair = key_type.generate_key_pair()?;
            let csr = params.serialize_request(&cert_key_pair)?;
            Ok((cert_key_pair, csr))
        })
        .await?;
        let cert_key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(cert_key_pair.serialize_der()));
        config
            .client_config
            .crypto_provider()
            .key_provider
            .load_private_key(cert_key_der)
            .map_err(AcmeError::Rustls)?;

        let directory = Directory::discover(&config.client_config, &config.directory_url).await?;
        let account = Account::create_with_keypair(&config.client_config, directory, &config.contact, key_pair).await?;

        let (order_url, mut order) = account
            .new_order(&config.client_config, &config.domains, cert_type.profile.as_deref())
            .await?;
        for _ in 0..10 {
            match order.status {
                OrderStatus::Pending => {
                    // Force in order authorizations to allow single global challenge data state
                    for url in order.authorizations.iter() {
                        Self::authorize(config, resolver, &account, url).await?
                    }
                    log::info!("completed all authorizations");
                    order = account.order(&config.client_config, &order_url).await?;
                }
                OrderStatus::Processing => {
                    for i in 0u64..10 {
                        log::info!("order processing");
                        Timer::after(Duration::from_secs(1u64 << i)).await;
                        order = account.order(&config.client_config, &order_url).await?;
                        if order.status != OrderStatus::Processing {
                            break;
                        }
                    }
                    if order.status == OrderStatus::Processing {
                        return Err(OrderError::ProcessingTimeout(order));
                    }
                }
                OrderStatus::Ready => {
                    log::info!("sending csr");
                    order = account.finalize(&config.client_config, order.finalize, csr.der()).await?
                }
                OrderStatus::Valid { certificate } => {
                    log::info!("download certificate");
                    let pem = [
                        &cert_key_pair.serialize_pem(),
                        "\n",
                        &account.certificate(&config.client_config, certificate).await?,
                    ]
                    .concat();
                    return Ok(pem.into_bytes());
                }
                OrderStatus::Invalid => return Err(OrderError::BadOrder(order)),
            }
        }
        Err(OrderError::BadOrder(order))
    }

    async fn authorize(config: &AcmeConfig<EC, EA>, resolver: &ResolvesServerCertAcme, account: &Account, url: &String) -> Result<(), OrderError> {
        let auth = account.auth(&config.client_config, url).await?;
        let identifier_label = auth.identifier.to_string();
        match auth.status {
            AuthStatus::Pending => {
                log::info!("trigger challenge for {}", identifier_label);
                let challenge = match config.challenge_type {
                    UseChallenge::Http01 => {
                        let (challenge, key_auth) = account.http_01(&auth.challenges)?;
                        resolver.set_http_01_challenge_data(challenge.token.clone(), key_auth);
                        challenge
                    }
                    UseChallenge::TlsAlpn01 => {
                        let (challenge, auth_key) =
                            account.tls_alpn_01(&auth.challenges, &auth.identifier, config.client_config.crypto_provider())?;
                        resolver.set_tls_alpn_01_challenge_data(auth.identifier.tls_alpn_01_sni(), Arc::new(auth_key));
                        challenge
                    }
                };
                account.challenge(&config.client_config, &challenge.url).await?;
            }
            AuthStatus::Valid => {
                // clear challenge data when auth validated
                resolver.clear_challenge_data();
                return Ok(());
            }
            AuthStatus::Invalid | AuthStatus::Revoked | AuthStatus::Expired | AuthStatus::Deactivated => {
                // clear challenge data when auth invalidated
                resolver.clear_challenge_data();
                return Err(OrderError::BadAuth(auth));
            }
        }
        for i in 0u64..5 {
            Timer::after(Duration::from_secs(1u64 << i)).await;
            let auth = account.auth(&config.client_config, url).await?;
            match auth.status {
                AuthStatus::Pending => log::info!("authorization for {} still pending", identifier_label),
                AuthStatus::Valid => {
                    // clear challenge data when auth validated
                    resolver.clear_challenge_data();
                    return Ok(());
                }
                AuthStatus::Invalid | AuthStatus::Revoked | AuthStatus::Expired | AuthStatus::Deactivated => {
                    // clear challenge data when auth invalidated
                    resolver.clear_challenge_data();
                    return Err(OrderError::BadAuth(auth));
                }
            }
        }
        Err(OrderError::TooManyAttemptsAuth(identifier_label))
    }
}

impl<EC: 'static + Debug, EA: 'static + Debug> Stream for AcmeState<EC, EA> {
    type Item = Event<EC, EA>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.events.poll_next_unpin(cx)
    }
}

#[cfg(all(test, feature = "webpki-roots", feature = "aws-lc-rs"))]
mod tests {
    use super::{
        parse_cert, renewal_time, AccountState, AcmeError, CertEventError, CertEventOk, CertParseError, CertificateParams, DistinguishedName,
        EventError, EventOk, OrderError, Slot, Worker,
    };
    use crate::caches::{NoCache, TestCache};
    use crate::{AcmeConfig, CertCache, CertType, KeyType, ResolvesServerCertAcme};
    use async_io::Timer;
    use async_trait::async_trait;
    use futures::future::{select, Either};
    use futures::{FutureExt, StreamExt};
    use futures_rustls::pki_types::PrivateKeyDer;
    use futures_rustls::rustls::crypto::{aws_lc_rs, KeyProvider};
    use futures_rustls::rustls::sign::SigningKey;
    use futures_rustls::rustls::Error as RustlsError;
    use rcgen::date_time_ymd;
    use std::convert::Infallible;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::task::{Context, Waker};
    use std::time::{Duration, Instant, SystemTime};

    #[test]
    fn renewal_time_uses_half_under_ten_days_and_third_otherwise() {
        let start = SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_083_200);
        let hours = |n: u64| Duration::from_secs(n * 3600);
        let short_lived_end = start + hours(160);
        assert_eq!(renewal_time([start, short_lived_end]), start + hours(80));

        let just_under_10d_end = start + hours(239);
        assert_eq!(
            renewal_time([start, just_under_10d_end]),
            just_under_10d_end - hours(239) / 2
        );

        let ten_days_end = start + hours(240);
        assert_eq!(renewal_time([start, ten_days_end]), ten_days_end - hours(240) / 3);

        let classic_end = start + hours(90 * 24);
        assert_eq!(renewal_time([start, classic_end]), start + hours(60 * 24));
    }

    #[derive(Debug)]
    struct RejectingKeyProvider;

    impl KeyProvider for RejectingKeyProvider {
        fn load_private_key(&self, _key_der: PrivateKeyDer<'static>) -> Result<Arc<dyn SigningKey>, RustlsError> {
            Err(RustlsError::General("rejected".into()))
        }
    }

    #[test]
    fn provider_propagates_and_failed_slot_does_not_starve_next_slot() {
        let mut provider = aws_lc_rs::default_provider();
        provider.key_provider = &RejectingKeyProvider;
        let provider = Arc::new(provider);
        let mut state = AcmeConfig::new_with_provider(["example.com"], provider.clone())
            .certs([
                CertType::new(KeyType::EcdsaP384),
                CertType::new(KeyType::Rsa2048).with_profile("shortlived"),
            ])
            .directory("https://127.0.0.1:1/unreachable")
            .state();

        assert!(Arc::ptr_eq(state.default_rustls_config().crypto_provider(), &provider));
        assert!(Arc::ptr_eq(state.challenge_rustls_config().crypto_provider(), &provider));

        let first = futures::executor::block_on(state.next()).unwrap();
        let Ok(EventOk::AccountCacheStore) = first else {
            panic!("expected AccountCacheStore first, got {first:?}");
        };
        let second = futures::executor::block_on(state.next()).unwrap();
        let Err(EventError::Cert(cert0, CertEventError::Order(OrderError::Acme(AcmeError::Rustls(_))))) = second else {
            panic!("expected slot 0 rustls preload error, got {second:?}");
        };
        assert_eq!(cert0, CertType::new(KeyType::EcdsaP384));
        let third = futures::executor::block_on(state.next()).unwrap();
        let Err(EventError::Cert(cert1, CertEventError::Order(OrderError::Acme(AcmeError::Rustls(_))))) = third else {
            panic!("expected slot 1 to run immediately without waiting for slot 0 backoff, got {third:?}");
        };
        assert_eq!(cert1, CertType::new(KeyType::Rsa2048).with_profile("shortlived"));
    }

    #[test]
    fn finish_order_applies_backoff_on_parse_error_and_stores_on_success() {
        let config = Arc::new(AcmeConfig::new(["example.com"]));
        let mut worker = Worker {
            config,
            resolver: ResolvesServerCertAcme::new(),
            slots: vec![Slot {
                due: Instant::now(),
                backoff_cnt: 3,
            }],
            next_cache_load: 1,
            pending_cert_store: None,
            account: AccountState::Load,
        };
        let event = worker.finish_order(0, Ok(b"not-valid-pem".to_vec()));
        let Err(EventError::Cert(cert_type, CertEventError::NewCertParse(CertParseError::TooFewPem(0)))) = event else {
            panic!("expected NewCertParse(TooFewPem(0)), got {event:?}");
        };
        assert_eq!(cert_type, CertType::default());
        assert_eq!(worker.slots[0].backoff_cnt, 4);
        assert!(worker.slots[0].due > Instant::now());

        let valid_pem = futures::executor::block_on(TestCache::<Infallible>::default().load_cert(
            &["example.com".to_owned()],
            "https://dir.test",
            &CertType::default(),
        ))
        .unwrap()
        .unwrap();
        let deployed = worker.finish_order(0, Ok(valid_pem));
        assert_eq!(deployed.unwrap(), EventOk::Cert(CertType::default(), CertEventOk::DeployedNewCert));
        assert_eq!(worker.slots[0].backoff_cnt, 0);
        let stored = worker.next_event().now_or_never().expect("pending cert store must run next");
        assert_eq!(stored.unwrap(), EventOk::Cert(CertType::default(), CertEventOk::CacheStore));
    }

    #[test]
    fn cached_cert_waits_until_due_and_failed_order_parks_on_backoff() {
        struct ExpiringCertCache;
        #[async_trait]
        impl CertCache for ExpiringCertCache {
            type EC = Infallible;
            async fn load_cert(&self, domains: &[String], _url: &str, cert_type: &CertType) -> Result<Option<Vec<u8>>, Infallible> {
                let mut params = CertificateParams::new(domains).unwrap();
                params.distinguished_name = DistinguishedName::new();
                params.not_before = date_time_ymd(2020, 1, 1);
                params.not_after = date_time_ymd(2020, 1, 2);
                let kp = cert_type.key_type.generate_key_pair().unwrap();
                let cert = params.self_signed(&kp).unwrap();
                Ok(Some([&kp.serialize_pem(), "\n", &cert.pem()].concat().into_bytes()))
            }
            async fn store_cert(&self, _d: &[String], _u: &str, _c: &CertType, _p: &[u8]) -> Result<(), Infallible> {
                Ok(())
            }
        }

        #[derive(Debug)]
        struct RejectAfterFirstKeyProvider(AtomicUsize);
        impl KeyProvider for RejectAfterFirstKeyProvider {
            fn load_private_key(&self, key_der: PrivateKeyDer<'static>) -> Result<Arc<dyn SigningKey>, RustlsError> {
                if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
                    aws_lc_rs::default_provider().key_provider.load_private_key(key_der)
                } else {
                    Err(RustlsError::General("rejected".into()))
                }
            }
        }

        let mut cx = Context::from_waker(Waker::noop());
        let mut empty_state = AcmeConfig::new(["example.com"]).certs([]).state();
        assert!(empty_state.poll_next_unpin(&mut cx).is_pending());

        let mut valid_state = AcmeConfig::new(["example.com"])
            .cache_compose(
                TestCache::<Infallible, Infallible>::default(),
                NoCache::<Infallible, Infallible>::default(),
            )
            .state();
        let cached = futures::executor::block_on(valid_state.next()).unwrap();
        assert_eq!(cached.unwrap(), EventOk::Cert(CertType::default(), CertEventOk::DeployedCachedCert));
        assert!(valid_state.poll_next_unpin(&mut cx).is_pending());

        let mut provider = aws_lc_rs::default_provider();
        provider.key_provider = Box::leak(Box::new(RejectAfterFirstKeyProvider(AtomicUsize::new(0))));
        let mut state = AcmeConfig::new_with_provider(["example.com"], Arc::new(provider))
            .cache_compose(ExpiringCertCache, NoCache::<Infallible, Infallible>::default())
            .state();
        let first = futures::executor::block_on(state.next()).unwrap();
        assert_eq!(first.unwrap(), EventOk::Cert(CertType::default(), CertEventOk::DeployedCachedCert));
        let second = futures::executor::block_on(state.next()).unwrap();
        assert_eq!(second.unwrap(), EventOk::AccountCacheStore);
        let third = futures::executor::block_on(state.next()).unwrap();
        assert!(matches!(third, Err(EventError::Cert(_, CertEventError::Order(_)))));
        let parked = select(state.next(), Timer::after(Duration::from_millis(50)));
        assert!(matches!(futures::executor::block_on(parked), Either::Right(_)));
    }

    #[test]
    fn parse_cert_rejects_trailing_private_key_and_mismatched_key() {
        let provider = aws_lc_rs::default_provider();
        let cache = TestCache::<std::io::Error>::default();
        let domains = vec!["example.com".to_owned(), "2001:db8::1".to_owned()];
        let pem = futures::executor::block_on(cache.load_cert(&domains, "https://dir.test", &CertType::default()))
            .unwrap()
            .unwrap();
        assert!(parse_cert(&pem, &provider).is_ok());

        let extra_key = KeyType::EcdsaP256.generate_key_pair().unwrap().serialize_pem();
        let mut with_trailing_key = pem.clone();
        with_trailing_key.push(b'\n');
        with_trailing_key.extend_from_slice(extra_key.as_bytes());
        let Err(CertParseError::UnexpectedPemTag(tag)) = parse_cert(&with_trailing_key, &provider) else {
            panic!("expected UnexpectedPemTag on trailing PRIVATE KEY");
        };
        assert_eq!(tag, "PRIVATE KEY");

        let mut pems = pem::parse_many(&pem).unwrap();
        pems[0] = pem::parse(extra_key).unwrap();
        let mismatched: String = pems.iter().map(pem::encode).collect();
        let Err(CertParseError::InvalidPrivateKey) = parse_cert(mismatched.as_bytes(), &provider) else {
            panic!("expected InvalidPrivateKey on mismatched SPKI");
        };
    }

    #[test]
    fn multi_slot_all_six_key_types_load_via_test_cache() {
        let mut state = AcmeConfig::new(["Example.COM", "2001:0db8:0:0::1", "192.0.2.1"])
            .certs(KeyType::ALL.map(|kt| CertType::new(kt).with_profile("shortlived")))
            .cache_with_boxed_err(TestCache::<std::io::Error>::default())
            .state();
        for key_type in KeyType::ALL {
            let event = futures::executor::block_on(state.next()).unwrap().unwrap();
            assert_eq!(
                event,
                EventOk::Cert(CertType::new(key_type).with_profile("shortlived"), CertEventOk::DeployedCachedCert)
            );
        }
    }
}
