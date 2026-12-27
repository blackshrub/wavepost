//! Turns a received WhatsApp message into the content everyone else works with.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value, json};
use whatsapp_rust::Jid;
use whatsapp_rust::features::message_edit::{decrypt, extract_envelope, rewrap_as_legacy_edit};
use whatsapp_rust::prelude::*;
use whatsapp_rust::wacore::proto_helpers::MessageExt;
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::waproto::whatsapp::message as part;

use crate::bill::{Bill, OrderStep, PixKey};
use crate::content::{Button, Card, ContactCard, Content, ListRow, ListSection, Place, ProductGroup};
use crate::ops::types::{Address, AlbumSize, Facts, Media, Origin};

use super::{Change, Sealed};

macro_rules! media {
    ($m:expr, $facts:expr) => {
        Media {
            mime: $m.mimetype.clone(),
            facts: Some(Facts {
                size: $m.file_length.unwrap_or_default(),
                sha256: encoded($m.file_sha256.as_ref()),
                ..$facts
            }),
            ..Media::default()
        }
    };
}

fn encoded(bytes: Option<&Vec<u8>>) -> Option<String> {
    bytes.filter(|b| !b.is_empty()).map(|b| STANDARD.encode(b))
}

/// The small picture on a location. There is no larger one.
fn cover(bytes: Option<&Vec<u8>>) -> Option<Media> {
    let thumbnail = encoded(bytes)?;
    Some(Media { facts: Some(Facts { thumbnail: Some(thumbnail), ..Facts::default() }), ..Media::default() })
}

fn address(text: Option<&String>) -> Address {
    Address(text.cloned().unwrap_or_default())
}

fn image(m: &part::ImageMessage) -> Media {
    let thumbnail = encoded(m.jpeg_thumbnail.as_ref());
    media!(m, Facts { width: m.width, height: m.height, thumbnail, ..Facts::default() })
}

fn video(m: &part::VideoMessage) -> Media {
    let thumbnail = encoded(m.jpeg_thumbnail.as_ref());
    media!(m, Facts { width: m.width, height: m.height, seconds: m.seconds, thumbnail, ..Facts::default() })
}

fn poll(m: &part::PollCreationMessage) -> Content {
    let options: Vec<String> = m.options.iter().filter_map(|o| o.option_name.clone()).collect();
    let question = m.name.clone().unwrap_or_default();
    match m.correct_answer.as_option().and_then(|a| a.option_name.clone()) {
        Some(correct) => Content::Quiz { question, options, correct },
        None => Content::Poll {
            question,
            options,
            choices: m.selectable_options_count.unwrap_or_default(),
            // Some apps write milliseconds.
            ends_at: m.end_time.filter(|t| *t > 0).map(|t| if t > 100_000_000_000 { t / 1000 } else { t }),
            hidden_voters: m.hide_participant_name.unwrap_or(false),
        },
    }
}

fn contact(m: &part::ContactMessage) -> ContactCard {
    let card = m.vcard.clone().unwrap_or_default();
    // Phones write the property as `item1.TEL;waid=62812:+62 812`.
    let find = |name: &str| {
        card.lines().find_map(|line| {
            let (head, value) = line.trim().split_once(':')?;
            let property = head.split(';').next()?.rsplit('.').next()?;
            property.eq_ignore_ascii_case(name).then(|| (head.to_owned(), value.trim().to_owned()))
        })
    };
    let plain = |name: &str| {
        let value = find(name)?.1.replace("\\,", ",").replace("\\;", ";").replace("\\\\", "\\");
        Some(value.trim_end_matches(';').to_owned()).filter(|v| !v.is_empty())
    };
    let phone = find("TEL").map(|(head, value)| {
        let known = head.split(';').find_map(|p| p.strip_prefix("waid=").map(str::to_owned));
        known.unwrap_or_else(|| value.chars().filter(char::is_ascii_digit).collect())
    });
    ContactCard {
        name: m.display_name.clone().or_else(|| plain("FN")).unwrap_or_default(),
        phone: phone.filter(|p| !p.is_empty()),
        organization: plain("ORG"),
        email: plain("EMAIL"),
        url: plain("URL"),
        vcard: m.vcard.clone(),
    }
}

fn document(m: &part::DocumentMessage) -> Media {
    let mut file =
        media!(m, Facts { thumbnail: encoded(m.jpeg_thumbnail.as_ref()), pages: m.page_count, ..Facts::default() });
    file.name = m.file_name.clone().or_else(|| m.title.clone());
    file
}

