//! The interior design studio behind the Limewash theme's demo: a portfolio
//! (projects with before/after photos, rooms as categories, design services
//! with starting fees, a team, press and testimonials), the consultations
//! clients can book, a "Project brief" form that qualifies a lead, and an
//! exit-intent popup offering a style guide. Every lead these collect
//! reaches Tools → CRM through its sync — nothing here writes to the CRM.
//!
//! Before/after convention used by the theme: a project in the
//! "Before & after" category shows its cover as the after and the LAST
//! gallery photo as the before. Materials go in the project's Tools field.

use super::*;

const IMG: &str = "https://images.unsplash.com/photo-";

fn img(id: &str) -> String {
    format!("{IMG}{id}?w=1800&q=80")
}

struct Room {
    title: &'static str,
    subtitle: &'static str,
    summary: &'static str,
    year: i64,
    duration: &'static str,
    location: &'static str,
    materials: &'static str,
    cats: &'static [usize],
    services: &'static [usize],
    /// Cover (the after) first; for a transformation the before is last.
    images: &'static [&'static str],
    body: &'static [&'static str],
    metrics: &'static [(&'static str, &'static str)],
    featured: bool,
    accent: &'static str,
}

const CATS: &[(&str, &str, &str)] = &[
    ("Living rooms", "amber", "Rooms for gathering, reading and doing nothing at all."),
    ("Kitchens", "green", "Kitchens planned around how you really cook and eat."),
    ("Bedrooms", "pink", "Quiet, layered rooms that make mornings easier."),
    ("Bathrooms", "teal", "Spa-calm bathrooms in natural stone and warm light."),
    ("Whole home", "blue", "Complete renovations and furnishing, from plans to the last cushion."),
    ("Hospitality", "purple", "Boutique hotels, restaurants and short-stay homes."),
    ("Before & after", "slate", "Transformations — drag the slider on each project to compare."),
];

const SERVICES: &[(&str, &str, &str, i64, &str, &str)] = &[
    ("Full-service design", "home", "We design, source, manage the trades and install — you get the keys to a finished home.", 1_500_000, "per room, from", "Concept and mood boards\nSpace plans and 3D views\nMaterials, lighting and furniture\nTrade management on site\nInstallation and styling day"),
    ("Room design", "layers", "A complete design for one room, ready for you or your builder to deliver.", 450_000, "per room", "Two design concepts\nFloor plan and elevations\nShopping list with links\nOne revision round"),
    ("Renovation planning", "pen", "Layouts, finishes and drawings for a kitchen, bathroom or whole-home renovation.", 650_000, "per space, from", "Measured survey\nLayout options\nFinish schedule\nDrawings for your contractor"),
    ("Virtual design", "video", "Design by video and email for clients anywhere — the same eye, a lighter fee.", 120_000, "per room", "Style questionnaire\nVideo consultation\nDigital mood board\nShoppable product list"),
];

