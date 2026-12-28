//! The product designer behind the Pegboard theme's demo: Malcolm Avery in
//! Toronto, with nine projects, three services and four client quotes. With
//! Pegboard active the pictures and logos are the theme's own, drawn by
//! `tools/demos/pegboard-studio`; with another theme they are photos. Also the
//! theme-demo tool key `product-designer`.
//!
//! The clients are made up.

use super::loader::{seed, Case, Entry, Sample, Service};
use super::*;

const THEME: &str = "pegboard";

const CATS: &[(&str, &str, &str)] = &[
    ("Website", "blue", "Company websites and online stores, from the first plan to the launch."),
    ("App", "purple", "Tools people use every day on their phone or computer."),
    ("Brand", "amber", "Logos, colors and type, and a short guide to use them."),
];

const SERVICES: &[Service] = &[
    ("Product design", "layers", "Screens, flows and a component library for software your customers use every day.", 900_000, "About 8 weeks",
        "Interviews with your customers\nA map of every screen\nClickable prototypes for testing\nA component library\nSupport while your team builds", "tallybook-1", "1586717791821-3f44a563fa4c"),
    ("Website design", "code", "A website that explains what you do and is easy for your team to update.", 600_000, "About 6 weeks",
        "A plan for every page\nDesign for phones and computers\nHelp with texts and pictures\nSetup and testing\nTraining for your team", "ovalen-1", "1498050108023-c5249f4df085"),
    ("Design review", "search", "I test your website or app with five customers and show you what to improve first.", 180_000, "2 weeks",
        "Five customer interviews\nA list of problems in order of importance\nSketches for the main improvements\nA meeting with your team", "latchkey-1", "1551650975-87deedd944c3"),
];

/// `(name, industry)`. The first six are shown on the homepage.
const CLIENTS: &[(&str, &str)] = &[
    ("Ovalen", "Furniture"),
    ("Relaystack", "Developer tools"),
    ("Keyhouse", "Real estate"),
    ("Switchback", "Outdoors"),
    ("Latchkey", "Security"),
    ("Tallybook", "Finance"),
    ("Halden", "Consumer electronics"),
    ("Nightshift", "Events"),
    ("Morrow", "Ceramics"),
];

/// Where each client is based, in the order of `CASES`.
const CITIES: &[&str] = &[
    "Rotterdam, Netherlands",
    "Vancouver, Canada",
    "Toronto, Canada",
    "Calgary, Canada",
    "Dublin, Ireland",
    "Ottawa, Canada",
    "Oslo, Norway",
    "Montreal, Canada",
    "Halifax, Canada",
];

