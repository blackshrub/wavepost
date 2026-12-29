//! The pages people read first. Every command on them runs, every answer looks as they show it, and every link leads
//! somewhere. A field that gets another name fails here before anybody copies the old one.
#![cfg(unix)]

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::routing::{get, post};
use serde_json::{Value, json};

use crate::start::{Running, free_port, started};

const IMAGE: &str = "ghcr.io/blackshrub/wavepost";
const PICTURE: &str = "https://wavepost.dev/og.png";

/// What stands in for Docker and for a terminal. Everything else on the page runs as it is written.
const PRELUDE: &str = r#"
set -eu -o pipefail
curl() {
  case " $* " in
    # What it does on a computer is tried by hand, on a new one.
    *" https://wavepost.dev/install.sh "*) test -f "$REPO/site/public/install.sh" ;;
    *" -o compose.yaml "*) local file="${!#}"; test -f "$REPO/${file#*/main/}" ;;
    *" -O "*|*" -fO "*) local file="${!#}"; test -f "$REPO/${file#*/main/}" ;;
    *" -N "*) command curl -sS --fail-with-body --max-time 4 "$@" || [ $? = 28 ] ;;
    *) command curl -sS --fail-with-body "$@"; echo ;;
  esac
}
wavepost() {
  case "$1" in
    # The way back needs a number that is linked. It has a test of its own.
    move) case "$2" in postgres://*|back) return ;; esac
      WAVEPOST_DATA=$(mktemp -d) "$PROGRAM" "$@" --demo --yes </dev/null ;;
    restore) local file; file=$(ls "$BACKUPS"/*.age wavepost-*.age 2>/dev/null | head -1) || true
      WAVEPOST_DATA=$(mktemp -d) "$PROGRAM" restore "$file" </dev/null ;;
    *) "$PROGRAM" "$@" </dev/null ;;
  esac
}
# It would install it on the computer that runs the tests. It has tests of its own, in a home of their own.
sudo() { [ "$*" = "./wavepost setup" ]; }
ssh() { [ "$1" = -L ]; }
docker() {
  case "$*" in
    *" cat $WAVEPOST_DATA/api-key") cat "$WAVEPOST_DATA/api-key" ;;
    "compose exec wavepost wavepost setup") ;;
    "compose exec wavepost wavepost "*) shift 4; wavepost "$@" ;;
    "compose run --rm -v "*" wavepost move "*) shift 6; wavepost "$@" ;;
    "compose up -d"|"compose pull"|"compose logs wavepost") grep -q '^  wavepost:' "$REPO/compose.yaml" ;;
    "run -d --name wavepost"*" $IMAGE"|"run -d --name wavepost"*" $IMAGE --demo"|"run -p 127.0.0.1:3000:3000 $IMAGE --demo"|"logs wavepost") ;;
    "run --rm -it "*) while [ "$1" != "$IMAGE" ]; do shift; done; shift; wavepost "$@" ;;
    *) echo "no page may say: docker $*" >&2; return 1 ;;
  esac
}
git() {
  test "$1" = clone && test -x "$REPO/scripts/build.sh" && mkdir -p wavepost/scripts wavepost/target/release
  printf '#!/bin/sh\ntest -z "$*" || grep -q "^  $1) " "$REPO/scripts/build.sh"\n' > wavepost/scripts/build.sh
  printf '#!/bin/sh\ntest "$*" = --demo\n' > wavepost/target/release/wavepost
  chmod +x wavepost/scripts/build.sh wavepost/target/release/wavepost
}
"#;

struct Block {
    line: usize,
    kind: String,
    text: String,
    /// The line of text above it.
    above: String,
}

fn home() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn page(name: &str) -> String {
    std::fs::read_to_string(home().join(name)).unwrap()
}

fn blocks(page: &str) -> Vec<Block> {
    let (mut all, mut open, mut above) = (Vec::new(), None::<Block>, String::new());
    for (n, line) in page.lines().enumerate() {
        match (&mut open, line.strip_prefix("```")) {
            (Some(_), Some(_)) => all.extend(open.take()),
            (Some(block), None) => block.text += &format!("{line}\n"),
            (None, Some(kind)) => {
                open = Some(Block { line: n + 1, kind: kind.into(), text: String::new(), above: above.clone() });
            }
            (None, None) if !line.trim().is_empty() => above = line.into(),
            (None, None) => {}
        }
    }
    all
}

/// Everything in the example stands in the real answer too, with the same kind of value.
fn looks_like(example: &Value, real: &Value, at: &str) {
    match (example, real) {
        (Value::Object(fields), Value::Object(there)) => {
            for (name, value) in fields {
                let real = there.get(name).unwrap_or_else(|| panic!("{at}.{name} is in no answer: {real}"));
                looks_like(value, real, &format!("{at}.{name}"));
            }
        }
        _ => assert_eq!(std::mem::discriminant(example), std::mem::discriminant(real), "{at}: {example} or {real}"),
    }
}

/// A gateway with practice people, and somebody who takes its webhooks and has a picture to fetch.
struct Place {
    dir: tempfile::TempDir,
    port: String,
    helper: String,
    events: Arc<Mutex<Vec<Value>>>,
    _program: Running,
}

impl Place {
    async fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        for folder in ["data", "backups", "work", "old", "browser"] {
            std::fs::create_dir(dir.path().join(folder)).unwrap();
        }
        crate::moves::gowa(&dir.path().join("old"));
        crate::moves::browser(&dir.path().join("browser"));
        std::fs::write(dir.path().join("work/offer.pdf"), "%PDF-1.4\n1 0 obj<<>>endobj\ntrailer<<>>\n%%EOF").unwrap();
        // A release with a key of its own, since the real one is not here.
        let sign = "ssh-keygen -q -t ed25519 -N '' -f key && sha256sum offer.pdf > SHA256SUMS &&
                    ssh-keygen -q -Y sign -f key -n file SHA256SUMS && echo \"wavepost $(cat key.pub)\" > own-signers";
        let signed = std::process::Command::new("sh").arg("-c").arg(sign).current_dir(dir.path().join("work")).status();
        assert!(signed.unwrap().success());
        let events = Arc::new(Mutex::new(Vec::new()));
        let (kept, picture) = (events.clone(), std::fs::read(home().join("site/public/og.png")).unwrap());
        let take = move |axum::Json(event): axum::Json<Value>| async move { kept.lock().unwrap().push(event) };
        // A Chatwoot that has no inbox yet, and makes the one it is asked for.
        let inboxes = get(|| async { axum::Json(json!({ "payload": [] })) })
            .post(|axum::Json(wish): axum::Json<Value>| async move {
                let hook = wish["channel"]["webhook_url"].clone();
                axum::Json(json!({ "id": 7, "name": wish["name"], "channel_type": "Channel::Api", "webhook_url": hook, "secret": "s" }))
            });
        let web = Router::new().route("/hook", post(take)).route("/og.png", get(|| async { picture }));
        let web = web.route("/api/v1/accounts/1/inboxes", inboxes);
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let helper = format!("http://{}", socket.local_addr().unwrap());
        tokio::spawn(async { axum::serve(socket, web).await });
        let (data, port) = (dir.path().join("data"), free_port());
        let settings = [("PORT", port.clone()), ("WAVEPOST_MEDIA_HOSTS", "127.0.0.1".into())];
        let start = move || started(&data, &[("PORT", &settings[0].1), ("WAVEPOST_MEDIA_HOSTS", &settings[1].1)]);
        let (program, _) = tokio::task::spawn_blocking(start).await.unwrap();
        Self { dir, port, helper, events, _program: program }
    }

    fn at(&self, folder: &str) -> PathBuf {
        self.dir.path().join(folder)
    }

    /// The text of a page with the addresses of this place.
    fn here(&self, text: &str) -> String {
        let folder = |name: &str| self.at(name).to_string_lossy().into_owned();
        text.replace("localhost:3000", &format!("127.0.0.1:{}", self.port))
            .replace(PICTURE, &format!("{}/og.png", self.helper))
            .replace("https://example.com/hook", &format!("{}/hook", self.helper))
            .replace("https://chat.example.com", &self.helper)
            .replace("your access token", "token")
            .replace("@proxy.example.com:1080", "@127.0.0.1:9")
            .replace("-f release-signers", "-f own-signers")
            .replace("/path/to/gowa", &folder("old"))
            .replace("/path/to/.sessions", &folder("browser"))
            .replace(" /gowa", &format!(" {}/storages", folder("old")))
            .replace("/backups", &folder("backups"))
            .replace(" /data/", &format!(" {}/", folder("data")))
            .replace(" /data ", &format!(" {} ", folder("data")))
            // On the page it is another way to link the same number, here that one is linked already.
            .replace("main/pair-code", "till/pair-code")
    }

    /// Runs commands one after the other, as a reader would, and gives what each block printed.
    async fn run(&self, page: &str, blocks: &[Block]) -> Vec<(usize, String)> {
        let mut script = PRELUDE.to_owned();
        for block in blocks.iter().filter(|b| b.kind == "sh") {
            if block.text.contains("/pair-code") {
                script += "curl -X POST $B/devices -H \"Authorization: Bearer $KEY\" -d '{\"id\": \"till\"}' \
                           -H 'Content-Type: application/json' >/dev/null\n";
            }
            script += &format!("cd \"$WORK\"; echo '@@ {}'; echo '{page}:{}' >&2\n", block.line, block.line);
            script += &self.here(&block.text);
        }
        let mut shell = tokio::process::Command::new("bash");
        shell.arg("-c").arg(script).env("PROGRAM", env!("CARGO_BIN_EXE_wavepost")).env("IMAGE", IMAGE);
        shell.env("REPO", home()).env("WORK", self.at("work")).env("BACKUPS", self.at("backups"));
        // `wavepost call` asks the gateway of this place, and not whatever else answers on port 3000.
        shell.env("PORT", &self.port);
        shell.env("WAVEPOST_DATA", self.at("data")).env("WAVEPOST_BACKUP_PASSWORD", "a password for the test");
        let done = shell.output().await.unwrap();
        let (said, wrong) = (String::from_utf8_lossy(&done.stdout), String::from_utf8_lossy(&done.stderr));
        assert!(done.status.success(), "the last of these lines of a page does not work:\n{wrong}\n{said}");
        let parts = said.split("@@ ").skip(1).filter_map(|part| part.split_once('\n'));
        parts.map(|(line, out)| (line.parse().unwrap(), out.trim().to_owned())).collect()
    }

    async fn ask(&self, method: &str, path: &str, body: &Value) -> (u16, Value) {
        let key = std::fs::read_to_string(self.at("data/api-key")).unwrap();
        let url = format!("http://127.0.0.1:{}{path}", self.port);
        let request = reqwest::Client::new().request(method.parse().unwrap(), url).bearer_auth(key.trim());
        let answer = request.json(body).send().await.unwrap();
        (answer.status().as_u16(), answer.json().await.unwrap_or_default())
    }
}

#[tokio::test]
async fn the_commands_of_the_readme_and_its_pages_work() {
    // One topic a page. Together they are one story, from the first start to the settings.
    let pages =
        ["reliability", "practice", "move", "features", "webhooks", "chatwoot", "bots", "ai-agents", "settings"];
    let pages = pages.iter().map(|name| format!("docs/{name}.md"));
    let all: Vec<_> =
        std::iter::once("README.md".to_owned()).chain(pages).flat_map(|name| blocks(&page(&name))).collect();
    let place = Place::new().await;
    let out = place.run("the docs", &all).await;
    let json = |has: &str| -> Value {
        let block = all.iter().find(|b| b.kind == "json" && b.text.contains(has)).unwrap();
        serde_json::from_str(&place.here(&block.text)).unwrap()
    };
    let sent = out.iter().find(|(_, said)| said.contains("Your order is ready.")).unwrap();
    let answer: Value = serde_json::from_str(sent.1.lines().last().unwrap()).unwrap();
    let example = json("\"accepted\"");
    looks_like(&example, &answer, "answer");
    for field in ["state", "chat", "text", "metadata"] {
        assert_eq!(example[field], answer[field], "{field}");
    }

    let (status, key) = place.ask("POST", "/v1/keys", &json("only_to")).await;
    assert_eq!(status, 201, "{key}");
    let mcp = json("mcpServers")["mcpServers"]["wavepost"]["url"].as_str().unwrap().to_owned();
    let path = mcp.split_once(&place.port).unwrap().1;
    let hello = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    assert!(place.ask("POST", path, &hello).await.1["result"]["tools"].is_array());

    // The webhook on the page is there now, so the next message is told to it.
    let text = json!({ "to": "6281200000001", "text": "Once more", "wait_seconds": 5 });
    place.ask("POST", "/v1/devices/main/messages/text", &text).await;
    let example = json("message.ack");
    for _ in 0..200 {
        let told = place.events.lock().unwrap().iter().find(|e| e["event"] == "message.ack").cloned();
        if let Some(told) = told {
            return looks_like(&example, &told, "event");
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the event of the page never came: {:?}", place.events);
}

/// Starts a receiver from the page, sends somebody a message who answers, and reads what the receiver prints.
async fn receives(place: &Place, program: &str, how: &[&str], code: &str) {
    let port = free_port();
    let mut child = Command::new(program);
    child.args(how).arg(code.replace("8080", &port)).stdout(Stdio::piped()).stderr(Stdio::inherit());
    let mut child = Running(child.spawn().unwrap_or_else(|e| panic!("{program} runs the example: {e}")));
    let url = format!("http://127.0.0.1:{port}/");
    let mut unsigned = None;
    for _ in 0..200 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if let Ok(answer) = reqwest::Client::new().post(&url).body("{}").send().await {
            unsigned = Some(answer.status().as_u16());
            break;
        }
    }
    assert_eq!(unsigned, Some(401), "{program} refuses what is not signed");
    let hook = json!({ "url": url, "events": ["message"], "secret": "a long secret" });
    assert_eq!(place.ask("POST", "/v1/webhooks", &hook).await.0, 201);
    let words = format!("Hello {program}");
    let text = json!({ "to": "6281200000001", "text": words });
    place.ask("POST", "/v1/devices/main/messages/text", &text).await;
    let out = child.0.stdout.take().unwrap();
    let answer = format!("I read: {words}");
    let read = tokio::task::spawn_blocking(move || {
        BufReader::new(out).lines().map_while(Result::ok).find(|line| line.contains(&answer))
    });
    let line = tokio::time::timeout(Duration::from_secs(20), read).await.expect("the receiver hears of it").unwrap();
    assert!(line.unwrap().starts_with("main 6281200000001"), "device, person and text stand in one line");
}

/// The line and the socket on the page both hear what happens, the second with the key a browser can give.
#[tokio::test]
async fn the_streams_on_the_page_of_events_work() {
    let (place, all) = (Place::new().await, blocks(&page("docs/events.md")));
    let device = json!({ "id": "main" });
    assert_eq!(place.ask("POST", "/v1/devices", &device).await.0, 201);
    place.ask("GET", "/v1/devices/main/qr", &Value::Null).await;
    let key = std::fs::read_to_string(place.at("data/api-key")).unwrap().trim().to_owned();
    let code = |kind: &str| place.here(&all.iter().find(|b| b.kind == kind).unwrap().text);
    let mut line = Command::new("bash");
    line.arg("-c").arg(code("sh")).env("KEY", &key).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut page = Command::new("node");
    let script = format!("const key = {};{}live.onopen = () => console.log(\"open\");", json!(key), code("js"));
    page.arg("--input-type=module").arg("-e").arg(script).stdout(Stdio::piped()).stderr(Stdio::inherit());
    let mut hears = Vec::new();
    for (mut program, ready) in [(line, ": ready"), (page, "open")] {
        let mut child = Running(program.spawn().unwrap());
        let mut lines = BufReader::new(child.0.stdout.take().unwrap()).lines().map_while(Result::ok);
        let wait = tokio::task::spawn_blocking(move || {
            let found = lines.any(|l| l.contains(ready));
            (lines, found)
        });
        let (lines, found) = tokio::time::timeout(Duration::from_secs(20), wait).await.expect("it starts").unwrap();
        assert!(found, "{ready}");
        hears.push((child, lines));
    }
    let text = json!({ "to": "6281200000001", "text": "Hello stream", "wait_seconds": 5 });
    for _ in 0..100 {
        if place.ask("POST", "/v1/devices/main/messages/text", &text).await.0 < 300 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    for (child, mut lines) in hears {
        let heard = tokio::task::spawn_blocking(move || lines.any(|l| l.contains("I read: Hello stream")));
        assert!(tokio::time::timeout(Duration::from_secs(20), heard).await.expect("the answer in time").unwrap());
        drop(child);
    }
}

#[tokio::test]
async fn the_commands_of_the_first_steps_work() {
    let (place, all) = (Place::new().await, blocks(&page("docs/first-steps.md")));
    let out = place.run("docs/first-steps.md", &all).await;
    let last = &out.last().unwrap().1;
    assert!(last.contains("\"messages\"") || last.contains("3EB0"), "the search and the list show messages: {last}");
    let device = place.ask("GET", "/v1/devices/main", &Value::Null).await.1;
    let state = format!("says `{}` when it is done", device["state"].as_str().unwrap());
    assert!(page("docs/first-steps.md").contains(&state), "{state}");
    assert!(device["jid"].as_str().unwrap().ends_with("@s.whatsapp.net"));
    let code = |kind: &str| all.iter().find(|b| b.kind == kind).unwrap().text.clone();
    receives(&place, "node", &["--input-type=module", "-e"], &code("js")).await;
    receives(&place, "python3", &["-u", "-c"], &code("python")).await;
}

/// `node site/scripts/operations.mjs http://127.0.0.1:3000` makes the file from a running gateway.
#[test]
fn the_site_and_the_docs_know_every_operation() {
    let site: Value = serde_json::from_str(include_str!("../../site/public/operations.json")).unwrap();
    let areas = site["areas"].as_object().unwrap().values().flat_map(|list| list.as_array().unwrap());
    let mut shown: Vec<String> = areas.map(|op| op["id"].as_str().unwrap().to_owned()).collect();
    let all = wavepost::ops::all();
    let mut real: Vec<String> = all.ops().iter().map(|op| op.name.replace('.', "_")).collect();
    shown.sort();
    real.sort();
    assert_eq!(shown, real);
    let tools = all.ops().iter().filter(|op| op.is_tool).count();
    let words =
        format!("{} operations. Each has a route under `/v1` and a line in the OpenAPI file, and {tools} ", real.len());
    assert!(include_str!("../../docs/features.md").contains(&words), "docs/features.md has to say: {words}");
}

#[tokio::test]
async fn the_requests_for_buttons_and_the_steps_of_an_update_work() {
    let place = Place::new().await;
    let made = blocks(
        "```sh\nB=http://localhost:3000/v1\nKEY=$(docker exec wavepost cat /data/api-key)\n\
         curl -X POST $B/devices -H \"Authorization: Bearer $KEY\" -H 'Content-Type: application/json' -d '{\"id\": \"main\"}'\n\
         curl $B/devices/main/qr -H \"Authorization: Bearer $KEY\"\n```\n",
    );
    // The install page speaks of a number that is there already.
    let steps: Vec<Block> = made.into_iter().chain(blocks(&page("docs/install.md"))).collect();
    let out = place.run("docs/install.md", &steps).await;
    let kept = std::fs::read_dir(place.at("data")).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap());
    assert!(
        kept.into_iter().any(|name| name.starts_with("wavepost-") && name.ends_with(".age")),
        "the backup before an update is there"
    );
    assert!(out.iter().any(|(_, said)| said.contains("\"reachable\":")), "the proxy was tried");
    assert!(
        out.iter().any(|(_, said)| said.contains("\"in_use\":\"socks5://***@")),
        "the proxy is in use, without its password"
    );
    // Every name in the data folder is explained on the page.
    let text = page("docs/install.md");
    for file in std::fs::read_dir(place.at("data")).unwrap() {
        let name = file.unwrap().file_name().to_string_lossy().into_owned();
        let name = name.trim_end_matches("-wal").trim_end_matches("-shm");
        assert!(
            name.ends_with(".tar.gz.age") || text.contains(&format!("| `{name}` |")),
            "docs/install.md does not explain {name}"
        );
    }
    let requests: Vec<Block> = blocks(&page("docs/buttons.md")).into_iter().filter(|b| b.kind == "json").collect();
    assert_eq!(requests.len(), 3);
    for request in requests {
        let route = request.above.trim_matches('`').strip_prefix("POST ...").expect("the route stands above it");
        let mut body: Value = serde_json::from_str(&place.here(&request.text)).unwrap();
        body["wait_seconds"] = json!(10);
        let (status, answer) = place.ask("POST", &format!("/v1/devices/main{route}"), &body).await;
        assert!(
            status < 300 && answer["state"] != "failed" && answer["error"].is_null(),
            "docs/buttons.md:{}: {answer}",
            request.line
        );
    }
}

/// How GitHub names the place of a heading.
fn place_of(heading: &str) -> String {
    let kept = heading.trim().to_lowercase().replace(['`', '*'], "");
    kept.chars().filter(|c| c.is_alphanumeric() || " -_".contains(*c)).map(|c| if c == ' ' { '-' } else { c }).collect()
}

/// The pages to start with name the buttons as the dashboard shows them in that language.
#[test]
fn the_start_pages_name_the_buttons_as_they_are() {
    let bold = regex::Regex::new(r"\*\*(.+?)\*\*").unwrap();
    for language in ["es", "id", "pt", "zh"] {
        let read = |path: String| std::fs::read_to_string(home().join(path)).unwrap();
        let words = read(format!("web/words/{language}.json"));
        let page = read(format!("docs/start/{language}.md"));
        for name in bold.captures_iter(&page) {
            assert!(words.contains(&format!("\"{}\"", &name[1])), "{language}: no button is called {}", &name[1]);
        }
    }
}

#[test]
fn the_links_in_the_docs_lead_somewhere() {
    let mut pages = vec!["README.md".to_owned(), "CONTRIBUTING.md".into(), "SECURITY.md".into(), "PRODUCT.md".into()];
    pages.extend(["clients/python/README.md".into(), "clients/typescript/README.md".into()]);
    pages.extend([
        "integrations/n8n/README.md".into(),
        "tests/moves/README.md".into(),
        "vendor/README.md".into(),
        "libraries/rustls-acme/README.md".into(),
    ]);
    for folder in ["docs", "docs/releases", "docs/start", "docs/switch"] {
        let all =
            std::fs::read_dir(home().join(folder)).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap());
        pages.extend(all.filter(|f| f.ends_with(".md")).map(|f| format!("{folder}/{f}")));
    }
    let link = regex::Regex::new(r#"\]\(([^)\s]+)|(?:href|src|srcset)="([^"\s]+)"#).unwrap();
    let route = regex::Regex::new(r"/v1/[a-z][^\s`'\x22?|)<,;]*").unwrap();
    let ours = "https://github.com/blackshrub/wavepost/blob/main/";
    let registry = wavepost::ops::all();
    let known: Vec<Vec<&str>> = registry.ops().iter().map(|op| op.path.split('/').skip(1).collect()).collect();
    let (mut wrong, mut followed) = (BTreeSet::new(), 0);
    for name in &pages {
        let text = page(name);
        for found in link.captures_iter(&text) {
            let whole = found.get(1).or(found.get(2)).unwrap().as_str();
            let (target, from) = whole.strip_prefix(ours).map_or((whole, Path::new(name).parent()), |t| (t, None));
            if target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            followed += 1;
            let (file, heading) = target.split_once('#').unwrap_or((target, ""));
            let file = if file.is_empty() { PathBuf::from(name) } else { from.unwrap_or(Path::new("")).join(file) };
            let there = home().join(&file);
            let headings = || std::fs::read_to_string(&there).unwrap_or_default();
            let stands = |page: String| {
                page.lines().any(|l| l.starts_with('#') && place_of(l.trim_start_matches('#')) == heading)
            };
            if !there.exists() || !heading.is_empty() && !stands(headings()) {
                wrong.insert(format!("{name}: {whole}"));
            }
        }
        // Every address of the API that a page names is one the program answers. The pages in docs/switch name those of
        // other gateways, and `scripts/routes.mjs` checks ours in them.
        for found in route.find_iter(&text).filter(|_| !name.starts_with("docs/switch/")) {
            let path = found.as_str().trim_end_matches(['.', ':', '/']);
            let parts: Vec<&str> = path.split('/').skip(2).collect();
            let fits = |op: &Vec<&str>| {
                op.len() == parts.len() && op.iter().zip(&parts).all(|(a, b)| a == b || a.starts_with('{'))
            };
            let other = ["openapi.json", "events", "guests"].contains(&parts[0])
                || path.ends_with("/bridge")
                || path.contains("/messages/..");
            if !other && !known.iter().any(fits) {
                wrong.insert(format!("{name}: {path}"));
            }
        }
    }
    assert!(wrong.is_empty() && followed > 40, "{followed} links followed, these lead nowhere: {wrong:#?}");
}

#[test]
fn the_pace_in_the_docs_is_the_pace_of_the_program() {
    let text = page("docs/keep-your-number.md");
    let rows = [("today", 0), ("1 day", 1), ("3 days", 3), ("1 week", 7), ("2 weeks", 14), ("1 month", 30)];
    for (since, days) in rows {
        let limit = wavepost::rules::daily_limit(None, Some(0), days * 86_400);
        let row = format!("| {since} | {} |", limit.map_or("no limit".into(), |n| n.to_string()));
        assert!(text.contains(&row), "{row}");
    }
}

/// Each step stops the release, and a step that somebody takes out by mistake would be missed by nobody.
#[test]
fn a_release_is_tried_before_it_goes_out() {
    let read = |name: &str| std::fs::read_to_string(format!("{}/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let (release, tries, image) = (read("scripts/release.sh"), read("scripts/try-release.sh"), read("Dockerfile"));
    let at = |words: &str| release.find(words).unwrap_or_else(|| panic!("release.sh lacks {words}"));
    let steps = [
        "node scripts/libraries.mjs",
        "scripts/try-release.sh parts",
        // Only a rehearsal may leave the build from nothing out.
        "if [ \"${1:-}\" = publish ] || [ \"${SOURCE_TRIED:-}\" != \"$(git rev-parse HEAD)\" ]; then scripts/try-release.sh source &",
        "cargo zigbuild",
        "scripts/try-release.sh image",
        "scripts/try-release.sh programs",
        "wait $source",
        "docker push",
        "$name:latest is not $version in the registry",
        "Strangers cannot pull $name:$version",
        "git push origin HEAD:main",
        "ssh-keygen -q -Y sign",
        "gh release create",
        "scripts/try-release.sh published",
    ];
    assert!(steps.map(at).is_sorted(), "the steps of a release are out of order");
    for words in [
        "debian:10-slim ubuntu:20.04",
        "-cpu qemu64",
        "linux/arm64",
        "linux/arm/v7",
        "--no-cache --pull",
        "ssh-keygen -Y verify",
    ] {
        assert!(tries.contains(words), "try-release.sh lacks {words}");
    }
    // Nobody can put another image in the place of one that is named with its digest.
    let ours = |l: &str| l.starts_with("FROM scratch ") || l.starts_with("FROM ffmpeg-");
    let of_others = image.lines().filter(|l| l.starts_with("FROM ") && !ours(l));
    assert!(of_others.clone().count() >= 5 && of_others.clone().all(|l| l.contains("@sha256:")));
    assert_eq!(read("docs/release-signers").lines().count(), 1);
}

/// Docker gets only the files that .dockerignore lets through. One that the program is made with and that stays behind
/// stops every image built from the source, after ten minutes.
#[test]
fn docker_gets_every_file_the_program_is_made_with() {
    let rules = page(".dockerignore");
    let has = |rule: &str| rules.lines().any(|l| l == rule);
    let (mut folders, mut seen) = (vec![home().join("src")], 0);
    while let Some(folder) = folders.pop() {
        for file in std::fs::read_dir(&folder).unwrap().map(|f| f.unwrap().path()) {
            if file.is_dir() {
                folders.push(file);
                continue;
            }
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            // The tests are not part of the program.
            let program = text.split("#[cfg(test)]").next().unwrap();
            for part in program.split("include_").skip(1).filter(|p| p.starts_with("str!(") || p.starts_with("bytes!("))
            {
                let named = part.split('"').nth(1).unwrap();
                // Those build.rs writes are made inside Docker.
                if named == "OUT_DIR" {
                    continue;
                }
                let real = folder.join(named).canonicalize().unwrap();
                let name = real.strip_prefix(home()).unwrap().to_str().unwrap();
                let top = name.split('/').next().unwrap();
                let kept_out = has(top) || !name.contains('/') && name.ends_with(".md");
                assert!(
                    !kept_out || has(&format!("!{name}")),
                    "{} needs {name}, and .dockerignore keeps it out",
                    file.display()
                );
                seen += usize::from(top != "src");
            }
        }
    }
    assert!(seen >= 2, "the files outside src were not found");
}

/// Every host that stands in the source, of the gateway and of the WhatsApp library, is on the page about them.
#[test]
fn the_page_about_the_network_names_every_host() {
    const NOT_ASKED: &[(&str, &str)] = &[
        ("acme-staging-v02.api.letsencrypt.org", "the trial place of Let's Encrypt, which nothing here asks"),
        ("age-encryption.org", "the name of a file format"),
        ("agent.meta.ai", "the name of an experiment of WhatsApp"),
        ("call.whatsapp.com", "links for people"),
        ("chat.whatsapp.com", "links for people"),
        ("doc.evolution-api.com", "documentation, named in an answer"),
        ("docs.rs", "documentation"),
        ("faq.whatsapp.com", "the name of an experiment of WhatsApp"),
        ("maps.google.com", "links for people"),
        ("meta-ohttp-relay-prod.fastly-edge.com", "the name of an experiment of WhatsApp"),
        ("muse.ai", "the name of an experiment of WhatsApp"),
        ("s.whatsapp.net", "the end of an address"),
        ("type.googleapis.com", "the name of a format"),
        ("schemas.microsoft.com", "a name in the task that Windows starts"),
        ("vimeo.com", "links in the answers of a bot"),
        ("wa.me", "links for people"),
        ("whatsapp.com", "links for people"),
        ("whatsapp.net", "the end of a host"),
        ("wavepost.dev", "the page this program is sent from"),
        ("www.apple.com", "a name in the file that macOS starts"),
        ("www.googleapis.com", "the name of a right"),
        ("www.whatsapp.com", "links for people"),
        ("youtu.be", "links in the answers of a bot"),
        ("www.youtube.com", "links in the answers of a bot"),
    ];
    fn sources(folder: &Path, into: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() && !matches!(&*name, "tests" | "benches" | "examples" | "target") {
                sources(&path, into);
            } else if name.ends_with(".rs") && !name.contains("test") {
                into.push(path);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);
    sources(&root.join("vendor"), &mut files);
    sources(&root.join("libraries"), &mut files);
    let mut hosts = BTreeSet::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        let code = text.split("\nmod tests {").next().unwrap().split("#[cfg(test)]").next().unwrap();
        for line in code.lines().map(str::trim).filter(|l| !l.starts_with("//")) {
            for after in line.split("://").skip(1) {
                let end = after.find(|c: char| !(c.is_ascii_alphanumeric() || ".-".contains(c))).unwrap_or(after.len());
                hosts.insert(after[..end].trim_end_matches('.').to_owned());
            }
        }
    }
    let page = page("docs/network.md");
    let example = |host: &str| {
        ["example.com", "example", "invalid", "localhost"].iter().any(|end| host.ends_with(end))
            || !host.contains('.')
            || host.chars().all(|c| c.is_ascii_digit() || c == '.')
    };
    let known = |host: &str| page.contains(&format!("`{host}`")) || NOT_ASKED.iter().any(|(name, _)| *name == host);
    let silent: Vec<_> = hosts.iter().filter(|h| !example(h) && !known(h)).collect();
    assert!(hosts.len() > 20 && silent.is_empty(), "docs/network.md does not name {silent:?}");
}
