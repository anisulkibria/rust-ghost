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

// ---------------------------------------------------------------------------
// Stripe: checkout, billing portal and the webhook that settles them
// ---------------------------------------------------------------------------

fn stripe_cfg(state: &AppState) -> Option<vuuut_payments::StripeConfig> {
    vuuut_payments::StripeConfig::from_settings(&state.settings)
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct CheckoutRequest {
    #[serde(rename = "priceId")]
    price_id: Option<String>,
    #[serde(rename = "tierId")]
    tier_id: Option<String>,
    cadence: Option<String>,
    identity: Option<String>,
    email: Option<String>,
    /// Portal's name for the buyer's address; same field as `email` under
    /// the name Ghost's controller reads (`req.body.customerEmail`).
    #[serde(rename = "customerEmail")]
    customer_email: Option<String>,
    #[serde(rename = "successUrl")]
    success_url: Option<String>,
    #[serde(rename = "cancelUrl")]
    cancel_url: Option<String>,
    metadata: Option<Value>,
    /// The pages Portal saw this visitor on, newest last — the same field it
    /// sends with a magic link, and what a paid signup is attributed from.
    #[serde(rename = "urlHistory")]
    url_history: Option<Value>,
    /// Portal sends the offer's id when a visitor arrives on an offer URL.
    #[serde(rename = "offerId")]
    offer_id: Option<String>,
    /// Which flow this is. Ghost's controller names it the same way and
    /// defaults to a subscription when the field is absent.
    #[serde(rename = "type")]
    kind: Option<String>,
    // --- gift purchase fields (Portal's `#/portal/gift` screen) ---
    /// Total months of access: 1, 3, 6 or 12 (a year).
    duration: Option<u32>,
    #[serde(rename = "deliveryMethod")]
    delivery_method: Option<String>,
    #[serde(rename = "deliveryDate")]
    delivery_date: Option<String>,
    #[serde(rename = "recipientEmail")]
    recipient_email: Option<String>,
    #[serde(rename = "recipientName")]
    recipient_name: Option<String>,
    #[serde(rename = "buyerName")]
    buyer_name: Option<String>,
    #[serde(rename = "personalMessage")]
    personal_message: Option<String>,
    /// A note the donor typed into Portal's tips screen; it becomes the
    /// label on Stripe's "personal note" field.
    #[serde(rename = "personalNote")]
    personal_note: Option<String>,
}

/// Start a paid signup. Portal posts the tier and cadence it wants and
/// expects a URL to send the visitor to.
async fn create_checkout_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::Json(req): axum::Json<CheckoutRequest>,
) -> Response {
    match req.kind.as_deref() {
        // One-time flows. Ghost's controller dispatches on the same field;
        // the default when nothing is said is a subscription.
        Some("gift") => return gift_checkout(&state, &headers, &req).await,
        Some("donation") => return donation_checkout(&state, &headers, &req).await,
        Some("subscription") | None | Some("") => {}
        Some(other) => {
            return api_error(
                StatusCode::BAD_REQUEST,
                &format!("Unsupported checkout type \"{other}\"."),
                "BadRequestError",
            );
        }
    }
    let Some(cfg) = stripe_cfg(&state) else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "This site is not accepting payments at the moment.",
            "BadRequestError",
        );
    };

    // Resolve a real configured tier before talking to Stripe. Portal sends
    // a tier id and cadence, including on sites connected before prices existed.
    let yearly = match req.cadence.as_deref() {
        None | Some("month" | "monthly") => false,
        Some("year" | "yearly") => true,
        _ => return api_error(StatusCode::BAD_REQUEST, "Unknown billing cadence.", "BadRequestError"),
    };
    type Tier = (String, String, Option<String>, Option<i64>, Option<i64>, Option<String>, Option<String>, i64);
    let columns = "id, name, currency, monthly_price, yearly_price, monthly_price_id, yearly_price_id, trial_days";
    let mut query = format!("SELECT {columns} FROM products WHERE type = 'paid' AND active = 1 AND visibility = 'public'");
    let selector = if let Some(tier) = &req.tier_id {
        query.push_str(" AND id = ?");
        Some(tier.as_str())
    } else if let Some(price) = &req.price_id {
        query.push_str(" AND (monthly_price_id = ? OR yearly_price_id = ?)");
        Some(price.as_str())
    } else { None };
    query.push_str(" ORDER BY created_at LIMIT 1");
    let mut sql = sqlx::query_as::<_, Tier>(&query);
    if let Some(selector) = selector {
        sql = sql.bind(selector);
        if req.tier_id.is_none() { sql = sql.bind(selector); }
    }
    let tier = match sql.fetch_optional(&state.db).await {
        Ok(Some(tier)) => tier,
        Ok(None) => return api_error(StatusCode::BAD_REQUEST, "That plan is not available for purchase.", "BadRequestError"),
        Err(error) => {
            tracing::error!("members: could not resolve checkout tier: {error}");
            return api_error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load the selected plan.", "InternalServerError");
        }
    };
    let yearly = if req.tier_id.is_none() && req.price_id.is_some() {
        req.price_id.as_deref() == tier.6.as_deref()
    } else { yearly };
    let amount = if yearly { tier.4 } else { tier.3 };
    if !amount.is_some_and(|amount| amount > 0) {
        return api_error(StatusCode::BAD_REQUEST, "That billing option is not available for purchase.", "BadRequestError");
    }
    let mut price_id = if yearly { tier.6.clone() } else { tier.5.clone() };
    if price_id.as_deref().is_none_or(str::is_empty) {
        if let Err(error) = crate::stripe::tiers::sync_tier(&state, &cfg, &tier.0, &tier.1,
            tier.2.as_deref().unwrap_or("usd"), tier.3, tier.4).await {
            tracing::error!("stripe: tier price setup failed: {}", error.message());
            return api_error(StatusCode::BAD_REQUEST, "This site is not accepting payments at the moment.", "BadRequestError");
        }
        let column = if yearly { "yearly_price_id" } else { "monthly_price_id" };
        price_id = sqlx::query_scalar::<_, Option<String>>(&format!("SELECT {column} FROM products WHERE id = ?"))
            .bind(&tier.0).fetch_one(&state.db).await.ok().flatten();
    }
    let Some(price_id) = price_id.filter(|price| price.starts_with("price_")) else {
        return api_error(StatusCode::BAD_REQUEST, "That plan is not available for purchase yet.", "BadRequestError");
    };

    // An existing session identifies the buyer; otherwise Portal supplies the
    // email typed into the signup form.
    let member = current_member(&state, &headers).await;
    let email = member
        .as_ref()
        .map(|m| m.email.clone())
        .or_else(|| req.email.clone().filter(|e| !e.is_empty()).or_else(|| req.customer_email.clone()))
        .unwrap_or_default();
    let uuid = member.as_ref().map(|m| m.uuid.clone()).unwrap_or_default();

    let site_url = state.site_url();
    let success = req
        .success_url
        .clone()
        .filter(|u| u.starts_with(&site_url))
        .unwrap_or_else(|| format!("{site_url}/?action=signup&success=true&stripe=success"));
    let cancel = req
        .cancel_url
        .clone()
        .filter(|u| u.starts_with(&site_url))
        .unwrap_or_else(|| format!("{site_url}/?stripe=cancelled"));

    let trial = tier.7;
    let _ = &req.identity;
    let _ = &req.metadata;

    // An offer, if the visitor came in on one. Only an active offer for the
    // tier being bought applies — a code for another tier must not quietly
    // discount this one.
    let offer = match req.offer_id.as_deref().filter(|o| !o.is_empty()) {
        Some(id) => match vuuut_db::repos::offers::find_by_id(&state.db, id).await.ok().flatten() {
            Some(o) if o.active => Some(o),
            _ => None,
        },
        None => None,
    };
    let offer = offer.filter(|offer| offer.product_id == tier.0);
    let checkout_offer = offer.as_ref().map(|o| vuuut_payments::CheckoutOffer {
        offer_id: &o.id,
        coupon_id: o.stripe_coupon_id.as_deref(),
        trial_days: (o.discount_type.as_deref() == Some("trial"))
            .then(|| o.discount_amount.unwrap_or(0).max(0) as u32),
    });

    match vuuut_payments::create_checkout_session(
        &cfg,
        &price_id,
        Some(&email),
        &success,
        &cancel,
        &uuid,
        trial.max(0) as u32,
        checkout_offer.as_ref(),
        compact_url_history(req.url_history.as_ref()).as_deref(),
    )
    .await
    {
        Ok(url) => {
            let _ = state.settings.set(&state.db, "stripe_checkout_setup_error", &json!("")).await;
            private_json(StatusCode::OK, json!({ "url": url }))
        },
        Err(e) => {
            tracing::error!("stripe: checkout session failed: {}", e.message());
            let detail = if e.message().contains("account or business name") {
                "Stripe requires an account or business name. Set it in your Stripe dashboard's business details, then retry checkout."
            } else {
                "Stripe could not open checkout. Check the server log for its error and confirm your account setup is complete."
            };
            let _ = state.settings.set(&state.db, "stripe_checkout_setup_error", &json!(detail)).await;
            // Portal translates a fixed set of API messages and otherwise
            // replaces them with its generic signup failure.
            api_error(StatusCode::BAD_REQUEST, "This site is not accepting payments at the moment.", "BadRequestError")
        }
    }
}

/// Open Stripe's billing portal so a member can change or cancel their plan.
async fn create_billing_portal(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(cfg) = stripe_cfg(&state) else {
        return api_error(StatusCode::BAD_REQUEST, "Payments are not set up on this site.", "BadRequestError");
    };
    let Some(member) = current_member(&state, &headers).await else {
        return api_error(StatusCode::UNAUTHORIZED, "You must be signed in.", "UnauthorizedError");
    };
    let customer: Option<String> =
        sqlx::query_scalar("SELECT customer_id FROM members_stripe_customers WHERE member_id = ? LIMIT 1")
            .bind(&member.id)
            .fetch_optional(&state.db)
            .await
            .ok()
            .flatten();
    let Some(customer) = customer else {
        return api_error(StatusCode::BAD_REQUEST, "You do not have a billing account yet.", "BadRequestError");
    };
    match vuuut_payments::create_billing_portal_session(&cfg, &customer, &state.site_url()).await {
        Ok(url) => private_json(StatusCode::OK, json!({ "url": url })),
        Err(e) => api_error(StatusCode::BAD_REQUEST, &e.message(), "BadRequestError"),
    }
}

// ---------------------------------------------------------------------------
// gifts — the `/#/portal/gift` flow
// ---------------------------------------------------------------------------

/// Ghost's gift catalogue (`gift-checkout-offer.ts`), which Portal's own
/// picker mirrors: a duration is *total months*, and 12 is sold as a year.
/// (total months, cadence, billing duration, price multiplier)
const GIFT_DURATIONS: &[(u32, &str, u32, u32)] = &[
    (1, "month", 1, 1),
    (3, "month", 3, 3),
    (6, "month", 6, 6),
    (12, "year", 1, 1),
];

/// Resolve what a gift costs: the catalogue entry for the asked duration,
/// checked against the cadence when one was given.
fn resolve_gift_duration(
    duration: Option<u32>,
    cadence: Option<&str>,
) -> Result<&'static (u32, &'static str, u32, u32), String> {
    let total = match duration {
        Some(d) => d,
        // A cadence with no duration is the pre-duration Portal request
        // shape, which Ghost still honours with the shortest matching gift.
        None => match cadence {
            Some("month") => 1,
            Some("year") | Some("yearly") => 12,
            _ => return Err("Expected a supported gift duration or legacy cadence".into()),
        },
    };
    let entry = GIFT_DURATIONS
        .iter()
        .find(|(months, _, _, _)| *months == total)
        .ok_or_else(|| format!("Unsupported gift duration \"{total}\""))?;
    if let Some(c) = cadence.filter(|c| *c == "month" || *c == "year" || *c == "yearly") {
        let c = if c == "yearly" { "year" } else { c };
        if c != entry.1 {
            return Err(format!("Gift duration \"{total}\" conflicts with cadence \"{c}\""));
        }
    }
    Ok(entry)
}

/// A paid tier as a gift needs to see it: its prices and its public face.
struct GiftTier {
    id: String,
    name: String,
    currency: String,
    monthly_price: Option<i64>,
    yearly_price: Option<i64>,
}

async fn gift_tier(state: &AppState, id: &str) -> Option<GiftTier> {
    sqlx::query_as::<_, (String, String, Option<String>, Option<i64>, Option<i64>)>(
        "SELECT id, name, currency, monthly_price, yearly_price \
         FROM products WHERE id = ? AND active = 1 AND visibility = 'public' AND type = 'paid' LIMIT 1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
    .map(|(id, name, currency, monthly_price, yearly_price)| GiftTier {
        id,
        name,
        currency: currency.unwrap_or_default(),
        monthly_price,
        yearly_price,
    })
}

/// Ghost's gift token: 12 characters of [A-Za-z0-9] off the CSPRNG — short
/// enough to read out, long enough (~71 bits of entropy) to be unguessable.
fn gift_token() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    (0..12)
        .map(|_| ALPHABET[ids::random_below(ALPHABET.len() as u32) as usize] as char)
        .collect()
}

/// A purchased-not-yet-redeemed gift, stored as a `tokens` row like a magic
/// link. The `gift: true` marker is what Danger zone's "Reset all gift
/// links" keys on, and the token column is what the redeem URL carries.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
struct Gift {
    gift: bool,
    token: String,
    tier_id: String,
    tier_name: String,
    cadence: String,
    /// Billing duration — 3 for a three-month gift, 1 for a year.
    duration: u32,
    /// Total months of access granted on redemption.
    total_months: u32,
    currency: String,
    amount: i64,
    buyer_email: String,
    #[serde(default)]
    buyer_name: Option<String>,
    #[serde(default)]
    recipient_email: Option<String>,
    #[serde(default)]
    recipient_name: Option<String>,
    #[serde(default)]
    personal_message: Option<String>,
    /// `link` (buyer shares it themselves) or `email` (we deliver it).
    delivery: String,
    #[serde(default)]
    delivery_at: Option<String>,
    /// `payment_pending` → `paid` → `redeemed`.
    status: String,
    #[serde(default)]
    purchased_at: Option<String>,
    #[serde(default)]
    redeemed_by: Option<String>,
    #[serde(default)]
    redeemed_at: Option<String>,
}

