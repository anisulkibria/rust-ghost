//! "Load sample events": a small arts-and-community programme — a weekly run
//! club, a ticketed pottery workshop, a monthly meetup with a waitlist, an
//! online webinar, a two-day market, a weekend retreat that needs approval,
//! a members-only breakfast, one past event, one cancelled and one draft —
//! in four calendars and three venues, with attendees, so the Overview, the
//! Calendar, check-in and a theme can be seen working at once. Attendees are
//! `@example.com` addresses and are never emailed.

use super::*;
use vuuut_core::dummies::{document, Block, Block::*};

const IMG: &str = "https://images.unsplash.com/photo-";

const CALS: &[(&str, &str, &str)] = &[
    ("Workshops", "amber", "Hands-on sessions in small groups — make something and take it home."),
    ("Talks", "blue", "Meetups, talks and conversations with people doing interesting work."),
    ("Community", "green", "Free get-togethers, markets and volunteer days for everyone."),
    ("Online", "purple", "Join from anywhere — webinars and live streams."),
];

const VENUES: &[(&str, &str, &str, &str, i64, &str)] = &[
    ("The Glasshouse", "14 Willow Lane", "Bath", "United Kingdom", 120, "Step-free entrance on Willow Lane. The nearest car park is Charlotte Street, a five-minute walk."),
    ("Northside Community Hall", "2 Mill Street", "Bristol", "United Kingdom", 60, "Bike racks at the front; tea and coffee are always on."),
    ("Riverside Park", "Riverside Walk", "Bath", "United Kingdom", 0, "Meet by the bandstand. In heavy rain we'll post any change on this page."),
];

struct Ev {
    title: &'static str,
    cal: usize,
    venue: Option<usize>,
    image: &'static str,
    /// Days from today, local start hour and minute, length in minutes.
    day: i64,
    at: (u32, u32),
    minutes: i64,
    all_day_days: i64,
    repeat: Option<(&'static str, u32, u32)>,
    mode: &'static str,
    registration: &'static str,
    capacity: i64,
    waitlist: bool,
    approval: bool,
    visibility: &'static str,
    status: &'static str,
    featured: bool,
    tickets: &'static [(&'static str, i64, i64, &'static str)],
    summary: &'static str,
    organizer: &'static str,
    /// Attendees to create: (how many registrations, places each, status).
    attendees: &'static [(usize, i64, &'static str)],
    body: &'static [Block],
}

