//! Groups: who is in them, what they are called, and the news about both.

use std::collections::BTreeMap;

use whatsapp_rust::NodeBuilder;
use whatsapp_rust::wacore_binary::Node;

use super::{Realm, World, answer, attr, bytes, jid, now, refuse};

pub(super) struct Group {
    pub id: String,
    pub subject: String,
    pub about: Option<(String, String)>,
    /// By phone number, and whether each is an admin.
    pub members: BTreeMap<String, bool>,
    pub creator: String,
    pub created: String,
    /// Settings that are on, such as `announcement` and `locked`.
    pub on: BTreeMap<String, Node>,
    pub invite: String,
    /// Who asks to be let in.
    pub asking: Vec<String>,
    pub picture: Option<Vec<u8>>,
}

impl World {
    fn member(&self, phone: &str, admin: bool) -> Node {
        let person = &self.people[phone];
        let node = NodeBuilder::new("participant").attr("jid", person.hidden(0)).attr("phone_number", person.pn(0));
        if admin { node.attr("type", "admin").build() } else { node.build() }
    }

    fn told(&self, group: &Group) -> Node {
        let creator = &self.people[&group.creator];
        let mut children: Vec<Node> = group.members.iter().map(|(phone, admin)| self.member(phone, *admin)).collect();
        if let Some(owner) = group.members.keys().position(|phone| *phone == group.creator && group.members[phone]) {
            children[owner].attrs.insert("type", "superadmin");
        }
        children.extend(group.on.values().cloned());
        if let Some((id, text)) = &group.about {
            let body = NodeBuilder::new("body").bytes(text.as_bytes().to_vec()).build();
            children.push(NodeBuilder::new("description").attr("id", id.clone()).children([body]).build());
        }
        NodeBuilder::new("group")
            .attr("id", group.id.clone())
            .attr("subject", group.subject.clone())
            .attr("creation", group.created.clone())
            .attr("s_t", group.created.clone())
            .attr("creator", creator.hidden(0))
            .attr("creator_pn", creator.pn(0))
            .attr("addressing_mode", "lid")
            .attr("size", group.members.len().to_string())
            .children(children)
            .build()
    }
}

impl Realm {
    /// Members hear what changed, and so does whoever was just taken out.
    fn news(&self, world: &mut World, group: &str, by: &str, gone: &[String], what: Node) {
        let person = &world.people[by];
        let told = NodeBuilder::new("notification")
            .attr("type", "w:gp2")
            .attr("id", self.id())
            .attr("from", jid(group))
            .attr("t", now())
            .attr("participant", person.hidden(0))
            .attr("participant_pn", person.pn(0))
            .attr("addressing_mode", "lid")
            .attr("notify", person.name.clone())
            .children([what])
            .build();
        let members: Vec<String> = world.groups[group].members.keys().chain(gone).cloned().collect();
        members.iter().for_each(|member| world.give_all(member, None, &told));
    }