async fn insert_gift(state: &AppState, gift: &Gift) -> bool {
    let now = now_rfc3339();
    sqlx::query(
        "INSERT INTO tokens (id, token, uuid, data, created_at, updated_at, used_count, otc_used_count) \
         VALUES (?, ?, ?, ?, ?, ?, 0, 0)",
    )
    .bind(ids::new_id())
    .bind(&gift.token)
    .bind(ids::uuid_v4())
    .bind(serde_json::to_string(gift).unwrap_or_default())
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    .is_ok()
}

async fn find_gift(state: &AppState, token: &str) -> Option<Gift> {
    let data: Option<String> = sqlx::query_scalar("SELECT data FROM tokens WHERE token = ? LIMIT 1")
        .bind(token)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();
    data.and_then(|d| {
        let g: Gift = serde_json::from_str(&d).ok()?;
        g.gift.then_some(g)
    })
}

async fn update_gift(state: &AppState, gift: &Gift) {
    let _ = sqlx::query("UPDATE tokens SET data = ?, updated_at = ? WHERE token = ?")
        .bind(serde_json::to_string(gift).unwrap_or_default())
        .bind(now_rfc3339())
        .bind(&gift.token)
        .execute(&state.db)
        .await;
}

/// Append query parameters to a URL *before* its `#` fragment — `?a=b#x`, not
/// `#x?a=b` — the way a URL library would. Portal's success URLs are hash
/// routes, so naively appending would hide the params from it.
fn add_query_params(base: &str, params: &[( &str, String )]) -> String {
    let (before_hash, hash) = match base.split_once('#') {
        Some((a, b)) => (a, format!("#{b}")),
        None => (base, String::new()),
    };
    let mut out = before_hash.to_string();
    let mut sep = if before_hash.contains('?') { '&' } else { '?' };
    for (k, v) in params {
        out.push(sep);
        sep = '&';
        out.push_str(k);
        out.push('=');
        out.push_str(&percent_encoding::utf8_percent_encode(v, percent_encoding::NON_ALPHANUMERIC).to_string());
    }
    out.push_str(&hash);
    out
}

/// "{duration_label}" for the checkout line item and emails: Ghost's
/// `'{count} month'` / `'{count} year'` with i18next plurals.
fn gift_duration_label(total_months: u32) -> String {
    if total_months == 12 {
        "1 year".to_string()
    } else if total_months == 1 {
        "1 month".to_string()
    } else {
        format!("{total_months} months")
    }
}

/// The `#/portal/gift` purchase: one payment for a fixed term of a tier,
/// minting a token the recipient redeems later. Ghost creates the gift row
/// first and deletes it if Stripe refuses; here the row is written only
/// after Stripe accepts, so a failed session leaves nothing behind.
async fn gift_checkout(state: &AppState, headers: &HeaderMap, req: &CheckoutRequest) -> Response {
    let Some(cfg) = stripe_cfg(state) else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "This site is not set up to take payments yet.",
            "BadRequestError",
        );
    };

    let Some(tier_id) = req.tier_id.clone().filter(|t| !t.is_empty()) else {
        return api_error(StatusCode::BAD_REQUEST, "Expected a tier to buy the gift on.", "BadRequestError");
    };
    let entry = match resolve_gift_duration(req.duration, req.cadence.as_deref()) {
        Ok(e) => e,
        Err(context) => return api_error(StatusCode::BAD_REQUEST, &context, "BadRequestError"),
    };
    let (_, cadence, billing_duration, multiplier) = *entry;

    let Some(tier) = gift_tier(state, &tier_id).await else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "The requested tier is not available for gift purchases.",
            "BadRequestError",
        );
    };

    // Portal's plan gate: Ghost refuses a duration whose plan the publisher
    // has turned off in the signup portal. A duration was always sent by the
    // time this runs; an absent list is Ghost's default of both plans on.
    let portal_plans = state
        .settings
        .get("portal_plans")
        .and_then(|p| p.as_array().cloned())
        .unwrap_or_else(|| vec![json!("monthly"), json!("yearly")]);
    let plan_name = if cadence == "year" { "yearly" } else { "monthly" };
    if !portal_plans.iter().any(|p| p == plan_name) {
        return api_error(
            StatusCode::BAD_REQUEST,
            &format!("The {plan_name} Portal plan is not available"),
            "BadRequestError",
        );
    }

    let unit = if cadence == "year" { tier.yearly_price } else { tier.monthly_price };
    let Some(unit) = unit.filter(|p| *p > 0) else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "The requested tier does not have a valid gift price.",
            "BadRequestError",
        );
    };
    if tier.currency.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "The requested tier does not have a valid gift price.",
            "BadRequestError",
        );
    }
    let amount = unit * multiplier as i64;

    let member = current_member(state, headers).await;
    let buyer_email = member
        .as_ref()
        .map(|m| m.email.clone())
        .or_else(|| {
            req.email
                .clone()
                .filter(|e| !e.is_empty())
                .or_else(|| req.customer_email.clone())
        })
        .filter(|e| !e.is_empty());
    let Some(buyer_email) = buyer_email else {
        return api_error(StatusCode::BAD_REQUEST, "A buyer email is required.", "BadRequestError");
    };

    let delivery = match req.delivery_method.as_deref() {
        Some("email") => {
            if req.recipient_email.as_deref().unwrap_or("").trim().is_empty() {
                return api_error(
                    StatusCode::BAD_REQUEST,
                    "Email delivery needs a recipient address.",
                    "BadRequestError",
                );
            }
            "email"
        }
        _ => "link",
    };

    let delivery_at = match scheduled_gift_date(req.delivery_date.as_deref(), &state.settings.get_str("timezone").unwrap_or_else(||"Etc/UTC".into())) {
        Ok(date)=>date, Err(message)=>return api_error(StatusCode::BAD_REQUEST,&message,"BadRequestError")
    };
    let token = gift_token();
    let site_url = state.site_url();
    let success = req
        .success_url
        .clone()
        .filter(|u| u.starts_with(&site_url))
        .unwrap_or_else(|| format!("{site_url}/"));
    let cancel = req
        .cancel_url
        .clone()
        .filter(|u| u.starts_with(&site_url))
        .unwrap_or_else(|| format!("{site_url}/"));
    // Portal's success screen reads these to show the buyer their gift link
    // (link delivery) or say the email is on its way.
    let success = add_query_params(
        &success,
        &[
            ("stripe", "gift-purchase-success".to_string()),
            ("gift_token", token.clone()),
            ("gift_tier", tier.id.clone()),
            ("gift_cadence", cadence.to_string()),
            ("gift_delivery", delivery.to_string()),
            ("gift_duration", entry.0.to_string()),
        ],
    );

    let product_name = format!("Gift subscription — {} ({})", tier.name, gift_duration_label(entry.0));
    match vuuut_payments::create_gift_checkout_session(
        &cfg,
        amount,
        &tier.currency,
        &product_name,
        Some(&buyer_email),
        &success,
        &cancel,
        &token,
    )
    .await
    {
        Ok(url) => {
            let gift = Gift {
                gift: true,
                token,
                tier_id: tier.id,
                tier_name: tier.name,
                cadence: cadence.to_string(),
                duration: billing_duration,
                total_months: entry.0,
                currency: tier.currency.to_lowercase(),
                amount,
                buyer_email: buyer_email.clone(),
                buyer_name: req.buyer_name.clone().filter(|n| !n.trim().is_empty()),
                recipient_email: req.recipient_email.clone().filter(|e| !e.trim().is_empty()),
                recipient_name: req.recipient_name.clone().filter(|n| !n.trim().is_empty()),
                personal_message: req.personal_message.clone().filter(|m| !m.trim().is_empty()),
                delivery: delivery.to_string(),
                delivery_at,
                status: "payment_pending".to_string(),
                ..Default::default()
            };
            if !insert_gift(state, &gift).await {
                tracing::error!("members: paid gift checkout for {buyer_email} could not be recorded");
            }
            private_json(StatusCode::OK, json!({ "url": url }))
        }
        Err(e) => {
            tracing::error!("stripe: gift checkout session failed: {}", e.message());
            api_error(StatusCode::BAD_REQUEST, "Unable to start checkout. Please try again.", "BadRequestError")
        }
    }
}

/// Payment landed for a gift: mark it redeemable and deliver it. Email
/// delivery sends the recipient their gift; link delivery confirms to the
/// buyer, repeating the link so it cannot be lost with the browser tab.
async fn gift_payment_completed(state: &AppState, token: &str) -> vuuut_core::Result<()> {
    let mut tx=state.db.begin().await.map_err(|e|vuuut_core::VuuutError::Db(e.to_string()))?;
    let data:Option<String>=sqlx::query_scalar("SELECT data FROM tokens WHERE token=? LIMIT 1").bind(token).fetch_optional(&mut *tx).await.map_err(|e|vuuut_core::VuuutError::Db(e.to_string()))?;
    let Some(mut gift)=data.and_then(|data|serde_json::from_str::<Gift>(&data).ok()).filter(|gift|gift.gift) else {
        return Err(vuuut_core::VuuutError::BadRequest("Gift checkout token was not found".into()));
    };
    if gift.status=="payment_pending" {
        gift.status="paid".into(); gift.purchased_at=Some(now_rfc3339());
        sqlx::query("UPDATE tokens SET data=?,updated_at=? WHERE token=?").bind(serde_json::to_string(&gift).map_err(|e|vuuut_core::VuuutError::Internal(e.to_string()))?).bind(now_rfc3339()).bind(token).execute(&mut *tx).await.map_err(|e|vuuut_core::VuuutError::Db(e.to_string()))?;
    }
    if matches!(gift.status.as_str(),"paid"|"redeemed") {
        let deliver_at=gift.delivery_at.as_deref().or(gift.purchased_at.as_deref()).unwrap_or("");
        sqlx::query(vuuut_db::dialect::sql("INSERT OR IGNORE INTO gift_jobs (token,kind,due_at) VALUES (?,'deliver',?)")).bind(token).bind(deliver_at).execute(&mut *tx).await.map_err(|e|vuuut_core::VuuutError::Db(e.to_string()))?;
    }
    tx.commit().await.map_err(|e|vuuut_core::VuuutError::Db(e.to_string()))?;
    deliver_due_gifts(state).await;
    Ok(())
}

