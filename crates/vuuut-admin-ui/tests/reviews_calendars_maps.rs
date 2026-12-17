//! Tools → Reviews, Calendars and Maps end to end (migration 0079): the
//! admin screens, a review added by staff and one sent by a visitor (held for
//! approval, then published in bulk), the embed and its summary; a calendar
//! with a one-off and a weekly date, its page, fragment and .ics feed; a map
//! with places, its preview and the placeholder; the editor's three cards;
//! and the apps that moved onto them.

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
    let content = std::env::temp_dir().join(format!("vuuut-rcm-{}", vuuut_core::ids::new_id()));
    std::fs::create_dir_all(content.join("files")).unwrap();
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    let owner =
        vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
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
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML)
            .unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes/atrium");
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
        redirects: Arc::new(tokio::sync::RwLock::new(Arc::new(
            vuuut_routing::redirects::Redirects::default(),
        ))),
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
    let mut request =
        Request::builder().method(method).uri(uri).header("host", HOST).header("accept", "text/html");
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
    let location =
        response.headers().get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, location, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn get(state: &vuuut_api::AppState, uri: &str, cookie: &str) -> Reply {
    send(state, "GET", uri, Some(cookie), None, None).await
}

async fn post(
    state: &vuuut_api::AppState,
    uri: &str,
    cookie: &str,
    pairs: &[(&str, &str)],
) -> Reply {
    send(state, "POST", uri, Some(cookie), Some(ORIGIN), Some(pairs)).await
}

#[allow(dead_code)]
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

async fn site_post(state: &vuuut_api::AppState, uri: &str, pairs: &[(&str, &str)]) -> Site {
    let mut s = form_urlencoded::Serializer::new(String::new());
    for (k, v) in pairs {
        s.append_pair(k, v);
    }
    let req = Request::builder()
        .method("POST")
        .uri(uri)
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("accept", "application/json")
        .header("content-type", "application/x-www-form-urlencoded");
    let response = vuuut_front::site_router(state.clone()).oneshot(req.body(Body::from(s.finish())).unwrap()).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Site { status, headers, body: String::from_utf8_lossy(&bytes).into_owned() }
}

#[tokio::test]
async fn reviews_are_added_collected_moderated_and_shown() {
    let f = fixture().await;
    let cookie = f.session().await;
    for uri in ["/reviews/", "/reviews/new/", "/reviews/settings/"] {
        assert_eq!(get(&f.state, uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }
    // Staff add a testimonial.
    let added = post(&f.state, "/reviews/new/", &cookie, &[("about", "site"), ("author", "Maya R."), ("role", "Patient"), ("rating", "5"), ("body", "Calm, kind and on time."), ("status", "published"), ("source", "google"), ("featured", "1")]).await;
    assert_eq!(added.flash(), "Review added.", "{}", added.location);
    // A visitor writes one; it waits.
    let started = (chrono::Utc::now().timestamp_millis() - 10_000).to_string();
    let sent = site_post(&f.state, "/reviews/api/submit/", &[("subject", "site"), ("rating", "4"), ("author", "Tom H."), ("email", "tom@example.test"), ("body", "Seen within the hour, clear prices."), ("t", &started), ("website_url", "")]).await;
    assert_eq!(sent.status, StatusCode::OK, "{}", sent.body);
    assert!(sent.body.contains("approved"), "{}", sent.body);
    // A bot (the trap field filled) is thanked and dropped.
    let bot = site_post(&f.state, "/reviews/api/submit/", &[("subject", "site"), ("rating", "5"), ("author", "Bot"), ("email", "b@example.test"), ("body", "Great great great great."), ("t", &started), ("website_url", "http://spam")]).await;
    assert_eq!(bot.status, StatusCode::OK);
    let all = vuuut_db::repos::reviews::list(&f.state.db, &Default::default(), 50, 0).await.unwrap();
    assert_eq!(all.len(), 2);
    let waiting: Vec<_> = all.iter().filter(|r| r.status == "pending").collect();
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].author, "Tom H.");

    // Only the published one shows, with its score.
    let block = vuuut_core::reviews::placeholder(&vuuut_core::reviews::Embed::default());
    let html = vuuut_front::reviews::expand_html(&f.state, block.clone()).await;
    assert!(html.contains("Maya R.") && !html.contains("Tom H."), "{html}");

    // Approve in bulk; both show and the average moves.
    let list = get(&f.state, "/reviews/?status=pending", &cookie).await;
    assert!(list.body.contains("Tom H."));
    let bulk = post(&f.state, "/reviews/bulk/", &cookie, &[("id", &waiting[0].id), ("action", "published"), ("back", "/vuuut/reviews/")]).await;
    assert!(bulk.flash().contains("published"), "{}", bulk.flash());
    let html = vuuut_front::reviews::expand_html(&f.state, block).await;
    assert!(html.contains("Tom H.") && html.contains("4.5"), "{html}");

    // A reply, then delete.
    let id = waiting[0].id.clone();
    let edit = get(&f.state, &format!("/reviews/{id}/"), &cookie).await;
    assert_eq!(edit.status, StatusCode::OK);
    let saved = post(&f.state, &format!("/reviews/{id}/"), &cookie, &[("about", "site"), ("author", "Tom H."), ("rating", "4"), ("body", "Seen within the hour, clear prices."), ("status", "published"), ("source", "site"), ("reply", "Thanks Tom!")]).await;
    assert_eq!(saved.flash(), "Saved.");
    assert_eq!(vuuut_db::repos::reviews::find(&f.state.db, &id).await.unwrap().unwrap().reply, "Thanks Tom!");
    let gone = post(&f.state, &format!("/reviews/{id}/delete/"), &cookie, &[]).await;
    assert_eq!(gone.flash(), "Review deleted.");

    // A writer from another site is refused.
    let foreign = send(&f.state, "POST", "/reviews/new/", Some(&cookie), Some("https://evil.test"), Some(&[("author", "X"), ("rating", "5")])).await;
    assert_eq!(foreign.status, StatusCode::FORBIDDEN);

    // The sample, and the apps' old addresses lead here.
    assert!(post(&f.state, "/reviews/sample/", &cookie, &[("kind", "dental")]).await.flash().contains("already"));
    for (old, new) in [("/lms/reviews/", "/vuuut/reviews/?about=course"), ("/podcast/reviews/", "/vuuut/reviews/?about=show"), ("/portfolio/testimonials/", "/vuuut/reviews/")] {
        assert_eq!(get(&f.state, old, &cookie).await.location, new, "{old}");
    }
}

