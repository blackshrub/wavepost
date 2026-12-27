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
