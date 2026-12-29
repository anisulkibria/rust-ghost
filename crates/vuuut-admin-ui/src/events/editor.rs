//! The event editor — the same two-column editor as a product, a course or
//! a service: the description in Koenig, when and how it repeats, where,
//! how people sign up (with the ticket types), questions, picture and search
//! listing down the middle; status, visibility, calendar and organiser down
//! the side. And the actions on an event: duplicate, cancel (one session or
//! all of it, emailing whoever signed up), delete.
//!
//! Times are typed in the event's own zone and stored as UTC. Moving an
//! event's start moves its registrations with it.

use super::*;
use vuuut_core::events::{Mode, Registration, Status, Visibility, TINTS};

fn field(name: &str, label: &str, value: &str, kind: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input type="{kind}" name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

pub(super) fn card(title: &str, icon: &str, tint: &str, body: &str, id: &str) -> String {
    format!(
        r#"<section class="card padded ec-card" id="{id}"><h2 class="ec-card-title"><span class="ic tint-{tint}">{ic}</span>{t}</h2>{body}</section>"#,
        ic = svg(icon),
        t = esc(title)
    )
}

pub(super) fn check(name: &str, value: &str, label: &str, on: bool) -> String {
    format!(
        r#"<label class="ec-check"><input type="checkbox" name="{name}" value="{v}"{c}> {l}</label>"#,
        v = esc(value),
        c = if on { " checked" } else { "" },
        l = esc(label)
    )
}

pub(super) fn select(name: &str, label: &str, opts: &[(String, String)], current: &str) -> String {
    let o: String = opts
        .iter()
        .map(|(v, l)| {
            format!(
                r#"<option value="{v}"{s}>{l}</option>"#,
                v = esc(v),
                s = if v == current { " selected" } else { "" },
                l = esc(l)
            )
        })
        .collect();
    format!(
        r#"<label class="field fixed"><select name="{name}">{o}</select><span>{l}</span>{SELECT_CARET}</label>"#,
        l = esc(label)
    )
}

fn keyed<T: Copy>(
    all: &[T],
    key: impl Fn(T) -> &'static str,
    label: impl Fn(T) -> &'static str,
) -> Vec<(String, String)> {
    all.iter().map(|x| (key(*x).to_string(), label(*x).to_string())).collect()
}

pub(crate) async fn event_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    editor(&state, &actor, None, &q).await
}

pub(crate) async fn event_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !vuuut_core::ids::is_objectid(&id) {
        return not_found_page_for(actor.role, &actor.user, "That event could not be found.");
    }
    let Some(e) = repo::find_event(&state.db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That event could not be found.");
    };
    editor(&state, &actor, Some(e), &q).await
}

