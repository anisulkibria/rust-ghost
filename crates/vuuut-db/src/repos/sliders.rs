//! Sliders: one row each, the whole slider a JSON document in `data`.
//!
//! Every query binds its values; nothing from a request is spliced into SQL.
//! `data` is `MEDIUMTEXT` on MySQL and so is read through
//! [`crate::types::Text`]. Documents go in only after
//! `vuuut_core::sliders::normalise` and come out through
//! `vuuut_core::sliders::parse`, which normalises again.
//!
//! Every write empties the page cache (`content::touch`): a slider shows on
//! pages that were not themselves edited.

use super::dberr;
use crate::types::Text;
use crate::Db;
use vuuut_core::sliders::{self as rules, Slider};
use vuuut_core::{dates, ids, Result};

#[derive(Debug, Clone)]
pub struct SliderRow {
    pub id: String,
    pub name: String,
    pub slug: String,
    /// `active` or `draft`.
    pub status: String,
    pub kind: String,
    pub data: Slider,
    pub created_at: String,
    pub updated_at: String,
}

impl SliderRow {
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }
}

type Row = (String, String, String, String, String, Text, String, String);
const COLS: &str = "id, name, slug, status, kind, data, created_at, updated_at";

fn to_row((id, name, slug, status, kind, data, created_at, updated_at): Row) -> SliderRow {
    SliderRow { id, name, slug, status, kind, data: rules::parse(&data), created_at, updated_at }
}

pub async fn list(pool: &Db) -> Result<Vec<SliderRow>> {
    let rows: Vec<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM sliders ORDER BY updated_at DESC"))
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    Ok(rows.into_iter().map(to_row).collect())
}

pub async fn find(pool: &Db, id: &str) -> Result<Option<SliderRow>> {
    let row: Option<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM sliders WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    Ok(row.map(to_row))
}

/// By id or by slug — what a card, a theme helper or a builder widget names.
pub async fn find_by_handle(pool: &Db, handle: &str) -> Result<Option<SliderRow>> {
    let row: Option<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM sliders WHERE id = ? OR slug = ? LIMIT 1"))
        .bind(handle)
        .bind(handle)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    Ok(row.map(to_row))
}

/// A slug nobody else has: `hero`, else `hero-2`, `hero-3`…
pub async fn free_slug(pool: &Db, wanted: &str, except_id: Option<&str>) -> Result<String> {
    let base = rules::slugify(wanted);
    for n in 1..500 {
        let candidate = if n == 1 { base.clone() } else { format!("{base}-{n}") };
        let taken: Option<(String,)> = sqlx::query_as("SELECT id FROM sliders WHERE slug = ?")
            .bind(&candidate)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?;
        match taken {
            None => return Ok(candidate),
            Some((id,)) if Some(id.as_str()) == except_id => return Ok(candidate),
            _ => {}
        }
    }
    Ok(format!("{base}-{}", ids::random_hex(6)))
}

pub async fn insert(pool: &Db, name: &str, status: &str, data: &Slider) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let slug = free_slug(pool, name, None).await?;
    let data = rules::normalise(data.clone());
    let json = serde_json::to_string(&data).unwrap_or_else(|_| "{}".into());
    sqlx::query("INSERT INTO sliders (id, name, slug, status, kind, data, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?)")
        .bind(&id)
        .bind(name)
        .bind(&slug)
        .bind(status)
        .bind(&data.kind)
        .bind(Text(json))
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

pub async fn update(pool: &Db, id: &str, name: &str, slug: &str, status: &str, data: &Slider) -> Result<()> {
    let data = rules::normalise(data.clone());
    let json = serde_json::to_string(&data).unwrap_or_else(|_| "{}".into());
    let slug = free_slug(pool, if slug.is_empty() { name } else { slug }, Some(id)).await?;
    sqlx::query("UPDATE sliders SET name = ?, slug = ?, status = ?, kind = ?, data = ?, updated_at = ? WHERE id = ?")
        .bind(name)
        .bind(&slug)
        .bind(status)
        .bind(&data.kind)
        .bind(Text(json))
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM sliders WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// A copy named "… (copy)", saved as a draft so it shows nowhere until
/// somebody means it to.
pub async fn duplicate(pool: &Db, id: &str) -> Result<Option<String>> {
    let Some(row) = find(pool, id).await? else { return Ok(None) };
    let name = format!("{} (copy)", row.name);
    insert(pool, &name, "draft", &row.data).await.map(Some)
}