fn interactive(m: &part::InteractiveMessage) -> Content {
    use part::interactive_message::{
        InteractiveMessage::{CarouselMessage, NativeFlowMessage},
        header::Media as Inside,
    };
    let above = |h: &part::interactive_message::Header| match &h.media {
        Some(Inside::ImageMessage(i)) => Some(image(i)),
        Some(Inside::VideoMessage(v)) => Some(video(v)),
        Some(Inside::DocumentMessage(d)) => Some(document(d)),
        _ => None,
    };
    let step = |word: &Value| serde_json::from_value::<OrderStep>(word.clone()).ok();
    let body = || m.body.as_option().and_then(|b| b.text.clone()).unwrap_or_default();
    let text = body();
    let footer = m.footer.as_option().and_then(|f| f.text.clone());
    let title = m.header.as_option().and_then(|h| h.title.clone());
    if let Some(CarouselMessage(swipe)) = &m.interactive_message {
        let card = |one: &part::InteractiveMessage| match interactive(one) {
            Content::Buttons { text, buttons, title, footer, file: Some(file) } => {
                Some(Card { file, title: title.unwrap_or_default(), text, footer, buttons })
            }
            _ => None,
        };
        return Content::Carousel { text, cards: swipe.cards.iter().filter_map(card).collect(), footer };
    }
    let Some(NativeFlowMessage(flow)) = &m.interactive_message else {
        return Content::Other { kind: "interactive".into(), text: Some(text) };
    };
    let mut buttons = Vec::new();
    for button in &flow.buttons {
        let params = button.button_params_json.as_deref().unwrap_or("{}");
        let params: serde_json::Value = serde_json::from_str(params).unwrap_or_default();
        let get = |name: &str| params[name].as_str().unwrap_or_default().to_owned();
        let text = get("display_text");
        buttons.push(match button.name.as_deref() {
            Some("single_select") => {
                let list = |v: &serde_json::Value| v.as_array().cloned().unwrap_or_default();
                let string = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
                let sections = list(&params["sections"])
                    .iter()
                    .map(|s| ListSection {
                        title: string(&s["title"]),
                        rows: list(&s["rows"])
                            .iter()
                            .map(|r| ListRow {
                                id: string(&r["id"]),
                                title: string(&r["title"]),
                                description: r["description"].as_str().map(str::to_owned),
                            })
                            .collect(),
                    })
                    .collect();
                return Content::List { text: body(), button: get("title"), sections, title, footer };
            }
            Some("send_location") => return Content::LocationRequest { text: body(), footer },
            Some("cta_url") => Button::Url { text, url: get("url") },
            Some("cta_call") => Button::Call { text, phone: get("phone_number") },
            Some("cta_copy") => Button::Copy { text, code: get("copy_code") },
            Some("quick_reply") | None => Button::Reply { id: get("id"), text },
            Some("review_and_pay") if let Some(bill) = Bill::read(&params) => {
                let file = m.header.as_option().and_then(above);
                return Content::Bill { text: body(), bill, footer, file };
            }
            Some("review_order") if let Some(status) = step(&params["order"]["status"]) => {
                let note = params["order"]["description"].as_str().map(str::to_owned);
                return Content::OrderStatus { text: body(), reference: get("reference_id"), status, note, footer };
            }
            Some("payment_info") if let Some(key) = PixKey::of_button(&params) => Button::Pix(key),
            Some(name) => Button::Other { name: name.into(), params },
        });
    }
    // The form of a copy button that phones show.
    let more = flow.message_params_json.as_deref().and_then(|p| serde_json::from_str::<Value>(p).ok());
    if let Some(offer) = more.as_ref().map(|p| &p["limited_time_offer"])
        && let Some(code) = offer["copy_code"].as_str().filter(|c| !c.is_empty())
    {
        buttons.push(Button::Copy { text: offer["text"].as_str().unwrap_or(code).into(), code: code.into() });
    }
    let file = m.header.as_option().and_then(above);
    Content::Buttons { text, buttons, title, footer, file }
}

/// Buttons, lists and templates in the forms that came before the interactive message. Businesses still send them, and
/// login codes and notices of delivery stand in them.
fn older(m: &wa::Message) -> Option<Content> {
    use part::{
        buttons_message::Header, template_message::Format, template_message::hydrated_four_row_template::Title,
    };
    let part = |text: &Option<String>| text.clone().filter(|t| !t.is_empty());
    let sent = m.highly_structured_message.as_option().and_then(|h| h.hydrated_hsm.as_option());
    if let Some(t) = m.template_message.as_option().or(sent) {
        let four = match &t.format {
            Some(Format::InteractiveMessageTemplate(i)) => return Some(interactive(i)),
            Some(Format::HydratedFourRowTemplate(four)) => Some(&**four),
            _ => None,
        };
        let four = t.hydrated_template.as_option().or(four)?;
        let (title, file) = match &four.title {
            Some(Title::HydratedTitleText(title)) => (Some(title.clone()), None),
            Some(Title::ImageMessage(i)) => (None, Some(image(i))),
            Some(Title::VideoMessage(v)) => (None, Some(video(v))),
            Some(Title::DocumentMessage(d)) => (None, Some(document(d))),
            _ => (None, None),
        };
        let buttons = four.hydrated_buttons.iter().filter_map(|b| {
            use wa::hydrated_template_button::HydratedButton as H;
            let own = |text: &Option<String>| text.clone().unwrap_or_default();
            Some(match b.hydrated_button.as_ref()? {
                H::QuickReplyButton(r) => Button::Reply { id: own(&r.id), text: own(&r.display_text) },
                H::UrlButton(u) => Button::Url { text: own(&u.display_text), url: own(&u.url) },
                H::CallButton(c) => Button::Call { text: own(&c.display_text), phone: own(&c.phone_number) },
                _ => return None,
            })
        });
        return Some(Content::Buttons {
            text: part(&four.hydrated_content_text).unwrap_or_default(),
            buttons: buttons.collect(),
            title,
            footer: part(&four.hydrated_footer_text),
            file,
        });
    }
    if let Some(b) = m.buttons_message.as_option() {
        let (title, file) = match &b.header {
            Some(Header::Text(title)) => (Some(title.clone()), None),
            Some(Header::ImageMessage(i)) => (None, Some(image(i))),
            Some(Header::VideoMessage(v)) => (None, Some(video(v))),
            Some(Header::DocumentMessage(d)) => (None, Some(document(d))),
            _ => (None, None),
        };
        let buttons = b.buttons.iter().map(|one| Button::Reply {
            id: one.button_id.clone().unwrap_or_default(),
            text: one.button_text.as_option().and_then(|t| t.display_text.clone()).unwrap_or_default(),
        });
        return Some(Content::Buttons {
            text: part(&b.content_text).unwrap_or_default(),
            buttons: buttons.collect(),
            title,
            footer: part(&b.footer_text),
            file,
        });
    }
    let l = m.list_message.as_option()?;
    if let Some(info) = l.product_list_info.as_option() {
        let group = |s: &part::list_message::ProductSection| ProductGroup {
            title: s.title.clone().unwrap_or_default(),
            products: s.products.iter().filter_map(|p| p.product_id.clone()).collect(),
        };
        return Some(Content::Products {
            owner: address(info.business_owner_jid.as_ref()),
            text: part(&l.description).unwrap_or_default(),
            button: l.button_text.clone().unwrap_or_default(),
            sections: info.product_sections.iter().map(group).collect(),
            title: part(&l.title),
            footer: part(&l.footer_text),
        });
    }
    let rows = |rows: &[part::list_message::Row]| {
        let row = |r: &part::list_message::Row| ListRow {
            id: r.row_id.clone().unwrap_or_default(),
            title: r.title.clone().unwrap_or_default(),
            description: part(&r.description),
        };
        rows.iter().map(row).collect()
    };
    let sections = l.sections.iter();
    let sections = sections.map(|s| ListSection { title: s.title.clone().unwrap_or_default(), rows: rows(&s.rows) });
    Some(Content::List {
        text: part(&l.description).unwrap_or_default(),
        button: l.button_text.clone().unwrap_or_default(),
        sections: sections.collect(),
        title: part(&l.title),
        footer: part(&l.footer_text),
    })
}

