//! The table budget: how many tables a freshly migrated database has, and
//! who owns each one.
//!
//! Part of the table consolidation (`docs/table-consolidation.md`). Every step
//! of that work lowers [`BUDGET`]. The test fails both ways: above the budget
//! means a table crept back in, below it means a step forgot to record its
//! progress here and in the doc.
//!
//! It also fails on a table with no owner. Every table must be core (Ghost's
//! schema, migrations 0001–0009), carried by a tool group of the portable
//! export (`snapshot::TOOL_GROUPS`), or listed in [`SYSTEM_TOOL_TABLES`]. That
//! makes a new tool declare where its data goes, rather than adding tables
//! nobody exports, wipes or counts.
//!
//! Runs on MySQL too when `VUUUT_TEST_MYSQL_URL` is set.
use vuuut_core::database::Engine;
use vuuut_db::snapshot::{tool_tables, TOOL_GROUPS};

/// Tables a fresh database has, not counting `_sqlx_migrations`.
const BUDGET: usize = 266;

/// Ghost's own schema plus Social web and automations: migrations 0001–0009.
/// The consolidation leaves these alone.
const CORE: &[&str] = &[
    "actions",
    "analytics_jobs",
    "api_keys",
    "app_installations",
    "app_manifest_history",
    "automated_email_recipients",
    "automation_action_edges",
    "automation_action_revisions",
    "automation_actions",
    "automation_link_clicks",
    "automation_links",
    "automation_run_steps",
    "automation_runs",
    "automation_tracking",
    "automation_trigger_tiers",
    "automations",
    "benefits",
    "brute",
    "comment_likes",
    "comment_reports",
    "comments",
    "custom_theme_settings",
    "email_batches",
    "email_delivery_events",
    "email_design_settings",
    "email_recipient_failures",
    "email_recipients",
    "email_suppressions",
    "email_verifications",
    "emails",
    "export_requests",
    "federation_activities",
    "federation_actors",
    "federation_deliveries",
    "federation_interactions",
    "federation_objects",
    "federation_received",
    "federation_relations",
    "gift_jobs",
    "gift_links",
    "integrations",
    "invites",
    "labels",
    "machine_payment_attempts",
    "machine_payment_replay_store",
    "mail_send_events",
    "mail_send_periods",
    "members",
    "members_cancel_events",
    "members_created_events",
    "members_email_change_events",
    "members_feedback",
    "members_labels",
    "members_login_events",
    "members_metafield_bindings",
    "members_metafield_change_events",
    "members_metafield_values",
    "members_metafields",
    "members_newsletters",
    "members_paid_subscription_events",
    "members_payment_events",
    "members_product_events",
    "members_products",
    "members_status_events",
    "members_stripe_customers",
    "members_subscribe_events",
    "members_subscription_created_events",
    "mention_sends",
    "mentions",
    "milestones",
    "mobiledoc_revisions",
    "newsletter_clicks",
    "newsletter_links",
    "newsletters",
    "offers",
    "page_views",
    "permissions",
    "permissions_roles",
    "permissions_users",
    "post_gift_links",
    "post_revisions",
    "posts",
    "posts_authors",
    "posts_meta",
    "posts_products",
    "posts_tags",
    "products",
    "products_benefits",
    "recommendation_click_events",
    "recommendation_subscribe_events",
    "recommendations",
    "roles",
    "roles_users",
    "saved_views",
    "sessions",
    "settings",
    "signing_keys",
    "snippets",
    "staff_password_resets",
    "stripe_prices",
    "stripe_products",
    "subscriptions",
    "tags",
    "tinybird_syncs",
    "tokens",
    "users",
    "webhooks",
];

/// Tables every tool shares. Settings only (rule 2 of the plan): any other
/// shared table would break per-tool export and removal.
const SHARED: &[&str] = &["site_settings"];

/// Tables that belong to a tool but are deliberately not in the portable
/// export: operational state, logs, credentials and staff access. Owned all
/// the same, so they are counted and accounted for.
const SYSTEM_TOOL_TABLES: &[&str] = &[
    "click_connection",       // Click: its triggers need this table's row lock
    "click_outbox",           // Click
    "cookie_consents",        // Cookies: the consent log
    "dummy_batches",          // Demo content
    "dummy_items",            // Demo content
    "firewall_rules",         // Security
    "media_meta",             // Media
    "search_queries",         // Site search
    "social_accounts",        // Social media: holds platform credentials
    "social_shares",          // Social media
    "staff_role_assignments", // Permissions
    "staff_roles",            // Permissions
    "staff_user_overrides",   // Permissions
];

async fn table_names(pool: &vuuut_db::Db) -> Vec<String> {
    let sql = match vuuut_db::pool::engine() {
        Engine::Sqlite => {
            "SELECT name FROM sqlite_master WHERE type = 'table' \
             AND name NOT LIKE 'sqlite_%' AND name <> '_sqlx_migrations' ORDER BY name"
        }
        Engine::MySql => {
            "SELECT table_name AS name FROM information_schema.tables \
             WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE' \
             AND table_name <> '_sqlx_migrations' ORDER BY table_name"
        }
    };
    sqlx::query_scalar(sql).fetch_all(pool).await.unwrap()
}

