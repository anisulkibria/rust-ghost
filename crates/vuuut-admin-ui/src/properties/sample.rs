//! "Load sample properties": Harbor & Pine Realty, a made-up agency — six
//! property types, three agents, twelve listings for sale and to rent in
//! and around Portland, Maine (a few under offer, one sold, one let), with
//! photos, pins, features, floor plans and open houses, and a handful of
//! enquiries — so the catalogue, the map and every admin screen can be seen
//! working. Enquirers use `@example.com` addresses and are never emailed.

use super::*;
use chrono::{Duration, Utc};

const IMG: &str = "https://images.unsplash.com/photo-";

/// What the loader made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Loaded {
    pub properties: usize,
    pub agents: usize,
}

/// name, description, tint.
const TYPES: &[(&str, &str, &str)] = &[
    ("House", "Detached and semi-detached family homes.", "blue"),
    ("Apartment", "Flats and condos, from studios to penthouses.", "teal"),
    ("Townhouse", "Homes on several floors sharing a wall.", "purple"),
    ("Cottage", "Small, characterful homes — often by the water.", "green"),
    ("Land", "Plots with or without planning permission.", "amber"),
    ("Commercial", "Shops, offices and mixed-use buildings.", "slate"),
];

/// name, title, email, phone, photo, bio, license, languages.
const AGENTS: &[(&str, &str, &str, &str, &str, &str, &str, &str)] = &[
    ("Claire Donovan", "Principal broker", "claire@example.com", "+1 207 555 0141", "1573496359142-b8d87734a5a2", "Claire founded Harbor & Pine after fifteen years selling homes on the Maine coast. She knows every street on the peninsula.", "ME-BR-90214", "English, French"),
    ("Marcus Webb", "Sales associate", "marcus@example.com", "+1 207 555 0187", "1560250097-0b93528c311a", "Marcus helps first-time buyers find their footing — and their first front door.", "ME-SA-77310", "English, Spanish"),
    ("Priya Nair", "Lettings manager", "priya@example.com", "+1 207 555 0122", "1580489944761-15a19d654956", "Priya looks after our rentals, from studio apartments to whole houses, and the people who live in them.", "ME-SA-80455", "English, Hindi"),
];

/// title, type, agent, purpose, market, price (whole dollars), period, prefix, beds, baths, half, area, lot, year,
/// neighborhood, street, lat, lng, features, photos, summary, description, featured.
type Sample = (
    &'static str,
    usize,
    usize,
    &'static str,
    &'static str,
    i64,
    &'static str,
    &'static str,
    i64,
    i64,
    i64,
    i64,
    i64,
    i64,
    &'static str,
    &'static str,
    f64,
    f64,
    &'static [&'static str],
    &'static [&'static str],
    &'static str,
    &'static str,
    bool,
);

