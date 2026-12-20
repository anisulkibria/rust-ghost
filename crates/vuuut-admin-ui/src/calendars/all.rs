//! Tools → Calendars & Schedules → **All calendars** (`/vuuut/calendars/all/`):
//! one calendar that gathers everything dated on the site — every calendar's
//! own dates, the Events app's sessions and the Booking app's bookings — in a
//! month or a week view.
//!
//! It replaced the apps' own Calendar tabs (Events' month, Booking's week,
//! the Institute's academic calendar): their old addresses redirect here
//! with `?app=` set, so each still opens on its own things.
//!
//! Staff only, so a booking shows who booked; the public calendars never do
//! (`vuuut_front::calendars::app_items`). An app's things are shown only to
//! someone allowed to open that app.

use crate::*;
use chrono::{DateTime, Datelike, Duration, NaiveDate, Timelike, Utc};
use vuuut_db::repos::calendars as cal_repo;

const ALL: &str = "/vuuut/calendars/all/";

/// One thing on the calendar.
struct Slot {
    first: NaiveDate,
    last: NaiveDate,
    /// Minutes after midnight, for the week grid; `None` = all day / a date.
    from_min: Option<i64>,
    to_min: Option<i64>,
    time: String,
    title: String,
    sub: String,
    tint: String,
    href: String,
    status: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    All,
    Dates,
    Events,
    Booking,
    Institute,
}

impl Source {
    fn key(self) -> &'static str {
        match self {
            Source::All => "",
            Source::Dates => "dates",
            Source::Events => "events",
            Source::Booking => "booking",
            Source::Institute => "ims",
        }
    }
    fn parse(v: &str) -> Source {
        match v {
            "dates" => Source::Dates,
            "events" => Source::Events,
            "booking" => Source::Booking,
            "ims" => Source::Institute,
            _ => Source::All,
        }
    }
}

fn may_read(app: &str) -> bool {
    crate::permissions::viewer_grants().map(|g| g.tools.access(app).may_read()).unwrap_or(true)
}

