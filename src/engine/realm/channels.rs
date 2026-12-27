//! Channels: one writes, everybody who follows reads, and nothing is encrypted.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use whatsapp_rust::NodeBuilder;
use whatsapp_rust::wacore::iq::mex_operations as asks;
use whatsapp_rust::wacore_binary::Node;

use super::{Realm, World, answer, attr, bytes, jid, nack, now, refuse};

pub(super) struct Channel {
    name: String,
    about: Option<String>,
    picture: Option<String>,
    /// By phone number. The one who made it is the owner.
    owner: String,
    followers: BTreeSet<String>,
    posts: Vec<Post>,
    /// WhatsApp leaves out of its answers what it has no value for.
    bare: bool,
}

struct Post {
    number: u64,
    id: String,
    kind: String,
    plain: Node,
    at: String,
    /// Which sign each number has put there.
    signs: BTreeMap<String, String>,
}

impl Channel {
    fn told(&self, id: &str, phone: &str) -> Value {
        if self.bare {
            return json!({ "id": id, "thread_metadata": { "name": { "text": self.name } } });
        }
        let role = if self.owner == phone {
            "OWNER"
        } else if self.followers.contains(phone) {
            "SUBSCRIBER"
        } else {
            "GUEST"
        };
        json!({
            "id": id,
            "state": { "type": "ACTIVE" },
            "thread_metadata": {
                "name": { "text": self.name },
                "description": { "text": self.about },
                "invite": format!("Invite{}", id.split('@').next().unwrap()),
                "subscribers_count": self.followers.len().to_string(),
                "creation_time": "1700000000",
                "verification": "UNVERIFIED",
                "picture": self.picture.as_ref().map(|path| json!({ "direct_path": path })),
            },
            "viewer_metadata": { "role": role, "settings": [] },
        })
    }
}

impl Post {
    fn told(&self, phone: &str, owner: bool) -> Node {
        let mut counts = BTreeMap::new();
        self.signs.values().for_each(|sign| *counts.entry(sign.as_str()).or_insert(0) += 1);
        let signs = counts.into_iter().map(|(sign, count)| {
            NodeBuilder::new("reaction").attr("code", sign).attr("count", count.to_string()).build()
        });
        let views = NodeBuilder::new("views_count").attr("count", "1").build();
        let children = [views, NodeBuilder::new("reactions").children(signs).build(), self.plain.clone()];
        let node = NodeBuilder::new("message").attr("server_id", self.number.to_string()).attr("id", self.id.clone());
        let node = node.attr("t", self.at.clone()).attr("type", self.kind.clone());
        let node = if owner && !phone.is_empty() { node.attr("is_sender", "true") } else { node };
        node.children(children).build()
    }
}

impl Realm {
    /// From now on this channel is answered with its name and nothing more.
    pub fn tells_little(&self, channel: &str) {
        self.world.lock().channels.get_mut(channel).unwrap().bare = true;
    }

    /// The questions that WhatsApp answers in JSON. Those about channels are known here.
    pub(super) fn ask_in_json(&self, world: &mut World, phone: &str, node: &Node) -> Node {
        let query = node.get_optional_child("query").unwrap();
        let asked: Value = serde_json::from_slice(&bytes(Some(query))).unwrap();
        let about = &asked["variables"];
        let id = about["newsletter_id"].as_str().or_else(|| about["input"]["key"].as_str()).unwrap_or_default();
        // A link names the channel by its code.
        let id =
            if id.contains('@') { id.to_owned() } else { format!("{}@newsletter", id.trim_start_matches("Invite")) };
        let told = match attr(query, "query_id").as_str() {
            asks::create_newsletter::DOC_ID => {
                let id = format!(
                    "12036340000{:07}@newsletter",
                    self.id().trim_start_matches("realm-").parse::<u64>().unwrap()
                );
                let text = |key: &str| about["input"][key].as_str().map(str::to_owned);
                let channel = Channel {
                    name: text("name").unwrap(),
                    about: text("description"),
                    picture: None,
                    owner: phone.to_owned(),
                    followers: BTreeSet::from([phone.to_owned()]),
                    posts: Vec::new(),
                    bare: false,
                };
                let told = channel.told(&id, phone);
                world.channels.insert(id, channel);
                json!({ "xwa2_newsletter_create": told })
            }
            asks::fetch_all_newsletters_metadata::DOC_ID => {
                let mine = world.channels.iter().filter(|(_, c)| c.followers.contains(phone));
                json!({ "xwa2_newsletter_subscribed": mine.map(|(id, c)| c.told(id, phone)).collect::<Vec<_>>() })
            }
            asks::fetch_newsletter::DOC_ID => {
                json!({ "xwa2_newsletter": world.channels.get(&id).map(|c| c.told(&id, phone)) })
            }
            asks::join_newsletter::DOC_ID => {
                let channel = world.channels.get_mut(&id).unwrap();
                channel.followers.insert(phone.to_owned());
                json!({ "xwa2_newsletter_join_v2": channel.told(&id, phone) })
            }
            asks::leave_newsletter::DOC_ID => {
                world.channels.get_mut(&id).unwrap().followers.remove(phone);
                json!({ "xwa2_newsletter_leave_v2": { "id": id } })
            }
            asks::delete_newsletter::DOC_ID if world.channels[&id].owner == phone => {
                world.channels.remove(&id);
                json!({ "xwa2_newsletter_delete_v2": { "id": id } })
            }
            asks::update_newsletter::DOC_ID if world.channels[&id].owner == phone => {
                let (new, path) = (&about["updates"], format!("/v/{}", self.id()));
                let channel = world.channels.get_mut(&id).unwrap();
                if let Some(name) = new["name"].as_str() {
                    channel.name = name.into();
                }
                if let Some(about) = new["description"].as_str() {
                    channel.about = Some(about.into());
                }
                if let Some(picture) = new["picture"].as_str() {
                    use base64::Engine as _;
                    let picture = super::BASE64_STANDARD.decode(picture).unwrap();
                    assert!(picture.is_empty() || picture.starts_with(&[0xff, 0xd8]), "a channel takes a JPEG only");
                    channel.picture = (!picture.is_empty()).then(|| path.clone());
                    world.files.insert(path, picture);
                }
                json!({ "xwa2_newsletter_update": world.channels[&id].told(&id, phone) })
            }
            _ => return refuse(node, "503", "service-unavailable"),
        };
        let told = json!({ "data": told }).to_string().into_bytes();
        answer(node, vec![NodeBuilder::new("result").bytes(told).build()])
    }

