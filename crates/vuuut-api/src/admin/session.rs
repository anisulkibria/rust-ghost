//! Staff sign-in: the session cookie, API-key auth, the setup flow, login and logout.

use super::*;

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
pub(crate) async fn user_from_api_key(state: &AppState, headers: &HeaderMap) -> Option<vuuut_core::models::User> {
    let header = headers.get(axum::http::header::AUTHORIZATION)?.to_str().ok()?;
    let token = crate::apikey_auth::token_from_header(header)?;
    let verified = crate::apikey_auth::verify(state, token, "admin").await?;

    let user = match &verified.user_id {
        Some(uid) => repos::users::find_by_id(&state.db, uid).await.ok().flatten()?,
        None if verified.integration_id.is_some() => repos::users::find_owner(&state.db).await.ok().flatten()?,
        None => return None,
    };
    if user.status.as_deref() != Some("active") {
        return None;
    }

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

pub(crate) async fn require_user(state: &AppState, headers: &HeaderMap) -> Result<vuuut_core::models::User, Response> {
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
    if state.site_url().starts_with("https://") {
        "; Secure"
    } else {
        ""
    }
}

pub(crate) fn session_cookie_header(state: &AppState, sid: &str, max_age_secs: i64) -> String {
    format!(
        "{SESSION_COOKIE}={sid}; Path={}; HttpOnly; SameSite=Lax; Max-Age={max_age_secs}{}",
        state.admin_path(),
        cookie_secure(state)
    )
}

pub(crate) fn clear_session_cookie_header(state: &AppState) -> String {
    format!("{SESSION_COOKIE}=; Path={}; HttpOnly; SameSite=Lax; Max-Age=0{}", state.admin_path(), cookie_secure(state))
}

// ---------------------------------------------------------------------------
// setup flow (unauthenticated while setup is incomplete — like Ghost)
// ---------------------------------------------------------------------------

pub(crate) async fn setup_status(State(state): State<AppState>) -> Response {
    let done = repos::users::is_setup(&state.db).await.unwrap_or(false);
    ok_json(json!({ "setup": [{ "status": done, "markseen": null }] }))
}

pub(crate) async fn complete_setup(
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

    if password.chars().count() < crate::security_settings::min_password_length(&state) || password.len() > 72 {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            &crate::security_settings::password_too_short(&state),
            "ValidationError",
        );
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
    let _ =
        sqlx::query("UPDATE posts SET title = ? WHERE slug = 'coming-soon'").bind(blog_title).execute(&state.db).await;
    state.refresh_setup_flag().await;
    let _ = repos::actions::record(&state.db, "user", &owner.id, &owner.id, "setup").await;

    (StatusCode::CREATED, Json(json!({ "users": [vuuut_core::models::user_public_json(&owner, None)] })))
        .into_response()
}

// ---------------------------------------------------------------------------
// session login / logout
// ---------------------------------------------------------------------------

pub(crate) async fn login(
    State(state): State<AppState>,
    crate::brute::ClientAddr(peer): crate::brute::ClientAddr,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    // origin check (CSRF defense like Ghost's session-service)
    if !crate::forms::same_origin(&headers, &state.site_url()) {
        return err(StatusCode::FORBIDDEN, "Invalid origin", "NoPermissionError");
    }

    // Password guessing is rate-limited the way Ghost rate-limits it: a
    // per-IP budget across every account, plus the generous per-route block
    // that catches a distributed run at this one endpoint. Counted before the
    // password is checked and cleared below once it turns out to be right, so
    // only failures accumulate.
    let ip = crate::brute::client_ip_for(&state, &headers, peer);
    let login_key = format!("user_login:{ip}");
    let route_key = format!("/session:{ip}");
    for (key, budget) in [(&login_key, &crate::brute::USER_LOGIN), (&route_key, &crate::brute::GLOBAL_BLOCK)] {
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
                // The code belongs to the sign-in that asked for it, so the
                // pending session has to be this person's own.
                let pending_for = repos::sessions::get_pending_user(&state.db, &sid).await.ok().flatten();
                if pending_for.as_deref() != Some(user.id.as_str()) {
                    return err(StatusCode::UNAUTHORIZED, "That verification code is not valid", "UnauthorizedError");
                }
                // A third door onto the emailed code, with the same budget as
                // the other two. The right password cleared the login budget
                // above, so without this the code is all that stands and
                // nothing counts the guesses at it.
                if let Err(blocked) = crate::brute::check_code_guess(&state.db, &ip, &user.id).await {
                    return too_many_requests(&blocked);
                }
                match repos::sessions::verify_auth_code(&state.db, &sid, token).await {
                    Ok(CodeCheck::Verified) => {
                        crate::brute::clear_code_guesses(&state.db, &ip, &user.id).await;
                        let _ = repos::users::update_last_seen(&state.db, &user.id).await;
                        let mut resp =
                            (StatusCode::CREATED, Json(json!({ "users": [admin_user_json(&user)] }))).into_response();
                        resp.headers_mut().insert(
                            header::SET_COOKIE,
                            session_cookie_header(&state, &sid, 60 * 60 * 24 * 7).parse().unwrap(),
                        );
                        return resp;
                    }
                    _ => {
                        return err(
                            StatusCode::UNAUTHORIZED,
                            "That verification code is not valid",
                            "UnauthorizedError",
                        )
                    }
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
                let mut resp =
                    err(StatusCode::FORBIDDEN, "A verification code is required to sign in", "Needs2FAError");
                resp.headers_mut()
                    .insert(header::SET_COOKIE, session_cookie_header(&state, &sid, 60 * 60 * 24 * 7).parse().unwrap());
                return resp;
            }
        }
    }

    let sid = match repos::sessions::create(&state.db, &user.id).await {
        Ok(s) => s,
        Err(e) => return from_ghost(e),
    };
    let _ = repos::users::update_last_seen(&state.db, &user.id).await;

    let mut resp = (StatusCode::CREATED, Json(json!({ "users": [admin_user_json(&user)] }))).into_response();
    resp.headers_mut()
        .insert(header::SET_COOKIE, session_cookie_header(&state, &sid, 60 * 60 * 24 * 7).parse().unwrap());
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

pub(crate) async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(cookie) = headers.get(header::COOKIE).and_then(|c| c.to_str().ok()) {
        if let Some(sid) = cookie.split(';').find_map(|c| c.trim().strip_prefix(&format!("{SESSION_COOKIE}="))) {
            let _ = repos::sessions::destroy(&state.db, sid).await;
        }
    }
    (StatusCode::NO_CONTENT, [(header::SET_COOKIE, clear_session_cookie_header(&state))]).into_response()
}

