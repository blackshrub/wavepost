//! Login codes that WavePost makes and checks.

use serde_json::json;
use wavepost::engine::{Known, LinkEvent};

use crate::automation::until;
use crate::common::Api;

const TO: &str = "6281234567890";

#[tokio::test]
async fn a_login_code_works_once_and_nobody_can_guess_for_long() {
    let mut api = Api::linked().await;
    let made = api.call("codes.send", json!({ "to": TO, "app": "Bakery" })).await;
    let text = api.call("messages.get", json!({ "id": made["message_id"] })).await["text"].as_str().unwrap().to_owned();
    let code = text.split(' ').next().unwrap().to_owned();
    assert!(code.len() == 6 && text.contains("your code for Bakery"), "{text}");

    let check = |code: &str| json!({ "to": TO, "code": code });
    let wrong = if code == "000000" { "000001" } else { "000000" };
    let no = api.call("codes.check", check(wrong)).await;
    assert_eq!((&no["ok"], &no["reason"], &no["tries_left"]), (&json!(false), &json!("wrong"), &json!(4)));
    let spaced = format!("{} {}", &code[..3], &code[3..]);
    assert_eq!(api.call("codes.check", check(&spaced)).await["ok"], true, "people type a space in the middle");
    assert_eq!(api.call("codes.check", check(&code)).await["reason"], "no_code", "it works once");

    // Nobody can fill the phone of somebody else with codes.
    let path = "/v1/devices/shop/codes";
    let (status, answer) = api.ask("owner", "POST", path, json!({ "to": TO })).await;
    assert_eq!((status, &answer["error"]["code"]), (429, &json!("CODE_TOO_SOON")), "{answer}");

    let other = "6281234567891";
    let made = api.call("codes.send", json!({ "to": other, "text": "Kode: {{code}}", "digits": 4 })).await;
    let text = api.call("messages.get", json!({ "id": made["message_id"] })).await["text"].as_str().unwrap().to_owned();
    let code = text.trim_start_matches("Kode: ").to_owned();
    let wrong = if code == "0000" { "0001" } else { "0000" };
    for _ in 0..5 {
        api.call("codes.check", json!({ "to": other, "code": wrong })).await;
    }
    let late = api.call("codes.check", json!({ "to": other, "code": code })).await;
    assert_eq!(
        (&late["ok"], &late["reason"]),
        (&json!(false), &json!("too_many_tries")),
        "the right one comes too late"
    );
}

pub async fn every_operation(api: &mut Api) {
    let made = api.call("codes.send", json!({ "to": "6281234567893" })).await;
    assert!(made["message_id"].is_string(), "{made}");
    let no = api.call("codes.check", json!({ "to": "6281234567893", "code": "1" })).await;
    assert_eq!(no["ok"], false);
}

#[tokio::test]
async fn a_login_code_for_a_hidden_id_is_right_for_the_number_too() {
    let (jid, hidden) = (format!("{TO}@s.whatsapp.net"), "99887766554433@lid");
    // The number comes out only after the code went, and maybe before WhatsApp answered for the message.
    for no_answer in [false, true] {
        let mut api = Api::linked().await;
        api.whatsapp.lose_answers.store(no_answer, std::sync::atomic::Ordering::Relaxed);
        let made = api.call("codes.send", json!({ "to": hidden, "text": "{{code}}" })).await;
        let about = json!({ "id": made["message_id"] });
        let code = api.call("messages.get", about.clone()).await["text"].clone();
        let known = Known { id: jid.clone(), lid: Some(hidden.into()), ..Known::default() };
        api.whatsapp.tell("shop", LinkEvent::People(vec![known])).await;
        let checked = api.call("codes.check", json!({ "to": TO, "code": code })).await;
        assert_eq!(checked["ok"], true, "no answer: {no_answer}, {checked}");
        assert_eq!(api.call("messages.get", about).await["chat"], jid, "no answer: {no_answer}");
        let path = "/v1/devices/shop/codes";
        let (status, _) = api.ask("owner", "POST", path, json!({ "to": hidden })).await;
        assert_eq!(status, 429, "two names are no way around the pause between codes");
    }
}

#[tokio::test]
async fn a_program_of_yours_carries_a_login_code_too() {
    let (program, url) = crate::relay::program().await;
    let mut api = Api::start().await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    let wish = json!({ "url": url, "number": "628111111111", "secret": crate::relay::SECRET, "gateway": api.base });
    api.call("relay.connect", wish).await;
    until("the program is ready", async || api.core.is_online("shop")).await;
    api.call("codes.send", json!({ "to": TO, "text": "{{code}}" })).await;
    until("the program has the code", async || !program.got("message").is_empty()).await;
    let code = program.got("message")[0]["content"]["text"].clone();
    assert_eq!(api.call("codes.check", json!({ "to": TO, "code": code })).await["ok"], true);
}
