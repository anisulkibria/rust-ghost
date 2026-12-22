//! Apps → Docs & Updates end to end, through the real admin and public
//! routers: staff screens are closed to everyone else (spaces, imports and
//! settings to all but Administrators); nothing answers while the app is off;
//! the sample loads; a space's pages, search, Markdown and feed; a draft, a
//! hidden space and a members' space give nothing away; "Was this helpful?"
//! counts once and refuses other sites; arranging, bulk actions and moving a
//! space; and a folder of Markdown goes in, comes out and goes in again
//! without losing what readers did.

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

/// A content folder of this test's own.
fn content_dir() -> String {
    let dir = std::env::temp_dir().join(format!("vuuut-docs-test-{}", vuuut_core::ids::new_id()));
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
        ("title".into(), serde_json::json!("Docs test")),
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

use vuuut_core::docs as rules;
use vuuut_db::repos::docs as repo;

async fn page(f: &Fixture, uri: &str) -> Reply {
    site(&f.state, "GET", uri, &[], None).await
}

async fn seeded() -> Fixture {
    let f = fixture().await;
    let made = vuuut_admin_ui::docs::seed_sample_docs(&f.state.db, &f.state.settings).await.unwrap();
    assert!(made >= 18, "{made}");
    f
}

async fn space(f: &Fixture, path: &str) -> rules::Space {
    repo::spaces(&f.state.db).await.into_iter().find(|s| s.path == path).unwrap()
}

/// A space's form, as the Spaces screen posts it.
fn space_form<'a>(s: &'a rules::Space, path: &'a str, access: &'a str, visible: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("id", &s.id),
        ("name", &s.name),
        ("path", path),
        ("kind", &s.kind),
        ("access", access),
        ("visible", visible),
        ("intro", "An introduction."),
    ]
}

#[tokio::test]
async fn only_staff_and_only_from_the_admin() {
    let f = fixture().await;
    let owner = f.session().await;
    let author = f.author_session().await;
    for uri in [
        "/docs/",
        "/docs/documentation/",
        "/docs/helpdesk/new/",
        "/docs/feedback/",
        "/docs/spaces/",
        "/docs/settings/",
        "/docs/spaces/import/export.zip",
    ] {
        let none = admin(&f.state, "GET", uri, None, None, None).await;
        assert_ne!(none.status, StatusCode::OK, "{uri} without a session");
        let low = get(&f.state, uri, &author).await;
        assert_ne!(low.status, StatusCode::OK, "{uri} as an author");
    }
    let s = space_of(&f, &owner).await;
    let place = format!("{}:", s.id);
    let form: &[(&str, &str)] = &[("title", "X"), ("place", &place), ("status", "published")];
    let foreign =
        admin(&f.state, "POST", "/docs/documentation/new/", Some(&owner), Some("https://evil.test"), Some(form)).await;
    assert_eq!(foreign.status, StatusCode::FORBIDDEN);
    post(&f.state, "/docs/documentation/new/", &author, form).await;
    assert!(repo::articles(&f.state.db, None).await.is_empty());
}

/// The first documentation space, made by opening the app.
async fn space_of(f: &Fixture, cookie: &str) -> rules::Space {
    assert_eq!(get(&f.state, "/docs/", cookie).await.status, StatusCode::OK);
    space(f, "docs").await
}

