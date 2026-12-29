use crate::crypto::digest::{Context, SHA256};
use crate::{AccountCache, CertCache, CertType};
use async_trait::async_trait;
use base64::prelude::*;
use blocking::unblock;
use std::collections::BTreeSet;
use std::io::{ErrorKind, Write};
use std::path::Path;

fn encode_leb128(val: usize) -> impl Iterator<Item = u8> {
    std::iter::successors(Some(val), |&n| (n >= 0x80).then_some(n >> 7)).map(|n| {
        let [low, ..] = n.to_le_bytes();
        let low7 = low & 0x7f;
        if n >= 0x80 {
            low7 | 0x80
        } else {
            low7
        }
    })
}

fn update_leb128(ctx: &mut Context, val: usize) {
    for b in encode_leb128(val) {
        ctx.update(&[b]);
    }
}

fn update_len_prefixed(ctx: &mut Context, bytes: &[u8]) {
    update_leb128(ctx, bytes.len());
    ctx.update(bytes);
}

pub struct DirCache<P: AsRef<Path> + Send + Sync> {
    inner: P,
}

impl<P: AsRef<Path> + Send + Sync> DirCache<P> {
    pub fn new(dir: P) -> Self {
        Self { inner: dir }
    }
    async fn read_if_exist(&self, file: impl AsRef<Path>) -> Result<Option<Vec<u8>>, std::io::Error> {
        let path = self.inner.as_ref().join(file);
        match unblock(move || std::fs::read(&path)).await {
            Ok(content) => Ok(Some(content)),
            Err(err) => match err.kind() {
                ErrorKind::NotFound => Ok(None),
                _ => Err(err),
            },
        }
    }
    async fn write(&self, file: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> Result<(), std::io::Error> {
        let dir = self.inner.as_ref().to_owned();
        let path = dir.join(file);
        let contents = contents.as_ref().to_owned();
        unblock(move || {
            std::fs::create_dir_all(&dir)?;
            let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
            tmp.write_all(&contents)?;
            tmp.as_file().sync_all()?;
            let _ = tmp.persist(path)?;
            Ok(())
        })
        .await
    }
    fn cached_account_file_name(contact: &[String], directory_url: impl AsRef<str>) -> String {
        let mut ctx = Context::new(&SHA256);
        for el in contact {
            ctx.update(el.as_ref());
            ctx.update(&[0])
        }
        ctx.update(directory_url.as_ref().as_bytes());
        let hash = BASE64_URL_SAFE_NO_PAD.encode(ctx.finish());
        format!("cached_account_{hash}")
    }
    fn cached_cert_file_name(domains: &[String], directory_url: &str, CertType { key_type, profile }: &CertType) -> String {
        let domains: BTreeSet<&str> = domains.iter().map(String::as_str).collect();
        let mut ctx = Context::new(&SHA256);
        update_leb128(&mut ctx, domains.len());
        for domain in domains {
            update_len_prefixed(&mut ctx, domain.as_bytes());
        }
        update_len_prefixed(&mut ctx, directory_url.as_bytes());
        update_len_prefixed(&mut ctx, key_type.as_str().as_bytes());
        if let Some(profile) = profile {
            update_len_prefixed(&mut ctx, profile.as_bytes());
        }
        let hash = BASE64_URL_SAFE_NO_PAD.encode(ctx.finish());
        format!("cached_cert_{hash}")
    }
}

#[async_trait]
impl<P: AsRef<Path> + Send + Sync> CertCache for DirCache<P> {
    type EC = std::io::Error;
    async fn load_cert(&self, domains: &[String], directory_url: &str, cert_type: &CertType) -> Result<Option<Vec<u8>>, Self::EC> {
        let file_name = Self::cached_cert_file_name(domains, directory_url, cert_type);
        self.read_if_exist(file_name).await
    }
    async fn store_cert(&self, domains: &[String], directory_url: &str, cert_type: &CertType, cert: &[u8]) -> Result<(), Self::EC> {
        let file_name = Self::cached_cert_file_name(domains, directory_url, cert_type);
        self.write(file_name, cert).await
    }
}

#[async_trait]
impl<P: AsRef<Path> + Send + Sync> AccountCache for DirCache<P> {
    type EA = std::io::Error;
    async fn load_account(&self, contact: &[String], directory_url: &str) -> Result<Option<Vec<u8>>, Self::EA> {
        let file_name = Self::cached_account_file_name(contact, directory_url);
        self.read_if_exist(file_name).await
    }

    async fn store_account(&self, contact: &[String], directory_url: &str, account: &[u8]) -> Result<(), Self::EA> {
        let file_name = Self::cached_account_file_name(contact, directory_url);
        self.write(file_name, account).await
    }
}

#[cfg(test)]
mod tests {
    use super::{encode_leb128, DirCache};
    use crate::{CertCache, CertType, KeyType};
    use std::path::Path;

    #[test]
    fn leb128_vectors() {
        let encode = |v| encode_leb128(v).collect::<Vec<_>>();
        assert_eq!(encode(0), vec![0x00]);
        assert_eq!(encode(1), vec![0x01]);
        assert_eq!(encode(127), vec![0x7f]);
        assert_eq!(encode(128), vec![0x80, 0x01]);
        assert_eq!(encode(300), vec![0xac, 0x02]);
        assert_eq!(encode(16_384), vec![0x80, 0x80, 0x01]);
    }

    #[test]
    fn cert_file_name_sorts_dedups_and_separates_fields() {
        let dir = "https://acme-v02.api.letsencrypt.org/directory";
        let name = |domains: &[&str], ct: CertType| {
            let domains: Vec<String> = domains.iter().map(|&d| d.into()).collect();
            DirCache::<&Path>::cached_cert_file_name(&domains, dir, &ct)
        };
        let a = name(&["b.example.com", "a.example.com", "b.example.com"], CertType::default());
        let b = name(&["a.example.com", "b.example.com"], CertType::default());
        assert_eq!(a, b);
        assert_eq!(a, "cached_cert_wfANazW_5j-DeIgQ-rMVWLlom25x6lQKHUTbbQTBShw");

        let none_profile = name(&["a.example.com"], CertType::default());
        assert_ne!(none_profile, name(&["a.example.com"], CertType::default().with_profile("")));
        assert_ne!(none_profile, name(&["a.example.com"], CertType::default().with_profile("shortlived")));
        assert_ne!(none_profile, name(&["a.example.com"], CertType::new(KeyType::EcdsaP256)));
        assert_ne!(name(&["ab", "c"], CertType::default()), name(&["a", "bc"], CertType::default()));
    }

    #[test]
    fn write_replaces_and_is_private() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = DirCache::new(tmp.path());
        let domains = vec!["example.com".to_owned()];
        let ct = CertType::default();
        futures::executor::block_on(cache.store_cert(&domains, "https://dir.test", &ct, b"first")).unwrap();
        futures::executor::block_on(cache.store_cert(&domains, "https://dir.test", &ct, b"second")).unwrap();
        let loaded = futures::executor::block_on(cache.load_cert(&domains, "https://dir.test", &ct)).unwrap();
        assert_eq!(loaded.as_deref(), Some(b"second".as_slice()));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let file = tmp
                .path()
                .join(DirCache::<&Path>::cached_cert_file_name(&domains, "https://dir.test", &ct));
            assert_eq!(std::fs::metadata(file).unwrap().permissions().mode() & 0o777, 0o600);
        }
    }
}
