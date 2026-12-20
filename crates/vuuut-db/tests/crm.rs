//! The CRM repository, on SQLite by default and on MySQL when
//! VUUUT_TEST_MYSQL_URL is set.
use vuuut_core::crm::{Config, Rule, Segment, Step, Trigger};
use vuuut_core::forms::Answer;
use vuuut_db::pool::connect_test;
use vuuut_db::repos::crm as repo;
use vuuut_db::repos::forms::{self, FormInput, NewSubmission};

async fn file_response(db: &vuuut_db::Db, email: &str, name: &str, nonce: &str) {
    let fields = vuuut_core::forms::default_fields();
    let form_id =
        match sqlx::query_scalar::<_, String>("SELECT id FROM forms LIMIT 1").fetch_optional(db).await.unwrap() {
            Some(id) => id,
            None => forms::create(
                db,
                &FormInput {
                    name: "Contact",
                    status: "active",
                    fields: &fields,
                    submit_label: "Send",
                    success_message: "Thanks",
                    notify_emails: "",
                    success_action: "message",
                    success_url: "",
                    success_link_label: "",
                },
            )
            .await
            .unwrap(),
        };
    let answers = vec![
        Answer { key: "f_1".into(), label: "Your name".into(), kind: "text".into(), value: name.into() },
        Answer { key: "f_2".into(), label: "Email".into(), kind: "email".into(), value: email.into() },
    ];
    forms::file(
        db,
        &NewSubmission {
            form_id: &form_id,
            form_name: "Contact",
            answers: &answers,
            nonce,
            ip: None,
            user_agent: None,
            page_path: Some("/contact/"),
            member_id: None,
        },
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn sync_turns_form_responses_into_one_contact_per_email_once() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    file_response(&db, "Ada@Example.io", "Ada Lovelace", "n1").await;
    file_response(&db, "ada@example.io", "", "n2").await;
    file_response(&db, "not-an-email", "Nobody", "n3").await;

    let first = repo::sync(&db).await;
    assert_eq!(first.contacts, 1, "two responses from one address are one contact");
    assert_eq!(first.events, 2);
    let again = repo::sync(&db).await;
    assert_eq!((again.contacts, again.events), (0, 0), "a second sync records nothing new");

    let c = repo::find_contact_by_email(&db, "ADA@example.io").await.unwrap();
    assert_eq!(c.name, "Ada Lovelace");
    assert_eq!(c.source, "form");
    assert_eq!(c.stage, "lead");
    // two form responses at the default 15 points each
    assert_eq!(c.score, 30);
    let timeline = repo::timeline(&db, &c.id, 50).await;
    assert_eq!(timeline.iter().filter(|e| e.kind == "form_submitted").count(), 2);
}

#[tokio::test]
async fn reaching_the_mql_bar_promotes_and_scoring_changes_rescore() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let mut cfg = Config::default();
    cfg.mql_score = 40;
    repo::save_config(&db, &cfg).await.unwrap();
    for i in 0..3 {
        file_response(&db, "grace@example.io", "Grace", &format!("g{i}")).await;
    }
    repo::sync(&db).await;
    let c = repo::find_contact_by_email(&db, "grace@example.io").await.unwrap();
    assert_eq!(c.score, 45);
    assert_eq!(c.stage, "mql");

    cfg.scoring.insert("form_submitted".into(), 1);
    repo::save_config(&db, &cfg).await.unwrap();
    repo::rescore_all(&db, &cfg).await.unwrap();
    assert_eq!(repo::find_contact(&db, &c.id).await.unwrap().score, 3);
}

#[tokio::test]
async fn segments_compile_to_the_contacts_they_describe() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let (a, _) = repo::ensure_contact(&db, "a@x.io", "Ann", "", "manual", "customer", "").await.unwrap();
    let (b, _) = repo::ensure_contact(&db, "b@x.io", "Bob", "", "manual", "lead", "").await.unwrap();
    let (_c, _) = repo::ensure_contact(&db, "c@y.io", "Cy", "", "manual", "lead", "").await.unwrap();
    repo::add_tag(&db, &a, "VIP").await.unwrap();
    repo::add_tag(&db, &b, "vip-ish").await.unwrap();
    repo::add_manual_score(&db, &b, 50).await.unwrap();

    let vip = Segment { all: true, rules: vec![Rule { field: "tag".into(), op: "is".into(), value: "vip".into() }] }
        .normalize();
    assert_eq!(repo::count_segment(&db, &vip).await, 1, "a tag matches whole tags, not substrings");

    let hot_or_customer = Segment {
        all: false,
        rules: vec![
            Rule { field: "score".into(), op: "gte".into(), value: "40".into() },
            Rule { field: "stage".into(), op: "is".into(), value: "customer".into() },
        ],
    }
    .normalize();
    assert_eq!(repo::count_segment(&db, &hot_or_customer).await, 2);

    let x_io = Segment {
        all: true,
        rules: vec![Rule { field: "email".into(), op: "contains".into(), value: "@x.io".into() }],
    }
    .normalize();
    assert_eq!(repo::count_segment(&db, &x_io).await, 2);
    // LIKE wildcards in the value are literal
    let pct =
        Segment { all: true, rules: vec![Rule { field: "email".into(), op: "contains".into(), value: "%".into() }] }
            .normalize();
    assert_eq!(repo::count_segment(&db, &pct).await, 0);
    assert!(repo::contact_matches(&db, &a, &vip).await);
    assert!(!repo::contact_matches(&db, &b, &vip).await);
}

