//! Products, inventory and collections.

use super::*;

// ===========================================================================
// products
// ===========================================================================

#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct Product {
    pub id: String,
    pub handle: String,
    pub title: String,
    pub status: String,
    #[sqlx(try_from = "Text")]
    pub description_lexical: String,
    #[sqlx(try_from = "Text")]
    pub description_html: String,
    pub excerpt: String,
    pub vendor: String,
    pub product_type: String,
    pub tags: String,
    pub images: String,
    #[sqlx(try_from = "Text")]
    pub options: String,
    pub seo_title: String,
    pub seo_description: String,
    pub requires_shipping: i64,
    pub taxable: i64,
    pub featured: i64,
    pub published_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub download_limit: i64,
    pub download_days: i64,
    /// Live demo link, `http(s)` or empty (migration 0042).
    pub demo_url: String,
    /// Direct checkout elsewhere (Polar, Gumroad), `http(s)` or empty.
    pub purchase_url: String,
}

impl Product {
    pub fn image_list(&self) -> Vec<String> {
        rules::read_images(&self.images)
    }
    pub fn first_image(&self) -> Option<String> {
        self.image_list().into_iter().next()
    }
    pub fn option_list(&self) -> Vec<ProductOption> {
        rules::read_options(&self.options)
    }
    pub fn tag_list(&self) -> Vec<String> {
        rules::parse_tags(&self.tags)
    }
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }
}

pub(crate) const P_COLS: &str = "id, handle, title, status, description_lexical, description_html, excerpt, vendor, product_type, tags, images, \
options, seo_title, seo_description, requires_shipping, taxable, featured, published_at, created_at, updated_at, download_limit, download_days, demo_url, purchase_url";

#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct Variant {
    pub id: String,
    pub product_id: String,
    pub title: String,
    pub option1: String,
    pub option2: String,
    pub option3: String,
    pub sku: String,
    pub barcode: String,
    pub price_cents: i64,
    pub compare_at_cents: i64,
    pub cost_cents: i64,
    pub track_inventory: i64,
    pub inventory: i64,
    pub allow_backorder: i64,
    pub weight_grams: i64,
    pub image: String,
    pub position: i64,
}

impl Variant {
    pub fn tracked(&self) -> bool {
        self.track_inventory != 0
    }
    pub fn backorder(&self) -> bool {
        self.allow_backorder != 0
    }
    pub fn values(&self) -> Vec<String> {
        [&self.option1, &self.option2, &self.option3].iter().filter(|v| !v.is_empty()).map(|v| v.to_string()).collect()
    }
    pub fn available(&self, qty: i64) -> bool {
        rules::purchasable(self.tracked(), self.inventory, self.backorder(), qty)
    }
}

pub(crate) const V_COLS: &str =
    "id, product_id, title, option1, option2, option3, sku, barcode, price_cents, compare_at_cents, cost_cents, \
track_inventory, inventory, allow_backorder, weight_grams, image, position";

/// What a product save writes, already rebuilt by the caller through
/// `vuuut_core::ecom`.
#[derive(Debug, Clone, Default)]
pub struct ProductInput {
    pub handle: String,
    pub title: String,
    pub status: String,
    pub description_lexical: String,
    pub description_html: String,
    pub excerpt: String,
    pub vendor: String,
    pub product_type: String,
    pub tags: Vec<String>,
    pub images: Vec<String>,
    pub options: Vec<ProductOption>,
    pub seo_title: String,
    pub seo_description: String,
    pub requires_shipping: bool,
    pub taxable: bool,
    pub featured: bool,
    /// Downloads per purchase (0 = unlimited) and days they last (0 = forever).
    pub download_limit: i64,
    pub download_days: i64,
    /// Live demo link; written through [`rules::clean_web_url`].
    pub demo_url: String,
    /// Direct purchase link elsewhere; written through [`rules::clean_web_url`].
    pub purchase_url: String,
}

#[derive(Debug, Clone, Default)]
pub struct VariantInput {
    /// An existing variant of this product to update; `None` inserts.
    pub id: Option<String>,
    pub values: Vec<String>,
    pub sku: String,
    pub barcode: String,
    pub price_cents: i64,
    pub compare_at_cents: i64,
    pub cost_cents: i64,
    pub track_inventory: bool,
    pub inventory: i64,
    pub allow_backorder: bool,
    pub weight_grams: i64,
    pub image: String,
}

