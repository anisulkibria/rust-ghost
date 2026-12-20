//! Tools → Calendars & Schedules: the admin screens.
//!
//! Like tags: a calendar is made here or from an app's editor ("New
//! calendar…", [`crate::pick`]), and the apps file their entries in one —
//! an event, a booking, a booking service's default. What is filed shows on
//! the calendar (`vuuut_front::calendars::app_items`).
//!
//! The rules are [`vuuut_core::calendars`], the queries
//! [`vuuut_db::repos::calendars`], the public half `vuuut_front::calendars`
//! (the page at `/calendars/{slug}/`, the `.ics` feed, the embed).
//!
//! * **Calendars** (`/vuuut/calendars/`) — every calendar as a card.
//! * **A calendar** (`/vuuut/calendars/{id}/`) — its entries, an entry
//!   editor beside them, and a live preview of the public calendar.
//! * **Its settings** (`/vuuut/calendars/{id}/settings/`) — name, address,
//!   colour, view, the week's first day, whether the Events app's sessions
//!   join it, and whether it is public.
//!
//! An app's calendar (`app` set — the IMS's academic calendar since
//! migration 0079) is edited here like any other but cannot be deleted: the
//! app reads it.

use super::*;

/// Calendars & Schedules → All calendars.
pub(crate) mod all;
/// The apps' items (events, bookings) filed in a calendar.
pub(crate) mod apps;
use crate::reviews::{flash_to, guard, input, pairs, row, seg_tabs, select, switch, textarea, tile, usage_card};
use vuuut_core::calendars::{self as rules, CalendarInput, EntryInput};
use vuuut_db::repos::calendars::{self as repo, Calendar, EntryRow};

pub(crate) const BASE: &str = "/vuuut/calendars/";

fn screen(actor: &Actor, title: &str, body: String) -> Response {
    page_for_role(actor.role, title, "calendars", Some(&actor.user), &body, true).into_response()
}

fn is_id(v: &str) -> bool {
    vuuut_core::ids::is_objectid(v)
}

async fn load(state: &AppState, id: &str) -> Option<Calendar> {
    if !is_id(id) {
        return None;
    }
    repo::find(&state.db, id).await.ok().flatten()
}

fn tabs(cal: &Calendar, active: &str) -> String {
    seg_tabs(
        &cal.name,
        &[
            ("entries", "Entries", format!("{BASE}{}/", cal.id)),
            ("settings", "Settings", format!("{BASE}{}/settings/", cal.id)),
        ],
        active,
    )
}

fn app_label(app: &str) -> &'static str {
    match app {
        "ims" => "Institute",
        "events" => "Events",
        "booking" => "Booking",
        _ => "an app",
    }
}

// ---------------------------------------------------------------------------
// the list
// ---------------------------------------------------------------------------

