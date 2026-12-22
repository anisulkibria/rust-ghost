//! Stripe Checkout and the billing portal, donations (`/#/portal/support`) and the Stripe webhook handlers.

use super::*;

// ---------------------------------------------------------------------------
// Stripe: checkout, billing portal and the webhook that settles them
// ---------------------------------------------------------------------------

pub(crate) fn stripe_cfg(state: &AppState) -> Option<vuuut_payments::StripeConfig> {
    vuuut_payments::StripeConfig::from_settings(&state.settings)
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct CheckoutRequest {
    #[serde(rename = "priceId")]
    pub(crate) price_id: Option<String>,
    #[serde(rename = "tierId")]
    pub(crate) tier_id: Option<String>,
    pub(crate) cadence: Option<String>,
    pub(crate) identity: Option<String>,
    pub(crate) email: Option<String>,
    /// Portal's name for the buyer's address; same field as `email` under
    /// the name Ghost's controller reads (`req.body.customerEmail`).
    #[serde(rename = "customerEmail")]
    pub(crate) customer_email: Option<String>,
    #[serde(rename = "successUrl")]
    pub(crate) success_url: Option<String>,
    #[serde(rename = "cancelUrl")]
    pub(crate) cancel_url: Option<String>,
    pub(crate) metadata: Option<Value>,
    /// The pages Portal saw this visitor on, newest last — the same field it
    /// sends with a magic link, and what a paid signup is attributed from.
    #[serde(rename = "urlHistory")]
    pub(crate) url_history: Option<Value>,
    /// Portal sends the offer's id when a visitor arrives on an offer URL.
    #[serde(rename = "offerId")]
    pub(crate) offer_id: Option<String>,
    /// Which flow this is. Ghost's controller names it the same way and
    /// defaults to a subscription when the field is absent.
    #[serde(rename = "type")]
    pub(crate) kind: Option<String>,
    // --- gift purchase fields (Portal's `#/portal/gift` screen) ---
    /// Total months of access: 1, 3, 6 or 12 (a year).
    pub(crate) duration: Option<u32>,
    #[serde(rename = "deliveryMethod")]
    pub(crate) delivery_method: Option<String>,
    #[serde(rename = "deliveryDate")]
    pub(crate) delivery_date: Option<String>,
    #[serde(rename = "recipientEmail")]
    pub(crate) recipient_email: Option<String>,
    #[serde(rename = "recipientName")]
    pub(crate) recipient_name: Option<String>,
    #[serde(rename = "buyerName")]
    pub(crate) buyer_name: Option<String>,
    #[serde(rename = "personalMessage")]
    pub(crate) personal_message: Option<String>,
    /// A note the donor typed into Portal's tips screen; it becomes the
    /// label on Stripe's "personal note" field.
    #[serde(rename = "personalNote")]
    pub(crate) personal_note: Option<String>,
}

/// Start a paid signup. Portal posts the tier and cadence it wants and
/// expects a URL to send the visitor to.
pub(crate) async fn create_checkout_session(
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
    let mut query =
        format!("SELECT {columns} FROM products WHERE type = 'paid' AND active = 1 AND visibility = 'public'");
    let selector = if let Some(tier) = &req.tier_id {
        query.push_str(" AND id = ?");
        Some(tier.as_str())
    } else if let Some(price) = &req.price_id {
        query.push_str(" AND (monthly_price_id = ? OR yearly_price_id = ?)");
        Some(price.as_str())
    } else {
        None
    };
    query.push_str(" ORDER BY created_at LIMIT 1");
    let mut sql = sqlx::query_as::<_, Tier>(&query);
    if let Some(selector) = selector {
        sql = sql.bind(selector);
        if req.tier_id.is_none() {
            sql = sql.bind(selector);
        }
    }
    let tier = match sql.fetch_optional(&state.db).await {
        Ok(Some(tier)) => tier,
        Ok(None) => {
            return api_error(StatusCode::BAD_REQUEST, "That plan is not available for purchase.", "BadRequestError")
        }
        Err(error) => {
            tracing::error!("members: could not resolve checkout tier: {error}");
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not load the selected plan.",
                "InternalServerError",
            );
        }
    };
    let yearly = if req.tier_id.is_none() && req.price_id.is_some() {
        req.price_id.as_deref() == tier.6.as_deref()
    } else {
        yearly
    };
    let amount = if yearly { tier.4 } else { tier.3 };
    if !amount.is_some_and(|amount| amount > 0) {
        return api_error(
            StatusCode::BAD_REQUEST,
            "That billing option is not available for purchase.",
            "BadRequestError",
        );
    }
    let mut price_id = if yearly { tier.6.clone() } else { tier.5.clone() };
    if price_id.as_deref().is_none_or(str::is_empty) {
        if let Err(error) = crate::stripe::tiers::sync_tier(
            &state,
            &cfg,
            &tier.0,
            &tier.1,
            tier.2.as_deref().unwrap_or("usd"),
            tier.3,
            tier.4,
        )
        .await
        {
            tracing::error!("stripe: tier price setup failed: {}", error.message());
            return api_error(
                StatusCode::BAD_REQUEST,
                "This site is not accepting payments at the moment.",
                "BadRequestError",
            );
        }
        let column = if yearly { "yearly_price_id" } else { "monthly_price_id" };
        price_id = sqlx::query_scalar::<_, Option<String>>(&format!("SELECT {column} FROM products WHERE id = ?"))
            .bind(&tier.0)
            .fetch_one(&state.db)
            .await
            .ok()
            .flatten();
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
        .filter(|u| vuuut_core::url::is_on_site(u, &site_url))
        .unwrap_or_else(|| format!("{site_url}/?action=signup&success=true&stripe=success"));
    let cancel = req
        .cancel_url
        .clone()
        .filter(|u| vuuut_core::url::is_on_site(u, &site_url))
        .unwrap_or_else(|| format!("{site_url}/?stripe=cancelled"));

    let trial = tier.7;
    let _ = &req.identity;
    let _ = &req.metadata;

    // An offer, if the visitor came in on one. Only an active offer for the
    // tier being bought applies — a code for another tier must not quietly
    // discount this one.
    let offer = match req.offer_id.as_deref().filter(|o| !o.is_empty()) {
        Some(id) => match vuuut_db::repos::offers::find_by_id(&state.db, id).await.ok().flatten() {
            // A retention offer is for a subscriber who is leaving, not a code
            // anybody can start with.
            Some(o) if o.active && o.redemption_type.as_deref() != Some("retention") => Some(o),
            _ => None,
        },
        None => None,
    };
    let offer = offer.filter(|offer| offer.product_id == tier.0);
    let checkout_offer = offer.as_ref().map(|o| vuuut_payments::CheckoutOffer {
        offer_id: &o.id,
        coupon_id: o.stripe_coupon_id.as_deref(),
        trial_days: (o.discount_type.as_deref() == Some("trial")).then(|| o.discount_amount.unwrap_or(0).max(0) as u32),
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
        }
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
pub(crate) async fn create_billing_portal(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
// donations — the `/#/portal/support` flow
// ---------------------------------------------------------------------------

/// The Stripe price a tip is paid against, created on first use and cached
/// in settings (Ghost caches the same in its `stripe_prices` table). The
/// price's amount is donor-set on the checkout page — `custom_unit_amount`
/// — with the site's suggested amount as the preset.
pub(crate) async fn donation_price(
    state: &AppState,
    cfg: &vuuut_payments::StripeConfig,
) -> Result<String, vuuut_core::VuuutError> {
    let currency = vuuut_core::currency::donations(|key| state.settings.get_str(key))
        .unwrap_or_else(|| vuuut_core::currency::DEFAULT.into());

    // {"price": "…", "product": "…", "currency": "USD"} — the currency rides
    // along so a change of heart is caught, not silently tipped in the old
    // one. A changed *suggested amount* is tolerated: the preset is only a
    // starting point, the donor can type any amount.
    let cached = state.settings.get_str("donations_price_id").and_then(|v| serde_json::from_str::<Value>(&v).ok());
    if let Some(price) = cached.as_ref().and_then(|c| c.get("price")).and_then(|p| p.as_str()).filter(|p| !p.is_empty())
    {
        let cached_currency = cached.as_ref().and_then(|c| c.get("currency")).and_then(|c| c.as_str()).unwrap_or("");
        if cached_currency.eq_ignore_ascii_case(&currency) {
            return Ok(price.to_string());
        }
    }

    let site_title = state.settings.get_str("title").unwrap_or_else(|| vuuut_core::DEFAULT_SITE_TITLE.into());
    let nickname = format!("Support {site_title}");
    let product = cached.as_ref().and_then(|c| c.get("product")).and_then(|p| p.as_str()).map(str::to_string);
    let product = vuuut_payments::ensure_product(cfg, &nickname, product.as_deref()).await?;
    let preset = state.settings.get_str("donations_suggested_amount").and_then(|v| v.trim().parse::<i64>().ok());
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
pub(crate) async fn donation_checkout(state: &AppState, headers: &HeaderMap, req: &CheckoutRequest) -> Response {
    let Some(cfg) = stripe_cfg(state) else {
        return api_error(StatusCode::BAD_REQUEST, "This site is not set up to take payments yet.", "BadRequestError");
    };
    if vuuut_core::currency::donations(|key| state.settings.get_str(key)).is_none() {
        return api_error(StatusCode::BAD_REQUEST, "Donations are not configured on this site.", "BadRequestError");
    }

    let member = current_member(state, headers).await;
    let email = member
        .as_ref()
        .map(|m| m.email.clone())
        .or_else(|| req.email.clone().filter(|e| !e.is_empty()).or_else(|| req.customer_email.clone()))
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
        .filter(|u| vuuut_core::url::is_on_site(u, &site_url))
        .unwrap_or_else(|| format!("{site_url}/?stripe=success"));
    let cancel = req
        .cancel_url
        .clone()
        .filter(|u| vuuut_core::url::is_on_site(u, &site_url))
        .unwrap_or_else(|| format!("{site_url}/?stripe=cancelled"));
    let note_label =
        req.personal_note.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "Add a personal note".to_string());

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
            api_error(StatusCode::BAD_REQUEST, "Unable to start checkout. Please try again.", "BadRequestError")
        }
    }
}

/// Stripe's webhook. This is what actually turns a payment into membership —
/// the browser redirect after checkout is a convenience, not proof of payment,
/// so nothing is granted until Stripe tells us here.
pub(crate) async fn stripe_webhook(State(state): State<AppState>, headers: HeaderMap, body: String) -> Response {
    let Some(cfg) = stripe_cfg(&state) else {
        return (StatusCode::BAD_REQUEST, "stripe not configured").into_response();
    };
    let sig = headers.get("stripe-signature").and_then(|v| v.to_str().ok()).unwrap_or_default();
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

    let result = match kind {
        "checkout.session.completed" => handle_checkout_completed(&state, &cfg, &object).await,
        "customer.subscription.created" | "customer.subscription.updated" | "customer.subscription.deleted" => {
            handle_subscription_change(&state, &object).await
        }
        "invoice.payment_succeeded" | "invoice.paid" => handle_invoice_paid(&state, &object).await,
        "charge.refunded" => handle_refunds(&state, &cfg, &object).await,
        _ => Ok(()),
    };
    if let Err(error) = result {
        tracing::error!("Stripe event could not be persisted: {}", error.message());
        return (StatusCode::SERVICE_UNAVAILABLE, "Please retry the event").into_response();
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
pub(crate) fn compact_url_history(history: Option<&Value>) -> Option<String> {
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
pub(crate) async fn handle_checkout_completed(
    state: &AppState,
    cfg: &vuuut_payments::StripeConfig,
    obj: &Value,
) -> vuuut_core::Result<()> {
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
                .await
                .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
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
            sqlx::query("UPDATE members SET offer_id = ? WHERE id = ? AND (offer_id IS NULL OR offer_id = '')")
                .bind(offer_id)
                .bind(&member.id)
                .execute(&state.db)
                .await
                .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
        }
    }

    // Recurring invoices, including the first payment, are recorded by the
    // invoice webhook. Checkout is the authoritative fact for one-off gifts
    // and donations only; counting both overstates subscription revenue.
    if obj.get("mode").and_then(Value::as_str) == Some("payment") {
        if let Some(amount) = obj.get("amount_total").and_then(Value::as_i64).filter(|a| *a > 0) {
            let reference = obj
                .get("payment_intent")
                .and_then(Value::as_str)
                .or_else(|| obj.get("id").and_then(Value::as_str))
                .unwrap_or("");
            crate::members::events::record_payment_once(
                state,
                &member.id,
                amount,
                obj.get("currency").and_then(Value::as_str),
                "stripe",
                reference,
            )
            .await?;
        }
    }

    // The session carries only the subscription id, so fetch the real thing
    // rather than guessing its state.
    if let Some(sub_id) = obj.get("subscription").and_then(|s| s.as_str()) {
        let sub = vuuut_payments::get_subscription(cfg, sub_id).await?;
        handle_subscription_change(state, &sub).await?;
    }
    Ok(())
}

/// A renewal. Stripe sends this for every period after the first, which the
/// checkout session covers — so without it a year-old subscription shows one
/// payment and eleven months of silence.
pub(crate) async fn handle_invoice_paid(state: &AppState, invoice: &Value) -> vuuut_core::Result<()> {
    let customer = invoice
        .get("customer")
        .and_then(Value::as_str)
        .or_else(|| invoice.pointer("/customer/id").and_then(Value::as_str))
        .unwrap_or("");
    let amount = invoice.get("amount_paid").and_then(Value::as_i64).unwrap_or(0);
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
        let reference = invoice.get("id").and_then(Value::as_str).unwrap_or("");
        crate::members::events::record_payment_once(
            state,
            &member,
            amount,
            invoice.get("currency").and_then(Value::as_str),
            "stripe",
            reference,
        )
        .await?;
    }
    Ok(())
}

/// A charge reports cumulative refunds; each individual successful refund
/// is a separate idempotent fact. Replaying the cumulative list is harmless.
pub(crate) async fn handle_refunds(
    state: &AppState,
    cfg: &vuuut_payments::StripeConfig,
    charge: &Value,
) -> vuuut_core::Result<()> {
    let customer = charge.get("customer").and_then(Value::as_str).unwrap_or("");
    let member: Option<String> =
        sqlx::query_scalar("SELECT member_id FROM members_stripe_customers WHERE customer_id=? LIMIT 1")
            .bind(customer)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    let refunds = if charge.pointer("/refunds/has_more").and_then(Value::as_bool) == Some(true) {
        vuuut_payments::charge_refunds(cfg, charge.get("id").and_then(Value::as_str).unwrap_or("")).await?
    } else {
        charge.pointer("/refunds/data").and_then(Value::as_array).cloned().unwrap_or_default()
    };
    if let Some(member) = member {
        for refund in &refunds {
            if refund.get("status").and_then(Value::as_str) != Some("succeeded") {
                continue;
            }
            if let Some(amount) = refund.get("amount").and_then(Value::as_i64).filter(|a| *a > 0) {
                crate::members::events::record_payment_once(
                    state,
                    &member,
                    -amount,
                    refund.get("currency").and_then(Value::as_str),
                    "stripe",
                    refund.get("id").and_then(Value::as_str).unwrap_or(""),
                )
                .await?;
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
            sub.pointer("/metadata/vuuut_url_history")
                .or_else(|| sub.pointer("/metadata/ghost_url_history"))
                .and_then(|h| h.as_str())
                .and_then(|h| serde_json::from_str(h).ok())
                .as_ref()
                .unwrap_or(&Value::Null),
        )
        .await;
        let _ =
            crate::members::events::record_subscription_created(state, &member, Some(subscription_id), &attribution)
                .await;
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
pub(crate) struct SubscriptionSnapshot {
    /// The member's status before the sync, `None` when the subscription is
    /// not in the database yet.
    pub(crate) status: Option<String>,
    pub(crate) stripe_status: Option<String>,
    pub(crate) price_id: Option<String>,
    pub(crate) currency: Option<String>,
    pub(crate) cancel_at_period_end: bool,
    /// Monthly recurring revenue in the currency's smallest unit, zero for a
    /// subscription that is not currently paying.
    pub(crate) mrr: i64,
}

pub(crate) async fn subscription_snapshot(state: &AppState, subscription_id: &str) -> SubscriptionSnapshot {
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
pub(crate) fn monthly_equivalent(amount: i64, interval: &str) -> i64 {
    match interval {
        "year" => amount / 12,
        "week" => amount * 52 / 12,
        "day" => amount * 365 / 12,
        _ => amount,
    }
}

pub(crate) async fn stripe_unavailable() -> Response {
    api_error(
        StatusCode::BAD_REQUEST,
        "Stripe is not configured on this site, so paid plans are unavailable.",
        "BadRequestError",
    )
}