async fn send_gift_email(
    state: &AppState,
    gift: &Gift,
    link: &str,
) -> vuuut_core::Result<()> {
    let site_url = state.site_url();
    let site_title = state.settings.get_str("title").unwrap_or_else(|| vuuut_core::DEFAULT_SITE_TITLE.into());
    let (to_recipient, to) = if gift.delivery == "email" {
        (true, gift.recipient_email.clone().unwrap_or_default())
    } else {
        (false, gift.buyer_email.clone())
    };
    let sender = if to_recipient {
        gift.buyer_name
            .clone()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| gift.buyer_email.clone())
    } else {
        site_title.clone()
    };
    let (subject, text, html) = vuuut_mail::templates::gift_subscription(
        to_recipient,
        &site_title,
        &site_url,
        &sender,
        &gift.tier_name,
        &gift_duration_label(gift.total_months),
        gift.personal_message.as_deref(),
        link,
    );
    let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &site_title, &site_url);
    let msg = vuuut_mail::Message { to, subject, html, text };
    match vuuut_mail::send(&cfg, &msg).await {
        Ok(()) => Ok(()),
        Err(e) if state.config.env == "development" => {
            tracing::warn!(
                "members: gift email for token {} could not be delivered ({}) — the redeem link is: {link}",
                gift.token,
                e.message()
            );
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// The redemption a gift carries, in Portal's shape. Field names are Ghost's
/// `GiftRedemption`, wrapped the way its API frame wraps every docName.
async fn serialize_redemption(state: &AppState, gift: &Gift) -> Value {
    let tier: Option<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT description, currency FROM products WHERE id = ? LIMIT 1",
    )
    .bind(&gift.tier_id)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten();
    let benefits: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM products_benefits WHERE product_id = ? ORDER BY sort_order ASC",
    )
    .bind(&gift.tier_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    // Both dates count from payment, Ghost's GIFT_EXPIRY_DAYS apart; the
    // consumption date is when the redeemer's access runs out.
    let purchased = gift
        .purchased_at
        .as_deref()
        .and_then(|p| chrono::NaiveDateTime::parse_from_str(p, "%Y-%m-%d %H:%M:%S").ok())
        .map(|t| t.and_utc())
        .unwrap_or_else(chrono::Utc::now);
    let expires_at = purchased + chrono::Duration::days(365);
    let consumes_at = gift
        .redeemed_at
        .as_deref()
        .and_then(|r| chrono::NaiveDateTime::parse_from_str(r, "%Y-%m-%d %H:%M:%S").ok())
        .map(|t| months_after(t.and_utc(), gift.total_months));

    json!({ "gifts": [{
        "token": gift.token,
        "cadence": gift.cadence,
        "duration": gift.duration,
        "currency": gift.currency,
        "amount": gift.amount,
        "buyer_name": gift.buyer_name,
        "recipient_name": gift.recipient_name,
        "recipient_email": gift.recipient_email,
        "message": gift.personal_message,
        "expires_at": expires_at.to_rfc3339(),
        "consumes_at": consumes_at.map(|d| d.to_rfc3339()),
        "tier": {
            "id": gift.tier_id,
            "name": gift.tier_name,
            "description": tier.as_ref().and_then(|(d, _)| d.clone()),
            "benefits": benefits,
        }
    }] })
}

/// Ghost adds calendar months (`setMonth(+duration)`; a year cadence is a
/// 1-of-years add), so a Feb 29 present keeps its month rather than clipping
/// to a 28-day calendar.
fn months_after(from: chrono::DateTime<chrono::Utc>, total_months: u32) -> chrono::DateTime<chrono::Utc> {
    from + chrono::Months::new(total_months)
}

/// Ghost's redeemability rules (`Gift.checkRedeemable`), with its exact
/// visitor-facing messages. `member_status` is the signed-in member's, or
/// none for the pre-signin peek Portal makes.
fn check_redeemable(gift: &Gift, member_status: Option<&str>) -> Result<(), (StatusCode, &'static str, &'static str)> {
    match gift.status.as_str() {
        "payment_pending" => {
            return Err((StatusCode::NOT_FOUND, "This gift does not exist.", "NotFoundError"));
        }
        "redeemed" => {
            return Err((StatusCode::BAD_REQUEST, "This gift has already been redeemed.", "BadRequestError"));
        }
        _ => {}
    }
    let expired = gift
        .purchased_at
        .as_deref()
        .and_then(|p| chrono::NaiveDateTime::parse_from_str(p, "%Y-%m-%d %H:%M:%S").ok())
        .map(|t| t.and_utc() + chrono::Duration::days(365) < chrono::Utc::now())
        .unwrap_or(true);
    if expired {
        return Err((StatusCode::BAD_REQUEST, "This gift has expired.", "BadRequestError"));
    }
    if member_status.is_some_and(|s| s != "free") {
        return Err((
            StatusCode::BAD_REQUEST,
            "You already have an active subscription.",
            "BadRequestError",
        ));
    }
    Ok(())
}

/// GET /members/api/gifts/{token}/redeem — what Portal shows on the redeem
/// screen. Unauthenticated on purpose: the recipient has not signed in yet.
async fn gift_get_redeemable(State(state): State<AppState>, Path(token): Path<String>, headers: HeaderMap) -> Response {
    let Some(gift) = find_gift(&state, &token).await else {
        return api_error(StatusCode::NOT_FOUND, "This gift does not exist.", "NotFoundError");
    };
    let member_status = current_member(&state, &headers).await.map(|m| m.status);
    if let Err((status, message, kind)) = check_redeemable(&gift, member_status.as_deref()) {
        return api_error(status, message, kind);
    }
    private_json(StatusCode::OK, serialize_redemption(&state, &gift).await)
}

/// POST /members/api/gifts/{token}/redeem — attach the gift's tier and term
/// to the signed-in member. Ghost requires a session here; an unsigned
/// visitor is bounced to signin by Portal.
async fn gift_redeem(State(state): State<AppState>, Path(token): Path<String>, headers: HeaderMap) -> Response {
    let Some(member) = current_member(&state, &headers).await else {
        return api_error(StatusCode::UNAUTHORIZED, "Member authentication required.", "UnauthorizedError");
    };
    let Some(mut gift) = find_gift(&state, &token).await else {
        return api_error(StatusCode::NOT_FOUND, "This gift does not exist.", "NotFoundError");
    };
    if let Err((status, message, kind)) = check_redeemable(&gift, Some(&member.status)) {
        return api_error(status, message, kind);
    }

    let now = now_rfc3339();
    let redeemed_at = chrono::Utc::now();
    let consumes_at = months_after(redeemed_at, gift.total_months)
        .format("%Y-%m-%d %H:%M:%S")
        .to_string();

    // A gift replaces any tier the member had — Ghost writes a single
    // products row with an expiry — and marks the member `gift`, which reads
    // as paid to content gating.
    let _ = sqlx::query("DELETE FROM members_products WHERE member_id = ?")
        .bind(&member.id)
        .execute(&state.db)
        .await;
    let _ = sqlx::query(
        "INSERT INTO members_products (id, member_id, product_id, sort_order, expiry_at) VALUES (?, ?, ?, 0, ?)",
    )
    .bind(ids::new_id())
    .bind(&member.id)
    .bind(&gift.tier_id)
    .bind(&consumes_at)
    .execute(&state.db)
    .await;
    let _ = sqlx::query("UPDATE members SET status = 'gift', updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&member.id)
        .execute(&state.db)
        .await;

    gift.status = "redeemed".to_string();
    gift.redeemed_by = Some(member.id);
    gift.redeemed_at = Some(now);
    update_gift(&state, &gift).await;

    private_json(StatusCode::OK, serialize_redemption(&state, &gift).await)
}

// ---------------------------------------------------------------------------
// donations — the `/#/portal/support` flow
// ---------------------------------------------------------------------------

/// The Stripe price a tip is paid against, created on first use and cached
/// in settings (Ghost caches the same in its `stripe_prices` table). The
/// price's amount is donor-set on the checkout page — `custom_unit_amount`
/// — with the site's suggested amount as the preset.
async fn donation_price(state: &AppState, cfg: &vuuut_payments::StripeConfig) -> Result<String, vuuut_core::VuuutError> {
    let currency = vuuut_core::currency::donations(|key| state.settings.get_str(key))
        .unwrap_or_else(|| vuuut_core::currency::DEFAULT.into());

    // {"price": "…", "product": "…", "currency": "USD"} — the currency rides
    // along so a change of heart is caught, not silently tipped in the old
    // one. A changed *suggested amount* is tolerated: the preset is only a
    // starting point, the donor can type any amount.
    let cached = state
        .settings
        .get_str("donations_price_id")
        .and_then(|v| serde_json::from_str::<Value>(&v).ok());
    if let Some(price) = cached
        .as_ref()
        .and_then(|c| c.get("price"))
        .and_then(|p| p.as_str())
        .filter(|p| !p.is_empty())
    {
        let cached_currency = cached
            .as_ref()
            .and_then(|c| c.get("currency"))
            .and_then(|c| c.as_str())
            .unwrap_or("");
        if cached_currency.eq_ignore_ascii_case(&currency) {
            return Ok(price.to_string());
        }
    }

    let site_title = state.settings.get_str("title").unwrap_or_else(|| vuuut_core::DEFAULT_SITE_TITLE.into());
    let nickname = format!("Support {site_title}");
    let product = cached
        .as_ref()
        .and_then(|c| c.get("product"))
        .and_then(|p| p.as_str())
        .map(str::to_string);
    let product = vuuut_payments::ensure_product(cfg, &nickname, product.as_deref()).await?;
    let preset = state
        .settings
        .get_str("donations_suggested_amount")
        .and_then(|v| v.trim().parse::<i64>().ok());
    let price = vuuut_payments::create_donation_price(cfg, &product, &currency, preset, &nickname).await?;
    let _ = state
        .settings
        .set(
            &state.db,
            "donations_price_id",
            &json!({ "price": price, "product": product, "currency": currency.to_uppercase() }),
        )
        .await;
    Ok(price)
}

/// The `#/portal/support` tip: a one-time payment with no account required
/// (though an email lets the donor be recorded as a free member, the way
/// Ghost records donors).
async fn donation_checkout(state: &AppState, headers: &HeaderMap, req: &CheckoutRequest) -> Response {
    let Some(cfg) = stripe_cfg(state) else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "This site is not set up to take payments yet.",
            "BadRequestError",
        );
    };
    if vuuut_core::currency::donations(|key| state.settings.get_str(key)).is_none() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "Donations are not configured on this site.",
            "BadRequestError",
        );
    }

    let member = current_member(state, headers).await;
    let email = member
        .as_ref()
        .map(|m| m.email.clone())
        .or_else(|| {
            req.email
                .clone()
                .filter(|e| !e.is_empty())
                .or_else(|| req.customer_email.clone())
        })
        .filter(|e| !e.is_empty());
    let uuid = member.as_ref().map(|m| m.uuid.clone()).unwrap_or_default();

    let price = match donation_price(state, &cfg).await {
        Ok(p) => p,
        Err(e) => {
            tracing::error!("stripe: donation price could not be prepared: {}", e.message());
            return api_error(
                StatusCode::BAD_REQUEST,
                "Unable to start checkout. Please try again.",
                "BadRequestError",
            );
        }
    };

    let site_url = state.site_url();
    let success = req
        .success_url
        .clone()
        .filter(|u| u.starts_with(&site_url))
        .unwrap_or_else(|| format!("{site_url}/?stripe=success"));
    let cancel = req
        .cancel_url
        .clone()
        .filter(|u| u.starts_with(&site_url))
        .unwrap_or_else(|| format!("{site_url}/?stripe=cancelled"));
    let note_label = req
        .personal_note
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "Add a personal note".to_string());

    match vuuut_payments::create_donation_checkout_session(
        &cfg,
        &price,
        email.as_deref(),
        &success,
        &cancel,
        &uuid,
        &note_label,
    )
    .await
    {
        Ok(url) => private_json(StatusCode::OK, json!({ "url": url })),
        Err(e) => {
            tracing::error!("stripe: donation checkout session failed: {}", e.message());
            api_error(
                StatusCode::BAD_REQUEST,
                "Unable to start checkout. Please try again.",
                "BadRequestError",
            )
        }
    }
}

/// Stripe's webhook. This is what actually turns a payment into membership —
/// the browser redirect after checkout is a convenience, not proof of payment,
/// so nothing is granted until Stripe tells us here.
async fn stripe_webhook(State(state): State<AppState>, headers: HeaderMap, body: String) -> Response {
    let Some(cfg) = stripe_cfg(&state) else {
        return (StatusCode::BAD_REQUEST, "stripe not configured").into_response();
    };
    let sig = headers
        .get("stripe-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    // Unsigned or badly-signed payloads are refused before being parsed —
    // otherwise anyone could post themselves a paid subscription.
    if !vuuut_payments::verify_webhook_signature(&body, sig, &cfg.webhook_secret, 300) {
        tracing::warn!("stripe: rejected a webhook with an invalid signature");
        return (StatusCode::BAD_REQUEST, "invalid signature").into_response();
    }
    let event: Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(_) => return (StatusCode::BAD_REQUEST, "bad payload").into_response(),
    };
    let kind = event.get("type").and_then(|t| t.as_str()).unwrap_or("");
    let object = event.pointer("/data/object").cloned().unwrap_or(Value::Null);

    let result=match kind {
        "checkout.session.completed" => handle_checkout_completed(&state, &cfg, &object).await,
        "customer.subscription.created" | "customer.subscription.updated" | "customer.subscription.deleted" => {
            handle_subscription_change(&state, &object).await
        }
        "invoice.payment_succeeded" | "invoice.paid" => handle_invoice_paid(&state, &object).await,
        "charge.refunded" => handle_refunds(&state, &cfg, &object).await,
        _ => Ok(())
    };
    if let Err(error)=result {
        tracing::error!("Stripe event could not be persisted: {}",error.message());
        return (StatusCode::SERVICE_UNAVAILABLE,"Please retry the event").into_response();
    }
    // Acknowledge only after local persistence succeeds.
    (StatusCode::OK, "ok").into_response()
}

/// Portal's URL history, small enough to ride on a Stripe metadata value.
///
/// Stripe caps a metadata value at 500 characters, so only the fields that
/// attribution actually reads are kept and the oldest entries are dropped
/// until it fits. Losing the oldest is the right trade: the most recent page
/// is the one a signup is credited to.
fn compact_url_history(history: Option<&Value>) -> Option<String> {
    const LIMIT: usize = 500;
    let entries = history?.as_array()?;
    let mut compact: Vec<Value> = entries
        .iter()
        .map(|entry| {
            let field = |key: &str| entry.get(key).and_then(Value::as_str).filter(|v| !v.is_empty());
            let mut kept = serde_json::Map::new();
            for key in ["path", "referrerSource", "referrerMedium", "referrerUrl"] {
                if let Some(value) = field(key) {
                    kept.insert(key.to_string(), json!(value));
                }
            }
            Value::Object(kept)
        })
        .filter(|entry| !entry.as_object().is_some_and(serde_json::Map::is_empty))
        .collect();
    while !compact.is_empty() {
        let encoded = Value::Array(compact.clone()).to_string();
        if encoded.len() <= LIMIT {
            return Some(encoded);
        }
        compact.remove(0);
    }
    None
}

/// Exposed for the test that pins the trimming, since the caller is a
/// handler that would otherwise need Stripe to reach it.
#[doc(hidden)]
pub fn compact_url_history_for_test(history: Option<&Value>) -> Option<String> {
    compact_url_history(history)
}

