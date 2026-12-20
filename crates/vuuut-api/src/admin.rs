//! Admin API (`/vuuut/api/admin/*`) — setup flow, session auth, CRUD.
pub mod comments;
mod integrations;
pub mod members;
mod posts;
pub mod rest;
mod session;
mod settings;
pub(crate) use integrations::*;
pub(crate) use posts::*;
pub use session::*;
pub use settings::*;

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use vuuut_db::repos;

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
        .route(
            "/integrations/{id}",
            get(admin_read_integration).put(admin_edit_integration).delete(admin_delete_integration),
        )
        .route(
            "/integrations/{id}/",
            get(admin_read_integration).put(admin_edit_integration).delete(admin_delete_integration),
        )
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
    (status, Json(json!({ "errors": [{ "message": message, "errorType": error_type, "code": code }] }))).into_response()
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
        shared
            .insert(header::COOKIE, format!("ghost-admin-api-session=theirs; {SESSION_COOKIE}=ours").parse().unwrap());
        assert_eq!(session_id_from(&shared).as_deref(), Some("ours"));

        // And with only Ghost's cookie present we are simply signed out,
        // never signed in as whatever their session id happens to be.
        let mut theirs = HeaderMap::new();
        theirs.insert(header::COOKIE, "ghost-admin-api-session=theirs".parse().unwrap());
        assert_eq!(session_id_from(&theirs), None);
    }
}
