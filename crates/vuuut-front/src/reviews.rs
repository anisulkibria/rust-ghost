//! Tools → Reviews: the public half.
//!
//! A post, a page, a theme (`{{review_list "site"}}`), a page-builder layout
//! or an app page never holds reviews, only a placeholder naming which ones
//! (`vuuut_core::reviews::placeholder`). [`expand_html`] swaps each for the
//! reviews as they are now, so approving one updates every page it shows on.
//!
//! The markup is identical for every visitor, so pages stay cacheable. The
//! visitor's form is the same for everybody too; `assets/reviews.js` asks
//! the members API who is signed in and hides the name and email fields for
//! a member, posts the form in place, and runs the carousel.
//!
//! `POST /reviews/api/submit/` takes a visitor's review: same-origin, a
//! honeypot (`website_url`), a minimum fill time, a per-address budget
//! (`brute`) and at most three reviews per address a day. What it stores
//! waits for approval unless Settings → Reviews says otherwise. Course
//! reviews are not taken here: the LMS checks the writer is a student first
//! (`vuuut_front::lms`), then stores them through the same repo.

use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Router};
use serde_json::json;
use std::collections::HashMap;
use std::sync::LazyLock;
use vuuut_api::brute::{self, Budget, ClientAddr};
use vuuut_api::AppState;
use vuuut_core::reviews::{self as rules, Embed, Settings, Summary};
use vuuut_db::repos::reviews as repo;

static CSS: &str = include_str!("../assets/reviews.css");
static JS: &str = include_str!("../assets/reviews.js");

static PLACEHOLDER: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(rules::PLACEHOLDER_PATTERN).expect("pattern"));

const PER_IP: Budget = Budget { free_retries: 6, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 };

fn version() -> &'static str {
    static V: LazyLock<String> = LazyLock::new(|| {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(CSS.as_bytes());
        h.update(JS.as_bytes());
        format!("{:x}", h.finalize())[..12].to_string()
    });
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/reviews/assets/{v}/reviews.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/reviews.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/reviews/assets/{v}/reviews.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/reviews.js"),
                )
                    .into_response()
            }),
        )
        .route("/reviews/api/submit/", post(submit))
}

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

/// The stylesheet and script, as tags.
pub fn asset_tags() -> String {
    format!(
        r#"<link rel="stylesheet" href="{css}"><script defer src="{js}"></script>"#,
        css = rules::esc(&vuuut_core::url::base(&format!("/reviews/assets/{}/reviews.css", version()))),
        js = rules::esc(&vuuut_core::url::base(&format!("/reviews/assets/{}/reviews.js", version()))),
    )
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// The reviews an embed asks for, and their score.
pub async fn load(state: &AppState, e: &Embed) -> (Vec<repo::Review>, Summary) {
    let (subject, subject_id) = match e.subject() {
        Some((s, id)) => (Some(s), id),
        None => (None, None),
    };
    let featured = e.of == "featured";
    let reviews = repo::published(&state.db, subject.as_deref(), subject_id.as_deref(), featured, 200).await;
    let summary = if featured {
        Summary::of(reviews.iter().map(|r| r.rating))
    } else {
        repo::summary(&state.db, subject.as_deref(), subject_id.as_deref()).await
    };
    (reviews, summary)
}

/// Whether the visitor's form may show for this embed. Course reviews have
/// their own form on the course page.
pub fn form_allowed(s: &Settings, e: &Embed) -> bool {
    let Some((subject, _)) = e.subject() else { return false };
    e.form && subject != "course" && s.collect != "off" && matches!(e.subject(), Some((_, Some(_))))
}

/// One block of reviews, as the site shows it now. `form` overrides the
/// visitor's form (the LMS passes its own); `None` draws the standard one
/// when the embed and the settings allow it.
pub async fn render_embed(state: &AppState, e: &Embed, dom_id: &str, form: Option<String>, empty: &str) -> String {
    let s = settings(state);
    let (reviews, summary) = load(state, e).await;
    let views: Vec<rules::View> = reviews.iter().map(repo::Review::view).collect();
    let form = match form {
        Some(f) => f,
        None if form_allowed(&s, e) => {
            let (subject, id) = e.subject().unwrap_or_default();
            rules::form_html(
                dom_id,
                &vuuut_core::url::base("/reviews/api/submit/"),
                &[("subject", &subject), ("subject_id", &id.unwrap_or_default())],
                now_ms(),
                None,
            )
        }
        None => String::new(),
    };
    let empty = if form.is_empty() { empty } else { "No reviews yet — be the first." };
    rules::render(e, &views, &summary, &rules::RenderOpts { dom_id, form: &form, empty })
}

/// Swap every reviews placeholder in `html` for its reviews.
pub async fn expand_html(state: &AppState, html: String) -> String {
    if !html.contains("kg-reviews-card") || !PLACEHOLDER.is_match(&html) {
        return html;
    }
    let embeds: Vec<Embed> =
        PLACEHOLDER.captures_iter(&html).map(|c| rules::embed_from_parts(&c[1], &c[2], &c[3], &c[4], &c[5])).collect();
    let mut rendered = Vec::with_capacity(embeds.len());
    for (n, e) in embeds.iter().enumerate() {
        let dom_id = format!("vrv-{}{}", vuuut_core::ids::random_hex(3), n + 1);
        rendered.push(render_embed(state, e, &dom_id, None, "").await);
    }
    let mut assets_added = html.contains("/reviews/assets/");
    let mut i = 0usize;
    PLACEHOLDER
        .replace_all(&html, |_: &regex::Captures<'_>| {
            let out = rendered.get(i).cloned().unwrap_or_default();
            i += 1;
            if out.is_empty() || assets_added {
                return out;
            }
            assets_added = true;
            format!("{}{out}", asset_tags())
        })
        .into_owned()
}

