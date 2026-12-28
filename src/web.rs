//! The dashboard, served from the program itself.

use std::sync::{Arc, LazyLock};

use anyhow::Context as _;
use axum::Router;
use axum::extract::Path;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::get;
use base64::Engine as _;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::core::Core;
use crate::face::Face;

struct File {
    name: &'static str,
    plain: &'static [u8],
    br: Option<&'static [u8]>,
    gzip: Option<&'static [u8]>,
}

static FILES: &[File] = include!(concat!(env!("OUT_DIR"), "/web.rs"));

const MISSING: &str = "<!doctype html><meta charset=utf-8><title>WavePost</title><body style='font:1rem/1.6 sans-serif;margin:3rem auto;max-width:34rem;padding:0 1rem'>
<h1>The dashboard is not in this build</h1><p>The API works. To add the dashboard, run this in the folder of the source and build again:</p><pre>cd web && pnpm install && pnpm build</pre>";

fn named(name: &str) -> Option<&'static File> {
    FILES.iter().find(|f| f.name == name)
}

/// The languages that came with the dashboard: the code, and the words as JSON.
pub(crate) fn words() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    let code =
        |f: &File| f.name.strip_prefix("words/").and_then(|n| n.strip_suffix(".json")).filter(|code| *code != "en");
    FILES.iter().filter_map(move |f| code(f).map(|code| (code, f.plain)))
}

/// Puts the name and the help of this gateway into the description of its API.
pub(crate) fn sign(description: &mut Value, face: &Face) {
    if let Some(name) = &face.name {
        description["info"]["title"] = json!(name);
    }
    if let Some(help) = &face.help {
        description["externalDocs"] = json!({ "url": help });
    }
}

/// The page may run its own files and the one script written into it, and nothing a message brings along.
static POLICY: LazyLock<String> = LazyLock::new(|| {
    let page = named("index.html").map(|f| String::from_utf8_lossy(f.plain)).unwrap_or_default();
    let inside = page.split_once("<script>").and_then(|(_, rest)| rest.split_once("</script>"));
    let sum = inside.map(|(script, _)| base64::prelude::BASE64_STANDARD.encode(Sha256::digest(script)));
    let script = sum.map(|s| format!(" 'sha256-{s}'")).unwrap_or_default();
    format!(
        "default-src 'none'; script-src 'self'{script}; style-src 'self'; font-src 'self'; img-src 'self' data: blob:; \
         media-src 'self' blob:; connect-src 'self'; manifest-src 'self'; form-action 'self'; base-uri 'self'; frame-ancestors 'none'"
    )
});

fn kind(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, end)| end) {
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        Some("png") => "image/png",
        Some("json") => "application/json",
        Some("webmanifest") => "application/manifest+json",
        _ => "application/octet-stream",
    }
}

/// The language in which somebody reads the pages.
pub(crate) fn language<'a>(face: &'a Face, chosen: Option<&str>, asked: &HeaderMap) -> &'a str {
    face.language(chosen, asked.get(header::ACCEPT_LANGUAGE).and_then(|v| v.to_str().ok()))
}

fn page(core: &Core, asked: &HeaderMap, name: &str) -> Response {
    let Some(index) = named(name) else {
        return (StatusCode::NOT_FOUND, Html(MISSING)).into_response();
    };
    let face = &core.settings.face;
    // What somebody chose belongs to their key. The page for customers knows nobody.
    let chosen = if name == "index.html" { core.access.chosen(asked) } else { None }.unwrap_or_default();
    let language = language(face, chosen.language.as_deref(), asked);
    let look = match chosen.look.as_deref() {
        Some(look @ ("light" | "dark")) => format!(" data-look=\"{look}\""),
        // As the computer has it, also where this browser still remembers something else.
        Some(_) => " data-look=\"\"".into(),
        None => String::new(),
    };
    let headers = [
        (header::CONTENT_SECURITY_POLICY, POLICY.as_str()),
        (header::CACHE_CONTROL, "no-cache"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::VARY, "cookie, accept-language"),
    ];
    (headers, Html(written(index, &core.settings.base_path, face, language, &look))).into_response()
}

/// A page with the address, the language, the name and the logo of this gateway. `look` goes into its first element.
fn written(index: &File, base: &str, face: &Face, language: &str, look: &str) -> String {
    let text = String::from_utf8_lossy(index.plain);
    let mut text = text.replacen("<base href=\"/dashboard/\"", &format!("<base href=\"{base}/dashboard/\""), 1);
    text = text.replacen("<html lang=\"en\"", &format!("<html lang=\"{language}\"{look}"), 1);
    if let Some(script) = face.script(language) {
        text = text.replacen(
            "<script type=\"module\"",
            &format!("<script src=\"face/{script}\"></script>\n    <script type=\"module\""),
            1,
        );
    }
    if let Some((kind, _)) = &face.logo {
        text =
            text.replacen("href=\"icon.svg\" type=\"image/svg+xml\"", &format!("href=\"icon.svg\" type=\"{kind}\""), 1);
    }
    if let Some(name) = &face.name {
        let name = name.replace('&', "&amp;").replace('<', "&lt;");
        text = text.replacen("<title>WavePost</title>", &format!("<title>{name}</title>"), 1);
    }
    text
}

/// What a phone or a computer that installs the page is told, when the gateway has a name or a logo of its own.
fn manifest(face: &Face) -> Option<String> {
    if face.name.is_none() && face.logo.is_none() {
        return None;
    }
    let mut about: Value = serde_json::from_slice(named(MANIFEST)?.plain).ok()?;
    if let Some(brand) = &face.name {
        (about["name"], about["short_name"]) = (json!(brand), json!(brand));
    }
    if let Some((kind, _)) = &face.logo {
        about["icons"][0]["type"] = json!(kind);
    }
    Some(about.to_string())
}

