//! A program that knows only the address of the gateway is let in by somebody in a browser, and gets a key of its own.

use base64::Engine as _;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use reqwest::Url;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::common::Api;

const BACK: &str = "https://helper.example/mcp/callback";
const PROOF: &str = "a-long-secret-that-only-the-program-knows-0123456789";

async fn told(api: &Api, path: &str) -> Value {
    api.http.get(format!("{}{path}", api.base)).send().await.unwrap().json().await.unwrap()
}

async fn registered(api: &Api, name: &str, back: &str) -> String {
    let about = json!({ "client_name": name, "redirect_uris": [back], "token_endpoint_auth_method": "none" });
    let answer = api.http.post(format!("{}/oauth/register", api.base)).json(&about).send().await.unwrap();
    assert_eq!(answer.status(), 201);
    answer.json::<Value>().await.unwrap()["client_id"].as_str().unwrap().to_owned()
}

fn asked(client: &str, back: &str) -> Value {
    json!({
        "client_id": client, "redirect_uri": back, "response_type": "code", "state": "x y&z", "scope": "read",
        "code_challenge": BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(PROOF)), "code_challenge_method": "S256",
    })
}

async fn allowed(api: &Api, asked: &Value, key: Value) -> String {
    let (status, said) = api.ask("owner", "POST", "/v1/oauth/allow", json!({ "asked": asked, "key": key })).await;
    assert_eq!(status, 200, "{said}");
    let go = Url::parse(said["go"].as_str().unwrap()).unwrap();
    let part = |name: &str| go.query_pairs().find(|(n, _)| n == name).map(|(_, v)| v.into_owned()).unwrap();
    assert_eq!((part("state"), part("iss")), ("x y&z".into(), api.base.clone()));
    part("code")
}

async fn token(api: &Api, client: &str, back: &str, code: &str, proof: &str) -> (u16, Value) {
    let form = [
        ("grant_type", "authorization_code"),
        ("code", code),
        ("client_id", client),
        ("redirect_uri", back),
        ("code_verifier", proof),
    ];
    let text = serde_urlencoded::to_string(form).unwrap();
    let ask = api.http.post(format!("{}/oauth/token", api.base));
    let answer = ask.header("content-type", "application/x-www-form-urlencoded").body(text).send().await.unwrap();
    assert_eq!(answer.headers()["cache-control"], "no-store");
    (answer.status().as_u16(), answer.json().await.unwrap())
}

#[tokio::test]
async fn an_agent_finds_the_way_in_and_gets_the_key_that_was_chosen() {
    let mut api = Api::linked().await;
    let knock = api.http.post(format!("{}/mcp", api.base)).json(&json!({})).send().await.unwrap();
    assert_eq!(knock.status(), 401);
    let hint = knock.headers()["www-authenticate"].to_str().unwrap().to_owned();
    let place = hint.strip_prefix("Bearer resource_metadata=\"").unwrap().strip_suffix('"').unwrap();
    let about: Value = api.http.get(place).send().await.unwrap().json().await.unwrap();
    assert_eq!(about["resource"], format!("{}/mcp", api.base));
    let server = about["authorization_servers"][0].as_str().unwrap();
    assert_eq!(server, api.base);
    let ways = told(&api, "/.well-known/oauth-authorization-server").await;
    assert_eq!(ways, told(&api, "/.well-known/openid-configuration").await);
    assert_eq!(ways["issuer"], server);
    assert_eq!(ways["code_challenge_methods_supported"], json!(["S256"]));
    assert_eq!(ways["registration_endpoint"], format!("{server}/oauth/register"));
    assert_eq!(ways["token_endpoint"], format!("{server}/oauth/token"));

    let client = registered(&api, "Helper", BACK).await;
    let mut wish = asked(&client, BACK);
    wish["resource"] = about["resource"].clone();
    let (status, who) = api.ask("owner", "POST", "/v1/oauth/look", wish.clone()).await;
    assert_eq!(status, 200, "{who}");
    assert_eq!(
        (&who["name"], &who["place"], &who["permissions"]),
        (&json!("Helper"), &json!("helper.example"), &json!(["read"]))
    );
    let refuse = who["refuse"].as_str().unwrap();
    assert!(refuse.starts_with(&format!("{BACK}?error=access_denied&state=x+y%26z&iss=")), "{refuse}");

    let end = wavepost::core::now() + 3600;
    let key = json!({ "name": "Helper", "permissions": ["read"], "devices": ["shop"], "expires_at": end });
    let code = allowed(&api, &wish, key).await;
    let (status, got) = token(&api, &client, BACK, &code, PROOF).await;
    assert_eq!(status, 200, "{got}");
    assert_eq!((&got["token_type"], &got["scope"]), (&json!("Bearer"), &json!("read")));
    assert!((3500..=3600).contains(&got["expires_in"].as_i64().unwrap()), "{got}");
    let own = got["access_token"].as_str().unwrap();
    let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {} });
    let (status, tools) = api.ask(own, "POST", "/mcp", list).await;
    assert_eq!(status, 200);
    let named = |name: &str| tools["result"]["tools"].as_array().unwrap().iter().any(|t| t["name"] == name);
    assert!(named("chats_list") && !named("messages_send_text"), "only what was chosen");

    // It is a key like any other: the list has it, and whoever ends it there ends the program.
    let keys = api.call("keys.list", json!({})).await;
    assert_eq!(keys[0]["name"], "Helper");
    let log = api.call("server.audit", json!({ "operation": "keys" })).await;
    assert_eq!(log["entries"][0]["operation"], "keys.create");
    assert_eq!(token(&api, &client, BACK, &code, PROOF).await.1["error"], "invalid_grant", "a code works once");
    api.call("keys.revoke", json!({ "id": keys[0]["id"] })).await;
    assert_eq!(api.ask(own, "GET", "/v1/devices", Value::Null).await.0, 401);
}

