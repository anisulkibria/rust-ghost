//! Calendars & Schedules: what the apps filed in a calendar, edited on the
//! calendar's own page — never a trip to the app.
//!
//! * **Events** (Events app) — listed one per event (a series is one row),
//!   opened in the page's side form with the same "When" panel as the Events
//!   editor; saved by [`event_save`] (title, summary, when — registrations
//!   move with it), made by [`event_create`], taken out of the calendar by
//!   [`event_unfile`] and deleted through the app's own delete.
//! * **Bookings** (Booking app) — the next three months, opened in the side
//!   form with the booking's time, person, customer and status; the form
//!   posts to Booking's own handlers with `?return_to=` (see
//!   `flash::return_to`), so availability checks and customer emails run as
//!   they do in the app, and the answer comes back here.
//!
//! Tickets, venue and description stay in the Events editor; payment and
//! the booking's history in Booking. The side form links there.

use crate::reviews::{flash_to, guard, input, select, textarea};
use crate::*;
use chrono::{Duration, TimeZone, Utc};
use vuuut_db::repos::booking as bk;
use vuuut_db::repos::calendars::Calendar;
use vuuut_db::repos::events as ev;

const BASE: &str = crate::calendars::BASE;

fn page(cal: &Calendar) -> String {
    format!("{BASE}{}/", cal.id)
}

fn enc(v: &str) -> String {
    form_urlencoded::byte_serialize(v.as_bytes()).collect()
}

/// The events this calendar holds: those filed in it, or every event when
/// it is set to show them all.
pub(crate) async fn events_of(state: &AppState, cal: &Calendar) -> Vec<ev::Event> {
    let site = crate::events::zone(state);
    let now = Utc::now();
    let mut list: Vec<ev::Event> = ev::events(&state.db, false)
        .await
        .into_iter()
        .filter(|e| cal.shows_events() || e.calendar_id.as_deref() == Some(cal.id.as_str()))
        .collect();
    // Coming up first (by next session), then the past, newest first.
    list.sort_by_key(|e| match e.next_session(site, now) {
        Some(o) => (0, o.start.timestamp()),
        None => (1, -e.start().timestamp()),
    });
    list
}

