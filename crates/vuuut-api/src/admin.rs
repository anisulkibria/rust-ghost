//! Admin API (`/vuuut/api/admin/*`) — setup flow, session auth, CRUD.
pub mod comments;
pub mod members;
pub mod rest;

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use vuuut_db::repos;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

use crate::state::AppState;

pub fn admin_router() -> Router<AppState> {
    Router::new()
        .merge(crate::snippets::router())
        .merge(crate::newsletters::events::admin_router())
        .merge(crate::publishing::router())
        .merge(crate::admin::members::router())
        .merge(crate::members::password_reset::router())
        .merge(crate::management::router())
        .merge(crate::members::events::admin_router())
        .merge(crate::stats::admin_router())
        .merge(crate::mentions::admin_router())
        .merge(crate::notifications::admin_router())
        .merge(crate::identity::admin_router())
        .merge(crate::admin::rest::admin_router())
        .merge(crate::compat::router())
        .merge(crate::apps::router())
        .merge(crate::newsletters::analytics::router())
        .merge(crate::automations::emails::router())
        .merge(crate::automations::tracking::admin_router())
        .merge(crate::federation::admin_router())
        .merge(crate::stripe::machine_payments::admin_router())
        .merge(crate::automations::designs::router())
        .merge(crate::checkout_design::router())
        // setup + auth
        .route("/authentication/setup", get(setup_status).post(complete_setup))
        .route("/authentication/setup/", get(setup_status).post(complete_setup))
        .route("/session", post(login).delete(logout))
        .route("/session/", post(login).delete(logout))
        // posts / pages
        .route("/posts/", get(admin_browse_posts).post(admin_add_post))
        .route("/posts", get(admin_browse_posts).post(admin_add_post))
        .route("/posts/{id}", get(admin_read_post).put(admin_edit_post).delete(admin_delete_post))
        .route("/posts/{id}/", get(admin_read_post).put(admin_edit_post).delete(admin_delete_post))
        .route("/pages/", get(admin_browse_pages).post(admin_add_page))
        .route("/pages", get(admin_browse_pages).post(admin_add_page))
        .route("/pages/{id}", get(admin_read_post).put(admin_edit_post).delete(admin_delete_post))
        .route("/pages/{id}/", get(admin_read_post).put(admin_edit_post).delete(admin_delete_post))
        // tags
        .route("/tags/", get(admin_browse_tags).post(admin_add_tag))
        .route("/tags", get(admin_browse_tags).post(admin_add_tag))
        .route("/tags/{id}", get(admin_read_tag).put(admin_edit_tag).delete(admin_delete_tag))
        .route("/tags/{id}/", get(admin_read_tag).put(admin_edit_tag).delete(admin_delete_tag))
        // users
        .route("/users/", get(admin_browse_users))
        .route("/users", get(admin_browse_users))
        .route("/users/{id}", get(admin_read_user).put(admin_edit_user))
        // The trailing-slash form too: the comments widget's auth frame asks
        // for `/users/me/?include=roles`, and Ghost's `prettyUrls` middleware
        // makes both spellings resolve there.
        .route("/users/{id}/", get(admin_read_user).put(admin_edit_user))
        .route("/users/password", post(change_password).put(change_password))
        .route("/users/password/", post(change_password).put(change_password))
        // newsletters
        .route("/newsletters/", get(admin_browse_newsletters).post(admin_add_newsletter))
        .route("/newsletters", get(admin_browse_newsletters).post(admin_add_newsletter))
        .route("/newsletters/{id}", get(admin_read_newsletter).put(admin_edit_newsletter))
        .route("/newsletters/{id}/", get(admin_read_newsletter).put(admin_edit_newsletter))
        // settings
        .route("/settings/", get(admin_browse_settings).put(admin_edit_settings))
        .route("/settings", get(admin_browse_settings).put(admin_edit_settings))
        // integrations
        .route("/integrations/", get(admin_browse_integrations).post(admin_add_integration))
        .route("/integrations", get(admin_browse_integrations).post(admin_add_integration))
        .route("/integrations/{id}", get(admin_read_integration).put(admin_edit_integration).delete(admin_delete_integration))
        .route("/integrations/{id}/", get(admin_read_integration).put(admin_edit_integration).delete(admin_delete_integration))
        // site info (used by tooling)
        .route("/site", get(site_info))
        .route("/site/", get(site_info))
        // Webhooks. Zapier registers and removes its own triggers through
        // these: without them a Zap cannot be set up at all, however correct
        // the delivery side is.
        .route("/webhooks", post(admin_add_webhook))
        .route("/webhooks/", post(admin_add_webhook))
        .route("/webhooks/{id}", put(admin_edit_webhook).delete(admin_delete_webhook))
        .route("/webhooks/{id}/", put(admin_edit_webhook).delete(admin_delete_webhook))
        .layer(axum::middleware::from_fn(crate::api_headers))
}


// ---------------------------------------------------------------------------
// error helpers
// ---------------------------------------------------------------------------

fn err(status: StatusCode, message: &str, error_type: &str) -> Response {
    (status, Json(json!({ "errors": [{ "message": message, "errorType": error_type }] }))).into_response()
}

/// Ghost's 429, with the `Retry-After` a client needs to back off politely.
fn too_many_requests(blocked: &crate::brute::Blocked) -> Response {
    let mut response = err(StatusCode::TOO_MANY_REQUESTS, &blocked.message(), "TooManyRequestsError");
    if let Ok(value) = blocked.retry_after_secs().to_string().parse() {
        response.headers_mut().insert(axum::http::header::RETRY_AFTER, value);
    }
    response
}

/// Ghost's error envelope with its machine-readable `code`.
///
/// Clients branch on `code` rather than the message — the editor's
/// "someone else is editing this" recovery dialog is keyed off
/// `UPDATE_COLLISION` — so an error that carries one has to send it.
fn err_coded(status: StatusCode, message: &str, error_type: &str, code: &str) -> Response {
    (
        status,
        Json(json!({ "errors": [{ "message": message, "errorType": error_type, "code": code }] })),
    )
        .into_response()
}

fn from_ghost(e: vuuut_core::VuuutError) -> Response {
    err(
        StatusCode::from_u16(e.status_code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        &e.message(),
        e.error_type(),
    )
}

fn ok_json(body: Value) -> Response {
    (StatusCode::OK, [(header::CACHE_CONTROL, "private")], Json(body)).into_response()
}

// ---------------------------------------------------------------------------
// newsletters
// ---------------------------------------------------------------------------

/// Ghost's newsletter API shape. Every column is exposed, including the
/// design settings — the Admin API is how the editor and any external tool
/// read them, and a missing field reads as "unset" rather than as an error.
fn newsletter_json(n: &vuuut_db::repos::newsletters::Newsletter) -> Value {
    // Built by insertion rather than one `json!` literal: at 44 keys the
    // macro's recursive expansion hits rustc's recursion limit.
    let mut o = Map::new();
    let mut put = |k: &str, v: Value| {
        o.insert(k.to_string(), v);
    };
    put("id", json!(n.id));
    put("uuid", json!(n.uuid));
    put("name", json!(n.name));
    put("description", json!(n.description));
    put("slug", json!(n.slug));
    put("sender_name", json!(n.sender_name));
    put("sender_email", json!(n.sender_email));
    put("sender_reply_to", json!(n.sender_reply_to));
    put("status", json!(n.status));
    put("visibility", json!(n.visibility));
    put("subscribe_on_signup", json!(n.subscribe_on_signup));
    put("sort_order", json!(n.sort_order));
    put("header_image", json!(n.header_image));
    put("show_header_icon", json!(n.show_header_icon));
    put("show_header_title", json!(n.show_header_title));
    put("show_header_name", json!(n.show_header_name));
    put("show_post_title_section", json!(n.show_post_title_section));
    put("show_excerpt", json!(n.show_excerpt));
    put("show_feature_image", json!(n.show_feature_image));
    put("title_font_category", json!(n.title_font_category));
    put("title_alignment", json!(n.title_alignment));
    put("title_font_weight", json!(n.title_font_weight));
    put("body_font_category", json!(n.body_font_category));
    put("background_color", json!(n.background_color));
    put("header_background_color", json!(n.header_background_color));
    put("post_title_color", json!(n.post_title_color));
    put("section_title_color", json!(n.section_title_color));
    put("divider_color", json!(n.divider_color));
    put("link_color", json!(n.link_color));
    put("link_style", json!(n.link_style));
    put("button_color", json!(n.button_color));
    put("button_style", json!(n.button_style));
    put("button_corners", json!(n.button_corners));
    put("image_corners", json!(n.image_corners));
    put("footer_content", json!(n.footer_content));
    put("show_badge", json!(n.show_badge));
    put("show_comment_cta", json!(n.show_comment_cta));
    put("show_subscription_details", json!(n.show_subscription_details));
    put("show_latest_posts", json!(n.show_latest_posts));
    put("show_share_button", json!(n.show_share_button));
    put("feedback_enabled", json!(n.feedback_enabled));
    put("created_at", json!(vuuut_core::dates::db_to_api(n.created_at.as_deref())));
    put("updated_at", json!(vuuut_core::dates::db_to_api(n.updated_at.as_deref())));
    drop(put);
    Value::Object(o)
}

async fn admin_browse_newsletters(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Administrator).await {
        return r;
    }
    match repos::newsletters::list(&state.db).await {
        Ok(list) => ok_json(json!({
            "newsletters": list.iter().map(newsletter_json).collect::<Vec<_>>(),
        })),
        Err(e) => from_ghost(e),
    }
}

async fn admin_read_newsletter(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Administrator).await {
        return r;
    }
    match repos::newsletters::find_by_id(&state.db, &id).await {
        Ok(Some(n)) => ok_json(json!({ "newsletters": [newsletter_json(&n)] })),
        Ok(None) => err(StatusCode::NOT_FOUND, "Newsletter not found", "NotFoundError"),
        Err(e) => from_ghost(e),
    }
}

async fn admin_add_newsletter(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Administrator).await {
        return r;
    }
    if let Err(e) = state
        .limits
        .error_if_would_go_over(&state.db, "newsletters", vuuut_db::limits::Check::default())
        .await
    {
        return crate::error_json(&e);
    }
    let name = body
        .get("newsletters")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|n| n.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    match repos::newsletters::create(&state.db, name).await {
        Ok(n) => (
            StatusCode::CREATED,
            Json(json!({ "newsletters": [newsletter_json(&n)] })),
        )
            .into_response(),
        Err(e) => from_ghost(e),
    }
}

