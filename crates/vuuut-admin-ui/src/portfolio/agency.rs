//! The digital agency behind the Brightside theme's demo: Brightside, a
//! studio of designers, strategists and engineers in London. Its case
//! studies, services, team, clients and client reviews all live in the
//! portfolio, so the theme's homepage, work pages and team are the
//! portfolio's own. Also the theme-demo tool key `agency-studio`.
//!
//! Conventions the theme reads: a project's first category is its
//! discipline (the card's subtitle), the one featured project fills the
//! homepage's tablet showcase, and services keep this order, because the
//! theme colours their icon tiles by position.

use super::*;

const IMG: &str = "https://images.unsplash.com/photo-";

fn img(id: &str) -> String {
    format!("{IMG}{id}?w=2000&q=80&auto=format&fit=crop")
}

fn face(id: &str) -> String {
    format!("{IMG}{id}?w=600&h=750&q=80&auto=format&fit=crop&crop=faces")
}

/// Disciplines: `(name, tint, description)`.
const CATS: &[(&str, &str, &str)] = &[
    ("Web design", "blue", "Websites and storefronts that load fast, read well and are easy for your team to run."),
    ("App design", "purple", "Mobile and web apps designed around the thumb, the task and the moment."),
    ("Branding", "amber", "Names, identities and type that people recognise in one glance."),
    ("UX design", "green", "Research, flows and prototypes that make complicated things feel obvious."),
    ("Video", "pink", "Launch films, explainers and social cuts from one small crew."),
    ("Digital marketing", "blue", "Search, social and email campaigns measured against one agreed goal."),
];

/// Services, in the order the homepage shows them: `(name, icon, summary,
/// price from in cents, note, deliverables)`.
const SERVICES: &[(&str, &str, &str, i64, &str, &str)] = &[
    ("Web & mobile", "code", "Fast, friendly websites and apps that work on every screen, and that your team can update in minutes.", 1_800_000, "for a typical marketing site",
        "A kickoff workshop and a one-line brief we all sign\nDesign and build, shown to you every week\nA content editor your team can use on day one\nUnder one second to first view on a mid-range phone\nThree months of fixes and tweaks after launch"),
    ("UX design", "brush", "Research, flows and prototypes that make complicated products feel obvious the first time.", 950_000, "for a research sprint",
        "Interviews with your real customers\nA map of the journey, with the worst moments marked\nClickable prototypes tested with users\nA prioritised list of what to fix first"),
    ("Video production", "video", "Launch films, explainers and social clips, planned, shot and edited by one small crew.", 1_200_000, "for a launch film",
        "Concept, script and storyboard\nOne or two shoot days with a small crew\nA hero film plus cut-downs for every screen\nCaptions and music licensed for a year"),
    ("Digital marketing", "megaphone", "Search, social and email campaigns that bring the right people to your door and keep them coming back.", 400_000, "per month",
        "One goal and one dashboard we agree at the start\nSearch, social and email run as one plan\nA fortnightly report written in plain words\nMonthly experiments to improve what works"),
];

/// `(name, industry)`; seven, because the theme draws seven partner marks.
const CLIENTS: &[(&str, &str)] = &[
    ("Halcyon", "Healthcare"),
    ("Parcel & Co", "E-commerce"),
    ("Kestrel", "Finance"),
    ("Northwind", "Logistics"),
    ("Mosaic", "Technology"),
    ("Fieldnote", "Software"),
    ("Heartwood", "Retail"),
];

/// The team: `(name, role, photo, bio, links)`.
const TEAM: &[(&str, &str, &str, &str, &[&str])] = &[
    ("Inès Moreau", "Founder & creative director", "1494790108377-be9c29b29330", "Inès started Brightside in 2015 after ten years at larger agencies in Paris and London. She runs the first workshop on every project and has opinions about kerning she is happy to share.", &["https://www.linkedin.com/", "https://dribbble.com/"]),
    ("Kofi Mensah", "Strategy lead", "1507003211169-0a1dd7228f2d", "Kofi turns long meetings into one clear sentence. He leads research, writes most of our briefs and keeps every project pointed at the goal we agreed.", &["https://www.linkedin.com/"]),
    ("Lena Vogel", "Design lead", "1438761681033-6461ffad8d80", "Lena draws design systems, then breaks them on purpose to see what holds. She looks after identity, product design and every pixel in between.", &["https://www.linkedin.com/", "https://www.behance.net/"]),
    ("Sam Okoro", "Engineering lead", "1500648767791-00dcc994a43e", "Sam makes the beautiful thing load in under a second. He leads our developers and owns the performance budget every site we ship has to meet.", &["https://github.com/", "https://www.linkedin.com/"]),
];

