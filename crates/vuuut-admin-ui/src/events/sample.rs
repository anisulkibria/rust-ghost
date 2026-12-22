//! "Load sample events": a small arts-and-community programme — a weekly run
//! club, a ticketed pottery workshop, a monthly meetup with a waitlist, an
//! online webinar, a two-day market, a weekend retreat that needs approval,
//! a members-only breakfast, one past event, one cancelled and one draft —
//! in four calendars and three venues, with attendees, so the Overview, the
//! Calendar, check-in and a theme can be seen working at once. Attendees are
//! `@example.com` addresses and are never emailed.

use super::*;
use vuuut_core::demos::{document, Block, Block::*};

const IMG: &str = "https://images.unsplash.com/photo-";

const CALS: &[(&str, &str, &str)] = &[
    ("Workshops", "amber", "Hands-on sessions in small groups — make something and take it home."),
    ("Talks", "blue", "Meetups, talks and conversations with people doing interesting work."),
    ("Community", "green", "Free get-togethers, markets and volunteer days for everyone."),
    ("Online", "purple", "Join from anywhere — webinars and live streams."),
];

const VENUES: &[(&str, &str, &str, &str, i64, &str)] = &[
    (
        "The Glasshouse",
        "14 Willow Lane",
        "Bath",
        "United Kingdom",
        120,
        "Step-free entrance on Willow Lane. The nearest car park is Charlotte Street, a five-minute walk.",
    ),
    (
        "Northside Community Hall",
        "2 Mill Street",
        "Bristol",
        "United Kingdom",
        60,
        "Bike racks at the front; tea and coffee are always on.",
    ),
    (
        "Riverside Park",
        "Riverside Walk",
        "Bath",
        "United Kingdom",
        0,
        "Meet by the bandstand. In heavy rain we'll post any change on this page.",
    ),
];

/// Where each sample venue sits, so its page can show a map (Tools → Maps).
/// Fictional places get coordinates in a believable spot nearby.
fn venue_coords(name: &str) -> (&'static str, &'static str) {
    match name {
        "The Glasshouse" => ("51.3837", "-2.3597"),
        "Northside Community Hall" => ("51.4693", "-2.5904"),
        "Riverside Park" => ("51.3799", "-2.3567"),
        "The Great Hall" => ("52.2053", "0.1218"),
        "Harlow Lecture Theatre" => ("52.2033", "0.1240"),
        "University Library" => ("52.2047", "0.1167"),
        "The Main Hall" | "The Sports Field" | "The Library" => ("23.7925", "90.4078"),
        "District Office Conference Room" => ("23.6238", "90.5000"),
        "Riverside Town Hall" => ("23.6215", "90.4985"),
        "Ward 4 Community Centre" => ("23.6189", "90.5032"),
        "Kheya Foundation, Dhaka office" => ("23.7465", "90.3760"),
        "Hatirjheel Amphitheatre" => ("23.7550", "90.4010"),
        "Kheya warehouse, Tejgaon" => ("23.7639", "90.3925"),
        _ => ("", ""),
    }
}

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

const FIRST: &[&str] = &[
    "Ada", "Ben", "Chloe", "Dev", "Ella", "Femi", "Grace", "Hugo", "Isla", "Jon", "Kara", "Leo", "Maya", "Nia", "Owen",
    "Priya", "Quinn", "Ravi", "Sara", "Tom", "Uma", "Vic", "Will", "Yara", "Zoe",
];
const LAST: &[&str] = &[
    "Adams", "Brook", "Chen", "Diaz", "Evans", "Frost", "Gill", "Hart", "Iqbal", "Jones", "Khan", "Lowe", "Morgan",
    "Novak", "Okafor", "Patel", "Reid", "Shaw", "Turner", "Vance", "Walsh", "Young",
];

pub(crate) async fn events_sample_load(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match load_sample(&state.db, &state.settings, zone(&state).name()).await {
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
pub async fn load_sample(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    site_tz: &str,
) -> vuuut_core::Result<usize> {
    load_programme(db, settings, site_tz, &GENERAL).await
}

/// `events-university` in a theme demo (Collegium): a university's public
/// programme — lectures, open days, a concert, a study fair, a weekly
/// research seminar and last term's graduation — instead of the arts and
/// community sample. Nothing is loaded when the site already has events.
pub async fn seed_university_events(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
) -> vuuut_core::Result<usize> {
    if !repo::events(db, false).await.is_empty() {
        return Ok(0);
    }
    let tz = settings.get_str("timezone").unwrap_or_default();
    load_programme(db, settings, &tz, &UNIVERSITY).await
}

/// One sample programme.
struct Programme {
    cals: &'static [(&'static str, &'static str, &'static str)],
    venues: &'static [(&'static str, &'static str, &'static str, &'static str, i64, &'static str)],
    events: &'static [Ev],
    title: &'static str,
    intro: &'static str,
}

const GENERAL: Programme = Programme {
    cals: CALS,
    venues: VENUES,
    events: EVENTS,
    title: "What's on",
    intro: "Workshops, talks and community get-togethers — in person and online. Subscribe to the calendar so you never miss one.",
};