async fn admin_edit_newsletter(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Administrator).await {
        return r;
    }
    let Some(patch) = body
        .get("newsletters")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
    else {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "newsletters[0] payload required",
            "ValidationError",
        );
    };
    let mut n = match repos::newsletters::find_by_id(&state.db, &id).await {
        Ok(Some(n)) => n,
        Ok(None) => return err(StatusCode::NOT_FOUND, "Newsletter not found", "NotFoundError"),
        Err(e) => return from_ghost(e),
    };

    // A PATCH-shaped PUT: only fields the body mentions are touched, so a
    // client that knows nothing about the design settings cannot reset them.
    let text = |key: &str| patch.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let flag = |key: &str| patch.get(key).and_then(|v| v.as_bool());
    // A JSON `null` on a nullable colour clears it; an absent key leaves it.
    let nullable = |key: &str| -> Option<Option<String>> {
        patch.get(key).map(|v| match v {
            Value::Null => None,
            other => other.as_str().map(str::to_string),
        })
    };

    if let Some(v) = text("name") {
        if v.trim().is_empty() {
            return err(
                StatusCode::UNPROCESSABLE_ENTITY,
                "A newsletter needs a name.",
                "ValidationError",
            );
        }
        n.name = v;
    }
    if let Some(v) = nullable("description") {
        n.description = v;
    }
    if let Some(v) = nullable("sender_name") {
        n.sender_name = v;
    }
    let mut verification_pending=false;
    if let Some(v) = nullable("sender_email") {
        match v {
            Some(email) if n.sender_email.as_deref()!=Some(email.as_str()) => {
                if let Err(e)=crate::compat::request_email_verification(&state,"newsletter",&id,"sender_email",&email).await{return from_ghost(e)}
                verification_pending=true;
            }
            None=>n.sender_email=None,
            _=>{}
        }
    }
    if let Some(v) = text("sender_reply_to") {
        if v.contains('@') && v!=n.sender_reply_to {
            if let Err(e)=crate::compat::request_email_verification(&state,"newsletter",&id,"sender_reply_to",&v).await{return from_ghost(e)}
            verification_pending=true;
        } else if matches!(v.as_str(),"newsletter"|"support") {n.sender_reply_to=v;}
    }
    if let Some(v) = text("status") {
        n.status = v;
    }
    if let Some(v) = text("visibility") {
        n.visibility = v;
    }
    if let Some(v) = flag("subscribe_on_signup") {
        n.subscribe_on_signup = v;
    }
    if let Some(v) = patch.get("sort_order").and_then(|v| v.as_i64()) {
        n.sort_order = v;
    }
    if let Some(v) = nullable("header_image") {
        n.header_image = v;
    }
    if let Some(v) = flag("show_header_icon") {
        n.show_header_icon = v;
    }
    if let Some(v) = flag("show_header_title") {
        n.show_header_title = v;
    }
    if let Some(v) = flag("show_header_name") {
        n.show_header_name = v;
    }
    if let Some(v) = flag("show_post_title_section") {
        n.show_post_title_section = v;
    }
    if let Some(v) = flag("show_excerpt") {
        n.show_excerpt = v;
    }
    if let Some(v) = flag("show_feature_image") {
        n.show_feature_image = v;
    }
    if let Some(v) = text("title_font_category") {
        n.title_font_category = v;
    }
    if let Some(v) = text("title_alignment") {
        n.title_alignment = v;
    }
    if let Some(v) = text("title_font_weight") {
        n.title_font_weight = v;
    }
    if let Some(v) = text("body_font_category") {
        n.body_font_category = v;
    }
    if let Some(v) = text("background_color") {
        n.background_color = v;
    }
    if let Some(v) = text("header_background_color") {
        n.header_background_color = v;
    }
    if let Some(v) = nullable("post_title_color") {
        n.post_title_color = v;
    }
    if let Some(v) = nullable("section_title_color") {
        n.section_title_color = v;
    }
    if let Some(v) = nullable("divider_color") {
        n.divider_color = v;
    }
    if let Some(v) = nullable("link_color") {
        n.link_color = v;
    }
    if let Some(v) = text("link_style") {
        n.link_style = v;
    }
    if let Some(v) = nullable("button_color") {
        n.button_color = v;
    }
    if let Some(v) = text("button_style") {
        n.button_style = v;
    }
    if let Some(v) = text("button_corners") {
        n.button_corners = v;
    }
    if let Some(v) = text("image_corners") {
        n.image_corners = v;
    }
    if let Some(v) = nullable("footer_content") {
        n.footer_content = v;
    }
    if let Some(v) = flag("show_badge") {
        n.show_badge = v;
    }
    if let Some(v) = flag("show_comment_cta") {
        n.show_comment_cta = v;
    }
    if let Some(v) = flag("show_subscription_details") {
        n.show_subscription_details = v;
    }
    if let Some(v) = flag("show_latest_posts") {
        n.show_latest_posts = v;
    }
    if let Some(v) = flag("show_share_button") {
        n.show_share_button = v;
    }
    if let Some(v) = flag("feedback_enabled") {
        n.feedback_enabled = v;
    }

    match repos::newsletters::update(&state.db, &n).await {
        Ok(()) => match repos::newsletters::find_by_id(&state.db, &id).await {
            Ok(Some(fresh)) => ok_json(json!({ "newsletters": [newsletter_json(&fresh)],"meta":{"sent_email_verification":verification_pending} })),
            _ => ok_json(json!({ "newsletters": [newsletter_json(&n)],"meta":{"sent_email_verification":verification_pending} })),
        },
        Err(e) => from_ghost(e),
    }
}

// ---------------------------------------------------------------------------
// auth
// ---------------------------------------------------------------------------

/// The name of the admin session cookie.
///
/// **Not** Ghost's `ghost-admin-api-session`, deliberately. Cookies are keyed
/// by host and path and **not by port**, so a real Ghost on
/// `localhost:2368` and this server on `localhost:1971` are one cookie jar as
/// far as the browser is concerned. Sharing Ghost's name meant each sign-in
/// overwrote the other's session cookie — signing in here signed you out of
/// Ghost, and signing in there signed you out of here. Running both side by
/// side is the normal case while porting, so the name has to differ.
///
/// `Path=/vuuut` does not save it either: both admins live at that path.
///
/// Every read and every write of this cookie goes through this constant, so
/// the two can never drift — that was the other half of the bug, with the
/// literal spelled out in eight places across two crates.
pub const SESSION_COOKIE: &str = "vuuut-admin-session";

/// The session id carried on a request, verified or not.
pub fn session_id_from(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|c| c.trim().strip_prefix(&format!("{SESSION_COOKIE}=")))
        .map(str::to_string)
}

/// Resolve the acting user, from an Admin API key or the session cookie.
/// None = unauthenticated.
///
/// The cookie path goes through [`repos::sessions::get_user`], which only
/// resolves a verified session — so a login still waiting on its 2FA code
/// authenticates nothing.
///
/// The key path is what every integration uses: Zapier, the official
/// `@tryghost/admin-api` SDK, a headless frontend publishing posts. It is
/// checked first because a request carrying `Authorization: Ghost …` is
/// stating which identity it wants, and silently preferring a cookie that
/// happened to ride along would be the wrong one.
pub async fn current_user(state: &AppState, headers: &HeaderMap) -> Option<vuuut_core::models::User> {
    if headers.contains_key(header::AUTHORIZATION) {
        return user_from_api_key(state, headers).await;
    }
    let sid = session_id_from(headers)?;
    // Through `get_user_within`, so the site's session policy is applied by
    // the thing that reads the session rather than only by the sweep. Before
    // this the cookie carried a seven-day `Max-Age` and the row behind it
    // lived forever, which made an id read out of the database a login with
    // no expiry date.
    let (max_age, idle) = crate::security_settings::session_policy(state);
    let user_id = repos::sessions::get_user_within(&state.db, &sid, max_age, idle).await.ok()??;
    repos::users::find_by_id(&state.db, &user_id).await.ok()?.filter(|user| user.status.as_deref() == Some("active"))
}

/// The staff user an Admin API key acts as.
///
/// Ghost gives an integration key its own "Admin Integration" role rather
/// than a user. Vuuut's Admin API gates on a user rather than a role, so
/// a key that names no user acts as the owner — which is the authority Ghost
/// grants an admin integration anyway. A key is only ever created from the
/// Integrations screen, which already requires an administrator.
async fn user_from_api_key(state: &AppState, headers: &HeaderMap) -> Option<vuuut_core::models::User> {
    let header = headers.get(axum::http::header::AUTHORIZATION)?.to_str().ok()?;
    let token = crate::apikey_auth::token_from_header(header)?;
    let verified = crate::apikey_auth::verify(state, token, "admin").await?;

    let user = match &verified.user_id {
        Some(uid) => repos::users::find_by_id(&state.db, uid).await.ok().flatten()?,
        None if verified.integration_id.is_some() => repos::users::find_owner(&state.db).await.ok().flatten()?,
        None => return None,
    };
    if user.status.as_deref() != Some("active") { return None; }

    // Ghost records this so the Integrations screen can say when a key was
    // last used, which is how you tell a live integration from a stale one.
    let _ = sqlx::query("UPDATE api_keys SET last_seen_at = ?, last_seen_version = ? WHERE id = ?")
        .bind(vuuut_core::dates::now_db())
        .bind(vuuut_core::GHOST_VERSION_SAFE)
        .bind(&verified.key_id)
        .execute(&state.db)
        .await;

    Some(user)
}

async fn require_user(state: &AppState, headers: &HeaderMap) -> Result<vuuut_core::models::User, Response> {
    crate::permissions::require(state, headers, crate::permissions::Role::Contributor).await
}

/// `; Secure` on an https site, nothing on a plain-http one.
///
/// Without it the browser is willing to send an admin session over cleartext:
/// one `http://` request to the same host — a typed address, a stale
/// bookmark, an injected subresource — hands the whole session to anyone on
/// the path, `HttpOnly` notwithstanding. A local http install still has to
/// work, so the flag follows the site's own scheme. This is what the members
/// session cookie already does; the admin's is the more valuable of the two.
pub fn cookie_secure(state: &AppState) -> &'static str {
    if state.site_url().starts_with("https://") { "; Secure" } else { "" }
}

fn session_cookie_header(state: &AppState, sid: &str, max_age_secs: i64) -> String {
    format!(
        "{SESSION_COOKIE}={sid}; Path={}; HttpOnly; SameSite=Lax; Max-Age={max_age_secs}{}",
        state.admin_path(),
        cookie_secure(state)
    )
}

fn clear_session_cookie_header(state: &AppState) -> String {
    format!(
        "{SESSION_COOKIE}=; Path={}; HttpOnly; SameSite=Lax; Max-Age=0{}",
        state.admin_path(),
        cookie_secure(state)
    )
}

// ---------------------------------------------------------------------------
// setup flow (unauthenticated while setup is incomplete — like Ghost)
// ---------------------------------------------------------------------------

async fn setup_status(State(state): State<AppState>) -> Response {
    let done = repos::users::is_setup(&state.db).await.unwrap_or(false);
    ok_json(json!({ "setup": [{ "status": done, "markseen": null }] }))
}

