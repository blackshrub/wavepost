//! The catalog of this number and those of other shops, in the requests that WhatsApp Web makes.

use std::sync::Arc;

use serde_json::{Value, json};
use whatsapp_rust::Client;
use whatsapp_rust::features::{Business, BusinessError, Product, read_product};

use super::SendFailure;
use super::actions::{Answer, answer, bytes, failed, product};
use super::channel::upload_open;
use crate::core::ApiError;
use crate::ops::DONE;
use crate::ops::types::{CollectionState, Media};
use crate::ops::whatsapp::{
    BusinessAddCollection, BusinessAddProduct, BusinessChangeCollection, BusinessChangeProduct,
};

// The numbers under which WhatsApp's server keeps each request.
const NEW_CATALOG: &str = "29232780583035464";
const ONE_PRODUCT: &str = "24529100180014015";
const ADD: &str = "24249359867999500";
const EDIT: &str = "9889773371084956";
const HIDE: &str = "9665162096898581";
const DELETE: &str = "9376108569185474";
const NEW_COLLECTION: &str = "29361942130088470";
const EDIT_COLLECTION: &str = "24486970300891371";
const DELETE_COLLECTION: &str = "29970196299234260";
const COMMERCE: &str = "9797519763673469";

/// The name under which WhatsApp Web asks for the catalog of somebody else. It is the same in every browser and says
/// which app asks, not who. Without it WhatsApp shows only the catalog of this number.
const VISITOR: &str = "WA|787118555984857|7bb1544a3599aa180ac9a3f7688ba243";

/// WhatsApp's code for a product, a collection or a catalog that is not there.
const MISSING: i64 = 2_498_052;
/// The side of the pictures in an answer. We give the address of the full picture.
const SIDE: u32 = 100;

pub(super) fn refused(code: Option<i64>, message: Option<&str>) -> ApiError {
    let why = message.map(|m| format!(" ({m})")).unwrap_or_default();
    match code {
        Some(MISSING) => ApiError::new(
            404,
            "WA_NOT_FOUND",
            format!("WhatsApp does not know this product, collection or catalog{why}."),
        ),
        Some(2_498_048) => ApiError::new(
            403,
            "WA_FORBIDDEN",
            format!("WhatsApp offers no catalogs in the country of this number{why}."),
        ),
        Some(3_095_069) => {
            ApiError::new(409, "WA_CONFLICT", format!("code: another product of the catalog has it already{why}."))
        }
        Some(code @ 2_498_049..=2_498_056) => {
            ApiError::new(400, "WA_REFUSED", format!("WhatsApp does not take these values, code {code}{why}."))
        }
        code => {
            let code = code.map(|c| format!(" with code {c}")).unwrap_or_default();
            ApiError::new(502, "WA_REFUSED", format!("WhatsApp refused this for the catalog{code}{why}."))
        }
    }
}

fn invalid(text: &str) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

fn unclear() -> ApiError {
    ApiError::new(502, "WA_REFUSED", "WhatsApp did not say whether the catalog changed. Read it before you try again.")
}

/// Reads the catalog of any business.
pub(super) fn any_shop(client: &Client) -> Business<'_> {
    client.business().with_catalog_visitor_token(VISITOR)
}

fn me(client: &Client) -> Result<String, ApiError> {
    let me = client.pn().ok_or_else(super::actions::offline)?;
    Ok(me.to_non_ad().to_string())
}

async fn ask(client: &Client, request: &'static str, input: Value) -> Result<Value, BusinessError> {
    client.business().own_catalog(request, json!({ "input": input })).await
}

