//! Store product links and settlement records for hosted payment providers.
use super::{dberr, ecom::Order};
use crate::Db;
use vuuut_core::{dates, ids, Result};

#[derive(Clone, Default, sqlx::FromRow)]
pub struct ProductMapping {
    pub polar_product: String,
    pub gumroad_product: String,
}

pub async fn digital_products(db: &Db) -> Result<Vec<(String, String)>> {
    sqlx::query_as("SELECT id, title FROM ecom_products WHERE requires_shipping = 0 ORDER BY title, id")
        .fetch_all(db)
        .await
        .map_err(dberr)
}

pub async fn mapping(db: &Db, product: &str) -> Result<ProductMapping> {
    sqlx::query_as("SELECT polar_product, gumroad_product FROM ecom_products WHERE id = ?")
        .bind(product)
        .fetch_optional(db)
        .await
        .map(|row| row.unwrap_or_default())
        .map_err(dberr)
}

/// How many products carry a Polar and a Gumroad product ID, for the
/// Payments page status rows.
pub async fn linked_counts(db: &Db) -> Result<(i64, i64)> {
    sqlx::query_as(
        "SELECT CAST(COALESCE(SUM(CASE WHEN polar_product <> '' THEN 1 ELSE 0 END), 0) AS SIGNED), \
         CAST(COALESCE(SUM(CASE WHEN gumroad_product <> '' THEN 1 ELSE 0 END), 0) AS SIGNED) FROM ecom_products",
    )
    .fetch_one(db)
    .await
    .map_err(dberr)
}

pub async fn save_mapping(db: &Db, product: &str, mapping: &ProductMapping) -> Result<()> {
    sqlx::query("UPDATE ecom_products SET polar_product = ?, gumroad_product = ? WHERE id = ?")
        .bind(&mapping.polar_product)
        .bind(&mapping.gumroad_product)
        .bind(product)
        .execute(db)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

#[derive(sqlx::FromRow)]
pub struct HostedPayment {
    pub provider: String,
    pub product_id: String,
    pub checkout_id: String,
    pub checkout_url: String,
}

pub async fn hosted(db: &Db, order_id: &str) -> Result<Option<HostedPayment>> {
    sqlx::query_as(
        "SELECT hosted_provider AS provider, hosted_product_id AS product_id, hosted_checkout_id AS checkout_id, \
         hosted_checkout_url AS checkout_url FROM ecom_orders WHERE id = ? AND hosted_provider IS NOT NULL",
    )
    .bind(order_id)
    .fetch_optional(db)
    .await
    .map_err(dberr)
}

/// Only the first stored checkout URL is shared with the customer.
pub async fn register_checkout(db: &Db, order_id: &str, checkout_id: &str, url: &str) -> Result<()> {
    sqlx::query("UPDATE ecom_orders SET hosted_checkout_id = ?, hosted_checkout_url = ? WHERE id = ? AND hosted_provider IS NOT NULL AND hosted_checkout_url = ''")
        .bind(checkout_id).bind(url).bind(order_id).execute(db).await.map_err(dberr)?;
    Ok(())
}

/// Claim a provider receipt and update the order together. The return value
/// identifies the delivery responsible for the receipt and notifications.
pub async fn settle(db: &Db, order: &Order, receipt: &str, message: &str) -> Result<bool> {
    let mut tx = db.begin().await.map_err(dberr)?;
    let claim = sqlx::query(
        "UPDATE ecom_orders SET hosted_receipt_id = ? WHERE id = ? AND hosted_provider = ? AND hosted_receipt_id IS NULL",
    )
    .bind(receipt).bind(&order.id).bind(&order.payment_method)
    .execute(&mut *tx).await.map_err(dberr)?;
    if claim.rows_affected() == 0 {
        tx.rollback().await.map_err(dberr)?;
        return Ok(false);
    }
    let now = dates::now_db();
    let paid = sqlx::query(
        "UPDATE ecom_orders SET financial_status = 'paid', paid_at = ?, payment_ref = ?, updated_at = ? \
         WHERE id = ? AND payment_method = ? AND financial_status = 'pending' AND cancelled_at IS NULL",
    )
    .bind(&now)
    .bind(receipt)
    .bind(&now)
    .bind(&order.id)
    .bind(&order.payment_method)
    .execute(&mut *tx)
    .await
    .map_err(dberr)?;
    if paid.rows_affected() == 0 {
        tx.rollback().await.map_err(dberr)?;
        return Ok(false);
    }
    sqlx::query("INSERT INTO ecom_order_events (id, order_id, kind, message, actor, created_at) VALUES (?, ?, 'paid', ?, '', ?)")
        .bind(ids::new_id()).bind(&order.id).bind(message).bind(&now).execute(&mut *tx).await.map_err(dberr)?;
    tx.commit().await.map_err(dberr)?;
    crate::content::touch();
    Ok(true)
}
