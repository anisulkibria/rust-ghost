//! Live Chat & Customer Support: the visitor's half — the chat widget and
//! the JSON it talks to — plus the emails and the background loop.
//!
//! * [`inject`] adds the widget's script to every rendered page while the
//!   tool is on. The script asks [`widget`] what to show: the team's
//!   status, the greeting, and this visitor's latest conversation.
//! * A visitor is recognised by the random token in the `vuuut-chat`
//!   cookie, which is set the first time they write. Only its hash is
//!   stored. Nobody can read a conversation without the cookie that
//!   started it.
//! * Writes are JSON (`Content-Type: application/json`), from this site
//!   (`same_origin`), at most [`MAX_BODY_BYTES`], and rate limited per
//!   visitor and per address. A blocked visitor is refused, and so is a
//!   fresh cookie from a blocked visitor's address.
//! * [`spawn`] runs once a minute: it emails visitors replies they left
//!   before reading, and resolves conversations left waiting on the visitor.
//!
//! Staff never come through here — the inbox is `vuuut_admin_ui::support`.

use crate::AppState;
use axum::{
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use vuuut_core::support::{self as rules, PreChat, Settings, VisitorInput};
use vuuut_db::repos::support as repo;

const MAX_BODY_BYTES: usize = 16 * 1024;
/// Messages one visitor may send per minute.
const MESSAGES_PER_MINUTE: i64 = 20;
/// Conversations one address may start per hour.
const CONVERSATIONS_PER_HOUR: i64 = 10;
/// An agent's reply the visitor has not seen for this long is emailed.
const EMAIL_AFTER_SECONDS: i64 = 120;
/// Typing is shown for this long after the last keystroke report.
const TYPING_SECONDS: i64 = 6;

static JS: &str = include_str!("../assets/support-widget.js");
static CSS: &str = include_str!("../assets/support-widget.css");

fn asset_version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let mut hash: u64 = 0xcbf29ce484222325;
        for byte in JS.bytes().chain(CSS.bytes()) {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        format!("{hash:x}")
    });
    &V
}

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/support/api/widget/", get(widget))
        .route("/support/api/poll/", get(poll))
        .route("/support/api/messages/", post(send_message).layer(DefaultBodyLimit::max(MAX_BODY_BYTES)))
        .route("/support/api/typing/", post(typing).layer(DefaultBodyLimit::max(1024)))
        .route("/support/api/rate/", post(rate).layer(DefaultBodyLimit::max(MAX_BODY_BYTES)))
        .route("/support/api/articles/", get(articles))
        .route("/support/api/articles/{id}/", get(article))
        .route("/support/api/articles/{id}/vote/", post(vote).layer(DefaultBodyLimit::max(1024)))
        .route(
            "/support/api/assets/{version}/widget.js",
            get(|| async {
                asset(vuuut_core::dev_asset!(JS, "../assets/support-widget.js"), "text/javascript; charset=utf-8")
            }),
        )
        .route(
            "/support/api/assets/{version}/widget.css",
            get(|| async {
                asset(vuuut_core::dev_asset!(CSS, "../assets/support-widget.css"), "text/css; charset=utf-8")
            }),
        )
}

fn asset(body: std::borrow::Cow<'static, str>, mime: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, mime),
            (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        body,
    )
        .into_response()
}

/// Add the widget to a rendered page while the tool is on.
pub fn inject(state: &AppState, html: String) -> String {
    if !html.contains("</body>") || !settings(state).enabled {
        return html;
    }
    let base = vuuut_core::url::base("");
    let tag = format!(
        r#"<script src="{base}/support/api/assets/{v}/widget.js" defer data-support="{base}" data-css="{base}/support/api/assets/{v}/widget.css"></script>"#,
        v = asset_version(),
    );
    match html.rfind("</body>") {
        Some(at) => {
            let mut out = String::with_capacity(html.len() + tag.len());
            out.push_str(&html[..at]);
            out.push_str(&tag);
            out.push_str(&html[at..]);
            out
        }
        None => html,
    }
}

