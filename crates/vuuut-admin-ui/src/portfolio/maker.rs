//! The freelance designer behind the Nudge theme's demo: Mika
//! Lorenz in Copenhagen, with seven projects, three services and their prices.
//! With Nudge active the pictures are the theme's own, drawn by
//! `tools/demos/nudge-studio`; with another theme they are photos. Also the
//! theme-demo tool key `designer-developer`.
//!
//! The clients are made up.

use super::loader::{seed, Case, Entry, Sample, Service};
use super::*;

const CATS: &[(&str, &str, &str)] = &[
    ("Website", "blue", "Company websites and online stores that are quick to load and easy to update."),
    ("Brand identity", "amber", "Names, logos and packaging that customers recognize."),
    ("Design system", "purple", "Shared parts that keep a product consistent while it grows."),
    ("Campaign", "green", "Posters, landing pages and tickets for events and seasons."),
];

const SERVICES: &[Service] = &[
    ("New website", "code", "A company website or online store with clear texts, quick pages and an editor your team will enjoy using.", 650_000, "About 6 weeks",
        "A plan for every page\nDesign for phone and desktop\nOnline store or booking, if you need it\nHelp with texts and pictures\nTraining for your team", "solmar-site", "1561070791-2526d30994b5"),
    ("Logo and brand", "brush", "A logo, colors and type that suit your company, and a short guide so that everyone uses them well.", 390_000, "About 4 weeks",
        "Three first directions\nLogo in every format\nColors and fonts\nTemplates for letters and posts\nA short brand guide", "papirhus-cover", "1558655146-9f40138edfeb"),
    ("App and product design", "layers", "Screens and components for software that has outgrown its first version.", 780_000, "About 8 weeks",
        "Interviews with your users\nA map of all screens\nClickable prototypes\nA library of components\nSupport while your team builds", "loop-cover", "1586717791821-3f44a563fa4c"),
];

/// `(name, industry)`.
const CLIENTS: &[(&str, &str)] = &[
    ("Solmar", "Skin care"),
    ("Tumla", "Toys"),
    ("Tonik", "Consumer electronics"),
    ("Havnebad", "Sports club"),
    ("Papirhus", "Stationery"),
    ("Loop", "Software"),
    ("Morgen", "Health"),
];

