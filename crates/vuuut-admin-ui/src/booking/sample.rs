//! "Load a sample business": a wellness studio with massage, skin care,
//! group classes and a video consultation, four people with their own
//! weekly hours, and two weeks of bookings either side of today — so the
//! Overview, the Calendar and a theme can be seen working at once. The
//! customers are `@example.com` addresses and are never emailed.
//!
//! A second business, a dental practice ([`seed_dental_practice`]), is the
//! Bitewing theme's demo: check-ups, urgent same-day care, children,
//! cosmetic consultations and a video chat for nervous patients.

use super::*;
use vuuut_core::demos::{document, Block, Block::*};

const IMG: &str = "https://images.unsplash.com/photo-";
const ADDRESS: &str = "14 Willow Lane, Bath BA1 2QT";

/// Minutes after a visit to a customer's home, for driving to the next one.
const TRAVEL: i64 = 40;

struct Svc {
    name: &'static str,
    cat: usize,
    image: &'static str,
    tint: &'static str,
    minutes: i64,
    after: i64,
    price: i64,
    payment: &'static str,
    capacity: i64,
    location: &'static str,
    summary: &'static str,
    featured: bool,
    staff: &'static [usize],
    body: &'static [Block],
}

/// One sample business: its categories, team, services and customers.
struct Business {
    cats: &'static [(&'static str, &'static str, &'static str)],
    /// Name, title, photo id, tint, weekly hours JSON, bio.
    staff: &'static [(&'static str, &'static str, &'static str, &'static str, &'static str, &'static str)],
    services: &'static [Svc],
    customers: &'static [&'static str],
    address: &'static str,
    title: &'static str,
    intro: &'static str,
    /// Categories held by video call.
    video_cats: &'static [usize],
    /// Categories booked with whoever is free, not a chosen person.
    any_cats: &'static [usize],
    /// Categories bookable at short notice (30 minutes, not two hours).
    urgent_cats: &'static [usize],
    questions: fn(usize) -> Vec<rules::Question>,
    /// The practice's own opening hours, set with the sample when given.
    hours: Option<&'static str>,
}

fn question(label: &str, kind: &str, required: bool) -> rules::Question {
    rules::Question { label: label.into(), kind: kind.into(), required }
}

fn wellness_questions(cat: usize) -> Vec<rules::Question> {
    match cat {
        0 | 1 => vec![question("Anything we should know — injuries, allergies, pregnancy?", "long", false)],
        3 => vec![question("What would you most like help with?", "long", true)],
        _ => Vec::new(),
    }
}

const WELLNESS: Business = Business {
    cats: CATS,
    staff: STAFF,
    services: SERVICES,
    customers: CUSTOMERS,
    address: ADDRESS,
    title: "Book a treatment or class",
    intro:
        "Choose what you'd like, pick a time that suits you, and you'll have a confirmation in your inbox in seconds.",
    video_cats: &[3],
    any_cats: &[2],
    urgent_cats: &[],
    questions: wellness_questions,
    hours: None,
};

const CATS: &[(&str, &str, &str)] = &[
    ("Massage", "teal", "Hands-on treatments to release tension and restore."),
    ("Skin", "pink", "Facials and skin rituals with clean, gentle products."),
    ("Classes", "amber", "Small-group movement sessions — six to ten people."),
    ("Consultations", "purple", "One-to-one guidance, in the studio or by video."),
];

const STAFF: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("Maya Chen", "Senior massage therapist", "1573496359142-b8d87734a5a2", "teal", r#"{"mon":"09:00-17:00","tue":"09:00-17:00","wed":"12:00-20:00","thu":"09:00-17:00","fri":"09:00-15:00","sat":"closed","sun":"closed"}"#,
        "Maya has practised massage for twelve years, specialising in deep tissue and hot stone work for people who sit at desks or run long distances."),
    ("Sofia Reyes", "Skin therapist", "1494790108377-be9c29b29330", "pink", r#"{"mon":"closed","tue":"10:00-18:00","wed":"10:00-18:00","thu":"10:00-19:00","fri":"10:00-18:00","sat":"09:00-14:00","sun":"closed"}"#,
        "Sofia trained in clinical aesthetics and keeps her facials calm, unhurried and tailored to what your skin needs that day."),
    ("Daniel Okoro", "Movement coach", "1500648767791-00dcc994a43e", "amber", r#"{"mon":"07:00-10:00,17:00-20:00","tue":"07:00-10:00","wed":"07:00-10:00,17:00-20:00","thu":"07:00-10:00","fri":"07:00-10:00","sat":"09:00-12:00","sun":"closed"}"#,
        "Daniel teaches Pilates and barre with an eye for alignment, so every class works whether it is your first or your fiftieth."),
    ("Ella Morgan", "Nutritionist", "1438761681033-6461ffad8d80", "purple", r#"{"mon":"10:00-16:00","tue":"closed","wed":"10:00-16:00","thu":"closed","fri":"10:00-16:00","sat":"closed","sun":"closed"}"#,
        "Ella is a registered nutritionist who helps people build simple, lasting habits — no fads, no food guilt."),
];

const SERVICES: &[Svc] = &[
    Svc { name: "Signature Swedish Massage", cat: 0, image: "1544161515-4ab6ce6db874", tint: "teal", minutes: 60, after: 15, price: 8500, payment: "onsite", capacity: 1, location: "", featured: true, staff: &[0],
        summary: "Long, flowing strokes to ease tension and quieten a busy mind.",
        body: &[P("Our most-loved treatment. Warm oil and long, rhythmic strokes work through the back, shoulders, legs and feet, easing everyday tension and leaving you lighter."), H("Good to know"), L(&["Arrive ten minutes early to settle in.", "Tell us about injuries or areas to avoid.", "Showers and robes are provided."])] },
    Svc { name: "Deep Tissue Massage", cat: 0, image: "1519823551278-64ac92734fb1", tint: "teal", minutes: 90, after: 15, price: 12000, payment: "online", capacity: 1, location: "", featured: false, staff: &[0],
        summary: "Slow, firm pressure for stubborn knots, desk shoulders and tired legs.",
        body: &[P("Focused work on the deeper layers of muscle. Ideal after training, or when stiffness has built up for weeks. Your therapist checks in on pressure throughout.")] },
    Svc { name: "Hot Stone Ritual", cat: 0, image: "1600334089648-b0d9d3028eb2", tint: "teal", minutes: 75, after: 15, price: 11000, payment: "onsite", capacity: 1, location: "", featured: true, staff: &[0],
        summary: "Smooth basalt stones melt tension as warmth sinks deep into the muscles.",
        body: &[P("Heated stones are placed along the spine and used as an extension of the therapist's hands. Deeply relaxing, especially in the colder months.")] },
    Svc { name: "Glow Facial", cat: 1, image: "1570172619644-dfd03ed5d881", tint: "pink", minutes: 60, after: 10, price: 9500, payment: "onsite", capacity: 1, location: "", featured: true, staff: &[1],
        summary: "Cleanse, exfoliate, mask and massage for skin that looks rested.",
        body: &[P("A thorough, gentle facial matched to your skin on the day: double cleanse, enzyme exfoliation, a nourishing mask and a lymphatic face massage."), L(&["Suitable for all skin types.", "No make-up needed afterwards — though you can."])] },
    Svc { name: "Hydrating Facial", cat: 1, image: "1552693673-1bf958298935", tint: "pink", minutes: 45, after: 10, price: 7000, payment: "onsite", capacity: 1, location: "", featured: false, staff: &[1],
        summary: "A quick, deeply moisturising lift for dry or tired skin.",
        body: &[P("Layered hydration with hyaluronic serums and a cooling sheet mask. The perfect lunchtime refresh.")] },
    Svc { name: "Mat Pilates Class", cat: 2, image: "1518611012118-696072aa579a", tint: "amber", minutes: 50, after: 10, price: 2400, payment: "online", capacity: 10, location: "Studio 2", featured: true, staff: &[2],
        summary: "Core strength, posture and control in a friendly group of up to ten.",
        body: &[P("A balanced class for every level, with options to make each exercise easier or harder. Mats and props are provided — just bring water.")] },
    Svc { name: "Barre Sculpt Class", cat: 2, image: "1518310383802-640c2de311b2", tint: "amber", minutes: 45, after: 15, price: 2200, payment: "online", capacity: 8, location: "Studio 2", featured: false, staff: &[2],
        summary: "Small movements, big burn — ballet-inspired strength to music.",
        body: &[P("Low-impact, high-energy toning at the barre. Expect pulses, holds and a lot of smiling through the shake.")] },
    Svc { name: "Nutrition Consultation", cat: 3, image: "1512621776951-a57141f2eefd", tint: "purple", minutes: 45, after: 15, price: 0, payment: "none", capacity: 1, location: "", featured: false, staff: &[3],
        summary: "A free first conversation about your goals and everyday eating.",
        body: &[P("By video, from wherever you are. We'll talk about your routine, what you enjoy eating and what you'd like to change, and agree two or three simple next steps.")] },
];