/// Writes the dashboard into a folder, for a web server that passes everything else on to the gateway.
pub fn write(folder: &std::path::Path, base: &str, face: &Face) -> anyhow::Result<()> {
    let index = named("index.html").context("This build has no dashboard. CONTRIBUTING.md says how to add it")?;
    let put = |name: &str, what: &[u8]| {
        let to = folder.join("dashboard").join(name);
        std::fs::create_dir_all(to.parent().unwrap_or(folder))?;
        std::fs::write(&to, what).with_context(|| format!("write {}", to.display()))
    };
    for file in FILES.iter().filter(|f| !f.name.ends_with(".html")) {
        put(file.name, file.plain)?;
    }
    if let Some((_, picture)) = &face.logo {
        put(LOGO, picture)?;
    }
    if let Some(about) = manifest(face) {
        put(MANIFEST, about.as_bytes())?;
    }
    let language = face.language(None, None);
    if let Some(name) = face.script(language) {
        put(&format!("face/{name}"), &face.words(name, false).unwrap_or_default())?;
    }
    // Another server may send no rules along, so the page brings its own. This one works only from outside a page.
    let rules = POLICY.split("; frame-ancestors").next().unwrap_or_default();
    let head = "<meta charset=\"utf-8\" />";
    let ours = format!("{head}\n    <meta http-equiv=\"Content-Security-Policy\" content=\"{rules}\" />");
    put(index.name, written(index, base, face, language, " data-apart").replacen(head, &ours, 1).as_bytes())
}

const LOGO: &str = "icon.svg";
const MANIFEST: &str = "app.webmanifest";

/// What carries the name or the logo of this gateway, or its words.
fn own(face: &Face, name: &str, asked: &HeaderMap) -> Option<Response> {
    let safe = (header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    if let Some(script) = name.strip_prefix("face/") {
        let packed = takes(asked, "gzip");
        let Some(words) = face.words(script, packed) else { return Some(StatusCode::NOT_FOUND.into_response()) };
        let headers = [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            (header::VARY, "accept-encoding"),
            safe,
        ];
        return Some((headers, packed.then_some([(header::CONTENT_ENCODING, "gzip")]), words).into_response());
    }
    match (name, &face.logo) {
        (LOGO, Some((kind, picture))) => {
            // A drawing may hold a script. As a picture on a page it never runs, and opened by itself this stops it.
            let quiet = (header::CONTENT_SECURITY_POLICY, "default-src 'none'; style-src 'unsafe-inline'; sandbox");
            let headers = [(header::CONTENT_TYPE, *kind), (header::CACHE_CONTROL, "no-cache"), safe, quiet];
            Some((headers, picture.clone()).into_response())
        }
        (MANIFEST, _) => {
            let about = manifest(face)?;
            let headers = [(header::CONTENT_TYPE, kind(name)), (header::CACHE_CONTROL, "no-cache"), safe];
            Some((headers, about).into_response())
        }
        _ => None,
    }
}

/// Whether the browser can unpack this.
pub fn takes(asked: &HeaderMap, name: &str) -> bool {
    let all = asked.get(header::ACCEPT_ENCODING).and_then(|v| v.to_str().ok()).unwrap_or_default();
    all.split(',').any(|t| t.split(';').next().is_some_and(|t| t.trim() == name))
}

fn file(file: &File, asked: &HeaderMap) -> Response {
    let (bytes, packed) = match (file.br, file.gzip) {
        (Some(br), _) if takes(asked, "br") => (br, Some("br")),
        (_, Some(gzip)) if takes(asked, "gzip") => (gzip, Some("gzip")),
        _ => (file.plain, None),
    };
    // The names of these files change with their content.
    let keep = if file.name.starts_with("assets/") { "public, max-age=31536000, immutable" } else { "no-cache" };
    let headers = [
        (header::CONTENT_TYPE, kind(file.name)),
        (header::CACHE_CONTROL, keep),
        (header::VARY, "accept-encoding"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ];
    let mut answer = (headers, bytes).into_response();
    if let Some(packed) = packed {
        answer.headers_mut().insert(header::CONTENT_ENCODING, header::HeaderValue::from_static(packed));
    }
    answer
}

/// Every address below `/dashboard/` that is no file is a screen, and the page finds out which.
pub fn router(base: &str, core: Arc<Core>) -> Router {
    let (here, there, guest) = (core.clone(), core.clone(), core);
    let (first, bare) = (base.to_owned(), base.to_owned());
    Router::new()
        .route("/link", get(async move |headers: HeaderMap| page(&guest, &headers, "link.html")))
        .route(
            "/",
            get(async move |headers: HeaderMap| {
                let dashboard = || Redirect::temporary(&format!("{first}/dashboard/")).into_response();
                crate::evolution_api::welcome(&headers).unwrap_or_else(dashboard)
            }),
        )
        .route("/dashboard", get(async move || Redirect::permanent(&format!("{bare}/dashboard/"))))
        .route("/dashboard/", get(async move |headers: HeaderMap| page(&here, &headers, "index.html")))
        .route(
            "/dashboard/{*rest}",
            get(async move |Path(rest): Path<String>, headers: HeaderMap| match named(&rest) {
                _ if let Some(answer) = own(&there.settings.face, &rest, &headers) => answer,
                Some(found) if !found.name.ends_with(".html") => file(found, &headers),
                None if rest.starts_with("assets/") => StatusCode::NOT_FOUND.into_response(),
                _ => page(&there, &headers, "index.html"),
            }),
        )
}
