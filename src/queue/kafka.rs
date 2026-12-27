//! Kafka and what speaks like it, such as Redpanda. Only what a sender needs: https://kafka.apache.org/protocol
//! The chat is the key, so the events of one chat stay in order. Every copy has to confirm.

use std::collections::HashMap;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256, Sha512};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::{Address, Done, Event, Trouble, Wire, dial};

const PRODUCE: (i16, i16) = (0, 7);
const METADATA: (i16, i16) = (3, 5);
const HANDSHAKE: (i16, i16) = (17, 1);
const CREATE_TOPICS: (i16, i16) = (19, 4);
const AUTHENTICATE: (i16, i16) = (36, 0);

const UNKNOWN_TOPIC: i16 = 3;
const NO_LEADER: i16 = 5;
const NOT_THE_LEADER: i16 = 6;
const TOPIC_EXISTS: i16 = 36;

#[derive(Default)]
struct Out(Vec<u8>);

impl Out {
    fn i8(mut self, value: i8) -> Self {
        self.0.push(value as u8);
        self
    }

    fn i16(mut self, value: i16) -> Self {
        self.0.extend(value.to_be_bytes());
        self
    }

    fn i32(mut self, value: i32) -> Self {
        self.0.extend(value.to_be_bytes());
        self
    }

    fn i64(mut self, value: i64) -> Self {
        self.0.extend(value.to_be_bytes());
        self
    }

    fn text(mut self, text: &str) -> Self {
        self = self.i16(text.len() as i16);
        self.0.extend(text.as_bytes());
        self
    }

    fn bytes(mut self, bytes: &[u8]) -> Self {
        self = self.i32(bytes.len() as i32);
        self.0.extend(bytes);
        self
    }

    /// A number in as few bytes as it needs, small ones in one.
    fn small(mut self, value: i64) -> Self {
        let mut rest = ((value << 1) ^ (value >> 63)) as u64;
        while rest >= 0x80 {
            self.0.push(rest as u8 | 0x80);
            rest >>= 7;
        }
        self.0.push(rest as u8);
        self
    }

    fn small_bytes(mut self, bytes: &[u8]) -> Self {
        self = self.small(bytes.len() as i64);
        self.0.extend(bytes);
        self
    }
}

struct In(Vec<u8>, usize);

impl In {
    fn take(&mut self, count: usize) -> Done<&[u8]> {
        let from = self.1;
        self.1 = from.saturating_add(count);
        self.0.get(from..self.1).ok_or_else(|| Trouble::Broken("What answers there is no Kafka.".into()))
    }

    fn i16(&mut self) -> Done<i16> {
        Ok(self.take(2)?.try_into().map(i16::from_be_bytes).unwrap_or_default())
    }

    fn i32(&mut self) -> Done<i32> {
        Ok(self.take(4)?.try_into().map(i32::from_be_bytes).unwrap_or_default())
    }

    fn text(&mut self) -> Done<String> {
        let count = self.i16()?.max(0) as usize;
        Ok(String::from_utf8_lossy(self.take(count)?).into_owned())
    }

    fn bytes(&mut self) -> Done<Vec<u8>> {
        let count = self.i32()?.max(0) as usize;
        self.take(count).map(<[u8]>::to_vec)
    }

    fn numbers(&mut self) -> Done<()> {
        let count = self.i32()?.max(0) as usize;
        self.take(count.saturating_mul(4)).map(drop)
    }
}

/// A connection to one server of the cluster.
struct Server {
    wire: Wire,
    asked: i32,
}

impl Server {
    async fn open(to: &Address, host: &str, port: u16, any_certificate: bool) -> Done<Self> {
        let mut this = Self { wire: dial(host, port, to.encrypted(), any_certificate).await?, asked: 0 };
        if !to.user.is_empty() {
            this.login(to).await?;
        }
        Ok(this)
    }

    async fn ask(&mut self, (what, version): (i16, i16), question: Out) -> Done<In> {
        self.asked += 1;
        let head = Out::default().i16(what).i16(version).i32(self.asked).text("wavepost");
        let size = (head.0.len() + question.0.len()) as i32;
        self.wire.write_all(&[&size.to_be_bytes()[..], &head.0, &question.0].concat()).await?;
        self.wire.flush().await?;
        let size = self.wire.read_i32().await?;
        if !(4..=1 << 26).contains(&size) {
            return Err(Trouble::Broken("What answers there is no Kafka.".into()));
        }
        let mut answer = vec![0; size as usize];
        self.wire.read_exact(&mut answer).await?;
        Ok(In(answer, 4))
    }

