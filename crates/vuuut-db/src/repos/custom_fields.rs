//! Tools → Custom fields: the field groups, and the one write a post's values
//! need outside the editor's save.
//!
//! Definitions live in `custom_field_groups`; values live on the post, in
//! `posts.custom_fields`, and are written by `posts::insert` / `posts::update`
//! like every other column (see `0050_custom_fields.sql`). Every group that
//! reaches this module has already been through
//! `vuuut_core::custom_fields::clean_group`.

use super::dberr;
use crate::Db;
use serde_json::Value;
use vuuut_core::custom_fields::{FieldDef, GroupDef, Location};
use vuuut_core::{dates, ids, Result, VuuutError};

#[derive(Clone, Debug)]
pub struct Group {
    pub id: String,
    pub def: GroupDef,
    pub active: bool,
    pub sort_order: i64,
    /// The theme this group came from; empty when made on the screen.
    pub source: String,
    pub updated_at: String,
}

impl Group {
    /// Whether the editor shows this group for an entry of `post_type`
    /// carrying `tag_slugs`.
    pub fn applies(&self, post_type: &str, tag_slugs: &[String], theme: &str) -> bool {
        self.active
            && self.def.used_by(theme)
            && self.def.location.covers(post_type)
            && (self.def.tag.is_empty() || post_type != "post" || tag_slugs.iter().any(|t| *t == self.def.tag))
    }
}

fn from_row(row: &sqlx::any::AnyRow) -> sqlx::Result<Group> {
    use sqlx::Row;
    let fields: Vec<FieldDef> =
        crate::types::long_opt(row, "fields")?.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let location: String = row.try_get("location")?;
    Ok(Group {
        id: row.try_get("id")?,
        def: GroupDef {
            name: row.try_get("name")?,
            description: row.try_get("description")?,
            location: Location::from_key(&location).unwrap_or_default(),
            tag: row.try_get("tag")?,
            themes: row
                .try_get::<String, _>("themes")?
                .split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_string)
                .collect(),
            fields,
        },
        active: crate::types::flag(row, "active"),
        sort_order: row.try_get("sort_order")?,
        source: row.try_get("source")?,
        updated_at: row.try_get("updated_at")?,
    })
}

const COLS: &str = "id, name, description, location, tag, themes, fields, active, sort_order, source, updated_at";

/// Every group, in the order the editor shows them.
pub async fn groups(pool: &Db) -> Vec<Group> {
    let rows = sqlx::query(&format!("SELECT {COLS} FROM custom_field_groups ORDER BY sort_order, created_at, id"))
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    rows.iter().filter_map(|r| from_row(r).ok()).collect()
}

pub async fn find(pool: &Db, id: &str) -> Option<Group> {
    let row = sqlx::query(&format!("SELECT {COLS} FROM custom_field_groups WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()?;
    from_row(&row).ok()
}

/// The keys every group but `except` uses — what `clean_group` must not
/// reuse.
pub async fn keys_taken(pool: &Db, except: Option<&str>) -> Vec<String> {
    groups(pool)
        .await
        .into_iter()
        .filter(|g| Some(g.id.as_str()) != except)
        .flat_map(|g| g.def.fields.into_iter().map(|f| f.key))
        .collect()
}

fn fields_json(def: &GroupDef) -> Result<String> {
    serde_json::to_string(&def.fields).map_err(|e| VuuutError::Internal(e.to_string()))
}

pub async fn insert(pool: &Db, def: &GroupDef, source: &str) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let next: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(sort_order), -1) + 1 FROM custom_field_groups")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    sqlx::query(
        "INSERT INTO custom_field_groups (id, name, description, location, tag, themes, fields, active, sort_order, source, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, 1, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&def.name)
    .bind(&def.description)
    .bind(def.location.key())
    .bind(&def.tag)
    .bind(def.themes.join(","))
    .bind(fields_json(def)?)
    .bind(next)
    .bind(source)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(id)
}

