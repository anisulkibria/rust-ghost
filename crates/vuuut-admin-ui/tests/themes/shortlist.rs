//! The bundled Shortlist theme renders the job board through its own
//! `jobs/*.hbs`, with the sample board loaded, and the `{{#get "jobs"}}`,
//! `"job_categories"` and `"companies"` resources feed its homepage: the
//! board and a category with Vuuut's search and alert forms, a job with the
//! application form and JobPosting data, the companies and a company — and a
//! pending company is never named, an applied filter narrows the list.
use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use std::collections::HashMap;
use std::sync::Arc;
use tower::ServiceExt;

const HOST: &str = "example.test";
const ORIGIN: &str = "https://example.test";

async fn state() -> (vuuut_db::TestDb, vuuut_api::AppState) {
    let test_db = vuuut_db::pool::connect_test().await.unwrap();
    let db = test_db.pool();
    vuuut_db::seed::seed_if_empty(&db).await.unwrap();
    vuuut_db::repos::users::setup_owner(&db, "Owner", "owner@example.test", "unused").await.unwrap();
    let settings = Arc::new(vuuut_db::SettingsCache::from_values(vec![
        ("site_url".into(), serde_json::json!(ORIGIN)),
        ("title".into(), serde_json::json!("Fairwork")),
        ("timezone".into(), serde_json::json!("Europe/London")),
    ]));
    let config = serde_json::from_value(serde_json::json!({
        "url": ORIGIN, "server": {}, "database": {"connection": {"filename": ":memory:"}}, "paths": {}
    }))
    .unwrap();
    let routes =
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::routes_yaml::DEFAULT_ROUTES_YAML).unwrap();
    let router = Arc::new(vuuut_routing::RouterTree::build(&routes).unwrap());
    let theme_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes/shortlist");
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
    (test_db, state)
}

#[allow(dead_code)]
struct Reply {
    status: StatusCode,
    location: String,
    body: String,
}

async fn site(state: &vuuut_api::AppState, method: &str, uri: &str, form: Option<&[(&str, &str)]>) -> Reply {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("host", HOST)
        .header("accept", "text/html")
        .header("origin", ORIGIN);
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
    let location = response.headers().get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Reply { status, location, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn page(state: &vuuut_api::AppState, uri: &str) -> String {
    let r = site(state, "GET", uri, None).await;
    assert_eq!(r.status, StatusCode::OK, "{uri}");
    crate::on_one_line(&r.body)
}

#[tokio::test]
async fn the_job_board_renders_through_shortlist() {
    if !crate::is_here("shortlist") {
        return;
    }
    let (_db, state) = state().await;
    let made = vuuut_admin_ui::jobs::seed_sample_jobs(&state.db, &state.settings).await.unwrap();
    assert!(made.jobs >= 10, "the sample board loads ({} jobs)", made.jobs);

    // Home: every section is fed by the new {{#get}} resources.
    let home = page(&state, "/").await;
    assert!(home.contains("open roles at"), "the live count from {{#get \"jobs\"}} pagination");
    assert!(home.contains(r#"class="stack-card tint-"#), "featured jobs in the hero");
    assert!(home.contains(r#"class="cat tint-"#), "categories from {{#get \"job_categories\"}}");
    assert!(home.contains(r#"<a class="co" href="/jobs/company/"#), "companies from {{#get \"companies\"}}");
    assert!(home.contains(r#"data-save="/jobs/"#), "job cards can be saved to the shortlist");
    assert!(home.contains("Work from anywhere"), "the remote band (filter=\"workplace:remote\")");
    assert!(home.contains("Senior Rust Engineer"));

    // The board and a category, through jobs/index.hbs, with Vuuut's forms.
    let board = page(&state, "/jobs/").await;
    assert!(board.contains(r#"class="board vj sl-vj""#), "the theme's board template");
    assert!(board.contains("vj-search") && board.contains("vj-alert-box"), "Vuuut's search and alert forms");
    let remote = page(&state, "/jobs/?workplace=remote").await;
    let all = board.matches(r#"class="jc tint-"#).count();
    let only_remote = remote.matches(r#"class="jc tint-"#).count();
    assert!(only_remote > 0 && only_remote < all, "a filter narrows the list ({only_remote} of {all})");
    assert!(page(&state, "/jobs/category/engineering/").await.contains("dot dot-lg"), "a category's own heading");

    // A job: Vuuut's application form and JobPosting data inside the theme.
    let job = page(&state, "/jobs/senior-rust-engineer/").await;
    assert!(job.contains(r#"class="vj sl-vj one tint-"#), "the theme's job template");
    assert!(job.contains("data-apply") && job.contains(r#"enctype="multipart/form-data""#), "the application form");
    assert!(job.contains(r#""@type":"JobPosting""#), "Google for Jobs data");
    assert!(job.contains("facts-salary") && job.contains("data-panel"), "the salary-first facts card");

    // Companies.
    let cos = page(&state, "/jobs/companies/").await;
    assert!(cos.contains("Companies hiring") && cos.contains(r#"<a class="co""#));
    let one = page(&state, "/jobs/company/harbor-analytics/").await;
    assert!(one.contains("company-head") && one.contains("Harbor Analytics"));

    // Posting a job and job alerts, through jobs/post.hbs, jobs/alerts.hbs
    // and jobs/alert.hbs around Vuuut's own forms.
    let post = page(&state, "/jobs/post/").await;
    assert!(post.contains("post-steps") && post.contains("data-preview"), "the theme's post template");
    assert!(
        post.contains(r#"<form class="vj-post" method="post" action="/jobs/post/">"#)
            && post.contains(r#"name="company_name""#),
        "Vuuut's post form, whole"
    );
    let alerts = page(&state, "/jobs/alerts/").await;
    assert!(
        alerts.contains("alerts-card")
            && alerts.contains(r#"action="/jobs/alerts/""#)
            && alerts.contains(r#"name="frequency""#),
        "the alert form inside the theme"
    );
    assert!(
        alerts.matches("<form").count() >= 1 && !alerts.contains("vj-narrow"),
        "only the form, not Vuuut's page around it"
    );
    let expired = page(&state, "/jobs/alerts/confirm/no-such-token/").await;
    assert!(expired.contains("kind-expired") && expired.contains("That link has expired"), "an unknown alert link");

    // A pending company is never named, on the board or by {{#get}}.
    sqlx::query("UPDATE job_companies SET status = 'pending' WHERE slug = 'harbor-analytics'")
        .execute(&state.db)
        .await
        .unwrap();
    let board = page(&state, "/jobs/").await;
    assert!(!board.contains(">Harbor Analytics<"), "a pending company isn't named on the board");
    let home = page(&state, "/").await;
    assert!(!home.contains(r#"href="/jobs/company/harbor-analytics/""#), "nor linked from the homepage");
}
