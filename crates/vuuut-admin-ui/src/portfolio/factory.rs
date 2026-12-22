//! The factory behind the Sawtooth theme's demo: Calder Works, a contract
//! manufacturer in Pittsburgh with a second shop in Rotterdam. What it
//! makes, the projects it has finished, its customers, its people and what
//! customers say all live in the portfolio. Also the theme-demo tool key
//! `factory`.
//!
//! Conventions the theme reads: the first four services are the homepage's
//! cards, a project's tools are its "Scope of work" list, and the profile's
//! portrait is the photo on the Services page.

use super::*;

const IMG: &str = "https://images.unsplash.com/photo-";

fn img(id: &str) -> String {
    format!("{IMG}{id}?w=2000&q=80&auto=format&fit=crop")
}

/// Kinds of work: `(name, tint, description)`.
const CATS: &[(&str, &str, &str)] = &[
    ("Machining", "blue", "Turned, milled and ground parts, from one to twenty thousand."),
    ("Fabrication", "amber", "Cut, bent and welded steel, stainless and aluminum."),
    ("Automation", "purple", "Cells, conveyors and the people who keep them running."),
    ("Process plant", "green", "Pipework, tanks and skids, tested before they leave."),
];

struct Work {
    name: &'static str,
    icon: &'static str,
    image: &'static str,
    summary: &'static str,
    text: &'static str,
    price: i64,
    note: &'static str,
    get: &'static str,
}

const SERVICES: &[Work] = &[
    Work { name: "CNC machining", icon: "cube", image: "1581092335397-9583eb92d232", summary: "Precision turned and milled parts, from prototypes to production runs.", price: 45_000, note: "minimum order",
        text: "We run eleven CNC machines, including four five-axis mills, across two shifts. Batches range from a single prototype to twenty thousand parts a year.\n\nSend us a drawing or a 3D model. If you only have a sample part, we can measure it and create the drawing for you.",
        get: "Part sizes from 2 mm to 1.4 m\nSteel, stainless steel, aluminum, bronze and plastics\nTolerances to 0.01 mm\nFirst article inspection report with every new part" },
    Work { name: "Metal fabrication", icon: "layers", image: "1504917595217-d4dc5ebe6122", summary: "Laser cutting, bending and certified welding for frames, tanks and enclosures.", price: 90_000, note: "minimum order",
        text: "Cutting, bending, welding and finishing all happen in the same building, which keeps lead times short and quality consistent.\n\nFor new products we build one unit first. You approve it, and then we start production.",
        get: "Laser cutting up to 25 mm mild steel\nPress brake capacity of 400 tons\nAWS D1.1 and D1.6 certified welders\nPowder coating and wet paint" },
    Work { name: "Robotic assembly", icon: "code", image: "1567789884554-0b844b597180", summary: "Automated cells designed, built and tested before they reach your plant.", price: 6_500_000, note: "for a typical cell",
        text: "We design and build robot cells for welding, handling and assembly. Each cell runs your real parts in our factory before delivery, so installation is quick and predictable.\n\nTraining for your operators and one year of support are included.",
        get: "Cycle time guaranteed in the contract\nFull production test before shipping\nTwo days of operator training\nTwenty-four hour phone support for one year" },
    Work { name: "Process piping", icon: "home", image: "1513828742140-ccaa28f3eda0", summary: "Stainless steel pipework, tanks and skids for food, water and chemical plants.", price: 1_200_000, note: "for a small skid",
        text: "We prefabricate pipework and skids in our workshop and install them during your planned shutdowns. This reduces time on site and keeps your plant running.\n\nEvery weld is numbered, inspected and documented.",
        get: "Orbital welding of 316L stainless steel\nPressure and leak testing before delivery\nInstallation during planned shutdowns\nComplete weld records and as-built drawings" },
];

const CLIENTS: &[(&str, &str)] = &[
    ("Ardent Rail", "Rolling stock"),
    ("Norra Dairy", "Food and drink"),
    ("Hexa Pumps", "Water"),
    ("Kestrel Offshore", "Wind energy"),
    ("Millrace Paper", "Paper"),
    ("Stratum", "Construction"),
];

/// The team: `(name, role, photo, bio)`.
const TEAM: &[(&str, &str, &str, &str)] = &[
    ("Joanna Calder", "Managing Director", "1508214751196-bcfd4ca60f91", "Joanna has led Calder Works since 2014. She opened the Rotterdam factory in 2017 and oversees strategy and key customers."),
    ("Marcus Bell", "Operations Manager", "1621905252507-b35492cc74b4", "Marcus plans production across both factories. He joined the company in 1998 as a machine operator."),
    ("Ilse de Wit", "Quality Manager", "1580489944761-15a19d654956", "Ilse is responsible for inspection, certification and customer audits. She holds an ISO 9001 lead auditor qualification."),
    ("Ravi Menon", "Head of Automation", "1595152772835-219674b2a8a6", "Ravi leads the team that designs, builds and installs our robotic cells."),
    ("Tom Akers", "Fabrication Manager", "1618090584176-7132b9911657", "Tom manages nine welding bays and runs our apprenticeship program."),
    ("Peter Lindqvist", "Estimating Manager", "1566753323558-f4e0952af115", "Peter and his team review every drawing and prepare quotes within two working days."),
];

