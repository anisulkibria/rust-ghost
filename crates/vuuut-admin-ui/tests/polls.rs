//! Tools → Polls end to end: a poll made from a kind, saved and published
//! through the editor form, shown on a page through its placeholder, voted
//! on, counted, exported, closed out of sight, reset, copied and deleted.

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

    /// A published post or page with a body, a visibility and tags.
    async fn post(&self, slug: &str, title: &str, body: &str, kind: &str, visibility: &str, tags: &[&str]) {
        let id = vuuut_core::ids::new_id();
        sqlx::query(
            "INSERT INTO posts (id, uuid, title, slug, html, plaintext, type, status, visibility, created_at, updated_at, published_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, 'published', ?, '2026-11-01 00:00:00', '2026-11-01 00:00:00', '2026-11-01 00:00:00')",
        )
        .bind(&id)
        .bind(vuuut_core::ids::uuid_v4())
        .bind(title)
        .bind(slug)
        .bind(format!("<p>{body}</p>"))
        .bind(body)
        .bind(kind)
        .bind(visibility)
        .execute(&self.state.db)
        .await
        .unwrap();
        for (i, tag) in tags.iter().enumerate() {
            let tag_id: Option<String> = sqlx::query_scalar("SELECT id FROM tags WHERE slug = ?")
                .bind(tag)
                .fetch_optional(&self.state.db)
                .await
                .unwrap();
            let tag_id = match tag_id {
                Some(t) => t,
                None => {
                    let t = vuuut_core::ids::new_id();
                    sqlx::query("INSERT INTO tags (id, name, slug, visibility, created_at, updated_at) VALUES (?, ?, ?, 'public', '2026-11-01 00:00:00', '2026-11-01 00:00:00')")
                        .bind(&t)
                        .bind(tag)
                        .bind(tag)
                        .execute(&self.state.db)
                        .await
                        .unwrap();
                    t
                }
            };
            sqlx::query("INSERT INTO posts_tags (id, post_id, tag_id, sort_order) VALUES (?, ?, ?, ?)")
                .bind(vuuut_core::ids::new_id())
                .bind(&id)
                .bind(&tag_id)
                .bind(i as i64)
                .execute(&self.state.db)
                .await
                .unwrap();
        }
    }
}

