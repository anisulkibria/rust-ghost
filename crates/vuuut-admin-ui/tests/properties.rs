//! Tools → Properties end to end, through the real admin and public
//! routers: staff screens are closed to everyone else (IDX to all but
//! Administrators); the sample agency loads; the catalogue searches,
//! filters, maps, compares and shows a property with its JSON-LD and
//! mortgage calculator; enquiries pass the trap and the timer or are
//! dropped; members save homes and searches; and an MLS feed's listings
//! carry their courtesy line and disclaimer, behind the sign-in gate when
//! it is on. Feeds may only point at the public internet.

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

use vuuut_db::repos::properties as repo;
use vuuut_db::repos::property_feeds as idx;

async fn open_catalogue(f: &Fixture) -> String {
    let cookie = f.session().await;
    let r = post(&f.state, "/properties/sample/", &cookie, &[]).await;
    assert!(r.flash().contains("sample"), "{}", r.location);
    cookie
}

#[tokio::test]
async fn staff_screens_are_closed_and_idx_is_for_administrators() {
    let f = fixture().await;
    let author = f.author_session().await;
    let screens = [
        "/properties/",
        "/properties/listings/",
        "/properties/listings/new/",
        "/enquiries/?source=properties",
        "/properties/agents/",
        "/properties/types/",
        "/properties/settings/",
        "/properties/idx/",
        "/properties/idx/new/",
    ];
    for uri in screens {
        let anon = admin(&f.state, "GET", uri, None, None, None).await;
        assert!(anon.status.is_redirection() || anon.status == StatusCode::FORBIDDEN, "{uri}: {}", anon.status);
        assert_ne!(get(&f.state, uri, &author).await.status, StatusCode::OK, "{uri} opened for an Author");
    }
    assert_eq!(page(&f, "/properties/", None).await.status, StatusCode::NOT_FOUND, "off by default");
    let cookie = open_catalogue(&f).await;
    assert!(post(&f.state, "/properties/sample/", &cookie, &[]).await.flash().contains("already"));
    for uri in screens {
        assert_eq!(get(&f.state, uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }
    let one = repo::by_slug(&f.state.db, "shingle-style-family-home-near-the-eastern-promenade").await.unwrap();
    assert_eq!(get(&f.state, &format!("/properties/listings/{}/", one.id), &cookie).await.status, StatusCode::OK);
    // Feeds must be https on the public internet.
    for bad in [
        "http://api.mls.test/odata",
        "https://127.0.0.1/odata",
        "https://169.254.169.254/latest/meta-data",
        "https://localhost:2368/ghost/api",
    ] {
        let r = post(&f.state, "/properties/idx/new/", &cookie, &[("name", "Sneaky"), ("kind", "reso"), ("url", bad)])
            .await;
        assert!(r.flash().contains("https://"), "{bad}: {}", r.location);
    }
    let forged = admin(
        &f.state,
        "POST",
        "/properties/idx/new/",
        Some(&cookie),
        Some("https://elsewhere.example"),
        Some(&[("name", "X"), ("url", "https://api.mls.test/")]),
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
    let r = post(
        &f.state,
        "/properties/idx/new/",
        &cookie,
        &[
            ("name", "Maine Listings"),
            ("kind", "reso"),
            ("url", "https://api.mls.test/odata"),
            ("token", "s3cret-token"),
            ("mls_name", "Maine Listings"),
            ("sync_minutes", "0"),
            ("auto_publish", "1"),
        ],
    )
    .await;
    assert!(r.flash().contains("Feed added"), "{}", r.location);
    let feed = idx::feeds(&f.state.db).await.into_iter().next().unwrap();
    let screen = get(&f.state, &format!("/properties/idx/{}/", feed.id), &cookie).await;
    assert_eq!(screen.status, StatusCode::OK);
    assert!(!screen.body.contains("s3cret-token"), "the token is never shown back");
    assert!(screen.body.contains("leave blank to keep it"));
}

#[tokio::test]
async fn the_catalogue_searches_shows_and_takes_enquiries() {
    let f = fixture().await;
    open_catalogue(&f).await;
    let all = page(&f, "/properties/", None).await;
    assert_eq!(all.status, StatusCode::OK);
    assert!(all.body.contains("Shingle-style family home") && all.body.contains("vh-card"), "listings show");
    assert!(all.headers.get("cache-control").and_then(|v| v.to_str().ok()).is_some_and(|v| v.contains("no-store")));
    let rent = page(&f, "/properties/?purpose=rent", None).await;
    assert!(
        rent.body.contains("Furnished two-bedroom loft") && !rent.body.contains("Shingle-style family home"),
        "the purpose filter"
    );
    assert!(
        !rent.body.contains("Family house for rent with garden") || rent.body.contains("Let"),
        "a let home shows marked, if at all"
    );
    let rich = page(&f, "/properties/?beds=4&feature=pool&max_price=2000000", None).await;
    assert!(
        rich.body.contains("Contemporary home with pool") && !rich.body.contains("Modern waterfront condo"),
        "beds, features and price filter"
    );
    let hostile = page(&f, "/properties/?q=%3Cscript%3Ealert(1)%3C/script%3E&sort=x;drop", None).await;
    assert!(
        !hostile.body.contains("<script>alert(1)") && hostile.body.contains("&lt;script&gt;"),
        "the query is escaped"
    );
    let city = page(&f, "/properties/?city=Cape+Elizabeth", None).await;
    assert!(city.body.contains("Contemporary home with pool") && !city.body.contains("Bright one-bedroom apartment"));
    let pins = page(&f, "/properties/map.json?purpose=sale", None).await;
    let v: serde_json::Value = serde_json::from_str(&pins.body).unwrap();
    assert!(v["pins"].as_array().unwrap().len() >= 5 && v["pins"][0]["lat"].is_number(), "{}", pins.body);
    for uri in [
        "/properties/type/apartment/",
        "/agents/",
        "/agent/claire-donovan/",
        "/properties/saved/",
        "/properties/searches/",
    ] {
        assert_eq!(page(&f, uri, None).await.status, StatusCode::OK, "{uri}");
    }
    assert_eq!(page(&f, "/properties/type/castle/", None).await.status, StatusCode::NOT_FOUND);
    let moved = page(&f, "/properties/agent/claire-donovan/", None).await;
    assert_eq!(moved.location, "/agent/claire-donovan/");
    // One property.
    let home = page(&f, "/properties/shingle-style-family-home-near-the-eastern-promenade/", None).await;
    assert_eq!(home.status, StatusCode::OK);
    assert!(
        home.body.contains(r#""@type":"RealEstateListing""#)
            && home.body.contains("data-mortgage")
            && home.body.contains(r#"id="enquire""#)
    );
    assert!(home.body.contains("my.matterport.com") && home.body.contains("Features"));
    let p = repo::by_slug(&f.state.db, "shingle-style-family-home-near-the-eastern-promenade").await.unwrap();
    let q = repo::by_slug(&f.state.db, "modern-waterfront-condo-with-private-terrace").await.unwrap();
    let cmp = page(&f, &format!("/properties/compare/?ids={},{}", p.id, q.id), None).await;
    assert!(cmp.body.contains("vh-compare") && cmp.body.contains("Modern waterfront condo"));
    // Enquiries: from the site, a human, not the trap.
    let uri = "/properties/shingle-style-family-home-near-the-eastern-promenade/enquire/";
    let long_ago = (chrono::Utc::now().timestamp_millis() - 60_000).to_string();
    let forged = send(
        &f,
        "POST",
        uri,
        None,
        Some(("application/x-www-form-urlencoded".into(), b"name=Ann&email=ann%40x.test&message=Hello+there".to_vec())),
        &[("origin", "https://elsewhere.example")],
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
    let before = repo::find(&f.state.db, &p.id).await.unwrap().enquiries;
    for (trap, started) in [("http://spam.example", long_ago.as_str()), ("", "9999999999999")] {
        let r = send(
            &f,
            "POST",
            uri,
            None,
            Some((
                "application/x-www-form-urlencoded".into(),
                format!("name=Bot&email=bot%40x.test&message=Buy+now&website={trap}&started={started}").into_bytes(),
            )),
            SITE,
        )
        .await;
        assert!(r.flash().contains("Thanks"), "bots are thanked: {}", r.location);
    }
    assert_eq!(repo::find(&f.state.db, &p.id).await.unwrap().enquiries, before, "…and dropped");
    let r = send(&f, "POST", uri, None, Some(("application/x-www-form-urlencoded".into(), format!("kind=viewing&name=Ann+Lee&email=ann%40x.test&preferred_date=2099-01-01&preferred_time=morning&message=Saturday%3F&started={long_ago}").into_bytes())), SITE).await;
    assert!(r.flash().contains("viewing request"), "{}", r.location);
    assert_eq!(repo::find(&f.state.db, &p.id).await.unwrap().enquiries, before + 1);
}

#[tokio::test]
async fn members_save_homes_and_searches_and_idx_listings_carry_their_rules() {
    let f = fixture().await;
    let staff = open_catalogue(&f).await;
    let ann = member(&f, "ann@example.test", "Ann Lee").await;
    let p = repo::by_slug(&f.state.db, "modern-waterfront-condo-with-private-terrace").await.unwrap();
    let save = format!("/properties/{}/save/", p.slug);
    let guest = send(&f, "POST", &save, None, None, &[("origin", ORIGIN), ("accept", "application/json")]).await;
    assert_eq!(guest.status, StatusCode::UNAUTHORIZED, "a visitor's hearts live in the browser");
    let saved = send(&f, "POST", &save, Some(&ann), None, &[("origin", ORIGIN), ("accept", "application/json")]).await;
    assert!(saved.body.contains(r#""saved":true"#), "{}", saved.body);
    assert!(page(&f, "/properties/saved/", Some(&ann)).await.body.contains("Modern waterfront condo"));
    // A saved search, stored rebuilt from its own filters.
    let r = form(
        &f,
        "/properties/searches/",
        &ann,
        &[("query", "purpose=sale&beds=3&evil=<x>"), ("name", ""), ("frequency", "weekly")],
    )
    .await;
    assert!(r.flash().contains("Search saved"), "{}", r.location);
    let searches = page(&f, "/properties/searches/", Some(&ann)).await;
    assert!(
        searches.body.contains("3+ bed homes for sale") && !searches.body.contains("evil"),
        "named from the search, nothing else kept"
    );
    // An MLS listing: courtesy, disclaimer, MLS number.
    post(
        &f.state,
        "/properties/idx/new/",
        &staff,
        &[
            ("name", "Maine Listings"),
            ("kind", "reso"),
            ("url", "https://api.mls.test/odata"),
            ("mls_name", "Maine Listings"),
            ("sync_minutes", "0"),
            ("auto_publish", "1"),
        ],
    )
    .await;
    let feed = idx::feeds(&f.state.db).await.into_iter().next().unwrap();
    let rec = serde_json::json!({"ListingKey": "K1", "ListingId": "ME-777", "StandardStatus": "Active", "PropertyType": "Residential", "ListPrice": 525000, "BedroomsTotal": 3,
        "UnparsedAddress": "9 Harbor View Rd", "City": "Portland", "Latitude": 43.65, "Longitude": -70.24, "ListOfficeName": "Seaside Brokers", "ListAgentFullName": "Pat Kim",
        "PublicRemarks": "<script>alert(1)</script> Sunny cape.", "Media": [{"MediaURL": "https://cdn.test/k1.jpg"}], "ModificationTimestamp": "2026-11-20T00:00:00Z"});
    let l = vuuut_core::property_feeds::map_record(&rec).unwrap();
    idx::upsert_listing(
        &f.state.db,
        &idx::props_feed::FeedRef { id: &feed.id, auto_publish: true, include_closed: false },
        &l,
    )
    .await
    .unwrap();
    let mls = idx::find_by_key(&f.state.db, &feed.id, "K1").await.unwrap();
    let shown = page(&f, &format!("/properties/{}/", mls.slug), None).await;
    assert_eq!(shown.status, StatusCode::OK);
    assert!(
        shown.body.contains("Listing courtesy of Pat Kim, Seaside Brokers")
            && shown.body.contains("Internet Data Exchange")
            && shown.body.contains("MLS # ME-777"),
        "IDX rules"
    );
    assert!(!shown.body.contains("<script>alert(1)"), "MLS text is escaped");
    assert!(page(&f, "/properties/?q=ME-777", None).await.body.contains("9 Harbor View Rd"), "find by MLS number");
    // Sign in after 2 listings: the third shows the gate; members never see it.
    let r = post(
        &f.state,
        "/properties/idx/settings/",
        &staff,
        &[("properties_idx_registration", "2"), ("properties_idx_alerts", "1"), ("properties_map", "1")],
    )
    .await;
    assert!(r.flash().contains("Saved"), "{}", r.location);
    let url = format!("/properties/{}/", mls.slug);
    let first = send(&f, "GET", &url, None, None, &[("cookie", "vh-seen=0")]).await;
    assert!(
        first.headers.get_all("set-cookie").iter().any(|c| c.to_str().unwrap_or("").starts_with("vh-seen=1"))
            && !first.body.contains("vh-gate")
    );
    let third = send(&f, "GET", &url, None, None, &[("cookie", "vh-seen=2")]).await;
    assert!(
        third.body.contains("vh-gate") && !third.body.contains("About this home"),
        "gated: photos and price, not the details"
    );
    assert!(!third.body.contains(r#"<dl class="vh-details">"#), "no details table behind the gate");
    assert!(third.body.contains("525,000"));
    let member_view = send(&f, "GET", &url, Some(&format!("{ann}; vh-seen=50")), None, &[]).await;
    assert!(!member_view.body.contains("vh-gate") && member_view.body.contains(r#"<dl class="vh-details">"#));
}
