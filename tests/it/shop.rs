//! The catalog of the own number.
use serde_json::{Value, json};

use super::common::Api;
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
