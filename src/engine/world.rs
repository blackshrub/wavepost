//! The WhatsApp of the engine without WhatsApp: groups, channels, labels and blocks that remember what was done.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Value, json};

use crate::core::{ApiError, now};
use crate::ops::types::Presence;
use crate::ops::types::*;
use crate::ops::whatsapp::{Action, ChannelLiveFor, RawMessage, ReportSpam};
use crate::ops::{DONE, Done};

#[derive(Default)]
pub struct World {
    /// What other people saw this number type, and in which chat.
    pub typing: Vec<(String, Typing)>,
    /// The people this number reported, each with the message that was the proof.
    pub reported: Vec<ReportSpam>,
    /// Each turn of a camera in a call, as the other phone heard of it.
    pub turned: Vec<u8>,
    /// Every time a number showed itself as online or offline.
    pub presence: Vec<(String, bool)>,
    /// A new group is not there afterwards.
    pub loses: bool,
    next: u64,
    pub groups: BTreeMap<String, Group>,
    invites: BTreeMap<String, String>,
    channels: BTreeMap<String, Channel>,
    pub labels: BTreeMap<String, Label>,
    blocked: BTreeMap<String, u64>,
    pub pictures: BTreeMap<String, String>,
    privacy: Privacy,
    pub new_chats: NewChatLimit,
    business: Business,
    /// What this number sells, and whether people can put it in a cart.
    products: Vec<Product>,
    collections: Vec<Collection>,
    pub cart: Option<bool>,
    /// How many things of the catalog this number made.
    made: usize,
    /// The calls this number declined.
    pub declined: Vec<String>,
    /// The messages this number deleted for itself.
    pub deleted: Vec<String>,
}

fn mug() -> Product {
    Product {
        id: "P1".into(),
        name: Some("Mug".into()),
        price: Some(Price { amount_1000: 12_500, currency: Some("USD".into()) }),
        in_stock: Some(true),
        ..Product::default()
    }
}

type Answer = Result<Value, ApiError>;

fn answer(value: impl Serialize) -> Answer {
    Ok(serde_json::to_value(value).expect("an answer is plain data"))
}

fn unknown(what: &str) -> ApiError {
    ApiError::new(404, "WA_NOT_FOUND", format!("WhatsApp does not know this {what}."))
}

fn person(id: &str, role: &str) -> Participant {
    Participant { id: id.into(), phone: Some(id.into()), lid: None, username: None, role: role.into(), label: None }
}

fn hides(id: &str) -> bool {
    id.split('@').next().is_some_and(|n| n.ends_with("403"))
}

fn code(link: &str) -> &str {
    link.rsplit('/').next().unwrap_or(link)
}

impl World {
    fn id(&mut self, server: &str) -> String {
        self.next += 1;
        format!("1203630000000{:05}@{server}", self.next)
    }

    fn group(&mut self, id: &Address) -> Result<&mut Group, ApiError> {
        self.groups.get_mut(&id.0).ok_or_else(|| unknown("group"))
    }

    fn channel(&mut self, id: &Address) -> Result<&mut Channel, ApiError> {
        self.channels.get_mut(&id.0).ok_or_else(|| unknown("channel"))
    }

    /// Numbers that end in 403 hide behind their privacy settings, like real people do.
    fn change(
        &mut self,
        group: &Address,
        people: &[Address],
        mut each: impl FnMut(&mut Group, &str) -> bool,
    ) -> Answer {
        let group = self.group(group)?;
        let one = |p: &Address| {
            let hidden = hides(&p.0);
            let ok = !hidden && each(group, &p.0);
            Change {
                id: p.0.clone(),
                ok,
                error: (!ok).then(|| if hidden { "403" } else { "404" }.into()),
                invite_code: hidden.then(|| "DEMOINVITE".into()),
                invite_expires_at: hidden.then(|| now() as u64 + 259_200),
            }
        };
        let list: Vec<Change> = people.iter().map(one).collect();
        group.participant_count = Some(group.participants.len() as u32);
        answer(list)
    }

