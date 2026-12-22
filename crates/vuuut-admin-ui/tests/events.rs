//! Tools → Events end to end, through the real admin and public routers:
//! set up a calendar and a venue, build a ticketed event with a hostile
//! title and a small capacity, switch the events page on, then sign up the
//! way visitors do until it is full and the waitlist takes over; cancel a
//! place and watch the waitlist move up; check someone in at the door; read
//! the month view, the feeds and the CSV; build a weekly series and sign up
//! to one session. Refusals first.
//!
//! The fixture loads the bundled Wayletter theme, which has no `events/*.hbs`,
//! so the tool's own markup is what renders.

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
        ("title".into(), serde_json::json!("Events test")),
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

fn id_from(location: &str, prefix: &str) -> String {
    location.split(prefix).nth(1).unwrap_or("").split(['/', '?']).next().unwrap_or("").to_string()
}

const SITE: &[(&str, &str)] = &[("origin", ORIGIN)];

async fn sign_up(f: &Fixture, slug: &str, at: i64, fields: &[(&str, &str)]) -> Reply {
    let at = at.to_string();
    let mut form: Vec<(&str, &str)> = vec![("t", "0"), ("at", at.as_str())];
    form.extend_from_slice(fields);
    site(&f.state, "POST", &format!("/events/{slug}/"), SITE, Some(&form)).await
}

