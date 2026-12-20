//! Tools → Forums end to end, through the real admin and public routers:
//! staff build a board (a category, a Q&A forum, a paid-members forum) and
//! open it; a member starts a topic (their forum profile is made on the
//! spot) and another replies with a mention and hostile Markdown; likes,
//! an accepted answer, moderation holding a reply for the queue, a report
//! that hiding resolves, suspension, a moderator closing a topic, and
//! uploads that take pictures but never SVG. Refusals first.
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
    let owner = vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!(ORIGIN)),
        ("title".into(), serde_json::json!("Forums test")),
        ("timezone".into(), serde_json::json!("Etc/UTC")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}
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

use vuuut_db::repos::forums as repo;

/// Open the board with `extra` settings; returns the staff cookie.
async fn open_forums(f: &Fixture, extra: &[(&str, &str)]) -> String {
    let cookie = f.session().await;
    let mut pairs = vec![
        ("forums_enabled", "1"),
        ("forums_base_path", "forums"),
        ("forums_per_page", "20"),
        ("forums_email_replies", "1"),
    ];
    pairs.extend_from_slice(extra);
    let r = post(&f.state, "/forums/settings/", &cookie, &pairs).await;
    assert!(r.flash().contains("saved"), "{}", r.location);
    cookie
}

/// A category with a Q&A forum and a paid-members forum: (category, help, lounge).
async fn build_board(f: &Fixture, cookie: &str) -> (String, String, String) {
    let r =
        post(&f.state, "/forums/boards/new/", cookie, &[("kind", "category"), ("name", "Support"), ("tint", "green")])
            .await;
    assert!(r.flash().contains("created"), "{}", r.location);
    let cat = repo::forum_by_slug(&f.state.db, "support").await.unwrap().id;
    let r = post(
        &f.state,
        "/forums/boards/new/",
        cookie,
        &[
            ("kind", "forum"),
            ("name", "Help"),
            ("parent", &cat),
            ("layout", "qa"),
            ("read_access", "everyone"),
            ("post_access", "members"),
        ],
    )
    .await;
    assert!(r.flash().contains("created"), "{}", r.location);
    let r = post(
        &f.state,
        "/forums/boards/new/",
        cookie,
        &[("kind", "forum"), ("name", "Lounge"), ("parent", &cat), ("read_access", "paid"), ("post_access", "paid")],
    )
    .await;
    assert!(r.flash().contains("created"), "{}", r.location);
    let help = repo::forum_by_slug(&f.state.db, "help").await.unwrap().id;
    let lounge = repo::forum_by_slug(&f.state.db, "lounge").await.unwrap().id;
    // The tree stays three deep: a category can't go inside a forum.
    let bad = post(
        &f.state,
        "/forums/boards/new/",
        cookie,
        &[("kind", "forum"), ("name", "Deep"), ("parent", &format!("{help}"))],
    )
    .await;
    assert!(bad.flash().contains("created"), "a subforum is fine: {}", bad.location);
    let deep = repo::forum_by_slug(&f.state.db, "deep").await.unwrap().id;
    let deeper =
        post(&f.state, "/forums/boards/new/", cookie, &[("kind", "forum"), ("name", "Deeper"), ("parent", &deep)])
            .await;
    assert!(deeper.flash().contains("Subforums can't hold"), "{}", deeper.location);
    (cat, help, lounge)
}

