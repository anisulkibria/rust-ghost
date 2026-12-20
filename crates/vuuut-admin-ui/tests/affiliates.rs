//! Tools → Affiliates end to end, through the real admin and public
//! routers: staff screens are closed to everyone else; the sample loads;
//! a ?ref= visit sets the cookie (not for bots, unknown codes or pending
//! affiliates); a new member arriving with it is a signup referral, once; a
//! paid store order is a sale at the affiliate's rate, once, never for the
//! affiliate's own order, and a refund rejects it; recurring commission
//! follows a referred member's payments; payouts pay and undo; members
//! apply from the portal and staff approve them; cloaked links redirect and
//! count; and the settings guard their addresses.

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
    let dir = std::env::temp_dir().join(format!("vuuut-aff-test-{}", vuuut_core::ids::new_id()));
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
        ("title".into(), serde_json::json!("Affiliates test")),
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

use vuuut_db::repos::affiliates as repo;

const BROWSER: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15 Safari/605.1.15";

async fn open_programme(f: &Fixture) -> String {
    let cookie = f.session().await;
    let r = post(&f.state, "/affiliates/sample/", &cookie, &[]).await;
    assert!(r.flash().contains("sample"), "{}", r.location);
    cookie
}

fn aff_cookie(r: &Reply) -> Option<String> {
    r.headers
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|c| c.starts_with("vuuut-aff="))
        .map(|c| c.split(';').next().unwrap().to_string())
}

async fn visit(f: &Fixture, uri: &str, ua: &str, cookie: Option<&str>) -> Reply {
    let mut extra: Vec<(&str, &str)> = vec![("user-agent", ua)];
    if let Some(c) = cookie {
        extra.push(("cookie", c));
    }
    send(f, "GET", uri, None, None, &extra).await
}

async fn new_member(f: &Fixture, email: &str) -> (String, String) {
    let id = vuuut_core::ids::new_id();
    let transient = vuuut_core::ids::uuid_v4();
    let now = vuuut_core::dates::now_api();
    sqlx::query("INSERT INTO members (id, uuid, transient_id, email, name, status, created_at, updated_at) VALUES (?, ?, ?, ?, 'New Person', 'free', ?, ?)")
        .bind(&id).bind(vuuut_core::ids::uuid_v4()).bind(&transient).bind(email).bind(&now).bind(&now).execute(&f.state.db).await.unwrap();
    (id, vuuut_api::members::member_cookie_for_test(&f.state, &transient))
}

async fn paid_order(f: &Fixture, number: i64, email: &str, subtotal: i64) -> vuuut_db::repos::ecom::Order {
    let id = vuuut_core::ids::new_id();
    let now = vuuut_core::dates::now_db();
    sqlx::query("INSERT INTO ecom_orders (id, number, token, email, currency, subtotal_cents, total_cents, financial_status, created_at, updated_at) VALUES (?, ?, ?, ?, 'USD', ?, ?, 'pending', ?, ?)")
        .bind(&id).bind(number).bind(vuuut_core::ids::random_hex(16)).bind(email).bind(subtotal).bind(subtotal).bind(&now).bind(&now).execute(&f.state.db).await.unwrap();
    vuuut_db::repos::ecom::find_order(&f.state.db, &id).await.unwrap()
}

