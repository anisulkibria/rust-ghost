//! Tools → Notice board: the public boards. A site has as many as it needs —
//! Notices at `/notices/`, Tenders at `/tenders/`, Recruitment at
//! `/careers/recruitment/` — each answered here after [`addresses`] rewrites
//! its public address onto `/notice-boards/{board-id}/…`.
//!
//! * `/{board}/` — the board: search, category, year, file type and the
//!   archive, pinned notices first. **Every download is on the list**, so a
//!   visitor can take the PDF without opening the notice.
//! * `/{board}/{slug}/` — one notice: its details, body, downloads and more
//!   from the same category.
//! * `/{board}/download/{file}/{name}` — counts the download and sends the
//!   visitor to the file. A redirect, so the page cache never stores it.
//! * `/{board}/rss/` — the board's latest notices as RSS, files as enclosures.
//!
//! A theme takes over a board with `notices/{board}.hbs` or
//! `notices/index.hbs`, and its notices with `notices/{board}-notice.hbs` or
//! `notices/notice.hbs` (`{board}` is the address with `/` as `-`). They get
//! `notice_board`, `notices` (or `notice` and `related`) as JSON
//! (`vuuut_db::repos::notices::*_json`). Without them the board is drawn
//! here, inside the theme's layout, with its own stylesheet (`vn-`).

use crate::routes::render_virtual_page_as;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::get,
    Router,
};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use vuuut_api::AppState;
use vuuut_core::notices::{self as rules, Board, Filters};
use vuuut_db::repos::notices as repo;

static CSS: &str = include_str!("../assets/notices.css");

fn css_version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in CSS.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        format!("{h:x}")
    });
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/notice-boards/assets/{v}/notices.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/notices.css"),
                )
                    .into_response()
            }),
        )
        .route("/notice-boards/{board}/", get(board))
        .route("/notice-boards/{board}/rss/", get(rss))
        .route("/notice-boards/{board}/download/{id}/{name}", get(download))
        .route("/notice-boards/{board}/{slug}/", get(notice_page))
}

/// Every board, read again only when content has changed (every board,
/// notice and file write bumps `content::generation`). Kept per site — one
/// process can serve several (tenants, tests) — keyed on the site's settings
/// cache, which the entry holds on to so its address is never reused.
pub async fn boards(state: &AppState) -> Arc<Vec<Board>> {
    type Entry = (u64, Arc<vuuut_db::SettingsCache>, Arc<Vec<Board>>);
    static CACHE: std::sync::LazyLock<tokio::sync::RwLock<HashMap<usize, Entry>>> =
        std::sync::LazyLock::new(Default::default);
    let site = Arc::as_ptr(&state.settings) as usize;
    let generation = vuuut_db::content::generation();
    if let Some((g, _, list)) = CACHE.read().await.get(&site) {
        if *g == generation {
            return list.clone();
        }
    }
    let fresh = Arc::new(repo::boards(&state.db).await);
    CACHE.write().await.insert(site, (generation, state.settings.clone(), fresh.clone()));
    fresh
}

/// Answers each board's public address: `/tenders/x/` is served by
/// `/notice-boards/{id}/x/`, and `/tenders` gains its slash.
pub(crate) async fn addresses(
    State(state): State<AppState>,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let path = req.uri().path().to_string();
    if !path.starts_with(rules::INTERNAL) && !path.starts_with("/content/") && !path.starts_with("/assets/") {
        let all = boards(&state).await;
        if let Some((b, rest)) = rules::match_board(&all, &path) {
            let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
            if rest.is_empty() && !path.ends_with('/') {
                return Redirect::permanent(&format!("{}{query}", b.link(""))).into_response();
            }
            if let Ok(uri) = format!("{}/{}/{rest}{query}", rules::INTERNAL, b.id).parse::<axum::http::Uri>() {
                *req.uri_mut() = uri;
            }
        }
    }
    next.run(req).await
}

