//! The agency behind the Inroads theme's demo: Wexmoor, who work in SEO,
//! growth and marketing. Seven case studies, six services, a team, clients and
//! what they say. Also the theme-demo tool key `growth-agency`.
//!
//! Conventions the theme reads: a category has the same name as the service it
//! belongs to, so the services section can show a result under each; the three
//! featured projects fill the results wall; a result that is a row of numbers
//! becomes a chart ([`rules::charts`]).
//!
//! The agency, its clients and their numbers are made up.

use super::*;

const IMG: &str = "https://images.unsplash.com/photo-";

fn img(id: &str) -> String {
    format!("{IMG}{id}?w=2000&q=80&auto=format&fit=crop")
}

fn face(id: &str) -> String {
    format!("{IMG}{id}?w=800&h=1000&q=80&auto=format&fit=crop&crop=top")
}

/// `(name, icon, summary, price from in cents, note, deliverables)`. The
/// categories carry the same names and summaries.
const SERVICES: &[(&str, &str, &str, i64, &str, &str)] = &[
    ("SEO", "chart", "We find the searches that lead to customers and make your website the best answer to them.", 450_000, "per month",
        "A technical review of your website\nKeyword research, sorted by value\nNew and improved pages every month\nLinks from relevant websites\nA monthly report in plain words"),
    ("Content marketing", "pen", "Guides, comparisons and stories that answer your customers\u{2019} questions and lead to your product.", 380_000, "per month",
        "A topic plan for each quarter\nFour to eight finished articles a month\nInterviews with your own experts\nUpdates for older articles\nDistribution by email and social media"),
    ("Paid media", "megaphone", "Search and social campaigns with a clear target for what a new customer may cost.", 350_000, "per month, plus ad budget",
        "Campaigns on Google, Meta and LinkedIn\nNew ads tested every two weeks\nLanding pages that match each ad\nA weekly check of budget and results\nFull access to your own accounts"),
    ("Email marketing", "spark", "Welcome series, reminders and newsletters that turn first orders into regular customers.", 280_000, "per month",
        "A review of your current emails\nAutomatic series for each customer group\nTwo newsletters a month\nDesign, writing and testing\nA clean and healthy contact list"),
    ("Conversion optimization", "brush", "Tests and better pages that help more of your visitors buy, book or sign up.", 420_000, "per month",
        "A study of how visitors use your website\nA list of tests, sorted by effect\nDesign and development of each test\nClear results after every test\nWinning versions built into your website"),
    ("Analytics", "code", "Reliable numbers and simple dashboards that show which marketing pays for itself.", 650_000, "per project",
        "A measurement plan for your business\nCorrect tracking on website and app\nOne dashboard for the whole team\nPrivacy settings that respect the law\nTraining for everyone who uses the numbers"),
];

/// `(name, industry, logo in the Inroads theme)`.
const CLIENTS: &[(&str, &str, &str)] = &[
    ("Altermoor", "Outdoor clothing", "altermoor"),
    ("Solvane", "Skincare", "solvane"),
    ("Tornelle", "Coffee", "tornelle"),
    ("Hotel Marivelle", "Hotels", "marivelle"),
    ("Fennick", "Software", "fennick"),
    ("Roadley", "Electric bikes", "roadley"),
    ("Greenhollow", "Plants and garden", "greenhollow"),
];

/// `(name, role, photo, bio)`.
const TEAM: &[(&str, &str, &str, &str)] = &[
    ("Hanna Lindqvist", "Founder and managing director", "1790575187910-20b6dd3d3ee5", "Hanna founded Wexmoor in 2017 after eight years as head of marketing at two online stores. She leads the strategy for every new client."),
    ("Daniel Cho", "Head of SEO", "1790575547092-72c0416fdfc7", "Daniel has worked in search for eleven years, first at a news website and later at a software company. He leads our work on SEO and content."),
    ("Martin Weiss", "Head of analytics", "1790575169060-aeae367a83bb", "Martin is a statistician. He makes sure that the numbers in our reports are correct and that everyone can understand them."),
    ("Amir Rahimi", "Head of paid media", "1790575169259-4d47793c31b7", "Amir plans and runs campaigns on search and social media. Before he joined us, he managed the advertising of a travel company."),
];

