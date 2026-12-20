//! Tools → Moderation & Reports end to end (migration 0081): forum, network
//! and comment reports in one queue; an Editor refused until granted the tool;
//! dismissing, handling and reopening each kind; hiding a reported comment
//! from the queue; a new report reopening a dismissed comment; and the old
//! report screens pointing here.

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

/// A session for a signed-in Editor.
async fn editor_session(f: &Fixture) -> String {
    let id = vuuut_core::ids::new_id();
    sqlx::query("INSERT INTO users (id, name, slug, password, email, status, created_at) VALUES (?, 'An editor', ?, 'unused', ?, 'active', '2026-11-01 00:00:00')")
        .bind(&id).bind(format!("an-editor-{id}")).bind(format!("editor-{id}@example.test")).execute(&f.state.db).await.unwrap();
    let role: String =
        sqlx::query_scalar("SELECT id FROM roles WHERE name = 'Editor' LIMIT 1").fetch_one(&f.state.db).await.unwrap();
    sqlx::query("INSERT INTO roles_users (id, role_id, user_id) VALUES (?, ?, ?)")
        .bind(vuuut_core::ids::new_id())
        .bind(&role)
        .bind(&id)
        .execute(&f.state.db)
        .await
        .unwrap();
    let session = vuuut_db::repos::sessions::create(&f.state.db, &id).await.unwrap();
    format!("vuuut-admin-session={session}")
}

async fn exec(f: &Fixture, sql: &str, binds: &[&str]) {
    let mut q = sqlx::query(sql);
    for b in binds {
        q = q.bind(*b);
    }
    q.execute(&f.state.db).await.unwrap();
}