/// The message as people see it. Wrappers such as disappearing and view once are already taken off.
pub(super) fn content(whole: &wa::Message) -> Content {
    let m = whole.get_base_message();
    if let Some(i) = m.image_message.as_option() {
        return Content::Image {
            file: image(i),
            caption: i.caption.clone(),
            view_once: whole.is_view_once(),
            compress: false,
        };
    }
    if let Some(v) = m.video_message.as_option() {
        let (file, caption) = (video(v), v.caption.clone());
        return if v.gif_playback == Some(true) {
            Content::Gif { file, caption }
        } else {
            Content::Video { file, caption, view_once: whole.is_view_once(), compress: false }
        };
    }
    if let Some(v) = m.ptv_message.as_option() {
        return Content::VideoNote { file: video(v) };
    }
    if let Some(a) = m.audio_message.as_option() {
        let waveform = encoded(a.waveform.as_ref());
        let file = media!(a, Facts { seconds: a.seconds, waveform, ..Facts::default() });
        return if a.ptt == Some(true) {
            Content::Voice { file, view_once: whole.is_view_once() }
        } else {
            Content::Audio { file }
        };
    }
    if let Some(d) = m.document_message.as_option() {
        return Content::Document { file: document(d), caption: d.caption.clone() };
    }
    if let Some(s) = m.sticker_message.as_option() {
        let animated = s.is_animated.unwrap_or(false) || s.is_lottie.unwrap_or(false);
        // A sticker that is drawn anew for each frame comes with a small picture of itself.
        let thumbnail = encoded(s.png_thumbnail.as_ref());
        return Content::Sticker {
            file: media!(s, Facts { width: s.width, height: s.height, animated, thumbnail, ..Facts::default() }),
        };
    }
    if let Some(l) = m.location_message.as_option() {
        return Content::Location {
            latitude: l.degrees_latitude.unwrap_or_default(),
            longitude: l.degrees_longitude.unwrap_or_default(),
            name: l.name.clone(),
            address: l.address.clone(),
            url: l.url.clone(),
            picture: cover(l.jpeg_thumbnail.as_ref()),
        };
    }
    if let Some(l) = m.live_location_message.as_option() {
        return Content::LiveLocation {
            latitude: l.degrees_latitude.unwrap_or_default(),
            longitude: l.degrees_longitude.unwrap_or_default(),
            caption: l.caption.clone(),
            accuracy_meters: l.accuracy_in_meters,
            speed: l.speed_in_mps,
            heading: l.degrees_clockwise_from_magnetic_north,
            sequence: l.sequence_number.unwrap_or_default(),
            picture: cover(l.jpeg_thumbnail.as_ref()),
        };
    }
    if let Some(c) = m.contact_message.as_option() {
        return Content::Contacts { contacts: vec![contact(c)] };
    }
    if let Some(c) = m.contacts_array_message.as_option() {
        return Content::Contacts { contacts: c.contacts.iter().map(contact).collect() };
    }
    let polls = [
        &m.poll_creation_message,
        &m.poll_creation_message_v2,
        &m.poll_creation_message_v3,
        &m.poll_creation_message_v5,
        &m.poll_creation_message_v6,
    ];
    if let Some(p) = polls.into_iter().find_map(|p| p.as_option()) {
        return poll(p);
    }
    if let Some(e) = m.event_message.as_option() {
        let place = e.location.as_option().map(|l| Place {
            latitude: l.degrees_latitude.unwrap_or_default(),
            longitude: l.degrees_longitude.unwrap_or_default(),
            name: l.name.clone(),
            address: l.address.clone(),
        });
        return Content::Event {
            name: e.name.clone().unwrap_or_default(),
            starts_at: e.start_time.unwrap_or_default(),
            ends_at: e.end_time,
            description: e.description.clone(),
            place,
            join_link: e.join_link.clone(),
            extra_guests: e.extra_guests_allowed.unwrap_or(false),
            canceled: e.is_canceled.unwrap_or(false),
        };
    }
    if let Some(i) = m.interactive_message.as_option() {
        return interactive(i);
    }
    if let Some(g) = m.group_invite_message.as_option() {
        return Content::GroupInvite {
            group: address(g.group_jid.as_ref()),
            code: g.invite_code.clone().unwrap_or_default(),
            name: g.group_name.clone().unwrap_or_default(),
            expires_at: g.invite_expiration,
            caption: g.caption.clone(),
        };
    }
    if let Some(n) = m.newsletter_admin_invite_message.as_option() {
        return Content::ChannelAdminInvite {
            channel: address(n.newsletter_jid.as_ref()),
            name: n.newsletter_name.clone().unwrap_or_default(),
            expires_at: n.invite_expiration,
            caption: n.caption.clone(),
        };
    }
    let followed = m.newsletter_follower_invite_message_v2.as_option();
    if let Some(n) = followed {
        return Content::ChannelInvite {
            channel: address(n.newsletter_jid.as_ref()),
            name: n.newsletter_name.clone().unwrap_or_default(),
            caption: n.caption.clone(),
            picture: cover(n.jpeg_thumbnail.as_ref()),
        };
    }
    if let Some(i) = m.invoice_message.as_option() {
        let facts = Facts {
            sha256: encoded(i.attachment_file_sha256.as_ref()),
            thumbnail: encoded(i.attachment_jpeg_thumbnail.as_ref()),
            ..Facts::default()
        };
        let file = Media { mime: i.attachment_mimetype.clone(), facts: Some(facts), ..Media::default() };
        return Content::Invoice { file, note: i.note.clone(), token: i.token.clone() };
    }
    if let Some(r) = m.request_payment_message.as_option() {
        let note = r.note_message.as_option().and_then(|n| n.text_content().map(str::to_owned));
        return Content::PaymentRequest {
            amount: r.amount1000.unwrap_or_default() as f64 / 1000.0,
            currency: r.currency_code_iso4217.clone().unwrap_or_default(),
            note: note.filter(|n| !n.is_empty()),
            expires_at: r.expiry_timestamp.filter(|t| *t > 0),
        };
    }
    if let Some(c) = m.scheduled_call_creation_message.as_option() {
        return Content::ScheduledCall {
            title: c.title.clone().unwrap_or_default(),
            starts_at: c.scheduled_timestamp_ms.unwrap_or_default() / 1000,
            video: c.call_type == Some(part::scheduled_call_creation_message::CallType::VIDEO),
            canceled: false,
        };
    }
    if m.request_phone_number_message.as_option().is_some() {
        return Content::PhoneRequest {};
    }
    if let Some(o) = m.order_message.as_option() {
        return Content::Order {
            order: o.order_id.clone().unwrap_or_default(),
            token: o.token.clone().unwrap_or_default(),
            title: o.order_title.clone(),
            text: o.message.clone(),
            items: o.item_count,
            total_1000: o.total_amount1000,
            currency: o.total_currency_code.clone(),
            seller: o.seller_jid.clone(),
        };
    }
    if let Some(p) = m.product_message.as_option()
        && let Some(catalog) = p.catalog.as_option().filter(|_| p.product.is_unset())
    {
        return Content::Catalog {
            owner: address(p.business_owner_jid.as_ref()),
            title: catalog.title.clone().unwrap_or_default(),
            description: catalog.description.clone(),
            file: catalog.catalog_image.as_option().map(image),
            text: p.body.clone(),
            footer: p.footer.clone(),
        };
    }
    if let Some(p) = m.product_message.as_option() {
        let product = p.product.as_option().cloned().unwrap_or_default();
        return Content::Product {
            owner: address(p.business_owner_jid.as_ref()),
            product_id: product.product_id.unwrap_or_default(),
            title: product.title.unwrap_or_default(),
            description: product.description,
            currency: product.currency_code,
            price: product.price_amount1000.map(|p| p as f64 / 1000.0),
            sale_price: product.sale_price_amount1000.map(|p| p as f64 / 1000.0),
            url: product.url,
            file: product.product_image.as_option().map(image),
            text: p.body.clone(),
            footer: p.footer.clone(),
        };
    }
    if let Some(a) = m.album_message.as_option() {
        let count = a.expected_image_count.unwrap_or_default() + a.expected_video_count.unwrap_or_default();
        return Content::Other { kind: "album".into(), text: Some(format!("{count} photos and videos")) };
    }
    if let Some(x) = m.extended_text_message.as_option()
        && let Some(url) = x.matched_text.clone().filter(|_| x.title.is_some())
    {
        let picture = x.jpeg_thumbnail.as_ref().filter(|t| !t.is_empty()).map(|t| Media {
            facts: Some(Facts { thumbnail: Some(STANDARD.encode(t)), ..Facts::default() }),
            ..Media::default()
        });
        return Content::Link {
            url,
            text: x.text.clone(),
            title: x.title.clone(),
            description: x.description.clone(),
            picture,
        };
    }
    if let Some(r) = m.list_response_message.as_option() {
        let id = r.single_select_reply.as_option().and_then(|s| s.selected_row_id.clone());
        let text = r.title.clone().unwrap_or_default();
        return choice("list", id, text, r.description.clone());
    }
    if let Some(r) = m.buttons_response_message.as_option() {
        use part::buttons_response_message::Response::SelectedDisplayText;
        let text = match &r.response {
            Some(SelectedDisplayText(text)) => text.clone(),
            _ => String::new(),
        };
        return choice("buttons", r.selected_button_id.clone(), text, None);
    }
    if let Some(r) = m.template_button_reply_message.as_option() {
        let text = r.selected_display_text.clone().unwrap_or_default();
        return choice("template", r.selected_id.clone(), text, None);
    }
    if let Some(r) = m.interactive_response_message.as_option() {
        use part::interactive_response_message::InteractiveResponseMessage::NativeFlowResponseMessage;
        let params = match &r.interactive_response_message {
            Some(NativeFlowResponseMessage(flow)) => flow.params_json.clone().unwrap_or_default(),
            _ => String::new(),
        };
        let params: serde_json::Value = serde_json::from_str(&params).unwrap_or_default();
        let text = r.body.as_option().and_then(|b| b.text.clone()).unwrap_or_default();
        return choice("interactive", params["id"].as_str().map(str::to_owned), text, None);
    }
    if let Some(older) = older(m) {
        return older;
    }
    let rich = m.rich_response_message.as_option().and_then(rich);
    match rich.or_else(|| m.text_content().map(str::to_owned)) {
        Some(text) => Content::Text { text, link_preview: false },
        None => Content::Other { kind: "unknown".into(), text: None },
    }
}

