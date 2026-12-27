//! Questions about groups that take more than one step on a linked device.

use std::sync::Arc;

use whatsapp_rust::features::*;
use whatsapp_rust::prelude::*;
use whatsapp_rust::wacore::iq::groups as wire;
use whatsapp_rust::wacore::types::message::AddressingMode;
use whatsapp_rust::{Jid, wacore_binary::JidExt};

use super::Outgoing;
use super::actions::{Answer, answer, code_of, failed, group, jid, jids, overview, text};
use crate::content::Content;
use crate::groups::chosen;
use crate::ops::types::{self as t, Address};
use crate::ops::whatsapp::{GroupCreate, GroupDescribe, GroupList};

/// WhatsApp leaves the members of very large groups out of an answer about many. So many are asked for one by one.
const ONE_BY_ONE: usize = 20;

pub(super) async fn list(client: &Arc<Client>, mut a: GroupList) -> Answer {
    let groups = client.groups();
    let list = groups.list_participating().await.map_err(failed)?;
    let mut all: Vec<_> = list.iter().map(overview).collect();
    let person = a.member.take();
    if person.is_none() {
        all = chosen(all, &a, &[]);
    }
    if a.details || person.is_some() {
        let ids: Vec<Jid> = all.iter().filter_map(|g| g.id.parse().ok()).collect();
        match groups.fetch_metadata_batch(&ids).await {
            Ok(found) => {
                for id in fill(&mut all, found).iter().take(ONE_BY_ONE) {
                    if let Ok(full) = groups.fetch_metadata(id).await {
                        fill(&mut all, vec![GroupMetadataResult::Found(Box::new(full))]);
                    }
                }
            }
            // Without the members nobody can say where a person is.
            Err(e) if person.is_some() => return Err(failed(e)),
            Err(e) => {
                tracing::info!("the details of the groups did not come: {e}");
                all.iter_mut().for_each(|g| g.incomplete = true);
            }
        }
    }
    if let Some(person) = person {
        all = chosen(all, &a, &both_ids(client, &person).await?);
        if !a.details {
            all.iter_mut().for_each(|g| g.participants.clear());
        }
    }
    answer(all)
}

/// Puts the details in the place of the short entries. Gives back the groups that WhatsApp left the members out of.
fn fill(all: &mut [t::Group], found: Vec<GroupMetadataResult>) -> Vec<Jid> {
    let mut left_out = Vec::new();
    for one in found {
        let (id, full, count) = match one {
            GroupMetadataResult::Found(full) => (text(&full.id), Some(group(&full)), None),
            GroupMetadataResult::Truncated { id, participant_count } => {
                left_out.push(id.clone());
                (text(&id), None, Some(participant_count as _))
            }
            GroupMetadataResult::Forbidden(id) | GroupMetadataResult::NotFound(id) => (text(&id), None, None),
            // A new kind of answer has no group to show, and the short entry stays.
            _ => continue,
        };
        let Some(place) = all.iter_mut().find(|g| g.id == id) else { continue };
        match full {
            Some(full) => *place = full,
            None => {
                place.incomplete = true;
                place.participant_count = count.or(place.participant_count);
            }
        }
    }
    left_out
}

/// A person under the phone number and under the hidden id, as far as both are known.
async fn both_ids(client: &Client, person: &Address) -> Result<Vec<String>, crate::core::ApiError> {
    let id = jid(&person.0)?;
    let known = client.get_lid_pn_entry(&id).await.ok().flatten();
    let other = known.map(|e| if id.is_lid() { text(Jid::pn(&*e.phone_number)) } else { text(Jid::lid(&*e.lid)) });
    Ok([person.0.clone()].into_iter().chain(other).collect())
}

pub(super) async fn create(client: &Arc<Client>, a: GroupCreate) -> Answer {
    let asked = jids(&a.participants)?;
    let people = asked.iter().cloned().map(wire::GroupParticipantOptions::new).collect();
    let mut options = wire::GroupCreateOptions::new(a.name).with_participants(people);
    options.ephemeral_expiration = a.disappearing_seconds;
    options.linked_parent = a.community.map(|c| jid(&c.0)).transpose()?;
    options.description = a.description.map(wire::GroupDescription::new).transpose().map_err(failed)?;
    let mut made = client.groups().create_group(options).await.map_err(failed)?.metadata;
    let not_added = refused(&mut made, &asked);
    answer(t::Group { not_added, ..group(&made) })
}

