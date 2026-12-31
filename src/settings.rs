//! Settings come from the environment, and from `settings.env` in the data folder, which `setup` and `move` write.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use anyhow::{Context, Result};

use crate::core::{ApiError, Settings};
use crate::former;

static KEPT: OnceLock<BTreeMap<String, String>> = OnceLock::new();
// A write replaces the whole file. Two changes must each read what the previous one saved.
static EDIT: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

thread_local! {
    /// Settings that are only tried. They count instead of the file while `with` runs.
    static TRIED: RefCell<Option<BTreeMap<String, String>>> = const { RefCell::new(None) };
}

/// Runs something as if the file held these settings.
fn with<T>(settings: BTreeMap<String, String>, work: impl FnOnce() -> T) -> T {
    TRIED.set(Some(settings));
    let done = work();
    TRIED.set(None);
    done
}

const FILE: &str = "settings.env";

pub(crate) fn read(data: &Path) -> Result<BTreeMap<String, String>> {
    written(data).map(former::renamed)
}

/// The file as it is, also with names of before.
fn written(data: &Path) -> Result<BTreeMap<String, String>> {
    let file = data.join(FILE);
    let text = match std::fs::read_to_string(&file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        text => text.with_context(|| format!("cannot read {}", file.display()))?,
    };
    let pair =
        |line: &str| line.split_once('=').map(|(name, value)| (name.trim().to_owned(), bare(value.trim()).to_owned()));
    Ok(text.lines().filter(|l| !l.trim_start().starts_with('#')).filter_map(pair).collect())
}

fn is_quoted(value: &str) -> bool {
    value.len() > 1 && ['"', '\''].iter().any(|q| value.starts_with(*q) && value.ends_with(*q))
}

/// People put quotes around a value, as they do for a shell or for Docker.
fn bare(value: &str) -> &str {
    if is_quoted(value) { &value[1..value.len() - 1] } else { value }
}

/// The logins of `WAVEPOST_BASIC_AUTH`. A part without a colon is no login, so that comma belongs to the password before it.
pub fn logins(text: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let mut commas = String::new();
    for part in text.split(',') {
        match all.last_mut().filter(|_| !part.contains(':')) {
            Some(last) => {
                commas.push(',');
                if !part.trim().is_empty() {
                    last.push_str(&std::mem::take(&mut commas));
                    last.push_str(part.trim_end());
                }
            }
            None if part.trim().is_empty() => {}
            None => {
                commas.clear();
                all.push(part.trim().to_owned());
            }
        }
    }
    all
}

/// Every setting there is. A name that is not here does nothing, and `unknown` finds it.
const KNOWN: &[&str] = &[
    "WAVEPOST_AUTO_UPDATE",
    "WAVEPOST_BACKUP_KEY",
    "WAVEPOST_BACKUP_PASSWORD",
    "WAVEPOST_BASE_PATH",
    "WAVEPOST_CALL_INSIDE",
    "WAVEPOST_CLUSTER",
    "WAVEPOST_CLUSTER_SHARDS",
    "WAVEPOST_BASIC_AUTH",
    "WAVEPOST_BRAND_HELP",
    "WAVEPOST_BRAND_LOGO",
    "WAVEPOST_BRAND_NAME",
    "WAVEPOST_CA_FILE",
    "WAVEPOST_CORS_ORIGINS",
    "WAVEPOST_DATA",
    "WAVEPOST_DEVICE_NAME",
    "WAVEPOST_GUESTS",
    "WAVEPOST_HTTPS",
    "WAVEPOST_HTTPS_CA",
    "WAVEPOST_HTTPS_LISTEN",
    "WAVEPOST_KEEP_CONTACTS",
    "WAVEPOST_KEEP_CONTENT",
    "WAVEPOST_KEEP_EVENTS_DAYS",
    "WAVEPOST_KEEP_FILES_DAYS",
    "WAVEPOST_KEEP_MESSAGES_DAYS",
    "WAVEPOST_KEY",
    "WAVEPOST_LANGUAGE",
    "WAVEPOST_LISTEN",
    "WAVEPOST_LOG",
    "WAVEPOST_MEDIA_HOSTS",
    "WAVEPOST_MYSQL",
    "WAVEPOST_NEW_CHATS_PER_DAY",
    "WAVEPOST_NEW_CHATS_PER_MINUTE",
    "WAVEPOST_POSTGRES",
    "WAVEPOST_POSTGRES_SCHEMA",
    "WAVEPOST_OPEN_REFERENCE",
    "WAVEPOST_PROXY",
    "WAVEPOST_S3_BUCKET",
    "WAVEPOST_S3_ENDPOINT",
    "WAVEPOST_S3_KEY_ID",
    "WAVEPOST_S3_PATH_STYLE",
    "WAVEPOST_S3_PREFIX",
    "WAVEPOST_S3_REGION",
    "WAVEPOST_S3_SECRET",
    "WAVEPOST_SEAL_KEY",
    "WAVEPOST_SPEECH_KEY",
    "WAVEPOST_SPEECH_MODEL",
    "WAVEPOST_SPEECH_URL",
    "WAVEPOST_SPEECH_VOICE",
    "WAVEPOST_STANDBY",
    "WAVEPOST_THREADS",
    "WAVEPOST_TLS_CERT",
    "WAVEPOST_TLS_KEY",
    "WAVEPOST_TRANSCRIPT_MODEL",
    "WAVEPOST_UPDATE_CHECK",
    "WAVEPOST_WEBHOOK",
    "WAVEPOST_WEBHOOK_EVENTS",
    "WAVEPOST_WEBHOOK_SECRET",
    "WAVEPOST_WUZAPI_FORMAT",
];

