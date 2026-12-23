//! Tools → Custom fields, end to end: who may define fields, what a group
//! may say, and what the post editor's save makes of the values.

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
    fixture_with_theme("wayletter").await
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
    let content = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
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

async fn post_form(f: &Fixture, cookie: &str, uri: &str, fields: &[(&str, &str)]) -> Reply {
    send(&f.state, "POST", uri, Some(cookie), Some(ORIGIN), Some(fields)).await
}

const RECIPE: &[(&str, &str)] = &[
    ("name", "Recipe"),
    ("location", "post"),
    ("f.0.label", "Cook time"),
    ("f.0.type", "number"),
    ("f.0.unit", "min"),
    ("f.0.required", "1"),
    ("f.1.label", "Difficulty"),
    ("f.1.type", "select"),
    ("f.1.options", "Easy\nMedium\nHard"),
    ("f.2.label", "Ingredients"),
    ("f.2.type", "list"),
    ("f.3.label", "Vegetarian"),
    ("f.3.type", "toggle"),
];

async fn make_post(f: &Fixture) -> String {
    let new = vuuut_db::repos::posts::NewPost {
        title: "Soup".into(),
        post_type: "post".into(),
        status: "draft".into(),
        visibility: "public".into(),
        author_ids: vec![f.owner.clone()],
        ..Default::default()
    };
    vuuut_db::repos::posts::insert(&f.state.db, &new, &f.owner).await.unwrap().id
}

async fn save(f: &Fixture, cookie: &str, id: &str, fields: &[(&str, &str)]) -> Reply {
    let mut request = Request::builder()
        .method("POST")
        .uri(format!("/posts/{id}/"))
        .header("host", HOST)
        .header("accept", "application/json")
        .header("origin", ORIGIN)
        .header("cookie", cookie)
        .header("content-type", "application/x-www-form-urlencoded");
    let mut s = form_urlencoded::Serializer::new(String::new());
    for (k, v) in fields {
        s.append_pair(k, v);
    }
    request = request.header("x-test", "1");
    let app = vuuut_admin_ui::admin_ui_router(f.state.clone()).with_state(f.state.clone());
    let response = app.oneshot(request.body(Body::from(s.finish())).unwrap()).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 5_000_000).await.unwrap();
    Reply { status, location: String::new(), body: String::from_utf8_lossy(&bytes).into_owned() }
}