    async fn login(&mut self, to: &Address) -> Done<()> {
        // The server names what it takes in every answer, so the first question may name something it does not know.
        let ways = ["SCRAM-SHA-512", "SCRAM-SHA-256", "PLAIN"];
        let mut wanted = to.wish("login").map_or_else(|| ways[0].to_owned(), str::to_uppercase);
        let mut answer = self.ask(HANDSHAKE, Out::default().text(&wanted)).await?;
        if answer.i16()? != 0 {
            let count = answer.i32()?.max(0);
            let mut known = Vec::new();
            for _ in 0..count {
                known.push(answer.text()?);
            }
            let way = ways.iter().find(|way| to.wish("login").is_none() && known.iter().any(|k| k == *way));
            wanted = (*way.ok_or_else(|| {
                Trouble::Broken(format!("Kafka does not take the login {wanted}. It takes {}.", known.join(", ")))
            })?)
            .to_owned();
            if self.ask(HANDSHAKE, Out::default().text(&wanted)).await?.i16()? != 0 {
                return Err(Trouble::Broken(format!("Kafka does not take the login {wanted}.")));
            }
        }
        match wanted.as_str() {
            "PLAIN" => self.prove(format!("\0{}\0{}", to.user, to.password)).await.map(drop),
            "SCRAM-SHA-256" => self.scram(to, hmac256, |key| Sha256::digest(key).to_vec()).await,
            "SCRAM-SHA-512" => self.scram(to, hmac512, |key| Sha512::digest(key).to_vec()).await,
            _ => Err(Trouble::Broken(format!(
                "WavePost does not know the login {wanted}. It knows {}.",
                ways.join(", ")
            ))),
        }
    }

    async fn prove(&mut self, word: String) -> Done<String> {
        let mut answer = self.ask(AUTHENTICATE, Out::default().bytes(word.as_bytes())).await?;
        let (code, why) = (answer.i16()?, answer.text()?);
        if code != 0 {
            return Err(Trouble::Broken(format!("Kafka refused the login: {why}")));
        }
        Ok(String::from_utf8_lossy(&answer.bytes()?).into_owned())
    }

    /// The password never goes over the wire, and the server proves that it knows it too.
    async fn scram(&mut self, to: &Address, mac: Keyed, hash: fn(&[u8]) -> Vec<u8>) -> Done<()> {
        let name = to.user.replace('=', "=3D").replace(',', "=2C");
        let first = format!("n={name},r={}", uuid::Uuid::new_v4().simple());
        let salted = self.prove(format!("n,,{first}")).await?;
        let (last, expected) = answer(&to.password, &first, &salted, mac, hash)
            .ok_or_else(|| Trouble::Broken("Kafka answered the login with something else than SCRAM.".into()))?;
        if self.prove(last).await?.trim_end() != expected {
            return Err(Trouble::Broken("This Kafka could not prove that it knows the password.".into()));
        }
        Ok(())
    }
}

type Keyed = fn(&[u8], &[u8]) -> Vec<u8>;

/// RFC 5802: what proves the password for the salt of the server, and what the server has to say to that.
fn answer(
    password: &str,
    first: &str,
    salted: &str,
    mac: Keyed,
    hash: fn(&[u8]) -> Vec<u8>,
) -> Option<(String, String)> {
    let of = |name: &str| salted.split(',').find_map(|part| part.strip_prefix(name));
    let nonce = of("r=").filter(|r| first.split_once("r=").is_some_and(|(_, own)| r.starts_with(own)))?;
    let salt = BASE64_STANDARD.decode(of("s=")?).ok()?;
    let rounds: u32 = of("i=")?.parse().ok().filter(|rounds| *rounds <= 1_000_000)?;
    let mut step = mac(password.as_bytes(), &[&salt[..], &[0, 0, 0, 1]].concat());
    let mut key = step.clone();
    for _ in 1..rounds {
        step = mac(password.as_bytes(), &step);
        key.iter_mut().zip(&step).for_each(|(k, s)| *k ^= s);
    }
    let last = format!("c=biws,r={nonce}");
    let all = format!("{first},{salted},{last}");
    let client = mac(&key, b"Client Key");
    let sign = mac(&hash(&client), all.as_bytes());
    let proof: Vec<u8> = client.iter().zip(sign).map(|(key, sign)| key ^ sign).collect();
    let server = mac(&mac(&key, b"Server Key"), all.as_bytes());
    Some((format!("{last},p={}", BASE64_STANDARD.encode(proof)), format!("v={}", BASE64_STANDARD.encode(server))))
}