fn no_store(status: StatusCode, body: Value) -> Response {
    let mut r = (status, Json(body)).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    r
}

fn refuse(status: StatusCode, message: &str) -> Response {
    no_store(status, json!({ "ok": false, "error": message }))
}

fn token(headers: &HeaderMap) -> Option<String> {
    headers.get(header::COOKIE).and_then(|v| v.to_str().ok()).and_then(rules::token_from_cookie_header)
}

async fn current_visitor(state: &AppState, headers: &HeaderMap) -> Option<repo::Visitor> {
    let t = token(headers)?;
    repo::visitor_by_token(&state.db, &rules::token_hash(&t)).await
}

fn cookie(state: &AppState, token: &str) -> String {
    let secure = if state.site_url().starts_with("https://") { "; Secure" } else { "" };
    format!("{}={token}; Path=/; Max-Age=31536000; HttpOnly; SameSite=Lax{secure}", rules::COOKIE)
}

/// Writes must be JSON from this site: a cross-site form cannot send
/// `application/json` without a preflight this server never answers.
fn write_allowed(state: &AppState, headers: &HeaderMap) -> bool {
    let json = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"));
    json && crate::forms::same_origin(headers, &state.site_url())
}

pub fn salt(state: &AppState) -> String {
    state.settings.get_str("db_hash").unwrap_or_else(|| "vuuut-support".into())
}

fn ago(seconds: i64) -> String {
    vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::seconds(seconds)))
}

/// Agents online now: (id, name, avatar).
pub async fn online_agents(state: &AppState) -> Vec<(String, String, String)> {
    repo::online_agents(&state.db, &ago(rules::PRESENCE_SECONDS)).await
}

/// Whether the widget should say the team is answering.
pub async fn is_online(state: &AppState, s: &Settings) -> bool {
    let n = if s.availability == rules::Availability::Auto { online_agents(state).await.len() as i64 } else { 0 };
    s.online(chrono::Utc::now(), n)
}

fn iso(db: &str) -> String {
    vuuut_core::dates::from_db_string(db)
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_default()
}

fn first_name(name: &str) -> String {
    name.split_whitespace().next().unwrap_or("").to_string()
}

/// A message as the visitor sees it: HTML only from `render_text`.
fn message_json(m: &repo::Message) -> Value {
    json!({
        "seq": m.seq,
        "author": m.author,
        "name": if m.author == "agent" { first_name(&m.author_name) } else { String::new() },
        "html": rules::render_text(&m.body),
        "at": iso(&m.created_at),
    })
}

fn recent(db: &str, seconds: i64) -> bool {
    vuuut_core::dates::from_db_string(db).is_some_and(|t| (chrono::Utc::now() - t).num_seconds() < seconds)
}

fn conversation_json(c: &repo::Conversation, messages: &[repo::Message]) -> Value {
    json!({
        "number": c.number,
        "status": c.status,
        "rated": c.rating != 0,
        "rating": c.rating,
        "agent": if c.assignee_name.is_empty() { Value::Null } else { json!(first_name(&c.assignee_name)) },
        "typing": recent(&c.agent_typing_at, TYPING_SECONDS).then(|| first_name(&c.agent_typing_name)),
        "messages": messages.iter().map(message_json).collect::<Vec<_>>(),
    })
}

// ---------------------------------------------------------------------------
// the widget
// ---------------------------------------------------------------------------

