//! Tools → Job Boards & Recruitment: the admin screens.
//!
//! The rules are [`vuuut_core::jobs`], the queries [`vuuut_db::repos::jobs`],
//! the emails, CV files and alert mailer `vuuut_api::jobs`, and the public
//! board at `/jobs/` is `vuuut_front::jobs`. Here:
//!
//! * **Overview** (`/vuuut/jobs/`) — what is on the board, applications over
//!   the last thirty days, the newest applications, jobs waiting for review
//!   and jobs about to expire.
//! * **Jobs** — every job, filtered, and the job editor (`jobs/editor.rs`):
//!   the same two-column editor as a property or a store product — the
//!   description in Koenig, cards for the role, location, salary, skills and
//!   benefits, how to apply and the screening questions, status, dates and
//!   organisation down the side. Jobs sent in from the site wait here for
//!   review.
//! * **Applications** (`jobs/applications.rs`) — every candidate, as a list
//!   or a pipeline board by stage: rate, move, note, download the CV.
//! * **Companies** (`jobs/companies.rs`), **Categories**
//!   (`jobs/categories.rs`), **Alerts** (`jobs/alerts.rs`) and **Settings**
//!   (`jobs/settings.rs`).
//!
//! ## The security contract
//!
//! Editor and above for jobs, companies, applications and alerts;
//! Administrator for categories, settings and the sample loader. Every write
//! is origin-checked. The description goes through the same Koenig renderer
//! as posts; everything else is rebuilt by `vuuut_core::jobs` and escaped
//! where it is shown. Applications and alert sign-ups are other people's
//! personal data: gated like members (Editor and up), never public, CVs are
//! only read back through a path the rules module validates, and the CSV
//! exports defuse formulas.

use super::*;
use vuuut_core::jobs::{self as rules, Settings, Status};
use vuuut_db::repos::jobs as repo;

mod alerts;
mod applications;
mod categories;
mod companies;
mod editor;
mod sample;
mod settings;
pub(crate) use alerts::*;
pub(crate) use applications::*;
pub(crate) use categories::*;
pub(crate) use companies::*;
pub(crate) use editor::*;
pub(crate) use sample::sample_load;
pub use sample::{seed_sample_jobs, seed_university_jobs, Loaded};
pub(crate) use settings::*;

const BASE: &str = "/vuuut/jobs/";
const LISTINGS: &str = "/vuuut/jobs/listings/";
const APPLICATIONS: &str = "/vuuut/jobs/applications/";
const COMPANIES: &str = "/vuuut/jobs/companies/";

async fn guard(state: &AppState, headers: &HeaderMap, role: Role, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, role).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let (path, anchor) = path.split_once('#').map(|(p, a)| (p, format!("#{a}"))).unwrap_or((path, String::new()));
    let joiner = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{path}{joiner}{encoded}{anchor}")).into_response()
}

pub(crate) fn job_settings(state: &AppState) -> Settings {
    vuuut_api::jobs::settings(state)
}

/// The site's public address for an internal `/jobs/…` path.
fn public_href(s: &Settings, path: &str) -> String {
    vuuut_core::url::base(&s.paths.public_path(path))
}

fn today() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

