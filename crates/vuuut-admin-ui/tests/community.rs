//! Tools → Community end to end, through the real admin and public
//! routers: two members join with handles; one posts (a hostile body, a
//! mention, a hashtag), the other comments, likes, follows and writes a
//! private message; blocking cuts them off; a private group takes a join
//! request that its owner approves; moderation holds a post for staff;
//! a report reaches the admin, which suspends the reporter's target; and
//! uploads take pictures but never SVG. Refusals first.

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

async fn fixture() -> Fixture {
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    let owner = vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!(ORIGIN)),
        ("title".into(), serde_json::json!("Community test")),
        ("timezone".into(), serde_json::json!("Etc/UTC")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}},
        // Avatar uploads go to a scratch folder, not the crate's content/.
        "paths": {"contentPath": std::env::temp_dir().join(format!("vuuut-communities-{}", std::process::id())).to_string_lossy()}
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

async fn open_community(f: &Fixture, extra: &[(&str, &str)]) {
    let cookie = f.session().await;
    let mut pairs =
        vec![("community_enabled", "1"), ("community_base_path", "community"), ("community_messaging", "1")];
    pairs.extend_from_slice(extra);
    let r = post(&f.state, "/networks/settings/", &cookie, &pairs).await;
    assert!(r.flash().contains("saved"), "{}", r.location);
}