/// A setting that has a value, and where it comes from.
#[derive(Debug, Clone, serde::Serialize, schemars::JsonSchema)]
pub struct Active {
    pub name: &'static str,
    /// Nothing for a secret.
    pub value: Option<String>,
    /// `environment`, or `file` for the settings file in the data folder and for a secret in a file of its own.
    pub from: &'static str,
}

/// Every setting that is not left at its default. A password in an address is hidden, and so is the user before it.
pub fn active() -> Vec<Active> {
    let hidden = |name: &str| {
        ["WAVEPOST_KEY", "WAVEPOST_SEAL_KEY", "WAVEPOST_SPEECH_KEY"].contains(&name)
            || ["PASSWORD", "SECRET", "AUTH", "KEY_ID"].iter().any(|part| name.ends_with(part))
    };
    let shown = |value: String| match reqwest::Url::parse(&value) {
        Ok(mut url) if url.password().is_some() || url.query().is_some() => {
            let _ = (url.set_username(""), url.set_password(None));
            url.set_query(None);
            url.to_string()
        }
        _ => value,
    };
    let one = |name: &&'static str| {
        let here = former::var(name).is_some_and(|v| !v.trim().is_empty());
        let value = env(&[name])?;
        let value = (!hidden(name)).then(|| value.split(',').map(|v| shown(v.trim().to_owned())).collect::<Vec<_>>());
        let value = value.map(|parts| parts.join(", "));
        Some(Active { name, value, from: if here { "environment" } else { "file" } })
    };
    KNOWN.iter().filter_map(one).collect()
}

/// Web pages that may call the API from a browser, such as `https://app.example.com`.
pub fn cors() -> Result<Vec<axum::http::HeaderValue>> {
    let text = env(&["WAVEPOST_CORS_ORIGINS"]).unwrap_or_default();
    let origin = |one: &str| {
        let whole = reqwest::Url::parse(one).is_ok_and(|u| u.has_host() && u.origin().ascii_serialization() == one);
        anyhow::ensure!(whole, "WAVEPOST_CORS_ORIGINS: {one:?} is no origin. Write it like https://app.example.com.");
        Ok(axum::http::HeaderValue::from_str(one)?)
    };
    text.split(',').map(str::trim).filter(|o| !o.is_empty()).map(origin).collect()
}

/// Whether somebody turned a setting off that is on by itself.
pub fn turned_off(name: &str) -> bool {
    env(&[name]).is_some_and(|v| matches!(v.to_lowercase().as_str(), "no" | "false" | "0" | "off"))
}

/// Names that look like a setting and are none, usually a typing error.
pub fn unknown() -> Vec<String> {
    let mut names: Vec<String> = std::env::vars_os().filter_map(|(name, _)| name.into_string().ok()).collect();
    names.extend(KEPT.get().into_iter().flat_map(|kept| kept.keys().cloned()));
    names.retain(|n| match former::today(n) {
        Some(new) => !known(&new),
        None => n.starts_with("WAVEPOST_") && !known(n),
    });
    // What a shard gets from its parent is no setting of anybody.
    names.retain(|n| crate::cluster::shard().is_none() || !n.starts_with("WAVEPOST_SHARD"));
    names.sort();
    names.dedup();
    names
}

fn known(name: &str) -> bool {
    KNOWN.contains(&name) || name.strip_suffix("_FILE").is_some_and(|name| KNOWN.contains(&name))
}

/// Settings that count under the name they had up to 1.2.
pub fn with_old_names(data: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::env::vars_os().filter_map(|(name, _)| name.into_string().ok()).collect();
    names.extend(written(data).unwrap_or_default().into_keys());
    let counts = |n: &&String| former::today(n).is_some_and(|new| known(&new) && !names.contains(&new));
    let mut old: Vec<String> = names.iter().filter(counts).cloned().collect();
    old.sort();
    old.dedup();
    old
}

/// Reads the file once, before anything asks for a setting. A secret can stand in a file of its own, the way Docker
/// and Kubernetes give them: `WAVEPOST_POSTGRES_FILE` names the file with what belongs in `WAVEPOST_POSTGRES`.
pub fn load(data: &Path) -> Result<()> {
    let kept = read(data).inspect_err(|e| eprintln!("{e:#}. Its settings are not used."));
    let mut kept = kept.unwrap_or_default();
    for name in KNOWN {
        let Some(file) = former::var(&format!("{name}_FILE")) else { continue };
        let value = std::fs::read_to_string(&file).with_context(|| format!("{name}_FILE names {file}"))?;
        let value = former::from_file(name, value.trim_end_matches(['\r', '\n']).to_owned());
        kept.insert((*name).to_owned(), value);
    }
    let _ = KEPT.set(kept);
    Ok(())
}

