//! Loading a member and the member's own data: profile, newsletters, suppressions.

use super::*;

// ---------------------------------------------------------------------------
// member loading
// ---------------------------------------------------------------------------

/// The columns every member-shaped response is built from.
pub(crate) const MEMBER_COLUMNS: &str =
    "id, uuid, transient_id, email, name, expertise, status, created_at, enable_comment_notifications, commenting";

pub(crate) type MemberRow = (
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

pub(crate) fn row_to_member(r: MemberRow) -> Member {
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

pub(crate) async fn member_by_transient_id(state: &AppState, transient_id: &str) -> Option<Member> {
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

pub(crate) async fn member_by_email(state: &AppState, email: &str) -> Option<Member> {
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

pub(crate) async fn member_by_uuid(state: &AppState, uuid: &str) -> Option<Member> {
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
pub(crate) fn avatar_image() -> Value {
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
pub(crate) async fn can_comment(state: &AppState, m: &Member) -> bool {
    crate::comments::member_may_comment(state, m).await && m.commenting.can_comment()
}

/// The newsletters a member is subscribed to, in Portal's shape.
pub(crate) async fn member_newsletters(state: &AppState, member_id: &str) -> Vec<Value> {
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
pub(crate) async fn member_json(state: &AppState, m: &Member) -> Value {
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
// member data
// ---------------------------------------------------------------------------

pub(crate) async fn get_member(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
pub(crate) struct UpdateMemberRequest {
    pub(crate) name: Option<String>,
    pub(crate) newsletters: Option<Vec<Value>>,
    #[serde(rename = "enable_comment_notifications")]
    pub(crate) enable_comment_notifications: Option<bool>,
    pub(crate) subscribed: Option<bool>,
}

/// Portal's account screen posts the whole form back here.
pub(crate) async fn update_member(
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
pub(crate) async fn set_member_newsletters(state: &AppState, member_id: &str, list: &[Value]) {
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

pub(crate) async fn auth_member_by_uuid(state: &AppState, params: &HashMap<String, String>) -> Option<Member> {
    let uuid = params.get("uuid")?;
    let key = params.get("key")?;
    if !secure_eq(&newsletter_key(state, uuid), key) {
        return None;
    }
    member_by_uuid(state, uuid).await
}

pub(crate) async fn get_member_newsletters(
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

pub(crate) async fn put_member_newsletters(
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
pub(crate) async fn delete_suppression(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(member) = current_member(&state, &headers).await else {
        return api_error(StatusCode::UNAUTHORIZED, "You must be signed in.", "UnauthorizedError");
    };
    if crate::newsletters::events::remove_suppression(&state, &member.email).await.is_err() {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "Could not remove suppression.", "InternalServerError");
    }
    private_json(StatusCode::OK, json!({}))
}
