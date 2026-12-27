//! The name, the logo and the language of the pages that people see. The API keeps its English words, because programs and
//! search engines read them.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use anyhow::{Context, Result, ensure};
use axum::body::Bytes;
use base64::Engine as _;
use serde_json::{Map, Value, json};

use crate::access::hash;

/// Follows the language of each browser.
const AUTO: &str = "auto";
const ENGLISH: &str = "en";
/// The folder in the data folder with translations of your own.
const FOLDER: &str = "words";
const LOGO_MAX: usize = 1 << 20;

/// What somebody asked for in the settings.
#[derive(Debug, Default)]
pub struct Wish {
    pub name: Option<String>,
    pub logo: Option<String>,
    pub help: Option<String>,
    pub language: Option<String>,
}

/// A script that stands in front of the page and holds its words.
#[derive(Debug)]
struct Script {
    /// Changes with what is in it, so that a browser may keep it for ever.
    name: String,
    plain: Bytes,
    gzip: OnceLock<Bytes>,
}

#[derive(Debug, Default)]
pub struct Face {
    pub name: Option<String>,
    pub logo: Option<(&'static str, Bytes)>,
    /// Where people find help, in place of our own pages.
    pub help: Option<String>,
    language: Option<String>,
    scripts: BTreeMap<String, Script>,
}

/// The kind of a picture, from its first bytes. A name can say anything.
fn kind(bytes: &[u8]) -> Option<&'static str> {
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]);
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xff, 0xd8, 0xff, ..] => Some("image/jpeg"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ if text.contains("<svg") => Some("image/svg+xml"),
        _ => None,
    }
}

impl Face {
    /// `data` is the folder of the gateway, where a logo and translations of your own may lie.
    pub fn new(wish: Wish, data: Option<&Path>) -> Result<Self> {
        let given = |text: Option<String>| text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
        let name = given(wish.name);
        ensure!(name.as_ref().is_none_or(|n| n.chars().count() <= 40), "WAVEPOST_BRAND_NAME has room for 40 letters");
        let help = given(wish.help);
        let whole =
            |text: &String| reqwest::Url::parse(text).is_ok_and(|u| matches!(u.scheme(), "http" | "https" | "mailto"));
        ensure!(help.as_ref().is_none_or(whole), "WAVEPOST_BRAND_HELP is an address such as https://example.com/help");
        let logo = given(wish.logo).map(|text| logo(&text, data)).transpose().context("WAVEPOST_BRAND_LOGO")?;

        let mut words: BTreeMap<String, Map<String, Value>> = crate::web::words()
            .filter_map(|(code, text)| Some((code.to_owned(), serde_json::from_slice(text).ok()?)))
            .collect();
        // The list for translators holds every text as it is.
        words.insert(ENGLISH.into(), Map::new());
        for (code, own) in data.map(|data| own(&data.join(FOLDER))).transpose()?.unwrap_or_default() {
            words.entry(code).or_default().extend(own);
        }
        let language = given(wish.language).filter(|l| l != ENGLISH);
        if let Some(wished) = &language {
            let known = words.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
            let here = wished == AUTO || words.contains_key(wished);
            ensure!(
                here,
                "WAVEPOST_LANGUAGE is auto or one of {known}. For another one put words/{wished}.json into the data folder"
            );
        }
        let script = |(code, words): (String, Map<String, Value>)| {
            // Plain English under our own name is what the pages are made with.
            let plain = code == ENGLISH && words.is_empty() && name.is_none();
            let mut face = json!({ "words": words });
            if code != ENGLISH {
                face["language"] = json!(code);
            }
            if let Some(name) = &name {
                face["name"] = json!(name);
            }
            let text = if plain { String::new() } else { format!("window.face={face}") };
            let name = format!("{code}.{}.js", hex::encode(&hash(&text)[..6]));
            (code, Script { name, plain: text.into(), gzip: OnceLock::new() })
        };
        let scripts = words.into_iter().map(script).collect();
        Ok(Self { name, logo, help, language, scripts })
    }

    /// The codes of the languages that can be chosen.
    pub fn languages(&self) -> impl Iterator<Item = &str> {
        self.scripts.keys().map(String::as_str)
    }

    /// The language of a page: the one somebody chose, the one of the server, or the first of the browser that is here.
    pub fn language<'a>(&'a self, chosen: Option<&str>, browser: Option<&str>) -> &'a str {
        let here = |code: &str| self.scripts.get_key_value(code).map(|(code, _)| code.as_str());
        if let Some(found) = chosen.and_then(here) {
            return found;
        }
        let wished = match self.language.as_deref() {
            Some(AUTO) => browser.unwrap_or_default().split(',').find_map(|one| {
                let code = one.split(';').next().unwrap_or_default().trim();
                // `es-MX` reads `es`, and `pt` or `pt-PT` reads the Portuguese that is here.
                let short = code.split('-').next().unwrap_or_default();
                let same = |known: &str| known.split('-').next().is_some_and(|k| k.eq_ignore_ascii_case(short));
                let whole = self.languages().find(|known| known.eq_ignore_ascii_case(code));
                whole.or_else(|| self.languages().find(|known| !short.is_empty() && same(known)))
            }),
            other => other.and_then(here),
        };
        wished.unwrap_or(ENGLISH)
    }

    /// The name of the script with the words of a language. None when the pages need none.
    pub(crate) fn script(&self, language: &str) -> Option<&str> {
        self.scripts.get(language).filter(|s| !s.plain.is_empty()).map(|s| s.name.as_str())
    }

    /// That script, and packed when the browser takes it.
    pub(crate) fn words(&self, name: &str, packed: bool) -> Option<Bytes> {
        let script = self.scripts.values().find(|s| s.name == name)?;
        let pack = || {
            let mut out = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
            let done = std::io::Write::write_all(&mut out, &script.plain).and_then(|()| out.finish());
            done.unwrap_or_default().into()
        };
        Some(if packed { script.gzip.get_or_init(pack).clone() } else { script.plain.clone() })
    }
}

