//! The data endpoint of WhatsApp Flows. A phone that fills in a form asks here for the next screen. The questions come
//! sealed with a key that Meta knows the public half of. WavePost opens them, asks your own address, and seals the answer.

use std::sync::Arc;
use std::time::Duration;

use aes_gcm::aead::consts::U16;
use aes_gcm::aead::{Aead, KeyInit as _};
use aes_gcm::aes::Aes128;
use aes_gcm::{AesGcm, Nonce};
use anyhow::anyhow;
use aws_lc_rs::encoding::{AsDer, Pkcs8V1Der, PublicKeyX509Der};
use aws_lc_rs::rsa::{KeySize, OAEP_SHA256_MGF1SHA256, OaepPrivateDecryptingKey, PrivateDecryptingKey};
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use rusqlite::{OptionalExtension, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::knock::proven;
use crate::core::{ApiError, Core};

/// Meta waits ten seconds for a screen.
const PATIENCE: Duration = Duration::from_secs(9);

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FlowEndpointWish {
    /// Your address that says which screen comes next. It gets what the person filled in as JSON, and answers with
    /// `{"screen": "...", "data": {...}}`. Without it, this only answers Meta's checks.
    #[serde(default)]
    pub forward_url: Option<String>,
    /// Your own RSA key of 2048 bits or more, as `openssl genpkey` writes it. One is made here when left out, and then it
    /// never leaves this server.
    #[serde(default)]
    pub private_key: Option<String>,
}

/// The data endpoint for the flows of a device.
#[derive(Debug, Serialize, JsonSchema)]
pub struct FlowEndpoint {
    /// Enter this as `endpoint_uri` of a flow. Without `gateway` in cloud.connect it is only the path.
    pub address: String,
    pub forward_url: Option<String>,
    /// The key that Meta seals with.
    pub public_key: Option<String>,
    /// Your address can check the header `X-Hub-Signature-256` with this word, like that of a webhook.
    pub secret: Option<String>,
    /// `VALID` when Meta has this key and trusts it. `MISMATCH` when the number was registered again: set the endpoint once more.
    pub at_meta: Option<String>,
}

struct Stored {
    key: Vec<u8>,
    public_key: String,
    forward_url: Option<String>,
    secret: String,
}

fn pem(name: &str, der: &[u8]) -> String {
    let text = BASE64_STANDARD.encode(der);
    let lines: Vec<&str> = text.as_bytes().chunks(64).filter_map(|line| std::str::from_utf8(line).ok()).collect();
    format!("-----BEGIN {name}-----\n{}\n-----END {name}-----\n", lines.join("\n"))
}

/// Reads or makes the key: the private half as it is stored, and the public one as Meta wants it.
fn pair(given: Option<&str>) -> Result<(Vec<u8>, String), ApiError> {
    let no = || {
        ApiError::new(
            400,
            "VALIDATION_ERROR",
            "private_key: a PEM that begins with BEGIN PRIVATE KEY, RSA with 2048 bits or more.",
        )
    };
    let broke = |_| ApiError::from(anyhow!("no key could be made"));
    let key = match given.map(str::trim).filter(|k| !k.is_empty()) {
        Some(text) => {
            let inner = text
                .strip_prefix("-----BEGIN PRIVATE KEY-----")
                .and_then(|t| t.strip_suffix("-----END PRIVATE KEY-----"));
            let inner: String = inner.ok_or_else(no)?.chars().filter(|c| !c.is_whitespace()).collect();
            let key = PrivateDecryptingKey::from_pkcs8(&BASE64_STANDARD.decode(inner).map_err(|_| no())?);
            key.ok().filter(|k| k.key_size_bits() >= 2048).ok_or_else(no)?
        }
        None => PrivateDecryptingKey::generate(KeySize::Rsa2048).map_err(broke)?,
    };
    let private = AsDer::<Pkcs8V1Der>::as_der(&key).map_err(broke)?.as_ref().to_vec();
    let public = AsDer::<PublicKeyX509Der>::as_der(&key.public_key()).map_err(broke)?;
    Ok((private, pem("PUBLIC KEY", public.as_ref())))
}

/// The key of one question. The answer is sealed with the same one and the opposite of every bit of its start.
struct Sealing {
    cipher: AesGcm<Aes128, U16>,
    start: [u8; 16],
}

impl Sealing {
    fn open(private: &[u8], asked: &Value) -> Option<(Self, Value)> {
        let bytes = |field: &str| BASE64_STANDARD.decode(asked[field].as_str()?).ok();
        let key = OaepPrivateDecryptingKey::new(PrivateDecryptingKey::from_pkcs8(private).ok()?).ok()?;
        let mut room = vec![0; key.min_output_size()];
        let aes = key.decrypt(&OAEP_SHA256_MGF1SHA256, &bytes("encrypted_aes_key")?, &mut room, None).ok()?;
        let cipher = AesGcm::<Aes128, U16>::new_from_slice(aes).ok()?;
        let start: [u8; 16] = bytes("initial_vector")?.try_into().ok()?;
        let said = cipher.decrypt(&Nonce::from(start), bytes("encrypted_flow_data")?.as_slice()).ok()?;
        Some((Self { cipher, start }, serde_json::from_slice(&said).ok()?))
    }

    fn seal(&self, answer: &Value) -> Option<String> {
        let start = self.start.map(|b| !b);
        let sealed = self.cipher.encrypt(&Nonce::from(start), answer.to_string().as_bytes()).ok()?;
        Some(BASE64_STANDARD.encode(sealed))
    }
}

/// A question of a phone, or a check of Meta.
pub async fn ask(
    State(core): State<Arc<Core>>,
    Path(device): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    let none = || ApiError::new(404, "NO_FLOW_ENDPOINT", "This device has no endpoint for flows.");
    let account = core.cloud_account(&device)?.ok_or_else(none)?;
    let stored = core.flow_endpoint_of(&device)?.ok_or_else(none)?;
    // Meta knows these two numbers: a wrong signature, and a question that cannot be opened, for which it fetches the key again.
    if !proven(&account.wish.app_secret, &headers, &body) {
        return Ok(StatusCode::from_u16(432).unwrap_or(StatusCode::UNAUTHORIZED).into_response());
    }
    let asked: Value = serde_json::from_slice(&body).unwrap_or_default();
    let Some((sealing, said)) = Sealing::open(&stored.key, &asked) else {
        return Ok(StatusCode::MISDIRECTED_REQUEST.into_response());
    };
    let answer = if said["action"] == "ping" {
        json!({ "data": { "status": "active" } })
    } else if said["data"]["error"].is_string() {
        core.device_event(&device, "cloud.news", json!({ "about": "flow_error", "data": said })).await?;
        json!({ "data": { "acknowledged": true } })
    } else {
        match core.next_screen(&device, &stored, &said).await {
            Ok(answer) => answer,
            // Such as 427, with which your address ends a form that is no longer valid.
            Err((status, text)) => return Ok((status, text).into_response()),
        }
    };
    let sealed = sealing.seal(&answer).ok_or_else(|| ApiError::from(anyhow!("the answer could not be sealed")))?;
    Ok(sealed.into_response())
}

impl Core {
    fn flow_endpoint_of(&self, device: &str) -> Result<Option<Stored>, ApiError> {
        let sql = "SELECT unseal(key) AS key, public_key, forward_url, unseal(secret) AS secret FROM cloud_flows WHERE device_id = ?1";
        let row = |r: &rusqlite::Row| {
            let key = BASE64_STANDARD.decode(r.get::<_, String>(0)?).unwrap_or_default();
            Ok(Stored { key, public_key: r.get(1)?, forward_url: r.get(2)?, secret: r.get(3)? })
        };
        Ok(self.store.read_now(|c| c.prepare_cached(sql)?.query_row([device], row).optional())?)
    }

    async fn next_screen(&self, device: &str, to: &Stored, said: &Value) -> Result<Value, (StatusCode, String)> {
        let Some(url) = &to.forward_url else {
            return Err((StatusCode::SERVICE_UNAVAILABLE, "No address answers this flow.".into()));
        };
        let mut said = said.clone();
        said["device"] = device.into();
        let body = said.to_string();
        let sign = crate::webhook::sign(&to.secret, &[body.as_bytes()]);
        let ask = self.webhooks.http(false).post(url).timeout(PATIENCE).header("content-type", "application/json");
        let answer = ask.header("x-hub-signature-256", sign).body(body).send().await;
        let failed = |e: reqwest::Error| {
            tracing::warn!(device, error = %e.without_url(), "the address behind a flow did not answer");
            (StatusCode::BAD_GATEWAY, "The address behind this flow did not answer.".to_owned())
        };
        let answer = answer.map_err(failed)?;
        let status = StatusCode::from_u16(answer.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
        if !status.is_success() {
            return Err((status, answer.text().await.unwrap_or_default()));
        }
        answer.json().await.map_err(failed)
    }

    /// Makes the key, gives Meta its public half, and keeps where the questions go.
    pub async fn set_flow_endpoint(&self, device: &str, wish: FlowEndpointWish) -> Result<FlowEndpoint, ApiError> {
        let forward = wish.forward_url.map(|u| u.trim().to_owned()).filter(|u| !u.is_empty());
        if forward
            .as_ref()
            .is_some_and(|u| !reqwest::Url::parse(u).is_ok_and(|u| matches!(u.scheme(), "http" | "https")))
        {
            let text = "forward_url: write the whole address, such as https://example.com/flow.";
            return Err(ApiError::new(400, "VALIDATION_ERROR", text));
        }
        self.webhooks.guard.allows(forward.as_deref().unwrap_or_default()).await?;
        let (graph, account) = self.graph(device)?;
        // A new address alone does not need a new key.
        let kept = self.flow_endpoint_of(device)?.filter(|_| wish.private_key.is_none());
        let (key, public) = match kept {
            Some(kept) => (kept.key, kept.public_key),
            None => {
                let given = wish.private_key;
                let made = tokio::task::spawn_blocking(move || pair(given.as_deref()));
                made.await.map_err(anyhow::Error::from)??
            }
        };
        let place = format!("{}/whatsapp_business_encryption", account.phone_number_id);
        graph.post(&place, &json!({ "business_public_key": public })).await?;
        let (row, key, secret) =
            (device.to_owned(), BASE64_STANDARD.encode(key), uuid::Uuid::new_v4().simple().to_string());
        self.store
            .write(move |c| {
                c.execute(
                    "INSERT INTO cloud_flows (device_id, key, public_key, forward_url, secret) VALUES (?1, seal(?2), ?3, ?4, seal(?5))
                     ON CONFLICT DO UPDATE SET key = ?2, public_key = ?3, forward_url = ?4",
                    params![row, key, public, forward, secret],
                )
            })
            .await?;
        self.flow_endpoint(device).await
    }

    pub async fn flow_endpoint(&self, device: &str) -> Result<FlowEndpoint, ApiError> {
        let (graph, account) = self.graph(device)?;
        let place = format!("{}/whatsapp_business_encryption", account.phone_number_id);
        // Meta answers with an error while it has no key at all.
        let found = graph.get(&place, &[]).await.unwrap_or_default();
        let found = if found["data"][0].is_object() { &found["data"][0] } else { &found };
        let stored = self.flow_endpoint_of(device)?;
        let path = format!("{}/cloud/flow/{device}", self.settings.base_path);
        Ok(FlowEndpoint {
            address: format!("{}{path}", account.gateway.unwrap_or_default()),
            forward_url: stored.as_ref().and_then(|s| s.forward_url.clone()),
            public_key: stored.as_ref().map(|s| s.public_key.clone()),
            secret: stored.map(|s| s.secret),
            at_meta: found["business_public_key_signature_status"].as_str().map(str::to_owned),
        })
    }
}

#[cfg(test)]
mod tests {
    use aws_lc_rs::rsa::{OaepPublicEncryptingKey, PublicEncryptingKey};

    use super::*;

    /// What a phone does: a key of its own for the question, sealed with the public key that Meta has.
    fn from_a_phone(public: &str, said: &Value) -> (Value, AesGcm<Aes128, U16>, [u8; 16]) {
        let lines: String = public.lines().filter(|l| !l.starts_with('-')).collect();
        let key = PublicEncryptingKey::from_der(&BASE64_STANDARD.decode(lines).unwrap()).unwrap();
        let key = OaepPublicEncryptingKey::new(key).unwrap();
        let (aes, start) = ([7u8; 16], [9u8; 16]);
        let mut room = vec![0; key.ciphertext_size()];
        let sealed_key = key.encrypt(&OAEP_SHA256_MGF1SHA256, &aes, &mut room, None).unwrap().to_vec();
        let cipher = AesGcm::<Aes128, U16>::new_from_slice(&aes).unwrap();
        let data = cipher.encrypt(&Nonce::from(start), said.to_string().as_bytes()).unwrap();
        let b64 = |b: &[u8]| BASE64_STANDARD.encode(b);
        let asked = json!({
            "encrypted_flow_data": b64(&data), "encrypted_aes_key": b64(&sealed_key), "initial_vector": b64(&start),
        });
        (asked, cipher, start)
    }

    #[test]
    fn a_question_of_a_phone_is_opened_and_the_answer_sealed() {
        let (private, public) = pair(None).unwrap();
        let said = json!({ "version": "3.0", "action": "ping" });
        let (asked, cipher, start) = from_a_phone(&public, &said);
        let (sealing, opened) = Sealing::open(&private, &asked).unwrap();
        assert_eq!(opened, said);
        let sealed = BASE64_STANDARD.decode(sealing.seal(&json!({ "screen": "TIME" })).unwrap()).unwrap();
        let answer = cipher.decrypt(&Nonce::from(start.map(|b| !b)), sealed.as_slice()).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&answer).unwrap()["screen"], "TIME");
        let (other, _) = pair(None).unwrap();
        assert!(Sealing::open(&other, &asked).is_none(), "another key opens nothing");
        // The own key of somebody comes back as the same pair.
        let again = pair(Some(&pem("PRIVATE KEY", &private))).unwrap();
        assert_eq!(again.1, public);
        assert!(pair(Some("nonsense")).is_err());
    }
}