    fn role(&mut self, group: &Address, people: &[Address], role: &str) -> Answer {
        self.change(group, people, |g, id| {
            g.participants.iter_mut().find(|p| p.id == id).map(|p| p.role = role.into()).is_some()
        })
    }

    fn create(
        &mut self,
        me: &str,
        name: String,
        description: Option<String>,
        people: &[Address],
        community: bool,
    ) -> Group {
        let id = self.id("g.us");
        let mut participants = vec![person(me, "owner")];
        participants.extend(people.iter().map(|p| person(&p.0, "member")));
        let group = Group {
            id: id.clone(),
            name: Some(name),
            description,
            owner: Some(me.into()),
            created_at: Some(now() as u64),
            participant_count: Some(participants.len() as u32),
            participants,
            settings: Some(GroupState::default()),
            is_community: community,
            named_at: Some(now() as u64),
            creator_country: Some("ID".into()),
            ..Group::default()
        };
        self.invites.insert(id.clone(), format!("DEMO{:08}", self.next));
        self.groups.insert(id, group.clone());
        group
    }

    fn by_invite(&self, invite: &str) -> Result<&Group, ApiError> {
        let found = self.invites.iter().find(|(_, c)| *c == code(invite));
        found.and_then(|(id, _)| self.groups.get(id)).ok_or_else(|| unknown("invite link"))
    }

    fn picture(&self, id: &str) -> Answer {
        let file = self.pictures.get(id).cloned();
        let reason = file.is_none().then(|| if hides(id) { "hidden" } else { "none" }.to_owned());
        answer(Picture { url: file.as_ref().map(|f| format!("https://example.com/{f}.jpg")), id: file, reason })
    }