#[tokio::test]
async fn the_schema_stays_within_its_table_budget() {
    let db = vuuut_db::connect_test().await.unwrap();
    let names = table_names(&db.pool()).await;
    assert_eq!(
        names.len(),
        BUDGET,
        "a fresh database has {} tables, the budget says {BUDGET}. If a consolidation step \
         removed tables, lower BUDGET here and record the step in docs/table-consolidation.md. \
         If a table was added, it needs a reason there first.",
        names.len()
    );
}

#[tokio::test]
async fn every_table_has_an_owner() {
    let db = vuuut_db::connect_test().await.unwrap();
    let names = table_names(&db.pool()).await;
    let keys: Vec<&str> = TOOL_GROUPS.iter().map(|g| g.0).collect();
    let exported = tool_tables(&names, &keys);
    let orphans: Vec<&String> = names
        .iter()
        .filter(|t| !CORE.contains(&t.as_str()))
        .filter(|t| !SYSTEM_TOOL_TABLES.contains(&t.as_str()))
        .filter(|t| !SHARED.contains(&t.as_str()))
        .filter(|t| !vuuut_db::snapshot::shared_tables().contains(&t.as_str()))
        .filter(|t| !exported.contains(t))
        .collect();
    assert!(
        orphans.is_empty(),
        "tables with no owner: {orphans:?}. Add each to its tool's group in \
         snapshot::TOOL_GROUPS, a table several tools share to snapshot::SHARED_ROWS, or operational state to SYSTEM_TOOL_TABLES here."
    );
}

/// Core is meant to stay exactly as it is. A core table disappearing means
/// a consolidation step reached further than it should have.
#[tokio::test]
async fn core_tables_are_all_still_there() {
    let db = vuuut_db::connect_test().await.unwrap();
    let names = table_names(&db.pool()).await;
    let missing: Vec<&&str> = CORE.iter().filter(|t| !names.iter().any(|n| n == **t)).collect();
    assert!(missing.is_empty(), "core tables missing: {missing:?}");
}

/// The migration-test helper stops where it is told and a plain `migrate`
/// carries on from there. Every data-moving consolidation migration is tested
/// this way, so the helper itself is pinned here.
#[tokio::test]
async fn a_database_can_be_built_to_a_version_and_finished_later() {
    let db = vuuut_db::connect_test_at(60).await.unwrap();
    let pool = db.pool();
    let max: i64 = sqlx::query_scalar("SELECT MAX(version) FROM _sqlx_migrations").fetch_one(&pool).await.unwrap();
    assert_eq!(max, 60);
    // 0061 creates `sliders`, so it must not exist yet
    let names = table_names(&pool).await;
    assert!(!names.iter().any(|n| n == "sliders"), "stopped too late");
    vuuut_db::pool::migrate(&pool).await.unwrap();
    assert_eq!(table_names(&pool).await.len(), BUDGET);
}

/// Both engines build the same tables with the same columns.
///
/// New MySQL migrations are hand-written twins of the SQLite ones, so
/// nothing else keeps them in step. Skipped without `VUUUT_TEST_MYSQL_URL`. The SQLite side
/// is built through sqlx's own SQLite driver, because the `Any` engine is one
/// per process and this process is on MySQL.
#[tokio::test]
async fn both_engines_build_the_same_tables_and_columns() {
    if std::env::var(vuuut_db::pool::TEST_MYSQL_URL).map(|s| s.trim().is_empty()).unwrap_or(true) {
        return;
    }
    let my = vuuut_db::connect_test().await.unwrap();
    let my_pool = my.pool();
    let my_cols: Vec<(String, String)> = sqlx::query_as(
        "SELECT table_name AS t, column_name AS c FROM information_schema.columns \
         WHERE table_schema = DATABASE() AND table_name <> '_sqlx_migrations' ORDER BY t, c",
    )
    .fetch_all(&my_pool)
    .await
    .unwrap();

    let lite = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("../../migrations/sqlite").run(&lite).await.unwrap();
    let lite_cols: Vec<(String, String)> = sqlx::query_as(
        "SELECT m.name AS t, p.name AS c FROM sqlite_master m, pragma_table_info(m.name) p \
         WHERE m.type = 'table' AND m.name NOT LIKE 'sqlite_%' AND m.name <> '_sqlx_migrations' ORDER BY t, c",
    )
    .fetch_all(&lite)
    .await
    .unwrap();

    let norm = |v: Vec<(String, String)>| -> std::collections::BTreeSet<(String, String)> {
        v.into_iter().map(|(t, c)| (t.to_lowercase(), c.to_lowercase())).collect()
    };
    let (mut my_set, lite_set) = (norm(my_cols), norm(lite_cols));
    // Deliberate: MySQL has no partial indexes, so a generated column stands
    // in for SQLite's `WHERE status != 'uninstalled'` unique index.
    my_set.remove(&("app_installations".into(), "app_installations_app_active".into()));
    let only_my: Vec<_> = my_set.difference(&lite_set).collect();
    let only_lite: Vec<_> = lite_set.difference(&my_set).collect();
    assert!(
        only_my.is_empty() && only_lite.is_empty(),
        "the engines' schemas differ.\nonly on MySQL: {only_my:?}\nonly on SQLite: {only_lite:?}"
    );
}
