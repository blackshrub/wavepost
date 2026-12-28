//! A shop, a form or a monitor calls an address, and somebody gets a message.

use base64::Engine as _;
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::Sha256;

use crate::common::Api;

const JSON: &str = "application/json";
const FORM: &str = "application/x-www-form-urlencoded";

/// What the shop itself sends: no key.
async fn knock(api: &Api, made: &Value, kind: &str, sign: Option<&str>, body: &str) -> (u16, Value) {
    let mut asked = api.http.post(format!("{}{}", api.base, made["path"].as_str().unwrap()));
    if let Some(sign) = sign {
        asked = asked.header("X-Shop-Signature", sign);
    }
    let answer = asked.header("content-type", kind).body(body.to_owned()).send().await.unwrap();
    (answer.status().as_u16(), answer.json().await.unwrap())
}

fn order(id: u32, status: &str) -> String {
    let customer = json!({ "phone": "+62 812-3456-7890", "first_name": "Ana" });
    json!({ "id": id, "status": status, "customer": customer, "items": [{ "name": "Bag" }] }).to_string()
}

fn wish() -> Value {
    let text = "Hi {{customer.first_name}}, your {{items.0.name}} is on its way.";
    json!({ "name": "Orders", "to": "{{customer.phone}}", "content": { "type": "text", "text": text } })
}

#[tokio::test]
async fn an_order_and_a_form_become_messages() {
    let mut api = Api::linked().await;
    let made = api.call("incoming.create", wish()).await;
    let (status, answer) = knock(&api, &made, JSON, None, &order(1, "paid")).await;
    assert_eq!((status, &answer["ok"]), (200, &json!(true)), "{answer}");
    let sent = api.call("messages.get", json!({ "id": answer["message"] })).await;
    assert_eq!(sent["chat"], "6281234567890@s.whatsapp.net");
    assert_eq!(sent["text"], "Hi Ana, your Bag is on its way.");
    assert_eq!(api.call("incoming.get", json!({ "id": made["id"] })).await["last"]["state"], "sent");

    let form = json!({ "to": "{{phone}}", "content": { "type": "text", "text": "Thank you, {{name}}." } });
    let form = api.call("incoming.create", form).await;
    let (status, answer) = knock(&api, &form, FORM, None, "name=Ana+Putri&phone=%2B6281234567891").await;
    assert_eq!(status, 200, "{answer}");
    let sent = api.call("messages.get", json!({ "id": answer["message"] })).await;
    assert_eq!(
        (&sent["chat"], &sent["text"]),
        (&json!("6281234567891@s.whatsapp.net"), &json!("Thank you, Ana Putri."))
    );

    // Whoever fills in the form chooses a person, and never a group.
    let (status, answer) = knock(&api, &form, FORM, None, "name=Ana&phone=120363000000000000%40g.us").await;
    assert_eq!((status, &answer["code"]), (422, &json!("INVALID_JID")));
    let (status, answer) = knock(&api, &form, JSON, None, "name=Ana").await;
    assert_eq!((status, &answer["code"]), (400, &json!("BAD_REQUEST")));
}

#[tokio::test]
async fn an_order_sends_once_and_only_when_it_should() {
    let mut api = Api::linked().await;
    let mut wish = wish();
    wish["once_by"] = json!("{{id}}");
    wish["only_when"] = json!({ "status": "paid" });
    let made = api.call("incoming.create", wish).await;

    let skipped = (200, json!({ "ok": true, "skipped": true }));
    assert_eq!(knock(&api, &made, JSON, None, &order(1, "open")).await, skipped);
    let first = knock(&api, &made, JSON, None, &order(1, "paid")).await;
    assert_eq!(first.0, 200, "{first:?}");
    assert_eq!(knock(&api, &made, JSON, None, &order(1, "paid")).await, first);
    // The same order with something changed in it.
    assert_eq!(knock(&api, &made, JSON, None, &order(1, "paid").replace("Bag", "Hat")).await, skipped);
    let all = api.call("messages.list", json!({ "chat": "6281234567890" })).await;
    assert_eq!(all["messages"].as_array().unwrap().iter().filter(|m| m["from_me"] == true).count(), 1);
    let other = knock(&api, &made, JSON, None, &order(2, "paid")).await;
    assert_ne!(other.1["message"], first.1["message"]);
}