#[tokio::test]
async fn one_queue_for_every_report() {
    let f = fixture().await;
    let cookie = f.session().await;
    let editor = editor_session(&f).await;

    let empty = get(&f.state, "/moderation/", &cookie).await;
    assert_eq!(empty.status, StatusCode::OK, "{}", empty.body);
    assert!(empty.body.contains("Nothing reported"));

    // A reader, a post, a comment on it, and two reports of the comment.
    let (ada, ben, blog_post, comment) =
        (vuuut_core::ids::new_id(), vuuut_core::ids::new_id(), vuuut_core::ids::new_id(), vuuut_core::ids::new_id());
    for (id, email, name) in [(&ada, "ada@example.test", "Ada"), (&ben, "ben@example.test", "Ben")] {
        exec(&f, "INSERT INTO members (id, uuid, transient_id, email, name, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 'free', '2026-11-01 00:00:00', '2026-11-01 00:00:00')", &[id, &vuuut_core::ids::uuid_v4(), &vuuut_core::ids::uuid_v4(), email, name]).await;
    }
    exec(&f, "INSERT INTO posts (id, uuid, title, slug, type, status, visibility, created_at, updated_at, published_at) VALUES (?, ?, 'Rivers in spring', 'rivers-in-spring', 'post', 'published', 'public', '2026-11-01 00:00:00', '2026-11-01 00:00:00', '2026-11-01 00:00:00')", &[&blog_post, &vuuut_core::ids::uuid_v4()]).await;
    exec(&f, "INSERT INTO comments (id, post_id, member_id, html, status, created_at, updated_at) VALUES (?, ?, ?, '<p>Buy <b>cheap</b> watches</p>', 'published', '2026-11-02 00:00:00', '2026-11-02 00:00:00')", &[&comment, &blog_post, &ben]).await;
    vuuut_db::repos::comments::report(&f.state.db, &comment, &ada).await.unwrap();

    // A forum report and a network report (about things since deleted:
    // the queue still lists them, and says so).
    vuuut_db::repos::forums::report(&f.state.db, &ada, &vuuut_core::ids::new_id(), "Spam in the lounge").await.unwrap();
    exec(&f, "INSERT INTO network_reports (id, app, reporter_id, target_kind, target_id, reason, status, note, created_at) VALUES (?, 'community', ?, 'member', ?, 'Harassing people', 'open', '', '2026-11-04 00:00:00')", &[&vuuut_core::ids::new_id(), &ada, &ben]).await;

    // The administrator sees all three, with the comment's text.
    let q = get(&f.state, "/moderation/", &cookie).await;
    assert!(
        q.body.contains("Spam in the lounge")
            && q.body.contains("Harassing people")
            && q.body.contains("Buy cheap watches"),
        "{}",
        q.body
    );
    assert!(q.body.contains("Rivers in spring") && q.body.contains("Reported by <b>Ada</b>"));
    assert!(q.body.contains("The post has since been deleted") && q.body.contains("That person has left the network"));
    // An Editor reaches it only when the Owner grants the tool (Settings →
    // Permissions), like every tool; ungranted, it is refused.
    assert_eq!(get(&f.state, "/moderation/", &editor).await.status, StatusCode::FORBIDDEN);
    let refused =
        post(&f.state, &format!("/moderation/comments/{comment}/"), &editor, &[("status", "dismissed")]).await;
    assert_ne!(refused.status, StatusCode::SEE_OTHER, "an ungranted editor cannot settle a report");
    // Filtered to one source.
    let forums = get(&f.state, "/moderation/?source=forums", &cookie).await;
    assert!(forums.body.contains("Spam in the lounge") && !forums.body.contains("Harassing people"));

    // Dismiss the forum report, handle the network one; both leave Open.
    let fr = vuuut_db::repos::forums::reports(&f.state.db, "open", 10).await.remove(0);
    let r = post(
        &f.state,
        &format!("/moderation/forums/{}/", fr.id),
        &cookie,
        &[("status", "dismissed"), ("back", "/vuuut/moderation/?source=forums")],
    )
    .await;
    assert!(
        r.flash().contains("Dismissed") && r.location.starts_with("/vuuut/moderation/?source=forums"),
        "{}",
        r.location
    );
    let nr = vuuut_db::repos::community::reports(&f.state.db, "open", 10).await.remove(0);
    post(&f.state, &format!("/moderation/networks/{}/", nr.id), &cookie, &[("status", "resolved")]).await;
    assert_eq!(
        count(&f, "SELECT COUNT(*) FROM network_reports WHERE app = 'forums' AND status = 'dismissed'").await,
        1
    );
    assert_eq!(
        count(&f, "SELECT COUNT(*) FROM network_reports WHERE app = 'community' AND status = 'resolved'").await,
        1
    );
    assert!(get(&f.state, "/moderation/?status=dismissed", &cookie).await.body.contains("Spam in the lounge"));
    // Reopen.
    post(&f.state, &format!("/moderation/forums/{}/", fr.id), &cookie, &[("status", "open")]).await;
    assert_eq!(count(&f, "SELECT COUNT(*) FROM network_reports WHERE app = 'forums' AND status = 'open'").await, 1);
    // A `back` off the queue is not followed.
    let away = post(
        &f.state,
        &format!("/moderation/forums/{}/", fr.id),
        &cookie,
        &[("status", "resolved"), ("back", "https://evil.test/")],
    )
    .await;
    assert!(away.location.starts_with("/vuuut/moderation/?"), "{}", away.location);

    // The comment: dismissed, it leaves Open; a fresh report opens it again.
    post(&f.state, &format!("/moderation/comments/{comment}/"), &cookie, &[("status", "dismissed")]).await;
    assert!(!get(&f.state, "/moderation/", &cookie).await.body.contains("Buy cheap watches"));
    assert!(get(&f.state, "/moderation/?status=dismissed&source=comments", &cookie)
        .await
        .body
        .contains("Buy cheap watches"));
    assert_eq!(count(&f, "SELECT COUNT(*) FROM comment_reports").await, 1, "Ghost's table is untouched");
    exec(
        &f,
        "INSERT INTO comment_reports (id, comment_id, member_id, created_at) VALUES (?, ?, ?, '2999-01-01 00:00:00')",
        &[&vuuut_core::ids::new_id(), &comment, &ben],
    )
    .await;
    let again = get(&f.state, "/moderation/", &cookie).await;
    assert!(again.body.contains("Buy cheap watches") && again.body.contains("2 reports"), "a new report reopens it");

    // Hidden from the queue: it is handled, and readers no longer see it.
    let hid = post(
        &f.state,
        &format!("/moderation/comments/{comment}/hide/"),
        &cookie,
        &[("back", "/vuuut/moderation/?source=comments")],
    )
    .await;
    assert!(hid.flash().contains("hidden"), "{}", hid.flash());
    let status: String = sqlx::query_scalar("SELECT status FROM comments WHERE id = ?")
        .bind(&comment)
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    assert_eq!(status, "hidden");
    assert!(get(&f.state, "/moderation/?status=resolved&source=comments", &cookie)
        .await
        .body
        .contains("Buy cheap watches"));
    assert!(!get(&f.state, "/moderation/?source=comments", &cookie).await.body.contains("Buy cheap watches"));

    // The old screens point here.
    let old = get(&f.state, "/forums/reports/", &cookie).await;
    assert!(old.status.is_redirection() && old.location.ends_with("/vuuut/moderation/?source=forums"));
    let old = get(&f.state, "/networks/reports/", &cookie).await;
    assert!(old.location.ends_with("/vuuut/moderation/?source=networks"));
}