const CASES: &[Case] = &[
    Case { title: "Solmar", subtitle: "A new look and online store for sun care", summary: "Solmar sells mineral sunscreen to families. New packaging and a simpler store helped customers find the right bottle.", client: 0, year: 2026, duration: "8 weeks", role: "Design and development", tools: "Figma, Vuuut", cats: &[1, 0], services: &[0, 1],
        art: "solmar", photos: &["1561070791-2526d30994b5", "1542744094-3a31f272c490", "1558655146-9f40138edfeb"],
        story: [&["Solmar had grown one product at a time, and the shelf showed it. Every bottle looked different, and shop assistants had to explain which one was for children.", "Online, the range was spread over eleven pages. Many visitors gave up before they reached the checkout."],
            &["We sorted the range by use: face, body, children and after sun. Each group has its own color, and the wave on the front makes it clear that they belong together.", "The new store follows the same order. A short guide asks about skin type and age, then suggests one or two products."],
            &["Pharmacies placed the whole range together for the first time. The store team now answers far fewer questions about which product to buy."]],
        results: &[("+45%", "online sales in the first summer"), ("4", "clear product groups"), ("30%", "fewer questions by email")], featured: true },
    Case { title: "Tonik", subtitle: "Launch website for a kitchen radio", summary: "Tonik makes a radio that starts playing as soon as you turn it on. I designed the logo and the website for its launch.", client: 2, year: 2026, duration: "7 weeks", role: "Design and development", tools: "Figma, Vuuut, Three.js", cats: &[0, 1], services: &[0, 1],
        art: "tonik", photos: &["1541462608143-67571c6738dd", "1498050108023-c5249f4df085", "1551650975-87deedd944c3"],
        story: [&["Two engineers had spent three years on the sound and the case. When they called me, production was about to start and they had nothing to show to customers."],
            &["I took the logo from the front of the radio, where two round dials sit side by side. The pictures are 3D models, because the finished product did not exist yet.", "The website lets people compare the colors, listen to a sample and place an order without creating an account."],
            &["The first series sold out before it left the factory. Two shops asked to stock the radio after seeing the website."]],
        results: &[("1,200", "radios sold before delivery"), ("3", "colors shown in 3D"), ("2", "new retail partners")], featured: true },
    Case { title: "Tumla", subtitle: "Packaging and brand guide for wooden toys", summary: "Tumla builds blocks for small children. We gave the company a set of colors and shapes that works on wood, paper and screens.", client: 1, year: 2025, duration: "6 weeks", role: "Brand design", tools: "Figma, Illustrator", cats: &[1, 2], services: &[1, 2],
        art: "tumla", photos: &["1586717791821-3f44a563fa4c", "1581291518857-4e27b48ff24e", "1545235617-9465d2a55698"],
        story: [&["The founders designed every box themselves in the evenings. Parents loved the blocks but did not always notice that they came from the same company."],
            &["We picked colors that can be mixed as paint, as ink and as light. The simple shapes of the blocks turned into patterns for boxes, labels and tissue paper.", "The brand guide has twelve pages and mostly shows examples. A new colleague can read it in a coffee break."],
            &["The team now creates its own packaging and only calls me for special editions. A museum shop added the full range last year."]],
        results: &[("12", "pages in the brand guide"), ("8", "new boxes made by the team"), ("3x", "as many shops in one year")], featured: true },
    Case { title: "Havnebad", subtitle: "Summer campaign for a harbor bath", summary: "A volunteer club wanted more people to use its harbor bath. Posters across the city led to a website where anyone can buy a ticket.", client: 3, year: 2025, duration: "5 weeks", role: "Design and development", tools: "Illustrator, Vuuut", cats: &[3, 0], services: &[0],
        art: "havnebad", photos: &["1618005182384-a83a8bd57fbe", "1620641788421-7a1c342ea42e", "1492724441997-5dc865305da7"],
        story: [&["The harbor bath was open to everyone, but few people in the city knew. Tickets were only available at the door, in cash."],
            &["I drew a set of colorful posters, each about one good reason to visit: early mornings, swimming lessons, the sauna and the view.", "A code on every poster opens the website. Visitors see the opening hours and today\u{2019}s water temperature, and they can pay with their phone."],
            &["The club had its busiest season so far. It used the extra income to repair the changing rooms and to offer free lessons for schools."]],
        results: &[("+80%", "visitors compared with last year"), ("6", "posters across the city"), ("2 min", "to buy a ticket")], featured: true },
    Case { title: "Papirhus", subtitle: "Online store for a family print shop", summary: "Papirhus prints cards and letterheads on an old press. Customers can now design and order them online.", client: 4, year: 2025, duration: "7 weeks", role: "Design and development", tools: "Figma, Vuuut", cats: &[1, 0], services: &[0, 1],
        art: "papirhus", photos: &["1542744173-8e7e53415bb0", "1553877522-43269d4ea984", "1531403009284-440f080d1e12"],
        story: [&["Orders arrived by phone, by email and on paper notes. The family spent its mornings sorting them and its evenings printing."],
            &["We kept the green of the shop front and paired it with a classic typeface. The small folded house on every envelope became the logo.", "In the store, customers choose a paper, type their text and see the finished card. The print file is created automatically."],
            &["Most orders now arrive online and ready to print. The shop has started to offer courses on Saturdays, because there is finally time for them."]],
        results: &[("75%", "of orders arrive online"), ("10 h", "saved every week"), ("+25%", "orders within six months")], featured: false },
    Case { title: "Loop", subtitle: "A shared design library for payroll software", summary: "Loop helps companies pay their staff on time. Its three product teams now work with the same set of components.", client: 5, year: 2024, duration: "12 weeks", role: "Product design", tools: "Figma, TypeScript", cats: &[2], services: &[2],
        art: "loop", photos: &["1559028012-481c04fa702d", "1512941937669-90a1b58e7e9c", "1551650975-87deedd944c3"],
        story: [&["Each team at Loop had its own way to show a date, a form or a warning. Customers who used more than one product had to learn everything again."],
            &["I spent the first two weeks with the support team, listening to calls. That showed us which differences mattered to customers and which did not.", "Together with the developers, I built a library of components. It has clear names, examples and notes for people who use a screen reader."],
            &["New features look right from the first version, and the teams review each other\u{2019}s work more easily. New employees find their way around in their first week."]],
        results: &[("45", "shared components"), ("3", "teams using one library"), ("-35%", "support calls about forms")], featured: false },
    Case { title: "Morgen", subtitle: "App design for a wake-up light", summary: "Morgen makes a bedside lamp that brightens slowly in the morning. The app sets the time, the light and the sound.", client: 6, year: 2024, duration: "9 weeks", role: "Product design", tools: "Figma", cats: &[2, 0], services: &[2],
        art: "morgen", photos: &["1551650975-87deedd944c3", "1512941937669-90a1b58e7e9c", "1586717791821-3f44a563fa4c"],
        story: [&["People liked the lamp but not the app. The alarm was hidden behind two menus, and some customers returned the lamp because they never found it."],
            &["I watched eight people set an alarm on their own phone. All of them started by tapping the clock, so that is now where everything begins.", "The colors follow the time of day. In the evening the screen turns warm and dim, and large buttons are easy to hit in the dark."],
            &["Fewer lamps come back, and reviews now mention the app as a reason to buy one. The company is working on a second model."]],
        results: &[("-60%", "returned lamps"), ("1 tap", "to change the alarm"), ("4.8", "average rating in the app store")], featured: false },
];