const CUSTOMERS: &[&str] = &[
    "Amara Okafor",
    "Lucas Bernard",
    "Priya Raman",
    "Tomás Ortega",
    "Hannah Weiss",
    "Kenji Watanabe",
    "Sofia Lindqvist",
    "Daniel Mensah",
    "Leila Haddad",
    "Ethan Clarke",
    "Chloe Martin",
    "Noah Fischer",
];

fn html_of(blocks: &[Block]) -> (String, String) {
    let lexical = document(blocks.iter().map(|b| b.node()).collect());
    let html = vuuut_render::lexical::to_html(&lexical);
    (lexical, html)
}

pub(crate) async fn sample_load(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match seed_sample_business(&state.db, &state.settings).await {
        Ok(n) => crate::tools::tool_saved(
            &state,
            BASE,
            &format!("Sample business loaded: {n} services, ready to edit. Online booking is switched on."),
        ),
        Err(e) => {
            tracing::error!("booking: sample failed: {}", e.message());
            flash_to(BASE, "error", "The sample business could not be loaded.")
        }
    }
}

/// Also the `vuuut seed-booking` command. Services whose address is taken
/// are skipped, so running it twice adds nothing.
pub async fn seed_sample_business(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    if !repo::services(db, false).await.is_empty() {
        return Ok(0);
    }
    Ok(load_business(db, settings, usize::MAX).await?.services.len())
}

/// The dental practice behind the Bitewing theme's demo (theme demo
/// tool `booking-dental`; `vuuut seed-theme-demo --theme bitewing`). Services
/// already on the site are skipped, so it can sit beside the wellness
/// studio and running it twice adds nothing.
pub async fn seed_dental_practice(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    Ok(load(db, settings, &DENTAL, usize::MAX).await?.services.len())
}

/// What one load created — only rows that did not exist before — so Tools →
/// Dummy content can record them for removal.
#[derive(Default)]
pub struct Loaded {
    pub categories: Vec<String>,
    pub staff: Vec<String>,
    pub services: Vec<String>,
}

/// Up to `limit` sample services with their categories, team and bookings.
/// Anything whose address is already taken is reused or skipped. Switches
/// booking on when it made any services.
pub async fn load_business(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    limit: usize,
) -> vuuut_core::Result<Loaded> {
    load(db, settings, &WELLNESS, limit).await
}

