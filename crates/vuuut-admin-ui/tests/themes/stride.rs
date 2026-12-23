//! The bundled Stride theme: its demo installs departments, styles and
//! labels with their collections, the hero slider, the Footwear mega menu
//! and the footer menus; product cards carry colourways and size runs; the
//! homepage, a department, a collection and a product render through the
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
        ("title".into(), serde_json::json!("Stride")),
        ("timezone".into(), serde_json::json!("Europe/London")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}
    }))
    .unwrap();
    let routes =
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes/stride");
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
async fn the_shoe_store_renders_through_stride() {
    if !crate::is_here("stride") {
        return;
    }
    let (_db, state) = state().await;
    state.settings.set(&state.db, "ecom_enabled", &serde_json::json!("true")).await.unwrap();
    state.settings.set(&state.db, "ecom_currency", &serde_json::json!("USD")).await.unwrap();
    let themes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes");
    let done = vuuut_admin_ui::demos::seed_theme_demo(&state.db, &state.settings, &themes, "stride").await.unwrap();
    assert!(done.problems.is_empty(), "{:?}", done.problems);
    assert!(done.made.iter().any(|m| m.contains("30 products")), "{:?}", done.made);
    let colls = vuuut_db::repos::ecom::collections(&state.db).await;
    assert_eq!(colls.len(), 25);
    let styles = colls.iter().find(|c| c.handle == "styles").unwrap();
    assert_eq!(colls.iter().filter(|c| c.parent_id == styles.id).count(), 7);
    assert_eq!(state.settings.get_str("mega_menu_primary").as_deref(), Some("stride-departments"));

    // Home: departments (not styles or labels), styles, labels, picks with
    // cards that carry size runs and colourways, the spotlight.
    let home = page(&state, "/").await;
    assert!(home.contains("vsl") && home.contains("vmm-look-showroom"), "slider and mega menu");
    assert_eq!(home.matches(r#"<li class="st-dept">"#).count(), 3, "Men, Women and Kids only");
    assert!(home.contains(r#"class="st-style""#) && home.contains("Basketball"), "shop by style");
    assert!(home.contains(r#"class="st-label""#) && home.contains("Halden &amp; Co."), "shop by label");
    assert!(home.contains("data-st-run") && home.contains(r#"class="st-run__size"#), "size runs on cards");
    assert!(home.contains("st-run__size is-out"), "a sold-out size is marked");
    assert!(home.contains("data-st-way="), "colourway thumbnails");
    assert!(home.contains(r#"class="st-spot""#), "the spotlight");

    // A department and a collection under it.
    let men = page(&state, "/shop/collections/mens/").await;
    assert!(men.contains(r#"class="st-banner"#), "the department banner");
    assert_eq!(men.matches(r#"<li class="st-sub">"#).count(), 3, "shoes, clothing and accessories as tiles");
    let shoes = page(&state, "/shop/collections/men-shoes/").await;
    assert!(shoes.contains(r#"<a href="/shop/collections/mens/">Men</a>"#), "Home / Men / Men's shoes");
    assert!(
        shoes.contains(r#"data-facet="sizes""#) && shoes.contains(r#"data-facet="label""#),
        "size and label filters"
    );
    assert!(shoes.contains("data-st-density") && shoes.contains("data-st-filters-toggle"));

    // A product: hooks, colourway photos, the fit finder, the spec strip.
    let glide = page(&state, "/shop/products/glide-2-mens/").await;
    for hook in [
        r#"class="vs-buy st-config""#,
        r#"id="vs-variant""#,
        r#"id="vs-add""#,
        r#"id="vs-stock""#,
        r#"id="vs-price-row""#,
        r#"id="vs-main-img""#,
        "vs-thumb",
    ] {
        assert!(glide.contains(hook), "store hook {hook}");
    }
    assert!(glide.contains(r#"data-ways="Graphite::https://"#), "colourway photos for the Colour option");
    assert!(glide.contains("data-st-finder") && glide.contains(r#"data-fit="True to size""#), "the fit finder");
    assert!(glide.contains(r#"class="st-specs""#) && glide.contains("8 mm"), "the spec strip");
}