#[tokio::test]
async fn the_tool_is_closed_to_anyone_who_is_not_signed_in_staff_and_writes_need_the_admin_origin() {
    let f = fixture().await;
    let author = f.author_session().await;
    for uri in [
        "/events/",
        "/events/calendar/",
        "/events/all/",
        "/events/new/",
        "/events/registrations/",
        "/events/calendars/",
        "/events/venues/",
        "/events/settings/",
        "/events/export.csv",
    ] {
        let anon = admin(&f.state, "GET", uri, None, None, None).await;
        assert!(anon.status.is_redirection() || anon.status == StatusCode::FORBIDDEN, "{uri}: {}", anon.status);
        assert_ne!(get(&f.state, uri, &author).await.status, StatusCode::OK, "{uri} opened for an Author");
    }
    let cookie = f.session().await;
    let forged = admin(
        &f.state,
        "POST",
        "/events/new/",
        Some(&cookie),
        Some("https://elsewhere.example"),
        Some(&[("title", "Nope"), ("start_date", "2030-01-01")]),
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
    assert!(vuuut_db::repos::events::events(&f.state.db, false).await.is_empty());
    // Off by default: no public pages, no feed.
    assert_eq!(site(&f.state, "GET", "/events/", &[], None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(site(&f.state, "GET", "/events/feed.ics", &[], None).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_event_is_built_sold_out_waitlisted_checked_in_and_exported() {
    use vuuut_db::repos::events as repo;
    let f = fixture().await;
    let cookie = f.session().await;

    // Every screen renders on an empty tool.
    for uri in
        ["/events/", "/events/all/", "/events/new/", "/events/registrations/", "/events/venues/", "/events/settings/"]
    {
        assert_eq!(get(&f.state, uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }
    // The month is Calendars & Schedules' All calendars, shown inside the app.
    let month = get(&f.state, "/events/calendar/?month=2030-01", &cookie).await;
    assert_eq!(month.status, StatusCode::OK);
    assert!(month.body.contains("January 2030") && month.body.contains(r#"class="app-nav""#));
    // The app's calendars are Calendars & Schedules' since 0084.
    assert_eq!(get(&f.state, "/events/calendars/", &cookie).await.location, "/vuuut/calendars/?app=events");

    // A venue, then the event — filed in a calendar named in its editor
    // ("New calendar…"), which is made in Calendars & Schedules.
    assert!(post(
        &f.state,
        "/events/venues/",
        &cookie,
        &[("name", "The Hall"), ("address", "1 Main St"), ("city", "Bath")]
    )
    .await
    .flash()
    .contains("added"));
    let cal = "__new";
    let venue = repo::venues(&f.state.db).await.remove(0).id;
    let day = (chrono::Utc::now() + chrono::Duration::days(10)).format("%Y-%m-%d").to_string();
    let made = post(
        &f.state,
        "/events/new/",
        &cookie,
        &[
            ("title", "Clay <script>alert(1)</script> night"),
            ("summary", "Make a bowl"),
            ("start_date", &day),
            ("start_time", "18:00"),
            ("end_time", "20:00"),
            ("calendar_id", cal),
            ("calendar_id__name", "Workshops"),
            ("venue_id", &venue),
            ("mode", "in_person"),
            ("registration", "tickets"),
            ("capacity", "3"),
            ("max_per_order", "4"),
            ("waitlist", "1"),
            ("t_id", ""),
            ("t_name", "Standard"),
            ("t_price", ""),
            ("t_qty", ""),
            ("status", "published"),
            ("visibility", "public"),
            ("questions", r#"[{"label":"Dietary needs?","kind":"text","required":true}]"#),
        ],
    )
    .await;
    assert_eq!(made.flash(), "Event published.", "{}", made.location);
    let id = id_from(&made.location, "/vuuut/events/");
    let e = repo::find_event(&f.state.db, &id).await.unwrap();
    let workshops = vuuut_db::repos::calendars::list(&f.state.db)
        .await
        .unwrap()
        .into_iter()
        .find(|c| c.name == "Workshops")
        .expect("the new calendar is in the tool");
    assert_eq!(e.calendar_id.as_deref(), Some(workshops.id.as_str()));
    let ticket = repo::tickets(&f.state.db, &id).await.remove(0).id;
    let qty = format!("qty_{ticket}");
    assert_eq!(get(&f.state, &format!("/events/{id}/"), &cookie).await.status, StatusCode::OK);

    // Switch the page on.
    assert!(post(
        &f.state,
        "/events/settings/",
        &cookie,
        &[
            ("events_enabled", "1"),
            ("events_base_path", "events"),
            ("events_show_past", "1"),
            ("events_show_attendees", "1")
        ]
    )
    .await
    .flash()
    .contains("saved"));

    // The public list, the month, the event — every title escaped.
    let list = site(&f.state, "GET", "/events/", &[], None).await;
    assert_eq!(list.status, StatusCode::OK);
    assert!(
        list.body.contains("Clay &lt;script&gt;") && !list.body.contains("<script>alert(1)"),
        "the title is escaped in the list"
    );
    assert!(list.body.contains("Workshops"), "the calendar chip");
    let month = site(&f.state, "GET", &format!("/events/?view=month&month={}", &day[..7]), &[], None).await;
    assert!(month.body.contains("ve-month") && month.body.contains("Clay &lt;script&gt;"));
    let page = site(&f.state, "GET", &format!("/events/{}/", e.slug), &[], None).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains("application/ld+json") && !page.body.contains("<script>alert(1)"));
    assert!(page.body.contains("Dietary needs?") && page.body.contains(&qty));
    let at = e.start().timestamp();

    // Sign-ups: a refusal for the required question, then until it is full.
    let missing =
        sign_up(&f, &e.slug, at, &[("name", "Ada Lovelace"), ("email", "ada@example.org"), (&qty, "1")]).await;
    assert_eq!(missing.status, StatusCode::OK);
    assert!(missing.body.contains("Please answer"), "the form comes back with the reason");
    let first = sign_up(
        &f,
        &e.slug,
        at,
        &[("name", "Ada Lovelace"), ("email", "ada@example.org"), (&qty, "2"), ("q0", "Vegan")],
    )
    .await;
    assert!(first.location.contains("/events/r/") && first.location.contains("new=1"), "{}", first.location);
    let token = id_from(&first.location, "/events/r/");
    let mine = site(&f.state, "GET", &format!("/events/r/{token}/?new=1"), &[], None).await;
    assert!(mine.body.contains("You're going!") && mine.body.contains("EV-"));
    assert!(site(&f.state, "GET", &format!("/events/r/{token}/event.ics"), &[], None)
        .await
        .body
        .contains("BEGIN:VEVENT"));
    // One more fills it; the next goes on the waitlist.
    let second =
        sign_up(&f, &e.slug, at, &[("name", "Ben Brook"), ("email", "ben@example.org"), (&qty, "1"), ("q0", "-")])
            .await;
    assert!(second.location.contains("/events/r/"));
    let third =
        sign_up(&f, &e.slug, at, &[("name", "=HYPERLINK(1)"), ("email", "cat@example.org"), (&qty, "1"), ("q0", "-")])
            .await;
    let cat_token = id_from(&third.location, "/events/r/");
    let cat = repo::registration_by_token(&f.state.db, &cat_token).await.unwrap();
    assert_eq!(cat.status, "waitlisted", "the event was full, so the waitlist took it");
    assert_eq!(repo::taken(&f.state.db, &id, e.start()).await.total, 3);
    let full = site(&f.state, "GET", &format!("/events/{}/", e.slug), &[], None).await;
    assert!(full.body.contains("Join the waitlist"));

    // Ada cancels from her page; Cat moves up.
    let cancelled = site(&f.state, "POST", &format!("/events/r/{token}/cancel/"), SITE, Some(&[])).await;
    assert!(cancelled.location.contains("ok="), "{}", cancelled.location);
    assert_eq!(
        repo::registration_by_token(&f.state.db, &cat_token).await.unwrap().status,
        "confirmed",
        "a freed place goes to the waitlist"
    );
    // A cancel posted from another site is refused.
    assert_eq!(
        site(
            &f.state,
            "POST",
            &format!("/events/r/{cat_token}/cancel/"),
            &[("origin", "https://evil.example")],
            Some(&[])
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );

    // The door: check Cat in by reference, typed loosely.
    let loose = cat.r#ref.to_lowercase().replace('-', " ");
    let door =
        post(&f.state, &format!("/events/{id}/checkin/"), &cookie, &[("at", &at.to_string()), ("code", &loose)]).await;
    assert!(door.flash().contains("checked in"), "{}", door.flash());
    assert_eq!(repo::find_registration(&f.state.db, &cat.id).await.unwrap().checked_in, 1);
    let nobody = post(
        &f.state,
        &format!("/events/{id}/checkin/"),
        &cookie,
        &[("at", &at.to_string()), ("code", "nobody@example.org")],
    )
    .await;
    assert!(nobody.flash().contains("Nobody matching"));
    let attendees = get(&f.state, &format!("/events/{id}/attendees/"), &cookie).await;
    assert!(
        attendees.body.contains("Ben Brook") && attendees.body.contains(&cat.r#ref),
        "the list shows who is coming, with references"
    );

    // Staff add someone over capacity, on purpose.
    // Ben and Cat hold 2 of the 3 places, so a party of two does not fit.
    let refused = post(
        &f.state,
        &format!("/events/{id}/attendees/"),
        &cookie,
        &[("at", &at.to_string()), ("name", "Dee Diaz"), ("email", "dee@example.org"), ("quantity", "2")],
    )
    .await;
    assert_eq!(refused.flash(), "Only 1 place left.");
    let forced = post(
        &f.state,
        &format!("/events/{id}/attendees/"),
        &cookie,
        &[
            ("at", &at.to_string()),
            ("name", "Dee Diaz"),
            ("email", "dee@example.org"),
            ("quantity", "2"),
            ("force", "1"),
        ],
    )
    .await;
    assert!(forced.flash().contains("added"), "{}", forced.flash());

    // The CSV defuses formulas; the feed has the event.
    let csv = get(&f.state, &format!("/events/{id}/attendees.csv"), &cookie).await;
    assert!(csv.body.contains("\"'=HYPERLINK(1)\"") || csv.body.contains("'=HYPERLINK"), "{}", csv.body);
    let feed = site(&f.state, "GET", "/events/feed.ics", &[], None).await;
    assert!(
        feed.body.contains("BEGIN:VCALENDAR") && feed.body.contains("SUMMARY:Clay <script>"),
        "an iCalendar file is text, not HTML"
    );
    assert!(site(&f.state, "GET", "/events/calendar/workshops/feed.ics", &[], None)
        .await
        .body
        .contains("BEGIN:VEVENT"));

    // Overview, calendar, registrations and one registration all render.
    for uri in [
        "/events/".to_string(),
        "/events/calendar/".to_string(),
        "/events/registrations/".to_string(),
        format!("/events/registrations/{}/", cat.id),
    ] {
        assert_eq!(get(&f.state, &uri, &cookie).await.status, StatusCode::OK, "{uri}");
    }

    // Cancelling the event cancels everyone still coming.
    let gone = post(
        &f.state,
        &format!("/events/{id}/status/"),
        &cookie,
        &[("status", "cancelled"), ("reason", "The kiln broke.")],
    )
    .await;
    assert!(gone.flash().contains("cancelled"), "{}", gone.flash());
    assert!(repo::for_event(&f.state.db, &id, None).await.iter().all(|r| r.status == "cancelled"));
    let page = site(&f.state, "GET", &format!("/events/{}/", e.slug), &[], None).await;
    assert!(page.body.contains("has been cancelled") && page.body.contains("The kiln broke."));
}

#[tokio::test]
async fn a_weekly_series_takes_sign_ups_per_session_and_one_session_can_be_cancelled() {
    use vuuut_db::repos::events as repo;
    let f = fixture().await;
    let cookie = f.session().await;
    let day = (chrono::Utc::now() + chrono::Duration::days(2)).format("%Y-%m-%d").to_string();
    let made = post(
        &f.state,
        "/events/new/",
        &cookie,
        &[
            ("title", "Run club"),
            ("start_date", &day),
            ("start_time", "08:00"),
            ("end_time", "09:00"),
            ("mode", "online"),
            ("online_url", "https://meet.example/run"),
            ("registration", "rsvp"),
            ("capacity", "1"),
            ("waitlist", ""),
            ("max_per_order", "1"),
            ("repeat", "weekly"),
            ("repeat_interval", "1"),
            ("repeat_end", "count"),
            ("repeat_count", "3"),
            ("status", "published"),
            ("visibility", "public"),
        ],
    )
    .await;
    let id = id_from(&made.location, "/vuuut/events/");
    assert!(post(&f.state, "/events/settings/", &cookie, &[("events_enabled", "1"), ("events_base_path", "events")])
        .await
        .flash()
        .contains("saved"));
    let e = repo::find_event(&f.state.db, &id).await.unwrap();
    let sessions =
        e.sessions(vuuut_core::events::Tz::UTC, chrono::Utc::now(), chrono::Utc::now() + chrono::Duration::days(60));
    assert_eq!(sessions.len(), 3);
    let (one, two) = (sessions[0].start.timestamp(), sessions[1].start.timestamp());

    // The second session's page, its own form, and a sign-up to it.
    let page = site(&f.state, "GET", &format!("/events/run-club/?at={two}"), &[], None).await;
    assert!(page.body.contains("Choose a date") && page.body.contains(&format!("value=\"{two}\"")));
    assert!(!page.body.contains("meet.example/run"), "the joining link is for confirmed attendees only");
    let a = sign_up(&f, "run-club", two, &[("name", "Ada"), ("email", "ada@example.org")]).await;
    let token = id_from(&a.location, "/events/r/");
    assert!(
        site(&f.state, "GET", &format!("/events/r/{token}/"), &[], None).await.body.contains("meet.example/run"),
        "and they get it"
    );
    // That session is full (capacity 1, no waitlist); the first is not.
    let b = sign_up(&f, "run-club", two, &[("name", "Ben"), ("email", "ben@example.org")]).await;
    assert!(b.body.contains("full") || b.body.contains("Sold out"), "{}", b.status);
    assert!(sign_up(&f, "run-club", one, &[("name", "Ben"), ("email", "ben@example.org")])
        .await
        .location
        .contains("/events/r/"));
    // A time that is not a session is refused.
    let wrong = sign_up(&f, "run-club", two + 60, &[("name", "Cat"), ("email", "cat@example.org")]).await;
    assert!(wrong.body.contains("Please choose a date"));
    // Three sessions in the feed.
    assert_eq!(site(&f.state, "GET", "/events/feed.ics", &[], None).await.body.matches("BEGIN:VEVENT").count(), 3);

    // Cancel the second session only.
    let c = post(
        &f.state,
        &format!("/events/{id}/session/cancel/"),
        &cookie,
        &[("at", &two.to_string()), ("reason", "Storm")],
    )
    .await;
    assert!(c.flash().contains("cancelled"), "{}", c.flash());
    assert_eq!(site(&f.state, "GET", "/events/feed.ics", &[], None).await.body.matches("BEGIN:VEVENT").count(), 2);
    assert_eq!(repo::registration_by_token(&f.state.db, &token).await.unwrap().status, "cancelled");
}
