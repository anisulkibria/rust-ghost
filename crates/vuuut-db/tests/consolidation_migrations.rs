//! One test per data-moving migration of the table consolidation
//! (`docs/table-consolidation.md`). Each builds a database as it was before
//! the migration, puts rows in the old shape, migrates, and checks every row
//! arrived where it should. Runs on MySQL too with `VUUUT_TEST_MYSQL_URL`.
use vuuut_db::{
    connect_test_at,
    pool::{migrate, migrate_to},
    settings_store, SettingsCache,
};

/// 0089: every non-Ghost setting moves from `settings` to `site_settings`
/// with its id, group, value, type and flags; Ghost's own keys stay.
#[tokio::test]
async fn m0089_moves_every_vuuut_setting_and_keeps_ghosts() {
    let test = connect_test_at(88).await.unwrap();
    let db = test.pool();
    // A setting saved on an old site, flags and all.
    sqlx::query("UPDATE settings SET value = 'saved-shop', flags = 'X' WHERE `key` = 'ecom_base_path'")
        .execute(&db)
        .await
        .unwrap();
    // Ghost's keys come from startup seeding, not migrations; add one the
    // way an old site has it.
    sqlx::query(
        "INSERT INTO settings (id, `group`, `key`, value, type, created_at) \
         VALUES ('title-row', 'site', 'title', 'My site', 'string', '2026-01-01 00:00:00')",
    )
    .execute(&db)
    .await
    .unwrap();
    let before: Vec<(String, String, String)> =
        sqlx::query_as("SELECT id, `key`, `group` FROM settings ORDER BY `key`").fetch_all(&db).await.unwrap();
    let ghost_before = before.iter().filter(|r| settings_store::is_ghost(&r.1)).count();
    assert!(before.len() > ghost_before, "an 0088 database has vuuut settings to move");

    migrate_to(&db, 89).await.unwrap();

    let ghost: Vec<String> = sqlx::query_scalar("SELECT `key` FROM settings").fetch_all(&db).await.unwrap();
    assert!(ghost.iter().all(|k| settings_store::is_ghost(k)), "only Ghost keys stay in settings");
    assert_eq!(ghost.len(), ghost_before);
    let moved: Vec<(String, String, String)> =
        sqlx::query_as("SELECT id, `key`, `group` FROM site_settings ORDER BY `key`").fetch_all(&db).await.unwrap();
    assert_eq!(moved.len() + ghost.len(), before.len(), "no setting lost or duplicated");
    for row in &moved {
        assert!(before.contains(row), "{} kept its id and group", row.1);
    }
    let (value, flags): (vuuut_db::types::Text, Option<String>) =
        sqlx::query_as("SELECT value, flags FROM site_settings WHERE `key` = 'ecom_base_path'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!((value.0.as_str(), flags.as_deref()), ("saved-shop", Some("X")));

    // And the cache sees both tables as one.
    let cache = SettingsCache::load(&db).await.unwrap();
    assert_eq!(cache.get_str("title").as_deref(), Some("My site"));
    assert_eq!(cache.get_str("ecom_base_path").as_deref(), Some("saved-shop"));
}

/// Writes go to the table that owns the key, and a secret never reaches the
/// cache or the general settings list.
#[tokio::test]
async fn settings_route_by_key_and_secrets_stay_out_of_general_reads() {
    let test = vuuut_db::connect_test().await.unwrap();
    let db = test.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    vuuut_db::repos::settings::upsert(&db, "brand_new_tool_key", "v", "string").await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_settings WHERE `key` = 'brand_new_tool_key'")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, 1);
    let cache = SettingsCache::load(&db).await.unwrap();
    cache.set(&db, "title", &serde_json::json!("Renamed")).await.unwrap();
    let title: vuuut_db::types::Text =
        sqlx::query_scalar("SELECT value FROM settings WHERE `key` = 'title'").fetch_one(&db).await.unwrap();
    assert_eq!(title.0, "Renamed");

    settings_store::set_secret(&db, "caching", "test_secret_token", "s3cr3t").await.unwrap();
    assert_eq!(settings_store::secret(&db, "test_secret_token").await.as_deref(), Some("s3cr3t"));
    let cache = SettingsCache::load(&db).await.unwrap();
    assert_eq!(cache.get("test_secret_token"), None, "a secret reached the cache");
    let all = vuuut_db::repos::settings::all(&db).await.unwrap();
    assert!(all.iter().all(|s| s.key != "test_secret_token"), "a secret reached settings::all");
}

/// 0090: the five one-row config tables become `site_settings` rows, with
/// their secrets flagged and kept out of every general read.
#[tokio::test]
async fn m0090_moves_the_config_tables_into_settings() {
    let test = connect_test_at(89).await.unwrap();
    let db = test.pool();
    let q = |sql: &'static str| sqlx::query(sql);
    q("UPDATE forms_config SET notify_enabled = 0, notify_emails = 'a@b.c', store_ip = 0, retention_days = 30, secret = 'form-secret' WHERE id = 1")
        .execute(&db).await.unwrap();
    q("INSERT INTO crm_config (id, data, updated_at) VALUES (1, '{\"pipeline\":[]}', '2026-01-01 00:00:00')")
        .execute(&db)
        .await
        .unwrap();
    q("UPDATE podcast_config SET secret = 'feed-secret', salt = 'feed-salt' WHERE id = 1").execute(&db).await.unwrap();
    q("UPDATE portfolio_config SET secret = 'unlock-secret' WHERE id = 1").execute(&db).await.unwrap();
    q("INSERT INTO cdn_config (id, provider, zone, token, last_purge, last_error, updated_at) \
       VALUES ('default', 'cloudflare', 'zone-1', 'cdn-token', '2026-02-02 00:00:00', 'boom', '2026-01-01 00:00:00')")
    .execute(&db)
    .await
    .unwrap();

    migrate(&db).await.unwrap();

    use vuuut_db::repos;
    let forms = repos::forms::config(&db).await.unwrap();
    assert!(!forms.notify_enabled && !forms.store_ip);
    assert_eq!((forms.notify_emails.as_str(), forms.retention_days), ("a@b.c", 30));
    assert_eq!(repos::forms::signing_secret(&db).await.unwrap(), "form-secret");
    assert_eq!(settings_store::get(&db, "crm_config").await.as_deref(), Some("{\"pipeline\":[]}"));
    assert_eq!(repos::podcast::config(&db).await, ("feed-secret".to_string(), "feed-salt".to_string()));
    assert_eq!(repos::portfolio::secret(&db).await, "unlock-secret");
    let cdn = repos::caching::cdn(&db).await.expect("the CDN connection survived");
    assert_eq!((cdn.zone.as_str(), cdn.token.as_str(), cdn.last_error.as_str()), ("zone-1", "cdn-token", "boom"));
    assert_eq!(cdn.last_purge.as_deref(), Some("2026-02-02 00:00:00"));

    // No secret is visible to the cache or the general settings list.
    let cache = SettingsCache::load(&db).await.unwrap();
    let all = repos::settings::all(&db).await.unwrap();
    for key in
        ["forms_signing_secret", "podcast_feed_secret", "podcast_listener_salt", "portfolio_unlock_secret", "cdn_token"]
    {
        assert_eq!(cache.get(key), None, "{key} reached the cache");
        assert!(all.iter().all(|s| s.key != key), "{key} reached settings::all");
    }
    // And the old tables are gone.
    for t in ["forms_config", "crm_config", "podcast_config", "portfolio_config", "cdn_config"] {
        assert!(sqlx::query(&format!("SELECT 1 FROM {t}")).fetch_optional(&db).await.is_err(), "{t} still exists");
    }
}

/// A fresh site (no rows yet) gets working defaults and makes its secrets on
/// first use; forgetting the CDN removes every trace of it.
#[tokio::test]
async fn config_defaults_and_first_use_secrets() {
    let test = vuuut_db::connect_test().await.unwrap();
    let db = test.pool();
    use vuuut_db::repos;
    let forms = repos::forms::config(&db).await.unwrap();
    assert!(forms.notify_enabled && forms.store_ip && forms.retention_days == 0);
    let s1 = repos::forms::signing_secret(&db).await.unwrap();
    assert_eq!(s1.len(), 64);
    assert_eq!(repos::forms::signing_secret(&db).await.unwrap(), s1, "the secret is stable");
    assert!(repos::caching::cdn(&db).await.is_none());
    repos::caching::save_cdn(&db, "z", Some("t")).await.unwrap();
    repos::caching::save_cdn(&db, "z2", None).await.unwrap();
    let cdn = repos::caching::cdn(&db).await.unwrap();
    assert_eq!((cdn.zone.as_str(), cdn.token.as_str()), ("z2", "t"), "a blank token keeps the stored one");
    repos::caching::forget_cdn(&db).await.unwrap();
    assert!(repos::caching::cdn(&db).await.is_none());
}

/// 0091: the ActivityPub key moves from `federation_keys` into
/// `signing_keys` as its own row, next to the token key and unchanged.
#[tokio::test]
async fn m0091_moves_the_publication_key_into_signing_keys() {
    let test = connect_test_at(90).await.unwrap();
    let db = test.pool();
    sqlx::query("INSERT INTO signing_keys (id, private_pem, public_pem, created_at) VALUES ('identity', 'tok-priv', 'tok-pub', '2026-01-01 00:00:00')")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO federation_keys (id, private_pem, public_pem, created_at) VALUES ('publication', 'ap-priv', 'ap-pub', '2026-02-02 00:00:00')")
        .execute(&db).await.unwrap();

    migrate_to(&db, 91).await.unwrap();

    let rows: Vec<(String, String, String, String)> =
        sqlx::query_as("SELECT id, private_pem, public_pem, created_at FROM signing_keys ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(
        rows,
        vec![
            ("identity".into(), "tok-priv".into(), "tok-pub".into(), "2026-01-01 00:00:00".into()),
            ("publication".into(), "ap-priv".into(), "ap-pub".into(), "2026-02-02 00:00:00".into()),
        ],
        "two keys, each kept as it was"
    );
    let old = sqlx::query("SELECT 1 FROM federation_keys").fetch_optional(&db).await;
    assert!(old.is_err(), "federation_keys is gone");
}

/// 0092: `article_gift_links` is gone; live gift links are untouched.
#[tokio::test]
async fn m0092_drops_article_gift_links_and_keeps_live_links() {
    let test = connect_test_at(91).await.unwrap();
    let db = test.pool();
    sqlx::query("INSERT INTO posts (id, uuid, title, slug, type, status, visibility, created_at) VALUES ('p1', 'u1', 'P', 'p', 'post', 'published', 'public', '2026-01-01 00:00:00')")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO gift_links (token, post_id, created_at) VALUES ('t1', 'p1', '2026-01-01 00:00:00')")
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO post_gift_links (post_id, gift_link_token, created_at) VALUES ('p1', 't1', '2026-01-01 00:00:00')",
    )
    .execute(&db)
    .await
    .unwrap();

    migrate_to(&db, 92).await.unwrap();

    assert!(vuuut_db::repos::gift_links::valid(&db, "p1", "t1").await.unwrap());
    let old = sqlx::query("SELECT 1 FROM article_gift_links").fetch_optional(&db).await;
    assert!(old.is_err(), "article_gift_links is gone");
}

