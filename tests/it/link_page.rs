//! The page where somebody links their own number, with nothing but the link they were sent.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use wavepost::engine::fake::Fake;
use wavepost::engine::{LinkEvent, Passkey};

use crate::common::Api;

/// What the page itself sends: no key.
pub async fn talk(api: &Api, what: &str, body: Value) -> (u16, Value) {
    let answer = api.http.post(format!("{}/link/{what}", api.base)).json(&body).send().await.unwrap();
    (answer.status().as_u16(), answer.json().await.unwrap())
}

pub fn code(page: &Value) -> String {
    page["path"].as_str().unwrap().split_once('#').unwrap().1.to_owned()
}

fn scanned() -> LinkEvent {
    LinkEvent::Online { jid: "6281234567890@s.whatsapp.net".into(), name: "Ana".into() }
}

/// A gateway with the device `shop`, whose codes nobody scans until the test does.
async fn waiting() -> Api {
    let whatsapp = Arc::new(Fake::default());
    whatsapp.no_hands.store(true, Ordering::Relaxed);
    let mut api = Api::with(whatsapp, 0).await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    api
}

#[tokio::test]
async fn somebody_links_their_own_number_with_a_link() {
    let mut api = waiting().await;
    let page = api.call("devices.make_link_page", json!({ "name": " Harbour  Bakery ", "tries": 2 })).await;
    let code = code(&page);

    // The link opens this page and nothing else.
    assert_eq!(api.ask(&code, "GET", "/v1/devices", Value::Null).await.0, 401);
    assert_eq!(talk(&api, "now", json!({ "code": "guess" })).await.1["code"], "LINK_ENDED");
    let (status, now) = talk(&api, "now", json!({ "code": code })).await;
    assert_eq!((status, &now["state"], &now["name"]), (200, &json!("ready"), &json!("Harbour Bakery")));
    assert!(!now.to_string().contains("shop"), "{now}");
    assert_eq!(now["shown_as"], "WavePost");

    let (_, begun) = talk(&api, "begin", json!({ "code": code })).await;
    assert_eq!((&begun["now"]["state"], &begun["now"]["tries_left"]), (&json!("codes"), &json!(1)));
    let picture = format!("{}{}", api.base, begun["now"]["picture"].as_str().unwrap());
    assert_eq!(api.http.get(picture).send().await.unwrap().status(), 200);
    // Pressed again, or the page loaded again: the same code, and no try is gone.
    let (_, again) = talk(&api, "begin", json!({ "code": code })).await;
    assert_eq!(again["now"], begun["now"]);

    // The question is open while the phone scans, and is answered at once.
    let (asked, body) = (Instant::now(), json!({ "code": code, "mark": begun["now"]["mark"] }));
    let scan = async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        api.whatsapp.tell("shop", scanned()).await;
    };
    let ((_, now), ()) = tokio::join!(talk(&api, "now", body), scan);
    assert_eq!((&now["state"], &now["picture"]), (&json!("linked"), &Value::Null));
    assert!(asked.elapsed() >= Duration::from_millis(300) && asked.elapsed() < Duration::from_secs(5));

    // Used up, also when the number is unlinked later.
    assert!(api.call("devices.link_page", json!({})).await["linked_at"].is_i64());
    let (status, answer) = api.ask("owner", "POST", "/v1/devices/shop/link-page", json!({})).await;
    assert_eq!((status, &answer["error"]["code"]), (409, &json!("ALREADY_LOGGED_IN")));
    api.call("devices.logout", json!({})).await;
    assert_eq!(talk(&api, "begin", json!({ "code": code })).await.1["now"]["state"], "linked");
    assert_eq!(api.call("devices.get", json!({})).await["jid"], Value::Null);
}

