//! The bundled Civic theme, a government portal, with its demo loaded the
//! way `vuuut seed-theme-demo --theme civic` loads it (services, topics,
//! offices, news, the office's notice board and public meetings): the
//! homepage's counter, topics, notices and calls; a topic and a service with
//! the other services in its topic; and the Notice board through Civic's own
//! `notices/*.hbs`, which needs the theme loader to pick up `notices/`.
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
        ("title".into(), serde_json::json!("Riverside District")),
        ("timezone".into(), serde_json::json!("Asia/Dhaka")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}
    }))
    .unwrap();
    let routes =
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes/civic");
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

struct Reply {
    status: StatusCode,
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
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn page(state: &vuuut_api::AppState, uri: &str) -> String {
    let r = site(state, "GET", uri, None).await;
    assert_eq!(r.status, StatusCode::OK, "{uri}");
    r.body
}

#[tokio::test]
async fn a_government_portal_renders_through_civic() {
    if !crate::is_here("civic") {
        return;
    }
    let (_db, state) = state().await;
    let themes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes");
    let made = vuuut_admin_ui::demos::seed_theme_demo(&state.db, &state.settings, &themes, "civic").await.unwrap();
    assert!(made.problems.is_empty(), "the demo loads cleanly: {:?}", made.problems);

    // Home: the counter's most-requested tasks, services grouped under
    // their topic (a {{#match}} against the topic two {{#get}}s up), the
    // notice board's documents, open tenders, the leader and the meetings.
    let home = page(&state, "/").await;
    assert!(home.contains(r#"class="ask""#) && home.contains("data-ask"), "the counter's search");
    assert!(home.contains("Apply for a new trade licence"), "most requested");
    let topics = home.split(r#"class="sec topics""#).nth(1).unwrap_or("").split("</section>").next().unwrap_or("");
    let business =
        topics.split("Business and licences").nth(1).unwrap_or("").split(r#"class="topic""#).next().unwrap_or("");
    assert!(business.contains("Renew or change a trade licence"), "a topic lists its own services");
    assert!(!business.contains("Pay holding tax"), "and not another topic's");
    assert!(home.contains("RDO/WS/2026/66"), "notices with their reference");
    assert!(
        home.contains("e-Tender: rehabilitation of the river embankment road") && home.contains("data-deadline"),
        "open tenders with their deadline"
    );
    assert!(home.contains("Farzana Haque"), "the leader's message");
    assert!(home.contains(r#"class="sec meet""#), "public meetings");

    // A topic lists its services; a service offers the rest of its topic,
    // never itself.
    let topic = page(&state, "/business-and-licences/").await;
    assert!(
        topic.contains("Permit for a sign or a market stall") && !topic.contains(">Pay holding tax<"),
        "the topic's services"
    );
    let svc = page(&state, "/new-trade-licence/").await;
    assert!(svc.contains("data-toc") && svc.contains("kg-btn"), "steps with an On this page list and the Apply button");
    let related = svc.split("data-related").nth(1).unwrap_or("").split("</ul>").next().unwrap_or("");
    assert!(related.contains("Renew or change a trade licence"), "more in the same topic");
    assert!(!related.contains("/new-trade-licence/"), "not the page itself");

    // The Notice board through Civic's templates.
    let board = page(&state, "/notices/").await;
    assert!(
        board.contains(r#"class="wrap nb""#) && board.contains("nb-find"),
        "notices/index.hbs, not the built-in screen"
    );
    assert!(board.contains("Public notice: water supply interruption in Wards 3 and 4"), "the board's notices");
    let tenders = page(&state, "/tenders/").await;
    assert!(tenders.contains("Closes ") && !tenders.contains("Valid until"), "a tender closes, it isn't 'valid until'");
    let notice = page(&state, "/notices/public-notice-water-supply-interruption-in-wards-3-and-4/").await;
    assert!(
        notice.contains(r#"class="register""#) && notice.contains("RDO/WS/2026/66"),
        "notices/notice.hbs with the register"
    );
}
