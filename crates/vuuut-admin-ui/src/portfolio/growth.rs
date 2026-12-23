//! The independent consultant behind the Upturn theme's demo: Elena Marsh,
//! who works in SEO and growth. Her case studies carry their numbers as
//! results, and the row of numbers in each becomes a line chart
//! ([`rules::charts`]). Also the theme-demo tool key `growth-consultant`.
//!
//! The clients are made up.

use super::*;

const IMG: &str = "https://images.unsplash.com/photo-";

fn img(id: &str) -> String {
    format!("{IMG}{id}?w=2000&q=80&auto=format&fit=crop")
}

const CATS: &[(&str, &str, &str)] = &[
    ("SEO strategy", "blue", "Deciding which searches are worth winning, and in which order."),
    ("Content", "amber", "Pages that answer a question better than the ones that rank today."),
    ("Technical SEO", "green", "Making a website easy to crawl, fast to load and simple to maintain."),
    ("Growth experiments", "purple", "Small, measured changes that turn more visitors into customers."),
];

/// `(name, icon, summary, price from in cents, note, deliverables)`.
const SERVICES: &[(&str, &str, &str, i64, &str, &str)] = &[
    ("SEO audit and roadmap", "chart", "A full review of your website, your market and your competitors, with a plan for the next twelve months.", 480_000, "takes three weeks",
        "A technical review of the whole website\nKeyword research, sorted by value and effort\nA comparison with your four closest competitors\nA roadmap with owners and dates\nA workshop with your team"),
    ("Content strategy", "pen", "Topics, briefs and a routine that helps your writers publish pages people look for.", 350_000, "per month",
        "A topic plan for each quarter\nUp to eight detailed briefs a month\nEditing and feedback for your writers\nUpdates for older pages that lose traffic\nA monthly report on what each page brings in"),
    ("Technical SEO", "code", "Help for your developers with migrations, speed, structured data and large websites.", 420_000, "per project",
        "Clear tickets that developers can work with\nA plan for redirects before a move\nCore Web Vitals on every page type\nStructured data and internal links\nChecks before and after each release"),
    ("Growth advisory", "spark", "A regular partner for founders and marketing leads who decide where the next customers come from.", 290_000, "per month",
        "Two calls a month and answers in between\nA shared list of experiments\nSupport with hiring and agencies\nA dashboard with the five numbers that matter"),
];

/// `(name, industry)`.
const CLIENTS: &[(&str, &str)] = &[
    ("Orbita Payroll", "Software"),
    ("Fernmoor Home", "Online store"),
    ("Clinova Care", "Healthcare"),
    ("Tripleaf Travel", "Travel"),
    ("Deskwell", "Software"),
    ("Learnova", "Education"),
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
    cover: &'static str,
    /// The situation, the work, the result.
    story: [&'static [&'static str]; 3],
    steps: &'static [&'static str],
    results: &'static [(&'static str, &'static str)],
    featured: bool,
}

