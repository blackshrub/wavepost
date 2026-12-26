//! Models that speak like OpenAI. The conversation comes from our own list of messages, so the model also knows what a
//! person of yours wrote in between, and nothing depends on a store of the provider.

use reqwest::Client;
use serde_json::{Map, Value, json};

use super::say::{Say, with_pictures};
use super::service::{Answer, Given, OpenaiApi, Service, Tool, Turn, ask, ask_json, base, post, with_key};

/// A model that calls programs again and again is stopped after so many rounds.
const ROUNDS: usize = 8;
const PERSON: &str = "hand_over_to_a_person";

struct Call {
    id: String,
    name: String,
    with: Map<String, Value>,
}

async fn pieces(files: &[Given], chat: bool) -> Vec<Value> {
    let mut all = Vec::new();
    for f in files {
        let known = f.kind == "image" || f.mime == "application/pdf";
        let Some(data) = (if known { f.data().await } else { None }) else {
            all.push((chat, format!("[They sent a file: {}, {}]", f.name, f.mime)).into_piece());
            continue;
        };
        all.push(match (f.kind == "image", chat) {
            (true, true) => json!({ "type": "image_url", "image_url": { "url": data } }),
            (true, false) => json!({ "type": "input_image", "image_url": data }),
            (false, true) => json!({ "type": "file", "file": { "filename": f.name, "file_data": data } }),
            (false, false) => json!({ "type": "input_file", "filename": f.name, "file_data": data }),
        });
    }
    all
}

trait Piece {
    fn into_piece(self) -> Value;
}

impl Piece for (bool, String) {
    fn into_piece(self) -> Value {
        json!({ "type": if self.0 { "text" } else { "input_text" }, "text": self.1 })
    }
}

/// `{{name}}` in the instructions, from what is known about the person.
fn filled(text: &str, about: &Map<String, Value>) -> String {
    let phone = about.get("phone").and_then(Value::as_str).unwrap_or_default();
    crate::template::fill_text(text, &Value::Object(about.clone()), phone)
}

pub async fn answer(service: &Service, http: &Client, turn: &Turn) -> Answer {
    let Service::Openai { key, model, instructions, api, more, tools, may_call_person, .. } = service else {
        return Ok(Vec::new());
    };
    let (chat, url) = (*api == OpenaiApi::Chat, service.url());
    let url = base(&url, &["/chat/completions", "/responses"]);
    let system = filled(instructions, &turn.about);
    let mut talk = Vec::new();
    if chat && !system.is_empty() {
        talk.push(json!({ "role": "system", "content": system }));
    }
    for (ours, words) in &turn.before {
        talk.push(json!({ "role": if *ours { "assistant" } else { "user" }, "content": words }));
    }
    let mut now = pieces(&turn.files, chat).await;
    if now.is_empty() {
        talk.push(json!({ "role": "user", "content": turn.text }));
    } else {
        now.insert(0, (chat, turn.text.clone()).into_piece());
        talk.push(json!({ "role": "user", "content": now }));
    }
    let mut offers: Vec<Value> = tools.iter().map(|t| offer(&t.name, &t.description, &t.parameters, chat)).collect();
    if *may_call_person {
        let why = "Use this when the person asks for a human, is upset, or needs what you cannot do. A person of the team then goes on.";
        offers.push(offer(PERSON, why, &Map::new(), chat));
    }
    let mut all = Vec::new();
    for _ in 0..ROUNDS {
        let mut body = json!(more);
        if !model.is_empty() {
            body["model"] = json!(model);
        }
        if !offers.is_empty() {
            // Beside the tools of the provider, which stand in `more`.
            let mut tools: Vec<Value> = more.get("tools").and_then(Value::as_array).cloned().unwrap_or_default();
            tools.extend(offers.iter().cloned());
            body["tools"] = json!(tools);
        }
        if chat {
            body["messages"] = json!(talk);
        } else {
            body["input"] = json!(talk);
            body.as_object_mut().map(|b| b.entry("store").or_insert(json!(false)));
            if !system.is_empty() {
                body["instructions"] = json!(system);
            }
        }
        let path = if chat { "chat/completions" } else { "responses" };
        let v = ask_json(with_key(post(http, &format!("{url}/{path}"), &body), key.as_ref())).await?;
        let (words, calls) = if chat { said_in_chat(&v, &mut talk)? } else { said_in_response(&v, &mut talk)? };
        // Some models write down what they think. Nobody in the chat should read that.
        all.extend(with_pictures(without_thoughts(&words)));
        if calls.is_empty() {
            break;
        }
        for call in calls {
            let result = if call.name == PERSON {
                all.push(Say::Person);
                "A person was told and goes on here.".into()
            } else {
                match tools.iter().find(|t| t.name == call.name) {
                    Some(tool) => use_tool(http, tool, &call.with, turn).await,
                    None => "There is no such tool.".into(),
                }
            };
            talk.push(if chat {
                json!({ "role": "tool", "tool_call_id": call.id, "content": result })
            } else {
                json!({ "type": "function_call_output", "call_id": call.id, "output": result })
            });
        }
        if all.iter().any(|s| matches!(s, Say::Person)) {
            break;
        }
    }
    Ok(all)
}

