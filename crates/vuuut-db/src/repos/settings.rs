//! Settings repository rows (cache lives in settings_cache.rs).
use crate::Db;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, RwLock};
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

type Taken = HashMap<usize, (Arc<sqlx::any::AnyConnectOptions>, String)>;

/// Which addresses at the top of each site are taken, by database: a theme's
/// `{{#get}}` has the database and not the site's settings cache. The options
/// are kept, so that no other database is ever at the same place in memory.
static TAKEN: LazyLock<RwLock<Taken>> = LazyLock::new(Default::default);

/// Remember it for [`values`]. See [`vuuut_core::top_pages`].
pub fn note_taken_addresses(pool: &Db, taken: &str) {
    let options = pool.connect_options();
    let at = Arc::as_ptr(&options) as usize;
    TAKEN.write().unwrap_or_else(|e| e.into_inner()).insert(at, (options, taken.into()));
}

/// Every setting by its key, as the apps' `Settings::read` wants them.
pub async fn values(pool: &Db) -> Result<HashMap<String, String>> {
    let mut out: HashMap<String, String> = all(pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let at = Arc::as_ptr(&pool.connect_options()) as usize;
    if let Some((_, taken)) = TAKEN.read().unwrap_or_else(|e| e.into_inner()).get(&at) {
        out.insert(vuuut_core::top_pages::TAKEN.into(), taken.clone());
    }
    Ok(out)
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
            .bind(ids::new_id())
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
