//! Integrations and the webhooks they register, plus `site_info`.

use super::*;

// ---------------------------------------------------------------------------
// integrations
// ---------------------------------------------------------------------------

pub(crate) async fn require_integration_admin(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<vuuut_core::models::User, Response> {
    let user = require_user(state, headers).await?;
    if headers.contains_key(header::AUTHORIZATION)
        || !matches!(
            repos::users::role_name(&state.db, &user.id).await.ok().flatten().as_deref(),
            Some("Owner" | "Administrator")
        )
    {
        return Err(err(StatusCode::FORBIDDEN, "Only administrators can manage integrations", "NoPermissionError"));
    }
    Ok(user)
}

pub(crate) async fn integration_json(
    state: &AppState,
    integration: &vuuut_core::models::Integration,
) -> Result<Value, vuuut_core::VuuutError> {
    let mut value = serde_json::to_value(integration)?;
    value["api_keys"] = json!(repos::api_keys::find_by_integration(&state.db, &integration.id).await?);
    value["webhooks"] = json!(repos::webhooks::list_for_integration(&state.db, &integration.id)
        .await?
        .iter()
        .map(webhook_json)
        .collect::<Vec<_>>());
    Ok(value)
}

pub(crate) async fn admin_browse_integrations(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(response) = require_integration_admin(&state, &headers).await {
        return response;
    }
    let result = async {
        let mut items = Vec::new();
        for item in repos::integrations::list_custom(&state.db).await? {
            let Some(item) = repos::integrations::find_by_id(&state.db, &item.id).await? else { continue };
            items.push(integration_json(&state, &item).await?);
        }
        Ok::<_, vuuut_core::VuuutError>(items)
    }
    .await;
    match result {
        Ok(items) => ok_json(json!({"integrations": items})),
        Err(error) => from_ghost(error),
    }
}

pub(crate) async fn admin_read_integration(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(response) = require_integration_admin(&state, &headers).await {
        return response;
    }
    match repos::integrations::find_by_id(&state.db, &id).await {
        Ok(Some(item)) => match integration_json(&state, &item).await {
            Ok(value) => ok_json(json!({"integrations": [value]})),
            Err(error) => from_ghost(error),
        },
        Ok(None) => err(StatusCode::NOT_FOUND, "Integration not found", "NotFoundError"),
        Err(error) => from_ghost(error),
    }
}

pub(crate) async fn admin_add_integration(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let user = match require_integration_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(input) = first_of(&body, "integrations") else {
        return err(StatusCode::BAD_REQUEST, "No integration was given", "BadRequestError");
    };
    // Custom integrations are a plan feature on a hosted site.
    if let Err(e) =
        state.limits.error_if_would_go_over(&state.db, "customIntegrations", vuuut_db::limits::Check::default()).await
    {
        return crate::error_json(&e);
    }
    let name = input.get("name").and_then(Value::as_str).unwrap_or("");
    match repos::integrations::create_custom(&state.db, name, input.get("description").and_then(Value::as_str)).await {
        Ok(item) => {
            if let Some(icon) = input.get("icon_image").and_then(Value::as_str) {
                if let Err(error) = sqlx::query("UPDATE integrations SET icon_image = ? WHERE id = ?")
                    .bind(icon)
                    .bind(&item.id)
                    .execute(&state.db)
                    .await
                {
                    return from_ghost(vuuut_core::VuuutError::Db(error.to_string()));
                }
            }
            let item = match repos::integrations::find_by_id(&state.db, &item.id).await {
                Ok(Some(item)) => item,
                Ok(None) => return err(StatusCode::NOT_FOUND, "Integration not found", "NotFoundError"),
                Err(error) => return from_ghost(error),
            };
            let _ = repos::actions::record(&state.db, "integration", &item.id, &user.id, "added").await;
            match integration_json(&state, &item).await {
                Ok(value) => (StatusCode::CREATED, Json(json!({"integrations": [value]}))).into_response(),
                Err(error) => from_ghost(error),
            }
        }
        Err(error) => from_ghost(error),
    }
}

pub(crate) async fn admin_edit_integration(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let user = match require_integration_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let item = match repos::integrations::find_by_id(&state.db, &id).await {
        Ok(Some(item)) if item.integration_type == "custom" => item,
        Ok(_) => return err(StatusCode::NOT_FOUND, "Custom integration not found", "NotFoundError"),
        Err(error) => return from_ghost(error),
    };
    let Some(input) = first_of(&body, "integrations") else {
        return err(StatusCode::BAD_REQUEST, "No integration was given", "BadRequestError");
    };
    let name = input.get("name").and_then(Value::as_str).unwrap_or(&item.name);
    let description = input.get("description").map(|v| v.as_str()).unwrap_or(item.description.as_deref());
    if let Err(error) = repos::integrations::update_custom(&state.db, &id, name, description).await {
        return from_ghost(error);
    }
    if let Some(icon) = input.get("icon_image") {
        if let Err(error) = sqlx::query("UPDATE integrations SET icon_image = ? WHERE id = ?")
            .bind(icon.as_str())
            .bind(&id)
            .execute(&state.db)
            .await
        {
            return from_ghost(vuuut_core::VuuutError::Db(error.to_string()));
        }
    }
    let _ = repos::actions::record(&state.db, "integration", &id, &user.id, "edited").await;
    admin_read_integration(State(state), Path(id), headers).await
}

pub(crate) async fn admin_delete_integration(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let user = match require_integration_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    match repos::integrations::delete_custom(&state.db, &id).await {
        Ok(()) => {
            let _ = repos::actions::record(&state.db, "integration", &id, &user.id, "deleted").await;
            StatusCode::NO_CONTENT.into_response()
        }
        Err(error) => from_ghost(error),
    }
}

pub(crate) async fn site_info(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let _ = params;
    // The Ghost version, not this crate's. SDKs and integrations branch on
    // it to decide which API shape to speak; reporting `1.0.0` told every
    // one of them this was a pre-Ghost-5 site.
    let version = vuuut_core::GHOST_VERSION_SAFE;
    ok_json(json!({
        "site": {
            "title": state.settings.get_str("title").unwrap_or_else(|| vuuut_core::DEFAULT_SITE_TITLE.into()),
            "description": state.settings.get_str("description").unwrap_or_default(),
            "url": state.site_url(),
            "version": version,
        }
    }))
}

// ---------------------------------------------------------------------------
// webhooks — how an integration registers its own triggers
// ---------------------------------------------------------------------------

/// Ghost's webhook response shape, which its SDKs and Zapier parse.
pub(crate) fn webhook_json(w: &vuuut_db::repos::webhooks::Webhook) -> Value {
    json!({
        "id": w.id,
        "event": w.event,
        "target_url": w.target_url,
        "name": w.name,
        "secret": w.secret,
        // Preserve the stored version when editing a webhook.
        "api_version": w.api_version,
        "integration_id": w.integration_id,
        "last_triggered_at": w.last_triggered_at,
        "last_triggered_status": w.last_triggered_status,
        "last_triggered_error": w.last_triggered_error,
        "created_at": w.created_at,
        "updated_at": w.updated_at,
    })
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct WebhookInput {
    pub(crate) event: String,
    pub(crate) target_url: String,
    pub(crate) name: Option<String>,
    pub(crate) secret: Option<String>,
    pub(crate) integration_id: Option<String>,
}

/// Pull the one resource out of Ghost's `{webhooks: [{...}]}` envelope.
pub(crate) fn first_of<'a>(body: &'a Value, key: &str) -> Option<&'a Value> {
    body.get(key).and_then(|v| v.as_array()).and_then(|a| a.first())
}

