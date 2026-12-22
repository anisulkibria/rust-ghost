//! The job board: `/jobs/` (or wherever Settings moves it).
//!
//! Jobs, the companies posting them and the way to apply — rendered inside
//! the active theme's layout with their own markup (`vj-`).
//!
//! A theme can take over the board (`jobs/index.hbs`, also used for a
//! category), a job (`jobs/job.hbs`), the companies (`jobs/companies.hbs`)
//! a company (`jobs/company.hbs`), posting a job (`jobs/post.hbs`), job
//! alerts (`jobs/alerts.hbs`) and an alert's confirm or unsubscribe page
//! (`jobs/alert.hbs`). It gets the data as JSON
//! (`vuuut_db::repos::jobs::job_json` and friends) and the forms that post
//! — search, alert, application, posting — as ready-made HTML in
//! `forms.*`, so every check around them stays here.
//!
//! * `/jobs/` — search: keywords, place, category, job type, on-site /
//!   hybrid / remote, level, minimum salary, sort. A side column with the
//!   categories, "Get job alerts" and "Post a job".
//! * `/jobs/{slug}/` — a job: what it pays, where, what kind, the
//!   description, skills, benefits, the company, and the application —
//!   the form on this site (CV, cover letter, the job's screening
//!   questions), an email, or the company's own page. Carries
//!   `JobPosting` structured data, which is what Google for Jobs reads.
//! * `/jobs/category/{slug}/`, `/jobs/companies/`, `/jobs/company/{slug}/`.
//! * `/jobs/post/` — post a job, when Settings allow it.
//! * `/jobs/alerts/` — sign up for alerts (confirmed by email), and the
//!   confirm and unsubscribe pages the emails link to.
//! * `/jobs/feed/` — RSS of the newest jobs.
//!
//! Writes — an application, a job post, an alert — must come from this site
//! (`same_origin`), have an empty trap field, take a human amount of time to
//! fill, and stay inside per-address caps. CVs are checked by their bytes
//! and stored where nothing serves them (`vuuut_api::jobs`). Nothing a
//! visitor typed reaches a link or a query unchecked: searches go through
//! `vuuut_core::jobs::Filters`. Pages carry flash messages and the form's
//! start time, so they are never page-cached.

use crate::routes::render_virtual_page_as;
use axum::{
    extract::{Multipart, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use chrono::Utc;
use serde_json::json;
use std::collections::HashMap;
use vuuut_api::AppState;
use vuuut_core::jobs::{self as rules, ApplyMethod, Filters, ResumeMode, Settings, Submissions, Workplace};
use vuuut_db::repos::jobs as repo;

const BASE: &str = "/jobs/";
static CSS: &str = include_str!("../assets/jobs.css");
static JS: &str = include_str!("../assets/jobs.js");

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
    let limit = axum::extract::DefaultBodyLimit::max(rules::MAX_RESUME + 256 * 1024);
    Router::new()
        .route("/jobs/", get(board))
        .route("/jobs", get(|| async { Redirect::permanent(&link(BASE)) }))
        .route(
            "/jobs/assets/{v}/jobs.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/jobs.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/jobs/assets/{v}/jobs.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/jobs.js"),
                )
                    .into_response()
            }),
        )
        .route("/jobs/feed/", get(feed))
        .route("/jobs/category/{slug}/", get(category_page))
        .route("/jobs/companies/", get(companies_page))
        .route("/jobs/company/{slug}/", get(company_page))
        .route("/jobs/post/", get(post_page).post(post_save))
        .route("/jobs/alerts/", get(alerts_page).post(alert_save))
        .route("/jobs/alerts/confirm/{token}/", get(alert_confirm_page).post(alert_confirm))
        .route("/jobs/alerts/unsubscribe/{token}/", get(alert_unsubscribe_page).post(alert_unsubscribe))
        .route("/jobs/{slug}/", get(job_page))
        .route("/jobs/{slug}/apply/", post(apply).layer(limit))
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

/// Moves the board to the address chosen in Settings.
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
        } else if (path == "/jobs" || path.starts_with(BASE)) && req.method() == axum::http::Method::GET {
            return Redirect::permanent(&format!("{}{query}", vuuut_core::url::base(&paths.public_path(&path))))
                .into_response();
        }
    }
    PATHS.scope(paths, next.run(req)).await
}

fn assets() -> String {
    format!(
        r#"<link rel="stylesheet" href="{}"><script src="{}" defer></script>"#,
        link(&format!("/jobs/assets/{}/jobs.css", css_version())),
        link(&format!("/jobs/assets/{}/jobs.js", js_version())),
    )
}

fn job_url(j: &repo::Job) -> String {
    link(&format!("/jobs/{}/", j.slug))
}

fn back_to(path: &str, kind: &str, msg: &str) -> Response {
    let (p, frag) = match path.split_once('#') {
        Some((a, b)) => (a, format!("#{b}")),
        None => (path, String::new()),
    };
    let j = if p.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{}{j}{kind}={}{frag}", link(p), vuuut_core::social_media::encode(msg))).into_response()
}

fn today() -> String {
    Utc::now().format("%Y-%m-%d").to_string()
}

fn human_date(d: &str) -> String {
    chrono::NaiveDate::parse_from_str(d.get(..10).unwrap_or(d), "%Y-%m-%d")
        .map(|d| d.format("%-d %B %Y").to_string())
        .unwrap_or_default()
}

/// The form's start time and the trap field every public form carries.
fn guard_fields() -> String {
    format!(
        r#"<input type="hidden" name="started" value="{}"><label class="vj-trap" aria-hidden="true">Website<input name="website" tabindex="-1" autocomplete="off"></label>"#,
        Utc::now().timestamp_millis()
    )
}

/// A filled trap or an inhumanly fast form.
fn looks_automated(website: &str, started: &str) -> bool {
    !website.trim().is_empty()
        || started.parse::<i64>().map(|t| Utc::now().timestamp_millis() - t < rules::MIN_FILL_MS).unwrap_or(true)
}

// ---------------------------------------------------------------------------
// what the board knows
// ---------------------------------------------------------------------------

struct Ctx {
    s: Settings,
    member: Option<vuuut_api::members::Member>,
    categories: Vec<repo::Category>,
    companies: Vec<repo::Company>,
    flash: Option<(bool, String)>,
    today: String,
}

impl Ctx {
    fn company(&self, j: &repo::Job) -> Option<&repo::Company> {
        j.company_id.as_deref().and_then(|id| self.companies.iter().find(|c| c.id == id && c.status != "pending"))
    }
    fn category(&self, j: &repo::Job) -> Option<&repo::Category> {
        j.category_id.as_deref().and_then(|id| self.categories.iter().find(|c| c.id == id))
    }
}

async fn ctx(state: &AppState, headers: &HeaderMap, q: &HashMap<String, String>) -> Ctx {
    let s = Settings::read(|k| state.settings.get_str(k));
    let member = vuuut_api::members::current_member(state, headers).await;
    let flash = q
        .get("ok")
        .map(|m| (false, m.chars().take(240).collect()))
        .or_else(|| q.get("error").map(|m| (true, m.chars().take(240).collect())));
    Ctx {
        s,
        member,
        categories: repo::categories(&state.db).await,
        companies: repo::companies(&state.db, false).await,
        flash,
        today: today(),
    }
}

async fn open(state: &AppState, headers: &HeaderMap, q: &HashMap<String, String>, path: &str) -> Result<Ctx, Response> {
    let c = ctx(state, headers, q).await;
    if !c.s.enabled {
        return Err(crate::render::error_page(state, StatusCode::NOT_FOUND, &public(path), headers.clone()).await);
    }
    Ok(c)
}

async fn page(
    state: &AppState,
    headers: &HeaderMap,
    path: &str,
    title: &str,
    excerpt: &str,
    image: Option<String>,
    html: String,
) -> Response {
    let mut r = render_virtual_page_as(
        state,
        headers,
        &public(path),
        title,
        excerpt,
        html,
        image,
        false,
        &[],
        serde_json::Map::new(),
        &["jobs"],
    )
    .await;
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    r
}

// ---------------------------------------------------------------------------
// theme templates
// ---------------------------------------------------------------------------

/// The `jobs/*.hbs` templates the active theme has, of `names`.
async fn theme_templates(state: &AppState, names: &[&str]) -> Vec<String> {
    let theme = state.theme.read().await.clone();
    names.iter().filter(|n| theme.has_template(n)).map(|n| n.to_string()).collect()
}

/// The `jobs` object every theme template gets: the board's name, its
/// addresses, and its categories with how many jobs each has open.
async fn board_json(state: &AppState, c: &Ctx) -> serde_json::Value {
    let counts = repo::category_counts(&state.db, true).await;
    json!({
        "title": c.s.title,
        "intro": c.s.intro,
        "url": link(BASE),
        "remote_url": format!("{}?workplace=remote", link(BASE)),
        "companies_url": link("/jobs/companies/"),
        "alerts_url": if c.s.alerts { json!(link("/jobs/alerts/")) } else { serde_json::Value::Null },
        "post_url": if c.s.submissions != Submissions::Off { json!(link("/jobs/post/")) } else { serde_json::Value::Null },
        "feed_url": link("/jobs/feed/"),
        "style_url": link(&format!("/jobs/assets/{}/jobs.css", css_version())),
        "script_url": link(&format!("/jobs/assets/{}/jobs.js", js_version())),
        "show_salary": c.s.show_salary,
        "categories": c.categories.iter().map(|x| repo::category_json(&c.s, x, counts.get(&x.id).copied().unwrap_or(0))).collect::<Vec<_>>(),
    })
}

fn job_json(c: &Ctx, j: &repo::Job) -> serde_json::Value {
    repo::job_json(&c.s, j, c.company(j), c.category(j), &c.today)
}

