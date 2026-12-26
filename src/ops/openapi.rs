//! The OpenAPI 3.1 description of every operation.

use std::collections::{BTreeMap, BTreeSet};

use schemars::generate::SchemaSettings;
use serde_json::{Map, Value, json};

use super::{Registry, Verb};

fn path_fields(path: &str) -> Vec<&str> {
    path.split('{').skip(1).filter_map(|part| part.split('}').next()).collect()
}

/// Where the schemas of answers stand until they get their place among those of requests.
const ANSWERS: &str = "#/components/answers/";

/// Changes every reference in a schema.
fn follow(schema: &mut Value, to: &impl Fn(&str) -> Option<String>) {
    match schema {
        Value::Object(fields) => {
            if let Some(Value::String(link)) = fields.get_mut("$ref")
                && let Some(new) = to(link)
            {
                *link = new;
            }
            fields.values_mut().for_each(|v| follow(v, to));
        }
        Value::Array(list) => list.iter_mut().for_each(|v| follow(v, to)),
        _ => {}
    }
}

/// The same type can promise more in an answer than it asks for in a request: what has a default may be left out
/// there and always comes back. Only such types get a second name.
fn places(requests: &Map<String, Value>, answers: &Map<String, Value>) -> BTreeMap<String, String> {
    let mut apart: BTreeSet<&str> = BTreeSet::new();
    loop {
        let before = apart.len();
        for (name, answer) in answers {
            let mut same = answer.clone();
            follow(&mut same, &|link| {
                let name = link.strip_prefix(ANSWERS)?;
                Some(if apart.contains(name) { link.into() } else { format!("#/components/schemas/{name}") })
            });
            if requests.get(name).is_some_and(|request| *request != same) {
                apart.insert(name);
            }
        }
        if apart.len() == before {
            break;
        }
    }
    let place = |name: &String| if apart.contains(name.as_str()) { format!("{name}Answer") } else { name.clone() };
    answers.keys().map(|name| (name.clone(), place(name))).collect()
}

pub fn document(registry: &Registry, base: &str) -> Value {
    let named = |path: &str| SchemaSettings::draft2020_12().with(|s| s.definitions_path = path.to_owned().into());
    let mut generator = named("/components/schemas").into_generator();
    let mut answers = named("/components/answers").for_serialize().into_generator();
    let mut paths: Map<String, Value> = Map::new();
    let mut areas: Vec<&str> = Vec::new();
    for op in registry.ops() {
        if !areas.contains(&op.area()) {
            areas.push(op.area());
        }
        let mut whole = SchemaSettings::draft2020_12().with(|s| s.inline_subschemas = true).into_generator();
        let input = (op.input)(&mut whole).to_value();
        let required: Vec<&str> =
            input.get("required").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
        let empty = Map::new();
        let fields = input.get("properties").and_then(Value::as_object).unwrap_or(&empty);
        let in_path = path_fields(op.path);

        let mut parameters: Vec<Value> = in_path
            .iter()
            .map(|name| {
                let device = json!({
                    "type": "string",
                    "description": "The id of a device, or `default` for the only one there is.",
                });
                let schema = if *name == "device" { &device } else { fields.get(*name).unwrap_or(&Value::Null) };
                let schema = if schema.is_null() { json!({ "type": "string" }) } else { schema.clone() };
                json!({ "name": name, "in": "path", "required": true, "schema": schema })
            })
            .collect();
        let mut operation = json!({
            "operationId": op.name.replace('.', "_"),
            "summary": op.summary,
            "tags": [op.area()],
            "x-permission": op.scope.name(),
        });
        let rest = || fields.iter().filter(|(name, _)| !in_path.contains(&name.as_str()));
        if matches!(op.verb, Verb::Get | Verb::Delete) {
            for (name, schema) in rest() {
                let needed = required.contains(&name.as_str());
                parameters.push(json!({ "name": name, "in": "query", "required": needed, "schema": schema }));
            }
        } else if rest().next().is_some() || input.get("oneOf").is_some() {
            let body = if in_path.iter().all(|p| !fields.contains_key(*p)) {
                (op.input)(&mut generator).to_value()
            } else {
                let kept: Map<String, Value> = rest().map(|(k, v)| (k.clone(), v.clone())).collect();
                let needed: Vec<&&str> = required.iter().filter(|r| !in_path.contains(r)).collect();
                json!({ "type": "object", "properties": kept, "required": needed })
            };
            operation["requestBody"] =
                json!({ "required": true, "content": { "application/json": { "schema": body } } });
        }
        if !matches!(op.verb, Verb::Get) {
            parameters.push(json!({ "$ref": "#/components/parameters/IdempotencyKey" }));
        }
        operation["parameters"] = parameters.into();
        let good = if op.is_file {
            json!({ "*/*": { "schema": { "type": "string", "format": "binary" } } })
        } else {
            json!({ "application/json": { "schema": (op.output)(&mut answers).to_value() } })
        };
        operation["responses"] = json!({
            op.status.to_string(): {
                "description": "Success",
                "content": good,
            },
            "default": { "$ref": "#/components/responses/Error" },
        });
        let path = paths.entry(format!("/v1{}", op.path)).or_insert_with(|| json!({}));
        path[op.verb.name()] = operation;
    }
    let mut schemas = generator.take_definitions(true);
    let found = answers.take_definitions(true);
    let places = places(&schemas, &found);
    let to = |link: &str| {
        let name = link.strip_prefix(ANSWERS)?;
        Some(format!("#/components/schemas/{}", places.get(name).map_or(name, String::as_str)))
    };
    for (name, mut schema) in found {
        follow(&mut schema, &to);
        schemas.insert(places.get(&name).cloned().unwrap_or(name), schema);
    }
    let mut paths = Value::Object(paths);
    follow(&mut paths, &to);
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "Wigwag",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "WhatsApp gateway. Every operation here is also an MCP tool with the same name.",
        },
        // Clients put the paths, which begin with a slash, right behind this.
        "servers": [{ "url": if base.is_empty() { "/" } else { base } }],
        "security": [{ "key": [] }, { "login": [] }],
        "tags": areas.iter().map(|a| json!({ "name": a })).collect::<Vec<_>>(),
        "paths": paths,
        "components": {
            "schemas": schemas,
            "securitySchemes": {
                "key": { "type": "http", "scheme": "bearer" },
                "login": { "type": "http", "scheme": "basic" },
            },
            "parameters": {
                "IdempotencyKey": {
                    "name": "Idempotency-Key",
                    "in": "header",
                    "description": "Repeat a request with the same key and it happens once.",
                    "schema": { "type": "string", "maxLength": 255 },
                },
            },
            "responses": {
                "Error": {
                    "description": "The request was refused or failed.",
                    "content": { "application/json": { "schema": {
                        "type": "object",
                        "required": ["error"],
                        "properties": { "error": {
                            "type": "object",
                            "required": ["code", "message"],
                            "properties": { "code": { "type": "string" }, "message": { "type": "string" } },
                        } },
                    } } },
                },
            },
        },
    })
}
