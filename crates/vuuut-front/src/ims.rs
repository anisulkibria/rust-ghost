//! The institute's website: `/institute/` (or wherever Settings moves it).
//!
//! A school, college or university, rendered inside the active theme's
//! layout with its own markup (`vi-`). The words follow the kind of
//! institute: a school's "Classes" and "Teachers" are a university's
//! "Programmes" and "Faculty".
//!
//! * `/institute/` — home: the institute, the head's message, programs,
//!   notices, the calendar and the ways in (apply, results, portal).
//! * `/institute/programs/` and `/institute/programs/{slug}/`.
//! * `/institute/departments/` and `/institute/departments/{slug}/`.
//! * `/institute/faculty/` and `/institute/faculty/{slug}/` — listed staff.
//! * `/institute/notices/` and `/institute/notices/{slug}/` — redirects: the
//!   institute's notices live in Tools → Notice board (see [`notice_boards`]).
//! * `/institute/calendar/` — the academic calendar (Tools → Calendars, `app = 'ims'`).
//! * `/institute/admissions/` — apply online; `/institute/admissions/status/`
//!   — an applicant checks their application with its reference and email.
//! * `/institute/results/` — published results, by admission number and
//!   date of birth.
//! * `/institute/portal/` — signed-in students and guardians: attendance,
//!   results, the timetable, fees (paid online through the store when a fee
//!   plan has a product), notices, and their online courses.
//!
//! A theme can take over the read-only pages with `ims/index.hbs`,
//! `ims/programs.hbs`, `ims/program.hbs`, `ims/departments.hbs`,
//! `ims/department.hbs`, `ims/faculty.hbs`, `ims/person.hbs`,
//! and `ims/calendar.hbs`; it gets the
//! data as JSON (`vuuut_db::repos::ims::*_json`) and an `institute` object
//! everywhere. The forms (admission, status, results) and the portal stay
//! here, so every check around personal data stays here too.
//!
//! Writes must come from this site, have an empty trap field, take a human
//! amount of time, and stay inside per-address caps. The lookups are rate
//! limited. Nothing here is page-cached.

use crate::routes::render_virtual_page_as;
use axum::{
    extract::{Form, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::get,
    Router,
};
use chrono::Utc;
use serde_json::json;
use std::collections::HashMap;
use vuuut_api::AppState;
use vuuut_core::ims::{self as rules, Settings};
use vuuut_db::repos::ims as repo;
use vuuut_db::repos::notices as notice_repo;

const BASE: &str = "/institute/";
static CSS: &str = include_str!("../assets/ims.css");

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

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/institute/", get(home))
        .route("/institute", get(|| async { Redirect::permanent(&link(BASE)) }))
        .route(
            "/institute/assets/{v}/ims.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/ims.css"),
                )
                    .into_response()
            }),
        )
        .route("/institute/programs/", get(programs_page))
        .route("/institute/programs/{slug}/", get(program_page))
        .route("/institute/departments/", get(departments_page))
        .route("/institute/departments/{slug}/", get(department_page))
        .route("/institute/faculty/", get(faculty_page))
        .route("/institute/faculty/{slug}/", get(person_page))
        .route("/institute/notices/", get(old_notices))
        .route("/institute/notices/{slug}/", get(old_notice))
        .route("/institute/calendar/", get(calendar_page))
        .route("/institute/admissions/", get(admissions_page).post(admissions_save))
        .route("/institute/admissions/status/", get(status_page).post(status_lookup))
        .route("/institute/results/", get(results_page).post(results_lookup))
        .route("/institute/portal/", get(portal_page))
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

/// Moves the institute to the address chosen in Settings.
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
        } else if (path == "/institute" || path.starts_with(BASE)) && req.method() == axum::http::Method::GET {
            return Redirect::permanent(&format!("{}{query}", vuuut_core::url::base(&paths.public_path(&path))))
                .into_response();
        }
    }
    PATHS.scope(paths, next.run(req)).await
}

