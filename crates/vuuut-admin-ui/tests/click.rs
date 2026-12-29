//! The Vuuut Click page of a site: a hosting platform connects its sites
//! itself, so nobody is asked for a server and a credential there.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use std::collections::HashMap;
use std::sync::Arc;
use tower::ServiceExt;

const HOST: &str = "example.test";
const ORIGIN: &str = "https://example.test";

/// The page as the owner of a site with these host settings sees it.
async fn page(host_settings: serde_json::Value) -> String {
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    let owner = vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!(ORIGIN)),
        ("title".into(), serde_json::json!("Click test")),
        ("timezone".into(), serde_json::json!("Etc/UTC")),
    ]));
    let content = std::env::temp_dir().join(format!("vuuut-click-{}", vuuut_core::ids::new_id()));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "hostSettings": host_settings,
        "database": {"connection": {"filename": ":memory:"}}, "paths": {"contentPath": content.to_string_lossy()}
    }))
    .unwrap();
    let routes =
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes/wayletter");
    let deps = vuuut_render::HelperDeps {
        pool: Arc::new(db.clone()),
        runtime: tokio::runtime::Handle::current(),
        url_resolver: vuuut_api::themes::url_resolver(router.clone()),
        asset_hashes: Arc::new(HashMap::new()),
        global_asset_hash: "test".into(),
        theme_dir: theme_dir.clone(),
        site_origin: ORIGIN.into(),
        content_api_key: String::new(),
    };
    let theme = vuuut_render::load_and_activate(&theme_dir, &deps, HashMap::new()).unwrap();
    let state = vuuut_api::AppState {
        db,
        config: Arc::new(config),
        settings,
        theme: Arc::new(tokio::sync::RwLock::new(Arc::new(theme))),
        router: Arc::new(tokio::sync::RwLock::new(router)),
        redirects: Arc::new(tokio::sync::RwLock::new(Arc::new(vuuut_routing::redirects::Redirects::default()))),
        setup_done: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        frontend_key: Arc::new(tokio::sync::RwLock::new(None)),
        limits: Arc::new(vuuut_db::limits::Limits::default()),
        // Empty: a fixture firewall lets everybody through.
        firewall: vuuut_db::repos::firewall::RuleCache::empty(),
    };
    let session = vuuut_db::repos::sessions::create(&state.db, &owner.id).await.unwrap();
    let response = vuuut_admin_ui::admin_ui_router(state.clone())
        .with_state(state)
        .oneshot(
            Request::builder()
                .uri("/analytics/click/")
                .header("host", HOST)
                .header("cookie", format!("vuuut-admin-session={session}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    String::from_utf8(to_bytes(response.into_body(), usize::MAX).await.unwrap().to_vec()).unwrap()
}

#[tokio::test]
async fn only_a_self_hosted_site_is_asked_for_a_connection() {
    let own = page(serde_json::Value::Null).await;
    assert!(own.contains("Connect and test") && own.contains("name=\"integration_key\""));
    assert!(!own.contains("value=\"rotate\"") && !own.contains("value=\"test\""), "nothing is connected yet");

    // Vuuut Pro names the plan in every site it runs; `siteId` stays empty.
    let hosted = page(serde_json::json!({"siteId": null, "plan": {"slug": "starter", "name": "Starter"}})).await;
    assert!(hosted.contains("Your hosting connects its sites to Vuuut Click by itself"));
    for asked in ["Connect and test", "name=\"integration_key\"", "value=\"rotate\"", "value=\"test\""] {
        assert!(!hosted.contains(asked), "a hosted site shows {asked}");
    }
}