#[tokio::test]
async fn a_calendar_has_dates_a_page_a_feed_and_an_embed() {
    let f = fixture().await;
    let cookie = f.session().await;
    assert_eq!(get(&f.state, "/calendars/", &cookie).await.status, StatusCode::OK);
    let made = post(&f.state, "/calendars/new/", &cookie, &[("name", "Holidays")]).await;
    let id = made.location.trim_start_matches("/vuuut/calendars/").split('/').next().unwrap().to_string();
    assert!(vuuut_core::ids::is_objectid(&id), "{}", made.location);
    let today = chrono::Utc::now().date_naive();
    let soon = (today + chrono::Duration::days(3)).format("%Y-%m-%d").to_string();
    let a = post(&f.state, &format!("/calendars/{id}/entries/"), &cookie, &[("title", "Founders' Day"), ("kind", "holiday"), ("starts_on", &soon), ("all_day", "1"), ("recur", "none")]).await;
    assert_eq!(a.flash(), "Date added.", "{}", a.location);
    let b = post(&f.state, &format!("/calendars/{id}/entries/"), &cookie, &[("title", "Staff meeting"), ("kind", "meeting"), ("starts_on", &soon), ("start_time", "09:30"), ("end_time", "10:00"), ("recur", "weekly")]).await;
    assert_eq!(b.flash(), "Date added.");
    let bad = post(&f.state, &format!("/calendars/{id}/entries/"), &cookie, &[("title", "Backwards"), ("starts_on", &soon), ("ends_on", "2000-01-01")]).await;
    assert!(bad.flash().contains("before it starts"));
    for uri in [format!("/calendars/{id}/"), format!("/calendars/{id}/settings/"), format!("/calendars/{id}/preview/")] {
        let r = get(&f.state, &uri, &cookie).await;
        assert_eq!(r.status, StatusCode::OK, "{uri}");
    }
    let preview = get(&f.state, &format!("/calendars/{id}/preview/"), &cookie).await;
    assert!(preview.body.contains("Founders&#x27; Day") || preview.body.contains("Founders' Day") || preview.body.contains("Founders&#39; Day"), "{}", &preview.body[..preview.body.len().min(2000)]);

    // The public page, the feed (the weekly date repeats) and the embed.
    let page = site(&f.state, "/calendars/holidays/").await;
    assert_eq!(page.status, StatusCode::OK);
    let feed = site(&f.state, "/calendars/holidays.ics").await;
    assert_eq!(feed.status, StatusCode::OK);
    assert!(feed.body.contains("BEGIN:VCALENDAR") && feed.body.contains("Staff meeting"), "{}", feed.body);
    let embed = vuuut_front::calendars::expand_html(&f.state, vuuut_core::calendars::placeholder(&id, "list").unwrap()).await;
    assert!(embed.contains("Staff meeting") && embed.contains("vcl"), "{embed}");

    // Private: no page, no feed.
    let private = post(&f.state, &format!("/calendars/{id}/settings/"), &cookie, &[("name", "Holidays"), ("slug", "holidays"), ("tint", "green"), ("default_view", "month"), ("week_start", "1")]).await;
    assert_eq!(private.flash(), "Saved.");
    assert_eq!(site(&f.state, "/calendars/holidays/").await.status, StatusCode::NOT_FOUND);
    assert_eq!(site(&f.state, "/calendars/holidays.ics").await.status, StatusCode::NOT_FOUND);

    // An app's calendar can't be deleted; this one can.
    let ims = vuuut_db::repos::ims::academic_calendar(&f.state.db).await.unwrap();
    assert!(post(&f.state, &format!("/calendars/{}/delete/", ims.id), &cookie, &[]).await.flash().contains("can't be deleted"));
    assert_eq!(post(&f.state, &format!("/calendars/{id}/delete/"), &cookie, &[]).await.flash(), "Calendar deleted.");
}