const UNIVERSITY: Programme = Programme {
    cals: &[
        ("Public lectures", "blue", "Talks by our academics and visiting speakers — free and open to everyone."),
        ("Open days & visits", "green", "Open days, campus tours and family science days."),
        ("Arts & culture", "amber", "Concerts, exhibitions and evenings in the library."),
        ("Online", "purple", "Webinars and live streams you can join from anywhere."),
    ],
    venues: &[
        ("The Great Hall", "Riverside Road", "Northbridge", "United Kingdom", 600, "The main entrance on Riverside Road is step-free. Visitor parking is in the North car park."),
        ("Harlow Lecture Theatre", "Faculty of Engineering, Mill Lane", "Northbridge", "United Kingdom", 240, "Ground floor of the Engineering building, with a hearing loop and wheelchair spaces in the front row."),
        ("University Library", "Library Square", "Northbridge", "United Kingdom", 90, "Bring photo ID to sign in at the front desk after 6pm."),
    ],
    events: &[
        Ev { title: "Undergraduate Open Day", cal: 1, venue: Some(0), image: "1568792923760-d70635a89fdc", day: 6, at: (10, 0), minutes: 360, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 600, waitlist: true, approval: false, visibility: "public", status: "published", featured: true, tickets: &[],
            summary: "Meet our academics, tour the campus and the halls, and ask current students anything.", organizer: "Registrar's Office", attendees: &[(42, 2, "confirmed")],
            body: &[P("Spend a day with us. Every faculty runs taster lectures and drop-in stands, and our student ambassadors lead campus and accommodation tours all day."), H("The day at a glance"), L(&["10:00 Welcome from the Vice-Chancellor in the Great Hall", "10:45 Subject talks and taster lectures", "12:30 Lunch and the student life fair", "14:00 Campus and accommodation tours", "15:30 Admissions and funding Q&A"]), P("Booking helps us plan; you are welcome to bring a parent or friend.")] },
        Ev { title: "Public Lecture: Can Machines Understand Language?", cal: 0, venue: Some(1), image: "1606761568499-6d2451b23c66", day: 4, at: (18, 0), minutes: 90, all_day_days: 0, repeat: None,
            mode: "hybrid", registration: "rsvp", capacity: 240, waitlist: true, approval: false, visibility: "public", status: "published", featured: true, tickets: &[],
            summary: "Dr Amina Yusuf on what today's language models can and cannot do.", organizer: "Faculty of Engineering", attendees: &[(61, 1, "confirmed")],
            body: &[P("Large language models write essays, pass exams and hold conversations. But do they understand anything? Dr Amina Yusuf explains how they work, where they fail, and what that tells us about understanding itself."), P("The lecture is followed by questions from the audience and a drinks reception. It is also streamed live — register to get the link.")] },
        Ev { title: "Thursday Research Seminar", cal: 0, venue: Some(1), image: "1519452575417-564c1401ecc0", day: 2, at: (13, 0), minutes: 60, all_day_days: 0, repeat: Some(("weekly", 1, 0)),
            mode: "hybrid", registration: "rsvp", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "A weekly lunchtime talk from a different faculty — bring your lunch and your questions.", organizer: "Research Office", attendees: &[(18, 1, "confirmed")],
            body: &[P("Every Thursday in term one of our researchers spends forty minutes on what they are working on, for an audience from every subject. Twenty minutes of questions follow."), P("All staff, students and members of the public are welcome.")] },
        Ev { title: "Winter Choral Concert", cal: 2, venue: Some(0), image: "1475721027785-f74eccf877e2", day: 10, at: (19, 30), minutes: 120, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "tickets", capacity: 500, waitlist: false, approval: false, visibility: "public", status: "published", featured: false,
            tickets: &[("Standard", 1500, 0, "Unreserved seating"), ("Students", 500, 0, "Bring your student card")],
            summary: "The University Choir and Chamber Orchestra in a candlelit programme of winter music.", organizer: "Faculty of Arts & Humanities", attendees: &[(36, 2, "confirmed")],
            body: &[P("The University Choir and Chamber Orchestra close the term with Bach, Britten and carols for everyone to sing, in the candlelit Great Hall."), P("Mulled wine and mince pies are served in the interval.")] },
        Ev { title: "Graduate Study Fair", cal: 3, venue: None, image: "1522202176988-66273c2fd55f", day: 8, at: (16, 0), minutes: 90, all_day_days: 0, repeat: None,
            mode: "online", registration: "rsvp", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Meet our master's and PhD programme leads online and ask about funding.", organizer: "Registrar's Office", attendees: &[(33, 1, "confirmed")],
            body: &[P("Every graduate programme has a virtual room with its programme lead, and our funding team runs a session on scholarships and studentships every half hour.")] },
        Ev { title: "Library Late: Rare Books Night", cal: 2, venue: Some(2), image: "1532012197267-da84d127e765", day: 17, at: (18, 0), minutes: 180, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 90, waitlist: true, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "See treasures from the special collections up close, after hours.", organizer: "University Library", attendees: &[(54, 1, "confirmed")],
            body: &[P("Our curators bring out manuscripts, early printed books and maps that are rarely on show, and tell the stories behind them. Live music on the reading-room balcony.")] },
        Ev { title: "Family Science Day", cal: 1, venue: Some(1), image: "1554475901-4538ddfbccc2", day: 20, at: (10, 0), minutes: 300, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 150, waitlist: true, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Hands-on chemistry, robots and rockets for children aged 7–14 and their grown-ups.", organizer: "Faculty of Natural Sciences", attendees: &[(40, 3, "confirmed")],
            body: &[P("Our students and researchers run hands-on experiments all day: colour-changing chemistry, build-a-robot, bottle rockets and the cold-but-safe liquid nitrogen show at noon and 3pm.")] },
        Ev { title: "Winter Graduation Ceremony", cal: 1, venue: Some(0), image: "1541339907198-e08756dedf3f", day: -12, at: (11, 0), minutes: 150, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "none", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Congratulations to the class of 2026.", organizer: "", attendees: &[],
            body: &[P("Congratulations to everyone who graduated. Photographs from the day are in the news section.")] },
    ],
    title: "Events",
    intro: "Public lectures, open days, concerts and exhibitions — most of them free and open to everyone.",
};

