//! Tools → Polls: the public half.
//!
//! A post, a page, a theme template (`{{poll "favourite-topic"}}`) or a
//! page-builder layout holds only a placeholder naming a poll —
//! `vuuut_core::polls::placeholder`. [`expand_html`] swaps each for the poll
//! as it is *now*, drawn by `vuuut_core::polls::render` (the admin preview's
//! function too). That markup is the same for every visitor, because pages
//! are cached; what differs per visitor is asked of the API by the runtime
//! (`assets/polls.{css,js}`):
//!
//! * `GET  /polls/api/{id}/`       — the phase, whether this visitor has
//!   voted and may vote, and the results when the poll's rules allow them.
//! * `POST /polls/api/{id}/vote/`  — a ballot. Same-origin only, form-encoded
//!   only, rate limited per address. Answers JSON to the runtime and a plain
//!   page to a browser without it.
//!
//! ## Who a voter is
//!
//! A signed-in member is their member id; anybody else is a random cookie
//! (`vuuut-poll`) set at their first vote. Neither is stored as it is: the
//! database keeps a keyed hash (the site's form-signing secret), so a leaked
//! table cannot be joined back to members or replayed as a cookie. "One vote
//! per network" stores a hash of the address *and the poll*, so it cannot
//! follow a visitor from poll to poll either.

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::sync::LazyLock;
use vuuut_api::brute::{self, Budget, ClientAddr};
use vuuut_api::AppState;
use vuuut_core::polls::{self as rules, Phase, RenderOpts};
use vuuut_db::repos::polls::{self as repo, PollRow};

static CSS: &str = include_str!("../assets/polls.css");
static JS: &str = include_str!("../assets/polls.js");

const COOKIE: &str = "vuuut-poll";
/// Thirty ballots an hour from one address before it has to wait.
const VOTE_PER_IP: Budget = Budget { free_retries: 30, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 };

static PLACEHOLDER: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r#"<div class="kg-card kg-poll-card" data-poll="([a-z0-9-]{1,80})"></div>"#).expect("pattern")
});

fn version() -> &'static str {
    static V: LazyLock<String> = LazyLock::new(|| {
        let mut h = Sha256::new();
        h.update(CSS.as_bytes());
        h.update(JS.as_bytes());
        hex::encode(h.finalize())[..12].to_string()
    });
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/polls/assets/{v}/polls.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/polls.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/polls/assets/{v}/polls.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/polls.js"),
                )
                    .into_response()
            }),
        )
        .route("/polls/api/{id}/", get(poll_state))
        .route("/polls/api/{id}/vote/", post(vote))
}

/// The stylesheet and script, as tags.
pub fn asset_tags() -> String {
    format!(
        r#"<link rel="stylesheet" href="{css}"><script defer src="{js}"></script>"#,
        css = rules::esc(&vuuut_core::url::base(&format!("/polls/assets/{}/polls.css", version()))),
        js = rules::esc(&vuuut_core::url::base(&format!("/polls/assets/{}/polls.js", version()))),
    )
}

pub fn site_tz(state: &AppState) -> chrono_tz::Tz {
    state.settings.get_str("timezone").unwrap_or_default().parse().unwrap_or(chrono_tz::UTC)
}

/// One poll as HTML, as the site shows it now.
pub fn render(state: &AppState, row: &PollRow, dom_id: &str) -> String {
    let api = vuuut_core::url::base(&format!("/polls/api/{}/", row.id));
    rules::render(&row.data, &RenderOpts { dom_id, id: &row.id, api: &api, phase: row.phase(), tz: site_tz(state) })
}

/// Swap every poll placeholder in `html` for its poll.
pub async fn expand_html(state: &AppState, html: String) -> String {
    if !html.contains("kg-poll-card") || !PLACEHOLDER.is_match(&html) {
        return html;
    }
    let handles: Vec<String> = PLACEHOLDER.captures_iter(&html).map(|c| c[1].to_string()).collect();
    let mut rendered: Vec<String> = Vec::with_capacity(handles.len());
    for (n, handle) in handles.iter().enumerate() {
        let row = repo::find_by_handle(&state.db, handle).await.ok().flatten();
        let Some(row) = row.filter(|r| r.status != "draft") else {
            rendered.push(String::new());
            continue;
        };
        // Random as well as counted: a page-builder layout is expanded before
        // the theme page around it, and both passes count from one.
        let dom_id = format!("vpl-{}{}", vuuut_core::ids::random_hex(3), n + 1);
        rendered.push(render(state, &row, &dom_id));
    }
    let mut assets_added = html.contains("/polls/assets/");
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

// ---------------------------------------------------------------------------
// who is asking
// ---------------------------------------------------------------------------

fn keyed(secret: &str, parts: &[&str]) -> String {
    let mut h = Sha256::new();
    h.update(secret.as_bytes());
    for p in parts {
        h.update(b"|");
        h.update(p.as_bytes());
    }
    hex::encode(h.finalize())[..40].to_string()
}

fn cookie(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE)
        .map(|(_, v)| v.trim().to_string())
        .filter(|v| v.len() == 32 && v.chars().all(|c| c.is_ascii_hexdigit()))
}

