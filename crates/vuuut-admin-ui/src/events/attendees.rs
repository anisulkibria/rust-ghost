//! Attendees and registrations.
//!
//! * One event's attendees (`/vuuut/events/{id}/attendees/`), for one
//!   session of a series (`?at=`): how full it is, the list with a check-in
//!   button on every row, a check-in box that takes a reference or a name,
//!   adding someone by hand, emailing everyone going, a printable guest list
//!   and the CSV.
//! * Every registration (`/vuuut/events/registrations/`) and one
//!   registration: confirm, waitlist, cancel, check in, mark paid or
//!   refunded, resend the confirmation, edit the contact, a private note.
//!
//! People's names and emails are personal data; these screens are staff
//! only. A `back` address on an action is followed only when it is one of
//! this tool's own pages.

use super::*;

/// Where an action returns to: a page of this tool, or the registration.
fn safe_back(back: Option<&String>, fallback: &str) -> String {
    back.filter(|b| {
        b.starts_with("/vuuut/events/")
            && !b.contains("//")
            && !b.contains('\\')
            && !b.contains('"')
            && !b.contains('<')
    })
    .cloned()
    .unwrap_or_else(|| fallback.to_string())
}

/// The session `?at=` names, else the next one, else the last.
fn chosen_session(e: &repo::Event, tz: chrono_tz::Tz, at: Option<&String>) -> Option<rules::Occurrence> {
    let now = Utc::now();
    if let Some(o) = at
        .and_then(|a| a.parse::<i64>().ok())
        .and_then(|a| DateTime::<Utc>::from_timestamp(a, 0))
        .and_then(|t| e.session_at(tz, t))
    {
        return Some(o);
    }
    e.next_session(tz, now)
        .or_else(|| e.sessions(tz, now - Duration::days(rules::HORIZON_DAYS), now).into_iter().last())
        .or_else(|| e.session_at(tz, e.start()))
}

fn status_filter(q: &HashMap<String, String>) -> &'static str {
    match q.get("status").map(String::as_str) {
        Some("confirmed") => "confirmed",
        Some("checked_in") => "checked_in",
        Some("waitlisted") => "waitlisted",
        Some("pending") => "pending",
        Some("cancelled") => "cancelled",
        Some("awaiting_payment") => "awaiting_payment",
        _ => "",
    }
}

