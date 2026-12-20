//! Job Boards & Recruitment, on SQLite by default and on MySQL when
//! VUUUT_TEST_MYSQL_URL is set.
use vuuut_core::jobs::{AlertInput, Answer, ApplicationInput, CompanyInput, JobInput};
use vuuut_db::pool::connect_test;
use vuuut_db::repos::jobs as repo;

fn job(title: &str) -> JobInput {
    JobInput {
        title: title.into(),
        slug: vuuut_core::directory::slugify(title),
        status: "published".into(),
        job_types: vec!["full_time".into()],
        workplace: "onsite".into(),
        city: "Berlin".into(),
        country: "Germany".into(),
        salary_period: "year".into(),
        positions: 1,
        apply_method: "form".into(),
        ..Default::default()
    }
}

fn today() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

#[tokio::test]
async fn the_board_lists_only_live_jobs_and_searches_them() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let company = repo::save_company(
        &db,
        None,
        &CompanyInput {
            name: "Acme Robotics".into(),
            slug: "acme-robotics".into(),
            status: "active".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let cat = repo::save_category(&db, None, "Engineering", "engineering", "", "blue", 0).await.unwrap();

    let mut a = job("Senior Rust Engineer");
    a.company_id = Some(company.clone());
    a.category_id = Some(cat.clone());
    a.job_types = vec!["full_time".into(), "contract".into()];
    a.workplace = "remote".into();
    a.salary_min_cents = 9_000_000;
    a.salary_max_cents = 12_000_000;
    a.skills = vec!["Rust".into(), "Tokio".into()];
    let a_id = repo::insert(&db, &a).await.unwrap();

    let mut b = job("Barista");
    b.salary_min_cents = 1_500;
    b.salary_period = "hour".into();
    b.job_types = vec!["part_time".into()];
    repo::insert(&db, &b).await.unwrap();

    let mut expired = job("Old Vacancy");
    expired.expires_at = "2020-01-01".into();
    repo::insert(&db, &expired).await.unwrap();
    let mut draft = job("Secret Draft");
    draft.status = "draft".into();
    repo::insert(&db, &draft).await.unwrap();

    let public = |b: repo::Browse<'static>| repo::Browse { public: true, limit: 50, ..b };
    let (all, total) = repo::browse(&db, &public(Default::default())).await.unwrap();
    assert_eq!(
        total,
        2,
        "expired and draft jobs are not on the board: {:?}",
        all.iter().map(|j| &j.title).collect::<Vec<_>>()
    );

    // A job type is matched as a whole key.
    let (c, _) =
        repo::browse(&db, &repo::Browse { job_type: Some("contract"), ..public(Default::default()) }).await.unwrap();
    assert_eq!(c.iter().map(|j| j.id.as_str()).collect::<Vec<_>>(), [a_id.as_str()]);
    // Search reaches skills and the company's name.
    let terms = vec!["acme".to_string()];
    let (c, _) = repo::browse(&db, &repo::Browse { terms: Box::leak(Box::new(terms)), ..public(Default::default()) })
        .await
        .unwrap();
    assert_eq!(c.len(), 1);
    // "remote" as a place finds remote jobs.
    let (c, _) =
        repo::browse(&db, &repo::Browse { location: Some("Remote"), ..public(Default::default()) }).await.unwrap();
    assert_eq!(c.len(), 1);
    // A minimum salary compares per year: $15/hour is $31,200 a year.
    let (c, _) =
        repo::browse(&db, &repo::Browse { min_salary: 5_000_000, ..public(Default::default()) }).await.unwrap();
    assert_eq!(c.iter().map(|j| j.title.as_str()).collect::<Vec<_>>(), ["Senior Rust Engineer"]);
    let (c, _) =
        repo::browse(&db, &repo::Browse { min_salary: 3_000_000, sort: "salary", ..public(Default::default()) })
            .await
            .unwrap();
    assert_eq!(c.iter().map(|j| j.title.as_str()).collect::<Vec<_>>(), ["Senior Rust Engineer", "Barista"]);

    // Filled jobs stay unless the board hides them.
    repo::set_state(&db, &a_id, None, Some(true), None).await.unwrap();
    let (_, n) = repo::browse(&db, &repo::Browse { hide_filled: true, ..public(Default::default()) }).await.unwrap();
    assert_eq!(n, 1);
    let counts = repo::counts(&db).await;
    assert_eq!((counts["live"], counts["open"], counts["expired"], counts["filled"]), (2, 1, 1, 1));
    assert_eq!(repo::category_counts(&db, true).await.get(&cat).copied(), Some(1));
    assert_eq!(repo::company_counts(&db, true).await.get(&company).copied(), Some(1));

    // A slug that would collide with the board's own pages is moved aside.
    let mut post = job("Post");
    post.slug = "post".into();
    let id = repo::insert(&db, &post).await.unwrap();
    assert_eq!(repo::find(&db, &id).await.unwrap().slug, "post-job");

    // Renewing pushes expiry forward from today.
    let old = repo::by_slug(&db, "old-vacancy").await.unwrap();
    repo::set_state(&db, &old.id, None, None, Some(30)).await.unwrap();
    assert!(repo::find(&db, &old.id).await.unwrap().is_live(&today()));
}

#[tokio::test]
async fn applications_are_counted_on_their_job_and_survive_its_deletion() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let id = repo::insert(&db, &job("Designer")).await.unwrap();
    let j = repo::find(&db, &id).await.unwrap();
    let input = ApplicationInput {
        name: "Grace Hopper".into(),
        email: "Grace@Example.com".into(),
        cover_letter: "I'd love to.".into(),
        answers: vec![Answer { q: "Notice?".into(), a: "Two weeks".into() }],
        ..Default::default()
    };
    let resume = repo::Resume {
        path: "2026-11/0123456789abcdef01234567.pdf".into(),
        name: "grace.pdf".into(),
        mime: "application/pdf".into(),
        size: 1234,
    };
    let app = repo::insert_application(&db, &j, &input, Some(&resume)).await.unwrap();
    assert_eq!(repo::find(&db, &id).await.unwrap().applications, 1);
    assert!(repo::already_applied(&db, &id, "grace@example.com").await);
    let a = repo::find_application(&db, &app).await.unwrap();
    assert_eq!((a.job_title.as_str(), a.answer_list()[0].a.as_str()), ("Designer", "Two weeks"));
    assert!(a.has_resume());

    repo::save_application(&db, &app, "interview", 9, "Strong portfolio").await.unwrap();
    let a = repo::find_application(&db, &app).await.unwrap();
    assert_eq!((a.status.as_str(), a.rating), ("interview", 5), "the rating is clamped");
    repo::save_application(&db, &app, "<script>", 2, "").await.unwrap();
    assert_eq!(repo::find_application(&db, &app).await.unwrap().status, "new", "an unknown stage falls back");

    repo::delete(&db, &id).await.unwrap();
    let a = repo::find_application(&db, &app).await.unwrap();
    assert_eq!((a.job_id, a.job_title.as_str()), (None, ""));

    assert_eq!(
        repo::delete_application(&db, &app).await.unwrap().as_deref(),
        Some("2026-11/0123456789abcdef01234567.pdf")
    );
    assert!(repo::find_application(&db, &app).await.is_none());
}

