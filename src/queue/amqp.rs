//! RabbitMQ and everything else that speaks AMQP 0-9-1. Only what a sender needs: https://www.rabbitmq.com/amqp-0-9-1-reference

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::{Address, Done, Event, Trouble, Wire, dial};

const METHOD: u8 = 1;
const HEADER: u8 = 2;
const BODY: u8 = 3;
const END: u8 = 0xce;
const LASTING: u8 = 2;

type Method = (u16, u16);
const START: Method = (10, 10);
const START_OK: Method = (10, 11);
const TUNE: Method = (10, 30);
const TUNE_OK: Method = (10, 31);
const OPEN: Method = (10, 40);
const OPEN_OK: Method = (10, 41);
const CLOSE: Method = (10, 50);
const BLOCKED: Method = (10, 60);
const CHANNEL_OPEN: Method = (20, 10);
const CHANNEL_OPEN_OK: Method = (20, 11);
const CHANNEL_CLOSE: Method = (20, 40);
const CHANNEL_CLOSE_OK: Method = (20, 41);
const EXCHANGE_DECLARE: Method = (40, 10);
const EXCHANGE_DECLARE_OK: Method = (40, 11);
const QUEUE_DECLARE: Method = (50, 10);
const QUEUE_DECLARE_OK: Method = (50, 11);
const QUEUE_BIND: Method = (50, 20);
const QUEUE_BIND_OK: Method = (50, 21);
const PUBLISH: Method = (60, 40);
const RETURN: Method = (60, 50);
const ACK: Method = (60, 80);
const NACK: Method = (60, 120);
const CONFIRM: Method = (85, 10);
const CONFIRM_OK: Method = (85, 11);

/// Writes the fields of a method one after the other.
#[derive(Default)]
struct Fields(Vec<u8>);

impl Fields {
    fn byte(mut self, value: u8) -> Self {
        self.0.push(value);
        self
    }

    fn short(mut self, value: u16) -> Self {
        self.0.extend(value.to_be_bytes());
        self
    }

    fn long(mut self, value: u32) -> Self {
        self.0.extend(value.to_be_bytes());
        self
    }

    fn wide(mut self, value: u64) -> Self {
        self.0.extend(value.to_be_bytes());
        self
    }

    /// At most 255 bytes, which `Line::open` and `Line::send` see to.
    fn name(mut self, text: &str) -> Self {
        self.0.push(text.len() as u8);
        self.0.extend(text.as_bytes());
        self
    }

    fn text(mut self, text: &str) -> Self {
        self = self.long(text.len() as u32);
        self.0.extend(text.as_bytes());
        self
    }

    fn table(mut self, inside: Self) -> Self {
        self = self.long(inside.0.len() as u32);
        self.0.extend(inside.0);
        self
    }
}

/// What came from the server, read from the front.
struct Answer {
    method: Method,
    rest: Vec<u8>,
}

impl Answer {
    fn take(&mut self, count: usize) -> Vec<u8> {
        let rest = self.rest.split_off(count.min(self.rest.len()));
        std::mem::replace(&mut self.rest, rest)
    }

    fn short(&mut self) -> u16 {
        self.take(2).try_into().map(u16::from_be_bytes).unwrap_or_default()
    }

    fn long(&mut self) -> u32 {
        self.take(4).try_into().map(u32::from_be_bytes).unwrap_or_default()
    }

    fn name(&mut self) -> String {
        let count = self.take(1).first().copied().unwrap_or_default();
        String::from_utf8_lossy(&self.take(count.into())).into_owned()
    }
}

pub struct Line {
    wire: Wire,
    /// The largest frame both sides take.
    frame: usize,
    exchange: String,
    queue: Option<String>,
    key: String,
}

/// A name that the server takes.
fn name(what: &str, text: &str) -> Done<String> {
    if text.len() > 255 {
        return Err(Trouble::Refused(format!("The {what} is longer than the 255 bytes RabbitMQ takes.")));
    }
    Ok(text.to_owned())
}