const LISTINGS: &[Sample] = &[
    ("Shingle-style family home near the Eastern Promenade", 0, 0, "sale", "available", 895_000, "", "", 4, 2, 1, 2_640, 6_100, 1912,
     "Munjoy Hill", "41 Atlantic Street", 43.6667, -70.2459, &["fireplace", "hardwood_floors", "garden", "driveway", "sea_view", "central_heating"],
     &["1568605114967-8130f3a36994", "1484154218962-a197022b5858", "1505691938895-1758d7feb511", "1493809842364-78817add7ffb"],
     "A sunlit four-bedroom shingle house two blocks from the Prom, with a deep garden and harbor glimpses from the top floor.",
     "Built in 1912 and lovingly updated, this four-bedroom home keeps its original oak floors, two fireplaces and a wraparound porch.\n\nThe kitchen opens to a deep south-facing garden. Upstairs, the primary suite has a dressing room and a view over the rooftops to Casco Bay.\n\nOff-street parking for two cars and a short walk to the Eastern Promenade trail.", true),
    ("Modern waterfront condo with private terrace", 1, 1, "sale", "available", 675_000, "", "", 2, 2, 0, 1_320, 0, 2019,
     "Old Port", "200 Commercial Street, Unit 5B", 43.6556, -70.2533, &["elevator", "terrace", "waterfront", "air_conditioning", "gym", "concierge", "ev_charging"],
     &["1522708323590-d24dbb6b0267", "1502672260266-1c1ef2d93688", "1600607687939-ce8a6c25118c"],
     "Two bedrooms over the harbor in one of the Old Port's newest buildings, with a 300 sq ft terrace.",
     "Floor-to-ceiling windows look straight across the working waterfront. The open-plan living space flows onto a private terrace big enough for dinner for eight.\n\nThe building has a concierge, a gym and secure parking with EV charging.", true),
    ("Classic brick townhouse in the West End", 2, 0, "sale", "under_offer", 1_150_000, "", "Offers over", 3, 3, 1, 2_980, 1_800, 1868,
     "West End", "12 Bowdoin Street", 43.6503, -70.2711, &["fireplace", "hardwood_floors", "home_office", "garden", "central_heating", "storage"],
     &["1580587771525-78b9dba3b914", "1600585154340-be6161a56a0c", "1484154218962-a197022b5858"],
     "An 1868 brick townhouse on a quiet West End street, with tall windows, three fireplaces and a walled garden.",
     "Four floors of Victorian proportions: a double parlor with marble fireplaces, a modern kitchen opening to a walled garden, and a top-floor office under the eaves.", false),
    ("Harbor-view cottage on Peaks Island", 3, 1, "sale", "available", 489_000, "", "", 2, 1, 0, 980, 5_400, 1935,
     "Peaks Island", "8 Seashore Avenue", 43.6553, -70.1984, &["sea_view", "garden", "fireplace", "pets"],
     &["1449844908441-8829872d2607", "1505691938895-1758d7feb511"],
     "A shingled two-bedroom cottage a ten-minute ferry ride from downtown, with views across the bay.",
     "Island life without giving up the city. The cottage has a wood stove, a sleeping porch and a garden that runs down toward the shore.", false),
    ("Contemporary home with pool in Cape Elizabeth", 0, 0, "sale", "available", 1_495_000, "", "Guide price", 5, 4, 1, 4_200, 43_560, 2016,
     "Cape Elizabeth", "3 Lighthouse Lane", 43.5689, -70.2003, &["pool", "smart_home", "solar", "garage", "home_office", "air_conditioning", "gym", "open_plan"],
     &["1613490493576-7fde63acd811", "1600596542815-ffad4c1539a9", "1600607687939-ce8a6c25118c", "1493809842364-78817add7ffb"],
     "Five bedrooms on an acre of lawn and woodland, with a heated pool, solar roof and a three-car garage.",
     "Designed by a local architect for a family that cooks, works from home and swims every day of summer. Every room opens to the garden.", true),
    ("Renovated ranch close to schools", 0, 1, "sale", "sold", 425_000, "", "", 3, 2, 0, 1_560, 9_800, 1962,
     "Deering", "77 Forest Avenue", 43.6795, -70.2856, &["garage", "garden", "laundry", "central_heating"],
     &["1570129477492-45c003edd2be", "1484154218962-a197022b5858"],
     "Single-level living on a large lot, a short walk to two schools and the park.",
     "A thoughtful renovation with a new roof, kitchen and baths. Sold in nine days with several offers.", false),
    ("Building lot with ocean glimpses", 4, 0, "sale", "available", 210_000, "", "From", 0, 0, 0, 0, 21_780, 0,
     "Falmouth", "Lot 4, Shore Road", 43.7290, -70.2280, &["sea_view"],
     &["1500382017468-9049fed747ef"],
     "Half an acre of level, cleared land with town water and sewer at the street.",
     "Ready to build: survey, soil tests and a draft site plan are available on request.", false),
    ("Bright one-bedroom apartment off Congress Street", 1, 2, "rent", "available", 2_150, "month", "", 1, 1, 0, 680, 0, 1925,
     "Arts District", "540 Congress Street, Apt 3", 43.6570, -70.2618, &["hardwood_floors", "dishwasher", "laundry", "pets"],
     &["1502672260266-1c1ef2d93688", "1505691938895-1758d7feb511"],
     "A sunny one-bedroom in the Arts District with laundry in the building and cats welcome.",
     "High ceilings, big windows and original floors in a 1920s building above the galleries and cafés of Congress Street.", false),
    ("Furnished two-bedroom loft in the Old Port", 1, 2, "rent", "available", 3_400, "month", "", 2, 2, 0, 1_150, 0, 1890,
     "Old Port", "18 Exchange Street, Loft 4", 43.6578, -70.2545, &["furnished", "elevator", "air_conditioning", "open_plan", "city_view"],
     &["1493809842364-78817add7ffb", "1600607687939-ce8a6c25118c", "1522708323590-d24dbb6b0267"],
     "Exposed brick and beams in a converted warehouse, fully furnished and ready to move into.",
     "A two-bedroom loft with a chef's kitchen, two full baths and a lift to the door. Twelve-month lease; utilities extra.", true),
    ("Family house for rent with garden", 0, 2, "rent", "let", 3_900, "month", "", 4, 2, 1, 2_200, 7_200, 1950,
     "Back Cove", "9 Ocean Avenue", 43.6802, -70.2654, &["garden", "garage", "pets", "laundry"],
     &["1564013799919-ab600027ffc6"],
     "Four bedrooms near Back Cove with a fenced garden — let to a family this autumn.",
     "A roomy colonial with a big kitchen and a playroom in the finished basement.", false),
    ("Studio apartment for students", 1, 2, "rent", "available", 1_350, "month", "", 0, 1, 0, 420, 0, 1970,
     "Parkside", "101 Grant Street, Apt 2A", 43.6545, -70.2710, &["laundry", "storage"],
     &["1522708323590-d24dbb6b0267"],
     "A compact studio five minutes from the university, heat and hot water included.",
     "Simple, warm and close to everything. Available from the start of next month.", false),
    ("Corner retail unit on Fore Street", 5, 0, "rent", "under_offer", 4_800, "month", "", 0, 1, 0, 1_600, 0, 1880,
     "Old Port", "350 Fore Street", 43.6569, -70.2526, &["air_conditioning", "security", "wheelchair"],
     &["1441986300917-64674bd600d8"],
     "A double-fronted shop on the busiest corner of the Old Port, with storage below.",
     "Suits a café, gallery or boutique. Step-free entrance, new HVAC, three-phase power.", false),
];