#[tokio::test]
async fn a_new_site_has_one_space_of_each_kind_and_shows_none_until_it_is_switched_on() {
    let f = fixture().await;
    let cookie = f.session().await;
    let s = space_of(&f, &cookie).await;
    let kinds: Vec<(String, String)> = repo::spaces(&f.state.db).await.into_iter().map(|s| (s.name, s.path)).collect();
    let want = [("Documentation", "docs"), ("Helpdesk", "helpdesk"), ("Updates", "updates")];
    assert_eq!(kinds, want.map(|(a, b)| (a.to_string(), b.to_string())));

    let place = format!("{}:", s.id);
    let made = post(
        &f.state,
        "/docs/documentation/new/",
        &cookie,
        &[("title", "Menus & more"), ("place", &place), ("status", "published"), ("summary", "Two menus.")],
    )
    .await;
    assert_eq!(made.flash(), "Published.", "{}", made.body);
    assert_eq!(page(&f, "/docs/menus-more/").await.status, StatusCode::NOT_FOUND);
    post(&f.state, "/docs/active/", &cookie, &[("on", "1")]).await;
    let r = page(&f, "/docs/menus-more/").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("Menus &amp; more") && r.body.contains("dh-doc"));
    // Without its slash it moves to the one address.
    assert_eq!(page(&f, "/docs/menus-more").await.location, "/docs/menus-more/");
    // The editor opens what was made, and an empty title is refused.
    let id = repo::articles(&f.state.db, None).await[0].id.clone();
    let edit = get(&f.state, &format!("/docs/documentation/{id}/"), &cookie).await;
    assert!(edit.body.contains("veditor-mount") && edit.body.contains(r#"id="dh-article""#));
    let bad =
        post(&f.state, &format!("/docs/documentation/{id}/"), &cookie, &[("title", " "), ("place", &place)]).await;
    assert!(bad.location.contains("error="), "{}", bad.location);
}

#[tokio::test]
async fn the_sample_draws_every_public_page() {
    let f = seeded().await;
    let home = page(&f, "/docs/").await;
    assert_eq!(home.status, StatusCode::OK);
    for bit in ["Getting started", "Planning work", "/docs/your-first-project/", "data-dh-search"] {
        assert!(home.body.contains(bit), "{bit}");
    }
    let one = page(&f, "/docs/your-first-project/").await;
    // Beside its contents, with what is on it, what comes next, and a link
    // between two files that became a link between two pages.
    for bit in ["dh-side", r##"href="#make-the-project""##, "dh-next", "Was this helpful?", "<table"] {
        assert!(one.body.contains(bit), "{bit}");
    }
    assert!(page(&f, "/docs/what-orchard-is/").await.body.contains(r#"href="/docs/your-first-project/""#));
    let help = page(&f, "/helpdesk/invoices/").await;
    assert!(help.body.contains("Related answers") && help.body.contains("mailto:help@example.com"));

    let log = page(&f, "/updates/").await;
    let (a, b) = (log.body.find("week view").unwrap(), log.body.find("Guests are free").unwrap());
    assert!(a < b, "newest first");
    assert!(log.body.contains("dh-l-security"));
    let fixed = page(&f, "/updates/?label=fixed").await;
    assert!(fixed.body.contains("week view") && !fixed.body.contains("Guests are free"));
    assert_eq!(page(&f, "/updates/?label=nonsense").await.status, StatusCode::NOT_FOUND);
    assert_eq!(page(&f, "/updates/?page=9").await.status, StatusCode::NOT_FOUND);
    let rss = page(&f, "/updates/rss/").await;
    assert!(rss.body.contains("<rss") && rss.body.contains("<category>Security</category>"));
    assert_eq!(page(&f, "/docs/rss/").await.status, StatusCode::NOT_FOUND);

    // Markdown for tools that read it, the sitemap, and the site's own index.
    let md = page(&f, "/docs/repeating-tasks.md").await;
    assert!(md.headers["content-type"].to_str().unwrap().starts_with("text/markdown"));
    assert!(md.body.starts_with("# Repeating tasks") && md.body.contains("**Repeat**"), "{}", md.body);
    assert!(page(&f, "/sitemap.xml").await.body.contains("sitemap-docs.xml"));
    assert!(page(&f, "/sitemap-docs.xml").await.body.contains("https://example.test/docs/repeating-tasks/"));
    assert!(page(&f, "/llms.txt").await.body.contains("/helpdesk/invoices.md"));

    let cookie = f.session().await;
    for uri in [
        "/docs/",
        "/docs/documentation/",
        "/docs/helpdesk/",
        "/docs/updates/",
        "/docs/feedback/",
        "/docs/searches/",
        "/docs/spaces/",
        "/docs/spaces/?new=help",
        "/docs/spaces/import/",
        "/docs/settings/",
    ] {
        let r = get(&f.state, uri, &cookie).await;
        assert_eq!(r.status, StatusCode::OK, "{uri}");
        assert!(r.body.contains("Docs &amp; Updates"), "{uri} has its bar");
    }
    // A second load adds nothing.
    assert_eq!(vuuut_admin_ui::docs::seed_sample_docs(&f.state.db, &f.state.settings).await.unwrap(), 0);
}

#[tokio::test]
async fn search_answers_on_the_page_and_in_the_box_and_is_kept() {
    let f = seeded().await;
    let r = page(&f, "/docs/?q=outlook").await;
    assert!(r.body.contains("One page matches") && r.body.contains("/docs/calendar-feed/"), "{}", r.body);
    let j = page(&f, "/docs/search.json?q=repea").await;
    let v: serde_json::Value = serde_json::from_str(&j.body).unwrap();
    assert_eq!(v["results"][0]["url"], "/docs/repeating-tasks/");
    // Another space's pages are not in it, and nothing typed is markup.
    assert!(!page(&f, "/docs/?q=invoices").await.body.contains("/helpdesk/invoices/"));
    let odd = page(&f, "/docs/?q=%3Cscript%3Ealert(1)").await;
    assert!(!odd.body.contains("<script>alert(1)"));

    let kept = repo::searched(&f.state.db, 1).await;
    assert!(kept.iter().any(|s| s.query == "outlook" && s.results == 1), "{kept:?}");
    assert!(!kept.iter().any(|s| s.query == "repea"), "typing is not a search");
    let cookie = f.session().await;
    post(&f.state, "/docs/settings/", &cookie, &[("docs_enabled", "1")]).await;
    page(&f, "/docs/?q=reminders").await;
    assert!(!repo::searched(&f.state.db, 1).await.iter().any(|s| s.query == "reminders"));
}

#[tokio::test]
async fn drafts_hidden_and_members_spaces_give_nothing_away() {
    let f = seeded().await;
    let cookie = f.session().await;
    let docs = space(&f, "docs").await;
    let a = repo::by_slug(&f.state.db, &docs.id, "api").await.unwrap();
    repo::set_published(&f.state.db, &a.id, false).await.unwrap();
    for uri in ["/docs/api/", "/docs/api.md"] {
        assert_eq!(page(&f, uri).await.status, StatusCode::NOT_FOUND, "{uri}");
    }
    assert!(!page(&f, "/docs/").await.body.contains("/docs/api/"));

    let saved = post(&f.state, "/docs/spaces/", &cookie, &space_form(&docs, "docs", "members", "1")).await;
    assert!(saved.flash().contains("is saved"), "{}", saved.flash());
    for uri in ["/docs/", "/docs/repeating-tasks/", "/docs/?q=repeat"] {
        let r = page(&f, uri).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{uri}");
        assert!(r.body.contains("#/portal/signin") && !r.body.contains("Repeating tasks"), "{uri}");
    }
    assert_eq!(page(&f, "/docs/search.json?q=repeat").await.status, StatusCode::FORBIDDEN);
    assert_eq!(page(&f, "/docs/repeating-tasks.md").await.status, StatusCode::NOT_FOUND);
    for uri in ["/sitemap-docs.xml", "/llms.txt"] {
        assert!(!page(&f, uri).await.body.contains("repeating-tasks"), "{uri}");
    }
    let m = member(&f, "reader@example.test", "Reader").await;
    let r = site(&f.state, "GET", "/docs/repeating-tasks/", &[("cookie", &m)], None).await;
    assert!(r.status == StatusCode::OK && r.body.contains("Repeating tasks"));

    post(&f.state, "/docs/spaces/", &cookie, &space_form(&docs, "docs", "public", "")).await;
    assert_eq!(page(&f, "/docs/").await.status, StatusCode::NOT_FOUND);
    assert_eq!(page(&f, "/helpdesk/").await.status, StatusCode::OK);
}

#[tokio::test]
async fn a_reader_is_counted_once_and_can_write() {
    let f = seeded().await;
    let docs = space(&f, "docs").await;
    let before = repo::by_slug(&f.state.db, &docs.id, "api").await.unwrap();
    let to = "/docs/api/feedback/";
    let foreign = site(&f.state, "POST", to, &[("origin", "https://evil.test")], Some(&[("helpful", "yes")])).await;
    assert_eq!(foreign.status, StatusCode::FORBIDDEN);
    assert_eq!(site(&f.state, "POST", to, SITE, Some(&[])).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        site(&f.state, "POST", "/updates/guests-free/feedback/", SITE, Some(&[("helpful", "no")])).await.status,
        StatusCode::NOT_FOUND
    );
    // The answer, then the words after it.
    let r = site(&f.state, "POST", to, SITE, Some(&[("helpful", "no")])).await;
    assert_eq!(r.location, "/docs/api/?thanks=1#feedback");
    let words =
        [("helpful", "no"), ("counted", "1"), ("comment", "<b>Which</b> version?"), ("email", "not an address")];
    site(&f.state, "POST", to, SITE, Some(&words)).await;
    let trap = [("helpful", "no"), ("comment", "Buy this"), ("website", "https://spam.test")];
    site(&f.state, "POST", to, SITE, Some(&trap)).await;
    for _ in 0..4 {
        site(&f.state, "POST", to, SITE, Some(&[("helpful", "no")])).await;
    }
    let after = repo::by_slug(&f.state.db, &docs.id, "api").await.unwrap();
    assert!(after.unhelpful - before.unhelpful <= 2, "{} more", after.unhelpful - before.unhelpful);
    let new = repo::feedback(&f.state.db, "new").await;
    let mine: Vec<_> = new.iter().filter(|x| x.article_id == after.id).collect();
    assert_eq!(mine.len(), 1);
    assert!(mine[0].comment.contains("Which") && mine[0].email.is_empty());
    let cookie = f.session().await;
    let list = get(&f.state, "/docs/feedback/", &cookie).await;
    assert!(!list.body.contains("<b>Which</b>"));
    post(&f.state, &format!("/docs/feedback/{}/", mine[0].id), &cookie, &[("action", "done")]).await;
    assert!(!repo::feedback(&f.state.db, "new").await.iter().any(|x| x.id == mine[0].id));
}

#[tokio::test]
async fn pages_are_arranged_moved_and_removed_together() {
    let f = seeded().await;
    let cookie = f.session().await;
    let docs = space(&f, "docs").await;
    let help = space(&f, "helpdesk").await;
    let sections = repo::sections(&f.state.db, Some(&docs.id)).await;
    let id = |slug: &'static str| {
        let (db, s) = (f.state.db.clone(), docs.id.clone());
        async move { repo::by_slug(&db, &s, slug).await.unwrap().id }
    };
    let (api, first) = (id("api").await, id("what-orchard-is").await);
    // The last section first, the API page in it alone; a page of another
    // space in the list goes nowhere.
    let alien = repo::articles(&f.state.db, Some(&help.id)).await[0].clone();
    let order = serde_json::json!({ "space": docs.id, "sections": [
        { "id": "", "articles": [first] },
        { "id": sections[2].id, "articles": [api, alien.id] },
        { "id": sections[0].id, "articles": [] }, { "id": sections[1].id, "articles": [] },
    ]});
    let req = Request::builder()
        .method("POST")
        .uri("/docs/documentation/order/")
        .header("host", HOST)
        .header("cookie", &cookie)
        .header("origin", ORIGIN)
        .header("content-type", "application/json")
        .body(Body::from(order.to_string()))
        .unwrap();
    let app = vuuut_admin_ui::admin_ui_router(f.state.clone()).with_state(f.state.clone());
    assert_eq!(app.oneshot(req).await.unwrap().status(), StatusCode::OK);
    assert_eq!(repo::sections(&f.state.db, Some(&docs.id)).await[0].id, sections[2].id);
    assert_eq!(repo::find(&f.state.db, &first).await.unwrap().section_id, "");
    assert_eq!(repo::find(&f.state.db, &alien.id).await.unwrap().section_id, alien.section_id);

    let bulk = |action: &'static str, to: String| {
        let (f, cookie, api, first, docs) = (&f, &cookie, &api, &first, &docs);
        async move {
            post(
                &f.state,
                "/docs/documentation/bulk/",
                cookie,
                &[("space", &docs.id), ("id", api), ("id", first), ("section_id", &to), ("action", action)],
            )
            .await
        }
    };
    assert_eq!(bulk("move", sections[1].id.clone()).await.flash(), "Moved 2 pages.");
    assert_eq!(repo::find(&f.state.db, &api).await.unwrap().section_id, sections[1].id);
    assert_eq!(bulk("draft", String::new()).await.flash(), "Made drafts of 2 pages.");
    assert_eq!(page(&f, "/docs/api/").await.status, StatusCode::NOT_FOUND);
    assert_eq!(bulk("delete", String::new()).await.flash(), "Deleted 2 pages.");
    assert!(repo::find(&f.state.db, &api).await.is_none());

    // Deleting a section keeps its pages.
    let n = repo::articles(&f.state.db, Some(&docs.id)).await.len();
    post(&f.state, &format!("/docs/documentation/sections/{}/delete/", sections[1].id), &cookie, &[]).await;
    assert_eq!(repo::articles(&f.state.db, Some(&docs.id)).await.len(), n);
    assert!(page(&f, "/docs/").await.body.contains("Repeating tasks"));
}

#[tokio::test]
async fn a_space_moves_to_a_free_address_only() {
    let f = seeded().await;
    let cookie = f.session().await;
    let docs = space(&f, "docs").await;
    for (path, why) in [("shop", "taken"), ("helpdesk", "already has"), ("vuuut/x", "taken")] {
        let r = post(&f.state, "/docs/spaces/", &cookie, &space_form(&docs, path, "public", "1")).await;
        assert!(r.flash().contains(why), "{path}: {}", r.flash());
    }
    post(&f.state, "/docs/spaces/", &cookie, &space_form(&docs, "help/orchard", "public", "1")).await;
    assert_eq!(page(&f, "/help/orchard/repeating-tasks/").await.status, StatusCode::OK);
    assert_eq!(page(&f, "/docs/repeating-tasks/").await.status, StatusCode::NOT_FOUND);
    post(&f.state, &format!("/docs/spaces/{}/delete/", docs.id), &cookie, &[]).await;
    assert_eq!(repo::spaces(&f.state.db).await.len(), 2);
    assert!(repo::articles(&f.state.db, Some(&docs.id)).await.is_empty());
}

#[tokio::test]
async fn markdown_goes_out_and_in_again_without_losing_readers() {
    let f = seeded().await;
    let cookie = f.session().await;
    let docs = space(&f, "docs").await;
    let zip = get(&f.state, &format!("/docs/spaces/import/export.zip?space={}", docs.id), &cookie).await;
    assert_eq!(zip.headers["content-type"], "application/zip");
    let files = vuuut_api::docs::export(&f.state.db, &docs).await;
    let import = rules::read_import(&files, |s| docs.link(&format!("{s}/"))).unwrap();
    let same = vuuut_api::docs::import(&f.state.db, &docs, &import, true).await.unwrap();
    assert_eq!((same.added, same.updated, same.removed, same.unchanged), (0, 0, 0, import.articles.len()));

    // One file, changed, through the form: the rest stays, and so do the
    // views of the page it updates.
    let before = repo::by_slug(&f.state.db, &docs.id, "repeating-tasks").await.unwrap();
    let upload = |name: &'static str, text: &'static str, prune: &'static str| {
        let (f, cookie, docs) = (&f, &cookie, &docs);
        async move {
            let (ct, body) =
                multipart(&[("space", &docs.id), ("prune", prune)], Some(("files", name, text.as_bytes())));
            let req = Request::builder()
                .method("POST")
                .uri("/docs/spaces/import/")
                .header("host", HOST)
                .header("cookie", cookie)
                .header("origin", ORIGIN)
                .header("content-type", ct)
                .body(Body::from(body))
                .unwrap();
            let app = vuuut_admin_ui::admin_ui_router(f.state.clone()).with_state(f.state.clone());
            app.oneshot(req).await.unwrap().headers()["location"].to_str().unwrap().to_string()
        }
    };
    assert!(upload("notes.txt", "x", "").await.contains("error="));
    assert!(upload("broken.zip", "x", "").await.contains("error="));
    let r = upload("repeating-tasks.md", "# Tasks that repeat\n\nNew words.", "").await;
    assert!(r.contains("1+updated"), "{r}");
    let after = repo::by_slug(&f.state.db, &docs.id, "repeating-tasks").await.unwrap();
    assert_eq!(
        (after.id.as_str(), after.views, after.title.as_str()),
        (before.id.as_str(), before.views, "Tasks that repeat")
    );
    assert!(after.content_html.0.contains("New words."));
    assert_eq!(repo::articles(&f.state.db, Some(&docs.id)).await.len(), import.articles.len());
    let r = upload("only.md", "Just this.", "1").await;
    assert!(r.contains("deleted"), "{r}");
    assert_eq!(repo::articles(&f.state.db, Some(&docs.id)).await.len(), 1);
}
