//! The bundled Threshold theme renders the property catalogue through its
//! own `properties/*.hbs`, with the sample agency loaded, and the
//! `{{#get "properties"}}`, `"property_types"`, `"agents"` and
//! `"property_cities"` resources feed its homepage: the catalogue with
//! Vuuut's search, a property with the enquiry form, favourites, map and
//! JSON-LD, the agents and an agent — and past IDX's sign-in limit a
//! visitor sees the sign-in prompt, not the details.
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
        ("title".into(), serde_json::json!("Harbor & Pine")),
        ("timezone".into(), serde_json::json!("Europe/London")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}
    }))
    .unwrap();
    let routes =
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes/threshold");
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
async fn the_catalogue_renders_through_threshold() {
    if !crate::is_here("threshold") {
        return;
    }
    let (_db, state) = state().await;
    let made = vuuut_admin_ui::properties::seed_sample_properties(&state.db, &state.settings).await.unwrap();
    assert!(made.properties >= 10, "the sample agency loads ({} listings)", made.properties);

    // Home: every section is fed by the new {{#get}} resources; prices
    // come through ({{./price}}, not Ghost's price helper).
    let home = page(&state, "/").await;
    assert!(home.contains("homes on the market"), "the live count from {{#get \"properties\"}} pagination");
    assert!(
        home.contains(r#"class="hero-card""#) && home.contains(r#"class="hero-card-price">$"#),
        "the featured home, with its price"
    );
    assert!(home.contains(r#"class="card-price">$"#), "cards with prices");
    assert!(home.contains(r#"class="type tint-"#), "types from {{#get \"property_types\"}}");
    assert!(home.contains(r#"class="index-name">Portland<"#), "places from {{#get \"property_cities\"}}");
    assert!(home.contains(r#"class="sell-agent" href="/agent/"#), "agents from {{#get \"agents\"}}, at the top");
    assert!(home.contains(r#"<option value="house">House</option>"#), "the finder's types");

    // The catalogue, through properties/index.hbs, with Vuuut's search and map hooks.
    let cat = page(&state, "/properties/").await;
    assert!(
        cat.contains(r#"class="vh th-vh catalogue" data-base="/properties/""#),
        "the theme's catalogue with properties.js's root"
    );
    assert!(
        cat.contains("data-search") && cat.contains("data-map-src=") && cat.contains("data-compare-bar"),
        "search, map and compare hooks"
    );
    assert!(cat.contains(r#"data-fav=""#), "favourites on cards");
    let rent = page(&state, "/properties/?purpose=rent").await;
    let all = cat.matches(r#"<article class="card m-"#).count();
    let rentals = rent.matches(r#"<article class="card m-"#).count();
    assert!(rentals > 0 && rentals < all, "a search narrows the list ({rentals} of {all})");
    assert!(page(&state, "/properties/type/house/").await.contains(r#"<nav class="crumbs">"#), "a type's page");

    // A property: the enquiry form, favourite, JSON-LD and parts.
    let slug = "shingle-style-family-home-near-the-eastern-promenade";
    let one = page(&state, &format!("/properties/{slug}/")).await;
    assert!(one.contains(r#"class="vh th-vh home-page m-"#), "the theme's property template");
    assert!(one.contains("data-enquire") && one.contains(r#"id="enquire""#), "Vuuut's enquiry form");
    assert!(one.contains(r#""@type":"RealEstateListing""#), "structured data");
    assert!(one.contains(r#"class="price-big">$"#) && one.contains("data-gallery"), "price card and gallery");
    assert!(one.contains(r#"class="facts""#) && one.contains("bedrooms"), "the spec strip");

    // Agents.
    assert!(page(&state, "/agents/").await.contains(r#"class="agent-card""#));
    let agent = page(&state, "/agent/claire-donovan/").await;
    assert!(agent.contains("agent-hero") && agent.contains("Claire Donovan"));

    // IDX lead capture: past the limit (this visitor has seen 5 listings,
    // the limit is 3), the sign-in prompt instead of the details.
    state
        .settings
        .set(&state.db, vuuut_core::property_feeds::SETTING_REGISTRATION, &serde_json::json!("3"))
        .await
        .unwrap();
    let req = Request::builder()
        .method("GET")
        .uri(format!("/properties/{slug}/"))
        .header("host", HOST)
        .header("accept", "text/html")
        .header("cookie", "vh-seen=5")
        .body(Body::empty())
        .unwrap();
    let resp = vuuut_front::site_router(state.clone()).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let gated = String::from_utf8_lossy(&to_bytes(resp.into_body(), 20_000_000).await.unwrap()).into_owned();
    assert!(gated.contains("See every detail, free"), "the sign-in prompt");
    assert!(!gated.contains("About this home") && !gated.contains("data-mortgage"), "and none of the details");
    assert!(gated.contains(r#"class="price-big">$"#), "the price still shows");
}
