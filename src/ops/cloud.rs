//! Operations of a number on the official API of Meta. What such a number shares with a linked one (sending, chats,
//! webhooks, bots) stays where it is.

use reqwest::Method;
use reqwest::multipart::{Form, Part};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Context, DONE, Done, Nothing, Op, Scope, Verb, op};
use crate::cloud::flow::FlowEndpointWish;
use crate::cloud::{CloudNumber, CloudWish, Graph, meta_id};
use crate::core::ApiError;
use crate::ops::types::Media;

/// One page of what Meta has. `after` opens the next one.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(rename = "{T}Page")]
pub struct CloudPage<T> {
    pub items: Vec<T>,
    /// Send this as `after` to get the next page. Missing on the last one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

/// A template at Meta.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct CloudTemplate {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub language: Option<String>,
    /// `APPROVED`, `PENDING`, `REJECTED`, `PAUSED` or `DISABLED`.
    #[serde(default)]
    pub status: Option<String>,
    /// `MARKETING`, `UTILITY` or `AUTHENTICATION`.
    #[serde(default)]
    pub category: Option<String>,
    /// Its parts, in Meta's own form.
    #[serde(default)]
    pub components: Vec<Value>,
    /// Why Meta did not approve it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rejected_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality_score: Option<Value>,
}

/// A form of several screens (a WhatsApp Flow) at Meta.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct CloudFlow {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    /// `DRAFT`, `PUBLISHED`, `DEPRECATED`, `BLOCKED` or `THROTTLED`.
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    /// What is wrong with its screens, as Meta says it.
    #[serde(default)]
    pub validation_errors: Vec<Value>,
    /// Where phones ask for the next screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint_uri: Option<String>,
    /// Shows the flow in a browser, for 30 days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<Value>,
}

/// A QR code and a link that open a chat with a text already written.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct CloudQrCode {
    pub code: String,
    #[serde(default)]
    pub prefilled_message: Option<String>,
    #[serde(default)]
    pub deep_link_url: Option<String>,
    /// The picture of the QR code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qr_image_url: Option<String>,
}

/// A file that Meta keeps for 30 days.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct CloudMedia {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

/// The shop of the number.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct CloudShop {
    #[serde(default)]
    pub id: Option<String>,
    /// People see the catalog on the profile.
    #[serde(default)]
    pub is_catalog_visible: Option<bool>,
    /// People can put products into a cart.
    #[serde(default)]
    pub is_cart_enabled: Option<bool>,
}

/// What Meta gives back after something was made there.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct CloudMade {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub validation_errors: Vec<Value>,
}

