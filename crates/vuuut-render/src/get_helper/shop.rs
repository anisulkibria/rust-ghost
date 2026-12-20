//! `{{#get}}` for the store: products, collections and the catalogue queries.

use super::*;

/// `{{#get "products"}}`: the store's active products, newest first, as the
/// storefront would list them. Nothing at all while the store is switched
/// off, so a theme's `{{else}}` shows instead.
///
/// Each product is [`vuuut_db::repos::ecom::card_json`]: `title`, `url`,
/// `excerpt`, `vendor`, `product_type`, `tags`, `meta`, `image`, `price`
/// (formatted, `"Free"` at zero), `on_sale`, `sold_out`, `demo_url`, …,
/// plus `collections`: the handles of the published collections it is in.
///
/// `filter` is NQL over those fields; `order` takes `price asc|desc`,
/// `title asc`, `featured` or (default) newest.
pub(crate) async fn browse_products(
    deps: &HelperDeps,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    let per_page = if limit > 0 { limit } else { 15 };
    let order = order.unwrap_or("").to_ascii_lowercase();
    let sort = match order.trim() {
        "price asc" | "price" => "price_asc",
        "price desc" => "price_desc",
        "title asc" | "title" => "title",
        "featured" | "featured desc" => "newest",
        _ => "newest",
    };
    let Some(all) = catalogue::products(deps, sort).await? else {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    };
    let mut items: Vec<&Value> = all.iter().collect();
    if order.starts_with("featured") {
        // stable: featured first, newest order kept within each group
        items.sort_by_key(|i| !i["featured"].as_bool().unwrap_or(false));
    }
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 {
        items.into_iter().cloned().collect()
    } else {
        items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).cloned().collect()
    };
    Ok((Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total)))
}

/// `{{#get "collections"}}`: the store's published collections in their
/// admin order, each with `title`, `handle`/`slug`, `description`, `url`,
/// `feature_image` (its own, else its first product's), `product_count`,
/// `parent` (its department's handle, '' at the top), `top_level` and
/// `children_count`. Nothing while the store is off. `filter` is NQL over
/// those fields, e.g. `product_count:>0`, `top_level:true` (departments
/// only) or `parent:kids` (the collections under Kids).
pub(crate) async fn browse_collections(
    deps: &HelperDeps,
    filter: Option<&vuuut_nql::Expr>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    let per_page = if limit > 0 { limit } else { 15 };
    let Some(all) = catalogue::collections(deps).await? else {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    };
    let mut items: Vec<&Value> = all.iter().collect();
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 {
        items.into_iter().cloned().collect()
    } else {
        items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).cloned().collect()
    };
    Ok((Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total)))
}

/// The store's products and collections as `{{#get}}` sees them, built once
/// and kept until something that changes pages is written
/// ([`vuuut_db::content::generation`] moves: product, variant, collection,
/// setting and order writes all bump it) or 30 seconds pass. A store
/// homepage asks for products or collections ten times or more; each build
/// reads every product, variant and collection, so rebuilding per call made
/// such pages take seconds.
pub(crate) mod catalogue {
    use super::*;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    use vuuut_core::ecom as rules;
    use vuuut_db::repos::ecom as repo;

    const MAX_AGE: Duration = Duration::from_secs(30);

    /// `None` while the store is switched off.
    type List = Option<Arc<Vec<Value>>>;

    struct Built {
        generation: u64,
        pool: usize,
        at: Instant,
        products: std::collections::HashMap<&'static str, List>,
        collections: Option<List>,
    }

    static CACHE: Mutex<Option<Built>> = Mutex::new(None);

    /// The cache slot for this pool and generation, emptied when stale.
    fn with<R>(deps: &HelperDeps, f: impl FnOnce(&mut Built) -> R) -> R {
        let generation = vuuut_db::content::generation();
        let pool = Arc::as_ptr(&deps.pool) as usize;
        let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        let fresh =
            guard.as_ref().is_some_and(|b| b.generation == generation && b.pool == pool && b.at.elapsed() < MAX_AGE);
        if !fresh {
            *guard =
                Some(Built { generation, pool, at: Instant::now(), products: Default::default(), collections: None });
        }
        f(guard.as_mut().expect("just set"))
    }

    async fn settings(deps: &HelperDeps) -> vuuut_core::Result<rules::Settings> {
        let stored: std::collections::HashMap<String, String> =
            vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
        Ok(rules::Settings::read(|k| stored.get(k).cloned()))
    }

