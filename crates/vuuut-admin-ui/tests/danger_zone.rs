//! Settings → Danger zone: delete all files, all members, all staff but the
//! Owner, and "Delete all content" leaving no menus behind.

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

async fn count(f: &Fixture, sql: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(sql).fetch_one(&f.state.db).await.unwrap()
}

async fn exec(f: &Fixture, sql: &str) {
    sqlx::query(sql).execute(&f.state.db).await.unwrap();
}

#[tokio::test]
async fn the_danger_zone_offers_the_new_deletes() {
    let f = fixture().await;
    let page = get(&f.state, "/danger/", &f.session().await).await;
    assert_eq!(page.status, StatusCode::OK);
    for action in ["/vuuut/danger/files/", "/vuuut/danger/members/", "/vuuut/danger/staff/", "/vuuut/danger/content/"] {
        assert!(page.body.contains(action), "missing {action}");
    }
    assert!(page.body.contains("Delete all staff"));
}

#[tokio::test]
async fn deleting_all_files_empties_the_upload_folders_and_settings_links() {
    let f = fixture().await;
    let cookie = f.session().await;
    for (dir, file) in [
        ("images/2026/12", "a.jpg"),
        ("media", "b.mp4"),
        ("files/x", "c.pdf"),
        ("private/ecom/p", "d.zip"),
        ("data/image-originals", "e.jpg"),
    ] {
        std::fs::create_dir_all(f.content.join(dir)).unwrap();
        std::fs::write(f.content.join(dir).join(file), b"x").unwrap();
    }
    std::fs::create_dir_all(f.content.join("themes/keep")).unwrap();
    std::fs::write(f.content.join("themes/keep/index.hbs"), b"x").unwrap();
    f.state.settings.set(&f.state.db, "logo", &serde_json::json!("/content/images/2026/12/a.jpg")).await.unwrap();
    f.state
        .settings
        .set(&f.state.db, "codeinjection_head", &serde_json::json!("<img src=\"/content/images/a.jpg\">"))
        .await
        .unwrap();

    let r = post(&f.state, "/danger/files/", &cookie, &[]).await;
    assert_eq!(r.flash(), "5 files deleted.");
    assert!(f.content.join("images").is_dir(), "the folder itself stays");
    assert!(!f.content.join("images/2026").exists());
    assert!(!f.content.join("private/ecom").exists());
    assert!(!f.content.join("data/image-originals/e.jpg").exists());
    assert!(f.content.join("themes/keep/index.hbs").exists(), "themes are not uploads");
    assert_eq!(f.state.settings.get_str("logo").unwrap_or_default(), "");
    assert!(f.state.settings.get_str("codeinjection_head").unwrap_or_default().contains("<img"));
}

#[tokio::test]
async fn deleting_all_members_takes_their_own_rows_and_unlinks_the_rest() {
    let f = fixture().await;
    let cookie = f.session().await;
    exec(&f, "INSERT INTO members (id, uuid, transient_id, email, status, created_at) VALUES ('m1','u1','t1','a@x.test','free','2026-01-01 00:00:00'), ('m2','u2','t2','b@x.test','free','2026-01-01 00:00:00')").await;
    let post_id: String = sqlx::query_scalar("SELECT id FROM posts LIMIT 1").fetch_one(&f.state.db).await.unwrap();
    sqlx::query("INSERT INTO comments (id, post_id, member_id, status, html, created_at, updated_at) VALUES ('c1', ?, 'm1', 'published', '<p>hi</p>', '2026-01-01 00:00:00', '2026-01-01 00:00:00')")
        .bind(&post_id).execute(&f.state.db).await.unwrap();
    exec(&f, "INSERT INTO popup_leads (id, popup_id, email, member_id, created_at) VALUES ('l1','p','a@x.test','m1','2026-01-01 00:00:00')").await;

    let r = post(&f.state, "/danger/members/", &cookie, &[]).await;
    assert_eq!(r.flash(), "2 members deleted.");
    assert_eq!(count(&f, "SELECT COUNT(*) FROM members").await, 0);
    assert_eq!(count(&f, "SELECT COUNT(*) FROM comments").await, 0, "their comments go with them");
    assert_eq!(
        count(&f, "SELECT COUNT(*) FROM popup_leads WHERE member_id IS NULL OR member_id = ''").await,
        1,
        "a lead stays, unlinked"
    );
    assert_eq!(count(&f, "SELECT COUNT(*) FROM posts").await > 0, true, "content is untouched");
}

