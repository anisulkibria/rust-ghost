//! Apps → Institute Management System: the admin screens (`/vuuut/ims/`).
//!
//! One institute — a school, a college or a university — and everything a
//! front office, a registrar and a bursar keep: admissions, students and
//! guardians, staff, the academic structure, the timetable, attendance,
//! exams and report cards, fees, notices and the academic calendar. The
//! rules are [`vuuut_core::ims`], the queries [`vuuut_db::repos::ims`], the
//! emails and the other apps it works with `vuuut_api::ims`, and the public
//! pages at `/institute/` are `vuuut_front::ims`.
//!
//! | tab | file | who |
//! |---|---|---|
//! | Overview | here | Editor |
//! | Admissions | `ims/admissions.rs` | Editor |
//! | Students | `ims/students.rs` | Editor (delete: Administrator) |
//! | Staff | `ims/staff.rs` | Editor (delete: Administrator) |
//! | Academics | `ims/academics.rs` — sessions, departments, programs, sections, subjects | Administrator |
//! | Timetable | `ims/timetable.rs` | Editor |
//! | Attendance | `ims/attendance.rs` | Editor |
//! | Exams | `ims/exams.rs` — exams, marks, results | Editor |
//! | Fees | `ims/fees.rs` — plans, invoices, payments, receipts | Editor (plans: Administrator) |
//! | Calendar | `ims/calendar.rs` — opens the academic calendar in Tools → Calendars (notices: Tools → Notice board) | Editor |
//! | Settings | `ims/settings.rs` — the institute, the site, grades, integrations | Administrator |
//!
//! The role is a ceiling; the Permissions matrix grants the app itself per
//! role. Every write is origin-checked. Students, guardians, applications,
//! marks and fees are personal data: nothing here is public, and CSV
//! exports defuse formulas. The words on every screen follow the kind of
//! institute ([`vuuut_core::ims::Terms`]): a school's "Class" and "Section"
//! are a university's "Programme" and "Batch".

use super::*;
use vuuut_core::ims::{self as rules, Settings, Terms};
use vuuut_db::repos::ims as repo;

mod academics;
mod admissions;
mod attendance;
mod calendar;
mod exams;
mod fees;
mod sample;
mod settings;
mod staff;
mod students;
mod timetable;
pub(crate) use academics::*;
pub(crate) use admissions::*;
pub(crate) use attendance::*;
pub(crate) use calendar::*;
pub(crate) use exams::*;
pub(crate) use fees::*;
pub(crate) use sample::sample_load;
pub use sample::{seed_english_school, seed_sample_institute};
pub(crate) use settings::*;
pub(crate) use staff::*;
pub(crate) use students::*;
pub(crate) use timetable::*;

const BASE: &str = "/vuuut/ims/";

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

pub(crate) fn ims_settings(state: &AppState) -> Settings {
    vuuut_api::ims::settings(state)
}

fn today() -> String {
    vuuut_api::ims::today()
}

fn days_ago(n: i64) -> String {
    (chrono::Utc::now() - chrono::Duration::days(n)).format("%Y-%m-%d").to_string()
}

fn is_id(v: &str) -> bool {
    vuuut_core::ids::is_objectid(v)
}

/// An id from a form or query, when it looks like one.
fn id_of(v: Option<&String>) -> Option<String> {
    v.map(|s| s.trim().to_string()).filter(|s| is_id(s))
}

fn money(s: &Settings, cents: i64) -> String {
    rules::amount(cents, &s.currency)
}

fn date(d: &str) -> String {
    esc(&rules::human_date(d))
}

