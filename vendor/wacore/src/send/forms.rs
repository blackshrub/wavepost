//! The form of a message with a copy button that a phone shows. A phone hides a message that has the plain button in it,
//! while a linked computer shows only that one, so each gets its own.

use waproto::whatsapp as wa;

const COPY: &str = "cta_copy";

/// The form for a phone, or nothing when both see the same one.
pub fn for_phone(message: &wa::Message) -> Option<wa::Message> {
    if let Some(inner) = message.device_sent_message.as_option().and_then(|sent| sent.message.as_option()) {
        let mut out = message.clone();
        let sent = out.device_sent_message.as_option_mut()?;
        sent.message = Some(for_phone(inner)?).into();
        return Some(out);
    }
    use wa::message::interactive_message::InteractiveMessage::NativeFlowMessage;
    let asked = message.interactive_message.as_option()?;
    let Some(NativeFlowMessage(flow)) = &asked.interactive_message else { return None };
    let place = flow.buttons.iter().position(|b| b.name.as_deref() == Some(COPY))?;
    let has_file = asked.header.as_option().is_some_and(|h| h.media.is_some());
    if has_file || flow.message_params_json.as_deref().is_some_and(|p| !p.is_empty()) {
        let mut inner = message.clone();
        let about = std::mem::take(&mut inner.message_context_info);
        let mut around = wa::message::FutureProofMessage::default();
        around.message = Some(inner).into();
        let mut out = wa::Message::default();
        out.document_with_caption_message = Some(around).into();
        out.message_context_info = about;
        return Some(out);
    }
    let params: serde_json::Value =
        serde_json::from_str(flow.buttons[place].button_params_json.as_deref()?).ok()?;
    let code = params["copy_code"].as_str()?;
    let offer = serde_json::json!({ "limited_time_offer": {
        "text": params["display_text"].as_str().unwrap_or(code), "url": "", "copy_code": code } });
    let mut out = message.clone();
    let shown = out.interactive_message.as_option_mut()?;
    if let Some(NativeFlowMessage(flow)) = &mut shown.interactive_message {
        flow.buttons.remove(place);
        flow.message_params_json = Some(offer.to_string());
    }
    Some(out)
}