async fn widget(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let s = settings(&state);
    let path = vuuut_core::url::strip(q.get("path").map(String::as_str).unwrap_or("/"));
    if !s.enabled || !s.shown_on(path) {
        return no_store(StatusCode::OK, json!({ "enabled": false }));
    }
    let visitor = current_visitor(&state, &headers).await;
    if visitor.as_ref().is_some_and(|v| v.is_blocked()) {
        return no_store(StatusCode::OK, json!({ "enabled": false }));
    }
    let agents = online_agents(&state).await;
    let online = s.online(chrono::Utc::now(), agents.len() as i64);
    let conversation = match &visitor {
        Some(v) => match repo::latest_for_visitor(&state.db, &v.id).await {
            Some(c) => {
                let msgs = repo::messages(&state.db, &c.id, 0, false).await;
                Some(conversation_json(&c, &msgs))
            }
            None => None,
        },
        None => None,
    };
    let has_open = conversation.as_ref().is_some_and(|c| c["status"] != "resolved");
    // Away and set to hide: gone, unless this visitor is mid-conversation
    // and needs to see the reply.
    if !online && !s.offline_form && !has_open {
        return no_store(StatusCode::OK, json!({ "enabled": false }));
    }
    let member = crate::members::current_member(&state, &headers).await;
    let (name, email) = match (&visitor, &member) {
        (Some(v), _) if !v.email.is_empty() || !v.name.is_empty() => (v.name.clone(), v.email.clone()),
        (_, Some(m)) => (m.name.clone().unwrap_or_default(), m.email.clone()),
        _ => (String::new(), String::new()),
    };
    let articles = s.articles && !repo::articles(&state.db, true).await.is_empty();
    no_store(
        StatusCode::OK,
        json!({
            "enabled": true,
            "online": online,
            "title": s.title,
            "greeting": s.greeting,
            "reply_time": s.reply_time,
            "away": s.away,
            "color": s.color,
            "position": s.position.key(),
            "prechat": s.prechat.key(),
            "rating": s.rating,
            "articles": articles,
            "sound": s.sound,
            "site": state.settings.get_str("title").unwrap_or_default().trim_matches('"'),
            "agents": agents.iter().take(3).map(|(_, n, img)| json!({ "name": first_name(n), "initials": rules::initials(n, ""), "avatar": safe_avatar(img) })).collect::<Vec<_>>(),
            "visitor": { "known": !email.is_empty(), "name": name, "email": email },
            "conversation": conversation,
        }),
    )
}

/// Only site-relative or http(s) avatars go into an `src`.
fn safe_avatar(raw: &str) -> String {
    let r = raw.trim();
    if r.starts_with('/') && !r.starts_with("//") || r.starts_with("https://") || r.starts_with("http://") {
        r.replace('"', "")
    } else {
        String::new()
    }
}