const EVENTS: &[Ev] = &[
    Ev { title: "Intro to Pottery: Throw Your First Bowl", cal: 0, venue: Some(0), image: "1565193566173-7a0ee3dbe261", day: 5, at: (18, 30), minutes: 150, all_day_days: 0, repeat: None,
        mode: "in_person", registration: "tickets", capacity: 12, waitlist: true, approval: false, visibility: "public", status: "published", featured: true,
        tickets: &[("Standard", 4500, 0, "Clay, glazes, firing and an apron"), ("Concession", 3500, 3, "Students and over-65s")],
        summary: "Get your hands muddy on the wheel and leave with a bowl you made yourself.", organizer: "Hana Mori", attendees: &[(9, 1, "confirmed"), (1, 2, "confirmed")],
        body: &[P("Two and a half hours on the potter's wheel with a patient teacher and a small group. You'll learn to centre clay, open it up and pull the walls of a simple bowl — then glaze it. We fire everything and you collect it a fortnight later."), H("What's included"), L(&["All clay, tools and glazes", "Firing and glazing", "Tea, coffee and biscuits"]), H("Good to know"), P("Wear clothes you don't mind getting muddy and keep nails short. No experience needed.")] },
    Ev { title: "Design Systems Meetup", cal: 1, venue: Some(0), image: "1540575467063-178a50c2df87", day: 9, at: (18, 0), minutes: 120, all_day_days: 0, repeat: Some(("monthly_nth", 1, 0)),
        mode: "hybrid", registration: "rsvp", capacity: 40, waitlist: true, approval: false, visibility: "public", status: "published", featured: true, tickets: &[],
        summary: "Two short talks, pizza and people who care about components and tokens.", organizer: "Bath Design Club", attendees: &[(38, 1, "confirmed"), (4, 1, "waitlisted")],
        body: &[P("Every month we invite two speakers to share how their team builds and runs a design system — the wins, the mistakes and what they'd do again."), L(&["18:00 Doors, pizza and drinks", "18:30 Talk one", "19:05 Talk two", "19:40 Q&A and chat"]), P("Can't come in person? The talks are streamed — register and the link arrives with your confirmation.")] },
    Ev { title: "Product Strategy in 60 Minutes", cal: 3, venue: None, image: "1587825140708-dfaf72ae4b04", day: 3, at: (17, 0), minutes: 60, all_day_days: 0, repeat: None,
        mode: "online", registration: "rsvp", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
        summary: "A live webinar on choosing what to build next — with time for your questions.", organizer: "Studio North", attendees: &[(27, 1, "confirmed")],
        body: &[P("A practical hour on turning a long wish-list into a short, honest plan. We'll cover outcome-based roadmaps, how to say no kindly, and the three questions to ask before any big project."), P("The recording is sent to everyone who registers.")] },
    Ev { title: "Saturday Run Club", cal: 2, venue: Some(2), image: "1552674605-db6ffd4facb5", day: 0, at: (8, 0), minutes: 60, all_day_days: 0, repeat: Some(("weekly", 1, 0)),
        mode: "in_person", registration: "rsvp", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
        summary: "A friendly 5k along the river, every Saturday. All paces welcome.", organizer: "Riverside Runners", attendees: &[(14, 1, "confirmed")],
        body: &[P("We run a gentle 5k loop along the river and back, with a faster group and a chatty group. Coffee afterwards for anyone who fancies it."), P("No sign-up fee, no pressure — just turn up. Registering helps us know how many to expect.")] },
    Ev { title: "Winter Makers Market", cal: 2, venue: Some(2), image: "1488459716781-31db52582fe9", day: 20, at: (0, 0), minutes: 0, all_day_days: 2, repeat: None,
        mode: "in_person", registration: "none", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: true, tickets: &[],
        summary: "Forty local makers, hot food and live music over one weekend.", organizer: "", attendees: &[],
        body: &[P("Ceramics, prints, knitwear, candles, cheese and more — all made within twenty miles. Entry is free and dogs are welcome."), L(&["Saturday 10am – 5pm", "Sunday 10am – 4pm"])] },
    Ev { title: "Watercolour Weekend Retreat", cal: 0, venue: Some(1), image: "1513364776144-60967b0f800f", day: 32, at: (10, 0), minutes: 60 * 54, all_day_days: 0, repeat: None,
        mode: "in_person", registration: "tickets", capacity: 16, waitlist: true, approval: true, visibility: "public", status: "published", featured: false,
        tickets: &[("Early bird", 18000, 6, "Book before the end of the month"), ("Standard", 22000, 0, "Materials and lunches included")],
        summary: "Three unhurried days of loose, joyful watercolour with a working artist.", organizer: "Hana Mori", attendees: &[(5, 1, "confirmed"), (3, 1, "pending")],
        body: &[P("From Friday morning to Sunday afternoon we paint landscapes, florals and quick studies, with demonstrations, one-to-one feedback and plenty of time to practise."), P("Places are confirmed by the tutor so the group suits beginners and improvers alike.")] },
    Ev { title: "Founders' Breakfast", cal: 1, venue: Some(1), image: "1517248135467-4c7edcad34c4", day: 12, at: (7, 30), minutes: 90, all_day_days: 0, repeat: None,
        mode: "in_person", registration: "rsvp", capacity: 24, waitlist: true, approval: false, visibility: "members", status: "published", featured: false, tickets: &[],
        summary: "Coffee, pastries and honest conversation for members who run a business.", organizer: "Bath Design Club", attendees: &[(11, 1, "confirmed")],
        body: &[P("An informal breakfast for members: no pitches, no slides, just good coffee and people who understand what running a small company is like.")] },
    Ev { title: "Community Garden Volunteer Day", cal: 2, venue: Some(2), image: "1416879595882-3373a0480b5b", day: -10, at: (10, 0), minutes: 240, all_day_days: 0, repeat: None,
        mode: "in_person", registration: "rsvp", capacity: 30, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
        summary: "Planting, weeding and a shared lunch in the riverside garden.", organizer: "Riverside Runners", attendees: &[(18, 1, "confirmed")],
        body: &[P("Thank you to everyone who came and planted two hundred bulbs!")] },
    Ev { title: "Jazz in the Courtyard", cal: 2, venue: Some(0), image: "1511192336575-5a79af67a629", day: 15, at: (19, 0), minutes: 150, all_day_days: 0, repeat: None,
        mode: "in_person", registration: "tickets", capacity: 80, waitlist: false, approval: false, visibility: "public", status: "cancelled", featured: false,
        tickets: &[("Entry", 1200, 0, "")],
        summary: "An evening of live jazz under the lights.", organizer: "", attendees: &[],
        body: &[P("Sadly the band can no longer perform on this date.")] },
    Ev { title: "Photography Walk: Golden Hour", cal: 0, venue: Some(2), image: "1452587925148-ce544e77e70d", day: 40, at: (16, 30), minutes: 120, all_day_days: 0, repeat: None,
        mode: "in_person", registration: "rsvp", capacity: 15, waitlist: true, approval: false, visibility: "public", status: "draft", featured: false, tickets: &[],
        summary: "Learn to read the light on an evening walk with your camera or phone.", organizer: "", attendees: &[],
        body: &[P("Draft — dates to confirm.")] },
];