/// The left column's two lists. `on` is the item open in the side form.
pub(crate) async fn lists(state: &AppState, cal: &Calendar, on: &str) -> String {
    let site = crate::events::zone(state);
    let now = Utc::now();
    let events = events_of(state, cal).await;
    let ev_rows: String = events
        .iter()
        .take(60)
        .map(|e| {
            let tz = e.tz(site);
            let when = match e.next_session(site, now) {
                Some(o) => vuuut_core::events::when_label(o.start, o.end, e.all_day != 0, tz),
                None => format!("Ended · {}", vuuut_core::events::when_label(e.start(), e.end(), e.all_day != 0, tz)),
            };
            let rep = e.recurrence().map(|r| format!(" · {}", r.describe(e.start().with_timezone(&tz).date_naive()).to_lowercase())).unwrap_or_default();
            let status = if e.status == "published" { String::new() } else { format!(r#" <span class="chip draft">{}</span>"#, esc(vuuut_core::events::Status::from_key(&e.status).label())) };
            format!(
                r#"<li class="cl-item{cls}"><span class="cl-dot cl-t-blue"></span><a href="{BASE}{cal}/?event={id}#cl-entry"><b>{title}{status}</b><small class="muted">{when}{rep}</small></a></li>"#,
                cls = if on == e.id { " on" } else { "" },
                cal = esc(&cal.id),
                id = esc(&e.id),
                title = esc(&e.title),
                when = esc(&when),
                rep = esc(&rep),
            )
        })
        .collect();
    let bz = crate::booking::zone(state);
    let t0 = vuuut_front::calendars::today(state);
    let from = crate::events::zone(state)
        .from_local_datetime(&t0.and_hms_opt(0, 0, 0).unwrap_or_default())
        .earliest()
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(Utc::now);
    let slots = vuuut_db::repos::calendars::booked_slots(
        &state.db,
        &cal.id,
        &bk::db_time(from),
        &bk::db_time(from + Duration::days(92)),
    )
    .await;
    let bk_rows: String = slots
        .iter()
        .take(60)
        .filter_map(|s| {
            let st = bk::parse_time(&s.starts_at)?.with_timezone(&bz);
            let en = bk::parse_time(&s.ends_at)?.with_timezone(&bz);
            Some(format!(
                r#"<li class="cl-item{cls}"><span class="cl-dot cl-t-teal"></span><a href="{BASE}{cal}/?booking={id}#cl-entry"><b>{svc}</b><small class="muted">{day}, {a}–{b}</small></a></li>"#,
                cls = if on == s.id { " on" } else { "" },
                cal = esc(&cal.id),
                id = esc(&s.id),
                svc = esc(&s.service),
                day = st.format("%a %-d %b %Y"),
                a = vuuut_core::calendars::clock_label(st.time()),
                b = vuuut_core::calendars::clock_label(en.time()),
            ))
        })
        .collect();
    let none = |t: &str| format!(r#"<p class="muted cl-none">{t}</p>"#);
    format!(
        r#"<div class="section">Events <span class="muted">{ne}</span></div>{evs}<div class="section">Bookings · next three months <span class="muted">{nb}</span></div>{bks}"#,
        ne = events.len(),
        evs = if ev_rows.is_empty() {
            none(if cal.shows_events() {
                "No events yet. Add one with “Event” in the form."
            } else {
                "No events in this calendar. Add one with “Event” in the form, or choose this calendar in an event."
            })
        } else {
            format!(r#"<ul class="cl-items card">{ev_rows}</ul>"#)
        },
        nb = slots.len(),
        bks = if bk_rows.is_empty() {
            none("No bookings coming up. Add one with “Booking” in the form, or set a booking service to file its bookings here.")
        } else {
            format!(r#"<ul class="cl-items card">{bk_rows}</ul>"#)
        },
    )
}

/// "Add a date · an event · a booking": which new thing the side form makes.
pub(crate) fn kind_tabs(cal: &Calendar, now: &str) -> String {
    let t = |k: &str, label: &str, href: String| {
        format!(r#"<a class="seg{}" href="{}">{label}</a>"#, if k == now { " on" } else { "" }, esc(&href))
    };
    format!(
        r#"<nav class="seg-bar cl-kinds" aria-label="Add">{}{}{}</nav>"#,
        t("date", "Date", format!("{}#cl-entry", page(cal))),
        t("event", "Event", format!("{}?new=event#cl-entry", page(cal))),
        t("booking", "Booking", format!("{}?new=booking#cl-entry", page(cal))),
    )
}

/// The side form for `?event=` / `?booking=` / `?new=event|booking`; `None`
/// leaves the page's own date form.
pub(crate) async fn panel(state: &AppState, cal: &Calendar, q: &HashMap<String, String>) -> Option<String> {
    if let Some(id) = q.get("event").filter(|v| vuuut_core::ids::is_objectid(v)) {
        let e = ev::find_event(&state.db, id)
            .await
            .filter(|e| cal.shows_events() || e.calendar_id.as_deref() == Some(cal.id.as_str()))?;
        return Some(event_form(state, cal, Some(&e)));
    }
    if let Some(id) = q.get("booking").filter(|v| vuuut_core::ids::is_objectid(v)) {
        let b = bk::find_booking(&state.db, id).await?;
        return Some(booking_form(state, cal, Some(&b)).await);
    }
    match q.get("new").map(String::as_str) {
        Some("event") => Some(event_form(state, cal, None)),
        Some("booking") => Some(booking_form(state, cal, None).await),
        _ => None,
    }
}

fn event_form(state: &AppState, cal: &Calendar, e: Option<&ev::Event>) -> String {
    let hint = "One event, one or many sessions — the same “When” as in Events. Saving a new time moves the registrations with it.";
    let when = match e {
        Some(e) => crate::events::when_panel_of(state, e, hint),
        None => {
            let site = crate::events::zone(state);
            let day = Utc::now().with_timezone(&site).date_naive() + Duration::days(1);
            crate::when::fields(&crate::when::When {
                start_date: day,
                start_time: "18:00".into(),
                end_date: day,
                end_time: "20:00".into(),
                all_day: false,
                timezone: "",
                default_zone: site.name(),
                rule: None,
                exdates: &[],
                preview: String::new(),
                hint,
            })
        }
    };
    match e {
        Some(e) => {
            let filed_here = e.calendar_id.as_deref() == Some(cal.id.as_str());
            let unfile = if filed_here {
                format!(
                    r#"<form method="post" action="{BASE}{cal}/events/{id}/unfile/" data-confirm="Take it out of this calendar?|“{title}” stays in Events, in no calendar."><button class="btn text small" type="submit">{ic} Take out of this calendar</button></form>"#,
                    cal = esc(&cal.id),
                    id = esc(&e.id),
                    title = esc(&e.title),
                    ic = svg("close")
                )
            } else {
                String::new()
            };
            let delete = format!(
                r#"<form method="post" action="/vuuut/events/{id}/delete/?return_to={ret}" data-confirm="Delete this event?|“{title}”, its sessions and sign-ups are deleted from Events."><button class="btn text small danger" type="submit">{ic} Delete event</button></form>"#,
                id = esc(&e.id),
                ret = enc(&page(cal)),
                title = esc(&e.title),
                ic = svg("delete"),
            );
            format!(
                r#"<form id="cl-entry" method="post" action="{BASE}{cal}/events/{id}/" class="card padded cl-entry"><div class="cl-entry-head"><b>Edit this event</b><a class="btn text small" href="{BASE}{cal}/">New date instead</a></div>
<p class="muted ec-hint cl-from">From Events · {status}. Tickets, venue, description and sign-ups: <a href="/vuuut/events/{id}/">the full editor</a> · <a href="/vuuut/events/{id}/attendees/">attendees</a>.</p>
{title}{summary}<div class="ec-sublabel">When</div>{when}{notify}
<div class="cl-entry-actions"><button class="btn" type="submit">Save event</button></div></form><div class="cl-app-add cl-danger">{unfile}{delete}</div>"#,
                cal = esc(&cal.id),
                id = esc(&e.id),
                status = esc(vuuut_core::events::Status::from_key(&e.status).label()),
                title = input("title", "Title", &e.title, r#" required maxlength="200""#),
                summary = textarea("summary", "Summary (optional)", &e.summary, 2, 300),
                notify = if e.status == "published" {
                    r#"<label class="ec-check"><input type="checkbox" name="notify_change" value="1"> Email people signed up if the time changes</label>"#
                } else {
                    ""
                },
            )
        }
        None => format!(
            r#"<form id="cl-entry" method="post" action="{BASE}{cal}/events/new/" class="card padded cl-entry"><div class="cl-entry-head"><b>New event in this calendar</b></div>
<p class="muted ec-hint cl-from">Made in Events and filed here. Add tickets, a venue or a description in <a href="/vuuut/events/">Events</a> after, if it needs them.</p>
{title}{summary}<div class="ec-sublabel">When</div>{when}<div class="wf-two">{reg}{status}</div>
<div class="cl-entry-actions"><button class="btn" type="submit">Add event</button></div></form>"#,
            cal = esc(&cal.id),
            title = input("title", "Title", "", r#" required maxlength="200""#),
            summary = textarea("summary", "Summary (optional)", "", 2, 300),
            reg = select(
                "registration",
                "Sign-up",
                &[("none".into(), "No sign-up — just list it".into()), ("rsvp".into(), "Free RSVP".into())],
                "none"
            ),
            status = select(
                "status",
                "Status",
                &[("published".into(), "Published".into()), ("draft".into(), "Draft".into())],
                "published"
            ),
        ),
    }
}

async fn booking_form(state: &AppState, cal: &Calendar, b: Option<&bk::Booking>) -> String {
    let tz = crate::booking::zone(state);
    let staff = bk::staff(&state.db, true).await;
    let staff_opts: Vec<(String, String)> = std::iter::once((String::new(), "Anyone free".to_string()))
        .chain(staff.iter().map(|p| (p.id.clone(), p.name.clone())))
        .collect();
    let ret = enc(&format!("{}{}", page(cal), b.map(|b| format!("?booking={}#cl-entry", b.id)).unwrap_or_default()));
    let hidden_cal = |current: &str| format!(r#"<input type="hidden" name="calendar_id" value="{}">"#, esc(current));
    match b {
        Some(b) => {
            let local = b.start().with_timezone(&tz);
            let svc = bk::find_service(&state.db, &b.service_id).await.map(|s| s.name).unwrap_or_default();
            let filed = vuuut_db::repos::calendars::booking_calendar(&state.db, &b.id).await;
            let statuses: Vec<(String, String)> =
                vuuut_core::booking::Status::ALL.iter().map(|s| (s.key().to_string(), s.label().to_string())).collect();
            let pay: Vec<(String, String)> =
                [("none", "Nothing to pay"), ("unpaid", "Not paid yet"), ("paid", "Paid"), ("refunded", "Refunded")]
                    .iter()
                    .map(|(k, l)| (k.to_string(), l.to_string()))
                    .collect();
            format!(
                r#"<form id="cl-entry" method="post" action="/vuuut/booking/bookings/{id}/?return_to={ret}" class="card padded cl-entry">{cal_field}<div class="cl-entry-head"><b>{svc}</b><a class="btn text small" href="{BASE}{cal}/">New date instead</a></div>
<p class="muted ec-hint cl-from">From Booking · ref {r}. Payment, answers and history: <a href="/vuuut/booking/bookings/{id}/">the full booking</a>.</p>
<div class="ec-sublabel">When & with whom</div><div class="wf-two"><label class="field fixed"><input type="date" name="date" value="{date}" required><span>Date</span></label><label class="field fixed"><input type="time" name="time" value="{time}" step="300" required><span>Start ({tzn})</span></label></div>{with}
<div class="ec-sublabel">Customer</div><div class="wf-two">{name}{email}</div>{phone}{notes}
<div class="ec-sublabel">Status</div><div class="wf-two">{status}{pay}</div>{note}
<label class="ec-check"><input type="checkbox" name="notify" value="1" checked> Email the customer about changes</label>
<div class="cl-entry-actions"><button class="btn" type="submit">Save booking</button></div></form>
<div class="cl-app-add cl-danger"><form method="post" action="/vuuut/booking/bookings/{id}/delete/?return_to={home}" data-confirm="Delete this booking?|It is removed from Booking for good. To keep a record, set it to Cancelled instead."><button class="btn text small danger" type="submit">{del} Delete booking</button></form></div>"#,
                id = esc(&b.id),
                cal = esc(&cal.id),
                cal_field = hidden_cal(&filed),
                home = enc(&page(cal)),
                svc = esc(&svc),
                r = esc(&b.r#ref),
                date = local.format("%Y-%m-%d"),
                time = local.format("%H:%M"),
                tzn = esc(tz.name()),
                with = select("staff_id", "With", &staff_opts, b.staff_id.as_deref().unwrap_or("")),
                name = input("name", "Name", &b.name, r#" required maxlength="120""#),
                email = input("email", "Email", &b.email, r#" type="email" required maxlength="191""#),
                phone = input("phone", "Phone", &b.phone, r#" maxlength="40""#),
                notes = textarea("notes", "Customer's notes", &b.notes, 2, 2000),
                status = select("status", "Status", &statuses, &b.status),
                pay = select("payment_status", "Payment", &pay, &b.payment_status),
                note = textarea("internal_note", "Private note (staff only)", &b.internal_note, 2, 4000),
                del = svg("delete"),
            )
        }
        None => {
            let services = bk::services(&state.db, false).await;
            let svc_opts: Vec<(String, String)> = services.iter().map(|s| (s.id.clone(), s.name.clone())).collect();
            let day = Utc::now().with_timezone(&tz).date_naive() + Duration::days(1);
            format!(
                r#"<form id="cl-entry" method="post" action="/vuuut/booking/bookings/new/?return_to={ret}" class="card padded cl-entry">{cal_field}<div class="cl-entry-head"><b>New booking in this calendar</b></div>
<p class="muted ec-hint cl-from">Made in Booking and filed here; the times staff are free are checked as for any booking, and the customer is emailed a confirmation.</p>
{svc}<div class="wf-two"><label class="field fixed"><input type="date" name="date" value="{day}" required><span>Date</span></label><label class="field fixed"><input type="time" name="time" value="10:00" step="300" required><span>Start ({tzn})</span></label></div>
<div class="wf-two">{with}<label class="field"><input type="number" name="seats" value="1" min="1" max="20" placeholder=" "><span>Places</span></label></div>
<div class="ec-sublabel">Customer</div><div class="wf-two">{name}{email}</div>{phone}{notes}
<div class="cl-entry-actions"><button class="btn" type="submit">Add booking</button></div></form>"#,
                ret = enc(&page(cal)),
                cal_field = hidden_cal(&cal.id),
                svc = if svc_opts.is_empty() {
                    r#"<p class="muted">Add a service in Booking first.</p>"#.to_string()
                } else {
                    select("service_id", "Service", &svc_opts, "")
                },
                tzn = esc(tz.name()),
                with = select("staff_id", "With", &staff_opts, ""),
                name = input("name", "Name", "", r#" required maxlength="120""#),
                email = input("email", "Email", "", r#" type="email" required maxlength="191""#),
                phone = input("phone", "Phone", "", r#" maxlength="40""#),
                notes = textarea("notes", "Notes", "", 2, 2000),
            )
        }
    }
}

async fn load(state: &AppState, id: &str) -> Option<Calendar> {
    if !vuuut_core::ids::is_objectid(id) {
        return None;
    }
    vuuut_db::repos::calendars::find(&state.db, id).await.ok().flatten()
}

/// POST `/vuuut/calendars/{id}/events/{event}/`.
pub(crate) async fn event_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, eid)): Path<(String, String)>,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(cal) = load(&state, &id).await else {
        return flash_to(BASE, "error", "That calendar could not be found.");
    };
    let back = format!("{}?event={eid}#cl-entry", page(&cal));
    if !vuuut_core::ids::is_objectid(&eid) || !events_of(&state, &cal).await.iter().any(|e| e.id == eid) {
        return flash_to(&page(&cal), "error", "That event is not in this calendar.");
    }
    match crate::events::reschedule(&state, &eid, &pairs).await {
        Ok(m) => flash_to(&back, "ok", &m),
        Err(m) => flash_to(&back, "error", &m),
    }
}

/// POST `/vuuut/calendars/{id}/events/new/` — an event made here, filed here.
pub(crate) async fn event_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(cal) = load(&state, &id).await else {
        return flash_to(BASE, "error", "That calendar could not be found.");
    };
    let again = format!("{}?new=event#cl-entry", page(&cal));
    let keep = [
        "title",
        "summary",
        "status",
        "registration",
        "start_date",
        "start_time",
        "end_date",
        "end_time",
        "all_day",
        "timezone",
        "repeat",
        "repeat_interval",
        "repeat_days",
        "repeat_end",
        "repeat_until",
        "repeat_count",
        "exdates",
    ];
    let mut read: Vec<(String, String)> = pairs.into_iter().filter(|(k, _)| keep.contains(&k.as_str())).collect();
    read.retain(|(k, v)| k != "registration" || matches!(v.as_str(), "none" | "rsvp"));
    read.push(("calendar_id".into(), cal.id.clone()));
    let cal_id = cal.id.clone();
    let input = match vuuut_core::events::EventInput::from_form(&read, crate::events::zone(&state), |kind, v| {
        kind == "calendar" && v == cal_id
    }) {
        Ok(i) => i,
        Err(m) => return flash_to(&again, "error", &m),
    };
    match ev::save_event(&state.db, None, &input).await {
        Ok(new_id) => {
            flash_to(&format!("{}?event={new_id}#cl-entry", page(&cal)), "ok", "Event added to this calendar.")
        }
        Err(e) => {
            tracing::error!("calendars: adding an event failed: {}", e.message());
            flash_to(&again, "error", "The event could not be added.")
        }
    }
}

/// POST `/vuuut/calendars/{id}/events/{event}/unfile/`.
pub(crate) async fn event_unfile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, eid)): Path<(String, String)>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(cal) = load(&state, &id).await else {
        return flash_to(BASE, "error", "That calendar could not be found.");
    };
    let filed = vuuut_core::ids::is_objectid(&eid)
        && ev::find_event(&state.db, &eid).await.is_some_and(|e| e.calendar_id.as_deref() == Some(cal.id.as_str()));
    if !filed {
        return flash_to(&page(&cal), "error", "That event is not in this calendar.");
    }
    match ev::unfile(&state.db, &eid).await {
        Ok(()) => flash_to(&page(&cal), "ok", "Taken out of this calendar. It is still in Events."),
        Err(e) => flash_to(&page(&cal), "error", &e.message()),
    }
}
