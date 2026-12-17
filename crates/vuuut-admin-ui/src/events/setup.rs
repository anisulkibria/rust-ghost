//! Calendars, venues and the tool's settings.
//!
//! * **Calendars** — what events are filed in, each with a colour and a
//!   subscribe feed; a staff-only calendar keeps its events off the site.
//! * **Venues** — saved places with an address, a map link and notes.
//! * **Settings** (Administrator) — whether the events page is public and
//!   where, its default view, time zone and currency, reminders, the
//!   cancellation window, notices and terms.

use super::editor::{check, select};
use super::*;
use vuuut_core::events as ev;

const CALS: &str = "/vuuut/events/calendars/";
const VENUES: &str = "/vuuut/events/venues/";
const SETTINGS: &str = "/vuuut/events/settings/";

fn tints() -> Vec<(String, String)> {
    ev::TINTS.iter().map(|t| (t.to_string(), t[..1].to_uppercase() + &t[1..])).collect()
}

// ---------------------------------------------------------------------------
// calendars
// ---------------------------------------------------------------------------

pub(crate) async fn calendars_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = events_settings(&state);
    let cals = repo::calendars(&state.db).await;
    let events = repo::events(&state.db, false).await;
    let site = state.site_url();
    let rows: String = cals
        .iter()
        .map(|c| {
            let n = events.iter().filter(|e| e.calendar_id.as_deref() == Some(c.id.as_str())).count();
            let feed = vuuut_core::url::absolute(&site, &public_href(&s, &format!("/events/calendar/{}/feed.ics", c.slug)));
            format!(
                r#"<details class="dr-cat"><summary><span class="ic tint-{tint}">{ic}</span><b>{name}</b><span class="muted">{n}{priv_}</span>{chev}</summary>
<form method="post" action="{CALS}{id}/" class="dr-cat-form"><div class="ec-grid2"><label class="field"><input name="name" value="{name}" required maxlength="120" placeholder=" "><span>Name</span></label>{tints}</div>
<label class="field"><input name="description" value="{desc}" maxlength="400" placeholder=" "><span>Description (shown on its page)</span></label>
{public}
<p class="muted ec-hint">Page <a href="{page}" target="_blank" rel="noopener">{page_path}</a> · subscribe feed <code class="ev-mono">{feed}</code></p>
<div class="dr-cat-actions"><button class="btn tonal small danger" type="submit" form="del-{id}">Delete</button><a class="btn text small" href="/vuuut/events/new/?calendar={id}">{add} Event in this calendar</a><button class="btn small" type="submit">Save</button></div></form>
<form method="post" action="{CALS}{id}/delete/" id="del-{id}" data-confirm="Delete {name}?|Its events stay, without a calendar."></form></details>"#,
                tint = esc(&c.tint),
                ic = svg("event"),
                name = esc(&c.name),
                n = countable(n as i64, "event"),
                priv_ = if c.public == 0 { " · staff only" } else { "" },
                chev = svg("chevron"),
                id = esc(&c.id),
                tints = select("tint", "Colour", &tints(), &c.tint),
                desc = esc(&c.description),
                public = check("public", "1", "Public — list its events on the site and offer its feed", c.public != 0),
                page = public_href(&s, &format!("/events/calendar/{}/", c.slug)),
                page_path = esc(&s.paths.public_path(&format!("/events/calendar/{}/", c.slug))),
                feed = esc(&feed),
                add = svg("add"),
            )
        })
        .collect();
    page_for_role(
        actor.role,
        "Calendars",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}<p class="muted dr-lead" style="margin-top:16px">Calendars group events — Workshops, Talks, Community — each with its own colour, page and feed people can subscribe to. A staff-only calendar is for planning: its events never appear on the site.</p>