async fn load(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    b: &Business,
    limit: usize,
) -> vuuut_core::Result<Loaded> {
    let mut out = Loaded::default();
    let mut cat_ids = Vec::new();
    for (i, (name, tint, desc)) in b.cats.iter().enumerate() {
        let slug = vuuut_core::directory::slugify(name);
        let id = match repo::category_by_slug(db, &slug).await {
            Some(c) => c.id,
            None => {
                let id = repo::save_category(db, None, name, &slug, desc, tint, i as i64).await?;
                out.categories.push(id.clone());
                id
            }
        };
        cat_ids.push(id);
    }
    let mut staff_ids = Vec::new();
    for (i, (name, title, photo, tint, hours, bio)) in b.staff.iter().enumerate() {
        if let Some(existing) = repo::staff_by_slug(db, &vuuut_core::directory::slugify(name)).await {
            staff_ids.push(existing.id);
            continue;
        }
        let input = rules::StaffInput {
            name: name.to_string(),
            slug: vuuut_core::directory::slugify(name),
            title: title.to_string(),
            email: String::new(),
            phone: String::new(),
            bio: bio.to_string(),
            photo: format!("{IMG}{photo}?w=800&q=80"),
            tint: tint.to_string(),
            hours: vuuut_core::directory::Hours::from_json(hours),
            status: "active".into(),
            sort_order: i as i64,
            service_ids: Vec::new(),
        };
        let id = repo::save_staff(db, None, &input).await?;
        out.staff.push(id.clone());
        staff_ids.push(id);
    }
    let mut made = Vec::new();
    for (i, v) in b.services.iter().enumerate().take(limit) {
        if repo::service_by_slug(db, &vuuut_core::directory::slugify(v.name)).await.is_some() {
            continue;
        }
        let (lexical, html) = html_of(v.body);
        let input = rules::ServiceInput {
            name: v.name.into(),
            slug: vuuut_core::directory::slugify(v.name),
            category_id: cat_ids.get(v.cat).cloned(),
            summary: v.summary.into(),
            description: vuuut_render::markdown::html_to_plaintext(&html),
            description_lexical: lexical,
            description_html: html,
            image: format!("{IMG}{}?w=1600&q=80", v.image),
            tint: v.tint.into(),
            duration_minutes: v.minutes,
            buffer_before: 0,
            buffer_after: v.after,
            // On the hour for classes, and for visits with a drive between them.
            slot_interval: if v.capacity > 1 || v.after >= TRAVEL { 60 } else { 15 },
            capacity: v.capacity,
            price_cents: v.price,
            payment: v.payment.into(),
            location_type: if b.video_cats.contains(&v.cat) { "video".into() } else { "in_person".into() },
            location: v.location.into(),
            staff_mode: if b.any_cats.contains(&v.cat) { "any".into() } else { "choose".into() },
            approval: false,
            min_notice: if b.urgent_cats.contains(&v.cat) { 30 } else { 120 },
            max_advance: 60,
            external_url: String::new(),
            questions: (b.questions)(v.cat),
            status: "active".into(),
            featured: v.featured,
            seo_title: String::new(),
            seo_description: v.summary.into(),
            sort_order: i as i64,
            staff_ids: v.staff.iter().filter_map(|s| staff_ids.get(*s).cloned()).collect(),
        };
        let id = repo::save_service(db, None, &input).await?;
        out.services.push(id.clone());
        made.push((id, v));
    }
    // Two weeks of bookings either side of today, in the site's time zone.
    let site_tz = settings.get_str("timezone").unwrap_or_default();
    let s = Settings::read(|k| settings.get_str(k));
    let tz = s.tz(&site_tz);
    let today = Utc::now().with_timezone(&tz).date_naive();
    if made.is_empty() {
        return Ok(out);
    }
    let mut n = 0usize;
    for day in -10..=10i64 {
        let date = today + Duration::days(day);
        let wd = date.weekday().num_days_from_monday() as usize;
        for (k, (sid, v)) in made.iter().enumerate() {
            if (day + k as i64) % 3 != 0 {
                continue;
            }
            let Some(&who) = v.staff.first() else { continue };
            let Some(svc) = repo::find_service(db, sid).await else { continue };
            let person = vuuut_core::directory::Hours::from_json(b.staff[who].4);
            let start_min = match &person.0[wd] {
                // Hours cut into sittings, as a restaurant's are: start with one.
                vuuut_core::directory::Day::Open(r) if r.iter().all(|(from, to)| i64::from(to - from) == v.minutes) => {
                    r[n % r.len()].0 as i64
                }
                vuuut_core::directory::Day::Open(r) => r[0].0 as i64 + ((k as i64 % 3) * 60),
                _ => continue,
            };
            let Some(start) = rules::local(tz, date, start_min) else { continue };
            let name = b.customers[(n * 5 + k) % b.customers.len()];
            let email = format!("{}@example.com", vuuut_core::directory::slugify(name).replace('-', "."));
            let seats = if v.capacity > 1 { 1 + (n as i64 % 3) } else { 1 };
            let input = rules::BookingInput {
                name: name.into(),
                email,
                phone: String::new(),
                notes: String::new(),
                answers: Vec::new(),
                seats,
            };
            let status = if day < 0 {
                if n.is_multiple_of(9) {
                    "no_show"
                } else if n.is_multiple_of(7) {
                    "cancelled"
                } else {
                    "completed"
                }
            } else if v.payment == "online" {
                "confirmed"
            } else if n.is_multiple_of(6) {
                "pending"
            } else {
                "confirmed"
            };
            let pay = if svc.price_cents == 0 {
                "none"
            } else if v.payment == "online" || day < 0 {
                "paid"
            } else {
                "unpaid"
            };
            let booked = repo::insert_booking(
                db,
                &repo::NewBooking {
                    service: &svc,
                    staff_id: staff_ids.get(who).map(String::as_str),
                    start,
                    input: &input,
                    status,
                    payment_status: pay,
                    timezone: tz.name(),
                    member_id: None,
                    source: "site",
                },
            )
            .await?;
            // Back-date when it was made, for the Overview's chart.
            let made_at = repo::db_time(start - Duration::days(3 + (n as i64 % 9)));
            let _ = sqlx::query("UPDATE booking_bookings SET created_at = ?, reminded_at = ? WHERE id = ?")
                .bind(&made_at)
                .bind(&made_at)
                .bind(&booked.id)
                .execute(db)
                .await;
            n += 1;
        }
    }
    settings
        .set_many(
            db,
            &[
                (rules::SETTING_ENABLED, serde_json::json!(true)),
                (rules::SETTING_TITLE, serde_json::json!(b.title)),
                (rules::SETTING_INTRO, serde_json::json!(b.intro)),
                (rules::SETTING_ADDRESS, serde_json::json!(b.address)),
            ],
        )
        .await?;
    if let Some(hours) = b.hours {
        settings
            .set_many(
                db,
                &[(rules::SETTING_HOURS, serde_json::json!(vuuut_core::directory::Hours::from_json(hours).to_json()))],
            )
            .await?;
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// The dental practice (Bitewing's demo)
// ---------------------------------------------------------------------------

fn dental_questions(cat: usize) -> Vec<rules::Question> {
    let health = question("Any medical conditions, medicines or allergies we should know about?", "long", false);
    match cat {
        0 => vec![health, question("Do you feel nervous about dental visits?", "yesno", false)],
        1 => vec![
            question("Where does it hurt, and since when?", "long", true),
            question("Is there swelling in your face or neck?", "yesno", true),
            health,
        ],
        2 => vec![
            question("Child's name and age", "text", true),
            question("Is this their first dental visit?", "yesno", false),
        ],
        3 => vec![question("What would you like to change about your smile?", "long", false), health],
        _ => vec![question("What worries you most about the dentist? Anything helps.", "long", false)],
    }
}

const DENTAL: Business = Business {
    cats: DENTAL_CATS,
    staff: DENTAL_STAFF,
    services: DENTAL_SERVICES,
    customers: CUSTOMERS,
    address: "418 Alder Street, Portland, OR 97205",
    title: "Book an appointment",
    intro: "Pick what you need and a time that suits you. You'll get a confirmation straight away — and you can move or cancel it online.",
    video_cats: &[4],
    any_cats: &[],
    urgent_cats: &[1],
    questions: dental_questions,
    hours: Some(r#"{"mon":"08:00-17:00","tue":"08:00-19:00","wed":"08:00-17:00","thu":"08:00-19:00","fri":"08:00-16:00","sat":"09:00-13:00","sun":"closed"}"#),
};

const DENTAL_CATS: &[(&str, &str, &str)] = &[
    ("Check-ups & hygiene", "teal", "Routine exams, X-rays when they are due, and a thorough, gentle clean."),
    ("Urgent care", "red", "Toothache, swelling, a broken tooth or a lost filling — seen the same day where we can."),
    ("Children", "amber", "Calm, playful first visits and check-ups for children up to 16."),
    (
        "Cosmetic & restorative",
        "pink",
        "Whitening, clear aligners, implants and dentures — always a consultation first.",
    ),
    ("Talk it through", "purple", "A no-pressure video chat before you ever sit in the chair."),
];

const DENTAL_STAFF: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("Dr Elena Marsh", "Principal dentist · DDS", "1559839734-2b71ea197ec2", "teal", r#"{"mon":"08:00-12:30,13:30-17:00","tue":"08:00-12:30,13:30-19:00","wed":"08:00-12:30,13:30-17:00","thu":"closed","fri":"08:00-12:30,13:30-16:00","sat":"closed","sun":"closed"}"#,
        "Elena founded the practice in 2011 after a decade in hospital dentistry. She is known for unhurried appointments, plain explanations and an especially soft touch with nervous patients."),
    ("Dr Rahul Desai", "Restorative & implant dentist · DMD", "1612349317150-e413f6a5b16d", "blue", r#"{"mon":"closed","tue":"08:00-12:30,13:30-17:00","wed":"08:00-12:30,13:30-17:00","thu":"08:00-12:30,13:30-19:00","fri":"08:00-12:30,13:30-16:00","sat":"09:00-13:00","sun":"closed"}"#,
        "Rahul places and restores implants, crowns and bridges, and keeps the practice's emergency list. He will always show you your X-rays and talk through every option, including doing nothing."),
    ("Dr Sofia Navarro", "Family & children's dentist · DDS", "1594824476967-48c8b964273f", "amber", r#"{"mon":"08:00-12:30,13:30-17:00","tue":"closed","wed":"08:00-12:30,13:30-17:00","thu":"08:00-12:30,13:30-17:00","fri":"closed","sat":"09:00-13:00","sun":"closed"}"#,
        "Sofia trained in paediatric dentistry and speaks English and Spanish. First visits with her are mostly a ride in the chair, counting teeth and choosing a sticker."),
    ("Marcus Bell", "Dental hygienist · RDH", "1622253692010-333f2da6031d", "green", r#"{"mon":"08:00-12:30,13:30-17:00","tue":"08:00-12:30,13:30-19:00","wed":"closed","thu":"08:00-12:30,13:30-19:00","fri":"08:00-12:30,13:30-16:00","sat":"closed","sun":"closed"}"#,
        "Marcus has been cleaning teeth for nine years and has never once lectured anyone about flossing. He uses ultrasonic and air-polishing tools for a cleaner, quicker, gentler clean."),
];

const DENTAL_SERVICES: &[Svc] = &[
    Svc { name: "New patient exam & X-rays", cat: 0, image: "1606811841689-23dfddce3e95", tint: "teal", minutes: 60, after: 10, price: 14500, payment: "onsite", capacity: 1, location: "", featured: true, staff: &[0, 1, 2],
        summary: "A full exam, the X-rays you need, and a plan in plain English — with time for every question.",
        body: &[P("Your first visit is about getting to know your mouth, and you. We check every tooth, your gums, bite and jaw, take only the X-rays that are due, and screen for oral cancer."), H("What happens"), L(&["Ten minutes to talk before anything starts.", "A full exam with photos you can see on the screen.", "Digital X-rays — about a tenth of the radiation of film.", "A written plan with prices before any treatment."]), P("Bring a list of medicines and your insurance card if you have one. Most PPO plans cover this visit in full.")] },
    Svc { name: "Check-up & hygiene clean", cat: 0, image: "1606811971618-4486d14f3f99", tint: "teal", minutes: 45, after: 10, price: 12000, payment: "onsite", capacity: 1, location: "", featured: true, staff: &[3, 0],
        summary: "Your six-monthly exam and a gentle ultrasonic clean and polish.",
        body: &[P("A quick check of anything that has changed, then a thorough clean above and below the gum line. We use warm water and air polishing, which most people find far more comfortable than scraping."), L(&["Numbing gel on request — just ask.", "Raise your hand at any time and we stop.", "Usually covered twice a year by insurance."])] },
    Svc { name: "Emergency toothache visit", cat: 1, image: "1588776814546-daab30f310ce", tint: "red", minutes: 30, after: 10, price: 9500, payment: "onsite", capacity: 1, location: "", featured: true, staff: &[1, 0],
        summary: "Same-day relief for pain, swelling or infection. We find the cause and stop the pain first.",
        body: &[P("If you are in pain, the first job is to make it stop. We examine the tooth, take one X-ray, and relieve the pain at this visit — then explain the options for fixing it properly."), P("Go to the ER instead if swelling is spreading to your eye or neck, you have trouble breathing or swallowing, or a high fever with facial swelling."), P("Already a patient and in severe pain outside our hours? Call the practice number and follow the message for the on-call dentist.")] },
    Svc { name: "Broken tooth or lost filling", cat: 1, image: "1606265752439-1f18756aa5fc", tint: "red", minutes: 45, after: 10, price: 11000, payment: "onsite", capacity: 1, location: "", featured: false, staff: &[1, 0],
        summary: "A chipped tooth, lost filling or crown — protected the same day, fixed properly soon after.",
        body: &[P("We smooth sharp edges, protect the tooth with a temporary or permanent filling, and re-cement a crown if it came off in one piece. Keep any broken piece in milk and bring it with you.")] },
    Svc { name: "Children's check-up", cat: 2, image: "1607613009820-a29f7bb81c04", tint: "amber", minutes: 30, after: 10, price: 0, payment: "none", capacity: 1, location: "", featured: true, staff: &[2],
        summary: "Free for under-16s on our care plan. A calm, fun visit that builds good habits early.",
        body: &[P("We let children explore the chair, count their teeth and see them on the screen. A parent stays in the room the whole time."), L(&["First visit from the first tooth, or by age one.", "Fluoride varnish and sealants when they help.", "Plenty of stickers."])] },
    Svc { name: "Smile consultation", cat: 3, image: "1609840114035-3c981b782dfe", tint: "pink", minutes: 30, after: 10, price: 0, payment: "none", capacity: 1, location: "", featured: true, staff: &[0, 1],
        summary: "Whitening, clear aligners or veneers — honest advice, a 3D scan and a price before you decide.",
        body: &[P("Tell us what you would like to change and we will show you what is realistic, how long it takes and what it costs — including the simplest option. A 3D scan shows a preview of your new smile."), L(&["Free, with no obligation.", "0% payment plans over 12 months.", "Whitening from $395; aligners from $3,200."])] },
    Svc { name: "Implant consultation", cat: 3, image: "1600170311833-c2cf5280ce49", tint: "pink", minutes: 45, after: 15, price: 7500, payment: "onsite", capacity: 1, location: "", featured: false, staff: &[1],
        summary: "Replacing a missing tooth: a 3D scan, every option side by side, and a fixed written quote.",
        body: &[P("We look at the bone and gums with a low-dose 3D scan and compare an implant with a bridge and a denture, so you can choose with the full picture. The fee comes off your treatment if you go ahead.")] },
    Svc { name: "Denture fitting & repair", cat: 3, image: "1468493858157-0da44aaf1d13", tint: "pink", minutes: 45, after: 10, price: 6500, payment: "onsite", capacity: 1, location: "", featured: false, staff: &[1, 0],
        summary: "New dentures, relines, or a repair — often back the same day with our local lab.",
        body: &[P("Loose, sore or broken dentures can usually be adjusted or repaired the same day. For new dentures we take impressions and try them in before they are finished, so they fit and look right.")] },
    Svc { name: "Nervous patient chat", cat: 4, image: "1584515933487-779824d29309", tint: "purple", minutes: 20, after: 10, price: 0, payment: "none", capacity: 1, location: "", featured: true, staff: &[0, 2],
        summary: "Twenty minutes on video with a dentist — no chair, no instruments, no judgement.",
        body: &[P("If the thought of a dental visit makes your heart race, you are not alone, and you are welcome here. Talk to a dentist from your sofa about what worries you, what will happen, and how we can make it easier."), H("Things we can offer"), L(&["A stop signal that we always respect.", "Headphones, a weighted blanket and a ceiling TV.", "Longer appointments with breaks.", "Numbing gel before any injection.", "Oral or IV sedation for treatment."])] },
];

// ---------------------------------------------------------------------------
// The law firm (Whereas's demo)
// ---------------------------------------------------------------------------

/// Every legal booking asks who else is involved, so the firm can run a
/// conflict-of-interest check before the meeting, and about deadlines,
/// which decide how urgent a matter is.
fn legal_questions(cat: usize) -> Vec<rules::Question> {
    let conflict = question(
        "Names of the other people or businesses involved (for our conflict-of-interest check)",
        "text",
        cat != 7,
    );
    let deadline = question("Is there a court date or deadline? If so, when?", "text", false);
    match cat {
        5 => vec![
            question("Has anyone been arrested or charged? Where are they being held?", "long", true),
            conflict,
            deadline,
        ],
        6 => vec![question("Current immigration status and country of citizenship", "text", true), deadline],
        7 => vec![
            question(
                "In a sentence or two, what's happening? Please leave out confidential details for now.",
                "long",
                true,
            ),
            conflict,
        ],
        _ => vec![conflict, deadline],
    }
}

const LEGAL: Business = Business {
    cats: LEGAL_CATS,
    staff: LEGAL_STAFF,
    services: LEGAL_SERVICES,
    customers: CUSTOMERS,
    address: "1200 Larkin Street, Suite 400, San Francisco, CA 94109",
    title: "Book a consultation",
    intro: "Choose the help you need and the lawyer you'd like to see. You'll get a confirmation straight away; nothing you tell us is shared, and booking does not make us your lawyers until we both agree.",
    video_cats: &[6, 7],
    any_cats: &[7],
    urgent_cats: &[5],
    questions: legal_questions,
    hours: Some(r#"{"mon":"08:30-18:00","tue":"08:30-18:00","wed":"08:30-18:00","thu":"08:30-19:00","fri":"08:30-17:00","sat":"10:00-13:00","sun":"closed"}"#),
};

const LEGAL_CATS: &[(&str, &str, &str)] = &[
    ("Family law", "pink", "Divorce, separation, custody and support — handled with discretion and care."),
    ("Wills & estates", "green", "Wills, trusts, powers of attorney and probate, in plain English."),
    ("Business & contracts", "blue", "Forming a company, reviewing contracts and resolving disputes."),
    ("Employment", "amber", "Unfair dismissal, discrimination, unpaid wages and severance."),
    ("Personal injury", "teal", "Accidents and injuries. No fee unless we recover compensation for you."),
    ("Criminal defense", "red", "Arrests, charges and investigations. Same-day consultations, every day."),
    ("Immigration", "purple", "Visas, green cards, citizenship and family petitions — by video."),
    ("Not sure yet", "slate", "A free, short call to point you to the right lawyer — even if it isn't us."),
];

const LEGAL_STAFF: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("Margaret Halloran", "Founding partner · Family law", "1573497019940-1c28c88b4f3e", "pink", r#"{"mon":"09:00-12:30,13:30-17:30","tue":"09:00-12:30,13:30-17:30","wed":"09:00-12:30","thu":"09:00-12:30,13:30-18:30","fri":"09:00-12:30,13:30-16:00","sat":"closed","sun":"closed"}"#,
        "Margaret founded the firm in 2004 after a decade as a family court mediator. She settles most cases without a trial — and is formidable in court when that isn't possible. Admitted in California and New York."),
    ("Daniel Vey", "Partner · Business & employment", "1560250097-0b93528c311a", "blue", r#"{"mon":"08:30-12:30,13:30-18:00","tue":"08:30-12:30,13:30-18:00","wed":"08:30-12:30,13:30-18:00","thu":"closed","fri":"08:30-12:30,13:30-17:00","sat":"closed","sun":"closed"}"#,
        "Daniel advises founders, small companies and employees on contracts, partnerships and workplace disputes. Former in-house counsel; reads the fine print so you don't have to."),
    ("James Adeyemi", "Criminal defense attorney", "1519085360753-af0119f7cbe7", "red", r#"{"mon":"08:30-18:00","tue":"08:30-18:00","wed":"08:30-18:00","thu":"08:30-19:00","fri":"08:30-17:00","sat":"10:00-13:00","sun":"closed"}"#,
        "James spent eight years as a public defender before joining the firm. He takes calls from clients and families the same day, and has tried more than sixty cases to verdict."),
    ("Elena Ruiz", "Immigration & employment attorney · Habla español", "1544005313-94ddf0286df2", "purple", r#"{"mon":"09:00-17:00","tue":"09:00-17:00","wed":"closed","thu":"09:00-19:00","fri":"09:00-17:00","sat":"10:00-13:00","sun":"closed"}"#,
        "Elena handles visas, green cards, naturalization and workplace claims, in English and Spanish. Daughter of immigrants; patient, precise and quietly relentless."),
    ("Robert Lindqvist", "Of counsel · Wills, trusts & estates", "1472099645785-5658abf4ff4e", "green", r#"{"mon":"10:00-16:00","tue":"10:00-16:00","wed":"10:00-16:00","thu":"closed","fri":"10:00-14:00","sat":"closed","sun":"closed"}"#,
        "Robert has drafted wills and trusts for thirty years. He explains every clause, keeps fees fixed and makes home visits for clients who can't come in."),
];

const LEGAL_SERVICES: &[Svc] = &[
    Svc { name: "Free 15-minute case review", cat: 7, image: "1589829545856-d10d557cf95f", tint: "slate", minutes: 15, after: 5, price: 0, payment: "none", capacity: 1, location: "", featured: true, staff: &[0, 1, 2, 3, 4],
        summary: "A short, free video call to tell you whether you have a case, what kind of lawyer you need — and roughly what it costs.",
        body: &[P("Not sure where to start? Tell us in a few sentences what's happening. We'll tell you honestly whether we can help, point you to the right lawyer — here or elsewhere — and explain the next step."), L(&["No charge and no obligation.", "Please don't share confidential details until we've checked for conflicts.", "Booking does not create an attorney–client relationship."])] },
    Svc { name: "Divorce & separation consultation", cat: 0, image: "1554224155-8d04cb21cd6c", tint: "pink", minutes: 60, after: 15, price: 15000, payment: "onsite", capacity: 1, location: "", featured: true, staff: &[0],
        summary: "An hour to understand your options — mediation, settlement or court — and what each would cost.",
        body: &[P("We'll go through your situation, your goals and your worries, and explain the realistic paths ahead: separation, mediation, a negotiated settlement or court. You leave with a written summary and a fee estimate."), H("Bring if you can"), L(&["A list of assets, debts and income.", "Any papers you've been served or have filed.", "Questions — every one is fair."])] },
    Svc { name: "Child custody & support consultation", cat: 0, image: "1511895426328-dc8714191300", tint: "pink", minutes: 45, after: 15, price: 15000, payment: "onsite", capacity: 1, location: "", featured: false, staff: &[0],
        summary: "Parenting plans, custody and support — centred on what's best for your children.",
        body: &[P("Custody arrangements, modifications, relocation and child support. We'll explain how courts decide, what evidence matters and how to keep things as calm as possible for the children.")] },
    Svc { name: "Will & trust planning session", cat: 1, image: "1450101499163-c8848c66ca85", tint: "green", minutes: 60, after: 15, price: 0, payment: "none", capacity: 1, location: "", featured: true, staff: &[4],
        summary: "A free first meeting. Fixed fees after that: wills from $650, living trusts from $2,400.",
        body: &[P("We'll talk about your family, what you own and what you want to happen — then recommend the simplest plan that does it. Fees are fixed and agreed in writing before we start."), L(&["Wills, living trusts and powers of attorney.", "Health-care directives.", "Home visits for clients who can't come in."])] },
    Svc { name: "Probate & estate consultation", cat: 1, image: "1505664194779-8beaceb93744", tint: "green", minutes: 45, after: 15, price: 12000, payment: "onsite", capacity: 1, location: "", featured: false, staff: &[4],
        summary: "Someone has died and you're the executor. We'll explain every step and the timetable.",
        body: &[P("Probate can feel overwhelming while you're grieving. We'll explain what has to happen, in what order, what it costs and what we can take off your hands.")] },
    Svc { name: "Business formation consultation", cat: 2, image: "1486406146926-c627a92ad1ab", tint: "blue", minutes: 45, after: 15, price: 20000, payment: "onsite", capacity: 1, location: "", featured: false, staff: &[1],
        summary: "LLC or corporation, founders' agreements and the paperwork that prevents disputes later.",
        body: &[P("Choosing the right structure, splitting ownership fairly and putting agreements in writing now saves a great deal of money later. Flat-fee formation packages from $1,200.")] },
    Svc { name: "Contract review consultation", cat: 2, image: "1521791055366-0d553872125f", tint: "blue", minutes: 60, after: 15, price: 25000, payment: "onsite", capacity: 1, location: "", featured: false, staff: &[1],
        summary: "Send the contract when you book; we'll walk you through every risk and what to ask to change.",
        body: &[P("Leases, supplier and client contracts, employment offers, NDAs and partnership agreements. We read it before the meeting and come with a marked-up copy.")] },
    Svc { name: "Wrongful termination review", cat: 3, image: "1517048676732-d65bc937f952", tint: "amber", minutes: 45, after: 15, price: 0, payment: "none", capacity: 1, location: "", featured: false, staff: &[1, 3],
        summary: "Fired, demoted or treated unfairly at work? A free review of your claim and deadlines.",
        body: &[P("Discrimination, retaliation, harassment, unpaid wages and severance. Many claims have short deadlines, so it's worth talking early. Most employment cases are taken on contingency.")] },
    Svc { name: "Personal injury case evaluation", cat: 4, image: "1575505586569-646b2ca898fc", tint: "teal", minutes: 45, after: 15, price: 0, payment: "none", capacity: 1, location: "", featured: true, staff: &[2, 1],
        summary: "Free, and no fee unless we win. We'll value your claim and handle the insurers.",
        body: &[P("Car and bike accidents, slips and falls, dog bites and medical negligence. We'll explain what your claim may be worth, how long it takes and deal with the insurance companies for you."), L(&["No win, no fee.", "Don't sign anything an insurer sends until we've talked."])] },
    Svc { name: "Criminal defense consultation", cat: 5, image: "1436450412740-6b988f486c6b", tint: "red", minutes: 30, after: 10, price: 0, payment: "none", capacity: 1, location: "", featured: true, staff: &[2],
        summary: "Arrested, charged or contacted by police? Talk to a defense lawyer today — before you say anything else.",
        body: &[P("The first hours matter most. We'll explain the charges, your rights and what happens next, and can often be at the station or court the same day."), H("Until we speak"), L(&["Stay calm and polite. Say: \"I want to speak to a lawyer.\"", "Don't discuss the case with anyone — including by phone or text from jail.", "Don't consent to searches."])] },
    Svc { name: "Immigration & visa consultation", cat: 6, image: "1600880292203-757bb62b4baf", tint: "purple", minutes: 45, after: 15, price: 17500, payment: "onsite", capacity: 1, location: "", featured: true, staff: &[3],
        summary: "Visas, green cards, citizenship and family petitions. By video, in English or Spanish.",
        body: &[P("We'll review your history and options, explain timelines and fees, and tell you honestly about any risks. The consultation fee comes off your case fee if you go ahead.")] },
];

/// The law firm behind the Whereas theme's demo (theme demo tool
/// `booking-legal`; `vuuut seed-theme-demo --theme whereas`). Services
/// already on the site are skipped.
pub async fn seed_law_firm(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    Ok(load(db, settings, &LEGAL, usize::MAX).await?.services.len())
}

// ---------------------------------------------------------------------------
// The interior design studio (Limewash's demo)
// ---------------------------------------------------------------------------

fn interior_questions(cat: usize) -> Vec<rules::Question> {
    let project = question("What's the project? (rooms, renovation or furnishing)", "long", true);
    match cat {
        0 => vec![project, question("Have you already filled in our project brief?", "yesno", false)],
        1 => vec![
            project,
            question("The address of the home", "text", true),
            question("Is there parking near the door?", "yesno", false),
        ],
        _ => vec![question("What would you like to see or touch? (stone, timber, fabric…)", "long", false)],
    }
}

const INTERIOR: Business = Business {
    cats: INTERIOR_CATS,
    staff: INTERIOR_STAFF,
    services: INTERIOR_SERVICES,
    customers: CUSTOMERS,
    address: "1410 East 6th Street, Austin, TX 78702",
    title: "Talk to a designer",
    intro: "Start with a free 20-minute discovery call, or book a designer to come to your home. You'll get a confirmation straight away.",
    video_cats: &[0],
    any_cats: &[0],
    urgent_cats: &[],
    questions: interior_questions,
    hours: Some(r#"{"mon":"09:00-18:00","tue":"09:00-18:00","wed":"09:00-18:00","thu":"09:00-18:00","fri":"09:00-16:00","sat":"10:00-14:00","sun":"closed"}"#),
};

const INTERIOR_CATS: &[(&str, &str, &str)] = &[
    ("Discovery call", "slate", "A free video call to hear about your home and tell you how we'd help."),
    ("Design consultations", "amber", "A designer in your home, or on video, for advice you can act on the same day."),
    ("Material library", "green", "Touch the stone, timber and fabric we specify, in our studio."),
];

const INTERIOR_STAFF: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
        "Clara Vale",
        "Founder & principal designer",
        "1534528741775-53994a69daeb",
        "amber",
        r#"{"mon":"09:00-13:00,14:00-17:00","tue":"09:00-13:00,14:00-17:00","wed":"closed","thu":"09:00-13:00,14:00-17:00","fri":"09:00-13:00","sat":"closed","sun":"closed"}"#,
        "Clara trained as an architect in Lisbon and opened the studio in 2014. She leads every first meeting.",
    ),
    (
        "Mateo Ruiz",
        "Senior designer · renovations",
        "1500648767791-00dcc994a43e",
        "blue",
        r#"{"mon":"09:00-17:00","tue":"09:00-17:00","wed":"09:00-17:00","thu":"closed","fri":"09:00-16:00","sat":"10:00-14:00","sun":"closed"}"#,
        "Mateo plans kitchens, bathrooms and extensions, and speaks fluent contractor.",
    ),
    (
        "Ines Moreau",
        "Designer · furnishing & styling",
        "1494790108377-be9c29b29330",
        "pink",
        r#"{"mon":"closed","tue":"10:00-18:00","wed":"10:00-18:00","thu":"10:00-18:00","fri":"10:00-16:00","sat":"10:00-14:00","sun":"closed"}"#,
        "Ines sources furniture, art and textiles, and runs the material library.",
    ),
];

const INTERIOR_SERVICES: &[Svc] = &[
    Svc { name: "Free discovery call", cat: 0, image: "1618221195710-dd6b41faaea6", tint: "slate", minutes: 20, after: 10, price: 0, payment: "none", capacity: 1, location: "", featured: true, staff: &[0, 1, 2],
        summary: "Twenty minutes on video: tell us about your home, and we'll tell you honestly how we'd help and what it would cost.",
        body: &[P("No preparation needed, though photos of the rooms help. You'll leave the call knowing which service fits, a rough budget and the next step."), L(&["Free and no obligation.", "By video — we'll email the link.", "Fill in the project brief first and we'll have read it."])] },
    Svc { name: "In-home design consultation", cat: 1, image: "1615529182904-14819c35db37", tint: "amber", minutes: 90, after: 30, price: 25000, payment: "onsite", capacity: 1, location: "", featured: true, staff: &[0, 1, 2],
        summary: "A designer at your home for 90 minutes: layout, colour, lighting and what to buy first. Credited against a full project.",
        body: &[P("We walk every room with you, measure what matters and give you advice you can act on that week: furniture layouts, paint and lighting, what to keep and what to replace."), L(&["Within 25 miles of central Austin.", "A written summary with links follows within two days.", "The fee comes off your design fee if you go ahead."])] },
    Svc { name: "Virtual design session", cat: 1, image: "1631679706909-1844bbd07221", tint: "amber", minutes: 60, after: 15, price: 15000, payment: "onsite", capacity: 1, location: "", featured: false, staff: &[2, 0],
        summary: "For homes anywhere: an hour on video with a designer, then a mood board and shoppable list.",
        body: &[P("Send photos and rough measurements before the call. We'll talk through the room together, then send a digital mood board and a product list you can buy from.")] },
    Svc { name: "Material library visit", cat: 2, image: "1556912173-3bb406ef7e77", tint: "green", minutes: 45, after: 15, price: 0, payment: "none", capacity: 1, location: "", featured: false, staff: &[2],
        summary: "See and touch the stone, timber, tile and fabric we specify, in our East Austin studio.",
        body: &[P("Samples look nothing like their photos. Come and handle them in daylight, take a few home, and leave with a palette for your project.")] },
];

fn photo_questions(cat: usize) -> Vec<rules::Question> {
    match cat {
        0 => vec![
            question("Who is the session for? (just you, a couple, a family…)", "text", true),
            question("Anywhere in Lisbon you'd love to be photographed?", "long", false),
        ],
        1 => vec![
            question("Your date and where you're getting married", "text", true),
            question("Roughly how many guests?", "text", false),
        ],
        _ => vec![question("How many people, and how many children?", "text", true)],
    }
}

const PHOTO: Business = Business {
    cats: PHOTO_CATS,
    staff: PHOTO_STAFF,
    services: PHOTO_SERVICES,
    customers: CUSTOMERS,
    address: "Rua da Rosa 112, 1200-388 Lisbon, Portugal",
    title: "Book a session",
    intro: "Choose a session and a time that suits you. You'll get a confirmation straight away, and a note from Maren about what to wear and where to meet.",
    video_cats: &[1],
    any_cats: &[2],
    urgent_cats: &[],
    questions: photo_questions,
    hours: Some(r#"{"mon":"closed","tue":"09:00-19:00","wed":"09:00-19:00","thu":"09:00-19:00","fri":"09:00-19:00","sat":"08:00-20:00","sun":"08:00-13:00"}"#),
};

const PHOTO_CATS: &[(&str, &str, &str)] = &[
    (
        "Portrait sessions",
        "amber",
        "Unhurried portraits in Lisbon's streets, gardens and miradouros, or in the studio.",
    ),
    ("Wedding calls", "pink", "A free video call to talk about your day, your place and your plans."),
    ("Mini sessions", "green", "Short, seasonal sessions on set dates — perfect for families."),
];

const PHOTO_STAFF: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
        "Maren Holt",
        "Photographer",
        "1554080353-a576cf803bda",
        "amber",
        r#"{"mon":"closed","tue":"09:00-13:00,15:00-19:00","wed":"09:00-13:00,15:00-19:00","thu":"09:00-13:00","fri":"15:00-19:00","sat":"08:00-11:00,17:00-20:00","sun":"08:00-11:00"}"#,
        "Maren photographs weddings, portraits and landscapes from her studio in Príncipe Real.",
    ),
    (
        "Tomás Reis",
        "Second photographer",
        "1521119989659-a83eee488004",
        "blue",
        r#"{"mon":"closed","tue":"closed","wed":"10:00-18:00","thu":"10:00-18:00","fri":"10:00-18:00","sat":"08:00-20:00","sun":"closed"}"#,
        "Tomás shoots alongside Maren at weddings and runs the family mini sessions.",
    ),
];