/// `events-school` in a theme demo (Satchel): a school's calendar of open
/// mornings, sports day, the winter concert, a science fair and a weekly
/// story club — dated to line up with the `ims-school` term dates.
pub async fn seed_school_events(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    if !repo::events(db, false).await.is_empty() {
        return Ok(0);
    }
    let tz = settings.get_str("timezone").unwrap_or_default();
    load_programme(db, settings, &tz, &SCHOOL).await
}

const SCHOOL: Programme = Programme {
    cals: &[
        ("Visit us", "green", "Open mornings, tours and taster days for families thinking of joining."),
        ("School life", "amber", "Sports, music, drama and the days the whole school turns out for."),
        ("Parents", "blue", "Meetings, workshops and coffee mornings for parents and guardians."),
        ("Clubs", "purple", "Weekly clubs and activities after school and on Saturdays."),
    ],
    venues: &[
        ("The Main Hall", "Brightwater International School, Road 7", "Dhaka", "Bangladesh", 450, "Step-free from the main gate. Visitor parking beside the sports field."),
        ("The Sports Field", "Brightwater International School, Road 7", "Dhaka", "Bangladesh", 1200, "Seating under the shade sails; bring a hat and a water bottle."),
        ("The Library", "Brightwater International School, Road 7", "Dhaka", "Bangladesh", 60, "First floor of the Primary building, with a lift."),
    ],
    events: &[
        Ev { title: "Open Morning for New Families", cal: 0, venue: Some(0), image: "1509062522246-3755977927d7", day: 8, at: (9, 30), minutes: 150, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 120, waitlist: true, approval: false, visibility: "public", status: "published", featured: true, tickets: &[],
            summary: "Meet the Principal, see classes at work and ask our students anything — Playgroup to A level.", organizer: "Admissions Office", attendees: &[(38, 2, "confirmed")],
            body: &[P("The best way to know a school is to walk round it on a working morning. Our student guides will show you classrooms, labs, the library and the playground, and every head of stage will be there to answer questions."), H("The morning"), L(&["9:30 Welcome from the Principal in the Main Hall", "9:50 Tours led by our students", "11:00 Meet the heads of each stage", "11:30 Admissions, assessments and fees"]), P("Little ones are welcome — there is a play corner with the Early Years team.")] },
        Ev { title: "Annual Sports Day", cal: 1, venue: Some(1), image: "1461896836934-ffe607ba8211", day: 12, at: (8, 30), minutes: 330, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "none", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: true, tickets: &[],
            summary: "Four houses, every year group and the famous parents' race. Families welcome all day.", organizer: "PE Department", attendees: &[],
            body: &[P("From the Playgroup sack race to the A level relay, every child runs for their house. Points go on the big board through the day and the house cup is presented at 1.30."), P("Food stalls are run by the parents' association, with all proceeds going to the library fund.")] },
        Ev { title: "Winter Concert", cal: 1, venue: Some(0), image: "1511671782779-c97d3d27a1d4", day: 19, at: (17, 0), minutes: 120, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 450, waitlist: true, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "The junior choir, the school orchestra and the A level band, in one evening.", organizer: "Music Department", attendees: &[(64, 3, "confirmed")],
            body: &[P("Two hundred students on one stage: the KG nativity songs, the Class 4 recorders, the senior orchestra and a finale from the A level band."), P("Seats are free but please book so we can plan the hall.")] },
        Ev { title: "Parent–Teacher Meetings", cal: 2, venue: Some(0), image: "1577896851231-70ef18881754", day: 5, at: (14, 0), minutes: 240, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Ten minutes with each of your child's teachers to talk about progress and next steps.", organizer: "Academic Office", attendees: &[(40, 2, "confirmed")],
            body: &[P("Every family is offered a ten-minute slot with each teacher. Reports from the half-yearly examinations are in the parent portal beforehand.")] },
        Ev { title: "Science & Robotics Fair", cal: 1, venue: Some(0), image: "1532094349884-543bc11b234d", day: 26, at: (10, 0), minutes: 240, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 300, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Volcanoes from Class 2, robots from Class 8 and research posters from A level.", organizer: "Science Department", attendees: &[(29, 2, "confirmed")],
            body: &[P("Every year group shows what it has been building and testing this term, and visiting judges from local universities award the Brightwater Science Prize.")] },
        Ev { title: "Saturday Story Club", cal: 3, venue: Some(2), image: "1588075592446-265fd1e6e76f", day: 2, at: (10, 0), minutes: 60, all_day_days: 0, repeat: Some(("weekly", 1, 0)),
            mode: "in_person", registration: "rsvp", capacity: 24, waitlist: true, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Stories, songs and crafts in the library for children aged three to seven.", organizer: "The Library", attendees: &[(14, 1, "confirmed")],
            body: &[P("Our librarians read a new picture book every week, followed by a song and something to make and take home. Open to children from the neighbourhood as well as our own.")] },
    ],
    title: "What's on at school",
    intro: "Open mornings, sports, concerts and clubs — the days that make a school year.",
};