#[tokio::test]
async fn deals_move_reorder_and_winning_makes_a_customer() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let cfg = Config::default();
    let (c, _) = repo::ensure_contact(&db, "buyer@x.io", "Buyer", "", "manual", "lead", "").await.unwrap();
    let mk = |t: &'static str| repo::DealInput {
        title: t.into(),
        value_cents: 1000,
        stage: "new".into(),
        contact_id: Some(c.clone()),
        ..Default::default()
    };
    let d1 = repo::save_deal(&db, None, &mk("One"), &cfg).await.unwrap();
    let d2 = repo::save_deal(&db, None, &mk("Two"), &cfg).await.unwrap();
    assert_eq!(repo::find_contact(&db, &c).await.unwrap().stage, "opportunity", "a deal makes a lead an opportunity");

    repo::move_deal(&db, &d2, "new", Some(&d1)).await.unwrap();
    let order: Vec<String> = repo::open_deals(&db, None).await.into_iter().map(|d| d.title).collect();
    assert_eq!(order, vec!["Two", "One"]);

    repo::close_deal(&db, &d1, true, "").await.unwrap();
    assert_eq!(repo::find_contact(&db, &c).await.unwrap().stage, "customer");
    let stats = repo::deal_stats(&db, &cfg, "2000-01-01 00:00:00").await;
    assert_eq!((stats.open, stats.won_count, stats.won_value), (1, 1, 1000));
}

#[tokio::test]
async fn a_contact_goes_through_a_journey_once() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let (c, _) = repo::ensure_contact(&db, "j@x.io", "J", "", "manual", "lead", "").await.unwrap();
    let j = repo::save_journey(
        &db,
        None,
        "Welcome",
        "",
        &Trigger { kind: "form_submitted".into(), ..Default::default() },
        &[Step::Wait { amount: 1, unit: "days".into() }],
    )
    .await
    .unwrap();
    assert!(repo::enroll(&db, &j, &c).await);
    assert!(!repo::enroll(&db, &j, &c).await, "the second enrolment is refused");
    assert_eq!(repo::due_runs(&db, 10).await.len(), 1);
    let journey = repo::find_journey(&db, &j).await.unwrap();
    assert_eq!(journey.steps.len(), 1);
    assert_eq!(journey.status, "draft");
    repo::delete_contact(&db, &c).await.unwrap();
    assert!(repo::due_runs(&db, 10).await.is_empty(), "deleting a contact takes their runs");
}

#[tokio::test]
async fn unsubscribe_tokens_find_exactly_their_contact() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let (id, _) = repo::ensure_contact(&db, "u@x.io", "", "", "manual", "lead", "").await.unwrap();
    let c = repo::find_contact(&db, &id).await.unwrap();
    assert!(c.unsub_token.len() >= 32);
    assert_eq!(repo::find_contact_by_token(&db, &c.unsub_token).await.unwrap().id, id);
    assert!(repo::find_contact_by_token(&db, "short").await.is_none());
    assert!(repo::find_contact_by_token(&db, &"0".repeat(48)).await.is_none());
    repo::set_unsubscribed(&db, &id, true).await.unwrap();
    assert_eq!(repo::find_contact(&db, &id).await.unwrap().unsubscribed, 1);
}

#[tokio::test]
async fn a_failing_step_counts_its_tries_and_moving_on_resets_them() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let (c, _) = repo::ensure_contact(&db, "r@x.io", "R", "", "manual", "lead", "").await.unwrap();
    let j = repo::save_journey(&db, None, "Retry", "", &Trigger { kind: "manual".into(), ..Default::default() }, &[])
        .await
        .unwrap();
    repo::enroll(&db, &j, &c).await;
    let run = repo::due_runs(&db, 1).await.remove(0);
    repo::retry_run(&db, &run.id, 0, "2000-01-01 00:00:00", "Will retry: smtp down").await;
    repo::retry_run(&db, &run.id, 0, "2000-01-01 00:00:00", "Will retry: smtp down").await;
    let run = repo::due_runs(&db, 1).await.remove(0);
    assert_eq!((run.attempts, run.status.as_str()), (2, "waiting"));
    repo::update_run(&db, &run.id, 1, "waiting", "2000-01-01 00:00:00", "").await;
    assert_eq!(repo::due_runs(&db, 1).await[0].attempts, 0);
}
