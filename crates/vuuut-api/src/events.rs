//! Event Management: what the site and the admin share.
//!
//! * [`sessions`] — every session of every event in a window, expanded from
//!   `vuuut_core::events::occurrences`, in time order.
//! * [`register`] — take a sign-up for one session: check the event is open,
//!   the ticket types are on sale and have stock, and that there is room; a
//!   full event with a waitlist takes the name on the waitlist instead. After
//!   the row is written the session is counted again, so two people taking
//!   the last place at the same moment cannot both have it.
//! * [`start_payment`] / [`settle_payment`] — Stripe Checkout for paid
//!   tickets; places are held for `PAYMENT_HOLD_MINUTES`. Stripe, never the
//!   browser, says whether an order was paid.
//! * [`cancel_registration`], [`promote_waitlist`], [`cancel_event`],
//!   [`cancel_session`], [`message_attendees`].
//! * [`spawn`] — once a minute: release unpaid holds (and move the waitlist
//!   up into the places they free), send the reminders that have come due.
//! * the emails: confirmation, request received, waitlist, a place opened,
//!   reminder, cancellation, and the organiser's notice.
//!
//! Attendees' names and emails are personal data: they are emailed only
//! about the event they signed up for, and shown only to staff.

use crate::AppState;
use chrono::{DateTime, Duration, Utc};
use vuuut_core::events::{self as rules, Settings};
use vuuut_db::repos::events as repo;

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