/// What WhatsApp is told about a product. It takes the whole product each time, so a change starts from the present one.
fn info(now: Option<(&Product, &Value)>, a: &BusinessChangeProduct, new: Vec<String>) -> Result<Value, ApiError> {
    let (old, raw) = now.unzip();
    let text = |new: &Option<String>, old: Option<&String>| new.as_ref().or(old).filter(|t| !t.is_empty()).cloned();
    let amount = |new: Option<f64>, old: Option<i64>| match new {
        Some(p) if !p.is_finite() || p < 0.0 => Err(invalid("price: a number of 0 or more.")),
        Some(p) => Ok(Some((p * 1000.0).round() as i64).filter(|p| *p > 0)),
        None => Ok(old),
    };
    let name = text(&a.name, old.and_then(|o| o.name.as_ref())).ok_or_else(|| invalid("name: a product needs one."))?;
    let pictures = match (new.is_empty(), old) {
        (true, Some(old)) => old.images.iter().filter_map(|i| i.original_image_url.clone()).collect(),
        _ => new,
    };
    if pictures.is_empty() || pictures.len() > 10 {
        return Err(invalid("pictures: WhatsApp takes 1 to 10 for a product."));
    }
    let links = |urls: Vec<String>| urls.into_iter().map(|url| json!({ "url": url })).collect::<Vec<_>>();
    let hidden = a.hidden.or(old.and_then(|o| o.is_hidden)).unwrap_or(false);
    let mut info = json!({ "name": name, "media": { "image": links(pictures) }, "is_hidden": hidden });
    let films: Vec<_> = old.iter().flat_map(|o| &o.videos).filter_map(|v| v.original_video_url.clone()).collect();
    if !films.is_empty() {
        info["media"]["video"] = json!(links(films));
    }
    let rest = [
        ("description", text(&a.description, old.and_then(|o| o.description.as_ref()))),
        ("url", text(&a.url, old.and_then(|o| o.url.as_ref()))),
        ("retailer_id", text(&a.code, old.and_then(|o| o.retailer_id.as_ref()))),
    ];
    for (name, value) in rest {
        if let Some(value) = value {
            info[name] = json!(value);
        }
    }
    let price = amount(a.price, old.and_then(|o| o.price.as_ref()).map(|p| p.amount_1000))?;
    let sale = amount(a.sale_price, old.and_then(|o| o.sale_price.as_ref()).map(|s| s.price.amount_1000))?;
    if let Some(price) = price {
        let currency = text(&a.currency, old.and_then(|o| o.price.as_ref()).and_then(|p| p.currency.as_ref()));
        let currency = currency.filter(|c| c.len() == 3 && c.bytes().all(|b| b.is_ascii_alphabetic()));
        let currency = currency.ok_or_else(|| invalid("currency: three letters, such as IDR, next to a price."))?;
        info["currency"] = json!(currency.to_uppercase());
        info["price"] = json!(price.to_string());
        if let Some(sale) = sale {
            if sale >= price {
                return Err(invalid("sale_price: lower than the price."));
            }
            info["sale_price"] = json!(sale.to_string());
        }
    } else if a.sale_price.is_some_and(|p| p > 0.0) {
        return Err(invalid("sale_price: only next to a price."));
    }
    // Where it comes from and who brings it in. Some countries demand it, and leaving it out would delete it.
    if let Some(origin) = raw.map(|r| &r["compliance_info"]).filter(|o| o.is_object()) {
        info["compliance_info"] = filled(origin);
    }
    if let Some(kind) = raw.and_then(|r| r["compliance_category"].as_str()) {
        info["compliance_category"] = json!(kind);
    }
    Ok(info)
}

/// The same without the fields that are empty.
fn filled(value: &Value) -> Value {
    match value.as_object() {
        Some(fields) => fields.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.clone(), filled(v))).collect(),
        None => value.clone(),
    }
}

async fn uploaded(client: &Client, pictures: &[Media]) -> Result<Vec<String>, ApiError> {
    if pictures.len() > 10 {
        return Err(invalid("pictures: WhatsApp takes 1 to 10 for a product."));
    }
    let mut links = Vec::new();
    for picture in pictures {
        let place = upload_open(client, crate::convert::as_jpeg(bytes(picture).await?).await?, "product/image").await;
        let place = place.map_err(|e| {
            ApiError::new(
                502,
                "WA_REFUSED",
                match e {
                    SendFailure::Retry(why) | SendFailure::Permanent { reason: why, .. } => {
                        format!("The picture did not go up: {why}")
                    }
                },
            )
        })?;
        links.push(format!("https://mmg.whatsapp.net{}", place.direct_path));
    }
    Ok(links)
}

