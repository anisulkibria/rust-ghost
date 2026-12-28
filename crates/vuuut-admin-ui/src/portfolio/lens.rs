//! The designer and photographer behind the Autograph theme's demo: Noah Reyes
//! in Valencia, with seven projects and a photo diary, four services, a résumé
//! and three reviews. Also the theme-demo tool key `designer-photographer`.
//!
//! The clients are made up. The pictures are photos from Unsplash.

use super::loader::{seed, Case, Entry, Sample, Service};
use super::*;

const CATS: &[(&str, &str, &str)] = &[
    ("Branding", "blue", "Logos, packaging and everything that carries a name."),
    ("Photography", "pink", "Products, places and people."),
    ("Website", "teal", "Online stores and company websites."),
    ("Travel", "amber", "Pictures from the road."),
];

/// The hero shows the pictures of the first three.
const SERVICES: &[Service] = &[
    ("Brand design", "layers", "A logo, colors and type for a new company, or a careful update for one that has been around for years.", 280_000, "3 to 5 weeks",
        "A first workshop\nTwo design directions\nLogo in every format\nPackaging or stationery\nA guide for your team", "", "1561070791-2526d30994b5"),
    ("Photography", "camera", "Product pictures, portraits and interiors, taken in my studio or at your place with natural light.", 95_000, "1 day",
        "A plan with all pictures\nOne day of shooting\nThirty edited photos\nFiles for print and web\nUnlimited use for your company", "", "1452587925148-ce544e77e70d"),
    ("Workshops", "spark", "Small groups learn to take better pictures and to give useful feedback on design. No experience needed.", 60_000, "Half a day",
        "Up to twelve people\nExercises with your own products\nA printed workbook\nFeedback for every participant\nA follow-up call", "", "1552664730-d307ca884978"),
    ("Websites", "code", "Clear, quick websites that show your pictures in the best way and are easy to update on your own.", 420_000, "4 to 6 weeks",
        "A plan for every page\nDesign for phone and desktop\nOnline store, if you need one\nHelp with texts\nTraining for your team", "", "1498050108023-c5249f4df085"),
];

/// `(name, industry)`.
const CLIENTS: &[(&str, &str)] = &[
    ("Huerta Blanca", "Food"),
    ("Suela", "Shoes"),
    ("Butaca", "Furniture"),
    ("Teatro Lumen", "Theater"),
    ("Salvia", "Skin care"),
];

/// A project of my own, without a client.
const OWN: usize = 99;