const FIRST: &[&str] = &["Ada", "Ben", "Chloe", "Dev", "Ella", "Femi", "Grace", "Hugo", "Isla", "Jon", "Kara", "Leo", "Maya", "Nia", "Owen", "Priya", "Quinn", "Ravi", "Sara", "Tom", "Uma", "Vic", "Will", "Yara", "Zoe"];
const LAST: &[&str] = &["Adams", "Brook", "Chen", "Diaz", "Evans", "Frost", "Gill", "Hart", "Iqbal", "Jones", "Khan", "Lowe", "Morgan", "Novak", "Okafor", "Patel", "Reid", "Shaw", "Turner", "Vance", "Walsh", "Young"];

pub(crate) async fn events_sample_load(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match load_sample(&state.db, &state.settings, &zone(&state).name().to_string()).await {
        Ok(0) => flash_to(BASE, "ok", "The sample events are already here."),
        Ok(n) => flash_to(BASE, "ok", &format!("Loaded {n} sample events and switched the events page on.")),
        Err(e) => {
            tracing::error!("events: loading the sample failed: {}", e.message());
            flash_to(BASE, "error", "The sample could not be loaded.")
        }
    }
}

/// `vuuut seed-events`: the sample, when there are no events yet.
pub async fn seed_sample_events(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    if !repo::events(db, false).await.is_empty() {
        return Ok(0);
    }
    let tz = settings.get_str("timezone").unwrap_or_default();
    load_sample(db, settings, &tz).await
}