const PHOTO_SERVICES: &[Svc] = &[
    Svc { name: "Portrait session", cat: 0, image: "1544005313-94ddf0286df2", tint: "amber", minutes: 90, after: 30, price: 45000, payment: "onsite", capacity: 1, location: "Alfama or Príncipe Real, Lisbon", featured: true, staff: &[0],
        summary: "Ninety minutes in one or two places in Lisbon, chosen for the light at that hour. Forty edited photographs.",
        body: &[P("We meet at a café first, then walk. Most of the session is conversation; the photographs happen in between."), L(&["Book golden hour for the softest light.", "Bring a change of clothes if you like.", "Your gallery arrives within two weeks."])] },
    Svc { name: "Headshots", cat: 0, image: "1500648767791-00dcc994a43e", tint: "amber", minutes: 45, after: 15, price: 25000, payment: "onsite", capacity: 1, location: "Studio, Rua da Rosa 112", featured: false, staff: &[0, 1],
        summary: "Clean, honest headshots for work, in the studio against a backdrop you choose. Ten retouched photographs.",
        body: &[P("One light, one conversation, no forced smiles. You'll see the photographs on screen as we go and choose your favourites before you leave.")] },
    Svc { name: "Wedding consultation call", cat: 1, image: "1546032996-6dfacbacbf3f", tint: "pink", minutes: 30, after: 15, price: 0, payment: "none", capacity: 1, location: "", featured: true, staff: &[0],
        summary: "Thirty minutes on video to talk about your day. Free, and no obligation.",
        body: &[P("Tell me about the two of you, the place and the plan — or the lack of one. I'll tell you how I'd photograph it and what it would cost."), L(&["By video; I'll email the link.", "Bring your partner, and any questions."])] },
    Svc { name: "Autumn mini session", cat: 2, image: "1511895426328-dc8714191300", tint: "green", minutes: 30, after: 10, price: 18000, payment: "onsite", capacity: 1, location: "Monsanto Forest Park, Lisbon", featured: false, staff: &[1, 0],
        summary: "Thirty minutes among the autumn trees in Monsanto for families of up to six. Fifteen edited photographs.",
        body: &[P("Short and relaxed, with time for the children to run about between photographs. Dogs welcome.")] },
];

