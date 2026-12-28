//! What a hosting platform may ask this site, and nobody else.
//!
//! Vuuut Pro runs each site as a process of its own and reads what it needs
//! over plain HTTP on the machine itself. Every request carries the secret the
//! platform wrote into `hostSettings.platform.secret`. A site without that
//! setting, which is every self-hosted one, answers 404 as if none of this
//! existed.
//!
//! This is a door of its own rather than an integration key, because a key is
//! listed in the admin, where its owner can delete it without knowing what it
//! was for.
//!
//! | Request | Answer |
//! |---|---|
//! | `GET /.vuuut/platform/status` | version, what is under way, when it next has work, counts, apps, storage, email |
//! | `GET /.vuuut/platform/schedule` | what the site will do next |
//! | `GET /.vuuut/platform/themes` | the installed themes, and which is active |
//! | `POST /.vuuut/platform/themes/{do}` | `activate`, `remove`, or `upload` a zip |
//! | `GET`, `POST /.vuuut/platform/import` | bring another site across, and how that is going |
//! | `GET`, `POST /.vuuut/platform/folders` | the folders of the address it answers in; move the blog and the apps |
//! | `POST /.vuuut/platform/login` | a link that signs one person in, once, within a minute |
use crate::AppState;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use vuuut_db::repos;

/// Which header carries the secret.
pub const HEADER: &str = "x-vuuut-platform";

/// The largest theme taken in, packed.
const THEME_ZIP: usize = 100 * 1024 * 1024;

/// How long a sign-in link works.
const LINK_LASTS: Duration = Duration::from_secs(60);

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/.vuuut/platform/status", get(status))
        .route("/.vuuut/platform/schedule", get(schedule))
        .route("/.vuuut/platform/login", post(login))
        .route("/.vuuut/platform/themes", get(themes))
        .route(
            "/.vuuut/platform/themes/{action}",
            post(change_theme).layer(axum::extract::DefaultBodyLimit::max(THEME_ZIP)),
        )
        .route("/.vuuut/platform/import", get(import_progress).post(import))
        .route("/.vuuut/platform/folders", get(folders).post(move_folders))
}

/// The page a sign-in link opens. Separate, because it belongs under the
/// admin's own address, where the session cookie is.
pub fn login_router() -> Router<AppState> {
    Router::new().route("/platform-login/", get(redeem))
}

fn secret(state: &AppState) -> Option<&str> {
    state.config.host_settings["platform"]["secret"].as_str().filter(|s| s.len() >= 32)
}

/// 404 for anybody without the secret, so a visitor cannot tell a hosted site
/// from any other.
fn allowed(state: &AppState, headers: &HeaderMap) -> Result<(), Response> {
    let given = headers.get(HEADER).and_then(|v| v.to_str().ok()).unwrap_or("");
    match secret(state) {
        Some(secret) if crate::apikey_auth::constant_time_eq(secret.as_bytes(), given.as_bytes()) => Ok(()),
        _ => Err(StatusCode::NOT_FOUND.into_response()),
    }
}

fn private(body: Value) -> Response {
    ([(header::CACHE_CONTROL, "private, no-store")], Json(body)).into_response()
}

async fn count(state: &AppState, sql: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(sql).fetch_one(&state.db).await.unwrap_or(0)
}

/// The apps this site uses, going by what is in them. In the words the admin
/// uses for them.
pub const APPS: &[(&str, &str)] = &[
    ("Store", "ecom_products"),
    ("Booking", "booking_services"),
    ("Courses", "lms_courses"),
    ("Events", "events"),
    ("Forum", "forum_forums"),
    ("Social networking", "community_posts"),
    ("Jobs", "jobs"),
    ("Directory", "directory_listings"),
    ("Properties", "properties"),
    ("Podcast", "podcast_shows"),
    ("Portfolio", "portfolio_projects"),
    ("Institute", "ims_programs"),
    ("Docs", "docs_articles"),
    ("CRM", "crm_deals"),
    ("Live chat", "support_conversations"),
    ("Affiliates", "affiliates"),
];

async fn apps(state: &AppState) -> Vec<&'static str> {
    let mut used = Vec::new();
    for (name, table) in APPS {
        // Whether there is one, not how many: some of these grow large.
        if count(state, &format!("SELECT COUNT(*) FROM (SELECT 1 AS one FROM {table} LIMIT 1) AS t")).await > 0 {
            used.push(*name);
        }
    }
    used
}