struct Visitor {
    /// The hashed voter key, when there is anything to key it on.
    voter: Option<String>,
    member_id: String,
    paid: bool,
    signed_in: bool,
    /// A cookie to set (a first vote from this browser).
    new_cookie: Option<String>,
}

async fn visitor(state: &AppState, headers: &HeaderMap, secret: &str, minting: bool) -> Visitor {
    if let Some(m) = vuuut_api::members::current_member(state, headers).await {
        return Visitor {
            voter: Some(format!("m{}", keyed(secret, &["member", &m.id]))),
            paid: matches!(m.status.as_str(), "paid" | "comped"),
            member_id: m.id,
            signed_in: true,
            new_cookie: None,
        };
    }
    match cookie(headers) {
        Some(c) => Visitor {
            voter: Some(format!("c{}", keyed(secret, &["cookie", &c]))),
            member_id: String::new(),
            paid: false,
            signed_in: false,
            new_cookie: None,
        },
        None if minting => {
            let c = vuuut_core::ids::random_hex(16);
            Visitor {
                voter: Some(format!("c{}", keyed(secret, &["cookie", &c]))),
                member_id: String::new(),
                paid: false,
                signed_in: false,
                new_cookie: Some(c),
            }
        }
        None => Visitor { voter: None, member_id: String::new(), paid: false, signed_in: false, new_cookie: None },
    }
}

/// Why this visitor may not vote, if they may not.
fn refused_for(p: &rules::Poll, v: &Visitor) -> Option<&'static str> {
    match p.voting.who.as_str() {
        "members" if !v.signed_in => Some("members"),
        "paid" if !v.paid => Some(if v.signed_in { "paid" } else { "members" }),
        _ => None,
    }
}

fn refusal_text(p: &rules::Poll, reason: &str) -> String {
    if !p.text.members.is_empty() {
        return p.text.members.clone();
    }
    match reason {
        "paid" => "This poll is for paying members.".into(),
        _ => "Sign in to vote in this poll.".into(),
    }
}

/// `(already voted, may vote again or change)`.
async fn voting_record(state: &AppState, row: &PollRow, voter: Option<&str>) -> (bool, bool, Option<String>) {
    let Some(voter) = voter else { return (false, true, None) };
    let Some((vote_id, at)) = repo::latest_by_voter(&state.db, &row.id, voter).await.ok().flatten() else {
        return (false, true, None);
    };
    if row.data.voting.repeat == "daily" {
        let today = vuuut_core::dates::now_db();
        if at.get(..10) != today.get(..10) {
            return (false, true, None);
        }
        return (true, false, Some(vote_id));
    }
    (true, row.data.voting.allow_change, Some(vote_id))
}

async fn state_json(state: &AppState, row: &PollRow, v: &Visitor, note: &str) -> serde_json::Value {
    let ph = row.phase();
    let (voted, again, vote_id) = voting_record(state, row, v.voter.as_deref()).await;
    let refused = refused_for(&row.data, v);
    let can_vote = ph == Phase::Open && refused.is_none() && again;
    let show = rules::results_visible(&row.data, ph, voted);
    let results_html = if show {
        let t = repo::tally(&state.db, &row.id).await.unwrap_or_default();
        let s = rules::summarise(&row.data, &t);
        let note = if !note.is_empty() {
            note.to_string()
        } else if voted {
            "You voted.".to_string()
        } else if ph.is_over() {
            "Final results.".to_string()
        } else {
            String::new()
        };
        Some(rules::render_results(&row.data, &s, &note))
    } else {
        None
    };
    let mine = match (&vote_id, voted) {
        (Some(id), true) => repo::picks_of(&state.db, id).await.unwrap_or_default(),
        _ => Vec::new(),
    };
    let message = if ph == Phase::Open && refused.is_some() {
        refusal_text(&row.data, refused.unwrap_or(""))
    } else if voted && !show && !note.is_empty() {
        note.to_string()
    } else if voted && !show {
        row.data.thanks_text().to_string()
    } else {
        String::new()
    };
    json!({
        "phase": ph.key(),
        "on_page": rules::on_page(&row.data, ph),
        "voted": voted,
        "can_vote": can_vote,
        "can_change": voted && can_vote,
        "reason": refused.unwrap_or(""),
        "message": message,
        "mine": mine,
        "results_html": results_html,
        "always_results": row.data.results.show == "always",
    })
}