/// The words, code and tables of Meta AI, one below the other.
fn rich(answer: &wa::AIRichResponseMessage) -> Option<String> {
    let parts = answer.submessages.iter().filter_map(|part| {
        if let Some(code) = part.code_metadata.as_option() {
            // It is cut up only for its colours.
            return Some(code.code_blocks.iter().filter_map(|b| b.code_content.as_deref()).collect());
        }
        if let Some(table) = part.table_metadata.as_option() {
            return Some(table.rows.iter().map(|row| row.items.join(" | ")).collect::<Vec<_>>().join("\n"));
        }
        part.message_text.clone()
    });
    let parts: Vec<String> = parts.filter(|text| !text.is_empty()).collect();
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

/// Messages that change an earlier one instead of being one: reactions, edits, deletions, votes and answers.
pub(super) fn change(whole: &wa::Message) -> Option<Change> {
    use part::protocol_message::Type;
    let m = whole.get_base_message();
    if let Some(r) = m.reaction_message.as_option() {
        let target = r.key.as_option()?.id.clone()?;
        return Some(Change::Reaction { target, emoji: r.text.clone().unwrap_or_default() });
    }
    if let Some(p) = m.protocol_message.as_option() {
        let target = p.key.as_option().and_then(|k| k.id.clone());
        return match p.r#type {
            Some(Type::REVOKE) => Some(Change::Revoke { target: target?, by_admin: false }),
            Some(Type::MESSAGE_EDIT) => {
                let content = content(p.edited_message.as_option()?);
                Some(Change::Edit { target: target?, content: Box::new(content) })
            }
            Some(Type::EPHEMERAL_SETTING) => {
                Some(Change::Timer { seconds: p.ephemeral_expiration.unwrap_or_default() })
            }
            // Settings and keys for the client itself.
            _ => Some(Change::Nothing),
        };
    }
    if let Some(edit) = extract_envelope(m) {
        let target = edit.target_id()?.to_owned();
        return Some(Change::SealedEdit { target, sealed: edit.enc_payload.to_vec(), nonce: edit.enc_iv.to_vec() });
    }
    if let Some(e) = m.scheduled_call_edit_message.as_option() {
        return Some(Change::CalledOff { target: e.key.as_option()?.id.clone()? });
    }
    if let Some(p) = m.pin_in_chat_message.as_option() {
        let on = p.r#type == Some(part::pin_in_chat_message::Type::PIN_FOR_ALL);
        return Some(Change::Pin { target: p.key.as_option()?.id.clone()?, on });
    }
    let link =
        |m: &wa::Message| m.message_context_info.as_option().and_then(|c| c.message_association.clone().into_option());
    if let Some(link) = link(whole).or_else(|| link(m)) {
        use wa::message_association::AssociationType as Kind;
        match link.association_type {
            Some(Kind::HD_IMAGE_DUAL_UPLOAD | Kind::HD_VIDEO_DUAL_UPLOAD | Kind::ORIGINAL_IMAGE_DUAL_UPLOAD) => {
                let target = link.parent_message_key.as_option()?.id.clone()?;
                return Some(Change::Finer { target, content: Box::new(content(whole)) });
            }
            // The same video once more, in a form that fewer programs can play.
            Some(
                Kind::HEVC_VIDEO_DUAL_UPLOAD
                | Kind::AV1_VIDEO_DUAL_UPLOAD
                | Kind::STREAMED_HD_VIDEO_DUAL_UPLOAD
                | Kind::STREAMED_HEVC_VIDEO_DUAL_UPLOAD
                | Kind::ORIGINAL_VIDEO_DUAL_UPLOAD,
            ) => return Some(Change::Nothing),
            _ => {}
        }
    }
    if let Some(p) = m.poll_update_message.as_option() {
        let (key, vote) = (p.poll_creation_message_key.as_option()?, p.vote.as_option()?);
        return Some(Change::Vote {
            target: key.id.clone()?,
            sealed: vote.enc_payload.clone()?,
            nonce: vote.enc_iv.clone()?,
        });
    }
    if let Some(e) = m.enc_event_response_message.as_option() {
        return Some(Change::Answer {
            target: e.event_creation_message_key.as_option()?.id.clone()?,
            sealed: e.enc_payload.clone()?,
            nonce: e.enc_iv.clone()?,
        });
    }
    let empty = m.sender_key_distribution_message.as_option().is_some() && m.text_content().is_none();
    (empty && matches!(content(whole), Content::Other { .. })).then_some(Change::Nothing)
}

