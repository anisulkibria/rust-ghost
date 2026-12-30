//! Tools, end to end: the hub, the moved pages and their old URLs, and the
//! Redirects and Routes editors — what they show, what saving writes, and
//! what the testers say about an address.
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

    /// A published entry, in `locale` (None = the default) and translation
    /// `group`.
    #[allow(dead_code)]
    async fn entry(
        &self,
        kind: &str,
        slug: &str,
        title: &str,
        locale: Option<&str>,
        group: Option<&str>,
        status: &str,
    ) -> String {
        let id = vuuut_core::ids::new_id();
        sqlx::query(
            "INSERT INTO posts (id, uuid, title, slug, html, plaintext, type, status, visibility, locale, translation_group, created_at, updated_at, published_at) \
             VALUES (?, ?, ?, ?, '<p>x</p>', 'x', ?, ?, 'public', ?, ?, '2026-11-01 00:00:00', '2026-11-01 00:00:00', '2026-11-01 00:00:00')",
        )
        .bind(&id)
        .bind(vuuut_core::ids::uuid_v4())
        .bind(title)
        .bind(slug)
        .bind(kind)
        .bind(status)
        .bind(locale)
        .bind(group)
        .execute(&self.state.db)
        .await
        .unwrap();
        id
    }
}

async fn fixture() -> Fixture {
    fixture_with_theme("wayletter").await
}

async fn fixture_with_theme(theme: &str) -> Fixture {
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    let owner = vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!(ORIGIN)),
        ("title".into(), serde_json::json!("Languages test")),
        ("timezone".into(), serde_json::json!("Etc/UTC")),
    ]));
    let content = std::env::temp_dir().join(format!("vuuut-tools-test-{}", vuuut_core::ids::new_id()));
    std::fs::create_dir_all(&content).unwrap();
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
        url_resolver: vuuut_api::themes::url_resolver_live(router.clone(), settings.clone()),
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

