//! Newsletters, staff users and site settings over the Admin API.

use super::*;

// ---------------------------------------------------------------------------
// newsletters
// ---------------------------------------------------------------------------

/// Ghost's newsletter API shape. Every column is exposed, including the
/// design settings — the Admin API is how the editor and any external tool
/// read them, and a missing field reads as "unset" rather than as an error.
pub(crate) fn newsletter_json(n: &vuuut_db::repos::newsletters::Newsletter) -> Value {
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

pub(crate) async fn admin_browse_newsletters(State(state): State<AppState>, headers: HeaderMap) -> Response {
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

pub(crate) async fn admin_read_newsletter(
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

pub(crate) async fn admin_add_newsletter(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Administrator).await {
        return r;
    }
    if let Err(e) =
        state.limits.error_if_would_go_over(&state.db, "newsletters", vuuut_db::limits::Check::default()).await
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
        Ok(n) => (StatusCode::CREATED, Json(json!({ "newsletters": [newsletter_json(&n)] }))).into_response(),
        Err(e) => from_ghost(e),
    }
}

pub(crate) async fn admin_edit_newsletter(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Administrator).await {
        return r;
    }
    let Some(patch) = body.get("newsletters").and_then(|v| v.as_array()).and_then(|a| a.first()) else {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "newsletters[0] payload required", "ValidationError");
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
            return err(StatusCode::UNPROCESSABLE_ENTITY, "A newsletter needs a name.", "ValidationError");
        }
        n.name = v;
    }
    if let Some(v) = nullable("description") {
        n.description = v;
    }
    if let Some(v) = nullable("sender_name") {
        n.sender_name = v;
    }
    let mut verification_pending = false;
    if let Some(v) = nullable("sender_email") {
        match v {
            Some(email) if n.sender_email.as_deref() != Some(email.as_str()) => {
                if let Err(e) =
                    crate::compat::request_email_verification(&state, "newsletter", &id, "sender_email", &email).await
                {
                    return from_ghost(e);
                }
                verification_pending = true;
            }
            None => n.sender_email = None,
            _ => {}
        }
    }
    if let Some(v) = text("sender_reply_to") {
        if v.contains('@') && v != n.sender_reply_to {
            if let Err(e) =
                crate::compat::request_email_verification(&state, "newsletter", &id, "sender_reply_to", &v).await
            {
                return from_ghost(e);
            }
            verification_pending = true;
        } else if matches!(v.as_str(), "newsletter" | "support") {
            n.sender_reply_to = v;
        }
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
            Ok(Some(fresh)) => ok_json(
                json!({ "newsletters": [newsletter_json(&fresh)],"meta":{"sent_email_verification":verification_pending} }),
            ),
            _ => ok_json(
                json!({ "newsletters": [newsletter_json(&n)],"meta":{"sent_email_verification":verification_pending} }),
            ),
        },
        Err(e) => from_ghost(e),
    }
}

// ---------------------------------------------------------------------------
// users
// ---------------------------------------------------------------------------

pub(crate) async fn admin_browse_users(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(r) => return r,
    };
    let own_only = crate::permissions::role(&state, &actor).await.unwrap_or(crate::permissions::Role::Contributor)
        < crate::permissions::Role::Editor;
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
pub(crate) async fn admin_read_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let actor = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    if id != "me"
        && id != actor.id
        && crate::permissions::role(&state, &actor).await.unwrap_or(crate::permissions::Role::Contributor)
            < crate::permissions::Role::Editor
    {
        return crate::permissions::denied();
    }
    let found = if id == "me" { Some(actor) } else { repos::users::find_by_id(&state.db, &id).await.ok().flatten() };
    let Some(u) = found else {
        return err(StatusCode::NOT_FOUND, "User not found", "NotFoundError");
    };

    let mut json = admin_user_json(&u);
    let wants_roles = params.get("include").map(|i| i.split(',').any(|p| p.trim() == "roles")).unwrap_or(false);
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

