//! A sample book of business, so an empty CRM can be explored.
//!
//! Every sample contact is tagged `sample` and uses a `.example` address,
//! which no mail system delivers to, so a journey that reaches them sends
//! nothing anyone receives. Delete them from Contacts with the `sample` tag.

use super::*;

pub(crate) async fn crm_sample(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    match load(&state, &actor).await {
        Ok(n) => flash_to(
            BASE,
            "ok",
            &format!("Loaded {n} sample contacts with companies, deals and tasks. They are tagged “sample”."),
        ),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

async fn load(state: &AppState, actor: &Actor) -> vuuut_core::Result<usize> {
    let db = &state.db;
    let cfg = repo::config(db).await;
    let me = Some(actor.user.id.clone());
    let companies = [
        ("Northwind Traders", "northwind.example", "Wholesale", "51–200", "Seattle", "United States"),
        ("Fjord Analytics", "fjord.example", "Software", "11–50", "Oslo", "Norway"),
        ("Bluebell Bakery", "bluebell.example", "Food & drink", "1–10", "Bristol", "United Kingdom"),
        ("Aster Health", "aster.example", "Healthcare", "201–1,000", "Toronto", "Canada"),
        ("Kite & Key Studio", "kitekey.example", "Design", "1–10", "Lisbon", "Portugal"),
    ];
    let mut company_ids = Vec::new();
    for (name, domain, industry, size, city, country) in companies {
        let id = repo::save_company(
            db,
            None,
            &repo::CompanyInput {
                name: name.into(),
                domain: domain.into(),
                industry: industry.into(),
                size: size.into(),
                city: city.into(),
                country: country.into(),
                owner_id: me.clone(),
                ..Default::default()
            },
        )
        .await?;
        company_ids.push(id);
    }
    // name, email local part, company index (or none), title, stage, tags, score adj
    let people: &[(&str, &str, Option<usize>, &str, &str, &str, i64)] = &[
        ("Maya Okafor", "maya", Some(0), "Head of Purchasing", "opportunity", "wholesale,priority", 35),
        ("Tom Becker", "tom", Some(0), "Operations Manager", "sql", "wholesale", 20),
        ("Ingrid Larsen", "ingrid", Some(1), "CTO", "customer", "software,renewal", 60),
        ("Ola Nordmann", "ola", Some(1), "Data Lead", "mql", "software,webinar", 25),
        ("Priya Shah", "priya", Some(2), "Owner", "customer", "local", 40),
        ("Daniel Reyes", "daniel", Some(3), "Procurement Director", "opportunity", "enterprise,priority", 45),
        ("Grace Liu", "grace", Some(3), "Product Manager", "lead", "enterprise,webinar", 10),
        ("João Pereira", "joao", Some(4), "Creative Director", "evangelist", "design,referral", 50),
        ("Sofia Rossi", "sofia", None, "", "lead", "newsletter", 5),
        ("Amara Nwosu", "amara", None, "Freelance writer", "subscriber", "newsletter", 0),
        ("Lucas Martin", "lucas", None, "", "lead", "webinar", 15),
        ("Hana Sato", "hana", None, "Consultant", "mql", "webinar,priority", 30),
    ];
    let mut ids = Vec::new();
    for (i, (name, local, company, title, stage, tags, adj)) in people.iter().enumerate() {
        let domain = company.map(|c| companies[c].1).unwrap_or("mail.example");
        let email = format!("{local}@{domain}");
        let (id, _) =
            repo::ensure_contact(db, &email, name, &format!("+1 555 01{:02}", i + 10), "manual", stage, "").await?;
        let input = repo::ContactInput {
            email,
            name: (*name).into(),
            phone: format!("+1 555 01{:02}", i + 10),
            job_title: (*title).into(),
            company_id: company.map(|c| company_ids[c].clone()),
            owner_id: if i % 3 == 2 { None } else { me.clone() },
            stage: (*stage).into(),
            manual_score: *adj,
            tags: format!("{tags},sample"),
            city: company.map(|c| companies[c].4).unwrap_or("").into(),
            country: company.map(|c| companies[c].5).unwrap_or("").into(),
            ..Default::default()
        };
        repo::update_contact(db, &id, &input, "sample").await?;
        ids.push(id);
    }
    let stage = |n: usize| cfg.pipeline.get(n.min(cfg.pipeline.len() - 1)).map(|s| s.key.clone()).unwrap_or_default();
    let deals: &[(&str, i64, usize, usize, i64)] = &[
        ("Northwind — annual supply contract", 4_800_000, 0, 3, 21),
        ("Northwind — pilot order", 650_000, 1, 1, 10),
        ("Fjord — platform renewal", 2_400_000, 2, 4, 14),
        ("Fjord — analytics add-on", 900_000, 3, 0, 40),
        ("Aster — clinic rollout", 7_500_000, 5, 2, 35),
        ("Aster — training package", 1_200_000, 6, 0, 60),
        ("Kite & Key — rebrand retainer", 1_800_000, 7, 3, 7),
        ("Hana Sato — consulting block", 350_000, 11, 1, 18),
    ];
    for (title, value, who, st, days) in deals {
        repo::save_deal(
            db,
            None,
            &repo::DealInput {
                title: (*title).into(),
                value_cents: *value,
                stage: stage(*st),
                contact_id: Some(ids[*who].clone()),
                owner_id: me.clone(),
                expected_close: Some(
                    (chrono::Utc::now() + chrono::Duration::days(*days)).format("%Y-%m-%d").to_string(),
                ),
                ..Default::default()
            },
            &cfg,
        )
        .await?;
    }
    let won = repo::save_deal(
        db,
        None,
        &repo::DealInput {
            title: "Bluebell — catering order".into(),
            value_cents: 280_000,
            stage: stage(4),
            contact_id: Some(ids[4].clone()),
            owner_id: me.clone(),
            ..Default::default()
        },
        &cfg,
    )
    .await?;
    repo::close_deal(db, &won, true, "").await?;
    let lost = repo::save_deal(
        db,
        None,
        &repo::DealInput {
            title: "Grace Liu — workshop".into(),
            value_cents: 150_000,
            stage: stage(1),
            contact_id: Some(ids[6].clone()),
            owner_id: me.clone(),
            ..Default::default()
        },
        &cfg,
    )
    .await?;
    repo::close_deal(db, &lost, false, "Went with an in-house option").await?;

    let day = |d: i64| format!("{} 17:00:00", (chrono::Utc::now() + chrono::Duration::days(d)).format("%Y-%m-%d"));
    let tasks: &[(&str, usize, i64)] = &[
        ("Send revised proposal", 0, 0),
        ("Book demo with data team", 3, 1),
        ("Check in on renewal paperwork", 2, -1),
        ("Prepare rollout timeline", 5, 3),
        ("Thank João for the referral", 7, 0),
        ("Follow up after webinar", 11, 2),
    ];
    for (title, who, d) in tasks {
        repo::add_activity(
            db,
            &repo::ActivityInput {
                kind: "task".into(),
                subject: (*title).into(),
                contact_id: Some(ids[*who].clone()),
                owner_id: me.clone(),
                due_at: Some(day(*d)),
                ..Default::default()
            },
            &actor.user.id,
        )
        .await?;
    }
    let notes: &[(&str, &str, &str, usize)] = &[
        (
            "call",
            "Discovery call",
            "Wants to consolidate three suppliers into one. Budget signed off for Q3. Decision by end of month.",
            0,
        ),
        ("meeting", "Quarterly review", "Happy with the platform; asked about SSO and an analytics add-on.", 2),
        ("note", "", "Met at the Lisbon design meetup. Very keen; introduced us to two other studios.", 7),
        ("email", "Pricing question", "Asked whether the training package can be split across two sites.", 5),
    ];
    for (kind, subject, body, who) in notes {
        repo::add_activity(
            db,
            &repo::ActivityInput {
                kind: (*kind).into(),
                subject: (*subject).into(),
                body: (*body).into(),
                contact_id: Some(ids[*who].clone()),
                ..Default::default()
            },
            &actor.user.id,
        )
        .await?;
    }
    if repo::segments(db).await.is_empty() {
        repo::save_segment(
            db,
            None,
            "Hot leads without a deal",
            &rules::Segment {
                all: true,
                rules: vec![
                    rules::Rule { field: "score".into(), op: "gte".into(), value: "25".into() },
                    rules::Rule { field: "open_deal".into(), op: "is".into(), value: "no".into() },
                    rules::Rule { field: "stage".into(), op: "is_not".into(), value: "customer".into() },
                ],
            },
        )
        .await?;
        repo::save_segment(
            db,
            None,
            "Webinar attendees",
            &rules::Segment {
                all: true,
                rules: vec![rules::Rule { field: "tag".into(), op: "is".into(), value: "webinar".into() }],
            },
        )
        .await?;
    }
    for id in &ids {
        repo::recompute_score(db, id).await;
    }
    // What the sample just recorded is not news for journeys.
    repo::mark_all_processed(db).await;
    Ok(ids.len())
}
