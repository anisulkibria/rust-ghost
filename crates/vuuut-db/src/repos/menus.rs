//! Mega menus: one row each, the whole menu a JSON document in `data`.
//!
//! Every query binds its values. `data` is `MEDIUMTEXT` on MySQL and so is
//! read through [`crate::types::Text`]. Documents go in only after
//! `vuuut_core::menus::mega::normalise` and come out through
//! `vuuut_core::menus::mega::parse`, which normalises again.
//!
//! Every write empties the page cache (`content::touch`): a mega menu is on
//! every page of the site.

use super::dberr;
use crate::types::Text;
use crate::Db;
use vuuut_core::menus::mega::{self as rules, MegaMenu};
use vuuut_core::{dates, ids, Result};

#[derive(Debug, Clone)]
pub struct MegaMenuRow {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub data: MegaMenu,
    pub created_at: String,
    pub updated_at: String,
}

type Row = (String, String, String, Text, String, String);
const COLS: &str = "id, name, slug, data, created_at, updated_at";

fn to_row((id, name, slug, data, created_at, updated_at): Row) -> MegaMenuRow {
    MegaMenuRow { id, name, slug, data: rules::parse(&data), created_at, updated_at }
}

pub async fn list(pool: &Db) -> Result<Vec<MegaMenuRow>> {
    let rows: Vec<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM mega_menus ORDER BY updated_at DESC"))
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    Ok(rows.into_iter().map(to_row).collect())
}

pub async fn find(pool: &Db, id: &str) -> Result<Option<MegaMenuRow>> {
    let row: Option<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM mega_menus WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    Ok(row.map(to_row))
}

/// By id or by slug — what a theme helper or the primary-menu setting names.
pub async fn find_by_handle(pool: &Db, handle: &str) -> Result<Option<MegaMenuRow>> {
    let row: Option<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM mega_menus WHERE id = ? OR slug = ? LIMIT 1"))
        .bind(handle)
        .bind(handle)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    Ok(row.map(to_row))
}

/// A slug nobody else has: `main`, else `main-2`, `main-3`…
pub async fn free_slug(pool: &Db, wanted: &str, except_id: Option<&str>) -> Result<String> {
    let mut base = rules::slugify(wanted);
    if base == "slider" {
        base = "menu".into();
    }
    for n in 1..500 {
        let candidate = if n == 1 { base.clone() } else { format!("{base}-{n}") };
        let taken: Option<(String,)> = sqlx::query_as("SELECT id FROM mega_menus WHERE slug = ?")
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

pub async fn insert(pool: &Db, name: &str, data: &MegaMenu) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let slug = free_slug(pool, name, None).await?;
    let data = rules::normalise(data.clone());
    let json = serde_json::to_string(&data).unwrap_or_else(|_| "{}".into());
    sqlx::query("INSERT INTO mega_menus (id, name, slug, items, data, created_at, updated_at) VALUES (?,?,?,?,?,?,?)")
        .bind(&id)
        .bind(name)
        .bind(&slug)
        .bind(data.items.len() as i64)
        .bind(Text(json))
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

pub async fn update(pool: &Db, id: &str, name: &str, slug: &str, data: &MegaMenu) -> Result<()> {
    let data = rules::normalise(data.clone());
    let json = serde_json::to_string(&data).unwrap_or_else(|_| "{}".into());
    let slug = free_slug(pool, if slug.is_empty() { name } else { slug }, Some(id)).await?;
    sqlx::query("UPDATE mega_menus SET name = ?, slug = ?, items = ?, data = ?, updated_at = ? WHERE id = ?")
        .bind(name)
        .bind(&slug)
        .bind(data.items.len() as i64)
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
    sqlx::query("DELETE FROM mega_menus WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// A copy named "… (copy)". Never the primary menu until somebody makes it so.
pub async fn duplicate(pool: &Db, id: &str) -> Result<Option<String>> {
    let Some(row) = find(pool, id).await? else { return Ok(None) };
    let name = format!("{} (copy)", row.name);
    insert(pool, &name, &row.data).await.map(Some)
}