/// `events-city` in a theme demo (Civic): a district office's public
/// calendar — the monthly coordination meeting, a public hearing on the
/// budget, a ward open meeting, a health camp, a land records help desk, a
/// tree-planting drive and Victory Day. Nothing is loaded when the site
/// already has events.
pub async fn seed_city_events(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    if !repo::events(db, false).await.is_empty() {
        return Ok(0);
    }
    let tz = settings.get_str("timezone").unwrap_or_default();
    load_programme(db, settings, &tz, &CITY).await
}

const CITY: Programme = Programme {
    cals: &[
        ("Council & committees", "blue", "Meetings of the district council and its committees. Members of the public may attend and listen."),
        ("Public hearings", "amber", "Hearings where residents can speak on budgets, plans and new rules before they are decided."),
        ("Health & services", "green", "Health camps, help desks and service fairs where you can get things done in person."),
        ("Community", "purple", "National days, drives and events for everyone in the district."),
    ],
    venues: &[
        ("District Office Conference Room", "District Office, Court Road", "Riverside", "Bangladesh", 120, "Ground floor, step-free from the Court Road gate. Bring photo ID to sign in at reception."),
        ("Riverside Town Hall", "Station Road", "Riverside", "Bangladesh", 600, "Step-free main entrance with a hearing loop in the auditorium. Parking behind the hall."),
        ("Ward 4 Community Centre", "Bazar Road, Ward 4", "Riverside", "Bangladesh", 150, "Ground floor hall beside the ward office."),
    ],
    events: &[
        Ev { title: "Public hearing on the 2027–28 district budget", cal: 1, venue: Some(1), image: "1529107386315-e1a2ed48a620", day: 3, at: (10, 0), minutes: 180, all_day_days: 0, repeat: None,
            mode: "hybrid", registration: "rsvp", capacity: 500, waitlist: false, approval: false, visibility: "public", status: "published", featured: true, tickets: &[],
            summary: "Have your say on next year's spending on roads, schools, health and water before the council votes.", organizer: "Finance Section", attendees: &[(48, 1, "confirmed")],
            body: &[P("The draft budget for 2027–28 is published on the notice board. At this hearing the Finance Section presents it, and any resident may speak for up to three minutes."), H("How to take part"), L(&["Register below to speak, or just come and listen", "Written comments can be sent to the Finance Section until the day of the hearing", "The hearing is streamed live; register to get the link"]), P("A summary of every comment received will be published with the final budget.")] },
        Ev { title: "Monthly district coordination meeting", cal: 0, venue: Some(0), image: "1517245386807-bb43f82c33c4", day: 7, at: (11, 0), minutes: 120, all_day_days: 0, repeat: Some(("monthly_nth", 2, 0)),
            mode: "in_person", registration: "none", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Heads of every office report on development projects, law and order, and services. Open to the public.", organizer: "Office of the Deputy Commissioner", attendees: &[],
            body: &[P("Chaired by the Deputy Commissioner, the coordination meeting brings together the heads of every government office in the district. The agenda and the minutes of the last meeting are on the notice board."), P("Members of the public may attend and listen. Seats are limited to the first forty visitors.")] },
        Ev { title: "Ward 4 open meeting: roads, drains and street lights", cal: 0, venue: Some(2), image: "1541888946425-d81bb19240f5", day: 9, at: (16, 0), minutes: 90, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "none", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Meet your ward councillor and the engineers about the repairs planned for Ward 4.", organizer: "Ward 4 Councillor's Office", attendees: &[],
            body: &[P("The Public Works Section will show the plan for repairing roads and drains in Ward 4 this winter, and take questions about street lights and waterlogging."), P("Bring the location of any problem you want fixed; officers will log it at the meeting.")] },
        Ev { title: "Free health camp: eyes, blood pressure and diabetes", cal: 2, venue: Some(1), image: "1631815588090-d4bfec5b1ccb", day: 12, at: (9, 0), minutes: 420, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 400, waitlist: true, approval: false, visibility: "public", status: "published", featured: true, tickets: &[],
            summary: "Free check-ups, reading glasses and advice from doctors of the District Hospital.", organizer: "Civil Surgeon's Office", attendees: &[(96, 1, "confirmed")],
            body: &[P("Doctors and nurses from the District Hospital offer free eye tests, blood pressure and blood sugar checks. Reading glasses are given free to anyone who needs them."), H("What to bring"), L(&["Your national ID card or birth certificate", "Any medicines you take now", "Your previous prescriptions, if you have them"])] },
        Ev { title: "Land records help desk: e-mutation and porcha", cal: 2, venue: Some(0), image: "1560518883-ce09059eeffa", day: 2, at: (10, 0), minutes: 300, all_day_days: 0, repeat: Some(("weekly", 1, 0)),
            mode: "in_person", registration: "none", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Bring your papers: staff help you apply for mutation and certified copies of land records online.", organizer: "Revenue Section", attendees: &[],
            body: &[P("Every week, staff of the Revenue Section help residents apply online for mutation (namjari) and certified copies of land records, and check the status of applications already made."), P("Bring your deed, the previous record of rights and your national ID card.")] },
        Ev { title: "Victory Day celebration", cal: 3, venue: Some(1), image: "1511632765486-a01980e01a18", day: 5, at: (8, 0), minutes: 600, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "none", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Wreath-laying, a parade by schools and the cultural programme in the evening.", organizer: "District Administration", attendees: &[],
            body: &[P("The day begins with a gun salute and the laying of wreaths at the memorial at 8 am, followed by a parade of schools and scout troops. The cultural programme starts at 5 pm at the Town Hall.")] },
        Ev { title: "Tree-planting drive along the embankment", cal: 3, venue: None, image: "1523348837708-15d4a09cfac2", day: 19, at: (9, 0), minutes: 180, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 200, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Help plant 5,000 saplings along the river embankment. Saplings, tools and lunch provided.", organizer: "Forest and Environment Section", attendees: &[(64, 1, "confirmed")],
            body: &[P("Volunteers of every age are welcome. Meet at the embankment road gate at 9 am; saplings, gloves, tools and lunch are provided."), P("School groups should register in advance so we can plan the planting plots.")] },
    ],
    title: "Public meetings and events",
    intro: "Council meetings, public hearings, health camps and community events in the district. Most are free and open to everyone.",
};