/// A completed checkout: find or create the member, attach the customer.
async fn handle_checkout_completed(state: &AppState, cfg: &vuuut_payments::StripeConfig, obj: &Value) -> vuuut_core::Result<()> {
    // Metadata keys are `vuuut_*`; the `ghost_*` reads cover Stripe objects
    // created by Ghost before a site moved here.
    if ["/metadata/vuuut_checkout_preview", "/metadata/ghost_checkout_preview"]
        .iter()
        .any(|key| obj.pointer(key).is_some_and(|value| value == "true" || value == true))
    {
        return Ok(());
    }
    // A gift's buyer is not necessarily becoming a member — the gift itself
    // is the product — so it never reaches the member logic below.
    if let Some(token) = obj
        .pointer("/metadata/vuuut_gift")
        .or_else(|| obj.pointer("/metadata/ghost_gift"))
        .and_then(|t| t.as_str())
        .filter(|t| !t.is_empty())
    {
        return gift_payment_completed(state, token).await;
    }
    // A donation is recorded like any checkout — the donor becomes a free
    // member when an email is known, and the customer is attached — but
    // carries no subscription, so the rest of this handler is a no-op for it.
    let email = obj
        .pointer("/customer_details/email")
        .and_then(|e| e.as_str())
        .or_else(|| obj.get("customer_email").and_then(|e| e.as_str()))
        .unwrap_or("")
        .to_lowercase();
    let customer_id = obj.get("customer").and_then(|c| c.as_str()).unwrap_or("").to_string();
    let uuid = obj.pointer("/metadata/member_uuid").and_then(|u| u.as_str()).unwrap_or("");

    // Prefer the uuid we put in the session's metadata; fall back to the
    // address Stripe collected, which covers a signup that began logged out.
    let member = match member_by_uuid(state, uuid).await {
        Some(m) => Some(m),
        None if !email.is_empty() => match member_by_email(state, &email).await {
            Some(m) => Some(m),
            // A member created by a completed checkout: the attribution
            // that matters is on the subscription, recorded below.
            None => create_member(state, &email, None, &Value::Null, &Default::default()).await,
        },
        None => None,
    };
    let Some(member) = member else {
        tracing::error!("stripe: completed checkout for {email} but no member could be resolved");
        return Err(vuuut_core::VuuutError::Internal("Checkout member could not be resolved".into()));
    };

    if !customer_id.is_empty() {
        let existing: Option<String> =
            sqlx::query_scalar("SELECT id FROM members_stripe_customers WHERE customer_id = ?")
                .bind(&customer_id)
                .fetch_optional(&state.db)
                .await.map_err(|e|vuuut_core::VuuutError::Db(e.to_string()))?;
        if existing.is_none() {
            let now = now_rfc3339();
            sqlx::query(
                "INSERT INTO members_stripe_customers (id, member_id, customer_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(ids::new_id())
            .bind(&member.id)
            .bind(&customer_id)
            .bind(&now)
            .bind(&now)
            .execute(&state.db)
            .await.map_err(|e|vuuut_core::VuuutError::Db(e.to_string()))?;
        }
    }

    // Credit the offer the checkout ran under. Only the first one sticks:
    // Settings → Growth → Offers counts the offer a member *arrived* on, so a
    // later purchase must not rewrite that history.
    if let Some(offer_id) = obj.pointer("/metadata/offer_id").and_then(|o| o.as_str()) {
        if !offer_id.is_empty() {
            sqlx::query(
                "UPDATE members SET offer_id = ? WHERE id = ? AND (offer_id IS NULL OR offer_id = '')",
            )
            .bind(offer_id)
            .bind(&member.id)
            .execute(&state.db)
            .await.map_err(|e|vuuut_core::VuuutError::Db(e.to_string()))?;
        }
    }

    // Recurring invoices, including the first payment, are recorded by the
    // invoice webhook. Checkout is the authoritative fact for one-off gifts
    // and donations only; counting both overstates subscription revenue.
    if obj.get("mode").and_then(Value::as_str)==Some("payment") {
        if let Some(amount)=obj.get("amount_total").and_then(Value::as_i64).filter(|a|*a>0) {
            let reference=obj.get("payment_intent").and_then(Value::as_str)
                .or_else(||obj.get("id").and_then(Value::as_str)).unwrap_or("");
            crate::members::events::record_payment_once(state,&member.id,amount,obj.get("currency").and_then(Value::as_str),"stripe",reference).await?;
        }
    }

    // The session carries only the subscription id, so fetch the real thing
    // rather than guessing its state.
    if let Some(sub_id) = obj.get("subscription").and_then(|s| s.as_str()) {
        let sub=vuuut_payments::get_subscription(cfg, sub_id).await?;
        handle_subscription_change(state, &sub).await?;
    }
    Ok(())
}

/// A renewal. Stripe sends this for every period after the first, which the
/// checkout session covers — so without it a year-old subscription shows one
/// payment and eleven months of silence.
async fn handle_invoice_paid(state: &AppState, invoice: &Value) -> vuuut_core::Result<()> {
    let customer = invoice
        .get("customer")
        .and_then(Value::as_str)
        .or_else(|| invoice.pointer("/customer/id").and_then(Value::as_str))
        .unwrap_or("");
    let amount = invoice
        .get("amount_paid")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if customer.is_empty() || amount <= 0 {
        return Ok(());
    }
    let member: Option<String> =
        sqlx::query_scalar("SELECT member_id FROM members_stripe_customers WHERE customer_id = ? LIMIT 1")
            .bind(customer)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    if let Some(member) = member {
        let reference=invoice.get("id").and_then(Value::as_str).unwrap_or("");
        crate::members::events::record_payment_once(state,&member,amount,invoice.get("currency").and_then(Value::as_str),"stripe",reference).await?;
    }
    Ok(())
}

/// A charge reports cumulative refunds; each individual successful refund
/// is a separate idempotent fact. Replaying the cumulative list is harmless.
async fn handle_refunds(state:&AppState,cfg:&vuuut_payments::StripeConfig,charge:&Value)->vuuut_core::Result<()> {
    let customer=charge.get("customer").and_then(Value::as_str).unwrap_or("");
    let member:Option<String>=sqlx::query_scalar("SELECT member_id FROM members_stripe_customers WHERE customer_id=? LIMIT 1")
        .bind(customer).fetch_optional(&state.db).await.map_err(|e|vuuut_core::VuuutError::Db(e.to_string()))?;
    let refunds=if charge.pointer("/refunds/has_more").and_then(Value::as_bool)==Some(true) {
        vuuut_payments::charge_refunds(cfg,charge.get("id").and_then(Value::as_str).unwrap_or("")).await?
    } else {charge.pointer("/refunds/data").and_then(Value::as_array).cloned().unwrap_or_default()};
    if let Some(member)=member {
        for refund in &refunds {
            if refund.get("status").and_then(Value::as_str)!=Some("succeeded") {continue;}
            if let Some(amount)=refund.get("amount").and_then(Value::as_i64).filter(|a|*a>0) {
                crate::members::events::record_payment_once(state,&member,-amount,refund.get("currency").and_then(Value::as_str),"stripe",refund.get("id").and_then(Value::as_str).unwrap_or("")).await?;
            }
        }
    }
    Ok(())
}

/// A subscription was created, changed or cancelled: record it and move the
/// member between free and paid accordingly.
pub(crate) async fn handle_subscription_change(state: &AppState, sub: &Value) -> vuuut_core::Result<()> {
    let subscription_id = sub["id"].as_str().unwrap_or("");
    // Snapshotted before the sync, because every event here is the
    // difference the sync made: the member's status, what they were paying,
    // and whether the subscription was already winding down.
    let before = subscription_snapshot(state, subscription_id).await;
    let Some(member) = vuuut_db::repos::subscriptions::sync(&state.db, sub).await? else {
        return Ok(());
    };
    let after = subscription_snapshot(state, subscription_id).await;

    let status: Option<String> = sqlx::query_scalar("SELECT status FROM members WHERE id = ?")
        .bind(&member)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();
    if let Some(status) = status.as_deref() {
        let _ = crate::members::events::record_status_change(state, &member, before.status.as_deref(), status).await;
    }

    let currency = after.currency.clone().or_else(|| before.currency.clone());
    let kind = match (before.mrr, after.mrr) {
        // Nothing there before and paying now: the subscription has started.
        (0, mrr) if mrr > 0 && before.status.is_none() => "created",
        (prior, 0) if prior > 0 => "canceled",
        _ => "updated",
    };
    let _ = crate::members::events::record_paid_change(
        state,
        crate::members::events::PaidChange {
            member_id: &member,
            kind,
            subscription_id: Some(subscription_id),
            from_plan: before.price_id.as_deref(),
            to_plan: after.price_id.as_deref(),
            from_status: before.stripe_status.as_deref(),
            to_status: after.stripe_status.as_deref(),
            currency: currency.as_deref(),
            source: "stripe",
            mrr_delta: after.mrr - before.mrr,
        },
    )
    .await;

    if kind == "created" {
        // A paid signup carries the same attribution a free one does, from
        // the page history Portal put in the checkout session's metadata.
        let attribution = crate::members::events::attribution_from_history(
            state,
            sub.pointer("/metadata/vuuut_url_history").or_else(|| sub.pointer("/metadata/ghost_url_history")).and_then(|h| h.as_str()).and_then(|h| serde_json::from_str(h).ok()).as_ref().unwrap_or(&Value::Null),
        )
        .await;
        let _ =
            crate::members::events::record_subscription_created(state, &member, Some(subscription_id), &attribution).await;
    }
    // A cancellation at period end is not a status change yet — they keep
    // their access until it runs out — so it is its own event.
    if after.cancel_at_period_end && !before.cancel_at_period_end {
        let _ = crate::members::events::record_cancellation(
            state,
            &member,
            Some(subscription_id),
            after.price_id.as_deref(),
        )
        .await;
    }

    if matches!(sub["status"].as_str(), Some("active" | "trialing")) {
        crate::automations::engine::trigger_for_member(state, &member).await;
    }
    Ok(())
}

/// What a subscription was worth and where it stood, for comparing either
/// side of a sync.
#[derive(Default)]
struct SubscriptionSnapshot {
    /// The member's status before the sync, `None` when the subscription is
    /// not in the database yet.
    status: Option<String>,
    stripe_status: Option<String>,
    price_id: Option<String>,
    currency: Option<String>,
    cancel_at_period_end: bool,
    /// Monthly recurring revenue in the currency's smallest unit, zero for a
    /// subscription that is not currently paying.
    mrr: i64,
}

async fn subscription_snapshot(state: &AppState, subscription_id: &str) -> SubscriptionSnapshot {
    // Booleans are 0/1 integers; `Any` does not decode one as a `bool`.
    let row: Option<(String, Option<String>, Option<String>, i64, Option<i64>, Option<String>, Option<String>)> =
        sqlx::query_as(
            "SELECT s.status, s.stripe_price_id, s.plan_currency, s.cancel_at_period_end, s.plan_amount, \
                    s.plan_interval, m.status \
             FROM subscriptions s \
             JOIN members_stripe_customers c ON c.customer_id = s.customer_id \
             JOIN members m ON m.id = c.member_id \
             WHERE s.subscription_id = ? LIMIT 1",
        )
        .bind(subscription_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();
    let Some((stripe_status, price_id, currency, cancel_at_period_end, amount, interval, member_status)) = row else {
        return SubscriptionSnapshot::default();
    };
    let paying = matches!(stripe_status.as_str(), "active" | "trialing");
    SubscriptionSnapshot {
        status: Some(member_status.unwrap_or_default()),
        stripe_status: Some(stripe_status),
        price_id,
        currency,
        cancel_at_period_end: cancel_at_period_end != 0,
        mrr: if paying { monthly_equivalent(amount.unwrap_or(0), interval.as_deref().unwrap_or("month")) } else { 0 },
    }
}

/// A yearly plan's monthly worth, rounded the way Ghost rounds it: down to
/// the smallest currency unit, so twelve months of a rounded figure never
/// exceeds the year's actual price.
fn monthly_equivalent(amount: i64, interval: &str) -> i64 {
    match interval {
        "year" => amount / 12,
        "week" => amount * 52 / 12,
        "day" => amount * 365 / 12,
        _ => amount,
    }
}

async fn stripe_unavailable() -> Response {
    api_error(
        StatusCode::BAD_REQUEST,
        "Stripe is not configured on this site, so paid plans are unavailable.",
        "BadRequestError",
    )
}

// ---------------------------------------------------------------------------
// signing: HMAC-SHA256 over a payload, keyed by theme_session_secret
// ---------------------------------------------------------------------------

fn theme_secret(state: &AppState) -> String {
    state.settings.get_str("theme_session_secret").unwrap_or_default()
}

/// HMAC-SHA256, hex-encoded. Hand-rolled over `sha2` (block size 64) rather
/// than pulling in an `hmac` dependency for two call sites.
pub(crate) fn hmac_sha256_hex(key: &str, msg: &str) -> String {
    const BLOCK: usize = 64;
    let mut k = key.as_bytes().to_vec();
    if k.len() > BLOCK {
        k = Sha256::digest(&k).to_vec();
    }
    k.resize(BLOCK, 0);
    let mut ipad = [0x36u8; BLOCK];
    let mut opad = [0x5cu8; BLOCK];
    for i in 0..BLOCK {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(msg.as_bytes());
    let inner = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner);
    hex::encode(outer.finalize())
}

/// Constant-time compare, so a signature check cannot be narrowed by timing.
pub(crate) fn secure_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn now_rfc3339() -> String {
    chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

// ---------------------------------------------------------------------------
// session cookie
// ---------------------------------------------------------------------------

/// A signed member cookie, for the tests that need a signed-in reader.
#[doc(hidden)]
pub fn member_cookie_for_test(state: &AppState, transient_id: &str) -> String {
    format!("{SESSION_COOKIE}={}", cookie_value(state, transient_id))
}

fn cookie_value(state: &AppState, transient_id: &str) -> String {
    let sig = hmac_sha256_hex(&theme_secret(state), transient_id);
    format!("{transient_id}.{sig}")
}

/// `Path` is scoped to the install's base path, not left at `/`. At a domain
/// root the two are the same thing; under a subdirectory, scoping is what lets
/// two installs on one domain hold separate member sessions instead of
/// overwriting each other's cookie.
fn cookie_path() -> String {
    format!("{}/", vuuut_core::url::subdir())
}

fn set_cookie_header(state: &AppState, transient_id: &str) -> String {
    let secure = if state.site_url().starts_with("https://") { "; Secure" } else { "" };
    format!(
        "{SESSION_COOKIE}={}; Path={}; HttpOnly; SameSite=Lax; Max-Age={SESSION_MAX_AGE}{secure}",
        cookie_value(state, transient_id),
        cookie_path()
    )
}

fn clear_cookie_header(state: &AppState) -> String {
    let secure = if state.site_url().starts_with("https://") { "; Secure" } else { "" };
    format!("{SESSION_COOKIE}=; Path={}; HttpOnly; SameSite=Lax; Max-Age=0{secure}", cookie_path())
}

/// Pull the signed transient id out of the request's cookies, verifying the
/// signature. A tampered or unsigned cookie reads as "no session".
fn session_transient_id(state: &AppState, headers: &HeaderMap) -> Option<String> {
    let cookies = headers.get(header::COOKIE)?.to_str().ok()?;
    let raw = cookies
        .split(';')
        .filter_map(|c| c.trim().strip_prefix(&format!("{SESSION_COOKIE}=")))
        .next()?;
    let (transient_id, sig) = raw.rsplit_once('.')?;
    let expected = hmac_sha256_hex(&theme_secret(state), transient_id);
    secure_eq(&expected, sig).then(|| transient_id.to_string())
}

// ---------------------------------------------------------------------------
// member loading
// ---------------------------------------------------------------------------

/// The columns every member-shaped response is built from.
const MEMBER_COLUMNS: &str =
    "id, uuid, transient_id, email, name, expertise, status, created_at, enable_comment_notifications, commenting";

type MemberRow = (
    String,
    Option<String>,
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    String,
    i64, // 0/1; `Any` does not decode an integer as a bool
    Option<String>,
);

fn row_to_member(r: MemberRow) -> Member {
    Member {
        id: r.0,
        uuid: r.1.unwrap_or_default(),
        transient_id: r.2,
        email: r.3,
        name: r.4,
        expertise: r.5,
        status: r.6,
        created_at: r.7,
        enable_comment_notifications: r.8 != 0,
        commenting: crate::comments::Commenting::parse(r.9.as_deref()),
    }
}

pub struct Member {
    pub id: String,
    pub uuid: String,
    pub transient_id: String,
    pub email: String,
    pub name: Option<String>,
    pub expertise: Option<String>,
    pub status: String,
    pub created_at: String,
    pub enable_comment_notifications: bool,
    /// Whether a moderator has suspended this member's ability to comment.
    pub commenting: crate::comments::Commenting,
}

async fn member_by_transient_id(state: &AppState, transient_id: &str) -> Option<Member> {
    sqlx::query_as::<_, MemberRow>(&format!(
        "SELECT {MEMBER_COLUMNS} FROM members WHERE transient_id = ? LIMIT 1"
    ))
    .bind(transient_id)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
    .map(row_to_member)
}

/// Sign somebody up from a popup, and hand back the member id.
///
/// A thin wrapper over the same `create_member` the site's own signup uses,
/// so a lead captured by a popup gets everything a signup gets — the signup
/// event, the newsletters that subscribe on signup, and the automations that
/// start when a membership does. Writing the row directly here instead would
/// produce a member who is in the list and in nothing else.
///
/// Returns the id of the existing member when the address is already known,
/// so a popup can be used to re-engage somebody without creating a duplicate
/// or re-triggering their welcome.
pub(crate) async fn create_member_from_popup(
    state: &AppState,
    email: &str,
    name: Option<&str>,
    source_url: &str,
) -> Option<String> {
    if let Some(existing) = member_by_email(state, email).await {
        return Some(existing.id);
    }
    let attribution = crate::members::events::Attribution {
        url: (!source_url.is_empty()).then(|| source_url.to_string()),
        kind: Some("url".into()),
        referrer_medium: Some("popup".into()),
        ..Default::default()
    };
    create_member(state, email, name, &serde_json::Value::Null, &attribution)
        .await
        .map(|m| m.id)
}

async fn member_by_email(state: &AppState, email: &str) -> Option<Member> {
    sqlx::query_as::<_, MemberRow>(&format!(
        "SELECT {MEMBER_COLUMNS} FROM members WHERE lower(email) = lower(?) LIMIT 1"
    ))
    .bind(email)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
    .map(row_to_member)
}

async fn member_by_uuid(state: &AppState, uuid: &str) -> Option<Member> {
    sqlx::query_as::<_, MemberRow>(&format!(
        "SELECT {MEMBER_COLUMNS} FROM members WHERE uuid = ? LIMIT 1"
    ))
    .bind(uuid)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
    .map(row_to_member)
}

/// Load the signed-in member, if any. Also used by the frontend renderer to
/// populate `@member`, which is what lets a theme show "Account" instead of
/// "Sign in" without a round trip.
pub async fn current_member(state: &AppState, headers: &HeaderMap) -> Option<Member> {
    let transient_id = session_transient_id(state, headers)?;
    member_by_transient_id(state, &transient_id).await
}

/// Ghost fills this with a Gravatar URL, which is keyed by an md5 of the
/// lowercased address. md5 is not a dependency here (and is not worth adding
/// for an avatar), so report no avatar and let Portal fall back to its
/// initial-letter bubble.
fn avatar_image() -> Value {
    Value::Null
}

/// Whether this member may post comments.
///
/// Two independent gates, both of which Ghost applies here: the site-wide
/// Settings → Comments level (`all` / `paid` / `off`), and whether a
/// moderator has suspended this particular member. The comments widget reads
/// `can_comment` off the session to decide whether to show the form at all,
/// and the write endpoints re-check it — the flag is a UI hint, not the
/// enforcement.
async fn can_comment(state: &AppState, m: &Member) -> bool {
    crate::comments::member_may_comment(state, m).await && m.commenting.can_comment()
}

/// The newsletters a member is subscribed to, in Portal's shape.
async fn member_newsletters(state: &AppState, member_id: &str) -> Vec<Value> {
    sqlx::query_as::<_, (String, Option<String>, String, Option<String>, i64)>(
        "SELECT n.id, n.uuid, n.name, n.description, n.sort_order \
         FROM newsletters n JOIN members_newsletters mn ON mn.newsletter_id = n.id \
         WHERE mn.member_id = ? AND n.status = 'active' ORDER BY n.sort_order ASC",
    )
    .bind(member_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|(id, uuid, name, description, sort_order)| {
        json!({ "id": id, "uuid": uuid, "name": name, "description": description, "sort_order": sort_order })
    })
    .collect()
}

/// Ghost's `formattedMemberResponse`, which Portal's account screen renders
/// directly.
async fn member_json(state: &AppState, m: &Member) -> Value {
    let newsletters = member_newsletters(state, &m.id).await;
    let firstname = m
        .name
        .as_deref()
        .and_then(|n| n.split_whitespace().next())
        .map(|s| s.to_string());
    let site_url = state.site_url();
    json!({
        "uuid": m.uuid,
        "email": m.email,
        "name": m.name,
        "firstname": firstname,
        "expertise": m.expertise,
        "avatar_image": avatar_image(),
        "unsubscribe_url": format!("{site_url}/unsubscribe/?uuid={}&key={}", m.uuid, newsletter_key(state, &m.uuid)),
        "subscribed": !newsletters.is_empty(),
        "subscriptions": subscriptions::list(state, &m.id).await,
        "status": m.status,
        "paid": m.status != "free",
        "created_at": m.created_at,
        "enable_comment_notifications": m.enable_comment_notifications,
        "can_comment": can_comment(state, m).await,
        "commenting": m.commenting.to_json(),
        "newsletters": newsletters,
        "email_suppression": crate::newsletters::events::suppression(state, &m.email).await,
    })
}

// ---------------------------------------------------------------------------
// GET /members/api/announcement
// ---------------------------------------------------------------------------

/// What the announcement bar widget asks for on every page load.
///
/// The decision is per-visitor, which is the whole reason this is an endpoint
/// and not part of the rendered page: `announcement_visibility` holds some
/// subset of `visitors`, `free_members` and `paid_members`, and which one the
/// caller falls into depends on their member cookie. Ghost returns the
/// announcement when the caller matches, and *nothing at all* — not an empty
/// object — when they do not, which is how the script knows to stay away.
///
/// Note that `visitors` means a signed-out reader specifically, not "anyone":
/// a logged-in member does not see a visitors-only announcement.
async fn read_announcement(State(state): State<AppState>, headers: HeaderMap) -> Response {
    // Tools → Announcement keeps a list; when it has rows, each visitor gets
    // the strongest live one meant for them.
    let member = current_member(&state, &headers).await;
    let audience = match &member {
        None => "visitors",
        Some(m) if m.status == "free" => "free_members",
        Some(_) => "paid_members",
    };
    if let Some(pick) = crate::announcements::for_audience(&state, audience).await {
        return match pick {
            Some(a) if !a.content.trim().is_empty() => private_json(
                StatusCode::OK,
                json!({
                    "announcement": vuuut_render::markdown::to_html(&a.content),
                    "announcement_background": a.background,
                }),
            ),
            _ => no_content(),
        };
    }
    let content = state
        .settings
        .get_str("announcement_content")
        .filter(|c| !c.is_empty());
    let Some(content) = content else {
        return no_content();
    };
    let visibility = match state.settings.get("announcement_visibility") {
        Some(Value::Array(a)) => a,
        // Older rows hold the list as a JSON string, the same way `labs` does.
        Some(Value::String(s)) => serde_json::from_str(&s).unwrap_or_default(),
        _ => Vec::new(),
    };
    let shown_to = |audience: &str| visibility.iter().any(|v| v.as_str() == Some(audience));

    let visible = shown_to(audience);
    if !visible {
        return no_content();
    }
    private_json(
        StatusCode::OK,
        json!({
            // The widget writes this into the bar as HTML. Ghost's own
            // announcement field is a rich-text input that stores HTML
            // already; Vuuut's Settings → Site field takes Markdown, so
            // it is converted here rather than at save time — a site that has
            // had an announcement written for a while keeps working, and the
            // stored value stays the thing the author typed.
            "announcement": vuuut_render::markdown::to_html(&content),
            "announcement_background": state
                .settings
                .get_str("announcement_background")
                .unwrap_or_else(|| "dark".into()),
        }),
    )
}

// ---------------------------------------------------------------------------
// GET /members/api/site
// ---------------------------------------------------------------------------

/// Ghost exposes this deliberately-small, unauthenticated slice of site config
/// so that other sites can detect "is this Ghost, and are members on?" without
/// a Content API key or CORS setup. Portal reads it on boot.
async fn read_site(State(state): State<AppState>) -> Response {
    let s = |k: &str| state.settings.get(k).unwrap_or(Value::Null);
    let image = |v: Value| match v.as_str() {
        Some(p) => json!(vuuut_core::url::base_asset(p)),
        None => v,
    };
    let signup_access = state
        .settings
        .get_str("members_signup_access")
        .unwrap_or_else(|| "all".into());
    // Ghost withholds external signup when the publisher requires a terms
    // checkbox: a signup form embedded on another site cannot show those terms,
    // so accepting the signup there would collect consent that was never given.
    let terms_gated = state.settings.get_bool("portal_signup_checkbox_required")
        && state
            .settings
            .get_str("portal_signup_terms_html")
            .is_some_and(|t| !t.trim().is_empty());
    private_json(
        StatusCode::OK,
        json!({ "site": {
            "title": s("title"),
            "description": s("description"),
            // Portal renders these straight into <img>, so they go out
            // browser-ready like every other image field
            "logo": image(s("logo")),
            "icon": image(s("icon")),
            "cover_image": image(s("cover_image")),
            "accent_color": s("accent_color"),
            "locale": state.settings.get_str("locale").unwrap_or_else(|| "en".into()),
            // Portal's gift screen reads this to work out the earliest
            // delivery date it may offer.
            "timezone": state.settings.get_str("timezone").unwrap_or_else(|| "Etc/UTC".into()),
            "url": format!("{}/", state.site_url()),
            // Ghost publishes `version.safe` here — major.minor, not the
            // patch-level string the export file carries.
            "version": vuuut_core::GHOST_VERSION_SAFE,
            "allow_external_signup": signup_access == "all" && !terms_gated,
            "site_uuid": s("site_uuid"),
        }}),
    )
}

// ---------------------------------------------------------------------------
// GET /members/api/integrity-token
// ---------------------------------------------------------------------------

/// `{expiry}:{nonce}:{hmac}` — Ghost's `RequestIntegrityTokenProvider`.
/// Portal fetches one immediately before posting a magic-link request; it
/// makes scripted signup noticeably more effort than a bare POST, since the
/// token is short-lived and must be server-issued.
/// The custom fields a signed-in member may see, with their current values.
///
/// Gated on each field's `member_access`: a `none` field is staff-only and is
/// not merely read-only here but absent, so Portal never shows a member a
/// field the publisher keeps to themselves.
async fn get_metafields(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(member) = current_member(&state, &headers).await else {
        return api_error(StatusCode::UNAUTHORIZED, "You must be signed in.", "UnauthorizedError");
    };
    let defs = vuuut_db::repos::metafields::readable_definitions(&state.db, true)
        .await
        .unwrap_or_default();
    let values =
        vuuut_db::repos::metafields::values_for_member(&state.db, &member.id).await.unwrap_or_default();

    let fields: Vec<Value> = defs
        .iter()
        .map(|d| {
            let held = values.get(&d.key);
            // A record reports its parts; a scalar reports one value.
            let value = match d.parts() {
                Some(parts) => {
                    let mut m = serde_json::Map::new();
                    for (path, _, _) in parts {
                        if let Some(v) = held.and_then(|h| h.get(*path)) {
                            m.insert((*path).to_string(), json!(v));
                        }
                    }
                    Value::Object(m)
                }
                None => json!(held.and_then(|h| h.get("")).cloned().unwrap_or_default()),
            };
            json!({
                "key": d.key,
                "name": d.name,
                "type": d.field_type,
                "identity": d.identity(),
                "editable": vuuut_core::metafields::member_can_write(&d.member_access),
                "value": value,
            })
        })
        .collect();
    private_json(StatusCode::OK, json!({ "metafields": fields }))
}

/// A member setting their own values from their account page.
///
/// Only fields at `write` are accepted. A `read` field posted here is refused
/// rather than ignored — a client sending one is wrong about what it may do,
/// and silently dropping it would look like a successful save.
async fn put_metafields(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::Json(body): axum::Json<Value>,
) -> Response {
    let Some(member) = current_member(&state, &headers).await else {
        return api_error(StatusCode::UNAUTHORIZED, "You must be signed in.", "UnauthorizedError");
    };
    let Some(incoming) = body.get("metafields").and_then(|m| m.as_object()) else {
        return api_error(StatusCode::BAD_REQUEST, "No fields given.", "BadRequestError");
    };

    let defs = vuuut_db::repos::metafields::list_definitions(&state.db).await.unwrap_or_default();
    let mut writes: HashMap<String, HashMap<String, String>> = HashMap::new();
    for (key, value) in incoming {
        let Some(def) = defs.iter().find(|d| d.key == *key) else {
            return api_error(
                StatusCode::BAD_REQUEST,
                &format!("No such field: {key}"),
                "BadRequestError",
            );
        };
        if !def.is_active() || !vuuut_core::metafields::member_can_write(&def.member_access) {
            return api_error(
                StatusCode::FORBIDDEN,
                &format!("You cannot change {}.", def.name),
                "NoPermissionError",
            );
        }
        let leaves = writes.entry(key.clone()).or_default();
        match (def.parts(), value) {
            // A record is given as an object of its parts.
            (Some(_), Value::Object(parts)) => {
                for (path, v) in parts {
                    leaves.insert(path.clone(), v.as_str().unwrap_or_default().to_string());
                }
            }
            (None, v) => {
                leaves.insert(String::new(), v.as_str().unwrap_or_default().to_string());
            }
            _ => {
                return api_error(
                    StatusCode::BAD_REQUEST,
                    &format!("{} expects an object of its parts.", def.name),
                    "BadRequestError",
                )
            }
        }
    }

    let writer = vuuut_db::repos::metafields::Writer::member(&member.id);
    match vuuut_db::repos::metafields::write_values(&state.db, &member.id, &writes, &writer).await {
        Ok(_) => get_metafields(State(state), headers).await,
        Err(e) => api_error(StatusCode::BAD_REQUEST, &e.message(), "BadRequestError"),
    }
}

/// The public view of an offer, which Portal reads to show the discounted
/// price. Ghost's `offers-public` shape: only what a buyer needs.
///
/// Shared with the Content API's `offers/{id}`, which is the route Portal
/// actually calls — the two must not drift, or the offer screen would render
/// differently depending on which one answered.
pub(crate) fn offer_public_json(offer: &vuuut_db::repos::offers::Offer) -> Value {
    json!({
        "id": offer.id,
        "display_title": offer.portal_title.clone().unwrap_or_default(),
        "display_description": offer.portal_description.clone().unwrap_or_default(),
        "type": offer.discount_type.clone().unwrap_or_default(),
        "cadence": offer.interval.clone().unwrap_or_default(),
        "amount": offer.discount_amount.unwrap_or(0),
        "duration": offer.duration.clone().unwrap_or_default(),
        "duration_in_months": offer.duration_in_months,
        "currency": offer.currency,
        "status": offer.status(),
        "redemption_type": offer.redemption_type.clone().unwrap_or_else(|| "signup".into()),
        "tier": { "id": offer.product_id },
    })
}

/// Only an offer still being redeemed resolves — an archived code must not.
async fn read_offer(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let offer = vuuut_db::repos::offers::find_by_id(&state.db, &id).await.ok().flatten();
    let Some(offer) = offer.filter(|o| o.active) else {
        return api_error(StatusCode::NOT_FOUND, "Offer not found.", "NotFoundError");
    };
    private_json(StatusCode::OK, json!({ "offers": [offer_public_json(&offer)] }))
}

/// The offers Portal may put in front of *this* member.
///
/// Only retention offers, and only for someone paying: Portal asks for these
/// on boot when `member.paid`, then uses them to make a cancelling subscriber
/// a discounted counter-offer on `#/portal/account/plans`. A signup offer has
/// no place here — it is for people who are not members yet.
async fn get_member_offers(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(member) = current_member(&state, &headers).await else {
        return private_json(StatusCode::OK, json!({ "offers": [] }));
    };
    if member.status == "free" {
        return private_json(StatusCode::OK, json!({ "offers": [] }));
    }
    let offers = vuuut_db::repos::offers::list(&state.db).await.unwrap_or_default();
    let items: Vec<Value> = offers
        .iter()
        .filter(|o| o.active && o.redemption_type.as_deref() == Some("retention"))
        .map(offer_public_json)
        .collect();
    private_json(StatusCode::OK, json!({ "offers": items }))
}

/// `POST /members/api/feedback` — one score for one post.
///
/// A reader who clicks both buttons in the same email, or changes their mind
/// later, should end up with the score they chose last rather than two rows,
/// so this upserts on the member/post pair.
async fn add_feedback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
    axum::Json(body): axum::Json<Value>,
) -> Response {
    // Session first, then the signed link — Ghost runs the same two in that
    // order, so a member reading their own newsletter while signed in is
    // identified by the session even if the link's tokens are stale.
    let member = match current_member(&state, &headers).await {
        Some(m) => Some(m),
        None => auth_member_by_uuid(&state, &params).await,
    };
    let Some(member) = member else {
        return api_error(
            StatusCode::UNAUTHORIZED,
            "You must be signed in to leave feedback.",
            "UnauthorizedError",
        );
    };

    let entry = body
        .get("feedback")
        .and_then(|f| f.as_array())
        .and_then(|a| a.first())
        .or(body.get("feedback"));
    let post_id = entry.and_then(|e| e.get("post_id")).and_then(|v| v.as_str()).unwrap_or_default();
    let score = entry.and_then(|e| e.get("score")).and_then(|v| v.as_i64()).unwrap_or(-1);
    if post_id.is_empty() || !(0..=1).contains(&score) {
        return api_error(
            StatusCode::BAD_REQUEST,
            "Feedback needs a post and a score of 0 or 1.",
            "BadRequestError",
        );
    }

    // The post has to exist; a feedback row pointing at nothing would break
    // the foreign key and tell us nothing anyway.
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM posts WHERE id = ?")
        .bind(post_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();
    if exists.is_none() {
        return api_error(StatusCode::NOT_FOUND, "Post not found.", "NotFoundError");
    }

    let now = now_rfc3339();
    let id = ids::new_id();
    let saved = sqlx::query(
        vuuut_db::dialect::sql("INSERT INTO members_feedback (id, score, member_id, post_id, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?) \
         ON CONFLICT (member_id, post_id) DO UPDATE SET score = excluded.score, updated_at = excluded.updated_at"),
    )
    .bind(&id)
    .bind(score)
    .bind(&member.id)
    .bind(post_id)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await;
    if saved.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not save your feedback.",
            "InternalServerError",
        );
    }
    // Read the id back: when the upsert hit an existing row, the one minted
    // above was never used, and reporting it would name a record that is not
    // there.
    let stored: Option<(String, String)> =
        sqlx::query_as("SELECT id, created_at FROM members_feedback WHERE member_id = ? AND post_id = ?")
            .bind(&member.id)
            .bind(post_id)
            .fetch_optional(&state.db)
            .await
            .ok()
            .flatten();
    let (id, created_at) = stored.unwrap_or((id, now));
    private_json(
        StatusCode::CREATED,
        json!({ "feedback": [{
            "id": id,
            "score": score,
            "post_id": post_id,
            "member_id": member.id,
            "created_at": created_at,
        }] }),
    )
}

/// A visitor opened a recommended site from `#/portal/recommendations`.
async fn recommendation_clicked(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    record_recommendation_event(&state, &headers, &id, "recommendation_click_events").await
}

/// A visitor took the one-click subscribe on a recommended site.
async fn recommendation_subscribed(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    record_recommendation_event(&state, &headers, &id, "recommendation_subscribe_events").await
}

/// Both beacons record the same three columns into their own table.
///
/// `member_id` stays null for a visitor who is not signed in — the event is
/// still worth having, and Ghost's column is nullable for exactly that. An
/// unknown recommendation id is dropped rather than refused: a beacon cannot
/// read the answer, so an error would only be noise.
async fn record_recommendation_event(
    state: &AppState,
    headers: &HeaderMap,
    recommendation_id: &str,
    table: &str,
) -> Response {
    let known: Option<String> = sqlx::query_scalar("SELECT id FROM recommendations WHERE id = ?")
        .bind(recommendation_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();
    if known.is_some() {
        let member_id = current_member(state, headers).await.map(|m| m.id);
        let _ = sqlx::query(&format!(
            "INSERT INTO {table} (id, recommendation_id, member_id, created_at) VALUES (?, ?, ?, ?)"
        ))
        .bind(ids::new_id())
        .bind(recommendation_id)
        .bind(member_id)
        .bind(now_rfc3339())
        .execute(&state.db)
        .await;
    }
    no_content()
}

async fn integrity_token(State(state): State<AppState>) -> Response {
    let expiry = chrono::Utc::now().timestamp_millis() + INTEGRITY_TOKEN_MS;
    let nonce = ids::random_hex(16);
    let payload = format!("{expiry}:{nonce}");
    let sig = hmac_sha256_hex(&theme_secret(&state), &payload);
    private_text(StatusCode::OK, format!("{payload}:{sig}"))
}

fn integrity_token_valid(state: &AppState, token: &str) -> bool {
    let parts: Vec<&str> = token.split(':').collect();
    if parts.len() != 3 {
        return false;
    }
    let Ok(expiry) = parts[0].parse::<i64>() else {
        return false;
    };
    let expected = hmac_sha256_hex(&theme_secret(state), &format!("{}:{}", parts[0], parts[1]));
    secure_eq(&expected, parts[2]) && chrono::Utc::now().timestamp_millis() <= expiry
}

// ---------------------------------------------------------------------------
// POST /members/api/send-magic-link
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct MagicLinkRequest {
    email: String,
    #[serde(rename = "emailType")]
    email_type: Option<String>,
    name: Option<String>,
    newsletters: Option<Vec<Value>>,
    redirect: Option<String>,
    #[serde(rename = "integrityToken")]
    integrity_token: Option<String>,
    /// The pages Portal saw this visitor on, newest last. Portal keeps them
    /// in local storage and posts them with the signup; they are what a
    /// signup's attribution is worked out from.
    #[serde(rename = "urlHistory")]
    url_history: Option<Value>,
    /// Portal's honeypot field; a real browser leaves it empty.
    honeypot: Option<String>,
}

/// Issue a magic link for signup or signin.
///
/// Ghost always answers 201 here regardless of whether the address is already
/// a member, because a different answer for known and unknown emails turns
/// this endpoint into a membership oracle. We keep that behaviour, and so the
/// member row is only created when the link is *used*, not when it is sent.
async fn send_magic_link(
    State(state): State<AppState>,
    crate::brute::ClientAddr(peer): crate::brute::ClientAddr,
    headers: axum::http::HeaderMap,
    axum::Json(req): axum::Json<MagicLinkRequest>,
) -> Response {
    if req.honeypot.as_deref().is_some_and(|h| !h.is_empty()) {
        // Silently succeed: a bot gets no signal either way.
        return private_json(StatusCode::CREATED, json!({}));
    }
    match &req.integrity_token {
        Some(t) if integrity_token_valid(&state, t) => {}
        _ => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "Your request has expired, please reload the page and try again.",
                "BadRequestError",
            )
        }
    }

    let email = req.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return api_error(StatusCode::BAD_REQUEST, "Please enter a valid email address.", "BadRequestError");
    }

    // Ghost's `membersAuth` budget, keyed on the address and ignoring IP: this
    // endpoint sends mail to whoever is named, so the thing to limit is how
    // much mail one address can be made to receive, however many addresses the
    // sender comes from. The integrity token above stops casual abuse; this
    // stops a determined run. Only reached once the address parses, so a
    // malformed request cannot consume somebody else's budget.
    let ip = crate::brute::client_ip_for(&state, &headers, peer);
    for (key, budget) in [
        (format!("{email}login"), &crate::brute::MEMBER_LOGIN),
        (format!("/members/api/send-magic-link:{ip}"), &crate::brute::GLOBAL_BLOCK),
    ] {
        if let Err(blocked) = crate::brute::check(&state.db, &key, budget).await {
            let mut response = api_error(
                StatusCode::TOO_MANY_REQUESTS,
                &blocked.message(),
                "TooManyRequestsError",
            );
            if let Ok(value) = blocked.retry_after_secs().to_string().parse() {
                response.headers_mut().insert(axum::http::header::RETRY_AFTER, value);
            }
            return response;
        }
    }

    let existing = member_by_email(&state, &email).await;
    let signup_access = state
        .settings
        .get_str("members_signup_access")
        .unwrap_or_else(|| "all".into());
    let requested_type = req.email_type.as_deref().unwrap_or("signin");

    // An unknown email asking to sign in is really a signup, and vice versa —
    // Ghost resolves the action from the member's existence, not the client's
    // claim, so a stale Portal tab cannot create duplicates.
    let action = if existing.is_some() { "signin" } else { "signup" };

    if action == "signup" && signup_access != "all" {
        // Invite-only or members-off: don't create, don't leak. Ghost returns
        // an error here only for the explicit signup case.
        return api_error(
            StatusCode::BAD_REQUEST,
            "This site is invite-only, contact the owner for access.",
            "BadRequestError",
        );
    }

    // Settings → Membership → Spam filters, and the Security module's
    // built-in disposable-address list. Only signups are checked: a member
    // who already has an account keeps it (and their ability to sign in) if
    // their domain is blocked later, which is how Ghost treats the list.
    //
    // Both lists are behind one call so the two cannot drift apart and so
    // there is one place to add a third. The *caller* is told only that the
    // address was not accepted — which list caught them is logged and not
    // returned, because telling a spammer which filter fired is telling them
    // which address to try next.
    if action == "signup" {
        if let Some(reason) = crate::firewall::signup_email_refused(&state, &email) {
            tracing::debug!("members: refused a signup caught by {reason}");
            return api_error(
                StatusCode::BAD_REQUEST,
                "Signups from that email domain are not allowed.",
                "BadRequestError",
            );
        }
    }

    // Settings → Security → spam: require a signup to come from this site.
    // Off by default, because a site that embeds its signup form elsewhere
    // has a legitimate reason for cross-origin signups — but a site that does
    // not is otherwise accepting signups posted from anywhere at all.
    if action == "signup"
        && crate::firewall::signup_same_origin_required(&state)
        && !crate::forms::same_origin(&headers, &state.site_url())
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "That signup did not come from this site.",
            "BadRequestError",
        );
    }

    let token = ids::random_hex(32);
    // The token row's own id, which is what Portal is handed as `otcRef`.
    let token_id = ids::new_id();
    // A sign-in code only when the install asks for one, and only for the
    // flows a member would be typing it into: a subscription confirmation is
    // not a sign-in.
    let code = (otc_enabled(&state) && matches!(action, "signin" | "signup"))
        .then(|| one_time_code(&state, &token));
    let data = json!({
        "email": email,
        "action": action,
        "name": req.name,
        "newsletters": req.newsletters,
        "redirect": req.redirect,
        "requested_type": requested_type,
        // Carried through the token rather than resolved now: the member row
        // is only created when the link is used, and that is where a signup
        // is recorded.
        "url_history": req.url_history,
    });
    let now = now_rfc3339();
    if let Err(e) = sqlx::query(
        "INSERT INTO tokens (id, token, uuid, data, created_at, updated_at, used_count, otc_used_count) \
         VALUES (?, ?, ?, ?, ?, ?, 0, 0)",
    )
    .bind(&token_id)
    .bind(&token)
    .bind(ids::uuid_v4())
    .bind(data.to_string())
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    {
        tracing::error!("members: could not store magic link token: {e}");
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to send magic link email",
            "InternalServerError",
        );
    }

    let mut link = format!("{}/members/?token={token}&action={action}", state.site_url());
    if let Some(r) = req.redirect.as_deref().filter(|r| !r.is_empty()) {
        link.push_str(&format!(
            "&r={}",
            percent_encoding::utf8_percent_encode(r, percent_encoding::NON_ALPHANUMERIC)
        ));
    }

    // Deliver off the request path. An SMTP handshake can take seconds, and
    // Portal holds its spinner until this responds; worse, letting delivery
    // time leak into the response would undo the uniform answer above, since
    // a send to a real mailbox and a send that bounces take different times.
    // Failures are logged — Settings → Emails has a test button that reports
    // transport errors synchronously, which is the right place to debug them.
    let bg = state.clone();
    let code_bg = code.clone();
    let (email_bg, action_bg, link_bg) = (email.clone(), action.to_string(), link.clone());
    tokio::spawn(async move {
        if let Err(e) = send_magic_link_email(&bg, &email_bg, &action_bg, &link_bg, code_bg.as_deref()).await {
            tracing::error!(
                "members: could not send {action_bg} email to {email_bg}: {}",
                e.message()
            );
        }
    });

    // `otcRef` is what Portal posts back with the code. It names the token
    // without being the token: holding it is not enough to sign in, which is
    // the whole point of a second factor arriving by email.
    private_json(StatusCode::CREATED, json!({"otcRef": code.as_ref().map(|_| token_id.clone())}))
}