pub async fn update(pool: &Db, id: &str, def: &GroupDef, active: bool) -> Result<()> {
    sqlx::query("UPDATE custom_field_groups SET name = ?, description = ?, location = ?, tag = ?, themes = ?, fields = ?, active = ?, updated_at = ? WHERE id = ?")
        .bind(&def.name)
        .bind(&def.description)
        .bind(def.location.key())
        .bind(&def.tag)
        .bind(def.themes.join(","))
        .bind(fields_json(def)?)
        .bind(i64::from(active))
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// Removes the definition only: the values stay on the posts, and come back
/// the moment a field with the same key is defined again.
pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM custom_field_groups WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Move a group one place up (`-1`) or down (`1`) in the editor.
pub async fn shift(pool: &Db, id: &str, by: i64) -> Result<()> {
    let mut all = groups(pool).await;
    let Some(i) = all.iter().position(|g| g.id == id) else { return Ok(()) };
    let j = i as i64 + by;
    if j < 0 || j as usize >= all.len() {
        return Ok(());
    }
    all.swap(i, j as usize);
    for (n, g) in all.iter().enumerate() {
        sqlx::query("UPDATE custom_field_groups SET sort_order = ? WHERE id = ?")
            .bind(n as i64)
            .bind(&g.id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(())
}

/// How many posts and pages hold a value for `key`. A substring match on the
/// stored JSON: keys are `[a-z0-9_]`, so `"key":` cannot appear inside a
/// value's own text without its quotes being escaped.
pub async fn usage(pool: &Db, key: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM posts WHERE custom_fields LIKE ?")
        .bind(format!("%\"{key}\":%"))
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

/// How many posts and pages hold a value for any of `keys`.
pub async fn usage_any(pool: &Db, keys: &[String]) -> i64 {
    if keys.is_empty() {
        return 0;
    }
    let clause = vec!["custom_fields LIKE ?"; keys.len()].join(" OR ");
    let sql = format!("SELECT COUNT(*) FROM posts WHERE {clause}");
    let mut q = sqlx::query_scalar::<_, i64>(&sql);
    for k in keys {
        q = q.bind(format!("%\"{k}\":%"));
    }
    q.fetch_one(pool).await.unwrap_or(0)
}

/// Public tags as (slug, name), for the "only for posts tagged" choice.
pub async fn tag_choices(pool: &Db) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, String)>("SELECT slug, name FROM tags WHERE visibility = 'public' AND slug IS NOT NULL AND name IS NOT NULL ORDER BY name")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// Every post that holds custom field values, as (id, values). Read whole:
/// the values are JSON, and neither engine's JSON functions are portable
/// enough to ask "which keys" in SQL.
async fn posts_with_values(pool: &Db) -> Vec<(String, serde_json::Map<String, Value>)> {
    use sqlx::Row;
    let rows = sqlx::query("SELECT id, custom_fields FROM posts WHERE custom_fields IS NOT NULL AND custom_fields <> '' AND custom_fields <> '{}'")
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    rows.iter()
        .filter_map(|r| {
            let id: String = r.try_get("id").ok()?;
            let raw = crate::types::long_opt(r, "custom_fields").ok().flatten()?;
            match serde_json::from_str::<Value>(&raw).ok()? {
                Value::Object(m) if !m.is_empty() => Some((id, m)),
                _ => None,
            }
        })
        .collect()
}

/// Values stored under keys no group defines any more, as (key, how many
/// entries hold one), A–Z. What a group deleted "keeping the data" leaves.
pub async fn orphans(pool: &Db) -> Vec<(String, i64)> {
    let defined = keys_taken(pool, None).await;
    let mut counts: std::collections::BTreeMap<String, i64> = std::collections::BTreeMap::new();
    for (_, values) in posts_with_values(pool).await {
        for key in values.keys().filter(|k| !defined.contains(k)) {
            *counts.entry(key.clone()).or_default() += 1;
        }
    }
    counts.into_iter().collect()
}

/// Remove `keys` from every post's values. Returns how many entries changed.
/// Does not move `updated_at`: nobody edited those posts.
pub async fn delete_values(pool: &Db, keys: &[String]) -> Result<i64> {
    let mut changed = 0;
    for (id, mut values) in posts_with_values(pool).await {
        let before = values.len();
        values.retain(|k, _| !keys.contains(k));
        if values.len() == before {
            continue;
        }
        sqlx::query("UPDATE posts SET custom_fields = ? WHERE id = ?")
            .bind(Value::Object(values).to_string())
            .bind(&id)
            .execute(pool)
            .await
            .map_err(dberr)?;
        changed += 1;
    }
    if changed > 0 {
        crate::content::touch();
    }
    Ok(changed)
}

/// Write a post's values directly, outside the editor — for imports and
/// theme demos. Does not move `updated_at`: this is the post as it was made.
pub async fn set_values(pool: &Db, post_id: &str, values: &Value) -> Result<()> {
    sqlx::query("UPDATE posts SET custom_fields = ? WHERE id = ?")
        .bind(values.to_string())
        .bind(post_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}
