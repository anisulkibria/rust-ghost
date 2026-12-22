//! *Good Company*: a small podcast network for the podcast sample and the
//! Natter theme's demo. Three shows (food, night work, walking), five
//! episodes each, with hosts, two guests, sponsors and reviews. People and
//! places are invented.
//!
//! Episode lengths are the real lengths of the SoundHelix tracks they play.

use super::*;

const FOOD_PEOPLE: &[Person] = &[
    Person { name: "Marisol Vega", title: "Cook and co-host", photo: "1611432579699-484f7990b127",
        bio: "Marisol ran a twelve-seat restaurant for nine years and has never once followed a recipe to the end. She asks the questions with her mouth full." },
    Person { name: "Theo Lindgren", title: "Food writer and co-host", photo: "1552374196-c4e7ffc6e126",
        bio: "Theo writes about dinners other people remember. He takes notes, does the washing up and is wrong about coriander." },
    Person { name: "Pilar Soto", title: "Baker", photo: "1557053910-d9eadeed1c58",
        bio: "Pilar has started work at two in the morning since she was nineteen, and says the bread is better company than most people." },
];

const NIGHT_PEOPLE: &[Person] = &[
    Person { name: "June Adeyemi", title: "Host of Small Hours", photo: "1531123414780-f74242c2b052",
        bio: "June drove a night bus for six years and learned that people will tell you anything after one in the morning. She still can't sleep before three." },
];

const WALK_PEOPLE: &[Person] = &[
    Person { name: "Hamish Orr", title: "Host of The Long Way Round", photo: "1618077360395-f3068be8e001",
        bio: "Hamish is a retired geography teacher with good boots and a bad sense of direction. Every episode is recorded on foot." },
    Person { name: "Luca Ferri", title: "Mountain guide", photo: "1603415526960-f7e0328c63b1",
        bio: "Luca has crossed the same pass four hundred times and can tell you what was different each time." },
];

const fn ep(title: &'static str, number: i64, days_ago: i64, song: u8, secs: i64, art: &'static str) -> Ep {
    Ep {
        title,
        season: 1,
        number,
        kind: "full",
        access: "public",
        days_ago,
        song,
        secs,
        guest: None,
        summary: "",
        notes: &[],
        chapters: &[],
        featured: false,
        art,
    }
}

const FOOD: &[Ep] = &[
    Ep { summary: "A stew that takes nine hours, and the neighbour who only ever turns up for the tenth.",
        notes: &["Marisol makes her grandmother's Sunday stew and Theo is not allowed to touch the lid. We talk about recipes that are really just instructions for staying in.", "## In this episode", "- Why the onions go in twice [1:10]", "- The neighbour, and what he brings", "- A stew you can start tonight"],
        chapters: &[(0, "The lid stays on"), (70, "Onions, twice"), (201, "The neighbour")], ..ep("Nine hours for a stew", 1, 58, 1, 372, "1556910103-1c02745aae4d") },
    Ep { featured: true, guest: Some(2), summary: "Pilar Soto has been up since two. She lets us in, hands us an apron and doesn't stop moving.",
        notes: &["We spend a whole shift in Pilar's bakery, from the first mix to the first customer. The oven is older than she is.", "## In this episode", "- What the dough sounds like when it's ready [2:25]", "- The customer who has come every day since 1998"],
        chapters: &[(0, "Two in the morning"), (145, "Listen to the dough"), (330, "First customer")], ..ep("The bread is already awake", 2, 44, 2, 425, "1509440159596-0249088772ff") },
    Ep { summary: "Two hosts, one frying pan and the only argument we have ever had to edit.",
        notes: &["Theo likes them runny. Marisol has views. A listener poll is mentioned, and then ignored."], ..ep("How do you like your eggs?", 3, 30, 3, 344, "1482049016688-2d3e1b311543") },
    Ep { featured: true, summary: "Every family has a biscuit nobody will write down. We went looking for four of them.",
        notes: &["Four kitchens, four tins and four people who say, 'Oh, I just do it by eye.'", "## The tins", "- One with a hinge that has to be lifted a certain way", "- One that belongs to a cousin, officially"],
        chapters: &[(0, "By eye"), (88, "The first tin"), (190, "The cousin")], ..ep("The secret biscuit", 4, 16, 4, 302, "1558961363-fa8fdf82db35") },
    Ep { summary: "What we eat when nobody is watching: standing up, from the pan, with the good butter.",
        notes: &["You sent us two hundred voice messages about eating alone. We listened to all of them, and got very hungry [0:55]."], ..ep("Dinner for one", 5, 2, 5, 353, "1484723091739-30a097e8f929") },
];

