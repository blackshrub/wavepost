//! WPPConnect Server. Its browser keeps the keys of a number to itself, so one QR code is needed for each. The folder
//! `tokens` has a file for every session, with what the app asked for when it started the session.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::{Number, Old, Stores, waha};
use crate::webhook::Wish;

const FILE: &str = ".data.json";

fn sessions(folder: &Path) -> Vec<(String, PathBuf)> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|file| file.path());
    let named = |path: PathBuf| Some((path.file_name()?.to_str()?.strip_suffix(FILE)?.to_owned(), path));
    let mut all: Vec<_> = files.filter_map(named).filter(|(name, _)| !name.is_empty()).collect();
    all.sort();
    all
}

pub(super) fn read(stores: &Stores, env: &HashMap<String, String>) -> Result<Option<Old>> {
    let places = stores.folder.iter().flat_map(|at| [at.clone(), at.join("tokens")]);
    let Some(sessions) = places.map(|at| sessions(&at)).find(|all| !all.is_empty()) else { return Ok(None) };
    let mut left = vec![
        "Its paths and the form of its webhooks. Requests and events use the ones of WavePost: docs/switch/wppconnect.md."
            .to_owned(),
        "The secret key and the tokens made with it. Make a key for each app here.".to_owned(),
        "Old messages. The phone hands over the latest ones when you scan the code.".to_owned(),
    ];
    let mut numbers = Vec::new();
    for (name, file) in sessions {
        let text = std::fs::read_to_string(&file).with_context(|| format!("read {}", file.display()))?;
        let whole: Value = serde_json::from_str(&text).with_context(|| format!("read {}", file.display()))?;
        let config = &whole["config"];
        if config["chatWoot"].is_object() {
            left.push(format!("The connection of {name} with Chatwoot. Set it again in the dashboard."));
        }
        let url = [&config["webhook"], &whole["webhook"]].into_iter().find_map(Value::as_str);
        let url = url.map(str::trim).filter(|url| !url.is_empty());
        let proxy = &config["proxy"];
        numbers.push(Number {
            unlinked: true,
            webhook: url.map(|url| Wish { url: url.to_owned(), ..Wish::default() }),
            proxy: waha::proxy(
                &json!({ "server": proxy["url"], "username": proxy["username"], "password": proxy["password"] }),
            ),
            id: name,
            ..Number::default()
        });
    }
    let global = env.get("WEBHOOK_URL").map(|url| url.trim()).filter(|url| !url.is_empty());
    let settings = global.map(|url| ("WAVEPOST_WEBHOOK", url.to_owned())).into_iter().collect();
    Ok(Some(Old { name: "WPPConnect Server", numbers, settings, left, ..Old::default() }))
}

#[cfg(test)]
mod tests {
    use crate::moves::read;

    #[test]
    fn a_session_comes_with_what_its_app_asked_for() {
        let (dir, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let tokens = dir.path().join("tokens");
        std::fs::create_dir_all(&tokens).unwrap();
        let shop = r#"{"WABrowserId":"a","WAToken1":"b","WAToken2":"c","WASecretBundle":"d","config":{
            "webhook":"https://shop.example.com/wpp","waitQrCode":false,
            "proxy":{"url":"http://proxy.example.com:8080","username":"shop","password":"p@ss"}}}"#;
        std::fs::write(tokens.join("shop.data.json"), shop).unwrap();
        std::fs::write(tokens.join("office.data.json"), r#"{"WABrowserId":"a","config":{"chatWoot":{}}}"#).unwrap();
        std::fs::write(tokens.join("shop.data.json.7.0.tmp"), "{").unwrap();
        std::fs::write(dir.path().join(".env"), "SECRET_KEY=x\nWEBHOOK_URL=https://shop.example.com/all\n").unwrap();
        let old = read(dir.path(), scratch.path()).unwrap();
        assert_eq!((old.name, old.numbers.len(), old.doubts().len()), ("WPPConnect Server", 2, 0));
        assert_eq!(old.settings, [("WAVEPOST_WEBHOOK", "https://shop.example.com/all".to_owned())]);
        let [office, shop] = &old.numbers[..] else { panic!("two sessions") };
        assert_eq!((office.called(), office.unlinked, office.webhook.is_none()), ("office", true, true));
        assert_eq!(shop.webhook.as_ref().unwrap().url, "https://shop.example.com/wpp");
        assert_eq!(shop.proxy.as_deref(), Some("http://shop:p%40ss@proxy.example.com:8080"));
        assert!(old.left.iter().any(|l| l.contains("office with Chatwoot")), "{:?}", old.left);
    }
}