/// `events-ngo` in a theme demo (Groundswell): a charity's calendar — a
/// charity run, volunteer days, a donor open day, an online report launch
/// and a Victory Day relief-packing drive. Nothing is loaded when the site
/// already has events.
pub async fn seed_ngo_events(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    if !repo::events(db, false).await.is_empty() {
        return Ok(0);
    }
    let tz = settings.get_str("timezone").unwrap_or_default();
    load_programme(db, settings, &tz, &NGO).await
}

const NGO: Programme = Programme {
    cals: &[
        ("Volunteer days", "green", "Packing, planting, teaching and cleaning up. Come for a morning; no experience needed."),
        ("Fundraisers", "amber", "Runs, dinners and challenges that raise money for our programmes."),
        ("Talks & reports", "blue", "Launches, briefings and open days where you can question our teams."),
    ],
    venues: &[
        ("Kheya Foundation, Dhaka office", "House 12, Road 7, Dhanmondi", "Dhaka", "Bangladesh", 80, "Second floor, with a lift. The nearest bus stop is Dhanmondi 7."),
        ("Hatirjheel Amphitheatre", "Hatirjheel lakeside", "Dhaka", "Bangladesh", 1500, "Start and finish by the amphitheatre steps. Water stations every 2 km."),
        ("Kheya warehouse, Tejgaon", "Plot 44, Tejgaon Industrial Area", "Dhaka", "Bangladesh", 120, "Wear closed shoes. Gloves and tea are provided."),
    ],
    events: &[
        Ev { title: "Run for the River Schools: 5 km and 10 km", cal: 1, venue: Some(1), image: "1488521787991-ed7bbaae773c", day: 16, at: (6, 30), minutes: 180, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "tickets", capacity: 1200, waitlist: false, approval: false, visibility: "public", status: "published", featured: true,
            tickets: &[("10 km", 1500, 0, "Includes a T-shirt, medal and breakfast"), ("5 km", 1000, 0, "Includes a T-shirt and medal"), ("Under 16", 500, 0, "5 km, with an adult")],
            summary: "Every registration keeps a boat school running for a day. Walk, jog or race around Hatirjheel.", organizer: "Kheya Foundation", attendees: &[(212, 1, "confirmed"), (18, 2, "confirmed")],
            body: &[P("Our biggest fundraiser of the year, around the Hatirjheel lake. Run it, jog it or walk it with your family — every entry fee goes to the river-island schools."), H("On the day"), L(&["Bag drop opens at 5.45 am", "The 10 km starts at 6.30 am, the 5 km at 6.45 am", "Breakfast and medals at the amphitheatre"]), P("Raise more by making a fundraising page: tell friends why you're running.")] },
        Ev { title: "Relief-packing day for the cyclone appeal", cal: 0, venue: Some(2), image: "1593113598332-cd288d649433", day: 3, at: (9, 0), minutes: 240, all_day_days: 0, repeat: Some(("weekly", 1, 0)),
            mode: "in_person", registration: "rsvp", capacity: 60, waitlist: true, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Pack food and hygiene kits for families on the Satkhira coast. Every Saturday until the appeal closes.", organizer: "Volunteer Office", attendees: &[(41, 1, "confirmed")],
            body: &[P("Each kit feeds a family of five for two weeks. In a morning, a team of sixty packs around 1,500 of them for the trucks that leave on Sunday."), P("Come alone or bring friends; groups of more than ten, please tell us in advance.")] },
        Ev { title: "Launch of the annual report 2025–26", cal: 2, venue: None, image: "1531206715517-5c0ba140b2b8", day: 7, at: (18, 0), minutes: 75, all_day_days: 0, repeat: None,
            mode: "online", registration: "rsvp", capacity: 0, waitlist: false, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Our chief executive and programme leads walk through the year — and take your questions live.", organizer: "Communications", attendees: &[(88, 1, "confirmed")],
            body: &[P("Forty-five minutes on what we did, what it cost and what we got wrong, then half an hour of your questions. The recording will be on this page afterwards.")] },
        Ev { title: "Donor open day at the Dhaka office", cal: 2, venue: Some(0), image: "1559027615-cd4628902d4a", day: 23, at: (15, 0), minutes: 120, all_day_days: 0, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 60, waitlist: true, approval: false, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Meet the teams who spend your gifts, see the dashboards we use and ask anything.", organizer: "Supporter Care", attendees: &[(23, 1, "confirmed")],
            body: &[P("Monthly givers and anyone thinking of becoming one are welcome. Tea, a short film from the haor schools, and time with the finance team to ask how the money moves.")] },
        Ev { title: "Mangrove planting in Shyamnagar", cal: 0, venue: None, image: "1523348837708-15d4a09cfac2", day: 30, at: (8, 0), minutes: 0, all_day_days: 2, repeat: None,
            mode: "in_person", registration: "rsvp", capacity: 40, waitlist: true, approval: true, visibility: "public", status: "published", featured: false, tickets: &[],
            summary: "Two days planting 10,000 mangrove saplings with the villagers who will look after them.", organizer: "Climate Programme", attendees: &[(31, 1, "confirmed")],
            body: &[P("Travel from Dhaka on Thursday night by bus; we plant on Friday and Saturday and stay in the village. Travel, food and a bed are covered; you bring sun cream and boots you can get muddy.")] },
    ],
    title: "Events",
    intro: "Volunteer days, fundraisers and briefings. Come along, bring friends, and see where your support goes.",
};