/// The sessions behind the Silvergrain theme's demo (part of the
/// `photo-studio` theme-demo tool). Services already on the site are skipped.
pub async fn seed_photo_sessions(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    Ok(load(db, settings, &PHOTO, usize::MAX).await?.services.len())
}

/// The consultations behind the Limewash theme's demo (part of the
/// `interior-studio` theme-demo tool). Services already on the site are skipped.
pub async fn seed_interior_consultations(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
) -> vuuut_core::Result<usize> {
    Ok(load(db, settings, &INTERIOR, usize::MAX).await?.services.len())
}

// ---------------------------------------------------------------------------
// The heating and cooling company (Plenum's demo)
// ---------------------------------------------------------------------------

fn hvac_questions(cat: usize) -> Vec<rules::Question> {
    let address = question("The address we're coming to", "text", true);
    let system = question("What kind of system is it, and roughly how old?", "text", false);
    match cat {
        0 => vec![address, system, question("Is there a dog we should know about?", "yesno", false)],
        1 => vec![address, question("What is it doing, or not doing?", "long", true), system],
        2 => vec![address, question("What would you like to change?", "long", false)],
        _ => vec![question("What would you like to ask?", "long", true)],
    }
}

const HVAC: Business = Business {
    cats: HVAC_CATS,
    staff: HVAC_STAFF,
    services: HVAC_SERVICES,
    customers: CUSTOMERS,
    address: "2140 Larimer Street, Denver, CO 80205",
    title: "Book a visit",
    intro: "Pick the visit you need and a time that suits you. We confirm it straight away, and you can move it or cancel it online.",
    video_cats: &[3],
    any_cats: &[1],
    urgent_cats: &[1],
    questions: hvac_questions,
    hours: Some(r#"{"mon":"07:00-20:00","tue":"07:00-20:00","wed":"07:00-20:00","thu":"07:00-20:00","fri":"07:00-20:00","sat":"07:00-20:00","sun":"closed"}"#),
};

const HVAC_CATS: &[(&str, &str, &str)] = &[
    ("Tune-ups", "blue", "Once a year for each system, before the season it has to work in."),
    ("Repairs", "red", "The fee covers the visit and finding the fault, and comes off the repair."),
    ("Quotes", "green", "Free, measured and written down. Nobody will ask you to decide on the day."),
    ("By video", "purple", "Show us the noise, the leak or the label on the side of the unit."),
];

const HVAC_STAFF: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("Theo Banks", "Lead technician", "1522529599102-193c0d76b5b6", "blue", r#"{"mon":"07:00-15:00","tue":"07:00-15:00","wed":"07:00-15:00","thu":"07:00-15:00","fri":"07:00-15:00","sat":"closed","sun":"closed"}"#,
        "Theo has been fixing furnaces for sixteen years and air conditioners for fourteen. He owns four thermometers and trusts one."),
    ("Marta Kowal", "Heating and boiler specialist", "1580489944761-15a19d654956", "red", r#"{"mon":"closed","tue":"10:00-20:00","wed":"10:00-20:00","thu":"10:00-20:00","fri":"10:00-20:00","sat":"08:00-16:00","sun":"closed"}"#,
        "Marta looks after most of the radiators in Capitol Hill. If your boiler is older than you are, ask for her."),
    ("Sam Ortega", "System design and quotes", "1531427186611-ecfd6d936c79", "green", r#"{"mon":"09:00-17:00","tue":"09:00-17:00","wed":"09:00-17:00","thu":"11:00-19:00","fri":"09:00-15:00","sat":"closed","sun":"closed"}"#,
        "Sam measures houses. He will tell you what size system you need, what it will cost to run and when it is worth waiting."),
];