#[tokio::test]
async fn a_map_has_places_a_preview_and_an_embed() {
    let f = fixture().await;
    let cookie = f.session().await;
    for uri in ["/maps/", "/maps/settings/"] {
        assert_eq!(get(&f.state, uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }
    let made = post(&f.state, "/maps/new/", &cookie, &[("name", "Our shops"), ("source", "places")]).await;
    let id = made.location.trim_start_matches("/vuuut/maps/").split('/').next().unwrap().to_string();
    assert!(vuuut_core::ids::is_objectid(&id), "{}", made.location);
    let p1 = post(&f.state, &format!("/maps/{id}/places/"), &cookie, &[("title", "Old Town"), ("latitude", "51.5072"), ("longitude", "-0.1276"), ("address", "1 High St")]).await;
    assert_eq!(p1.flash(), "Place added.", "{}", p1.location);
    let p2 = post(&f.state, &format!("/maps/{id}/places/"), &cookie, &[("title", "Riverside"), ("latitude", "51.5"), ("longitude", "-0.1")]).await;
    assert_eq!(p2.flash(), "Place added.");
    let off = post(&f.state, &format!("/maps/{id}/places/"), &cookie, &[("title", "Nowhere"), ("latitude", "200"), ("longitude", "0")]).await;
    assert!(off.flash().contains("latitude"), "{}", off.flash());
    for uri in [format!("/maps/{id}/"), format!("/maps/{id}/settings/"), format!("/maps/{id}/preview/")] {
        assert_eq!(get(&f.state, &uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }
    let embed = vuuut_front::maps::expand_html(&f.state, format!("<p>x</p>{}", vuuut_core::maps::placeholder("our-shops").unwrap())).await;
    assert!(embed.contains("class=\"vmp") && embed.contains("Old Town") && embed.contains("Riverside"), "{embed}");
    assert!(embed.contains("/maps/assets/"), "the runtime is added once: {embed}");
    // One point, as the apps draw it.
    let point = vuuut_front::maps::expand_html(&f.state, vuuut_core::maps::point_placeholder(48.8566, 2.3522, 15, "Café <b>")).await;
    assert!(point.contains("48.8566") && !point.contains("<b>"), "{point}");
    // Draft maps draw nothing.
    let draft = post(&f.state, &format!("/maps/{id}/settings/"), &cookie, &[("name", "Our shops"), ("slug", "our-shops"), ("status", "draft"), ("source", "places"), ("height", "400")]).await;
    assert_eq!(draft.flash(), "Saved.");
    let none = vuuut_front::maps::expand_html(&f.state, vuuut_core::maps::placeholder("our-shops").unwrap()).await;
    assert!(!none.contains("Old Town"), "{none}");
    assert_eq!(post(&f.state, &format!("/maps/{id}/delete/"), &cookie, &[]).await.flash(), "Map deleted.");
}

#[tokio::test]
async fn the_editor_offers_the_three_cards() {
    let f = fixture().await;
    let cookie = f.session().await;
    post(&f.state, "/calendars/new/", &cookie, &[("name", "Term dates")]).await;
    post(&f.state, "/maps/new/", &cookie, &[("name", "Find us"), ("source", "places")]).await;
    let editor = get(&f.state, "/posts/new/", &cookie).await;
    assert_eq!(editor.status, StatusCode::OK);
    assert!(editor.body.contains("koenig-vuuut-tools.js"));
    assert!(editor.body.contains("reviewTargets") && editor.body.contains("Term dates") && editor.body.contains("Find us"));
    // The cards' saved form renders to the placeholders the site swaps.
    let lexical = serde_json::json!({"root": {"children": [
        {"type": "vuuut-reviews", "of": "site", "layout": "list", "limit": 3, "min": 4, "summary": true, "form": true},
        {"type": "vuuut-calendar", "calendarId": "0123456789abcdef01234567", "view": "agenda"},
        {"type": "vuuut-map", "mapId": "0123456789abcdef01234567"}
    ]}});
    let html = vuuut_render::lexical::to_html(&lexical.to_string());
    assert!(html.contains(r#"data-reviews="site" data-layout="list" data-limit="3" data-min="4" data-show="summary form""#), "{html}");
    assert!(html.contains(r#"data-calendar="0123456789abcdef01234567" data-view="agenda""#), "{html}");
    assert!(html.contains(r#"data-map="0123456789abcdef01234567""#), "{html}");
}