/// A visible board by id.
async fn find_board(state: &AppState, id: &str) -> Option<Board> {
    boards(state).await.iter().find(|b| b.id == id && b.visible).cloned()
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

async fn not_found(state: &AppState, headers: &HeaderMap, path: &str) -> Response {
    crate::render::error_page(state, StatusCode::NOT_FOUND, path, headers.clone()).await
}

async fn theme_templates(state: &AppState, names: &[&str]) -> Vec<String> {
    let theme = state.theme.read().await.clone();
    names.iter().filter(|n| theme.has_template(n)).map(|n| n.to_string()).collect()
}

fn assets() -> String {
    format!(
        r#"<link rel="stylesheet" href="{}">"#,
        vuuut_core::url::base(&format!("{}/assets/{}/notices.css", rules::INTERNAL, css_version()))
    )
}

// ---------------------------------------------------------------------------
// the markup
// ---------------------------------------------------------------------------

/// A small file glyph with the family's colour and the extension on it.
fn file_icon(ext: &str, family: &str) -> String {
    format!(
        r#"<span class="vn-ficon vn-f-{family}" aria-hidden="true"><svg viewBox="0 0 24 28"><path d="M3 2.5A1.5 1.5 0 0 1 4.5 1H15l6 6v18.5a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 25.5z"/><path class="fold" d="M15 1v4.5A1.5 1.5 0 0 0 16.5 7H21"/></svg><b>{}</b></span>"#,
        esc(&ext.to_ascii_uppercase().chars().take(4).collect::<String>())
    )
}

const DOWNLOAD: &str = r#"<svg class="vn-dl" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v11m0 0-4.5-4.5M12 15l4.5-4.5M5 19h14"/></svg>"#;

fn file_link(f: &serde_json::Value, big: bool) -> String {
    let s = |k: &str| f[k].as_str().unwrap_or("").to_string();
    let count = f["downloads"]
        .as_i64()
        .map(|n| format!(" · {n} {}", if n == 1 { "download" } else { "downloads" }))
        .unwrap_or_default();
    format!(
        r#"<a class="vn-file{big}" href="{url}" download title="Download {name}">{icon}<span class="vn-file-text"><span class="vn-file-name">{name}</span><small>{label} · {size}{count}</small></span>{DOWNLOAD}</a>"#,
        big = if big { " vn-file-lg" } else { "" },
        url = esc(&s("url")),
        icon = file_icon(&s("ext"), &s("type")),
        name = esc(&s("name")),
        label = esc(&s("type_label")),
        size = esc(&s("size_label")),
    )
}

fn badges(n: &serde_json::Value) -> String {
    let mut out = String::new();
    if n["pinned"].as_bool() == Some(true) {
        out.push_str(r#"<span class="vn-badge vn-pinned"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 3h6l-1 6 4 4H6l4-4zM12 13v8"/></svg>Pinned</span>"#);
    }
    if n["urgent"].as_bool() == Some(true) {
        out.push_str(r#"<span class="vn-badge vn-urgent">Urgent</span>"#);
    } else if n["important"].as_bool() == Some(true) {
        out.push_str(r#"<span class="vn-badge vn-important">Important</span>"#);
    }
    if n["new"].as_bool() == Some(true) && n["archived"].as_bool() != Some(true) {
        out.push_str(r#"<span class="vn-badge vn-new">New</span>"#);
    }
    if n["archived"].as_bool() == Some(true) {
        out.push_str(r#"<span class="vn-badge">Archived</span>"#);
    }
    out
}

fn category_chip(n: &serde_json::Value) -> String {
    match n["category"].as_object() {
        Some(c) => format!(
            r#"<a class="vn-cat vn-t-{}" href="{}">{}</a>"#,
            esc(c.get("tint").and_then(|v| v.as_str()).unwrap_or("blue")),
            esc(c.get("url").and_then(|v| v.as_str()).unwrap_or("#")),
            esc(c.get("name").and_then(|v| v.as_str()).unwrap_or(""))
        ),
        None => String::new(),
    }
}

fn meta_line(n: &serde_json::Value) -> String {
    let mut bits = Vec::new();
    for (k, label) in [("reference", "Ref."), ("issued_by", ""), ("audience", "For")] {
        let v = n[k].as_str().unwrap_or("");
        if !v.is_empty() {
            bits.push(if label.is_empty() { esc(v) } else { format!("{label} {}", esc(v)) });
        }
    }
    // An open deadline on the list itself, so a tender's closing date is
    // seen without opening it ("Closes 12 January 2027").
    let caption = n["expires_caption"].as_str().unwrap_or("");
    if !caption.is_empty() && n["archived"].as_bool() != Some(true) {
        bits.push(format!(
            r#"<span class="vn-deadline">{} {}</span>"#,
            esc(caption),
            esc(n["expires_label"].as_str().unwrap_or(""))
        ));
    }
    if bits.is_empty() {
        String::new()
    } else {
        format!(r#"<p class="vn-meta">{}</p>"#, bits.join(r#"<span aria-hidden="true">·</span>"#))
    }
}

fn row(n: &serde_json::Value) -> String {
    let s = |k: &str| n[k].as_str().unwrap_or("").to_string();
    let files: String =
        n["files"].as_array().map(|fs| fs.iter().map(|f| file_link(f, false)).collect()).unwrap_or_default();
    format!(
        r#"<article class="vn-row{urgent}"><time class="vn-date" datetime="{date}"><b>{day}</b><span>{month} {year}</span></time>
<div class="vn-row-main"><div class="vn-tags">{cat}{badges}</div><h2><a href="{url}">{title}</a></h2>{meta}{summary}{files}</div></article>"#,
        urgent = if n["urgent"].as_bool() == Some(true) {
            " is-urgent"
        } else if n["pinned"].as_bool() == Some(true) {
            " is-pinned"
        } else {
            ""
        },
        date = esc(&s("date")),
        day = esc(&s("day")),
        month = esc(&s("month")),
        year = esc(&s("year")),
        cat = category_chip(n),
        badges = badges(n),
        url = esc(&s("url")),
        title = esc(&s("title")),
        meta = meta_line(n),
        summary = if s("summary").is_empty() {
            String::new()
        } else {
            format!(r#"<p class="vn-summary">{}</p>"#, esc(&s("summary")))
        },
        files = if files.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="vn-files" aria-label="Downloads">{files}</div>"#)
        },
    )
}

// ---------------------------------------------------------------------------
// the board
// ---------------------------------------------------------------------------

/// The board's own address (`/tenders/`), for error pages and the page context.
fn public_path(b: &Board, tail: &str) -> String {
    format!("/{}/{}", b.path, tail.trim_start_matches('/'))
}

async fn board(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(board_id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(b) = find_board(&state, &board_id).await else {
        return not_found(&state, &headers, &format!("{}/{board_id}/", rules::INTERNAL)).await;
    };
    let here_path = public_path(&b, "");
    let f = Filters::read(|k| q.get(k).cloned());
    let cats = repo::categories(&state.db, Some(&b.id)).await;
    let cat = if f.category.is_empty() { None } else { cats.iter().find(|c| c.slug == f.category) };
    if !f.category.is_empty() && cat.is_none() {
        return not_found(&state, &headers, &here_path).await;
    }
    let (list, total) = repo::public_page(&state.db, &b, &f, cat.map(|c| c.id.as_str())).await;
    let pages = ((total + b.per_page - 1) / b.per_page).max(1);
    if f.page > pages {
        return not_found(&state, &headers, &here_path).await;
    }
    let all_boards = boards(&state).await;
    let notices = repo::notices_json(&state.db, &all_boards, &list).await;
    let counts = repo::category_counts(&state.db).await;
    let years = repo::years(&state.db, &b.id).await;
    let here = b.link("");
    let page_url = |p: i64| format!("{here}{}", f.query(p));
    let mut board_data = repo::board_json(&b, Some(total));
    if let Some(o) = board_data.as_object_mut() {
        o.insert("title".into(), json!(b.name));
        o.insert("in_archive".into(), json!(f.archive));
        o.insert(
            "categories".into(),
            json!(cats
                .iter()
                .map(|c| {
                    let mut j = repo::category_json(&b, c, counts.get(&c.id).copied());
                    j["active"] = json!(cat.is_some_and(|x| x.id == c.id));
                    j
                })
                .collect::<Vec<_>>()),
        );
        o.insert("years".into(), json!(years));
        o.insert(
            "types".into(),
            json!(rules::FAMILIES.iter().map(|(k, l)| json!({"key": k, "label": l})).collect::<Vec<_>>()),
        );
        o.insert("filters".into(), json!({ "q": f.q, "category": f.category, "year": f.year, "type": f.kind, "archive": f.archive, "narrowed": f.narrowed() }));
        o.insert(
            "category".into(),
            cat.map(|c| repo::category_json(&b, c, counts.get(&c.id).copied())).unwrap_or(serde_json::Value::Null),
        );
        o.insert("total".into(), json!(total));
        o.insert("pagination".into(), json!({ "page": f.page, "pages": pages, "prev": if f.page > 1 { json!(page_url(f.page - 1)) } else { json!(null) }, "next": if f.page < pages { json!(page_url(f.page + 1)) } else { json!(null) } }));
        o.insert(
            "boards".into(),
            json!(all_boards
                .iter()
                .filter(|x| x.visible)
                .map(|x| {
                    let mut j = repo::board_json(x, None);
                    j["active"] = json!(x.id == b.id);
                    j
                })
                .collect::<Vec<_>>()),
        );
    }
    let title = cat.map(|c| format!("{} — {}", c.name, b.name)).unwrap_or_else(|| b.name.clone());
    let key_template = format!("notices/{}", b.key());
    let templates = theme_templates(&state, &[key_template.as_str(), "notices/index"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("notice_board".into(), board_data);
        data.insert("notices".into(), json!(notices));
        return render_virtual_page_as(
            &state,
            &headers,
            &here_path,
            &title,
            &b.intro,
            String::new(),
            None,
            false,
            &templates[..1],
            data,
            &["notices"],
        )
        .await;
    }

    // the board, drawn here
    let opt = |v: &str, l: &str, cur: &str| {
        format!(r#"<option value="{}"{}>{}</option>"#, esc(v), if v == cur { " selected" } else { "" }, esc(l))
    };
    let cat_opts: String = std::iter::once(opt("", "All categories", &f.category))
        .chain(cats.iter().map(|c| opt(&c.slug, &c.name, &f.category)))
        .collect();
    let year_opts: String =
        std::iter::once(opt("", "Any year", &f.year)).chain(years.iter().map(|y| opt(y, y, &f.year))).collect();
    let type_opts: String = std::iter::once(opt("", "Any notice", &f.kind))
        .chain(std::iter::once(opt("any", "With downloads", &f.kind)))
        .chain(rules::FAMILIES.iter().map(|(k, l)| opt(k, l, &f.kind)))
        .collect();
    let chips: String = if cats.is_empty() {
        String::new()
    } else {
        std::iter::once(format!(
            r#"<a class="vn-chip{}" href="{}">All</a>"#,
            if cat.is_none() { " on" } else { "" },
            esc(&format!("{here}{}", Filters { category: String::new(), page: 1, ..f.clone() }.query(1)))
        ))
        .chain(cats.iter().map(|c| {
            let on = cat.is_some_and(|x| x.id == c.id);
            format!(
                r#"<a class="vn-chip vn-t-{tint}{on}" href="{href}">{name}<span>{n}</span></a>"#,
                tint = esc(&c.tint),
                on = if on { " on" } else { "" },
                href = esc(&format!("{here}{}", Filters { category: c.slug.clone(), page: 1, ..f.clone() }.query(1))),
                name = esc(&c.name),
                n = counts.get(&c.id).copied().unwrap_or(0),
            )
        }))
        .collect()
    };
    let rows: String = notices.iter().map(row).collect();
    let empty = if f.narrowed() {
        format!(
            r#"<div class="vn-empty"><p>No notices match.</p><a class="vn-btn vn-btn-ghost" href="{}">Clear the filters</a></div>"#,
            esc(&format!("{here}{}", if f.archive { "?archive=1" } else { "" }))
        )
    } else if f.archive {
        r#"<div class="vn-empty"><p>The archive is empty.</p></div>"#.to_string()
    } else {
        r#"<div class="vn-empty"><p>No notices yet.</p></div>"#.to_string()
    };
    let pager = if pages > 1 {
        format!(
            r#"<nav class="vn-pager" aria-label="Pages">{}<span>Page {} of {}</span>{}</nav>"#,
            if f.page > 1 {
                format!(
                    r#"<a class="vn-btn vn-btn-ghost" rel="prev" href="{}">← Newer</a>"#,
                    esc(&page_url(f.page - 1))
                )
            } else {
                "<span></span>".into()
            },
            f.page,
            pages,
            if f.page < pages {
                format!(
                    r#"<a class="vn-btn vn-btn-ghost" rel="next" href="{}">Older →</a>"#,
                    esc(&page_url(f.page + 1))
                )
            } else {
                "<span></span>".into()
            },
        )
    } else {
        String::new()
    };
    // other boards on the site, as tabs
    let others: Vec<&Board> = all_boards.iter().filter(|x| x.visible).collect();
    let board_tabs = if others.len() > 1 {
        format!(
            r#"<nav class="vn-boards" aria-label="Boards">{}</nav>"#,
            others
                .iter()
                .map(|x| format!(
                    r#"<a href="{}"{}>{}</a>"#,
                    esc(&x.link("")),
                    if x.id == b.id { r#" class="on" aria-current="page""# } else { "" },
                    esc(&x.name)
                ))
                .collect::<String>()
        )
    } else {
        String::new()
    };
    let main = format!(
        r#"{css}<div class="vn">{board_tabs}
<header class="vn-head"><div><p class="vn-kicker">{kicker}</p><h1>{title}</h1>{intro}</div><a class="vn-rss" href="{rss}" title="Follow with RSS"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 19h.01M5 12a7 7 0 0 1 7 7M5 5a14 14 0 0 1 14 14"/></svg>RSS</a></header>
<form class="vn-search" method="get" action="{here}" role="search">{arch_input}<label class="vn-q"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg><input type="search" name="q" value="{q}" placeholder="Search notices, reference numbers…" aria-label="Search notices"></label>
<select name="category" aria-label="Category"{cat_hidden}>{cat_opts}</select><select name="year" aria-label="Year">{year_opts}</select><select name="type" aria-label="File type">{type_opts}</select><button class="vn-btn" type="submit">Search</button></form>
<nav class="vn-chips" aria-label="Categories">{chips}</nav>
<div class="vn-bar"><p>{count}</p>{archive_link}</div>
<div class="vn-list">{rows}</div>{pager}</div>"#,
        css = assets(),
        kicker = if f.archive { "Archive" } else { "Notices" },
        title = esc(&cat.map(|c| c.name.clone()).unwrap_or_else(|| b.name.clone())),
        intro = {
            let t = cat.map(|c| c.description.clone()).filter(|d| !d.is_empty()).unwrap_or_else(|| b.intro.clone());
            if t.is_empty() {
                String::new()
            } else {
                format!(r#"<p class="vn-intro">{}</p>"#, esc(&t))
            }
        },
        rss = esc(&b.link("rss/")),
        here = esc(&here),
        arch_input = if f.archive { r#"<input type="hidden" name="archive" value="1">"# } else { "" },
        q = esc(&f.q),
        cat_hidden = if cats.is_empty() { " hidden" } else { "" },
        count = if total == 1 { "1 notice".to_string() } else { format!("{total} notices") },
        archive_link = if !b.archive {
            String::new()
        } else if f.archive {
            format!(r#"<a class="vn-link" href="{}">← Current notices</a>"#, esc(&here))
        } else {
            format!(r#"<a class="vn-link" href="{}">Archive →</a>"#, esc(&format!("{here}?archive=1")))
        },
        rows = if rows.is_empty() { empty } else { rows },
    );
    render_virtual_page_as(
        &state,
        &headers,
        &here_path,
        &title,
        &b.intro,
        main,
        None,
        false,
        &[],
        serde_json::Map::new(),
        &["notices"],
    )
    .await
}

// ---------------------------------------------------------------------------
// one notice
// ---------------------------------------------------------------------------

async fn notice_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((board_id, slug)): Path<(String, String)>,
) -> Response {
    let Some(b) = find_board(&state, &board_id).await else {
        return not_found(&state, &headers, &format!("{}/{board_id}/{slug}/", rules::INTERNAL)).await;
    };
    let path = public_path(&b, &format!("{slug}/"));
    let Some(n) = repo::by_slug(&state.db, &slug).await.filter(|n| n.board_id == b.id && n.is_public(&b)) else {
        return not_found(&state, &headers, &path).await;
    };
    repo::count_view(&state.db, &n.id).await;
    let cats = repo::categories(&state.db, Some(&b.id)).await;
    let category = cats.iter().find(|c| c.id == n.category_id);
    let files = repo::files(&state.db, &n.id).await;
    let notice = repo::notice_json(&b, &n, &files, category);
    // more from the same category (or the board), live only
    let related_list: Vec<repo::Notice> = {
        let f = Filters { page: 1, ..Default::default() };
        let more = Board { per_page: 6, ..b.clone() };
        repo::public_page(&state.db, &more, &f, category.map(|c| c.id.as_str()))
            .await
            .0
            .into_iter()
            .filter(|x| x.id != n.id)
            .take(4)
            .collect()
    };
    let all_boards = boards(&state).await;
    let related = repo::notices_json(&state.db, &all_boards, &related_list).await;
    let key_template = format!("notices/{}-notice", b.key());
    let templates = theme_templates(&state, &[key_template.as_str(), "notices/notice"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        let mut bj = repo::board_json(&b, None);
        bj["title"] = json!(b.name);
        data.insert("notice_board".into(), bj);
        data.insert("notice".into(), notice);
        data.insert("related".into(), json!(related));
        return render_virtual_page_as(
            &state,
            &headers,
            &path,
            &n.title,
            &n.summary,
            String::new(),
            None,
            false,
            &templates[..1],
            data,
            &["notices"],
        )
        .await;
    }
    let st = |k: &str| notice[k].as_str().unwrap_or("").to_string();
    let mut facts = Vec::new();
    for (label, key) in [("Reference", "reference"), ("Issued by", "issued_by"), ("For", "audience")] {
        if !st(key).is_empty() {
            facts.push((label, esc(&st(key))));
        }
    }
    if !st("issued_on_label").is_empty() {
        facts.insert(0, ("Dated", esc(&st("issued_on_label"))));
    }
    facts.insert(0, ("Published", esc(&st("date_label"))));
    if !n.expires_on.is_empty() {
        facts.push((notice["expires_caption"].as_str().unwrap_or("Valid until"), esc(&st("expires_label"))));
    }
    let facts: String = facts.iter().map(|(l, v)| format!("<div><dt>{l}</dt><dd>{v}</dd></div>")).collect();
    let file_list: String =
        notice["files"].as_array().map(|fs| fs.iter().map(|f| file_link(f, true)).collect()).unwrap_or_default();
    let main = format!(
        r#"{css}<div class="vn vn-one"><a class="vn-link" href="{back}">← {board}</a>
<article class="vn-notice{urgent}"><div class="vn-tags">{cat}{badges}</div><h1>{title}</h1>{summary}
<dl class="vn-facts">{facts}</dl>
{downloads}<div class="vn-prose">{body}</div>
<div class="vn-actions"><button class="vn-btn vn-btn-ghost" type="button" onclick="window.print()">Print</button><button class="vn-btn vn-btn-ghost" type="button" onclick="navigator.clipboard&&navigator.clipboard.writeText(location.href).then(()=>{{this.textContent='Link copied'}})">Copy link</button></div></article>
{related}</div>"#,
        css = assets(),
        back = esc(&b.link("")),
        board = esc(&b.name),
        urgent = if n.priority == "urgent" { " is-urgent" } else { "" },
        cat = category_chip(&notice),
        badges = badges(&notice),
        title = esc(&n.title),
        summary =
            if n.summary.is_empty() { String::new() } else { format!(r#"<p class="vn-lede">{}</p>"#, esc(&n.summary)) },
        downloads = if file_list.is_empty() {
            String::new()
        } else {
            format!(
                r#"<section class="vn-downloads"><h2>Downloads <span>{}</span></h2><div class="vn-files-lg">{file_list}</div></section>"#,
                files.len()
            )
        },
        body = st("body_html"),
        related = if related.is_empty() {
            String::new()
        } else {
            format!(
                r#"<section class="vn-related"><h2>More notices</h2><div class="vn-list">{}</div></section>"#,
                related.iter().map(row).collect::<String>()
            )
        },
    );
    render_virtual_page_as(
        &state,
        &headers,
        &path,
        &n.title,
        &n.summary,
        main,
        None,
        false,
        &[],
        serde_json::Map::new(),
        &["notices"],
    )
    .await
}

// ---------------------------------------------------------------------------
// downloads and the feed
// ---------------------------------------------------------------------------

async fn download(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((board_id, id, _name)): Path<(String, String, String)>,
) -> Response {
    let missing = format!("{}/{board_id}/download/{id}/", rules::INTERNAL);
    let Some(b) = find_board(&state, &board_id).await else {
        return not_found(&state, &headers, &missing).await;
    };
    let Some(file) = (if vuuut_core::ids::is_objectid(&id) { repo::find_file(&state.db, &id).await } else { None })
    else {
        return not_found(&state, &headers, &missing).await;
    };
    // Only a file on a notice of this board that a visitor may see.
    if !repo::find(&state.db, &file.notice_id).await.is_some_and(|n| n.board_id == b.id && n.is_public(&b)) {
        return not_found(&state, &headers, &missing).await;
    }
    repo::count_download(&state.db, &file.id).await;
    let mut r = Redirect::to(&file.url).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store"));
    r
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

async fn rss(State(state): State<AppState>, headers: HeaderMap, Path(board_id): Path<String>) -> Response {
    let Some(b) = find_board(&state, &board_id).await else {
        return not_found(&state, &headers, &format!("{}/{board_id}/rss/", rules::INTERNAL)).await;
    };
    let site = state.site_url();
    let site = site.trim_end_matches('/');
    let abs = |u: &str| if u.starts_with("http") { u.to_string() } else { format!("{site}{u}") };
    let list = repo::latest(&state.db, &b, 30).await;
    let all_boards = boards(&state).await;
    let items = repo::notices_json(&state.db, &all_boards, &list).await;
    let body: String = items
        .iter()
        .zip(&list)
        .map(|(j, n)| {
            let date = chrono::NaiveDateTime::parse_from_str(&n.published_at, "%Y-%m-%d %H:%M:%S").map(|d| d.and_utc().to_rfc2822()).unwrap_or_default();
            let enclosure = j["files"].as_array().and_then(|f| f.first()).map(|f| format!(r#"<enclosure url="{}" length="{}" type="application/octet-stream"/>"#, xml(&abs(f["url"].as_str().unwrap_or(""))), f["size"].as_i64().unwrap_or(0))).unwrap_or_default();
            format!(
                "<item><title>{}</title><link>{}</link><guid isPermaLink=\"false\">{}</guid><pubDate>{date}</pubDate><description>{}</description>{enclosure}</item>",
                xml(&n.title),
                xml(&abs(j["url"].as_str().unwrap_or(""))),
                xml(&n.id),
                xml(&n.summary),
            )
        })
        .collect();
    let feed = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>{}</title><link>{}</link><description>{}</description>{body}</channel></rss>"#,
        xml(&b.name),
        xml(&abs(&b.link(""))),
        xml(&b.intro),
    );
    ([(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")], feed).into_response()
}
