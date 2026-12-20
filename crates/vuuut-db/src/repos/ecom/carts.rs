//! Shipping rates and carts.

use super::*;

// ===========================================================================
// shipping
// ===========================================================================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ShippingRate {
    pub id: String,
    pub name: String,
    pub price_cents: i64,
    pub min_subtotal_cents: i64,
    pub max_subtotal_cents: i64,
    pub countries: String,
    pub position: i64,
}

impl ShippingRate {
    pub fn applies(&self, country: &str, subtotal: i64) -> bool {
        let list = rules::parse_countries(&self.countries);
        (list.is_empty() || country.is_empty() || list.iter().any(|c| c == country))
            && subtotal >= self.min_subtotal_cents
            && (self.max_subtotal_cents == 0 || subtotal <= self.max_subtotal_cents)
    }
}

pub async fn shipping_rates(pool: &Db) -> Vec<ShippingRate> {
    sqlx::query_as::<_, ShippingRate>("SELECT id, name, price_cents, min_subtotal_cents, max_subtotal_cents, countries, position FROM ecom_shipping_rates ORDER BY position, price_cents")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn save_shipping_rate(
    pool: &Db,
    id: Option<&str>,
    name: &str,
    price: i64,
    min: i64,
    max: i64,
    countries: &str,
) -> Result<String> {
    let now = dates::now_db();
    match id {
        Some(id) => {
            sqlx::query("UPDATE ecom_shipping_rates SET name = ?, price_cents = ?, min_subtotal_cents = ?, max_subtotal_cents = ?, countries = ?, updated_at = ? WHERE id = ?")
                .bind(name).bind(price).bind(min).bind(max).bind(countries).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.to_string())
        }
        None => {
            let id = ids::new_id();
            let pos: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM ecom_shipping_rates").fetch_one(pool).await.unwrap_or(0);
            sqlx::query("INSERT INTO ecom_shipping_rates (id, name, price_cents, min_subtotal_cents, max_subtotal_cents, countries, position, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(name).bind(price).bind(min).bind(max).bind(countries).bind(pos).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn delete_shipping_rate(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM ecom_shipping_rates WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ===========================================================================
// carts
// ===========================================================================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Cart {
    pub id: String,
    pub email: String,
    pub items: String,
    pub discount_code: String,
    pub order_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Cart {
    pub fn lines(&self) -> Vec<CartLine> {
        rules::read_cart(&self.items)
    }
}

pub async fn find_cart(pool: &Db, token: &str) -> Option<Cart> {
    if !rules::is_cart_token(token) {
        return None;
    }
    sqlx::query_as::<_, Cart>(
        "SELECT id, email, items, discount_code, order_id, created_at, updated_at FROM ecom_carts WHERE id = ?",
    )
    .bind(token)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .filter(|c| c.order_id.is_none())
}

pub async fn create_cart(pool: &Db) -> Result<String> {
    let token = new_token();
    let now = dates::now_db();
    sqlx::query("INSERT INTO ecom_carts (id, email, items, discount_code, order_id, created_at, updated_at) VALUES (?, '', '[]', '', NULL, ?, ?)")
        .bind(&token).bind(&now).bind(&now)
        .execute(pool).await.map_err(dberr)?;
    Ok(token)
}

pub async fn save_cart_lines(pool: &Db, token: &str, lines: &[CartLine]) -> Result<()> {
    let json = serde_json::to_string(lines).unwrap_or_else(|_| "[]".into());
    sqlx::query("UPDATE ecom_carts SET items = ?, updated_at = ? WHERE id = ? AND order_id IS NULL")
        .bind(json)
        .bind(dates::now_db())
        .bind(token)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn set_cart_discount(pool: &Db, token: &str, code: &str) -> Result<()> {
    sqlx::query("UPDATE ecom_carts SET discount_code = ?, updated_at = ? WHERE id = ? AND order_id IS NULL")
        .bind(code)
        .bind(dates::now_db())
        .bind(token)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn set_cart_email(pool: &Db, token: &str, email: &str) -> Result<()> {
    sqlx::query("UPDATE ecom_carts SET email = ?, updated_at = ? WHERE id = ? AND order_id IS NULL")
        .bind(email.to_lowercase())
        .bind(dates::now_db())
        .bind(token)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Checkouts that got as far as an email, then stopped, before `cutoff`.
pub async fn abandoned(pool: &Db, cutoff: &str, limit: i64) -> Vec<Cart> {
    sqlx::query_as::<_, Cart>(
        "SELECT id, email, items, discount_code, order_id, created_at, updated_at FROM ecom_carts WHERE email <> '' AND order_id IS NULL AND items <> '[]' \
         AND updated_at < ? ORDER BY updated_at DESC LIMIT ?",
    )
    .bind(cutoff)
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Forget carts nobody has touched since `before` (and that never became
/// an order — those are kept with the order).
pub async fn purge_carts(pool: &Db, before: &str) -> u64 {
    sqlx::query("DELETE FROM ecom_carts WHERE updated_at < ? AND order_id IS NULL")
        .bind(before)
        .execute(pool)
        .await
        .map(|r| r.rows_affected())
        .unwrap_or(0)
}

pub async fn delete_cart(pool: &Db, token: &str) -> Result<()> {
    sqlx::query("DELETE FROM ecom_carts WHERE id = ? AND order_id IS NULL")
        .bind(token)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}
