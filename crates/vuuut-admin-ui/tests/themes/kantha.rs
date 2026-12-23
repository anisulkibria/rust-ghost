//! The bundled Kantha theme: its demo installs departments with their
//! collections under them (parent collections), the hero slider, the
//! Fashion & lifestyle mega menu and the footer menus; the homepage, a
//! department, a collection under it and a product render through the
//! theme with what its script and the store's script need.
use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use std::collections::HashMap;
use std::sync::Arc;
use tower::ServiceExt;

const HOST: &str = "example.test";
const ORIGIN: &str = "https://example.test";

async fn state() -> (vuuut_db::TestDb, vuuut_api::AppState) {
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!(ORIGIN)),
        ("title".into(), serde_json::json!("Kantha")),
        ("timezone".into(), serde_json::json!("Europe/London")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}
    }))
    .unwrap();
    let routes =
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes/kantha");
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
        firewall: vuuut_db::repos::firewall::RuleCache::empty(),
    };
    (test_db, state)
}

#[allow(dead_code)]
struct Reply {
    status: StatusCode,
    location: String,
    body: String,
}

async fn site(state: &vuuut_api::AppState, method: &str, uri: &str, form: Option<&[(&str, &str)]>) -> Reply {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("host", HOST)
        .header("accept", "text/html")
        .header("origin", ORIGIN);
    let body = match form {
        Some(pairs) => {
            req = req.header("content-type", "application/x-www-form-urlencoded");
            let mut s = form_urlencoded::Serializer::new(String::new());
            for (k, v) in pairs {
                s.append_pair(k, v);
            }
            Body::from(s.finish())
        }
        None => Body::empty(),
    };
    let response = vuuut_front::site_router(state.clone()).oneshot(req.body(body).unwrap()).await.unwrap();
    let status = response.status();
    let location = response.headers().get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, location, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn page(state: &vuuut_api::AppState, uri: &str) -> String {
    let r = site(state, "GET", uri, None).await;
    assert_eq!(r.status, StatusCode::OK, "{uri}");
    r.body
}

#[tokio::test]
async fn the_fashion_store_renders_through_kantha() {
    if !crate::is_here("kantha") {
        return;
    }
    let (_db, state) = state().await;
    state.settings.set(&state.db, "ecom_enabled", &serde_json::json!("true")).await.unwrap();
    state.settings.set(&state.db, "ecom_currency", &serde_json::json!("USD")).await.unwrap();
    let themes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes");
    let done = vuuut_admin_ui::demos::seed_theme_demo(&state.db, &state.settings, &themes, "kantha").await.unwrap();
    assert!(done.problems.is_empty(), "{:?}", done.problems);
    assert!(done.made.iter().any(|m| m.contains("49 products")), "{:?}", done.made);

    // Departments and the collections under them.
    let colls = vuuut_db::repos::ecom::collections(&state.db).await;
    assert_eq!(colls.len(), 28);
    let kids = colls.iter().find(|c| c.handle == "kids").expect("kids");
    assert!(kids.parent_id.is_empty(), "a department is top level");
    let girls = colls.iter().find(|c| c.handle == "girls-8-15").expect("girls");
    assert_eq!(girls.parent_id, kids.id, "Girls (8Y–15Y) sits under Kids");
    assert_eq!(colls.iter().filter(|c| c.parent_id.is_empty()).count(), 7);
    assert_eq!(state.settings.get_str("mega_menu_primary").as_deref(), Some("kantha-departments"));

    // Home: slider, mega menu, departments (top level only), new this week.
    let home = page(&state, "/").await;
    assert!(home.contains(r#"class="kt-hero""#) && home.contains("vsl"), "the slider");
    assert!(home.contains("vmm-look-showroom"), "the mega menu");
    assert_eq!(home.matches(r#"<li class="kt-dept">"#).count(), 7, "the seven departments, not their collections");
    assert!(
        home.contains("data-kt-newtabs") && home.contains(r#"data-dept="kids""#),
        "department tabs over new arrivals"
    );
    assert!(
        home.contains(r#"data-depts="kids|girls-8-15|""#) || home.contains(r#"data-depts="girls-8-15|kids|""#),
        "cards know their departments"
    );
    assert!(home.contains(r#"class="nav nav--footer-help""#), "footer menus");

    // A department: banner, its collections as tiles, then everything in it.
    let dept = page(&state, "/shop/collections/kids/").await;
    assert!(dept.contains(r#"class="kt-banner"#) && dept.contains("Shop Kids by category"));
    assert_eq!(dept.matches(r#"<li class="kt-sub">"#).count(), 4, "Girls, Boys, Junior and Baby");
    assert!(dept.contains("Everything in Kids") && dept.contains("data-kt-grid"));

    // A collection under it: the breadcrumb through Kids, the other Kids
    // collections as chips, the filter bar.
    let sub = page(&state, "/shop/collections/girls-8-15/").await;
    assert!(sub.contains(r#"<a href="/shop/collections/kids/">Kids</a>"#), "Home / Kids / Girls");
    assert!(sub.contains("All Kids") && sub.contains(r#"class="kt-chip is-on""#), "the department's chips");
    assert!(sub.contains("data-kt-types") && sub.contains(r#"data-facet="sizes""#), "type tabs and size filter");
    assert!(sub.contains(r#"data-sizes="8–9Y|10–11Y|12–13Y|14–15Y|""#), "sizes on cards");
    assert_eq!(sub.matches("data-kt-card").count(), 5);

    // A product: the store's hooks, the breadcrumb, the size guide, the maker.
    let frock = page(&state, "/shop/products/polka-dot-frock/").await;
    for hook in [
        r#"class="vs-buy kt-config""#,
        r#"id="vs-variant""#,
        r#"id="vs-add""#,
        r#"id="vs-stock""#,
        r#"id="vs-price-row""#,
        r#"id="vs-main-img""#,
        "vs-thumb",
    ] {
        assert!(frock.contains(hook), "store hook {hook}");
    }
    assert!(
        frock.contains(r#"<a href="/shop/collections/girls-8-15/">Girls (8Y–15Y)</a>"#)
            && frock.contains(r#"<a href="/shop/collections/kids/">Kids</a>"#),
        "Home / Kids / Girls / product"
    );
    assert!(frock.contains("data-kt-guide-open") && frock.contains("data-kt-guide"), "the size guide");
    assert!(frock.contains("The maker's thread") && frock.contains("Hand smocked yoke"), "the maker's card from tags");
    assert!(frock.contains("Complete the look"));
}
