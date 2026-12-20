//! Phase 3 of the table consolidation (`docs/table-consolidation.md`): the
//! 105 legacy migrations were squashed into one file per subject, numbered
//! from 1001.
//!
//! The squashed files are generated, never written by hand:
//!
//! ```text
//! SQUASH_WRITE=1 cargo test -p vuuut-db --test squash -- --ignored generate
//! SQUASH_WRITE=1 VUUUT_TEST_MYSQL_URL=mysql://… cargo test -p vuuut-db --test squash -- --ignored generate
//! ```
//!
//! `generate` builds a database from `migrations/legacy/<engine>.sql`, then
//! writes each table's final DDL, indexes and triggers, and the rows the
//! migrations seeded, into the file that owns the table ([`GROUPS`]). The
//! other tests prove the squashed files build exactly that database, and that
//! a database on the legacy ledger moves across without losing a row.
use vuuut_core::database::Engine;
use vuuut_db::pool::{self, migrate, Db, LAST_SQUASHED, SQUASHED_FROM};
use vuuut_db::types::Text;
use vuuut_db::{connect_test, connect_test_at};

/// Which squashed file owns each table, in the order the legacy migrations
/// created them. Every table must appear exactly once.
pub const GROUPS: &[(i64, &str, &[&str])] = &[
    (
        1001,
        "content",
        &[
            "posts",
            "posts_meta",
            "tags",
            "posts_tags",
            "posts_authors",
            "snippets",
            "custom_theme_settings",
            "mobiledoc_revisions",
            "post_revisions",
            "milestones",
            "saved_views",
            "export_requests",
            "announcements",
        ],
    ),
    (
        1002,
        "staff",
        &[
            "users",
            "roles",
            "roles_users",
            "permissions",
            "permissions_users",
            "permissions_roles",
            "sessions",
            "actions",
            "invites",
            "brute",
            "tokens",
            "staff_password_resets",
            "staff_roles",
            "staff_role_assignments",
            "staff_user_overrides",
        ],
    ),
    (1003, "settings", &["settings", "site_settings"]),
    (
        1004,
        "integrations",
        &[
            "integrations",
            "webhooks",
            "api_keys",
            "email_verifications",
            "app_installations",
            "analytics_jobs",
            "app_manifest_history",
        ],
    ),
    (
        1005,
        "members",
        &[
            "members",
            "labels",
            "members_labels",
            "members_created_events",
            "members_stripe_customers",
            "members_metafields",
            "members_metafield_values",
            "members_metafield_bindings",
            "members_metafield_change_events",
            "members_feedback",
            "members_login_events",
            "members_status_events",
            "members_email_change_events",
            "members_subscribe_events",
            "members_subscription_created_events",
            "members_paid_subscription_events",
            "members_payment_events",
            "members_product_events",
            "members_cancel_events",
        ],
    ),
    (
        1006,
        "payments",
        &[
            "products",
            "members_products",
            "posts_products",
            "benefits",
            "products_benefits",
            "offers",
            "subscriptions",
            "stripe_products",
            "stripe_prices",
            "gift_links",
            "post_gift_links",
            "machine_payment_attempts",
            "machine_payment_replay_store",
            "gift_jobs",
        ],
    ),
    (
        1007,
        "email",
        &[
            "newsletters",
            "members_newsletters",
            "emails",
            "email_batches",
            "email_recipients",
            "email_recipient_failures",
            "email_suppressions",
            "email_delivery_events",
            "newsletter_links",
            "newsletter_clicks",
            "mail_send_events",
            "mail_send_periods",
            "email_design_settings",
        ],
    ),
    (1008, "comments", &["comments", "comment_likes", "comment_reports", "moderation_marks"]),
    (
        1009,
        "growth",
        &[
            "recommendations",
            "recommendation_click_events",
            "recommendation_subscribe_events",
            "mentions",
            "mention_sends",
        ],
    ),
    (1010, "analytics", &["page_views", "tinybird_syncs", "search_queries"]),
    (
        1011,
        "federation",
        &[
            "signing_keys",
            "federation_activities",
            "federation_received",
            "federation_objects",
            "federation_deliveries",
            "federation_actors",
            "federation_interactions",
            "federation_relations",
        ],
    ),
    (
        1012,
        "automations",
        &[
            "automations",
            "automation_trigger_tiers",
            "automation_actions",
            "automation_action_revisions",
            "automation_action_edges",
            "automation_runs",
            "automation_run_steps",
            "automated_email_recipients",
            "automation_tracking",
            "automation_links",
            "automation_link_clicks",
        ],
    ),
    (1013, "click", &["click_connection", "click_outbox"]),
    (1014, "media", &["media_meta"]),
    (1015, "security", &["firewall_rules"]),
    (1016, "forms", &["forms", "form_submissions"]),
    (1017, "popups", &["popups", "popup_leads"]),
    (1018, "cookies", &["cookie_declarations", "cookie_consents"]),
    (1019, "ads", &["ad_advertisers", "ads", "ad_daily"]),
    (1020, "social", &["social_accounts", "social_shares"]),
    (1021, "workflows", &["workflow_items", "workflow_checks", "workflow_notes"]),
    (1022, "builder", &["builder_layouts", "builder_revisions", "builder_templates"]),
    (1023, "demos", &["dummy_batches", "dummy_items"]),
    (1024, "fields", &["custom_field_groups"]),
    (1025, "sliders", &["sliders"]),
    (1026, "tables", &["data_tables"]),
    (1027, "menus", &["mega_menus"]),
    (1028, "polls", &["polls", "poll_votes", "poll_picks"]),
    (1029, "notices", &["notice_boards", "notices", "notice_files"]),
    (1030, "reviews", &["reviews"]),
    (1031, "calendars", &["calendars", "calendar_entries"]),
    (1032, "maps", &["maps", "map_places"]),
    (1033, "people", &["people", "people_roles"]),
    (1034, "categories", &["categories"]),
    (
        1035,
        "support",
        &[
            "support_visitors",
            "support_conversations",
            "support_messages",
            "support_canned",
            "support_articles",
            "support_presence",
        ],
    ),
    (
        1036,
        "affiliates",
        &[
            "affiliates",
            "affiliate_visits",
            "affiliate_referrals",
            "affiliate_orders",
            "affiliate_payouts",
            "affiliate_creatives",
            "affiliate_links",
            "affiliate_link_clicks",
        ],
    ),
    (
        1037,
        "crm",
        &[
            "crm_contacts",
            "crm_companies",
            "crm_deals",
            "crm_activities",
            "crm_events",
            "crm_segments",
            "crm_journeys",
            "crm_journey_runs",
        ],
    ),
    (
        1038,
        "ecom",
        &[
            "ecom_products",
            "ecom_variants",
            "ecom_collections",
            "ecom_collection_products",
            "ecom_customers",
            "ecom_orders",
            "ecom_order_items",
            "ecom_order_events",
            "ecom_discounts",
            "ecom_shipping_rates",
            "ecom_carts",
            "ecom_files",
            "ecom_downloads",
            "ecom_download_log",
            "ecom_invoices",
        ],
    ),
    (1039, "directory", &["directory_listings"]),
    (
        1040,
        "lms",
        &[
            "lms_courses",
            "lms_sections",
            "lms_lessons",
            "lms_questions",
            "lms_enrollments",
            "lms_progress",
            "lms_attempts",
            "lms_submissions",
        ],
    ),
    (1041, "booking", &["booking_services", "booking_service_staff", "booking_time_off", "booking_bookings"]),
    (
        1042,
        "properties",
        &[
            "properties",
            "property_enquiries",
            "property_feeds",
            "property_idx_runs",
            "property_saved_searches",
            "property_alerts",
            "property_favorites",
        ],
    ),
    (
        1043,
        "podcast",
        &[
            "podcast_shows",
            "podcast_episodes",
            "podcast_credits",
            "podcast_sponsors",
            "podcast_episode_sponsors",
            "podcast_downloads",
            "podcast_requests",
        ],
    ),
    (
        1044,
        "portfolio",
        &[
            "portfolio_projects",
            "portfolio_project_categories",
            "portfolio_project_services",
            "portfolio_services",
            "portfolio_clients",
            "portfolio_entries",
            "portfolio_skills",
            "portfolio_enquiries",
        ],
    ),
    (1045, "events", &["event_venues", "events", "event_tickets", "event_registrations"]),
    (
        1046,
        "community",
        &[
            "community_groups",
            "community_group_members",
            "community_posts",
            "community_threads",
            "community_thread_members",
            "community_messages",
            "community_relations",
            "network_likes",
            "network_reports",
            "network_notifications",
            "network_profiles",
        ],
    ),
    (
        1047,
        "forums",
        &["forum_forums", "forum_topics", "forum_posts", "forum_reads", "forum_subscriptions", "forum_bookmarks"],
    ),
    (1048, "jobs", &["job_companies", "jobs", "job_applications", "job_alerts"]),
    (
        1049,
        "ims",
        &[
            "ims_sessions",
            "ims_departments",
            "ims_programs",
            "ims_sections",
            "ims_subjects",
            "ims_students",
            "ims_applications",
            "ims_timetable",
            "ims_attendance",
            "ims_exams",
            "ims_marks",
            "ims_fee_plans",
            "ims_invoices",
            "ims_payments",
        ],
    ),
];

