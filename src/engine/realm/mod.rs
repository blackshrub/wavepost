//! A stand-in for the servers of WhatsApp, for tests. It speaks the real protocol: the encrypted handshake, linking with
//! a QR code, keys, messages, receipts, groups and the queue of a number that is away. So the real engine is tried from
//! one end to the other, with two numbers that talk to each other, and no number of anybody is needed.

mod channels;
mod groups;
mod phone;
mod sync;
mod tests;
mod wire;

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Weak};

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use parking_lot::Mutex;
use sha2::Sha256;
use whatsapp_rust::http::{HttpClient, HttpError, HttpRequest, HttpResponse};
use whatsapp_rust::protobuf::Message;
use whatsapp_rust::wacore::libsignal::protocol::KeyPair;
use whatsapp_rust::wacore::messages::MessageUtils;
use whatsapp_rust::wacore::pair::PairUtils;
use whatsapp_rust::wacore_binary::{Node, NodeContent, NodeValue};
use whatsapp_rust::waproto::{codec, whatsapp as wa};
use whatsapp_rust::{Jid, NodeBuilder};

use channels::Channel;
use groups::Group;
use phone::Phone;
use wire::Wire;

pub(super) const SERVER: &str = "s.whatsapp.net";

pub struct Realm {
    me: Weak<Self>,
    world: Mutex<World>,
    next: AtomicU64,
    no_codes: AtomicBool,
}

#[derive(Clone, Copy)]
enum ContactProblem {
    Busy,
    Omitted,
    Unknown,
    NoUser,
}

#[derive(Default)]
struct World {
    contact_problem: Option<ContactProblem>,
    /// QR codes that are shown right now, and the connection that shows them.
    codes: HashMap<String, Arc<Wire>>,
    people: BTreeMap<String, Person>,
    groups: BTreeMap<String, Group>,
    channels: BTreeMap<String, Channel>,
    files: HashMap<String, Vec<u8>>,
    /// Every stanza that came in, by the phone number that sent it.
    log: Vec<(String, Node)>,
}

/// One phone number with its phone and the devices linked to it.
struct Person {
    phone: String,
    lid: String,
    name: String,
    account: KeyPair,
    devices: BTreeMap<u16, Device>,
    next_device: u16,
    picture: Option<Vec<u8>>,
    /// Taken out only while it encrypts for the others.
    device0: Option<Phone>,
    /// What its devices share, by name, as the changes came.
    shared: BTreeMap<String, Vec<Vec<u8>>>,
    /// The server takes no changes of what is shared.
    stuck: bool,
    /// Only by an invitation into a group.
    private: bool,
    /// Its linked devices cannot open the next message.
    damaged: bool,
}

struct Device {
    registration: Vec<u8>,
    identity: Vec<u8>,
    /// The signed key: number, key, signature.
    signed: [Vec<u8>; 3],
    keys: VecDeque<(Vec<u8>, Vec<u8>)>,
    proof: Option<Vec<u8>>,
    key_index: u32,
    line: Option<Arc<Wire>>,
    /// What was sent to it and not confirmed yet.
    queue: VecDeque<Node>,
    /// Its phone has shared with it what it needs.
    met: bool,
}

pub(super) fn attr(node: &Node, key: &str) -> String {
    node.attrs.get(key).map(|v| v.as_str().into_owned()).unwrap_or_default()
}

fn bytes(node: Option<&Node>) -> Vec<u8> {
    match node.and_then(|n| n.content.as_ref()) {
        Some(NodeContent::Bytes(bytes)) => bytes.clone(),
        Some(NodeContent::String(text)) => text.as_bytes().to_vec(),
        _ => Vec::new(),
    }
}

fn jid(text: &str) -> Jid {
    text.parse().unwrap_or_else(|_| panic!("no address: {text}"))
}

pub(super) fn now() -> String {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs().to_string()
}

fn mac(key: &[u8], text: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).unwrap();
    mac.update(text);
    mac.finalize().into_bytes().to_vec()
}

fn answer(to: &Node, children: Vec<Node>) -> Node {
    NodeBuilder::new("iq")
        .attr("id", attr(to, "id"))
        .attr("from", from_of(to))
        .attr("type", "result")
        .children(children)
        .build()
}

