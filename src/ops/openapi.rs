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

/// The live streams are no operations, because they go on instead of giving one answer. So they have no `operationId`.
fn streams(paths: &mut Map<String, Value>) {
    let asked = |name: &str, place: &str, kind: &str, about: &str| {
        let needed = place == "path";
        json!({ "name": name, "in": place, "required": needed, "description": about, "schema": { "type": kind } })
    };
    let events = json!({
        "summary": "Follow everything that happens, live: server-sent events, or a WebSocket when the client asks for one.",
        "tags": ["events"],
        "x-permission": "read",
        "parameters": [
            asked("device", "query", "string", "Only what happens at this device."),
            asked("events", "query", "string", "Comma separated names, `message.*` for a group."),
            asked("after", "query", "integer", "The id of the last event you have. What came after it is sent first."),
            asked("Last-Event-ID", "header", "integer", "The same as `after`. Browsers send it by themselves."),
        ],
        "responses": {
            "200": {
                "description": "A stream that stays open.",
                "content": { "text/event-stream": { "schema": { "type": "string" } } },
            },
            "101": { "description": "A WebSocket with one JSON text for each event." },
            "default": { "$ref": "#/components/responses/Error" },
        },
    });
    let socket = |summary: &str, buffered: bool| {
        let mut parameters = vec![
            asked("device", "path", "string", "The id of a device."),
            asked("call", "path", "string", "The id of the call."),
        ];
        if buffered {
            let about = "How much sound may wait for its turn. 300 when left out.";
            parameters.push(asked("buffer_ms", "query", "integer", about));
        }
        json!({
            "summary": summary,
            "tags": ["calls"],
            "x-permission": "send",
            "parameters": parameters,
            "responses": {
                "101": { "description": "A WebSocket. Without an API key its first text is the token of the call." },
                "default": { "$ref": "#/components/responses/Error" },
            },
        })
    };
    let sound = socket("Hear a call and speak in it over a WebSocket: 16-bit sound, 16 kHz, both ways.", true);
    let pictures = socket("See the camera of a video call and show pictures in it over a WebSocket.", false);
    let bridge = json!({
        "summary": "The WhatsApp bridge that agents such as PicoClaw speak, over a WebSocket: one JSON object for each text message, both ways.",
        "tags": ["devices"],
        "x-permission": "send",
        "parameters": [
            asked("device", "path", "string", "The id of a device."),
            asked("token", "query", "string", "The API key, for a program that cannot send a header."),
            asked("own", "query", "boolean", "Also what is written on the phone of this number."),
            asked("starts_with", "query", "string", "Only messages that begin so, such as `@bot`."),
        ],
        "responses": {
            "101": { "description": "A WebSocket." },
            "default": { "$ref": "#/components/responses/Error" },
        },
    });
    paths.insert("/v1/devices/{device}/bridge".into(), json!({ "get": bridge }));
    paths.insert("/v1/events".into(), json!({ "get": events }));
    paths.insert("/v1/devices/{device}/calls/{call}/audio".into(), json!({ "get": sound }));
    paths.insert("/v1/devices/{device}/calls/{call}/video".into(), json!({ "get": pictures }));
}

/// How a form holds the file that this field takes: as it is, or several under one name. Nothing for other fields.
fn sent(schema: &Value) -> Option<Value> {
    let binary = |about: &Value| json!({ "type": "string", "format": "binary", "description": about });
    let is_file = |s: &Value| s["properties"].get("base64").is_some() && s["properties"].get("url").is_some();
    let one = |s: &Value| is_file(s) || s["anyOf"].as_array().is_some_and(|any| any.iter().any(is_file));
    if one(schema) {
        return Some(binary(&"The file itself.".into()));
    }
    let item = schema.get("items")?.get("properties")?.get("file")?;
    let about = "The files themselves, each in a part of its own with this name.";
    one(item).then(|| json!({ "type": "array", "items": binary(&"One file.".into()), "description": about }))
}