/// How many wrong codes a single link will tolerate before it is spent.
const OTC_MAX_ATTEMPTS: i64 = 5;

/// The six-digit code for a magic-link token.
///
/// Derived rather than stored: it is an HMAC of the token under the site's
/// own `members_otc_secret`, reduced to six digits. Nothing extra has to be
/// kept, the code cannot be read out of the database, and it is only as
/// guessable as five attempts against a 24-hour token allow.
fn one_time_code(state: &AppState, token: &str) -> String {
    let secret = state
        .settings
        .get_str("members_otc_secret")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| theme_secret(state));
    let digest = hmac_sha256_hex(&secret, &format!("otc:{token}"));
    // The first 32 bits of the digest, modulo a million: a uniform six
    // digits, zero-padded so the length never gives anything away.
    let bits = u32::from_str_radix(&digest[..8], 16).unwrap_or(0);
    format!("{:06}", bits % 1_000_000)
}

/// The code for a token, for the test that signs in with one. A test cannot
/// read the emailed code, and deriving it a second way in the test would
/// prove only that the test agrees with itself.
#[doc(hidden)]
pub fn one_time_code_for_test(state: &AppState, token: &str) -> String {
    one_time_code(state, token)
}

/// Whether this install signs members in with a code as well as a link.
fn otc_enabled(state: &AppState) -> bool {
    state.settings.get_bool("members_email_otc_enabled")
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct VerifyOtcRequest {
    #[serde(rename = "otcRef")]
    otc_ref: Option<String>,
    otc: Option<String>,
    #[serde(rename = "integrityToken")]
    integrity_token: Option<String>,
    redirect: Option<String>,
}

/// `POST /members/api/verify-otc` — sign in with the code from the email.
///
/// The same outcome as following the link: the token is burned and a session
/// cookie is set. Which is why it is held to the same conditions — single
/// use, 24 hours — and why a wrong code costs an attempt.
async fn verify_otc(
    State(state): State<AppState>,
    axum::Json(req): axum::Json<VerifyOtcRequest>,
) -> Response {
    match &req.integrity_token {
        Some(t) if integrity_token_valid(&state, t) => {}
        _ => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "Your request has expired, please reload the page and try again.",
                "BadRequestError",
            )
        }
    }
    let (Some(reference), Some(submitted)) = (req.otc_ref.as_deref(), req.otc.as_deref()) else {
        return api_error(StatusCode::BAD_REQUEST, "A verification code is required.", "BadRequestError");
    };
    let submitted: String = submitted.chars().filter(char::is_ascii_digit).collect();

    let row = sqlx::query_as::<_, (String, String, String, i64, i64, String)>(
        "SELECT id, token, data, used_count, otc_used_count, created_at FROM tokens WHERE id = ? LIMIT 1",
    )
    .bind(reference)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten();
    // One answer for every way this can fail, so the endpoint cannot be used
    // to tell a real reference from a made-up one.
    let refused = || api_error(StatusCode::UNAUTHORIZED, "That code is not valid.", "UnauthorizedError");
    let Some((token_id, token, data, used_count, attempts, created_at)) = row else {
        return refused();
    };
    if used_count > 0 || attempts >= OTC_MAX_ATTEMPTS {
        return refused();
    }
    let expired = chrono::NaiveDateTime::parse_from_str(&created_at, "%Y-%m-%d %H:%M:%S")
        .map(|t| chrono::Utc::now().naive_utc().signed_duration_since(t).num_seconds() > MAGIC_TOKEN_VALIDITY_SECS)
        .unwrap_or(false);
    if expired {
        return refused();
    }
    if !secure_eq(&one_time_code(&state, &token), &submitted) {
        // The attempt is counted whether or not the code was right, so a
        // guessing run runs out rather than continuing indefinitely.
        let _ = sqlx::query("UPDATE tokens SET otc_used_count = otc_used_count + 1, updated_at = ? WHERE id = ?")
            .bind(now_rfc3339())
            .bind(&token_id)
            .execute(&state.db)
            .await;
        return refused();
    }

    let data: Value = serde_json::from_str(&data).unwrap_or(Value::Null);
    let email = data.get("email").and_then(|e| e.as_str()).unwrap_or("").to_string();
    if email.is_empty() {
        return refused();
    }
    let name = data.get("name").and_then(|n| n.as_str()).map(str::to_owned);
    let requested_newsletters = data.get("newsletters").cloned().unwrap_or(Value::Null);
    let url_history = data.get("url_history").cloned().unwrap_or(Value::Null);

    // Burned before the session is issued, the same way the link is, so two
    // submissions cannot race two signups through.
    let consumed = sqlx::query(
        "UPDATE tokens SET used_count = used_count + 1, first_used_at = ?, updated_at = ? WHERE id = ? AND used_count = 0",
    )
    .bind(now_rfc3339())
    .bind(now_rfc3339())
    .bind(&token_id)
    .execute(&state.db)
    .await;
    if !consumed.is_ok_and(|result| result.rows_affected() == 1) {
        return refused();
    }

    let member = match member_by_email(&state, &email).await {
        Some(m) => {
            let _ = crate::members::events::record_login(&state, &m.id).await;
            m
        }
        None => {
            let attribution = crate::members::events::attribution_from_history(&state, &url_history).await;
            match create_member(&state, &email, name.as_deref(), &requested_newsletters, &attribution).await {
                Some(m) => m,
                None => return refused(),
            }
        }
    };
    let _ = sqlx::query("UPDATE members SET last_seen_at = ?, updated_at = ? WHERE id = ?")
        .bind(now_rfc3339())
        .bind(now_rfc3339())
        .bind(&member.id)
        .execute(&state.db)
        .await;

    (
        StatusCode::OK,
        [
            (header::SET_COOKIE, set_cookie_header(&state, &member.transient_id)),
            (header::CACHE_CONTROL, "private, no-store".to_string()),
        ],
        axum::Json(json!({"success": true, "redirect": req.redirect})),
    )
        .into_response()
}