fn filled(base: &Node, names: &[(&'static str, Jid)], children: Vec<Node>) -> Node {
    let mut node = base.clone();
    for (key, jid) in names {
        node.attrs.insert(*key, jid.clone());
    }
    node.content = Some(NodeContent::Nodes(children));
    node
}

fn refuse(to: &Node, code: &str, text: &str) -> Node {
    let error = NodeBuilder::new("error").attr("code", code).attr("text", text).build();
    NodeBuilder::new("iq")
        .attr("id", attr(to, "id"))
        .attr("from", from_of(to))
        .attr("type", "error")
        .children([error])
        .build()
}

fn from_of(asked: &Node) -> NodeValue {
    asked.attrs.get("to").cloned().unwrap_or_else(|| SERVER.into())
}

impl Person {
    fn pn(&self, device: u16) -> Jid {
        Jid::pn_device(self.phone.as_str(), device)
    }

    fn hidden(&self, device: u16) -> Jid {
        Jid::lid_device(self.lid.as_str(), device)
    }

    /// Its address in the same kind as another one.
    fn as_in(&self, like: &Jid, device: u16) -> Jid {
        if like.to_string().ends_with("@lid") { self.hidden(device) } else { self.pn(device) }
    }

    /// The list of its devices, signed by the phone.
    fn proof(&self) -> Node {
        let mut list = wa::ADVKeyIndexList::default();
        list.raw_id = Some(1);
        list.timestamp = now().parse().ok();
        list.current_index = Some(u32::from(self.next_device));
        list.valid_indexes = self.devices.values().map(|d| d.key_index).collect();
        let details = list.encode_to_vec();
        let signature =
            self.account.private_key.calculate_signature(&[&[6, 2], details.as_slice()].concat(), &mut rand::rng());
        let mut signed = wa::ADVSignedKeyIndexList::default();
        signed.details = Some(details);
        signed.account_signature = Some(signature.unwrap().to_vec());
        NodeBuilder::new("key-index-list").attr("ts", now()).bytes(signed.encode_to_vec()).build()
    }

    fn device_list(&self) -> Node {
        let devices = self.devices.iter().map(|(id, device)| {
            let node = NodeBuilder::new("device").attr("id", id.to_string());
            if *id == 0 { node.build() } else { node.attr("key-index", device.key_index.to_string()).build() }
        });
        let list = NodeBuilder::new("device-list").children(devices).build();
        NodeBuilder::new("devices").children([list, self.proof()]).build()
    }
}

impl Device {
    /// What somebody needs who writes to this device for the first time. Each one-time key is given out once.
    fn bundle(&mut self, jid: &str) -> Node {
        let [id, value, signature] = &self.signed;
        let part = |tag: &'static str, bytes: &[u8]| NodeBuilder::new(tag).bytes(bytes.to_vec()).build();
        let mut children = vec![
            part("registration", &self.registration),
            part("type", &[5]),
            part("identity", &self.identity),
            NodeBuilder::new("skey")
                .children([part("id", id), part("value", value), part("signature", signature)])
                .build(),
        ];
        if let Some((id, value)) = self.keys.pop_front() {
            children.push(NodeBuilder::new("key").children([part("id", &id), part("value", &value)]).build());
        }
        if let Some(proof) = &self.proof {
            children.push(part("device-identity", proof));
        }
        NodeBuilder::new("user").attr("jid", jid).attr("t", now()).children(children).build()
    }

    fn give(&mut self, node: Node) {
        if let Some(line) = &self.line {
            line.say(&node);
        }
        // Everything but a typing sign waits until the device says that it has it.
        if matches!(&*node.tag, "message" | "receipt" | "notification") {
            self.queue.push_back(node);
        }
    }
}

impl World {
    fn find(&self, jid: &Jid) -> Option<&Person> {
        self.people.values().find(|p| p.phone == jid.user.as_str() || p.lid == jid.user.as_str())
    }

    fn number(&self, jid: &Jid) -> Option<String> {
        self.find(jid).map(|p| p.phone.clone())
    }

    fn device(&mut self, phone: &str, device: u16) -> Option<&mut Device> {
        self.people.get_mut(phone)?.devices.get_mut(&device)
    }

    fn give(&mut self, phone: &str, device: u16, mut node: Node) {
        if let Some(person) = self.people.get_mut(phone).filter(|p| p.damaged && device > 0 && node.tag == "message")
            && let Some(NodeContent::Nodes(parts)) = &mut node.content
        {
            person.damaged = false;
            for part in parts.iter_mut().filter(|p| p.tag == "enc") {
                if let Some(NodeContent::Bytes(sealed)) = &mut part.content {
                    *sealed.last_mut().unwrap() ^= 1;
                }
            }
        }
        if let Some(device) = self.device(phone, device) {
            device.give(node);
        }
    }

    /// To every device of a number, but for the one it came from.
    fn give_all(&mut self, phone: &str, but: Option<u16>, node: &Node) {
        for (id, device) in self.people.get_mut(phone).into_iter().flat_map(|p| p.devices.iter_mut()) {
            if Some(*id) != but {
                device.give(node.clone());
            }
        }
    }
}

impl Realm {
    pub fn new() -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            me: me.clone(),
            world: Mutex::default(),
            next: AtomicU64::new(1),
            no_codes: AtomicBool::new(false),
        })
    }

    fn id(&self) -> String {
        format!("realm-{}", self.next.fetch_add(1, Ordering::Relaxed))
    }

    /// Somebody with a phone. Without a linked device only the phone gets the messages.
    pub fn person(&self, phone: &str, name: &str) {
        let account = KeyPair::generate(&mut rand::rng());
        let lid = format!("9{:014}", self.next.fetch_add(1, Ordering::Relaxed));
        let (device0, device) = Phone::new(&account);
        let (phone, name) = (phone.to_owned(), name.to_owned());
        let person = Person {
            phone: phone.clone(),
            lid,
            name,
            account,
            devices: BTreeMap::from([(0, device)]),
            next_device: 1,
            picture: None,
            device0: Some(device0),
            shared: BTreeMap::new(),
            stuck: false,
            private: false,
            damaged: false,
        };
        self.world.lock().people.insert(phone, person);
    }

    /// The time for scanning is over at once, as it is for real after about three minutes.
    pub fn has_no_codes(&self, none: bool) {
        self.no_codes.store(none, Ordering::Relaxed);
    }

    /// The phone reads the QR code that a gateway shows.
    pub fn scan(&self, code: &str, phone: &str) {
        let (reference, _, identity) = PairUtils::parse_qr_code(code).unwrap();
        let secret = BASE64_STANDARD.decode(code.split(',').nth(3).unwrap()).unwrap();
        let mut world = self.world.lock();
        let wire = world.codes.remove(&reference).expect("nobody shows this code");
        let person = world.people.get_mut(phone).expect("nobody has this number");
        let device = person.next_device;
        person.next_device += 1;
        let mut details = wa::ADVDeviceIdentity::default();
        details.raw_id = Some(1);
        details.timestamp = now().parse().ok();
        details.key_index = Some(u32::from(device));
        let details = details.encode_to_vec();
        let said = [&[6, 0], details.as_slice(), &identity].concat();
        let signature = person.account.private_key.calculate_signature(&said, &mut rand::rng()).unwrap();
        let mut signed = wa::ADVSignedDeviceIdentity::default();
        signed.details = Some(details);
        signed.account_signature_key = Some(person.account.public_key.public_key_bytes().to_vec());
        signed.account_signature = Some(signature.to_vec());
        let signed = codec::adv_signed_device_identity_to_vec(&signed);
        let mut sealed = wa::ADVSignedDeviceIdentityHMAC::default();
        sealed.hmac = Some(mac(&secret, &signed));
        sealed.details = Some(signed);
        wire.becomes(phone, device);
        let success = NodeBuilder::new("pair-success").children([
            NodeBuilder::new("device-identity").bytes(sealed.encode_to_vec()).build(),
            NodeBuilder::new("device").attr("jid", person.pn(device)).attr("lid", person.hidden(device)).build(),
            NodeBuilder::new("platform").attr("name", "android").build(),
        ]);
        wire.say(
            &NodeBuilder::new("iq")
                .attr("from", SERVER)
                .attr("type", "set")
                .attr("id", self.id())
                .children([success.build()])
                .build(),
        );
    }

    /// The connection of every linked device of this number breaks, as when the network goes away.
    pub fn cut(&self, phone: &str) {
        for device in self.world.lock().people.get_mut(phone).unwrap().devices.values_mut() {
            if let Some(line) = device.line.take() {
                line.close();
            }
        }
    }

    /// This person lets nobody put them into a group.
    pub fn keeps_out_of_groups(&self, phone: &str) {
        self.world.lock().people.get_mut(phone).unwrap().private = true;
    }

    /// From now on the server refuses, or takes again, what a device changes for all devices of this number.
    pub fn refuses_changes(&self, phone: &str, refuses: bool) {
        self.world.lock().people.get_mut(phone).unwrap().stuck = refuses;
    }

    /// What the file servers hand out for this address.
    pub fn file(&self, url: &str) -> Vec<u8> {
        self.world.lock().files[url.split_once("whatsapp.net").unwrap().1].clone()
    }

    /// The stanzas this number has sent so far, with this tag.
    pub fn sent(&self, phone: &str, tag: &str) -> Vec<Node> {
        self.world.lock().log.iter().filter(|(who, n)| who == phone && n.tag == tag).map(|(_, n)| n.clone()).collect()
    }

    /// A device that wants to be linked: it gets codes to show.
    fn ask_to_link(&self, wire: &Arc<Wire>) {
        let left = if self.no_codes.load(Ordering::Relaxed) { 0 } else { 6 };
        let refs: Vec<String> = (0..left).map(|_| self.id()).collect();
        let nodes = refs.iter().map(|r| NodeBuilder::new("ref").bytes(r.as_bytes().to_vec()).build());
        let pair = NodeBuilder::new("pair-device").children(nodes).build();
        self.world.lock().codes.extend(refs.iter().map(|r| (r.clone(), wire.clone())));
        let iq = NodeBuilder::new("iq").attr("from", SERVER).attr("type", "set").attr("id", self.id());
        wire.say(&iq.children([pair]).build());
    }

    /// A linked device is back: it gets what waited for it.
    fn log_in(&self, wire: &Arc<Wire>, phone: &str, id: u16) {
        let mut world = self.world.lock();
        let Some(person) = world.people.get_mut(phone).filter(|p| p.devices.contains_key(&id)) else {
            // Its owner has removed it from the list of linked devices.
            wire.say(&NodeBuilder::new("failure").attr("reason", "401").attr("location", "cln").build());
            return wire.close();
        };
        let (lid, name) = (person.hidden(id), person.name.clone());
        let device = person.devices.get_mut(&id).unwrap();
        if let Some(old) = device.line.replace(wire.clone()) {
            old.close();
        }
        wire.say(&NodeBuilder::new("success").attr("t", now()).attr("lid", lid).attr("display_name", name).build());
        let count = device.queue.len().to_string();
        let ib = |tag: &'static str| {
            let mut told = NodeBuilder::new(tag).attr("count", count.clone());
            if tag == "offline_preview" {
                let number = |tag: &str| device.queue.iter().filter(|n| n.tag == tag).count().to_string();
                told = told.attr("message", number("message")).attr("receipt", number("receipt"));
                told = told.attr("notification", number("notification")).attr("appdata", "0");
            }
            NodeBuilder::new("ib").attr("from", SERVER).children([told.build()]).build()
        };
        wire.say(&ib("offline_preview"));
        for node in &device.queue {
            let mut node = node.clone();
            node.attrs.insert("offline", "0");
            wire.say(&node);
        }
        wire.say(&ib("offline"));
    }

    fn hear(&self, wire: &Arc<Wire>, node: Node) {
        let Some((phone, device)) = wire.who() else { return };
        let mut world = self.world.lock();
        world.log.push((phone.clone(), node.clone()));
        match &*node.tag {
            "iq" if attr(&node, "type") == "result" => {
                if let Some(proof) = node.get_optional_child("pair-device-sign") {
                    linked(&mut world, wire, &phone, device, &bytes(proof.get_optional_child("device-identity")));
                    tell_devices(&mut world, self, &phone, "add", device);
                }
            }
            "iq" => {
                let said = self.ask(&mut world, &phone, device, &node);
                wire.say(&said);
            }
            "message" => {
                let said = self.message(&mut world, &phone, device, &node);
                wire.say(&said);
            }
            "receipt" => {
                let said = self.receipt(&mut world, &phone, device, &node);
                wire.say(&said);
            }
            "ack" => confirmed(&mut world, &phone, device, &node, &attr(&node, "class")),
            "chatstate" | "presence" => pass_on(&mut world, &phone, device, &node),
            _ => {}
        }
        self.phones(&mut world);
    }

    fn ask(&self, world: &mut World, phone: &str, device: u16, node: &Node) -> Node {
        let (about, set) = (attr(node, "xmlns"), attr(node, "type") == "set");
        let first = node.children().and_then(<[Node]>::first);
        let tag = first.map(|n| n.tag.to_string()).unwrap_or_default();
        match (about.as_str(), tag.as_str()) {
            ("encrypt", "count") => {
                let count = world.device(phone, device).map_or(0, |d| d.keys.len());
                answer(node, vec![NodeBuilder::new("count").attr("value", count.to_string()).build()])
            }
            ("encrypt", "key") => {
                let mut users = Vec::new();
                for user in first.unwrap().get_children_by_tag("user") {
                    let named = attr(user, "jid");
                    let whom = jid(&named);
                    let bundle =
                        world.number(&whom).and_then(|p| world.device(&p, whom.device).map(|d| d.bundle(&named)));
                    let gone = || {
                        let error =
                            NodeBuilder::new("error").attr("code", "404").attr("text", "item-not-found").build();
                        NodeBuilder::new("user").attr("jid", named.clone()).children([error]).build()
                    };
                    users.push(bundle.unwrap_or_else(gone));
                }
                answer(node, vec![NodeBuilder::new("list").children(users).build()])
            }
            ("encrypt", "identity") if !set => {
                let users = first.unwrap().get_children_by_tag("user").filter_map(|user| {
                    let whom = jid(&attr(user, "jid"));
                    let key = world.find(&whom)?.devices.get(&whom.device)?.identity.clone();
                    let key = NodeBuilder::new("identity").bytes(key).build();
                    Some(NodeBuilder::new("user").attr("jid", attr(user, "jid")).children([key]).build())
                });
                let users: Vec<Node> = users.collect();
                answer(node, vec![NodeBuilder::new("list").children(users).build()])
            }
            ("encrypt", _) if set => {
                let new = world.device(phone, device).is_some_and(|d| store_keys(d, node));
                if new {
                    self.share_key(world, phone, device);
                }
                answer(node, vec![])
            }
            ("usync", _) => usync(world, node),
            ("w:g2", _) => self.group(world, phone, node),
            ("w:mex", _) => self.ask_in_json(world, phone, node),
            ("newsletter", _) => self.posts(world, phone, node),
            ("w:sync:app:state", _) => self.shared(world, phone, device, node),
            ("w:m", _) => {
                let host =
                    NodeBuilder::new("host").attr("hostname", "mmg.whatsapp.net").attr("type", "primary").build();
                let conn = NodeBuilder::new("media_conn").attr("auth", "open").attr("ttl", "3600");
                let conn = conn.attr("auth_ttl", "3600").attr("max_buckets", "12");
                answer(node, vec![conn.children([host]).build()])
            }
            ("w:profile:picture", _) => picture(world, self, phone, node),
            ("blocklist", _) => answer(node, vec![NodeBuilder::new("list").build()]),
            ("privacy", "tokens") => answer(node, vec![]),
            ("md", "remove-companion-device") => {
                world.people.get_mut(phone).unwrap().devices.remove(&device);
                tell_devices(world, self, phone, "remove", device);
                answer(node, vec![])
            }
            ("passive", mode) => answer(node, vec![NodeBuilder::new_dynamic(mode.to_owned()).build()]),
            ("abt", _) => answer(node, vec![NodeBuilder::new("props").attr("protocol", "1").build()]),
            ("privacy", _) if !set => {
                let all = ["last", "online", "profile", "status", "groupadd", "calladd", "readreceipts"];
                let all = all.map(|name| NodeBuilder::new("category").attr("name", name).attr("value", "all").build());
                answer(node, vec![NodeBuilder::new("privacy").children(all).build()])
            }
            ("w:p" | "urn:xmpp:whatsapp:dirty", _) => answer(node, vec![]),
            _ => refuse(node, "503", "service-unavailable"),
        }
    }

    fn message(&self, world: &mut World, phone: &str, device: u16, node: &Node) -> Node {
        if attr(node, "to").ends_with("@newsletter") {
            return self.post(world, phone, device, node);
        }
        let to = jid(&attr(node, "to"));
        let sealed: Vec<(Jid, Vec<Node>)> = node.get_optional_child("participants").map_or_else(Vec::new, |list| {
            list.get_children_by_tag("to")
                .map(|to| (jid(&attr(to, "jid")), to.children().map(<[Node]>::to_vec).unwrap_or_default()))
                .collect()
        });
        let common: Vec<Node> =
            node.children().into_iter().flatten().filter(|n| n.tag != "participants").cloned().collect();
        let me = &world.people[phone];
        let mut base = NodeBuilder::new("message").attr("id", attr(node, "id")).attr("type", attr(node, "type"));
        base = base.attr("t", now()).attr("notify", me.name.clone());
        for kept in ["edit", "category", "push_priority"] {
            if let Some(value) = node.attrs.get(kept) {
                base = base.attr(kept, value.clone());
            }
        }
        let many = to.to_string().ends_with("@g.us") || to.to_string() == "status@broadcast";
        // Sent again for one device that could not open it.
        let only = node.attrs.get("participant").map(|p| jid(&p.as_str()));
        let mut known = Vec::new();
        if many {
            let lid = attr(node, "addressing_mode") != "pn";
            let (own, other) =
                if lid { (me.hidden(device), me.pn(device)) } else { (me.pn(device), me.hidden(device)) };
            base = base.attr("from", to.clone()).attr("participant", own.clone());
            base = base.attr("addressing_mode", if lid { "lid" } else { "pn" });
            base = base.attr(if lid { "participant_pn" } else { "participant_lid" }, other.to_non_ad());
            let base = base.build();
            let members: Vec<String> = match world.groups.get(&to.to_string()) {
                Some(group) if !group.members.contains_key(phone) => {
                    return nack(node, "403");
                }
                Some(group) => group.members.keys().cloned().collect(),
                None if to.to_string() == "status@broadcast" => {
                    let mut all: Vec<String> = sealed.iter().filter_map(|(jid, _)| world.number(jid)).collect();
                    all.push(phone.to_owned());
                    all.sort();
                    all.dedup();
                    all
                }
                None => return nack(node, "404"),
            };
            for member in members {
                let person = &world.people[&member];
                let devices: Vec<(u16, Jid)> = person.devices.keys().map(|id| (*id, person.as_in(&own, *id))).collect();
                for (id, whom) in devices {
                    known.push(whom.clone());
                    let other =
                        only.as_ref().is_some_and(|o| world.number(o).as_ref() != Some(&member) || o.device != id);
                    if other || (member == phone && id == device) {
                        continue;
                    }
                    let mut children =
                        sealed.iter().find(|(jid, _)| *jid == whom).map(|(_, n)| n.clone()).unwrap_or_default();
                    children.extend(common.iter().cloned());
                    world.give(&member, id, filled(&base, &[], children));
                }
            }
        } else {
            let base = base.build();
            let Some(whom) = world.number(&to) else { return nack(node, "404") };
            for (target, encs) in sealed.iter().cloned().chain(sealed.is_empty().then(|| (to.clone(), vec![]))) {
                let Some(number) = world.number(&target) else { continue };
                let me = &world.people[phone];
                let from = me.as_in(&target, device);
                let hidden = from.to_string().ends_with("@lid");
                let mut names = vec![("from", from)];
                names.push(if hidden { ("sender_pn", me.pn(0)) } else { ("sender_lid", me.hidden(0)) });
                if number == phone {
                    names.push(("recipient", to.to_non_ad()));
                    if to.to_string().ends_with("@lid") {
                        names.push(("peer_recipient_pn", world.people[&whom].pn(0)));
                    }
                }
                let children: Vec<Node> = encs.into_iter().chain(common.iter().cloned()).collect();
                world.give(&number, target.device, filled(&base, &names, children));
            }
            for number in if whom == phone { vec![whom] } else { vec![whom, phone.to_owned()] } {
                let person = &world.people[&number];
                known.extend(person.devices.keys().map(|id| person.as_in(&to, *id)));
            }
        }
        let mut ack = NodeBuilder::new("ack").attr("class", "message").attr("id", attr(node, "id"));
        ack = ack.attr("from", to).attr("t", now());
        if node.attrs.get("phash").is_some() {
            ack = ack.attr("phash", MessageUtils::participant_list_hash(&known).unwrap().to_string());
        }
        ack.build()
    }

    fn receipt(&self, world: &mut World, phone: &str, device: u16, node: &Node) -> Node {
        let kind = attr(node, "type");
        confirmed(world, phone, device, node, "message");
        let to = jid(&attr(node, "to"));
        let mut told = NodeBuilder::new("receipt").attr("id", attr(node, "id")).attr("t", now());
        if !kind.is_empty() {
            told = told.attr("type", kind.clone());
        }
        let children = node.children().map(<[Node]>::to_vec).unwrap_or_default();
        let me = &world.people[phone];
        let many = attr(node, "to").ends_with("@g.us") || attr(node, "to").ends_with("@broadcast");
        let whom = if many { jid(&attr(node, "participant")) } else { to.clone() };
        let own = me.as_in(&whom, device);
        told = if many { told.attr("from", to.clone()).attr("participant", own) } else { told.attr("from", own) };
        let told = told.children(children).build();
        if let Some(number) = world.number(&whom) {
            if kind == "retry" {
                world.give(&number, whom.device, told);
            } else if number != phone {
                world.give_all(&number, None, &told);
            }
        }
        if matches!(kind.as_str(), "read" | "played") {
            // The other devices of this number hear what was read here.
            let me = &world.people[phone];
            let mut own =
                NodeBuilder::new("receipt").attr("id", attr(node, "id")).attr("t", now()).attr("type", kind.clone());
            own = own.attr("from", me.as_in(&whom, device)).attr("recipient", to.to_non_ad());
            if many {
                own = own.attr("participant", whom);
            }
            let children = node.children().map(<[Node]>::to_vec).unwrap_or_default();
            world.give_all(phone, Some(device), &own.children(children).build());
        }
        let mut ack =
            NodeBuilder::new("ack").attr("class", "receipt").attr("id", attr(node, "id")).attr("from", from_of(node));
        if !kind.is_empty() {
            ack = ack.attr("type", kind);
        }
        ack.build()
    }
}

