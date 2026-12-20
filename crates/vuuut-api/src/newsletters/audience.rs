//! Independent newsletter targeting, validated before publishing or scheduling.
use crate::AppState;
use serde::{Deserialize, Serialize};
use vuuut_core::{Result, VuuutError};
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Audience {
    pub newsletter_id: Option<String>,
    pub filter: Option<String>,
    pub include_preview: bool,
}
pub async fn load(state: &AppState, id: &str) -> Result<Audience> {
    let row: (Option<String>, Option<vuuut_db::types::Text>, i64) = sqlx::query_as(
        "SELECT newsletter_id,newsletter_audience_filter,newsletter_include_preview FROM posts WHERE id=?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| VuuutError::Db(e.to_string()))?;
    Ok(Audience { newsletter_id: row.0, filter: row.1.map(|t| t.0), include_preview: row.2 != 0 })
}
pub async fn validate(state: &AppState, audience: &Audience) -> Result<()> {
    if let Some(filter) = audience.filter.as_deref().filter(|s| !s.is_empty()) {
        if filter.len() > 2000 {
            return Err(VuuutError::BadRequest("Audience filter is too long".into()));
        }
        let expression = vuuut_nql::parse(filter)?;
        vuuut_nql::compile(&expression, "members")?;
    }
    if let Some(id) = audience.newsletter_id.as_deref().filter(|s| !s.is_empty()) {
        let active: bool =
            sqlx::query_scalar::<_, i64>("SELECT EXISTS(SELECT 1 FROM newsletters WHERE id=? AND status='active')")
                .bind(id)
                .fetch_one(&state.db)
                .await
                .map_err(|e| VuuutError::Db(e.to_string()))?
                != 0;
        if !active {
            return Err(VuuutError::BadRequest("Choose an active newsletter".into()));
        }
    }
    Ok(())
}
pub async fn save(state: &AppState, id: &str, audience: &Audience) -> Result<()> {
    validate(state, audience).await?;
    sqlx::query(
        "UPDATE posts SET newsletter_id=?,newsletter_audience_filter=?,newsletter_include_preview=? WHERE id=?",
    )
    .bind(audience.newsletter_id.as_deref().filter(|s| !s.is_empty()))
    .bind(audience.filter.as_deref().filter(|s| !s.is_empty()))
    .bind(audience.include_preview)
    .bind(id)
    .execute(&state.db)
    .await
    .map_err(|e| VuuutError::Db(e.to_string()))?;
    Ok(())
}