fn read(answer: &Value, under: &str) -> Answer {
    let found = Some(&answer[under]["product"]).filter(|p| p.is_object()).ok_or_else(unclear)?;
    self::answer(product(&read_product(found).map_err(failed)?))
}

pub(super) async fn add(client: &Arc<Client>, a: BusinessAddProduct) -> Answer {
    let me = me(client)?;
    let mut wish = BusinessChangeProduct {
        product: String::new(),
        name: Some(a.name),
        pictures: None,
        description: a.description,
        url: a.url,
        code: a.code,
        price: a.price,
        sale_price: a.sale_price,
        currency: a.currency,
        hidden: a.hidden,
    };
    // A wrong price is told before the pictures go up.
    info(None, &wish, a.pictures.iter().map(|_| String::new()).collect())?;
    let info = info(None, &wish, uploaded(client, &a.pictures).await?)?;
    wish.pictures = Some(a.pictures);
    let input = json!({ "product": { "biz_jid": me, "width": SIDE, "height": SIDE, "product_info": info } });
    let mut told = ask(client, ADD, input.clone()).await;
    if matches!(told, Err(BusinessError::CatalogGraphQl { code: Some(MISSING), .. })) {
        let catalog = json!({ "product_catalog": { "biz_jid": me }, "platform": "WEB" });
        ask(client, NEW_CATALOG, catalog).await.map_err(failed)?;
        told = ask(client, ADD, input).await;
    }
    read(&told.map_err(failed)?, "xfb_whatsapp_catalog_add_product")
}

pub(super) async fn change(client: &Arc<Client>, a: BusinessChangeProduct) -> Answer {
    let me = me(client)?;
    let side = SIDE.to_string();
    let wish = json!({ "product": {
        "jid": me, "product_id": a.product, "width": side, "height": side, "fetch_compliance_info": "true",
        "variant_info_fields": null, "variant_thumbnail_height": null, "variant_thumbnail_width": null,
    } });
    let now = client.business().own_catalog(ONE_PRODUCT, json!({ "request": wish })).await.map_err(failed)?;
    let raw = &now["xfb_whatsapp_catalog_product"]["product_catalog"]["product"];
    if !raw.is_object() {
        return Err(refused(Some(MISSING), None));
    }
    let old = read_product(raw).map_err(failed)?;
    if let (Some(hidden), true) = (a.hidden, only_hides(&a)) {
        let input = json!({ "jid": me, "products": [{ "product_id": a.product, "is_hidden": hidden }] });
        let told = ask(client, HIDE, input).await.map_err(failed)?;
        done(&told["xfb_whatsapp_catalog_product_visibility_update"])?;
        let mut shown = product(&old);
        shown.hidden = hidden;
        return answer(shown);
    }
    let new = a.pictures.as_deref().unwrap_or_default();
    let none = if new.is_empty() { vec![] } else { vec![String::new()] };
    info(Some((&old, raw)), &a, none)?;
    let info = info(Some((&old, raw)), &a, uploaded(client, new).await?)?;
    let input = json!({ "product": {
        "biz_jid": me, "product_id": a.product, "width": SIDE, "height": SIDE, "product_info": info,
    } });
    read(&ask(client, EDIT, input).await.map_err(failed)?, "xfb_whatsapp_catalog_edit_product")
}

fn only_hides(a: &BusinessChangeProduct) -> bool {
    let texts = [&a.name, &a.description, &a.url, &a.code, &a.currency];
    texts.iter().all(|t| t.is_none()) && a.pictures.is_none() && a.price.is_none() && a.sale_price.is_none()
}

fn done(told: &Value) -> Result<(), ApiError> {
    if told["success"] == true { Ok(()) } else { Err(unclear()) }
}