#[tokio::test]
async fn the_tool_is_closed_to_anyone_who_is_not_signed_in_staff_and_the_community_starts_closed() {
    let f = fixture().await;
    let author = f.author_session().await;
    for uri in [
        "/networks/",
        "/networks/activity/",
        "/networks/members/",
        "/networks/groups/",
        "/networks/groups/new/",
        "/moderation/",
        "/networks/settings/",
    ] {
        let anon = admin(&f.state, "GET", uri, None, None, None).await;
        assert!(anon.status.is_redirection() || anon.status == StatusCode::FORBIDDEN, "{uri}: {}", anon.status);
        assert_ne!(get(&f.state, uri, &author).await.status, StatusCode::OK, "{uri} opened for an Author");
    }
    let cookie = f.session().await;
    let forged = admin(
        &f.state,
        "POST",
        "/networks/groups/new/",
        Some(&cookie),
        Some("https://elsewhere.example"),
        Some(&[("name", "Nope")]),
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
    assert_eq!(
        page(&f, "/network/", None).await.status,
        StatusCode::NOT_FOUND,
        "off by default, at the default /network/ address"
    );
    let old = page(&f, "/community/", None).await;
    assert!(
        old.status.is_redirection() && old.location.ends_with("/network/"),
        "the old address points at the new one: {}",
        old.location
    );
    // Members-only: a visitor gets the gate, not the feed.
    open_community(&f, &[("community_visibility", "members")]).await;
    let gate = page(&f, "/community/", None).await;
    assert!(gate.body.contains("This community is for members") && !gate.body.contains("vc-feed"));
    // Every admin screen renders.
    for uri in [
        "/networks/",
        "/networks/activity/",
        "/networks/members/",
        "/networks/groups/",
        "/networks/groups/new/",
        "/moderation/",
        "/networks/settings/",
    ] {
        assert_eq!(get(&f.state, uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }
}

#[tokio::test]
async fn members_join_post_mention_like_follow_message_and_block() {
    use vuuut_db::repos::community as repo;
    let f = fixture().await;
    open_community(&f, &[]).await;
    let ada = member(&f, "ada@example.org", "Ada Lovelace").await;
    let ben = member(&f, "ben@example.org", "Ben Brook").await;

    // Joining: the page suggests a handle; a reserved one is refused.
    let join = page(&f, "/community/join/", Some(&ada)).await;
    assert!(join.body.contains("adalovelace"), "a suggested handle");
    let bad = multi(&f, "/community/join/", &ada, &[("handle", "admin"), ("display_name", "Ada")], None).await;
    assert!(bad.location.contains("error="), "{}", bad.location);
    assert!(multi(
        &f,
        "/community/join/",
        &ada,
        &[("handle", "ada"), ("display_name", "Ada Lovelace"), ("messages", "everyone")],
        None
    )
    .await
    .location
    .contains("ok="));
    let taken = multi(&f, "/community/join/", &ben, &[("handle", "Ada"), ("display_name", "Ben")], None).await;
    assert!(taken.location.contains("taken"), "{}", taken.location);
    // An SVG avatar is refused; a PNG is stored.
    let svg = multi(
        &f,
        "/community/join/",
        &ben,
        &[("handle", "ben"), ("display_name", "Ben Brook")],
        Some(("avatar_file", "x.svg", b"<svg onload=alert(1)>")),
    )
    .await;
    assert!(svg.location.contains("JPEG"), "{}", svg.location);
    let png: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];
    assert!(multi(
        &f,
        "/community/join/",
        &ben,
        &[("handle", "ben"), ("display_name", "Ben Brook")],
        Some(("avatar_file", "me.png", png))
    )
    .await
    .location
    .contains("ok="));
    let a = repo::profile_by_handle(&f.state.db, "ada").await.unwrap();
    let b = repo::profile_by_handle(&f.state.db, "ben").await.unwrap();
    assert!(b.avatar.contains("/content/images/") && b.avatar.ends_with(".png"));

    // Ada posts: escaped, @ben linked, #tag linked; Ben is notified.
    let posted =
        multi(&f, "/community/", &ada, &[("body", "Hello @ben <script>alert(1)</script> #intros")], None).await;
    assert!(posted.location.contains("#p-"), "{}", posted.location);
    let feed = page(&f, "/community/", None).await;
    assert!(feed.body.contains("&lt;script&gt;") && !feed.body.contains("<script>alert(1)"));
    assert!(
        feed.body.contains(r#"class="vc-mention" href="/community/members/ben/""#) && feed.body.contains("?tag=intros")
    );
    let post_id = repo::feed(&f.state.db, &repo::Feed { author: Some(&a.member_id), limit: 5, ..Default::default() })
        .await
        .into_iter()
        .find(|p| p.kind == "status")
        .unwrap()
        .id;
    assert!(page(&f, "/community/notifications/", Some(&ben)).await.body.contains("mentioned you"));
    // Comment, like (JSON), follow.
    assert!(form(&f, &format!("/community/p/{post_id}/comment/"), &ben, &[("body", "Hi Ada!")])
        .await
        .status
        .is_redirection());
    let liked = send(
        &f,
        "POST",
        &format!("/community/p/{post_id}/like/"),
        Some(&ben),
        None,
        &[("origin", ORIGIN), ("accept", "application/json")],
    )
    .await;
    assert!(liked.body.contains(r#""liked":true"#) && liked.body.contains(r#""count":1"#), "{}", liked.body);
    form(&f, "/community/members/ada/follow/", &ben, &[]).await;
    assert!(repo::is_following(&f.state.db, &b.member_id, &a.member_id).await);
    let notes = page(&f, "/community/notifications/", Some(&ada)).await.body;
    assert!(
        notes.contains("commented on your post")
            && notes.contains("liked your post")
            && notes.contains("started following you")
    );
    // Ben's Following tab shows Ada's post.
    assert!(page(&f, "/community/?tab=following", Some(&ben)).await.body.contains("Hello"));

    // Messages both ways.
    let sent = form(&f, "/community/messages/new/", &ben, &[("to", "ada"), ("body", "Coffee next week?")]).await;
    let thread = sent.location.split("/community/messages/").nth(1).unwrap_or("").trim_end_matches('/').to_string();
    assert!(vuuut_core::ids::is_objectid(&thread), "{}", sent.location);
    assert_eq!(repo::unread_threads(&f.state.db, &a.member_id).await, 1);
    assert!(page(&f, &format!("/community/messages/{thread}/"), Some(&ada)).await.body.contains("Coffee next week?"));
    assert_eq!(repo::unread_threads(&f.state.db, &a.member_id).await, 0, "reading marks it read");
    assert!(form(&f, &format!("/community/messages/{thread}/"), &ada, &[("body", "Yes!")])
        .await
        .status
        .is_redirection());
    // A stranger cannot read the conversation.
    let cat = member(&f, "cat@example.org", "Cat").await;
    multi(&f, "/community/join/", &cat, &[("handle", "cat"), ("display_name", "Cat")], None).await;
    assert_eq!(page(&f, &format!("/community/messages/{thread}/"), Some(&cat)).await.status, StatusCode::NOT_FOUND);

    // Ada blocks Ben: no messages, no follow, his posts gone from her feed.
    form(&f, "/community/members/ben/block/", &ada, &[]).await;
    assert!(!repo::is_following(&f.state.db, &b.member_id, &a.member_id).await, "blocking ends the follow");
    assert!(form(&f, "/community/messages/new/", &ben, &[("to", "ada"), ("body", "Hello?")])
        .await
        .location
        .contains("error="));
    multi(&f, "/community/", &ben, &[("body", "A post by Ben")], None).await;
    assert!(!page(&f, "/community/", Some(&ada)).await.body.contains("A post by Ben"));
    assert!(page(&f, "/community/", Some(&cat)).await.body.contains("A post by Ben"));
    assert_eq!(
        page(&f, "/community/members/ada/", Some(&ben)).await.status,
        StatusCode::NOT_FOUND,
        "the blocked do not see the blocker"
    );
    // Writes need the site's origin.
    let forged = send(
        &f,
        "POST",
        "/community/",
        Some(&cat),
        Some(multipart(&[("body", "x")], None)),
        &[("origin", "https://evil.example")],
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn private_groups_moderation_reports_and_suspension() {
    use vuuut_db::repos::community as repo;
    let f = fixture().await;
    open_community(&f, &[]).await;
    let ada = member(&f, "ada@example.org", "Ada").await;
    let ben = member(&f, "ben@example.org", "Ben").await;
    multi(&f, "/community/join/", &ada, &[("handle", "ada"), ("display_name", "Ada")], None).await;
    multi(&f, "/community/join/", &ben, &[("handle", "ben"), ("display_name", "Ben")], None).await;
    let b = repo::profile_by_handle(&f.state.db, "ben").await.unwrap();

    // Ada starts a private group; Ben asks to join; Ada approves.
    let made = multi(
        &f,
        "/community/groups/new/",
        &ada,
        &[("name", "Secret <b>Club</b>"), ("privacy", "private"), ("tint", "pink")],
        None,
    )
    .await;
    assert!(made.location.contains("/community/groups/secret-b-club-b/"), "{}", made.location);
    let g = repo::group_by_slug(&f.state.db, "secret-b-club-b").await.unwrap();
    multi(&f, "/community/", &ada, &[("body", "Members only news"), ("group", &g.id)], None).await;
    let outside = page(&f, "/community/groups/secret-b-club-b/", Some(&ben)).await;
    assert!(outside.body.contains("This group is private") && !outside.body.contains("Members only news"));
    assert!(
        !page(&f, "/community/", None).await.body.contains("Members only news"),
        "private posts stay out of the main feed"
    );
    form(&f, "/community/groups/secret-b-club-b/join/", &ben, &[]).await;
    assert_eq!(repo::membership(&f.state.db, &g.id, &b.member_id).await.unwrap().status, "pending");
    // Ben cannot approve himself; Ada can.
    assert!(form(
        &f,
        &format!("/community/groups/secret-b-club-b/members/{}/", b.member_id),
        &ben,
        &[("action", "approve")]
    )
    .await
    .location
    .contains("error="));
    form(&f, &format!("/community/groups/secret-b-club-b/members/{}/", b.member_id), &ada, &[("action", "approve")])
        .await;
    assert!(page(&f, "/community/groups/secret-b-club-b/", Some(&ben)).await.body.contains("Members only news"));
    let gp =
        repo::feed(&f.state.db, &repo::Feed { group_id: Some(&g.id), limit: 1, ..Default::default() }).await.remove(0);
    assert_eq!(
        page(&f, &format!("/community/p/{}/", gp.id), None).await.status,
        StatusCode::NOT_FOUND,
        "a private group's post has no public address"
    );

    // Moderation: every post held; staff approve it.
    let cookie = f.session().await;
    post(
        &f.state,
        "/networks/settings/",
        &cookie,
        &[
            ("community_enabled", "1"),
            ("community_base_path", "community"),
            ("community_moderation", "all"),
            ("community_blocked_words", "darn"),
        ],
    )
    .await;
    assert!(
        multi(&f, "/community/", &ben, &[("body", "oh darn")], None).await.location.contains("error="),
        "a blocked word is refused"
    );
    assert!(multi(&f, "/community/", &ben, &[("body", "Please approve me")], None).await.location.contains("approves"));
    assert!(!page(&f, "/community/", None).await.body.contains("Please approve me"));
    assert!(
        page(&f, "/community/", Some(&ben)).await.body.contains("Awaiting approval"),
        "the author sees their own held post"
    );
    let held = repo::admin_posts(&f.state.db, Some("pending"), None, 10, 0).await.0.remove(0);
    assert!(get(&f.state, "/networks/activity/?status=pending", &cookie).await.body.contains("Please approve me"));
    post(&f.state, &format!("/networks/activity/{}/", held.id), &cookie, &[("action", "approve")]).await;
    assert!(page(&f, "/community/", None).await.body.contains("Please approve me"));

    // A report reaches staff; suspending closes it and stops posting.
    form(&f, &format!("/community/p/{}/report/", held.id), &ada, &[("reason", "Spammy")]).await;
    let reports = get(&f.state, "/moderation/?source=networks", &cookie).await;
    assert!(reports.body.contains("Spammy") && reports.body.contains("Please approve me"));
    post(&f.state, &format!("/networks/members/{}/", b.member_id), &cookie, &[("action", "suspend")]).await;
    assert!(multi(&f, "/community/", &ben, &[("body", "still here?")], None).await.location.contains("error="));
    // Removing someone takes their content with them.
    post(&f.state, &format!("/networks/members/{}/", b.member_id), &cookie, &[("action", "remove")]).await;
    assert!(repo::profile(&f.state.db, &b.member_id).await.is_none());
    assert!(repo::find_post(&f.state.db, &held.id).await.is_none());
    for uri in ["/networks/", "/networks/members/", "/networks/groups/", &format!("/networks/groups/{}/", g.id)] {
        assert_eq!(get(&f.state, uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }
}
