//! Tools → Page Builder & Visual Editor end to end: refusals first, then a
//! layout saved through the editor's endpoint and read back through the real
//! public router — escaped, swapped in for the post body, switched off again —
//! plus revisions, templates and a settings change re-drawing every layout.
//! One test owns the public sequence, because the page cache's content
//! generation is process-wide.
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

    /// A session for somebody who is not an administrator.
    async fn author_session(&self) -> String {
        let id = vuuut_core::ids::new_id();
        sqlx::query(
            "INSERT INTO users (id, name, slug, password, email, status, created_at) \
             VALUES (?, 'An author', ?, 'unused', ?, 'active', '2026-11-01 00:00:00')",
        )
        .bind(&id)
        .bind(format!("an-author-{id}"))
        .bind(format!("author-{id}@example.test"))
        .execute(&self.state.db)
        .await
        .unwrap();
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

    /// A published post or page with a body, a visibility and tags.
    async fn post(&self, slug: &str, title: &str, body: &str, kind: &str, visibility: &str, tags: &[&str]) {
        let id = vuuut_core::ids::new_id();
        sqlx::query(
            "INSERT INTO posts (id, uuid, title, slug, html, plaintext, type, status, visibility, created_at, updated_at, published_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, 'published', ?, '2026-11-01 00:00:00', '2026-11-01 00:00:00', '2026-11-01 00:00:00')",
        )
        .bind(&id)
        .bind(vuuut_core::ids::uuid_v4())
        .bind(title)
        .bind(slug)
        .bind(format!("<p>{body}</p>"))
        .bind(body)
        .bind(kind)
        .bind(visibility)
        .execute(&self.state.db)
        .await
        .unwrap();
        for (i, tag) in tags.iter().enumerate() {
            let tag_id: Option<String> = sqlx::query_scalar("SELECT id FROM tags WHERE slug = ?")
                .bind(tag)
                .fetch_optional(&self.state.db)
                .await
                .unwrap();
            let tag_id = match tag_id {
                Some(t) => t,
                None => {
                    let t = vuuut_core::ids::new_id();
                    sqlx::query("INSERT INTO tags (id, name, slug, visibility, created_at, updated_at) VALUES (?, ?, ?, 'public', '2026-11-01 00:00:00', '2026-11-01 00:00:00')")
                        .bind(&t)
                        .bind(tag)
                        .bind(tag)
                        .execute(&self.state.db)
                        .await
                        .unwrap();
                    t
                }
            };
            sqlx::query("INSERT INTO posts_tags (id, post_id, tag_id, sort_order) VALUES (?, ?, ?, ?)")
                .bind(vuuut_core::ids::new_id())
                .bind(&id)
                .bind(&tag_id)
                .bind(i as i64)
                .execute(&self.state.db)
                .await
                .unwrap();
        }
    }
}