/// What WavePost sends to the address of a webhook, one entry for each event of `docs/events.md`.
fn webhooks() -> Value {
    let field = |[_, kind, words]: &[&str; 3]| {
        let all = [
            ("text", "string"),
            ("time", "string"),
            ("yes or no", "boolean"),
            ("number", "number"),
            ("list", "array"),
            ("object", "object"),
            ("null", "null"),
        ];
        let kinds: Vec<&str> = all.iter().filter(|(word, _)| kind.contains(word)).map(|(_, name)| *name).collect();
        let mut schema = json!({ "type": if let [one] = kinds[..] { json!(one) } else { json!(kinds) } });
        schema["description"] = json!(words);
        if kind.contains("time") {
            schema["format"] = "date-time".into();
        }
        schema
    };
    let one = |event: &crate::events::Told| {
        let fields: Map<String, Value> = event.fields.iter().map(|f| (f[0].to_owned(), field(f))).collect();
        let always = event.fields.iter().filter(|f| !f[1].ends_with("not always")).map(|f| f[0]);
        let payload = json!({ "type": "object", "properties": fields, "required": always.collect::<Vec<_>>() });
        let body = json!({
            "type": "object",
            "required": ["event", "device_id", "timestamp", "payload"],
            "properties": {
                "event": { "const": event.name },
                "device_id": { "type": "string", "description": "The device it happened at." },
                "device_jid": { "type": "string", "description": "Its number, once it is linked." },
                "timestamp": { "type": "string", "format": "date-time" },
                "payload": payload,
            },
        });
        let post = json!({
            "summary": event.words,
            "tags": ["webhooks"],
            "security": [],
            "requestBody": { "required": true, "content": { "application/json": { "schema": body } } },
            "responses": { "2XX": { "description": "Taken. After any other answer it comes again." } },
        });
        (event.name.to_owned(), json!({ "post": post }))
    };
    // This one has no webhook, because `message.ack` and the others say the same there.
    let live = |event: &&crate::events::Told| !event.words.contains("Live stream only");
    Value::Object(crate::events::list().iter().filter(live).map(one).collect())
}

/// Gives a sentence to every field that has none of its own.
fn explain(registry: &Registry, paths: &mut Map<String, Value>, schemas: &mut Map<String, Value>) {
    let missing = |schema: &Value| {
        let more = ["anyOf", "allOf"].iter().filter_map(|of| schema[of].as_array()).flatten();
        std::iter::once(schema).chain(more).all(|s| s["description"].is_null())
    };
    for op in registry.ops() {
        let Some(there) = paths.get_mut(&format!("/v1{}", op.path)).and_then(|p| p.get_mut(op.verb.name())) else {
            continue;
        };
        for one in there.get_mut("parameters").and_then(Value::as_array_mut).into_iter().flatten() {
            let Some(name) = one["name"].as_str() else { continue };
            if let Some(words) = super::words::of(op.name, name).filter(|_| missing(&one["schema"])) {
                one["description"] = words.into();
            }
        }
        let bodies = there.pointer_mut("/requestBody/content").and_then(Value::as_object_mut);
        for body in bodies.into_iter().flat_map(|c| c.values_mut()) {
            let mut schema = &mut body["schema"];
            if let Some(name) = schema["$ref"].as_str().and_then(|r| r.strip_prefix("#/components/schemas/")) {
                let Some(shared) = schemas.get_mut(name) else { continue };
                schema = shared;
            }
            for (name, field) in schema.get_mut("properties").and_then(Value::as_object_mut).into_iter().flatten() {
                if let Some(words) = super::words::of(op.name, name).filter(|_| missing(field)) {
                    field["description"] = words.into();
                }
            }
        }
    }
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
            let mut content = json!({ "application/json": { "schema": body } });
            let mut form = Map::new();
            for (name, schema) in rest() {
                form.insert(name.clone(), sent(schema).unwrap_or_else(|| schema.clone()));
            }
            if rest().any(|(_, schema)| sent(schema).is_some()) {
                let needed: Vec<&&str> = required.iter().filter(|r| !in_path.contains(r)).collect();
                let form = json!({ "type": "object", "properties": form, "required": needed });
                content["multipart/form-data"] = json!({ "schema": form });
            }
            operation["requestBody"] = json!({ "required": true, "content": content });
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
    explain(registry, &mut paths, &mut schemas);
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
    streams(&mut paths);
    let mut paths = Value::Object(paths);
    follow(&mut paths, &to);
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "WavePost",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "WhatsApp gateway. Every operation here is also an MCP tool with the same name.",
        },
        // Clients put the paths, which begin with a slash, right behind this.
        "servers": [{ "url": if base.is_empty() { "/" } else { base } }],
        "security": [{ "key": [] }, { "login": [] }],
        "tags": areas.iter().map(|a| json!({ "name": a })).collect::<Vec<_>>(),
        "paths": paths,
        "webhooks": webhooks(),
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
                    "description": "Repeat a request with the same key within a day and it happens once: you get the first answer again. A key that was used for a different request is refused with 409.",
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