/// The tab bar every IMS screen carries — the same wrapping `seg-bar` the
/// other apps (Shop, Courses, Booking) use, so eleven tabs never scroll.
fn tabs(active: &str, admin: bool, t: &Terms, new_apps: i64) -> String {
    let tab = |k: &str, label: &str, href: &str, badge: i64| {
        let on = k == active;
        format!(
            r#"<a class="seg{on}" href="{href}"{cur}>{label}{b}<span style="width:8px"></span></a>"#,
            on = if on { " on" } else { "" },
            cur = if on { r#" aria-current="page""# } else { "" },
            label = esc(label),
            b = if badge > 0 { format!(r#" <span class="lm-badge">{badge}</span>"#) } else { String::new() },
        )
    };
    format!(
        r#"<nav class="seg-bar rise" style="--i:1" aria-label="Institute Management System">{}{}{}{}{}{}{}{}{}{}{}</nav>"#,
        tab("overview", "Overview", BASE, 0),
        tab("admissions", "Admissions", "/vuuut/ims/admissions/", new_apps),
        tab("students", t.students, "/vuuut/ims/students/", 0),
        tab("staff", t.staff_plural, "/vuuut/ims/staff/", 0),
        if admin { tab("academics", "Academics", "/vuuut/ims/academics/", 0) } else { String::new() },
        tab("timetable", "Timetable", "/vuuut/ims/timetable/", 0),
        tab("attendance", "Attendance", "/vuuut/ims/attendance/", 0),
        tab("exams", "Exams & results", "/vuuut/ims/exams/", 0),
        tab("fees", "Fees", "/vuuut/ims/fees/", 0),
        tab("calendar", "Calendar", "/vuuut/ims/calendar/", 0),
        if admin { tab("settings", "Settings", "/vuuut/ims/settings/", 0) } else { String::new() },
    )
}

async fn tabs_for(state: &AppState, active: &str, actor: &Actor) -> String {
    let s = ims_settings(state);
    let new_apps = repo::application_counts(&state.db).await.get("new").copied().unwrap_or(0);
    tabs(active, actor.role.is_admin(), &s.terms(), new_apps)
}

/// The header (back to Apps, title, actions) and tabs.
async fn head(state: &AppState, actor: &Actor, active: &str, form_id: Option<&str>, actions: &str) -> String {
    format!("{}{}", crate::tools::tool_head("ims", form_id, actions), tabs_for(state, active, actor).await)
}

/// A screen of the app, in the admin shell.
fn screen(actor: &Actor, title: &str, body: String) -> Response {
    page_for_role(actor.role, title, "apps", Some(&actor.user), &body, true).into_response()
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

/// A `<select>` field. `options` are `(value, label)`; an empty first value
/// is offered when `blank` is given.
fn select(
    name: &str,
    label: &str,
    options: &[(String, String)],
    current: &str,
    blank: Option<&str>,
    required: bool,
) -> String {
    let mut opts = String::new();
    if let Some(b) = blank {
        opts.push_str(&format!(r#"<option value="">{}</option>"#, esc(b)));
    }
    for (v, l) in options {
        opts.push_str(&format!(
            r#"<option value="{v}"{s}>{l}</option>"#,
            v = esc(v),
            s = if v == current { " selected" } else { "" },
            l = esc(l)
        ));
    }
    format!(
        r#"<label class="field fixed"><select name="{name}"{req}>{opts}</select><span>{l}</span>{SELECT_CARET}</label>"#,
        req = if required { " required" } else { "" },
        l = esc(label),
    )
}

fn list_options(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(k, l)| ((*k).to_string(), (*l).to_string())).collect()
}

/// A text field. `extra` is trusted attribute text from this module.
fn input(name: &str, label: &str, value: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

fn textarea(name: &str, label: &str, value: &str, rows: u32, max: usize) -> String {
    format!(
        r#"<label class="field"><textarea name="{name}" rows="{rows}" maxlength="{max}" placeholder=" ">{v}</textarea><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

fn checkbox(name: &str, label: &str, on: bool) -> String {
    format!(
        r#"<label class="ims-check"><input type="checkbox" name="{name}" value="1"{c}> {l}</label>"#,
        c = if on { " checked" } else { "" },
        l = esc(label)
    )
}

fn switch(name: &str, on: bool) -> String {
    format!(
        r#"<label class="switch"><input type="checkbox" name="{name}" value="1"{c}><span class="track"><span class="thumb"></span></span></label>"#,
        c = if on { " checked" } else { "" }
    )
}

/// A person's photo or initials.
fn avatar(name: &str, photo: &str) -> String {
    if !rules::safe_url(photo).is_empty() {
        format!(r#"<img class="ims-av" src="{}" alt="" loading="lazy">"#, esc(photo))
    } else {
        format!(r#"<span class="ims-av" style="--h:{}">{}</span>"#, rules::hue(name), esc(&rules::initials(name)))
    }
}

/// `Grade 6 · A` for a student's section.
fn section_label(
    programs: &[repo::Program],
    sections: &[repo::Section],
    section_id: Option<&str>,
    program_id: Option<&str>,
) -> String {
    let sec = section_id.and_then(|id| sections.iter().find(|s| s.id == id));
    let prog = sec.map(|s| s.program_id.as_str()).or(program_id).and_then(|id| programs.iter().find(|p| p.id == id));
    match (prog, sec) {
        (Some(p), Some(s)) => format!("{} · {}", p.name, s.name),
        (Some(p), None) => p.name.clone(),
        (None, Some(s)) => s.name.clone(),
        _ => String::new(),
    }
}

/// Sections as select options, `Grade 6 · A`, in program order.
fn section_options(programs: &[repo::Program], sections: &[repo::Section]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for p in programs {
        for s in sections.iter().filter(|s| s.program_id == p.id) {
            out.push((s.id.clone(), format!("{} · {}", p.name, s.name)));
        }
    }
    out
}

fn program_options(programs: &[repo::Program]) -> Vec<(String, String)> {
    programs.iter().map(|p| (p.id.clone(), p.name.clone())).collect()
}

fn staff_options(staff: &[repo::Staff]) -> Vec<(String, String)> {
    staff
        .iter()
        .filter(|s| s.status == "active")
        .map(|s| {
            (
                s.id.clone(),
                if s.designation.is_empty() { s.name.clone() } else { format!("{} — {}", s.name, s.designation) },
            )
        })
        .collect()
}

fn session_options(sessions: &[repo::Session]) -> Vec<(String, String)> {
    sessions
        .iter()
        .map(|s| (s.id.clone(), if s.current() { format!("{} (current)", s.name) } else { s.name.clone() }))
        .collect()
}

fn chip(kind: &str, label: &str) -> String {
    format!(r#"<span class="chip {kind}">{}</span>"#, esc(label))
}

fn status_chip(status: &str) -> String {
    let (k, l) = match status {
        "active" | "paid" | "enrolled" | "accepted" | "present" | "published" => ("published", status),
        "new" | "unpaid" | "partial" | "late" | "reviewing" => ("scheduled", status),
        "absent" | "rejected" | "suspended" | "void" => ("error", status),
        _ => ("draft", status),
    };
    let label = [rules::STUDENT_STATUSES, rules::APPLICATION_STATUSES, rules::INVOICE_STATUSES, rules::ATTENDANCE]
        .iter()
        .map(|list| rules::label(list, l))
        .find(|x| !x.is_empty())
        .unwrap_or(l);
    chip(k, label)
}

/// A CSV cell with formulas defused.
fn csv(v: &str) -> String {
    format!("\"{}\"", vuuut_core::forms::csv_safe(v).replace('"', "\"\""))
}

fn csv_response(name: &str, body: String) -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}-{}.csv\"", crate::export_date_stamp()),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        body,
    )
        .into_response()
}

/// A standalone printable page (report card, receipt, ID card): no admin
/// chrome, the institute's letterhead, print styles.
fn printable(s: &Settings, title: &str, body: &str) -> Response {
    let logo = if s.logo.is_empty() { String::new() } else { format!(r#"<img src="{}" alt="">"#, esc(&s.logo)) };
    let html = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex">
<title>{t}</title><style>{css}</style></head><body><div class="sheet">
<header class="lh">{logo}<div><b>{name}</b><span>{tag}</span><small>{addr}</small></div><button class="noprint" onclick="window.print()">Print</button></header>
{body}</div></body></html>"#,
        t = esc(title),
        css = PRINT_CSS,
        name = esc(&s.name),
        tag = esc(&s.tagline),
        addr = esc(&[s.address.as_str(), s.phone.as_str(), s.email.as_str()]
            .iter()
            .filter(|x| !x.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" · ")),
    );
    ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], html).into_response()
}

const PRINT_CSS: &str = r#"*{box-sizing:border-box}body{margin:0;background:#eef0f3;font:14px/1.5 -apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif;color:#15181d}
.sheet{max-width:820px;margin:24px auto;background:#fff;padding:36px 40px;border-radius:14px;box-shadow:0 10px 40px -20px #0004}
.lh{display:flex;gap:16px;align-items:center;border-bottom:3px double #1e3a8a;padding-bottom:16px;margin-bottom:22px}.lh img{width:62px;height:62px;object-fit:contain}
.lh div{flex:1;display:flex;flex-direction:column}.lh b{font-size:21px;color:#1e3a8a;letter-spacing:.01em}.lh span{color:#4b5058}.lh small{color:#6b6f76}
h1{font-size:19px;margin:0 0 4px}h2{font-size:15px;margin:22px 0 8px;color:#1e3a8a}.muted{color:#6b6f76}
table{width:100%;border-collapse:collapse;margin:8px 0}th,td{text-align:left;padding:7px 8px;border-bottom:1px solid #e3e6ea}th{font-size:12px;color:#4b5058;background:#f5f6f8}
td.n,th.n{text-align:right;font-variant-numeric:tabular-nums}.kv{display:grid;grid-template-columns:repeat(2,1fr);gap:4px 24px;margin:10px 0}.kv div{display:flex;justify-content:space-between;border-bottom:1px dotted #d6d9de;padding:4px 0}
.kv span{color:#6b6f76}.sum{display:flex;gap:10px;flex-wrap:wrap;margin:12px 0}.sum div{flex:1;min-width:120px;border:1px solid #e3e6ea;border-radius:10px;padding:10px 12px}.sum b{display:block;font-size:18px}
.pass{color:#0a7a3d;font-weight:700}.fail{color:#b42318;font-weight:700}.sig{display:flex;justify-content:space-between;margin-top:56px;color:#4b5058}.sig span{border-top:1px solid #9aa0a6;padding-top:6px;min-width:180px;text-align:center}
.idcards{display:flex;flex-wrap:wrap;gap:14px}.idc{width:330px;border:1px solid #cfd4da;border-radius:14px;overflow:hidden;break-inside:avoid}.idc header{background:#1e3a8a;color:#fff;padding:8px 12px;font-weight:700;font-size:13px}
.idc .b{display:flex;gap:12px;padding:12px}.idc img,.idc .ph{width:72px;height:86px;border-radius:8px;object-fit:cover;background:#e8ecf3;display:grid;place-items:center;font-weight:700;color:#1e3a8a}
.idc dl{margin:0;font-size:12px;display:grid;grid-template-columns:auto 1fr;gap:2px 8px}.idc dt{color:#6b6f76}.idc dd{margin:0;font-weight:600}
button{font:inherit;background:#1e3a8a;color:#fff;border:0;border-radius:999px;padding:8px 18px;cursor:pointer}
@media print{body{background:#fff}.sheet{margin:0;box-shadow:none;border-radius:0;padding:0}.noprint{display:none}}"#;

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------

pub(crate) async fn ims_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let t = s.terms();
    let today = today();
    let counts = repo::headline_counts(&state.db).await;
    let n = |k: &str| counts.get(k).copied().unwrap_or(0);
    let apps = repo::application_counts(&state.db).await;
    let new_apps = apps.get("new").copied().unwrap_or(0);
    let fees = repo::fee_totals(&state.db, &today).await;
    let day = rules::attendance(&repo::day_totals(&state.db, &today).await);
    let sections = repo::sections(&state.db).await;
    let taken = repo::registers_taken(&state.db, &today).await;

    if n("programs") == 0 && n("students") == 0 && n("staff") == 0 {
        let sample = if actor.role.is_admin() {
            format!(
                r#"<form method="post" action="/vuuut/ims/sample/" class="ims-sample">{} <button class="btn tonal" name="kind" value="school" type="submit">{box_} Sample school</button>
<button class="btn tonal" name="kind" value="college" type="submit">{box_} Sample college</button><button class="btn tonal" name="kind" value="university" type="submit">{box_} Sample university</button></form>"#,
                "",
                box_ = svg("box"),
            )
        } else {
            String::new()
        };
        let body = format!(
            r#"{head}{banner}<div class="card padded lm-empty rise" style="--i:2"><span class="ic tint-blue">{ic}</span><h3>Set up your institute</h3>
<p class="muted">Tell us whether you run a school, a college or a university, then add your {programs}, {sections} and {subjects} — or start from a complete sample institute you can edit or delete: departments, staff, students with guardians, a timetable, attendance, exams with marks, fees and notices.</p>
<div class="lm-empty-actions"><a class="btn" href="/vuuut/ims/settings/">{set} Institute settings</a><a class="btn tonal" href="/vuuut/ims/academics/">{sch} Academics</a></div>{sample}</div>"#,
            head = head(&state, &actor, "overview", None, "").await,
            banner = flash_banner(&q),
            ic = svg("school"),
            programs = t.programs.to_lowercase(),
            sections = t.sections.to_lowercase(),
            subjects = t.subjects.to_lowercase(),
            set = svg("settings"),
            sch = svg("school"),
        );
        return screen(&actor, "Institute Management System", body);
    }

    let live = if s.enabled {
        format!(
            r#"<div class="card padded dr-live rise" style="--i:2"><span class="ic tint-green">{ic}</span><div><b>{name} is on the site</b>
<p class="muted">At <a href="{href}" target="_blank" rel="noopener">{path}</a> · admissions {adm} · results {res} · portal {portal}</p></div></div>"#,
            ic = svg("globe"),
            name = esc(&s.name),
            href = vuuut_core::url::base(&s.paths.public_path("/institute/")),
            path = esc(&s.paths.public_path("/institute/")),
            adm = if s.admissions { "open" } else { "closed" },
            res = if s.results { "on" } else { "off" },
            portal = if s.portal { "on" } else { "off" },
        )
    } else {
        format!(
            r#"<div class="card padded dr-live dr-off rise" style="--i:2"><span class="ic tint-amber">{ic}</span><div><b>The institute's pages are not public yet.</b>
<p class="muted">Switch them on in Settings to publish {programs}, departments, {staff}, notices, admissions and the student portal at {path}.</p></div>{btn}</div>"#,
            ic = svg("hide"),
            programs = t.programs.to_lowercase(),
            staff = t.staff_plural.to_lowercase(),
            path = esc(&s.paths.public_path("/institute/")),
            btn = if actor.role.is_admin() {
                format!(r#"<a class="btn" href="/vuuut/ims/settings/">{} Settings</a>"#, svg("settings"))
            } else {
                String::new()
            },
        )
    };

    // Fourteen days of attendance, one bar a day.
    let by_day: HashMap<String, (i64, i64)> =
        repo::attendance_by_day(&state.db, &days_ago(13)).await.into_iter().map(|(d, a, c)| (d, (a, c))).collect();
    let bars: String = (0..14)
        .rev()
        .map(|i| {
            let d = days_ago(i);
            let (a, c) = by_day.get(&d).copied().unwrap_or((0, 0));
            let pct = if c == 0 { 0 } else { a * 100 / c };
            format!(
                r#"<span title="{d}: {pct}% of {c}" style="--h:{h}%"{cls}></span>"#,
                h = pct.max(if c > 0 { 6 } else { 2 }),
                cls = if c == 0 { r#" class="ims-nodata""# } else { "" }
            )
        })
        .collect();
    let chart = format!(
        r#"<div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{rate}</b><span class="muted">attendance today · {taken} of {total} registers taken</span></div>
<div class="lm-chart ims-chart" role="img" aria-label="Attendance per day, last two weeks">{bars}</div></div>"#,
        rate = if day.present + day.late + day.absent == 0 { "—".to_string() } else { format!("{}%", day.rate) },
        taken = taken.len(),
        total = sections.len(),
    );

    let (latest, _) = repo::browse_applications(&state.db, Some("new"), None, "", 5, 0).await;
    let programs = repo::programs(&state.db).await;
    let latest_list = if latest.is_empty() {
        r#"<div class="card padded"><p class="muted" style="margin:0">No new applications. Applications sent from the admissions page arrive here.</p></div>"#.to_string()
    } else {
        format!(
            r#"<div class="card rows">{}</div>"#,
            latest.iter().map(|a| admissions::application_row(a, &programs)).collect::<String>()
        )
    };
    // the latest from Tools → Notice board, every board
    let mut notices = vuuut_db::repos::notices::all(&state.db).await;
    notices.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.published_at.cmp(&a.published_at)));
    notices.truncate(4);
    let notice_list = if notices.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">Notice board</div><div class="card rows">{}</div>"#,
            notices
                .iter()
                .map(|nt| format!(
                    r#"<a class="row" href="/vuuut/notices/{id}/"><span class="ic tint-{tint}">{ic}</span><div class="body"><span class="title">{t}</span><span class="detail">{when}{st}</span></div>{pin}</a>"#,
                    id = esc(&nt.id),
                    tint = if nt.pinned != 0 { "amber" } else { "blue" },
                    ic = svg("campaign"),
                    t = esc(&nt.title),
                    when = date(nt.published_at.get(..10).unwrap_or("")),
                    st = if nt.status == "published" { "" } else { " · Draft" },
                    pin = if nt.pinned != 0 { chip("tonal", "Pinned") } else { String::new() },
                ))
                .collect::<String>()
        )
    };
    let upcoming = repo::calendar(&state.db, &today, 5).await;
    let upcoming_list = if upcoming.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">Coming up</div><div class="card rows">{}</div>"#,
            upcoming
                .iter()
                .map(|e| format!(
                    r#"<div class="row"><span class="ims-date"><b>{d}</b>{m}</span><div class="body"><span class="title">{t}</span><span class="detail">{k} · {w}</span></div></div>"#,
                    d = esc(e.starts_on.get(8..10).unwrap_or("")),
                    m = esc(&chrono::NaiveDate::parse_from_str(&e.starts_on, "%Y-%m-%d").map(|d| d.format("%b").to_string()).unwrap_or_default()),
                    t = esc(&e.title),
                    k = esc(rules::label(rules::CALENDAR_KINDS, &e.kind)),
                    w = esc(&rules::date_range(&e.starts_on, &e.ends_on)),
                ))
                .collect::<String>()
        )
    };
    let pending: Vec<&repo::Section> = sections.iter().filter(|x| !taken.contains(&x.id)).take(6).collect();
    let registers = if pending.is_empty() || sections.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">Registers not taken today</div><div class="card padded ims-chips">{}</div>"#,
            pending
                .iter()
                .map(|x| format!(
                    r#"<a class="chip tonal" href="/vuuut/ims/attendance/?section={}">{}</a>"#,
                    esc(&x.id),
                    esc(&section_label(&programs, &sections, Some(&x.id), None))
                ))
                .collect::<String>()
        )
    };

    let body = format!(
        r#"{head}{banner}{live}
<div class="dr-tiles rise" style="--i:3">{a}{b}{c}{d}{e}</div>
<div class="lm-overview rise" style="--i:4"><div><div class="section">Attendance</div>{chart}{registers}
<div class="section">New applications</div>{latest_list}</div>
<div>{notice_list}{upcoming_list}
<div class="section">Shortcuts</div><div class="card rows">
<a class="row" href="/vuuut/ims/attendance/"><span class="ic tint-green">{ic_att}</span><div class="body"><span class="title">Take today's register</span><span class="detail">Mark a {section} present, absent or late in one go</span></div></a>
<a class="row" href="/vuuut/ims/exams/"><span class="ic tint-purple">{ic_ex}</span><div class="body"><span class="title">Enter marks</span><span class="detail">Exam by exam, {subject} by {subject}</span></div></a>
<a class="row" href="/vuuut/ims/fees/invoices/new/"><span class="ic tint-amber">{ic_fee}</span><div class="body"><span class="title">Raise fee invoices</span><span class="detail">For one student or a whole {program}</span></div></a>
<a class="row" href="/vuuut/ims/students/new/"><span class="ic tint-blue">{ic_st}</span><div class="body"><span class="title">Admit a {student}</span><span class="detail">Or enrol one from an application</span></div></a>
</div></div></div>"#,
        head = head(
            &state,
            &actor,
            "overview",
            None,
            &format!(
                r#"<a class="btn tonal" href="/vuuut/ims/students/new/">{} New {}</a>"#,
                svg("add"),
                esc(&t.student.to_lowercase())
            )
        )
        .await,
        banner = flash_banner(&q),
        a = tile(
            t.students,
            &n("students").to_string(),
            &format!("{} graduated", n("graduates")),
            Some("/vuuut/ims/students/"),
            "group",
            "blue"
        ),
        b = tile(
            t.staff_plural,
            &n("staff").to_string(),
            &format!("{} teaching", n("teaching")),
            Some("/vuuut/ims/staff/"),
            "person",
            "teal"
        ),
        c = tile(
            "New applications",
            &new_apps.to_string(),
            &format!("{} accepted, not enrolled", apps.get("accepted").copied().unwrap_or(0)),
            Some("/vuuut/ims/admissions/?status=new"),
            "inbox",
            if new_apps > 0 { "amber" } else { "slate" }
        ),
        d = tile(
            "Fees outstanding",
            &money(&s, fees.outstanding),
            &format!("{} overdue · {} collected", money(&s, fees.overdue), money(&s, fees.collected)),
            Some("/vuuut/ims/fees/invoices/?overdue=1"),
            "receipt",
            if fees.overdue > 0 { "red" } else { "green" }
        ),
        e = tile(
            t.programs,
            &n("programs").to_string(),
            &format!(
                "{} {} · {} {}",
                n("sections"),
                t.sections.to_lowercase(),
                n("subjects"),
                t.subjects.to_lowercase()
            ),
            Some("/vuuut/ims/academics/"),
            "school",
            "purple"
        ),
        ic_att = svg("checkin"),
        ic_ex = svg("list"),
        ic_fee = svg("receipt"),
        ic_st = svg("add"),
        section = t.section.to_lowercase(),
        subject = t.subject.to_lowercase(),
        program = t.program.to_lowercase(),
        student = t.student.to_lowercase(),
    );
    screen(&actor, "Institute Management System", body)
}