#[tokio::test]
async fn nobody_gets_in_on_the_word_of_somebody_else() {
    let mut api = Api::linked().await;
    let refused = async |asked: Value| {
        let (status, said) = api.ask("owner", "POST", "/v1/oauth/look", asked).await;
        assert_eq!((status, &said["error"]["code"]), (400, &json!("NOT_LET_IN")), "{said}");
    };
    let client = registered(&api, "Helper", BACK).await;
    let good = asked(&client, BACK);
    for (field, value) in [
        ("redirect_uri", json!("https://helper.example.net/mcp/callback")),
        ("redirect_uri", json!("https://helper.example/mcp/callback?more=1")),
        ("client_id", json!(client.replacen('.', "x.", 1))),
        ("client_id", json!("somebody")),
        ("client_id", json!("https://127.0.0.1/client.json")),
        ("client_id", json!("")),
        ("response_type", json!("token")),
        ("code_challenge", json!("")),
        ("code_challenge_method", json!("plain")),
        ("resource", json!("https://another.example/mcp")),
    ] {
        let mut wrong = good.clone();
        wrong[field] = value;
        refused(wrong).await;
    }
    refused(json!({})).await;
    for bad in ["javascript:alert(1)", "http://example.com/back", "https://helper.example/#x"] {
        let about = json!({ "redirect_uris": [bad] });
        let answer = api.http.post(format!("{}/oauth/register", api.base)).json(&about).send().await.unwrap();
        assert_eq!(answer.status(), 400);
        assert_eq!(answer.json::<Value>().await.unwrap()["error"], "invalid_redirect_uri");
    }

    // Only somebody who may give out keys lets a program in, and never gives more than the form of a key allows.
    let staff = json!({ "name": "Staff", "permissions": ["read", "send", "manage"] });
    let staff = api.call("keys.create", staff).await["secret"].as_str().unwrap().to_owned();
    let wish = json!({ "asked": good, "key": { "name": "X", "permissions": ["admin"] } });
    for (key, path, expected) in [(&*staff, "look", 403), (&*staff, "allow", 403), ("nobody", "allow", 401)] {
        let body = if path == "look" { good.clone() } else { wish.clone() };
        assert_eq!(api.ask(key, "POST", &format!("/v1/oauth/{path}"), body).await.0, expected, "{key} {path}");
    }
    let empty = json!({ "asked": good, "key": { "name": "X" } });
    assert_eq!(api.ask("owner", "POST", "/v1/oauth/allow", empty).await.0, 400);

    // Whoever caught the code on its way has no use for it, and the key behind it is ended.
    let code = allowed(&api, &good, json!({ "name": "Helper", "permissions": ["read"] })).await;
    let count = async |api: &mut Api| api.call("keys.list", json!({})).await.as_array().unwrap().len();
    assert_eq!(count(&mut api).await, 2);
    assert_eq!(token(&api, &client, BACK, &code, "a guess").await.1["error"], "invalid_grant");
    assert_eq!(count(&mut api).await, 1);
    assert_eq!(token(&api, &client, BACK, &code, PROOF).await.0, 400);
}

#[tokio::test]
async fn a_program_on_the_computer_itself_comes_back_at_any_port() {
    let api = Api::linked().await;
    let client = registered(&api, "", "http://localhost/callback").await;
    let back = "http://localhost:41234/callback";
    let (status, who) = api.ask("owner", "POST", "/v1/oauth/look", asked(&client, back)).await;
    assert_eq!((status, &who["name"], &who["place"]), (200, &json!(""), &Value::Null), "{who}");
    let code = allowed(&api, &asked(&client, back), json!({ "name": "Editor", "permissions": ["read"] })).await;
    let (status, got) = token(&api, &client, back, &code, PROOF).await;
    assert_eq!((status, &got["expires_in"]), (200, &Value::Null), "a key without an end: {got}");
}