async fn editor(state: &AppState, actor: &Actor, e: Option<repo::Event>, q: &HashMap<String, String>) -> Response {
    let s = events_settings(state);
    let site_tz = zone(state);
    let get = |f: fn(&repo::Event) -> &str| e.as_ref().map(f).unwrap_or("").to_string();
    let num = |f: fn(&repo::Event) -> i64, d: i64| e.as_ref().map(f).unwrap_or(d);
    let tz = e.as_ref().map(|e| e.tz(site_tz)).unwrap_or(site_tz);
    let action = match &e {
        Some(e) => format!("{BASE}{}/", esc(&e.id)),
        None => format!("{BASE}new/"),
    };

    // Description, in Koenig.
    let lexical = get(|e| &e.description_lexical);
    let legacy = e.as_ref().map(|e| e.description_markup()).unwrap_or_default();
    let initial = if !lexical.trim().is_empty() {
        Some(lexical)
    } else {
        vuuut_render::lexical::wrap_existing(Some(""), Some(&legacy))
    };
    let initial = initial.map(|x| vuuut_core::url::base_assets(&vuuut_core::url::unbase_assets(&x)));
    let config = serde_json::json!({
        "lexical": initial,
        "placeholder": "What's happening — the programme, who it's for, what to bring…",
        "siteUrl": state.site_url(),
        "siteTitle": state.settings.get_str("title").unwrap_or_default(),
        "siteDescription": state.settings.get_str("description").unwrap_or_default(),
        "membersEnabled": false, "stripeEnabled": false,
        "basePath": vuuut_core::url::subdir(),
        "unsplash": serde_json::Value::Null, "pinturaConfig": serde_json::Value::Null,
    });

    // When. A new event defaults to the next full hour tomorrow (or the day
    // clicked in the calendar), two hours long.
    let default_day = q
        .get("date")
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .unwrap_or_else(|| Utc::now().with_timezone(&tz).date_naive() + Duration::days(1));
    let (start_l, end_l) = match &e {
        Some(e) => (e.start().with_timezone(&tz).naive_local(), e.end().with_timezone(&tz).naive_local()),
        None => {
            let st = default_day.and_hms_opt(18, 0, 0).unwrap_or_default();
            (st, st + Duration::hours(2))
        }
    };
    let all_day = num(|e| e.all_day, 0) != 0;
    // An all-day event's stored end is exclusive; show the last day.
    let end_shown = if all_day { end_l - Duration::days(1) } else { end_l };
    let rec = e.as_ref().and_then(|e| e.recurrence());
    let exdates = e.as_ref().map(|e| e.exdates()).unwrap_or_default();
    let preview = e
        .as_ref()
        .filter(|e| e.is_series())
        .map(|e| {
            let now = Utc::now();
            let next: Vec<String> = e
                .sessions(site_tz, now, now + Duration::days(rules::HORIZON_DAYS))
                .iter()
                .take(6)
                .map(|o| rules::when_label(o.start, o.end, e.all_day != 0, tz))
                .collect();
            if next.is_empty() {
                r#"<p class="muted ec-hint">No sessions still to come.</p>"#.to_string()
            } else {
                format!(
                    r#"<div class="ev-next"><span class="ec-sublabel">Next sessions</span>{}</div>"#,
                    next.iter().map(|w| format!("<span>{}</span>", esc(w))).collect::<String>()
                )
            }
        })
        .unwrap_or_default();
    let when = crate::when::fields(&crate::when::When {
        start_date: start_l.date(),
        start_time: start_l.format("%H:%M").to_string(),
        end_date: end_shown.date(),
        end_time: end_l.format("%H:%M").to_string(),
        all_day,
        timezone: &get(|e| &e.timezone),
        default_zone: site_tz.name(),
        rule: rec,
        exdates: &exdates,
        preview,
        hint: "A repeating event is one event with many sessions; people sign up to one session, and each session has its own places. Times keep their clock time across daylight saving.",
    });

    // Where.
    let venues = repo::venues(&state.db).await;
    let mut venue_opts = vec![(String::new(), "No saved venue — type the place below".to_string())];
    venue_opts.extend(venues.iter().map(|v| {
        (
            v.id.clone(),
            format!("{}{}", v.name, if v.city.is_empty() { String::new() } else { format!(" — {}", v.city) }),
        )
    }));
    let mode = get(|e| &e.mode);
    let place = format!(
        r#"<div class="ev-place" data-mode="{m}">{modesel}<div data-inperson>{venue}{loc}</div><div data-online>{url}</div></div>
<p class="muted ec-hint">The online link is shown only to people whose place is confirmed — on their registration page, in their confirmation and reminder. <a href="/vuuut/events/venues/">Manage venues</a>.</p>"#,
        m = if mode.is_empty() { "in_person" } else { mode.as_str() },
        modesel = select(
            "mode",
            "How people attend",
            &keyed(Mode::ALL, Mode::key, Mode::label),
            if mode.is_empty() { "in_person" } else { &mode }
        ),
        venue =
            select("venue_id", "Venue", &venue_opts, &e.as_ref().and_then(|e| e.venue_id.clone()).unwrap_or_default()),
        loc = field("location", "Or the address / place", &get(|e| &e.location), "text", r#" maxlength="300""#),
        url = field(
            "online_url",
            "Joining link (Zoom, Meet, YouTube…)",
            &get(|e| &e.online_url),
            "url",
            r#" maxlength="500" placeholder="https://""#
        ),
    );

    // Sign-up.
    let tickets = match &e {
        Some(e) => repo::tickets(&state.db, &e.id).await,
        None => Vec::new(),
    };
    let stripe = vuuut_api::ecom::stripe(state).is_some();
    let ticket_row = |t: Option<&repo::Ticket>| {
        let price = t
            .filter(|t| t.price_cents > 0)
            .map(|t| format!("{}.{:02}", t.price_cents / 100, t.price_cents % 100))
            .unwrap_or_default();
        let dt = |v: Option<&String>| {
            v.and_then(|x| repo::parse_time(x))
                .map(|d| d.with_timezone(&tz).format("%Y-%m-%dT%H:%M").to_string())
                .unwrap_or_default()
        };
        format!(
            r#"<div class="ev-trow"><input type="hidden" name="t_id" value="{id}"><input class="ec-in" name="t_name" value="{name}" placeholder="Ticket name (e.g. General admission)" maxlength="120">
<input class="ec-in" name="t_price" value="{price}" placeholder="Price — blank is free" inputmode="decimal"><input class="ec-in" name="t_qty" value="{qty}" placeholder="Quantity — blank: no limit" inputmode="numeric">
<button class="icon-btn" type="button" data-remove-ticket title="Remove">{del}</button>
<details class="ev-tmore"><summary>Description and sale dates</summary><input class="ec-in" name="t_desc" value="{desc}" placeholder="What's included" maxlength="300">
<label>On sale from <input class="ec-in" type="datetime-local" name="t_start" value="{ts}"></label><label>until <input class="ec-in" type="datetime-local" name="t_end" value="{te}"></label></details></div>"#,
            id = esc(t.map(|t| t.id.as_str()).unwrap_or("")),
            name = esc(t.map(|t| t.name.as_str()).unwrap_or("")),
            qty = t.filter(|t| t.quantity > 0).map(|t| t.quantity.to_string()).unwrap_or_default(),
            desc = esc(t.map(|t| t.description.as_str()).unwrap_or("")),
            ts = dt(t.and_then(|t| t.sales_start.as_ref())),
            te = dt(t.and_then(|t| t.sales_end.as_ref())),
            del = svg("delete"),
        )
    };
    let mut rows: String = tickets.iter().map(|t| ticket_row(Some(t))).collect();
    if tickets.is_empty() {
        rows.push_str(&ticket_row(None));
    }
    let reg = {
        let r = get(|e| &e.registration);
        if r.is_empty() {
            "rsvp".to_string()
        } else {
            r
        }
    };
    let rd = |d: Option<DateTime<Utc>>| {
        d.map(|d| {
            let l = d.with_timezone(&tz);
            (l.format("%Y-%m-%d").to_string(), l.format("%H:%M").to_string())
        })
        .unwrap_or_default()
    };
    let (od, ot) = rd(e.as_ref().and_then(|e| e.opens()));
    let (cd, ct) = rd(e.as_ref().and_then(|e| e.closes()));
    let signup = format!(
        r#"<div class="ev-signup" data-reg="{reg}">{regsel}
<div data-takes><div class="ec-grid2">{cap}{max}</div>
<div class="ev-inline">{wait}{appr}</div>
<details class="ec-more"><summary>Registration opens and closes</summary><div class="ev-when-grid">
<label class="field fixed"><input type="date" name="reg_opens_date" value="{od}"><span>Opens</span></label><label class="field fixed ev-time"><input type="time" name="reg_opens_time" value="{ot}"><span>Time</span></label>
<label class="field fixed"><input type="date" name="reg_closes_date" value="{cd}"><span>Closes</span></label><label class="field fixed ev-time"><input type="time" name="reg_closes_time" value="{ct}"><span>Time</span></label></div>
<p class="muted ec-hint">Blank: open now, closing when the session starts.</p></details></div>
<div data-tickets><div class="ec-sublabel">Ticket types</div><div class="ev-tickets" id="ev-tickets">{rows}</div>
<template id="ev-ticket-template">{blank}</template>
<button class="btn tonal small" type="button" id="ev-add-ticket">{add} Add a ticket type</button>
<p class="muted ec-hint">Prices in {cur}. {stripe} A ticket's quantity caps that type; the event's capacity caps them all.</p></div>
<div data-external>{ext}<p class="muted ec-hint">The event shows on your site; “Get tickets” opens that page.</p></div></div>"#,
        regsel = select(
            "registration",
            "How people sign up",
            &keyed(Registration::ALL, Registration::key, Registration::label),
            &reg
        ),
        cap = field(
            "capacity",
            "Places per session (blank: no limit)",
            &{
                let c = num(|e| e.capacity, 0);
                if c > 0 {
                    c.to_string()
                } else {
                    String::new()
                }
            },
            "number",
            r#" min="0""#
        ),
        max = field(
            "max_per_order",
            "Places one person can take",
            &num(|e| e.max_per_order, 4).to_string(),
            "number",
            r#" min="1" max="50""#
        ),
        wait = check("waitlist", "1", "Take a waitlist when full", num(|e| e.waitlist, 1) != 0),
        appr = check("approval", "1", "Approve each sign-up", num(|e| e.approval, 0) != 0),
        blank = ticket_row(None),
        add = svg("add"),
        cur = esc(&s.currency),
        stripe = if stripe {
            "Paid tickets are paid online with your Stripe account; places are held for 30 minutes while people pay."
        } else {
            "Connect Stripe in Memberships to take payment online — until then, paid tickets are paid at the door."
        },
        ext = field(
            "external_url",
            "Sign-up link (Eventbrite, Luma, Meetup…)",
            &get(|e| &e.external_url),
            "url",
            r#" maxlength="500" placeholder="https://""#
        ),
    );
    let questions = format!(
        r#"<div id="bk-questions" data-questions="{data}"></div><input type="hidden" name="questions" id="bk-questions-input" value="{data}">
<noscript><p class="muted">The question builder needs JavaScript.</p></noscript>
<p class="muted ec-hint">Name and email are always asked{phone}. Add what else you need — dietary needs, company, T-shirt size, accessibility.</p>"#,
        data = esc(&serde_json::to_string(&e.as_ref().map(|e| e.questions()).unwrap_or_default())
            .unwrap_or_else(|_| "[]".into())),
        phone = if s.require_phone { ", and phone (Settings)" } else { "" },
    );
    let image = get(|e| &e.image);
    let media = format!(
        r#"<div class="ec-media lm-cover" id="ec-media">{items}<label class="ec-media-add" title="Upload a picture"><input type="file" accept="image/*" id="ec-upload">{plus}<span>Picture</span></label></div>
<details class="ec-more"><summary>Add from URL</summary><div class="ec-row"><input class="ec-in" id="ec-media-url" placeholder="https://… or /content/images/…" maxlength="500"><button class="btn tonal small" type="button" id="ec-media-url-add">Add</button></div></details>"#,
        items = if image.is_empty() { String::new() } else { crate::ecom::media_item(&image) },
        plus = svg("add"),
    );
    let seo = format!(
        r#"<div class="ec-serp"><span class="ec-serp-url" id="ec-serp-url">{site}{prefix}<b>{slug}</b>/</span><span class="ec-serp-title" id="ec-serp-title">{st}</span><span class="ec-serp-desc" id="ec-serp-desc">{sd}</span></div>{t}{d}{h}"#,
        site = esc(state.site_url().trim_end_matches('/')),
        prefix = esc(&s.paths.public_path("/events/")),
        slug = esc(&get(|e| &e.slug)),
        st = esc(&{
            let t = get(|e| &e.seo_title);
            if t.is_empty() {
                get(|e| &e.title)
            } else {
                t
            }
        }),
        sd = esc(&{
            let d = get(|e| &e.seo_description);
            if d.is_empty() {
                get(|e| &e.summary)
            } else {
                d
            }
        }),
        t = field("seo_title", "Page title", &get(|e| &e.seo_title), "text", r#" maxlength="70" id="ec-seo-title""#),
        d = format_args!(
            r#"<label class="field"><textarea name="seo_description" rows="2" placeholder=" " maxlength="320" id="ec-seo-desc">{}</textarea><span>Meta description</span></label>"#,
            esc(&get(|e| &e.seo_description))
        ),
        h = field(
            "slug",
            "Address on the site",
            &get(|e| &e.slug),
            "text",
            r#" maxlength="120" pattern="[\p{L}\p{M}\p{N}\-]*" id="ec-handle""#
        ),
    );

    // The side.
    let regs = match &e {
        Some(e) => repo::for_event(&state.db, &e.id, None).await,
        None => Vec::new(),
    };
    let active_regs = regs.iter().filter(|r| r.status().holds_place() || r.status == "waitlisted").count();
    let status = select(
        "status",
        "Status",
        &keyed(Status::ALL, Status::key, Status::label),
        e.as_ref().map(|e| e.status.as_str()).unwrap_or("published"),
    );
    let vis = select(
        "visibility",
        "Who can see it",
        &keyed(Visibility::ALL, Visibility::key, Visibility::label),
        e.as_ref().map(|e| e.visibility.as_str()).unwrap_or("public"),
    );
    let view = e
        .as_ref()
        .filter(|e| e.status != "draft" && s.enabled)
        .map(|e| {
            format!(
                r#"<a class="btn text small" href="{}" target="_blank" rel="noopener">{} View on the site</a>"#,
                public_href(&s, &format!("/events/{}/", e.slug)),
                svg("open")
            )
        })
        .unwrap_or_default();
    let attendees = e
        .as_ref()
        .map(|e| {
            format!(
                r#"<a class="btn tonal small" href="{BASE}{}/attendees/">{} Attendees · {}</a>"#,
                esc(&e.id),
                svg("group"),
                active_regs
            )
        })
        .unwrap_or_default();
    let notify = if active_regs > 0 {
        check(
            "notify_change",
            "1",
            &format!("Email the {} people signed up if the date, time or place changes", active_regs),
            true,
        )
    } else {
        String::new()
    };
    // Filed in a calendar of Calendars & Schedules — one that exists, or a
    // new one named here.
    let current_cal = e
        .as_ref()
        .and_then(|e| e.calendar_id.clone())
        .unwrap_or_else(|| q.get("calendar").cloned().unwrap_or_default());
    let org = format!(
        r#"{cal}{on}{oe}{feat}"#,
        cal = crate::pick::calendar_field(state, "calendar_id", "Calendar", &current_cal).await,
        on = field(
            "organizer_name",
            "Organiser (shown on the page)",
            &get(|e| &e.organizer_name),
            "text",
            r#" maxlength="160""#
        ),
        oe = field(
            "organizer_email",
            "Organiser's email (gets sign-up notices)",
            &get(|e| &e.organizer_email),
            "email",
            r#" maxlength="191""#
        ),
        feat = check("featured", "1", "Feature on the events page", num(|e| e.featured, 0) != 0),
    );
    let _ = TINTS;
    let actions = match &e {
        Some(ev) => format!(
            r#"<section class="card padded ec-card"><div class="ec-side-actions ev-actions">
<button class="btn text small" type="submit" form="ev-duplicate">{copy} Duplicate</button>
{cancel}
<button class="btn text danger small" type="submit" form="ev-delete">{del} Delete event</button></div></section>"#,
            copy = svg("copy"),
            cancel = if ev.status != "cancelled" {
                format!(
                    r#"<details class="ev-cancel"><summary class="btn text small danger">{} Cancel the event…</summary>
<form method="post" action="{BASE}{id}/status/"><input type="hidden" name="status" value="cancelled"><label class="field"><textarea name="reason" rows="2" maxlength="300" placeholder=" "></textarea><span>Why (sent to attendees)</span></label>
<p class="muted ec-hint">Everyone signed up for a session still to come is emailed and their registration cancelled. Refund paid tickets in Stripe.</p><button class="btn danger small" type="submit">Cancel event</button></form></details>"#,
                    svg("close"),
                    id = esc(&ev.id)
                )
            } else {
                String::new()
            },
            del = svg("delete"),
        ),
        None => String::new(),
    };
    let main = format!(
        r#"<section class="card padded ec-card ec-titlecard">{title}{summary}
<div class="ec-sublabel">Description</div><div class="ec-koenig"><div id="veditor-mount" data-config="{config}"></div></div>
<input type="hidden" name="description_lexical" id="ec-lexical" value="">
<div id="ec-desc-fallback"><label class="field"><textarea name="description" rows="6" placeholder=" " maxlength="20000">{plain}</textarea><span>Description (plain text)</span></label></div></section>
{when}{place}{signup}{qs}{media}{seo}"#,
        title = field("title", "Event title", &get(|e| &e.title), "text", r#" required maxlength="200" id="ec-title""#),
        summary =
            field("summary", "One line for lists and calendars", &get(|e| &e.summary), "text", r#" maxlength="300""#),
        config = esc(&config.to_string()),
        plain = esc(&get(|e| &e.description)),
        when = card("When", "event", "red", &when, "ev-when"),
        place = card("Where", "place", "blue", &place, "ev-where"),
        signup = card("Sign-up & tickets", "ticket", "amber", &signup, "ev-signup"),
        qs = card("Questions for attendees", "form", "purple", &questions, "ev-qs"),
        media = card("Picture", "image", "pink", &media, "ev-media"),
        seo = card("Search engine listing", "search", "slate", &seo, "ev-seo"),
    );
    let side = format!(
        "{st}{org}{reviews}{actions}",
        reviews = crate::reviews::about_card(
            state,
            "event",
            e.as_ref().map(|x| x.id.as_str()),
            &e.as_ref().map(|x| format!("/vuuut/events/{}/", x.id)).unwrap_or_default()
        )
        .await,
        st = card(
            "Status",
            "eye",
            "green",
            &format!("{status}{vis}{notify}<div class=\"ev-side-links\">{view}{attendees}</div>"),
            "ev-status"
        ),
        org = card("Organisation", "folder", "purple", &org, "ev-org"),
    );
    let heading = e.as_ref().map(|e| e.title.clone()).unwrap_or_else(|| "New event".into());
    let sub = match &e {
        Some(e) => {
            let o = e.next_session(site_tz, Utc::now()).unwrap_or(rules::Occurrence {
                start: e.start(),
                end: e.end(),
                index: 0,
            });
            format!(
                "{}{}",
                rules::when_label(o.start, o.end, e.all_day != 0, tz),
                e.recurrence().map(|r| format!(" · {}", r.describe(start_l.date()))).unwrap_or_default()
            )
        }
        None => "One-off or repeating; free RSVP or tickets.".into(),
    };
    let editor_js = {
        static HASH: std::sync::LazyLock<String> =
            std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../../assets/events-editor.js")));
        &*HASH
    };
    let ecom_js = {
        static HASH: std::sync::LazyLock<String> =
            std::sync::LazyLock::new(|| crate::asset_hash(crate::assets::ECOM_EDITOR_JS));
        &*HASH
    };
    let body = format!(
        r#"<style>html {{ font-size: 62.5%; }}</style>
<header class="page-head rise ec-edit-head"><a class="icon-btn" style="transform:rotate(180deg)" href="{ALL}" title="Back to events">{back}</a>
<div><h1>{h}</h1><p class="sub">{sub}</p></div>
<div class="actions"><span class="save-state" id="ec-save-state" aria-live="polite"></span><button class="btn" type="submit" form="ev-event">{check} {save}</button></div></header>
{banner}{side_forms}
<form id="ev-event" class="ec-edit" method="post" action="{action}"><div class="ec-edit-main">{main}</div><aside class="ec-edit-side">{side}</aside></form>
<script src="{ASSETS}/react.js" defer></script><script src="{ASSETS}/react-jsx.js" defer></script><script src="{ASSETS}/react-dom.js" defer></script>
<script src="{ASSETS}/koenig-lexical.js" defer></script><script src="{ASSETS}/veditor-integrations.js" defer></script>
<script src="{ASSETS}/ecom-editor.js?v={ecom_js}" defer></script><script src="{ASSETS}/booking-editor.js" defer></script><script src="{ASSETS}/events-editor.js?v={editor_js}" defer></script>"#,
        back = svg("chevron"),
        h = esc(&heading),
        sub = esc(&sub),
        check = svg("check"),
        save = if e.is_none() { "Create event" } else { "Save" },
        banner = flash_banner(q),
        side_forms = e.as_ref().map(|e| format!(
            r#"<form method="post" action="{BASE}{id}/delete/" id="ev-delete" data-confirm="Delete “{t}”?|Its {n} registration(s) are deleted with it. To keep them, cancel the event instead."></form><form method="post" action="{BASE}{id}/duplicate/" id="ev-duplicate"></form>"#,
            id = esc(&e.id), t = esc(&e.title), n = regs.len(),
        )).unwrap_or_default(),
    );
    page_for_role(actor.role, &heading, "tools", Some(&actor.user), &format!(r#"<div class="ec">{body}</div>"#), true)
        .into_response()
}

async fn read_form(state: &AppState, pairs: &[(String, String)]) -> Result<rules::EventInput, String> {
    // "New calendar…" is made in Calendars & Schedules before the event is
    // read, so the event is filed in it like any other.
    let cal_id = crate::pick::calendar_id(state, crate::pick::from_pairs(pairs), "calendar_id").await?;
    let pairs: Vec<(String, String)> = pairs
        .iter()
        .filter(|(k, _)| k != "calendar_id" && k != "calendar_id__name")
        .cloned()
        .chain(std::iter::once(("calendar_id".to_string(), cal_id)))
        .collect();
    let pairs = pairs.as_slice();
    let cals = repo::all_calendars(&state.db).await;
    let venues = repo::venues(&state.db).await;
    let mut input = rules::EventInput::from_form(pairs, zone(state), |kind, id| match kind {
        "calendar" => cals.iter().any(|c| c.id == id),
        "venue" => venues.iter().any(|v| v.id == id),
        _ => false,
    })?;
    let lexical = pairs.iter().find(|(k, _)| k == "description_lexical").map(|(_, v)| v.clone()).unwrap_or_default();
    if lexical.trim().starts_with('{') {
        let lexical = vuuut_core::url::unbase_assets(&lexical);
        let html = vuuut_render::lexical::to_html(&lexical);
        if html.len() > 400_000 {
            return Err("The description is too long.".into());
        }
        let plain = vuuut_render::markdown::html_to_plaintext(&html);
        input.description = vuuut_core::directory::clean_text(&plain, 20_000);
        let empty = plain.trim().is_empty() && !html.contains("<img") && !html.contains("<iframe");
        input.description_html = if empty { String::new() } else { html };
        input.description_lexical = if empty { String::new() } else { lexical };
    }
    Ok(input)
}

pub(crate) async fn event_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let input = match read_form(&state, &form).await {
        Ok(i) => i,
        Err(m) => return flash_to(&format!("{BASE}new/"), "error", &m),
    };
    match repo::save_event(&state.db, None, &input).await {
        Ok(id) => flash_to(
            &format!("{BASE}{id}/"),
            "ok",
            if input.status == "published" { "Event published." } else { "Event saved." },
        ),
        Err(e) => {
            tracing::error!("events: creating an event failed: {}", e.message());
            flash_to(&format!("{BASE}new/"), "error", "The event could not be saved.")
        }
    }
}

pub(crate) async fn event_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{BASE}{id}/");
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(ALL, "error", "That event could not be found.");
    }
    let Some(before) = repo::find_event(&state.db, &id).await else {
        return flash_to(ALL, "error", "That event could not be found.");
    };
    let input = match read_form(&state, &form).await {
        Ok(i) => i,
        Err(m) => return flash_to(&back, "error", &m),
    };
    let becomes_cancelled = input.status == "cancelled" && before.status != "cancelled";
    if let Err(e) = repo::save_event(&state.db, Some(&id), &input).await {
        tracing::error!("events: saving an event failed: {}", e.message());
        return flash_to(&back, "error", "The event could not be saved.");
    }
    let delta = input.starts_at - before.start();
    let moved_regs = repo::shift_registrations(&state.db, &id, delta).await.unwrap_or(0);
    let Some(after) = repo::find_event(&state.db, &id).await else { return flash_to(&back, "ok", "Saved.") };
    if becomes_cancelled {
        // Cancelled from the status menu: same as the Cancel action.
        let n = vuuut_api::events::cancel_event(&state, &after, "").await.unwrap_or(0);
        return flash_to(&back, "ok", &format!("Event cancelled. {} attendee(s) emailed.", n));
    }
    let place_changed = before.venue_id != after.venue_id
        || before.location != after.location
        || before.mode != after.mode
        || before.online_url != after.online_url;
    let time_changed =
        before.starts_at != after.starts_at || before.ends_at != after.ends_at || before.recurrence != after.recurrence;
    let notify = form.iter().any(|(k, v)| k == "notify_change" && v == "1");
    if notify && (place_changed || time_changed) && after.status == "published" {
        let n = tell_attendees(&state, &after, place_changed, time_changed).await;
        return flash_to(
            &back,
            "ok",
            &format!(
                "Saved. {n} attendee(s) emailed about the change{}.",
                if moved_regs > 0 { "; their registrations moved with it" } else { "" }
            ),
        );
    }
    flash_to(&back, "ok", if moved_regs > 0 { "Saved — registrations moved to the new time." } else { "Saved." })
}

pub(crate) async fn event_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(ALL, "error", "That event could not be found.");
    }
    match repo::duplicate_event(&state.db, &id).await {
        Ok(Some(new_id)) => {
            flash_to(&format!("{BASE}{new_id}/"), "ok", "Duplicated as a draft. Set its date and publish it.")
        }
        _ => flash_to(&format!("{BASE}{id}/"), "error", "That could not be duplicated."),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct StatusForm {
    status: String,
    reason: String,
}

/// Publish, unpublish, postpone or cancel. Cancelling emails everyone signed
/// up for a session still to come and cancels their registrations.
pub(crate) async fn event_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<StatusForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{BASE}{id}/");
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(ALL, "error", "That event could not be found.");
    }
    let Some(e) = repo::find_event(&state.db, &id).await else {
        return flash_to(ALL, "error", "That event could not be found.");
    };
    let status = rules::Status::from_key(&f.status);
    let reason = vuuut_core::directory::clean(&f.reason, 300);
    if status == rules::Status::Cancelled {
        return match vuuut_api::events::cancel_event(&state, &e, &reason).await {
            Ok(n) => flash_to(&back, "ok", &format!("Event cancelled. {n} attendee(s) emailed.")),
            Err(m) => flash_to(&back, "error", &m),
        };
    }
    match repo::set_event_status(&state.db, &id, status.key(), "").await {
        Ok(()) => flash_to(&back, "ok", &format!("Now {}.", status.label().to_lowercase())),
        Err(_) => flash_to(&back, "error", "That did not work."),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct SessionForm {
    at: i64,
    reason: String,
}

/// Cancel one session of a series.
pub(crate) async fn event_session_cancel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<SessionForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(ALL, "error", "That event could not be found.");
    }
    let Some(e) = repo::find_event(&state.db, &id).await else {
        return flash_to(ALL, "error", "That event could not be found.");
    };
    let Some(at) = DateTime::<Utc>::from_timestamp(f.at, 0).filter(|t| e.session_at(zone(&state), *t).is_some()) else {
        return flash_to(&format!("{BASE}{id}/attendees/"), "error", "That session could not be found.");
    };
    match vuuut_api::events::cancel_session(&state, &e, at, &vuuut_core::directory::clean(&f.reason, 300)).await {
        Ok(n) => flash_to(
            &format!("{BASE}{id}/attendees/"),
            "ok",
            &format!("That session is cancelled. {n} attendee(s) emailed."),
        ),
        Err(m) => flash_to(&format!("{BASE}{id}/attendees/?at={}", f.at), "error", &m),
    }
}

pub(crate) async fn event_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(ALL, "error", "That event could not be found.");
    }
    match repo::delete_event(&state.db, &id).await {
        Ok(()) => flash_to(ALL, "ok", "Event deleted."),
        Err(_) => flash_to(ALL, "error", "That could not be deleted."),
    }
}