fn offer(name: &str, about: &str, parameters: &Map<String, Value>, chat: bool) -> Value {
    let mut parameters = parameters.clone();
    parameters.entry("type").or_insert(json!("object"));
    parameters.entry("properties").or_insert(json!({}));
    if chat {
        json!({ "type": "function", "function": { "name": name, "description": about, "parameters": parameters } })
    } else {
        json!({ "type": "function", "name": name, "description": about, "parameters": parameters, "strict": false })
    }
}

fn without_thoughts(text: &str) -> &str {
    text.trim_start().strip_prefix("<think>").and_then(|t| Some(t.split_once("</think>")?.1)).unwrap_or(text).trim()
}

fn read_with(v: &Value) -> Map<String, Value> {
    let parsed = v.as_str().and_then(|t| serde_json::from_str::<Value>(t).ok()).unwrap_or_else(|| v.clone());
    parsed.as_object().cloned().unwrap_or_default()
}

fn said_in_chat(v: &Value, talk: &mut Vec<Value>) -> Result<(String, Vec<Call>), String> {
    let message = v.pointer("/choices/0/message").ok_or("The server gave no answer.")?;
    let words = match &message["content"] {
        Value::Array(parts) => parts.iter().filter_map(|p| p["text"].as_str()).collect::<String>(),
        other => other.as_str().unwrap_or_default().into(),
    };
    let calls: Vec<_> = message["tool_calls"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| Call {
            id: c["id"].as_str().unwrap_or_default().into(),
            name: c["function"]["name"].as_str().unwrap_or_default().into(),
            with: read_with(&c["function"]["arguments"]),
        })
        .collect();
    talk.push(message.clone());
    Ok((words, calls))
}

fn said_in_response(v: &Value, talk: &mut Vec<Value>) -> Result<(String, Vec<Call>), String> {
    let output = v["output"].as_array().ok_or("The server gave no answer.")?;
    let parts =
        output.iter().filter(|o| o["type"] == "message").flat_map(|o| o["content"].as_array().into_iter().flatten());
    let words = parts.filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join("\n");
    let calls: Vec<_> = output
        .iter()
        .filter(|o| o["type"] == "function_call")
        .map(|c| Call {
            id: c["call_id"].as_str().unwrap_or_default().into(),
            name: c["name"].as_str().unwrap_or_default().into(),
            with: read_with(&c["arguments"]),
        })
        .collect();
    // Its thoughts have a number that only a store of the provider knows, and we ask it to keep nothing.
    talk.extend(output.iter().filter(|o| o["type"] != "reasoning").cloned());
    Ok((words, calls))
}

async fn use_tool(http: &Client, tool: &Tool, with: &Map<String, Value>, turn: &Turn) -> String {
    let body = json!({ "tool": tool.name, "with": with, "from": turn.about, "conversation": turn.talk });
    let mut request = post(http, &tool.url, &body);
    for (name, value) in &tool.headers {
        request = request.header(name, value);
    }
    match ask(request).await {
        Ok(text) => text.chars().take(40_000).collect(),
        // The model can say that something did not work, and try another way.
        Err(why) => format!("This did not work: {why}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thoughts_stay_out_of_the_chat() {
        assert_eq!(without_thoughts("<think>They want a price.</think>\n\nIt costs 5."), "It costs 5.");
        assert_eq!(without_thoughts("It costs <5."), "It costs <5.");
    }
}