const CASES: &[Case] = &[
    Case { title: "Ovalen", subtitle: "Online store for made-to-order sofas", summary: "Ovalen makes sofas to order. The new store helps customers choose a size and a fabric with confidence, without visiting a showroom first.", client: 0, year: 2026, duration: "9 weeks", role: "Research and design", tools: "Figma, Vuuut", cats: &[0], services: &[1],
        art: "ovalen", photos: &["1698936061086-2bf99c7b9fc5", "1567912992050-a1c88e0065ae", "1769255119622-1bd8e49ff35c"],
        story: [&["Ovalen sells through eleven furniture shops and wanted to reach customers who live far from the nearest one. The old website showed every sofa, but it did not answer the questions that shop assistants hear every day.", "Will it fit through the door? How does the fabric feel? How long does it take? Without answers, most visitors ordered nothing and asked for a paper catalog instead.", "The goal was a store that gives the same advice as a good shop assistant, and that the team of four can look after on its own."],
            &["I spent two days in a showroom and wrote down every question customers asked. The twelve most common ones became the outline of the product page.", "Each sofa now has a drawing with all measurements, including the smallest door it fits through. Customers can order five fabric samples for free and save their choice while they wait.", "We tested the first version with seven people who were about to buy a sofa. After two rounds of changes, all of them found the delivery time without help."],
            &["Online orders grew in the first quarter, and fewer sofas are returned. The team adds new fabrics on its own, usually in a few minutes."]],
        results: &[("+38%", "Online orders"), ("\u{2212}22%", "Returns"), ("4,100", "Fabric samples sent")], featured: true },
    Case { title: "Relaystack", subtitle: "Website and brand for a hosting platform", summary: "Relaystack runs servers for small software teams. I designed a brand and a website that explain a technical product in plain words.", client: 1, year: 2026, duration: "7 weeks", role: "Brand and website", tools: "Figma, Blender, Vuuut", cats: &[0, 2], services: &[1],
        art: "relaystack", photos: &["1518770660439-4636190af475", "1558494949-ef010cbdcc31", "1451187580459-43490279c0fa"],
        story: [&["The founders of Relaystack are engineers, and their first website read like a manual. Engineers liked it. The people who approve the budget did not understand what they were paying for.", "They needed a website for both groups: a short explanation for managers, and quick access to the documentation for developers."],
            &["We described the product in one sentence before I designed anything. That sentence is now the headline of the homepage.", "The blocks show what the platform does: each one is a part of a customer\u{2019}s system, and the platform adds or removes them as needed. The same blocks appear in the logo, the documentation and the slides.", "Developers can go straight to the documentation from every page, and the search opens with a single key."],
            &["More visitors start a trial, and the sales team spends less time explaining the basics on the phone."]],
        results: &[("2x", "Trials per month"), ("1", "Sentence to explain it"), ("60+", "Pages of documentation")], featured: true },
    Case { title: "Keyhouse", subtitle: "Property search with a map", summary: "Keyhouse lists homes for sale and rent. I redesigned the search so that people can compare homes and neighborhoods at the same time.", client: 2, year: 2025, duration: "12 weeks", role: "Product design", tools: "Figma, Maze", cats: &[1, 0], services: &[0],
        art: "keyhouse", photos: &["1580587771525-78b9dba3b914", "1600596542815-ffad4c1539a9", "1771366260867-7e07094579d7"],
        story: [&["People who look for a home rarely search for a home alone. They look for a school nearby, a short way to work or a quiet street. The old website had a list and a map on separate pages, so visitors kept switching between them.", "Many opened dozens of tabs to compare homes. Keyhouse asked me to bring everything together on one screen, on phones as well."],
            &["I watched nine people search for a home. All of them started with the map and looked at photos second, so the map now stays visible the whole time.", "The list and the map move together. When you touch a price on the map, the home appears in the list, and the other way around.", "On phones, the list slides over the map. You can use it with one thumb, which matters if you are standing in front of the house."],
            &["Visitors now contact an agent after looking at fewer homes, and agents say that the requests are better prepared."]],
        results: &[("+31%", "Requests to agents"), ("9", "Interviews"), ("4.7", "Rating in the app stores")], featured: true },
    Case { title: "Switchback", subtitle: "Hiking app with routes and weather", summary: "Switchback suggests hiking routes that match your pace, the weather and the hours of daylight left.", client: 3, year: 2025, duration: "14 weeks", role: "App design and brand", tools: "Figma, Mapbox", cats: &[1, 2], services: &[0],
        art: "switchback", photos: &["1661177408386-d17ed2ededa4", "1603184546074-9a06b0af0739", "1757330878908-e3579988314d"],
        story: [&["Most hiking apps are made for experienced hikers. Switchback wanted to help everyone else: families, visitors and people who have two free hours on a Sunday.", "For them, the difficult part comes before the walk. They do not know which route is right, how long it takes or whether it will rain."],
            &["The app asks three questions: how much time you have, who is coming with you and where you are. It then suggests three routes instead of three hundred.", "Each route shows the climb, the weather and the time of sunset on one card. During the walk, large type and strong contrast keep the screen readable in the sun.", "Maps are saved automatically, because the best routes have no reception."],
            &["The app was downloaded 80,000 times in its first summer. Two national parks now recommend it at their entrances."]],
        results: &[("80k", "Downloads in one summer"), ("3", "Questions to a route"), ("2", "National parks")], featured: true },
    Case { title: "Latchkey", subtitle: "Password manager for families", summary: "Latchkey keeps passwords safe. The new design makes it simple enough for every member of a family.", client: 4, year: 2025, duration: "10 weeks", role: "Product design", tools: "Figma, Vuuut", cats: &[1, 0], services: &[0, 2],
        art: "latchkey", photos: &["1614064641938-3bbee52942c7", "1555949963-aa79dcee981c", "1563013544-824ae1b704d3"],
        story: [&["Latchkey had a reliable product, but new customers often stopped during the setup. The app used technical words and asked for decisions that most people could not make yet.", "The company wanted to reach families, where one person usually sets everything up for the others."],
            &["We reduced the setup from eleven steps to four. Everything else can wait until it is needed, and the app explains it at that moment.", "I replaced technical terms with everyday words. A vault is still a vault, but encryption keys became a recovery sheet that you print and put in a drawer.", "Sharing works with people, not with permissions. You choose a name, then the passwords that person needs."],
            &["Most new customers now finish the setup on their first day, and the support team receives far fewer calls about lost access."]],
        results: &[("4", "Steps to set up"), ("86%", "Finish on the first day"), ("\u{2212}40%", "Support calls")], featured: true },
    Case { title: "Tallybook", subtitle: "Reports for small shops", summary: "Tallybook shows shop owners how their business is doing, in the few minutes they have before opening.", client: 5, year: 2024, duration: "11 weeks", role: "Product design", tools: "Figma, Looker", cats: &[1], services: &[0],
        art: "tallybook", photos: &["1551288049-bebda4e38f71", "1460925895917-afdab827c52f", "1543286386-713bdd548da4"],
        story: [&["Shop owners told us that they looked at their numbers once a month, when the accountant asked. The reports were complete, but they took half an hour to read.", "Tallybook wanted a page that people would open every morning."],
            &["I asked fourteen shop owners what they would like to know before they open the door. Their answers fit on one screen: yesterday\u{2019}s sales, this month\u{2019}s goal and what is running out.", "Every number is compared with a normal day, so you can see at a glance whether it is good. One color is reserved for things that need attention.", "Details are one click away, and each report can be sent to the accountant as a file."],
            &["Seven out of ten customers now open Tallybook at least four times a week. The morning overview has become the main reason to subscribe."]],
        results: &[("70%", "Open it four times a week"), ("14", "Shop owners interviewed"), ("1", "Screen for every morning")], featured: true },
    Case { title: "Halden", subtitle: "Launch website for headphones", summary: "A short website for a single product: headphones that make noisy places quiet.", client: 6, year: 2024, duration: "5 weeks", role: "Website", tools: "Figma, Vuuut", cats: &[0], services: &[1],
        art: "halden", photos: &["1505740106531-4243f3831c78", "1599669454699-248893623440", "1612116454817-2b0841e30eaf"],
        story: [&["Halden makes one pair of headphones and does not plan to make many more. The website had to be ready for the launch in five weeks and show the product, the price and nothing else.", "The company had one set of photos on a yellow background, so I built the design around them."],
            &["The whole website is one page. It starts with the product, answers six questions and ends with the order form.", "Because there is so little text, every sentence was tested. We removed each one that nobody missed.", "The page loads in under a second, also on slow connections."],
            &["The first series was sold out after nineteen days."]],
        results: &[("19", "Days until sold out"), ("0.8 s", "To load the page"), ("1", "Page")], featured: false },
    Case { title: "Nightshift", subtitle: "Festival website and tickets", summary: "Website, tickets and signs for a music festival with 42 artists on four stages.", client: 7, year: 2024, duration: "8 weeks", role: "Brand and website", tools: "Figma, Illustrator, Vuuut", cats: &[0, 2], services: &[1],
        art: "nightshift", photos: &["1514525253161-7a46d19cd819", "1470229722913-7c0e2dbbafd3", "1540039155733-5bb30b53aa14"],
        story: [&["Nightshift is a music festival by the water. It had grown from two thousand to nine thousand visitors in four years, and the old website could not handle the day when tickets go on sale.", "The organizers also wanted one design for everything visitors see, from the first poster to the sign at the bus stop."],
            &["We started with the ticket, because every visitor has one. Its colors and shapes became the design for the posters, the website and the wristbands.", "During the festival, the website turns into a program. It shows who is playing now, who is next and how to get there.", "The signs use large type and a color for each stage, so that people can find their way at night."],
            &["All tickets were sold within two days, and the website stayed online the whole time."]],
        results: &[("9,000", "Visitors"), ("2", "Days to sell out"), ("4", "Stages, 4 colors")], featured: false },
    Case { title: "Morrow", subtitle: "Online store for a pottery studio", summary: "Morrow sells cups and plates made by hand in small batches. The store shows only what is ready to ship.", client: 8, year: 2023, duration: "4 weeks", role: "Brand and website", tools: "Figma, Vuuut", cats: &[0, 2], services: &[1],
        art: "morrow", photos: &["1685384338018-1774719d5b69", "1615860291946-62f346ab7e63", "1518358246973-95637f1df901"],
        story: [&["Morrow is a studio run by two potters. They finish about sixty pieces a month and sold them at markets on weekends. They wanted to spend more time in the studio and less time on the road.", "An ordinary store did not suit them, because no two pieces are the same and most are gone within a few days."],
            &["The store works in batches. A new one appears on the first Friday of the month, with a photo of every single piece.", "Between batches, visitors can leave their email address and hear about the next one. The website stays calm and shows how the pieces are made.", "The potters photograph and publish a batch on their own in one afternoon."],
            &["Most batches now sell within a day, and the studio only visits two markets a year."]],
        results: &[("1 day", "To sell most batches"), ("2,300", "People on the list"), ("60", "Pieces a month")], featured: false },
];