/// 0093: both gift queues land in `gift_jobs`, each row with its kind and
/// its retry state intact.
#[tokio::test]
async fn m0093_merges_the_gift_queues_into_gift_jobs() {
    let test = connect_test_at(92).await.unwrap();
    let db = test.pool();
    sqlx::query("INSERT INTO scheduled_gift_deliveries (token, deliver_at, sent_at, attempts, last_error, last_attempt_at) VALUES ('g1', '2026-03-01 09:00:00', NULL, 2, 'smtp down', '2026-03-01 09:05:00')")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO gift_reminders (token, due_at, sent_at, claimed_at, attempts) VALUES ('g1', '2026-04-01 00:00:00', '2026-04-01 00:01:00', '2026-04-01 00:00:30', 1)")
        .execute(&db).await.unwrap();

    migrate_to(&db, 93).await.unwrap();

    let rows: Vec<(String, String, String, Option<String>, Option<String>, i64, Option<String>)> = sqlx::query_as(
        "SELECT token, kind, due_at, sent_at, claimed_at, attempts, last_error FROM gift_jobs ORDER BY kind",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        rows,
        vec![
            (
                "g1".into(),
                "deliver".into(),
                "2026-03-01 09:00:00".into(),
                None,
                Some("2026-03-01 09:05:00".into()),
                2,
                Some("smtp down".into())
            ),
            (
                "g1".into(),
                "remind".into(),
                "2026-04-01 00:00:00".into(),
                Some("2026-04-01 00:01:00".into()),
                Some("2026-04-01 00:00:30".into()),
                1,
                None
            ),
        ]
    );
    for old in ["scheduled_gift_deliveries", "gift_reminders"] {
        let gone = sqlx::query(&format!("SELECT 1 FROM {old}")).fetch_optional(&db).await;
        assert!(gone.is_err(), "{old} is gone");
    }
}