/// Tables whose rows the migrations seed. `id`, `created_at` and
/// `updated_at` are written as expressions, so each site gets its own.
const SEEDED: &[&str] = &["settings", "site_settings", "click_connection"];

/// Seeded settings whose value is a secret made at install time, with its
/// size in bytes. Copying the value would give every site the same secret.
const RANDOM_VALUES: &[(&str, usize)] =
    &[("podcast_feed_secret", 32), ("podcast_listener_salt", 16), ("portfolio_unlock_secret", 32)];

fn random_value(bytes: usize) -> String {
    if mysql() {
        format!("LOWER(HEX(RANDOM_BYTES({bytes})))")
    } else {
        format!("lower(hex(randomblob({bytes})))")
    }
}

/// The last legacy migration.
const LAST_LEGACY: i64 = 105;

fn mysql() -> bool {
    pool::engine() == Engine::MySql
}

fn quote(v: &str) -> String {
    let v = v.replace('\'', "''");
    // MySQL reads a backslash in a string literal as an escape.
    let v = if mysql() { v.replace('\\', "\\\\") } else { v };
    format!("'{v}'")
}

async fn texts(db: &Db, sql: &str) -> Vec<String> {
    sqlx::query_scalar::<_, Text>(sql).fetch_all(db).await.unwrap().into_iter().map(|t| t.0).collect()
}