const ROOMS: &[Room] = &[
    Room { title: "The Laurel Street living room", subtitle: "A bare rental shell turned into a warm, layered family room", summary: "Limewashed walls, a deep linen sofa and lighting in three layers for a young family who rarely sat in their own living room.", year: 2026, duration: "10 weeks", location: "Austin, TX", materials: "Limewash, Linen, White oak, Rattan, Wool bouclé", cats: &[0, 6], services: &[0], images: &["1615529182904-14819c35db37", "1631679706909-1844bbd07221", "1513694203232-719a280e022f"], featured: true, accent: "#b4643f",
        body: &["The family had lived here for two years and still used the room as a corridor. It faced north, echoed, and had nothing at the height of a seated person.", "We limewashed the walls in a warm clay so the light moves across them through the day, centred the room on a deep linen sofa and a low oak table, and added three layers of light so evenings feel like evenings.", "It is now the room everyone ends up in — including the dog."],
        metrics: &[("10", "weeks from brief to install"), ("3", "layers of light"), ("$38k", "total, furniture included")] },
    Room { title: "Bouldin kitchen", subtitle: "A dated builder's kitchen opened into one bright room", summary: "Walls out, an island in, honed stone and oak — a kitchen planned for two keen cooks and a lot of guests.", year: 2025, duration: "14 weeks", location: "Austin, TX", materials: "Honed quartzite, White oak, Unlacquered brass, Zellige tile", cats: &[1, 4, 6], services: &[0, 2], images: &["1600607687939-ce8a6c25118c", "1556912173-3bb406ef7e77", "1484154218962-a197022b5858"], featured: true, accent: "#5e5f44",
        body: &["The original kitchen was closed off, short on storage and lit by one ceiling fixture. Our clients cook every night and host every weekend.", "We removed one wall, ran a four-metre island along the new opening and kept the sink under the window. Honed quartzite takes the knocks; oak and brass will age well."],
        metrics: &[("+40%", "storage"), ("4 m", "island seating six"), ("14", "weeks, start to finish")] },
    Room { title: "Hyde Park primary suite", subtitle: "An empty extension finished as a calm retreat", summary: "A new primary bedroom in an extension — soft plaster, upholstered walls behind the bed and blackout that disappears by day.", year: 2025, duration: "8 weeks", location: "Austin, TX", materials: "Clay plaster, Mohair, Walnut, Linen drapery", cats: &[2, 6], services: &[1], images: &["1615874959474-d609969a20ed", "1616594039964-ae9021a400a0", "1581858726788-75bc0f6a952d"], featured: true, accent: "#9c6b6b",
        body: &["The builder handed over a white box. Our clients wanted the opposite of their busy working days.", "Clay plaster softens the light; an upholstered wall behind the bed absorbs sound; motorised drapery hides in a ceiling pocket so the room looks bare when the blinds are open."],
        metrics: &[("8", "weeks"), ("−6 dB", "measured echo")] },
    Room { title: "Travis Heights bathroom", subtitle: "A cramped 1980s bathroom made into a small spa", summary: "A walk-in shower, a freestanding tub under the window and travertine throughout, in exactly the same footprint.", year: 2025, duration: "7 weeks", location: "Austin, TX", materials: "Travertine, Microcement, Teak, Brushed nickel", cats: &[3, 6], services: &[2], images: &["1620626011761-996317b8d101", "1615873968403-89e068629265", "1552321554-5fefe8c9ef14"], featured: false, accent: "#7a8c84",
        body: &["Same footprint, nothing wasted: the tub moved under the window, the shower lost its screen, and storage went into the wall."],
        metrics: &[("0", "square feet added"), ("7", "weeks")] },
    Room { title: "The Moss residence", subtitle: "A whole home furnished for a family moving from London", summary: "Six rooms designed, sourced and installed while the family was still overseas — they arrived to a finished home.", year: 2024, duration: "5 months", location: "Westlake, TX", materials: "Limewash, Oak, Leather, Wool, Aged brass", cats: &[0, 4], services: &[0], images: &["1600210492486-724fe5c67fb0", "1617806118233-18e1de247200", "1493809842364-78817add7ffb", "1586023492125-27b2c045efd7"], featured: false, accent: "#6b5a44",
        body: &["We met the family on video, walked the house with a camera and handled everything from paint to plates. They flew in on a Tuesday and had friends to dinner on the Friday."],
        metrics: &[("6", "rooms"), ("0", "trips the clients had to make")] },
    Room { title: "Hotel Saint Cecil suites", subtitle: "Twelve suites for a boutique hotel on South Congress", summary: "Moody, tactile suites with custom headboards and a palette taken from the street's old neon signs.", year: 2024, duration: "9 months", location: "Austin, TX", materials: "Velvet, Smoked oak, Terrazzo, Bronze", cats: &[5], services: &[0], images: &["1590490360182-c33d57733427", "1566665797739-1674de7a421a"], featured: false, accent: "#4b3a5a",
        body: &["Twelve suites, twelve variations on one idea: a room that feels like the best night out on the street below."],
        metrics: &[("12", "suites"), ("4.9★", "guest rating since reopening")] },
];

