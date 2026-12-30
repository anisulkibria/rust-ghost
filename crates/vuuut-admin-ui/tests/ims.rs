//! Apps → Institute Management System end to end, through the real admin
//! and public routers: closed to authors; the sample school loads; every
//! admin screen opens; a register, marks, an invoice and a payment save;
//! the website is off until switched on, then every page renders; an
//! application, its status, the results lookup and the portal work.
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

/// A content folder of this test's own, so nothing lands in the real one.
fn content_dir() -> String {
    let dir = std::env::temp_dir().join(format!("vuuut-ims-test-{}", vuuut_core::ids::new_id()));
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
        ("title".into(), serde_json::json!("IMS test")),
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

async fn sample(f: &Fixture) -> String {
    let cookie = f.session().await;
    let r = post(&f.state, "/ims/sample/", &cookie, &[("kind", "school")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert!(r.flash().contains("100 students"), "{}", r.flash());
    cookie
}

async fn one(f: &Fixture, sql: &str) -> String {
    sqlx::query_scalar::<_, String>(sql).fetch_one(&f.state.db).await.unwrap()
}

#[tokio::test]
async fn authors_cannot_open_the_institute() {
    let f = fixture().await;
    let author = f.author_session().await;
    let r = get(&f.state, "/ims/", &author).await;
    assert_ne!(r.status, StatusCode::OK);
    let r = post(&f.state, "/ims/sample/", &author, &[("kind", "school")]).await;
    assert_ne!(r.status, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn every_admin_screen_opens_on_the_sample_school() {
    let f = fixture().await;
    let cookie = sample(&f).await;
    let student = one(&f, "SELECT id FROM ims_students ORDER BY admission_no LIMIT 1").await;
    let staff = one(&f, "SELECT id FROM people_roles WHERE app = 'ims' LIMIT 1").await;
    let program = one(&f, "SELECT id FROM ims_programs LIMIT 1").await;
    let dept = one(&f, "SELECT id FROM ims_departments LIMIT 1").await;
    let section = one(&f, "SELECT id FROM ims_sections LIMIT 1").await;
    let exam = one(&f, "SELECT id FROM ims_exams WHERE published = 1 LIMIT 1").await;
    let invoice = one(&f, "SELECT id FROM ims_invoices LIMIT 1").await;
    let payment = one(&f, "SELECT id FROM ims_payments LIMIT 1").await;
    let application = one(&f, "SELECT id FROM ims_applications LIMIT 1").await;
    let pages = [
        "/ims/".to_string(),
        "/ims/admissions/".into(),
        format!("/ims/admissions/{application}/"),
        "/ims/students/".into(),
        "/ims/students/new/".into(),
        format!("/ims/students/{student}/"),
        format!("/ims/students/{student}/edit/"),
        format!("/ims/students/{student}/report/{exam}/"),
        format!("/ims/students/id-cards/?ids={student}"),
        "/ims/staff/".into(),
        "/ims/staff/new/".into(),
        format!("/ims/staff/{staff}/"),
        "/ims/academics/".into(),
        format!("/ims/academics/programs/{program}/"),
        format!("/ims/academics/departments/{dept}/"),
        "/ims/academics/programs/new/".into(),
        format!("/ims/timetable/?section={section}"),
        format!("/ims/timetable/print/?section={section}"),
        "/ims/attendance/".into(),
        format!("/ims/attendance/?section={section}"),
        format!("/ims/attendance/sheet/?section={section}"),
        "/ims/exams/".into(),
        format!("/ims/exams/{exam}/"),
        format!("/ims/exams/{exam}/?section={section}&view=results"),
        "/ims/fees/".into(),
        "/ims/fees/invoices/?overdue=1".into(),
        "/ims/fees/payments/".into(),
        "/ims/fees/plans/".into(),
        "/ims/fees/invoices/new/".into(),
        "/ims/fees/invoices/bulk/".into(),
        format!("/ims/fees/invoices/{invoice}/"),
        format!("/ims/fees/invoices/{invoice}/print/"),
        format!("/ims/fees/payments/{payment}/receipt/"),
        "/ims/settings/".into(),
    ];
    for p in &pages {
        let r = get(&f.state, p, &cookie).await;
        assert_eq!(r.status, StatusCode::OK, "{p}: {}", &r.body[..r.body.len().min(400)]);
    }
    // The academic calendar is a calendar in Tools → Calendars (0079), shown
    // and edited inside the app.
    let cal = get(&f.state, "/ims/calendar/", &cookie).await;
    assert_eq!(cal.status, StatusCode::OK);
    assert!(cal.body.contains(r#"class="app-nav""#) && !cal.body.contains("/vuuut/calendars/"));
    for p in [
        "/ims/students/export.csv",
        "/ims/staff/export.csv",
        "/ims/admissions/export.csv",
        "/ims/fees/invoices/export.csv",
    ] {
        let r = get(&f.state, p, &cookie).await;
        assert_eq!(r.status, StatusCode::OK, "{p}");
        assert!(r.headers.get("content-disposition").is_some(), "{p}");
    }
    let r = get(&f.state, &format!("/ims/students/{student}/"), &cookie).await;
    assert!(r.body.contains("Half-yearly Examination"), "the report card is on the profile");
}

#[tokio::test]
async fn registers_marks_and_fees_save() {
    let f = fixture().await;
    let cookie = sample(&f).await;
    let section = one(&f, "SELECT id FROM ims_sections LIMIT 1").await;
    let student =
        one(&f, &format!("SELECT id FROM ims_students WHERE section_id = '{section}' ORDER BY roll_no LIMIT 1")).await;

    // a register for today, one absent
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let key = format!("m_{student}");
    let r =
        post(&f.state, "/ims/attendance/", &cookie, &[("section", &section), ("day", &today), (&key, "absent")]).await;
    assert!(r.flash().contains("1 absent"), "{}", r.flash());

    // a period that clashes with the timetable is refused
    let r = post(
        &f.state,
        "/ims/timetable/add/",
        &cookie,
        &[("section", &section), ("day", "1"), ("starts", "09:10"), ("ends", "09:30")],
    )
    .await;
    assert!(r.flash().contains("clashes"), "{}", r.flash());

    // marks: a score over the maximum is refused, a good one saves
    let exam = one(&f, "SELECT id FROM ims_exams WHERE published = 0 LIMIT 1").await;
    let subject = one(&f, "SELECT id FROM ims_subjects LIMIT 1").await;
    let sk = format!("s_{student}");
    let r = post(
        &f.state,
        &format!("/ims/exams/{exam}/marks/"),
        &cookie,
        &[("section", &section), ("subject", &subject), (&sk, "180")],
    )
    .await;
    assert!(r.flash().contains("must be a number"), "{}", r.flash());
    let r = post(
        &f.state,
        &format!("/ims/exams/{exam}/marks/"),
        &cookie,
        &[("section", &section), ("subject", &subject), (&sk, "77.5")],
    )
    .await;
    assert!(r.flash().contains("Saved 1 mark"), "{}", r.flash());

    // an invoice, paid in two parts
    let no = one(&f, &format!("SELECT admission_no FROM ims_students WHERE id = '{student}'")).await;
    let r = post(
        &f.state,
        "/ims/fees/invoices/new/",
        &cookie,
        &[("admission_no", &no), ("title", "Lab fee"), ("amount", "500"), ("issued_on", &today), ("due_on", &today)],
    )
    .await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    let invoice = one(&f, "SELECT id FROM ims_invoices WHERE title = 'Lab fee'").await;
    let r = post(
        &f.state,
        &format!("/ims/fees/invoices/{invoice}/pay/"),
        &cookie,
        &[("amount", "600"), ("method", "cash"), ("paid_on", &today)],
    )
    .await;
    assert!(r.flash().contains("more than the balance"), "{}", r.flash());
    post(
        &f.state,
        &format!("/ims/fees/invoices/{invoice}/pay/"),
        &cookie,
        &[("amount", "200"), ("method", "cash"), ("paid_on", &today)],
    )
    .await;
    assert_eq!(one(&f, &format!("SELECT status FROM ims_invoices WHERE id = '{invoice}'")).await, "partial");
    post(
        &f.state,
        &format!("/ims/fees/invoices/{invoice}/pay/"),
        &cookie,
        &[("amount", "300"), ("method", "bank"), ("paid_on", &today)],
    )
    .await;
    assert_eq!(one(&f, &format!("SELECT status FROM ims_invoices WHERE id = '{invoice}'")).await, "paid");

    // moving the whole section up a class
    let to = one(&f, &format!("SELECT id FROM ims_sections WHERE id <> '{section}' LIMIT 1")).await;
    let r = post(&f.state, "/ims/students/bulk/", &cookie, &[("ids", &student), ("to_section", &to)]).await;
    assert!(r.flash().contains("Updated 1"), "{}", r.flash());
    assert_eq!(one(&f, &format!("SELECT section_id FROM ims_students WHERE id = '{student}'")).await, to);
}

#[tokio::test]
async fn the_website_admissions_results_and_portal() {
    let f = fixture().await;
    let off = site(&f.state, "GET", "/institute/", &[], None).await;
    assert_eq!(off.status, StatusCode::NOT_FOUND, "off until switched on");
    sample(&f).await;
    for p in [
        "/institute/",
        "/programs/",
        "/programs/grade-6/",
        "/departments/",
        "/faculty/",
        "/calendar/",
        "/admissions/",
        "/admissions/status/",
        "/results/",
        "/portal/",
    ] {
        let r = site(&f.state, "GET", p, &[], None).await;
        assert_eq!(r.status, StatusCode::OK, "{p}");
        assert!(r.body.contains(r#"class="vi""#), "{p}");
    }
    for (old, now) in [
        ("/institute/admissions/", "/admissions/"),
        ("/institute/admissions/status/", "/admissions/status/"),
        ("/institute/programs/grade-6/", "/programs/grade-6/"),
        ("/institute/faculty/", "/faculty/"),
    ] {
        assert_eq!(site(&f.state, "GET", old, &[], None).await.location, now, "{old}");
    }
    // IMS notices moved to Tools → Notice board: the old address redirects.
    let old = site(&f.state, "GET", "/institute/notices/", &[], None).await;
    assert!(old.status.is_redirection(), "{}", old.status);
    let home = site(&f.state, "GET", "/institute/", &[], None).await;
    assert!(home.body.contains("Greenfield Model School"));
    assert!(home.body.contains(r#"href="/admissions/""#) && !home.body.contains("/institute/admissions/"));
    assert!(!home.body.contains("Staff meeting"), "staff notices stay off the site");

    // apply: too fast is quietly dropped; a real one gets a reference
    let program = one(&f, "SELECT id FROM ims_programs LIMIT 1").await;
    let now = chrono::Utc::now().timestamp_millis();
    let fast = now.to_string();
    let form = |started: &str| {
        vec![
            ("program", program.clone()),
            ("name", "Test Child".into()),
            ("email", "parent@example.com".into()),
            ("dob", "2014-04-02".into()),
            ("guardian_name", "Pat Parent".into()),
            ("guardian_phone", "01711000000".into()),
            ("started", started.to_string()),
            ("website", String::new()),
        ]
    };
    let owned = form(&fast);
    let pairs: Vec<(&str, &str)> = owned.iter().map(|(k, v)| (*k, v.as_str())).collect();
    site(&f.state, "POST", "/admissions/", SITE, Some(&pairs)).await;
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM ims_applications WHERE email = 'parent@example.com'")
            .fetch_one(&f.state.db)
            .await
            .unwrap(),
        0
    );
    let slow = (now - 10_000).to_string();
    let owned = form(&slow);
    let pairs: Vec<(&str, &str)> = owned.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let r = site(&f.state, "POST", "/admissions/", SITE, Some(&pairs)).await;
    assert!(r.location.contains("APP-"), "{}", r.location);
    let reference = one(&f, "SELECT ref FROM ims_applications WHERE email = 'parent@example.com'").await;
    let r = site(
        &f.state,
        "POST",
        "/admissions/status/",
        SITE,
        Some(&[("ref", &reference), ("email", "PARENT@example.com")]),
    )
    .await;
    assert!(r.body.contains("Received"), "{}", r.body);

    // results: the right date of birth shows them, a wrong one does not
    let (no, dob): (String, String) =
        sqlx::query_as("SELECT admission_no, dob FROM ims_students ORDER BY admission_no LIMIT 1")
            .fetch_one(&f.state.db)
            .await
            .unwrap();
    let r = site(&f.state, "POST", "/results/", SITE, Some(&[("admission_no", &no), ("dob", &dob)])).await;
    assert!(r.body.contains("Half-yearly Examination"));
    let r = site(&f.state, "POST", "/results/", SITE, Some(&[("admission_no", &no), ("dob", "1990-01-01")])).await;
    assert!(r.location.contains("error="));

    // the portal: a guardian sees their child, a stranger sees no record
    let guardian = one(&f, &format!("SELECT guardian_email FROM ims_students WHERE admission_no = '{no}'")).await;
    let name = one(&f, &format!("SELECT name FROM ims_students WHERE admission_no = '{no}'")).await;
    let cookie = member(&f, &guardian, "Guardian").await;
    let r = site(&f.state, "GET", "/portal/", &[("cookie", &cookie)], None).await;
    assert!(r.body.contains(&name), "the guardian's child is shown");
    assert!(r.body.contains("Attendance"));
    let stranger = member(&f, "someone@example.com", "Someone").await;
    let r = site(&f.state, "GET", "/portal/", &[("cookie", &stranger)], None).await;
    assert!(r.body.contains("no student record uses this email"), "{}", r.body);
    assert!(!r.body.contains(&name));
}