async fn fixture() -> Fixture {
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
        "database": {"connection": {"filename": ":memory:"}}, "paths": {}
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

struct Site {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: String,
}

async fn site(state: &vuuut_api::AppState, method: &str, uri: &str, form: Option<&[(&str, &str)]>) -> Site {
    let mut req = Request::builder().method(method).uri(uri).header("host", HOST).header("accept", "text/html");
    let body = match form {
        Some(pairs) => {
            req = req.header("content-type", "application/x-www-form-urlencoded").header("origin", ORIGIN);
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
    let bytes = to_bytes(response.into_body(), 20_000_000).await.unwrap();
    Site { status, headers, body: String::from_utf8_lossy(&bytes).into_owned() }
}

fn id_from(location: &str) -> String {
    location.split('/').filter(|s| !s.is_empty()).nth(2).unwrap().split('?').next().unwrap().to_string()
}

#[tokio::test]
async fn a_poll_is_made_placed_voted_on_counted_and_closed() {
    let f = fixture().await;
    let owner = f.session().await;

    // only administrators
    let author = f.author_session().await;
    assert_ne!(get(&f.state, "/polls/", &author).await.status, StatusCode::OK, "an author must not reach Polls");

    let empty = get(&f.state, "/polls/", &owner).await;
    assert_eq!(empty.status, StatusCode::OK);
    assert!(empty.body.contains("Ask your readers anything"));
    let new = get(&f.state, "/polls/new/", &owner).await;
    for kind in ["Single choice", "Ranking", "Net Promoter Score"] {
        assert!(new.body.contains(kind), "the kinds are offered: {kind}");
    }

    // a write from elsewhere is refused
    let foreign =
        send(&f.state, "POST", "/polls/new/", Some(&owner), Some("https://evil.test"), Some(&[("kind", "single")]))
            .await;
    assert_ne!(foreign.status, StatusCode::SEE_OTHER);

    let made = post(&f.state, "/polls/new/", &owner, &[("kind", "single")]).await;
    assert_eq!(made.status, StatusCode::SEE_OTHER, "{}", made.body);
    let id = id_from(&made.location);
    let edit = get(&f.state, &format!("/polls/{id}/"), &owner).await;
    assert_eq!(edit.status, StatusCode::OK);
    assert!(edit.body.contains("id=\"pl-form\"") && edit.body.contains("polls-editor.js"));

    // save through the editor's form, and publish
    let form: Vec<(&str, &str)> = vec![
        ("kind", "single"),
        ("name", "Lunch"),
        ("slug", "lunch"),
        ("question", "Lunch <b>today</b>?"),
        ("description", ""),
        ("opt_id", "pz"),
        ("opt_label", "Pizza"),
        ("opt_image", ""),
        ("opt_emoji", ""),
        ("opt_id", "su"),
        ("opt_label", "Sushi"),
        ("opt_image", ""),
        ("opt_emoji", ""),
        ("status", "draft"),
        ("starts_at", ""),
        ("ends_at", ""),
        ("before", "hide"),
        ("after", "results"),
        ("max_votes", "0"),
        ("who", "anyone"),
        ("repeat", "once"),
        ("r_show", "after_vote"),
        ("r_percent", "1"),
        ("r_counts", "1"),
        ("r_total", "1"),
        ("r_sort", "order"),
        ("s_theme", "auto"),
        ("s_layout", "card"),
        ("s_width", "content"),
        ("s_align", "left"),
        ("s_radius", "14"),
        ("s_bars", "solid"),
        ("s_accent_site", "1"),
        ("action", "publish"),
    ];
    let saved = post(&f.state, &format!("/polls/{id}/"), &owner, &form).await;
    assert_eq!(saved.status, StatusCode::SEE_OTHER);
    assert!(saved.flash().starts_with("Published"), "{}", saved.flash());
    let row = vuuut_db::repos::polls::find(&f.state.db, &id).await.unwrap().unwrap();
    assert_eq!(row.status, "active");
    assert_eq!(row.slug, "lunch");
    let pizza = row.data.options[0].id.clone();

    // one answer is not a poll
    let mut one = form.clone();
    one.retain(|(k, v)| {
        !(matches!(*k, "opt_id" | "opt_label" | "opt_image" | "opt_emoji") && (*v == "su" || *v == "Sushi"))
    });
    let refused = post(&f.state, &format!("/polls/{id}/"), &owner, &one).await;
    assert!(refused.flash().contains("two answers"), "{}", refused.flash());

    // the preview is the site's markup
    let preview =
        post(&f.state, &format!("/polls/{id}/preview/"), &owner, &[&form[..], &[("_view", "results")]].concat()).await;
    assert_eq!(preview.status, StatusCode::OK);
    assert!(preview.body.contains("kg-card vpl vpl-") && preview.body.contains("Sample results"));

    // a page holding the placeholder shows the poll; the question is escaped
    f.post(
        "lunch-page",
        "Lunch",
        &format!(r#"</p><div class="kg-card kg-poll-card" data-poll="{id}"></div><p>"#),
        "page",
        "public",
        &[],
    )
    .await;
    let page = site(&f.state, "GET", "/lunch-page/", None).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains("kg-card vpl vpl-"), "the poll is drawn");
    assert!(page.body.contains("Lunch &lt;b&gt;today&lt;/b&gt;?"), "the question is escaped");
    assert!(page.body.contains("/polls/assets/"), "its stylesheet and script come along");

    // a visitor votes; the count, the results and the export follow
    let voted = site(&f.state, "POST", &format!("/polls/api/{id}/vote/"), Some(&[("choice", &pizza)])).await;
    assert_eq!(voted.status, StatusCode::OK, "{}", voted.body);
    assert!(voted.headers.get("set-cookie").is_some(), "the voter is remembered");
    let row = vuuut_db::repos::polls::find(&f.state.db, &id).await.unwrap().unwrap();
    assert_eq!(row.votes, 1);
    let results = get(&f.state, &format!("/polls/{id}/results/"), &owner).await;
    assert_eq!(results.status, StatusCode::OK);
    assert!(results.body.contains("Pizza") && results.body.contains("100%"), "the results show the share");
    let csv = get(&f.state, &format!("/polls/{id}/export.csv"), &owner).await;
    assert_eq!(csv.status, StatusCode::OK);
    assert!(csv.body.contains("Pizza"), "{}", csv.body);

    // the list and the editor's chooser know it
    let list = get(&f.state, "/polls/", &owner).await;
    assert!(list.body.contains("{{poll &quot;lunch&quot;}}") || list.body.contains("{{poll \"lunch\"}}"));
    let choices = vuuut_admin_ui::polls::editor_choices(&f.state).await;
    assert_eq!(choices[0]["slug"], "lunch");
    assert_eq!(choices[0]["phase"], "open");

    // closed with "remove from the page": gone from the site, votes refused
    let mut hide = form.clone();
    hide.retain(|(k, _)| *k != "after" && *k != "action");
    hide.push(("after", "hide"));
    hide.push(("action", "close"));
    let closed = post(&f.state, &format!("/polls/{id}/"), &owner, &hide).await;
    assert!(closed.flash().starts_with("Closed"), "{}", closed.flash());
    let page = site(&f.state, "GET", "/lunch-page/", None).await;
    assert!(!page.body.contains("kg-card vpl vpl-"), "a closed poll set to hide is not drawn");
    let late = site(&f.state, "POST", &format!("/polls/api/{id}/vote/"), Some(&[("choice", &pizza)])).await;
    assert_ne!(late.status, StatusCode::OK);

    // reset, duplicate, delete
    let reset = post(&f.state, &format!("/polls/{id}/reset/"), &owner, &[]).await;
    assert!(reset.flash().starts_with("Results reset"));
    assert_eq!(vuuut_db::repos::polls::find(&f.state.db, &id).await.unwrap().unwrap().votes, 0);
    let dup = post(&f.state, &format!("/polls/{id}/duplicate/"), &owner, &[]).await;
    let copy = id_from(&dup.location);
    assert_ne!(copy, id);
    assert_eq!(vuuut_db::repos::polls::find(&f.state.db, &copy).await.unwrap().unwrap().status, "draft");
    post(&f.state, &format!("/polls/{id}/delete/"), &owner, &[]).await;
    assert!(vuuut_db::repos::polls::find(&f.state.db, &id).await.unwrap().is_none());
}