async fn complete_setup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    // lock: only while setup is incomplete
    if repos::users::is_setup(&state.db).await.unwrap_or(false) {
        return err(StatusCode::FORBIDDEN, "Setup has already been completed", "NoPermissionError");
    }
    let _ = headers;

    let Some(setup) = body.get("setup").and_then(|s| s.as_array()).and_then(|a| a.first()) else {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "setup[0] payload required", "ValidationError");
    };
    let name = setup.get("name").and_then(|v| v.as_str()).unwrap_or(vuuut_core::DEFAULT_SITE_TITLE);
    let email = setup.get("email").and_then(|v| v.as_str()).unwrap_or("ghost@example.com");
    let password = setup.get("password").and_then(|v| v.as_str()).unwrap_or("");
    let blog_title = setup.get("blogTitle").and_then(|v| v.as_str()).unwrap_or(vuuut_core::DEFAULT_SITE_TITLE);
    let description = setup.get("description").and_then(|v| v.as_str()).unwrap_or("");

    if password.len() < 10 {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "Password must be at least 10 characters", "ValidationError");
    }
    let password = password.to_string();

    let hash = match tokio::task::spawn_blocking(move || bcrypt::hash(&password, 12)).await {
        Ok(Ok(h)) => h,
        _ => return err(StatusCode::INTERNAL_SERVER_ERROR, "hash failed", "InternalServerError"),
    };

    let owner = match repos::users::setup_owner(&state.db, name, email, &hash).await {
        Ok(o) => o,
        Err(e) => return from_ghost(e),
    };

    // title / description settings
    let seeded_title = state.settings.get_str("title").unwrap_or_default();
    let _ = state.settings.set(&state.db, "title", &json!(blog_title)).await;
    if !description.is_empty() {
        let _ = state.settings.set(&state.db, "description", &json!(description)).await;
    }
    // The seeded newsletter was named after the placeholder title; this is
    // the one moment it is renamed to match the real one. From here on the
    // name is the owner's, and a later title change leaves it alone.
    let _ = repos::newsletters::name_after_site(&state.db, &seeded_title, blog_title).await;
    // fix fixture post placeholders
    let _ = sqlx::query("UPDATE posts SET title = ? WHERE slug = 'coming-soon'")
        .bind(blog_title)
        .execute(&state.db)
        .await;
    state.refresh_setup_flag().await;
    let _ = repos::actions::record(&state.db, "user", &owner.id, &owner.id, "setup").await;

    (
        StatusCode::CREATED,
        Json(json!({ "users": [vuuut_core::models::user_public_json(&owner, None)] })),
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// session login / logout
// ---------------------------------------------------------------------------

async fn login(
    State(state): State<AppState>,
    crate::brute::ClientAddr(peer): crate::brute::ClientAddr,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    // origin check (CSRF defense like Ghost's session-service)
    if let Some(origin) = headers.get(header::ORIGIN).and_then(|o| o.to_str().ok()) {
        let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
        if !origin.contains(host) {
            return err(StatusCode::FORBIDDEN, "Invalid origin", "NoPermissionError");
        }
    }

    // Password guessing is rate-limited the way Ghost rate-limits it: a
    // per-IP budget across every account, plus the generous per-route block
    // that catches a distributed run at this one endpoint. Counted before the
    // password is checked and cleared below once it turns out to be right, so
    // only failures accumulate.
    let ip = crate::brute::client_ip_for(&state, &headers, peer);
    let login_key = format!("user_login:{ip}");
    let route_key = format!("/session:{ip}");
    for (key, budget) in
        [(&login_key, &crate::brute::USER_LOGIN), (&route_key, &crate::brute::GLOBAL_BLOCK)]
    {
        if let Err(blocked) = crate::brute::check(&state.db, key, budget).await {
            return too_many_requests(&blocked);
        }
    }

    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("");
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("");

    let user = match repos::users::verify_password(&state.db, email, password).await {
        Ok(Some(u)) => u,
        _ => return err(StatusCode::UNAUTHORIZED, "Invalid email or password", "UnauthorizedError"),
    };
    // The password was right, so this attempt was not an attack: clear the
    // count rather than leaving the next person on this address closer to a
    // lockout. The 2FA step below has its own budget.
    crate::brute::reset(&state.db, &login_key).await;
    crate::brute::reset(&state.db, &route_key).await;

    // When email 2FA is required the password alone cannot mint a session.
    // A caller that already holds an unverified session sends the code back
    // as `token`, which is the shape Ghost's own admin client uses.
    // A first-ever sign-in skips the code, the way Ghost's own session
    // endpoint does — the password came from an emailed link already.
    if state.settings.get_bool("require_email_mfa") && user.last_seen.is_some() {
        let token = body.get("token").and_then(|v| v.as_str()).unwrap_or("");
        let pending = session_id_from(&headers);
        match (pending, token) {
            (Some(sid), token) if !token.is_empty() => {
                use vuuut_db::repos::sessions::CodeCheck;
                match repos::sessions::verify_auth_code(&state.db, &sid, token).await {
                    Ok(CodeCheck::Verified) => {
                        let _ = repos::users::update_last_seen(&state.db, &user.id).await;
                        let mut resp = (StatusCode::CREATED, Json(json!({ "users": [admin_user_json(&user)] }))).into_response();
                        resp.headers_mut().insert(
                            header::SET_COOKIE,
                            session_cookie_header(&state, &sid, 60 * 60 * 24 * 7).parse().unwrap(),
                        );
                        return resp;
                    }
                    _ => return err(StatusCode::UNAUTHORIZED, "That verification code is not valid", "UnauthorizedError"),
                }
            }
            _ => {
                // No code yet: hand back an unverified session so the caller
                // has something to carry the code against. The code itself is
                // emailed by the admin UI's sign-in screen, which is where a
                // human completes this flow.
                let Ok(sid) = repos::sessions::create_unverified(&state.db, &user.id).await else {
                    return err(StatusCode::INTERNAL_SERVER_ERROR, "Could not start a session", "InternalServerError");
                };
                let mut resp = err(StatusCode::FORBIDDEN, "A verification code is required to sign in", "Needs2FAError");
                resp.headers_mut().insert(
                    header::SET_COOKIE,
                    session_cookie_header(&state, &sid, 60 * 60 * 24 * 7).parse().unwrap(),
                );
                return resp;
            }
        }
    }

    let sid = match repos::sessions::create(&state.db, &user.id).await {
        Ok(s) => s,
        Err(e) => return from_ghost(e),
    };
    let _ = repos::users::update_last_seen(&state.db, &user.id).await;

    let mut resp = (
        StatusCode::CREATED,
        Json(json!({ "users": [admin_user_json(&user)] })),
    )
        .into_response();
    resp.headers_mut().insert(
        header::SET_COOKIE,
        session_cookie_header(&state, &sid, 60 * 60 * 24 * 7).parse().unwrap(),
    );
    resp
}

pub(crate) fn admin_user_json(u: &vuuut_core::models::User) -> Value {
    let mut j = vuuut_core::models::user_public_json(u, None);
    if let Value::Object(m) = &mut j {
        m.insert("email".into(), json!(u.email));
        m.insert("status".into(), json!(u.status));
        m.insert("last_seen".into(), json!(vuuut_core::dates::db_to_api(u.last_seen.as_deref())));
        m.insert("created_at".into(), json!(vuuut_core::dates::db_to_api(u.created_at.as_deref())));
    }
    j
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(cookie) = headers.get(header::COOKIE).and_then(|c| c.to_str().ok()) {
        if let Some(sid) = cookie.split(';').find_map(|c| c.trim().strip_prefix(&format!("{SESSION_COOKIE}="))) {
            let _ = repos::sessions::destroy(&state.db, sid).await;
        }
    }
    (
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, clear_session_cookie_header(&state))],
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// posts / pages CRUD (markdown pipeline in)
// ---------------------------------------------------------------------------

fn markdown_pipeline(markdown: &str) -> (String, String, i64) {
    vuuut_render::markdown::render_markdown(markdown)
}

async fn admin_browse_posts_impl(state: AppState, params: HashMap<String, String>, post_type: &str, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await { Ok(user) => user, Err(r) => return r };
    let q = crate::content::parse_browse(&params);
    let filter = match q.filter.as_deref().map(vuuut_nql::parse).transpose() {
        Ok(f) => f,
        Err(e) => return from_ghost(e),
    };
    // admin can also filter by ?status=
    let filter = match params.get("status") {
        Some(s) if !s.is_empty() => Some(vuuut_nql::Expr::And(
            vec![
                filter.unwrap_or(vuuut_nql::Expr::Cond(vuuut_nql::Cond { key: "status".into(), cmp: vuuut_nql::Cmp::Eq, value: vuuut_nql::NqlValue::Str(s.clone()) })),
            ],
        )),
        _ => filter,
    };
    let filter = if crate::permissions::role(&state, &user).await.unwrap_or(crate::permissions::Role::Contributor) < crate::permissions::Role::Editor {
        let own = vuuut_nql::Expr::Cond(vuuut_nql::Cond { key: "authors.slug".into(), cmp: vuuut_nql::Cmp::Eq, value: vuuut_nql::NqlValue::Str(user.slug.clone().unwrap_or_default()) });
        vuuut_nql::and(filter, Some(own))
    } else { filter };
    let result = repos::posts::browse(
        &state.db,
        &repos::posts::BrowsePosts {
            filter,
            order: q.order.clone(),
            limit: q.limit,
            page: q.page,
            post_type: Some(post_type.to_string()),
            public: false,
            include_authors: true,
            include_tags: true,
            locale: None,
            default_locale: None,
        },
    )
    .await;
    match result {
        Ok(page) => {
            let resolver = crate::content::resolve(&state).await;
            let rel = repos::posts::load_relations(&state.db, &page.posts).await.unwrap_or_default();
            let items: Vec<Value> = page
                .posts
                .iter()
                .map(|p| {
                    let authors = rel.authors_for(&p.id);
                    let tags = rel.tags_for(&p.id);
                    let mut j = vuuut_core::models::post_to_json(p, &authors, &tags, "");
                    j["url"] = json!(resolver(&j));
                    j["type"] = json!(post_type);
                    j["status"] = json!(p.status);
                    apply_post_options(&mut j, p, &params);
                    j
                })
                .collect();
            let doc = if post_type == "page" { "pages" } else { "posts" };
            let pagination = vuuut_core::models::pagination_json(page.page, page.limit.max(1), page.total);
            ok_json(json!({ doc: items, "meta": { "pagination": pagination } }))
        }
        Err(e) => from_ghost(e),
    }
}

async fn admin_browse_posts(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>, headers: HeaderMap) -> Response {
    admin_browse_posts_impl(state, params, "post", headers).await
}

async fn admin_browse_pages(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>, headers: HeaderMap) -> Response {
    admin_browse_posts_impl(state, params, "page", headers).await
}

fn apply_post_options(value: &mut Value, post: &vuuut_core::models::Post, params: &HashMap<String, String>) {
    let q = crate::content::parse_browse(params);
    for (format, body) in [("lexical", &post.lexical), ("mobiledoc", &post.mobiledoc), ("plaintext", &post.plaintext), ("markdown", &post.markdown)] {
        if q.formats.iter().any(|f| f == format) { value[format] = json!(body); }
    }
    if !q.formats.iter().any(|f| f == "html") { value.as_object_mut().unwrap().remove("html"); }
    value["created_at"] = json!(vuuut_core::dates::db_to_api(post.created_at.as_deref()));
    crate::content::select_fields(value, &q);
}

fn validate_post_input(input: &Value, existing: Option<&vuuut_core::models::Post>) -> Result<(), Response> {
    if let Some(value) = input.get("status") {
        if !matches!(value.as_str(), Some("draft" | "published" | "scheduled" | "sent")) {
            return Err(err(StatusCode::UNPROCESSABLE_ENTITY, "Invalid post status", "ValidationError"));
        }
    }
    if let Some(value) = input.get("published_at").filter(|value| !value.is_null()) {
        if value.as_str().and_then(vuuut_core::dates::from_api_string).is_none() {
            return Err(err(StatusCode::UNPROCESSABLE_ENTITY, "Invalid published_at date", "ValidationError"));
        }
    }
    let status = input.get("status").and_then(Value::as_str).or_else(|| existing.map(|p| p.status.as_str()));
    if status == Some("scheduled") {
        let date = input.get("published_at").and_then(Value::as_str).and_then(vuuut_core::dates::from_api_string)
            .or_else(|| existing.and_then(|p| p.published_at.as_deref()).and_then(vuuut_core::dates::from_api_string));
        if !date.is_some_and(|date| date > chrono::Utc::now()) {
            return Err(err(StatusCode::UNPROCESSABLE_ENTITY, "Scheduled posts need a future published_at date", "ValidationError"));
        }
    }
    Ok(())
}

async fn resolve_tags(state: &AppState, values: &[Value], allow_create: bool) -> Result<Vec<String>, vuuut_core::VuuutError> {
    let mut ids = Vec::new();
    for value in values {
        let id = if let Some(id) = value.get("id").and_then(Value::as_str) {
            id.to_string()
        } else if let Some(name) = value.as_str().or_else(|| value.get("name").and_then(Value::as_str)) {
            let slug = vuuut_core::slug::safe_string(name);
            match repos::tags::find_by_slug(&state.db, &slug).await? {
                Some(tag) => tag.id,
                None if !allow_create => return Err(vuuut_core::VuuutError::NoPermissionError { message: "You do not have permission to create tags.".into(), context: None }),
                None => repos::tags::insert(&state.db, &repos::tags::NewTag {name: name.into(), ..Default::default()}).await?.id,
            }
        } else {
            return Err(vuuut_core::VuuutError::ValidationError {message: "Tags need an id or name".into(), context: None});
        };
        if !ids.contains(&id) { ids.push(id); }
    }
    Ok(ids)
}

fn post_tiers(input: &Value) -> Result<Option<Vec<String>>, Response> {
    let Some(value) = input.get("tiers") else { return Ok(None); };
    let Some(values) = value.as_array() else { return Err(err(StatusCode::UNPROCESSABLE_ENTITY, "Tiers must be an array of paid tier IDs", "ValidationError")); };
    let mut ids = Vec::new();
    for value in values {
        let Some(id) = value.as_str().or_else(|| value.get("id").and_then(Value::as_str)).filter(|id| !id.is_empty()) else {
            return Err(err(StatusCode::UNPROCESSABLE_ENTITY, "Each tier needs an ID", "ValidationError"));
        };
        if !ids.iter().any(|existing| existing == id) { ids.push(id.to_string()); }
    }
    Ok(Some(ids))
}

/// Whether a `mobiledoc` value holds content, rather than being the empty
/// placeholder Vuuut writes or an empty Ghost document.
pub(crate) fn mobiledoc_has_content(raw: &str) -> bool {
    let raw = raw.trim();
    if raw.is_empty() || raw == "{}" {
        return false;
    }
    serde_json::from_str::<Value>(raw)
        .ok()
        .and_then(|doc| doc.get("sections").and_then(Value::as_array).map(|s| !s.is_empty()))
        .unwrap_or(false)
}

/// The Lexical a request supplies, converting Mobiledoc when that is the
/// source given.
///
/// Ghost stores one format or the other, never both, and resolves a request
/// carrying both in favour of the Lexical (`Post.onSaving`): a client that
/// sends Lexical has written it deliberately, while Mobiledoc alongside it is
/// usually the stored legacy copy coming back on a round trip. Mobiledoc on
/// its own — a migration, an old export, an integration written against
/// Ghost 4 — is converted so the post is renderable and editable.
fn incoming_lexical(posts: &Value) -> Option<String> {
    let field = |key: &str| posts.get(key).and_then(Value::as_str).filter(|v| !v.trim().is_empty());
    if let Some(lexical) = field("lexical") {
        return Some(lexical.to_string());
    }
    field("mobiledoc")
        .filter(|m| mobiledoc_has_content(m))
        .map(|m| vuuut_render::mobiledoc::to_lexical(Some(m)))
}

fn post_input_to_new(body: &Value, post_type: &str) -> repos::posts::NewPost {
    let posts = body.get(if post_type == "page" { "pages" } else { "posts" })
        .and_then(|p| p.as_array())
        .and_then(|a| a.first())
        .cloned()
        .unwrap_or_else(|| body.clone());

    let str_field = |key: &str| posts.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let markdown = str_field("markdown");
    let lexical = incoming_lexical(&posts);
    let html_in = str_field("html");
    // Markdown is this server's own editor format and html is what a client
    // sends ready-made; lexical is Ghost's, and is rendered the same way the
    // admin editor's documents are.
    let (html, plaintext, reading_time) = if let Some(md) = &markdown {
        markdown_pipeline(md)
    } else {
        // Ready-made HTML wins over lexical, because a client that sends
        // both has already rendered the cards with Ghost's own renderer.
        let html = match (&html_in, &lexical) {
            (Some(html), _) => html.clone(),
            (None, Some(lexical)) => vuuut_render::lexical::to_html(lexical),
            (None, None) => String::new(),
        };
        let plain = vuuut_render::markdown::html_to_plaintext(&html);
        let rt = vuuut_render::markdown::reading_time(&plain);
        (html, plain, rt)
    };

    repos::posts::NewPost {
        title: posts.get("title").and_then(|v| v.as_str()).unwrap_or("Untitled").to_string(),
        slug: str_field("slug"),
        lexical,
        markdown,
        html: Some(html),
        plaintext: Some(plaintext),
        custom_excerpt: str_field("custom_excerpt"),
        feature_image: str_field("feature_image"),
        featured: posts.get("featured").and_then(|v| v.as_bool()).unwrap_or(false),
        post_type: post_type.to_string(),
        status: posts.get("status").and_then(|v| v.as_str()).unwrap_or("draft").to_string(),
        visibility: posts.get("visibility").and_then(|v| v.as_str()).unwrap_or("public").to_string(),
        published_at: str_field("published_at").and_then(|s| vuuut_core::dates::from_api_string(&s)).map(|dt| vuuut_core::dates::to_db_string(&dt)),
        codeinjection_head: str_field("codeinjection_head"),
        codeinjection_foot: str_field("codeinjection_foot"),
        custom_template: str_field("custom_template"),
        canonical_url: str_field("canonical_url"),
        show_title_and_feature_image: posts.get("show_title_and_feature_image").and_then(|v| v.as_bool()),
        meta_title: str_field("meta_title"),
        meta_description: str_field("meta_description"),
        og_title: str_field("og_title"),
        og_description: str_field("og_description"),
        og_image: str_field("og_image"),
        twitter_title: str_field("twitter_title"),
        twitter_description: str_field("twitter_description"),
        twitter_image: str_field("twitter_image"),
        email_subject: str_field("email_subject"),
        feature_image_alt: str_field("feature_image_alt"),
        feature_image_caption: str_field("feature_image_caption"),
        author_ids: posts.get("authors").and_then(|a| a.as_array()).map(|a| {
            a.iter().filter_map(|x| x.get("id").and_then(|i| i.as_str()).map(str::to_string)).collect()
        }).unwrap_or_default(),
        tier_ids: Vec::new(),
        tag_ids: posts.get("tags").and_then(|a| a.as_array()).map(|a| {
            a.iter().filter_map(|x| x.get("id").and_then(|i| i.as_str()).map(str::to_string)).collect()
        }).unwrap_or_default(),
        reading_time,
        // Tools → Custom fields are written in the admin's editor, where
        // they are checked against their definitions; the API leaves them.
        custom_fields: None,
    }
}

async fn admin_add_post_impl(state: AppState, user: vuuut_core::models::User, body: Value, post_type: &str, params: HashMap<String, String>) -> Response {
    let mut new = post_input_to_new(&body, post_type);
    let input = first_of(&body, if post_type == "page" { "pages" } else { "posts" }).unwrap_or(&body);
    if let Err(response) = crate::permissions::post_input(&state, &user, input, None).await { return response; }
    if let Err(response) = validate_post_input(input, None) { return response; }
    new.tier_ids = match post_tiers(input) { Ok(ids) => ids.unwrap_or_default(), Err(r) => return r };
    if let Some(tags) = input.get("tags").and_then(Value::as_array) {
        new.tag_ids = match resolve_tags(&state, tags, crate::permissions::role(&state, &user).await.unwrap_or(crate::permissions::Role::Contributor) >= crate::permissions::Role::Author).await { Ok(ids) => ids, Err(error) => return from_ghost(error) };
    }
    match repos::posts::insert(&state.db, &new, &user.id).await {
        Ok(post) => {
            let resolver = crate::content::resolve(&state).await;
            let rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&post))
                .await
                .unwrap_or_default();
            let j = vuuut_core::models::post_to_json(
                &post,
                &rel.authors_for(&post.id),
                &rel.tags_for(&post.id),
                "",
            );
            let mut j = j;
            j["url"] = json!(resolver(&j));
            j["type"] = json!(post_type);
            let _ = repos::actions::record(&state.db, post_type, &post.id, &user.id, "added").await;
            crate::webhooks::fire_post_change(&state, &j, None, "added");
            apply_post_options(&mut j, &post, &params);
            let doc = if post_type == "page" { "pages" } else { "posts" };
            (StatusCode::CREATED, Json(json!({ doc: [j] }))).into_response()
        }
        Err(e) => from_ghost(e),
    }
}