fn choice(from: &str, id: Option<String>, text: String, description: Option<String>) -> Content {
    let (id, description) = (id.unwrap_or_default(), description.filter(|d| !d.is_empty()));
    Content::Choice { id, text, description, from: from.into() }
}

/// Which button of a template this is, counted from zero.
pub(super) fn place_of_button(asked: &wa::Message, id: &str) -> Option<u32> {
    let Some(Content::Buttons { buttons, .. }) = older(asked) else { return None };
    let this = |b: &Button| matches!(b, Button::Reply { id: own, .. } if own == id);
    buttons.iter().position(this).and_then(|n| u32::try_from(n).ok())
}

/// What WhatsApp calls the kind of button that was pressed in an interactive message.
pub(super) fn flow_of_button(asked: &wa::Message) -> &'static str {
    let list = asked.interactive_message.as_option().is_some_and(|i| matches!(interactive(i), Content::List { .. }));
    if list { "menu_options" } else { "quick_reply" }
}

/// The ad, the album and the forwarding around a message. Nothing when there is none of it.
pub(super) fn origin(whole: &wa::Message) -> Option<Origin> {
    let mut out = Origin::default();
    let fill = |to: &mut Map<String, Value>, fields: Value| {
        // Protobuf leaves unset what is empty, and so do we.
        let set = |v: &Value| !(v.is_null() || *v == json!("") || *v == json!(0));
        if let Value::Object(fields) = fields {
            to.extend(fields.into_iter().filter(|(_, v)| set(v)));
        }
    };
    if let Some(c) = whole.context_info() {
        if let Some(ad) = c.external_ad_reply.as_option() {
            fill(
                &mut out.referral,
                json!({
                    "ctwa_clid": ad.ctwa_clid, "source_url": ad.source_url, "source_id": ad.source_id, "ref": ad.r#ref,
                    "source_app": ad.source_app, "source_type": ad.source_type, "ad_title": ad.title, "ad_body": ad.body,
                    "media_type": ad.media_type.map(|t| format!("{t:?}")), "media_url": ad.media_url,
                    "thumbnail_url": ad.thumbnail_url, "original_image_url": ad.original_image_url,
                    "show_ad_attribution": ad.show_ad_attribution, "contains_auto_reply": ad.contains_auto_reply,
                    "automated_greeting_message_shown": ad.automated_greeting_message_shown,
                    "greeting_message_body": ad.greeting_message_body, "click_to_whatsapp_call": ad.click_to_whatsapp_call,
                    "ad_type": ad.ad_type.map(|t| format!("{t:?}")),
                }),
            );
        }
        let data = c.conversion_data.as_ref().filter(|d| !d.is_empty()).map(|d| STANDARD.encode(d));
        fill(
            &mut out.conversion,
            json!({
                "conversion_source": c.conversion_source, "conversion_data": data,
                "conversion_delay_seconds": c.conversion_delay_seconds,
                "entry_point_conversion_source": c.entry_point_conversion_source,
                "entry_point_conversion_app": c.entry_point_conversion_app,
                "entry_point_conversion_delay_seconds": c.entry_point_conversion_delay_seconds,
                "entry_point_conversion_external_source": c.entry_point_conversion_external_source,
                "entry_point_conversion_external_medium": c.entry_point_conversion_external_medium,
            }),
        );
        out.forwarded = c.is_forwarded.unwrap_or(false);
        out.forwarding_score = c.forwarding_score.filter(|n| *n > 0);
        out.expiration = c.expiration.filter(|n| *n > 0);
        out.quoted_body = c.quoted_message.as_option().and_then(|q| content(q).text().map(str::to_owned));
        out.replied_to_sender = c.participant.clone().filter(|_| c.stanza_id.is_some());
        out.quoted_type = c.quoted_message.as_option().map(|q| content(q).kind().to_owned());
        out.replied_to_status = c.stanza_id.is_some() && c.remote_jid.as_deref() == Some("status@broadcast");
    }
    let about = whole.message_context_info.as_option().and_then(|c| c.message_association.as_option());
    let parent = |a: &wa::MessageAssociation| a.parent_message_key.as_option().and_then(|k| k.id.clone());
    match about.and_then(|a| a.association_type) {
        Some(wa::message_association::AssociationType::MEDIA_ALBUM) => out.album_id = about.and_then(parent),
        Some(wa::message_association::AssociationType::MOTION_PHOTO) => out.motion_of = about.and_then(parent),
        _ => {}
    }
    if let Some(a) = whole.get_base_message().album_message.as_option() {
        out.album = Some(AlbumSize {
            expected_image_count: a.expected_image_count.unwrap_or_default(),
            expected_video_count: a.expected_video_count.unwrap_or_default(),
        });
    }
    out.group_status = whole.group_status_message.as_option().is_some()
        || whole.group_status_message_v2.as_option().is_some()
        || whole.context_info().is_some_and(|c| c.is_group_status == Some(true));
    (out != Origin::default()).then_some(out)
}

