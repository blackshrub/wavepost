//! `wigwag mcp`: the tools for a client that starts a program and talks to it over its input and output. Every line goes
//! to a running Wigwag and its answer comes back as a line.

use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::{Client, Url};
use serde_json::{Value, json};
use tokio::task::JoinSet;

use crate::settings::{self, env};

const HELP: &str = "The tools of a running Wigwag for an MCP client that starts a program.

  wigwag mcp [address]

  address   Where Wigwag answers, such as https://wa.example.com. Left out: the one on this
            computer. Choose tools and a time zone behind it:
            \"http://127.0.0.1:3000/mcp?areas=messages,contacts&timezone=Asia/Jakarta\"

The key comes from WIGWAG_KEY, or from the file api-key in the data folder.";

struct Pipe {
    http: Client,
    address: Url,
    key: String,
}

/// The address of the tools. Whoever leaves out the path means `/mcp`.
fn address(named: Option<&str>) -> Result<Url> {
    let base = settings::base_path(&env(&["WIGWAG_BASE_PATH", "APP_BASE_PATH"]).unwrap_or_default())?;
    let here = || {
        let at = settings::listen()?.replace("0.0.0.0", "127.0.0.1").replace("[::]", "[::1]");
        let http = if settings::https()?.is_some() { "https" } else { "http" };
        anyhow::Ok(format!("{http}://{at}{base}"))
    };
    let text = named.map_or_else(here, |text| Ok(text.to_owned()))?;
    let mut url = Url::parse(&text).with_context(|| format!("\"{text}\" is no web address"))?;
    if !url.path().trim_end_matches('/').ends_with("/mcp") {
        url.set_path(&format!("{}/mcp", url.path().trim_end_matches('/')));
    }
    Ok(url)
}

impl Pipe {
    async fn ask(&self, request: &Value) -> Result<Option<Value>> {
        let mut post = self.http.post(self.address.clone()).bearer_auth(&self.key).body(request.to_string());
        post = post.header("content-type", "application/json").header("accept", "application/json, text/event-stream");
        let text = |place: &str| request.pointer(place).and_then(Value::as_str);
        if let Some(version) = text("/params/_meta/io.modelcontextprotocol~1protocolVersion") {
            post =
                post.header("mcp-protocol-version", version).header("mcp-method", text("/method").unwrap_or_default());
            if let Some(name) = text("/params/name") {
                post = post.header("mcp-name", name);
            }
        }
        let answer = post.send().await.map_err(reqwest::Error::without_url);
        let answer = answer.with_context(|| format!("Wigwag at {} does not answer", self.place()))?;
        let status = answer.status();
        let body = answer.text().await?;
        let said: Value = serde_json::from_str(&body).unwrap_or_default();
        if said.get("jsonrpc").is_some() {
            return Ok(Some(said));
        }
        anyhow::ensure!(
            status.is_success(),
            "{}",
            said["message"].as_str().map_or_else(|| format!("{} answered with {status}", self.place()), str::to_owned)
        );
        Ok(None)
    }

    fn place(&self) -> String {
        self.address.origin().ascii_serialization()
    }

    async fn answer(&self, line: &str) -> Option<Value> {
        let fault = |id: Value, code: i64, message: String| {
            Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }))
        };
        let request: Value = match serde_json::from_str(line) {
            Ok(request) => request,
            Err(e) => return fault(Value::Null, -32700, format!("This line is not JSON: {e}")),
        };
        match self.ask(&request).await {
            Ok(answer) => answer,
            // Nobody waits for the answer to a notification.
            Err(e) => request.get("id").cloned().and_then(|id| fault(id, -32000, format!("{e:#}"))),
        }
    }
}

pub async fn run(args: &[String], data: &Path) -> Result<()> {
    if args.iter().any(|a| matches!(a.as_str(), "--help" | "-h")) {
        println!("{HELP}");
        return Ok(());
    }
    let file = data.join("api-key");
    let key = match env(&["WIGWAG_KEY"]) {
        Some(key) => key,
        None => std::fs::read_to_string(&file)
            .with_context(|| format!("There is no key. Set WIGWAG_KEY, or let {} be read", file.display()))?,
    };
    let address = address(args.first().map(String::as_str))?;
    let near = matches!(address.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
    // Without an address it is the one on this computer, and its certificate is for the name that others use.
    let trust = if args.is_empty() { crate::tls::accepting_anything() } else { crate::tls::trusting() };
    let http = crate::tls::client(trust).connect_timeout(Duration::from_secs(10));
    let http = if near { http.no_proxy() } else { http };
    let pipe = Arc::new(Pipe { http: http.build()?, address, key: key.trim().to_owned() });

    let (send, mut lines) = tokio::sync::mpsc::unbounded_channel();
    // The end of the input is the end of this program, and a thread that reads it cannot be stopped otherwise.
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if !line.trim().is_empty() && send.send(line).is_err() {
                break;
            }
        }
    });
    let mut asked = JoinSet::new();
    let say = |answer: Option<Option<Value>>| {
        let Some(answer) = answer.flatten() else { return Ok(()) };
        let mut out = std::io::stdout().lock();
        writeln!(out, "{answer}")?;
        out.flush()
    };
    loop {
        tokio::select! {
            line = lines.recv() => {
                let Some(line) = line else { break };
                let pipe = pipe.clone();
                // A tool that waits for a message must not hold up the next question.
                asked.spawn(async move { pipe.answer(&line).await });
            }
            Some(done) = asked.join_next() => say(done.ok())?,
        }
    }
    while let Some(done) = asked.join_next().await {
        say(done.ok())?;
    }
    Ok(())
}
