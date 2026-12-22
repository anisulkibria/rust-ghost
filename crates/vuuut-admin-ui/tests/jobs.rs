//! Tools → Jobs end to end, through the real admin and public routers:
//! staff screens are closed to everyone else (categories and settings to
//! all but Administrators); the board is off until switched on; the sample
//! loads; the board searches and a job page carries JobPosting data;
//! applications pass the trap, the timer, the CV check and the one-per-job
//! rule or are refused; a CV is stored privately and only downloaded by
//! staff, as an attachment; the pipeline moves a candidate; a job posted
//! from the site waits for review; alerts need confirming; and the board
//! can move to another address.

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
    let dir = std::env::temp_dir().join(format!("vuuut-jobs-test-{}", vuuut_core::ids::new_id()));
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
        ("title".into(), serde_json::json!("Jobs test")),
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

use vuuut_db::repos::jobs as repo;

async fn open_board(f: &Fixture) -> String {
    let cookie = f.session().await;
    let r = post(&f.state, "/jobs/sample/", &cookie, &[]).await;
    assert!(r.flash().contains("sample"), "{}", r.location);
    cookie
}

fn started_long_ago() -> String {
    (chrono::Utc::now().timestamp_millis() - 10_000).to_string()
}

#[tokio::test]
async fn staff_screens_are_closed_and_categories_and_settings_are_for_administrators() {
    let f = fixture().await;
    let author = f.author_session().await;
    let screens = [
        "/jobs/",
        "/jobs/listings/",
        "/jobs/listings/new/",
        "/jobs/applications/",
        "/jobs/applications/?view=board",
        "/jobs/companies/",
        "/jobs/companies/new/",
        "/jobs/alerts/",
        "/jobs/categories/",
        "/jobs/settings/",
    ];
    for uri in screens {
        let anon = admin(&f.state, "GET", uri, None, None, None).await;
        assert!(anon.status.is_redirection() || anon.status == StatusCode::FORBIDDEN, "{uri}: {}", anon.status);
        assert_ne!(get(&f.state, uri, &author).await.status, StatusCode::OK, "{uri} opened for an Author");
    }
    // Writes refuse strangers before their form is even read.
    let anon_post = admin(&f.state, "POST", "/jobs/listings/new/", None, Some(ORIGIN), Some(&[])).await;
    assert!(anon_post.status.is_redirection() || anon_post.status == StatusCode::FORBIDDEN, "{}", anon_post.status);
    assert_eq!(page(&f, "/jobs/", None).await.status, StatusCode::NOT_FOUND, "off by default");

    let cookie = open_board(&f).await;
    assert!(post(&f.state, "/jobs/sample/", &cookie, &[]).await.flash().contains("already"));
    for uri in screens {
        let r = get(&f.state, uri, &cookie).await;
        assert_eq!(r.status, StatusCode::OK, "{uri}");
    }
    let one = repo::by_slug(&f.state.db, "senior-rust-engineer").await.unwrap();
    let edit = get(&f.state, &format!("/jobs/listings/{}/", one.id), &cookie).await;
    assert_eq!(edit.status, StatusCode::OK);
    assert!(edit.body.contains("veditor-mount") && edit.body.contains("jobs-editor.js"));
    // A write from another site is refused.
    let forged = admin(
        &f.state,
        "POST",
        &format!("/jobs/listings/{}/state/", one.id),
        Some(&cookie),
        Some("https://elsewhere.example"),
        Some(&[("action", "close")]),
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
    assert!(repo::find(&f.state.db, &one.id).await.unwrap().is_published());
    // The hub card shows the state.
    // Jobs is an app since 2026-12-10: the Apps hub lists it.
    let hub = get(&f.state, "/apps/", &cookie).await;
    assert!(
        hub.body.contains("/vuuut/jobs/") && hub.body.contains("Job Boards &amp; Recruitment"),
        "the Apps hub lists the board"
    );
}

#[tokio::test]
async fn the_board_searches_and_a_job_page_carries_its_structured_data() {
    let f = fixture().await;
    let _cookie = open_board(&f).await;
    let board = page(&f, "/jobs/", None).await;
    assert_eq!(board.status, StatusCode::OK);
    assert!(board.body.contains("Senior Rust Engineer") && board.body.contains("Product Designer"));
    assert!(!board.body.contains("Café Shift Lead"), "a job waiting for review is not on the board");
    assert_eq!(board.headers.get("cache-control").and_then(|v| v.to_str().ok()), Some("private, no-store"));

    let remote = page(&f, "/jobs/?workplace=remote", None).await;
    assert!(remote.body.contains("Senior Rust Engineer") && !remote.body.contains("Frontend Engineer (React)"));
    let rust = page(&f, "/jobs/?q=rust", None).await;
    assert!(rust.body.contains("Senior Rust Engineer") && !rust.body.contains("Barista"));
    let cat = page(&f, "/jobs/category/design/", None).await;
    assert!(cat.body.contains("Product Designer") && !cat.body.contains("Senior Rust Engineer"));
    assert_eq!(page(&f, "/jobs/category/nope/", None).await.status, StatusCode::NOT_FOUND);
    // A forged filter is ignored, not echoed.
    let forged = page(&f, "/jobs/?type=%3Cscript%3E&sort=%27;drop", None).await;
    assert_eq!(forged.status, StatusCode::OK);
    assert!(!forged.body.contains("<script>alert") && !forged.body.contains("drop"));

    let job = page(&f, "/jobs/senior-rust-engineer/", None).await;
    assert_eq!(job.status, StatusCode::OK);
    assert!(job.body.contains(r#""@type":"JobPosting""#), "JobPosting JSON-LD");
    assert!(job.body.contains(r#""jobLocationType":"TELECOMMUTE""#));
    assert!(job.body.contains(r#""baseSalary""#) && job.body.contains(r#""unitText":"YEAR""#));
    assert!(job.body.contains("enctype=\"multipart/form-data\"") && job.body.contains("name=\"answer_1\""));
    let pending = repo::by_slug(&f.state.db, "cafe-shift-lead").await.unwrap();
    assert_eq!(page(&f, &format!("/jobs/{}/", pending.slug), None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(page(&f, "/jobs/companies/", None).await.status, StatusCode::OK);
    let company = page(&f, "/jobs/company/harbor-analytics/", None).await;
    assert!(company.body.contains("Senior Rust Engineer"));
    let rss = page(&f, "/jobs/feed/", None).await;
    assert!(rss.body.contains("<rss") && rss.body.contains("Senior Rust Engineer at Harbor Analytics"));
    // The filled barista job is listed, marked, and takes no applications.
    let barista = page(&f, "/jobs/barista/", None).await;
    assert!(barista.body.contains("This position has been filled.") && !barista.body.contains("id=\"apply\""));
}

#[tokio::test]
async fn applications_are_checked_stored_privately_and_moved_through_the_pipeline() {
    let f = fixture().await;
    let cookie = open_board(&f).await;
    let job = repo::by_slug(&f.state.db, "product-designer").await.unwrap();
    let uri = "/jobs/product-designer/apply/";
    let started = started_long_ago();
    let good = |extra: &[(&'static str, &'static str)]| {
        let mut v: Vec<(&str, &str)> = vec![
            ("name", "Ada Lovelace"),
            ("email", "ada@example.com"),
            ("answer_0", "https://ada.example.com/work"),
            ("cover_letter", "I'd love to."),
        ];
        v.extend_from_slice(extra);
        v
    };
    let pdf: &[u8] = b"%PDF-1.7\n1 0 obj<<>>endobj\ntrailer<<>>\n%%EOF";

    // Another site: refused outright.
    let (ct, body) = multipart(&[("name", "X")], None);
    let r = send(&f, "POST", uri, None, Some((ct, body)), &[("origin", "https://elsewhere.example")]).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    // The trap and the timer: thanked and dropped.
    let mut fields = good(&[("website", "spam")]);
    fields.push(("started", &started));
    assert!(multi(&f, uri, "", &fields, Some(("resume", "cv.pdf", pdf))).await.flash().contains("Thanks"));
    let now = chrono::Utc::now().timestamp_millis().to_string();
    let mut fields = good(&[]);
    fields.push(("started", &now));
    assert!(multi(&f, uri, "", &fields, Some(("resume", "cv.pdf", pdf))).await.flash().contains("Thanks"));
    assert_eq!(
        repo::find(&f.state.db, &job.id).await.unwrap().applications,
        2,
        "only the sample's own two applicants so far"
    );
    // A missing screening answer, and an HTML file dressed as a PDF.
    let fields: Vec<(&str, &str)> = vec![("name", "Ada"), ("email", "ada@example.com"), ("started", &started)];
    assert!(multi(&f, uri, "", &fields, None).await.flash().contains("Please answer"));
    let mut fields = good(&[]);
    fields.push(("started", &started));
    let r = multi(&f, uri, "", &fields, Some(("resume", "cv.pdf", b"<html><script>alert(1)</script></html>"))).await;
    assert!(r.flash().contains("PDF, Word"), "{}", r.location);
    // The real thing.
    let r = multi(&f, uri, "", &fields, Some(("resume", "../../Ada CV.pdf", pdf))).await;
    assert!(r.flash().contains("application has been sent"), "{}", r.location);
    assert_eq!(repo::find(&f.state.db, &job.id).await.unwrap().applications, 3);
    // Once per job per address.
    assert!(multi(&f, uri, "", &fields, Some(("resume", "cv.pdf", pdf))).await.flash().contains("already applied"));

    let (apps, _) = repo::browse_applications(
        &f.state.db,
        &repo::ApplicationQuery { job_id: Some(&job.id), q: Some("ada@example.com"), limit: 5, ..Default::default() },
    )
    .await;
    let app = apps.first().unwrap().clone();
    assert_eq!(app.resume_name, "ada-cv.pdf");
    assert!(vuuut_core::jobs::valid_resume_path(&app.resume_path));
    let stored = f.state.config.data_dir().join("job-resumes").join(&app.resume_path);
    assert_eq!(std::fs::read(&stored).unwrap(), pdf);
    // Nothing public serves it.
    assert_eq!(
        page(&f, &format!("/content/data/job-resumes/{}", app.resume_path), None).await.status,
        StatusCode::NOT_FOUND
    );

    // Staff read it, download the CV as an attachment, rate and move it.
    let detail = get(&f.state, &format!("/jobs/applications/{}/", app.id), &cookie).await;
    assert!(
        detail.body.contains("Ada Lovelace")
            && detail.body.contains("ada.example.com/work")
            && detail.body.contains("ada-cv.pdf")
    );
    let cv = get(&f.state, &format!("/jobs/applications/{}/resume/", app.id), &cookie).await;
    assert_eq!(cv.status, StatusCode::OK);
    assert_eq!(
        cv.headers.get("content-disposition").and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"ada-cv.pdf\"")
    );
    assert_eq!(cv.headers.get("x-content-type-options").and_then(|v| v.to_str().ok()), Some("nosniff"));
    let author = f.author_session().await;
    assert_ne!(get(&f.state, &format!("/jobs/applications/{}/resume/", app.id), &author).await.status, StatusCode::OK);

    post(
        &f.state,
        &format!("/jobs/applications/{}/", app.id),
        &cookie,
        &[("status", "shortlisted"), ("rating", "4"), ("note", "Strong")],
    )
    .await;
    let a = repo::find_application(&f.state.db, &app.id).await.unwrap();
    assert_eq!((a.status.as_str(), a.rating, a.note.as_str()), ("shortlisted", 4, "Strong"));
    // The board's move form returns to the board — and never anywhere else.
    let moved = post(
        &f.state,
        &format!("/jobs/applications/{}/stage/", app.id),
        &cookie,
        &[("status", "interview"), ("back", "/vuuut/jobs/applications/?view=board")],
    )
    .await;
    assert!(moved.location.starts_with("/vuuut/jobs/applications/?view=board"), "{}", moved.location);
    let evil = post(
        &f.state,
        &format!("/jobs/applications/{}/stage/", app.id),
        &cookie,
        &[("status", "interview"), ("back", "https://evil.example/")],
    )
    .await;
    assert!(evil.location.starts_with("/vuuut/jobs/applications/"), "{}", evil.location);
    assert_eq!(repo::find_application(&f.state.db, &app.id).await.unwrap().status, "interview");
    let board = get(&f.state, &format!("/jobs/applications/?view=board&job={}", job.id), &cookie).await;
    assert!(board.body.contains("jb-col-interview") && board.body.contains("Ada Lovelace"));

    let csv = get(&f.state, "/jobs/applications/export.csv", &cookie).await;
    assert!(csv.body.contains("Ada Lovelace"));
    // Deleting the application deletes the file.
    post(&f.state, &format!("/jobs/applications/{}/delete/", app.id), &cookie, &[]).await;
    assert!(!stored.exists());
}

#[tokio::test]
async fn a_job_posted_from_the_site_waits_for_review_and_approval_shows_its_company() {
    let f = fixture().await;
    let cookie = open_board(&f).await;
    let started = started_long_ago();
    let fields: &[(&str, &str)] = &[
        ("title", "Line Cook"),
        ("description", "Cook brunch for a busy neighbourhood café, five days a week, with a friendly team."),
        ("job_type", "full_time"),
        ("job_type", "part_time"),
        ("workplace", "onsite"),
        ("city", "Austin"),
        ("company_name", "Bluebonnet Kitchen"),
        ("your_name", "Rosa"),
        ("your_email", "rosa@example.com"),
        ("apply_method", "email"),
        ("featured", "1"),
        ("status", "published"),
        ("started", &started),
    ];
    let r = form(&f, "/jobs/post/", "", fields).await;
    assert!(r.flash().contains("reviewed"), "{}", r.location);
    let j = repo::by_slug(&f.state.db, "line-cook").await.unwrap();
    assert_eq!((j.status.as_str(), j.featured, j.apply_email.as_str()), ("pending", 0, "rosa@example.com"));
    assert_eq!(j.type_keys(), vec!["full_time", "part_time"]);
    let company = repo::find_company(&f.state.db, j.company_id.as_deref().unwrap()).await.unwrap();
    assert_eq!(company.status, "pending");
    assert_eq!(page(&f, "/jobs/line-cook/", None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(page(&f, "/jobs/company/bluebonnet-kitchen/", None).await.status, StatusCode::NOT_FOUND);

    let list = get(&f.state, "/jobs/listings/?status=pending", &cookie).await;
    assert!(list.body.contains("Line Cook") && list.body.contains("Approve"));
    post(&f.state, &format!("/jobs/listings/{}/state/", j.id), &cookie, &[("action", "approve")]).await;
    assert_eq!(page(&f, "/jobs/line-cook/", None).await.status, StatusCode::OK);
    assert_eq!(repo::find_company(&f.state.db, &company.id).await.unwrap().status, "active");

    // Staff only: posting off returns 404.
    post(
        &f.state,
        "/jobs/settings/",
        &cookie,
        &[("jobs_enabled", "1"), ("jobs_submissions", "off"), ("jobs_base_path", "jobs")],
    )
    .await;
    assert_eq!(page(&f, "/jobs/post/", None).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_alert_is_confirmed_by_a_button_not_by_following_the_link() {
    let f = fixture().await;
    let _cookie = open_board(&f).await;
    let started = started_long_ago();
    let r = form(
        &f,
        "/jobs/alerts/",
        "",
        &[("email", "Sam@Example.com"), ("keywords", "designer"), ("frequency", "weekly"), ("started", &started)],
    )
    .await;
    assert!(r.flash().contains("confirm"), "{}", r.location);
    let alert = repo::alerts(&f.state.db, 10).await.into_iter().find(|a| a.email == "sam@example.com").unwrap();
    assert_eq!((alert.status.as_str(), alert.frequency.as_str()), ("pending", "weekly"));
    // Following the emailed link only shows a button.
    let landing = page(&f, &format!("/jobs/alerts/confirm/{}/", alert.token), None).await;
    assert!(landing.body.contains("Confirm alert"));
    assert_eq!(repo::alert_by_token(&f.state.db, &alert.token).await.unwrap().status, "pending");
    let r = form(&f, &format!("/jobs/alerts/confirm/{}/", alert.token), "", &[]).await;
    assert!(r.flash().contains("confirmed"));
    assert_eq!(repo::alert_by_token(&f.state.db, &alert.token).await.unwrap().status, "active");
    // A new matching job is what the next digest would carry.
    let s = vuuut_api::jobs::settings(&f.state);
    let since = vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(30)));
    let matches = vuuut_api::jobs::alert_matches(
        &f.state,
        &s,
        &repo::alert_by_token(&f.state.db, &alert.token).await.unwrap(),
        &since,
    )
    .await;
    assert!(matches.iter().any(|j| j.slug == "product-designer"));
    assert!(matches.iter().all(|j| j.title.to_lowercase().contains("design")
        || j.summary.to_lowercase().contains("design")
        || j.skills.to_lowercase().contains("design")));
    // Unsubscribing, the same way.
    let r = form(&f, &format!("/jobs/alerts/unsubscribe/{}/", alert.token), "", &[]).await;
    assert!(r.flash().contains("unsubscribed"));
    assert!(repo::alert_by_token(&f.state.db, &alert.token).await.is_none());
}

#[tokio::test]
async fn the_board_moves_to_another_address() {
    let f = fixture().await;
    let cookie = open_board(&f).await;
    let r = post(
        &f.state,
        "/jobs/settings/",
        &cookie,
        &[
            ("jobs_enabled", "1"),
            ("jobs_base_path", "careers"),
            ("jobs_submissions", "review"),
            ("jobs_alerts", "1"),
            ("jobs_applications", "1"),
            ("jobs_resume", "required"),
            ("jobs_show_salary", "1"),
        ],
    )
    .await;
    assert!(r.flash().contains("saved"), "{}", r.location);
    let moved = page(&f, "/careers/senior-rust-engineer/", None).await;
    assert_eq!(moved.status, StatusCode::OK);
    assert!(moved.body.contains("/careers/senior-rust-engineer/apply/") && moved.body.contains("required"));
    let old = page(&f, "/jobs/senior-rust-engineer/", None).await;
    assert_eq!((old.status, old.location.as_str()), (StatusCode::PERMANENT_REDIRECT, "/careers/senior-rust-engineer/"));
    // Not onto another tool's address.
    let r = post(&f.state, "/jobs/settings/", &cookie, &[("jobs_enabled", "1"), ("jobs_base_path", "shop")]).await;
    assert!(r.flash().contains("available address"));
}