/// Email everyone signed up that the time or the place changed.
async fn tell_attendees(state: &AppState, after: &repo::Event, place_changed: bool, time_changed: bool) -> usize {
    let tz = after.tz(zone(state));
    let o = after.next_session(zone(state), Utc::now());
    let venue = match &after.venue_id {
        Some(v) => repo::find_venue(&state.db, v).await,
        None => None,
    };
    let mut lines = Vec::new();
    if time_changed {
        if let Some(o) = o {
            lines.push(format!(
                "New date and time: {} ({}).",
                rules::when_label(o.start, o.end, after.all_day != 0, tz),
                tz.name()
            ));
        }
    }
    if place_changed {
        lines.push(match (after.mode.as_str(), &venue) {
            ("online", _) => "It now takes place online — your joining link is on your registration page.".to_string(),
            (_, Some(v)) => format!("New place: {}, {}.", v.name, v.full_address()),
            _ => format!("New place: {}.", after.location),
        });
    }
    let msg = format!("There's an update to {}.\n\n{}\n\nYour registration still stands. If you can no longer come, please cancel from your registration page so someone else can have your place.", after.title, lines.join("\n"));
    vuuut_api::events::message_attendees(state, after, None, &format!("Update: {}", after.title), &msg, true).await
}

/// Calendars & Schedules editing an event in place: its title, summary and
/// "When" (the same panel and fields as here). Registrations move with the
/// new time, as in the full editor, and `notify_change=1` emails them.
/// Returns the flash to show.
pub(crate) async fn reschedule(state: &AppState, id: &str, pairs: &[(String, String)]) -> Result<String, String> {
    let before = repo::find_event(&state.db, id).await.ok_or("That event could not be found.")?;
    // Read with the event's own way of reading "When"; only the schedule,
    // title and summary are kept from it.
    let keep = [
        "title",
        "summary",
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
    let read: Vec<(String, String)> = pairs.iter().filter(|(k, _)| keep.contains(&k.as_str())).cloned().collect();
    let input = rules::EventInput::from_form(&read, zone(state), |_, _| false)?;
    repo::set_schedule(&state.db, id, &input).await.map_err(|_| "The event could not be saved.".to_string())?;
    let moved = repo::shift_registrations(&state.db, id, input.starts_at - before.start()).await.unwrap_or(0);
    let Some(after) = repo::find_event(&state.db, id).await else { return Ok("Saved.".into()) };
    let time_changed =
        before.starts_at != after.starts_at || before.ends_at != after.ends_at || before.recurrence != after.recurrence;
    if time_changed && after.status == "published" && pairs.iter().any(|(k, v)| k == "notify_change" && v == "1") {
        let n = tell_attendees(state, &after, false, true).await;
        return Ok(format!("Saved. {n} attendee(s) emailed about the new time."));
    }
    Ok(if moved > 0 { "Saved — registrations moved to the new time.".into() } else { "Saved.".into() })
}

/// An existing event's "When" panel, as its editor shows it — for
/// Calendars & Schedules to edit the event in place.
pub(crate) fn when_panel_of(state: &AppState, e: &repo::Event, hint: &str) -> String {
    let site_tz = zone(state);
    let tz = e.tz(site_tz);
    let start_l = e.start().with_timezone(&tz).naive_local();
    let end_l = e.end().with_timezone(&tz).naive_local();
    let all_day = e.all_day != 0;
    let end_shown = if all_day { end_l - Duration::days(1) } else { end_l };
    crate::when::fields(&crate::when::When {
        start_date: start_l.date(),
        start_time: start_l.format("%H:%M").to_string(),
        end_date: end_shown.date().max(start_l.date()),
        end_time: end_l.format("%H:%M").to_string(),
        all_day,
        timezone: &e.timezone,
        default_zone: site_tz.name(),
        rule: e.recurrence(),
        exdates: &e.exdates(),
        preview: String::new(),
        hint,
    })
}
