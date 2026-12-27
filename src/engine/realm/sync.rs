//! What the devices of one number share: names, pins, archived and muted chats. The server keeps the changes in order and
//! cannot read them.

use whatsapp_rust::NodeBuilder;
use whatsapp_rust::protobuf::Message;
use whatsapp_rust::wacore_binary::Node;
use whatsapp_rust::waproto::whatsapp as wa;

use super::{Realm, SERVER, World, answer, attr, bytes, now, refuse};

fn has_change(node: &Node) -> bool {
    let asked = node.get_optional_child("sync");
    asked.into_iter().flat_map(|s| s.get_children_by_tag("collection")).any(|c| c.get_optional_child("patch").is_some())
}

impl Realm {
    pub(super) fn shared(&self, world: &mut World, phone: &str, device: u16, node: &Node) -> Node {
        let mut told = Vec::new();
        if world.people[phone].stuck && attr(node, "type") == "set" && has_change(node) {
            return refuse(node, "500", "internal-server-error");
        }
        let asked = node.get_optional_child("sync");
        for collection in asked.into_iter().flat_map(|s| s.get_children_by_tag("collection")) {
            let (name, has) = (attr(collection, "name"), attr(collection, "version").parse().unwrap_or(0_usize));
            let kept = world.people.get_mut(phone).unwrap().shared.entry(name.clone()).or_default();
            let base = NodeBuilder::new("collection").attr("name", name.clone());
            let change = collection.get_optional_child("patch").map(|patch| bytes(Some(patch)));
            if change.is_some() && has != kept.len() {
                // Another device was first. It has to read that and try again.
                let error = NodeBuilder::new("error").attr("code", "409").attr("text", "conflict").build();
                let behind =
                    kept[has.min(kept.len())..].iter().map(|p| NodeBuilder::new("patch").bytes(p.clone()).build());
                let patches = NodeBuilder::new("patches").children(behind).build();
                told.push(base.attr("type", "error").children([error, patches]).build());
                continue;
            }
            if let Some(change) = &change {
                let mut patch = wa::SyncdPatch::decode_from_slice(change).unwrap();
                let mut version = wa::SyncdVersion::default();
                version.version = Some(kept.len() as u64 + 1);
                patch.version = version.into();
                kept.push(patch.encode_to_vec());
            }
            let version = kept.len().to_string();
            // Whoever sent a change knows it already.
            let from = if change.is_some() { kept.len() } else { has.min(kept.len()) };
            let news: Vec<Node> =
                kept[from..].iter().map(|p| NodeBuilder::new("patch").bytes(p.clone()).build()).collect();
            let patches = NodeBuilder::new("patches").children(news).build();
            told.push(base.attr("version", version.clone()).children([patches]).build());
            if change.is_some() {
                let changed = NodeBuilder::new("collection").attr("name", name).attr("version", version).build();
                let news = NodeBuilder::new("notification").attr("type", "server_sync").attr("id", self.id());
                let news = news.attr("from", SERVER).attr("t", now()).children([changed]).build();
                world.give_all(phone, Some(device), &news);
            }
        }
        answer(node, vec![NodeBuilder::new("sync").children(told).build()])
    }
}