const CASES: &[Case] = &[
    Case { title: "Huerta Blanca", subtitle: "Brand and photos for a fruit farm", summary: "A family farm near Valencia now sells its fruit directly to customers. I designed the boxes, took the pictures and built the store.", client: 0, year: 2026, duration: "6 weeks", role: "Design and photography", tools: "Figma, Lightroom, Vuuut", cats: &[0, 1, 2], services: &[0, 1, 3],
        art: "", photos: &["1571575173700-afb9492e6a50", "1629828874514-c1e5103f2150", "1547514701-42782101795e", "1577234286642-fc512a5f8f11"],
        story: [&["The farm had supplied supermarkets for thirty years, and hardly anyone knew its name. The family wanted to reach people who care where their fruit comes from."],
            &["We photographed each harvest on colored paper in the hard light of the early afternoon. The shadows became part of the brand and appear on every box.", "The store shows only what is ripe this week. Customers choose a box size, and the farm decides on the best mix."],
            &["Two hundred families ordered in the first month, most of them after seeing a picture of a neighbor\u{2019}s box. The farm has hired two people for packing."]],
        results: &[("200", "families in the first month"), ("4", "seasons photographed"), ("2", "new jobs on the farm")], featured: true },
    Case { title: "Suela", subtitle: "Lookbook for a sneaker label", summary: "Suela makes sneakers from leather that other factories throw away. The lookbook shows every color in one afternoon of sun.", client: 1, year: 2026, duration: "2 weeks", role: "Photography", tools: "Lightroom, Capture One", cats: &[1], services: &[1],
        art: "", photos: &["1603808033192-082d6919d3e1", "1560343090-f0409e92791a", "1587563871167-1ee9c731aefb", "1617689563472-c66428e83d17"],
        story: [&["The label had a limited budget for its second collection and needed pictures for its store, for shops and for posters."],
            &["I built three small sets from painted board and fabric. Each one works for tall and wide pictures, so nothing had to be photographed twice.", "All pictures were taken with one lamp and a mirror, which keeps the colors the same from the first shoe to the last."],
            &["One day of work produced 64 pictures. The label used them for a whole year and saved a second shoot."]],
        results: &[("64", "pictures in one day"), ("3", "sets built by hand"), ("1", "lamp")], featured: true },
    Case { title: "Butaca", subtitle: "Catalog and website for a chair maker", summary: "A workshop with nine carpenters wanted to be found by architects. A calm catalog and a clear website did the work.", client: 2, year: 2025, duration: "8 weeks", role: "Design and photography", tools: "InDesign, Vuuut", cats: &[2, 1], services: &[0, 3],
        art: "", photos: &["1592078615290-033ee584e267", "1551298370-9d3d53740c72", "1581539250439-c96689b516dd", "1503602642458-232111445657"],
        story: [&["Architects order chairs in large numbers, but first they need measurements, materials and a drawing. The old website had none of these."],
            &["Every chair received its own page with three pictures, a drawing and a list of woods and fabrics. The printed catalog follows the same order.", "I photographed the chairs in front of painted walls in the workshop. The colors match the fabric samples."],
            &["Architects now find what they need without calling. The workshop delivered chairs to four hotels in the first year."]],
        results: &[("4", "hotels in the first year"), ("26", "chairs with drawings"), ("+50%", "requests from architects")], featured: true },
    Case { title: "Teatro Lumen", subtitle: "A season of posters and pictures", summary: "The city theater wanted a younger audience. Photos from rehearsals became the posters for a whole season.", client: 3, year: 2025, duration: "9 months", role: "Design and photography", tools: "Illustrator, Lightroom", cats: &[0, 1], services: &[0, 1],
        art: "", photos: &["1503095396549-807759245b35", "1779158467856-10447eb334ff", "1760170437237-a3654545ab4c", "1613592173563-cc06087dbebc"],
        story: [&["The theater showed good plays to half-empty rows. Its posters listed names and dates but said little about what happens on the stage."],
            &["I spent one evening at the rehearsals of each play and photographed what I saw from the side of the stage.", "Every poster uses a single picture and one short line. The names moved to the website, where there is enough space for them."],
            &["By spring, a third of the visitors were under thirty. The theater has booked me for the next season."]],
        results: &[("31%", "of visitors are under thirty"), ("11", "posters in one season"), ("9", "evenings at sold-out shows")], featured: true },
    Case { title: "Edges", subtitle: "Buildings where the light changes", summary: "A personal series about the corners of buildings, taken in the first and last hour of the day.", client: OWN, year: 2025, duration: "Two years", role: "Photography", tools: "Lightroom", cats: &[1, 3], services: &[1],
        art: "", photos: &["1758413149985-acd44fa6eae6", "1659384895944-88e709169a58", "1487958449943-2429e8be8625", "1486406146926-c627a92ad1ab"],
        story: [&["Most pictures of buildings show the front. I wanted to know what happens where two walls meet."],
            &["I visited each place at least twice, once in the morning and once in the evening. The pictures are straight from the camera, with very little editing."],
            &["Twelve prints were shown in a small gallery in Valencia. The series is available as a book of 64 pages."]],
        results: &[("12", "prints in the exhibition"), ("7", "cities"), ("64", "pages in the book")], featured: true },
    Case { title: "Salvia", subtitle: "Packaging for natural skin care", summary: "Three products, one bottle shape and labels printed on paper made from leaves.", client: 4, year: 2024, duration: "5 weeks", role: "Design", tools: "Figma, Illustrator", cats: &[0], services: &[0],
        art: "", photos: &["1608571423902-eed4a5ad8108", "1584305574647-0cc949a2bb9f", "1573461160327-b450ce3d8e7f"],
        story: [&["Two pharmacists mixed their creams in a small laboratory and filled them into plain bottles. Shops liked the products but could not sell them without a proper label."],
            &["We chose one brown glass bottle for everything and gave each product a color. The label explains in one sentence what is inside.", "The paper comes from a mill that uses leaves instead of wood. It costs a little more and feels different in the hand."],
            &["Salvia is now available in 40 shops. The laboratory can print new labels on its own, in small numbers."]],
        results: &[("40", "shops in one year"), ("3", "products, one bottle"), ("0", "plastic parts")], featured: false },
    Case { title: "After Rain", subtitle: "Tokyo at night", summary: "Two weeks in Tokyo in the rainy season. Wet streets turn every sign into two.", client: OWN, year: 2024, duration: "2 weeks", role: "Photography", tools: "Lightroom", cats: &[1, 3], services: &[1],
        art: "", photos: &["1528360983277-13d401cdc186", "1540959733332-eab4deabeeaf", "1503899036084-c55cdd92da26", "1519638399535-1b036603ac77"],
        story: [&["I had planned to photograph gardens. It rained for eleven days, so I went out after dark instead."],
            &["All pictures were taken between nine in the evening and midnight, without a tripod and without a flash."],
            &["A travel magazine printed eight of the pictures. Prints are available on request."]],
        results: &[("11", "days of rain"), ("8", "pictures in print")], featured: false },
    Case { title: "Photo diary", subtitle: "Pictures from the road", summary: "Places I liked, in no particular order. I add a few pictures after every trip.", client: OWN, year: 2024, duration: "Ongoing", role: "Photography", tools: "Lightroom", cats: &[3], services: &[],
        art: "", photos: &["1585208798174-6cedd86e019a", "1585208798174-6cedd86e019a", "1516483638261-f4dbaf036963", "1764377850162-62faa4ddda62", "1528164344705-47542687000d", "1528543606781-2f6e6857f318", "1704489159451-a6fa7d43278f"],
        story: [&[], &["Everything here was taken with a small camera that fits into a coat pocket."], &[]],
        results: &[], featured: false },
];