pub async fn find_product(pool: &Db, id: &str) -> Result<Option<Product>> {
    sqlx::query_as::<_, Product>(&format!("SELECT {P_COLS} FROM ecom_products WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)
}

pub async fn product_by_handle(pool: &Db, handle: &str) -> Result<Option<Product>> {
    sqlx::query_as::<_, Product>(&format!("SELECT {P_COLS} FROM ecom_products WHERE handle = ?"))
        .bind(handle)
        .fetch_optional(pool)
        .await
        .map_err(dberr)
}

pub async fn products_by_ids(pool: &Db, ids: &[String]) -> Vec<Product> {
    if ids.is_empty() {
        return Vec::new();
    }
    let sql = format!("SELECT {P_COLS} FROM ecom_products WHERE id IN ({})", marks(ids.len()));
    let mut q = sqlx::query_as::<_, Product>(&sql);
    for id in ids {
        q = q.bind(id);
    }
    q.fetch_all(pool).await.unwrap_or_default()
}

pub async fn variants(pool: &Db, product_id: &str) -> Vec<Variant> {
    read_variants(pool, product_id).await.unwrap_or_default()
}

pub(in crate::repos) async fn read_variants(pool: &Db, product_id: &str) -> Result<Vec<Variant>> {
    sqlx::query_as::<_, Variant>(&format!(
        "SELECT {V_COLS} FROM ecom_variants WHERE product_id = ? ORDER BY position, created_at, id"
    ))
    .bind(product_id)
    .fetch_all(pool)
    .await
    .map_err(dberr)
}

pub async fn find_variant(pool: &Db, id: &str) -> Option<Variant> {
    sqlx::query_as::<_, Variant>(&format!("SELECT {V_COLS} FROM ecom_variants WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn variants_by_ids(pool: &Db, ids: &[String]) -> Vec<Variant> {
    if ids.is_empty() {
        return Vec::new();
    }
    let sql = format!("SELECT {V_COLS} FROM ecom_variants WHERE id IN ({})", marks(ids.len()));
    let mut q = sqlx::query_as::<_, Variant>(&sql);
    for id in ids {
        q = q.bind(id);
    }
    q.fetch_all(pool).await.unwrap_or_default()
}

/// Variants of several products at once, grouped by product.
pub async fn variants_for(pool: &Db, product_ids: &[String]) -> HashMap<String, Vec<Variant>> {
    let mut out: HashMap<String, Vec<Variant>> = HashMap::new();
    for chunk in product_ids.chunks(500) {
        let sql = format!(
            "SELECT {V_COLS} FROM ecom_variants WHERE product_id IN ({}) ORDER BY position, created_at",
            marks(chunk.len())
        );
        let mut q = sqlx::query_as::<_, Variant>(&sql);
        for id in chunk {
            q = q.bind(id);
        }
        for v in q.fetch_all(pool).await.unwrap_or_default() {
            out.entry(v.product_id.clone()).or_default().push(v);
        }
    }
    out
}

pub async fn unique_handle(pool: &Db, wanted: &str, except: Option<&str>) -> String {
    let base = match wanted {
        "" => "product".to_string(),
        // With products directly in the store, these would shadow its pages.
        w if rules::RESERVED_HANDLES.contains(&w) => format!("{w}-product"),
        w => w.to_string(),
    };
    let mut candidate = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ecom_products WHERE handle = ? AND id <> ?")
            .bind(&candidate)
            .bind(except.unwrap_or(""))
            .fetch_one(pool)
            .await
            .unwrap_or(0);
        if taken == 0 {
            return candidate;
        }
        candidate = format!("{base}-{n}");
    }
    format!("{base}-{}", ids::new_id())
}

/// Create or update a product with its variants and its manual collections,
/// in one transaction. Variants of this product not in `variants` (by id)
/// are deleted; a variant id that belongs to another product is treated as
/// new, so a crafted form cannot reach across products.
pub async fn save_product(
    pool: &Db,
    id: Option<&str>,
    p: &ProductInput,
    variants_in: &[VariantInput],
    collections: &[String],
) -> Result<String> {
    crate::content::touch();
    let now = dates::now_db();
    let handle = unique_handle(pool, &p.handle, id).await;
    // Read before the transaction opens (a second pool connection inside it
    // can deadlock a one-connection pool).
    let existing_variants: Vec<String> = match id {
        Some(id) => variants(pool, id).await.into_iter().map(|v| v.id).collect(),
        None => Vec::new(),
    };
    let existing_links: Vec<String> = match id {
        Some(id) => {
            sqlx::query_scalar::<_, String>("SELECT collection_id FROM ecom_collection_products WHERE product_id = ?")
                .bind(id)
                .fetch_all(pool)
                .await
                .unwrap_or_default()
        }
        None => Vec::new(),
    };
    let manual: Vec<String> = sqlx::query_scalar::<_, String>("SELECT id FROM ecom_collections WHERE kind = 'manual'")
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    let was_active = match id {
        Some(id) => find_product(pool, id)
            .await
            .ok()
            .flatten()
            .map(|x| (x.status == "active", x.published_at))
            .unwrap_or((false, None)),
        None => (false, None),
    };
    let published_at =
        if p.status == "active" { was_active.1.clone().or_else(|| Some(now.clone())) } else { was_active.1.clone() };
    let images = serde_json::to_string(&p.images).unwrap_or_else(|_| "[]".into());
    let options = serde_json::to_string(&p.options).unwrap_or_else(|_| "[]".into());
    let tags = p.tags.join(", ");

    let mut tx = pool.begin().await.map_err(dberr)?;
    let pid = match id {
        Some(id) => {
            sqlx::query(
                "UPDATE ecom_products SET handle = ?, title = ?, status = ?, description_lexical = ?, description_html = ?, excerpt = ?, vendor = ?, \
                 product_type = ?, tags = ?, images = ?, options = ?, seo_title = ?, seo_description = ?, requires_shipping = ?, taxable = ?, featured = ?, \
                 published_at = ?, updated_at = ?, download_limit = ?, download_days = ?, demo_url = ?, purchase_url = ? WHERE id = ?",
            )
            .bind(&handle).bind(&p.title).bind(&p.status).bind(&p.description_lexical).bind(&p.description_html).bind(&p.excerpt)
            .bind(&p.vendor).bind(&p.product_type).bind(&tags).bind(&images).bind(&options).bind(&p.seo_title).bind(&p.seo_description)
            .bind(flag(p.requires_shipping)).bind(flag(p.taxable)).bind(flag(p.featured)).bind(&published_at).bind(&now).bind(p.download_limit).bind(p.download_days).bind(rules::clean_web_url(&p.demo_url)).bind(rules::clean_web_url(&p.purchase_url)).bind(id)
            .execute(&mut *tx).await.map_err(dberr)?;
            id.to_string()
        }
        None => {
            let id = ids::new_id();
            sqlx::query(&format!(
                "INSERT INTO ecom_products ({P_COLS}) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)"
            ))
            .bind(&id)
            .bind(&handle)
            .bind(&p.title)
            .bind(&p.status)
            .bind(&p.description_lexical)
            .bind(&p.description_html)
            .bind(&p.excerpt)
            .bind(&p.vendor)
            .bind(&p.product_type)
            .bind(&tags)
            .bind(&images)
            .bind(&options)
            .bind(&p.seo_title)
            .bind(&p.seo_description)
            .bind(flag(p.requires_shipping))
            .bind(flag(p.taxable))
            .bind(flag(p.featured))
            .bind(&published_at)
            .bind(&now)
            .bind(&now)
            .bind(p.download_limit)
            .bind(p.download_days)
            .bind(rules::clean_web_url(&p.demo_url))
            .bind(rules::clean_web_url(&p.purchase_url))
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
            id
        }
    };

    let mut kept: Vec<String> = Vec::new();
    let list: Vec<VariantInput> = if variants_in.is_empty() {
        vec![VariantInput { track_inventory: false, ..Default::default() }]
    } else {
        variants_in.to_vec()
    };
    for (pos, v) in list.iter().enumerate() {
        let get = |i: usize| v.values.get(i).cloned().unwrap_or_default();
        let title = rules::variant_title(&v.values);
        match v.id.as_ref().filter(|vid| existing_variants.contains(vid)) {
            Some(vid) => {
                sqlx::query(
                    "UPDATE ecom_variants SET title = ?, option1 = ?, option2 = ?, option3 = ?, sku = ?, barcode = ?, price_cents = ?, compare_at_cents = ?, \
                     cost_cents = ?, track_inventory = ?, inventory = ?, allow_backorder = ?, weight_grams = ?, image = ?, position = ?, updated_at = ? WHERE id = ?",
                )
                .bind(&title).bind(get(0)).bind(get(1)).bind(get(2)).bind(&v.sku).bind(&v.barcode).bind(v.price_cents).bind(v.compare_at_cents)
                .bind(v.cost_cents).bind(flag(v.track_inventory)).bind(v.inventory).bind(flag(v.allow_backorder)).bind(v.weight_grams).bind(&v.image)
                .bind(pos as i64).bind(&now).bind(vid)
                .execute(&mut *tx).await.map_err(dberr)?;
                kept.push(vid.clone());
            }
            None => {
                let vid = ids::new_id();
                sqlx::query(
                    "INSERT INTO ecom_variants (id, product_id, title, option1, option2, option3, sku, barcode, price_cents, compare_at_cents, cost_cents, \
                     track_inventory, inventory, allow_backorder, weight_grams, image, position, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                )
                .bind(&vid).bind(&pid).bind(&title).bind(get(0)).bind(get(1)).bind(get(2)).bind(&v.sku).bind(&v.barcode).bind(v.price_cents)
                .bind(v.compare_at_cents).bind(v.cost_cents).bind(flag(v.track_inventory)).bind(v.inventory).bind(flag(v.allow_backorder))
                .bind(v.weight_grams).bind(&v.image).bind(pos as i64).bind(&now).bind(&now)
                .execute(&mut *tx).await.map_err(dberr)?;
                kept.push(vid);
            }
        }
    }
    for old in existing_variants.iter().filter(|o| !kept.contains(o)) {
        sqlx::query("DELETE FROM ecom_variants WHERE id = ?").bind(old).execute(&mut *tx).await.map_err(dberr)?;
    }

    let wanted: Vec<&String> = collections.iter().filter(|c| manual.contains(c)).collect();
    for old in existing_links.iter().filter(|c| !wanted.contains(c)) {
        sqlx::query("DELETE FROM ecom_collection_products WHERE collection_id = ? AND product_id = ?")
            .bind(old)
            .bind(&pid)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }
    for c in wanted.into_iter().filter(|c| !existing_links.contains(c)) {
        let next: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ecom_collection_products WHERE collection_id = ?")
            .bind(c)
            .fetch_one(&mut *tx)
            .await
            .unwrap_or(0);
        sqlx::query("INSERT INTO ecom_collection_products (collection_id, product_id, position) VALUES (?,?,?)")
            .bind(c)
            .bind(&pid)
            .bind(next)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }
    tx.commit().await.map_err(dberr)?;
    Ok(pid)
}

pub async fn set_product_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    crate::content::touch();
    let now = dates::now_db();
    sqlx::query("UPDATE ecom_products SET status = ?, published_at = CASE WHEN ? = 'active' AND published_at IS NULL THEN ? ELSE published_at END, updated_at = ? WHERE id = ?")
        .bind(status).bind(status).bind(&now).bind(&now).bind(id)
        .execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Gives products that were imported together one published time. "Newest"
/// breaks ties by id, so they keep the file's order; stamped one by one, an
/// import that runs past a second would put its later products first.
/// Drafts have no published time and stay that way.
pub async fn published_together(pool: &Db, ids: &[String]) -> Result<()> {
    if ids.is_empty() {
        return Ok(());
    }
    crate::content::touch();
    let now = dates::now_db();
    for chunk in ids.chunks(200) {
        let marks = vec!["?"; chunk.len()].join(",");
        let sql =
            format!("UPDATE ecom_products SET published_at = ? WHERE published_at IS NOT NULL AND id IN ({marks})");
        let mut q = sqlx::query(&sql).bind(now.clone());
        for id in chunk {
            q = q.bind(id.clone());
        }
        q.execute(pool).await.map_err(dberr)?;
    }
    Ok(())
}

/// Deletes the product, its variants and its files' rows. Returns the
/// stored names of its files, for the caller to remove from disk.
pub async fn delete_product(pool: &Db, id: &str) -> Result<Vec<String>> {
    crate::content::touch();
    let stored: Vec<String> = sqlx::query_scalar("SELECT stored_name FROM ecom_files WHERE product_id = ?")
        .bind(id)
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    let mut tx = pool.begin().await.map_err(dberr)?;
    for sql in [
        "DELETE FROM ecom_variants WHERE product_id = ?",
        "DELETE FROM ecom_collection_products WHERE product_id = ?",
        "DELETE FROM ecom_files WHERE product_id = ?",
        "DELETE FROM ecom_products WHERE id = ?",
    ] {
        sqlx::query(sql).bind(id).execute(&mut *tx).await.map_err(dberr)?;
    }
    tx.commit().await.map_err(dberr)?;
    Ok(stored)
}

/// A draft copy, "Copy of …", with its variants (inventory reset to zero).
pub async fn duplicate_product(pool: &Db, id: &str) -> Result<String> {
    let Some(p) = find_product(pool, id).await? else { return Err(VuuutError::BadRequest("No such product".into())) };
    let vs = variants(pool, id).await;
    let links: Vec<String> =
        sqlx::query_scalar("SELECT collection_id FROM ecom_collection_products WHERE product_id = ?")
            .bind(id)
            .fetch_all(pool)
            .await
            .unwrap_or_default();
    let input = ProductInput {
        handle: format!("{}-copy", p.handle),
        title: format!("Copy of {}", p.title).chars().take(255).collect(),
        status: "draft".into(),
        description_lexical: p.description_lexical.clone(),
        description_html: p.description_html.clone(),
        excerpt: p.excerpt.clone(),
        vendor: p.vendor.clone(),
        product_type: p.product_type.clone(),
        tags: p.tag_list(),
        images: p.image_list(),
        options: p.option_list(),
        seo_title: p.seo_title.clone(),
        seo_description: p.seo_description.clone(),
        requires_shipping: p.requires_shipping != 0,
        taxable: p.taxable != 0,
        featured: false,
        download_limit: p.download_limit,
        download_days: p.download_days,
        demo_url: p.demo_url.clone(),
        purchase_url: p.purchase_url.clone(),
    };
    let vin: Vec<VariantInput> = vs
        .iter()
        .map(|v| VariantInput {
            id: None,
            values: v.values(),
            sku: String::new(),
            barcode: String::new(),
            price_cents: v.price_cents,
            compare_at_cents: v.compare_at_cents,
            cost_cents: v.cost_cents,
            track_inventory: v.tracked(),
            inventory: 0,
            allow_backorder: v.backorder(),
            weight_grams: v.weight_grams,
            image: v.image.clone(),
        })
        .collect();
    save_product(pool, None, &input, &vin, &links).await
}

#[derive(Debug, Clone, Default)]
pub struct ProductBrowse<'a> {
    pub terms: &'a [String],
    pub status: Option<&'a str>,
    pub vendor: Option<&'a str>,
    pub product_type: Option<&'a str>,
    /// Only these products (a collection's members).
    pub ids: Option<&'a [String]>,
    /// `title | price_asc | price_desc | newest | best | updated`
    pub sort: &'a str,
    pub limit: i64,
    pub offset: i64,
}

pub async fn browse_products(pool: &Db, b: &ProductBrowse<'_>) -> Result<(Vec<Product>, i64)> {
    browse_products_with_limit(pool, b, b.limit.clamp(1, 1000)).await
}

/// The storefront uses the page size set by the store administrator.
pub async fn browse_storefront(pool: &Db, b: &ProductBrowse<'_>) -> Result<(Vec<Product>, i64)> {
    browse_products_with_limit(pool, b, b.limit.max(1)).await
}

pub(crate) async fn browse_products_with_limit(
    pool: &Db,
    b: &ProductBrowse<'_>,
    limit: i64,
) -> Result<(Vec<Product>, i64)> {
    if b.ids.is_some_and(|i| i.is_empty()) {
        return Ok((Vec::new(), 0));
    }
    let mut wh: Vec<String> = vec!["1 = 1".into()];
    let mut binds: Vec<String> = Vec::new();
    if let Some(s) = b.status {
        wh.push("status = ?".into());
        binds.push(s.into());
    }
    if let Some(v) = b.vendor {
        wh.push("vendor = ?".into());
        binds.push(v.into());
    }
    if let Some(t) = b.product_type {
        wh.push("product_type = ?".into());
        binds.push(t.into());
    }
    if let Some(ids) = b.ids {
        wh.push(format!("id IN ({})", marks(ids.len())));
        binds.extend(ids.iter().cloned());
    }
    for t in b.terms {
        wh.push("(LOWER(title) LIKE ? OR LOWER(tags) LIKE ? OR LOWER(vendor) LIKE ? OR LOWER(product_type) LIKE ? OR id IN (SELECT product_id FROM ecom_variants WHERE LOWER(sku) LIKE ?))".into());
        let like = format!("%{}%", t.to_lowercase());
        for _ in 0..5 {
            binds.push(like.clone());
        }
    }
    let wh = wh.join(" AND ");
    let order = match b.sort {
        "title" => "title, id",
        "price_asc" => "(SELECT MIN(price_cents) FROM ecom_variants v WHERE v.product_id = ecom_products.id), title",
        "price_desc" => "(SELECT MIN(price_cents) FROM ecom_variants v WHERE v.product_id = ecom_products.id) DESC, title",
        "best" => "(SELECT COALESCE(SUM(quantity), 0) FROM ecom_order_items i WHERE i.product_id = ecom_products.id) DESC, title",
        "updated" => "updated_at DESC",
        _ => "COALESCE(published_at, created_at) DESC, id",
    };
    let csql = format!("SELECT COUNT(*) FROM ecom_products WHERE {wh}");
    let mut cq = sqlx::query_scalar::<_, i64>(&csql);
    for v in &binds {
        cq = cq.bind(v.clone());
    }
    let total = cq.fetch_one(pool).await.map_err(dberr)?;
    let sql = format!("SELECT {P_COLS} FROM ecom_products WHERE {wh} ORDER BY {order} LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, Product>(&sql);
    for v in &binds {
        q = q.bind(v.clone());
    }
    let rows = q.bind(limit).bind(b.offset.max(0)).fetch_all(pool).await.map_err(dberr)?;
    Ok((rows, total))
}

/// `(status, count)` across the catalogue.
pub async fn product_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT status, COUNT(*) FROM ecom_products GROUP BY status")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

/// Distinct vendors and product types, for pickers and suggestions.
pub async fn vendors_and_types(pool: &Db) -> (Vec<String>, Vec<String>) {
    let v =
        sqlx::query_scalar::<_, String>("SELECT DISTINCT vendor FROM ecom_products WHERE vendor <> '' ORDER BY vendor")
            .fetch_all(pool)
            .await
            .unwrap_or_default();
    let t = sqlx::query_scalar::<_, String>(
        "SELECT DISTINCT product_type FROM ecom_products WHERE product_type <> '' ORDER BY product_type",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    (v, t)
}

pub async fn all_tags(pool: &Db) -> Vec<String> {
    let rows = sqlx::query_scalar::<_, String>("SELECT tags FROM ecom_products WHERE tags <> ''")
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    for r in rows {
        for t in rules::parse_tags(&r) {
            if !out.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
                out.push(t);
            }
        }
    }
    out.sort_by_key(|t| t.to_lowercase());
    out
}

// ===========================================================================
// inventory
// ===========================================================================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct StockRow {
    pub variant_id: String,
    pub product_id: String,
    pub product_title: String,
    pub variant_title: String,
    pub sku: String,
    pub inventory: i64,
    pub track_inventory: i64,
    pub allow_backorder: i64,
    pub images: String,
    pub status: String,
}

pub async fn stock_rows(pool: &Db, terms: &[String], only_low: Option<i64>, limit: i64) -> Vec<StockRow> {
    let mut wh = vec!["1 = 1".to_string()];
    let mut binds: Vec<String> = Vec::new();
    for t in terms {
        wh.push("(LOWER(p.title) LIKE ? OR LOWER(v.sku) LIKE ? OR LOWER(v.title) LIKE ?)".into());
        let like = format!("%{}%", t.to_lowercase());
        binds.extend([like.clone(), like.clone(), like]);
    }
    if let Some(low) = only_low {
        wh.push(format!("v.track_inventory = 1 AND v.inventory <= {}", low.max(0)));
    }
    let sql = format!(
        "SELECT v.id AS variant_id, p.id AS product_id, p.title AS product_title, v.title AS variant_title, v.sku, v.inventory, v.track_inventory, \
         v.allow_backorder, p.images, p.status FROM ecom_variants v JOIN ecom_products p ON p.id = v.product_id WHERE {} \
         ORDER BY p.title, v.position LIMIT ?",
        wh.join(" AND ")
    );
    let mut q = sqlx::query_as::<_, StockRow>(&sql);
    for b in binds {
        q = q.bind(b);
    }
    q.bind(limit).fetch_all(pool).await.unwrap_or_default()
}

pub async fn set_inventory(pool: &Db, variant_id: &str, qty: i64) -> Result<()> {
    crate::content::touch();
    sqlx::query("UPDATE ecom_variants SET inventory = ?, updated_at = ? WHERE id = ?")
        .bind(qty.clamp(-1_000_000, 1_000_000_000))
        .bind(dates::now_db())
        .bind(variant_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// `(variants tracked, out of stock, low)`.
pub async fn stock_summary(pool: &Db, low: i64) -> (i64, i64, i64) {
    let one = |sql: String| async move { sqlx::query_scalar::<_, i64>(&sql).fetch_one(pool).await.unwrap_or(0) };
    let tracked = one("SELECT COUNT(*) FROM ecom_variants v JOIN ecom_products p ON p.id = v.product_id WHERE v.track_inventory = 1 AND p.status = 'active'".into()).await;
    let out = one("SELECT COUNT(*) FROM ecom_variants v JOIN ecom_products p ON p.id = v.product_id WHERE v.track_inventory = 1 AND v.inventory <= 0 AND p.status = 'active'".into()).await;
    let lowc = one(format!("SELECT COUNT(*) FROM ecom_variants v JOIN ecom_products p ON p.id = v.product_id WHERE v.track_inventory = 1 AND v.inventory > 0 AND v.inventory <= {} AND p.status = 'active'", low.max(0))).await;
    (tracked, out, lowc)
}

// ===========================================================================
// collections
// ===========================================================================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Collection {
    pub id: String,
    pub handle: String,
    pub title: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub image: String,
    pub kind: String,
    #[sqlx(try_from = "Text")]
    pub rules: String,
    pub match_all: i64,
    pub sort: String,
    pub published: i64,
    pub seo_title: String,
    pub seo_description: String,
    pub position: i64,
    /// The department this collection sits under; '' at the top level.
    pub parent_id: String,
}

impl Collection {
    pub fn is_smart(&self) -> bool {
        self.kind == "smart"
    }
    pub fn rule_list(&self) -> Vec<rules::Rule> {
        rules::read_rules(&self.rules)
    }
}

pub(crate) const C_COLS: &str = "id, handle, title, description, image, kind, rules, match_all, sort, published, seo_title, seo_description, position, parent_id";

#[derive(Debug, Clone, Default)]
pub struct CollectionInput {
    pub handle: String,
    pub title: String,
    pub description: String,
    pub image: String,
    pub kind: String,
    pub rules: Vec<rules::Rule>,
    pub match_all: bool,
    pub sort: String,
    pub published: bool,
    pub seo_title: String,
    pub seo_description: String,
    /// See [`Collection::parent_id`].
    pub parent_id: String,
}

pub async fn collections(pool: &Db) -> Vec<Collection> {
    sqlx::query_as::<_, Collection>(&format!("SELECT {C_COLS} FROM ecom_collections ORDER BY position, title"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_collection(pool: &Db, id: &str) -> Option<Collection> {
    sqlx::query_as::<_, Collection>(&format!("SELECT {C_COLS} FROM ecom_collections WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn collection_by_handle(pool: &Db, handle: &str) -> Option<Collection> {
    sqlx::query_as::<_, Collection>(&format!("SELECT {C_COLS} FROM ecom_collections WHERE handle = ?"))
        .bind(handle)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_collection(pool: &Db, id: Option<&str>, c: &CollectionInput) -> Result<String> {
    crate::content::touch();
    let now = dates::now_db();
    let mut handle = if c.handle.is_empty() { "collection".to_string() } else { c.handle.clone() };
    for n in 2..200 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ecom_collections WHERE handle = ? AND id <> ?")
            .bind(&handle)
            .bind(id.unwrap_or(""))
            .fetch_one(pool)
            .await
            .unwrap_or(0);
        if taken == 0 {
            break;
        }
        handle = format!("{}-{n}", if c.handle.is_empty() { "collection" } else { &c.handle });
    }
    let rules_json = serde_json::to_string(&c.rules).unwrap_or_else(|_| "[]".into());
    match id {
        Some(id) => {
            sqlx::query(
                "UPDATE ecom_collections SET handle = ?, title = ?, description = ?, image = ?, kind = ?, rules = ?, match_all = ?, sort = ?, published = ?, \
                 seo_title = ?, seo_description = ?, parent_id = ?, updated_at = ? WHERE id = ?",
            )
            .bind(&handle).bind(&c.title).bind(&c.description).bind(&c.image).bind(&c.kind).bind(&rules_json).bind(flag(c.match_all)).bind(&c.sort)
            .bind(flag(c.published)).bind(&c.seo_title).bind(&c.seo_description).bind(&c.parent_id).bind(&now).bind(id)
            .execute(pool).await.map_err(dberr)?;
            Ok(id.to_string())
        }
        None => {
            let id = ids::new_id();
            let pos: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM ecom_collections").fetch_one(pool).await.unwrap_or(0);
            sqlx::query(&format!("INSERT INTO ecom_collections ({C_COLS}, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)"))
                .bind(&id).bind(&handle).bind(&c.title).bind(&c.description).bind(&c.image).bind(&c.kind).bind(&rules_json).bind(flag(c.match_all))
                .bind(&c.sort).bind(flag(c.published)).bind(&c.seo_title).bind(&c.seo_description).bind(pos).bind(&c.parent_id).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn delete_collection(pool: &Db, id: &str) -> Result<()> {
    crate::content::touch();
    // Its collections stay, at the top level.
    sqlx::query("UPDATE ecom_collections SET parent_id = '' WHERE parent_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM ecom_collection_products WHERE collection_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM ecom_collections WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// A manual collection's products in their order.
pub async fn manual_ids(pool: &Db, collection_id: &str) -> Vec<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT product_id FROM ecom_collection_products WHERE collection_id = ? ORDER BY position, product_id",
    )
    .bind(collection_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Rewrite a manual collection's order to exactly `ids`.
pub async fn set_manual_ids(pool: &Db, collection_id: &str, ids_in: &[String]) -> Result<()> {
    crate::content::touch();
    let mut tx = pool.begin().await.map_err(dberr)?;
    sqlx::query("DELETE FROM ecom_collection_products WHERE collection_id = ?")
        .bind(collection_id)
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;
    for (i, pid) in ids_in.iter().enumerate() {
        sqlx::query("INSERT INTO ecom_collection_products (collection_id, product_id, position) VALUES (?,?,?)")
            .bind(collection_id)
            .bind(pid)
            .bind(i as i64)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }
    tx.commit().await.map_err(dberr)?;
    Ok(())
}

/// Which collections a product is in by hand.
pub async fn product_collection_ids(pool: &Db, product_id: &str) -> Vec<String> {
    sqlx::query_scalar::<_, String>("SELECT collection_id FROM ecom_collection_products WHERE product_id = ?")
        .bind(product_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// Every product's facts, for smart collections: `(product, facts)` built
/// from the product and its variants.
pub async fn facts(pool: &Db, only_active: bool) -> Vec<(Product, i64, i64)> {
    let sql = if only_active {
        format!("SELECT {P_COLS} FROM ecom_products WHERE status = 'active'")
    } else {
        format!("SELECT {P_COLS} FROM ecom_products")
    };
    let products = sqlx::query_as::<_, Product>(&sql).fetch_all(pool).await.unwrap_or_default();
    let ids: Vec<String> = products.iter().map(|p| p.id.clone()).collect();
    let vs = variants_for(pool, &ids).await;
    products
        .into_iter()
        .map(|p| {
            let v = vs.get(&p.id).cloned().unwrap_or_default();
            let price = v.iter().map(|v| v.price_cents).min().unwrap_or(0);
            let inv: i64 = v.iter().filter(|v| v.tracked()).map(|v| v.inventory).sum();
            (p, price, inv)
        })
        .collect()
}

/// The products in a collection, in its manual order when it has one.
pub async fn collection_product_ids(pool: &Db, c: &Collection, only_active: bool) -> Vec<String> {
    if !c.is_smart() {
        let ids = manual_ids(pool, &c.id).await;
        if !only_active {
            return ids;
        }
        let active: Vec<String> =
            products_by_ids(pool, &ids).await.into_iter().filter(|p| p.is_active()).map(|p| p.id).collect();
        return ids.into_iter().filter(|i| active.contains(i)).collect();
    }
    let rules_list = c.rule_list();
    facts(pool, only_active)
        .await
        .into_iter()
        .filter(|(p, price, inv)| {
            let f = rules::Facts {
                title: &p.title,
                product_type: &p.product_type,
                vendor: &p.vendor,
                tags: p.tag_list(),
                price: *price,
                inventory: *inv,
            };
            rules::collection_matches(&rules_list, c.match_all != 0, &f)
        })
        .map(|(p, _, _)| p.id)
        .collect()
}

/// [`collection_product_ids`] for many collections at once, keyed by
/// collection id: the products and variants are read once and the manual
/// links in one query, instead of once per collection (a smart collection
/// alone reads every product and variant). Use this whenever a page needs
/// more than one collection's products.
pub async fn collections_product_ids(
    pool: &Db,
    cols: &[Collection],
    only_active: bool,
) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    if cols.is_empty() {
        return out;
    }
    let all_facts = if cols.iter().any(|c| c.is_smart()) { facts(pool, only_active).await } else { Vec::new() };
    let mut manual: HashMap<String, Vec<String>> = HashMap::new();
    if cols.iter().any(|c| !c.is_smart()) {
        let sql = if only_active {
            "SELECT cp.collection_id, cp.product_id FROM ecom_collection_products cp JOIN ecom_products p ON p.id = cp.product_id \
             WHERE p.status = 'active' ORDER BY cp.collection_id, cp.position, cp.product_id"
        } else {
            "SELECT collection_id, product_id FROM ecom_collection_products ORDER BY collection_id, position, product_id"
        };
        let rows: Vec<(String, String)> = sqlx::query_as(sql).fetch_all(pool).await.unwrap_or_default();
        for (cid, pid) in rows {
            manual.entry(cid).or_default().push(pid);
        }
    }
    for c in cols {
        let ids = if c.is_smart() {
            let rules_list = c.rule_list();
            all_facts
                .iter()
                .filter(|(p, price, inv)| {
                    let f = rules::Facts {
                        title: &p.title,
                        product_type: &p.product_type,
                        vendor: &p.vendor,
                        tags: p.tag_list(),
                        price: *price,
                        inventory: *inv,
                    };
                    rules::collection_matches(&rules_list, c.match_all != 0, &f)
                })
                .map(|(p, _, _)| p.id.clone())
                .collect()
        } else {
            manual.get(&c.id).cloned().unwrap_or_default()
        };
        out.insert(c.id.clone(), ids);
    }
    out
}