pub(crate) async fn sample_load(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match seed_sample_properties(&state.db, &state.settings).await {
        Ok(Loaded { properties: 0, .. }) => flash_to(BASE, "ok", "The sample properties are already here."),
        Ok(l) => flash_to(
            BASE,
            "ok",
            &format!("Loaded {} sample properties and {} agents, and opened the catalogue.", l.properties, l.agents),
        ),
        Err(e) => {
            tracing::error!("properties: loading the sample failed: {}", e.message());
            flash_to(BASE, "error", "The sample could not be loaded.")
        }
    }
}

/// `vuuut seed-properties` and the Overview button: the sample agency, once.
pub async fn seed_sample_properties(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
) -> vuuut_core::Result<Loaded> {
    if repo::by_slug(db, "shingle-style-family-home-near-the-eastern-promenade").await.is_some() {
        return Ok(Loaded::default());
    }
    let mut type_ids = Vec::new();
    for (i, (name, desc, tint)) in TYPES.iter().enumerate() {
        let slug = vuuut_core::directory::slugify(name);
        let id = match repo::type_by_slug(db, &slug).await {
            Some(t) => t.id,
            None => repo::save_type(db, None, name, &slug, desc, "", tint, i as i64).await?,
        };
        type_ids.push(id);
    }
    let mut agent_ids = Vec::new();
    for (name, title, email, phone, photo, bio, license, languages) in AGENTS {
        let id = repo::save_agent(
            db,
            None,
            &rules::AgentInput {
                name: name.to_string(),
                slug: vuuut_core::directory::slugify(name),
                title: title.to_string(),
                agency: "Harbor & Pine Realty".into(),
                email: email.to_string(),
                phone: phone.to_string(),
                mobile: String::new(),
                photo: format!("{IMG}{photo}?w=400&h=400&q=80&auto=format&fit=crop&crop=faces"),
                bio: bio.to_string(),
                website: String::new(),
                license: license.to_string(),
                languages: languages.to_string(),
                status: "active".into(),
            },
        )
        .await?;
        agent_ids.push(id);
    }
    let today = Utc::now().date_naive();
    let mut made = 0;
    for (
        n,
        (
            title,
            ty,
            agent,
            purpose,
            market,
            price,
            period,
            prefix,
            beds,
            baths,
            half,
            area,
            lot,
            year,
            hood,
            street,
            lat,
            lng,
            feats,
            photos,
            summary,
            desc,
            featured,
        ),
    ) in LISTINGS.iter().enumerate()
    {
        let photo = |p: &str| format!("{IMG}{p}?w=1600&q=80&auto=format&fit=crop");
        let open_houses = if *market == "available" && n % 3 == 0 {
            vec![rules::OpenHouse {
                date: (today + Duration::days(4 + n as i64)).format("%Y-%m-%d").to_string(),
                start: "11:00".into(),
                end: "13:00".into(),
            }]
        } else {
            Vec::new()
        };
        let input = rules::PropertyInput {
            title: title.to_string(),
            slug: vuuut_core::directory::slugify(title),
            status: "published".into(),
            purpose: purpose.to_string(),
            market: market.to_string(),
            type_id: type_ids.get(*ty).cloned(),
            agent_id: agent_ids.get(*agent).cloned(),
            reference: format!("HP-{:04}", 1201 + n),
            price_cents: price * 100,
            price_poa: false,
            price_prefix: prefix.to_string(),
            rent_period: period.to_string(),
            deposit_cents: if *purpose == "rent" { price * 100 } else { 0 },
            service_charge_cents: 0,
            tax_cents: if *purpose == "sale" { price / 80 * 100 } else { 0 },
            summary: summary.to_string(),
            description: desc.to_string(),
            description_lexical: String::new(),
            description_html: String::new(),
            image: photos.first().map(|p| photo(p)).unwrap_or_default(),
            gallery: photos.iter().skip(1).map(|p| photo(p)).collect(),
            bedrooms: *beds,
            bathrooms: *baths,
            half_baths: *half,
            rooms: if *beds > 0 { beds + 3 } else { 0 },
            parking: if feats.contains(&"garage") || feats.contains(&"driveway") { 2 } else { 0 },
            area: *area,
            lot_area: *lot,
            year_built: *year,
            floors: if *ty == 2 {
                4
            } else if *ty == 0 {
                2
            } else {
                1
            },
            energy_rating: ["B", "C", "A", "D"][n % 4].to_string(),
            available_from: if *purpose == "rent" {
                (today + Duration::days(30)).format("%Y-%m-%d").to_string()
            } else {
                String::new()
            },
            address: street.to_string(),
            neighborhood: hood.to_string(),
            city: if ["Cape Elizabeth", "Falmouth"].contains(hood) { hood.to_string() } else { "Portland".into() },
            region: "ME".into(),
            postal_code: "04101".into(),
            country: "United States".into(),
            latitude: format!("{lat:.4}"),
            longitude: format!("{lng:.4}"),
            hide_address: false,
            features: feats.iter().map(|f| f.to_string()).collect(),
            extra_features: String::new(),
            floor_plans: if *featured {
                vec![rules::FloorPlan {
                    title: "Ground floor".into(),
                    image: photo("1600585154340-be6161a56a0c"),
                    size: rules::area_label(area / 2, rules::AreaUnit::SqFt),
                }]
            } else {
                Vec::new()
            },
            open_houses,
            video_url: String::new(),
            tour_url: if n == 0 { "https://my.matterport.com/show/?m=SxQL3iGyoDo".into() } else { String::new() },
            brochure_url: String::new(),
            featured: *featured,
            keywords: String::new(),
            seo_title: String::new(),
            seo_description: String::new(),
        };
        let id = repo::insert(db, &input).await?;
        repo::set_state(db, &id, Some("published"), Some(market)).await?;
        made += 1;
    }
    // A few enquiries on the newest listings.
    let today_s = today.format("%Y-%m-%d").to_string();
    let enquiries: &[(usize, &str, &str, &str, &str)] = &[
        (
            0,
            "viewing",
            "Jamie Foster",
            "jamie@example.com",
            "We're relocating from Boston in the spring — could we see the house on a Saturday?",
        ),
        (1, "info", "Dana Liu", "dana@example.com", "What are the monthly HOA fees, and is the parking space deeded?"),
        (
            8,
            "viewing",
            "Sam Ortiz",
            "sam@example.com",
            "Interested in the loft from January. Is a 6-month lease possible?",
        ),
        (
            4,
            "info",
            "Robin Adams",
            "robin@example.com",
            "Is the pool heated year-round, and how old is the solar system?",
        ),
    ];
    for (i, kind, name, email, message) in enquiries {
        let Some(p) = repo::by_slug(db, &vuuut_core::directory::slugify(LISTINGS[*i].0)).await else { continue };
        let e = rules::EnquiryInput {
            kind: kind.to_string(),
            name: name.to_string(),
            email: email.to_string(),
            phone: String::new(),
            message: message.to_string(),
            preferred_date: if *kind == "viewing" {
                (today + Duration::days(6)).format("%Y-%m-%d").to_string()
            } else {
                String::new()
            },
            preferred_time: if *kind == "viewing" { "morning".into() } else { String::new() },
        };
        let _ = &today_s;
        repo::insert_enquiry(db, Some(&p), p.agent_id.as_deref(), &e).await?;
    }
    settings
        .set_many(
            db,
            &[
                (rules::SETTING_ENABLED, serde_json::json!(true)),
                (rules::SETTING_TITLE, serde_json::json!("Homes for sale & rent")),
                (
                    rules::SETTING_INTRO,
                    serde_json::json!(
                        "Houses, apartments and land in Portland and along the Maine coast, from Harbor & Pine Realty."
                    ),
                ),
                (rules::SETTING_AREA_UNIT, serde_json::json!("sqft")),
            ],
        )
        .await?;
    Ok(Loaded { properties: made, agents: agent_ids.len() })
}
