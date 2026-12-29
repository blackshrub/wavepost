use crate::crypto::error::{KeyRejected, Unspecified};
use crate::crypto::rand::SystemRandom;
use crate::crypto::signature::{EcdsaKeyPair, EcdsaSigningAlgorithm, ECDSA_P256_SHA256_FIXED_SIGNING};
use crate::https_helper::{https, HttpsRequestError};
use crate::jose::{key_authorization, key_authorization_sha256, sign, JoseError};
use base64::prelude::*;
use core::fmt;
use futures_rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use futures_rustls::rustls::crypto::CryptoProvider;
use futures_rustls::rustls::{sign::CertifiedKey, ClientConfig};
use http::header::ToStrError;
use http::{Method, Response};
use rcgen::{CustomExtension, KeyPair, PKCS_ECDSA_P256_SHA256};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::fmt::Write as _;
use std::net::IpAddr;
use std::sync::Arc;
use thiserror::Error;

pub const LETS_ENCRYPT_STAGING_DIRECTORY: &str = "https://acme-staging-v02.api.letsencrypt.org/directory";
pub const LETS_ENCRYPT_PRODUCTION_DIRECTORY: &str = "https://acme-v02.api.letsencrypt.org/directory";
pub const ACME_TLS_ALPN_NAME: &[u8] = b"acme-tls/1";

#[derive(Debug)]
pub struct Account {
    pub key_pair: EcdsaKeyPair,
    pub directory: Directory,
    pub kid: String,
}

static ALG: &EcdsaSigningAlgorithm = &ECDSA_P256_SHA256_FIXED_SIGNING;