impl Line {
    pub async fn open(to: &Address, any_certificate: bool) -> Done<Self> {
        let port = to.port.unwrap_or(if to.encrypted() { 5671 } else { 5672 });
        let queue = to.wish("queue").filter(|q| !q.is_empty()).map(|q| name("name of the queue", q)).transpose()?;
        let mut line = Self {
            wire: dial(&to.host, port, to.encrypted(), any_certificate).await?,
            frame: 4096,
            exchange: name("name of the exchange", to.wish("exchange").unwrap_or("wavepost"))?,
            queue,
            key: to.wish("key").unwrap_or("{device}.{event}").to_owned(),
        };
        line.greet(to).await?;
        line.channel().await?;
        if !line.exchange.is_empty() {
            let kind = Fields::default().short(0).name(&line.exchange).name("topic").byte(LASTING).long(0);
            line.make(EXCHANGE_DECLARE, kind, EXCHANGE_DECLARE_OK).await?;
        }
        if let Some(queue) = line.queue.clone() {
            line.make(QUEUE_DECLARE, Fields::default().short(0).name(&queue).byte(LASTING).long(0), QUEUE_DECLARE_OK)
                .await?;
            if !line.exchange.is_empty() {
                let bind = Fields::default().short(0).name(&queue).name(&line.exchange).name("#").byte(0).long(0);
                line.tell(1, QUEUE_BIND, bind).await?;
                line.expect(QUEUE_BIND_OK).await?;
            }
        }
        line.tell(1, CONFIRM, Fields::default().byte(0)).await?;
        line.expect(CONFIRM_OK).await?;
        Ok(line)
    }

    async fn greet(&mut self, to: &Address) -> Done<()> {
        self.wire.write_all(b"AMQP\x00\x00\x09\x01").await?;
        self.wire.flush().await?;
        self.expect(START).await?;
        // Without the first of these the server hangs up on a wrong password without a word.
        let able = ["authentication_failure_close", "connection.blocked", "publisher_confirms"]
            .iter()
            .fold(Fields::default(), |all, one| all.name(one).byte(b't').byte(1));
        let about = Fields::default()
            .name("product")
            .byte(b'S')
            .text("WavePost")
            .name("version")
            .byte(b'S')
            .text(env!("CARGO_PKG_VERSION"))
            .name("connection_name")
            .byte(b'S')
            .text("WavePost")
            .name("capabilities")
            .byte(b'F')
            .table(able);
        let (user, password) =
            if to.user.is_empty() { ("guest", "guest") } else { (to.user.as_str(), to.password.as_str()) };
        let login = Fields::default().table(about).name("PLAIN").text(&format!("\0{user}\0{password}")).name("en_US");
        self.tell(0, START_OK, login).await?;
        let mut tune = self.expect(TUNE).await?;
        let (channels, frame) = (tune.short(), tune.long());
        self.frame = if frame == 0 { 131_072 } else { frame as usize };
        // No heartbeats: a connection without work is closed after a minute, and one with work notices by itself.
        self.tell(0, TUNE_OK, Fields::default().short(channels).long(self.frame as u32).short(0)).await?;
        let place = if to.path.is_empty() { "/" } else { &to.path };
        self.tell(0, OPEN, Fields::default().name(&name("virtual host", place)?).name("").byte(0)).await?;
        self.expect(OPEN_OK).await.map(drop)
    }

    async fn channel(&mut self) -> Done<()> {
        self.tell(1, CHANNEL_OPEN, Fields::default().name("")).await?;
        self.expect(CHANNEL_OPEN_OK).await.map(drop)
    }

    /// Makes an exchange or a queue. One that is there with other settings, or that this login may only use, is taken as it is.
    async fn make(&mut self, method: Method, fields: Fields, done: Method) -> Done<()> {
        self.tell(1, method, fields).await?;
        match self.expect(done).await {
            Err(Trouble::Refused(why)) if why.contains("406") || why.contains("403") => self.channel().await,
            other => other.map(drop),
        }
    }

    fn add(&self, kind: u8, channel: u16, inside: &[u8], out: &mut Vec<u8>) {
        out.push(kind);
        out.extend(channel.to_be_bytes());
        out.extend((inside.len() as u32).to_be_bytes());
        out.extend(inside);
        out.push(END);
    }

    async fn tell(&mut self, channel: u16, method: Method, fields: Fields) -> Done<()> {
        let mut out = Vec::new();
        self.add(METHOD, channel, &[&head(method)[..], &fields.0].concat(), &mut out);
        self.wire.write_all(&out).await?;
        Ok(self.wire.flush().await?)
    }

