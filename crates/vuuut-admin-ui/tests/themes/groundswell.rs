//! The bundled Groundswell theme, for a charity or NGO, with its demo loaded
//! the way `vuuut seed-theme-demo --theme groundswell` loads it (programmes,
//! causes with their Cause fields, stories, the charity's reports board and
//! its events): the homepage's gift translator, impact figures, causes with
//! progress, programmes led by their reach, the spending split with the
//! reports, stories and events; a cause with its giving panel and its own
//! gifts; a story; a programme with its causes; and the reports board.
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
        ("title".into(), serde_json::json!("Kheya Foundation")),
        ("timezone".into(), serde_json::json!("Asia/Dhaka")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}
    }))
    .unwrap();
    let routes =
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes/groundswell");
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
    crate::on_one_line(&r.body)
}

#[tokio::test]
async fn a_charity_site_renders_through_groundswell() {
    if !crate::is_here("groundswell") {
        return;
    }
    let (_db, state) = state().await;
    let themes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes");
    let made =
        vuuut_admin_ui::demos::seed_theme_demo(&state.db, &state.settings, &themes, "groundswell").await.unwrap();
    assert!(made.problems.is_empty(), "the demo loads cleanly: {:?}", made.problems);

    // Home, in the order a donor's questions come.
    let home = page(&state, "/").await;
    assert!(home.contains(r#"class="gift gift-strip""#) && home.contains("data-gift"), "the gift translator");
    assert!(
        home.contains(r#"data-says="buys books and a uniform for one child for a year""#),
        "the site's gifts, split from one setting"
    );
    assert!(
        home.contains("<dt>48,200</dt>") && home.contains("<dd>children learning in our schools</dd>"),
        "the impact figures"
    );
    assert!(
        home.contains("Cyclone emergency: families on the Satkhira coast") && home.contains("cause-wide"),
        "the featured cause first, large"
    );
    assert!(home.contains("--raised: 3462500; --goal: 5000000"), "its progress from the Cause fields");
    assert!(home.contains(r#"class="appeal""#) && home.contains("Give to the appeal"), "the #appeal bar");
    let work = home.split(r#"id="work""#).nth(1).unwrap_or("").split("</section>").next().unwrap_or("");
    assert!(
        work.contains("<b>48,200</b>") && work.contains("children in our schools this year"),
        "programmes led by their reach"
    );
    assert!(home.contains(r#"class="split-seg split-1" style="flex-grow: 86""#), "the spending split");
    assert!(home.contains("Annual report 2025–26") && home.contains("fx-pdf"), "the reports board's documents");
    assert!(home.contains("When the water comes, the school comes too."), "a story led by the person's words");
    assert!(home.contains("Run for the River Schools"), "the charity's events");

    // A cause: its own gifts in the panel, the cause passed on, the dock.
    let cause = page(&state, "/cyclone-emergency-satkhira-coast/").await;
    assert!(
        cause.contains(r#"id="give""#) && cause.contains(r#"name="cause" value="cyclone-emergency-satkhira-coast""#),
        "the giving panel"
    );
    assert!(
        cause.contains(r#"value="2500""#) && cause.contains("feeds a family of five for two weeks"),
        "the cause's own gifts, not the site's"
    );
    assert!(cause.contains("tag-urgent") && cause.contains("data-dock"), "marked urgent, with the phone dock");

    // A story, a programme with its causes, the Donate page.
    let story = page(&state, "/boat-that-comes-to-shirins-door/").await;
    assert!(story.contains(r#"class="story-hd""#) && story.contains("Shirin Akter, 11"), "the person first");
    let prog = page(&state, "/education/").await;
    assert!(
        prog.contains(r#"class="prog-reach""#) && prog.contains("Boat schools for the river islands"),
        "a programme gives to its causes"
    );
    assert!(
        !prog
            .split("prog-causes-h")
            .nth(1)
            .unwrap_or("")
            .split("</section>")
            .next()
            .unwrap_or("")
            .contains("Clean water for Shyamnagar"),
        "and only its own"
    );
    let donate = page(&state, "/donate/").await;
    assert!(
        donate.contains("data-donate-page") && donate.contains("bKash and Nagad"),
        "the Donate page with the other ways to give"
    );

    // The reports board through the theme's notices/*.hbs.
    let reports = page(&state, "/reports/").await;
    assert!(
        reports.contains(r#"class="wrap nb""#) && reports.contains("Audited financial statements 2025–26"),
        "the reports board"
    );
    let tenders = page(&state, "/tenders/").await;
    assert!(tenders.contains("Closes ") && tenders.contains("2,000 family hygiene kits"), "procurement closes");
}