/// Every table's DDL, its indexes and its triggers, in creation order.
async fn table_ddl(db: &Db, table: &str) -> Vec<String> {
    if mysql() {
        let (_, create): (Text, Text) =
            sqlx::query_as(&format!("SHOW CREATE TABLE `{table}`")).fetch_one(db).await.unwrap();
        let create = regex_lite_strip_auto_increment(&create.0);
        let triggers: Vec<(Text, Text, Text, Text)> = sqlx::query_as(
            "SELECT TRIGGER_NAME, ACTION_TIMING, EVENT_MANIPULATION, ACTION_STATEMENT FROM information_schema.TRIGGERS \
             WHERE TRIGGER_SCHEMA = DATABASE() AND EVENT_OBJECT_TABLE = ? ORDER BY EVENT_MANIPULATION, ACTION_TIMING, ACTION_ORDER",
        )
        .bind(table)
        .fetch_all(db)
        .await
        .unwrap();
        let mut out = vec![format!("{create};")];
        for (name, timing, event, body) in triggers {
            let body = body.0.trim_end().trim_end_matches(';');
            out.push(format!(
                "CREATE TRIGGER `{}` {} {} ON `{table}` FOR EACH ROW\n{body};",
                name.0, timing.0, event.0
            ));
        }
        out
    } else {
        let rows: Vec<(String, Option<String>)> = sqlx::query_as(
            "SELECT type, sql FROM sqlite_master WHERE tbl_name = ? AND sql IS NOT NULL \
             ORDER BY CASE type WHEN 'table' THEN 0 WHEN 'index' THEN 1 ELSE 2 END, rowid",
        )
        .bind(table)
        .fetch_all(db)
        .await
        .unwrap();
        rows.into_iter().filter_map(|(_, sql)| sql).map(|s| format!("{s};")).collect()
    }
}

