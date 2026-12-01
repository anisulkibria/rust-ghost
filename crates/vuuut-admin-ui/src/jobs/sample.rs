//! "Load sample jobs": a made-up board — six categories, six companies and
//! fourteen jobs across full-time, part-time, contract and internship work,
//! on-site, hybrid and remote, with salaries, skills, benefits and
//! screening questions (two featured, one filled, one waiting for review),
//! plus a handful of applications at different stages — so the board, the
//! pipeline and every admin screen can be seen working. Every address is at
//! `example.com` and nobody is ever emailed.

use super::*;

/// What the loader made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Loaded {
    pub jobs: usize,
    pub companies: usize,
}

/// name, description, tint.
const CATEGORIES: &[(&str, &str, &str)] = &[
    ("Engineering", "Software, data and infrastructure roles.", "blue"),
    ("Design", "Product, brand and UX design.", "purple"),
    ("Marketing", "Content, growth, brand and communications.", "pink"),
    ("Sales", "Account executives, partnerships and business development.", "amber"),
    ("Customer support", "Helping customers succeed, by chat, email and phone.", "teal"),
    ("Operations", "Logistics, finance, people and running the place.", "slate"),
];

/// name, tagline, industry, size, location, website, description.
const COMPANIES: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    ("Lumen Health", "Making clinic software people enjoy using", "Health tech", "51–200", "Boston, MA", "https://lumen-health.example.com", "Lumen builds scheduling and records software used by more than 2,000 independent clinics. We are a remote-first team of engineers, designers and former clinicians."),
    ("Harbor Analytics", "Data infrastructure for small teams", "Software", "11–50", "Portland, ME", "https://harbor-analytics.example.com", "Harbor gives small data teams the pipelines, warehouse and dashboards that big companies take for granted — without a platform team to run them."),
    ("Fernway Studio", "An independent brand and product studio", "Design agency", "11–50", "London, UK", "https://fernway.example.com", "Fernway is a twenty-person studio designing brands, websites and apps for companies that care how things look and work."),
    ("Kitebird", "Language learning in five minutes a day", "Consumer apps", "201–500", "Berlin, Germany", "https://kitebird.example.com", "Kitebird helps four million people learn a language with short daily lessons. We ship weekly and test everything."),
    ("Copperline Logistics", "Same-day delivery for independent shops", "Logistics", "501–1,000", "Chicago, IL", "https://copperline.example.com", "Copperline runs same-day delivery for 6,000 independent shops across twelve cities, with our own drivers and depots."),
    ("Oakridge Coffee Co.", "Roasters and cafés since 2009", "Food & drink", "51–200", "Seattle, WA", "https://oakridge-coffee.example.com", "We roast in Seattle and run nine cafés across the Pacific Northwest. Good coffee, fair pay, and a team that stays."),
];

