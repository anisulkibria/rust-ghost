//! The bundled Dovetail theme: its demo installs the store's furniture
//! (products, smart collections, the hero slider, the mega menu and the
//! footer menus), and the homepage, a collection, a product and search all
//! render through the theme's own templates with the hooks its script and
//! the store's script need.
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
        ("title".into(), serde_json::json!("Dovetail")),
        ("timezone".into(), serde_json::json!("Europe/London")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}
    }))
    .unwrap();
    let routes =
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes/dovetail");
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
async fn the_furniture_store_renders_through_dovetail() {
    if !crate::is_here("dovetail") {
        return;
    }
    let (_db, state) = state().await;
    state.settings.set(&state.db, "ecom_enabled", &serde_json::json!("true")).await.unwrap();
    state.settings.set(&state.db, "ecom_currency", &serde_json::json!("USD")).await.unwrap();
    let themes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes");
    let done = vuuut_admin_ui::demos::seed_theme_demo(&state.db, &state.settings, &themes, "dovetail").await.unwrap();
    assert!(done.problems.is_empty(), "{:?}", done.problems);
    assert!(done.made.iter().any(|m| m.contains("26 products")), "{:?}", done.made);

    // The fixtures from the manifest, made once.
    let collections = vuuut_db::repos::ecom::collections(&state.db).await;
    assert_eq!(collections.len(), 11);
    assert_eq!(collections[0].handle, "living-room", "admin order is the manifest's");
    assert!(collections.iter().all(|c| c.is_smart()));
    let slider =
        vuuut_db::repos::sliders::find_by_handle(&state.db, "dovetail-hero").await.unwrap().expect("the hero slider");
    assert!(slider.is_active() && slider.data.slides.len() == 3 && slider.data.layout.height == "screen");
    assert!(vuuut_db::repos::menus::find_by_handle(&state.db, "dovetail-rooms").await.unwrap().is_some());
    assert_eq!(
        state.settings.get_str("mega_menu_primary").as_deref(),
        Some("dovetail-rooms"),
        "the mega menu takes the primary menu's place"
    );
    let extra = vuuut_core::menus::nav::extra_menus(state.settings.get("navigation_extra").as_ref());
    assert_eq!(
        extra.iter().map(|m| m.slug.as_str()).collect::<Vec<_>>(),
        ["footer-company", "footer-help", "footer-more"]
    );
    // A second install makes nothing new and changes nothing.
    vuuut_admin_ui::demos::seed_theme_demo(&state.db, &state.settings, &themes, "dovetail").await.unwrap();
    assert_eq!(vuuut_db::repos::ecom::collections(&state.db).await.len(), 11);
    assert_eq!(vuuut_db::repos::sliders::list(&state.db).await.unwrap().len(), 1);
    assert_eq!(vuuut_core::menus::nav::extra_menus(state.settings.get("navigation_extra").as_ref()).len(), 3);

    // Home: the slider and mega menu (filled in after rendering), rooms
    // from collections, featured pieces, tabs.
    let home = page(&state, "/").await;
    assert!(home.contains(r#"class="dt-hero""#) && home.contains("vsl"), "the slider in the hero");
    assert!(home.contains("vmm-look-showroom"), "the mega menu in the header, in the Showroom look");
    assert!(
        home.contains(r#"data-img="https://images.unsplash.com/"#) && home.contains("vmm-ls-photos"),
        "category pictures for the stage, and room photo tiles"
    );
    assert!(home.contains(r#"class="dt-room""#) && home.contains("Living room"), "rooms from {{#get \"collections\"}}");
    assert!(home.contains("data-dt-rail") && home.contains("data-dt-card"), "featured pieces");
    assert!(home.contains(r#"id="dt-offer-panel""#), "the On offer tab (Ravel and Corso are reduced)");
    assert!(home.contains("Delivery and assembly") && home.contains("Find a showroom"), "promise strip and visit band");
    assert!(
        home.contains(r#"class="nav nav--footer-help""#) && home.contains("Track an order"),
        "footer columns from extra menus"
    );
    assert!(home.contains("data-vs-cart-count"), "the cart badge hook");

    // A collection through the shared catalogue.
    let beds = page(&state, "/shop/collections/beds/").await;
    assert!(beds.contains(r#"class="dt-cat""#) && beds.contains("data-dt-filters") && beds.contains("data-dt-grid"));
    assert_eq!(beds.matches("data-dt-card").count(), 4, "the four beds");
    assert!(beds.contains(r#"data-w="198""#) && beds.contains("--w:198;--d:218"), "sizes from tags feed the footprint");
    assert!(beds.contains("From $1,290"), "a bed with sizes starts from its queen price");
    assert!(beds.contains(r#"class="dt-chip is-on""#), "the room chips mark this collection");
    assert!(
        beds.contains("Good to know about Beds") && beds.contains("Buying guide"),
        "the description and the buying-guide page"
    );

    // A product: the store's hooks, sizes, the planner, swatch data.
    let sofa = page(&state, "/shop/products/halden-three-seat-sofa/").await;
    for hook in [
        r#"class="vs-buy dt-config""#,
        r#"id="vs-variant""#,
        r#"id="vs-add""#,
        r#"id="vs-stock""#,
        r#"id="vs-price-row""#,
        r#"id="vs-main-img""#,
        "vs-thumb",
    ] {
        assert!(sofa.contains(hook), "store hook {hook}");
    }
    assert!(sofa.contains(r#"data-name="Colour""#) && sofa.contains(r#"data-sw="Forest""#), "options for swatches");
    assert!(
        sofa.contains("data-dt-buynow") && sofa.contains(r#"data-cents="189000""#),
        "Buy now and cents for the monthly price"
    );
    assert!(sofa.contains("data-dt-fit") && sofa.contains("data-dt-drawing"), "Will it fit? and the measured views");
    assert_eq!(sofa.matches("class=\"vs-thumb dt-thumb").count(), 2, "a thumbnail per photo, beside one large photo");
    assert!(
        sofa.contains("class=\"dt-glance\"") && sofa.contains("class=\"dt-fitband\""),
        "the piece at a glance and Will it fit? under the photo"
    );
    assert!(sofa.contains("Model DT-211") && sofa.contains(r#"data-dt-len="44""#), "model and seat height from tags");
    assert!(sofa.contains(r#""@type":"Product""#), "structured data");

    // Search uses the same layout.
    let found = page(&state, "/shop/?q=oak").await;
    assert!(found.contains("Results for") && found.contains("data-dt-card"));
}