pub(crate) fn valid_webhook_url(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.host_str().is_some())
}

pub(crate) async fn require_webhook_access(
    state: &AppState,
    headers: &HeaderMap,
    integration: &str,
) -> Result<(), Response> {
    if let Some(owner) = integration_from_api_key(state, headers).await {
        if owner == integration {
            return Ok(());
        }
        return Err(err(StatusCode::FORBIDDEN, "Cannot modify another integration's webhooks", "NoPermissionError"));
    }
    require_integration_admin(state, headers).await.map(|_| ())
}

/// `POST /webhooks/` — register a listener.
///
/// The integration is taken from the authenticating key when the body does
/// not name one, which is exactly how Zapier calls this: it knows its own
/// token, not the integration id behind it.
pub(crate) async fn admin_add_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = require_user(&state, &headers).await {
        return r;
    }
    let Some(input) = first_of(&body, "webhooks").and_then(|v| serde_json::from_value::<WebhookInput>(v.clone()).ok())
    else {
        return err(StatusCode::BAD_REQUEST, "No webhook was given", "BadRequestError");
    };

    if !crate::webhooks::is_known_event(&input.event) {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            &format!("Unknown webhook event: {}", input.event),
            "ValidationError",
        );
    }
    if !valid_webhook_url(&input.target_url) {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "target_url must be an http or https URL", "ValidationError");
    }
    if let Err(message) = crate::net::chosen(&state, &input.target_url) {
        return err(StatusCode::UNPROCESSABLE_ENTITY, message, "ValidationError");
    }

    // The integration the webhook belongs to: the one the body named, else
    // the one behind the authenticating key — which is how Zapier calls
    // this, knowing its token but not the integration id behind it.
    let integration_id = match input.integration_id.clone() {
        Some(id) => id,
        None => match integration_from_api_key(&state, &headers).await {
            Some(id) => id,
            None => match default_integration_id(&state).await {
                Some(id) => id,
                None => {
                    return err(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "No integration to attach this webhook to",
                        "ValidationError",
                    )
                }
            },
        },
    };

    if let Err(response) = require_webhook_access(&state, &headers, &integration_id).await {
        return response;
    }
    if !matches!(repos::integrations::find_by_id(&state.db, &integration_id).await, Ok(Some(_))) {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "Integration not found", "ValidationError");
    }
    match repos::webhooks::create(
        &state.db,
        &integration_id,
        &input.event,
        &input.target_url,
        input.name.as_deref().unwrap_or(""),
        input.secret.as_deref().unwrap_or(""),
    )
    .await
    {
        Ok(w) => (StatusCode::CREATED, Json(json!({ "webhooks": [webhook_json(&w)] }))).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.message(), "InternalServerError"),
    }
}