const ENTRIES: &[Entry] = &[
    (
        "work",
        "Freelance designer",
        "Mika Lorenz",
        "Copenhagen",
        "2018-09",
        "",
        true,
        "Brands, websites and apps for small companies in Denmark and abroad.",
    ),
    (
        "work",
        "Design lead",
        "Studio Norrebro",
        "Copenhagen",
        "2014-05",
        "2018-08",
        false,
        "Led a team of six and looked after the studio\u{2019}s largest clients.",
    ),
    (
        "work",
        "Web designer",
        "Webhuset",
        "Aarhus",
        "2011-02",
        "2014-04",
        false,
        "Designed websites for schools, theaters and city councils.",
    ),
    (
        "work",
        "Graphic designer",
        "Trykkeriet",
        "Aarhus",
        "2008-08",
        "2011-01",
        false,
        "Prepared books, labels and posters for the printing press.",
    ),
    ("education", "Bachelor of Design", "Design School Kolding", "Kolding", "2005", "2008", false, ""),
    (
        "award",
        "Website of the year, small companies",
        "Nordic Web Awards",
        "Stockholm",
        "2026-04",
        "",
        false,
        "Awarded for the Tonik launch website.",
    ),
    ("talk", "How to work well with a designer", "Interface Days", "Berlin", "2025-10", "", false, ""),
    ("talk", "Packaging that children understand", "Form and Function", "Oslo", "2025-03", "", false, ""),
    ("press", "The posters that filled a harbor bath", "Grafik Magasin", "", "2025-09", "", false, ""),
];

const SKILLS: &[(&str, &str, i64)] = &[
    ("Figma", "Screens and prototypes", 5),
    ("Vuuut", "Websites and stores", 5),
    ("HTML and CSS", "Front-end code", 5),
    ("TypeScript", "Interactive parts", 4),
    ("Illustrator", "Logos and packaging", 5),
    ("Three.js", "3D pictures", 3),
    ("Notion", "Project plans", 4),
    ("Sketchbook", "First ideas", 5),
];

const SAMPLE: Sample = Sample {
    theme: "nudge",
    cats: CATS,
    services: SERVICES,
    how: "First we meet online or in Copenhagen and talk about your company, your customers and your budget. A few days later I send you a proposal with a schedule.\n\nEvery Friday you receive an update and can tell me what you think. You always know what comes next and what I need from you.\n\nWhen the project is finished, I stay available. The first three months of small changes are included in the price.",
    clients: CLIENTS,
    cases: CASES,
    parts: ["The problem", "What I did", "What changed"],
    reviews: &[
        ("Customers used to ask us which bottle to buy. Now they simply find it. The new store has been a relief for our whole team.", "Rosa Delgado", "Founder", 0usize, "1573497019940-1c28c88b4f3e"),
        ("Mika asked good questions and explained every decision in plain words. We felt well looked after from beginning to end.", "Jonas Bergman", "Co-founder", 2, "1633332755192-727a05c4013d"),
        ("We finally look like one company. The brand guide is short, practical and open on somebody\u{2019}s desk every day.", "Ama Boateng", "Head of Product", 1, "1531123897727-8f129e1688ce"),
    ],
    entries: ENTRIES,
    skills: SKILLS,
    enquiries: &[
        (
            "Sofie Lund",
            "sofie.lund@example.com",
            "Bakkegaard Dairy",
            "$5k to $10k",
            "We run a small dairy and want to sell our cheese online. Could you tell me how long a project like this takes?",
            0usize,
            "new",
        ),
        (
            "Peter Novak",
            "peter.novak@example.com",
            "Kartograf",
            "Up to $5k",
            "We are looking for a new logo for our hiking maps. We have used the current one since 2012.",
            1,
            "replied",
        ),
    ],
    socials: &[("linkedin", "https://linkedin.com/"), ("github", "https://github.com/"), ("dribbble", "https://dribbble.com/")],
    settings: &[
        (rules::SETTING_TITLE, "Projects"),
        (rules::SETTING_NAME, "Mika Lorenz"),
        (rules::SETTING_HEADLINE, "Web and brand designer"),
        (rules::SETTING_INTRO, "I help small companies explain what they do, with a clear brand and a website that is pleasant to use."),
        (rules::SETTING_ABOUT, "My first job was in a printing house, where I learned to be careful: a mistake on paper cannot be corrected later. I still check my work the same way, even though most of it now appears on a screen.\n\nToday I work mainly with small companies. They know their customers well, they decide quickly, and a good website makes a real difference to their year.\n\nI live in Copenhagen with my family. Many of my clients are in other countries, so we usually meet online and visit each other when we can."),
        (rules::SETTING_LOCATION, "Copenhagen, Denmark"),
        (rules::SETTING_FOUNDED, "2018"),
        (rules::SETTING_EMAIL, "hello@example.com"),
        (rules::SETTING_AVAILABILITY_NOTE, "Next start in March"),
        (rules::SETTING_BUDGETS, "Up to $5k\n$5k to $10k\nMore than $10k"),
        (rules::SETTING_PORTRAIT, "https://images.unsplash.com/photo-1614644147724-2d4785d69962?w=1400&q=85&auto=format&fit=crop"),
    ],
};

/// Also the theme-demo tool key `designer-developer`.
pub async fn seed_designer_developer(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
) -> vuuut_core::Result<usize> {
    seed(db, settings, &SAMPLE).await
}