fn hmac256(key: &[u8], text: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(text);
    mac.finalize().into_bytes().to_vec()
}

fn hmac512(key: &[u8], text: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha512>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(text);
    mac.finalize().into_bytes().to_vec()
}

fn words(code: i16) -> String {
    match code {
        2 => "the event was damaged on the way".into(),
        UNKNOWN_TOPIC => "it has no such topic and may not make it".into(),
        NO_LEADER | NOT_THE_LEADER => "the topic has no leader at the moment".into(),
        7 | 19 | 20 => "too few of its copies answered".into(),
        10 => "the event is larger than it takes".into(),
        17 => "the name of the topic is not allowed".into(),
        29..=31 => "this login may not do that".into(),
        code => format!("error {code}"),
    }
}

/// The checksum of Kafka, CRC-32C.
fn checksum(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte), |sum, _| (sum >> 1) ^ (0x82f6_3b78 & (sum & 1).wrapping_neg()))
    })
}

/// The hash Kafka's own clients choose the partition with, so that others who write the same chats choose the same one.
fn hash(key: &[u8]) -> u32 {
    const MIX: u32 = 0x5bd1_e995;
    let mut sum = 0x9747_b28c ^ key.len() as u32;
    let (words, rest) = key.as_chunks::<4>();
    for word in words {
        let mut one = u32::from_le_bytes(*word).wrapping_mul(MIX);
        one ^= one >> 24;
        sum = sum.wrapping_mul(MIX) ^ one.wrapping_mul(MIX);
    }
    if !rest.is_empty() {
        rest.iter().enumerate().for_each(|(at, byte)| sum ^= u32::from(*byte) << (8 * at));
        sum = sum.wrapping_mul(MIX);
    }
    sum ^= sum >> 13;
    sum = sum.wrapping_mul(MIX);
    sum ^ (sum >> 15)
}

fn batch(event: &Event<'_>, key: &str, at: i64) -> Vec<u8> {
    let headers = [("id", event.id), ("event", event.name), ("device", event.device)];
    let mut record = Out::default()
        .i8(0)
        .small(0)
        .small(0)
        .small_bytes(key.as_bytes())
        .small_bytes(event.body.as_bytes())
        .small(headers.len() as i64);
    for (name, value) in headers {
        record = record.small_bytes(name.as_bytes()).small_bytes(value.as_bytes());
    }
    // No compression, one record, and no producer id.
    let inside = Out::default().i16(0).i32(0).i64(at).i64(at).i64(-1).i16(-1).i32(-1).i32(1).small_bytes(&record.0);
    let mut out = Out::default().i64(0).i32(inside.0.len() as i32 + 9).i32(-1).i8(2).0;
    out.extend(checksum(&inside.0).to_be_bytes());
    out.extend(inside.0);
    out
}

pub struct Line {
    to: Address,
    any_certificate: bool,
    topic: String,
    /// The server that leads each partition, by number.
    partitions: Vec<i32>,
    places: HashMap<i32, (String, u16)>,
    servers: HashMap<i32, Server>,
}

impl Line {
    pub async fn open(to: &Address, any_certificate: bool) -> Done<Self> {
        let topic = if to.path.is_empty() { "wavepost".to_owned() } else { to.path.clone() };
        let mut line = Self {
            to: to.clone(),
            any_certificate,
            topic,
            partitions: Vec::new(),
            places: HashMap::new(),
            servers: HashMap::new(),
        };
        let mut first = Server::open(to, &to.host, to.port.unwrap_or(9092), any_certificate).await?;
        let mut made = false;
        // A topic that was just made has no leader for a moment.
        for _ in 0..40 {
            match line.look(&mut first).await? {
                0 if !line.partitions.is_empty() => return Ok(line),
                UNKNOWN_TOPIC if !made => {
                    made = true;
                    line.make_topic(&mut first).await?;
                }
                0 | UNKNOWN_TOPIC | NO_LEADER => tokio::time::sleep(std::time::Duration::from_millis(250)).await,
                code => return Err(line.refused(code)),
            }
        }
        Err(line.refused(NO_LEADER))
    }

    fn refused(&self, code: i16) -> Trouble {
        Trouble::Refused(format!("Kafka did not take it for \"{}\": {}.", self.topic, words(code)))
    }