const ENTRIES: &[Entry] = &[
    (
        "work",
        "Designer and photographer",
        "Independent",
        "Valencia",
        "2019-03",
        "",
        true,
        "Brands, pictures and websites for small companies, and two workshops every month.",
    ),
    (
        "work",
        "Art director",
        "Estudio Marea",
        "Barcelona",
        "2015-09",
        "2019-02",
        false,
        "Looked after food and furniture clients and led a team of five.",
    ),
    (
        "work",
        "Photo assistant",
        "Clara Font",
        "Barcelona",
        "2013-01",
        "2015-08",
        false,
        "Prepared sets and lighting for magazines and catalogs.",
    ),
    (
        "work",
        "Junior designer",
        "Imprenta Sol",
        "Valencia",
        "2011-06",
        "2012-12",
        false,
        "Designed menus, labels and wedding cards for a print shop.",
    ),
    ("education", "Degree in Graphic Design", "Escola d\u{2019}Art", "Valencia", "2007", "2011", false, ""),
    (
        "award",
        "Best packaging, food",
        "Levante Design Awards",
        "Barcelona",
        "2026-05",
        "",
        false,
        "For the fruit boxes of Huerta Blanca.",
    ),
    ("talk", "One lamp is enough", "Foto Forum", "Madrid", "2025-11", "", false, ""),
    ("press", "Eight pictures of Tokyo in the rain", "Lejos Magazine", "", "2025-02", "", false, ""),
    ("press", "A visit to the studio", "Oficio", "", "2024-10", "", false, ""),
];

