//! The forums: `/forums/` (or wherever Settings moves it).
//!
//! A discussion board for the site's members, rendered inside the active
//! theme's layout with its own markup (`vq-`): a bar (search, new topic,
//! notifications, you), then the page.
//!
//! * `/forums/` — the board: categories and their forums with counts and
//!   the newest post, plus board statistics, who is online and tags.
//! * `/forums/latest/?view=` — latest, new, top, unanswered, unread,
//!   watching, mine; `/forums/tags/{tag}/`; `/forums/search/?q=`;
//!   `/forums/rss/` (public forums only).
//! * `/forums/f/{slug}/` — a forum: subforums, announcements, stickies,
//!   topics; `…/watch/`. `/forums/new/` starts a topic.
//! * `/forums/t/{slug}/` — a topic and its posts, paged; `…/reply/`,
//!   `…/watch/`, `…/moderate/` (pin, announce, close, move, hide, delete).
//! * `/forums/p/{id}/` — a post's permalink; `…/edit/`, `…/like/`,
//!   `…/bookmark/`, `…/solve/`, `…/report/`, `…/delete/`, `…/approve/`,
//!   `…/hide/`.
//! * `/forums/u/`, `/forums/u/{username}/`, `/forums/preferences/`,
//!   `/forums/notifications/`, `/forums/upload/`, `/forums/preview/`.
//!
//! Who may do what: reading follows the visibility setting and each
//! forum's read access ([`vuuut_api::forums::can_read`]); every write needs
//! a signed-in member, comes from this site (`same_origin`), and is
//! rate-limited per member. A member's forum profile is made the first time
//! they write. Uploads are images only — JPEG, PNG, WebP or GIF, never SVG.
//! Posts are Markdown, turned into HTML only by
//! `vuuut_core::forums::render_markdown`. These pages are personal and never
//! page-cached (`vuuut_core::caching::system`).

use crate::routes::render_virtual_page_as;
use axum::{
    extract::{Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Json, Router,
};
use chrono::{Duration, Utc};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use vuuut_api::members::Member;
use vuuut_api::AppState;
use vuuut_core::community::{ago, initials};
use vuuut_core::forums::{self as rules, Settings, Viewer};
use vuuut_db::repos::forums as repo;

const BASE: &str = "/forums/";
static CSS: &str = include_str!("../assets/forums.css");
static JS: &str = include_str!("../assets/forums.js");
const MAX_UPLOAD: usize = 8 * 1024 * 1024;

fn version(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:x}")
}
fn css_version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| version(CSS));
    &V
}
fn js_version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| version(JS));
    &V
}

pub fn router() -> Router<AppState> {
    let limit = axum::extract::DefaultBodyLimit::max(MAX_UPLOAD + 256 * 1024);
    Router::new()
        .route("/forums/", get(index_page))
        .route("/forums", get(|| async { Redirect::permanent(&link(BASE)) }))
        .route(
            "/forums/assets/{v}/forums.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/forums.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/forums/assets/{v}/forums.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/forums.js"),
                )
                    .into_response()
            }),
        )
        .route("/forums/latest/", get(latest_page))
        .route("/forums/tags/{tag}/", get(tag_page))
        .route("/forums/search/", get(search_page))
        .route("/forums/rss/", get(rss))
        .route("/forums/new/", get(new_topic_page).post(new_topic_save))
        .route("/forums/read-all/", post(read_all))
        .route("/forums/upload/", post(upload).layer(limit))
        .route("/forums/preview/", post(preview))
        .route("/forums/f/{slug}/", get(forum_page))
        .route("/forums/f/{slug}/watch/", post(forum_watch))
        .route("/forums/t/{slug}/", get(topic_page))
        .route("/forums/t/{slug}/reply/", post(topic_reply))
        .route("/forums/t/{slug}/watch/", post(topic_watch))
        .route("/forums/t/{slug}/moderate/", post(topic_moderate))
        .route("/forums/p/{id}/", get(post_permalink))
        .route("/forums/p/{id}/edit/", get(edit_page).post(edit_save))
        .route("/forums/p/{id}/like/", post(post_like))
        .route("/forums/p/{id}/bookmark/", post(post_bookmark))
        .route("/forums/p/{id}/solve/", post(post_solve))
        .route("/forums/p/{id}/report/", post(post_report))
        .route("/forums/p/{id}/delete/", post(post_delete))
        .route("/forums/p/{id}/approve/", post(post_approve))
        .route("/forums/p/{id}/hide/", post(post_hide))
        .route("/forums/u/", get(members_page))
        .route("/forums/u/{username}/", get(profile_page))
        .route("/forums/preferences/", get(preferences_page).post(preferences_save))
        .route("/forums/notifications/", get(notifications_page))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

tokio::task_local! {
    static PATHS: rules::Paths;
}

fn public(path: &str) -> String {
    PATHS.try_with(|p| p.public_path(path)).unwrap_or_else(|_| path.into())
}

fn link(path: &str) -> String {
    vuuut_core::url::base(&public(path))
}

/// Moves the forums to the address chosen in Settings.
pub(crate) async fn addresses(
    State(state): State<AppState>,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let paths = rules::Paths::read(|k| state.settings.get_str(k));
    if paths != rules::Paths::default() {
        let path = req.uri().path().to_string();
        let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        if let Some(internal) = paths.internal_path(&path) {
            if let Ok(uri) = format!("{internal}{query}").parse::<axum::http::Uri>() {
                *req.uri_mut() = uri;
            }
        } else if (path == "/forums" || path.starts_with(BASE)) && req.method() == axum::http::Method::GET {
            return Redirect::permanent(&format!("{}{query}", vuuut_core::url::base(&paths.public_path(&path))))
                .into_response();
        }
    }
    PATHS.scope(paths, next.run(req)).await
}

fn assets() -> String {
    format!(
        r#"<link rel="stylesheet" href="{}"><script src="{}" defer></script>"#,
        link(&format!("/forums/assets/{}/forums.css", css_version())),
        link(&format!("/forums/assets/{}/forums.js", js_version())),
    )
}

fn back_to(path: &str, kind: &str, msg: &str) -> Response {
    let (p, frag) = match path.split_once('#') {
        Some((a, b)) => (a, format!("#{b}")),
        None => (path, String::new()),
    };
    let j = if p.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{}{j}{kind}={}{frag}", link(p), vuuut_core::social_media::encode(msg))).into_response()
}

fn wants_json(headers: &HeaderMap) -> bool {
    headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("application/json"))
}

fn user_url(username: &str) -> String {
    link(&format!("/forums/u/{username}/"))
}
fn topic_url(t: &repo::Topic) -> String {
    link(&format!("/forums/t/{}/", t.slug))
}
fn forum_url(f: &repo::Forum) -> String {
    link(&format!("/forums/f/{}/", f.slug))
}
fn tag_url(tag: &str) -> String {
    link(&format!("/forums/tags/{tag}/"))
}
fn post_url(id: &str) -> String {
    link(&format!("/forums/p/{id}/"))
}

fn when(t: &str) -> String {
    let now = Utc::now();
    match repo::parse_time(t) {
        Some(d) => format!(
            r#"<time datetime="{}" title="{}">{}</time>"#,
            d.format("%Y-%m-%dT%H:%M:%SZ"),
            d.format("%-d %b %Y, %H:%M UTC"),
            esc(&ago(d, now))
        ),
        None => String::new(),
    }
}

fn plural(n: i64, one: &str, many: &str) -> String {
    format!("{} {}", rules::compact(n), if n == 1 { one } else { many })
}

// ---------------------------------------------------------------------------
// who is looking
// ---------------------------------------------------------------------------

struct Ctx {
    s: Settings,
    member: Option<Member>,
    me: Option<repo::Profile>,
    viewer: Viewer,
    tree: Vec<repo::Forum>,
    readable: Vec<String>,
    unread_notes: i64,
    flash: Option<(bool, String)>,
}

impl Ctx {
    fn me_id(&self) -> Option<&str> {
        self.me.as_ref().map(|p| p.member_id.as_str())
    }
    fn forum(&self, id: &str) -> Option<&repo::Forum> {
        self.tree.iter().find(|f| f.id == id)
    }
    fn readable(&self, f: &repo::Forum) -> bool {
        vuuut_api::forums::can_read(&self.tree, f, &self.viewer)
    }
    fn is_mod(&self) -> bool {
        self.viewer.moderator
    }
}

async fn ctx(state: &AppState, headers: &HeaderMap, q: &HashMap<String, String>) -> Ctx {
    let s = vuuut_api::forums::settings(state);
    let member = vuuut_api::members::current_member(state, headers).await;
    let me = match &member {
        Some(m) => repo::profile(&state.db, &m.id).await,
        None => None,
    };
    let viewer = vuuut_api::forums::viewer(member.as_ref().map(|m| m.status.as_str()), me.as_ref());
    let tree = repo::all_forums(&state.db).await;
    let readable = vuuut_api::forums::readable(&tree, &viewer);
    let unread_notes = match &me {
        Some(p) => repo::unread_notifications(&state.db, &p.member_id).await,
        None => 0,
    };
    if let Some(p) = &me {
        let stale =
            p.last_seen_at.as_deref().and_then(repo::parse_time).is_none_or(|t| Utc::now() - t > Duration::minutes(2));
        if stale {
            repo::touch_seen(&state.db, &p.member_id).await;
        }
    }
    let flash = q
        .get("ok")
        .map(|m| (false, m.chars().take(200).collect()))
        .or_else(|| q.get("error").map(|m| (true, m.chars().take(200).collect())));
    Ctx { s, member, me, viewer, tree, readable, unread_notes, flash }
}

/// The gate every page passes: switched on, and readable by this visitor.
async fn open(state: &AppState, headers: &HeaderMap, q: &HashMap<String, String>, path: &str) -> Result<Ctx, Response> {
    let c = ctx(state, headers, q).await;
    if !c.s.enabled {
        return Err(crate::render::error_page(state, StatusCode::NOT_FOUND, &public(path), headers.clone()).await);
    }
    if c.s.visibility == "members" && c.member.is_none() {
        let body = format!(
            r##"{assets}<div class="vq vq-gate"><div class="vq-card vq-gate-card"><span class="vq-gate-ic">💬</span><h1>{title}</h1><p>{intro}</p><p>These forums are for members.</p>
<div class="vq-row vq-center"><a class="vq-btn" href="#/portal/signin" data-portal="signin">Sign in</a><a class="vq-btn vq-btn-ghost" href="#/portal/signup" data-portal="signup">Become a member</a></div></div></div>"##,
            assets = assets(),
            title = esc(&c.s.title),
            intro = esc(&c.s.intro),
        );
        return Err(render_virtual_page_as(
            state,
            headers,
            &public(path),
            &c.s.title,
            &c.s.intro,
            body,
            None,
            false,
            &["forums".to_string()],
            serde_json::Map::new(),
            &["forums"],
        )
        .await);
    }
    Ok(c)
}

/// For writes: a signed-in member posting from this site. Their forum
/// profile is made now if they have none.
async fn actor(state: &AppState, headers: &HeaderMap, back: &str) -> Result<(Ctx, repo::Profile), Response> {
    let mut c = ctx(state, headers, &HashMap::new()).await;
    if !c.s.enabled {
        return Err(StatusCode::NOT_FOUND.into_response());
    }
    if !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This did not come from the site.").into_response());
    }
    let Some((mid, mname, memail, mstatus)) = c
        .member
        .as_ref()
        .map(|m| (m.id.clone(), m.name.clone().unwrap_or_default(), m.email.clone(), m.status.clone()))
    else {
        return Err(if wants_json(headers) {
            (StatusCode::UNAUTHORIZED, Json(json!({"error": "Sign in first."}))).into_response()
        } else {
            back_to(back, "error", "Sign in to take part.")
        });
    };
    let me = match c.me.clone() {
        Some(p) => p,
        None => match repo::ensure_profile(&state.db, &mid, &mname, &memail).await {
            Ok(p) => {
                c.viewer = vuuut_api::forums::viewer(Some(&mstatus), Some(&p));
                c.me = Some(p.clone());
                p
            }
            Err(e) => {
                tracing::error!("forums: making a profile failed: {}", e.message());
                return Err(back_to(back, "error", "Something went wrong. Please try again."));
            }
        },
    };
    repo::touch_seen(&state.db, &me.member_id).await;
    Ok((c, me))
}

/// An actor who may still write (not suspended).
async fn active_actor(state: &AppState, headers: &HeaderMap, back: &str) -> Result<(Ctx, repo::Profile), Response> {
    let (c, me) = actor(state, headers, back).await?;
    if !me.active() {
        return Err(if wants_json(headers) {
            (StatusCode::FORBIDDEN, Json(json!({"error": "Your account can't do that right now."}))).into_response()
        } else {
            back_to(back, "error", "Your account can't do that right now.")
        });
    }
    Ok((c, me))
}

const PER_MEMBER: vuuut_api::brute::Budget =
    vuuut_api::brute::Budget { free_retries: 30, min_wait: 60_000, max_wait: 900_000, lifetime: 900 };

async fn rate_limited(state: &AppState, what: &str, member: &str) -> bool {
    vuuut_api::brute::check(&state.db, &format!("forums:{what}:{member}"), &PER_MEMBER).await.is_err()
}

fn referer_path(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::REFERER)
        .and_then(|r| r.to_str().ok())
        .and_then(|r| r.split_once("://").and_then(|(_, rest)| rest.split_once('/').map(|(_, p)| format!("/{p}"))))
        .filter(|p| !p.starts_with("//") && !p.contains('\\'))
}

// ---------------------------------------------------------------------------
// building blocks
// ---------------------------------------------------------------------------

fn tint_of(name: &str) -> &'static str {
    let n: u32 = name.bytes().map(u32::from).sum();
    rules::TINTS[(n as usize) % rules::TINTS.len()]
}