/// What stands in the file and in files of its own, for a shard, which has another data folder.
pub(crate) fn kept() -> BTreeMap<String, String> {
    KEPT.get().cloned().unwrap_or_default()
}

/// Trusts the certificates that the owner named, before anything speaks HTTPS.
pub fn certificates() -> Result<()> {
    env(&["WAVEPOST_CA_FILE"]).map_or(Ok(()), |file| crate::tls::trust(&file).map(drop))
}

/// Where it listens. Hosting panels tell a program its port in `PORT`, and expect it to hear the whole network there.
pub fn listen() -> Result<String> {
    if let Some(at) = env(&["WAVEPOST_LISTEN"]) {
        return Ok(at);
    }
    let Some(port) = std::env::var("PORT").ok().filter(|p| !p.trim().is_empty()) else {
        return Ok("127.0.0.1:3000".into());
    };
    let port: u16 = port.trim().parse().with_context(|| format!("PORT is a number, not \"{port}\""))?;
    Ok(format!("0.0.0.0:{port}"))
}

/// The certificate for HTTPS and its key. Nothing means plain HTTP.
pub fn https() -> Result<Option<crate::https::Files>> {
    match (env(&["WAVEPOST_TLS_CERT"]), env(&["WAVEPOST_TLS_KEY"])) {
        (None, None) => Ok(None),
        (Some(certificate), Some(key)) => {
            anyhow::ensure!(
                !format!("{certificate}{key}").contains("-----BEGIN"),
                "WAVEPOST_TLS_CERT and WAVEPOST_TLS_KEY take the path of a file, not what is in it."
            );
            Ok(Some(crate::https::Files { certificate: certificate.into(), key: key.into() }))
        }
        _ => anyhow::bail!("WAVEPOST_TLS_CERT and WAVEPOST_TLS_KEY go together. Set both or none."),
    }
}

/// How somebody at another computer names this server for ssh. The address they came in through is the best guess.
pub fn ssh_target() -> String {
    let came = std::env::var("SSH_CONNECTION").ok().filter(|text| !text.is_empty());
    let at = came.as_deref().and_then(|text| text.split(' ').nth(2));
    let who = std::env::var("SUDO_USER").or_else(|_| std::env::var("USER")).ok();
    match (who, at) {
        (Some(who), Some(at)) => format!("{who}@{at}"),
        _ => "YOUR-SERVER".into(),
    }
}

pub fn base_path_now() -> Result<String> {
    base_path(&env(&["WAVEPOST_BASE_PATH", "APP_BASE_PATH"]).unwrap_or_default())
}

/// The certificate that WavePost gets itself, and the address where it shows it. It stands beside `WAVEPOST_LISTEN`, which
/// stays plain for programs on this computer.
pub fn own_https() -> Result<Option<(crate::https::Own, String)>> {
    let Some(names) = env(&["WAVEPOST_HTTPS"]).filter(|text| text.trim() != "no") else { return Ok(None) };
    anyhow::ensure!(
        https()?.is_none(),
        "WAVEPOST_HTTPS gets a certificate, and WAVEPOST_TLS_CERT names one that is there. Set one of the two."
    );
    let own = crate::https::Own::read(&names, env(&["WAVEPOST_HTTPS_CA"]))?;
    Ok(Some((own, env(&["WAVEPOST_HTTPS_LISTEN"]).unwrap_or_else(|| "[::]:443".into()))))
}

/// The first of these names that has a value. The environment wins over the file.
pub fn env(names: &[&str]) -> Option<String> {
    let kept = |name: &&str| {
        TRIED.with_borrow(|tried| tried.as_ref().or_else(|| KEPT.get()).and_then(|k| k.get(*name).cloned()))
    };
    let found = names.iter().find_map(|n| former::var(n)).filter(|v| !v.trim().is_empty());
    found.or_else(|| names.iter().find_map(kept)).filter(|v| !v.trim().is_empty())
}

/// A setting that is yes or no, and yes when nobody set it. One that turns something off may not fail silently.
pub fn yes(name: &str) -> Result<bool> {
    match env(&[name]).map(|v| v.trim().to_lowercase()).as_deref() {
        None | Some("yes" | "true" | "1" | "on") => Ok(true),
        Some("no" | "false" | "0" | "off") => Ok(false),
        Some(other) => anyhow::bail!("{name} is yes or no, not \"{other}\"."),
    }
}

/// Which updates are installed without anybody asking for it.
pub fn alone() -> Result<crate::update::Alone> {
    use crate::update::Alone;
    match env(&["WAVEPOST_AUTO_UPDATE"]).map(|v| v.trim().to_lowercase()).as_deref() {
        None | Some("whatsapp") => Ok(Alone::WhatsApp),
        Some("all") => Ok(Alone::All),
        Some("no") => Ok(Alone::No),
        Some(other) => anyhow::bail!("WAVEPOST_AUTO_UPDATE is whatsapp, all or no, not \"{other}\"."),
    }
}