    pub(super) fn group(&self, world: &mut World, phone: &str, node: &Node) -> Node {
        let to = attr(node, "to");
        let set = attr(node, "type") == "set";
        let Some(wish) = node.children().and_then(<[Node]>::first).cloned() else {
            return refuse(node, "400", "bad-request");
        };
        let named = |world: &World| -> Vec<String> {
            wish.get_children_by_tag("participant").filter_map(|p| world.number(&jid(&attr(p, "jid")))).collect()
        };
        if !to.ends_with("@g.us") || to == "@g.us" {
            return self.without_group(world, phone, node, &wish, named(world));
        }
        let Some(group) = world.groups.get(&to) else { return refuse(node, "404", "item-not-found") };
        let Some(admin) = group.members.get(phone).copied() else { return refuse(node, "403", "forbidden") };
        if !set {
            return match &*wish.tag {
                "invite" if admin => {
                    let code = group.invite.clone();
                    answer(node, vec![NodeBuilder::new("invite").attr("code", code).build()])
                }
                "invite" => refuse(node, "401", "not-authorized"),
                "membership_approval_requests" => {
                    let asking = group.asking.iter().map(|who| {
                        NodeBuilder::new("membership_approval_request")
                            .attr("jid", world.people[who].hidden(0))
                            .attr("phone_number", world.people[who].pn(0))
                            .attr("request_method", "invite_link")
                            .attr("request_time", now())
                            .build()
                    });
                    let asking: Vec<Node> = asking.collect();
                    answer(node, vec![NodeBuilder::new("membership_approval_requests").children(asking).build()])
                }
                _ => answer(node, vec![world.told(group)]),
            };
        }
        if !admin && (group.on.contains_key("locked") || !matches!(&*wish.tag, "subject" | "description" | "ephemeral"))
        {
            return refuse(node, "403", "forbidden");
        }
        let tag = wish.tag.to_string();
        match tag.as_str() {
            "add" | "remove" | "promote" | "demote" => {
                // Whoever wants no groups gets an invitation instead, and the others go in.
                let private = |world: &World, p: &String| tag == "add" && world.people[p].private;
                let (kept_out, who): (Vec<String>, Vec<String>) =
                    named(world).into_iter().partition(|p| private(world, p));
                let group = world.groups.get_mut(&to).unwrap();
                let mut gone = Vec::new();
                for phone in &who {
                    match tag.as_str() {
                        "add" => _ = group.members.insert(phone.clone(), false),
                        "remove" => {
                            group.members.remove(phone);
                            gone.push(phone.clone());
                        }
                        _ => _ = group.members.insert(phone.clone(), tag == "promote"),
                    }
                }
                let list: Vec<Node> = who.iter().map(|phone| world.member(phone, false)).collect();
                let told = NodeBuilder::new_dynamic(tag.clone()).children(list.clone()).build();
                if !who.is_empty() {
                    self.news(world, &to, phone, &gone, told);
                }
                let refused = kept_out.iter().map(|p| {
                    let ask = NodeBuilder::new("add_request").attr("code", "Private1").attr("expiration", "1900000000");
                    let person = &world.people[p];
                    let node = NodeBuilder::new("participant").attr("jid", person.hidden(0));
                    node.attr("phone_number", person.pn(0)).attr("error", "403").children([ask.build()]).build()
                });
                let unknown =
                    wish.get_children_by_tag("participant").filter(|p| world.number(&jid(&attr(p, "jid"))).is_none());
                let unknown = unknown
                    .map(|p| NodeBuilder::new("participant").attr("jid", attr(p, "jid")).attr("error", "404").build());
                let list: Vec<Node> = list.into_iter().chain(refused).chain(unknown).collect();
                answer(node, vec![NodeBuilder::new_dynamic(tag).children(list).build()])
            }
            "subject" => {
                let new = String::from_utf8(bytes(Some(&wish))).unwrap();
                world.groups.get_mut(&to).unwrap().subject.clone_from(&new);
                let person = &world.people[phone];
                let told = NodeBuilder::new("subject").attr("subject", new).attr("s_t", now());
                let told = told.attr("s_o", person.hidden(0)).attr("s_o_pn", person.pn(0)).build();
                self.news(world, &to, phone, &[], told);
                answer(node, vec![])
            }
            "description" => {
                let text = String::from_utf8(bytes(wish.get_optional_child("body"))).unwrap();
                let id = attr(&wish, "id");
                world.groups.get_mut(&to).unwrap().about = (!text.is_empty()).then_some((id, text));
                self.news(world, &to, phone, &[], wish);
                answer(node, vec![])
            }
            "invite" => {
                let code = format!("Code{}", self.id().replace('-', ""));
                world.groups.get_mut(&to).unwrap().invite.clone_from(&code);
                answer(node, vec![NodeBuilder::new("invite").attr("code", code).build()])
            }
            "membership_requests_action" => {
                let group = &world.groups[&to];
                let yes = wish.get_optional_child("approve");
                let list = yes.or_else(|| wish.get_optional_child("reject")).unwrap();
                let who: Vec<String> = list
                    .get_children_by_tag("participant")
                    .filter_map(|p| world.number(&jid(&attr(p, "jid"))))
                    .filter(|p| group.asking.contains(p))
                    .collect();
                let (yes, group) = (yes.is_some(), world.groups.get_mut(&to).unwrap());
                group.asking.retain(|p| !who.contains(p));
                if yes {
                    group.members.extend(who.iter().map(|p| (p.clone(), false)));
                }
                let list: Vec<Node> = who.iter().map(|p| world.member(p, false)).collect();
                if yes {
                    self.news(world, &to, phone, &[], NodeBuilder::new("add").children(list.clone()).build());
                }
                let told = NodeBuilder::new(if yes { "approve" } else { "reject" }).children(list).build();
                answer(node, vec![NodeBuilder::new("membership_requests_action").children([told]).build()])
            }
            _ => {
                let on = &mut world.groups.get_mut(&to).unwrap().on;
                match tag.strip_prefix("not_").or_else(|| tag.strip_prefix("un").filter(|t| *t == "locked")) {
                    Some(off) => _ = on.remove(off),
                    None => _ = on.insert(tag, wish.clone()),
                }
                self.news(world, &to, phone, &[], wish);
                answer(node, vec![])
            }
        }
    }