/// The new device has signed. It has to come back with its own login.
fn linked(world: &mut World, wire: &Arc<Wire>, phone: &str, id: u16, proof: &[u8]) {
    let person = world.people.get_mut(phone).unwrap();
    let mut signed = codec::adv_signed_device_identity_decode(proof).unwrap();
    signed.account_signature_key = Some(person.account.public_key.public_key_bytes().to_vec());
    let mut device = wire.registered();
    device.proof = Some(codec::adv_signed_device_identity_to_vec(&signed));
    device.key_index = u32::from(id);
    person.devices.insert(id, device);
    wire.say(&NodeBuilder::new("stream:error").attr("code", "515").build());
    wire.close();
}

/// Everybody hears that a number has one linked device more or less. Its own devices get the whole list.
fn tell_devices(world: &mut World, realm: &Realm, phone: &str, what: &'static str, id: u16) {
    let person = &world.people[phone];
    let news = |kind: &str, child: Node| {
        let told = NodeBuilder::new("notification").attr("type", kind).attr("id", realm.id()).attr("t", now());
        told.attr("from", person.pn(0)).attr("lid", person.hidden(0)).children([child]).build()
    };
    let device = |id: u16| {
        let node = NodeBuilder::new("device").attr("jid", person.pn(id)).attr("lid", person.hidden(id));
        if id == 0 { node.build() } else { node.attr("key-index", id.to_string()).build() }
    };
    let changed = NodeBuilder::new(what).children([device(id), person.proof()]).build();
    let all = person.devices.keys().map(|id| device(*id)).chain([person.proof()]);
    let own = NodeBuilder::new("devices").children(all).build();
    let (changed, own) = (news("devices", changed), news("account_sync", own));
    let others: Vec<String> = world.people.keys().filter(|p| *p != phone).cloned().collect();
    others.iter().for_each(|other| world.give_all(other, None, &changed));
    world.give_all(phone, Some(id), &own);
}