struct Job {
    title: &'static str,
    subtitle: &'static str,
    summary: &'static str,
    client: usize,
    place: &'static str,
    year: i64,
    took: &'static str,
    cat: usize,
    service: usize,
    images: &'static [&'static str],
    body: &'static [&'static str],
    needed: &'static str,
    metrics: &'static [(&'static str, &'static str)],
    team: &'static [usize],
}

const JOBS: &[Job] = &[
    Job { title: "Robotic door line for Ardent Rail", subtitle: "Twelve welding robots installed in a four-day shutdown", summary: "Ardent Rail needed to double the output of its train door line without a long production stop. We built and tested the complete line in Pittsburgh, then installed it during a planned four-day shutdown.", client: 0, place: "Erie, Pennsylvania", year: 2026, took: "Seven months", cat: 2, service: 2,
        images: &["1567789884554-0b844b597180", "1563968743333-044cef800494", "1581092162384-8987c1d64718"],
        body: &["The existing line produced one door every nineteen minutes and stopped often. There was no space to build a second line next to it, so any replacement had to fit the same floor area and be installed quickly.", "We set up the full line in our factory, using the exact floor plan of the plant, and produced three hundred real doors for approval. The line was then moved to Erie and was back in production on the fifth day."],
        needed: "Twelve welding robots\nSafety system and guarding\nControl software\nInstallation and operator training", metrics: &[("63%", "shorter cycle time"), ("4 days", "installation on site"), ("300", "doors produced in testing")], team: &[1, 3] },
    Job { title: "Stainless pipework for Norra Dairy", subtitle: "More than two kilometers of pipe installed without stopping production", summary: "Norra Dairy wanted to double its pasteurizing capacity while continuing to process milk every day. We supplied the new pipework as eleven prefabricated skids and connected them one at a time.", client: 1, place: "Lancaster County, Pennsylvania", year: 2026, took: "Five months", cat: 3, service: 3,
        images: &["1513828583688-c52646db42da", "1513828742140-ccaa28f3eda0"],
        body: &["Milk is delivered to the plant twice a day, which left working windows of about six hours. Traditional installation on site would have taken too long.", "Each skid was welded, tested and cleaned in our workshop. On site, every connection took less than one hour, and the plant did not lose a single delivery."],
        needed: "2140 m of 316L stainless pipe\nEleven prefabricated skids\n1860 inspected welds\nPressure testing and documentation", metrics: &[("2x", "processing capacity"), ("0", "production days lost"), ("99.9%", "of welds passed first time")], team: &[4, 2] },
    Job { title: "Refinery shutdown in Philadelphia", subtitle: "Forty-one valves replaced, two days ahead of schedule", summary: "We replaced valves, exchangers and pipework during a planned refinery shutdown. Careful prefabrication and a night shift in our workshop allowed us to finish two days early.", client: 2, place: "Philadelphia, Pennsylvania", year: 2025, took: "Nineteen days", cat: 1, service: 1,
        images: &["1516937941344-00b4e0337589", "1581092335397-9583eb92d232"],
        body: &["Every day of a shutdown is expensive, so the schedule was planned hour by hour. Two hundred and fourteen pipe sections were made before the work on site began.", "Additional repairs found during the shutdown were drawn, fabricated and delivered to the site within thirty hours."],
        needed: "41 valves and six exchangers\n214 prefabricated pipe sections\n86 people in two shifts\nOn-site drawing office", metrics: &[("2 days", "ahead of schedule"), ("41", "valves replaced"), ("30 h", "turnaround on extra parts")], team: &[1, 4] },
    Job { title: "Turbine brackets for Kestrel Offshore", subtitle: "Fully traceable parts for sixty-two offshore wind turbines", summary: "Kestrel Offshore needed structural brackets with a service life of twenty-five years. We machined and inspected 7,400 parts, each one traceable to its material batch.", client: 3, place: "Rotterdam, Netherlands", year: 2025, took: "Fourteen months", cat: 0, service: 0,
        images: &["1548337138-e87d889cc369", "1558618666-fcd25c85cd64"],
        body: &["Once installed at sea, the brackets are very difficult to replace. The customer required complete inspection and full documentation for every part.", "We designed a dedicated fixture, measured every bore automatically and marked each bracket with a laser code. The code links the part to its machine, operator and steel certificate."],
        needed: "7400 forged and machined brackets\nDedicated machining fixture\nAutomatic measurement\nLaser-marked traceability", metrics: &[("7,400", "brackets delivered"), ("100%", "of parts inspected"), ("25 years", "design life")], team: &[2, 1] },
    Job { title: "Cold store racking in Allentown", subtitle: "Eighteen hundred tons of steel for a freezer warehouse", summary: "We manufactured and installed racking for a new cold store that operates at minus twenty-eight degrees. Pre-assembly in our factory reduced the work on site to eleven days.", client: 5, place: "Allentown, Pennsylvania", year: 2024, took: "Six months", cat: 1, service: 1,
        images: &["1553413077-190dd305871c", "1587293852726-70cdb56c2866"],
        body: &["Standard steel becomes brittle at very low temperatures, so the structure was made from a certified low-temperature grade.", "Frames were pre-assembled in twelve-meter sections and delivered in the order they were needed. The warehouse opened on the planned date."],
        needed: "1800 tons of low-temperature steel\nPre-assembled frames\nDelivery in sequence\nInstallation team", metrics: &[("1,800 t", "of steel"), ("11 days", "installation"), ("-28°C", "operating temperature")], team: &[4] },
    Job { title: "Paper machine rebuild for Millrace", subtitle: "Forty rolls remanufactured with one week of downtime each", summary: "Millrace Paper chose to rebuild its main paper machine instead of replacing it. We remanufactured forty rolls over eleven months while the machine stayed in service.", client: 4, place: "Johnsonburg, Pennsylvania", year: 2024, took: "Eleven months", cat: 0, service: 0,
        images: &["1496247749665-49cf5b1022e9", "1537462715879-360eeb61a0ad"],
        body: &["Original drawings were not available, so our engineers measured the rolls and produced new ones.", "Each roll was collected on Monday, turned, ground and balanced, and returned by Friday. The rebuilt machine now runs faster than its original design speed."],
        needed: "New technical drawings\nTurning and grinding up to 6.5 m\nDynamic balancing\nWeekly collection and delivery", metrics: &[("40", "rolls remanufactured"), ("0.04 mm", "straightness over six meters"), ("12%", "higher machine speed")], team: &[1, 2] },
];

