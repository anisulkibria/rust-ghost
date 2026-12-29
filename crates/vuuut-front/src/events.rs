//! The public events pages: `/events/` (or wherever Settings moves them).
//!
//! Rendered inside the active theme like the store, the directory and
//! booking. A theme can take over any screen — `events/index.hbs`,
//! `events/event.hbs`, `events/venue.hbs`, `events/registration.hbs` — and is
//! handed ready-made HTML for the parts that post (`forms.*`), so it never
//! rebuilds the checks around them. While events are off every address here
//! is the theme's 404.
//!
//! * `GET /events/` — what's on: upcoming sessions by month, or a month grid
//!   (`?view=month&month=2027-01`); `?calendar=` and `?q=` filter it.
//!   `/events/past/` is the archive, `/events/calendar/{slug}/` one calendar.
//! * `GET /events/feed.ics`, `/events/calendar/{slug}/feed.ics` — calendar
//!   feeds to subscribe to (Google, Apple, Outlook).
//! * `GET /events/venue/{slug}/` — a venue and what's on there.
//! * `GET /events/{slug}/` — the event and its sign-up form; a series takes
//!   `?at=<unix start>` for one session. `POST` signs up — the server prices
//!   and counts everything again. `…/event.ics` adds it to a calendar.
//! * `GET /events/r/{token}/` — the attendee's registration: their ticket
//!   and reference, the online link once confirmed, add to calendar, pay a
//!   balance, cancel. `GET /events/paid/{token}/` — back from Stripe.
//!
//! The token pages are personal; the page cache skips them (see
//! `vuuut_core::caching::system`). Sign-ups are rate-limited per address and
//! carry a decoy field and a minimum fill time against bots.

use crate::routes::render_virtual_page_as;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use vuuut_api::AppState;
use vuuut_core::events::{self as rules, Settings};
use vuuut_db::repos::events as repo;

const BASE: &str = "/events/";
static CSS: &str = include_str!("../assets/events.css");
static JS: &str = include_str!("../assets/events.js");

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
    Router::new()
        .route("/events/", get(index))
        .route("/events", get(|| async { Redirect::permanent(&link(BASE)) }))
        .route(
            "/events/assets/{v}/events.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/events.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/events/assets/{v}/events.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/events.js"),
                )
                    .into_response()
            }),
        )
        .route("/events/past/", get(past))
        .route("/events/feed.ics", get(feed_all))
        .route("/events/calendar/{slug}/", get(calendar_page))
        .route("/events/calendar/{slug}/feed.ics", get(feed_calendar))
        .route("/events/venue/{slug}/", get(venue_page))
        .route("/events/r/{token}/", get(registration_page))
        .route("/events/r/{token}/cancel/", post(registration_cancel))
        .route("/events/r/{token}/pay/", post(registration_pay))
        .route("/events/r/{token}/event.ics", get(registration_ics))
        .route("/events/paid/{token}/", get(paid))
        .route("/events/{slug}/", get(event_page).post(register))
        .route("/events/{slug}/event.ics", get(event_ics))
}

fn settings(state: &AppState) -> Settings {
    vuuut_api::events::settings(state)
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

/// Moves the events pages to the address chosen in Settings.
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
        } else if (path == "/events" || path.starts_with(BASE)) && req.method() == axum::http::Method::GET {
            return Redirect::permanent(&format!("{}{query}", vuuut_core::url::base(&paths.public_path(&path))))
                .into_response();
        }
    }
    PATHS.scope(paths, next.run(req)).await
}

async fn not_found(state: &AppState, path: &str, headers: HeaderMap) -> Response {
    crate::render::error_page(state, StatusCode::NOT_FOUND, &public(path), headers).await
}

fn assets() -> String {
    format!(
        r#"<link rel="stylesheet" href="{}"><script src="{}" defer></script>"#,
        link(&format!("/events/assets/{}/events.css", css_version())),
        link(&format!("/events/assets/{}/events.js", js_version())),
    )
}

async fn theme_templates(state: &AppState, names: &[&str]) -> Vec<String> {
    let theme = state.theme.read().await.clone();
    names.iter().filter(|n| theme.has_template(n)).map(|n| n.to_string()).collect()
}

fn same_origin(state: &AppState, headers: &HeaderMap) -> bool {
    vuuut_api::forms::same_origin(headers, &state.site_url())
}

fn back_to(path: &str, kind: &str, msg: &str) -> Response {
    let j = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{}{j}{kind}={}", link(path), vuuut_core::social_media::encode(msg))).into_response()
}

fn site_tz(state: &AppState, s: &Settings) -> chrono_tz::Tz {
    vuuut_api::events::tz(state, s)
}

/// The `events` object every template gets.
fn events_json(s: &Settings, zone: chrono_tz::Tz, cals: &[repo::Calendar]) -> Value {
    json!({
        "title": s.title,
        "intro": s.intro,
        "url": link(BASE),
        "month_url": format!("{}?view=month", link(BASE)),
        "past_url": if s.show_past { json!(link("/events/past/")) } else { Value::Null },
        "feed_url": link("/events/feed.ics"),
        "timezone": zone.name(),
        "style_url": link(&format!("/events/assets/{}/events.css", css_version())),
        "script_url": link(&format!("/events/assets/{}/events.js", js_version())),
        "calendars": cals.iter().filter(|c| c.public != 0).map(|c| json!({ "name": c.name, "slug": c.slug, "tint": c.tint, "url": link(&format!("/events/calendar/{}/", c.slug)), "feed_url": link(&format!("/events/calendar/{}/feed.ics", c.slug)) })).collect::<Vec<_>>(),
    })
}

/// What the public pages need loaded once per request.
struct Catalog {
    events: Vec<repo::Event>,
    cals: Vec<repo::Calendar>,
    venues: Vec<repo::Venue>,
    tickets: Vec<repo::Ticket>,
    taken: HashMap<(String, String), i64>,
}

impl Catalog {
    async fn load(state: &AppState) -> Catalog {
        Catalog {
            events: repo::events(&state.db, true).await,
            cals: repo::calendars(&state.db).await,
            venues: repo::venues(&state.db).await,
            tickets: repo::all_tickets(&state.db).await,
            taken: repo::taken_all(&state.db).await,
        }
    }
    fn cal(&self, e: &repo::Event) -> Option<&repo::Calendar> {
        e.calendar_id.as_deref().and_then(|id| self.cals.iter().find(|c| c.id == id))
    }
    fn venue(&self, e: &repo::Event) -> Option<&repo::Venue> {
        e.venue_id.as_deref().and_then(|id| self.venues.iter().find(|v| v.id == id))
    }
    fn tickets(&self, e: &repo::Event) -> Vec<repo::Ticket> {
        if e.registration != "tickets" {
            return Vec::new();
        }
        self.tickets.iter().filter(|t| t.event_id == e.id).cloned().collect()
    }
    fn taken(&self, e: &repo::Event, o: &rules::Occurrence) -> i64 {
        self.taken.get(&(e.id.clone(), repo::db_time(o.start))).copied().unwrap_or(0)
    }
    /// Events visitors may see in lists: listed, and in a public calendar
    /// (or none).
    fn listed(&self) -> Vec<repo::Event> {
        self.events.iter().filter(|e| e.is_listed() && self.cal(e).is_none_or(|c| c.public != 0)).cloned().collect()
    }
    fn json(&self, s: &Settings, zone: chrono_tz::Tz, e: &repo::Event, o: &rules::Occurrence) -> Value {
        repo::event_json(s, zone, e, o, self.cal(e), self.venue(e), &self.tickets(e), self.taken(e, o), Utc::now())
    }
}