async fn admin_add_post(State(state): State<AppState>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>, Json(body): Json<Value>) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    admin_add_post_impl(state, user, body, "post", params).await
}

async fn admin_add_page(State(state): State<AppState>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>, Json(body): Json<Value>) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    admin_add_post_impl(state, user, body, "page", params).await
}

async fn admin_read_post(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    match repos::posts::find_by_id(&state.db, &id).await {
        Ok(Some(post)) => {
            if let Err(r) = crate::permissions::post_access(&state, &user, &post).await { return r; }
            let resolver = crate::content::resolve(&state).await;
            let rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&post))
                .await
                .unwrap_or_default();
            let mut j = vuuut_core::models::post_to_json(&post, &rel.authors_for(&post.id), &rel.tags_for(&post.id), "");
            j["url"] = json!(resolver(&j));
            j["type"] = json!(post.post_type);
            apply_post_options(&mut j, &post, &params);
            let mut m = Map::new();
            m.insert(if post.post_type == "page" { "pages" } else { "posts" }.to_string(), Value::Array(vec![j]));
            ok_json(Value::Object(m))
        }
        _ => err(StatusCode::NOT_FOUND, "Post not found", "NotFoundError"),
    }
}

async fn admin_edit_post(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>, Json(body): Json<Value>) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    let before = match repos::posts::find_by_id(&state.db, &id).await {
        Ok(Some(post)) => post,
        _ => return err(StatusCode::NOT_FOUND, "Post not found", "NotFoundError"),
    };
    let post_type = before.post_type.clone();
    if let Err(r) = crate::permissions::post_access(&state, &user, &before).await { return r; }
    let before_rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&before)).await.unwrap_or_default();

    let posts = body.get(if post_type == "page" { "pages" } else { "posts" })
        .and_then(|p| p.as_array())
        .and_then(|a| a.first())
        .cloned()
        .unwrap_or_else(|| body.clone());

    if let Err(r) = crate::permissions::post_input(&state, &user, &posts, Some(&before)).await { return r; }
    if let Err(response) = validate_post_input(&posts, Some(&before)) { return response; }

    // Refuse to overwrite a newer edit from another session. This runs before
    // anything is written — including the relation tables — which is the part
    // upstream has to roll back after the fact.
    let stored = vuuut_core::models::post_to_json(
        &before,
        &before_rel.authors_for(&before.id),
        &before_rel.tags_for(&before.id),
        "",
    );
    if crate::collision::collides(&posts, &stored) {
        return err_coded(
            StatusCode::CONFLICT,
            crate::collision::MESSAGE,
            "UpdateCollisionError",
            crate::collision::CODE,
        );
    }
    let tag_ids = match posts.get("tags").and_then(Value::as_array) {
        Some(values) => match resolve_tags(&state, values, crate::permissions::role(&state, &user).await.unwrap_or(crate::permissions::Role::Contributor) >= crate::permissions::Role::Author).await { Ok(ids) => Some(ids), Err(error) => return from_ghost(error) },
        None => None,
    };
    let str_field = |key: &str| posts.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let markdown = str_field("markdown");
    // A post still stored as Mobiledoc migrates on this save, as it does in
    // Ghost: converting it to Lexical here is what permanently moves it to a
    // format the renderer and the editor both read. Only when the request
    // brings no content of its own — otherwise that content wins.
    let lexical = incoming_lexical(&posts).or_else(|| {
        let stored = before.mobiledoc.as_deref().filter(|m| mobiledoc_has_content(m))?;
        (before.lexical.as_deref().unwrap_or("").trim().is_empty())
            .then(|| vuuut_render::mobiledoc::to_lexical(Some(stored)))
    });
    // Only recompute the rendered columns when the request actually carries
    // content; a PUT that just flips `featured` leaves the body alone.
    let (html, plaintext, reading_time) = if let Some(md) = &markdown {
        let (h, p, rt) = markdown_pipeline(md);
        (Some(h), Some(p), Some(rt))
    } else {
        let rendered = match (str_field("html"), &lexical) {
            (Some(html), _) => Some(html),
            (None, Some(lexical)) => Some(vuuut_render::lexical::to_html(lexical)),
            (None, None) => None,
        };
        match rendered {
            Some(html) => {
                let plain = vuuut_render::markdown::html_to_plaintext(&html);
                let rt = vuuut_render::markdown::reading_time(&plain);
                (Some(html), Some(plain), Some(rt))
            }
            None => (None, None, None),
        }
    };

    let changes = repos::posts::PostChanges {
        title: str_field("title"),
        slug: str_field("slug"),
        lexical,
        markdown,
        html,
        plaintext,
        custom_excerpt: str_field("custom_excerpt"),
        feature_image: str_field("feature_image"),
        featured: posts.get("featured").and_then(|v| v.as_bool()),
        status: str_field("status"),
        visibility: str_field("visibility"),
        published_at: str_field("published_at").and_then(|s| vuuut_core::dates::from_api_string(&s)).map(|dt| vuuut_core::dates::to_db_string(&dt)),
        codeinjection_head: str_field("codeinjection_head"),
        codeinjection_foot: str_field("codeinjection_foot"),
        custom_template: str_field("custom_template"),
        canonical_url: str_field("canonical_url"),
        show_title_and_feature_image: posts.get("show_title_and_feature_image").and_then(|v| v.as_bool()),
        meta_title: str_field("meta_title"),
        meta_description: str_field("meta_description"),
        og_title: str_field("og_title"),
        og_description: str_field("og_description"),
        og_image: str_field("og_image"),
        twitter_title: str_field("twitter_title"),
        twitter_description: str_field("twitter_description"),
        twitter_image: str_field("twitter_image"),
        email_subject: str_field("email_subject"),
        feature_image_alt: str_field("feature_image_alt"),
        feature_image_caption: str_field("feature_image_caption"),
        reading_time,
        tag_ids,
        tier_ids: match post_tiers(&posts) { Ok(ids) => ids, Err(r) => return r },
        author_ids: posts.get("authors").and_then(|a| a.as_array()).map(|a| {
            a.iter().filter_map(|x| x.get("id").and_then(|i| i.as_str()).map(str::to_string)).collect()
        }),
        clearing: ["custom_excerpt", "feature_image", "canonical_url", "custom_template", "codeinjection_head", "codeinjection_foot", "meta_title", "meta_description", "og_title", "og_description", "og_image", "twitter_title", "twitter_description", "twitter_image", "email_subject", "feature_image_alt", "feature_image_caption"]
            .into_iter().filter(|key| posts.get(*key).is_some_and(Value::is_null)).collect(),
        // Recorded on the revision this update snapshots, so Post history can
        // name whoever made the edit — including an edit made through the API.
        editor_id: Some(user.id.clone()),
        // An API call is a deliberate write; there is no autosave behind it.
        explicit_save: true,
        custom_fields: None,
        // Accepted only in canonical form; an explicit empty string resets
        // the entry to the site's default language.
        locale: posts.get("locale").and_then(|v| v.as_str()).map(|raw| {
            if raw.trim().is_empty() {
                String::new()
            } else {
                vuuut_core::locales::normalise(raw).unwrap_or_default()
            }
        }),
    };

    match repos::posts::update(&state.db, &id, &changes).await {
        Ok(post) => {
            let resolver = crate::content::resolve(&state).await;
            let rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&post))
                .await
                .unwrap_or_default();
            let mut j = vuuut_core::models::post_to_json(&post, &rel.authors_for(&post.id), &rel.tags_for(&post.id), "");
            j["url"] = json!(resolver(&j));
            let _ = repos::actions::record(&state.db, &post_type, &post.id, &user.id, "edited").await;
            let mut previous = vuuut_core::models::post_to_json(&before, &before_rel.authors_for(&id), &before_rel.tags_for(&id), "");
            previous["url"] = json!(resolver(&previous));
            crate::webhooks::fire_post_change(&state, &j, Some(&previous), "edited");
            apply_post_options(&mut j, &post, &params);
            let doc = if post.post_type == "page" { "pages" } else { "posts" };
            ok_json(json!({ doc: [j] }))
        }
        Err(e) => from_ghost(e),
    }
}