/// Also the theme-demo tool key `factory`. Leaves a portfolio that already
/// has projects alone.
pub async fn seed_factory(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    let (existing, _) = repo::projects(db, &repo::ProjectQuery { limit: 1, ..Default::default() }).await;
    if !existing.is_empty() {
        return Ok(0);
    }
    let mut cats = Vec::new();
    for (i, (n, t, d)) in CATS.iter().enumerate() {
        cats.push(repo::save_category(db, None, n, &vuuut_core::directory::slugify(n), d, t, i as i64).await?);
    }
    let mut services = Vec::new();
    for (i, w) in SERVICES.iter().enumerate() {
        let input = rules::ServiceInput {
            name: w.name.into(),
            slug: String::new(),
            summary: w.summary.into(),
            description: w.text.into(),
            image: img(w.image),
            icon: w.icon.into(),
            price_from: w.price,
            price_note: w.note.into(),
            deliverables: w.get.lines().map(str::to_string).collect(),
            status: "active".into(),
            featured: true,
            sort_order: i as i64,
        };
        services.push(repo::save_service(db, None, &input).await?);
    }
    let mut clients = Vec::new();
    for (i, (n, ind)) in CLIENTS.iter().enumerate() {
        let input = rules::ClientInput {
            name: n.to_string(),
            industry: ind.to_string(),
            featured: true,
            sort_order: i as i64,
            ..Default::default()
        };
        clients.push(repo::save_client(db, None, &input).await?);
    }
    for (i, (n, role, photo, bio)) in TEAM.iter().enumerate() {
        let input = rules::MemberInput {
            name: n.to_string(),
            role: role.to_string(),
            bio: bio.to_string(),
            photo: format!("{IMG}{photo}?w=800&h=960&q=80&auto=format&fit=crop&crop=faces"),
            status: "active".into(),
            sort_order: i as i64,
            ..Default::default()
        };
        repo::save_member(db, None, &input).await?;
    }
    let mut ids = Vec::new();
    for (i, j) in JOBS.iter().enumerate() {
        let images: Vec<String> = j.images.iter().map(|id| img(id)).collect();
        let (client, industry) = CLIENTS[j.client];
        let input = rules::ProjectInput {
            title: j.title.into(),
            subtitle: j.subtitle.into(),
            summary: j.summary.into(),
            body: j.body.join("\n\n"),
            body_html: format!(
                "<h2>What made it hard</h2><p>{}</p><h2>What we did</h2><p>{}</p>",
                esc(j.body[0]),
                j.body[1..].iter().map(|b| esc(b)).collect::<Vec<_>>().join("</p><p>")
            ),
            cover: images[0].clone(),
            gallery: images,
            client_id: clients.get(j.client).cloned(),
            client_name: client.into(),
            year: j.year,
            duration: j.took.into(),
            industry: industry.into(),
            location: j.place.into(),
            tools: j.needed.lines().map(str::to_string).collect(),
            metrics: j
                .metrics
                .iter()
                .map(|(v, l)| rules::Metric { value: v.to_string(), label: l.to_string() })
                .collect(),
            credits: j
                .team
                .iter()
                .map(|t| rules::Credit { name: TEAM[*t].0.into(), role: TEAM[*t].1.into(), url: String::new() })
                .collect(),
            category_ids: cats.get(j.cat).cloned().into_iter().collect(),
            service_ids: services.get(j.service).cloned().into_iter().collect(),
            layout: "case_study".into(),
            featured: i < 4,
            status: "published".into(),
            sort_order: i as i64,
            ..Default::default()
        };
        let id = repo::save_project(db, None, &input).await?;
        let _ = sqlx::query("UPDATE portfolio_projects SET views = ? WHERE id = ?")
            .bind(((JOBS.len() - i) * 113 + 40) as i64)
            .bind(&id)
            .execute(db)
            .await;
        ids.push(id);
    }
    for (i, (quote, author, role, company, project)) in [
        ("Calder Works delivered the new line on schedule and it met the agreed cycle time from the first week. The testing they did before delivery made all the difference.", "Denise Fowler", "Plant Director", "Ardent Rail", 0usize),
        ("They doubled our capacity without interrupting production for a single day. Communication was clear and the quality of the welding is excellent.", "Anders Norra", "Owner", "Norra Dairy", 1),
        ("The team planned every detail and finished two days ahead of schedule. We have already booked them for our next shutdown.", "Luis Ferrer", "Project Manager", "Hexa Pumps", 2),
    ]
    .iter()
    .enumerate()
    {
        let input = rules::TestimonialInput {
            quote: quote.to_string(),
            author: author.to_string(),
            role: role.to_string(),
            company: company.to_string(),
            photo: String::new(),
            rating: 5,
            project_id: ids.get(*project).cloned(),
            featured: true,
            sort_order: i as i64,
        };
        let tid = repo::save_testimonial(db, None, &input).await?;
        if let Some(pid) = ids.get(*project) {
            let _ = sqlx::query("UPDATE portfolio_projects SET testimonial_id = ? WHERE id = ?")
                .bind(&tid)
                .bind(pid)
                .execute(db)
                .await;
        }
    }
    let enquiry = rules::EnquiryInput {
        name: "Helen Okafor".into(),
        email: "helen.okafor@example.com".into(),
        company: "Brightwater Brewing".into(),
        budget: "$25k – $100k".into(),
        message: "We are adding two fermenters and need new stainless pipework. Could you visit our site this month and prepare a quote?".into(),
        services: vec![SERVICES[3].name.to_string()],
        ..Default::default()
    };
    repo::insert_enquiry(db, &enquiry).await?;
    settings
        .set_many(
            db,
            &[
                (rules::SETTING_ENABLED, serde_json::json!(true)),
                (rules::SETTING_MODE, serde_json::json!("studio")),
                (rules::SETTING_TITLE, serde_json::json!("Projects")),
                (rules::SETTING_NAME, serde_json::json!("Calder Works")),
                (rules::SETTING_HEADLINE, serde_json::json!("One supplier from drawing to delivery")),
                (rules::SETTING_INTRO, serde_json::json!("Machining, fabrication, assembly and finishing under one roof. You get one quote, one schedule and one team responsible for the result.")),
                (rules::SETTING_ABOUT, serde_json::json!("Calder Works is a contract manufacturer with factories in Pittsburgh and Rotterdam.\n\nSince 1995 we have supplied parts, assemblies and equipment to companies in rail, energy, food, water and construction.")),
                (rules::SETTING_PORTRAIT, serde_json::json!(img("1581092446327-9b52bd1570c2"))),
                (rules::SETTING_LOCATION, serde_json::json!("Pittsburgh, Pennsylvania")),
                (rules::SETTING_FOUNDED, serde_json::json!("1995")),
                (rules::SETTING_EMAIL, serde_json::json!("hello@example.com")),
                (rules::SETTING_PHONE, serde_json::json!("+1 412 555 0176")),
                (rules::SETTING_ENQUIRIES, serde_json::json!(true)),
                (rules::SETTING_BUDGETS, serde_json::json!("Under $25k\n$25k – $100k\n$100k+\nNot sure yet")),
            ],
        )
        .await?;
    Ok(JOBS.len())
}