/// Render and deliver the magic-link email for `action`.
///
/// When delivery fails in development the link is written to the log, so a
/// blocked outbound port 25 or an unconfigured relay does not make signin
/// impossible to exercise locally. That never happens outside development: a
/// magic link grants access to the account it names, and logs get shipped
/// and retained far more widely than anyone intends.
async fn send_magic_link_email(
    state: &AppState,
    email: &str,
    action: &str,
    link: &str,
    code: Option<&str>,
) -> vuuut_core::Result<()> {
    let site_url = state.site_url();
    let site_title = state.settings.get_str("title").unwrap_or_else(|| vuuut_core::DEFAULT_SITE_TITLE.into());
    let accent = state.settings.get_str("accent_color").unwrap_or_default();
    let domain = vuuut_mail::site_domain(&site_url);

    let kind = vuuut_mail::templates::LinkType::from_action(action);
    let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &site_title, &site_url);
    let msg = vuuut_mail::Message {
        to: email.to_string(),
        subject: match code {
            Some(code) => kind.subject_with_code(&site_title, code),
            None => kind.subject(&site_title),
        },
        html: vuuut_mail::templates::magic_link_html(kind, &site_title, &domain, email, link, &accent, code),
        text: vuuut_mail::templates::magic_link_text(kind, &site_title, &domain, email, link, code),
    };
    match vuuut_mail::send(&cfg, &msg).await {
        Ok(()) => Ok(()),
        Err(e) if state.config.env == "development" => {
            tracing::warn!(
                "members: {action} email to {email} could not be delivered ({}) — use this link to continue: {link}",
                e.message()
            );
            Ok(())
        }
        Err(e) => Err(e),
    }
}