/// A picture on this disk, or written into the setting as `data:image/png;base64,...`.
fn logo(text: &str, data: Option<&Path>) -> Result<(&'static str, Bytes)> {
    let bytes = match text.strip_prefix("data:").and_then(|rest| rest.split_once(";base64,")) {
        Some((_, inside)) => base64::prelude::BASE64_STANDARD.decode(inside.trim())?,
        None => {
            let path = data.unwrap_or(Path::new("")).join(text);
            std::fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?
        }
    };
    ensure!(bytes.len() <= LOGO_MAX, "the picture is larger than 1 MB");
    let kind = kind(&bytes).context("this is no SVG, PNG, JPEG or WebP picture")?;
    Ok((kind, bytes.into()))
}

/// `words/nl.json` and the like: the English text, and what stands in its place. For a language that is here already, it
/// only replaces what is in it.
fn own(folder: &Path) -> Result<Vec<(String, Map<String, Value>)>> {
    let Ok(files) = std::fs::read_dir(folder) else { return Ok(Vec::new()) };
    let mut all = Vec::new();
    for path in files.filter_map(|f| f.ok().map(|f| f.path())) {
        let Some(code) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".json")) else {
            continue;
        };
        let named = (2..=12).contains(&code.len()) && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        ensure!(named, "{} is named after its language, such as nl.json", path.display());
        let words: Map<String, Value> = serde_json::from_slice(&std::fs::read(&path)?)
            .with_context(|| format!("{} is no JSON object with one text for each text", path.display()))?;
        // A text that somebody left as it is needs no place.
        all.push((
            code.to_owned(),
            words.into_iter().filter(|(k, v)| v.as_str().is_some_and(|v| !v.is_empty() && v != k)).collect(),
        ));
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_speaks_the_language_that_fits_best() {
        let data = tempfile::tempdir().unwrap();
        std::fs::create_dir(data.path().join(FOLDER)).unwrap();
        for (code, words) in
            [("nl", r#"{"Inbox":"Postvak"}"#), ("de-AT", r#"{"Inbox":"Eingang"}"#), ("en", r#"{"Inbox":"Tickets"}"#)]
        {
            std::fs::write(data.path().join(FOLDER).join(format!("{code}.json")), words).unwrap();
        }
        let face = |language: Option<&str>| {
            Face::new(Wish { language: language.map(str::to_owned), ..Wish::default() }, Some(data.path())).unwrap()
        };
        let plain = face(None);
        assert_eq!(plain.language(None, Some("nl")), "en", "English, unless somebody asks for more");
        assert_eq!(plain.language(Some("nl"), None), "nl");
        assert_eq!(plain.language(Some("xx"), None), "en");
        assert!(plain.script("en").is_some(), "own words for English count too");
        let auto = face(Some("auto"));
        for (browser, language) in [
            ("nl-BE,nl;q=0.9,en;q=0.8", "nl"),
            ("de-DE,de;q=0.9", "de-AT"),
            ("DE-at", "de-AT"),
            ("xx, en;q=0.5, nl;q=0.4", "en"),
            ("", "en"),
        ] {
            assert_eq!(auto.language(None, Some(browser)), language, "{browser}");
        }
        assert_eq!(auto.language(Some("en"), Some("nl")), "en");
        assert_eq!(face(Some("nl")).language(None, Some("pt")), "nl");
        let wrong = Face::new(Wish { language: Some("xx".into()), ..Wish::default() }, Some(data.path())).unwrap_err();
        assert!(wrong.to_string().contains("words/xx.json"), "{wrong}");
        // The words change, and so does the address a browser keeps them under.
        let before = plain.script("nl").unwrap().to_owned();
        std::fs::write(data.path().join(FOLDER).join("nl.json"), r#"{"Inbox":"Berichten"}"#).unwrap();
        assert_ne!(face(None).script("nl").unwrap(), before);
    }

    #[test]
    fn a_logo_is_a_picture() {
        let data = tempfile::tempdir().unwrap();
        std::fs::write(data.path().join("logo.png"), "<svg xmlns='http://www.w3.org/2000/svg'/>").unwrap();
        std::fs::write(data.path().join("page.svg"), "<html><script>alert(1)</script>").unwrap();
        let with = |logo: &str| {
            Face::new(Wish { logo: Some(logo.into()), ..Wish::default() }, Some(data.path())).map(|f| f.logo.unwrap().0)
        };
        assert_eq!(with("logo.png").unwrap(), "image/svg+xml", "what it is, not what it is called");
        assert_eq!(with("data:image/png;base64,iVBORw0KGgo=").unwrap(), "image/png");
        for wrong in ["page.svg", "none.png", "data:image/png;base64,***"] {
            assert!(with(wrong).is_err(), "{wrong}");
        }
    }
}
