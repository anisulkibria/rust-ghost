//! The photographer behind the Silvergrain theme's demo: Maren Holt, a
//! wedding, portrait and landscape photographer in Lisbon. A portfolio
//! (stories as projects with long galleries, kinds of work as categories,
//! packages as services with starting prices, press and awards, kind words)
//! and the sessions people can book. Also the theme-demo tool key
//! `photo-studio`.
//!
//! Conventions the theme reads: a project's Tools field is the kit it was
//! shot on ("Leica M11, Summicron 35mm f/2…"), its Role is the kind of shoot
//! and its Location is where it happened.

use super::*;

const IMG: &str = "https://images.unsplash.com/photo-";

fn img(id: &str) -> String {
    format!("{IMG}{id}?w=2000&q=80")
}

struct Story {
    title: &'static str,
    subtitle: &'static str,
    summary: &'static str,
    year: i64,
    role: &'static str,
    location: &'static str,
    client: &'static str,
    kit: &'static str,
    cats: &'static [usize],
    services: &'static [usize],
    /// The cover first, then the gallery in the order it is shown.
    images: &'static [&'static str],
    body: &'static [&'static str],
    featured: bool,
    accent: &'static str,
}

/// Kinds of work: `(name, tint, description)`.
const CATS: &[(&str, &str, &str)] = &[
    ("Weddings", "pink", "Whole days and small elopements, told as they happened."),
    ("Portraits", "amber", "People in their own light — at home, in the street or in the studio."),
    ("Landscapes", "green", "Long walks, early alarms and the weather as it comes."),
    ("Editorial", "purple", "Fashion and brand stories for magazines and labels."),
    ("Travel", "blue", "Cities and coastlines between commissions."),
];

/// Packages: `(name, icon, summary, price from in cents, note, deliverables)`.
const SERVICES: &[(&str, &str, &str, i64, &str, &str)] = &[
    ("Wedding day", "camera", "From getting ready to the last dance, photographed quietly and without staged poses.", 480_000, "for the full day", "Up to 10 hours of coverage\nA second photographer\n600+ edited photographs\nAn online gallery to share and download\nA linen-bound album of 40 spreads"),
    ("Elopements", "camera", "Just the two of you and a place you love — a cliff, a city hall, a mountain at dawn.", 240_000, "up to 4 hours", "Help choosing the place and the light\n250+ edited photographs\nAn online gallery\nTravel anywhere in Portugal included"),
    ("Portrait sessions", "camera", "Ninety unhurried minutes in Lisbon, for you, the two of you or the whole family.", 45_000, "per session", "90 minutes, one or two places\n40 edited photographs\nPrint-ready files and a private gallery"),
    ("Editorial & brand", "layers", "Fashion, product and brand stories, shot on location with a small crew.", 160_000, "per day", "Planning call and shot list\nLocation scouting\nRetouched selects within a week\nUsage licence for web and print"),
];

