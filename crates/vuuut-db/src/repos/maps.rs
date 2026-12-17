//! Maps (Tools → Maps): the maps, their own places, and the rows a map reads
//! when its pins come from an app (`source` = listings, properties, venues).
//!
//! Coordinates are decimal degrees kept as text, as the apps keep theirs;
//! [`vuuut_core::maps::coords`] decides what is a usable point. Pins from an
//! app come back as [`SourceRow`]s without addresses on the site: the public
//! half (`vuuut_front::maps`) knows each app's paths.
//!
//! Every write empties the page cache.

use super::dberr;
use crate::Db;
use vuuut_core::maps::{self as rules, MapInput, PlaceInput};
use vuuut_core::{dates, ids, Result};

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Map {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub status: String,
    pub style: String,
    pub height: i64,
    pub zoom: i64,
    pub center_lat: String,
    pub center_lng: String,
    pub source: String,
    pub source_filter: String,
    pub show_list: i64,
    pub search: i64,
    pub scroll_zoom: i64,
    pub pin_tint: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Map {
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }
}

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Place {
    pub id: String,
    pub map_id: String,
    pub title: String,
    pub latitude: String,
    pub longitude: String,
    pub address: String,
    pub description: String,
    pub url: String,
    pub phone: String,
    pub image: String,
    pub tint: String,
    pub category: String,
    pub sort_order: i64,
}

impl Place {
    pub fn pin(&self) -> Option<rules::Pin> {
        let (lat, lng) = rules::coords(&self.latitude, &self.longitude)?;
        Some(rules::Pin {
            lat,
            lng,
            title: self.title.clone(),
            address: self.address.clone(),
            description: self.description.clone(),
            url: self.url.clone(),
            phone: self.phone.clone(),
            image: self.image.clone(),
            tint: self.tint.clone(),
            category: self.category.clone(),
            label: String::new(),
        })
    }
}

const MAP_COLS: &str = "id, name, slug, status, style, height, zoom, center_lat, center_lng, source, source_filter, show_list, search, scroll_zoom, pin_tint, created_at, updated_at";
const PLACE_COLS: &str = "id, map_id, title, latitude, longitude, address, description, url, phone, image, tint, category, sort_order";

pub async fn list(pool: &Db) -> Result<Vec<Map>> {
    sqlx::query_as::<_, Map>(&format!("SELECT {MAP_COLS} FROM maps ORDER BY updated_at DESC")).fetch_all(pool).await.map_err(dberr)
}

pub async fn find(pool: &Db, id: &str) -> Result<Option<Map>> {
    sqlx::query_as::<_, Map>(&format!("SELECT {MAP_COLS} FROM maps WHERE id = ?")).bind(id).fetch_optional(pool).await.map_err(dberr)
}

pub async fn find_by_handle(pool: &Db, handle: &str) -> Result<Option<Map>> {
    sqlx::query_as::<_, Map>(&format!("SELECT {MAP_COLS} FROM maps WHERE id = ? OR slug = ? LIMIT 1")).bind(handle).bind(handle).fetch_optional(pool).await.map_err(dberr)
}

async fn free_slug(pool: &Db, base: &str, except: Option<&str>) -> Result<String> {
    let base = if base.is_empty() { "map" } else { base };
    for n in 1..200 {
        let candidate = if n == 1 { base.to_string() } else { format!("{base}-{n}") };
        let taken: Option<(String,)> = sqlx::query_as("SELECT id FROM maps WHERE slug = ?").bind(&candidate).fetch_optional(pool).await.map_err(dberr)?;
        match taken {
            None => return Ok(candidate),
            Some((id,)) if Some(id.as_str()) == except => return Ok(candidate),
            _ => {}
        }
    }
    Ok(format!("{base}-{}", ids::random_hex(3)))
}

pub async fn create(pool: &Db, i: &MapInput) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let slug = free_slug(pool, &i.slug, None).await?;
    sqlx::query(&format!("INSERT INTO maps ({MAP_COLS}) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)"))
        .bind(&id).bind(&i.name).bind(&slug).bind(&i.status).bind(&i.style).bind(i.height).bind(i.zoom).bind(&i.center_lat).bind(&i.center_lng)
        .bind(&i.source).bind(&i.source_filter).bind(i.show_list as i64).bind(i.search as i64).bind(i.scroll_zoom as i64).bind(&i.pin_tint).bind(&now).bind(&now)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

