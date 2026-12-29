//! The community: `/community/` (or wherever Settings moves it).
//!
//! A social network for the site's members, rendered inside the active
//! theme's layout with its own markup (`vc-`): a left rail (feed, members,
//! groups, messages, notifications, profile), the page, and a right column
//! (who to follow, trending tags, groups, guidelines).
//!
//! A theme can draw the frame around every community page with one template,
//! `community/page.hbs`: it gets which section is open (`active`), the
//! viewer (`me`, unread counts), the addresses (`community`), the profile or
//! group being shown (`profile`, `group`), and the page itself as ready-made
//! HTML (`parts.main`, `parts.side`) — posts, comments, forms and buttons
//! keep their checks here and their behaviour in `community.js`.
//!
//! * `/community/` — the activity feed (everything you may see, people you
//!   follow, your groups; `?tag=` and `?q=` filter it) with the composer.
//! * `/community/p/{id}/` — one post and its comments; `POST …/comment/`,
//!   `…/like/` (JSON for the script, a redirect without it), `…/delete/`,
//!   `…/report/`, `…/pin/` and `…/hide/` (group moderators).
//! * `/community/members/` and `/community/members/{handle}/` — the
//!   directory and a profile; follow, block, report, message.
//! * `/community/groups/`, `…/new/`, `/community/groups/{slug}/` — groups:
//!   join or ask to, leave, the group's feed, members, managing it.
//! * `/community/messages/` — private conversations.
//! * `/community/notifications/`, `/community/join/`, `/community/settings/`.
//!
//! Who may do what: reading follows the visibility setting (everyone, or
//! signed-in members only) and each group's privacy; every write needs a
//! signed-in member with an active community profile, comes from this site
//! (`same_origin`), and is rate-limited per member. Uploads are images only —
//! JPEG, PNG, WebP or GIF, never SVG — stored through `images::store`.
//! Everything a member wrote is plain text, turned into HTML only by
//! `vuuut_core::community::render_body`. These pages are personal and never
//! page-cached (`vuuut_core::caching::system`).

use crate::routes::render_virtual_page_as;
use axum::{
    extract::{Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Json, Router,
};
use chrono::Utc;
use serde_json::json;
use std::collections::{HashMap, HashSet};
use vuuut_api::members::Member;
use vuuut_api::AppState;
use vuuut_core::community::{self as rules, Settings};
use vuuut_db::repos::community as repo;

const BASE: &str = "/community/";
static CSS: &str = include_str!("../assets/community.css");
static JS: &str = include_str!("../assets/community.js");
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
        .route("/community/", get(feed_page).post(create_post).layer(limit))
        .route("/community", get(|| async { Redirect::permanent(&link(BASE)) }))
        .route(
            "/community/assets/{v}/community.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/community.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/community/assets/{v}/community.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/community.js"),
                )
                    .into_response()
            }),
        )
        .route("/community/join/", get(join_page).post(join_save).layer(limit))
        .route("/community/settings/", get(settings_page).post(settings_save).layer(limit))
        .route("/community/notifications/", get(notifications_page))
        .route("/community/p/{id}/", get(post_page))
        .route("/community/p/{id}/comment/", post(comment))
        .route("/community/p/{id}/like/", post(like))
        .route("/community/p/{id}/delete/", post(delete_post))
        .route("/community/p/{id}/report/", post(report_post))
        .route("/community/p/{id}/pin/", post(pin_post))
        .route("/community/p/{id}/hide/", post(hide_post))
        .route("/community/members/", get(members_page))
        .route("/community/members/{handle}/", get(profile_page))
        .route("/community/members/{handle}/follow/", post(follow))
        .route("/community/members/{handle}/block/", post(block))
        .route("/community/members/{handle}/report/", post(report_member))
        .route("/community/groups/", get(groups_page))
        .route("/community/groups/new/", get(group_new).post(group_create).layer(limit))
        .route("/community/groups/{slug}/", get(group_page))
        .route("/community/groups/{slug}/join/", post(group_join))
        .route("/community/groups/{slug}/leave/", post(group_leave))
        .route("/community/groups/{slug}/manage/", post(group_manage).layer(limit))
        .route("/community/groups/{slug}/invite/", post(group_invite))
        .route("/community/groups/{slug}/members/{member}/", post(group_member_action))
        .route("/community/messages/", get(messages_page))
        .route("/community/messages/new/", get(message_new).post(message_send))
        .route("/community/messages/{id}/", get(thread_page).post(thread_reply))
        .route("/community/messages/{id}/leave/", post(thread_leave))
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

/// Moves the community to the address chosen in Settings.
pub(crate) async fn addresses(
    State(state): State<AppState>,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let paths = rules::Paths::read(|k| state.settings.get_str(k));
    if paths.base != rules::INTERNAL_BASE {
        let path = req.uri().path().to_string();
        let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        if let Some(internal) = paths.internal_path(&path) {
            if let Ok(uri) = format!("{internal}{query}").parse::<axum::http::Uri>() {
                *req.uri_mut() = uri;
            }
        } else if (path == "/community" || path.starts_with(BASE)) && req.method() == axum::http::Method::GET {
            return Redirect::permanent(&format!("{}{query}", vuuut_core::url::base(&paths.public_path(&path))))
                .into_response();
        }
    }
    PATHS.scope(paths, next.run(req)).await
}

fn assets() -> String {
    format!(
        r#"<link rel="stylesheet" href="{}"><script src="{}" defer></script>"#,
        link(&format!("/community/assets/{}/community.css", css_version())),
        link(&format!("/community/assets/{}/community.js", js_version())),
    )
}

fn back_to(path: &str, kind: &str, msg: &str) -> Response {
    let j = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{}{j}{kind}={}", link(path), vuuut_core::social_media::encode(msg))).into_response()
}

fn wants_json(headers: &HeaderMap) -> bool {
    headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("application/json"))
}

fn member_url(handle: &str) -> String {
    link(&format!("/community/members/{handle}/"))
}

fn tag_url(tag: &str) -> String {
    format!("{}?tag={}", link(BASE), vuuut_core::social_media::encode(tag))
}

// ---------------------------------------------------------------------------
// who is looking
// ---------------------------------------------------------------------------

/// The request's settings and viewer.
struct Ctx {
    s: Settings,
    member: Option<Member>,
    me: Option<repo::Profile>,
    unread_notes: i64,
    unread_msgs: i64,
    flash: Option<(bool, String)>,
}

impl Ctx {
    fn me_id(&self) -> Option<&str> {
        self.me.as_ref().map(|p| p.member_id.as_str())
    }
}

async fn ctx(state: &AppState, headers: &HeaderMap, q: &HashMap<String, String>) -> Ctx {
    let s = vuuut_api::community::settings(state);
    let member = vuuut_api::members::current_member(state, headers).await;
    let me = match &member {
        Some(m) => repo::profile(&state.db, &m.id).await,
        None => None,
    };
    let (unread_notes, unread_msgs) = match &me {
        Some(p) => (
            repo::unread_notifications(&state.db, &p.member_id).await,
            repo::unread_threads(&state.db, &p.member_id).await,
        ),
        None => (0, 0),
    };
    let flash = q
        .get("ok")
        .map(|m| (false, m.chars().take(200).collect()))
        .or_else(|| q.get("error").map(|m| (true, m.chars().take(200).collect())));
    Ctx { s, member, me, unread_notes, unread_msgs, flash }
}

/// The gate every page passes: switched on, and readable by this visitor.
async fn open(state: &AppState, headers: &HeaderMap, q: &HashMap<String, String>, path: &str) -> Result<Ctx, Response> {
    let c = ctx(state, headers, q).await;
    if !c.s.enabled {
        return Err(crate::render::error_page(state, StatusCode::NOT_FOUND, &public(path), headers.clone()).await);
    }
    if c.s.visibility == "members" && c.member.is_none() {
        let body = format!(
            r##"{assets}<div class="vc vc-gate"><div class="vc-gate-card"><span class="vc-gate-ic">✦</span><h1>{title}</h1><p>{intro}</p><p>This community is for members.</p>
<div class="vc-row"><a class="vc-btn" href="#/portal/signin" data-portal="signin">Sign in</a><a class="vc-btn vc-btn-ghost" href="#/portal/signup" data-portal="signup">Become a member</a></div></div></div>"##,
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
            &[],
            serde_json::Map::new(),
            &["community"],
        )
        .await);
    }
    Ok(c)
}

/// For writes: a signed-in member with a profile, posting from this site.
async fn actor(state: &AppState, headers: &HeaderMap, back: &str) -> Result<(Ctx, repo::Profile), Response> {
    let c = ctx(state, headers, &HashMap::new()).await;
    if !c.s.enabled {
        return Err(StatusCode::NOT_FOUND.into_response());
    }
    if !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This did not come from the site.").into_response());
    }
    if c.member.is_none() {
        return Err(if wants_json(headers) {
            (StatusCode::UNAUTHORIZED, Json(json!({"error": "Sign in first."}))).into_response()
        } else {
            back_to(back, "error", "Sign in to take part.")
        });
    }
    let Some(me) = c.me.clone() else {
        return Err(if wants_json(headers) {
            (StatusCode::FORBIDDEN, Json(json!({"error": "Join the community first."}))).into_response()
        } else {
            Redirect::to(&link("/community/join/")).into_response()
        });
    };
    repo::touch_active(&state.db, &me.member_id).await;
    Ok((c, me))
}

const PER_MEMBER: vuuut_api::brute::Budget =
    vuuut_api::brute::Budget { free_retries: 30, min_wait: 60_000, max_wait: 900_000, lifetime: 900 };

async fn rate_limited(state: &AppState, what: &str, member: &str) -> bool {
    vuuut_api::brute::check(&state.db, &format!("community:{what}:{member}"), &PER_MEMBER).await.is_err()
}

// ---------------------------------------------------------------------------
// building blocks
// ---------------------------------------------------------------------------

fn tint_of(handle: &str) -> &'static str {
    let n: u32 = handle.bytes().map(u32::from).sum();
    rules::TINTS[(n as usize) % rules::TINTS.len()]
}

