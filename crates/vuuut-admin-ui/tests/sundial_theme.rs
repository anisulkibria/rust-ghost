//! The bundled Sundial theme renders every Events screen through its own
//! `events/*.hbs`, with the sample programme loaded: the homepage's date
//! rail data and agenda, the listing in both views, a calendar, a venue, the
//! archive, an event with Vuuut's sign-up form inside the ticket panel, and
//! the attendee's ticket after signing up the way a visitor does.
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
        ("title".into(), serde_json::json!("The Glasshouse")),
        ("timezone".into(), serde_json::json!("Europe/London")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}
    }))
    .unwrap();
    let routes = vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/themes/sundial");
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
    location: String,
    body: String,
}

async fn site(state: &vuuut_api::AppState, method: &str, uri: &str, form: Option<&[(&str, &str)]>) -> Reply {
    let mut req = Request::builder().method(method).uri(uri).header("host", HOST).header("accept", "text/html").header("origin", ORIGIN);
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
async fn every_events_screen_renders_through_sundial() {
    let (_db, state) = state().await;
    let made = vuuut_admin_ui::events::seed_sample_events(&state.db, &state.settings).await.unwrap();
    assert!(made >= 8, "the sample programme loads ({made} events)");

    // Home: the rail's data carries real dates (`{{./date}}`, not the
    // `date` helper); the hero slides featured events with their countdown
    // and server-rendered slide cards (so nothing is inserted after load
    // and the hero doesn't jump); the agenda lists the programme.
    let home = page(&state, "/").await;
    assert!(home.contains("data-rail-data"), "rail data");
    assert!(home.contains(r#"data-d="20"#), "rail entries carry their dates");
    assert!(!home.contains(r#"data-date="""#), "no agenda row without a date");
    assert!(home.contains(r#"<article class="slide tint-"#), "a hero slide");
    assert!(home.contains("chip-kicker\">Featured<"), "featured events lead the hero (partial hash param works)");
    assert!(home.contains(r#"<a class="sn" href="/events/"#), "slide cards are rendered by the server");
    assert!(home.contains(r#"data-count="20"#) && !home.contains(r#"aria-label="Time until it starts" hidden"#), "countdown space is reserved, not inserted later");
    assert!(home.contains("Never miss a night out"), "the footer's calendar band");
    assert!(home.contains("Intro to Pottery"), "the agenda lists the programme");

    // The listing in both views, through events/index.hbs.
    let list = page(&state, "/events/").await;
    assert!(list.contains("ev-page") && list.contains("month-group") && list.contains("ve-toolbar"), "list view");
    let month = page(&state, "/events/?view=month").await;
    assert!(month.contains("ev-page is-month") && month.contains("ve-month"), "month view");
    let cal = page(&state, "/events/calendar/workshops/").await;
    assert!(cal.contains("tick tick-lg") && cal.contains("Workshops"), "one calendar");
    assert!(page(&state, "/events/past/").await.contains("Archive"), "archive");
    let venue = page(&state, "/events/venue/the-glasshouse/").await;
    assert!(venue.contains("venue-page") && venue.contains("Coming up here"), "venue");

    // One event: Vuuut's form inside Sundial's ticket panel, the phone bar,
    // more from the same calendar (never the event itself).
    let slug = "intro-to-pottery-throw-your-first-bowl";
    let event = page(&state, &format!("/events/{slug}/")).await;
    assert!(event.contains("ticket-panel") && event.contains(r#"id="register""#), "sign-up form in the panel");
    assert!(event.contains("data-buybar"), "phone buy bar");
    assert!(event.contains("application/ld+json"), "schema.org description");
    let more = event.split(r#"<h2 id="more-title">"#).nth(1).unwrap_or("").split("</section>").next().unwrap_or("");
    assert!(more.starts_with("More from Workshops"), "the calendar's name survives the {{{{#get}}}} scope");
    assert!(!more.contains(&format!("/events/{slug}/\"")), "the event isn't suggested to itself");

    // Sign up to a free session the way a visitor does, then open the ticket.
    let run = page(&state, "/events/saturday-run-club/").await;
    let at = run.split(r#"name="at" value=""#).nth(1).and_then(|s| s.split('"').next()).expect("a session to sign up to").to_string();
    let r = site(&state, "POST", &format!("/events/saturday-run-club/?at={at}"), Some(&[("t", "0"), ("at", &at), ("name", "Ada Visitor"), ("email", "ada@example.com"), ("quantity", "1")])).await;
    assert!(r.location.contains("/events/r/"), "signed up: {} {}", r.status, r.location);
    let ticket = page(&state, &r.location).await;
    assert!(ticket.contains(r#"class="stub stub-"#) && ticket.contains("Ada Visitor") && ticket.contains("stub-ref"), "the ticket");
}
