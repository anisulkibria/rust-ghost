//! Apps → Docs & Updates: the public spaces. A site has as many as it needs —
//! Documentation at `/docs/`, a Helpdesk at `/helpdesk/`, Updates at
//! `/updates/` — each answered here after [`addresses`] rewrites its public
//! address onto `/doc-spaces/{space-id}/…`.
//!
//! * `/{space}/` — the front page: sections and their pages, or for an updates
//!   space everything that changed, newest first. `?q=` searches.
//! * `/{space}/search.json?q=` — the same search, for the box in the page.
//! * `/{space}/{slug}/` — one page; `/{space}/{slug}.md` is its Markdown.
//! * `/{space}/{slug}/feedback/` — "Was this helpful?", posted from the page.
//! * `/{space}/rss/` — an updates space as RSS.
//!
//! A space for members or paid members answers everybody else with its
//! introduction and a way to sign in, and is in no search, feed or sitemap.
//!
//! A theme takes over with `docs/index.hbs` and `docs/article.hbs`, a kind of
//! space with `docs/help.hbs`, `docs/help-article.hbs`, `docs/updates.hbs` and
//! `docs/updates-article.hbs`, or one space with `docs/{space}.hbs` and
//! `docs/{space}-article.hbs`. They get `doc_space`, `doc_sections`,
//! `doc_articles`, `doc_search`, `doc_updates`, and on a page `article`,
//! `doc_prev`, `doc_next` and `related` as JSON. Without them the pages are
//! drawn here inside the theme's layout, with their own stylesheet (`dh-`).

use crate::routes::render_virtual_page_as;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Json, Router,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;
use vuuut_api::brute::{self, Budget, ClientAddr};
use vuuut_api::docs::{self as api, Index};
use vuuut_api::AppState;
use vuuut_core::docs::{self as rules, Space};
use vuuut_db::repos::docs::{self as repo, Article, Section};

static CSS: &str = include_str!("../assets/docs.css");
static JS: &str = include_str!("../assets/docs.js");

/// Updates on one page.
const PER_PAGE: usize = 20;
/// Results on the search page, and in the box.
const RESULTS: usize = 40;
const QUICK_RESULTS: usize = 8;
/// One yes or no for a page from one address a day; the rest are thanked and
/// not counted.
const VOTE: Budget = Budget { free_retries: 1, min_wait: 86_400_000, max_wait: 86_400_000, lifetime: 86_400 };
/// Written answers from one address in an hour.
const COMMENTS: Budget = Budget { free_retries: 10, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 };

fn version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in CSS.bytes().chain(JS.bytes()) {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        format!("{h:x}")
    });
    &V
}

fn asset(body: std::borrow::Cow<'static, str>, mime: &'static str) -> Response {
    ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control())], body)
        .into_response()
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/doc-spaces/assets/{v}/docs.css",
            get(|| async { asset(vuuut_core::dev_asset!(CSS, "../assets/docs.css"), "text/css; charset=utf-8") }),
        )
        .route(
            "/doc-spaces/assets/{v}/docs.js",
            get(|| async { asset(vuuut_core::dev_asset!(JS, "../assets/docs.js"), "text/javascript; charset=utf-8") }),
        )
        .route("/doc-spaces/{space}/", get(home))
        .route("/doc-spaces/{space}/search.json", get(search_json))
        .route("/doc-spaces/{space}/rss/", get(rss))
        .route("/doc-spaces/{space}/{slug}", get(markdown))
        .route("/doc-spaces/{space}/{slug}/", get(article))
        .route("/doc-spaces/{space}/{slug}/feedback/", post(feedback))
}