pub(crate) async fn all_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match crate::reviews::guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let tz = vuuut_front::calendars::site_tz(&state);
    let today = Utc::now().with_timezone(&tz).date_naive();
    let week_view = q.get("view").map(String::as_str) == Some("week");
    let source = Source::parse(q.get("app").map(String::as_str).unwrap_or(""));
    let cals = cal_repo::list(&state.db).await.unwrap_or_default();
    let cal_filter = q.get("calendar").filter(|c| cals.iter().any(|x| &x.id == *c)).cloned();
    let staff_list = vuuut_db::repos::booking::staff(&state.db, false).await;
    let staff_filter = q.get("staff").filter(|v| staff_list.iter().any(|p| &p.id == *v)).cloned();
    let week_start: u32 = vuuut_api::events::settings(&state).week_start;

    // The days on screen.
    let (days, label, prev, next, anchor_key, anchor) = if week_view {
        let picked = q
            .get("week")
            .and_then(|w| NaiveDate::parse_from_str(w, "%Y-%m-%d").ok())
            .filter(|d| (d.year() - today.year()).abs() <= 10)
            .unwrap_or(today);
        let back = (picked.weekday().num_days_from_monday() as i64 + if week_start == 0 { 1 } else { 0 }) % 7;
        let first = picked - Duration::days(back);
        let days: Vec<NaiveDate> = (0..7).map(|i| first + Duration::days(i)).collect();
        let label = format!("{} – {}", first.format("%-d %b"), (first + Duration::days(6)).format("%-d %b %Y"));
        (
            days,
            label,
            first - Duration::days(7),
            first + Duration::days(7),
            "week",
            first.format("%Y-%m-%d").to_string(),
        )
    } else {
        let month = q
            .get("month")
            .and_then(|m| NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d").ok())
            .filter(|d| (d.year() - today.year()).abs() <= 10)
            .unwrap_or_else(|| today.with_day(1).unwrap_or(today));
        let days = vuuut_core::calendars::month_grid(month.year(), month.month(), week_start);
        (
            days,
            month.format("%B %Y").to_string(),
            month.checked_sub_months(chrono::Months::new(1)).unwrap_or(month),
            month.checked_add_months(chrono::Months::new(1)).unwrap_or(month),
            "month",
            month.format("%Y-%m").to_string(),
        )
    };
    let first = days.first().copied().unwrap_or(today);
    let last = days.last().copied().unwrap_or(today);
    let utc = |d: NaiveDate| vuuut_core::events::local_to_utc(tz, d.and_hms_opt(0, 0, 0).unwrap_or_default());
    let (from_utc, to_utc) = (utc(first), utc(last + Duration::days(1)));
    let minutes = |d: DateTime<Utc>| {
        let l = d.with_timezone(&tz);
        l.hour() as i64 * 60 + l.minute() as i64
    };

    let mut slots: Vec<Slot> = Vec::new();
    let wants = |s: Source| source == Source::All || source == s;

    // Every calendar's own dates (the Institute's academic calendar is one).
    if wants(Source::Dates) || wants(Source::Institute) {
        for c in &cals {
            let is_ims = c.app == "ims";
            if cal_filter.as_ref().is_some_and(|f| f != &c.id)
                || (source == Source::Institute && !is_ims)
                || (source == Source::Dates && is_ims)
            {
                continue;
            }
            if is_ims && !may_read("ims") {
                continue;
            }
            for i in cal_repo::items(&state.db, c, first, last, vuuut_front::calendars::site_tz(&state).name()).await {
                slots.push(Slot {
                    first: i.start,
                    last: i.end,
                    from_min: None,
                    to_min: None,
                    time: i.time.clone(),
                    title: i.title.clone(),
                    sub: c.name.clone(),
                    tint: c.tint.clone(),
                    href: format!("{}{}/?entry={}#cl-entry", crate::calendars::BASE, c.id, i.id),
                    status: String::new(),
                });
            }
        }
    }

    // The Events app's sessions.
    if wants(Source::Events) && may_read("events") {
        use vuuut_db::repos::events as ev;
        let events: Vec<ev::Event> = ev::events(&state.db, false)
            .await
            .into_iter()
            .filter(|e| cal_filter.as_ref().is_none_or(|c| e.calendar_id.as_deref() == Some(c.as_str())))
            .collect();
        for (e, o) in vuuut_api::events::sessions(&events, tz, from_utc, to_utc) {
            let etz = e.tz(tz);
            let start = o.start.with_timezone(&etz);
            let end = (o.end - Duration::seconds(1)).max(o.start).with_timezone(&etz);
            let cal = e.calendar_id.as_deref().and_then(|id| cals.iter().find(|c| c.id == id));
            let all_day = e.all_day != 0 || start.date_naive() != end.date_naive();
            slots.push(Slot {
                first: start.date_naive(),
                last: end.date_naive().max(start.date_naive()),
                from_min: (!all_day).then(|| minutes(o.start)),
                to_min: (!all_day).then(|| minutes(o.end).max(minutes(o.start) + 15)),
                time: if e.all_day != 0 { "All day".into() } else { vuuut_core::events::time_label(o.start, etz) },
                title: e.title.clone(),
                sub: cal.map(|c| c.name.clone()).unwrap_or_else(|| "Events".into()),
                tint: cal.map(|c| c.tint.clone()).unwrap_or_else(|| "red".into()),
                href: match &e.calendar_id {
                    Some(c) => format!("{}{}/?event={}#cl-entry", crate::calendars::BASE, c, e.id),
                    None => format!("/vuuut/events/{}/", e.id),
                },
                status: e.status.clone(),
            });
        }
    }

    // The Booking app's bookings — with who booked: this is the staff's view.
    if wants(Source::Booking) && may_read("booking") {
        use vuuut_db::repos::booking as bk;
        let services = bk::services(&state.db, false).await;
        let filed = cal_repo::booking_calendars(&state.db).await;
        let (rows, _) = bk::browse(
            &state.db,
            &bk::Query {
                from: Some(&bk::db_time(from_utc)),
                to: Some(&bk::db_time(to_utc)),
                staff_id: staff_filter.as_deref(),
                limit: 3000,
                ..Default::default()
            },
        )
        .await;
        for b in rows.iter().filter(|b| b.status != "cancelled") {
            if cal_filter.as_ref().is_some_and(|c| filed.get(&b.id) != Some(c)) {
                continue;
            }
            let svc = services.iter().find(|s| s.id == b.service_id);
            let who = b
                .staff_id
                .as_deref()
                .and_then(|id| staff_list.iter().find(|p| p.id == id))
                .map(|p| format!(" · {}", p.name))
                .unwrap_or_default();
            let start = b.start().with_timezone(&tz).date_naive();
            slots.push(Slot {
                first: start,
                last: start,
                from_min: Some(minutes(b.start())),
                to_min: Some(minutes(b.end()).max(minutes(b.start()) + 15)),
                time: vuuut_core::booking::time_label(b.start(), tz),
                title: b.name.clone(),
                sub: format!("{}{who}", svc.map(|s| s.name.as_str()).unwrap_or("Booking")),
                tint: svc.map(|s| s.tint.clone()).unwrap_or_else(|| "teal".into()),
                href: match filed.get(&b.id) {
                    Some(c) => format!("{}{}/?booking={}#cl-entry", crate::calendars::BASE, c, b.id),
                    None => format!("/vuuut/booking/bookings/{}/", b.id),
                },
                status: b.status.clone(),
            });
        }
    }
    slots.sort_by(|a, b| (a.first, a.from_min.is_some(), a.from_min).cmp(&(b.first, b.from_min.is_some(), b.from_min)));

    // Links that keep the filters.
    let link = |over: &[(&str, &str)]| {
        let mut params: Vec<(String, String)> = vec![];
        let mut put = |k: &str, v: String| {
            if !v.is_empty() {
                params.push((k.to_string(), v));
            }
        };
        let get =
            |k: &str, dflt: String| over.iter().find(|(key, _)| *key == k).map(|(_, v)| v.to_string()).unwrap_or(dflt);
        put("view", get("view", if week_view { "week".into() } else { String::new() }));
        put("app", get("app", source.key().to_string()));
        put("calendar", get("calendar", cal_filter.clone().unwrap_or_default()));
        put("staff", get("staff", staff_filter.clone().unwrap_or_default()));
        put(anchor_key, get(anchor_key, anchor.clone()));
        let qs: String = form_urlencoded::Serializer::new(String::new()).extend_pairs(params.iter()).finish();
        esc(&if qs.is_empty() { ALL.to_string() } else { format!("{ALL}?{qs}") })
    };
    let fmt_anchor =
        |d: NaiveDate| if week_view { d.format("%Y-%m-%d").to_string() } else { d.format("%Y-%m").to_string() };

    let sources: Vec<(Source, &str)> = [
        (Source::All, "Everything"),
        (Source::Dates, "Dates"),
        (Source::Events, "Events"),
        (Source::Booking, "Bookings"),
        (Source::Institute, "Institute"),
    ]
    .into_iter()
    .filter(|(s, _)| match s {
        Source::Events => may_read("events"),
        Source::Booking => may_read("booking"),
        Source::Institute => may_read("ims") && cals.iter().any(|c| c.app == "ims"),
        _ => true,
    })
    .collect();
    let source_segs: String = sources
        .iter()
        .map(|(s, l)| {
            format!(
                r#"<a class="seg{on}" href="{h}">{l}</a>"#,
                on = if *s == source { " on" } else { "" },
                h = link(&[("app", s.key()), ("staff", "")])
            )
        })
        .collect();
    let view_segs = format!(
        r#"<a class="seg{m}" href="{hm}">Month</a><a class="seg{w}" href="{hw}">Week</a>"#,
        m = if week_view { "" } else { " on" },
        w = if week_view { " on" } else { "" },
        hm = link(&[
            ("view", ""),
            ("week", ""),
            ("month", &first.max(today.with_day(1).unwrap_or(today)).format("%Y-%m").to_string())
        ]),
        hw = link(&[
            ("view", "week"),
            ("month", ""),
            ("week", &if week_view { anchor.clone() } else { today.format("%Y-%m-%d").to_string() })
        ]),
    );
    let legend: String = std::iter::once(format!(
        r#"<a class="chip{}" href="{}">All calendars</a>"#,
        if cal_filter.is_none() { " on" } else { "" },
        link(&[("calendar", "")])
    ))
    .chain(cals.iter().filter(|c| c.app != "ims" || may_read("ims")).map(|c| {
        format!(
            r#"<a class="chip ev-legend tint-{t}{on}" href="{h}"><i></i>{name}{p}</a>"#,
            t = esc(&c.tint),
            on = if cal_filter.as_deref() == Some(c.id.as_str()) { " on" } else { "" },
            h = link(&[("calendar", &c.id)]),
            name = esc(&c.name),
            p = if c.is_public() { "" } else { " · private" },
        )
    }))
    .collect();
    let staff_select = if source == Source::Booking && !staff_list.is_empty() {
        let opts: String = std::iter::once(r#"<option value="">Everyone</option>"#.to_string())
            .chain(staff_list.iter().map(|p| {
                format!(
                    r#"<option value="{id}"{s}>{n}</option>"#,
                    id = esc(&p.id),
                    s = if staff_filter.as_deref() == Some(p.id.as_str()) { " selected" } else { "" },
                    n = esc(&p.name)
                )
            }))
            .collect();
        format!(
            r#"<form method="get" action="{ALL}" class="bk-cal-filter" data-no-boost><input type="hidden" name="app" value="booking">{view}<input type="hidden" name="{ak}" value="{av}"><label class="field fixed" style="margin:0"><select name="staff" data-submit-on-change>{opts}</select><span>Staff</span>{SELECT_CARET}</label></form>"#,
            view = if week_view { r#"<input type="hidden" name="view" value="week">"# } else { "" },
            ak = anchor_key,
            av = esc(&anchor),
        )
    } else {
        String::new()
    };

    let chip = |s: &Slot| {
        format!(
            r#"<a class="ev-chip tint-{tint} st-{st}" href="{href}" title="{title} · {sub}"><i></i>{time}{title}</a>"#,
            tint = esc(&s.tint),
            st = esc(&s.status),
            href = esc(&s.href),
            title = esc(&s.title),
            sub = esc(&s.sub),
            time = if s.time.is_empty() { String::new() } else { format!("<b>{}</b> ", esc(&s.time)) },
        )
    };
    let grid = if week_view {
        // Hours: 8 to 18, widened to fit what is on.
        let timed: Vec<&Slot> = slots.iter().filter(|s| s.from_min.is_some()).collect();
        let first_hour = timed.iter().filter_map(|s| s.from_min).map(|m| m / 60).min().unwrap_or(8).min(8);
        let last_hour = timed.iter().filter_map(|s| s.to_min).map(|m| (m + 59) / 60).max().unwrap_or(18).clamp(18, 24);
        let span = ((last_hour - first_hour) * 60).max(60);
        let cols: String = days
            .iter()
            .map(|d| {
                let dated: String = slots.iter().filter(|s| s.from_min.is_none() && s.first <= *d && *d <= s.last).map(|s| chip(s)).collect();
                let day_slots: Vec<&Slot> = slots.iter().filter(|s| s.from_min.is_some() && s.first == *d).collect();
                let lanes = lanes(&day_slots);
                let items: String = day_slots
                    .iter()
                    .zip(lanes.iter())
                    .map(|(s, (lane, of))| {
                        let top = s.from_min.unwrap_or(0) - first_hour * 60;
                        let len = s.to_min.unwrap_or(0) - s.from_min.unwrap_or(0);
                        format!(
                            r#"<a class="bk-ev ca-ev{tight} tint-{tint} st-{st}" href="{href}" style="--top:{top:.3}%;--len:{len:.3}%;--lane:{lane};--lanes:{of}" title="{time} {title} · {sub}"><b>{head}</b><span>{sub}</span></a>"#,
                            // Side by side, the time is the row it sits on: lead with the name.
                            head = if *of > 1 { esc(&s.title) } else { format!("{} {}", esc(&s.time), esc(&s.title)) },
                            tight = if len < 45 || *of > 2 { " ca-tight" } else { "" },
                            tint = esc(&s.tint),
                            st = esc(&s.status),
                            href = esc(&s.href),
                            top = top as f64 * 100.0 / span as f64,
                            len = len.max(15) as f64 * 100.0 / span as f64,
                            title = esc(&s.title),
                            sub = esc(&s.sub),
                            time = esc(&s.time),
                        )
                    })
                    .collect();
                format!(
                    r#"<div class="bk-col{td}"><div class="bk-col-head"><span>{dow}</span><b>{dom}</b></div><div class="ca-dated">{dated}</div><div class="bk-col-body">{items}</div></div>"#,
                    td = if *d == today { " is-today" } else { "" },
                    dow = d.format("%a"),
                    dom = d.format("%-d"),
                )
            })
            .collect();
        let hours: String = (first_hour..last_hour)
            .map(|h| format!("<span>{}</span>", vuuut_core::directory::clock_label((h * 60) as u16)))
            .collect();
        format!(
            r#"<div class="card bk-cal ca-week rise" style="--i:4;--rows:{rows}"><div class="bk-hours" style="--rows:{rows}">{hours}</div><div class="bk-week" style="--rows:{rows}">{cols}</div></div>"#,
            rows = last_hour - first_hour,
        )
    } else {
        let heads: String = (0..7)
            .map(|i| {
                format!("<span>{}</span>", vuuut_core::events::WEEKDAYS[if week_start == 0 { (i + 6) % 7 } else { i }])
            })
            .collect();
        let month_no = days.get(10).map(|d| d.month()).unwrap_or(today.month());
        let cells: String = days
            .iter()
            .map(|d| {
                let on: Vec<&Slot> = slots.iter().filter(|s| s.first <= *d && *d <= s.last).collect();
                let more = on.len().saturating_sub(6);
                let chips: String = on.iter().take(6).map(|s| chip(s)).collect();
                format!(
                    r#"<div class="ev-cell{out}{td}"><a class="ev-dom" href="{wk}" title="This week">{dom}</a>{chips}{more}</div>"#,
                    out = if d.month() != month_no { " is-out" } else { "" },
                    td = if *d == today { " is-today" } else { "" },
                    wk = link(&[("view", "week"), ("month", ""), ("week", &d.format("%Y-%m-%d").to_string())]),
                    dom = d.day(),
                    more = if more > 0 { format!(r#"<a class="ca-more" href="{}">{more} more</a>"#, link(&[("view", "week"), ("month", ""), ("week", &d.format("%Y-%m-%d").to_string())])) } else { String::new() },
                )
            })
            .collect();
        format!(
            r#"<div class="card ev-month rise" style="--i:4"><div class="ev-grid-head">{heads}</div><div class="ev-grid">{cells}</div></div>"#
        )
    };

    let mut new_buttons = String::new();
    if may_read("events") && (source == Source::All || source == Source::Events) {
        new_buttons
            .push_str(&format!(r#"<a class="btn tonal" href="/vuuut/events/new/">{} New event</a>"#, svg("add")));
    }
    if may_read("booking") && (source == Source::All || source == Source::Booking) {
        new_buttons.push_str(&format!(
            r#"<a class="btn tonal" href="/vuuut/booking/bookings/new/">{} New booking</a>"#,
            svg("add")
        ));
    }
    let body = format!(
        r#"{head}{banner}
<nav class="seg-bar rise" style="--i:1" aria-label="Show">{source_segs}</nav>
<div class="ev-cal-head rise" style="--i:2"><a class="icon-btn" href="{p}" title="Previous" style="transform:rotate(180deg)">{chev}</a><h2>{label}</h2><a class="icon-btn" href="{nx}" title="Next">{chev}</a>
<a class="btn text small" href="{t}">Today</a><nav class="seg-bar ca-views" aria-label="View">{view_segs}</nav>{staff_select}</div>
<div class="ev-legend-row ca-legend rise" style="--i:3">{legend}</div>
{grid}
<p class="muted ev-hint">Times in {tz}. {count}. Drafts are dashed. Click anything to open it; click a day for its week.</p>"#,
        head = crate::tools::item_head(
            "calendars",
            crate::calendars::BASE,
            "All calendars",
            "Everything dated on the site in one calendar: every calendar's dates, events and bookings.",
            None,
            &new_buttons
        ),
        banner = flash_banner(&q),
        p = link(&[(anchor_key, &fmt_anchor(prev))]),
        nx = link(&[(anchor_key, &fmt_anchor(next))]),
        t = link(&[(anchor_key, &fmt_anchor(if week_view { today } else { today.with_day(1).unwrap_or(today) }))]),
        chev = svg("chevron"),
        label = esc(&label),
        tz = esc(tz.name()),
        count = match slots.len() {
            0 => "Nothing on".to_string(),
            1 => "1 thing on".to_string(),
            n => format!("{n} things on"),
        },
    );
    page_for_role(actor.role, "All calendars", "calendars", Some(&actor.user), &body, true).into_response()
}

/// Side by side where times overlap: for each slot (sorted by start), its
/// lane and how many lanes its cluster of overlapping slots needs.
fn lanes(day: &[&Slot]) -> Vec<(usize, usize)> {
    let mut out = vec![(0usize, 1usize); day.len()];
    let mut i = 0;
    while i < day.len() {
        // A cluster: everything that overlaps the running end.
        let mut end = day[i].to_min.unwrap_or(0);
        let mut j = i + 1;
        while j < day.len() && day[j].from_min.unwrap_or(0) < end {
            end = end.max(day[j].to_min.unwrap_or(0));
            j += 1;
        }
        let mut lane_ends: Vec<i64> = Vec::new();
        for k in i..j {
            let start = day[k].from_min.unwrap_or(0);
            let lane = match lane_ends.iter().position(|e| *e <= start) {
                Some(l) => l,
                None => {
                    lane_ends.push(0);
                    lane_ends.len() - 1
                }
            };
            lane_ends[lane] = day[k].to_min.unwrap_or(0);
            out[k].0 = lane;
        }
        for item in out.iter_mut().take(j).skip(i) {
            item.1 = lane_ends.len().max(1);
        }
        i = j;
    }
    out
}

/// `/vuuut/events/calendar/` — the Events app's month, now All calendars
/// showing events.
pub(crate) async fn from_events(Query(q): Query<HashMap<String, String>>) -> Response {
    let mut p: Vec<(&str, String)> = vec![("app", "events".into())];
    if let Some(m) = q.get("month") {
        p.push(("month", m.clone()));
    }
    if let Some(c) = q.get("calendar") {
        p.push(("calendar", c.clone()));
    }
    to_all(&p)
}

/// `/vuuut/booking/calendar/` — Booking's week, now All calendars' week
/// showing bookings.
pub(crate) async fn from_booking(Query(q): Query<HashMap<String, String>>) -> Response {
    let mut p: Vec<(&str, String)> = vec![("view", "week".into()), ("app", "booking".into())];
    if let Some(w) = q.get("week") {
        p.push(("week", w.clone()));
    }
    if let Some(s) = q.get("staff") {
        p.push(("staff", s.clone()));
    }
    to_all(&p)
}

fn to_all(p: &[(&str, String)]) -> Response {
    let qs: String =
        form_urlencoded::Serializer::new(String::new()).extend_pairs(p.iter().map(|(k, v)| (*k, v.as_str()))).finish();
    Redirect::permanent(&format!("{ALL}?{qs}")).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(from: i64, to: i64) -> Slot {
        let d = NaiveDate::from_ymd_opt(2030, 1, 1).unwrap();
        Slot {
            first: d,
            last: d,
            from_min: Some(from),
            to_min: Some(to),
            time: String::new(),
            title: String::new(),
            sub: String::new(),
            tint: String::new(),
            href: String::new(),
            status: String::new(),
        }
    }

    #[test]
    fn overlapping_times_sit_side_by_side() {
        let s = [slot(600, 660), slot(600, 630), slot(630, 690), slot(720, 750)];
        let refs: Vec<&Slot> = s.iter().collect();
        // 10:00–11:00 and 10:00–10:30 share the hour; 10:30 reuses the
        // second lane; 12:00 stands alone.
        assert_eq!(lanes(&refs), vec![(0, 2), (1, 2), (1, 2), (0, 1)]);
    }
}