const STORIES: &[Story] = &[
    Story { title: "Elena & Marc, Deià", subtitle: "A cliffside wedding on the north coast of Mallorca", summary: "A pine ridge, a borrowed chapel and the last hour of light over the Balearic Sea, for forty guests who all knew each other's names.", year: 2026, role: "Wedding", location: "Deià, Mallorca", client: "", kit: "Leica M11, Summicron 35mm f/2, Noctilux 50mm f/1.2, Kodak Portra 400", cats: &[0], services: &[0],
        images: &["1546032996-6dfacbacbf3f", "1591604466107-ec97de577aff", "1525258946800-98cfd641d0de", "1529634806980-85c3dd6d34ac", "1465495976277-4387d4b0b4c6", "1515934751635-c81c6bc9a2d8", "1460364157752-926555421a7e", "1520854221256-17451cc331bf", "1469371670807-013ccf25f16a", "1606800052052-a08af7148866"], featured: true, accent: "#b07a5b",
        body: &["Elena and Marc chose Deià because it was the first place they had travelled to together, eleven years earlier, on a ferry that broke down twice.", "We started at their rented finca at eleven, walked down to the chapel for one, and spent the hour before dinner on the ridge above the sea, with nobody else there and the wind doing whatever it liked with the veil.", "Most of the day I simply stood back. The photographs I like best are the ones nobody knew I was taking."] },
    Story { title: "Sofia & James, Lisbon", subtitle: "City hall at ten, the whole family at a long table by noon", summary: "A small civil ceremony in Lisbon, a walk through Alfama in the rain and a lunch that turned into dinner.", year: 2026, role: "Wedding", location: "Lisbon, Portugal", client: "", kit: "Sony A7 IV, 35mm f/1.4, 85mm f/1.8", cats: &[0], services: &[0],
        images: &["1583939003579-730e3918a45a", "1460978812857-470ed1c77af0", "1511285560929-80b456fea0bc", "1523438885200-e635ba2c371e", "1507504031003-b417219a0fde", "1537633552985-df8429e8048b", "1519741497674-611481863552", "1518199266791-5375a83190b7"], featured: true, accent: "#7c6f8f",
        body: &["Sofia's grandmother insisted on throwing the rice herself. She has a better arm than most of the groomsmen.", "It rained on the way to lunch, which nobody minded, and the light through the restaurant's front window was the best of the day."] },
    Story { title: "An elopement in the Alentejo", subtitle: "Two people, a field of dry grass and nothing planned after four o'clock", summary: "A morning ceremony under a cork oak, then a long walk until the sun went down behind the hills.", year: 2025, role: "Elopement", location: "Alentejo, Portugal", client: "", kit: "Leica M11, Summicron 35mm f/2, Ilford HP5", cats: &[0], services: &[1],
        images: &["1532712938310-34cb3982ef74", "1522673607200-164d1b6ce486", "1494774157365-9e04c6720e47", "1516589178581-6cd7833ae3b2", "1474552226712-ac0f0961a954", "1495567720989-cebdbdd97913", "1606216794074-735e91aa2c92"], featured: true, accent: "#a88a54",
        body: &["Inês and Rui wanted no guests and no schedule. We met at a café in Évora at eight and decided where to go over coffee.", "Elopements are where I photograph the most and direct the least: there is no one to perform for."] },
    Story { title: "Faces of Alfama", subtitle: "Neighbours on one hill, photographed on their own doorsteps", summary: "A long personal project: the people who still live in Lisbon's oldest neighbourhood, each in the light outside their own front door.", year: 2025, role: "Personal project", location: "Alfama, Lisbon", client: "", kit: "Hasselblad 907X, XCD 80mm f/1.9", cats: &[1], services: &[2],
        images: &["1544005313-94ddf0286df2", "1438761681033-6461ffad8d80", "1531746020798-e6953c6e8e04", "1529626455594-4ff0802cfb7e", "1488426862026-3ee34a7d66df", "1524504388940-b1c1722653e1", "1534751516642-a1af1ef26a56", "1485893086445-ed75865251e0", "1506794778202-cad84cf45f1d"], featured: true, accent: "#9b6a4f",
        body: &["I knocked on a door in 2023 to ask the way and was given coffee instead. That was the first portrait.", "Every photograph is taken where the person stands at their own door, in whatever light the street gives at that hour. Nobody is posed; everyone chose how to stand."] },
    Story { title: "Studio sessions", subtitle: "Portraits against colour, one light and one conversation", summary: "A set of studio portraits made over one winter: actors, writers, a chef and a nurse, against backdrops they chose.", year: 2025, role: "Portrait sessions", location: "Lisbon studio", client: "", kit: "Fujifilm GFX 100S, GF 110mm f/2, one Profoto B10", cats: &[1], services: &[2],
        images: &["1534528741775-53994a69daeb", "1494790108377-be9c29b29330", "1507003211169-0a1dd7228f2d", "1500648767791-00dcc994a43e", "1517841905240-472988babdf9", "1508214751196-bcfd4ca60f91", "1521119989659-a83eee488004", "1512310604669-443f26c35f52", "1522337360788-8b13dee7a37e"], featured: false, accent: "#5a5f86",
        body: &["Each sitter picked a colour before they arrived. Most of the session was talking; the photographs took about ten minutes."] },
    Story { title: "Dolomites in October", subtitle: "Ten days of early alarms between Cortina and the Alpe di Siusi", summary: "Lakes still as glass at six in the morning, the first snow on the peaks and fog that came and went by the minute.", year: 2025, role: "Landscape", location: "Dolomites, Italy", client: "", kit: "Nikon Z8, 24–70mm f/2.8, 100–400mm, polariser", cats: &[2, 4], services: &[],
        images: &["1476514525535-07fb3b4ae5f1", "1464822759023-fed622ff2c3b", "1506905925346-21bda4d32df4", "1493246507139-91e8fad9978e", "1470071459604-3b5ec3a7fe05", "1469474968028-56623f02e42e", "1501785888041-af3ef285b470", "1426604966848-d7adac402bff", "1519681393784-d120267933ba"], featured: true, accent: "#4f6b6a",
        body: &["October is the quiet month: the summer crowds are gone, the lifts are closed and the larches turn gold for about a week.", "Most mornings started at half past four. On three of them the fog never lifted, and those are some of my favourite frames."] },
    Story { title: "Atlantic edges", subtitle: "The coast from the Algarve to the Costa Vicentina", summary: "Coves, cliffs and the colour the Atlantic turns just after sunrise, photographed over two winters.", year: 2024, role: "Landscape", location: "Algarve & Costa Vicentina", client: "", kit: "Nikon Z8, 14–24mm f/2.8, ND filters, DJI Mavic 3", cats: &[2, 4], services: &[],
        images: &["1510414842594-a61c69b5ae57", "1507525428034-b723cf961d3e", "1505142468610-359e7d316be0", "1414609245224-afa02bfb3fda", "1502082553048-f009c37129b9", "1500622944204-b135684e99fd", "1433086966358-54859d0ed716"], featured: false, accent: "#3f6f86",
        body: &["Winter swell, empty beaches and a tide table taped inside the car door."] },
    Story { title: "Under the canopy", subtitle: "Forests at night and the hour before dawn", summary: "Old forests in Sintra, the Gerês and the Pacific Northwest, lit by the moon, a headtorch and once by a passing car.", year: 2024, role: "Landscape", location: "Sintra, Gerês & Oregon", client: "", kit: "Sony A7S III, 20mm f/1.8, tripod", cats: &[2], services: &[],
        images: &["1470246973918-29a93221c455", "1447752875215-b2761acb3c5d", "1441974231531-c6227db76b6e", "1504280390367-361c6d9f38f4", "1518173946687-a4c8892bbd9f", "1472214103451-9374bd1c798e", "1500964757637-c85e8a162699", "1526491109672-74740652b963"], featured: false, accent: "#3e5a43",
        body: &["Long exposures need patience and a very good flask of coffee."] },
    Story { title: "Saturated, for Loja Verde", subtitle: "A spring campaign in colour that refuses to whisper", summary: "Loja Verde's spring collection, shot against painted walls and a Lisbon sky the colour of a swimming pool.", year: 2026, role: "Fashion campaign", location: "Lisbon, Portugal", client: "Loja Verde", kit: "Canon R5, 50mm f/1.2, 28–70mm f/2", cats: &[3], services: &[3],
        images: &["1509631179647-0177331693ae", "1515886657613-9f3515b0c78f", "1469334031218-e382a71b716b", "1529139574466-a303027c1d8b", "1496747611176-843222e1e57c", "1539109136881-3be0616acf4b", "1490481651871-ab68de25d43d"], featured: true, accent: "#2f8f86",
        body: &["Two days, six looks a day, one painter on standby and a van full of colour cards.", "Loja Verde's brief was a single word — louder — so we built every set around one flat colour and let the clothes argue with it."] },
    Story { title: "Cities after dark", subtitle: "Paris, London, New York and Tokyo, between commissions", summary: "Blue hour and the first lights coming on, from bridges and rooftops in four cities.", year: 2024, role: "Travel", location: "Paris, London, New York, Tokyo", client: "", kit: "Fujifilm X100VI", cats: &[4], services: &[],
        images: &["1499856871958-5b9627545d1a", "1480714378408-67cf0d13bc1b", "1514565131-fce0801e5785", "1449824913935-59a10b8d2000", "1477959858617-67f85cf4f1df", "1513635269975-59663e0ac1ad", "1517457373958-b7bdd4587205", "1528164344705-47542687000d"], featured: false, accent: "#38406a",
        body: &["A small camera, comfortable shoes and the twenty minutes after sunset."] },
];