async fn status(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = allowed(&state, &headers) {
        return r;
    }
    let mut busy: Vec<&str> = vuuut_core::busy::now();
    if crate::backups::busy() {
        busy.push("making a backup");
    }
    let upcoming = crate::upcoming::all(&state).await;
    let next = crate::upcoming::next(&upcoming, chrono::Utc::now());
    let storage = crate::disk::usage(&state).await;
    let theme = state.settings.get_str("active_theme").unwrap_or_default();
    let meter = vuuut_db::mail_usage::Meter::new(state.db.clone(), state.config.host_settings.clone());
    let email = meter.report().await.unwrap_or(Value::Null);
    let site = state.site_url();
    let sender = vuuut_mail::MailConfig::from_settings(&state.settings, "", &site);
    let mut senders = vec![sender.from_address];
    senders.extend(state.settings.get_str("bulk_email_from_address").filter(|s| s.contains('@')));
    let ledger = count(&state, "SELECT CAST(MAX(version) AS SIGNED) FROM _sqlx_migrations").await;

    private(json!({
        "version": vuuut_core::VERSION,
        "database": ledger,
        "busy": busy,
        "next_work_at": next.map(|t| t.to_rfc3339()),
        "theme": theme,
        "title": state.settings.get_str("title").unwrap_or_default(),
        "counts": {
            "members": count(&state, "SELECT COUNT(*) FROM members").await,
            "paid_members": count(&state, "SELECT COUNT(*) FROM members WHERE status = 'paid'").await,
            "posts": count(&state, "SELECT COUNT(*) FROM posts WHERE type = 'post' AND status IN ('published', 'sent')").await,
            "pages": count(&state, "SELECT COUNT(*) FROM posts WHERE type = 'page' AND status = 'published'").await,
            "staff": count(&state, "SELECT COUNT(*) FROM users WHERE status <> 'inactive'").await,
            "products": count(&state, "SELECT COUNT(*) FROM ecom_products").await,
            "orders": count(&state, "SELECT COUNT(*) FROM ecom_orders").await,
        },
        "apps": apps(&state).await,
        "storage": storage,
        "storage_total": storage.total(),
        "email_usage": email,
        "senders": senders,
        "theme_problem": theme_problem(&state),
        "staging": vuuut_core::staging::of(),
    }))
}

async fn schedule(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = allowed(&state, &headers) {
        return r;
    }
    let listed: Vec<_> = crate::upcoming::all(&state).await.into_iter().filter(|u| u.listed).take(100).collect();
    private(json!({ "upcoming": listed }))
}

/// Why the active theme cannot be used, if it cannot.
fn theme_problem(state: &AppState) -> Option<String> {
    match crate::themes::list(state).into_iter().find(|t| t.active) {
        Some(t) => t.error,
        None => Some("The active theme's files are missing.".into()),
    }
}

async fn themes(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = allowed(&state, &headers) {
        return r;
    }
    let list: Vec<Value> = crate::themes::list(&state)
        .into_iter()
        .map(|t| json!({"name": t.name, "version": t.version, "active": t.active, "problem": t.error}))
        .collect();
    private(json!({ "themes": list }))
}

fn told(e: vuuut_core::VuuutError) -> Response {
    (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({"error": e.message()}))).into_response()
}