/// Where the newest version is looked up. Nothing when somebody turned that off.
pub fn releases() -> Result<Option<String>> {
    // A test build may look elsewhere, and a release never.
    let other = cfg!(debug_assertions).then(|| std::env::var("TRY_RELEASES").ok()).flatten();
    Ok(yes("WAVEPOST_UPDATE_CHECK")?.then(|| other.unwrap_or_else(|| crate::update::RELEASES.to_owned())))
}

/// A path as people write it, `whatsapp/` or `/whatsapp`, in the form that goes in front of an address.
pub fn base_path(text: &str) -> Result<String> {
    let path = text.trim().trim_matches('/');
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/');
    anyhow::ensure!(path.chars().all(plain), "WAVEPOST_BASE_PATH is a path such as /whatsapp");
    Ok(if path.is_empty() { String::new() } else { format!("/{path}") })
}

/// Changes the file for the next start, once it is certain that the server starts with it. Nothing takes a setting away.
/// Returns every setting as it will be.
pub fn change(data: &Path, changes: BTreeMap<String, Option<String>>) -> Result<Vec<Active>, ApiError> {
    let _edit = EDIT.lock();
    let mut all = read(data)?;
    for (name, value) in changes {
        if !KNOWN.contains(&name.as_str()) && !CHATWOOT.contains(&name.as_str()) {
            let text = format!("There is no setting {name}. https://wavepost.dev/docs/settings lists all of them.");
            return Err(ApiError::new(422, "SETTING_UNKNOWN", text));
        }
        if name == "WAVEPOST_DATA" {
            let text =
                "WAVEPOST_DATA says where this file is, so it cannot stand in it. Set it where the server is started.";
            return Err(ApiError::new(422, "SETTING_NOT_HERE", text));
        }
        if [name.clone(), format!("{name}_FILE")].iter().any(|n| former::var(n).is_some_and(|v| !v.trim().is_empty())) {
            let text = format!(
                "{name} is set where the server is started, such as its compose file, and counts more than what is set here. Change it there."
            );
            return Err(ApiError::new(409, "SETTING_FROM_ENVIRONMENT", text));
        }
        match value.filter(|v| !v.trim().is_empty()) {
            // A line break would start another setting.
            Some(value) => all.insert(name, value.replace(['\r', '\n'], "")),
            None => all.remove(&name),
        };
    }
    let kept = kept();
    // What came from a file of its own is not in this one, and still counts at the next start.
    let from_files = kept.into_iter().filter(|(name, _)| former::var(&format!("{name}_FILE")).is_some());
    let next: BTreeMap<String, String> = all.clone().into_iter().chain(from_files).collect();
    let tried = with(next, || {
        let settings = server(false, "", "")?;
        let proxies = crate::engine::Proxy::several(settings.proxy.as_deref().unwrap_or_default());
        proxies.map_err(|e| anyhow::anyhow!(e.message)).context("WAVEPOST_PROXY")?;
        settings.bucket.as_ref().map(crate::bucket::Remote::open).transpose()?;
        let port = listen()?.rsplit_once(':').is_some_and(|(_, port)| port.parse::<u16>().is_ok());
        anyhow::ensure!(port, "WAVEPOST_LISTEN is an address and a port, such as 0.0.0.0:3000");
        for file in https()?.into_iter().flat_map(|f| [f.certificate, f.key]) {
            std::fs::read(&file).with_context(|| format!("cannot read {}", file.display()))?;
        }
        own_https()?;
        if let Some(file) = env(&["WAVEPOST_CA_FILE"]) {
            std::fs::read(&file).with_context(|| format!("cannot read {file}"))?;
        }
        threads(1)?;
        anyhow::Ok(active())
    });
    let after = tried.map_err(|e| ApiError::new(422, "SETTING_INVALID", format!("Nothing was changed. {e:#}")))?;
    write(data, &all)?;
    Ok(after)
}

/// More threads than this made nothing faster on a 64 core machine, and the slowest first requests 80 times slower.
const THREADS: usize = 8;

/// How many threads answer.
pub fn threads(cores: usize) -> Result<usize> {
    let threads = env(&["WAVEPOST_THREADS"]).map_or(Ok(cores.min(THREADS)), |v| v.trim().parse());
    Ok(threads.context("WAVEPOST_THREADS is a number")?.max(1))
}