const NIGHT: &[Ep] = &[
    Ep { summary: "June goes back to the route she drove for six years, and rides it to the end as a passenger.",
        notes: &["The driver remembers her. So does the woman who gets on at the hospital with a bag of oranges."], ..ep("The last bus", 1, 55, 6, 279, "1519501025264-65ba15a82390") },
    Ep { featured: true, summary: "At four in the morning a ward is the quietest loud place there is. Three nurses walk us through it.",
        notes: &["We follow a night shift from handover to handover. Nobody says the Q word.", "## In this episode", "- The one corridor everyone walks faster in", "- What people ask for at four [3:05]"],
        chapters: &[(0, "Handover"), (96, "The corridor"), (185, "Four in the morning")], ..ep("Nobody says quiet", 2, 41, 7, 420, "1504439468489-c8920d796a29") },
    Ep { summary: "An astronomer, a farmer and a field with no lights for thirty miles.",
        notes: &["He watches the sky and she watches the sheep. They have shared a flask for eleven years and disagree about nearly everything."], ..ep("A field with no lights", 3, 27, 8, 325, "1444703686981-a3abbc4d4fe3") },
    Ep { summary: "He has flown over your house a thousand times. Tonight he tells us what it looks like.",
        notes: &["A cargo pilot on empty skies, bad coffee and the towns he knows only by their shape."], ..ep("Somebody up there", 4, 13, 9, 389, "1500835556837-99ac94a94552") },
    Ep { featured: true, summary: "We drove north until the radio gave up, then waited for the sky to do something.",
        notes: &["It took three nights. We recorded all of them, mostly the sound of June asking if that was it.", "## In this episode", "- How to wait [1:40]", "- What it sounds like, or doesn't"],
        chapters: &[(0, "The radio gives up"), (100, "How to wait"), (402, "There")], ..ep("Waiting for the green", 5, 6, 10, 527, "1483347756197-71ef80e95f73") },
];

const WALK: &[Ep] = &[
    Ep { summary: "Hamish sets off with one map, two sandwiches and a plan that lasts eleven minutes.",
        notes: &["The first walk, from a car park to somewhere that was not on the map."], ..ep("Lost by lunchtime", 1, 51, 11, 551, "1501555088652-021faa106b9b") },
    Ep { guest: Some(1), summary: "Luca Ferri has crossed the same pass four hundred times. We make it four hundred and one.",
        notes: &["A slow climb with a guide who stops to look at everything, including Hamish.", "## In this episode", "- The stone everybody touches [2:50]", "- When to turn round"],
        chapters: &[(0, "The hut"), (170, "The stone"), (430, "Turning round")], ..ep("Four hundred and one", 2, 37, 12, 513, "1551632811-561732d1e306") },
    Ep { featured: true, summary: "There is no path across the lake, so we borrowed a boat from a man called Anton, who came too.",
        notes: &["Anton rows. Hamish talks. The lake does the rest."], ..ep("A walk with a boat in it", 3, 23, 13, 470, "1476514525535-07fb3b4ae5f1") },
    Ep { summary: "The bridge took four years to build and eight minutes to walk over. We took the afternoon.",
        notes: &["With the granddaughter of the woman who drew it, and got no credit for it until last spring."], ..ep("Eight minutes across", 4, 9, 14, 516, "1558979158-65a1eaa08691") },
    Ep { featured: true, summary: "Up before the sun, on a ridge with nobody on it, saying almost nothing for seven minutes.",
        notes: &["The most requested episode we have made, and the one with the least talking in it. Best with headphones [0:30]."], ..ep("Seven minutes of ridge", 5, 1, 15, 438, "1465188162913-8fb5709d6d57") },
];