pub(super) async fn delete(client: &Arc<Client>, id: String) -> Answer {
    let input = json!({ "biz_jid": me(client)?, "product_ids": [id] });
    let told = ask(client, DELETE, input).await.map_err(failed)?;
    match told["xfb_whatsapp_catalog_delete_product"]["deleted_count"].as_i64() {
        None => Err(unclear()),
        Some(0) => Err(refused(Some(MISSING), None)),
        Some(_) => answer(DONE),
    }
}

/// WhatsApp Web sends a number for the visit to the catalog with each change of a collection.
fn visit() -> String {
    (uuid::Uuid::new_v4().as_u128() as u32 >> 1).to_string()
}

fn state(told: &Value) -> Answer {
    let one = &told["collection"];
    let id = one["id"].as_str().ok_or_else(unclear)?.to_owned();
    answer(CollectionState { id, review: one["status_info"]["status"].as_str().map(str::to_lowercase) })
}

fn named(name: &str) -> Result<(), ApiError> {
    match name.chars().count() {
        1..=30 => Ok(()),
        _ => Err(invalid("name: 1 to 30 characters.")),
    }
}

pub(super) async fn add_collection(client: &Arc<Client>, a: BusinessAddCollection) -> Answer {
    named(&a.name)?;
    let one = json!({
        "name": a.name, "product_ids": a.products, "biz_jid": me(client)?, "catalog_session_id": visit(),
    });
    let told = ask(client, NEW_COLLECTION, json!({ "collection": one })).await.map_err(failed)?;
    state(&told["xfb_whatsapp_catalog_create_collection"])
}

/// Only what changes, since WhatsApp takes an empty list for a mistake.
fn collection_input(me: &str, a: &BusinessChangeCollection, visit: &str) -> Result<Value, ApiError> {
    let mut one = json!({ "id": a.collection, "biz_jid": me, "catalog_session_id": visit });
    if let Some(name) = &a.name {
        named(name)?;
        one["name"] = json!(name);
    }
    for (what, ids) in [("add", &a.add), ("remove", &a.remove)] {
        if !ids.is_empty() {
            one[what] = json!({ "ids": ids });
        }
    }
    if a.name.is_none() && a.add.is_empty() && a.remove.is_empty() {
        return Err(invalid("Send name, add or remove."));
    }
    Ok(json!({ "collection": one }))
}

pub(super) async fn change_collection(client: &Arc<Client>, a: BusinessChangeCollection) -> Answer {
    let input = collection_input(&me(client)?, &a, &visit())?;
    let told = ask(client, EDIT_COLLECTION, input).await.map_err(failed)?;
    state(&told["xfb_whatsapp_catalog_update_collection"])
}

pub(super) async fn delete_collection(client: &Arc<Client>, id: String) -> Answer {
    let all = json!({ "collection_ids": [id], "biz_jid": me(client)?, "catalog_session_id": visit() });
    let told = ask(client, DELETE_COLLECTION, json!({ "collections": all })).await.map_err(failed)?;
    done(&told["xfb_whatsapp_catalog_delete_collections"])?;
    answer(DONE)
}