/// Says whether these were the first ones of the device.
fn store_keys(device: &mut Device, node: &Node) -> bool {
    let first = !device.met;
    let part = |node: &Node, tag: &str| bytes(node.get_optional_child(tag));
    let rotated = node.get_optional_child("rotate");
    if let Some(key) = rotated.unwrap_or(node).get_optional_child("skey") {
        device.signed = [part(key, "id"), part(key, "value"), part(key, "signature")];
    }
    if let Some(list) = node.get_optional_child("list") {
        device.keys.extend(list.get_children_by_tag("key").map(|key| (part(key, "id"), part(key, "value"))));
        device.met = true;
    }
    first && device.met
}

/// A device has what waited for it.
fn confirmed(world: &mut World, phone: &str, device: u16, node: &Node, class: &str) {
    let mut ids = vec![attr(node, "id")];
    if let Some(list) = node.get_optional_child("list") {
        ids.extend(list.get_children_by_tag("item").map(|item| attr(item, "id")));
    }
    if let Some(device) = world.device(phone, device) {
        device.queue.retain(|n| n.tag != class || !ids.contains(&attr(n, "id")));
    }
}

fn nack(node: &Node, code: &str) -> Node {
    let ack = NodeBuilder::new("ack").attr("class", "message").attr("id", attr(node, "id")).attr("from", from_of(node));
    ack.attr("error", code).build()
}