/// Everything the server starts with. The two secrets come from files of their own.
pub fn server(demo: bool, key: &str, webhook_secret: &str) -> Result<Settings> {
    let number = |name: &'static str, what: &str| {
        let parsed = env(&[name]).map(|v| v.trim().parse::<i64>()).transpose();
        parsed.with_context(|| format!("{name} is a number{what}"))
    };
    let keep = crate::keep::Keep::days(
        number("WAVEPOST_KEEP_EVENTS_DAYS", " of days")?.unwrap_or(30),
        number("WAVEPOST_KEEP_MESSAGES_DAYS", " of days")?.unwrap_or(0),
        number("WAVEPOST_KEEP_FILES_DAYS", " of days")?,
        turned_off("WAVEPOST_KEEP_CONTENT"),
    );
    let own = env(&["WAVEPOST_BASIC_AUTH", "APP_BASIC_AUTH"]).map(|text| logins(&text)).unwrap_or_default();
    if own.iter().any(|l| l.ends_with(':')) {
        anyhow::bail!("WAVEPOST_BASIC_AUTH has a user without a password. Write user:password.");
    }
    let guests: usize =
        env(&["WAVEPOST_GUESTS"]).map_or(Ok(0), |v| v.parse()).context("WAVEPOST_GUESTS is a number")?;
    if guests > 0 && !demo {
        anyhow::bail!("WAVEPOST_GUESTS gives keys to anyone who asks, so it works only together with --demo.");
    }
    Ok(Settings {
        link_wait: None,
        guests,
        demo,
        keep,
        base_path: base_path(&env(&["WAVEPOST_BASE_PATH", "APP_BASE_PATH"]).unwrap_or_default())?,
        owner_secrets: own.into_iter().chain([key.to_owned()]).collect(),
        webhook_url: env(&["WAVEPOST_WEBHOOK", "WHATSAPP_WEBHOOK"]),
        webhook_secret: webhook_secret.to_owned(),
        webhook_events: env(&["WAVEPOST_WEBHOOK_EVENTS", "WHATSAPP_WEBHOOK_EVENTS"]),
        wuzapi_json: env(&["WAVEPOST_WUZAPI_FORMAT", "WEBHOOK_FORMAT"]).as_deref() == Some("json"),
        chatwoot: chatwoot()?,
        new_chats_per_minute: number("WAVEPOST_NEW_CHATS_PER_MINUTE", "")?.unwrap_or(6),
        new_chats_per_day: number("WAVEPOST_NEW_CHATS_PER_DAY", "")?,
        answer_within: 30,
        media_hosts: env(&["WAVEPOST_MEDIA_HOSTS"])
            .map(|hosts| hosts.split(',').map(|h| h.trim().to_owned()).filter(|h| !h.is_empty()).collect())
            .unwrap_or_default(),
        stay_outside: !yes("WAVEPOST_CALL_INSIDE")?,
        bucket: bucket(),
        copy: copy()?,
        cors: cors()?,
        proxy: env(&["WAVEPOST_PROXY", "WHATSAPP_PROXY"]),
        name_on_phone: env(&["WAVEPOST_DEVICE_NAME", "APP_OS"]),
        closed_reference: turned_off("WAVEPOST_OPEN_REFERENCE"),
        no_names: turned_off("WAVEPOST_KEEP_CONTACTS"),
        alone: alone()?,
        releases: releases()?.filter(|at| !demo || at != crate::update::RELEASES),
        speech: speech()?,
        face: face(&crate::cli::data())?.into(),
    })
}

/// How the pages look and in which language.
/// The name, the logo and the language of the pages.
pub fn face(data: &Path) -> Result<crate::face::Face> {
    let wish = crate::face::Wish {
        name: env(&["WAVEPOST_BRAND_NAME"]),
        logo: env(&["WAVEPOST_BRAND_LOGO"]),
        help: env(&["WAVEPOST_BRAND_HELP"]),
        language: env(&["WAVEPOST_LANGUAGE"]),
    };
    crate::face::Face::new(wish, Some(&crate::cluster::whole(data)))
}

/// The server that speaks and listens. A key alone means OpenAI itself, and listening also works without a server.
pub fn speech() -> Result<Option<crate::speech::Place>> {
    let (url, key) = (env(&["WAVEPOST_SPEECH_URL"]), env(&["WAVEPOST_SPEECH_KEY"]));
    let listens_with = env(&["WAVEPOST_TRANSCRIPT_MODEL"]).unwrap_or_else(|| "whisper-1".into());
    let inside = crate::inside::model(&listens_with).is_some();
    let meant = inside || !listens_with.starts_with("inside");
    anyhow::ensure!(
        meant,
        "WAVEPOST_TRANSCRIPT_MODEL is inside, inside-light, inside-large or a model of your speech server"
    );
    if url.is_none() && key.is_none() {
        return Ok(inside.then(|| crate::speech::Place { listens_with, ..Default::default() }));
    }
    let url = url.unwrap_or_else(|| "https://api.openai.com/v1".into());
    let whole = reqwest::Url::parse(url.trim()).is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.has_host());
    anyhow::ensure!(whole, "WAVEPOST_SPEECH_URL is an address such as http://localhost:5050/v1");
    Ok(Some(crate::speech::Place {
        url: url.trim().trim_end_matches('/').to_owned(),
        key,
        model: env(&["WAVEPOST_SPEECH_MODEL"]).unwrap_or_else(|| "tts-1".into()),
        voice: env(&["WAVEPOST_SPEECH_VOICE"]).unwrap_or_else(|| "alloy".into()),
        listens_with,
    }))
}

