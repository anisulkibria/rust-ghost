//! `/members/*` — the backend Portal talks to.
//!
//! Ghost mounts this as a separate Express app (`core/server/web/members/`)
//! and Portal is hardcoded to find it at `{siteUrl}/members/api/...`, so the
//! paths here are a contract with the CDN script, not a design choice.
//!
//! Sessions follow Ghost's `members-ssr` scheme, under a name of our own
//! ([`SESSION_COOKIE`], and see its docs for why not Ghost's): a cookie
//! holding the member's `transient_id`, signed with the site's
//! `theme_session_secret`. Nothing in the cookie is secret — the signature is
//! what makes it unforgeable — and because the payload is the transient id
//! rather than the member id, signing out can invalidate every existing
//! session for a member by rotating that one column.
//!
//! What Vuuut does not have is Stripe, so the paid flows
//! (`create-stripe-*`, subscription updates) answer with an explicit error
//! rather than a silent failure. Free membership — signup, signin, account,
//! newsletter preferences, signout — works end to end.

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{delete, get, post, put};
use axum::Router;
use vuuut_core::ids;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

use crate::AppState;
pub mod events;
pub mod password_reset;
mod subscriptions;
mod auth;
mod checkout;
mod gifts;
mod portal;
mod profile;
pub use auth::*;
pub use checkout::*;
pub use gifts::*;
pub(crate) use portal::*;
pub use profile::*;

/// The member session cookie.
///
/// This was `ghost-members-ssr`, Ghost's own name, on the reasoning that
/// matching it let an existing Ghost install's debugging knowledge transfer.
/// That turned out to cost more than it bought: cookies are scoped by host
/// and path and **not by port**, so a real Ghost on `localhost:2368` and this
/// server on `localhost:1971` are one jar, and signing in as a member on
/// either site evicted the other's session. The admin cookie had the same
/// collision — see [`crate::admin::SESSION_COOKIE`], which carries the full
/// explanation.
///
/// Portal never reads this (it is `httpOnly`), so the name is ours to choose.
const SESSION_COOKIE: &str = "vuuut-members-ssr";
/// Ghost's `cookieMaxAge` default: 184 days.
const SESSION_MAX_AGE: i64 = 184 * 24 * 60 * 60;
/// Ghost's integrity token lifetime (`tokenDuration`), 5 minutes.
const INTEGRITY_TOKEN_MS: i64 = 5 * 60 * 1000;
/// Magic links expire after 24h, as in Ghost's `single-use-token-provider`.
const MAGIC_TOKEN_VALIDITY_SECS: i64 = 24 * 60 * 60;