// ---------------------------------------------------------------------------
// GET /members/?token=...  — the magic-link landing
// ---------------------------------------------------------------------------

/// Exchange a magic-link token for a session cookie, then bounce to the site.
///
/// Ghost appends `success=true` and the original `action` to the redirect, and
/// Portal reads those on load to decide whether to pop the "you're in" notice
/// — which is why the query string matters as much as the cookie.
async fn magic_link_landing(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let site_url = state.site_url();
    let Some(token) = params.get("token") else {
        return Redirect::to(&format!("{site_url}/")).into_response();
    };

    let row = sqlx::query_as::<_, (String, String, i64, String)>(
        "SELECT id, data, used_count, created_at FROM tokens WHERE token = ? LIMIT 1",
    )
    .bind(token)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten();

    let fail = |code: &str| {
        Redirect::to(&format!("{site_url}/?success=false&errorCode={code}")).into_response()
    };

    let Some((token_id, data, used_count, created_at)) = row else {
        return fail("InvalidLink");
    };
    // Single use, like Ghost's single-use-token-provider: a link that already
    // created a session must not create another if it leaks from an inbox.
    if used_count > 0 {
        return fail("TokenExpired");
    }
    let expired = chrono::NaiveDateTime::parse_from_str(&created_at, "%Y-%m-%d %H:%M:%S")
        .map(|t| chrono::Utc::now().naive_utc().signed_duration_since(t).num_seconds() > MAGIC_TOKEN_VALIDITY_SECS)
        .unwrap_or(false);
    if expired {
        return fail("TokenExpired");
    }

    let data: Value = serde_json::from_str(&data).unwrap_or(Value::Null);
    let email = data.get("email").and_then(|e| e.as_str()).unwrap_or("").to_string();
    if email.is_empty() {
        return fail("InvalidLink");
    }
    let action = data.get("action").and_then(|a| a.as_str()).unwrap_or("signin").to_string();
    let name = data.get("name").and_then(|n| n.as_str()).map(|s| s.to_string());
    let requested_newsletters = data.get("newsletters").cloned().unwrap_or(Value::Null);
    let url_history = data.get("url_history").cloned().unwrap_or(Value::Null);

    // Burn the token before issuing the session, so a double-click cannot
    // race two signups through.
    let consumed = sqlx::query("UPDATE tokens SET used_count = used_count + 1, first_used_at = ?, updated_at = ? WHERE id = ? AND used_count = 0")
        .bind(now_rfc3339())
        .bind(now_rfc3339())
        .bind(&token_id)
        .execute(&state.db)
        .await;
    if !consumed.is_ok_and(|result|result.rows_affected()==1) { return fail("TokenExpired"); }

    let member = match member_by_email(&state, &email).await {
        Some(m) => {
            // An existing member following a magic link is signing in, which
            // is the one thing that makes a login timeline possible: there
            // is no password here to count attempts of.
            if let Err(e) = crate::members::events::record_login(&state, &m.id).await {
                tracing::warn!("members: could not record the signin for {email}: {}", e.message());
            }
            m
        }
        None => {
            let attribution = crate::members::events::attribution_from_history(&state, &url_history).await;
            match create_member(&state, &email, name.as_deref(), &requested_newsletters, &attribution).await {
                Some(m) => m,
                None => return fail("InvalidLink"),
            }
        }
    };

    let _ = sqlx::query("UPDATE members SET last_seen_at = ?, updated_at = ? WHERE id = ?")
        .bind(now_rfc3339())
        .bind(now_rfc3339())
        .bind(&member.id)
        .execute(&state.db)
        .await;

    // `r` is attacker-influencable (it rides in the emailed URL), so only
    // honour it when it points back at this site.
    let referrer = params
        .get("r")
        .filter(|r| r.starts_with(&site_url))
        .cloned()
        .unwrap_or_else(|| format!("{site_url}/"));
    let sep = if referrer.contains('?') { '&' } else { '?' };
    let target = format!("{referrer}{sep}action={action}&success=true");

    (
        StatusCode::FOUND,
        [
            (header::SET_COOKIE, set_cookie_header(&state, &member.transient_id)),
            (header::LOCATION, target),
        ],
    )
        .into_response()
}

/// Create a free member, subscribing them to the newsletters Portal asked for
/// — or to every `subscribe_on_signup` newsletter when it asked for none,
/// which is Ghost's default for a bare signup.
async fn create_member(
    state: &AppState,
    email: &str,
    name: Option<&str>,
    requested_newsletters: &Value,
    attribution: &crate::members::events::Attribution,
) -> Option<Member> {
    let id = ids::new_id();
    let now = now_rfc3339();
    let transient_id = ids::uuid_v4();
    sqlx::query(
        "INSERT INTO members (id, uuid, transient_id, email, name, status, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, 'free', ?, ?)",
    )
    .bind(&id)
    .bind(ids::uuid_v4())
    .bind(&transient_id)
    .bind(email)
    .bind(name)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    .ok()?;

    // `member` is Ghost's source for a signup the visitor made themselves,
    // as against `import` or `admin`. The attribution beside it is which
    // page they were reading when they did.
    if let Err(e) = crate::members::events::record_signup(state, &id, "member", attribution).await {
        tracing::warn!("members: could not record the signup for {email}: {}", e.message());
    }

    let ids_requested: Vec<String> = requested_newsletters
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|n| n.get("id").and_then(|i| i.as_str()).map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();

    let newsletter_ids: Vec<String> = if ids_requested.is_empty() {
        sqlx::query_scalar::<_, String>(
            "SELECT id FROM newsletters WHERE status = 'active' AND subscribe_on_signup = 1 ORDER BY sort_order ASC",
        )
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
    } else {
        ids_requested
    };
    for nid in newsletter_ids {
        let _ = sqlx::query(
            "INSERT INTO members_newsletters (id, member_id, newsletter_id, status) VALUES (?, ?, ?, 'confirmed')",
        )
        .bind(ids::new_id())
        .bind(&id)
        .bind(&nid)
        .execute(&state.db)
        .await;
    }

    // Automations are triggered by membership starting, so this is the one
    // place a signup can enrol someone. It runs after the newsletter
    // subscriptions are written, because whether the member wants updates at
    // all is read from them.
    crate::automations::engine::trigger_for_member(state, &id).await;

    // Tell the integrations. This is the signup every "new member" trigger
    // is really waiting on — the admin's own form fired one and this path,
    // the one real readers come through, did not.
    crate::webhooks::fire_member(
        state,
        "member.added",
        &id,
        email,
        name.unwrap_or_default(),
        json!({}),
    );

    member_by_email(state, email).await
}

// ---------------------------------------------------------------------------
// session
// ---------------------------------------------------------------------------

/// Portal calls this to learn whether anyone is signed in, and forwards the
/// body to Stripe endpoints as proof of identity. Ghost returns a JWT signed
/// with the members keypair; Vuuut signs with the theme secret, since
/// nothing but this server verifies it.
async fn get_identity(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(member) = current_member(&state, &headers).await else {
        return no_content();
    };
    let header = json!({ "alg": "HS256", "typ": "JWT" });
    let claims = json!({
        "sub": member.email,
        "aud": state.site_url(),
        "iat": chrono::Utc::now().timestamp(),
        "exp": chrono::Utc::now().timestamp() + 600,
    });
    let b64 = |v: &Value| base64_url_nopad::encode(v.to_string().as_bytes());
    let payload = format!("{}.{}", b64(&header), b64(&claims));
    let sig = hmac_sha256_hex(&theme_secret(&state), &payload);
    private_text(StatusCode::OK, format!("{payload}.{sig}"))
}