fn avatar(p: Option<&repo::Profile>, size: &str) -> String {
    match p {
        Some(p) if !p.avatar.is_empty() => {
            format!(r#"<img class="vc-av vc-av-{size}" src="{}" alt="" loading="lazy">"#, esc(&p.avatar))
        }
        Some(p) => format!(
            r#"<span class="vc-av vc-av-{size} vc-av-init tint-{}">{}</span>"#,
            tint_of(&p.handle),
            esc(&rules::initials(&p.display_name))
        ),
        None => format!(r#"<span class="vc-av vc-av-{size} vc-av-init">?</span>"#),
    }
}

fn name_link(p: Option<&repo::Profile>) -> String {
    match p {
        Some(p) => format!(r#"<a class="vc-name" href="{}">{}</a>"#, member_url(&p.handle), esc(&p.display_name)),
        None => r#"<span class="vc-name">Former member</span>"#.into(),
    }
}

fn badge(n: i64) -> String {
    if n > 0 {
        format!(r#"<span class="vc-badge">{}</span>"#, if n > 99 { "99+".into() } else { n.to_string() })
    } else {
        String::new()
    }
}

/// The page frame: left rail, the page, the right column.
fn shell(c: &Ctx, active: &str, main: &str, side: &str) -> String {
    let item = |key: &str, label: &str, href: String, icon: &str, extra: String| {
        format!(
            r#"<a class="vc-nav-item{on}" href="{href}"><span class="vc-nav-ic">{icon}</span><span>{label}</span>{extra}</a>"#,
            on = if key == active { " on" } else { "" },
            label = esc(label)
        )
    };
    let me = match &c.me {
        Some(p) => format!(
            r#"<a class="vc-me" href="{u}">{av}<span><b>{n}</b><small>@{h}</small></span></a>"#,
            u = member_url(&p.handle), av = avatar(Some(p), "md"), n = esc(&p.display_name), h = esc(&p.handle),
        ),
        None if c.member.is_some() => format!(r#"<a class="vc-btn vc-btn-wide" href="{}">Join the community</a>"#, link("/community/join/")),
        None => r##"<div class="vc-join-cta"><p>Join the conversation.</p><a class="vc-btn vc-btn-wide" href="#/portal/signup" data-portal="signup">Sign up</a><a class="vc-link" href="#/portal/signin" data-portal="signin">Sign in</a></div>"##.to_string(),
    };
    let mut nav = String::new();
    nav.push_str(&item("feed", "Feed", link(BASE), "⌂", String::new()));
    nav.push_str(&item("members", "Members", link("/community/members/"), "☺", String::new()));
    nav.push_str(&item("groups", "Groups", link("/community/groups/"), "◎", String::new()));
    if c.me.is_some() {
        if c.s.messaging {
            nav.push_str(&item("messages", "Messages", link("/community/messages/"), "✉", badge(c.unread_msgs)));
        }
        nav.push_str(&item(
            "notifications",
            "Notifications",
            link("/community/notifications/"),
            "♪",
            badge(c.unread_notes),
        ));
        nav.push_str(&item("settings", "Edit profile", link("/community/settings/"), "⚙", String::new()));
    }
    let flash = c
        .flash
        .as_ref()
        .map(|(e, m)| format!(r#"<p class="{}" role="status">{}</p>"#, if *e { "vc-error" } else { "vc-ok" }, esc(m)))
        .unwrap_or_default();
    format!(
        r#"{assets}<div class="vc"><aside class="vc-rail"><a class="vc-brand" href="{home}">{title}</a>{me}<nav class="vc-nav">{nav}</nav></aside>
<main class="vc-main">{flash}{main}</main><aside class="vc-side">{side}</aside></div>"#,
        assets = assets(),
        home = link(BASE),
        title = esc(&c.s.title),
    )
}

async fn page(state: &AppState, headers: &HeaderMap, path: &str, title: &str, html: String) -> Response {
    let mut r = render_virtual_page_as(
        state,
        headers,
        &public(path),
        title,
        "",
        html,
        None,
        false,
        &[],
        serde_json::Map::new(),
        &["community"],
    )
    .await;
    // Personal pages: never stored by a browser or a proxy.
    r.headers_mut().insert(header::CACHE_CONTROL, header::HeaderValue::from_static("private, no-store"));
    r
}

/// A community page: the theme's `community/page.hbs` around `main` and
/// `side` when it has one, otherwise the built-in frame (`shell`).
#[allow(clippy::too_many_arguments)]
async fn framed(
    state: &AppState,
    headers: &HeaderMap,
    path: &str,
    title: &str,
    c: &Ctx,
    active: &str,
    main: &str,
    side: &str,
    extra: serde_json::Map<String, serde_json::Value>,
) -> Response {
    let theme = state.theme.read().await.clone();
    if !theme.has_template("community/page") {
        return page(state, headers, path, title, shell(c, active, main, side)).await;
    }
    let groups_url = link("/community/groups/");
    let mut data = extra;
    data.insert("active".into(), json!(active));
    data.insert("heading".into(), json!(title));
    data.insert("community".into(), json!({
        "title": c.s.title, "intro": c.s.intro, "url": link(BASE),
        "members_url": link("/community/members/"), "groups_url": groups_url,
        "new_group_url": if c.me.is_some() && can_create_group(c) { json!(link("/community/groups/new/")) } else { serde_json::Value::Null },
        "messages_url": if c.me.is_some() && c.s.messaging { json!(link("/community/messages/")) } else { serde_json::Value::Null },
        "notifications_url": if c.me.is_some() { json!(link("/community/notifications/")) } else { serde_json::Value::Null },
        "settings_url": if c.me.is_some() { json!(link("/community/settings/")) } else { serde_json::Value::Null },
        "join_url": link("/community/join/"),
        "guidelines_html": if c.s.guidelines.is_empty() { serde_json::Value::Null } else { json!(vuuut_core::directory::paragraphs(&c.s.guidelines)) },
        // The community's script and base styles; the theme's styles go on top.
        "assets": assets(),
    }));
    data.insert(
        "me".into(),
        match &c.me {
            Some(p) => {
                let mut v = repo::profile_json(&c.s, p);
                v["unread_notifications"] = json!(c.unread_notes);
                v["unread_messages"] = json!(c.unread_msgs);
                v
            }
            None => serde_json::Value::Null,
        },
    );
    data.insert("signed_in".into(), json!(c.member.is_some()));
    data.insert("needs_profile".into(), json!(c.member.is_some() && c.me.is_none()));
    data.insert(
        "flash".into(),
        c.flash.as_ref().map(|(e, m)| json!({ "error": e, "message": m })).unwrap_or(serde_json::Value::Null),
    );
    data.insert("parts".into(), json!({ "main": main, "side": side }));
    let mut r = render_virtual_page_as(
        state,
        headers,
        &public(path),
        title,
        &c.s.intro,
        String::new(),
        None,
        false,
        &["community/page".to_string()],
        data,
        &["community"],
    )
    .await;
    r.headers_mut().insert(header::CACHE_CONTROL, header::HeaderValue::from_static("private, no-store"));
    r
}

/// The right column: who to follow, trending tags, your groups, guidelines.
async fn side(state: &AppState, c: &Ctx) -> String {
    let mut out = String::new();
    if let Some(me) = &c.me {
        let following = repo::following_ids(&state.db, &me.member_id).await;
        let hidden = repo::hidden_from(&state.db, &me.member_id).await;
        let (pop, _) = repo::profiles(
            &state.db,
            &repo::Browse { order: "popular", status: Some("active"), limit: 12, ..Default::default() },
        )
        .await;
        let suggest: Vec<&repo::Profile> = pop
            .iter()
            .filter(|p| {
                p.member_id != me.member_id && !following.contains(&p.member_id) && !hidden.contains(&p.member_id)
            })
            .take(4)
            .collect();
        if !suggest.is_empty() {
            out.push_str(&format!(
                r#"<section class="vc-card vc-side-card"><h3>Who to follow</h3>{}</section>"#,
                suggest.iter().map(|p| format!(
                    r#"<div class="vc-person-row">{av}<a class="vc-person-meta" href="{u}"><b>{n}</b><small>@{h}</small></a><form method="post" action="{f}"><button class="vc-btn vc-btn-sm" type="submit">Follow</button></form></div>"#,
                    av = avatar(Some(p), "sm"), u = member_url(&p.handle), n = esc(&p.display_name), h = esc(&p.handle), f = link(&format!("/community/members/{}/follow/", p.handle)),
                )).collect::<String>()
            ));
        }
        let mine = repo::groups(&state.db, None, false, Some(&me.member_id)).await;
        if !mine.is_empty() {
            out.push_str(&format!(
                r#"<section class="vc-card vc-side-card"><h3>Your groups</h3>{}</section>"#,
                mine.iter()
                    .take(6)
                    .map(|g| format!(
                        r#"<a class="vc-group-row" href="{}">{}<span>{}</span></a>"#,
                        link(&format!("/community/groups/{}/", g.slug)),
                        group_avatar(g, "sm"),
                        esc(&g.name)
                    ))
                    .collect::<String>()
            ));
        }
    }
    let tags = repo::trending_tags(&state.db, 14, 8).await;
    if !tags.is_empty() {
        out.push_str(&format!(
            r#"<section class="vc-card vc-side-card"><h3>Trending</h3><div class="vc-tags">{}</div></section>"#,
            tags.iter()
                .map(|(t, n)| format!(r#"<a href="{}">#{}<small>{n}</small></a>"#, esc(&tag_url(t)), esc(t)))
                .collect::<String>()
        ));
    }
    if !c.s.guidelines.is_empty() {
        out.push_str(&format!(r#"<section class="vc-card vc-side-card"><h3>Community guidelines</h3><div class="vc-prose-sm">{}</div></section>"#, vuuut_core::directory::paragraphs(&c.s.guidelines)));
    }
    out
}

fn group_avatar(g: &repo::Group, size: &str) -> String {
    if g.avatar.is_empty() {
        format!(
            r#"<span class="vc-av vc-av-{size} vc-av-sq vc-av-init tint-{}">{}</span>"#,
            esc(&g.tint),
            esc(&rules::initials(&g.name))
        )
    } else {
        format!(r#"<img class="vc-av vc-av-{size} vc-av-sq" src="{}" alt="" loading="lazy">"#, esc(&g.avatar))
    }
}

/// The composer. `group` posts into that group.
fn composer(c: &Ctx, group: Option<&repo::Group>, placeholder: &str) -> String {
    let Some(me) = &c.me else {
        return match &c.member {
            Some(_) => format!(r#"<div class="vc-card vc-prompt"><p>Set up your profile to start posting.</p><a class="vc-btn" href="{}">Join the community</a></div>"#, link("/community/join/")),
            None => r##"<div class="vc-card vc-prompt"><p>Sign in to post, comment and follow people.</p><a class="vc-btn" href="#/portal/signin" data-portal="signin">Sign in</a></div>"##.to_string(),
        };
    };
    if !me.active() {
        return r#"<div class="vc-card vc-prompt"><p>Your account can't post right now.</p></div>"#.to_string();
    }
    format!(
        r#"<form class="vc-card vc-composer" method="post" action="{action}" enctype="multipart/form-data" data-composer>{av}<div class="vc-composer-body">
<textarea name="body" rows="2" maxlength="{max}" placeholder="{ph}" required data-autogrow></textarea>{gid}
<div class="vc-composer-preview" data-preview hidden><img alt=""><button type="button" data-clear-image aria-label="Remove picture">×</button></div>
<div class="vc-composer-bar"><label class="vc-attach" title="Add a picture"><input type="file" name="image" accept="image/jpeg,image/png,image/webp,image/gif" data-image-input><span>🖼 Photo</span></label>
<span class="vc-count" data-count></span><button class="vc-btn" type="submit">Post</button></div></div></form>"#,
        action = link(BASE),
        av = avatar(Some(me), "md"),
        max = rules::MAX_POST,
        ph = esc(placeholder),
        gid =
            group.map(|g| format!(r#"<input type="hidden" name="group" value="{}">"#, esc(&g.id))).unwrap_or_default(),
    )
}

/// Posts with authors, groups, likes, comments and mentions all loaded at once.
async fn render_posts(
    state: &AppState,
    c: &Ctx,
    posts: &[repo::Post],
    show_group: bool,
    all_comments: bool,
    mod_group: Option<&repo::Group>,
) -> String {
    if posts.is_empty() {
        return String::new();
    }
    let ids: Vec<String> = posts.iter().map(|p| p.id.clone()).collect();
    let comments = repo::comments_for(&state.db, &ids, c.me_id()).await;
    let hidden: Vec<String> = match c.me_id() {
        Some(m) => repo::hidden_from(&state.db, m).await,
        None => Vec::new(),
    };
    let mut people: Vec<String> = posts.iter().map(|p| p.member_id.clone()).collect();
    people.extend(comments.values().flatten().map(|x| x.member_id.clone()));
    people.sort();
    people.dedup();
    let profiles = repo::profiles_by_ids(&state.db, &people).await;
    let mut all_ids = ids.clone();
    all_ids.extend(comments.values().flatten().map(|x| x.id.clone()));
    let liked: HashSet<String> = match c.me_id() {
        Some(m) => repo::liked(&state.db, m, &all_ids).await,
        None => HashSet::new(),
    };
    let mut handles: Vec<String> = posts.iter().flat_map(|p| rules::mentions(&p.body)).collect();
    handles.extend(comments.values().flatten().flat_map(|x| rules::mentions(&x.body)));
    handles.sort();
    handles.dedup();
    let known = repo::existing_handles(&state.db, &handles).await;
    let mut groups: HashMap<String, repo::Group> = HashMap::new();
    for g in posts.iter().filter_map(|p| p.group_id.clone()) {
        if let std::collections::hash_map::Entry::Vacant(v) = groups.entry(g.clone()) {
            if let Some(found) = repo::find_group(&state.db, &g).await {
                v.insert(found);
            }
        }
    }
    let mod_role = match (mod_group, c.me_id()) {
        (Some(g), Some(m)) => repo::membership(&state.db, &g.id, m).await.filter(|x| x.active()).map(|x| x.role()),
        _ => None,
    };
    let now = Utc::now();
    let body = |text: &str| rules::render_body(text, |h| known.contains(h), member_url, tag_url);
    let like_btn = |id: &str, n: i64, on: bool| {
        format!(
            r#"<form method="post" action="{a}" data-like><button class="vc-act{on}" type="submit" aria-pressed="{pressed}"><span class="vc-heart">{h}</span><span data-n>{n}</span></button></form>"#,
            a = link(&format!("/community/p/{id}/like/")),
            on = if on { " on" } else { "" },
            pressed = on,
            h = if on { "♥" } else { "♡" },
            n = if n > 0 { n.to_string() } else { String::new() },
        )
    };
    let mut out = String::new();
    for p in posts {
        if hidden.contains(&p.member_id) {
            continue;
        }
        let author = profiles.get(&p.member_id);
        if p.kind == "new_member" {
            out.push_str(&format!(
                r#"<div class="vc-card vc-joined" id="p-{id}">{av}<span>{name} joined the community · {ago}</span>{follow}</div>"#,
                id = esc(&p.id),
                av = avatar(author, "sm"),
                name = name_link(author),
                ago = esc(&rules::ago(p.created(), now)),
                follow = match author { Some(a) if c.me.is_some() && c.me_id() != Some(a.member_id.as_str()) => format!(r#"<a class="vc-link" href="{}">Say hello →</a>"#, member_url(&a.handle)), _ => String::new() },
            ));
            continue;
        }
        let mine = c.me_id() == Some(p.member_id.as_str());
        let group = p.group_id.as_ref().and_then(|g| groups.get(g));
        let cs: Vec<&repo::Post> = comments
            .get(&p.id)
            .map(|v| v.iter().filter(|x| !hidden.contains(&x.member_id)).collect())
            .unwrap_or_default();
        let shown: Vec<&&repo::Post> =
            if all_comments || cs.len() <= 3 { cs.iter().collect() } else { cs.iter().skip(cs.len() - 2).collect() };
        let comment_html: String = shown.iter().map(|x| {
            let a = profiles.get(&x.member_id);
            format!(
                r#"<div class="vc-comment" id="c-{id}">{av}<div class="vc-comment-body"><div class="vc-bubble">{name}{pending}<div class="vc-text">{text}</div></div>
<div class="vc-comment-meta"><span>{ago}</span>{like}{del}</div></div></div>"#,
                id = esc(&x.id),
                av = avatar(a, "sm"),
                name = name_link(a),
                pending = if x.status == "pending" { r#" <span class="vc-pill">Awaiting approval</span>"# } else { "" },
                text = body(&x.body),
                ago = esc(&rules::ago(x.created(), now)),
                like = if c.me.is_some() { like_btn(&x.id, x.like_count, liked.contains(&x.id)) } else if x.like_count > 0 { format!("<span>♥ {}</span>", x.like_count) } else { String::new() },
                del = if c.me_id() == Some(x.member_id.as_str()) || mod_role.is_some_and(|r| r.moderates()) { format!(r#"<form method="post" action="{}" data-confirm="Delete this comment?"><button class="vc-act" type="submit">Delete</button></form>"#, link(&format!("/community/p/{}/delete/", x.id))) } else { String::new() },
            )
        }).collect();
        let more = if !all_comments && cs.len() > 3 {
            format!(
                r#"<a class="vc-more-comments" href="{}">View all {} comments</a>"#,
                link(&format!("/community/p/{}/", p.id)),
                cs.len()
            )
        } else {
            String::new()
        };
        let comment_form = match &c.me {
            Some(me) if me.active() && p.status == "published" => format!(
                r#"<form class="vc-comment-form" method="post" action="{a}">{av}<textarea name="body" rows="1" maxlength="2000" placeholder="Write a comment…" required data-autogrow></textarea><button class="vc-btn vc-btn-sm" type="submit">Reply</button></form>"#,
                a = link(&format!("/community/p/{}/comment/", p.id)),
                av = avatar(Some(me), "sm"),
            ),
            _ => String::new(),
        };
        let can_mod = mod_role.is_some_and(|r| r.moderates()) && group.is_some();
        let mut menu = Vec::new();
        if mine || can_mod {
            menu.push(format!(r#"<form method="post" action="{}" data-confirm="Delete this post and its comments?"><button type="submit">Delete post</button></form>"#, link(&format!("/community/p/{}/delete/", p.id))));
        }
        if can_mod {
            menu.push(format!(
                r#"<form method="post" action="{}"><button type="submit">{}</button></form>"#,
                link(&format!("/community/p/{}/pin/", p.id)),
                if p.pinned != 0 { "Unpin" } else { "Pin to the top" }
            ));
            if !mine {
                menu.push(format!(r#"<form method="post" action="{}" data-confirm="Hide this post from the group?"><button type="submit">Hide from group</button></form>"#, link(&format!("/community/p/{}/hide/", p.id))));
            }
        }
        if c.me.is_some() && !mine {
            menu.push(format!(r#"<form method="post" action="{}" data-report><input type="hidden" name="reason" value=""><button type="submit">Report post</button></form>"#, link(&format!("/community/p/{}/report/", p.id))));
        }
        out.push_str(&format!(
            r#"<article class="vc-card vc-post{pinned}" id="p-{id}"><header class="vc-post-head">{av}<div class="vc-post-who">{name}<span class="vc-post-meta"><a href="{plink}">{ago}</a>{edited}{grp}</span></div>{pin_badge}{pending}{menu}</header>
<div class="vc-text vc-post-text">{text}</div>{img}
<div class="vc-post-acts">{like}<a class="vc-act" href="{plink}#comments">💬 <span>{cc}</span></a><button class="vc-act" type="button" data-share="{abs}">↗ Share</button></div>
<div class="vc-comments" id="comments">{more}{comment_html}{comment_form}</div></article>"#,
            pinned = if p.pinned != 0 { " is-pinned" } else { "" },
            id = esc(&p.id),
            av = avatar(author, "md"),
            name = name_link(author),
            plink = link(&format!("/community/p/{}/", p.id)),
            ago = esc(&rules::ago(p.created(), now)),
            edited = if p.edited_at.is_some() { " · edited" } else { "" },
            grp = match group { Some(g) if show_group => format!(r#" · in <a href="{}">{}</a>"#, link(&format!("/community/groups/{}/", g.slug)), esc(&g.name)), _ => String::new() },
            pin_badge = if p.pinned != 0 { r#"<span class="vc-pill">📌 Pinned</span>"# } else { "" },
            pending = if p.status == "pending" { r#"<span class="vc-pill vc-pill-warn">Awaiting approval</span>"# } else { "" },
            menu = if menu.is_empty() { String::new() } else { format!(r#"<details class="vc-menu"><summary aria-label="More">⋯</summary><div class="vc-menu-list">{}</div></details>"#, menu.join("")) },
            text = body(&p.body),
            img = if p.image.is_empty() { String::new() } else { format!(r#"<a class="vc-post-img" href="{u}" target="_blank" rel="noopener"><img src="{u}" alt="" loading="lazy"></a>"#, u = esc(&p.image)) },
            like = if c.me.is_some() { like_btn(&p.id, p.like_count, liked.contains(&p.id)) } else { format!(r#"<span class="vc-act">♡ <span>{}</span></span>"#, if p.like_count > 0 { p.like_count.to_string() } else { String::new() }) },
            cc = if p.comment_count > 0 { p.comment_count.to_string() } else { String::new() },
            abs = esc(&vuuut_core::url::absolute(&state.site_url(), &link(&format!("/community/p/{}/", p.id)))),
        ));
    }
    out
}

// ---------------------------------------------------------------------------
// uploads and multipart forms
// ---------------------------------------------------------------------------

/// A multipart form's text fields and its image files, by field name.
struct Parts {
    fields: HashMap<String, String>,
    files: HashMap<String, (Option<String>, String, Vec<u8>)>,
}

async fn read_parts(mut m: Multipart) -> Result<Parts, String> {
    let mut fields = HashMap::new();
    let mut files = HashMap::new();
    while let Ok(Some(field)) = m.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name.is_empty() {
            continue;
        }
        match field.file_name().map(str::to_string) {
            Some(file_name) => {
                let ct = field.content_type().unwrap_or("").to_string();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|_| "That upload did not arrive whole. Please try again.".to_string())?;
                if !bytes.is_empty() {
                    if bytes.len() > MAX_UPLOAD {
                        return Err("Pictures can be up to 8 MB.".into());
                    }
                    files.insert(name, (Some(file_name), ct, bytes.to_vec()));
                }
            }
            None => {
                let text = field.text().await.unwrap_or_default();
                fields.insert(name, text);
            }
        }
    }
    Ok(Parts { fields, files })
}

/// Store an uploaded picture. Images only, and never SVG (which can carry
/// script); the type is checked from the bytes, not from what the browser
/// claimed.
async fn store_image(state: &AppState, file: &(Option<String>, String, Vec<u8>)) -> Result<String, String> {
    let (name, _, bytes) = file;
    let ct = match bytes.as_slice() {
        [0xFF, 0xD8, 0xFF, ..] => "image/jpeg",
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [b'G', b'I', b'F', b'8', ..] => "image/gif",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        _ => return Err("Pictures must be JPEG, PNG, WebP or GIF.".into()),
    };
    match vuuut_api::images::store(state, vuuut_core::media::Kind::Image, name.as_deref(), ct, bytes).await {
        Ok(stored) => Ok(stored.url),
        Err(e) => Err(e.message),
    }
}

// ---------------------------------------------------------------------------
// the feed
// ---------------------------------------------------------------------------

async fn feed_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let c = match open(&state, &headers, &q, BASE).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let tab = match q.get("tab").map(String::as_str) {
        Some("following") if c.me.is_some() => "following",
        Some("groups") if c.me.is_some() => "groups",
        _ => "all",
    };
    let tag = q
        .get("tag")
        .map(|t| {
            t.chars().filter(|c| vuuut_core::slug::is_word(*c) || *c == '_').take(40).collect::<String>().to_lowercase()
        })
        .filter(|t| !t.is_empty());
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let before = q
        .get("before")
        .filter(|b| b.len() == 19 && b.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | ' ' | ':')))
        .cloned();
    let me = c.me_id().map(str::to_string);
    let visible = vuuut_api::community::visible_groups(&state, me.as_deref()).await;
    let hidden = match &me {
        Some(m) => repo::hidden_from(&state.db, m).await,
        None => Vec::new(),
    };
    let following = match &me {
        Some(m) => {
            let mut f = repo::following_ids(&state.db, m).await;
            f.push(m.clone());
            f
        }
        None => Vec::new(),
    };
    let my_groups = match &me {
        Some(m) => repo::member_group_ids(&state.db, m).await,
        None => Vec::new(),
    };
    let needle = tag.as_ref().map(|t| format!("#{t}")).unwrap_or_else(|| search.clone());
    let posts = repo::feed(
        &state.db,
        &repo::Feed {
            authors: (tab == "following").then_some(following.as_slice()),
            in_groups: (tab == "groups").then_some(my_groups.as_slice()),
            visible_groups: Some(&visible),
            hide_authors: &hidden,
            search: Some(needle.as_str()).filter(|s| !s.is_empty()),
            pending_for: me.as_deref(),
            before: before.as_deref(),
            limit: 21,
            ..Default::default()
        },
    )
    .await;
    let has_more = posts.len() > 20;
    let posts: Vec<repo::Post> = posts.into_iter().take(20).collect();
    let tab_link = |t: &str, label: &str| {
        format!(
            r#"<a class="vc-tab{on}" href="{}?tab={t}">{label}</a>"#,
            link(BASE),
            on = if t == tab { " on" } else { "" }
        )
    };
    let heading = match (&tag, search.is_empty()) {
        (Some(t), _) => format!(
            r#"<div class="vc-filter-head"><h1>#{}</h1><a class="vc-link" href="{}">Clear</a></div>"#,
            esc(t),
            link(BASE)
        ),
        (None, false) => format!(
            r#"<div class="vc-filter-head"><h1>“{}”</h1><a class="vc-link" href="{}">Clear</a></div>"#,
            esc(&search),
            link(BASE)
        ),
        _ => format!(
            r#"<header class="vc-hero"><h1>{}</h1>{}</header>{}"#,
            esc(&c.s.title),
            if c.s.intro.is_empty() { String::new() } else { format!(r#"<p class="vc-lede">{}</p>"#, esc(&c.s.intro)) },
            composer(&c, None, "Share something with the community…"),
        ),
    };
    let tabs = if c.me.is_some() && tag.is_none() && search.is_empty() {
        format!(
            r#"<nav class="vc-tabs">{}{}{}</nav>"#,
            tab_link("all", "Everyone"),
            tab_link("following", "Following"),
            tab_link("groups", "My groups")
        )
    } else {
        String::new()
    };
    let list = render_posts(&state, &c, &posts, true, false, None).await;
    let empty = if list.is_empty() {
        match tab {
            "following" => format!(
                r#"<div class="vc-card vc-empty"><b>Nothing yet from people you follow.</b><p><a href="{}">Find people to follow →</a></p></div>"#,
                link("/community/members/")
            ),
            "groups" => format!(
                r#"<div class="vc-card vc-empty"><b>No posts in your groups yet.</b><p><a href="{}">Browse groups →</a></p></div>"#,
                link("/community/groups/")
            ),
            _ => r#"<div class="vc-card vc-empty"><b>It's quiet in here.</b><p>Be the first to say hello.</p></div>"#
                .to_string(),
        }
    } else {
        String::new()
    };
    let more = if has_more {
        let last = posts.last().map(|p| p.created_at.clone()).unwrap_or_default();
        let mut u = format!("{}?tab={tab}&amp;before={}", link(BASE), vuuut_core::social_media::encode(&last));
        if let Some(t) = &tag {
            u.push_str(&format!("&amp;tag={t}"));
        }
        if !search.is_empty() {
            u.push_str(&format!("&amp;q={}", vuuut_core::social_media::encode(&search)));
        }
        format!(r#"<a class="vc-btn vc-btn-ghost vc-btn-wide vc-load-more" href="{u}">Older posts</a>"#)
    } else {
        String::new()
    };
    let main = format!(r#"{heading}{tabs}<div class="vc-feed">{list}{empty}</div>{more}"#);
    let side_html = side(&state, &c).await;
    let title = c.s.title.clone();
    framed(&state, &headers, BASE, &title, &c, "feed", &main, &side_html, serde_json::Map::new()).await
}

async fn create_post(State(state): State<AppState>, headers: HeaderMap, multipart: Multipart) -> Response {
    let (c, me) = match actor(&state, &headers, BASE).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let parts = match read_parts(multipart).await {
        Ok(p) => p,
        Err(m) => return back_to(BASE, "error", &m),
    };
    let group = match parts.fields.get("group").filter(|g| vuuut_core::ids::is_objectid(g)) {
        Some(g) => repo::find_group(&state.db, g).await,
        None => None,
    };
    let back = group.as_ref().map(|g| format!("/community/groups/{}/", g.slug)).unwrap_or_else(|| BASE.to_string());
    if rate_limited(&state, "post", &me.member_id).await {
        return back_to(&back, "error", "You're posting very quickly — please wait a few minutes.");
    }
    let image = match parts.files.get("image") {
        Some(f) => match store_image(&state, f).await {
            Ok(u) => u,
            Err(m) => return back_to(&back, "error", &m),
        },
        None => String::new(),
    };
    let _ = c;
    match vuuut_api::community::publish(
        &state,
        &me,
        group.as_ref(),
        None,
        parts.fields.get("body").map(String::as_str).unwrap_or(""),
        &image,
    )
    .await
    {
        Ok((_, true)) => back_to(&back, "ok", "Thanks! Your post will appear once a moderator approves it."),
        Ok((p, false)) => Redirect::to(&format!("{}#p-{}", link(&back), p.id)).into_response(),
        Err(m) => back_to(&back, "error", &m),
    }
}

// ---------------------------------------------------------------------------
// one post
// ---------------------------------------------------------------------------

/// The post, if `viewer` may see it (its group, its status, blocks).
async fn visible_post(state: &AppState, id: &str, viewer: Option<&str>) -> Option<(repo::Post, Option<repo::Group>)> {
    if !vuuut_core::ids::is_objectid(id) {
        return None;
    }
    let p = repo::find_post(&state.db, id).await?;
    if p.status == "hidden" || (p.status == "pending" && viewer != Some(p.member_id.as_str())) {
        return None;
    }
    if let Some(v) = viewer {
        if repo::blocked_between(&state.db, v, &p.member_id).await {
            return None;
        }
    }
    let group = match &p.group_id {
        Some(g) => repo::find_group(&state.db, g).await,
        None => None,
    };
    if let Some(g) = &group {
        if !vuuut_api::community::can_view_group(state, g, viewer).await {
            return None;
        }
    }
    Some((p, group))
}

async fn post_page(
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
    let Some((mut p, group)) = visible_post(&state, &id, c.me_id()).await else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    // A comment's own address shows its post.
    if let Some(parent) = p.parent_id.clone() {
        match visible_post(&state, &parent, c.me_id()).await {
            Some((pp, _)) => p = pp,
            None => return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await,
        }
    }
    let html = render_posts(&state, &c, std::slice::from_ref(&p), true, true, group.as_ref()).await;
    let back = match &group {
        Some(g) => format!(
            r#"<a class="vc-back" href="{}">← {}</a>"#,
            link(&format!("/community/groups/{}/", g.slug)),
            esc(&g.name)
        ),
        None => format!(r#"<a class="vc-back" href="{}">← Feed</a>"#, link(BASE)),
    };
    let side_html = side(&state, &c).await;
    let title: String = p.body.chars().take(60).collect();
    framed(
        &state,
        &headers,
        &path,
        &title,
        &c,
        "feed",
        &format!("{back}<div class=\"vc-feed\">{html}</div>"),
        &side_html,
        serde_json::Map::new(),
    )
    .await
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct BodyForm {
    body: String,
    reason: String,
}

async fn comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<BodyForm>,
) -> Response {
    let back = format!("{BASE}p/{id}/");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((p, group)) = visible_post(&state, &id, Some(&me.member_id)).await else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    if p.parent_id.is_some() {
        return back_to(&back, "error", "Reply to the post instead.");
    }
    // A group post takes comments from the group's members.
    if let Some(g) = &group {
        if !repo::membership(&state.db, &g.id, &me.member_id).await.is_some_and(|m| m.active()) {
            return back_to(&back, "error", "Join the group to comment.");
        }
    }
    if rate_limited(&state, "post", &me.member_id).await {
        return back_to(&back, "error", "You're posting very quickly — please wait a few minutes.");
    }
    let referer = headers
        .get(header::REFERER)
        .and_then(|r| r.to_str().ok())
        .and_then(|r| {
            r.split_once("://").map(|(_, rest)| rest.split_once('/').map(|(_, p)| format!("/{p}")).unwrap_or_default())
        })
        .filter(|p| p.starts_with('/') && !p.starts_with("//"));
    match vuuut_api::community::publish(&state, &me, None, Some(&p), &f.body, "").await {
        Ok((_, true)) => back_to(&back, "ok", "Thanks! Your comment will appear once it's approved."),
        Ok((cm, false)) => {
            let to = referer.map(|r| r.split('#').next().unwrap_or("").to_string()).unwrap_or_else(|| link(&back));
            Redirect::to(&format!("{to}#c-{}", cm.id)).into_response()
        }
        Err(m) => back_to(&back, "error", &m),
    }
}

async fn like(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let back = format!("{BASE}p/{id}/");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((p, _)) = visible_post(&state, &id, Some(&me.member_id)).await.filter(|(p, _)| p.status == "published")
    else {
        return if wants_json(&headers) {
            (StatusCode::NOT_FOUND, Json(json!({"error": "Not found"}))).into_response()
        } else {
            back_to(BASE, "error", "That post is no longer here.")
        };
    };
    let on = match repo::toggle_like(&state.db, &p.id, &me.member_id).await {
        Ok(on) => on,
        Err(_) => return back_to(&back, "error", "That did not work."),
    };
    if on {
        repo::notify(
            &state.db,
            &p.member_id,
            Some(&me.member_id),
            "like",
            Some(p.parent_id.as_deref().unwrap_or(&p.id)),
            p.group_id.as_deref(),
            None,
        )
        .await;
    }
    if wants_json(&headers) {
        let n = repo::find_post(&state.db, &p.id).await.map(|x| x.like_count).unwrap_or(0);
        return Json(json!({ "liked": on, "count": n })).into_response();
    }
    let to = headers
        .get(header::REFERER)
        .and_then(|r| r.to_str().ok())
        .and_then(|r| r.split_once("://").and_then(|(_, rest)| rest.split_once('/').map(|(_, p)| format!("/{p}"))))
        .filter(|p| !p.starts_with("//"))
        .unwrap_or_else(|| link(&back));
    Redirect::to(&format!("{}#p-{}", to.split('#').next().unwrap_or(""), p.parent_id.as_deref().unwrap_or(&p.id)))
        .into_response()
}

/// The member's role in a post's group, when it has one.
async fn group_role(state: &AppState, p: &repo::Post, member: &str) -> Option<rules::GroupRole> {
    let g = p.group_id.as_ref()?;
    repo::membership(&state.db, g, member).await.filter(|m| m.active()).map(|m| m.role())
}

async fn delete_post(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let (_, me) = match actor(&state, &headers, BASE).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(p) = (if vuuut_core::ids::is_objectid(&id) { repo::find_post(&state.db, &id).await } else { None }) else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    let parent_owner = match &p.parent_id {
        Some(pp) => repo::find_post(&state.db, pp).await.map(|x| x.member_id),
        None => None,
    };
    let allowed = p.member_id == me.member_id
        || group_role(&state, &p, &me.member_id).await.is_some_and(|r| r.moderates())
        || parent_owner.as_deref() == Some(me.member_id.as_str());
    if !allowed {
        return back_to(BASE, "error", "You can't delete that.");
    }
    let back = match &p.parent_id {
        Some(pp) => format!("{BASE}p/{pp}/"),
        None => BASE.into(),
    };
    match repo::delete_post(&state.db, &p.id).await {
        Ok(()) => back_to(&back, "ok", "Deleted."),
        Err(_) => back_to(&back, "error", "That did not work."),
    }
}

async fn report_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<BodyForm>,
) -> Response {
    let back = format!("{BASE}p/{id}/");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some((p, _)) = visible_post(&state, &id, Some(&me.member_id)).await else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    let reason = vuuut_core::directory::clean(&f.reason, 500);
    if let Ok(true) = repo::report(&state.db, &me.member_id, "post", &p.id, &reason).await {
        vuuut_api::community::email_report(&state, &me, "a post", &reason);
    }
    back_to(&back, "ok", "Thanks for letting us know. A moderator will take a look.")
}

async fn pin_post(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let (_, me) = match actor(&state, &headers, BASE).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(p) = (if vuuut_core::ids::is_objectid(&id) { repo::find_post(&state.db, &id).await } else { None }) else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    let Some(g) = (match &p.group_id {
        Some(g) => repo::find_group(&state.db, g).await,
        None => None,
    }) else {
        return back_to(BASE, "error", "Only group posts can be pinned here.");
    };
    if !group_role(&state, &p, &me.member_id).await.is_some_and(|r| r.moderates()) {
        return back_to(BASE, "error", "You can't do that.");
    }
    let _ = repo::set_pinned(&state.db, &p.id, p.pinned == 0).await;
    back_to(&format!("/community/groups/{}/", g.slug), "ok", if p.pinned == 0 { "Pinned." } else { "Unpinned." })
}

async fn hide_post(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let (_, me) = match actor(&state, &headers, BASE).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(p) = (if vuuut_core::ids::is_objectid(&id) { repo::find_post(&state.db, &id).await } else { None }) else {
        return back_to(BASE, "error", "That post is no longer here.");
    };
    if !group_role(&state, &p, &me.member_id).await.is_some_and(|r| r.moderates()) {
        return back_to(BASE, "error", "You can't do that.");
    }
    let _ = repo::set_post_status(&state.db, &p.id, "hidden").await;
    let slug = match &p.group_id {
        Some(g) => repo::find_group(&state.db, g).await.map(|g| g.slug).unwrap_or_default(),
        None => String::new(),
    };
    back_to(&format!("/community/groups/{slug}/"), "ok", "Hidden from the group.")
}

// ---------------------------------------------------------------------------
// joining, and your profile
// ---------------------------------------------------------------------------

fn profile_form(c: &Ctx, p: Option<&repo::Profile>, member: &Member, action: &str, submit: &str) -> String {
    let fields = p.map(|p| p.fields()).unwrap_or_default();
    let val = |f: fn(&repo::Profile) -> &str| esc(p.map(f).unwrap_or(""));
    let custom: String = c.s.profile_fields.iter().map(|d| {
        let current = fields.get(&d.key).cloned().unwrap_or_default();
        match d.kind.as_str() {
            "select" => format!(
                r#"<label class="vc-field"><span>{l}</span><select name="field_{k}"><option value=""></option>{o}</select></label>"#,
                l = esc(&d.label), k = esc(&d.key),
                o = d.options.iter().map(|x| format!(r#"<option{s}>{v}</option>"#, s = if *x == current { " selected" } else { "" }, v = esc(x))).collect::<String>(),
            ),
            kind => format!(r#"<label class="vc-field"><span>{l}</span><input name="field_{k}" value="{v}" maxlength="300"{t}></label>"#, l = esc(&d.label), k = esc(&d.key), v = esc(&current), t = if kind == "url" { r#" type="url" placeholder="https://""# } else { "" }),
        }
    }).collect();
    let handle = p
        .map(|p| p.handle.clone())
        .unwrap_or_else(|| rules::suggest_handle(member.name.as_deref().unwrap_or(""), &member.email));
    let name = p.map(|p| p.display_name.clone()).unwrap_or_else(|| member.name.clone().unwrap_or_default());
    let msgs = p.map(|p| p.messages.as_str()).unwrap_or("everyone");
    format!(
        r#"<form class="vc-card vc-form" method="post" action="{action}" enctype="multipart/form-data">
<div class="vc-cover-edit" style="{cover_style}"><label class="vc-upload-btn">Change cover<input type="file" name="cover_file" accept="image/jpeg,image/png,image/webp,image/gif" data-preview-into=".vc-cover-edit"></label></div>
<div class="vc-avatar-edit"><span data-avatar-preview>{av}</span><label class="vc-upload-btn">Change photo<input type="file" name="avatar_file" accept="image/jpeg,image/png,image/webp,image/gif" data-preview-into="[data-avatar-preview]"></label></div>
<input type="hidden" name="avatar" value="{avatar}"><input type="hidden" name="cover" value="{cover}">
<div class="vc-grid2"><label class="vc-field"><span>Name</span><input name="display_name" value="{name}" required maxlength="120"></label>
<label class="vc-field"><span>Handle</span><span class="vc-handle-input"><b>@</b><input name="handle" value="{handle}" required maxlength="30" pattern="[A-Za-z][A-Za-z0-9_]{{2,29}}" autocomplete="off"></span></label></div>
<label class="vc-field"><span>Headline</span><input name="headline" value="{headline}" maxlength="160" placeholder="What you do, in a line"></label>
<label class="vc-field"><span>About you</span><textarea name="bio" rows="4" maxlength="2000">{bio}</textarea></label>
<div class="vc-grid2"><label class="vc-field"><span>Location</span><input name="location" value="{location}" maxlength="120"></label><label class="vc-field"><span>Website</span><input name="website" type="url" value="{website}" maxlength="500" placeholder="https://"></label></div>
{custom}
<label class="vc-field"><span>Who can send you private messages</span><select name="messages">{msg_opts}</select></label>
<button class="vc-btn" type="submit">{submit}</button></form>"#,
        cover_style = p
            .filter(|p| !p.cover.is_empty())
            .map(|p| format!("background-image:url('{}')", esc(&p.cover).replace('\'', "%27")))
            .unwrap_or_default(),
        av = avatar(p, "xl"),
        avatar = val(|p| &p.avatar),
        cover = val(|p| &p.cover),
        name = esc(&name),
        handle = esc(&handle),
        headline = val(|p| &p.headline),
        bio = val(|p| &p.bio),
        location = val(|p| &p.location),
        website = val(|p| &p.website),
        msg_opts = rules::MessagePolicy::ALL
            .iter()
            .map(|m| format!(
                r#"<option value="{}"{}>{}</option>"#,
                m.key(),
                if m.key() == msgs { " selected" } else { "" },
                m.label()
            ))
            .collect::<String>(),
    )
}

async fn join_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}join/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if c.me.is_some() {
        return Redirect::to(&link(BASE)).into_response();
    }
    let main = match &c.member {
        None => r##"<div class="vc-card vc-prompt"><h1>Join the community</h1><p>Sign in or become a member first — then choose your handle and set up your profile.</p><div class="vc-row"><a class="vc-btn" href="#/portal/signin" data-portal="signin">Sign in</a><a class="vc-btn vc-btn-ghost" href="#/portal/signup" data-portal="signup">Become a member</a></div></div>"##.to_string(),
        Some(m) if !c.s.can_join(&m.status) => r##"<div class="vc-card vc-prompt"><h1>For paid members</h1><p>The community is open to paying members. Upgrade your membership to join.</p><a class="vc-btn" href="#/portal/account/plans" data-portal="account/plans">See plans</a></div>"##.to_string(),
        Some(m) => format!(
            r#"<header class="vc-hero"><h1>Set up your profile</h1><p class="vc-lede">Choose how you appear in {t}. You can change all of this later.</p></header>{guide}{form}"#,
            t = esc(&c.s.title),
            guide = if c.s.guidelines.is_empty() { String::new() } else { format!(r#"<div class="vc-card vc-guidelines"><b>Before you join</b>{}</div>"#, vuuut_core::directory::paragraphs(&c.s.guidelines)) },
            form = profile_form(&c, None, m, &link(&path), "Join the community"),
        ),
    };
    framed(&state, &headers, &path, "Join", &c, "", &main, "", serde_json::Map::new()).await
}

async fn save_profile_from(state: &AppState, c: &Ctx, member: &Member, parts: Parts) -> Result<(), String> {
    let mut fields = parts.fields;
    for (file, field) in [("avatar_file", "avatar"), ("cover_file", "cover")] {
        if let Some(f) = parts.files.get(file) {
            let url = store_image(state, f).await?;
            fields.insert(field.into(), url);
        }
    }
    let input = rules::ProfileInput::from_form(&fields, &c.s.profile_fields)?;
    if repo::handle_taken(&state.db, &input.handle, &member.id).await {
        return Err(format!("@{} is taken. Please choose another handle.", input.handle));
    }
    repo::save_profile(&state.db, &member.id, &input).await.map_err(|e| {
        tracing::error!("community: saving a profile failed: {}", e.message());
        "Your profile could not be saved.".to_string()
    })
}

async fn join_save(State(state): State<AppState>, headers: HeaderMap, multipart: Multipart) -> Response {
    let path = format!("{BASE}join/");
    let mut c = ctx(&state, &headers, &HashMap::new()).await;
    if !c.s.enabled {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    let Some(member) = c.member.take() else { return back_to(&path, "error", "Sign in first.") };
    if c.me.is_some() {
        return Redirect::to(&link(BASE)).into_response();
    }
    if !c.s.can_join(&member.status) {
        return back_to(&path, "error", "The community is for paid members.");
    }
    let parts = match read_parts(multipart).await {
        Ok(p) => p,
        Err(m) => return back_to(&path, "error", &m),
    };
    match save_profile_from(&state, &c, &member, parts).await {
        Ok(()) => {
            // Say hello in the feed.
            let _ = repo::create_post(
                &state.db,
                &repo::NewPost {
                    member_id: &member.id,
                    group_id: None,
                    parent_id: None,
                    kind: "new_member",
                    body: "",
                    image: "",
                    status: "published",
                },
            )
            .await;
            back_to(BASE, "ok", "Welcome to the community!")
        }
        Err(m) => back_to(&path, "error", &m),
    }
}

async fn settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}settings/");
    let mut c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let (Some(member), Some(me)) = (c.member.take(), c.me.clone()) else {
        return Redirect::to(&link("/community/join/")).into_response();
    };
    let blocked: Vec<String> =
        sqlx::query_scalar("SELECT to_id FROM community_relations WHERE kind = 'block' AND from_id = ?")
            .bind(&me.member_id)
            .fetch_all(&state.db)
            .await
            .unwrap_or_default();
    let blocked_p = repo::profiles_by_ids(&state.db, &blocked).await;
    let blocked_html = if blocked_p.is_empty() {
        String::new()
    } else {
        format!(
            r#"<section class="vc-card"><h2>Blocked</h2>{}</section>"#,
            blocked_p.values().map(|p| format!(r#"<div class="vc-person-row">{}<span class="vc-person-meta"><b>{}</b><small>@{}</small></span><form method="post" action="{}"><button class="vc-btn vc-btn-sm vc-btn-ghost" type="submit">Unblock</button></form></div>"#, avatar(Some(p), "sm"), esc(&p.display_name), esc(&p.handle), link(&format!("/community/members/{}/block/", p.handle)))).collect::<String>()
        )
    };
    let main = format!(
        r#"<header class="vc-hero"><h1>Edit profile</h1></header>{}{blocked_html}"#,
        profile_form(&c, Some(&me), &member, &link(&path), "Save profile")
    );
    framed(&state, &headers, &path, "Edit profile", &c, "settings", &main, "", serde_json::Map::new()).await
}

async fn settings_save(State(state): State<AppState>, headers: HeaderMap, multipart: Multipart) -> Response {
    let path = format!("{BASE}settings/");
    let (mut c, _) = match actor(&state, &headers, &path).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(member) = c.member.take() else { return back_to(&path, "error", "Sign in first.") };
    let parts = match read_parts(multipart).await {
        Ok(p) => p,
        Err(m) => return back_to(&path, "error", &m),
    };
    match save_profile_from(&state, &c, &member, parts).await {
        Ok(()) => back_to(&path, "ok", "Profile saved."),
        Err(m) => back_to(&path, "error", &m),
    }
}

// ---------------------------------------------------------------------------
// members
// ---------------------------------------------------------------------------

fn person_card(p: &repo::Profile, follow_form: String) -> String {
    format!(
        r#"<div class="vc-card vc-person">{cover}<a href="{u}" class="vc-person-av">{av}</a><a class="vc-person-name" href="{u}"><b>{n}</b><small>@{h}</small></a><p>{head}</p>
<div class="vc-person-stats"><span><b>{fc}</b> {fw}</span><span><b>{pc}</b> {pw}</span></div>{follow_form}</div>"#,
        cover = if p.cover.is_empty() {
            format!(r#"<span class="vc-person-cover tint-{}"></span>"#, tint_of(&p.handle))
        } else {
            format!(
                r#"<span class="vc-person-cover" style="background-image:url('{}')"></span>"#,
                esc(&p.cover).replace('\'', "%27")
            )
        },
        u = member_url(&p.handle),
        av = avatar(Some(p), "lg"),
        n = esc(&p.display_name),
        h = esc(&p.handle),
        head = esc(if p.headline.is_empty() { &p.location } else { &p.headline }),
        fc = p.follower_count,
        pc = p.post_count,
        fw = if p.follower_count == 1 { "follower" } else { "followers" },
        pw = if p.post_count == 1 { "post" } else { "posts" },
    )
}

fn follow_button(c: &Ctx, p: &repo::Profile, following: bool) -> String {
    if c.me.is_none() || c.me_id() == Some(p.member_id.as_str()) {
        return String::new();
    }
    format!(
        r#"<form method="post" action="{}"><button class="vc-btn vc-btn-sm{ghost}" type="submit">{label}</button></form>"#,
        link(&format!("/community/members/{}/follow/", p.handle)),
        ghost = if following { " vc-btn-ghost" } else { "" },
        label = if following { "Following" } else { "Follow" },
    )
}

async fn members_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}members/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let sort = match q.get("sort").map(String::as_str) {
        Some("new") => "new",
        Some("popular") => "popular",
        Some("name") => "name",
        _ => "active",
    };
    let page_n = q.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).clamp(1, 1000);
    let (list, total) = repo::profiles(
        &state.db,
        &repo::Browse {
            search: Some(&search),
            order: sort,
            status: Some("active"),
            limit: 24,
            offset: (page_n - 1) * 24,
        },
    )
    .await;
    let hidden = match c.me_id() {
        Some(m) => repo::hidden_from(&state.db, m).await,
        None => Vec::new(),
    };
    let following: Vec<String> = match c.me_id() {
        Some(m) => repo::following_ids(&state.db, m).await,
        None => Vec::new(),
    };
    let cards: String = list
        .iter()
        .filter(|p| !hidden.contains(&p.member_id))
        .map(|p| person_card(p, follow_button(&c, p, following.contains(&p.member_id))))
        .collect();
    let sort_link = |k: &str, l: &str| {
        format!(
            r#"<a class="vc-tab{on}" href="{}?sort={k}&amp;q={q}">{l}</a>"#,
            link(&path),
            on = if k == sort { " on" } else { "" },
            q = vuuut_core::social_media::encode(&search)
        )
    };
    let pager = if total > 24 {
        let last = (total + 23) / 24;
        let u = |n: i64| {
            format!("{}?sort={sort}&amp;q={}&amp;page={n}", link(&path), vuuut_core::social_media::encode(&search))
        };
        format!(
            r#"<div class="vc-pager">{}<span>Page {page_n} of {last}</span>{}</div>"#,
            if page_n > 1 {
                format!(r#"<a class="vc-btn vc-btn-ghost vc-btn-sm" href="{}">← Previous</a>"#, u(page_n - 1))
            } else {
                String::new()
            },
            if page_n < last {
                format!(r#"<a class="vc-btn vc-btn-ghost vc-btn-sm" href="{}">Next →</a>"#, u(page_n + 1))
            } else {
                String::new()
            }
        )
    } else {
        String::new()
    };
    let main = format!(
        r#"<header class="vc-hero"><h1>Members</h1><p class="vc-lede">{n}</p></header>
<form class="vc-search" method="get" action="{a}"><input type="hidden" name="sort" value="{sort}"><input type="search" name="q" value="{qv}" placeholder="Search by name, @handle, place…"></form>
<nav class="vc-tabs">{s1}{s2}{s3}{s4}</nav><div class="vc-people">{cards}</div>{empty}{pager}"#,
        n = esc(&format!("{total} {}", if total == 1 { "member" } else { "members" })),
        a = link(&path),
        qv = esc(&search),
        s1 = sort_link("active", "Recently active"),
        s2 = sort_link("new", "Newest"),
        s3 = sort_link("popular", "Popular"),
        s4 = sort_link("name", "A–Z"),
        empty = if cards.is_empty() { r#"<div class="vc-card vc-empty"><b>Nobody matches.</b></div>"# } else { "" },
    );
    let side_html = side(&state, &c).await;
    framed(&state, &headers, &path, "Members", &c, "members", &main, &side_html, serde_json::Map::new()).await
}

async fn profile_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(handle): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let handle = rules::normalize_handle(&handle);
    let path = format!("{BASE}members/{handle}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(p) = repo::profile_by_handle(&state.db, &handle).await else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    let me = c.me_id().map(str::to_string);
    let blocked_by_them = match &me {
        Some(m) => repo::has_blocked(&state.db, &p.member_id, m).await,
        None => false,
    };
    if blocked_by_them {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    }
    let i_blocked = match &me {
        Some(m) => repo::has_blocked(&state.db, m, &p.member_id).await,
        None => false,
    };
    let following = match &me {
        Some(m) => repo::is_following(&state.db, m, &p.member_id).await,
        None => false,
    };
    let follows_me = match &me {
        Some(m) => repo::is_following(&state.db, &p.member_id, m).await,
        None => false,
    };
    let tab = match q.get("tab").map(String::as_str) {
        Some("followers") => "followers",
        Some("following") => "following",
        Some("groups") => "groups",
        Some("about") => "about",
        _ => "posts",
    };
    let is_me = me.as_deref() == Some(p.member_id.as_str());
    let content = match tab {
        "followers" | "following" => {
            let ids = if tab == "followers" {
                repo::follower_ids(&state.db, &p.member_id).await
            } else {
                repo::following_ids(&state.db, &p.member_id).await
            };
            let ps = repo::profiles_by_ids(&state.db, &ids).await;
            let mine: Vec<String> = match &me {
                Some(m) => repo::following_ids(&state.db, m).await,
                None => Vec::new(),
            };
            let cards: String = ids
                .iter()
                .filter_map(|i| ps.get(i))
                .map(|x| person_card(x, follow_button(&c, x, mine.contains(&x.member_id))))
                .collect();
            if cards.is_empty() {
                r#"<div class="vc-card vc-empty"><b>Nobody yet.</b></div>"#.to_string()
            } else {
                format!(r#"<div class="vc-people">{cards}</div>"#)
            }
        }
        "groups" => {
            let gs: Vec<repo::Group> = repo::groups(&state.db, None, true, Some(&p.member_id)).await;
            if gs.is_empty() {
                r#"<div class="vc-card vc-empty"><b>No groups yet.</b></div>"#.to_string()
            } else {
                format!(r#"<div class="vc-group-grid">{}</div>"#, gs.iter().map(group_card).collect::<String>())
            }
        }
        "about" => {
            let fields = p.fields();
            let rows: String =
                c.s.profile_fields
                    .iter()
                    .filter_map(|d| fields.get(&d.key).map(|v| (d, v)))
                    .map(|(d, v)| {
                        let shown = if d.kind == "url" {
                            format!(
                                r#"<a href="{u}" rel="nofollow ugc noopener" target="_blank">{t}</a>"#,
                                u = esc(v),
                                t = esc(v.split("://").nth(1).unwrap_or(v))
                            )
                        } else {
                            esc(v)
                        };
                        format!("<dt>{}</dt><dd>{shown}</dd>", esc(&d.label))
                    })
                    .collect();
            format!(
                r#"<section class="vc-card vc-about">{bio}<dl>{loc}{web}{rows}<dt>Joined</dt><dd>{joined}</dd></dl></section>"#,
                bio = if p.bio.is_empty() {
                    String::new()
                } else {
                    format!(r#"<div class="vc-prose">{}</div>"#, vuuut_core::directory::paragraphs(&p.bio))
                },
                loc = if p.location.is_empty() {
                    String::new()
                } else {
                    format!("<dt>Location</dt><dd>{}</dd>", esc(&p.location))
                },
                web = if p.website.is_empty() {
                    String::new()
                } else {
                    format!(
                        r#"<dt>Website</dt><dd><a href="{u}" rel="nofollow ugc noopener" target="_blank">{t}</a></dd>"#,
                        u = esc(&p.website),
                        t = esc(p.website.split("://").nth(1).unwrap_or(&p.website))
                    )
                },
                joined = repo::parse_time(&p.created_at).map(|d| d.format("%B %Y").to_string()).unwrap_or_default(),
            )
        }
        _ => {
            let visible = vuuut_api::community::visible_groups(&state, me.as_deref()).await;
            let posts = repo::feed(
                &state.db,
                &repo::Feed {
                    author: Some(&p.member_id),
                    visible_groups: Some(&visible),
                    pending_for: me.as_deref(),
                    limit: 30,
                    ..Default::default()
                },
            )
            .await;
            let html = render_posts(&state, &c, &posts, true, false, None).await;
            if html.is_empty() {
                r#"<div class="vc-card vc-empty"><b>No posts yet.</b></div>"#.to_string()
            } else {
                html
            }
        }
    };
    let tab_link = |t: &str, l: String| {
        format!(
            r#"<a class="vc-tab{on}" href="{}?tab={t}">{l}</a>"#,
            member_url(&p.handle),
            on = if t == tab { " on" } else { "" }
        )
    };
    let actions = if is_me {
        format!(r#"<a class="vc-btn vc-btn-ghost" href="{}">Edit profile</a>"#, link("/community/settings/"))
    } else if c.me.is_some() {
        let can_msg = match &c.me {
            Some(m) => vuuut_api::community::can_message(&state, m, &p).await.is_ok(),
            None => false,
        };
        format!(
            r#"{follow}{msg}<details class="vc-menu"><summary aria-label="More">⋯</summary><div class="vc-menu-list">
<form method="post" action="{b}" data-confirm="{bc}"><button type="submit">{bl}</button></form>
<form method="post" action="{r}" data-report><input type="hidden" name="reason" value=""><button type="submit">Report @{h}</button></form></div></details>"#,
            follow = if i_blocked { String::new() } else { follow_button(&c, &p, following) },
            msg = if can_msg && !i_blocked {
                format!(
                    r#"<a class="vc-btn vc-btn-ghost vc-btn-sm" href="{}?to={}">Message</a>"#,
                    link("/community/messages/new/"),
                    esc(&p.handle)
                )
            } else {
                String::new()
            },
            b = link(&format!("/community/members/{}/block/", p.handle)),
            bc = if i_blocked {
                "Unblock this person?".to_string()
            } else {
                format!("Block @{}?|You won't see each other's posts, and they can't follow or message you.", p.handle)
            },
            bl = if i_blocked { "Unblock" } else { "Block" },
            r = link(&format!("/community/members/{}/report/", p.handle)),
            h = esc(&p.handle),
        )
    } else {
        String::new()
    };
    let main = format!(
        r#"<section class="vc-card vc-profile"><div class="vc-profile-cover{tcls}" style="{cover}"></div><div class="vc-profile-head">{av}<div class="vc-profile-who"><h1>{n}{susp}</h1><p>@{h}{fm}</p>{head}</div><div class="vc-profile-acts">{actions}</div></div>
<div class="vc-profile-stats"><a href="{u}?tab=posts"><b>{pc}</b> {pw}</a><a href="{u}?tab=followers"><b>{fc}</b> {fw}</a><a href="{u}?tab=following"><b>{gc}</b> following</a>{loc}</div></section>
<nav class="vc-tabs">{t1}{t2}{t3}{t4}{t5}</nav>{content}"#,
        tcls = if p.cover.is_empty() { format!(" tint-{}", tint_of(&p.handle)) } else { String::new() },
        cover = if p.cover.is_empty() {
            String::new()
        } else {
            format!("background-image:url('{}')", esc(&p.cover).replace('\'', "%27"))
        },
        av = avatar(Some(&p), "xl"),
        n = esc(&p.display_name),
        susp = if p.status == "suspended" { r#" <span class="vc-pill vc-pill-warn">Suspended</span>"# } else { "" },
        h = esc(&p.handle),
        fm = if follows_me { r#" <span class="vc-pill">Follows you</span>"# } else { "" },
        head = if p.headline.is_empty() {
            String::new()
        } else {
            format!(r#"<p class="vc-profile-headline">{}</p>"#, esc(&p.headline))
        },
        u = member_url(&p.handle),
        pc = p.post_count,
        fc = p.follower_count,
        gc = p.following_count,
        pw = if p.post_count == 1 { "post" } else { "posts" },
        fw = if p.follower_count == 1 { "follower" } else { "followers" },
        loc = if p.location.is_empty() { String::new() } else { format!("<span>⌖ {}</span>", esc(&p.location)) },
        t1 = tab_link("posts", "Posts".into()),
        t2 = tab_link("about", "About".into()),
        t3 = tab_link("followers", "Followers".into()),
        t4 = tab_link("following", "Following".into()),
        t5 = tab_link("groups", "Groups".into()),
    );
    let side_html = side(&state, &c).await;
    framed(
        &state,
        &headers,
        &path,
        &p.display_name,
        &c,
        if is_me { "profile" } else { "members" },
        &main,
        &side_html,
        serde_json::Map::from_iter([
            ("profile".to_string(), repo::profile_json(&c.s, &p)),
            ("is_me".to_string(), json!(is_me)),
        ]),
    )
    .await
}

async fn follow(State(state): State<AppState>, headers: HeaderMap, Path(handle): Path<String>) -> Response {
    let handle = rules::normalize_handle(&handle);
    let back = format!("/community/members/{handle}/");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(p) = repo::profile_by_handle(&state.db, &handle).await else {
        return back_to(BASE, "error", "That member could not be found.");
    };
    if p.member_id == me.member_id {
        return back_to(&back, "error", "That's you!");
    }
    if repo::blocked_between(&state.db, &me.member_id, &p.member_id).await {
        return back_to(&back, "error", "You can't follow this person.");
    }
    if repo::is_following(&state.db, &me.member_id, &p.member_id).await {
        let _ = repo::unfollow(&state.db, &me.member_id, &p.member_id).await;
        return back_to(&back, "ok", &format!("You've unfollowed {}.", p.display_name));
    }
    if rate_limited(&state, "follow", &me.member_id).await {
        return back_to(&back, "error", "Slow down a little — try again in a few minutes.");
    }
    if let Ok(true) = repo::follow(&state.db, &me.member_id, &p.member_id).await {
        repo::notify(&state.db, &p.member_id, Some(&me.member_id), "follow", None, None, None).await;
    }
    let to = headers
        .get(header::REFERER)
        .and_then(|r| r.to_str().ok())
        .and_then(|r| r.split_once("://").and_then(|(_, rest)| rest.split_once('/').map(|(_, p)| format!("/{p}"))))
        .filter(|p| !p.starts_with("//") && !p.contains("ok=") && !p.contains("error="));
    match to {
        Some(t) => Redirect::to(&t).into_response(),
        None => back_to(&back, "ok", &format!("You're following {}.", p.display_name)),
    }
}

async fn block(State(state): State<AppState>, headers: HeaderMap, Path(handle): Path<String>) -> Response {
    let handle = rules::normalize_handle(&handle);
    let back = format!("/community/members/{handle}/");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(p) = repo::profile_by_handle(&state.db, &handle).await else {
        return back_to(BASE, "error", "That member could not be found.");
    };
    if repo::has_blocked(&state.db, &me.member_id, &p.member_id).await {
        let _ = repo::unblock(&state.db, &me.member_id, &p.member_id).await;
        return back_to("/community/settings/", "ok", &format!("{} is unblocked.", p.display_name));
    }
    match repo::block(&state.db, &me.member_id, &p.member_id).await {
        Ok(()) => back_to(BASE, "ok", &format!("You've blocked @{}. Undo it from Edit profile.", p.handle)),
        Err(_) => back_to(&back, "error", "That did not work."),
    }
}

async fn report_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(handle): Path<String>,
    Form(f): Form<BodyForm>,
) -> Response {
    let handle = rules::normalize_handle(&handle);
    let back = format!("/community/members/{handle}/");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(p) = repo::profile_by_handle(&state.db, &handle).await else {
        return back_to(BASE, "error", "That member could not be found.");
    };
    let reason = vuuut_core::directory::clean(&f.reason, 500);
    if let Ok(true) = repo::report(&state.db, &me.member_id, "member", &p.member_id, &reason).await {
        vuuut_api::community::email_report(&state, &me, &format!("@{}", p.handle), &reason);
    }
    back_to(&back, "ok", "Thanks for letting us know. A moderator will take a look.")
}

// ---------------------------------------------------------------------------
// groups
// ---------------------------------------------------------------------------

fn group_card(g: &repo::Group) -> String {
    format!(
        r#"<a class="vc-card vc-group-card" href="{u}"><span class="vc-group-cover tint-{t}" style="{cover}"></span>{av}<b>{n}</b><span class="vc-group-meta">{privacy} · {m} {mw}</span><p>{d}</p></a>"#,
        u = link(&format!("/community/groups/{}/", g.slug)),
        t = esc(&g.tint),
        cover = if g.cover.is_empty() {
            String::new()
        } else {
            format!("background-image:url('{}')", esc(&g.cover).replace('\'', "%27"))
        },
        av = group_avatar(g, "lg"),
        n = esc(&g.name),
        privacy = match g.privacy.as_str() {
            "private" => "Private",
            "hidden" => "Hidden",
            _ => "Public",
        },
        m = g.member_count,
        mw = if g.member_count == 1 { "member" } else { "members" },
        d = esc(&g.description.chars().take(140).collect::<String>()),
    )
}

fn can_create_group(c: &Ctx) -> bool {
    c.me.as_ref().is_some_and(|m| m.active()) && c.s.group_creation == "members"
}

async fn groups_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}groups/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let mine_only = q.contains_key("mine") && c.me.is_some();
    let list = repo::groups(&state.db, Some(&search), !mine_only, if mine_only { c.me_id() } else { None }).await;
    let main = format!(
        r#"<header class="vc-hero vc-hero-row"><div><h1>Groups</h1><p class="vc-lede">Smaller spaces around shared interests.</p></div>{new}</header>
<form class="vc-search" method="get" action="{a}"><input type="search" name="q" value="{qv}" placeholder="Search groups"></form>
{tabs}<div class="vc-group-grid">{cards}</div>{empty}"#,
        new = if can_create_group(&c) {
            format!(r#"<a class="vc-btn" href="{}">+ New group</a>"#, link("/community/groups/new/"))
        } else {
            String::new()
        },
        a = link(&path),
        qv = esc(&search),
        tabs = if c.me.is_some() {
            format!(
                r#"<nav class="vc-tabs"><a class="vc-tab{a}" href="{u}">All groups</a><a class="vc-tab{b}" href="{u}?mine=1">My groups</a></nav>"#,
                a = if mine_only { "" } else { " on" },
                b = if mine_only { " on" } else { "" },
                u = link(&path)
            )
        } else {
            String::new()
        },
        cards = list.iter().map(group_card).collect::<String>(),
        empty = if list.is_empty() { r#"<div class="vc-card vc-empty"><b>No groups here yet.</b></div>"# } else { "" },
    );
    let side_html = side(&state, &c).await;
    framed(&state, &headers, &path, "Groups", &c, "groups", &main, &side_html, serde_json::Map::new()).await
}

fn group_form(g: Option<&repo::Group>, action: &str, submit: &str) -> String {
    let val = |f: fn(&repo::Group) -> &str| esc(g.map(f).unwrap_or(""));
    let privacy = g.map(|g| g.privacy.as_str()).unwrap_or("public");
    let tint = g.map(|g| g.tint.as_str()).unwrap_or("blue");
    format!(
        r#"<form class="vc-card vc-form" method="post" action="{action}" enctype="multipart/form-data">
<label class="vc-field"><span>Name</span><input name="name" value="{name}" required maxlength="120"></label>
<label class="vc-field"><span>What it's about</span><textarea name="description" rows="4" maxlength="2000">{desc}</textarea></label>
<div class="vc-grid2"><label class="vc-field"><span>Picture</span><input type="file" name="avatar_file" accept="image/jpeg,image/png,image/webp,image/gif"></label><label class="vc-field"><span>Cover</span><input type="file" name="cover_file" accept="image/jpeg,image/png,image/webp,image/gif"></label></div>
<input type="hidden" name="avatar" value="{avatar}"><input type="hidden" name="cover" value="{cover}"><input type="hidden" name="slug" value="{slug}">
<fieldset class="vc-field vc-radios"><legend>Privacy</legend>{priv_opts}</fieldset>
<label class="vc-field"><span>Colour</span><select name="tint">{tints}</select></label>
<button class="vc-btn" type="submit">{submit}</button></form>"#,
        name = val(|g| &g.name),
        desc = val(|g| &g.description),
        avatar = val(|g| &g.avatar),
        cover = val(|g| &g.cover),
        slug = val(|g| &g.slug),
        priv_opts = rules::Privacy::ALL
            .iter()
            .map(|p| format!(
                r#"<label><input type="radio" name="privacy" value="{k}"{c}> {l}</label>"#,
                k = p.key(),
                c = if p.key() == privacy { " checked" } else { "" },
                l = esc(p.label())
            ))
            .collect::<String>(),
        tints = rules::TINTS
            .iter()
            .map(|t| format!(
                r#"<option value="{t}"{s}>{l}</option>"#,
                s = if *t == tint { " selected" } else { "" },
                l = t[..1].to_uppercase() + &t[1..]
            ))
            .collect::<String>(),
    )
}

async fn group_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}groups/new/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !can_create_group(&c) {
        return back_to(
            "/community/groups/",
            "error",
            if c.me.is_none() {
                "Join the community to start a group."
            } else {
                "Groups are created by the site's team."
            },
        );
    }
    let main = format!(
        r#"<header class="vc-hero"><h1>Start a group</h1></header>{}"#,
        group_form(None, &link(&path), "Create group")
    );
    framed(&state, &headers, &path, "New group", &c, "groups", &main, "", serde_json::Map::new()).await
}

async fn read_group(state: &AppState, parts: Parts) -> Result<rules::GroupInput, String> {
    let mut fields = parts.fields;
    for (file, field) in [("avatar_file", "avatar"), ("cover_file", "cover")] {
        if let Some(f) = parts.files.get(file) {
            fields.insert(field.into(), store_image(state, f).await?);
        }
    }
    rules::GroupInput::from_form(&fields)
}

async fn group_create(State(state): State<AppState>, headers: HeaderMap, multipart: Multipart) -> Response {
    let path = "/community/groups/new/";
    let (c, me) = match actor(&state, &headers, path).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    if !can_create_group(&c) {
        return back_to("/community/groups/", "error", "You can't start a group.");
    }
    if rate_limited(&state, "group", &me.member_id).await {
        return back_to(path, "error", "Please wait a little before starting another group.");
    }
    let parts = match read_parts(multipart).await {
        Ok(p) => p,
        Err(m) => return back_to(path, "error", &m),
    };
    let mut input = match read_group(&state, parts).await {
        Ok(i) => i,
        Err(m) => return back_to(path, "error", &m),
    };
    input.slug = vuuut_core::directory::slugify(&input.name);
    match repo::save_group(&state.db, None, &input, Some(&me.member_id)).await {
        Ok(id) => {
            let slug = repo::find_group(&state.db, &id).await.map(|g| g.slug).unwrap_or_default();
            back_to(&format!("/community/groups/{slug}/"), "ok", "Your group is ready. Invite people in!")
        }
        Err(_) => back_to(path, "error", "The group could not be created."),
    }
}

async fn group_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let slug = vuuut_core::directory::slugify(&slug);
    let path = format!("{BASE}groups/{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(g) = repo::group_by_slug(&state.db, &slug).await else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    let mine = match c.me_id() {
        Some(m) => repo::membership(&state.db, &g.id, m).await,
        None => None,
    };
    let active = mine.as_ref().is_some_and(|m| m.active());
    // A hidden group does not exist for anyone not in (or invited to) it.
    if g.privacy == "hidden" && mine.as_ref().is_none_or(|m| m.status == "banned") {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    }
    let role = mine.as_ref().filter(|m| m.active()).map(|m| m.role());
    let can_read = g.privacy == "public" || active;
    let tab = match q.get("tab").map(String::as_str) {
        Some("members") => "members",
        Some("about") => "about",
        Some("manage") if role.is_some_and(|r| r.moderates()) => "manage",
        _ => "feed",
    };
    let join_ui = match (&c.me, &mine) {
        (None, _) => {
            if c.member.is_some() {
                format!(r#"<a class="vc-btn" href="{}">Join the community to take part</a>"#, link("/community/join/"))
            } else {
                r##"<a class="vc-btn" href="#/portal/signin" data-portal="signin">Sign in to join</a>"##.to_string()
            }
        }
        (Some(_), Some(m)) if m.status == "pending" => format!(
            r#"<form method="post" action="{}"><button class="vc-btn vc-btn-ghost" type="submit">Request sent · Cancel</button></form>"#,
            link(&format!("/community/groups/{}/leave/", g.slug))
        ),
        (Some(_), Some(m)) if m.status == "invited" => format!(
            r#"<form method="post" action="{}"><button class="vc-btn" type="submit">Accept invitation</button></form>"#,
            link(&format!("/community/groups/{}/join/", g.slug))
        ),
        (Some(_), Some(m)) if m.status == "banned" => {
            r#"<span class="vc-pill vc-pill-warn">You can't join this group</span>"#.to_string()
        }
        (Some(_), Some(m)) if m.role == "owner" => r#"<span class="vc-pill">You run this group</span>"#.to_string(),
        (Some(_), Some(_)) => format!(
            r#"<form method="post" action="{}" data-confirm="Leave {}?"><button class="vc-btn vc-btn-ghost" type="submit">✓ Member · Leave</button></form>"#,
            link(&format!("/community/groups/{}/leave/", g.slug)),
            esc(&g.name)
        ),
        (Some(_), None) if g.status != "active" => String::new(),
        (Some(_), None) => format!(
            r#"<form method="post" action="{}"><button class="vc-btn" type="submit">{}</button></form>"#,
            link(&format!("/community/groups/{}/join/", g.slug)),
            if g.privacy == "public" { "Join group" } else { "Ask to join" }
        ),
    };
    let tab_link = |t: &str, l: &str| {
        format!(
            r#"<a class="vc-tab{on}" href="{}?tab={t}">{l}</a>"#,
            link(&path),
            on = if t == tab { " on" } else { "" }
        )
    };
    let pending: Vec<repo::Membership> = if role.is_some_and(|r| r.moderates()) {
        repo::group_members(&state.db, &g.id, Some("pending")).await
    } else {
        Vec::new()
    };
    let content = match tab {
        "members" | "manage" => {
            let ms = repo::group_members(&state.db, &g.id, if tab == "manage" { None } else { Some("active") }).await;
            let ids: Vec<String> = ms.iter().map(|m| m.member_id.clone()).collect();
            let ps = repo::profiles_by_ids(&state.db, &ids).await;
            let manages = role.is_some_and(|r| r.manages());
            let rows: String = ms.iter().filter_map(|m| ps.get(&m.member_id).map(|p| (m, p))).filter(|(m, _)| tab == "manage" || m.active()).map(|(m, p)| {
                let act = |a: &str, l: &str| format!(r#"<form method="post" action="{}"><input type="hidden" name="action" value="{a}"><button class="vc-btn vc-btn-sm vc-btn-ghost" type="submit">{l}</button></form>"#, link(&format!("/community/groups/{}/members/{}/", g.slug, m.member_id)));
                let controls = if tab != "manage" || m.role == "owner" || c.me_id() == Some(m.member_id.as_str()) {
                    String::new()
                } else {
                    let mut v = Vec::new();
                    match m.status.as_str() {
                        "pending" => { v.push(act("approve", "Approve")); v.push(act("deny", "Decline")); }
                        "banned" => v.push(act("unban", "Unban")),
                        "invited" => v.push(act("remove", "Withdraw invite")),
                        _ => {
                            if manages {
                                match m.role.as_str() {
                                    "member" => { v.push(act("moderator", "Make moderator")); v.push(act("admin", "Make admin")); }
                                    _ => v.push(act("member", "Make member")),
                                }
                            }
                            v.push(act("remove", "Remove"));
                            v.push(act("ban", "Ban"));
                        }
                    }
                    format!(r#"<div class="vc-row">{}</div>"#, v.join(""))
                };
                format!(
                    r#"<div class="vc-person-row">{av}<a class="vc-person-meta" href="{u}"><b>{n}</b><small>@{h}</small></a><span class="vc-pill">{role}{st}</span>{controls}</div>"#,
                    av = avatar(Some(p), "sm"), u = member_url(&p.handle), n = esc(&p.display_name), h = esc(&p.handle),
                    role = esc(m.role().label()),
                    st = match m.status.as_str() { "pending" => " · asked to join", "banned" => " · banned", "invited" => " · invited", _ => "" },
                )
            }).collect();
            let invite = if tab == "manage" {
                format!(
                    r#"<form class="vc-card vc-form vc-inline-form" method="post" action="{}"><label class="vc-field"><span>Invite someone by @handle</span><input name="handle" required maxlength="31" placeholder="@handle"></label><button class="vc-btn" type="submit">Invite</button></form>"#,
                    link(&format!("/community/groups/{}/invite/", g.slug))
                )
            } else {
                String::new()
            };
            let edit = if tab == "manage" && role.is_some_and(|r| r.manages()) { format!(r#"<h2 class="vc-h2">Group details</h2>{}"#, group_form(Some(&g), &link(&format!("/community/groups/{}/manage/", g.slug)), "Save changes")) } else { String::new() };
            format!(r#"{invite}<section class="vc-card vc-list">{rows}</section>{edit}"#)
        }
        "about" => format!(
            r#"<section class="vc-card vc-about"><div class="vc-prose">{d}</div><dl><dt>Privacy</dt><dd>{p}</dd><dt>Members</dt><dd>{m}</dd><dt>Started</dt><dd>{s}</dd></dl></section>"#,
            d = if g.description.is_empty() { "<p>No description yet.</p>".into() } else { vuuut_core::directory::paragraphs(&g.description) },
            p = esc(rules::Privacy::from_key(&g.privacy).label()),
            m = g.member_count,
            s = repo::parse_time(&g.created_at).map(|d| d.format("%B %Y").to_string()).unwrap_or_default(),
        ),
        _ if !can_read => r#"<div class="vc-card vc-empty"><b>🔒 This group is private.</b><p>Ask to join to see what members are sharing.</p></div>"#.to_string(),
        _ => {
            let hidden = match c.me_id() { Some(m) => repo::hidden_from(&state.db, m).await, None => Vec::new() };
            let posts = repo::feed(&state.db, &repo::Feed { group_id: Some(&g.id), hide_authors: &hidden, pending_for: c.me_id(), pinned_first: true, limit: 40, ..Default::default() }).await;
            let list = render_posts(&state, &c, &posts, false, false, Some(&g)).await;
            format!(
                "{}{}",
                if active && g.status == "active" { composer(&c, Some(&g), &format!("Post in {}…", g.name)) } else { String::new() },
                if list.is_empty() { r#"<div class="vc-card vc-empty"><b>No posts yet.</b><p>Start the conversation.</p></div>"#.to_string() } else { format!(r#"<div class="vc-feed">{list}</div>"#) }
            )
        }
    };
    let main = format!(
        r#"<section class="vc-card vc-profile"><div class="vc-profile-cover tint-{t}" style="{cover}"></div><div class="vc-profile-head">{av}<div class="vc-profile-who"><h1>{n}</h1><p>{privacy} group · {m} {mw}{archived}</p></div><div class="vc-profile-acts">{join_ui}</div></div></section>
<nav class="vc-tabs">{t1}{t2}{t3}{t4}</nav>{content}"#,
        t = esc(&g.tint),
        cover = if g.cover.is_empty() {
            String::new()
        } else {
            format!("background-image:url('{}')", esc(&g.cover).replace('\'', "%27"))
        },
        av = group_avatar(&g, "xl"),
        n = esc(&g.name),
        privacy = match g.privacy.as_str() {
            "private" => "🔒 Private",
            "hidden" => "Hidden",
            _ => "Public",
        },
        m = g.member_count,
        mw = if g.member_count == 1 { "member" } else { "members" },
        archived = if g.status != "active" { " · archived" } else { "" },
        t1 = tab_link("feed", "Feed"),
        t2 = tab_link("about", "About"),
        t3 = tab_link("members", "Members"),
        t4 = if role.is_some_and(|r| r.moderates()) {
            tab_link(
                "manage",
                &format!("Manage{}", if pending.is_empty() { String::new() } else { format!(" ({})", pending.len()) }),
            )
        } else {
            String::new()
        },
    );
    let side_html = side(&state, &c).await;
    framed(
        &state,
        &headers,
        &path,
        &g.name,
        &c,
        "groups",
        &main,
        &side_html,
        serde_json::Map::from_iter([("group".to_string(), repo::group_json(&c.s, &g))]),
    )
    .await
}

async fn group_for_action(state: &AppState, slug: &str) -> Option<repo::Group> {
    repo::group_by_slug(&state.db, &vuuut_core::directory::slugify(slug)).await
}

async fn group_join(State(state): State<AppState>, headers: HeaderMap, Path(slug): Path<String>) -> Response {
    let back = format!("/community/groups/{slug}/");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(g) = group_for_action(&state, &slug).await else {
        return back_to("/community/groups/", "error", "That group could not be found.");
    };
    if !me.active() || g.status != "active" {
        return back_to(&back, "error", "You can't join this group.");
    }
    let current = repo::membership(&state.db, &g.id, &me.member_id).await;
    match current.as_ref().map(|m| m.status.as_str()) {
        Some("active") => return back_to(&back, "ok", "You're already a member."),
        Some("banned") => return back_to(&back, "error", "You can't join this group."),
        Some("pending") => return back_to(&back, "ok", "Your request is with the group's admins."),
        Some("invited") => {
            let _ = repo::set_membership(&state.db, &g.id, &me.member_id, "member", "active").await;
            return back_to(&back, "ok", &format!("Welcome to {}!", g.name));
        }
        _ => {}
    }
    if g.privacy == "hidden" {
        return back_to("/community/groups/", "error", "That group could not be found.");
    }
    if rate_limited(&state, "join", &me.member_id).await {
        return back_to(&back, "error", "Please wait a little and try again.");
    }
    if g.privacy == "public" {
        let _ = repo::join_group(&state.db, &g.id, &me.member_id, "member", "active").await;
        return back_to(&back, "ok", &format!("Welcome to {}!", g.name));
    }
    let _ = repo::join_group(&state.db, &g.id, &me.member_id, "member", "pending").await;
    for m in repo::group_members(&state.db, &g.id, Some("active")).await.into_iter().filter(|m| m.role().manages()) {
        repo::notify(&state.db, &m.member_id, Some(&me.member_id), "group_request", None, Some(&g.id), None).await;
    }
    back_to(&back, "ok", "Request sent. You'll be notified when an admin approves it.")
}

async fn group_leave(State(state): State<AppState>, headers: HeaderMap, Path(slug): Path<String>) -> Response {
    let back = format!("/community/groups/{slug}/");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(g) = group_for_action(&state, &slug).await else {
        return back_to("/community/groups/", "error", "That group could not be found.");
    };
    match repo::membership(&state.db, &g.id, &me.member_id).await {
        Some(m) if m.role == "owner" => back_to(
            &back,
            "error",
            "You run this group. Make someone else an admin and ask the site team to transfer it first.",
        ),
        Some(m) if m.status == "banned" => back_to(&back, "error", "Nothing to leave."),
        Some(_) => {
            let _ = repo::leave_group(&state.db, &g.id, &me.member_id).await;
            back_to(
                if g.privacy == "hidden" { "/community/groups/" } else { &back },
                "ok",
                &format!("You've left {}.", g.name),
            )
        }
        None => back_to(&back, "ok", "You're not in this group."),
    }
}

async fn group_manage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    multipart: Multipart,
) -> Response {
    let back = format!("/community/groups/{slug}/?tab=manage");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(g) = group_for_action(&state, &slug).await else {
        return back_to("/community/groups/", "error", "That group could not be found.");
    };
    if !repo::membership(&state.db, &g.id, &me.member_id).await.is_some_and(|m| m.active() && m.role().manages()) {
        return back_to(&back, "error", "Only the group's admins can change it.");
    }
    let parts = match read_parts(multipart).await {
        Ok(p) => p,
        Err(m) => return back_to(&back, "error", &m),
    };
    let mut input = match read_group(&state, parts).await {
        Ok(i) => i,
        Err(m) => return back_to(&back, "error", &m),
    };
    input.slug = g.slug.clone();
    match repo::save_group(&state.db, Some(&g.id), &input, None).await {
        Ok(_) => back_to(&back, "ok", "Group saved."),
        Err(_) => back_to(&back, "error", "That could not be saved."),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct HandleForm {
    handle: String,
    action: String,
}

async fn group_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Form(f): Form<HandleForm>,
) -> Response {
    let back = format!("/community/groups/{slug}/?tab=manage");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(g) = group_for_action(&state, &slug).await else {
        return back_to("/community/groups/", "error", "That group could not be found.");
    };
    if !repo::membership(&state.db, &g.id, &me.member_id).await.is_some_and(|m| m.active() && m.role().moderates()) {
        return back_to(&back, "error", "Only the group's admins and moderators can invite.");
    }
    let Some(p) = repo::profile_by_handle(&state.db, &rules::normalize_handle(&f.handle)).await.filter(|p| p.active())
    else {
        return back_to(&back, "error", "Nobody in the community has that handle.");
    };
    if repo::blocked_between(&state.db, &me.member_id, &p.member_id).await {
        return back_to(&back, "error", "You can't invite that person.");
    }
    if repo::membership(&state.db, &g.id, &p.member_id).await.is_some() {
        return back_to(
            &back,
            "error",
            &format!("{} is already in the group, invited or asked to join.", p.display_name),
        );
    }
    let _ = repo::join_group(&state.db, &g.id, &p.member_id, "member", "invited").await;
    repo::notify(&state.db, &p.member_id, Some(&me.member_id), "group_invite", None, Some(&g.id), None).await;
    back_to(&back, "ok", &format!("{} has been invited.", p.display_name))
}

async fn group_member_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((slug, member)): Path<(String, String)>,
    Form(f): Form<HandleForm>,
) -> Response {
    let back = format!("/community/groups/{slug}/?tab=manage");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let Some(g) = group_for_action(&state, &slug).await else {
        return back_to("/community/groups/", "error", "That group could not be found.");
    };
    let Some(my_role) = repo::membership(&state.db, &g.id, &me.member_id)
        .await
        .filter(|m| m.active())
        .map(|m| m.role())
        .filter(|r| r.moderates())
    else {
        return back_to(&back, "error", "You can't manage this group.");
    };
    let Some(target) = repo::membership(&state.db, &g.id, &member).await else {
        return back_to(&back, "error", "That person isn't in the group.");
    };
    if target.role == "owner" || member == me.member_id {
        return back_to(&back, "error", "You can't change that.");
    }
    // Moderators handle requests and members; only admins change roles or act on other staff.
    let target_is_staff = target.role().moderates();
    if (target_is_staff || matches!(f.action.as_str(), "moderator" | "admin" | "member")) && !my_role.manages() {
        return back_to(&back, "error", "Only the group's admins can do that.");
    }
    let r = match f.action.as_str() {
        "approve" if target.status == "pending" => {
            let r = repo::set_membership(&state.db, &g.id, &member, "member", "active").await;
            repo::notify(&state.db, &member, Some(&me.member_id), "group_approved", None, Some(&g.id), None).await;
            r
        }
        "deny" | "remove" => repo::leave_group(&state.db, &g.id, &member).await,
        "ban" => repo::set_membership(&state.db, &g.id, &member, "member", "banned").await,
        "unban" => repo::leave_group(&state.db, &g.id, &member).await,
        "moderator" | "admin" | "member" if target.active() => {
            repo::set_membership(&state.db, &g.id, &member, &f.action, "active").await
        }
        _ => return back_to(&back, "error", "Unknown action."),
    };
    match r {
        Ok(()) => back_to(&back, "ok", "Done."),
        Err(_) => back_to(&back, "error", "That did not work."),
    }
}

// ---------------------------------------------------------------------------
// messages
// ---------------------------------------------------------------------------

async fn messages_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}messages/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(me) = c.me.clone() else { return Redirect::to(&link("/community/join/")).into_response() };
    if !c.s.messaging {
        return back_to(BASE, "error", "Private messages are switched off.");
    }
    let threads = repo::threads(&state.db, &me.member_id).await;
    let ids: Vec<String> = threads.iter().flat_map(|t| t.others.clone()).collect();
    let ps = repo::profiles_by_ids(&state.db, &ids).await;
    let now = Utc::now();
    let rows: String = threads.iter().map(|t| {
        let first = t.others.first().and_then(|o| ps.get(o));
        let names: Vec<String> = t.others.iter().filter_map(|o| ps.get(o).map(|p| p.display_name.clone())).collect();
        format!(
            r#"<a class="vc-thread{u}" href="{h}">{av}<span class="vc-thread-body"><b>{n}</b><span>{me_pre}{snip}</span></span><small>{ago}</small></a>"#,
            u = if t.unread { " is-unread" } else { "" },
            h = link(&format!("/community/messages/{}/", t.id)),
            av = avatar(first, "md"),
            n = esc(&if names.is_empty() { "Former member".into() } else { names.join(", ") }),
            me_pre = if t.last_from == me.member_id { "You: " } else { "" },
            snip = esc(&t.last_body.chars().take(90).collect::<String>()),
            ago = esc(&repo::parse_time(&t.last_at).map(|d| rules::ago(d, now)).unwrap_or_default()),
        )
    }).collect();
    let main = format!(
        r#"<header class="vc-hero vc-hero-row"><div><h1>Messages</h1></div><a class="vc-btn" href="{n}">New message</a></header><section class="vc-card vc-list">{rows}</section>"#,
        n = link("/community/messages/new/"),
        rows = if rows.is_empty() {
            r#"<div class="vc-empty"><b>No conversations yet.</b><p>Message someone from their profile.</p></div>"#
                .to_string()
        } else {
            rows
        },
    );
    framed(&state, &headers, &path, "Messages", &c, "messages", &main, "", serde_json::Map::new()).await
}

async fn message_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}messages/new/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if c.me.is_none() {
        return Redirect::to(&link("/community/join/")).into_response();
    }
    let to = q.get("to").map(|h| rules::normalize_handle(h)).unwrap_or_default();
    // Writing to someone you already talk to opens that conversation.
    if let (Some(me), false) = (&c.me, to.is_empty()) {
        if let Some(p) = repo::profile_by_handle(&state.db, &to).await {
            if let Some(t) = repo::direct_thread(&state.db, &me.member_id, &p.member_id).await {
                if repo::is_participant(&state.db, &t, &me.member_id).await {
                    return Redirect::to(&link(&format!("/community/messages/{t}/"))).into_response();
                }
            }
        }
    }
    let main = format!(
        r#"<a class="vc-back" href="{b}">← Messages</a><form class="vc-card vc-form" method="post" action="{a}"><h1>New message</h1>
<label class="vc-field"><span>To</span><span class="vc-handle-input"><b>@</b><input name="to" value="{to}" required maxlength="30" placeholder="handle"></span></label>
<label class="vc-field"><span>Message</span><textarea name="body" rows="5" required maxlength="{max}" data-autogrow></textarea></label><button class="vc-btn" type="submit">Send</button></form>"#,
        b = link("/community/messages/"),
        a = link(&path),
        to = esc(&to),
        max = rules::MAX_MESSAGE,
    );
    framed(&state, &headers, &path, "New message", &c, "messages", &main, "", serde_json::Map::new()).await
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct MessageForm {
    to: String,
    body: String,
}

async fn message_send(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<MessageForm>) -> Response {
    let back = "/community/messages/new/";
    let (_, me) = match actor(&state, &headers, back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let to = rules::normalize_handle(&f.to);
    let Some(p) = repo::profile_by_handle(&state.db, &to).await else {
        return back_to(&format!("{back}?to={to}"), "error", "Nobody in the community has that handle.");
    };
    if rate_limited(&state, "message", &me.member_id).await {
        return back_to(
            &format!("{back}?to={to}"),
            "error",
            "You're sending messages very quickly — please wait a few minutes.",
        );
    }
    match vuuut_api::community::send_message(&state, &me, &p, &f.body).await {
        Ok(t) => Redirect::to(&link(&format!("/community/messages/{t}/"))).into_response(),
        Err(m) => back_to(&format!("{back}?to={to}"), "error", &m),
    }
}

async fn thread_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}messages/{id}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(me) = c.me.clone() else { return Redirect::to(&link("/community/join/")).into_response() };
    if !vuuut_core::ids::is_objectid(&id) || !repo::is_participant(&state.db, &id, &me.member_id).await {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    }
    repo::mark_read(&state.db, &id, &me.member_id).await;
    let msgs = repo::messages(&state.db, &id).await;
    let members = repo::thread_member_ids(&state.db, &id).await;
    let ps = repo::profiles_by_ids(&state.db, &members).await;
    let others: Vec<&repo::Profile> =
        members.iter().filter(|m| **m != me.member_id).filter_map(|m| ps.get(m)).collect();
    let mut handles: Vec<String> = msgs.iter().flat_map(|m| rules::mentions(&m.body)).collect();
    handles.dedup();
    let known = repo::existing_handles(&state.db, &handles).await;
    let now = Utc::now();
    let bubbles: String = msgs.iter().map(|m| {
        let mine = m.member_id == me.member_id;
        let a = ps.get(&m.member_id);
        format!(
            r#"<div class="vc-msg{cls}">{av}<div><div class="vc-msg-bubble vc-text">{t}</div><small>{ago}</small></div></div>"#,
            cls = if mine { " is-mine" } else { "" },
            av = if mine { String::new() } else { avatar(a, "sm") },
            t = rules::render_body(&m.body, |h| known.contains(h), member_url, tag_url),
            ago = esc(&repo::parse_time(&m.created_at).map(|d| rules::ago(d, now)).unwrap_or_default()),
        )
    }).collect();
    let can_reply = c.s.messaging && me.active() && others.iter().all(|o| o.active());
    let title = others.iter().map(|o| o.display_name.clone()).collect::<Vec<_>>().join(", ");
    let main = format!(
        r#"<a class="vc-back" href="{b}">← Messages</a><section class="vc-card vc-thread-view"><header class="vc-thread-head">{av}<div><b>{t}</b><small>{h}</small></div>
<form method="post" action="{leave}" data-confirm="Delete this conversation?|It disappears from your messages; the other person keeps their copy."><button class="vc-btn vc-btn-sm vc-btn-ghost" type="submit">Delete</button></form></header>
<div class="vc-msgs" data-scroll-bottom>{bubbles}</div>{form}</section>"#,
        b = link("/community/messages/"),
        av = avatar(others.first().copied(), "md"),
        t = esc(if title.is_empty() { "Former member" } else { &title }),
        h = others
            .iter()
            .map(|o| format!(r#"<a href="{}">@{}</a>"#, member_url(&o.handle), esc(&o.handle)))
            .collect::<Vec<_>>()
            .join(" "),
        leave = link(&format!("/community/messages/{id}/leave/")),
        form = if can_reply {
            format!(
                r#"<form class="vc-msg-form" method="post" action="{}"><textarea name="body" rows="1" required maxlength="{}" placeholder="Write a message…" data-autogrow data-submit-on-enter></textarea><button class="vc-btn" type="submit">Send</button></form>"#,
                link(&path),
                rules::MAX_MESSAGE
            )
        } else {
            r#"<p class="vc-muted vc-center">You can't reply in this conversation.</p>"#.to_string()
        },
    );
    framed(&state, &headers, &path, "Messages", &c, "messages", &main, "", serde_json::Map::new()).await
}

async fn thread_reply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<MessageForm>,
) -> Response {
    let back = format!("/community/messages/{id}/");
    let (_, me) = match actor(&state, &headers, &back).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    if !vuuut_core::ids::is_objectid(&id) {
        return back_to("/community/messages/", "error", "That conversation could not be found.");
    }
    if rate_limited(&state, "message", &me.member_id).await {
        return back_to(&back, "error", "You're sending messages very quickly — please wait a few minutes.");
    }
    match vuuut_api::community::reply(&state, &me, &id, &f.body).await {
        Ok(()) => Redirect::to(&format!("{}#end", link(&back))).into_response(),
        Err(m) => back_to(&back, "error", &m),
    }
}

async fn thread_leave(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let (_, me) = match actor(&state, &headers, "/community/messages/").await {
        Ok(x) => x,
        Err(r) => return r,
    };
    if vuuut_core::ids::is_objectid(&id) && repo::is_participant(&state.db, &id, &me.member_id).await {
        let _ = repo::leave_thread(&state.db, &id, &me.member_id).await;
    }
    back_to("/community/messages/", "ok", "Conversation deleted.")
}

// ---------------------------------------------------------------------------
// notifications
// ---------------------------------------------------------------------------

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
    let Some(me) = c.me.clone() else { return Redirect::to(&link("/community/join/")).into_response() };
    let list: Vec<repo::Notification> =
        repo::notifications(&state.db, &me.member_id, 100).await.into_iter().filter(|n| n.kind != "message").collect();
    let actors: Vec<String> = list.iter().filter_map(|n| n.actor_id.clone()).collect();
    let ps = repo::profiles_by_ids(&state.db, &actors).await;
    let mut groups: HashMap<String, repo::Group> = HashMap::new();
    for g in list.iter().filter_map(|n| n.group_id.clone()) {
        if let std::collections::hash_map::Entry::Vacant(e) = groups.entry(g) {
            if let Some(found) = repo::find_group(&state.db, e.key()).await {
                e.insert(found);
            }
        }
    }
    let now = Utc::now();
    let rows: String = list.iter().map(|n| {
        let a = n.actor_id.as_ref().and_then(|x| ps.get(x));
        let g = n.group_id.as_ref().and_then(|x| groups.get(x));
        let href = match (n.kind.as_str(), &n.post_id, g, a) {
            (_, Some(p), _, _) => link(&format!("/community/p/{p}/")),
            ("group_request", _, Some(g), _) => link(&format!("/community/groups/{}/?tab=manage", g.slug)),
            (_, _, Some(g), _) => link(&format!("/community/groups/{}/", g.slug)),
            (_, _, _, Some(a)) => member_url(&a.handle),
            _ => link(BASE),
        };
        format!(
            r#"<a class="vc-note{u}" href="{href}">{av}<span><b>{who}</b> {what}{grp}<small>{ago}</small></span></a>"#,
            u = if n.read_at.is_none() { " is-unread" } else { "" },
            av = avatar(a, "md"),
            who = esc(a.map(|p| p.display_name.as_str()).unwrap_or("Someone")),
            what = esc(rules::notification_text(&n.kind)),
            grp = g.map(|g| format!(" <em>{}</em>", esc(&g.name))).unwrap_or_default(),
            ago = esc(&repo::parse_time(&n.created_at).map(|d| rules::ago(d, now)).unwrap_or_default()),
        )
    }).collect();
    repo::mark_notifications_read(&state.db, &me.member_id).await;
    let main = format!(
        r#"<header class="vc-hero"><h1>Notifications</h1></header><section class="vc-card vc-list">{}</section>"#,
        if rows.is_empty() { r#"<div class="vc-empty"><b>You're all caught up.</b></div>"#.to_string() } else { rows }
    );
    let mut c = c;
    c.unread_notes = 0;
    framed(&state, &headers, &path, "Notifications", &c, "notifications", &main, "", serde_json::Map::new()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_avatar_and_a_name_escape_what_members_typed() {
        let p = repo::Profile {
            handle: "ada".into(),
            display_name: "<b>Ada</b>".into(),
            avatar: "\"><script>".into(),
            ..Default::default()
        };
        assert!(!avatar(Some(&p), "md").contains("<script>"));
        assert!(name_link(Some(&p)).contains("&lt;b&gt;Ada"));
        let g = repo::Group {
            name: "<i>x</i>".into(),
            slug: "x".into(),
            tint: "red\"".into(),
            description: "<img src=x>".into(),
            ..Default::default()
        };
        let card = group_card(&g);
        assert!(!card.contains("<img src=x>") && !card.contains("<i>x</i>") && card.contains("red&quot;"));
    }
}