fn no_store<T: IntoResponse>(body: T) -> Response {
    let mut r = body.into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

async fn load(state: &AppState, id: &str) -> Option<PollRow> {
    if !vuuut_core::ids::is_objectid(id) {
        return None;
    }
    repo::find(&state.db, id).await.ok().flatten().filter(|r| r.status != "draft")
}

/// `GET /polls/api/{id}/`
async fn poll_state(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let Some(row) = load(&state, &id).await else {
        return no_store((StatusCode::NOT_FOUND, Json(json!({"phase": "gone", "on_page": false}))));
    };
    let Ok(secret) = vuuut_db::repos::forms::signing_secret(&state.db).await else {
        return no_store((StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "unavailable"}))));
    };
    let v = visitor(&state, &headers, &secret, false).await;
    no_store(Json(state_json(&state, &row, &v, "").await))
}

fn wants_json(headers: &HeaderMap) -> bool {
    headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("application/json"))
}

fn page_path(headers: &HeaderMap, site_url: &str) -> String {
    let Some(referer) = headers.get(header::REFERER).and_then(|v| v.to_str().ok()) else { return String::new() };
    let base = site_url.trim_end_matches('/');
    let Some(rest) = referer.strip_prefix(base) else { return String::new() };
    let path = rest.split(['?', '#']).next().unwrap_or("/");
    if path.starts_with('/') && path.len() <= 190 && !path.chars().any(|c| c.is_control() || c.is_whitespace()) {
        path.to_string()
    } else {
        String::new()
    }
}