    /// Questions that name no group: make one, list them, leave one, join by a link.
    fn without_group(&self, world: &mut World, phone: &str, node: &Node, wish: &Node, named: Vec<String>) -> Node {
        match &*wish.tag {
            "create" => {
                let id = format!("1203630000000{:05}", self.id().trim_start_matches("realm-").parse::<u64>().unwrap());
                let mut members: BTreeMap<String, bool> = named.into_iter().map(|p| (p, false)).collect();
                members.insert(phone.to_owned(), true);
                let group = Group {
                    id: id.clone(),
                    subject: attr(wish, "subject"),
                    about: None,
                    members,
                    creator: phone.to_owned(),
                    created: now(),
                    on: BTreeMap::new(),
                    invite: format!("Code{id}"),
                    asking: Vec::new(),
                    picture: None,
                };
                let told = world.told(&group);
                let to = format!("{id}@g.us");
                world.groups.insert(to.clone(), group);
                self.news(world, &to, phone, &[], NodeBuilder::new("create").children([told.clone()]).build());
                answer(node, vec![told])
            }
            "participating" => {
                let mine: Vec<Node> =
                    world.groups.values().filter(|g| g.members.contains_key(phone)).map(|g| world.told(g)).collect();
                answer(node, vec![NodeBuilder::new("groups").children(mine).build()])
            }
            "leave" => {
                let left: Vec<String> = wish.get_children_by_tag("group").map(|g| attr(g, "id")).collect();
                for group in &left {
                    let who = world.member(phone, false);
                    if world.groups.get_mut(group).is_some_and(|g| g.members.remove(phone).is_some()) {
                        let told = NodeBuilder::new("remove").children([who]).build();
                        self.news(world, group, phone, &[phone.to_owned()], told);
                    }
                }
                let left = left.into_iter().map(|id| NodeBuilder::new("group").attr("id", id).build());
                answer(node, vec![NodeBuilder::new("leave").children(left).build()])
            }
            "invite" => {
                let code = attr(wish, "code");
                let Some((to, group)) = world.groups.iter_mut().find(|(_, g)| g.invite == code) else {
                    return refuse(node, "406", "not-acceptable");
                };
                let to = to.clone();
                if attr(node, "type") != "set" {
                    return answer(node, vec![world.told(&world.groups[&to])]);
                }
                if group.on.contains_key("membership_approval_mode") {
                    group.asking.push(phone.to_owned());
                    let asks = NodeBuilder::new("membership_approval_request").attr("jid", jid(&to)).build();
                    return answer(node, vec![asks]);
                }
                group.members.insert(phone.to_owned(), false);
                let list = [world.member(phone, false)];
                self.news(
                    world,
                    &to,
                    phone,
                    &[],
                    NodeBuilder::new("add").attr("reason", "invite").children(list).build(),
                );
                answer(node, vec![NodeBuilder::new("group").attr("jid", jid(&to)).build()])
            }
            _ => refuse(node, "503", "service-unavailable"),
        }
    }
}