struct Case {
    title: &'static str,
    subtitle: &'static str,
    summary: &'static str,
    client: usize,
    year: i64,
    duration: &'static str,
    role: &'static str,
    tools: &'static str,
    cats: &'static [usize],
    services: &'static [usize],
    /// The cover first, then the gallery.
    images: &'static [&'static str],
    body: &'static [&'static str],
    metrics: &'static [(&'static str, &'static str)],
    /// Indexes into [`TEAM`].
    team: &'static [usize],
    live: &'static str,
    featured: bool,
    accent: &'static str,
}

const CASES: &[Case] = &[
    Case { title: "A louder, kinder identity for Halcyon Health", subtitle: "A clinic network that now owns a colour, a voice and a shape", summary: "Halcyon ran twelve family clinics that looked like every other clinic. Patients now spot them from across the street, and book online twice as often.", client: 0, year: 2026, duration: "5 months", role: "Brand identity, website, signage", tools: "Interface design, vector drawing, visual site building, motion", cats: &[0, 2], services: &[0, 1],
        images: &["1542744094-3a31f272c490", "1561070791-2526d30994b5", "1558655146-9f40138edfeb", "1559028012-481c04fa702d", "1586717791821-3f44a563fa4c"],
        body: &["Halcyon came to us with a forty-page brand deck and one problem: nobody remembered their name. Their clinics were warm and well run, but on the street and online they looked exactly like the chain next door.", "We spent the first week in waiting rooms, then put three directions on the clinics' real signage and asked patients which door they would walk through. The winner was the loudest: a single coral, a rounded wordmark and a voice that talks to patients like a good GP does.", "The new website puts booking first. Every page answers one question a nervous patient actually has, in plain words, and the whole site loads in under a second on a mid-range phone."],
        metrics: &[("104%", "more online bookings in the first quarter"), ("0.8s", "to first view on mobile"), ("12", "clinics rebranded in one weekend")], team: &[0, 2, 3], live: "https://example.com/", featured: true, accent: "#e0457b" },
    Case { title: "Parcel & Co: a storefront that ships itself", subtitle: "E-commerce and a design system for a delivery start-up", summary: "A new storefront and component library built so Parcel & Co can launch a product a week without waiting for a designer.", client: 1, year: 2026, duration: "4 months", role: "E-commerce, design system", tools: "Interface design, online store, component library", cats: &[0], services: &[0],
        images: &["1541462608143-67571c6738dd", "1551650975-87deedd944c3", "1512941937669-90a1b58e7e9c", "1498050108023-c5249f4df085"],
        body: &["Parcel & Co sells refillable household goods by subscription. Their old shop was a theme bent out of shape: every new product meant a week of design and a nervous deploy.", "We built a storefront from forty named components and a page builder their team can use on their own. A new product page now takes an afternoon, and it always looks like Parcel & Co.", "Checkout went from five steps to two, with delivery dates shown before payment rather than after."],
        metrics: &[("31%", "higher checkout conversion"), ("1 day", "to launch a new product page"), ("40", "components in the library")], team: &[2, 3], live: "https://example.com/", featured: false, accent: "#4f3cdc" },
    Case { title: "Kestrel’s banking app, redrawn for one hand", subtitle: "Every flow of a mobile bank rebuilt around the thumb", summary: "We rebuilt Kestrel's app so the things people do daily sit within reach of one thumb. Support tickets fell by a third.", client: 2, year: 2025, duration: "7 months", role: "UX research, app design", tools: "Interface design, usability testing, prototyping", cats: &[1, 3], services: &[1],
        images: &["1586717791821-3f44a563fa4c", "1581291518857-4e27b48ff24e", "1531403009284-440f080d1e12", "1545235617-9465d2a55698"],
        body: &["Kestrel's members mostly use their app standing up: on a bus, in a queue, holding a coffee. Yet the buttons they needed most sat at the very top of the screen.", "We watched forty people use the old app one-handed, then moved every daily task into the bottom third. Payments, balances and card controls are now one tap from the home screen.", "We tested each flow with members every fortnight until nobody needed a second hand."],
        metrics: &[("34%", "fewer support tickets"), ("4.8", "App Store rating, up from 3.9"), ("1 tap", "to freeze a lost card")], team: &[1, 3], live: "", featured: false, accent: "#1fb45a" },
    Case { title: "Northwind: a typeface for a freight company", subtitle: "A wordmark and display face cut for trucks, boxes and small screens", summary: "A custom wordmark and a display typeface that reads at sixty miles an hour and at sixteen pixels.", client: 3, year: 2025, duration: "3 months", role: "Brand identity, custom type", tools: "Type design, vector drawing", cats: &[2], services: &[],
        images: &["1558655146-9f40138edfeb", "1572044162444-ad60f128bdea", "1561070791-2526d30994b5"],
        body: &["Northwind's trucks are their biggest advert, but their old logo turned to mush at a distance. We drew a wordmark and a full display face, Northwind Haul, tested on the back of a real trailer.", "Wide letters, open counters and short ascenders keep it readable at speed, in rain and on a phone's tracking screen."],
        metrics: &[("320", "glyphs drawn"), ("60 mph", "the speed we tested legibility at")], team: &[0, 2], live: "", featured: false, accent: "#f2642a" },
    Case { title: "Mosaic’s launch film in 40 cuts", subtitle: "One idea, sized for every screen from billboards to phone stories", summary: "A launch campaign for a design tool: one hero film, then forty edits for every place people would meet it.", client: 4, year: 2025, duration: "8 weeks", role: "Concept, film, campaign", tools: "Video editing, motion, colour grading", cats: &[4, 5], services: &[2, 3],
        images: &["1618005182384-a83a8bd57fbe", "1492724441997-5dc865305da7", "1620641788421-7a1c342ea42e"],
        body: &["Mosaic needed one launch moment that would work everywhere at once. We wrote a single idea, every team is a mosaic, and shot it in two days with a crew of six.", "From the ninety-second hero film we cut forty versions: six-second bumpers, square social posts, vertical stories and a billboard loop with no sound at all."],
        metrics: &[("4.2M", "views in launch week"), ("40", "edits from two shoot days")], team: &[0, 1], live: "", featured: false, accent: "#7a66ff" },
    Case { title: "Fieldnote: research that changed the roadmap", subtitle: "Forty interviews and a roadmap the whole company agreed in a day", summary: "Forty interviews, one wall of sticky notes and a product roadmap every team signed up to in a single workshop.", client: 5, year: 2024, duration: "6 weeks", role: "User research, strategy", tools: "Research synthesis, workshop boards, shared notes", cats: &[3], services: &[1],
        images: &["1531403009284-440f080d1e12", "1553877522-43269d4ea984", "1542744173-8e7e53415bb0"],
        body: &["Fieldnote's teams each had their own idea of what customers wanted, and their roadmap was a compromise nobody liked.", "We interviewed forty customers in two weeks, grouped what we heard into seven jobs, and ran a one-day workshop where every team ranked them together. The roadmap that came out of the room has not changed since."],
        metrics: &[("40", "customer interviews"), ("1 day", "to an agreed roadmap")], team: &[1], live: "", featured: false, accent: "#0ea5a4" },
];