/// Adds settings to the file. One that is there already stays as it is.
pub fn keep(data: &Path, new: &[(&str, String)]) -> Result<()> {
    let _edit = EDIT.lock();
    let mut all = read(data)?;
    let before = all.len();
    for (name, value) in new {
        // A line break would start another setting.
        all.entry((*name).to_owned()).or_insert_with(|| value.replace(['\r', '\n'], ""));
    }
    if all.len() == before {
        return Ok(());
    }
    write(data, &all)
}

/// Settings that came with the copy of another server. What belongs to this one stays: its address and its way to the
/// bucket. True when anything is different from now.
pub(crate) fn adopt(data: &Path, brought: &Path) -> Result<bool> {
    let _edit = EDIT.lock();
    let (now, mut all) = (read(data)?, read(brought)?);
    let own = ["S3_", "STANDBY", "BACKUP_PASSWORD", "LISTEN", "TLS_"];
    let own = |name: &str| name.strip_prefix("WAVEPOST_").is_some_and(|name| own.iter().any(|o| name.starts_with(o)));
    all.retain(|name, _| !own(name));
    all.extend(now.iter().filter(|(name, _)| own(name)).map(|(name, value)| (name.clone(), value.clone())));
    if all == now {
        return Ok(false);
    }
    write(brought, &all)?;
    Ok(true)
}

/// Gives one setting this value, also when it has another one.
pub(crate) fn set(data: &Path, name: &str, value: &str) -> Result<()> {
    let _edit = EDIT.lock();
    let mut all = read(data)?;
    all.insert(name.to_owned(), value.to_owned());
    write(data, &all)
}

#[cfg(unix)]
pub(crate) fn file(data: &Path) -> std::path::PathBuf {
    data.join(FILE)
}

fn write(data: &Path, all: &BTreeMap<String, String>) -> Result<()> {
    // Reading takes one pair of quotes away.
    let line = |(name, value): (&String, &String)| {
        if is_quoted(value) { format!("{name}=\"{value}\"\n") } else { format!("{name}={value}\n") }
    };
    let lines: String = all.iter().map(line).collect();
    let (file, next) = (data.join(FILE), data.join("settings.env.new"));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    // It holds logins and secrets.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut to = options.open(&next)?;
    std::io::Write::write_all(&mut to, lines.as_bytes())?;
    to.sync_all()?;
    std::fs::rename(next, file)?;
    Ok(crate::store::sync_dir(data)?)
}

/// The bucket for files. The names of GOWA work too, when its own switch for them is on.
pub fn bucket() -> Option<crate::bucket::Place> {
    let theirs = env(&["MEDIA_STORAGE"]).is_some_and(|v| v.trim().eq_ignore_ascii_case("s3"));
    let one = |ours: &str, name: &str| env(&[ours, name][..if theirs { 2 } else { 1 }]);
    Some(crate::bucket::Place {
        bucket: one("WAVEPOST_S3_BUCKET", "S3_BUCKET")?.trim().to_owned(),
        endpoint: one("WAVEPOST_S3_ENDPOINT", "S3_ENDPOINT").map(|e| e.trim().to_owned()),
        region: one("WAVEPOST_S3_REGION", "S3_REGION").map(|r| r.trim().to_owned()),
        prefix: one("WAVEPOST_S3_PREFIX", "S3_PREFIX").unwrap_or_default(),
        in_path: env(&["WAVEPOST_S3_PATH_STYLE"])
            .is_some_and(|v| matches!(v.trim().to_lowercase().as_str(), "yes" | "true" | "1" | "on")),
        key_id: one("WAVEPOST_S3_KEY_ID", "S3_ACCESS_KEY_ID").unwrap_or_default(),
        secret: one("WAVEPOST_S3_SECRET", "S3_SECRET_ACCESS_KEY").unwrap_or_default(),
    })
}

/// Where a live copy goes for reports.
pub fn copy() -> Result<Option<crate::mirror::Target>> {
    use crate::mirror::{Place, Target, mysql};
    let (postgres, mysql) = (env(&["WAVEPOST_POSTGRES"]), env(&["WAVEPOST_MYSQL"]));
    // Only one list says which changes wait.
    anyhow::ensure!(
        postgres.is_none() || mysql.is_none(),
        "WAVEPOST_POSTGRES and WAVEPOST_MYSQL are both set, and the copy goes to one server. Leave one of them out"
    );
    if let Some(address) = mysql {
        return Ok(Some(Target::Mysql(mysql::Address::parse(address.trim()).context("WAVEPOST_MYSQL")?)));
    }
    let Some(address) = postgres else { return Ok(None) };
    let address = crate::moves::Address::parse(address.trim()).context("WAVEPOST_POSTGRES")?;
    let schema = env(&["WAVEPOST_POSTGRES_SCHEMA"]).map(|s| s.trim().to_owned());
    Ok(Some(Target::Postgres(Place::new(address, schema))))
}