pub(super) fn reply_to(whole: &wa::Message) -> (Option<String>, Vec<Address>) {
    let Some(context) = whole.context_info() else { return (None, Vec::new()) };
    (context.stanza_id.clone(), context.mentioned_jid.iter().cloned().map(Address).collect())
}

/// What the answers to a poll or an event are encrypted with.
pub(super) fn secret(raw: &[u8]) -> Option<Vec<u8>> {
    wa::Message::decode_from_slice(raw).ok()?.message_context_info.as_option()?.message_secret.clone()
}

pub(super) async fn unseal(client: &Client, vote: Sealed) -> Option<Vec<String>> {
    use whatsapp_rust::wacore::event::decrypt_event_response_with_secret;
    use whatsapp_rust::wacore::poll::{PollVoteCiphertext, compute_option_hash};
    let kept = || secret(vote.raw.as_deref()?);
    let secret = vote.secret.as_ref().and_then(|s| hex::decode(s).ok()).or_else(kept)?;
    let own = || [client.pn(), client.lid()].into_iter().flatten().map(|j| j.to_non_ad()).collect();
    let authors: Vec<Jid> = match &vote.author {
        Some(author) => vec![author.parse().ok()?],
        None => own(),
    };
    let voter: Jid = vote.voter.parse().ok()?;
    if vote.is_event {
        // People have a phone number and a hidden id, and the answer may be sealed for either.
        let voters = both(client, &voter).await;
        for author in &authors {
            for (author, voter) in both(client, author).await.iter().flat_map(|a| voters.iter().map(move |v| (a, v))) {
                let sealed = (&vote.sealed, &vote.nonce);
                let opened =
                    decrypt_event_response_with_secret(sealed.0, sealed.1, &secret, &vote.message, author, voter);
                if let Ok(answer) = opened {
                    use part::event_response_message::EventResponseType as Kind;
                    let word = match answer.response {
                        Some(Kind::GOING) => "going",
                        Some(Kind::NOT_GOING) => "not_going",
                        Some(Kind::MAYBE) => "maybe",
                        _ => return None,
                    };
                    return Some(vec![word.into()]);
                }
            }
        }
        return None;
    }
    for author in &authors {
        let sealed = PollVoteCiphertext { enc_payload: &vote.sealed, enc_iv: &vote.nonce };
        if let Ok(picked) = client.polls().decrypt_vote_raw(sealed, &secret, &vote.message, author, &voter).await {
            let named = |option: &&String| picked.iter().any(|hash| hash.as_slice() == compute_option_hash(option));
            return Some(vote.options.iter().filter(named).cloned().collect());
        }
    }
    None
}

/// What a message says after an edit that came encrypted with the secret of the message itself.
pub(super) async fn unseal_edit(client: &Client, edit: &Sealed) -> Option<Content> {
    let secret = secret(edit.raw.as_deref()?)?;
    let editors = both(client, &edit.voter.parse().ok()?).await;
    // Only its writer edits a message, and either address of the writer may have gone into the seal.
    for author in &editors {
        for editor in &editors {
            let (author, editor): (Jid, Jid) = (author.parse().ok()?, editor.parse().ok()?);
            if let Ok(inner) = decrypt(&edit.sealed, &edit.nonce, &secret, &edit.message, &author, &editor) {
                let whole = rewrap_as_legacy_edit(inner)?;
                return Some(content(whole.protocol_message.as_option()?.edited_message.as_option()?));
            }
        }
    }
    None
}

/// The address of a person as phone number and as hidden id, when both are known.
async fn both(client: &Client, jid: &Jid) -> Vec<String> {
    let mut all = vec![jid.to_non_ad().to_string()];
    if let Ok(Some(known)) = client.get_lid_pn_entry(jid).await {
        all.extend([format!("{}@s.whatsapp.net", known.phone_number), format!("{}@lid", known.lid)]);
    }
    all
}