/// 0094: a product's provider ids and an order's hosted checkout move onto
/// the product and the order; `ecom_files.stored` is renamed.
#[tokio::test]
async fn m0094_moves_the_shop_side_tables_onto_their_parents() {
    let test = connect_test_at(93).await.unwrap();
    let db = test.pool();
    sqlx::query("INSERT INTO ecom_products (id, handle, title, description_lexical, description_html, created_at, updated_at) VALUES \
                 ('pr1', 'p1', 'P1', '', '', '2026-01-01', '2026-01-01'), ('pr2', 'p2', 'P2', '', '', '2026-01-01', '2026-01-01')")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO ecom_payment_products (product_id, polar_product, gumroad_product) VALUES ('pr1', 'polar-1', 'gum-1')")
        .execute(&db).await.unwrap();
    for (id, number) in [("o1", 1001), ("o2", 1002), ("o3", 1003)] {
        sqlx::query("INSERT INTO ecom_orders (id, number, token, email, created_at, updated_at) VALUES (?, ?, ?, 'a@b.c', '2026-01-01', '2026-01-01')")
            .bind(id).bind(number).bind(format!("tok-{id}")).execute(&db).await.unwrap();
    }
    sqlx::query("INSERT INTO ecom_hosted_payments (order_id, provider, product_id, checkout_id, checkout_url, receipt_id) VALUES \
                 ('o1', 'polar', 'polar-1', 'ck1', 'https://pay.example/ck1', 'rc1'), ('o2', 'polar', 'polar-1', '', '', NULL)")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO ecom_files (id, product_id, name, filename, `stored`, size_bytes, content_type, position, created_at) VALUES ('f1', 'pr1', 'Book', 'book.pdf', 'f1', 10, 'application/pdf', 0, '2026-01-01')")
        .execute(&db).await.unwrap();

    migrate_to(&db, 94).await.unwrap();

    let products: Vec<(String, String, String)> =
        sqlx::query_as("SELECT id, polar_product, gumroad_product FROM ecom_products ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(products, vec![("pr1".into(), "polar-1".into(), "gum-1".into()), ("pr2".into(), "".into(), "".into())]);
    let orders: Vec<(String, Option<String>, Option<String>, String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, hosted_provider, hosted_product_id, hosted_checkout_id, hosted_checkout_url, hosted_receipt_id FROM ecom_orders ORDER BY id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        orders,
        vec![
            (
                "o1".into(),
                Some("polar".into()),
                Some("polar-1".into()),
                "ck1".into(),
                "https://pay.example/ck1".into(),
                Some("rc1".into())
            ),
            ("o2".into(), Some("polar".into()), Some("polar-1".into()), "".into(), "".into(), None),
            ("o3".into(), None, None, "".into(), "".into(), None),
        ]
    );
    // A receipt can still be claimed only once per provider.
    let again = sqlx::query("UPDATE ecom_orders SET hosted_receipt_id = 'rc1' WHERE id = 'o2'").execute(&db).await;
    assert!(again.is_err(), "the receipt is unique per provider");
    let stored: String =
        sqlx::query_scalar("SELECT stored_name FROM ecom_files WHERE id = 'f1'").fetch_one(&db).await.unwrap();
    assert_eq!(stored, "f1");
    for old in ["ecom_payment_products", "ecom_hosted_payments"] {
        assert!(sqlx::query(&format!("SELECT 1 FROM {old}")).fetch_optional(&db).await.is_err(), "{old} is gone");
    }
}

/// 0095: `event_registrations.lines` is renamed `ticket_lines`, value kept.
#[tokio::test]
async fn m0095_renames_the_registration_lines_column() {
    let test = connect_test_at(94).await.unwrap();
    let db = test.pool();
    let cols: Vec<String> = column_names(&db, "event_registrations").await;
    assert!(cols.iter().any(|c| c == "lines") && !cols.iter().any(|c| c == "ticket_lines"));

    migrate_to(&db, 95).await.unwrap();

    let cols: Vec<String> = column_names(&db, "event_registrations").await;
    assert!(cols.iter().any(|c| c == "ticket_lines") && !cols.iter().any(|c| c == "lines"));
}

/// A table's column names on either engine.
async fn column_names(db: &vuuut_db::Db, table: &str) -> Vec<String> {
    match vuuut_db::pool::engine() {
        vuuut_core::database::Engine::Sqlite => {
            sqlx::query_scalar(&format!("SELECT name FROM pragma_table_info('{table}')")).fetch_all(db).await.unwrap()
        }
        vuuut_core::database::Engine::MySql => sqlx::query_scalar(
            "SELECT CAST(COLUMN_NAME AS CHAR(64)) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ?",
        )
        .bind(table)
        .fetch_all(db)
        .await
        .unwrap(),
    }
}

/// 0096: a custom grade scale moves into `site_settings` and reads back the
/// same; a site that kept the default gets no row and still uses it.
#[tokio::test]
async fn m0096_moves_the_grade_scale_into_settings() {
    use vuuut_db::repos::ims;
    // A site with a custom scale.
    let test = connect_test_at(95).await.unwrap();
    let db = test.pool();
    sqlx::query("INSERT INTO ims_grades (id, letter, min_percent, point, remark, created_at, updated_at) VALUES \
                 ('g1', 'P', 50, 1.0, 'Pass', '2026-01-01', '2026-01-01'), ('g2', 'D', 80, 2.5, '', '2026-01-01', '2026-01-01')")
        .execute(&db).await.unwrap();
    migrate_to(&db, 96).await.unwrap();
    let scale = ims::stored_scale(&db).await;
    let got: Vec<(String, i64, f64, String)> =
        scale.into_iter().map(|g| (g.letter, g.min_percent, g.point, g.remark)).collect();
    assert_eq!(got, vec![("D".into(), 80, 2.5, "".into()), ("P".into(), 50, 1.0, "Pass".into())]);
    assert!(sqlx::query("SELECT 1 FROM ims_grades").fetch_optional(&db).await.is_err(), "ims_grades is gone");

    // A site on the default scale.
    let test = connect_test_at(95).await.unwrap();
    let db = test.pool();
    migrate_to(&db, 96).await.unwrap();
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_settings WHERE `key` = 'ims_grade_scale'")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(rows, 0);
    assert!(ims::stored_scale(&db).await.is_empty(), "no row means the default");
}

/// 0097: the workflow history and the permissions change log land in
/// `actions` and read back through their repos unchanged.
#[tokio::test]
async fn m0097_moves_the_two_logs_into_actions() {
    use vuuut_db::repos::{staff_roles, workflows};
    let test = connect_test_at(96).await.unwrap();
    let db = test.pool();
    sqlx::query(
        "INSERT INTO workflow_events (id, post_id, actor_id, kind, detail, created_at) VALUES \
                 ('we1', 'post1', 'u1', 'moved', 'Draft → Review', '2026-01-01 10:00:00'), \
                 ('we2', 'post1', 'u1', 'note', '', '2026-01-02 10:00:00')",
    )
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO permission_events (id, actor_id, actor_name, action, subject, detail, created_at) VALUES \
                 ('pe1', 'u2', 'Gone Person', 'role.grants', 'editor', 'can: \"posts\"', '2026-01-03 10:00:00')",
    )
    .execute(&db)
    .await
    .unwrap();

    migrate_to(&db, 97).await.unwrap();

    let ev = workflows::events(&db, "post1", 10).await;
    let got: Vec<(String, String, String, String, String)> =
        ev.into_iter().map(|e| (e.id, e.post_id, e.kind, e.detail, e.created_at)).collect();
    assert_eq!(
        got,
        vec![
            ("we2".into(), "post1".into(), "note".into(), "".into(), "2026-01-02 10:00:00".into()),
            ("we1".into(), "post1".into(), "moved".into(), "Draft → Review".into(), "2026-01-01 10:00:00".into()),
        ]
    );
    let (log, total) = staff_roles::events(&db, 10, 0).await;
    assert_eq!(total, 1);
    let e = &log[0];
    assert_eq!(
        (
            e.id.as_str(),
            e.actor_id.as_str(),
            e.actor_name.as_str(),
            e.action.as_str(),
            e.subject.as_str(),
            e.detail.as_str()
        ),
        ("pe1", "u2", "Gone Person", "role.grants", "editor", "can: \"posts\"")
    );
    // New lines go to the same place.
    workflows::record(&db, "post1", "u1", "assigned", "to Sam").await;
    staff_roles::log(&db, "u1", "Owner", "role.reset", "author", "").await;
    assert_eq!(workflows::recent_events(&db, 10).await.len(), 3);
    assert_eq!(staff_roles::events(&db, 10, 0).await.1, 2);
    for old in ["workflow_events", "permission_events"] {
        assert!(sqlx::query(&format!("SELECT 1 FROM {old}")).fetch_optional(&db).await.is_err(), "{old} is gone");
    }
}

