//! Tools → Notice board end to end: boards, categories, a notice with downloads
//! uploaded through the editor (an unsafe type refused), the public board
//! with the downloads on the list, filters, the archive, scheduling, the
//! download counter, the feed, deletion (files leave the disk) and the
//! sample board.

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
    content: std::path::PathBuf,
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
}

async fn fixture() -> Fixture {
    let content = std::env::temp_dir().join(format!("vuuut-notices-{}", vuuut_core::ids::new_id()));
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

struct Site {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: String,
}

async fn site(state: &vuuut_api::AppState, uri: &str) -> Site {
    let req = Request::builder().method("GET").uri(uri).header("host", HOST).header("accept", "text/html");
    let response = vuuut_front::site_router(state.clone()).oneshot(req.body(Body::empty()).unwrap()).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Site { status, headers, body: String::from_utf8_lossy(&bytes).into_owned() }
}

/// A multipart post from the editor: fields, then files.
async fn multipart(
    state: &vuuut_api::AppState,
    uri: &str,
    cookie: &str,
    fields: &[(&str, &str)],
    files: &[(&str, &[u8])],
) -> Reply {
    let boundary = "----vuuut-notices-test";
    let mut body: Vec<u8> = Vec::new();
    for (k, v) in fields {
        body.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n").as_bytes());
    }
    for (name, bytes) in files {
        body.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"files\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
        body.extend(*bytes);
        body.extend(b"\r\n");
    }
    body.extend(format!("--{boundary}--\r\n").as_bytes());
    let req = Request::builder()
        .method("POST")
        .uri(uri)
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("cookie", cookie)
        .header("content-type", format!("multipart/form-data; boundary={boundary}"))
        .body(Body::from(body))
        .unwrap();
    let app = vuuut_admin_ui::admin_ui_router(state.clone()).with_state(state.clone());
    let response = app.oneshot(req).await.unwrap();
    let status = response.status();
    let location = response.headers().get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, location, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn one(f: &Fixture, sql: &str) -> String {
    sqlx::query_scalar::<_, String>(sql).fetch_one(&f.state.db).await.unwrap()
}

async fn count(f: &Fixture, sql: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(sql).fetch_one(&f.state.db).await.unwrap()
}

async fn board_id(f: &Fixture, path: &str) -> String {
    one(f, &format!("SELECT id FROM notice_boards WHERE path = '{path}'")).await
}

#[tokio::test]
async fn a_notice_with_downloads_is_published_listed_downloaded_and_deleted() {
    let f = fixture().await;
    let owner = f.session().await;

    // editors and up only
    let author = f.author_session().await;
    let refused = send(&f.state, "GET", "/notices/", Some(&author), None, None).await;
    assert_ne!(refused.status, StatusCode::OK);
    let page = send(&f.state, "GET", "/notices/", Some(&owner), None, None).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains("Notice board"));
    // the first board is made for us, hidden
    assert!(page.body.contains("is hidden"), "hidden banner");
    let main = board_id(&f, "notices").await;

    // hidden: nothing public yet
    assert_eq!(site(&f.state, "/notices/").await.status, StatusCode::NOT_FOUND);
    let on = post(
        &f.state,
        "/notices/boards/",
        &owner,
        &[
            ("id", &main),
            ("name", "Notice board"),
            ("path", "notices"),
            ("visible", "1"),
            ("archive", "1"),
            ("show_counts", "1"),
            ("per_page", "20"),
            ("new_days", "7"),
        ],
    )
    .await;
    assert!(on.flash().contains("Saved"), "{}", on.flash());

    // a category on that board
    let cat = post(
        &f.state,
        "/notices/categories/",
        &owner,
        &[("board_id", &main), ("name", "Exams & results"), ("tint", "purple"), ("sort_order", "0")],
    )
    .await;
    assert!(cat.flash().contains("Saved"));
    let cat_id = one(&f, "SELECT id FROM categories WHERE app = 'notices' AND slug = 'exams-results'").await;

    // a notice with a PDF and a CSV; an .exe is refused
    let pdf = vuuut_core::notices::sample_pdf("Test School", "Exam routine", "Ref. T/1", "Body");
    let made = multipart(
        &f.state,
        "/notices/new/",
        &owner,
        &[
            ("title", "Half-yearly exam routine"),
            ("summary", "Exams begin on Sunday."),
            ("body", "Bring your admit card."),
            ("reference", "TS/EXM/2026/12"),
            ("issued_by", "Examinations Office"),
            ("audience", "Students"),
            ("board_id", &main),
            ("status", "published"),
            ("category_id", &cat_id),
            ("priority", "urgent"),
            ("pinned", "1"),
        ],
        &[("exam_routine.pdf", &pdf), ("routine.csv", b"Day,Subject\r\nSun,English"), ("setup.exe", b"MZ")],
    )
    .await;
    assert_eq!(made.status, StatusCode::SEE_OTHER);
    assert!(made.flash().contains("setup.exe"), "{}", made.flash());
    let id = one(&f, "SELECT id FROM notices WHERE slug = 'half-yearly-exam-routine'").await;
    assert_eq!(one(&f, &format!("SELECT board_id FROM notices WHERE id = '{id}'")).await, main);
    assert_eq!(count(&f, "SELECT COUNT(*) FROM notice_files").await, 2);
    let pdf_path = one(&f, "SELECT path FROM notice_files WHERE ext = 'pdf'").await;
    assert!(f.content.join(&pdf_path).exists(), "stored in content/files: {pdf_path}");

    // the board lists it with its downloads, no click-through needed
    let board = site(&f.state, "/notices/").await;
    assert_eq!(board.status, StatusCode::OK);
    assert!(board.body.contains("Half-yearly exam routine"));
    assert!(board.body.contains("TS/EXM/2026/12"));
    assert!(board.body.contains("/notices/download/"), "downloads on the list");
    assert!(board.body.contains("exam routine"), "the file's name, tidied");
    assert!(board.body.contains("Urgent") && board.body.contains("Pinned"));
    assert!(site(&f.state, "/notices").await.status.is_redirection(), "the slash is added");

    // filters
    assert!(site(&f.state, "/notices/?type=sheet").await.body.contains("Half-yearly exam routine"));
    assert!(!site(&f.state, "/notices/?type=slides").await.body.contains("Half-yearly exam routine"));
    assert!(site(&f.state, "/notices/?q=admit").await.body.contains("Half-yearly exam routine"));
    assert!(site(&f.state, "/notices/?category=exams-results").await.body.contains("Half-yearly exam routine"));
    assert_eq!(site(&f.state, "/notices/?category=nope").await.status, StatusCode::NOT_FOUND);

    // the download is counted and sent to the file
    let file_id = one(&f, "SELECT id FROM notice_files WHERE ext = 'pdf'").await;
    let dl = site(&f.state, &format!("/notices/download/{file_id}/exam-routine.pdf")).await;
    assert!(dl.status.is_redirection());
    assert!(dl.headers.get("location").unwrap().to_str().unwrap().contains("/content/files/"));
    assert_eq!(count(&f, &format!("SELECT downloads FROM notice_files WHERE id = '{file_id}'")).await, 1);

    // the notice page and the feed
    let one_page = site(&f.state, "/notices/half-yearly-exam-routine/").await;
    assert_eq!(one_page.status, StatusCode::OK);
    assert!(one_page.body.contains("Bring your admit card.") && one_page.body.contains("Examinations Office"));
    let feed = site(&f.state, "/notices/rss/").await;
    assert!(feed.body.contains("<title>Half-yearly exam routine</title>") && feed.body.contains("<enclosure"));

    // a draft and a scheduled notice show nowhere; an expired one is archived
    for (title, status, at, expires) in [
        ("A quiet draft", "draft", "", ""),
        ("Next week's notice", "published", "2099-01-01T09:00", ""),
        ("Last term's notice", "published", "2020-01-01T09:00", "2020-02-01"),
    ] {
        let r = multipart(
            &f.state,
            "/notices/new/",
            &owner,
            &[("title", title), ("board_id", &main), ("status", status), ("published_at", at), ("expires_on", expires)],
            &[],
        )
        .await;
        assert_eq!(r.status, StatusCode::SEE_OTHER, "{title}: {}", r.flash());
    }
    let board = site(&f.state, "/notices/").await;
    assert!(
        !board.body.contains("A quiet draft") && !board.body.contains("Next week") && !board.body.contains("Last term")
    );
    let archive = site(&f.state, "/notices/?archive=1").await;
    assert!(archive.body.contains("Last term") && !archive.body.contains("Half-yearly"));
    assert_eq!(site(&f.state, "/notices/a-quiet-draft/").await.status, StatusCode::NOT_FOUND);

    // themes get the notices with their files and board
    let boards = vuuut_db::repos::notices::boards(&f.state.db).await;
    let notices = vuuut_db::repos::notices::latest_everywhere(&f.state.db, &boards, 10).await;
    let json = vuuut_db::repos::notices::notices_json(&f.state.db, &boards, &notices).await;
    assert_eq!(json[0]["files"].as_array().unwrap().len(), 2);
    assert_eq!(json[0]["files"][0]["type"], "pdf");
    assert_eq!(json[0]["board"]["slug"], "notices");

    // a rename and a removal through the editor
    let csv_id = one(&f, "SELECT id FROM notice_files WHERE ext = 'csv'").await;
    let saved = multipart(
        &f.state,
        &format!("/notices/{id}/"),
        &owner,
        &[
            ("title", "Half-yearly exam routine"),
            ("board_id", &main),
            ("status", "published"),
            ("category_id", &cat_id),
            ("file_id", &csv_id),
            (&format!("file_name_{csv_id}"), "Routine as a spreadsheet"),
            ("file_id", &file_id),
            (&format!("file_remove_{file_id}"), "1"),
        ],
        &[],
    )
    .await;
    assert!(saved.flash().contains("Saved"), "{}", saved.flash());
    assert_eq!(one(&f, "SELECT name FROM notice_files").await, "Routine as a spreadsheet");
    assert!(!f.content.join(&pdf_path).exists(), "a removed file leaves the disk");

    // a board with notices cannot be deleted
    let kept = post(&f.state, &format!("/notices/boards/{main}/delete/"), &owner, &[]).await;
    assert!(kept.flash().contains("still has notices"), "{}", kept.flash());

    // deleting the notice deletes its files
    let gone = post(&f.state, &format!("/notices/{id}/delete/"), &owner, &[]).await;
    assert!(gone.flash().contains("Deleted"));
    assert_eq!(count(&f, "SELECT COUNT(*) FROM notice_files").await, 0);
    let _ = std::fs::remove_dir_all(&f.content);
}

#[tokio::test]
async fn a_site_runs_several_boards_each_at_its_own_address() {
    let f = fixture().await;
    let owner = f.session().await;
    let _ = get(&f.state, "/notices/", &owner).await;

    // addresses are checked
    for (path, why) in
        [("jobs", "available address"), ("notices", "already has that address"), ("ghost", "available address")]
    {
        let r =
            post(&f.state, "/notices/boards/", &owner, &[("name", "Tenders"), ("path", path), ("visible", "1")]).await;
        assert!(r.flash().contains(why), "{path}: {}", r.flash());
    }
    let r = post(
        &f.state,
        "/notices/boards/",
        &owner,
        &[("name", "Tenders"), ("path", "tenders"), ("visible", "1"), ("archive", "1")],
    )
    .await;
    assert!(r.flash().contains("Saved"), "{}", r.flash());
    let r = post(
        &f.state,
        "/notices/boards/",
        &owner,
        &[("name", "Circulars"), ("path", "about/circulars"), ("visible", "1")],
    )
    .await;
    assert!(r.flash().contains("Saved"), "{}", r.flash());
    let tenders = board_id(&f, "tenders").await;
    let circulars = board_id(&f, "about/circulars").await;

    // the same category name on two boards
    for b in [&tenders, &circulars] {
        let r =
            post(&f.state, "/notices/categories/", &owner, &[("board_id", b), ("name", "Open"), ("tint", "red")]).await;
        assert!(r.flash().contains("Saved"));
    }
    assert_eq!(count(&f, "SELECT COUNT(*) FROM categories WHERE app = 'notices' AND slug = 'open'").await, 2);
    let tender_cat =
        one(&f, &format!("SELECT id FROM categories WHERE app = 'notices' AND board_id = '{tenders}'")).await;
    let circular_cat =
        one(&f, &format!("SELECT id FROM categories WHERE app = 'notices' AND board_id = '{circulars}'")).await;

    // a notice goes to its board; another board's category is dropped
    let r = multipart(
        &f.state,
        "/notices/new/",
        &owner,
        &[
            ("title", "Road repair tender"),
            ("board_id", &tenders),
            ("status", "published"),
            ("category_id", &tender_cat),
        ],
        &[("bid.pdf", b"%PDF-1.4 x")],
    )
    .await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.flash());
    let r = multipart(
        &f.state,
        "/notices/new/",
        &owner,
        &[
            ("title", "Office hours circular"),
            ("board_id", &circulars),
            ("status", "published"),
            ("category_id", &tender_cat),
        ],
        &[],
    )
    .await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.flash());
    assert_eq!(one(&f, "SELECT category_id FROM notices WHERE slug = 'office-hours-circular'").await, "");
    let _ = circular_cat;

    // each board shows its own notices only, at its own address
    let t = site(&f.state, "/tenders/").await;
    assert_eq!(t.status, StatusCode::OK);
    assert!(t.body.contains("Road repair tender") && !t.body.contains("Office hours circular"));
    assert!(t.body.contains("/tenders/download/"), "downloads on the list");
    let c = site(&f.state, "/about/circulars/").await;
    assert_eq!(c.status, StatusCode::OK, "a nested address");
    assert!(c.body.contains("Office hours circular") && !c.body.contains("Road repair tender"));
    assert_eq!(site(&f.state, "/tenders/road-repair-tender/").await.status, StatusCode::OK);
    assert_eq!(
        site(&f.state, "/tenders/office-hours-circular/").await.status,
        StatusCode::NOT_FOUND,
        "not on this board"
    );
    assert!(site(&f.state, "/tenders/rss/").await.body.contains("Road repair tender"));

    // a file is only downloaded through its own board
    let file = one(&f, "SELECT id FROM notice_files").await;
    assert!(site(&f.state, &format!("/tenders/download/{file}/bid.pdf")).await.status.is_redirection());
    assert_eq!(
        site(&f.state, &format!("/about/circulars/download/{file}/bid.pdf")).await.status,
        StatusCode::NOT_FOUND
    );

    // a board moves; the old address is gone
    let r = post(
        &f.state,
        "/notices/boards/",
        &owner,
        &[("id", &tenders), ("name", "Tenders"), ("path", "procurement"), ("visible", "1")],
    )
    .await;
    assert!(r.flash().contains("Saved"));
    assert!(site(&f.state, "/procurement/").await.body.contains("Road repair tender"));
    assert_eq!(site(&f.state, "/tenders/").await.status, StatusCode::NOT_FOUND);

    // a hidden board shows nothing
    let r =
        post(&f.state, "/notices/boards/", &owner, &[("id", &tenders), ("name", "Tenders"), ("path", "procurement")])
            .await;
    assert!(r.flash().contains("Saved"));
    assert_eq!(site(&f.state, "/procurement/").await.status, StatusCode::NOT_FOUND);
    assert_eq!(site(&f.state, "/procurement/road-repair-tender/").await.status, StatusCode::NOT_FOUND);

    // an empty board can be deleted, with its categories
    sqlx::query("DELETE FROM notices WHERE board_id = ?").bind(&circulars).execute(&f.state.db).await.unwrap();
    let r = post(&f.state, &format!("/notices/boards/{circulars}/delete/"), &owner, &[]).await;
    assert!(r.flash().contains("Deleted"), "{}", r.flash());
    assert_eq!(count(&f, "SELECT COUNT(*) FROM categories WHERE app = 'notices' AND slug = 'open'").await, 1);
    let _ = std::fs::remove_dir_all(&f.content);
}