const CASES: &[Case] = &[
    Case { title: "Organic traffic grew twelvefold in one year", subtitle: "Payroll software for small companies", summary: "Orbita relied on paid ads for nine out of ten sign-ups. A plan built around real customer questions made search its largest channel.", client: 0, year: 2025, duration: "12 months", role: "SEO strategy, content", tools: "Search Console, GA4, Ahrefs, Looker Studio", cats: &[0, 1], services: &[0, 1], cover: "1460925895917-afdab827c52f",
        story: [&["Orbita sells payroll software to companies with up to fifty people. The product was good and the reviews were strong, but almost every new customer came from paid ads, and the price per click kept rising.", "The website had forty blog posts. Most of them answered questions that nobody searches for."],
            &["I spoke with the support team first. Their inbox showed what customers struggle with at the end of every month, and those questions became the plan."],
            &["Search brought in more trials than ads for the first time in September. The company has since cut its ad budget by a third and still grows."]],
        steps: &["Grouped 2,400 searches into 38 topics and ranked them by value.", "Replaced the forty posts with 38 guides, each with an example calculation.", "Added a free salary calculator, which now earns links by itself.", "Set up a monthly review, so that older guides stay correct."],
        results: &[("12k, 13k, 15k, 19k, 27k, 39k, 54k, 72k, 91k, 112k, 129k, 146k", "Visits from search per month; Jan 2025; Dec 2025"), ("+312%", "more trials from search"), ("−34%", "lower cost per new customer"), ("38", "guides published")], featured: true },
    Case { title: "Category pages that bring in twice the revenue", subtitle: "An online store for furniture and textiles", summary: "Fernmoor ranked for its own name and little else. Better category pages opened up the searches that lead to a sale.", client: 1, year: 2025, duration: "8 months", role: "SEO strategy, content", tools: "Screaming Frog, Search Console, GA4", cats: &[0, 1], services: &[0, 1], cover: "1555041469-a586c61ea9bc",
        story: [&["People rarely search for one particular sofa. They search for \u{201c}small corner sofa\u{201d} or \u{201c}linen bedding\u{201d}. Fernmoor had no pages for these searches, only filters that search engines could not read."],
            &["Together with the store team I decided which filters deserve a page of their own. We then wrote each page like a good shop assistant would explain it."],
            &["Revenue from search doubled in eight months. The team now adds new category pages on its own, with a short checklist."]],
        steps: &["Turned 64 useful filters into proper pages.", "Wrote short buying advice for each of them.", "Linked related categories to each other.", "Removed 9,000 empty pages from the index."],
        results: &[("$84k, $88k, $97k, $112k, $126k, $143k, $158k, $171k", "Revenue from search per month; Mar 2025; Oct 2025"), ("+104%", "more revenue from search"), ("64", "new category pages")], featured: true },
    Case { title: "A website move without losing traffic", subtitle: "A booking platform for walking holidays", summary: "Tripleaf joined three websites into one. Careful preparation kept every important ranking, and traffic grew within weeks.", client: 3, year: 2024, duration: "5 months", role: "Technical SEO", tools: "Screaming Frog, server logs, BigQuery", cats: &[2], services: &[2], cover: "1551632811-561732d1e306",
        story: [&["Tripleaf had bought two smaller companies and wanted to bring all trips to one address. An earlier move had cost the company a third of its visitors, so the team was careful this time."],
            &["We planned the move for ten weeks and carried it out in one night. Every old address had a tested destination before the first page went online."],
            &["Traffic dipped by four percent in the first week and passed the old level in the third. By the summer it was 58 percent higher."]],
        steps: &["Mapped 11,000 old addresses to new ones.", "Tested the redirects on a copy of the website.", "Watched the server logs every hour during the first two days.", "Corrected 41 pages that had been missed."],
        results: &[("212k, 208k, 219k, 236k, 261k, 290k, 318k, 335k", "Visits from search per month; Feb 2024; Sep 2024"), ("+58%", "more visits after seven months"), ("11,000", "redirects tested")], featured: true },
    Case { title: "More first appointments for nineteen clinics", subtitle: "Physiotherapy clinics in six cities", summary: "Clinova\u{2019}s clinics were hard to find in their own neighborhoods. Local pages and honest reviews changed that.", client: 2, year: 2024, duration: "9 months", role: "SEO strategy, local search", tools: "Google Business Profile, Search Console", cats: &[0], services: &[0], cover: "1576091160399-112ba8d25d1d",
        story: [&["Most patients choose a clinic close to home. When they searched, they found directories instead of Clinova, because all nineteen clinics shared a single page."],
            &["Each clinic received its own page with its therapists, opening hours and directions. The reception teams learned how to ask for a review without pressure."],
            &["Online bookings more than doubled. Eleven clinics now appear among the first three results in their area."]],
        steps: &["Built a page for each clinic and each treatment.", "Corrected addresses in 30 directories.", "Collected 1,900 new reviews.", "Added online booking to every page."],
        results: &[("410, 430, 480, 560, 640, 720, 810, 880, 940", "Online bookings per month; Jan 2024; Sep 2024"), ("+129%", "more online bookings"), ("11 of 19", "clinics in the top three")], featured: false },
    Case { title: "Twice as many visitors start a trial", subtitle: "Help desk software for small teams", summary: "Deskwell had enough visitors, but few of them signed up. Eighteen experiments showed what held them back.", client: 4, year: 2023, duration: "6 months", role: "Growth experiments", tools: "GA4, session recordings, SQL", cats: &[3], services: &[3], cover: "1551288049-bebda4e38f71",
        story: [&["Deskwell\u{2019}s traffic had grown for two years while the number of trials stayed the same. The team had many ideas and no way to choose between them."],
            &["We wrote down every idea, estimated its effect and tested the best one every week. Seven of eighteen experiments worked. We learned the most from two that did not."],
            &["The share of visitors who start a trial rose from 2.1 to 4.3 percent, with the same traffic and the same prices."]],
        steps: &["Shortened the sign-up form from nine fields to three.", "Moved prices to the first menu.", "Replaced the product tour with a two-minute video.", "Showed customer stories from the same industry."],
        results: &[("2.1%, 2.2%, 2.6%, 3.1%, 3.7%, 4.3%", "Visitors who start a trial; Apr 2023; Sep 2023"), ("18", "experiments in six months"), ("+$41k", "more revenue per month")], featured: false },
    Case { title: "A library that answers what students ask", subtitle: "Online courses in statistics and data", summary: "Learnova turned its lecture notes into a public library. It now brings in more students than any campaign before it.", client: 5, year: 2023, duration: "10 months", role: "Content strategy", tools: "Ahrefs, Search Console, Notion", cats: &[1], services: &[1], cover: "1434030216411-0b793f4b4173",
        story: [&["Learnova\u{2019}s teachers had written hundreds of pages of notes, but only paying students could read them. Meanwhile, the marketing team paid freelancers for articles that nobody shared."],
            &["We chose 120 notes that match real searches and published them for everyone, with exercises and a clear link to the right course."],
            &["The library reached 200,000 readers a month in less than a year. One in ninety of them books a course."]],
        steps: &["Matched the notes with 900 searches.", "Edited them with the teachers, two each day.", "Added an exercise to every page.", "Linked every page to one course."],
        results: &[("8k, 14k, 26k, 45k, 68k, 97k, 128k, 159k, 184k, 203k", "Readers per month; Mar 2023; Dec 2023"), ("2,250", "course bookings from the library"), ("120", "pages published")], featured: false },
];