/// The token that a customer's sign-up gives you.
#[derive(Debug, Serialize, JsonSchema)]
pub struct CloudToken {
    /// Send it with `cloud.connect`. Nothing shows it again.
    pub token: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SignUp {
    /// The code that the sign-up window of Meta gave to your page. It works for 30 seconds.
    code: String,
    /// The id of your app at Meta.
    app_id: String,
    /// The secret of your app at Meta.
    app_secret: String,
    /// Another address for Meta's API, for a proxy of your own or for tests.
    #[serde(default)]
    server: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Pin {
    /// 6 digits. Meta asks for them whenever this number is registered again.
    pin: String,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum CodeBy {
    Sms,
    Voice,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RequestCode {
    by: CodeBy,
    /// The language of the message or the voice, such as `id` or `en_US`.
    language: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct VerifyCode {
    /// The digits that came by SMS or by voice.
    code: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Paged {
    /// At most this many, 100 when left out.
    #[serde(default)]
    limit: Option<u32>,
    /// Goes on after an earlier page.
    #[serde(default)]
    after: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FindTemplates {
    /// Only the templates of this name.
    #[serde(default)]
    name: Option<String>,
    /// Such as `APPROVED`, `PENDING` or `REJECTED`.
    #[serde(default)]
    status: Option<String>,
    /// `MARKETING`, `UTILITY` or `AUTHENTICATION`.
    #[serde(default)]
    category: Option<String>,
    /// Such as `id` or `en_US`.
    #[serde(default)]
    language: Option<String>,
    /// At most this many, 100 when left out.
    #[serde(default)]
    limit: Option<u32>,
    /// Goes on after an earlier page.
    #[serde(default)]
    after: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneTemplate {
    /// Meta's id of the template, from `cloud.templates`.
    template: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NewCloudTemplate {
    /// Small letters, digits and `_`.
    name: String,
    /// Such as `id` or `en_US`.
    language: String,
    /// `MARKETING`, `UTILITY` or `AUTHENTICATION`.
    category: String,
    /// Its parts, in Meta's own form: `[{"type": "BODY", "text": "Hi {{1}}", "example": {"body_text": [["Ben"]]}}]`.
    components: Vec<Value>,
    /// Let Meta put it into another category in place of refusing it.
    #[serde(default)]
    allow_category_change: bool,
    /// `NAMED` when the fields have names, such as `{{order}}`. Numbers, such as `{{1}}`, when left out.
    #[serde(default)]
    parameter_format: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChangeCloudTemplate {
    /// Meta's id of the template, from `cloud.templates`.
    template: String,
    /// `MARKETING`, `UTILITY` or `AUTHENTICATION`.
    #[serde(default)]
    category: Option<String>,
    /// All its parts, also those that stay the same.
    #[serde(default)]
    components: Option<Vec<Value>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DeleteTemplate {
    /// The name of the template. It goes in every language, unless you name one with `template`.
    name: String,
    /// Meta's id of the one language to delete.
    #[serde(default)]
    template: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneFlow {
    /// Meta's id of the flow, from `cloud.flows`.
    flow: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NewFlow {
    name: String,
    /// Such as `SIGN_UP`, `APPOINTMENT_BOOKING`, `CONTACT_US`, `SURVEY` or `OTHER`.
    categories: Vec<String>,
    /// Its screens, in Meta's Flow JSON. They can come later, with `cloud.set_flow_json`.
    #[serde(default)]
    json: Option<Value>,
    /// Where phones ask for the next screen. `cloud.flow_endpoint` shows the address of WavePost for it.
    #[serde(default)]
    endpoint_uri: Option<String>,
    /// Begin with a copy of this flow.
    #[serde(default)]
    copy_of: Option<String>,
    /// Publish it at once. Its screens have to be free of errors for that.
    #[serde(default)]
    publish: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChangeFlow {
    /// Meta's id of the flow, from `cloud.flows`.
    flow: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    categories: Option<Vec<String>>,
    /// Where phones ask for the next screen.
    #[serde(default)]
    endpoint_uri: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FlowJson {
    /// Meta's id of the flow, from `cloud.flows`.
    flow: String,
    /// All its screens, in Meta's Flow JSON.
    json: Value,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CopyFlows {
    /// The account that has them now.
    from_account: String,
    /// The names of the flows. All of them when left out.
    #[serde(default)]
    names: Vec<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum FlowMetric {
    /// How many requests to the endpoint of the flow came through.
    Availability,
    RequestCount,
    RequestError,
    RequestErrorRate,
    RequestLatencySecondsCeil,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FlowMetrics {
    /// Meta's id of the flow, from `cloud.flows`.
    flow: String,
    metric: FlowMetric,
    /// The first day, as `2026-12-01`.
    since: String,
    /// The last day, as `2026-12-31`.
    until: String,
    /// `DAY` when left out, or `HOUR` or `LIFETIME`.
    #[serde(default)]
    granularity: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneCode {
    /// The code, from `cloud.qr_codes`.
    code: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NewCode {
    /// What stands in the chat before the person sends it.
    text: String,
    /// Also give a picture: `PNG` or `SVG`. `PNG` when left out.
    #[serde(default)]
    picture: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChangeCode {
    /// The code, from `cloud.qr_codes`.
    code: String,
    /// The new text. The printed code goes on working.
    text: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NewFile {
    file: Media,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneCloudFile {
    /// Meta's id of the file.
    media: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChangeShop {
    /// People see the catalog on the profile.
    #[serde(default)]
    is_catalog_visible: Option<bool>,
    /// People can put products into a cart.
    #[serde(default)]
    is_cart_enabled: Option<bool>,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Counted {
    /// Messages that were sent and delivered.
    Messages,
    /// Conversations and what they cost.
    Conversations,
    /// What each kind of message cost.
    Pricing,
    /// How often each template was sent, delivered, read and pressed. Name them in `templates`.
    Templates,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Analytics {
    about: Counted,
    /// Unix time in seconds.
    start: i64,
    /// Unix time in seconds.
    end: i64,
    /// `DAY` when left out. Messages also know `HALF_HOUR` and `MONTH`, the others `HALF_HOUR`, `DAILY` and `MONTHLY`.
    #[serde(default)]
    granularity: Option<String>,
    /// Meta's ids of the templates to count, at most 10.
    #[serde(default)]
    templates: Vec<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
enum GraphVerb {
    Get,
    Post,
    Delete,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AnyGraph {
    method: GraphVerb,
    /// The path below the version. `{number}`, `{account}` and `{catalog}` stand for the ids of this device, as in
    /// `{account}/assigned_users`.
    path: String,
    /// What stands behind the question mark.
    #[serde(default)]
    query: std::collections::BTreeMap<String, String>,
    /// The JSON to send.
    #[serde(default)]
    body: Option<Value>,
}

fn wrong(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

fn shape<T: serde::de::DeserializeOwned>(answer: Value) -> Result<T, ApiError> {
    let odd = |e| ApiError::new(502, "CLOUD_REFUSED", format!("Meta's answer has another form than expected: {e}"));
    serde_json::from_value(answer).map_err(odd)
}

fn page<T: serde::de::DeserializeOwned>(mut answer: Value) -> Result<CloudPage<T>, ApiError> {
    // Meta gives a cursor on the last page too, but then no address of a next one.
    let next = answer["paging"]["next"].is_string();
    let after = answer["paging"]["cursors"]["after"].as_str().filter(|_| next).map(str::to_owned);
    Ok(CloudPage { items: shape(answer["data"].take())?, after })
}

fn pin(text: &str) -> Result<&str, ApiError> {
    let fits = text.len() == 6 && text.bytes().all(|b| b.is_ascii_digit());
    if fits { Ok(text) } else { Err(wrong("pin: give 6 digits.")) }
}

/// A word that becomes a part of a path or of a question.
fn plain<'a>(field: &str, text: &'a str) -> Result<&'a str, ApiError> {
    let fits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
    if fits { Ok(text) } else { Err(wrong(format!("{field}: only letters, digits, _ and -."))) }
}

fn paged<'a>(limit: &'a str, after: Option<&'a String>) -> Vec<(&'a str, &'a str)> {
    let mut query = vec![("limit", limit)];
    query.extend(after.map(|after| ("after", after.as_str())));
    query
}

fn most(limit: Option<u32>) -> String {
    limit.unwrap_or(100).clamp(1, 1000).to_string()
}

async fn sign_up(i: SignUp) -> Result<CloudToken, ApiError> {
    let asked = json!({ "client_id": i.app_id, "client_secret": i.app_secret, "code": i.code });
    let answer = Graph::anonymous(i.server.as_deref())?.post("oauth/access_token", &asked).await?;
    let token = answer["access_token"].as_str().ok_or_else(|| wrong("code: Meta gave no token for it."))?;
    Ok(CloudToken { token: token.to_owned() })
}

async fn find_templates(cx: &Context, i: FindTemplates) -> Result<CloudPage<CloudTemplate>, ApiError> {
    let (graph, account) = cx.core.graph(&cx.device)?;
    let limit = most(i.limit);
    let mut query = paged(&limit, i.after.as_ref());
    query.push(("fields", "id,name,language,status,category,components,rejected_reason,quality_score"));
    for (field, value) in
        [("name", &i.name), ("status", &i.status), ("category", &i.category), ("language", &i.language)]
    {
        query.extend(value.as_ref().map(|v| (field, v.as_str())));
    }
    page(graph.get(&format!("{}/message_templates", account.account_id), &query).await?)
}

async fn flow_json(graph: &Graph, flow: &str, screens: &Value) -> Result<Vec<Value>, ApiError> {
    let part = Part::bytes(screens.to_string().into_bytes()).file_name("flow.json");
    let part = part.mime_str("application/json").map_err(anyhow::Error::from)?;
    let form = Form::new().text("name", "flow.json").text("asset_type", "FLOW_JSON").part("file", part);
    let mut answer = graph.form(&format!("{flow}/assets"), form).await?;
    Ok(answer["validation_errors"].as_array_mut().map(std::mem::take).unwrap_or_default())
}

async fn make_flow(cx: &Context, i: NewFlow) -> Result<CloudMade, ApiError> {
    let (graph, account) = cx.core.graph(&cx.device)?;
    let mut body = json!({ "name": i.name, "categories": i.categories });
    if let Some(screens) = &i.json {
        body["flow_json"] = screens.to_string().into();
        body["publish"] = i.publish.into();
    }
    if let Some(address) = i.endpoint_uri {
        body["endpoint_uri"] = address.into();
    }
    if let Some(other) = i.copy_of {
        body["clone_flow_id"] = other.into();
    }
    shape(graph.post(&format!("{}/flows", account.account_id), &body).await?)
}

/// Fetches the screens of a flow from where Meta keeps them.
async fn screens(cx: &Context, flow: &str) -> Result<Value, ApiError> {
    let (graph, _) = cx.core.graph(&cx.device)?;
    let found = graph.get(&format!("{}/assets", meta_id(flow)?), &[]).await?;
    let mut all = found["data"].as_array().into_iter().flatten();
    let place = all.find(|a| a["asset_type"] == "FLOW_JSON").and_then(|a| a["download_url"].as_str());
    let place = place.ok_or_else(|| ApiError::new(404, "NO_FILE", "This flow has no screens yet."))?;
    let bytes = graph.open(place).await?;
    serde_json::from_slice(&bytes).map_err(|e| ApiError::new(502, "CLOUD_REFUSED", format!("The screens: {e}")))
}

async fn count(cx: &Context, i: Analytics) -> Result<Value, ApiError> {
    let (graph, account) = cx.core.graph(&cx.device)?;
    let (start, end) = (i.start, i.end);
    let step = i.granularity.as_deref();
    if let Some(step) = step {
        plain("granularity", step)?;
    }
    if matches!(i.about, Counted::Templates) {
        if i.templates.is_empty() {
            return Err(wrong("templates: name the ids of 1 to 10 templates."));
        }
        let ids = i.templates.iter().map(|t| meta_id(t).map(String::from)).collect::<Result<Vec<_>, _>>()?.join(",");
        let (start, end) = (start.to_string(), end.to_string());
        let query = [
            ("start", start.as_str()),
            ("end", end.as_str()),
            ("granularity", step.unwrap_or("DAILY")),
            ("metric_types", "SENT,DELIVERED,READ,CLICKED"),
            ("template_ids", &format!("[{ids}]")),
        ];
        return Ok(graph.get(&format!("{}/template_analytics", account.account_id), &query).await?["data"].take());
    }
    let (field, usual) = match i.about {
        Counted::Messages => ("analytics", "DAY"),
        Counted::Conversations => ("conversation_analytics", "DAILY"),
        _ => ("pricing_analytics", "DAILY"),
    };
    let fields = format!("{field}.start({start}).end({end}).granularity({})", step.unwrap_or(usual));
    Ok(graph.get(&account.account_id, &[("fields", &fields)]).await?[field].take())
}

async fn any_graph(cx: &Context, i: AnyGraph) -> Result<Value, ApiError> {
    let (graph, account) = cx.core.graph(&cx.device)?;
    let mut path = i.path.trim().trim_start_matches('/').replace("{number}", &account.phone_number_id);
    path = path.replace("{account}", &account.account_id);
    path = path.replace("{catalog}", account.catalog_id.as_deref().unwrap_or_default());
    // It goes to Meta's own address with the token, so nothing in it may lead elsewhere.
    let fits = !path.is_empty()
        && !path.contains("..")
        && !path.contains("//")
        && path.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'/' | b'.' | b':'));
    if !fits {
        return Err(wrong("path: write it as {account}/assigned_users, and what follows a question mark in query."));
    }
    let query: Vec<(&str, &str)> = i.query.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let verb = match i.method {
        GraphVerb::Get => Method::GET,
        GraphVerb::Post => Method::POST,
        GraphVerb::Delete => Method::DELETE,
    };
    Ok(graph.ask(verb, &path, &query, i.body.as_ref()).await?)
}

/// The operations on what belongs to the number itself.
fn of_the_number() -> Vec<Op> {
    use Scope::{Admin, Manage, Session};
    use Verb::{Delete, Get, Post, Put};
    vec![
        op(
            "cloud.connect",
            Put,
            "/devices/{device}/cloud",
            Session,
            "Put a device on the official WhatsApp API of Meta in place of a linked phone. Sending, webhooks, bots and Chatwoot stay the same.",
            |cx, i: CloudWish| async move { cx.core.connect_cloud(&cx.device, i).await },
        )
        .not_a_tool(),
        op(
            "cloud.get",
            Get,
            "/devices/{device}/cloud",
            Manage,
            "Read the official account of a device: the number as Meta sees it, its quality, and what is still to be done.",
            |cx, _: Nothing| async move { cx.core.cloud(&cx.device, None).await },
        ),
        op(
            "cloud.disconnect",
            Delete,
            "/devices/{device}/cloud",
            Session,
            "Take a device off the official API. Its chats stay, and it can be linked to a phone afterwards.",
            |cx, _: Nothing| async move { cx.core.disconnect_cloud(&cx.device).await.map(|()| DONE) },
        ),
        op(
            "cloud.sign_up",
            Post,
            "/cloud/sign-up",
            Session,
            "Turn the code of Meta's sign-up window (Embedded Signup) into a token for `cloud.connect`.",
            |_, i: SignUp| async move { sign_up(i).await },
        )
        .not_a_tool(),
        op(
            "cloud.token",
            Get,
            "/devices/{device}/cloud/token",
            Admin,
            "Ask Meta what the token of a device may do and until when it works.",
            |cx, _: Nothing| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                Ok::<Value, ApiError>(graph.get("debug_token", &[("input_token", &account.token)]).await?["data"].take())
            },
        )
        .not_a_tool(),
        op(
            "cloud.numbers",
            Get,
            "/devices/{device}/cloud/numbers",
            Manage,
            "List all phone numbers of the official account.",
            |cx, i: Paged| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let limit = most(i.limit);
                page::<CloudNumber>(
                    graph.get(&format!("{}/phone_numbers", account.account_id), &paged(&limit, i.after.as_ref())).await?,
                )
            },
        ),
        op(
            "cloud.request_code",
            Post,
            "/devices/{device}/cloud/request-code",
            Session,
            "Let Meta send a code to the number, by SMS or by voice, to prove that it is yours.",
            |cx, i: RequestCode| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let by = if matches!(i.by, CodeBy::Sms) { "SMS" } else { "VOICE" };
                let asked = json!({ "code_method": by, "language": i.language });
                graph.post(&format!("{}/request_code", account.phone_number_id), &asked).await?;
                Ok::<_, ApiError>(DONE)
            },
        )
        .not_a_tool(),
        op(
            "cloud.verify_code",
            Post,
            "/devices/{device}/cloud/verify-code",
            Session,
            "Prove that the number is yours with the code that came by SMS or by voice.",
            |cx, i: VerifyCode| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let path = format!("{}/verify_code", account.phone_number_id);
                graph.post(&path, &json!({ "code": i.code.replace(['-', ' '], "") })).await?;
                Ok::<_, ApiError>(DONE)
            },
        )
        .not_a_tool(),
        op(
            "cloud.register",
            Post,
            "/devices/{device}/cloud/register",
            Session,
            "Register the number for the official API, or once more after it was moved. Without this, it cannot send.",
            |cx, i: Pin| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let asked = json!({ "messaging_product": "whatsapp", "pin": pin(&i.pin)? });
                graph.post(&format!("{}/register", account.phone_number_id), &asked).await?;
                Ok::<_, ApiError>(DONE)
            },
        )
        .not_a_tool(),
        op(
            "cloud.deregister",
            Post,
            "/devices/{device}/cloud/deregister",
            Session,
            "Take the number off the official API at Meta, to use it in the WhatsApp app again.",
            |cx, _: Nothing| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                graph.post(&format!("{}/deregister", account.phone_number_id), &json!({})).await?;
                Ok::<_, ApiError>(DONE)
            },
        )
        .not_a_tool(),
        op(
            "cloud.set_pin",
            Put,
            "/devices/{device}/cloud/pin",
            Session,
            "Set the PIN that Meta asks for when this number is registered again.",
            |cx, i: Pin| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                graph.post(&account.phone_number_id, &json!({ "pin": pin(&i.pin)? })).await?;
                Ok::<_, ApiError>(DONE)
            },
        )
        .not_a_tool(),
        op(
            "cloud.shop",
            Get,
            "/devices/{device}/cloud/shop",
            Manage,
            "Read whether people see the catalog and the cart of an official number.",
            |cx, _: Nothing| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let path = format!("{}/whatsapp_commerce_settings", account.phone_number_id);
                let mut answer = graph.get(&path, &[]).await?;
                // A number that never had a shop has no row.
                let first = answer["data"].get_mut(0).map(Value::take).unwrap_or_else(|| json!({}));
                shape::<CloudShop>(first)
            },
        ),
        op(
            "cloud.change_shop",
            Verb::Patch,
            "/devices/{device}/cloud/shop",
            Manage,
            "Show or hide the catalog and the cart of an official number.",
            |cx, i: ChangeShop| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let mut asked = json!({});
                if let Some(on) = i.is_catalog_visible {
                    asked["is_catalog_visible"] = on.into();
                }
                if let Some(on) = i.is_cart_enabled {
                    asked["is_cart_enabled"] = on.into();
                }
                graph.post(&format!("{}/whatsapp_commerce_settings", account.phone_number_id), &asked).await?;
                Ok::<_, ApiError>(DONE)
            },
        ),
        op(
            "cloud.analytics",
            Get,
            "/devices/{device}/cloud/analytics",
            Manage,
            "Read what Meta counted for the official account: messages, conversations, costs or templates.",
            |cx, i: Analytics| async move { count(&cx, i).await },
        ),
        op(
            "cloud.graph",
            Post,
            "/devices/{device}/cloud/graph",
            Admin,
            "Ask Meta's API anything else with the token of a device: users, credit lines, business details, and what is new there.",
            |cx, i: AnyGraph| async move { any_graph(&cx, i).await },
        )
        .not_a_tool(),
    ]
}

fn templates() -> Vec<Op> {
    use Scope::Manage;
    use Verb::{Delete, Get, Patch, Post};
    vec![
        op(
            "cloud.templates",
            Get,
            "/devices/{device}/cloud/templates",
            Manage,
            "List the message templates at Meta and whether they are approved.",
            |cx, i: FindTemplates| async move { find_templates(&cx, i).await },
        ),
        op(
            "cloud.template",
            Get,
            "/devices/{device}/cloud/templates/{template}",
            Manage,
            "Read one message template at Meta.",
            |cx, i: OneTemplate| async move {
                let (graph, _) = cx.core.graph(&cx.device)?;
                shape::<CloudTemplate>(graph.get(meta_id(&i.template)?, &[]).await?)
            },
        ),
        op(
            "cloud.create_template",
            Post,
            "/devices/{device}/cloud/templates",
            Manage,
            "Hand a new message template to Meta for approval. The event `cloud.news` tells the outcome.",
            |cx, i: NewCloudTemplate| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let mut asked = json!({
                    "name": i.name, "language": i.language, "category": i.category, "components": i.components,
                    "allow_category_change": i.allow_category_change,
                });
                if let Some(format) = i.parameter_format {
                    asked["parameter_format"] = format.into();
                }
                shape::<CloudMade>(graph.post(&format!("{}/message_templates", account.account_id), &asked).await?)
            },
        )
        .status(201),
        op(
            "cloud.change_template",
            Patch,
            "/devices/{device}/cloud/templates/{template}",
            Manage,
            "Change a message template at Meta. It has to be approved again.",
            |cx, i: ChangeCloudTemplate| async move {
                let (graph, _) = cx.core.graph(&cx.device)?;
                let mut asked = json!({});
                if let Some(category) = i.category {
                    asked["category"] = category.into();
                }
                if let Some(components) = i.components {
                    asked["components"] = components.into();
                }
                graph.post(meta_id(&i.template)?, &asked).await?;
                Ok::<_, ApiError>(DONE)
            },
        ),
        op(
            "cloud.delete_template",
            Delete,
            "/devices/{device}/cloud/templates",
            Scope::Delete,
            "Delete a message template at Meta, in one language or in all.",
            |cx, i: DeleteTemplate| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let mut query = vec![("name", i.name.as_str())];
                if let Some(id) = &i.template {
                    query.push(("hsm_id", meta_id(id)?));
                }
                graph.delete(&format!("{}/message_templates", account.account_id), &query).await?;
                Ok::<_, ApiError>(DONE)
            },
        ),
        op(
            "cloud.qr_codes",
            Get,
            "/devices/{device}/cloud/qr-codes",
            Manage,
            "List the QR codes of an official number that open a chat with a text already written.",
            |cx, i: Paged| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let limit = most(i.limit);
                let mut query = paged(&limit, i.after.as_ref());
                query.push(("fields", "code,prefilled_message,deep_link_url,qr_image_url.format(PNG)"));
                page::<CloudQrCode>(graph.get(&format!("{}/message_qrdls", account.phone_number_id), &query).await?)
            },
        ),
        op(
            "cloud.qr_code",
            Get,
            "/devices/{device}/cloud/qr-codes/{code}",
            Manage,
            "Read one QR code of an official number.",
            |cx, i: OneCode| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let path = format!("{}/message_qrdls/{}", account.phone_number_id, plain("code", &i.code)?);
                let mut found = graph.get(&path, &[]).await?;
                let first = if found["data"].is_array() { found["data"][0].take() } else { found };
                shape::<CloudQrCode>(first)
            },
        ),
        op(
            "cloud.create_qr_code",
            Post,
            "/devices/{device}/cloud/qr-codes",
            Manage,
            "Make a QR code and a link that open a chat with an official number, with a text already written.",
            |cx, i: NewCode| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let picture = i.picture.as_deref().unwrap_or("PNG");
                let asked = json!({ "prefilled_message": i.text, "generate_qr_image": picture });
                shape::<CloudQrCode>(graph.post(&format!("{}/message_qrdls", account.phone_number_id), &asked).await?)
            },
        )
        .status(201),
        op(
            "cloud.change_qr_code",
            Patch,
            "/devices/{device}/cloud/qr-codes/{code}",
            Manage,
            "Change the text behind a QR code. What is printed already goes on working.",
            |cx, i: ChangeCode| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let asked = json!({ "code": i.code, "prefilled_message": i.text });
                shape::<CloudQrCode>(graph.post(&format!("{}/message_qrdls", account.phone_number_id), &asked).await?)
            },
        ),
        op(
            "cloud.delete_qr_code",
            Delete,
            "/devices/{device}/cloud/qr-codes/{code}",
            Scope::Delete,
            "Delete a QR code of an official number. The printed code stops working.",
            |cx, i: OneCode| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let path = format!("{}/message_qrdls/{}", account.phone_number_id, plain("code", &i.code)?);
                graph.delete(&path, &[]).await?;
                Ok::<_, ApiError>(DONE)
            },
        ),
        op(
            "cloud.upload_media",
            Post,
            "/devices/{device}/cloud/media",
            Manage,
            "Put a file with Meta for 30 days, to name it in a template by its id. Other messages upload their files by themselves.",
            |cx, i: NewFile| async move {
                let mut file = i.file;
                cx.core.media.fill(&mut file).await?;
                let (graph, account) = cx.core.graph(&cx.device)?;
                let path = file.file.as_deref().ok_or_else(|| wrong("file: this file is not here."))?;
                let mime = file.mime.as_deref().unwrap_or("application/octet-stream");
                let name = file.name.as_deref().unwrap_or("file");
                let id = graph.upload(&account.phone_number_id, path, mime, name).await?;
                Ok::<_, ApiError>(CloudMedia { id, mime_type: file.mime, file_size: None, sha256: None })
            },
        )
        .status(201),
        op(
            "cloud.media",
            Get,
            "/devices/{device}/cloud/media/{media}",
            Manage,
            "Read what Meta knows about a file it keeps.",
            |cx, i: OneCloudFile| async move {
                let (graph, _) = cx.core.graph(&cx.device)?;
                shape::<CloudMedia>(graph.get(meta_id(&i.media)?, &[]).await?)
            },
        ),
        op(
            "cloud.media_file",
            Get,
            "/devices/{device}/cloud/media/{media}/file",
            Manage,
            "Download a file that Meta keeps. The files of messages are here already.",
            |cx, i: OneCloudFile| async move {
                let (graph, _) = cx.core.graph(&cx.device)?;
                let part = crate::media::Unfinished(cx.core.media.part());
                graph.save(meta_id(&i.media)?, &part.0).await?;
                let id = cx.core.media.adopt(part.take()).await?;
                super::gateway::described(&cx, Media { id: Some(id), ..Media::default() }).await
            },
        )
        .file()
        .not_a_tool(),
        op(
            "cloud.delete_media",
            Delete,
            "/devices/{device}/cloud/media/{media}",
            Scope::Delete,
            "Delete a file at Meta before its 30 days are over.",
            |cx, i: OneCloudFile| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                graph.delete(meta_id(&i.media)?, &[("phone_number_id", &account.phone_number_id)]).await?;
                Ok::<_, ApiError>(DONE)
            },
        ),
    ]
}

const FLOW: &str = "id,name,status,categories,validation_errors,endpoint_uri,preview";

fn flows() -> Vec<Op> {
    use Scope::Manage;
    use Verb::{Delete, Get, Patch, Post, Put};
    vec![
        op(
            "cloud.flows",
            Get,
            "/devices/{device}/cloud/flows",
            Manage,
            "List the forms (WhatsApp Flows) of the official account.",
            |cx, i: Paged| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let limit = most(i.limit);
                page::<CloudFlow>(graph.get(&format!("{}/flows", account.account_id), &paged(&limit, i.after.as_ref())).await?)
            },
        ),
        op(
            "cloud.flow",
            Get,
            "/devices/{device}/cloud/flows/{flow}",
            Manage,
            "Read one form, what is wrong with it, and a link that shows it in a browser.",
            |cx, i: OneFlow| async move {
                let (graph, _) = cx.core.graph(&cx.device)?;
                shape::<CloudFlow>(graph.get(meta_id(&i.flow)?, &[("fields", FLOW)]).await?)
            },
        ),
        op(
            "cloud.create_flow",
            Post,
            "/devices/{device}/cloud/flows",
            Manage,
            "Make a new form, empty, with its screens, or as a copy of another one.",
            |cx, i: NewFlow| async move { make_flow(&cx, i).await },
        )
        .status(201),
        op(
            "cloud.change_flow",
            Patch,
            "/devices/{device}/cloud/flows/{flow}",
            Manage,
            "Change the name, the categories or the endpoint of a form.",
            |cx, i: ChangeFlow| async move {
                let (graph, _) = cx.core.graph(&cx.device)?;
                let mut asked = json!({});
                if let Some(name) = i.name {
                    asked["name"] = name.into();
                }
                if let Some(categories) = i.categories {
                    asked["categories"] = categories.into();
                }
                if let Some(address) = i.endpoint_uri {
                    asked["endpoint_uri"] = address.into();
                }
                graph.post(meta_id(&i.flow)?, &asked).await?;
                Ok::<_, ApiError>(DONE)
            },
        ),
        op(
            "cloud.flow_json",
            Get,
            "/devices/{device}/cloud/flows/{flow}/json",
            Manage,
            "Read the screens of a form, in Meta's Flow JSON.",
            |cx, i: OneFlow| async move { screens(&cx, &i.flow).await },
        ),
        op(
            "cloud.set_flow_json",
            Put,
            "/devices/{device}/cloud/flows/{flow}/json",
            Manage,
            "Replace the screens of a form that is not published. The answer lists what is wrong with them.",
            |cx, i: FlowJson| async move {
                let (graph, _) = cx.core.graph(&cx.device)?;
                let id = meta_id(&i.flow)?.to_owned();
                let validation_errors = flow_json(&graph, &id, &i.json).await?;
                Ok::<_, ApiError>(CloudMade { id, status: None, category: None, validation_errors })
            },
        ),
        op(
            "cloud.publish_flow",
            Post,
            "/devices/{device}/cloud/flows/{flow}/publish",
            Manage,
            "Publish a form, so that it can be sent. Its screens cannot be changed afterwards.",
            |cx, i: OneFlow| async move { step(&cx, &i.flow, "publish").await },
        ),
        op(
            "cloud.retire_flow",
            Post,
            "/devices/{device}/cloud/flows/{flow}/retire",
            Manage,
            "Retire a published form for good. Forms that were sent already cannot be opened any more.",
            |cx, i: OneFlow| async move { step(&cx, &i.flow, "deprecate").await },
        ),
        op(
            "cloud.delete_flow",
            Delete,
            "/devices/{device}/cloud/flows/{flow}",
            Scope::Delete,
            "Delete a form that was never published.",
            |cx, i: OneFlow| async move {
                let (graph, _) = cx.core.graph(&cx.device)?;
                graph.delete(meta_id(&i.flow)?, &[]).await?;
                Ok::<_, ApiError>(DONE)
            },
        ),
        op(
            "cloud.copy_flows",
            Post,
            "/devices/{device}/cloud/flows/copy",
            Manage,
            "Copy forms from another official account of the same business into this one.",
            |cx, i: CopyFlows| async move {
                let (graph, account) = cx.core.graph(&cx.device)?;
                let mut asked = json!({ "source_waba_id": meta_id(&i.from_account)? });
                if !i.names.is_empty() {
                    asked["source_flow_names"] = i.names.into();
                }
                Ok::<Value, ApiError>(graph.post(&format!("{}/migrate_flows", account.account_id), &asked).await?)
            },
        ),
        op(
            "cloud.flow_metrics",
            Get,
            "/devices/{device}/cloud/flows/{flow}/metrics",
            Manage,
            "Read how the endpoint of a form does: requests, errors and how long an answer takes.",
            |cx, i: FlowMetrics| async move {
                let (graph, _) = cx.core.graph(&cx.device)?;
                let name = match i.metric {
                    FlowMetric::Availability => "ENDPOINT_AVAILABILITY",
                    FlowMetric::RequestCount => "ENDPOINT_REQUEST_COUNT",
                    FlowMetric::RequestError => "ENDPOINT_REQUEST_ERROR",
                    FlowMetric::RequestErrorRate => "ENDPOINT_REQUEST_ERROR_RATE",
                    FlowMetric::RequestLatencySecondsCeil => "ENDPOINT_REQUEST_LATENCY_SECONDS_CEIL",
                };
                let (since, until) = (plain("since", &i.since)?, plain("until", &i.until)?);
                let step = plain("granularity", i.granularity.as_deref().unwrap_or("DAY"))?;
                let fields = format!("metric.name({name}).granularity({step}).since({since}).until({until})");
                Ok::<Value, ApiError>(graph.get(meta_id(&i.flow)?, &[("fields", &fields)]).await?["metric"].take())
            },
        ),
        op(
            "cloud.flow_endpoint",
            Get,
            "/devices/{device}/cloud/flow-endpoint",
            Manage,
            "Read the address where phones ask for the next screen of a form, and whether Meta has the key for it.",
            |cx, _: Nothing| async move { cx.core.flow_endpoint(&cx.device).await },
        ),
        op(
            "cloud.set_flow_endpoint",
            Put,
            "/devices/{device}/cloud/flow-endpoint",
            Manage,
            "Let WavePost open the sealed questions of forms and ask your own address for the next screen. It makes the key and gives it to Meta.",
            |cx, i: FlowEndpointWish| async move { cx.core.set_flow_endpoint(&cx.device, i).await },
        )
        .not_a_tool(),
    ]
}

async fn step(cx: &Context, flow: &str, what: &str) -> Result<Done, ApiError> {
    let (graph, _) = cx.core.graph(&cx.device)?;
    graph.post(&format!("{}/{what}", meta_id(flow)?), &json!({})).await?;
    Ok(DONE)
}

pub fn ops() -> Vec<Op> {
    let mut all = of_the_number();
    all.extend(templates());
    all.extend(flows());
    all
}
