//! Apps → Docs & Updates: the admin screens.
//!
//! The rules are [`vuuut_core::docs`], the queries [`vuuut_db::repos::docs`],
//! Markdown in and out `vuuut_api::docs`, the public pages `vuuut_front::docs`.
//! Here:
//!
//! * **Overview** (`/vuuut/docs/`) — each space, what readers find helpful and
//!   not, and what they searched for and did not find.
//! * **Documentation**, **Helpdesk**, **Updates** (`docs/articles.rs`) — the
//!   three kinds of content. The first two are arranged in sections by
//!   dragging; updates go by date. Each article is written in Veditor.
//! * **Feedback** and **Searches** (`docs/readers.rs`).
//! * **Spaces** (`docs/spaces.rs`) — where each lives and who may read it, and
//!   Markdown import and export.
//! * **Settings** (`docs/settings.rs`).
//!
//! Editors write and read feedback; spaces, imports and settings are for
//! administrators. Every write is origin-checked. Bodies go through the same
//! renderer as posts; everything else is rebuilt by `vuuut_core::docs`.

use super::*;
use vuuut_core::docs::{self as rules, Space};
use vuuut_db::repos::docs::{self as repo, Article, Section};

mod articles;
mod readers;
mod sample;
mod settings;
mod spaces;
pub(crate) use articles::*;
pub(crate) use readers::*;
pub(crate) use sample::sample_load;
pub use sample::seed_sample_docs;
pub(crate) use settings::*;
pub(crate) use spaces::*;

pub(crate) const BASE: &str = "/vuuut/docs/";

async fn guard(state: &AppState, headers: &HeaderMap, role: Role, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, role).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    crate::tools::tool_flash(path, kind, message)
}

fn is_id(v: &str) -> bool {
    vuuut_core::ids::is_objectid(v)
}

fn screen(actor: &Actor, title: &str, body: String) -> Response {
    let script = format!(r#"<script src="{ASSETS}/docs-admin.js?v={}" defer></script>"#, script_hash());
    page_for_role(actor.role, title, "tools", Some(&actor.user), &format!("{body}{script}"), true).into_response()
}

fn script_hash() -> &'static str {
    static V: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../assets/docs-admin.js")));
    &V
}

/// Where a kind's content is listed: `/vuuut/docs/documentation/` and so on.
pub(crate) fn kind_home(kind: &str) -> &'static str {
    match kind {
        "help" => "/vuuut/docs/helpdesk/",
        "updates" => "/vuuut/docs/updates/",
        _ => "/vuuut/docs/documentation/",
    }
}

/// The kind an address names.
fn kind_at(word: &str) -> Option<&'static str> {
    match word {
        "documentation" => Some("guide"),
        "helpdesk" => Some("help"),
        "updates" => Some("updates"),
        _ => None,
    }
}

fn article_href(s: &Space, id: &str) -> String {
    format!("{}{id}/", kind_home(&s.kind))
}

/// Every space. A site with none gets one of each kind to write in; they show
/// nowhere until the app is switched on.
pub(crate) async fn all_spaces(state: &AppState) -> Vec<Space> {
    let list = repo::spaces(&state.db).await;
    if !list.is_empty() {
        return list;
    }
    for k in rules::KINDS {
        if let Err(e) = repo::save_space(&state.db, &rules::first_space(k.0)).await {
            tracing::error!("docs: creating the {} space failed: {}", k.1, e.message());
        }
    }
    repo::spaces(&state.db).await
}