#[tokio::test]
async fn the_office_sample_makes_three_boards_and_loads_once() {
    let f = fixture().await;
    let owner = f.session().await;
    let _ = get(&f.state, "/notices/", &owner).await;
    let sample = post(&f.state, "/notices/sample/", &owner, &[("kind", "office")]).await;
    assert!(sample.flash().contains("sample notices"), "{}", sample.flash());
    // the hidden first board at /notices/ was taken over, not duplicated
    assert_eq!(count(&f, "SELECT COUNT(*) FROM notice_boards").await, 3);
    assert_eq!(count(&f, "SELECT visible FROM notice_boards WHERE path = 'notices'").await, 1);
    assert!(count(&f, "SELECT COUNT(*) FROM notice_files").await >= 10);
    assert!(f.content.join("files/notices-sample").read_dir().unwrap().count() >= 10);
    let tenders = site(&f.state, "/tenders/").await;
    assert!(tenders.body.contains("embankment road"));
    // a tenders board words its deadlines as closing dates, on the list itself
    assert!(tenders.body.contains(r#"<span class="vn-deadline">Closes "#), "closing date on the list");
    assert_eq!(
        count(&f, "SELECT COUNT(*) FROM notice_boards WHERE path = 'recruitment' AND deadline = 'last'").await,
        1
    );
    // a memo's own date is kept apart from the day it was posted
    assert!(
        count(&f, "SELECT COUNT(*) FROM notices WHERE issued_on <> '' AND issued_on < substr(published_at, 1, 10)")
            .await
            >= 1
    );
    let tender = vuuut_db::repos::notices::all(&f.state.db)
        .await
        .into_iter()
        .find(|n| n.title.to_lowercase().contains("embankment road") && n.phase() == vuuut_core::notices::Phase::Live)
        .expect("an open tender");
    let page = site(&f.state, &format!("/tenders/{}/", tender.slug)).await;
    assert!(
        page.body.contains("<dt>Dated</dt>") && page.body.contains("<dt>Closes</dt>"),
        "memo date and closing date on the notice"
    );
    assert!(site(&f.state, "/recruitment/").await.body.contains("community health workers"));
    let general = site(&f.state, "/notices/").await;
    assert!(general.body.contains("water supply") && !general.body.contains("embankment road"));
    assert!(general.body.contains("vn-boards"), "tabs to the other boards");
    let again = post(&f.state, "/notices/sample/", &owner, &[("kind", "office")]).await;
    assert!(again.flash().contains("already have notices"), "{}", again.flash());

    // the theme resource reaches every board, filterable by board
    let boards = vuuut_db::repos::notices::boards(&f.state.db).await;
    let all = vuuut_db::repos::notices::latest_everywhere(&f.state.db, &boards, 100).await;
    let json = vuuut_db::repos::notices::notices_json(&f.state.db, &boards, &all).await;
    assert_eq!(json.len(), 6, "seven notices, one of them already expired");
    assert_eq!(json.iter().filter(|n| n["board"]["slug"] == "tenders").count(), 1, "the re-tender has closed");
    let _ = std::fs::remove_dir_all(&f.content);
}
