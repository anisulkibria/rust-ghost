//! Tools → Calendars: the public half.
//!
//! * A placeholder (`vuuut_core::calendars::placeholder`, left by the editor
//!   card, `{{calendar "slug"}}` and the builder widget) is swapped by
//!   [`expand_html`] for the calendar as it is now.
//! * `GET /calendars/{slug}/` — a public calendar's own page, inside the
//!   theme (`calendar-{slug}.hbs` → `calendar.hbs` → `page.hbs`).
//!   `?view=month|list&month=2027-01` choose what it shows.
//! * `GET /calendars/{slug}.ics` — its subscription feed.
//! * `GET /calendars/api/{slug}/?view=&month=&id=` — the block alone, which
//!   `assets/calendars.js` swaps in when a visitor changes month or view, so
//!   an embedded calendar moves without leaving its page.
//!
//! A calendar with "Show events" on draws the Events app's sessions beside
//! its own entries (`crate::events::calendar_items`).

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use chrono::{Datelike, Duration, NaiveDate, TimeZone};
use serde_json::json;
use std::collections::HashMap;
use std::sync::LazyLock;
use vuuut_api::AppState;
use vuuut_core::calendars::{self as rules, IcsEvent, Item, RenderOpts};
use vuuut_db::repos::calendars::{self as repo, Calendar};

static CSS: &str = include_str!("../assets/calendars.css");
static JS: &str = include_str!("../assets/calendars.js");

static PLACEHOLDER: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(rules::PLACEHOLDER_PATTERN).expect("pattern"));

fn version() -> &'static str {
    static V: LazyLock<String> = LazyLock::new(|| {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(CSS.as_bytes());
        h.update(JS.as_bytes());
        hex::encode(h.finalize())[..12].to_string()
    });
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/calendars/assets/{v}/calendars.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/calendars.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/calendars/assets/{v}/calendars.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/calendars.js"),
                )
                    .into_response()
            }),
        )
        .route("/calendars/api/{slug}/", get(fragment))
        .route("/calendars/{slug}/", get(page))
        .route("/calendars/{file}", get(feed))
}

async fn not_found(state: &AppState, headers: &HeaderMap, path: &str) -> Response {
    crate::render::error_page(state, StatusCode::NOT_FOUND, path, headers.clone()).await
}

pub fn asset_tags() -> String {
    format!(
        r#"<link rel="stylesheet" href="{css}"><script defer src="{js}"></script>"#,
        css = rules::esc(&vuuut_core::url::base(&format!("/calendars/assets/{}/calendars.css", version()))),
        js = rules::esc(&vuuut_core::url::base(&format!("/calendars/assets/{}/calendars.js", version()))),
    )
}

pub fn site_tz(state: &AppState) -> chrono_tz::Tz {
    crate::polls::site_tz(state)
}

pub fn today(state: &AppState) -> NaiveDate {
    chrono::Utc::now().with_timezone(&site_tz(state)).date_naive()
}

pub fn page_url(cal: &Calendar) -> String {
    vuuut_core::url::base(&format!("/calendars/{}/", cal.slug))
}

pub fn feed_url(state: &AppState, cal: &Calendar) -> String {
    format!("{}/calendars/{}.ics", state.site_url().trim_end_matches('/'), cal.slug)
}

/// Every occurrence a calendar shows in `from..=to`: its entries, and the
/// Events app's sessions when it is set to show them.
pub async fn items(state: &AppState, cal: &Calendar, from: NaiveDate, to: NaiveDate) -> Vec<Item> {
    let mut out = repo::items(&state.db, cal, from, to, site_tz(state).name()).await;
    let apps = app_items(state, cal, from, to).await;
    if !apps.is_empty() {
        out.extend(apps);
        out.sort_by(|a, b| {
            (a.start, !a.time.is_empty(), a.time.clone()).cmp(&(b.start, !b.time.is_empty(), b.time.clone()))
        });
    }
    out
}

/// What the apps put on a calendar in `from..=to`: the Events app's sessions
/// (all of them when the calendar is set to show them, otherwise those of
/// the events filed in it) and the bookings filed in it — the service and
/// the time only, never who booked.
pub async fn app_items(state: &AppState, cal: &Calendar, from: NaiveDate, to: NaiveDate) -> Vec<Item> {
    let mut out =
        crate::events::calendar_items(state, from, to, if cal.shows_events() { None } else { Some(cal.id.as_str()) })
            .await;
    let tz = site_tz(state);
    let a = to_utc(tz, from, None);
    let b = to_utc(tz, to + Duration::days(1), None);
    let db = |d: chrono::DateTime<chrono::Utc>| vuuut_db::repos::booking::db_time(d);
    for slot in repo::booked_slots(&state.db, &cal.id, &db(a), &db(b)).await {
        let (Some(s), Some(e)) = (
            vuuut_db::repos::booking::parse_time(&slot.starts_at),
            vuuut_db::repos::booking::parse_time(&slot.ends_at),
        ) else {
            continue;
        };
        let (s, e) = (s.with_timezone(&tz), e.with_timezone(&tz));
        let start = s.date_naive();
        out.push(Item {
            id: format!("booking-{}", slot.id),
            title: slot.service.clone(),
            kind: "booking".into(),
            tint: rules::kind_tint("booking").into(),
            start,
            end: (e - Duration::seconds(1)).date_naive().max(start),
            time: format!("{} – {}", rules::clock_label(s.time()), rules::clock_label(e.time())),
            location: String::new(),
            url: String::new(),
            summary: "Booked".into(),
            calendar: cal.name.clone(),
            calendar_slug: cal.slug.clone(),
            session: true,
        });
    }
    out
}

