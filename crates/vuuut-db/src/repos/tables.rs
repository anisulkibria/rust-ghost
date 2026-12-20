//! Tables (Tools → Tables): one row each, the whole table a JSON document in
//! `data`.
//!
//! Every query binds its values. `data` is `MEDIUMTEXT` on MySQL and so is
//! read through [`crate::types::Text`]. Documents go in only after
//! `vuuut_core::tables::normalise` and come out through
//! `vuuut_core::tables::parse`, which normalises again.
//!
//! Every write empties the page cache (`content::touch`): a table shows on
//! pages that were not themselves edited.

use super::dberr;
use crate::types::Text;
use crate::Db;
use vuuut_core::tables::{self as rules, Table};
use vuuut_core::{dates, ids, Result};

#[derive(Debug, Clone)]
pub struct TableRow {
    pub id: String,
    pub name: String,
    pub slug: String,
    /// `active` or `draft`.
    pub status: String,
    pub cols: i64,
    pub rows: i64,
    pub data: Table,
    pub created_at: String,
    pub updated_at: String,
}

impl TableRow {
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }
}

type Row = (String, String, String, String, i64, i64, Text, String, String);
const COLS: &str = "id, name, slug, status, cols, rows_count, data, created_at, updated_at";

fn to_row((id, name, slug, status, cols, rows, data, created_at, updated_at): Row) -> TableRow {
    TableRow { id, name, slug, status, cols, rows, data: rules::parse(&data), created_at, updated_at }
}

/// Every table, newest edit first. Parses each document; for a list that
/// only needs names, see [`names`].
pub async fn list(pool: &Db) -> Result<Vec<TableRow>> {
    let rows: Vec<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM data_tables ORDER BY updated_at DESC"))
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    Ok(rows.into_iter().map(to_row).collect())
}

/// `(id, slug, name, active, cols, rows)` without reading the documents.
pub async fn names(pool: &Db) -> Result<Vec<(String, String, String, bool, i64, i64)>> {
    let rows: Vec<(String, String, String, String, i64, i64)> =
        sqlx::query_as("SELECT id, slug, name, status, cols, rows_count FROM data_tables ORDER BY name")
            .fetch_all(pool)
            .await
            .map_err(dberr)?;
    Ok(rows.into_iter().map(|(id, slug, name, status, c, r)| (id, slug, name, status == "active", c, r)).collect())
}

pub async fn find(pool: &Db, id: &str) -> Result<Option<TableRow>> {
    let row: Option<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM data_tables WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    Ok(row.map(to_row))
}

/// By id or by slug — what a card, a theme helper or a builder widget names.
pub async fn find_by_handle(pool: &Db, handle: &str) -> Result<Option<TableRow>> {
    let row: Option<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM data_tables WHERE id = ? OR slug = ? LIMIT 1"))
        .bind(handle)
        .bind(handle)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    Ok(row.map(to_row))
}

/// A slug nobody else has: `prices`, else `prices-2`, `prices-3`…
pub async fn free_slug(pool: &Db, wanted: &str, except_id: Option<&str>) -> Result<String> {
    let mut base = rules::slugify(wanted);
    if base.is_empty() {
        base = "table".into();
    }
    for n in 1..500 {
        let candidate = if n == 1 { base.clone() } else { format!("{base}-{n}") };
        let taken: Option<(String,)> = sqlx::query_as("SELECT id FROM data_tables WHERE slug = ?")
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

fn encode(data: &Table) -> (Table, String) {
    let data = rules::normalise(data.clone());
    let json = serde_json::to_string(&data).unwrap_or_else(|_| "{}".into());
    (data, json)
}

pub async fn insert(pool: &Db, name: &str, status: &str, data: &Table) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let slug = free_slug(pool, name, None).await?;
    let (data, json) = encode(data);
    sqlx::query("INSERT INTO data_tables (id, name, slug, status, cols, rows_count, data, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?)")
        .bind(&id)
        .bind(name)
        .bind(&slug)
        .bind(status)
        .bind(data.columns.len() as i64)
        .bind(data.rows.len() as i64)
        .bind(Text(json))
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

pub async fn update(pool: &Db, id: &str, name: &str, slug: &str, status: &str, data: &Table) -> Result<()> {
    let (data, json) = encode(data);
    let slug = free_slug(pool, if slug.is_empty() { name } else { slug }, Some(id)).await?;
    sqlx::query("UPDATE data_tables SET name = ?, slug = ?, status = ?, cols = ?, rows_count = ?, data = ?, updated_at = ? WHERE id = ?")
        .bind(name)
        .bind(&slug)
        .bind(status)
        .bind(data.columns.len() as i64)
        .bind(data.rows.len() as i64)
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
    sqlx::query("DELETE FROM data_tables WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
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