#[tokio::test]
async fn the_hub_lists_every_tool_with_its_state() {
    let f = fixture().await;
    let cookie = f.session().await;
    let page = get(&f.state, "/tools/", &cookie).await;
    assert_eq!(page.status, StatusCode::OK);
    for href in ["/vuuut/navigations/", "/vuuut/announcement/", "/vuuut/routes/", "/vuuut/backups/"] {
        assert!(page.body.contains(&format!(r#"class="tool-card" href="{href}""#)), "{href} missing");
    }
    // Languages, Security, Machine payments, Integrations, Code injection,
    // Search and Staffs were tools until 2026-12-10; their pages remain but
    // none of them is offered here any more.
    for gone in [
        "/vuuut/machine-payments/",
        "/vuuut/languages/",
        "/vuuut/security/",
        "/vuuut/integrations/",
        "/vuuut/code-injection/",
        "/vuuut/search/",
        "/vuuut/staffs/",
        "/vuuut/history/",
        "/vuuut/seo/",
        "/vuuut/analytics/",
        "/vuuut/cookies/",
        "/vuuut/sharing/",
        "/vuuut/caching/",
        "/vuuut/memberships/",
        "/vuuut/newsletters/",
    ] {
        assert!(!page.body.contains(&format!(r#"class="tool-card" href="{gone}""#)), "{gone} still a tool card");
    }
    assert!(page.body.contains("0 redirects"), "the merged card counts redirects");
    assert!(page.body.contains(r#"href="/vuuut/tools/""#), "rail links to Tools");
}

/// Whether a screen leads back to its hub: by the first link of the bar over
/// it, or by the arrow in its head where it has no bar.
fn leads_back_to(body: &str, hub: &str) -> bool {
    body.contains(&format!(r#"class="tool-nav-all" href="/vuuut/{hub}/""#))
        || body.contains(&format!(r#"title="Back to {hub}""#))
}

#[tokio::test]
async fn the_moved_pages_open_at_their_new_urls_and_the_old_ones_redirect() {
    let f = fixture().await;
    let cookie = f.session().await;
    for (old, new) in [
        ("/design/", "/vuuut/customizations/"),
        ("/navigation/", "/vuuut/navigations/"),
        ("/settings/site/", "/vuuut/announcement/"),
        ("/settings/advanced/", "/vuuut/tools/"),
        ("/settings/migration/", "/vuuut/backups/import/"),
        ("/migrations/", "/vuuut/backups/import/"),
    ] {
        let r = get(&f.state, old, &cookie).await;
        assert!(r.status.is_redirection(), "{old} → {}", r.status);
        assert_eq!(r.location, new);
        let page = get(&f.state, new.trim_start_matches("/vuuut"), &cookie).await;
        assert_eq!(page.status, StatusCode::OK, "{new}");
        assert!(leads_back_to(&page.body, "tools") || new == "/vuuut/tools/", "{new} goes back up the Tools tree");
        assert!(
            page.body.contains(r#"class="nav-item active" href="/vuuut/tools/""#),
            "{new} lights Tools in the rail"
        );
    }
    // History became a settings group on 2026-12-10 at the same address;
    // its old /settings/ bookmark still lands there, under Settings.
    let r = get(&f.state, "/settings/history/", &cookie).await;
    assert!(r.status.is_redirection());
    assert_eq!(r.location, "/vuuut/history/");
    let page = get(&f.state, "/history/", &cookie).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(leads_back_to(&page.body, "settings"), "History goes back to the settings hub");
    assert!(page.body.contains(r#"class="nav-item active" href="/vuuut/settings/""#), "History lights Settings");
    assert!(page.body.contains(r#"href="/vuuut/history/settings/""#), "History has a Settings tab");
    // Machine payments was a tool until 2026-12-10; both of its old addresses
    // land on the section of Settings → Payments it became. Languages and
    // Security kept their pages, so their old /settings/ addresses lead to
    // the same places they always did.
    for (old, new) in [
        ("/machine-payments/", "/vuuut/payments/#machine"),
        ("/settings/machine-payments/", "/vuuut/payments/#machine"),
        ("/settings/languages/", "/vuuut/languages/settings/"),
        ("/settings/security/", "/vuuut/security/settings/"),
    ] {
        let r = get(&f.state, old, &cookie).await;
        assert!(r.status.is_redirection(), "{old} → {}", r.status);
        assert_eq!(r.location, new, "{old}");
    }
    let payments = get(&f.state, "/payments/", &cookie).await;
    assert!(
        payments.body.contains(r#"<div class="section" id="machine">Machine payments</div>"#),
        "the machine payments section is on the Payments settings page"
    );
    assert!(payments.body.contains("machine-payments.js"), "its script is linked");
    let custom = get(&f.state, "/customizations/", &cookie).await;
    assert!(custom.body.contains("/edit/\">"), "Customizations links to the theme's code");
    assert!(custom.body.contains("Edit theme code"));
    let settings = get(&f.state, "/settings/", &cookie).await;
    assert!(!settings.body.contains("Announcement"));
}

#[tokio::test]
async fn integrations_code_injection_search_and_staff_are_settings() {
    // Tools until 2026-12-10. Every page kept its address; the old /settings/
    // links still lead to them, and now they all sit under Settings.
    let f = fixture().await;
    let cookie = f.session().await;
    let hub = get(&f.state, "/settings/", &cookie).await;
    for (href, title) in [
        ("/vuuut/integrations/", "Integrations"),
        ("/vuuut/code-injection/", "Code injection"),
        ("/vuuut/search/", "Search"),
        ("/vuuut/staffs/", "Staffs"),
    ] {
        assert!(hub.body.contains(&format!(r#"href="{href}""#)), "{href} not on the settings hub");
        assert!(hub.body.contains(title), "{title}");
    }
    for (old, new) in [
        ("/settings/code-injection/", "/vuuut/code-injection/"),
        ("/settings/staff/", "/vuuut/staffs/"),
        ("/settings/integrations/", "/vuuut/integrations/"),
        ("/settings/integrations/slack/", "/vuuut/integrations/slack/"),
    ] {
        let r = get(&f.state, old, &cookie).await;
        assert!(r.status.is_redirection(), "{old} → {}", r.status);
        assert_eq!(r.location, new);
    }
    for (path, back) in [
        ("/integrations/", "Back to settings"),
        ("/code-injection/", "Back to settings"),
        ("/search/", "Back to settings"),
        ("/search/insights/", "Back to settings"),
        ("/staffs/", "Back to settings"),
        ("/integrations/slack/", "Back to integrations"),
    ] {
        let page = get(&f.state, path, &cookie).await;
        assert_eq!(page.status, StatusCode::OK, "{path}");
        assert!(
            page.body.contains(&format!(r#"title="{back}""#))
                || (back == "Back to settings" && leads_back_to(&page.body, "settings")),
            "{path} goes back to {back}"
        );
        assert!(
            page.body.contains(r#"class="nav-item active" href="/vuuut/settings/""#),
            "{path} lights Settings in the rail"
        );
    }
    // Integrations and Code injection are two groups again, each its own page.
    for (path, h1) in [("/integrations/", "Integrations"), ("/code-injection/", "Code injection")] {
        let page = get(&f.state, path, &cookie).await;
        assert!(page.body.contains(&format!("<h1>{h1}</h1>")), "{path}");
    }
    // Code injection still saves where it always did.
    let saved = post(
        &f.state,
        "/code-injection/",
        &cookie,
        &[("codeinjection_head", "<!-- hi -->"), ("codeinjection_foot", "")],
    )
    .await;
    assert!(saved.status.is_redirection(), "{}", saved.status);
    assert_eq!(f.state.settings.get_str("codeinjection_head").as_deref(), Some("<!-- hi -->"));
}

#[tokio::test]
async fn broadsheet_homepage_preview_uses_unsaved_order_without_polluting_the_public_cache() {
    if !theme_is_here("broadsheet") {
        return;
    }
    use vuuut_db::repos::tags::{insert, NewTag};

    let f = fixture_with_theme("broadsheet").await;
    let cookie = f.session().await;
    for (name, posts) in [("Climate Desk", 2), ("Arts Desk", 1), ("Empty Desk", 0)] {
        let tag = insert(&f.state.db, &NewTag { name: name.into(), ..Default::default() }).await.unwrap();
        for n in 0..posts {
            let slug = format!("{}-{n}", tag.slug.as_deref().unwrap());
            let entry = f.entry("post", &slug, &slug, None, None, "published").await;
            sqlx::query("INSERT INTO posts_tags (id, post_id, tag_id, sort_order) VALUES (?, ?, ?, 0)")
                .bind(vuuut_core::ids::new_id())
                .bind(entry)
                .bind(&tag.id)
                .execute(&f.state.db)
                .await
                .unwrap();
        }
    }
    f.state.settings.set(&f.state.db, vuuut_core::caching::SETTING_PAGE_CACHE, &serde_json::json!(true)).await.unwrap();
    let public = || async {
        let response = vuuut_front::site_router(f.state.clone()).oneshot(Request::new(Body::empty())).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        String::from_utf8(to_bytes(response.into_body(), usize::MAX).await.unwrap().to_vec()).unwrap()
    };
    let climate = "More in Climate Desk";
    let arts = "More in Arts Desk";
    let homepage = public().await;
    assert!(homepage.find(climate).unwrap() < homepage.find(arts).unwrap());
    assert!(!homepage.contains("More in Empty Desk"));

    let custom = get(&f.state, "/customizations/", &cookie).await;
    assert!(custom.body.contains("Homepage section tags"));
    assert!(custom.body.contains("Live site preview"));

    let response = vuuut_admin_ui::admin_ui_router(f.state.clone())
        .with_state(f.state.clone())
        .oneshot(
            Request::post("/customizations/preview/")
                .header("host", HOST)
                .header("origin", ORIGIN)
                .header("cookie", &cookie)
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"homepage_section_tags":" arts-desk, missing, climate-desk, arts-desk, empty-desk "}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["cache-control"], "private, no-store");
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let result: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let preview = result["html"].as_str().unwrap();
    assert!(preview.contains(r#"class="np-home""#));
    assert!(preview.contains("/tag/arts-desk/"));
    assert!(preview.find(arts).unwrap() < preview.find(climate).unwrap());
    assert_eq!(preview.matches(arts).count(), 1);
    assert!(!preview.contains("More in Empty Desk"));
    assert_eq!(public().await, homepage);

    let saved = post(&f.state, "/customizations/", &cookie, &[("homepage_section_tags", "arts-desk")]).await;
    assert!(saved.flash().contains("Design settings saved"));
    let homepage = public().await;
    assert!(homepage.contains(arts));
    assert!(!homepage.contains(climate));
}

#[tokio::test]
async fn redirects_are_edited_saved_and_tested_on_screen() {
    let f = fixture().await;
    let cookie = f.session().await;
    let saved = post(
        &f.state,
        "/routes/redirects/",
        &cookie,
        &[
            ("status", "301"),
            ("from", "/old/"),
            ("to", "/new/"),
            ("status", "302"),
            ("from", "/post/(\\d+)/"),
            ("to", "/posts/$1/"),
            ("status", "301"),
            ("from", ""),
            ("to", ""),
        ],
    )
    .await;
    assert!(saved.status.is_redirection(), "{}", saved.body);
    assert!(saved.flash().contains("2 rules"), "{}", saved.flash());
    let on_disk = std::fs::read_to_string(f.state.config.content_path().join("redirects.yaml")).unwrap();
    assert!(on_disk.contains("/old/") && on_disk.contains("302"));

    let page = get(&f.state, "/routes/redirects/?test=/post/12", &cookie).await;
    assert!(page.body.contains("Rule 2 catches"), "tester names the rule");
    assert!(page.body.contains("/posts/12/"));
    assert!(page.body.contains("rx-hit"), "the matching row is highlighted");
    assert!(page.body.contains(r#"value="/old/""#), "rules are on screen");
    assert!(page.body.contains("Pattern") && page.body.contains("Exact"));

    let miss = get(&f.state, "/routes/redirects/?test=/bold/", &cookie).await;
    assert!(miss.body.contains("No redirect rule catches it"), "a plain path matches only itself");
    assert!(miss.body.contains("test-result"), "and routing's answer follows");

    // one tool, two tabs; the old address still lands on the tab
    let hub = get(&f.state, "/tools/", &cookie).await;
    assert!(
        hub.body.contains("Routes &amp; Redirects")
            && !hub.body.contains(r#"class="tool-card" href="/vuuut/redirects/""#)
    );
    assert!(
        page.body.contains(r#"class="tool-nav-item on" href="/vuuut/routes/redirects/""#)
            && page.body.contains(r#"href="/vuuut/routes/""#)
    );
    assert_eq!(get(&f.state, "/redirects/?test=/old/", &cookie).await.location, "/vuuut/routes/redirects/?test=/old/");

    // a broken pattern is refused, and what was typed comes back
    let bad =
        post(&f.state, "/routes/redirects/", &cookie, &[("status", "301"), ("from", "/a/(b/"), ("to", "/c/")]).await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(bad.body.contains("Nothing was saved") && bad.body.contains(r#"value="/a/(b/""#));
    assert_eq!(f.state.redirects.read().await.rules().len(), 2, "live rules untouched");
}

#[tokio::test]
async fn routes_are_edited_saved_and_tested_on_screen() {
    let f = fixture().await;
    let cookie = f.session().await;
    let page = get(&f.state, "/routes/?test=/hello/", &cookie).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains(r#"name="c_permalink" value="/{slug}/""#), "default collection on screen");
    assert!(page.body.contains("<b>Post</b>"), "{}", page.body.split("test-result").nth(1).unwrap_or(""));

    let saved = post(
        &f.state,
        "/routes/",
        &cookie,
        &[
            ("r_start", "1"),
            ("r_path", "/team/"),
            ("r_templates", "page"),
            ("r_filter", ""),
            ("c_start", "1"),
            ("c_path", "/blog/"),
            ("c_permalink", "/blog/{slug}/"),
            ("c_filter", ""),
            ("c_templates", "index"),
            ("c_rss", "on"),
            ("tag_on", "1"),
            ("tag", "/topic/{slug}/"),
            ("author", "/author/{slug}/"),
        ],
    )
    .await;
    assert!(saved.status.is_redirection(), "{}", saved.body);
    let on_disk = std::fs::read_to_string(f.state.config.content_path().join("routes.yaml")).unwrap();
    assert!(on_disk.contains("/blog/{slug}/") && on_disk.contains("/topic/{slug}/"), "{on_disk}");
    assert!(!on_disk.contains("author"), "switched-off taxonomy is gone");

    let page = get(&f.state, "/routes/?test=/blog/hello/", &cookie).await;
    assert!(page.body.contains("collection <b>blog</b>"), "tester follows the new routes");
    let tag = get(&f.state, "/routes/?test=/topic/news/", &cookie).await;
    assert!(tag.body.contains("Tag archive"));
    let custom = get(&f.state, "/routes/?test=/team/", &cookie).await;
    assert!(custom.body.contains("Template page"));

    let bad =
        post(&f.state, "/routes/", &cookie, &[("c_start", "1"), ("c_path", "/"), ("c_permalink", "/post/")]).await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(bad.body.contains("needs {slug}"));
}

#[tokio::test]
async fn backup_and_migration_is_one_tool_with_four_tabs() {
    let f = fixture().await;
    let cookie = f.session().await;
    let hub = get(&f.state, "/tools/", &cookie).await;
    assert!(hub.body.contains("Backup &amp; Migration"), "the hub card is renamed");
    assert!(!hub.body.contains(r#"href="/vuuut/migrations/""#), "no second card");

    let b = get(&f.state, "/backups/", &cookie).await;
    assert_eq!(b.status, StatusCode::OK);
    for tab in ["/vuuut/backups/migrate/", "/vuuut/backups/import/", "/vuuut/backups/exports/"] {
        assert!(b.body.contains(&format!(r#"href="{tab}""#)), "{tab} tab");
    }
    assert!(
        b.body.contains("No backups yet") && b.body.contains(r#"name="note""#) && b.body.contains(r#"name="keep""#)
    );

    let m = get(&f.state, "/backups/migrate/", &cookie).await;
    assert_eq!(m.status, StatusCode::OK);
    for source in ["ghost", "wordpress", "substack", "feed"] {
        assert!(m.body.contains(&format!(r#"name="source" value="{source}""#)), "{source}");
    }
    let i = get(&f.state, "/backups/import/", &cookie).await;
    assert!(i.body.contains(r#"action="/vuuut/backups/import/""#) && i.body.contains("WordPress"));
    let e = get(&f.state, "/backups/exports/", &cookie).await;
    assert!(e.body.contains(r#"action="/vuuut/backups/export/""#) && e.body.contains("Download archive"));
    assert!(e.body.contains(r#"href="/vuuut/backups/export/wordpress/""#), "Export for WordPress");
    assert!(
        e.body.contains(r#"name="tool_shop""#) && e.body.contains(r#"name="tool_courses""#),
        "tools' data is exportable"
    );
}

#[tokio::test]
async fn crm_and_automations_is_one_tool_with_both_engines_on_one_tab() {
    let f = fixture().await;
    let cookie = f.session().await;
    let hub = get(&f.state, "/tools/", &cookie).await;
    assert!(hub.body.contains("CRM &amp; Automations"), "the hub card is renamed");
    assert!(!hub.body.contains(r#"href="/vuuut/automations/""#), "no second card");

    let a = get(&f.state, "/crm/automations/", &cookie).await;
    assert_eq!(a.status, StatusCode::OK);
    assert!(
        a.body.contains("Contact journeys") && a.body.contains("Member email sequences"),
        "both engines are listed"
    );
    assert!(
        a.body.contains(r#"action="/vuuut/crm/automations/new/""#)
            && a.body.contains(r#"href="/vuuut/crm/journeys/new/""#)
    );
    assert!(!a.body.contains(r#"href="/vuuut/crm/journeys/""#), "no separate Journeys tab");

    // the old addresses land on the tab, flashes and views included
    let old = get(&f.state, "/automations/?view=archived", &cookie).await;
    assert_eq!(old.location, "/vuuut/crm/automations/?view=archived");
    let old = get(&f.state, "/crm/journeys/", &cookie).await;
    assert_eq!(old.location, "/vuuut/crm/automations/");

    // a member sequence is created and edited inside the CRM shell
    let made = post(&f.state, "/crm/automations/new/", &cookie, &[]).await;
    assert!(
        made.location.starts_with("/vuuut/crm/automations/") && made.location.len() > "/vuuut/crm/automations/".len(),
        "{}",
        made.location
    );
    let id = made.location.trim_start_matches("/vuuut/crm/automations/").trim_end_matches('/').to_string();
    let old = get(&f.state, &format!("/automations/{id}/"), &cookie).await;
    assert_eq!(old.location, format!("/vuuut/crm/automations/{id}/"));
    let e = get(&f.state, &format!("/crm/automations/{id}/"), &cookie).await;
    assert_eq!(e.status, StatusCode::OK);
    assert!(
        e.body.contains("Member sequence") && e.body.contains(r#"href="/vuuut/crm/contacts/""#),
        "the CRM tabs frame the editor"
    );
    assert!(e.body.contains(&format!(r#"action="/vuuut/crm/automations/{id}/""#)));
}

#[tokio::test]
async fn growth_lives_in_growth_and_social_sharing() {
    let f = fixture().await;
    let cookie = f.session().await;
    // A settings group since 2026-12-10: listed on the settings hub, not Tools.
    let hub = get(&f.state, "/settings/", &cookie).await;
    assert!(hub.body.contains("Sharing"), "the settings card is named");
    assert!(!hub.body.contains(r#"href="/vuuut/growth/""#), "no second card");

    // the old page sends each part to its tab
    assert_eq!(get(&f.state, "/growth/", &cookie).await.location, "/vuuut/sharing/recommendations/");
    assert_eq!(
        get(&f.state, "/growth/?sf_layout=minimal", &cookie).await.location,
        "/vuuut/sharing/signup-forms/?sf_layout=minimal"
    );

    let r = post(
        &f.state,
        "/sharing/recommendations/new/",
        &cookie,
        &[("url", "https://example.com"), ("title", "Example")],
    )
    .await;
    assert!(r.location.starts_with("/vuuut/sharing/recommendations/?"), "{}", r.location);
    let page = get(&f.state, "/sharing/recommendations/", &cookie).await;
    assert!(
        page.body.contains(r#"value="Example""#) && page.body.contains(r#"action="/vuuut/sharing/recommendations/""#)
    );

    let s = get(&f.state, "/sharing/signup-forms/?sf_layout=minimal", &cookie).await;
    assert!(s.body.contains(r#"action="/vuuut/sharing/signup-forms/""#) && s.body.contains("data-button-color"));

    // Explore: nobody has chosen, so a site on its own server is not listed
    let explore = "/sharing/explore/";
    let e = get(&f.state, explore, &cookie).await;
    assert!(e.body.contains("List this site") && e.body.contains("Nothing is sent to Explore"));
    assert!(!e.body.contains("Ghost Explore") && !e.body.contains("Share growth") && !e.body.contains("Coming soon"));
    assert_eq!((vuuut_api::explore::chosen(&f.state), vuuut_api::explore::listed(&f.state)), (None, false));

    // The address of this site is local, so switching it on sends nothing
    let r = post(&f.state, "/growth/explore/", &cookie, &[("explore_listing", "1")]).await;
    assert!(r.location.starts_with("/vuuut/sharing/explore/"), "{}", r.location);
    assert_eq!(vuuut_api::explore::chosen(&f.state), Some(true));
    let e = get(&f.state, explore, &cookie).await;
    assert!(e.body.contains("Share growth") && e.body.contains("See it in Explore"));
    post(&f.state, "/growth/explore/", &cookie, &[("explore_listing", "1"), ("explore_ping_growth", "1")]).await;
    assert!(f.state.settings.get_bool("explore_ping_growth"));

    // Off is off for the numbers too
    post(&f.state, "/growth/explore/", &cookie, &[("explore_ping_growth", "1")]).await;
    assert_eq!(vuuut_api::explore::chosen(&f.state), Some(false));
    assert!(!f.state.settings.get_bool("explore_ping_growth"));

    // On Vuuut Pro a site is listed until its owner says otherwise
    let mut hosted = f.state.clone();
    let mut config = (*hosted.config).clone();
    config.host_settings = serde_json::json!({"platform": {"secret": "s".repeat(40)}});
    hosted.config = std::sync::Arc::new(config);
    assert!(!vuuut_api::explore::listed(&hosted), "it was switched off");
    f.state.settings.set(&f.state.db, "explore_listing", &serde_json::json!("")).await.unwrap();
    assert!(vuuut_api::explore::listed(&hosted) && !vuuut_api::explore::listed(&f.state));
    let e = get(&hosted, explore, &cookie).await;
    assert!(e.body.contains("Vuuut Pro lists the sites it hosts") && !e.body.contains("Share growth"));
}

#[tokio::test]
async fn a_migration_refuses_private_addresses_and_missing_keys() {
    let f = fixture().await;
    let cookie = f.session().await;
    let r = post(&f.state, "/backups/migrate/", &cookie, &[("source", "wordpress"), ("url", "http://127.0.0.1:8080")])
        .await;
    assert!(r.flash().contains("public website"), "{}", r.location);
    assert!(r.location.starts_with("/vuuut/backups/migrate/?source=wordpress&"), "the choice is kept: {}", r.location);
    let r = post(&f.state, "/backups/migrate/", &cookie, &[("source", "ghost"), ("url", "https://example.com")]).await;
    assert!(r.flash().contains("API key"), "{}", r.flash());
    let r = post(&f.state, "/backups/migrate/", &cookie, &[("source", "nope"), ("url", "https://example.com")]).await;
    assert!(r.flash().contains("Pick where"), "{}", r.flash());
    // writes need the admin's own origin
    let forged = send(
        &f.state,
        "POST",
        "/backups/migrate/",
        Some(&cookie),
        Some("https://evil.test"),
        Some(&[("source", "feed"), ("url", "https://example.com")]),
    )
    .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
}

fn multipart(name: &str, bytes: &[u8]) -> (String, Vec<u8>) {
    let boundary = "bm-test-boundary";
    let mut out = Vec::new();
    out.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
    out.extend_from_slice(bytes);
    out.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), out)
}

async fn upload(state: &vuuut_api::AppState, uri: &str, cookie: &str, name: &str, bytes: &[u8]) -> Reply {
    let (ct, body) = multipart(name, bytes);
    let request = Request::builder()
        .method("POST")
        .uri(uri)
        .header("host", HOST)
        .header("accept", "text/html")
        .header("cookie", cookie)
        .header("origin", ORIGIN)
        .header("content-type", ct)
        .body(Body::from(body))
        .unwrap();
    let app = vuuut_admin_ui::admin_ui_router(state.clone()).with_state(state.clone());
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let location = response.headers().get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, location, body: String::from_utf8_lossy(&bytes).into_owned() }
}

#[tokio::test]
async fn wordpress_goes_out_and_comes_back_in() {
    let f = fixture().await;
    let cookie = f.session().await;
    let wxr = r#"<?xml version="1.0"?><rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/" xmlns:wp="http://wordpress.org/export/1.2/"><channel><title>Old</title>
<item><title>From WordPress</title><content:encoded><![CDATA[Line one

Line two]]></content:encoded><wp:post_name>from-wordpress</wp:post_name><wp:status>publish</wp:status><wp:post_type>post</wp:post_type>
<wp:post_date_gmt>2022-02-02 02:02:02</wp:post_date_gmt><category domain="post_tag" nicename="moved"><![CDATA[Moved]]></category></item>
<item><title>A menu item</title><wp:post_type>nav_menu_item</wp:post_type><wp:status>publish</wp:status></item>
</channel></rss>"#;
    let r = upload(&f.state, "/backups/import/", &cookie, "old.xml", wxr.as_bytes()).await;
    assert!(r.location.starts_with("/vuuut/backups/import/"), "{}", r.location);
    assert!(r.flash().starts_with("From WordPress: Imported 1 post"), "{}", r.flash());
    assert!(r.flash().contains("1 item was skipped"), "{}", r.flash());
    let (html, status): (vuuut_db::types::Text, String) =
        sqlx::query_as("SELECT html, status FROM posts WHERE slug = 'from-wordpress'")
            .fetch_one(&f.state.db)
            .await
            .unwrap();
    let html = html.0;
    assert_eq!(status, "published");
    assert!(html.contains("<p>Line one</p>"), "{html}");
    assert!(tag_names(&f).await.contains(&"Moved".to_string()));
    // the second time it updates, rather than copying
    upload(&f.state, "/backups/import/", &cookie, "old.xml", wxr.as_bytes()).await;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM posts WHERE slug LIKE 'from-wordpress%'")
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    assert_eq!(n, 1);

    let out = get(&f.state, "/backups/export/wordpress/", &cookie).await;
    assert_eq!(out.status, StatusCode::OK);
    assert!(out.body.contains("<wp:wxr_version>1.2</wp:wxr_version>") && out.body.contains("From WordPress"));
    let back = vuuut_core::content_import::wordpress(&out.body).unwrap();
    assert!(back.posts.iter().any(|p| p.slug == "from-wordpress" && p.tags.iter().any(|(n, _)| n == "Moved")));
}

#[tokio::test]
async fn tools_data_rides_in_the_export_and_back() {
    let f = fixture().await;
    let cookie = f.session().await;
    sqlx::query("INSERT INTO sliders (id, name, slug, data, created_at, updated_at) VALUES ('s1', 'Home hero', 'home-hero', '{}', '2026-01-01 00:00:00', '2026-01-01 00:00:00')")
        .execute(&f.state.db)
        .await
        .unwrap();
    let request = Request::builder()
        .uri("/backups/export/?tool_design=1")
        .header("host", HOST)
        .header("cookie", &cookie)
        .body(Body::empty())
        .unwrap();
    let app = vuuut_admin_ui::admin_ui_router(f.state.clone()).with_state(f.state.clone());
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap().to_vec();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
    assert!(zip.by_name("tools.json").is_ok());
    assert!(zip.by_name("export.json").is_err(), "only what was ticked");

    sqlx::query("DELETE FROM sliders").execute(&f.state.db).await.unwrap();
    let r = upload(&f.state, "/backups/import/", &cookie, "site-export.zip", &bytes).await;
    assert!(r.flash().contains("Tools' data"), "{}", r.flash());
    let name: String =
        sqlx::query_scalar("SELECT name FROM sliders WHERE id = 's1'").fetch_one(&f.state.db).await.unwrap();
    assert_eq!(name, "Home hero");
}

async fn tag_names(f: &Fixture) -> Vec<String> {
    sqlx::query_scalar("SELECT name FROM tags ORDER BY name").fetch_all(&f.state.db).await.unwrap()
}

#[tokio::test]
async fn a_backup_is_taken_restored_and_capped_at_ten() {
    let f = fixture().await;
    let cookie = f.session().await;

    // schedule
    let s = post(&f.state, "/backups/schedule/", &cookie, &[("schedule", "weekly")]).await;
    assert!(s.flash().contains("every week"), "{}", s.flash());
    assert_eq!(f.state.settings.get_str("backup_schedule").as_deref(), Some("weekly"));

    // a file under content/ rides along
    let images = f.state.config.content_path().join("images");
    std::fs::create_dir_all(&images).unwrap();
    std::fs::write(images.join("a.png"), b"one").unwrap();

    let before = tag_names(&f).await;
    let taken = post(&f.state, "/backups/create/", &cookie, &[("note", "  Before   the move ")]).await;
    assert!(taken.flash().starts_with("Backup taken"), "{}", taken.flash());
    let list = vuuut_api::backups::list(&f.state).await;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].note, "Before the move");
    let name = list[0].name.clone();
    assert!(list[0].rows > 0 && list[0].files == 1);

    // change the site: a new tag, a changed image, a new image, schedule off
    sqlx::query("INSERT INTO tags (id, name, slug, created_at, updated_at) VALUES ('tx', 'Added later', 'added-later', '2026-01-01 00:00:00', '2026-01-01 00:00:00')")
        .execute(&f.state.db).await.unwrap();
    std::fs::write(images.join("a.png"), b"two").unwrap();
    std::fs::write(images.join("b.png"), b"new").unwrap();
    post(&f.state, "/backups/schedule/", &cookie, &[("schedule", "daily")]).await;

    let page = get(&f.state, "/backups/", &cookie).await;
    assert!(page.body.contains(&name) && page.body.contains("Manual") && page.body.contains("Before the move"));

    let restored = post(&f.state, "/backups/restore/", &cookie, &[("name", &name)]).await;
    assert!(restored.flash().starts_with("Restored"), "{}", restored.flash());
    assert_eq!(tag_names(&f).await, before, "the database is back");
    assert_eq!(std::fs::read(images.join("a.png")).unwrap(), b"one", "files are back");
    assert!(!images.join("b.png").exists(), "files added since are gone");
    assert_eq!(
        f.state.settings.get_str("backup_schedule").as_deref(),
        Some("daily"),
        "the schedule survives a restore"
    );
    // still signed in, and the site before the restore was kept
    assert_eq!(get(&f.state, "/backups/", &cookie).await.status, StatusCode::OK);
    let list = vuuut_api::backups::list(&f.state).await;
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].kind, vuuut_api::backups::Kind::PreRestore);

    // undo the restore from that safety copy
    let undo = post(&f.state, "/backups/restore/", &cookie, &[("name", &list[0].name)]).await;
    assert!(undo.flash().starts_with("Restored"), "{}", undo.flash());
    assert!(tag_names(&f).await.contains(&"Added later".to_string()));

    // never more than ten, oldest first out
    for _ in 0..10 {
        vuuut_api::backups::create(&f.state, vuuut_api::backups::Kind::Manual).await.unwrap();
    }
    let list = vuuut_api::backups::list(&f.state).await;
    assert_eq!(list.len(), vuuut_api::backups::MAX_BACKUPS);
    assert!(
        !list.iter().any(|b| b.name == name),
        "the oldest went first: {name} still in {:?}",
        list.iter().map(|b| &b.name).collect::<Vec<_>>()
    );

    // fewer kept, when asked
    let s = post(&f.state, "/backups/schedule/", &cookie, &[("schedule", "daily"), ("keep", "3")]).await;
    assert!(s.flash().contains("The 3 most recent"), "{}", s.flash());
    vuuut_api::backups::create(&f.state, vuuut_api::backups::Kind::Manual).await.unwrap();
    let list = vuuut_api::backups::list(&f.state).await;
    assert_eq!(list.len(), 3);

    // delete, and a name that is not a backup is refused
    let del = post(&f.state, "/backups/delete/", &cookie, &[("name", &list[0].name)]).await;
    assert_eq!(del.flash(), "Backup deleted.");
    let bad = post(&f.state, "/backups/restore/", &cookie, &[("name", "../../data/ghost.db")]).await;
    assert!(bad.flash().starts_with("Nothing was restored"));
}

#[tokio::test]
async fn tool_settings_open_from_their_tools_and_old_links_redirect() {
    let f = fixture().await;
    let cookie = f.session().await;
    let settings = get(&f.state, "/settings/", &cookie).await;
    assert_eq!(settings.status, StatusCode::OK);
    for group in ["general", "emails", "features", "payments", "danger"] {
        assert!(settings.body.contains(&format!(r#"href="/vuuut/{group}/""#)), "{group}");
        let page = get(&f.state, &format!("/{group}/"), &cookie).await;
        assert_eq!(page.status, StatusCode::OK, "/{group}/");
        // the old address forwards, query string and all
        let old = get(&f.state, &format!("/settings/{group}/?ok=Saved"), &cookie).await;
        assert_eq!(old.status, StatusCode::PERMANENT_REDIRECT, "/settings/{group}/");
        assert!(old.location.starts_with(&format!("/vuuut/{group}/?ok=Saved")), "{}", old.location);
    }

    for (group, tool) in [("forms", "forms"), ("images", "media"), ("popups", "popups")] {
        let old = format!("/settings/{group}/");
        let path = format!("/{tool}/settings/");
        let href = format!("/vuuut{path}");
        assert!(!settings.body.contains(&format!(r#"href="/vuuut{old}""#)));
        assert!(!settings.body.contains(&format!(r#"href="{href}""#)));

        let tool_page = get(&f.state, &format!("/{tool}/"), &cookie).await;
        assert_eq!(tool_page.status, StatusCode::OK, "{tool}");
        assert!(tool_page.body.contains(&format!(r#"href="{href}""#)), "{tool}");

        let page = get(&f.state, &path, &cookie).await;
        assert_eq!(page.status, StatusCode::OK, "{path}");
        assert!(page.body.contains(&format!(r#"action="{href}""#)), "{path}");
        assert!(page.body.contains(&format!(r#"href="/vuuut/{tool}/""#)), "{path}");

        let bookmark = get(&f.state, &format!("{old}?tab=more"), &cookie).await;
        assert_eq!(bookmark.status, StatusCode::PERMANENT_REDIRECT, "{old}");
        assert_eq!(bookmark.location, format!("{href}?tab=more"));
        // A message the admin did not sign itself is not carried along (or
        // shown): anybody could write one into a link.
        let forged = get(&f.state, &format!("{old}?ok=Saved%20settings"), &cookie).await;
        assert_eq!(forged.location, href.to_string(), "{old}");
    }

    // Languages and Security are settings groups since 2026-12-10, so they
    // are listed on the hub itself — and they kept the settings addresses
    // they had as tools, which their old /settings/ pages still lead to.
    // SEO, Analytics, Cookies, Caching, Memberships and Newsletters
    // followed the same day, the same way.
    for group in ["languages", "security", "seo", "analytics", "cookies", "caching", "memberships", "newsletters"] {
        let href = format!("/vuuut/{group}/settings/");
        assert!(settings.body.contains(&format!(r#"href="{href}""#)), "{group} is on the settings hub");
        let page = get(&f.state, &format!("/{group}/settings/"), &cookie).await;
        assert_eq!(page.status, StatusCode::OK, "{group} settings page");
        assert!(leads_back_to(&page.body, "settings"), "{group} goes back to the hub");
        let bookmark = get(&f.state, &format!("/settings/{group}/?tab=more"), &cookie).await;
        assert_eq!(bookmark.status, StatusCode::PERMANENT_REDIRECT, "/settings/{group}/");
        assert_eq!(bookmark.location, format!("{href}?tab=more"));
    }

    let legacy_form = post(&f.state, "/settings/newsletters/new/", &cookie, &[("name", "Test")]).await;
    assert_eq!(legacy_form.status, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(legacy_form.location, "/vuuut/newsletters/settings/new/");

    let saved = post(&f.state, "/analytics/settings/", &cookie, &[("web_analytics", "1")]).await;
    assert_eq!(saved.status, StatusCode::SEE_OTHER);
    assert!(saved.location.starts_with("/vuuut/analytics/settings/?ok="));
    assert!(f.state.settings.get_bool("web_analytics"));

    let found = get(&f.state, "/omnisearch/?q=outbound+link+tagging", &cookie).await;
    assert!(found.body.contains(r#"href="/vuuut/analytics/settings/""#));
}

#[tokio::test]
async fn only_messages_the_admin_wrote_itself_are_shown() {
    let f = fixture().await;
    let cookie = f.session().await;

    // Typed into the address bar: the page opens, the message does not.
    let forged = get(&f.state, "/themes/?ok=Theme+%27test%27+is+now+active.", &cookie).await;
    assert_eq!(forged.status, StatusCode::OK);
    assert!(!forged.body.contains("is now active"), "a hand-written message is shown");
    let forged = get(&f.state, "/themes/?error=Your+password+has+expired", &cookie).await;
    assert!(!forged.body.contains("password has expired"));

    // From the admin itself: signed on the way out, shown on the way in.
    let done = post(&f.state, "/themes/source/activate/", &cookie, &[]).await;
    assert!(done.status.is_redirection(), "{}", done.status);
    // (the fixture has no such theme installed, so the admin answers with
    // an error — as much its own message as a success would be)
    assert!(
        (done.location.contains("ok=") || done.location.contains("error=")) && done.location.contains("fs="),
        "{}",
        done.location
    );
    let landed = get(&f.state, done.location.trim_start_matches("/vuuut"), &cookie).await;
    assert!(landed.body.contains(r#"class="banner "#) && landed.body.contains("source"), "the real message is shown");

    // The same signed address with its words changed shows nothing.
    let edited = done.location.trim_start_matches("/vuuut").replace("source", "test");
    assert_ne!(edited, done.location.trim_start_matches("/vuuut"));
    assert!(!get(&f.state, &edited, &cookie).await.body.contains(r#"class="banner "#), "an edited message is shown");
}

#[tokio::test]
async fn announcements_are_a_list_with_timers_and_the_live_one_reaches_the_site() {
    use vuuut_db::repos::announcements as repo;
    let f = fixture().await;
    let cookie = f.session().await;

    let empty = get(&f.state, "/announcement/", &cookie).await;
    assert_eq!(empty.status, StatusCode::OK);
    assert!(empty.body.contains("No announcements yet"));

    // One live for everybody, one waiting for next year, one for paid members.
    let r = post(
        &f.state,
        "/announcement/new/",
        &cookie,
        &[
            ("title", "Sale"),
            ("content", "Sale ends **Sunday**"),
            ("background", "accent"),
            ("visibility", "visitors"),
            ("visibility", "free_members"),
            ("visibility", "paid_members"),
            ("status", "off"),
            ("status", "on"),
            ("priority", "1"),
        ],
    )
    .await;
    assert!(r.status.is_redirection(), "{}", r.flash());
    assert_eq!(r.flash(), "Announcement created.");
    post(
        &f.state,
        "/announcement/new/",
        &cookie,
        &[
            ("title", "Later"),
            ("content", "Coming soon"),
            ("visibility", "visitors"),
            ("starts_at", "2099-01-01T09:00"),
            ("ends_at", "2099-01-02T09:00"),
            ("status", "off"),
            ("status", "on"),
        ],
    )
    .await;
    let bad = post(
        &f.state,
        "/announcement/new/",
        &cookie,
        &[("content", "Backwards"), ("starts_at", "2099-01-02T09:00"), ("ends_at", "2099-01-01T09:00")],
    )
    .await;
    assert_eq!(bad.flash(), "The end has to come after the start.");

    let all = repo::list(&f.state.db).await.unwrap();
    assert_eq!(all.len(), 2);
    let sale = all.iter().find(|a| a.title == "Sale").unwrap().clone();
    let later = all.iter().find(|a| a.title == "Later").unwrap().clone();
    assert_eq!(later.starts_at.as_deref(), Some("2099-01-01 09:00:00"));

    // The live one was written through to Ghost's settings at once.
    assert_eq!(f.state.settings.get_str("announcement_content").as_deref(), Some("Sale ends **Sunday**"));
    assert_eq!(f.state.settings.get_str("announcement_background").as_deref(), Some("accent"));

    let list = get(&f.state, "/announcement/", &cookie).await;
    assert!(list.body.contains(r#"<span class="chip published">Live</span>"#));
    assert!(list.body.contains(r#"<span class="chip scheduled">Scheduled</span>"#));
    let scheduled = get(&f.state, "/announcement/?show=scheduled", &cookie).await;
    assert!(scheduled.body.contains("Coming soon") && !scheduled.body.contains("Sale ends"));
    let edit = get(&f.state, &format!("/announcement/{}/", later.id), &cookie).await;
    assert!(edit.body.contains(r#"value="2099-01-01T09:00""#), "times come back in the site zone");

    // Turn off: the bar leaves the site.
    let off = post(&f.state, &format!("/announcement/{}/off/", sale.id), &cookie, &[]).await;
    assert!(off.status.is_redirection());
    assert_eq!(f.state.settings.get_str("announcement_content").as_deref(), Some(""));
    post(&f.state, &format!("/announcement/{}/on/", sale.id), &cookie, &[]).await;
    assert_eq!(f.state.settings.get_str("announcement_content").as_deref(), Some("Sale ends **Sunday**"));

    // Expire now: still listed, no longer live.
    post(&f.state, &format!("/announcement/{}/expire/", sale.id), &cookie, &[]).await;
    let expired = repo::find(&f.state.db, &sale.id).await.unwrap().unwrap();
    assert_eq!(expired.state_at(&vuuut_core::dates::now_db()), repo::State::Expired);
    assert_eq!(f.state.settings.get_str("announcement_content").as_deref(), Some(""));

    // Duplicate starts off; delete removes.
    let dup = post(&f.state, &format!("/announcement/{}/duplicate/", sale.id), &cookie, &[]).await;
    assert!(dup.flash().starts_with("Duplicated"));
    let rows = repo::list(&f.state.db).await.unwrap();
    let copy = rows.iter().find(|a| a.title == "Sale (copy)").unwrap();
    assert_eq!(copy.status, "off");
    post(&f.state, &format!("/announcement/{}/delete/", later.id), &cookie, &[]).await;
    assert!(repo::find(&f.state.db, &later.id).await.unwrap().is_none());

    // Writes need the admin's own origin.
    let foreign = send(
        &f.state,
        "POST",
        &format!("/announcement/{}/on/", sale.id),
        Some(&cookie),
        Some("https://evil.test"),
        Some(&[]),
    )
    .await;
    assert_eq!(foreign.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn comments_has_a_settings_tab_for_who_can_comment_and_read() {
    let f = fixture().await;
    let cookie = f.session().await;
    let s = |k: &str| f.state.settings.get(k).unwrap_or(serde_json::Value::Null);

    let list = get(&f.state, "/comments/", &cookie).await;
    assert_eq!(list.status, StatusCode::OK);
    assert!(list.body.contains(r#"href="/vuuut/comments/settings/""#), "settings tab");
    assert!(list.body.contains("Commenting is off"));

    let page = get(&f.state, "/comments/settings/", &cookie).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains(r#"name="write" value="tiers""#) && page.body.contains(r#"name="see" value="members""#));

    // On, chosen tiers, members-only reading, held for review.
    let tier: String =
        sqlx::query_scalar("SELECT id FROM products WHERE type = 'paid' LIMIT 1").fetch_one(&f.state.db).await.unwrap();
    let r = post(
        &f.state,
        "/comments/settings/",
        &cookie,
        &[
            ("on", "1"),
            ("write", "tiers"),
            ("tier", &tier),
            ("tier", "not-a-tier"),
            ("see", "members"),
            ("moderation", "review"),
        ],
    )
    .await;
    assert_eq!(r.flash(), "Comment settings saved.");
    assert_eq!(s("comments_enabled"), serde_json::json!("paid"));
    assert_eq!(vuuut_api::comments::allowed_tiers(&f.state), vec![tier.clone()]);
    assert_eq!(s("comments_visibility"), serde_json::json!("members"));
    assert_eq!(s("comments_moderation"), serde_json::json!("review"));
    let list = get(&f.state, "/comments/", &cookie).await;
    assert!(list.body.contains("Members of 1 chosen tier can comment"), "{}", list.body.len());

    // Paid-only reading narrows "all members" writing.
    let r = post(&f.state, "/comments/settings/", &cookie, &[("on", "1"), ("write", "all"), ("see", "paid")]).await;
    assert!(r.flash().contains("narrowed to paid members"));
    assert_eq!(s("comments_enabled"), serde_json::json!("paid"));
    assert!(vuuut_api::comments::allowed_tiers(&f.state).is_empty());

    // Off, and the audience is remembered for next time.
    let r = post(&f.state, "/comments/settings/", &cookie, &[("write", "tiers"), ("tier", &tier), ("see", "everyone")])
        .await;
    assert_eq!(r.flash(), "Comments are off.");
    assert_eq!(s("comments_enabled"), serde_json::json!("off"));
    let page = get(&f.state, "/comments/settings/", &cookie).await;
    assert!(page.body.contains(r#"name="write" value="tiers" checked"#));
}

/// Each card's switch is the app's own setting, so what the card says and
/// what the site serves move together.
#[tokio::test]
async fn every_app_card_can_switch_its_app_on_and_off() {
    let f = fixture().await;
    let cookie = f.session().await;
    for (key, home, setting) in [
        ("booking", "/booking/", "booking_enabled"),
        ("communities", "/networks/", "community_enabled"),
        ("directories", "/directories/", "directory_enabled"),
        ("docs", "/docs/", "docs_enabled"),
        ("ecom", "/ecom/", "ecom_enabled"),
        ("events", "/events/", "events_enabled"),
        ("forums", "/forums/", "forums_enabled"),
        ("ims", "/ims/", "ims_enabled"),
        ("jobs", "/jobs/", "jobs_enabled"),
        ("lms", "/lms/", "lms_enabled"),
        ("podcast", "/podcast/", "podcast_enabled"),
        ("portfolio", "/portfolio/", "portfolio_enabled"),
        ("properties", "/properties/", "properties_enabled"),
    ] {
        let off = post(&f.state, &format!("{home}active/"), &cookie, &[("show", "all")]).await;
        assert_eq!(off.status, StatusCode::SEE_OTHER, "{key}");
        assert!(!f.state.settings.get_bool(setting), "{key} stayed on");
        let hub = get(&f.state, "/apps/", &cookie).await;
        assert!(hub.body.contains(&format!(r#"class="tool-card app-card" id="app-{key}""#)), "{key} is not drawn off");
        assert!(hub.body.contains(&format!(r#"action="/vuuut{home}active/""#)), "{key} has no switch");

        post(&f.state, &format!("{home}active/"), &cookie, &[("on", "1"), ("show", "all")]).await;
        assert!(f.state.settings.get_bool(setting), "{key} stayed off");
        let hub = get(&f.state, "/apps/?filter=on", &cookie).await;
        assert!(hub.body.contains(&format!(r#"class="tool-card app-card is-on" id="app-{key}""#)), "{key} is not on");
        let hub = get(&f.state, "/apps/?filter=off", &cookie).await;
        assert!(!hub.body.contains(&format!(r#"id="app-{key}""#)), "{key} is listed as off");
        post(&f.state, &format!("{home}active/"), &cookie, &[]).await;
    }
}

#[tokio::test]
async fn apps_have_their_own_hub_and_rail_item_and_keep_their_urls() {
    let f = fixture().await;
    let cookie = f.session().await;
    let apps = get(&f.state, "/apps/", &cookie).await;
    assert_eq!(apps.status, StatusCode::OK);
    let tools = get(&f.state, "/tools/", &cookie).await;
    for href in ["/vuuut/ecom/", "/vuuut/booking/", "/vuuut/lms/", "/vuuut/events/", "/vuuut/jobs/"] {
        let card = format!(r#"href="{href}""#);
        if apps.body.contains(&card) {
            assert!(!tools.body.contains(&format!(r#"class="tool-card" {card}"#)), "{href} is on both hubs");
        }
    }
    assert!(apps.body.contains(r#"class="tool-card app-card"#) && apps.body.contains("app-grid"));
    assert!(tools.body.contains(r#"class="tool-card" href="/vuuut/routes/""#), "tools keep the rest");
    assert!(!apps.body.contains(r#"href="/vuuut/routes/" data-tool"#));
    // The rail has Apps, and it lights on an app's own screen.
    assert!(apps.body.contains(r#"class="nav-item active" href="/vuuut/apps/""#));
    let shop = get(&f.state, "/booking/", &cookie).await;
    assert_eq!(shop.status, StatusCode::OK);
    assert!(shop.body.contains(r#"class="nav-item active" href="/vuuut/apps/""#), "booking lights Apps");
    assert!(shop.body.contains(r#"class="app-nav-all" href="/vuuut/apps/""#), "the app bar leads back to Apps");
    assert!(tools.body.contains(r#"class="nav-item active" href="/vuuut/tools/""#));
}

/// On a hosting plan without some apps, they are shown as such, cannot be
/// opened or turned on, and can still be turned off.
#[tokio::test]
async fn an_app_the_hosting_plan_lacks_stays_closed() {
    let mut f = fixture().await;
    f.state.limits = std::sync::Arc::new(vuuut_db::limits::Limits::load(&serde_json::json!({
        "billing": {"enabled": true, "url": "https://host.example/billing"},
        "limits": {"limitApps": {"allowlist": ["events"], "error": "Your Starter plan does not include this app."}},
    })));
    let cookie = f.session().await;
    let shut = get(&f.state, "/booking/", &cookie).await;
    assert_eq!(shut.status, StatusCode::FORBIDDEN);
    assert!(
        shut.body.contains("Your Starter plan does not include this app.")
            && shut.body.contains("https://host.example/billing")
    );
    assert_eq!(get(&f.state, "/events/", &cookie).await.status, StatusCode::OK);
    let hub = get(&f.state, "/apps/", &cookie).await;
    assert!(hub.body.contains("Not in your plan"));
    let setting = "booking_enabled";
    post(&f.state, "/booking/active/", &cookie, &[("on", "1")]).await;
    assert!(!f.state.settings.get_bool(setting));
    f.state.settings.set(&f.state.db, setting, &serde_json::json!(true)).await.unwrap();
    post(&f.state, "/booking/active/", &cookie, &[]).await;
    assert!(!f.state.settings.get_bool(setting), "what is on can be turned off");
}

#[tokio::test]
async fn the_admin_search_follows_the_apps_tools_and_settings_split() {
    let f = fixture().await;
    let cookie = f.session().await;
    let section = |body: &str, label: &str| -> String {
        let start = body
            .find(&format!(r#"<p class="omni-label">{label}</p>"#))
            .unwrap_or_else(|| panic!("no {label} section in {body}"));
        let rest = &body[start..];
        rest[..rest[1..].find(r#"<div class="omni-group">"#).map_or(rest.len(), |i| i + 1)].to_string()
    };

    // An app is listed under Apps, not Tools.
    let found = get(&f.state, "/omnisearch/?q=courses", &cookie).await;
    assert!(section(&found.body, "Apps").contains(r#"href="/vuuut/lms/""#));
    assert!(
        !found.body.contains(r#"<p class="omni-label">Tools</p>"#)
            || !section(&found.body, "Tools").contains("/vuuut/lms/")
    );

    // The hubs answer to their own names.
    let found = get(&f.state, "/omnisearch/?q=apps", &cookie).await;
    assert!(section(&found.body, "Apps").contains(r#"href="/vuuut/apps/""#));
    let found = get(&f.state, "/omnisearch/?q=tools", &cookie).await;
    assert!(section(&found.body, "Tools").contains(r#"href="/vuuut/tools/""#));

    // The names of the tools merged away still find the tool that took them in.
    for (q, href) in
        [("migrations", "/vuuut/backups/"), ("redirects", "/vuuut/routes/"), ("automations", "/vuuut/crm/")]
    {
        let found = get(&f.state, &format!("/omnisearch/?q={q}"), &cookie).await;
        assert!(section(&found.body, "Tools").contains(&format!(r#"href="{href}""#)), "{q}");
    }
    // Growth went into Social, which is a settings group since 2026-12-10.
    let found = get(&f.state, "/omnisearch/?q=growth", &cookie).await;
    assert!(section(&found.body, "Settings").contains(r#"href="/vuuut/sharing/""#), "growth");
    // The Owner is offered the permission screens directly.
    let found = get(&f.state, "/omnisearch/?q=permissions", &cookie).await;
    assert!(found.body.contains(r#"href="/vuuut/permissions/""#));

    // Core settings live at /vuuut/<slug>/, never under /vuuut/settings/.
    let found = get(&f.state, "/omnisearch/?q=smtp", &cookie).await;
    assert!(found.body.contains(r#"href="/vuuut/emails/""#), "{}", found.body);
    assert!(!found.body.contains(r#"href="/vuuut/settings/emails/""#));
}

#[tokio::test]
async fn the_payments_page_is_found_by_what_is_on_it() {
    let f = fixture().await;
    let cookie = f.session().await;
    let found = get(&f.state, "/omnisearch/?q=cash+on+delivery", &cookie).await;
    assert!(found.body.contains(r#"href="/vuuut/payments/""#), "{}", found.body);
}

#[tokio::test]
async fn history_settings_keep_only_offered_values_and_prune_old_entries() {
    let f = fixture().await;
    let cookie = f.session().await;
    let old = vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(60)));
    let now = vuuut_core::dates::now_db();
    for (id, at) in [("old-entry", &old), ("new-entry", &now)] {
        sqlx::query("INSERT INTO actions (id, resource_id, resource_type, actor_id, actor_type, event, context, created_at) VALUES (?, 'r', 'post', 'nobody', 'user', 'edited', '{}', ?)")
            .bind(id).bind(at).execute(&f.state.db).await.unwrap();
    }

    let page = get(&f.state, "/history/settings/", &cookie).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains("Keep history for"), "{}", page.body);

    // A period the page never offered is not a way to empty the log.
    let forged =
        post(&f.state, "/history/settings/", &cookie, &[("history_retention_days", "1"), ("history_page_size", "25")])
            .await;
    assert_eq!(forged.status, StatusCode::SEE_OTHER);
    assert_eq!(f.state.settings.get_str("history_retention_days").as_deref(), Some("0"));
    assert_eq!(f.state.settings.get_str("history_page_size").as_deref(), Some("25"));
    assert!(!f.state.settings.get_bool("history_show_system"), "an absent checkbox is off");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM actions WHERE id IN ('old-entry', 'new-entry')")
        .fetch_one(&f.state.db)
        .await
        .unwrap();
    assert_eq!(n, 2);

    let saved = post(
        &f.state,
        "/history/settings/",
        &cookie,
        &[("history_retention_days", "30"), ("history_show_system", "1")],
    )
    .await;
    assert!(saved.location.starts_with("/vuuut/history/settings/?"), "{}", saved.location);
    let left: Vec<String> = sqlx::query_scalar("SELECT id FROM actions WHERE id IN ('old-entry', 'new-entry')")
        .fetch_all(&f.state.db)
        .await
        .unwrap();
    assert_eq!(left, ["new-entry"]);

    // The export carries the same rows the screen shows.
    let csv = get(&f.state, "/history/export.csv", &cookie).await;
    assert_eq!(csv.status, StatusCode::OK);
    assert!(csv.body.starts_with("when_utc,when_local,actor,event,resource_type,resource_id"));
    assert!(csv.body.contains("\"System\",\"edited\",\"post\""), "{}", csv.body);
}

#[tokio::test]
async fn every_app_settings_page_can_pin_its_main_list_to_the_sidebar() {
    // (app home, rail item's address, its label)
    const PINS: &[(&str, &str, &str)] = &[
        ("/booking/", "/vuuut/booking/bookings/", "Bookings"),
        ("/directories/", "/vuuut/directories/listings/", "Listings"),
        ("/docs/", "/vuuut/docs/", "Docs &amp; Updates"),
        ("/ecom/", "/vuuut/ecom/products/", "Products"),
        ("/events/", "/vuuut/events/all/", "Events"),
        ("/forums/", "/vuuut/forums/", "Forums"),
        ("/ims/", "/vuuut/ims/", "Institute"),
        ("/jobs/", "/vuuut/jobs/listings/", "Listings"),
        ("/lms/", "/vuuut/lms/courses/", "Courses"),
        ("/podcast/", "/vuuut/podcast/episodes/", "Episodes"),
        ("/portfolio/", "/vuuut/portfolio/projects/", "Projects"),
        ("/properties/", "/vuuut/properties/listings/", "Listings"),
        ("/networks/", "/vuuut/networks/", "Social Networking"),
    ];
    let f = fixture().await;
    let cookie = f.session().await;
    let item = |href: &str, active: bool| {
        format!(r#"class="nav-item{}" href="{href}" title="#, if active { " active" } else { "" })
    };
    for (home, href, label) in PINS {
        let settings = format!("{home}settings/");
        let page = get(&f.state, &settings, &cookie).await;
        assert_eq!(page.status, StatusCode::OK, "{settings}");
        assert!(page.body.contains(&format!(r#"action="/vuuut{home}sidebar/""#)), "{settings} has no sidebar switch");
        assert!(
            page.body.contains(&format!(r#"aria-label="Show {label} in the sidebar"><span"#)),
            "{home} starts pinned"
        );
        assert!(
            !page.body.contains(&item(href, false)) && !page.body.contains(&item(href, true)),
            "{home} is in the rail while off"
        );

        let r = post(&f.state, &format!("{home}sidebar/"), &cookie, &[("on", "1")]).await;
        assert_eq!(r.status, StatusCode::SEE_OTHER, "{home}");
        assert_eq!(r.location, format!("/vuuut{settings}"));
        let page = get(&f.state, &settings, &cookie).await;
        assert!(page.body.contains(&item(href, true)), "{home} does not light its pinned item");
        assert!(page.body.contains(&format!(r#"<span class="nav-label">{label}</span>"#)));
        assert!(
            page.body.contains(&format!(r#"aria-label="Show {label} in the sidebar" checked>"#)),
            "{home} switch not on"
        );
        assert!(!page.body.contains(r#"class="nav-item active" href="/vuuut/apps/""#), "{home} lights Apps as well");
        let hub = get(&f.state, "/apps/", &cookie).await;
        assert!(
            hub.body.contains(&item(href, false))
                && hub.body.contains(r#"class="nav-item active" href="/vuuut/apps/""#),
            "{home} on the Apps hub"
        );

        let r = post(&f.state, &format!("{home}sidebar/"), &cookie, &[]).await;
        assert_eq!(r.status, StatusCode::SEE_OTHER);
        let page = get(&f.state, home, &cookie).await;
        assert!(!page.body.contains(&item(href, true)), "{home} stays pinned after switching off");
        assert!(page.body.contains(r#"class="nav-item active" href="/vuuut/apps/""#), "{home} lights Apps again");
    }
    // Only on the settings page.
    let home = get(&f.state, "/ecom/", &cookie).await;
    assert!(!home.body.contains(r#"action="/vuuut/ecom/sidebar/""#), "the switch is on the homepage too");
}

/// A bundled theme's folder.
fn vuuut_test_theme_dir(theme: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes").join(theme)
}

/// Whether this checkout has the theme: a clone of this repository (and CI)
/// has only the free ones, the paid themes live in a private one.
fn theme_is_here(theme: &str) -> bool {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes").join(theme);
    dir.join("package.json").is_file()
}
