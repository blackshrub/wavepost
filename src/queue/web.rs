//! Servers that take events over HTTP with a signature: Amazon SQS and what speaks like it, and Pusher.

use hmac::{Hmac, KeyInit, Mac};
use md5::{Digest, Md5};
use reqwest::{Client, Method, Url};
use serde_json::{Value, json};
use sha2::Sha256;

use super::{Address, Event};
use crate::bucket::{Signer, hash_of};
use crate::webhook::cause;

fn base(to: &Address) -> String {
    let scheme = if to.scheme.ends_with("+http") { "http" } else { "https" };
    let port = to.port.map(|port| format!(":{port}")).unwrap_or_default();
    format!("{scheme}://{}{port}", to.host)
}

fn read(url: &str) -> Result<Url, String> {
    url.parse().map_err(|_| "it names no server".into())
}

/// The address of the queue and the region it is in.
pub fn queue(to: &Address) -> Result<(String, String), String> {
    if to.user.is_empty() || to.password.is_empty() {
        return Err("write the key of Amazon in front of the server, as sqs://KEYID:SECRET@sqs.REGION.amazonaws.com/ACCOUNT/QUEUE".into());
    }
    if to.path.is_empty() {
        return Err("it names no queue".into());
    }
    let of_host = to.host.strip_prefix("sqs.").and_then(|rest| rest.split_once('.')).map(|(region, _)| region);
    let region = to.wish("region").or(of_host).unwrap_or("us-east-1").to_owned();
    read(&base(to))?;
    Ok((format!("{}/{}", base(to), to.path), region))
}

pub async fn to_sqs(http: &Client, to: &Address, event: &Event<'_>) -> Result<(), String> {
    let (address, region) = queue(to)?;
    let text = |value: &str| json!({ "DataType": "String", "StringValue": value });
    let mut wish = json!({
        "QueueUrl": address, "MessageBody": event.body,
        "MessageAttributes": { "id": text(event.id), "event": text(event.name), "device": text(event.device) },
    });
    let in_order = address.ends_with(".fifo");
    if in_order {
        wish["MessageGroupId"] = event.device.into();
        wish["MessageDeduplicationId"] = event.id.into();
    }
    let ask = async |what: &str, wish: &Value| {
        let (url, body) = (read(&format!("{}/", base(to)))?, wish.to_string());
        let keys = Signer { key_id: &to.user, secret: &to.password, region: &region, service: "sqs" };
        let mut request = http
            .post(url.clone())
            .header("content-type", "application/x-amz-json-1.0")
            .header("x-amz-target", format!("AmazonSQS.{what}"));
        for (name, value) in keys.sign("POST", &url, &hash_of(body.as_bytes()), jiff::Timestamp::now()) {
            request = request.header(name, value);
        }
        let answer = request.body(body).send().await.map_err(|e| cause(&e))?;
        let (status, good) = (answer.status(), answer.status().is_success());
        let told: Value = serde_json::from_slice(&answer.bytes().await.unwrap_or_default()).unwrap_or_default();
        let kind = told["__type"].as_str().and_then(|kind| kind.rsplit(['#', '.']).next()).unwrap_or(status.as_str());
        let why = told["message"].as_str().or(told["Message"].as_str()).unwrap_or_default();
        Ok::<_, String>(if good { None } else { Some((kind.to_owned(), format!("SQS refused it: {kind}, {why}"))) })
    };
    let Some((kind, why)) = ask("SendMessage", &wish).await? else { return Ok(()) };
    if !matches!(kind.as_str(), "QueueDoesNotExist" | "NonExistentQueue") {
        return Err(why);
    }
    let mut queue = json!({ "QueueName": to.path.rsplit('/').next() });
    if in_order {
        queue["Attributes"] = json!({ "FifoQueue": "true" });
    }
    if let Some((_, why)) = ask("CreateQueue", &queue).await? {
        return Err(why);
    }
    ask("SendMessage", &wish).await?.map_or(Ok(()), |(_, why)| Err(why))
}

/// The number of the app.
pub fn app(to: &Address) -> Result<&str, String> {
    if to.user.is_empty() || to.password.is_empty() {
        return Err(
            "write the key of Pusher in front of the server, as pusher://KEY:SECRET@api-eu.pusher.com/APP".into()
        );
    }
    if to.path.is_empty() || to.path.contains('/') {
        return Err("behind the server stands the number of the app, and nothing more".into());
    }
    read(&base(to))?;
    Ok(&to.path)
}

fn proof(secret: &str, path: &str, query: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC takes a key of any length");
    mac.update(format!("POST\n{path}\n{query}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub async fn to_pusher(http: &Client, to: &Address, event: &Event<'_>) -> Result<(), String> {
    let path = format!("/apps/{}/events", app(to)?);
    let channel = to.wish("channel").unwrap_or("wavepost").replace("{device}", event.device);
    let body = json!({ "name": event.name, "channel": channel, "data": event.body }).to_string();
    let query = format!(
        "auth_key={}&auth_timestamp={}&auth_version=1.0&body_md5={}",
        to.user,
        crate::core::now(),
        hex::encode(Md5::digest(&body))
    );
    let proof = proof(&to.password, &path, &query);
    let url = read(&format!("{}{path}?{query}&auth_signature={proof}", base(to)))?;
    let request = http.request(Method::POST, url).header("content-type", "application/json").body(body);
    let answer = request.send().await.map_err(|e| cause(&e))?;
    let status = answer.status();
    if status.is_success() {
        return Ok(());
    }
    let why = answer.text().await.unwrap_or_default();
    Err(format!("Pusher refused it: {status}, {}", why.trim().chars().take(300).collect::<String>()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_signature_is_the_one_in_the_guide_of_pusher() {
        let body = r#"{"name":"foo","channels":["project-3"],"data":"{\"some\":\"data\"}"}"#;
        let sum = hex::encode(Md5::digest(body));
        let query = format!("auth_key=278d425bdf160c739803&auth_timestamp=1353088179&auth_version=1.0&body_md5={sum}");
        assert_eq!(
            proof("7ad3773142a6692b25b8", "/apps/3/events", &query),
            "da454824c97ba181a32ccc17a72625ba02771f50b50e1e7430e47a1f3f457e6c"
        );
    }
}