/// 0098: the seven category tables become `categories`, each row with its
/// app, id and fields; a duplicate notice slug within a board is made unique;
/// demo content's `table:id` records follow the rows.
#[tokio::test]
async fn m0098_merges_the_category_tables() {
    let test = connect_test_at(97).await.unwrap();
    let db = test.pool();
    let t = "'2026-01-01 00:00:00'";
    for (table, id, extra_cols, extra_vals) in [
        ("booking_categories", "b1", "", ""),
        ("directory_categories", "d1", ", image", ", '/d.png'"),
        ("job_categories", "j1", "", ""),
        ("lms_categories", "l1", ", image", ", '/l.png'"),
        ("portfolio_categories", "p1", "", ""),
        ("property_types", "t1", ", image", ", '/t.png'"),
    ] {
        sqlx::query(&format!(
            "INSERT INTO {table} (id, name, slug, description, tint, sort_order, created_at, updated_at{extra_cols}) \
             VALUES ('{id}', 'Name {id}', 'same-slug', 'About {id}', 'green', 3, {t}, {t}{extra_vals})"
        ))
        .execute(&db)
        .await
        .unwrap();
    }
    for (id, board) in [("n1", "board1"), ("n2", "board1"), ("n3", "board2")] {
        sqlx::query(&format!(
            "INSERT INTO notice_categories (id, board_id, name, slug, created_at, updated_at) VALUES ('{id}', '{board}', 'Exams', 'exams', {t}, {t})"
        ))
        .execute(&db)
        .await
        .unwrap();
    }
    sqlx::query("INSERT INTO dummy_batches (id, label, summary, created_by, created_at) VALUES ('batch1', 'Demo', '', 'u1', '2026-01-01 00:00:00')")
        .execute(&db).await.unwrap();
    sqlx::query(
        "INSERT INTO dummy_items (id, batch_id, kind, item_id, fingerprint, created_at) VALUES \
                 ('i1', 'batch1', 'tool_row', 'booking_categories:b1', '', '2026-01-01 00:00:00'), \
                 ('i2', 'batch1', 'tool_row', 'booking_services:s1', '', '2026-01-01 00:00:00')",
    )
    .execute(&db)
    .await
    .unwrap();

    migrate_to(&db, 98).await.unwrap();

    let rows: Vec<(String, String, String, String, String, String, String, String, i64)> = sqlx::query_as(
        "SELECT id, app, board_id, name, slug, description, tint, image, sort_order FROM categories ORDER BY id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    let apps: Vec<(&str, &str)> = rows.iter().map(|r| (r.0.as_str(), r.1.as_str())).collect();
    assert_eq!(
        apps,
        vec![
            ("b1", "booking"),
            ("d1", "directory"),
            ("j1", "jobs"),
            ("l1", "lms"),
            ("n1", "notices"),
            ("n2", "notices"),
            ("n3", "notices"),
            ("p1", "portfolio"),
            ("t1", "properties")
        ]
    );
    let d1 = rows.iter().find(|r| r.0 == "d1").unwrap();
    assert_eq!(
        (d1.3.as_str(), d1.4.as_str(), d1.5.as_str(), d1.6.as_str(), d1.7.as_str(), d1.8),
        ("Name d1", "same-slug", "About d1", "green", "/d.png", 3)
    );
    let notices: Vec<(String, String, String)> =
        rows.iter().filter(|r| r.1 == "notices").map(|r| (r.0.clone(), r.2.clone(), r.4.clone())).collect();
    assert_eq!(
        notices,
        vec![
            ("n1".into(), "board1".into(), "exams".into()),
            ("n2".into(), "board1".into(), "exams-n2".into()),
            ("n3".into(), "board2".into(), "exams".into()),
        ],
        "a duplicate within a board is renamed; the same slug on another board is fine"
    );
    let items: Vec<String> =
        sqlx::query_scalar("SELECT item_id FROM dummy_items ORDER BY id").fetch_all(&db).await.unwrap();
    assert_eq!(items, vec!["categories:b1".to_string(), "booking_services:s1".to_string()]);
    // The same slug in one app is refused; in two apps it's fine.
    let dup = sqlx::query("INSERT INTO categories (id, app, name, slug, created_at, updated_at) VALUES ('x', 'jobs', 'X', 'same-slug', '2026-01-01', '2026-01-01')")
        .execute(&db).await;
    assert!(dup.is_err());
    for old in [
        "booking_categories",
        "directory_categories",
        "job_categories",
        "lms_categories",
        "portfolio_categories",
        "property_types",
        "notice_categories",
    ] {
        assert!(sqlx::query(&format!("SELECT 1 FROM {old}")).fetch_optional(&db).await.is_err(), "{old} is gone");
    }
}

#[tokio::test]
async fn m0099_merges_community_follows_and_blocks() {
    let test = connect_test_at(98).await.unwrap();
    let db = test.pool();
    sqlx::query("INSERT INTO community_follows (follower_id, followed_id, created_at) VALUES ('a', 'b', '2026-01-01 00:00:00'), ('b', 'a', '2026-01-02 00:00:00')")
        .execute(&db).await.unwrap();
    sqlx::query(
        "INSERT INTO community_blocks (blocker_id, blocked_id, created_at) VALUES ('a', 'b', '2026-01-03 00:00:00')",
    )
    .execute(&db)
    .await
    .unwrap();

    migrate_to(&db, 99).await.unwrap();

    let rows: Vec<(String, String, String, String)> =
        sqlx::query_as("SELECT kind, from_id, to_id, created_at FROM community_relations ORDER BY kind, from_id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(
        rows,
        vec![
            ("block".into(), "a".into(), "b".into(), "2026-01-03 00:00:00".into()),
            ("follow".into(), "a".into(), "b".into(), "2026-01-01 00:00:00".into()),
            ("follow".into(), "b".into(), "a".into(), "2026-01-02 00:00:00".into()),
        ]
    );
    for old in ["community_follows", "community_blocks"] {
        assert!(sqlx::query(&format!("SELECT 1 FROM {old}")).fetch_optional(&db).await.is_err(), "{old} is gone");
    }
}

#[tokio::test]
async fn m0100_merges_the_federation_relationship_tables() {
    let test = connect_test_at(99).await.unwrap();
    let db = test.pool();
    let actor = "https://remote.example/users/a";
    sqlx::query("INSERT INTO federation_followers (actor, inbox, follow_id, created_at) VALUES (?, 'https://remote.example/inbox', 'f1', '2026-01-01 00:00:00')")
        .bind(actor).execute(&db).await.unwrap();
    sqlx::query("INSERT INTO federation_following (actor, inbox, follow_id, accepted, created_at) VALUES (?, 'https://remote.example/inbox', 'f2', 1, '2026-01-02 00:00:00'), \
                 ('https://remote.example/users/b', 'https://remote.example/inbox', 'f3', 0, '2026-01-03 00:00:00')")
        .bind(actor).execute(&db).await.unwrap();
    sqlx::query("INSERT INTO federation_blocks (actor, created_at) VALUES ('https://spam.example/users/x', '2026-01-04 00:00:00')")
        .execute(&db).await.unwrap();

    migrate_to(&db, 100).await.unwrap();

    let rows: Vec<(String, String, String, String, i64)> =
        sqlx::query_as("SELECT kind, actor, inbox, follow_id, accepted FROM federation_relations ORDER BY kind, actor")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(
        rows,
        vec![
            ("block".into(), "https://spam.example/users/x".into(), "".into(), "".into(), 0),
            ("follower".into(), actor.into(), "https://remote.example/inbox".into(), "f1".into(), 1),
            ("following".into(), actor.into(), "https://remote.example/inbox".into(), "f2".into(), 1),
            (
                "following".into(),
                "https://remote.example/users/b".into(),
                "https://remote.example/inbox".into(),
                "f3".into(),
                0
            ),
        ],
        "the same actor can be a follower and followed; both rows survive"
    );
    for old in ["federation_followers", "federation_following", "federation_blocks"] {
        assert!(sqlx::query(&format!("SELECT 1 FROM {old}")).fetch_optional(&db).await.is_err(), "{old} is gone");
    }
}

#[tokio::test]
async fn m0101_merges_likes_reports_and_notifications_into_network_tables() {
    let test = connect_test_at(100).await.unwrap();
    let db = test.pool();
    let t = "'2026-01-01 00:00:00'";
    for sql in [
        format!("INSERT INTO community_likes (post_id, member_id, created_at) VALUES ('cp1', 'm1', {t})"),
        format!("INSERT INTO forum_likes (post_id, member_id, created_at) VALUES ('fp1', 'm1', {t})"),
        format!("INSERT INTO community_reports (id, reporter_id, target_kind, target_id, reason, status, note, created_at) VALUES ('cr1', 'm1', 'member', 'm2', 'rude', 'open', '', {t})"),
        format!("INSERT INTO forum_reports (id, reporter_id, post_id, reason, status, note, created_at, resolved_at) VALUES ('fr1', 'm1', 'fp1', 'spam', 'resolved', 'gone', {t}, {t})"),
        format!("INSERT INTO community_notifications (id, member_id, actor_id, kind, post_id, group_id, thread_id, created_at) VALUES ('cn1', 'm1', 'm2', 'like', 'cp1', 'g1', NULL, {t})"),
        format!("INSERT INTO forum_notifications (id, member_id, actor_id, kind, topic_id, post_id, read_at, created_at) VALUES ('fn1', 'm1', 'm2', 'reply', 'ft1', 'fp1', {t}, {t})"),
    ] {
        sqlx::query(&sql).execute(&db).await.unwrap();
    }

    migrate_to(&db, 101).await.unwrap();

    let likes: Vec<(String, String)> =
        sqlx::query_as("SELECT app, post_id FROM network_likes ORDER BY app").fetch_all(&db).await.unwrap();
    assert_eq!(likes, vec![("community".into(), "cp1".into()), ("forums".into(), "fp1".into())]);
    let reports: Vec<(String, String, String, String, String, String)> =
        sqlx::query_as("SELECT id, app, target_kind, target_id, status, note FROM network_reports ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(
        reports,
        vec![
            ("cr1".into(), "community".into(), "member".into(), "m2".into(), "open".into(), "".into()),
            ("fr1".into(), "forums".into(), "post".into(), "fp1".into(), "resolved".into(), "gone".into()),
        ]
    );
    let notes: Vec<(String, String, Option<String>, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT id, app, topic_id, group_id, read_at FROM network_notifications ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(
        notes,
        vec![
            ("cn1".into(), "community".into(), None, Some("g1".into()), None),
            ("fn1".into(), "forums".into(), Some("ft1".into()), None, Some("2026-01-01 00:00:00".into())),
        ]
    );
    for old in [
        "community_likes",
        "forum_likes",
        "community_reports",
        "forum_reports",
        "community_notifications",
        "forum_notifications",
    ] {
        assert!(sqlx::query(&format!("SELECT 1 FROM {old}")).fetch_optional(&db).await.is_err(), "{old} is gone");
    }
}

#[tokio::test]
async fn m0102_merges_profiles_into_network_profiles_one_row_per_app() {
    let test = connect_test_at(101).await.unwrap();
    let db = test.pool();
    sqlx::query("INSERT INTO community_profiles (member_id, handle, display_name, headline, bio, fields, status, follower_count, last_active_at, created_at, updated_at) \
                 VALUES ('m1', 'ada', 'Ada', 'Builder', 'Bio', '', 'suspended', 4, '2026-01-02 00:00:00', '2026-01-01 00:00:00', '2026-01-01 00:00:00')")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO forum_profiles (member_id, username, display_name, title, signature, role, status, solutions, last_seen_at, created_at, updated_at) \
                 VALUES ('m1', 'ada_l', 'Ada L', 'Regular', 'sig', 'moderator', 'active', 3, '2026-01-03 00:00:00', '2026-01-01 00:00:00', '2026-01-01 00:00:00'), \
                        ('m2', 'ada', 'Other Ada', '', NULL, 'member', 'active', 0, NULL, '2026-01-01 00:00:00', '2026-01-01 00:00:00')")
        .execute(&db).await.unwrap();

    migrate_to(&db, 102).await.unwrap();

    let rows: Vec<(String, String, String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT app, member_id, handle, display_name, status, last_active_at FROM network_profiles ORDER BY app, member_id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        rows,
        vec![
            (
                "community".into(),
                "m1".into(),
                "ada".into(),
                "Ada".into(),
                "suspended".into(),
                Some("2026-01-02 00:00:00".into())
            ),
            (
                "forums".into(),
                "m1".into(),
                "ada_l".into(),
                "Ada L".into(),
                "active".into(),
                Some("2026-01-03 00:00:00".into())
            ),
            ("forums".into(), "m2".into(), "ada".into(), "Other Ada".into(), "active".into(), None),
        ],
        "a suspension and a handle stay per app; the same handle in two apps is fine"
    );
    let (role, solutions, followers): (String, i64, i64) = sqlx::query_as(
        "SELECT role, solutions, follower_count FROM network_profiles WHERE app = 'forums' AND member_id = 'm1'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!((role.as_str(), solutions, followers), ("moderator", 3, 0));
    let dup = sqlx::query("INSERT INTO network_profiles (app, member_id, handle, display_name, created_at, updated_at) VALUES ('forums', 'm3', 'ada', 'X', '2026-01-01', '2026-01-01')")
        .execute(&db).await;
    assert!(dup.is_err(), "a handle is unique within an app");
    for old in ["community_profiles", "forum_profiles"] {
        assert!(sqlx::query(&format!("SELECT 1 FROM {old}")).fetch_optional(&db).await.is_err(), "{old} is gone");
    }
}

#[tokio::test]
async fn m0103_moves_app_staff_into_people_roles_and_people_wins() {
    let test = connect_test_at(102).await.unwrap();
    let db = test.pool();
    let t = "'2026-01-01 00:00:00'";
    for sql in [
        // A person, and a booking row that mirrors them but drifted.
        format!("INSERT INTO people (id, slug, name, title, email, created_at, updated_at) VALUES ('p1', 'ana', 'Ana Marsh', 'Dentist', 'ana@x.test', {t}, {t})"),
        format!("INSERT INTO booking_staff (id, slug, name, title, email, tint, hours, status, sort_order, person_id, created_at, updated_at) VALUES ('b1', 'ana', 'Ana OLD', 'Old title', 'old@x.test', 'teal', '{{}}', 'active', 2, 'p1', {t}, {t})"),
        // An unlinked agent whose slug is taken by the person above.
        format!("INSERT INTO property_agents (id, name, slug, title, agency, email, mobile, license, languages, status, sort_order, person_id, created_at, updated_at) VALUES ('a1', 'Ana Agent', 'ana', 'Agent', 'Acme', 'AA@X.TEST', '07', 'L1', 'en', 'active', 1, '', {t}, {t})"),
        format!("INSERT INTO ims_staff (id, name, slug, designation, department_id, kind, qualifications, public, status, sort_order, person_id, created_at, updated_at) VALUES ('i1', 'Ana Marsh', 'ana-i', 'Teacher', 'd1', 'teaching', 'BDS', 0, 'active', 0, 'p1', {t}, {t})"),
        format!("INSERT INTO podcast_people (id, slug, name, title, person_id, created_at, updated_at) VALUES ('c1', 'guest', 'Guest', '', 'gone', {t}, {t})"),
        format!("INSERT INTO portfolio_team (id, slug, name, role, status, sort_order, person_id, created_at, updated_at) VALUES ('t1', 'ana', 'Ana', 'Lead', 'hidden', 3, 'p1', {t}, {t})"),
    ] {
        sqlx::query(&sql).execute(&db).await.unwrap();
    }

    migrate_to(&db, 103).await.unwrap();

    let roles: Vec<(String, String, String, String, i64, Option<String>, String)> = sqlx::query_as(
        "SELECT id, person_id, app, status, sort_order, department_id, kind FROM people_roles ORDER BY id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        roles,
        vec![
            ("a1".into(), "a1".into(), "properties".into(), "active".into(), 1, None, "".into()),
            ("b1".into(), "p1".into(), "booking".into(), "active".into(), 2, None, "".into()),
            ("c1".into(), "c1".into(), "podcast".into(), "active".into(), 0, None, "".into()),
            ("i1".into(), "p1".into(), "ims".into(), "active".into(), 0, Some("d1".into()), "teaching".into()),
            ("t1".into(), "p1".into(), "portfolio".into(), "hidden".into(), 3, None, "".into()),
        ],
        "ids kept; unlinked rows (and one linked to a missing person) get a person of their own"
    );
    let people: Vec<(String, String, String, String)> =
        sqlx::query_as("SELECT id, slug, name, email FROM people ORDER BY id").fetch_all(&db).await.unwrap();
    assert_eq!(
        people,
        vec![
            ("a1".into(), "ana-a1".into(), "Ana Agent".into(), "aa@x.test".into()),
            ("c1".into(), "guest".into(), "Guest".into(), "".into()),
            ("p1".into(), "ana".into(), "Ana Marsh".into(), "ana@x.test".into()),
        ],
        "the person wins over a drifted copy; a clashing slug gets the id"
    );
    let data: Vec<(String, vuuut_db::types::Text)> =
        sqlx::query_as("SELECT id, data FROM people_roles WHERE app IN ('booking', 'properties', 'ims') ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
    let v = |i: usize| serde_json::from_str::<serde_json::Value>(&data[i].1).unwrap();
    assert_eq!((v(0)["agency"].as_str(), v(0)["license"].as_str()), (Some("Acme"), Some("L1")));
    assert_eq!(v(1)["tint"].as_str(), Some("teal"));
    assert_eq!((v(2)["qualifications"].as_str(), v(2)["public"].as_i64()), (Some("BDS"), Some(0)));
    for old in ["booking_staff", "property_agents", "podcast_people", "portfolio_team", "ims_staff"] {
        assert!(sqlx::query(&format!("SELECT 1 FROM {old}")).fetch_optional(&db).await.is_err(), "{old} is gone");
    }
}

#[tokio::test]
async fn m0104_gives_the_builtin_integrations_vuuuts_name() {
    let test = connect_test_at(103).await.unwrap();
    let db = test.pool();
    for (slug, name) in
        [("ghost-core-content", "Ghost Core Content API"), ("ghost-backup", "Ghost Backup"), ("zapier", "Zapier")]
    {
        sqlx::query("INSERT INTO integrations (id, type, name, slug, created_at, updated_at) VALUES (?, 'internal', ?, ?, '2026-01-01 00:00:00', '2026-01-01 00:00:00')")
            .bind(vuuut_core::ids::new_id()).bind(name).bind(slug).execute(&db).await.unwrap();
    }
    migrate_to(&db, 104).await.unwrap();
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT slug, name FROM integrations ORDER BY slug").fetch_all(&db).await.unwrap();
    assert_eq!(
        rows,
        vec![
            ("vuuut-backup".to_string(), "Vuuut Backup".to_string()),
            ("vuuut-core-content".to_string(), "Vuuut Core Content API".to_string()),
            ("zapier".to_string(), "Zapier".to_string()),
        ]
    );
}

#[tokio::test]
async fn m0105_drops_ghosts_seeded_accounts_but_keeps_a_sites_own() {
    let test = connect_test_at(104).await.unwrap();
    let db = test.pool();
    for (key, value) in [
        ("cover_image", "https://static.ghost.org/v5.0.0/images/publication-cover.jpg"),
        ("facebook", "ghost"),
        ("twitter", "@mysite"),
        ("slack_username", "Ghost"),
    ] {
        sqlx::query("INSERT INTO settings (id, `group`, `key`, value, type, created_at) VALUES (?, 'site', ?, ?, 'string', '2026-01-01 00:00:00')")
            .bind(vuuut_core::ids::new_id()).bind(key).bind(value).execute(&db).await.unwrap();
    }
    migrate_to(&db, 105).await.unwrap();
    let rows: Vec<(String, vuuut_db::types::Text)> = sqlx::query_as(
        "SELECT `key`, value FROM settings WHERE `key` IN ('cover_image', 'facebook', 'twitter', 'slack_username') ORDER BY `key`",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    let rows: Vec<(String, String)> = rows.into_iter().map(|(k, v)| (k, v.0)).collect();
    assert_eq!(
        rows,
        vec![
            ("cover_image".to_string(), String::new()),
            ("facebook".to_string(), String::new()),
            ("slack_username".to_string(), "Vuuut".to_string()),
            ("twitter".to_string(), "@mysite".to_string()),
        ]
    );
}
