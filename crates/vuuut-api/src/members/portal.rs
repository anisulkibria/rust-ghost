//! Portal's read endpoints and small writes: announcement, site, metafields, offers, feedback, recommendations, integrity token.

use super::*;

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
pub(crate) async fn read_announcement(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
pub(crate) async fn read_site(State(state): State<AppState>) -> Response {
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
pub(crate) async fn get_metafields(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
pub(crate) async fn put_metafields(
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
pub(crate) async fn read_offer(State(state): State<AppState>, Path(id): Path<String>) -> Response {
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
pub(crate) async fn get_member_offers(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
pub(crate) async fn add_feedback(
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
pub(crate) async fn recommendation_clicked(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    record_recommendation_event(&state, &headers, &id, "recommendation_click_events").await
}

/// A visitor took the one-click subscribe on a recommended site.
pub(crate) async fn recommendation_subscribed(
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
pub(crate) async fn record_recommendation_event(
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

pub(crate) async fn integrity_token(State(state): State<AppState>) -> Response {
    let expiry = chrono::Utc::now().timestamp_millis() + INTEGRITY_TOKEN_MS;
    let nonce = ids::random_hex(16);
    let payload = format!("{expiry}:{nonce}");
    let sig = hmac_sha256_hex(&theme_secret(&state), &payload);
    private_text(StatusCode::OK, format!("{payload}:{sig}"))
}

pub(crate) fn integrity_token_valid(state: &AppState, token: &str) -> bool {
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