/// Paths are absolute rather than relative-plus-`nest`, because a nested
/// router's own `/` route loses to the frontend's `/{*path}` catch-all and the
/// magic-link landing at `/members/` would 404.
pub fn members_router() -> Router<AppState> {
    Router::new()
        // The magic-link landing. Ghost applies this to every /members route
        // via middleware; the link itself always points at `/members/`.
        .route("/members/", get(magic_link_landing))
        .route("/members", get(magic_link_landing))
        .route("/members/api/site", get(read_site))
        .route("/members/api/site/", get(read_site))
        .route("/members/api/announcement", get(read_announcement))
        .route("/members/api/announcement/", get(read_announcement))
        .route("/members/api/integrity-token", get(integrity_token))
        .route("/members/api/integrity-token/", get(integrity_token))
        .route("/members/api/offers/{id}", get(read_offer))
        .route("/members/api/offers/{id}/", get(read_offer))
        // Gift redemption, keyed by the token in `/#/portal/gift/redeem/{t}`.
        // Both halves are mounted at the same path, like Ghost's members app.
        .route(
            "/members/api/gifts/{token}/redeem",
            get(gift_get_redeemable).post(gift_redeem),
        )
        .route(
            "/members/api/gifts/{token}/redeem/",
            get(gift_get_redeemable).post(gift_redeem),
        )
        .route("/members/api/member/metafields", get(get_metafields).put(put_metafields))
        .route("/members/api/member/metafields/", get(get_metafields).put(put_metafields))
        .route("/members/api/verify-otc", post(verify_otc))
        .route("/members/api/verify-otc/", post(verify_otc))
        .route("/members/api/send-magic-link", post(send_magic_link))
        .route("/members/api/send-magic-link/", post(send_magic_link))
        .route("/members/api/session", get(get_identity).delete(delete_session))
        .route("/members/api/session/", get(get_identity).delete(delete_session))
        // `member/newsletters` must be declared before `member` so the more
        // specific path wins.
        .route("/members/api/member/newsletters", get(get_member_newsletters).put(put_member_newsletters))
        .route("/members/api/member/newsletters/", get(get_member_newsletters).put(put_member_newsletters))
        .route("/members/api/member/suppression", delete(delete_suppression))
        .route("/members/api/member/suppression/", delete(delete_suppression))
        // The retention offers Portal shows a paid member on
        // `#/portal/account/plans` when they move to cancel. Declared before
        // the bare `member` route, like `member/newsletters` above.
        .route("/members/api/member/offers", get(get_member_offers))
        .route("/members/api/member/offers/", get(get_member_offers))
        .route("/members/api/member", get(get_member).put(update_member))
        .route("/members/api/member/", get(get_member).put(update_member))
        // Audience feedback, from the `#/feedback/{post}/{score}` buttons in a
        // newsletter. Authenticated by session or by the signed `uuid`+`key`
        // pair in the link, since it is followed from an email client.
        .route("/members/api/feedback", post(add_feedback))
        .route("/members/api/feedback/", post(add_feedback))
        // `#/portal/recommendations` reports what a visitor did with a
        // recommendation through `navigator.sendBeacon`, which cannot read a
        // response — so these answer 204 and never make the caller wait.
        .route("/members/api/recommendations/{id}/clicked", post(recommendation_clicked))
        .route("/members/api/recommendations/{id}/clicked/", post(recommendation_clicked))
        .route("/members/api/recommendations/{id}/subscribed", post(recommendation_subscribed))
        .route("/members/api/recommendations/{id}/subscribed/", post(recommendation_subscribed))
        // Paid flows need Stripe, which Vuuut has no credentials for.
        .route("/members/api/create-stripe-checkout-session", post(create_checkout_session))
        .route("/members/api/create-stripe-checkout-session/", post(create_checkout_session))
        .route("/members/api/create-stripe-update-session", post(create_billing_portal))
        .route("/members/api/create-stripe-update-session/", post(create_billing_portal))
        .route("/members/api/create-stripe-billing-portal-session", post(create_billing_portal))
        .route("/members/api/create-stripe-billing-portal-session/", post(create_billing_portal))
        // Stripe posts subscription changes here. Not under /api/ because
        // Ghost mounts it at /members/webhooks/stripe.
        .route("/members/webhooks/stripe", post(stripe_webhook))
        .route("/members/webhooks/stripe/", post(stripe_webhook))
        .route("/members/api/subscriptions/{id}", put(subscriptions::update))
        .route("/members/api/subscriptions/{id}/", put(subscriptions::update))
        .route("/members/api/subscriptions/{id}/apply-offer", post(subscriptions::apply_offer))
        .route("/members/api/subscriptions/{id}/apply-offer/", post(subscriptions::apply_offer))
}

// ---------------------------------------------------------------------------
// responses
// ---------------------------------------------------------------------------

/// Members endpoints must never be cached — Ghost sets `private` on the whole
/// app, since every response is scoped to one visitor's session.
fn private_json(status: StatusCode, body: Value) -> Response {
    (status, [(header::CACHE_CONTROL, "private, no-cache, no-store")], axum::Json(body)).into_response()
}

fn private_text(status: StatusCode, body: String) -> Response {
    (status, [(header::CACHE_CONTROL, "private, no-cache, no-store")], body).into_response()
}

/// Ghost's JSON error envelope. Portal parses `errors[0].message` and shows it
/// verbatim in the modal, so these strings are visitor-facing.
fn api_error(status: StatusCode, message: &str, error_type: &str) -> Response {
    private_json(
        status,
        json!({ "errors": [{ "message": message, "type": error_type, "errorType": error_type }] }),
    )
}

