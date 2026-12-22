//! Tools → Enquiries end to end: Real Estate enquiries, Portfolio briefs
//! and Podcast requests in one inbox; stages across the apps' own statuses;
//! saving a status and note through the inbox; search; delete; and the
//! apps' old inbox addresses pointing here.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use std::collections::HashMap;
use std::sync::Arc;
use tower::ServiceExt;

const HOST: &str = "example.test";
const ORIGIN: &str = "https://example.test";

struct Fixture {
    _db: vuuut_db::TestDb,
    state: vuuut_api::AppState,
    owner: String,
    #[allow(dead_code)]
    content: std::path::PathBuf,
}

impl Fixture {
    async fn session(&self) -> String {
        let id = vuuut_db::repos::sessions::create(&self.state.db, &self.owner).await.unwrap();
        format!("vuuut-admin-session={id}")
    }
}
async fn fixture() -> Fixture {
    let content = std::env::temp_dir().join(format!("vuuut-rcm-{}", vuuut_core::ids::new_id()));
    std::fs::create_dir_all(content.join("files")).unwrap();
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    let owner = vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!(ORIGIN)),
        ("title".into(), serde_json::json!("Builder test")),
        ("timezone".into(), serde_json::json!("Etc/UTC")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {},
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
    Fixture { _db: test_db, state, owner: owner.id, content }
}

struct Reply {
    status: StatusCode,
    location: String,
    body: String,
}