    /// The posts of a channel, the newest last.
    pub(super) fn posts(&self, world: &World, phone: &str, node: &Node) -> Node {
        if let Some(asked) = node.get_optional_child("message_updates") {
            let channel = &world.channels[&attr(node, "to")];
            let after: u64 = attr(asked, "after").parse().unwrap();
            let posts = channel.posts.iter().filter(|p| p.number > after).map(|p| p.told(phone, false));
            let posts = NodeBuilder::new("messages").children(posts).build();
            return answer(node, vec![NodeBuilder::new("message_updates").children([posts]).build()]);
        }
        let Some(asked) = node.get_optional_child("messages") else {
            return refuse(node, "503", "service-unavailable");
        };
        let (id, number) = (attr(asked, "jid"), |key: &str| attr(asked, key).parse::<u64>().ok());
        let Some(channel) = world.channels.get(&id) else { return refuse(node, "404", "item-not-found") };
        let before = number("before").unwrap_or(u64::MAX);
        let found: Vec<&Post> = channel.posts.iter().filter(|p| p.number < before).collect();
        let first = found.len().saturating_sub(number("count").unwrap_or(50) as usize);
        let posts = found[first..].iter().map(|p| p.told(phone, channel.owner == phone));
        answer(node, vec![NodeBuilder::new("messages").attr("jid", jid(&id)).children(posts).build()])
    }

    /// Something for a channel: a post, a new text for one, its end, or a sign under it.
    pub(super) fn post(&self, world: &mut World, phone: &str, device: u16, node: &Node) -> Node {
        let (to, id) = (attr(node, "to"), attr(node, "id"));
        let Some(channel) = world.channels.get_mut(&to) else { return nack(node, "404") };
        let mut ack = NodeBuilder::new("ack").attr("class", "message").attr("id", id.clone()).attr("from", jid(&to));
        ack = ack.attr("t", now());
        if attr(node, "type") == "reaction" {
            let number: u64 = attr(node, "server_id").parse().unwrap();
            let post = channel.posts.iter_mut().find(|p| p.number == number).unwrap();
            match attr(node.get_optional_child("reaction").unwrap(), "code") {
                sign if sign.is_empty() => _ = post.signs.remove(phone),
                sign => _ = post.signs.insert(phone.to_owned(), sign),
            }
            return ack.build();
        }
        if channel.owner != phone {
            return nack(node, "403");
        }
        let plain = node.get_optional_child("plaintext").cloned().expect("nothing for a channel is encrypted");
        let edit = attr(node, "edit");
        if !edit.is_empty() {
            let place = channel.posts.iter().position(|p| p.id == id).unwrap();
            let (first, new) = (channel.posts[place].at.clone(), format!("{}000", now()));
            let meta = NodeBuilder::new("meta").attr("original_msg_t", first).attr("msg_edit_t", new).build();
            let told = NodeBuilder::new("message").attr("id", id).attr("from", jid(&to)).attr("t", now());
            let told = told.attr("server_id", channel.posts[place].number.to_string()).attr("edit", edit.clone());
            let told = told.attr("type", attr(node, "type")).children([meta, plain.clone()]).build();
            if edit == "8" {
                channel.posts.remove(place);
            } else {
                channel.posts[place].plain = plain;
            }
            let followers: Vec<String> = channel.followers.iter().cloned().collect();
            followers.iter().for_each(|who| world.give_all(who, (who == phone).then_some(device), &told));
            return ack.build();
        }
        let number = 100 + channel.posts.len() as u64;
        let kind = attr(node, "type");
        channel.posts.push(Post { number, id, kind, plain, at: now(), signs: BTreeMap::new() });
        let post = channel.posts.last().unwrap();
        let told = |who: &str| {
            let mut told = post.told(who, who == phone);
            told.attrs.insert("from", jid(&to));
            told
        };
        let news: Vec<(String, Node)> = channel.followers.iter().map(|who| (who.clone(), told(who))).collect();
        news.iter().for_each(|(who, told)| world.give_all(who, (who == phone).then_some(device), told));
        ack.attr("server_id", number.to_string()).build()
    }
}
