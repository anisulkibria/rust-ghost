//! Digital downloads: files, grants and the download log.

use super::*;

// ===========================================================================
// digital downloads
// ===========================================================================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct EcomFile {
    pub id: String,
    pub product_id: String,
    pub name: String,
    pub filename: String,
    pub stored_name: String,
    pub size_bytes: i64,
    pub content_type: String,
    pub position: i64,
    pub created_at: String,
}

pub(crate) const F_COLS: &str =
    "id, product_id, name, filename, stored_name, size_bytes, content_type, position, created_at";

pub async fn files(pool: &Db, product_id: &str) -> Vec<EcomFile> {
    sqlx::query_as::<_, EcomFile>(&format!(
        "SELECT {F_COLS} FROM ecom_files WHERE product_id = ? ORDER BY position, created_at"
    ))
    .bind(product_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Files of several products, grouped by product.
pub async fn files_for(pool: &Db, product_ids: &[String]) -> HashMap<String, Vec<EcomFile>> {
    let mut out: HashMap<String, Vec<EcomFile>> = HashMap::new();
    for chunk in product_ids.chunks(500) {
        let sql = format!(
            "SELECT {F_COLS} FROM ecom_files WHERE product_id IN ({}) ORDER BY position, created_at",
            marks(chunk.len())
        );
        let mut q = sqlx::query_as::<_, EcomFile>(&sql);
        for id in chunk {
            q = q.bind(id);
        }
        for f in q.fetch_all(pool).await.unwrap_or_default() {
            out.entry(f.product_id.clone()).or_default().push(f);
        }
    }
    out
}

pub async fn find_file(pool: &Db, id: &str) -> Option<EcomFile> {
    sqlx::query_as::<_, EcomFile>(&format!("SELECT {F_COLS} FROM ecom_files WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// Record a file already written to disk under `id` (its stored name).
pub async fn insert_file(
    pool: &Db,
    id: &str,
    product_id: &str,
    name: &str,
    filename: &str,
    size: i64,
    content_type: &str,
) -> Result<()> {
    let pos: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ecom_files WHERE product_id = ?")
        .bind(product_id)
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    sqlx::query(&format!("INSERT INTO ecom_files ({F_COLS}) VALUES (?,?,?,?,?,?,?,?,?)"))
        .bind(id)
        .bind(product_id)
        .bind(name)
        .bind(filename)
        .bind(id)
        .bind(size)
        .bind(content_type)
        .bind(pos)
        .bind(dates::now_db())
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn rename_file(pool: &Db, id: &str, name: &str) -> Result<()> {
    sqlx::query("UPDATE ecom_files SET name = ? WHERE id = ?")
        .bind(name)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Deletes the row; returns its stored name for the caller to remove.
pub async fn delete_file(pool: &Db, id: &str) -> Option<String> {
    let f = find_file(pool, id).await?;
    sqlx::query("DELETE FROM ecom_files WHERE id = ?").bind(id).execute(pool).await.ok()?;
    crate::content::touch();
    Some(f.stored_name)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Grant {
    pub id: String,
    pub order_id: String,
    pub order_item_id: String,
    pub product_id: String,
    pub title: String,
    pub email: String,
    pub member_id: Option<String>,
    pub download_count: i64,
    pub download_limit: i64,
    pub expires_at: Option<String>,
    pub revoked: i64,
    pub last_download_at: Option<String>,
    pub created_at: String,
}

pub(crate) const G_COLS: &str = "id, order_id, order_item_id, product_id, title, email, member_id, download_count, download_limit, expires_at, revoked, last_download_at, created_at";

/// Grant the order's digital lines, once each. Returns how many grants the
/// order has afterwards (new or old).
pub async fn grant_downloads(pool: &Db, order: &Order, member_id: Option<&str>) -> Result<usize> {
    let items = order_items(pool, &order.id).await;
    let pids: Vec<String> = items.iter().filter_map(|i| i.product_id.clone()).collect();
    let with_files = files_for(pool, &pids).await;
    let products = products_by_ids(pool, &pids).await;
    let now = dates::now_db();
    let mut n = 0;
    for i in &items {
        let Some(pid) = &i.product_id else { continue };
        if !with_files.contains_key(pid) {
            continue;
        }
        let p = products.iter().find(|p| &p.id == pid);
        let limit = p.map(|p| p.download_limit).unwrap_or(0).max(0) * i.quantity.max(1);
        let days = p.map(|p| p.download_days).unwrap_or(0);
        let expires = (days > 0).then(|| dates::to_db_string(&(chrono::Utc::now() + chrono::Duration::days(days))));
        let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ecom_downloads WHERE order_item_id = ?")
            .bind(&i.id)
            .fetch_one(pool)
            .await
            .unwrap_or(0);
        if exists == 0 {
            sqlx::query(&format!("INSERT INTO ecom_downloads ({G_COLS}) VALUES (?,?,?,?,?,?,?,0,?,?,0,NULL,?)"))
                .bind(ids::new_id())
                .bind(&order.id)
                .bind(&i.id)
                .bind(pid)
                .bind(&i.title)
                .bind(order.email.to_lowercase())
                .bind(member_id)
                .bind(limit)
                .bind(&expires)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(dberr)?;
        }
        n += 1;
    }
    if let Some(m) = member_id {
        sqlx::query("UPDATE ecom_downloads SET member_id = ? WHERE order_id = ? AND member_id IS NULL")
            .bind(m)
            .bind(&order.id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(n)
}

pub async fn grants_for_order(pool: &Db, order_id: &str) -> Vec<Grant> {
    sqlx::query_as::<_, Grant>(&format!(
        "SELECT {G_COLS} FROM ecom_downloads WHERE order_id = ? ORDER BY created_at, id"
    ))
    .bind(order_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Every grant for an email, newest first.
pub async fn grants_for_email(pool: &Db, email: &str) -> Vec<Grant> {
    sqlx::query_as::<_, Grant>(&format!(
        "SELECT {G_COLS} FROM ecom_downloads WHERE email = ? ORDER BY created_at DESC, id"
    ))
    .bind(email.to_lowercase())
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn find_grant(pool: &Db, id: &str) -> Option<Grant> {
    sqlx::query_as::<_, Grant>(&format!("SELECT {G_COLS} FROM ecom_downloads WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// Count one download, atomically against the limit. False when the limit
/// was reached between the check and now.
pub async fn record_download(pool: &Db, g: &Grant, file_id: &str, member_id: &str, ip: &str, user_agent: &str) -> bool {
    let now = dates::now_db();
    let done = sqlx::query("UPDATE ecom_downloads SET download_count = download_count + 1, last_download_at = ? WHERE id = ? AND revoked = 0 AND (download_limit = 0 OR download_count < download_limit)")
        .bind(&now)
        .bind(&g.id)
        .execute(pool)
        .await
        .map(|r| r.rows_affected() == 1)
        .unwrap_or(false);
    if done {
        let _ = sqlx::query("INSERT INTO ecom_download_log (id, grant_id, file_id, member_id, ip, user_agent, created_at) VALUES (?,?,?,?,?,?,?)")
            .bind(ids::new_id()).bind(&g.id).bind(file_id).bind(member_id).bind(ip.chars().take(64).collect::<String>())
            .bind(user_agent.chars().take(300).collect::<String>()).bind(&now)
            .execute(pool).await;
    }
    done
}

pub async fn set_order_downloads_revoked(pool: &Db, order_id: &str, revoked: bool) -> Result<()> {
    sqlx::query("UPDATE ecom_downloads SET revoked = ? WHERE order_id = ?")
        .bind(flag(revoked))
        .bind(order_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Reset a grant's count (staff giving a buyer more downloads).
pub async fn reset_download_count(pool: &Db, grant_id: &str) -> Result<()> {
    sqlx::query("UPDATE ecom_downloads SET download_count = 0 WHERE id = ?")
        .bind(grant_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// `(when, file name, ip)` of the latest downloads of an order.
pub async fn download_log_for_order(pool: &Db, order_id: &str, limit: i64) -> Vec<(String, String, String)> {
    sqlx::query_as::<_, (String, String, String)>(
        "SELECT l.created_at, COALESCE(f.name, '(deleted file)'), l.ip FROM ecom_download_log l JOIN ecom_downloads g ON g.id = l.grant_id \
         LEFT JOIN ecom_files f ON f.id = l.file_id WHERE g.order_id = ? ORDER BY l.created_at DESC LIMIT ?",
    )
    .bind(order_id)
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Which of these products carry files.
pub async fn digital_ids(pool: &Db, product_ids: &[String]) -> std::collections::HashSet<String> {
    files_for(pool, product_ids).await.into_keys().collect()
}