#[tokio::test]
async fn only_signed_calls_pass() {
    let mut api = Api::linked().await;
    let mut wish = wish();
    wish["secret"] = json!("hush-hush");
    let path = "/v1/devices/shop/incoming";
    let (status, _) = api.ask("owner", "POST", path, wish.clone()).await;
    assert_eq!(status, 400, "a secret needs its header");
    wish["signature_header"] = json!("X-Shop-Signature");
    let made = api.call("incoming.create", wish).await;
    // A change of something else keeps the secret.
    api.call("incoming.update", json!({ "id": made["id"], "name": "Paid orders" })).await;

    let body = order(1, "paid");
    let sign = |secret: &[u8]| {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret).unwrap();
        mac.update(body.as_bytes());
        mac.finalize().into_bytes()
    };
    let (right, wrong) = (sign(b"hush-hush"), sign(b"guess"));
    for bad in [None, Some(hex::encode(wrong)), Some("sha256=".into()), Some("?".into())] {
        let (status, answer) = knock(&api, &made, JSON, bad.as_deref(), &body).await;
        assert_eq!((status, &answer["code"]), (401, &json!("UNAUTHORIZED")), "{bad:?}");
    }
    assert_eq!(api.call("incoming.get", json!({ "id": made["id"] })).await["last"]["error"], "UNAUTHORIZED");
    let base64 = base64::engine::general_purpose::STANDARD.encode(right);
    for good in [base64, format!("sha256={}", hex::encode(right))] {
        assert_eq!(knock(&api, &made, JSON, Some(&good), &body).await.0, 200, "{good}");
    }
    // The first call of WooCommerce has no signature and sends nothing.
    assert_eq!(knock(&api, &made, FORM, None, "webhook_id=7").await.1["skipped"], true);

    let code = made["path"].as_str().unwrap().strip_prefix("/in/").unwrap().to_owned();
    let list = api.call("incoming.list", json!({})).await;
    let one = api.call("incoming.get", json!({ "id": made["id"] })).await;
    assert_eq!((&one["has_secret"], &one["name"]), (&json!(true), &json!("Paid orders")));
    for answer in [&made, &list, &one] {
        assert!(!answer.to_string().contains("hush-hush"), "{answer}");
    }
    assert!(!list.to_string().contains(&code) && !one.to_string().contains(&code));
}

#[tokio::test]
async fn a_wrong_address_or_a_missing_place_is_told() {
    let mut api = Api::linked().await;
    let made = api.call("incoming.create", wish()).await;
    let (status, _) = knock(&api, &json!({ "path": "/in/guess" }), JSON, None, &order(1, "paid")).await;
    assert_eq!(status, 404);

    let body = json!({ "customer": { "phone": "6281234567890", "first_name": null } }).to_string();
    let (status, answer) = knock(&api, &made, JSON, None, &body).await;
    let text = answer["message"].as_str().unwrap();
    assert!(status == 422 && text.contains("customer.first_name") && text.contains("items.0.name"), "{answer}");
    let last = api.call("incoming.get", json!({ "id": made["id"] })).await["last"].clone();
    assert!(last["state"] == "failed" && !last.to_string().contains("6281234567890"), "{last}");

    api.call("incoming.delete", json!({ "id": made["id"] })).await;
    assert_eq!(knock(&api, &made, JSON, None, &order(1, "paid")).await.0, 404);
}