fn tabs(active: &str, admin: bool, new_apps: i64, pending: i64) -> String {
    let tab = |key: &str, label: &str, href: &str, badge: i64| {
        format!(
            r#"<a class="seg{on}" href="{href}">{label}{b}<span style="width:8px"></span></a>"#,
            on = if key == active { " on" } else { "" },
            label = esc(label),
            b = if badge > 0 { format!(r#" <span class="lm-badge">{badge}</span>"#) } else { String::new() },
        )
    };
    format!(
        r#"<div class="seg-bar rise" style="--i:1">{}{}{}{}{}{}{}</div>"#,
        tab("overview", "Overview", BASE, 0),
        tab("listings", "Jobs", LISTINGS, pending),
        tab("applications", "Applications", APPLICATIONS, new_apps),
        tab("companies", "Companies", COMPANIES, 0),
        tab("alerts", "Alerts", "/vuuut/jobs/alerts/", 0),
        if admin { tab("categories", "Categories", "/vuuut/jobs/categories/", 0) } else { String::new() },
        if admin { tab("settings", "Settings", "/vuuut/jobs/settings/", 0) } else { String::new() },
    )
}

async fn tabs_for(state: &AppState, active: &str, actor: &Actor) -> String {
    let new_apps = repo::application_counts(&state.db, None).await.get("new").copied().unwrap_or(0);
    let pending = repo::counts(&state.db).await.get("status:pending").copied().unwrap_or(0);
    tabs(active, actor.role.is_admin(), new_apps, pending)
}

fn tile(label: &str, value: &str, detail: &str, href: Option<&str>, icon: &str, tint: &str) -> String {
    let body = format!(
        r#"<span class="ic tint-{tint}">{ic}</span><span class="dr-tile-value">{value}</span><span class="dr-tile-label">{label}</span><span class="dr-tile-detail">{detail}</span>"#,
        ic = svg(icon),
        value = esc(value),
        label = esc(label),
        detail = esc(detail),
    );
    match href {
        Some(h) => format!(r#"<a class="card padded dr-tile" href="{h}">{body}</a>"#),
        None => format!(r#"<div class="card padded dr-tile">{body}</div>"#),
    }
}

/// The chip for a job: its status, or Expired when a published job's date
/// has passed.
fn status_chip(j: &repo::Job, today: &str) -> (&'static str, &'static str) {
    if j.is_published() && j.is_expired(today) {
        return ("error", "Expired");
    }
    match Status::from_key(&j.status) {
        Status::Published => ("published", "Live"),
        Status::Pending => ("scheduled", "To review"),
        Status::Draft => ("tonal", "Draft"),
        Status::Closed => ("draft", "Closed"),
    }
}

fn date(d: &str) -> String {
    esc(d.get(..10).unwrap_or(d))
}

/// A company's logo or initials, small.
fn company_mark(c: Option<&repo::Company>) -> String {
    match c {
        Some(c) if !c.logo.is_empty() => {
            format!(r#"<img class="jb-logo" src="{}" alt="" loading="lazy">"#, esc(&c.logo))
        }
        Some(c) => format!(r#"<span class="jb-logo jb-logo-text">{}</span>"#, esc(&c.initials())),
        None => format!(r#"<span class="ic tint-blue">{}</span>"#, svg("work")),
    }
}

fn job_row(
    s: &Settings,
    j: &repo::Job,
    companies: &[repo::Company],
    categories: &[repo::Category],
    today: &str,
) -> String {
    let (chip, label) = status_chip(j, today);
    let company = j.company_id.as_deref().and_then(|id| companies.iter().find(|c| c.id == id));
    let cat = j.category_id.as_deref().and_then(|id| categories.iter().find(|c| c.id == id)).map(|c| c.name.clone());
    let detail = [
        company.map(|c| c.name.clone()),
        Some(j.location_label()).filter(|l| !l.is_empty()),
        Some(j.type_labels().join(", ")).filter(|l| !l.is_empty()),
        Some(j.salary_short(&s.currency)).filter(|x| !x.is_empty()),
        cat,
        (!j.expires_at.is_empty())
            .then(|| format!("{} {}", if j.is_expired(today) { "expired" } else { "until" }, j.expires_at)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ");
    format!(
        r#"<div class="row dr-listing jb-row">{mark}
<div class="body"><span class="title"><a href="{LISTINGS}{id}/">{title}</a> <span class="chip {chip}">{label}</span>{feat}{filled}</span>
<span class="detail">{detail}</span></div>
<div class="trailing pr-row-nums"><span title="Views">{eye} {views}</span><a href="{APPLICATIONS}?job={id}" title="Applications">{people} {apps}</a><a class="icon-btn" href="{LISTINGS}{id}/" title="Edit">{edit}</a></div></div>"#,
        mark = company_mark(company),
        id = esc(&j.id),
        title = esc(&j.title),
        feat = if j.is_featured() { r#" <span class="chip tonal">Featured</span>"# } else { "" },
        filled = if j.is_filled() { r#" <span class="chip draft">Filled</span>"# } else { "" },
        detail = esc(&detail),
        eye = svg("eye"),
        views = j.views,
        people = svg("group"),
        apps = j.applications,
        edit = svg("edit"),
    )
}

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------

pub(crate) async fn jobs_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = job_settings(&state);
    let today = today();
    let since = vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(30)));
    let counts = repo::counts(&state.db).await;
    let n = |k: &str| counts.get(k).copied().unwrap_or(0);
    let app_counts = repo::application_counts(&state.db, None).await;
    let new_apps = app_counts.get("new").copied().unwrap_or(0);
    let in_pipeline: i64 = app_counts.iter().filter(|(k, _)| rules::stage_open(k)).map(|(_, v)| v).sum();
    let hired = app_counts.get("hired").copied().unwrap_or(0);
    let alerts = repo::alert_counts(&state.db).await;
    let companies = repo::companies(&state.db, false).await;
    let categories = repo::categories(&state.db).await;
    let views = repo::total_views(&state.db).await;

    let live = if s.enabled {
        format!(
            r#"<div class="card padded dr-live rise" style="--i:2"><span class="ic tint-green">{ic}</span><div><b>The job board is live</b>
<p class="muted">At <a href="{href}" target="_blank" rel="noopener">{site}{home}</a> · {subs}</p></div></div>"#,
            ic = svg("globe"),
            href = public_href(&s, "/jobs/"),
            site = esc(state.site_url().trim_end_matches('/')),
            home = esc(&s.paths.public_path("/jobs/")),
            subs = esc(match s.submissions {
                rules::Submissions::Off => "only staff post jobs",
                rules::Submissions::Review => "anyone can post a job for review",
                rules::Submissions::Publish => "anyone can post a job, live at once",
            }),
        )
    } else {
        format!(
            r#"<div class="card padded dr-live dr-off rise" style="--i:2"><span class="ic tint-amber">{ic}</span><div><b>The job board is not public yet.</b>
<p class="muted">Switch it on in Settings to publish your jobs at {home}.</p></div>{btn}</div>"#,
            ic = svg("hide"),
            home = esc(&s.paths.public_path("/jobs/")),
            btn = if actor.role.is_admin() {
                format!(r#"<a class="btn" href="/vuuut/jobs/settings/">{} Settings</a>"#, svg("settings"))
            } else {
                String::new()
            },
        )
    };

    // Thirty bars, one a day.
    let per_day: HashMap<String, i64> = repo::applications_per_day(&state.db, &since).await.into_iter().collect();
    let days: Vec<(String, i64)> = (0..30)
        .rev()
        .map(|i| {
            let d = (chrono::Utc::now() - chrono::Duration::days(i)).format("%Y-%m-%d").to_string();
            let v = per_day.get(&d).copied().unwrap_or(0);
            (d, v)
        })
        .collect();
    let month: i64 = days.iter().map(|(_, v)| v).sum();
    let peak = days.iter().map(|(_, v)| *v).max().unwrap_or(0).max(1);
    let chart = format!(
        r#"<div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{month}</b><span class="muted">applications in the last 30 days</span></div>
<div class="lm-chart" role="img" aria-label="Applications per day">{bars}</div></div>"#,
        bars = days
            .iter()
            .map(|(d, v)| format!(
                r#"<span title="{d}: {v}" style="--h:{h}%"></span>"#,
                h = (v * 100 / peak).max(if *v > 0 { 6 } else { 2 })
            ))
            .collect::<String>(),
    );

    let (recent, _) =
        repo::browse_applications(&state.db, &repo::ApplicationQuery { limit: 6, ..Default::default() }).await;
    let recent_list = if recent.is_empty() {
        r#"<div class="card padded"><p class="muted" style="margin:0">No applications yet. Candidates who apply on a job page arrive here, with their CV.</p></div>"#.to_string()
    } else {
        format!(r#"<div class="card rows">{}</div>"#, recent.iter().map(application_row).collect::<String>())
    };

    let (pending, _) = repo::browse(
        &state.db,
        &repo::Browse { status: Some("pending"), sort: "newest", limit: 6, ..Default::default() },
    )
    .await
    .unwrap_or_default();
    let review = if pending.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">Waiting for review</div><div class="card rows">{}</div>"#,
            pending.iter().map(|j| review_row(j, &companies)).collect::<String>()
        )
    };
    let expiring = repo::expiring(&state.db, 7, 6).await;
    let expiring_list = if expiring.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">Expiring this week</div><div class="card rows">{}</div>"#,
            expiring.iter().map(|j| job_row(&s, j, &companies, &categories, &today)).collect::<String>()
        )
    };
    let (top, total_jobs) =
        repo::browse(&state.db, &repo::Browse { sort: "applications", limit: 6, ..Default::default() })
            .await
            .unwrap_or_default();
    let top_list = if total_jobs == 0 {
        format!(
            r#"<div class="card padded lm-empty"><span class="ic tint-blue">{ic}</span><h3>Post your first job</h3>
<p class="muted">Add the role, the salary, where it is and how to apply — candidates send their CV and answer your questions on the job page. Or start from a sample board you can edit.</p>
<div class="lm-empty-actions"><a class="btn" href="{LISTINGS}new/">{add} New job</a>{sample}</div></div>"#,
            ic = svg("work"),
            add = svg("add"),
            sample = if actor.role.is_admin() {
                format!(
                    r#"<form method="post" action="/vuuut/jobs/sample/"><button class="btn tonal" type="submit">{} Load sample jobs</button></form>"#,
                    svg("box")
                )
            } else {
                String::new()
            },
        )
    } else {
        format!(
            r#"<div class="card rows">{}</div>"#,
            top.iter().map(|j| job_row(&s, j, &companies, &categories, &today)).collect::<String>()
        )
    };

    page_for_role(
        actor.role,
        "Job Boards & Recruitment",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}{live}
<div class="dr-tiles rise" style="--i:3">{a}{b}{c}{d}{e}</div>
<div class="lm-overview rise" style="--i:4"><div><div class="section">Applications</div>{chart}
<div class="section">Latest applications</div>{recent_list}</div>
<div>{review}<div class="section">Most applied for</div>{top_list}{expiring_list}</div></div>"#,
            head = crate::tools::tool_head("jobs", None, &format!(
                r#"<a class="btn text" href="{LISTINGS}export.csv">{dl} Export CSV</a><a class="btn" href="{LISTINGS}new/">{add} New job</a>"#,
                dl = svg("import"),
                add = svg("add"),
            )),
            tabs = tabs("overview", actor.role.is_admin(), new_apps, n("status:pending")),
            banner = flash_banner(&q),
            a = tile("Open jobs", &n("open").to_string(), &format!("{} live · {} filled", n("live"), n("filled")), Some(&format!("{LISTINGS}?status=published")), "work", "blue"),
            b = tile("New applications", &new_apps.to_string(), &format!("{in_pipeline} in the pipeline"), Some(&format!("{APPLICATIONS}?status=new")), "group", if new_apps > 0 { "amber" } else { "slate" }),
            c = tile("Hired", &hired.to_string(), "Candidates marked hired", Some(&format!("{APPLICATIONS}?status=hired")), "check", "green"),
            d = tile("To review", &n("status:pending").to_string(), &format!("{} expired", n("expired")), Some(&format!("{LISTINGS}?status=pending")), "inbox", if n("status:pending") > 0 { "amber" } else { "slate" }),
            e = tile("Job views", &views.to_string(), &format!("{} alert subscribers", alerts.get("active").copied().unwrap_or(0)), Some("/vuuut/jobs/alerts/"), "eye", "purple"),
        ),
        true,
    )
    .into_response()
}

fn review_row(j: &repo::Job, companies: &[repo::Company]) -> String {
    let company = j.company_id.as_deref().and_then(|id| companies.iter().find(|c| c.id == id));
    format!(
        r#"<div class="row dr-listing">{mark}<div class="body"><span class="title"><a href="{LISTINGS}{id}/">{t}</a></span><span class="detail">{who} · sent {when}</span></div>
<div class="trailing jb-review"><form method="post" action="{LISTINGS}{id}/state/"><input type="hidden" name="action" value="approve"><button class="btn small" type="submit">{ok} Approve</button></form>
<form method="post" action="{LISTINGS}{id}/state/"><input type="hidden" name="action" value="reject"><button class="btn tonal small" type="submit">Reject</button></form></div></div>"#,
        mark = company_mark(company),
        id = esc(&j.id),
        t = esc(&j.title),
        who = esc(&[company.map(|c| c.name.clone()).unwrap_or_default(), j.submitter_email.clone()]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")),
        when = date(&j.created_at),
        ok = svg("check"),
    )
}

pub(crate) fn application_row(a: &repo::Application) -> String {
    let stage = rules::STAGES.iter().find(|s| s.0 == a.status).copied().unwrap_or(rules::STAGES[0]);
    format!(
        r#"<div class="row dr-listing"><span class="lm-avatar">{initial}</span>
<div class="body"><span class="title"><a href="{APPLICATIONS}{id}/">{who}</a> <span class="chip {chip}">{label}</span>{stars}{cv}</span>
<span class="detail">{what} · {when}</span></div></div>"#,
        initial = esc(&a.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default()),
        id = esc(&a.id),
        who = esc(&a.name),
        chip = stage.2,
        label = stage.1,
        stars = if a.rating > 0 {
            format!(
                r#" <span class="jb-stars" title="{r} of 5">{}</span>"#,
                "★".repeat(a.rating as usize),
                r = a.rating
            )
        } else {
            String::new()
        },
        cv = if a.has_resume() { r#" <span class="chip tonal">CV</span>"# } else { "" },
        what = esc(if a.job_title.is_empty() { "A job since deleted" } else { &a.job_title }),
        when = date(&a.created_at),
    )
}

// ---------------------------------------------------------------------------
// the job list
// ---------------------------------------------------------------------------

/// The list's filters, each reduced to a known value so the links rebuilt
/// from them cannot carry anything else.
struct ListFilters {
    query: String,
    status: Option<&'static str>,
    expired: bool,
    company_id: Option<String>,
    category_id: Option<String>,
}

fn list_filters(
    q: &HashMap<String, String>,
    companies: &[repo::Company],
    categories: &[repo::Category],
) -> ListFilters {
    let raw = q.get("status").map(String::as_str);
    ListFilters {
        query: q.get("q").map(|v| v.chars().take(100).collect::<String>()).unwrap_or_default(),
        status: Status::ALL.iter().map(|s| s.key()).find(|k| raw == Some(*k)),
        expired: raw == Some("expired"),
        company_id: q.get("company").filter(|t| companies.iter().any(|x| &x.id == *t)).cloned(),
        category_id: q.get("category").filter(|t| categories.iter().any(|x| &x.id == *t)).cloned(),
    }
}

pub(crate) async fn listings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = job_settings(&state);
    let today = today();
    let companies = repo::companies(&state.db, false).await;
    let categories = repo::categories(&state.db).await;
    let f = list_filters(&q, &companies, &categories);
    let terms = vuuut_core::directory::search_terms(&f.query);
    let (items, total) = repo::browse(
        &state.db,
        &repo::Browse {
            terms: &terms,
            status: if f.expired { Some("published") } else { f.status },
            expired_only: f.expired,
            company_id: f.company_id.as_deref(),
            category_id: f.category_id.as_deref(),
            sort: "updated",
            limit: 500,
            ..Default::default()
        },
    )
    .await
    .unwrap_or_default();
    let status_now = if f.expired { "expired" } else { f.status.unwrap_or("") };
    let st: String = [
        ("", "Any status"),
        ("published", "Live"),
        ("pending", "To review"),
        ("draft", "Draft"),
        ("closed", "Closed"),
        ("expired", "Expired"),
    ]
    .iter()
    .map(|(v, l)| {
        format!(r#"<option value="{v}"{s}>{l}</option>"#, s = if status_now == *v { " selected" } else { "" })
    })
    .collect();
    let company_opts: String = std::iter::once(r#"<option value="">All companies</option>"#.to_string())
        .chain(companies.iter().map(|t| {
            format!(
                r#"<option value="{id}"{s}>{n}</option>"#,
                id = esc(&t.id),
                s = if f.company_id.as_deref() == Some(t.id.as_str()) { " selected" } else { "" },
                n = esc(&t.name)
            )
        }))
        .collect();
    let cat_opts: String = std::iter::once(r#"<option value="">All categories</option>"#.to_string())
        .chain(categories.iter().map(|t| {
            format!(
                r#"<option value="{id}"{s}>{n}</option>"#,
                id = esc(&t.id),
                s = if f.category_id.as_deref() == Some(t.id.as_str()) { " selected" } else { "" },
                n = esc(&t.name)
            )
        }))
        .collect();
    let rows: String = items
        .iter()
        .map(|j| {
            if j.status == "pending" {
                review_row(j, &companies)
            } else {
                job_row(&s, j, &companies, &categories, &today)
            }
        })
        .collect();
    page_for_role(
        actor.role,
        "Jobs",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<form class="dr-filter pr-filter rise" style="--i:2" method="get" action="{LISTINGS}">
<label class="field" style="margin:0;flex:2"><input type="search" name="q" value="{q}" placeholder=" " maxlength="100"><span>Search title, skills, company, city</span></label>
<label class="field fixed" style="margin:0"><select name="status">{st}</select><span>Status</span>{caret}</label>
<label class="field fixed" style="margin:0"><select name="company">{company_opts}</select><span>Company</span>{caret}</label>
<label class="field fixed" style="margin:0"><select name="category">{cat_opts}</select><span>Category</span>{caret}</label>
<button class="btn tonal" type="submit">{search} Filter</button></form>
<p class="muted dr-lead">{count}</p>
<div class="rise" style="--i:3">{body}</div>"#,
            head = crate::tools::tool_head_back("jobs", BASE, None, &format!(r#"<a class="btn" href="{LISTINGS}new/">{} New job</a>"#, svg("add"))),
            tabs = tabs_for(&state, "listings", &actor).await,
            banner = flash_banner(&q),
            q = esc(&f.query),
            caret = SELECT_CARET,
            search = svg("search"),
            count = esc(&countable(total, "job")),
            body = if items.is_empty() {
                format!(r#"<div class="card padded"><p class="muted" style="margin:0 0 12px">No jobs match.</p><a class="btn" href="{LISTINGS}new/">{} New job</a></div>"#, svg("add"))
            } else {
                format!(r#"<div class="card rows">{rows}</div>"#)
            },
        ),
        true,
    )
    .into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct StateForm {
    action: String,
    back: String,
}

/// One-click changes from the lists: approve, reject, close, reopen,
/// mark filled, renew.
pub(crate) async fn job_state(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<StateForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || repo::find(&state.db, &id).await.is_none() {
        return flash_to(LISTINGS, "error", "That job could not be found.");
    }
    let s = job_settings(&state);
    let days = if s.duration_days > 0 { s.duration_days } else { rules::DEFAULT_DURATION };
    let back = if f.back == "edit" { format!("{LISTINGS}{id}/") } else { LISTINGS.to_string() };
    let (result, msg) = match f.action.as_str() {
        "approve" => {
            (repo::set_state(&state.db, &id, Some("published"), None, None).await, "Approved — the job is live.")
        }
        "reject" | "close" => {
            (repo::set_state(&state.db, &id, Some("closed"), None, None).await, "The job is closed and off the board.")
        }
        "publish" => (repo::set_state(&state.db, &id, Some("published"), None, None).await, "Published."),
        "filled" => (repo::set_state(&state.db, &id, None, Some(true), None).await, "Marked as filled."),
        "unfilled" => (repo::set_state(&state.db, &id, None, Some(false), None).await, "Open again."),
        "renew" => (
            repo::set_state(&state.db, &id, Some("published"), None, Some(days)).await,
            "Renewed — it's on the board again.",
        ),
        _ => return flash_to(&back, "error", "Unknown action."),
    };
    match result {
        Ok(()) => flash_to(&back, "ok", msg),
        Err(_) => flash_to(&back, "error", "That could not be changed."),
    }
}

/// Every job, for a spreadsheet. Formulas defused, every cell quoted.
pub(crate) async fn export_csv(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let s = job_settings(&state);
    let companies = repo::companies(&state.db, false).await;
    let categories = repo::categories(&state.db).await;
    let (rows, _) = repo::browse(&state.db, &repo::Browse { sort: "title", limit: 1000, ..Default::default() })
        .await
        .unwrap_or_default();
    let cell = |v: &str| format!("\"{}\"", vuuut_core::forms::csv_safe(v).replace('"', "\"\""));
    let money = |c: i64| if c > 0 { format!("{}.{:02}", c / 100, c % 100) } else { String::new() };
    let mut out = String::from("title,status,company,category,job_types,workplace,city,region,country,salary_min,salary_max,salary_period,currency,experience,apply_method,deadline,expires_at,featured,filled,views,applications,published_at,url\n");
    for j in &rows {
        let c = j
            .company_id
            .as_deref()
            .and_then(|id| companies.iter().find(|x| x.id == id))
            .map(|x| x.name.clone())
            .unwrap_or_default();
        let k = j
            .category_id
            .as_deref()
            .and_then(|id| categories.iter().find(|x| x.id == id))
            .map(|x| x.name.clone())
            .unwrap_or_default();
        out.push_str(
            &[
                cell(&j.title),
                cell(&j.status),
                cell(&c),
                cell(&k),
                cell(&j.job_types),
                cell(&j.workplace),
                cell(&j.city),
                cell(&j.region),
                cell(&j.country),
                cell(&money(j.salary_min_cents)),
                cell(&money(j.salary_max_cents)),
                cell(&j.salary_period),
                cell(&s.currency),
                cell(&j.experience),
                cell(&j.apply_method),
                cell(&j.deadline),
                cell(&j.expires_at),
                cell(&j.featured.to_string()),
                cell(&j.filled.to_string()),
                cell(&j.views.to_string()),
                cell(&j.applications.to_string()),
                cell(j.published_at.as_deref().unwrap_or("")),
                cell(&vuuut_core::url::absolute(&state.site_url(), &public_href(&s, &format!("/jobs/{}/", j.slug)))),
            ]
            .join(","),
        );
        out.push('\n');
    }
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"jobs-{}.csv\"", crate::export_date_stamp())),
        ],
        out,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forged_list_filter_collapses_to_the_default() {
        let q: HashMap<String, String> = [("status", "<script>"), ("company", "nope"), ("category", "x")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let f = list_filters(&q, &[], &[]);
        assert_eq!((f.status, f.expired, f.company_id, f.category_id), (None, false, None, None));
        let q: HashMap<String, String> =
            [("status", "expired")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        assert!(list_filters(&q, &[], &[]).expired);
    }

    #[test]
    fn a_published_job_past_its_date_reads_as_expired() {
        let j = repo::Job { status: "published".into(), expires_at: "2026-01-01".into(), ..Default::default() };
        assert_eq!(status_chip(&j, "2026-11-30").1, "Expired");
        let j = repo::Job { status: "pending".into(), ..Default::default() };
        assert_eq!(status_chip(&j, "2026-11-30").1, "To review");
    }

    #[test]
    fn a_hostile_title_and_candidate_are_escaped_in_the_lists() {
        let j = repo::Job {
            id: "x".into(),
            title: "<img src=x onerror=alert(1)>".into(),
            status: "published".into(),
            ..Default::default()
        };
        let html = job_row(&Settings::default(), &j, &[], &[], "2026-11-30");
        assert!(!html.contains("<img src=x") && html.contains("&lt;img src=x"));
        let a = repo::Application {
            id: "a".into(),
            name: "<script>x</script>".into(),
            job_title: "<b>".into(),
            status: "new".into(),
            ..Default::default()
        };
        let html = application_row(&a);
        assert!(!html.contains("<script>") && !html.contains("<b>"));
    }
}
