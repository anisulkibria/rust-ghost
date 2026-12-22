//! Gift memberships (`/#/portal/gift`): checkout, redemption, and the delivery and reminder worker.

use super::*;

// ---------------------------------------------------------------------------
// gifts — the `/#/portal/gift` flow
// ---------------------------------------------------------------------------

/// Ghost's gift catalogue (`gift-checkout-offer.ts`), which Portal's own
/// picker mirrors: a duration is *total months*, and 12 is sold as a year.
/// (total months, cadence, billing duration, price multiplier)
pub(crate) const GIFT_DURATIONS: &[(u32, &str, u32, u32)] =
    &[(1, "month", 1, 1), (3, "month", 3, 3), (6, "month", 6, 6), (12, "year", 1, 1)];

/// Resolve what a gift costs: the catalogue entry for the asked duration,
/// checked against the cadence when one was given.
pub(crate) fn resolve_gift_duration(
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
pub(crate) struct GiftTier {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) currency: String,
    pub(crate) monthly_price: Option<i64>,
    pub(crate) yearly_price: Option<i64>,
}

pub(crate) async fn gift_tier(state: &AppState, id: &str) -> Option<GiftTier> {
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
pub(crate) fn gift_token() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    (0..12).map(|_| ALPHABET[ids::random_below(ALPHABET.len() as u32) as usize] as char).collect()
}

/// A purchased-not-yet-redeemed gift, stored as a `tokens` row like a magic
/// link. The `gift: true` marker is what Danger zone's "Reset all gift
/// links" keys on, and the token column is what the redeem URL carries.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Gift {
    pub(crate) gift: bool,
    pub(crate) token: String,
    pub(crate) tier_id: String,
    pub(crate) tier_name: String,
    pub(crate) cadence: String,
    /// Billing duration — 3 for a three-month gift, 1 for a year.
    pub(crate) duration: u32,
    /// Total months of access granted on redemption.
    pub(crate) total_months: u32,
    pub(crate) currency: String,
    pub(crate) amount: i64,
    pub(crate) buyer_email: String,
    #[serde(default)]
    pub(crate) buyer_name: Option<String>,
    #[serde(default)]
    pub(crate) recipient_email: Option<String>,
    #[serde(default)]
    pub(crate) recipient_name: Option<String>,
    #[serde(default)]
    pub(crate) personal_message: Option<String>,
    /// `link` (buyer shares it themselves) or `email` (we deliver it).
    pub(crate) delivery: String,
    #[serde(default)]
    pub(crate) delivery_at: Option<String>,
    /// `payment_pending` → `paid` → `redeemed`.
    pub(crate) status: String,
    #[serde(default)]
    pub(crate) purchased_at: Option<String>,
    #[serde(default)]
    pub(crate) redeemed_by: Option<String>,
    #[serde(default)]
    pub(crate) redeemed_at: Option<String>,
}

