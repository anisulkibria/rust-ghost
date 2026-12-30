//! vuuut-api: AppState, auth and the Content + Admin HTTP APIs.
pub mod admin;
pub mod affiliates;
pub mod announcements;
pub mod apikey_auth;
pub mod automations;
pub mod backups;
pub mod booking;
pub mod brute;
pub mod checkout_design;
pub mod click;
pub mod collision;
pub mod comments;
pub mod comments_mail;
pub mod community;
pub mod content;
pub mod crm;
pub mod disk;
pub mod docs;
pub mod ecom;
pub mod ecom_pdf;
pub mod events;
pub mod explore;
pub mod federation;
pub mod firewall;
pub mod folders;
pub mod forms;
pub mod forums;
pub mod identity;
/// Upload-time image optimisation for Settings → Images. Blocking; see the
/// module docs.
pub mod image_optimize;
pub mod images;
pub mod ims;
pub mod integration_permissions;
pub mod jobs;
pub mod jwt;
pub mod lms;
pub mod locales;
pub mod management;
pub mod members;
pub mod mentions;
pub mod net;
pub mod notifications;
pub mod oembed;
pub mod permissions;
pub mod pings;
pub mod platform;
pub mod podcast;
pub mod popups;
pub mod portfolio;
pub mod properties;
pub mod property_feeds;
pub mod site_migration;
pub mod support;
pub mod upcoming;
// Search and Filtering: the built-in search engine and what both engines may
// index. Rules in `vuuut_core::site_search`.
pub mod site_search;
// Advertisement: choosing, placing and counting ads, and
// ads.txt. Rules in `vuuut_core::ads`.
pub mod ads;
// Social media: posting to the accounts the site holds on other platforms.
// Not the social web (`federation`), which makes the site itself an account.
pub mod social_media;
// Caching: the page cache, response headers, timing, CDN purge.
pub mod caching;
// Cookie consent & privacy compliance: the banner, tracker blocking and the
// consent log. Rules in `vuuut_core::cookies`.
pub mod cookies;
/// Newsletter audiences, email events and email analytics.
pub mod newsletters;
/// Hosted checkout for e-commerce orders (Gumroad, Polar).
pub mod payments;
pub mod publishing;
pub mod reset_auth;
pub mod security_settings;
pub mod slack;
pub mod snippets;
pub mod state;
pub mod stats;
pub mod storage;
/// Stripe: Connect, tier prices and machine payments.
pub mod stripe;
pub mod themes;
pub mod tinybird_sync;
pub mod top_pages;
pub mod webhooks;

pub use state::AppState;

/// A [`vuuut_core::VuuutError`] as Ghost's JSON error envelope, at the status
/// the error itself declares.
///
/// Most of Vuuut's handlers build their own error bodies, which is fine
/// when there is one way to fail. The limit checks are different: any create
/// path can refuse for a reason that carries `errorDetails` and a `help` link,
/// and spelling that out at each call site is how the shapes drift apart.
pub fn error_json(e: &vuuut_core::VuuutError) -> axum::response::Response {
    use axum::response::IntoResponse;
    (
        axum::http::StatusCode::from_u16(e.status_code()).unwrap_or(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
        axum::Json(serde_json::json!({ "errors": [e.to_api_json()] })),
    )
        .into_response()
}

/// Version and invalidation headers used by SDKs and reverse proxies.
pub async fn api_headers(request: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let invalidates =
        matches!(*request.method(), axum::http::Method::POST | axum::http::Method::PUT | axum::http::Method::DELETE)
            && request.uri().path().split('/').any(|part| matches!(part, "posts" | "pages" | "tags" | "settings"));
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        "content-version",
        axum::http::HeaderValue::from_str(&format!("v{}", vuuut_core::GHOST_VERSION_SAFE)).expect("valid API version"),
    );
    if invalidates && response.status().is_success() {
        response.headers_mut().insert("x-cache-invalidate", axum::http::HeaderValue::from_static("/*"));
    }
    response
}

pub mod compat;

pub mod apps;
