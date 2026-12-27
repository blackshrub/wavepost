//! `wavepost call`: every operation of a running WavePost from the command line, with the names the API has.

use std::io::Write;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::multipart::{Form, Part};
use reqwest::{Method, Url};
use schemars::generate::SchemaSettings;
use serde_json::Value;

use crate::ops::{self, Op, Verb};
use crate::settings::{self, env};

const HELP: &str = "Runs an operation of the WavePost that is running, and prints its answer as JSON.

  wavepost call                          List every operation
  wavepost call <operation> --help       What it does and which fields it takes
  wavepost call <operation> [field=value]... [--at address]

  field=value    Such as to=6281234567890 or text=\"Good morning\". A list has commas between its
                 items, and what has parts is JSON.
  field=@path    Sends a file, such as file=@menu.pdf
  --at address   Where WavePost answers, such as https://wa.example.com. Left out: the one on this
                 computer.

  wavepost call messages.send_text to=6281234567890 text=\"Good morning\"
  wavepost call messages.send_image device=shop to=6281234567890 file=@menu.jpg caption=Menu
  wavepost call messages.list chat=6281234567890 limit=5

With one device its name can be left out. The key comes from WAVEPOST_KEY, or from the file api-key
in the data folder. The program ends with 1 when the operation was refused.";

/// Where the WavePost of this computer answers.
pub(crate) fn here() -> Result<String> {
    let base = settings::base_path(&env(&["WAVEPOST_BASE_PATH", "APP_BASE_PATH"]).unwrap_or_default())?;
    let at = settings::listen()?.replace("0.0.0.0", "127.0.0.1").replace("[::]", "[::1]");
    let http = if settings::https()?.is_some() { "https" } else { "http" };
    Ok(format!("{http}://{at}{base}"))
}

pub(crate) fn key(data: &Path) -> Result<String> {
    let file = data.join("api-key");
    let key = match env(&["WAVEPOST_KEY"]) {
        Some(key) => key,
        None => std::fs::read_to_string(&file)
            .with_context(|| format!("There is no key. Set WAVEPOST_KEY, or let {} be read", file.display()))?,
    };
    Ok(key.trim().to_owned())
}

