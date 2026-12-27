//! Our kinds of message in the form the official Cloud API of WhatsApp takes. Files are uploaded before, so each one is an id.

use serde_json::{Value, json};

use crate::bill;
use crate::content::{Button, Content, ListSection, ProductGroup};
use crate::core::ApiError;
use crate::ops::types::Media;

/// The id Meta gave each file of a message, in the order of `files`.
pub type Uploaded<'a> = &'a dyn Fn(&Media) -> String;

pub(super) fn refuse(what: &str) -> ApiError {
    ApiError::new(
        422,
        "NOT_ON_CLOUD_API",
        format!("The official API of WhatsApp cannot send {what}. A linked number can."),
    )
}

fn wrong(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

fn most(field: &str, text: &str, most: usize) -> Result<(), ApiError> {
    let long = text.chars().count();
    if long > most {
        return Err(wrong(format!("{field}: the official API takes at most {most} characters, not {long}.")));
    }
    Ok(())
}

/// The files that have to be with Meta before this can go out.
pub fn files(content: &Content) -> Vec<&Media> {
    match content {
        Content::Image { file, .. }
        | Content::Video { file, .. }
        | Content::Gif { file, .. }
        | Content::Voice { file, .. }
        | Content::Audio { file }
        | Content::Document { file, .. }
        | Content::Sticker { file } => vec![file],
        Content::Buttons { file, .. } | Content::Bill { file, .. } => file.iter().collect(),
        Content::Carousel { cards, .. } => cards.iter().map(|card| &card.file).collect(),
        _ => Vec::new(),
    }
}

/// `interactive` with the parts that every kind of it shares.
fn interactive(kind: &str, text: &str, footer: Option<&String>, action: Value) -> Result<Value, ApiError> {
    most("text", text, 1024)?;
    let mut out = json!({ "type": kind, "body": { "text": text }, "action": action });
    if let Some(footer) = footer.filter(|f| !f.trim().is_empty()) {
        most("footer", footer, 60)?;
        out["footer"] = json!({ "text": footer });
    }
    Ok(out)
}

/// A file above the text, or the title when there is none.
fn header(out: &mut Value, title: Option<&String>, file: Option<&Media>, id: Uploaded) -> Result<(), ApiError> {
    if let Some(file) = file {
        let kind = match file.mime.as_deref().and_then(|m| m.split('/').next()) {
            Some("image") => "image",
            Some("video") => "video",
            _ => "document",
        };
        let mut place = json!({ "id": id(file) });
        if kind == "document"
            && let Some(name) = &file.name
        {
            place["filename"] = json!(name);
        }
        out["header"] = json!({ "type": kind, kind: place });
    } else if let Some(title) = title.filter(|t| !t.trim().is_empty()) {
        most("title", title, 60)?;
        out["header"] = json!({ "type": "text", "text": title });
    }
    Ok(())
}

fn quick(buttons: &[Button]) -> Option<Vec<(&String, &String)>> {
    buttons.iter().map(|b| if let Button::Reply { id, text } = b { Some((id, text)) } else { None }).collect()
}

/// One link, or up to three answers. Meta mixes them only in templates.
fn buttons(text: &str, footer: Option<&String>, buttons: &[Button]) -> Result<Value, ApiError> {
    if let [Button::Url { text: label, url }] = buttons {
        most("buttons.text", label, 20)?;
        let action = json!({ "name": "cta_url", "parameters": { "display_text": label, "url": url } });
        return interactive("cta_url", text, footer, action);
    }
    if let [Button::Pix(pix)] = buttons {
        return interactive(
            "order_details",
            text,
            footer,
            json!({ "name": "review_and_pay", "parameters": pix.button() }),
        );
    }
    let Some(replies) = quick(buttons) else {
        return Err(refuse("these buttons together. It takes one link, or up to 3 answers. A template can hold more"));
    };
    if replies.len() > 3 {
        return Err(refuse("more than 3 answers as buttons. A list holds 10"));
    }
    let mut all = Vec::new();
    for (id, label) in replies {
        most("buttons.id", id, 256)?;
        most("buttons.text", label, 20)?;
        all.push(json!({ "type": "reply", "reply": { "id": id, "title": label } }));
    }
    interactive("button", text, footer, json!({ "buttons": all }))
}

fn rows(sections: &[ListSection]) -> Result<Vec<Value>, ApiError> {
    if sections.iter().map(|s| s.rows.len()).sum::<usize>() > 10 {
        return Err(refuse("a list with more than 10 rows"));
    }
    let named = sections.len() > 1;
    let mut out = Vec::new();
    for section in sections {
        if named && section.title.trim().is_empty() {
            return Err(wrong(
                "sections.title: the official API wants a title for each section when there are several.",
            ));
        }
        most("sections.title", &section.title, 24)?;
        let mut all = Vec::new();
        for row in &section.rows {
            most("rows.id", &row.id, 200)?;
            most("rows.title", &row.title, 24)?;
            let mut one = json!({ "id": row.id, "title": row.title });
            if let Some(about) = &row.description {
                most("rows.description", about, 72)?;
                one["description"] = json!(about);
            }
            all.push(one);
        }
        let mut one = json!({ "rows": all });
        if !section.title.trim().is_empty() {
            one["title"] = json!(section.title);
        }
        out.push(one);
    }
    Ok(out)
}

fn shelves(sections: &[ProductGroup]) -> Vec<Value> {
    let item = |id: &String| json!({ "product_retailer_id": id });
    let shelf = |s: &ProductGroup| json!({ "title": s.title, "product_items": s.products.iter().map(item).collect::<Vec<_>>() });
    sections.iter().map(shelf).collect()
}

/// The part of the request that depends on the kind: `type` and the field it names. `catalog` is the one of the account.
pub fn message(content: &Content, catalog: Option<&str>, id: Uploaded) -> Result<Value, ApiError> {
    let catalog = || {
        let text = "This account has no catalog yet. Give its id with `cloud.connect` as `catalog_id`.";
        catalog.ok_or_else(|| ApiError::new(409, "CLOUD_CATALOG_MISSING", text))
    };
    let captioned = |kind: &str, file: &Media, caption: Option<&String>| -> Result<Value, ApiError> {
        let mut place = json!({ "id": id(file) });
        if let Some(caption) = caption {
            most("caption", caption, 1024)?;
            place["caption"] = json!(caption);
        }
        Ok(json!({ "type": kind, kind: place }))
    };
    let interactive_message = |form: Value| json!({ "type": "interactive", "interactive": form });
    Ok(match content {
        Content::Text { text, link_preview } => {
            most("text", text, 4096)?;
            json!({ "type": "text", "text": { "body": text, "preview_url": link_preview } })
        }
        Content::Link { url, text, .. } => {
            let whole = text.as_ref().map_or_else(|| url.clone(), |text| format!("{text}\n{url}"));
            most("text", &whole, 4096)?;
            json!({ "type": "text", "text": { "body": whole, "preview_url": true } })
        }
        Content::Image { view_once: true, .. }
        | Content::Video { view_once: true, .. }
        | Content::Voice { view_once: true, .. } => {
            return Err(refuse("a file that opens once"));
        }
        Content::Image { file, caption, .. } => captioned("image", file, caption.as_ref())?,
        Content::Video { file, caption, .. } | Content::Gif { file, caption } => {
            captioned("video", file, caption.as_ref())?
        }
        Content::Voice { file, .. } => json!({ "type": "audio", "audio": { "id": id(file), "voice": true } }),
        Content::Audio { file } => json!({ "type": "audio", "audio": { "id": id(file) } }),
        Content::Document { file, caption } => {
            let mut out = captioned("document", file, caption.as_ref())?;
            if let Some(name) = &file.name {
                out["document"]["filename"] = json!(name);
            }
            out
        }
        Content::Sticker { file } => json!({ "type": "sticker", "sticker": { "id": id(file) } }),
        Content::Location { latitude, longitude, name, address, .. } => {
            let mut place = json!({ "latitude": latitude, "longitude": longitude });
            for (field, value) in [("name", name), ("address", address)] {
                if let Some(value) = value {
                    place[field] = json!(value);
                }
            }
            json!({ "type": "location", "location": place })
        }
        Content::Contacts { contacts } => {
            let card = |c: &crate::content::ContactCard| {
                let mut out = json!({ "name": { "formatted_name": c.name, "first_name": c.name } });
                if let Some(phone) = &c.phone {
                    let digits: String = phone.chars().filter(char::is_ascii_digit).collect();
                    out["phones"] = json!([{ "phone": format!("+{digits}"), "wa_id": digits, "type": "CELL" }]);
                }
                if let Some(organization) = &c.organization {
                    out["org"] = json!({ "company": organization });
                }
                if let Some(email) = &c.email {
                    out["emails"] = json!([{ "email": email, "type": "WORK" }]);
                }
                if let Some(url) = &c.url {
                    out["urls"] = json!([{ "url": url, "type": "WORK" }]);
                }
                out
            };
            json!({ "type": "contacts", "contacts": contacts.iter().map(card).collect::<Vec<_>>() })
        }
        Content::List { text, button, sections, title, footer } => {
            most("button", button, 20)?;
            let action = json!({ "button": button, "sections": rows(sections)? });
            let mut form = interactive("list", text, footer.as_ref(), action)?;
            header(&mut form, title.as_ref(), None, id)?;
            interactive_message(form)
        }
        Content::Buttons { text, buttons: all, title, footer, file } => {
            let mut form = buttons(text, footer.as_ref(), all)?;
            header(&mut form, title.as_ref(), file.as_ref(), id)?;
            interactive_message(form)
        }
        Content::Carousel { text, cards, footer: None } => {
            let mut all = Vec::new();
            for (index, card) in cards.iter().enumerate() {
                let action = match (card.buttons.as_slice(), quick(&card.buttons)) {
                    ([Button::Url { text, url }], _) => {
                        json!({ "name": "cta_url", "parameters": { "display_text": text, "url": url } })
                    }
                    (_, Some(replies)) => {
                        let one =
                            |(id, text)| json!({ "type": "quick_reply", "quick_reply": { "id": id, "title": text } });
                        json!({ "buttons": replies.into_iter().map(one).collect::<Vec<_>>() })
                    }
                    _ => return Err(refuse("a card with these buttons. It takes one link, or answers")),
                };
                let body =
                    if card.title.is_empty() { card.text.clone() } else { format!("*{}*\n{}", card.title, card.text) };
                most("cards.text", &body, 160)?;
                let mut one =
                    json!({ "card_index": index, "type": "cta_url", "body": { "text": body }, "action": action });
                header(&mut one, None, Some(&card.file), id)?;
                all.push(one);
            }
            interactive_message(interactive("carousel", text, None, json!({ "cards": all }))?)
        }
        Content::Carousel { .. } => return Err(refuse("a line under a carousel")),
        Content::Product { product_id, text, footer, .. } => {
            let action = json!({ "catalog_id": catalog()?, "product_retailer_id": product_id });
            let mut form = interactive("product", text.as_deref().unwrap_or(" "), footer.as_ref(), action)?;
            if text.is_none() {
                form.as_object_mut().map(|form| form.remove("body"));
            }
            interactive_message(form)
        }
        Content::Products { text, sections, title, footer, .. } => {
            let action = json!({ "catalog_id": catalog()?, "sections": shelves(sections) });
            let mut form = interactive("product_list", text, footer.as_ref(), action)?;
            let title = title.clone().unwrap_or_else(|| text.chars().take(60).collect());
            header(&mut form, Some(&title), None, id)?;
            interactive_message(form)
        }
        Content::Catalog { title, text, footer, .. } => {
            let action = json!({ "name": "catalog_message" });
            interactive_message(interactive(
                "catalog_message",
                text.as_ref().unwrap_or(title),
                footer.as_ref(),
                action,
            )?)
        }
        Content::Bill { text, bill, footer, file } => {
            let action = json!({ "name": "review_and_pay", "parameters": bill.form() });
            let mut form = interactive("order_details", text, footer.as_ref(), action)?;
            header(&mut form, None, file.as_ref(), id)?;
            interactive_message(form)
        }
        Content::OrderStatus { text, reference, status, note, footer } => {
            let action =
                json!({ "name": "review_order", "parameters": bill::status(reference, *status, note.as_ref()) });
            interactive_message(interactive("order_status", text, footer.as_ref(), action)?)
        }
        Content::LocationRequest { text, footer } => {
            let action = json!({ "name": "send_location" });
            interactive_message(interactive("location_request_message", text, footer.as_ref(), action)?)
        }
        Content::Template { name, language, components } => {
            let mut form = json!({ "name": name, "language": { "code": language } });
            if !components.is_empty() {
                form["components"] = json!(components);
            }
            json!({ "type": "template", "template": form })
        }
        Content::Flow { text, button, flow, title, footer, token, screen, data, draft } => {
            let mut parameters = json!({
                "flow_message_version": "3", "flow_cta": button, "flow_token": token.as_deref().unwrap_or("unused"),
            });
            let by = if flow.bytes().all(|b| b.is_ascii_digit()) { "flow_id" } else { "flow_name" };
            parameters[by] = json!(flow);
            if *draft {
                parameters["mode"] = json!("draft");
            }
            match screen {
                Some(screen) => {
                    let mut first = json!({ "screen": screen });
                    if let Some(data) = data {
                        first["data"] = data.clone();
                    }
                    parameters["flow_action"] = json!("navigate");
                    parameters["flow_action_payload"] = first;
                }
                // The endpoint of the flow says what comes first.
                None => parameters["flow_action"] = json!("data_exchange"),
            }
            let mut form =
                interactive("flow", text, footer.as_ref(), json!({ "name": "flow", "parameters": parameters }))?;
            header(&mut form, title.as_ref(), None, id)?;
            interactive_message(form)
        }
        // On this kind of number the free form is Meta's own.
        Content::Raw { message } => message.clone(),
        other => return Err(refuse(&format!("a message of the kind `{}`", other.kind()))),
    })
}