async fn poll(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let s = settings(&state);
    if !s.enabled {
        return no_store(StatusCode::OK, json!({ "enabled": false }));
    }
    let Some(v) = current_visitor(&state, &headers).await.filter(|v| !v.is_blocked()) else {
        return no_store(StatusCode::OK, json!({ "conversation": null }));
    };
    let Some(c) = repo::latest_for_visitor(&state.db, &v.id).await else {
        return no_store(StatusCode::OK, json!({ "conversation": null }));
    };
    let after = q.get("after").and_then(|a| a.parse::<i64>().ok()).unwrap_or(0).max(0);
    let msgs = repo::messages(&state.db, &c.id, after, false).await;
    // The panel is open: what is on screen has been seen.
    if q.get("open").is_some_and(|o| o == "1") {
        repo::seen_by_visitor(&state.db, &c.id).await;
    }
    let online = is_online(&state, &s).await;
    let mut body = conversation_json(&c, &msgs);
    body["online"] = json!(online);
    no_store(StatusCode::OK, json!({ "conversation": body }))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SendBody {
    body: String,
    name: String,
    email: String,
    page: String,
    referrer: String,
}

async fn send_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    addr: crate::brute::ClientAddr,
    body: axum::body::Bytes,
) -> Response {
    let s = settings(&state);
    if !s.enabled {
        return refuse(StatusCode::NOT_FOUND, "Chat is switched off.");
    }
    if !write_allowed(&state, &headers) {
        return refuse(StatusCode::FORBIDDEN, "This request did not come from this site.");
    }
    let Ok(input) = serde_json::from_slice::<SendBody>(&body) else {
        return refuse(StatusCode::BAD_REQUEST, "That message could not be read.");
    };
    let Some(text) = rules::message(&input.body) else {
        return refuse(StatusCode::BAD_REQUEST, "Write a message first.");
    };
    let page = vuuut_core::url::strip(&page_path(&input.page)).to_string();
    let ip = crate::brute::client_ip_for(&state, &headers, addr.0);
    let ip_hash = rules::ip_hash(&ip, &salt(&state));
    let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    let member = crate::members::current_member(&state, &headers).await;

    let existing = current_visitor(&state, &headers).await;
    if existing.as_ref().is_some_and(|v| v.is_blocked()) {
        return refuse(StatusCode::FORBIDDEN, "Chat is unavailable.");
    }
    let latest = match &existing {
        Some(v) => repo::latest_for_visitor(&state.db, &v.id).await,
        None => None,
    };
    let continuing = latest.as_ref().filter(|c| c.status != "resolved");
    let online = is_online(&state, &s).await;

    // Who they are: what they typed, or else what the site knows.
    let known = existing.as_ref().is_some_and(|v| !v.email.is_empty());
    let prechat = if continuing.is_some() || known || member.is_some() {
        PreChat::None
    } else if !online && s.offline_form {
        // A left message is answered by email, so an address is needed.
        PreChat::Required
    } else {
        s.prechat
    };
    let mut who = match VisitorInput::from(&input.name, &input.email, prechat) {
        Ok(w) => w,
        Err(e) => return refuse(StatusCode::BAD_REQUEST, e),
    };
    if let (true, Some(m)) = (who.email.is_empty() && !known, &member) {
        who.email = m.email.clone();
        if who.name.is_empty() {
            who.name = m.name.clone().unwrap_or_default();
        }
    }
    if !online && !s.offline_form && continuing.is_none() {
        return refuse(StatusCode::CONFLICT, "Nobody is available right now.");
    }

    let mut set_cookie = None;
    let visitor = match existing {
        Some(v) => {
            let since = ago(60);
            if repo::visitor_messages_since(&state.db, &v.id, &since).await >= MESSAGES_PER_MINUTE {
                return refuse(StatusCode::TOO_MANY_REQUESTS, "You're sending messages very quickly — wait a moment.");
            }
            repo::touch_visitor(&state.db, &v.id, &page, Some(&who), member.as_ref().map(|m| m.id.as_str())).await;
            v
        }
        None => {
            if repo::ip_blocked(&state.db, &ip_hash).await {
                return refuse(StatusCode::FORBIDDEN, "Chat is unavailable.");
            }
            if repo::conversations_from_ip_since(&state.db, &ip_hash, &ago(3600)).await >= CONVERSATIONS_PER_HOUR {
                return refuse(StatusCode::TOO_MANY_REQUESTS, "Too many conversations from here — try again later.");
            }
            let t = rules::new_token();
            let hash = rules::token_hash(&t);
            let nv = repo::NewVisitor {
                token_hash: &hash,
                input: &who,
                member_id: member.as_ref().map(|m| m.id.as_str()),
                ip_hash: &ip_hash,
                user_agent: ua,
                page: &page,
            };
            match repo::create_visitor(&state.db, &nv).await {
                Ok(v) => {
                    set_cookie = Some(cookie(&state, &t));
                    v
                }
                Err(e) => {
                    tracing::error!("support: creating a visitor failed: {}", e.message());
                    return refuse(StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong. Try again.");
                }
            }
        }
    };

    let (conversation_id, new) = match continuing {
        Some(c) => (c.id.clone(), false),
        None => {
            if repo::conversations_from_ip_since(&state.db, &ip_hash, &ago(3600)).await >= CONVERSATIONS_PER_HOUR {
                return refuse(StatusCode::TOO_MANY_REQUESTS, "Too many conversations from here — try again later.");
            }
            let channel = if online { "chat" } else { "form" };
            let referrer: String = input.referrer.chars().take(500).collect();
            match repo::create(&state.db, &visitor.id, channel, &page, &referrer).await {
                Ok(id) => (id, true),
                Err(e) => {
                    tracing::error!("support: opening a conversation failed: {}", e.message());
                    return refuse(StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong. Try again.");
                }
            }
        }
    };
    let msg = match repo::add_message(&state.db, &conversation_id, repo::Author::Visitor, &text).await {
        Ok(m) => m,
        Err(e) => {
            tracing::error!("support: saving a message failed: {}", e.message());
            return refuse(StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong. Try again.");
        }
    };
    if new && !online {
        let _ = repo::add_message(&state.db, &conversation_id, repo::Author::System, &s.away).await;
    }
    if new {
        if let Some(c) = repo::find(&state.db, &conversation_id).await {
            notify_new(&state, &s, &c, &text, online);
        }
    }
    let c = repo::find(&state.db, &conversation_id).await.unwrap_or_default();
    let msgs = repo::messages(&state.db, &conversation_id, msg.seq - 1, false).await;
    let mut r = no_store(StatusCode::OK, json!({ "ok": true, "conversation": conversation_json(&c, &msgs) }));
    if let Some(c) = set_cookie.and_then(|c| HeaderValue::from_str(&c).ok()) {
        r.headers_mut().insert(header::SET_COOKIE, c);
    }
    r
}

/// The path part of the page the visitor wrote from — never a query string.
fn page_path(raw: &str) -> String {
    let p = raw.split(['?', '#']).next().unwrap_or("/");
    if p.starts_with('/') && !p.starts_with("//") {
        vuuut_core::directory::clean(p, 500)
    } else {
        "/".into()
    }
}

async fn typing(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !write_allowed(&state, &headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    if let Some(v) = current_visitor(&state, &headers).await.filter(|v| !v.is_blocked()) {
        if let Some(c) = repo::latest_for_visitor(&state.db, &v.id).await.filter(|c| c.status != "resolved") {
            repo::visitor_typing(&state.db, &c.id).await;
        }
    }
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RateBody {
    rating: i64,
    comment: String,
}

async fn rate(State(state): State<AppState>, headers: HeaderMap, body: axum::body::Bytes) -> Response {
    if !write_allowed(&state, &headers) {
        return refuse(StatusCode::FORBIDDEN, "This request did not come from this site.");
    }
    let Ok(input) = serde_json::from_slice::<RateBody>(&body) else {
        return refuse(StatusCode::BAD_REQUEST, "Bad rating.");
    };
    if !settings(&state).rating || input.rating == 0 {
        return refuse(StatusCode::BAD_REQUEST, "Bad rating.");
    }
    let Some(v) = current_visitor(&state, &headers).await else {
        return refuse(StatusCode::NOT_FOUND, "No conversation.");
    };
    let Some(c) = repo::latest_for_visitor(&state.db, &v.id).await else {
        return refuse(StatusCode::NOT_FOUND, "No conversation.");
    };
    let comment = vuuut_core::directory::clean(&input.comment, 500);
    if repo::rate(&state.db, &c.id, input.rating, &comment).await.is_err() {
        return refuse(StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong.");
    }
    let line = format!(
        "Rated the conversation {}{}",
        if input.rating > 0 { "👍 good" } else { "👎 bad" },
        if comment.is_empty() { String::new() } else { format!(": “{comment}”") }
    );
    let _ = repo::add_message(&state.db, &c.id, repo::Author::System, &line).await;
    no_store(StatusCode::OK, json!({ "ok": true }))
}

// ---------------------------------------------------------------------------
// help articles
// ---------------------------------------------------------------------------

fn excerpt(body: &str) -> String {
    let one: String = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() <= 140 {
        one
    } else {
        format!("{}…", one.chars().take(139).collect::<String>().trim_end())
    }
}

async fn articles(State(state): State<AppState>, Query(q): Query<HashMap<String, String>>) -> Response {
    let s = settings(&state);
    if !s.enabled || !s.articles {
        return no_store(StatusCode::OK, json!({ "articles": [] }));
    }
    let q = q.get("q").map(|q| q.chars().take(100).collect::<String>()).unwrap_or_default();
    let list = repo::search_articles(&state.db, &q, 8).await;
    no_store(
        StatusCode::OK,
        json!({ "articles": list.iter().map(|a| json!({ "id": a.id, "title": a.title, "category": a.category, "excerpt": excerpt(&a.body) })).collect::<Vec<_>>() }),
    )
}

async fn article(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let s = settings(&state);
    if !s.enabled || !s.articles {
        return refuse(StatusCode::NOT_FOUND, "Not found.");
    }
    let Some(a) = repo::find_article(&state.db, &id).await.filter(|a| a.is_published()) else {
        return refuse(StatusCode::NOT_FOUND, "Not found.");
    };
    repo::article_viewed(&state.db, &a.id).await;
    let html: String = a
        .body
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .map(|p| format!("<p>{}</p>", rules::render_text(p.trim())))
        .collect();
    no_store(StatusCode::OK, json!({ "id": a.id, "title": a.title, "category": a.category, "html": html }))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct VoteBody {
    helpful: bool,
}

async fn vote(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    body: axum::body::Bytes,
) -> Response {
    if !write_allowed(&state, &headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(v) = serde_json::from_slice::<VoteBody>(&body) else { return StatusCode::BAD_REQUEST.into_response() };
    repo::article_vote(&state.db, &id, v.helpful).await;
    StatusCode::NO_CONTENT.into_response()
}

// ---------------------------------------------------------------------------
// email
// ---------------------------------------------------------------------------

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn send(state: &AppState, to: &str, subject: String, html: String, text: String) {
    if to.is_empty() {
        return;
    }
    let title = state.settings.get_str("title").unwrap_or_default();
    let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &title, &state.site_url());
    let to = to.to_string();
    tokio::spawn(async move {
        let msg = vuuut_mail::Message { to: to.clone(), subject, html, text };
        if let Err(e) = vuuut_mail::send(&cfg, &msg).await {
            tracing::warn!("support: mail to {to} failed: {}", e.message());
        }
    });
}

fn layout(site: &str, lead: &str, quotes: &[(String, String)], button: Option<(&str, &str)>, color: &str) -> String {
    let quotes: String = quotes
        .iter()
        .map(|(who, html)| format!(r#"<div style="margin:0 0 12px;padding:12px 14px;border-radius:12px;background:#f3f4f6"><div style="font-size:12px;color:#6b7280;margin-bottom:4px">{}</div><div style="font-size:15px;line-height:1.5">{html}</div></div>"#, esc(who)))
        .collect();
    let button = button
        .map(|(l, h)| format!(r#"<p style="margin:18px 0 0"><a href="{}" style="display:inline-block;background:{color};color:#fff;text-decoration:none;padding:12px 22px;border-radius:999px;font-weight:600">{}</a></p>"#, esc(h), esc(l)))
        .unwrap_or_default();
    format!(
        r#"<!doctype html><html><body style="margin:0;background:#f5f5f7;font-family:-apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif;color:#15181d">
<div style="max-width:560px;margin:28px auto;background:#fff;border-radius:16px;padding:30px;border:1px solid #e5e7eb">
<p style="margin:0 0 6px;font-weight:700;font-size:17px">{}</p><p style="margin:0 0 18px;color:#4b5058">{}</p>{quotes}{button}</div></body></html>"#,
        esc(site),
        esc(lead),
    )
}

fn site_title(state: &AppState) -> String {
    state.settings.get_str("title").unwrap_or_default().trim_matches('"').to_string()
}

/// Tell the team about a new conversation — by email when nobody is in
/// the inbox to see it arrive, or always for a left message.
fn notify_new(state: &AppState, s: &Settings, c: &repo::Conversation, text: &str, online: bool) {
    if s.notify_email.is_empty() || online {
        return;
    }
    let link = format!("{}/{}/support/inbox/{}/", state.site_url().trim_end_matches('/'), state.admin_slug(), c.id);
    let who = c.display_name();
    let subject = format!("New message from {who} (#{})", c.number);
    let html = layout(
        &site_title(state),
        &format!(
            "{who} wrote while nobody was in the inbox{}:",
            if c.email.is_empty() { String::new() } else { format!(" ({})", c.email) }
        ),
        &[(who.clone(), rules::render_text(text))],
        Some(("Reply in the inbox", &link)),
        &s.color,
    );
    let plain = format!("{who} wrote:\n\n{text}\n\nReply: {link}\n");
    send(state, &s.notify_email, subject, html, plain);
}

/// Email visitors the replies they missed; resolve conversations left
/// waiting on the visitor. Returns (emails sent, conversations resolved).
pub async fn run_followups(state: &AppState) -> (usize, u64) {
    let s = settings(state);
    if !s.enabled {
        return (0, 0);
    }
    let mut sent = 0;
    if s.email_replies {
        for c in repo::missed_replies(&state.db, &ago(EMAIL_AFTER_SECONDS)).await {
            let seen = if c.visitor_seen_at.is_empty() { "0000".to_string() } else { c.visitor_seen_at.clone() };
            let msgs: Vec<repo::Message> = repo::messages(&state.db, &c.id, 0, false)
                .await
                .into_iter()
                .filter(|m| m.author == "agent" && m.created_at > seen)
                .collect();
            repo::mark_emailed(&state.db, &c.id).await;
            if msgs.is_empty() {
                continue;
            }
            let quotes: Vec<(String, String)> = msgs
                .iter()
                .rev()
                .take(5)
                .rev()
                .map(|m| (first_name(&m.author_name), rules::render_text(&m.body)))
                .collect();
            let page = if c.page_url.starts_with('/') { c.page_url.clone() } else { "/".into() };
            let link = format!("{}#chat", vuuut_core::url::absolute(&state.site_url(), &vuuut_core::url::base(&page)));
            let site = site_title(state);
            let subject = format!("New reply from {site}");
            let html = layout(
                &site,
                "You have a reply to your conversation:",
                &quotes,
                Some(("Continue the conversation", &link)),
                &s.color,
            );
            let plain = format!(
                "{}\n\nContinue the conversation: {link}\n",
                msgs.iter()
                    .map(|m| format!("{}: {}", first_name(&m.author_name), m.body))
                    .collect::<Vec<_>>()
                    .join("\n\n")
            );
            send(state, &c.email, subject, html, plain);
            sent += 1;
        }
    }
    let closed =
        if s.auto_close_hours > 0 { repo::auto_close(&state.db, &ago(s.auto_close_hours * 3600)).await } else { 0 };
    (sent, closed)
}

pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(20)).await;
        loop {
            let (sent, closed) = run_followups(&state).await;
            if sent > 0 || closed > 0 {
                tracing::info!("support: emailed {sent} missed replies, resolved {closed} quiet conversations");
            }
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_path_never_keeps_a_query_or_leaves_the_site() {
        assert_eq!(page_path("/pricing/?token=secret#x"), "/pricing/");
        assert_eq!(page_path("https://evil.example/"), "/");
        assert_eq!(page_path("//evil.example/"), "/");
    }

    #[test]
    fn avatars_are_only_web_addresses() {
        assert_eq!(safe_avatar("javascript:alert(1)"), "");
        assert_eq!(safe_avatar("/content/images/a.png"), "/content/images/a.png");
        assert_eq!(safe_avatar("https://x.com/a\".png"), "https://x.com/a.png");
    }

    #[test]
    fn visitor_messages_are_html_only_through_the_renderer() {
        let m = repo::Message {
            seq: 1,
            author: "visitor".into(),
            body: "<img src=x onerror=alert(1)>".into(),
            created_at: "2026-12-01 10:00:00".into(),
            ..Default::default()
        };
        let v = message_json(&m);
        assert!(!v["html"].as_str().unwrap().contains("<img"));
        assert_eq!(v["name"], "");
    }
}