/// Refuse a state-changing request that carries the staff session cookie but
/// was sent from another origin.
///
/// The cookie is `SameSite=Lax`, which stops a cross-*site* form post but not
/// a same-site one — and on a shared parent domain every other tenant's
/// pages are same-site. So a POST, PUT, PATCH or DELETE that brings the
/// session must also say it came from this site's own pages (see
/// [`crate::forms::same_origin`]). A request with no session cookie is not
/// riding a login (an integration key, a webhook) and passes through.
pub async fn same_origin_guard(
    axum::extract::State(state): axum::extract::State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use axum::http::Method;
    use axum::response::IntoResponse;
    let unsafe_method = !matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    if unsafe_method && carries_session(req.headers()) && !crate::forms::same_origin(req.headers(), &state.site_url()) {
        tracing::warn!("refused a cross-origin {} {} carrying a staff session", req.method(), req.uri().path());
        return (
            axum::http::StatusCode::FORBIDDEN,
            axum::Json(serde_json::json!({"errors": [{"message": "This request did not come from this site's admin.", "type": "NoPermissionError"}]})),
        )
            .into_response();
    }
    next.run(req).await
}

fn carries_session(headers: &HeaderMap) -> bool {
    headers
        .get_all(axum::http::header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .any(|c| c.trim().split_once('=').is_some_and(|(k, v)| k == SESSION_COOKIE && !v.is_empty()))
}

#[cfg(test)]
mod same_origin_guard_tests {
    use super::*;

    fn cookies(v: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(axum::http::header::COOKIE, v.parse().unwrap());
        h
    }

    #[test]
    fn only_a_non_empty_staff_session_counts_as_riding_a_login() {
        assert!(carries_session(&cookies("a=1; vuuut-admin-session=abc; b=2")));
        assert!(!carries_session(&cookies("vuuut-admin-session=")));
        assert!(!carries_session(&cookies("vuuut-members-ssr=abc")));
        assert!(!carries_session(&cookies("xvuuut-admin-session=abc")));
        assert!(!carries_session(&HeaderMap::new()));
    }
}
