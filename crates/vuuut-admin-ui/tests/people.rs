//! Tools → Team & People end to end (migration 0080): one profile shared by
//! Booking staff, Real Estate agents, Podcast hosts and guests, the
//! Portfolio team and Institute staff. The People screens; adding someone
//! to an app from the app's own picker (an existing person, or someone new);
//! a profile edit reaching every app; a delete refused while they are in an
//! app; and the older form posts (no `person_id`) that still work and
//! update the person.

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

async fn scalar(f: &Fixture, sql: &str, bind: &str) -> String {
    sqlx::query_scalar::<_, vuuut_db::types::Text>(sql)
        .bind(bind)
        .fetch_optional(&f.state.db)
        .await
        .unwrap()
        .map(|t| t.0)
        .unwrap_or_default()
}

async fn count(f: &Fixture, sql: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(sql).fetch_one(&f.state.db).await.unwrap()
}

fn id_from(location: &str, base: &str) -> String {
    location.trim_start_matches("/vuuut").trim_start_matches(base).split(['/', '?']).next().unwrap_or("").to_string()
}

#[tokio::test]
async fn one_profile_reaches_every_app() {
    let f = fixture().await;
    let cookie = f.session().await;

    // The screens open, empty and then with someone.
    let list = get(&f.state, "/people/", &cookie).await;
    assert_eq!(list.status, StatusCode::OK, "{}", list.body);
    assert!(list.body.contains("Nobody yet"));
    assert_eq!(get(&f.state, "/people/new/", &cookie).await.status, StatusCode::OK);

    let made = post(
        &f.state,
        "/people/new/",
        &cookie,
        &[
            ("name", "Dr Ana Marsh"),
            ("title", "Dentist"),
            ("email", "ana@example.test"),
            ("phone", "+1 503 555 0148"),
            ("bio", "Twenty years of gentle dentistry."),
            ("links", "https://linkedin.com/in/ana"),
        ],
    )
    .await;
    assert_eq!(made.status, StatusCode::SEE_OTHER, "{}", made.flash());
    let ana = id_from(&made.location, "/people/");
    assert_eq!(ana.len(), 24, "{}", made.location);
    let page = get(&f.state, &format!("/people/{ana}/"), &cookie).await;
    assert!(page.body.contains("Dr Ana Marsh") && page.body.contains("Add as staff"), "the editor offers the apps");

    // Booking picks her from its own picker; its own settings stay its own.
    let picker = get(&f.state, "/booking/staff/new/", &cookie).await;
    assert!(
        picker.body.contains(r#"name="person_id__name""#)
            && picker.body.contains("New person…")
            && picker.body.contains(&ana),
        "the booking editor lists her"
    );
    let staff = post(
        &f.state,
        "/booking/staff/new/",
        &cookie,
        &[("person_id", &ana), ("status", "active"), ("tint", "teal"), ("sort_order", "2")],
    )
    .await;
    assert_eq!(staff.status, StatusCode::SEE_OTHER, "{}", staff.flash());
    let row = id_from(&staff.location, "/booking/staff/");
    assert_eq!(scalar(&f, "SELECT person_id FROM people_roles WHERE id = ?", &row).await, ana);
    assert_eq!(
        scalar(&f, "SELECT p.name FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.id = ?", &row).await,
        "Dr Ana Marsh"
    );
    assert_eq!(
        scalar(&f, "SELECT p.email FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.id = ?", &row).await,
        "ana@example.test"
    );
    let data: serde_json::Value =
        serde_json::from_str(&scalar(&f, "SELECT data FROM people_roles WHERE id = ?", &row).await).unwrap();
    assert_eq!(data["tint"], "teal", "booking's own field is the role's");
    assert_eq!(count(&f, "SELECT COUNT(*) FROM people").await, 1, "no second person was made");
    let edit = get(&f.state, &format!("/booking/staff/{row}/"), &cookie).await;
    assert!(
        edit.body.contains("Edit profile") && edit.body.contains(&format!("/vuuut/people/{ana}/?back=")),
        "the app shows the profile, edited in People"
    );

    // Picking her twice for the same app is refused.
    let twice = post(&f.state, "/booking/staff/new/", &cookie, &[("person_id", &ana), ("status", "active")]).await;
    assert!(twice.flash().contains("already here"), "{}", twice.flash());

    // The Institute too; the profile fields posted by a stale form are
    // ignored in favour of the profile.
    let ims = post(
        &f.state,
        "/ims/staff/new/",
        &cookie,
        &[
            ("person_id", &ana),
            ("name", "Someone else"),
            ("kind", "teaching"),
            ("status", "active"),
            ("public", "1"),
            ("qualifications", "BDS"),
        ],
    )
    .await;
    assert_eq!(ims.status, StatusCode::SEE_OTHER, "{}", ims.flash());
    assert_eq!(scalar(&f, "SELECT p.name FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'ims' AND r.person_id = ?", &ana).await, "Dr Ana Marsh");
    assert_eq!(scalar(&f, "SELECT p.title FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'ims' AND r.person_id = ?", &ana).await, "Dentist");

    // One edit in People reaches both apps, and comes back where it began.
    let saved = post(
        &f.state,
        &format!("/people/{ana}/?back=%2Fvuuut%2Fbooking%2Fstaff%2F{row}%2F"),
        &cookie,
        &[("name", "Dr Ana Marsh-Lee"), ("title", "Lead dentist"), ("email", "ana@example.test"), ("status", "active")],
    )
    .await;
    assert_eq!(saved.status, StatusCode::SEE_OTHER);
    assert!(saved.location.starts_with(&format!("/vuuut/booking/staff/{row}/")), "{}", saved.location);
    assert_eq!(
        scalar(&f, "SELECT p.name FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.id = ?", &row).await,
        "Dr Ana Marsh-Lee"
    );
    assert_eq!(
        scalar(&f, "SELECT p.title FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.id = ?", &row).await,
        "Lead dentist"
    );
    assert_eq!(scalar(&f, "SELECT p.title FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'ims' AND r.person_id = ?", &ana).await, "Lead dentist");
    // A `back` off the admin is not followed.
    let away = post(
        &f.state,
        &format!("/people/{ana}/?back=https%3A%2F%2Fevil.test%2F"),
        &cookie,
        &[("name", "Dr Ana Marsh-Lee"), ("status", "active")],
    )
    .await;
    assert!(away.location.starts_with(&format!("/vuuut/people/{ana}/")), "{}", away.location);

    // The list shows her in both apps.
    let list = get(&f.state, "/people/?app=ims", &cookie).await;
    assert!(
        list.body.contains("Dr Ana Marsh-Lee")
            && list.body.contains("pp-app-booking")
            && list.body.contains("pp-app-ims")
    );

    // Still in apps: delete is refused; out of them, it goes.
    let refused = post(&f.state, &format!("/people/{ana}/delete/"), &cookie, &[]).await;
    assert!(refused.flash().contains("Still in"), "{}", refused.flash());
    post(&f.state, &format!("/booking/staff/{row}/delete/"), &cookie, &[]).await;
    let ims_row = scalar(&f, "SELECT id FROM people_roles WHERE app = 'ims' AND person_id = ?", &ana).await;
    post(&f.state, &format!("/ims/staff/{ims_row}/delete/"), &cookie, &[]).await;
    let gone = post(&f.state, &format!("/people/{ana}/delete/"), &cookie, &[]).await;
    assert!(gone.flash().contains("Deleted"), "{}", gone.flash());
    assert_eq!(count(&f, "SELECT COUNT(*) FROM people").await, 0);
}

#[tokio::test]
async fn someone_new_from_an_app_and_older_forms() {
    let f = fixture().await;
    let cookie = f.session().await;

    // "Someone new…" from the Portfolio team picker makes the person.
    let new = post(
        &f.state,
        "/portfolio/team/new/",
        &cookie,
        &[("person_id", "new"), ("person_name", "Kit Doe"), ("status", "active"), ("sort_order", "1")],
    )
    .await;
    assert_eq!(new.status, StatusCode::SEE_OTHER, "{}", new.flash());
    let kit = scalar(&f, "SELECT id FROM people WHERE name = ?", "Kit Doe").await;
    assert!(!kit.is_empty());
    assert_eq!(scalar(&f, "SELECT r.person_id FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'portfolio' AND p.name = ?", "Kit Doe").await, kit);
    assert_eq!(count(&f, "SELECT COUNT(*) FROM people").await, 1);
    // …and with no name, nothing is made.
    let blank = post(&f.state, "/portfolio/team/new/", &cookie, &[("person_id", "new"), ("person_name", " ")]).await;
    assert!(!blank.flash().is_empty() && blank.location.contains("/portfolio/team/new/"), "{}", blank.location);
    assert_eq!(count(&f, "SELECT COUNT(*) FROM people").await, 1);

    // An older form (no person_id) still works, and makes the person.
    let agent = post(
        &f.state,
        "/properties/agents/new/",
        &cookie,
        &[("name", "Ola Agent"), ("email", "ola@example.test"), ("title", "Negotiator")],
    )
    .await;
    assert_eq!(agent.status, StatusCode::SEE_OTHER, "{}", agent.flash());
    let ola = scalar(&f, "SELECT r.person_id FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'properties' AND p.email = ?", "ola@example.test").await;
    assert_eq!(scalar(&f, "SELECT name FROM people WHERE id = ?", &ola).await, "Ola Agent");
    // The same email from another app is the same person.
    post(&f.state, "/podcast/people/new/", &cookie, &[("name", "Ola Agent"), ("title", "Guest")]).await;
    let ims = post(
        &f.state,
        "/ims/staff/new/",
        &cookie,
        &[("name", "Ola Agent"), ("email", "ola@example.test"), ("kind", "teaching"), ("status", "active")],
    )
    .await;
    assert_eq!(ims.status, StatusCode::SEE_OTHER, "{}", ims.flash());
    assert_eq!(scalar(&f, "SELECT r.person_id FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'ims' AND p.email = ?", "ola@example.test").await, ola);
    // An older edit renames them everywhere: the latest save wins.
    let agent_id = scalar(&f, "SELECT r.id FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'properties' AND p.email = ?", "ola@example.test").await;
    let renamed = post(
        &f.state,
        &format!("/properties/agents/{agent_id}/"),
        &cookie,
        &[("name", "Ola Agentson"), ("email", "ola@example.test"), ("title", "Negotiator")],
    )
    .await;
    assert_eq!(renamed.status, StatusCode::SEE_OTHER, "{}", renamed.flash());
    assert_eq!(scalar(&f, "SELECT name FROM people WHERE id = ?", &ola).await, "Ola Agentson");
    assert_eq!(scalar(&f, "SELECT p.name FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'ims' AND r.person_id = ?", &ola).await, "Ola Agentson");

    // Themes get no contact details through `people`.
    let views = vuuut_db::repos::people::views(&f.state.db).await;
    let json = serde_json::to_string(&views.iter().map(vuuut_core::people::person_json).collect::<Vec<_>>()).unwrap();
    assert!(json.contains("Ola Agentson") && !json.contains("ola@example.test"), "{json}");
}

#[tokio::test]
async fn a_person_is_added_to_and_taken_out_of_every_app_from_their_page() {
    let f = fixture().await;
    let cookie = f.session().await;
    let made = post(
        &f.state,
        "/people/new/",
        &cookie,
        &[("name", "Mo Field"), ("email", "mo@example.test"), ("status", "active")],
    )
    .await;
    let pid = id_from(&made.location, "/people/");
    let page = get(&f.state, &format!("/people/{pid}/"), &cookie).await;
    let here = format!("/vuuut/people/{pid}/");
    let ret: String = form_urlencoded::byte_serialize(format!("{here}#pp-apps").as_bytes()).collect();
    for (key, base) in [
        ("booking", "/booking/staff/"),
        ("properties", "/properties/agents/"),
        ("podcast", "/podcast/people/"),
        ("portfolio", "/portfolio/team/"),
        ("ims", "/ims/staff/"),
    ] {
        // The page's own add form for the app, posted as the button would.
        assert!(page.body.contains(&format!(r#"id="pp-add-{key}""#)), "{key}: offered");
        let mut pairs = vec![("person_id", pid.as_str()), ("status", "active"), ("sort_order", "0")];
        if key == "ims" {
            pairs.push(("kind", "teaching"));
        }
        let added = post(&f.state, &format!("{base}new/?return_to={ret}"), &cookie, &pairs).await;
        assert!(
            added.location.starts_with(&here),
            "{key}: back on their page, got {} ({})",
            added.location,
            added.flash()
        );
        let row = scalar(&f, &format!("SELECT id FROM people_roles WHERE app = '{key}' AND person_id = ?"), &pid).await;
        assert!(!row.is_empty(), "{key}: added");
        let out = post(&f.state, &format!("{base}{row}/delete/?return_to={ret}"), &cookie, &[]).await;
        assert!(out.location.starts_with(&here), "{key}: back after removing, got {}", out.location);
        assert!(
            scalar(&f, &format!("SELECT id FROM people_roles WHERE app = '{key}' AND person_id = ?"), &pid)
                .await
                .is_empty(),
            "{key}: taken out"
        );
    }
    // The person stays.
    assert_eq!(scalar(&f, "SELECT name FROM people WHERE id = ?", &pid).await, "Mo Field");
}