/// `(kind, title, organisation, place, from, to, current, description)`.
const ENTRIES: &[(&str, &str, &str, &str, &str, &str, bool, &str)] = &[
    (
        "work",
        "Independent consultant",
        "Elena Marsh Consulting",
        "Portland, Oregon",
        "2020-03",
        "",
        true,
        "SEO and growth for software companies and online stores, usually with three clients at a time.",
    ),
    (
        "work",
        "Head of Growth",
        "Brackwell Software",
        "Portland, Oregon",
        "2017-06",
        "2020-02",
        false,
        "Led a team of six. Search grew from the fourth to the first channel for new customers.",
    ),
    (
        "work",
        "SEO Manager",
        "Northaven Outdoor",
        "Seattle, Washington",
        "2014-09",
        "2017-05",
        false,
        "Responsible for organic search in three countries and a store with 40,000 products.",
    ),
    (
        "work",
        "Content Editor",
        "The Weekly Ledger",
        "Seattle, Washington",
        "2012-01",
        "2014-08",
        false,
        "Edited guides on personal finance and learned to write for readers first.",
    ),
    ("education", "B.A. in Journalism", "University of Oregon", "Eugene, Oregon", "2008", "2011", false, ""),
    ("talk", "What to measure when search changes", "Search Forward", "Chicago", "2026-05", "", false, ""),
    ("talk", "Content your support team can write", "Growth Summit", "Austin", "2025-10", "", false, ""),
    ("talk", "Moving a large website in one night", "Technical SEO Day", "Berlin", "2024-11", "", false, ""),
];