async fn fixture() -> Fixture {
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
        "database": {"connection": {"filename": ":memory:"}}, "paths": {}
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
    Fixture { _db: test_db, state, owner: owner.id }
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

struct Site {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: String,
}

async fn site(state: &vuuut_api::AppState, method: &str, uri: &str, form: Option<&[(&str, &str)]>) -> Site {
    let mut req = Request::builder().method(method).uri(uri).header("host", HOST).header("accept", "text/html");
    let body = match form {
        Some(pairs) => {
            req = req.header("content-type", "application/x-www-form-urlencoded").header("origin", ORIGIN);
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
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Site { status, headers, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn post_id(f: &Fixture, slug: &str) -> String {
    sqlx::query_scalar("SELECT id FROM posts WHERE slug = ?").bind(slug).fetch_one(&f.state.db).await.unwrap()
}

async fn json(
    state: &vuuut_api::AppState,
    uri: &str,
    cookie: Option<&str>,
    origin: Option<&str>,
    body: &serde_json::Value,
) -> Reply {
    let mut request = Request::builder()
        .method("POST")
        .uri(uri)
        .header("host", HOST)
        .header("accept", "application/json")
        .header("content-type", "application/json");
    if let Some(c) = cookie {
        request = request.header("cookie", c);
    }
    if let Some(o) = origin {
        request = request.header("origin", o);
    }
    let app = vuuut_admin_ui::admin_ui_router(state.clone()).with_state(state.clone());
    let response = app.oneshot(request.body(Body::from(body.to_string())).unwrap()).await.unwrap();
    let status = response.status();
    let location = response.headers().get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, location, body: String::from_utf8_lossy(&bytes).into_owned() }
}

fn layout() -> serde_json::Value {
    serde_json::json!({"sections": [{"id": "s1", "s": {"bg": "colour", "bg_colour": "c2"}, "cols": [
        {"id": "c1", "s": {}, "items": [
            {"id": "w1", "t": "heading", "s": {"text": "Built <script>alert(1)</script>", "tag": "h1"}},
            {"id": "w2", "t": "button", "s": {"text": "Go", "href": "javascript:alert(1)"}},
            {"id": "w3", "t": "text", "s": {"html": "<p onclick=\"x()\">Hello <b>there</b></p>"}}
        ]},
        {"id": "c2", "s": {"w": 2}, "items": [{"id": "w4", "t": "feature", "s": {"icon": "bolt", "title": "Fast"}}]}
    ]}]})
}

#[tokio::test]
async fn strangers_and_the_wrong_people_are_refused() {
    let f = fixture().await;
    f.post("designed", "About", "Original words", "page", "public", &[]).await;
    let id = post_id(&f, "designed").await;
    let editor = format!("/posts/{id}/builder/");
    let save = format!("/posts/{id}/builder/save/");

    // no session
    let r = send(&f.state, "GET", "/builder/", None, None, None).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert!(r.location.contains("/vuuut/signin/"));
    let r = send(&f.state, "GET", &editor, None, None, None).await;
    assert!(r.location.contains("/vuuut/signin/"));
    let r = json(&f.state, &save, None, Some(ORIGIN), &serde_json::json!({"layout": layout()})).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);

    // an Author: not the tool, and not somebody else's page
    let author = f.author_session().await;
    assert_eq!(get(&f.state, "/builder/", &author).await.status, StatusCode::FORBIDDEN);
    assert_eq!(get(&f.state, &editor, &author).await.status, StatusCode::FORBIDDEN);
    let r = json(&f.state, &save, Some(&author), Some(ORIGIN), &serde_json::json!({"layout": layout()})).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);

    // the owner, but from another site
    let owner = f.session().await;
    let r =
        json(&f.state, &save, Some(&owner), Some("https://evil.test"), &serde_json::json!({"layout": layout()})).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = send(
        &f.state,
        "POST",
        "/builder/settings/",
        Some(&owner),
        Some("https://evil.test"),
        Some(&[("builder_enabled", "1")]),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);

    // a bad id never reaches a query
    let r = get(&f.state, "/posts/..%2F..%2Fetc/builder/", &owner).await;
    assert_ne!(r.status, StatusCode::OK);

    // nothing was stored
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM builder_layouts").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn a_layout_is_designed_saved_shown_and_switched_off() {
    let f = fixture().await;
    let owner = f.session().await;
    f.post("designed", "About", "Original words", "page", "public", &[]).await;
    let id = post_id(&f, "designed").await;

    // the tool and the editor open
    let hub = get(&f.state, "/builder/", &owner).await;
    assert_eq!(hub.status, StatusCode::OK);
    assert!(hub.body.contains("Page Builder &amp; Visual Editor") || hub.body.contains("Page Builder & Visual Editor"));
    let page = get(&f.state, &format!("/posts/{id}/"), &owner).await;
    assert!(page.body.contains(&format!("/vuuut/posts/{id}/builder/")), "the post editor links to the builder");
    let ed = get(&f.state, &format!("/posts/{id}/builder/"), &owner).await;
    assert_eq!(ed.status, StatusCode::OK);
    assert!(ed.body.contains("id=\"vb-boot\""));
    assert!(ed.body.contains("builder-editor.js"));
    assert!(ed.body.contains("Original words"), "the first layout brings the page's own text in");
    assert!(!ed.body.contains("</script><script>"));

    // save through the editor's endpoint
    let r = json(
        &f.state,
        &format!("/posts/{id}/builder/save/"),
        Some(&owner),
        Some(ORIGIN),
        &serde_json::json!({"layout": layout(), "active": true, "showTitle": false}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);

    // the public page is drawn from the layout, escaped and cleaned
    let s = site(&f.state, "GET", "/designed/", None).await;
    assert_eq!(s.status, StatusCode::OK);
    assert!(s.body.contains("vb-page"), "layout drawn");
    assert!(s.body.contains("/public/vuuut-builder.css?v="));
    assert!(s.body.contains("Built &lt;script&gt;"));
    assert!(!s.body.contains("<script>alert(1)"));
    assert!(!s.body.contains("javascript:alert"));
    assert!(!s.body.contains("onclick"));
    assert!(s.body.contains("<p>Hello <b>there</b></p>"));
    assert!(s.body.contains("--vb-cols:minmax(0,1fr) minmax(0,2fr)"));
    assert!(s.body.contains("/public/vuuut-builder.js?v="));
    assert!(!s.body.contains("<p>Original words</p>"), "the post body is replaced");
    let css = site(&f.state, "GET", "/public/vuuut-builder.css", None).await;
    assert_eq!(css.status, StatusCode::OK);
    assert!(css.body.contains(".vb-page"));

    // the canvas: an empty root on the preview
    let uuid: String =
        sqlx::query_scalar("SELECT uuid FROM posts WHERE id = ?").bind(&id).fetch_one(&f.state.db).await.unwrap();
    let canvas = site(&f.state, "GET", &format!("/p/{uuid}/?vb=canvas"), None).await;
    assert!(canvas.body.contains("data-vb-canvas"));
    assert!(!canvas.body.contains("/public/staff-toolbar.js"));

    // a second save keeps the first as a revision
    let mut second = layout();
    second["sections"][0]["cols"][0]["items"][0]["s"]["text"] = serde_json::json!("Second version");
    let r = json(
        &f.state,
        &format!("/posts/{id}/builder/save/"),
        Some(&owner),
        Some(ORIGIN),
        &serde_json::json!({"layout": second, "active": true}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let revs = get(&f.state, &format!("/posts/{id}/builder/revisions/"), &owner).await;
    let v: serde_json::Value = serde_json::from_str(&revs.body).unwrap();
    let list = v["revisions"].as_array().unwrap();
    assert_eq!(list.len(), 1);
    let rid = list[0]["id"].as_str().unwrap();
    let one = get(&f.state, &format!("/posts/{id}/builder/revisions/{rid}/"), &owner).await;
    assert!(one.body.contains("Built"), "{}", one.body);

    // a template, listed in the tool
    let r = json(
        &f.state,
        &format!("/posts/{id}/builder/templates/"),
        Some(&owner),
        Some(ORIGIN),
        &serde_json::json!({"name": "My hero", "kind": "section", "data": layout()}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(get(&f.state, "/builder/templates/", &owner).await.body.contains("My hero"));

    // settings re-draw every layout
    let r = post(
        &f.state,
        "/builder/settings/",
        &owner,
        &[
            ("builder_enabled", "1"),
            ("builder_post_types", "all"),
            ("builder_who", "everyone"),
            ("builder_container_width", "1240"),
            ("builder_section_space", "96"),
            ("builder_radius", "12"),
            ("builder_heading_font", "serif"),
            ("builder_animations", "1"),
            ("palette_accent", "1"),
            ("palette_1", "#123456"),
            ("palette_2", "#000000"),
            ("palette_3", "#444444"),
            ("palette_4", "#eeeeee"),
            ("palette_5", "#ffffff"),
        ],
    )
    .await;
    assert!(r.flash().contains("saved"), "{}", r.flash());
    let s = site(&f.state, "GET", "/designed/", None).await;
    assert!(s.body.contains("--vb-w:1240px"), "re-rendered with the new width");
    assert!(s.body.contains("--vb-c2:#123456"));
    assert!(s.body.contains("Second version"));

    // switched off: the page's own content is back
    let r = post(&f.state, &format!("/builder/{id}/active/"), &owner, &[("active", "0")]).await;
    assert!(r.flash().contains("off"), "{}", r.flash());
    let s = site(&f.state, "GET", "/designed/", None).await;
    assert!(s.body.contains("Original words"));
    assert!(!s.body.contains("vb-page"));

    // builder off site-wide: layouts kept but never drawn, editor refuses
    let r = post(&f.state, &format!("/builder/{id}/active/"), &owner, &[("active", "1")]).await;
    assert!(r.flash().contains("on"));
    let r = post(&f.state, "/builder/settings/", &owner, &[("builder_post_types", "all")]).await;
    assert!(r.flash().contains("saved"));
    let s = site(&f.state, "GET", "/designed/", None).await;
    assert!(s.body.contains("Original words"), "a switched-off builder draws nothing");
    let ed = get(&f.state, &format!("/posts/{id}/builder/"), &owner).await;
    assert_eq!(ed.status, StatusCode::SEE_OTHER);
    let r =
        post(&f.state, "/builder/settings/", &owner, &[("builder_enabled", "1"), ("builder_post_types", "all")]).await;
    assert!(r.flash().contains("saved"));

    // removing the layout
    let r = post(&f.state, &format!("/builder/{id}/delete/"), &owner, &[]).await;
    assert!(r.flash().contains("removed"), "{}", r.flash());
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM builder_layouts").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn a_new_page_opens_in_the_builder() {
    let f = fixture().await;
    let owner = f.session().await;
    let r = post(&f.state, "/builder/new/", &owner, &[("title", "Launch")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert!(r.location.contains("/builder/"), "{}", r.location);
    let (kind, status): (String, String) =
        sqlx::query_as("SELECT type, status FROM posts WHERE title = 'Launch'").fetch_one(&f.state.db).await.unwrap();
    assert_eq!((kind.as_str(), status.as_str()), ("page", "draft"));
    let r = post(&f.state, "/builder/new/", &owner, &[("title", "  ")]).await;
    assert!(r.flash().contains("title"));
}

#[tokio::test]
async fn the_canvas_is_drawn_by_the_server_and_expanded() {
    let f = fixture().await;
    let owner = f.session().await;
    f.post("designed", "Designed", "Body words", "page", "public", &[]).await;
    f.post("a-story", "A story to list", "Story words", "post", "public", &[]).await;
    let id = post_id(&f, "designed").await;
    let layout = serde_json::json!({"sections": [{"cols": [{"items": [
        {"id": "w1", "t": "heading", "s": {"text": "On [[post.title]]", "if_who": "paid"}},
        {"id": "w2", "t": "posts", "s": {"count": 3}},
        {"id": "w3", "t": "inner", "cols": [{"items": []}, {"items": []}]}
    ]}]}]});
    let r = json(
        &f.state,
        &format!("/posts/{id}/builder/render/"),
        Some(&owner),
        Some(ORIGIN),
        &serde_json::json!({"layout": layout}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let v: serde_json::Value = serde_json::from_str(&r.body).unwrap();
    let html = v["html"].as_str().unwrap();
    assert!(html.contains("On Designed"), "dynamic tag filled for the editor");
    assert!(html.contains("A story to list"), "posts widget drawn");
    assert!(html.contains("vbx-ph"), "empty inner columns get drop targets");
    assert!(html.contains("draggable"));
    // a stranger cannot draw
    let r = json(
        &f.state,
        &format!("/posts/{id}/builder/render/"),
        None,
        Some(ORIGIN),
        &serde_json::json!({"layout": layout}),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    // on the site, the paid-only heading is gone for a visitor
    let r = json(
        &f.state,
        &format!("/posts/{id}/builder/save/"),
        Some(&owner),
        Some(ORIGIN),
        &serde_json::json!({"layout": layout, "active": true}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let s = site(&f.state, "GET", "/designed/", None).await;
    assert!(!s.body.contains("On Designed"), "display condition hides it from visitors");
    assert!(!s.body.contains("vb-if:"), "markers never reach the visitor");
    assert!(s.body.contains("A story to list"));
}

#[tokio::test]
async fn theme_builder_parts_reach_every_page() {
    let f = fixture().await;
    let owner = f.session().await;
    f.post("designed", "Designed", "Body words", "page", "public", &[]).await;
    f.post("news-item", "News item", "News body", "post", "public", &["news"]).await;
    // a header
    let r = post(&f.state, "/builder/templates/new/", &owner, &[("kind", "header"), ("name", "Main header")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    let hid: String = sqlx::query_scalar("SELECT id FROM builder_templates WHERE name = 'Main header'")
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    let header = serde_json::json!({"sections": [{"cols": [{"items": [{"id": "h1", "t": "heading", "s": {"text": "BUILT HEADER"}}]}]}]});
    let r = json(&f.state, &format!("/builder/templates/{hid}/save/"), Some(&owner), Some(ORIGIN), &serde_json::json!({"layout": header, "active": true, "name": "Main header", "options": {"include": "all", "exclude": "/news-item/"}})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let s = site(&f.state, "GET", "/designed/", None).await;
    assert!(s.body.contains("BUILT HEADER"));
    assert!(s.body.contains("vb-part-header"));
    assert!(s.body.contains(":not(.vb-part-header *)"), "the theme's header is hidden");
    let s = site(&f.state, "GET", "/news-item/", None).await;
    assert!(!s.body.contains("BUILT HEADER"), "excluded address");
    // a popup
    let r = post(&f.state, "/builder/templates/new/", &owner, &[("kind", "popup"), ("name", "Exit popup")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    let pid: String = sqlx::query_scalar("SELECT id FROM builder_templates WHERE name = 'Exit popup'")
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    let r = post(&f.state, &format!("/builder/templates/{pid}/active/"), &owner, &[("active", "1")]).await;
    assert!(r.flash().contains("on"));
    let s = site(&f.state, "GET", "/designed/", None).await;
    assert!(s.body.contains(&format!(r#"id="popup-{pid}""#)));
    // a single-post template wraps posts tagged news
    let r = post(&f.state, "/builder/templates/new/", &owner, &[("kind", "single"), ("name", "News layout")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    let sid: String = sqlx::query_scalar("SELECT id FROM builder_templates WHERE name = 'News layout'")
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    let single = serde_json::json!({"sections": [{"cols": [{"items": [{"id": "t1", "t": "heading", "s": {"text": "Story: [[post.title]]"}}, {"id": "t2", "t": "post-content", "s": {}}]}]}]});
    let r = json(
        &f.state,
        &format!("/builder/templates/{sid}/save/"),
        Some(&owner),
        Some(ORIGIN),
        &serde_json::json!({"layout": single, "active": true, "options": {"post_types": "post", "tags": "news"}}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let s = site(&f.state, "GET", "/news-item/", None).await;
    assert!(s.body.contains("Story: News item"), "{}", &s.body[..s.body.len().min(400)]);
    assert!(s.body.contains("<p>News body</p>"), "the post's own content inside the template");
    // the tool lists them
    let page = get(&f.state, "/builder/theme/", &owner).await;
    assert!(page.body.contains("Main header") && page.body.contains("Exit popup") && page.body.contains("News layout"));
}

#[tokio::test]
async fn global_widgets_update_everywhere_and_maintenance_closes_the_site() {
    let f = fixture().await;
    let owner = f.session().await;
    f.post("designed", "Designed", "Body words", "page", "public", &[]).await;
    let id = post_id(&f, "designed").await;
    let r = post(&f.state, "/builder/templates/new/", &owner, &[("kind", "widget"), ("name", "Shared button")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    let gid: String = sqlx::query_scalar("SELECT id FROM builder_templates WHERE name = 'Shared button'")
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    let layout =
        serde_json::json!({"sections": [{"cols": [{"items": [{"id": "g", "t": "global", "s": {"ref": gid}}]}]}]});
    let r = json(
        &f.state,
        &format!("/posts/{id}/builder/save/"),
        Some(&owner),
        Some(ORIGIN),
        &serde_json::json!({"layout": layout, "active": true}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(site(&f.state, "GET", "/designed/", None).await.body.contains("Get started"));
    let changed = serde_json::json!({"sections": [{"cols": [{"items": [{"id": "b", "t": "button", "s": {"text": "Changed everywhere"}}]}]}]});
    let r = json(
        &f.state,
        &format!("/builder/templates/{gid}/save/"),
        Some(&owner),
        Some(ORIGIN),
        &serde_json::json!({"layout": changed}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(site(&f.state, "GET", "/designed/", None).await.body.contains("Changed everywhere"));
    // Tools → Maintenance & Coming soon closes the site behind a builder
    // design.
    let r = post(&f.state, "/maintenance/premade/greenhouse/use/", &owner, &[]).await;
    assert!(r.flash().contains("is ready and chosen"), "{}", r.flash());
    let mid: String = sqlx::query_scalar("SELECT id FROM builder_templates WHERE kind = 'maintenance'")
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    // the Page Builder's own list leaves it out; the tool lists it
    assert!(!get(&f.state, "/builder/templates/", &owner).await.body.contains("Greenhouse"));
    let page = get(&f.state, "/maintenance/", &owner).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains("Your designs") && page.body.contains(&format!("/vuuut/builder/templates/{mid}/edit/")));
    // its editor draws into the tool's full-screen canvas
    let ed = get(&f.state, &format!("/builder/templates/{mid}/edit/"), &owner).await;
    assert!(ed.body.contains(&format!("/vuuut/maintenance/canvas/{mid}/")), "canvas url");
    assert!(get(&f.state, &format!("/maintenance/canvas/{mid}/"), &owner).await.body.contains("data-vb-canvas"));
    assert!(get(&f.state, &format!("/maintenance/designs/{mid}/preview/"), &owner)
        .await
        .body
        .contains("tending the garden"));
    assert!(get(&f.state, "/maintenance/premade/aurora/preview/", &owner).await.status.is_success());

    let r = post(&f.state, "/maintenance/mode/", &owner, &[("mode", "maintenance")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    let s = site(&f.state, "GET", "/designed/", None).await;
    assert_eq!(s.status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(s.body.contains("tending the garden"), "{}", &s.body[..s.body.len().min(400)]);
    assert!(s.body.contains("/maintenance/pass/"), "asks the admin whether this is staff");
    assert_eq!(s.headers.get("retry-after").and_then(|v| v.to_str().ok()), Some("3600"));
    assert_eq!(s.headers.get("x-robots-tag").and_then(|v| v.to_str().ok()), Some("noindex"));
    // staff get the pass from the admin; strangers do not
    let pass = send(&f.state, "GET", "/maintenance/pass/", None, None, None).await;
    assert_eq!(pass.status, StatusCode::UNAUTHORIZED);
    let key: String = f.state.settings.get_str("maintenance_key").unwrap_or_default();
    assert_eq!(key.len(), 32, "turning a mode on made the preview key");
    // the preview link sets the pass and drops itself from the address
    let s = site(&f.state, "GET", &format!("/designed/?a=1&site-preview={key}"), None).await;
    assert_eq!(s.status, StatusCode::SEE_OTHER);
    assert_eq!(s.headers.get("location").and_then(|v| v.to_str().ok()), Some("/designed/?a=1"));
    assert!(s
        .headers
        .get("set-cookie")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .starts_with(&format!("vuuut-maintenance-pass={key};")));
    let s = site(&f.state, "GET", "/designed/?site-preview=wrong", None).await;
    assert_eq!(s.status, StatusCode::SERVICE_UNAVAILABLE, "a wrong key is just a visitor");
    // an address kept open, and a countdown that follows the end time
    let r = post(
        &f.state,
        "/maintenance/",
        &owner,
        &[
            ("ends_at_local", "2030-01-02T10:00"),
            ("tz_offset", "-360"),
            ("allow_paths", "/designed/"),
            ("allow_ips", ""),
            ("frame", "full"),
            ("title", ""),
            ("retry_hours", "2"),
        ],
    )
    .await;
    assert!(r.flash().contains("saved"), "{}", r.flash());
    assert_eq!(
        f.state.settings.get_str("maintenance_ends_at").as_deref(),
        Some("2030-01-02T04:00"),
        "Dhaka time to UTC"
    );
    assert_eq!(site(&f.state, "GET", "/designed/", None).await.status, StatusCode::OK);
    let data: String =
        sqlx::query_scalar::<_, vuuut_db::types::Text>("SELECT data FROM builder_templates WHERE id = ?")
            .bind(&mid)
            .fetch_one(&f.state.db)
            .await
            .unwrap()
            .0;
    assert!(data.contains("2030-01-02T04:00"), "the design's countdown follows");
    let r = post(&f.state, "/maintenance/", &owner, &[("allow_paths", "not a path")]).await;
    assert!(r.flash().contains("not an address"), "{}", r.flash());
    // coming soon answers 200
    post(&f.state, "/maintenance/mode/", &owner, &[("mode", "coming_soon")]).await;
    let s = site(&f.state, "GET", "/", None).await;
    assert_eq!(s.status, StatusCode::OK);
    assert_eq!(s.headers.get("x-vuuut-maintenance").and_then(|v| v.to_str().ok()), Some("coming-soon"));
    // deleting the design in use falls back to the default one, still closed
    let r = post(&f.state, &format!("/maintenance/designs/{mid}/delete/"), &owner, &[]).await;
    assert!(r.flash().contains("Deleted"), "{}", r.flash());
    assert_eq!(f.state.settings.get_str("maintenance_design").as_deref(), Some(""));
    assert_eq!(
        site(&f.state, "GET", "/", None).await.headers.get("x-vuuut-maintenance").and_then(|v| v.to_str().ok()),
        Some("coming-soon")
    );
    post(&f.state, "/maintenance/mode/", &owner, &[("mode", "off")]).await;
    assert_eq!(site(&f.state, "GET", "/", None).await.status, StatusCode::OK);
    assert!(site(&f.state, "GET", "/", None).await.headers.get("x-vuuut-maintenance").is_none());
}

/// Not a test: serves the real admin and site on 127.0.0.1:1980 with sample
/// builder content and an owner session, for headless screenshots.
/// `cargo test -p vuuut-admin-ui --test builder serve_for_screenshots -- --ignored`
/// writes the session cookie to /tmp/vb-serve.json and serves for 150s.
#[tokio::test]
#[ignore]
async fn serve_for_screenshots() {
    let f = fixture().await;
    let owner = f.session().await;
    for (slug, title) in
        [("landing", "Landing"), ("one", "First story"), ("two", "Second story"), ("three", "Third story")]
    {
        f.post(
            slug,
            title,
            "Some words worth reading.",
            if slug == "landing" { "page" } else { "post" },
            "public",
            &["news"],
        )
        .await;
    }
    let id = post_id(&f, "landing").await;
    sqlx::query("UPDATE posts SET show_title_and_feature_image = 0 WHERE id = ?")
        .bind(&id)
        .execute(&f.state.db)
        .await
        .unwrap();
    let uuid: String =
        sqlx::query_scalar("SELECT uuid FROM posts WHERE id = ?").bind(&id).fetch_one(&f.state.db).await.unwrap();
    f.post("a-draft", "A draft", "Draft words.", "post", "public", &[]).await;
    let draft = post_id(&f, "a-draft").await;
    sqlx::query("UPDATE posts SET status = 'draft', lexical = ? WHERE id = ?")
        .bind(r#"{"root":{"children":[{"children":[{"detail":0,"format":0,"mode":"normal","style":"","text":"Draft words.","type":"extended-text","version":1}],"direction":"ltr","format":"","indent":0,"type":"paragraph","version":1}],"direction":"ltr","format":"","indent":0,"type":"root","version":1}}"#)
        .bind(&draft).execute(&f.state.db).await.unwrap();
    sqlx::query("UPDATE posts SET lexical = ? WHERE id = ?")
        .bind(r#"{"root":{"children":[{"children":[{"detail":0,"format":0,"mode":"normal","style":"","text":"Some words worth reading.","type":"extended-text","version":1}],"direction":"ltr","format":"","indent":0,"type":"paragraph","version":1}],"direction":"ltr","format":"","indent":0,"type":"root","version":1}}"#)
        .bind(&id).execute(&f.state.db).await.unwrap();
    // the user's real post, when it has been exported for a reproduction
    let one = post_id(&f, "one").await;
    if let (Ok(lex), Ok(html)) =
        (std::fs::read_to_string("/tmp/vb-post-lexical.json"), std::fs::read_to_string("/tmp/vb-post-html.html"))
    {
        sqlx::query("UPDATE posts SET lexical = ?, html = ? WHERE id = ?")
            .bind(lex.trim())
            .bind(html.trim())
            .bind(&one)
            .execute(&f.state.db)
            .await
            .unwrap();
    }
    let mut state = f.state.clone();
    let config = serde_json::from_value(serde_json::json!({"url": "http://127.0.0.1:1980", "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}})).unwrap();
    state.config = Arc::new(config);
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!("http://127.0.0.1:1980")),
        ("title".into(), serde_json::json!("Builder demo")),
        ("timezone".into(), serde_json::json!("Etc/UTC")),
        (
            "navigation".into(),
            serde_json::json!([{"label": "Home", "url": "/"}, {"label": "Stories", "url": "/one/"}, {"label": "About", "url": "/landing/"}]),
        ),
    ]));
    state.settings = settings;
    let admin = vuuut_admin_ui::admin_ui_router(state.clone()).with_state(state.clone());
    let app = vuuut_front::site_router(state.clone()).nest("/vuuut", admin);
    std::fs::write(
        "/tmp/vb-serve.json",
        serde_json::json!({"cookie": owner, "post": id, "uuid": uuid, "draft": draft, "real": one}).to_string(),
    )
    .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:1980").await.unwrap();
    let server = axum::serve(listener, app);
    let _ = tokio::time::timeout(std::time::Duration::from_secs(150), server).await;
}

#[tokio::test]
async fn vbuilder_upload_edit_and_download_use_the_builder_routes() {
    use serde_json::{json, Value};

    let fixture = fixture().await;
    let state = &fixture.state;
    let cookie = fixture.session().await;
    let app = vuuut_admin_ui::admin_ui_router(state.clone()).with_state(state.clone());
    let overview = get(state, "/builder/", &cookie).await;
    assert!(overview.body.contains(r#"action="/vuuut/builder/import/""#));
    assert!(overview.body.contains(r#"id="vb-import-file""#));

    let document = json!({
        "title": "VBuilder fixture", "type": "page", "version": "0.4",
        "page_settings": {"background_background": "classic", "background_color": "#fff"},
        "content": [{"id": "123abcd", "elType": "container", "isInner": false,
            "settings": {"content_width": "full", "flex_direction": "column"},
            "elements": [
                {"id": "123abce", "elType": "widget", "widgetType": "heading", "settings":
                    {"title": "Original title", "header_size": "h1", "align_mobile": "center", "typography_font_size": {"unit":"rem","size":2.5}}, "elements": []},
                {"id": "123abcf", "elType": "widget", "widgetType": "html", "settings":
                    {"html": "<script>opaqueVBuilderSource()</script>"}, "elements": []},
                {"id": "123abca", "elType": "widget", "widgetType": "image", "settings":
                    {"image":{"url":"","id":""},"caption":"Brick house"}, "elements": []},
                {"id": "123abcb", "elType": "widget", "widgetType": "image-box", "settings":
                    {"image":{"url":"","id":""},"title_text":"Listing"}, "elements": []}
            ]
        }]
    });
    let companion = r#"<script>var dummy = '<img src="https://example.test/wrong.jpg">';</script>
        <img src="https://example.test/house.jpg" alt="Brick house">
        <img src="https://example.test/listing.jpg" alt="Listing photograph">"#;
    // A pretty-printed export can exceed the old 3 MB file/request limit
    // even when its editable layout is small.
    let padding = " ".repeat(5_100_000);
    let multipart = format!("--layout-boundary\r\nContent-Disposition: form-data; name=\"layout\"; filename=\"design.json\"\r\nContent-Type: application/json\r\n\r\n{padding}{document}\r\n--layout-boundary\r\nContent-Disposition: form-data; name=\"companion\"; filename=\"design.html\"\r\nContent-Type: text/html\r\n\r\n{companion}\r\n--layout-boundary--\r\n");
    let request = Request::post("/builder/import/")
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("cookie", &cookie)
        .header("content-type", "multipart/form-data; boundary=layout-boundary")
        .body(Body::from(multipart.clone()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    let destination = response.headers()["location"].to_str().unwrap();
    let editor = destination.split('?').next().unwrap().strip_prefix("/vuuut").unwrap();
    let post_id = editor.split('/').nth(2).unwrap();
    assert!(destination.contains("import_notice"));
    let post = vuuut_db::repos::posts::find_by_id(&state.db, post_id).await.unwrap().unwrap();
    assert_eq!(post.status, "draft");
    assert_eq!(post.title.as_deref(), Some("VBuilder fixture"));
    let saved = vuuut_db::repos::builder::get(&state.db, post_id).await.unwrap().unwrap();
    assert!(saved.html.contains("Original title"));
    assert!(!saved.html.contains("opaqueVBuilderSource"));
    assert!(saved.html.contains(r#"src="https://example.test/house.jpg" alt="Brick house""#));
    assert!(saved.html.contains(r#"src="https://example.test/listing.jpg" alt="Listing photograph""#));
    assert!(!saved.html.contains("wrong.jpg"));
    let upload = Request::post(format!("{editor}import/"))
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("cookie", &cookie)
        .header("content-type", "multipart/form-data; boundary=layout-boundary")
        .body(Body::from(multipart))
        .unwrap();
    let upload = app.clone().oneshot(upload).await.unwrap();
    assert_eq!(upload.status(), StatusCode::OK);
    let upload: Value = serde_json::from_slice(&to_bytes(upload.into_body(), 3_000_000).await.unwrap()).unwrap();
    assert_eq!(upload["layout"]["sections"][0]["cols"][0]["items"][2]["s"]["src"], "https://example.test/house.jpg");
    vuuut_db::repos::builder::set_html(&state.db, post_id, "<div>Old cached layout</div>").await.unwrap();
    vuuut_admin_ui::builder::refresh_vbuilder_layouts(state).await;
    let refreshed = vuuut_db::repos::builder::get(&state.db, post_id).await.unwrap().unwrap();
    assert_eq!(refreshed.data, saved.data, "Refresh changes only the cached HTML");
    assert!(refreshed.html.contains("font-size:40px"));
    assert!(!refreshed.html.contains("Old cached layout"));
    let mut layout: Value = serde_json::from_str(&saved.data).unwrap();
    layout["sections"][0]["cols"][0]["items"][0]["s"]["text"] = json!("Edited in Vuuut");

    let request = Request::post(format!("{editor}save/"))
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("cookie", &cookie)
        .header("content-type", "application/json")
        .body(Body::from(json!({"layout": layout}).to_string()))
        .unwrap();
    assert_eq!(app.clone().oneshot(request).await.unwrap().status(), StatusCode::OK);

    let request = Request::get(format!("/builder/{post_id}/export/"))
        .header("host", HOST)
        .header("cookie", &cookie)
        .body(Body::empty())
        .unwrap();
    let downloaded = app.clone().oneshot(request).await.unwrap();
    assert_eq!(downloaded.status(), StatusCode::OK);
    assert!(downloaded.headers()["content-disposition"].to_str().unwrap().starts_with("attachment"));
    let output: Value = serde_json::from_slice(&to_bytes(downloaded.into_body(), 3_000_000).await.unwrap()).unwrap();
    assert_eq!(output["type"], "page");
    assert_eq!(output["version"], "0.4");
    assert_eq!(output["page_settings"], document["page_settings"]);
    assert_eq!(output["content"][0]["elements"][0]["settings"]["title"], "Edited in Vuuut");
    assert_eq!(output["content"][0]["elements"][0]["settings"]["align_mobile"], "center");
    assert_eq!(output["content"][0]["elements"][1], document["content"][0]["elements"][1]);

    let request = Request::post(format!("{editor}interchange/"))
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("cookie", &cookie)
        .header("content-type", "application/json")
        .body(Body::from(json!({"import": output}).to_string()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let result: Value = serde_json::from_slice(&to_bytes(response.into_body(), 3_000_000).await.unwrap()).unwrap();
    assert_eq!(result["layout"]["sections"][0]["cols"][0]["items"][0]["s"]["text"], "Edited in Vuuut");
}

#[tokio::test]
async fn homepage_override_renders_selected_catalogue_items_and_falls_back() {
    use serde_json::{json, Value};
    use vuuut_db::repos::{directory, ecom, posts};

    let f = fixture().await;
    let state = &f.state;
    let owner = f.session().await;
    f.post("landing", "Landing page", "Original landing copy", "page", "public", &[]).await;
    f.post("members-landing", "Private landing", "Members-only copy", "page", "members", &[]).await;
    f.post("not-a-page", "Regular post", "Regular post copy", "post", "public", &[]).await;
    let page_id = post_id(&f, "landing").await;
    let regular_post = post_id(&f, "not-a-page").await;
    let private_id = post_id(&f, "members-landing").await;
    state
        .settings
        .set_many(
            &state.db,
            &[
                ("ecom_enabled", json!(true)),
                ("ecom_base_path", json!("store")),
                ("ecom_product_path", json!("goods")),
                ("directory_enabled", json!(true)),
                ("directory_base_path", json!("listings")),
            ],
        )
        .await
        .unwrap();

    let product = |title: &str, handle: &str, status: &str| ecom::ProductInput {
        title: title.into(),
        handle: handle.into(),
        status: status.into(),
        ..Default::default()
    };
    let variant = ecom::VariantInput { price_cents: 2500, ..Default::default() };
    let first = ecom::save_product(
        &state.db,
        None,
        &product("Catalogue Alpha", "catalogue-alpha", "active"),
        std::slice::from_ref(&variant),
        &[],
    )
    .await
    .unwrap();
    let second = ecom::save_product(
        &state.db,
        None,
        &product("Catalogue Beta", "catalogue-beta", "active"),
        std::slice::from_ref(&variant),
        &[],
    )
    .await
    .unwrap();
    let draft = ecom::save_product(
        &state.db,
        None,
        &product("Invisible product", "invisible-product", "draft"),
        &[variant],
        &[],
    )
    .await
    .unwrap();
    let listing = |title: &str, slug: &str| vuuut_core::directory::ListingInput {
        title: title.into(),
        slug: slug.into(),
        kind: "listing".into(),
        ..Default::default()
    };
    let one = directory::insert(&state.db, &listing("Directory One", "directory-one"), "published", None, None)
        .await
        .unwrap();
    let two = directory::insert(&state.db, &listing("Directory Two", "directory-two"), "published", None, None)
        .await
        .unwrap();
    let expired = directory::insert(
        &state.db,
        &listing("Expired listing", "expired-listing"),
        "published",
        Some("2020-01-01 00:00:00"),
        None,
    )
    .await
    .unwrap();

    let settings = get(state, "/builder/settings/", &owner).await;
    assert!(settings.body.contains("Landing page (/landing/)"));
    assert!(settings.body.contains("Private landing (/members-landing/)"));
    assert!(!settings.body.contains("Regular post (/not-a-page/)"));
    let rejected =
        post(state, "/builder/settings/", &owner, &[("builder_enabled", "1"), ("builder_homepage", &regular_post)])
            .await;
    assert!(rejected.flash().contains("existing page"));

    let editor = format!("/posts/{page_id}/builder/");
    let product_picker = get(state, &format!("{editor}catalogue/?kind=products&search=Beta"), &owner).await;
    let data: Value = serde_json::from_str(&product_picker.body).unwrap();
    assert_eq!(data["items"], json!([[second, "Catalogue Beta"]]));
    let listing_picker =
        get(state, &format!("{editor}catalogue/?kind=directory&selected={one},{two},{expired}"), &owner).await;
    let data: Value = serde_json::from_str(&listing_picker.body).unwrap();
    assert_eq!(data["items"].as_array().unwrap().len(), 2);
    assert!(!listing_picker.body.contains("Expired listing"));

    let design = json!({"sections": [{"id":"s1", "s":{}, "cols":[
        {"id":"c1", "s":{}, "items":[
            {"id":"hd", "t":"heading", "s":{"text":"Designed homepage"}},
            {"id":"pr", "t":"products", "s":{"ids":[second, first, first, draft]}},
            {"id":"dl", "t":"directory-listings", "s":{"ids":[one, two, expired]}}
        ]}
    ]}]});
    let saved = json(state, &format!("{editor}save/"), Some(&owner), Some(ORIGIN), &json!({"layout": design})).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    let saved_layout: Value = serde_json::from_str(&saved.body).unwrap();
    assert_eq!(saved_layout["layout"]["sections"][0]["cols"][0]["items"][1]["s"]["ids"].as_array().unwrap().len(), 3);
    let canvas = json(state, &format!("{editor}render/"), Some(&owner), Some(ORIGIN), &json!({"layout": design})).await;
    assert!(canvas.body.contains("/goods/catalogue-alpha/") && canvas.body.contains("/listings/directory-two/"));
    let before = site(state, "GET", "/", None).await;
    assert!(!before.body.contains("Designed homepage"));
    let change =
        post(state, "/builder/settings/", &owner, &[("builder_enabled", "1"), ("builder_homepage", &page_id)]).await;
    assert!(change.flash().contains("saved"), "{}", change.location);

    let home = site(state, "GET", "/", None).await;
    assert_eq!(home.status, StatusCode::OK);
    assert!(home.body.contains("Designed homepage"));
    assert!(home.body.contains("/goods/catalogue-alpha/") && home.body.contains("/listings/directory-two/"));
    assert!(home.body.find("Catalogue Beta").unwrap() < home.body.find("Catalogue Alpha").unwrap());
    assert!(!home.body.contains("Invisible product") && !home.body.contains("Expired listing"));
    assert!(site(state, "GET", "/landing/", None).await.body.contains("Designed homepage"));

    // Changes in the source records are reflected without saving the design.
    ecom::set_product_status(&state.db, &first, "archived").await.unwrap();
    assert!(!site(state, "GET", "/", None).await.body.contains("Catalogue Alpha"));
    posts::update(&state.db, &page_id, &posts::PostChanges { status: Some("draft".into()), ..Default::default() })
        .await
        .unwrap();
    assert!(!site(state, "GET", "/", None).await.body.contains("Designed homepage"));
    let gated =
        post(state, "/builder/settings/", &owner, &[("builder_enabled", "1"), ("builder_homepage", &private_id)]).await;
    assert!(gated.flash().contains("saved"));
    let home = site(state, "GET", "/", None).await;
    assert!(home.body.contains("Private landing"));
    assert!(!home.body.contains("Members-only copy"), "The homepage must respect the selected page’s access rules.");
    let reset = post(state, "/builder/settings/", &owner, &[("builder_enabled", "1"), ("builder_homepage", "")]).await;
    assert!(reset.flash().contains("saved"));
    assert_eq!(state.settings.get_str("builder_homepage").as_deref(), Some(""));
}

/// Settings → General → Typography: any Google font or a system stack, for
/// headings and for text, and the public page carries it to the theme.
#[tokio::test]
async fn a_font_chosen_in_general_reaches_the_public_page() {
    let f = fixture().await;
    let state = &f.state;
    let owner = f.session().await;
    let page = get(state, "/general/", &owner).await.body;
    for name in ["heading_font", "body_font"] {
        assert!(page.contains(&format!(r#"<select name="{name}" data-font-pick="#)), "{name}");
    }
    let home = site(state, "GET", "/", None).await.body;
    assert!(!home.contains("<style>:root {--gh-font") && !home.contains("fonts.googleapis.com/css2"));

    let serif = "Georgia, 'Times New Roman', Times, serif";
    let fonts = [("title", "Fonts"), ("heading_font", "'Hind Siliguri', sans-serif"), ("body_font", serif)];
    assert!(post(state, "/general/", &owner, &fonts).await.flash().contains("saved"));
    let home = site(state, "GET", "/", None).await.body;
    assert!(home.contains("fonts.googleapis.com/css2?family=Hind+Siliguri:wght@300;400;500;600;700&amp;display=swap"));
    assert!(home.contains(&format!("--gh-font-heading: 'Hind Siliguri', sans-serif;--gh-font-body: {serif};")));
    let page = get(state, "/general/", &owner).await.body;
    assert!(page.contains(r#"data-google selected>Hind Siliguri</option>"#), "the choice is shown by its name");

    // Something that is no font changes nothing; the theme's own fonts come back.
    let bad = [("title", "Fonts"), ("heading_font", "x;}</style><script>"), ("body_font", "")];
    assert!(post(state, "/general/", &owner, &bad).await.flash().contains("saved"));
    let home = site(state, "GET", "/", None).await.body;
    assert!(home.contains("<style>:root {--gh-font-heading: 'Hind Siliguri', sans-serif;}"));
}

/// The homepage is chosen in Settings → General and on a page's own row, for
/// any page, whether or not it was made in the builder.
#[tokio::test]
async fn any_page_can_be_made_the_homepage_and_the_theme_s_own_brought_back() {
    let f = fixture().await;
    let state = &f.state;
    let owner = f.session().await;
    f.post("welcome", "Welcome aboard", "Words written in the basic editor", "page", "public", &[]).await;
    f.post("a-post", "Just a post", "Post words", "post", "public", &[]).await;
    let page = post_id(&f, "welcome").await;
    let entry = post_id(&f, "a-post").await;
    let shown = async || site(state, "GET", "/", None).await.body.contains("Words written in the basic editor");
    assert!(!shown().await);

    // From the list.
    let button = format!(r#"action="/vuuut/pages/{page}/homepage/"><input type="hidden" name="use" value="1">"#);
    let list = get(state, "/pages/", &owner).await.body;
    assert!(list.contains(&button) && list.contains("/vuuut/general/#homepage"), "{list}");
    assert!(!get(state, "/posts/", &owner).await.body.contains("/homepage/"), "a post cannot be one");
    let set = post(state, &format!("/pages/{page}/homepage/"), &owner, &[("use", "1")]).await;
    assert!(set.flash().contains("is the homepage now"), "{}", set.flash());
    assert!(shown().await);
    let list = get(state, "/pages/", &owner).await.body;
    assert!(list.contains("Homepage</span>") && !list.contains(&button) && list.contains("Stop using it"));
    let general = get(state, "/general/", &owner).await.body;
    assert!(general.contains(&format!(r#"<option value="{page}" selected>Welcome aboard (/welcome/)"#)), "{general}");
    let unset = post(state, &format!("/pages/{page}/homepage/"), &owner, &[("use", "")]).await;
    assert!(unset.flash().contains("own homepage is back"));
    assert!(!shown().await);

    // From General, which leaves it alone when the form does not carry it.
    let general = async |home: Option<&str>| {
        let mut form = vec![("title", "The site")];
        form.extend(home.map(|id| ("builder_homepage", id)));
        post(state, "/general/", &owner, &form).await.flash()
    };
    assert!(general(Some(&page)).await.contains("saved"));
    assert!(shown().await);
    assert!(general(None).await.contains("saved"));
    assert!(shown().await);
    assert!(general(Some(&entry)).await.contains("existing page"));
    assert!(shown().await);
    assert!(general(Some("")).await.contains("saved"));
    assert!(!shown().await);

    // It is the site's front door: not for everybody who may edit a page.
    let author = f.author_session().await;
    post(state, &format!("/pages/{page}/homepage/"), &author, &[("use", "1")]).await;
    assert!(!shown().await);
    // And a draft has nothing to show there.
    sqlx::query("UPDATE posts SET status = 'draft' WHERE id = ?").bind(&page).execute(&state.db).await.unwrap();
    let draft = post(state, &format!("/pages/{page}/homepage/"), &owner, &[("use", "1")]).await;
    assert!(draft.flash().contains("Publish the page first"));
}

#[tokio::test]
async fn an_author_may_build_a_page_and_not_bring_script_to_it() {
    let f = fixture().await;
    let author = f.author_session().await;
    f.post("mine", "Mine", "Words", "post", "public", &[]).await;
    let id = post_id(&f, "mine").await;
    sqlx::query("DELETE FROM posts_authors WHERE post_id = ?").bind(&id).execute(&f.state.db).await.unwrap();
    sqlx::query("INSERT INTO posts_authors (id, post_id, author_id) SELECT ?, ?, s.user_id FROM sessions s WHERE s.session_id = ?")
        .bind(vuuut_core::ids::new_id())
        .bind(&id)
        .bind(author.rsplit('=').next().unwrap())
        .execute(&f.state.db)
        .await
        .unwrap();
    let save = format!("/posts/{id}/builder/save/");
    let r = json(&f.state, &save, Some(&author), Some(ORIGIN), &serde_json::json!({"layout": layout()})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);

    let widget = |code: &str| {
        serde_json::json!({"sections": [{"id": "s1", "s": {}, "cols": [{"id": "c1", "s": {}, "items": [
            {"id": "w1", "t": "html", "s": {"code": code}}]}]}]})
    };
    let ok = widget("<p title=\"a\">Hello</p>");
    let r = json(&f.state, &save, Some(&author), Some(ORIGIN), &serde_json::json!({"layout": ok})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let bad = widget("<img src=x onerror=x()>");
    let r = json(&f.state, &save, Some(&author), Some(ORIGIN), &serde_json::json!({"layout": bad})).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert!(r.body.contains("Only an Editor"), "{}", r.body);
    // Nor by way of a template for somebody else to use.
    let template = format!("/posts/{id}/builder/templates/");
    let body = serde_json::json!({"name": "Hero", "kind": "section", "data": bad});
    let r = json(&f.state, &template, Some(&author), Some(ORIGIN), &body).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN, "{}", r.body);

    let owner = f.session().await;
    let r = json(&f.state, &save, Some(&owner), Some(ORIGIN), &serde_json::json!({"layout": bad})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    // What an administrator put on the page, the author can keep.
    let r = json(&f.state, &save, Some(&author), Some(ORIGIN), &serde_json::json!({"layout": bad})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
}

/// Opening a post or page opens the editor whose version visitors see, from
/// any link; the other one has an address of its own.
#[tokio::test]
async fn an_entry_opens_in_the_editor_that_is_live() {
    let f = fixture().await;
    let owner = f.session().await;
    for (slug, kind, section) in [("designed-page", "page", "pages"), ("designed-post", "post", "posts")] {
        f.post(slug, "About", "Original words", kind, "public", &[]).await;
        let id = post_id(&f, slug).await;
        let entry = format!("/{section}/{id}/");
        let builder = format!("/vuuut/posts/{id}/builder/");
        let basic = format!("/vuuut/{section}/{id}/?editor=basic");

        // Nothing designed yet: the basic editor.
        assert_eq!(get(&f.state, &entry, &owner).await.status, StatusCode::OK);

        let save = format!("/posts/{id}/builder/save/");
        let r = json(&f.state, &save, Some(&owner), Some(ORIGIN), &serde_json::json!({"layout": layout()})).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
        let opened = get(&f.state, &entry, &owner).await;
        assert_eq!((opened.status, opened.location.as_str()), (StatusCode::SEE_OTHER, builder.as_str()));

        // The builder leads to the basic editor and to the list.
        let ed = get(&f.state, &format!("/posts/{id}/builder/"), &owner).await;
        assert_eq!(ed.status, StatusCode::OK);
        assert!(ed.body.contains(&format!(r#""editUrl":"{basic}""#)), "{}", &ed.body[..ed.body.len().min(4000)]);
        assert!(ed.body.contains(&format!(r#""listUrl":"/vuuut/{section}/""#)));
        let text = get(&f.state, &format!("{entry}?editor=basic"), &owner).await;
        assert_eq!(text.status, StatusCode::OK);
        assert!(text.body.contains("The layout is live."), "the basic editor says which version is live");
        let history = get(&f.state, &format!("/{section}/{id}/history/"), &owner).await;
        assert!(history.body.contains(&format!(r#"href="{basic}""#)), "{}", history.body);

        // The outcome of a form on the basic editor is shown there.
        let active = format!("/posts/{id}/builder/active/");
        let r = post(&f.state, &active, &owner, &[("active", "1")]).await;
        assert!(r.flash().contains("page builder layout"), "{}", r.location);
        let r = get(&f.state, r.location.strip_prefix("/vuuut").unwrap(), &owner).await;
        assert_eq!(r.status, StatusCode::SEE_OTHER);
        assert!(r.location.starts_with(&format!("{basic}&")), "{}", r.location);
        let r = get(&f.state, r.location.strip_prefix("/vuuut").unwrap(), &owner).await;
        assert_eq!(r.status, StatusCode::OK);
        assert!(r.body.contains("Visitors now see the page builder layout."));

        // Somebody who may not use the builder edits the text.
        f.state.settings.set(&f.state.db, "builder_who", &serde_json::json!("administrators")).await.unwrap();
        let author = f.author_session().await;
        sqlx::query("INSERT INTO posts_authors (id, post_id, author_id) SELECT ?, ?, s.user_id FROM sessions s WHERE s.session_id = ?")
            .bind(vuuut_core::ids::new_id())
            .bind(&id)
            .bind(author.rsplit('=').next().unwrap())
            .execute(&f.state.db)
            .await
            .unwrap();
        if kind == "post" {
            assert_eq!(get(&f.state, &entry, &author).await.status, StatusCode::OK);
        }
        f.state.settings.set(&f.state.db, "builder_who", &serde_json::json!("everyone")).await.unwrap();

        // With the builder off no layout is live, so nothing opens there.
        f.state.settings.set(&f.state.db, "builder_enabled", &serde_json::json!(false)).await.unwrap();
        assert_eq!(get(&f.state, &entry, &owner).await.status, StatusCode::OK);
        f.state.settings.set(&f.state.db, "builder_enabled", &serde_json::json!(true)).await.unwrap();

        // Back to the basic editor's text: it opens there again.
        let r = post(&f.state, &active, &owner, &[("active", "0")]).await;
        assert!(r.flash().contains("basic editor"), "{}", r.location);
        assert_eq!(get(&f.state, &entry, &owner).await.status, StatusCode::OK);
    }
}