#[tokio::test]
async fn an_alert_signs_up_once_and_needs_confirming() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let input = AlertInput {
        email: "Ada@Example.com".into(),
        keywords: "rust".into(),
        frequency: "daily".into(),
        ..Default::default()
    };
    let a = repo::upsert_alert(&db, &input).await.unwrap();
    assert_eq!((a.status.as_str(), a.email.as_str(), a.token.len()), ("pending", "ada@example.com", 48));
    let again = repo::upsert_alert(&db, &AlertInput { frequency: "weekly".into(), ..input.clone() }).await.unwrap();
    assert_eq!(again.id, a.id, "the same search twice is one alert");
    assert_eq!(again.frequency, "weekly");
    assert!(repo::active_alerts(&db).await.is_empty());
    assert!(repo::alert_by_token(&db, "' OR 1=1 --").await.is_none());
    let found = repo::alert_by_token(&db, &a.token).await.unwrap();
    repo::confirm_alert(&db, &found.id).await.unwrap();
    let active = repo::active_alerts(&db).await;
    assert_eq!(active.len(), 1);
    assert!(active[0].last_sent_at.is_some(), "a new alert starts from now, not from the whole board");
    repo::delete_alert(&db, &a.id).await.unwrap();
    assert!(repo::alert_by_token(&db, &a.token).await.is_none());
}

#[tokio::test]
async fn deleting_a_company_or_category_keeps_its_jobs() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let company = repo::save_company(
        &db,
        None,
        &CompanyInput { name: "Acme".into(), slug: "acme".into(), status: "active".into(), ..Default::default() },
    )
    .await
    .unwrap();
    let twin = repo::save_company(
        &db,
        None,
        &CompanyInput { name: "Acme".into(), slug: "acme".into(), status: "pending".into(), ..Default::default() },
    )
    .await
    .unwrap();
    assert_eq!(repo::find_company(&db, &twin).await.unwrap().slug, "acme-2");
    let cat = repo::save_category(&db, None, "Ops", "ops", "", "blue", 0).await.unwrap();
    let mut j = job("Operator");
    j.company_id = Some(twin.clone());
    j.category_id = Some(cat.clone());
    j.status = "pending".into();
    let id = repo::insert(&db, &j).await.unwrap();
    // Approving a job sent in from the site shows its company too.
    repo::set_state(&db, &id, Some("published"), None, None).await.unwrap();
    assert_eq!(repo::find_company(&db, &twin).await.unwrap().status, "active");
    repo::delete_company(&db, &twin).await.unwrap();
    repo::delete_category(&db, &cat).await.unwrap();
    let left = repo::find(&db, &id).await.unwrap();
    assert_eq!((left.company_id, left.category_id), (None, None));
    assert!(repo::find_company(&db, &company).await.is_some());
}
