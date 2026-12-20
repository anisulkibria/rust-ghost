//! Settings repository rows (cache lives in settings_cache.rs).
use crate::Db;
use vuuut_core::{dates, ids, models::Setting, Result};

pub async fn all(pool: &Db) -> Result<Vec<Setting>> {
    let rows = sqlx::query_as::<
        _,
        (String, String, String, Option<crate::types::Text>, Option<String>, Option<String>, Option<String>),
    >(&format!(
        "SELECT id, `group`, `key`, value, type, flags, created_at FROM ({}) s",
        crate::settings_store::READ_ALL
    ))
    .fetch_all(pool)
    .await
    .map_err(super::dberr)?;
    Ok(rows
        .into_iter()
        .map(|r| Setting {
            id: r.0,
            group: r.1,
            key: r.2,
            // MEDIUMTEXT on MySQL, so read through `types::Text`.
            value: r.3.map(|v| v.0).unwrap_or_default(),
            value_type: r.4.unwrap_or_else(|| "string".into()),
            flags: r.5,
            created_at: r.6,
            updated_at: None,
        })
        .collect())
}

/// Write one setting, creating its row if it has none. Routed to the table
/// that owns the key (`crate::settings_store`).
pub async fn upsert(pool: &Db, key: &str, value: &str, typ: &str) -> Result<()> {
    let now = dates::now_db();
    let table = crate::settings_store::table_for(key);
    let exists: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {table} WHERE `key` = ?"))
        .bind(key)
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    if exists > 0 {
        sqlx::query(&format!("UPDATE {table} SET value = ?, type = ?, updated_at = ? WHERE `key` = ?"))
            .bind(value)
            .bind(typ)
            .bind(&now)
            .bind(key)
            .execute(pool)
            .await
            .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    } else {
        sqlx::query(&format!("INSERT INTO {table} (id, `group`, `key`, value, type, created_at, updated_at) VALUES (?, 'site', ?, ?, ?, ?, ?)"))
            .bind(&ids::new_id())
            .bind(key)
            .bind(value)
            .bind(typ)
            .bind(&now)
            .bind(&now)
            .execute(pool)
            .await
            .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    }
    Ok(())
}