async fn admin_delete_post(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    let before = match repos::posts::find_by_id(&state.db, &id).await {
        Ok(Some(post)) => post,
        _ => return err(StatusCode::NOT_FOUND, "Post not found", "NotFoundError"),
    };
    if let Err(r) = crate::permissions::post_access(&state, &user, &before).await { return r; }
    if let Err(r) = crate::permissions::post_input(&state, &user, &json!({}), Some(&before)).await { return r; }
    let rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&before)).await.unwrap_or_default();
    let mut payload = vuuut_core::models::post_to_json(&before, &rel.authors_for(&id), &rel.tags_for(&id), "");
    let resolver = crate::content::resolve(&state).await;
    payload["url"] = json!(resolver(&payload));
    match repos::posts::destroy(&state.db, &id).await {
        Ok(()) => {
            crate::webhooks::fire_post_change(&state, &payload, None, "deleted");
            let _ = repos::actions::record(&state.db, &before.post_type, &id, &user.id, "deleted").await;
            (StatusCode::NO_CONTENT, Json(json!({ "posts": [] }))).into_response()
        }
        Err(e) => from_ghost(e),
    }
}

// ---------------------------------------------------------------------------
// tags CRUD
// ---------------------------------------------------------------------------

async fn admin_browse_tags(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>, headers: HeaderMap) -> Response {
    if let Err(r) = require_user(&state, &headers).await {
        return r;
    }
    let q = crate::content::parse_browse(&params);
    let include_count = q.include.iter().any(|i| i == "count.posts");
    match repos::tags::browse(&state.db, None, q.order.as_deref(), q.limit, q.page, false, include_count).await {
        Ok((tags, total)) => {
            let resolver = crate::content::resolve(&state).await;
            let items: Vec<Value> = tags
                .iter()
                .map(|t| {
                    let mut j = vuuut_core::models::tag_to_json(t, None);
                    let url = resolver(&j);
                    if let Value::Object(m) = &mut j {
                        m.insert("url".into(), json!(url));
                    }
                    j
                })
                .collect();
            let pagination = vuuut_core::models::pagination_json(q.page, if q.limit > 0 { q.limit } else { 15 }, total);
            ok_json(json!({ "tags": items, "meta": { "pagination": pagination } }))
        }
        Err(e) => from_ghost(e),
    }
}

async fn admin_read_tag(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    if let Err(r) = require_user(&state, &headers).await {
        return r;
    }
    let found = if vuuut_core::ids::is_objectid(&id) {
        repos::tags::find_by_id(&state.db, &id).await
    } else {
        repos::tags::find_by_slug(&state.db, &id).await
    };
    match found {
        Ok(Some(t)) => {
            let resolver = crate::content::resolve(&state).await;
            let mut j = vuuut_core::models::tag_to_json(&t, None);
            let url = resolver(&j);
            if let Value::Object(m) = &mut j {
                m.insert("url".into(), json!(url));
            }
            ok_json(json!({ "tags": [j] }))
        }
        _ => err(StatusCode::NOT_FOUND, "Tag not found", "NotFoundError"),
    }
}

async fn admin_add_tag(State(state): State<AppState>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    let user = match crate::permissions::require(&state, &headers, crate::permissions::Role::Editor).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    let tag = body.get("tags").and_then(|t| t.as_array()).and_then(|a| a.first()).cloned().unwrap_or(body);
    let new = repos::tags::NewTag {
        name: tag.get("name").and_then(|v| v.as_str()).unwrap_or("Untitled").to_string(),
        slug: tag.get("slug").and_then(|v| v.as_str()).map(str::to_string),
        description: tag.get("description").and_then(|v| v.as_str()).map(str::to_string),
        feature_image: tag.get("feature_image").and_then(|v| v.as_str()).map(str::to_string),
        visibility: tag.get("visibility").and_then(|v| v.as_str()).unwrap_or("public").to_string(),
        accent_color: tag.get("accent_color").and_then(|v| v.as_str()).map(str::to_string),
        meta_title: tag.get("meta_title").and_then(|v| v.as_str()).map(str::to_string),
        meta_description: tag.get("meta_description").and_then(|v| v.as_str()).map(str::to_string),
        // Reduced to a code this site publishes in, so an API client cannot
        // store a locale the site has no language for.
        locale: tag
            .get("locale")
            .and_then(|v| v.as_str())
            .and_then(vuuut_core::locales::normalise),
    };
    match repos::tags::insert(&state.db, &new).await {
        Ok(t) => {
            crate::webhooks::fire_tag_change(&state, &vuuut_core::models::tag_to_json(&t, None), None, "tag.added");
            let _ = repos::actions::record(&state.db, "tag", &t.id, &user.id, "added").await;
            (StatusCode::CREATED, Json(json!({ "tags": [vuuut_core::models::tag_to_json(&t, None)] }))).into_response()
        }
        Err(e) => from_ghost(e),
    }
}