fn avatar(p: Option<&repo::Profile>, size: &str) -> String {
    match p {
        Some(p) if !p.avatar.is_empty() => {
            format!(r#"<img class="vq-av vq-av-{size}" src="{}" alt="" loading="lazy">"#, esc(&p.avatar))
        }
        Some(p) => format!(
            r#"<span class="vq-av vq-av-{size} vq-av-init tint-{}" aria-hidden="true">{}</span>"#,
            tint_of(&p.username),
            esc(&initials(&p.display_name))
        ),
        None => format!(r#"<span class="vq-av vq-av-{size} vq-av-init" aria-hidden="true">?</span>"#),
    }
}

fn name_link(p: Option<&repo::Profile>) -> String {
    match p {
        Some(p) => format!(r#"<a class="vq-name" href="{}">{}</a>"#, user_url(&p.username), esc(&p.display_name)),
        None => r#"<span class="vq-name">Former member</span>"#.into(),
    }
}

fn badge(n: i64) -> String {
    if n > 0 {
        format!(r#"<span class="vq-badge">{}</span>"#, if n > 99 { "99+".into() } else { n.to_string() })
    } else {
        String::new()
    }
}

fn forum_icon(f: &repo::Forum, size: &str) -> String {
    let glyph = if f.icon.is_empty() { initials(&f.name).chars().take(1).collect::<String>() } else { f.icon.clone() };
    format!(r#"<span class="vq-ficon vq-ficon-{size} tint-{}" aria-hidden="true">{}</span>"#, esc(&f.tint), esc(&glyph))
}

/// The page frame: the bar across the top, the page, an optional side column.
fn shell(c: &Ctx, active: &str, main: &str, side: &str) -> String {
    let tab = |key: &str, label: &str, href: String| {
        format!(r#"<a class="vq-nav-item{on}" href="{href}">{label}</a>"#, on = if key == active { " on" } else { "" })
    };
    let mut nav = String::new();
    nav.push_str(&tab("index", "Categories", link(BASE)));
    nav.push_str(&tab("latest", "Latest", link("/forums/latest/")));
    nav.push_str(&tab("top", "Top", link("/forums/latest/?view=top")));
    if c.me.is_some() {
        nav.push_str(&tab("unread", "Unread", link("/forums/latest/?view=unread")));
    }
    nav.push_str(&tab("members", "Members", link("/forums/u/")));
    let me = match (&c.me, &c.member) {
        (Some(p), _) => format!(
            r#"<a class="vq-iconbtn" href="{n}" title="Notifications" aria-label="Notifications">🔔{b}</a><details class="vq-menu vq-me"><summary aria-label="Your account">{av}</summary><div class="vq-menu-list">
<a href="{u}"><b>{name}</b><small>@{h}</small></a><a href="{u}">Your profile</a><a href="{w}">Watching</a><a href="{bm}">Bookmarks</a><a href="{pref}">Preferences</a>
<form method="post" action="{ra}"><button type="submit">Mark everything read</button></form></div></details>"#,
            n = link("/forums/notifications/"),
            b = badge(c.unread_notes),
            av = avatar(Some(p), "sm"),
            u = user_url(&p.username),
            name = esc(&p.display_name),
            h = esc(&p.username),
            w = link("/forums/latest/?view=watching"),
            bm = format!("{}?tab=bookmarks", user_url(&p.username)),
            pref = link("/forums/preferences/"),
            ra = link("/forums/read-all/"),
        ),
        (None, Some(_)) => format!(r#"<a class="vq-btn vq-btn-ghost vq-btn-sm" href="{}">Set up profile</a>"#, link("/forums/preferences/")),
        (None, None) => r##"<a class="vq-btn vq-btn-ghost vq-btn-sm" href="#/portal/signin" data-portal="signin">Sign in</a><a class="vq-btn vq-btn-sm" href="#/portal/signup" data-portal="signup">Join</a>"##.to_string(),
    };
    let flash = c
        .flash
        .as_ref()
        .map(|(e, m)| format!(r#"<p class="{}" role="status">{}</p>"#, if *e { "vq-error" } else { "vq-ok" }, esc(m)))
        .unwrap_or_default();
    let layout = if side.is_empty() { "vq-body" } else { "vq-body vq-has-side" };
    format!(
        r#"{assets}<div class="vq"><header class="vq-bar"><a class="vq-brand" href="{home}">{title}</a>
<form class="vq-bar-search" method="get" action="{search}" role="search"><input type="search" name="q" placeholder="Search topics and posts…" aria-label="Search the forums"></form>
<div class="vq-bar-acts"><a class="vq-btn vq-btn-sm" href="{new}">+ New topic</a>{me}</div>
<nav class="vq-nav" aria-label="Forum views">{nav}</nav></header>
<div class="{layout}"><main class="vq-main">{flash}{main}</main>{side}</div></div>"#,
        assets = assets(),
        home = link(BASE),
        title = esc(&c.s.title),
        search = link("/forums/search/"),
        new = link("/forums/new/"),
        side = if side.is_empty() { String::new() } else { format!(r#"<aside class="vq-side">{side}</aside>"#) },
    )
}

async fn page(state: &AppState, headers: &HeaderMap, path: &str, title: &str, excerpt: &str, html: String) -> Response {
    let mut r = render_virtual_page_as(
        state,
        headers,
        &public(path),
        title,
        excerpt,
        html,
        None,
        false,
        &["forums".to_string()],
        serde_json::Map::new(),
        &["forums"],
    )
    .await;
    r.headers_mut().insert(header::CACHE_CONTROL, header::HeaderValue::from_static("private, no-store"));
    r
}

/// Forums › Category › Forum.
fn crumbs(c: &Ctx, forum: Option<&repo::Forum>, last: Option<&str>) -> String {
    let mut chain: Vec<&repo::Forum> = Vec::new();
    let mut cur = forum;
    while let Some(f) = cur {
        chain.push(f);
        if chain.len() > 8 {
            break;
        }
        cur = f.parent_id.as_ref().and_then(|p| c.forum(p));
    }
    chain.reverse();
    let mut parts = vec![format!(r#"<a href="{}">{}</a>"#, link(BASE), esc(&c.s.title))];
    for f in chain {
        parts.push(if f.is_category() {
            format!(r#"<a href="{}#c-{}">{}</a>"#, link(BASE), esc(&f.slug), esc(&f.name))
        } else {
            format!(r#"<a href="{}">{}</a>"#, forum_url(f), esc(&f.name))
        });
    }
    if let Some(l) = last {
        parts.push(format!("<span>{}</span>", esc(l)));
    }
    format!(
        r#"<nav class="vq-crumbs" aria-label="Breadcrumb">{}</nav>"#,
        parts.join(r#"<span class="vq-sep">›</span>"#)
    )
}

fn pager(base: &str, page: i64, last: i64) -> String {
    if last <= 1 {
        return String::new();
    }
    let j = if base.contains('?') { "&amp;" } else { "?" };
    let u = |n: i64| if n == 1 { base.to_string() } else { format!("{base}{j}page={n}") };
    let mut nums: Vec<i64> =
        vec![1, page - 1, page, page + 1, last].into_iter().filter(|n| *n >= 1 && *n <= last).collect();
    nums.sort();
    nums.dedup();
    let mut out = String::new();
    if page > 1 {
        out.push_str(&format!(r#"<a class="vq-page" href="{}" rel="prev">‹ Prev</a>"#, u(page - 1)));
    }
    let mut prev = 0;
    for n in nums {
        if n > prev + 1 {
            out.push_str(r#"<span class="vq-page-gap">…</span>"#);
        }
        out.push_str(&if n == page {
            format!(r#"<span class="vq-page on" aria-current="page">{n}</span>"#)
        } else {
            format!(r#"<a class="vq-page" href="{}">{n}</a>"#, u(n))
        });
        prev = n;
    }
    if page < last {
        out.push_str(&format!(r#"<a class="vq-page" href="{}" rel="next">Next ›</a>"#, u(page + 1)));
    }
    format!(r#"<nav class="vq-pager" aria-label="Pages">{out}</nav>"#)
}

fn page_param(q: &HashMap<String, String>) -> i64 {
    q.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).clamp(1, 10_000)
}

/// A list of topics, with their forum, starter, counts, last post and,
/// for a signed-in reader, what is new.
async fn topic_rows(state: &AppState, c: &Ctx, topics: &[repo::Topic], show_forum: bool) -> String {
    if topics.is_empty() {
        return String::new();
    }
    let mut people: Vec<String> = topics.iter().map(|t| t.member_id.clone()).collect();
    people.extend(topics.iter().filter_map(|t| t.last_member_id.clone()));
    let profiles = repo::profiles_by_ids(&state.db, &people).await;
    let ids: Vec<String> = topics.iter().map(|t| t.id.clone()).collect();
    let reads = match c.me_id() {
        Some(m) => repo::reads(&state.db, m, &ids).await,
        None => HashMap::new(),
    };
    let fresh = Utc::now() - Duration::days(7);
    let mut out = String::new();
    for t in topics {
        let forum = c.forum(&t.forum_id);
        let mut flags = String::new();
        if t.sticky == 2 {
            flags.push_str(r#"<span class="vq-flag vq-flag-ann" title="Announcement">📣</span>"#);
        } else if t.sticky == 1 {
            flags.push_str(r#"<span class="vq-flag" title="Pinned">📌</span>"#);
        }
        if t.locked != 0 {
            flags.push_str(r#"<span class="vq-flag" title="Closed">🔒</span>"#);
        }
        if t.solved_post_id.is_some() {
            flags.push_str(r#"<span class="vq-flag vq-flag-ok" title="Solved">✓</span>"#);
        }
        let status = match t.status.as_str() {
            "pending" => r#"<span class="vq-pill vq-pill-warn">Awaiting approval</span>"#,
            "hidden" => r#"<span class="vq-pill vq-pill-bad">Hidden</span>"#,
            _ => "",
        };
        let news = match (c.me.is_some(), reads.get(&t.id)) {
            (true, Some(n)) if *n < t.last_number => {
                format!(r#"<a class="vq-new" href="{}?n={}">{} new</a>"#, topic_url(t), n + 1, t.last_number - n)
            }
            (true, None) if t.created() > fresh => {
                r#"<span class="vq-new vq-new-dot" title="New topic">new</span>"#.to_string()
            }
            _ => String::new(),
        };
        let unread = c.me.is_some()
            && match reads.get(&t.id) {
                Some(n) => *n < t.last_number,
                None => t.created() > fresh,
            };
        let tags: String =
            t.tags().iter().map(|g| format!(r#"<a class="vq-tag" href="{}">{}</a>"#, tag_url(g), esc(g))).collect();
        let starter = profiles.get(&t.member_id);
        let last = t.last_member_id.as_ref().and_then(|m| profiles.get(m));
        let pages = rules::pages(t.reply_count + 1, c.s.per_page);
        let page_links = if pages > 1 {
            let mut v: Vec<i64> = (1..=pages.min(3)).collect();
            if pages > 4 {
                v.push(pages);
            } else if pages == 4 {
                v.push(4);
            }
            format!(
                r#"<span class="vq-mini-pages">{}</span>"#,
                v.iter()
                    .map(|n| format!(r#"<a href="{}?page={n}">{n}</a>"#, topic_url(t)))
                    .collect::<Vec<_>>()
                    .join("")
            )
        } else {
            String::new()
        };
        out.push_str(&format!(
            r#"<div class="vq-trow{unread}"><div class="vq-trow-av">{av}</div><div class="vq-trow-main"><div class="vq-trow-title">{flags}<a href="{url}">{title}</a>{status}{news}</div>
<div class="vq-trow-meta">{forum}{by} · {started}{tags}{page_links}</div></div>
<div class="vq-trow-num"><b>{replies}</b><small>{rw}</small></div><div class="vq-trow-num vq-hide-sm"><b>{views}</b><small>{vw}</small></div>
<a class="vq-trow-last" href="{lasturl}">{lav}<span><b>{lname}</b>{lwhen}</span></a></div>"#,
            unread = if unread { " is-unread" } else { "" },
            av = avatar(starter, "md"),
            url = topic_url(t),
            title = esc(&t.title),
            forum = match forum { Some(f) if show_forum => format!(r#"<a class="vq-forum-chip tint-{}" href="{}">{}</a> "#, esc(&f.tint), forum_url(f), esc(&f.name)), _ => String::new() },
            by = name_link(starter),
            started = when(&t.created_at),
            tags = if tags.is_empty() { String::new() } else { format!(r#" <span class="vq-tags">{tags}</span>"#) },
            replies = rules::compact(t.reply_count),
            rw = if t.reply_count == 1 { "reply" } else { "replies" },
            views = rules::compact(t.view_count),
            vw = if t.view_count == 1 { "view" } else { "views" },
            lasturl = t.last_post_id.as_deref().map(post_url).unwrap_or_else(|| topic_url(t)),
            lav = avatar(last, "sm"),
            lname = esc(last.map(|p| p.display_name.as_str()).unwrap_or("")),
            lwhen = when(&t.last_post_at),
        ));
    }
    format!(
        r#"<div class="vq-card vq-topics"><div class="vq-thead"><span>Topic</span><span>Replies</span><span class="vq-hide-sm">Views</span><span>Last post</span></div>{out}</div>"#
    )
}

/// Board statistics, who is online, newest member and tags.
async fn side(state: &AppState, c: &Ctx) -> String {
    let st = repo::stats(&state.db).await;
    let since = vuuut_core::dates::to_db_string(&(Utc::now() - Duration::minutes(15)));
    let online = repo::online(&state.db, &since, 30).await;
    let (newest, _) = repo::profiles(
        &state.db,
        &repo::Browse { order: "new", status: Some("active"), limit: 1, ..Default::default() },
    )
    .await;
    let tags = repo::popular_tags(&state.db, &c.readable, 14).await;
    let mut out = format!(
        r#"<section class="vq-card vq-side-card"><h3>Board statistics</h3><dl class="vq-stats"><div><dt>Topics</dt><dd>{}</dd></div><div><dt>Posts</dt><dd>{}</dd></div><div><dt>Members</dt><dd>{}</dd></div></dl>{}</section>"#,
        rules::compact(st.topics),
        rules::compact(st.posts),
        rules::compact(st.members),
        newest
            .first()
            .map(|p| format!(
                r#"<p class="vq-muted vq-small">Welcome to our newest member, {}</p>"#,
                name_link(Some(p))
            ))
            .unwrap_or_default(),
    );
    out.push_str(&format!(
        r#"<section class="vq-card vq-side-card"><h3>Who's online <small class="vq-muted">{}</small></h3>{}</section>"#,
        online.len(),
        if online.is_empty() {
            r#"<p class="vq-muted vq-small">Nobody in the last 15 minutes.</p>"#.to_string()
        } else {
            format!(
                r#"<div class="vq-online">{}</div>"#,
                online
                    .iter()
                    .map(|p| format!(
                        r#"<a href="{}" title="{}">{}</a>"#,
                        user_url(&p.username),
                        esc(&p.display_name),
                        avatar(Some(p), "sm")
                    ))
                    .collect::<String>()
            )
        },
    ));
    if !tags.is_empty() {
        out.push_str(&format!(
            r#"<section class="vq-card vq-side-card"><h3>Popular tags</h3><div class="vq-tags">{}</div></section>"#,
            tags.iter()
                .map(|(t, n)| format!(r#"<a class="vq-tag" href="{}">{}<small>{n}</small></a>"#, tag_url(t), esc(t)))
                .collect::<String>()
        ));
    }
    if !c.s.guidelines.is_empty() {
        out.push_str(&format!(
            r#"<section class="vq-card vq-side-card"><h3>Guidelines</h3><div class="vq-prose-sm">{}</div></section>"#,
            vuuut_core::directory::paragraphs(&c.s.guidelines)
        ));
    }
    out
}

/// The Markdown composer.
fn composer(_c: &Ctx, action: &str, hidden: &str, body: &str, placeholder: &str, submit: &str) -> String {
    format!(
        r#"<div class="vq-composer" data-composer><form method="post" action="{action}" class="vq-composer-form">{hidden}<div class="vq-toolbar" role="toolbar" aria-label="Formatting">
<button type="button" data-md="bold" title="Bold"><b>B</b></button><button type="button" data-md="italic" title="Italic"><i>I</i></button><button type="button" data-md="link" title="Link">🔗</button>
<button type="button" data-md="quote" title="Quote">❝</button><button type="button" data-md="code" title="Code">&lt;/&gt;</button><button type="button" data-md="list" title="List">•</button>
<label class="vq-upload" title="Add a picture">🖼<input type="file" accept="image/jpeg,image/png,image/webp,image/gif" data-upload="{up}"></label>
<button type="button" class="vq-preview-btn" data-preview="{pv}">Preview</button></div>
<textarea name="body" rows="7" maxlength="{max}" placeholder="{ph}" required data-autogrow data-md-target>{body}</textarea>
<div class="vq-preview vq-post-body" data-preview-out hidden></div>
<div class="vq-composer-bar"><span class="vq-muted vq-small">Markdown supported · @mention people · Ctrl+Enter to send</span><button class="vq-btn" type="submit">{submit}</button></div></form></div>"#,
        up = link("/forums/upload/"),
        pv = link("/forums/preview/"),
        max = rules::MAX_POST,
        ph = esc(placeholder),
        body = esc(body),
        submit = esc(submit),
    )
}

fn sign_in_prompt(c: &Ctx, what: &str) -> String {
    match &c.member {
        Some(_) => String::new(),
        None => format!(
            r##"<div class="vq-card vq-prompt"><p>Sign in to {what}.</p><div class="vq-row vq-center"><a class="vq-btn" href="#/portal/signin" data-portal="signin">Sign in</a><a class="vq-btn vq-btn-ghost" href="#/portal/signup" data-portal="signup">Create an account</a></div></div>"##,
            what = esc(what)
        ),
    }
}

// ---------------------------------------------------------------------------
// the board
// ---------------------------------------------------------------------------

async fn index_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let c = match open(&state, &headers, &q, BASE).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    // The newest post of every forum, with their topics and authors.
    let last_topics: Vec<String> = c.tree.iter().filter_map(|f| f.last_topic_id.clone()).collect();
    let topics = repo::topics_by_ids(&state.db, &last_topics).await;
    let last_people: Vec<String> = c.tree.iter().filter_map(|f| f.last_member_id.clone()).collect();
    let people = repo::profiles_by_ids(&state.db, &last_people).await;
    // A forum's numbers include its subforums'.
    let children = |id: &str| -> Vec<&repo::Forum> {
        c.tree.iter().filter(|f| f.parent_id.as_deref() == Some(id) && !f.is_category() && c.readable(f)).collect()
    };
    let forum_row = |f: &repo::Forum| -> String {
        let subs = children(&f.id);
        let topics_n = f.topic_count + subs.iter().map(|s| s.topic_count).sum::<i64>();
        let posts_n = f.post_count + subs.iter().map(|s| s.post_count).sum::<i64>();
        let newest = std::iter::once(f)
            .chain(subs.iter().copied())
            .filter(|x| x.last_post_at.is_some())
            .max_by(|a, b| a.last_post_at.cmp(&b.last_post_at));
        let last = newest.and_then(|n| {
            let t = topics.get(n.last_topic_id.as_deref()?)?;
            let p = n.last_member_id.as_ref().and_then(|m| people.get(m));
            Some(format!(
                r#"<a class="vq-frow-last" href="{u}">{av}<span><b>{title}</b><small>{name} · {w}</small></span></a>"#,
                u = n.last_post_id.as_deref().map(post_url).unwrap_or_else(|| topic_url(t)),
                av = avatar(p, "sm"),
                title = esc(&t.title),
                name = esc(p.map(|p| p.display_name.as_str()).unwrap_or("")),
                w = when(n.last_post_at.as_deref().unwrap_or("")),
            ))
        }).unwrap_or_else(|| r#"<span class="vq-frow-last vq-muted vq-small">No posts yet</span>"#.into());
        let badges = format!(
            "{}{}{}",
            f.access().badge().map(|b| format!(r#" <span class="vq-pill">🔒 {b}</span>"#)).unwrap_or_default(),
            if f.locked != 0 { r#" <span class="vq-pill">Locked</span>"# } else { "" },
            if f.qa() { r#" <span class="vq-pill">Q&amp;A</span>"# } else { "" },
        );
        format!(
            r#"<div class="vq-frow">{icon}<div class="vq-frow-main"><a class="vq-frow-name" href="{u}">{name}</a>{badges}<p>{desc}</p>{subs}</div>
<div class="vq-frow-num"><b>{tn}</b><small>topics</small></div><div class="vq-frow-num vq-hide-sm"><b>{pn}</b><small>posts</small></div>{last}</div>"#,
            icon = forum_icon(f, "md"),
            u = forum_url(f),
            name = esc(&f.name),
            desc = esc(&f.description),
            subs = if subs.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<div class="vq-subforums">{}</div>"#,
                    subs.iter()
                        .map(|s| format!(r#"<a href="{}">↳ {}</a>"#, forum_url(s), esc(&s.name)))
                        .collect::<String>()
                )
            },
            tn = rules::compact(topics_n),
            pn = rules::compact(posts_n),
        )
    };
    let mut blocks = String::new();
    let loose: Vec<&repo::Forum> =
        c.tree.iter().filter(|f| !f.is_category() && f.parent_id.is_none() && c.readable(f)).collect();
    if !loose.is_empty() {
        blocks.push_str(&format!(
            r#"<section class="vq-card vq-cat"><div class="vq-forums">{}</div></section>"#,
            loose.iter().map(|f| forum_row(f)).collect::<String>()
        ));
    }
    for cat in c.tree.iter().filter(|f| f.is_category() && f.parent_id.is_none() && c.readable(f)) {
        let forums: Vec<&repo::Forum> = c
            .tree
            .iter()
            .filter(|f| f.parent_id.as_deref() == Some(cat.id.as_str()) && !f.is_category() && c.readable(f))
            .collect();
        if forums.is_empty() {
            continue;
        }
        blocks.push_str(&format!(
            r#"<section class="vq-card vq-cat tint-{tint}" id="c-{slug}"><header class="vq-cat-head"><h2>{icon}{name}</h2>{desc}</header><div class="vq-forums">{rows}</div></section>"#,
            tint = esc(&cat.tint),
            slug = esc(&cat.slug),
            icon = if cat.icon.is_empty() { String::new() } else { format!("<span>{}</span> ", esc(&cat.icon)) },
            name = esc(&cat.name),
            desc = if cat.description.is_empty() { String::new() } else { format!("<p>{}</p>", esc(&cat.description)) },
            rows = forums.iter().map(|f| forum_row(f)).collect::<String>(),
        ));
    }
    if blocks.is_empty() {
        blocks = r#"<div class="vq-card vq-empty"><b>No forums yet.</b><p>The board is being set up — check back soon.</p></div>"#.into();
    }
    // Announcements across the board.
    let (ann, _) = repo::topics(
        &state.db,
        &repo::TopicQuery { forum_ids: Some(&c.readable), announcements: Some(true), limit: 5, ..Default::default() },
    )
    .await;
    let ann_html = if ann.is_empty() {
        String::new()
    } else {
        format!(r#"<h2 class="vq-h2">Announcements</h2>{}"#, topic_rows(&state, &c, &ann, true).await)
    };
    let (latest, _) = repo::topics(
        &state.db,
        &repo::TopicQuery { forum_ids: Some(&c.readable), announcements: Some(false), limit: 6, ..Default::default() },
    )
    .await;
    let latest_html = if latest.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="vq-h2-row"><h2 class="vq-h2">Latest</h2><a class="vq-link" href="{}">All latest →</a></div>{}"#,
            link("/forums/latest/"),
            topic_rows(&state, &c, &latest, true).await
        )
    };
    let main = format!(
        r#"<header class="vq-hero"><h1>{t}</h1>{intro}</header>{ann_html}{blocks}{latest_html}"#,
        t = esc(&c.s.title),
        intro =
            if c.s.intro.is_empty() { String::new() } else { format!(r#"<p class="vq-lede">{}</p>"#, esc(&c.s.intro)) },
    );
    let side_html = side(&state, &c).await;
    let title = c.s.title.clone();
    let intro = c.s.intro.clone();
    page(&state, &headers, BASE, &title, &intro, shell(&c, "index", &main, &side_html)).await
}

/// `/forums/latest/?view=`.
async fn latest_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}latest/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let me = c.me_id().map(str::to_string);
    let view = match q.get("view").map(String::as_str) {
        Some(v @ ("new" | "top" | "unanswered")) => v,
        Some(v @ ("unread" | "watching" | "mine")) if me.is_some() => v,
        _ => "latest",
    };
    let period = match q.get("period").map(String::as_str) {
        Some(p @ ("week" | "month" | "year" | "all")) => p,
        _ => "month",
    };
    let since = match (view, period) {
        ("top", "week") => Some(Utc::now() - Duration::days(7)),
        ("top", "month") => Some(Utc::now() - Duration::days(30)),
        ("top", "year") => Some(Utc::now() - Duration::days(365)),
        _ => None,
    }
    .map(|d| vuuut_core::dates::to_db_string(&d));
    let page_n = page_param(&q);
    let per = c.s.per_page;
    let (topics, total) = repo::topics(
        &state.db,
        &repo::TopicQuery {
            forum_ids: Some(&c.readable),
            unanswered: view == "unanswered",
            unread_for: if view == "unread" { me.as_deref() } else { None },
            watched_by: if view == "watching" { me.as_deref() } else { None },
            author: if view == "mine" { me.as_deref() } else { None },
            pending_for: me.as_deref(),
            since: since.as_deref(),
            order: match view {
                "new" => "new",
                "top" => "top",
                _ => "latest",
            },
            limit: per,
            offset: (page_n - 1) * per,
            ..Default::default()
        },
    )
    .await;
    let tab = |v: &str, label: &str| {
        format!(
            r#"<a class="vq-tab{on}" href="{}?view={v}">{label}</a>"#,
            link(&path),
            on = if v == view { " on" } else { "" }
        )
    };
    let mut tabs = vec![tab("latest", "Latest"), tab("new", "New"), tab("top", "Top"), tab("unanswered", "Unanswered")];
    if me.is_some() {
        tabs.push(tab("unread", "Unread"));
        tabs.push(tab("watching", "Watching"));
        tabs.push(tab("mine", "My topics"));
    }
    let periods = if view == "top" {
        let p = |k: &str, l: &str| {
            format!(
                r#"<a class="vq-chip{on}" href="{}?view=top&amp;period={k}">{l}</a>"#,
                link(&path),
                on = if k == period { " on" } else { "" }
            )
        };
        format!(
            r#"<div class="vq-row">{}{}{}{}</div>"#,
            p("week", "This week"),
            p("month", "This month"),
            p("year", "This year"),
            p("all", "All time")
        )
    } else {
        String::new()
    };
    let list = topic_rows(&state, &c, &topics, true).await;
    let empty = if list.is_empty() {
        format!(
            r#"<div class="vq-card vq-empty"><b>{}</b></div>"#,
            match view {
                "unread" => "You're all caught up.",
                "watching" => "You aren't watching any topics yet.",
                "mine" => "You haven't started any topics yet.",
                "unanswered" => "Every topic has a reply. Nice.",
                _ => "Nothing here yet.",
            }
        )
    } else {
        String::new()
    };
    let read_all = if view == "unread" && !list.is_empty() {
        format!(
            r#"<form method="post" action="{}"><button class="vq-btn vq-btn-ghost vq-btn-sm" type="submit">Mark all read</button></form>"#,
            link("/forums/read-all/")
        )
    } else {
        String::new()
    };
    let main = format!(
        r#"<header class="vq-hero vq-hero-row"><h1>{h}</h1>{read_all}</header><nav class="vq-tabs">{tabs}</nav>{periods}{list}{empty}{pager}"#,
        h = match view {
            "new" => "New topics",
            "top" => "Top topics",
            "unanswered" => "Unanswered",
            "unread" => "Unread",
            "watching" => "Watching",
            "mine" => "My topics",
            _ => "Latest",
        },
        tabs = tabs.join(""),
        pager = pager(
            &format!(
                "{}?view={view}{}",
                link(&path),
                if view == "top" { format!("&amp;period={period}") } else { String::new() }
            ),
            page_n,
            rules::pages(total, per)
        ),
    );
    let key = match view {
        "top" => "top",
        "unread" => "unread",
        _ => "latest",
    };
    page(&state, &headers, &path, "Latest topics", "", shell(&c, key, &main, "")).await
}

async fn tag_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tag): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let tag: String = vuuut_core::directory::slugify(&tag).chars().take(30).collect();
    let path = format!("{BASE}tags/{tag}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if tag.is_empty() {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    }
    let page_n = page_param(&q);
    let per = c.s.per_page;
    let (topics, total) = repo::topics(
        &state.db,
        &repo::TopicQuery {
            forum_ids: Some(&c.readable),
            tag: Some(&tag),
            pending_for: c.me_id(),
            limit: per,
            offset: (page_n - 1) * per,
            ..Default::default()
        },
    )
    .await;
    let list = topic_rows(&state, &c, &topics, true).await;
    let main = format!(
        r#"{crumbs}<header class="vq-hero"><h1><span class="vq-tag vq-tag-lg">{t}</span></h1><p class="vq-lede">{n}</p></header>{list}{empty}{pager}"#,
        crumbs = crumbs(&c, None, Some(&format!("#{tag}"))),
        t = esc(&tag),
        n = esc(&plural(total, "topic", "topics")),
        empty =
            if list.is_empty() { r#"<div class="vq-card vq-empty"><b>No topics with this tag.</b></div>"# } else { "" },
        pager = pager(&link(&path), page_n, rules::pages(total, per)),
    );
    page(&state, &headers, &path, &format!("#{tag}"), "", shell(&c, "", &main, "")).await
}

async fn search_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}search/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let term = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 100);
    let page_n = page_param(&q);
    let per = c.s.per_page;
    let mut results = String::new();
    let mut count = String::new();
    if term.chars().count() >= 2 {
        let (posts, total) = repo::search_posts(&state.db, &term, &c.readable, per, (page_n - 1) * per).await;
        let tids: Vec<String> = posts.iter().map(|p| p.topic_id.clone()).collect();
        let topics = repo::topics_by_ids(&state.db, &tids).await;
        let pids: Vec<String> = posts.iter().map(|p| p.member_id.clone()).collect();
        let people = repo::profiles_by_ids(&state.db, &pids).await;
        let needle = term.to_lowercase();
        for p in &posts {
            let Some(t) = topics.get(&p.topic_id) else { continue };
            let text = rules::plain_text(&p.body);
            // A window of text around the first match, the match marked.
            let lower = text.to_lowercase();
            let at = lower.find(&needle).map(|i| lower[..i].chars().count()).unwrap_or(0);
            let start = at.saturating_sub(80);
            let snippet: String = text.chars().skip(start).take(260).collect();
            let snippet_html = {
                let e = esc(&snippet);
                let le = e.to_lowercase();
                let ne = esc(&needle);
                match le.find(&ne) {
                    Some(i) if e.is_char_boundary(i) && e.is_char_boundary(i + ne.len()) => {
                        format!("{}<mark>{}</mark>{}", &e[..i], &e[i..i + ne.len()], &e[i + ne.len()..])
                    }
                    _ => e,
                }
            };
            let author = people.get(&p.member_id);
            results.push_str(&format!(
                r#"<a class="vq-card vq-result" href="{u}"><span class="vq-result-title">{title}{n}</span><span class="vq-result-meta">{forum} · {who} · {w}</span><span class="vq-result-text">{pre}{snip}{post}</span></a>"#,
                u = post_url(&p.id),
                title = esc(&t.title),
                n = if p.number > 1 { format!(r#" <small class="vq-muted">#{}</small>"#, p.number) } else { String::new() },
                forum = esc(c.forum(&t.forum_id).map(|f| f.name.as_str()).unwrap_or("")),
                who = esc(author.map(|a| a.display_name.as_str()).unwrap_or("Former member")),
                w = esc(&ago(p.created(), Utc::now())),
                pre = if start > 0 { "…" } else { "" },
                snip = snippet_html,
                post = if text.chars().count() > start + 260 { "…" } else { "" },
            ));
        }
        count = format!(r#"<p class="vq-lede">{} for “{}”</p>"#, esc(&plural(total, "result", "results")), esc(&term));
        if results.is_empty() {
            results =
                r#"<div class="vq-card vq-empty"><b>Nothing matches.</b><p>Try fewer or different words.</p></div>"#
                    .into();
        }
        results.push_str(&pager(
            &format!("{}?q={}", link(&path), vuuut_core::social_media::encode(&term)),
            page_n,
            rules::pages(total, per),
        ));
    }
    let main = format!(
        r#"<header class="vq-hero"><h1>Search</h1>{count}</header><form class="vq-search" method="get" action="{a}"><input type="search" name="q" value="{qv}" placeholder="Search topics and posts…" autofocus minlength="2"><button class="vq-btn" type="submit">Search</button></form><div class="vq-results">{results}</div>"#,
        a = link(&path),
        qv = esc(&term),
    );
    page(&state, &headers, &path, "Search", "", shell(&c, "", &main, "")).await
}

async fn rss(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let s = vuuut_api::forums::settings(&state);
    if !s.enabled || s.visibility == "members" {
        return StatusCode::NOT_FOUND.into_response();
    }
    let _ = headers;
    let tree = repo::all_forums(&state.db).await;
    let readable = vuuut_api::forums::readable(&tree, &Viewer::default());
    let (topics, _) = repo::topics(
        &state.db,
        &repo::TopicQuery { forum_ids: Some(&readable), order: "new", limit: 30, ..Default::default() },
    )
    .await;
    let firsts: Vec<String> = topics.iter().filter_map(|t| t.first_post_id.clone()).collect();
    let posts = repo::posts_by_ids(&state.db, &firsts).await;
    let site = state.site_url();
    let abs = |p: &str| vuuut_core::url::absolute(&site, p);
    let x = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let items: String = topics.iter().map(|t| {
        let body = t.first_post_id.as_ref().and_then(|p| posts.get(p)).map(|p| rules::render_markdown(&p.body, |_| false, |u| u.into())).unwrap_or_default();
        format!(
            "<item><title>{}</title><link>{}</link><guid isPermaLink=\"false\">{}</guid><pubDate>{}</pubDate><category>{}</category><description>{}</description></item>",
            x(&t.title), x(&abs(&topic_url(t))), x(&t.id), t.created().format("%a, %d %b %Y %H:%M:%S +0000"),
            x(tree.iter().find(|f| f.id == t.forum_id).map(|f| f.name.as_str()).unwrap_or("")), x(&body),
        )
    }).collect();
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>{}</title><link>{}</link><description>{}</description>{items}</channel></rss>"#,
        x(&s.title),
        x(&abs(&link(BASE))),
        x(&s.intro),
    );
    (
        [(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=300")],
        xml,
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// a forum
// ---------------------------------------------------------------------------

async fn forum_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}f/{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(f) = c.tree.iter().find(|f| f.slug == slug && !f.is_category()).cloned().filter(|f| c.readable(f)) else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    let sort = match q.get("sort").map(String::as_str) {
        Some(s @ ("new" | "top" | "views")) => s,
        _ => "latest",
    };
    let page_n = page_param(&q);
    let per = c.s.per_page;
    let subs: Vec<&repo::Forum> = c
        .tree
        .iter()
        .filter(|x| x.parent_id.as_deref() == Some(f.id.as_str()) && !x.is_category() && c.readable(x))
        .collect();
    let subs_html = if subs.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="vq-card vq-subs">{}</div>"#,
            subs.iter()
                .map(|s| format!(
                    r#"<a class="vq-sub" href="{}">{}<span><b>{}</b><small>{} · {}</small></span></a>"#,
                    forum_url(s),
                    forum_icon(s, "sm"),
                    esc(&s.name),
                    plural(s.topic_count, "topic", "topics"),
                    plural(s.post_count, "post", "posts")
                ))
                .collect::<String>()
        )
    };
    let (ann, _) = if page_n == 1 {
        repo::topics(
            &state.db,
            &repo::TopicQuery {
                forum_ids: Some(&c.readable),
                announcements: Some(true),
                limit: 5,
                ..Default::default()
            },
        )
        .await
    } else {
        (Vec::new(), 0)
    };
    let (topics, total) = repo::topics(
        &state.db,
        &repo::TopicQuery {
            forum_id: Some(&f.id),
            announcements: Some(false),
            pending_for: c.me_id(),
            status: if c.is_mod() { Some("any") } else { None },
            sticky_first: sort == "latest",
            order: sort,
            limit: per,
            offset: (page_n - 1) * per,
            ..Default::default()
        },
    )
    .await;
    let mut all = ann;
    all.extend(topics);
    let list = topic_rows(&state, &c, &all, false).await;
    let watching = match c.me_id() {
        Some(m) => repo::is_watching(&state.db, m, "forum", &f.id).await,
        None => false,
    };
    let v = c.viewer;
    let can_post = vuuut_api::forums::can_post(&c.s, &c.tree, &f, &v);
    let new_btn = match (&can_post, c.member.is_some()) {
        (Ok(()), _) => {
            format!(r#"<a class="vq-btn" href="{}?forum={}">+ New topic</a>"#, link("/forums/new/"), esc(&f.slug))
        }
        (Err(_), false) => {
            r##"<a class="vq-btn" href="#/portal/signin" data-portal="signin">Sign in to post</a>"##.to_string()
        }
        (Err(m), true) => format!(r#"<span class="vq-muted vq-small">{}</span>"#, esc(m)),
    };
    let watch_btn = if c.me.is_some() {
        format!(
            r#"<form method="post" action="{}"><button class="vq-btn vq-btn-ghost vq-btn-sm" type="submit" title="Be told about new topics here">{}</button></form>"#,
            link(&format!("{path}watch/")),
            if watching { "🔔 Watching" } else { "🔕 Watch" }
        )
    } else {
        String::new()
    };
    let sort_tab = |k: &str, l: &str| {
        format!(
            r#"<a class="vq-tab{on}" href="{}?sort={k}">{l}</a>"#,
            link(&path),
            on = if k == sort { " on" } else { "" }
        )
    };
    let main = format!(
        r#"{crumbs}<header class="vq-forum-head tint-{tint}">{icon}<div><h1>{name}</h1>{desc}<p class="vq-muted vq-small">{tn} · {pn}{qa}{locked}</p></div><div class="vq-row">{watch_btn}{new_btn}</div></header>
{subs_html}<nav class="vq-tabs">{a}{b}{cc}{d}</nav>{list}{empty}{pager}"#,
        crumbs = crumbs(&c, f.parent_id.as_ref().and_then(|p| c.forum(p)), Some(&f.name)),
        tint = esc(&f.tint),
        icon = forum_icon(&f, "lg"),
        name = esc(&f.name),
        desc = if f.description.is_empty() {
            String::new()
        } else {
            format!(r#"<p class="vq-lede">{}</p>"#, esc(&f.description))
        },
        tn = esc(&plural(f.topic_count, "topic", "topics")),
        pn = esc(&plural(f.post_count, "post", "posts")),
        qa = if f.qa() { " · Questions &amp; answers" } else { "" },
        locked = if f.locked != 0 { " · 🔒 Locked" } else { "" },
        a = sort_tab("latest", "Latest activity"),
        b = sort_tab("new", "Newest"),
        cc = sort_tab("top", "Most active"),
        d = sort_tab("views", "Most viewed"),
        empty = if list.is_empty() {
            r#"<div class="vq-card vq-empty"><b>No topics yet.</b><p>Start the first conversation.</p></div>"#
        } else {
            ""
        },
        pager = pager(&format!("{}?sort={sort}", link(&path)), page_n, rules::pages(total, per)),
    );
    page(&state, &headers, &path, &f.name, &f.description, shell(&c, "", &main, "")).await
}

async fn forum_watch(State(state): State<AppState>, headers: HeaderMap, Path(slug): Path<String>) -> Response {
    let path = format!("{BASE}f/{slug}/");
    let (c, me) = match actor(&state, &headers, &path).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(f) = c.tree.iter().find(|f| f.slug == slug && !f.is_category()).filter(|f| c.readable(f)) else {
        return back_to(BASE, "error", "That forum could not be found.");
    };
    let on = repo::is_watching(&state.db, &me.member_id, "forum", &f.id).await;
    let _ = if on {
        repo::unwatch(&state.db, &me.member_id, "forum", &f.id).await
    } else {
        repo::watch(&state.db, &me.member_id, "forum", &f.id).await
    };
    back_to(
        &path,
        "ok",
        if on {
            "You'll no longer be told about new topics here."
        } else {
            "You'll be told about every new topic here."
        },
    )
}

// ---------------------------------------------------------------------------
// starting a topic
// ---------------------------------------------------------------------------

/// Forums `c` may start a topic in, for the picker.
fn postable<'a>(c: &'a Ctx) -> Vec<&'a repo::Forum> {
    c.tree
        .iter()
        .filter(|f| !f.is_category() && vuuut_api::forums::can_post(&c.s, &c.tree, f, &c.viewer).is_ok())
        .collect()
}

fn new_topic_form(c: &Ctx, chosen: Option<&str>, form: &HashMap<String, String>) -> String {
    let options: String = postable(c)
        .iter()
        .map(|f| {
            let label = match f.parent_id.as_ref().and_then(|p| c.forum(p)) {
                Some(p) => format!("{} › {}", p.name, f.name),
                None => f.name.clone(),
            };
            format!(
                r#"<option value="{}"{}>{}</option>"#,
                esc(&f.slug),
                if Some(f.slug.as_str()) == chosen { " selected" } else { "" },
                esc(&label)
            )
        })
        .collect();
    let get = |k: &str| esc(form.get(k).map(String::as_str).unwrap_or(""));
    let fields = format!(
        r#"<div class="vq-form vq-form-head"><label class="vq-field"><span>Title</span><input name="title" value="{title}" required minlength="{min}" maxlength="{max}" placeholder="What's this about, in a sentence?" autofocus></label>
<div class="vq-grid2"><label class="vq-field"><span>Forum</span><select name="forum" required><option value="">Choose a forum…</option>{options}</select></label>
<label class="vq-field"><span>Tags <small class="vq-muted">(optional, up to {mt})</small></span><input name="tags" value="{tags}" maxlength="200" placeholder="e.g. setup, billing"></label></div></div>"#,
        title = get("title"),
        min = rules::MIN_TITLE,
        max = rules::MAX_TITLE,
        tags = get("tags"),
        mt = rules::MAX_TAGS,
    );
    format!(
        r#"<div class="vq-card vq-new-topic">{}</div>"#,
        composer(
            c,
            &link("/forums/new/"),
            &fields,
            form.get("body").map(String::as_str).unwrap_or(""),
            "Write your post. Markdown works: **bold**, _italic_, `code`, > quotes, lists and links.",
            "Create topic"
        )
    )
}

async fn new_topic_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}new/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if c.member.is_none() {
        let main = format!(
            "<header class=\"vq-hero\"><h1>Start a new topic</h1></header>{}",
            sign_in_prompt(&c, "start a topic")
        );
        return page(&state, &headers, &path, "New topic", "", shell(&c, "", &main, "")).await;
    }
    if postable(&c).is_empty() {
        let main = r#"<header class="vq-hero"><h1>Start a new topic</h1></header><div class="vq-card vq-empty"><b>There's nowhere you can post right now.</b></div>"#;
        return page(&state, &headers, &path, "New topic", "", shell(&c, "", main, "")).await;
    }
    let chosen = q.get("forum").map(String::as_str);
    let form = new_topic_form(&c, chosen, &HashMap::new());
    let guide = if c.s.guidelines.is_empty() {
        String::new()
    } else {
        format!(
            r#"<details class="vq-card vq-guidelines"><summary>Before you post: our guidelines</summary>{}</details>"#,
            vuuut_core::directory::paragraphs(&c.s.guidelines)
        )
    };
    let main = format!(
        r#"{}<header class="vq-hero"><h1>Start a new topic</h1></header>{guide}{form}"#,
        crumbs(&c, None, Some("New topic"))
    );
    page(&state, &headers, &path, "New topic", "", shell(&c, "", &main, "")).await
}

async fn new_topic_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}new/");
    let (c, me) = match active_actor(&state, &headers, &path).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let slug = form.get("forum").map(String::as_str).unwrap_or("");
    let back = format!("{path}?forum={}", vuuut_core::social_media::encode(slug));
    let Some(f) = c.tree.iter().find(|f| f.slug == slug && !f.is_category()).cloned() else {
        return back_to(&back, "error", "Choose a forum for your topic.");
    };
    if rate_limited(&state, "post", &me.member_id).await {
        return back_to(&back, "error", "You're posting very quickly — please wait a few minutes.");
    }
    let input = match rules::TopicInput::from_form(&form, &c.s.blocked_words) {
        Ok(i) => i,
        Err(m) => return back_to(&back, "error", &m),
    };
    match vuuut_api::forums::start_topic(&state, &me, &c.viewer, &f, &input).await {
        Ok((t, true)) => back_to(
            &format!("/forums/f/{}/", f.slug),
            "ok",
            &format!("Thanks! “{}” will appear once a moderator approves it.", t.title),
        ),
        Ok((t, false)) => Redirect::to(&topic_url(&t)).into_response(),
        Err(m) => back_to(&back, "error", &m),
    }
}

// ---------------------------------------------------------------------------
// a topic
// ---------------------------------------------------------------------------

/// The topic if `c` may see it, with its forum.
fn visible_topic(c: &Ctx, t: Option<repo::Topic>) -> Option<(repo::Topic, repo::Forum)> {
    let t = t?;
    let f = c.forum(&t.forum_id)?.clone();
    if !c.readable(&f) {
        return None;
    }
    match t.status.as_str() {
        "published" => Some((t, f)),
        _ if c.is_mod() => Some((t, f)),
        "pending" if c.me_id() == Some(t.member_id.as_str()) => Some((t, f)),
        _ => None,
    }
}

async fn topic_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}t/{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some((t, f)) = visible_topic(&c, repo::topic_by_slug(&state.db, &slug).await) else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    let per = c.s.per_page;
    let me = c.me_id().map(str::to_string);
    // `?n=` jumps to a post number.
    if let Some(n) = q.get("n").and_then(|n| n.parse::<i64>().ok()) {
        let pos =
            repo::position_in_topic(&state.db, &t.id, n.min(t.last_number.max(n)), me.as_deref(), c.is_mod()).await;
        let pg = rules::page_of(pos, per);
        return Redirect::to(&format!(
            "{}{}#post-{n}",
            topic_url(&t),
            if pg > 1 { format!("?page={pg}") } else { String::new() }
        ))
        .into_response();
    }
    let page_n = page_param(&q);
    let (posts, total) = repo::topic_posts(&state.db, &t.id, me.as_deref(), c.is_mod(), per, (page_n - 1) * per).await;
    let last_page = rules::pages(total, per);
    if page_n > last_page {
        return Redirect::to(&format!("{}?page={last_page}", topic_url(&t))).into_response();
    }
    repo::add_view(&state.db, &t.id).await;
    if let (Some(m), Some(maxn)) = (&me, posts.iter().map(|p| p.number).max()) {
        repo::mark_read(&state.db, m, &t.id, maxn).await;
        repo::mark_notifications_read(&state.db, m, Some(&t.id)).await;
    }
    let html = render_posts(&state, &c, &t, &f, &posts).await;
    let watching = match &me {
        Some(m) => repo::is_watching(&state.db, m, "topic", &t.id).await,
        None => false,
    };
    let status = format!(
        "{}{}{}{}{}",
        if t.sticky == 2 {
            r#"<span class="vq-pill">📣 Announcement</span>"#
        } else if t.sticky == 1 {
            r#"<span class="vq-pill">📌 Pinned</span>"#
        } else {
            ""
        },
        if t.locked != 0 { r#"<span class="vq-pill">🔒 Closed</span>"# } else { "" },
        if t.solved_post_id.is_some() { r#"<span class="vq-pill vq-pill-ok">✓ Solved</span>"# } else { "" },
        if t.status == "pending" { r#"<span class="vq-pill vq-pill-warn">Awaiting approval</span>"# } else { "" },
        if t.status == "hidden" { r#"<span class="vq-pill vq-pill-bad">Hidden</span>"# } else { "" },
    );
    let tags: String =
        t.tags().iter().map(|g| format!(r#"<a class="vq-tag" href="{}">{}</a>"#, tag_url(g), esc(g))).collect();
    let mod_tools = if c.is_mod() {
        let moves: String = c
            .tree
            .iter()
            .filter(|x| !x.is_category() && x.id != f.id)
            .map(|x| format!(r#"<option value="{}">{}</option>"#, esc(&x.id), esc(&x.name)))
            .collect();
        let act = |a: &str, l: &str, confirm: &str| {
            format!(
                r#"<form method="post" action="{u}"{cf}><input type="hidden" name="action" value="{a}"><button type="submit">{l}</button></form>"#,
                u = link(&format!("{path}moderate/")),
                cf = if confirm.is_empty() { String::new() } else { format!(r#" data-confirm="{}""#, esc(confirm)) },
            )
        };
        let mut items = Vec::new();
        items.push(if t.sticky == 1 { act("unpin", "Unpin", "") } else { act("pin", "📌 Pin in forum", "") });
        items.push(if t.sticky == 2 {
            act("unpin", "Remove announcement", "")
        } else {
            act("announce", "📣 Make announcement", "")
        });
        items.push(if t.locked != 0 { act("open", "🔓 Reopen", "") } else { act("close", "🔒 Close", "") });
        items.push(match t.status.as_str() {
            "published" => act("hide", "Hide topic", "Hide this topic from everyone but moderators?"),
            _ => act("publish", "Publish topic", ""),
        });
        items.push(act("delete", "Delete topic", "Delete this topic and every post in it?|This cannot be undone."));
        format!(
            r#"<details class="vq-menu vq-modmenu"><summary class="vq-btn vq-btn-ghost vq-btn-sm">🛡 Moderate</summary><div class="vq-menu-list">{}
<form method="post" action="{u}" class="vq-move"><input type="hidden" name="action" value="move"><select name="forum" aria-label="Move to">{moves}</select><button type="submit">Move</button></form></div></details>"#,
            items.join(""),
            u = link(&format!("{path}moderate/")),
        )
    } else {
        String::new()
    };
    let watch = if c.me.is_some() {
        format!(
            r#"<form method="post" action="{}"><button class="vq-btn vq-btn-ghost vq-btn-sm" type="submit">{}</button></form>"#,
            link(&format!("{path}watch/")),
            if watching { "🔔 Watching" } else { "🔕 Watch" }
        )
    } else {
        String::new()
    };
    let reply_box = match (&c.member, &c.me) {
        (None, _) => sign_in_prompt(&c, "reply"),
        _ if t.status != "published" => String::new(),
        _ if t.locked != 0 && !c.is_mod() => {
            r#"<div class="vq-card vq-prompt"><p>🔒 This topic is closed to new replies.</p></div>"#.to_string()
        }
        (Some(_), me) if me.as_ref().is_some_and(|p| !p.active()) => {
            r#"<div class="vq-card vq-prompt"><p>Your account can't reply right now.</p></div>"#.to_string()
        }
        (Some(_), _) => match vuuut_api::forums::can_post(&c.s, &c.tree, &f, &c.viewer) {
            Ok(()) => format!(
                r#"<section class="vq-card vq-reply" id="reply"><h2 class="vq-h3">Your reply</h2><div class="vq-replying" data-replying hidden>Replying to <b data-replying-name></b> <button type="button" class="vq-link" data-replying-clear>×</button></div>{}</section>"#,
                composer(
                    &c,
                    &link(&format!("{path}reply/")),
                    r#"<input type="hidden" name="reply_to" value="" data-reply-to>"#,
                    "",
                    "Write a reply…",
                    "Reply"
                )
            ),
            Err(m) => format!(r#"<div class="vq-card vq-prompt"><p>{}</p></div>"#, esc(&m)),
        },
    };
    let solved = match (&t.solved_post_id, page_n) {
        (Some(sp), 1) => match repo::find_post(&state.db, sp).await.filter(|p| p.status == "published") {
            Some(p) => {
                let a = repo::profile(&state.db, &p.member_id).await;
                format!(
                    r#"<a class="vq-card vq-solution" href="{u}"><b>✓ Solved</b> by {who} — {ex} <span class="vq-link">Go to answer →</span></a>"#,
                    u = post_url(&p.id),
                    who = esc(a.as_ref().map(|a| a.display_name.as_str()).unwrap_or("a former member")),
                    ex = esc(&rules::excerpt(&p.body, 140)),
                )
            }
            None => String::new(),
        },
        _ => String::new(),
    };
    let main = format!(
        r#"{crumbs}<header class="vq-topic-head"><h1>{title}</h1><div class="vq-row">{status}{tags}</div>
<div class="vq-topic-meta"><span>{replies} · {views} · {likes}</span><div class="vq-row">{watch}{mod_tools}</div></div></header>
{solved}{pager_top}<div class="vq-posts">{html}</div>{pager}{reply_box}"#,
        crumbs = crumbs(&c, Some(&f), None),
        title = esc(&t.title),
        tags = if tags.is_empty() { String::new() } else { format!(r#"<span class="vq-tags">{tags}</span>"#) },
        replies = esc(&plural(t.reply_count, "reply", "replies")),
        views = esc(&plural(t.view_count + 1, "view", "views")),
        likes = esc(&plural(t.like_count, "like", "likes")),
        pager_top = if last_page > 1 { pager(&topic_url(&t), page_n, last_page) } else { String::new() },
        pager = pager(&topic_url(&t), page_n, last_page),
    );
    let excerpt = posts.first().filter(|p| p.number == 1).map(|p| rules::excerpt(&p.body, 160)).unwrap_or_default();
    page(&state, &headers, &path, &t.title, &excerpt, shell(&c, "", &main, "")).await
}

/// The posts of one page of a topic.
async fn render_posts(state: &AppState, c: &Ctx, t: &repo::Topic, f: &repo::Forum, posts: &[repo::Post]) -> String {
    let mut people: Vec<String> = posts.iter().map(|p| p.member_id.clone()).collect();
    let reply_ids: Vec<String> = posts.iter().filter_map(|p| p.reply_to_id.clone()).collect();
    let replied = repo::posts_by_ids(&state.db, &reply_ids).await;
    people.extend(replied.values().map(|p| p.member_id.clone()));
    let profiles = repo::profiles_by_ids(&state.db, &people).await;
    let ids: Vec<String> = posts.iter().map(|p| p.id.clone()).collect();
    let (liked, marked) = match c.me_id() {
        Some(m) => (repo::liked(&state.db, m, &ids).await, repo::bookmarked(&state.db, m, &ids).await),
        None => (HashSet::new(), HashSet::new()),
    };
    let mut names: Vec<String> = posts.iter().flat_map(|p| rules::mentions(&p.body)).collect();
    names.sort();
    names.dedup();
    let known = repo::existing_usernames(&state.db, &names).await;
    let now = Utc::now();
    let mine_topic = c.me_id() == Some(t.member_id.as_str());
    let mut out = String::new();
    for p in posts {
        let a = profiles.get(&p.member_id);
        let mine = c.me_id() == Some(p.member_id.as_str());
        let active = c.me.as_ref().is_some_and(|m| m.active());
        let in_window = rules::within_edit_window(p.created(), now, c.s.edit_window);
        let can_edit = c.is_mod() || (mine && active && in_window && t.locked == 0);
        let can_delete = c.is_mod() || (mine && active && in_window && (p.number > 1 || t.reply_count == 0));
        let is_answer = t.solved_post_id.as_deref() == Some(p.id.as_str());
        let can_solve = f.qa() && p.number > 1 && p.status == "published" && (c.is_mod() || (mine_topic && active));
        let act = |path: &str, label: &str, confirm: &str| {
            format!(
                r#"<form method="post" action="{}"{}><button type="submit">{}</button></form>"#,
                link(&format!("/forums/p/{}/{path}/", p.id)),
                if confirm.is_empty() { String::new() } else { format!(r#" data-confirm="{}""#, esc(confirm)) },
                label,
            )
        };
        let mut menu = Vec::new();
        if can_edit {
            menu.push(format!(r#"<a href="{}">✏️ Edit</a>"#, link(&format!("/forums/p/{}/edit/", p.id))));
        }
        if c.is_mod() {
            match p.status.as_str() {
                "pending" | "hidden" => menu.push(act("approve", "✓ Approve &amp; publish", "")),
                _ => menu.push(act("hide", "🙈 Hide", "Hide this post from everyone but moderators?")),
            }
        }
        if can_delete {
            menu.push(act(
                "delete",
                "🗑 Delete",
                if p.number == 1 { "Delete this topic?|Every reply in it goes too." } else { "Delete this post?" },
            ));
        }
        if c.me.is_some() && !mine && active {
            menu.push(format!(r#"<form method="post" action="{}" data-report><input type="hidden" name="reason" value=""><button type="submit">🚩 Report</button></form>"#, link(&format!("/forums/p/{}/report/", p.id))));
        }
        let like = if c.me.is_some() && !mine && active && p.status == "published" {
            format!(
                r#"<form method="post" action="{a}" data-like><button class="vq-act{on}" type="submit" aria-pressed="{pr}" title="Like"><span class="vq-heart">{h}</span><span data-n>{n}</span></button></form>"#,
                a = link(&format!("/forums/p/{}/like/", p.id)),
                on = if liked.contains(&p.id) { " on" } else { "" },
                pr = liked.contains(&p.id),
                h = if liked.contains(&p.id) { "♥" } else { "♡" },
                n = if p.like_count > 0 { p.like_count.to_string() } else { String::new() },
            )
        } else {
            format!(
                r#"<span class="vq-act vq-act-static" title="Likes">♡ <span>{}</span></span>"#,
                if p.like_count > 0 { p.like_count.to_string() } else { String::new() }
            )
        };
        let bookmark = if c.me.is_some() {
            format!(
                r#"<form method="post" action="{a}" data-bookmark><button class="vq-act{on}" type="submit" title="Bookmark" aria-pressed="{pr}">{g}</button></form>"#,
                a = link(&format!("/forums/p/{}/bookmark/", p.id)),
                on = if marked.contains(&p.id) { " on" } else { "" },
                pr = marked.contains(&p.id),
                g = if marked.contains(&p.id) { "★" } else { "☆" },
            )
        } else {
            String::new()
        };
        let reply_btns = if c.me.as_ref().is_some_and(|m| m.active())
            && t.status == "published"
            && (t.locked == 0 || c.is_mod())
        {
            format!(
                r#"<button class="vq-act" type="button" data-quote="{id}" data-quote-user="{u}" title="Quote">❝ Quote</button><button class="vq-act" type="button" data-reply="{id}" data-reply-user="{u}">↩ Reply</button>"#,
                id = esc(&p.id),
                u = esc(a.map(|a| a.username.as_str()).unwrap_or("")),
            )
        } else {
            String::new()
        };
        let solve = if can_solve {
            format!(
                r#"<form method="post" action="{}"><button class="vq-act{on}" type="submit" title="{t}">✓ {l}</button></form>"#,
                link(&format!("/forums/p/{}/solve/", p.id)),
                on = if is_answer { " on-ok" } else { "" },
                t = if is_answer { "Unmark as the answer" } else { "Mark as the accepted answer" },
                l = if is_answer { "Accepted" } else { "Accept answer" }
            )
        } else {
            String::new()
        };
        let in_reply = p
            .reply_to_id
            .as_ref()
            .and_then(|r| replied.get(r))
            .map(|r| {
                let ra = profiles.get(&r.member_id);
                format!(
                    r#"<a class="vq-inreply" href="{}">↪ in reply to {} #{}</a>"#,
                    post_url(&r.id),
                    esc(ra.map(|x| x.display_name.as_str()).unwrap_or("a former member")),
                    r.number
                )
            })
            .unwrap_or_default();
        let author_side = match a {
            Some(a) => format!(
                r#"<a href="{u}">{av}</a><div class="vq-author-meta"><a class="vq-name" href="{u}">{n}</a><small>@{h}</small>{title}<small class="vq-rank">{rank}</small><small class="vq-hide-sm">{posts}</small>{op}</div>"#,
                u = user_url(&a.username),
                av = avatar(Some(a), "lg"),
                n = esc(&a.display_name),
                h = esc(&a.username),
                title = if a.moderator() {
                    r#"<span class="vq-pill vq-pill-mod">Moderator</span>"#.to_string()
                } else if !a.title.is_empty() {
                    format!(r#"<span class="vq-pill">{}</span>"#, esc(&a.title))
                } else {
                    String::new()
                },
                rank = rules::rank(a.post_count),
                posts = esc(&plural(a.post_count, "post", "posts")),
                op = if p.member_id == t.member_id && p.number > 1 {
                    r#"<span class="vq-pill vq-pill-op" title="Started this topic">OP</span>"#
                } else {
                    ""
                },
            ),
            None => format!(
                r#"{}<div class="vq-author-meta"><span class="vq-name">Former member</span></div>"#,
                avatar(None, "lg")
            ),
        };
        let signature = match a {
            Some(a) if c.s.signatures && !a.signature.is_empty() => format!(
                r#"<div class="vq-signature">{}</div>"#,
                rules::render_markdown(&a.signature, |_| false, |u| u.into())
            ),
            _ => String::new(),
        };
        let body_html = rules::render_markdown(&p.body, |u| known.contains(u), user_url);
        out.push_str(&format!(
            r#"<article class="vq-card vq-post{answer}{state}" id="post-{n}" data-post="{id}"><aside class="vq-author">{author_side}</aside><div class="vq-post-main">
<header class="vq-post-head">{in_reply}<span class="vq-post-status">{status}</span><a class="vq-post-num" href="{plink}" title="Link to this post">{w} · #{n}</a></header>
{answer_badge}<div class="vq-post-body">{body_html}</div>{edited}{signature}
<div class="vq-raw" data-raw="{id}" hidden>{raw}</div>
<footer class="vq-post-acts">{like}{solve}{reply_btns}{bookmark}<button class="vq-act" type="button" data-share="{abs}" title="Copy link">🔗</button>{menu}</footer></div></article>"#,
            answer = if is_answer { " is-answer" } else { "" },
            state = match p.status.as_str() { "pending" => " is-pending", "hidden" => " is-hidden", _ => "" },
            n = p.number,
            id = esc(&p.id),
            status = match p.status.as_str() { "pending" => r#"<span class="vq-pill vq-pill-warn">Awaiting approval</span>"#, "hidden" => r#"<span class="vq-pill vq-pill-bad">Hidden</span>"#, _ => "" },
            plink = post_url(&p.id),
            w = when(&p.created_at),
            answer_badge = if is_answer { r#"<div class="vq-answer-badge">✓ Accepted answer</div>"# } else { "" },
            edited = if p.edit_count > 0 { format!(r#"<p class="vq-edited">Edited {}</p>"#, p.edited_at.as_deref().map(when).unwrap_or_default()) } else { String::new() },
            raw = esc(&p.body),
            abs = esc(&vuuut_core::url::absolute(&state.site_url(), &post_url(&p.id))),
            menu = if menu.is_empty() { String::new() } else { format!(r#"<details class="vq-menu"><summary class="vq-act" aria-label="More">⋯</summary><div class="vq-menu-list">{}</div></details>"#, menu.join("")) },
        ));
    }
    out
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct ReplyForm {
    body: String,
    reply_to: String,
}

async fn topic_reply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Form(f): Form<ReplyForm>,
) -> Response {
    let path = format!("{BASE}t/{slug}/");
    let (c, me) = match active_actor(&state, &headers, &path).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((t, forum)) = visible_topic(&c, repo::topic_by_slug(&state.db, &slug).await) else {
        return back_to(BASE, "error", "That topic is no longer here.");
    };
    if rate_limited(&state, "post", &me.member_id).await {
        return back_to(&format!("{path}#reply"), "error", "You're posting very quickly — please wait a few minutes.");
    }
    let reply_to =
        if vuuut_core::ids::is_objectid(&f.reply_to) { repo::find_post(&state.db, &f.reply_to).await } else { None };
    match vuuut_api::forums::reply(&state, &me, &c.viewer, &t, &forum, &f.body, reply_to.as_ref()).await {
        Ok((_, true)) => back_to(&path, "ok", "Thanks! Your reply will appear once a moderator approves it."),
        Ok((p, false)) => Redirect::to(&post_url(&p.id)).into_response(),
        Err(m) => back_to(&format!("{path}#reply"), "error", &m),
    }
}

async fn topic_watch(State(state): State<AppState>, headers: HeaderMap, Path(slug): Path<String>) -> Response {
    let path = format!("{BASE}t/{slug}/");
    let (c, me) = match actor(&state, &headers, &path).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((t, _)) = visible_topic(&c, repo::topic_by_slug(&state.db, &slug).await) else {
        return back_to(BASE, "error", "That topic is no longer here.");
    };
    let on = repo::is_watching(&state.db, &me.member_id, "topic", &t.id).await;
    let _ = if on {
        repo::unwatch(&state.db, &me.member_id, "topic", &t.id).await
    } else {
        repo::watch(&state.db, &me.member_id, "topic", &t.id).await
    };
    back_to(
        &path,
        "ok",
        if on { "You'll no longer be told about replies." } else { "You'll be told about every reply." },
    )
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct ModForm {
    action: String,
    forum: String,
}

async fn topic_moderate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Form(f): Form<ModForm>,
) -> Response {
    let path = format!("{BASE}t/{slug}/");
    let (c, me) = match actor(&state, &headers, &path).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    if !c.is_mod() {
        return back_to(&path, "error", "Only moderators can do that.");
    }
    let Some(t) = repo::topic_by_slug(&state.db, &slug).await else {
        return back_to(BASE, "error", "That topic is no longer here.");
    };
    let r = match f.action.as_str() {
        "pin" => {
            repo::set_topic_flags(&state.db, &t.id, 1, t.locked != 0).await.map(|_| "Pinned to the top of its forum.")
        }
        "announce" => repo::set_topic_flags(&state.db, &t.id, 2, t.locked != 0)
            .await
            .map(|_| "Now an announcement on every forum."),
        "unpin" => repo::set_topic_flags(&state.db, &t.id, 0, t.locked != 0).await.map(|_| "Unpinned."),
        "close" => repo::set_topic_flags(&state.db, &t.id, t.sticky, true).await.map(|_| "Closed to new replies."),
        "open" => repo::set_topic_flags(&state.db, &t.id, t.sticky, false).await.map(|_| "Reopened."),
        "hide" => repo::set_topic_status(&state.db, &t.id, "hidden").await.map(|_| "Hidden."),
        "publish" => match t.first_post_id.as_ref() {
            Some(p) => match repo::find_post(&state.db, p).await {
                Some(post) => vuuut_api::forums::approve(&state, &post)
                    .await
                    .map(|_| "Published.")
                    .map_err(|_| vuuut_core::VuuutError::BadRequest(String::new())),
                None => Ok("Published."),
            },
            None => Ok("Published."),
        },
        "move" => match c.tree.iter().find(|x| x.id == f.forum && !x.is_category()) {
            Some(dest) => {
                let r = repo::move_topic(&state.db, &t.id, &dest.id).await;
                if r.is_ok() {
                    repo::notify(&state.db, &t.member_id, Some(&me.member_id), "moved", Some(&t.id), None).await;
                }
                r.map(|_| "Moved.")
            }
            None => return back_to(&path, "error", "Choose a forum to move it to."),
        },
        "delete" => {
            return match repo::delete_topic(&state.db, &t.id).await {
                Ok(()) => back_to(
                    &c.forum(&t.forum_id).map(|x| format!("/forums/f/{}/", x.slug)).unwrap_or_else(|| BASE.into()),
                    "ok",
                    "Topic deleted.",
                ),
                Err(_) => back_to(&path, "error", "That did not work."),
            };
        }
        _ => return back_to(&path, "error", "Unknown action."),
    };
    match r {
        Ok(m) => back_to(&path, "ok", m),
        Err(_) => back_to(&path, "error", "That did not work."),
    }
}

// ---------------------------------------------------------------------------
// one post
// ---------------------------------------------------------------------------

/// A post `c` may see, with its topic and forum.
async fn visible_post(state: &AppState, c: &Ctx, id: &str) -> Option<(repo::Post, repo::Topic, repo::Forum)> {
    if !vuuut_core::ids::is_objectid(id) {
        return None;
    }
    let p = repo::find_post(&state.db, id).await?;
    let (t, f) = visible_topic(c, repo::find_topic(&state.db, &p.topic_id).await)?;
    match p.status.as_str() {
        "published" => Some((p, t, f)),
        _ if c.is_mod() => Some((p, t, f)),
        "pending" if c.me_id() == Some(p.member_id.as_str()) => Some((p, t, f)),
        _ => None,
    }
}

async fn post_permalink(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}p/{id}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some((p, t, _)) = visible_post(&state, &c, &id).await else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    let pos = repo::position_in_topic(&state.db, &t.id, p.number, c.me_id(), c.is_mod()).await;
    let pg = rules::page_of(pos, c.s.per_page);
    let flash = c
        .flash
        .as_ref()
        .map(|(e, m)| format!("{}={}", if *e { "error" } else { "ok" }, vuuut_core::social_media::encode(m)));
    let mut qs: Vec<String> = Vec::new();
    if pg > 1 {
        qs.push(format!("page={pg}"));
    }
    if let Some(f) = flash {
        qs.push(f);
    }
    Redirect::to(&format!(
        "{}{}#post-{}",
        topic_url(&t),
        if qs.is_empty() { String::new() } else { format!("?{}", qs.join("&")) },
        p.number
    ))
    .into_response()
}

fn may_edit(c: &Ctx, p: &repo::Post, t: &repo::Topic) -> bool {
    c.is_mod()
        || (c.me.as_ref().is_some_and(|m| m.active() && m.member_id == p.member_id)
            && rules::within_edit_window(p.created(), Utc::now(), c.s.edit_window)
            && t.locked == 0)
}

async fn edit_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}p/{id}/edit/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some((p, t, f)) = visible_post(&state, &c, &id).await else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    if !may_edit(&c, &p, &t) {
        return back_to(&format!("/forums/p/{id}/"), "error", "You can't edit that post any more.");
    }
    let head = if p.number == 1 {
        format!(
            r#"<div class="vq-grid2"><label class="vq-field"><span>Title</span><input name="title" value="{}" required minlength="{}" maxlength="{}"></label><label class="vq-field"><span>Tags</span><input name="tags" value="{}" maxlength="200"></label></div>"#,
            esc(&t.title),
            rules::MIN_TITLE,
            rules::MAX_TITLE,
            esc(&t.tags().join(", ")),
        )
    } else {
        String::new()
    };
    let main = format!(
        r#"{crumbs}<header class="vq-hero"><h1>Edit post #{n}</h1><p class="vq-lede">in <a href="{tu}">{tt}</a></p></header><div class="vq-card">{composer}</div>"#,
        crumbs = crumbs(&c, Some(&f), Some(&t.title)),
        n = p.number,
        tu = topic_url(&t),
        tt = esc(&t.title),
        composer = composer(&c, &link(&path), &head, &p.body, "", "Save changes"),
    );
    page(&state, &headers, &path, "Edit post", "", shell(&c, "", &main, "")).await
}

async fn edit_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}p/{id}/edit/");
    let (c, _) = match active_actor(&state, &headers, &path).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((p, t, _)) = visible_post(&state, &c, &id).await else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    if !may_edit(&c, &p, &t) {
        return back_to(&format!("/forums/p/{id}/"), "error", "You can't edit that post any more.");
    }
    let body = match rules::clean_body(form.get("body").map(String::as_str).unwrap_or(""), &c.s.blocked_words) {
        Ok(b) => b,
        Err(m) => return back_to(&path, "error", &m),
    };
    if p.number == 1 {
        let title = match rules::clean_title(form.get("title").map(String::as_str).unwrap_or(""), &c.s.blocked_words) {
            Ok(t) => t,
            Err(m) => return back_to(&path, "error", &m),
        };
        let _ = repo::edit_topic(
            &state.db,
            &t.id,
            &title,
            &rules::parse_tags(form.get("tags").map(String::as_str).unwrap_or("")),
        )
        .await;
    }
    if body != p.body {
        if repo::edit_post(&state.db, &p.id, &body).await.is_err() {
            return back_to(&path, "error", "Your changes could not be saved.");
        }
    }
    back_to(&format!("/forums/p/{id}/"), "ok", "Saved.")
}

async fn post_like(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let back = format!("{BASE}p/{id}/");
    let (c, me) = match active_actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((p, t, _)) = visible_post(&state, &c, &id).await.filter(|(p, _, _)| p.status == "published") else {
        return if wants_json(&headers) {
            (StatusCode::NOT_FOUND, Json(json!({"error": "Not found"}))).into_response()
        } else {
            back_to(BASE, "error", "That post is no longer here.")
        };
    };
    if p.member_id == me.member_id {
        return if wants_json(&headers) {
            (StatusCode::BAD_REQUEST, Json(json!({"error": "That's your own post."}))).into_response()
        } else {
            back_to(&back, "error", "That's your own post.")
        };
    }
    let on = match repo::toggle_like(&state.db, &p.id, &me.member_id).await {
        Ok(on) => on,
        Err(_) => return back_to(&back, "error", "That did not work."),
    };
    if on {
        repo::notify(&state.db, &p.member_id, Some(&me.member_id), "like", Some(&t.id), Some(&p.id)).await;
    }
    if wants_json(&headers) {
        let n = repo::find_post(&state.db, &p.id).await.map(|x| x.like_count).unwrap_or(0);
        return Json(json!({ "liked": on, "count": n })).into_response();
    }
    Redirect::to(&post_url(&p.id)).into_response()
}

async fn post_bookmark(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let back = format!("{BASE}p/{id}/");
    let (c, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((p, _, _)) = visible_post(&state, &c, &id).await else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    let on = repo::toggle_bookmark(&state.db, &me.member_id, &p.id).await.unwrap_or(false);
    if wants_json(&headers) {
        return Json(json!({ "bookmarked": on })).into_response();
    }
    back_to(&back, "ok", if on { "Bookmarked." } else { "Bookmark removed." })
}

async fn post_solve(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let back = format!("{BASE}p/{id}/");
    let (c, me) = match active_actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((p, t, f)) = visible_post(&state, &c, &id).await else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    if !f.qa() || p.number == 1 || !(c.is_mod() || t.member_id == me.member_id) {
        return back_to(&back, "error", "Only the person who asked can accept an answer.");
    }
    let undo = t.solved_post_id.as_deref() == Some(p.id.as_str());
    if repo::set_solved(&state.db, &t.id, if undo { None } else { Some(&p.id) }).await.is_err() {
        return back_to(&back, "error", "That did not work.");
    }
    if !undo {
        repo::notify(&state.db, &p.member_id, Some(&me.member_id), "solved", Some(&t.id), Some(&p.id)).await;
    }
    back_to(&back, "ok", if undo { "No longer the accepted answer." } else { "Marked as the accepted answer. Thanks!" })
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct ReasonForm {
    reason: String,
}

async fn post_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<ReasonForm>,
) -> Response {
    let back = format!("{BASE}p/{id}/");
    let (c, me) = match active_actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((p, t, _)) = visible_post(&state, &c, &id).await else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    let reason = vuuut_core::directory::clean(&f.reason, 500);
    if let Ok(true) = repo::report(&state.db, &me.member_id, &p.id, &reason).await {
        vuuut_api::forums::email_report(&state, &me, &t.title, &reason);
    }
    back_to(&back, "ok", "Thanks for letting us know. A moderator will take a look.")
}

async fn post_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let back = format!("{BASE}p/{id}/");
    let (c, me) = match active_actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((p, t, f)) = visible_post(&state, &c, &id).await else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    let mine = p.member_id == me.member_id;
    let allowed = c.is_mod()
        || (mine
            && rules::within_edit_window(p.created(), Utc::now(), c.s.edit_window)
            && (p.number > 1 || t.reply_count == 0));
    if !allowed {
        return back_to(&back, "error", "You can't delete that.");
    }
    if repo::delete_post(&state.db, &p.id).await.is_err() {
        return back_to(&back, "error", "That did not work.");
    }
    if p.number == 1 {
        back_to(&format!("/forums/f/{}/", f.slug), "ok", "Topic deleted.")
    } else {
        back_to(&format!("/forums/t/{}/", t.slug), "ok", "Post deleted.")
    }
}

async fn post_approve(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let back = format!("{BASE}p/{id}/");
    let (c, _) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    if !c.is_mod() {
        return back_to(&back, "error", "Only moderators can do that.");
    }
    let Some((p, _, _)) = visible_post(&state, &c, &id).await else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    let _ = vuuut_api::forums::approve(&state, &p).await;
    let _ = repo::close_reports(&state.db, &p.id, "dismissed", "Approved by a moderator").await;
    back_to(&back, "ok", "Published.")
}

async fn post_hide(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let back = format!("{BASE}p/{id}/");
    let (c, _) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    if !c.is_mod() {
        return back_to(&back, "error", "Only moderators can do that.");
    }
    let Some((p, _, _)) = visible_post(&state, &c, &id).await else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    let _ = repo::set_post_status(&state.db, &p.id, "hidden").await;
    let _ = repo::close_reports(&state.db, &p.id, "resolved", "Post hidden").await;
    back_to(&back, "ok", "Hidden from everyone but moderators.")
}

// ---------------------------------------------------------------------------
// uploads, previews, reading
// ---------------------------------------------------------------------------

/// Store an uploaded picture. Images only, and never SVG; the type is
/// checked from the bytes, not from what the browser claimed.
async fn store_image(state: &AppState, name: Option<&str>, bytes: &[u8]) -> Result<String, String> {
    let ct = match bytes {
        [0xFF, 0xD8, 0xFF, ..] => "image/jpeg",
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [b'G', b'I', b'F', b'8', ..] => "image/gif",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        _ => return Err("Pictures must be JPEG, PNG, WebP or GIF.".into()),
    };
    match vuuut_api::images::store(state, vuuut_core::media::Kind::Image, name, ct, bytes).await {
        Ok(stored) => Ok(stored.url),
        Err(e) => Err(e.message),
    }
}

async fn upload(State(state): State<AppState>, headers: HeaderMap, mut multipart: Multipart) -> Response {
    let fail = |code: StatusCode, m: &str| (code, Json(json!({ "error": m }))).into_response();
    let (_, me) = match active_actor(&state, &headers, BASE).await {
        Ok(x) => x,
        Err(_) => return fail(StatusCode::FORBIDDEN, "Sign in first."),
    };
    if rate_limited(&state, "upload", &me.member_id).await {
        return fail(StatusCode::TOO_MANY_REQUESTS, "You're uploading very quickly — please wait a few minutes.");
    }
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() != Some("image") {
            continue;
        }
        let name = field.file_name().map(str::to_string);
        let Ok(bytes) = field.bytes().await else {
            return fail(StatusCode::BAD_REQUEST, "That upload did not arrive whole.");
        };
        if bytes.len() > MAX_UPLOAD {
            return fail(StatusCode::PAYLOAD_TOO_LARGE, "Pictures can be up to 8 MB.");
        }
        return match store_image(&state, name.as_deref(), &bytes).await {
            Ok(url) => Json(json!({ "url": url })).into_response(),
            Err(m) => fail(StatusCode::BAD_REQUEST, &m),
        };
    }
    fail(StatusCode::BAD_REQUEST, "Choose a picture.")
}

async fn preview(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<ReplyForm>) -> Response {
    if actor(&state, &headers, BASE).await.is_err() {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "Sign in first."}))).into_response();
    }
    let text: String = f.body.chars().take(rules::MAX_POST).collect();
    let names = rules::mentions(&text);
    let known = repo::existing_usernames(&state.db, &names).await;
    Json(json!({ "html": rules::render_markdown(&text, |u| known.contains(u), user_url) })).into_response()
}

async fn read_all(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (c, me) = match actor(&state, &headers, BASE).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    repo::mark_all_read(&state.db, &me.member_id, &c.readable).await;
    let to =
        referer_path(&headers).filter(|p| p.contains("/latest/") || p.ends_with('/')).unwrap_or_else(|| link(BASE));
    let j = if to.contains('?') { '&' } else { '?' };
    Redirect::to(&format!(
        "{}{j}ok={}",
        to.split('#').next().unwrap_or(""),
        vuuut_core::social_media::encode("Everything is marked as read.")
    ))
    .into_response()
}

// ---------------------------------------------------------------------------
// people
// ---------------------------------------------------------------------------

async fn members_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}u/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let sort = match q.get("sort").map(String::as_str) {
        Some(s @ ("likes" | "new" | "name" | "seen")) => s,
        _ => "posts",
    };
    let page_n = page_param(&q);
    let (list, total) = repo::profiles(
        &state.db,
        &repo::Browse {
            search: Some(&search),
            order: sort,
            status: Some("active"),
            role: None,
            limit: 30,
            offset: (page_n - 1) * 30,
        },
    )
    .await;
    let rows: String = list.iter().map(|p| format!(
        r#"<a class="vq-card vq-person" href="{u}">{av}<span class="vq-person-name"><b>{n}</b><small>@{h}</small></span><span class="vq-rank">{rank}</span>
<span class="vq-person-stats"><span><b>{pc}</b> posts</span><span><b>{lc}</b> likes</span>{sol}</span><small class="vq-muted">Joined {joined}</small></a>"#,
        u = user_url(&p.username),
        av = avatar(Some(p), "lg"),
        n = esc(&p.display_name),
        h = esc(&p.username),
        rank = if p.moderator() { "Moderator" } else { rules::rank(p.post_count) },
        pc = rules::compact(p.post_count),
        lc = rules::compact(p.likes_received),
        sol = if p.solutions > 0 { format!("<span><b>{}</b> solutions</span>", rules::compact(p.solutions)) } else { String::new() },
        joined = esc(&repo::parse_time(&p.created_at).map(|d| d.format("%b %Y").to_string()).unwrap_or_default()),
    )).collect();
    let sort_tab = |k: &str, l: &str| {
        format!(
            r#"<a class="vq-tab{on}" href="{}?sort={k}&amp;q={q}">{l}</a>"#,
            link(&path),
            on = if k == sort { " on" } else { "" },
            q = vuuut_core::social_media::encode(&search)
        )
    };
    let main = format!(
        r#"<header class="vq-hero"><h1>Members</h1><p class="vq-lede">{n}</p></header>
<form class="vq-search" method="get" action="{a}"><input type="hidden" name="sort" value="{sort}"><input type="search" name="q" value="{qv}" placeholder="Search by name or @username"><button class="vq-btn" type="submit">Search</button></form>
<nav class="vq-tabs">{s1}{s2}{s3}{s4}{s5}</nav><div class="vq-people">{rows}</div>{empty}{pager}"#,
        n = esc(&plural(total, "member", "members")),
        a = link(&path),
        qv = esc(&search),
        s1 = sort_tab("posts", "Most posts"),
        s2 = sort_tab("likes", "Most liked"),
        s3 = sort_tab("seen", "Recently seen"),
        s4 = sort_tab("new", "Newest"),
        s5 = sort_tab("name", "A–Z"),
        empty = if rows.is_empty() { r#"<div class="vq-card vq-empty"><b>Nobody matches.</b></div>"# } else { "" },
        pager = pager(
            &format!("{}?sort={sort}&amp;q={}", link(&path), vuuut_core::social_media::encode(&search)),
            page_n,
            rules::pages(total, 30)
        ),
    );
    page(&state, &headers, &path, "Members", "", shell(&c, "members", &main, "")).await
}

async fn profile_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let username = rules::normalize_username(&username);
    let path = format!("{BASE}u/{username}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(p) = repo::profile_by_username(&state.db, &username).await else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    let mine = c.me_id() == Some(p.member_id.as_str());
    let tab = match q.get("tab").map(String::as_str) {
        Some("replies") => "replies",
        Some("bookmarks") if mine => "bookmarks",
        _ => "topics",
    };
    let body = match tab {
        "replies" | "bookmarks" => {
            let posts = if tab == "replies" {
                repo::member_posts(&state.db, &p.member_id, &c.readable, 30).await
            } else {
                repo::bookmarks(&state.db, &p.member_id, 50).await
            };
            let tids: Vec<String> = posts.iter().map(|x| x.topic_id.clone()).collect();
            let topics = repo::topics_by_ids(&state.db, &tids).await;
            let rows: String = posts.iter().filter_map(|x| {
                let t = topics.get(&x.topic_id)?;
                if !c.forum(&t.forum_id).is_some_and(|f| c.readable(f)) {
                    return None;
                }
                Some(format!(
                    r#"<a class="vq-card vq-result" href="{u}"><span class="vq-result-title">{title} <small class="vq-muted">#{n}</small></span><span class="vq-result-meta">{w}</span><span class="vq-result-text">{ex}</span></a>"#,
                    u = post_url(&x.id), title = esc(&t.title), n = x.number, w = esc(&ago(x.created(), Utc::now())), ex = esc(&rules::excerpt(&x.body, 220)),
                ))
            }).collect();
            if rows.is_empty() {
                format!(
                    r#"<div class="vq-card vq-empty"><b>{}</b></div>"#,
                    if tab == "replies" {
                        "No posts yet."
                    } else {
                        "No bookmarks yet. Tap ☆ on any post to keep it here."
                    }
                )
            } else {
                format!(r#"<div class="vq-results">{rows}</div>"#)
            }
        }
        _ => {
            let (topics, _) = repo::topics(
                &state.db,
                &repo::TopicQuery {
                    forum_ids: Some(&c.readable),
                    author: Some(&p.member_id),
                    order: "new",
                    limit: 30,
                    ..Default::default()
                },
            )
            .await;
            let list = topic_rows(&state, &c, &topics, true).await;
            if list.is_empty() {
                r#"<div class="vq-card vq-empty"><b>No topics yet.</b></div>"#.to_string()
            } else {
                list
            }
        }
    };
    let t = |k: &str, l: &str| {
        format!(
            r#"<a class="vq-tab{on}" href="{}?tab={k}">{l}</a>"#,
            link(&path),
            on = if k == tab { " on" } else { "" }
        )
    };
    let main = format!(
        r#"<section class="vq-card vq-profile"><div class="vq-profile-cover tint-{tint}"></div><div class="vq-profile-head">{av}<div class="vq-profile-who"><h1>{n}</h1><p>@{h} · {rank}{title}{susp}</p></div>{edit}</div>
<dl class="vq-stats vq-stats-wide"><div><dt>Topics</dt><dd>{tc}</dd></div><div><dt>Posts</dt><dd>{pc}</dd></div><div><dt>Likes received</dt><dd>{lc}</dd></div><div><dt>Solutions</dt><dd>{sc}</dd></div><div><dt>Joined</dt><dd>{joined}</dd></div><div><dt>Last seen</dt><dd>{seen}</dd></div></dl>
{sig}</section><nav class="vq-tabs">{t1}{t2}{t3}</nav>{body}"#,
        tint = tint_of(&p.username),
        av = avatar(Some(&p), "xl"),
        n = esc(&p.display_name),
        h = esc(&p.username),
        rank = if p.moderator() { "Moderator" } else { rules::rank(p.post_count) },
        title = if p.title.is_empty() { String::new() } else { format!(" · {}", esc(&p.title)) },
        susp = if p.active() { "" } else { r#" · <span class="vq-pill vq-pill-bad">Suspended</span>"# },
        edit = if mine {
            format!(
                r#"<a class="vq-btn vq-btn-ghost vq-btn-sm" href="{}">Preferences</a>"#,
                link("/forums/preferences/")
            )
        } else {
            String::new()
        },
        tc = rules::compact(p.topic_count),
        pc = rules::compact(p.post_count),
        lc = rules::compact(p.likes_received),
        sc = rules::compact(p.solutions),
        joined = esc(&repo::parse_time(&p.created_at).map(|d| d.format("%-d %b %Y").to_string()).unwrap_or_default()),
        seen = esc(&p
            .last_seen_at
            .as_deref()
            .and_then(repo::parse_time)
            .map(|d| ago(d, Utc::now()))
            .unwrap_or_else(|| "—".into())),
        sig = if c.s.signatures && !p.signature.is_empty() {
            format!(
                r#"<div class="vq-signature">{}</div>"#,
                rules::render_markdown(&p.signature, |_| false, |u| u.into())
            )
        } else {
            String::new()
        },
        t1 = t("topics", "Topics"),
        t2 = t("replies", "Posts"),
        t3 = if mine { t("bookmarks", "Bookmarks") } else { String::new() },
    );
    let name = p.display_name.clone();
    page(&state, &headers, &path, &name, "", shell(&c, "", &main, "")).await
}

async fn preferences_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}preferences/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(member) = c.member.as_ref() else {
        let main = format!(
            r#"<header class="vq-hero"><h1>Preferences</h1></header>{}"#,
            sign_in_prompt(&c, "set up your forum profile")
        );
        return page(&state, &headers, &path, "Preferences", "", shell(&c, "", &main, "")).await;
    };
    let p = match c.me.clone() {
        Some(p) => p,
        None => match repo::ensure_profile(&state.db, &member.id, member.name.as_deref().unwrap_or(""), &member.email)
            .await
        {
            Ok(p) => p,
            Err(_) => return back_to(BASE, "error", "Something went wrong."),
        },
    };
    let main = format!(
        r#"<header class="vq-hero"><h1>Preferences</h1><p class="vq-lede">How you appear in {t}.</p></header>
<form class="vq-card vq-form" method="post" action="{a}" enctype="multipart/form-data">
<div class="vq-avatar-edit"><span data-avatar-preview>{av}</span><label class="vq-btn vq-btn-ghost vq-btn-sm vq-upload-btn">Change picture<input type="file" name="avatar_file" accept="image/jpeg,image/png,image/webp,image/gif" data-preview-into="[data-avatar-preview]"></label>
{remove}</div>
<div class="vq-grid2"><label class="vq-field"><span>Display name</span><input name="display_name" value="{n}" required maxlength="120"></label>
<label class="vq-field"><span>Username</span><span class="vq-handle"><b>@</b><input name="username" value="{u}" required maxlength="30" pattern="[A-Za-z][A-Za-z0-9_]{{2,29}}" autocomplete="off"></span></label></div>
{sig}
<label class="vq-check"><input type="checkbox" name="email_replies" value="1"{er}> Email me when someone replies to me or posts in something I'm watching</label>
<button class="vq-btn" type="submit">Save preferences</button></form>"#,
        t = esc(&c.s.title),
        a = link(&path),
        av = avatar(Some(&p), "xl"),
        remove = if p.avatar.is_empty() {
            String::new()
        } else {
            r#"<label class="vq-check"><input type="checkbox" name="remove_avatar" value="1"> Remove picture</label>"#
                .to_string()
        },
        n = esc(&p.display_name),
        u = esc(&p.username),
        sig = if c.s.signatures {
            format!(
                r#"<label class="vq-field"><span>Signature <small class="vq-muted">(shown under your posts; Markdown, up to {} characters)</small></span><textarea name="signature" rows="2" maxlength="{}">{}</textarea></label>"#,
                rules::MAX_SIGNATURE,
                rules::MAX_SIGNATURE,
                esc(&p.signature)
            )
        } else {
            String::new()
        },
        er = if p.email_replies != 0 { " checked" } else { "" },
    );
    page(&state, &headers, &path, "Preferences", "", shell(&c, "", &main, "")).await
}

async fn preferences_save(State(state): State<AppState>, headers: HeaderMap, mut multipart: Multipart) -> Response {
    let path = format!("{BASE}preferences/");
    let (c, me) = match actor(&state, &headers, &path).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let mut fields: HashMap<String, String> = HashMap::new();
    let mut avatar_file: Option<(Option<String>, Vec<u8>)> = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "avatar_file" {
            let file_name = field.file_name().map(str::to_string);
            match field.bytes().await {
                Ok(b) if b.len() > MAX_UPLOAD => return back_to(&path, "error", "Pictures can be up to 8 MB."),
                Ok(b) if !b.is_empty() => avatar_file = Some((file_name, b.to_vec())),
                Ok(_) => {}
                Err(_) => return back_to(&path, "error", "That upload did not arrive whole."),
            }
        } else if !name.is_empty() {
            fields.insert(name, field.text().await.unwrap_or_default());
        }
    }
    let get = |k: &str| fields.get(k).map(String::as_str).unwrap_or("");
    let username = rules::normalize_username(get("username"));
    if let Some(m) = rules::username_problem(&username) {
        return back_to(&path, "error", m);
    }
    if repo::username_taken(&state.db, &username, &me.member_id).await {
        return back_to(&path, "error", &format!("@{username} is taken. Please choose another."));
    }
    let display = vuuut_core::directory::clean(get("display_name"), 120);
    if display.chars().count() < 2 {
        return back_to(&path, "error", "Add the name people will see.");
    }
    let signature = vuuut_core::directory::clean_text(get("signature"), rules::MAX_SIGNATURE);
    if vuuut_core::community::contains_blocked(&signature, &c.s.blocked_words).is_some() {
        return back_to(&path, "error", "Your signature contains a word this board doesn't allow.");
    }
    let mut avatar_url = if get("remove_avatar") == "1" { String::new() } else { me.avatar.clone() };
    if let Some((name, bytes)) = avatar_file {
        match store_image(&state, name.as_deref(), &bytes).await {
            Ok(u) => avatar_url = u,
            Err(m) => return back_to(&path, "error", &m),
        }
    }
    let r = repo::update_profile(
        &state.db,
        &me.member_id,
        &repo::ProfileUpdate {
            username: &username,
            display_name: &display,
            avatar: &avatar_url,
            signature: if c.s.signatures { &signature } else { &me.signature },
            email_replies: get("email_replies") == "1",
        },
    )
    .await;
    match r {
        Ok(()) => back_to(&path, "ok", "Preferences saved."),
        Err(_) => back_to(&path, "error", "Your preferences could not be saved."),
    }
}

async fn notifications_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}notifications/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(me) = c.me.clone() else {
        let main = format!(
            r#"<header class="vq-hero"><h1>Notifications</h1></header>{}"#,
            if c.member.is_some() {
                r#"<div class="vq-card vq-empty"><b>Nothing yet.</b></div>"#.to_string()
            } else {
                sign_in_prompt(&c, "see your notifications")
            }
        );
        return page(&state, &headers, &path, "Notifications", "", shell(&c, "", &main, "")).await;
    };
    let list = repo::notifications(&state.db, &me.member_id, 60).await;
    let actors: Vec<String> = list.iter().filter_map(|n| n.actor_id.clone()).collect();
    let people = repo::profiles_by_ids(&state.db, &actors).await;
    let tids: Vec<String> = list.iter().filter_map(|n| n.topic_id.clone()).collect();
    let topics = repo::topics_by_ids(&state.db, &tids).await;
    let rows: String = list.iter().filter_map(|n| {
        let t = n.topic_id.as_ref().and_then(|t| topics.get(t))?;
        if !c.forum(&t.forum_id).is_some_and(|f| c.readable(f)) {
            return None;
        }
        let a = n.actor_id.as_ref().and_then(|x| people.get(x));
        Some(format!(
            r#"<a class="vq-note{unread}" href="{u}">{av}<span><b>{who}</b> {what} <b>{title}</b><small>{w}</small></span></a>"#,
            unread = if n.read_at.is_none() { " is-unread" } else { "" },
            u = n.post_id.as_deref().map(post_url).unwrap_or_else(|| topic_url(t)),
            av = avatar(a, "md"),
            who = esc(a.map(|a| a.display_name.as_str()).unwrap_or("Someone")),
            what = rules::notification_text(&n.kind),
            title = esc(&t.title),
            w = when(&n.created_at),
        ))
    }).collect();
    repo::mark_notifications_read(&state.db, &me.member_id, None).await;
    let main = format!(
        r#"<header class="vq-hero"><h1>Notifications</h1></header><div class="vq-card vq-notes">{}</div>"#,
        if rows.is_empty() {
            r#"<div class="vq-empty"><b>Nothing yet.</b><p>Replies, mentions, likes and accepted answers show up here.</p></div>"#.to_string()
        } else {
            rows
        },
    );
    page(&state, &headers, &path, "Notifications", "", shell(&c, "", &main, "")).await
}

/// `forums` on every page while the forums are on, so a theme's header and
/// homepage can link to the board and show it is alive: its addresses, the
/// board's totals and who is around right now. The lists themselves come
/// from `{{#get "forum_topics"}}` and friends.
pub(crate) async fn site_forums(state: &AppState) -> Option<serde_json::Value> {
    let s = vuuut_api::forums::settings(state);
    if !s.enabled {
        return None;
    }
    let at = |p: &str| vuuut_core::url::base(&s.paths.public_path(p));
    let st = repo::stats(&state.db).await;
    let since = vuuut_core::dates::to_db_string(&(Utc::now() - Duration::minutes(15)));
    let online = repo::online(&state.db, &since, 12).await;
    let tint = |name: &str| {
        let n: u32 = name.bytes().map(u32::from).sum();
        rules::TINTS[(n as usize) % rules::TINTS.len()]
    };
    Some(json!({
        "title": s.title,
        "intro": s.intro,
        "url": at(BASE),
        "latest_url": at("/forums/latest/"),
        "top_url": at("/forums/latest/?view=top"),
        "unanswered_url": at("/forums/latest/?view=unanswered"),
        "new_url": at("/forums/new/"),
        "search_url": at("/forums/search/"),
        "members_url": at("/forums/u/"),
        "notifications_url": at("/forums/notifications/"),
        "rss_url": at("/forums/rss/"),
        "members_only": s.visibility == "members",
        "guidelines": s.guidelines,
        "style_url": link(&format!("/forums/assets/{}/forums.css", css_version())),
        "stats": {
            "forums": st.forums,
            "topics": st.topics,
            "posts": st.posts,
            "members": st.members,
            "topics_30d": st.topics_30d,
            "posts_30d": st.posts_30d,
            "topics_label": rules::compact(st.topics),
            "posts_label": rules::compact(st.posts),
            "members_label": rules::compact(st.members),
        },
        "online_count": online.len(),
        "online": online.iter().map(|p| json!({
            "name": p.display_name,
            "url": at(&format!("/forums/u/{}/", p.username)),
            "avatar": p.avatar,
            "initials": initials(&p.display_name),
            "tint": tint(&p.username),
        })).collect::<Vec<_>>(),
    }))
}
