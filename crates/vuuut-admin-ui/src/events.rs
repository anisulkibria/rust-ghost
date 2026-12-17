//! Tools → Event Management: the admin screens.
//!
//! The rules are [`vuuut_core::events`], the queries
//! [`vuuut_db::repos::events`], the shared flow (signing up, payment, the
//! waitlist, email) [`vuuut_api::events`], and the public pages at
//! `/events/` are `vuuut_front::events`. Here:
//!
//! * **Overview** (`/vuuut/events/`) — what's next with how full it is,
//!   recent sign-ups, what waits for approval, sign-ups over thirty days.
//! * **Calendar** — a month grid of every session, drafts included.
//! * **Events** — the list (upcoming, past, drafts, cancelled), the event
//!   editor (`events/editor.rs`): when and how it repeats, where, how people
//!   sign up and the ticket types, questions, status and visibility.
//! * **Attendees** of one event or session, check-in at the door, adding
//!   someone by hand, emailing everyone going, CSV (`events/attendees.rs`);
//!   **Registrations** across all events, and one registration.
//! * **Calendars** and **Venues** (`events/setup.rs`).
//! * **Settings** — Administrator only (`events/setup.rs`).
//!
//! Editor and above for the rest. Attendees' names and emails are personal
//! data, shown to staff only. Every write is origin-checked; ids are checked
//! before use; list filters are reduced to known values; the CSV export
//! defuses formulas.

use super::*;
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use vuuut_core::events::{self as rules, Settings};
use vuuut_db::repos::events as repo;

mod attendees;
mod editor;
mod sample;
mod setup;
pub(crate) use attendees::*;
pub(crate) use editor::*;
pub(crate) use sample::events_sample_load;
pub use sample::{load_sample, seed_city_events, seed_ngo_events, seed_sample_events, seed_school_events, seed_university_events};
pub(crate) use setup::*;

const BASE: &str = "/vuuut/events/";
const ALL: &str = "/vuuut/events/all/";
const REGS: &str = "/vuuut/events/registrations/";

async fn guard(state: &AppState, headers: &HeaderMap, role: Role, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, role).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let joiner = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{path}{joiner}{encoded}")).into_response()
}

pub(crate) fn events_settings(state: &AppState) -> Settings {
    vuuut_api::events::settings(state)
}

fn zone(state: &AppState) -> chrono_tz::Tz {
    vuuut_api::events::tz(state, &events_settings(state))
}

fn public_href(s: &Settings, path: &str) -> String {
    vuuut_core::url::base(&s.paths.public_path(path))
}