#[tokio::test]
async fn a_link_has_so_many_tries_and_an_end() {
    let mut api = waiting().await;
    let first = code(&api.call("devices.make_link_page", json!({ "tries": 2 })).await);
    // A number that cannot be one costs nothing.
    assert_eq!(talk(&api, "begin", json!({ "code": first, "phone": "0812" })).await.0, 400);
    let (_, typed) = talk(&api, "begin", json!({ "code": first, "phone": "+62 812 3456 7890" })).await;
    assert_eq!((&typed["pair_code"], &typed["now"]["tries_left"]), (&json!("DEMO2345"), &json!(1)));

    api.whatsapp.tell("shop", LinkEvent::QrExpired).await;
    assert_eq!(talk(&api, "now", json!({ "code": first })).await.1["state"], "ready");
    assert_eq!(talk(&api, "begin", json!({ "code": first })).await.1["now"]["tries_left"], 0);
    api.whatsapp.tell("shop", LinkEvent::QrExpired).await;
    let (status, answer) = talk(&api, "begin", json!({ "code": first })).await;
    assert_eq!((status, &answer["code"]), (409, &json!("NO_TRIES_LEFT")));

    // An open page hears that a newer link took its place.
    let mark = talk(&api, "now", json!({ "code": first })).await.1["mark"].clone();
    let body = json!({ "code": first, "mark": mark });
    let http = (api.http.clone(), api.base.clone());
    let open =
        tokio::spawn(async move { http.0.post(format!("{}/link/now", http.1)).json(&body).send().await.unwrap() });
    tokio::time::sleep(Duration::from_millis(200)).await;
    let other = api.call("devices.make_link_page", json!({ "hours": 168 })).await;
    let told = tokio::time::timeout(Duration::from_secs(5), open).await.unwrap().unwrap();
    assert_eq!(told.status(), 404);

    let second = code(&other);
    assert_eq!(talk(&api, "now", json!({ "code": second })).await.0, 200);
    api.call("devices.end_link_page", json!({})).await;
    assert_eq!(talk(&api, "now", json!({ "code": second })).await.0, 404);
    assert_eq!(api.ask("owner", "GET", "/v1/devices/shop/link-page", Value::Null).await.0, 404);
    for wish in
        [json!({ "hours": 0 }), json!({ "hours": 169 }), json!({ "tries": 21 }), json!({ "name": "x".repeat(61) })]
    {
        assert_eq!(api.ask("owner", "POST", "/v1/devices/shop/link-page", wish).await.0, 400);
    }
}