/// Also the theme-demo tool key `interior-studio`. Does nothing to the
/// portfolio when it already has projects; the form and popup are made once
/// each (by name).
pub async fn seed_interior_studio(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    let (existing, _) = repo::projects(db, &repo::ProjectQuery { limit: 1, ..Default::default() }).await;
    let mut made = 0;
    if existing.is_empty() {
        made = seed_portfolio(db, settings).await?;
    }
    seed_brief_form(db).await?;
    seed_popup(db).await?;
    made += crate::booking::seed_interior_consultations(db, settings).await?;
    Ok(made)
}

async fn seed_portfolio(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    let mut cats = Vec::new();
    for (i, (n, t, d)) in CATS.iter().enumerate() {
        cats.push(repo::save_category(db, None, n, &vuuut_core::directory::slugify(n), d, t, i as i64).await?);
    }
    let mut services = Vec::new();
    for (i, (n, icon, sum, price, note, del)) in SERVICES.iter().enumerate() {
        services.push(repo::save_service(db, None, &rules::ServiceInput {
            name: n.to_string(), slug: String::new(), summary: sum.to_string(),
            description: format!("{sum}\n\nEvery project starts with a free discovery call, then a written proposal with a fixed design fee — no percentage of what you spend."),
            image: String::new(), icon: icon.to_string(), price_from: *price, price_note: note.to_string(), deliverables: del.lines().map(str::to_string).collect(),
            status: "active".into(), featured: true, sort_order: i as i64,
        }).await?);
    }
    let mut ids = Vec::new();
    for (i, p) in ROOMS.iter().enumerate() {
        let images: Vec<String> = p.images.iter().map(|id| img(id)).collect();
        let input = rules::ProjectInput {
            title: p.title.into(),
            subtitle: p.subtitle.into(),
            summary: p.summary.into(),
            body: p.body.join("\n\n"),
            body_html: p.body.iter().map(|b| format!("<p>{}</p>", esc(b))).collect(),
            cover: images.first().cloned().unwrap_or_default(),
            gallery: images.iter().skip(1).cloned().collect(),
            client_name: String::new(),
            year: p.year,
            duration: p.duration.into(),
            role: "Interior design".into(),
            industry: p.location.into(),
            location: p.location.into(),
            tools: rules::list(p.materials, 30, 40),
            metrics: p
                .metrics
                .iter()
                .map(|(v, l)| rules::Metric { value: v.to_string(), label: l.to_string() })
                .collect(),
            credits: vec![
                rules::Credit { name: "Clara Vale".into(), role: "Lead designer".into(), url: String::new() },
                rules::Credit {
                    name: "Jonah Reyes Photography".into(),
                    role: "Photography".into(),
                    url: String::new(),
                },
            ],
            category_ids: p.cats.iter().filter_map(|c| cats.get(*c).cloned()).collect(),
            service_ids: p.services.iter().filter_map(|c| services.get(*c).cloned()).collect(),
            accent: p.accent.into(),
            layout: "case_study".into(),
            featured: p.featured,
            status: "published".into(),
            sort_order: i as i64,
            ..Default::default()
        };
        let id = repo::save_project(db, None, &input).await?;
        let _ = sqlx::query("UPDATE portfolio_projects SET views = ? WHERE id = ?")
            .bind(((ROOMS.len() - i) * 211 + 60) as i64)
            .bind(&id)
            .execute(db)
            .await;
        ids.push(id);
    }
    for (i, (q, a, r, proj, photo)) in [
        ("Clara listened for an hour before she drew a thing. The room feels like us — just the version of us that puts things away.", "Maya & Tom Laurel", "Laurel Street", 0usize, "1438761681033-6461ffad8d80"),
        ("We were nervous about knocking down a wall. Atelier Vale planned every detail and the builders said it was the clearest set of drawings they'd seen.", "Daniel Okafor", "Bouldin", 1, "1507003211169-0a1dd7228f2d"),
        ("We flew in from London to a finished home. Even the beds were made. I still can't quite believe it.", "Harriet Moss", "Westlake", 4, "1544005313-94ddf0286df2"),
    ].iter().enumerate() {
        let tid = repo::save_testimonial(db, None, &rules::TestimonialInput {
            quote: q.to_string(), author: a.to_string(), role: "Client".into(), company: r.to_string(), photo: format!("{IMG}{photo}?w=200&h=200&fit=crop"),
            rating: 5, project_id: ids.get(*proj).cloned(), featured: true, sort_order: i as i64,
        }).await?;
        if let Some(pid) = ids.get(*proj) {
            let _ = sqlx::query("UPDATE portfolio_projects SET testimonial_id = ? WHERE id = ?").bind(&tid).bind(pid).execute(db).await;
        }
    }
    for (i, (n, role, photo, bio)) in [
        ("Clara Vale", "Founder & principal designer", "1534528741775-53994a69daeb", "Clara trained as an architect in Lisbon and opened the studio in Austin in 2014. She leads every first meeting and every install day."),
        ("Mateo Ruiz", "Senior designer · renovations", "1500648767791-00dcc994a43e", "Mateo plans the kitchens and bathrooms, and speaks fluent contractor."),
        ("Ines Moreau", "Designer · furnishing & styling", "1494790108377-be9c29b29330", "Ines sources the furniture, art and textiles, and has opinions about every cushion."),
        ("Owen Park", "Project manager", "1506794778202-cad84cf45f1d", "Owen keeps schedules, budgets and trades on track — and tells you before anything slips."),
    ].iter().enumerate() {
        repo::save_member(db, None, &rules::MemberInput { name: n.to_string(), role: role.to_string(), bio: bio.to_string(), photo: format!("{IMG}{photo}?w=600&h=750&fit=crop"), status: "active".into(), sort_order: i as i64, ..Default::default() }).await?;
    }
    for (kind, title, org, from) in [
        ("press", "“The Austin designers rethinking the family home”", "Architectural Digest", "2025"),
        ("press", "A kitchen to cook in, not just look at", "Dwell", "2025"),
        ("award", "Best Residential Interior", "Texas Design Awards", "2024"),
        ("press", "Studio of the year shortlist", "Elle Decor", "2024"),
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
    for (n, e, budget, msg, status) in [
        ("Priya Shah", "priya.shah@example.com", "$50k – $100k", "We've just bought a 1950s ranch in Allandale and want to open up the kitchen and living room. Could we talk in January?", "new"),
        ("Marcus Bell", "marcus.bell@example.com", "$15k – $50k", "Primary bedroom and bathroom refresh — we love the Hyde Park suite.", "replied"),
    ] {
        let id = repo::insert_enquiry(db, &rules::EnquiryInput { name: n.into(), email: e.into(), budget: budget.into(), message: msg.into(), services: vec![SERVICES[0].0.to_string()], ..Default::default() }).await?;
        repo::update_enquiry(db, &id, status, "").await?;
    }
    settings.set_many(db, &[
        (rules::SETTING_ENABLED, serde_json::json!(true)),
        (rules::SETTING_MODE, serde_json::json!("studio")),
        (rules::SETTING_NAME, serde_json::json!("Atelier Vale")),
        (rules::SETTING_HEADLINE, serde_json::json!("Interior design for homes that feel like you")),
        (rules::SETTING_INTRO, serde_json::json!("A small Austin studio designing calm, layered, lived-in homes — from one room to the whole house.")),
        (rules::SETTING_ABOUT, serde_json::json!("Atelier Vale is a studio of four in Austin, Texas. We design homes for families, and a few hotels and restaurants for people who want the same warmth in public.\n\nWe charge a fixed design fee agreed up front — never a percentage of what you spend — and we stay with every project until the last picture is hung.")),
        (rules::SETTING_PORTRAIT, serde_json::json!(format!("{IMG}1534528741775-53994a69daeb?w=600&h=600&fit=crop"))),
        (rules::SETTING_LOCATION, serde_json::json!("Austin, Texas")),
        (rules::SETTING_FOUNDED, serde_json::json!("2014")),
        (rules::SETTING_EMAIL, serde_json::json!("hello@example.com")),
        (rules::SETTING_AVAILABILITY, serde_json::json!("available")),
        (rules::SETTING_AVAILABILITY_NOTE, serde_json::json!("Taking new projects for spring")),
        (rules::SETTING_SOCIALS, serde_json::json!(rules::socials_json(&[("instagram".to_string(), "https://instagram.com/".to_string()), ("pinterest".to_string(), "https://pinterest.com/".to_string())]))),
        (rules::SETTING_ENQUIRIES, serde_json::json!(true)),
    ]).await?;
    Ok(ROOMS.len())
}

/// The name the theme looks the brief up by (`{{#get "forms" filter="name:'Project brief'"}}`).
pub const BRIEF_FORM: &str = "Project brief";

async fn seed_brief_form(db: &vuuut_db::Db) -> vuuut_core::Result<()> {
    use vuuut_core::forms::{new_key, Field, FieldKind};
    if vuuut_db::repos::forms::list(db).await?.iter().any(|f| f.name == BRIEF_FORM) {
        return Ok(());
    }
    let f = |kind: FieldKind, label: &str, required: bool, options: &[&str], help: &str| Field {
        key: new_key(),
        kind,
        label: label.into(),
        required,
        placeholder: String::new(),
        help: help.into(),
        options: options.iter().map(|o| o.to_string()).collect(),
    };
    let fields = vec![
        f(
            FieldKind::Radio,
            "What kind of project is it?",
            true,
            &["One room", "Several rooms", "Whole home", "Renovation or extension", "Hospitality or commercial"],
            "",
        ),
        f(
            FieldKind::Checkboxes,
            "Which rooms?",
            false,
            &["Living room", "Kitchen", "Bedroom", "Bathroom", "Dining", "Home office", "Outdoor"],
            "",
        ),
        f(
            FieldKind::Radio,
            "Your style",
            false,
            &["Warm minimal", "Modern organic", "Classic & collected", "Bold & eclectic", "Not sure yet"],
            "Take the style quiz and we'll fill this in for you.",
        ),
        f(
            FieldKind::Radio,
            "Budget for the whole project",
            true,
            &["Under $15k", "$15k – $50k", "$50k – $100k", "$100k – $250k", "$250k+"],
            "Furniture, materials and building work together. It helps us suggest the right service.",
        ),
        f(
            FieldKind::Radio,
            "When would you like to start?",
            true,
            &["As soon as possible", "In 1–3 months", "In 3–6 months", "Just exploring"],
            "",
        ),
        f(FieldKind::Text, "Where is the home?", true, &[], "Neighbourhood or city."),
        f(
            FieldKind::Textarea,
            "Tell us about the space and how you live in it",
            false,
            &[],
            "Who lives there, what isn't working, what you love.",
        ),
        f(FieldKind::Text, "Your name", true, &[], ""),
        f(FieldKind::Email, "Email", true, &[], ""),
        f(FieldKind::Phone, "Phone", false, &[], ""),
        f(FieldKind::Consent, "I'm happy for Atelier Vale to contact me about my project.", true, &[], ""),
    ];
    vuuut_db::repos::forms::create(db, &vuuut_db::repos::forms::FormInput {
        name: BRIEF_FORM,
        status: "active",
        fields: &fields,
        submit_label: "Send my brief",
        success_message: "Thank you — your brief is with Clara. We'll reply within one working day with a few times for a free discovery call.",
        notify_emails: "",
        success_action: "message",
        success_url: "",
        success_link_label: "",
    }).await?;
    Ok(())
}

async fn seed_popup(db: &vuuut_db::Db) -> vuuut_core::Result<()> {
    use vuuut_db::repos::popups as pop;
    const NAME: &str = "Style guide (exit intent)";
    if pop::list(db).await?.iter().any(|p| p.name == NAME) {
        return Ok(());
    }
    pop::insert(
        db,
        &pop::PopupInput {
            name: NAME.into(),
            status: "live".into(),
            kind: "modal".into(),
            heading: "Before you go — the 7 decisions that make a room".into(),
            body: "Our free guide to light, scale, texture and the order to buy things in. One email, no spam.".into(),
            button_label: "Send me the guide".into(),
            button_url: String::new(),
            success_message: "It's on its way to your inbox.".into(),
            capture_email: 1,
            capture_name: 1,
            trigger_kind: "exit".into(),
            trigger_value: 0,
            frequency: "days".into(),
            frequency_days: 14,
            audience: "logged_out".into(),
            surface: "any".into(),
            targeting: "everywhere".into(),
            paths: String::new(),
            starts_at: None,
            ends_at: None,
        },
    )
    .await?;
    Ok(())
}