async fn admin_edit_tag(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Editor).await {
        return r;
    }
    let before = match repos::tags::find_by_id(&state.db, &id).await {
        Ok(Some(tag)) => tag,
        _ => return err(StatusCode::NOT_FOUND, "Tag not found", "NotFoundError"),
    };
    let tag = body.get("tags").and_then(|t| t.as_array()).and_then(|a| a.first()).cloned().unwrap_or(body);
    // Absent key means "leave it alone"; a present key (even empty) is a
    // change, which is what lets a client clear a field.
    let f = |key: &str| tag.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let changes = repos::tags::TagChanges {
        name: f("name"),
        slug: f("slug"),
        description: f("description"),
        feature_image: f("feature_image"),
        visibility: f("visibility"),
        accent_color: f("accent_color"),
        meta_title: f("meta_title"),
        meta_description: f("meta_description"),
        canonical_url: f("canonical_url"),
        og_image: f("og_image"),
        og_title: f("og_title"),
        og_description: f("og_description"),
        twitter_image: f("twitter_image"),
        twitter_title: f("twitter_title"),
        twitter_description: f("twitter_description"),
        codeinjection_head: f("codeinjection_head"),
        codeinjection_foot: f("codeinjection_foot"),
        // An explicit empty string clears it back to "every language"; a
        // value is accepted only in canonical form.
        locale: f("locale").map(|raw| {
            if raw.trim().is_empty() {
                String::new()
            } else {
                vuuut_core::locales::normalise(&raw).unwrap_or_default()
            }
        }),
    };
    match repos::tags::update(&state.db, &id, &changes).await {
        Ok(t) => {
            let current = vuuut_core::models::tag_to_json(&t, None);
            crate::webhooks::fire_tag_change(&state, &current, Some(&vuuut_core::models::tag_to_json(&before, None)), "tag.edited");
            ok_json(json!({ "tags": [current] }))
        },
        Err(e) => from_ghost(e),
    }
}

async fn admin_delete_tag(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Editor).await {
        return r;
    }
    let before = match repos::tags::find_by_id(&state.db, &id).await {
        Ok(Some(tag)) => tag,
        _ => return err(StatusCode::NOT_FOUND, "Tag not found", "NotFoundError"),
    };
    match repos::tags::destroy(&state.db, &id).await {
        Ok(()) => {
            crate::webhooks::fire_tag_change(&state, &vuuut_core::models::tag_to_json(&before, None), None, "tag.deleted");
            StatusCode::NO_CONTENT.into_response()
        },
        Err(e) => from_ghost(e),
    }
}

// ---------------------------------------------------------------------------
// users
// ---------------------------------------------------------------------------

async fn admin_browse_users(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_user(&state, &headers).await { Ok(user) => user, Err(r) => return r };
    let own_only = crate::permissions::role(&state, &actor).await.unwrap_or(crate::permissions::Role::Contributor) < crate::permissions::Role::Editor;
    match repos::users::list(&state.db, false).await {
        Ok(users) => {
            let items: Vec<Value> = users
                .iter()
                .filter(|user| !own_only || user.id == actor.id)
                .map(|u| {
                    let mut j = admin_user_json(u);
                    if let Value::Object(m) = &mut j {
                        m.insert("roles".into(), json!([]));
                    }
                    j
                })
                .collect();
            ok_json(json!({ "users": items }))
        }
        Err(e) => from_ghost(e),
    }
}

/// Read one staff user.
///
/// `id` may be the literal `me`, which Ghost resolves to the session's own
/// user — the comments widget's auth frame calls `/users/me/?include=roles`
/// to find out whether the person browsing the site is a moderator, and that
/// is the only way to ask without already knowing the answer.
async fn admin_read_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let actor = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    if id != "me" && id != actor.id && crate::permissions::role(&state, &actor).await.unwrap_or(crate::permissions::Role::Contributor) < crate::permissions::Role::Editor { return crate::permissions::denied(); }
    let found = if id == "me" {
        Some(actor)
    } else {
        repos::users::find_by_id(&state.db, &id).await.ok().flatten()
    };
    let Some(u) = found else {
        return err(StatusCode::NOT_FOUND, "User not found", "NotFoundError");
    };

    let mut json = admin_user_json(&u);
    let wants_roles = params
        .get("include")
        .map(|i| i.split(',').any(|p| p.trim() == "roles"))
        .unwrap_or(false);
    if wants_roles {
        let name = repos::users::role_name(&state.db, &u.id).await.ok().flatten();
        if let Value::Object(m) = &mut json {
            m.insert(
                "roles".into(),
                match name {
                    Some(name) => json!([{ "name": name }]),
                    None => json!([]),
                },
            );
        }
    }
    ok_json(json!({ "users": [json] }))
}

async fn admin_edit_user(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    let actor = match require_user(&state, &headers).await { Ok(user) => user, Err(r) => return r };
    if headers.contains_key(header::AUTHORIZATION) { return crate::permissions::denied(); }
    let id = if id == "me" { actor.id.clone() } else { id };
    let target = match repos::users::find_by_id(&state.db, &id).await {
        Ok(Some(user)) => user, _ => return err(StatusCode::NOT_FOUND, "User not found", "NotFoundError"),
    };
    let user = body.get("users").and_then(|u| u.as_array()).and_then(|a| a.first()).cloned().unwrap_or(body);
    if let Err(r) = crate::permissions::edit_user(&state, &actor, &target, &user).await { return r; }
    let changes = repos::users::UserChanges {
        name: user.get("name").and_then(|v| v.as_str()).map(str::to_string),
        email: user.get("email").and_then(|v| v.as_str()).map(str::to_string),
        password_hash: None,
        bio: user.get("bio").and_then(|v| v.as_str()).map(str::to_string),
        website: user.get("website").and_then(|v| v.as_str()).map(str::to_string),
        location: user.get("location").and_then(|v| v.as_str()).map(str::to_string),
        profile_image: user.get("profile_image").and_then(|v| v.as_str()).map(str::to_string),
        cover_image: user.get("cover_image").and_then(|v| v.as_str()).map(str::to_string),
        status: user.get("status").and_then(|v| v.as_str()).map(str::to_string),
        meta_title: user.get("meta_title").and_then(|v| v.as_str()).map(str::to_string),
        meta_description: user.get("meta_description").and_then(|v| v.as_str()).map(str::to_string),
        twitter: user.get("twitter").and_then(|v| v.as_str()).map(str::to_string),
        facebook: user.get("facebook").and_then(|v| v.as_str()).map(str::to_string),
        threads: user.get("threads").and_then(|v| v.as_str()).map(str::to_string),
        bluesky: user.get("bluesky").and_then(|v| v.as_str()).map(str::to_string),
        mastodon: user.get("mastodon").and_then(|v| v.as_str()).map(str::to_string),
        tiktok: user.get("tiktok").and_then(|v| v.as_str()).map(str::to_string),
        youtube: user.get("youtube").and_then(|v| v.as_str()).map(str::to_string),
        instagram: user.get("instagram").and_then(|v| v.as_str()).map(str::to_string),
        linkedin: user.get("linkedin").and_then(|v| v.as_str()).map(str::to_string),
        slug: user.get("slug").and_then(|v| v.as_str()).map(str::to_string),
        comment_notifications: user.get("comment_notifications").and_then(|v| v.as_bool()),
        free_member_signup_notification: user.get("free_member_signup_notification").and_then(|v| v.as_bool()),
        paid_subscription_started_notification: user.get("paid_subscription_started_notification").and_then(|v| v.as_bool()),
        paid_subscription_canceled_notification: user.get("paid_subscription_canceled_notification").and_then(|v| v.as_bool()),
        mention_notifications: user.get("mention_notifications").and_then(|v| v.as_bool()),
        recommendation_notifications: user.get("recommendation_notifications").and_then(|v| v.as_bool()),
        milestone_notifications: user.get("milestone_notifications").and_then(|v| v.as_bool()),
        donation_notifications: user.get("donation_notifications").and_then(|v| v.as_bool()),
        gift_subscription_notifications: user.get("gift_subscription_notifications").and_then(|v| v.as_bool()),
    };
    match repos::users::update(&state.db, &id, &changes).await {
        Ok(u) => ok_json(json!({ "users": [admin_user_json(&u)] })),
        Err(e) => from_ghost(e),
    }
}

async fn change_password(State(state): State<AppState>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    if headers.contains_key(header::AUTHORIZATION) { return crate::permissions::denied(); }
    let data=body.pointer("/password/0").or_else(||body.get("password")).unwrap_or(&body);
    if data.get("user_id").and_then(Value::as_str).is_some_and(|id|id!=user.id){return crate::permissions::denied()}
    let old = data.get("oldPassword").and_then(Value::as_str).unwrap_or("").to_string();
    let hash = user.password.clone().unwrap_or_default();
    let verified = tokio::task::spawn_blocking(move || bcrypt::verify(old, &hash)).await;
    if !matches!(verified, Ok(Ok(true))) { return crate::permissions::denied(); }
    let pw = data.get("newPassword").and_then(|v| v.as_str()).unwrap_or("");
    if data.get("ne2Password").and_then(Value::as_str).is_some_and(|confirm|confirm!=pw){return err(StatusCode::UNPROCESSABLE_ENTITY,"Passwords do not match","ValidationError")}
    if pw.len() < 10 || pw.len()>72 {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "Password must be at least 10 characters", "ValidationError");
    }
    let pw = pw.to_string();
    let hash = match tokio::task::spawn_blocking(move || bcrypt::hash(&pw, 12)).await {
        Ok(Ok(h)) => h,
        _ => return err(StatusCode::INTERNAL_SERVER_ERROR, "hash failed", "InternalServerError"),
    };
    match repos::users::update(&state.db, &user.id, &repos::users::UserChanges { password_hash: Some(hash), ..Default::default() }).await {
        Ok(_) => (StatusCode::NO_CONTENT, "").into_response(),
        Err(e) => from_ghost(e),
    }
}

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

/// Settings holding a credential, which must never be read back out.
/// Matched by suffix as well as by name so a future `*_api_key` or
/// `*_secret` is covered without having to remember to list it.
pub fn is_secret_setting(key: &str) -> bool {
    vuuut_core::mail_settings::is_secret(key) || key.ends_with("_pass")
        || key.ends_with("_password")
        || key.ends_with("_api_key")
        || key.ends_with("_secret")
        || key.ends_with("_private_key")
        || key.ends_with("_signing_key")
        || key.ends_with("_secret_key")
}

async fn admin_browse_settings(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_user(&state, &headers).await { Ok(user) => user, Err(r) => return r };
    let public_only = crate::permissions::role(&state, &actor).await.unwrap_or(crate::permissions::Role::Contributor) < crate::permissions::Role::Administrator;
    let public = vuuut_render::context::build_site(&state.settings, &state.site_url(), &state.admin_url());
    match repos::settings::all(&state.db).await {
        Ok(all) => {
            let items: Vec<Value> = all
                .iter()
                .filter(|s| !public_only || public.get(&s.key).is_some())
                .map(|s| {
                    // Credentials are write-only over the API too: an admin
                    // token is for administering the site, not for reading
                    // back the SMTP password or Mailgun key it was given.
                    let effective_value = if state.settings.is_locked(&s.key) {
                        state.settings.get(&s.key).unwrap_or_else(|| s.typed_value())
                    } else {
                        s.typed_value()
                    };
                    let value = if is_secret_setting(&s.key) {
                        match effective_value {
                            Value::String(v) if !v.is_empty() => json!(OBFUSCATED),
                            other => other,
                        }
                    } else {
                        effective_value
                    };
                    json!({
                        "id": s.id,
                        "group": s.group,
                        "key": s.key,
                        "value": value,
                        "type": s.value_type,
                        "flags": s.flags,
                        "locked": state.settings.is_locked(&s.key),
                    })
                })
                .collect();
            ok_json(json!({ "settings": items }))
        }
        Err(e) => from_ghost(e),
    }
}

/// The value [`admin_browse_settings`] substitutes for a stored credential.
///
/// It has to be a constant rather than two matching literals, because the
/// edit path's job is to recognise its own redaction coming back.
pub const OBFUSCATED: &str = "••••••••";