const ENTRIES: &[Entry] = &[
    (
        "work",
        "Freelance product designer",
        "Malcolm Avery Design",
        "Toronto",
        "2018-02",
        "",
        true,
        "Websites and apps for companies with 5 to 200 employees, from the first interview to the launch.",
    ),
    (
        "work",
        "Senior product designer",
        "Northlight Software",
        "Toronto",
        "2014-05",
        "2018-01",
        false,
        "Led the redesign of a scheduling tool used by 400 clinics, and built its first component library.",
    ),
    (
        "work",
        "Interface designer",
        "Studio Fennel",
        "Montreal",
        "2011-09",
        "2014-04",
        false,
        "Websites and online stores for museums, publishers and local shops.",
    ),
    (
        "education",
        "Bachelor of Design, Interaction Design",
        "College of Applied Arts",
        "Montreal",
        "2007-09",
        "2011-06",
        false,
        "Final project about signs and maps in hospitals.",
    ),
    (
        "award",
        "Best mobile experience",
        "Maple Design Awards",
        "Toronto",
        "2025-11",
        "",
        false,
        "For the Switchback hiking app.",
    ),
    (
        "award",
        "Best online store",
        "Shopfront Awards",
        "Online",
        "2024-06",
        "",
        false,
        "For the Halden launch website.",
    ),
    (
        "talk",
        "Five interviews are enough",
        "Product Evenings",
        "Ottawa",
        "2025-04",
        "",
        false,
        "How small teams can test their ideas in one week.",
    ),
    (
        "talk",
        "Designing for the first minute",
        "Interface Days",
        "Vancouver",
        "2023-10",
        "",
        false,
        "What customers need when they open an app for the first time.",
    ),
];