/// A client for that address. Without one it is this computer, and its certificate is for the name that others use.
pub(crate) fn client(named: bool, address: &Url) -> Result<reqwest::Client> {
    let near = matches!(address.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
    let trust = if named { crate::tls::trusting() } else { crate::tls::accepting_anything() };
    let http = crate::tls::client(trust).connect_timeout(Duration::from_secs(10));
    Ok(if near { http.no_proxy() } else { http }.build()?)
}

fn first_sentence(text: &str) -> &str {
    text.split_once(". ").map_or(text, |(first, _)| first).trim_end_matches('.')
}

fn list() -> String {
    let all = ops::all();
    let mut lines: Vec<String> =
        all.ops().iter().map(|op| format!("{:<34} {}", op.name, first_sentence(op.summary))).collect();
    lines.sort();
    lines.join("\n")
}

fn kind(field: &Value) -> String {
    let named = |kind: &str| match kind {
        "integer" | "number" => "number",
        "boolean" => "true or false",
        "array" => "list",
        "object" => "JSON",
        _ => "text",
    };
    if let Some(choices) = field["enum"].as_array() {
        return choices.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ");
    }
    match &field["type"] {
        Value::String(one) => named(one).into(),
        Value::Array(many) => {
            many.iter().filter_map(Value::as_str).find(|k| *k != "null").map_or("text", named).to_owned()
        }
        _ => "text or JSON".into(),
    }
}

fn about(op: &Op) -> String {
    let mut generator = SchemaSettings::draft2020_12().with(|s| s.inline_subschemas = true).into_generator();
    let schema = (op.input)(&mut generator).to_value();
    let mut text = format!("{}\n{}\n", op.name, op.summary);
    if op.path.contains("{device}") {
        text += "\n  device          text. Can be left out when there is one device\n";
    }
    let needed: Vec<&str> = schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let forms = schema["oneOf"].as_array().into_iter().flatten().filter_map(|f| f["properties"].as_object());
    for (name, field) in schema["properties"].as_object().into_iter().chain(forms).flatten() {
        let must = if needed.contains(&&**name) { ", needed" } else { "" };
        let says = field["description"].as_str().map(|d| format!(". {}", d.replace('\n', " "))).unwrap_or_default();
        text += &format!("\n  {name:<15} {}{must}{says}", kind(field));
    }
    text
}

async fn ask(op: &Op, fields: Vec<(String, String)>, at: Option<&str>, data: &Path) -> Result<bool> {
    let base = at.map_or_else(here, |text| Ok(text.trim_end_matches('/').to_owned()))?;
    let mut url = Url::parse(&base).with_context(|| format!("\"{base}\" is no web address"))?;
    let (mut in_path, mut rest) = (Vec::new(), Vec::new());
    for (name, value) in fields {
        if op.path.contains(&format!("{{{name}}}")) { in_path.push((name, value)) } else { rest.push((name, value)) }
    }
    {
        let mut path = url.path_segments_mut().ok().context("this address takes no path")?;
        path.pop_if_empty().push("v1");
        for part in op.path.split('/').filter(|p| !p.is_empty()) {
            let Some(name) = part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) else {
                path.push(part);
                continue;
            };
            match in_path.iter().find(|(n, _)| n == name) {
                Some((_, value)) => path.push(value),
                None if name == "device" => path.push("default"),
                None => bail!("{} needs {name}=…\n\n{}", op.name, about(op)),
            };
        }
    }
    let method = match op.verb {
        Verb::Get => Method::GET,
        Verb::Post => Method::POST,
        Verb::Put => Method::PUT,
        Verb::Patch => Method::PATCH,
        Verb::Delete => Method::DELETE,
    };
    let bodyless = matches!(op.verb, Verb::Get | Verb::Delete);
    let mut form = Form::new();
    for (name, value) in rest {
        match value.strip_prefix('@').filter(|path| !bodyless && Path::new(path).is_file()) {
            Some(path) => {
                let part = Part::file(path).await.with_context(|| format!("{path} cannot be read"))?;
                form = form.part(name, part);
            }
            None if bodyless => drop(url.query_pairs_mut().append_pair(&name, &value)),
            None => form = form.text(name, value),
        }
    }
    let http = client(at.is_some(), &url)?;
    let place = url.origin().ascii_serialization();
    let request = http.request(method, url).bearer_auth(key(data)?);
    let request = if bodyless { request } else { request.multipart(form) };
    let answer = request.send().await.map_err(reqwest::Error::without_url);
    let answer = answer.with_context(|| format!("WavePost at {place} does not answer"))?;
    let status = answer.status();
    let bytes = answer.bytes().await?;
    if !status.is_success() {
        let said: Value = serde_json::from_slice(&bytes).unwrap_or_default();
        let message = said["error"]["message"].as_str().or(said["message"].as_str());
        let code = said["error"]["code"].as_str().unwrap_or(status.as_str());
        eprintln!("{code}: {}", message.unwrap_or("The operation was refused."));
        return Ok(false);
    }
    let mut out = std::io::stdout().lock();
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) if !op.is_file => writeln!(out, "{}", serde_json::to_string_pretty(&value)?)?,
        // A file goes out as it is, so that it can be sent into another one.
        _ => out.write_all(&bytes)?,
    }
    out.flush()?;
    Ok(true)
}

/// False when the operation was refused.
pub async fn run(args: &[String], data: &Path) -> Result<bool> {
    let helped = args.iter().any(|a| matches!(a.as_str(), "--help" | "-h"));
    let Some(name) = args.first().filter(|a| !a.starts_with('-')) else {
        println!("{}", if helped { HELP.to_owned() } else { list() });
        return Ok(true);
    };
    let all = ops::all();
    let Some(op) = all.find_either(name) else {
        let near: Vec<&str> = all.ops().iter().map(|op| op.name).filter(|n| n.contains(&**name)).collect();
        let near = if near.is_empty() { String::new() } else { format!(" Near it: {}.", near.join(", ")) };
        bail!("WavePost has no operation \"{name}\".{near} `wavepost call` lists them all.");
    };
    if helped {
        println!("{}", about(op));
        return Ok(true);
    }
    let (mut fields, mut at) = (Vec::new(), None);
    let mut rest = args.iter().skip(1);
    while let Some(one) = rest.next() {
        if one == "--at" {
            at = Some(rest.next().context("--at needs an address")?.as_str());
        } else if let Some((name, value)) = one.split_once('=') {
            fields.push((name.to_owned(), value.to_owned()));
        } else {
            bail!("\"{one}\" is not written as field=value.");
        }
    }
    ask(op, fields, at, data).await
}
