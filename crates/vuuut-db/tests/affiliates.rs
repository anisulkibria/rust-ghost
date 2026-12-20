//! Affiliates at the repo level, on SQLite by default and on MySQL when
//! VUUUT_TEST_MYSQL_URL is set.
use vuuut_core::affiliates::{AffiliateInput, LinkInput};
use vuuut_db::pool::connect_test;
use vuuut_db::repos::affiliates as repo;

fn person(code: &str) -> AffiliateInput {
    AffiliateInput {
        name: "Jane Doe".into(),
        email: format!("{code}@example.com"),
        code: code.into(),
        status: "active".into(),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_reference_is_credited_once_and_payouts_pay_exactly_what_was_owed() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let a = repo::insert(&db, "000000000000000000000001", &person("jane")).await.unwrap();
    // Codes are unique.
    let b = repo::insert(&db, "000000000000000000000002", &person("jane")).await.unwrap();
    assert_eq!(repo::find(&db, &b).await.unwrap().code, "jane-2");
    let new = |reference: &'static str, cents: i64, status: &'static str| repo::NewReferral {
        affiliate_id: Box::leak(a.clone().into_boxed_str()),
        kind: "sale",
        reference,
        description: "x",
        amount_cents: cents * 5,
        commission_cents: cents,
        currency: "USD",
        status,
        ..Default::default()
    };
    assert!(repo::insert_referral(&db, &new("order-1", 1_000, "unpaid")).await.unwrap().is_some());
    assert!(
        repo::insert_referral(&db, &new("order-1", 9_999, "unpaid")).await.unwrap().is_none(),
        "the same order twice"
    );
    repo::insert_referral(&db, &new("order-2", 500, "unpaid")).await.unwrap();
    repo::insert_referral(&db, &new("order-3", 700, "pending")).await.unwrap();
    assert_eq!(repo::owed(&db).await, vec![(a.clone(), 1_500, 2)]);
    let p = repo::create_payout(&db, &a, "paypal", "T1", "", "USD").await.unwrap().unwrap();
    assert_eq!(repo::find_payout(&db, &p).await.unwrap().amount_cents, 1_500);
    let s = repo::stats(&db, Some(&a), None).await;
    assert_eq!((s.unpaid_cents, s.paid_cents, s.pending_cents, s.referrals), (0, 1_500, 700, 3));
    assert!(repo::create_payout(&db, &a, "paypal", "", "", "USD").await.unwrap().is_none(), "nothing left to pay");
    repo::delete_payout(&db, &p).await.unwrap();
    assert_eq!(repo::stats(&db, Some(&a), None).await.unpaid_cents, 1_500);
    // Deleting the affiliate keeps paid history only.
    repo::delete(&db, &a).await.unwrap();
    assert!(repo::find(&db, &a).await.is_none());
}

#[tokio::test]
async fn clicks_are_counted_per_link_and_per_day() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let id = repo::save_link(
        &db,
        None,
        &LinkInput {
            slug: "cam".into(),
            target_url: "https://x.example.com/".into(),
            redirect: 307,
            status: "active".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    for _ in 0..3 {
        repo::record_click(&db, &id).await;
    }
    assert_eq!(repo::link_by_slug(&db, "cam").await.unwrap().clicks, 3);
    let per = repo::clicks_per_day(&db, Some(&id), "2000-01-01").await;
    assert_eq!(per.iter().map(|x| x.1).sum::<i64>(), 3);
    assert_eq!(per.len(), 1);
    assert!(repo::link_slug_taken(&db, "cam", None).await && !repo::link_slug_taken(&db, "cam", Some(&id)).await);
}
