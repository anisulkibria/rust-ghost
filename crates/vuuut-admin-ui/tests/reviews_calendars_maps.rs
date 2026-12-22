//! Tools → Reviews, Calendars and Maps end to end (migration 0079): the
//! admin screens, a review added by staff and one sent by a visitor (held for
//! approval, then published in bulk), the embed and its summary; a calendar
//! with a one-off and a weekly date, its page, fragment and .ics feed; a map
//! with places, its preview and the placeholder; the editor's three cards;
//! and the apps that moved onto them.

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
    let response =
        vuuut_front::site_router(state.clone()).oneshot(req.body(Body::from(s.finish())).unwrap()).await.unwrap();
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
    let added = post(
        &f.state,
        "/reviews/new/",
        &cookie,
        &[
            ("about", "site"),
            ("author", "Maya R."),
            ("role", "Patient"),
            ("rating", "5"),
            ("body", "Calm, kind and on time."),
            ("status", "published"),
            ("source", "google"),
            ("featured", "1"),
        ],
    )
    .await;
    assert_eq!(added.flash(), "Review added.", "{}", added.location);
    // A visitor writes one; it waits.
    let started = (chrono::Utc::now().timestamp_millis() - 10_000).to_string();
    let sent = site_post(
        &f.state,
        "/reviews/api/submit/",
        &[
            ("subject", "site"),
            ("rating", "4"),
            ("author", "Tom H."),
            ("email", "tom@example.test"),
            ("body", "Seen within the hour, clear prices."),
            ("t", &started),
            ("website_url", ""),
        ],
    )
    .await;
    assert_eq!(sent.status, StatusCode::OK, "{}", sent.body);
    assert!(sent.body.contains("approved"), "{}", sent.body);
    // A bot (the trap field filled) is thanked and dropped.
    let bot = site_post(
        &f.state,
        "/reviews/api/submit/",
        &[
            ("subject", "site"),
            ("rating", "5"),
            ("author", "Bot"),
            ("email", "b@example.test"),
            ("body", "Great great great great."),
            ("t", &started),
            ("website_url", "http://spam"),
        ],
    )
    .await;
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
    let bulk = post(
        &f.state,
        "/reviews/bulk/",
        &cookie,
        &[("id", &waiting[0].id), ("action", "published"), ("back", "/vuuut/reviews/")],
    )
    .await;
    assert!(bulk.flash().contains("published"), "{}", bulk.flash());
    let html = vuuut_front::reviews::expand_html(&f.state, block).await;
    assert!(html.contains("Tom H.") && html.contains("4.5"), "{html}");

    // A reply, then delete.
    let id = waiting[0].id.clone();
    let edit = get(&f.state, &format!("/reviews/{id}/"), &cookie).await;
    assert_eq!(edit.status, StatusCode::OK);
    let saved = post(
        &f.state,
        &format!("/reviews/{id}/"),
        &cookie,
        &[
            ("about", "site"),
            ("author", "Tom H."),
            ("rating", "4"),
            ("body", "Seen within the hour, clear prices."),
            ("status", "published"),
            ("source", "site"),
            ("reply", "Thanks Tom!"),
        ],
    )
    .await;
    assert_eq!(saved.flash(), "Saved.");
    assert_eq!(vuuut_db::repos::reviews::find(&f.state.db, &id).await.unwrap().unwrap().reply, "Thanks Tom!");
    let gone = post(&f.state, &format!("/reviews/{id}/delete/"), &cookie, &[]).await;
    assert_eq!(gone.flash(), "Review deleted.");

    // A writer from another site is refused.
    let foreign = send(
        &f.state,
        "POST",
        "/reviews/new/",
        Some(&cookie),
        Some("https://evil.test"),
        Some(&[("author", "X"), ("rating", "5")]),
    )
    .await;
    assert_eq!(foreign.status, StatusCode::FORBIDDEN);

    // The sample; and each app shows its own reviews inside itself, with every
    // link and form staying there.
    assert!(post(&f.state, "/reviews/sample/", &cookie, &[("kind", "dental")]).await.flash().contains("already"));
    for uri in ["/lms/reviews/", "/podcast/reviews/", "/portfolio/testimonials/"] {
        let own = get(&f.state, uri, &cookie).await;
        assert_eq!(own.status, StatusCode::OK, "{uri}");
        assert!(own.body.contains(r#"class="app-nav""#) && !own.body.contains(r#""/vuuut/reviews/"#), "{uri}");
    }
    let saved = post(
        &f.state,
        "/portfolio/testimonials/new/",
        &cookie,
        &[("author", "Nadia"), ("rating", "5"), ("body", "Lovely work."), ("status", "published")],
    )
    .await;
    assert!(saved.location.starts_with("/vuuut/portfolio/testimonials/"), "{}", saved.location);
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
    let a = post(
        &f.state,
        &format!("/calendars/{id}/entries/"),
        &cookie,
        &[("title", "Founders' Day"), ("kind", "holiday"), ("starts_on", &soon), ("all_day", "1"), ("recur", "none")],
    )
    .await;
    assert_eq!(a.flash(), "Date added.", "{}", a.location);
    let b = post(
        &f.state,
        &format!("/calendars/{id}/entries/"),
        &cookie,
        &[
            ("title", "Staff meeting"),
            ("kind", "meeting"),
            ("starts_on", &soon),
            ("start_time", "09:30"),
            ("end_time", "10:00"),
            ("recur", "weekly"),
        ],
    )
    .await;
    assert_eq!(b.flash(), "Date added.");
    let bad = post(
        &f.state,
        &format!("/calendars/{id}/entries/"),
        &cookie,
        &[("title", "Backwards"), ("starts_on", &soon), ("ends_on", "2000-01-01")],
    )
    .await;
    assert!(bad.flash().contains("before it starts"));
    for uri in [format!("/calendars/{id}/"), format!("/calendars/{id}/settings/"), format!("/calendars/{id}/preview/")]
    {
        let r = get(&f.state, &uri, &cookie).await;
        assert_eq!(r.status, StatusCode::OK, "{uri}");
    }
    let preview = get(&f.state, &format!("/calendars/{id}/preview/"), &cookie).await;
    assert!(
        preview.body.contains("Founders&#x27; Day")
            || preview.body.contains("Founders' Day")
            || preview.body.contains("Founders&#39; Day"),
        "{}",
        &preview.body[..preview.body.len().min(2000)]
    );

    // The public page, the feed (the weekly date repeats) and the embed.
    let page = site(&f.state, "/calendars/holidays/").await;
    assert_eq!(page.status, StatusCode::OK);
    let feed = site(&f.state, "/calendars/holidays.ics").await;
    assert_eq!(feed.status, StatusCode::OK);
    assert!(feed.body.contains("BEGIN:VCALENDAR") && feed.body.contains("Staff meeting"), "{}", feed.body);
    let embed =
        vuuut_front::calendars::expand_html(&f.state, vuuut_core::calendars::placeholder(&id, "list").unwrap()).await;
    assert!(embed.contains("Staff meeting") && embed.contains("vcl"), "{embed}");

    // Private: no page, no feed.
    let private = post(
        &f.state,
        &format!("/calendars/{id}/settings/"),
        &cookie,
        &[
            ("name", "Holidays"),
            ("slug", "holidays"),
            ("tint", "green"),
            ("default_view", "month"),
            ("week_start", "1"),
        ],
    )
    .await;
    assert_eq!(private.flash(), "Saved.");
    assert_eq!(site(&f.state, "/calendars/holidays/").await.status, StatusCode::NOT_FOUND);
    assert_eq!(site(&f.state, "/calendars/holidays.ics").await.status, StatusCode::NOT_FOUND);

    // An app's calendar can't be deleted; this one can.
    let ims = vuuut_db::repos::ims::academic_calendar(&f.state.db).await.unwrap();
    assert!(post(&f.state, &format!("/calendars/{}/delete/", ims.id), &cookie, &[])
        .await
        .flash()
        .contains("can't be deleted"));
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
    let p1 = post(
        &f.state,
        &format!("/maps/{id}/places/"),
        &cookie,
        &[("title", "Old Town"), ("latitude", "51.5072"), ("longitude", "-0.1276"), ("address", "1 High St")],
    )
    .await;
    assert_eq!(p1.flash(), "Place added.", "{}", p1.location);
    let p2 = post(
        &f.state,
        &format!("/maps/{id}/places/"),
        &cookie,
        &[("title", "Riverside"), ("latitude", "51.5"), ("longitude", "-0.1")],
    )
    .await;
    assert_eq!(p2.flash(), "Place added.");
    let off = post(
        &f.state,
        &format!("/maps/{id}/places/"),
        &cookie,
        &[("title", "Nowhere"), ("latitude", "200"), ("longitude", "0")],
    )
    .await;
    assert!(off.flash().contains("latitude"), "{}", off.flash());
    for uri in [format!("/maps/{id}/"), format!("/maps/{id}/settings/"), format!("/maps/{id}/preview/")] {
        assert_eq!(get(&f.state, &uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }
    let embed = vuuut_front::maps::expand_html(
        &f.state,
        format!("<p>x</p>{}", vuuut_core::maps::placeholder("our-shops").unwrap()),
    )
    .await;
    assert!(embed.contains("class=\"vmp") && embed.contains("Old Town") && embed.contains("Riverside"), "{embed}");
    assert!(embed.contains("/maps/assets/"), "the runtime is added once: {embed}");
    // One point, as the apps draw it.
    let point =
        vuuut_front::maps::expand_html(&f.state, vuuut_core::maps::point_placeholder(48.8566, 2.3522, 15, "Café <b>"))
            .await;
    assert!(point.contains("48.8566") && !point.contains("<b>"), "{point}");
    // Draft maps draw nothing.
    let draft = post(
        &f.state,
        &format!("/maps/{id}/settings/"),
        &cookie,
        &[("name", "Our shops"), ("slug", "our-shops"), ("status", "draft"), ("source", "places"), ("height", "400")],
    )
    .await;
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
    assert!(editor.body.contains("veditor-vuuut-tools.js"));
    assert!(
        editor.body.contains("reviewTargets") && editor.body.contains("Term dates") && editor.body.contains("Find us")
    );
    // The cards' saved form renders to the placeholders the site swaps.
    let lexical = serde_json::json!({"root": {"children": [
        {"type": "vuuut-reviews", "of": "site", "layout": "list", "limit": 3, "min": 4, "summary": true, "form": true},
        {"type": "vuuut-calendar", "calendarId": "0123456789abcdef01234567", "view": "agenda"},
        {"type": "vuuut-map", "mapId": "0123456789abcdef01234567"}
    ]}});
    let html = vuuut_render::lexical::to_html(&lexical.to_string());
    assert!(
        html.contains(r#"data-reviews="site" data-layout="list" data-limit="3" data-min="4" data-show="summary form""#),
        "{html}"
    );
    assert!(html.contains(r#"data-calendar="0123456789abcdef01234567" data-view="agenda""#), "{html}");
    assert!(html.contains(r#"data-map="0123456789abcdef01234567""#), "{html}");
}

#[tokio::test]
async fn apps_file_their_events_and_bookings_in_calendars_and_all_calendars_shows_everything() {
    let f = fixture().await;
    let cookie = f.session().await;
    let cal_named = |name: &'static str| {
        let db = f.state.db.clone();
        async move { vuuut_db::repos::calendars::list(&db).await.unwrap().into_iter().find(|c| c.name == name) }
    };

    // A service names a calendar that does not exist yet: "New calendar…"
    // makes it in Calendars & Schedules.
    let svc = post(
        &f.state,
        "/booking/services/new/",
        &cookie,
        &[
            ("name", "Check-up"),
            ("duration_minutes", "30"),
            ("price", ""),
            ("status", "active"),
            ("calendar_id", "__new"),
            ("calendar_id__name", "Clinic rota"),
        ],
    )
    .await;
    assert_eq!(svc.flash(), "Service created.", "{}", svc.location);
    let clinic = cal_named("Clinic rota").await.expect("made from the service editor");
    let svc_id = svc.location.trim_start_matches("/vuuut/booking/services/").split('/').next().unwrap().to_string();
    assert_eq!(vuuut_db::repos::calendars::service_calendar(&f.state.db, &svc_id).await, clinic.id);
    // A new name with nothing typed is refused, not filed nowhere.
    let unnamed = post(
        &f.state,
        "/booking/services/new/",
        &cookie,
        &[("name", "Clean"), ("price", ""), ("calendar_id", "__new")],
    )
    .await;
    assert!(unnamed.flash().contains("Name the new calendar"), "{}", unnamed.flash());

    // A staff booking for it lands in the service's calendar…
    let day = (chrono::Utc::now() + chrono::Duration::days(2)).format("%Y-%m-%d").to_string();
    let booked = post(
        &f.state,
        "/booking/bookings/new/",
        &cookie,
        &[
            ("service_id", &svc_id),
            ("date", &day),
            ("time", "10:00"),
            ("seats", "1"),
            ("name", "Grace Hopper"),
            ("email", "grace@example.org"),
            ("calendar_id", ""),
        ],
    )
    .await;
    assert_eq!(booked.flash(), "Booking created.", "{}", booked.location);
    let booking_id =
        booked.location.trim_start_matches("/vuuut/booking/bookings/").split('/').next().unwrap().to_string();
    assert_eq!(vuuut_db::repos::calendars::booking_calendar(&f.state.db, &booking_id).await, clinic.id);
    // …the booking editor offers the calendars, and its public calendar shows
    // the service and the time — never who booked.
    let editor = get(&f.state, &format!("/booking/bookings/{booking_id}/"), &cookie).await;
    assert!(
        editor.body.contains(r#"name="calendar_id""#)
            && editor.body.contains("New calendar…")
            && editor.body.contains("Clinic rota")
    );
    let public = vuuut_front::calendars::upcoming(&f.state, &clinic, 10).await;
    assert!(public.iter().any(|i| i.title == "Check-up" && i.kind == "booking"), "{public:?}");
    assert!(public.iter().all(|i| !i.title.contains("Grace") && !i.summary.contains("Grace")));

    // The tool's list says what each calendar holds, and filters by app.
    let list = get(&f.state, "/calendars/?app=booking", &cookie).await;
    assert!(
        list.body.contains("Clinic rota") && list.body.contains("1 booking") && list.body.contains("1 service"),
        "{}",
        &list.body[..list.body.len().min(3000)]
    );
    assert!(list.body.contains("Calendars &amp; Schedules"));

    // All calendars: the month and the week, with the booking and who booked
    // (staff only), and the apps' old Calendar tabs lead there.
    let month = get(&f.state, "/calendars/all/", &cookie).await;
    assert_eq!(month.status, StatusCode::OK);
    assert!(
        month.body.contains("Grace Hopper")
            && month.body.contains(&format!("/vuuut/calendars/{}/?booking={booking_id}", clinic.id)),
        "opens in its calendar's page"
    );
    let week = get(&f.state, &format!("/calendars/all/?view=week&app=booking&week={day}"), &cookie).await;
    assert!(week.body.contains("bk-ev") && week.body.contains("Grace Hopper"));
    let other = get(&f.state, &format!("/calendars/all/?calendar={}&app=events", clinic.id), &cookie).await;
    assert!(!other.body.contains("Grace Hopper"), "the Events filter leaves bookings out");
    // Booking's own Calendar is this one, inside the app: its week, its
    // bookings, and links that open them there.
    let own = get(&f.state, &format!("/booking/calendar/?week={day}"), &cookie).await;
    assert!(own.body.contains("bk-ev") && own.body.contains("Grace Hopper"), "{}", own.location);
    assert!(own.body.contains(&format!("/vuuut/booking/bookings/{booking_id}/")));
    assert!(own.body.contains(r#"class="app-nav""#) && !own.body.contains("/vuuut/calendars/"));
    assert_eq!(get(&f.state, "/events/calendars/", &cookie).await.location, "/vuuut/calendars/?app=events");

    // The calendar's own page lists what the apps filed in it, with a way in.
    let page = get(&f.state, &format!("/calendars/{}/", clinic.id), &cookie).await;
    assert!(
        page.body.contains("Bookings · next three months") && page.body.contains(&format!("?booking={booking_id}")),
        "{}",
        &page.body[..page.body.len().min(4000)]
    );
    // Its own dates are scheduled with the event's "When": every 2 weeks on
    // Mon and Wed, 3 times, in another zone.
    let added = post(
        &f.state,
        &format!("/calendars/{}/entries/", clinic.id),
        &cookie,
        &[
            ("title", "Late clinic"),
            ("kind", "event"),
            ("start_date", "2030-01-07"),
            ("start_time", "18:00"),
            ("end_time", "20:00"),
            ("timezone", "Asia/Dhaka"),
            ("repeat", "weekly"),
            ("repeat_interval", "2"),
            ("repeat_days", "0"),
            ("repeat_days", "2"),
            ("repeat_end", "count"),
            ("repeat_count", "3"),
            ("exdates", ""),
        ],
    )
    .await;
    assert_eq!(added.flash(), "Date added.", "{}", added.location);
    let row = vuuut_db::repos::calendars::entries(&f.state.db, &clinic.id)
        .await
        .into_iter()
        .find(|e| e.title == "Late clinic")
        .unwrap();
    assert_eq!(row.timezone, "Asia/Dhaka");
    let e = row.entry().unwrap();
    assert_eq!(
        e.occurrences(
            chrono::NaiveDate::from_ymd_opt(2030, 1, 1).unwrap(),
            chrono::NaiveDate::from_ymd_opt(2030, 12, 31).unwrap()
        )
        .len(),
        3
    );
    let editing = get(&f.state, &format!("/calendars/{}/?entry={}", clinic.id, row.id), &cookie).await;
    assert!(
        editing.body.contains(r#"data-when"#)
            && editing.body.contains(r#"name="repeat_days" value="2" checked"#)
            && editing.body.contains("every 2 weeks on mon, wed, 3 times"),
        "the same When panel as an event"
    );
    let ev_editor = get(&f.state, "/events/new/", &cookie).await;
    assert!(ev_editor.body.contains("data-when"), "events use the same panel");

    // Everything filed here is edited here: the booking opens in this page's
    // form, which posts to Booking's own save and comes back.
    let open = get(&f.state, &format!("/calendars/{}/?booking={booking_id}", clinic.id), &cookie).await;
    assert!(
        open.body.contains(&format!(r#"action="/vuuut/booking/bookings/{booking_id}/?return_to="#)),
        "the booking's form is here"
    );
    let ret: String = form_urlencoded::byte_serialize(
        format!("/vuuut/calendars/{}/?booking={booking_id}#cl-entry", clinic.id).as_bytes(),
    )
    .collect();
    let moved = post(
        &f.state,
        &format!("/booking/bookings/{booking_id}/?return_to={ret}"),
        &cookie,
        &[
            ("calendar_id", &clinic.id),
            ("date", &day),
            ("time", "11:00"),
            ("staff_id", ""),
            ("name", "Grace Hopper"),
            ("email", "grace@example.org"),
            ("phone", ""),
            ("notes", ""),
            ("status", "confirmed"),
            ("payment_status", "none"),
            ("internal_note", "Prefers mornings"),
        ],
    )
    .await;
    assert!(
        moved.location.starts_with(&format!("/vuuut/calendars/{}/?booking={booking_id}", clinic.id)),
        "{} {}",
        moved.location,
        moved.flash()
    );
    assert_eq!(moved.flash(), "Saved — the booking has moved.");
    // An event made here is in Events, filed here, and edited here.
    let made = post(
        &f.state,
        &format!("/calendars/{}/events/new/", clinic.id),
        &cookie,
        &[
            ("title", "Open evening"),
            ("summary", "Meet the team"),
            ("status", "published"),
            ("registration", "none"),
            ("start_date", "2030-03-04"),
            ("start_time", "18:00"),
            ("end_date", "2030-03-04"),
            ("end_time", "20:00"),
            ("repeat", "none"),
        ],
    )
    .await;
    assert_eq!(made.flash(), "Event added to this calendar.", "{}", made.location);
    let ev = made.location.split("?event=").nth(1).unwrap().split(['#', '&']).next().unwrap().to_string();
    let e = vuuut_db::repos::events::find_event(&f.state.db, &ev).await.unwrap();
    assert_eq!(e.calendar_id.as_deref(), Some(clinic.id.as_str()));
    let editing = get(&f.state, &format!("/calendars/{}/?event={ev}", clinic.id), &cookie).await;
    assert!(
        editing.body.contains("Edit this event")
            && editing.body.contains("data-when")
            && editing.body.contains("Open evening")
    );
    let saved = post(
        &f.state,
        &format!("/calendars/{}/events/{ev}/", clinic.id),
        &cookie,
        &[
            ("title", "Open evening (new time)"),
            ("summary", "Meet the team"),
            ("start_date", "2030-03-05"),
            ("start_time", "19:00"),
            ("end_date", "2030-03-05"),
            ("end_time", "21:00"),
            ("repeat", "weekly"),
            ("repeat_interval", "1"),
            ("repeat_days", "1"),
            ("repeat_end", "count"),
            ("repeat_count", "3"),
        ],
    )
    .await;
    assert_eq!(saved.flash(), "Saved.", "{}", saved.location);
    let e = vuuut_db::repos::events::find_event(&f.state.db, &ev).await.unwrap();
    assert_eq!(e.title, "Open evening (new time)");
    assert!(e.is_series() && e.summary == "Meet the team");
    // Out of the calendar, still in Events; then deleted through Events,
    // back to the calendar.
    assert_eq!(
        post(&f.state, &format!("/calendars/{}/events/{ev}/unfile/", clinic.id), &cookie, &[]).await.flash(),
        "Taken out of this calendar. It is still in Events."
    );
    assert!(vuuut_db::repos::events::find_event(&f.state.db, &ev).await.unwrap().calendar_id.is_none());
    let back: String = form_urlencoded::byte_serialize(format!("/vuuut/calendars/{}/", clinic.id).as_bytes()).collect();
    let gone = post(&f.state, &format!("/events/{ev}/delete/?return_to={back}"), &cookie, &[]).await;
    assert!(gone.location.starts_with(&format!("/vuuut/calendars/{}/", clinic.id)), "{}", gone.location);
    // return_to only ever goes to an admin page.
    let evil =
        post(&f.state, "/events/aaaaaaaaaaaaaaaaaaaaaaaa/delete/?return_to=https%3A%2F%2Fevil.test%2F", &cookie, &[])
            .await;
    assert!(evil.location.starts_with("/vuuut/"), "{}", evil.location);

    // Deleting the calendar keeps the booking, filed nowhere.
    assert_eq!(
        post(&f.state, &format!("/calendars/{}/delete/", clinic.id), &cookie, &[]).await.flash(),
        "Calendar deleted."
    );
    assert_eq!(vuuut_db::repos::calendars::booking_calendar(&f.state.db, &booking_id).await, "");
    assert!(vuuut_db::repos::booking::find_booking(&f.state.db, &booking_id).await.is_some());
}

#[tokio::test]
async fn apps_put_their_places_on_maps_from_their_editors() {
    let f = fixture().await;
    let cookie = f.session().await;
    // Every located app's editor offers the field.
    for uri in ["/directories/listings/new/", "/properties/listings/new/", "/events/venues/"] {
        let r = get(&f.state, uri, &cookie).await;
        assert_eq!(r.status, StatusCode::OK, "{uri}");
        assert!(r.body.contains(r#"name="map_id""#) && r.body.contains("New map…"), "{uri} has no map field");
    }
    // A venue names a new map; the map is made in Tools → Maps with the venue on it.
    let added = post(
        &f.state,
        "/events/venues/",
        &cookie,
        &[
            ("name", "The Hall"),
            ("city", "Bath"),
            ("latitude", "51.38"),
            ("longitude", "-2.36"),
            ("map_id", "__new"),
            ("map_id__name", "Where we meet"),
        ],
    )
    .await;
    assert!(added.flash().contains("added"), "{}", added.flash());
    let map = vuuut_db::repos::maps::list(&f.state.db)
        .await
        .unwrap()
        .into_iter()
        .find(|m| m.name == "Where we meet")
        .expect("made from the venue form");
    let venue = vuuut_db::repos::events::venues(&f.state.db).await.remove(0);
    assert_eq!(vuuut_db::repos::maps::item_map(&f.state.db, "venues", &venue.id).await, map.id);
    let pins = vuuut_front::maps::pins(&f.state, &map).await;
    assert_eq!(pins.len(), 1);
    assert!(pins[0].title == "The Hall" && pins[0].url.contains(&venue.slug), "{:?}", pins[0]);
    // The map's own screen lists it, pointing back at the venue.
    let page = get(&f.state, &format!("/maps/{}/", map.id), &cookie).await;
    assert!(page.body.contains("The Hall") && page.body.contains(&format!("?item=venues:{}", venue.id)));
    // It moves with the venue: no position, no pin — still on the map's list.
    let saved = post(
        &f.state,
        &format!("/events/venues/{}/", venue.id),
        &cookie,
        &[("name", "The Hall"), ("city", "Bath"), ("map_id", &map.id)],
    )
    .await;
    assert!(saved.flash().contains("saved"), "{}", saved.flash());
    assert!(vuuut_front::maps::pins(&f.state, &map).await.is_empty());
    assert!(get(&f.state, &format!("/maps/{}/", map.id), &cookie).await.body.contains("not on the map now"));
    // No map, then deleted: off every map.
    post(&f.state, &format!("/events/venues/{}/", venue.id), &cookie, &[("name", "The Hall"), ("map_id", "")]).await;
    assert_eq!(vuuut_db::repos::maps::item_map(&f.state.db, "venues", &venue.id).await, "");
    post(&f.state, &format!("/events/venues/{}/", venue.id), &cookie, &[("name", "The Hall"), ("map_id", &map.id)])
        .await;
    post(&f.state, &format!("/events/venues/{}/delete/", venue.id), &cookie, &[]).await;
    assert!(vuuut_db::repos::maps::places(&f.state.db, &map.id).await.is_empty());
}

#[tokio::test]
async fn an_apps_editor_takes_reviews_that_exist_or_writes_new_ones() {
    let f = fixture().await;
    let cookie = f.session().await;
    let svc =
        post(&f.state, "/booking/services/new/", &cookie, &[("name", "Check-up"), ("price", ""), ("status", "active")])
            .await;
    let id = svc.location.trim_start_matches("/vuuut/booking/services/").split('/').next().unwrap().to_string();
    let here = format!("/vuuut/booking/services/{id}/");
    // A testimonial about the business as a whole.
    let made = post(
        &f.state,
        "/reviews/new/",
        &cookie,
        &[
            ("author", "Ada Lovelace"),
            ("rating", "5"),
            ("body", "Gentle and quick."),
            ("about", "site"),
            ("status", "published"),
            ("source", "direct"),
        ],
    )
    .await;
    assert_eq!(made.flash(), "Review added.", "{}", made.location);
    let rid = vuuut_db::repos::reviews::list(&f.state.db, &Default::default(), 10, 0).await.unwrap().remove(0).id;

    // The service's editor has the card, with both ways to add.
    let editor = get(&f.state, &format!("/booking/services/{id}/"), &cookie).await;
    assert!(editor.body.contains("No reviews yet."));
    assert!(
        editor.body.contains(&format!("/vuuut/reviews/?attach=service:{id}&amp;back="))
            && editor.body.contains(&format!("/vuuut/reviews/new/?about=service:{id}&amp;back="))
    );

    // Choosing mode in the tool: Add moves the testimonial onto the service.
    let choosing = get(&f.state, &format!("/reviews/?attach=service:{id}&back={here}"), &cookie).await;
    assert!(
        choosing.body.contains("Choosing reviews for")
            && choosing.body.contains("Check-up")
            && choosing.body.contains(&format!("/vuuut/reviews/{rid}/attach/"))
    );
    assert!(choosing.body.contains(&format!(r#"href="{here}""#)), "Done goes back to the editor");
    let added = post(
        &f.state,
        &format!("/reviews/{rid}/attach/"),
        &cookie,
        &[("about", &format!("service:{id}")), ("next", "/vuuut/reviews/")],
    )
    .await;
    assert_eq!(added.flash(), "Review added.");
    let r = vuuut_db::repos::reviews::find(&f.state.db, &rid).await.unwrap().unwrap();
    assert_eq!((r.subject.as_str(), r.subject_id.as_str()), ("service", id.as_str()));
    assert!(get(&f.state, &format!("/booking/services/{id}/"), &cookie).await.body.contains("Ada Lovelace"));
    // Nothing that is not an admin address is a place to go back to.
    let evil = post(
        &f.state,
        &format!("/reviews/{rid}/attach/"),
        &cookie,
        &[("about", &format!("service:{id}")), ("next", "https://evil.example/")],
    )
    .await;
    assert!(evil.location.starts_with("/vuuut/reviews/"), "{}", evil.location);

    // A new one written from the editor comes back to it.
    let new_one = post(
        &f.state,
        &format!("/reviews/new/?back={}", here.replace('/', "%2F")),
        &cookie,
        &[
            ("author", "Grace"),
            ("rating", "4"),
            ("body", "On time."),
            ("about", &format!("service:{id}")),
            ("status", "published"),
            ("source", "direct"),
        ],
    )
    .await;
    assert!(new_one.location.starts_with(&here), "{}", new_one.location);
    assert_eq!(vuuut_db::repos::reviews::summary(&f.state.db, Some("service"), Some(&id)).await.count, 2);
}

#[tokio::test]
async fn maps_and_places_holds_the_apps_maps_and_moves_their_places() {
    let f = fixture().await;
    let cookie = f.session().await;
    // A located listing: the tool brings a Directory listings map, once.
    let listing = post(
        &f.state,
        "/directories/listings/new/",
        &cookie,
        &[
            ("title", "Corner Bakery"),
            ("status", "published"),
            ("latitude", "51.5"),
            ("longitude", "-0.12"),
            ("address", "1 High St"),
            ("location", "London"),
        ],
    )
    .await;
    assert_eq!(listing.status, StatusCode::SEE_OTHER, "{}", listing.flash());
    let lid =
        listing.location.trim_start_matches("/vuuut/directories/listings/").split('/').next().unwrap().to_string();
    let hub = get(&f.state, "/maps/", &cookie).await;
    assert!(
        hub.body.contains("Maps &amp; Places") && hub.body.contains("Directory listings"),
        "the app's map is there"
    );
    let maps = vuuut_db::repos::maps::list(&f.state.db).await.unwrap();
    let m = maps.iter().find(|m| m.source == "listings").expect("made").clone();
    // Deleted, it stays deleted.
    post(&f.state, &format!("/maps/{}/delete/", m.id), &cookie, &[]).await;
    get(&f.state, "/maps/", &cookie).await;
    assert!(
        !vuuut_db::repos::maps::list(&f.state.db).await.unwrap().iter().any(|x| x.source == "listings"),
        "not made again"
    );
    // A map of the listings, and the listing moved from it.
    let made = post(&f.state, "/maps/new/", &cookie, &[("name", "Shops"), ("source", "listings")]).await;
    let mid = made.location.trim_start_matches("/vuuut/maps/").split('/').next().unwrap().to_string();
    let page = get(&f.state, &format!("/maps/{mid}/?item=listings:{lid}"), &cookie).await;
    assert!(page.body.contains("Save location") && page.body.contains("Corner Bakery"), "the listing opens here");
    let saved = post(
        &f.state,
        &format!("/maps/{mid}/items/listings/{lid}/"),
        &cookie,
        &[("address", "2 Market Sq"), ("town", "Bath"), ("latitude", "51.38"), ("longitude", "-2.36")],
    )
    .await;
    assert_eq!(saved.flash(), "Location saved.", "{}", saved.location);
    let row = vuuut_db::repos::maps::app_row(&f.state.db, "listings", &lid).await.unwrap();
    assert_eq!((row.street.as_str(), row.town.as_str(), row.latitude.as_str()), ("2 Market Sq", "Bath", "51.38"));
    assert!(post(
        &f.state,
        &format!("/maps/{mid}/items/listings/{lid}/"),
        &cookie,
        &[("latitude", "123"), ("longitude", "0")]
    )
    .await
    .flash()
    .contains("latitude"));
}
