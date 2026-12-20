//! The portable tools export (`snapshot::dump_tools` / `merge_tools`) carries
//! each tool's settings with its tables, never a secret, and merges them back
//! by key. (Table consolidation step 2.9; shared-table rows are tested with
//! the first shared table, step 2.10.)
use serde_json::Value;
use vuuut_db::{settings_store, snapshot};

async fn site() -> (vuuut_db::pool::TestDb, vuuut_db::Db) {
    let test = vuuut_db::connect_test().await.unwrap();
    let db = test.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    (test, db)
}

fn setting_keys(file: &Value) -> Vec<String> {
    let t = &file["tables"]["site_settings"];
    let cols: Vec<&str> =
        t["columns"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let ki = cols.iter().position(|c| *c == "key").unwrap();
    t["rows"].as_array().unwrap().iter().map(|r| r[ki].as_str().unwrap().to_string()).collect()
}

#[tokio::test]
async fn a_tool_export_carries_its_settings_but_never_a_secret() {
    let (_t, db) = site().await;
    settings_store::put(
        &db,
        "ims",
        "ims_grade_scale",
        r#"[{"letter":"P","min_percent":50,"point":1.0,"remark":""}]"#,
        "array",
    )
    .await
    .unwrap();
    settings_store::put(&db, "forms", "forms_notify_emails", "desk@example.test", "string").await.unwrap();
    settings_store::set_secret(&db, "forms", "forms_signing_secret", "s3cret").await.unwrap();

    let (file, _) = snapshot::dump_tools(&db, &["ims", "forms"]).await.unwrap();
    let keys = setting_keys(&file);
    assert!(keys.contains(&"ims_grade_scale".to_string()));
    assert!(keys.contains(&"forms_notify_emails".to_string()));
    assert!(keys.contains(&"ims_name".to_string()), "the tool's ordinary settings travel");
    assert!(!keys.contains(&"forms_signing_secret".to_string()), "a SECRET row never leaves");
    assert!(!keys.iter().any(|k| k.starts_with("ecom_")), "only the chosen tools' settings");
    assert!(!file.to_string().contains("s3cret"));

    // Exporting a tool with no settings group carries no settings table.
    let (file, _) = snapshot::dump_tools(&db, &["people"]).await.unwrap();
    assert!(file["tables"].get("site_settings").is_none());
}

#[tokio::test]
async fn importing_merges_settings_by_key_and_keeps_this_sites_secrets() {
    let (_a, from) = site().await;
    settings_store::put(
        &from,
        "ims",
        "ims_grade_scale",
        r#"[{"letter":"P","min_percent":50,"point":1.0,"remark":""}]"#,
        "array",
    )
    .await
    .unwrap();
    settings_store::put(&from, "forms", "forms_notify_emails", "desk@example.test", "string").await.unwrap();
    let (file, _) = snapshot::dump_tools(&from, &["ims", "forms"]).await.unwrap();

    let (_b, to) = site().await;
    settings_store::put(&to, "forms", "forms_notify_emails", "old@example.test", "string").await.unwrap();
    settings_store::set_secret(&to, "forms", "forms_signing_secret", "mine").await.unwrap();
    // A forged file can't reach a Ghost key, a secret or another tool's group.
    let mut file = file;
    let cols = file["tables"]["site_settings"]["columns"].as_array().unwrap().clone();
    let mut forged = vec![Value::Null; cols.len()];
    for (i, c) in cols.iter().enumerate() {
        forged[i] = match c.as_str().unwrap() {
            "id" => "forged1".into(),
            "group" => "ims".into(),
            "key" => "title".into(),
            "value" => "Hijacked".into(),
            "type" => "string".into(),
            _ => Value::Null,
        };
    }
    file["tables"]["site_settings"]["rows"].as_array_mut().unwrap().push(Value::Array(forged));

    snapshot::merge_tools(&to, &file).await.unwrap();

    assert_eq!(
        settings_store::get(&to, "ims_grade_scale").await.as_deref(),
        Some(r#"[{"letter":"P","min_percent":50,"point":1.0,"remark":""}]"#)
    );
    assert_eq!(settings_store::get(&to, "forms_notify_emails").await.as_deref(), Some("desk@example.test"));
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_settings WHERE `key` = 'forms_notify_emails'")
        .fetch_one(&to)
        .await
        .unwrap();
    assert_eq!(n, 1, "merged by key, not added twice");
    assert_eq!(settings_store::secret(&to, "forms_signing_secret").await.as_deref(), Some("mine"));
    let title: Option<vuuut_db::types::Text> = sqlx::query_scalar("SELECT value FROM settings WHERE `key` = 'title'")
        .fetch_optional(&to)
        .await
        .unwrap()
        .flatten();
    assert_ne!(title.map(|t| t.0).as_deref(), Some("Hijacked"), "a Ghost key is never written");
}

/// A tool's export carries its own rows of a shared table and no other
/// tool's; importing accepts only rows some tool owns.
#[tokio::test]
async fn a_tool_export_carries_only_its_own_categories() {
    let (_a, from) = site().await;
    for (id, app) in [("c-book", "booking"), ("c-jobs", "jobs")] {
        sqlx::query("INSERT INTO categories (id, app, name, slug, created_at, updated_at) VALUES (?, ?, 'N', ?, '2026-01-01', '2026-01-01')")
            .bind(id).bind(app).bind(id).execute(&from).await.unwrap();
    }
    let (mut file, _) = snapshot::dump_tools(&from, &["booking"]).await.unwrap();
    let t = &file["tables"]["categories"];
    let cols: Vec<&str> = t["columns"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    let (ii, ai) = (cols.iter().position(|c| *c == "id").unwrap(), cols.iter().position(|c| *c == "app").unwrap());
    let ids: Vec<&str> = t["rows"].as_array().unwrap().iter().map(|r| r[ii].as_str().unwrap()).collect();
    assert_eq!(ids, vec!["c-book"], "booking's category, not jobs'");
    assert_eq!(
        snapshot::tool_counts(&from).await.iter().find(|(k, _)| *k == "booking").map(|(_, n)| *n).unwrap_or(0) >= 1,
        true
    );

    // A forged row for an app nobody owns is ignored on import.
    let mut forged = t["rows"][0].clone();
    forged[ii] = "c-forged".into();
    forged[ai] = "nobody".into();
    file["tables"]["categories"]["rows"].as_array_mut().unwrap().push(forged);
    let (_b, to) = site().await;
    snapshot::merge_tools(&to, &file).await.unwrap();
    let got: Vec<String> = sqlx::query_scalar("SELECT id FROM categories ORDER BY id").fetch_all(&to).await.unwrap();
    assert_eq!(got, vec!["c-book".to_string()]);
}

#[tokio::test]
async fn a_forums_export_carries_only_forum_likes() {
    let (_a, from) = site().await;
    for app in ["forums", "community"] {
        sqlx::query(
            "INSERT INTO network_likes (app, post_id, member_id, created_at) VALUES (?, ?, 'm1', '2026-01-01')",
        )
        .bind(app)
        .bind(format!("p-{app}"))
        .execute(&from)
        .await
        .unwrap();
    }
    let (file, _) = snapshot::dump_tools(&from, &["forums"]).await.unwrap();
    let t = &file["tables"]["network_likes"];
    let cols: Vec<&str> = t["columns"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    let pi = cols.iter().position(|c| *c == "post_id").unwrap();
    let posts: Vec<&str> = t["rows"].as_array().unwrap().iter().map(|r| r[pi].as_str().unwrap()).collect();
    assert_eq!(posts, vec!["p-forums"]);
}