const SKILLS: &[(&str, &str, i64)] = &[
    ("User interviews", "Research", 5),
    ("Usability testing", "Research", 5),
    ("Interface design", "Design", 5),
    ("Prototyping", "Design", 5),
    ("Component libraries", "Design", 5),
    ("Brand design", "Design", 4),
    ("HTML and CSS", "Development", 4),
    ("Accessibility", "Development", 4),
];

const SAMPLE: Sample = Sample {
    theme: THEME,
    cats: CATS,
    services: SERVICES,
    how: "We begin with a call of about thirty minutes. You tell me about your company and your customers, and I tell you whether I can help. A few days later you receive a proposal with a fixed price and a schedule.\n\nDuring the project we meet once a week. You see the current state, including unfinished parts, and we decide together what comes next.\n\nAt the end you receive all files. For the following two months I answer questions from your team at no extra cost.",
    clients: CLIENTS,
    cases: CASES,
    parts: ["The brief", "How we worked", "The result"],
    reviews: &[
        ("Malcolm listened first and designed second. Our customers now find what they need, and so do we.", "Helena Brandt", "Managing Director", 0usize, "1573497019940-1c28c88b4f3e"),
        ("We had tried to explain our product for two years. After the first workshop we had one clear sentence.", "Tom Ashby", "Co-founder", 1, "1560250097-0b93528c311a"),
        ("Every week we saw real progress. The new search was ready on time, and our agents love it.", "Priya Raman", "Head of Product", 2, "1580489944761-15a19d654956"),
        ("Clear, friendly and well organized. It was the easiest project we have done with a freelancer.", "Luis Ortega", "Founder", 3, "1472099645785-5658abf4ff4e"),
    ],
    entries: ENTRIES,
    skills: SKILLS,
    enquiries: &[
        ("Grace Whitman", "grace.whitman@example.com", "Bluebell Clinics", "$10k to $25k", "We run three clinics and would like patients to book appointments online. Could we talk about it next week?", 0usize, "new"),
        ("Oscar Lindholm", "oscar.lindholm@example.com", "Lindholm Bikes", "Up to $5k", "Our online store gets many visitors but few orders. We are interested in a design review.", 2, "replied"),
    ],
    socials: &[("instagram", "https://www.instagram.com/"), ("dribbble", "https://dribbble.com/"), ("linkedin", "https://www.linkedin.com/")],
    settings: &[
        (rules::SETTING_TITLE, "Projects"),
        (rules::SETTING_NAME, "Malcolm Avery"),
        (rules::SETTING_HEADLINE, "Product Designer"),
        (rules::SETTING_INTRO, "I design websites and apps for growing companies. I work from Toronto, with clients in Canada and abroad, and I have been doing this for fifteen years."),
        (rules::SETTING_ABOUT, "I studied interaction design in Montreal and spent my first years in a small studio, where we made websites for museums and local shops. I learned to work with modest budgets and to talk to the people who would use the result.\n\nLater I joined a software company in Toronto. For four years I worked on a scheduling tool for clinics. If a screen was confusing, a waiting room filled up, so we tested everything with doctors and receptionists before it was released.\n\nI have worked for myself since 2018. Most of my clients have between five and two hundred employees and no design team of their own. I help them decide what to build, design it and stay with them until it is finished.\n\nI take on two projects at a time, so you always work with me directly. When I am not working, I ride my bike along the lake."),
        (rules::SETTING_LOCATION, "Toronto, Canada"),
        (rules::SETTING_FOUNDED, "2018"),
        (rules::SETTING_EMAIL, "hello@example.com"),
        (rules::SETTING_AVAILABILITY_NOTE, "Next start in March"),
        (rules::SETTING_BUDGETS, "Up to $5k\n$5k to $10k\n$10k to $25k\nMore than $25k"),
        (rules::SETTING_PORTRAIT, "https://images.unsplash.com/photo-1748572593891-049121e2e1ee?w=1200&h=1800&q=85&auto=format&fit=crop&crop=faces"),
    ],
};