/// Takes the people who were not let in out of the members of a new group.
fn refused(made: &mut GroupMetadata, asked: &[Jid]) -> Vec<t::Change> {
    let mut out = Vec::new();
    made.participants.retain(|p| {
        let Some(why) = p.details.as_ref().and_then(|d| d.error.as_ref()) else { return true };
        let invite = p.details.as_ref().and_then(|d| d.add_request.as_ref());
        out.push(t::Change {
            id: text(p.phone_number.as_ref().unwrap_or(&p.jid)),
            ok: false,
            error: Some(why.to_string()),
            invite_code: invite.map(|i| i.code.clone()),
            invite_expires_at: invite.map(|i| i.expiration),
        });
        false
    });
    // One is this number itself. Only when somebody is missing without a word it is worth looking for who it is: WhatsApp
    // writes some numbers in another way than people do.
    if made.participants.len() + out.len() <= asked.len() {
        let named = |id: &Jid| {
            let same = |other: Option<&Jid>| other.is_some_and(|o| o.user == id.user);
            made.participants
                .iter()
                .any(|p| same(Some(&p.jid)) || same(p.phone_number.as_ref()) || same(p.lid.as_ref()))
                || out.iter().any(|c| c.id == text(id))
        };
        let silent: Vec<_> = asked.iter().filter(|id| !named(id)).map(text).collect();
        out.extend(silent.into_iter().map(|id| t::Change {
            id,
            ok: false,
            error: None,
            invite_code: None,
            invite_expires_at: None,
        }));
    }
    out
}

pub(super) async fn preview(client: &Arc<Client>, invite: &str) -> Answer {
    let code = code_of(invite);
    let found = client.groups().get_invite_info(code).await.map_err(failed)?;
    let ask = ProfilePictureRequest::new(ProfilePictureTarget::Group(&found.id), ProfilePictureType::Preview);
    // Some groups have no picture or hide it. Nobody should miss the rest for that.
    let picture_url = match client.pictures().lookup(ask.invite(Some(code))).await {
        Ok(ProfilePictureLookup::Found(p)) => Some(p.url),
        _ => None,
    };
    answer(t::Group { picture_url, ..group(&found) })
}

/// WhatsApp takes a new description only for the one it replaces. When somebody else was faster, it is read once more.
pub(super) async fn describe(client: &Arc<Client>, a: GroupDescribe) -> Answer {
    let (id, words) = (jid(&a.group.0)?, Some(a.description).filter(|d| !d.is_empty()));
    let words = words.map(wire::GroupDescription::new).transpose().map_err(failed)?;
    let groups = client.groups();
    let set = || groups.set_description(id.clone(), words.clone(), PreviousDescription::Resolve);
    let mut result = set().await;
    if matches!(result, Err(GroupError::DescriptionConflict)) {
        result = set().await;
    }
    result.map_err(failed)?;
    answer(crate::ops::DONE)
}

/// In a group that hides phone numbers people are known by their hidden id, and a mention only works under that one.
/// Gives back each number that has another name there.
pub(super) async fn hidden(client: &Client, chat: &str, mentions: &[Address]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let numbers: Vec<Jid> = mentions.iter().filter_map(|m| m.0.parse().ok()).filter(|id: &Jid| id.is_pn()).collect();
    let Some(group) = chat.parse::<Jid>().ok().filter(|id| id.is_group() && !numbers.is_empty()) else { return out };
    if client.groups().routing_info(&group).await.is_ok_and(|g| g.addressing_mode == AddressingMode::Lid) {
        for id in numbers {
            if let Ok(Some(entry)) = client.get_lid_pn_entry(&id).await {
                out.push((id.user.to_string(), entry.lid.to_string()));
            }
        }
    }
    out
}

/// Writes the hidden ids where the numbers stood.
pub(super) fn renamed(words: &str, names: &[(String, String)]) -> String {
    let mut out = String::with_capacity(words.len());
    let mut rest = words;
    while let Some(at) = rest.find('@') {
        let (before, after) = rest.split_at(at + 1);
        out.push_str(before);
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        let (number, end) = after.split_at(digits);
        out.push_str(names.iter().find(|(n, _)| n == number).map_or(number, |(_, lid)| lid));
        rest = end;
    }
    out + rest
}

pub(super) fn rename_mentions(mentions: &mut [Address], names: &[(String, String)]) {
    for one in mentions {
        let number = one.0.split('@').next().unwrap_or_default();
        if let Some((_, lid)) = names.iter().find(|(n, _)| n == number) {
            *one = Address(format!("{lid}@lid"));
        }
    }
}

/// The same message for a group that hides phone numbers. Nothing when it can go out as it is.
pub(super) async fn for_hidden(client: &Client, message: &Outgoing) -> Option<Outgoing> {
    let names = hidden(client, &message.chat, &message.extras.mentions).await;
    if names.is_empty() {
        return None;
    }
    let mut message = message.clone();
    rename_mentions(&mut message.extras.mentions, &names);
    let words = serde_json::to_string(&message.content).ok()?;
    let mut content = serde_json::from_str::<Content>(&renamed(&words, &names)).ok()?;
    // Where a file lies on this disk is not part of the words.
    for (new, old) in content.files().into_iter().zip(message.content.files()) {
        new.file = old.file.take();
    }
    message.content = content;
    Some(message)
}

#[cfg(test)]
mod tests {
    use whatsapp_rust::wacore::protocol::ProtocolNode;
    use whatsapp_rust::wacore_binary::Node;
    use whatsapp_rust::wacore_binary::builder::NodeBuilder;