/// The tool's default zone (an event may have its own).
pub fn tz(state: &AppState, s: &Settings) -> chrono_tz::Tz {
    s.tz(&state.settings.get_str("timezone").unwrap_or_default())
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Every session overlapping `[from, to)` of the given events, in order.
pub fn sessions<'a>(
    events: &'a [repo::Event],
    zone: chrono_tz::Tz,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Vec<(&'a repo::Event, rules::Occurrence)> {
    let mut out: Vec<(&repo::Event, rules::Occurrence)> =
        events.iter().flat_map(|e| e.sessions(zone, from, to).into_iter().map(move |o| (e, o))).collect();
    out.sort_by(|a, b| a.1.start.cmp(&b.1.start).then_with(|| a.0.title.cmp(&b.0.title)));
    out
}

pub enum Registered {
    Done(repo::Registration),
    /// Pay first: the URL of Stripe Checkout.
    Pay(repo::Registration, String),
}

/// Take a sign-up for the session of `event` starting at `occurrence`.
/// Staff sign-ups (`source` = `staff`) skip the open/closed and sale-window
/// checks and are confirmed, but still respect capacity unless `force`.
#[allow(clippy::too_many_arguments)]
pub async fn register(
    state: &AppState,
    event: &repo::Event,
    occurrence: DateTime<Utc>,
    input: &rules::RegistrationInput,
    member_id: Option<&str>,
    source: &str,
    force: bool,
) -> Result<Registered, String> {
    let s = settings(state);
    let zone = tz(state, &s);
    let staff = source == "staff";
    let now = Utc::now();
    let Some(session) = event.session_at(zone, occurrence) else {
        return Err("That date is no longer part of this event. Please choose another.".into());
    };
    let reg = event.registration();
    if matches!(reg, rules::Registration::None | rules::Registration::External) && !staff {
        return Err("This event does not take sign-ups here.".into());
    }
    if !staff {
        if let Some(why) = rules::closed_reason(event.status(), reg, session.start, event.opens(), event.closes(), now)
        {
            return Err(why);
        }
    }
    // What is being taken, priced from the database, never from the form.
    let tickets = repo::tickets(&state.db, &event.id).await;
    let taken = repo::taken(&state.db, &event.id, session.start).await;
    let mut lines: Vec<repo::Line> = Vec::new();
    if reg == rules::Registration::Tickets {
        for (tid, qty) in &input.lines {
            let Some(t) = tickets.iter().find(|t| &t.id == tid) else {
                return Err("One of those tickets is no longer available.".into());
            };
            if !staff && !t.on_sale(now) {
                return Err(format!("“{}” is not on sale right now.", t.name));
            }
            if t.quantity > 0 && !force {
                let left = (t.quantity - taken.by_ticket.get(&t.id).copied().unwrap_or(0)).max(0);
                if *qty > left {
                    return Err(if left == 0 {
                        format!("“{}” has sold out.", t.name)
                    } else {
                        format!("Only {left} “{}” left.", t.name)
                    });
                }
            }
            lines.push(repo::Line {
                ticket_id: t.id.clone(),
                name: t.name.clone(),
                quantity: *qty,
                price_cents: t.price_cents,
            });
        }
    } else {
        lines.push(repo::Line {
            ticket_id: String::new(),
            name: String::new(),
            quantity: input.quantity().max(1),
            price_cents: 0,
        });
    }
    let wanted: i64 = lines.iter().map(|l| l.quantity).sum();
    let total: i64 = lines.iter().map(|l| l.price_cents * l.quantity).sum();
    let left = rules::places_left(event.capacity, taken.total);
    let full = !force && left.is_some_and(|l| wanted > l);
    if full && (event.waitlist == 0 || staff) {
        return Err(match left {
            Some(0) => "Sorry — this event is full.".into(),
            Some(n) => format!("Only {n} place{} left.", if n == 1 { "" } else { "s" }),
            None => String::new(),
        });
    }
    let pay_online = !staff && !full && total > 0 && crate::ecom::stripe(state).is_some();
    let (status, payment_status) = if full {
        ("waitlisted", if total > 0 { "unpaid" } else { "none" })
    } else if staff {
        ("confirmed", if total > 0 { "unpaid" } else { "none" })
    } else if pay_online {
        ("awaiting_payment", "unpaid")
    } else if event.approval != 0 {
        ("pending", if total > 0 { "unpaid" } else { "none" })
    } else {
        ("confirmed", if total > 0 { "unpaid" } else { "none" })
    };
    let r = repo::insert_registration(
        &state.db,
        &repo::NewRegistration {
            event_id: &event.id,
            occurrence: session.start,
            lines: &lines,
            name: &input.name,
            email: &input.email,
            phone: &input.phone,
            answers: &input.answers,
            status,
            payment_status,
            member_id,
            source,
        },
    )
    .await
    .map_err(|e| {
        tracing::error!("events: saving a registration failed: {}", e.message());
        "Your registration could not be saved. Please try again.".to_string()
    })?;
    // Count again now the row exists: if two people took the last place at
    // once, whoever came second goes to the waitlist (or is refused).
    if r.status().holds_place() && event.capacity > 0 && !force {
        let all = repo::for_event(&state.db, &event.id, Some(session.start)).await;
        let mut running = 0;
        let mut over = false;
        for x in all.iter().filter(|x| x.status().holds_place()) {
            running += x.quantity;
            if x.id == r.id {
                over = running > event.capacity;
                break;
            }
        }
        if over {
            if event.waitlist != 0 {
                let _ = repo::set_status(&state.db, &r.id, "waitlisted").await;
            } else {
                let _ = repo::delete_registration(&state.db, &r.id).await;
                return Err("Sorry — the last places have just gone.".into());
            }
            let r = repo::find_registration(&state.db, &r.id).await.unwrap_or(r);
            if !staff {
                announce(state, &r, true).await;
            }
            return Ok(Registered::Done(r));
        }
    }
    if pay_online {
        return match start_payment(state, event, &r).await {
            Some(url) => Ok(Registered::Pay(r, url)),
            None => {
                // Stripe would not start: keep the place, pay at the door.
                let _ =
                    repo::set_status(&state.db, &r.id, if event.approval != 0 { "pending" } else { "confirmed" }).await;
                let r = repo::find_registration(&state.db, &r.id).await.unwrap_or(r);
                announce(state, &r, true).await;
                Ok(Registered::Done(r))
            }
        };
    }
    // Staff sign-ups are emailed only when the admin asks (see the caller).
    if !staff {
        announce(state, &r, true).await;
    }
    Ok(Registered::Done(r))
}

/// The attendee's own page.
pub fn attendee_url(state: &AppState, s: &Settings, r: &repo::Registration) -> String {
    vuuut_core::url::absolute(
        &state.site_url(),
        &vuuut_core::url::base(&s.paths.public_path(&format!("/events/r/{}/", r.token))),
    )
}

pub fn event_url(state: &AppState, s: &Settings, e: &repo::Event) -> String {
    vuuut_core::url::absolute(
        &state.site_url(),
        &vuuut_core::url::base(&s.paths.public_path(&format!("/events/{}/", e.slug))),
    )
}

/// Stripe Checkout for a registration's balance. `None` when Stripe is not
/// connected or would not start.
pub async fn start_payment(state: &AppState, event: &repo::Event, r: &repo::Registration) -> Option<String> {
    if r.price_cents <= 0 {
        return None;
    }
    let cfg = crate::ecom::stripe(state)?;
    let s = settings(state);
    let back = attendee_url(state, &s, r);
    let success = vuuut_core::url::absolute(
        &state.site_url(),
        &vuuut_core::url::base(&s.paths.public_path(&format!("/events/paid/{}/", r.token))),
    ) + "?session={CHECKOUT_SESSION_ID}";
    let zone = event.tz(tz(state, &s));
    let label = format!("{} — {} ({})", event.title, rules::day_label(r.at(), zone), r.what());
    match vuuut_payments::create_shop_checkout_session(
        &cfg,
        &r.id,
        &label,
        r.price_cents,
        &s.currency,
        &r.email,
        &success,
        &back,
    )
    .await
    {
        Ok((_, url)) => Some(url),
        Err(e) => {
            tracing::warn!("events: Stripe checkout for {} failed: {}", r.r#ref, e.message());
            None
        }
    }
}

/// The attendee is back from Stripe: ask Stripe whether it was paid, for
/// this registration and this amount.
pub async fn settle_payment(state: &AppState, r: &repo::Registration, session: &str) -> bool {
    if r.payment_status == "paid" {
        return true;
    }
    let Some(cfg) = crate::ecom::stripe(state) else { return false };
    let Ok(v) = vuuut_payments::get_checkout_session(&cfg, session).await else { return false };
    let ok = v["payment_status"].as_str() == Some("paid")
        && v["client_reference_id"].as_str() == Some(r.id.as_str())
        && v["amount_total"].as_i64() == Some(r.price_cents);
    if !ok {
        return false;
    }
    let reference = v["payment_intent"].as_str().unwrap_or(session).to_string();
    let approval = repo::find_event(&state.db, &r.event_id).await.is_some_and(|e| e.approval != 0);
    // A hold that lapsed while paying is revived: they paid for it.
    let status = match r.status.as_str() {
        "confirmed" => "confirmed",
        _ if approval => "pending",
        _ => "confirmed",
    };
    if repo::set_paid(&state.db, &r.id, &reference, status).await.is_err() {
        return false;
    }
    if let Some(r) = repo::find_registration(&state.db, &r.id).await {
        announce(state, &r, true).await;
    }
    true
}

/// Cancel one registration and let the waitlist move up.
pub async fn cancel_registration(state: &AppState, r: &repo::Registration, by_attendee: bool) -> Result<(), String> {
    if r.status == "cancelled" {
        return Ok(());
    }
    repo::set_status(&state.db, &r.id, "cancelled")
        .await
        .map_err(|_| "That did not work. Please try again.".to_string())?;
    if let Some(after) = repo::find_registration(&state.db, &r.id).await {
        notify_cancelled(state, &after, by_attendee, "").await;
    }
    promote_waitlist(state, &r.event_id, r.at()).await;
    Ok(())
}

/// Move people up from the waitlist, first come first served, while their
/// whole party fits. Returns how many registrations were confirmed.
pub async fn promote_waitlist(state: &AppState, event_id: &str, occurrence: DateTime<Utc>) -> usize {
    let Some(event) = repo::find_event(&state.db, event_id).await else { return 0 };
    if event.status != "published" || occurrence <= Utc::now() {
        return 0;
    }
    let mut left = match rules::places_left(event.capacity, repo::taken(&state.db, event_id, occurrence).await.total) {
        Some(n) => n,
        None => i64::MAX,
    };
    let mut moved = 0;
    for w in repo::waitlist(&state.db, event_id, occurrence).await {
        if left <= 0 {
            break;
        }
        if w.quantity > left {
            continue;
        }
        let status = if event.approval != 0 { "pending" } else { "confirmed" };
        if repo::set_status(&state.db, &w.id, status).await.is_ok() {
            left -= w.quantity;
            moved += 1;
            if let Some(r) = repo::find_registration(&state.db, &w.id).await {
                notify_promoted(state, &event, &r).await;
            }
        }
    }
    moved
}

/// Cancel a whole event: every registration for a session still to come is
/// cancelled and emailed. Refunds are made in Stripe.
pub async fn cancel_event(state: &AppState, event: &repo::Event, reason: &str) -> Result<usize, String> {
    repo::set_event_status(&state.db, &event.id, "cancelled", reason)
        .await
        .map_err(|_| "The event could not be cancelled.".to_string())?;
    let now = Utc::now();
    let mut n = 0;
    for r in repo::for_event(&state.db, &event.id, None).await {
        if r.at() > now && r.status != "cancelled" {
            let _ = repo::set_status(&state.db, &r.id, "cancelled").await;
            if let Some(after) = repo::find_registration(&state.db, &r.id).await {
                notify_cancelled(state, &after, false, reason).await;
            }
            n += 1;
        }
    }
    Ok(n)
}

/// Cancel one session of a series: it becomes an exception date, and its
/// registrations are cancelled and emailed.
pub async fn cancel_session(
    state: &AppState,
    event: &repo::Event,
    at: DateTime<Utc>,
    reason: &str,
) -> Result<usize, String> {
    let s = settings(state);
    let zone = event.tz(tz(state, &s));
    repo::skip_session(&state.db, &event.id, at.with_timezone(&zone).date_naive())
        .await
        .map_err(|_| "That session could not be cancelled.".to_string())?;
    let mut n = 0;
    for r in repo::for_event(&state.db, &event.id, Some(at)).await {
        if r.status != "cancelled" {
            let _ = repo::set_status(&state.db, &r.id, "cancelled").await;
            if let Some(after) = repo::find_registration(&state.db, &r.id).await {
                notify_cancelled(state, &after, false, reason).await;
            }
            n += 1;
        }
    }
    Ok(n)
}

// ---------------------------------------------------------------------------
// email
// ---------------------------------------------------------------------------

fn wrap(site: &str, body: &str) -> String {
    format!(
        r#"<!doctype html><html><body style="margin:0;background:#f3f1ec;font-family:-apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif;color:#1b1d22">
<div style="max-width:560px;margin:28px auto;background:#fff;border-radius:18px;padding:30px 30px 26px;border:1px solid #e6e2da">
<p style="margin:0 0 20px;font-weight:700;font-size:17px;letter-spacing:-.01em">{site}</p>{body}</div>
<p style="text-align:center;color:#8a867d;font-size:12px;margin:0 0 28px">Sent by {site}</p></body></html>"#,
        site = esc(site)
    )
}

fn send(state: &AppState, to: &str, subject: String, html: String, text: String) {
    if to.is_empty() || to.ends_with("@example.com") {
        return;
    }
    let site_title = state.settings.get_str("title").unwrap_or_default();
    let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &site_title, &state.site_url());
    let to = to.to_string();
    tokio::spawn(async move {
        let msg = vuuut_mail::Message { to: to.clone(), subject, html, text };
        if let Err(e) = vuuut_mail::send(&cfg, &msg).await {
            tracing::warn!("events: mail to {to} failed: {}", e.message());
        }
    });
}

fn button(href: &str, label: &str) -> String {
    format!(
        r#"<p style="margin:0 0 18px"><a href="{}" style="display:inline-block;background:#2a3b8f;color:#fff;text-decoration:none;padding:12px 22px;border-radius:999px;font-weight:600">{}</a></p>"#,
        esc(href),
        esc(label)
    )
}

/// The facts table every email carries: `(html, text, event title)`.
async fn facts(
    state: &AppState,
    s: &Settings,
    r: &repo::Registration,
) -> (String, String, String, Option<repo::Event>) {
    let event = repo::find_event(&state.db, &r.event_id).await;
    let Some(e) = event.clone() else { return (String::new(), String::new(), "your event".into(), None) };
    let zone = e.tz(tz(state, s));
    let start = r.at();
    let end = start + e.length();
    let venue = match &e.venue_id {
        Some(v) => repo::find_venue(&state.db, v).await,
        None => None,
    };
    let place =
        venue.as_ref().map(|v| format!("{} — {}", v.name, v.full_address())).unwrap_or_else(|| e.location.clone());
    let mut rows: Vec<(&str, String)> =
        vec![("When", format!("{} ({})", rules::when_label(start, end, e.all_day != 0, zone), zone.name()))];
    if e.mode != "online" && !place.trim().is_empty() {
        rows.push(("Where", place));
    }
    if e.mode != "in_person" {
        rows.push((
            "Online",
            if r.status == "confirmed" && !e.online_url.is_empty() {
                e.online_url.clone()
            } else {
                "The joining link is on your registration page".into()
            },
        ));
    }
    rows.push(("Tickets", r.what()));
    if r.price_cents > 0 {
        rows.push((
            "Total",
            format!(
                "{}{}",
                rules::format_price(r.price_cents, &s.currency),
                match r.payment_status.as_str() {
                    "paid" => " · paid",
                    "refunded" => " · refunded",
                    _ => " · to pay",
                }
            ),
        ));
    }
    rows.push(("Reference", r.r#ref.clone()));
    let html = format!(
        r#"<table style="width:100%;border-collapse:collapse;margin:0 0 22px;font-size:15px">{}</table>"#,
        rows.iter().map(|(k, v)| format!(r#"<tr><td style="padding:9px 0;color:#77736b;width:96px;vertical-align:top;border-top:1px solid #efebe4">{k}</td><td style="padding:9px 0;border-top:1px solid #efebe4">{}</td></tr>"#, esc(v))).collect::<String>()
    );
    let text = rows.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("\n");
    (html, text, e.title.clone(), event)
}

/// After a sign-up is made, confirmed or paid: the attendee's email, and a
/// notice to the organiser and the address in Settings.
pub async fn announce(state: &AppState, r: &repo::Registration, staff_too: bool) {
    let s = settings(state);
    let site = state.settings.get_str("title").unwrap_or_default();
    let (table, text, title, event) = facts(state, &s, r).await;
    let page = attendee_url(state, &s, r);
    let (head, lede) = match r.status.as_str() {
        "pending" => {
            ("Request received", "Thanks — the organiser will confirm your place shortly, and we'll email you again.")
        }
        "waitlisted" => (
            "You're on the waitlist",
            "The event is full right now. If a place opens up, we'll email you straight away.",
        ),
        "awaiting_payment" | "cancelled" => return,
        _ => (
            "You're going!",
            "Your place is confirmed. Add it to your calendar, and keep this email — your reference gets you in.",
        ),
    };
    let body = format!(
        r#"<h1 style="font-size:24px;margin:0 0 6px">{head}</h1><p style="color:#55524b;margin:0 0 20px">{lede}</p>{table}{btn}<p style="color:#77736b;font-size:13px;margin:0">{policy}</p>"#,
        btn = button(&page, "Your registration"),
        policy = if s.cancel_hours > 0 {
            format!("Can't make it? Cancel from your registration page until {} hours before, so someone else can have your place.", s.cancel_hours)
        } else {
            "Can't make it? Cancel from your registration page so someone else can have your place.".into()
        },
    );
    send(
        state,
        &r.email,
        format!("{head}: {title}"),
        wrap(&site, &body),
        format!("{head}\n\n{text}\n\nYour registration: {page}"),
    );
    if staff_too {
        let organizer = event.as_ref().map(|e| e.organizer_email.clone()).unwrap_or_default();
        let admin =
            format!("{}/{}/events/registrations/{}/", state.site_url().trim_end_matches('/'), state.admin_slug(), r.id);
        let body = format!(
            r#"<h1 style="font-size:22px;margin:0 0 6px">New {kind}</h1><p style="color:#55524b;margin:0 0 20px">{n} · <a href="mailto:{e}">{e}</a></p>{table}{btn}"#,
            kind = match r.status.as_str() {
                "pending" => "sign-up — needs approval",
                "waitlisted" => "waitlist sign-up",
                _ => "registration",
            },
            n = esc(&r.name),
            e = esc(&r.email),
            btn = button(&admin, "Open in the admin"),
        );
        let subject = format!("New registration: {title} — {}", r.name);
        let mut sent: Vec<String> = Vec::new();
        for to in [organizer, s.notify_email.clone()] {
            if !to.is_empty() && !sent.contains(&to) {
                send(
                    state,
                    &to,
                    subject.clone(),
                    wrap(&site, &body),
                    format!("New registration\n\n{}\n{}\n\n{text}\n\n{admin}", r.name, r.email),
                );
                sent.push(to);
            }
        }
    }
}

pub async fn notify_cancelled(state: &AppState, r: &repo::Registration, by_attendee: bool, reason: &str) {
    let s = settings(state);
    let site = state.settings.get_str("title").unwrap_or_default();
    let (table, text, title, event) = facts(state, &s, r).await;
    let more = vuuut_core::url::absolute(&state.site_url(), &vuuut_core::url::base(&s.paths.public_path("/events/")));
    let why = if by_attendee {
        "As you asked, your registration is cancelled. Thanks for letting us know.".to_string()
    } else if reason.trim().is_empty() {
        "We're sorry — your registration has been cancelled.".to_string()
    } else {
        format!("We're sorry — {}", esc(reason.trim()))
    };
    let refund = if r.payment_status == "paid" && !by_attendee {
        r#"<p style="color:#55524b;margin:0 0 20px">You paid for this; the organiser will refund you.</p>"#
    } else {
        ""
    };
    let body = format!(
        r#"<h1 style="font-size:24px;margin:0 0 6px">Registration cancelled</h1><p style="color:#55524b;margin:0 0 20px">{why}</p>{refund}{table}{}"#,
        button(&more, "See other events")
    );
    send(
        state,
        &r.email,
        format!("Cancelled: {title}"),
        wrap(&site, &body),
        format!("Registration cancelled\n\n{text}"),
    );
    if by_attendee {
        let organizer = event.map(|e| e.organizer_email).unwrap_or_default();
        for to in [organizer, s.notify_email.clone()] {
            if !to.is_empty() {
                send(
                    state,
                    &to,
                    format!("Cancelled by {}: {title}", r.name),
                    wrap(
                        &site,
                        &format!("<h1 style=\"font-size:22px;margin:0 0 16px\">Cancelled by the attendee</h1>{table}"),
                    ),
                    text.clone(),
                );
            }
        }
    }
}

async fn notify_promoted(state: &AppState, event: &repo::Event, r: &repo::Registration) {
    let s = settings(state);
    let site = state.settings.get_str("title").unwrap_or_default();
    let (table, text, _, _) = facts(state, &s, r).await;
    let page = attendee_url(state, &s, r);
    let pay = r.price_cents > 0 && r.payment_status != "paid";
    let body = format!(
        r#"<h1 style="font-size:24px;margin:0 0 6px">A place opened up!</h1><p style="color:#55524b;margin:0 0 20px">You've moved off the waitlist{p}.</p>{table}{}"#,
        button(&page, if pay { "Pay and see your registration" } else { "Your registration" }),
        p = if r.status == "pending" { " — the organiser will confirm shortly" } else { "" },
    );
    send(
        state,
        &r.email,
        format!("You're in: {}", event.title),
        wrap(&site, &body),
        format!("A place opened up\n\n{text}\n\n{page}"),
    );
}

async fn remind(state: &AppState, r: &repo::Registration) {
    let s = settings(state);
    let site = state.settings.get_str("title").unwrap_or_default();
    let (table, text, title, event) = facts(state, &s, r).await;
    if event.as_ref().is_none_or(|e| e.status != "published") {
        repo::mark_reminded(&state.db, &r.id).await;
        return;
    }
    let page = attendee_url(state, &s, r);
    let body = format!(
        r#"<h1 style="font-size:24px;margin:0 0 6px">See you soon</h1><p style="color:#55524b;margin:0 0 20px">A reminder that {} is coming up.</p>{table}{}"#,
        esc(&title),
        button(&page, "Your registration")
    );
    send(state, &r.email, format!("Reminder: {title}"), wrap(&site, &body), format!("Reminder\n\n{text}\n\n{page}"));
    repo::mark_reminded(&state.db, &r.id).await;
}

/// An email from the organiser to everyone going to an event (or one
/// session). Only confirmed and pending attendees are written to. Returns
/// how many emails were queued.
pub async fn message_attendees(
    state: &AppState,
    event: &repo::Event,
    occurrence: Option<DateTime<Utc>>,
    subject: &str,
    message: &str,
    include_waitlist: bool,
) -> usize {
    let s = settings(state);
    let site = state.settings.get_str("title").unwrap_or_default();
    let mut sent: Vec<String> = Vec::new();
    for r in repo::for_event(&state.db, &event.id, occurrence).await {
        let ok = matches!(r.status.as_str(), "confirmed" | "pending") || (include_waitlist && r.status == "waitlisted");
        if !ok || r.at() < Utc::now() - Duration::days(1) || sent.contains(&r.email) {
            continue;
        }
        let page = attendee_url(state, &s, &r);
        let paragraphs: String = message
            .split("\n\n")
            .map(|p| {
                format!(r#"<p style="margin:0 0 14px;line-height:1.55">{}</p>"#, esc(p.trim()).replace('\n', "<br>"))
            })
            .collect();
        let body = format!(
            r#"<p style="color:#77736b;margin:0 0 8px;font-size:13px">About {}</p><h1 style="font-size:22px;margin:0 0 16px">{}</h1>{paragraphs}{}"#,
            esc(&event.title),
            esc(subject),
            button(&page, "Your registration")
        );
        send(
            state,
            &r.email,
            subject.to_string(),
            wrap(&site, &body),
            format!("{message}\n\nYour registration: {page}"),
        );
        sent.push(r.email.clone());
    }
    sent.len()
}

/// Once a minute, for the life of the process: release unpaid holds (and
/// move waitlists up into them), and send reminders that have come due.
pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        loop {
            let s = settings(&state);
            if s.enabled {
                for (event, at) in repo::expire_holds(&state.db).await {
                    tracing::info!("events: released an unpaid hold on {event}");
                    promote_waitlist(&state, &event, at).await;
                }
                if s.reminder_hours > 0 {
                    for r in repo::due_reminders(&state.db, s.reminder_hours).await {
                        remind(&state, &r).await;
                    }
                }
            }
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
    });
}