/// The listed sessions that touch `from..=to` (local dates), as items a
/// calendar in Tools → Calendars draws beside its own entries. Empty while
/// the Events app is off.
/// `only`: just the events filed in that calendar (Calendars & Schedules).
pub async fn calendar_items(
    state: &AppState,
    from: NaiveDate,
    to: NaiveDate,
    only: Option<&str>,
) -> Vec<vuuut_core::calendars::Item> {
    let s = settings(state);
    if !s.enabled {
        return Vec::new();
    }
    let zone = site_tz(state, &s);
    let c = Catalog::load(state).await;
    let listed: Vec<repo::Event> =
        c.listed().into_iter().filter(|e| only.is_none_or(|id| e.calendar_id.as_deref() == Some(id))).collect();
    let a = rules::local_to_utc(zone, from.and_hms_opt(0, 0, 0).unwrap_or_default());
    let b = rules::local_to_utc(zone, (to + Duration::days(1)).and_hms_opt(0, 0, 0).unwrap_or_default());
    vuuut_api::events::sessions(&listed, zone, a, b)
        .iter()
        .take(1000)
        .map(|(e, o)| {
            let v = c.json(&s, zone, e, o);
            let start = o.start.with_timezone(&zone).date_naive();
            let last = (o.end - Duration::seconds(1)).max(o.start).with_timezone(&zone).date_naive();
            vuuut_core::calendars::Item {
                id: format!("{}-{}", e.id, o.start.timestamp()),
                title: e.title.clone(),
                kind: "event".into(),
                tint: c.cal(e).map(|x| x.tint.clone()).unwrap_or_else(|| "blue".into()),
                start,
                end: last.max(start),
                time: if e.all_day != 0 { String::new() } else { v["time"].as_str().unwrap_or("").to_string() },
                location: c.venue(e).map(|x| x.name.clone()).unwrap_or_else(|| e.location.clone()),
                url: v["url"].as_str().unwrap_or("").to_string(),
                summary: e.summary.clone(),
                calendar: c.cal(e).map(|x| x.name.clone()).unwrap_or_else(|| s.title.clone()),
                calendar_slug: c.cal(e).map(|x| x.slug.clone()).unwrap_or_default(),
                session: true,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// what's on
// ---------------------------------------------------------------------------

/// The query a listing reads, reduced to known values.
struct Filter {
    view: &'static str,
    month: NaiveDate,
    calendar: Option<String>,
    q: String,
}

fn read_filter(q: &HashMap<String, String>, s: &Settings, today: NaiveDate, cals: &[repo::Calendar]) -> Filter {
    let view = match q.get("view").map(String::as_str) {
        Some("month") => "month",
        Some("list") => "list",
        _ => {
            if s.default_view == "month" {
                "month"
            } else {
                "list"
            }
        }
    };
    let month = q
        .get("month")
        .and_then(|m| NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d").ok())
        .filter(|d| (d.year() - today.year()).abs() <= 10)
        .unwrap_or_else(|| today.with_day(1).unwrap_or(today));
    let calendar = q.get("calendar").filter(|c| cals.iter().any(|x| &x.slug == *c && x.public != 0)).cloned();
    let q = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    Filter { view, month, calendar, q }
}

fn matches(e: &repo::Event, f: &Filter, cats: &Catalog) -> bool {
    if let Some(c) = &f.calendar {
        if cats.cal(e).is_none_or(|x| &x.slug != c) {
            return false;
        }
    }
    if !f.q.is_empty() {
        let needle = f.q.to_lowercase();
        let hay = format!(
            "{} {} {} {}",
            e.title,
            e.summary,
            e.location,
            cats.venue(e).map(|v| format!("{} {}", v.name, v.city)).unwrap_or_default()
        )
        .to_lowercase();
        if !hay.contains(&needle) {
            return false;
        }
    }
    true
}

fn query_string(f: &Filter, view: &str, month: Option<NaiveDate>) -> String {
    let mut parts: Vec<String> = Vec::new();
    if view == "month" {
        parts.push("view=month".into());
        if let Some(m) = month {
            parts.push(format!("month={}", m.format("%Y-%m")));
        }
    } else {
        parts.push("view=list".into());
    }
    if let Some(c) = &f.calendar {
        parts.push(format!("calendar={}", vuuut_core::social_media::encode(c)));
    }
    if !f.q.is_empty() {
        parts.push(format!("q={}", vuuut_core::social_media::encode(&f.q)));
    }
    format!("?{}", parts.join("&amp;"))
}

fn session_card(v: &Value, compact: bool) -> String {
    let st = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let badge = if v["cancelled"].as_bool() == Some(true) {
        r#"<span class="ve-badge ve-badge-off">Cancelled</span>"#.to_string()
    } else if v["postponed"].as_bool() == Some(true) {
        r#"<span class="ve-badge ve-badge-off">Postponed</span>"#.to_string()
    } else if v["sold_out"].as_bool() == Some(true) {
        format!(
            r#"<span class="ve-badge">{}</span>"#,
            if v["waitlist"].as_bool() == Some(true) { "Waitlist" } else { "Sold out" }
        )
    } else if let Some(n) = v["places_left"].as_i64().filter(|n| *n <= 10) {
        format!(r#"<span class="ve-badge ve-badge-hot">{n} left</span>"#)
    } else {
        String::new()
    };
    let place = if v["online"].as_bool() == Some(true) && v["in_person"].as_bool() != Some(true) {
        "Online".to_string()
    } else {
        v["venue"]["name"].as_str().map(str::to_string).unwrap_or_else(|| st("location"))
    };
    format!(
        r#"<a class="ve-card{compact} tint-{tint}{off}" href="{href}"><span class="ve-date"><b>{day}</b><span>{mon}</span><small>{wd}</small></span>
{art}<span class="ve-card-body"><span class="ve-meta">{cal}<span>{time}</span>{rec}</span><b class="ve-title">{title}</b>{sub}<span class="ve-foot"><span class="ve-place">{place}</span>{price}{badge}</span></span></a>"#,
        compact = if compact { " ve-card-compact" } else { "" },
        tint = esc(&st("tint")),
        off = if v["cancelled"].as_bool() == Some(true) { " is-off" } else { "" },
        href = esc(&st("url")),
        day = esc(&st("day")),
        mon = esc(&st("month")),
        wd = esc(&st("weekday_short")),
        art = if compact {
            String::new()
        } else {
            v.get("feature_image")
                .and_then(Value::as_str)
                .map(|u| format!(r#"<span class="ve-art"><img src="{}" alt="" loading="lazy"></span>"#, esc(u)))
                .unwrap_or_default()
        },
        cal = v["calendar"]["name"]
            .as_str()
            .map(|n| format!(r#"<span class="ve-cal">{}</span>"#, esc(n)))
            .unwrap_or_default(),
        time =
            esc(&if st("end_time").is_empty() { st("time") } else { format!("{} – {}", st("time"), st("end_time")) }),
        rec = if v["recurring"].as_bool() == Some(true) {
            r#"<span title="Repeats">↻</span>"#.to_string()
        } else {
            String::new()
        },
        title = esc(&st("title")),
        sub = if compact || st("summary").is_empty() {
            String::new()
        } else {
            format!(r#"<span class="ve-sub">{}</span>"#, esc(&st("summary")))
        },
        place = esc(&place),
        price = if st("price_label").is_empty() {
            String::new()
        } else {
            format!(r#"<span class="ve-price">{}</span>"#, esc(&st("price_label")))
        },
    )
}

fn toolbar(f: &Filter, cals: &[repo::Calendar], base: &str, show_views: bool) -> String {
    let public_cals: Vec<&repo::Calendar> = cals.iter().filter(|c| c.public != 0).collect();
    let chips = if public_cals.is_empty() {
        String::new()
    } else {
        let all = Filter { view: f.view, month: f.month, calendar: None, q: f.q.clone() };
        let mut out = format!(
            r#"<a class="ve-chip{}" href="{}{}">All</a>"#,
            if f.calendar.is_none() { " on" } else { "" },
            link(BASE),
            query_string(&all, f.view, Some(f.month))
        );
        for c in public_cals {
            let one = Filter { view: f.view, month: f.month, calendar: Some(c.slug.clone()), q: f.q.clone() };
            out.push_str(&format!(
                r#"<a class="ve-chip tint-{t}{on}" href="{h}{q}"><i></i>{n}</a>"#,
                t = esc(&c.tint),
                on = if f.calendar.as_deref() == Some(c.slug.as_str()) { " on" } else { "" },
                h = link(BASE),
                q = query_string(&one, f.view, Some(f.month)),
                n = esc(&c.name)
            ));
        }
        format!(r#"<nav class="ve-chips" aria-label="Calendars">{out}</nav>"#)
    };
    let views = if show_views {
        format!(
            r#"<div class="ve-views" role="tablist"><a class="{l}" href="{base}{lq}">List</a><a class="{m}" href="{base}{mq}">Month</a></div>"#,
            l = if f.view == "list" { "on" } else { "" },
            m = if f.view == "month" { "on" } else { "" },
            lq = query_string(f, "list", None),
            mq = query_string(f, "month", Some(f.month)),
        )
    } else {
        String::new()
    };
    format!(
        r#"<div class="ve-toolbar"><form class="ve-search" method="get" action="{base}"><input type="hidden" name="view" value="{view}">{cal}<input type="search" name="q" value="{q}" placeholder="Search events" aria-label="Search events"></form>{views}
<a class="ve-subscribe" href="{feed}" title="Subscribe in your calendar app" data-subscribe>Subscribe</a></div>{chips}"#,
        view = f.view,
        cal = f
            .calendar
            .as_ref()
            .map(|c| format!(r#"<input type="hidden" name="calendar" value="{}">"#, esc(c)))
            .unwrap_or_default(),
        q = esc(&f.q),
        feed = match &f.calendar {
            Some(c) => link(&format!("/events/calendar/{c}/feed.ics")),
            None => link("/events/feed.ics"),
        },
        base = if base.is_empty() { link(BASE) } else { base.to_string() },
        views = views,
        chips = chips,
    )
}

fn month_grid(s: &Settings, f: &Filter, items: &[Value], today: NaiveDate) -> String {
    let days = vuuut_core::calendars::month_grid(f.month.year(), f.month.month(), s.week_start);
    let heads: String = (0..7)
        .map(|i| {
            let wd = if s.week_start == 0 { (i + 6) % 7 } else { i };
            format!("<span>{}</span>", rules::WEEKDAYS[wd])
        })
        .collect();
    let prev = f.month.checked_sub_months(chrono::Months::new(1)).unwrap_or(f.month);
    let next = f.month.checked_add_months(chrono::Months::new(1)).unwrap_or(f.month);
    let cells: String = days
        .iter()
        .map(|d| {
            let key = d.format("%Y-%m-%d").to_string();
            let todays: Vec<&Value> = items.iter().filter(|v| v["date"].as_str() == Some(key.as_str())).collect();
            let shown: String = todays.iter().take(3).map(|v| format!(
                r#"<a class="ve-dot tint-{t}{off}" href="{h}" title="{title}"><i></i><span>{time} {title}</span></a>"#,
                t = esc(v["tint"].as_str().unwrap_or("blue")),
                off = if v["cancelled"].as_bool() == Some(true) { " is-off" } else { "" },
                h = esc(v["url"].as_str().unwrap_or("")),
                time = esc(if v["all_day"].as_bool() == Some(true) { "" } else { v["time"].as_str().unwrap_or("") }),
                title = esc(v["title"].as_str().unwrap_or("")),
            )).collect();
            let more = if todays.len() > 3 {
                format!(r#"<span class="ve-more">+{} more</span>"#, todays.len() - 3)
            } else {
                String::new()
            };
            format!(
                r#"<div class="ve-cell{out}{today}{has}"><span class="ve-dom">{dom}</span>{shown}{more}</div>"#,
                out = if d.month() != f.month.month() { " is-out" } else { "" },
                today = if *d == today { " is-today" } else { "" },
                has = if todays.is_empty() { "" } else { " has-events" },
                dom = d.day(),
            )
        })
        .collect();
    format!(
        r#"<section class="ve-month"><header class="ve-month-head"><a class="ve-nav" href="{base}{pq}" aria-label="Previous month">‹</a><h2>{label}</h2><a class="ve-nav" href="{base}{nq}" aria-label="Next month">›</a>
<a class="ve-today" href="{base}{tq}">Today</a></header><div class="ve-grid-head">{heads}</div><div class="ve-grid">{cells}</div></section>"#,
        base = link(BASE),
        pq = query_string(f, "month", Some(prev)),
        nq = query_string(f, "month", Some(next)),
        tq = query_string(f, "month", Some(today.with_day(1).unwrap_or(today))),
        label = f.month.format("%B %Y"),
    )
}

/// Group session JSON by "January 2027".
fn by_month(items: &[Value]) -> Vec<Value> {
    let mut groups: Vec<Value> = Vec::new();
    for v in items {
        let label = format!("{} {}", v["month_long"].as_str().unwrap_or(""), v["year"].as_str().unwrap_or(""));
        match groups.last_mut() {
            Some(g) if g["label"].as_str() == Some(label.as_str()) => {
                if let Some(a) = g["sessions"].as_array_mut() {
                    a.push(v.clone());
                }
            }
            _ => groups.push(json!({ "label": label, "sessions": [v.clone()] })),
        }
    }
    groups
}

async fn listing(
    state: &AppState,
    headers: HeaderMap,
    q: HashMap<String, String>,
    forced_cal: Option<repo::Calendar>,
    past_view: bool,
) -> Response {
    let s = settings(state);
    let path = match (&forced_cal, past_view) {
        (Some(c), _) => format!("{BASE}calendar/{}/", c.slug),
        (None, true) => format!("{BASE}past/"),
        _ => BASE.to_string(),
    };
    if !s.enabled || (past_view && !s.show_past) {
        return not_found(state, &path, headers).await;
    }
    let zone = site_tz(state, &s);
    let now = Utc::now();
    let today = now.with_timezone(&zone).date_naive();
    let c = Catalog::load(state).await;
    let mut qq = q.clone();
    if let Some(cal) = forced_cal.as_ref() {
        qq.insert("calendar".into(), cal.slug.clone());
    }
    let mut f = read_filter(&qq, &s, today, &c.cals);
    if past_view {
        f.view = "list";
    }
    if forced_cal.as_ref().is_some_and(|x| x.public == 0) {
        return not_found(state, &path, headers).await;
    }
    let listed: Vec<repo::Event> = c.listed().into_iter().filter(|e| matches(e, &f, &c)).collect();
    let (from, to) = if past_view {
        (now - Duration::days(366 * 2), now)
    } else if f.view == "month" {
        let days = vuuut_core::calendars::month_grid(f.month.year(), f.month.month(), s.week_start);
        let a = days.first().copied().unwrap_or(f.month);
        let b = days.last().copied().unwrap_or(f.month) + Duration::days(1);
        (
            rules::local_to_utc(zone, a.and_hms_opt(0, 0, 0).unwrap_or_default()),
            rules::local_to_utc(zone, b.and_hms_opt(0, 0, 0).unwrap_or_default()),
        )
    } else {
        (now, now + Duration::days(366))
    };
    let mut sessions = vuuut_api::events::sessions(&listed, zone, from, to);
    if past_view {
        sessions.retain(|(_, o)| o.end < now);
        sessions.reverse();
    }
    let limit = if f.view == "month" { 1000 } else { 120 };
    let items: Vec<Value> = sessions.iter().take(limit).map(|(e, o)| c.json(&s, zone, e, o)).collect();
    let featured: Vec<Value> = if past_view {
        Vec::new()
    } else {
        items
            .iter()
            .filter(|v| v["featured"].as_bool() == Some(true) && v["cancelled"].as_bool() != Some(true))
            .take(3)
            .cloned()
            .collect()
    };
    let months = by_month(&items);
    let title = match (&forced_cal, past_view) {
        (Some(cal), _) => cal.name.clone(),
        (None, true) => format!("Past {}", s.title.to_lowercase()),
        _ => s.title.clone(),
    };
    let intro = match &forced_cal {
        Some(cal) => cal.description.clone(),
        None if past_view => String::new(),
        None => s.intro.clone(),
    };

    let templates = theme_templates(state, &["events/index"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("events".into(), events_json(&s, zone, &c.cals));
        data.insert("sessions".into(), json!(items));
        data.insert("months".into(), json!(months));
        data.insert("featured".into(), json!(featured));
        data.insert("view".into(), json!(f.view));
        data.insert("past".into(), json!(past_view));
        data.insert(
            "calendar".into(),
            forced_cal.as_ref().map(|cal| repo::calendar_json(&s, cal, items.len())).unwrap_or(Value::Null),
        );
        data.insert("heading".into(), json!(title));
        data.insert(
            "month_grid".into(),
            json!(if f.view == "month" { month_grid(&s, &f, &items, today) } else { String::new() }),
        );
        data.insert("toolbar".into(), json!(toolbar(&f, &c.cals, "", !past_view)));
        return render_virtual_page_as(
            state,
            &headers,
            &public(&path),
            &title,
            &intro,
            String::new(),
            None,
            false,
            &templates,
            data,
            &["events"],
        )
        .await;
    }

    let body_list = if items.is_empty() {
        format!(
            r#"<div class="ve-empty"><b>{}</b><p>{}</p></div>"#,
            if past_view {
                "No past events yet."
            } else if !f.q.is_empty() || f.calendar.is_some() {
                "Nothing matches."
            } else {
                "Nothing scheduled yet."
            },
            if past_view { "" } else { "Subscribe to the calendar to hear about new events as they're added." }
        )
    } else {
        months.iter().map(|g| format!(
            r#"<section class="ve-month-group"><h2 class="ve-month-label">{}</h2><div class="ve-list">{}</div></section>"#,
            esc(g["label"].as_str().unwrap_or("")),
            g["sessions"].as_array().map(|a| a.iter().map(|v| session_card(v, false)).collect::<String>()).unwrap_or_default()
        )).collect()
    };
    let feature = if featured.is_empty() || f.view == "month" || !f.q.is_empty() {
        String::new()
    } else {
        let v = &featured[0];
        format!(
            r#"<a class="ve-feature tint-{t}" href="{h}">{img}<span class="ve-feature-body"><span class="ve-kicker">Featured · {when}</span><b>{title}</b><span>{sum}</span><span class="ve-btn">View event →</span></span></a>"#,
            t = esc(v["tint"].as_str().unwrap_or("blue")),
            h = esc(v["url"].as_str().unwrap_or("")),
            img = v["feature_image"]
                .as_str()
                .map(|u| format!(r#"<span class="ve-feature-art"><img src="{}" alt=""></span>"#, esc(u)))
                .unwrap_or_default(),
            when = esc(v["when"].as_str().unwrap_or("")),
            title = esc(v["title"].as_str().unwrap_or("")),
            sum = esc(v["summary"].as_str().unwrap_or("")),
        )
    };
    let body = format!(
        r#"{assets}<div class="ve"><header class="ve-hero">{crumb}<h1>{title}</h1>{intro}</header>
{toolbar}{feature}{main}{foot}</div>"#,
        assets = assets(),
        crumb = if forced_cal.is_some() || past_view {
            format!(r#"<nav class="ve-crumbs"><a href="{}">← {}</a></nav>"#, link(BASE), esc(&s.title))
        } else {
            String::new()
        },
        title = esc(&title),
        intro = if intro.is_empty() { String::new() } else { format!(r#"<p class="ve-lede">{}</p>"#, esc(&intro)) },
        toolbar = toolbar(&f, &c.cals, &link(&path), !past_view),
        main = if f.view == "month" { month_grid(&s, &f, &items, today) } else { body_list },
        foot = if s.show_past && !past_view {
            format!(r#"<p class="ve-past-link"><a href="{}">Past events →</a></p>"#, link("/events/past/"))
        } else {
            String::new()
        },
    );
    render_virtual_page_as(
        state,
        &headers,
        &public(&path),
        &title,
        &intro,
        body,
        None,
        false,
        &[],
        serde_json::Map::new(),
        &["events"],
    )
    .await
}

async fn index(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    listing(&state, headers, q, None, false).await
}

async fn past(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    listing(&state, headers, q, None, true).await
}

async fn calendar_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(cal) =
        repo::calendar_by_slug(&state.db, &vuuut_core::directory::slugify(&slug)).await.filter(|c| c.public != 0)
    else {
        return not_found(&state, &format!("{BASE}calendar/{slug}/"), headers).await;
    };
    listing(&state, headers, q, Some(cal), false).await
}

// ---------------------------------------------------------------------------
// feeds
// ---------------------------------------------------------------------------

fn host(state: &AppState) -> String {
    state.site_url().split("://").nth(1).unwrap_or("vuuut").split('/').next().unwrap_or("vuuut").to_string()
}

fn ics_events(
    state: &AppState,
    s: &Settings,
    c: &Catalog,
    events: &[repo::Event],
) -> Vec<vuuut_core::calendars::IcsEvent> {
    let zone = site_tz(state, s);
    let now = Utc::now();
    let site = state.site_url();
    let h = host(state);
    vuuut_api::events::sessions(events, zone, now - Duration::days(60), now + Duration::days(366))
        .into_iter()
        .take(2000)
        .map(|(e, o)| {
            let venue = c.venue(e);
            let place = venue.map(|v| format!("{}, {}", v.name, v.full_address())).unwrap_or_else(|| {
                if e.mode == "online" {
                    "Online".into()
                } else {
                    e.location.clone()
                }
            });
            let url = vuuut_core::url::absolute(&site, &link(&format!("/events/{}/", e.slug)));
            vuuut_core::calendars::IcsEvent {
                uid: format!("{}-{}@{h}", e.id, o.start.timestamp()),
                start: Some(o.start),
                end: Some(o.end),
                all_day: e.all_day != 0,
                tz: Some(e.tz(zone)),
                summary: e.title.clone(),
                description: format!("{}{}{url}", e.summary, if e.summary.is_empty() { "" } else { "\n\n" }),
                location: place,
                url,
                cancelled: e.status == "cancelled",
                updated: repo::parse_time(&e.updated_at),
                alarm_minutes: None,
            }
        })
        .collect()
}

fn ics_response(body: String, name: &str, download: bool) -> Response {
    let mut headers = vec![
        (header::CONTENT_TYPE, "text/calendar; charset=utf-8".to_string()),
        (header::CACHE_CONTROL, "public, max-age=900".to_string()),
    ];
    if download {
        headers.push((
            header::CONTENT_DISPOSITION,
            format!(
                "attachment; filename=\"{}.ics\"",
                Some(vuuut_core::directory::slugify_ascii(name)).filter(|s| !s.is_empty()).unwrap_or("event".into())
            ),
        ));
    }
    let mut r = body.into_response();
    for (k, v) in headers {
        if let Ok(v) = v.parse() {
            r.headers_mut().insert(k, v);
        }
    }
    r
}

async fn feed_all(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let s = settings(&state);
    if !s.enabled {
        return not_found(&state, "/events/feed.ics", headers).await;
    }
    let c = Catalog::load(&state).await;
    let listed = c.listed();
    let site = state.settings.get_str("title").unwrap_or_default();
    ics_response(
        vuuut_core::calendars::ics_calendar(&format!("{site} — {}", s.title), &ics_events(&state, &s, &c, &listed)),
        "events",
        false,
    )
}

async fn feed_calendar(State(state): State<AppState>, headers: HeaderMap, Path(slug): Path<String>) -> Response {
    let s = settings(&state);
    let path = format!("{BASE}calendar/{slug}/feed.ics");
    if !s.enabled {
        return not_found(&state, &path, headers).await;
    }
    let Some(cal) =
        repo::calendar_by_slug(&state.db, &vuuut_core::directory::slugify(&slug)).await.filter(|c| c.public != 0)
    else {
        return not_found(&state, &path, headers).await;
    };
    let c = Catalog::load(&state).await;
    let listed: Vec<repo::Event> =
        c.listed().into_iter().filter(|e| e.calendar_id.as_deref() == Some(cal.id.as_str())).collect();
    let site = state.settings.get_str("title").unwrap_or_default();
    ics_response(
        vuuut_core::calendars::ics_calendar(&format!("{site} — {}", cal.name), &ics_events(&state, &s, &c, &listed)),
        &cal.slug,
        false,
    )
}

// ---------------------------------------------------------------------------
// a venue
// ---------------------------------------------------------------------------

async fn venue_page(State(state): State<AppState>, headers: HeaderMap, Path(slug): Path<String>) -> Response {
    let s = settings(&state);
    let path = format!("{BASE}venue/{slug}/");
    if !s.enabled {
        return not_found(&state, &path, headers).await;
    }
    let Some(v) = repo::venue_by_slug(&state.db, &vuuut_core::directory::slugify(&slug)).await else {
        return not_found(&state, &path, headers).await;
    };
    let zone = site_tz(&state, &s);
    let now = Utc::now();
    let c = Catalog::load(&state).await;
    let here: Vec<repo::Event> =
        c.listed().into_iter().filter(|e| e.venue_id.as_deref() == Some(v.id.as_str())).collect();
    let items: Vec<Value> = vuuut_api::events::sessions(&here, zone, now, now + Duration::days(366))
        .iter()
        .take(60)
        .map(|(e, o)| c.json(&s, zone, e, o))
        .collect();
    let templates = theme_templates(&state, &["events/venue"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("events".into(), events_json(&s, zone, &c.cals));
        data.insert("venue".into(), repo::venue_json(&v));
        data.insert("sessions".into(), json!(items));
        return render_virtual_page_as(
            &state,
            &headers,
            &public(&path),
            &v.name,
            &v.full_address(),
            String::new(),
            None,
            false,
            &templates,
            data,
            &["events"],
        )
        .await;
    }
    let body = format!(
        r#"{assets}<div class="ve"><nav class="ve-crumbs"><a href="{home}">← {t}</a></nav><header class="ve-hero"><h1>{name}</h1><p class="ve-lede">{addr}</p>
<p class="ve-venue-links">{map}{site}</p></header>{pin}{notes}<h2 class="ve-month-label">Coming up here</h2><div class="ve-list">{cards}</div></div>"#,
        assets = assets(),
        home = link(BASE),
        t = esc(&s.title),
        name = esc(&v.name),
        addr = esc(&v.full_address()),
        map = if v.map().is_empty() {
            String::new()
        } else {
            format!(
                r#"<a class="ve-btn ve-btn-ghost" href="{}" target="_blank" rel="noopener">Map ↗</a>"#,
                esc(&v.map())
            )
        },
        site = if v.website.is_empty() {
            String::new()
        } else {
            format!(
                r#"<a class="ve-btn ve-btn-ghost" href="{}" target="_blank" rel="noopener">Website ↗</a>"#,
                esc(&v.website)
            )
        },
        notes = if v.notes.trim().is_empty() {
            String::new()
        } else {
            format!(r#"<div class="ve-prose">{}</div>"#, vuuut_core::directory::paragraphs(&v.notes))
        },
        // Tools → Maps draws the venue when it has been placed.
        pin =
            v.coords().map(|(lat, lng)| vuuut_core::maps::point_placeholder(lat, lng, 16, &v.name)).unwrap_or_default(),
        cards = if items.is_empty() {
            r#"<div class="ve-empty"><b>Nothing scheduled here right now.</b></div>"#.to_string()
        } else {
            items.iter().map(|x| session_card(x, false)).collect()
        },
    );
    render_virtual_page_as(
        &state,
        &headers,
        &public(&path),
        &v.name,
        &v.full_address(),
        body,
        None,
        false,
        &[],
        serde_json::Map::new(),
        &["events"],
    )
    .await
}

// ---------------------------------------------------------------------------
// an event
// ---------------------------------------------------------------------------

/// The session a visitor is looking at: `?at=` when it names a real one,
/// else the next one to come, else the last one.
fn pick_session(e: &repo::Event, zone: chrono_tz::Tz, at: Option<&String>) -> Option<rules::Occurrence> {
    let now = Utc::now();
    if let Some(o) = at
        .and_then(|a| a.parse::<i64>().ok())
        .and_then(|a| DateTime::<Utc>::from_timestamp(a, 0))
        .and_then(|t| e.session_at(zone, t))
    {
        return Some(o);
    }
    e.next_session(zone, now)
        .or_else(|| e.sessions(zone, now - Duration::days(rules::HORIZON_DAYS), now).into_iter().last())
        .or_else(|| e.session_at(zone, e.start()))
}

/// The sign-up form, or the reason there is none. `form` holds what the
/// visitor typed when the page is shown again after a refusal.
#[allow(clippy::too_many_arguments)]
async fn register_form(
    state: &AppState,
    headers: &HeaderMap,
    s: &Settings,
    e: &repo::Event,
    o: &rules::Occurrence,
    tickets: &[repo::Ticket],
    taken: &repo::Taken,
    form: &HashMap<String, String>,
) -> String {
    let now = Utc::now();
    let reg = e.registration();
    if reg == rules::Registration::None {
        return String::new();
    }
    if reg == rules::Registration::External {
        return format!(
            r#"<div class="ve-register" id="register"><a class="ve-btn ve-btn-wide" href="{}" target="_blank" rel="noopener">Get tickets ↗</a><p class="ve-note">Sign-up is handled on another site.</p></div>"#,
            esc(&e.external_url)
        );
    }
    if let Some(why) = rules::closed_reason(e.status(), reg, o.start, e.opens(), e.closes(), now) {
        return format!(r#"<div class="ve-register ve-closed" id="register"><p><b>{}</b></p></div>"#, esc(&why));
    }
    if e.visibility == "members" && vuuut_api::members::current_member(state, headers).await.is_none() {
        return r##"<div class="ve-register ve-closed" id="register"><p><b>For members.</b> Sign in to register for this event.</p><a class="ve-btn" href="#/portal/signin" data-portal="signin">Sign in</a></div>"##.to_string();
    }
    let left = rules::places_left(e.capacity, taken.total);
    let full = left == Some(0);
    if full && e.waitlist == 0 {
        return r#"<div class="ve-register ve-closed" id="register"><p><b>Sold out.</b> Every place has gone.</p></div>"#.to_string();
    }
    let val = |k: &str| esc(form.get(k).map(String::as_str).unwrap_or(""));
    let member = vuuut_api::members::current_member(state, headers).await;
    let name_v = if form.contains_key("name") {
        val("name")
    } else {
        esc(member.as_ref().and_then(|m| m.name.clone()).as_deref().unwrap_or(""))
    };
    let email_v = if form.contains_key("email") {
        val("email")
    } else {
        esc(member.as_ref().map(|m| m.email.as_str()).unwrap_or(""))
    };
    let max = e.max_per_order.clamp(1, 50);
    let choose = if reg == rules::Registration::Tickets {
        let rows: String = tickets
            .iter()
            .map(|t| {
                let sold = taken.by_ticket.get(&t.id).copied().unwrap_or(0);
                let t_left = if t.quantity > 0 { Some((t.quantity - sold).max(0)) } else { None };
                let cap = [Some(max), t_left, if full { None } else { left }].iter().flatten().copied().min().unwrap_or(max);
                let on = t.on_sale(now);
                let note = if !on {
                    match t.sales_start.as_deref().and_then(repo::parse_time).filter(|x| *x > now) { Some(st) => format!("On sale {}", st.format("%-d %b")), None => "Sales ended".into() }
                } else if t_left == Some(0) {
                    "Sold out".into()
                } else if let Some(n) = t_left.filter(|n| *n <= 10) {
                    format!("{n} left")
                } else {
                    String::new()
                };
                let opts: String = (0..=cap.max(0)).map(|n| format!(r#"<option value="{n}"{s}>{n}</option>"#, s = if form.get(&format!("qty_{}", t.id)).and_then(|v| v.parse::<i64>().ok()) == Some(n) { " selected" } else { "" })).collect();
                format!(
                    r#"<div class="ve-ticket{dis}"><div><b>{name}</b>{desc}<span class="ve-ticket-note">{note}</span></div><span class="ve-ticket-price" data-price="{cents}">{price}</span>
<label class="ve-qty"><span class="ve-sr">Quantity of {name}</span><select name="qty_{id}" data-qty{d}>{opts}</select></label></div>"#,
                    dis = if !on || t_left == Some(0) { " is-off" } else { "" },
                    name = esc(&t.name),
                    desc = if t.description.is_empty() { String::new() } else { format!(r#"<span class="ve-ticket-desc">{}</span>"#, esc(&t.description)) },
                    note = esc(&note),
                    cents = t.price_cents,
                    price = esc(&rules::format_price(t.price_cents, &s.currency)),
                    id = esc(&t.id),
                    d = if !on || t_left == Some(0) { " disabled" } else { "" },
                )
            })
            .collect();
        format!(
            r#"<div class="ve-tickets">{rows}</div><p class="ve-total" data-total data-currency="{}" hidden>Total <b></b></p>"#,
            esc(&s.currency)
        )
    } else {
        let cap = if full { max } else { left.map(|l| l.min(max)).unwrap_or(max) };
        if cap > 1 {
            let opts: String = (1..=cap)
                .map(|n| {
                    format!(
                        r#"<option value="{n}"{s}>{n} {w}</option>"#,
                        s = if form.get("quantity").and_then(|v| v.parse::<i64>().ok()) == Some(n) {
                            " selected"
                        } else {
                            ""
                        },
                        w = if n == 1 { "person" } else { "people" }
                    )
                })
                .collect();
            format!(
                r#"<label class="ve-field"><span>How many places?</span><select name="quantity">{opts}</select></label>"#
            )
        } else {
            r#"<input type="hidden" name="quantity" value="1">"#.to_string()
        }
    };
    let questions: String = e
        .questions()
        .iter()
        .enumerate()
        .map(|(i, q)| {
            let req = if q.required { " required" } else { "" };
            let v = val(&format!("q{i}"));
            let input = match q.kind.as_str() {
                "long" => format!(r#"<textarea name="q{i}" rows="3" maxlength="2000"{req}>{v}</textarea>"#),
                "yesno" => format!(r#"<select name="q{i}"{req}><option value=""></option><option{y}>Yes</option><option{n}>No</option></select>"#, y = if v == "Yes" { " selected" } else { "" }, n = if v == "No" { " selected" } else { "" }),
                _ => format!(r#"<input name="q{i}" value="{v}" maxlength="2000"{req}>"#),
            };
            format!(r#"<label class="ve-field"><span>{}{}</span>{input}</label>"#, esc(&q.label), if q.required { " *" } else { "" })
        })
        .collect();
    let started =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let action = format!(
        "{}{}",
        link(&format!("/events/{}/", e.slug)),
        if e.is_series() { format!("?at={}", o.start.timestamp()) } else { String::new() }
    );
    format!(
        r#"<form class="ve-register" id="register" method="post" action="{action}" data-register>
<h2>{head}</h2>{waitnote}{choose}
<div class="ve-fields"><label class="ve-field"><span>Name *</span><input name="name" value="{name_v}" required maxlength="120" autocomplete="name"></label>
<label class="ve-field"><span>Email *</span><input name="email" type="email" value="{email_v}" required maxlength="191" autocomplete="email"></label>
{phone}{questions}</div>
<input type="hidden" name="at" value="{at}"><input type="hidden" name="t" value="{started}">
<label class="ve-hp" aria-hidden="true">Leave this empty<input name="website_url" tabindex="-1" autocomplete="off"></label>
{terms}<button class="ve-btn ve-btn-wide" type="submit">{cta}</button></form>"#,
        head = if full {
            "Join the waitlist"
        } else if reg == rules::Registration::Tickets {
            "Tickets"
        } else {
            "Register"
        },
        waitnote = if full {
            r#"<p class="ve-note">This session is full. Leave your details and we'll email you if a place opens up.</p>"#
        } else {
            ""
        },
        phone = format_args!(
            r#"<label class="ve-field"><span>Phone{}</span><input name="phone" type="tel" value="{}" maxlength="40" autocomplete="tel"{}></label>"#,
            if s.require_phone { " *" } else { "" },
            val("phone"),
            if s.require_phone { " required" } else { "" }
        ),
        at = o.start.timestamp(),
        terms =
            if s.terms.is_empty() { String::new() } else { format!(r#"<p class="ve-terms">{}</p>"#, esc(&s.terms)) },
        cta = if full {
            "Join the waitlist"
        } else if reg == rules::Registration::Tickets {
            "Get tickets"
        } else {
            "Register"
        },
    )
}

/// The schema.org Event description search engines read.
fn json_ld(
    state: &AppState,
    e: &repo::Event,
    o: &rules::Occurrence,
    venue: Option<&repo::Venue>,
    tickets: &[repo::Ticket],
    s: &Settings,
    url: &str,
) -> String {
    let mode = match e.mode() {
        rules::Mode::InPerson => "OfflineEventAttendanceMode",
        rules::Mode::Online => "OnlineEventAttendanceMode",
        rules::Mode::Hybrid => "MixedEventAttendanceMode",
    };
    let status = match e.status() {
        rules::Status::Cancelled => "EventCancelled",
        rules::Status::Postponed => "EventPostponed",
        _ => "EventScheduled",
    };
    let mut loc: Vec<Value> = Vec::new();
    if e.mode != "online" {
        loc.push(json!({ "@type": "Place", "name": venue.map(|v| v.name.clone()).unwrap_or_else(|| e.location.clone()), "address": venue.map(|v| v.full_address()).unwrap_or_else(|| e.location.clone()) }));
    }
    if e.mode != "in_person" {
        loc.push(json!({ "@type": "VirtualLocation", "url": url }));
    }
    let offers: Vec<Value> = if e.registration == "tickets" {
        tickets.iter().map(|t| json!({ "@type": "Offer", "name": t.name, "price": format!("{}.{:02}", t.price_cents / 100, t.price_cents % 100), "priceCurrency": s.currency, "url": url })).collect()
    } else if e.registration == "rsvp" {
        vec![json!({ "@type": "Offer", "price": "0", "priceCurrency": s.currency, "url": url })]
    } else {
        Vec::new()
    };
    let mut v = json!({
        "@context": "https://schema.org", "@type": "Event", "name": e.title, "description": e.summary,
        "startDate": o.start.to_rfc3339(), "endDate": o.end.to_rfc3339(),
        "eventAttendanceMode": format!("https://schema.org/{mode}"), "eventStatus": format!("https://schema.org/{status}"),
        "location": if loc.len() == 1 { loc[0].clone() } else { json!(loc) },
        "organizer": { "@type": "Organization", "name": if e.organizer_name.is_empty() { state.settings.get_str("title").unwrap_or_default() } else { e.organizer_name.clone() }, "url": vuuut_core::url::absolute(&state.site_url(), "") },
    });
    if !e.image.is_empty() {
        v["image"] = json!([vuuut_core::url::absolute(&state.site_url(), &e.image)]);
    }
    if !offers.is_empty() {
        v["offers"] = json!(offers);
    }
    // `<`, `>` and `&` as JSON escapes: nothing a title holds can close the
    // element or start a nested one, and the JSON still means the same.
    format!(
        r#"<script type="application/ld+json">{}</script>"#,
        v.to_string().replace('<', "\\u003c").replace('>', "\\u003e").replace('&', "\\u0026")
    )
}

async fn render_event(
    state: &AppState,
    headers: HeaderMap,
    s: &Settings,
    e: &repo::Event,
    q: &HashMap<String, String>,
    error: Option<&str>,
    form: &HashMap<String, String>,
) -> Response {
    let zone = site_tz(state, s);
    let path = format!("{BASE}{}/", e.slug);
    let Some(o) = pick_session(e, zone, q.get("at")) else { return not_found(state, &path, headers).await };
    let tz = e.tz(zone);
    let c = Catalog::load(state).await;
    let tickets = c.tickets(e);
    let taken = repo::taken(&state.db, &e.id, o.start).await;
    let mut ej = repo::event_json(s, zone, e, &o, c.cal(e), c.venue(e), &tickets, taken.total, Utc::now());
    let venue = c.venue(e);
    let now = Utc::now();
    let upcoming: Vec<rules::Occurrence> = if e.is_series() {
        e.sessions(zone, now, now + Duration::days(rules::HORIZON_DAYS)).into_iter().take(12).collect()
    } else {
        Vec::new()
    };
    let base_url = link(&format!("/events/{}/", e.slug));
    let session_links: Vec<Value> = upcoming
        .iter()
        .map(|x| json!({ "when": rules::when_label(x.start, x.end, e.all_day != 0, tz), "url": format!("{base_url}?at={}", x.start.timestamp()), "current": x.start == o.start, "places_left": rules::places_left(e.capacity, c.taken(e, x)) }))
        .collect();
    let abs = vuuut_core::url::absolute(
        &state.site_url(),
        &format!("{base_url}{}", if e.is_series() { format!("?at={}", o.start.timestamp()) } else { String::new() }),
    );
    let place = venue.map(|v| format!("{}, {}", v.name, v.full_address())).unwrap_or_else(|| e.location.clone());
    let gcal = vuuut_core::calendars::google_calendar_url(
        o.start,
        o.end,
        e.all_day != 0,
        tz,
        &e.title,
        &format!("{}\n\n{abs}", e.summary),
        &place,
    );
    let outlook = vuuut_core::calendars::outlook_calendar_url(o.start, o.end, e.all_day != 0, &e.title, &abs, &place);
    let form_html = register_form(state, &headers, s, e, &o, &tickets, &taken, form).await;
    ej["description_html"] = json!(e.description_markup());
    ej["sessions"] = json!(session_links);
    ej["google_url"] = json!(gcal);
    ej["outlook_url"] = json!(outlook);
    ej["show_going"] = json!(s.show_attendees && taken.total > 0);
    ej["cancel_reason"] = json!(e.cancel_reason);
    let error_html = error.map(|m| format!(r#"<p class="ve-error" role="alert">{}</p>"#, esc(m))).unwrap_or_default();
    let ld = json_ld(state, e, &o, venue, &tickets, s, &abs);

    let templates = theme_templates(state, &["events/event"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("events".into(), events_json(s, zone, &c.cals));
        data.insert("event".into(), ej);
        data.insert("forms".into(), json!({ "register": format!("{error_html}{form_html}"), "json_ld": ld }));
        data.insert("error".into(), error.map(|m| json!(m)).unwrap_or(Value::Null));
        let title = if e.seo_title.is_empty() { e.title.clone() } else { e.seo_title.clone() };
        let desc = if e.seo_description.is_empty() { e.summary.clone() } else { e.seo_description.clone() };
        return render_virtual_page_as(
            state,
            &headers,
            &public(&path),
            &title,
            &desc,
            String::new(),
            (!e.image.is_empty()).then(|| e.image.clone()),
            false,
            &templates,
            data,
            &["events"],
        )
        .await;
    }

    let banner = match e.status() {
        rules::Status::Cancelled => format!(
            r#"<p class="ve-alert">This event has been cancelled.{}</p>"#,
            if e.cancel_reason.is_empty() { String::new() } else { format!(" {}", esc(&e.cancel_reason)) }
        ),
        rules::Status::Postponed => {
            r#"<p class="ve-alert">This event is postponed. New dates will be announced.</p>"#.to_string()
        }
        _ if o.end < now => r#"<p class="ve-alert ve-alert-soft">This event has taken place.</p>"#.to_string(),
        _ => String::new(),
    };
    let where_html = {
        let mut parts = Vec::new();
        if e.mode != "online" {
            if let Some(v) = venue {
                parts.push(format!(
                    r#"<div class="ve-fact"><span class="ve-fact-ic">⌖</span><div><a href="{vu}"><b>{n}</b></a><span>{a}</span>{map}</div></div>"#,
                    vu = link(&format!("/events/venue/{}/", v.slug)),
                    n = esc(&v.name),
                    a = esc(&v.full_address()),
                    map = if v.map().is_empty() { String::new() } else { format!(r#"<a class="ve-small-link" href="{}" target="_blank" rel="noopener">Open map ↗</a>"#, esc(&v.map())) },
                ));
            } else if !e.location.is_empty() {
                parts.push(format!(r#"<div class="ve-fact"><span class="ve-fact-ic">⌖</span><div><b>{}</b><a class="ve-small-link" href="{}" target="_blank" rel="noopener">Open map ↗</a></div></div>"#, esc(&e.location), esc(&vuuut_core::maps::search_url(&e.location))));
            }
        }
        if e.mode != "in_person" {
            parts.push(r#"<div class="ve-fact"><span class="ve-fact-ic">◎</span><div><b>Online</b><span>The joining link is sent to everyone registered.</span></div></div>"#.to_string());
        }
        parts.join("")
    };
    let sessions_html = if upcoming.len() > 1 {
        format!(
            r#"<div class="ve-sessions"><h3>Choose a date</h3><div class="ve-session-list">{}</div></div>"#,
            upcoming
                .iter()
                .map(|x| format!(
                    r#"<a class="ve-session{on}" href="{u}#register">{w}{left}</a>"#,
                    on = if x.start == o.start { " on" } else { "" },
                    u = format_args!("{base_url}?at={}", x.start.timestamp()),
                    w = esc(&rules::when_label(x.start, x.end, e.all_day != 0, tz)),
                    left = match rules::places_left(e.capacity, c.taken(e, x)) {
                        Some(0) => r#" <small>Full</small>"#.to_string(),
                        Some(n) if n <= 10 => format!(" <small>{n} left</small>"),
                        _ => String::new(),
                    },
                ))
                .collect::<String>()
        )
    } else {
        String::new()
    };
    let body = format!(
        r#"{assets}{ld}<div class="ve ve-event tint-{tint}"><nav class="ve-crumbs"><a href="{home}">← {t}</a>{cal}</nav>
{banner}<div class="ve-event-grid"><article class="ve-event-main">
{art}<header class="ve-event-head"><span class="ve-date ve-date-lg"><b>{day}</b><span>{mon}</span></span><div><h1>{title}</h1>{sum}</div></header>
<div class="ve-facts"><div class="ve-fact"><span class="ve-fact-ic">◷</span><div><b>{when}</b><span>{tzn}{repeats}</span>
<span class="ve-addcal"><a href="{ics}">Apple / Outlook (.ics)</a> · <a href="{gcal}" target="_blank" rel="noopener">Google</a> · <a href="{outlook}" target="_blank" rel="noopener">Outlook.com</a></span></div></div>{where_html}
{org}{going}</div>
<div class="ve-prose">{desc}</div></article>
<aside class="ve-event-side">{sessions_html}{error_html}{form_html}</aside></div></div>"#,
        assets = assets(),
        tint = esc(ej["tint"].as_str().unwrap_or("blue")),
        home = link(BASE),
        t = esc(&s.title),
        cal = c
            .cal(e)
            .filter(|x| x.public != 0)
            .map(|x| format!(
                r#" <span>·</span> <a href="{}">{}</a>"#,
                link(&format!("/events/calendar/{}/", x.slug)),
                esc(&x.name)
            ))
            .unwrap_or_default(),
        art = if e.image.is_empty() {
            String::new()
        } else {
            format!(r#"<figure class="ve-hero-art"><img src="{}" alt=""></figure>"#, esc(&e.image))
        },
        day = esc(ej["day"].as_str().unwrap_or("")),
        mon = esc(ej["month"].as_str().unwrap_or("")),
        title = esc(&e.title),
        sum =
            if e.summary.is_empty() { String::new() } else { format!(r#"<p class="ve-lede">{}</p>"#, esc(&e.summary)) },
        when = esc(&rules::when_label(o.start, o.end, e.all_day != 0, tz)),
        tzn = esc(&format!("Times in {}", tz.name().replace('_', " "))),
        repeats = e
            .recurrence()
            .map(|r| format!(" · {}", esc(&r.describe(e.start().with_timezone(&tz).date_naive()))))
            .unwrap_or_default(),
        ics = esc(ej["ics_url"].as_str().unwrap_or("")),
        gcal = esc(&gcal),
        outlook = esc(&outlook),
        org = if e.organizer_name.is_empty() {
            String::new()
        } else {
            format!(
                r#"<div class="ve-fact"><span class="ve-fact-ic">☺</span><div><span>Hosted by</span><b>{}</b></div></div>"#,
                esc(&e.organizer_name)
            )
        },
        going = if s.show_attendees && taken.total > 0 {
            format!(
                r#"<div class="ve-fact"><span class="ve-fact-ic">✓</span><div><b>{} going</b>{}</div></div>"#,
                taken.total,
                match rules::places_left(e.capacity, taken.total) {
                    Some(0) => " <span>Full</span>".to_string(),
                    Some(n) => format!("<span>{n} place{} left</span>", if n == 1 { "" } else { "s" }),
                    None => String::new(),
                }
            )
        } else {
            String::new()
        },
        desc = e.description_markup(),
    );
    let title = if e.seo_title.is_empty() { e.title.clone() } else { e.seo_title.clone() };
    let desc = if e.seo_description.is_empty() { e.summary.clone() } else { e.seo_description.clone() };
    render_virtual_page_as(
        state,
        &headers,
        &public(&path),
        &title,
        &desc,
        body,
        (!e.image.is_empty()).then(|| e.image.clone()),
        false,
        &[],
        serde_json::Map::new(),
        &["events"],
    )
    .await
}

async fn viewable(state: &AppState, slug: &str) -> Option<(Settings, repo::Event)> {
    let s = settings(state);
    if !s.enabled {
        return None;
    }
    let e = repo::event_by_slug(&state.db, &vuuut_core::directory::slugify(slug)).await.filter(|e| e.is_viewable())?;
    // An event filed in a staff-only calendar is not public at all.
    if let Some(cid) = &e.calendar_id {
        if repo::find_calendar(&state.db, cid).await.is_some_and(|c| c.public == 0) {
            return None;
        }
    }
    Some((s, e))
}

async fn event_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some((s, e)) = viewable(&state, &slug).await else {
        return not_found(&state, &format!("{BASE}{slug}/"), headers).await;
    };
    render_event(&state, headers, &s, &e, &q, None, &HashMap::new()).await
}

const PER_IP: vuuut_api::brute::Budget =
    vuuut_api::brute::Budget { free_retries: 10, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 };

async fn register(
    State(state): State<AppState>,
    vuuut_api::brute::ClientAddr(peer): vuuut_api::brute::ClientAddr,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let Some((s, e)) = viewable(&state, &slug).await else {
        return not_found(&state, &format!("{BASE}{slug}/"), headers).await;
    };
    if !same_origin(&state, &headers) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    let mut q = q.clone();
    if let Some(at) = form.get("at") {
        q.insert("at".into(), at.clone());
    }
    // A bot that fills the decoy, or a form sent in under two seconds, is
    // shown the page again with nothing saved.
    let started = form.get("t").and_then(|t| t.parse::<i64>().ok()).unwrap_or(0);
    let now_ms =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    if form.get("website_url").is_some_and(|v| !v.is_empty()) || now_ms - started < 2000 {
        return render_event(&state, headers, &s, &e, &q, Some("Please try again."), &form).await;
    }
    let ip = vuuut_api::brute::client_ip_for(&state, &headers, peer);
    if vuuut_api::brute::check(&state.db, &format!("events:{ip}"), &PER_IP).await.is_err() {
        return render_event(
            &state,
            headers,
            &s,
            &e,
            &q,
            Some("Too many sign-ups from here. Please wait a little."),
            &form,
        )
        .await;
    }
    let member = vuuut_api::members::current_member(&state, &headers).await;
    if e.visibility == "members" && member.is_none() {
        return render_event(&state, headers, &s, &e, &q, Some("Please sign in as a member to register."), &form).await;
    }
    let zone = site_tz(&state, &s);
    let Some(at) = form
        .get("at")
        .and_then(|a| a.parse::<i64>().ok())
        .and_then(|a| DateTime::<Utc>::from_timestamp(a, 0))
        .filter(|t| e.session_at(zone, *t).is_some())
    else {
        return render_event(&state, headers, &s, &e, &q, Some("Please choose a date."), &form).await;
    };
    let ticket_ids: Vec<String> = if e.registration == "tickets" {
        repo::tickets(&state.db, &e.id).await.into_iter().map(|t| t.id).collect()
    } else {
        Vec::new()
    };
    let input =
        match rules::RegistrationInput::from_form(&form, &e.questions(), &ticket_ids, s.require_phone, e.max_per_order)
        {
            Ok(i) => i,
            Err(m) => return render_event(&state, headers, &s, &e, &q, Some(&m), &form).await,
        };
    match vuuut_api::events::register(&state, &e, at, &input, member.as_ref().map(|m| m.id.as_str()), "site", false)
        .await
    {
        Ok(vuuut_api::events::Registered::Done(r)) => {
            Redirect::to(&format!("{}?new=1", link(&format!("{BASE}r/{}/", r.token)))).into_response()
        }
        Ok(vuuut_api::events::Registered::Pay(_, url)) => Redirect::to(&url).into_response(),
        Err(m) => render_event(&state, headers, &s, &e, &q, Some(&m), &form).await,
    }
}

async fn event_ics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some((s, e)) = viewable(&state, &slug).await else {
        return not_found(&state, &format!("{BASE}{slug}/event.ics"), headers).await;
    };
    let zone = site_tz(&state, &s);
    let Some(o) = pick_session(&e, zone, q.get("at")) else {
        return not_found(&state, &format!("{BASE}{slug}/event.ics"), headers).await;
    };
    let c = Catalog::load(&state).await;
    let mut ev = ics_events(&state, &s, &c, std::slice::from_ref(&e));
    ev.retain(|x| x.start == Some(o.start));
    if ev.is_empty() {
        let venue = c.venue(&e);
        ev.push(vuuut_core::calendars::IcsEvent {
            uid: format!("{}-{}@{}", e.id, o.start.timestamp(), host(&state)),
            start: Some(o.start),
            end: Some(o.end),
            all_day: e.all_day != 0,
            tz: Some(e.tz(zone)),
            summary: e.title.clone(),
            description: e.summary.clone(),
            location: venue.map(|v| v.full_address()).unwrap_or_else(|| e.location.clone()),
            ..Default::default()
        });
    }
    ics_response(vuuut_core::calendars::ics_calendar(&e.title, &ev), &e.slug, true)
}

// ---------------------------------------------------------------------------
// the attendee's registration
// ---------------------------------------------------------------------------

async fn by_token(state: &AppState, token: &str) -> Option<(Settings, repo::Registration, repo::Event)> {
    let s = settings(state);
    if !s.enabled || !rules::is_token(token) {
        return None;
    }
    let r = repo::registration_by_token(&state.db, token).await?;
    let e = repo::find_event(&state.db, &r.event_id).await?;
    Some((s, r, e))
}

fn can_cancel(s: &Settings, r: &repo::Registration) -> bool {
    matches!(r.status.as_str(), "confirmed" | "pending" | "waitlisted" | "awaiting_payment")
        && r.at() - Duration::hours(s.cancel_hours) > Utc::now()
}

async fn registration_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}r/{token}/");
    let Some((s, r, e)) = by_token(&state, &token).await else { return not_found(&state, &path, headers).await };
    let zone = site_tz(&state, &s);
    let tz = e.tz(zone);
    let start = r.at();
    let end = start + e.length();
    let venue = match &e.venue_id {
        Some(v) => repo::find_venue(&state.db, v).await,
        None => None,
    };
    let place =
        venue.as_ref().map(|v| format!("{}, {}", v.name, v.full_address())).unwrap_or_else(|| e.location.clone());
    let page_abs = vuuut_api::events::attendee_url(&state, &s, &r);
    let gcal = vuuut_core::calendars::google_calendar_url(
        start,
        end,
        e.all_day != 0,
        tz,
        &e.title,
        &format!("Reference {}\n{page_abs}", r.r#ref),
        &place,
    );
    let fresh = q.contains_key("new") || q.contains_key("paid");
    let (head, lede) = match (r.status.as_str(), e.status.as_str()) {
        (_, "cancelled") if r.status != "cancelled" => ("Event cancelled", "Sorry — this event has been cancelled."),
        ("confirmed", _) if fresh => ("You're going!", "A confirmation is on its way to your inbox."),
        ("confirmed", _) => ("You're going", "Everything you need, in one place."),
        ("pending", _) => ("Request received", "The organiser will confirm your place shortly and email you."),
        ("waitlisted", _) => {
            ("You're on the waitlist", "The event is full. If a place opens up, we'll email you straight away.")
        }
        ("awaiting_payment", _) => {
            ("Payment not finished", "Your places are held for a few minutes. Complete the payment to confirm them.")
        }
        ("cancelled", _) => ("Registration cancelled", "This registration is cancelled."),
        _ => ("Your registration", ""),
    };
    let cancellable = can_cancel(&s, &r) && e.status != "cancelled";
    let stripe = vuuut_api::ecom::stripe(&state).is_some();
    let can_pay = stripe
        && r.price_cents > 0
        && r.payment_status == "unpaid"
        && matches!(r.status.as_str(), "confirmed" | "pending" | "awaiting_payment")
        && start > Utc::now();
    let online =
        (e.mode != "in_person" && r.status == "confirmed" && !e.online_url.is_empty()).then(|| e.online_url.clone());
    let local = start.with_timezone(&tz);
    let rj = json!({
        "ref": r.r#ref, "status": r.status, "status_label": rules::RegStatus::from_key(&r.status).label(),
        "heading": head, "lede": lede, "new": fresh,
        "event": e.title, "event_url": link(&format!("/events/{}/", e.slug)), "image": if e.image.is_empty() { Value::Null } else { json!(e.image) },
        "when": rules::when_label(start, end, e.all_day != 0, tz), "timezone": tz.name(),
        "day": local.format("%-d").to_string(), "month": local.format("%b").to_string(), "weekday": local.format("%A").to_string(),
        "where": place, "online_url": online, "what": r.what(), "quantity": r.quantity,
        "name": r.name, "email": r.email,
        "total": if r.price_cents > 0 { json!(rules::format_price(r.price_cents, &s.currency)) } else { Value::Null },
        "paid": r.payment_status == "paid", "can_pay": can_pay,
        "checked_in": r.checked_in > 0,
        "ics_url": link(&format!("{BASE}r/{}/event.ics", r.token)), "google_url": gcal,
        "can_cancel": cancellable, "cancel_hours": s.cancel_hours, "events_url": link(BASE),
    });
    let cancel_form = if cancellable {
        format!(
            r#"<form method="post" action="{}" class="ve-cancel" data-confirm-cancel><button class="ve-btn ve-btn-ghost" type="submit">Cancel my registration</button></form>"#,
            link(&format!("{BASE}r/{}/cancel/", r.token))
        )
    } else {
        String::new()
    };
    let pay_form = if can_pay {
        format!(
            r#"<form method="post" action="{}"><button class="ve-btn" type="submit">Pay {} now</button></form>"#,
            link(&format!("{BASE}r/{}/pay/", r.token)),
            esc(&rules::format_price(r.price_cents, &s.currency))
        )
    } else {
        String::new()
    };
    let flash = q
        .get("ok")
        .or_else(|| q.get("error"))
        .map(|m| (q.contains_key("error"), m.chars().take(200).collect::<String>()));
    let templates = theme_templates(&state, &["events/registration"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("events".into(), events_json(&s, zone, &repo::calendars(&state.db).await));
        data.insert("registration".into(), rj);
        data.insert("forms".into(), json!({ "cancel": cancel_form, "pay": pay_form }));
        data.insert("flash".into(), flash.map(|(e, m)| json!({ "error": e, "message": m })).unwrap_or(Value::Null));
        return render_virtual_page_as(
            &state,
            &headers,
            &public(&path),
            head,
            "",
            String::new(),
            None,
            false,
            &templates,
            data,
            &["events"],
        )
        .await;
    }
    let body = format!(
        r#"{assets}<div class="ve ve-reg{celebrate}">{flash}<header class="ve-done"><span class="ve-done-ic">{ic}</span><h1>{head}</h1><p class="ve-lede">{lede}</p></header>
<section class="ve-pass{off}"><div class="ve-pass-top">{art}<div class="ve-pass-date"><b>{dom}</b><span>{mon}</span></div><div class="ve-pass-body"><h2><a href="{eu}">{title}</a></h2>
<p><b>{when}</b> <small>({tzn})</small></p><p>{place}</p>{online}</div></div>
<div class="ve-pass-tear"></div><div class="ve-pass-foot"><div><span>Name</span><b>{name}</b></div><div><span>Tickets</span><b>{what}</b></div>{total}<div><span>Reference</span><b class="ve-ref">{rf}</b></div><div><span>Status</span><b>{status}</b></div></div></section>
<div class="ve-actions">{pay_form}<a class="ve-btn{ghost}" href="{ics}">Add to calendar</a><a class="ve-btn ve-btn-ghost" href="{gcal}" target="_blank" rel="noopener">Google Calendar</a>{cancel_form}</div>
<p class="ve-note">{policy}</p></div>"#,
        assets = assets(),
        celebrate = if fresh && r.status == "confirmed" { " ve-new" } else { "" },
        flash = flash
            .as_ref()
            .map(|(e, m)| format!(
                r#"<p class="{}" role="status">{}</p>"#,
                if *e { "ve-error" } else { "ve-ok" },
                esc(m)
            ))
            .unwrap_or_default(),
        ic = match r.status.as_str() {
            "cancelled" => "✕",
            "waitlisted" | "pending" | "awaiting_payment" => "…",
            _ => "✓",
        },
        off = if r.status == "cancelled" || e.status == "cancelled" { " is-off" } else { "" },
        art = if e.image.is_empty() {
            String::new()
        } else {
            format!(r#"<img class="ve-pass-art" src="{}" alt="">"#, esc(&e.image))
        },
        dom = local.format("%-d"),
        mon = local.format("%b"),
        eu = link(&format!("/events/{}/", e.slug)),
        title = esc(&e.title),
        when = esc(&rules::when_label(start, end, e.all_day != 0, tz)),
        tzn = esc(tz.name()),
        place = esc(if e.mode == "online" { "Online" } else { place.as_str() }),
        online = online
            .as_ref()
            .map(|u| format!(
                r#"<p><a class="ve-small-link" href="{}" target="_blank" rel="noopener">Join online ↗</a></p>"#,
                esc(u)
            ))
            .unwrap_or_default(),
        name = esc(&r.name),
        what = esc(&r.what()),
        total = if r.price_cents > 0 {
            format!(
                r#"<div><span>Total</span><b>{}{}</b></div>"#,
                esc(&rules::format_price(r.price_cents, &s.currency)),
                if r.payment_status == "paid" { " · paid" } else { "" }
            )
        } else {
            String::new()
        },
        rf = esc(&r.r#ref),
        status = esc(rules::RegStatus::from_key(&r.status).label()),
        ghost = if can_pay { " ve-btn-ghost" } else { "" },
        ics = link(&format!("{BASE}r/{}/event.ics", r.token)),
        gcal = esc(&gcal),
        policy = if cancellable {
            if s.cancel_hours > 0 {
                format!("Can't make it? You can cancel here until {} hours before.", s.cancel_hours)
            } else {
                "Can't make it? You can cancel here any time before it starts.".into()
            }
        } else {
            String::new()
        },
    );
    render_virtual_page_as(
        &state,
        &headers,
        &public(&path),
        head,
        "",
        body,
        None,
        false,
        &[],
        serde_json::Map::new(),
        &["events"],
    )
    .await
}

async fn registration_cancel(State(state): State<AppState>, headers: HeaderMap, Path(token): Path<String>) -> Response {
    let path = format!("{BASE}r/{token}/");
    let Some((s, r, _)) = by_token(&state, &token).await else { return not_found(&state, &path, headers).await };
    if !same_origin(&state, &headers) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    if !can_cancel(&s, &r) {
        return back_to(&path, "error", "This registration can no longer be cancelled online.");
    }
    match vuuut_api::events::cancel_registration(&state, &r, true).await {
        Ok(()) => back_to(&path, "ok", "Your registration is cancelled. We've emailed you a note."),
        Err(m) => back_to(&path, "error", &m),
    }
}

async fn registration_pay(State(state): State<AppState>, headers: HeaderMap, Path(token): Path<String>) -> Response {
    let path = format!("{BASE}r/{token}/");
    let Some((_, r, e)) = by_token(&state, &token).await else { return not_found(&state, &path, headers).await };
    if !same_origin(&state, &headers) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    if r.payment_status != "unpaid" || r.price_cents <= 0 || r.status == "cancelled" || r.status == "waitlisted" {
        return back_to(&path, "error", "There is nothing to pay.");
    }
    match vuuut_api::events::start_payment(&state, &e, &r).await {
        Some(url) => Redirect::to(&url).into_response(),
        None => back_to(&path, "error", "Online payment is not available right now. You can pay at the event."),
    }
}

async fn registration_ics(State(state): State<AppState>, headers: HeaderMap, Path(token): Path<String>) -> Response {
    let path = format!("{BASE}r/{token}/event.ics");
    let Some((s, r, e)) = by_token(&state, &token).await else { return not_found(&state, &path, headers).await };
    let zone = site_tz(&state, &s);
    let venue = match &e.venue_id {
        Some(v) => repo::find_venue(&state.db, v).await,
        None => None,
    };
    let page = vuuut_api::events::attendee_url(&state, &s, &r);
    let online = if e.mode != "in_person" && r.status == "confirmed" && !e.online_url.is_empty() {
        format!("\nJoin: {}", e.online_url)
    } else {
        String::new()
    };
    let ev = vuuut_core::calendars::IcsEvent {
        uid: format!("{}@{}", r.r#ref, host(&state)),
        start: Some(r.at()),
        end: Some(r.at() + e.length()),
        all_day: e.all_day != 0,
        tz: Some(e.tz(zone)),
        summary: e.title.clone(),
        description: format!("Reference {} · {}{online}\n{page}", r.r#ref, r.what()),
        location: venue.map(|v| format!("{}, {}", v.name, v.full_address())).unwrap_or_else(|| {
            if e.mode == "online" {
                e.online_url.clone()
            } else {
                e.location.clone()
            }
        }),
        url: page,
        cancelled: r.status == "cancelled" || e.status == "cancelled",
        updated: None,
        alarm_minutes: Some(60),
    };
    ics_response(vuuut_core::calendars::ics_calendar(&e.title, &[ev]), &r.r#ref, true)
}

async fn paid(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}paid/{token}/");
    let Some((_, r, _)) = by_token(&state, &token).await else { return not_found(&state, &path, headers).await };
    let session = q.get("session").map(String::as_str).unwrap_or("");
    if vuuut_api::events::settle_payment(&state, &r, session).await {
        return Redirect::to(&format!("{}?paid=1", link(&format!("{BASE}r/{token}/")))).into_response();
    }
    back_to(
        &format!("{BASE}r/{token}/"),
        "error",
        "We could not confirm the payment yet. If you were charged, it will show here shortly.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forged_listing_filters_collapse_to_known_values() {
        let s = Settings::default();
        let today = NaiveDate::from_ymd_opt(2027, 1, 15).unwrap();
        let cals = vec![
            repo::Calendar { slug: "talks".into(), public: 1, ..Default::default() },
            repo::Calendar { slug: "staff".into(), public: 0, ..Default::default() },
        ];
        let q: HashMap<String, String> =
            [("view", "<script>"), ("month", "9999-99"), ("calendar", "staff"), ("q", "  hi\u{0} ")]
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect();
        let f = read_filter(&q, &s, today, &cals);
        assert_eq!(f.view, "list");
        assert_eq!(f.month, NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
        assert!(f.calendar.is_none(), "a staff-only calendar is not a public filter");
        assert_eq!(f.q, "hi");
        let q: HashMap<String, String> = [("calendar", "talks"), ("view", "month"), ("month", "2027-03")]
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
        let f = read_filter(&q, &s, today, &cals);
        assert_eq!((f.view, f.calendar.as_deref()), ("month", Some("talks")));
        assert_eq!(query_string(&f, "month", Some(f.month)), "?view=month&amp;month=2027-03&amp;calendar=talks");
    }

    #[test]
    fn a_card_escapes_what_an_editor_typed() {
        let v = json!({ "title": "<b>Gala</b>", "url": "/events/gala/", "tint": "red\"", "day": "5", "month": "Dec", "weekday_short": "Sat", "time": "7 pm", "end_time": "", "summary": "x", "location": "<i>", "price_label": "Free" });
        let html = session_card(&v, false);
        assert!(html.contains("&lt;b&gt;Gala&lt;/b&gt;") && !html.contains("<b>Gala"));
        assert!(html.contains("tint-red&quot;"));
    }
}
