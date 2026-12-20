//! User Roles & Permissions: custom roles, who holds them, per-person
//! overrides and the change log. The built-in roles' grants stay in the
//! `permissions` setting; the rules are `vuuut_core::permissions`.

use super::dberr;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::permissions::{self as rules, CustomRole, Grants, Overrides, RoleInput};
use vuuut_core::{dates, ids, Result};

#[derive(sqlx::FromRow)]
struct Row {
    slug: String,
    name: String,
    description: String,
    base_role: String,
    color: String,
    // MEDIUMTEXT on MySQL, which arrives as a blob.
    grants: crate::types::Text,
}

impl Row {
    fn into_role(self) -> CustomRole {
        let base = if rules::EDITABLE_ROLES.contains(&self.base_role.as_str()) {
            self.base_role
        } else {
            "Contributor".to_string()
        };
        let defaults = rules::defaults(&base);
        CustomRole {
            grants: Grants::from_value(
                serde_json::from_str::<serde_json::Value>(&self.grants.0).ok().as_ref(),
                &defaults,
            ),
            slug: self.slug,
            name: self.name,
            description: self.description,
            base,
            color: self.color,
        }
    }
}

const COLS: &str = "slug, name, description, base_role, color, COALESCE(grants, '') AS grants";

pub async fn roles(pool: &Db) -> Vec<CustomRole> {
    sqlx::query_as::<_, Row>(&format!("SELECT {COLS} FROM staff_roles ORDER BY name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(Row::into_role)
        .collect()
}

pub async fn role(pool: &Db, slug: &str) -> Option<CustomRole> {
    sqlx::query_as::<_, Row>(&format!("SELECT {COLS} FROM staff_roles WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .map(Row::into_role)
}

/// Create a role with `grants` (a clone, or its base's defaults).
pub async fn create(pool: &Db, input: &RoleInput, grants: &Grants) -> Result<()> {
    let now = dates::now_db();
    sqlx::query("INSERT INTO staff_roles (slug, name, description, base_role, color, grants, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?)")
        .bind(&input.slug).bind(&input.name).bind(&input.description).bind(&input.base).bind(&input.color).bind(grants.to_value().to_string()).bind(&now).bind(&now)
        .execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Name, description, colour and base. The slug never changes: assignments
/// and backups point at it.
pub async fn update_details(pool: &Db, slug: &str, input: &RoleInput) -> Result<()> {
    sqlx::query(
        "UPDATE staff_roles SET name = ?, description = ?, base_role = ?, color = ?, updated_at = ? WHERE slug = ?",
    )
    .bind(&input.name)
    .bind(&input.description)
    .bind(&input.base)
    .bind(&input.color)
    .bind(dates::now_db())
    .bind(slug)
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(())
}

pub async fn set_grants(pool: &Db, slug: &str, grants: &Grants) -> Result<()> {
    sqlx::query("UPDATE staff_roles SET grants = ?, updated_at = ? WHERE slug = ?")
        .bind(grants.to_value().to_string())
        .bind(dates::now_db())
        .bind(slug)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Delete a role. Its holders fall back to their built-in role.
pub async fn delete(pool: &Db, slug: &str) -> Result<()> {
    sqlx::query("DELETE FROM staff_role_assignments WHERE role_slug = ?")
        .bind(slug)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM staff_roles WHERE slug = ?").bind(slug).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Replace one role wholesale (restoring a backup).
pub async fn upsert(pool: &Db, r: &CustomRole) -> Result<()> {
    let input = RoleInput {
        name: r.name.clone(),
        slug: r.slug.clone(),
        description: r.description.clone(),
        base: r.base.clone(),
        color: r.color.clone(),
    };
    if role(pool, &r.slug).await.is_some() {
        update_details(pool, &r.slug, &input).await?;
        set_grants(pool, &r.slug, &r.grants).await
    } else {
        create(pool, &input, &r.grants).await
    }
}

// ---------------------------------------------------------------------------
// assignments
// ---------------------------------------------------------------------------

pub async fn assignment(pool: &Db, user_id: &str) -> Option<String> {
    sqlx::query_scalar::<_, String>("SELECT role_slug FROM staff_role_assignments WHERE user_id = ?")
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn assignments(pool: &Db) -> HashMap<String, String> {
    sqlx::query_as::<_, (String, String)>("SELECT user_id, role_slug FROM staff_role_assignments")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

/// Holders per role slug.
pub async fn holder_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT role_slug, COUNT(*) FROM staff_role_assignments GROUP BY role_slug")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

pub async fn assign(pool: &Db, user_id: &str, slug: Option<&str>) -> Result<()> {
    sqlx::query("DELETE FROM staff_role_assignments WHERE user_id = ?")
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    if let Some(s) = slug {
        sqlx::query("INSERT INTO staff_role_assignments (user_id, role_slug, assigned_at) VALUES (?,?,?)")
            .bind(user_id)
            .bind(s)
            .bind(dates::now_db())
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// overrides
// ---------------------------------------------------------------------------

pub async fn overrides(pool: &Db, user_id: &str) -> (Overrides, String) {
    sqlx::query_as::<_, (crate::types::Text, String)>(
        "SELECT COALESCE(overrides, ''), note FROM staff_user_overrides WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .map(|(o, n)| (Overrides::from_value(serde_json::from_str::<serde_json::Value>(&o.0).ok().as_ref()), n))
    .unwrap_or_default()
}

pub async fn all_overrides(pool: &Db) -> HashMap<String, Overrides> {
    sqlx::query_as::<_, (String, crate::types::Text)>(
        "SELECT user_id, COALESCE(overrides, '') FROM staff_user_overrides",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|(u, o)| (u, Overrides::from_value(serde_json::from_str::<serde_json::Value>(&o.0).ok().as_ref())))
    .collect()
}

/// Save (or, when empty, clear) one person's overrides.
pub async fn set_overrides(pool: &Db, user_id: &str, o: &Overrides, note: &str) -> Result<()> {
    sqlx::query("DELETE FROM staff_user_overrides WHERE user_id = ?")
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    if !o.is_empty() || !note.is_empty() {
        sqlx::query("INSERT INTO staff_user_overrides (user_id, overrides, note, updated_at) VALUES (?,?,?,?)")
            .bind(user_id)
            .bind(o.to_value().to_string())
            .bind(note)
            .bind(dates::now_db())
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(())
}

/// Everything the middleware needs about one person, in two queries: their
/// custom role (if any) and their overrides.
pub async fn access_for(pool: &Db, user_id: &str) -> (Option<CustomRole>, Overrides) {
    let custom = match assignment(pool, user_id).await {
        Some(slug) => role(pool, &slug).await,
        None => None,
    };
    (custom, overrides(pool, user_id).await.0)
}

/// A person leaving the staff takes their assignment and overrides with them.
pub async fn forget_user(pool: &Db, user_id: &str) -> Result<()> {
    sqlx::query("DELETE FROM staff_role_assignments WHERE user_id = ?")
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM staff_user_overrides WHERE user_id = ?")
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// the change log
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Event {
    pub id: String,
    pub actor_id: String,
    pub actor_name: String,
    pub action: String,
    pub subject: String,
    pub detail: String,
    pub created_at: String,
}

/// Record a change in the site's audit log, Ghost's `actions` table, as
/// `resource_type = 'staff_role'`, `event` = the action. The subject, the
/// detail and the actor's name at the time go in `context`, so the line still
/// says who did it after that staff user is gone. (It was its own
/// `permission_events` table until migration 0097.)
pub async fn log(pool: &Db, actor_id: &str, actor_name: &str, action: &str, subject: &str, detail: &str) {
    let detail: String = detail.chars().take(1000).collect();
    let subject: String = subject.chars().take(191).collect();
    let context = serde_json::json!({ "actor_name": actor_name, "subject": subject, "detail": detail }).to_string();
    let _ = sqlx::query(
        "INSERT INTO actions (id, resource_id, resource_type, actor_id, actor_type, event, context, created_at) \
         VALUES (?, NULL, 'staff_role', ?, 'user', ?, ?, ?)",
    )
    .bind(ids::new_id())
    .bind(actor_id)
    .bind(action)
    .bind(context)
    .bind(dates::now_db())
    .execute(pool)
    .await;
}

pub async fn events(pool: &Db, limit: i64, offset: i64) -> (Vec<Event>, i64) {
    let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM actions WHERE resource_type = 'staff_role'")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(
        "SELECT id, actor_id, event, COALESCE(context, '') AS context, created_at FROM actions \
         WHERE resource_type = 'staff_role' ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?",
    )
    .bind(limit.clamp(1, 500))
    .bind(offset.max(0))
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let rows = rows
        .into_iter()
        .map(|(id, actor_id, action, context, created_at)| {
            let c: serde_json::Value = serde_json::from_str(&context).unwrap_or_default();
            let text = |k: &str| c.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            Event {
                id,
                actor_id,
                actor_name: text("actor_name"),
                action,
                subject: text("subject"),
                detail: text("detail"),
                created_at,
            }
        })
        .collect();
    (rows, total)
}