#[tokio::test]
async fn only_administrators_define_fields_and_writes_are_origin_checked() {
    let f = fixture().await;
    let author = f.author_session().await;
    assert_eq!(send(&f.state, "GET", "/fields/", Some(&author), None, None).await.status, StatusCode::FORBIDDEN);
    let cookie = f.session().await;
    let foreign = send(&f.state, "POST", "/fields/new/", Some(&cookie), Some("https://other.test"), Some(RECIPE)).await;
    assert_eq!(foreign.status, StatusCode::FORBIDDEN);
    let empty = send(&f.state, "GET", "/fields/", Some(&cookie), None, None).await;
    assert_eq!(empty.status, StatusCode::OK);
    assert!(empty.body.contains("Give your posts a few more fields"));
    let missing = send(&f.state, "GET", "/fields/000000000000000000000000/", Some(&cookie), None, None).await;
    assert_eq!(missing.status, StatusCode::SEE_OTHER);
    let junk = send(&f.state, "GET", "/fields/..%2F/", Some(&cookie), None, None).await;
    assert_eq!(junk.status, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn groups_are_made_listed_and_keys_stay_unique() {
    let f = fixture().await;
    let cookie = f.session().await;
    let made = post_form(&f, &cookie, "/fields/new/", RECIPE).await;
    assert_eq!(made.status, StatusCode::SEE_OTHER, "{}", made.body);
    let groups = vuuut_db::repos::custom_fields::groups(&f.state.db).await;
    assert_eq!(groups.len(), 1);
    let keys: Vec<&str> = groups[0].def.fields.iter().map(|f| f.key.as_str()).collect();
    assert_eq!(keys, vec!["cook_time", "difficulty", "ingredients", "vegetarian"]);
    assert!(groups[0].def.fields[0].required);

    let list = send(&f.state, "GET", "/fields/", Some(&cookie), None, None).await;
    assert!(list.body.contains("fields.cook_time"));
    assert!(list.body.contains("Recipe"));

    // A second group may not reuse a key: a theme would read two meanings.
    let clash = post_form(&f, &cookie, "/fields/new/", &[("name", "Other"), ("f.0.label", "Cook time")]).await;
    assert_eq!(clash.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(clash.body.contains("Another group already has a field called"));
    assert!(clash.body.contains(r#"value="Other""#), "the form keeps what was typed");

    // Editing keeps the id and may hide the group.
    let id = groups[0].id.clone();
    let mut edit: Vec<(&str, &str)> = RECIPE.to_vec();
    edit[0] = ("name", "Recipe card");
    let saved = post_form(&f, &cookie, &format!("/fields/{id}/"), &edit).await;
    assert_eq!(saved.status, StatusCode::SEE_OTHER);
    let g = vuuut_db::repos::custom_fields::find(&f.state.db, &id).await.unwrap();
    assert_eq!(g.def.name, "Recipe card");
    assert!(!g.active, "no `active` in the form switches it off");
}

#[tokio::test]
async fn the_editor_shows_the_panel_and_its_save_checks_and_types_the_values() {
    let f = fixture().await;
    let cookie = f.session().await;
    post_form(&f, &cookie, "/fields/new/", &[RECIPE, &[("active", "1")]].concat()).await;
    let group = vuuut_db::repos::custom_fields::groups(&f.state.db).await.remove(0);
    let id = make_post(&f).await;

    let editor = send(&f.state, "GET", &format!("/posts/{id}/"), Some(&cookie), None, None).await;
    assert_eq!(editor.status, StatusCode::OK);
    assert!(editor.body.contains(r#"name="cf__cook_time""#));
    assert!(editor.body.contains(r#"name="_cfg""#));
    assert!(editor.body.contains("custom-fields.js"));

    let base = [("title", "Soup"), ("status", "draft"), ("_cfg", group.id.as_str())];
    let bad = save(&f, &cookie, &id, &[&base[..], &[("cf__cook_time", "soon")]].concat()).await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", bad.body);
    assert!(bad.body.contains("Cook time must be a number"));

    let ok = save(
        &f,
        &cookie,
        &id,
        &[
            &base[..],
            &[
                ("cf__cook_time", "45"),
                ("cf__difficulty", "Easy"),
                ("cf__ingredients", "2 leeks\n1 potato\n"),
                ("cf__vegetarian", "1"),
                ("cf__evil", "x"),
            ],
        ]
        .concat(),
    )
    .await;
    assert_eq!(ok.status, StatusCode::OK, "{}", ok.body);
    let post = vuuut_db::repos::posts::find_by_id(&f.state.db, &id).await.unwrap().unwrap();
    assert_eq!(
        post.custom_fields,
        serde_json::json!({"cook_time": 45, "difficulty": "Easy", "ingredients": ["2 leeks", "1 potato"], "vegetarian": true})
    );
    let json = vuuut_core::models::post_to_json(&post, &[], &[], "");
    assert_eq!(json["fields"]["cook_time"], 45);

    // A save without the panels leaves the values alone.
    let plain = save(&f, &cookie, &id, &[("title", "Soup again"), ("status", "draft")]).await;
    assert_eq!(plain.status, StatusCode::OK);
    let post = vuuut_db::repos::posts::find_by_id(&f.state.db, &id).await.unwrap().unwrap();
    assert_eq!(post.custom_fields["difficulty"], "Easy");

    // Publishing asks for required fields.
    let publish = save(
        &f,
        &cookie,
        &id,
        &[("title", "Soup"), ("status", "published"), ("_cfg", group.id.as_str()), ("cf__cook_time", "")],
    )
    .await;
    assert_eq!(publish.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(publish.body.contains("Fill in Cook time before publishing"));

    // Deleting the group keeps the values on the post.
    let gone = post_form(&f, &cookie, &format!("/fields/{}/delete/", group.id), &[]).await;
    assert_eq!(gone.status, StatusCode::SEE_OTHER);
    let post = vuuut_db::repos::posts::find_by_id(&f.state.db, &id).await.unwrap().unwrap();
    assert_eq!(post.custom_fields["cook_time"], 45);
}

async fn public(f: &Fixture, path: &str) -> (StatusCode, String) {
    let res = vuuut_front::site_router(f.state.clone())
        .oneshot(Request::get(path).header("host", HOST).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let body = to_bytes(res.into_body(), 5_000_000).await.unwrap();
    (status, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test]
async fn sorrel_offers_its_field_groups_and_its_demo_renders_from_the_fields() {
    if !theme_is_here("sorrel") {
        return;
    }
    let f = fixture_with_theme("sorrel").await;
    let cookie = f.session().await;

    // The theme's demo/custom-fields.json is offered on the Custom fields screen.
    let list = send(&f.state, "GET", "/fields/", Some(&cookie), None, None).await;
    assert!(list.body.contains("Field groups in your themes"), "{}", list.body.len());
    assert!(list.body.contains("Add 2 groups"));
    assert!(list.body.contains("Recipe") && list.body.contains("Page header"));

    // Installing the demo adds the groups and the recipes with their values.
    let installed = send(
        &f.state,
        "POST",
        "/demos/theme/",
        Some(&cookie),
        Some(ORIGIN),
        Some(&[("theme", "sorrel"), ("images", "1")]),
    )
    .await;
    let flash: String =
        form_urlencoded::parse(installed.location.split_once('?').map(|(_, q)| q).unwrap_or("").as_bytes())
            .map(|(_, v)| v.into_owned())
            .collect();
    assert!(flash.contains("16") || flash.contains("17 posts"), "{flash}");
    let groups = vuuut_db::repos::custom_fields::groups(&f.state.db).await;
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].def.tag, "recipes");
    assert_eq!(groups[0].source, "sorrel");
    assert_eq!(groups[0].def.themes, vec!["sorrel"], "a theme's groups are for that theme");
    let soup = vuuut_db::repos::posts::find_by_slug(
        &f.state.db,
        "roasted-squash-soup-with-feta-and-toasted-seeds",
        "post",
        true,
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(soup.custom_fields["cook_time"], 45);
    assert_eq!(soup.custom_fields["vegetarian"], true);
    assert_eq!(soup.custom_fields["accent"], "#e0812b");
    assert!(soup.custom_fields["ingredients"].as_array().unwrap().len() > 5);

    // Once the groups are here, the theme's row says so.
    let list = send(&f.state, "GET", "/fields/", Some(&cookie), None, None).await;
    assert!(!list.body.contains("Add 2 groups"));
    assert!(list.body.contains(r#"<span class="chip success">Added</span>"#));

    let (status, home) = public(&f, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(home.contains("sr-cover"), "the featured recipe is the cover");
    assert!(home.contains(r#"data-course="Dinner""#));
    assert!(home.contains(r#"data-cook="45""#));
    assert!(home.contains("--tint: #e0812b"));

    let (status, page) = public(&f, "/roasted-squash-soup-with-feta-and-toasted-seeds/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("1.2 kg butternut squash, peeled and cubed"));
    assert!(page.contains(r#"<span class="sr-step-n" aria-hidden="true">5</span>"#), "method steps are numbered");
    assert!(page.contains("It thickens overnight"));
    assert!(page.contains(r#"id="sr-recipe-data""#));
    assert!(page.contains("data-sr-scaler data-base=\"4\""));

    let (status, about) = public(&f, "/about-the-kitchen/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(about.contains("A small kitchen, a long table"), "the page header comes from its fields");
}

#[tokio::test]
async fn a_group_for_other_themes_stays_out_of_the_editor() {
    let f = fixture().await; // Wayletter is active.
    let cookie = f.session().await;
    let only_sorrel = [RECIPE, &[("active", "1"), ("themes_mode", "some"), ("themes", "sorrel")]].concat();
    assert_eq!(post_form(&f, &cookie, "/fields/new/", &only_sorrel).await.status, StatusCode::SEE_OTHER);
    let id = make_post(&f).await;
    let editor = send(&f.state, "GET", &format!("/posts/{id}/"), Some(&cookie), None, None).await;
    assert!(!editor.body.contains("cf__cook_time"), "hidden while Wayletter is active");
    let list = send(&f.state, "GET", "/fields/", Some(&cookie), None, None).await;
    assert!(list.body.contains("Hidden with Wayletter"));

    let group = vuuut_db::repos::custom_fields::groups(&f.state.db).await.remove(0);
    let every = [RECIPE, &[("active", "1"), ("themes_mode", "all"), ("themes", "sorrel")]].concat();
    post_form(&f, &cookie, &format!("/fields/{}/", group.id), &every).await;
    assert!(vuuut_db::repos::custom_fields::find(&f.state.db, &group.id).await.unwrap().def.themes.is_empty());
    let editor = send(&f.state, "GET", &format!("/posts/{id}/"), Some(&cookie), None, None).await;
    assert!(editor.body.contains("cf__cook_time"));
}

#[tokio::test]
async fn deleting_a_group_keeps_or_deletes_its_data_and_leftovers_are_listed() {
    let f = fixture().await;
    let cookie = f.session().await;
    post_form(&f, &cookie, "/fields/new/", &[RECIPE, &[("active", "1")]].concat()).await;
    let group = vuuut_db::repos::custom_fields::groups(&f.state.db).await.remove(0);
    let id = make_post(&f).await;
    save(
        &f,
        &cookie,
        &id,
        &[
            ("title", "Soup"),
            ("status", "draft"),
            ("_cfg", group.id.as_str()),
            ("cf__cook_time", "45"),
            ("cf__difficulty", "Easy"),
        ],
    )
    .await;

    // Kept: listed as data without a field.
    post_form(&f, &cookie, &format!("/fields/{}/delete/", group.id), &[("data", "keep")]).await;
    let list = send(&f.state, "GET", "/fields/", Some(&cookie), None, None).await;
    assert!(list.body.contains("Data without a field"));
    assert!(list.body.contains("fields.cook_time"));
    // A defined key is never orphan data, so it cannot be deleted from here.
    post_form(&f, &cookie, "/fields/new/", &[("name", "Timing"), ("f.0.label", "Cook time"), ("f.0.type", "number")])
        .await;
    let refused = post_form(&f, &cookie, "/fields/orphans/delete/", &[("key", "cook_time")]).await;
    assert!(refused.location.contains("error="));
    let removed = post_form(&f, &cookie, "/fields/orphans/delete/", &[("key", "difficulty")]).await;
    assert!(removed.location.contains("ok="), "{}", removed.location);
    let post = vuuut_db::repos::posts::find_by_id(&f.state.db, &id).await.unwrap().unwrap();
    assert_eq!(post.custom_fields, serde_json::json!({"cook_time": 45}));

    // Deleted with its data: the values go too.
    let timing = vuuut_db::repos::custom_fields::groups(&f.state.db).await.remove(0);
    post_form(&f, &cookie, &format!("/fields/{}/delete/", timing.id), &[("data", "delete")]).await;
    let post = vuuut_db::repos::posts::find_by_id(&f.state.db, &id).await.unwrap().unwrap();
    assert_eq!(post.custom_fields, serde_json::json!({}));
    let list = send(&f.state, "GET", "/fields/", Some(&cookie), None, None).await;
    assert!(!list.body.contains("Data without a field"));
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
