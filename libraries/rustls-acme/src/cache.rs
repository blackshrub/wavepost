use crate::CertType;
use async_trait::async_trait;
use std::fmt::Debug;

pub trait Cache: CertCache + AccountCache {}

impl<T> Cache for T where T: CertCache + AccountCache {}

/// Persistent cache for issued certificate PEM bundles (private key followed by certificate chain).
///
/// Each combination of `domains` (ignoring order), `directory_url`, and `cert_type` (`key_type`
/// and `profile`) identifies a distinct cache entry. `cert_type.profile` comes from caller
/// configuration and must not be interpolated raw into filesystem paths without hashing or
/// sanitization.
#[async_trait]
pub trait CertCache: Send + Sync {
    type EC: Debug;
    async fn load_cert(&self, domains: &[String], directory_url: &str, cert_type: &CertType) -> Result<Option<Vec<u8>>, Self::EC>;
    async fn store_cert(&self, domains: &[String], directory_url: &str, cert_type: &CertType, cert: &[u8]) -> Result<(), Self::EC>;
}

#[async_trait]
pub trait AccountCache: Send + Sync {
    type EA: Debug;
    async fn load_account(&self, contact: &[String], directory_url: &str) -> Result<Option<Vec<u8>>, Self::EA>;
    async fn store_account(&self, contact: &[String], directory_url: &str, account: &[u8]) -> Result<(), Self::EA>;
}