/// `events-tours` in a theme demo (Milepost): a tour operator's departures.
/// Each tour is one event that repeats every few weeks, with a price for a
/// shared and a single room and a small group's worth of places.
pub async fn seed_tour_departures(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    if !repo::events(db, false).await.is_empty() {
        return Ok(0);
    }
    let tz = settings.get_str("timezone").unwrap_or_default();
    load_programme(db, settings, &tz, &TOURS).await
}

const TOURS: Programme = Programme {
    cals: &[
        ("Europe", "green", "Walking, food and wide open roads, close to home."),
        ("Africa", "amber", "Safaris, mountain villages and old cities."),
        ("Asia", "red", "Temples, trains and the highest paths in the world."),
        ("South America", "blue", "The Andes, on foot and by train."),
    ],
    venues: &[],
    events: &[
        Ev { title: "Inca Trail and Machu Picchu", cal: 3, venue: None, image: "1526392060635-9d6019884377", day: 9, at: (9, 0), minutes: 60 * (24 * 7 + 8), all_day_days: 0, repeat: Some(("weekly", 3, 10)),
            mode: "in_person", registration: "tickets", capacity: 12, waitlist: true, approval: false, visibility: "public", status: "published", featured: true,
            tickets: &[("Shared room", 149000, 0, "Per person, sharing a twin room or tent"), ("Single room", 178000, 0, "A room and tent to yourself")],
            summary: "Four days on foot to the Sun Gate, with a day in Cusco before and after.", organizer: "Lucía Quispe", attendees: &[(3, 2, "confirmed"), (2, 1, "confirmed")],
            body: &[P("The price covers the guide, porters, permits, camping equipment, hotels in Cusco and all meals on the trail. Flights to Cusco are not included.")] },
        Ev { title: "Serengeti and Ngorongoro safari", cal: 1, venue: None, image: "1516426122078-c23e76319801", day: 16, at: (9, 0), minutes: 60 * (24 * 6 + 8), all_day_days: 0, repeat: Some(("weekly", 3, 10)),
            mode: "in_person", registration: "tickets", capacity: 6, waitlist: true, approval: false, visibility: "public", status: "published", featured: true,
            tickets: &[("Shared tent", 265000, 0, "Per person, sharing a twin tent"), ("Single tent", 312000, 0, "A tent to yourself")],
            summary: "Six guests, one open vehicle and a week in the best of northern Tanzania.", organizer: "Joseph Mollel", attendees: &[(1, 2, "confirmed"), (1, 1, "confirmed")],
            body: &[P("The price covers park fees, the vehicle, your driver-guide, tented camps and all meals. Flights to Kilimanjaro are not included.")] },
        Ev { title: "Kyoto, Nara and Mount Fuji", cal: 2, venue: None, image: "1493976040374-85c8e12f0c0e", day: 23, at: (9, 0), minutes: 60 * (24 * 9 + 8), all_day_days: 0, repeat: Some(("weekly", 4, 10)),
            mode: "in_person", registration: "tickets", capacity: 12, waitlist: true, approval: false, visibility: "public", status: "published", featured: true,
            tickets: &[("Shared room", 298000, 0, "Per person, sharing a twin room"), ("Single room", 349000, 0, "A room to yourself")],
            summary: "Temples, tea and quiet mountain towns, traveling by train with a local guide.", organizer: "Haruka Mori", attendees: &[(3, 2, "confirmed")],
            body: &[P("The price covers nine nights in small hotels and one traditional inn, all trains, breakfasts and four dinners.")] },
        Ev { title: "Marrakech and the Atlas Mountains", cal: 1, venue: None, image: "1597212618440-806262de4f6b", day: 5, at: (9, 0), minutes: 60 * (24 * 5 + 8), all_day_days: 0, repeat: Some(("weekly", 2, 10)),
            mode: "in_person", registration: "tickets", capacity: 12, waitlist: true, approval: false, visibility: "public", status: "published", featured: true,
            tickets: &[("Shared room", 89000, 0, "Per person, sharing a twin room"), ("Single room", 107000, 0, "A room to yourself")],
            summary: "Two days in the old city, then three walking between Berber villages.", organizer: "Youssef Amrani", attendees: &[(4, 2, "confirmed")],
            body: &[P("The price covers riads and village guesthouses, transport, mules for the bags, breakfasts and all meals in the mountains.")] },
        Ev { title: "Iceland, the complete ring road", cal: 0, venue: None, image: "1476610182048-b716b8518aae", day: 30, at: (9, 0), minutes: 60 * (24 * 7 + 8), all_day_days: 0, repeat: Some(("weekly", 3, 10)),
            mode: "in_person", registration: "tickets", capacity: 12, waitlist: true, approval: false, visibility: "public", status: "published", featured: true,
            tickets: &[("Shared room", 239000, 0, "Per person, sharing a twin room"), ("Single room", 289000, 0, "A room to yourself")],
            summary: "Waterfalls, glaciers and black beaches, once around the whole island.", organizer: "Sigrún Jónsdóttir", attendees: &[(4, 2, "confirmed"), (1, 1, "confirmed")],
            body: &[P("The price covers seven nights in country hotels, the minibus, breakfasts and a glacier walk with all equipment.")] },
        Ev { title: "Dolomites, hut to hut", cal: 0, venue: None, image: "1476514525535-07fb3b4ae5f1", day: 12, at: (9, 0), minutes: 60 * (24 * 6 + 8), all_day_days: 0, repeat: Some(("weekly", 2, 10)),
            mode: "in_person", registration: "tickets", capacity: 10, waitlist: true, approval: false, visibility: "public", status: "published", featured: true,
            tickets: &[("Shared room", 138000, 0, "Per person, in a room or dormitory")],
            summary: "Six days of high paths and mountain huts, with your bag carried for you.", organizer: "Marco Bellini", attendees: &[(3, 2, "confirmed")],
            body: &[P("The price covers huts and hotels, luggage transfers, breakfasts and dinners. You carry only a day pack.")] },
        Ev { title: "Everest Base Camp trek", cal: 2, venue: None, image: "1544735716-392fe2489ffa", day: 40, at: (9, 0), minutes: 60 * (24 * 13 + 8), all_day_days: 0, repeat: Some(("weekly", 4, 10)),
            mode: "in_person", registration: "tickets", capacity: 12, waitlist: true, approval: false, visibility: "public", status: "published", featured: false,
            tickets: &[("Shared room", 185000, 0, "Per person, sharing a twin room"), ("Single room", 214000, 0, "A room to yourself where the lodge has one")],
            summary: "Two weeks through Sherpa country at a pace that lets you enjoy it.", organizer: "Pemba Sherpa", attendees: &[(2, 2, "confirmed"), (3, 1, "confirmed")],
            body: &[P("The price covers lodges, permits, porters, the flight from Kathmandu to Lukla and all meals on the trek.")] },
        Ev { title: "Rajasthan and the Taj Mahal", cal: 2, venue: None, image: "1477587458883-47145ed94245", day: 19, at: (9, 0), minutes: 60 * (24 * 11 + 8), all_day_days: 0, repeat: Some(("weekly", 4, 10)),
            mode: "in_person", registration: "tickets", capacity: 12, waitlist: true, approval: false, visibility: "public", status: "published", featured: false,
            tickets: &[("Shared room", 169000, 0, "Per person, sharing a twin room"), ("Single room", 208000, 0, "A room to yourself")],
            summary: "Forts, markets and desert towns from Delhi to Udaipur.", organizer: "Arjun Rathore", attendees: &[(3, 2, "confirmed")],
            body: &[P("The price covers heritage hotels, trains, a private bus, breakfasts, five dinners and entrance fees.")] },
        Ev { title: "Venice and the Cinque Terre", cal: 0, venue: None, image: "1516483638261-f4dbaf036963", day: 26, at: (9, 0), minutes: 60 * (24 * 5 + 8), all_day_days: 0, repeat: Some(("weekly", 2, 10)),
            mode: "in_person", registration: "tickets", capacity: 12, waitlist: true, approval: false, visibility: "public", status: "published", featured: false,
            tickets: &[("Shared room", 129000, 0, "Per person, sharing a twin room"), ("Single room", 156000, 0, "A room to yourself")],
            summary: "Canals, cliff paths and long lunches by the sea.", organizer: "Marco Bellini", attendees: &[(2, 2, "confirmed"), (2, 1, "confirmed")],
            body: &[P("The price covers five nights in small hotels, trains, breakfasts, a cooking lesson and two dinners.")] },
    ],
    title: "Tour dates",
    intro: "Every departure for the next twelve months, with the price and the places left. Book online and your place is held straight away.",
};