struct Case {
    title: &'static str,
    summary: &'static str,
    client: usize,
    year: i64,
    duration: &'static str,
    role: &'static str,
    tools: &'static str,
    /// Index into [`SERVICES`]: its category and first service.
    service: usize,
    also: &'static [usize],
    team: &'static [usize],
    cover: &'static str,
    accent: &'static str,
    /// The situation, the work, the result.
    story: [&'static [&'static str]; 3],
    steps: &'static [&'static str],
    results: &'static [(&'static str, &'static str)],
    featured: bool,
}

const CASES: &[Case] = &[
    Case { title: "Search became the largest sales channel for an outdoor brand", summary: "Altermoor made jackets that people loved but could not find. Better category pages and buying guides changed that within a year.", client: 0, year: 2026, duration: "12 months", role: "SEO, content", tools: "Search Console, Ahrefs, Screaming Frog", service: 0, also: &[1], team: &[1, 0], cover: "1602225729120-de2ad1402c8d", accent: "#bcdcf0",
        story: [&["Altermoor makes jackets and trousers for hiking. Its customers were loyal, but almost all of them came through ads or stores. In search, the brand appeared for its own name and little else.", "The website had 60 category pages without any text and a blog that had not been updated for two years."],
            &["We started with the questions that customers ask in the stores. They became the plan for new category pages and buying guides. Altermoor\u{2019}s product team checked every text before it went online."],
            &["Visits from search grew from 38,000 to 168,000 a month. Since August, search has brought in more revenue than any other channel."]],
        steps: &["Rewrote 60 category pages and added 24 new ones.", "Published 32 buying guides together with the product team.", "Repaired 1,900 broken links and slow pages.", "Won links from 85 outdoor magazines and clubs."],
        results: &[("38k, 39k, 43k, 51k, 64k, 78k, 90k, 108k, 124k, 139k, 151k, 168k", "Visits from search per month; Nov 2025; Oct 2026"), ("+164%", "more revenue from search"), ("84", "category pages"), ("85", "new linking websites")], featured: true },
    Case { title: "Three times the return from the same ad budget", summary: "Solvane spent more on ads every month and earned less. A simpler account and better ads turned the numbers around.", client: 1, year: 2026, duration: "6 months", role: "Paid media, landing pages", tools: "Google Ads, Meta Ads, GA4", service: 2, also: &[4], team: &[3, 2], cover: "1676570092589-a6c09ecbb373", accent: "#f6bcc4",
        story: [&["Solvane sells skincare in its own online store. The company had 140 active campaigns, and many of them competed with each other. The cost of a new customer had doubled in a year."],
            &["We reduced the account to twelve campaigns with one target each. Then we tested new ads every two weeks. Short videos by real customers worked best, so we made more of them."],
            &["Every dollar spent on ads now brings in $4.80 in revenue. In March it was $1.50. Solvane has used the additional profit to enter two new countries."]],
        steps: &["Reduced 140 campaigns to twelve.", "Tested 46 ads in six months.", "Built a landing page for each product group.", "Set a fixed limit for the cost of a new customer."],
        results: &[("$1.50, $1.70, $2.40, $3.10, $4.00, $4.80", "Revenue per dollar spent; Mar 2026; Aug 2026"), ("3.2x", "return on ad spend"), ("\u{2212}41%", "lower cost per new customer"), ("46", "ads tested")], featured: true },
    Case { title: "A coffee roaster earns a third of its revenue by email", summary: "Most of Tornelle\u{2019}s customers ordered once and never returned. Five automatic email series brought them back.", client: 2, year: 2026, duration: "8 months", role: "Email marketing", tools: "Klaviyo, Shopify, Figma", service: 3, also: &[], team: &[0, 2], cover: "1695245503558-5cdb37f49092", accent: "#f0b45a",
        story: [&["Tornelle roasts coffee and sells it online. Seven out of ten customers ordered only once. The company sent one newsletter a month to everyone, with the same offer."],
            &["We looked at how long a bag of coffee lasts and planned the emails around it. New customers receive brewing tips first, and a reminder shortly before their coffee runs out."],
            &["Email now brings in 34 percent of all revenue. More than half of new customers place a second order within two months."]],
        steps: &["Built five series for new, regular and former customers.", "Wrote and designed 28 emails.", "Removed 19,000 addresses that never opened an email.", "Added a simple way to change the delivery date."],
        results: &[("6%, 9%, 14%, 19%, 24%, 28%, 31%, 34%", "Share of revenue from email; Jan 2026; Aug 2026"), ("34%", "of revenue from email"), ("+72%", "more second orders"), ("28", "new emails")], featured: true },
    Case { title: "Hotel guests book directly again", summary: "Booking websites kept a share of almost every stay at Hotel Marivelle. A better booking page won many of these guests back.", client: 3, year: 2025, duration: "7 months", role: "Conversion optimization, design", tools: "Hotjar, GA4, Figma", service: 4, also: &[2], team: &[0, 3], cover: "1544097935-e6d136448533", accent: "#1d4a3c",
        story: [&["Hotel Marivelle has five houses by the sea. Many guests looked at the hotel\u{2019}s own website first and then booked somewhere else, because prices were hard to find and the form had fourteen fields."],
            &["We watched recordings of 400 visits and spoke with the reception team. Then we tested one change at a time, beginning with the steps where most visitors gave up."],
            &["Direct bookings rose by 58 percent in seven months. The hotel saves about $26,000 a month in commission."]],
        steps: &["Reduced the booking form from fourteen fields to six.", "Showed the full price from the first step.", "Added a calendar with prices for each night.", "Ran 16 tests, nine of them successful."],
        results: &[("310, 324, 352, 391, 428, 466, 490", "Direct bookings per month; Apr 2025; Oct 2025"), ("+58%", "more direct bookings"), ("$26k", "saved in commission per month"), ("16", "tests")], featured: false },
    Case { title: "Articles that bring 900 new trials a month", summary: "Fennick wrote about everything except the work of its customers. A smaller and better library now brings in trials every day.", client: 4, year: 2025, duration: "10 months", role: "Content marketing, SEO", tools: "Ahrefs, Notion, Search Console", service: 1, also: &[0], team: &[1], cover: "1753164597612-5e71b83fda91", accent: "#2f56c8",
        story: [&["Fennick makes invoicing software for small companies. The marketing team published three articles a week, but few readers ever tried the product."],
            &["We interviewed twenty customers and listed the tasks they struggle with: late payments, taxes, quotes. Every article now solves one of these tasks and shows how it is done in Fennick."],
            &["The library brings in 900 trials a month, three times as many as before, with half the number of articles."]],
        steps: &["Removed 210 articles without readers.", "Published 48 practical guides.", "Added free templates for invoices and quotes.", "Trained two writers at Fennick."],
        results: &[("290, 310, 340, 390, 460, 540, 630, 730, 820, 900", "New trials from articles per month; Jan 2025; Oct 2025"), ("+210%", "more trials from articles"), ("48", "practical guides"), ("6", "free templates")], featured: false },
    Case { title: "One dashboard that shows which marketing pays", summary: "Every channel claimed the same sales. With correct tracking, Roadley cut its cost per sale by a quarter.", client: 5, year: 2025, duration: "4 months", role: "Analytics, media planning", tools: "GA4, BigQuery, Looker Studio", service: 5, also: &[2], team: &[2, 3], cover: "1633656238444-55f111de0757", accent: "#cfe07a",
        story: [&["Roadley sells electric bikes online and in eleven stores. When we added up the reports of all channels, they claimed 60 percent more sales than there really were."],
            &["We set up new tracking and connected it with the sales in the stores. Then we built one dashboard with the seven numbers that the team needs every Monday."],
            &["Two channels turned out to bring in almost nothing. Roadley moved that budget and now pays 27 percent less for each sale."]],
        steps: &["Defined every number together with the finance team.", "Connected the website, eleven stores and four ad platforms.", "Replaced 23 reports with one dashboard.", "Trained 14 people to use it."],
        results: &[("$186, $181, $172, $158, $149, $141, $136", "Advertising cost per sale; Jun 2025; Dec 2025"), ("\u{2212}27%", "lower cost per sale"), ("1", "dashboard instead of 23 reports"), ("11", "stores connected")], featured: false },
    Case { title: "A plant shop that grows through local search", summary: "Greenhollow opened six stores in two years, but nobody found them online. Now each store is easy to find in its own city.", client: 6, year: 2024, duration: "9 months", role: "SEO, local search", tools: "Google Business Profile, Search Console", service: 0, also: &[], team: &[1], cover: "1592150621744-aca64f48394a", accent: "#a9d3b2",
        story: [&["Greenhollow sells houseplants in six cities. All stores shared one page with a list of addresses, and most profiles on Google showed old opening hours."],
            &["We gave every store its own page with its team, its plants and the way there. The store teams now collect reviews and upload new photos every week."],
            &["Four times as many people ask for directions to a store. All six stores appear among the first three results in their city."]],
        steps: &["Built a page for each store.", "Corrected 140 entries in maps and directories.", "Collected 2,300 reviews.", "Published care guides for the 50 most popular plants."],
        results: &[("1.1k, 1.3k, 1.7k, 2.2k, 2.8k, 3.3k, 3.9k, 4.3k, 4.6k", "Requests for directions per month; Feb 2024; Oct 2024"), ("+88%", "more visits to the stores"), ("6 of 6", "stores in the top three"), ("2,300", "reviews")], featured: false },
];