#[tokio::test]
async fn the_page_says_why_no_link_came_of_it() {
    let mut api = waiting().await;
    let first = code(&api.call("devices.make_link_page", json!({})).await);
    talk(&api, "begin", json!({ "code": first })).await;
    api.whatsapp.tell("shop", scanned()).await;
    api.call("devices.logout", json!({})).await;

    // The chats here are those of another number.
    let second = code(&api.call("devices.make_link_page", json!({})).await);
    talk(&api, "begin", json!({ "code": second })).await;
    api.whatsapp
        .tell("shop", LinkEvent::Online { jid: "6289999999999@s.whatsapp.net".into(), name: "Budi".into() })
        .await;
    let (_, now) = talk(&api, "now", json!({ "code": second })).await;
    assert_eq!((&now["problem"], &now["state"] == "linked"), (&json!("other_number"), false), "{now}");
    assert!(!now.to_string().contains("allow_other_number"));

    // What the gateway cannot do costs the visitor no try.
    for _ in 0..100 {
        if talk(&api, "now", json!({ "code": second })).await.1["state"] == "ready" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    api.call("devices.stop", json!({})).await;
    let left = talk(&api, "now", json!({ "code": second })).await.1["tries_left"].clone();
    let (status, answer) = talk(&api, "begin", json!({ "code": second })).await;
    assert_eq!((status, &answer["code"]), (409, &json!("NOT_NOW")), "{answer}");
    assert_eq!(talk(&api, "now", json!({ "code": second })).await.1["tries_left"], left);
}

fn asked() -> LinkEvent {
    let options = json!({ "challenge": "d2lnd2Fn", "rpId": "whatsapp.com", "allowCredentials": [], "timeout": 60000 });
    LinkEvent::Passkey(Passkey::Asked(options.to_string()))
}

fn signed(code: &str) -> Value {
    let proof = json!({ "clientDataJSON": "AAAA", "authenticatorData": "AAAA", "signature": "AAAA" });
    json!({ "code": code, "answer": { "id": "BBBB", "rawId": "BBBB", "type": "public-key", "response": proof } })
}

async fn step(api: &Api, code: &str, status: &str) -> Value {
    for _ in 0..500 {
        let (_, now) = talk(api, "now", json!({ "code": code })).await;
        if now["passkey"]["status"] == status {
            return now;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the passkey step never came to {status}");
}

#[tokio::test]
async fn a_link_goes_through_the_passkey_step_and_a_used_one_does_not() {
    let mut api = waiting().await;
    let code = code(&api.call("devices.make_link_page", json!({ "tries": 1 })).await);
    let (_, begun) = talk(&api, "begin", json!({ "code": code })).await;
    assert_eq!(begun["now"]["passkey"], Value::Null);
    assert_eq!(talk(&api, "passkey", signed(&code)).await.1["code"], "NO_PASSKEY_STEP");

    api.whatsapp.tell("shop", asked()).await;
    let (_, now) = talk(&api, "now", json!({ "code": code, "mark": begun["now"]["mark"] })).await;
    assert_eq!(now["passkey"]["status"], "awaiting_response");
    assert_eq!(now["passkey"]["public_key"]["rpId"], "whatsapp.com");
    // A guess reaches nothing, and the code of a link is no key.
    for (what, body) in [("passkey", signed("guess")), ("passkey/confirm", json!({ "code": "guess" }))] {
        let (status, answer) = talk(&api, what, body).await;
        assert_eq!((status, &answer["code"]), (404, &json!("LINK_ENDED")));
    }
    assert_eq!(api.ask(&code, "GET", "/v1/devices/shop/passkey", Value::Null).await.0, 401);

    assert_eq!(talk(&api, "passkey", signed(&code)).await.0, 200);
    let now = step(&api, &code, "awaiting_confirmation").await;
    assert_eq!((&now["passkey"]["code"], &now["tries_left"]), (&json!("DEMO-2345"), &json!(0)));
    assert_eq!(talk(&api, "passkey/confirm", json!({ "code": code })).await.0, 200);
    for _ in 0..500 {
        if talk(&api, "now", json!({ "code": code })).await.1["state"] == "linked" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(talk(&api, "now", json!({ "code": code })).await.1["state"], "linked");

    // The owner links the same device again. The link from before sees nothing of that.
    api.call("devices.logout", json!({})).await;
    api.ask("owner", "GET", "/v1/devices/shop/qr", Value::Null).await;
    api.whatsapp.tell("shop", asked()).await;
    assert_eq!(api.call("devices.passkey", json!({})).await["status"], "awaiting_response");
    assert_eq!(talk(&api, "now", json!({ "code": code })).await.1["passkey"], Value::Null);
    assert_eq!(talk(&api, "passkey", signed(&code)).await.1["code"], "LINK_ENDED");
    assert_eq!(talk(&api, "passkey/confirm", json!({ "code": code })).await.1["code"], "LINK_ENDED");
}

#[tokio::test]
async fn a_passkey_that_failed_is_told_until_the_next_try_and_a_known_phone_has_no_code() {
    let mut api = waiting().await;
    let code = code(&api.call("devices.make_link_page", json!({})).await);
    talk(&api, "begin", json!({ "code": code })).await;
    api.whatsapp.tell("shop", asked()).await;
    api.whatsapp.tell("shop", LinkEvent::Passkey(Passkey::Compare { code: "DEMO-2345".into(), known: true })).await;
    let now = step(&api, &code, "awaiting_confirmation").await;
    assert_eq!(now["passkey"], json!({ "status": "awaiting_confirmation" }));
    api.whatsapp.tell("shop", LinkEvent::Passkey(Passkey::Failed("expired".into()))).await;
    assert!(step(&api, &code, "none").await["passkey"]["error"].is_string());
    let (_, again) = talk(&api, "begin", json!({ "code": code, "phone": "+62 812 3456 7890" })).await;
    assert_eq!(again["now"]["passkey"], Value::Null, "{again}");
}

#[tokio::test]
async fn only_whatsapp_web_may_ask_from_another_page_and_only_for_the_passkey_step() {
    let api = waiting().await;
    let allowed = async |verb: &str, to: &str, origin: &str| {
        let ask = api.http.request(verb.parse().unwrap(), format!("{}{to}", api.base)).header("origin", origin);
        let ask = ask.header("access-control-request-method", "POST").json(&json!({ "code": "guess" }));
        let answer = ask.send().await.unwrap();
        assert!(!answer.headers().contains_key("access-control-allow-credentials"));
        answer.headers().get("access-control-allow-origin").map(|o| o.to_str().unwrap().to_owned())
    };
    let whatsapp = "https://web.whatsapp.com";
    for to in ["/link/now", "/link/passkey", "/link/passkey/confirm"] {
        for verb in ["OPTIONS", "POST"] {
            assert_eq!(allowed(verb, to, whatsapp).await.as_deref(), Some(whatsapp), "{verb} {to}");
            for other in ["https://example.com", "https://whatsapp.com", "http://web.whatsapp.com"] {
                assert_eq!(allowed(verb, to, other).await, None, "{verb} {to} from {other}");
            }
        }
    }
    for to in ["/link/begin", "/v1/devices", "/v1/devices/shop/passkey", "/v1/session"] {
        assert_eq!(allowed("OPTIONS", to, whatsapp).await, None, "{to}");
    }
}

/// The helper on a page with the address of WhatsApp Web, with a passkey that signs for real.
#[tokio::test]
async fn the_helper_signs_on_whatsapp_web_and_ends_with_a_linked_number() {
    let mut api = waiting().await;
    let page = api.call("devices.make_link_page", json!({ "name": "Harbour Bakery" })).await;
    let code = code(&page);
    talk(&api, "begin", json!({ "code": code })).await;
    api.whatsapp.tell("shop", asked()).await;
    let address = format!("{}{}", api.base, page["path"].as_str().unwrap());
    if !crate::browser::look_at(&api.base, &address, "passkey", "").await {
        return;
    }
    // The page knows it from the gateway a moment before it is written down, on a busy machine some seconds.
    for _ in 0..3000 {
        if api.call("devices.link_page", json!({})).await["linked_at"].is_i64() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("the page has no time at which the number was linked");
}