async fn load_programme(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    site_tz: &str,
    prog: &Programme,
) -> vuuut_core::Result<usize> {
    let tz: chrono_tz::Tz = site_tz.trim().trim_matches('"').parse().unwrap_or(chrono_tz::UTC);
    let mut cal_ids = Vec::new();
    for (i, (name, tint, desc)) in prog.cals.iter().enumerate() {
        let slug = vuuut_core::directory::slugify(name);
        let id = match repo::calendar_by_slug(db, &slug).await {
            Some(c) => c.id,
            None => repo::save_calendar(db, None, name, &slug, desc, tint, true, i as i64).await?,
        };
        cal_ids.push(id);
    }
    let mut venue_ids = Vec::new();
    for (name, address, city, country, cap, notes) in prog.venues {
        let slug = vuuut_core::directory::slugify(name);
        let id = match repo::venue_by_slug(db, &slug).await {
            Some(v) => v.id,
            None => {
                repo::save_venue(
                    db,
                    None,
                    &repo::VenueInput {
                        name: name.to_string(),
                        slug,
                        address: address.to_string(),
                        city: city.to_string(),
                        country: country.to_string(),
                        capacity: *cap,
                        notes: notes.to_string(),
                        latitude: venue_coords(name).0.to_string(),
                        longitude: venue_coords(name).1.to_string(),
                        ..Default::default()
                    },
                )
                .await?
            }
        };
        venue_ids.push(id);
    }
    let today = Utc::now().with_timezone(&tz).date_naive();
    let mut made = 0;
    let mut seq = 0usize;
    for ev in prog.events {
        let slug = vuuut_core::directory::slugify(ev.title);
        if repo::event_by_slug(db, &slug).await.is_some() {
            continue;
        }
        // An event named for its weekday ("Saturday Run Club", "Thursday
        // Research Seminar") starts on the next such day.
        let mut day = today + Duration::days(ev.day);
        let named = [
            ("Monday", chrono::Weekday::Mon),
            ("Tuesday", chrono::Weekday::Tue),
            ("Wednesday", chrono::Weekday::Wed),
            ("Thursday", chrono::Weekday::Thu),
            ("Friday", chrono::Weekday::Fri),
            ("Saturday", chrono::Weekday::Sat),
            ("Sunday", chrono::Weekday::Sun),
        ];
        if let Some((_, wd)) = named.iter().find(|(n, _)| ev.title.starts_with(n)) {
            while day.weekday() != *wd {
                day += Duration::days(1);
            }
        }
        let start_local = day.and_hms_opt(ev.at.0, ev.at.1, 0).unwrap_or_default();
        let (starts_at, ends_at) = if ev.all_day_days > 0 {
            (
                rules::local_to_utc(tz, day.and_hms_opt(0, 0, 0).unwrap_or_default()),
                rules::local_to_utc(
                    tz,
                    (day + Duration::days(ev.all_day_days)).and_hms_opt(0, 0, 0).unwrap_or_default(),
                ),
            )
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
            recurrence: ev.repeat.and_then(|(f, i, c)| {
                rules::Recurrence { freq: f.into(), interval: i, days: vec![], until: None, count: c }.normalized()
            }),
            exdates: Vec::new(),
            mode: ev.mode.into(),
            location: String::new(),
            online_url: if ev.mode == "in_person" {
                String::new()
            } else {
                "https://meet.example.com/vuuut-sample".into()
            },
            registration: ev.registration.into(),
            external_url: String::new(),
            capacity: ev.capacity,
            waitlist: ev.waitlist,
            approval: ev.approval,
            max_per_order: 4,
            reg_opens_at: None,
            reg_closes_at: None,
            questions: if ev.registration == "tickets" {
                vec![rules::Question {
                    label: "Any dietary needs or access requirements?".into(),
                    kind: "long".into(),
                    required: false,
                }]
            } else {
                Vec::new()
            },
            organizer_name: ev.organizer.into(),
            organizer_email: String::new(),
            status: ev.status.into(),
            visibility: ev.visibility.into(),
            featured: ev.featured,
            seo_title: String::new(),
            seo_description: ev.summary.into(),
            tickets: ev
                .tickets
                .iter()
                .map(|(name, price, qty, desc)| rules::TicketRow {
                    name: name.to_string(),
                    description: desc.to_string(),
                    price_cents: *price,
                    quantity: *qty,
                    sales_end: if name.starts_with("Early") { Some(starts_at - Duration::days(14)) } else { None },
                    ..Default::default()
                })
                .collect(),
        };
        let id = repo::save_event(db, None, &input).await?;
        made += 1;
        if ev.status == "cancelled" {
            repo::set_event_status(db, &id, "cancelled", "The band can no longer perform on this date.").await?;
        }
        // Attendees, on the first session that has not ended (or the only one).
        let Some(e) = repo::find_event(db, &id).await else { continue };
        let session = e
            .next_session(tz, Utc::now())
            .or_else(|| e.session_at(tz, e.start()))
            .map(|o| o.start)
            .unwrap_or(starts_at);
        let tickets = repo::tickets(db, &id).await;
        for (count, places, status) in ev.attendees {
            for _ in 0..*count {
                seq += 1;
                let first = FIRST[(seq * 7) % FIRST.len()];
                let last = LAST[(seq * 11) % LAST.len()];
                let name = format!("{first} {last}");
                let email = format!("{}.{}{}@example.com", first.to_lowercase(), last.to_lowercase(), seq);
                let line = match tickets.get(seq % 4 / 3).or_else(|| tickets.first()) {
                    Some(t) => repo::Line {
                        ticket_id: t.id.clone(),
                        name: t.name.clone(),
                        quantity: *places,
                        price_cents: t.price_cents,
                    },
                    None => repo::Line { quantity: *places, ..Default::default() },
                };
                let paid = line.price_cents > 0 && *status == "confirmed";
                let r = repo::insert_registration(
                    db,
                    &repo::NewRegistration {
                        event_id: &id,
                        occurrence: session,
                        lines: std::slice::from_ref(&line),
                        name: &name,
                        email: &email,
                        phone: "",
                        answers: &[],
                        status,
                        payment_status: if paid {
                            "paid"
                        } else if line.price_cents > 0 {
                            "unpaid"
                        } else {
                            "none"
                        },
                        member_id: None,
                        source: "site",
                    },
                )
                .await?;
                // The past event: most people came.
                if session < Utc::now() && !seq.is_multiple_of(5) {
                    repo::check_in(db, &r.id, r.quantity).await?;
                }
            }
        }
    }
    settings
        .set_many(
            db,
            &[
                (rules::SETTING_ENABLED, serde_json::json!(true)),
                (rules::SETTING_TITLE, serde_json::json!(prog.title)),
                (rules::SETTING_INTRO, serde_json::json!(prog.intro)),
            ],
        )
        .await?;
    Ok(made)
}