/// Also the theme-demo tool key `growth-agency`. Leaves a portfolio that
/// already has projects alone.
pub async fn seed_growth_agency(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    let (existing, _) = repo::projects(db, &repo::ProjectQuery { limit: 1, ..Default::default() }).await;
    if !existing.is_empty() {
        return Ok(0);
    }
    let (mut cats, mut services) = (Vec::new(), Vec::new());
    for (i, (n, icon, sum, price, note, del)) in SERVICES.iter().enumerate() {
        cats.push(repo::save_category(db, None, n, &vuuut_core::directory::slugify(n), sum, "purple", i as i64).await?);
        let input = rules::ServiceInput {
            name: n.to_string(),
            slug: String::new(),
            summary: sum.to_string(),
            description: "We begin with a free call of thirty minutes. If we are not the right agency for the task, we will tell you.\n\nIn the first month we study your business, your market and your numbers. You receive a plan with clear targets, and we agree on it together before the work begins.\n\nOne specialist is responsible for your project and is your contact from the first day to the last. You see the results once a month, and you can cancel at the end of any month.".into(),
            icon: icon.to_string(),
            price_from: *price,
            price_note: note.to_string(),
            deliverables: del.lines().map(str::to_string).collect(),
            status: "active".into(),
            featured: true,
            sort_order: i as i64,
            ..Default::default()
        };
        services.push(repo::save_service(db, None, &input).await?);
    }
    // The logos are files of the Inroads theme. With another theme, the names
    // are shown.
    let themed = settings.get("active_theme").and_then(|v| v.as_str().map(|t| t == "inroads")).unwrap_or(false);
    let mut clients = Vec::new();
    for (i, (n, ind, logo)) in CLIENTS.iter().enumerate() {
        let input = rules::ClientInput {
            name: n.to_string(),
            logo: if themed { format!("/assets/images/clients/{logo}.svg") } else { String::new() },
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
            photo: face(photo),
            links: vec!["https://www.linkedin.com/".to_string()],
            status: "active".into(),
            sort_order: i as i64,
            ..Default::default()
        };
        repo::save_member(db, None, &input).await?;
    }
    let mut ids = Vec::new();
    for (i, c) in CASES.iter().enumerate() {
        let p = |ps: &[&str]| ps.iter().map(|b| format!("<p>{}</p>", esc(b))).collect::<String>();
        let steps = c.steps.iter().map(|s| format!("<li>{}</li>", esc(s))).collect::<String>();
        let [before, work, after] = c.story;
        let input = rules::ProjectInput {
            title: c.title.into(),
            summary: c.summary.into(),
            body: c.story.concat().join("\n\n"),
            body_html: format!(
                r#"<h2 id="the-situation">The situation</h2>{}<h2 id="what-we-did">What we did</h2>{}<ul>{steps}</ul><h2 id="the-result">The result</h2>{}"#,
                p(before),
                p(work),
                p(after)
            ),
            cover: img(c.cover),
            client_id: clients.get(c.client).cloned(),
            client_name: CLIENTS[c.client].0.to_string(),
            year: c.year,
            duration: c.duration.into(),
            role: c.role.into(),
            industry: CLIENTS[c.client].1.to_string(),
            tools: rules::list(c.tools, 30, 40),
            metrics: c
                .results
                .iter()
                .map(|(v, l)| rules::Metric { value: v.to_string(), label: l.to_string() })
                .collect(),
            credits: c
                .team
                .iter()
                .filter_map(|t| TEAM.get(*t))
                .map(|(n, r, ..)| rules::Credit { name: n.to_string(), role: r.to_string(), url: String::new() })
                .collect(),
            category_ids: cats.get(c.service).cloned().into_iter().collect(),
            service_ids: std::iter::once(&c.service).chain(c.also).filter_map(|x| services.get(*x).cloned()).collect(),
            accent: c.accent.into(),
            layout: "case_study".into(),
            featured: c.featured,
            status: "published".into(),
            sort_order: i as i64,
            ..Default::default()
        };
        let id = repo::save_project(db, None, &input).await?;
        let _ = sqlx::query("UPDATE portfolio_projects SET views = ? WHERE id = ?")
            .bind(((CASES.len() - i) * 134 + 52) as i64)
            .bind(&id)
            .execute(db)
            .await;
        ids.push(id);
    }
    for (i, (q, a, r, case, photo)) in [
        ("Wexmoor knows our numbers as well as we do. For the first time, we can see what our marketing brings in, and it is more than we had hoped.", "Laura Bennett", "Marketing Director", 0usize, "1494790108377-be9c29b29330"),
        ("They told us what to stop before they told us what to start. That alone paid for the first six months.", "Nadia Farouk", "Founder", 1, "1534528741775-53994a69daeb"),
        ("Every report is one page long and answers our questions. We have never worked with an agency that explains things so clearly.", "Peter Olsen", "Chief Executive", 2, "1500648767791-00dcc994a43e"),
    ]
    .iter()
    .enumerate()
    {
        let input = rules::TestimonialInput {
            quote: q.to_string(),
            author: a.to_string(),
            role: r.to_string(),
            company: CLIENTS[CASES[*case].client].0.to_string(),
            photo: format!("{IMG}{photo}?w=300&h=300&fit=crop&crop=faces"),
            rating: 5,
            project_id: ids.get(*case).cloned(),
            featured: true,
            sort_order: i as i64,
        };
        let tid = repo::save_testimonial(db, None, &input).await?;
        let _ = sqlx::query("UPDATE portfolio_projects SET testimonial_id = ? WHERE id = ?")
            .bind(&tid)
            .bind(&ids[*case])
            .execute(db)
            .await;
    }
    for (kind, title, org, from) in [
        ("award", "Best SEO campaign of the year", "Search Growth Awards", "2026"),
        ("award", "Agency of the year, up to 25 people", "Midwest Marketing Awards", "2025"),
        ("talk", "How to measure what search brings in", "Growth Forum Chicago", "2026-05"),
        ("press", "Small agencies with strong results", "Marketing Monthly", "2025"),
    ] {
        let input = rules::EntryInput {
            kind: kind.into(),
            title: title.into(),
            organisation: org.into(),
            start: from.into(),
            ..Default::default()
        };
        repo::save_entry(db, None, &input).await?;
    }
    for (n, e, co, budget, msg, svc, status) in [
        (
            "Grace Whitman",
            "grace.whitman@example.com",
            "Whitman Kitchens",
            "$5k \u{2013} $10k a month",
            "We sell kitchen tools online and would like to depend less on ads. Could we talk about SEO next week?",
            0usize,
            "new",
        ),
        (
            "Luis Ortega",
            "luis.ortega@example.com",
            "Ortega Travel",
            "Up to $5k a month",
            "Our reports show different numbers for the same campaign. We need help with our tracking.",
            5,
            "replied",
        ),
    ] {
        let input = rules::EnquiryInput {
            name: n.into(),
            email: e.into(),
            company: co.into(),
            budget: budget.into(),
            message: msg.into(),
            services: vec![SERVICES[svc].0.to_string()],
            ..Default::default()
        };
        let id = repo::insert_enquiry(db, &input).await?;
        repo::update_enquiry(db, &id, status, "").await?;
    }
    settings
        .set_many(
            db,
            &[
                (rules::SETTING_ENABLED, serde_json::json!(true)),
                (rules::SETTING_MODE, serde_json::json!("studio")),
                (rules::SETTING_TITLE, serde_json::json!("Case studies")),
                (rules::SETTING_NAME, serde_json::json!("Wexmoor")),
                (rules::SETTING_HEADLINE, serde_json::json!("SEO, growth and marketing with results you can measure")),
                (rules::SETTING_INTRO, serde_json::json!("Wexmoor is an agency of twelve specialists. We help online stores, software companies and local businesses win more customers.")),
                (rules::SETTING_ABOUT, serde_json::json!("Wexmoor was founded in Minneapolis in 2017. Today we are twelve people who work in search, content, advertising, email, design and analytics.\n\nWe keep the agency small on purpose. Each of us looks after three or four clients, so we have time to understand your business and your customers.\n\nWe agree on a target before we begin, and we report on it every month. If something does not work, we say so and suggest what to do instead. Most of our clients have worked with us for more than three years.")),
                (rules::SETTING_PORTRAIT, serde_json::json!(img("1758873268695-1b55590e507a"))),
                (rules::SETTING_LOCATION, serde_json::json!("Minneapolis, Minnesota")),
                (rules::SETTING_FOUNDED, serde_json::json!("2017")),
                (rules::SETTING_EMAIL, serde_json::json!("hello@example.com")),
                (rules::SETTING_PHONE, serde_json::json!("(612) 555-0148")),
                (rules::SETTING_AVAILABILITY, serde_json::json!("available")),
                (rules::SETTING_AVAILABILITY_NOTE, serde_json::json!("We can start two new projects in February")),
                (rules::SETTING_SOCIALS, serde_json::json!(rules::socials_json(&[("linkedin".to_string(), "https://linkedin.com/".to_string()), ("youtube".to_string(), "https://youtube.com/".to_string())]))),
                (rules::SETTING_ENQUIRIES, serde_json::json!(true)),
                (rules::SETTING_BUDGETS, serde_json::json!("Up to $5k a month\n$5k \u{2013} $10k a month\nMore than $10k a month\nNot sure yet")),
            ],
        )
        .await?;
    Ok(CASES.len())
}