/// Sign out. Rotating `transient_id` is what makes "sign out of all devices"
/// work: every other signed cookie still names the old id, which now matches
/// no row.
///
/// The body is read as a raw string because Portal sends signout both with and
/// without a JSON body, and a typed extractor would reject the empty case.
async fn delete_session(State(state): State<AppState>, headers: HeaderMap, body: String) -> Response {
    let all = serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|v| v.get("all").and_then(|a| a.as_bool()))
        .unwrap_or(false);
    if all {
        if let Some(member) = current_member(&state, &headers).await {
            let _ = sqlx::query("UPDATE members SET transient_id = ?, updated_at = ? WHERE id = ?")
                .bind(ids::uuid_v4())
                .bind(now_rfc3339())
                .bind(&member.id)
                .execute(&state.db)
                .await;
        }
    }
    (
        StatusCode::OK,
        [
            (header::SET_COOKIE, clear_cookie_header(&state)),
            (header::CACHE_CONTROL, "private, no-cache, no-store".to_string()),
        ],
        "",
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// member data
// ---------------------------------------------------------------------------

async fn get_member(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match current_member(&state, &headers).await {
        Some(m) => {
            let body = member_json(&state, &m).await;
            private_json(StatusCode::OK, body)
        }
        None => no_content(),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct UpdateMemberRequest {
    name: Option<String>,
    newsletters: Option<Vec<Value>>,
    #[serde(rename = "enable_comment_notifications")]
    enable_comment_notifications: Option<bool>,
    subscribed: Option<bool>,
}

/// Portal's account screen posts the whole form back here.
async fn update_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::Json(req): axum::Json<UpdateMemberRequest>,
) -> Response {
    let Some(member) = current_member(&state, &headers).await else {
        return api_error(StatusCode::UNAUTHORIZED, "You must be signed in.", "UnauthorizedError");
    };
    if let Some(name) = &req.name {
        let _ = sqlx::query("UPDATE members SET name = ?, updated_at = ? WHERE id = ?")
            .bind(name)
            .bind(now_rfc3339())
            .bind(&member.id)
            .execute(&state.db)
            .await;
    }
    if let Some(flag) = req.enable_comment_notifications {
        let _ = sqlx::query("UPDATE members SET enable_comment_notifications = ?, updated_at = ? WHERE id = ?")
            .bind(flag)
            .bind(now_rfc3339())
            .bind(&member.id)
            .execute(&state.db)
            .await;
    }
    if let Some(list) = &req.newsletters {
        set_member_newsletters(&state, &member.id, list).await;
    } else if req.subscribed == Some(false) {
        set_member_newsletters(&state, &member.id, &[]).await;
    }

    // Re-read so the response reflects what was actually stored.
    match member_by_transient_id(&state, &member.transient_id).await {
        Some(m) => {
            let body = member_json(&state, &m).await;
            private_json(StatusCode::OK, body)
        }
        None => no_content(),
    }
}

/// Replace a member's subscriptions with exactly `list`.
async fn set_member_newsletters(state: &AppState, member_id: &str, list: &[Value]) {
    // What they were subscribed to before, so the change can be recorded as
    // the two events it is rather than as a wholesale replacement. An
    // unsubscribe is the interesting half, and a delete-then-insert leaves
    // no trace of it.
    let before: std::collections::HashSet<String> =
        sqlx::query_scalar::<_, String>("SELECT newsletter_id FROM members_newsletters WHERE member_id = ?")
            .bind(member_id)
            .fetch_all(&state.db)
            .await
            .unwrap_or_default()
            .into_iter()
            .collect();
    let _ = sqlx::query("DELETE FROM members_newsletters WHERE member_id = ?")
        .bind(member_id)
        .execute(&state.db)
        .await;
    let mut after = std::collections::HashSet::new();
    for n in list {
        let Some(nid) = n.get("id").and_then(|i| i.as_str()) else {
            continue;
        };
        let _ = sqlx::query(
            "INSERT INTO members_newsletters (id, member_id, newsletter_id, status) VALUES (?, ?, ?, 'confirmed')",
        )
        .bind(ids::new_id())
        .bind(member_id)
        .bind(nid)
        .execute(&state.db)
        .await;
        after.insert(nid.to_string());
    }
    for subscribed in after.difference(&before) {
        let _ = crate::members::events::record_newsletter_change(state, member_id, Some(subscribed), true, "member").await;
    }
    for unsubscribed in before.difference(&after) {
        let _ =
            crate::members::events::record_newsletter_change(state, member_id, Some(unsubscribed), false, "member").await;
    }
}

/// The unsubscribe-link flow: authenticated by `uuid` plus an HMAC `key`
/// rather than a session, because it is followed from an email client where no
/// cookie exists. Ghost derives the key from `members_email_auth_secret`.
pub(crate) fn newsletter_key(state: &AppState, uuid: &str) -> String {
    let secret = state
        .settings
        .get_str("members_email_auth_secret")
        .unwrap_or_else(|| theme_secret(state));
    hmac_sha256_hex(&secret, uuid)
}

async fn auth_member_by_uuid(state: &AppState, params: &HashMap<String, String>) -> Option<Member> {
    let uuid = params.get("uuid")?;
    let key = params.get("key")?;
    if !secure_eq(&newsletter_key(state, uuid), key) {
        return None;
    }
    member_by_uuid(state, uuid).await
}

async fn get_member_newsletters(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let Some(member) = auth_member_by_uuid(&state, &params).await else {
        return api_error(StatusCode::UNAUTHORIZED, "Invalid unsubscribe link.", "UnauthorizedError");
    };
    let newsletters = member_newsletters(&state, &member.id).await;
    private_json(
        StatusCode::OK,
        json!({
            "email": member.email,
            "name": member.name,
            "newsletters": newsletters,
            "enable_comment_notifications": member.enable_comment_notifications,
            "status": member.status,
        }),
    )
}

async fn put_member_newsletters(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
    axum::Json(req): axum::Json<UpdateMemberRequest>,
) -> Response {
    let Some(member) = auth_member_by_uuid(&state, &params).await else {
        return api_error(StatusCode::UNAUTHORIZED, "Invalid unsubscribe link.", "UnauthorizedError");
    };
    if let Some(list) = &req.newsletters {
        set_member_newsletters(&state, &member.id, list).await;
    }
    if let Some(flag) = req.enable_comment_notifications {
        let _ = sqlx::query("UPDATE members SET enable_comment_notifications = ?, updated_at = ? WHERE id = ?")
            .bind(flag)
            .bind(now_rfc3339())
            .bind(&member.id)
            .execute(&state.db)
            .await;
    }
    let newsletters = member_newsletters(&state, &member.id).await;
    private_json(
        StatusCode::OK,
        json!({
            "email": member.email,
            "name": member.name,
            "newsletters": newsletters,
            "enable_comment_notifications": member.enable_comment_notifications,
            "status": member.status,
        }),
    )
}

/// Ghost removes the address from its bulk-mail suppression list here. There
/// is no suppression list in Vuuut, so report success — the member's
/// subscriptions are already the only thing gating delivery.
async fn delete_suppression(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(member) = current_member(&state, &headers).await else {
        return api_error(StatusCode::UNAUTHORIZED, "You must be signed in.", "UnauthorizedError");
    };
    if crate::newsletters::events::remove_suppression(&state, &member.email).await.is_err() {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "Could not remove suppression.", "InternalServerError");
    }
    private_json(StatusCode::OK, json!({}))
}

/// Minimal unpadded base64url, for the identity JWT.
mod base64_url_nopad {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

    pub fn encode(input: &[u8]) -> String {
        let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
        for chunk in input.chunks(3) {
            let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
            let n = u32::from_be_bytes([0, b[0], b[1], b[2]]);
            let idx = [(n >> 18) & 63, (n >> 12) & 63, (n >> 6) & 63, n & 63];
            for (i, v) in idx.iter().enumerate() {
                if i <= chunk.len() {
                    out.push(ALPHABET[*v as usize] as char);
                }
            }
        }
        out
    }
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

fn scheduled_gift_date(date:Option<&str>,timezone:&str)->std::result::Result<Option<String>,String>{
    use chrono::TimeZone;
    let Some(date)=date.filter(|d|!d.is_empty())else{return Ok(None)};
    let zone:chrono_tz::Tz=timezone.parse().unwrap_or(chrono_tz::UTC);
    let selected=chrono::NaiveDate::parse_from_str(date,"%Y-%m-%d").map_err(|_|"Choose a valid gift delivery date".to_string())?;
    let today=chrono::Utc::now().with_timezone(&zone).date_naive();
    let days=selected.signed_duration_since(today).num_days();
    if !(0..=365).contains(&days){return Err("Choose today or a date within the next 365 days".into())}
    if days==0{return Ok(None)}
    let at=zone.from_local_datetime(&selected.and_hms_opt(9,0,0).unwrap()).earliest().ok_or_else(||"Invalid local delivery time".to_string())?;
    Ok(Some(at.with_timezone(&chrono::Utc).format("%Y-%m-%d %H:%M:%S").to_string()))
}
/// Native worker with persistent retry state. A process restart does not lose a delivery.
pub fn spawn_gift_delivery(state:AppState){tokio::spawn(async move{loop{deliver_due_gifts(&state).await;if let Err(e)=send_due_gift_reminders(&state).await{tracing::warn!("Gift reminders: {}",e.message());}tokio::time::sleep(std::time::Duration::from_secs(30)).await;}});}
pub(crate) async fn deliver_due_gifts(state:&AppState){
    let due=sqlx::query_scalar::<_,String>(vuuut_db::dialect::sql("SELECT token FROM gift_jobs WHERE kind='deliver' AND sent_at IS NULL AND attempts<12 AND datetime(due_at)<=datetime('now') AND (claimed_at IS NULL OR datetime(claimed_at)<datetime('now','-5 minutes')) LIMIT 50"))
        .fetch_all(&state.db).await.unwrap_or_default();
    for token in due{
        let claimed=sqlx::query(vuuut_db::dialect::sql("UPDATE gift_jobs SET attempts=attempts+1,claimed_at=? WHERE token=? AND kind='deliver' AND sent_at IS NULL AND (claimed_at IS NULL OR datetime(claimed_at)<datetime('now','-5 minutes'))"))
            .bind(now_rfc3339()).bind(&token).execute(&state.db).await.is_ok_and(|r|r.rows_affected()==1);
        if !claimed{continue}
        let Some(gift)=find_gift(state,&token).await.filter(|g|g.status=="paid"||g.status=="redeemed")else{continue};
        let link=format!("{}/#/portal/gift/redeem/{}",state.site_url(),gift.token);
        match send_gift_email(state,&gift,&link).await{
            Ok(())=>{let _=sqlx::query("UPDATE gift_jobs SET sent_at=?,last_error=NULL WHERE token=? AND kind='deliver'").bind(now_rfc3339()).bind(&token).execute(&state.db).await;},
            Err(error)=>{let _=sqlx::query("UPDATE gift_jobs SET last_error=? WHERE token=? AND kind='deliver'").bind(error.message()).bind(&token).execute(&state.db).await;}
        }
    }
}

/// Persist reminder scheduling separately from gift data, so retries and process
/// restarts cannot erase a successful send. Only redeemed, expiring gifts qualify.
pub async fn send_due_gift_reminders(state:&AppState)->vuuut_core::Result<u64>{
    let db_error=|e:sqlx::Error|vuuut_core::VuuutError::Db(e.to_string());
    let gifts=sqlx::query_scalar::<_,String>(vuuut_db::dialect::sql("SELECT token FROM tokens WHERE json_valid(data) AND json_extract(data,'$.gift')=1 AND json_extract(data,'$.status')='redeemed'")).fetch_all(&state.db).await.map_err(db_error)?;
    for token in gifts {
        let Some(gift)=find_gift(state,&token).await else{continue};
        let Some(at)=gift.redeemed_at.as_deref().and_then(|s|vuuut_core::dates::from_db_string(s).or_else(||chrono::DateTime::parse_from_rfc3339(s).ok().map(|d|d.with_timezone(&chrono::Utc))))else{continue};
        let end=months_after(at,gift.total_months);let due=end-chrono::Duration::days(7);
        sqlx::query(vuuut_db::dialect::sql("INSERT INTO gift_jobs(token,kind,due_at) VALUES(?,'remind',?) ON CONFLICT(token,kind) DO NOTHING")).bind(&token).bind(due.format("%Y-%m-%d %H:%M:%S").to_string()).execute(&state.db).await.map_err(db_error)?;
    }
    let due=sqlx::query_scalar::<_,String>(vuuut_db::dialect::sql("SELECT token FROM gift_jobs WHERE kind='remind' AND sent_at IS NULL AND attempts<12 AND datetime(due_at)<=datetime('now') AND (claimed_at IS NULL OR datetime(claimed_at)<datetime('now','-1 hour')) LIMIT 50")).fetch_all(&state.db).await.map_err(db_error)?;
    let mut sent=0;
    for token in due{
        let Some(gift)=find_gift(state,&token).await else{continue};
        let Some(member_id)=gift.redeemed_by.as_deref()else{continue};
        let member=sqlx::query_as::<_,(String,Option<String>,String)>("SELECT m.email,m.name,mp.expiry_at FROM members m JOIN members_products mp ON mp.member_id=m.id WHERE m.id=? AND mp.product_id=? AND mp.expiry_at IS NOT NULL AND datetime(mp.expiry_at)>datetime('now','+3 days') AND NOT EXISTS(SELECT 1 FROM members_stripe_customers c JOIN subscriptions s ON s.customer_id=c.customer_id WHERE c.member_id=m.id AND s.status IN ('active','trialing')) ORDER BY mp.expiry_at DESC LIMIT 1").bind(member_id).bind(&gift.tier_id).fetch_optional(&state.db).await.map_err(db_error)?;
        let Some((email,_name,end))=member else{continue};
        let claimed=sqlx::query(vuuut_db::dialect::sql("UPDATE gift_jobs SET claimed_at=?,attempts=attempts+1 WHERE token=? AND kind='remind' AND sent_at IS NULL AND (claimed_at IS NULL OR datetime(claimed_at)<datetime('now','-1 hour'))")).bind(vuuut_core::dates::now_db()).bind(&token).execute(&state.db).await.map_err(db_error)?;
        if claimed.rows_affected()!=1{continue}
        let link=format!("{}/#/portal/signup",state.site_url());
        let cfg=vuuut_mail::MailConfig::from_settings(&state.settings,&state.settings.site_name(),&state.site_url());
        let end=vuuut_core::dates::short_date_in_zone(&end,&state.settings.get_str("timezone").unwrap_or_else(||"Etc/UTC".into()));
        let text=format!("Your gift subscription to {} ends on {end}. Subscribe to keep your access: {link}",state.settings.site_name());
        match vuuut_mail::send(&cfg,&vuuut_mail::Message{to:email,subject:format!("Your gift subscription ends on {end}"),html:format!("<p>{}</p><p><a href=\"{link}\">Keep your subscription</a></p>",text.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;")),text}).await{
            Ok(())=>{sqlx::query("UPDATE gift_jobs SET sent_at=?,last_error=NULL WHERE token=? AND kind='remind'").bind(vuuut_core::dates::now_db()).bind(&token).execute(&state.db).await.map_err(db_error)?;sent+=1;},
            Err(e)=>{sqlx::query("UPDATE gift_jobs SET last_error=? WHERE token=? AND kind='remind'").bind(e.message()).bind(&token).execute(&state.db).await.map_err(db_error)?;}
        }
    }
    Ok(sent)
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
