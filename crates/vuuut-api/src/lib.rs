//! vuuut-api: AppState, auth and the Content + Admin HTTP APIs.
pub mod admin;
pub mod announce;
pub mod admin_members;
pub mod admin_rest;
pub mod apikey_auth;
pub mod admin_comments;
pub mod automations;
pub mod automation_designs;
pub mod automations_engine;
pub mod backups;
pub mod site_migration;
pub mod brute;
pub mod collision;
pub mod comments;
pub mod checkout_design;
pub mod comments_mail;
pub mod content;
pub mod identity;
pub mod click;
pub mod integration_permissions;
pub mod images;
/// Upload-time image optimisation for Settings → Images. Blocking; see the
/// module docs.
pub mod image_optimize;
pub mod jwt;
pub mod locales;
pub mod announcements;
pub mod explore;
pub mod federation;
pub mod firewall;
pub mod ecom;
pub mod ecom_pdf;
pub mod lms;
pub mod booking;
pub mod events;
pub mod community;
pub mod forums;
pub mod ims;
pub mod jobs;
pub mod affiliates;
pub mod support;
pub mod crm;
pub mod podcast;
pub mod portfolio;
pub mod properties;
pub mod properties_idx;
pub mod payments;
pub mod forms;
pub mod member_events;
pub mod members;
pub mod mentions;
pub mod management;
pub mod machine_payments;
pub mod newsletter_events;
pub mod newsletter_audience;
pub mod notifications;
pub mod oembed;
pub mod permissions;
pub mod popups;
// Search and Filtering: the built-in search engine and what both engines may
// index. Rules in `vuuut_core::site_search`.
pub mod site_search;
// Advertisement: choosing, placing and counting ads, and
// ads.txt. Rules in `vuuut_core::ads`.
pub mod ads;
// Social media: posting to the accounts the site holds on other platforms.
// Not the social web (`federation`), which makes the site itself an account.
pub mod social_media;
// Caching & Performance: the page cache, response headers, timing, CDN purge.
pub mod caching;
// Cookie consent & privacy compliance: the banner, tracker blocking and the
// consent log. Rules in `vuuut_core::cookies`.
pub mod cookies;
pub mod publishing;
pub mod reset_auth;
pub mod password_reset;
pub mod security_settings;
pub mod slack;
pub mod snippets;
pub mod stripe_connect;
pub mod stripe_tiers;
pub mod state;
pub mod stats;
pub mod storage;
pub mod themes;
pub mod tinybird_sync;
pub mod webhooks;

pub use state::AppState;

/// A [`vuuut_core::GhostError`] as Ghost's JSON error envelope, at the status
/// the error itself declares.
///
/// Most of this port's handlers build their own error bodies, which is fine
/// when there is one way to fail. The limit checks are different: any create
/// path can refuse for a reason that carries `errorDetails` and a `help` link,
/// and spelling that out at each call site is how the shapes drift apart.
pub fn error_json(e: &vuuut_core::GhostError) -> axum::response::Response {
    use axum::response::IntoResponse;
    (
        axum::http::StatusCode::from_u16(e.status_code())
            .unwrap_or(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
        axum::Json(serde_json::json!({ "errors": [e.to_api_json()] })),
    )
        .into_response()
}

/// Version and invalidation headers used by SDKs and reverse proxies.
pub async fn api_headers(request: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let invalidates = matches!(*request.method(), axum::http::Method::POST | axum::http::Method::PUT | axum::http::Method::DELETE)
        && request.uri().path().split('/').any(|part| matches!(part, "posts" | "pages" | "tags" | "settings"));
    let mut response = next.run(request).await;
    response.headers_mut().insert("content-version", axum::http::HeaderValue::from_str(&format!("v{}", vuuut_core::GHOST_VERSION_SAFE)).expect("valid API version"));
    if invalidates && response.status().is_success() {
        response.headers_mut().insert("x-cache-invalidate", axum::http::HeaderValue::from_static("/*"));
    }
    response
}

pub mod compat;

pub mod automation_tracking;

pub mod automated_emails;

pub mod email_analytics;

pub mod apps;