const SKILLS: &[(&str, &str, i64)] = &[
    ("Lightroom", "Photo editing", 5),
    ("Figma", "Layouts and logos", 5),
    ("InDesign", "Books and catalogs", 4),
    ("Vuuut", "Websites and stores", 4),
    ("Set building", "Wood, paper and fabric", 4),
    ("Studio light", "Products and portraits", 5),
];

const SAMPLE: Sample = Sample {
    theme: "",
    cats: CATS,
    services: SERVICES,
    how: "We start with a conversation, by phone or over coffee. I ask about your customers, your plans and your budget, and a few days later you receive an offer with dates.\n\nDuring the project you see drafts early, while changes are still easy. You can write or call whenever something is on your mind.\n\nYou receive all files in an organized folder. If you need a different format a year later, just ask.",
    clients: CLIENTS,
    cases: CASES,
    parts: ["The starting point", "The work", "The result"],
    reviews: &[
        ("Noah noticed things about our fruit that we had stopped seeing. The pictures make people hungry, and that is exactly what we needed.", "Elena Marti", "Owner", 0usize, "1739391313544-b8ad62509770"),
        ("We had planned two days for the shoot and finished in one. Everything was prepared, and the whole team enjoyed it.", "Daniel Kwon", "Founder", 1, "1540569014015-19a7be504e3a"),
        ("Architects tell us that they trust our work because the catalog is so clear. It was the best investment of the year.", "Amara Diallo", "Head of Sales", 2, "1531123897727-8f129e1688ce"),
    ],
    entries: ENTRIES,
    skills: SKILLS,
    enquiries: &[
        ("Marta Vidal", "marta.vidal@example.com", "Bodega Vidal", "$2k to $5k", "We are opening a small wine bar in October and need a name, a logo and a few photos. Could we talk next week?", 0usize, "new"),
        ("Tom Becker", "tom.becker@example.com", "Becker Ceramics", "Up to $2k", "I would like to book a half-day workshop for eight people. Is that possible in spring?", 2, "replied"),
    ],
    socials: &[
        ("instagram", "https://instagram.com/"),
        ("behance", "https://behance.net/"),
        ("dribbble", "https://dribbble.com/"),
        ("linkedin", "https://linkedin.com/"),
    ],
    settings: &[
        (rules::SETTING_TITLE, "Projects"),
        (rules::SETTING_NAME, "Noah Reyes"),
        (rules::SETTING_HEADLINE, "Designer and photographer"),
        (rules::SETTING_INTRO, "I give small companies a face: a brand people remember, pictures that show the product as it is, and a website that brings both together."),
        (rules::SETTING_ABOUT, "My parents had a print shop in Valencia, and I grew up in the apartment above it. After school I sorted lead letters, and at some point I began to design menus and labels for the neighbors.\n\nPhotography came later. As an assistant in Barcelona I learned how much a picture changes when you move a lamp by a few centimeters. Since then I have not been able to separate the two: I design with pictures in mind, and I take pictures with a layout in mind.\n\nIn 2019 I moved back and opened a studio near the harbor. I work alone, with a carpenter, a printer and a stylist I have known for years.\n\nTwice a month I teach. Explaining something to a beginner is the best way to find out whether I have understood it myself."),
        (rules::SETTING_PORTRAIT, "https://images.unsplash.com/photo-1501196354995-cbb51c65aaea?w=1800&q=85&auto=format&fit=crop"),
        (rules::SETTING_LOCATION, "Valencia, Spain"),
        (rules::SETTING_FOUNDED, "2019"),
        (rules::SETTING_EMAIL, "hello@example.com"),
        (rules::SETTING_PHONE, "+34 600 000 000"),
        (rules::SETTING_AVAILABILITY_NOTE, "Open for new projects from May"),
        (rules::SETTING_BUDGETS, "Up to $2k\n$2k to $5k\nMore than $5k"),
    ],
};

/// Also the theme-demo tool key `designer-photographer`.
pub async fn seed_designer_photographer(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
) -> vuuut_core::Result<usize> {
    seed(db, settings, &SAMPLE).await
}