    /// Asks who leads the partitions of the topic.
    async fn look(&mut self, server: &mut Server) -> Done<i16> {
        let mut answer = server.ask(METADATA, Out::default().i32(1).text(&self.topic).i8(0)).await?;
        answer.i32()?;
        for _ in 0..answer.i32()?.max(0) {
            let id = answer.i32()?;
            let host = answer.text()?;
            let port = answer.i32()?;
            answer.text()?;
            self.places.insert(id, (host, port as u16));
        }
        answer.text()?;
        answer.i32()?;
        answer.i32()?;
        let mut code = answer.i16()?;
        answer.text()?;
        answer.take(1)?;
        let mut leaders = Vec::new();
        for _ in 0..answer.i32()?.max(0) {
            let fault = answer.i16()?;
            leaders.push((answer.i32()?, answer.i32()?));
            answer.numbers()?;
            answer.numbers()?;
            answer.numbers()?;
            if fault == NO_LEADER {
                code = fault;
            }
        }
        leaders.sort_unstable();
        self.partitions = leaders.into_iter().map(|(_, leader)| leader).collect();
        Ok(code)
    }

    /// With as many partitions and copies as the cluster gives a topic by itself.
    async fn make_topic(&self, server: &mut Server) -> Done<()> {
        let wish = Out::default().i32(1).text(&self.topic).i32(-1).i16(-1).i32(0).i32(0).i32(10_000).i8(0);
        let mut answer = server.ask(CREATE_TOPICS, wish).await?;
        answer.i32()?;
        answer.i32()?;
        answer.text()?;
        match answer.i16()? {
            0 | TOPIC_EXISTS => Ok(()),
            code => Err(self.refused(code)),
        }
    }

    pub async fn send(&mut self, event: &Event<'_>) -> Done<()> {
        let key = if event.chat.is_empty() { event.device } else { event.chat };
        let partition = (hash(key.as_bytes()) & 0x7fff_ffff) as usize % self.partitions.len().max(1);
        let leader = self.partitions[partition];
        if !self.servers.contains_key(&leader) {
            let (host, port) =
                self.places.get(&leader).ok_or_else(|| Trouble::Broken("Kafka hides a server.".into()))?;
            let server = Server::open(&self.to, host, *port, self.any_certificate).await?;
            self.servers.insert(leader, server);
        }
        let Some(server) = self.servers.get_mut(&leader) else { unreachable!("it was just opened") };
        let at = jiff::Timestamp::now().as_millisecond();
        // Every copy has to have it, within ten seconds.
        let question = Out::default()
            .i16(-1)
            .i16(-1)
            .i32(10_000)
            .i32(1)
            .text(&self.topic)
            .i32(1)
            .i32(partition as i32)
            .bytes(&batch(event, key, at));
        let mut answer = server.ask(PRODUCE, question).await?;
        answer.i32()?;
        answer.text()?;
        answer.i32()?;
        answer.i32()?;
        match answer.i16()? {
            0 => Ok(()),
            // Another server leads by now.
            code @ (UNKNOWN_TOPIC | NO_LEADER | NOT_THE_LEADER) => Err(Trouble::Broken(self.refused(code).words())),
            code => Err(self.refused(code)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_and_partition_are_those_of_kafka() {
        assert_eq!(checksum(b"123456789"), 0xe306_9283);
        // From the tests of Kafka's Java client. The numbers there have a sign.
        for (key, sum) in [("21", -973_932_308), ("foobar", -790_332_482), ("a-little-bit-long-string", -985_981_536)] {
            assert_eq!(hash(key.as_bytes()) as i32, sum, "{key}");
        }
    }

    #[test]
    fn the_login_is_the_one_of_the_standard() {
        // The example of RFC 7677.
        let salted = "r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,s=W22ZaJ0SNY7soEsUEjb6gQ==,i=4096";
        let say = |first| answer("pencil", first, salted, hmac256, |key| Sha256::digest(key).to_vec());
        let (proof, server) = say("n=user,r=rOprNGfwEbeRWgbNEkqO").unwrap();
        assert!(proof.ends_with(",p=dHzbZapWIk4jUhN+Ute9ytag9zjfMHgsqmmiz7AndVQ="), "{proof}");
        assert_eq!(server, "v=6rriTRBi23WpRR/wtup+mMhUZUn/dB5nLTJRsjl95G4=");
        assert_eq!(say("n=user,r=another"), None);
    }

    #[test]
    fn small_numbers_take_one_byte() {
        let small = |value| Out::default().small(value).0;
        assert_eq!((small(0), small(-1), small(63), small(64)), (vec![0], vec![1], vec![126], vec![128, 1]));
    }
}