pub async fn update(pool: &Db, id: &str, i: &MapInput) -> Result<()> {
    let slug = free_slug(pool, &i.slug, Some(id)).await?;
    sqlx::query(
        "UPDATE maps SET name = ?, slug = ?, status = ?, style = ?, height = ?, zoom = ?, center_lat = ?, center_lng = ?, source = ?, source_filter = ?, \
         show_list = ?, search = ?, scroll_zoom = ?, pin_tint = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&i.name).bind(&slug).bind(&i.status).bind(&i.style).bind(i.height).bind(i.zoom).bind(&i.center_lat).bind(&i.center_lng).bind(&i.source)
    .bind(&i.source_filter).bind(i.show_list as i64).bind(i.search as i64).bind(i.scroll_zoom as i64).bind(&i.pin_tint).bind(dates::now_db()).bind(id)
    .execute(pool)
    .await
    .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM map_places WHERE map_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM maps WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// A copy with its places, as a draft.
pub async fn duplicate(pool: &Db, id: &str) -> Result<Option<String>> {
    let Some(m) = find(pool, id).await? else { return Ok(None) };
    let input = MapInput {
        name: format!("{} (copy)", m.name),
        slug: format!("{}-copy", m.slug),
        status: "draft".into(),
        style: m.style.clone(),
        height: m.height,
        zoom: m.zoom,
        center_lat: m.center_lat.clone(),
        center_lng: m.center_lng.clone(),
        source: m.source.clone(),
        source_filter: m.source_filter.clone(),
        show_list: m.show_list != 0,
        search: m.search != 0,
        scroll_zoom: m.scroll_zoom != 0,
        pin_tint: m.pin_tint.clone(),
    };
    let new_id = create(pool, &input).await?;
    for p in places(pool, id).await {
        let pi = PlaceInput {
            title: p.title, latitude: p.latitude, longitude: p.longitude, address: p.address, description: p.description,
            url: p.url, phone: p.phone, image: p.image, tint: p.tint, category: p.category,
        };
        save_place(pool, None, &new_id, &pi).await?;
    }
    Ok(Some(new_id))
}

/// `map id → number of places`.
pub async fn place_counts(pool: &Db) -> std::collections::HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT map_id, COUNT(*) FROM map_places GROUP BY map_id").fetch_all(pool).await.unwrap_or_default().into_iter().collect()
}

pub async fn places(pool: &Db, map_id: &str) -> Vec<Place> {
    sqlx::query_as::<_, Place>(&format!("SELECT {PLACE_COLS} FROM map_places WHERE map_id = ? ORDER BY sort_order, title"))
        .bind(map_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn place(pool: &Db, id: &str) -> Option<Place> {
    sqlx::query_as::<_, Place>(&format!("SELECT {PLACE_COLS} FROM map_places WHERE id = ?")).bind(id).fetch_optional(pool).await.ok().flatten()
}

pub async fn save_place(pool: &Db, id: Option<&str>, map_id: &str, i: &PlaceInput) -> Result<String> {
    let now = dates::now_db();
    let id = match id {
        Some(id) => {
            sqlx::query("UPDATE map_places SET title = ?, latitude = ?, longitude = ?, address = ?, description = ?, url = ?, phone = ?, image = ?, tint = ?, category = ?, updated_at = ? WHERE id = ? AND map_id = ?")
                .bind(&i.title).bind(&i.latitude).bind(&i.longitude).bind(&i.address).bind(&i.description).bind(&i.url).bind(&i.phone).bind(&i.image).bind(&i.tint)
                .bind(&i.category).bind(&now).bind(id).bind(map_id)
                .execute(pool)
                .await
                .map_err(dberr)?;
            id.to_string()
        }
        None => {
            let id = ids::new_id();
            let next: i64 = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM map_places WHERE map_id = ?").bind(map_id).fetch_one(pool).await.unwrap_or(0);
            sqlx::query(&format!("INSERT INTO map_places ({PLACE_COLS}, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)"))
                .bind(&id).bind(map_id).bind(&i.title).bind(&i.latitude).bind(&i.longitude).bind(&i.address).bind(&i.description).bind(&i.url).bind(&i.phone)
                .bind(&i.image).bind(&i.tint).bind(&i.category).bind(next).bind(&now).bind(&now)
                .execute(pool)
                .await
                .map_err(dberr)?;
            id
        }
    };
    sqlx::query("UPDATE maps SET updated_at = ? WHERE id = ?").bind(&now).bind(map_id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

pub async fn delete_place(pool: &Db, map_id: &str, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM map_places WHERE id = ? AND map_id = ?").bind(id).bind(map_id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// Move one place up or down the list.
pub async fn move_place(pool: &Db, map_id: &str, id: &str, up: bool) -> Result<()> {
    let list = places(pool, map_id).await;
    let Some(at) = list.iter().position(|p| p.id == id) else { return Ok(()) };
    let to = if up { at.checked_sub(1) } else { (at + 1 < list.len()).then_some(at + 1) };
    let Some(to) = to else { return Ok(()) };
    let mut order: Vec<&Place> = list.iter().collect();
    order.swap(at, to);
    for (n, p) in order.iter().enumerate() {
        sqlx::query("UPDATE map_places SET sort_order = ? WHERE id = ?").bind(n as i64).bind(&p.id).execute(pool).await.map_err(dberr)?;
    }
    crate::content::touch();
    Ok(())
}

// ---------------------------------------------------------------------------
// pins from the apps
// ---------------------------------------------------------------------------

/// A located thing from an app. `slug` is the app's; the caller builds its
/// address on the site.
#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct SourceRow {
    pub title: String,
    pub slug: String,
    pub latitude: String,
    pub longitude: String,
    pub street: String,
    pub town: String,
    pub phone: String,
    pub image: String,
    pub category: String,
    pub hidden: i64,
}

impl SourceRow {
    /// "14 Willow Lane, Bath" — only the town when the owner hides the rest.
    pub fn address(&self) -> String {
        if self.hidden != 0 {
            return self.town.clone();
        }
        [self.street.trim(), self.town.trim()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(", ")
    }

    /// The pin; `None` without usable coordinates, or when the owner hides
    /// where the place is.
    pub fn pin(&self) -> Option<rules::Pin> {
        if self.hidden != 0 {
            return None;
        }
        let (lat, lng) = rules::coords(&self.latitude, &self.longitude)?;
        Some(rules::Pin { lat, lng, title: self.title.clone(), address: self.address(), phone: self.phone.clone(), image: self.image.clone(), category: self.category.clone(), ..rules::Pin::default() })
    }
}

/// Located rows for `source`, at most 500. `filter` narrows to a category
/// (listings), a property type or town (properties) or a town (venues).
pub async fn source_rows(pool: &Db, source: &str, filter: &str) -> Vec<SourceRow> {
    let (sql, binds): (&str, usize) = match source {
        "listings" => (
            "SELECT l.title, l.slug, l.latitude, l.longitude, COALESCE(l.address, '') AS street, COALESCE(l.location, '') AS town, \
             COALESCE(l.phone, '') AS phone, COALESCE(l.image, '') AS image, COALESCE(c.name, '') AS category, 0 AS hidden \
             FROM directory_listings l LEFT JOIN directory_categories c ON c.id = l.category_id \
             WHERE l.status = 'published' AND l.latitude <> '' AND l.longitude <> '' AND (? = '' OR c.slug = ?) ORDER BY l.featured DESC, l.title LIMIT 500",
            2,
        ),
        "properties" => (
            "SELECT p.title, p.slug, p.latitude, p.longitude, p.address AS street, p.city AS town, \
             '' AS phone, COALESCE(p.image, '') AS image, COALESCE(t.name, '') AS category, p.hide_address AS hidden \
             FROM properties p LEFT JOIN property_types t ON t.id = p.type_id \
             WHERE p.status = 'published' AND p.latitude <> '' AND p.longitude <> '' AND (? = '' OR t.slug = ? OR LOWER(p.city) = ?) ORDER BY p.featured DESC, p.title LIMIT 500",
            3,
        ),
        "venues" => (
            "SELECT name AS title, slug, latitude, longitude, address AS street, city AS town, \
             '' AS phone, '' AS image, city AS category, 0 AS hidden FROM event_venues \
             WHERE latitude <> '' AND longitude <> '' AND (? = '' OR LOWER(city) = ?) ORDER BY name LIMIT 500",
            2,
        ),
        _ => return Vec::new(),
    };
    let mut q = sqlx::query_as::<_, SourceRow>(sql);
    let f = filter.trim().to_lowercase();
    for n in 0..binds {
        q = q.bind(if n == 2 { f.replace('-', " ") } else { f.clone() });
    }
    q.fetch_all(pool).await.unwrap_or_else(|e| {
        tracing::warn!("maps: reading {source} failed: {e}");
        Vec::new()
    })
}

/// The categories a source can be narrowed to: (slug, name).
pub async fn source_filters(pool: &Db, source: &str) -> Vec<(String, String)> {
    let sql = match source {
        "listings" => "SELECT slug, name FROM directory_categories ORDER BY name",
        "properties" => "SELECT slug, name FROM property_types ORDER BY name",
        "venues" => "SELECT DISTINCT LOWER(city), city FROM event_venues WHERE city <> '' ORDER BY city",
        _ => return Vec::new(),
    };
    sqlx::query_as::<_, (String, String)>(sql).fetch_all(pool).await.unwrap_or_default()
}