    pub fn act(&mut self, me: &str, action: Action) -> Answer {
        use Action as A;
        let brief = |g: &Group| Group { participants: Vec::new(), ..g.clone() };
        let done: Result<Done, ApiError> = match action {
            A::GroupList(a) => {
                let view = |g: &Group| if a.details { g.clone() } else { brief(g) };
                let who: Vec<String> = a.member.iter().map(|m| m.0.clone()).collect();
                let all = self.groups.values().filter(|g| !g.is_community).cloned().collect();
                return answer(crate::groups::chosen(all, &a, &who).iter().map(view).collect::<Vec<_>>());
            }
            A::GroupCreate(a) => {
                let (hidden, open): (Vec<_>, Vec<_>) = a.participants.into_iter().partition(|p| hides(&p.0));
                let mut group = self.create(me, a.name, a.description, &open, false);
                group.community = a.community.map(|c| c.0);
                group.settings.get_or_insert_default().disappearing_seconds = a.disappearing_seconds;
                self.groups.insert(group.id.clone(), group.clone());
                if self.loses {
                    self.groups.remove(&group.id);
                    return answer(group);
                }
                let not_added = self.change(&Address(group.id.clone()), &hidden, |_, _| true)?;
                group.not_added = serde_json::from_value(not_added).unwrap_or_default();
                return answer(group);
            }
            A::GroupGet(a) => return answer(self.group(&a.group)?),
            A::GroupPreview(a) => {
                let group = self.by_invite(&a.invite).map(brief)?;
                let file = self.pictures.get(&group.id);
                let picture_url = file.map(|f| format!("https://example.com/{f}.jpg"));
                return answer(Group { picture_url, ..group });
            }
            A::GroupJoin(a) => return answer(Joined { group: self.by_invite(&a.invite)?.id.clone(), waiting: false }),
            A::GroupJoinPrivate(a) => return answer(Joined { group: self.group(&a.group)?.id.clone(), waiting: true }),
            A::GroupLeave(a) => self.groups.remove(&a.group.0).map(|_| DONE).ok_or_else(|| unknown("group")),
            A::GroupRename(a) => self.group(&a.group).map(|g| g.name = Some(a.name)).map(|()| DONE),
            A::GroupDescribe(a) => self
                .group(&a.group)
                .map(|g| {
                    g.description = Some(a.description).filter(|d| !d.is_empty());
                    g.described_at = Some(now() as u64);
                })
                .map(|()| DONE),
            A::GroupPicture(a) => return self.picture(&a.group.0),
            A::GroupSetPicture(a) => {
                self.group(&a.group)?;
                self.pictures.insert(a.group.0, a.picture.id.unwrap_or_default());
                Ok(DONE)
            }
            A::GroupRemovePicture(a) => {
                self.pictures.remove(&a.group.0);
                Ok(DONE)
            }
            A::GroupAdd(a) => {
                return self.change(&a.group, &a.participants, |g, id| {
                    g.participants.push(person(id, "member"));
                    true
                });
            }
            A::GroupRemove(a) => {
                return self.change(&a.group, &a.participants, |g, id| {
                    let before = g.participants.len();
                    g.participants.retain(|p| p.id != id);
                    g.participants.len() < before
                });
            }
            A::CommunityPromote(a) => return self.role(&a.community, &a.participants, "admin"),
            A::CommunityDemote(a) => return self.role(&a.community, &a.participants, "member"),
            A::GroupPromote(a) => return self.role(&a.group, &a.participants, "admin"),
            A::GroupDemote(a) => return self.role(&a.group, &a.participants, "member"),
            A::GroupRequests(a) => {
                self.group(&a.group)?;
                return answer([JoinRequest {
                    id: "447700900301@s.whatsapp.net".into(),
                    requested_at: Some(now() as u64),
                }]);
            }
            A::GroupApprove(a) => {
                return self.change(&a.group, &a.participants, |g, id| {
                    g.participants.push(person(id, "member"));
                    true
                });
            }
            A::GroupReject(a) => return self.change(&a.group, &a.participants, |_, _| true),
            A::GroupInvite(a) => {
                let code = self.invites.get(&a.group.0).ok_or_else(|| unknown("group"))?;
                return answer(Invite { link: format!("https://chat.whatsapp.com/{code}") });
            }
            A::GroupResetInvite(a) => {
                self.group(&a.group)?;
                self.next += 1;
                let code = format!("DEMO{:08}", self.next);
                self.invites.insert(a.group.0, code.clone());
                return answer(Invite { link: format!("https://chat.whatsapp.com/{code}") });
            }
            A::GroupSettings(a) => self.group(&a.group).map(|g| {
                let s = g.settings.get_or_insert_default();
                s.only_admins_send = a.only_admins_send.unwrap_or(s.only_admins_send);
                s.only_admins_edit = a.only_admins_edit.unwrap_or(s.only_admins_edit);
                s.approve_members = a.approve_members.unwrap_or(s.approve_members);
                s.members_can_add = a.members_can_add.or(s.members_can_add);
                s.members_can_share_link = a.members_can_share_link.or(s.members_can_share_link);
                s.disappearing_seconds = a.disappearing_seconds.or(s.disappearing_seconds);
                DONE
            }),
            A::GroupMemberLabel(a) => self.group(&a.group).map(|g| {
                let own = g.participants.iter_mut().find(|p| p.id == me);
                own.into_iter().for_each(|p| p.label = Some(a.label.clone()).filter(|l| !l.is_empty()));
                DONE
            }),
            A::GroupReports(a) => {
                self.group(&a.group)?;
                return answer(Vec::<Report>::new());
            }
            A::GroupReport(a) => self.group(&a.group).map(|_| DONE),

            A::CommunityList(_) => {
                return answer(self.groups.values().filter(|g| g.is_community).map(brief).collect::<Vec<_>>());
            }
            A::CommunityCreate(a) => {
                let community = self.create(me, a.name.clone(), a.description, &[], true);
                let place = self.create(me, a.name, None, &[], false).id;
                if let Some(place) = self.groups.get_mut(&place) {
                    (place.community, place.is_announcement_group) = (Some(community.id.clone()), true);
                }
                return answer(community);
            }
            A::CommunityClose(a) => {
                self.groups.remove(&a.community.0).ok_or_else(|| unknown("community"))?;
                self.groups
                    .values_mut()
                    .filter(|g| g.community.as_ref() == Some(&a.community.0))
                    .for_each(|g| g.community = None);
                Ok(DONE)
            }
            A::CommunityGroups(a) => {
                self.group(&a.community)?;
                let inside = self.groups.values().filter(|g| g.community.as_ref() == Some(&a.community.0));
                return answer(inside.map(brief).collect::<Vec<_>>());
            }
            A::CommunityLink(a) => {
                self.group(&a.community)?;
                let (mut groups, mut failed) = (Vec::new(), Vec::new());
                for id in a.groups {
                    match self.groups.get_mut(&id.0) {
                        Some(g) => {
                            g.community = Some(a.community.0.clone());
                            groups.push(id.0);
                        }
                        None => failed.push(id.0),
                    }
                }
                return answer(Linked { groups, failed });
            }
            A::CommunityUnlink(a) => {
                let inside = |g: &&mut Group| g.community.as_ref() == Some(&a.community.0);
                let (mut groups, mut failed) = (Vec::new(), Vec::new());
                for id in a.groups {
                    match self.groups.get_mut(&id.0).filter(inside) {
                        Some(g) => {
                            g.community = None;
                            groups.push(id.0);
                        }
                        None => failed.push(id.0),
                    }
                }
                return answer(Linked { groups, failed });
            }
            A::CommunityJoinGroup(a) => return answer(self.group(&a.group)?),
            A::CommunityParticipants(a) => {
                let mut people = self.group(&a.community)?.participants.clone();
                let inside = self.groups.values().filter(|g| g.community.as_ref() == Some(&a.community.0));
                for one in inside.flat_map(|g| g.participants.clone()) {
                    if !people.iter().any(|p| p.id == one.id) {
                        people.push(one);
                    }
                }
                return answer(people);
            }
            A::CommunityAdd(a) => {
                return self.change(&a.community, &a.participants, |g, id| {
                    g.participants.push(person(id, "member"));
                    true
                });
            }
            A::CommunityRemove(a) => {
                return self.change(&a.community, &a.participants, |g, id| {
                    g.participants.retain(|p| p.id != id);
                    true
                });
            }

            A::ContactCheck(a) => {
                let one = |p: Address| {
                    let digits = p.0.split('@').next().unwrap_or_default();
                    // Of the numbers with two forms, those that end in 31 are known by the short one.
                    let other =
                        crate::numbers::other_form(digits).filter(|n| digits.ends_with("31") && n.len() < digits.len());
                    let id = other.map_or(p.0.clone(), |n| format!("{n}@s.whatsapp.net"));
                    Checked {
                        on_whatsapp: !digits.ends_with("404"),
                        phone: Some(id.clone()),
                        id,
                        lid: None,
                        is_business: false,
                        business_name: None,
                        verified_level: None,
                        username: None,
                    }
                };
                return answer(a.phones.into_iter().map(one).collect::<Vec<_>>());
            }
            A::ContactInfo(a) => {
                return answer(Person {
                    phone: Some(a.contact.0.clone()),
                    id: a.contact.0,
                    lid: Some("1000012345678@lid".into()),
                    username: None,
                    about: Some("Available".into()),
                    picture_id: Some("1".into()),
                    is_business: true,
                    business_name: Some("Demo Bakery".into()),
                    verified_level: Some("high".into()),
                    devices: 1,
                    device_numbers: vec![0],
                });
            }
            A::ContactPicture(a) => return self.picture(&a.contact.0),
            A::ContactByUsername(a) => {
                let name = a.username.trim_start_matches('@');
                let needs_key = name == "guarded" && a.key.is_none();
                let found = name == "demo" || (name == "guarded" && !needs_key);
                let id = found.then(|| "447700900302@s.whatsapp.net".to_owned());
                return answer(Found { found, needs_key, phone: id.clone(), id, is_business: false });
            }
            A::ContactBlocked(_) => {
                let one = |(id, at): (&String, &u64)| Blocked { id: id.clone(), blocked_at: Some(*at) };
                return answer(self.blocked.iter().map(one).collect::<Vec<_>>());
            }
            A::ContactBlock(a) => {
                self.blocked.insert(a.contact.0, now() as u64);
                Ok(DONE)
            }
            A::ContactUnblock(a) => {
                self.blocked.remove(&a.contact.0);
                Ok(DONE)
            }
            A::ProfileSetPicture(a) => {
                self.pictures.insert(me.into(), a.picture.id.unwrap_or_default());
                Ok(DONE)
            }
            A::ProfilePresence(a) => {
                self.presence.push((me.into(), matches!(a.presence, Presence::Online)));
                Ok(DONE)
            }
            A::ProfileRemovePicture(_) => {
                self.pictures.remove(me);
                Ok(DONE)
            }

            A::ChannelList(_) => return answer(self.channels.values().collect::<Vec<_>>()),
            A::ChannelCreate(a) => {
                let id = self.id("newsletter");
                let channel = Channel {
                    id: id.clone(),
                    name: a.name,
                    description: a.description,
                    followers: Some(1),
                    verified: false,
                    state: "active".into(),
                    picture_url: None,
                    link: Some(format!("https://whatsapp.com/channel/DEMO{:08}", self.next)),
                    role: Some("owner".into()),
                    created_at: Some(now() as u64),
                    muted: Some(false),
                };
                self.channels.insert(id, channel.clone());
                return answer(channel);
            }
            A::ChannelGet(a) => return answer(self.channel(&a.channel)?),
            A::ChannelPreview(a) => {
                let same = |c: &&Channel| c.link.as_deref().map(code) == Some(code(&a.invite));
                return answer(self.channels.values().find(same).ok_or_else(|| unknown("channel link"))?);
            }
            A::ChannelUpdate(a) => {
                let channel = self.channel(&a.channel)?;
                channel.name = a.name.unwrap_or(std::mem::take(&mut channel.name));
                channel.description = a.description.or(channel.description.take());
                return answer(channel);
            }
            A::ChannelDelete(a) => self.channels.remove(&a.channel.0).map(|_| DONE).ok_or_else(|| unknown("channel")),
            A::ChannelSetPicture(a) => {
                let channel = self.channel(&a.channel)?;
                channel.picture_url = a.picture.id.map(|id| format!("https://example.com/{id}.jpg"));
                return answer(channel);
            }
            A::ChannelRemovePicture(a) => {
                let channel = self.channel(&a.channel)?;
                channel.picture_url = None;
                return answer(channel);
            }
            A::ChannelFollow(a) => return answer(self.channel(&a.channel)?),
            A::ChannelMute(a) => self.channel(&a.channel).map(|c| c.muted = Some(true)).map(|()| DONE),
            A::ChannelUnmute(a) => self.channel(&a.channel).map(|c| c.muted = Some(false)).map(|()| DONE),
            A::ChannelMessages(a) => {
                self.channel(&a.channel)?;
                let at = a.before.unwrap_or(8).saturating_sub(1);
                return answer([ChannelMessage {
                    id: Some(format!("CHANNEL{at}")),
                    server_id: at,
                    timestamp: now() as u64,
                    kind: "text".into(),
                    text: Some("Open until nine today".into()),
                    views: Some(40),
                    forwards: Some(2),
                    reactions: vec![Count { name: "👍".into(), count: 3 }],
                }]);
            }
            A::ChannelDirectory(a) => {
                let mut found = Channel {
                    id: "120363000000000001@newsletter".into(),
                    name: "Demo news".into(),
                    followers: Some(1200),
                    verified: true,
                    state: "active".into(),
                    ..Channel::default()
                };
                if let Some(words) = a.query {
                    found.name = format!("Demo {words}");
                }
                // The simulated directory has two pages.
                let next = a.after.is_none().then(|| "page-2".to_owned());
                return answer(Directory { channels: vec![found], next });
            }
            A::ChannelCounts(a) => {
                self.channel(&a.channel)?;
                let reactions = vec![Count { name: "👍".into(), count: 3 }];
                return answer([ChannelMessage {
                    id: None,
                    server_id: a.after + 1,
                    timestamp: now() as u64,
                    kind: "text".into(),
                    text: None,
                    views: Some(40),
                    forwards: Some(2),
                    reactions,
                }]);
            }
            A::ChannelRaw(a) => {
                self.channel(&a.channel)?;
                return answer(RawMessage {
                    id: Some(format!("CHANNEL{}", a.server_id)),
                    kind: "document".into(),
                    name: Some("news.txt".into()),
                    mime: Some("text/plain".into()),
                    raw: b"news of the day".to_vec(),
                });
            }
            A::ChannelLive(a) => {
                self.channel(&a.channel)?;
                return answer(ChannelLiveFor { seconds: 300 });
            }
            A::ChannelFollowers(a) => {
                self.channel(&a.channel)?;
                return answer([Follower { id: me.into(), name: Some("Demo".into()), role: Some("owner".into()) }]);
            }
            A::ChannelUnfollow(a) => self.channel(&a.channel).map(|_| DONE),
            A::ChannelReact(a) => self.channel(&a.channel).map(|_| DONE),
            A::ChannelTransfer(a) => self.channel(&a.channel).map(|_| DONE),
            A::ChannelDemote(a) => self.channel(&a.channel).map(|_| DONE),
            A::ChannelUninviteAdmin(a) => self.channel(&a.channel).map(|_| DONE),
            A::ChannelBecomeAdmin(a) => self.channel(&a.channel).map(|_| DONE),
            A::ChannelInviteAdmin(a) => {
                let name = self.channel(&a.channel)?.name.clone();
                return answer(AdminInvite { channel: a.channel, name, expires_at: Some(now() + 7 * 86_400) });
            }
            A::ProfileDevices(_) => {
                let one = |number, this| LinkedDevice { number, phone: number == 0, this };
                return answer([one(0, false), one(4, true)]);
            }

            A::LabelList(_) => return answer(self.labels.values().collect::<Vec<_>>()),
            A::LabelSave(a) => {
                let (order, new) = (Some(self.labels.len() as i32), a.label.clone());
                let label = self.labels.entry(a.label).or_insert_with(|| Label {
                    id: new,
                    name: String::new(),
                    color: Some(0),
                    kind: "custom".into(),
                    order,
                    chats: Vec::new(),
                });
                (label.name, label.color) = (a.name, a.color.or(label.color));
                Ok(DONE)
            }
            A::LabelDelete(a) => self.labels.remove(&a.label).map(|_| DONE).ok_or_else(|| unknown("label")),
            A::LabelAdd(a) => {
                let label = self.labels.get_mut(&a.label).ok_or_else(|| unknown("label"))?;
                label.chats.push(a.chat.0);
                Ok(DONE)
            }
            A::LabelTake(a) => {
                let label = self.labels.get_mut(&a.label).ok_or_else(|| unknown("label"))?;
                label.chats.retain(|c| *c != a.chat.0);
                Ok(DONE)
            }

            A::DeviceNewChatLimit(_) => return answer(&self.new_chats),
            A::PrivacyGet(_) => return answer(&self.privacy),
            A::PrivacyChange(a) => {
                let (p, value) = (&mut self.privacy, Some(a.value));
                match a.setting {
                    PrivacySetting::LastSeen => p.last_seen = value,
                    PrivacySetting::Online => p.online = value,
                    PrivacySetting::Picture => p.picture = value,
                    PrivacySetting::About => p.about = value,
                    PrivacySetting::GroupAdd => p.group_add = value,
                    PrivacySetting::ReadReceipts => p.read_receipts = value,
                    PrivacySetting::Calls => p.calls = value,
                    PrivacySetting::Messages => p.messages = value,
                    PrivacySetting::Defense => p.defense = value,
                    PrivacySetting::Stickers => p.stickers = value,
                }
                Ok(DONE)
            }
            A::BusinessGet(a) => {
                let id = a.business.0;
                let other = || Business {
                    description: Some("Bread and cake".into()),
                    email: Some("hello@bakery.example".into()),
                    address: Some("Jalan Merdeka 1".into()),
                    categories: vec![Category { id: "1".into(), name: "Bakery".into() }],
                    timezone: Some("Europe/London".into()),
                    hours: vec![Opening {
                        day: "mon".into(),
                        mode: "specific_hours".into(),
                        opens: Some(480),
                        closes: Some(1260),
                    }],
                    ..Business::default()
                };
                let known = if id == me { self.business.clone() } else { other() };
                return answer(Business { id, ..known });
            }
            A::BusinessChange(a) => {
                let b = &mut self.business;
                b.description = a.description.or(b.description.take());
                b.email = a.email.or(b.email.take());
                b.address = a.address.or(b.address.take());
                b.websites = a.websites.unwrap_or_else(|| std::mem::take(&mut b.websites));
                if let Some(hours) = a.hours {
                    let open = |h: NewOpening| Opening { day: h.day, mode: h.mode, opens: h.opens, closes: h.closes };
                    b.hours = hours.into_iter().map(open).collect();
                }
                b.timezone = a.timezone.or(b.timezone.take());
                self.cart = a.cart.or(self.cart);
                Ok(DONE)
            }
            A::BusinessAddProduct(a) => {
                self.made += 1;
                let price = |p: f64| Price { amount_1000: (p * 1000.0) as i64, currency: a.currency.clone() };
                self.products.push(Product {
                    id: format!("P{}", 100 + self.made),
                    code: a.code,
                    name: Some(a.name),
                    description: a.description,
                    url: a.url,
                    price: a.price.map(price),
                    sale_price: a.sale_price.map(price),
                    in_stock: Some(true),
                    hidden: a.hidden.unwrap_or(false),
                    review: Some("pending".into()),
                    pictures: a.pictures.into_iter().filter_map(|p| p.id).collect(),
                });
                return answer(self.products.last());
            }
            A::BusinessChangeProduct(a) => {
                let p = self.products.iter_mut().find(|p| p.id == a.product).ok_or_else(|| unknown("product"))?;
                p.name = a.name.or(p.name.take());
                p.hidden = a.hidden.unwrap_or(p.hidden);
                if let Some(price) = a.price {
                    let currency = a.currency.or(p.price.take().and_then(|p| p.currency));
                    p.price = (price > 0.0).then_some(Price { amount_1000: (price * 1000.0) as i64, currency });
                }
                if let Some(pictures) = a.pictures {
                    p.pictures = pictures.into_iter().filter_map(|p| p.id).collect();
                }
                return answer(p);
            }
            A::BusinessDeleteProduct(a) => {
                let before = self.products.len();
                self.products.retain(|p| p.id != a.product);
                self.collections.iter_mut().for_each(|c| c.products.retain(|p| p.id != a.product));
                if self.products.len() < before { Ok(DONE) } else { Err(unknown("product")) }
            }
            A::BusinessAddCollection(a) => {
                self.made += 1;
                let id = format!("C{}", self.made);
                let products = self.products.iter().filter(|p| a.products.contains(&p.id)).cloned().collect();
                self.collections.push(Collection { id: Some(id.clone()), name: Some(a.name), products, more: false });
                return answer(CollectionState { id, review: Some("pending".into()) });
            }
            A::BusinessChangeCollection(a) => {
                let known = self.collections.iter_mut().find(|c| c.id.as_ref() == Some(&a.collection));
                let c = known.ok_or_else(|| unknown("collection"))?;
                c.name = a.name.or(c.name.take());
                c.products.retain(|p| !a.remove.contains(&p.id));
                c.products.extend(self.products.iter().filter(|p| a.add.contains(&p.id)).cloned());
                return answer(CollectionState { id: a.collection, review: Some("approved".into()) });
            }
            A::BusinessDeleteCollection(a) => {
                let before = self.collections.len();
                self.collections.retain(|c| c.id.as_ref() != Some(&a.collection));
                if self.collections.len() < before { Ok(DONE) } else { Err(unknown("collection")) }
            }
            A::BusinessProducts(a) => {
                let own = if a.business.0 == me { self.products.clone() } else { vec![] };
                return answer(Products { products: [vec![mug()], own].concat(), next: None });
            }
            A::BusinessCollections(a) if a.business.0 == me && !self.collections.is_empty() => {
                let most = a.products_limit.unwrap_or(50) as usize;
                let mut collections = self.collections.clone();
                for c in &mut collections {
                    c.more = c.products.len() >= most;
                    c.products.truncate(most);
                }
                return answer(Collections { collections, next: None });
            }
            A::BusinessCollections(_) => {
                let one = Collection {
                    id: Some("1".into()),
                    name: Some("Kitchen".into()),
                    products: vec![mug()],
                    more: false,
                };
                return answer(Collections { collections: vec![one], next: None });
            }
            A::BusinessOrder(a) if a.token.is_empty() => Err(unknown("order")),
            A::BusinessOrder(_) => {
                let (mug, price) = (mug(), Price { amount_1000: 12_500, currency: Some("USD".into()) });
                let line = OrderLine { id: Some(mug.id), name: mug.name, price: mug.price, quantity: Some(1) };
                let (subtotal, total) = (Some(price.clone()), Some(price));
                return answer(Order { lines: vec![line], subtotal, total, created_at: Some(now()) });
            }
            A::CallLink(a) => {
                let kind = if a.video { "video" } else { "voice" };
                return answer(Link { link: format!("https://call.whatsapp.com/{kind}/DEMOCALL") });
            }
            A::Decline(a) => {
                self.declined.push(a.call);
                Ok(DONE)
            }
            A::DeleteForMe(a) => {
                self.deleted.push(a.key.id);
                Ok(DONE)
            }
            A::StatusRevoke(a) => return answer(Sent { id: format!("D{}", a.id) }),
            A::Edit(a) => return answer(Sent { id: a.key.id }),
            A::Revoke(a) => return answer(Sent { id: a.key.id }),
            A::Vote(a) => return answer(Sent { id: format!("V{}", a.question.key.id) }),
            A::AnswerEvent(a) => return answer(Sent { id: format!("A{}", a.question.key.id) }),
            A::React(a) => return answer(Sent { id: format!("R{}", a.key.id) }),
            A::PinMessage(a) => return answer(Sent { id: format!("P{}", a.key.id) }),
            A::ChatTyping(a) => {
                self.typing.push((a.chat.0, a.state));
                Ok(DONE)
            }
            A::CallOffEvent(a) => return answer(Sent { id: format!("C{}", a.question.key.id) }),
            A::CallOffCall(a) => return answer(Sent { id: format!("C{}", a.key.id) }),
            A::AnswerPayment(a) => return answer(Sent { id: format!("M{}", a.key.id) }),
            A::Comment(a) => return answer(Sent { id: format!("K{}", a.key.id) }),
            A::ChannelAdmins(a) => {
                self.channel(&a.channel)?;
                return answer(ChannelTeam { admins: Some(2), names_shown: Some(true), own_name: Some("Nora".into()) });
            }
            A::DeviceResync(_) => return answer(Resynced { done: vec!["regular".into()], failed: Vec::new() }),
            A::WhatsAppBots(_) => {
                return answer([WhatsAppBot {
                    id: "867051314767696@bot".into(),
                    name: Some("Meta AI".into()),
                    section: Some("Featured".into()),
                    persona: "1".into(),
                }]);
            }
            A::WhatsAppNode(a) => {
                let is_question = a.node.tag == "iq";
                let id = a.node.attrs.get("id").cloned();
                let attrs = [("type".to_owned(), "result".to_owned())].into();
                let back = Node { tag: "iq".into(), attrs, ..Node::default() };
                return answer(NodeAnswer { id, answer: is_question.then_some(back) });
            }
            A::WhatsAppQuery(a) => return Ok(json!({ "data": { "asked": a.document }, "errors": null })),
            A::ReportSpam(a) => {
                self.reported.push(a);
                Ok(DONE)
            }
            _ => Ok(DONE),
        };
        answer(done?)
    }
}