/// A short page for a browser that voted without the script.
fn plain_page(state: &AppState, status: StatusCode, title: &str, message: &str, back: &str) -> Response {
    let back = if back.is_empty() { vuuut_core::url::base("/") } else { vuuut_core::url::base(back) };
    let site = state.settings.get_str("title").unwrap_or_default();
    let html = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>{t}</title>
<style>body{{font:17px/1.6 system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;margin:0;display:grid;place-items:center;min-height:100vh;background:#f6f6f7;color:#15171a}}main{{max-width:440px;padding:40px 28px;text-align:center}}h1{{font-size:24px;margin:0 0 8px}}a{{color:inherit}}</style></head>
<body><main><h1>{t}</h1><p>{m}</p><p><a href="{b}">Back to {s}</a></p></main></body></html>"#,
        t = rules::esc(title),
        m = rules::esc(message),
        b = rules::esc(&back),
        s = rules::esc(if site.is_empty() { "the site" } else { &site }),
    );
    no_store((status, Html(html)))
}

fn refuse(state: &AppState, headers: &HeaderMap, status: StatusCode, message: &str) -> Response {
    if wants_json(headers) {
        no_store((status, Json(json!({"error": message}))))
    } else {
        plain_page(state, status, "Your vote was not counted", message, &page_path(headers, &state.site_url()))
    }
}

/// `POST /polls/api/{id}/vote/`
async fn vote(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ClientAddr(peer): ClientAddr,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let site_url = state.site_url();
    if !vuuut_api::forms::same_origin(&headers, &site_url) {
        return refuse(&state, &headers, StatusCode::FORBIDDEN, "Votes can only be sent from this site.");
    }
    let is_form = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.trim().to_ascii_lowercase().starts_with("application/x-www-form-urlencoded"));
    if !is_form || body.len() > 16 * 1024 {
        return refuse(
            &state,
            &headers,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "The vote was sent in a format this site does not accept.",
        );
    }
    let ip = brute::client_ip_for(&state, &headers, peer);
    if let Err(blocked) = brute::check(&state.db, &format!("poll_vote:{ip}"), &VOTE_PER_IP).await {
        let mut r = refuse(
            &state,
            &headers,
            StatusCode::TOO_MANY_REQUESTS,
            "Too many votes from here. Please wait a little and try again.",
        );
        if let Ok(v) = blocked.retry_after_secs().to_string().parse() {
            r.headers_mut().insert(header::RETRY_AFTER, v);
        }
        return r;
    }
    let Some(row) = load(&state, &id).await else {
        return refuse(&state, &headers, StatusCode::NOT_FOUND, "This poll is not taking votes.");
    };
    let ph = row.phase();
    if ph != Phase::Open {
        let msg = match ph {
            Phase::Upcoming => "Voting has not opened yet.",
            _ => "This poll has closed.",
        };
        return refuse(&state, &headers, StatusCode::CONFLICT, msg);
    }
    let Ok(secret) = vuuut_db::repos::forms::signing_secret(&state.db).await else {
        return refuse(
            &state,
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "The vote could not be counted. Please try again.",
        );
    };
    let v = visitor(&state, &headers, &secret, true).await;
    if let Some(reason) = refused_for(&row.data, &v) {
        return refuse(&state, &headers, StatusCode::FORBIDDEN, &refusal_text(&row.data, reason));
    }
    let pairs: Vec<(String, String)> =
        form_urlencoded::parse(&body).map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    let ballot = match rules::ballot(&row.data, &pairs) {
        Ok(b) => b,
        Err(e) => return refuse(&state, &headers, StatusCode::UNPROCESSABLE_ENTITY, e),
    };
    let voter = v.voter.clone().unwrap_or_default();
    let (voted, again, previous) = voting_record(&state, &row, Some(&voter)).await;
    if voted && !again {
        return refuse(
            &state,
            &headers,
            StatusCode::CONFLICT,
            if row.data.voting.repeat == "daily" {
                "You have already voted today."
            } else {
                "You have already voted in this poll."
            },
        );
    }
    let net = if row.data.voting.per_network { keyed(&secret, &["net", &row.id, &ip]) } else { String::new() };
    if row.data.voting.per_network && repo::network_voted(&state.db, &row.id, &net, &voter).await.unwrap_or(false) {
        return refuse(&state, &headers, StatusCode::CONFLICT, "A vote from your network has already been counted.");
    }
    let page = page_path(&headers, &site_url);
    let new = repo::NewVote {
        poll_id: &row.id,
        voter: &voter,
        member_id: &v.member_id,
        net: &net,
        page: &page,
        ballot: &ballot,
    };
    let replace = if voted && row.data.voting.allow_change { previous.as_deref() } else { None };
    if let Err(e) = repo::record(&state.db, &new, replace).await {
        tracing::error!("polls: recording a vote on {} failed: {}", row.id, e.message());
        return refuse(
            &state,
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "The vote could not be counted. Please try again.",
        );
    }
    // Read back, so the phase reflects a vote limit just reached.
    let row = repo::find(&state.db, &row.id).await.ok().flatten().unwrap_or(row);
    let thanks =
        if replace.is_some() { "Your vote was changed.".to_string() } else { row.data.thanks_text().to_string() };
    let minted = v.new_cookie.clone();
    let mut response = if wants_json(&headers) {
        let mut body = state_json(&state, &row, &v, &thanks).await;
        body["ok"] = json!(true);
        no_store(Json(body))
    } else {
        plain_page(&state, StatusCode::OK, "Thanks for voting", &thanks, &page)
    };
    if let Some(c) = minted {
        let secure = if site_url.starts_with("https://") { "; Secure" } else { "" };
        let value = format!("{COOKIE}={c}; Path=/; Max-Age=63072000; HttpOnly; SameSite=Lax{secure}");
        if let Ok(h) = HeaderValue::from_str(&value) {
            response.headers_mut().append(header::SET_COOKIE, h);
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_well_formed_cookie_is_read() {
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_static("a=1; vuuut-poll=0123456789abcdef0123456789abcdef"));
        assert_eq!(cookie(&h).as_deref(), Some("0123456789abcdef0123456789abcdef"));
        h.insert(header::COOKIE, HeaderValue::from_static("vuuut-poll=../../etc"));
        assert_eq!(cookie(&h), None);
    }

    #[test]
    fn voter_keys_are_keyed_hashes() {
        let a = keyed("secret", &["cookie", "abc"]);
        assert_eq!(a.len(), 40);
        assert_ne!(a, keyed("other", &["cookie", "abc"]));
        assert_ne!(
            keyed("s", &["net", "poll1", "1.2.3.4"]),
            keyed("s", &["net", "poll2", "1.2.3.4"]),
            "a network hash does not follow a visitor between polls"
        );
    }
}
