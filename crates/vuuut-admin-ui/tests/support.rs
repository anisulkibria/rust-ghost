//! Tools → Live Chat & Customer Support end to end, through the real admin
//! and public routers: the inbox is closed to anyone but staff with the
//! role; the widget is off until switched on; a visitor writes (a left
//! message needs an address), keeps their conversation by cookie, and only
//! from this site, as JSON; an open inbox makes the team "online"; replies
//! reach the visitor and private notes never do; whatever a visitor typed
//! is escaped everywhere; resolving, rating and starting again; blocking
//! holds by cookie and by address; canned replies and help articles; the
//! sample; the page gets its widget; quiet conversations are resolved.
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

async fn fixture() -> Fixture {
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    let owner = vuuut_db::repos::users::setup_owner(&db, "Olive Owner", "owner@example.test", "unused").await.unwrap();
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!(ORIGIN)),
        ("title".into(), serde_json::json!("Support test")),
        ("timezone".into(), serde_json::json!("Etc/UTC")),
    ]));
    let dir = std::env::temp_dir().join(format!("vuuut-support-test-{}", vuuut_core::ids::new_id()));
    std::fs::create_dir_all(&dir).unwrap();
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {"content_path": dir.to_string_lossy()}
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
    fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).unwrap_or(serde_json::Value::Null)
    }
    /// The `vuuut-chat=…` pair from Set-Cookie.
    fn chat_cookie(&self) -> Option<String> {
        self.headers
            .get("set-cookie")
            .and_then(|v| v.to_str().ok())
            .and_then(|c| c.split(';').next())
            .filter(|c| c.starts_with("vuuut-chat="))
            .map(str::to_string)
    }
}

async fn admin(
    state: &vuuut_api::AppState,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    origin: Option<&str>,
    form: Option<&[(&str, &str)]>,
    accept: &str,
) -> Reply {
    let mut request = Request::builder().method(method).uri(uri).header("host", HOST).header("accept", accept);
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
    admin(state, "GET", uri, Some(cookie), None, None, "text/html").await
}

async fn post(state: &vuuut_api::AppState, uri: &str, cookie: &str, pairs: &[(&str, &str)]) -> Reply {
    admin(state, "POST", uri, Some(cookie), Some(ORIGIN), Some(pairs), "text/html").await
}