/// A sent file with another caption, for an edit.
pub(super) fn with_caption(raw: &[u8], text: &str) -> Option<wa::Message> {
    let mut whole = wa::Message::decode_from_slice(raw).ok()?;
    whole.message_context_info = Default::default();
    if let Some(image) = whole.image_message.as_option_mut() {
        image.caption = Some(text.into());
    } else if let Some(video) = whole.video_message.as_option_mut() {
        video.caption = Some(text.into());
    } else {
        whole.document_message.as_option_mut()?.caption = Some(text.into());
    }
    Some(whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The types of the library can only be filled field by field.
    macro_rules! made {
        ($kind:ty { $($field:ident: $value:expr),* $(,)? }) => {{
            let mut one = <$kind>::default();
            $(one.$field = $value;)*
            one
        }};
    }

    #[test]
    fn a_motion_photo_comes_with_its_moving_part() {
        let key = made!(wa::MessageKey { id: Some("PHOTO".into()) });
        let link = made!(wa::MessageAssociation {
            association_type: Some(wa::message_association::AssociationType::MOTION_PHOTO),
            parent_message_key: Some(key).into(),
        });
        let mut wrapped = wa::message::FutureProofMessage::default();
        let clip = made!(part::VideoMessage { mimetype: Some("video/mp4".into()), seconds: Some(3) });
        wrapped.message = Some(made!(wa::Message { video_message: Some(clip).into() })).into();
        let about = made!(wa::MessageContextInfo { message_association: Some(link).into() });
        let whole = made!(wa::Message {
            associated_child_message: Some(wrapped).into(),
            message_context_info: Some(about).into(),
        });
        assert!(change(&whole).is_none(), "it is a message of its own, with a file to fetch");
        assert_eq!(content(&whole).kind(), "video");
        assert_eq!(origin(&whole).and_then(|o| o.motion_of).as_deref(), Some("PHOTO"));
    }

    #[test]
    fn newer_forms_of_a_poll_say_when_they_end() {
        use part::poll_creation_message::Option as Choice;
        let choice = |name: &str| made!(Choice { option_name: Some(name.into()) });
        let poll = made!(part::PollCreationMessage {
            name: Some("Lunch?".into()),
            options: vec![choice("Rice"), choice("Soup")],
            selectable_options_count: Some(1),
            end_time: Some(1_900_000_000_000),
            hide_participant_name: Some(true),
        });
        let mut wrapped = wa::message::FutureProofMessage::default();
        wrapped.message = Some(made!(wa::Message { poll_creation_message_v3: Some(poll.clone()).into() })).into();
        for whole in [
            made!(wa::Message { poll_creation_message_v5: Some(poll.clone()).into() }),
            made!(wa::Message { poll_creation_message_v6: Some(poll.clone()).into() }),
            made!(wa::Message { poll_creation_message_v4: Some(wrapped).into() }),
        ] {
            let told = json!(content(&whole));
            assert_eq!(told["options"], json!(["Rice", "Soup"]), "{told:#}");
            assert_eq!((&told["ends_at"], &told["hidden_voters"]), (&json!(1_900_000_000), &json!(true)), "{told:#}");
        }
    }

    #[test]
    fn every_kind_of_tap_says_what_was_chosen() {
        use part::buttons_response_message::Response;
        use part::interactive_response_message::{Body, InteractiveResponseMessage, NativeFlowResponseMessage};
        use part::list_response_message::SingleSelectReply;
        let some = |text: &str| Some(text.to_owned());
        let row = made!(SingleSelectReply { selected_row_id: some("tea") });
        let list = made!(part::ListResponseMessage {
            title: some("Tea"),
            description: some("Hot"),
            single_select_reply: Some(row).into(),
        });
        let button = made!(part::ButtonsResponseMessage {
            selected_button_id: some("tea"),
            response: Some(Response::SelectedDisplayText("Tea".into())),
        });
        let template =
            made!(part::TemplateButtonReplyMessage { selected_id: some("tea"), selected_display_text: some("Tea") });
        let flow = made!(NativeFlowResponseMessage { params_json: some(r#"{"id":"tea"}"#) });
        let modern = made!(part::InteractiveResponseMessage {
            body: Some(made!(Body { text: some("Tea") })).into(),
            interactive_response_message: Some(InteractiveResponseMessage::NativeFlowResponseMessage(Box::new(flow))),
        });
        let told = [
            made!(wa::Message { list_response_message: Some(list).into() }),
            made!(wa::Message { buttons_response_message: Some(button).into() }),
            made!(wa::Message { template_button_reply_message: Some(template).into() }),
            made!(wa::Message { interactive_response_message: Some(modern).into() }),
        ];
        let from: Vec<String> = told
            .iter()
            .map(|m| match content(m) {
                Content::Choice { id, text, from, .. } if id == "tea" && text == "Tea" => from,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(from, ["list", "buttons", "template", "interactive"]);
    }

    #[test]
    fn a_document_above_buttons_and_a_sticker_that_moves_keep_their_file() {
        use part::interactive_message::{Header, InteractiveMessage::NativeFlowMessage, header::Media as Inside};
        use part::template_message::{HydratedFourRowTemplate, hydrated_four_row_template::Title};
        let some = |text: &str| Some(text.to_owned());
        let paper = || {
            let facts = made!(part::DocumentMessage { mimetype: some("application/pdf"), file_name: some("Bill.pdf") });
            Box::new(facts)
        };
        let four = made!(HydratedFourRowTemplate {
            hydrated_content_text: some("Your bill"),
            title: Some(Title::DocumentMessage(paper())),
        });
        let template = made!(part::TemplateMessage { hydrated_template: Some(four).into() });
        let buttons = made!(part::ButtonsMessage {
            content_text: some("Your bill"),
            header: Some(part::buttons_message::Header::DocumentMessage(paper())),
        });
        let modern = made!(part::InteractiveMessage {
            header: Some(made!(Header { media: Some(Inside::DocumentMessage(paper())) })).into(),
            interactive_message: Some(NativeFlowMessage(Box::default())),
        });
        for m in [
            made!(wa::Message { template_message: Some(template).into() }),
            made!(wa::Message { buttons_message: Some(buttons).into() }),
            made!(wa::Message { interactive_message: Some(modern).into() }),
        ] {
            let told = content(&m);
            let file = told.file().unwrap_or_else(|| panic!("{told:?}"));
            assert_eq!((file.name.as_deref(), file.mime.as_deref()), (Some("Bill.pdf"), Some("application/pdf")));
        }

        let sticker = made!(part::StickerMessage {
            mimetype: some("application/was"),
            is_lottie: Some(true),
            png_thumbnail: Some(vec![1, 2, 3]),
        });
        let inside = made!(wa::Message { sticker_message: Some(sticker).into() });
        let wrapper = made!(part::FutureProofMessage { message: Some(inside).into() });
        let told = content(&made!(wa::Message { lottie_sticker_message: Some(wrapper).into() }));
        let Content::Sticker { file } = told else { panic!("{told:?}") };
        let facts = file.facts.unwrap();
        assert!(facts.animated && facts.thumbnail.as_deref() == Some("AQID"));
        assert_eq!(crate::media::extension(file.mime.as_deref().unwrap()), "was");
    }

    #[test]
    fn an_order_and_a_product_on_sale_arrive_whole() {
        let some = |text: &str| Some(text.to_owned());
        let order = made!(part::OrderMessage {
            order_id: some("77"),
            token: some("AR5=="),
            item_count: Some(2),
            total_amount1000: Some(25_000),
            total_currency_code: some("USD"),
            seller_jid: some("6281200000009@s.whatsapp.net"),
            message: some("Please before noon"),
        });
        let told = serde_json::to_value(content(&made!(wa::Message { order_message: Some(order).into() }))).unwrap();
        let whole = serde_json::json!({
            "type": "order", "order": "77", "token": "AR5==", "title": null, "text": "Please before noon", "items": 2,
            "total_1000": 25_000, "currency": "USD", "seller": "6281200000009@s.whatsapp.net",
        });
        assert_eq!(told, whole);

        // A sale price of nothing is a price too.
        for (sent, shown) in [(Some(0), Some(0.0)), (Some(9_990), Some(9.99)), (None, None)] {
            let snapshot = made!(part::product_message::ProductSnapshot {
                product_id: some("7"),
                price_amount1000: Some(12_500),
                sale_price_amount1000: sent,
            });
            let offer = made!(part::ProductMessage { product: Some(snapshot).into() });
            let Content::Product { price, sale_price, .. } =
                content(&made!(wa::Message { product_message: Some(offer).into() }))
            else {
                panic!("not a product");
            };
            assert_eq!((price, sale_price), (Some(12.5), shown));
        }
    }

    #[test]
    fn a_photo_to_be_seen_once_keeps_that_mark() {
        let photo = made!(part::ImageMessage { mimetype: Some("image/jpeg".to_owned()) });
        let inside = made!(wa::Message { image_message: Some(photo).into() });
        let plain = content(&inside);
        assert!(matches!(plain, Content::Image { view_once: false, .. }), "{plain:?}");
        let wrapper = made!(part::FutureProofMessage { message: Some(inside).into() });
        let once = content(&made!(wa::Message { view_once_message_v2: Some(wrapper).into() }));
        assert!(matches!(once, Content::Image { view_once: true, .. }), "{once:?}");
    }

    #[test]
    fn an_answer_of_meta_ai_is_read_as_text() {
        let part = |text: &str| made!(wa::AIRichResponseSubMessage { message_text: Some(text.to_owned()) });
        let answer = made!(wa::AIRichResponseMessage { submessages: vec![part("Tea is a drink."), part("Try it.")] });
        let answer = made!(wa::Message { rich_response_message: MessageField::some(answer) });
        assert_eq!(content(&answer).text(), Some("Tea is a drink.\n\nTry it."));
    }

    #[test]
    fn older_buttons_lists_and_templates_keep_their_words() {
        use part::buttons_message::{Button as Pressed, button::ButtonText};
        use part::list_message::{Row, Section};
        use part::template_message::{Format, HydratedFourRowTemplate, hydrated_four_row_template::Title};
        use wa::hydrated_template_button::{HydratedButton, HydratedURLButton};
        let some = |text: &str| Some(text.to_owned());
        let link = made!(HydratedURLButton { display_text: some("Track"), url: some("https://a.example") });
        let link =
            made!(wa::HydratedTemplateButton { hydrated_button: Some(HydratedButton::UrlButton(Box::new(link))) });
        let four = made!(HydratedFourRowTemplate {
            hydrated_content_text: some("Your code is 123-456."),
            hydrated_footer_text: some("Do not share it"),
            hydrated_buttons: vec![link],
            title: Some(Title::HydratedTitleText("Sign in".into())),
        });
        let template = made!(part::TemplateMessage { format: Some(Format::HydratedFourRowTemplate(Box::new(four))) });
        let told = json!(content(&made!(wa::Message { template_message: Some(template).into() })));
        let button = json!({ "type": "url", "text": "Track", "url": "https://a.example" });
        assert_eq!((&told["type"], &told["text"]), (&json!("buttons"), &json!("Your code is 123-456.")));
        assert_eq!((&told["title"], &told["footer"]), (&json!("Sign in"), &json!("Do not share it")));
        assert_eq!(told["buttons"][0], button);

        let row = made!(Row { title: some("Red"), row_id: some("r") });
        let section = made!(Section { title: some("Colours"), rows: vec![row] });
        let list = made!(part::ListMessage {
            description: some("Which one?"),
            button_text: some("Choose"),
            sections: vec![section],
        });
        let told = json!(content(&made!(wa::Message { list_message: Some(list).into() })));
        assert_eq!((&told["type"], &told["text"]), (&json!("list"), &json!("Which one?")));
        assert_eq!(told["sections"][0]["rows"][0]["id"], "r");

        let text = made!(ButtonText { display_text: some("Yes") });
        let yes = made!(Pressed { button_id: some("yes"), button_text: Some(text).into() });
        let asked = made!(part::ButtonsMessage { content_text: some("Is it right?"), buttons: vec![yes] });
        let told = json!(content(&made!(wa::Message { buttons_message: Some(asked).into() })));
        assert_eq!((&told["text"], &told["buttons"][0]["text"]), (&json!("Is it right?"), &json!("Yes")));
    }
}