/// `PUT /webhooks/{id}` — repoint or rename an existing listener.
pub(crate) async fn admin_edit_webhook(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = require_user(&state, &headers).await {
        return r;
    }
    let Ok(Some(existing)) = repos::webhooks::find(&state.db, &id).await else {
        return err(StatusCode::NOT_FOUND, "Webhook not found", "NotFoundError");
    };
    if let Err(response) = require_webhook_access(&state, &headers, &existing.integration_id).await {
        return response;
    }
    let input = first_of(&body, "webhooks").cloned().unwrap_or(Value::Null);
    let take = |key: &str, fallback: &str| -> String {
        input.get(key).and_then(|v| v.as_str()).unwrap_or(fallback).to_string()
    };

    let event = take("event", &existing.event);
    if !crate::webhooks::is_known_event(&event) {
        return err(StatusCode::UNPROCESSABLE_ENTITY, &format!("Unknown webhook event: {event}"), "ValidationError");
    }
    let target_url = take("target_url", &existing.target_url);
    let name = take("name", existing.name.as_deref().unwrap_or(""));
    let secret = take("secret", existing.secret.as_deref().unwrap_or(""));
    if !valid_webhook_url(&target_url) {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "target_url must be an http or https URL", "ValidationError");
    }
    if let Err(message) = crate::net::chosen(&state, &target_url) {
        return err(StatusCode::UNPROCESSABLE_ENTITY, message, "ValidationError");
    }

    if sqlx::query("UPDATE webhooks SET event = ?, target_url = ?, name = ?, secret = ?, updated_at = ? WHERE id = ?")
        .bind(&event)
        .bind(&target_url)
        .bind(&name)
        .bind(&secret)
        .bind(vuuut_core::dates::now_db())
        .bind(&id)
        .execute(&state.db)
        .await
        .is_err()
    {
        return err(StatusCode::INTERNAL_SERVER_ERROR, "Could not save", "InternalServerError");
    }
    match repos::webhooks::find(&state.db, &id).await {
        Ok(Some(w)) => Json(json!({ "webhooks": [webhook_json(&w)] })).into_response(),
        _ => err(StatusCode::NOT_FOUND, "Webhook not found", "NotFoundError"),
    }
}

/// `DELETE /webhooks/{id}` — how an integration cleans up after itself when
/// a trigger is switched off at the other end.
pub(crate) async fn admin_delete_webhook(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = require_user(&state, &headers).await {
        return r;
    }
    let existing = match repos::webhooks::find(&state.db, &id).await {
        Ok(Some(existing)) => existing,
        _ => return err(StatusCode::NOT_FOUND, "Webhook not found", "NotFoundError"),
    };
    if let Err(response) = require_webhook_access(&state, &headers, &existing.integration_id).await {
        return response;
    }
    match repos::webhooks::delete(&state.db, &id).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.message(), "InternalServerError"),
    }
}

/// The integration behind the authenticating Admin API key, if a key was
/// used. Re-verifies the token rather than threading it down from
/// authentication, which keeps this a plain function of the request.
pub(crate) async fn integration_from_api_key(state: &AppState, headers: &HeaderMap) -> Option<String> {
    let header = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let token = crate::apikey_auth::token_from_header(header)?;
    crate::apikey_auth::verify(state, token, "admin").await?.integration_id
}

/// The integration a webhook lands on when nothing names one: the first
/// custom integration, else any. A webhook row must belong to something —
/// the column is a foreign key.
pub(crate) async fn default_integration_id(state: &AppState) -> Option<String> {
    sqlx::query_scalar::<_, String>("SELECT id FROM integrations ORDER BY type = 'custom' DESC, created_at LIMIT 1")
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
}