fn no_content() -> Response {
    (StatusCode::NO_CONTENT, [(header::CACHE_CONTROL, "private, no-cache, no-store")]).into_response()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_matches_known_vector() {
        // RFC 4231 test case 2, so the hand-rolled HMAC is pinned to the spec
        // rather than to itself.
        assert_eq!(
            hmac_sha256_hex("Jefe", "what do ya want for nothing?"),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn signed_cookies_reject_tampering() {
        let sig = hmac_sha256_hex("secret", "transient-abc");
        assert!(secure_eq(&sig, &hmac_sha256_hex("secret", "transient-abc")));
        // a different member id must not validate under the same signature
        assert!(!secure_eq(&sig, &hmac_sha256_hex("secret", "transient-abd")));
        // nor the same id under a different site secret
        assert!(!secure_eq(&sig, &hmac_sha256_hex("other", "transient-abc")));
    }

    #[test]
    fn secure_eq_is_length_safe() {
        assert!(!secure_eq("abc", "abcd"));
        assert!(secure_eq("", ""));
    }

    #[test]
    fn base64url_is_unpadded_and_url_safe() {
        assert_eq!(base64_url_nopad::encode(b"ab"), "YWI");
        assert_eq!(base64_url_nopad::encode(b"abc"), "YWJj");
        assert_eq!(base64_url_nopad::encode(b"a"), "YQ");
        assert!(!base64_url_nopad::encode(&[251, 255, 190]).contains('+'));
    }
    // --- gifts -------------------------------------------------------------

    #[test]
    fn gift_durations_resolve_from_ghosts_catalogue() {
        // explicit durations
        assert_eq!(resolve_gift_duration(Some(1), None).unwrap().1, "month");
        assert_eq!(resolve_gift_duration(Some(3), None).unwrap().1, "month");
        assert_eq!(resolve_gift_duration(Some(6), None).unwrap().1, "month");
        assert_eq!(resolve_gift_duration(Some(12), None).unwrap().1, "year");
        // a year is billed once, a multi-month gift once per month
        assert_eq!(resolve_gift_duration(Some(12), None).unwrap().2, 1);
        assert_eq!(resolve_gift_duration(Some(3), None).unwrap().2, 3);
        // cadence must agree with the duration
        assert!(resolve_gift_duration(Some(12), Some("month")).is_err());
        assert!(resolve_gift_duration(Some(3), Some("year")).is_err());
        assert!(resolve_gift_duration(Some(3), Some("month")).is_ok());
        // off-catalogue durations are refused
        assert!(resolve_gift_duration(Some(5), None).is_err());
        // the legacy cadence-only shape still resolves
        assert_eq!(resolve_gift_duration(None, Some("year")).unwrap().0, 12);
        assert_eq!(resolve_gift_duration(None, Some("month")).unwrap().0, 1);
    }

    #[test]
    fn gift_tokens_are_twelve_url_safe_characters() {
        let token = gift_token();
        assert_eq!(token.len(), 12);
        assert!(token.bytes().all(|b| b.is_ascii_alphanumeric()));
        // off the CSPRNG, not a counter: two in a row differ
        assert_ne!(token, gift_token());
    }

    #[test]
    fn query_params_go_before_the_hash_fragment() {
        // Portal's success URLs are hash routes; params appended after the
        // hash would never reach the success screen.
        assert_eq!(
            add_query_params("https://x.test/#/portal/", &[("a", "1".into())]),
            "https://x.test/?a=1#/portal/"
        );
        assert_eq!(
            add_query_params("https://x.test/?b=2#/portal/gift", &[("a", "1 b".into())]),
            "https://x.test/?b=2&a=1%20b#/portal/gift"
        );
        assert_eq!(
            add_query_params("https://x.test/gift", &[("a", "1".into())]),
            "https://x.test/gift?a=1"
        );
    }

    #[test]
    fn gift_duration_labels_read_like_ghosts_i18n() {
        assert_eq!(gift_duration_label(1), "1 month");
        assert_eq!(gift_duration_label(3), "3 months");
        assert_eq!(gift_duration_label(6), "6 months");
        assert_eq!(gift_duration_label(12), "1 year");
    }

    #[test]
    fn gifts_round_trip_through_the_tokens_row() {
        let gift = Gift {
            gift: true,
            token: "AbC123dEf456".into(),
            tier_id: "tier1".into(),
            tier_name: "Supporter".into(),
            cadence: "month".into(),
            duration: 3,
            total_months: 3,
            currency: "usd".into(),
            amount: 1500,
            buyer_email: "buyer@test".into(),
            delivery: "link".into(),
            delivery_at: None,
            status: "payment_pending".into(),
            ..Default::default()
        };
        let json = serde_json::to_string(&gift).unwrap();
        let back: Gift = serde_json::from_str(&json).unwrap();
        assert_eq!(back.token, gift.token);
        assert_eq!(back.total_months, 3);
    }

    #[test]
    fn unredeemable_gifts_get_ghosts_visitor_messages() {
        let pending = Gift { status: "payment_pending".into(), ..Default::default() };
        let (code, message, _) = check_redeemable(&pending, None).unwrap_err();
        assert_eq!(code, StatusCode::NOT_FOUND);
        assert_eq!(message, "This gift does not exist.");

        let redeemed = Gift { status: "redeemed".into(), ..Default::default() };
        let (code, message, _) = check_redeemable(&redeemed, None).unwrap_err();
        assert_eq!(code, StatusCode::BAD_REQUEST);
        assert_eq!(message, "This gift has already been redeemed.");

        // a paid member cannot take a gift — Ghost keeps gifts for free
        // members and new signups
        let fresh = Gift {
            status: "paid".into(),
            purchased_at: Some(now_rfc3339()),
            ..Default::default()
        };
        let (code, message, _) = check_redeemable(&fresh, Some("paid")).unwrap_err();
        assert_eq!(code, StatusCode::BAD_REQUEST);
        assert_eq!(message, "You already have an active subscription.");
        // the same gift is fine for a signed-out visitor
        assert!(check_redeemable(&fresh, None).is_ok());
    }

}

pub(crate) async fn subscriptions_for(state:&AppState,id:&str)->Vec<Value>{subscriptions::list(state,id).await}

// ---------------------------------------------------------------------------
// Tools → E-commerce: buyers of digital products become members
// ---------------------------------------------------------------------------

/// The member for a buyer's email, created through the same path a signup
/// takes (default newsletters, automations, `member.added` webhooks) when
/// there is none. `(member id, whether it was created now)`.
pub async fn ensure_member_for_purchase(state: &AppState, email: &str, name: Option<&str>) -> Option<(String, bool)> {
    let email = email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return None;
    }
    if let Some(m) = member_by_email(state, &email).await {
        return Some((m.id, false));
    }
    let attribution = crate::members::events::Attribution {
        url: Some(format!("{}/shop/", state.site_url())),
        kind: Some("url".into()),
        referrer_medium: Some("shop".into()),
        ..Default::default()
    };
    create_member(state, &email, name.filter(|n| !n.trim().is_empty()), &Value::Null, &attribution).await.map(|m| (m.id, true))
}

/// A single-use, 24-hour magic link for `email` that signs in (or signs up)
/// and lands on `redirect_path` of this site.
pub async fn magic_link_for(state: &AppState, email: &str, action: &str, redirect_path: &str) -> Option<String> {
    let token = ids::random_hex(32);
    let now = now_rfc3339();
    let data = json!({ "email": email.trim().to_lowercase(), "action": action, "redirect": redirect_path });
    sqlx::query(
        "INSERT INTO tokens (id, token, uuid, data, created_at, updated_at, used_count, otc_used_count) VALUES (?, ?, ?, ?, ?, ?, 0, 0)",
    )
    .bind(ids::new_id())
    .bind(&token)
    .bind(ids::uuid_v4())
    .bind(data.to_string())
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    .ok()?;
    // The site URL already carries any subdirectory; the landing only follows
    // a redirect that starts with it.
    let target = format!("{}{}", state.site_url(), redirect_path);
    Some(format!(
        "{}/members/?token={token}&action={action}&r={}",
        state.site_url(),
        percent_encoding::utf8_percent_encode(&target, percent_encoding::NON_ALPHANUMERIC)
    ))
}

/// The site's regular signup email ("complete your signup"), carrying `link`.
pub async fn send_signup_email(state: &AppState, email: &str, link: &str) -> vuuut_core::Result<()> {
    send_magic_link_email(state, email, "signup", link, None).await
}

/// The site's regular sign-in email, carrying `link`.
pub async fn send_signin_email(state: &AppState, email: &str, link: &str) -> vuuut_core::Result<()> {
    send_magic_link_email(state, email, "signin", link, None).await
}

/// Refuse a state-changing members-API request that carries the member's
/// session cookie but was sent from another origin — the member-side twin of
/// [`crate::admin::same_origin_guard`]. Without it, a page on any other
/// tenant of a shared parent domain (same-site, so the `SameSite=Lax` cookie
/// still goes) could change a member's email or cancel their subscription.
///
/// Signing in is exempt: `send-magic-link` and `verify-otc` do not act on an
/// existing session, and an embedded signup form legitimately posts them
/// from elsewhere (Settings → Security decides whether it may).
pub async fn member_same_origin_guard(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    use axum::http::Method;
    let path = req.uri().path();
    let signing_in = path.contains("/send-magic-link") || path.contains("/verify-otc");
    let unsafe_method = !matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    let riding_session = req
        .headers()
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .any(|c| c.trim().split_once('=').is_some_and(|(k, v)| k == SESSION_COOKIE && !v.is_empty()));
    if unsafe_method && riding_session && !signing_in && !crate::forms::same_origin(req.headers(), &state.site_url()) {
        tracing::warn!("refused a cross-origin {} {} carrying a member session", req.method(), path);
        return api_error(StatusCode::FORBIDDEN, "This request did not come from this site.", "NoPermissionError");
    }
    next.run(req).await
}
