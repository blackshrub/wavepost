//! WhatsApp's own protocol for whoever needs something that no operation covers.

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::LazyLock;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use parking_lot::Mutex;
use serde_json::Value;
use whatsapp_rust::features::{MexDoc, MexRequest};
use whatsapp_rust::prelude::*;
use whatsapp_rust::request::InfoQuery;
use whatsapp_rust::wacore_binary::node::{Attrs, NodeValue};
use whatsapp_rust::wacore_binary::{Node, NodeContent, NodeContentRef, NodeRef};

use super::actions::{Answer, answer, failed, jid};
use crate::core::ApiError;
use crate::ops::types::{self as t, NodeAnswer};

fn wrong(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

/// Attributes that hold an address go out as one, as WhatsApp's own programs do.
fn build(node: &t::Node, depth: usize) -> Result<Node, ApiError> {
    if node.tag.is_empty() || depth > 30 {
        return Err(wrong("node: every piece needs a tag, and at most 30 may stand in each other."));
    }
    let mut attrs = Attrs::new();
    for (name, value) in &node.attrs {
        let value: NodeValue = match value.contains('@').then(|| value.parse::<Jid>().ok()).flatten() {
            Some(jid) => jid.into(),
            None => value.clone().into(),
        };
        attrs.insert(Cow::Owned(name.clone()), value);
    }
    let given = [!node.children.is_empty(), node.text.is_some(), node.base64.is_some()];
    if given.into_iter().filter(|g| *g).count() > 1 {
        return Err(wrong(format!("node.{}: give children, text or base64, only one of them.", node.tag)));
    }
    let content = if let Some(text) = &node.text {
        Some(NodeContent::String(text.as_str().into()))
    } else if let Some(bytes) = &node.base64 {
        let bytes = STANDARD.decode(bytes).map_err(|_| wrong(format!("node.{}: this is not base64.", node.tag)))?;
        Some(NodeContent::Bytes(bytes))
    } else {
        let children: Result<Vec<_>, _> = node.children.iter().map(|c| build(c, depth + 1)).collect();
        Some(children?).filter(|c| !c.is_empty()).map(NodeContent::Nodes)
    };
    Ok(Node { tag: node.tag.clone().into(), attrs, content })
}

fn read(node: &NodeRef<'_>) -> t::Node {
    let mut out = t::Node { tag: node.tag.to_string(), ..t::Node::default() };
    out.attrs = node.attrs_iter().map(|(name, value)| (name.to_string(), value.to_string())).collect();
    match node.content.as_ref() {
        Some(NodeContentRef::String(text)) => out.text = Some(text.to_string()),
        Some(NodeContentRef::Bytes(bytes)) => match std::str::from_utf8(bytes) {
            Ok(text) if !text.chars().any(|c| c.is_control() && !c.is_whitespace()) => out.text = Some(text.into()),
            _ => out.base64 = Some(STANDARD.encode(bytes)),
        },
        Some(NodeContentRef::Nodes(nodes)) => out.children = nodes.iter().map(read).collect(),
        None => {}
    }
    out
}

pub(super) async fn node(client: &Client, node: t::Node) -> Answer {
    let own = node.attrs.get("id").cloned();
    if node.tag != "iq" {
        client.send_node(build(&node, 0)?).await.map_err(failed)?;
        return answer(NodeAnswer { id: own, answer: None });
    }
    let get = |name: &str| node.attrs.get(name).map(String::as_str);
    let namespace = get("xmlns").ok_or_else(|| wrong("node.attrs: an iq needs an xmlns."))?;
    let to = jid(get("to").unwrap_or("s.whatsapp.net"))?;
    let content = build(&node, 0)?.content;
    let mut query = match get("type") {
        Some("set") => InfoQuery::set(namespace, to, content),
        Some("get") | None => InfoQuery::get(namespace, to, content),
        Some(_) => return Err(wrong("node.attrs: the type of an iq is get or set.")),
    };
    query.target = get("target").map(jid).transpose()?;
    (query.id, query.timeout) = (own.clone(), Some(Duration::from_secs(30)));
    let told = client.send_iq(query).await.map_err(failed)?;
    answer(NodeAnswer { id: own, answer: Some(read(told.get())) })
}

/// The library wants names that live for ever. They are few, and each one is kept once.
fn kept(word: &str) -> Result<&'static str, ApiError> {
    static KEPT: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Mutex::default);
    let mut kept = KEPT.lock();
    if let Some(known) = kept.get(word) {
        return Ok(known);
    }
    if kept.len() >= 1000 || word.len() > 100 {
        return Err(wrong("document: this server has asked for a thousand different documents. Restart it to go on."));
    }
    let word: &'static str = Box::leak(word.to_owned().into_boxed_str());
    kept.insert(word);
    Ok(word)
}

pub(super) async fn query(client: &Client, document: &str, name: Option<&str>, variables: Value) -> Answer {
    if document.is_empty() || !document.bytes().all(|b| b.is_ascii_digit()) {
        return Err(wrong("document: this is a number, such as 9926858900719341."));
    }
    let doc = MexDoc { name: kept(name.unwrap_or("query"))?, id: kept(document)? };
    let variables = if variables.is_null() { Value::Object(serde_json::Map::new()) } else { variables };
    let told = client.mex().execute(MexRequest::new_raw(doc, &[], variables)).await.map_err(failed)?;
    answer(serde_json::json!({ "data": told.data, "errors": told.errors }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_piece_of_the_protocol_goes_out_and_comes_back() {
        let node: t::Node = serde_json::from_value(json!({
            "tag": "iq", "attrs": { "to": "6281@s.whatsapp.net", "type": "get", "xmlns": "w:profile:picture" },
            "children": [{ "tag": "picture", "attrs": { "query": "url" } }, { "tag": "key", "base64": "AP8=" }, { "tag": "note", "text": "Tea" }],
        }))
        .unwrap();
        let built = build(&node, 0).unwrap();
        assert_eq!(read(&built.as_node_ref()), node);
        let two =
            t::Node { tag: "x".into(), text: Some("a".into()), base64: Some("AA==".into()), ..t::Node::default() };
        assert!(build(&two, 0).unwrap_err().message.contains("only one of them"));
        assert_eq!(kept("tea").unwrap().as_ptr(), kept("tea").unwrap().as_ptr());
    }
}
