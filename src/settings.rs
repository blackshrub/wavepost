//! Settings come from the environment, and from `settings.env` in the data folder, which `setup` and `move` write.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use anyhow::{Context, Result};

static KEPT: OnceLock<BTreeMap<String, String>> = OnceLock::new();

const FILE: &str = "settings.env";

fn read(data: &Path) -> Result<BTreeMap<String, String>> {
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

/// The logins of `WIGWAG_BASIC_AUTH`. A part without a colon is no login, so that comma belongs to the password before it.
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
    "WIGWAG_BACKUP_PASSWORD",
    "WIGWAG_BASE_PATH",
    "WIGWAG_BASIC_AUTH",
    "WIGWAG_CA_FILE",
    "WIGWAG_CORS_ORIGINS",
    "WIGWAG_DATA",
    "WIGWAG_DEVICE_NAME",
    "WIGWAG_GUESTS",
    "WIGWAG_KEEP_CONTACTS",
    "WIGWAG_KEEP_CONTENT",
    "WIGWAG_KEEP_EVENTS_DAYS",
    "WIGWAG_KEEP_FILES_DAYS",
    "WIGWAG_KEEP_MESSAGES_DAYS",
    "WIGWAG_KEY",
    "WIGWAG_LISTEN",
    "WIGWAG_LOG",
    "WIGWAG_MEDIA_HOSTS",
    "WIGWAG_NEW_CHATS_PER_DAY",
    "WIGWAG_NEW_CHATS_PER_MINUTE",
    "WIGWAG_POSTGRES",
    "WIGWAG_POSTGRES_SCHEMA",
    "WIGWAG_OPEN_REFERENCE",
    "WIGWAG_PROXY",
    "WIGWAG_S3_BUCKET",
    "WIGWAG_S3_ENDPOINT",
    "WIGWAG_S3_KEY_ID",
    "WIGWAG_S3_PATH_STYLE",
    "WIGWAG_S3_PREFIX",
    "WIGWAG_S3_REGION",
    "WIGWAG_S3_SECRET",
    "WIGWAG_THREADS",
    "WIGWAG_TLS_CERT",
    "WIGWAG_TLS_KEY",
    "WIGWAG_UPDATE_CHECK",
    "WIGWAG_WEBHOOK",
    "WIGWAG_WEBHOOK_EVENTS",
    "WIGWAG_WEBHOOK_SECRET",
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
        name == "WIGWAG_KEY" || ["PASSWORD", "SECRET", "AUTH", "KEY_ID"].iter().any(|part| name.ends_with(part))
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
        let here = std::env::var(name).is_ok_and(|v| !v.trim().is_empty());
        let value = env(&[name])?;
        let value = (!hidden(name)).then(|| value.split(',').map(|v| shown(v.trim().to_owned())).collect::<Vec<_>>());
        let value = value.map(|parts| parts.join(", "));
        Some(Active { name, value, from: if here { "environment" } else { "file" } })
    };
    KNOWN.iter().filter_map(one).collect()
}