#[tokio::test]
async fn the_newest_ten_calls_say_what_came() {
    let mut api = Api::linked().await;
    let made = api.call("incoming.create", wish()).await;
    for id in 1..=10 {
        assert_eq!(knock(&api, &made, JSON, None, &order(id, "paid")).await.0, 200);
    }
    let body = json!({ "id": 11, "phone": "6281234567890", "note": "x".repeat(200) }).to_string();
    assert_eq!(knock(&api, &made, JSON, None, &body).await.0, 422);

    let calls = api.call("incoming.get", json!({ "id": made["id"] })).await["calls"].clone();
    let ids: Vec<&str> = calls.as_array().unwrap().iter().map(|c| c["fields"]["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["11", "10", "9", "8", "7", "6", "5", "4", "3", "2"]);
    let (failed, sent) = (&calls[0], &calls[1]);
    assert_eq!((&failed["state"], &failed["fields"]["phone"]), (&json!("failed"), &json!("6281234567890")));
    let missing: Vec<&str> = failed["missing"].as_array().unwrap().iter().map(|m| m.as_str().unwrap()).collect();
    for name in ["customer.phone", "customer.first_name", "items.0.name"] {
        assert!(missing.contains(&name), "{failed}");
    }
    assert_eq!(failed["fields"]["note"].as_str().unwrap().chars().count(), 80);
    assert_eq!((&sent["state"], &sent["fields"]["customer.first_name"]), (&json!("sent"), &json!("Ana")));
    // The list stays short.
    assert!(api.call("incoming.list", json!({})).await[0].get("calls").is_none());
}

#[tokio::test]
async fn a_test_sends_each_time_and_needs_no_signature() {
    let mut api = Api::linked().await;
    let mut wish = wish();
    wish["once_by"] = json!("{{id}}");
    wish["secret"] = json!("hush-hush");
    wish["signature_header"] = json!("X-Shop-Signature");
    let made = api.call("incoming.create", wish).await;
    let fields: Value = serde_json::from_str(&order(7, "paid")).unwrap();
    let trial = json!({ "id": made["id"], "fields": fields });
    let (one, two) = (api.call("incoming.test", trial.clone()).await, api.call("incoming.test", trial).await);
    assert!(one["message"].is_string() && one["message"] != two["message"], "{one} {two}");
    let sent = api.call("messages.get", json!({ "id": one["message"] })).await;
    assert_eq!(sent["text"], "Hi Ana, your Bag is on its way.");

    // A call without the signature is kept without what it brought.
    assert_eq!(knock(&api, &made, JSON, None, &order(8, "paid")).await.0, 401);
    let now = api.call("incoming.get", json!({ "id": made["id"] })).await;
    let calls = now["calls"].as_array().unwrap();
    assert_eq!((calls.len(), &calls[0]["fields"], &calls[1]["test"]), (3, &json!({}), &json!(true)), "{now}");
}

#[tokio::test]
async fn a_new_address_ends_the_old_one() {
    let mut api = Api::linked().await;
    let made = api.call("incoming.create", wish()).await;
    let new = api.call("incoming.renew", json!({ "id": made["id"] })).await;
    assert_eq!(new["id"], made["id"]);
    assert_eq!(knock(&api, &made, JSON, None, &order(1, "paid")).await.0, 404);
    assert_eq!(knock(&api, &new, JSON, None, &order(1, "paid")).await.0, 200);
}

#[tokio::test]
async fn a_refused_number_names_its_field() {
    let api = Api::linked().await;
    let mut wish = wish();
    wish["to"] = json!("0812 3456 7890");
    let (status, answer) = api.ask("owner", "POST", "/v1/devices/shop/incoming", wish).await;
    assert!(status == 400 && answer["error"]["message"].as_str().unwrap().starts_with("to: "), "{answer}");
}

/// The hook of Supabase that sends a login code, word for word as its page describes it.
#[tokio::test]
async fn supabase_sends_its_login_codes_here() {
    let mut api = Api::linked().await;
    let wish = json!({
        "name": "Supabase", "to": "{{user.phone}}", "important": true, "secret": "v1,whsec_c2VjcmV0IG9mIHRoZSBob29r",
        "content": { "type": "text", "text": "{{sms.otp}} is your code." },
    });
    let made = api.call("incoming.create", wish).await;
    let body = json!({ "user": { "id": "u1", "phone": "6281234567890" }, "sms": { "otp": "561166" } }).to_string();
    let at = wavepost::core::now();
    let ask = async |body: &str| {
        let mut mac = Hmac::<Sha256>::new_from_slice(b"secret of the hook").unwrap();
        mac.update(
            format!(
                "msg_1.{at}.{}",
                json!({ "user": { "id": "u1", "phone": "6281234567890" }, "sms": { "otp": "561166" } })
            )
            .as_bytes(),
        );
        let sign = base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes());
        let asked = api.http.post(format!("{}{}", api.base, made["path"].as_str().unwrap()));
        let asked = asked.header("webhook-id", "msg_1").header("webhook-timestamp", at.to_string());
        let asked = asked.header("webhook-signature", format!("v1,{sign}")).header("content-type", JSON);
        let answer = asked.body(body.to_owned()).send().await.unwrap();
        (answer.status().as_u16(), answer.json::<Value>().await.unwrap())
    };
    let (status, answer) = ask(&body).await;
    let (changed, _) = ask(&body.replace("561166", "000000")).await;
    assert_eq!((status, changed), (200, 401), "{answer}");
    let sent = api.call("messages.get", json!({ "id": answer["message"] })).await;
    assert_eq!(
        (&sent["chat"], &sent["text"]),
        (&json!("6281234567890@s.whatsapp.net"), &json!("561166 is your code."))
    );
}