/// Also the theme-demo tool key `product-designer`.
pub async fn seed_product_designer(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    let made = seed(db, settings, &SAMPLE).await?;
    let themed = settings.get("active_theme").is_some_and(|v| v.as_str() == Some(THEME));
    if made > 0 && themed {
        dress(db).await?;
    }
    Ok(made)
}

/// What only Pegboard has: five pictures and a component board for every
/// project, a link to its website, and the clients' logos.
async fn dress(db: &vuuut_db::Db) -> vuuut_core::Result<()> {
    let failed = |e: sqlx::Error| vuuut_core::VuuutError::Db(e.to_string());
    for (c, city) in CASES.iter().zip(CITIES) {
        let gallery: Vec<String> = (1..=5).map(|n| format!("/assets/images/work/{}-{n}.webp", c.art)).collect();
        let board = format!(
            r#"<figure class="kg-card kg-image-card kg-card-hascaption"><img src="/assets/images/work/{}-board.webp" class="kg-image" alt="{} components" width="1640" height="1230" loading="lazy"><figcaption>The parts every screen is made of</figcaption></figure><h2 id="the-result">"#,
            c.art, c.title
        );
        sqlx::query("UPDATE portfolio_projects SET gallery = ?, live_url = ?, location = ?, body_html = REPLACE(body_html, ?, ?) WHERE title = ?")
            .bind(gallery.join("\n"))
            .bind("https://example.com/")
            .bind(*city)
            .bind(r#"<h2 id="the-result">"#)
            .bind(&board)
            .bind(c.title)
            .execute(db)
            .await
            .map_err(failed)?;
    }
    for (name, _) in CLIENTS {
        sqlx::query("UPDATE portfolio_clients SET logo = ? WHERE name = ?")
            .bind(format!("/assets/images/logos/{}.svg", name.to_lowercase()))
            .bind(*name)
            .execute(db)
            .await
            .map_err(failed)?;
    }
    Ok(())
}