pub(crate) async fn admin_edit_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let actor = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(r) => return r,
    };
    if headers.contains_key(header::AUTHORIZATION) {
        return crate::permissions::denied();
    }
    let id = if id == "me" { actor.id.clone() } else { id };
    let target = match repos::users::find_by_id(&state.db, &id).await {
        Ok(Some(user)) => user,
        _ => return err(StatusCode::NOT_FOUND, "User not found", "NotFoundError"),
    };
    let user = body.get("users").and_then(|u| u.as_array()).and_then(|a| a.first()).cloned().unwrap_or(body);
    if let Err(r) = crate::permissions::edit_user(&state, &actor, &target, &user).await {
        return r;
    }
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
        paid_subscription_started_notification: user
            .get("paid_subscription_started_notification")
            .and_then(|v| v.as_bool()),
        paid_subscription_canceled_notification: user
            .get("paid_subscription_canceled_notification")
            .and_then(|v| v.as_bool()),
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

pub(crate) async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    if headers.contains_key(header::AUTHORIZATION) {
        return crate::permissions::denied();
    }
    let data = body.pointer("/password/0").or_else(|| body.get("password")).unwrap_or(&body);
    if data.get("user_id").and_then(Value::as_str).is_some_and(|id| id != user.id) {
        return crate::permissions::denied();
    }
    let old = data.get("oldPassword").and_then(Value::as_str).unwrap_or("").to_string();
    let hash = user.password.clone().unwrap_or_default();
    let verified = tokio::task::spawn_blocking(move || bcrypt::verify(old, &hash)).await;
    if !matches!(verified, Ok(Ok(true))) {
        return crate::permissions::denied();
    }
    let pw = data.get("newPassword").and_then(|v| v.as_str()).unwrap_or("");
    if data.get("ne2Password").and_then(Value::as_str).is_some_and(|confirm| confirm != pw) {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "Passwords do not match", "ValidationError");
    }
    if pw.chars().count() < crate::security_settings::min_password_length(&state) || pw.len() > 72 {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            &crate::security_settings::password_too_short(&state),
            "ValidationError",
        );
    }
    let pw = pw.to_string();
    let hash = match tokio::task::spawn_blocking(move || bcrypt::hash(&pw, 12)).await {
        Ok(Ok(h)) => h,
        _ => return err(StatusCode::INTERNAL_SERVER_ERROR, "hash failed", "InternalServerError"),
    };
    match repos::users::update(
        &state.db,
        &user.id,
        &repos::users::UserChanges { password_hash: Some(hash), ..Default::default() },
    )
    .await
    {
        Ok(_) => {
            // Whoever else was signed in with the old password is not any more.
            if crate::security_settings::revoke_on_password_change(&state) {
                let keep = session_id_from(&headers);
                let _ = repos::sessions::destroy_for_user(&state.db, &user.id, keep.as_deref()).await;
            }
            (StatusCode::NO_CONTENT, "").into_response()
        }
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
    vuuut_core::mail_settings::is_secret(key)
        || key.ends_with("_pass")
        || key.ends_with("_password")
        || key.ends_with("_api_key")
        || key.ends_with("_secret")
        || key.ends_with("_private_key")
        || key.ends_with("_signing_key")
        || key.ends_with("_secret_key")
        || key.ends_with("_access_key")
        || key.ends_with("_token")
}

pub(crate) async fn admin_browse_settings(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(r) => return r,
    };
    let public_only = crate::permissions::role(&state, &actor).await.unwrap_or(crate::permissions::Role::Contributor)
        < crate::permissions::Role::Administrator;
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

pub(crate) async fn admin_edit_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Administrator).await {
        return r;
    }
    let Some(list) = body.get("settings").and_then(|s| s.as_array()).cloned() else {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "settings[] required", "ValidationError");
    };

    if list.iter().any(|item| item.get("key").and_then(Value::as_str).is_some_and(|key| state.settings.is_locked(key)))
    {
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
            return err(StatusCode::NOT_FOUND, &format!("Problem finding setting: {key}"), "NotFoundError");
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
        if let Err(message) = crate::stripe::connect::adopt_keys(&state, &key.secret_key, &key.publishable_key).await {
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
pub(crate) async fn verified_connect_key(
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