/// Creates whatever of the sample is missing (matched by slug) and switches
/// the events page on. Returns how many events it made.
pub async fn load_sample(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache, site_tz: &str) -> vuuut_core::Result<usize> {
    let tz: chrono_tz::Tz = site_tz.trim().trim_matches('"').parse().unwrap_or(chrono_tz::UTC);
    let mut cal_ids = Vec::new();
    for (i, (name, tint, desc)) in CALS.iter().enumerate() {
        let slug = vuuut_core::directory::slugify(name);
        let id = match repo::calendar_by_slug(db, &slug).await {
            Some(c) => c.id,
            None => repo::save_calendar(db, None, name, &slug, desc, tint, true, i as i64).await?,
        };
        cal_ids.push(id);
    }
    let mut venue_ids = Vec::new();
    for (name, address, city, country, cap, notes) in VENUES {
        let slug = vuuut_core::directory::slugify(name);
        let id = match repo::venue_by_slug(db, &slug).await {
            Some(v) => v.id,
            None => repo::save_venue(db, None, &repo::VenueInput { name: name.to_string(), slug, address: address.to_string(), city: city.to_string(), country: country.to_string(), capacity: *cap, notes: notes.to_string(), ..Default::default() }).await?,
        };
        venue_ids.push(id);
    }
    let today = Utc::now().with_timezone(&tz).date_naive();
    let mut made = 0;
    let mut seq = 0usize;
    for ev in EVENTS {
        let slug = vuuut_core::directory::slugify(ev.title);
        if repo::event_by_slug(db, &slug).await.is_some() {
            continue;
        }
        // The run club meets on Saturdays: move its first session to the next one.
        let mut day = today + Duration::days(ev.day);
        if ev.title.starts_with("Saturday") {
            while day.weekday() != chrono::Weekday::Sat {
                day += Duration::days(1);
            }
        }
        let start_local = day.and_hms_opt(ev.at.0, ev.at.1, 0).unwrap_or_default();
        let (starts_at, ends_at) = if ev.all_day_days > 0 {
            (rules::local_to_utc(tz, day.and_hms_opt(0, 0, 0).unwrap_or_default()), rules::local_to_utc(tz, (day + Duration::days(ev.all_day_days)).and_hms_opt(0, 0, 0).unwrap_or_default()))
        } else {
            let s = rules::local_to_utc(tz, start_local);
            (s, s + Duration::minutes(ev.minutes))
        };
        let lexical = document(ev.body.iter().map(|b| b.node()).collect());
        let html = vuuut_render::lexical::to_html(&lexical);
        let input = rules::EventInput {
            title: ev.title.into(),
            slug,
            calendar_id: cal_ids.get(ev.cal).cloned(),
            venue_id: ev.venue.and_then(|v| venue_ids.get(v).cloned()),
            summary: ev.summary.into(),
            description: vuuut_render::markdown::html_to_plaintext(&html),
            description_lexical: lexical,
            description_html: html,
            image: format!("{IMG}{}?w=1600&q=80&auto=format&fit=crop", ev.image),
            starts_at,
            ends_at,
            all_day: ev.all_day_days > 0,
            timezone: String::new(),
            recurrence: ev.repeat.and_then(|(f, i, c)| rules::Recurrence { freq: f.into(), interval: i, days: vec![], until: None, count: c }.normalized()),
            exdates: Vec::new(),
            mode: ev.mode.into(),
            location: String::new(),
            online_url: if ev.mode == "in_person" { String::new() } else { "https://meet.example.com/vuuut-sample".into() },
            registration: ev.registration.into(),
            external_url: String::new(),
            capacity: ev.capacity,
            waitlist: ev.waitlist,
            approval: ev.approval,
            max_per_order: 4,
            reg_opens_at: None,
            reg_closes_at: None,
            questions: if ev.registration == "tickets" { vec![rules::Question { label: "Any dietary needs or access requirements?".into(), kind: "long".into(), required: false }] } else { Vec::new() },
            organizer_name: ev.organizer.into(),
            organizer_email: String::new(),
            status: ev.status.into(),
            visibility: ev.visibility.into(),
            featured: ev.featured,
            seo_title: String::new(),
            seo_description: ev.summary.into(),
            tickets: ev.tickets.iter().map(|(name, price, qty, desc)| rules::TicketRow {
                name: name.to_string(),
                description: desc.to_string(),
                price_cents: *price,
                quantity: *qty,
                sales_end: if name.starts_with("Early") { Some(starts_at - Duration::days(14)) } else { None },
                ..Default::default()
            }).collect(),
        };
        let id = repo::save_event(db, None, &input).await?;
        made += 1;
        if ev.status == "cancelled" {
            repo::set_event_status(db, &id, "cancelled", "The band can no longer perform on this date.").await?;
        }
        // Attendees, on the first session that has not ended (or the only one).
        let Some(e) = repo::find_event(db, &id).await else { continue };
        let session = e.next_session(tz, Utc::now()).or_else(|| e.session_at(tz, e.start())).map(|o| o.start).unwrap_or(starts_at);
        let tickets = repo::tickets(db, &id).await;
        for (count, places, status) in ev.attendees {
            for _ in 0..*count {
                seq += 1;
                let first = FIRST[(seq * 7) % FIRST.len()];
                let last = LAST[(seq * 11) % LAST.len()];
                let name = format!("{first} {last}");
                let email = format!("{}.{}{}@example.com", first.to_lowercase(), last.to_lowercase(), seq);
                let line = match tickets.get(seq % 4 / 3).or_else(|| tickets.first()) {
                    Some(t) => repo::Line { ticket_id: t.id.clone(), name: t.name.clone(), quantity: *places, price_cents: t.price_cents },
                    None => repo::Line { quantity: *places, ..Default::default() },
                };
                let paid = line.price_cents > 0 && *status == "confirmed";
                let r = repo::insert_registration(db, &repo::NewRegistration {
                    event_id: &id,
                    occurrence: session,
                    lines: std::slice::from_ref(&line),
                    name: &name,
                    email: &email,
                    phone: "",
                    answers: &[],
                    status,
                    payment_status: if paid { "paid" } else if line.price_cents > 0 { "unpaid" } else { "none" },
                    member_id: None,
                    source: "site",
                })
                .await?;
                // The past event: most people came.
                if session < Utc::now() && seq % 5 != 0 {
                    repo::check_in(db, &r.id, r.quantity).await?;
                }
            }
        }
    }
    settings.set_many(db, &[
        (rules::SETTING_ENABLED, serde_json::json!(true)),
        (rules::SETTING_TITLE, serde_json::json!("What's on")),
        (rules::SETTING_INTRO, serde_json::json!("Workshops, talks and community get-togethers — in person and online. Subscribe to the calendar so you never miss one.")),
    ]).await?;
    Ok(made)
}
