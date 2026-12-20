//! Tools → Tables end to end: a table made from a template, saved through the
//! editor form, shown on the site through its placeholder, downloaded as CSV,
//! and gone again once it is a draft.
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

#[tokio::test]
async fn a_table_is_built_saved_shown_downloaded_and_hidden() {
    let f = fixture().await;
    let owner = f.session().await;

    // only administrators
    let author = f.author_session().await;
    let refused = get(&f.state, "/tables/", &author).await;
    assert_ne!(refused.status, StatusCode::OK, "an author must not reach Tables");

    let empty = get(&f.state, "/tables/", &owner).await;
    assert_eq!(empty.status, StatusCode::OK);
    assert!(empty.body.contains("Build your first table"));
    let new = get(&f.state, "/tables/new/", &owner).await;
    assert!(new.body.contains("Plan comparison"), "the templates are offered");

    // a write from elsewhere is refused
    let foreign = send(
        &f.state,
        "POST",
        "/tables/new/",
        Some(&owner),
        Some("https://evil.test"),
        Some(&[("name", "X"), ("template", "pricing")]),
    )
    .await;
    assert_ne!(foreign.status, StatusCode::SEE_OTHER);

    let made = post(&f.state, "/tables/new/", &owner, &[("name", "Plans"), ("template", "pricing")]).await;
    assert_eq!(made.status, StatusCode::SEE_OTHER, "{}", made.body);
    let id = made.location.split('/').filter(|s| !s.is_empty()).nth(2).unwrap().split('?').next().unwrap().to_string();
    let edit = get(&f.state, &format!("/tables/{id}/"), &owner).await;
    assert_eq!(edit.status, StatusCode::OK);
    assert!(edit.body.contains("id=\"tbe-form\"") && edit.body.contains("tables-editor.js"));

    // save a document of our own through the editor's form
    let doc = serde_json::json!({
        "columns": [
            {"id": "c1", "name": "Plan", "kind": "text"},
            {"id": "c2", "name": "Price", "kind": "currency", "prefix": "$"},
            {"id": "c3", "name": "Support", "kind": "check"}
        ],
        "rows": [
            {"id": "r1", "cells": ["Starter <script>alert(1)</script>", "9", "no"]},
            {"id": "r2", "cells": ["Pro", "=HYPERLINK(\"x\")", "yes"], "kind": "highlight"},
            {"id": "r3", "cells": ["Secret plan", "1", "yes"], "kind": "hidden"}
        ],
        "features": {"search": true, "download": true, "caption": "Our plans"},
        "responsive": {"mode": "stack"}
    })
    .to_string();
    let saved = post(
        &f.state,
        &format!("/tables/{id}/"),
        &owner,
        &[("name", "Plans"), ("slug", "plans"), ("status", "active"), ("data", &doc)],
    )
    .await;
    assert_eq!(saved.status, StatusCode::SEE_OTHER);
    assert!(saved.flash().starts_with("Saved"), "{}", saved.flash());

    // the preview is drawn by the site's renderer
    let preview = post(&f.state, &format!("/tables/{id}/preview/"), &owner, &[("name", "Plans"), ("data", &doc)]).await;
    assert_eq!(preview.status, StatusCode::OK);
    assert!(
        preview.body.contains("vtb-r-stack") || preview.body.contains("vtb-r"),
        "{}",
        &preview.body[..preview.body.len().min(400)]
    );

    // a post holding the placeholder shows the table
    f.post(
        "pricing-page",
        "Pricing",
        r#"</p><div class="kg-card kg-table-card" data-table="plans"></div><p>"#,
        "page",
        "public",
        &[],
    )
    .await;
    let page = site(&f.state, "GET", "/pricing-page/", None).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains("class=\"vtb "), "the table is drawn");
    assert!(page.body.contains("Our plans") && page.body.contains("Pro"));
    assert!(page.body.contains("/tables/assets/"), "its stylesheet and script come along");
    assert!(page.body.contains("/tables/plans.csv"), "the download link is there");
    assert!(!page.body.contains("<script>alert(1)"), "cell markup is cleaned");
    assert!(!page.body.contains("Secret plan"), "hidden rows stay hidden");

    // the visitor download: hidden rows left out, formulas defused
    let csv = site(&f.state, "GET", "/tables/plans.csv", None).await;
    assert_eq!(csv.status, StatusCode::OK);
    assert!(csv.headers.get("content-type").unwrap().to_str().unwrap().starts_with("text/csv"));
    assert!(csv.body.contains("Plan,Price,Support"));
    assert!(!csv.body.contains("Secret plan"));
    assert!(csv.body.contains("'=HYPERLINK"), "{}", csv.body);

    // the admin export keeps the document
    let json_export = get(&f.state, &format!("/tables/{id}/export.json"), &owner).await;
    assert_eq!(json_export.status, StatusCode::OK);
    assert!(json_export.body.contains("\"columns\""));

    // a draft shows nowhere
    post(
        &f.state,
        &format!("/tables/{id}/"),
        &owner,
        &[("name", "Plans"), ("slug", "plans"), ("status", "draft"), ("data", &doc)],
    )
    .await;
    let page = site(&f.state, "GET", "/pricing-page/", None).await;
    assert!(!page.body.contains("class=\"vtb "), "a draft table is not drawn");
    assert_eq!(site(&f.state, "GET", "/tables/plans.csv", None).await.status, StatusCode::NOT_FOUND);

    // duplicate, then delete
    let dup = post(&f.state, &format!("/tables/{id}/duplicate/"), &owner, &[]).await;
    assert_eq!(dup.status, StatusCode::SEE_OTHER);
    let del = post(&f.state, &format!("/tables/{id}/delete/"), &owner, &[]).await;
    assert_eq!(del.status, StatusCode::SEE_OTHER);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM data_tables").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(n, 1, "the copy is left");
}