pub(crate) async fn event_attendees(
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
    let s = events_settings(&state);
    let site_tz = zone(&state);
    let tz = e.tz(site_tz);
    let o = chosen_session(&e, site_tz, q.get("at")).unwrap_or(rules::Occurrence {
        start: e.start(),
        end: e.end(),
        index: 0,
    });
    let at_q = if e.is_series() { format!("?at={}", o.start.timestamp()) } else { String::new() };
    let here = format!("{BASE}{}/attendees/{at_q}", e.id);
    let all = repo::for_event(&state.db, &e.id, Some(o.start)).await;
    let t = repo::tally(&all);
    let filter = status_filter(&q);
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80).to_lowercase();
    let shown: Vec<&repo::Registration> = all
        .iter()
        .filter(|r| match filter {
            "" => r.status != "cancelled",
            "checked_in" => r.checked_in > 0,
            f => r.status == f,
        })
        .filter(|r| {
            search.is_empty()
                || r.name.to_lowercase().contains(&search)
                || r.email.to_lowercase().contains(&search)
                || r.r#ref.to_lowercase().contains(&search)
        })
        .collect();
    let tickets = repo::tickets(&state.db, &e.id).await;
    // The series' session picker: the next dozen, the chosen one, and a few past.
    let now = Utc::now();
    let session_picker = if e.is_series() {
        let mut list = e.sessions(site_tz, now - Duration::days(60), now + Duration::days(rules::HORIZON_DAYS));
        list.truncate(40);
        if !list.iter().any(|x| x.start == o.start) {
            list.push(o);
            list.sort_by_key(|x| x.start);
        }
        let opts: String = list
            .iter()
            .map(|x| {
                format!(
                    r#"<option value="{ts}"{sel}>{w}{past}</option>"#,
                    ts = x.start.timestamp(),
                    sel = if x.start == o.start { " selected" } else { "" },
                    w = esc(&rules::when_label(x.start, x.end, e.all_day != 0, tz)),
                    past = if x.end < now { " (past)" } else { "" },
                )
            })
            .collect();
        format!(
            r#"<form method="get" action="{BASE}{id}/attendees/" class="ev-session-pick" data-autosubmit><label class="field fixed" style="margin:0"><select name="at" onchange="this.form.submit()">{opts}</select><span>Session</span>{SELECT_CARET}</label><noscript><button class="btn tonal small">Show</button></noscript></form>"#,
            id = esc(&e.id)
        )
    } else {
        String::new()
    };
    let seg = |key: &str, label: &str, n: Option<i64>| {
        let mut u = format!("{BASE}{}/attendees/?status={key}", e.id);
        if e.is_series() {
            u.push_str(&format!("&amp;at={}", o.start.timestamp()));
        }
        format!(
            r#"<a class="seg{on}" href="{u}">{label}{c}</a>"#,
            on = if key == filter { " on" } else { "" },
            c = n.map(|n| format!(" <span class=\"muted\">{n}</span>")).unwrap_or_default()
        )
    };
    let count = |st: &str| all.iter().filter(|r| r.status == st).count() as i64;
    let rows: String = shown
        .iter()
        .map(|r| {
            let (chip, label) = reg_chip(&r.status);
            let inn = r.checked_in > 0;
            let checkin = if matches!(r.status.as_str(), "confirmed" | "pending" | "awaiting_payment") {
                format!(
                    r#"<form method="post" action="{REGS}{id}/action/"><input type="hidden" name="action" value="{act}"><input type="hidden" name="back" value="{back}"><button class="ev-checkin{on}" type="submit" title="{tt}">{ic}<span>{lbl}</span></button></form>"#,
                    id = esc(&r.id),
                    act = if inn { "checkout" } else { "checkin" },
                    back = esc(&here),
                    on = if inn { " on" } else { "" },
                    tt = if inn { "Undo check-in" } else { "Check in" },
                    ic = svg(if inn { "check" } else { "checkin" }),
                    lbl = if inn { if r.quantity > 1 { format!("{}/{} in", r.checked_in, r.quantity) } else { "In".into() } } else { "Check in".into() },
                )
            } else if r.status == "waitlisted" {
                format!(r#"<form method="post" action="{REGS}{id}/action/"><input type="hidden" name="action" value="confirm"><input type="hidden" name="back" value="{back}"><button class="btn tonal small" type="submit">Give a place</button></form>"#, id = esc(&r.id), back = esc(&here))
            } else if r.status == "pending" {
                String::new()
            } else {
                String::new()
            };
            let approve = if r.status == "pending" {
                format!(r#"<form method="post" action="{REGS}{id}/action/"><input type="hidden" name="action" value="confirm"><input type="hidden" name="back" value="{back}"><button class="btn tonal small" type="submit">{ok} Approve</button></form>"#, id = esc(&r.id), back = esc(&here), ok = svg("check"))
            } else {
                String::new()
            };
            format!(
                r#"<div class="row dr-listing ev-att{dim}"><span class="ev-avatar">{ini}</span><div class="body"><span class="title"><a href="{REGS}{id}/">{name}</a> <span class="chip {chip}">{label}</span>{paid}</span>
<span class="detail">{email}{phone} · {what} · <span class="ev-mono">{rf}</span>{answers}</span></div><div class="trailing dr-actions">{approve}{checkin}</div></div>"#,
                dim = if r.status == "cancelled" { " is-off" } else { "" },
                ini = esc(&initials(&r.name)),
                id = esc(&r.id),
                name = esc(&r.name),
                paid = match r.payment_status.as_str() { "paid" => r#" <span class="chip published">Paid</span>"#.to_string(), "unpaid" if r.price_cents > 0 => format!(r#" <span class="chip tonal">{} due</span>"#, esc(&rules::format_price(r.price_cents, &s.currency))), _ => String::new() },
                email = esc(&r.email),
                phone = if r.phone.is_empty() { String::new() } else { format!(" · {}", esc(&r.phone)) },
                what = esc(&r.what()),
                rf = esc(&r.r#ref),
                answers = if r.answers().is_empty() { String::new() } else { format!(r#" · <span title="{}">{} answer{}</span>"#, esc(&r.answers().iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("\n")), r.answers().len(), if r.answers().len() == 1 { "" } else { "s" }) },
            )
        })
        .collect();
    let left = rules::places_left(e.capacity, t.total);
    let ticket_select = if e.registration == "tickets" && !tickets.is_empty() {
        let opts: String = tickets
            .iter()
            .map(|tk| {
                format!(
                    r#"<option value="{}">{} — {}</option>"#,
                    esc(&tk.id),
                    esc(&tk.name),
                    esc(&rules::format_price(tk.price_cents, &s.currency))
                )
            })
            .collect();
        format!(
            r#"<label class="field fixed"><select name="ticket">{opts}</select><span>Ticket</span>{SELECT_CARET}</label>"#
        )
    } else {
        String::new()
    };
    let add_form = format!(
        r#"<details class="card padded ev-panel"><summary><span class="ic tint-blue">{ic}</span><b>Add an attendee</b><span class="muted">Sign someone up by hand — at the door, by phone</span></summary>
<form method="post" action="{BASE}{id}/attendees/"><input type="hidden" name="at" value="{at}"><div class="ec-grid2"><label class="field"><input name="name" required maxlength="120" placeholder=" "><span>Name</span></label>
<label class="field"><input name="email" type="email" required maxlength="191" placeholder=" "><span>Email</span></label></div>
<div class="ec-grid3"><label class="field"><input name="phone" maxlength="40" placeholder=" "><span>Phone (optional)</span></label>{ticket_select}<label class="field"><input name="quantity" type="number" min="1" max="50" value="1"><span>Places</span></label></div>
<div class="ev-inline">{email}{force}{inn}</div><button class="btn" type="submit">{add} Add attendee</button></form></details>"#,
        ic = svg("person"),
        id = esc(&e.id),
        at = o.start.timestamp(),
        email = super::editor::check("send_email", "1", "Email them a confirmation", true),
        force = super::editor::check("force", "1", "Allow over capacity", false),
        inn = super::editor::check("checked_in", "1", "Check them in now", false),
        add = svg("add"),
    );
    let message_form = format!(
        r#"<details class="card padded ev-panel"><summary><span class="ic tint-purple">{ic}</span><b>Email attendees</b><span class="muted">Directions, a change, what to bring — to everyone going{sess}</span></summary>
<form method="post" action="{BASE}{id}/message/"><input type="hidden" name="at" value="{at}"><label class="field"><input name="subject" required maxlength="160" placeholder=" " value="About {title}"><span>Subject</span></label>
<label class="field"><textarea name="message" rows="5" required maxlength="8000" placeholder=" "></textarea><span>Message</span></label>
<div class="ev-inline">{wl}{allsess}</div><button class="btn" type="submit" data-confirm="Send this email?|It goes to everyone going{sess}.">{send} Send</button></form></details>"#,
        ic = svg("mail"),
        id = esc(&e.id),
        at = o.start.timestamp(),
        title = esc(&e.title),
        sess = if e.is_series() { " this session" } else { "" },
        wl = super::editor::check("include_waitlist", "1", "Include the waitlist", false),
        allsess = if e.is_series() {
            super::editor::check("all_sessions", "1", "Every session, not just this one", false)
        } else {
            String::new()
        },
        send = svg("send"),
    );
    let cancel_session = if e.is_series() && o.start > now {
        format!(
            r#"<details class="card padded ev-panel"><summary><span class="ic tint-red">{ic}</span><b>Cancel this session</b><span class="muted">Only this date — the rest of the series goes ahead</span></summary>
<form method="post" action="{BASE}{id}/session/cancel/"><input type="hidden" name="at" value="{at}"><label class="field"><textarea name="reason" rows="2" maxlength="300" placeholder=" "></textarea><span>Why (sent to attendees)</span></label>
<button class="btn danger" type="submit" data-confirm="Cancel this session?|Its {n} attendee(s) are emailed.">Cancel session</button></form></details>"#,
            ic = svg("close"),
            id = esc(&e.id),
            at = o.start.timestamp(),
            n = all.iter().filter(|r| r.status != "cancelled").count(),
        )
    } else {
        String::new()
    };
    let checked_pct = if t.total > 0 { t.checked_in * 100 / t.total } else { 0 };
    page_for_role(
        actor.role,
        &format!("Attendees — {}", e.title),
        "tools",
        Some(&actor.user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="{BASE}{id}/" title="Back to the event">{back}</a>
<div><h1>{title}</h1><p class="sub">{when}{place}</p></div><div class="actions"><button class="btn text" type="button" onclick="window.print()">{print} Print list</button><a class="btn text" href="{BASE}{id}/attendees.csv{at_q}">{dl} CSV</a><a class="btn tonal" href="{BASE}{id}/">{edit} Edit event</a></div></header>
{tabs}{banner}{session_picker}
<div class="dr-tiles rise" style="--i:2">{a}{b}{c}{d}</div>
<form class="card padded ev-door rise" style="--i:3" method="post" action="{BASE}{id}/checkin/"><input type="hidden" name="at" value="{ts}"><span class="ic tint-green">{ci}</span>
<label class="field" style="margin:0;flex:1"><input name="code" placeholder=" " required maxlength="120" autocomplete="off" autofocus><span>Check in by reference (EV-…), email or full name</span></label><button class="btn" type="submit">{ok} Check in</button></form>
<div class="ev-toolbar rise" style="--i:3"><div class="seg-bar">{s1}{s2}{s3}{s4}{s5}{s6}</div>
<form class="ev-search" method="get" action="{BASE}{id}/attendees/"><input type="hidden" name="status" value="{filter}">{at_hidden}<label class="field" style="margin:0"><input name="q" value="{qv}" placeholder=" " maxlength="80"><span>Search attendees</span></label></form></div>
<div class="rise ev-print" style="--i:4">{list}</div>
<div class="ev-panels">{add_form}{message_form}{cancel_session}</div>"#,
            id = esc(&e.id),
            back = svg("chevron"),
            title = esc(&e.title),
            when = esc(&rules::when_label(o.start, o.end, e.all_day != 0, tz)),
            place = { let n = Names::load(&state).await; let p = n.place(&e); if p.is_empty() { String::new() } else { format!(" · {}", esc(&p)) } },
            print = svg("file"),
            dl = svg("import"),
            edit = svg("edit"),
            tabs = tabs_for(&state, "events", &actor).await,
            banner = flash_banner(&q),
            a = tile("Going", &t.total.to_string(), &match left { Some(l) => format!("{l} of {} places left", e.capacity), None => "No limit on places".into() }, None, "group", "blue"),
            b = tile("Checked in", &t.checked_in.to_string(), &format!("{checked_pct}% of those going"), None, "checkin", "green"),
            c = tile("Waitlist", &t.waitlisted.to_string(), if e.waitlist != 0 { "Moved up automatically when places free" } else { "The waitlist is off for this event" }, None, "history", "purple"),
            d = tile("To approve", &count("pending").to_string(), if e.approval != 0 { "Sign-ups wait for you" } else { "Sign-ups are confirmed at once" }, None, "check", if count("pending") > 0 { "amber" } else { "slate" }),
            ts = o.start.timestamp(),
            ci = svg("checkin"),
            ok = svg("check"),
            s1 = seg("", "Everyone", Some(all.iter().filter(|r| r.status != "cancelled").count() as i64)),
            s2 = seg("confirmed", "Going", Some(count("confirmed"))),
            s3 = seg("checked_in", "Checked in", Some(all.iter().filter(|r| r.checked_in > 0).count() as i64)),
            s4 = seg("waitlisted", "Waitlist", Some(count("waitlisted"))),
            s5 = seg("pending", "To approve", Some(count("pending"))),
            s6 = seg("cancelled", "Cancelled", Some(count("cancelled"))),
            at_hidden = if e.is_series() { format!(r#"<input type="hidden" name="at" value="{}">"#, o.start.timestamp()) } else { String::new() },
            qv = esc(&search),
            list = if rows.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">Nobody here yet.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{rows}</div>"#) },
        ),
        true,
    )
    .into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct AddForm {
    at: i64,
    name: String,
    email: String,
    phone: String,
    ticket: String,
    quantity: i64,
    send_email: String,
    force: String,
    checked_in: String,
}

/// Sign someone up from the admin.
pub(crate) async fn attendee_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<AddForm>,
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
    let back = format!("{BASE}{id}/attendees/{}", if e.is_series() { format!("?at={}", f.at) } else { String::new() });
    let Some(at) = DateTime::<Utc>::from_timestamp(f.at, 0) else {
        return flash_to(&back, "error", "Choose a session.");
    };
    let mut form: HashMap<String, String> = HashMap::new();
    form.insert("name".into(), f.name.clone());
    form.insert("email".into(), f.email.clone());
    form.insert("phone".into(), f.phone.clone());
    let q = f.quantity.clamp(1, 50).to_string();
    let ticket_ids: Vec<String> = if e.registration == "tickets" {
        let ids: Vec<String> = repo::tickets(&state.db, &e.id).await.into_iter().map(|t| t.id).collect();
        let pick = if ids.contains(&f.ticket) { f.ticket.clone() } else { ids.first().cloned().unwrap_or_default() };
        form.insert(format!("qty_{pick}"), q.clone());
        ids
    } else {
        form.insert("quantity".into(), q);
        Vec::new()
    };
    let input = match rules::RegistrationInput::from_form(&form, &[], &ticket_ids, false, 50) {
        Ok(i) => i,
        Err(m) => return flash_to(&back, "error", &m),
    };
    // Staff sign-ups are confirmed; the confirmation email is optional.
    let res = vuuut_api::events::register(&state, &e, at, &input, None, "staff", f.force == "1").await;
    match res {
        Ok(vuuut_api::events::Registered::Done(r)) | Ok(vuuut_api::events::Registered::Pay(r, _)) => {
            if f.checked_in == "1" {
                let _ = repo::check_in(&state.db, &r.id, r.quantity).await;
            }
            if f.send_email == "1" {
                if let Some(after) = repo::find_registration(&state.db, &r.id).await {
                    vuuut_api::events::announce(&state, &after, false).await;
                }
            }
            flash_to(&back, "ok", &format!("{} added ({}).", r.name, r.r#ref))
        }
        Err(m) => flash_to(&back, "error", &m),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct CheckinForm {
    at: i64,
    code: String,
}

/// The door: a reference, an email or a full name checks that person in.
pub(crate) async fn event_checkin(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<CheckinForm>,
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
    let back = format!("{BASE}{id}/attendees/{}", if e.is_series() { format!("?at={}", f.at) } else { String::new() });
    let code = vuuut_core::directory::clean(&f.code, 120);
    if code.is_empty() {
        return flash_to(&back, "error", "Type a reference, an email or a name.");
    }
    let at = DateTime::<Utc>::from_timestamp(f.at, 0);
    let regs = repo::for_event(&state.db, &e.id, if e.is_series() { at } else { None }).await;
    let norm = rules::normalize_ref(&code);
    let lower = code.to_lowercase();
    let found: Vec<&repo::Registration> = regs
        .iter()
        .filter(|r| r.status != "cancelled")
        .filter(|r| {
            r.r#ref.replace('-', "") == norm.replace('-', "") || r.email == lower || r.name.to_lowercase() == lower
        })
        .collect();
    match found.as_slice() {
        [] => {
            // The reference may be for another session or event.
            if let Some(other) = repo::registration_by_ref(&state.db, &norm).await {
                let what = if other.event_id == e.id { "another session of this event" } else { "a different event" };
                return flash_to(&back, "error", &format!("{} is registered for {what}.", other.name));
            }
            flash_to(&back, "error", &format!("Nobody matching “{code}” is registered for this session."))
        }
        [r] => {
            if r.status == "waitlisted" {
                return flash_to(
                    &back,
                    "error",
                    &format!("{} is on the waitlist, not confirmed. Give them a place first.", r.name),
                );
            }
            if r.checked_in >= r.quantity {
                return flash_to(&back, "ok", &format!("{} was already checked in.", r.name));
            }
            match repo::check_in(&state.db, &r.id, r.quantity).await {
                Ok(()) => flash_to(
                    &back,
                    "ok",
                    &format!(
                        "✓ {} checked in{}{}.",
                        r.name,
                        if r.quantity > 1 { format!(" — {} places", r.quantity) } else { String::new() },
                        if r.payment_status == "unpaid" && r.price_cents > 0 {
                            format!(
                                " · {} still to pay",
                                rules::format_price(r.price_cents, &events_settings(&state).currency)
                            )
                        } else {
                            String::new()
                        }
                    ),
                ),
                Err(_) => flash_to(&back, "error", "That did not work."),
            }
        }
        many => flash_to(&back, "error", &format!("{} people match “{code}” — use their reference.", many.len())),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct MessageForm {
    at: i64,
    subject: String,
    message: String,
    include_waitlist: String,
    all_sessions: String,
}

pub(crate) async fn event_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<MessageForm>,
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
    let back = format!("{BASE}{id}/attendees/{}", if e.is_series() { format!("?at={}", f.at) } else { String::new() });
    let subject = vuuut_core::directory::clean(&f.subject, 160);
    let message = vuuut_core::directory::clean_text(&f.message, 8000);
    if subject.is_empty() || message.is_empty() {
        return flash_to(&back, "error", "Write a subject and a message.");
    }
    let occurrence =
        if e.is_series() && f.all_sessions != "1" { DateTime::<Utc>::from_timestamp(f.at, 0) } else { None };
    let n = vuuut_api::events::message_attendees(&state, &e, occurrence, &subject, &message, f.include_waitlist == "1")
        .await;
    flash_to(&back, "ok", &format!("Sent to {n} attendee{}.", if n == 1 { "" } else { "s" }))
}

pub(crate) async fn attendees_csv(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(e) = repo::find_event(&state.db, &id).await else { return StatusCode::NOT_FOUND.into_response() };
    let occurrence = if e.is_series() { chosen_session(&e, zone(&state), q.get("at")).map(|o| o.start) } else { None };
    let rows = repo::for_event(&state.db, &e.id, occurrence).await;
    let n = Names::load(&state).await;
    csv_response(&state, &rows, &n, &format!("attendees-{}", e.slug))
}

// ---------------------------------------------------------------------------
// every registration
// ---------------------------------------------------------------------------

pub(crate) async fn registrations_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = events_settings(&state);
    let tz = zone(&state);
    let n = Names::load(&state).await;
    let filter = status_filter(&q);
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let page = q.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).clamp(1, 10_000);
    let per = 50;
    let (rows, total) = repo::browse(
        &state.db,
        &repo::Query {
            status: Some(filter).filter(|f| !f.is_empty()),
            search: Some(search.as_str()),
            limit: per,
            offset: (page - 1) * per,
            ..Default::default()
        },
    )
    .await;
    let seg = |key: &str, label: &str| {
        format!(
            r#"<a class="seg{on}" href="{REGS}?status={key}">{label}</a>"#,
            on = if key == filter { " on" } else { "" }
        )
    };
    let pager = if total > per {
        let last = (total + per - 1) / per;
        let link =
            |p: i64| format!("{REGS}?status={filter}&amp;q={}&amp;page={p}", vuuut_core::social_media::encode(&search));
        format!(
            r#"<div class="ev-pager">{prev}<span class="muted">Page {page} of {last}</span>{next}</div>"#,
            prev = if page > 1 {
                format!(r#"<a class="btn text small" href="{}">← Newer</a>"#, link(page - 1))
            } else {
                String::new()
            },
            next = if page < last {
                format!(r#"<a class="btn text small" href="{}">Older →</a>"#, link(page + 1))
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };
    page_for_role(
        actor.role,
        "Registrations",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="ev-toolbar rise" style="--i:2"><div class="seg-bar">{a}{b}{c}{d}{e}{f}</div>
<form class="ev-search" method="get" action="{REGS}"><input type="hidden" name="status" value="{filter}"><label class="field" style="margin:0"><input name="q" value="{qv}" placeholder=" " maxlength="80"><span>Name, email or reference</span></label></form></div>
<p class="muted dr-lead">{count}</p><div class="rise" style="--i:3">{list}</div>{pager}"#,
            head = crate::tools::tool_head_back("events", BASE, None, &format!(r#"<a class="btn text" href="{BASE}export.csv">{} Export CSV</a>"#, svg("import"))),
            tabs = tabs_for(&state, "registrations", &actor).await,
            banner = flash_banner(&q),
            a = seg("", "All"),
            b = seg("confirmed", "Going"),
            c = seg("pending", "To approve"),
            d = seg("waitlisted", "Waitlist"),
            e = seg("awaiting_payment", "Awaiting payment"),
            f = seg("cancelled", "Cancelled"),
            qv = esc(&search),
            count = esc(&countable(total, "registration")),
            list = if rows.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">No registrations here.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{}</div>"#, rows.iter().map(|r| reg_row(r, &n, tz, &s)).collect::<String>()) },
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn registration_detail(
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
        return not_found_page_for(actor.role, &actor.user, "That registration could not be found.");
    }
    let Some(r) = repo::find_registration(&state.db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That registration could not be found.");
    };
    let e = repo::find_event(&state.db, &r.event_id).await;
    let s = events_settings(&state);
    let site_tz = zone(&state);
    let tz = e.as_ref().map(|e| e.tz(site_tz)).unwrap_or(site_tz);
    let (chip, label) = reg_chip(&r.status);
    let act = |action: &str, text: &str, style: &str, confirm: &str| {
        format!(
            r#"<form method="post" action="{REGS}{id}/action/"{c}><input type="hidden" name="action" value="{action}"><button class="btn {style} small" type="submit">{text}</button></form>"#,
            id = esc(&r.id),
            c = if confirm.is_empty() { String::new() } else { format!(r#" data-confirm="{}""#, esc(confirm)) },
        )
    };
    let mut actions = Vec::new();
    match r.status.as_str() {
        "pending" => actions.push(act("confirm", "Approve", "", "")),
        "waitlisted" => actions.push(act("confirm", "Give them a place", "", "")),
        "awaiting_payment" => actions.push(act("confirm", "Confirm without payment", "tonal", "")),
        "cancelled" => actions.push(act("confirm", "Restore", "tonal", "")),
        _ => {}
    }
    if matches!(r.status.as_str(), "confirmed" | "pending") {
        actions.push(if r.checked_in > 0 {
            act("checkout", "Undo check-in", "tonal", "")
        } else {
            act("checkin", "Check in", "tonal", "")
        });
        actions.push(act("waitlist", "Move to waitlist", "text", ""));
    }
    if r.price_cents > 0 {
        match r.payment_status.as_str() {
            "paid" => actions.push(act(
                "refunded",
                "Mark refunded",
                "text",
                "Mark as refunded?|Refund the money in Stripe yourself; this only records it.",
            )),
            _ => actions.push(act("paid", "Mark paid", "text", "")),
        }
    }
    if r.status != "cancelled" {
        actions.push(act("resend", "Resend confirmation", "text", ""));
        actions.push(act(
            "cancel",
            "Cancel registration",
            "text danger",
            "Cancel this registration?|They are emailed, and the waitlist moves up.",
        ));
    }
    let facts: Vec<(&str, String)> = vec![
        ("Event", e.as_ref().map(|e| e.title.clone()).unwrap_or_else(|| "Deleted event".into())),
        (
            "Session",
            e.as_ref().map(|e| rules::when_label(r.at(), r.at() + e.length(), e.all_day != 0, tz)).unwrap_or_default(),
        ),
        ("Tickets", r.what()),
        (
            "Total",
            if r.price_cents > 0 {
                format!("{} · {}", rules::format_price(r.price_cents, &s.currency), r.payment_status)
            } else {
                "Free".into()
            },
        ),
        (
            "Checked in",
            if r.checked_in > 0 {
                format!(
                    "{} of {} · {}",
                    r.checked_in,
                    r.quantity,
                    r.checked_in_at
                        .as_deref()
                        .and_then(repo::parse_time)
                        .map(|d| d.with_timezone(&tz).format("%-d %b %H:%M").to_string())
                        .unwrap_or_default()
                )
            } else {
                "Not yet".into()
            },
        ),
        ("Reference", r.r#ref.clone()),
        (
            "Signed up",
            format!(
                "{} · via {}",
                r.created().with_timezone(&tz).format("%-d %b %Y %H:%M"),
                if r.source == "staff" { "the admin" } else { "the site" }
            ),
        ),
    ];
    let facts_html: String = facts.iter().map(|(k, v)| format!(r#"<div class="row"><div class="body"><span class="detail">{k}</span><span class="title">{}</span></div></div>"#, esc(v))).collect();
    let answers: String = r.answers().iter().map(|(k, v)| format!(r#"<div class="row"><div class="body"><span class="detail">{}</span><span class="title ev-pre">{}</span></div></div>"#, esc(k), esc(v))).collect();
    let page_link = vuuut_api::events::attendee_url(&state, &s, &r);
    page_for_role(
        actor.role,
        &r.name,
        "tools",
        Some(&actor.user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="{back}" title="Back">{chev}</a>
<div><h1>{name} <span class="chip {chip}">{label}</span></h1><p class="sub">{rf} · <a href="mailto:{email}">{email}</a></p></div>
<div class="actions"><a class="btn text" href="{page_link}" target="_blank" rel="noopener">{open} Their page</a></div></header>
{tabs}{banner}<div class="ev-reg-actions rise" style="--i:2">{actions}</div>
<div class="dr-split rise" style="--i:3"><div><div class="section">Registration</div><div class="card rows">{facts_html}</div>
{answers_block}</div>
<div><div class="section">Contact</div><form class="card padded" method="post" action="{REGS}{id}/"><label class="field"><input name="name" value="{name}" required maxlength="120" placeholder=" "><span>Name</span></label>
<label class="field"><input name="email" type="email" value="{email}" required maxlength="191" placeholder=" "><span>Email</span></label>
<label class="field"><input name="phone" value="{phone}" maxlength="40" placeholder=" "><span>Phone</span></label>
<label class="field"><textarea name="internal_note" rows="4" maxlength="4000" placeholder=" ">{note}</textarea><span>Private note (staff only)</span></label>
<div style="display:flex;justify-content:space-between;align-items:center"><button class="btn text danger small" type="submit" form="ev-reg-delete">{del} Delete</button><button class="btn" type="submit">{check} Save</button></div></form>
<form method="post" action="{REGS}{id}/delete/" id="ev-reg-delete" data-confirm="Delete this registration?|It is removed for good, without emailing them. To tell them, cancel it instead."></form></div></div>"#,
            back = e.as_ref().map(|e| format!("{BASE}{}/attendees/{}", esc(&e.id), if e.is_series() { format!("?at={}", r.at().timestamp()) } else { String::new() })).unwrap_or_else(|| REGS.to_string()),
            chev = svg("chevron"),
            name = esc(&r.name),
            rf = esc(&r.r#ref),
            email = esc(&r.email),
            page_link = esc(&page_link),
            open = svg("open"),
            tabs = tabs_for(&state, "registrations", &actor).await,
            banner = flash_banner(&q),
            actions = actions.join(""),
            answers_block = if answers.is_empty() { String::new() } else { format!(r#"<div class="section">Answers</div><div class="card rows">{answers}</div>"#) },
            id = esc(&r.id),
            phone = esc(&r.phone),
            note = esc(&r.internal_note),
            del = svg("delete"),
            check = svg("check"),
        ),
        true,
    )
    .into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct ContactForm {
    name: String,
    email: String,
    phone: String,
    internal_note: String,
}

pub(crate) async fn registration_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<ContactForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{REGS}{id}/");
    if !vuuut_core::ids::is_objectid(&id) || repo::find_registration(&state.db, &id).await.is_none() {
        return flash_to(REGS, "error", "That registration could not be found.");
    }
    let name = vuuut_core::directory::clean(&f.name, 120);
    let email = vuuut_core::directory::clean(&f.email, 191).to_lowercase();
    if name.chars().count() < 2 || !vuuut_core::directory::is_email(&email) {
        return flash_to(&back, "error", "Give a name and a valid email.");
    }
    let Some(phone) = vuuut_core::directory::clean_phone(&f.phone) else {
        return flash_to(&back, "error", "That phone number does not look right.");
    };
    if repo::update_contact(&state.db, &id, &name, &email, &phone).await.is_err()
        || repo::set_note(&state.db, &id, &vuuut_core::directory::clean_text(&f.internal_note, 4000)).await.is_err()
    {
        return flash_to(&back, "error", "That could not be saved.");
    }
    flash_to(&back, "ok", "Saved.")
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct ActionForm {
    action: String,
    back: String,
}

pub(crate) async fn registration_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<ActionForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let own = format!("{REGS}{id}/");
    let back = safe_back(Some(&f.back).filter(|b| !b.is_empty()), &own);
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(REGS, "error", "That registration could not be found.");
    }
    let Some(r) = repo::find_registration(&state.db, &id).await else {
        return flash_to(REGS, "error", "That registration could not be found.");
    };
    let done = |msg: &str| flash_to(&back, "ok", msg);
    let failed = || flash_to(&back, "error", "That did not work.");
    match f.action.as_str() {
        "confirm" => {
            if repo::set_status(&state.db, &r.id, "confirmed").await.is_err() {
                return failed();
            }
            if let Some(after) = repo::find_registration(&state.db, &r.id).await {
                vuuut_api::events::announce(&state, &after, false).await;
            }
            done(&format!("{} is confirmed and has been emailed.", r.name))
        }
        "waitlist" => {
            if repo::set_status(&state.db, &r.id, "waitlisted").await.is_err() {
                return failed();
            }
            done(&format!("{} moved to the waitlist.", r.name))
        }
        "cancel" => match vuuut_api::events::cancel_registration(&state, &r, false).await {
            Ok(()) => done(&format!("{}'s registration is cancelled; they've been emailed.", r.name)),
            Err(m) => flash_to(&back, "error", &m),
        },
        "checkin" => match repo::check_in(&state.db, &r.id, r.quantity).await {
            Ok(()) => done(&format!("✓ {} checked in.", r.name)),
            Err(_) => failed(),
        },
        "checkout" => match repo::check_in(&state.db, &r.id, 0).await {
            Ok(()) => done(&format!("{}'s check-in undone.", r.name)),
            Err(_) => failed(),
        },
        "paid" | "refunded" | "unpaid" => match repo::set_payment_status(&state.db, &r.id, &f.action).await {
            Ok(()) => done(&format!("Marked {}.", f.action)),
            Err(_) => failed(),
        },
        "resend" => {
            vuuut_api::events::announce(&state, &r, false).await;
            done(&format!("Confirmation sent to {}.", r.email))
        }
        _ => flash_to(&back, "error", "Unknown action."),
    }
}

pub(crate) async fn registration_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(REGS, "error", "That registration could not be found.");
    }
    let r = repo::find_registration(&state.db, &id).await;
    match repo::delete_registration(&state.db, &id).await {
        Ok(()) => {
            if let Some(r) = r {
                vuuut_api::events::promote_waitlist(&state, &r.event_id, r.at()).await;
            }
            flash_to(REGS, "ok", "Registration deleted.")
        }
        Err(_) => flash_to(REGS, "error", "That could not be deleted."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_action_only_returns_to_this_tools_own_pages() {
        let ok = "/vuuut/events/abc/attendees/?at=1".to_string();
        assert_eq!(safe_back(Some(&ok), "/x"), ok);
        for bad in [
            "https://evil.example/",
            "//evil.example/ghost/events/",
            "/vuuut/events//evil",
            "/vuuut/members/",
            "/vuuut/events/\"><script>",
        ] {
            assert_eq!(safe_back(Some(&bad.to_string()), "/fallback"), "/fallback", "{bad}");
        }
    }

    #[test]
    fn a_forged_status_filter_shows_everyone() {
        let q: HashMap<String, String> = [("status".to_string(), "1' OR '1'='1".to_string())].into_iter().collect();
        assert_eq!(status_filter(&q), "");
    }
}
