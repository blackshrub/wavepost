//! `wavepost mcp`: the tools for a client that starts a program and talks to it over its input and output. Every line goes
//! to a running WavePost and its answer comes back as a line.

use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use reqwest::{Client, Url};
use serde_json::{Value, json};
use tokio::task::JoinSet;

const HELP: &str = "The tools of a running WavePost for an MCP client that starts a program.

  wavepost mcp [address]

  address   Where WavePost answers, such as https://wa.example.com. Left out: the one on this
            computer. Choose tools and a time zone behind it:
            \"http://127.0.0.1:3000/mcp?areas=messages,contacts&timezone=Europe/London\"

The key comes from WAVEPOST_KEY, or from the file api-key in the data folder.";

struct Pipe {
    http: Client,
    address: Url,
    key: String,
}

/// The address of the tools. Whoever leaves out the path means `/mcp`.
fn address(named: Option<&str>) -> Result<Url> {
    let text = named.map_or_else(crate::call::here, |text| Ok(text.to_owned()))?;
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
        let answer = answer.with_context(|| format!("WavePost at {} does not answer", self.place()))?;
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
    let key = crate::call::key(data)?;
    let address = address(args.first().map(String::as_str))?;
    let pipe = Arc::new(Pipe { http: crate::call::client(!args.is_empty(), &address)?, address, key });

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