impl Reply {
    fn flash(&self) -> String {
        let Some(query) = self.location.split_once('?').map(|(_, q)| q) else { return String::new() };
        form_urlencoded::parse(query.as_bytes())
            .filter(|(key, _)| key == "ok" || key == "error")
            .map(|(_, value)| value.into_owned())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

async fn send(
    state: &vuuut_api::AppState,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    origin: Option<&str>,
    form: Option<&[(&str, &str)]>,
) -> Reply {
    let mut request = Request::builder().method(method).uri(uri).header("host", HOST).header("accept", "text/html");
    if let Some(cookie) = cookie {
        request = request.header("cookie", cookie);
    }
    if let Some(origin) = origin {
        request = request.header("origin", origin);
    }
    let body = match form {
        Some(pairs) => {
            request = request.header("content-type", "application/x-www-form-urlencoded");
            let mut s = form_urlencoded::Serializer::new(String::new());
            for (k, v) in pairs {
                s.append_pair(k, v);
            }
            Body::from(s.finish())
        }
        None => Body::empty(),
    };
    let app = vuuut_admin_ui::admin_ui_router(state.clone()).with_state(state.clone());
    let response = app.oneshot(request.body(body).unwrap()).await.unwrap();
    let status = response.status();
    let location = response.headers().get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, location, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn get(state: &vuuut_api::AppState, uri: &str, cookie: &str) -> Reply {
    send(state, "GET", uri, Some(cookie), None, None).await
}

async fn post(state: &vuuut_api::AppState, uri: &str, cookie: &str, pairs: &[(&str, &str)]) -> Reply {
    send(state, "POST", uri, Some(cookie), Some(ORIGIN), Some(pairs)).await
}

async fn status_of(f: &Fixture, table: &str, id: &str) -> String {
    sqlx::query_scalar::<_, String>(&format!("SELECT status FROM {table} WHERE id = ?"))
        .bind(id)
        .fetch_one(&f.state.db)
        .await
        .unwrap()
}

#[tokio::test]
async fn one_inbox_for_every_app() {
    let f = fixture().await;
    let cookie = f.session().await;
    let empty = get(&f.state, "/enquiries/", &cookie).await;
    assert_eq!(empty.status, StatusCode::OK, "{}", empty.body);
    assert!(empty.body.contains("Nothing new"));

    let (pe, pf, pc, home) =
        (vuuut_core::ids::new_id(), vuuut_core::ids::new_id(), vuuut_core::ids::new_id(), vuuut_core::ids::new_id());
    sqlx::query("INSERT INTO property_enquiries (id, property_id, agent_id, kind, status, name, email, phone, message, preferred_date, preferred_time, note, created_at, updated_at) VALUES (?, ?, NULL, 'viewing', 'new', 'Rosa Buyer', 'rosa@example.test', '+1 555 0100', 'Can we see it on Saturday?', '2026-12-20', 'Morning', '', '2026-12-10 09:00:00', '2026-12-10 09:00:00')")
        .bind(&pe).bind(&home).execute(&f.state.db).await.unwrap();
    sqlx::query("INSERT INTO portfolio_enquiries (id, name, email, company, phone, budget, timeline, services, project, message, status, note, created_at, updated_at) VALUES (?, 'Ellen Brooks', 'ellen@example.test', 'Brooks & Co', '', '$10k+', 'Spring', 'Branding', 'A second shop', 'We are opening a second shop.', 'new', '', '2026-12-11 09:00:00', '2026-12-11 09:00:00')")
        .bind(&pf).execute(&f.state.db).await.unwrap();
    sqlx::query("INSERT INTO podcast_requests (id, show_id, kind, name, email, topic, message, link, status, note, created_at, updated_at) VALUES (?, NULL, 'guest', 'Gus Guest', 'gus@example.test', 'Dams and rivers', '<b>I build dams</b>', 'https://gus.example', 'new', '', '2026-12-12 09:00:00', '2026-12-12 09:00:00')")
        .bind(&pc).execute(&f.state.db).await.unwrap();

    // All three, newest first, each with what it is about; markup is text.
    let inbox = get(&f.state, "/enquiries/", &cookie).await;
    let (a, b, c) = (
        inbox.body.find("Gus Guest").unwrap(),
        inbox.body.find("Ellen Brooks").unwrap(),
        inbox.body.find("Rosa Buyer").unwrap(),
    );
    assert!(a < b && b < c, "newest first");
    assert!(
        inbox.body.contains("Viewing request")
            && inbox.body.contains("Project brief")
            && inbox.body.contains("Dams and rivers")
    );
    assert!(
        inbox.body.contains("2026-12-20 · Morning")
            && inbox.body.contains("$10k+")
            && inbox.body.contains("https://gus.example")
    );
    assert!(inbox.body.contains("&lt;b&gt;I build dams") && !inbox.body.contains("<b>I build dams"));
    assert!(inbox.body.contains("mailto:ellen@example.test?subject=Re%3A%20A%20second%20shop"));
    // One app at a time; search.
    let only = get(&f.state, "/enquiries/?source=portfolio", &cookie).await;
    assert!(only.body.contains("Ellen Brooks") && !only.body.contains("Rosa Buyer"));
    let found = get(&f.state, "/enquiries/?q=saturday", &cookie).await;
    assert!(found.body.contains("Rosa Buyer") && !found.body.contains("Ellen Brooks"));

    // Each app's own statuses, saved through the inbox.
    let saved = post(
        &f.state,
        &format!("/enquiries/portfolio/{pf}/"),
        &cookie,
        &[("status", "proposal"), ("note", "Sent Tuesday"), ("back", "/vuuut/enquiries/")],
    )
    .await;
    assert_eq!(saved.flash(), "Saved.", "{}", saved.location);
    assert!(saved.location.ends_with(&format!("#e-{pf}")), "{}", saved.location);
    assert_eq!(status_of(&f, "portfolio_enquiries", &pf).await, "proposal");
    post(&f.state, &format!("/enquiries/properties/{pe}/"), &cookie, &[("status", "viewing")]).await;
    assert_eq!(status_of(&f, "property_enquiries", &pe).await, "viewing");
    // Another app's status is refused.
    let wrong = post(&f.state, &format!("/enquiries/podcast/{pc}/"), &cookie, &[("status", "viewing")]).await;
    assert!(wrong.flash().contains("Choose a status"), "{}", wrong.flash());
    post(&f.state, &format!("/enquiries/podcast/{pc}/"), &cookie, &[("status", "answered")]).await;
    // Stages: the brief and the viewing are in progress, the request closed.
    let new = get(&f.state, "/enquiries/", &cookie).await;
    assert!(!new.body.contains("Ellen Brooks") && !new.body.contains("Gus Guest"));
    let open = get(&f.state, "/enquiries/?stage=open", &cookie).await;
    assert!(
        open.body.contains("Ellen Brooks")
            && open.body.contains("Rosa Buyer")
            && open.body.contains("Sent Tuesday")
            && open.body.contains("Proposal sent")
    );
    assert!(get(&f.state, "/enquiries/?stage=closed", &cookie).await.body.contains("Gus Guest"));
    // A `back` off the inbox is not followed.
    let away = post(
        &f.state,
        &format!("/enquiries/podcast/{pc}/"),
        &cookie,
        &[("status", "answered"), ("back", "https://evil.test/")],
    )
    .await;
    assert!(away.location.starts_with("/vuuut/enquiries/"), "{}", away.location);

    // The apps' old inboxes point to the Enquiries screen inside each app, a
    // property's filter kept.
    let old = get(&f.state, &format!("/properties/enquiries/?property={home}"), &cookie).await;
    assert!(
        old.status.is_redirection()
            && old.location.starts_with("/vuuut/properties/inbox/")
            && old.location.contains(&home),
        "{}",
        old.location
    );
    let filtered = get(&f.state, old.location.trim_start_matches("/vuuut"), &cookie).await;
    assert!(filtered.body.contains("Rosa Buyer") && !filtered.body.contains("Ellen Brooks"));
    assert!(get(&f.state, "/portfolio/enquiries/", &cookie).await.location.ends_with("/vuuut/portfolio/inbox/"));
    assert!(get(&f.state, "/podcast/requests/", &cookie).await.location.ends_with("/vuuut/podcast/inbox/"));

    // Delete.
    let gone = post(
        &f.state,
        &format!("/enquiries/podcast/{pc}/delete/"),
        &cookie,
        &[("back", "/vuuut/enquiries/?stage=closed")],
    )
    .await;
    assert_eq!(gone.flash(), "Deleted.");
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM podcast_requests").fetch_one(&f.state.db).await.unwrap(),
        0
    );
}
