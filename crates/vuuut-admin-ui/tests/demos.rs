//! Generation and removal through the admin routes on an isolated database.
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
    fixture_with_theme(STUDIO).await
}

async fn fixture_with_theme(theme: &str) -> Fixture {
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    let owner = vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!(ORIGIN)),
        ("title".into(), serde_json::json!("Dummy content test")),
        ("timezone".into(), serde_json::json!("Etc/UTC")),
    ]));
    // The bundled themes are the installed themes, so their demo folders
    // are what Theme demo content offers.
    let content = vuuut_test_content_dir();
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {},
        "database": {"connection": {"filename": ":memory:"}},
        "paths": {"contentPath": content.to_string_lossy()}
    }))
    .unwrap();
    let routes =
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = vuuut_test_theme_dir(theme);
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
    Fixture { _db: test_db, state, owner: owner.id }
}

struct Reply {
    status: StatusCode,
    location: String,
    body: String,
}

impl Reply {
    fn flash(&self) -> String {
        let Some(query) = self.location.split_once('?').map(|(_, q)| q) else {
            return String::new();
        };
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

const BASE: &str = "/demos/";

async fn submit(f: &Fixture, cookie: &str, action: &str, fields: &[(&str, &str)]) -> Reply {
    let response = send(&f.state, "POST", &format!("{BASE}{action}/"), Some(cookie), Some(ORIGIN), Some(fields)).await;
    assert_eq!(response.status, StatusCode::SEE_OTHER);
    response
}

async fn batch_id(f: &Fixture, kind: &str) -> String {
    sqlx::query_scalar("SELECT batch_id FROM dummy_items WHERE kind = ? LIMIT 1")
        .bind(kind)
        .fetch_one(&f.state.db)
        .await
        .unwrap()
}

#[tokio::test]
async fn podcast_and_portfolio_samples_load_from_tool_content() {
    let f = fixture().await;
    let cookie = f.session().await;
    let page = send(&f.state, "GET", BASE, Some(&cookie), None, None).await;
    assert_eq!(page.status, StatusCode::OK);
    for tool in ["store", "directory", "courses", "booking", "podcast", "portfolio"] {
        assert!(page.body.contains(&format!(r#"name="tool" value="{tool}""#)), "{tool} card");
    }
    // Each app offers the versions the theme demos use.
    for option in [
        r#"<option value="portfolio-studio">Design studio</option>"#,
        r#"<option value="booking-legal">Law firm</option>"#,
        r#"<option value="ims-university">Northbridge University</option>"#,
        r#"<option value="events-city">Public meetings</option>"#,
    ] {
        assert!(page.body.contains(option), "{option}");
    }

    let forbidden =
        send(&f.state, "POST", "/demos/tool/", Some(&cookie), Some("https://other.test"), Some(&[("tool", "podcast")]))
            .await;
    assert_eq!(forbidden.status, StatusCode::FORBIDDEN);
    let invalid = submit(&f, &cookie, "tool", &[("tool", "unknown")]).await;
    assert!(invalid.flash().contains("Choose one of the apps"));

    let podcast = &[("tool", "podcast")];
    let loaded = submit(&f, &cookie, "tool", podcast).await;
    assert!(loaded.location.starts_with("/vuuut/demos/?ok="), "{}", loaded.location);
    assert!(loaded.flash().contains("11 episodes"));
    assert!(f.state.settings.get_bool(vuuut_core::podcast::SETTING_ENABLED));
    let shows = vuuut_db::repos::podcast::shows(&f.state.db, false).await;
    assert_eq!(shows.len(), 1);
    assert_eq!(shows[0].title, "Open Workshop");
    assert!(submit(&f, &cookie, "tool", podcast).await.flash().contains("already"));

    for (f, variant, name) in [(f, "personal", "Lena Hart"), (fixture().await, "studio", "Harbour Lane")] {
        let cookie = f.session().await;
        let fields = &[("tool", "portfolio"), ("variant", variant)];
        let loaded = submit(&f, &cookie, "tool", fields).await;
        assert!(loaded.location.starts_with("/vuuut/demos/?ok="), "{}", loaded.location);
        assert!(loaded.flash().contains("6 projects"));
        assert!(f.state.settings.get_bool(vuuut_core::portfolio::SETTING_ENABLED));
        assert_eq!(f.state.settings.get_str(vuuut_core::portfolio::SETTING_NAME).as_deref(), Some(name));
        assert!(submit(&f, &cookie, "tool", fields).await.flash().contains("already"));
    }
}

#[tokio::test]
async fn tool_samples_are_recorded_batches_with_the_numbers_asked_for() {
    use vuuut_core::demos::Kind;
    use vuuut_db::repos::demos;
    let f = fixture().await;
    let db = &f.state.db;
    let cookie = f.session().await;

    let store = submit(&f, &cookie, "tool", &[("tool", "store"), ("count", "3")]).await;
    assert_eq!(store.flash(), "Generated 3 products.");
    let booking = submit(&f, &cookie, "tool", &[("tool", "booking"), ("count", "999")]).await;
    assert!(booking.flash().contains("8 bookable services"), "{}", booking.flash());
    assert!(!booking.flash().contains("menu link"), "app samples add no menu links: {}", booking.flash());

    let batches = demos::batches(db).await;
    let labels: Vec<&str> = batches.iter().map(|b| b.label.as_str()).collect();
    assert!(labels.contains(&"tool:store") && labels.contains(&"tool:booking"), "{labels:?}");
    let store_batch = batches.iter().find(|b| b.label == "tool:store").unwrap();
    assert_eq!(store_batch.remaining, vec![(Kind::Products, 3)]);

    let page = send(&f.state, "GET", BASE, Some(&cookie), None, None).await;
    assert!(page.body.contains("Store</h3>"));
    assert!(page.body.contains("Booking</h3>"));
    assert!(page.body.contains(r#"<span class="chip tonal">Loaded: General store</span>"#));
    // A loaded card removes its own batch instead of generating again.
    let store_card = r#"class="dm-tile is-loaded" data-confirm="Remove this batch|"#;
    assert!(page.body.contains(store_card));
    assert!(page.body.contains(&format!(r#"name="batch" value="{}">"#, store_batch.id)));
    assert!(!page.body.contains(r#"name="tool" value="store""#), "a loaded card keeps no generate form");
    assert!(page.body.contains(r#"name="tool" value="podcast""#));

    let removed = submit(&f, &cookie, "remove", &[("batch", &store_batch.id)]).await;
    assert_eq!(removed.flash(), "Removed 3 demo items.");
    let products: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ecom_products").fetch_one(db).await.unwrap();
    assert_eq!(products, 0);
}

#[tokio::test]
async fn installed_themes_with_demo_folders_are_offered_and_install_as_one_batch() {
    use serde_json::json;
    use vuuut_core::demos::Kind;
    use vuuut_db::repos::{demos, posts};

    let f = fixture().await; // The studio theme is active.
    let db = &f.state.db;
    let cookie = f.session().await;
    let page = send(&f.state, "GET", BASE, Some(&cookie), None, None).await;
    for theme in [STUDIO, "handbook", "wayletter"].into_iter().filter(|t| *t == STUDIO || theme_is_here(t)) {
        assert!(page.body.contains(&format!(r#"name="theme" value="{theme}""#)), "{theme} card");
    }
    let studio_card = page.body.find(&format!(r#"value="{STUDIO}""#)).unwrap();
    assert!(studio_card < page.body.find(r#"value="wayletter""#).unwrap(), "the active theme comes first");
    assert!(page.body.contains("Booking sample"));

    let unknown = submit(&f, &cookie, "theme", &[("theme", "../wayletter")]).await;
    assert!(unknown.flash().contains("no demo content"));

    let nav = json!([{"label":"Home","url":"/"}]);
    f.state.settings.set(db, "navigation", &nav).await.unwrap();
    f.state.settings.set(db, "accent_color", &json!("#0b7285")).await.unwrap();
    // The site still has the About page it began with, which makes room for
    // the demo's: all four of the demo's pages are added.
    let installed = submit(&f, &cookie, "theme", &[("theme", STUDIO), ("images", "1")]).await;
    let flash = installed.flash();
    assert!(flash.starts_with("Installed "), "{flash}");
    assert!(
        flash.contains("8 bookable services")
            && flash.contains("14 posts")
            && flash.contains("4 pages,")
            && flash.contains("2 products"),
        "{flash}"
    );

    let codes = vuuut_db::repos::ecom::discounts(db).await;
    assert_eq!(codes.len(), 1, "a discount without a code is left out");
    assert_eq!((codes[0].code.as_str(), codes[0].value, codes[0].min_subtotal_cents), ("SET10", 100, 32000));
    let popups = vuuut_db::repos::popups::list(db).await.unwrap();
    assert_eq!(popups.len(), 1);
    assert!(popups[0].is_live() && popups[0].captures_email() && popups[0].kind == "slide_in");
    assert_eq!(popups[0].button_url, "", "only a link within the site");

    let batches = demos::batches(db).await;
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].label, format!("theme:{STUDIO}"));
    assert!(batches[0].remaining.contains(&(Kind::Services, 8)));
    let custom = f.state.settings.get("custom_theme_settings").unwrap();
    assert_eq!(custom[STUDIO]["visit_phone"], "+44 117 496 0123");
    assert_eq!(f.state.settings.get_str("accent_color").as_deref(), Some("#7a4b9a"), "the demo's accent");
    let menu = f.state.settings.get("navigation").unwrap();
    let urls: Vec<&str> = menu.as_array().unwrap().iter().filter_map(|l| l["url"].as_str()).collect();
    assert!(urls.starts_with(&["/", "/about/", "/style-guide/"]), "the theme's own menu: {urls:?}");
    assert!(!urls.iter().any(|u| u.contains("book")), "no tool link: {urls:?}");
    assert!(posts::find_by_slug(db, "style-guide", "page", true).await.unwrap().is_some());

    assert!(submit(&f, &cookie, "theme", &[("theme", STUDIO)]).await.flash().contains("Nothing new"));
    assert_eq!(demos::batches(db).await.len(), 1);
    let removed = submit(&f, &cookie, "remove", &[("batch", "all")]).await;
    assert!(removed.flash().starts_with("Removed "), "{}", removed.flash());
    assert!(posts::find_by_slug(db, "style-guide", "page", true).await.unwrap().is_none());
    assert!(vuuut_db::repos::ecom::discounts(db).await.is_empty());
    assert!(vuuut_db::repos::popups::list(db).await.unwrap().is_empty());
    assert_eq!(f.state.settings.get("navigation"), Some(nav));
    assert_eq!(f.state.settings.get_str("accent_color").as_deref(), Some("#0b7285"), "the site's own is back");
}

#[tokio::test]
async fn handbook_demo_fills_docs_and_updates_and_can_be_removed() {
    if !theme_is_here("handbook") {
        return;
    }
    use serde_json::json;
    use vuuut_core::docs::{first_space, Space};
    use vuuut_db::repos::{demos, docs, posts};

    let f = fixture_with_theme("handbook").await;
    let db = &f.state.db;
    let cookie = f.session().await;
    let page = |path: &'static str| {
        let site = vuuut_front::site_router(f.state.clone());
        async move {
            let r = site.oneshot(Request::get(path).body(Body::empty()).unwrap()).await.unwrap();
            let status = r.status();
            let body = to_bytes(r.into_body(), 1_000_000).await.unwrap();
            (status, String::from_utf8(body.to_vec()).unwrap())
        }
    };

    let nav = json!([{"label":"Home","url":"/"}]);
    f.state.settings.set(db, "navigation", &nav).await.unwrap();
    f.state.settings.set(db, "custom_theme_settings", &json!({"handbook":{"hero_heading":"Welcome"}})).await.unwrap();
    // What opening the app makes on a new site: the theme's space replaces
    // the untouched one. The helpdesk has the owner's name and keeps it.
    docs::save_space(db, &first_space("guide")).await.unwrap();
    let help = Space { name: "Our answers".into(), ..first_space("help") };
    let help = docs::save_space(db, &help).await.unwrap();

    let demo = &[("theme", "handbook")];
    let installed = submit(&f, &cookie, "theme", demo).await;
    assert_eq!(installed.flash(), "Installed 28 documentation pages, 1 author, 1 page and 5 menu links.");
    let batches = demos::batches(db).await;
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].label, "theme:handbook");
    let spaces = docs::spaces(db).await;
    let names: Vec<&str> = spaces.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Documentation", "Our answers", "Updates"]);
    assert!(!spaces[0].intro.is_empty() && spaces[1].id == help);
    let custom = f.state.settings.get("custom_theme_settings").unwrap();
    assert_eq!(custom["handbook"]["hero_heading"], "Welcome");

    let (status, html) = page("/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Browse by section") && html.contains("/docs/#getting-started"));
    assert!(html.find("Create your publication").unwrap() < html.find("Plan your handbook").unwrap());
    assert!(html.contains("Common questions") && html.contains("Latest updates"));
    assert!(html.contains("/about-handbook/"));
    let (_, html) = page("/docs/publish-your-first-guide/").await;
    assert!(html.contains(r#"<p class="doc-num">1.3</p>"#), "{html}");
    // Read without its line breaks: how the template is laid out does not matter.
    let row = html.split_whitespace().collect::<Vec<_>>().join(" ").replace("> <", "><");
    assert!(row.contains(r#"aria-current="page"><span class="num">1.3</span>"#));
    assert!(html.contains("/docs/publish-your-first-guide/feedback/"));
    let (_, html) = page("/docs/plan-your-handbook/").await;
    assert!(html.contains("<table"), "the Markdown was read");
    let (_, html) = page("/docs/?q=publish").await;
    assert!(html.contains("pages match") && html.contains(r#"value="publish""#), "the box keeps the words");
    let (_, html) = page("/helpdesk/").await;
    assert!(html.contains("Our answers") && html.contains("How do I find page 2.3?"));
    let (_, html) = page("/updates/").await;
    assert!(html.contains("entry-label-new") && html.contains("2.4"));
    let day = (chrono::Utc::now() - chrono::Duration::days(5)).format("%Y-%m-%d").to_string();
    assert!(html.contains(&format!(r#"datetime="{day}""#)), "an update is dated from the install");

    assert!(submit(&f, &cookie, "theme", demo).await.flash().contains("Nothing new"));
    assert_eq!(demos::batches(db).await.len(), 1);
    let removed = submit(&f, &cookie, "remove", &[("batch", &batches[0].id)]).await;
    assert!(!removed.flash().contains("Kept"), "{}", removed.flash());
    assert!(demos::batches(db).await.is_empty());
    assert!(docs::articles(db, None).await.is_empty() && docs::sections(db, None).await.is_empty());
    let left: Vec<String> = docs::spaces(db).await.into_iter().map(|s| s.id).collect();
    assert_eq!(left, [help], "the owner's own space stays");
    assert!(posts::find_by_slug(db, "about-handbook", "page", true).await.unwrap().is_none());
    assert_eq!(f.state.settings.get("navigation"), Some(nav));
    let (_, html) = page("/").await;
    assert!(!html.contains("Browse by section"), "without documentation the homepage lists posts");
}

/// The Docs & Updates card offers each theme's pages, and the theme's demo
/// reuses them.
#[tokio::test]
async fn a_themes_documentation_is_a_version_of_the_docs_sample() {
    if !theme_is_here("handbook") {
        return;
    }
    let f = fixture().await;
    let cookie = f.session().await;
    let page = send(&f.state, "GET", BASE, Some(&cookie), None, None).await;
    assert!(page.body.contains(r#"value="docs-handbook""#));
    let loaded = submit(&f, &cookie, "tool", &[("tool", "docs"), ("variant", "docs-handbook")]).await;
    assert_eq!(loaded.flash(), "Loaded 28 documentation pages from Handbook.");
    let before = vuuut_db::repos::docs::articles(&f.state.db, None).await.len();
    submit(&f, &cookie, "theme", &[("theme", "handbook")]).await;
    assert_eq!(vuuut_db::repos::docs::articles(&f.state.db, None).await.len(), before);
    let none = submit(&f, &cookie, "tool", &[("tool", "docs"), ("variant", "docs-wayletter")]).await;
    assert!(none.flash().contains("ships no documentation"), "{}", none.flash());
}

#[tokio::test]
async fn a_themes_product_csv_installs_as_store_products() {
    use vuuut_core::demos::Kind;
    let f = fixture().await;
    let cookie = f.session().await;
    let installed = submit(&f, &cookie, "theme", &[("theme", STUDIO)]).await;
    assert!(installed.flash().contains(" products"), "{}", installed.flash());
    let batches = vuuut_db::repos::demos::batches(&f.state.db).await;
    let products = batches[0].remaining.iter().find(|(k, _)| *k == Kind::Products).map(|(_, n)| *n).unwrap_or(0);
    assert!(products > 0);
    let images: String =
        sqlx::query_scalar("SELECT images FROM ecom_products LIMIT 1").fetch_one(&f.state.db).await.unwrap();
    assert!(images == "[]" || images.is_empty(), "Photos unchecked leaves pictures out: {images}");
    let line: String = sqlx::query_scalar("SELECT excerpt FROM ecom_products WHERE handle = 'gift-card'")
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    assert_eq!(line, "For somebody who needs an hour of rest.");
}

#[tokio::test]
async fn core_demo_generates_only_site_content_and_removes_only_its_own() {
    use vuuut_core::demos::Kind;
    let f = fixture().await;
    let db = &f.state.db;
    let cookie = f.session().await;
    let get = |cookie| send(&f.state, "GET", BASE, Some(cookie), None, None);
    let before = get(&cookie).await;
    assert_eq!(before.status, StatusCode::OK);
    assert!(before.body.contains("Nothing generated yet"));

    let author = f.author_session().await;
    assert_eq!(get(&author).await.status, StatusCode::FORBIDDEN);
    let wrong_origin =
        send(&f.state, "POST", "/demos/full/", Some(&cookie), Some("https://other.test"), Some(&[])).await;
    assert_eq!(wrong_origin.status, StatusCode::FORBIDDEN);

    let result = submit(&f, &cookie, "full", &[("images", "1")]).await;
    assert!(result.flash().starts_with("Generated "), "{}", result.flash());
    let counts = vuuut_db::repos::demos::totals(db).await;
    for kind in Kind::ALL {
        let actual = counts.iter().find(|(k, _)| *k == kind);
        if kind == Kind::Tags {
            // The shuffled selection reuses News if it picks the seeded tag.
            let new_tags = actual.unwrap().1;
            assert!((i64::from(kind.full()) - 1..=i64::from(kind.full())).contains(&new_tags));
            continue;
        }
        let expected = match kind {
            Kind::Pages => 4,      // The installation already has an About page.
            Kind::Navigation => 5, // The five demo pages across both menus.
            _ => i64::from(kind.full()),
        };
        assert_eq!(actual.map_or(0, |(_, count)| *count), expected, "{kind:?}");
    }
    let has_images: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM posts WHERE feature_image LIKE 'https://images.unsplash.com/%'")
            .fetch_one(db)
            .await
            .unwrap();
    assert!(has_images > 0);
    let disabled: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM members WHERE email_disabled = 1").fetch_one(db).await.unwrap();
    assert_eq!(disabled, 40);
    for table in ["ecom_products", "directory_listings", "categories", "lms_courses", "booking_services"] {
        let n: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {table}")).fetch_one(db).await.unwrap();
        assert_eq!(n, 0, "core demo content makes no {table}");
    }
    let page = get(&cookie).await.body;
    assert!(page.contains("Core demo content</h2>") && !page.contains("Full demo site"));
    assert!(get(&cookie).await.body.contains("Remove all demo content"));

    let removal = submit(&f, &cookie, "remove", &[("batch", "all")]).await;
    assert!(removal.flash().starts_with("Removed "), "{}", removal.flash());
    assert!(vuuut_db::repos::demos::totals(db).await.is_empty());
    let original_pages: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM posts WHERE slug = 'about' OR slug = 'coming-soon'")
            .fetch_one(db)
            .await
            .unwrap();
    assert_eq!(original_pages, 2);
    assert!(vuuut_db::repos::tags::find_by_slug(db, "news").await.unwrap().is_some());
}

#[tokio::test]
async fn draft_pages_never_get_public_links_and_navigation_can_be_generated_by_itself() {
    let f = fixture().await;
    let cookie = f.session().await;
    let drafts = submit(
        &f,
        &cookie,
        "custom",
        &[("count_pages", "2"), ("count_products", "1"), ("count_navigation", "1"), ("status", "draft")],
    )
    .await;
    assert!(drafts.flash().starts_with("Generated "), "{}", drafts.flash());
    let status: String =
        sqlx::query_scalar("SELECT status FROM posts WHERE slug = 'contact'").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(status, "draft");
    let product_status: String =
        sqlx::query_scalar("SELECT status FROM ecom_products").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(product_status, "draft");
    let menus = f.state.settings.get("navigation").unwrap().to_string();
    assert!(!menus.contains("/contact/"), "{menus}");

    let menu = submit(&f, &cookie, "custom", &[("count_navigation", "1")]).await;
    assert!(menu.flash().starts_with("Generated "), "{}", menu.flash());
    let menus = f.state.settings.get("navigation").unwrap().to_string();
    assert!(menus.contains("/about/") || menus.contains("/tag/"), "{menus}");
}

#[tokio::test]
async fn removal_keeps_tags_in_use_by_other_batches_but_not_edits() {
    let f = fixture().await;
    let cookie = f.session().await;
    let db = &f.state.db;
    let made = submit(&f, &cookie, "custom", &[("count_tags", "1")]).await;
    assert!(made.flash().starts_with("Generated "), "{}", made.flash());
    let tag_batch = batch_id(&f, "tags").await;
    // Posts pick from the generated tag and the seeded "news" tag at random;
    // with 4 posts all of them missed the generated one about 1 run in 50.
    // With 12 that is about 1 in 130,000.
    assert!(submit(&f, &cookie, "custom", &[("count_posts", "12")]).await.flash().starts_with("Generated "));
    let posts_batch = batch_id(&f, "posts").await;
    let tagged: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM posts_tags WHERE tag_id IN (SELECT item_id FROM dummy_items WHERE kind = 'tags')",
    )
    .fetch_one(db)
    .await
    .unwrap();
    assert!(tagged > 0, "no generated post took the generated tag");

    let result = submit(&f, &cookie, "remove", &[("batch", &tag_batch)]).await;
    assert!(result.flash().contains("Kept 1"), "{}", result.flash());
    let still_tagged: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM posts_tags WHERE tag_id NOT IN (SELECT id FROM tags WHERE slug = 'news')",
    )
    .fetch_one(db)
    .await
    .unwrap();
    assert_eq!(still_tagged, tagged);

    let edited: String = sqlx::query_scalar("SELECT item_id FROM dummy_items WHERE batch_id = ? LIMIT 1")
        .bind(&posts_batch)
        .fetch_one(db)
        .await
        .unwrap();
    // An edit does not keep demo content: removing the batch removes all of it.
    sqlx::query("UPDATE posts SET title = 'An edit' WHERE id = ?").bind(&edited).execute(db).await.unwrap();
    let result = submit(&f, &cookie, "remove", &[("batch", &posts_batch)]).await;
    assert!(!result.flash().contains("Kept"), "{}", result.flash());
    let left: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM posts WHERE id = ?").bind(&edited).fetch_one(db).await.unwrap();
    assert_eq!(left, 0);
}

/// A tool's own sample (the institute, the events programme) is recorded,
/// so "Remove all demo content" takes it away and it can be loaded again —
/// the way a theme's demo replaces another theme's.
#[tokio::test]
async fn loader_samples_are_removed_with_the_demo_content_and_load_again() {
    let f = fixture().await;
    let cookie = f.session().await;
    let count = |sql: &'static str| {
        let db = f.state.db.clone();
        async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(&db).await.unwrap() }
    };
    for key in ["ims-university", "events-university"] {
        let loaded = submit(&f, &cookie, "tool", &[("tool", key)]).await;
        assert!(loaded.location.starts_with("/vuuut/demos/?ok="), "{key}: {}", loaded.flash());
    }
    assert!(count("SELECT COUNT(*) FROM ims_programs").await > 0);
    assert!(count("SELECT COUNT(*) FROM events").await > 0);
    let page = send(&f.state, "GET", BASE, Some(&cookie), None, None).await;
    assert!(page.body.contains("Institute: Northbridge University"), "the batch is listed by app and version");
    assert!(page.body.contains("tool records"));

    let removed = submit(&f, &cookie, "remove", &[("batch", "all")]).await;
    assert!(removed.flash().starts_with("Removed"), "{}", removed.flash());
    for sql in [
        "SELECT COUNT(*) FROM ims_programs",
        "SELECT COUNT(*) FROM ims_students",
        "SELECT COUNT(*) FROM ims_timetable",
        "SELECT COUNT(*) FROM events",
        "SELECT COUNT(*) FROM dummy_items",
    ] {
        assert_eq!(count(sql).await, 0, "{sql}");
    }

    let school = submit(&f, &cookie, "tool", &[("tool", "ims-school")]).await;
    assert!(school.flash().contains("Brightwater"), "{}", school.flash());
    assert_eq!(
        f.state.settings.get_str(vuuut_core::ims::SETTING_WEEKEND).as_deref().map(|v| v.trim_matches('"')),
        Some("5,6")
    );
    let fridays = count("SELECT COUNT(*) FROM ims_timetable WHERE day = 5").await;
    assert_eq!(fridays, 0, "no lessons on the weekend");
    assert!(count("SELECT COUNT(*) FROM ims_timetable WHERE day = 7").await > 0, "Sunday is a school day");
}

/// Removing a theme demo takes away everything it made, not just posts,
/// pages and plain menu links: its mega menu (and the setting that put it
/// in place of the main menu), its extra menus, sliders and other tool
/// rows, its membership tiers with their benefits, and the theme settings
/// it filled in. A setting someone edited since is kept.
#[tokio::test]
async fn removing_a_theme_demo_removes_menus_settings_tiers_and_tool_rows_it_made() {
    if !["dovetail", "halyard"].into_iter().all(theme_is_here) {
        return;
    }
    use serde_json::json;
    let f = fixture().await;
    let db = &f.state.db;
    let cookie = f.session().await;
    let count = |sql: &'static str| {
        let db = db.clone();
        async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(&db).await.unwrap() }
    };
    let nav = json!([{"label":"Home","url":"/"}]);
    f.state.settings.set(db, "navigation", &nav).await.unwrap();
    let setting = |k: &str| f.state.settings.get(k);
    let before = ["mega_menu_primary", "navigation_extra", "custom_theme_settings"].map(&setting);
    let tiers_before = count("SELECT COUNT(*) FROM products").await;
    let benefits_before = count("SELECT COUNT(*) FROM benefits").await;

    for theme in ["dovetail", "halyard"] {
        let installed = submit(&f, &cookie, "theme", &[("theme", theme), ("images", "1")]).await;
        assert!(installed.flash().starts_with("Installed"), "{theme}: {}", installed.flash());
    }
    assert!(count("SELECT COUNT(*) FROM mega_menus").await > 0, "dovetail ships a mega menu");
    assert!(setting("mega_menu_primary").and_then(|v| v.as_str().map(str::to_string)).is_some_and(|h| !h.is_empty()));
    assert_eq!(count("SELECT COUNT(*) FROM products").await, tiers_before + 2, "Team and Scale");
    assert!(count("SELECT COUNT(*) FROM products_benefits").await >= 10);
    assert!(setting("custom_theme_settings").unwrap()["halyard"]["hero_image"]
        .as_str()
        .is_some_and(|u| u.contains("unsplash")));
    let page = send(&f.state, "GET", BASE, Some(&cookie), None, None).await;
    assert!(page.body.contains("changed setting"), "the batch lists the settings it changed");

    let removed = submit(&f, &cookie, "remove", &[("batch", "all")]).await;
    assert!(removed.flash().starts_with("Removed"), "{}", removed.flash());
    for sql in [
        "SELECT COUNT(*) FROM mega_menus",
        "SELECT COUNT(*) FROM sliders",
        "SELECT COUNT(*) FROM products_benefits",
        "SELECT COUNT(*) FROM dummy_items",
        "SELECT COUNT(*) FROM dummy_batches",
    ] {
        assert_eq!(count(sql).await, 0, "{sql}");
    }
    assert_eq!(count("SELECT COUNT(*) FROM products").await, tiers_before);
    assert_eq!(count("SELECT COUNT(*) FROM benefits").await, benefits_before);
    assert_eq!(setting("navigation"), Some(nav));
    let after = ["mega_menu_primary", "navigation_extra", "custom_theme_settings"].map(&setting);
    let blank = |v: &Option<serde_json::Value>| match v {
        None | Some(serde_json::Value::Null) => json!(""),
        Some(serde_json::Value::Array(a)) if a.is_empty() => json!(""),
        Some(serde_json::Value::Object(o)) if o.values().all(|t| t.as_object().is_some_and(|m| m.is_empty())) => {
            json!("")
        }
        Some(v) => v.clone(),
    };
    for (i, key) in ["mega_menu_primary", "navigation_extra", "custom_theme_settings"].iter().enumerate() {
        assert_eq!(blank(&after[i]), blank(&before[i]), "{key} is back as it was");
    }

    // An edit made after installing survives the removal.
    submit(&f, &cookie, "theme", &[("theme", "halyard")]).await;
    let mut custom = setting("custom_theme_settings").unwrap();
    custom["halyard"]["hero_image"] = json!("https://example.com/mine.jpg");
    f.state.settings.set(db, "custom_theme_settings", &custom).await.unwrap();
    submit(&f, &cookie, "remove", &[("batch", "all")]).await;
    assert_eq!(setting("custom_theme_settings").unwrap()["halyard"]["hero_image"], "https://example.com/mine.jpg");
}

/// A theme for a test: [`STUDIO`] from the scratch content folder (a real
/// copy; the loader refuses symlinks), any other from `content/themes`.
fn vuuut_test_theme_dir(theme: &str) -> std::path::PathBuf {
    if theme == STUDIO {
        return vuuut_test_content_dir().join("themes").join(theme);
    }
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes").join(theme)
}

/// A test-only theme: Wayletter's templates with a demo folder that asks for
/// a tool sample, fills a theme setting and ships a product CSV — the parts
/// of a theme demo that Wayletter's own demo does not use.
const STUDIO: &str = "wayletter-studio";

/// Two test-only themes whose demo brings a homepage made in the page builder.
const HOMES: [&str; 2] = ["first-home", "second-home"];

const STUDIO_PRODUCTS: &str = "Handle,Title,Body (HTML),Vendor,Type,Tags,Published,Option1 Name,Option1 Value,Variant Price,Variant Compare At Price,Variant Inventory Qty,Variant Requires Shipping,Image Src,Status,Short Description
gift-card,Gift card,<p>A gift card for any treatment.</p>,Studio,Gifts,gifts,TRUE,Value,Fifty,50.00,,100,FALSE,https://example.com/gift.jpg,active,For somebody who needs an hour of rest.
oil,Massage oil,<p>The oil we use in the studio.</p>,Studio,Shop,shop,TRUE,Size,100 ml,18.00,,20,TRUE,,active,
";

/// A content folder for these tests: everything in `content/` linked in,
/// and a `themes/` holding the bundled themes plus [`STUDIO`]. Theme folders
/// are real directories with linked children, because demo discovery skips
/// symlinked theme folders.
fn vuuut_test_content_dir() -> std::path::PathBuf {
    static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let dir = std::env::temp_dir().join(format!("vuuut-demos-content-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let themes = dir.join("themes");
        std::fs::create_dir_all(&themes).unwrap();
        for entry in std::fs::read_dir(root.join("content")).unwrap().flatten() {
            if entry.file_name() != "themes" {
                std::os::unix::fs::symlink(entry.path(), dir.join(entry.file_name())).unwrap();
            }
        }
        for theme in std::fs::read_dir(root.join("content/themes")).unwrap().flatten() {
            let into = themes.join(theme.file_name());
            if !theme.path().is_dir() {
                continue;
            }
            std::fs::create_dir_all(&into).unwrap();
            for child in std::fs::read_dir(theme.path()).unwrap().flatten() {
                std::os::unix::fs::symlink(child.path(), into.join(child.file_name())).unwrap();
            }
        }
        fn copy(from: &std::path::Path, to: &std::path::Path) {
            std::fs::create_dir_all(to).unwrap();
            for entry in std::fs::read_dir(from).unwrap().flatten() {
                let target = to.join(entry.file_name());
                if entry.path().is_dir() {
                    copy(&entry.path(), &target)
                } else {
                    std::fs::copy(entry.path(), &target).unwrap();
                }
            }
        }
        let wayletter = root.join("content/themes/wayletter");
        let studio = themes.join(STUDIO);
        copy(&wayletter, &studio);
        std::fs::remove_file(studio.join("demo/wayletter-demo.json")).unwrap();
        let mut demo: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(wayletter.join("demo/wayletter-demo.json")).unwrap())
                .unwrap();
        demo["vuuut"] = serde_json::json!({
            "theme": STUDIO, "title": "Wellness studio",
            "description": "A booking business with a journal and a small shop.",
            "tools": ["booking"],
            "theme_settings": {"visit_phone": "+44 117 496 0123"},
            "accent_color": "#7A4B9A",
            "discounts": [
                {"code": "set 10", "kind": "percent", "value": 250, "min_subtotal_cents": 32000},
                {"code": "", "kind": "percent", "value": 5}
            ],
            "popups": [{"name": "Newsletter", "kind": "slide_in", "heading": "Sign up", "email": true, "button_url": "https://elsewhere.example/"}]
        });
        std::fs::write(studio.join(format!("demo/{STUDIO}-demo.json")), demo.to_string()).unwrap();
        std::fs::write(studio.join(format!("demo/{STUDIO}-products.csv")), STUDIO_PRODUCTS).unwrap();
        for theme in HOMES {
            let at = themes.join(theme);
            copy(&wayletter, &at);
            std::fs::remove_dir_all(at.join("demo")).unwrap();
            for folder in ["demo", "builder"] {
                std::fs::create_dir_all(at.join(folder)).unwrap();
            }
            let demo = serde_json::json!({
                "vuuut": {"title": theme, "builder_home": format!("{theme}-homepage.json")},
                "db": [{"data": {"posts": [], "tags": []}}]
            });
            std::fs::write(at.join(format!("demo/{theme}-demo.json")), demo.to_string()).unwrap();
            let layout = serde_json::json!({"sections": [{"id": "s1", "s": {}, "cols": [{"id": "c1", "s": {}, "items": [
                {"id": "w1", "t": "heading", "s": {"text": format!("Welcome to {theme}")}}]}]}]});
            std::fs::write(at.join(format!("builder/{theme}-homepage.json")), layout.to_string()).unwrap();
        }
        dir
    })
    .clone()
}

/// Every table's row count, for comparing a site before and after.
async fn table_counts(db: &vuuut_db::Db) -> std::collections::BTreeMap<String, i64> {
    let sql = match vuuut_db::pool::engine() {
        vuuut_core::database::Engine::Sqlite => {
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '%_fts%'"
        }
        vuuut_core::database::Engine::MySql => {
            "SELECT table_name AS name FROM information_schema.tables \
             WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE' AND table_name NOT LIKE '%\\_fts%'"
        }
    };
    let tables: Vec<String> = sqlx::query_scalar(sql).fetch_all(db).await.unwrap();
    let mut out = std::collections::BTreeMap::new();
    for t in tables {
        // Bookkeeping that is allowed to grow: logs, sessions and the
        // demo tool's own records.
        if t.starts_with("dummy_") || t.contains("log") || t.contains("session") || t == "actions" || t == "settings" {
            continue;
        }
        let n: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM `{t}`")).fetch_one(db).await.unwrap();
        out.insert(t, n);
    }
    out
}

fn leftovers(
    before: &std::collections::BTreeMap<String, i64>,
    after: &std::collections::BTreeMap<String, i64>,
) -> Vec<String> {
    after
        .iter()
        .filter(|(t, n)| before.get(*t).copied().unwrap_or(0) != **n)
        .map(|(t, n)| format!("{t}: {} -> {n}", before.get(t).copied().unwrap_or(0)))
        .collect()
}

/// Removing an app sample leaves the site exactly as it was: no rows in any
/// table and no main-menu links. App samples never add menu links at all.
#[tokio::test]
async fn every_app_sample_adds_no_menu_links_and_removes_completely() {
    let f = fixture().await;
    let cookie = f.session().await;
    let nav = |f: &Fixture| f.state.settings.get("navigation").map(|v| v.to_string()).unwrap_or_default();
    let mut problems = Vec::new();
    for key in [
        "store",
        "directory",
        "courses",
        "booking",
        "podcast",
        "portfolio",
        "events",
        "jobs",
        "docs",
        "ims",
        "properties",
        "forums",
        "community",
    ] {
        let before = table_counts(&f.state.db).await;
        let nav_before = nav(&f);
        let loaded = submit(&f, &cookie, "tool", &[("tool", key), ("images", "1")]).await;
        assert!(loaded.location.starts_with("/vuuut/demos/?ok="), "{key}: {}", loaded.flash());
        if key == "ims" {
            // The school brings its notice board.
            assert!(loaded.flash().contains(" notices"), "{}", loaded.flash());
            let notices: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM notices").fetch_one(&f.state.db).await.unwrap();
            assert!(notices > 0);
        }
        if nav(&f) != nav_before {
            problems.push(format!("{key}: added main-menu links {}", nav(&f)));
        }
        let removed = submit(&f, &cookie, "remove", &[("batch", "all")]).await;
        assert!(removed.flash().starts_with("Removed"), "{key}: {}", removed.flash());
        let left = leftovers(&before, &table_counts(&f.state.db).await);
        if !left.is_empty() {
            problems.push(format!("{key}: left {}", left.join(", ")));
        }
        if nav(&f) != nav_before {
            problems.push(format!("{key}: menu not restored"));
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// The post and page a new site starts with make room for a theme's demo,
/// and come back with its removal. An edited one is left alone.
#[tokio::test]
async fn a_theme_demo_sets_the_starter_post_and_page_aside() {
    if !theme_is_here("dovetail") {
        return;
    }
    let f = fixture().await;
    let db = &f.state.db;
    let cookie = f.session().await;
    let live = || async {
        sqlx::query_as::<_, (String, String)>(
            "SELECT slug, title FROM posts WHERE slug IN ('about', 'coming-soon') AND status = 'published' ORDER BY slug",
        )
        .fetch_all(db)
        .await
        .unwrap()
    };
    let fresh = live().await;
    assert_eq!(fresh.len(), 2);

    let installed = submit(&f, &cookie, "theme", &[("theme", "dovetail")]).await;
    assert!(installed.flash().starts_with("Installed"), "{}", installed.flash());
    let now = live().await;
    assert_eq!(now.len(), 1, "{now:?}");
    assert!(now[0].0 == "about" && now[0].1 != "About this site", "the demo's own About page: {now:?}");

    submit(&f, &cookie, "remove", &[("batch", "all")]).await;
    assert_eq!(live().await, fresh);

    sqlx::query("UPDATE posts SET markdown = 'Mine.' WHERE slug IN ('about', 'coming-soon')")
        .execute(db)
        .await
        .unwrap();
    submit(&f, &cookie, "theme", &[("theme", "dovetail")]).await;
    assert_eq!(live().await, fresh, "what somebody wrote stays");
}

/// Removing a theme demo leaves no rows behind in any table.
#[tokio::test]
async fn every_theme_demo_removes_completely() {
    let f = fixture().await;
    let cookie = f.session().await;
    let themes = std::fs::read_dir(vuuut_test_content_dir().join("themes")).unwrap();
    let mut names: Vec<String> = themes
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("demo").is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut problems = Vec::new();
    for theme in names {
        let before = table_counts(&f.state.db).await;
        let installed = submit(&f, &cookie, "theme", &[("theme", &theme)]).await;
        let removed = submit(&f, &cookie, "remove", &[("batch", "all")]).await;
        let left = leftovers(&before, &table_counts(&f.state.db).await);
        if !left.is_empty() {
            problems.push(format!("{theme} ({}; {}): left {}", installed.flash(), removed.flash(), left.join(", ")));
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// The app card and version that load what a theme demo's `tools` entry
/// loads. Notice boards come with the version that pairs with them.
fn app_for(sample: &str) -> Option<(&'static str, String)> {
    let card = match sample {
        "booking" | "booking-dental" | "booking-legal" | "booking-hvac" | "booking-plumber" | "booking-restaurant" => {
            "booking"
        }
        "portfolio"
        | "portfolio-studio"
        | "agency-studio"
        | "interior-studio"
        | "photo-studio"
        | "factory"
        | "growth-agency"
        | "growth-consultant"
        | "designer-developer"
        | "designer-photographer"
        | "product-designer" => "portfolio",
        "courses" | "courses-languages" => "courses",
        "podcast" | "podcast-crime" | "podcast-network" => "podcast",
        "events" | "events-university" | "events-school" | "events-city" | "events-ngo" | "events-tours" => "events",
        "jobs" | "jobs-university" => "jobs",
        "ims" | "ims-school" | "ims-university" => "ims",
        "store" | "directory" | "properties" | "forums" | "community" => {
            return Some((
                match sample {
                    "store" => "store",
                    "directory" => "directory",
                    "properties" => "properties",
                    "forums" => "forums",
                    _ => "community",
                },
                String::new(),
            ))
        }
        _ => return None,
    };
    Some((card, sample.to_string()))
}

/// What each theme's demo asks for, read from its demo folder: the tools
/// in its manifest and whether it ships a product CSV.
fn theme_demo_needs() -> Vec<(String, Vec<String>, bool)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(vuuut_test_content_dir().join("themes")).unwrap().flatten() {
        let demo = entry.path().join("demo");
        if !demo.is_dir() {
            continue;
        }
        let mut tools = Vec::new();
        let mut csv = false;
        for f in std::fs::read_dir(&demo).unwrap().flatten() {
            let p = f.path();
            match p.extension().and_then(|x| x.to_str()) {
                Some("csv") => csv = true,
                Some("json") => {
                    let doc: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
                    for t in doc.pointer("/vuuut/tools").and_then(|v| v.as_array()).into_iter().flatten() {
                        tools.push(t.as_str().unwrap_or_default().to_string());
                    }
                }
                _ => {}
            }
        }
        out.push((entry.file_name().to_string_lossy().into_owned(), tools, csv));
    }
    out.sort();
    out
}

/// Every version on every app card loads, and removing it leaves no rows.
#[tokio::test]
async fn every_app_version_loads_and_removes_completely() {
    let f = fixture().await;
    let cookie = f.session().await;
    let mut versions: Vec<(&str, String)> = Vec::new();
    for (theme, tools, csv) in theme_demo_needs() {
        for t in tools {
            if let Some(v) = app_for(&t).filter(|(_, v)| !v.is_empty()) {
                versions.push(v);
            }
        }
        if csv {
            versions.push(("store", format!("store-{theme}")));
        }
    }
    versions.sort();
    versions.dedup();
    let mut problems = Vec::new();
    for (card, variant) in versions {
        let before = table_counts(&f.state.db).await;
        let loaded = submit(&f, &cookie, "tool", &[("tool", card), ("variant", &variant), ("images", "1")]).await;
        if !loaded.location.starts_with("/vuuut/demos/?ok=") {
            problems.push(format!("{card}/{variant}: {}", loaded.flash()));
        }
        submit(&f, &cookie, "remove", &[("batch", "all")]).await;
        let left = leftovers(&before, &table_counts(&f.state.db).await);
        if !left.is_empty() {
            problems.push(format!("{card}/{variant}: left {}", left.join(", ")));
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// The app samples cover the theme demos: load the versions a theme's demo
/// uses from the app cards, then install that demo. It reuses them (no
/// error, no second copy of any app's records).
#[tokio::test]
async fn app_samples_cover_every_theme_demos_app_content() {
    let f = fixture().await;
    let cookie = f.session().await;
    let app_tables = |counts: &std::collections::BTreeMap<String, i64>| -> std::collections::BTreeMap<String, i64> {
        counts
            .iter()
            .filter(|(t, _)| {
                [
                    "ecom_",
                    "booking_",
                    "portfolio_",
                    "events",
                    "jobs_",
                    "ims_",
                    "notice",
                    "properties",
                    "forum",
                    "community_",
                    "podcast_",
                    "lms_",
                    "directory_",
                    "people",
                ]
                .iter()
                .any(|p| t.starts_with(p))
            })
            .map(|(t, n)| (t.clone(), *n))
            .collect()
    };
    let mut problems = Vec::new();
    for (theme, tools, csv) in theme_demo_needs() {
        if tools.is_empty() && !csv {
            continue;
        }
        submit(&f, &cookie, "remove", &[("batch", "all")]).await;
        for t in tools.iter().filter(|t| !t.starts_with("notices-") && !t.starts_with("reviews")) {
            let (card, variant) = app_for(t).unwrap_or_else(|| panic!("{theme}: no app card loads {t}"));
            let r = submit(&f, &cookie, "tool", &[("tool", card), ("variant", &variant), ("images", "1")]).await;
            assert!(r.location.starts_with("/vuuut/demos/?ok="), "{theme} {t}: {}", r.flash());
        }
        if csv {
            let r = submit(
                &f,
                &cookie,
                "tool",
                &[("tool", "store"), ("variant", &format!("store-{theme}")), ("images", "1")],
            )
            .await;
            assert!(r.location.starts_with("/vuuut/demos/?ok="), "{theme} products: {}", r.flash());
        }
        let apps = app_tables(&table_counts(&f.state.db).await);
        let installed = submit(&f, &cookie, "theme", &[("theme", &theme), ("images", "1")]).await;
        if !installed.location.starts_with("/vuuut/demos/?ok=") {
            problems.push(format!("{theme}: {}", installed.flash()));
        }
        let after = app_tables(&table_counts(&f.state.db).await);
        let grew: Vec<String> = after
            .iter()
            .filter(|(t, n)| apps.get(*t).copied().unwrap_or(0) < **n)
            .map(|(t, n)| format!("{t} {} -> {n}", apps.get(t).copied().unwrap_or(0)))
            .collect();
        if !grew.is_empty() {
            problems
                .push(format!("{theme}: the demo added app records the app samples did not have: {}", grew.join(", ")));
        }
    }
    submit(&f, &cookie, "remove", &[("batch", "all")]).await;
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// Whether this checkout has the theme: a clone of this repository (and CI)
/// has only the free ones, the paid themes live in a private one.
fn theme_is_here(theme: &str) -> bool {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes").join(theme);
    dir.join("package.json").is_file()
}

/// One address of the public site.
async fn visit(f: &Fixture, path: &str) -> String {
    let request =
        Request::builder().uri(path).header("host", HOST).header("accept", "*/*").body(Body::empty()).unwrap();
    let response = vuuut_front::site_router(f.state.clone()).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK, "{path}");
    String::from_utf8_lossy(&to_bytes(response.into_body(), 20_000_000).await.unwrap()).into_owned()
}

/// A theme's demo can bring its homepage as a page of the builder: it is the
/// homepage while that theme is active, opens in the builder, and leaves
/// nothing behind when the demo is removed.
#[tokio::test]
async fn a_theme_demo_brings_its_homepage_as_a_builder_page() {
    let f = fixture().await;
    let cookie = f.session().await;
    let activate = |theme: &'static str| {
        let (settings, db) = (f.state.settings.clone(), f.state.db.clone());
        async move { settings.set(&db, "active_theme", &serde_json::json!(theme)).await }
    };
    let homes = || f.state.settings.get("builder_theme_homepages").unwrap_or_default();
    let batch = |theme: &'static str| {
        sqlx::query_scalar::<_, String>("SELECT id FROM dummy_batches WHERE label = ?")
            .bind(format!("theme:{theme}"))
            .fetch_one(&f.state.db)
    };
    let page = |theme: &'static str| homes()[theme].as_str().unwrap_or_default().to_string();

    // The owner has a page at that address, and a homepage of their own.
    let own = vuuut_db::repos::posts::NewPost {
        title: "Our home".into(),
        slug: Some("home".into()),
        html: Some("<p>Written by the owner</p>".into()),
        post_type: "page".into(),
        status: "published".into(),
        visibility: "public".into(),
        author_ids: vec![f.owner.clone()],
        ..Default::default()
    };
    let own = vuuut_db::repos::posts::insert(&f.state.db, &own, &f.owner).await.unwrap();
    f.state.settings.set(&f.state.db, "title", &serde_json::json!("Demo homes")).await.unwrap();
    activate("first-home").await.unwrap();
    let before = table_counts(&f.state.db).await;
    assert!(!visit(&f, "/").await.contains("Welcome to"));

    // Installed, the theme's homepage is a published page called Home.
    let installed = submit(&f, &cookie, "theme", &[("theme", "first-home")]).await;
    assert!(installed.flash().contains("1 page"), "{}", installed.flash());
    let first = page("first-home");
    let home = visit(&f, "/").await;
    assert!(home.contains("Welcome to first-home"), "{home}");
    assert!(home.contains("<title>Demo homes</title>"), "the site's own title, not \u{201c}Home\u{201d}: {home}");
    assert!(!home.contains(r#"type="text/markdown""#), "the root has no .md of its own");
    let (title, status, slug): (String, String, String) =
        sqlx::query_as("SELECT title, status, slug FROM posts WHERE id = ?")
            .bind(&first)
            .fetch_one(&f.state.db)
            .await
            .unwrap();
    assert_eq!((title.as_str(), status.as_str(), slug.as_str()), ("Home", "published", "home-2"));
    // At its own address it names the root as the one to list.
    let at_own = visit(&f, "/home-2/").await;
    assert!(at_own.contains(&format!(r#"<link rel="canonical" href="{ORIGIN}/" />"#)), "{at_own}");
    let sitemap = visit(&f, "/sitemap-pages.xml").await;
    assert!(sitemap.contains(&format!("<loc>{ORIGIN}/</loc>")) && !sitemap.contains("home-2"), "{sitemap}");
    assert!(visit(&f, "/home/").await.contains("Written by the owner"));

    // It opens in the builder, and the list and the settings name it.
    let open = send(&f.state, "GET", &format!("/pages/{first}/"), Some(&cookie), None, None).await;
    assert_eq!(open.location, format!("/vuuut/posts/{first}/builder/"));
    let list = send(&f.state, "GET", "/pages/", Some(&cookie), None, None).await.body;
    assert_eq!(list.matches("Homepage</span>").count(), 1, "{list}");
    let settings = send(&f.state, "GET", "/builder/settings/", Some(&cookie), None, None).await.body;
    assert!(settings.contains("From the First Home demo."), "{settings}");

    // Each theme shows its own; one without a demo shows its regular home.
    submit(&f, &cookie, "theme", &[("theme", "second-home")]).await;
    assert!(visit(&f, "/").await.contains("Welcome to first-home"));
    activate("second-home").await.unwrap();
    assert!(visit(&f, "/").await.contains("Welcome to second-home"));
    activate("wayletter").await.unwrap();
    assert!(!visit(&f, "/").await.contains("Welcome to"));

    // Removed in any order, each gives its theme the regular home back.
    activate("first-home").await.unwrap();
    let id = batch("first-home").await.unwrap();
    submit(&f, &cookie, "remove", &[("batch", &id)]).await;
    assert!(!visit(&f, "/").await.contains("Welcome to"));
    activate("second-home").await.unwrap();
    assert!(visit(&f, "/").await.contains("Welcome to second-home"));
    let id = batch("second-home").await.unwrap();
    submit(&f, &cookie, "remove", &[("batch", &id)]).await;
    assert!(!visit(&f, "/").await.contains("Welcome to"));
    assert_eq!(homes(), serde_json::json!({}));
    assert_eq!(leftovers(&before, &table_counts(&f.state.db).await), Vec::<String>::new());

    // A homepage the owner had picked waits behind the demo's and is back
    // when it goes.
    f.state.settings.set(&f.state.db, "builder_homepage", &serde_json::json!(own.id)).await.unwrap();
    assert!(visit(&f, "/").await.contains("Written by the owner"));
    submit(&f, &cookie, "theme", &[("theme", "second-home")]).await;
    assert!(visit(&f, "/").await.contains("Welcome to second-home"));
    // Saving the builder's settings changes nothing by itself …
    let second = page("second-home");
    let form = |home: &str| {
        send_form(
            &f.state,
            "/builder/settings/",
            &cookie,
            vec![("builder_enabled", "1".into()), ("builder_homepage", home.into())],
        )
    };
    form(&second).await;
    assert_eq!(page("second-home"), second);
    assert_eq!(f.state.settings.get_str("builder_homepage"), Some(own.id.clone()));
    // … and picking another page there replaces the demo's.
    form(&own.id).await;
    assert_eq!(homes(), serde_json::json!({}));
    assert!(visit(&f, "/").await.contains("Written by the owner"));
    submit(&f, &cookie, "remove", &[("batch", "all")]).await;
    assert!(visit(&f, "/").await.contains("Written by the owner"));
    assert_eq!(leftovers(&before, &table_counts(&f.state.db).await), Vec::<String>::new());

    // With the builder off the demo switches it on, and off again.
    f.state.settings.set(&f.state.db, "builder_homepage", &serde_json::json!("")).await.unwrap();
    f.state.settings.set(&f.state.db, "builder_enabled", &serde_json::json!(false)).await.unwrap();
    submit(&f, &cookie, "theme", &[("theme", "second-home")]).await;
    assert!(visit(&f, "/").await.contains("Welcome to second-home"));
    // Switched off by hand, a layout has nothing to show: the regular home.
    f.state.settings.set(&f.state.db, "builder_enabled", &serde_json::json!(false)).await.unwrap();
    assert!(!visit(&f, "/").await.contains("Welcome to"));
    f.state.settings.set(&f.state.db, "builder_enabled", &serde_json::json!(true)).await.unwrap();
    submit(&f, &cookie, "remove", &[("batch", "all")]).await;
    assert_eq!(f.state.settings.get("builder_enabled"), Some(serde_json::json!(false)));
}

async fn send_form(state: &vuuut_api::AppState, uri: &str, cookie: &str, fields: Vec<(&str, String)>) {
    let fields: Vec<(&str, &str)> = fields.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let r = send(state, "POST", uri, Some(cookie), Some(ORIGIN), Some(&fields)).await;
    assert!(r.flash().contains("saved"), "{}", r.location);
}