/// Also the theme-demo tool key `agency-studio`. Leaves a portfolio that
/// already has projects alone.
pub async fn seed_agency_studio(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    let (existing, _) = repo::projects(db, &repo::ProjectQuery { limit: 1, ..Default::default() }).await;
    if !existing.is_empty() {
        return Ok(0);
    }
    let mut cats = Vec::new();
    for (i, (n, t, d)) in CATS.iter().enumerate() {
        cats.push(repo::save_category(db, None, n, &vuuut_core::directory::slugify(n), d, t, i as i64).await?);
    }
    let mut services = Vec::new();
    for (i, (n, icon, sum, price, note, del)) in SERVICES.iter().enumerate() {
        let cover = CASES.iter().find(|c| c.services.contains(&i)).map(|c| c.images[0]).unwrap_or(CASES[0].images[0]);
        services.push(repo::save_service(db, None, &rules::ServiceInput {
            name: n.to_string(), slug: String::new(), summary: sum.to_string(),
            description: format!("{sum}\n\nEvery project starts with a free call and a one-line brief we all sign. You see real work in the first week and every week after, so there are no surprises on launch day.\n\nWe quote a fixed price for a fixed scope, and tell you early if anything changes."),
            image: img(cover), icon: icon.to_string(), price_from: *price, price_note: note.to_string(),
            deliverables: del.lines().map(str::to_string).collect(), status: "active".into(), featured: true, sort_order: i as i64,
        }).await?);
    }
    let mut clients = Vec::new();
    for (i, (n, ind)) in CLIENTS.iter().enumerate() {
        clients.push(
            repo::save_client(
                db,
                None,
                &rules::ClientInput {
                    name: n.to_string(),
                    industry: ind.to_string(),
                    featured: true,
                    sort_order: i as i64,
                    ..Default::default()
                },
            )
            .await?,
        );
    }
    for (i, (n, role, photo, bio, links)) in TEAM.iter().enumerate() {
        repo::save_member(
            db,
            None,
            &rules::MemberInput {
                name: n.to_string(),
                role: role.to_string(),
                bio: bio.to_string(),
                photo: face(photo),
                links: links.iter().map(|l| l.to_string()).collect(),
                status: "active".into(),
                sort_order: i as i64,
                ..Default::default()
            },
        )
        .await?;
    }
    let mut ids = Vec::new();
    for (i, c) in CASES.iter().enumerate() {
        let images: Vec<String> = c.images.iter().map(|id| img(id)).collect();
        let input = rules::ProjectInput {
            title: c.title.into(),
            subtitle: c.subtitle.into(),
            summary: c.summary.into(),
            body: c.body.join("\n\n"),
            body_html: c.body.iter().map(|b| format!("<p>{}</p>", esc(b))).collect(),
            cover: images.first().cloned().unwrap_or_default(),
            gallery: images.iter().skip(1).cloned().collect(),
            client_id: clients.get(c.client).cloned(),
            client_name: CLIENTS.get(c.client).map(|x| x.0.to_string()).unwrap_or_default(),
            year: c.year,
            duration: c.duration.into(),
            role: c.role.into(),
            industry: CLIENTS.get(c.client).map(|x| x.1.to_string()).unwrap_or_default(),
            location: "London".into(),
            tools: rules::list(c.tools, 30, 40),
            metrics: c
                .metrics
                .iter()
                .map(|(v, l)| rules::Metric { value: v.to_string(), label: l.to_string() })
                .collect(),
            credits: c
                .team
                .iter()
                .filter_map(|t| TEAM.get(*t))
                .map(|(n, r, ..)| rules::Credit { name: n.to_string(), role: r.to_string(), url: String::new() })
                .collect(),
            category_ids: c.cats.iter().filter_map(|x| cats.get(*x).cloned()).collect(),
            service_ids: c.services.iter().filter_map(|x| services.get(*x).cloned()).collect(),
            live_url: c.live.into(),
            accent: c.accent.into(),
            layout: "case_study".into(),
            featured: c.featured,
            status: "published".into(),
            sort_order: i as i64,
            ..Default::default()
        };
        let id = repo::save_project(db, None, &input).await?;
        let _ = sqlx::query("UPDATE portfolio_projects SET views = ? WHERE id = ?")
            .bind(((CASES.len() - i) * 151 + 60) as i64)
            .bind(&id)
            .execute(db)
            .await;
        ids.push(id);
    }
    for (i, (q, a, r, co, photo, proj)) in [
        ("They found the one idea in our forty-page deck and made the whole brand out of it. Patients tell us they chose us because of the sign.", "Priya Nair", "CMO", "Halcyon", "1534528741775-53994a69daeb", 0usize),
        ("Weekly proofs changed everything. We saw real work on day five and never once wondered what they were doing.", "Tom Becker", "Founder", "Parcel & Co", "1472099645785-5658abf4ff4e", 1),
        ("The new app is twice as fast to use, and for the first time our support team has quiet afternoons.", "Elena Sousa", "Head of Digital", "Kestrel", "1544005313-94ddf0286df2", 2),
    ].iter().enumerate() {
        let tid = repo::save_testimonial(db, None, &rules::TestimonialInput {
            quote: q.to_string(), author: a.to_string(), role: r.to_string(), company: co.to_string(),
            photo: format!("{IMG}{photo}?w=200&h=200&fit=crop&crop=faces"), rating: 5, project_id: ids.get(*proj).cloned(), featured: true, sort_order: i as i64,
        }).await?;
        if let Some(pid) = ids.get(*proj) {
            let _ = sqlx::query("UPDATE portfolio_projects SET testimonial_id = ? WHERE id = ?").bind(&tid).bind(pid).execute(db).await;
        }
    }
    for (kind, title, org, from) in [
        ("award", "Site of the Day, Halcyon Health", "Awwwards", "2026"),
        ("award", "Gold, Digital Design", "Design Week Awards", "2025"),
        ("award", "Shortlist, Type Design", "Type Directors Club", "2025"),
        ("press", "“Ten agencies to watch”", "Creative Review", "2024"),
        ("talk", "Show the work in week one", "UX London", "2026-06"),
    ] {
        repo::save_entry(
            db,
            None,
            &rules::EntryInput {
                kind: kind.into(),
                title: title.into(),
                organisation: org.into(),
                start: from.into(),
                ..Default::default()
            },
        )
        .await?;
    }
    for (n, e, co, budget, msg, svc, status) in [
        (
            "Maya Collins",
            "maya.collins@example.com",
            "Greenline Energy",
            "$15k – $50k",
            "We're relaunching our website in spring and want it to feel less like a utility. Could we talk next week?",
            0usize,
            "new",
        ),
        (
            "Daniel Ortiz",
            "daniel.ortiz@example.com",
            "Copperleaf",
            "$50k+",
            "Looking for help researching why trial users don't convert. We'd like to start in February.",
            1,
            "replied",
        ),
    ] {
        let id = repo::insert_enquiry(
            db,
            &rules::EnquiryInput {
                name: n.into(),
                email: e.into(),
                company: co.into(),
                budget: budget.into(),
                message: msg.into(),
                services: vec![SERVICES[svc].0.to_string()],
                ..Default::default()
            },
        )
        .await?;
        repo::update_enquiry(db, &id, status, "").await?;
    }
    settings.set_many(db, &[
        (rules::SETTING_ENABLED, serde_json::json!(true)),
        (rules::SETTING_MODE, serde_json::json!("studio")),
        (rules::SETTING_TITLE, serde_json::json!("Our work")),
        (rules::SETTING_NAME, serde_json::json!("Brightside")),
        (rules::SETTING_HEADLINE, serde_json::json!("We help brands grow online")),
        (rules::SETTING_INTRO, serde_json::json!("Twenty-four designers, developers and marketers under one roof. We plan, build and grow websites, apps and brands for companies of every size.")),
        (rules::SETTING_ABOUT, serde_json::json!("We are an independent studio of designers, strategists, writers and engineers. We sit in one room, work in short runs and show our clients real work every week.\n\nWe believe one clear idea beats ten clever ones, that the work gets better the earlier you show it, and that accessible and fast are part of beautiful.\n\nWe work with start-ups finding their voice, and with established companies that have outgrown theirs: health, finance, logistics, culture and everything in between.")),
        (rules::SETTING_PORTRAIT, serde_json::json!(img("1557804506-669a67965ba0"))),
        (rules::SETTING_LOCATION, serde_json::json!("London, UK")),
        (rules::SETTING_FOUNDED, serde_json::json!("2015")),
        (rules::SETTING_EMAIL, serde_json::json!("hello@example.com")),
        (rules::SETTING_PHONE, serde_json::json!("+44 20 7946 0321")),
        (rules::SETTING_AVAILABILITY, serde_json::json!("available")),
        (rules::SETTING_AVAILABILITY_NOTE, serde_json::json!("Booking new projects from March")),
        (rules::SETTING_SOCIALS, serde_json::json!(rules::socials_json(&[("instagram".to_string(), "https://instagram.com/".to_string()), ("linkedin".to_string(), "https://linkedin.com/".to_string()), ("dribbble".to_string(), "https://dribbble.com/".to_string())]))),
        (rules::SETTING_ENQUIRIES, serde_json::json!(true)),
        (rules::SETTING_BUDGETS, serde_json::json!("Under $15k\n$15k – $50k\n$50k+\nNot sure yet")),
    ]).await?;
    Ok(CASES.len())
}