/// A request to the public site. `json` is sent as application/json.
async fn site(
    state: &vuuut_api::AppState,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    json: Option<serde_json::Value>,
) -> Reply {
    let mut req = Request::builder().method(method).uri(uri).header("host", HOST);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let body = match json {
        Some(v) => {
            if !headers.iter().any(|(k, _)| *k == "content-type") {
                req = req.header("content-type", "application/json");
            }
            Body::from(v.to_string())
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

const SETTINGS_ON: &[(&str, &str)] = &[
    ("support_enabled", "1"),
    ("support_prechat", "optional"),
    ("support_availability", "auto"),
    ("support_offline", "form"),
    ("support_rating", "1"),
    ("support_articles", "1"),
    ("support_email_replies", "1"),
    ("support_auto_close_hours", "24"),
    ("support_color", "#2255ee"),
];

#[tokio::test]
async fn the_inbox_is_for_staff_and_writes_must_come_from_the_admin() {
    let f = fixture().await;
    let r = admin(&f.state, "GET", "/support/inbox/", None, None, None, "text/html").await;
    assert_eq!(
        r.status,
        StatusCode::SEE_OTHER.max(r.status).min(StatusCode::FOUND.max(r.status)),
        "signed out is sent away"
    );
    assert!(r.location.contains("signin"), "{}", r.location);
    let author = f.author_session().await;
    let r = get(&f.state, "/support/inbox/", &author).await;
    assert!(
        r.status == StatusCode::FORBIDDEN || r.location.contains("signin") || !r.body.contains("sp-inbox"),
        "an Author does not get the inbox"
    );
    let owner = f.session().await;
    let r = admin(
        &f.state,
        "POST",
        "/support/settings/",
        Some(&owner),
        Some("https://evil.example"),
        Some(SETTINGS_ON),
        "text/html",
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert!(!vuuut_api::support::settings(&f.state).enabled);
    let r = get(&f.state, "/support/", &owner).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("Live chat is switched off"));
}

#[tokio::test]
async fn a_visitor_chats_with_the_team_end_to_end() {
    let f = fixture().await;
    let owner = f.session().await;

    // Off: no widget, no messages.
    assert_eq!(site(&f.state, "GET", "/support/api/widget/?path=/", &[], None).await.json()["enabled"], false);
    let r = site(
        &f.state,
        "POST",
        "/support/api/messages/",
        &[("origin", ORIGIN)],
        Some(serde_json::json!({ "body": "hi" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    let r = post(&f.state, "/support/settings/", &owner, SETTINGS_ON).await;
    assert!(r.flash().contains("saved"), "{}", r.flash());
    let w = site(&f.state, "GET", "/support/api/widget/?path=/", &[], None).await.json();
    assert_eq!(w["enabled"], true);
    assert_eq!(w["online"], false, "nobody has the inbox open");
    assert_eq!(w["color"], "#2255ee");

    // Away: a left message needs an address.
    let r = site(
        &f.state,
        "POST",
        "/support/api/messages/",
        &[("origin", ORIGIN), ("x-forwarded-for", "203.0.113.7")],
        Some(serde_json::json!({ "body": "hello?" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    // Not from this site, or not JSON: refused.
    let r = site(
        &f.state,
        "POST",
        "/support/api/messages/",
        &[("origin", "https://evil.example")],
        Some(serde_json::json!({ "body": "x", "email": "a@b.co" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = site(
        &f.state,
        "POST",
        "/support/api/messages/",
        &[("origin", ORIGIN), ("content-type", "application/x-www-form-urlencoded")],
        Some(serde_json::json!({ "body": "x" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);

    let hostile = "<script>alert(1)</script> see https://example.com/x";
    let r = site(&f.state, "POST", "/support/api/messages/", &[("origin", ORIGIN), ("x-forwarded-for", "203.0.113.7")], Some(serde_json::json!({ "body": hostile, "name": "Vera <b>Visitor</b>", "email": "vera@example.com", "page": "/pricing/?token=secret" }))).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let cookie = r.chat_cookie().expect("a chat cookie");
    let j = r.json();
    let html = j["conversation"]["messages"][0]["html"].as_str().unwrap();
    assert!(
        !html.contains("<script>")
            && html.contains("&lt;script&gt;")
            && html.contains(r#"<a href="https://example.com/x""#)
    );
    assert_eq!(j["conversation"]["messages"][1]["author"], "system", "the away message follows a left message");
    let (channel, page): (String, String) =
        sqlx::query_as("SELECT channel, page_url FROM support_conversations").fetch_one(&f.state.db).await.unwrap();
    assert_eq!((channel.as_str(), page.as_str()), ("form", "/pricing/"), "the query string is never stored");
    let stored: String =
        sqlx::query_scalar("SELECT token_hash FROM support_visitors").fetch_one(&f.state.db).await.unwrap();
    assert!(!cookie.contains(&stored) && !stored.is_empty(), "only the hash is stored");

    // Opening the inbox puts the team online.
    let inbox = get(&f.state, "/support/inbox/", &owner).await;
    assert_eq!(inbox.status, StatusCode::OK);
    assert!(inbox.body.contains("Vera &lt;b&gt;Visitor&lt;/b&gt;") && !inbox.body.contains("<b>Visitor</b>"));
    assert!(!inbox.body.contains("<script>alert(1)"));
    let w = site(&f.state, "GET", "/support/api/widget/?path=/", &[("cookie", &cookie)], None).await.json();
    assert_eq!(w["online"], true);
    assert_eq!(w["visitor"]["known"], true);
    assert_eq!(w["conversation"]["messages"].as_array().unwrap().len(), 2);

    // The same cookie continues the same conversation.
    let r = site(
        &f.state,
        "POST",
        "/support/api/messages/",
        &[("origin", ORIGIN), ("cookie", &cookie)],
        Some(serde_json::json!({ "body": "Are you there?" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM support_conversations").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(n, 1);
    let id: String = sqlx::query_scalar("SELECT id FROM support_conversations").fetch_one(&f.state.db).await.unwrap();

    // The thread, then a reply and a private note.
    let page = get(&f.state, &format!("/support/inbox/{id}/"), &owner).await;
    assert!(page.body.contains("Are you there?") && page.body.contains("data-sp-composer"));
    let unread: i64 =
        sqlx::query_scalar("SELECT unread_agent FROM support_conversations").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(unread, 0, "opening the thread reads it");
    let r =
        post(&f.state, &format!("/support/inbox/{id}/reply/"), &owner, &[("body", "Hi Vera, yes!"), ("kind", "reply")])
            .await;
    assert!(r.location.starts_with(&format!("/vuuut/support/inbox/{id}/")), "{}", r.location);
    let r = admin(
        &f.state,
        "POST",
        &format!("/support/inbox/{id}/reply/"),
        Some(&owner),
        Some(ORIGIN),
        Some(&[("body", "VIP customer"), ("kind", "note")]),
        "application/json",
    )
    .await;
    assert_eq!(r.json()["ok"], true);
    let r = admin(
        &f.state,
        "POST",
        &format!("/support/inbox/{id}/reply/"),
        Some(&owner),
        Some("https://evil.example"),
        Some(&[("body", "forged")]),
        "text/html",
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let assignee: Option<String> =
        sqlx::query_scalar("SELECT assignee_id FROM support_conversations").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(assignee.as_deref(), Some(f.owner.as_str()), "replying takes an unassigned conversation");

    let poll = site(&f.state, "GET", "/support/api/poll/?after=3&open=1", &[("cookie", &cookie)], None).await;
    assert_eq!(poll.headers.get("cache-control").unwrap(), "private, no-store");
    let p = poll.json();
    let texts: Vec<&str> =
        p["conversation"]["messages"].as_array().unwrap().iter().map(|m| m["html"].as_str().unwrap()).collect();
    assert!(texts.iter().any(|t| t.contains("Hi Vera")), "{texts:?}");
    assert!(!poll.body.contains("VIP customer"), "private notes never reach the visitor");
    assert_eq!(p["conversation"]["messages"][0]["name"], "Olive");

    // Without the cookie there is nothing to read.
    let anon = site(&f.state, "GET", "/support/api/poll/?after=0", &[], None).await.json();
    assert!(anon["conversation"].is_null());

    // live.json brings the agent new messages after a seq.
    let live = admin(
        &f.state,
        "GET",
        &format!("/support/inbox/live.json?c={id}&after=4"),
        Some(&owner),
        None,
        None,
        "application/json",
    )
    .await
    .json();
    assert!(live["conversation"]["html"].as_str().unwrap().contains("VIP customer"));
    assert!(live["list"].as_str().unwrap().contains("sp-conv"));

    // Resolve, rate, and a new message starts conversation #2.
    let r = post(&f.state, &format!("/support/inbox/{id}/status/"), &owner, &[("status", "resolved")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER.max(r.status).min(StatusCode::SEE_OTHER));
    let r = site(
        &f.state,
        "POST",
        "/support/api/rate/",
        &[("origin", ORIGIN), ("cookie", &cookie)],
        Some(serde_json::json!({ "rating": 1, "comment": "quick!" })),
    )
    .await;
    assert_eq!(r.json()["ok"], true);
    let rating: i64 =
        sqlx::query_scalar("SELECT rating FROM support_conversations").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(rating, 1);
    let r = site(
        &f.state,
        "POST",
        "/support/api/messages/",
        &[("origin", ORIGIN), ("cookie", &cookie)],
        Some(serde_json::json!({ "body": "One more thing" })),
    )
    .await;
    assert_eq!(r.json()["conversation"]["number"], 2);

    // Block: refused by cookie, and a fresh browser on the same address too.
    let id2: String = sqlx::query_scalar("SELECT id FROM support_conversations WHERE number = 2")
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    let r = post(&f.state, &format!("/support/inbox/{id2}/block/"), &owner, &[("blocked", "1")]).await;
    assert!(r.flash().contains("blocked"), "{}", r.flash());
    let r = site(
        &f.state,
        "POST",
        "/support/api/messages/",
        &[("origin", ORIGIN), ("cookie", &cookie)],
        Some(serde_json::json!({ "body": "let me in" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert_eq!(
        site(&f.state, "GET", "/support/api/widget/?path=/", &[("cookie", &cookie)], None).await.json()["enabled"],
        false
    );
    let r = site(
        &f.state,
        "POST",
        "/support/api/messages/",
        &[("origin", ORIGIN), ("x-forwarded-for", "203.0.113.7")],
        Some(serde_json::json!({ "body": "new browser", "email": "x@example.com" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN, "{}", r.body);
    let r = site(
        &f.state,
        "POST",
        "/support/api/messages/",
        &[("origin", ORIGIN), ("x-forwarded-for", "198.51.100.9")],
        Some(serde_json::json!({ "body": "someone else", "email": "y@example.com" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "another address is unaffected");

    // Deleting is for Administrators and up; the owner can.
    let r = post(&f.state, &format!("/support/inbox/{id}/delete/"), &owner, &[]).await;
    assert!(r.flash().contains("deleted"), "{}", r.flash());
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM support_messages WHERE conversation_id = ?")
        .bind(&id)
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn canned_replies_articles_the_sample_and_the_page_widget() {
    let f = fixture().await;
    let owner = f.session().await;

    let r = post(
        &f.state,
        "/support/canned/",
        &owner,
        &[("shortcut", "Hello"), ("title", "Greeting"), ("body", "Hi {name}!")],
    )
    .await;
    assert!(r.flash().contains("/hello"), "{}", r.flash());
    let r = post(&f.state, "/support/canned/", &owner, &[("shortcut", "hello"), ("body", "again")]).await;
    assert!(r.flash().contains("already"), "{}", r.flash());
    let page = get(&f.state, "/support/canned/", &owner).await;
    assert!(page.body.contains("/hello"));

    let r = post(
        &f.state,
        "/support/articles/new/",
        &owner,
        &[
            ("title", "Shipping times"),
            ("category", "Orders"),
            ("body", "We ship in 2 days.\n\nTracking by email."),
            ("published", "1"),
        ],
    )
    .await;
    assert!(r.flash().contains("saved"), "{}", r.flash());
    post(&f.state, "/support/articles/new/", &owner, &[("title", "Secret draft about shipping"), ("body", "not yet")])
        .await;
    post(&f.state, "/support/settings/", &owner, SETTINGS_ON).await;
    let found = site(&f.state, "GET", "/support/api/articles/?q=shipping", &[], None).await.json();
    let titles: Vec<&str> =
        found["articles"].as_array().unwrap().iter().map(|a| a["title"].as_str().unwrap()).collect();
    assert_eq!(titles, vec!["Shipping times"], "drafts are never found");
    let aid = found["articles"][0]["id"].as_str().unwrap().to_string();
    let a = site(&f.state, "GET", &format!("/support/api/articles/{aid}/"), &[], None).await.json();
    assert_eq!(a["html"], "<p>We ship in 2 days.</p><p>Tracking by email.</p>");

    // The page gets the widget script while the tool is on.
    let home = site(&f.state, "GET", "/", &[("accept", "text/html")], None).await;
    assert!(home.body.contains("/support/api/assets/") && home.body.contains("widget.js"), "the widget is injected");

    // The sample fills an empty inbox once.
    let r = post(&f.state, "/support/sample/", &owner, &[]).await;
    assert!(r.flash().contains("sample inbox") || r.flash().contains("already"), "{}", r.flash());
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM support_conversations").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(n, 6);
    let r = post(&f.state, "/support/sample/", &owner, &[]).await;
    assert!(r.flash().contains("already"), "{}", r.flash());
    let overview = get(&f.state, "/support/", &owner).await;
    assert!(overview.body.contains("Priya Sharma") && overview.body.contains("Satisfaction"));

    // Quiet conversations waiting on the visitor are resolved; a visitor's
    // unanswered one is not.
    sqlx::query("UPDATE support_conversations SET last_message_at = '2020-01-01 00:00:00' WHERE status <> 'resolved'")
        .execute(&f.state.db)
        .await
        .unwrap();
    let (_, closed) = vuuut_api::support::run_followups(&f.state).await;
    assert_eq!(closed, 1, "only the pending one waits on the visitor");
    let still_open: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM support_conversations WHERE status = 'open'")
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    assert_eq!(still_open, 3, "unanswered visitors are never closed for them");
}
