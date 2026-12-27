//! Queue servers that take the events. The servers here are small stand-ins that speak the real protocols. With
//! `WAVEPOST_TEST_QUEUES` real ones are tried too, see `scripts/try-queues.sh`.

use std::sync::Arc;

use axum::extract::{Path, RawQuery, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use parking_lot::Mutex;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

use crate::automation::until;
use crate::common::Api;
use crate::content::{received, words};

#[derive(Default)]
struct Shelf {
    /// Where an event went, its id and the event.
    took: Vec<(String, String, Value)>,
    /// Queues, streams and topics that somebody made.
    made: Vec<String>,
    /// Hangs up on the next event instead of confirming it.
    hang_up: bool,
    connections: usize,
}

type Shared = Arc<Mutex<Shelf>>;

impl Shelf {
    fn texts(&self) -> Vec<String> {
        self.took.iter().map(|(_, _, e)| e["payload"]["body"].as_str().unwrap_or_default().to_owned()).collect()
    }
}

/// Serves each connection with `talk`, and gives the place it listens at.
async fn server<F: Future<Output = std::io::Result<()>> + Send>(
    talk: impl Fn(BufReader<TcpStream>, Shared) -> F + Clone + Send + 'static,
) -> (Shared, String) {
    let shelf = Shared::default();
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = socket.local_addr().unwrap().to_string();
    let kept = shelf.clone();
    tokio::spawn(async move {
        loop {
            let (one, _) = socket.accept().await.unwrap();
            kept.lock().connections += 1;
            let (talk, shelf) = (talk.clone(), kept.clone());
            tokio::spawn(async move { talk(BufReader::new(one), shelf).await });
        }
    });
    (shelf, at)
}

fn frame(kind: u8, channel: u16, inside: &[u8]) -> Vec<u8> {
    let size = (inside.len() as u32).to_be_bytes();
    [&[kind][..], &channel.to_be_bytes(), &size, inside, &[0xce]].concat()
}

fn method(channel: u16, class: u16, number: u16, fields: &[u8]) -> Vec<u8> {
    frame(1, channel, &[&class.to_be_bytes()[..], &number.to_be_bytes(), fields].concat())
}

fn name(text: &str) -> Vec<u8> {
    [&[text.len() as u8][..], text.as_bytes()].concat()
}

/// Reads a short text and moves behind it.
fn read_name(from: &mut &[u8]) -> String {
    let (text, rest) = from[1..].split_at(from[0].into());
    *from = rest;
    String::from_utf8(text.to_vec()).unwrap()
}

/// A RabbitMQ that takes the login shop with the password p/w@d, and frames of 4,096 bytes.
async fn rabbit(mut wire: BufReader<TcpStream>, shelf: Shared) -> std::io::Result<()> {
    let mut hello = [0; 8];
    let read = wire.read_exact(&mut hello).await;
    if read.is_err() || &hello != b"AMQP\x00\x00\x09\x01" {
        // The system gives the port of a server that ended to the next one, and its visitors still knock.
        shelf.lock().connections -= 1;
        return Ok(());
    }
    wire.write_all(&method(0, 10, 10, &[0, 9, 0, 0, 0, 0, 0, 0, 0, 5, b'P', b'L', b'A', b'I', b'N', 0, 0, 0, 0]))
        .await?;
    let (mut place, mut id, mut size, mut body, mut tag) = (Vec::new(), String::new(), 0, Vec::new(), 0u64);
    loop {
        let mut head = [0; 7];
        wire.read_exact(&mut head).await?;
        let mut inside = vec![0; u32::from_be_bytes(head[3..7].try_into().unwrap()) as usize + 1];
        assert!(inside.len() + 7 <= 4096, "the frame is larger than agreed");
        wire.read_exact(&mut inside).await?;
        assert_eq!(inside.pop(), Some(0xce));
        let mut answer = Vec::new();
        match head[0] {
            1 => match (inside[1], inside[3]) {
                (10, 11) if !String::from_utf8_lossy(&inside).contains("\0shop\0p/w@d") => {
                    let why =
                        [&403u16.to_be_bytes()[..], &name("ACCESS_REFUSED - Login was refused"), &[0; 4]].concat();
                    answer = method(0, 10, 50, &why);
                }
                (10, 11) => answer = method(0, 10, 30, &[0, 10, 0, 0, 0x10, 0, 0, 60]),
                (10, 40) if inside[5..].starts_with(b"nowhere") => {
                    let why =
                        [&530u16.to_be_bytes()[..], &name("NOT_ALLOWED - vhost nowhere not found"), &[0; 4]].concat();
                    answer = method(0, 10, 50, &why);
                }
                (10, 40) => answer = method(0, 10, 41, &[0]),
                (20, 10) => answer = method(1, 20, 11, &[0; 4]),
                (40, 10) => answer = method(1, 40, 11, &[]),
                (50, 10) => {
                    let queue = read_name(&mut &inside[6..]);
                    shelf.lock().made.push(queue.clone());
                    answer = method(1, 50, 11, &[&name(&queue)[..], &[0; 8]].concat());
                }
                (50, 20) => answer = method(1, 50, 21, &[]),
                (85, 10) => answer = method(1, 85, 11, &[]),
                (60, 40) => {
                    let mut rest = &inside[6..];
                    let exchange = read_name(&mut rest);
                    place = vec![exchange, read_name(&mut rest)];
                }
                _ => {}
            },
            2 => {
                size = u64::from_be_bytes(inside[4..12].try_into().unwrap()) as usize;
                assert_eq!(inside[12..14], (1u16 << 15 | 1 << 13 | 1 << 12 | 1 << 7 | 1 << 6 | 1 << 5).to_be_bytes());
                let mut rest = &inside[14..];
                assert_eq!(read_name(&mut rest), "application/json");
                let table = u32::from_be_bytes(rest[..4].try_into().unwrap()) as usize;
                assert_eq!(rest[4 + table], 2, "the event is not marked as lasting");
                id = read_name(&mut &rest[5 + table..]);
                body.clear();
            }
            3 => body.extend(inside),
            _ => {}
        }
        if head[0] == 3 && body.len() == size {
            tag += 1;
            let mut shelf = shelf.lock();
            if std::mem::take(&mut shelf.hang_up) {
                return Ok(());
            }
            if shelf.made.is_empty() {
                let back = [&312u16.to_be_bytes()[..], &name("NO_ROUTE"), &name(&place[0]), &name(&place[1])].concat();
                answer = [method(1, 60, 50, &back), frame(2, 1, &[0; 14]), frame(3, 1, &body)].concat();
            } else {
                shelf.took.push((place.join(" "), id.clone(), serde_json::from_slice(&body).unwrap()));
            }
            answer.extend(method(1, 60, 80, &[&tag.to_be_bytes()[..], &[0]].concat()));
        }
        wire.write_all(&answer).await?;
    }
}

async fn wait_for(shelf: &Shared, count: usize) {
    until("the server has every event", async || shelf.lock().took.len() >= count).await;
}

#[tokio::test]
async fn rabbitmq_gets_every_event_once_and_in_order() {
    let mut api = Api::linked().await;
    let (shelf, at) = server(rabbit).await;
    let url = format!("amqp://shop:p/w@d@{at}/?queue=orders");
    let made = api.call("webhooks.create", json!({ "url": url, "events": ["message"] })).await;
    assert_eq!(made["url"], format!("amqp://shop:***@{at}/?queue=orders"));
    let long = "x".repeat(20_000);
    let texts: Vec<String> = (0..30).map(|n| if n == 7 { long.clone() } else { format!("Order {n}") }).collect();
    for (n, text) in texts.iter().enumerate() {
        api.whatsapp.deliver("shop", received(&format!("M{n}"), words(text), None)).await.unwrap();
    }
    wait_for(&shelf, 30).await;
    assert_eq!(shelf.lock().texts(), texts);
    assert_eq!(shelf.lock().took[0].0, "wavepost shop.message");
    assert_eq!(shelf.lock().made, ["orders"]);
    assert_eq!(shelf.lock().connections, 1);

    // Saved with the stars it was shown with, the password stays.
    let shown = made["url"].as_str().unwrap().replace("queue=orders", "queue=orders&key=wa.{event}");
    api.call("webhooks.update", json!({ "id": made["id"], "url": shown })).await;
    api.whatsapp.deliver("shop", received("M30", words("After"), None)).await.unwrap();
    wait_for(&shelf, 31).await;
    assert_eq!(shelf.lock().took[30].0, "wavepost wa.message");
    let list = api.call("webhooks.deliveries", json!({ "id": made["id"], "limit": 100 })).await.to_string();
    assert!(!list.contains("p/w@d") && list.contains(&format!("amqp://{at}/")), "{list}");
}

#[tokio::test]
async fn an_event_that_was_not_confirmed_goes_to_the_queue_again() {
    let mut api = Api::linked().await;
    let (shelf, at) = server(rabbit).await;
    let hook = json!({ "url": format!("amqp://shop:p/w@d@{at}/?queue=orders"), "events": ["message"] });
    api.call("webhooks.create", hook).await;
    api.whatsapp.deliver("shop", received("A", words("One"), None)).await.unwrap();
    wait_for(&shelf, 1).await;
    // The connection breaks after the event and before the word that it was kept.
    shelf.lock().hang_up = true;
    api.whatsapp.deliver("shop", received("B", words("Two"), None)).await.unwrap();
    api.whatsapp.deliver("shop", received("C", words("Three"), None)).await.unwrap();
    wait_for(&shelf, 3).await;
    assert_eq!(shelf.lock().texts(), ["One", "Two", "Three"]);
    assert_eq!(shelf.lock().connections, 2);
}

#[tokio::test]
async fn a_queue_server_that_was_away_gets_what_it_missed() {
    let mut api = Api::linked().await;
    // Nobody listens at port 1, and no other test can get it.
    let url = "amqp://shop:p/w@d@127.0.0.1:1/?queue=orders";
    let made = api.call("webhooks.create", json!({ "url": url, "events": ["message"] })).await;
    api.whatsapp.deliver("shop", received("A", words("One"), None)).await.unwrap();
    let list = json!({ "id": made["id"] });
    until("the first try failed", async || api.call("webhooks.deliveries", list.clone()).await[0]["attempts"] == 1)
        .await;
    let told = api.call("webhooks.deliveries", list).await[0].clone();
    assert_eq!(told["state"], "waiting");
    assert!(told["error"].as_str().unwrap().contains("could not be reached"), "{told}");
    // It comes back at another place, and what waits goes there.
    let (shelf, at) = server(rabbit).await;
    let url = format!("amqp://shop:p/w@d@{at}/?queue=orders");
    api.call("webhooks.update", json!({ "id": made["id"], "url": url })).await;
    api.call("webhooks.resend_failed", json!({ "id": made["id"] })).await;
    wait_for(&shelf, 1).await;
    assert_eq!(shelf.lock().took[0].1, told["request_id"].as_str().unwrap());
}

#[tokio::test]
async fn a_queue_server_that_refuses_says_why() {
    let mut api = Api::linked().await;
    let (_, at) = server(rabbit).await;
    let cases = [
        (format!("amqp://shop:wrong@{at}/"), "403, ACCESS_REFUSED"),
        (format!("amqp://shop:p/w@d@{at}/nowhere"), "vhost nowhere not found"),
        (format!("amqp://shop:p/w@d@{at}/"), "No queue takes \"wavepost.test\" from the exchange \"wavepost\""),
    ];
    for (url, why) in &cases {
        let hook = api.call("webhooks.create", json!({ "url": url, "events": ["message"] })).await;
        let tested = api.call("webhooks.test", json!({ "id": hook["id"] })).await;
        assert!(tested["ok"] == false && tested["error"].as_str().unwrap().contains(why), "{tested}");
    }
    for (url, why) in [
        ("amqp://host/?exchang=a", "There is exchange, queue, key"),
        ("mqtt://host/", "nor one of a queue server"),
        ("sqs://sqs.eu-west-1.amazonaws.com/1/orders", "write the key of Amazon"),
    ] {
        let (status, answer) = api.ask("owner", "POST", "/v1/webhooks", json!({ "url": url })).await;
        assert!(status == 400 && answer["error"]["message"].as_str().unwrap().contains(why), "{answer}");
    }
}

/// A NATS with JetStream and no stream yet.
async fn nats(mut wire: BufReader<TcpStream>, shelf: Shared) -> std::io::Result<()> {
    wire.write_all(b"INFO {\"headers\":true,\"jetstream\":true,\"max_payload\":65536}\r\n").await?;
    loop {
        let mut line = String::new();
        if wire.read_line(&mut line).await? == 0 {
            return Ok(());
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        match words[0] {
            "CONNECT" if !line.contains(r#""pass":"p/w@d""#) => {
                wire.write_all(b"-ERR 'Authorization Violation'\r\n").await?;
                return Ok(());
            }
            "PING" => wire.write_all(b"PONG\r\n").await?,
            "PUB" | "HPUB" => {
                let mut inside = vec![0; words.last().unwrap().parse::<usize>().unwrap() + 2];
                wire.read_exact(&mut inside).await?;
                let head = if words[0] == "HPUB" { words[3].parse().unwrap() } else { 0 };
                let body: Value = serde_json::from_slice(&inside[head..]).unwrap();
                let answer = if words[0] == "PUB" {
                    shelf.lock().made.push(body["subjects"][0].as_str().unwrap().to_owned());
                    r#"{"type":"stream"}"#.to_owned()
                } else if shelf.lock().made.is_empty() {
                    wire.write_all(format!("HMSG {} 1 16 16\r\nNATS/1.0 503\r\n\r\n\r\n", words[2]).as_bytes()).await?;
                    continue;
                } else {
                    let id = String::from_utf8_lossy(&inside[..head]).lines().nth(1).unwrap()[13..].to_owned();
                    shelf.lock().took.push((words[1].to_owned(), id, body));
                    r#"{"stream":"wavepost","seq":1}"#.to_owned()
                };
                // A ping in between does no harm.
                let text = format!("PING\r\nMSG {} 1 {}\r\n{answer}\r\n", words[2], answer.len());
                wire.write_all(text.as_bytes()).await?;
            }
            _ => {}
        }
    }
}

#[tokio::test]
async fn nats_keeps_every_event_in_a_stream() {
    let mut api = Api::linked().await;
    let (shelf, at) = server(nats).await;
    let hook = json!({ "url": format!("nats://shop:p/w@d@{at}/sales.wa"), "events": ["message"] });
    let hook = api.call("webhooks.create", hook).await;
    for n in 0..3 {
        api.whatsapp.deliver("shop", received(&format!("M{n}"), words(&format!("Order {n}")), None)).await.unwrap();
    }
    wait_for(&shelf, 3).await;
    assert_eq!(shelf.lock().texts(), ["Order 0", "Order 1", "Order 2"]);
    assert_eq!(shelf.lock().made, ["sales.wa.>"]);
    assert_eq!(shelf.lock().took[0].0, "sales.wa.shop.message");
    let list = api.call("webhooks.deliveries", json!({ "id": hook["id"] })).await;
    assert_eq!(list[2]["request_id"], shelf.lock().took[0].1);

    let wrong = json!({ "url": format!("nats://shop:wrong@{at}/"), "events": ["message"] });
    let wrong = api.call("webhooks.create", wrong).await;
    let tested = api.call("webhooks.test", json!({ "id": wrong["id"] })).await;
    assert!(tested["error"].as_str().unwrap().contains("Authorization Violation"), "{tested}");
}

/// A Kafka with the login PLAIN, whose topic is made on demand and has two partitions.
async fn kafka(mut wire: BufReader<TcpStream>, shelf: Shared) -> std::io::Result<()> {
    let own = wire.get_ref().local_addr()?;
    let mut known = false;
    let text = |t: &str| [&(t.len() as i16).to_be_bytes()[..], t.as_bytes()].concat();
    loop {
        let size = wire.read_i32().await?;
        let mut asked = vec![0; size as usize];
        wire.read_exact(&mut asked).await?;
        let what = i16::from_be_bytes([asked[0], asked[1]]);
        // After the name of the client, which has its length before it.
        let name = i16::from_be_bytes([asked[8], asked[9]]) as usize;
        let rest = &asked[10 + name..];
        let mut answer = asked[4..8].to_vec();
        match what {
            17 => {
                let code: i16 = if rest[2..] == *b"PLAIN" { 0 } else { 33 };
                answer.extend(code.to_be_bytes());
                answer.extend([&1i32.to_be_bytes()[..], &text("PLAIN")].concat());
            }
            36 => {
                known = rest[4..] == *b"\0shop\0p/w@d";
                answer.extend(if known { 0i16 } else { 58 }.to_be_bytes());
                answer.extend([&text(if known { "" } else { "Invalid username or password" })[..], &[0; 4]].concat());
            }
            _ if !known => return Ok(()),
            3 => {
                let there = !shelf.lock().made.is_empty();
                answer.extend([&[0; 4][..], &1i32.to_be_bytes(), &7i32.to_be_bytes(), &text("127.0.0.1")].concat());
                answer.extend([&i32::from(own.port()).to_be_bytes()[..], &(-1i16).to_be_bytes()].concat());
                answer.extend([&(-1i16).to_be_bytes()[..], &7i32.to_be_bytes(), &1i32.to_be_bytes()].concat());
                answer.extend([&if there { 0i16 } else { 3 }.to_be_bytes()[..], &text("sales"), &[0]].concat());
                answer.extend(if there { 2i32 } else { 0 }.to_be_bytes());
                for n in 0..if there { 2i32 } else { 0 } {
                    answer.extend([&[0; 2][..], &n.to_be_bytes(), &7i32.to_be_bytes(), &[0; 12]].concat());
                }
            }
            19 => {
                shelf.lock().made.push("sales".into());
                answer.extend([&[0; 4][..], &1i32.to_be_bytes(), &text("sales"), &[0; 4]].concat());
            }
            0 => {
                let start = rest.windows(9).position(|w| w == b"{\"device_").unwrap();
                let body = serde_json::Deserializer::from_slice(&rest[start..]).into_iter::<Value>().next();
                let id = rest.windows(3).position(|w| w == b"\x04id").unwrap() + 4;
                let id = String::from_utf8(rest[id..id + 36].to_vec()).unwrap();
                let partition = i32::from_be_bytes(rest[23..27].try_into().unwrap());
                shelf.lock().took.push((partition.to_string(), id, body.unwrap().unwrap()));
                answer.extend([&1i32.to_be_bytes()[..], &text("sales"), &1i32.to_be_bytes(), &[0; 34]].concat());
            }
            _ => {}
        }
        wire.write_i32(answer.len() as i32).await?;
        wire.write_all(&answer).await?;
    }
}

#[tokio::test]
async fn kafka_gets_the_events_of_a_chat_in_one_partition() {
    let mut api = Api::linked().await;
    let (shelf, at) = server(kafka).await;
    let hook = json!({ "url": format!("kafka://shop:p/w@d@{at}/sales"), "events": ["message"] });
    api.call("webhooks.create", hook).await;
    for n in 0..5 {
        api.whatsapp.deliver("shop", received(&format!("M{n}"), words(&format!("Order {n}")), None)).await.unwrap();
    }
    wait_for(&shelf, 5).await;
    let shelf = shelf.lock();
    assert_eq!(shelf.texts(), ["Order 0", "Order 1", "Order 2", "Order 3", "Order 4"]);
    assert!(shelf.took.iter().all(|(partition, ..)| *partition == shelf.took[0].0));
    assert_eq!(shelf.made, ["sales"]);
}

async fn sqs(State(shelf): State<Shared>, headers: HeaderMap, body: String) -> (StatusCode, axum::Json<Value>) {
    let body: Value = serde_json::from_str(&body).unwrap();
    let text = |name: &str| headers[name].to_str().unwrap().to_owned();
    assert!(text("authorization").contains("Credential=KEY/") && text("authorization").contains("/eu-west-1/sqs/"));
    let mut shelf = shelf.lock();
    match text("x-amz-target").as_str() {
        "AmazonSQS.CreateQueue" => {
            assert_eq!(body["Attributes"]["FifoQueue"], "true");
            shelf.made.push(body["QueueName"].as_str().unwrap().to_owned());
        }
        _ if shelf.made.is_empty() => {
            let why = json!({ "__type": "com.amazonaws.sqs#QueueDoesNotExist", "message": "There is none." });
            return (StatusCode::BAD_REQUEST, axum::Json(why));
        }
        _ => {
            let event = serde_json::from_str(body["MessageBody"].as_str().unwrap()).unwrap();
            let id = body["MessageDeduplicationId"].as_str().unwrap().to_owned();
            shelf.took.push((body["QueueUrl"].as_str().unwrap().to_owned(), id, event));
        }
    }
    (StatusCode::OK, axum::Json(json!({ "MessageId": "1" })))
}

async fn pusher(
    State(shelf): State<Shared>,
    Path(app): Path<String>,
    RawQuery(query): RawQuery,
    body: axum::Json<Value>,
) -> StatusCode {
    assert!(query.unwrap().starts_with("auth_key=KEY&auth_timestamp="));
    let event = serde_json::from_str(body["data"].as_str().unwrap()).unwrap();
    let place = format!("{app} {} {}", body["channel"].as_str().unwrap(), body["name"].as_str().unwrap());
    shelf.lock().took.push((place, String::new(), event));
    StatusCode::OK
}

#[tokio::test]
async fn sqs_and_pusher_take_events_with_a_signature() {
    let mut api = Api::linked().await;
    let (queue, channel) = (Shared::default(), Shared::default());
    let app = axum::Router::new().route("/", post(sqs)).with_state(queue.clone());
    let app = app.merge(axum::Router::new().route("/apps/{app}/events", post(pusher)).with_state(channel.clone()));
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = socket.local_addr().unwrap();
    tokio::spawn(async { axum::serve(socket, app).await });
    let one = format!("sqs+http://KEY:a/b+c@{at}/123/orders.fifo?region=eu-west-1");
    let two = format!("pusher+http://KEY:SECRET@{at}/77?channel=wa-{{device}}");
    api.call("webhooks.create", json!({ "url": format!("{one}, {two}"), "events": ["message"] })).await;
    api.whatsapp.deliver("shop", received("A", words("One"), None)).await.unwrap();
    api.whatsapp.deliver("shop", received("B", words("Two"), None)).await.unwrap();
    wait_for(&queue, 2).await;
    wait_for(&channel, 2).await;
    assert_eq!(queue.lock().texts(), ["One", "Two"]);
    assert_eq!(channel.lock().texts(), ["One", "Two"]);
    assert_eq!(queue.lock().made, ["orders.fifo"]);
    assert_eq!(channel.lock().took[0].0, "77 wa-shop message");
    assert!(queue.lock().took[0].0.ends_with("/123/orders.fifo"));
}

/// Addresses of real servers with blanks between them. Each takes a test and then events, and this says how fast.
#[tokio::test]
#[ignore = "needs servers, see scripts/try-queues.sh"]
async fn real_queue_servers_take_the_events() {
    let all = std::env::var("WAVEPOST_TEST_QUEUES").expect("WAVEPOST_TEST_QUEUES names servers");
    for url in all.split_whitespace() {
        let mut api = Api::linked().await;
        let hook = api.call("webhooks.create", json!({ "url": url, "events": ["message"] })).await;
        let tested = api.call("webhooks.test", json!({ "id": hook["id"] })).await;
        assert_eq!(tested["ok"], true, "{}: {tested}", hook["url"]);
        let start = std::time::Instant::now();
        for n in 0..200 {
            let text = words(&format!("Order {n}"));
            api.whatsapp.deliver("shop", received(&format!("M{n}"), text, None)).await.unwrap();
        }
        let list = json!({ "id": hook["id"], "state": "delivered", "limit": 200 });
        until("every event was confirmed", async || {
            api.call("webhooks.deliveries", list.clone()).await.as_array().unwrap().len() == 200
        })
        .await;
        println!("{}: 201 events in {} ms", hook["url"], start.elapsed().as_millis());
    }
}