    /// The next method the server sends. Whatever a returned message brings along is passed over.
    async fn hear(&mut self) -> Done<Answer> {
        loop {
            let mut start = [0; 7];
            self.wire.read_exact(&mut start).await?;
            if &start[..4] == b"AMQP" {
                return Err(Trouble::Broken("The server speaks another version of AMQP than 0-9-1.".into()));
            }
            let size = u32::from_be_bytes([start[3], start[4], start[5], start[6]]) as usize;
            if size > self.frame.max(131_072) {
                return Err(Trouble::Broken("What answers there is no RabbitMQ.".into()));
            }
            let mut inside = vec![0; size + 1];
            self.wire.read_exact(&mut inside).await?;
            if start[0] != METHOD || size < 4 {
                continue;
            }
            inside.pop();
            let rest = inside.split_off(4);
            let method = (u16::from_be_bytes([inside[0], inside[1]]), u16::from_be_bytes([inside[2], inside[3]]));
            let mut answer = Answer { method, rest };
            match method {
                CLOSE => {
                    let (code, why) = (answer.short(), answer.name());
                    return Err(Trouble::Broken(format!("RabbitMQ refused it: {code}, {why}")));
                }
                CHANNEL_CLOSE => {
                    let (code, why) = (answer.short(), answer.name());
                    self.tell(1, CHANNEL_CLOSE_OK, Fields::default()).await?;
                    return Err(Trouble::Refused(format!("RabbitMQ refused it: {code}, {why}")));
                }
                BLOCKED => {
                    let why = answer.name();
                    return Err(Trouble::Broken(format!("RabbitMQ takes no messages at the moment: {why}")));
                }
                _ => return Ok(answer),
            }
        }
    }

    async fn expect(&mut self, method: Method) -> Done<Answer> {
        loop {
            let answer = self.hear().await?;
            if answer.method == method {
                return Ok(answer);
            }
        }
    }

    pub async fn send(&mut self, event: &Event<'_>) -> Done<()> {
        let key = match &self.queue {
            // Without an exchange the key is the name of the queue.
            Some(queue) if self.exchange.is_empty() => queue.clone(),
            _ => self.key.replace("{device}", event.device).replace("{event}", event.name),
        };
        let key = name("routing key", &key)?;
        let about = Fields::default().name("device").byte(b'S').text(event.device);
        // Bits for the properties that follow: type of content, headers, lasting, id, time, name of the event.
        let properties = Fields::default()
            .short(60)
            .short(0)
            .wide(event.body.len() as u64)
            .short(1 << 15 | 1 << 13 | 1 << 12 | 1 << 7 | 1 << 6 | 1 << 5)
            .name("application/json")
            .table(about)
            .byte(LASTING)
            .name(event.id)
            .wide(crate::core::now() as u64)
            .name(event.name);
        // The bit asks for the message back when no queue takes it.
        let publish = Fields::default().short(0).name(&self.exchange).name(&key).byte(1);
        let mut out = Vec::with_capacity(event.body.len() + 512);
        self.add(METHOD, 1, &[&head(PUBLISH)[..], &publish.0].concat(), &mut out);
        self.add(HEADER, 1, &properties.0, &mut out);
        for part in event.body.as_bytes().chunks(self.frame - 8) {
            self.add(BODY, 1, part, &mut out);
        }
        self.wire.write_all(&out).await?;
        self.wire.flush().await?;
        let mut homeless = false;
        loop {
            let answer = match self.hear().await {
                Ok(answer) => answer,
                // The channel is closed, and the next event needs a new one.
                Err(e) => return Err(Trouble::Broken(e.words())),
            };
            match answer.method {
                RETURN => homeless = true,
                ACK if homeless => {
                    return Err(Trouble::Refused(format!(
                        "No queue takes \"{key}\" from the exchange \"{}\". Bind one to it, or write ?queue=NAME at the \
                         end of the address and WavePost makes it.",
                        self.exchange
                    )));
                }
                ACK => return Ok(()),
                NACK => return Err(Trouble::Refused("RabbitMQ could not keep the event.".into())),
                _ => {}
            }
        }
    }
}

fn head((class, method): Method) -> [u8; 4] {
    let ([a, b], [c, d]) = (class.to_be_bytes(), method.to_be_bytes());
    [a, b, c, d]
}
