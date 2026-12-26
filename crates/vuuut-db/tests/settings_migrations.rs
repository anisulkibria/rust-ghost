use vuuut_db::{connect_test, connect_test_at, pool::migrate, repos, seed, SettingsCache};

// The upgrade tests below build a database as it was just before the
// migration they test, set rows the way an old site had them, then run every
// migration from there to the end. That is the path a real site takes,
// including 0089, which moves these keys from `settings` to
// `site_settings`.
use serde_json::json;

#[tokio::test]
async fn fresh_install_has_valid_settings_and_public_paths() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    seed::seed_if_empty(&db).await.unwrap();

    for setting in repos::settings::all(&db).await.unwrap() {
        match setting.value_type.as_str() {
            "boolean" => assert!(
                matches!(setting.value.as_str(), "" | "true" | "false" | "1" | "0"),
                "{} has an invalid boolean default",
                setting.key
            ),
            "number" => assert!(
                setting.value.is_empty() || setting.value.parse::<f64>().is_ok(),
                "{} has an invalid number default",
                setting.key
            ),
            "string" | "array" | "object" => {}
            other => panic!("{} has an unknown settings type {other:?}", setting.key),
        }
    }

    let settings = SettingsCache::load(&db).await.unwrap();
    assert_eq!(settings.get_str("search_engine").as_deref(), Some("sodo"));
    assert_eq!(settings.get("directory_moderate"), Some(json!(true)));
    assert_eq!(settings.get("directory_per_page"), Some(json!(10)));
    assert_eq!(settings.get_str("directory_base_path").as_deref(), Some("directory"));
    assert_eq!(settings.get_str("directory_listing_path").as_deref(), Some(""));
    assert_eq!(settings.get("cache_ttl"), Some(json!(300)));
    assert_eq!(settings.get_str("ecom_base_path").as_deref(), Some("shop"));
    assert_eq!(settings.get("ecom_per_page"), Some(json!(10)));
    assert_eq!(settings.get_str("ecom_product_path").as_deref(), Some("shop/products"));
}

#[tokio::test]
async fn upgrade_repairs_reversed_rows_and_keeps_saved_preferences() {
    let test = connect_test_at(35).await.unwrap();
    let db = test.pool();
    for (key, value, kind) in [
        ("cache_ttl", "number", "300"),
        ("directory_moderate", "boolean", "true"),
        ("cache_pages", "true", "boolean"),
        ("directory_title", "Local listings", "string"),
        ("ecom_enabled", "true", "boolean"),
        ("ecom_base_path", "store", "string"),
    ] {
        sqlx::query("UPDATE settings SET value = ?, type = ? WHERE `key` = ?")
            .bind(value)
            .bind(kind)
            .bind(key)
            .execute(&db)
            .await
            .unwrap();
    }

    // Both engines' archived 0036 use the same SQL (see LEGACY_*).
    assert_eq!(legacy("sqlite", 36), legacy("mysql", 36));
    migrate(&db).await.unwrap();
    let settings = SettingsCache::load(&db).await.unwrap();
    assert_eq!(settings.get("cache_ttl"), Some(json!(300)));
    assert_eq!(settings.get("directory_moderate"), Some(json!(true)));
    assert!(settings.get_bool("cache_pages"));
    assert_eq!(settings.get_str("directory_title").as_deref(), Some("Local listings"));
    assert!(settings.get_bool("ecom_enabled"));
    assert_eq!(settings.get_str("ecom_base_path").as_deref(), Some("store"));
}

#[tokio::test]
async fn upgrade_adds_directory_addresses_and_preserves_saved_paths() {
    let test = connect_test_at(36).await.unwrap();
    let db = test.pool();
    // Before 0037 the base path reached a site only through startup seeding,
    // so an old site has that row (here, saved as "town-guide") and no
    // listing path.
    sqlx::query(
        "INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at) \
         VALUES ('old-dir-base', 'directory', 'directory_base_path', 'town-guide', 'string', '2026-01-01 00:00:00', '2026-01-01 00:00:00')",
    )
    .execute(&db)
    .await
    .unwrap();

    migrate(&db).await.unwrap();
    let settings = SettingsCache::load(&db).await.unwrap();
    assert_eq!(settings.get_str("directory_base_path").as_deref(), Some("town-guide"));
    assert_eq!(settings.get_str("directory_listing_path").as_deref(), Some(""));
}

#[tokio::test]
async fn upgrades_change_original_page_sizes_and_preserve_saved_choices() {
    for (key, before, sqlite, mysql) in [
        ("ecom_per_page", 37, legacy("sqlite", 38), legacy("mysql", 38)),
        ("directory_per_page", 38, legacy("sqlite", 39), legacy("mysql", 39)),
    ] {
        assert_eq!(sqlite, mysql);
        for (value, updated_at, expected) in
            [("24", "2026-01-01 00:00:00", 10), ("24", "2026-01-02 00:00:00", 24), ("12", "2026-01-02 00:00:00", 12)]
        {
            let test = connect_test_at(before).await.unwrap();
            let db = test.pool();
            sqlx::query(
                "UPDATE settings SET value = ?, created_at = '2026-01-01 00:00:00', updated_at = ? WHERE `key` = ?",
            )
            .bind(value)
            .bind(updated_at)
            .bind(key)
            .execute(&db)
            .await
            .unwrap();
            migrate(&db).await.unwrap();
            let settings = SettingsCache::load(&db).await.unwrap();
            assert_eq!(settings.get(key), Some(json!(expected)));
        }
    }
}

/// One archived legacy migration's text, from either engine's archive
/// (`vuuut_db::pool::legacy_sql` only reads the engine in use).
fn legacy(engine: &str, version: i64) -> String {
    let archive = match engine {
        "sqlite" => include_str!("../../../migrations/legacy/sqlite.sql"),
        _ => include_str!("../../../migrations/legacy/mysql.sql"),
    };
    let mark = format!("-- legacy: {version:04} ");
    let at = archive.find(&mark).expect("archived");
    let line_end = at + archive[at..].find('\n').unwrap();
    let len: usize = archive[at..line_end].rsplit(' ').next().unwrap().parse().unwrap();
    archive[line_end + 1..line_end + 1 + len].to_string()
}

/// A new site on a hosting platform keeps its pages in memory.
#[tokio::test]
async fn a_hosted_site_starts_with_its_pages_cached() {
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    assert!(!vuuut_db::SettingsCache::load(&db).await.unwrap().get_bool("cache_pages"));
    vuuut_db::seed::hosted_defaults(&db).await.unwrap();
    let settings = vuuut_db::SettingsCache::load(&db).await.unwrap();
    assert!(["cache_pages", "cache_gzip", "cache_etag"].iter().all(|k| settings.get_bool(k)));
}