pub(crate) async fn calendars_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let all = repo::list(&state.db).await.unwrap_or_default();
    let counts = repo::entry_counts(&state.db).await;
    let uses = repo::uses(&state.db).await;
    // `?app=`: the calendars an app files things in (Events' Calendars tab
    // leads here with `app=events`).
    let app = q.get("app").map(String::as_str).filter(|a| matches!(*a, "events" | "booking" | "ims")).unwrap_or("");
    let used_by = |c: &Calendar, app: &str| {
        let u = uses.get(&c.id).copied().unwrap_or_default();
        match app {
            "events" => u.events > 0 || c.shows_events(),
            "booking" => u.bookings + u.services > 0,
            "ims" => c.app == "ims",
            _ => true,
        }
    };
    let list: Vec<Calendar> = all.iter().filter(|c| used_by(c, app)).cloned().collect();
    let seg = |key: &str, label: &str| {
        let n = all.iter().filter(|c| used_by(c, key)).count();
        format!(
            r#"<a class="seg{on}" href="{BASE}{qs}">{label} <span class="muted">{n}</span></a>"#,
            on = if key == app { " on" } else { "" },
            qs = if key.is_empty() { String::new() } else { format!("?app={key}") },
        )
    };
    let segs = format!(
        r#"<nav class="seg-bar rise" style="--i:2" aria-label="Used by">{}{}{}{}</nav>"#,
        seg("", "All"),
        seg("events", "Events"),
        seg("booking", "Booking"),
        seg("ims", "Institute"),
    );
    let today = vuuut_front::calendars::today(&state);
    let mut cards = String::new();
    let mut coming = 0usize;
    for c in &list {
        let next = vuuut_front::calendars::upcoming(&state, c, 1).await;
        coming += vuuut_front::calendars::items(&state, c, today, today + chrono::Duration::days(30)).await.len();
        let n = counts.get(&c.id).copied().unwrap_or(0);
        cards.push_str(&format!(
            r#"<a class="card padded cl-card cl-t-{tint}" href="{BASE}{id}/"><span class="cl-swatch"></span><span class="cl-name">{name}</span>
<span class="cl-meta">{entries}{events}{app}</span><span class="cl-next">{next}</span><span class="cl-foot">{public}<code>{addr}</code></span></a>"#,
            tint = esc(&c.tint),
            id = esc(&c.id),
            name = esc(&c.name),
            entries = format_args!("{n} entr{}", if n == 1 { "y" } else { "ies" }),
            events = {
                let u = uses.get(&c.id).copied().unwrap_or_default();
                let mut parts = Vec::new();
                if c.shows_events() {
                    parts.push("every Events session".to_string());
                } else if u.events > 0 {
                    parts.push(format!("{} event{}", u.events, if u.events == 1 { "" } else { "s" }));
                }
                if u.bookings > 0 {
                    parts.push(format!("{} booking{}", u.bookings, if u.bookings == 1 { "" } else { "s" }));
                }
                if u.services > 0 {
                    parts.push(format!("{} service{}", u.services, if u.services == 1 { "" } else { "s" }));
                }
                if parts.is_empty() { String::new() } else { format!(" · {}", parts.join(", ")) }
            },
            app = if c.app.is_empty() { String::new() } else { format!(" · used by {}", app_label(&c.app)) },
            next = next.first().map(|i| format!("Next: {} — {}", esc(&rules::range_label(i.start, i.end)), esc(&i.title))).unwrap_or_else(|| "Nothing coming up".into()),
            public = if c.is_public() { r#"<span class="chip published">Public</span>"# } else { r#"<span class="chip draft">Private</span>"# },
            addr = esc(&vuuut_front::calendars::page_url(c)),
        ));
    }
    let new_card = format!(
        r#"<form class="card padded cl-new" method="post" action="{BASE}new/"><span class="cl-name">New calendar</span>{name}<small class="muted mp-eg">Holidays, Opening hours, Term dates…</small><button class="btn tonal" type="submit">{add} Create</button></form>"#,
        name = input("name", "Name", "", r#" required maxlength="120""#),
        add = svg("add"),
    );
    let public = list.iter().filter(|c| c.is_public()).count();
    let body = format!(
        r#"{head}{banner}<div class="dr-tiles rise" style="--i:2">{a}{b}{c}</div>{segs}<div class="cl-grid rise" style="--i:3">{cards}{new_card}</div>{usage}"#,
        head = crate::tools::tool_head("calendars", None, &format!(r#"<a class="btn" href="{BASE}all/">{} All calendars</a>"#, svg("calendar"))),
        banner = flash_banner(&q),
        a = tile("Calendars", &list.len().to_string(), &format!("{public} public"), "calendar", "blue"),
        b = tile("Entries", &counts.values().sum::<i64>().to_string(), "across every calendar", "list", "purple"),
        c = tile("Next 30 days", &coming.to_string(), "dates coming up", "event", "green"),
        usage = usage_card(&[
            ("Its own page", "Every public calendar has an address, a month / list / coming-up view and a subscribe button.", "/calendars/{slug}/".into()),
            ("In a post, page or the builder", "Type / in the editor and choose Calendar, or drag the Calendar widget.", String::new()),
            ("In a theme", "Draw one, or loop over its dates.", r#"{{calendar "holidays" view="list"}}  ·  {{#get "calendar_entries" filter="calendar:holidays" limit="5"}}…{{/get}}"#.into()),
            ("In the apps", "An event, a booking or a booking service is filed in a calendar from its editor — pick one, or choose New calendar… to make it there. What is filed shows on the calendar; bookings show the service and time only.", String::new()),
            ("Phones and Outlook", "The subscribe button gives webcal, Google, Outlook and a plain .ics feed, so changes reach everyone.", "/calendars/{slug}.ics".into()),
        ]),
    );
    screen(&actor, "Calendars & Schedules", body)
}

pub(crate) async fn calendar_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let mut form = f.clone();
    form.entry("public".into()).or_insert_with(|| "1".into());
    form.entry("default_view".into()).or_insert_with(|| "month".into());
    let i = match CalendarInput::from_form(&form) {
        Ok(i) => i,
        Err(e) => return flash_to(BASE, "error", &e),
    };
    match repo::create(&state.db, &i).await {
        Ok(id) => flash_to(&format!("{BASE}{id}/"), "ok", "Calendar created. Add its first dates."),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

// ---------------------------------------------------------------------------
// one calendar: entries + editor + preview
// ---------------------------------------------------------------------------

/// "6 dates · public at /calendars/term-dates/ · used by Institute".
fn cal_sub(cal: &Calendar, n: usize, u: repo::Uses) -> String {
    let mut parts = vec![format!("{n} date{}", if n == 1 { "" } else { "s" })];
    if u.events > 0 {
        parts.push(format!(
            r#"<a href="/vuuut/calendars/all/?calendar={}">{} event{}</a>"#,
            esc(&cal.id),
            u.events,
            if u.events == 1 { "" } else { "s" }
        ));
    }
    if u.bookings > 0 {
        parts.push(format!("{} booking{}", u.bookings, if u.bookings == 1 { "" } else { "s" }));
    }
    parts.push(if cal.is_public() {
        format!("public at <code>{}</code>", esc(&vuuut_front::calendars::page_url(cal)))
    } else {
        "private — staff only".into()
    });
    if !cal.app.is_empty() {
        parts.push(format!("used by {}", app_label(&cal.app)));
    }
    parts.join(" · ")
}

fn entry_when(e: &EntryRow) -> String {
    let Some(entry) = e.entry() else { return e.starts_on.clone() };
    let end = entry.ends_on.unwrap_or(entry.starts_on);
    let mut out = rules::range_label(entry.starts_on, end);
    if let Some(t) = entry.start_time {
        out.push_str(&format!(", {}", rules::clock_label(t)));
        if let Some(et) = entry.end_time {
            out.push_str(&format!("–{}", rules::clock_label(et)));
        }
    }
    if let Some(z) = Some(&e.timezone).filter(|z| !z.is_empty() && entry.start_time.is_some()) {
        out.push_str(&format!(" ({})", z.replace('_', " ")));
    }
    let rep = entry.repeat_label();
    if !rep.is_empty() {
        out.push_str(&format!(" · {}", rep.to_lowercase()));
    }
    out
}

fn entry_form(cal: &Calendar, e: &EntryRow, site_zone: &str) -> String {
    let action = format!("{BASE}{}/entries/", cal.id);
    let kinds: Vec<(String, String)> =
        rules::KINDS.iter().map(|(k, l, _)| ((*k).to_string(), (*l).to_string())).collect();
    let parsed = e.entry();
    let start = rules::date(&e.starts_on).unwrap_or_else(|| chrono::Utc::now().date_naive());
    // The same "When" as an event, so a date here is scheduled the way an
    // event in the Events app is.
    let when = crate::when::fields(&crate::when::When {
        start_date: start,
        start_time: e.start_time.clone(),
        end_date: rules::date(&e.ends_on).unwrap_or(start),
        end_time: e.end_time.clone(),
        all_day: e.start_time.is_empty(),
        timezone: &e.timezone,
        default_zone: site_zone,
        rule: parsed.as_ref().and_then(|p| p.rule()),
        exdates: &parsed.as_ref().map(|p| p.exdates.clone()).unwrap_or_default(),
        preview: String::new(),
        hint: "A repeating date shows on every day it falls on. Times keep their clock time across daylight saving; a time in another zone shows on the site's clock.",
    });
    format!(
        r#"<form id="cl-entry" method="post" action="{action}" class="card padded cl-entry"><input type="hidden" name="entry_id" value="{id}">
<div class="cl-entry-head"><b>{heading}</b>{cancel}</div>{title}{kind}
<div class="ec-sublabel">When</div>{when}
<div class="ec-sublabel">Details</div>{location}{url}{summary}<div class="cl-entry-actions"><button class="btn" type="submit">{save}</button></div></form>"#,
        id = esc(&e.id),
        heading = if e.id.is_empty() { "Add a date" } else { "Edit this date" },
        cancel = if e.id.is_empty() {
            String::new()
        } else {
            format!(r#"<a class="btn text small" href="{BASE}{}/">New date instead</a>"#, esc(&cal.id))
        },
        title = input("title", "Title", &e.title, r#" required maxlength="200""#),
        kind = select("kind", "Kind", &kinds, if e.kind.is_empty() { "event" } else { &e.kind }),
        location = input("location", "Where (optional)", &e.location, r#" maxlength="300""#),
        url = input("url", "Link (optional)", &e.url, r#" maxlength="500""#),
        summary = textarea("summary", "Details (optional)", &e.summary, 3, 2000),
        save = if e.id.is_empty() { "Add date" } else { "Save date" },
    )
}

pub(crate) async fn calendar_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(cal) = load(&state, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That calendar could not be found.");
    };
    let rows = repo::entries(&state.db, &cal.id).await;
    let today = vuuut_front::calendars::today(&state).format("%Y-%m-%d").to_string();
    let editing = q.get("entry").and_then(|eid| rows.iter().find(|r| &r.id == eid)).cloned();
    let blank = EntryRow {
        starts_on: q.get("on").filter(|d| rules::date(d).is_some()).cloned().unwrap_or_else(|| today.clone()),
        kind: "event".into(),
        recur: "none".into(),
        ..Default::default()
    };
    let (upcoming, past): (Vec<&EntryRow>, Vec<&EntryRow>) = rows.iter().partition(|r| {
        let last = if !r.recur_until.is_empty() {
            &r.recur_until
        } else if !r.ends_on.is_empty() {
            &r.ends_on
        } else {
            &r.starts_on
        };
        r.recur != "none" && r.recur_until.is_empty() || last.as_str() >= today.as_str()
    });
    let item = |r: &EntryRow| {
        let on = editing.as_ref().is_some_and(|e| e.id == r.id);
        format!(
            r#"<li class="cl-item{cls}"><span class="cl-dot cl-t-{tint}"></span><a href="{BASE}{cal}/?entry={id}#cl-entry"><b>{title}</b><small class="muted">{kind} · {when}{loc}</small></a><form method="post" action="{BASE}{cal}/entries/{id}/delete/" data-confirm="Delete this date|“{title}” is removed from the calendar."><button class="icon-btn" type="submit" title="Delete">{del}</button></form></li>"#,
            cls = if on { " on" } else { "" },
            tint = rules::kind_tint(&r.kind),
            cal = esc(&cal.id),
            id = esc(&r.id),
            title = esc(&r.title),
            kind = rules::kind_label(&r.kind),
            when = esc(&entry_when(r)),
            loc = if r.location.is_empty() { String::new() } else { format!(" · {}", esc(&r.location)) },
            del = svg("delete"),
        )
    };
    let list = if rows.is_empty() {
        r#"<div class="section">Its own dates <span class="muted">0</span></div><p class="muted cl-none">No dates of its own yet. Add one with the form.</p>"#.to_string()
    } else {
        format!(
            r#"<div class="section">Its own dates · coming up <span class="muted">{}</span></div><ul class="cl-items card">{}</ul>{}"#,
            upcoming.len(),
            if upcoming.is_empty() {
                r#"<li class="cl-item muted">Nothing ahead.</li>"#.to_string()
            } else {
                upcoming.iter().map(|r| item(r)).collect()
            },
            if past.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<details class="cl-past"><summary class="section">Past <span class="muted">{}</span></summary><ul class="cl-items card">{}</ul></details>"#,
                    past.len(),
                    past.iter().rev().map(|r| item(r)).collect::<String>()
                )
            },
        )
    };
    let view = if cal.is_public() {
        format!(
            r#"<a class="btn text" target="_blank" href="{}">{} View calendar</a>"#,
            esc(&vuuut_core::url::base(&vuuut_front::calendars::page_url(&cal))),
            svg("open")
        )
    } else {
        r#"<span class="chip draft">Private</span>"#.to_string()
    };
    let app_note = if cal.app.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="banner info rise" style="--i:2">{}<span class="msg">The {} app shows this calendar. Its dates are edited here.</span></div>"#,
            svg("info"),
            app_label(&cal.app)
        )
    };
    // What the apps filed here, edited in this page (`apps`).
    let on = q.get("event").or(q.get("booking")).cloned().unwrap_or_default();
    let apps_block = format!(
        r#"{}<div class="cl-app-add"><a class="btn text small" href="/vuuut/calendars/all/?calendar={}">{} See it all in one calendar</a></div>"#,
        apps::lists(&state, &cal, &on).await,
        esc(&cal.id),
        svg("calendar"),
    );
    let side = apps::panel(&state, &cal, &q).await;
    let kind_now = match (q.get("new").map(String::as_str), side.is_some(), editing.is_some()) {
        (Some("event"), _, _) => "event",
        (Some("booking"), _, _) => "booking",
        (_, true, _) | (_, _, true) => "",
        _ => "date",
    };
    let list = format!("{list}{apps_block}");
    let body = format!(
        r#"{head}{tabs}{banner}{app_note}<div class="cl-split rise" style="--i:3"><div>{list}</div><div>{form}<div class="section">Preview</div><div class="card cl-preview"><iframe src="{BASE}{id}/preview/" title="Preview" loading="lazy"></iframe></div></div></div>{script}"#,
        head = crate::tools::item_head(
            "calendars",
            BASE,
            &cal.name,
            &cal_sub(&cal, rows.len(), repo::uses(&state.db).await.get(&cal.id).copied().unwrap_or_default()),
            None,
            &view
        ),
        tabs = tabs(&cal, "entries"),
        banner = flash_banner(&q),
        form = format_args!(
            "{}{}",
            apps::kind_tabs(&cal, kind_now),
            side.unwrap_or_else(|| entry_form(
                &cal,
                editing.as_ref().unwrap_or(&blank),
                vuuut_front::calendars::site_tz(&state).name()
            ))
        ),
        id = esc(&cal.id),
        script = crate::when::SCRIPT,
    );
    screen(&actor, &cal.name, body)
}

pub(crate) async fn entry_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Response {
    let f: HashMap<String, String> = pairs.iter().cloned().collect();
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(cal) = load(&state, &id).await else {
        return flash_to(BASE, "error", "That calendar could not be found.");
    };
    let back = format!("{BASE}{}/", cal.id);
    let entry_id = f.get("entry_id").filter(|v| is_id(v)).cloned();
    if let Some(eid) = &entry_id {
        if !repo::entry(&state.db, eid).await.is_some_and(|e| e.calendar_id == cal.id) {
            return flash_to(&back, "error", "That date could not be found.");
        }
    }
    let i = match EntryInput::from_pairs(&pairs) {
        Ok(i) => i,
        Err(e) => {
            let again = entry_id.map(|e| format!("{back}?entry={e}#cl-entry")).unwrap_or(back);
            return flash_to(&again, "error", &e);
        }
    };
    match repo::save_entry(&state.db, entry_id.as_deref(), &cal.id, &i).await {
        Ok(_) => flash_to(&back, "ok", if entry_id.is_some() { "Date saved." } else { "Date added." }),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn entry_delete(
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
    let back = format!("{BASE}{}/", cal.id);
    if !is_id(&eid) || !repo::entry(&state.db, &eid).await.is_some_and(|e| e.calendar_id == cal.id) {
        return flash_to(&back, "error", "That date could not be found.");
    }
    match repo::delete_entry(&state.db, &eid).await {
        Ok(()) => flash_to(&back, "ok", "Date deleted."),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

/// The public calendar as a standalone document, for the preview frame.
/// Its arrows and tabs fetch `/calendars/api/{slug}/`, which answers only
/// for a public calendar; a private one previews its opening month.
pub(crate) async fn calendar_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let Some(cal) = load(&state, &id).await else { return (StatusCode::NOT_FOUND, "not found").into_response() };
    let html = vuuut_front::calendars::render(&state, &cal, &cal.default_view, None, "cl-preview", true).await;
    let accent = state.settings.get_str("accent_color").unwrap_or_else(|| "#3a5ccc".into());
    Html(format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Preview</title>
<style>:root{{--ghost-accent-color:{accent}}}body{{margin:0;padding:22px;font:16px/1.55 ui-sans-serif,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;color:#15171a;background:#fff}}</style>{assets}</head><body>{html}</body></html>"#,
        accent = esc(&accent),
        assets = vuuut_front::calendars::asset_tags(),
    ))
    .into_response()
}

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

pub(crate) async fn calendar_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(cal) = load(&state, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That calendar could not be found.");
    };
    let events_on = vuuut_core::events::Settings::read(|k| state.settings.get_str(k)).enabled;
    let danger = if cal.app.is_empty() {
        format!(
            r#"<div class="nb-danger"><form method="post" action="{BASE}{id}/delete/" data-confirm="Delete this calendar|“{name}” and all its dates are deleted. Events and bookings filed in it are kept, in no calendar. Pages that show it show nothing."><button class="btn tonal danger small" type="submit">{del} Delete calendar</button></form></div>"#,
            id = esc(&cal.id),
            name = esc(&cal.name),
            del = svg("delete"),
        )
    } else {
        format!(
            r#"<p class="muted cl-none">The {} app reads this calendar, so it can't be deleted.</p>"#,
            app_label(&cal.app)
        )
    };
    let body = format!(
        r#"{head}{tabs}{banner}<form id="cl-settings" method="post" action="{BASE}{id}/settings/" class="dr-split rise" style="--i:2">
<div><div class="card padded">{name}{slug}{desc}</div></div>
<div><div class="section">How it looks</div><div class="card padded">{tint}{view}{week}</div>
<div class="section">What it shows</div><div class="card rows">{public}{events}</div></div></form>{danger}"#,
        head = crate::tools::item_head(
            "calendars",
            BASE,
            &cal.name,
            &cal_sub(
                &cal,
                repo::entries(&state.db, &cal.id).await.len(),
                repo::uses(&state.db).await.get(&cal.id).copied().unwrap_or_default()
            ),
            Some("cl-settings"),
            ""
        ),
        tabs = tabs(&cal, "settings"),
        banner = flash_banner(&q),
        id = esc(&cal.id),
        name = input("name", "Name", &cal.name, r#" required maxlength="120""#),
        slug = input("slug", "Address — /calendars/…/", &cal.slug, r#" maxlength="80" pattern="[a-z0-9\-]*""#),
        desc = textarea("description", "Description (shown above it)", &cal.description, 3, 500),
        tint = select("tint", "Colour", &pairs(rules::TINTS), &cal.tint),
        view = select("default_view", "Opens on", &pairs(rules::VIEWS), &cal.default_view),
        week = select(
            "week_start",
            "Weeks start on",
            &[("1".into(), "Monday".into()), ("0".into(), "Sunday".into())],
            &cal.week_start.to_string()
        ),
        public = row(
            "globe",
            "green",
            "Public",
            "It has its own page and feed, and pages can show it. Off: staff only.",
            &switch("public", cal.is_public())
        ),
        events = if events_on || cal.shows_events() {
            row(
                "event",
                "blue",
                "Include Events sessions",
                "Every published session from the Events app shows here too, linked to its event.",
                &switch("events", cal.shows_events()),
            )
        } else {
            String::new()
        },
    );
    screen(&actor, &format!("{} settings", cal.name), body)
}

pub(crate) async fn calendar_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(cal) = load(&state, &id).await else {
        return flash_to(BASE, "error", "That calendar could not be found.");
    };
    let back = format!("{BASE}{}/settings/", cal.id);
    let i = match CalendarInput::from_form(&f) {
        Ok(i) => i,
        Err(e) => return flash_to(&back, "error", &e),
    };
    match repo::update(&state.db, &cal.id, &i).await {
        Ok(()) => flash_to(&back, "ok", "Saved."),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn calendar_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(cal) = load(&state, &id).await else {
        return flash_to(BASE, "error", "That calendar could not be found.");
    };
    match repo::delete(&state.db, &cal.id).await {
        Ok(true) => flash_to(BASE, "ok", "Calendar deleted."),
        Ok(false) => flash_to(
            &format!("{BASE}{}/settings/", cal.id),
            "error",
            "An app reads this calendar, so it can't be deleted.",
        ),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

pub(crate) async fn hub_state(state: &AppState) -> (bool, String) {
    let n = repo::list(&state.db).await.map(|l| l.len()).unwrap_or(0);
    (
        n > 0,
        match n {
            0 => "None yet".into(),
            1 => "1 calendar".into(),
            n => format!("{n} calendars"),
        },
    )
}

/// What the editor's Calendar card offers.
pub(crate) async fn editor_choices(state: &AppState) -> serde_json::Value {
    let counts = repo::entry_counts(&state.db).await;
    serde_json::Value::Array(
        repo::list(&state.db)
            .await
            .unwrap_or_default()
            .iter()
            .map(|c| serde_json::json!({"id": c.id, "name": c.name, "public": c.is_public(), "entries": counts.get(&c.id).copied().unwrap_or(0)}))
            .collect(),
    )
}