/// What lies ahead: from today, at most `limit`, within a year.
pub async fn upcoming(state: &AppState, cal: &Calendar, limit: usize) -> Vec<Item> {
    let t = today(state);
    let mut list = items(state, cal, t, t + Duration::days(366)).await;
    list.truncate(limit);
    list
}

fn month_of(q: Option<&String>, today: NaiveDate) -> NaiveDate {
    q.and_then(|m| NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d").ok())
        .filter(|d| (d.year() - today.year()).abs() <= 20)
        .unwrap_or_else(|| today.with_day(1).unwrap_or(today))
}

/// A calendar block as the site shows it now.
pub async fn render(
    state: &AppState,
    cal: &Calendar,
    view: &str,
    month: Option<NaiveDate>,
    dom_id: &str,
    title: bool,
) -> String {
    let view = if rules::is_view(view) {
        view
    } else if rules::is_view(&cal.default_view) {
        cal.default_view.as_str()
    } else {
        "month"
    };
    let t = today(state);
    let month = month.unwrap_or_else(|| t.with_day(1).unwrap_or(t));
    let list = match view {
        "month" => {
            let days = rules::month_grid(month.year(), month.month(), cal.week_start as u32);
            let (a, b) = (days.first().copied().unwrap_or(month), days.last().copied().unwrap_or(month));
            items(state, cal, a, b).await
        }
        "agenda" => upcoming(state, cal, 8).await,
        _ => {
            let mut l = items(state, cal, t, t + Duration::days(366)).await;
            l.truncate(200);
            l
        }
    };
    let page = page_url(cal);
    let feed = if cal.is_public() { feed_url(state, cal) } else { String::new() };
    rules::render(
        &RenderOpts {
            dom_id,
            name: &cal.name,
            slug: &cal.slug,
            tint: &cal.tint,
            view,
            week_start: cal.week_start as u32,
            month,
            today: t,
            page_url: &page,
            feed_url: &feed,
            title,
        },
        &list,
    )
}

/// Swap every calendar placeholder in `html` for its calendar.
pub async fn expand_html(state: &AppState, html: String) -> String {
    if !html.contains("kg-calendar-card") || !PLACEHOLDER.is_match(&html) {
        return html;
    }
    let found: Vec<(String, String)> =
        PLACEHOLDER.captures_iter(&html).map(|c| (c[1].to_string(), c[2].to_string())).collect();
    let mut rendered = Vec::with_capacity(found.len());
    for (n, (handle, view)) in found.iter().enumerate() {
        let out = match repo::find_by_handle(&state.db, handle).await.ok().flatten() {
            Some(cal) => {
                render(state, &cal, view, None, &format!("vcl-{}{}", vuuut_core::ids::random_hex(3), n + 1), false)
                    .await
            }
            None => String::new(),
        };
        rendered.push(out);
    }
    let mut assets_added = html.contains("/calendars/assets/");
    let mut i = 0usize;
    PLACEHOLDER
        .replace_all(&html, |_: &regex::Captures<'_>| {
            let out = rendered.get(i).cloned().unwrap_or_default();
            i += 1;
            if out.is_empty() || assets_added {
                return out;
            }
            assets_added = true;
            format!("{}{out}", asset_tags())
        })
        .into_owned()
}

/// The calendar as a theme's `calendar.hbs` sees it.
pub fn calendar_json(state: &AppState, cal: &Calendar) -> serde_json::Value {
    json!({
        "name": cal.name, "slug": cal.slug, "description": cal.description, "tint": cal.tint,
        "url": page_url(cal), "feed_url": if cal.is_public() { json!(feed_url(state, cal)) } else { serde_json::Value::Null },
    })
}

async fn page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("/calendars/{slug}/");
    let cal = match repo::find_by_handle(&state.db, &slug).await.ok().flatten() {
        Some(c) if c.is_public() && c.slug == slug => c,
        _ => return not_found(&state, &headers, &path).await,
    };
    let t = today(&state);
    let month = month_of(q.get("month"), t);
    let view = q
        .get("view")
        .map(String::as_str)
        .filter(|v| *v == "month" || *v == "list")
        .unwrap_or(cal.default_view.as_str());
    let view = if view == "agenda" { "list" } else { view };
    let block = format!("{}{}", asset_tags(), render(&state, &cal, view, Some(month), "vcl-page", false).await);
    let mut extra = serde_json::Map::new();
    extra.insert("calendar".into(), calendar_json(&state, &cal));
    let theme = state.theme.read().await.clone();
    let templates: Vec<String> = [format!("calendar-{}", cal.slug), "calendar".to_string()]
        .into_iter()
        .filter(|n| theme.has_template(n))
        .collect();
    crate::routes::render_virtual_page_as(
        &state,
        &headers,
        &path,
        &cal.name,
        &cal.description,
        block,
        None,
        true,
        &templates,
        extra,
        &["calendar"],
    )
    .await
}