/// For writing a file: drop a column's ` COLLATE x` where x is the table's
/// own collation. MySQL remembers whether a collation was written out, and
/// the legacy columns inherited theirs, so spelling it out would build a
/// table that `SHOW CREATE TABLE` reports differently. A collation written
/// with `CHARACTER SET` was chosen on purpose and stays.
fn inherit_table_collation(create: &str) -> String {
    let Some(at) = create.rfind(" COLLATE=") else { return create.to_string() };
    let collation = create[at + " COLLATE=".len()..].split([' ', ';']).next().unwrap_or("");
    let column = format!(" COLLATE {collation}");
    let kept = format!("CHARACTER SET utf8mb4{column}");
    create
        .lines()
        .map(|line| {
            if line.starts_with("  `") && !line.contains(&kept) {
                line.replace(&format!("{column} "), " ").replace(&format!("{column},"), ",")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn regex_lite_strip_auto_increment(create: &str) -> String {
    // ") ENGINE=InnoDB AUTO_INCREMENT=7 DEFAULT CHARSET=…" — the counter is
    // data, not schema.
    match create.find(" AUTO_INCREMENT=") {
        Some(at) => {
            let rest = &create[at + " AUTO_INCREMENT=".len()..];
            let end = rest.find(' ').unwrap_or(rest.len());
            format!("{}{}", &create[..at], &rest[end..])
        }
        None => create.to_string(),
    }
}

async fn columns(db: &Db, table: &str) -> Vec<String> {
    if mysql() {
        texts(db, &format!(
            "SELECT COLUMN_NAME FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = '{table}' ORDER BY ORDINAL_POSITION"
        ))
        .await
    } else {
        texts(db, &format!("SELECT name FROM pragma_table_info('{table}') ORDER BY cid")).await
    }
}

/// A seeded table's rows as text, `None` for NULL, ordered so two databases
/// compare. `generated` columns come back as `None` too when `blank` is set.
async fn rows(db: &Db, table: &str, blank_generated: bool) -> (Vec<String>, Vec<Vec<Option<String>>>) {
    let cols = columns(db, table).await;
    let cast = if mysql() { "CHAR" } else { "TEXT" };
    let select = cols
        .iter()
        .map(|c| {
            if blank_generated && is_generated(table, c) {
                "NULL".to_string()
            } else {
                format!("CAST(`{c}` AS {cast})")
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let order = if cols.iter().any(|c| c == "key") { "`key`" } else { "1" };
    let raw = sqlx::query(&format!("SELECT {select} FROM `{table}` ORDER BY {order}")).fetch_all(db).await.unwrap();
    use sqlx::Row;
    let mut data: Vec<Vec<Option<String>>> = raw
        .iter()
        .map(|r| (0..cols.len()).map(|i| r.try_get::<Option<Text>, _>(i).unwrap().map(|t| t.0)).collect())
        .collect();
    if blank_generated {
        let (key, value) = (cols.iter().position(|c| c == "key"), cols.iter().position(|c| c == "value"));
        if let (Some(k), Some(v)) = (key, value) {
            for row in &mut data {
                if let Some((_, bytes)) = RANDOM_VALUES.iter().find(|(name, _)| row[k].as_deref() == Some(name)) {
                    let len = row[v].as_ref().map_or(0, String::len);
                    assert_eq!(len, bytes * 2, "{:?} holds a fresh secret", row[k]);
                    row[v] = None;
                }
            }
        }
    }
    (cols, data)
}

fn is_generated(table: &str, column: &str) -> bool {
    table != "click_connection" && matches!(column, "id" | "created_at" | "updated_at")
}

fn expression(column: &str) -> &'static str {
    match (column, mysql()) {
        ("id", false) => "lower(hex(randomblob(12)))",
        ("id", true) => "LOWER(HEX(RANDOM_BYTES(12)))",
        (_, false) => "datetime('now')",
        (_, true) => "UTC_TIMESTAMP()",
    }
}

async fn seed_sql(db: &Db, table: &str) -> String {
    let (cols, data) = rows(db, table, false).await;
    if data.is_empty() {
        return String::new();
    }
    let head = format!(
        "INSERT INTO `{table}` ({}) VALUES\n",
        cols.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>().join(", ")
    );
    let mut out = String::new();
    for chunk in data.chunks(50) {
        out.push_str(&head);
        let lines: Vec<String> = chunk
            .iter()
            .map(|row| {
                let vals: Vec<String> = cols
                    .iter()
                    .zip(row)
                    .map(|(c, v)| {
                        let random = RANDOM_VALUES.iter().find(|(name, _)| {
                            c == "value"
                                && cols.iter().position(|k| k == "key").and_then(|k| row[k].as_deref()) == Some(name)
                        });
                        if let Some((_, bytes)) = random {
                            random_value(*bytes)
                        } else if is_generated(table, c) {
                            expression(c).to_string()
                        } else {
                            v.as_deref().map(quote).unwrap_or_else(|| "NULL".into())
                        }
                    })
                    .collect();
                format!("({})", vals.join(", "))
            })
            .collect();
        out.push_str(&lines.join(",\n"));
        out.push_str(";\n");
    }
    out
}

/// Writes `migrations/<engine>/10NN_<name>.sql` from a legacy-built
/// database. Run once per engine; see the module docs.
#[tokio::test]
#[ignore]
async fn generate() {
    if std::env::var("SQUASH_WRITE").is_err() {
        return;
    }
    let test = connect_test_at(LAST_LEGACY).await.unwrap();
    let db = test.pool();
    let engine = if mysql() { "mysql" } else { "sqlite" };
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations").join(engine);
    let mut all: Vec<String> = texts(&db, if mysql() {
        "SELECT TABLE_NAME FROM information_schema.TABLES WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME <> '_sqlx_migrations'"
    } else {
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name <> '_sqlx_migrations'"
    })
    .await;
    all.sort();
    let mut grouped: Vec<&str> = GROUPS.iter().flat_map(|(_, _, t)| t.iter().copied()).collect();
    grouped.sort();
    assert_eq!(all, grouped, "GROUPS must name every table exactly once");

    // Click's triggers sit on members, subscriptions and email tables but are
    // Click's: they belong in its file, after the tables they watch.
    let mut click_triggers = Vec::new();
    let mut bodies = Vec::new();
    for (_, name, tables) in GROUPS {
        let mut body = String::new();
        for table in *tables {
            body.push('\n');
            for stmt in table_ddl(&db, table).await {
                let stmt = if mysql() { inherit_table_collation(&stmt) } else { stmt };
                let click = stmt.starts_with("CREATE TRIGGER") && stmt.contains("click_") && *name != "click";
                if click {
                    click_triggers.push(stmt);
                } else {
                    body.push_str(&stmt);
                    body.push('\n');
                }
            }
        }
        bodies.push(body);
    }
    for ((version, name, tables), mut body) in GROUPS.iter().zip(bodies) {
        if *name == "click" {
            body.push('\n');
            for stmt in &click_triggers {
                body.push_str(stmt);
                body.push('\n');
            }
        }
        let mut sql = format!(
            "-- {name}: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.\n\
             -- Do not edit; add a new migration instead.\n"
        );
        if mysql() {
            // Tables reference ones in later files; MySQL checks that at
            // CREATE time, SQLite does not.
            sql.push_str("SET FOREIGN_KEY_CHECKS = 0;\n");
        }
        sql.push_str(&body);
        for table in tables.iter().filter(|t| SEEDED.contains(t)) {
            let seed = seed_sql(&db, table).await;
            if !seed.is_empty() {
                sql.push('\n');
                sql.push_str(&seed);
            }
        }
        if mysql() {
            sql.push_str("\nSET FOREIGN_KEY_CHECKS = 1;\n");
        }
        std::fs::write(dir.join(format!("{version}_{name}.sql")), sql).unwrap();
    }
}

/// Everything that defines the schema, in a form two databases can compare.
async fn schema(db: &Db) -> Vec<String> {
    let mut out = Vec::new();
    for (_, _, tables) in GROUPS {
        for table in *tables {
            out.extend(table_ddl(db, table).await);
        }
    }
    if !mysql() {
        // implicit indexes (UNIQUE, PRIMARY KEY) have no SQL; their names do
        out.extend(
            texts(
                db,
                "SELECT name FROM sqlite_master WHERE sql IS NULL AND name NOT LIKE 'sqlite_sequence' ORDER BY name",
            )
            .await,
        );
    }
    out
}

async fn seeds(db: &Db) -> Vec<(Vec<String>, Vec<Vec<Option<String>>>)> {
    let mut out = Vec::new();
    for table in SEEDED {
        out.push(rows(db, table, true).await);
    }
    out
}

/// The squashed files build exactly what the legacy migrations built:
/// every table, column, index, trigger and seeded row.
#[tokio::test]
async fn squashed_files_build_the_legacy_schema() {
    let legacy = connect_test_at(LAST_LEGACY).await.unwrap();
    // Up to the last squashed file: later migrations change the schema.
    let squashed = connect_test_at(LAST_SQUASHED).await.unwrap();
    let (a, b) = (schema(&legacy.pool()).await, schema(&squashed.pool()).await);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x, y);
    }
    assert_eq!(seeds(&legacy.pool()).await, seeds(&squashed.pool()).await);
}

/// The squashed migrations are what a fresh database runs.
#[tokio::test]
async fn a_fresh_database_is_on_the_squashed_ledger_only() {
    let test = connect_test().await.unwrap();
    let versions: Vec<i64> = sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
        .fetch_all(&test.pool())
        .await
        .unwrap();
    let expected: Vec<i64> = GROUPS.iter().map(|(v, ..)| *v).collect();
    assert_eq!(versions[..expected.len()], expected[..]);
    // Anything after the squash is a new migration, never a legacy one.
    assert!(versions[expected.len()..].iter().all(|v| *v > LAST_SQUASHED), "{versions:?}");
}

/// A site that last ran a legacy migration — here 0078, where the pro
/// tenants were deployed — catches up on the archive, moves to the squashed
/// ledger, keeps its rows, and ends with the same schema as a fresh site.
#[tokio::test]
async fn a_legacy_database_moves_onto_the_squashed_ledger() {
    let test = connect_test_at(78).await.unwrap();
    let db = test.pool();
    sqlx::query("INSERT INTO tags (id, name, slug, visibility, created_at, updated_at) VALUES ('t1', 'Kept', 'kept', 'public', '2026-01-01 00:00:00', '2026-01-01 00:00:00')")
        .execute(&db)
        .await
        .unwrap();
    migrate(&db).await.unwrap();
    let min: i64 = sqlx::query_scalar("SELECT MIN(version) FROM _sqlx_migrations").fetch_one(&db).await.unwrap();
    assert!(min > SQUASHED_FROM, "no legacy version is left in the ledger");
    // Its ledger is a fresh site's: the squashed files, then every later
    // migration, which must have run rather than been marked as applied.
    let ledger = |pool: Db| async move {
        sqlx::query_scalar::<_, i64>("SELECT version FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&pool)
            .await
            .unwrap()
    };
    let fresh = connect_test().await.unwrap();
    assert_eq!(ledger(db.clone()).await, ledger(fresh.pool()).await);
    let kept: String = sqlx::query_scalar("SELECT name FROM tags WHERE id = 't1'").fetch_one(&db).await.unwrap();
    assert_eq!(kept, "Kept");

    // Starting again finds nothing to do, and checksums still match.
    migrate(&db).await.unwrap();

    assert_eq!(schema(&db).await, schema(&fresh.pool()).await);
}

/// Each new site makes its own secrets; the squashed seed must not carry one.
#[tokio::test]
async fn every_new_site_gets_its_own_secrets() {
    let (a, b) = (connect_test().await.unwrap(), connect_test().await.unwrap());
    for (key, _) in RANDOM_VALUES {
        let sql = format!("SELECT value FROM site_settings WHERE `key` = '{key}'");
        let x: Text = sqlx::query_scalar(&sql).fetch_one(&a.pool()).await.unwrap();
        let y: Text = sqlx::query_scalar(&sql).fetch_one(&b.pool()).await.unwrap();
        assert_ne!(x.0, y.0, "{key}");
    }
}

/// Converts a real SQLite database file in place and checks the result has
/// the fresh schema. Point it at a *copy*:
/// `SQUASH_DB=/tmp/copy.db cargo test -p vuuut-db --test squash -- --ignored a_real_database`
#[tokio::test]
#[ignore]
async fn a_real_database_converts() {
    let Ok(path) = std::env::var("SQUASH_DB") else { return };
    let db = vuuut_db::connect(std::path::Path::new(&path)).await.unwrap();
    let min: i64 = sqlx::query_scalar("SELECT MIN(version) FROM _sqlx_migrations").fetch_one(&db).await.unwrap();
    assert!(min > SQUASHED_FROM);
    let fresh = vuuut_db::connect_in_memory().await.unwrap();
    assert_eq!(schema(&db).await, schema(&fresh).await);
}