/// `?name=` is the theme, or the uploaded file's name.
async fn change_theme(
    State(state): State<AppState>,
    axum::extract::Path(action): axum::extract::Path<String>,
    Query(q): Query<HashMap<String, String>>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    if let Err(r) = allowed(&state, &headers) {
        return r;
    }
    let name = q.get("name").map(String::as_str).unwrap_or("");
    let done = match action.as_str() {
        "activate" => crate::themes::activate(&state, name).await.map(|_| name.to_string()),
        "remove" => crate::themes::delete(&state, name).await.map(|_| name.to_string()),
        "upload" => {
            let installed = crate::themes::install_zip(&state, name, body.to_vec()).await;
            // The one in use was compiled from the files just replaced.
            match installed {
                Ok(n) if n == crate::themes::active_theme_name(&state) => {
                    crate::themes::activate(&state, &n).await.map(|_| n)
                }
                other => other,
            }
        }
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    match done {
        Ok(theme) => {
            crate::webhooks::fire(&state, "site.changed", json!({}));
            private(json!({ "theme": theme }))
        }
        Err(e) => told(e),
    }
}

/// Bring another site's content here. Keys are used for this one run.
async fn import(State(state): State<AppState>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    use crate::site_migration as migration;
    if let Err(r) = allowed(&state, &headers) {
        return r;
    }
    let text = |k: &str| body[k].as_str().unwrap_or("").trim().to_string();
    let refuse = |why: String| (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": why }))).into_response();
    let Some(source) = migration::Source::parse(&text("source")) else {
        return refuse("That is not a kind of site that can be brought across.".into());
    };
    let owner = match repos::users::find_owner(&state.db).await {
        Ok(Some(owner)) => owner.id,
        _ => return refuse("The site has no owner yet.".into()),
    };
    let request = migration::Request {
        source,
        url: text("url"),
        key: text("key"),
        username: text("username"),
        password: text("password"),
        members: body["members"].as_bool().unwrap_or(true),
        images: body["images"].as_bool().unwrap_or(true),
        // The platform has just made this site, or a backup of it.
        backup_first: false,
    };
    match migration::start(&state, request, owner) {
        Ok(()) => private(json!({ "started": true })),
        Err(why) => refuse(why),
    }
}

async fn folders(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = allowed(&state, &headers) {
        return r;
    }
    match crate::folders::all(&state).await {
        Ok(all) => private(all),
        Err(why) => (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": why }))).into_response(),
    }
}

async fn move_folders(State(state): State<AppState>, headers: HeaderMap, body: axum::body::Bytes) -> Response {
    if let Err(r) = allowed(&state, &headers) {
        return r;
    }
    let wanted: Value = serde_json::from_slice(&body).unwrap_or_default();
    if let Err(why) = crate::folders::set(&state, &wanted).await {
        return (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": why }))).into_response();
    }
    folders(State(state), headers).await
}

async fn import_progress(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = allowed(&state, &headers) {
        return r;
    }
    private(json!({ "import": crate::site_migration::progress() }))
}

struct Link {
    user_id: String,
    made: Instant,
}

static LINKS: Mutex<Option<HashMap<String, Link>>> = Mutex::new(None);

fn links<T>(f: impl FnOnce(&mut HashMap<String, Link>) -> T) -> T {
    let mut slot = LINKS.lock().unwrap_or_else(|p| p.into_inner());
    let map = slot.get_or_insert_with(HashMap::new);
    map.retain(|_, l| l.made.elapsed() < LINK_LASTS);
    f(map)
}

/// Make a link that signs in one of the site's own staff: the one with this
/// email, or the owner.
async fn login(State(state): State<AppState>, headers: HeaderMap, body: Option<Json<Value>>) -> Response {
    if let Err(r) = allowed(&state, &headers) {
        return r;
    }
    let email = body.as_ref().and_then(|b| b["email"].as_str()).unwrap_or("").trim().to_lowercase();
    let user_id: Option<String> = if email.is_empty() {
        sqlx::query_scalar(
            "SELECT u.id FROM users u JOIN roles_users ru ON ru.user_id = u.id JOIN roles r ON r.id = ru.role_id \
             WHERE r.name = 'Owner' AND u.status <> 'inactive' LIMIT 1",
        )
        .fetch_optional(&state.db)
        .await
    } else {
        sqlx::query_scalar("SELECT id FROM users WHERE LOWER(email) = ? AND status <> 'inactive' LIMIT 1")
            .bind(&email)
            .fetch_optional(&state.db)
            .await
    }
    .ok()
    .flatten();
    let Some(user_id) = user_id else {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "No such person on this site."}))).into_response();
    };
    let ticket = vuuut_core::ids::random_hex(32);
    links(|l| l.insert(ticket.clone(), Link { user_id, made: Instant::now() }));
    private(json!({ "path": format!("{}/platform-login/?ticket={ticket}", state.admin_path()) }))
}

async fn redeem(State(state): State<AppState>, Query(q): Query<HashMap<String, String>>) -> Response {
    let home = format!("{}/", state.admin_path());
    let link = q.get("ticket").and_then(|t| links(|l| l.remove(t)));
    let Some(link) = link else {
        // Used, expired or made up: the ordinary sign-in page.
        return axum::response::Redirect::to(&home).into_response();
    };
    let Ok(sid) = repos::sessions::create(&state.db, &link.user_id).await else {
        return axum::response::Redirect::to(&home).into_response();
    };
    let _ = repos::actions::record(&state.db, "user", &link.user_id, &link.user_id, "signed in from the hosting panel")
        .await;
    let cookie = format!(
        "{name}={sid}; Path={path}; HttpOnly; SameSite=Lax; Max-Age={age}{secure}",
        name = crate::admin::SESSION_COOKIE,
        path = state.admin_path(),
        age = 60 * 60 * 24 * 7,
        secure = crate::admin::cookie_secure(&state),
    );
    (
        [
            (header::SET_COOKIE, cookie),
            // The ticket is spent, but it does not belong in anybody's log.
            (header::REFERRER_POLICY, "no-referrer".to_string()),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        axum::response::Redirect::to(&home),
    )
        .into_response()
}