async fn admin_edit_settings(State(state): State<AppState>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Administrator).await {
        return r;
    }
    let Some(list) = body.get("settings").and_then(|s| s.as_array()).cloned() else {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "settings[] required", "ValidationError");
    };

    if list.iter().any(|item| item.get("key").and_then(Value::as_str).is_some_and(|key| state.settings.is_locked(key))) {
        return err(StatusCode::FORBIDDEN, "Email delivery is managed by your hosting provider", "NoPermissionError");
    }

    // What the site already knows about, by key. Needed before anything is
    // written, because two of upstream's three refusals below are decided by
    // a setting's group and existence rather than by its new value.
    let known: std::collections::HashMap<String, String> = match repos::settings::all(&state.db).await {
        Ok(all) => all.into_iter().map(|s| (s.key, s.group)).collect(),
        Err(e) => return from_ghost(e),
    };

    // The Connect handshake's second half. Upstream reads this pseudo-setting,
    // derives the `stripe_connect_*` keys from it, and never stores the token
    // itself — it is a one-time bearer of a live secret key, and a settings
    // row is the last place it should end up.
    //
    // Verified here, before any write, because upstream decodes it before it
    // calls `edit` at all: a token that fails its state check means the whole
    // request is refused, not that the rest of the document was saved and the
    // Stripe half silently was not.
    let connect_token = list
        .iter()
        .find(|item| item.get("key").and_then(Value::as_str) == Some("stripe_connect_integration_token"))
        .and_then(|item| item.get("value"))
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty());
    let connect_key = match connect_token {
        Some(token) => match verified_connect_key(&state, &headers, token).await {
            Ok(key) => Some(key),
            Err(response) => return response,
        },
        None => None,
    };

    let mut writes = Vec::new();
    for item in &list {
        let Some(key) = item.get("key").and_then(Value::as_str) else { continue };
        let Some(value) = item.get("value") else { continue };

        // Settings this flow owns are derived, never assigned. Dropping them
        // silently is upstream's behaviour and the right one: Ghost's admin
        // sends the whole settings document back, so refusing the request
        // would make an unrelated save fail.
        if crate::stripe::connect::DERIVED_SETTINGS.contains(&key) {
            continue;
        }

        // A client that read the settings, changed one field and sent them all
        // back is the normal case, and browse redacted every credential on the
        // way out. Writing the redaction back would destroy the Mailgun key,
        // the SMTP password and the session secrets in one request — so the
        // placeholder means "unchanged", exactly as upstream has it.
        if is_secret_setting(key) && value.as_str() == Some(OBFUSCATED) {
            continue;
        }

        let Some(group) = known.get(key) else {
            return err(
                StatusCode::NOT_FOUND,
                &format!("Problem finding setting: {key}"),
                "NotFoundError",
            );
        };

        // Core settings are Ghost's own machinery, not the site's preferences:
        // `db_hash`, the session secrets, the members' email-auth secret. An
        // external request may not touch them — overwriting
        // `members_email_auth_secret` would invalidate every magic link in
        // every inbox at once.
        if group == "core" {
            return err(
                StatusCode::FORBIDDEN,
                "Attempted to access core setting from external request",
                "NoPermissionError",
            );
        }

        // A host may hold a site's public access closed; while it does,
        // neither the private flag nor its password can be moved.
        if state.limits.is_disabled("publicSiteAccess")
            && (key == "password" || (key == "is_private" && value != &json!(true)))
        {
            return err(
                StatusCode::FORBIDDEN,
                "Site visibility and access code cannot be changed.",
                "NoPermissionError",
            );
        }

        writes.push((key.to_string(), value.clone()));
    }

    // The publication language is the default language of a multilingual
    // site; a plain write would drop the old one and relabel its content
    // (see `crate::locales`). It goes last: a client sends the whole settings
    // document back, and its stale `navigation` or `locales_enabled` would
    // otherwise overwrite what the change just moved.
    let (locale, writes): (Vec<_>, Vec<_>) =
        writes.into_iter().partition(|(key, value)| key == "locale" && value.is_string());
    let mut updated = Vec::new();
    for (key, value) in writes {
        if state.settings.set(&state.db, &key, &value).await.is_ok() {
            updated.push(json!({ "key": { "key": key, "value": value } }));
        }
    }
    for (key, value) in locale {
        if crate::locales::change_default(&state, value.as_str().unwrap_or_default()).await.is_ok() {
            updated.push(json!({ "key": { "key": key, "value": value } }));
        }
    }

    if let Some(key) = connect_key {
        if let Err(message) =
            crate::stripe::connect::adopt_keys(&state, &key.secret_key, &key.publishable_key).await
        {
            return err(StatusCode::BAD_REQUEST, &message, "BadRequestError");
        }
        for key in ["stripe_connect_account_id", "stripe_connect_display_name", "stripe_connect_livemode"] {
            updated.push(json!({ "key": { "key": key, "value": state.settings.get_str(key) } }));
        }
    }

    crate::webhooks::fire(&state, "site.changed", json!({}));
    ok_json(json!({ "settings": updated }))
}

/// Check a Connect token against the handshake this session started, and
/// spend the nonce.
///
/// Everything here is local and cheap, which is why it runs before the
/// request writes anything. Adopting the key it returns is the part that
/// talks to Stripe, and that is left to the caller.
///
/// `Err` carries the response to send, so the caller can abandon the request
/// without having to know how any of this failed.
async fn verified_connect_key(
    state: &AppState,
    headers: &HeaderMap,
    token: &str,
) -> Result<crate::stripe::connect::SecureKey, Response> {
    let check = vuuut_db::limits::Check::default();
    if let Err(e) = state.limits.error_if_would_go_over(&state.db, "limitStripeConnect", check).await {
        return Err(from_ghost(e));
    }
    // The nonce is on a session row, so a key-authenticated caller has no
    // handshake to finish. That is not a gap: the state binding is what stops
    // a pasted blob being redeemed by anyone who intercepts it, and a request
    // with no session has nothing to bind to.
    let Some(sid) = session_id_from(headers) else {
        return Err(err(StatusCode::FORBIDDEN, crate::stripe::connect::INCORRECT_STATE, "NoPermissionError"));
    };
    let pending = crate::stripe::connect::pending_state(&state.db, &sid).await.unwrap_or_default();
    let key = crate::stripe::connect::decode_secure_key(token, &pending).map_err(|message| {
        if message == crate::stripe::connect::INCORRECT_STATE {
            err(StatusCode::FORBIDDEN, message, "NoPermissionError")
        } else {
            err(StatusCode::BAD_REQUEST, message, "BadRequestError")
        }
    })?;
    // Single-use, and spent here rather than after the keys are adopted: a
    // blob that got as far as a Stripe call must not stay replayable because
    // that call failed.
    crate::stripe::connect::clear_state(&state.db, &sid).await;
    Ok(key)
}

// ---------------------------------------------------------------------------
// integrations
// ---------------------------------------------------------------------------

async fn require_integration_admin(state: &AppState, headers: &HeaderMap) -> Result<vuuut_core::models::User, Response> {
    let user = require_user(state, headers).await?;
    if headers.contains_key(header::AUTHORIZATION)
        || !matches!(repos::users::role_name(&state.db, &user.id).await.ok().flatten().as_deref(), Some("Owner" | "Administrator"))
    {
        return Err(err(StatusCode::FORBIDDEN, "Only administrators can manage integrations", "NoPermissionError"));
    }
    Ok(user)
}

pub(crate) async fn integration_json(state: &AppState, integration: &vuuut_core::models::Integration) -> Result<Value, vuuut_core::VuuutError> {
    let mut value = serde_json::to_value(integration)?;
    value["api_keys"] = json!(repos::api_keys::find_by_integration(&state.db, &integration.id).await?);
    value["webhooks"] = json!(repos::webhooks::list_for_integration(&state.db, &integration.id).await?
        .iter().map(webhook_json).collect::<Vec<_>>());
    Ok(value)
}

async fn admin_browse_integrations(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(response) = require_integration_admin(&state, &headers).await { return response; }
    let result = async {
        let mut items = Vec::new();
        for item in repos::integrations::list_custom(&state.db).await? {
            let Some(item) = repos::integrations::find_by_id(&state.db, &item.id).await? else { continue };
            items.push(integration_json(&state, &item).await?);
        }
        Ok::<_, vuuut_core::VuuutError>(items)
    }.await;
    match result {
        Ok(items) => ok_json(json!({"integrations": items})),
        Err(error) => from_ghost(error),
    }
}

async fn admin_read_integration(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    if let Err(response) = require_integration_admin(&state, &headers).await { return response; }
    match repos::integrations::find_by_id(&state.db, &id).await {
        Ok(Some(item)) => match integration_json(&state, &item).await {
            Ok(value) => ok_json(json!({"integrations": [value]})),
            Err(error) => from_ghost(error),
        },
        Ok(None) => err(StatusCode::NOT_FOUND, "Integration not found", "NotFoundError"),
        Err(error) => from_ghost(error),
    }
}

async fn admin_add_integration(State(state): State<AppState>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    let user = match require_integration_admin(&state, &headers).await { Ok(user) => user, Err(response) => return response };
    let Some(input) = first_of(&body, "integrations") else { return err(StatusCode::BAD_REQUEST, "No integration was given", "BadRequestError") };
    // Custom integrations are a plan feature on a hosted site.
    if let Err(e) = state
        .limits
        .error_if_would_go_over(&state.db, "customIntegrations", vuuut_db::limits::Check::default())
        .await
    {
        return crate::error_json(&e);
    }
    let name = input.get("name").and_then(Value::as_str).unwrap_or("");
    match repos::integrations::create_custom(&state.db, name, input.get("description").and_then(Value::as_str)).await {
        Ok(item) => {
            if let Some(icon) = input.get("icon_image").and_then(Value::as_str) {
                if let Err(error) = sqlx::query("UPDATE integrations SET icon_image = ? WHERE id = ?").bind(icon).bind(&item.id).execute(&state.db).await {
                    return from_ghost(vuuut_core::VuuutError::Db(error.to_string()));
                }
            }
            let item = match repos::integrations::find_by_id(&state.db, &item.id).await {
                Ok(Some(item)) => item,
                Ok(None) => return err(StatusCode::NOT_FOUND, "Integration not found", "NotFoundError"),
                Err(error) => return from_ghost(error),
            };
            let _ = repos::actions::record(&state.db, "integration", &item.id, &user.id, "added").await;
            match integration_json(&state, &item).await {
                Ok(value) => (StatusCode::CREATED, Json(json!({"integrations": [value]}))).into_response(),
                Err(error) => from_ghost(error),
            }
        }
        Err(error) => from_ghost(error),
    }
}

async fn admin_edit_integration(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    let user = match require_integration_admin(&state, &headers).await { Ok(user) => user, Err(response) => return response };
    let item = match repos::integrations::find_by_id(&state.db, &id).await {
        Ok(Some(item)) if item.integration_type == "custom" => item,
        Ok(_) => return err(StatusCode::NOT_FOUND, "Custom integration not found", "NotFoundError"),
        Err(error) => return from_ghost(error),
    };
    let Some(input) = first_of(&body, "integrations") else { return err(StatusCode::BAD_REQUEST, "No integration was given", "BadRequestError") };
    let name = input.get("name").and_then(Value::as_str).unwrap_or(&item.name);
    let description = input.get("description").map(|v| v.as_str()).unwrap_or(item.description.as_deref());
    if let Err(error) = repos::integrations::update_custom(&state.db, &id, name, description).await { return from_ghost(error); }
    if let Some(icon) = input.get("icon_image") {
        if let Err(error) = sqlx::query("UPDATE integrations SET icon_image = ? WHERE id = ?").bind(icon.as_str()).bind(&id).execute(&state.db).await {
            return from_ghost(vuuut_core::VuuutError::Db(error.to_string()));
        }
    }
    let _ = repos::actions::record(&state.db, "integration", &id, &user.id, "edited").await;
    admin_read_integration(State(state), Path(id), headers).await
}