async fn fragment(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(cal) = repo::find_by_handle(&state.db, &slug).await.ok().flatten() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let t = today(&state);
    let month = month_of(q.get("month"), t);
    let view = q.get("view").map(String::as_str).unwrap_or("");
    let id: String = q
        .get("id")
        .map(|i| i.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(40).collect())
        .unwrap_or_else(|| "vcl".into());
    let title = q.get("title").is_some_and(|v| v == "1");
    let html = render(&state, &cal, view, Some(month), &id, title).await;
    ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=60")], html)
        .into_response()
}

fn to_utc(tz: chrono_tz::Tz, d: NaiveDate, t: Option<chrono::NaiveTime>) -> chrono::DateTime<chrono::Utc> {
    let ndt = d.and_time(t.unwrap_or_default());
    tz.from_local_datetime(&ndt)
        .earliest()
        .map(|x| x.with_timezone(&chrono::Utc))
        .unwrap_or_else(|| chrono::Utc.from_utc_datetime(&ndt))
}

/// The iCalendar feed of a calendar's entries (and sessions) from three
/// months ago to a year ahead.
pub async fn ics(state: &AppState, cal: &Calendar) -> String {
    let tz = site_tz(state);
    let t = today(state);
    let host = state.site_url().split("://").nth(1).unwrap_or("vuuut").split('/').next().unwrap_or("vuuut").to_string();
    let mut out: Vec<IcsEvent> = Vec::new();
    for row in repo::entries(&state.db, &cal.id).await {
        let Some(e) = row.entry() else { continue };
        for start in e.occurrences(t - Duration::days(92), t + Duration::days(366)) {
            let last = start + Duration::days(e.days());
            let all_day = e.start_time.is_none();
            let (s, en) = if all_day {
                (to_utc(tz, start, None), to_utc(tz, last + Duration::days(1), None))
            } else {
                // A time written in its own zone is that zone's clock.
                let etz: chrono_tz::Tz = e.timezone.parse().unwrap_or(tz);
                let s = to_utc(etz, start, e.start_time);
                let en = match e.end_time {
                    Some(et) => to_utc(etz, last, Some(et)),
                    None => s + Duration::hours(1),
                };
                (s, en.max(s))
            };
            out.push(IcsEvent {
                uid: format!("{}-{}@{host}", e.id, start.format("%Y%m%d")),
                start: Some(s),
                end: Some(en),
                all_day,
                tz: Some(tz),
                summary: e.title.clone(),
                description: e.summary.clone(),
                location: e.location.clone(),
                url: if e.url.starts_with('/') {
                    vuuut_core::url::absolute(&state.site_url(), &vuuut_core::url::base(vuuut_core::url::strip(&e.url)))
                } else {
                    e.url.clone()
                },
                cancelled: false,
                updated: vuuut_core::dates::from_db_string(&row.updated_at),
                alarm_minutes: None,
            });
        }
    }
    {
        for i in app_items(state, cal, t - Duration::days(92), t + Duration::days(366)).await {
            out.push(IcsEvent {
                uid: format!("{}@{host}", i.id),
                start: Some(to_utc(tz, i.start, None)),
                end: Some(to_utc(tz, i.end + Duration::days(1), None)),
                all_day: true,
                tz: Some(tz),
                summary: if i.time.is_empty() { i.title.clone() } else { format!("{} ({})", i.title, i.time) },
                description: i.summary.clone(),
                location: i.location.clone(),
                url: i.url.clone(),
                ..IcsEvent::default()
            });
        }
    }
    let site = state.settings.get_str("title").unwrap_or_default();
    rules::ics_calendar(format!("{site} — {}", cal.name).trim_start_matches(" — "), &out)
}

/// A file name in ASCII, which is all a header can carry.
fn ics_name(slug: &str) -> String {
    Some(vuuut_core::directory::slugify_ascii(slug)).filter(|s| !s.is_empty()).unwrap_or_else(|| "calendar".into())
}

async fn feed(State(state): State<AppState>, headers: HeaderMap, Path(file): Path<String>) -> Response {
    let Some(slug) = file.strip_suffix(".ics").filter(|s| rules::is_handle(s)) else {
        return not_found(&state, &headers, &format!("/calendars/{file}")).await;
    };
    match repo::find_by_handle(&state.db, slug).await.ok().flatten() {
        Some(cal) if cal.is_public() && cal.slug == slug => (
            [
                (header::CONTENT_TYPE, "text/calendar; charset=utf-8".to_string()),
                (header::CONTENT_DISPOSITION, format!(r#"inline; filename="{}.ics""#, ics_name(slug))),
                (header::CACHE_CONTROL, "public, max-age=900".to_string()),
            ],
            ics(&state, &cal).await,
        )
            .into_response(),
        _ => not_found(&state, &headers, &format!("/calendars/{file}")).await,
    }
}