#[tokio::test]
async fn staff_screens_are_closed_and_settings_and_paying_are_for_administrators() {
    let f = fixture().await;
    let author = f.author_session().await;
    let screens = [
        "/affiliates/",
        "/affiliates/list/",
        "/affiliates/list/new/",
        "/affiliates/referrals/",
        "/affiliates/payouts/",
        "/affiliates/visits/",
        "/affiliates/creatives/",
        "/affiliates/links/",
        "/affiliates/links/new/",
        "/affiliates/settings/",
    ];
    for uri in screens {
        let anon = admin(&f.state, "GET", uri, None, None, None).await;
        assert!(anon.status.is_redirection() || anon.status == StatusCode::FORBIDDEN, "{uri}: {}", anon.status);
        assert_ne!(get(&f.state, uri, &author).await.status, StatusCode::OK, "{uri} opened for an Author");
    }
    assert_eq!(page(&f, "/affiliates/", None).await.status, StatusCode::NOT_FOUND, "off by default");
    let cookie = open_programme(&f).await;
    assert!(post(&f.state, "/affiliates/sample/", &cookie, &[]).await.flash().contains("already"));
    for uri in screens {
        assert_eq!(get(&f.state, uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }
    let maya = repo::by_code(&f.state.db, "maya").await.unwrap();
    let page_ = get(&f.state, &format!("/affiliates/list/{}/", maya.id), &cookie).await;
    assert!(
        page_.body.contains("?ref=maya") && page_.body.contains("value=\"25\""),
        "{}",
        &page_.body[page_.body.find("af-person").unwrap_or(0)..].chars().take(3000).collect::<String>()
    );
    let forged = admin(
        &f.state,
        "POST",
        "/affiliates/payouts/pay/",
        Some(&cookie),
        Some("https://elsewhere.example"),
        Some(&[("affiliate_id", "all")]),
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
    let hub = get(&f.state, "/tools/", &cookie).await;
    assert!(hub.body.contains("/vuuut/affiliates/") && hub.body.contains("Affiliate Marketing"));
}

#[tokio::test]
async fn a_ref_visit_sets_the_cookie_only_for_people_and_active_affiliates() {
    let f = fixture().await;
    let _ = open_programme(&f).await;
    let leo = repo::by_code(&f.state.db, "leo").await.unwrap();
    let before = repo::stats(&f.state.db, Some(&leo.id), None).await.visits;
    let r = visit(&f, "/?ref=leo", BROWSER, None).await;
    let c = aff_cookie(&r).expect("a cookie for a real visit");
    assert!(c.starts_with(&format!("vuuut-aff={}.", leo.id)));
    assert_eq!(repo::stats(&f.state.db, Some(&leo.id), None).await.visits, before + 1);
    // The same person again within minutes: the same visit.
    let again = visit(&f, "/?ref=leo", BROWSER, None).await;
    assert_eq!(aff_cookie(&again), Some(c.clone()));
    assert_eq!(repo::stats(&f.state.db, Some(&leo.id), None).await.visits, before + 1);
    assert!(aff_cookie(&visit(&f, "/?ref=leo", "Googlebot/2.1", None).await).is_none(), "bots are not visits");
    assert!(aff_cookie(&visit(&f, "/?ref=nobody", BROWSER, None).await).is_none(), "unknown code");
    assert!(aff_cookie(&visit(&f, "/?ref=arjun", BROWSER, None).await).is_none(), "a pending affiliate");
    assert!(aff_cookie(&visit(&f, "/?ref=%3Cscript%3E", BROWSER, None).await).is_none());
    // Last-click credit: Sofia's link takes over.
    let sofia = visit(&f, "/?ref=sofia", BROWSER, Some(&c)).await;
    assert!(aff_cookie(&sofia).unwrap().contains(&repo::by_code(&f.state.db, "sofia").await.unwrap().id));
}

#[tokio::test]
async fn a_new_member_with_the_cookie_is_one_signup_referral() {
    let f = fixture().await;
    let _ = open_programme(&f).await;
    let c = aff_cookie(&visit(&f, "/?ref=leo", BROWSER, None).await).unwrap();
    let (member_id, session) = new_member(&f, "fresh@example.com").await;
    let both = format!("{c}; {session}");
    visit(&f, "/", BROWSER, Some(&both)).await;
    visit(&f, "/", BROWSER, Some(&both)).await;
    let r = repo::referral_by_reference(&f.state.db, "signup", &member_id).await.expect("a signup referral");
    assert_eq!((r.affiliate_name.as_str(), r.commission_cents), ("Leo Grant", 500));
    let (all, _) =
        repo::referrals(&f.state.db, &repo::ReferralQuery { kind: Some("signup"), limit: 100, ..Default::default() })
            .await;
    assert_eq!(all.iter().filter(|x| x.reference == member_id).count(), 1, "credited once");
    // Recurring commission follows that member's payments when switched on.
    let admin_cookie = f.session().await;
    post(
        &f.state,
        "/affiliates/settings/",
        &admin_cookie,
        &[
            ("affiliates_enabled", "1"),
            ("affiliates_rate_type", "percentage"),
            ("affiliates_rate", "20"),
            ("affiliates_signup_commission", "5"),
            ("affiliates_min_payout", "50"),
            ("affiliates_recurring", "1"),
            ("affiliates_links_enabled", "1"),
        ],
    )
    .await;
    vuuut_api::members::events::record_payment_once(&f.state, &member_id, 1_000, Some("usd"), "stripe", "in_123")
        .await
        .unwrap();
    vuuut_api::members::events::record_payment_once(&f.state, &member_id, 1_000, Some("usd"), "stripe", "in_123")
        .await
        .unwrap();
    let sub = repo::referral_by_reference(&f.state.db, "subscription", "stripe:in_123")
        .await
        .expect("a recurring commission");
    assert_eq!((sub.commission_cents, sub.affiliate_name.as_str()), (200, "Leo Grant"));
}

#[tokio::test]
async fn a_paid_order_is_one_sale_at_the_affiliates_rate_and_a_refund_rejects_it() {
    let f = fixture().await;
    let _ = open_programme(&f).await;
    let c = aff_cookie(&visit(&f, "/?ref=maya", BROWSER, None).await).unwrap();
    let mut headers = axum::http::HeaderMap::new();
    headers.insert("cookie", c.parse().unwrap());
    let order = paid_order(&f, 9001, "buyer@example.com", 10_000).await;
    vuuut_api::affiliates::attach_order(&f.state, &headers, &order.id, &order.email).await;
    // Not paid yet: nothing owed.
    vuuut_api::ecom::on_paid(&f.state, &order).await;
    assert!(repo::referral_by_reference(&f.state.db, "sale", &order.id).await.is_none());
    vuuut_db::repos::ecom::mark_paid(&f.state.db, &order.id, "test").await.unwrap();
    let paid = vuuut_db::repos::ecom::find_order(&f.state.db, &order.id).await.unwrap();
    vuuut_api::ecom::on_paid(&f.state, &paid).await;
    vuuut_api::ecom::on_paid(&f.state, &paid).await;
    let r = repo::referral_by_reference(&f.state.db, "sale", &order.id).await.expect("a sale");
    assert_eq!((r.commission_cents, r.status.as_str()), (2_500, "pending"), "Maya's own 25%, waiting for approval");
    // The affiliate's own order earns nothing.
    let own = paid_order(&f, 9002, "maya@example.com", 10_000).await;
    vuuut_api::affiliates::attach_order(&f.state, &headers, &own.id, &own.email).await;
    vuuut_db::repos::ecom::mark_paid(&f.state.db, &own.id, "test").await.unwrap();
    vuuut_api::ecom::on_paid(&f.state, &vuuut_db::repos::ecom::find_order(&f.state.db, &own.id).await.unwrap()).await;
    assert!(repo::referral_by_reference(&f.state.db, "sale", &own.id).await.is_none());
    // A refund rejects it.
    vuuut_api::affiliates::on_order_refunded(&f.state, &order.id).await;
    assert_eq!(repo::referral_by_reference(&f.state.db, "sale", &order.id).await.unwrap().status, "rejected");
}

#[tokio::test]
async fn approving_paying_and_undoing_a_payout() {
    let f = fixture().await;
    let cookie = open_programme(&f).await;
    let sofia = repo::by_code(&f.state.db, "sofia").await.unwrap();
    let owed_before = repo::stats(&f.state.db, Some(&sofia.id), None).await.unpaid_cents;
    let pending = repo::referrals(
        &f.state.db,
        &repo::ReferralQuery {
            affiliate_id: Some(&sofia.id),
            status: Some("pending"),
            limit: 10,
            ..Default::default()
        },
    )
    .await
    .0;
    let one = pending.first().unwrap();
    post(&f.state, &format!("/affiliates/referrals/{}/status/", one.id), &cookie, &[("status", "unpaid")]).await;
    let owed = repo::stats(&f.state.db, Some(&sofia.id), None).await.unpaid_cents;
    assert_eq!(owed, owed_before + one.commission_cents);
    let r =
        post(&f.state, "/affiliates/payouts/pay/", &cookie, &[("affiliate_id", &sofia.id), ("method", "paypal")]).await;
    assert!(r.flash().contains("recorded"), "{}", r.location);
    let s = repo::stats(&f.state.db, Some(&sofia.id), None).await;
    assert_eq!((s.unpaid_cents, s.paid_cents >= owed), (0, true));
    let csv = get(&f.state, "/affiliates/payouts/owed.csv", &cookie).await;
    assert!(!csv.body.contains("sofia@example.com"), "nothing owed to Sofia now");
    let p = repo::payouts(&f.state.db, Some(&sofia.id), 5).await.into_iter().next().unwrap();
    // A paid referral cannot be rejected; the payout must be undone.
    let r =
        post(&f.state, &format!("/affiliates/referrals/{}/status/", one.id), &cookie, &[("status", "rejected")]).await;
    assert!(r.flash().contains("cannot"));
    post(&f.state, &format!("/affiliates/payouts/{}/delete/", p.id), &cookie, &[]).await;
    assert_eq!(repo::stats(&f.state.db, Some(&sofia.id), None).await.unpaid_cents, owed);
    // A manual referral at the affiliate's rate.
    let r = post(
        &f.state,
        "/affiliates/referrals/new/",
        &cookie,
        &[("affiliate_id", &sofia.id), ("description", "Phone sale"), ("amount", "200")],
    )
    .await;
    assert!(r.flash().contains("Added $40"), "{}", r.location);
}

#[tokio::test]
async fn members_apply_from_the_portal_and_affiliates_see_their_dashboard() {
    let f = fixture().await;
    let cookie = open_programme(&f).await;
    let anon = page(&f, "/affiliates/", None).await;
    assert!(anon.body.contains("Create an account") && anon.body.contains("20%"));
    let (_, session) = new_member(&f, "newbie@example.com").await;
    let form_page = page(&f, "/affiliates/", Some(&session)).await;
    assert!(form_page.body.contains("Apply to join") && form_page.body.contains("I agree to the programme terms"));
    let r = form(&f, "/affiliates/apply/", &session, &[("promotion", "short")]).await;
    assert!(r.flash().contains("terms"), "{}", r.location);
    let r = form(
        &f,
        "/affiliates/apply/",
        &session,
        &[("promotion", "I run a newsletter about crafts."), ("terms", "1"), ("code", "Newbie!")],
    )
    .await;
    assert!(r.flash().contains("review"), "{}", r.location);
    let a = repo::by_code(&f.state.db, "newbie").await.unwrap();
    assert_eq!(a.status, "pending");
    assert!(page(&f, "/affiliates/", Some(&session)).await.body.contains("your application is in"));
    post(&f.state, &format!("/affiliates/list/{}/status/", a.id), &cookie, &[("status", "active")]).await;
    let dash = page(&f, "/affiliates/", Some(&session)).await;
    assert!(dash.body.contains("Your referral link") && dash.body.contains("?ref=newbie"));
    assert_eq!(dash.headers.get("cache-control").and_then(|v| v.to_str().ok()), Some("private, no-store"));
    // A creative carries the affiliate's code.
    assert!(dash.body.contains("ref=newbie"));
    // Applying twice does nothing.
    assert!(form(&f, "/affiliates/apply/", &session, &[("promotion", "again and again"), ("terms", "1")])
        .await
        .flash()
        .contains("already"));
}

#[tokio::test]
async fn cloaked_links_redirect_count_and_switch_off() {
    let f = fixture().await;
    let cookie = f.session().await;
    let r = post(
        &f.state,
        "/affiliates/links/new/",
        &cookie,
        &[
            ("title", "Nice Camera"),
            ("target_url", "https://shop.example.com/cam?tag=me"),
            ("redirect", "302"),
            ("forward_params", "1"),
            ("nofollow", "1"),
        ],
    )
    .await;
    assert!(r.flash().contains("created"), "{}", r.location);
    assert!(post(
        &f.state,
        "/affiliates/links/new/",
        &cookie,
        &[("slug", "nice-camera"), ("target_url", "https://x.example.com/")]
    )
    .await
    .flash()
    .contains("already"));
    assert!(post(
        &f.state,
        "/affiliates/links/new/",
        &cookie,
        &[("slug", "bad"), ("target_url", "javascript:alert(1)")]
    )
    .await
    .flash()
    .contains("https://"));
    let go = visit(&f, "/go/nice-camera?utm_source=post&tag=evil", BROWSER, None).await;
    assert_eq!(go.status, StatusCode::FOUND);
    assert_eq!(go.location, "https://shop.example.com/cam?tag=me&utm_source=post");
    assert_eq!(go.headers.get("cache-control").and_then(|v| v.to_str().ok()), Some("no-store"));
    visit(&f, "/go/nice-camera/", "Googlebot/2.1", None).await;
    let l = repo::link_by_slug(&f.state.db, "nice-camera").await.unwrap();
    assert_eq!(l.clicks, 1, "the bot is not counted");
    // Switched off: not found.
    post(
        &f.state,
        &format!("/affiliates/links/{}/", l.id),
        &cookie,
        &[
            ("title", "Nice Camera"),
            ("slug", "nice-camera"),
            ("target_url", "https://shop.example.com/cam"),
            ("status", "disabled"),
        ],
    )
    .await;
    assert_eq!(visit(&f, "/go/nice-camera/", BROWSER, None).await.status, StatusCode::NOT_FOUND);
    // A new prefix.
    post(
        &f.state,
        &format!("/affiliates/links/{}/", l.id),
        &cookie,
        &[("title", "Nice Camera"), ("slug", "nice-camera"), ("target_url", "https://shop.example.com/cam")],
    )
    .await;
    let r = post(
        &f.state,
        "/affiliates/settings/",
        &cookie,
        &[
            ("affiliates_link_prefix", "recommends"),
            ("affiliates_links_enabled", "1"),
            ("affiliates_rate", "20"),
            ("affiliates_signup_commission", "0"),
            ("affiliates_min_payout", "50"),
        ],
    )
    .await;
    assert!(r.flash().contains("saved"), "{}", r.location);
    assert_eq!(
        visit(&f, "/recommends/nice-camera", BROWSER, None).await.status,
        StatusCode::TEMPORARY_REDIRECT,
        "the saved form had no redirect, so 307"
    );
    // The prefix may not take over the admin or another tool.
    for bad in ["ghost", "shop"] {
        assert!(post(
            &f.state,
            "/affiliates/settings/",
            &cookie,
            &[
                ("affiliates_link_prefix", bad),
                ("affiliates_rate", "20"),
                ("affiliates_signup_commission", "0"),
                ("affiliates_min_payout", "50")
            ]
        )
        .await
        .flash()
        .contains("taken"));
    }
}
