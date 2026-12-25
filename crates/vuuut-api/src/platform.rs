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

/// How long a sign-in link works.
const LINK_LASTS: Duration = Duration::from_secs(60);

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/.vuuut/platform/status", get(status))
        .route("/.vuuut/platform/schedule", get(schedule))
        .route("/.vuuut/platform/login", post(login))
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
    }))
}

async fn schedule(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = allowed(&state, &headers) {
        return r;
    }
    let listed: Vec<_> = crate::upcoming::all(&state).await.into_iter().filter(|u| u.listed).take(100).collect();
    private(json!({ "upcoming": listed }))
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