/// The names that GOWA uses for it, which work here as they are.
pub const CHATWOOT: &[&str] = &[
    "CHATWOOT_ENABLED",
    "CHATWOOT_URL",
    "CHATWOOT_ACCOUNT_ID",
    "CHATWOOT_API_TOKEN",
    "CHATWOOT_INBOX_ID",
    "CHATWOOT_INBOX_NAME",
    "CHATWOOT_WEBHOOK_URL",
    "CHATWOOT_WEBHOOK_SECRET",
    "CHATWOOT_IGNORE_JIDS",
    "CHATWOOT_REOPEN_CONVERSATION",
    "CHATWOOT_CONVERSATION_PENDING",
    "CHATWOOT_SIGN_MSG",
    "CHATWOOT_MESSAGE_DELETE",
    "CHATWOOT_REVOKE_ON_DELETE",
    "CHATWOOT_FORWARD_REST_SENDS",
    "CHATWOOT_DEVICE_ID",
];

/// A connection with Chatwoot from the environment.
pub fn chatwoot() -> Result<crate::chatwoot::FromEnvironment> {
    let on = |name: &str| {
        env(&[name]).is_some_and(|v| matches!(v.to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on"))
    };
    let Some(url) = env(&["CHATWOOT_URL"]).filter(|_| on("CHATWOOT_ENABLED")) else { return Ok(None) };
    let number = |name: &str| -> Result<Option<i64>> {
        env(&[name]).map(|v| v.trim().parse()).transpose().with_context(|| format!("{name} is a number"))
    };
    let skip: Vec<String> =
        env(&["CHATWOOT_IGNORE_JIDS"]).unwrap_or_default().split(',').map(|j| j.trim().to_owned()).collect();
    let webhook = env(&["CHATWOOT_WEBHOOK_URL"]);
    let wish = crate::chatwoot::Wish {
        url: url.trim().trim_end_matches('/').to_owned(),
        account_id: number("CHATWOOT_ACCOUNT_ID")?.context("CHATWOOT_ACCOUNT_ID is missing")?,
        token: env(&["CHATWOOT_API_TOKEN"]),
        inbox_id: number("CHATWOOT_INBOX_ID")?.filter(|id| *id > 0),
        inbox_name: env(&["CHATWOOT_INBOX_NAME"]),
        gateway: webhook.map(|w| w.split("/chatwoot/webhook").next().unwrap_or_default().to_owned()),
        secret: env(&["CHATWOOT_WEBHOOK_SECRET"]),
        skip_groups: skip.iter().any(|j| j == "@g.us"),
        skip_chats: skip
            .into_iter()
            .filter(|j| j.contains('@') && !j.starts_with('@'))
            .map(crate::ops::types::Address)
            .collect(),
        new_conversation: env(&["CHATWOOT_REOPEN_CONVERSATION"]).is_some_and(|v| v.eq_ignore_ascii_case("false")),
        pending: on("CHATWOOT_CONVERSATION_PENDING"),
        sign: on("CHATWOOT_SIGN_MSG"),
        keep_deleted: !on("CHATWOOT_MESSAGE_DELETE") && !on("CHATWOOT_REVOKE_ON_DELETE"),
        api_messages: on("CHATWOOT_FORWARD_REST_SENDS"),
        ..Default::default()
    };
    Ok(Some((env(&["CHATWOOT_DEVICE_ID"]), wish)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_in_the_program_and_the_docs_is_known() {
        let texts = [
            include_str!("main.rs"),
            include_str!("../docs/settings.md"),
            include_str!("cli.rs"),
            include_str!("backup.rs"),
            include_str!("settings.rs").split("#[cfg(test)]").next().unwrap(),
        ];
        let letter = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
        for text in texts {
            // The names a cluster gives to its shards are no settings.
            let ours = |w: &&str| w.starts_with("WAVEPOST_") && w.len() > 9 && !w.starts_with("WAVEPOST_SHARD");
            for name in text.split(|c| !letter(c)).filter(ours) {
                let in_a_file = name.strip_suffix("_FILE").is_some_and(|name| KNOWN.contains(&name));
                assert!(in_a_file || KNOWN.contains(&name), "{name} is missing");
            }
        }
        for name in KNOWN {
            assert!(texts[1].contains(name), "{name} is not in docs/settings.md");
        }
    }

    #[test]
    fn a_change_is_written_only_when_the_server_starts_with_it() {
        let dir = tempfile::tempdir().unwrap();
        let try_it = |changes: &[(&str, Option<&str>)]| {
            let changes = changes.iter().map(|(n, v)| ((*n).to_owned(), v.map(str::to_owned))).collect();
            change(dir.path(), changes).map_err(|e| (e.code, e.message))
        };
        let good = try_it(&[("WAVEPOST_KEEP_FILES_DAYS", Some("30")), ("WAVEPOST_S3_SECRET", Some("quiet"))]).unwrap();
        let shown: Vec<_> = good.iter().map(|a| (a.name, a.value.as_deref(), a.from)).collect();
        assert_eq!(shown, [("WAVEPOST_KEEP_FILES_DAYS", Some("30"), "file"), ("WAVEPOST_S3_SECRET", None, "file")]);
        for (name, value, code) in [
            ("WAVEPOST_KEEP_FILES_DAYS", "soon", "SETTING_INVALID"),
            ("WAVEPOST_LISTEN", "everywhere", "SETTING_INVALID"),
            ("WAVEPOST_TLS_CERT", "/no/such/file", "SETTING_INVALID"),
            ("WAVEPOST_CA_FILE", "/no/such/file", "SETTING_INVALID"),
            ("WAVEPOST_HTTPS", "my server", "SETTING_INVALID"),
            ("WAVEPOST_THREADS", "many", "SETTING_INVALID"),
            ("WAVEPOST_SPEECH_URL", "my server", "SETTING_INVALID"),
            ("WAVEPOST_GUESTS", "5", "SETTING_INVALID"),
            ("WAVEPOST_DATA", "/elsewhere", "SETTING_NOT_HERE"),
            ("WAVEPOST_KEEP_FILE_DAYS", "3", "SETTING_UNKNOWN"),
        ] {
            assert_eq!(try_it(&[(name, Some(value))]).unwrap_err().0, code, "{name}");
        }
        assert_eq!(read(dir.path()).unwrap().len(), 2, "nothing of what was refused is there");
        try_it(&[("WAVEPOST_KEEP_FILES_DAYS", None), ("WAVEPOST_BASE_PATH", Some("wa\r\nWAVEPOST_GUESTS=5"))])
            .unwrap_err();
        assert!(try_it(&[("WAVEPOST_KEEP_FILES_DAYS", None)]).unwrap().iter().all(|a| a.name == "WAVEPOST_S3_SECRET"));
        assert_eq!(env(&["WAVEPOST_S3_SECRET"]), None, "it counts from the next start on");
    }

    #[test]
    fn simultaneous_changes_keep_each_others_settings() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path();
        let together = std::sync::Barrier::new(8);
        std::thread::scope(|threads| {
            for i in 0..8 {
                let start = &together;
                threads.spawn(move || {
                    start.wait();
                    set(data, &format!("SETTING_{i}"), "saved").unwrap();
                });
            }
        });
        assert_eq!(read(data).unwrap().len(), 8);
    }

    #[test]
    fn what_it_keeps_it_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        assert!(read(dir.path()).unwrap().is_empty());
        let secret = "a=b #c, \"d\"";
        keep(dir.path(), &[("LOGIN", secret.into()), ("TWO", "one\r\nEVIL=1".into())]).unwrap();
        // What is there stays, and a run that adds nothing does not touch the file.
        keep(dir.path(), &[("LOGIN", "another".into()), ("NEW", "3".into())]).unwrap();
        keep(dir.path(), &[("NEW", "4".into())]).unwrap();
        let kept = [("LOGIN", secret), ("NEW", "3"), ("TWO", "oneEVIL=1")];
        assert_eq!(read(dir.path()).unwrap(), kept.map(|(n, v)| (n.to_owned(), v.to_owned())).into());
        let files: Vec<_> = std::fs::read_dir(dir.path()).unwrap().map(|f| f.unwrap().file_name()).collect();
        assert_eq!(files, [FILE]);
        #[cfg(unix)]
        {
            let about = std::fs::metadata(dir.path().join(FILE)).unwrap();
            assert_eq!(std::os::unix::fs::PermissionsExt::mode(&about.permissions()) & 0o777, 0o600);
        }
    }

    #[test]
    fn a_login_keeps_its_commas_and_a_value_loses_its_quotes() {
        for (text, wanted) in [
            ("ana:secret", &["ana:secret"][..]),
            (" ana:secret , budi:other, ", &["ana:secret", "budi:other"]),
            ("ana:a,b,,c,budi:x", &["ana:a,b,,c", "budi:x"]),
            (",, ", &[]),
            ("ana:", &["ana:"]),
        ] {
            assert_eq!(logins(text), wanted, "{text}");
        }
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(FILE), "A=\"ana:secret\"\nB='x y'\nC=\"\nD=it's\n").unwrap();
        keep(dir.path(), &[("E", "\"as it is\"".into())]).unwrap();
        // Written and read once more, each value is still the same.
        for more in ["F", "G"] {
            let kept = read(dir.path()).unwrap();
            let values: Vec<&str> = kept.values().take(5).map(String::as_str).collect();
            assert_eq!(values, ["ana:secret", "x y", "\"", "it's", "\"as it is\""]);
            keep(dir.path(), &[(more, "1".into())]).unwrap();
        }
    }

    #[test]
    fn a_damaged_file_loses_no_setting() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(FILE);
        std::fs::write(&file, "# mine\n\nLOGIN = made:up \nno sign\n#OFF=1\n\0\0\nLAST=2").unwrap();
        keep(dir.path(), &[("NEW", "3".into())]).unwrap();
        let kept = [("LAST", "2"), ("LOGIN", "made:up"), ("NEW", "3")];
        assert_eq!(read(dir.path()).unwrap(), kept.map(|(n, v)| (n.to_owned(), v.to_owned())).into());

        // One that is not text cannot be added to without losing what is in it.
        let broken = b"LOGIN=made:up\nNAME=\xff\n";
        std::fs::write(&file, broken).unwrap();
        assert!(keep(dir.path(), &[("NEW", "3".into())]).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), broken);
    }
}