pub(super) async fn cart(client: &Arc<Client>, on: bool) -> Result<(), ApiError> {
    let input = json!({ "biz_jid": me(client)?, "cart_enabled": on });
    let told = ask(client, COMMERCE, input).await.map_err(failed)?;
    match told["xfb_whatsapp_smb_commerce_settings"]["cart_enabled"].as_bool() {
        Some(now) if now == on => Ok(()),
        _ => Err(unclear()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wish(fields: Value) -> BusinessChangeProduct {
        let mut all = json!({ "product": "7" });
        all.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
        serde_json::from_value(all).unwrap()
    }

    #[test]
    fn a_product_goes_out_the_way_whatsapp_web_sends_it() {
        let link = || vec!["https://mmg.whatsapp.net/a".to_owned()];
        // Without a price there is no currency either, and nothing is sent as empty.
        let plain = info(None, &wish(json!({ "name": "Mug", "description": "" })), link()).unwrap();
        let media = json!({ "image": [{ "url": "https://mmg.whatsapp.net/a" }] });
        assert_eq!(plain, json!({ "name": "Mug", "media": media, "is_hidden": false }));

        let full = json!({
            "name": "Mug", "code": "M-1", "price": 12.5, "sale_price": 9.99, "currency": "usd", "url": "https://a.example/mug",
        });
        let full = info(None, &wish(full), link()).unwrap();
        assert_eq!((&full["price"], &full["sale_price"]), (&json!("12500"), &json!("9990")));
        assert_eq!((&full["currency"], &full["retailer_id"]), (&json!("USD"), &json!("M-1")));

        for (fields, about) in [
            (json!({ "name": "Mug", "price": 5 }), "currency"),
            (json!({ "name": "Mug", "price": 5, "currency": "USD", "sale_price": 5 }), "sale_price"),
            (json!({ "name": "Mug", "sale_price": 5 }), "sale_price"),
            (json!({ "name": "Mug", "price": -1, "currency": "USD" }), "price"),
            (json!({ "name": "" }), "name"),
        ] {
            let error = info(None, &wish(fields), link()).unwrap_err();
            assert!(error.message.starts_with(about), "{}", error.message);
        }
        assert!(info(None, &wish(json!({ "name": "Mug" })), vec![]).unwrap_err().message.starts_with("pictures"));
    }

    #[test]
    fn a_changed_product_keeps_the_rest() {
        let raw = json!({
            "id": "7", "name": "Mug", "description": "Blue", "price": "12500", "currency": "USD", "retailer_id": "M-1",
            "is_hidden": "IS_HIDDEN_TRUE",
            "media": { "images": [{ "id": "1", "original_image_url": "https://a.example/1", "request_image_url": "https://a.example/s" }] },
            "compliance_info": { "country_code_origin": "ID", "importer_name": null, "importer_address": null },
        });
        let old = read_product(&raw).unwrap();
        let sent = |fields| info(Some((&old, &raw)), &wish(fields), vec![]).unwrap();
        let named = sent(json!({ "name": "Cup" }));
        assert_eq!(
            (&named["name"], &named["description"], &named["price"]),
            (&json!("Cup"), &json!("Blue"), &json!("12500"))
        );
        assert_eq!(named["media"]["image"], json!([{ "url": "https://a.example/1" }]));
        assert_eq!(named["compliance_info"], json!({ "country_code_origin": "ID" }));
        assert_eq!(named["is_hidden"], json!(old.is_hidden.unwrap_or(false)));
        let less = sent(json!({ "price": 0, "description": "", "code": "" }));
        for gone in ["price", "currency", "description", "retailer_id"] {
            assert!(less.get(gone).is_none(), "{gone}");
        }
        assert!(
            only_hides(&wish(json!({ "hidden": true }))) && !only_hides(&wish(json!({ "hidden": true, "price": 1 })))
        );
    }

    #[test]
    fn a_collection_sends_only_what_changes_and_a_refusal_says_why() {
        let wish = |fields: Value| {
            let mut all = json!({ "collection": "3" });
            all.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
            collection_input("1@s.whatsapp.net", &serde_json::from_value(all).unwrap(), "5")
        };
        let same =
            json!({ "id": "3", "biz_jid": "1@s.whatsapp.net", "catalog_session_id": "5", "add": { "ids": ["7"] } });
        assert_eq!(wish(json!({ "add": ["7"] })).unwrap(), json!({ "collection": same }));
        assert!(wish(json!({})).is_err() && wish(json!({ "name": "x".repeat(31) })).is_err());

        let told = |code: Option<i64>, message: &str| {
            let error = BusinessError::CatalogGraphQl { code, message: Some(message.to_owned()) };
            let error = failed(error);
            (error.status, error.message)
        };
        let (status, text) = told(Some(3_095_069), "retailer_id is used");
        assert!(status == 409 && text.contains("retailer_id is used"));
        assert_eq!(told(Some(MISSING), "").0, 404);
        assert_eq!(told(Some(2_498_048), "").0, 403);
        assert_eq!(told(Some(2_498_050), "").0, 400);
        assert_eq!(told(None, "try later").0, 502);
    }
}
