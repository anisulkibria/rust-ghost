//! Tools → Staffs, Roles & Permissions (the permission half) end to end, through the real admin
//! router and its enforcement middleware: the screens are the Owner's alone;
//! a custom role widens and narrows what its holders reach, and stops
//! applying the moment their built-in role is changed elsewhere; personal
//! exceptions sit on top and separate viewing from changing; the Owner can
//! be neither assigned nor overridden; deleting a role takes its access
//! away; and a backup restores roles and who holds them onto another site.

// Each test file carries its own copy of the shared fixture helpers;
// not every file uses every one.
#![allow(dead_code)]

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
}

impl Fixture {
    async fn session(&self) -> String {
        let id = vuuut_db::repos::sessions::create(&self.state.db, &self.owner).await.unwrap();
        format!("vuuut-admin-session={id}")
    }

    async fn author_session(&self) -> String {
        let id = vuuut_core::ids::new_id();
        sqlx::query("INSERT INTO users (id, name, slug, password, email, status, created_at) VALUES (?, 'An author', ?, 'unused', ?, 'active', '2026-11-01 00:00:00')")
            .bind(&id).bind(format!("an-author-{id}")).bind(format!("author-{id}@example.test")).execute(&self.state.db).await.unwrap();
        let role: String = sqlx::query_scalar("SELECT id FROM roles WHERE name = 'Author' LIMIT 1")
            .fetch_one(&self.state.db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO roles_users (id, role_id, user_id) VALUES (?, ?, ?)")
            .bind(vuuut_core::ids::new_id())
            .bind(&role)
            .bind(&id)
            .execute(&self.state.db)
            .await
            .unwrap();
        let session = vuuut_db::repos::sessions::create(&self.state.db, &id).await.unwrap();
        format!("vuuut-admin-session={session}")
    }
}

/// A content folder of this test's own, so CVs land somewhere disposable.
fn content_dir() -> String {
    let dir = std::env::temp_dir().join(format!("vuuut-roles-test-{}", vuuut_core::ids::new_id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.to_string_lossy().into_owned()
}

async fn fixture() -> Fixture {
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    let owner = vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!(ORIGIN)),
        ("title".into(), serde_json::json!("Roles test")),
        ("timezone".into(), serde_json::json!("Etc/UTC")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {"content_path": content_dir()}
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
        firewall: vuuut_db::repos::firewall::RuleCache::empty(),
    };
    Fixture { _db: test_db, state, owner: owner.id }
}

struct Reply {
    status: StatusCode,
    location: String,
    headers: axum::http::HeaderMap,
    body: String,
}

impl Reply {
    fn flash(&self) -> String {
        let Some(query) = self.location.split_once('?').map(|(_, q)| q) else { return String::new() };
        form_urlencoded::parse(query.as_bytes())
            .filter(|(k, _)| k == "ok" || k == "error")
            .map(|(_, v)| v.into_owned())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

async fn admin(
    state: &vuuut_api::AppState,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    origin: Option<&str>,
    form: Option<&[(&str, &str)]>,
) -> Reply {
    let mut request = Request::builder().method(method).uri(uri).header("host", HOST).header("accept", "text/html");
    if let Some(c) = cookie {
        request = request.header("cookie", c);
    }
    if let Some(o) = origin {
        request = request.header("origin", o);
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
    let headers = response.headers().clone();
    let location = headers.get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, location, headers, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn get(state: &vuuut_api::AppState, uri: &str, cookie: &str) -> Reply {
    admin(state, "GET", uri, Some(cookie), None, None).await
}

async fn post(state: &vuuut_api::AppState, uri: &str, cookie: &str, pairs: &[(&str, &str)]) -> Reply {
    admin(state, "POST", uri, Some(cookie), Some(ORIGIN), Some(pairs)).await
}

#[allow(dead_code)]
async fn site(
    state: &vuuut_api::AppState,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    form: Option<&[(&str, &str)]>,
) -> Reply {
    let mut req = Request::builder().method(method).uri(uri).header("host", HOST).header("accept", "text/html");
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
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
    let headers = response.headers().clone();
    let location = headers.get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, location, headers, body: String::from_utf8_lossy(&bytes).into_owned() }
}

const SITE: &[(&str, &str)] = &[("origin", ORIGIN)];

async fn member(f: &Fixture, email: &str, name: &str) -> String {
    let id = vuuut_core::ids::new_id();
    let transient = vuuut_core::ids::uuid_v4();
    sqlx::query("INSERT INTO members (id, uuid, transient_id, email, name, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 'free', '2026-11-01 00:00:00', '2026-11-01 00:00:00')")
        .bind(&id).bind(vuuut_core::ids::uuid_v4()).bind(&transient).bind(email).bind(name).execute(&f.state.db).await.unwrap();
    vuuut_api::members::member_cookie_for_test(&f.state, &transient)
}

/// A multipart body: text fields, and optionally one file.
fn multipart(fields: &[(&str, &str)], file: Option<(&str, &str, &[u8])>) -> (String, Vec<u8>) {
    let boundary = "----vuuuttestboundary";
    let mut out: Vec<u8> = Vec::new();
    for (k, v) in fields {
        out.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n").as_bytes());
    }
    if let Some((name, filename, bytes)) = file {
        out.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
        out.extend(bytes);
        out.extend(b"\r\n");
    }
    out.extend(format!("--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), out)
}

async fn send(
    f: &Fixture,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<(String, Vec<u8>)>,
    extra: &[(&str, &str)],
) -> Reply {
    let mut req = Request::builder().method(method).uri(uri).header("host", HOST);
    if !extra.iter().any(|(k, _)| *k == "accept") {
        req = req.header("accept", "text/html");
    }
    if let Some(c) = cookie {
        req = req.header("cookie", c);
    }
    for (k, v) in extra {
        req = req.header(*k, *v);
    }
    let body = match body {
        Some((ct, bytes)) => {
            req = req.header("content-type", ct);
            Body::from(bytes)
        }
        None => Body::empty(),
    };
    let response = vuuut_front::site_router(f.state.clone()).oneshot(req.body(body).unwrap()).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let location = headers.get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, location, headers, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn page(f: &Fixture, uri: &str, cookie: Option<&str>) -> Reply {
    send(f, "GET", uri, cookie, None, &[]).await
}

async fn form(f: &Fixture, uri: &str, cookie: &str, pairs: &[(&str, &str)]) -> Reply {
    let mut s = form_urlencoded::Serializer::new(String::new());
    for (k, v) in pairs {
        s.append_pair(k, v);
    }
    send(
        f,
        "POST",
        uri,
        Some(cookie),
        Some(("application/x-www-form-urlencoded".into(), s.finish().into_bytes())),
        SITE,
    )
    .await
}

async fn multi(
    f: &Fixture,
    uri: &str,
    cookie: &str,
    fields: &[(&str, &str)],
    file: Option<(&str, &str, &[u8])>,
) -> Reply {
    send(f, "POST", uri, Some(cookie), Some(multipart(fields, file)), SITE).await
}

use vuuut_db::repos::staff_roles as repo;

impl Fixture {
    /// A staff member with a built-in role, and their session cookie.
    async fn staff(&self, role: &str, email: &str) -> (String, String) {
        let id = vuuut_core::ids::new_id();
        sqlx::query("INSERT INTO users (id, name, slug, password, email, status, created_at) VALUES (?, ?, ?, 'unused', ?, 'active', '2026-11-01 00:00:00')")
            .bind(&id).bind(format!("{role} Person")).bind(format!("p-{id}")).bind(email).execute(&self.state.db).await.unwrap();
        let rid: String = sqlx::query_scalar("SELECT id FROM roles WHERE name = ? LIMIT 1")
            .bind(role)
            .fetch_one(&self.state.db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO roles_users (id, role_id, user_id) VALUES (?, ?, ?)")
            .bind(vuuut_core::ids::new_id())
            .bind(&rid)
            .bind(&id)
            .execute(&self.state.db)
            .await
            .unwrap();
        let session = vuuut_db::repos::sessions::create(&self.state.db, &id).await.unwrap();
        (id, format!("vuuut-admin-session={session}"))
    }
}

/// Every editor field as the screen posts it, with `set` changed.
fn grants_form<'a>(role: &'a str, set: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut v: Vec<(&str, &str)> = vec![
        ("role", role),
        ("tools:*", "none"),
        ("settings:*", "none"),
        ("posts", "edit_all"),
        ("pages", "edit_all"),
        ("tags", "manage"),
    ];
    v.extend_from_slice(set);
    v
}

#[tokio::test]
async fn the_screens_are_the_owners_alone() {
    let f = fixture().await;
    let (_, admin_cookie) = f.staff("Administrator", "admin@example.test").await;
    let owner = f.session().await;
    let screens = [
        "/permissions/",
        "/permissions/roles/new/",
        "/permissions/users/",
        "/permissions/compare/",
        "/permissions/activity/",
        "/permissions/backup/",
        "/permissions/export.json",
    ];
    for uri in screens {
        let anon = admin(&f.state, "GET", uri, None, None, None).await;
        assert!(anon.status.is_redirection() || anon.status == StatusCode::FORBIDDEN, "{uri}: {}", anon.status);
        assert_ne!(get(&f.state, uri, &admin_cookie).await.status, StatusCode::OK, "{uri} opened for an Administrator");
        assert_eq!(get(&f.state, uri, &owner).await.status, StatusCode::OK, "{uri}");
    }
    let forged = admin(
        &f.state,
        "POST",
        "/permissions/roles/new/",
        Some(&owner),
        Some("https://elsewhere.example"),
        Some(&[("name", "X"), ("base", "Editor")]),
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
    // A role may not take a built-in name, or be based on the Owner.
    assert!(post(&f.state, "/permissions/roles/new/", &owner, &[("name", "Editor"), ("base", "Editor")])
        .await
        .flash()
        .contains("built-in"));
    assert!(post(&f.state, "/permissions/roles/new/", &owner, &[("name", "Boss"), ("base", "Owner")])
        .await
        .flash()
        .contains("based on"));
}

#[tokio::test]
async fn staffs_and_permissions_are_one_tool_and_presets_cover_the_newer_tools() {
    let f = fixture().await;
    let owner = f.session().await;
    let (_, admin_cookie) = f.staff("Administrator", "ad@example.test").await;
    let (support_id, agent) = f.staff("Contributor", "help@example.test").await;

    // A settings group since 2026-12-10.
    let hub = get(&f.state, "/settings/", &owner).await;
    assert!(hub.body.contains("Staffs"), "the group is listed");
    assert!(!hub.body.contains(r#"class="tool-card" href="/vuuut/permissions/""#), "no second card");

    // the Owner moves between people and roles on one tab bar
    let people = get(&f.state, "/staffs/", &owner).await;
    assert_eq!(people.status, StatusCode::OK);
    for tab in ["/vuuut/permissions/", "/vuuut/permissions/users/", "/vuuut/permissions/compare/"] {
        assert!(people.body.contains(&format!(r#"href="{tab}""#)), "{tab}");
    }
    let roles = get(&f.state, "/permissions/", &owner).await;
    assert!(
        roles.body.contains(r#"href="/vuuut/staffs/""#) && roles.body.contains("Selling &amp; bookings"),
        "grouped tools"
    );
    // an Administrator manages people but never sees the permission tabs
    let theirs = get(&f.state, "/staffs/", &admin_cookie).await;
    assert_eq!(theirs.status, StatusCode::OK);
    assert!(!theirs.body.contains(r#"href="/vuuut/permissions/users/""#));

    // a ready-made role reaches the tools it names, on top of its base
    let new = get(&f.state, "/permissions/roles/new/", &owner).await;
    assert!(new.body.contains(r#"name="preset" value="support-agent""#));
    let r = post(
        &f.state,
        "/permissions/roles/new/",
        &owner,
        &[("preset", "support-agent"), ("name", "Support agent"), ("base", "Contributor"), ("color", "teal")],
    )
    .await;
    assert!(r.flash().contains("Created Support agent"), "{}", r.location);
    let r = post(
        &f.state,
        &format!("/permissions/users/{support_id}/"),
        &owner,
        &[("action", "assign"), ("role", "custom:support-agent")],
    )
    .await;
    assert!(r.flash().contains("now Support agent"), "{}", r.location);
    assert_eq!(get(&f.state, "/support/", &agent).await.status, StatusCode::OK, "the preset grants the help desk");
    assert_eq!(get(&f.state, "/seo/", &agent).await.status, StatusCode::FORBIDDEN, "and nothing it did not name");
}

#[tokio::test]
async fn a_custom_role_widens_and_narrows_and_stops_when_the_base_changes() {
    let f = fixture().await;
    let owner = f.session().await;
    let (editor_id, editor) = f.staff("Editor", "ed@example.test").await;
    assert_eq!(
        get(&f.state, "/ecom/", &editor).await.status,
        StatusCode::FORBIDDEN,
        "an Editor has no tools by default"
    );

    let r = post(
        &f.state,
        "/permissions/roles/new/",
        &owner,
        &[("name", "Shop manager"), ("base", "Editor"), ("clone", "builtin:Editor"), ("color", "green")],
    )
    .await;
    assert!(r.flash().contains("Created Shop manager"), "{}", r.location);
    let r = post(
        &f.state,
        "/permissions/",
        &owner,
        &grants_form("shop-manager", &[("tools:ecom", "edit"), ("settings:payments", "view"), ("tags", "view")]),
    )
    .await;
    assert!(r.flash().contains("Saved Shop manager"), "{}", r.location);
    let r = post(
        &f.state,
        &format!("/permissions/users/{editor_id}/"),
        &owner,
        &[("action", "assign"), ("role", "custom:shop-manager")],
    )
    .await;
    assert!(r.flash().contains("now Shop manager"), "{}", r.location);

    assert_eq!(get(&f.state, "/ecom/", &editor).await.status, StatusCode::OK, "the custom role widens");
    assert_eq!(get(&f.state, "/seo/", &editor).await.status, StatusCode::FORBIDDEN);
    assert_eq!(get(&f.state, "/tags/", &editor).await.status, StatusCode::OK);
    let users = get(&f.state, "/permissions/users/", &owner).await;
    assert!(users.body.contains("Shop manager") && !users.body.contains("Not applied"));

    // Changed to Author under Settings → Staff: the custom role stops applying.
    vuuut_db::repos::staff::set_role(&f.state.db, &editor_id, "Author").await.unwrap();
    assert_eq!(get(&f.state, "/ecom/", &editor).await.status, StatusCode::FORBIDDEN);
    assert!(get(&f.state, "/permissions/users/", &owner).await.body.contains("Not applied"));
    // Assigning again repairs it.
    post(
        &f.state,
        &format!("/permissions/users/{editor_id}/"),
        &owner,
        &[("action", "assign"), ("role", "custom:shop-manager")],
    )
    .await;
    assert_eq!(get(&f.state, "/ecom/", &editor).await.status, StatusCode::OK);

    // Deleting the role takes its access away; the person keeps the base.
    let r = post(&f.state, "/permissions/roles/shop-manager/delete/", &owner, &[]).await;
    assert!(r.flash().contains("keep their Editor role"), "{}", r.location);
    assert_eq!(get(&f.state, "/ecom/", &editor).await.status, StatusCode::FORBIDDEN);
    assert_eq!(vuuut_db::repos::users::role_name(&f.state.db, &editor_id).await.unwrap().as_deref(), Some("Editor"));
    assert!(repo::assignment(&f.state.db, &editor_id).await.is_none());
    let log = get(&f.state, "/permissions/activity/", &owner).await;
    assert!(
        log.body.contains("Created a role")
            && log.body.contains("Deleted a role")
            && log.body.contains("Changed someone")
    );
}

#[tokio::test]
async fn personal_exceptions_separate_viewing_from_changing_and_never_touch_the_owner() {
    let f = fixture().await;
    let owner = f.session().await;
    let (author_id, author) = f.staff("Author", "au@example.test").await;
    assert_eq!(get(&f.state, "/routes/redirects/", &author).await.status, StatusCode::FORBIDDEN);
    let r = post(
        &f.state,
        &format!("/permissions/users/{author_id}/"),
        &owner,
        &[
            ("action", "overrides"),
            ("tools:routes", "view"),
            ("tools:bogus key", "edit"),
            ("posts", "view_all"),
            ("note", "Covers for Sam"),
        ],
    )
    .await;
    assert!(r.flash().contains("Exceptions saved"), "{}", r.location);
    assert_eq!(get(&f.state, "/routes/redirects/", &author).await.status, StatusCode::OK, "may open it");
    let write = admin(
        &f.state,
        "POST",
        "/routes/redirects/",
        Some(&author),
        Some(ORIGIN),
        Some(&[("from", "/a"), ("to", "/b")]),
    )
    .await;
    assert_eq!(write.status, StatusCode::FORBIDDEN, "but not change it");
    let (o, note) = repo::overrides(&f.state.db, &author_id).await;
    assert_eq!((o.count(), note.as_str()), (2, "Covers for Sam"), "the bogus key was dropped");
    let page_ = get(&f.state, &format!("/permissions/users/{author_id}/"), &owner).await;
    assert!(page_.body.contains("personal") && page_.body.contains("2 personal exceptions"));
    post(&f.state, &format!("/permissions/users/{author_id}/"), &owner, &[("action", "overrides"), ("clear", "1")])
        .await;
    assert_eq!(get(&f.state, "/routes/redirects/", &author).await.status, StatusCode::FORBIDDEN);

    // The Owner: not assignable, not overridable.
    let owner_id = vuuut_db::repos::users::find_owner(&f.state.db).await.unwrap().unwrap().id;
    assert!(post(
        &f.state,
        &format!("/permissions/users/{owner_id}/"),
        &owner,
        &[("action", "overrides"), ("tools:seo", "none")]
    )
    .await
    .flash()
    .contains("cannot"));
    assert!(post(
        &f.state,
        &format!("/permissions/users/{owner_id}/"),
        &owner,
        &[("action", "assign"), ("role", "builtin:Contributor")]
    )
    .await
    .flash()
    .contains("cannot"));
    assert_eq!(get(&f.state, "/seo/", &owner).await.status, StatusCode::OK);
}

#[tokio::test]
async fn compare_shows_every_role_and_a_backup_restores_onto_another_site() {
    let f = fixture().await;
    let owner = f.session().await;
    let (ed_id, _) = f.staff("Editor", "ed@example.test").await;
    post(
        &f.state,
        "/permissions/roles/new/",
        &owner,
        &[("name", "SEO editor"), ("base", "Editor"), ("color", "purple")],
    )
    .await;
    post(
        &f.state,
        "/permissions/",
        &owner,
        &grants_form("seo-editor", &[("settings:seo", "edit"), ("tools:routes", "edit")]),
    )
    .await;
    post(
        &f.state,
        &format!("/permissions/users/{ed_id}/"),
        &owner,
        &[("action", "assign"), ("role", "custom:seo-editor")],
    )
    .await;
    let cmp = get(&f.state, "/permissions/compare/", &owner).await;
    assert!(cmp.body.contains("SEO editor") && cmp.body.contains("Contributor") && cmp.body.contains("pm-differs"));

    let backup = get(&f.state, "/permissions/export.json", &owner).await;
    assert!(backup.body.contains("\"format\": \"vuuut-roles\"") && backup.body.contains("ed@example.test"));

    // Another site with the same person under a different id.
    let g = fixture().await;
    let owner2 = g.session().await;
    let (ed2, ed2_cookie) = g.staff("Contributor", "ed@example.test").await;
    let bad =
        post(&g.state, "/permissions/import/", &owner2, &[("backup", "{\"format\":\"nope\"}"), ("confirm", "1")]).await;
    assert!(bad.flash().contains("not a roles backup"));
    let r = post(&g.state, "/permissions/import/", &owner2, &[("backup", &backup.body), ("confirm", "1")]).await;
    assert!(r.flash().contains("Restored"), "{}", r.location);
    assert_eq!(repo::assignment(&g.state.db, &ed2).await.as_deref(), Some("seo-editor"));
    assert_eq!(
        vuuut_db::repos::users::role_name(&g.state.db, &ed2).await.unwrap().as_deref(),
        Some("Editor"),
        "moved onto the role's base"
    );
    assert_eq!(get(&g.state, "/seo/", &ed2_cookie).await.status, StatusCode::OK);
}