fn flash_json(c: &Ctx) -> serde_json::Value {
    c.flash.as_ref().map(|(e, m)| json!({ "error": e, "message": m })).unwrap_or(serde_json::Value::Null)
}

/// Renders `template` with `data` (plus `jobs` and `flash`), never cached.
#[allow(clippy::too_many_arguments)]
async fn theme_page(
    state: &AppState,
    headers: &HeaderMap,
    c: &Ctx,
    path: &str,
    title: &str,
    excerpt: &str,
    image: Option<String>,
    templates: &[String],
    mut data: serde_json::Map<String, serde_json::Value>,
) -> Response {
    data.insert("jobs".into(), board_json(state, c).await);
    data.insert("flash".into(), flash_json(c));
    let mut r = render_virtual_page_as(
        state,
        headers,
        &public(path),
        title,
        excerpt,
        String::new(),
        image,
        false,
        templates,
        data,
        &["jobs"],
    )
    .await;
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    r
}

/// A company's logo, or its initials on a colour picked from its name.
fn logo(c: Option<&repo::Company>, big: bool) -> String {
    let class = if big { "vj-logo vj-logo-lg" } else { "vj-logo" };
    match c {
        Some(c) if !c.logo.is_empty() => {
            format!(r#"<img class="{class}" src="{}" alt="" loading="lazy">"#, esc(&c.logo))
        }
        Some(c) => {
            let hue = c.name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 360;
            format!(
                r#"<span class="{class} vj-logo-text" style="--h:{hue}" aria-hidden="true">{}</span>"#,
                esc(&c.initials())
            )
        }
        None => format!(r#"<span class="{class} vj-logo-text" style="--h:215" aria-hidden="true">💼</span>"#),
    }
}

fn type_chips(j: &repo::Job) -> String {
    j.type_labels().iter().map(|l| format!(r#"<span class="vj-tag">{}</span>"#, esc(l))).collect()
}

/// One job in a list.
fn row(c: &Ctx, j: &repo::Job) -> String {
    let company = c.company(j);
    let salary = if c.s.show_salary { j.salary_short(&c.s.currency) } else { String::new() };
    let new = j.published_at.as_deref().map(|p| rules::posted_ago(p, &c.today)).unwrap_or_default();
    let fresh = j
        .published_at
        .as_deref()
        .and_then(vuuut_core::dates::from_db_string)
        .is_some_and(|t| Utc::now() - t < chrono::Duration::days(3));
    let workplace = match j.workplace() {
        Workplace::Onsite => String::new(),
        w => format!(r#"<span class="vj-tag vj-tag-{}">{}</span>"#, w.key(), w.label()),
    };
    format!(
        r#"<article class="vj-row{feat}{filled}"><a class="vj-row-link" href="{u}" aria-label="{t}"></a>{logo}
<div class="vj-row-main"><span class="vj-row-company">{company}{badges}</span><h3 class="vj-row-title"><a href="{u}">{t}</a></h3>
<span class="vj-row-meta"><span class="vj-meta-loc">{loc}</span>{workplace}{types}</span></div>
<div class="vj-row-side">{salary}<span class="vj-row-when">{when}</span></div></article>"#,
        feat = if j.is_featured() { " vj-featured" } else { "" },
        filled = if j.is_filled() { " vj-is-filled" } else { "" },
        u = job_url(j),
        t = esc(&j.title),
        logo = logo(company, false),
        company = esc(company.map(|c| c.name.as_str()).unwrap_or("")),
        badges = [
            j.is_featured().then_some(r#"<span class="vj-badge vj-badge-feat">Featured</span>"#),
            j.is_filled().then_some(r#"<span class="vj-badge vj-badge-filled">Filled</span>"#),
            (fresh && !j.is_filled()).then_some(r#"<span class="vj-badge vj-badge-new">New</span>"#),
        ]
        .into_iter()
        .flatten()
        .collect::<String>(),
        loc = esc(&j.location_label()),
        types = type_chips(j),
        salary = if salary.is_empty() {
            String::new()
        } else {
            format!(r#"<span class="vj-salary">{}</span>"#, esc(&salary))
        },
        when = esc(&new),
    )
}

fn flash(c: &Ctx) -> String {
    c.flash
        .as_ref()
        .map(|(e, m)| format!(r#"<p class="{}" role="status">{}</p>"#, if *e { "vj-error" } else { "vj-ok" }, esc(m)))
        .unwrap_or_default()
}

fn nav(c: &Ctx, active: &str) -> String {
    let item = |k: &str, l: &str, href: String| {
        format!(r#"<a class="vj-nav-item{on}" href="{href}">{l}</a>"#, on = if k == active { " on" } else { "" })
    };
    format!(
        r#"<nav class="vj-nav"><a class="vj-brand" href="{home}"><span class="vj-brand-ic" aria-hidden="true">◆</span>{title}</a><span class="vj-nav-links">{jobs}{remote}{companies}{alerts}</span>{post}</nav>"#,
        home = link(BASE),
        title = esc(&c.s.title),
        jobs = item("jobs", "All jobs", link(BASE)),
        remote = item("remote", "Remote", format!("{}?workplace=remote", link(BASE))),
        companies = item("companies", "Companies", link("/jobs/companies/")),
        alerts = if c.s.alerts { item("alerts", "Job alerts", link("/jobs/alerts/")) } else { String::new() },
        post = if c.s.submissions != Submissions::Off {
            format!(r#"<a class="vj-btn vj-btn-sm" href="{}">Post a job</a>"#, link("/jobs/post/"))
        } else {
            String::new()
        },
    )
}

fn shell(c: &Ctx, active: &str, main: &str) -> String {
    format!(
        r#"{assets}<div class="vj" data-base="{base}">{nav}{flash}{main}</div>"#,
        assets = assets(),
        base = esc(&link(BASE)),
        nav = nav(c, active),
        flash = flash(c)
    )
}

fn opt(v: &str, l: &str, cur: &str) -> String {
    format!(r#"<option value="{}"{}>{}</option>"#, esc(v), if v == cur { " selected" } else { "" }, esc(l))
}

/// The "email me jobs like these" box, pre-filled from a search.
fn alert_box(c: &Ctx, f: &Filters, compact: bool) -> String {
    if !c.s.alerts {
        return String::new();
    }
    let cat = c.categories.iter().find(|x| x.slug == f.category);
    format!(
        r#"<form class="vj-card vj-alert-box" method="post" action="{a}"><h3>{h}</h3><p class="vj-muted">{p}</p>{g}
<input type="hidden" name="keywords" value="{kw}"><input type="hidden" name="location" value="{loc}"><input type="hidden" name="category_id" value="{cat}"><input type="hidden" name="job_type" value="{jt}"><input type="hidden" name="workplace" value="{wp}">
<label class="vj-sr" for="vj-alert-email">Email</label><input id="vj-alert-email" class="vj-input" name="email" type="email" required maxlength="191" placeholder="you@example.com" value="{email}" autocomplete="email">
<div class="vj-alert-row"><select class="vj-input" name="frequency" aria-label="How often"><option value="daily">Daily</option><option value="weekly">Weekly</option></select><button class="vj-btn" type="submit">Create alert</button></div>{fine}</form>"#,
        a = link("/jobs/alerts/"),
        h = if f.is_empty() { "Get new jobs by email" } else { "Get jobs like these by email" },
        p = esc(&if f.is_empty() {
            "One email with the newest jobs. Unsubscribe in one click.".to_string()
        } else {
            let a = rules::AlertInput {
                keywords: f.q.clone(),
                location: f.location.clone(),
                job_type: f.job_type.unwrap_or("").into(),
                workplace: f.workplace.unwrap_or("").into(),
                ..Default::default()
            };
            format!("{} — as soon as they're posted.", a.describe(cat.map(|c| c.name.as_str())))
        }),
        g = guard_fields(),
        kw = esc(&f.q),
        loc = esc(&f.location),
        cat = esc(cat.map(|c| c.id.as_str()).unwrap_or("")),
        jt = f.job_type.unwrap_or(""),
        wp = f.workplace.unwrap_or(""),
        email = esc(c.member.as_ref().map(|m| m.email.as_str()).unwrap_or("")),
        fine = if compact { "" } else { r#"<p class="vj-fine">We'll send one email to confirm first.</p>"# },
    )
}

// ---------------------------------------------------------------------------
// the board
// ---------------------------------------------------------------------------

fn search_form(c: &Ctx, f: &Filters, places: &[(String, i64)], action: &str) -> String {
    let cats: String = std::iter::once(opt("", "All categories", &f.category))
        .chain(c.categories.iter().map(|x| opt(&x.slug, &x.name, &f.category)))
        .collect();
    let types: String = std::iter::once(opt("", "Any type", f.job_type.unwrap_or("")))
        .chain(rules::JOB_TYPES.iter().map(|t| opt(t.0, t.1, f.job_type.unwrap_or(""))))
        .collect();
    let workplaces: String = std::iter::once(opt("", "On-site, hybrid or remote", f.workplace.unwrap_or("")))
        .chain(Workplace::ALL.iter().map(|w| opt(w.key(), w.label(), f.workplace.unwrap_or(""))))
        .collect();
    let levels: String = rules::EXPERIENCE.iter().map(|(k, l)| opt(k, l, f.experience.unwrap_or(""))).collect();
    let sorts: String = rules::SORTS.iter().map(|(k, l)| opt(k, l, f.sort)).collect();
    let place_list: String = places.iter().map(|(p, _)| format!(r#"<option value="{}">"#, esc(p))).collect();
    let more_open = f.experience.is_some() || f.min_salary > 0 || !f.sort.is_empty();
    format!(
        r#"<form class="vj-search" method="get" action="{action}" role="search">
<div class="vj-search-main"><label class="vj-field vj-field-q"><span class="vj-field-ic" aria-hidden="true">⌕</span><span class="vj-sr">Keywords</span><input name="q" value="{q}" placeholder="Job title, skill or company" autocomplete="off"></label>
<label class="vj-field vj-field-loc"><span class="vj-field-ic" aria-hidden="true">⌖</span><span class="vj-sr">Location</span><input name="location" value="{loc}" placeholder="City, country or “remote”" list="vj-places" autocomplete="off"></label><datalist id="vj-places">{place_list}</datalist>
<button class="vj-btn vj-btn-lg" type="submit">Find jobs</button></div>
<div class="vj-search-filters"><select name="category" aria-label="Category">{cats}</select><select name="type" aria-label="Job type">{types}</select><select name="workplace" aria-label="Workplace">{workplaces}</select>
<details class="vj-more"{open}><summary>More</summary><div class="vj-more-body"><select name="experience" aria-label="Level">{levels}</select>
<label class="vj-inline">Paying at least <input name="min_salary" inputmode="numeric" value="{ms}" placeholder="a year" aria-label="Minimum yearly salary"></label>
<label class="vj-inline">Sort <select name="sort">{sorts}</select></label></div></details></div></form>"#,
        q = esc(&f.q),
        loc = esc(&f.location),
        open = if more_open { " open" } else { "" },
        ms = if f.min_salary > 0 { (f.min_salary / 100).to_string() } else { String::new() },
    )
}

async fn board(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let c = match open(&state, &headers, &q, BASE).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let f = Filters::from_query(|k| q.get(k).cloned());
    results(&state, &headers, &c, f, BASE, None).await
}

async fn category_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}category/{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(cat) = c.categories.iter().find(|x| x.slug == slug).cloned() else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    let mut f = Filters::from_query(|k| q.get(k).cloned());
    f.category = cat.slug.clone();
    results(&state, &headers, &c, f, &path, Some(&cat)).await
}

async fn results(
    state: &AppState,
    headers: &HeaderMap,
    c: &Ctx,
    mut f: Filters,
    path: &str,
    cat: Option<&repo::Category>,
) -> Response {
    // An unknown category is no category.
    let category = c.categories.iter().find(|x| x.slug == f.category).cloned();
    if category.is_none() {
        f.category = String::new();
    }
    let per = c.s.per_page;
    let terms = vuuut_core::directory::search_terms(&f.q);
    let (list, total) = repo::browse(
        &state.db,
        &repo::Browse {
            terms: &terms,
            category_id: category.as_ref().map(|x| x.id.as_str()),
            job_type: f.job_type,
            workplace: f.workplace,
            experience: f.experience,
            location: Some(f.location.as_str()).filter(|l| !l.is_empty()),
            min_salary: f.min_salary,
            public: true,
            hide_filled: c.s.hide_filled,
            sort: f.sort,
            limit: per,
            offset: (f.page - 1) * per,
            ..Default::default()
        },
    )
    .await
    .unwrap_or_default();
    let places = repo::locations(&state.db).await;
    let pages = ((total + per - 1) / per).max(1);
    // On a category's own page the category is in the address, not the query.
    let mut fq = f.clone();
    if cat.is_some() {
        fq.category = String::new();
    }
    let page_link = |n: i64| {
        let qs = fq.query_string(n);
        if qs.is_empty() {
            link(path)
        } else {
            format!("{}?{qs}", link(path))
        }
    };
    let pager = if pages > 1 {
        let mut out = String::new();
        if f.page > 1 {
            out.push_str(&format!(
                r#"<a class="vj-page" href="{}" rel="prev">‹ Newer</a>"#,
                esc(&page_link(f.page - 1))
            ));
        }
        out.push_str(&format!(r#"<span class="vj-muted">Page {} of {pages}</span>"#, f.page));
        if f.page < pages {
            out.push_str(&format!(
                r#"<a class="vj-page" href="{}" rel="next">Older ›</a>"#,
                esc(&page_link(f.page + 1))
            ));
        }
        format!(r#"<nav class="vj-pager">{out}</nav>"#)
    } else {
        String::new()
    };
    let heading = match (cat, f.workplace) {
        (Some(x), Some("remote")) => format!("Remote {} jobs", x.name),
        (Some(x), _) => format!("{} jobs", x.name),
        (None, Some("remote")) => "Remote jobs".into(),
        (None, _) if !f.location.is_empty() => format!("Jobs in {}", f.location),
        _ => c.s.title.clone(),
    };
    let templates = theme_templates(state, &["jobs/index"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("heading".into(), json!(heading));
        data.insert(
            "intro".into(),
            json!(match cat {
                Some(x) => x.description.clone(),
                None if f.is_empty() => c.s.intro.clone(),
                None => String::new(),
            }),
        );
        data.insert("total".into(), json!(total));
        data.insert("list".into(), json!(list.iter().map(|j| job_json(c, j)).collect::<Vec<_>>()));
        data.insert(
            "category".into(),
            cat.map(|x| repo::category_json(&c.s, x, total)).unwrap_or(serde_json::Value::Null),
        );
        data.insert("searching".into(), json!(!f.is_empty()));
        data.insert("filters".into(), json!({ "q": f.q, "location": f.location, "workplace": f.workplace, "type": f.job_type, "experience": f.experience }));
        data.insert(
            "pagination".into(),
            json!({
                "page": f.page, "pages": pages,
                "prev_url": if f.page > 1 { json!(page_link(f.page - 1)) } else { serde_json::Value::Null },
                "next_url": if f.page < pages { json!(page_link(f.page + 1)) } else { serde_json::Value::Null },
            }),
        );
        data.insert(
            "forms".into(),
            json!({ "search": search_form(c, &f, &places, &link(path)), "alert": alert_box(c, &f, true) }),
        );
        return theme_page(state, headers, c, path, &heading, &c.s.intro, None, &templates, data).await;
    }
    let counts = repo::category_counts(&state.db, true).await;
    let side_cats: String = c
        .categories
        .iter()
        .map(|x| {
            format!(
                r#"<a class="vj-side-cat{on}" href="{u}"><span class="vj-dot tint-{tint}"></span>{n}<span class="vj-muted">{k}</span></a>"#,
                on = if category.as_ref().is_some_and(|y| y.id == x.id) { " on" } else { "" },
                u = link(&format!("/jobs/category/{}/", x.slug)),
                tint = esc(&x.tint),
                n = esc(&x.name),
                k = counts.get(&x.id).copied().unwrap_or(0),
            )
        })
        .collect();
    let post_cta = if c.s.submissions != Submissions::Off {
        format!(
            r#"<div class="vj-card vj-post-cta"><h3>Hiring?</h3><p class="vj-muted">Post a job and reach people looking for exactly that role.</p><a class="vj-btn vj-btn-ghost vj-btn-wide" href="{}">Post a job</a></div>"#,
            link("/jobs/post/")
        )
    } else {
        String::new()
    };
    let intro = match cat {
        Some(x) if !x.description.is_empty() => format!(r#"<p class="vj-lede">{}</p>"#, esc(&x.description)),
        None if f.is_empty() && !c.s.intro.is_empty() => format!(r#"<p class="vj-lede">{}</p>"#, esc(&c.s.intro)),
        _ => String::new(),
    };
    let rows: String = list.iter().map(|j| row(c, j)).collect();
    let empty = if list.is_empty() {
        format!(
            r#"<div class="vj-empty"><b>{}</b><p class="vj-muted">Try fewer filters or a wider place — or let us email you when something matching is posted.</p></div>"#,
            if f.is_empty() && cat.is_none() {
                "No jobs on the board right now."
            } else {
                "No jobs match that search yet."
            }
        )
    } else {
        String::new()
    };
    let main = format!(
        r#"<header class="vj-hero"><h1>{h}</h1>{intro}</header>{form}
<div class="vj-layout"><section class="vj-results" aria-label="Jobs"><div class="vj-results-head"><span>{n}</span><a class="vj-link" href="{rss}">RSS</a></div>
<div class="vj-list">{rows}</div>{empty}{pager}</section>
<aside class="vj-side">{alert}{post_cta}{cats}</aside></div>"#,
        h = esc(&heading),
        form = search_form(c, &f, &places, &link(path)),
        n = esc(&format!("{total} {}", if total == 1 { "job" } else { "jobs" })),
        rss = link("/jobs/feed/"),
        alert = alert_box(c, &f, true),
        cats = if side_cats.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="vj-card"><h3>Categories</h3><div class="vj-side-cats">{side_cats}</div></div>"#)
        },
    );
    let active = if f.workplace == Some("remote") { "remote" } else { "jobs" };
    page(state, headers, path, &heading, &c.s.intro, None, shell(c, active, &main)).await
}

// ---------------------------------------------------------------------------
// a job
// ---------------------------------------------------------------------------

async fn job_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(j) = repo::by_slug(&state.db, &slug).await.filter(|j| j.is_live(&c.today)) else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    repo::add_view(&state.db, &j.id).await;
    let company = c.company(&j).cloned();
    let category = c.category(&j).cloned();
    let open_now = j.is_open(&c.today);
    let salary = if c.s.show_salary { j.salary_label(&c.s.currency) } else { String::new() };

    // Facts in the side card.
    let mut facts: Vec<(&str, String)> = Vec::new();
    if !salary.is_empty() {
        facts.push(("Salary", salary.clone()));
    }
    facts.push(("Job type", j.type_labels().join(", ")));
    facts.push(("Location", j.location_label()));
    let level = rules::experience_label(&j.experience);
    if !level.is_empty() {
        facts.push(("Level", level.to_string()));
    }
    if j.positions > 1 {
        facts.push(("Openings", j.positions.to_string()));
    }
    if let Some(cat) = &category {
        facts.push(("Category", cat.name.clone()));
    }
    if let Some(p) = &j.published_at {
        facts.push(("Posted", human_date(p)));
    }
    if !j.deadline.is_empty() {
        facts.push(("Apply by", human_date(&j.deadline)));
    }
    let facts_html: String = facts
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!("<div><dt>{k}</dt><dd>{}</dd></div>", esc(v)))
        .collect();

    let apply_button = if !open_now {
        String::new()
    } else {
        match j.apply_method() {
            ApplyMethod::Form if c.s.applications => {
                r##"<a class="vj-btn vj-btn-lg vj-btn-wide" href="#apply">Apply now</a>"##.to_string()
            }
            ApplyMethod::Form => String::new(),
            ApplyMethod::Email => format!(
                r#"<a class="vj-btn vj-btn-lg vj-btn-wide" href="mailto:{e}?subject={s}">Apply by email</a><p class="vj-fine">Send your CV to {e}</p>"#,
                e = esc(&j.apply_email),
                s = esc(&vuuut_core::social_media::encode(&format!("Application: {}", j.title))),
            ),
            ApplyMethod::Url => format!(
                r#"<a class="vj-btn vj-btn-lg vj-btn-wide" href="{}" target="_blank" rel="noopener nofollow">Apply on company site ↗</a>"#,
                esc(&j.apply_url)
            ),
        }
    };
    let status_note = if j.is_filled() {
        r#"<p class="vj-closed">This position has been filled.</p>"#.to_string()
    } else if rules::past_deadline(&j.deadline, &c.today) {
        r#"<p class="vj-closed">Applications for this job have closed.</p>"#.to_string()
    } else {
        String::new()
    };

    let skills: String =
        j.skill_list().iter().map(|s| format!(r#"<span class="vj-skill">{}</span>"#, esc(s))).collect();
    let benefits: String = j.benefit_list().iter().map(|b| format!("<li>{}</li>", esc(b))).collect();

    let application = if open_now && c.s.applications && j.apply_method() == ApplyMethod::Form {
        application_form(&c, &j)
    } else {
        String::new()
    };

    let company_card = match &company {
        Some(co) => format!(
            r#"<div class="vj-card vj-company-card"><div class="vj-company-head">{logo}<div><b>{n}</b><span class="vj-muted">{tag}</span></div></div>{facts}<div class="vj-row-btns"><a class="vj-link" href="{u}">All jobs at {n} →</a>{web}</div></div>"#,
            logo = logo(Some(co), false),
            n = esc(&co.name),
            tag = esc(&co.tagline),
            facts = {
                let bits: Vec<String> = [
                    co.industry.clone(),
                    if co.size.is_empty() { String::new() } else { format!("{} people", co.size) },
                    co.location.clone(),
                ]
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect();
                if bits.is_empty() {
                    String::new()
                } else {
                    format!(r#"<p class="vj-muted vj-small">{}</p>"#, esc(&bits.join(" · ")))
                }
            },
            u = link(&format!("/jobs/company/{}/", co.slug)),
            web = if co.website.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<a class="vj-link" href="{}" target="_blank" rel="noopener nofollow">Website ↗</a>"#,
                    esc(&co.website)
                )
            },
        ),
        None => String::new(),
    };

    let similar = {
        let (others, _) = repo::browse(
            &state.db,
            &repo::Browse {
                public: true,
                hide_filled: true,
                category_id: j.category_id.as_deref(),
                limit: 5,
                ..Default::default()
            },
        )
        .await
        .unwrap_or_default();
        let rows: String = others.iter().filter(|o| o.id != j.id).take(4).map(|o| row(&c, o)).collect();
        if rows.is_empty() {
            String::new()
        } else {
            format!(r#"<section class="vj-section"><h2>Similar jobs</h2><div class="vj-list">{rows}</div></section>"#)
        }
    };

    let abs = vuuut_core::url::absolute(&state.site_url(), &job_url(&j));
    let ld = job_posting_ld(&state, &c, &j, company.as_ref(), &abs);

    let templates = theme_templates(&state, &["jobs/job"]).await;
    if !templates.is_empty() {
        let (others, _) = repo::browse(
            &state.db,
            &repo::Browse {
                public: true,
                hide_filled: true,
                category_id: j.category_id.as_deref(),
                limit: 5,
                ..Default::default()
            },
        )
        .await
        .unwrap_or_default();
        let mut jj = job_json(&c, &j);
        jj["description_html"] = json!(j.description_markup());
        jj["facts"] = json!(facts
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| json!({ "label": k, "value": v }))
            .collect::<Vec<_>>());
        jj["closed"] = if j.is_filled() {
            json!("This position has been filled.")
        } else if rules::past_deadline(&j.deadline, &c.today) {
            json!("Applications for this job have closed.")
        } else {
            serde_json::Value::Null
        };
        jj["apply"] = if !open_now {
            serde_json::Value::Null
        } else {
            match j.apply_method() {
                ApplyMethod::Form if c.s.applications => {
                    json!({ "method": "form", "url": "#apply", "label": "Apply now" })
                }
                ApplyMethod::Form => serde_json::Value::Null,
                ApplyMethod::Email => {
                    json!({ "method": "email", "email": j.apply_email, "url": format!("mailto:{}?subject={}", j.apply_email, vuuut_core::social_media::encode(&format!("Application: {}", j.title))), "label": "Apply by email" })
                }
                ApplyMethod::Url => {
                    json!({ "method": "url", "url": j.apply_url, "label": "Apply on company site", "external": true })
                }
            }
        };
        jj["share_url"] = json!(abs);
        let mut data = serde_json::Map::new();
        data.insert("job".into(), jj);
        data.insert(
            "company".into(),
            company.as_ref().map(|co| repo::company_json(&c.s, co, 0)).unwrap_or(serde_json::Value::Null),
        );
        data.insert(
            "similar".into(),
            json!(others.iter().filter(|o| o.id != j.id).take(4).map(|o| job_json(&c, o)).collect::<Vec<_>>()),
        );
        data.insert("forms".into(), json!({
            "apply": application,
            "alert": alert_box(&c, &Filters { category: category.as_ref().map(|x| x.slug.clone()).unwrap_or_default(), ..Default::default() }, true),
            "json_ld": format!(r#"<script type="application/ld+json">{}</script>"#, ld.to_string().replace('<', "\\u003c")),
        }));
        let title = if j.seo_title.is_empty() {
            format!("{}{}", j.title, company.as_ref().map(|co| format!(" at {}", co.name)).unwrap_or_default())
        } else {
            j.seo_title.clone()
        };
        let excerpt = if !j.seo_description.is_empty() {
            j.seo_description.clone()
        } else if !j.summary.is_empty() {
            j.summary.clone()
        } else {
            j.description.chars().take(160).collect()
        };
        let image = company.as_ref().map(|co| co.logo.clone()).filter(|l| !l.is_empty());
        return theme_page(&state, &headers, &c, &path, &title, &excerpt, image, &templates, data).await;
    }

    let main = format!(
        r#"<nav class="vj-crumbs"><a href="{home}">{t}</a>{crumb_cat}<span aria-current="page">{title}</span></nav>
<header class="vj-job-head">{logo}<div class="vj-job-head-main"><span class="vj-row-company">{cname}{badges}</span><h1>{title}</h1>
<p class="vj-job-meta"><span>{loc}</span>{types}{sal}</p></div></header>
<div class="vj-detail"><div class="vj-detail-main">{status_note}{summary}<section class="vj-section vj-prose">{desc}</section>{skills}{benefits}{application}{similar}</div>
<aside class="vj-detail-side"><div class="vj-card vj-apply-card"><dl class="vj-facts">{facts_html}</dl>{apply_button}<div class="vj-share"><button type="button" class="vj-link" data-share="{abs}">Share</button><button type="button" class="vj-link" data-copy="{abs}">Copy link</button></div></div>{company_card}{alert}</aside></div>
<script type="application/ld+json">{ld}</script>"#,
        home = link(BASE),
        t = esc(&c.s.title),
        crumb_cat = category
            .as_ref()
            .map(|x| format!(r#" › <a href="{}">{}</a>"#, link(&format!("/jobs/category/{}/", x.slug)), esc(&x.name)))
            .unwrap_or_default()
            + " › ",
        title = esc(&j.title),
        logo = logo(company.as_ref(), true),
        cname = company
            .as_ref()
            .map(|co| format!(r#"<a href="{}">{}</a>"#, link(&format!("/jobs/company/{}/", co.slug)), esc(&co.name)))
            .unwrap_or_default(),
        badges = [
            j.is_featured().then_some(r#"<span class="vj-badge vj-badge-feat">Featured</span>"#),
            j.is_filled().then_some(r#"<span class="vj-badge vj-badge-filled">Filled</span>"#)
        ]
        .into_iter()
        .flatten()
        .collect::<String>(),
        loc = esc(&j.location_label()),
        types = type_chips(&j),
        sal = if salary.is_empty() {
            String::new()
        } else {
            format!(r#"<span class="vj-salary">{}</span>"#, esc(&salary))
        },
        summary = if j.summary.is_empty() {
            String::new()
        } else {
            format!(r#"<p class="vj-summary">{}</p>"#, esc(&j.summary))
        },
        desc = j.description_markup(),
        skills = if skills.is_empty() {
            String::new()
        } else {
            format!(r#"<section class="vj-section"><h2>Skills</h2><div class="vj-skills">{skills}</div></section>"#)
        },
        benefits = if benefits.is_empty() {
            String::new()
        } else {
            format!(r#"<section class="vj-section"><h2>Benefits</h2><ul class="vj-benefits">{benefits}</ul></section>"#)
        },
        abs = esc(&abs),
        alert = alert_box(
            &c,
            &Filters { category: category.as_ref().map(|x| x.slug.clone()).unwrap_or_default(), ..Default::default() },
            true
        ),
        ld = ld.to_string().replace('<', "\\u003c"),
    );
    let title = if j.seo_title.is_empty() {
        format!("{}{}", j.title, company.as_ref().map(|co| format!(" at {}", co.name)).unwrap_or_default())
    } else {
        j.seo_title.clone()
    };
    let excerpt = if !j.seo_description.is_empty() {
        j.seo_description.clone()
    } else if !j.summary.is_empty() {
        j.summary.clone()
    } else {
        j.description.chars().take(160).collect()
    };
    let image = company.as_ref().map(|co| co.logo.clone()).filter(|l| !l.is_empty());
    page(&state, &headers, &path, &title, &excerpt, image, shell(&c, "jobs", &main)).await
}

/// `JobPosting` — what Google for Jobs reads. Only what the page shows.
fn job_posting_ld(
    state: &AppState,
    c: &Ctx,
    j: &repo::Job,
    company: Option<&repo::Company>,
    url: &str,
) -> serde_json::Value {
    let types: Vec<&str> =
        j.type_keys().iter().filter_map(|k| rules::JOB_TYPES.iter().find(|t| t.0 == *k)).map(|t| t.2).collect();
    let site = state.settings.get_str("title").unwrap_or_default();
    let mut ld = json!({
        "@context": "https://schema.org/",
        "@type": "JobPosting",
        "title": j.title,
        "description": j.description_markup(),
        "url": url,
        "datePosted": j.published_at.as_deref().map(|d| d.get(..10).unwrap_or(d).to_string()),
        "employmentType": if types.len() == 1 { json!(types[0]) } else { json!(types) },
        "hiringOrganization": match company {
            Some(co) => json!({ "@type": "Organization", "name": co.name, "sameAs": if co.website.is_empty() { serde_json::Value::Null } else { json!(co.website) }, "logo": if co.logo.is_empty() { serde_json::Value::Null } else { json!(vuuut_core::url::absolute(&state.site_url(), &co.logo)) } }),
            None => json!({ "@type": "Organization", "name": site }),
        },
        "directApply": j.apply_method() == ApplyMethod::Form && c.s.applications,
        "identifier": { "@type": "PropertyValue", "name": company.map(|co| co.name.clone()).unwrap_or(site), "value": j.id },
    });
    let o = ld.as_object_mut().expect("object");
    let valid = if !j.deadline.is_empty() { &j.deadline } else { &j.expires_at };
    if !valid.is_empty() {
        o.insert("validThrough".into(), json!(format!("{valid}T23:59:59")));
    }
    if j.workplace() == Workplace::Remote {
        o.insert("jobLocationType".into(), json!("TELECOMMUTE"));
        o.insert("applicantLocationRequirements".into(), json!({ "@type": "Country", "name": if j.remote_region.is_empty() { if j.country.is_empty() { "Anywhere".to_string() } else { j.country.clone() } } else { j.remote_region.clone() } }));
    }
    if !j.city.is_empty() || !j.country.is_empty() {
        o.insert("jobLocation".into(), json!({ "@type": "Place", "address": { "@type": "PostalAddress", "addressLocality": j.city, "addressRegion": j.region, "addressCountry": j.country } }));
    }
    if c.s.show_salary && j.salary_hidden == 0 && (j.salary_min_cents > 0 || j.salary_max_cents > 0) {
        let unit = rules::salary_period(&j.salary_period).3;
        let value = match (j.salary_min_cents > 0, j.salary_max_cents > 0) {
            (true, true) => {
                json!({ "@type": "QuantitativeValue", "minValue": j.salary_min_cents as f64 / 100.0, "maxValue": j.salary_max_cents as f64 / 100.0, "unitText": unit })
            }
            (true, false) => {
                json!({ "@type": "QuantitativeValue", "minValue": j.salary_min_cents as f64 / 100.0, "unitText": unit })
            }
            _ => {
                json!({ "@type": "QuantitativeValue", "maxValue": j.salary_max_cents as f64 / 100.0, "unitText": unit })
            }
        };
        o.insert("baseSalary".into(), json!({ "@type": "MonetaryAmount", "currency": c.s.currency, "value": value }));
    }
    if !j.skills.is_empty() {
        o.insert("skills".into(), json!(j.skill_list().join(", ")));
    }
    ld
}

fn application_form(c: &Ctx, j: &repo::Job) -> String {
    let questions: String = j
        .question_list()
        .iter()
        .enumerate()
        .map(|(i, q)| format!(r#"<label class="vj-label">{q}<textarea class="vj-input" name="answer_{i}" rows="3" required maxlength="2000"></textarea></label>"#, q = esc(q)))
        .collect();
    let resume = match c.s.resume {
        ResumeMode::Off => String::new(),
        m => format!(
            r#"<label class="vj-drop" data-drop><input type="file" name="resume" accept=".pdf,.doc,.docx,.odt,.rtf,application/pdf"{req}><span class="vj-drop-ic" aria-hidden="true">⇪</span><span class="vj-drop-text" data-drop-text><b>Upload your CV{opt}</b><span class="vj-muted">PDF, Word, OpenDocument or RTF · up to 5 MB</span></span></label>"#,
            req = if m == ResumeMode::Required { " required" } else { "" },
            opt = if m == ResumeMode::Optional { " (optional)" } else { "" },
        ),
    };
    let m = c.member.as_ref();
    format!(
        r#"<section class="vj-section vj-apply" id="apply"><h2>Apply for this job</h2>
<form class="vj-card vj-apply-form" method="post" action="{a}" enctype="multipart/form-data" data-apply>{g}
<div class="vj-grid2"><label class="vj-label">Full name<input class="vj-input" name="name" required maxlength="120" autocomplete="name" value="{name}"></label>
<label class="vj-label">Email<input class="vj-input" name="email" type="email" required maxlength="191" autocomplete="email" value="{email}"></label></div>
<div class="vj-grid2"><label class="vj-label">Phone <small>(optional)</small><input class="vj-input" name="phone" type="tel" maxlength="40" autocomplete="tel"></label>
<label class="vj-label">Where are you based? <small>(optional)</small><input class="vj-input" name="location" maxlength="120" autocomplete="address-level2"></label></div>
{resume}
<div class="vj-grid2"><label class="vj-label">LinkedIn <small>(optional)</small><input class="vj-input" name="linkedin" type="url" maxlength="500" placeholder="https://linkedin.com/in/…"></label>
<label class="vj-label">Website or portfolio <small>(optional)</small><input class="vj-input" name="portfolio" type="url" maxlength="500" placeholder="https://"></label></div>
<label class="vj-label">Cover letter <small>(optional)</small><textarea class="vj-input" name="cover_letter" rows="6" maxlength="8000" placeholder="Why this role, and why you?"></textarea></label>
{questions}
<button class="vj-btn vj-btn-lg" type="submit" data-submit>Send application</button>
<p class="vj-fine">Your application goes to the hiring team for this job only.</p></form></section>"#,
        a = link(&format!("/jobs/{}/apply/", j.slug)),
        g = guard_fields(),
        name = esc(m.and_then(|m| m.name.clone()).as_deref().unwrap_or("")),
        email = esc(m.map(|m| m.email.as_str()).unwrap_or("")),
    )
}

/// A multipart form's text fields and its one file.
struct Parts {
    fields: HashMap<String, String>,
    file: Option<(String, Vec<u8>)>,
}

async fn read_parts(mut m: Multipart) -> Result<Parts, String> {
    let mut fields = HashMap::new();
    let mut file = None;
    while let Ok(Some(field)) = m.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name.is_empty() {
            continue;
        }
        match field.file_name().map(str::to_string) {
            Some(file_name) if name == "resume" => {
                let bytes = field.bytes().await.map_err(|_| "Your CV can be up to 5 MB.".to_string())?;
                if !bytes.is_empty() {
                    file = Some((file_name, bytes.to_vec()));
                }
            }
            Some(_) => {}
            None => {
                let text = field.text().await.unwrap_or_default();
                if fields.len() < 40 {
                    fields.insert(name, text);
                }
            }
        }
    }
    Ok(Parts { fields, file })
}

async fn apply(
    State(state): State<AppState>,
    vuuut_api::brute::ClientAddr(peer): vuuut_api::brute::ClientAddr,
    headers: HeaderMap,
    Path(slug): Path<String>,
    multipart: Multipart,
) -> Response {
    let back = format!("{BASE}{slug}/#apply");
    let s = Settings::read(|k| state.settings.get_str(k));
    if !s.enabled || !s.applications {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    // Each application stores a file and sends a copy to an address the sender
    // typed. The limits below are per address, which a script makes up afresh.
    const PER_IP: vuuut_api::brute::Budget =
        vuuut_api::brute::Budget { free_retries: 20, min_wait: 600_000, max_wait: 3_600_000, lifetime: 3600 };
    let ip = vuuut_api::brute::client_ip_for(&state, &headers, peer);
    if vuuut_api::brute::check(&state.db, &format!("jobs:apply_ip:{ip}"), &PER_IP).await.is_err() {
        return back_to(&back, "error", "Please wait a little before sending another application.");
    }
    let today = today();
    let Some(j) =
        repo::by_slug(&state.db, &slug).await.filter(|j| j.is_open(&today) && j.apply_method() == ApplyMethod::Form)
    else {
        return back_to(BASE, "error", "That job is no longer taking applications.");
    };
    let parts = match read_parts(multipart).await {
        Ok(p) => p,
        Err(m) => return back_to(&back, "error", &m),
    };
    let field = |k: &str| parts.fields.get(k).cloned().unwrap_or_default();
    if looks_automated(&field("website"), &field("started")) {
        return back_to(&back, "ok", "Thanks — your application has been sent.");
    }
    let input = match rules::ApplicationInput::from_form(|k| parts.fields.get(k).cloned(), &j.question_list()) {
        Ok(i) => i,
        Err(m) => return back_to(&back, "error", &m),
    };
    if s.resume == ResumeMode::Required && parts.file.is_none() {
        return back_to(&back, "error", "Please attach your CV.");
    }
    if repo::already_applied(&state.db, &j.id, &input.email).await {
        return back_to(&back, "error", "You've already applied for this job with that email address.");
    }
    let since = vuuut_core::dates::to_db_string(&(Utc::now() - chrono::Duration::days(1)));
    if repo::applications_since(&state.db, &input.email, &since).await >= 10 {
        return back_to(&back, "error", "You've sent a lot of applications today. Please try again tomorrow.");
    }
    if vuuut_api::brute::check(
        &state.db,
        &format!("jobs:apply:{}", input.email.to_lowercase()),
        &vuuut_api::brute::Budget { free_retries: 10, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 },
    )
    .await
    .is_err()
    {
        return back_to(&back, "error", "Please wait a little before sending another application.");
    }
    let resume = match (&parts.file, s.resume) {
        (Some((name, bytes)), m) if m != ResumeMode::Off => {
            match vuuut_api::jobs::store_resume(&state, name, bytes).await {
                Ok(r) => Some(r),
                Err(m) => return back_to(&back, "error", &m),
            }
        }
        _ => None,
    };
    let id = match repo::insert_application(&state.db, &j, &input, resume.as_ref()).await {
        Ok(id) => id,
        Err(_) => {
            if let Some(r) = &resume {
                vuuut_api::jobs::delete_resume(&state, &r.path).await;
            }
            return back_to(&back, "error", "Your application could not be sent. Please try again.");
        }
    };
    let company = match &j.company_id {
        Some(cid) => repo::find_company(&state.db, cid).await,
        None => None,
    };
    vuuut_api::jobs::notify_application(&state, &s, &j, company.as_ref(), &id, &input, resume.as_ref()).await;
    back_to(&format!("{BASE}{slug}/"), "ok", "Thanks — your application has been sent. We've emailed you a copy.")
}

// ---------------------------------------------------------------------------
// companies
// ---------------------------------------------------------------------------

async fn companies_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}companies/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let counts = repo::company_counts(&state.db, true).await;
    let templates = theme_templates(&state, &["jobs/companies"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        let mut list: Vec<&repo::Company> = c.companies.iter().filter(|co| co.is_active()).collect();
        list.sort_by_key(|co| (co.featured == 0, std::cmp::Reverse(counts.get(&co.id).copied().unwrap_or(0))));
        data.insert(
            "companies".into(),
            json!(list
                .iter()
                .map(|co| repo::company_json(&c.s, co, counts.get(&co.id).copied().unwrap_or(0)))
                .collect::<Vec<_>>()),
        );
        return theme_page(&state, &headers, &c, &path, "Companies", "", None, &templates, data).await;
    }
    let cards: String = c
        .companies
        .iter()
        .filter(|co| co.is_active())
        .map(|co| {
            let n = counts.get(&co.id).copied().unwrap_or(0);
            format!(
                r#"<a class="vj-card vj-company-tile" href="{u}">{logo}<b>{name}</b><span class="vj-muted">{tag}</span><span class="vj-open">{n}</span></a>"#,
                u = link(&format!("/jobs/company/{}/", co.slug)),
                logo = logo(Some(co), true),
                name = esc(&co.name),
                tag = esc(if co.tagline.is_empty() { &co.industry } else { &co.tagline }),
                n = if n == 0 { "No open jobs".to_string() } else { format!("{n} open {}", if n == 1 { "job" } else { "jobs" }) },
            )
        })
        .collect();
    let main = format!(
        r#"<header class="vj-hero"><h1>Companies hiring</h1><p class="vj-lede">Who is on the board, and how many roles each has open.</p></header><div class="vj-company-grid">{}</div>"#,
        if cards.is_empty() { r#"<div class="vj-empty"><b>No companies yet.</b></div>"#.to_string() } else { cards }
    );
    page(&state, &headers, &path, "Companies", "", None, shell(&c, "companies", &main)).await
}

async fn company_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}company/{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(co) = c.companies.iter().find(|x| x.slug == slug && x.is_active()).cloned() else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    let (jobs, total) = repo::browse(
        &state.db,
        &repo::Browse {
            company_id: Some(&co.id),
            public: true,
            hide_filled: c.s.hide_filled,
            limit: 100,
            ..Default::default()
        },
    )
    .await
    .unwrap_or_default();
    let templates = theme_templates(&state, &["jobs/company"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("company".into(), repo::company_json(&c.s, &co, total));
        data.insert("list".into(), json!(jobs.iter().map(|j| job_json(&c, j)).collect::<Vec<_>>()));
        data.insert("total".into(), json!(total));
        let image = Some(co.logo.clone()).filter(|l| !l.is_empty());
        return theme_page(
            &state,
            &headers,
            &c,
            &path,
            &format!("Jobs at {}", co.name),
            &co.tagline,
            image,
            &templates,
            data,
        )
        .await;
    }
    let links: String = [
        (!co.website.is_empty()).then(|| ("Website", co.website.clone())),
        (!co.linkedin.is_empty()).then(|| ("LinkedIn", co.linkedin.clone())),
        (!co.twitter.is_empty()).then(|| ("X", co.twitter.clone())),
    ]
    .into_iter()
    .flatten()
    .map(|(l, u)| format!(r#"<a class="vj-chip" href="{}" target="_blank" rel="noopener nofollow">{l} ↗</a>"#, esc(&u)))
    .collect();
    let facts: Vec<String> = [
        co.industry.clone(),
        if co.size.is_empty() { String::new() } else { format!("{} people", co.size) },
        co.location.clone(),
    ]
    .into_iter()
    .filter(|x| !x.is_empty())
    .collect();
    let rows: String = jobs.iter().map(|j| row(&c, j)).collect();
    let main = format!(
        r#"<header class="vj-company-hero">{logo}<div><h1>{name}</h1>{tag}<p class="vj-muted">{facts}</p><div class="vj-row-btns">{links}</div></div></header>
<div class="vj-detail"><div class="vj-detail-main"><section class="vj-section"><h2>Open jobs <span class="vj-muted">{total}</span></h2><div class="vj-list">{rows}</div>{none}</section></div>
<aside class="vj-detail-side">{about}</aside></div>"#,
        logo = logo(Some(&co), true),
        name = esc(&co.name),
        tag = if co.tagline.is_empty() {
            String::new()
        } else {
            format!(r#"<p class="vj-lede">{}</p>"#, esc(&co.tagline))
        },
        facts = esc(&facts.join(" · ")),
        none = if jobs.is_empty() { r#"<div class="vj-empty"><b>No open jobs right now.</b></div>"# } else { "" },
        about = if co.description.is_empty() {
            String::new()
        } else {
            format!(
                r#"<div class="vj-card"><h3>About {}</h3><div class="vj-prose">{}</div></div>"#,
                esc(&co.name),
                vuuut_core::directory::paragraphs(&co.description)
            )
        },
    );
    let image = Some(co.logo.clone()).filter(|l| !l.is_empty());
    page(&state, &headers, &path, &format!("Jobs at {}", co.name), &co.tagline, image, shell(&c, "companies", &main))
        .await
}

// ---------------------------------------------------------------------------
// posting a job
// ---------------------------------------------------------------------------

async fn post_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}post/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if c.s.submissions == Submissions::Off {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    }
    let cats: String = std::iter::once(opt("", "Choose a category", ""))
        .chain(c.categories.iter().map(|x| opt(&x.id, &x.name, "")))
        .collect();
    let types: String = rules::JOB_TYPES
        .iter()
        .enumerate()
        .map(|(i, t)| {
            format!(
                r#"<label class="vj-check"><input type="checkbox" name="job_type" value="{}"{}> {}</label>"#,
                t.0,
                if i == 0 { " checked" } else { "" },
                esc(t.1)
            )
        })
        .collect();
    let workplaces: String = Workplace::ALL
        .iter()
        .map(|w| {
            format!(
                r#"<label class="vj-check"><input type="radio" name="workplace" value="{}"{}> {}</label>"#,
                w.key(),
                if *w == Workplace::Onsite { " checked" } else { "" },
                w.label()
            )
        })
        .collect();
    let periods: String = rules::SALARY_PERIODS.iter().map(|p| opt(p.0, &format!("per {}", p.0), "year")).collect();
    let levels: String = rules::EXPERIENCE.iter().map(|(k, l)| opt(k, l, "")).collect();
    let m = c.member.as_ref();
    let main = format!(
        r#"<header class="vj-hero"><h1>Post a job</h1><p class="vj-lede">{lede}</p></header>
<form class="vj-post" method="post" action="{a}">{g}
<section class="vj-card"><h2>The job</h2>
<label class="vj-label">Job title<input class="vj-input" name="title" required maxlength="160" placeholder="e.g. Senior product designer"></label>
<div class="vj-grid2"><label class="vj-label">Category<select class="vj-input" name="category_id">{cats}</select></label><label class="vj-label">Level<select class="vj-input" name="experience">{levels}</select></label></div>
<fieldset class="vj-fieldset"><legend>Job type</legend><div class="vj-checks">{types}</div></fieldset>
<fieldset class="vj-fieldset"><legend>Where</legend><div class="vj-checks">{workplaces}</div></fieldset>
<div class="vj-grid3"><label class="vj-label">City<input class="vj-input" name="city" maxlength="80"></label><label class="vj-label">State / region<input class="vj-input" name="region" maxlength="80"></label><label class="vj-label">Country<input class="vj-input" name="country" maxlength="60"></label></div>
<label class="vj-label">One-line summary <small>(shown in lists)</small><input class="vj-input" name="summary" maxlength="300"></label>
<label class="vj-label">Description<textarea class="vj-input" name="description" rows="10" required maxlength="20000" placeholder="What the role is, what they'll do, what you're looking for…"></textarea></label>
<label class="vj-label">Skills <small>(comma-separated)</small><input class="vj-input" name="skills" maxlength="400" placeholder="Interface design, user research, prototyping"></label>
<div class="vj-grid3"><label class="vj-label">Salary from<input class="vj-input" name="salary_min" inputmode="decimal" placeholder="{cur}"></label><label class="vj-label">Salary to<input class="vj-input" name="salary_max" inputmode="decimal" placeholder="{cur}"></label><label class="vj-label">Per<select class="vj-input" name="salary_period">{periods}</select></label></div>
</section>
<section class="vj-card"><h2>How to apply</h2>
<div class="vj-checks"><label class="vj-check"><input type="radio" name="apply_method" value="{form_k}" checked data-apply-method> Through this site</label><label class="vj-check"><input type="radio" name="apply_method" value="{email_k}" data-apply-method> By email</label><label class="vj-check"><input type="radio" name="apply_method" value="{url_k}" data-apply-method> On our website</label></div>
<div class="vj-grid2"><label class="vj-label">Applications email <small>(for email)</small><input class="vj-input" name="apply_email" type="email" maxlength="191"></label><label class="vj-label">Application page <small>(for website)</small><input class="vj-input" name="apply_url" type="url" maxlength="500" placeholder="https://"></label></div>
<label class="vj-label">Closing date <small>(optional)</small><input class="vj-input" name="deadline" type="date" min="{today}"></label>
</section>
<section class="vj-card"><h2>The company</h2>
<div class="vj-grid2"><label class="vj-label">Company name<input class="vj-input" name="company_name" required maxlength="160"></label><label class="vj-label">Website<input class="vj-input" name="company_website" type="url" maxlength="500" placeholder="https://"></label></div>
<div class="vj-grid2"><label class="vj-label">Tagline <small>(optional)</small><input class="vj-input" name="company_tagline" maxlength="200"></label><label class="vj-label">Logo address <small>(optional)</small><input class="vj-input" name="company_logo" type="url" maxlength="500" placeholder="https://…/logo.png"></label></div>
</section>
<section class="vj-card"><h2>You</h2>
<div class="vj-grid2"><label class="vj-label">Your name<input class="vj-input" name="your_name" required maxlength="120" value="{yn}" autocomplete="name"></label><label class="vj-label">Your email<input class="vj-input" name="your_email" type="email" required maxlength="191" value="{ye}" autocomplete="email"></label></div>
<p class="vj-fine">{fine}</p>
<button class="vj-btn vj-btn-lg" type="submit">{btn}</button></section></form>"#,
        lede = if c.s.submissions == Submissions::Review {
            "Tell us about the role. We'll review it and publish it on the board, usually within a working day."
        } else {
            "Tell us about the role. It goes live on the board as soon as you submit."
        },
        a = link("/jobs/post/"),
        g = guard_fields(),
        cur = esc(&c.s.currency),
        form_k = ApplyMethod::Form.key(),
        email_k = ApplyMethod::Email.key(),
        url_k = ApplyMethod::Url.key(),
        today = c.today,
        yn = esc(m.and_then(|m| m.name.clone()).as_deref().unwrap_or("")),
        ye = esc(m.map(|m| m.email.as_str()).unwrap_or("")),
        fine = format_args!(
            "The listing runs for {} days. We'll email you about it — nothing else.",
            if c.s.duration_days > 0 { c.s.duration_days.to_string() } else { "30".into() }
        ),
        btn = if c.s.submissions == Submissions::Review { "Submit for review" } else { "Publish job" },
    );
    let templates = theme_templates(&state, &["jobs/post"]).await;
    if !templates.is_empty() {
        // The same form, checked the same way on submit; the theme lays it out.
        let form = main.find(r#"<form class="vj-post""#).map(|i| main[i..].to_string()).unwrap_or_default();
        let mut data = serde_json::Map::new();
        data.insert("review".into(), json!(c.s.submissions == Submissions::Review));
        data.insert("duration_days".into(), json!(if c.s.duration_days > 0 { c.s.duration_days } else { 30 }));
        data.insert("currency".into(), json!(c.s.currency));
        data.insert("forms".into(), json!({ "post": form }));
        return theme_page(&state, &headers, &c, &path, "Post a job", "", None, &templates, data).await;
    }
    page(&state, &headers, &path, "Post a job", "", None, shell(&c, "post", &main)).await
}

async fn post_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    let back = format!("{BASE}post/");
    let s = Settings::read(|k| state.settings.get_str(k));
    if !s.enabled || s.submissions == Submissions::Off {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    let get1 = |k: &str| form.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone());
    if looks_automated(&get1("website").unwrap_or_default(), &get1("started").unwrap_or_default()) {
        return back_to(BASE, "ok", "Thanks — your job has been received.");
    }
    // Checkboxes repeat a name; the rules read them as one comma list.
    let get = |k: &str| -> Option<String> {
        if k == "job_type" {
            Some(form.iter().filter(|(x, _)| x == k).map(|(_, v)| v.as_str()).collect::<Vec<_>>().join(","))
        } else {
            get1(k)
        }
    };
    let categories = repo::categories(&state.db).await;
    let input = match rules::SubmissionInput::from_form(
        get,
        &today(),
        if s.duration_days > 0 { s.duration_days } else { rules::DEFAULT_DURATION },
        |id| categories.iter().any(|x| x.id == id),
    ) {
        Ok(i) => i,
        Err(m) => return back_to(&back, "error", &m),
    };
    let since = vuuut_core::dates::to_db_string(&(Utc::now() - chrono::Duration::days(1)));
    let posted_today = repo::submissions_since(&state.db, &input.job.submitter_email, &since).await;
    if posted_today >= 5 {
        return back_to(&back, "error", "You've posted several jobs today. Please wait for them to be reviewed.");
    }
    if vuuut_api::brute::check(
        &state.db,
        &format!("jobs:post:{}", input.job.submitter_email.to_lowercase()),
        &vuuut_api::brute::Budget { free_retries: 5, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 },
    )
    .await
    .is_err()
    {
        return back_to(&back, "error", "Please wait a little before posting another job.");
    }
    let live = s.submissions == Submissions::Publish;
    let mut company = input.company.clone();
    if live {
        company.status = "active".into();
    }
    let company_id = match repo::save_company(&state.db, None, &company).await {
        Ok(id) => id,
        Err(_) => return back_to(&back, "error", "Your job could not be saved. Please try again."),
    };
    let mut job = input.job.clone();
    job.company_id = Some(company_id);
    if live {
        job.status = "published".into();
    }
    let id = match repo::insert(&state.db, &job).await {
        Ok(id) => id,
        Err(_) => return back_to(&back, "error", "Your job could not be saved. Please try again."),
    };
    if let Some(saved) = repo::find(&state.db, &id).await {
        vuuut_api::jobs::notify_submission(&state, &s, &saved, &company.name, live).await;
        if live {
            return back_to(
                &format!("{BASE}{}/", saved.slug),
                "ok",
                "Your job is live. We've emailed you a link to it.",
            );
        }
    }
    back_to(BASE, "ok", "Thanks — your job has been received and will appear once it has been reviewed.")
}

// ---------------------------------------------------------------------------
// alerts
// ---------------------------------------------------------------------------

async fn alerts_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}alerts/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !c.s.alerts {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    }
    let cats: String = std::iter::once(opt("", "Any category", ""))
        .chain(c.categories.iter().map(|x| opt(&x.id, &x.name, "")))
        .collect();
    let types: String =
        std::iter::once(opt("", "Any type", "")).chain(rules::JOB_TYPES.iter().map(|t| opt(t.0, t.1, ""))).collect();
    let wps: String = std::iter::once(opt("", "On-site, hybrid or remote", ""))
        .chain(Workplace::ALL.iter().map(|w| opt(w.key(), w.label(), "")))
        .collect();
    let main = format!(
        r#"<div class="vj-narrow"><header class="vj-hero"><h1>Job alerts</h1><p class="vj-lede">Tell us what you're looking for. We'll email you new jobs that match — daily or weekly — and nothing else.</p></header>
<form class="vj-card vj-post" method="post" action="{a}">{g}
<label class="vj-label">Email<input class="vj-input" name="email" type="email" required maxlength="191" value="{email}" autocomplete="email"></label>
<div class="vj-grid2"><label class="vj-label">Keywords<input class="vj-input" name="keywords" maxlength="100" placeholder="e.g. designer, Rust, nurse"></label><label class="vj-label">Location<input class="vj-input" name="location" maxlength="80" placeholder="City or country"></label></div>
<div class="vj-grid3"><label class="vj-label">Category<select class="vj-input" name="category_id">{cats}</select></label><label class="vj-label">Job type<select class="vj-input" name="job_type">{types}</select></label><label class="vj-label">Where<select class="vj-input" name="workplace">{wps}</select></label></div>
<label class="vj-label">How often<select class="vj-input" name="frequency"><option value="daily">Daily</option><option value="weekly">Weekly</option></select></label>
<button class="vj-btn vj-btn-lg" type="submit">Create alert</button><p class="vj-fine">We'll send one email to confirm first. Every alert email has a one-click unsubscribe link.</p></form></div>"#,
        a = link("/jobs/alerts/"),
        g = guard_fields(),
        email = esc(c.member.as_ref().map(|m| m.email.as_str()).unwrap_or("")),
    );
    let templates = theme_templates(&state, &["jobs/alerts"]).await;
    if !templates.is_empty() {
        let form = main
            .find(r#"<form class="vj-card vj-post""#)
            .and_then(|i| main[i..].rfind("</form>").map(|e| main[i..i + e + 7].to_string()))
            .unwrap_or_default();
        let mut data = serde_json::Map::new();
        data.insert("forms".into(), json!({ "alert": form }));
        return theme_page(&state, &headers, &c, &path, "Job alerts", "", None, &templates, data).await;
    }
    page(&state, &headers, &path, "Job alerts", "", None, shell(&c, "alerts", &main)).await
}

async fn alert_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let back = format!("{BASE}alerts/");
    let s = Settings::read(|k| state.settings.get_str(k));
    if !s.enabled || !s.alerts {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    let done = "Almost there — check your inbox and confirm your alert.";
    if looks_automated(
        form.get("website").map(String::as_str).unwrap_or(""),
        form.get("started").map(String::as_str).unwrap_or(""),
    ) {
        return back_to(BASE, "ok", done);
    }
    let categories = repo::categories(&state.db).await;
    let input = match rules::AlertInput::from_form(|k| form.get(k).cloned(), |id| categories.iter().any(|x| x.id == id))
    {
        Ok(i) => i,
        Err(m) => return back_to(&back, "error", &m),
    };
    let since = vuuut_core::dates::to_db_string(&(Utc::now() - chrono::Duration::days(1)));
    if repo::alerts_since(&state.db, &input.email, &since).await >= 5
        || vuuut_api::brute::check(
            &state.db,
            &format!("jobs:alert:{}", input.email.to_lowercase()),
            &vuuut_api::brute::Budget { free_retries: 5, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 },
        )
        .await
        .is_err()
    {
        return back_to(
            &back,
            "error",
            "You've set up several alerts today. Please check your inbox for the confirmation emails.",
        );
    }
    match repo::upsert_alert(&state.db, &input).await {
        Ok(a) if a.status == "active" => back_to(BASE, "ok", "You already have that alert — it's active."),
        Ok(a) => {
            let cat =
                a.category_id.as_deref().and_then(|id| categories.iter().find(|x| x.id == id)).map(|x| x.name.as_str());
            vuuut_api::jobs::send_alert_confirmation(&state, &s, &a, cat).await;
            back_to(BASE, "ok", done)
        }
        Err(_) => back_to(&back, "error", "Your alert could not be saved. Please try again."),
    }
}

/// The confirm and unsubscribe links land on a page with one button, so a
/// mail scanner that follows links does not confirm or unsubscribe anybody.
async fn token_page(
    state: &AppState,
    headers: &HeaderMap,
    q: &HashMap<String, String>,
    token: &str,
    confirm: bool,
) -> Response {
    let path = format!("{BASE}alerts/{}/{token}/", if confirm { "confirm" } else { "unsubscribe" });
    let c = match open(state, headers, q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let alert = repo::alert_by_token(&state.db, token).await;
    let cat = |a: &repo::Alert| {
        a.category_id.as_deref().and_then(|id| c.categories.iter().find(|x| x.id == id)).map(|x| x.name.clone())
    };
    let body = match (&alert, confirm) {
        (None, _) => r#"<h1>That link has expired</h1><p class="vj-lede">The alert may already have been removed.</p>"#
            .to_string(),
        (Some(a), true) if a.status == "active" => format!(
            r#"<h1>Your alert is active</h1><p class="vj-lede">{}</p>"#,
            esc(&a.input().describe(cat(a).as_deref()))
        ),
        (Some(a), true) => format!(
            r#"<h1>Confirm your job alert</h1><p class="vj-lede">{what}, emailed {freq} to {email}.</p><form method="post" action="{act}"><button class="vj-btn vj-btn-lg" type="submit">Confirm alert</button></form>"#,
            what = esc(&a.input().describe(cat(a).as_deref())),
            freq = esc(&a.frequency),
            email = esc(&a.email),
            act = link(&path),
        ),
        (Some(a), false) => format!(
            r#"<h1>Unsubscribe?</h1><p class="vj-lede">You'll stop getting {what} at {email}.</p><form method="post" action="{act}"><button class="vj-btn vj-btn-lg" type="submit">Unsubscribe</button></form>"#,
            what = esc(&a.input().describe(cat(a).as_deref()).to_lowercase()),
            email = esc(&a.email),
            act = link(&path),
        ),
    };
    let templates = theme_templates(state, &["jobs/alert"]).await;
    if !templates.is_empty() {
        let kind = match (&alert, confirm) {
            (None, _) => "expired",
            (Some(a), true) if a.status == "active" => "active",
            (Some(_), true) => "confirm",
            (Some(_), false) => "unsubscribe",
        };
        let mut data = serde_json::Map::new();
        data.insert("kind".into(), json!(kind));
        data.insert("forms".into(), json!({ "token": body }));
        let mut r = theme_page(state, headers, &c, &path, "Job alert", "", None, &templates, data).await;
        r.headers_mut().insert(header::HeaderName::from_static("x-robots-tag"), HeaderValue::from_static("noindex"));
        return r;
    }
    let main = format!(
        r#"<div class="vj-narrow vj-card vj-token">{body}<p><a class="vj-link" href="{}">Browse jobs →</a></p></div>"#,
        link(BASE)
    );
    let mut r = page(state, headers, &path, "Job alert", "", None, shell(&c, "alerts", &main)).await;
    r.headers_mut().insert(header::HeaderName::from_static("x-robots-tag"), HeaderValue::from_static("noindex"));
    r
}

async fn alert_confirm_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    token_page(&state, &headers, &q, &token, true).await
}

async fn alert_unsubscribe_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    token_page(&state, &headers, &q, &token, false).await
}

async fn alert_confirm(State(state): State<AppState>, headers: HeaderMap, Path(token): Path<String>) -> Response {
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    match repo::alert_by_token(&state.db, &token).await {
        Some(a) => {
            let _ = repo::confirm_alert(&state.db, &a.id).await;
            back_to(BASE, "ok", "Your job alert is confirmed. New matching jobs will arrive by email.")
        }
        None => back_to(BASE, "error", "That link has expired."),
    }
}

async fn alert_unsubscribe(State(state): State<AppState>, headers: HeaderMap, Path(token): Path<String>) -> Response {
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    if let Some(a) = repo::alert_by_token(&state.db, &token).await {
        let _ = repo::delete_alert(&state.db, &a.id).await;
    }
    back_to(BASE, "ok", "You've been unsubscribed. No more job alerts will be sent.")
}

// ---------------------------------------------------------------------------
// RSS
// ---------------------------------------------------------------------------

async fn feed(State(state): State<AppState>) -> Response {
    let s = Settings::read(|k| state.settings.get_str(k));
    if !s.enabled {
        return StatusCode::NOT_FOUND.into_response();
    }
    let (jobs, _) = repo::browse(
        &state.db,
        &repo::Browse { public: true, hide_filled: true, sort: "newest", limit: 50, ..Default::default() },
    )
    .await
    .unwrap_or_default();
    let companies = repo::companies(&state.db, false).await;
    let site = state.site_url();
    let abs = |p: &str| vuuut_core::url::absolute(&site, p);
    let x = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let items: String = jobs
        .iter()
        .map(|j| {
            let company = j.company_id.as_deref().and_then(|id| companies.iter().find(|c| c.id == id)).map(|c| c.name.clone()).unwrap_or_default();
            let when = j.published_at.as_deref().and_then(vuuut_core::dates::from_db_string).unwrap_or_else(Utc::now);
            let title = if company.is_empty() { j.title.clone() } else { format!("{} at {company}", j.title) };
            format!(
                "<item><title>{}</title><link>{}</link><guid isPermaLink=\"false\">{}</guid><pubDate>{}</pubDate><description>{}</description></item>",
                x(&title),
                x(&abs(&job_url(j))),
                x(&j.id),
                when.format("%a, %d %b %Y %H:%M:%S +0000"),
                x(&[j.location_label(), if s.show_salary { j.salary_label(&s.currency) } else { String::new() }, j.summary.clone()].into_iter().filter(|v| !v.is_empty()).collect::<Vec<_>>().join(" · ")),
            )
        })
        .collect();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hostile_job_title_and_company_are_escaped_in_a_row() {
        let c = Ctx {
            s: Settings::default(),
            member: None,
            categories: vec![],
            companies: vec![repo::Company {
                id: "c".into(),
                name: "<img src=x onerror=alert(1)>".into(),
                status: "active".into(),
                ..Default::default()
            }],
            flash: None,
            today: "2026-11-30".into(),
        };
        let j = repo::Job {
            id: "j".into(),
            slug: "x".into(),
            title: "<script>alert(1)</script>".into(),
            company_id: Some("c".into()),
            status: "published".into(),
            job_types: "full_time".into(),
            workplace: "onsite".into(),
            ..Default::default()
        };
        let html = row(&c, &j);
        assert!(!html.contains("<script>") && !html.contains("<img src=x"));
        assert!(html.contains("&lt;script&gt;"));
    }

    #[test]
    fn a_pending_company_is_never_named_on_the_board() {
        let c = Ctx {
            s: Settings::default(),
            member: None,
            categories: vec![],
            companies: vec![repo::Company {
                id: "c".into(),
                name: "Not Yet Approved".into(),
                status: "pending".into(),
                ..Default::default()
            }],
            flash: None,
            today: "2026-11-30".into(),
        };
        let j = repo::Job { company_id: Some("c".into()), ..Default::default() };
        assert!(c.company(&j).is_none());
    }
}
