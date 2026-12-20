//! A tool sample recorded as a demo batch (as Demos → a tool card, a theme
//! demo or a `vuuut seed-*` command record it) is taken away whole by
//! Demos → Remove: its tool records *and* the demo members it signed up.
use vuuut_db::repos::demos as repo;

async fn count(db: &vuuut_db::Db, table: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {table}")).fetch_one(db).await.unwrap()
}

#[tokio::test]
async fn removing_all_demos_leaves_no_sample_records_or_members() {
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    let owner = vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
    let settings = vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!("https://example.test")),
        ("timezone".into(), serde_json::json!("Etc/UTC")),
    ]);
    let members_before = count(&db, "members").await;

    let before = repo::tool_rows_before(&db).await.unwrap();
    vuuut_admin_ui::forums::seed_sample_forums(&db, &settings).await.unwrap();
    vuuut_admin_ui::lms::seed_sample_academy(&db, &settings, None).await.unwrap();
    let batch = repo::create_batch(&db, "cli:seed-test", "", &owner.id).await.unwrap();
    repo::record_tool_rows(&db, &batch, &before).await.unwrap();

    assert!(count(&db, "forum_topics").await > 0);
    assert!(count(&db, "lms_courses").await > 0);
    assert!(count(&db, "members").await > members_before, "the samples sign up demo members");

    let removal = repo::remove(&db, &settings, None).await.unwrap();
    assert_eq!(removal.kept, 0, "nothing the sample made counts as the site's own: {removal:?}");
    for table in [
        "forum_topics",
        "forum_posts",
        "forum_forums",
        "network_profiles",
        "lms_courses",
        "lms_enrollments",
        "lms_lessons",
        "dummy_items",
        "dummy_batches",
    ] {
        assert_eq!(count(&db, table).await, 0, "{table} still has rows");
    }
    assert_eq!(count(&db, "members").await, members_before, "demo members are removed with their sample");
    assert_eq!(count(&db, "users").await, 1, "the owner stays");
}