async fn admin_delete_integration(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let user = match require_integration_admin(&state, &headers).await { Ok(user) => user, Err(response) => return response };
    match repos::integrations::delete_custom(&state.db, &id).await {
        Ok(()) => {
            let _ = repos::actions::record(&state.db, "integration", &id, &user.id, "deleted").await;
            StatusCode::NO_CONTENT.into_response()
        },
        Err(error) => from_ghost(error),
    }
}

async fn site_info(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> Response {
    let _ = params;
    // The Ghost version, not this crate's. SDKs and integrations branch on
    // it to decide which API shape to speak; reporting `1.0.0` told every
    // one of them this was a pre-Ghost-5 site.
    let version = vuuut_core::GHOST_VERSION_SAFE;
    ok_json(json!({
        "site": {
            "title": state.settings.get_str("title").unwrap_or_else(|| vuuut_core::DEFAULT_SITE_TITLE.into()),
            "description": state.settings.get_str("description").unwrap_or_default(),
            "url": state.site_url(),
            "version": version,
        }
    }))
}

// ---------------------------------------------------------------------------
// webhooks — how an integration registers its own triggers
// ---------------------------------------------------------------------------

/// Ghost's webhook response shape, which its SDKs and Zapier parse.
fn webhook_json(w: &vuuut_db::repos::webhooks::Webhook) -> Value {
    json!({
        "id": w.id,
        "event": w.event,
        "target_url": w.target_url,
        "name": w.name,
        "secret": w.secret,
        // Preserve the stored version when editing a webhook.
        "api_version": w.api_version,
        "integration_id": w.integration_id,
        "last_triggered_at": w.last_triggered_at,
        "last_triggered_status": w.last_triggered_status,
        "last_triggered_error": w.last_triggered_error,
        "created_at": w.created_at,
        "updated_at": w.updated_at,
    })
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct WebhookInput {
    event: String,
    target_url: String,
    name: Option<String>,
    secret: Option<String>,
    integration_id: Option<String>,
}

/// Pull the one resource out of Ghost's `{webhooks: [{...}]}` envelope.
fn first_of<'a>(body: &'a Value, key: &str) -> Option<&'a Value> {
    body.get(key).and_then(|v| v.as_array()).and_then(|a| a.first())
}

fn valid_webhook_url(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.host_str().is_some())
}

async fn require_webhook_access(state: &AppState, headers: &HeaderMap, integration: &str) -> Result<(), Response> {
    if let Some(owner) = integration_from_api_key(state, headers).await {
        if owner == integration { return Ok(()); }
        return Err(err(StatusCode::FORBIDDEN, "Cannot modify another integration's webhooks", "NoPermissionError"));
    }
    require_integration_admin(state, headers).await.map(|_| ())
}

/// `POST /webhooks/` — register a listener.
///
/// The integration is taken from the authenticating key when the body does
/// not name one, which is exactly how Zapier calls this: it knows its own
/// token, not the integration id behind it.
async fn admin_add_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = require_user(&state, &headers).await {
        return r;
    }
    let Some(input) = first_of(&body, "webhooks")
        .and_then(|v| serde_json::from_value::<WebhookInput>(v.clone()).ok())
    else {
        return err(StatusCode::BAD_REQUEST, "No webhook was given", "BadRequestError");
    };

    if !crate::webhooks::is_known_event(&input.event) {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            &format!("Unknown webhook event: {}", input.event),
            "ValidationError",
        );
    }
    if !valid_webhook_url(&input.target_url) {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "target_url must be an http or https URL",
            "ValidationError",
        );
    }

    // The integration the webhook belongs to: the one the body named, else
    // the one behind the authenticating key — which is how Zapier calls
    // this, knowing its token but not the integration id behind it.
    let integration_id = match input.integration_id.clone() {
        Some(id) => id,
        None => match integration_from_api_key(&state, &headers).await {
            Some(id) => id,
            None => match default_integration_id(&state).await {
                Some(id) => id,
                None => {
                    return err(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "No integration to attach this webhook to",
                        "ValidationError",
                    )
                }
            },
        },
    };

    if let Err(response) = require_webhook_access(&state, &headers, &integration_id).await { return response; }
    if !matches!(repos::integrations::find_by_id(&state.db, &integration_id).await, Ok(Some(_))) {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "Integration not found", "ValidationError");
    }
    match repos::webhooks::create(
        &state.db,
        &integration_id,
        &input.event,
        &input.target_url,
        input.name.as_deref().unwrap_or(""),
        input.secret.as_deref().unwrap_or(""),
    )
    .await
    {
        Ok(w) => (StatusCode::CREATED, Json(json!({ "webhooks": [webhook_json(&w)] }))).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.message(), "InternalServerError"),
    }
}

/// `PUT /webhooks/{id}` — repoint or rename an existing listener.
async fn admin_edit_webhook(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = require_user(&state, &headers).await {
        return r;
    }
    let Ok(Some(existing)) = repos::webhooks::find(&state.db, &id).await else {
        return err(StatusCode::NOT_FOUND, "Webhook not found", "NotFoundError");
    };
    if let Err(response) = require_webhook_access(&state, &headers, &existing.integration_id).await { return response; }
    let input = first_of(&body, "webhooks").cloned().unwrap_or(Value::Null);
    let take = |key: &str, fallback: &str| -> String {
        input.get(key).and_then(|v| v.as_str()).unwrap_or(fallback).to_string()
    };

    let event = take("event", &existing.event);
    if !crate::webhooks::is_known_event(&event) {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            &format!("Unknown webhook event: {event}"),
            "ValidationError",
        );
    }
    let target_url = take("target_url", &existing.target_url);
    let name = take("name", existing.name.as_deref().unwrap_or(""));
    let secret = take("secret", existing.secret.as_deref().unwrap_or(""));
    if !valid_webhook_url(&target_url) {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "target_url must be an http or https URL", "ValidationError");
    }

    if sqlx::query(
        "UPDATE webhooks SET event = ?, target_url = ?, name = ?, secret = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&event)
    .bind(&target_url)
    .bind(&name)
    .bind(&secret)
    .bind(vuuut_core::dates::now_db())
    .bind(&id)
    .execute(&state.db)
    .await
    .is_err()
    {
        return err(StatusCode::INTERNAL_SERVER_ERROR, "Could not save", "InternalServerError");
    }
    match repos::webhooks::find(&state.db, &id).await {
        Ok(Some(w)) => Json(json!({ "webhooks": [webhook_json(&w)] })).into_response(),
        _ => err(StatusCode::NOT_FOUND, "Webhook not found", "NotFoundError"),
    }
}

/// `DELETE /webhooks/{id}` — how an integration cleans up after itself when
/// a trigger is switched off at the other end.
async fn admin_delete_webhook(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = require_user(&state, &headers).await {
        return r;
    }
    let existing = match repos::webhooks::find(&state.db, &id).await {
        Ok(Some(existing)) => existing,
        _ => return err(StatusCode::NOT_FOUND, "Webhook not found", "NotFoundError"),
    };
    if let Err(response) = require_webhook_access(&state, &headers, &existing.integration_id).await { return response; }
    match repos::webhooks::delete(&state.db, &id).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.message(), "InternalServerError"),
    }
}

/// The integration behind the authenticating Admin API key, if a key was
/// used. Re-verifies the token rather than threading it down from
/// authentication, which keeps this a plain function of the request.
async fn integration_from_api_key(state: &AppState, headers: &HeaderMap) -> Option<String> {
    let header = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let token = crate::apikey_auth::token_from_header(header)?;
    crate::apikey_auth::verify(state, token, "admin").await?.integration_id
}

/// The integration a webhook lands on when nothing names one: the first
/// custom integration, else any. A webhook row must belong to something —
/// the column is a foreign key.
async fn default_integration_id(state: &AppState) -> Option<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM integrations ORDER BY type = 'custom' DESC, created_at LIMIT 1",
    )
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_are_recognised_as_secret() {
        for key in [
            "mail_smtp_pass",
            "mailgun_api_key",
            "members_email_auth_secret",
            "theme_session_secret",
            "members_private_key",
        ] {
            assert!(is_secret_setting(key), "{key} must never be readable back");
        }
    }

    #[test]
    fn ordinary_settings_are_not_masked() {
        // masking these would break the admin UI, which reads them to
        // populate its forms
        for key in ["title", "mail_smtp_host", "mail_smtp_user", "mailgun_domain", "mail_transport"] {
            assert!(!is_secret_setting(key), "{key} is not a credential");
        }
    }

    /// The admin session cookie must not be named what Ghost names its own.
    ///
    /// Cookies are scoped by host and path and **not by port**, so a real
    /// Ghost on `localhost:2368` and this server on `localhost:1971` share
    /// one jar, and both admins sit at `Path=/vuuut`. While they had the same
    /// name, signing into one signed you out of the other — in both
    /// directions. Running the two side by side is the normal case while
    /// porting, so this is pinned rather than left to a code review.
    #[test]
    fn the_admin_session_cookie_does_not_collide_with_a_real_ghost() {
        assert_ne!(SESSION_COOKIE, "ghost-admin-api-session");
        // Ghost prefixes its own cookies with `ghost-`; staying out of that
        // namespace entirely is what keeps this true as Ghost adds more.
        assert!(!SESSION_COOKIE.starts_with("ghost-"), "{SESSION_COOKIE}");
        assert!(!SESSION_COOKIE.is_empty());
    }

    /// What is written is what is read. These were eight separate string
    /// literals across two crates, which is how a cookie gets set under one
    /// name and looked for under another.
    #[test]
    fn the_cookie_that_is_set_is_the_cookie_that_is_read() {
        let mut headers = HeaderMap::new();
        let set = format!("{SESSION_COOKIE}=abc123; Path=/vuuut; HttpOnly; SameSite=Lax");
        // Exactly what a browser sends back for the header above.
        let sent = set.split(';').next().unwrap().to_string();
        headers.insert(header::COOKIE, sent.parse().unwrap());
        assert_eq!(session_id_from(&headers).as_deref(), Some("abc123"));

        // A real Ghost's cookie riding along in the same jar is ignored
        // rather than mistaken for ours.
        let mut shared = HeaderMap::new();
        shared.insert(
            header::COOKIE,
            format!("ghost-admin-api-session=theirs; {SESSION_COOKIE}=ours").parse().unwrap(),
        );
        assert_eq!(session_id_from(&shared).as_deref(), Some("ours"));

        // And with only Ghost's cookie present we are simply signed out,
        // never signed in as whatever their session id happens to be.
        let mut theirs = HeaderMap::new();
        theirs.insert(header::COOKIE, "ghost-admin-api-session=theirs".parse().unwrap());
        assert_eq!(session_id_from(&theirs), None);
    }
}
