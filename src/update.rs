//! Whether a newer WavePost is out. It is looked up once a day, and never when `WAVEPOST_UPDATE_CHECK` says no.

use std::sync::{LazyLock, Weak};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use parking_lot::Mutex;
use schemars::JsonSchema;
use serde::Serialize;

use crate::core::{Core, now};

/// Leads to the page of the newest release. The API of GitHub answers an address 60 times an hour and then no more, which a
/// host shared by many reaches. This page has no such limit.
pub const RELEASES: &str = "https://github.com/blackshrub/wavepost/releases/latest";
/// A program that ends again right after its start asks nobody.
const FIRST: Duration = Duration::from_secs(10);
const DAY: Duration = Duration::from_secs(86_400);
/// A project that got a new name leads there first.
const HOPS: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Release {
    pub version: String,
    /// The page that says what is new in it.
    pub page: String,
}

/// Which releases are installed without anybody asking for it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Alone {
    /// Those that only follow a change of WhatsApp.
    #[default]
    WhatsApp,
    All,
    No,
}

/// When somebody answered the last time, and with what.
pub(crate) type Known = Mutex<Option<(i64, Release)>>;

/// The version of this program. A test build may be told to be another one, and a release never.
pub fn running() -> &'static str {
    static TOLD: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("TRY_VERSION").ok());
    let told = if cfg!(debug_assertions) { TOLD.as_deref() } else { None };
    told.unwrap_or(env!("CARGO_PKG_VERSION"))
}

/// What orders two versions. `1.2.0-dev` comes before `1.2.0`.
fn rank(version: &str) -> Option<([u64; 3], bool)> {
    let (numbers, finished) = version.split_once('-').map_or((version, true), |(numbers, _)| (numbers, false));
    let numbers: Vec<u64> = numbers.split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    Some((numbers.try_into().ok()?, finished))
}

pub(crate) fn newer(version: &str, than: &str) -> bool {
    rank(version).zip(rank(than)).is_some_and(|(this, that)| this > that)
}

/// Asks for the newest release. The question holds nothing about this server or its numbers.
pub async fn newest(releases: &str) -> Result<Release> {
    let client = crate::tls::client(crate::tls::trusting())
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(20))
        .user_agent("WavePost")
        .build()?;
    let mut at: reqwest::Url = releases.parse()?;
    for _ in 0..HOPS {
        let answer = client.get(at.clone()).send().await?;
        let to = answer.headers().get(reqwest::header::LOCATION).and_then(|to| to.to_str().ok());
        let to = at.join(to.with_context(|| format!("it answered with {}", answer.status()))?)?;
        ensure!(to.origin() == at.origin(), "it leads to {}", to.origin().ascii_serialization());
        if let Some((_, tag)) = to.path().split_once("/releases/tag/") {
            let version = tag.strip_prefix('v').unwrap_or(tag);
            ensure!(rank(version).is_some(), "the newest release has no version as its name");
            return Ok(Release { version: version.into(), page: to.into() });
        }
        at = to;
    }
    anyhow::bail!("it leads nowhere")
}

impl Core {
    /// Looks once. Without an answer, what was known stays.
    pub async fn look_for_update(&self) {
        let Some(releases) = &self.settings.releases else { return };
        match newest(releases).await {
            Ok(found) => {
                let before = self.update.lock().replace((now(), found.clone()));
                if newer(&found.version, running()) && before.is_none_or(|(_, known)| known != found) {
                    tracing::info!(
                        "WavePost {} is out, this is {}. What is new: {}",
                        found.version,
                        running(),
                        found.page
                    );
                }
            }
            // A server without a way out would say this every day.
            Err(e) => tracing::debug!("The newest version could not be looked up: {e:#}"),
        }
    }

    /// The newer release, when there is one.
    pub fn update(&self) -> Option<Release> {
        self.update.lock().as_ref().map(|(_, found)| found).filter(|found| newer(&found.version, running())).cloned()
    }
}

pub(crate) async fn run(core: Weak<Core>) {
    let mut wait = FIRST;
    loop {
        tokio::time::sleep(wait).await;
        let Some(core) = core.upgrade() else { return };
        core.look_for_update().await;
        wait = DAY;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_version_is_told_from_an_older_one() {
        for (this, that) in [("1.2.0", "1.1.9"), ("1.10.0", "1.9.3"), ("2.0.0", "1.99.99"), ("1.2.0", "1.2.0-dev")] {
            assert!(newer(this, that) && !newer(that, this), "{this} and {that}");
        }
        assert!(!newer("1.1.0", "1.1.0") && !newer("1.1.0", "1.2.0-dev"));
        for odd in ["", "latest", "1.2", "1.2.3.4", "1.x.0", "nightly-9.9.9", "-9.9.9"] {
            assert!(!newer(odd, "0.0.1"), "{odd}");
        }
    }
}