pub(crate) async fn insert_gift(state: &AppState, gift: &Gift) -> bool {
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

pub(crate) async fn find_gift(state: &AppState, token: &str) -> Option<Gift> {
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

pub(crate) async fn update_gift(state: &AppState, gift: &Gift) {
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
pub(crate) fn add_query_params(base: &str, params: &[(&str, String)]) -> String {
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
pub(crate) fn gift_duration_label(total_months: u32) -> String {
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
pub(crate) async fn gift_checkout(state: &AppState, headers: &HeaderMap, req: &CheckoutRequest) -> Response {
    let Some(cfg) = stripe_cfg(state) else {
        return api_error(StatusCode::BAD_REQUEST, "This site is not set up to take payments yet.", "BadRequestError");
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
        .or_else(|| req.email.clone().filter(|e| !e.is_empty()).or_else(|| req.customer_email.clone()))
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

    let delivery_at = match scheduled_gift_date(
        req.delivery_date.as_deref(),
        &state.settings.get_str("timezone").unwrap_or_else(|| "Etc/UTC".into()),
    ) {
        Ok(date) => date,
        Err(message) => return api_error(StatusCode::BAD_REQUEST, &message, "BadRequestError"),
    };
    let token = gift_token();
    let site_url = state.site_url();
    let success = req
        .success_url
        .clone()
        .filter(|u| vuuut_core::url::is_on_site(u, &site_url))
        .unwrap_or_else(|| format!("{site_url}/"));
    let cancel = req
        .cancel_url
        .clone()
        .filter(|u| vuuut_core::url::is_on_site(u, &site_url))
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
pub(crate) async fn gift_payment_completed(state: &AppState, token: &str) -> vuuut_core::Result<()> {
    let mut tx = state.db.begin().await.map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    let data: Option<String> = sqlx::query_scalar("SELECT data FROM tokens WHERE token=? LIMIT 1")
        .bind(token)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    let Some(mut gift) = data.and_then(|data| serde_json::from_str::<Gift>(&data).ok()).filter(|gift| gift.gift) else {
        return Err(vuuut_core::VuuutError::BadRequest("Gift checkout token was not found".into()));
    };
    if gift.status == "payment_pending" {
        gift.status = "paid".into();
        gift.purchased_at = Some(now_rfc3339());
        sqlx::query("UPDATE tokens SET data=?,updated_at=? WHERE token=?")
            .bind(serde_json::to_string(&gift).map_err(|e| vuuut_core::VuuutError::Internal(e.to_string()))?)
            .bind(now_rfc3339())
            .bind(token)
            .execute(&mut *tx)
            .await
            .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    }
    if matches!(gift.status.as_str(), "paid" | "redeemed") {
        let deliver_at = gift.delivery_at.as_deref().or(gift.purchased_at.as_deref()).unwrap_or("");
        sqlx::query(vuuut_db::dialect::sql(
            "INSERT OR IGNORE INTO gift_jobs (token,kind,due_at) VALUES (?,'deliver',?)",
        ))
        .bind(token)
        .bind(deliver_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    }
    tx.commit().await.map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    deliver_due_gifts(state).await;
    Ok(())
}

pub(crate) async fn send_gift_email(state: &AppState, gift: &Gift, link: &str) -> vuuut_core::Result<()> {
    let site_url = state.site_url();
    let site_title = state.settings.get_str("title").unwrap_or_else(|| vuuut_core::DEFAULT_SITE_TITLE.into());
    let (to_recipient, to) = if gift.delivery == "email" {
        (true, gift.recipient_email.clone().unwrap_or_default())
    } else {
        (false, gift.buyer_email.clone())
    };
    let sender = if to_recipient {
        gift.buyer_name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| gift.buyer_email.clone())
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
pub(crate) async fn serialize_redemption(state: &AppState, gift: &Gift) -> Value {
    let tier: Option<(Option<String>, Option<String>)> =
        sqlx::query_as("SELECT description, currency FROM products WHERE id = ? LIMIT 1")
            .bind(&gift.tier_id)
            .fetch_optional(&state.db)
            .await
            .ok()
            .flatten();
    let benefits: Vec<String> =
        sqlx::query_scalar("SELECT name FROM products_benefits WHERE product_id = ? ORDER BY sort_order ASC")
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
pub(crate) fn months_after(from: chrono::DateTime<chrono::Utc>, total_months: u32) -> chrono::DateTime<chrono::Utc> {
    from + chrono::Months::new(total_months)
}

/// Ghost's redeemability rules (`Gift.checkRedeemable`), with its exact
/// visitor-facing messages. `member_status` is the signed-in member's, or
/// none for the pre-signin peek Portal makes.
pub(crate) fn check_redeemable(
    gift: &Gift,
    member_status: Option<&str>,
) -> Result<(), (StatusCode, &'static str, &'static str)> {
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
        return Err((StatusCode::BAD_REQUEST, "You already have an active subscription.", "BadRequestError"));
    }
    Ok(())
}

/// GET /members/api/gifts/{token}/redeem — what Portal shows on the redeem
/// screen. Unauthenticated on purpose: the recipient has not signed in yet.
pub(crate) async fn gift_get_redeemable(
    State(state): State<AppState>,
    Path(token): Path<String>,
    headers: HeaderMap,
) -> Response {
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
pub(crate) async fn gift_redeem(
    State(state): State<AppState>,
    Path(token): Path<String>,
    headers: HeaderMap,
) -> Response {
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
    let consumes_at = months_after(redeemed_at, gift.total_months).format("%Y-%m-%d %H:%M:%S").to_string();

    // A gift replaces any tier the member had — Ghost writes a single
    // products row with an expiry — and marks the member `gift`, which reads
    // as paid to content gating.
    let _ = sqlx::query("DELETE FROM members_products WHERE member_id = ?").bind(&member.id).execute(&state.db).await;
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

pub(crate) fn scheduled_gift_date(date: Option<&str>, timezone: &str) -> std::result::Result<Option<String>, String> {
    use chrono::TimeZone;
    let Some(date) = date.filter(|d| !d.is_empty()) else { return Ok(None) };
    let zone: chrono_tz::Tz = timezone.parse().unwrap_or(chrono_tz::UTC);
    let selected = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map_err(|_| "Choose a valid gift delivery date".to_string())?;
    let today = chrono::Utc::now().with_timezone(&zone).date_naive();
    let days = selected.signed_duration_since(today).num_days();
    if !(0..=365).contains(&days) {
        return Err("Choose today or a date within the next 365 days".into());
    }
    if days == 0 {
        return Ok(None);
    }
    let at = zone
        .from_local_datetime(&selected.and_hms_opt(9, 0, 0).unwrap())
        .earliest()
        .ok_or_else(|| "Invalid local delivery time".to_string())?;
    Ok(Some(at.with_timezone(&chrono::Utc).format("%Y-%m-%d %H:%M:%S").to_string()))
}
/// Native worker with persistent retry state. A process restart does not lose a delivery.
pub fn spawn_gift_delivery(state: AppState) {
    tokio::spawn(async move {
        loop {
            deliver_due_gifts(&state).await;
            if let Err(e) = send_due_gift_reminders(&state).await {
                tracing::warn!("Gift reminders: {}", e.message());
            }
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        }
    });
}
pub(crate) async fn deliver_due_gifts(state: &AppState) {
    let due=sqlx::query_scalar::<_,String>(vuuut_db::dialect::sql("SELECT token FROM gift_jobs WHERE kind='deliver' AND sent_at IS NULL AND attempts<12 AND datetime(due_at)<=datetime('now') AND (claimed_at IS NULL OR datetime(claimed_at)<datetime('now','-5 minutes')) LIMIT 50"))
        .fetch_all(&state.db).await.unwrap_or_default();
    for token in due {
        let claimed=sqlx::query(vuuut_db::dialect::sql("UPDATE gift_jobs SET attempts=attempts+1,claimed_at=? WHERE token=? AND kind='deliver' AND sent_at IS NULL AND (claimed_at IS NULL OR datetime(claimed_at)<datetime('now','-5 minutes'))"))
            .bind(now_rfc3339()).bind(&token).execute(&state.db).await.is_ok_and(|r|r.rows_affected()==1);
        if !claimed {
            continue;
        }
        let Some(gift) = find_gift(state, &token).await.filter(|g| g.status == "paid" || g.status == "redeemed") else {
            continue;
        };
        let link = format!("{}/#/portal/gift/redeem/{}", state.site_url(), gift.token);
        match send_gift_email(state, &gift, &link).await {
            Ok(()) => {
                let _ = sqlx::query("UPDATE gift_jobs SET sent_at=?,last_error=NULL WHERE token=? AND kind='deliver'")
                    .bind(now_rfc3339())
                    .bind(&token)
                    .execute(&state.db)
                    .await;
            }
            Err(error) => {
                let _ = sqlx::query("UPDATE gift_jobs SET last_error=? WHERE token=? AND kind='deliver'")
                    .bind(error.message())
                    .bind(&token)
                    .execute(&state.db)
                    .await;
            }
        }
    }
}

/// Persist reminder scheduling separately from gift data, so retries and process
/// restarts cannot erase a successful send. Only redeemed, expiring gifts qualify.
pub async fn send_due_gift_reminders(state: &AppState) -> vuuut_core::Result<u64> {
    let db_error = |e: sqlx::Error| vuuut_core::VuuutError::Db(e.to_string());
    let gifts=sqlx::query_scalar::<_,String>(vuuut_db::dialect::sql("SELECT token FROM tokens WHERE json_valid(data) AND json_extract(data,'$.gift') IN (1,'true') AND json_extract(data,'$.status')='redeemed'")).fetch_all(&state.db).await.map_err(db_error)?;
    for token in gifts {
        let Some(gift) = find_gift(state, &token).await else { continue };
        let Some(at) = gift.redeemed_at.as_deref().and_then(|s| {
            vuuut_core::dates::from_db_string(s)
                .or_else(|| chrono::DateTime::parse_from_rfc3339(s).ok().map(|d| d.with_timezone(&chrono::Utc)))
        }) else {
            continue;
        };
        let end = months_after(at, gift.total_months);
        let due = end - chrono::Duration::days(7);
        sqlx::query(vuuut_db::dialect::sql(
            "INSERT INTO gift_jobs(token,kind,due_at) VALUES(?,'remind',?) ON CONFLICT(token,kind) DO NOTHING",
        ))
        .bind(&token)
        .bind(due.format("%Y-%m-%d %H:%M:%S").to_string())
        .execute(&state.db)
        .await
        .map_err(db_error)?;
    }
    let due=sqlx::query_scalar::<_,String>(vuuut_db::dialect::sql("SELECT token FROM gift_jobs WHERE kind='remind' AND sent_at IS NULL AND attempts<12 AND datetime(due_at)<=datetime('now') AND (claimed_at IS NULL OR datetime(claimed_at)<datetime('now','-1 hour')) LIMIT 50")).fetch_all(&state.db).await.map_err(db_error)?;
    let mut sent = 0;
    for token in due {
        let Some(gift) = find_gift(state, &token).await else { continue };
        let Some(member_id) = gift.redeemed_by.as_deref() else { continue };
        let member=sqlx::query_as::<_,(String,Option<String>,String)>(vuuut_db::dialect::sql("SELECT m.email,m.name,mp.expiry_at FROM members m JOIN members_products mp ON mp.member_id=m.id WHERE m.id=? AND mp.product_id=? AND mp.expiry_at IS NOT NULL AND datetime(mp.expiry_at)>datetime('now','+3 days') AND NOT EXISTS(SELECT 1 FROM members_stripe_customers c JOIN subscriptions s ON s.customer_id=c.customer_id WHERE c.member_id=m.id AND s.status IN ('active','trialing')) ORDER BY mp.expiry_at DESC LIMIT 1")).bind(member_id).bind(&gift.tier_id).fetch_optional(&state.db).await.map_err(db_error)?;
        let Some((email, _name, end)) = member else { continue };
        let claimed=sqlx::query(vuuut_db::dialect::sql("UPDATE gift_jobs SET claimed_at=?,attempts=attempts+1 WHERE token=? AND kind='remind' AND sent_at IS NULL AND (claimed_at IS NULL OR datetime(claimed_at)<datetime('now','-1 hour'))")).bind(vuuut_core::dates::now_db()).bind(&token).execute(&state.db).await.map_err(db_error)?;
        if claimed.rows_affected() != 1 {
            continue;
        }
        let link = format!("{}/#/portal/signup", state.site_url());
        let cfg =
            vuuut_mail::MailConfig::from_settings(&state.settings, &state.settings.site_name(), &state.site_url());
        let end = vuuut_core::dates::short_date_in_zone(
            &end,
            &state.settings.get_str("timezone").unwrap_or_else(|| "Etc/UTC".into()),
        );
        let text = format!(
            "Your gift subscription to {} ends on {end}. Subscribe to keep your access: {link}",
            state.settings.site_name()
        );
        match vuuut_mail::send(
            &cfg,
            &vuuut_mail::Message {
                to: email,
                subject: format!("Your gift subscription ends on {end}"),
                html: format!(
                    "<p>{}</p><p><a href=\"{link}\">Keep your subscription</a></p>",
                    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
                ),
                text,
            },
        )
        .await
        {
            Ok(()) => {
                sqlx::query("UPDATE gift_jobs SET sent_at=?,last_error=NULL WHERE token=? AND kind='remind'")
                    .bind(vuuut_core::dates::now_db())
                    .bind(&token)
                    .execute(&state.db)
                    .await
                    .map_err(db_error)?;
                sent += 1;
            }
            Err(e) => {
                sqlx::query("UPDATE gift_jobs SET last_error=? WHERE token=? AND kind='remind'")
                    .bind(e.message())
                    .bind(&token)
                    .execute(&state.db)
                    .await
                    .map_err(db_error)?;
            }
        }
    }
    Ok(sent)
}