    /// Every active product as [`repo::card_json`] plus `collections`
    /// (handles of the published collections it is in) and `add_url`, in
    /// `sort` order (`newest`, `price_asc`, `price_desc`, `title`).
    pub(super) async fn products(deps: &HelperDeps, sort: &'static str) -> vuuut_core::Result<List> {
        if let Some(hit) = with(deps, |b| b.products.get(sort).cloned()) {
            return Ok(hit);
        }
        let generation = vuuut_db::content::generation();
        let settings = settings(deps).await?;
        let built: List = if !settings.enabled {
            None
        } else {
            let paths = rules::Paths::from_settings(&settings);
            let browse = repo::ProductBrowse { status: Some("active"), sort, limit: 1000, ..Default::default() };
            let (products, _) = repo::browse_products(&deps.pool, &browse).await?;
            let ids: Vec<String> = products.iter().map(|p| p.id.clone()).collect();
            let variants = repo::variants_for(&deps.pool, &ids).await;
            // product id → handles of the published collections it is in, so a
            // theme can ask for `filter="collections:themes"`
            let mut member_of: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
            let published: Vec<repo::Collection> =
                repo::collections(&deps.pool).await.into_iter().filter(|c| c.published != 0).collect();
            let in_each = repo::collections_product_ids(&deps.pool, &published, true).await;
            for c in &published {
                for id in in_each.get(&c.id).into_iter().flatten() {
                    member_of.entry(id.clone()).or_default().push(c.handle.clone());
                }
            }
            let add_url = vuuut_core::url::base(&paths.public_path("/shop/cart/add/"));
            let items: Vec<Value> = products
                .iter()
                .map(|p| {
                    let vs = variants.get(&p.id).map(Vec::as_slice).unwrap_or_default();
                    let url = vuuut_core::url::base(&paths.public_path(&format!("/shop/products/{}/", p.handle)));
                    let mut j = repo::card_json(p, vs, &settings, &url);
                    j["collections"] = json!(member_of.get(&p.id).cloned().unwrap_or_default());
                    j["add_url"] = json!(add_url);
                    j
                })
                .collect();
            Some(Arc::new(items))
        };
        // keep it only if nothing was written while it was being built
        if vuuut_db::content::generation() == generation {
            with(deps, |b| {
                b.products.insert(sort, built.clone());
            });
        }
        Ok(built)
    }

    /// The published collections in admin order, each with `title`,
    /// `handle`/`slug`, `description`, `url`, `feature_image`,
    /// `product_count`, `parent`, `top_level` and `children_count`.
    pub(super) async fn collections(deps: &HelperDeps) -> vuuut_core::Result<List> {
        if let Some(hit) = with(deps, |b| b.collections.clone()) {
            return Ok(hit);
        }
        let generation = vuuut_db::content::generation();
        let settings = settings(deps).await?;
        let built: List = if !settings.enabled {
            None
        } else {
            let paths = rules::Paths::from_settings(&settings);
            let all: Vec<repo::Collection> =
                repo::collections(&deps.pool).await.into_iter().filter(|c| c.published != 0).collect();
            let in_each = repo::collections_product_ids(&deps.pool, &all, true).await;
            // the first product of each collection without its own image, read in one go
            let firsts: Vec<String> = all
                .iter()
                .filter(|c| c.image.is_empty())
                .filter_map(|c| in_each.get(&c.id).and_then(|ids| ids.first()).cloned())
                .collect();
            let first_images: std::collections::HashMap<String, String> = repo::products_by_ids(&deps.pool, &firsts)
                .await
                .into_iter()
                .map(|p| (p.id.clone(), p.first_image().unwrap_or_default()))
                .collect();
            let none: Vec<String> = Vec::new();
            let items: Vec<Value> = all
                .iter()
                .map(|c| {
                    let ids = in_each.get(&c.id).unwrap_or(&none);
                    let image = if c.image.is_empty() { ids.first().and_then(|id| first_images.get(id)).cloned().unwrap_or_default() } else { c.image.clone() };
                    json!({
                        "id": c.id,
                        "title": c.title,
                        "handle": c.handle,
                        "slug": c.handle,
                        "description": c.description,
                        "feature_image": if image.is_empty() { Value::Null } else { json!(image) },
                        "product_count": ids.len(),
                        "url": vuuut_core::url::base(&paths.public_path(&format!("/shop/collections/{}/", c.handle))),
                        "parent": all.iter().find(|p| !c.parent_id.is_empty() && p.id == c.parent_id).map(|p| p.handle.clone()).unwrap_or_default(),
                        "top_level": c.parent_id.is_empty(),
                        "children_count": all.iter().filter(|x| x.parent_id == c.id).count(),
                    })
                })
                .collect();
            Some(Arc::new(items))
        };
        if vuuut_db::content::generation() == generation {
            with(deps, |b| b.collections = Some(built.clone()));
        }
        Ok(built)
    }
}
