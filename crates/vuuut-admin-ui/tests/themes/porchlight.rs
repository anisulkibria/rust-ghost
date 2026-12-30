//! The bundled Porchlight theme frames every community page with its own
//! `community/page.hbs` (the rail, Vuuut's page in the middle, suggestions on
//! the right, a tab bar on phones), and the `{{#get "community_posts"}}`,
//! `"community_members"`, `"community_groups"` and `"community_tags"`
//! resources feed its homepage — but only while the community is public.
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
        ("title".into(), serde_json::json!("Makers Common")),
        ("timezone".into(), serde_json::json!("Europe/London")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}
    }))
    .unwrap();
    let routes =
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes/porchlight");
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
    crate::on_one_line(&r.body)
}

#[tokio::test]
async fn the_community_renders_through_porchlight() {
    if !crate::is_here("porchlight") {
        return;
    }
    let (_db, state) = state().await;
    let made = vuuut_admin_ui::community::seed_sample_community(&state.db, &state.settings).await.unwrap();
    assert!(made >= 8, "the sample community loads ({made} profiles)");

    // Home: every section is fed by the community resources.
    let home = page(&state, "/").await;
    assert!(home.contains(r#"class="hero-kicker""#) && home.contains(" members in "), "the live counts");
    assert!(
        home.contains(r#"class="star s1""#) && home.contains(r#"class="orbit-card""#),
        "the constellation and the newest post"
    );
    assert!(home.contains(r#"class="note"#), "posts from {{#get \"community_posts\"}}");
    assert!(home.contains(r#"class="grp"#), "groups from {{#get \"community_groups\"}}");
    assert!(home.contains(r#"<a class="t1" href="#), "tags from {{#get \"community_tags\"}}");
    assert!(home.contains(r#"class="mem"#), "people from {{#get \"community_members\"}}");
    assert!(
        home.contains("Founders Circle") && home.contains("Private"),
        "private groups are listed (as Vuuut lists them), marked private"
    );

    // The community pages, inside the theme's frame.
    let feed = page(&state, "/network/").await;
    assert!(
        feed.contains(r#"class="app pl"#) && feed.contains(r#"class="rail-item on" href="/network/""#),
        "the frame, with Feed current"
    );
    assert!(feed.contains(r#"<div class="vc pl-vc">"#) && feed.contains("vc-post"), "Vuuut's feed inside it");
    assert!(feed.contains(r#"class="tabbar""#) && feed.contains("rail-join"), "the phone tab bar and the join card");
    let members = page(&state, "/network/members/").await;
    assert!(members.contains(r#"data-section="members""#) && members.contains("vc-person"), "members");
    let profile = page(&state, "/network/members/maya/").await;
    assert!(profile.contains("vc-profile") && profile.contains("Maya Chen"), "a profile");
    assert!(page(&state, "/network/groups/").await.contains("vc-group-card"), "groups");
    assert!(page(&state, "/network/groups/photography-club/").await.contains("Photography Club"), "a group");

    // Members-only: the homepage shows nothing from inside.
    state
        .settings
        .set(&state.db, vuuut_core::community::SETTING_VISIBILITY, &serde_json::json!("members"))
        .await
        .unwrap();
    let closed = page(&state, "/").await;
    assert!(!closed.contains(r#"class="note"#), "no posts");
    assert!(!closed.contains(r#"class="star"#) && !closed.contains(r#"class="orbit""#), "no people");
    assert!(
        !closed.contains("Maya Chen"),
        "nobody named: {}",
        &closed[closed.find("Maya Chen").unwrap_or(0).saturating_sub(300)..][..400.min(closed.len())]
    );
    assert!(closed.contains("Pull up a chair"), "only the invitation");
}
