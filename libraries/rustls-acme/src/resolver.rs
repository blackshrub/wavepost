use crate::is_tls_alpn_challenge;
use futures_rustls::rustls::{
    server::{ClientHello, ResolvesServerCert},
    sign::CertifiedKey,
    SignatureScheme,
};
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::SystemTime;

#[derive(Debug)]
pub struct ResolvesServerCertAcme {
    inner: Mutex<Inner>,
}

#[derive(Debug)]
struct DeployedCert {
    certified_key: Arc<CertifiedKey>,
    not_after: SystemTime,
}

#[derive(Debug)]
struct Inner {
    certs: BTreeMap<usize, DeployedCert>,
    challenge_data: Option<ChallengeData>,
}

#[derive(Debug)]
enum ChallengeData {
    TlsAlpn01 { sni: String, cert: Arc<CertifiedKey> },
    Http01 { token: String, key_auth: String },
}

fn select_cert(certs: &BTreeMap<usize, DeployedCert>, schemes: &[SignatureScheme], now: SystemTime) -> Option<Arc<CertifiedKey>> {
    let mut matching = certs.values().filter(|cert| cert.certified_key.key.choose_scheme(schemes).is_some());
    matching
        .clone()
        .find(|cert| cert.not_after > now)
        .or_else(|| matching.next())
        .map(|cert| cert.certified_key.clone())
}

impl ResolvesServerCertAcme {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(Inner {
                certs: BTreeMap::new(),
                challenge_data: None,
            }),
        })
    }
    pub(crate) fn set_cert(&self, index: usize, certified_key: Arc<CertifiedKey>, not_after: SystemTime) {
        self.inner.lock().unwrap().certs.insert(index, DeployedCert { certified_key, not_after });
    }
    pub(crate) fn set_tls_alpn_01_challenge_data(&self, domain: String, cert: Arc<CertifiedKey>) {
        self.inner.lock().unwrap().challenge_data = Some(ChallengeData::TlsAlpn01 { sni: domain, cert });
    }
    pub(crate) fn set_http_01_challenge_data(&self, token: String, key_auth: String) {
        self.inner.lock().unwrap().challenge_data = Some(ChallengeData::Http01 { token, key_auth })
    }
    pub(crate) fn clear_challenge_data(&self) {
        self.inner.lock().unwrap().challenge_data = None;
    }
    pub fn get_http_01_key_auth(&self, challenge_token: &str) -> Option<String> {
        match &self.inner.lock().unwrap().challenge_data {
            Some(ChallengeData::Http01 { token, key_auth }) => {
                if token == challenge_token {
                    Some(key_auth.clone())
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

impl ResolvesServerCert for ResolvesServerCertAcme {
    fn resolve(&self, client_hello: ClientHello) -> Option<Arc<CertifiedKey>> {
        let is_acme_challenge = is_tls_alpn_challenge(&client_hello);
        if is_acme_challenge {
            match client_hello.server_name() {
                None => {
                    log::debug!("client did not supply SNI");
                    None
                }
                Some(domain) => match &self.inner.lock().unwrap().challenge_data {
                    Some(ChallengeData::TlsAlpn01 { sni, cert }) => {
                        if sni == domain {
                            Some(cert.clone())
                        } else {
                            None
                        }
                    }
                    _ => None,
                },
            }
        } else {
            let schemes = client_hello.signature_schemes();
            let now = SystemTime::now();
            let inner = self.inner.lock().unwrap();
            select_cert(&inner.certs, schemes, now)
        }
    }
}

#[cfg(all(test, feature = "aws-lc-rs"))]
mod tests {
    use super::{select_cert, DeployedCert};
    use crate::KeyType;
    use futures_rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
    use futures_rustls::rustls::crypto::aws_lc_rs;
    use futures_rustls::rustls::sign::CertifiedKey;
    use futures_rustls::rustls::SignatureScheme;
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::time::{Duration, SystemTime};

    fn make_cert(key_type: KeyType) -> Arc<CertifiedKey> {
        let kp = key_type.generate_key_pair().unwrap();
        let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(kp.serialize_der()));
        let sk = aws_lc_rs::default_provider().key_provider.load_private_key(key_der).unwrap();
        Arc::new(CertifiedKey::new(Vec::new(), sk))
    }

    #[test]
    fn select_cert_honors_preference_schemes_and_expiry() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_126_400);
        let valid = now + Duration::from_secs(10 * 3600);
        let expired = now - Duration::from_secs(3600);

        let p384 = make_cert(KeyType::EcdsaP384);
        let rsa = make_cert(KeyType::Rsa3072);
        let mldsa = make_cert(KeyType::MlDsa44);

        let both_schemes = [SignatureScheme::RSA_PSS_SHA256, SignatureScheme::ECDSA_NISTP384_SHA384];
        let rsa_only = [SignatureScheme::RSA_PSS_SHA256];
        let mldsa_only = [SignatureScheme::ML_DSA_44];
        let ed25519_only = [SignatureScheme::ED25519];

        let mut certs: BTreeMap<usize, DeployedCert> = [&p384, &rsa, &mldsa]
            .into_iter()
            .map(|key| DeployedCert {
                certified_key: key.clone(),
                not_after: valid,
            })
            .enumerate()
            .collect();

        assert!(Arc::ptr_eq(&select_cert(&certs, &both_schemes, now).unwrap(), &p384));
        assert!(Arc::ptr_eq(&select_cert(&certs, &rsa_only, now).unwrap(), &rsa));
        assert!(Arc::ptr_eq(&select_cert(&certs, &mldsa_only, now).unwrap(), &mldsa));
        assert!(select_cert(&certs, &ed25519_only, now).is_none());

        certs.get_mut(&0).unwrap().not_after = expired;
        assert!(Arc::ptr_eq(&select_cert(&certs, &both_schemes, now).unwrap(), &rsa));

        certs.get_mut(&1).unwrap().not_after = expired;
        assert!(Arc::ptr_eq(&select_cert(&certs, &both_schemes, now).unwrap(), &p384));
    }
}