/// Answers each space's public address: `/docs/menus/` is served by
/// `/doc-spaces/{id}/menus/`, and `/docs/menus` gains its slash.
pub(crate) async fn addresses(
    State(state): State<AppState>,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let path = req.uri().path().to_string();
    let skip = ["/content/", "/assets/", "/public/", rules::INTERNAL].iter().any(|p| path.starts_with(p));
    if !skip && api::settings(&state).enabled {
        let all = api::spaces(&state).await;
        if let Some((s, rest)) = rules::match_space(&all, &path) {
            let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
            let file = path.rsplit('/').next().is_some_and(|l| l.contains('.'));
            if !path.ends_with('/') && !file && matches!(*req.method(), Method::GET | Method::HEAD) {
                let to = if rest.is_empty() { s.link("") } else { s.link(&format!("{rest}/")) };
                return Redirect::permanent(&format!("{to}{query}")).into_response();
            }
            if let Ok(uri) = format!("{}/{}/{rest}{query}", rules::INTERNAL, s.id).parse::<axum::http::Uri>() {
                *req.uri_mut() = uri;
            }
        }
    }
    next.run(req).await
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// A field of theme JSON as text, escaped for the page.
fn st(j: &Value, k: &str) -> String {
    esc(j[k].as_str().unwrap_or(""))
}

async fn not_found(state: &AppState, headers: &HeaderMap, path: &str) -> Response {
    crate::render::error_page(state, StatusCode::NOT_FOUND, path, headers.clone()).await
}

/// A shown space by id.
async fn find_space(state: &AppState, id: &str) -> Option<Space> {
    api::shown(state).await.into_iter().find(|s| s.id == id)
}

/// Whether this reader may open the space.
async fn admitted(state: &AppState, headers: &HeaderMap, s: &Space) -> bool {
    if s.access == "public" {
        return true;
    }
    let member = crate::render::member_context(state, headers).await;
    s.admits(crate::render::member_status(&member).unwrap_or(""))
}

fn assets() -> String {
    let at = |f: &str| vuuut_core::url::base(&format!("{}/assets/{}/{f}", rules::INTERNAL, version()));
    format!(r#"<link rel="stylesheet" href="{}"><script src="{}" defer></script>"#, at("docs.css"), at("docs.js"))
}

/// The theme's template for a page of this space: the space's own, its kind's,
/// then the one for all.
async fn template(state: &AppState, s: &Space, article: bool) -> Option<String> {
    let theme = state.theme.read().await.clone();
    let tail = if article { "-article" } else { "" };
    let all = if article { "docs/article" } else { "docs/index" };
    [format!("docs/{}{tail}", s.key()), format!("docs/{}{tail}", s.kind), all.to_string()]
        .into_iter()
        .find(|t| theme.has_template(t))
}

struct Page {
    path: String,
    title: String,
    excerpt: String,
    data: serde_json::Map<String, Value>,
    template: Option<String>,
    /// The page as drawn here, when no template takes it.
    html: String,
}

async fn show(state: &AppState, headers: &HeaderMap, p: Page) -> Response {
    let html = if p.template.is_some() { String::new() } else { format!("{}{}", assets(), p.html) };
    let templates: Vec<String> = p.template.into_iter().collect();
    render_virtual_page_as(
        state,
        headers,
        &p.path,
        &p.title,
        &p.excerpt,
        html,
        None,
        false,
        &templates,
        p.data,
        &["docs"],
    )
    .await
}

// ---------------------------------------------------------------------------
// the data
// ---------------------------------------------------------------------------

/// Pages above the sections, and the sections that have any, each with its
/// pages. `current` is marked `active`.
fn tree(s: &Space, i: &Index, current: &str) -> (Vec<Value>, Vec<Value>) {
    let of = |section: Option<&Section>| -> Vec<Value> {
        let id = section.map(|x| x.id.as_str()).unwrap_or("");
        i.articles
            .iter()
            .filter(|a| a.section_id == id)
            .map(|a| {
                let mut j = repo::article_json(s, a, section);
                j["active"] = json!(a.id == current);
                j
            })
            .collect()
    };
    let sections = i
        .sections
        .iter()
        .filter_map(|x| {
            let pages = of(Some(x));
            if pages.is_empty() {
                return None;
            }
            let active = pages.iter().any(|p| p["active"] == true);
            let mut j = repo::section_json(s, x, pages);
            j["active"] = json!(active);
            Some(j)
        })
        .collect();
    (of(None), sections)
}

fn found(i: &Index, q: &str, limit: usize) -> (Vec<Value>, usize) {
    let all = rules::search(&i.entries, q);
    let list = all
        .iter()
        .take(limit)
        .map(|(e, _)| json!({ "title": e.title, "url": e.url, "section": e.section, "text": rules::passage(e, q) }))
        .collect();
    (list, all.len())
}

async fn log(state: &AppState, headers: &HeaderMap, peer: Option<IpAddr>, s: &Space, q: &str, results: usize) {
    if !api::settings(state).log_searches {
        return;
    }
    let Some(form) = rules::log_form(q) else { return };
    let ip = brute::client_ip_for(state, headers, peer);
    if brute::may_log_search(&state.db, &ip).await {
        repo::log_search(&state.db, &s.id, &form, results as i64).await;
    }
}

/// The body as it is shown.
fn body_html(a: &Article) -> String {
    vuuut_core::url::base_assets(&a.content_html.0)
}

// ---------------------------------------------------------------------------
// the markup
// ---------------------------------------------------------------------------

const MAG: &str =
    r#"<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="m20 20-4-4"/></svg>"#;

fn search_box(s: &Space, q: &str, small: bool) -> String {
    // A long hint does not fit the box beside a page.
    let hint = match s.search_hint.as_str() {
        "" => "Search",
        long if small && long.chars().count() > 22 => "Search",
        h => h,
    };
    format!(
        r#"<form class="dh-search{small}" method="get" action="{here}" role="search" data-dh-search="{api}">{MAG}<input type="search" name="q" value="{q}" placeholder="{hint}" aria-label="{hint}" autocomplete="off" maxlength="100"><div class="dh-quick" data-dh-quick hidden></div></form>"#,
        small = if small { " dh-search-sm" } else { "" },
        here = esc(&s.link("")),
        api = esc(&s.link("search.json")),
        q = esc(q),
        hint = esc(hint),
    )
}

fn results_html(s: &Space, q: &str, results: &[Value], total: usize) -> String {
    let rows: String = results
        .iter()
        .map(|r| {
            let section = st(r, "section");
            format!(
                r#"<li><a href="{}"><b>{}</b>{}<span>{}</span></a></li>"#,
                st(r, "url"),
                st(r, "title"),
                if section.is_empty() { String::new() } else { format!("<small>{section}</small>") },
                st(r, "text"),
            )
        })
        .collect();
    let line = match total {
        0 => format!("Nothing here matches “{}”. Try fewer or other words.", esc(q)),
        1 => format!("One page matches “{}”.", esc(q)),
        n => format!("{n} pages match “{}”.", esc(q)),
    };
    format!(
        r#"<section class="dh-results"><p>{line} <a href="{}">Show everything</a></p><ol>{rows}</ol></section>"#,
        esc(&s.link(""))
    )
}

fn contact_html(s: &Space) -> String {
    if s.contact_text.is_empty() && s.contact_url.is_empty() {
        return String::new();
    }
    let button = if s.contact_url.is_empty() {
        String::new()
    } else {
        let label = if s.contact_label.is_empty() { "Contact us" } else { &s.contact_label };
        format!(r#"<a class="dh-btn" href="{}">{}</a>"#, esc(&s.contact_url), esc(label))
    };
    format!(r#"<aside class="dh-contact"><p>{}</p>{button}</aside>"#, esc(&s.contact_text))
}

fn feedback_html(j: &Value) -> String {
    let url = st(j, "feedback_url");
    if url.is_empty() {
        return String::new();
    }
    format!(
        r#"<form class="dh-feedback" id="feedback" method="post" action="{url}" data-dh-feedback><fieldset><legend>Was this helpful?</legend>
<label><input type="radio" name="helpful" value="yes" required><span>Yes</span></label><label><input type="radio" name="helpful" value="no"><span>No</span></label></fieldset>
<div class="dh-more" data-dh-more><label>What was missing or wrong? <small>(optional)</small><textarea name="comment" rows="3" maxlength="{max}"></textarea></label>
<label>Your email, if you would like an answer <small>(optional)</small><input type="email" name="email" maxlength="191" autocomplete="email"></label>
<label class="dh-trap" aria-hidden="true">Leave this empty<input name="website" tabindex="-1" autocomplete="off"></label>
<button class="dh-btn" type="submit">Send</button></div><p class="dh-said" data-dh-said role="status"></p></form>"#,
        max = rules::MAX_COMMENT,
    )
}

fn labels_html(j: &Value) -> String {
    j["labels"]
        .as_array()
        .map(|l| {
            l.iter()
                .map(|x| format!(r#"<span class="dh-label dh-l-{}">{}</span>"#, st(x, "key"), st(x, "label")))
                .collect()
        })
        .unwrap_or_default()
}

fn page_links(list: &Value) -> String {
    list.as_array()
        .into_iter()
        .flatten()
        .map(|a| {
            format!(
                r#"<a class="dh-link" href="{}"><b>{}</b><span>{}</span></a>"#,
                st(a, "url"),
                st(a, "title"),
                st(a, "summary")
            )
        })
        .collect()
}

/// The front page of a guide or a helpdesk.
fn home_html(s: &Space, loose: &[Value], sections: &[Value], search: &str) -> String {
    let blocks: String = sections
        .iter()
        .map(|x| {
            let about = st(x, "description");
            format!(
                r#"<section class="dh-sec" id="{}"><header><h2>{}</h2>{}</header><div class="dh-links">{}</div></section>"#,
                st(x, "slug"),
                st(x, "name"),
                if about.is_empty() { String::new() } else { format!("<p>{about}</p>") },
                page_links(&x["articles"]),
            )
        })
        .collect();
    let first = if loose.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="dh-links dh-loose">{}</div>"#, page_links(&json!(loose)))
    };
    let empty = if loose.is_empty() && sections.is_empty() && search.is_empty() {
        r#"<p class="dh-empty">Nothing has been published here yet.</p>"#
    } else {
        ""
    };
    let list = if search.is_empty() { format!("{first}{blocks}{empty}") } else { search.to_string() };
    format!(
        r#"<div class="dh dh-{kind}">{head}{list}{contact}</div>"#,
        kind = s.kind,
        head = head_html(s, ""),
        contact = contact_html(s)
    )
}

fn head_html(s: &Space, q: &str) -> String {
    format!(
        r#"<header class="dh-head"><h1>{}</h1>{}{}</header>"#,
        esc(&s.name),
        if s.intro.is_empty() { String::new() } else { format!("<p>{}</p>", esc(&s.intro)) },
        search_box(s, q, false),
    )
}

/// Everything in the space, beside a page.
fn side_html(s: &Space, loose: &[Value], sections: &[Value]) -> String {
    let link = |a: &Value| {
        format!(
            r#"<a href="{}"{}>{}</a>"#,
            st(a, "url"),
            if a["active"] == true { r#" aria-current="page""# } else { "" },
            st(a, "title")
        )
    };
    let groups: String = sections
        .iter()
        .map(|x| {
            format!(
                "<details{}><summary>{}</summary>{}</details>",
                if x["active"] == true { " open" } else { "" },
                st(x, "name"),
                x["articles"].as_array().into_iter().flatten().map(link).collect::<String>()
            )
        })
        .collect();
    format!(
        r#"<nav class="dh-side" aria-label="{name}" data-dh-side><button type="button" class="dh-menu" data-dh-menu aria-expanded="false">Contents</button><div class="dh-side-in"><a class="dh-side-home" href="{home}">{name}</a>{find}{loose}{groups}</div></nav>"#,
        name = esc(&s.name),
        home = esc(&s.link("")),
        find = search_box(s, "", true),
        loose = loose.iter().map(link).collect::<String>(),
    )
}

fn article_html(s: &Space, d: &serde_json::Map<String, Value>, loose: &[Value], sections: &[Value]) -> String {
    let a = &d["article"];
    let summary = st(a, "summary");
    let lede = if summary.is_empty() { String::new() } else { format!(r#"<p class="dh-lede">{summary}</p>"#) };
    let body = a["html"].as_str().unwrap_or("");
    let step = |k: &str, word: &str| {
        d.get(k)
            .filter(|v| v.is_object())
            .map(|v| {
                format!(
                    r#"<a class="dh-{word}" rel="{word}" href="{}"><small>{}</small><b>{}</b></a>"#,
                    st(v, "url"),
                    if word == "prev" { "Previous" } else { "Next" },
                    st(v, "title")
                )
            })
            .unwrap_or_default()
    };
    let steps = format!(
        r#"<nav class="dh-steps" aria-label="More pages">{}{}</nav>"#,
        step("doc_prev", "prev"),
        step("doc_next", "next")
    );
    if s.is_updates() {
        return format!(
            r#"<div class="dh dh-one"><a class="dh-back" href="{home}">← {name}</a><article><header class="dh-ahead"><p class="dh-when"><time datetime="{day}">{when}</time>{version}{labels}</p><h1>{title}</h1>{lede}</header><div class="dh-prose">{body}</div></article>{steps}</div>"#,
            home = esc(&s.link("")),
            name = esc(&s.name),
            day = st(a, "date"),
            when = st(a, "date_label"),
            version = version_html(a),
            labels = labels_html(a),
            title = st(a, "title"),
        );
    }
    let section = &a["section"];
    let crumbs = format!(
        r#"<nav class="dh-crumbs" aria-label="Where you are"><a href="{}">{}</a>{}</nav>"#,
        esc(&s.link("")),
        esc(&s.name),
        if section.is_object() {
            format!(r#"<span aria-hidden="true">/</span><a href="{}">{}</a>"#, st(section, "url"), st(section, "name"))
        } else {
            String::new()
        },
    );
    let updated = format!(r#"<p class="dh-updated">Updated {}</p>"#, st(a, "updated_label"));
    let main = format!(
        r#"<article>{crumbs}<header class="dh-ahead"><h1>{title}</h1>{lede}</header><div class="dh-prose">{body}</div>{updated}{feedback}</article>"#,
        title = st(a, "title"),
        feedback = feedback_html(a),
    );
    if s.is_guide() {
        let toc: String = a["toc"]
            .as_array()
            .filter(|t| t.len() > 1)
            .map(|t| {
                let rows: String = t
                    .iter()
                    .map(|h| {
                        format!(r##"<a class="dh-h{}" href="#{}">{}</a>"##, h["level"], st(h, "id"), st(h, "text"))
                    })
                    .collect();
                format!(r#"<nav class="dh-toc" aria-label="On this page" data-dh-toc><p>On this page</p>{rows}</nav>"#)
            })
            .unwrap_or_default();
        return format!(
            r#"<div class="dh dh-doc">{}<div class="dh-main">{main}{steps}{}</div>{toc}</div>"#,
            side_html(s, loose, sections),
            contact_html(s)
        );
    }
    let related = page_links(&d["related"]);
    format!(
        r#"<div class="dh dh-one">{}{main}{}{}</div>"#,
        search_box(s, "", true),
        if related.is_empty() {
            String::new()
        } else {
            format!(
                r#"<section class="dh-related"><h2>Related answers</h2><div class="dh-links">{related}</div></section>"#
            )
        },
        contact_html(s),
    )
}

fn version_html(a: &Value) -> String {
    let v = st(a, "version");
    if v.is_empty() {
        v
    } else {
        format!(r#"<span class="dh-version">{v}</span>"#)
    }
}

// ---------------------------------------------------------------------------
// the pages
// ---------------------------------------------------------------------------

/// A closed space: what it is, and how to get in.
async fn closed(state: &AppState, headers: &HeaderMap, s: &Space, path: String) -> Response {
    let member = crate::render::member_context(state, headers).await;
    let signed_in = crate::render::member_status(&member).is_some();
    let (line, action) = match (s.access.as_str(), signed_in) {
        ("paid", true) => (
            "This is for paid members.",
            r##"<a class="dh-btn" href="#/portal/account/plans" data-portal="account/plans">See the plans</a>"##,
        ),
        ("paid", false) => (
            "This is for paid members. Sign in, or join to read it.",
            r##"<a class="dh-btn" href="#/portal/signin" data-portal="signin">Sign in</a><a class="dh-btn dh-btn-2" href="#/portal/signup" data-portal="signup">Join</a>"##,
        ),
        _ => (
            "Sign in to read this.",
            r##"<a class="dh-btn" href="#/portal/signin" data-portal="signin">Sign in</a><a class="dh-btn dh-btn-2" href="#/portal/signup" data-portal="signup">Join</a>"##,
        ),
    };
    let html = format!(
        r#"<div class="dh dh-closed"><h1>{}</h1>{}<p>{line}</p><p>{action}</p></div>"#,
        esc(&s.name),
        if s.intro.is_empty() { String::new() } else { format!(r#"<p class="dh-lede">{}</p>"#, esc(&s.intro)) },
    );
    let mut r = show(
        state,
        headers,
        Page { path, title: s.name.clone(), excerpt: s.intro.clone(), data: Default::default(), template: None, html },
    )
    .await;
    *r.status_mut() = StatusCode::FORBIDDEN;
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    r
}

async fn home(
    State(state): State<AppState>,
    ClientAddr(peer): ClientAddr,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(s) = find_space(&state, &id).await else {
        return not_found(&state, &headers, &format!("{}/{id}/", rules::INTERNAL)).await;
    };
    let path = s.public_path("");
    if !admitted(&state, &headers, &s).await {
        return closed(&state, &headers, &s, path).await;
    }
    let i = api::index(&state, &s).await;
    let query: String = q.get("q").map(|v| v.trim().chars().take(100).collect()).unwrap_or_default();
    let mut data = serde_json::Map::new();
    let mut results = Vec::new();
    let mut total = 0;
    if !query.is_empty() {
        (results, total) = found(&i, &query, RESULTS);
        log(&state, &headers, peer, &s, &query, total).await;
        data.insert("doc_search".into(), json!({ "q": query, "results": results, "total": total }));
    }
    data.insert("doc_space".into(), repo::space_json(&s, Some(i.articles.len() as i64)));
    let search_block = if query.is_empty() { String::new() } else { results_html(&s, &query, &results, total) };
    let html;
    if s.is_updates() {
        let Some(updates) = updates(&state, &s, &i, &q).await else {
            return not_found(&state, &headers, &path).await;
        };
        html = updates_html(&s, &updates, &query, &search_block);
        data.insert("doc_updates".into(), updates);
    } else {
        let (loose, sections) = tree(&s, &i, "");
        html = home_html(&s, &loose, &sections, &search_block);
        data.insert("doc_articles".into(), json!(loose));
        data.insert("doc_sections".into(), json!(sections));
    }
    let template = template(&state, &s, false).await;
    let title = if query.is_empty() { s.name.clone() } else { format!("{query} — {}", s.name) };
    show(&state, &headers, Page { path, title, excerpt: s.intro.clone(), data, template, html }).await
}

/// One page of updates with their bodies, narrowed by `?label=` and
/// `?section=`. `None` for a page or a filter there is not.
async fn updates(state: &AppState, s: &Space, i: &Index, q: &HashMap<String, String>) -> Option<Value> {
    let get = |k: &str| q.get(k).map(String::as_str).filter(|v| !v.is_empty());
    let label = match get("label") {
        Some(l) => Some(rules::LABELS.iter().find(|x| x.0 == l)?.0),
        None => None,
    };
    let section = match get("section") {
        Some(x) => Some(i.sections.iter().find(|s| s.slug == x)?),
        None => None,
    };
    let has = |a: &Article, l: &str| rules::labels(&a.labels).iter().any(|x| x.0 == l);
    let list: Vec<&Article> = i
        .articles
        .iter()
        .filter(|a| label.is_none_or(|l| has(a, l)))
        .filter(|a| section.is_none_or(|x| a.section_id == x.id))
        .collect();
    let pages = list.len().div_ceil(PER_PAGE).max(1);
    let page = match get("page") {
        Some(p) => p.parse::<usize>().ok().filter(|p| (1..=pages).contains(p))?,
        None => 1,
    };
    let mut items = Vec::new();
    for a in list.iter().skip((page - 1) * PER_PAGE).take(PER_PAGE) {
        let Some(full) = repo::find(&state.db, &a.id).await else { continue };
        let mut j = repo::article_json(s, &full, i.section(&full.section_id));
        j["html"] = json!(body_html(&full));
        items.push(j);
    }
    let link = |label: Option<&str>, section: Option<&str>, page: usize| {
        let mut out = form_urlencoded::Serializer::new(String::new());
        if let Some(l) = label {
            out.append_pair("label", l);
        }
        if let Some(x) = section {
            out.append_pair("section", x);
        }
        if page > 1 {
            out.append_pair("page", &page.to_string());
        }
        let q = out.finish();
        s.link(&if q.is_empty() { String::new() } else { format!("?{q}") })
    };
    let here = section.map(|x| x.slug.as_str());
    let labels: Vec<Value> = rules::LABELS
        .iter()
        .filter(|l| i.articles.iter().any(|a| has(a, l.0)))
        .map(|l| json!({ "key": l.0, "label": l.1, "active": label == Some(l.0), "url": link(Some(l.0), here, 1) }))
        .collect();
    let sections: Vec<Value> = i
        .sections
        .iter()
        .filter(|x| i.articles.iter().any(|a| a.section_id == x.id))
        .map(|x| json!({ "name": x.name, "slug": x.slug, "active": here == Some(x.slug.as_str()), "url": link(label, Some(&x.slug), 1) }))
        .collect();
    Some(json!({
        "items": items, "labels": labels, "sections": sections, "total": list.len(),
        "filtered": label.is_some() || section.is_some(), "all_url": s.link(""),
        "page": page, "pages": pages,
        "newer": (page > 1).then(|| link(label, here, page - 1)),
        "older": (page < pages).then(|| link(label, here, page + 1)),
    }))
}

fn updates_html(s: &Space, u: &Value, q: &str, search: &str) -> String {
    let chips = |k: &str, name: &str| -> String {
        u[k].as_array()
            .into_iter()
            .flatten()
            .map(|x| {
                format!(
                    r#"<a class="dh-chip" href="{}"{}>{}</a>"#,
                    st(x, "url"),
                    if x["active"] == true { r#" aria-current="true""# } else { "" },
                    st(x, name)
                )
            })
            .collect()
    };
    let filters = format!("{}{}", chips("sections", "name"), chips("labels", "label"));
    let bar = if filters.is_empty() {
        String::new()
    } else {
        format!(
            r#"<nav class="dh-chips" aria-label="Show"><a class="dh-chip" href="{}"{}>Everything</a>{filters}</nav>"#,
            st(u, "all_url"),
            if u["filtered"] == true { "" } else { r#" aria-current="true""# },
        )
    };
    let items: String = u["items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|a| {
            format!(
                r#"<article class="dh-update"><p class="dh-when"><time datetime="{}">{}</time>{}</p><div><h2><a href="{}">{}</a></h2>{}<div class="dh-prose">{}</div></div></article>"#,
                st(a, "date"),
                st(a, "date_label"),
                version_html(a),
                st(a, "url"),
                st(a, "title"),
                format_args!(r#"<p class="dh-labels">{}</p>"#, labels_html(a)),
                a["html"].as_str().unwrap_or(""),
            )
        })
        .collect();
    let step = |k: &str, word: &str| {
        let url = st(u, k);
        if url.is_empty() {
            "<span></span>".to_string()
        } else {
            format!(r#"<a class="dh-btn dh-btn-2" href="{url}">{word}</a>"#)
        }
    };
    let pager = if u["pages"].as_u64() > Some(1) {
        format!(
            r#"<nav class="dh-pager" aria-label="Pages">{}<span>Page {} of {}</span>{}</nav>"#,
            step("newer", "Newer"),
            u["page"],
            u["pages"],
            step("older", "Older")
        )
    } else {
        String::new()
    };
    let list = if !search.is_empty() {
        search.to_string()
    } else if items.is_empty() {
        r#"<p class="dh-empty">Nothing has been published here yet.</p>"#.to_string()
    } else {
        format!(r#"{bar}<div class="dh-log">{items}</div>{pager}"#)
    };
    format!(
        r#"<div class="dh dh-updates">{}{list}<p class="dh-rss"><a href="{}">Follow with RSS</a></p>{}</div>"#,
        head_html(s, q),
        esc(&s.link("rss/")),
        contact_html(s)
    )
}

async fn article(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, slug)): Path<(String, String)>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(s) = find_space(&state, &id).await else {
        return not_found(&state, &headers, &format!("{}/{id}/{slug}/", rules::INTERNAL)).await;
    };
    let path = s.public_path(&format!("{slug}/"));
    if !admitted(&state, &headers, &s).await {
        return closed(&state, &headers, &s, path).await;
    }
    let Some(a) = repo::by_slug(&state.db, &s.id, &slug).await.filter(Article::is_published) else {
        return not_found(&state, &headers, &path).await;
    };
    repo::count_view(&state.db, &a.id).await;
    let i = api::index(&state, &s).await;
    let section = i.section(&a.section_id);
    let html = body_html(&a);
    let mut j = repo::article_json(&s, &a, section);
    let toc: Vec<Value> =
        rules::contents(&html).iter().map(|h| json!({ "level": h.level, "id": h.id, "text": h.text })).collect();
    j["toc"] = json!(toc);
    j["html"] = json!(html);
    j["updated_label"] = json!(vuuut_core::notices::human_date(a.updated_at.get(..10).unwrap_or("")));
    j["markdown_url"] = if s.access == "public" && crate::llms::enabled(&state) {
        json!(s.link(&format!("{slug}.md")))
    } else {
        Value::Null
    };
    j["feedback_url"] = if api::settings(&state).feedback && !s.is_updates() {
        json!(s.link(&format!("{slug}/feedback/")))
    } else {
        Value::Null
    };
    j["thanked"] = json!(q.contains_key("thanks"));
    let at = i.articles.iter().position(|x| x.id == a.id);
    let near = |n: Option<usize>| {
        n.and_then(|n| i.articles.get(n))
            .map(|x| repo::article_json(&s, x, i.section(&x.section_id)))
            .unwrap_or(Value::Null)
    };
    let related: Vec<Value> = i
        .articles
        .iter()
        .filter(|x| x.id != a.id && x.section_id == a.section_id)
        .take(5)
        .map(|x| repo::article_json(&s, x, section))
        .collect();
    let (loose, sections) = tree(&s, &i, &a.id);
    let mut data = serde_json::Map::new();
    data.insert("doc_space".into(), repo::space_json(&s, Some(i.articles.len() as i64)));
    data.insert("article".into(), j);
    data.insert("doc_prev".into(), near(at.and_then(|n| n.checked_sub(1))));
    data.insert("doc_next".into(), near(at.map(|n| n + 1)));
    data.insert("related".into(), json!(related));
    let html = article_html(&s, &data, &loose, &sections);
    data.insert("doc_articles".into(), json!(loose));
    data.insert("doc_sections".into(), json!(sections));
    let template = template(&state, &s, true).await;
    let title = if a.seo_title.is_empty() { a.title.clone() } else { a.seo_title.clone() };
    let excerpt = if a.seo_description.is_empty() { a.summary.clone() } else { a.seo_description.clone() };
    show(&state, &headers, Page { path, title, excerpt, data, template, html }).await
}

async fn search_json(
    State(state): State<AppState>,
    ClientAddr(peer): ClientAddr,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(s) = find_space(&state, &id).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !admitted(&state, &headers, &s).await {
        return StatusCode::FORBIDDEN.into_response();
    }
    let query: String = q.get("q").map(|v| v.trim().chars().take(100).collect()).unwrap_or_default();
    let i = api::index(&state, &s).await;
    let (results, total) = found(&i, &query, QUICK_RESULTS);
    // Sent once the reader stops typing, not for every letter.
    if q.get("log").is_some_and(|v| v == "1") {
        log(&state, &headers, peer, &s, &query, total).await;
    }
    (
        [(header::CACHE_CONTROL, "private, no-store")],
        Json(json!({ "q": query, "total": total, "results": results, "all": s.link(&format!("?{}", form_urlencoded::Serializer::new(String::new()).append_pair("q", &query).finish())) })),
    )
        .into_response()
}

/// `/{space}/{slug}.md`: a public page as Markdown, with the same switch as
/// posts (Settings → Meta data).
async fn markdown(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, file)): Path<(String, String)>,
) -> Response {
    let missing = format!("{}/{id}/{file}", rules::INTERNAL);
    let Some(s) = find_space(&state, &id).await.filter(|s| s.access == "public") else {
        return not_found(&state, &headers, &missing).await;
    };
    let found = match file.strip_suffix(".md").filter(|_| crate::llms::enabled(&state)) {
        Some(slug) => repo::by_slug(&state.db, &s.id, slug).await.filter(Article::is_published),
        None => None,
    };
    let Some(a) = found else {
        return not_found(&state, &headers, &s.public_path(&file)).await;
    };
    let lede = if a.summary.is_empty() { String::new() } else { format!("{}\n\n", a.summary) };
    let text = format!("# {}\n\n{lede}{}\n", a.title, api::readable(&a).trim());
    ([(header::CONTENT_TYPE, "text/markdown; charset=UTF-8")], text).into_response()
}

// ---------------------------------------------------------------------------
// feedback
// ---------------------------------------------------------------------------

/// "Was this helpful?" The yes or no is counted once a day from one address;
/// what is written is kept and, with an address in the settings, emailed. The
/// page's script sends the answer first and the words after it (`counted=1`).
async fn feedback(
    State(state): State<AppState>,
    Path((id, slug)): Path<(String, String)>,
    ClientAddr(peer): ClientAddr,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    let quiet = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("json"));
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This can only be sent from the page itself.").into_response();
    }
    let space = find_space(&state, &id).await;
    let open = match &space {
        Some(s) => !s.is_updates() && api::settings(&state).feedback && admitted(&state, &headers, s).await,
        None => false,
    };
    let (Some(s), true) = (space, open) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(a) = repo::by_slug(&state.db, &s.id, &slug).await.filter(Article::is_published) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let get = |k: &str| f.get(k).map(String::as_str).unwrap_or("");
    let done = || {
        if quiet {
            Json(json!({ "ok": true })).into_response()
        } else {
            Redirect::to(&s.link(&format!("{slug}/?thanks=1#feedback"))).into_response()
        }
    };
    let helpful = match get("helpful") {
        "yes" => true,
        "no" => false,
        _ => return (StatusCode::UNPROCESSABLE_ENTITY, "Choose yes or no.").into_response(),
    };
    // Filled in by nobody who can see the page.
    if !get("website").is_empty() {
        return done();
    }
    let ip = brute::client_ip_for(&state, &headers, peer);
    if get("counted") != "1" && brute::check(&state.db, &format!("docs_vote:{ip}:{}", a.id), &VOTE).await.is_ok() {
        if let Err(e) = repo::vote(&state.db, &a.id, helpful).await {
            tracing::error!("docs: counting an answer failed: {}", e.message());
        }
    }
    let comment = vuuut_core::directory::clean_text(get("comment"), rules::MAX_COMMENT);
    if !comment.trim().is_empty() {
        if brute::check(&state.db, &format!("docs_comment:{ip}"), &COMMENTS).await.is_err() {
            return (StatusCode::TOO_MANY_REQUESTS, "That is a lot of messages. Please try again later.")
                .into_response();
        }
        let email = vuuut_core::directory::clean(get("email"), 191);
        let row = repo::Feedback {
            article_id: a.id.clone(),
            helpful: helpful as i64,
            comment,
            email: if vuuut_core::directory::is_email(&email) { email } else { String::new() },
            ..Default::default()
        };
        if let Err(e) = repo::add_feedback(&state.db, &row).await {
            tracing::error!("docs: keeping feedback failed: {}", e.message());
            return (StatusCode::INTERNAL_SERVER_ERROR, "That could not be sent. Please try again.").into_response();
        }
        api::notify(&state, &s, &a, &row);
    }
    done()
}

// ---------------------------------------------------------------------------
// the feed
// ---------------------------------------------------------------------------

async fn rss(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let Some(s) = find_space(&state, &id).await.filter(|s| s.is_updates() && s.access == "public") else {
        return not_found(&state, &headers, &format!("{}/{id}/rss/", rules::INTERNAL)).await;
    };
    let site = state.site_url();
    let abs = |u: &str| vuuut_core::url::absolute(&site, u);
    let i: Arc<Index> = api::index(&state, &s).await;
    let mut items = String::new();
    for a in i.articles.iter().take(30) {
        let Some(full) = repo::find(&state.db, &a.id).await else { continue };
        let date = vuuut_core::dates::from_db_string(&a.published_at).map(|d| d.to_rfc2822()).unwrap_or_default();
        let categories: String =
            rules::labels(&a.labels).iter().map(|l| format!("<category>{}</category>", l.1)).collect();
        items.push_str(&format!(
            r#"<item><title>{}</title><link>{}</link><guid isPermaLink="false">{}</guid><pubDate>{date}</pubDate>{categories}<description>{}</description><content:encoded><![CDATA[{}]]></content:encoded></item>"#,
            esc(&a.title),
            esc(&abs(&s.link(&format!("{}/", a.slug)))),
            a.id,
            esc(&a.summary),
            body_html(&full).replace("]]>", "]]]]><![CDATA[>"),
        ));
    }
    let feed = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><title>{}</title><link>{}</link><description>{}</description>{items}</channel></rss>"#,
        esc(&s.name),
        esc(&abs(&s.link(""))),
        esc(&s.intro),
    );
    ([(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")], feed).into_response()
}
