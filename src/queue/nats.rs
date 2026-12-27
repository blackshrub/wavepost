//! NATS: https://docs.nats.io/reference/reference-protocols/nats-protocol
//! With JetStream the server keeps the events in a stream, made when it is missing. Without it somebody has to listen.

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

use super::{Address, Done, Event, Trouble, Wire, dial, encrypt};

#[derive(Default, Deserialize)]
#[serde(default)]
struct Info {
    headers: bool,
    jetstream: bool,
    tls_required: bool,
    max_payload: usize,
}

pub struct Line {
    wire: Wire,
    info: Info,
    /// Events go to `prefix.device.event`.
    prefix: String,
    inbox: String,
}

enum News {
    Pong,
    /// Nobody was there to take what we sent.
    Nobody,
    Answer(Value),
}

/// One part of a subject. A dot would begin the next one, and the other marks stand for anything.
fn part(text: &str) -> String {
    text.chars().map(|c| if c.is_whitespace() || ".*>".contains(c) { '_' } else { c }).collect()
}

impl Line {
    pub async fn open(to: &Address, any_certificate: bool) -> Done<Self> {
        let mut wire = dial(&to.host, to.port.unwrap_or(4222), false, any_certificate).await?;
        let mut first = String::new();
        (&mut wire).take(1 << 20).read_line(&mut first).await?;
        let info = first.strip_prefix("INFO ").and_then(|text| serde_json::from_str::<Info>(text.trim()).ok());
        let info = info.ok_or_else(|| Trouble::Broken("What answers there is no NATS.".into()))?;
        if !info.headers {
            return Err(Trouble::Broken("This NATS is older than 2.2, and WavePost needs its headers.".into()));
        }
        if info.tls_required || to.encrypted() {
            wire = BufReader::new(encrypt(wire.into_inner(), &to.host, any_certificate).await?);
        }
        let mut hello = json!({
            "verbose": false, "pedantic": false, "name": "WavePost", "lang": "wavepost", "version": env!("CARGO_PKG_VERSION"),
            "protocol": 1, "headers": true, "no_responders": true,
        });
        // A login without a password is a token.
        match (to.user.as_str(), to.password.as_str()) {
            ("", _) => {}
            (token, "") => hello["auth_token"] = token.into(),
            (user, password) => (hello["user"], hello["pass"]) = (user.into(), password.into()),
        }
        let inbox = format!("_INBOX.{}", uuid::Uuid::new_v4().simple());
        let prefix = if to.path.is_empty() { "wavepost" } else { &to.path };
        let prefix = prefix.split(['.', '/']).map(part).collect::<Vec<_>>().join(".");
        let mut line = Self { wire, info, prefix, inbox };
        line.write(&[format!("CONNECT {hello}\r\nSUB {} 1\r\nPING\r\n", line.inbox).as_bytes()]).await?;
        while !matches!(line.hear().await?, News::Pong) {}
        Ok(line)
    }

    async fn write(&mut self, parts: &[&[u8]]) -> Done<()> {
        self.wire.write_all(&parts.concat()).await?;
        Ok(self.wire.flush().await?)
    }

    async fn hear(&mut self) -> Done<News> {
        loop {
            let mut text = String::new();
            if (&mut self.wire).take(1 << 20).read_line(&mut text).await? == 0 {
                return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof).into());
            }
            let words: Vec<&str> = text.split_ascii_whitespace().collect();
            match words.first().copied().unwrap_or_default() {
                "PING" => self.write(&[b"PONG\r\n"]).await?,
                "PONG" => return Ok(News::Pong),
                "-ERR" => {
                    let why = text.trim_start_matches("-ERR").trim().trim_matches('\'').to_owned();
                    return Err(Trouble::Broken(format!("NATS refused it: {why}")));
                }
                kind @ ("MSG" | "HMSG") => {
                    let size = |word: Option<&&str>| word.and_then(|w| w.parse::<usize>().ok()).unwrap_or_default();
                    let all = size(words.last()).min(1 << 26);
                    let head = if kind == "HMSG" { size(words.iter().rev().nth(1)).min(all) } else { 0 };
                    let mut inside = vec![0; all + 2];
                    self.wire.read_exact(&mut inside).await?;
                    if inside[..head].starts_with(b"NATS/1.0 503") {
                        return Ok(News::Nobody);
                    }
                    return Ok(News::Answer(serde_json::from_slice(&inside[head..all]).unwrap_or_default()));
                }
                _ => {}
            }
        }
    }

    async fn publish(&mut self, subject: &str, id: Option<&str>, body: &str) -> Done<()> {
        let head = id.map(|id| format!("NATS/1.0\r\nNats-Msg-Id: {id}\r\n\r\n")).unwrap_or_default();
        let (all, inbox) = (head.len() + body.len(), &self.inbox);
        let first = match id {
            Some(_) => format!("HPUB {subject} {inbox} {} {all}\r\n", head.len()),
            None => format!("PUB {subject} {inbox} {all}\r\n"),
        };
        self.write(&[first.as_bytes(), head.as_bytes(), body.as_bytes(), b"\r\n"]).await
    }

    /// Makes the stream that keeps the events. One that takes them already was found by the event itself.
    async fn make_stream(&mut self) -> Done<()> {
        let stream = self.prefix.replace('.', "_");
        let wish = json!({ "name": stream, "subjects": [format!("{}.>", self.prefix)] }).to_string();
        self.publish(&format!("$JS.API.STREAM.CREATE.{stream}"), None, &wish).await?;
        let answer = self.hear().await?;
        let News::Answer(answer) = answer else {
            return Err(Trouble::Refused("JetStream is switched off for this login.".into()));
        };
        match answer["error"]["description"].as_str() {
            Some(why) => Err(Trouble::Refused(format!("NATS did not make the stream \"{stream}\": {why}"))),
            None => Ok(()),
        }
    }

    pub async fn send(&mut self, event: &Event<'_>) -> Done<()> {
        if self.info.max_payload > 0 && event.body.len() + 256 > self.info.max_payload {
            return Err(Trouble::Refused(format!(
                "The event has {} bytes, and this NATS takes {}.",
                event.body.len(),
                self.info.max_payload
            )));
        }
        let name = event.name.split('.').map(part).collect::<Vec<_>>().join(".");
        let subject = format!("{}.{}.{name}", self.prefix, part(event.device));
        self.publish(&subject, Some(event.id), event.body).await?;
        if !self.info.jetstream {
            // The word that nobody listens comes before the answer to a ping.
            self.write(&[b"PING\r\n"]).await?;
            let mut heard = true;
            loop {
                match self.hear().await? {
                    News::Pong if heard => return Ok(()),
                    News::Pong => {
                        return Err(Trouble::Refused(format!("Nobody listens to \"{subject}\" at the moment.")));
                    }
                    News::Nobody => heard = false,
                    News::Answer(_) => {}
                }
            }
        }
        let mut answer = self.hear().await?;
        if matches!(answer, News::Nobody) {
            self.make_stream().await?;
            self.publish(&subject, Some(event.id), event.body).await?;
            answer = self.hear().await?;
        }
        match answer {
            News::Answer(told) if told["seq"].is_number() => Ok(()),
            News::Answer(told) => {
                let why = told["error"]["description"].as_str().unwrap_or("it gave no reason");
                Err(Trouble::Refused(format!("NATS did not keep the event: {why}")))
            }
            _ => Err(Trouble::Refused(format!("No stream of NATS takes \"{subject}\"."))),
        }
    }
}