<div class="dr-split dr-split-even rise" style="--i:3"><div class="card padded">{list}</div>
<form class="card padded" method="post" action="{CALS}"><h2 class="ec-card-title" style="margin-top:0"><span class="ic tint-red">{ic}</span>New calendar</h2><div class="ec-grid2"><label class="field"><input name="name" required maxlength="120" placeholder=" "><span>Name</span></label>{new_tint}</div>
<label class="field"><input name="description" maxlength="400" placeholder=" "><span>Description</span></label>{public}<div style="display:flex;justify-content:flex-end"><button class="btn" type="submit">{add} Add calendar</button></div></form></div>"#,
            head = crate::tools::tool_head_back("events", BASE, None, ""),
            tabs = tabs_for(&state, "calendars", &actor).await,
            banner = flash_banner(&q),
            list = if cals.is_empty() { r#"<p class="muted" style="margin:0">No calendars yet. Events without one still show on the main events page.</p>"#.to_string() } else { rows },
            ic = svg("event"),
            new_tint = select("tint", "Colour", &tints(), "blue"),
            public = check("public", "1", "Public", true),
            add = svg("add"),
        ),
        true,
    )
    .into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct CalendarForm {
    name: String,
    tint: String,
    description: String,
    public: String,
}

async fn save_calendar(state: &AppState, id: Option<&str>, f: &CalendarForm) -> Response {
    let name = vuuut_core::directory::clean(&f.name, 120);
    if name.is_empty() {
        return flash_to(CALS, "error", "A calendar needs a name.");
    }
    let tint = if ev::TINTS.contains(&f.tint.as_str()) { f.tint.as_str() } else { "blue" };
    let order = match id {
        Some(id) => repo::find_calendar(&state.db, id).await.map(|c| c.sort_order).unwrap_or(0),
        None => repo::calendars(&state.db).await.len() as i64,
    };
    let slug = vuuut_core::directory::slugify(&name);
    match repo::save_calendar(&state.db, id, &name, &slug, &vuuut_core::directory::clean(&f.description, 400), tint, f.public == "1", order).await {
        Ok(_) => flash_to(CALS, "ok", &format!("{name} saved.")),
        Err(_) => flash_to(CALS, "error", "That could not be saved."),
    }
}

pub(crate) async fn calendar_create(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<CalendarForm>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    save_calendar(&state, None, &f).await
}

pub(crate) async fn calendar_save(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>, Form(f): Form<CalendarForm>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || repo::find_calendar(&state.db, &id).await.is_none() {
        return flash_to(CALS, "error", "That calendar could not be found.");
    }
    save_calendar(&state, Some(&id), &f).await
}

pub(crate) async fn calendar_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(CALS, "error", "That calendar could not be found.");
    }
    match repo::delete_calendar(&state.db, &id).await {
        Ok(()) => flash_to(CALS, "ok", "Calendar deleted."),
        Err(_) => flash_to(CALS, "error", "That could not be deleted."),
    }
}

// ---------------------------------------------------------------------------
// venues
// ---------------------------------------------------------------------------