const HVAC_SERVICES: &[Svc] = &[
    Svc { name: "Cooling tune-up", cat: 0, image: "1600210492486-724fe5c67fb0", tint: "blue", minutes: 90, after: TRAVEL, price: 12900, payment: "onsite", capacity: 1, location: "At your home", featured: true, staff: &[0, 1],
        summary: "Coils cleaned, refrigerant checked and the drain cleared, before the first hot week.",
        body: &[P("One system, looked at from the thermostat to the unit outside. We clean what needs cleaning, measure the rest and leave you the readings."), H("What helps"), L(&["Clear a couple of feet around the outdoor unit.", "Know where the breaker panel is.", "Leave the system as you normally run it."])] },
    Svc { name: "Heating tune-up", cat: 0, image: "1476703993599-0035a21b17a9", tint: "blue", minutes: 90, after: TRAVEL, price: 12900, payment: "onsite", capacity: 1, location: "At your home", featured: true, staff: &[0, 1],
        summary: "Burner, heat exchanger and flue, with a combustion test you get a copy of.",
        body: &[P("The visit that finds the small problem in October and saves you the big one in January. It includes a carbon monoxide check in every room.")] },
    Svc { name: "Boiler service", cat: 0, image: "1599028274511-e02a767949a3", tint: "blue", minutes: 120, after: TRAVEL, price: 14900, payment: "onsite", capacity: 1, location: "At your home", featured: false, staff: &[1],
        summary: "The boiler cleaned and tested, and the radiators bled and balanced.",
        body: &[P("For hot-water and steam systems of any age. We also check the pressure, the expansion tank and every valve we can reach.")] },
    Svc { name: "Urgent repair", cat: 1, image: "1621905251918-48416bd8575a", tint: "red", minutes: 120, after: TRAVEL, price: 8900, payment: "onsite", capacity: 1, location: "At your home", featured: true, staff: &[0, 1],
        summary: "No heat, no cooling or water where it should not be. The next free time today.",
        body: &[P("Book the first time you see and keep your phone near you; we ring when we are half an hour away. If it cannot wait at all, call us instead and we will send whoever is closest."), H("If you smell gas"), P("Leave the house, call your gas company from outside, and then call us.")] },
    Svc { name: "Repair visit", cat: 1, image: "1621905251189-08b45d6a269e", tint: "red", minutes: 120, after: TRAVEL, price: 8900, payment: "onsite", capacity: 1, location: "At your home", featured: false, staff: &[0, 1],
        summary: "It works, but it is noisy, uneven or costing too much.",
        body: &[P("We find out what is wrong, show you, and give you the price in writing. If you go ahead, the visit fee comes off the bill.")] },
    Svc { name: "New system quote", cat: 2, image: "1513584684374-8bab748fbf90", tint: "green", minutes: 60, after: TRAVEL, price: 0, payment: "none", capacity: 1, location: "At your home", featured: true, staff: &[2],
        summary: "We measure the house and leave you two or three options, with the running costs.",
        body: &[P("A room-by-room load calculation, a look at the ducts and the electrical panel, and a written quote that holds for thirty days. It includes the rebates you can claim.")] },
    Svc { name: "Ask a technician", cat: 3, image: "1545259741-2ea3ebf61fa3", tint: "purple", minutes: 20, after: 10, price: 0, payment: "none", capacity: 1, location: "", featured: false, staff: &[0, 2],
        summary: "Twenty minutes on a video call. Quite often that is all it takes.",
        body: &[P("Point your phone at the thermostat, the unit or the puddle and we will tell you what we think. If it needs a visit, we book it while we talk.")] },
];

