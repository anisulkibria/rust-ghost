//! Customers, orders, discounts and invoices.

use super::*;

// ===========================================================================
// customers
// ===========================================================================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Customer {
    pub id: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub accepts_marketing: i64,
    #[sqlx(try_from = "Text")]
    pub note: String,
    pub tags: String,
    pub address: String,
    pub member_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Customer {
    pub fn name(&self) -> String {
        let n = format!("{} {}", self.first_name, self.last_name).trim().to_string();
        if n.is_empty() {
            self.email.clone()
        } else {
            n
        }
    }
    pub fn address(&self) -> Address {
        Address::read(&self.address)
    }
}

pub(crate) const CU_COLS: &str = "id, email, first_name, last_name, phone, accepts_marketing, note, tags, address, member_id, created_at, updated_at";

#[derive(Debug, Clone, Default)]
pub struct CustomerInput {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub accepts_marketing: bool,
    pub note: String,
    pub tags: Vec<String>,
    pub address: Address,
}

pub async fn find_customer(pool: &Db, id: &str) -> Option<Customer> {
    sqlx::query_as::<_, Customer>(&format!("SELECT {CU_COLS} FROM ecom_customers WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn customer_by_email(pool: &Db, email: &str) -> Option<Customer> {
    sqlx::query_as::<_, Customer>(&format!("SELECT {CU_COLS} FROM ecom_customers WHERE email = ?"))
        .bind(email.to_lowercase())
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_customer(pool: &Db, id: Option<&str>, c: &CustomerInput) -> Result<String> {
    let now = dates::now_db();
    let email = c.email.to_lowercase();
    let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ecom_customers WHERE email = ? AND id <> ?")
        .bind(&email)
        .bind(id.unwrap_or(""))
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    if taken > 0 {
        return Err(VuuutError::BadRequest("Another customer already has that email.".into()));
    }
    let member: Option<String> = sqlx::query_scalar("SELECT id FROM members WHERE email = ?")
        .bind(&email)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    match id {
        Some(id) => {
            sqlx::query("UPDATE ecom_customers SET email = ?, first_name = ?, last_name = ?, phone = ?, accepts_marketing = ?, note = ?, tags = ?, address = ?, member_id = ?, updated_at = ? WHERE id = ?")
                .bind(&email).bind(&c.first_name).bind(&c.last_name).bind(&c.phone).bind(flag(c.accepts_marketing)).bind(&c.note).bind(c.tags.join(", "))
                .bind(c.address.to_json()).bind(&member).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.to_string())
        }
        None => {
            let id = ids::new_id();
            sqlx::query(&format!("INSERT INTO ecom_customers ({CU_COLS}) VALUES (?,?,?,?,?,?,?,?,?,?,?,?)"))
                .bind(&id)
                .bind(&email)
                .bind(&c.first_name)
                .bind(&c.last_name)
                .bind(&c.phone)
                .bind(flag(c.accepts_marketing))
                .bind(&c.note)
                .bind(c.tags.join(", "))
                .bind(c.address.to_json())
                .bind(&member)
                .bind(&now)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(dberr)?;
            Ok(id)
        }
    }
}

/// Deletes the customer record; their orders stay, unlinked.
pub async fn delete_customer(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("UPDATE ecom_orders SET customer_id = NULL WHERE customer_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM ecom_customers WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn browse_customers(
    pool: &Db,
    terms: &[String],
    marketing: bool,
    limit: i64,
    offset: i64,
) -> (Vec<Customer>, i64) {
    let mut wh = vec!["1 = 1".to_string()];
    let mut binds: Vec<String> = Vec::new();
    for t in terms {
        wh.push("(LOWER(email) LIKE ? OR LOWER(first_name) LIKE ? OR LOWER(last_name) LIKE ? OR LOWER(tags) LIKE ? OR phone LIKE ?)".into());
        let like = format!("%{}%", t.to_lowercase());
        for _ in 0..5 {
            binds.push(like.clone());
        }
    }
    if marketing {
        wh.push("accepts_marketing = 1".into());
    }
    let wh = wh.join(" AND ");
    let csql = format!("SELECT COUNT(*) FROM ecom_customers WHERE {wh}");
    let mut cq = sqlx::query_scalar::<_, i64>(&csql);
    for b in &binds {
        cq = cq.bind(b.clone());
    }
    let total = cq.fetch_one(pool).await.unwrap_or(0);
    let sql = format!("SELECT {CU_COLS} FROM ecom_customers WHERE {wh} ORDER BY created_at DESC LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, Customer>(&sql);
    for b in &binds {
        q = q.bind(b.clone());
    }
    (q.bind(limit).bind(offset).fetch_all(pool).await.unwrap_or_default(), total)
}

#[derive(Debug, Clone, Default)]
pub struct CustomerStats {
    pub orders: i64,
    pub last: String,
    pub spending: std::collections::BTreeMap<String, (i64, i64)>,
}

/// Totals net of refunds, grouped by the currency of the original order.
pub async fn customer_stats(pool: &Db, ids_in: &[String]) -> HashMap<String, CustomerStats> {
    let mut out: HashMap<String, CustomerStats> = HashMap::new();
    for chunk in ids_in.chunks(500) {
        let sql = format!(
            "SELECT customer_id, total_cents, refunded_cents, financial_status, created_at, currency FROM ecom_orders WHERE status <> 'cancelled' AND customer_id IN ({})",
            marks(chunk.len())
        );
        let mut q = sqlx::query_as::<_, (String, i64, i64, String, String, String)>(&sql);
        for id in chunk {
            q = q.bind(id);
        }
        for (cid, total, refunded, fin, created, currency) in q.fetch_all(pool).await.unwrap_or_default() {
            let e = out.entry(cid).or_default();
            e.orders += 1;
            if matches!(fin.as_str(), "paid" | "partially_refunded" | "refunded") {
                let (orders, spent) = e.spending.entry(currency).or_default();
                *orders += 1;
                *spent += total - refunded;
            }
            if created > e.last {
                e.last = created;
            }
        }
    }
    out
}

// ===========================================================================
// orders
// ===========================================================================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Order {
    pub id: String,
    pub number: i64,
    pub token: String,
    pub customer_id: Option<String>,
    pub email: String,
    pub phone: String,
    pub status: String,
    pub financial_status: String,
    pub fulfillment_status: String,
    pub currency: String,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub shipping_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
    pub refunded_cents: i64,
    pub tax_included: i64,
    pub discount_code: String,
    pub shipping_method: String,
    pub shipping_address: String,
    pub payment_method: String,
    pub payment_ref: String,
    #[sqlx(try_from = "Text")]
    pub note: String,
    pub staff_note: String,
    pub tracking_company: String,
    pub tracking_number: String,
    pub tracking_url: String,
    #[sqlx(try_from = "Text")]
    pub source: String,
    pub restocked: i64,
    pub paid_at: Option<String>,
    pub fulfilled_at: Option<String>,
    pub cancelled_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Order {
    pub fn address(&self) -> Address {
        Address::read(&self.shipping_address)
    }
    pub fn is_paid(&self) -> bool {
        matches!(self.financial_status.as_str(), "paid" | "partially_refunded" | "refunded")
    }
    pub fn is_cancelled(&self) -> bool {
        self.status == "cancelled"
    }
    pub fn net(&self) -> i64 {
        self.total_cents - self.refunded_cents
    }
}

pub(crate) const O_COLS: &str = "id, number, token, customer_id, email, phone, status, financial_status, fulfillment_status, currency, subtotal_cents, \
discount_cents, shipping_cents, tax_cents, total_cents, refunded_cents, tax_included, discount_code, shipping_method, shipping_address, \
payment_method, payment_ref, note, staff_note, tracking_company, tracking_number, tracking_url, source, restocked, paid_at, fulfilled_at, \
cancelled_at, created_at, updated_at";

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OrderItem {
    pub id: String,
    pub order_id: String,
    pub product_id: Option<String>,
    pub variant_id: Option<String>,
    pub title: String,
    pub variant_title: String,
    pub sku: String,
    pub image: String,
    pub unit_cents: i64,
    pub quantity: i64,
    pub total_cents: i64,
    pub requires_shipping: i64,
    pub position: i64,
}

pub(crate) const I_COLS: &str = "id, order_id, product_id, variant_id, title, variant_title, sku, image, unit_cents, quantity, total_cents, requires_shipping, position";

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OrderEvent {
    pub id: String,
    pub order_id: String,
    pub kind: String,
    #[sqlx(try_from = "Text")]
    pub message: String,
    pub actor: String,
    pub created_at: String,
}

/// A line to put on a new order, priced by the caller.
#[derive(Debug, Clone)]
pub struct NewLine {
    pub product_id: String,
    pub variant_id: String,
    pub title: String,
    pub variant_title: String,
    pub sku: String,
    pub image: String,
    pub unit_cents: i64,
    pub quantity: i64,
    pub requires_shipping: bool,
    /// Take it out of stock (tracked and no backorder → must be available).
    pub track: bool,
    pub backorder: bool,
}

#[derive(Debug, Clone)]
pub struct NewOrder {
    pub email: String,
    pub phone: String,
    pub first_name: String,
    pub last_name: String,
    pub accepts_marketing: bool,
    pub currency: String,
    pub lines: Vec<NewLine>,
    pub totals: rules::Totals,
    pub tax_included: bool,
    pub discount_code: String,
    pub shipping_method: String,
    pub address: Address,
    pub payment_method: String,
    pub provider_product: Option<String>,
    pub financial_status: String,
    pub note: String,
    pub source: String,
    pub cart_id: Option<String>,
    pub actor: String,
}

pub async fn find_order(pool: &Db, id: &str) -> Option<Order> {
    sqlx::query_as::<_, Order>(&format!("SELECT {O_COLS} FROM ecom_orders WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn order_by_token(pool: &Db, token: &str) -> Option<Order> {
    sqlx::query_as::<_, Order>(&format!("SELECT {O_COLS} FROM ecom_orders WHERE token = ?"))
        .bind(token)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn order_items(pool: &Db, order_id: &str) -> Vec<OrderItem> {
    sqlx::query_as::<_, OrderItem>(&format!(
        "SELECT {I_COLS} FROM ecom_order_items WHERE order_id = ? ORDER BY position"
    ))
    .bind(order_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn order_events(pool: &Db, order_id: &str) -> Vec<OrderEvent> {
    sqlx::query_as::<_, OrderEvent>("SELECT id, order_id, kind, message, actor, created_at FROM ecom_order_events WHERE order_id = ? ORDER BY created_at DESC, id DESC")
        .bind(order_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn add_event(pool: &Db, order_id: &str, kind: &str, message: &str, actor: &str) {
    let _ = sqlx::query(
        "INSERT INTO ecom_order_events (id, order_id, kind, message, actor, created_at) VALUES (?,?,?,?,?,?)",
    )
    .bind(ids::new_id())
    .bind(order_id)
    .bind(kind)
    .bind(message.chars().take(1000).collect::<String>())
    .bind(actor)
    .bind(dates::now_db())
    .execute(pool)
    .await;
}

/// Place an order: number it, copy its lines, take stock, count the
/// discount, link or create the customer, close the cart — all or nothing.
/// A tracked line without enough stock fails the whole order with a
/// message naming it.
/// An order placed without an email — a "Buy now" that went straight to a
/// hosted checkout which collects the email itself — takes the buyer the
/// provider reports. Orders that already have an email keep it.
pub async fn fill_buyer(pool: &Db, order_id: &str, email: &str) -> Result<()> {
    let email = email.trim().to_lowercase();
    if email.is_empty() {
        return Ok(());
    }
    let customer = match customer_by_email(pool, &email).await {
        Some(c) => c.id,
        None => save_customer(pool, None, &CustomerInput { email: email.clone(), ..Default::default() }).await?,
    };
    sqlx::query("UPDATE ecom_orders SET email = ?, customer_id = ?, updated_at = ? WHERE id = ? AND email = ''")
        .bind(&email)
        .bind(&customer)
        .bind(dates::now_db())
        .bind(order_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn place_order(pool: &Db, o: &NewOrder) -> Result<Order> {
    let now = dates::now_db();
    let email = o.email.to_lowercase();
    // Customer: found or created before the transaction (both are reads or
    // independent writes; a retry of the order does not duplicate it).
    let customer_id = match customer_by_email(pool, &email).await {
        Some(c) => {
            let addr = if o.address.is_empty() { c.address() } else { o.address.clone() };
            let _ = sqlx::query("UPDATE ecom_customers SET first_name = CASE WHEN first_name = '' THEN ? ELSE first_name END, last_name = CASE WHEN last_name = '' THEN ? ELSE last_name END, \
                 phone = CASE WHEN ? <> '' THEN ? ELSE phone END, accepts_marketing = CASE WHEN ? = 1 THEN 1 ELSE accepts_marketing END, address = ?, updated_at = ? WHERE id = ?")
                .bind(&o.first_name).bind(&o.last_name).bind(&o.phone).bind(&o.phone).bind(flag(o.accepts_marketing)).bind(addr.to_json()).bind(&now).bind(&c.id)
                .execute(pool).await;
            c.id
        }
        None if !email.is_empty() => {
            save_customer(
                pool,
                None,
                &CustomerInput {
                    email: email.clone(),
                    first_name: o.first_name.clone(),
                    last_name: o.last_name.clone(),
                    phone: o.phone.clone(),
                    accepts_marketing: o.accepts_marketing,
                    address: o.address.clone(),
                    ..Default::default()
                },
            )
            .await?
        }
        None => String::new(),
    };
    let customer = (!customer_id.is_empty()).then_some(customer_id);

    for attempt in 0..5 {
        let mut tx = pool.begin().await.map_err(dberr)?;
        let max: Option<i64> =
            sqlx::query_scalar("SELECT MAX(number) FROM ecom_orders").fetch_one(&mut *tx).await.map_err(dberr)?;
        let number = max.unwrap_or(1000).max(1000) + 1 + attempt;
        let id = ids::new_id();
        let token = new_token();
        let paid_at = (o.financial_status == "paid").then(|| now.clone());
        let inserted = sqlx::query(&format!("INSERT INTO ecom_orders ({O_COLS}) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)"))
            .bind(&id).bind(number).bind(&token).bind(&customer).bind(&email).bind(&o.phone).bind("open").bind(&o.financial_status).bind("unfulfilled")
            .bind(&o.currency).bind(o.totals.subtotal).bind(o.totals.discount).bind(o.totals.shipping).bind(o.totals.tax).bind(o.totals.total).bind(0_i64)
            .bind(flag(o.tax_included)).bind(&o.discount_code).bind(&o.shipping_method).bind(o.address.to_json()).bind(&o.payment_method).bind("")
            .bind(&o.note).bind("").bind("").bind("").bind("").bind(&o.source).bind(0_i64).bind(&paid_at).bind(None::<String>).bind(None::<String>)
            .bind(&now).bind(&now)
            .execute(&mut *tx)
            .await;
        if inserted.is_err() {
            // Two checkouts took the same number; try the next one.
            let _ = tx.rollback().await;
            continue;
        }
        if let Some(product) = &o.provider_product {
            sqlx::query("UPDATE ecom_orders SET hosted_provider = ?, hosted_product_id = ? WHERE id = ?")
                .bind(&o.payment_method)
                .bind(product)
                .bind(&id)
                .execute(&mut *tx)
                .await
                .map_err(dberr)?;
        }
        for (pos, l) in o.lines.iter().enumerate() {
            if l.track {
                let res = if l.backorder {
                    sqlx::query("UPDATE ecom_variants SET inventory = inventory - ? WHERE id = ?")
                        .bind(l.quantity)
                        .bind(&l.variant_id)
                        .execute(&mut *tx)
                        .await
                        .map_err(dberr)?
                } else {
                    sqlx::query("UPDATE ecom_variants SET inventory = inventory - ? WHERE id = ? AND inventory >= ?")
                        .bind(l.quantity)
                        .bind(&l.variant_id)
                        .bind(l.quantity)
                        .execute(&mut *tx)
                        .await
                        .map_err(dberr)?
                };
                if res.rows_affected() == 0 {
                    let _ = tx.rollback().await;
                    let name = if l.variant_title == rules::DEFAULT_VARIANT {
                        l.title.clone()
                    } else {
                        format!("{} ({})", l.title, l.variant_title)
                    };
                    return Err(VuuutError::BadRequest(format!(
                        "Sorry — there is not enough of “{name}” left in stock."
                    )));
                }
            }
            sqlx::query(&format!("INSERT INTO ecom_order_items ({I_COLS}) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)"))
                .bind(ids::new_id())
                .bind(&id)
                .bind(&l.product_id)
                .bind(&l.variant_id)
                .bind(&l.title)
                .bind(&l.variant_title)
                .bind(&l.sku)
                .bind(&l.image)
                .bind(l.unit_cents)
                .bind(l.quantity)
                .bind(l.unit_cents * l.quantity)
                .bind(flag(l.requires_shipping))
                .bind(pos as i64)
                .execute(&mut *tx)
                .await
                .map_err(dberr)?;
        }
        if !o.discount_code.is_empty() {
            sqlx::query("UPDATE ecom_discounts SET used_count = used_count + 1 WHERE code = ?")
                .bind(&o.discount_code)
                .execute(&mut *tx)
                .await
                .map_err(dberr)?;
        }
        if let Some(cart) = &o.cart_id {
            let claimed =
                sqlx::query("UPDATE ecom_carts SET order_id = ?, updated_at = ? WHERE id = ? AND order_id IS NULL")
                    .bind(&id)
                    .bind(&now)
                    .bind(cart)
                    .execute(&mut *tx)
                    .await
                    .map_err(dberr)?;
            if claimed.rows_affected() == 0 {
                tx.rollback().await.map_err(dberr)?;
                return Err(VuuutError::BadRequest("This cart has already been checked out.".into()));
            }
        }
        sqlx::query(
            "INSERT INTO ecom_order_events (id, order_id, kind, message, actor, created_at) VALUES (?,?,?,?,?,?)",
        )
        .bind(ids::new_id())
        .bind(&id)
        .bind("placed")
        .bind(if o.source == "admin" { "Order created by staff." } else { "Order placed on the online store." })
        .bind(&o.actor)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;
        tx.commit().await.map_err(dberr)?;
        crate::content::touch();
        return find_order(pool, &id).await.ok_or_else(|| VuuutError::BadRequest("The order vanished".into()));
    }
    Err(VuuutError::BadRequest("Could not number the order; please try again.".into()))
}

#[derive(Debug, Clone, Default)]
pub struct OrderBrowse<'a> {
    pub terms: &'a [String],
    /// `open | unfulfilled | unpaid | archived | cancelled | all`
    pub view: &'a str,
    pub customer_id: Option<&'a str>,
    pub email: Option<&'a str>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn browse_orders(pool: &Db, b: &OrderBrowse<'_>) -> (Vec<Order>, i64) {
    let mut wh = vec!["1 = 1".to_string()];
    let mut binds: Vec<String> = Vec::new();
    match b.view {
        "open" => wh.push("status = 'open'".into()),
        "unfulfilled" => wh.push("status = 'open' AND fulfillment_status = 'unfulfilled'".into()),
        "unpaid" => wh.push("status = 'open' AND financial_status = 'pending'".into()),
        "archived" => wh.push("status = 'archived'".into()),
        "cancelled" => wh.push("status = 'cancelled'".into()),
        _ => {}
    }
    if let Some(c) = b.customer_id {
        wh.push("customer_id = ?".into());
        binds.push(c.into());
    }
    if let Some(e) = b.email {
        wh.push("email = ?".into());
        binds.push(e.to_lowercase());
    }
    for t in b.terms {
        let digits = t.trim_start_matches('#');
        wh.push("(LOWER(email) LIKE ? OR LOWER(shipping_address) LIKE ? OR CAST(number AS CHAR) = ? OR id IN (SELECT order_id FROM ecom_order_items WHERE LOWER(title) LIKE ? OR LOWER(sku) LIKE ?))".into());
        let like = format!("%{}%", t.to_lowercase());
        binds.extend([like.clone(), like.clone(), digits.to_string(), like.clone(), like]);
    }
    let wh = wh.join(" AND ");
    let csql = format!("SELECT COUNT(*) FROM ecom_orders WHERE {wh}");
    let mut cq = sqlx::query_scalar::<_, i64>(&csql);
    for v in &binds {
        cq = cq.bind(v.clone());
    }
    let total = cq.fetch_one(pool).await.unwrap_or(0);
    let sql = format!("SELECT {O_COLS} FROM ecom_orders WHERE {wh} ORDER BY number DESC LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, Order>(&sql);
    for v in &binds {
        q = q.bind(v.clone());
    }
    (q.bind(b.limit).bind(b.offset).fetch_all(pool).await.unwrap_or_default(), total)
}

/// How many orders sit in each tab.
pub async fn order_counts(pool: &Db) -> HashMap<&'static str, i64> {
    let one = |sql: &'static str| async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(pool).await.unwrap_or(0) };
    let mut m = HashMap::new();
    m.insert("all", one("SELECT COUNT(*) FROM ecom_orders").await);
    m.insert("open", one("SELECT COUNT(*) FROM ecom_orders WHERE status = 'open'").await);
    m.insert(
        "unfulfilled",
        one("SELECT COUNT(*) FROM ecom_orders WHERE status = 'open' AND fulfillment_status = 'unfulfilled'").await,
    );
    m.insert(
        "unpaid",
        one("SELECT COUNT(*) FROM ecom_orders WHERE status = 'open' AND financial_status = 'pending'").await,
    );
    m.insert("archived", one("SELECT COUNT(*) FROM ecom_orders WHERE status = 'archived'").await);
    m.insert("cancelled", one("SELECT COUNT(*) FROM ecom_orders WHERE status = 'cancelled'").await);
    m
}

pub(crate) async fn touch_order(pool: &Db, id: &str, sql: &str, binds: &[String]) -> Result<()> {
    let mut q = sqlx::query(sql);
    for b in binds {
        q = q.bind(b.clone());
    }
    q.bind(dates::now_db()).bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn mark_paid(pool: &Db, id: &str, reference: &str) -> Result<()> {
    let now = dates::now_db();
    touch_order(pool, id, "UPDATE ecom_orders SET financial_status = 'paid', paid_at = ?, payment_ref = CASE WHEN ? <> '' THEN ? ELSE payment_ref END, updated_at = ? WHERE id = ?", &[now, reference.into(), reference.into()]).await
}

pub async fn fulfil(pool: &Db, id: &str, company: &str, number: &str, url: &str) -> Result<()> {
    let now = dates::now_db();
    touch_order(
        pool,
        id,
        "UPDATE ecom_orders SET fulfillment_status = 'fulfilled', fulfilled_at = ?, tracking_company = ?, tracking_number = ?, tracking_url = ?, updated_at = ? WHERE id = ?",
        &[now, company.into(), number.into(), url.into()],
    )
    .await
}

pub async fn unfulfil(pool: &Db, id: &str) -> Result<()> {
    touch_order(
        pool,
        id,
        "UPDATE ecom_orders SET fulfillment_status = 'unfulfilled', fulfilled_at = NULL, updated_at = ? WHERE id = ?",
        &[],
    )
    .await
}

/// Put an order's tracked lines back in stock, once.
pub async fn restock(pool: &Db, o: &Order) -> Result<()> {
    if o.restocked != 0 {
        return Ok(());
    }
    let items = order_items(pool, &o.id).await;
    let mut tx = pool.begin().await.map_err(dberr)?;
    for i in items {
        if let Some(v) = &i.variant_id {
            sqlx::query("UPDATE ecom_variants SET inventory = inventory + ? WHERE id = ? AND track_inventory = 1")
                .bind(i.quantity)
                .bind(v)
                .execute(&mut *tx)
                .await
                .map_err(dberr)?;
        }
    }
    sqlx::query("UPDATE ecom_orders SET restocked = 1 WHERE id = ?")
        .bind(&o.id)
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;
    tx.commit().await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn refund(pool: &Db, o: &Order, amount: i64) -> Result<()> {
    let refunded = (o.refunded_cents + amount).min(o.total_cents);
    let status = rules::refund_status(o.total_cents, refunded);
    touch_order(
        pool,
        &o.id,
        "UPDATE ecom_orders SET refunded_cents = ?, financial_status = ?, updated_at = ? WHERE id = ?",
        &[refunded.to_string(), status.into()],
    )
    .await
}

pub async fn cancel(pool: &Db, o: &Order) -> Result<()> {
    let fin = if o.financial_status == "pending" { "voided".to_string() } else { o.financial_status.clone() };
    touch_order(pool, &o.id, "UPDATE ecom_orders SET status = 'cancelled', financial_status = ?, cancelled_at = ?, updated_at = ? WHERE id = ?", &[fin, dates::now_db()]).await
}

pub async fn set_order_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    touch_order(pool, id, "UPDATE ecom_orders SET status = ?, updated_at = ? WHERE id = ?", &[status.into()]).await
}

pub async fn set_staff_note(pool: &Db, id: &str, note: &str) -> Result<()> {
    touch_order(pool, id, "UPDATE ecom_orders SET staff_note = ?, updated_at = ? WHERE id = ?", &[note.into()]).await
}

pub async fn set_order_contact(pool: &Db, id: &str, email: &str, phone: &str, address: &Address) -> Result<()> {
    touch_order(
        pool,
        id,
        "UPDATE ecom_orders SET email = ?, phone = ?, shipping_address = ?, updated_at = ? WHERE id = ?",
        &[email.to_lowercase(), phone.into(), address.to_json()],
    )
    .await
}

pub async fn set_payment_ref(pool: &Db, id: &str, reference: &str) -> Result<()> {
    touch_order(pool, id, "UPDATE ecom_orders SET payment_ref = ?, updated_at = ? WHERE id = ?", &[reference.into()])
        .await
}

pub async fn delete_order(pool: &Db, id: &str) -> Result<()> {
    let mut tx = pool.begin().await.map_err(dberr)?;
    for sql in [
        "DELETE FROM ecom_order_items WHERE order_id = ?",
        "DELETE FROM ecom_order_events WHERE order_id = ?",
        "DELETE FROM ecom_orders WHERE id = ?",
    ] {
        sqlx::query(sql).bind(id).execute(&mut *tx).await.map_err(dberr)?;
    }
    tx.commit().await.map_err(dberr)?;
    Ok(())
}

/// Orders since `from` (a DB date string), lightly: for reports.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SaleRow {
    pub id: String,
    pub created_at: String,
    pub total_cents: i64,
    pub refunded_cents: i64,
    pub discount_cents: i64,
    pub tax_cents: i64,
    pub shipping_cents: i64,
    pub financial_status: String,
    pub customer_id: Option<String>,
}

pub async fn sales_since(pool: &Db, from: &str, currency: &str) -> Vec<SaleRow> {
    sqlx::query_as::<_, SaleRow>(
        "SELECT id, created_at, total_cents, refunded_cents, discount_cents, tax_cents, shipping_cents, financial_status, customer_id FROM ecom_orders \
         WHERE created_at >= ? AND currency = ? AND status <> 'cancelled' ORDER BY created_at",
    )
    .bind(from)
    .bind(currency)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// `(product_id, title, units, revenue)` best first, since `from`.
pub async fn top_products(pool: &Db, from: &str, currency: &str, limit: usize) -> Vec<(String, String, i64, i64)> {
    let rows = sqlx::query_as::<_, (Option<String>, String, i64, i64)>(
        "SELECT i.product_id, i.title, i.quantity, i.total_cents FROM ecom_order_items i JOIN ecom_orders o ON o.id = i.order_id \
         WHERE o.created_at >= ? AND o.currency = ? AND o.status <> 'cancelled'",
    )
    .bind(from)
    .bind(currency)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut agg: HashMap<String, (String, i64, i64)> = HashMap::new();
    for (pid, title, q, t) in rows {
        let key = pid.unwrap_or_else(|| format!("deleted:{title}"));
        let e = agg.entry(key).or_insert((title, 0, 0));
        e.1 += q;
        e.2 += t;
    }
    let mut v: Vec<(String, String, i64, i64)> = agg.into_iter().map(|(k, (t, q, r))| (k, t, q, r)).collect();
    v.sort_by(|a, b| b.3.cmp(&a.3).then(b.2.cmp(&a.2)));
    v.truncate(limit);
    v
}

/// `(units sold, revenue)` for one product, all time.
pub async fn product_sales(pool: &Db, product_id: &str) -> (i64, i64) {
    let rows = sqlx::query_as::<_, (i64, i64)>("SELECT i.quantity, i.total_cents FROM ecom_order_items i JOIN ecom_orders o ON o.id = i.order_id WHERE i.product_id = ? AND o.status <> 'cancelled'")
        .bind(product_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    rows.iter().fold((0, 0), |a, r| (a.0 + r.0, a.1 + r.1))
}

// ===========================================================================
// discounts
// ===========================================================================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Discount {
    pub id: String,
    pub code: String,
    pub kind: String,
    pub value: i64,
    pub min_subtotal_cents: i64,
    pub usage_limit: i64,
    pub once_per_customer: i64,
    pub used_count: i64,
    pub active: i64,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub created_at: String,
}

pub(crate) const D_COLS: &str = "id, code, kind, value, min_subtotal_cents, usage_limit, once_per_customer, used_count, active, starts_at, ends_at, created_at";

#[derive(Debug, Clone, Default)]
pub struct DiscountInput {
    pub code: String,
    pub kind: String,
    pub value: i64,
    pub min_subtotal_cents: i64,
    pub usage_limit: i64,
    pub once_per_customer: bool,
    pub active: bool,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
}

pub async fn discounts(pool: &Db) -> Vec<Discount> {
    sqlx::query_as::<_, Discount>(&format!("SELECT {D_COLS} FROM ecom_discounts ORDER BY created_at DESC"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_discount(pool: &Db, id: &str) -> Option<Discount> {
    sqlx::query_as::<_, Discount>(&format!("SELECT {D_COLS} FROM ecom_discounts WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn discount_by_code(pool: &Db, code: &str) -> Option<Discount> {
    sqlx::query_as::<_, Discount>(&format!("SELECT {D_COLS} FROM ecom_discounts WHERE code = ?"))
        .bind(code)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_discount(pool: &Db, id: Option<&str>, d: &DiscountInput) -> Result<String> {
    let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ecom_discounts WHERE code = ? AND id <> ?")
        .bind(&d.code)
        .bind(id.unwrap_or(""))
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    if taken > 0 {
        return Err(VuuutError::BadRequest("Another discount already uses that code.".into()));
    }
    let now = dates::now_db();
    match id {
        Some(id) => {
            sqlx::query("UPDATE ecom_discounts SET code = ?, kind = ?, value = ?, min_subtotal_cents = ?, usage_limit = ?, once_per_customer = ?, active = ?, starts_at = ?, ends_at = ?, updated_at = ? WHERE id = ?")
                .bind(&d.code).bind(&d.kind).bind(d.value).bind(d.min_subtotal_cents).bind(d.usage_limit).bind(flag(d.once_per_customer)).bind(flag(d.active))
                .bind(&d.starts_at).bind(&d.ends_at).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.to_string())
        }
        None => {
            let id = ids::new_id();
            sqlx::query(&format!(
                "INSERT INTO ecom_discounts ({D_COLS}, updated_at) VALUES (?,?,?,?,?,?,?,0,?,?,?,?,?)"
            ))
            .bind(&id)
            .bind(&d.code)
            .bind(&d.kind)
            .bind(d.value)
            .bind(d.min_subtotal_cents)
            .bind(d.usage_limit)
            .bind(flag(d.once_per_customer))
            .bind(flag(d.active))
            .bind(&d.starts_at)
            .bind(&d.ends_at)
            .bind(&now)
            .bind(&now)
            .execute(pool)
            .await
            .map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn delete_discount(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM ecom_discounts WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn code_used_by(pool: &Db, code: &str, email: &str) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM ecom_orders WHERE discount_code = ? AND email = ? AND status <> 'cancelled'",
    )
    .bind(code)
    .bind(email.to_lowercase())
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0
}

// ---------------------------------------------------------------------------
// invoices (migration 0063)
// ---------------------------------------------------------------------------

/// An order's invoice: its number, given once and kept.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct Invoice {
    pub order_id: String,
    pub seq: i64,
    pub number: String,
    pub issued_at: String,
}

pub async fn invoice_for(pool: &Db, order_id: &str) -> Option<Invoice> {
    sqlx::query_as::<_, Invoice>("SELECT order_id, seq, number, issued_at FROM ecom_invoices WHERE order_id = ?")
        .bind(order_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// The order's invoice, issuing the next number if it has none.
///
/// The next number is one past the highest ever given — deleted orders keep
/// theirs, so a number is never handed out twice — and never below `start`.
/// `seq` is unique, so two invoices issued at the same instant cannot share
/// a number: the loser of the race tries the next one, as order numbers do.
/// `spell` turns the sequence and the issue date into the printed number.
/// Returns the invoice and whether it was issued by this call.
pub async fn issue_invoice(
    pool: &Db,
    order_id: &str,
    start: i64,
    spell: impl Fn(i64, &str) -> String,
) -> Result<(Invoice, bool)> {
    if let Some(existing) = invoice_for(pool, order_id).await {
        return Ok((existing, false));
    }
    // The highest number is read again on every try, so losing a race moves
    // on to the number after the winner's: no gaps.
    for _ in 0..8 {
        let max: Option<i64> =
            sqlx::query_scalar("SELECT MAX(seq) FROM ecom_invoices").fetch_one(pool).await.map_err(dberr)?;
        let seq = max.map(|m| m + 1).unwrap_or(start).max(start);
        let now = dates::now_db();
        let number = spell(seq, &now);
        let inserted = sqlx::query("INSERT INTO ecom_invoices (order_id, seq, number, issued_at) VALUES (?, ?, ?, ?)")
            .bind(order_id)
            .bind(seq)
            .bind(&number)
            .bind(&now)
            .execute(pool)
            .await;
        match inserted {
            Ok(_) => return Ok((Invoice { order_id: order_id.to_string(), seq, number, issued_at: now }, true)),
            Err(_) => {
                // Either another request issued this order's invoice first —
                // then that one is the invoice — or took this number.
                if let Some(existing) = invoice_for(pool, order_id).await {
                    return Ok((existing, false));
                }
            }
        }
    }
    Err(VuuutError::Internal("could not issue an invoice number".into()))
}

/// How many invoices have been issued, and the highest number: for the
/// settings screen ("the next invoice will be…").
pub async fn invoice_counter(pool: &Db) -> (i64, Option<i64>) {
    let row: Option<(i64, Option<i64>)> =
        sqlx::query_as("SELECT COUNT(*), MAX(seq) FROM ecom_invoices").fetch_optional(pool).await.ok().flatten();
    row.unwrap_or((0, None))
}