fn tabs(active: &str, admin: bool, pending: i64) -> String {
    let tab = |key: &str, label: &str, href: &str, badge: i64| {
        format!(
            r#"<a class="seg{on}" href="{href}">{label}{b}<span style="width:8px"></span></a>"#,
            on = if key == active { " on" } else { "" },
            label = esc(label),
            b = if badge > 0 { format!(r#" <span class="lm-badge">{badge}</span>"#) } else { String::new() },
        )
    };
    let mut out = String::from(r#"<div class="seg-bar rise" style="--i:1">"#);
    out.push_str(&tab("overview", "Overview", BASE, 0));
    out.push_str(&tab("calendar", "Calendar", "/vuuut/events/calendar/", 0));
    out.push_str(&tab("events", "Events", ALL, 0));
    out.push_str(&tab("registrations", "Registrations", REGS, pending));
    out.push_str(&tab("calendars", "Calendars", "/vuuut/events/calendars/", 0));
    out.push_str(&tab("venues", "Venues", "/vuuut/events/venues/", 0));
    if admin {
        out.push_str(&tab("settings", "Settings", "/vuuut/events/settings/", 0));
    }
    out.push_str("</div>");
    out
}

async fn tabs_for(state: &AppState, active: &str, actor: &Actor) -> String {
    let pending = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM event_registrations WHERE status = 'pending'").fetch_one(&state.db).await.unwrap_or(0);
    tabs(active, actor.role.is_admin(), pending)
}

fn tile(label: &str, value: &str, detail: &str, href: Option<&str>, icon: &str, tint: &str) -> String {
    let body = format!(
        r#"<span class="ic tint-{tint}">{ic}</span><span class="dr-tile-value">{value}</span><span class="dr-tile-label">{label}</span><span class="dr-tile-detail">{detail}</span>"#,
        ic = svg(icon), value = esc(value), label = esc(label), detail = esc(detail),
    );
    match href {
        Some(h) => format!(r#"<a class="card padded dr-tile" href="{h}">{body}</a>"#),
        None => format!(r#"<div class="card padded dr-tile">{body}</div>"#),
    }
}

pub(crate) fn status_chip(status: &str) -> (&'static str, &'static str) {
    match rules::Status::from_key(status) {
        rules::Status::Published => ("published", "Published"),
        rules::Status::Draft => ("draft", "Draft"),
        rules::Status::Postponed => ("scheduled", "Postponed"),
        rules::Status::Cancelled => ("error", "Cancelled"),
    }
}

pub(crate) fn reg_chip(status: &str) -> (&'static str, &'static str) {
    match rules::RegStatus::from_key(status) {
        rules::RegStatus::Confirmed => ("published", "Going"),
        rules::RegStatus::Pending => ("scheduled", "Needs approval"),
        rules::RegStatus::AwaitingPayment => ("tonal", "Awaiting payment"),
        rules::RegStatus::Waitlisted => ("tonal", "Waitlist"),
        rules::RegStatus::Cancelled => ("error", "Cancelled"),
    }
}

/// Everything a screen needs to name events, calendars and venues.
struct Names {
    events: Vec<repo::Event>,
    cals: Vec<repo::Calendar>,
    venues: Vec<repo::Venue>,
}

impl Names {
    async fn load(state: &AppState) -> Names {
        Names { events: repo::events(&state.db, false).await, cals: repo::calendars(&state.db).await, venues: repo::venues(&state.db).await }
    }
    fn event(&self, id: &str) -> Option<&repo::Event> {
        self.events.iter().find(|e| e.id == id)
    }
    fn cal(&self, e: &repo::Event) -> Option<&repo::Calendar> {
        e.calendar_id.as_deref().and_then(|id| self.cals.iter().find(|c| c.id == id))
    }
    fn venue(&self, e: &repo::Event) -> Option<&repo::Venue> {
        e.venue_id.as_deref().and_then(|id| self.venues.iter().find(|v| v.id == id))
    }
    fn tint(&self, e: &repo::Event) -> String {
        self.cal(e).map(|c| c.tint.clone()).unwrap_or_else(|| "blue".into())
    }
    fn place(&self, e: &repo::Event) -> String {
        match (e.mode.as_str(), self.venue(e)) {
            ("online", _) => "Online".into(),
            (_, Some(v)) => v.name.clone(),
            _ if !e.location.is_empty() => e.location.clone(),
            _ => String::new(),
        }
    }
}

/// "12 / 40" with a bar, or "12 going" when there is no limit.
fn fill_bar(taken: i64, capacity: i64) -> String {
    if capacity <= 0 {
        return format!(r#"<span class="ev-fill"><b>{taken}</b> going</span>"#);
    }
    let pct = (taken * 100 / capacity.max(1)).clamp(0, 100);
    format!(
        r#"<span class="ev-fill{full}" title="{taken} of {capacity} places taken"><span class="ev-fill-bar"><i style="width:{pct}%"></i></span><b>{taken}</b>/{capacity}</span>"#,
        full = if taken >= capacity { " is-full" } else { "" },
    )
}

/// One session in a list: the date tile, the title and its chips, where and
/// how full, and the attendee link.
fn session_row(n: &Names, e: &repo::Event, o: &rules::Occurrence, taken: i64, site_tz: chrono_tz::Tz) -> String {
    let tz = e.tz(site_tz);
    let local = o.start.with_timezone(&tz);
    let (chip, label) = status_chip(&e.status);
    let at = if e.is_series() { format!("?at={}", o.start.timestamp()) } else { String::new() };
    format!(
        r#"<div class="row dr-listing ev-row"><span class="ev-when tint-{tint}"><b>{day}</b><small>{mon}</small></span>
<div class="body"><span class="title"><a href="{BASE}{id}/">{title}</a>{status}{series}{vis}</span>
<span class="detail">{time}{place}</span></div>
<div class="trailing dr-actions">{fill}<a class="btn text small" href="{BASE}{id}/attendees/{at}">{ic} Attendees</a></div></div>"#,
        tint = esc(&n.tint(e)),
        day = local.format("%-d"),
        mon = local.format("%b"),
        id = esc(&e.id),
        title = esc(&e.title),
        status = if e.status == "published" { String::new() } else { format!(r#" <span class="chip {chip}">{label}</span>"#) },
        series = if e.is_series() { r#" <span class="chip tonal">Series</span>"# } else { "" },
        vis = match e.visibility.as_str() { "members" => r#" <span class="chip tonal">Members</span>"#, "unlisted" => r#" <span class="chip tonal">Unlisted</span>"#, _ => "" },
        time = esc(&format!("{} · {}", local.format("%a"), if e.all_day != 0 { "All day".to_string() } else { format!("{} – {}", rules::time_label(o.start, tz), rules::time_label(o.end, tz)) })),
        place = { let p = n.place(e); if p.is_empty() { String::new() } else { format!(" · {}", esc(&p)) } },
        fill = if matches!(e.registration.as_str(), "rsvp" | "tickets") { fill_bar(taken, e.capacity) } else { String::new() },
        ic = svg("group"),
    )
}

fn reg_row(r: &repo::Registration, n: &Names, site_tz: chrono_tz::Tz, s: &Settings) -> String {
    let (chip, label) = reg_chip(&r.status);
    let e = n.event(&r.event_id);
    let tz = e.map(|e| e.tz(site_tz)).unwrap_or(site_tz);
    format!(
        r#"<div class="row dr-listing"><span class="ev-avatar">{ini}</span><div class="body"><span class="title"><a href="{REGS}{id}/">{name}</a> <span class="chip {chip}">{label}</span>{paid}{inn}</span>
<span class="detail">{event} · {when} · {what} · {rf}</span></div><div class="trailing"><a class="icon-btn" href="{REGS}{id}/" title="Open">{open}</a></div></div>"#,
        ini = esc(&initials(&r.name)),
        id = esc(&r.id),
        name = esc(&r.name),
        paid = match r.payment_status.as_str() { "paid" => r#" <span class="chip published">Paid</span>"#.to_string(), "unpaid" if r.price_cents > 0 => format!(r#" <span class="chip tonal">{} due</span>"#, esc(&rules::format_price(r.price_cents, &s.currency))), _ => String::new() },
        inn = if r.checked_in > 0 { r#" <span class="chip published">Checked in</span>"# } else { "" },
        event = esc(e.map(|e| e.title.as_str()).unwrap_or("Deleted event")),
        when = esc(&r.at().with_timezone(&tz).format("%a %-d %b, %H:%M").to_string()),
        what = esc(&r.what()),
        rf = esc(&r.r#ref),
        open = svg("edit"),
    )
}

pub(crate) fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase()
}

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------

pub(crate) async fn events_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = events_settings(&state);
    let tz = zone(&state);
    let n = Names::load(&state).await;
    let now = Utc::now();
    let live_events: Vec<repo::Event> = n.events.iter().filter(|e| e.status == "published").cloned().collect();
    let next30 = vuuut_api::events::sessions(&live_events, tz, now, now + Duration::days(30));
    let upcoming = vuuut_api::events::sessions(&live_events, tz, now, now + Duration::days(366));
    let taken = repo::taken_all(&state.db).await;
    let t = |e: &repo::Event, o: &rules::Occurrence| taken.get(&(e.id.clone(), repo::db_time(o.start))).copied().unwrap_or(0);
    let st = repo::stats(&state.db).await;
    let (recent, _) = repo::browse(&state.db, &repo::Query { limit: 8, ..Default::default() }).await;
    let (pending, _) = repo::browse(&state.db, &repo::Query { status: Some("pending"), limit: 20, ..Default::default() }).await;

    let live = if s.enabled {
        format!(
            r#"<div class="card padded dr-live rise" style="--i:2"><span class="ic tint-green">{ic}</span><div><b>Your events page is live</b>
<p class="muted">At <a href="{href}" target="_blank" rel="noopener">{site}{path}</a> · subscribe feed <a href="{feed}" target="_blank" rel="noopener">{path}feed.ics</a> · times in {tz}.</p></div></div>"#,
            ic = svg("globe"),
            href = public_href(&s, "/events/"),
            feed = public_href(&s, "/events/feed.ics"),
            site = esc(state.site_url().trim_end_matches('/')),
            path = esc(&s.paths.public_path("/events/")),
            tz = esc(tz.name()),
        )
    } else {
        format!(
            r#"<div class="card padded dr-live dr-off rise" style="--i:2"><span class="ic tint-amber">{ic}</span><div><b>Your events page is not public yet.</b>
<p class="muted">Add your events, then switch the events page on in Settings.</p></div>{btn}</div>"#,
            ic = svg("hide"),
            btn = if actor.role.is_admin() { format!(r#"<a class="btn" href="/vuuut/events/settings/">{} Settings</a>"#, svg("settings")) } else { String::new() },
        )
    };
    let empty_state = if n.events.is_empty() {
        format!(
            r#"<div class="card padded lm-empty rise" style="--i:3"><span class="ic tint-red">{ic}</span><h3>Plan your first event</h3>
<p class="muted">Workshops, meetups, webinars, classes or a festival — one-off or repeating, free RSVP or paid tickets. Or start from a sample programme you can edit.</p>
<div class="lm-empty-actions"><a class="btn" href="/vuuut/events/new/">{add} New event</a>{sample}</div></div>"#,
            ic = svg("event"),
            add = svg("add"),
            sample = if actor.role.is_admin() { format!(r#"<form method="post" action="/vuuut/events/sample/"><button class="btn tonal" type="submit">{} Load sample events</button></form>"#, svg("box")) } else { String::new() },
        )
    } else {
        String::new()
    };
    let next_list = if upcoming.is_empty() {
        r#"<div class="card padded"><p class="muted" style="margin:0">Nothing scheduled. Published events with dates still to come show here.</p></div>"#.to_string()
    } else {
        format!(r#"<div class="card rows">{}</div>"#, upcoming.iter().take(8).map(|(e, o)| session_row(&n, e, o, t(e, o), tz)).collect::<String>())
    };
    let since = repo::db_time(now - Duration::days(30));
    let per: HashMap<String, i64> = repo::per_day(&state.db, &since).await.into_iter().collect();
    let days: Vec<(String, i64)> = (0..30).rev().map(|i| { let d = (now - Duration::days(i)).format("%Y-%m-%d").to_string(); let v = per.get(&d).copied().unwrap_or(0); (d, v) }).collect();
    let peak = days.iter().map(|(_, v)| *v).max().unwrap_or(0).max(1);
    let made: i64 = days.iter().map(|(_, v)| v).sum();
    let chart = format!(
        r#"<div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{made}</b><span class="muted">sign-ups in the last 30 days</span></div><div class="lm-chart">{}</div></div>"#,
        days.iter().map(|(d, v)| format!(r#"<span title="{d}: {v}" style="--h:{}%"></span>"#, (v * 100 / peak).max(if *v > 0 { 6 } else { 2 }))).collect::<String>()
    );
    let reg_list = |rows: &[repo::Registration], none: &str| if rows.is_empty() { format!(r#"<div class="card padded"><p class="muted" style="margin:0">{none}</p></div>"#) } else { format!(r#"<div class="card rows">{}</div>"#, rows.iter().map(|r| reg_row(r, &n, tz, &s)).collect::<String>()) };
    let drafts = n.events.iter().filter(|e| e.status == "draft").count();
    page_for_role(
        actor.role,
        "Event Management",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}{live}{empty_state}
<div class="dr-tiles rise" style="--i:3">{a}{b}{c}{d}{e}</div>
<div class="lm-overview rise" style="--i:4"><div><div class="section">Coming up</div>{next_list}</div>
<div><div class="section">Needs approval</div>{pending}<div class="section">Latest sign-ups</div>{recent}<div class="section">Sign-ups</div>{chart}</div></div>"#,
            head = crate::tools::tool_head("events", None, &format!(
                r#"<a class="btn text" href="{BASE}export.csv">{dl} Export CSV</a><a class="btn" href="{BASE}new/">{add} New event</a>"#,
                dl = svg("import"),
                add = svg("add"),
            )),
            tabs = tabs_for(&state, "overview", &actor).await,
            banner = flash_banner(&q),
            a = tile("Next 30 days", &next30.len().to_string(), &format!("Sessions scheduled · {} draft{}", drafts, if drafts == 1 { "" } else { "s" }), Some("/vuuut/events/calendar/"), "event", "red"),
            b = tile("Sign-ups", &st.registrations_30d.to_string(), &format!("{} places in 30 days", st.places_30d), Some(REGS), "ticket", "blue"),
            c = tile("To approve", &st.pending.to_string(), "Sign-ups waiting for you", Some(&format!("{REGS}?status=pending")), "check", if st.pending > 0 { "amber" } else { "slate" }),
            d = tile("Ticket sales", &rules::format_price(st.revenue_30d, &s.currency).replace("Free", "0"), "Paid online in 30 days", None, "chart", "green"),
            e = tile("Waitlist", &st.waitlisted.to_string(), &format!("{} attendees in all", st.attendees), Some(&format!("{REGS}?status=waitlisted")), "group", "purple"),
            pending = reg_list(&pending, "Nothing waiting."),
            recent = reg_list(&recent, "No sign-ups yet."),
        ),
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// Calendar
// ---------------------------------------------------------------------------

pub(crate) async fn calendar_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = events_settings(&state);
    let tz = zone(&state);
    let today = Utc::now().with_timezone(&tz).date_naive();
    let month = q.get("month").and_then(|m| NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d").ok()).filter(|d| (d.year() - today.year()).abs() <= 10).unwrap_or_else(|| today.with_day(1).unwrap_or(today));
    let n = Names::load(&state).await;
    let cal_filter = q.get("calendar").filter(|c| n.cals.iter().any(|x| &x.id == *c)).cloned();
    let days = vuuut_core::calendars::month_grid(month.year(), month.month(), s.week_start);
    let from = rules::local_to_utc(tz, days.first().copied().unwrap_or(month).and_hms_opt(0, 0, 0).unwrap_or_default());
    let to = rules::local_to_utc(tz, (days.last().copied().unwrap_or(month) + Duration::days(1)).and_hms_opt(0, 0, 0).unwrap_or_default());
    let shown: Vec<repo::Event> = n.events.iter().filter(|e| cal_filter.as_ref().is_none_or(|c| e.calendar_id.as_deref() == Some(c.as_str()))).cloned().collect();
    let sessions = vuuut_api::events::sessions(&shown, tz, from, to);
    let taken = repo::taken_all(&state.db).await;
    let heads: String = (0..7).map(|i| { let wd = if s.week_start == 0 { (i + 6) % 7 } else { i }; format!("<span>{}</span>", rules::WEEKDAYS[wd]) }).collect();
    let cells: String = days
        .iter()
        .map(|d| {
            let items: Vec<&(&repo::Event, rules::Occurrence)> = sessions.iter().filter(|(e, o)| o.start.with_timezone(&e.tz(tz)).date_naive() == *d).collect();
            let chips: String = items.iter().map(|(e, o)| {
                let n_taken = taken.get(&(e.id.clone(), repo::db_time(o.start))).copied().unwrap_or(0);
                format!(
                    r#"<a class="ev-chip tint-{tint} st-{st}" href="{BASE}{id}/attendees/{at}" title="{title} — {n_taken} going"><i></i><b>{time}</b> {title}</a>"#,
                    tint = esc(&n.tint(e)),
                    st = esc(&e.status),
                    id = esc(&e.id),
                    at = if e.is_series() { format!("?at={}", o.start.timestamp()) } else { String::new() },
                    title = esc(&e.title),
                    time = esc(&if e.all_day != 0 { "All day".to_string() } else { rules::time_label(o.start, e.tz(tz)) }),
                )
            }).collect();
            format!(
                r#"<div class="ev-cell{out}{td}"><a class="ev-dom" href="{BASE}new/?date={iso}" title="New event on this day">{dom}</a>{chips}</div>"#,
                out = if d.month() != month.month() { " is-out" } else { "" },
                td = if *d == today { " is-today" } else { "" },
                iso = d.format("%Y-%m-%d"),
                dom = d.day(),
            )
        })
        .collect();
    let nav = |m: NaiveDate| {
        let mut u = format!("/vuuut/events/calendar/?month={}", m.format("%Y-%m"));
        if let Some(c) = &cal_filter {
            u.push_str(&format!("&amp;calendar={}", esc(c)));
        }
        u
    };
    let prev = month.checked_sub_months(chrono::Months::new(1)).unwrap_or(month);
    let next = month.checked_add_months(chrono::Months::new(1)).unwrap_or(month);
    let legend: String = std::iter::once(format!(r#"<a class="chip{}" href="/vuuut/events/calendar/?month={}">All calendars</a>"#, if cal_filter.is_none() { " on" } else { "" }, month.format("%Y-%m")))
        .chain(n.cals.iter().map(|c| format!(
            r#"<a class="chip ev-legend tint-{t}{on}" href="/vuuut/events/calendar/?month={m}&amp;calendar={id}"><i></i>{name}{priv_}</a>"#,
            t = esc(&c.tint),
            on = if cal_filter.as_deref() == Some(c.id.as_str()) { " on" } else { "" },
            m = month.format("%Y-%m"),
            id = esc(&c.id),
            name = esc(&c.name),
            priv_ = if c.public == 0 { " · staff only" } else { "" },
        )))
        .collect();
    page_for_role(
        actor.role,
        "Events calendar",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="ev-cal-head rise" style="--i:2"><a class="icon-btn" href="{p}" title="Previous month" style="transform:rotate(180deg)">{chev}</a><h2>{label}</h2><a class="icon-btn" href="{nx}" title="Next month">{chev}</a>
<a class="btn text small" href="{t}">Today</a><div class="ev-legend-row">{legend}</div></div>
<div class="card ev-month rise" style="--i:3"><div class="ev-grid-head">{heads}</div><div class="ev-grid">{cells}</div></div>
<p class="muted ev-hint">Drafts are dashed, cancelled sessions struck through. Click a day number to start an event on that date; click a session to see who's coming.</p>"#,
            head = crate::tools::tool_head_back("events", BASE, None, &format!(r#"<a class="btn" href="{BASE}new/">{} New event</a>"#, svg("add"))),
            tabs = tabs_for(&state, "calendar", &actor).await,
            banner = flash_banner(&q),
            p = nav(prev),
            nx = nav(next),
            t = nav(today.with_day(1).unwrap_or(today)),
            chev = svg("chevron"),
            label = month.format("%B %Y"),
        ),
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// Events
// ---------------------------------------------------------------------------

/// The list's filter, reduced to the values it offers.
fn list_filter(q: &HashMap<String, String>) -> &'static str {
    match q.get("show").map(String::as_str) {
        Some("past") => "past",
        Some("drafts") => "drafts",
        Some("cancelled") => "cancelled",
        Some("all") => "all",
        _ => "upcoming",
    }
}

pub(crate) async fn all_events_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let tz = zone(&state);
    let n = Names::load(&state).await;
    let now = Utc::now();
    let show = list_filter(&q);
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80).to_lowercase();
    let taken = repo::taken_all(&state.db).await;
    let mut rows: Vec<(&repo::Event, Option<rules::Occurrence>)> = n
        .events
        .iter()
        .filter(|e| search.is_empty() || e.title.to_lowercase().contains(&search) || e.summary.to_lowercase().contains(&search))
        .map(|e| (e, e.next_session(tz, now)))
        .filter(|(e, next)| match show {
            "upcoming" => next.is_some() && matches!(e.status.as_str(), "published" | "postponed"),
            "past" => next.is_none() && e.status != "draft",
            "drafts" => e.status == "draft",
            "cancelled" => e.status == "cancelled",
            _ => true,
        })
        .collect();
    match show {
        "past" => rows.sort_by(|a, b| b.0.end().cmp(&a.0.end())),
        _ => rows.sort_by_key(|(e, next)| next.map(|o| o.start).unwrap_or_else(|| e.start())),
    }
    let count = |f: &str| n.events.iter().filter(|e| match f {
        "upcoming" => e.next_session(tz, now).is_some() && matches!(e.status.as_str(), "published" | "postponed"),
        "drafts" => e.status == "draft",
        "cancelled" => e.status == "cancelled",
        _ => true,
    }).count();
    let seg = |key: &str, label: &str, c: Option<usize>| format!(
        r#"<a class="seg{on}" href="{ALL}?show={key}">{label}{c}</a>"#,
        on = if key == show { " on" } else { "" },
        c = c.map(|c| format!(" <span class=\"muted\">{c}</span>")).unwrap_or_default(),
    );
    let list: String = rows
        .iter()
        .map(|(e, next)| {
            let o = next.or_else(|| e.session_at(tz, e.start())).unwrap_or(rules::Occurrence { start: e.start(), end: e.end(), index: 0 });
            let t = taken.get(&(e.id.clone(), repo::db_time(o.start))).copied().unwrap_or(0);
            let thumb = if e.image.is_empty() { String::new() } else { format!(r#"<img class="dr-thumb ev-thumb" src="{}" alt="" loading="lazy">"#, esc(&e.image)) };
            session_row(&n, e, &o, t, tz).replacen(r#"<div class="body">"#, &format!(r#"{thumb}<div class="body">"#), 1)
        })
        .collect();
    page_for_role(
        actor.role,
        "Events",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="ev-toolbar rise" style="--i:2"><div class="seg-bar">{a}{b}{c}{d}{e}</div>
<form class="ev-search" method="get" action="{ALL}"><input type="hidden" name="show" value="{show}"><label class="field" style="margin:0"><input name="q" value="{qv}" placeholder=" " maxlength="80"><span>Search events</span></label></form></div>
<div class="rise" style="--i:3">{body}</div>"#,
            head = crate::tools::tool_head_back("events", BASE, None, &format!(r#"<a class="btn" href="{BASE}new/">{} New event</a>"#, svg("add"))),
            tabs = tabs_for(&state, "events", &actor).await,
            banner = flash_banner(&q),
            a = seg("upcoming", "Upcoming", Some(count("upcoming"))),
            b = seg("past", "Past", None),
            c = seg("drafts", "Drafts", Some(count("drafts"))),
            d = seg("cancelled", "Cancelled", Some(count("cancelled"))),
            e = seg("all", "All", Some(n.events.len())),
            qv = esc(&search),
            body = if list.is_empty() { format!(r#"<div class="card padded"><p class="muted" style="margin:0 0 12px">No events here.</p><a class="btn" href="{BASE}new/">{} New event</a></div>"#, svg("add")) } else { format!(r#"<div class="card rows">{list}</div>"#) },
        ),
        true,
    )
    .into_response()
}

/// Every registration, as a spreadsheet.
pub(crate) async fn export_csv(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let (rows, _) = repo::browse(&state.db, &repo::Query { limit: 20_000, ..Default::default() }).await;
    let n = Names::load(&state).await;
    csv_response(&state, &rows, &n, "registrations")
}

fn csv_response(state: &AppState, rows: &[repo::Registration], n: &Names, name: &str) -> Response {
    let s = events_settings(state);
    let tz = vuuut_api::events::tz(state, &s);
    let cell = |v: &str| format!("\"{}\"", vuuut_core::forms::csv_safe(v).replace('"', "\"\""));
    let mut out = String::from("reference,status,event,date,time,name,email,phone,tickets,quantity,total,payment,checked_in,answers,source,created\n");
    for r in rows {
        let e = n.event(&r.event_id);
        let local = r.at().with_timezone(&e.map(|e| e.tz(tz)).unwrap_or(tz));
        let answers = r.answers().iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(" | ");
        out.push_str(&[
            cell(&r.r#ref), cell(&r.status), cell(e.map(|e| e.title.as_str()).unwrap_or("")), cell(&local.format("%Y-%m-%d").to_string()), cell(&local.format("%H:%M").to_string()),
            cell(&r.name), cell(&r.email), cell(&r.phone), cell(&r.what()), cell(&r.quantity.to_string()), cell(&format!("{}.{:02}", r.price_cents / 100, r.price_cents % 100)),
            cell(&r.payment_status), cell(&r.checked_in.to_string()), cell(&answers), cell(&r.source), cell(&r.created_at),
        ].join(","));
        out.push('\n');
    }
    let _ = s;
    ([(header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()), (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{name}-{}.csv\"", crate::export_date_stamp()))], out).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forged_list_filter_collapses_to_upcoming() {
        let q: HashMap<String, String> = [("show".to_string(), "\"><script>".to_string())].into_iter().collect();
        assert_eq!(list_filter(&q), "upcoming");
        let q: HashMap<String, String> = [("show".to_string(), "drafts".to_string())].into_iter().collect();
        assert_eq!(list_filter(&q), "drafts");
    }

    #[test]
    fn the_fill_bar_caps_at_full_and_says_going_without_a_limit() {
        assert!(fill_bar(50, 40).contains("width:100%") && fill_bar(50, 40).contains("is-full"));
        assert!(fill_bar(3, 0).contains("3</b> going"));
        assert_eq!(initials("ada  king lovelace"), "AK");
    }
}