impl Account {
    pub fn generate_key_pair() -> Vec<u8> {
        let rng = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(ALG, &rng).unwrap();
        pkcs8.as_ref().to_vec()
    }
    pub async fn create<'a, S, I>(client_config: &Arc<ClientConfig>, directory: Directory, contact: I) -> Result<Self, AcmeError>
    where
        S: AsRef<str> + 'a,
        I: IntoIterator<Item = &'a S>,
    {
        let key_pair = Self::generate_key_pair();
        Self::create_with_keypair(client_config, directory, contact, &key_pair).await
    }
    pub async fn create_with_keypair<'a, S, I>(
        client_config: &Arc<ClientConfig>,
        directory: Directory,
        contact: I,
        key_pair: &[u8],
    ) -> Result<Self, AcmeError>
    where
        S: AsRef<str> + 'a,
        I: IntoIterator<Item = &'a S>,
    {
        let key_pair = EcdsaKeyPair::from_pkcs8(ALG, key_pair)?;
        let contact: Vec<&'a str> = contact.into_iter().map(AsRef::<str>::as_ref).collect();
        let payload = json!({
            "termsOfServiceAgreed": true,
            "contact": contact,
        })
        .to_string();
        let body = sign(&key_pair, None, directory.nonce(client_config).await?, &directory.new_account, &payload)?;
        let response = https(client_config, &directory.new_account, Method::POST, Some(body)).await?;
        let kid = get_header(&response, "Location")?;
        Ok(Account { key_pair, kid, directory })
    }
    async fn request(&self, client_config: &Arc<ClientConfig>, url: impl AsRef<str>, payload: &str) -> Result<(Option<String>, String), AcmeError> {
        let body = sign(
            &self.key_pair,
            Some(&self.kid),
            self.directory.nonce(client_config).await?,
            url.as_ref(),
            payload,
        )?;
        let response = https(client_config, url.as_ref(), Method::POST, Some(body)).await?;
        let location = get_header(&response, "Location").ok();
        let body = response.into_body();
        log::debug!("response: {body:?}");
        Ok((location, body))
    }
    pub async fn new_order(
        &self,
        client_config: &Arc<ClientConfig>,
        domains: &[String],
        profile: Option<&str>,
    ) -> Result<(String, Order), AcmeError> {
        #[derive(Serialize)]
        struct NewOrder<'a> {
            identifiers: Vec<Identifier>,
            #[serde(skip_serializing_if = "Option::is_none")]
            profile: Option<&'a str>,
        }

        let payload = serde_json::to_string(&NewOrder {
            identifiers: domains.iter().map(|d| Identifier::parse(d)).collect(),
            profile,
        })?;
        let response = self.request(client_config, &self.directory.new_order, &payload).await?;
        let url = response.0.ok_or(AcmeError::MissingHeader("Location"))?;
        let order = serde_json::from_str(&response.1)?;
        Ok((url, order))
    }
    pub async fn auth(&self, client_config: &Arc<ClientConfig>, url: impl AsRef<str>) -> Result<Auth, AcmeError> {
        let payload = "".to_string();
        let response = self.request(client_config, url, &payload).await?;
        Ok(serde_json::from_str(&response.1)?)
    }
    pub async fn challenge(&self, client_config: &Arc<ClientConfig>, url: impl AsRef<str>) -> Result<(), AcmeError> {
        self.request(client_config, &url, "{}").await?;
        Ok(())
    }
    pub async fn order(&self, client_config: &Arc<ClientConfig>, url: impl AsRef<str>) -> Result<Order, AcmeError> {
        let response = self.request(client_config, &url, "").await?;
        Ok(serde_json::from_str(&response.1)?)
    }
    pub async fn finalize(&self, client_config: &Arc<ClientConfig>, url: impl AsRef<str>, csr: &[u8]) -> Result<Order, AcmeError> {
        let payload = format!("{{\"csr\":\"{}\"}}", BASE64_URL_SAFE_NO_PAD.encode(csr));
        let response = self.request(client_config, &url, &payload).await?;
        Ok(serde_json::from_str(&response.1)?)
    }
    pub async fn certificate(&self, client_config: &Arc<ClientConfig>, url: impl AsRef<str>) -> Result<String, AcmeError> {
        Ok(self.request(client_config, &url, "").await?.1)
    }
    pub fn tls_alpn_01<'a>(
        &self,
        challenges: &'a [Challenge],
        identifier: &Identifier,
        provider: &CryptoProvider,
    ) -> Result<(&'a Challenge, CertifiedKey), AcmeError> {
        let Some(challenge) = challenges.iter().find(|c| c.typ == ChallengeType::TlsAlpn01) else {
            return Err(AcmeError::NoTlsAlpn01Challenge);
        };
        let mut params = rcgen::CertificateParams::new(vec![identifier.to_string()])?;
        let key_auth = key_authorization_sha256(&self.key_pair, &challenge.token)?;
        params.custom_extensions = vec![CustomExtension::new_acme_identifier(key_auth.as_ref())];
        let key_pair = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
        let cert = params.self_signed(&key_pair)?;

        let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));
        let sk = provider.key_provider.load_private_key(key_der)?;
        let certified_key = CertifiedKey::new(vec![cert.der().clone()], sk);
        Ok((challenge, certified_key))
    }
    pub fn http_01<'a>(&self, challenges: &'a [Challenge]) -> Result<(&'a Challenge, String), AcmeError> {
        let challenge = challenges.iter().find(|c| c.typ == ChallengeType::Http01);
        let challenge = match challenge {
            Some(challenge) => challenge,
            None => return Err(AcmeError::NoHttp01Challenge),
        };
        let key_auth = key_authorization(&self.key_pair, &challenge.token)?;
        Ok((challenge, key_auth))
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Directory {
    pub new_nonce: String,
    pub new_account: String,
    pub new_order: String,
}

impl Directory {
    pub async fn discover(client_config: &Arc<ClientConfig>, url: impl AsRef<str>) -> Result<Self, AcmeError> {
        let body = https(client_config, url, Method::GET, None).await?.into_body();
        Ok(serde_json::from_str(&body)?)
    }
    pub async fn nonce(&self, client_config: &Arc<ClientConfig>) -> Result<String, AcmeError> {
        let response = &https(client_config, &self.new_nonce.as_str(), Method::HEAD, None).await?;
        get_header(response, "replay-nonce")
    }
}

#[derive(Debug, Deserialize, Eq, PartialEq)]
pub enum ChallengeType {
    #[serde(rename = "http-01")]
    Http01,
    #[serde(rename = "dns-01")]
    Dns01,
    #[serde(rename = "tls-alpn-01")]
    TlsAlpn01,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    #[serde(flatten)]
    pub status: OrderStatus,
    pub authorizations: Vec<String>,
    pub finalize: String,
    pub error: Option<Problem>,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum OrderStatus {
    Pending,
    Ready,
    Valid { certificate: String },
    Invalid,
    Processing,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Auth {
    pub status: AuthStatus,
    pub identifier: Identifier,
    pub challenges: Vec<Challenge>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AuthStatus {
    Pending,
    Valid,
    Invalid,
    Revoked,
    Expired,
    Deactivated,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum Identifier {
    Dns(String),
    Ip(IpAddr),
}

impl Identifier {
    pub(crate) fn parse(s: &str) -> Self {
        match s.parse::<IpAddr>() {
            Ok(ip) => Self::Ip(ip),
            Err(_) => Self::Dns(s.to_ascii_lowercase()),
        }
    }

    pub(crate) fn tls_alpn_01_sni(&self) -> String {
        match self {
            Self::Dns(dns) => dns.to_ascii_lowercase(),
            Self::Ip(IpAddr::V4(v4)) => {
                let [a, b, c, d] = v4.octets();
                format!("{d}.{c}.{b}.{a}.in-addr.arpa")
            }
            Self::Ip(IpAddr::V6(v6)) => {
                let mut out = String::new();
                for &byte in v6.octets().iter().rev() {
                    let _ = write!(out, "{:x}.{:x}.", byte & 0x0f, byte >> 4);
                }
                out.push_str("ip6.arpa");
                out
            }
        }
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dns(dns) => f.write_str(dns),
            Self::Ip(ip) => fmt::Display::fmt(ip, f),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Challenge {
    #[serde(rename = "type")]
    pub typ: ChallengeType,
    pub url: String,
    #[serde(default)]
    pub token: String,
    pub error: Option<Problem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    #[serde(rename = "type")]
    pub typ: Option<String>,
    pub detail: Option<String>,
}

#[derive(Error, Debug)]
pub enum AcmeError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("certificate generation error: {0}")]
    Rcgen(#[from] rcgen::Error),
    #[error("JOSE error: {0}")]
    Jose(#[from] JoseError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("http request error: {0}")]
    HttpRequest(#[from] HttpsRequestError),
    #[error("non-string http response header: {0}")]
    HttpResponseNonStringHeader(#[from] ToStrError),
    #[error("invalid key pair: {0}")]
    KeyRejected(#[from] KeyRejected),
    #[error("crypto error: {0}")]
    Crypto(#[from] Unspecified),
    #[error("tls error: {0}")]
    Rustls(#[from] futures_rustls::rustls::Error),
    #[error("acme service response is missing {0} header")]
    MissingHeader(&'static str),
    #[error("no TLS-ALPN-01 challenge found")]
    NoTlsAlpn01Challenge,
    #[error("no HTTP-01 challenge found")]
    NoHttp01Challenge,
}

impl From<http::Error> for AcmeError {
    fn from(e: http::Error) -> Self {
        Self::HttpRequest(HttpsRequestError::from(e))
    }
}

fn get_header(response: &Response<String>, header: &'static str) -> Result<String, AcmeError> {
    match response.headers().get_all(header).iter().next_back() {
        None => Err(AcmeError::MissingHeader(header)),
        Some(value) => Ok(value.to_str()?.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::Identifier;
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    #[test]
    fn identifier_parse_and_rfc8738_reverse_sni() {
        let dns = Identifier::parse("Sub.Example.COM");
        assert_eq!(dns, Identifier::Dns("sub.example.com".into()));
        assert_eq!(dns.tls_alpn_01_sni(), "sub.example.com");
        assert_eq!(serde_json::to_string(&dns).unwrap(), r#"{"type":"dns","value":"sub.example.com"}"#);

        let v4 = Identifier::parse("192.0.2.1");
        assert_eq!(v4, Identifier::Ip(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1))));
        assert_eq!(v4.tls_alpn_01_sni(), "1.2.0.192.in-addr.arpa");
        assert_eq!(serde_json::to_string(&v4).unwrap(), r#"{"type":"ip","value":"192.0.2.1"}"#);

        let v6 = Identifier::parse("2001:0DB8:0000:0000:0000:0000:0000:0001");
        assert_eq!(v6, Identifier::Ip(IpAddr::V6("2001:db8::1".parse::<Ipv6Addr>().unwrap())));
        assert_eq!(v6.to_string(), "2001:db8::1");
        assert_eq!(
            v6.tls_alpn_01_sni(),
            "1.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.8.b.d.0.1.0.0.2.ip6.arpa"
        );
        assert_eq!(serde_json::to_string(&v6).unwrap(), r#"{"type":"ip","value":"2001:db8::1"}"#);

        let rfc3596 = Identifier::parse("4321:0:1:2:3:4:567:89ab");
        assert_eq!(
            rfc3596.tls_alpn_01_sni(),
            "b.a.9.8.7.6.5.0.4.0.0.0.3.0.0.0.2.0.0.0.1.0.0.0.0.0.0.0.1.2.3.4.ip6.arpa"
        );

        let bracketed = Identifier::parse("[::1]");
        assert_eq!(bracketed, Identifier::Dns("[::1]".into()));
    }

    #[cfg(feature = "aws-lc-rs")]
    #[test]
    fn tls_alpn_01_builds_valid_ip_validation_cert() {
        use super::{Account, Challenge, ChallengeType, Directory, ALG};
        use crate::crypto::signature::EcdsaKeyPair;
        use futures_rustls::rustls::crypto::aws_lc_rs;
        use x509_parser::extensions::{GeneralName, ParsedExtension};
        use x509_parser::parse_x509_certificate;

        let pkcs8 = Account::generate_key_pair();
        let account = Account {
            key_pair: EcdsaKeyPair::from_pkcs8(ALG, &pkcs8).unwrap(),
            directory: Directory {
                new_nonce: String::new(),
                new_account: String::new(),
                new_order: String::new(),
            },
            kid: "https://acme.test/acct/1".into(),
        };
        let challenges = [Challenge {
            typ: ChallengeType::TlsAlpn01,
            url: "https://acme.test/chal/1".into(),
            token: "test_token_123".into(),
            error: None,
        }];
        let id = Identifier::parse("2001:db8::1");
        let (_, certified_key) = account.tls_alpn_01(&challenges, &id, &aws_lc_rs::default_provider()).unwrap();
        let (_, x509) = parse_x509_certificate(&certified_key.cert[0]).unwrap();
        let san = x509
            .extensions()
            .iter()
            .find_map(|ext| match ext.parsed_extension() {
                ParsedExtension::SubjectAlternativeName(san) => Some(san),
                _ => None,
            })
            .expect("missing SAN extension");
        let expected_octets = "2001:db8::1".parse::<Ipv6Addr>().unwrap().octets();
        assert_eq!(san.general_names, vec![GeneralName::IPAddress(&expected_octets)]);
        assert!(x509
            .extensions()
            .iter()
            .any(|ext| ext.critical && ext.oid.to_id_string() == "1.3.6.1.5.5.7.1.31"));
    }
}