#[tokio::test]
async fn the_tool_is_closed_to_anyone_who_is_not_signed_in_staff_and_the_board_starts_closed() {
    let f = fixture().await;
    let author = f.author_session().await;
    let screens = [
        "/forums/",
        "/forums/boards/",
        "/forums/boards/new/",
        "/forums/topics/",
        "/forums/queue/",
        "/moderation/",
        "/forums/members/",
        "/forums/settings/",
    ];
    for uri in screens {
        let anon = admin(&f.state, "GET", uri, None, None, None).await;
        assert!(anon.status.is_redirection() || anon.status == StatusCode::FORBIDDEN, "{uri}: {}", anon.status);
        assert_ne!(get(&f.state, uri, &author).await.status, StatusCode::OK, "{uri} opened for an Author");
    }
    let cookie = f.session().await;
    let forged = admin(
        &f.state,
        "POST",
        "/forums/boards/new/",
        Some(&cookie),
        Some("https://elsewhere.example"),
        Some(&[("name", "Nope")]),
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
    assert_eq!(page(&f, "/forums/", None).await.status, StatusCode::NOT_FOUND, "off by default");
    open_forums(&f, &[("forums_visibility", "members")]).await;
    let gate = page(&f, "/forums/", None).await;
    assert!(
        gate.body.contains("These forums are for members") && !gate.body.contains("vq-cat"),
        "the gate, not the board"
    );
    for uri in screens {
        assert_eq!(get(&f.state, uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }
    // The sample loads once and every screen still renders with it.
    let r = post(&f.state, "/forums/sample/", &cookie, &[]).await;
    assert!(r.flash().contains("sample board"), "{}", r.location);
    assert!(post(&f.state, "/forums/sample/", &cookie, &[]).await.flash().contains("already"));
    for uri in screens {
        assert_eq!(get(&f.state, uri, &cookie).await.status, StatusCode::OK, "{uri} with the sample");
    }
}

#[tokio::test]
async fn members_start_topics_reply_like_and_accept_answers_within_their_access() {
    let f = fixture().await;
    let staff = open_forums(&f, &[]).await;
    let (_, help, lounge) = build_board(&f, &staff).await;
    let ada = member(&f, "ada@example.test", "Ada King").await;
    let ben = member(&f, "ben@example.test", "Ben Ode").await;

    // A visitor sees the public forum, not the paid one, and can't post.
    let index = page(&f, "/forums/", None).await;
    assert!(index.body.contains("Help") && !index.body.contains("Lounge"), "paid forums are hidden from visitors");
    assert_eq!(page(&f, "/forums/f/lounge/", None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(
        page(&f, "/forums/f/lounge/", Some(&ada)).await.status,
        StatusCode::NOT_FOUND,
        "free members can't read it either"
    );
    assert!(index.headers.get("cache-control").and_then(|v| v.to_str().ok()).is_some_and(|v| v.contains("no-store")));

    // Writes must come from the site.
    let forged = send(
        &f,
        "POST",
        "/forums/new/",
        Some(&ada),
        Some(("application/x-www-form-urlencoded".into(), b"forum=help&title=Hello+there&body=hi+there".to_vec())),
        &[("origin", "https://elsewhere.example")],
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
    // Ada starts a topic; her profile is made on the spot.
    let r = form(
        &f,
        "/forums/new/",
        &ada,
        &[
            ("forum", "help"),
            ("title", "How do I sync two devices?"),
            ("body", "I tried **everything**."),
            ("tags", "sync, Devices"),
        ],
    )
    .await;
    assert_eq!(r.location, "/forums/t/how-do-i-sync-two-devices/", "{}", r.flash());
    let me = repo::profile_by_username(&f.state.db, "adaking").await.expect("a profile with a username from her name");
    let topic = repo::topic_by_slug(&f.state.db, "how-do-i-sync-two-devices").await.unwrap();
    assert_eq!(
        (topic.forum_id.as_str(), topic.tags()),
        (help.as_str(), vec!["sync".to_string(), "devices".to_string()])
    );
    assert!(repo::is_watching(&f.state.db, &me.member_id, "topic", &topic.id).await, "you watch what you start");
    // Not in the paid forum.
    let r =
        form(&f, "/forums/new/", &ada, &[("forum", "lounge"), ("title", "Sneaking in here"), ("body", "hello lounge")])
            .await;
    assert!(r.flash().contains("could not be found") || r.flash().contains("paid"), "{}", r.flash());
    assert!(repo::topics(
        &f.state.db,
        &repo::TopicQuery { forum_id: Some(&lounge), status: Some("any"), limit: 5, ..Default::default() }
    )
    .await
    .0
    .is_empty());

    // Ben replies with a mention and hostile Markdown.
    let first = topic.first_post_id.clone().unwrap();
    let r = form(
        &f,
        "/forums/t/how-do-i-sync-two-devices/reply/",
        &ben,
        &[
            ("body", "Hi @adaking <script>alert(1)</script> [x](javascript:alert(1)) — turn on **Sync** in settings."),
            ("reply_to", &first),
        ],
    )
    .await;
    assert!(r.location.starts_with("/forums/p/"), "{} {}", r.location, r.flash());
    let shown = page(&f, "/forums/t/how-do-i-sync-two-devices/", Some(&ada)).await;
    assert_eq!(shown.status, StatusCode::OK);
    assert!(
        shown.body.contains("&lt;script&gt;") && !shown.body.contains("<script>alert"),
        "raw HTML is shown as text"
    );
    assert!(!shown.body.contains(r#"href="javascript:"#), "dangerous links are dropped");
    assert!(shown.body.contains(r#"class="vq-mention" href="/forums/u/adaking/""#), "the mention links");
    assert!(shown.body.contains("in reply to"));
    let notes = repo::notifications(&f.state.db, &me.member_id, 10).await;
    assert!(
        notes.iter().any(|n| n.kind == "mention") && !notes.iter().any(|n| n.kind == "reply"),
        "one notice, the mention: {:?}",
        notes.iter().map(|n| &n.kind).collect::<Vec<_>>()
    );
    let reply = repo::topic_posts(&f.state.db, &topic.id, None, false, 10, 0)
        .await
        .0
        .into_iter()
        .find(|p| p.number == 2)
        .unwrap();

    // Likes: JSON for the script; not your own post.
    let liked = send(
        &f,
        "POST",
        &format!("/forums/p/{}/like/", reply.id),
        Some(&ada),
        None,
        &[("origin", ORIGIN), ("accept", "application/json")],
    )
    .await;
    assert!(liked.body.contains(r#""liked":true"#) && liked.body.contains(r#""count":1"#), "{}", liked.body);
    let own = send(
        &f,
        "POST",
        &format!("/forums/p/{first}/like/"),
        Some(&ada),
        None,
        &[("origin", ORIGIN), ("accept", "application/json")],
    )
    .await;
    assert_eq!(own.status, StatusCode::BAD_REQUEST);
    // Only the asker accepts an answer.
    let r = form(&f, &format!("/forums/p/{}/solve/", reply.id), &ben, &[]).await;
    assert!(r.flash().contains("Only the person who asked"), "{}", r.flash());
    let r = form(&f, &format!("/forums/p/{}/solve/", reply.id), &ada, &[]).await;
    assert!(r.flash().contains("accepted answer"), "{}", r.flash());
    assert_eq!(
        repo::find_topic(&f.state.db, &topic.id).await.unwrap().solved_post_id.as_deref(),
        Some(reply.id.as_str())
    );
    let ben_p = repo::profile(&f.state.db, &reply.member_id).await.unwrap();
    assert_eq!((ben_p.solutions, ben_p.likes_received), (1, 1));

    // Lists, search, tags, profiles, preferences, notifications and RSS render.
    for uri in [
        "/forums/",
        "/forums/latest/",
        "/forums/latest/?view=unread",
        "/forums/latest/?view=top",
        "/forums/f/help/",
        "/forums/tags/sync/",
        "/forums/search/?q=sync",
        "/forums/u/",
        "/forums/u/adaking/",
        "/forums/preferences/",
        "/forums/notifications/",
        "/forums/new/",
        &format!("/forums/p/{}/edit/", reply.id),
    ] {
        let p = page(&f, uri, Some(&ben)).await;
        assert!(
            p.status == StatusCode::OK || (uri.ends_with("/edit/") && p.status.is_redirection()),
            "{uri}: {}",
            p.status
        );
    }
    assert!(page(&f, "/forums/search/?q=everything", None).await.body.contains("How do I sync two devices?"));
    let rss = page(&f, "/forums/rss/", None).await;
    assert!(rss.body.contains("<rss") && rss.body.contains("How do I sync two devices?"));
    // Uploads take pictures, never SVG.
    let svg = multi(
        &f,
        "/forums/upload/",
        &ben,
        &[],
        Some(("image", "x.svg", b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>")),
    )
    .await;
    assert_eq!(svg.status, StatusCode::BAD_REQUEST, "{}", svg.body);
    // Preferences: a taken or reserved username is refused.
    let r = multi(&f, "/forums/preferences/", &ben, &[("username", "admin"), ("display_name", "Ben")], None).await;
    assert!(r.flash().contains("reserved"), "{}", r.flash());
    let r = multi(&f, "/forums/preferences/", &ben, &[("username", "adaking"), ("display_name", "Ben")], None).await;
    assert!(r.flash().contains("taken"), "{}", r.flash());
    let r = multi(
        &f,
        "/forums/preferences/",
        &ben,
        &[("username", "ben"), ("display_name", "Ben O"), ("signature", "Cheers")],
        None,
    )
    .await;
    assert!(r.flash().contains("saved"), "{}", r.flash());
    assert!(repo::profile_by_username(&f.state.db, "ben").await.is_some());
}

#[tokio::test]
async fn moderation_holds_posts_reports_resolve_and_moderators_close_topics() {
    let f = fixture().await;
    let staff = open_forums(&f, &[("forums_moderation", "all")]).await;
    build_board(&f, &staff).await;
    let ada = member(&f, "ada@example.test", "Ada King").await;
    let ben = member(&f, "ben@example.test", "Ben Ode").await;

    // Everything is held: Ada's topic waits for the queue, but she can see it.
    let r = form(
        &f,
        "/forums/new/",
        &ada,
        &[("forum", "help"), ("title", "A question for later"), ("body", "Is this held?")],
    )
    .await;
    assert!(r.flash().contains("approves"), "{}", r.flash());
    let topic = repo::topic_by_slug(&f.state.db, "a-question-for-later").await.unwrap();
    assert_eq!(topic.status, "pending");
    assert_eq!(page(&f, "/forums/t/a-question-for-later/", None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(page(&f, "/forums/t/a-question-for-later/", Some(&ada)).await.status, StatusCode::OK);
    let queue = get(&f.state, "/forums/queue/", &staff).await;
    assert!(queue.body.contains("Is this held?"));
    let first = topic.first_post_id.clone().unwrap();
    let r = post(
        &f.state,
        &format!("/forums/posts/{first}/"),
        &staff,
        &[("action", "approve"), ("back", "/forums/queue/")],
    )
    .await;
    assert!(r.flash().contains("Approved"), "{}", r.location);
    assert_eq!(repo::find_topic(&f.state.db, &topic.id).await.unwrap().status, "published");

    // Back to publishing straight away; Ben replies; Ada reports it.
    open_forums(&f, &[("forums_moderation", "off")]).await;
    let r = form(&f, "/forums/t/a-question-for-later/reply/", &ben, &[("body", "Buy cheap pens at my shop!!")]).await;
    let reply_id = r.location.trim_start_matches("/forums/p/").trim_end_matches('/').to_string();
    assert_eq!(reply_id.len(), 24, "{} {}", r.location, r.flash());
    let r = form(&f, &format!("/forums/p/{reply_id}/report/"), &ada, &[("reason", "Spam")]).await;
    assert!(r.flash().contains("Thanks"), "{}", r.flash());
    // Reports land in Tools → Moderation & Reports (0081); the old screen
    // points there.
    assert!(get(&f.state, "/forums/reports/", &staff).await.location.ends_with("/vuuut/moderation/?source=forums"));
    let reports = get(&f.state, "/moderation/?source=forums", &staff).await;
    assert!(reports.body.contains("Spam") && reports.body.contains("Buy cheap pens"), "{}", reports.body);
    let r = post(
        &f.state,
        &format!("/forums/posts/{reply_id}/"),
        &staff,
        &[("action", "hide"), ("back", "/vuuut/moderation/?source=forums")],
    )
    .await;
    assert!(r.flash().contains("Hidden"), "{}", r.location);
    assert!(r.location.starts_with("/vuuut/moderation/"), "the action comes back to the queue: {}", r.location);
    assert!(repo::reports(&f.state.db, "open", 10).await.is_empty(), "hiding the post closes its reports");
    assert!(!page(&f, "/forums/t/a-question-for-later/", Some(&ada)).await.body.contains("Buy cheap pens"));

    // Suspended: can read, can't post.
    let ben_id = repo::find_post(&f.state.db, &reply_id).await.unwrap().member_id;
    let r = post(&f.state, &format!("/forums/members/{ben_id}/"), &staff, &[("action", "suspend")]).await;
    assert!(r.flash().contains("suspended"), "{}", r.location);
    let r = form(&f, "/forums/t/a-question-for-later/reply/", &ben, &[("body", "Let me back in")]).await;
    assert!(r.flash().contains("can't"), "{}", r.flash());
    assert_eq!(page(&f, "/forums/t/a-question-for-later/", Some(&ben)).await.status, StatusCode::OK);

    // Only moderators moderate; staff make Ada one, and she closes the topic.
    let r = form(&f, "/forums/t/a-question-for-later/moderate/", &ada, &[("action", "close")]).await;
    assert!(r.flash().contains("Only moderators"), "{}", r.flash());
    let ada_id = topic.member_id.clone();
    post(&f.state, &format!("/forums/members/{ada_id}/"), &staff, &[("action", "mod")]).await;
    let r = form(&f, "/forums/t/a-question-for-later/moderate/", &ada, &[("action", "close")]).await;
    assert!(r.flash().contains("Closed"), "{}", r.flash());
    assert_eq!(repo::find_topic(&f.state.db, &topic.id).await.unwrap().locked, 1);
    // A closed topic takes no replies from members (Ben is restored first).
    post(&f.state, &format!("/forums/members/{ben_id}/"), &staff, &[("action", "restore")]).await;
    let r = form(&f, "/forums/t/a-question-for-later/reply/", &ben, &[("body", "Still there?")]).await;
    assert!(r.flash().contains("closed"), "{}", r.flash());
    // Staff delete the topic from the admin.
    let r = post(
        &f.state,
        &format!("/forums/topics/{}/", topic.id),
        &staff,
        &[("action", "delete"), ("back", "/forums/topics/")],
    )
    .await;
    assert!(r.flash().contains("Deleted"), "{}", r.location);
    assert!(repo::find_topic(&f.state.db, &topic.id).await.is_none());
}