/// The heating and cooling company behind the Plenum theme's demo (theme
/// demo tool `booking-hvac`; `vuuut seed-theme-demo --theme plenum`).
/// Services already on the site are skipped.
pub async fn seed_hvac_company(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    Ok(load(db, settings, &HVAC, usize::MAX).await?.services.len())
}

// ---------------------------------------------------------------------------
// The plumber (Ferrule's demo)
// ---------------------------------------------------------------------------

fn plumber_questions(cat: usize) -> Vec<rules::Question> {
    let address = question("Address for the visit", "text", true);
    match cat {
        0 => vec![
            address,
            question("What is the problem?", "long", true),
            question("Is the water turned off?", "yesno", false),
        ],
        1 => vec![address, question("Anything we should look at?", "long", false)],
        _ => vec![address, question("What would you like installed?", "long", true)],
    }
}

const PLUMBER: Business = Business {
    cats: PLUMBER_CATS,
    staff: PLUMBER_STAFF,
    services: PLUMBER_SERVICES,
    customers: CUSTOMERS,
    address: "218 Glenwood Avenue, Raleigh, NC 27603",
    title: "Book a plumber",
    intro: "Choose a service, a day and a time. You will get a confirmation by email and can change or cancel the visit online.",
    video_cats: &[],
    any_cats: &[],
    urgent_cats: &[0],
    questions: plumber_questions,
    hours: Some(r#"{"mon":"07:00-19:00","tue":"07:00-19:00","wed":"07:00-19:00","thu":"07:00-19:00","fri":"07:00-19:00","sat":"08:00-16:00","sun":"closed"}"#),
};

const PLUMBER_CATS: &[(&str, &str, &str)] = &[
    ("Plumbing repairs", "red", "The visit fee covers the diagnosis and is deducted if you go ahead with the repair."),
    ("Maintenance visits", "blue", "Regular checks that prevent leaks, blockages and high water bills."),
    ("Free estimates", "green", "We visit, measure and send you a fixed price in writing."),
];

const PLUMBER_STAFF: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
        "Owen Marlow",
        "Master plumber",
        "1607990281513-2c110a25bd8c",
        "blue",
        r#"{"mon":"07:00-15:00","tue":"07:00-15:00","wed":"07:00-15:00","thu":"07:00-15:00","fri":"07:00-15:00","sat":"closed","sun":"closed"}"#,
        "Owen founded Marlow Plumbing in 2004 and has been a licensed master plumber for more than twenty years.",
    ),
    (
        "Grace Whitman",
        "Bathroom and kitchen plumber",
        "1508214751196-bcfd4ca60f91",
        "teal",
        r#"{"mon":"09:00-17:00","tue":"09:00-17:00","wed":"09:00-17:00","thu":"09:00-17:00","fri":"09:00-15:00","sat":"closed","sun":"closed"}"#,
        "Grace plans and installs bathrooms and kitchens, from the first drawing to the final connection.",
    ),
    (
        "Malik Johnson",
        "Drain and sewer plumber",
        "1522529599102-193c0d76b5b6",
        "amber",
        r#"{"mon":"11:00-19:00","tue":"11:00-19:00","wed":"11:00-19:00","thu":"11:00-19:00","fri":"11:00-19:00","sat":"08:00-16:00","sun":"closed"}"#,
        "Malik clears blocked drains and inspects sewer lines with a camera, so the cause is found the first time.",
    ),
    (
        "Daniel Reyes",
        "Water heater plumber",
        "1507003211169-0a1dd7228f2d",
        "purple",
        r#"{"mon":"closed","tue":"08:00-16:00","wed":"08:00-16:00","thu":"08:00-16:00","fri":"08:00-16:00","sat":"08:00-16:00","sun":"closed"}"#,
        "Daniel repairs and installs tank and tankless water heaters and is certified by all major manufacturers.",
    ),
];

