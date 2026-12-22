//! Signing, the session cookie, magic links and one-time codes, the magic-link landing and the session endpoints.

use super::*;

// ---------------------------------------------------------------------------
// signing: HMAC-SHA256 over a payload, keyed by theme_session_secret
// ---------------------------------------------------------------------------

pub(crate) fn theme_secret(state: &AppState) -> String {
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

pub(crate) fn now_rfc3339() -> String {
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

pub(crate) fn cookie_value(state: &AppState, transient_id: &str) -> String {
    let sig = hmac_sha256_hex(&theme_secret(state), transient_id);
    format!("{transient_id}.{sig}")
}

/// `Path` is scoped to the install's base path, not left at `/`. At a domain
/// root the two are the same thing; under a subdirectory, scoping is what lets
/// two installs on one domain hold separate member sessions instead of
/// overwriting each other's cookie.
pub(crate) fn cookie_path() -> String {
    format!("{}/", vuuut_core::url::subdir())
}

pub(crate) fn set_cookie_header(state: &AppState, transient_id: &str) -> String {
    let secure = if state.site_url().starts_with("https://") { "; Secure" } else { "" };
    format!(
        "{SESSION_COOKIE}={}; Path={}; HttpOnly; SameSite=Lax; Max-Age={SESSION_MAX_AGE}{secure}",
        cookie_value(state, transient_id),
        cookie_path()
    )
}

pub(crate) fn clear_cookie_header(state: &AppState) -> String {
    let secure = if state.site_url().starts_with("https://") { "; Secure" } else { "" };
    format!("{SESSION_COOKIE}=; Path={}; HttpOnly; SameSite=Lax; Max-Age=0{secure}", cookie_path())
}

/// Pull the signed transient id out of the request's cookies, verifying the
/// signature. A tampered or unsigned cookie reads as "no session".
pub(crate) fn session_transient_id(state: &AppState, headers: &HeaderMap) -> Option<String> {
    let cookies = headers.get(header::COOKIE)?.to_str().ok()?;
    let raw = cookies.split(';').filter_map(|c| c.trim().strip_prefix(&format!("{SESSION_COOKIE}="))).next()?;
    let (transient_id, sig) = raw.rsplit_once('.')?;
    let expected = hmac_sha256_hex(&theme_secret(state), transient_id);
    secure_eq(&expected, sig).then(|| transient_id.to_string())
}

// ---------------------------------------------------------------------------
// POST /members/api/send-magic-link
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct MagicLinkRequest {
    pub(crate) email: String,
    #[serde(rename = "emailType")]
    pub(crate) email_type: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) newsletters: Option<Vec<Value>>,
    pub(crate) redirect: Option<String>,
    #[serde(rename = "integrityToken")]
    pub(crate) integrity_token: Option<String>,
    /// The pages Portal saw this visitor on, newest last. Portal keeps them
    /// in local storage and posts them with the signup; they are what a
    /// signup's attribution is worked out from.
    #[serde(rename = "urlHistory")]
    pub(crate) url_history: Option<Value>,
    /// Portal's honeypot field; a real browser leaves it empty.
    pub(crate) honeypot: Option<String>,
}

/// Issue a magic link for signup or signin.
///
/// Ghost always answers 201 here regardless of whether the address is already
/// a member, because a different answer for known and unknown emails turns
/// this endpoint into a membership oracle. We keep that behaviour, and so the
/// member row is only created when the link is *used*, not when it is sent.
pub(crate) async fn send_magic_link(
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
    // One address, not a list of them: some mail services would deliver
    // `a@x.test,b@x.test` to both.
    if email.len() > 191
        || email.split('@').filter(|part| !part.is_empty()).count() != 2
        || email.matches('@').count() != 1
        || email.chars().any(|c| c.is_whitespace() || c.is_control() || "<>()[],;:\\\"".contains(c))
    {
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
            let mut response = api_error(StatusCode::TOO_MANY_REQUESTS, &blocked.message(), "TooManyRequestsError");
            if let Ok(value) = blocked.retry_after_secs().to_string().parse() {
                response.headers_mut().insert(axum::http::header::RETRY_AFTER, value);
            }
            return response;
        }
    }

    let existing = member_by_email(&state, &email).await;
    let signup_access = state.settings.get_str("members_signup_access").unwrap_or_else(|| "all".into());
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
        return api_error(StatusCode::BAD_REQUEST, "That signup did not come from this site.", "BadRequestError");
    }

    let token = ids::random_hex(32);
    // The token row's own id, which is what Portal is handed as `otcRef`.
    let token_id = ids::new_id();
    // A sign-in code only when the install asks for one, and only for the
    // flows a member would be typing it into: a subscription confirmation is
    // not a sign-in.
    let code = (otc_enabled(&state) && matches!(action, "signin" | "signup")).then(|| one_time_code(&state, &token));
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
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "Failed to send magic link email", "InternalServerError");
    }

    let mut link = format!("{}/members/?token={token}&action={action}", state.site_url());
    if let Some(r) = req.redirect.as_deref().filter(|r| !r.is_empty()) {
        link.push_str(&format!("&r={}", percent_encoding::utf8_percent_encode(r, percent_encoding::NON_ALPHANUMERIC)));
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
            tracing::error!("members: could not send {action_bg} email to {email_bg}: {}", e.message());
        }
    });

    // `otcRef` is what Portal posts back with the code. It names the token
    // without being the token: holding it is not enough to sign in, which is
    // the whole point of a second factor arriving by email.
    private_json(StatusCode::CREATED, json!({"otcRef": code.as_ref().map(|_| token_id.clone())}))
}