/// Typing signs go to those who are there now, and are not kept.
fn pass_on(world: &mut World, phone: &str, device: u16, node: &Node) {
    let to = attr(node, "to");
    if to.is_empty() {
        return;
    }
    let to = jid(&to);
    let children = node.children().map(<[Node]>::to_vec).unwrap_or_default();
    let told = NodeBuilder::new_dynamic(node.tag.to_string()).children(children);
    if let Some(group) = world.groups.get(&to.to_string()) {
        let members: Vec<String> = group.members.keys().filter(|m| *m != phone).cloned().collect();
        let told = told.attr("from", to).attr("participant", world.people[phone].hidden(device)).build();
        members.iter().for_each(|member| world.give_all(member, None, &told));
    } else if let Some(number) = world.number(&to) {
        let told = told.attr("from", world.people[phone].as_in(&to, device)).build();
        world.give_all(&number, None, &told);
    }
}

fn usync(world: &World, node: &Node) -> Node {
    let asked = node.get_optional_child("usync").unwrap();
    let query: Vec<String> = asked
        .get_optional_child("query")
        .and_then(Node::children)
        .into_iter()
        .flatten()
        .map(|n| n.tag.to_string())
        .collect();
    let ignore_first =
        matches!(world.contact_problem, Some(ContactProblem::NoUser)) && query.iter().any(|part| part == "contact");
    let mut users = Vec::new();
    for user in asked
        .get_optional_child("list")
        .into_iter()
        .flat_map(|l| l.get_children_by_tag("user"))
        .skip(usize::from(ignore_first))
    {
        let phone = String::from_utf8(bytes(user.get_optional_child("contact"))).unwrap().replace('+', "");
        let named = attr(user, "jid");
        let whom = if named.is_empty() { Jid::pn(phone.as_str()) } else { jid(&named) };
        let person = world.find(&whom);
        let told = query.iter().filter_map(|part| match (part.as_str(), person) {
            ("devices", Some(p)) => Some(p.device_list()),
            ("lid", Some(p)) => Some(NodeBuilder::new("lid").attr("val", p.hidden(0)).build()),
            ("contact", _) if matches!(world.contact_problem, Some(ContactProblem::Busy)) => Some(
                NodeBuilder::new("contact")
                    .children([NodeBuilder::new("error").attr("code", "503").attr("text", "unavailable").build()])
                    .build(),
            ),
            ("contact", _) if matches!(world.contact_problem, Some(ContactProblem::Omitted)) => None,
            ("contact", _) if matches!(world.contact_problem, Some(ContactProblem::Unknown)) => {
                Some(NodeBuilder::new("contact").attr("type", "unknown").build())
            }
            ("contact", p) => Some(
                NodeBuilder::new("contact")
                    .attr("type", if p.is_some() { "in" } else { "out" })
                    .bytes(format!("+{}", whom.user).into_bytes())
                    .build(),
            ),
            _ => None,
        });
        let told: Vec<Node> = told.collect();
        users.push(NodeBuilder::new("user").attr("jid", whom).children(told).build());
    }
    let result =
        NodeBuilder::new("result").children(query.into_iter().map(|q| NodeBuilder::new_dynamic(q).build())).build();
    let mut told = NodeBuilder::new("usync");
    for kept in ["sid", "mode", "context", "index", "last"] {
        if let Some(value) = asked.attrs.get(kept) {
            told = told.attr(kept, value.clone());
        }
    }
    let list = NodeBuilder::new("list").children(users).build();
    answer(node, vec![told.children([result, list]).build()])
}