/// Also the theme-demo tool key `photo-studio`. Leaves a portfolio that
/// already has projects alone; the sessions are made once each (by name).
pub async fn seed_photo_studio(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    let (existing, _) = repo::projects(db, &repo::ProjectQuery { limit: 1, ..Default::default() }).await;
    let mut made = 0;
    if existing.is_empty() {
        made = seed_portfolio(db, settings).await?;
    }
    made += crate::booking::seed_photo_sessions(db, settings).await?;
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
            description: format!("{sum}\n\nEvery booking starts with a call, so we can talk about the day, the place and the light before anything is signed. A 30% deposit holds the date; the rest is due two weeks before."),
            image: img(STORIES.iter().find(|s| s.services.contains(&i)).map(|s| s.images[0]).unwrap_or(STORIES[0].images[0])),
            icon: icon.to_string(), price_from: *price, price_note: note.to_string(), deliverables: del.lines().map(str::to_string).collect(),
            status: "active".into(), featured: true, sort_order: i as i64,
        }).await?);
    }
    let mut ids = Vec::new();
    for (i, p) in STORIES.iter().enumerate() {
        let images: Vec<String> = p.images.iter().map(|id| img(id)).collect();
        let input = rules::ProjectInput {
            title: p.title.into(),
            subtitle: p.subtitle.into(),
            summary: p.summary.into(),
            body: p.body.join("\n\n"),
            body_html: p.body.iter().map(|b| format!("<p>{}</p>", esc(b))).collect(),
            cover: images.first().cloned().unwrap_or_default(),
            gallery: images.iter().skip(1).cloned().collect(),
            client_name: p.client.into(),
            year: p.year,
            duration: String::new(),
            role: p.role.into(),
            industry: String::new(),
            location: p.location.into(),
            tools: rules::list(p.kit, 30, 60),
            metrics: Vec::new(),
            credits: if p.cats.contains(&0) {
                vec![
                    rules::Credit { name: "Maren Holt".into(), role: "Photography".into(), url: String::new() },
                    rules::Credit {
                        name: "Tomás Reis".into(), role: "Second photographer".into(), url: String::new()
                    },
                ]
            } else if p.cats.contains(&3) {
                vec![
                    rules::Credit { name: "Maren Holt".into(), role: "Photography".into(), url: String::new() },
                    rules::Credit { name: "Ana Duarte".into(), role: "Styling".into(), url: String::new() },
                    rules::Credit { name: "Joana Lima".into(), role: "Hair & make-up".into(), url: String::new() },
                ]
            } else {
                Vec::new()
            },
            category_ids: p.cats.iter().filter_map(|c| cats.get(*c).cloned()).collect(),
            service_ids: p.services.iter().filter_map(|c| services.get(*c).cloned()).collect(),
            accent: p.accent.into(),
            layout: "gallery".into(),
            featured: p.featured,
            status: "published".into(),
            sort_order: i as i64,
            ..Default::default()
        };
        let id = repo::save_project(db, None, &input).await?;
        let _ = sqlx::query("UPDATE portfolio_projects SET views = ? WHERE id = ?")
            .bind(((STORIES.len() - i) * 173 + 90) as i64)
            .bind(&id)
            .execute(db)
            .await;
        ids.push(id);
    }
    for (i, (q, a, r, proj, photo)) in [
        ("We forgot she was there, and then the photographs arrived and we cried at the kitchen table. Every one of them is how the day felt.", "Elena & Marc", "Married in Deià", 0usize, "1438761681033-6461ffad8d80"),
        ("Maren made my grandmother laugh in the first five minutes. That photograph is now on every wall in the family.", "Sofia Almeida", "Married in Lisbon", 1, "1494790108377-be9c29b29330"),
        ("Louder, we said. She came back with the strongest campaign we have ever run, on time and with the whole crew smiling.", "Rita Carvalho", "Creative director, Loja Verde", 8, "1544005313-94ddf0286df2"),
    ].iter().enumerate() {
        let tid = repo::save_testimonial(db, None, &rules::TestimonialInput {
            quote: q.to_string(), author: a.to_string(), role: r.to_string(), company: String::new(), photo: format!("{IMG}{photo}?w=200&h=200&fit=crop"),
            rating: 5, project_id: ids.get(*proj).cloned(), featured: true, sort_order: i as i64,
        }).await?;
        if let Some(pid) = ids.get(*proj) {
            let _ = sqlx::query("UPDATE portfolio_projects SET testimonial_id = ? WHERE id = ?").bind(&tid).bind(pid).execute(db).await;
        }
    }
    for (kind, title, org, from) in [
        ("award", "Best of the Best, wedding photography", "Junebug Weddings", "2026"),
        ("press", "“The quiet wedding photographer”", "Kinfolk", "2025"),
        ("award", "Honourable mention, Landscape", "International Photography Awards", "2025"),
        ("award", "30 Rising Stars", "Rangefinder", "2024"),
        ("press", "Faces of Alfama, a photo essay", "The Guardian Weekend", "2024"),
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
        (
            "Hannah Weiss",
            "hannah.weiss@example.com",
            "$5k – $15k",
            "We're getting married in Sintra on 12 September 2027 — about 80 guests. Are you free?",
            "new",
        ),
        (
            "Leo Martins",
            "leo.martins@example.com",
            "Under $5k",
            "Family portraits for my parents' 40th anniversary, ideally in October.",
            "replied",
        ),
    ] {
        let id = repo::insert_enquiry(
            db,
            &rules::EnquiryInput {
                name: n.into(),
                email: e.into(),
                budget: budget.into(),
                message: msg.into(),
                services: vec![SERVICES[0].0.to_string()],
                ..Default::default()
            },
        )
        .await?;
        repo::update_enquiry(db, &id, status, "").await?;
    }
    settings.set_many(db, &[
        (rules::SETTING_ENABLED, serde_json::json!(true)),
        (rules::SETTING_MODE, serde_json::json!("personal")),
        (rules::SETTING_TITLE, serde_json::json!("Work")),
        (rules::SETTING_NAME, serde_json::json!("Maren Holt")),
        (rules::SETTING_HEADLINE, serde_json::json!("Photographs of people, and the places they love")),
        (rules::SETTING_INTRO, serde_json::json!("I photograph weddings, portraits and long walks in bad weather. Based in Lisbon, working wherever the light is.")),
        (rules::SETTING_ABOUT, serde_json::json!("I started with my father's Pentax and a shoebox of expired film, and I still think in 36 frames.\n\nSince 2016 I have photographed more than two hundred weddings, a few campaigns and a great many mountains. I work quietly, mostly in natural light, and I deliver every gallery myself.")),
        (rules::SETTING_PORTRAIT, serde_json::json!(format!("{IMG}1554080353-a576cf803bda?w=900&q=80"))),
        (rules::SETTING_LOCATION, serde_json::json!("Lisbon, Portugal")),
        (rules::SETTING_FOUNDED, serde_json::json!("2016")),
        (rules::SETTING_EMAIL, serde_json::json!("hello@example.com")),
        (rules::SETTING_PHONE, serde_json::json!("+351 912 345 678")),
        (rules::SETTING_AVAILABILITY, serde_json::json!("limited")),
        (rules::SETTING_AVAILABILITY_NOTE, serde_json::json!("Eight wedding dates left for 2027")),
        (rules::SETTING_SOCIALS, serde_json::json!(rules::socials_json(&[("instagram".to_string(), "https://instagram.com/".to_string()), ("vimeo".to_string(), "https://vimeo.com/".to_string()), ("unsplash".to_string(), "https://unsplash.com/".to_string())]))),
        (rules::SETTING_ENQUIRIES, serde_json::json!(true)),
        (rules::SETTING_BUDGETS, serde_json::json!("Under $5k\n$5k – $15k\n$15k+\nNot sure yet")),
    ]).await?;
    Ok(STORIES.len())
}