/// Web pages that may call the API from a browser, such as `https://app.example.com`.
pub fn cors() -> Result<Vec<axum::http::HeaderValue>> {
    let text = env(&["WIGWAG_CORS_ORIGINS"]).unwrap_or_default();
    let origin = |one: &str| {
        let whole = reqwest::Url::parse(one).is_ok_and(|u| u.has_host() && u.origin().ascii_serialization() == one);
        anyhow::ensure!(whole, "WIGWAG_CORS_ORIGINS: {one:?} is no origin. Write it like https://app.example.com.");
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
    let known = |n: &str| KNOWN.contains(&n) || n.strip_suffix("_FILE").is_some_and(|n| KNOWN.contains(&n));
    names.retain(|n| n.starts_with("WIGWAG_") && !known(n));
    names.sort();
    names.dedup();
    names
}

/// Reads the file once, before anything asks for a setting. A secret can stand in a file of its own, the way Docker
/// and Kubernetes give them: `WIGWAG_POSTGRES_FILE` names the file with what belongs in `WIGWAG_POSTGRES`.
pub fn load(data: &Path) -> Result<()> {
    let kept = read(data).inspect_err(|e| eprintln!("{e:#}. Its settings are not used."));
    let mut kept = kept.unwrap_or_default();
    for name in KNOWN {
        let Ok(file) = std::env::var(format!("{name}_FILE")) else { continue };
        let value = std::fs::read_to_string(&file).with_context(|| format!("{name}_FILE names {file}"))?;
        kept.insert((*name).to_owned(), value.trim_end_matches(['\r', '\n']).to_owned());
    }
    let _ = KEPT.set(kept);
    Ok(())
}

/// Trusts the certificates that the owner named, before anything speaks HTTPS.
pub fn certificates() -> Result<()> {
    env(&["WIGWAG_CA_FILE"]).map_or(Ok(()), |file| crate::tls::trust(&file).map(drop))
}

/// Where it listens. Hosting panels tell a program its port in `PORT`, and expect it to hear the whole network there.
pub fn listen() -> Result<String> {
    if let Some(at) = env(&["WIGWAG_LISTEN"]) {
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
    match (env(&["WIGWAG_TLS_CERT"]), env(&["WIGWAG_TLS_KEY"])) {
        (None, None) => Ok(None),
        (Some(certificate), Some(key)) => {
            anyhow::ensure!(
                !format!("{certificate}{key}").contains("-----BEGIN"),
                "WIGWAG_TLS_CERT and WIGWAG_TLS_KEY take the path of a file, not what is in it."
            );
            Ok(Some(crate::https::Files { certificate: certificate.into(), key: key.into() }))
        }
        _ => anyhow::bail!("WIGWAG_TLS_CERT and WIGWAG_TLS_KEY go together. Set both or none."),
    }
}

/// The first of these names that has a value. The environment wins over the file.
pub fn env(names: &[&str]) -> Option<String> {
    let kept = |name: &&str| KEPT.get().and_then(|k| k.get(*name).cloned());
    let found = names.iter().find_map(|n| std::env::var(n).ok()).filter(|v| !v.trim().is_empty());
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

/// Where the newest version is looked up. Nothing when somebody turned that off.
pub fn releases() -> Result<Option<String>> {
    Ok(yes("WIGWAG_UPDATE_CHECK")?.then(|| crate::update::RELEASES.to_owned()))
}

/// A path as people write it, `whatsapp/` or `/whatsapp`, in the form that goes in front of an address.
pub fn base_path(text: &str) -> Result<String> {
    let path = text.trim().trim_matches('/');
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/');
    anyhow::ensure!(path.chars().all(plain), "WIGWAG_BASE_PATH is a path such as /whatsapp");
    Ok(if path.is_empty() { String::new() } else { format!("/{path}") })
}

/// Adds settings to the file. One that is there already stays as it is.
pub fn keep(data: &Path, new: &[(&str, String)]) -> Result<()> {
    let mut all = read(data)?;
    let before = all.len();
    for (name, value) in new {
        // A line break would start another setting.
        all.entry((*name).to_owned()).or_insert_with(|| value.replace(['\r', '\n'], ""));
    }
    if all.len() == before {
        return Ok(());
    }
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
    Ok(std::fs::rename(next, file)?)
}

/// The bucket for files. The names of GOWA work too, when its own switch for them is on.
pub fn bucket() -> Option<crate::bucket::Place> {
    let theirs = env(&["MEDIA_STORAGE"]).is_some_and(|v| v.trim().eq_ignore_ascii_case("s3"));
    let one = |ours: &str, name: &str| env(&[ours, name][..if theirs { 2 } else { 1 }]);
    Some(crate::bucket::Place {
        bucket: one("WIGWAG_S3_BUCKET", "S3_BUCKET")?.trim().to_owned(),
        endpoint: one("WIGWAG_S3_ENDPOINT", "S3_ENDPOINT").map(|e| e.trim().to_owned()),
        region: one("WIGWAG_S3_REGION", "S3_REGION").map(|r| r.trim().to_owned()),
        prefix: one("WIGWAG_S3_PREFIX", "S3_PREFIX").unwrap_or_default(),
        in_path: env(&["WIGWAG_S3_PATH_STYLE"])
            .is_some_and(|v| matches!(v.trim().to_lowercase().as_str(), "yes" | "true" | "1" | "on")),
        key_id: one("WIGWAG_S3_KEY_ID", "S3_ACCESS_KEY_ID").unwrap_or_default(),
        secret: one("WIGWAG_S3_SECRET", "S3_SECRET_ACCESS_KEY").unwrap_or_default(),
    })
}

/// Where a live copy goes for reports.
pub fn postgres() -> Result<Option<crate::mirror::Place>> {
    let Some(address) = env(&["WIGWAG_POSTGRES"]) else { return Ok(None) };
    let address = crate::moves::Address::parse(address.trim()).context("WIGWAG_POSTGRES")?;
    let schema = env(&["WIGWAG_POSTGRES_SCHEMA"]).map_or_else(|| "wigwag".into(), |s| s.trim().to_owned());
    Ok(Some(crate::mirror::Place { address, schema }))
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
    fn every_setting_in_the_program_and_the_readme_is_known() {
        let texts =
            [include_str!("main.rs"), include_str!("../README.md"), include_str!("cli.rs"), include_str!("backup.rs")];
        let letter = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
        for text in texts {
            for name in text.split(|c| !letter(c)).filter(|w| w.starts_with("WIGWAG_")) {
                assert!(KNOWN.contains(&name), "{name} is missing");
            }
        }
        for name in KNOWN {
            assert!(texts[1].contains(name), "{name} is not in the README");
        }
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