const FOOD_REVIEWS: &[(&str, i64, &str, &str, &str)] = &[
    (
        "Beatriz N.",
        5,
        "I burned the rice",
        "Got so caught up in the biscuit episode that dinner was toast. Then I listened again and had toast.",
        "apple",
    ),
    ("ollie_eats", 4, "Do not listen hungry", "That's it, that's the review. Bring a snack.", "spotify"),
    (
        "Mrs K. Patel",
        5,
        "Like having them in the kitchen",
        "I chop, they bicker, and somehow the soup turns out better.",
        "email",
    ),
];
const NIGHT_REVIEWS: &[(&str, i64, &str, &str, &str)] = &[
    (
        "Rosa, ward 6",
        5,
        "Somebody finally asked us",
        "I've worked nights for fourteen years. I sent the hospital episode to my mum so she'd understand.",
        "apple",
    ),
    (
        "Tomasz W.",
        5,
        "June could interview a lamp post",
        "She waits. That's her whole trick, and nobody else does it.",
        "spotify",
    ),
    (
        "insomniac_ed",
        4,
        "Kept me awake, thanks",
        "Meant to fall asleep to it. Four episodes later the birds were singing.",
        "email",
    ),
];
const WALK_REVIEWS: &[(&str, i64, &str, &str, &str)] = &[
    (
        "Fiona McA.",
        5,
        "I bought boots",
        "Hamish got lost, so I went out and got lost as well. Best Saturday in years.",
        "apple",
    ),
    (
        "Jean-Luc B.",
        5,
        "The ridge episode",
        "Seven minutes of wind and footsteps. I play it at my desk on Mondays.",
        "spotify",
    ),
    ("Dot and Raymond", 5, "We're both eighty-one", "We can't manage the hills now. He takes us up them.", "email"),
];

const REQUESTS: &[(&str, &str, &str, &str)] = &[(
    "question",
    "Imogen Tate",
    "The stew",
    "Can it be left on overnight, or is that how fires start? Asking before Sunday.",
)];

/// The three shows, in the order the site lists them.
pub(super) fn samples() -> Vec<Sample> {
    let sponsor = |name: &str, tagline: &str, code: &str| rules::SponsorInput {
        name: name.into(),
        tagline: tagline.into(),
        url: "https://example.com/".into(),
        promo_code: code.into(),
        active: true,
        ..Default::default()
    };
    let show =
        |order: i64, title: &str, subtitle: &str, about: &str, art: &str, author: &str, category: &str, tint: &str| {
            rules::ShowInput {
                title: title.into(),
                subtitle: subtitle.into(),
                description: about.into(),
                artwork: format!("{IMG}{art}?w=1400&h=1400&fit=crop"),
                author: author.into(),
                owner_name: "Good Company".into(),
                owner_email: "hello@example.com".into(),
                category: category.into(),
                language: "en".into(),
                show_type: "episodic".into(),
                copyright: "© 2026 Good Company".into(),
                links: [
                    ("apple", "https://podcasts.apple.com/"),
                    ("spotify", "https://open.spotify.com/"),
                    ("youtube", "https://www.youtube.com/"),
                    ("overcast", "https://overcast.fm/"),
                    ("pocketcasts", "https://pocketcasts.com/"),
                ]
                .map(|(k, u)| (k.to_string(), u.to_string()))
                .to_vec(),
                tint: tint.into(),
                status: "active".into(),
                sort_order: order,
                ..Default::default()
            }
        };
    let sample = |show, people, hosts, episodes, reviews, requests| Sample {
        show,
        people,
        hosts,
        sponsors: [
            sponsor("Potter & Pan", "Pans your grandchildren will argue over", "COMPANY10"),
            sponsor("Night Owl Tea", "Decaf that doesn't taste like an apology", "OWL15"),
        ],
        episodes,
        audio_bytes_per_second: 24_000,
        transcript: (-1, ""),
        reviews,
        requests,
    };
    vec![
        sample(
            show(1, "Second Helpings", "Food, and the people who won't give you the recipe.", "Marisol cooks, Theo writes it down, and somebody they've just met tells them about the best thing they ever ate.\n\nA new episode every other Sunday, in time for dinner.", "1495474472287-4d71bcdd2085", "Marisol Vega & Theo Lindgren", "Arts > Food", "red"),
            FOOD_PEOPLE, 2, FOOD, FOOD_REVIEWS, REQUESTS,
        ),
        sample(
            show(2, "Small Hours", "Conversations with people who work while you sleep.", "Nurses, bakers, pilots and one very patient astronomer. June Adeyemi keeps them company through the shift and lets them talk.\n\nOut every other Wednesday, just after midnight.", "1519681393784-d120267933ba", "June Adeyemi", "Society & Culture", "blue"),
            NIGHT_PEOPLE, 1, NIGHT, NIGHT_REVIEWS, &[],
        ),
        sample(
            show(3, "The Long Way Round", "Walks, recorded on foot, by a man with a poor sense of direction.", "Hamish Orr picks a path, takes a microphone and sees who he meets. There is weather. There are sandwiches.\n\nOut every other Monday.", "1500534314209-a25ddb2bd429", "Hamish Orr", "Society & Culture > Places & Travel", "purple"),
            WALK_PEOPLE, 1, WALK, WALK_REVIEWS, &[],
        ),
    ]
}