    use super::*;

    fn id(text: &str) -> Jid {
        text.parse().unwrap()
    }

    fn told(attrs: NodeBuilder, people: Vec<Node>) -> GroupMetadata {
        let node = attrs.children(people).build();
        wire::GroupMetadataResponse::try_from_node_ref(&node.as_node_ref()).unwrap().into()
    }

    fn member(jid: &str) -> NodeBuilder {
        NodeBuilder::new("participant").attr("jid", id(jid))
    }

    fn new_group(name: &str, user: &str) -> NodeBuilder {
        NodeBuilder::new("group").attr("id", user).attr("subject", name).attr("creation", "1800000000")
    }

    #[test]
    fn a_new_group_names_whoever_was_not_let_in() {
        let invite = NodeBuilder::new("add_request").attr("code", "Zx9").attr("expiration", "1800000000").build();
        let mut made = told(
            new_group("Team", "120363000000000001"),
            vec![
                member("6281200000000@s.whatsapp.net").attr("type", "superadmin").build(),
                member("6281200000001@s.whatsapp.net").build(),
                member("77@lid")
                    .attr("phone_number", id("6281200000403@s.whatsapp.net"))
                    .attr("error", "403")
                    .children([invite])
                    .build(),
            ],
        );
        let asked = ["6281200000001", "6281200000403", "6281200000404"].map(|n| id(&format!("{n}@s.whatsapp.net")));
        let out = refused(&mut made, &asked);
        assert_eq!(made.participants.len(), 2, "the refused person is no member");
        assert_eq!((out[0].id.as_str(), out[0].error.as_deref()), ("6281200000403@s.whatsapp.net", Some("403")));
        assert_eq!((out[0].invite_code.as_deref(), out[0].invite_expires_at), (Some("Zx9"), Some(1_800_000_000)));
        // WhatsApp said nothing at all about the third one.
        assert_eq!((out[1].id.as_str(), out[1].error.as_deref()), ("6281200000404@s.whatsapp.net", None));
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn a_number_that_whatsapp_writes_differently_is_not_called_missing() {
        // Brazil and Mexico: WhatsApp drops or adds a digit.
        let mut made = told(
            new_group("Team", "120363000000000001"),
            vec![member("6281200000000@s.whatsapp.net").build(), member("551187654321@s.whatsapp.net").build()],
        );
        assert!(refused(&mut made, &[id("5511987654321@s.whatsapp.net")]).is_empty());
    }

    #[test]
    fn a_list_keeps_the_groups_whose_details_did_not_come() {
        let short = |n: u32| t::Group { id: format!("{n}@g.us"), name: Some(format!("G{n}")), ..t::Group::default() };
        let mut all: Vec<_> = (1..=4).map(short).collect();
        let full = told(
            new_group("G1", "1").attr("creator", id("6281200000000@s.whatsapp.net")),
            vec![
                member("77@lid").attr("phone_number", id("6281200000001@s.whatsapp.net")).attr("type", "admin").build(),
                member("78@lid").attr("participant_label", "Support").build(),
            ],
        );
        let left_out = fill(
            &mut all,
            vec![
                GroupMetadataResult::NotFound(id("4@g.us")),
                GroupMetadataResult::Truncated { id: id("2@g.us"), participant_count: 1800 },
                GroupMetadataResult::Forbidden(id("3@g.us")),
                GroupMetadataResult::Found(Box::new(full)),
            ],
        );
        assert_eq!(left_out, [id("2@g.us")]);
        assert_eq!(all.iter().map(|g| g.incomplete).collect::<Vec<_>>(), [false, true, true, true]);
        assert_eq!(all.iter().map(|g| g.name.as_deref().unwrap()).collect::<Vec<_>>(), ["G1", "G2", "G3", "G4"]);
        assert_eq!(all[1].participant_count, Some(1800));
        let people = &all[0].participants;
        assert_eq!(
            (people[0].role.as_str(), people[0].phone.as_deref()),
            ("admin", Some("6281200000001@s.whatsapp.net"))
        );
        assert_eq!(people[1].label.as_deref(), Some("Support"));
        assert_eq!(all[0].owner.as_deref(), Some("6281200000000@s.whatsapp.net"));
    }

    #[test]
    fn a_mention_takes_the_hidden_id_in_a_group_that_hides_numbers() {
        let names = [("6281200000001".to_owned(), "77".to_owned())];
        let words = "Hi @6281200000001, @62812000000019 and me@6281200000001.example ok!";
        assert_eq!(renamed(words, &names), "Hi @77, @62812000000019 and me@77.example ok!");
        let mut people =
            vec![Address("6281200000001@s.whatsapp.net".into()), Address("6281200000002@s.whatsapp.net".into())];
        rename_mentions(&mut people, &names);
        assert_eq!((people[0].0.as_str(), people[1].0.as_str()), ("77@lid", "6281200000002@s.whatsapp.net"));
    }
}