/// How many wrong codes a single link will tolerate before it is spent.
pub(crate) const OTC_MAX_ATTEMPTS: i64 = 5;

/// The six-digit code for a magic-link token.
///
/// Derived rather than stored: it is an HMAC of the token under the site's
/// own `members_otc_secret`, reduced to six digits. Nothing extra has to be
/// kept, the code cannot be read out of the database, and it is only as
/// guessable as five attempts against a 24-hour token allow.
pub(crate) fn one_time_code(state: &AppState, token: &str) -> String {
    let secret =
        state.settings.get_str("members_otc_secret").filter(|s| !s.is_empty()).unwrap_or_else(|| theme_secret(state));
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
pub(crate) fn otc_enabled(state: &AppState) -> bool {
    state.settings.get_bool("members_email_otc_enabled")
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct VerifyOtcRequest {
    #[serde(rename = "otcRef")]
    pub(crate) otc_ref: Option<String>,
    pub(crate) otc: Option<String>,
    #[serde(rename = "integrityToken")]
    pub(crate) integrity_token: Option<String>,
    pub(crate) redirect: Option<String>,
}

/// `POST /members/api/verify-otc` — sign in with the code from the email.
///
/// The same outcome as following the link: the token is burned and a session
/// cookie is set. Which is why it is held to the same conditions — single
/// use, 24 hours — and why a wrong code costs an attempt.
pub(crate) async fn verify_otc(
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
    // The attempt is spent before the code is compared, in one statement that
    // also holds the limit. Counting a wrong one afterwards let any number of
    // guesses sent together all be compared against the same "none used yet".
    let spent = sqlx::query(
        "UPDATE tokens SET otc_used_count = otc_used_count + 1, updated_at = ? \
         WHERE id = ? AND used_count = 0 AND otc_used_count < ?",
    )
    .bind(now_rfc3339())
    .bind(&token_id)
    .bind(OTC_MAX_ATTEMPTS)
    .execute(&state.db)
    .await;
    if !spent.is_ok_and(|r| r.rows_affected() == 1) {
        return refused();
    }
    let expired = chrono::NaiveDateTime::parse_from_str(&created_at, "%Y-%m-%d %H:%M:%S")
        .map(|t| chrono::Utc::now().naive_utc().signed_duration_since(t).num_seconds() > MAGIC_TOKEN_VALIDITY_SECS)
        .unwrap_or(false);
    if expired {
        return refused();
    }
    if !secure_eq(&one_time_code(&state, &token), &submitted) {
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
pub(crate) async fn send_magic_link_email(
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
pub(crate) async fn magic_link_landing(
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

    let fail = |code: &str| Redirect::to(&format!("{site_url}/?success=false&errorCode={code}")).into_response();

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
    if !consumed.is_ok_and(|result| result.rows_affected() == 1) {
        return fail("TokenExpired");
    }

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
        .filter(|r| vuuut_core::url::is_on_site(r, &site_url))
        .cloned()
        .unwrap_or_else(|| format!("{site_url}/"));
    let sep = if referrer.contains('?') { '&' } else { '?' };
    let target = format!("{referrer}{sep}action={action}&success=true");

    (
        StatusCode::FOUND,
        [(header::SET_COOKIE, set_cookie_header(&state, &member.transient_id)), (header::LOCATION, target)],
    )
        .into_response()
}

/// Create a free member, subscribing them to the newsletters Portal asked for
/// — or to every `subscribe_on_signup` newsletter when it asked for none,
/// which is Ghost's default for a bare signup.
pub(crate) async fn create_member(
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
        .map(|a| a.iter().filter_map(|n| n.get("id").and_then(|i| i.as_str()).map(|s| s.to_string())).collect())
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
    crate::webhooks::fire_member(state, "member.added", &id, email, name.unwrap_or_default(), json!({}));

    member_by_email(state, email).await
}

// ---------------------------------------------------------------------------
// session
// ---------------------------------------------------------------------------

/// Portal calls this to learn whether anyone is signed in, and forwards the
/// body to Stripe endpoints as proof of identity. Ghost returns a JWT signed
/// with the members keypair; Vuuut signs with the theme secret, since
/// nothing but this server verifies it.
pub(crate) async fn get_identity(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
pub(crate) async fn delete_session(State(state): State<AppState>, headers: HeaderMap, body: String) -> Response {
    let all =
        serde_json::from_str::<Value>(&body).ok().and_then(|v| v.get("all").and_then(|a| a.as_bool())).unwrap_or(false);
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

/// Minimal unpadded base64url, for the identity JWT.
pub(crate) mod base64_url_nopad {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

    pub fn encode(input: &[u8]) -> String {
        let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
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
