//! What programs of others rely on stays: `tests/updates/api.txt` says what the last release took and gave.
//!
//! Before a release: `KEEP=1 cargo test nothing_a_client_uses_went_away` writes that file anew from this version.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

type Facts = BTreeSet<String>;

/// One line for everything a schema says. `needed` is what a request must bring, `always` what an answer never leaves out.
fn walk(at: &str, schema: &Value, word: &str, out: &mut Facts) {
    if let Some(link) = schema["$ref"].as_str() {
        out.insert(format!("{at} as {}", link.rsplit('/').next().unwrap()));
    }
    match &schema["type"] {
        Value::String(kind) => _ = out.insert(format!("{at} as {kind}")),
        Value::Array(kinds) => out.extend(kinds.iter().map(|k| format!("{at} as {}", k.as_str().unwrap()))),
        _ => {}
    }
    let one = schema.get("const").into_iter();
    for value in schema["enum"].as_array().into_iter().flatten().chain(one) {
        out.insert(format!("{at} as {value}"));
    }
    if schema["items"].is_object() {
        walk(&format!("{at}[]"), &schema["items"], word, out);
    }
    for (name, inside) in schema["properties"].as_object().into_iter().flatten() {
        walk(&format!("{at}.{name}"), inside, word, out);
    }
    for name in schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        out.insert(format!("{at}.{name} {word}"));
    }
    for form in ["oneOf", "anyOf", "allOf"].iter().filter_map(|f| schema[f].as_array()).flatten() {
        let named = form["properties"]["type"]["const"].as_str().map(|kind| format!("{at}<{kind}>"));
        walk(named.as_deref().unwrap_or(at), form, word, out);
    }
}

fn links(schema: &Value, out: &mut Vec<String>) {
    match schema {
        Value::Object(fields) => {
            out.extend(fields.get("$ref").and_then(Value::as_str).map(|l| l.rsplit('/').next().unwrap().to_owned()));
            fields.values().for_each(|v| links(v, out));
        }
        Value::Array(list) => list.iter().for_each(|v| links(v, out)),
        _ => {}
    }
}

fn facts(document: &Value) -> Facts {
    let (mut out, parts) = (Facts::new(), &document["components"]);
    let mut used: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (path, verbs) in document["paths"].as_object().unwrap() {
        for (verb, op) in verbs.as_object().unwrap() {
            let at = format!("{} {path}", verb.to_uppercase());
            out.insert(at.clone());
            for asked in op["parameters"].as_array().into_iter().flatten().filter(|p| p["name"].is_string()) {
                let name = format!("{at} takes.{}", asked["name"].as_str().unwrap());
                walk(&name, &asked["schema"], "needed", &mut out);
                if asked["required"] == true {
                    out.insert(format!("{name} needed"));
                }
            }
            let body = &op["requestBody"]["content"]["application/json"]["schema"];
            walk(&format!("{at} takes"), body, "needed", &mut out);
            links(body, used.entry("needed").or_default());
            for (status, answer) in op["responses"].as_object().unwrap() {
                let schema = &answer["content"]["application/json"]["schema"];
                walk(&format!("{at} {status} gives"), schema, "always", &mut out);
                links(schema, used.entry("always").or_default());
            }
        }
    }
    for (word, mut names) in used {
        let mut seen = BTreeSet::new();
        while let Some(name) = names.pop() {
            if seen.insert(name.clone()) {
                let schema = &parts["schemas"][&name];
                walk(&name, schema, word, &mut out);
                links(schema, &mut names);
            }
        }
    }
    out
}

/// What would stop a program that was written for the old version.
fn broken(old: &Facts, new: &Facts) -> Vec<String> {
    let known = |at: &str| {
        old.range(at.to_owned()..).take_while(|l| l.starts_with(at)).any(|l| {
            let rest = &l[at.len()..];
            rest.is_empty() || rest.starts_with([' ', '.', '[', '<'])
        })
    };
    // Whoever left something out before may go on doing so.
    let gone = old.difference(new).filter(|l| !l.ends_with(" needed")).map(|l| format!("gone: {l}"));
    let asked = new.difference(old).filter_map(|l| {
        let (parent, _) = l.strip_suffix(" needed")?.rsplit_once('.')?;
        known(parent).then(|| format!("asked for now: {l}"))
    });
    gone.chain(asked).collect()
}

#[test]
fn nothing_a_client_uses_went_away() {
    let read = |text: &str| facts(&serde_json::from_str(text).unwrap());
    let now = facts(&wavepost::ops::openapi::document(&wavepost::ops::all(), ""));
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/updates/api.txt");
    if std::env::var_os("KEEP").is_some() {
        // OF is the description of another version, to begin from that one.
        let kept = std::env::var("OF").map_or(now.clone(), |path| read(&std::fs::read_to_string(path).unwrap()));
        std::fs::write(file, kept.into_iter().collect::<Vec<_>>().join("\n") + "\n").unwrap();
    }
    let kept: Facts = std::fs::read_to_string(file).unwrap().lines().map(str::to_owned).collect();
    assert!(kept.len() > 3_000, "{} lines", kept.len());
    let broken = broken(&kept, &now);
    assert!(broken.is_empty(), "{} things a client may use changed:\n{}", broken.len(), broken.join("\n"));
}

#[test]
fn a_change_that_breaks_programs_is_found() {
    let of = |lines: &[&str]| -> Facts { lines.iter().map(|&l| l.to_owned()).collect() };
    let old =
        of(&["GET /a", "GET /a takes.x as string", "GET /a 200 gives.id as string", "GET /a 200 gives.id always"]);
    let with = |more: &[&str]| old.union(&of(more)).cloned().collect::<Facts>();
    assert!(broken(&old, &with(&["GET /b", "GET /b takes.y needed", "GET /a takes.z as string"])).is_empty());
    assert_eq!(broken(&old, &with(&["GET /a takes.x needed"])), ["asked for now: GET /a takes.x needed"]);
    for line in &old {
        let mut less = old.clone();
        less.remove(line);
        assert_eq!(broken(&old, &less), [format!("gone: {line}")]);
    }
}