fn assets() -> String {
    format!(r#"<link rel="stylesheet" href="{}">"#, link(&format!("/institute/assets/{}/ims.css", css_version())))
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

fn guard_fields() -> String {
    format!(
        r#"<input type="hidden" name="started" value="{}"><label class="vi-trap" aria-hidden="true">Website<input name="website" tabindex="-1" autocomplete="off"></label>"#,
        Utc::now().timestamp_millis()
    )
}

fn looks_automated(website: &str, started: &str) -> bool {
    !website.trim().is_empty()
        || started.parse::<i64>().map(|t| Utc::now().timestamp_millis() - t < rules::MIN_FILL_MS).unwrap_or(true)
}

fn money(s: &Settings, cents: i64) -> String {
    rules::amount(cents, &s.currency)
}

// ---------------------------------------------------------------------------
// context and rendering
// ---------------------------------------------------------------------------

struct Ctx {
    s: Settings,
    flash: Option<(bool, String)>,
}

async fn open(state: &AppState, headers: &HeaderMap, q: &HashMap<String, String>, path: &str) -> Result<Ctx, Response> {
    let s = vuuut_api::ims::settings(state);
    if !s.enabled {
        return Err(crate::render::error_page(state, StatusCode::NOT_FOUND, &public(path), headers.clone()).await);
    }
    let flash = q
        .get("ok")
        .map(|m| (false, m.chars().take(240).collect()))
        .or_else(|| q.get("error").map(|m| (true, m.chars().take(240).collect())));
    Ok(Ctx { s, flash })
}

async fn not_found(state: &AppState, headers: &HeaderMap, path: &str) -> Response {
    crate::render::error_page(state, StatusCode::NOT_FOUND, &public(path), headers.clone()).await
}

async fn theme_templates(state: &AppState, names: &[&str]) -> Vec<String> {
    let theme = state.theme.read().await.clone();
    names.iter().filter(|n| theme.has_template(n)).map(|n| n.to_string()).collect()
}

fn flash_html(c: &Ctx) -> String {
    c.flash
        .as_ref()
        .map(|(e, m)| format!(r#"<p class="{}" role="status">{}</p>"#, if *e { "vi-error" } else { "vi-ok" }, esc(m)))
        .unwrap_or_default()
}

fn nav(c: &Ctx, active: &str) -> String {
    let t = c.s.terms();
    let item = |k: &str, l: &str, href: String| {
        format!(
            r#"<a class="vi-nav-item{on}" href="{href}">{l}</a>"#,
            on = if k == active { " on" } else { "" },
            l = esc(l)
        )
    };
    let crest = if c.s.logo.is_empty() {
        format!(r#"<span class="vi-crest" aria-hidden="true">{}</span>"#, esc(&rules::initials(&c.s.name)))
    } else {
        format!(r#"<img class="vi-crest" src="{}" alt="">"#, esc(&c.s.logo))
    };
    format!(
        r#"<nav class="vi-nav"><a class="vi-brand" href="{home}">{crest}<span>{name}</span></a><span class="vi-nav-links">{progs}{depts}{fac}{notices}{cal}{results}</span><span class="vi-nav-cta">{portal}{apply}</span></nav>"#,
        home = link(BASE),
        name = esc(&c.s.name),
        progs = item("programs", t.programs, link("/institute/programs/")),
        depts = item("departments", t.departments, link("/institute/departments/")),
        fac = if c.s.show_staff { item("faculty", t.staff_plural, link("/institute/faculty/")) } else { String::new() },
        notices = item("notices", "Notices", link("/institute/notices/")),
        cal = item("calendar", "Calendar", link("/institute/calendar/")),
        results = if c.s.results { item("results", "Results", link("/institute/results/")) } else { String::new() },
        portal = if c.s.portal {
            format!(r#"<a class="vi-btn vi-btn-ghost vi-btn-sm" href="{}">Portal</a>"#, link("/institute/portal/"))
        } else {
            String::new()
        },
        apply = if c.s.admissions {
            format!(r#"<a class="vi-btn vi-btn-sm" href="{}">Apply</a>"#, link("/institute/admissions/"))
        } else {
            String::new()
        },
    )
}

fn shell(c: &Ctx, active: &str, main: &str) -> String {
    format!(r#"{}<div class="vi">{}{}{main}</div>"#, assets(), nav(c, active), flash_html(c))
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
        &["ims"],
    )
    .await;
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    r
}

/// Renders a theme's `ims/*.hbs` with `data` plus `institute`.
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
    let mut inst = repo::institute_json(&c.s);
    if let Some(o) = inst.as_object_mut() {
        o.insert("style_url".into(), json!(link(&format!("/institute/assets/{}/ims.css", css_version()))));
        o.insert("counts".into(), json!(repo::headline_counts(&state.db).await));
    }
    data.insert("institute".into(), inst);
    data.insert(
        "flash".into(),
        c.flash.as_ref().map(|(e, m)| json!({ "error": e, "message": m })).unwrap_or(serde_json::Value::Null),
    );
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
        &["ims"],
    )
    .await;
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    r
}

fn face(name: &str, photo: &str, class: &str) -> String {
    if photo.is_empty() {
        format!(
            r#"<span class="{class}" style="--h:{}" aria-hidden="true">{}</span>"#,
            rules::hue(name),
            esc(&rules::initials(name))
        )
    } else {
        format!(r#"<img class="{class}" src="{}" alt="" loading="lazy">"#, esc(photo))
    }
}

fn program_card(p: &repo::Program, dept: Option<&repo::Department>, s: &Settings) -> String {
    format!(
        r#"<a class="vi-card vi-program" href="{url}"><span class="vi-program-band" style="--h:{h}">{img}<span class="vi-code">{code}</span></span><span class="vi-card-body"><small class="vi-kicker">{level}{dept}</small><b>{name}</b><span class="vi-muted">{summary}</span><span class="vi-facts">{dur}{fee}{open}</span></span></a>"#,
        url = link(&format!("/institute/programs/{}/", p.slug)),
        h = rules::hue(&p.name),
        img = if p.image.is_empty() {
            String::new()
        } else {
            format!(r#"<img src="{}" alt="" loading="lazy">"#, esc(&p.image))
        },
        code = esc(if p.code.is_empty() { &p.name } else { &p.code }),
        level = esc(&p.level),
        dept = dept.map(|d| format!(" · {}", esc(&d.name))).unwrap_or_default(),
        name = esc(&p.name),
        summary = esc(&p.summary),
        dur = if p.duration.is_empty() { String::new() } else { format!("<span>{}</span>", esc(&p.duration)) },
        fee = if p.fee_label.is_empty() { String::new() } else { format!("<span>{}</span>", esc(&p.fee_label)) },
        open = if s.admissions && p.takes_applications() {
            r#"<span class="vi-open">Admissions open</span>"#.to_string()
        } else {
            String::new()
        },
    )
}

// ---------------------------------------------------------------------------
// notices: Tools → Notice board
// ---------------------------------------------------------------------------

/// The institute's notices live in Tools → Notice board: its visible boards
/// for everyone, and the hidden "Student notices" board
/// ([`rules::STUDENT_NOTICES_BOARD`]) for the portal only.
struct NoticeBoards {
    boards: Vec<vuuut_core::notices::Board>,
    categories: Vec<notice_repo::Category>,
}

impl NoticeBoards {
    async fn load(state: &AppState) -> Self {
        NoticeBoards {
            boards: notice_repo::boards(&state.db).await,
            categories: notice_repo::categories(&state.db, None).await,
        }
    }
    /// The first visible board: where "All notices" goes.
    fn main(&self) -> Option<&vuuut_core::notices::Board> {
        self.boards.iter().find(|b| b.visible)
    }
    /// The latest public notices, across every visible board.
    async fn public(&self, state: &AppState, limit: i64) -> Vec<notice_repo::Notice> {
        notice_repo::latest_everywhere(&state.db, &self.boards, limit).await
    }
    /// The latest notices a student or guardian sees: the public ones and
    /// the student board's, newest first.
    async fn for_students(&self, state: &AppState, limit: i64) -> Vec<notice_repo::Notice> {
        let mut all = self.public(state, limit).await;
        if let Some(b) = self.boards.iter().find(|b| b.path == rules::STUDENT_NOTICES_BOARD) {
            all.extend(notice_repo::latest(&state.db, b, limit).await);
        }
        all.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.published_at.cmp(&a.published_at)));
        all.truncate(limit.max(1) as usize);
        all
    }
    fn row(&self, n: &notice_repo::Notice) -> String {
        let board = self.boards.iter().find(|b| b.id == n.board_id);
        let day = n.published_at.get(..10).unwrap_or("").to_string();
        let month =
            chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d").map(|d| d.format("%b").to_string()).unwrap_or_default();
        let cat = self.categories.iter().find(|c| c.id == n.category_id).map(|c| c.name.as_str()).unwrap_or("");
        // a hidden board has no pages, so its notices are read right here
        let inner = format!(
            r#"<span class="vi-date"><b>{d}</b>{m}</span><span><small class="vi-kicker">{cat}</small><b>{t}</b><span class="vi-muted">{sum}</span></span>"#,
            d = esc(day.get(8..10).unwrap_or("")),
            m = esc(&month),
            cat = esc(cat),
            t = esc(&n.title),
            sum = esc(&n.summary),
        );
        let pin = if n.pinned != 0 { " pinned" } else { "" };
        match board.filter(|b| b.visible) {
            Some(b) => {
                format!(r#"<a class="vi-notice{pin}" href="{}">{inner}</a>"#, esc(&b.link(&format!("{}/", n.slug))))
            }
            None => format!(r#"<div class="vi-notice{pin}">{inner}</div>"#),
        }
    }
}

fn entry_row(e: &repo::Entry) -> String {
    let month = chrono::NaiveDate::parse_from_str(&e.starts_on, "%Y-%m-%d")
        .map(|d| d.format("%b").to_string())
        .unwrap_or_default();
    format!(
        r#"<div class="vi-entry vi-{k}"><span class="vi-date"><b>{d}</b>{m}</span><span><small class="vi-kicker">{kl}</small><b>{t}</b><span class="vi-muted">{when}{sum}</span></span></div>"#,
        k = esc(&e.kind),
        d = esc(e.starts_on.get(8..10).unwrap_or("")),
        m = esc(&month),
        kl = rules::label(rules::CALENDAR_KINDS, &e.kind),
        t = esc(&e.title),
        when = esc(&rules::date_range(&e.starts_on, &e.ends_on)),
        sum = if e.summary.is_empty() { String::new() } else { format!(" · {}", esc(&e.summary)) },
    )
}

// ---------------------------------------------------------------------------
// home
// ---------------------------------------------------------------------------

async fn home(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let c = match open(&state, &headers, &q, BASE).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let t = c.s.terms();
    let programs: Vec<repo::Program> = repo::programs(&state.db).await.into_iter().filter(|p| p.is_public()).collect();
    let departments = repo::departments(&state.db).await;
    let boards = NoticeBoards::load(&state).await;
    let notices = boards.public(&state, 6).await;
    let entries = repo::calendar(&state.db, &today(), 6).await;
    let counts = repo::headline_counts(&state.db).await;
    let templates = theme_templates(&state, &["ims/index"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert(
            "programs".into(),
            json!(programs
                .iter()
                .map(|p| repo::program_json(
                    &c.s,
                    p,
                    p.department_id.as_deref().and_then(|d| departments.iter().find(|x| x.id == d)),
                    0
                ))
                .collect::<Vec<_>>()),
        );
        data.insert(
            "departments".into(),
            json!(departments.iter().map(|d| repo::department_json(&c.s, d, None, 0, 0)).collect::<Vec<_>>()),
        );
        data.insert("notices".into(), json!(notice_repo::notices_json(&state.db, &boards.boards, &notices).await));
        data.insert("calendar".into(), json!(entries.iter().map(repo::entry_json).collect::<Vec<_>>()));
        return theme_page(
            &state,
            &headers,
            &c,
            BASE,
            &c.s.name,
            &c.s.tagline,
            (!c.s.cover.is_empty()).then(|| c.s.cover.clone()),
            &templates,
            data,
        )
        .await;
    }
    let stat = |n: i64, l: &str| format!(r#"<div><b>{n}</b><span>{}</span></div>"#, esc(l));
    let main = format!(
        r#"<header class="vi-hero"{cover}><div class="vi-hero-inner"><small class="vi-kicker">{kind}{est}</small><h1>{name}</h1><p class="vi-lede">{tagline}</p>
<div class="vi-actions">{apply}<a class="vi-btn vi-btn-ghost" href="{progs_url}">Explore {progs_l}</a></div></div></header>
<div class="vi-stats">{s1}{s2}{s3}{s4}</div>
<div class="vi-grid-2"><section class="vi-section"><h2>About us</h2><div class="vi-prose">{about}</div>{accr}</section>
{message}</div>
<section class="vi-section"><div class="vi-section-head"><h2>{progs}</h2><a class="vi-link" href="{progs_url}">See all</a></div><div class="vi-cards">{cards}</div></section>
<div class="vi-grid-2"><section class="vi-section"><div class="vi-section-head"><h2>Notices</h2><a class="vi-link" href="{notices_url}">All notices</a></div><div class="vi-list">{notices}</div></section>
<section class="vi-section"><div class="vi-section-head"><h2>Coming up</h2><a class="vi-link" href="{cal_url}">Calendar</a></div><div class="vi-list">{entries}</div></section></div>
<section class="vi-ways">{w_apply}{w_results}{w_portal}</section>
<footer class="vi-contact">{contact}</footer>"#,
        cover = if c.s.cover.is_empty() {
            String::new()
        } else {
            format!(r#" style="--cover:url('{}')""#, esc(&c.s.cover))
        },
        kind = esc(c.s.kind.label()),
        est = if c.s.established.is_empty() {
            String::new()
        } else {
            format!(" · Established {}", esc(&c.s.established))
        },
        name = esc(&c.s.name),
        tagline = esc(&c.s.tagline),
        apply = if c.s.admissions {
            format!(r#"<a class="vi-btn" href="{}">Apply for admission</a>"#, link("/institute/admissions/"))
        } else {
            String::new()
        },
        progs_url = link("/institute/programs/"),
        progs_l = esc(&t.programs.to_lowercase()),
        s1 = stat(counts.get("students").copied().unwrap_or(0), t.students),
        s2 = stat(counts.get("teaching").copied().unwrap_or(0), t.staff_plural),
        s3 = stat(programs.len() as i64, t.programs),
        s4 = stat(counts.get("departments").copied().unwrap_or(0), t.departments),
        about = vuuut_core::directory::paragraphs(&c.s.about),
        accr = if c.s.accreditation.is_empty() {
            String::new()
        } else {
            format!(r#"<p class="vi-muted vi-small">{}</p>"#, esc(&c.s.accreditation))
        },
        message = if c.s.head_message.is_empty() {
            String::new()
        } else {
            format!(
                r#"<section class="vi-section vi-message"><h2>From the {title_l}</h2><blockquote>{msg}</blockquote><div class="vi-person">{face}<span><b>{hname}</b><small class="vi-muted">{htitle}</small></span></div></section>"#,
                title_l =
                    esc(&(if c.s.head_title.is_empty() { t.head } else { c.s.head_title.as_str() }).to_lowercase()),
                msg = vuuut_core::directory::paragraphs(&c.s.head_message),
                face = face(&c.s.head_name, &c.s.head_photo, "vi-face"),
                hname = esc(&c.s.head_name),
                htitle = esc(if c.s.head_title.is_empty() { t.head } else { &c.s.head_title }),
            )
        },
        progs = esc(t.programs),
        cards = programs
            .iter()
            .take(6)
            .map(|p| program_card(
                p,
                p.department_id.as_deref().and_then(|d| departments.iter().find(|x| x.id == d)),
                &c.s
            ))
            .collect::<String>(),
        notices_url = boards.main().map(|b| b.link("")).unwrap_or_else(|| link("/institute/notices/")),
        notices = if notices.is_empty() {
            r#"<p class="vi-muted">No notices right now.</p>"#.to_string()
        } else {
            notices.iter().map(|n| boards.row(n)).collect()
        },
        cal_url = link("/institute/calendar/"),
        entries = if entries.is_empty() {
            r#"<p class="vi-muted">Nothing scheduled.</p>"#.to_string()
        } else {
            entries.iter().map(entry_row).collect()
        },
        w_apply = if c.s.admissions {
            format!(
                r#"<a class="vi-way" href="{}"><b>Apply online</b><span>Fill in the form and get a reference to follow your application.</span></a>"#,
                link("/institute/admissions/")
            )
        } else {
            String::new()
        },
        w_results = if c.s.results {
            format!(
                r#"<a class="vi-way" href="{}"><b>Check results</b><span>With an admission number and date of birth.</span></a>"#,
                link("/institute/results/")
            )
        } else {
            String::new()
        },
        w_portal = if c.s.portal {
            format!(
                r#"<a class="vi-way" href="{}"><b>Student & guardian portal</b><span>Attendance, results, timetable and fees in one place.</span></a>"#,
                link("/institute/portal/")
            )
        } else {
            String::new()
        },
        contact = [c.s.address.as_str(), c.s.phone.as_str(), c.s.email.as_str()]
            .iter()
            .filter(|x| !x.is_empty())
            .map(|x| format!("<span>{}</span>", esc(x)))
            .collect::<String>(),
    );
    page(
        &state,
        &headers,
        BASE,
        &c.s.name,
        &c.s.tagline,
        (!c.s.cover.is_empty()).then(|| c.s.cover.clone()),
        shell(&c, "home", &main),
    )
    .await
}

// ---------------------------------------------------------------------------
// programs and departments
// ---------------------------------------------------------------------------

async fn programs_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}programs/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let t = c.s.terms();
    let programs: Vec<repo::Program> = repo::programs(&state.db).await.into_iter().filter(|p| p.is_public()).collect();
    let departments = repo::departments(&state.db).await;
    let dept_of = |p: &repo::Program| p.department_id.as_deref().and_then(|d| departments.iter().find(|x| x.id == d));
    let templates = theme_templates(&state, &["ims/programs"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert(
            "programs".into(),
            json!(programs.iter().map(|p| repo::program_json(&c.s, p, dept_of(p), 0)).collect::<Vec<_>>()),
        );
        // so a theme can group the programs by department (Satchel: classes by stage)
        let count = |d: &repo::Department| {
            programs.iter().filter(|p| p.department_id.as_deref() == Some(d.id.as_str())).count() as i64
        };
        data.insert(
            "departments".into(),
            json!(departments.iter().map(|d| repo::department_json(&c.s, d, None, count(d), 0)).collect::<Vec<_>>()),
        );
        return theme_page(&state, &headers, &c, &path, t.programs, "", None, &templates, data).await;
    }
    let mut levels: Vec<String> = Vec::new();
    for p in &programs {
        if !levels.contains(&p.level) {
            levels.push(p.level.clone());
        }
    }
    let groups: String = levels
        .iter()
        .map(|l| {
            let cards: String =
                programs.iter().filter(|p| &p.level == l).map(|p| program_card(p, dept_of(p), &c.s)).collect();
            format!(
                r#"<section class="vi-section">{h}<div class="vi-cards">{cards}</div></section>"#,
                h = if l.is_empty() { String::new() } else { format!("<h2>{}</h2>", esc(l)) }
            )
        })
        .collect();
    let main = format!(
        r#"<header class="vi-head"><h1>{}</h1><p class="vi-lede">{} {} across {} {}.</p></header>{}"#,
        esc(t.programs),
        programs.len(),
        esc(&t.programs.to_lowercase()),
        departments.len(),
        esc(&t.departments.to_lowercase()),
        if groups.is_empty() { r#"<p class="vi-muted">Nothing here yet.</p>"#.to_string() } else { groups }
    );
    page(&state, &headers, &path, t.programs, "", None, shell(&c, "programs", &main)).await
}

async fn program_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}programs/{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(p) = repo::program_by_slug(&state.db, &slug).await.filter(|p| p.is_public()) else {
        return not_found(&state, &headers, &path).await;
    };
    let t = c.s.terms();
    let dept = match &p.department_id {
        Some(d) => repo::find_department(&state.db, d).await,
        None => None,
    };
    let subjects = repo::subjects_for_program(&state.db, &p.id).await;
    let courses = vuuut_db::repos::lms::courses_by_ids(
        &state.db,
        &subjects.iter().filter_map(|s| s.lms_course_id.clone()).collect::<Vec<_>>(),
    )
    .await;
    let templates = theme_templates(&state, &["ims/program"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("program".into(), repo::program_json(&c.s, &p, dept.as_ref(), subjects.len() as i64));
        data.insert("subjects".into(), json!(subjects.iter().map(|s| json!({ "name": s.name, "code": s.code, "credits": s.credits, "kind": rules::label(rules::SUBJECT_KINDS, &s.kind) })).collect::<Vec<_>>()));
        return theme_page(
            &state,
            &headers,
            &c,
            &path,
            &p.name,
            &p.summary,
            (!p.image.is_empty()).then(|| p.image.clone()),
            &templates,
            data,
        )
        .await;
    }
    let subject_rows: String = subjects
        .iter()
        .map(|s| {
            let course = s
                .lms_course_id
                .as_deref()
                .and_then(|id| courses.iter().find(|c| c.id == id && c.status == "published"));
            format!(
                "<tr><td>{}</td><td>{}{}</td><td>{}</td>{}</tr>",
                esc(&s.code),
                esc(&s.name),
                course
                    .map(|c| format!(
                        r#" <a class="vi-chip" href="{}">Online course</a>"#,
                        esc(&vuuut_core::url::base(&format!("/courses/{}/", c.slug)))
                    ))
                    .unwrap_or_default(),
                rules::label(rules::SUBJECT_KINDS, &s.kind),
                if subjects.iter().any(|x| x.credits > 0) {
                    format!(r#"<td class="vi-n">{}</td>"#, s.credits)
                } else {
                    String::new()
                },
            )
        })
        .collect();
    let fact = |k: &str, v: &str| {
        if v.is_empty() {
            String::new()
        } else {
            format!("<div><dt>{}</dt><dd>{}</dd></div>", esc(k), esc(v))
        }
    };
    let main = format!(
        r#"<header class="vi-head"><small class="vi-kicker">{level}{dept}</small><h1>{name}</h1><p class="vi-lede">{summary}</p>{apply}</header>
<div class="vi-grid-side"><div><div class="vi-prose">{desc}</div>
{subjects}
{elig}</div><aside class="vi-aside"><dl class="vi-dl">{f1}{f2}{f3}{f4}{f5}</dl>{apply_side}</aside></div>"#,
        level = esc(&p.level),
        dept = dept
            .as_ref()
            .map(|d| format!(
                r#" · <a href="{}">{}</a>"#,
                link(&format!("/institute/departments/{}/", d.slug)),
                esc(&d.name)
            ))
            .unwrap_or_default(),
        name = esc(&p.name),
        summary = esc(&p.summary),
        apply = if c.s.admissions && p.takes_applications() {
            format!(
                r#"<div class="vi-actions"><a class="vi-btn" href="{}?program={}">Apply now</a></div>"#,
                link("/institute/admissions/"),
                esc(&p.slug)
            )
        } else {
            String::new()
        },
        desc = vuuut_core::directory::paragraphs(&p.description),
        subjects = if subject_rows.is_empty() {
            String::new()
        } else {
            format!(
                r#"<h2>{}</h2><table class="vi-table"><thead><tr><th>Code</th><th>{}</th><th>Kind</th>{}</tr></thead><tbody>{subject_rows}</tbody></table>"#,
                esc(t.subjects),
                esc(t.subject),
                if subjects.iter().any(|x| x.credits > 0) { r#"<th class="vi-n">Credits</th>"# } else { "" }
            )
        },
        elig = if p.eligibility.is_empty() {
            String::new()
        } else {
            format!(
                r#"<h2>Who can apply</h2><div class="vi-prose">{}</div>"#,
                vuuut_core::directory::paragraphs(&p.eligibility)
            )
        },
        f1 = fact("Code", &p.code),
        f2 = fact("Duration", &p.duration),
        f3 = fact("Fees", &p.fee_label),
        f4 = fact("Seats", &if p.seats > 0 { p.seats.to_string() } else { String::new() }),
        f5 = fact("Credits", &if p.credits > 0 { p.credits.to_string() } else { String::new() }),
        apply_side = if c.s.admissions && p.takes_applications() {
            format!(
                r#"<a class="vi-btn vi-block" href="{}?program={}">Apply now</a>"#,
                link("/institute/admissions/"),
                esc(&p.slug)
            )
        } else {
            r#"<p class="vi-muted vi-small">Admissions are closed for now.</p>"#.to_string()
        },
    );
    page(
        &state,
        &headers,
        &path,
        &p.name,
        &p.summary,
        (!p.image.is_empty()).then(|| p.image.clone()),
        shell(&c, "programs", &main),
    )
    .await
}

async fn departments_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}departments/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let t = c.s.terms();
    let departments = repo::departments(&state.db).await;
    let programs = repo::programs(&state.db).await;
    let staff = repo::staff(&state.db).await;
    let count_p = |d: &repo::Department| {
        programs.iter().filter(|p| p.is_public() && p.department_id.as_deref() == Some(d.id.as_str())).count() as i64
    };
    let count_s = |d: &repo::Department| {
        staff.iter().filter(|p| p.listed() && p.department_id.as_deref() == Some(d.id.as_str())).count() as i64
    };
    let head_of = |d: &repo::Department| d.head_id.as_deref().and_then(|h| staff.iter().find(|s| s.id == h));
    let templates = theme_templates(&state, &["ims/departments"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert(
            "departments".into(),
            json!(departments
                .iter()
                .map(|d| repo::department_json(&c.s, d, head_of(d), count_p(d), count_s(d)))
                .collect::<Vec<_>>()),
        );
        return theme_page(&state, &headers, &c, &path, t.departments, "", None, &templates, data).await;
    }
    let cards: String = departments
        .iter()
        .map(|d| format!(
            r#"<a class="vi-card vi-dept" href="{url}"><span class="vi-dept-ic" style="--h:{h}">{ini}</span><span class="vi-card-body"><small class="vi-kicker">{kind}</small><b>{name}</b><span class="vi-muted">{sum}</span><span class="vi-facts"><span>{p} {pl}</span>{s}</span></span></a>"#,
            url = link(&format!("/institute/departments/{}/", d.slug)), h = rules::hue(&d.name), ini = esc(&rules::initials(&d.name)),
            kind = rules::label(rules::DEPARTMENT_KINDS, &d.kind), name = esc(&d.name), sum = esc(&d.summary), p = count_p(d), pl = esc(&t.programs.to_lowercase()),
            s = if c.s.show_staff { format!("<span>{} {}</span>", count_s(d), esc(&t.staff_plural.to_lowercase())) } else { String::new() }))
        .collect();
    let main = format!(
        r#"<header class="vi-head"><h1>{}</h1></header><div class="vi-cards">{cards}</div>"#,
        esc(t.departments)
    );
    page(&state, &headers, &path, t.departments, "", None, shell(&c, "departments", &main)).await
}

fn person_card(p: &repo::Staff) -> String {
    format!(
        r#"<a class="vi-person-card" href="{url}">{face}<b>{name}</b><span class="vi-muted">{desig}</span></a>"#,
        url = link(&format!("/institute/faculty/{}/", p.slug)),
        face = face(&p.name, &p.photo, "vi-face vi-face-lg"),
        name = esc(&p.name),
        desig = esc(&p.designation),
    )
}

async fn department_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}departments/{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(d) = repo::department_by_slug(&state.db, &slug).await else {
        return not_found(&state, &headers, &path).await;
    };
    let t = c.s.terms();
    let programs: Vec<repo::Program> = repo::programs(&state.db)
        .await
        .into_iter()
        .filter(|p| p.is_public() && p.department_id.as_deref() == Some(d.id.as_str()))
        .collect();
    let people: Vec<repo::Staff> = if c.s.show_staff {
        repo::staff(&state.db)
            .await
            .into_iter()
            .filter(|p| p.listed() && p.department_id.as_deref() == Some(d.id.as_str()))
            .collect()
    } else {
        Vec::new()
    };
    let head = d.head_id.as_deref().and_then(|h| people.iter().find(|s| s.id == h));
    let templates = theme_templates(&state, &["ims/department"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert(
            "department".into(),
            repo::department_json(&c.s, &d, head, programs.len() as i64, people.len() as i64),
        );
        data.insert(
            "programs".into(),
            json!(programs.iter().map(|p| repo::program_json(&c.s, p, Some(&d), 0)).collect::<Vec<_>>()),
        );
        data.insert(
            "staff".into(),
            json!(people.iter().map(|p| repo::staff_json(&c.s, p, Some(&d))).collect::<Vec<_>>()),
        );
        return theme_page(
            &state,
            &headers,
            &c,
            &path,
            &d.name,
            &d.summary,
            (!d.image.is_empty()).then(|| d.image.clone()),
            &templates,
            data,
        )
        .await;
    }
    let main = format!(
        r#"<header class="vi-head"><small class="vi-kicker">{kind}</small><h1>{name}</h1><p class="vi-lede">{sum}</p></header>
<div class="vi-grid-side"><div><div class="vi-prose">{desc}</div>{progs}{staff}</div><aside class="vi-aside">{head}<dl class="vi-dl">{email}{phone}</dl></aside></div>"#,
        kind = rules::label(rules::DEPARTMENT_KINDS, &d.kind),
        name = esc(&d.name),
        sum = esc(&d.summary),
        desc = vuuut_core::directory::paragraphs(&d.description),
        progs = if programs.is_empty() {
            String::new()
        } else {
            format!(
                r#"<h2>{}</h2><div class="vi-cards">{}</div>"#,
                esc(t.programs),
                programs.iter().map(|p| program_card(p, Some(&d), &c.s)).collect::<String>()
            )
        },
        staff = if people.is_empty() {
            String::new()
        } else {
            format!(
                r#"<h2>{}</h2><div class="vi-people">{}</div>"#,
                esc(t.staff_plural),
                people.iter().map(person_card).collect::<String>()
            )
        },
        head = head
            .map(|h| format!(
                r#"<div class="vi-person">{}<span><small class="vi-kicker">{}</small><b>{}</b></span></div>"#,
                face(&h.name, &h.photo, "vi-face"),
                esc(rules::department_head_title(&d.kind)),
                esc(&h.name)
            ))
            .unwrap_or_default(),
        email = if d.email.is_empty() {
            String::new()
        } else {
            format!(r#"<div><dt>Email</dt><dd><a href="mailto:{0}">{0}</a></dd></div>"#, esc(&d.email))
        },
        phone = if d.phone.is_empty() {
            String::new()
        } else {
            format!(r#"<div><dt>Phone</dt><dd>{}</dd></div>"#, esc(&d.phone))
        },
    );
    page(
        &state,
        &headers,
        &path,
        &d.name,
        &d.summary,
        (!d.image.is_empty()).then(|| d.image.clone()),
        shell(&c, "departments", &main),
    )
    .await
}

async fn faculty_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}faculty/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !c.s.show_staff {
        return not_found(&state, &headers, &path).await;
    }
    let t = c.s.terms();
    let people: Vec<repo::Staff> = repo::staff(&state.db).await.into_iter().filter(|p| p.listed()).collect();
    let departments = repo::departments(&state.db).await;
    let templates = theme_templates(&state, &["ims/faculty"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert(
            "staff".into(),
            json!(people
                .iter()
                .map(|p| repo::staff_json(
                    &c.s,
                    p,
                    p.department_id.as_deref().and_then(|d| departments.iter().find(|x| x.id == d))
                ))
                .collect::<Vec<_>>()),
        );
        return theme_page(&state, &headers, &c, &path, t.staff_plural, "", None, &templates, data).await;
    }
    let mut groups = String::new();
    for d in &departments {
        let here: String =
            people.iter().filter(|p| p.department_id.as_deref() == Some(d.id.as_str())).map(person_card).collect();
        if !here.is_empty() {
            groups.push_str(&format!(
                r#"<section class="vi-section"><h2>{}</h2><div class="vi-people">{here}</div></section>"#,
                esc(&d.name)
            ));
        }
    }
    let rest: String = people.iter().filter(|p| p.department_id.is_none()).map(person_card).collect();
    if !rest.is_empty() {
        groups.push_str(&format!(r#"<section class="vi-section"><div class="vi-people">{rest}</div></section>"#));
    }
    let main = format!(r#"<header class="vi-head"><h1>{}</h1></header>{groups}"#, esc(t.staff_plural));
    page(&state, &headers, &path, t.staff_plural, "", None, shell(&c, "faculty", &main)).await
}

async fn person_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}faculty/{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(p) = repo::staff_by_slug(&state.db, &slug).await.filter(|p| p.listed() && c.s.show_staff) else {
        return not_found(&state, &headers, &path).await;
    };
    let dept = match &p.department_id {
        Some(d) => repo::find_department(&state.db, d).await,
        None => None,
    };
    let templates = theme_templates(&state, &["ims/person"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("person".into(), repo::staff_json(&c.s, &p, dept.as_ref()));
        return theme_page(
            &state,
            &headers,
            &c,
            &path,
            &p.name,
            &p.designation,
            (!p.photo.is_empty()).then(|| p.photo.clone()),
            &templates,
            data,
        )
        .await;
    }
    let teaches: Vec<String> = repo::subjects(&state.db)
        .await
        .into_iter()
        .filter(|s| s.teacher_id.as_deref() == Some(p.id.as_str()))
        .map(|s| s.name)
        .collect();
    let main = format!(
        r#"<div class="vi-profile">{face}<div><small class="vi-kicker">{dept}</small><h1>{name}</h1><p class="vi-lede">{desig}</p>
<dl class="vi-dl">{quals}{spec}{teach}</dl></div></div><div class="vi-prose vi-narrow">{bio}</div>"#,
        face = face(&p.name, &p.photo, "vi-face vi-face-xl"),
        dept = dept
            .as_ref()
            .map(|d| format!(
                r#"<a href="{}">{}</a>"#,
                link(&format!("/institute/departments/{}/", d.slug)),
                esc(&d.name)
            ))
            .unwrap_or_default(),
        name = esc(&p.name),
        desig = esc(&p.designation),
        quals = if p.qualifications.is_empty() {
            String::new()
        } else {
            format!("<div><dt>Qualifications</dt><dd>{}</dd></div>", esc(&p.qualifications))
        },
        spec = if p.specialisation.is_empty() {
            String::new()
        } else {
            format!("<div><dt>Specialisation</dt><dd>{}</dd></div>", esc(&p.specialisation))
        },
        teach = if teaches.is_empty() {
            String::new()
        } else {
            format!("<div><dt>Teaches</dt><dd>{}</dd></div>", esc(&teaches.join(", ")))
        },
        bio = vuuut_core::directory::paragraphs(&p.bio),
    );
    page(
        &state,
        &headers,
        &path,
        &p.name,
        &p.designation,
        (!p.photo.is_empty()).then(|| p.photo.clone()),
        shell(&c, "faculty", &main),
    )
    .await
}

// ---------------------------------------------------------------------------
// notices and the calendar
// ---------------------------------------------------------------------------

/// `/institute/notices/`: the notices moved to Tools → Notice board (0078).
async fn old_notices(State(state): State<AppState>) -> Response {
    match NoticeBoards::load(&state).await.main() {
        Some(b) => Redirect::permanent(&b.link("")).into_response(),
        None => Redirect::temporary(&link(BASE)).into_response(),
    }
}

/// `/institute/notices/{slug}/`: the notice on its board, when it is there
/// and public; else the board.
async fn old_notice(State(state): State<AppState>, Path(slug): Path<String>) -> Response {
    let boards = NoticeBoards::load(&state).await;
    let moved = notice_repo::by_slug(&state.db, &slug).await.and_then(|n| {
        boards.boards.iter().find(|b| b.id == n.board_id && b.visible).map(|b| b.link(&format!("{}/", n.slug)))
    });
    match moved.or_else(|| boards.main().map(|b| b.link(""))) {
        Some(to) => Redirect::permanent(&to).into_response(),
        None => Redirect::temporary(&link(BASE)).into_response(),
    }
}

async fn calendar_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}calendar/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let entries = repo::calendar(&state.db, "", 500).await;
    let templates = theme_templates(&state, &["ims/calendar"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("calendar".into(), json!(entries.iter().map(repo::entry_json).collect::<Vec<_>>()));
        return theme_page(&state, &headers, &c, &path, "Academic calendar", "", None, &templates, data).await;
    }
    // Drawn by Tools → Calendars: month, list and coming-up views, and the
    // subscribe menu when the calendar is public.
    let drawn = match vuuut_db::repos::calendars::of_app(&state.db, "ims").await {
        Some(cal) if !entries.is_empty() => format!(
            "{}{}",
            crate::calendars::asset_tags(),
            crate::calendars::render(&state, &cal, &cal.default_view, None, "vi-calendar", false).await
        ),
        _ => r#"<p class="vi-muted">Nothing on the calendar yet.</p>"#.to_string(),
    };
    let main =
        format!(r#"<header class="vi-head"><h1>Academic calendar</h1></header><div class="vi-narrow">{drawn}</div>"#);
    page(&state, &headers, &path, "Academic calendar", "", None, shell(&c, "calendar", &main)).await
}

// ---------------------------------------------------------------------------
// admissions
// ---------------------------------------------------------------------------

fn field(name: &str, label: &str, extra: &str) -> String {
    format!(r#"<label class="vi-field"><span>{l}</span><input name="{name}"{extra}></label>"#, l = esc(label))
}

async fn admissions_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}admissions/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !c.s.admissions {
        return not_found(&state, &headers, &path).await;
    }
    let t = c.s.terms();
    let open_programs: Vec<repo::Program> =
        repo::programs(&state.db).await.into_iter().filter(|p| p.takes_applications()).collect();
    let chosen = q.get("program").cloned().unwrap_or_default();
    let school = c.s.kind == rules::Kind::School;
    let form = if open_programs.is_empty() {
        r#"<p class="vi-muted">Admissions are closed for now. Please check the notices for the next intake.</p>"#
            .to_string()
    } else {
        let opts: String = open_programs
            .iter()
            .map(|p| {
                format!(
                    r#"<option value="{}"{}>{}</option>"#,
                    esc(&p.id),
                    if p.slug == chosen || p.id == chosen { " selected" } else { "" },
                    esc(&p.name)
                )
            })
            .collect();
        format!(
            r#"<form class="vi-form" method="post" action="{action}">{guard}
<fieldset><legend><i>1</i>{program}</legend><label class="vi-field"><span>Applying for</span><select name="program" required><option value="">Choose…</option>{opts}</select></label></fieldset>
<fieldset><legend><i>2</i>The {student}</legend><div class="vi-two">{name}{dob}</div><div class="vi-two"><label class="vi-field"><span>Gender</span><select name="gender"><option value="">—</option><option value="female">Female</option><option value="male">Male</option><option value="other">Other</option></select></label>{phone}</div>{email}{address}</fieldset>
<fieldset><legend><i>3</i>Parent or guardian{opt}</legend><div class="vi-two">{gname}{gphone}</div>{gemail}</fieldset>
<fieldset><legend><i>4</i>Previous study</legend><div class="vi-two">{prev}{result}</div><label class="vi-field"><span>Anything we should know (optional)</span><textarea name="message" rows="4" maxlength="2000"></textarea></label></fieldset>
<div class="vi-form-foot"><button class="vi-btn vi-btn-lg" type="submit">Send application</button><p class="vi-fine">We use these details only to process the application. You'll get a reference to check its status.</p></div></form>"#,
            action = link(&path),
            guard = guard_fields(),
            program = esc(t.program),
            student = esc(&t.student.to_lowercase()),
            name = field("name", "Full name", r#" required maxlength="120" autocomplete="name""#),
            dob = field("dob", "Date of birth", r#" type="date" required"#),
            phone = field("phone", "Phone", r#" maxlength="40" autocomplete="tel""#),
            email = field("email", "Email", r#" type="email" required maxlength="191" autocomplete="email""#),
            address = field("address", "Address", r#" maxlength="300" autocomplete="street-address""#),
            opt = if school { "" } else { " (optional)" },
            gname = field(
                "guardian_name",
                "Name",
                if school { r#" required maxlength="120""# } else { r#" maxlength="120""# }
            ),
            gphone = field(
                "guardian_phone",
                "Phone",
                if school { r#" required maxlength="40""# } else { r#" maxlength="40""# }
            ),
            gemail = field("guardian_email", "Email", r#" type="email" maxlength="191""#),
            prev = field(
                "previous_school",
                if school { "Previous school" } else { "Previous institution" },
                r#" maxlength="160""#
            ),
            result = field("previous_result", "Last result (GPA, grade, %)", r#" maxlength="80""#),
        )
    };
    // Beside the form: how it works, what to have ready, and who to ask.
    let ask = [c.s.phone.as_str(), c.s.email.as_str()]
        .iter()
        .filter(|x| !x.is_empty())
        .map(|x| {
            if x.contains('@') {
                format!(r#"<a href="mailto:{0}">{0}</a>"#, esc(x))
            } else {
                format!(r#"<a href="tel:{0}">{0}</a>"#, esc(x))
            }
        })
        .collect::<String>();
    let aside = format!(
        r#"<aside class="vi-apply-aside"><section><h2>How it works</h2><ol class="vi-steps"><li><b>Apply online</b><span>About fifteen minutes. You get a reference number straight away.</span></li><li><b>We review it</b><span>The admissions team reads every application and may invite you to {meet}.</span></li><li><b>Hear from us</b><span>Follow your application at any time with your reference.</span></li></ol></section>
<section><h2>Have ready</h2><ul class="vi-ticks"><li>The {student}'s date of birth</li><li>{guardian}a phone number we can reach</li><li>The last {report} from the previous {prev}</li></ul></section>
<section class="vi-apply-help"><h2>Questions?</h2>{ask}<a class="vi-link" href="{status}">Check an application</a><a class="vi-link" href="{progs}">{progs_l} and fees</a></section></aside>"#,
        meet = if school { "a short assessment and a chat" } else { "an interview" },
        student = esc(&t.student.to_lowercase()),
        guardian = if school { "A parent or guardian's name and " } else { "" },
        report = if school { "school report" } else { "transcript" },
        prev = if school { "school" } else { "institution" },
        ask = ask,
        status = link("/institute/admissions/status/"),
        progs = link("/institute/programs/"),
        progs_l = esc(t.programs),
    );
    let main = format!(
        r#"<header class="vi-head"><h1>Admissions</h1><p class="vi-lede">Apply online in a few minutes. Already applied? <a class="vi-link" href="{status}">Check your application</a>.</p></header><div class="vi-apply"><div class="vi-apply-main">{form}</div>{aside}</div>"#,
        status = link("/institute/admissions/status/"),
    );
    page(&state, &headers, &path, "Admissions", "Apply online", None, shell(&c, "admissions", &main)).await
}

async fn admissions_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    let back = format!("{BASE}admissions/");
    let s = vuuut_api::ims::settings(&state);
    if !s.enabled || !s.admissions {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    if looks_automated(&get("website"), &get("started")) {
        return back_to(&format!("{BASE}admissions/status/"), "ok", "Thank you — your application has been received.");
    }
    let input = match rules::ApplicationInput::from_form(get, s.kind == rules::Kind::School) {
        Ok(i) => i,
        Err(m) => return back_to(&back, "error", m),
    };
    let Some(program) = repo::find_program(&state.db, &input.program_id).await.filter(|p| p.takes_applications())
    else {
        return back_to(&back, "error", "Please choose what you are applying for.");
    };
    let since = vuuut_core::dates::to_db_string(&(Utc::now() - chrono::Duration::days(1)));
    if repo::applications_since(&state.db, &input.email, &since).await >= 5 {
        return back_to(&back, "error", "You've sent several applications today. Please try again tomorrow.");
    }
    if vuuut_api::brute::check(
        &state.db,
        &format!("ims:apply:{}", input.email.to_lowercase()),
        &vuuut_api::brute::Budget { free_retries: 5, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 },
    )
    .await
    .is_err()
    {
        return back_to(&back, "error", "Please wait a little before sending another application.");
    }
    let session = repo::current_session(&state.db).await.map(|x| x.id);
    let year: i32 = today()[..4].parse().unwrap_or(2026);
    let (id, reference) = match repo::insert_application(&state.db, &input, session.as_deref(), year).await {
        Ok(x) => x,
        Err(_) => return back_to(&back, "error", "Your application could not be sent. Please try again."),
    };
    vuuut_api::ims::notify_application(&state, &s, &id, &reference, &input, &program.name).await;
    back_to(
        &format!("{BASE}admissions/status/?ref={reference}"),
        "ok",
        &format!(
            "Thank you — your application is in. Your reference is {reference}; keep it to check the status here."
        ),
    )
}

fn status_form(path: &str, reference: &str) -> String {
    format!(
        r#"<form class="vi-form vi-inline-form" method="post" action="{}">{}{}<button class="vi-btn" type="submit">Check</button></form>"#,
        link(path),
        field("ref", "Reference (APP-2026-0001)", &format!(r#" required maxlength="20" value="{}""#, esc(reference))),
        field("email", "Email you applied with", r#" type="email" required maxlength="191""#),
    )
}

async fn status_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}admissions/status/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !c.s.admissions {
        return not_found(&state, &headers, &path).await;
    }
    let main = format!(
        r#"<header class="vi-head"><h1>Application status</h1><p class="vi-lede">Enter your reference and the email you applied with.</p></header><div class="vi-narrow">{}</div>"#,
        status_form(&path, q.get("ref").map(String::as_str).unwrap_or(""))
    );
    page(&state, &headers, &path, "Application status", "", None, shell(&c, "admissions", &main)).await
}

/// Lookups from one connection. A school's own network looks up a class at a
/// time on results day, so this is generous; it stops a list being walked.
async fn too_many_lookups(state: &AppState, headers: &HeaderMap, peer: Option<std::net::IpAddr>) -> bool {
    const PER_IP: vuuut_api::brute::Budget =
        vuuut_api::brute::Budget { free_retries: 60, min_wait: 300_000, max_wait: 3_600_000, lifetime: 3600 };
    let ip = vuuut_api::brute::client_ip_for(state, headers, peer);
    vuuut_api::brute::check(&state.db, &format!("ims:lookup:{ip}"), &PER_IP).await.is_err()
}

async fn status_lookup(
    State(state): State<AppState>,
    vuuut_api::brute::ClientAddr(peer): vuuut_api::brute::ClientAddr,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}admissions/status/");
    let c = match open(&state, &headers, &HashMap::new(), &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !c.s.admissions {
        return not_found(&state, &headers, &path).await;
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    if too_many_lookups(&state, &headers, peer).await {
        return back_to(&path, "error", "Too many tries. Please wait a little and try again.");
    }
    let reference = f.get("ref").map(|r| r.trim().to_uppercase()).unwrap_or_default();
    let email = f.get("email").map(|e| e.trim().to_lowercase()).unwrap_or_default();
    if vuuut_api::brute::check(
        &state.db,
        &format!("ims:status:{reference}"),
        &vuuut_api::brute::Budget { free_retries: 8, min_wait: 30_000, max_wait: 3_600_000, lifetime: 3600 },
    )
    .await
    .is_err()
    {
        return back_to(&path, "error", "Too many tries. Please wait a little and try again.");
    }
    let Some(app) = repo::application_by_ref(&state.db, &reference, &email).await else {
        return back_to(
            &format!("{path}?ref={}", vuuut_core::social_media::encode(&reference)),
            "error",
            "We couldn't find an application with that reference and email.",
        );
    };
    let program = match &app.program_id {
        Some(p) => repo::find_program(&state.db, p).await.map(|p| p.name).unwrap_or_default(),
        None => String::new(),
    };
    let (headline, detail) = match app.status.as_str() {
        "new" => ("Received", "Your application is with the admissions office. We'll be in touch soon."),
        "reviewing" => (
            "Under review",
            "The admissions office is looking at your application. You may be invited to an assessment or interview.",
        ),
        "accepted" => {
            ("Offered a place", "Congratulations! Please contact the admissions office to complete admission.")
        }
        "enrolled" => ("Enrolled", "Welcome! You are enrolled. Sign in to the portal to see the timetable and more."),
        "rejected" => ("Not successful", "We're sorry — we couldn't offer a place this time."),
        _ => ("Received", ""),
    };
    let main = format!(
        r#"<header class="vi-head"><h1>Application status</h1></header><div class="vi-narrow"><div class="vi-status vi-status-{st}"><small class="vi-kicker">{reference} · {program}</small><h2>{headline}</h2><p>{detail}</p><p class="vi-muted vi-small">Applied {when} for {name}.</p></div>{form}</div>"#,
        st = esc(&app.status),
        reference = esc(&app.reference),
        program = esc(&program),
        headline = esc(headline),
        detail = esc(detail),
        when = esc(&rules::human_date(app.created_at.get(..10).unwrap_or(""))),
        name = esc(&app.name),
        form = status_form(&path, ""),
    );
    page(&state, &headers, &path, "Application status", "", None, shell(&c, "admissions", &main)).await
}

// ---------------------------------------------------------------------------
// results
// ---------------------------------------------------------------------------

fn report_html(r: &vuuut_api::ims::Report, t: &rules::Terms) -> String {
    let rows: String = r
        .lines
        .iter()
        .map(|l| format!(
            r#"<tr><td>{}</td><td>{}</td><td class="vi-n">{} / {}</td><td class="vi-n">{}%</td><td><b>{}</b></td></tr>"#,
            esc(&l.code), esc(&l.subject), esc(&l.score), l.max, l.percent, esc(&l.grade)))
        .collect();
    format!(
        r#"<div class="vi-report"><div class="vi-report-head"><div><small class="vi-kicker">{term}</small><h3>{exam}</h3></div><div class="vi-report-sum"><span><b>{pct}%</b>Percentage</span><span><b>{grade}</b>Grade</span><span><b>{gpa}</b>GPA</span><span class="{cls}"><b>{res}</b>Result</span></div></div>
<table class="vi-table"><thead><tr><th>Code</th><th>{sub}</th><th class="vi-n">Score</th><th class="vi-n">%</th><th>Grade</th></tr></thead><tbody>{rows}</tbody></table></div>"#,
        term = esc(&format!("{} {}", r.term, r.when)),
        exam = esc(&r.exam),
        pct = r.summary.percent,
        grade = esc(&r.summary.grade),
        gpa = r.summary.gpa,
        cls = if r.summary.passed { "vi-pass" } else { "vi-fail" },
        res = if r.summary.passed { "Passed" } else { "Not passed" },
        sub = esc(t.subject),
    )
}

fn results_form(path: &str) -> String {
    format!(
        r#"<form class="vi-form vi-inline-form" method="post" action="{}">{}{}<button class="vi-btn" type="submit">See results</button></form>"#,
        link(path),
        field("admission_no", "Admission number", r#" required maxlength="40""#),
        field("dob", "Date of birth", r#" type="date" required"#),
    )
}

async fn results_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}results/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !c.s.results {
        return not_found(&state, &headers, &path).await;
    }
    let main = format!(
        r#"<header class="vi-head"><h1>Results</h1><p class="vi-lede">Published results, with the {}'s admission number and date of birth.</p></header><div class="vi-narrow">{}</div>"#,
        esc(&c.s.terms().student.to_lowercase()),
        results_form(&path)
    );
    page(&state, &headers, &path, "Results", "", None, shell(&c, "results", &main)).await
}

async fn results_lookup(
    State(state): State<AppState>,
    vuuut_api::brute::ClientAddr(peer): vuuut_api::brute::ClientAddr,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}results/");
    let c = match open(&state, &headers, &HashMap::new(), &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !c.s.results {
        return not_found(&state, &headers, &path).await;
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    // Per record below, and per connection here: admission numbers run in
    // sequence, so trying one birthday against each of them in turn never
    // spends any one record's budget.
    if too_many_lookups(&state, &headers, peer).await {
        return back_to(&path, "error", "Too many tries. Please wait a little and try again.");
    }
    let no = f.get("admission_no").map(|v| v.trim().to_string()).unwrap_or_default();
    let dob = rules::date_or_empty(f.get("dob").map(String::as_str).unwrap_or(""));
    if vuuut_api::brute::check(
        &state.db,
        &format!("ims:results:{}", no.to_lowercase()),
        &vuuut_api::brute::Budget { free_retries: 6, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 },
    )
    .await
    .is_err()
    {
        return back_to(&path, "error", "Too many tries. Please wait a little and try again.");
    }
    let Some(st) = repo::student_by_admission(&state.db, &no).await.filter(|s| !dob.is_empty() && s.dob == dob) else {
        return back_to(&path, "error", "No results match that admission number and date of birth.");
    };
    let reports = vuuut_api::ims::report(&state, &c.s, &st, false).await;
    let t = c.s.terms();
    let main = format!(
        r#"<header class="vi-head"><h1>Results</h1><p class="vi-lede">{name} · {no}</p></header><div class="vi-narrow">{body}<p style="margin-top:24px"><a class="vi-link" href="{again}">Look up another</a></p></div>"#,
        name = esc(&st.name),
        no = esc(&st.admission_no),
        body = if reports.is_empty() {
            r#"<p class="vi-muted">No results have been published yet.</p>"#.to_string()
        } else {
            reports.iter().map(|r| report_html(r, &t)).collect()
        },
        again = link(&path),
    );
    page(&state, &headers, &path, "Results", "", None, shell(&c, "results", &main)).await
}

// ---------------------------------------------------------------------------
// the portal
// ---------------------------------------------------------------------------

async fn portal_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}portal/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !c.s.portal {
        return not_found(&state, &headers, &path).await;
    }
    let t = c.s.terms();
    let Some(member) = vuuut_api::members::current_member(&state, &headers).await else {
        let main = format!(
            r#"<header class="vi-head"><h1>Student & guardian portal</h1><p class="vi-lede">Attendance, results, the timetable and fees — for {students} and their families.</p></header>
<div class="vi-narrow vi-card vi-pad"><p>Sign in with the email the institute has for the {student} or a guardian. We'll email you a link — no password needed.</p><p><a class="vi-btn" href="{signin}" data-portal="signin">Sign in</a></p></div>"#,
            students = esc(&t.students.to_lowercase()),
            student = esc(&t.student.to_lowercase()),
            signin = "#/portal/signin",
        );
        return page(&state, &headers, &path, "Portal", "", None, shell(&c, "portal", &main)).await;
    };
    let students = repo::students_for_member(&state.db, &member.id, &member.email).await;
    if students.is_empty() {
        let main = format!(
            r#"<header class="vi-head"><h1>Portal</h1></header><div class="vi-narrow vi-card vi-pad"><p>You're signed in as <b>{}</b>, but no {} record uses this email. Please ask the office to add it to the record.</p></div>"#,
            esc(&member.email),
            esc(&t.student.to_lowercase())
        );
        return page(&state, &headers, &path, "Portal", "", None, shell(&c, "portal", &main)).await;
    }
    let chosen = q.get("student").and_then(|id| students.iter().find(|s| &s.id == id)).unwrap_or(&students[0]).clone();
    if chosen.member_id.is_none() {
        let _ = repo::set_student_member(&state.db, &chosen.id, Some(&member.id)).await;
    }
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let class = {
        let sec = chosen.section_id.as_deref().and_then(|id| sections.iter().find(|s| s.id == id));
        let prog = sec
            .map(|s| s.program_id.as_str())
            .or(chosen.program_id.as_deref())
            .and_then(|id| programs.iter().find(|p| p.id == id));
        match (prog, sec) {
            (Some(p), Some(s)) => format!("{} · {}", p.name, s.name),
            (Some(p), None) => p.name.clone(),
            _ => String::new(),
        }
    };
    // attendance
    let since = repo::current_session(&state.db)
        .await
        .map(|x| x.starts_on)
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| (Utc::now() - chrono::Duration::days(365)).format("%Y-%m-%d").to_string());
    let att = rules::attendance(&repo::attendance_counts(&state.db, &chosen.id, &since).await);
    let recent = repo::attendance_recent(&state.db, &chosen.id, 20).await;
    let strip: String = recent
        .iter()
        .rev()
        .map(|m| {
            format!(
                r#"<span class="vi-day vi-{s}" title="{d}: {l}"></span>"#,
                s = esc(&m.status),
                d = esc(&m.day),
                l = rules::label(rules::ATTENDANCE, &m.status)
            )
        })
        .collect();
    // timetable
    let subjects = repo::subjects(&state.db).await;
    let staff = repo::staff(&state.db).await;
    let periods = match &chosen.section_id {
        Some(sid) => repo::timetable(&state.db, sid).await,
        None => Vec::new(),
    };
    let week: String = c
        .s
        .week_order()
        .into_iter()
        .map(|d| (d, rules::day_name(d)))
        .filter(|(d, _)| periods.iter().any(|p| p.day == *d))
        .map(|(d, name)| {
            let cells: String = periods.iter().filter(|p| p.day == d).map(|p| {
                let sub = p.subject_id.as_deref().and_then(|i| subjects.iter().find(|s| s.id == i)).map(|s| s.name.as_str()).unwrap_or("Break");
                let teacher = p.teacher_id.as_deref().and_then(|i| staff.iter().find(|s| s.id == i)).map(|s| s.name.as_str()).unwrap_or("");
                format!(r#"<div class="vi-period" style="--h:{h}"><b>{sub}</b><span>{a}–{b}</span><small>{teacher}</small></div>"#, h = rules::hue(sub), sub = esc(sub), a = esc(&p.starts), b = esc(&p.ends), teacher = esc(teacher))
            }).collect();
            format!(r#"<div class="vi-day-col"><h4>{name}</h4>{cells}</div>"#)
        })
        .collect();
    // results
    let reports = vuuut_api::ims::report(&state, &c.s, &chosen, false).await;
    // fees
    let invoices = repo::invoices_for_student(&state.db, &chosen.id).await;
    let plans = repo::fee_plans(&state.db).await;
    let shop = vuuut_core::ecom::Settings::read(|k| state.settings.get_str(k));
    let shop_paths = vuuut_core::ecom::Paths::from_settings(&shop);
    let mut fee_rows = String::new();
    for i in &invoices {
        let pay = if i.is_open() && shop.enabled {
            let product = match i
                .plan_id
                .as_deref()
                .and_then(|pid| plans.iter().find(|p| p.id == pid))
                .and_then(|p| p.product_id.clone())
            {
                Some(pid) => vuuut_db::repos::ecom::find_product(&state.db, &pid)
                    .await
                    .ok()
                    .flatten()
                    .filter(|p| p.status == "active"),
                None => None,
            };
            product
                .map(|p| {
                    format!(
                        r#"<a class="vi-btn vi-btn-sm" href="{}">Pay online</a>"#,
                        esc(&vuuut_core::url::base(&shop_paths.public_path(&format!("/shop/products/{}/", p.handle))))
                    )
                })
                .unwrap_or_default()
        } else {
            String::new()
        };
        fee_rows.push_str(&format!(
            r#"<tr><td><b>{num}</b><br><span class="vi-muted vi-small">{title}</span></td><td>{due}</td><td class="vi-n">{amt}</td><td class="vi-n">{bal}</td><td>{st} {pay}</td></tr>"#,
            num = esc(&i.number),
            title = esc(&i.title),
            due = esc(&rules::human_date(&i.due_on)),
            amt = esc(&money(&c.s, i.amount_cents)),
            bal = esc(&money(&c.s, i.balance())),
            st = rules::label(rules::INVOICE_STATUSES, &i.status),
        ));
    }
    let owed: i64 = invoices.iter().map(|i| i.balance()).sum();
    // notices for students: the public boards' and the student board's
    let boards = NoticeBoards::load(&state).await;
    let notices = boards.for_students(&state, 6).await;
    // online courses
    let course_ids: Vec<String> = subjects
        .iter()
        .filter(|s| s.program_id.is_none() || s.program_id == chosen.program_id)
        .filter_map(|s| s.lms_course_id.clone())
        .collect();
    let courses: Vec<_> = vuuut_db::repos::lms::courses_by_ids(&state.db, &course_ids)
        .await
        .into_iter()
        .filter(|c| c.status == "published")
        .collect();
    let forums_on = state.settings.get_str("forums_enabled").map(|v| v.trim_matches('"') == "true").unwrap_or(false);

    let switcher = if students.len() > 1 {
        format!(
            r#"<div class="vi-chips">{}</div>"#,
            students
                .iter()
                .map(|s| format!(
                    r#"<a class="vi-chip{}" href="{}?student={}">{}</a>"#,
                    if s.id == chosen.id { " on" } else { "" },
                    link(&path),
                    esc(&s.id),
                    esc(&s.name)
                ))
                .collect::<String>()
        )
    } else {
        String::new()
    };
    let main = format!(
        r#"<header class="vi-head vi-portal-head">{face}<div><small class="vi-kicker">{no} · {class}</small><h1>{name}</h1><p class="vi-muted">Signed in as {email}</p></div></header>{switcher}
<div class="vi-stats"><div><b>{rate}%</b><span>Attendance</span></div><div><b>{absent}</b><span>Days absent</span></div><div><b>{last}</b><span>Latest grade</span></div><div><b>{owed}</b><span>Fees due</span></div></div>
<div class="vi-grid-2"><section class="vi-section"><h2>Attendance</h2><div class="vi-strip">{strip}</div><p class="vi-muted vi-small">{present} present · {late} late · {absent} absent · {excused} excused this {session}.</p></section>
<section class="vi-section"><h2>Notices</h2><div class="vi-list">{notices}</div></section></div>
<section class="vi-section"><h2>Timetable</h2>{week}</section>
<section class="vi-section"><h2>Results</h2>{reports}</section>
<section class="vi-section"><h2>Fees</h2>{fees}</section>
{learn}"#,
        face = face(&chosen.name, &chosen.photo, "vi-face vi-face-lg"),
        no = esc(&chosen.admission_no),
        class = esc(&class),
        name = esc(&chosen.name),
        email = esc(&member.email),
        rate = att.rate,
        absent = att.absent,
        last = esc(reports.first().map(|r| r.summary.grade.as_str()).unwrap_or("—")),
        owed = esc(&money(&c.s, owed)),
        strip = if strip.is_empty() {
            r#"<span class="vi-muted">No register marks yet.</span>"#.to_string()
        } else {
            strip
        },
        present = att.present,
        late = att.late,
        excused = att.excused,
        session = esc(&t.session.to_lowercase()),
        notices = if notices.is_empty() {
            r#"<p class="vi-muted">No notices.</p>"#.to_string()
        } else {
            notices.iter().map(|n| boards.row(n)).collect()
        },
        week = if week.is_empty() {
            r#"<p class="vi-muted">No timetable yet.</p>"#.to_string()
        } else {
            format!(r#"<div class="vi-week">{week}</div>"#)
        },
        reports = if reports.is_empty() {
            r#"<p class="vi-muted">No published results yet.</p>"#.to_string()
        } else {
            reports.iter().map(|r| report_html(r, &t)).collect()
        },
        fees = if fee_rows.is_empty() {
            r#"<p class="vi-muted">No invoices.</p>"#.to_string()
        } else {
            format!(
                r#"<table class="vi-table"><thead><tr><th>Invoice</th><th>Due</th><th class="vi-n">Amount</th><th class="vi-n">Balance</th><th></th></tr></thead><tbody>{fee_rows}</tbody></table><p class="vi-fine">Paying online? Put the admission number <b>{}</b> in the order note so the payment reaches the right account.</p>"#,
                esc(&chosen.admission_no)
            )
        },
        learn = if courses.is_empty() && !forums_on {
            String::new()
        } else {
            format!(
                r#"<section class="vi-section"><h2>Learn online</h2><div class="vi-cards">{}{}</div></section>"#,
                courses.iter().map(|co| format!(r#"<a class="vi-card vi-pad" href="{}"><small class="vi-kicker">Online course</small><b>{}</b><span class="vi-muted">{}</span></a>"#, esc(&vuuut_core::url::base(&format!("/courses/{}/", co.slug))), esc(&co.title), esc(&co.subtitle))).collect::<String>(),
                if forums_on { format!(r#"<a class="vi-card vi-pad" href="{}"><small class="vi-kicker">Community</small><b>Forums</b><span class="vi-muted">Ask questions and talk with classmates and families.</span></a>"#, esc(&vuuut_core::url::base("/forums/"))) } else { String::new() },
            )
        },
    );
    page(&state, &headers, &path, "Portal", "", None, shell(&c, "portal", &main)).await
}