const SKILLS: &[(&str, &str, i64)] = &[
    ("Keyword research", "Search", 5),
    ("Technical audits", "Search", 5),
    ("Website migrations", "Search", 4),
    ("Content strategy", "Content", 5),
    ("Editing", "Content", 5),
    ("Experiments", "Growth", 4),
    ("Analytics and SQL", "Growth", 4),
];

/// Also the theme-demo tool key `growth-consultant`. Leaves a portfolio that
/// already has projects alone.
pub async fn seed_growth_consultant(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
) -> vuuut_core::Result<usize> {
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
        services.push(
            repo::save_service(
                db,
                None,
                &rules::ServiceInput {
                    name: n.to_string(),
                    slug: String::new(),
                    summary: sum.to_string(),
                    description: "We start with a free call of thirty minutes. If I am not the right person, I will tell you and suggest someone who is.\n\nYou work with me directly, from the first call to the last report. I explain every recommendation in plain words, so that your team can continue without me.\n\nYou receive a fixed price before we begin.".into(),
                    icon: icon.to_string(),
                    price_from: *price,
                    price_note: note.to_string(),
                    deliverables: del.lines().map(str::to_string).collect(),
                    status: "active".into(),
                    featured: true,
                    sort_order: i as i64,
                    ..Default::default()
                },
            )
            .await?,
        );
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
    let mut ids = Vec::new();
    for (i, c) in CASES.iter().enumerate() {
        let p = |ps: &[&str]| ps.iter().map(|b| format!("<p>{}</p>", esc(b))).collect::<String>();
        let steps = c.steps.iter().map(|s| format!("<li>{}</li>", esc(s))).collect::<String>();
        let [before, work, after] = c.story;
        let body_html = format!(
            r#"<h2 id="the-situation">The situation</h2>{}<h2 id="what-i-did">What I did</h2>{}<ul>{steps}</ul><h2 id="the-result">The result</h2>{}"#,
            p(before),
            p(work),
            p(after)
        );
        let input = rules::ProjectInput {
            title: c.title.into(),
            subtitle: c.subtitle.into(),
            summary: c.summary.into(),
            body: c.story.concat().join("\n\n"),
            body_html,
            cover: img(c.cover),
            client_id: clients.get(c.client).cloned(),
            client_name: CLIENTS.get(c.client).map(|x| x.0.to_string()).unwrap_or_default(),
            year: c.year,
            duration: c.duration.into(),
            role: c.role.into(),
            industry: CLIENTS.get(c.client).map(|x| x.1.to_string()).unwrap_or_default(),
            tools: rules::list(c.tools, 30, 40),
            metrics: c
                .results
                .iter()
                .map(|(v, l)| rules::Metric { value: v.to_string(), label: l.to_string() })
                .collect(),
            category_ids: c.cats.iter().filter_map(|x| cats.get(*x).cloned()).collect(),
            service_ids: c.services.iter().filter_map(|x| services.get(*x).cloned()).collect(),
            layout: "case_study".into(),
            featured: c.featured,
            status: "published".into(),
            sort_order: i as i64,
            ..Default::default()
        };
        let id = repo::save_project(db, None, &input).await?;
        let _ = sqlx::query("UPDATE portfolio_projects SET views = ? WHERE id = ?")
            .bind(((CASES.len() - i) * 118 + 47) as i64)
            .bind(&id)
            .execute(db)
            .await;
        ids.push(id);
    }
    for (i, (q, a, r, client, photo)) in [
        ("Elena asked better questions than any agency we had worked with. Half a year later, search was our largest source of new customers.", "Marcus Bell", "Head of Marketing", 0usize, "1472099645785-5658abf4ff4e"),
        ("She explained every step so clearly that our own team now does most of the work. That was exactly what we wanted.", "Priya Nair", "Managing Director", 1, "1534528741775-53994a69daeb"),
        ("We were nervous about the move. Elena prepared it so well that the night itself was almost uneventful.", "Tom Becker", "Chief Technology Officer", 3, "1507003211169-0a1dd7228f2d"),
    ]
    .iter()
    .enumerate()
    {
        let project = CASES.iter().position(|c| c.client == *client).and_then(|n| ids.get(n));
        let tid = repo::save_testimonial(
            db,
            None,
            &rules::TestimonialInput {
                quote: q.to_string(),
                author: a.to_string(),
                role: r.to_string(),
                company: CLIENTS[*client].0.to_string(),
                photo: format!("{IMG}{photo}?w=200&h=200&fit=crop&crop=faces"),
                rating: 5,
                project_id: project.cloned(),
                featured: true,
                sort_order: i as i64,
            },
        )
        .await?;
        if let Some(pid) = project {
            let _ = sqlx::query("UPDATE portfolio_projects SET testimonial_id = ? WHERE id = ?")
                .bind(&tid)
                .bind(pid)
                .execute(db)
                .await;
        }
    }
    for (kind, title, org, place, from, to, current, text) in ENTRIES {
        let input = rules::EntryInput {
            kind: kind.to_string(),
            title: title.to_string(),
            organisation: org.to_string(),
            location: place.to_string(),
            start: from.to_string(),
            end: to.to_string(),
            current: *current,
            description: text.to_string(),
            ..Default::default()
        };
        repo::save_entry(db, None, &input).await?;
    }
    for (i, (n, g, level)) in SKILLS.iter().enumerate() {
        let input =
            rules::SkillInput { name: n.to_string(), group: g.to_string(), level: *level, sort_order: i as i64 };
        repo::save_skill(db, None, &input).await?;
    }
    for (n, e, co, budget, msg, svc, status) in [
        (
            "Hannah Cole",
            "hannah.cole@example.com",
            "Maplewell Insurance",
            "$5k – $15k",
            "We are moving to a new website in spring and would like help with the preparation. Do you have time in February?",
            2usize,
            "new",
        ),
        (
            "Omar Haddad",
            "omar.haddad@example.com",
            "Stackyard",
            "$15k – $50k",
            "Our traffic has been flat for a year. We would like an audit first and then see how to continue.",
            0,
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
                (rules::SETTING_MODE, serde_json::json!("personal")),
                (rules::SETTING_TITLE, serde_json::json!("Case studies")),
                (rules::SETTING_NAME, serde_json::json!("Elena Marsh")),
                (rules::SETTING_HEADLINE, serde_json::json!("I help companies grow through search")),
                (rules::SETTING_INTRO, serde_json::json!("I am an independent SEO and growth consultant. I work with software companies and online stores that want more customers without buying more ads.")),
                (rules::SETTING_ABOUT, serde_json::json!("I started as an editor at a newspaper, where I learned to answer the question a reader really has. That is still the best description of good SEO I know.\n\nSince then I have worked inside companies for eight years, first with a store that sells outdoor equipment and later as Head of Growth at a software company. I know what it is like to defend a budget, to wait for developers and to explain a drop in traffic on a Monday morning.\n\nSince 2020 I have worked for myself, with a small number of clients at a time. You always work with me, and never with a junior you have not met.")),
                (rules::SETTING_PORTRAIT, serde_json::json!(format!("{IMG}1758599543125-0a927f1d7a3b?w=2000&q=80&auto=format&fit=crop"))),
                (rules::SETTING_LOCATION, serde_json::json!("Portland, Oregon")),
                (rules::SETTING_FOUNDED, serde_json::json!("2012")),
                (rules::SETTING_EMAIL, serde_json::json!("hello@example.com")),
                (rules::SETTING_AVAILABILITY, serde_json::json!("available")),
                (rules::SETTING_AVAILABILITY_NOTE, serde_json::json!("I have room for one new client from March")),
                (rules::SETTING_SOCIALS, serde_json::json!(rules::socials_json(&[("linkedin".to_string(), "https://linkedin.com/".to_string()), ("x".to_string(), "https://x.com/".to_string()), ("youtube".to_string(), "https://youtube.com/".to_string())]))),
                (rules::SETTING_ENQUIRIES, serde_json::json!(true)),
                (rules::SETTING_BUDGETS, serde_json::json!("Under $5k\n$5k – $15k\n$15k – $50k\nNot sure yet")),
            ],
        )
        .await?;
    Ok(CASES.len())
}
