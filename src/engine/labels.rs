//! The labels and lists of WhatsApp Business, as the phone has them.

use std::sync::Arc;

use whatsapp_rust::features::*;
use whatsapp_rust::prelude::*;
use whatsapp_rust::waproto::whatsapp::sync_action_value::label_edit_action::ListType;

use super::actions::{Answer, answer, failed, text};
use crate::core::ApiError;
use crate::ops::types as t;
use crate::ops::whatsapp::LabelSave;

/// Everything the phone has. Right after linking, or after an update, the list may not be here yet: then it is asked for
/// once, because an empty answer would look as if there were no labels.
async fn whole(client: &Arc<Client>) -> Result<ChatLabelsView, ApiError> {
    let view = client.labels().view_all().await.map_err(failed)?;
    if view.is_synced() {
        return Ok(view);
    }
    client.labels().guard().map_err(failed)?.rebuild_if_uninitialized().await.map_err(failed)?;
    let view = client.labels().view_all().await.map_err(failed)?;
    if view.is_synced() {
        return Ok(view);
    }
    let text =
        "The labels are still on their way from the phone. Try again in a minute, with WhatsApp open on the phone.";
    Err(ApiError::new(503, "WA_SYNCING", text))
}

fn kind(l: &ChatLabel) -> &'static str {
    match l.list_type_enum() {
        _ if l.is_custom() => "custom",
        Some(ListType::UNREAD) => "unread",
        Some(ListType::GROUPS) => "groups",
        Some(ListType::FAVORITES) => "favorites",
        None | Some(ListType::NONE | ListType::PREDEFINED) if l.predefined_id.is_some() => "predefined",
        _ => "other",
    }
}

fn labels(view: &ChatLabelsView) -> Vec<t::Label> {
    let one = |l: &ChatLabel| t::Label {
        id: l.id.clone(),
        name: l.name.clone(),
        color: l.color,
        kind: kind(l).into(),
        order: l.order_index,
        chats: view.memberships.iter().filter(|m| m.label_id == l.id).map(|m| text(&m.chat_jid)).collect(),
    };
    view.labels.iter().map(one).collect()
}

pub(super) async fn list(client: &Arc<Client>) -> Answer {
    answer(labels(&whole(client).await?))
}

/// The label as it goes back to the phone. What nobody asked to change stays: its place in the list, and what kind it is.
fn changed(view: ChatLabelsView, a: LabelSave) -> ChatLabel {
    let old = view.labels.into_iter().find(|l| l.id == a.label);
    let mut label = old.unwrap_or_else(|| {
        let mut new = ChatLabel::custom(a.label, "");
        new.color = Some(0);
        new
    });
    label.name = a.name;
    label.color = a.color.or(label.color);
    label
}

pub(super) async fn save(client: &Arc<Client>, a: LabelSave) -> Answer {
    let label = changed(whole(client).await?, a);
    client.labels().write_label(&label).await.map_err(failed)?;
    answer(crate::ops::DONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_label_is_there_and_a_new_name_keeps_the_rest() {
        let made = |id: &str, name: &str, kind: Option<i32>, predefined: Option<i32>| {
            let mut l = ChatLabel::new(id, name);
            (l.list_type, l.predefined_id, l.color, l.order_index) = (kind, predefined, Some(3), Some(7));
            l
        };
        let view = ChatLabelsView::new(
            ChatLabelsSyncState::Synced { version: 4 },
            vec![
                made("1", "New customer", None, Some(1)),
                made("2", "Favorites", Some(ListType::FAVORITES as i32), None),
                made("9", "Garden", Some(ListType::CUSTOM as i32), None),
            ],
            vec![ChatLabelMembership::new("1", "6281200000001@s.whatsapp.net".parse().unwrap())],
        );
        let all = labels(&view);
        let kinds: Vec<_> = all.iter().map(|l| (l.name.as_str(), l.kind.as_str(), l.order)).collect();
        assert_eq!(
            kinds,
            [
                ("New customer", "predefined", Some(7)),
                ("Favorites", "favorites", Some(7)),
                ("Garden", "custom", Some(7))
            ]
        );
        assert_eq!(all[0].chats, ["6281200000001@s.whatsapp.net"]);
        let save = |id: &str, color| LabelSave { label: id.into(), name: "Lawn".into(), color };
        let same = changed(view.clone(), save("1", None));
        assert_eq!(
            (same.name.as_str(), same.color, same.predefined_id, same.order_index),
            ("Lawn", Some(3), Some(1), Some(7))
        );
        assert_eq!(changed(view.clone(), save("9", Some(5))).color, Some(5));
        let new = changed(view, save("12", None));
        assert!(new.is_custom() && new.is_active == Some(true) && new.color == Some(0));
    }
}