fn picture(world: &mut World, realm: &Realm, phone: &str, node: &Node) -> Node {
    let named = [attr(node, "target"), attr(node, "to")].into_iter().find(|j| !j.is_empty() && j != SERVER);
    let whom = named.unwrap_or_else(|| format!("{phone}@{SERVER}"));
    let number = world.number(&jid(&whom)).unwrap_or_default();
    let group = world.groups.contains_key(&whom);
    let place = if group {
        &mut world.groups.get_mut(&whom).unwrap().picture
    } else if let Some(person) = world.people.get_mut(&number) {
        &mut person.picture
    } else {
        return refuse(node, "404", "item-not-found");
    };
    if attr(node, "type") == "set" {
        let new = bytes(node.get_optional_child("picture"));
        if group && world.groups[&whom].members.get(phone) != Some(&true) {
            return refuse(node, "403", "forbidden");
        }
        // The servers of WhatsApp take a JPEG and nothing else.
        if !new.is_empty() && !new.starts_with(&[0xff, 0xd8]) {
            return refuse(node, "406", "not-acceptable");
        }
        let path = format!("/v/{}", realm.id());
        if !new.is_empty() {
            world.files.insert(path.clone(), new.clone());
        }
        let place = match world.groups.get_mut(&whom) {
            Some(group) => &mut group.picture,
            None => &mut world.people.get_mut(&number).unwrap().picture,
        };
        *place = (!new.is_empty()).then(|| path.into_bytes());
        return answer(node, vec![NodeBuilder::new("picture").attr("id", now()).build()]);
    }
    match place {
        Some(path) => {
            let path = String::from_utf8(path.clone()).unwrap();
            let told = NodeBuilder::new("picture").attr("id", "1").attr("type", "image");
            let told = told.attr("direct_path", path.clone()).attr("url", format!("https://pps.whatsapp.net{path}"));
            answer(node, vec![told.build()])
        }
        None => refuse(node, "404", "item-not-found"),
    }
}

/// The servers for files. What is uploaded is encrypted already, and stays so.
#[async_trait::async_trait]
impl HttpClient for Realm {
    async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> {
        let path = request.url.split_once("whatsapp.net").map_or("", |(_, rest)| rest);
        let path = path.split('?').next().unwrap_or_default().to_owned();
        let mut world = self.world.lock();
        let (status_code, body) = if request.method == "POST" {
            world.files.insert(path.clone(), request.body.map(|b| b.to_vec()).unwrap_or_default());
            let told = serde_json::json!({
                "url": format!("https://mmg.whatsapp.net{path}"), "direct_path": path, "handle": format!("handle:{path}"),
            });
            (200, told.to_string().into_bytes())
        } else {
            world.files.get(&path).map_or((404, Vec::new()), |file| (200, file.clone()))
        };
        Ok(HttpResponse::new(status_code, body))
    }
}