/// A salted hash of the visitor's address: enough to count, never the
/// address.
async fn ip_hash(state: &AppState, ip: &str) -> String {
    use sha2::{Digest, Sha256};
    let secret = vuuut_db::repos::forms::signing_secret(&state.db).await.unwrap_or_default();
    let mut h = Sha256::new();
    h.update(secret.as_bytes());
    h.update(b"|reviews|");
    h.update(ip.as_bytes());
    format!("{:x}", h.finalize())[..32].to_string()
}

fn wants_json(headers: &HeaderMap) -> bool {
    headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|v| v.contains("application/json"))
}

/// Answer the form: JSON for the script, a redirect back for a plain post.
fn answer(headers: &HeaderMap, state: &AppState, ok: bool, message: &str) -> Response {
    if wants_json(headers) {
        let status = if ok { StatusCode::OK } else { StatusCode::BAD_REQUEST };
        return (status, axum::Json(json!({ "ok": ok, "message": message }))).into_response();
    }
    // Back to the page it came from, on this site only.
    let site = state.site_url();
    let back = headers
        .get(header::REFERER)
        .and_then(|v| v.to_str().ok())
        .filter(|r| r.starts_with(site.trim_end_matches('/')))
        .map(|r| r.split(['?', '#']).next().unwrap_or("/").to_string())
        .unwrap_or_else(|| vuuut_core::url::base("/"));
    let q = form_urlencoded::Serializer::new(String::new())
        .append_pair(if ok { "review" } else { "review_error" }, message)
        .finish();
    Redirect::to(&format!("{back}?{q}")).into_response()
}

async fn submit(
    State(state): State<AppState>,
    ClientAddr(peer): ClientAddr,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    let s = settings(&state);
    let subject = form.get("subject").map(String::as_str).unwrap_or("site");
    let subject_id = form.get("subject_id").map(|v| v.trim()).unwrap_or("");
    if !rules::is_subject(subject) || subject == "course" {
        return answer(&headers, &state, false, "Reviews can't be written here.");
    }
    let member = vuuut_api::members::current_member(&state, &headers).await;
    if !s.may_write(subject, member.is_some()) {
        let msg = if s.collect == "members" { "Sign in as a member to write a review." } else { "Reviews are closed." };
        return answer(&headers, &state, false, msg);
    }
    let thanks = "Thank you! Your review will appear once it has been approved.";
    // A bot that fills the hidden field, or a form sent faster than a person
    // can type, is thanked and nothing is stored.
    if form.get("website_url").is_some_and(|v| !v.is_empty()) {
        return answer(&headers, &state, true, thanks);
    }
    let started = form.get("t").and_then(|t| t.parse::<i64>().ok()).unwrap_or(0);
    if now_ms() - started < rules::MIN_FILL_MS {
        return answer(&headers, &state, true, thanks);
    }
    if subject == "site" && !subject_id.is_empty()
        || subject != "site" && repo::subject_name(&state.db, subject, subject_id).await.is_empty()
    {
        return answer(&headers, &state, false, "That review has nothing to be about.");
    }
    let ip = brute::client_ip_for(&state, &headers, peer);
    if brute::check(&state.db, &format!("reviews:{ip}"), &PER_IP).await.is_err() {
        return answer(&headers, &state, false, "Too many reviews from here. Please wait a little.");
    }
    let hash = ip_hash(&state, &ip).await;
    let day_ago = vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(1)));
    if repo::sent_since(&state.db, &hash, &day_ago).await >= 3 {
        return answer(&headers, &state, false, "You've sent three reviews today. Please try again tomorrow.");
    }
    let who = member.as_ref().map(|m| (m.name.clone().unwrap_or_default(), m.email.clone()));
    let input = match rules::visitor_review(&form, who.as_ref().map(|(n, e)| (n.as_str(), e.as_str()))) {
        Ok(i) => i,
        Err(m) => return answer(&headers, &state, false, &m),
    };
    let status = s.first_status(member.is_some());
    let member_id = member.as_ref().map(|m| m.id.clone()).unwrap_or_default();
    let subject_id = if subject == "site" { "" } else { subject_id };
    match repo::insert_visitor(&state.db, subject, subject_id, &member_id, &input, status, &hash).await {
        Ok(_) => {
            answer(&headers, &state, true, if status == "published" { "Thank you for your review!" } else { thanks })
        }
        Err(e) => {
            tracing::error!("reviews: storing a review failed: {}", e.message());
            answer(&headers, &state, false, "Your review could not be saved. Please try again.")
        }
    }
}