fn input(name: &str, label: &str, value: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

fn select(name: &str, label: &str, options: &[(String, String)], current: &str) -> String {
    let opts: String = options
        .iter()
        .map(|(v, l)| {
            format!(r#"<option value="{}"{}>{}</option>"#, esc(v), if v == current { " selected" } else { "" }, esc(l))
        })
        .collect();
    format!(
        r#"<label class="field fixed"><select name="{name}">{opts}</select><span>{}</span>{SELECT_CARET}</label>"#,
        esc(label)
    )
}

fn switch(name: &str, on: bool) -> String {
    format!(
        r#"<label class="switch"><input type="checkbox" name="{name}" value="1"{}><span class="track"><span class="thumb"></span></span></label>"#,
        if on { " checked" } else { "" }
    )
}

fn row(icon: &str, tint: &str, title: &str, detail: &str, control: &str) -> String {
    format!(
        r#"<div class="row" style="align-items:center"><span class="ic tint-{tint}">{}</span><div class="body"><span class="title">{}</span><span class="detail">{}</span></div><div class="trailing dr-control">{control}</div></div>"#,
        svg(icon),
        esc(title),
        esc(detail),
    )
}

fn tile(label: &str, value: &str, detail: &str, href: &str, icon: &str, tint: &str) -> String {
    format!(
        r#"<a class="card padded dr-tile" href="{href}"><span class="ic tint-{tint}">{}</span><span class="dr-tile-value">{}</span><span class="dr-tile-label">{}</span><span class="dr-tile-detail">{}</span></a>"#,
        svg(icon),
        esc(value),
        esc(label),
        esc(detail),
    )
}

/// "1 page", "12 pages".
fn counted(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// "22 December 2026".
fn day(stored: &str) -> String {
    vuuut_core::notices::human_date(stored.get(..10).unwrap_or(""))
}

/// The line at the top of a screen while the app is off.
fn off_note(state: &AppState, actor: &Actor) -> String {
    if vuuut_api::docs::settings(state).enabled {
        return String::new();
    }
    format!(
        r#"<div class="banner info rise" style="--i:1">{}<span class="msg">Docs &amp; Updates is off, so none of this is on the site yet. {}</span></div>"#,
        svg("lock"),
        if actor.role.is_admin() {
            r#"Turn it on in <a href="/vuuut/docs/settings/">Settings</a>."#
        } else {
            "An administrator can turn it on."
        }
    )
}

/// Yes and no answers as one figure.
fn helpful(a: &Article) -> String {
    match rules::helpful_percent(a.helpful, a.unhelpful) {
        Some(p) => format!("{p}% of {}", a.helpful + a.unhelpful),
        None => "—".into(),
    }
}

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------

pub(crate) async fn docs_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let on = vuuut_api::docs::settings(&state).enabled;
    let spaces = all_spaces(&state).await;
    let all = repo::articles(&state.db, None).await;
    let waiting = repo::feedback_count(&state.db).await;
    let searched = repo::searched(&state.db, 30).await;
    let live = all.iter().filter(|a| a.is_published()).count();
    let (yes, no) = all.iter().fold((0, 0), |(y, n), a| (y + a.helpful, n + a.unhelpful));
    let views: i64 = all.iter().map(|a| a.views).sum();

    let cards: String = spaces
        .iter()
        .map(|s| {
            let k = rules::kind(&s.kind);
            let mine: Vec<&Article> = all.iter().filter(|a| a.space_id == s.id).collect();
            let drafts = mine.iter().filter(|a| !a.is_published()).count();
            let count = counted(mine.len() - drafts, k.2);
            let state_line = match (on && s.visible, drafts) {
                (_, d) if d > 0 => format!("{count} published, {}", counted(d, "draft")),
                (true, _) => format!("{count} published"),
                (false, _) => count,
            };
            format!(
                r#"<article class="card padded dc-space"><span class="ic tint-blue">{ic}</span><div><h2><a href="{home}?space={id}">{name}</a></h2><p class="muted">{line}<br>{addr}</p></div><a class="btn tonal small" href="{home}new/?space={id}">{add} New {one}</a></article>"#,
                ic = svg(kind_icon(&s.kind)),
                home = kind_home(&s.kind),
                id = esc(&s.id),
                name = esc(&s.name),
                line = esc(&state_line),
                addr = if on && s.visible {
                    format!(r#"<a class="dc-addr" href="{}" target="_blank" rel="noopener">/{}/</a>"#, esc(&s.link("")), esc(&s.path))
                } else {
                    format!("/{}/, not on the site", esc(&s.path))
                },
                add = svg("add"),
                one = k.2,
            )
        })
        .collect();

    let line = |a: &Article, right: String| -> String {
        let Some(s) = spaces.iter().find(|s| s.id == a.space_id) else { return String::new() };
        format!(
            r#"<div class="row"><div class="body"><span class="title"><a href="{}">{}</a></span><span class="detail">{}</span></div><div class="trailing muted">{right}</div></div>"#,
            article_href(s, &a.id),
            esc(&a.title),
            esc(&s.name),
        )
    };
    let mut poor: Vec<&Article> = all.iter().filter(|a| a.unhelpful > 0 && a.unhelpful >= a.helpful).collect();
    poor.sort_by(|a, b| b.unhelpful.cmp(&a.unhelpful));
    let mut read: Vec<&Article> = all.iter().filter(|a| a.views > 0).collect();
    read.sort_by(|a, b| b.views.cmp(&a.views));
    let missing: Vec<_> = searched.iter().filter(|s| s.results == 0).take(6).collect();
    let list = |title: &str, rows: String, empty: &str, more: &str| {
        format!(
            r#"<section><div class="section">{title}</div><div class="card rows">{}</div>{more}</section>"#,
            if rows.is_empty() { format!(r#"<p class="muted dc-none">{empty}</p>"#) } else { rows }
        )
    };
    let body = format!(
        r#"{head}{banner}{off}<div class="dc-spaces rise" style="--i:1">{cards}</div>
<div class="dr-tiles rise" style="--i:2">{t1}{t2}{t3}{t4}</div>
<div class="dc-cols rise" style="--i:3">{l1}{l2}{l3}</div>"#,
        head = crate::tools::tool_head("docs", None, ""),
        banner = flash_banner(&q),
        off = off_note(&state, &actor),
        t1 = tile("Published", &live.to_string(), &counted(all.len() - live, "draft"), kind_home("guide"), "notes", "blue"),
        t2 = tile("Views", &views.to_string(), "of every page, so far", kind_home("guide"), "eye", "teal"),
        t3 = tile(
            "Found helpful",
            &rules::helpful_percent(yes, no).map(|p| format!("{p}%")).unwrap_or_else(|| "—".into()),
            &if yes + no == 0 { "nobody has answered yet".to_string() } else { format!("of {} answers", yes + no) },
            "/vuuut/docs/feedback/",
            "check",
            "green"
        ),
        t4 = tile("New feedback", &waiting.to_string(), "written by readers", "/vuuut/docs/feedback/", "comment", "amber"),
        l1 = list(
            "Pages to improve",
            poor.iter().take(6).map(|a| line(a, format!("{} not helpful", a.unhelpful))).collect(),
            "Pages that readers mark as not helpful are listed here.",
            ""
        ),
        l2 = list(
            "Searched for and not found",
            missing
                .iter()
                .map(|m| format!(
                    r#"<div class="row"><div class="body"><span class="title">{}</span></div><div class="trailing muted">{}</div></div>"#,
                    esc(&m.query),
                    counted(m.times as usize, "time")
                ))
                .collect(),
            "Words that readers search for without finding a page are listed here.",
            r#"<a class="btn text small" href="/vuuut/docs/searches/">All searches</a>"#
        ),
        l3 = list(
            "Read the most",
            read.iter().take(6).map(|a| line(a, counted(a.views as usize, "view"))).collect(),
            "Nobody has read a page yet.",
            ""
        ),
    );
    screen(&actor, "Docs & Updates", body)
}

pub(crate) fn kind_icon(kind: &str) -> &'static str {
    match kind {
        "help" => "support",
        "updates" => "history",
        _ => "book",
    }
}

/// The Apps hub card's state.
pub(crate) async fn hub_state(state: &AppState) -> (bool, String) {
    let on = vuuut_api::docs::settings(state).enabled;
    // The card's link is drawn from what this reads.
    vuuut_api::docs::spaces(state).await;
    let live = repo::articles(&state.db, None).await.iter().filter(|a| a.is_published()).count();
    let waiting = repo::feedback_count(&state.db).await;
    let pages = counted(live, "page");
    (
        on,
        match (on, waiting) {
            (true, n) if n > 0 => format!("{pages}, {n} new feedback"),
            (true, _) => format!("Live, {pages}"),
            (false, _) => format!("Not public, {pages}"),
        },
    )
}