/// title, company, category, types, workplace, city, region, country, remote region, salary min, max (whole units), period,
/// level, summary, description, skills, benefits, questions, featured, filled, pending, days ago.
type Sample = (&'static str, usize, usize, &'static [&'static str], &'static str, &'static str, &'static str, &'static str, &'static str,
    i64, i64, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str, bool, bool, bool, i64);

const JOBS: &[Sample] = &[
    ("Senior Rust Engineer", 1, 0, &["full_time"], "remote", "", "", "", "US & Canada time zones", 160_000, 195_000, "year", "senior",
     "Build the query engine at the heart of Harbor's warehouse.",
     "You'll join a team of six engineers working on Harbor's columnar query engine, written in Rust.\n\nWhat you'll do:\n- Design and ship features in the planner and executor\n- Make queries faster — we measure everything\n- Review code and mentor two mid-level engineers\n\nWhat we look for: several years of systems programming, production Rust, and a habit of writing things down.",
     "Rust, SQL, Tokio, distributed systems", "Fully remote\nHome-office budget of $1,500\n25 days' holiday\nHealth, dental and vision", "What's the most interesting performance problem you've solved?\nWhen could you start?", true, false, false, 1),
    ("Product Designer", 0, 1, &["full_time"], "hybrid", "Boston", "MA", "United States", "", 115_000, 140_000, "year", "mid",
     "Design the scheduling tools 2,000 clinics use every day.",
     "Lumen's designers work in small product squads with engineers and a clinician. You'll own the scheduling experience end to end — research, flows, UI and the details.\n\nWe work from Figma, prototype a lot, and visit clinics every quarter.",
     "Figma, prototyping, user research, design systems", "Hybrid — two days a week in Boston\nLearning budget\nParental leave of 20 weeks", "Please share a link to your portfolio or two case studies.", true, false, false, 2),
    ("Frontend Engineer (React)", 3, 0, &["full_time"], "onsite", "Berlin", "", "Germany", "", 65_000, 85_000, "year", "mid",
     "Build the lessons four million learners open every day.",
     "Join the Lessons team in our Berlin office. You'll build new exercise types in React and TypeScript, run experiments and make the app feel fast on cheap phones.",
     "React, TypeScript, accessibility, performance", "Relocation support\nFree Kitebird Premium for friends and family\nWeekly team lunch", "", false, false, false, 3),
    ("Brand Designer", 2, 1, &["contract"], "hybrid", "London", "", "United Kingdom", "", 450, 550, "day", "senior",
     "A six-month contract on two brand identity projects.",
     "We're looking for a senior brand designer for six months to lead two identity projects from strategy to launch, working with our art director.",
     "Brand identity, typography, Illustrator", "Flexible days\nStudio in Shoreditch", "Day rate and availability?", false, false, false, 4),
    ("Content Marketing Manager", 3, 2, &["full_time"], "remote", "", "", "", "Europe", 55_000, 70_000, "year", "mid",
     "Tell the story of how people actually learn languages.",
     "Own Kitebird's blog, newsletter and the research reports journalists quote. You'll work with our learning scientists and the brand team.",
     "Writing, SEO, editing, analytics", "Remote across Europe\nCo-working allowance", "Link to two pieces you've written.", false, false, false, 5),
    ("Account Executive", 1, 3, &["full_time"], "onsite", "Portland", "ME", "United States", "", 70_000, 90_000, "year", "mid",
     "Sell Harbor to data teams at fast-growing companies.",
     "Run the full sales cycle with data leaders, from first demo to signed contract. On-target earnings double the base.",
     "SaaS sales, discovery, negotiation", "Uncapped commission\nHealth cover", "", false, false, false, 6),
    ("Customer Support Specialist", 0, 4, &["full_time", "part_time"], "remote", "", "", "United States", "", 24, 28, "hour", "entry",
     "Help clinics get the most from Lumen, by chat and email.",
     "You'll answer questions from clinic staff, write help articles, and pass what you hear to the product team. Full-time or 25+ hours a week.",
     "Written communication, empathy, troubleshooting", "Remote within the US\nPaid training", "Why customer support?", false, false, false, 2),
    ("Delivery Driver", 4, 5, &["full_time", "part_time", "temporary"], "onsite", "Chicago", "IL", "United States", "", 21, 24, "hour", "entry",
     "Same-day deliveries for independent shops across Chicago.",
     "Drive one of our electric vans on a planned route. Shifts from 4 hours. Holiday-season temporary roles also open.",
     "Driving licence, navigation", "Weekly pay\nVan provided", "Do you hold a full driving licence?", false, false, false, 1),
    ("Barista", 5, 4, &["part_time"], "onsite", "Seattle", "WA", "United States", "", 19, 22, "hour", "entry",
     "Make great coffee in our Capitol Hill café.",
     "We'll train you. You bring warmth, care and a steady hand. Weekend shifts required.",
     "Customer service, coffee", "Free coffee, obviously\nTips shared equally", "", false, true, false, 10),
    ("Data Engineering Intern", 1, 0, &["internship"], "hybrid", "Portland", "ME", "United States", "", 3_500, 3_500, "month", "entry",
     "A paid summer internship on Harbor's pipelines team.",
     "Twelve weeks working on real pipeline features with a mentor. Open to students graduating in the next two years.",
     "Python, SQL", "Paid\nMentorship", "Which year of study are you in?", false, false, false, 7),
    ("Operations Manager", 4, 5, &["full_time"], "onsite", "Chicago", "IL", "United States", "", 85_000, 100_000, "year", "lead",
     "Run our largest depot: people, vans and same-day promises.",
     "Lead a team of 60 drivers and 8 depot staff, own on-time delivery and safety, and improve how the depot runs.",
     "Operations, people management, logistics", "Bonus\nHealth cover\n401(k) match", "", false, false, false, 4),
    ("Freelance Illustrator", 2, 1, &["freelance"], "remote", "", "", "", "Anywhere", 0, 0, "year", "",
     "Editorial illustrations for a client's 2027 campaign.",
     "We need a freelance illustrator for around 20 editorial illustrations over two months. Rate agreed per project.",
     "Illustration, editorial", "", "Link to your portfolio.", false, false, false, 8),
    ("Staff Site Reliability Engineer", 0, 0, &["full_time"], "remote", "", "", "", "US time zones", 185_000, 220_000, "year", "lead",
     "Keep the lights on for 2,000 clinics.",
     "Lead reliability across Lumen's platform: on-call, incident reviews, capacity and the tooling that makes deploys boring.",
     "Kubernetes, Postgres, observability, Terraform", "Remote\nOn-call stipend", "Tell us about an incident you led.", false, false, false, 0),
    ("Café Shift Lead", 5, 4, &["full_time"], "onsite", "Portland", "OR", "United States", "", 23, 26, "hour", "mid",
     "Lead shifts in our new Pearl District café.",
     "Sent in from the site — open the job to review and approve it.",
     "Leadership, coffee, scheduling", "Health cover after 60 days", "", false, false, true, 0),
];

pub(crate) async fn sample_load(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match seed_sample_jobs(&state.db, &state.settings).await {
        Ok(Loaded { jobs: 0, .. }) => flash_to(BASE, "ok", "The sample jobs are already here."),
        Ok(l) => flash_to(BASE, "ok", &format!("Loaded {} sample jobs from {} companies, and opened the board.", l.jobs, l.companies)),
        Err(e) => {
            tracing::error!("jobs: loading the sample failed: {}", e.message());
            flash_to(BASE, "error", "The sample could not be loaded.")
        }
    }
}

/// `vuuut seed-jobs` and the Overview button: the sample board, once.
pub async fn seed_sample_jobs(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<Loaded> {
    if repo::by_slug(db, "senior-rust-engineer").await.is_some() {
        return Ok(Loaded::default());
    }
    let mut cat_ids = Vec::new();
    for (i, (name, desc, tint)) in CATEGORIES.iter().enumerate() {
        let slug = vuuut_core::directory::slugify(name);
        let id = match repo::category_by_slug(db, &slug).await {
            Some(c) => c.id,
            None => repo::save_category(db, None, name, &slug, desc, tint, i as i64).await?,
        };
        cat_ids.push(id);
    }
    let mut company_ids = Vec::new();
    for (i, (name, tagline, industry, size, location, website, description)) in COMPANIES.iter().enumerate() {
        let id = repo::save_company(db, None, &rules::CompanyInput {
            name: name.to_string(),
            slug: vuuut_core::directory::slugify(name),
            tagline: tagline.to_string(),
            description: description.to_string(),
            website: website.to_string(),
            email: format!("jobs@{}", website.trim_start_matches("https://")),
            industry: industry.to_string(),
            size: size.to_string(),
            location: location.to_string(),
            featured: i < 2,
            status: "active".into(),
            ..Default::default()
        })
        .await?;
        company_ids.push(id);
    }
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let mut made = 0;
    for (title, company, cat, types, workplace, city, region, country, remote, min, max, period, level, summary, desc, skills, benefits, questions, featured, filled, pending, _ago) in JOBS {
        let input = rules::JobInput {
            title: title.to_string(),
            slug: vuuut_core::directory::slugify(title),
            status: if *pending { "pending".into() } else { "published".into() },
            company_id: company_ids.get(*company).cloned(),
            category_id: cat_ids.get(*cat).cloned(),
            job_types: types.iter().map(|t| t.to_string()).collect(),
            workplace: workplace.to_string(),
            city: city.to_string(),
            region: region.to_string(),
            country: country.to_string(),
            remote_region: remote.to_string(),
            salary_min_cents: min * 100,
            salary_max_cents: max * 100,
            salary_period: period.to_string(),
            salary_hidden: false,
            experience: level.to_string(),
            positions: if title.contains("Driver") { 12 } else { 1 },
            summary: summary.to_string(),
            description: desc.to_string(),
            description_lexical: String::new(),
            description_html: markup(desc),
            skills: rules::skill_list(skills),
            benefits: benefits.to_string(),
            questions: rules::question_list(questions),
            apply_method: if *company == 2 && title.contains("Illustrator") { "email".into() } else { "form".into() },
            apply_email: if *company == 2 && title.contains("Illustrator") { "studio@fernway.example.com".into() } else { String::new() },
            apply_url: String::new(),
            deadline: if *featured { rules::date_after(&today, 21) } else { String::new() },
            expires_at: rules::date_after(&today, 30),
            featured: *featured,
            filled: *filled,
            submitter_name: if *pending { "Maya Brooks".into() } else { String::new() },
            submitter_email: if *pending { "maya@oakridge-coffee.example.com".into() } else { String::new() },
            keywords: String::new(),
            seo_title: String::new(),
            seo_description: String::new(),
        };
        repo::insert(db, &input).await?;
        made += 1;
    }
    // A few applications, at different stages.
    let apps: &[(&str, &str, &str, &str, i64, &str)] = &[
        ("senior-rust-engineer", "Priya Raman", "priya@example.com", "interview", 5, "I've spent four years on a Rust query engine at a database startup and would love to bring that to Harbor."),
        ("senior-rust-engineer", "Tom Okafor", "tom@example.com", "reviewing", 4, "Rust in production since 2019, most recently on a streaming system."),
        ("senior-rust-engineer", "Lena Fischer", "lena@example.com", "new", 0, ""),
        ("product-designer", "Sam Rivera", "sam@example.com", "shortlisted", 4, "I design for healthcare and have shadowed in clinics — happy to share case studies."),
        ("product-designer", "Alex Chen", "alex@example.com", "new", 0, "Portfolio linked below."),
        ("customer-support-specialist", "Jordan Lee", "jordan@example.com", "offered", 5, "Three years supporting a SaaS product for dentists."),
        ("barista", "Riley Moore", "riley@example.com", "hired", 5, ""),
        ("frontend-engineer-react", "Mateo García", "mateo@example.com", "rejected", 2, ""),
    ];
    for (slug, name, email, stage, rating, letter) in apps {
        let Some(j) = repo::by_slug(db, slug).await else { continue };
        let answers = j.question_list().iter().map(|q| rules::Answer { q: q.clone(), a: "Happy to talk about this on a call.".into() }).collect();
        let input = rules::ApplicationInput {
            name: name.to_string(),
            email: email.to_string(),
            location: j.city.clone(),
            linkedin: format!("https://www.linkedin.com/in/{}", vuuut_core::directory::slugify(name)),
            cover_letter: letter.to_string(),
            answers,
            ..Default::default()
        };
        let id = repo::insert_application(db, &j, &input, None).await?;
        repo::save_application(db, &id, stage, *rating, "").await?;
    }
    settings
        .set_many(db, &[
            (rules::SETTING_ENABLED, serde_json::json!(true)),
            (rules::SETTING_TITLE, serde_json::json!("Jobs")),
            (rules::SETTING_INTRO, serde_json::json!("Roles at teams we'd work for ourselves — remote, hybrid and on-site.")),
            (rules::SETTING_SUBMISSIONS, serde_json::json!("review")),
        ])
        .await?;
    Ok(Loaded { jobs: made, companies: company_ids.len() })
}

/// The sample's plain descriptions as HTML: paragraphs, and "- " lines as a
/// list.
fn markup(text: &str) -> String {
    let e = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    text.split("\n\n")
        .map(|block| {
            let lines: Vec<&str> = block.lines().collect();
            let (items, lead): (Vec<&str>, Vec<&str>) = lines.iter().partition(|l| l.starts_with("- "));
            let mut out = String::new();
            if !lead.is_empty() {
                out.push_str(&format!("<p>{}</p>", e(&lead.join(" "))));
            }
            if !items.is_empty() {
                out.push_str(&format!("<ul>{}</ul>", items.iter().map(|i| format!("<li>{}</li>", e(i.trim_start_matches("- ")))).collect::<String>()));
            }
            out
        })
        .collect()
}
