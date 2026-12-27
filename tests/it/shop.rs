//! The catalog of the own number.
use serde_json::{Value, json};

use wavepost::content::Content;
use wavepost::ops::whatsapp::Action;

use super::common::Api;
use super::content::received;
use super::ops::PNG;

#[tokio::test]
async fn a_shop_keeps_its_catalog_through_the_api() {
    every_operation(&mut Api::linked().await).await;
}

pub async fn every_operation(api: &mut Api) {
    let me = api.call("devices.get", json!({})).await["jid"].clone();
    let picture = json!([{ "base64": PNG }]);

    let mug = json!({ "name": "Blue mug", "pictures": picture, "price": 12.5, "currency": "USD", "code": "M-1" });
    let mug = api.call("business.add_product", mug).await;
    assert_eq!((&mug["price"]["amount_1000"], &mug["review"]), (&json!(12_500), &json!("pending")));
    // A price on request.
    let cake = api.call("business.add_product", json!({ "name": "Wedding cake", "pictures": picture })).await;
    assert_eq!(cake["price"], Value::Null);
    let mug = api.call("business.change_product", json!({ "product": mug["id"], "hidden": true })).await;
    assert_eq!((&mug["hidden"], &mug["name"]), (&json!(true), &json!("Blue mug")));

    let both = json!({ "name": "Kitchen", "products": [mug["id"], cake["id"]] });
    let kitchen = api.call("business.add_collection", both).await["id"].clone();
    api.call("business.change_collection", json!({ "collection": kitchen, "name": "Party", "remove": [mug["id"]] }))
        .await;
    let shown = api.call("business.collections", json!({ "business": me })).await;
    let party = &shown["collections"][0];
    assert_eq!((&party["name"], &party["products"]), (&json!("Party"), &json!([cake])));

    let few = api.call("business.collections", json!({ "business": me, "products_limit": 1 })).await;
    assert_eq!(few["collections"][0]["more"], true);

    let order = Content::Order {
        order: "77".into(),
        token: "AR5==".into(),
        title: None,
        text: Some("Please before noon".into()),
        items: Some(1),
        total_1000: Some(12_500),
        currency: Some("USD".into()),
        seller: None,
    };
    api.whatsapp.deliver("shop", received("ORDER", order, None)).await.unwrap();
    let ordered = api.call("messages.order", json!({ "id": "ORDER" })).await;
    assert_eq!((&ordered["lines"][0]["name"], &ordered["total"]["amount_1000"]), (&json!("Mug"), &json!(12_500)));
    let asked = api.whatsapp.asked.lock().iter().rev().find_map(|a| match a {
        Action::BusinessOrder(o) => Some((o.business.0.clone(), o.order.clone(), o.token.clone())),
        _ => None,
    });
    assert_eq!(asked.unwrap(), (me.as_str().unwrap().to_owned(), "77".into(), "AR5==".into()));

    api.call("business.delete_product", json!({ "product": mug["id"] })).await;
    let left = api.call("business.products", json!({ "business": me })).await;
    let names: Vec<_> = left["products"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Mug", "Wedding cake"]);
    let path = format!("/v1/devices/shop/business/products/{}", mug["id"].as_str().unwrap());
    let (status, answer) = api.ask("owner", "DELETE", &path, Value::Null).await;
    assert_eq!((status, &answer["error"]["code"]), (404, &json!("WA_NOT_FOUND")), "{answer}");
    api.call("business.delete_collection", json!({ "collection": kitchen })).await;

    api.call("business.change", json!({ "cart": false })).await;
    assert_eq!(api.whatsapp.world.lock().cart, Some(false));
}