const PLUMBER_SERVICES: &[Svc] = &[
    Svc { name: "Emergency repair", cat: 0, image: "1542013936693-884638332954", tint: "red", minutes: 90, after: TRAVEL, price: 9900, payment: "onsite", capacity: 1, location: "At your home", featured: true, staff: &[0, 2],
        summary: "Burst pipes, major leaks and overflowing drains, at the next available time today.",
        body: &[P("Choose the first available time and we will call you to confirm. If water is still running, turn off the main valve and call us directly."), H("Before we arrive"), L(&["Turn off the water at the main valve.", "Switch off electricity near the leak if it is safe to do so.", "Move furniture and valuables away from the water."])] },
    Svc { name: "Leak repair", cat: 0, image: "1676210134190-3f2c0d5cf58d", tint: "red", minutes: 90, after: TRAVEL, price: 7900, payment: "onsite", capacity: 1, location: "At your home", featured: true, staff: &[0, 1],
        summary: "Dripping faucets, leaking pipes and running toilets.",
        body: &[P("We find the source of the leak, give you a fixed price and complete most repairs during the same visit.")] },
    Svc { name: "Drain cleaning", cat: 0, image: "1521207418485-99c705420785", tint: "red", minutes: 60, after: TRAVEL, price: 12900, payment: "onsite", capacity: 1, location: "At your home", featured: true, staff: &[2],
        summary: "Blocked sinks, showers, toilets and main lines.",
        body: &[P("We clear the blockage and check the line with a camera to make sure it stays clear.")] },
    Svc { name: "Water heater service", cat: 1, image: "1620653713380-7a34b773fef8", tint: "blue", minutes: 60, after: TRAVEL, price: 11900, payment: "onsite", capacity: 1, location: "At your home", featured: false, staff: &[3],
        summary: "An annual flush and safety check for tank and tankless heaters.",
        body: &[P("Regular service extends the life of your water heater and keeps your energy costs down.")] },
    Svc { name: "Annual plumbing check", cat: 1, image: "1676210133055-eab6ef033ce3", tint: "blue", minutes: 90, after: TRAVEL, price: 14900, payment: "onsite", capacity: 1, location: "At your home", featured: false, staff: &[0, 3],
        summary: "Every faucet, valve and visible pipe inspected, with a written report.",
        body: &[P("The report lists anything that needs attention, how urgent it is and what it will cost.")] },
    Svc { name: "Bathroom or kitchen estimate", cat: 2, image: "1584622650111-993a426fbf0a", tint: "green", minutes: 60, after: TRAVEL, price: 0, payment: "none", capacity: 1, location: "At your home", featured: false, staff: &[1],
        summary: "A free visit to measure the room and discuss your ideas.",
        body: &[P("You will receive a fixed price in writing within three working days.")] },
    Svc { name: "Water heater estimate", cat: 2, image: "1620653713380-7a34b773fef8", tint: "green", minutes: 45, after: TRAVEL, price: 0, payment: "none", capacity: 1, location: "At your home", featured: false, staff: &[3],
        summary: "Find the right size and type of heater for your home.",
        body: &[P("We compare tank and tankless options and show you the running cost of each.")] },
];

/// The plumber behind the Ferrule theme's demo (theme demo tool
/// `booking-plumber`; `vuuut seed-theme-demo --theme ferrule`). Services
/// already on the site are skipped.
pub async fn seed_plumber(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    Ok(load(db, settings, &PLUMBER, usize::MAX).await?.services.len())
}

fn restaurant_questions(_cat: usize) -> Vec<rules::Question> {
    vec![question("Allergies or diets?", "text", false), question("Are you celebrating something?", "text", false)]
}

/// Meals are the services, rooms are the "staff" and guests are the seats.
/// Each room's hours are cut into sittings, so everyone at a sitting shares
/// one start time and the seats left are right.
const RESTAURANT: Business = Business {
    cats: RESTAURANT_CATS,
    staff: RESTAURANT_ROOMS,
    services: RESTAURANT_MEALS,
    customers: CUSTOMERS,
    address: "48 Exchange Street, Portland, ME 04101",
    title: "Book a table",
    intro: "Choose a meal, a day and a time. You will get a confirmation by email and can change or cancel your table online.",
    video_cats: &[],
    any_cats: &[],
    urgent_cats: &[],
    questions: restaurant_questions,
    hours: Some(
        r#"{"mon":"closed","tue":"11:30-22:00","wed":"11:30-22:00","thu":"11:30-22:00","fri":"11:30-22:00","sat":"10:00-22:00","sun":"10:00-22:00"}"#,
    ),
};

const RESTAURANT_CATS: &[(&str, &str, &str)] = &[
    ("Dinner tables", "amber", "Every evening except Monday."),
    ("Daytime tables", "teal", "Lunch during the week and brunch on Saturday and Sunday."),
];

const RESTAURANT_ROOMS: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
        "Dining room",
        "By the open kitchen",
        "1578474846511-04ba529f0b88",
        "amber",
        r#"{"mon":"closed","tue":"17:30-19:30,20:00-22:00","wed":"17:30-19:30,20:00-22:00","thu":"17:30-19:30,20:00-22:00","fri":"17:30-19:30,20:00-22:00","sat":"17:30-19:30,20:00-22:00","sun":"17:30-19:30,20:00-22:00"}"#,
        "Our main dining room with a view of the open kitchen.",
    ),
    (
        "Garden room",
        "With a glass roof and plants",
        "1537047902294-62a40c20a6ae",
        "green",
        r#"{"mon":"closed","tue":"closed","wed":"17:30-19:30,20:00-22:00","thu":"17:30-19:30,20:00-22:00","fri":"17:30-19:30,20:00-22:00","sat":"17:30-19:30,20:00-22:00","sun":"closed"}"#,
        "A quiet, green room with a glass roof.",
    ),
    (
        "Kitchen counter",
        "Seats in front of the open kitchen",
        "1577219491135-ce391730fb2c",
        "red",
        r#"{"mon":"closed","tue":"closed","wed":"closed","thu":"19:00-22:00","fri":"19:00-22:00","sat":"19:00-22:00","sun":"closed"}"#,
        "Eight seats with a direct view of our chefs at work.",
    ),
    (
        "Front room",
        "Tables by the window",
        "1554118811-1e0d58224f24",
        "teal",
        r#"{"mon":"closed","tue":"11:30-13:00,13:00-14:30","wed":"11:30-13:00,13:00-14:30","thu":"11:30-13:00,13:00-14:30","fri":"11:30-13:00,13:00-14:30","sat":"closed","sun":"closed"}"#,
        "Bright tables beside the windows.",
    ),
    (
        "Terrace",
        "Outdoors, with a view of the harbor",
        "1559339352-11d035aa65de",
        "blue",
        r#"{"mon":"closed","tue":"closed","wed":"closed","thu":"closed","fri":"closed","sat":"10:00-12:00,12:00-14:00","sun":"10:00-12:00,12:00-14:00"}"#,
        "A covered and heated terrace with a view of the harbor.",
    ),
];

const RESTAURANT_MEALS: &[Svc] = &[
    Svc {
        name: "Dinner",
        cat: 0,
        image: "1414235077428-338989a2e8c0",
        tint: "amber",
        minutes: 120,
        after: 0,
        price: 0,
        payment: "none",
        capacity: 40,
        location: "",
        featured: true,
        staff: &[0, 1],
        summary: "Enjoy our full dinner menu in the dining room or the garden room.",
        body: &[P("Your table is reserved for two hours. Please let us know about any allergies or special requests.")],
    },
    Svc {
        name: "Lunch",
        cat: 1,
        image: "1467003909585-2f8a72700288",
        tint: "teal",
        minutes: 90,
        after: 0,
        price: 0,
        payment: "none",
        capacity: 24,
        location: "",
        featured: true,
        staff: &[3],
        summary: "A fresh lunch menu, served Tuesday to Friday.",
        body: &[P("Choose from our seasonal lunch menu, with a two-course option for $26.")],
    },
    Svc {
        name: "Weekend brunch",
        cat: 1,
        image: "1484723091739-30a097e8f929",
        tint: "teal",
        minutes: 120,
        after: 0,
        price: 0,
        payment: "none",
        capacity: 30,
        location: "",
        featured: true,
        staff: &[4],
        summary: "A relaxed brunch, served Saturday and Sunday on the terrace.",
        body: &[P("Enjoy fresh eggs, French toast and specialty coffee with friends and family.")],
    },
    Svc {
        name: "Dinner at the kitchen counter",
        cat: 0,
        image: "1577219491135-ce391730fb2c",
        tint: "red",
        minutes: 180,
        after: 0,
        price: 9500,
        payment: "onsite",
        capacity: 8,
        location: "",
        featured: false,
        staff: &[2],
        summary: "A seven-course tasting menu, prepared in front of you.",
        body: &[
            P("A special evening with our chefs. Please inform us about allergies at least one day in advance."),
            L(&["Seven courses", "Optional wine pairing for $55", "Three hours"]),
        ],
    },
];

/// The restaurant behind the Cloche theme's demo (theme demo tool
/// `booking-restaurant`; `vuuut seed-theme-demo --theme cloche`). Meals
/// already on the site are skipped.
pub async fn seed_restaurant(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    Ok(load(db, settings, &RESTAURANT, usize::MAX).await?.services.len())
}