#[tokio::test]
async fn deleting_all_staff_keeps_the_owner_and_hands_them_the_posts() {
    let f = fixture().await;
    let cookie = f.session().await;
    let writer = vuuut_db::repos::users::insert_staff(&f.state.db, "Writer", "w@x.test", "h", "Author").await.unwrap();
    let admin =
        vuuut_db::repos::users::insert_staff(&f.state.db, "Admin", "ad@x.test", "h", "Administrator").await.unwrap();
    let post_id: String = sqlx::query_scalar("SELECT id FROM posts LIMIT 1").fetch_one(&f.state.db).await.unwrap();
    sqlx::query("DELETE FROM posts_authors WHERE post_id = ?").bind(&post_id).execute(&f.state.db).await.unwrap();
    sqlx::query("INSERT INTO posts_authors (id, post_id, author_id, sort_order) VALUES ('pa1', ?, ?, 0)")
        .bind(&post_id)
        .bind(&writer.id)
        .execute(&f.state.db)
        .await
        .unwrap();
    sqlx::query("UPDATE posts SET published_by = ? WHERE id = ?")
        .bind(&writer.id)
        .bind(&post_id)
        .execute(&f.state.db)
        .await
        .unwrap();
    vuuut_db::repos::staff::create_invite(&f.state.db, "new@x.test", "Author").await.unwrap();

    // An administrator may not; only the Owner.
    let admin_session = vuuut_db::repos::sessions::create(&f.state.db, &admin.id).await.unwrap();
    let r = post(&f.state, "/danger/staff/", &format!("vuuut-admin-session={admin_session}"), &[]).await;
    assert_eq!(r.flash(), "Only the Owner can delete all staff.");
    assert_eq!(count(&f, "SELECT COUNT(*) FROM users").await, 3);

    let r = post(&f.state, "/danger/staff/", &cookie, &[]).await;
    assert_eq!(r.flash(), "2 staff users deleted. Their posts are now yours.");
    assert_eq!(count(&f, "SELECT COUNT(*) FROM users").await, 1);
    assert_eq!(count(&f, "SELECT COUNT(*) FROM invites").await, 0);
    let author: String = sqlx::query_scalar("SELECT author_id FROM posts_authors WHERE post_id = ?")
        .bind(&post_id)
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    assert_eq!(author, f.owner);
    let by: String = sqlx::query_scalar("SELECT published_by FROM posts WHERE id = ?")
        .bind(&post_id)
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    assert_eq!(by, f.owner);
}

#[tokio::test]
async fn deleting_all_content_leaves_a_blank_site_without_menus() {
    let f = fixture().await;
    let cookie = f.session().await;
    f.state.settings.set(&f.state.db, "navigation", &serde_json::json!([{"label": "Home", "url": "/"}])).await.unwrap();
    f.state
        .settings
        .set(&f.state.db, "navigation_extra", &serde_json::json!([{"name": "F", "slug": "f", "items": []}]))
        .await
        .unwrap();
    assert!(count(&f, "SELECT COUNT(*) FROM posts").await > 0, "the starter posts are there");

    let r = post(&f.state, "/danger/content/", &cookie, &[]).await;
    assert_eq!(r.flash(), "All content deleted.");
    assert_eq!(count(&f, "SELECT COUNT(*) FROM posts").await, 0, "starter post and page go too");
    assert_eq!(f.state.settings.get("navigation"), Some(serde_json::json!([])));
    assert_eq!(f.state.settings.get("navigation_extra"), Some(serde_json::json!([])));
    assert_eq!(count(&f, "SELECT COUNT(*) FROM users").await, 1, "staff stay");
}