pub(crate) async fn venues_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = events_settings(&state);
    let venues = repo::venues(&state.db).await;
    let events = repo::events(&state.db, false).await;
    let editing = q.get("edit").and_then(|id| venues.iter().find(|v| &v.id == id));
    let rows: String = venues
        .iter()
        .map(|v| {
            let n = events.iter().filter(|e| e.venue_id.as_deref() == Some(v.id.as_str())).count();
            format!(
                r#"<div class="row dr-listing"><span class="ic tint-blue">{ic}</span><div class="body"><span class="title"><a href="{VENUES}?edit={id}">{name}</a></span>
<span class="detail">{addr}{cap} · {n}</span></div><div class="trailing dr-actions"><a class="btn text small" href="{page}" target="_blank" rel="noopener">{open}</a><a class="icon-btn" href="{VENUES}?edit={id}" title="Edit">{edit}</a></div></div>"#,
                ic = svg("place"),
                id = esc(&v.id),
                name = esc(&v.name),
                addr = esc(&if v.full_address().is_empty() { "No address".to_string() } else { v.full_address() }),
                cap = if v.capacity > 0 { format!(" · holds {}", v.capacity) } else { String::new() },
                n = countable(n as i64, "event"),
                page = public_href(&s, &format!("/events/venue/{}/", v.slug)),
                open = svg("open"),
                edit = svg("edit"),
            )
        })
        .collect();
    let val = |f: fn(&repo::Venue) -> &str| esc(editing.map(f).unwrap_or(""));
    let form = format!(
        r#"<form class="card padded" method="post" action="{action}"><h2 class="ec-card-title" style="margin-top:0"><span class="ic tint-blue">{ic}</span>{heading}</h2>
<label class="field"><input name="name" value="{name}" required maxlength="160" placeholder=" "><span>Name</span></label>
<label class="field"><input name="address" value="{address}" maxlength="300" placeholder=" "><span>Street address</span></label>
<div class="ec-grid2"><label class="field"><input name="city" value="{city}" maxlength="120" placeholder=" "><span>Town or city</span></label><label class="field"><input name="country" value="{country}" maxlength="120" placeholder=" "><span>Country</span></label></div>
<div class="ec-grid2"><label class="field"><input name="capacity" type="number" min="0" value="{cap}" placeholder=" "><span>Holds (people, optional)</span></label><label class="field"><input name="website" type="url" value="{website}" maxlength="500" placeholder=" "><span>Website</span></label></div>
<div class="ec-grid2"><label class="field"><input name="latitude" value="{lat}" inputmode="decimal" maxlength="24" placeholder=" "><span>Latitude (for the map)</span></label><label class="field"><input name="longitude" value="{lng}" inputmode="decimal" maxlength="24" placeholder=" "><span>Longitude</span></label></div>
<p class="muted ec-hint" style="margin-top:-4px">With both, the venue's page shows a map from Tools → Maps. Find them by right-clicking the place on openstreetmap.org.</p>
<label class="field"><input name="map_url" type="url" value="{map}" maxlength="500" placeholder=" "><span>Map link (blank: directions from the pin or the address)</span></label>
<label class="field"><textarea name="notes" rows="3" maxlength="4000" placeholder=" ">{notes}</textarea><span>Getting there — parking, entrance, accessibility</span></label>
<div style="display:flex;justify-content:space-between">{del}<span>{cancel}<button class="btn" type="submit">{check_ic} {save}</button></span></div></form>{del_form}"#,
        action = editing.map(|v| format!("{VENUES}{}/", esc(&v.id))).unwrap_or_else(|| VENUES.to_string()),
        ic = svg("place"),
        heading = if editing.is_some() { "Edit venue" } else { "New venue" },
        name = val(|v| &v.name),
        address = val(|v| &v.address),
        city = val(|v| &v.city),
        country = val(|v| &v.country),
        cap = editing.filter(|v| v.capacity > 0).map(|v| v.capacity.to_string()).unwrap_or_default(),
        website = val(|v| &v.website),
        map = val(|v| &v.map_url),
        lat = val(|v| &v.latitude),
        lng = val(|v| &v.longitude),
        notes = val(|v| &v.notes),
        del = if editing.is_some() { format!(r#"<button class="btn text danger small" type="submit" form="ev-venue-del">{} Delete</button>"#, svg("delete")) } else { "<span></span>".into() },
        cancel = if editing.is_some() { format!(r#"<a class="btn text" href="{VENUES}">Cancel</a>"#) } else { String::new() },
        check_ic = svg("check"),
        save = if editing.is_some() { "Save" } else { "Add venue" },
        del_form = editing.map(|v| format!(r#"<form method="post" action="{VENUES}{}/delete/" id="ev-venue-del" data-confirm="Delete {}?|Its events keep their dates; their place is cleared."></form>"#, esc(&v.id), esc(&v.name))).unwrap_or_default(),
    );
    page_for_role(
        actor.role,
        "Venues",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}<p class="muted dr-lead" style="margin-top:16px">Save the places you use, once — each gets a page on the site listing what's on there, with a map link.</p>
<div class="dr-split rise" style="--i:3"><div>{list}</div><div>{form}</div></div>"#,
            head = crate::tools::tool_head_back("events", BASE, None, ""),
            tabs = tabs_for(&state, "venues", &actor).await,
            banner = flash_banner(&q),
            list = if rows.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">No venues yet.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{rows}</div>"#) },
        ),
        true,
    )
    .into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct VenueForm {
    name: String,
    address: String,
    city: String,
    country: String,
    map_url: String,
    website: String,
    capacity: String,
    notes: String,
    latitude: String,
    longitude: String,
}

fn venue_input(f: &VenueForm) -> Result<repo::VenueInput, String> {
    let c = vuuut_core::directory::clean;
    let name = c(&f.name, 160);
    if name.chars().count() < 2 {
        return Err("Give the venue a name.".into());
    }
    let map_url = vuuut_core::directory::safe_url(&f.map_url).ok_or("The map link must be an http(s) address.")?;
    let website = vuuut_core::directory::safe_url(&f.website).ok_or("The website must be an http(s) address.")?;
    let (latitude, longitude) = match (f.latitude.trim(), f.longitude.trim()) {
        ("", "") => (String::new(), String::new()),
        (a, b) => match vuuut_core::maps::coords(a, b) {
            Some((la, ln)) => (vuuut_core::maps::fmt_coord(la), vuuut_core::maps::fmt_coord(ln)),
            None => return Err("The map position needs a latitude (-90 to 90) and a longitude (-180 to 180).".into()),
        },
    };
    Ok(repo::VenueInput {
        latitude,
        longitude,
        slug: vuuut_core::directory::slugify(&name),
        name,
        address: c(&f.address, 300),
        city: c(&f.city, 120),
        country: c(&f.country, 120),
        map_url,
        website,
        capacity: f.capacity.trim().parse::<i64>().unwrap_or(0).clamp(0, 1_000_000),
        notes: vuuut_core::directory::clean_text(&f.notes, 4000),
    })
}

pub(crate) async fn venue_create(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<VenueForm>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let input = match venue_input(&f) {
        Ok(i) => i,
        Err(m) => return flash_to(VENUES, "error", &m),
    };
    match repo::save_venue(&state.db, None, &input).await {
        Ok(_) => flash_to(VENUES, "ok", &format!("{} added.", input.name)),
        Err(_) => flash_to(VENUES, "error", "That could not be saved."),
    }
}

pub(crate) async fn venue_save(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>, Form(f): Form<VenueForm>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{VENUES}?edit={id}");
    if !vuuut_core::ids::is_objectid(&id) || repo::find_venue(&state.db, &id).await.is_none() {
        return flash_to(VENUES, "error", "That venue could not be found.");
    }
    let input = match venue_input(&f) {
        Ok(i) => i,
        Err(m) => return flash_to(&back, "error", &m),
    };
    match repo::save_venue(&state.db, Some(&id), &input).await {
        Ok(_) => flash_to(VENUES, "ok", "Venue saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn venue_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(VENUES, "error", "That venue could not be found.");
    }
    match repo::delete_venue(&state.db, &id).await {
        Ok(()) => flash_to(VENUES, "ok", "Venue deleted."),
        Err(_) => flash_to(VENUES, "error", "That could not be deleted."),
    }
}

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

fn switch(name: &str, on: bool) -> String {
    format!(r#"<label class="switch"><input type="checkbox" name="{name}" value="1"{c}><span class="track"><span class="thumb"></span></span></label>"#, c = if on { " checked" } else { "" })
}

fn row(icon: &str, tint: &str, title: &str, detail: &str, control: &str) -> String {
    format!(
        r#"<div class="row" style="align-items:center"><span class="ic tint-{tint}">{ic}</span><div class="body"><span class="title">{title}</span><span class="detail">{detail}</span></div><div class="trailing dr-control">{control}</div></div>"#,
        ic = svg(icon), title = esc(title), detail = esc(detail),
    )
}

fn hours(name: &str, value: i64, max: i64) -> String {
    format!(r#"<label class="field" style="margin:0;width:120px"><input name="{name}" type="number" min="0" max="{max}" value="{value}"><span>Hours</span></label>"#)
}

pub(crate) async fn events_settings_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = events_settings(&state);
    let site_tz = state.settings.get_str("timezone").unwrap_or_default();
    let zones: Vec<(String, String)> = std::iter::once((String::new(), format!("The site's time zone ({})", site_tz.trim_matches('"'))))
        .chain(chrono_tz::TZ_VARIANTS.iter().map(|z| (z.name().to_string(), z.name().replace('_', " "))))
        .collect();
    let cur: Vec<(String, String)> = vuuut_core::directory::CURRENCIES.iter().map(|c| (c.to_string(), c.to_string())).collect();
    page_for_role(
        actor.role,
        "Events settings",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
{app_sidebar}<form method="post" action="{SETTINGS}" id="ev-settings">
<div class="section">The events page</div>
<div class="card rows rise" style="--i:2">
{enabled}
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{t_key}" value="{title}" maxlength="80" placeholder="{t_def}"><span>Title</span></label>
<label class="field" style="margin:10px 0 0"><textarea name="{i_key}" rows="2" maxlength="400" placeholder=" ">{intro}</textarea><span>Introduction, above the list</span></label></div></div>
<div class="row"><div class="body"><div class="ec-grid2">{view}{week}</div></div></div>
{past}
{going}
</div>
<div class="section">Address</div>
<div class="card padded rise" style="--i:3"><label class="ec-urlfield"><span class="ec-urlfield-label">Events page</span>
<span class="ec-urlfield-box"><span class="ec-urlfield-site">{site}/</span><input name="{b_key}" value="{base}" placeholder="events" maxlength="80" spellcheck="false"><span class="ec-urlfield-site">/event-name/</span></span></label></div>
<div class="section">Time and money</div>
<div class="card padded rise" style="--i:3"><div class="ec-grid2">{tz}{cur}</div>
<p class="muted ec-hint">New events are entered in this zone; each event can use its own. Ticket prices are in this currency.</p></div>
<div class="section">Sign-ups and email</div>
<div class="card rows rise" style="--i:4">
{remind}
{cancel}
{phone}
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{n_key}" value="{notify}" type="email" maxlength="191" placeholder=" "><span>Email every new sign-up to (besides the event's organiser)</span></label></div></div>
<div class="row"><div class="body"><label class="field" style="margin:0"><textarea name="{terms_key}" rows="3" maxlength="2000" placeholder=" ">{terms}</textarea><span>Terms, shown above the register button</span></label></div></div>
</div></form>"#,
            app_sidebar = crate::tools::sidebar_card("events"),
            head = crate::tools::tool_head_back("events", BASE, Some("ev-settings"), ""),
            tabs = tabs_for(&state, "settings", &actor).await,
            banner = flash_banner(&q),
            enabled = row("globe", if s.enabled { "green" } else { "slate" }, "Show events on the site", &format!("Public address {} · feed {}feed.ics", s.paths.public_path("/events/"), s.paths.public_path("/events/")), &switch(ev::SETTING_ENABLED, s.enabled)),
            t_key = ev::SETTING_TITLE,
            title = esc(state.settings.get_str(ev::SETTING_TITLE).unwrap_or_default().trim_matches('"')),
            t_def = ev::DEFAULT_TITLE,
            i_key = ev::SETTING_INTRO,
            intro = esc(&s.intro),
            view = select(ev::SETTING_DEFAULT_VIEW, "Opens on", &[("list".to_string(), "A list of what's coming up".to_string()), ("month".to_string(), "A month calendar".to_string())], &s.default_view),
            week = select(ev::SETTING_WEEK_START, "Weeks start on", &[("1".to_string(), "Monday".to_string()), ("0".to_string(), "Sunday".to_string())], &s.week_start.to_string()),
            past = row("history", "slate", "Past events archive", "A page of events that have taken place.", &switch(ev::SETTING_SHOW_PAST, s.show_past)),
            going = row("group", "blue", "Show how many are going", "“24 going · 6 places left” on event pages.", &switch(ev::SETTING_SHOW_ATTENDEES, s.show_attendees)),
            site = esc(state.site_url().trim_end_matches('/')),
            b_key = ev::SETTING_BASE_PATH,
            base = esc(&s.paths.base),
            tz = select(ev::SETTING_TIMEZONE, "Default time zone", &zones, &s.timezone),
            cur = select(ev::SETTING_CURRENCY, "Currency", &cur, &s.currency),
            remind = row("mail", "blue", "Reminder email", "Hours before each session, to everyone confirmed. 0 turns reminders off.", &hours(ev::SETTING_REMINDER_HOURS, s.reminder_hours, 168)),
            cancel = row("close", "amber", "Attendees can cancel online until", "Hours before the start. 0: any time before.", &hours(ev::SETTING_CANCEL_HOURS, s.cancel_hours, 720)),
            phone = row("person", "purple", "Ask for a phone number", "Required on every sign-up form.", &switch(ev::SETTING_REQUIRE_PHONE, s.require_phone)),
            n_key = ev::SETTING_NOTIFY_EMAIL,
            notify = esc(&s.notify_email),
            terms_key = ev::SETTING_TERMS,
            terms = esc(&s.terms),
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn events_settings_save(State(state): State<AppState>, headers: HeaderMap, Form(form): Form<HashMap<String, String>>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let current = events_settings(&state);
    let Some(paths) = ev::Paths::new(form.get(ev::SETTING_BASE_PATH).map(String::as_str).unwrap_or(&current.paths.base)) else {
        return flash_to(SETTINGS, "error", "Enter an available address of up to three parts, using letters, numbers and dashes.");
    };
    if paths != current.paths && vuuut_core::admin_address::suffix(&paths.base, &state.admin_slug()).is_some() {
        return flash_to(SETTINGS, "error", "Choose an address outside the admin.");
    }
    let flag = |k: &str| form.get(k).is_some_and(|v| v == "1");
    let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
    let tz = get(ev::SETTING_TIMEZONE).trim();
    let tz = if tz.parse::<chrono_tz::Tz>().is_ok() { tz.to_string() } else { String::new() };
    let notify = vuuut_core::directory::clean(get(ev::SETTING_NOTIFY_EMAIL), 191).to_lowercase();
    if !notify.is_empty() && !vuuut_core::directory::is_email(&notify) {
        return flash_to(SETTINGS, "error", "The notification email does not look right.");
    }
    let num = |k: &str, hi: i64| get(k).trim().parse::<i64>().ok().map(|n| n.clamp(0, hi)).unwrap_or(0);
    let currency = get(ev::SETTING_CURRENCY).trim().to_uppercase();
    let writes = [
        (ev::SETTING_ENABLED, serde_json::json!(flag(ev::SETTING_ENABLED))),
        (ev::SETTING_TITLE, serde_json::json!(vuuut_core::directory::clean(get(ev::SETTING_TITLE), 80))),
        (ev::SETTING_INTRO, serde_json::json!(vuuut_core::directory::clean(get(ev::SETTING_INTRO), 400))),
        (ev::SETTING_BASE_PATH, serde_json::json!(paths.base)),
        (ev::SETTING_TIMEZONE, serde_json::json!(tz)),
        (ev::SETTING_CURRENCY, serde_json::json!(if vuuut_core::directory::CURRENCIES.contains(&currency.as_str()) { currency } else { "USD".into() })),
        (ev::SETTING_DEFAULT_VIEW, serde_json::json!(if get(ev::SETTING_DEFAULT_VIEW) == "month" { "month" } else { "list" })),
        (ev::SETTING_WEEK_START, serde_json::json!(if get(ev::SETTING_WEEK_START) == "0" { 0 } else { 1 })),
        (ev::SETTING_SHOW_PAST, serde_json::json!(flag(ev::SETTING_SHOW_PAST))),
        (ev::SETTING_SHOW_ATTENDEES, serde_json::json!(flag(ev::SETTING_SHOW_ATTENDEES))),
        (ev::SETTING_REMINDER_HOURS, serde_json::json!(num(ev::SETTING_REMINDER_HOURS, 168))),
        (ev::SETTING_CANCEL_HOURS, serde_json::json!(num(ev::SETTING_CANCEL_HOURS, 720))),
        (ev::SETTING_REQUIRE_PHONE, serde_json::json!(flag(ev::SETTING_REQUIRE_PHONE))),
        (ev::SETTING_NOTIFY_EMAIL, serde_json::json!(notify)),
        (ev::SETTING_TERMS, serde_json::json!(vuuut_core::directory::clean_text(get(ev::SETTING_TERMS), 2000))),
    ];
    if let Err(e) = state.settings.set_many(&state.db, &writes).await {
        tracing::error!("events: saving settings failed: {}", e.message());
        return flash_to(SETTINGS, "error", "Saving failed. Check the logs.");
    }
    crate::tools::tool_saved(&state, SETTINGS, "Events settings saved.")
}
