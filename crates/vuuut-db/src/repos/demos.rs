//! Tools → Dummy content: the record of what was generated, and removal.
//!
//! Generated content is ordinary content — it is inserted through the same
//! repos as anything a person writes. What makes it a dummy is a row here:
//! `dummy_items` names each generated thing and the fingerprint it had when
//! it was made (a content hash or a menu link's label).
//!
//! Removal follows one rule: **delete only what is still exactly as
//! generated**. An item is kept, and stops being tracked, when
//!
//! * it has been edited since (its fingerprint no longer matches),
//! * the site's own content now depends on it — a tag or author used by a
//!   post that is not a dummy, a product somebody ordered, a member with a
//!   billing account,
//!
//! because at that point it is somebody's work, not demonstration material.
//! Something already deleted by hand is simply forgotten.

use crate::repos;
use crate::{Db, SettingsCache};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use vuuut_core::demos::Kind;
use vuuut_core::{dates, ids, Result, VuuutError};

fn dberr(e: sqlx::Error) -> VuuutError {
    VuuutError::Db(e.to_string())
}

/// The table a kind's rows live in. Navigation lives in `settings`.
fn table(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Tags => Some("tags"),
        Kind::Users => Some("users"),
        Kind::Posts | Kind::Pages => Some("posts"),
        Kind::Members => Some("members"),
        Kind::Products => Some("ecom_products"),
        Kind::ListingCategories => Some("categories"),
        Kind::Listings => Some("directory_listings"),
        Kind::Courses => Some("lms_courses"),
        Kind::CourseCategories => Some("categories"),
        Kind::Services => Some("booking_services"),
        Kind::ServiceCategories => Some("categories"),
        Kind::BookingStaff => Some("people_roles"),
        Kind::Navigation => None,
    }
}

// ---------------------------------------------------------------------------
// Recording
// ---------------------------------------------------------------------------

pub async fn create_batch(pool: &Db, label: &str, summary: &str, created_by: &str) -> Result<String> {
    let id = ids::new_id();
    sqlx::query("INSERT INTO dummy_batches (id, label, summary, created_by, created_at) VALUES (?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(label)
        .bind(summary)
        .bind(created_by)
        .bind(dates::now_db())
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(id)
}

/// Record a generated row, fingerprinted as it is now. Call it after every
/// write the generator makes to the row, or the first removal will think it
/// was edited.
pub async fn record(pool: &Db, batch_id: &str, kind: Kind, item_id: &str) -> Result<()> {
    let fingerprint = current_fingerprint(pool, kind, item_id)
        .await?
        .ok_or_else(|| VuuutError::Internal("Generated item is missing".into()))?;
    record_with(pool, batch_id, kind, item_id, &fingerprint).await
}

/// Record with a fingerprint the caller already knows — a menu link's label.
pub async fn record_with(pool: &Db, batch_id: &str, kind: Kind, item_id: &str, fingerprint: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO dummy_items (id, batch_id, kind, item_id, fingerprint, created_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(ids::new_id())
    .bind(batch_id)
    .bind(kind.key())
    .bind(item_id)
    .bind(fingerprint)
    .bind(dates::now_db())
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(())
}

/// Older batches stored the timestamp alone. Keep that format readable.
async fn legacy_fingerprint(pool: &Db, kind: Kind, id: &str) -> Result<Option<String>> {
    let Some(table) = table(kind) else { return Ok(None) };
    sqlx::query_scalar::<_, Option<String>>(&format!("SELECT updated_at FROM {table} WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map(|row| row.map(Option::unwrap_or_default))
        .map_err(dberr)
}

/// Timestamps have second precision. Compare persisted content as well, so
/// an edit made during the same second still takes ownership of the item.
async fn current_fingerprint(pool: &Db, kind: Kind, id: &str) -> Result<Option<String>> {
    let value = match kind {
        Kind::Tags => repos::tags::find_by_id(pool, id).await?.map(|tag| json!(tag)),
        Kind::Members => repos::members::find(pool, id).await?.map(|member| json!(member)),
        Kind::Users => {
            let Some(user) = repos::users::find_by_id(pool, id).await? else { return Ok(None) };
            Some(json!([user, repos::users::role_name(pool, id).await?]))
        }
        Kind::Posts | Kind::Pages => {
            let Some(post) = repos::posts::find_by_id(pool, id).await? else { return Ok(None) };
            let authors = sqlx::query_scalar::<_, String>(
                "SELECT author_id FROM posts_authors WHERE post_id = ? ORDER BY sort_order, id",
            )
            .bind(id)
            .fetch_all(pool)
            .await
            .map_err(dberr)?;
            let tags = sqlx::query_scalar::<_, String>(
                "SELECT tag_id FROM posts_tags WHERE post_id = ? ORDER BY sort_order, id",
            )
            .bind(id)
            .fetch_all(pool)
            .await
            .map_err(dberr)?;
            Some(json!([post, authors, tags]))
        }
        Kind::Products => {
            let Some(product) = repos::ecom::find_product(pool, id).await? else { return Ok(None) };
            Some(json!([product, repos::ecom::read_variants(pool, id).await?]))
        }
        Kind::ListingCategories => sqlx::query_as::<_, (String, String, String, String, String, i64, String)>(
            "SELECT name, slug, description, tint, image, sort_order, updated_at FROM categories WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?
        .map(|row| json!([row.0, row.1, row.2, row.3, row.4, row.5, row.6])),
        Kind::Listings => {
            let Some(l) = repos::directory::find(pool, id).await? else { return Ok(None) };
            Some(json!([
                l.updated_at,
                l.status,
                l.title,
                l.description,
                l.description_lexical,
                l.featured,
                l.hours,
                l.image,
                l.gallery,
                l.category_id,
                l.website,
                l.phone
            ]))
        }
        // Every save through the editors moves `updated_at`; the address and
        // name catch an edit made within the same second.
        Kind::Courses | Kind::CourseCategories | Kind::Services | Kind::ServiceCategories | Kind::BookingStaff => {
            let (table, name) = match kind {
                Kind::Courses => ("lms_courses", "title"),
                Kind::CourseCategories => ("categories", "name"),
                Kind::Services => ("booking_services", "name"),
                Kind::ServiceCategories => ("categories", "name"),
                _ => ("people_roles r JOIN people p ON p.id = r.person_id", "p.name"),
            };
            let cols = if kind == Kind::BookingStaff {
                "r.updated_at, p.slug".to_string()
            } else {
                "updated_at, slug".to_string()
            };
            let key = if kind == Kind::BookingStaff { "r.id" } else { "id" };
            sqlx::query_as::<_, (String, String, String)>(&format!(
                "SELECT {cols}, {name} FROM {table} WHERE {key} = ?"
            ))
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?
            .map(|row| json!([row.0, row.1, row.2]))
        }
        Kind::Navigation => None,
    };
    Ok(value.map(|value| format!("v1:{}", hex::encode(Sha256::digest(value.to_string())))))
}

// ---------------------------------------------------------------------------
// Writes the other repos have no function for
// ---------------------------------------------------------------------------

/// A bio and location for a generated author.
/// The `kind` of a [`dummy_items`] row that is one record a tool's own
/// sample loader made; its `item_id` is `table:id`.
pub const TOOL_ROW: &str = "tool_row";

/// The ids in every tool table, taken before a tool's sample loader runs.
pub struct ToolRowsBefore(HashMap<String, HashSet<String>>);

/// Where [`ToolRowsBefore`] keeps the member ids (not a table name).
const MEMBERS_KEY: &str = " members";

pub async fn tool_rows_before(pool: &Db) -> Result<ToolRowsBefore> {
    let mut seen = HashMap::new();
    for (table, has_id, _) in crate::snapshot::tool_table_shapes(pool).await? {
        if !has_id {
            continue;
        }
        if let Some(ids) = table_ids(pool, &table).await {
            seen.insert(table, ids.into_iter().collect());
        }
    }
    // Tool samples sign up demo members (students, forum posters…); they
    // are core rows, not tool rows, so they are compared separately.
    if let Some(ids) = table_ids(pool, "members").await {
        seen.insert(MEMBERS_KEY.to_string(), ids.into_iter().collect());
    }
    Ok(ToolRowsBefore(seen))
}

/// A table's ids as text (a few settings tables count theirs as integers).
async fn table_ids(pool: &Db, table: &str) -> Option<Vec<String>> {
    match sqlx::query_scalar::<_, String>(&format!(
        "SELECT CAST(id AS CHAR) FROM {}",
        crate::snapshot::quote_table(table)
    ))
    .fetch_all(pool)
    .await
    {
        Ok(ids) => Some(ids),
        Err(e) => {
            tracing::warn!("demo content: cannot list the ids of {table}: {e}");
            None
        }
    }
}

/// Record every tool row that appeared since `before` in `batch_id`, so
/// removing the batch removes the sample. Returns how many were recorded.
pub async fn record_tool_rows(pool: &Db, batch_id: &str, before: &ToolRowsBefore) -> Result<usize> {
    let mut n = 0;
    for (table, has_id, _) in crate::snapshot::tool_table_shapes(pool).await? {
        if !has_id {
            continue;
        }
        // A table that could not be read before is not compared now.
        let Some(old) = before.0.get(&table) else { continue };
        let Some(ids) = table_ids(pool, &table).await else { continue };
        for id in ids.into_iter().filter(|id| !old.contains(id)) {
            sqlx::query("INSERT INTO dummy_items (id, batch_id, kind, item_id, fingerprint, created_at) VALUES (?, ?, ?, ?, '', ?)")
                .bind(ids::new_id())
                .bind(batch_id)
                .bind(TOOL_ROW)
                .bind(format!("{table}:{id}"))
                .bind(dates::now_db())
                .execute(pool)
                .await
                .map_err(dberr)?;
            n += 1;
        }
    }
    // Members the sample signed up, recorded as ordinary demo members, so
    // removal judges them like generated ones (kept if edited since).
    if let (Some(old), Some(ids)) = (before.0.get(MEMBERS_KEY), table_ids(pool, "members").await) {
        for id in ids.into_iter().filter(|id| !old.contains(id)) {
            record(pool, batch_id, Kind::Members, &id).await?;
            n += 1;
        }
    }
    Ok(n)
}

// ---------------------------------------------------------------------------
// Settings a demo changed
// ---------------------------------------------------------------------------

/// The `kind` of a [`dummy_items`] row that is one setting (or one part of
/// an object or menu-list setting) a demo changed. Its `item_id` is the path
/// (`mega_menu_primary`, `custom_theme_settings|halyard|logos`,
/// `navigation_extra|footer`) and its `detail` holds the value before and
/// after as `{"had": bool, "before": …, "after": …}`.
pub const SETTING: &str = "setting";

/// Kept link by link as [`Kind::Navigation`] items instead: a site's own
/// links added in between must survive the removal.
const PER_LINK_SETTINGS: &[&str] = &["navigation", "secondary_navigation"];

/// Every setting as it was before a demo ran.
pub struct SettingsBefore(HashMap<String, Value>);

async fn all_settings(pool: &Db) -> Result<HashMap<String, Value>> {
    let sql = format!("SELECT `key`, value, type FROM ({}) s", crate::settings_store::READ_ALL);
    let rows = sqlx::query_as::<_, (String, crate::types::Text, String)>(&sql).fetch_all(pool).await.map_err(dberr)?;
    Ok(rows
        .into_iter()
        .map(|(key, value, typ)| {
            let value = value.0;
            let typed = match typ.as_str() {
                "boolean" => Value::Bool(matches!(value.as_str(), "true" | "1")),
                "number" => value
                    .parse::<i64>()
                    .map(Value::from)
                    .or_else(|_| value.parse::<f64>().map(Value::from))
                    .unwrap_or(Value::String(value)),
                "array" | "object" => serde_json::from_str(&value).unwrap_or(Value::String(value)),
                _ => Value::String(value),
            };
            (key, typed)
        })
        .collect())
}

pub async fn settings_before(pool: &Db) -> Result<SettingsBefore> {
    Ok(SettingsBefore(all_settings(pool).await?))
}

/// One change: its path, whether the part existed before, and both values.
type Change = (String, bool, Value, Value);

/// The changes between two values of one setting, as narrowly as possible:
/// object settings key by key, lists of `{slug, …}` (extra menus) entry by
/// entry, anything else whole.
fn diff_value(path: &str, before: Option<&Value>, after: Option<&Value>, depth: u8, out: &mut Vec<Change>) {
    if before == after {
        return;
    }
    match (before, after) {
        (Some(Value::Object(b)), Some(Value::Object(a))) if depth < 3 => {
            for key in b.keys().chain(a.keys().filter(|k| !b.contains_key(*k))) {
                diff_value(&format!("{path}|{key}"), b.get(key), a.get(key), depth + 1, out);
            }
        }
        (Some(b), Some(a))
            if depth == 0
                && slug_list(a).is_some()
                && slug_list(b).is_some()
                && !(slug_list(a).unwrap().is_empty() && slug_list(b).unwrap().is_empty()) =>
        {
            let (b, a) = (slug_list(b).unwrap(), slug_list(a).unwrap());
            let find = |list: &[Value], slug: &str| list.iter().find(|e| e["slug"].as_str() == Some(slug)).cloned();
            let mut all: Vec<String> =
                b.iter().chain(a.iter()).filter_map(|e| e["slug"].as_str().map(str::to_string)).collect();
            all.dedup();
            let mut seen = HashSet::new();
            for slug in all.into_iter().filter(|s| seen.insert(s.clone())) {
                let (was, now) = (find(&b, &slug), find(&a, &slug));
                if was != now {
                    out.push((
                        format!("{path}|=#{slug}"),
                        was.is_some(),
                        was.unwrap_or(Value::Null),
                        now.unwrap_or(Value::Null),
                    ));
                }
            }
        }
        _ => out.push((
            path.to_string(),
            before.is_some(),
            before.cloned().unwrap_or(Value::Null),
            after.cloned().unwrap_or(Value::Null),
        )),
    }
}

/// A list of `{slug, …}` entries (extra menus); an empty or unset value
/// counts as an empty list. `None` for anything else.
fn slug_list(v: &Value) -> Option<Vec<Value>> {
    match v {
        Value::Null => Some(Vec::new()),
        Value::String(s) if s.trim().is_empty() || s.trim() == "[]" => Some(Vec::new()),
        Value::Array(list) if list.iter().all(|e| e.get("slug").and_then(Value::as_str).is_some()) => {
            Some(list.clone())
        }
        _ => None,
    }
}

/// Record every setting that changed since `before` in `batch_id`, so
/// removing the batch puts it back. Returns how many were recorded.
pub async fn record_settings(pool: &Db, batch_id: &str, before: &SettingsBefore) -> Result<usize> {
    let after = all_settings(pool).await?;
    let mut changes = Vec::new();
    for (key, now) in &after {
        if PER_LINK_SETTINGS.contains(&key.as_str()) {
            continue;
        }
        diff_value(key, before.0.get(key), Some(now), 0, &mut changes);
    }
    for (path, had, was, now) in &changes {
        sqlx::query("INSERT INTO dummy_items (id, batch_id, kind, item_id, fingerprint, detail, created_at) VALUES (?, ?, ?, ?, '', ?, ?)")
            .bind(ids::new_id())
            .bind(batch_id)
            .bind(SETTING)
            .bind(path)
            .bind(json!({ "had": had, "before": was, "after": now }).to_string())
            .bind(dates::now_db())
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(changes.len())
}

/// Put one recorded setting back, if it still holds what the demo wrote.
async fn restore_setting(pool: &Db, settings: &SettingsCache, path: &str, detail: &str) -> Result<Outcome> {
    let Ok(detail) = serde_json::from_str::<Value>(detail) else { return Ok(Outcome::Gone) };
    let had = detail["had"].as_bool().unwrap_or(true);
    let (before, after) = (&detail["before"], &detail["after"]);
    let mut parts = path.split('|');
    let Some(key) = parts.next() else { return Ok(Outcome::Gone) };
    let rest: Vec<&str> = parts.collect();
    let Some(mut root) = settings.get(key) else { return Ok(Outcome::Gone) };

    let outcome = if rest.is_empty() {
        if &root != after {
            return Ok(if root == *before { Outcome::Gone } else { Outcome::Kept });
        }
        root = before.clone();
        Outcome::Deleted
    } else if let Some(slug) = rest.last().and_then(|p| p.strip_prefix("=#")) {
        let Some(mut list) = slug_list(&root) else { return Ok(Outcome::Gone) };
        let at = list.iter().position(|e| e["slug"].as_str() == Some(slug));
        let done = match at {
            None => return Ok(Outcome::Gone),
            Some(i) if list[i] == *after => {
                if had {
                    list[i] = before.clone();
                } else {
                    list.remove(i);
                }
                Outcome::Deleted
            }
            Some(_) => return Ok(Outcome::Kept),
        };
        root = Value::Array(list);
        done
    } else {
        // an object path: walk to the parent of the leaf
        let (leaf, parents) = rest.split_last().expect("not empty");
        let mut node = &mut root;
        for p in parents {
            match node.get_mut(*p) {
                Some(next) => node = next,
                None => return Ok(Outcome::Gone),
            }
        }
        let Some(obj) = node.as_object_mut() else { return Ok(Outcome::Gone) };
        match obj.get(*leaf) {
            Some(v) if v == after => {
                if had {
                    obj.insert(leaf.to_string(), before.clone());
                } else {
                    obj.remove(*leaf);
                }
                Outcome::Deleted
            }
            None => return Ok(Outcome::Gone),
            Some(_) => return Ok(Outcome::Kept),
        }
    };
    if let Err(e) = settings.set(pool, key, &root).await {
        tracing::warn!("demo content: could not put the setting {key} back: {e}");
        return Ok(Outcome::Kept);
    }
    Ok(outcome)
}

/// The `kind` of a `dummy_items` row that is the post or page every new site
/// starts with, made a draft because a theme's demo came in. Its `detail` is
/// the address it had, so removing the demo puts it back.
const STARTER: &str = "starter";

/// Take the post a new site starts with off the site, if nobody has edited
/// it: among a demo's posts it would be the newest and lead the home page.
pub async fn set_starter_post_aside(pool: &Db, batch_id: &str) -> Result<bool> {
    let id: Option<String> = sqlx::query_scalar("SELECT id FROM posts WHERE slug = 'coming-soon' AND type = 'post'")
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    match id {
        Some(id) => set_starter_aside(pool, batch_id, &id, false).await,
        None => Ok(false),
    }
}

/// Make a post or page that is still as a new site had it a draft, and with
/// `free` give up its address too. Says whether it did: anything edited since
/// is somebody's own and is left alone.
pub async fn set_starter_aside(pool: &Db, batch_id: &str, id: &str, free: bool) -> Result<bool> {
    let row: Option<(String, Option<crate::types::Text>, Option<crate::types::Text>)> =
        sqlx::query_as("SELECT slug, markdown, lexical FROM posts WHERE id = ? AND status = 'published'")
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?;
    let Some((slug, Some(markdown), lexical)) = row else { return Ok(false) };
    let untouched = [crate::seed::STARTER_POST, crate::seed::STARTER_PAGE].contains(&markdown.0.as_str());
    if !untouched || lexical.is_some_and(|l| !l.0.is_empty()) {
        return Ok(false);
    }
    let address = if free { format!("{slug}-{}", &id[id.len().saturating_sub(6)..]) } else { slug.clone() };
    sqlx::query("UPDATE posts SET status = 'draft', slug = ? WHERE id = ?")
        .bind(address)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    sqlx::query("INSERT INTO dummy_items (id, batch_id, kind, item_id, fingerprint, detail, created_at) VALUES (?, ?, ?, ?, '', ?, ?)")
        .bind(ids::new_id())
        .bind(batch_id)
        .bind(STARTER)
        .bind(id)
        .bind(slug)
        .bind(dates::now_db())
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(true)
}

/// Publish it again at its address, unless it was edited or published in the
/// meantime, or the address is somebody else's now.
async fn put_starter_back(pool: &Db, id: &str, slug: &str) -> Result<()> {
    let row: Option<(Option<crate::types::Text>, Option<crate::types::Text>, String)> =
        sqlx::query_as("SELECT markdown, lexical, type FROM posts WHERE id = ? AND status = 'draft'")
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?;
    let Some((Some(markdown), lexical, post_type)) = row else { return Ok(()) };
    let untouched = [crate::seed::STARTER_POST, crate::seed::STARTER_PAGE].contains(&markdown.0.as_str());
    let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM posts WHERE slug = ? AND type = ? AND id <> ?")
        .bind(slug)
        .bind(post_type)
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(dberr)?;
    if !untouched || taken > 0 || lexical.is_some_and(|l| !l.0.is_empty()) {
        return Ok(());
    }
    sqlx::query("UPDATE posts SET status = 'published', slug = ? WHERE id = ?")
        .bind(slug)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// Core tables a demo may add rows to that no [`Kind`] covers: membership
/// tiers, their benefits and the links between them. Recorded as tool rows.
const CORE_ROW_TABLES: &[&str] = &["products_benefits", "benefits", "products"];

/// Record one row a demo made in a table of [`CORE_ROW_TABLES`].
pub async fn record_row(pool: &Db, batch_id: &str, table: &str, id: &str) -> Result<()> {
    debug_assert!(CORE_ROW_TABLES.contains(&table));
    sqlx::query(
        "INSERT INTO dummy_items (id, batch_id, kind, item_id, fingerprint, created_at) VALUES (?, ?, ?, ?, '', ?)",
    )
    .bind(ids::new_id())
    .bind(batch_id)
    .bind(TOOL_ROW)
    .bind(format!("{table}:{id}"))
    .bind(dates::now_db())
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(())
}

/// Delete the recorded tool rows: first the rows of id-less link tables that
/// point at them (any `*_id` column), then the rows themselves, in passes so
/// a child is gone before its parent whatever order they were recorded in.
async fn remove_tool_rows(pool: &Db, rows: &[(String, String)]) -> Result<i64> {
    if rows.is_empty() {
        return Ok(0);
    }
    let shapes = crate::snapshot::tool_table_shapes(pool).await?;
    let mut known: HashSet<&str> = shapes.iter().filter(|(_, has_id, _)| *has_id).map(|(t, _, _)| t.as_str()).collect();
    known.extend(CORE_ROW_TABLES);
    let all_ids: Vec<&str> = rows.iter().map(|(_, id)| id.as_str()).collect();
    for (table, has_id, refs) in &shapes {
        if *has_id {
            continue;
        }
        for col in refs {
            for chunk in all_ids.chunks(200) {
                let marks = vec!["?"; chunk.len()].join(",");
                let sql = format!("DELETE FROM {} WHERE {col} IN ({marks})", crate::snapshot::quote_table(table));
                let mut del = sqlx::query(&sql);
                for id in chunk {
                    del = del.bind(*id);
                }
                del.execute(pool).await.map_err(dberr)?;
            }
        }
    }
    let mut left: Vec<&(String, String)> = rows.iter().filter(|(t, _)| known.contains(t.as_str())).collect();
    let mut deleted = 0;
    for _ in 0..6 {
        let mut retry = Vec::new();
        for row in left {
            let sql = format!("DELETE FROM {} WHERE id = ?", crate::snapshot::quote_table(&row.0));
            match sqlx::query(&sql).bind(&row.1).execute(pool).await {
                Ok(r) => deleted += r.rows_affected() as i64,
                Err(_) => retry.push(row),
            }
        }
        if retry.is_empty() {
            return Ok(deleted);
        }
        left = retry;
    }
    tracing::warn!("demo content: {} tool records could not be removed", left.len());
    Ok(deleted)
}

pub async fn set_user_profile(pool: &Db, id: &str, bio: &str, location: &str) -> Result<()> {
    sqlx::query("UPDATE users SET bio = ?, location = ? WHERE id = ?")
        .bind(bio)
        .bind(location)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// A profile picture for an author a theme demo brings.
pub async fn set_user_image(pool: &Db, id: &str, url: &str) -> Result<()> {
    sqlx::query("UPDATE users SET profile_image = ? WHERE id = ?")
        .bind(url)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// A free member who is never emailed. `email_disabled` is what keeps every
/// newsletter and automation away from the address, on top of it being at a
/// domain that accepts no mail. Returns `None` when the address is taken.
pub async fn insert_member(pool: &Db, name: &str, email: &str, created_at: &str) -> Result<Option<String>> {
    let id = ids::new_id();
    let res = sqlx::query(
        "INSERT INTO members (id, uuid, transient_id, email, name, note, status, email_disabled, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, 'Demo content', 'free', 1, ?, ?)",
    )
    .bind(&id)
    .bind(ids::uuid_v4())
    .bind(ids::uuid_v4())
    .bind(email)
    .bind(name)
    .bind(created_at)
    .bind(created_at)
    .execute(pool)
    .await;
    match res {
        Ok(_) => Ok(Some(id)),
        // A unique-address clash is the one expected failure; it is skipped.
        Err(e) if e.to_string().to_ascii_lowercase().contains("unique") || e.to_string().contains("Duplicate") => {
            Ok(None)
        }
        Err(e) => Err(dberr(e)),
    }
}

/// Up to `limit` of the site's public tags, for posts generated without tags
/// of their own.
pub async fn public_tag_ids(pool: &Db, limit: i64) -> Vec<String> {
    sqlx::query_scalar::<_, String>("SELECT id FROM tags WHERE visibility = 'public' ORDER BY created_at LIMIT ?")
        .bind(limit)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn public_tag_links(pool: &Db, limit: i64) -> Result<Vec<(String, String)>> {
    sqlx::query_as("SELECT name, slug FROM tags WHERE visibility = 'public' AND name IS NOT NULL AND slug IS NOT NULL ORDER BY created_at, id LIMIT ?")
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(dberr)
}

// ---------------------------------------------------------------------------
// Reading
// ---------------------------------------------------------------------------

pub struct Batch {
    pub id: String,
    pub label: String,
    pub summary: String,
    pub created_by: Option<String>,
    pub created_at: String,
    /// How many of each kind this batch still tracks.
    pub remaining: Vec<(Kind, i64)>,
    /// Records a tool's own sample loader made (an institute, an events
    /// programme…), tracked row by row; see [`record_tool_rows`].
    pub tool_rows: i64,
    /// Settings it changed (see [`record_settings`]) and a new site's own
    /// post and page, put back on removal.
    pub settings: i64,
}

impl Batch {
    pub fn total(&self) -> i64 {
        self.remaining.iter().map(|(_, n)| n).sum::<i64>() + self.tool_rows + self.settings
    }
}

/// Every batch that still tracks something, newest first, with the author's
/// name in place of their id.
pub async fn batches(pool: &Db) -> Vec<Batch> {
    let rows = sqlx::query_as::<_, (String, String, String, Option<String>, String)>(
        "SELECT b.id, b.label, b.summary, u.name, b.created_at FROM dummy_batches b \
         LEFT JOIN users u ON u.id = b.created_by ORDER BY b.created_at DESC",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let counts = sqlx::query_as::<_, (String, String, i64)>(
        "SELECT batch_id, kind, COUNT(*) FROM dummy_items GROUP BY batch_id, kind",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    rows.into_iter()
        .map(|(id, label, summary, created_by, created_at)| {
            let mut remaining: Vec<(Kind, i64)> = counts
                .iter()
                .filter(|(b, _, _)| *b == id)
                .filter_map(|(_, k, n)| Kind::from_key(k).map(|k| (k, *n)))
                .collect();
            remaining.sort_by_key(|(k, _)| *k);
            let tool_rows = counts.iter().filter(|(b, k, _)| *b == id && k == TOOL_ROW).map(|(_, _, n)| *n).sum();
            let settings =
                counts.iter().filter(|(b, k, _)| *b == id && (k == SETTING || k == STARTER)).map(|(_, _, n)| *n).sum();
            Batch { id, label, summary, created_by, created_at, remaining, tool_rows, settings }
        })
        .filter(|b| b.total() > 0)
        .collect()
}

/// How many of each kind are tracked across every batch.
pub async fn totals(pool: &Db) -> Vec<(Kind, i64)> {
    let mut out: Vec<(Kind, i64)> =
        sqlx::query_as::<_, (String, i64)>("SELECT kind, COUNT(*) FROM dummy_items GROUP BY kind")
            .fetch_all(pool)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(k, n)| Kind::from_key(&k).map(|k| (k, n)))
            .collect();
    out.sort_by_key(|(k, _)| *k);
    out
}

pub async fn batch_exists(pool: &Db, id: &str) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM dummy_batches WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
        > 0
}

// ---------------------------------------------------------------------------
// Removal
// ---------------------------------------------------------------------------

/// What a removal did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Removal {
    pub deleted: i64,
    /// Edited or depended on, so left in place as ordinary content.
    pub kept: i64,
    /// Already deleted by hand.
    pub gone: i64,
}

struct Item {
    id: String,
    kind: Kind,
    item_id: String,
    fingerprint: String,
}

/// The order removal goes in: what depends on others first, so a tag is
/// judged after the dummy posts that used it are gone.
const REMOVAL_ORDER: [Kind; vuuut_core::demos::KINDS] = [
    Kind::Posts,
    Kind::Pages,
    // A course before its store product and its demo students.
    Kind::Courses,
    Kind::Products,
    Kind::Listings,
    Kind::ListingCategories,
    Kind::CourseCategories,
    // Services (and their sample bookings) before the team and categories.
    Kind::Services,
    Kind::BookingStaff,
    Kind::ServiceCategories,
    Kind::Members,
    Kind::Navigation,
    Kind::Tags,
    Kind::Users,
];

/// Remove one batch's demo content, or every batch's when `batch` is `None`.
pub async fn remove(pool: &Db, settings: &SettingsCache, batch: Option<&str>) -> Result<Removal> {
    let rows = match batch {
        Some(b) => sqlx::query_as::<_, (String, String, String, String, Option<crate::types::Text>)>("SELECT id, kind, item_id, fingerprint, detail FROM dummy_items WHERE batch_id = ? ORDER BY created_at DESC")
            .bind(b)
            .fetch_all(pool)
            .await,
        None => sqlx::query_as::<_, (String, String, String, String, Option<crate::types::Text>)>("SELECT id, kind, item_id, fingerprint, detail FROM dummy_items ORDER BY created_at DESC")
            .fetch_all(pool)
            .await,
    }
    .map_err(dberr)?;
    // `detail` is MEDIUMTEXT on MySQL, read through `Text`.
    let rows: Vec<(String, String, String, String, Option<String>)> =
        rows.into_iter().map(|(id, kind, item, fp, detail)| (id, kind, item, fp, detail.map(|t| t.0))).collect();
    let tool_rows: Vec<(String, (String, String))> = rows
        .iter()
        .filter(|(_, kind, _, _, _)| kind == TOOL_ROW)
        .filter_map(|(id, _, item_id, _, _)| {
            item_id.split_once(':').map(|(t, r)| (id.clone(), (t.to_string(), r.to_string())))
        })
        .collect();
    // Newest first, so two demos that changed the same setting unwind in
    // reverse and the site ends up as it was before the first.
    let changed_settings: Vec<(String, String, String)> = rows
        .iter()
        .filter(|(_, kind, _, _, _)| kind == SETTING)
        .map(|(id, _, path, _, detail)| (id.clone(), path.clone(), detail.clone().unwrap_or_default()))
        .collect();
    let starters: Vec<(String, String, String)> = rows
        .iter()
        .filter(|(_, kind, _, _, _)| kind == STARTER)
        .map(|(id, _, post, _, detail)| (id.clone(), post.clone(), detail.clone().unwrap_or_default()))
        .collect();
    let items: Vec<Item> = rows
        .into_iter()
        .filter_map(|(id, kind, item_id, fingerprint, _)| {
            Kind::from_key(&kind).map(|kind| Item { id, kind, item_id, fingerprint })
        })
        .collect();

    let mut out = Removal::default();
    // A tool's own sample (an institute, an events programme) goes whole:
    // its records are not fingerprinted, so edits do not keep them.
    let targets: Vec<(String, String)> = tool_rows.iter().map(|(_, r)| r.clone()).collect();
    out.deleted += remove_tool_rows(pool, &targets).await?;
    for (item, _) in &tool_rows {
        sqlx::query("DELETE FROM dummy_items WHERE id = ?").bind(item).execute(pool).await.map_err(dberr)?;
    }
    for kind in REMOVAL_ORDER {
        for item in items.iter().filter(|i| i.kind == kind) {
            let outcome = if kind == Kind::Navigation {
                remove_menu_link(pool, settings, item).await?
            } else {
                remove_row(pool, item).await?
            };
            match outcome {
                Outcome::Deleted => out.deleted += 1,
                Outcome::Kept => out.kept += 1,
                Outcome::Gone => out.gone += 1,
            }
            // Deleted, kept or gone, it is no longer a dummy to track.
            sqlx::query("DELETE FROM dummy_items WHERE id = ?").bind(&item.id).execute(pool).await.map_err(dberr)?;
        }
    }
    for (id, path, detail) in &changed_settings {
        match restore_setting(pool, settings, path, detail).await? {
            Outcome::Deleted => out.deleted += 1,
            Outcome::Kept => out.kept += 1,
            Outcome::Gone => out.gone += 1,
        }
        sqlx::query("DELETE FROM dummy_items WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    }
    // Last, when the demo's own page has given the address back.
    for (id, post, slug) in &starters {
        put_starter_back(pool, post, slug).await?;
        sqlx::query("DELETE FROM dummy_items WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    }
    sqlx::query("DELETE FROM dummy_batches WHERE id NOT IN (SELECT DISTINCT batch_id FROM dummy_items)")
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(out)
}

enum Outcome {
    Deleted,
    Kept,
    Gone,
}

async fn remove_row(pool: &Db, item: &Item) -> Result<Outcome> {
    let current = if item.fingerprint.starts_with("v1:") {
        current_fingerprint(pool, item.kind, &item.item_id).await?
    } else {
        legacy_fingerprint(pool, item.kind, &item.item_id).await?
    };
    if current.is_none() {
        return Ok(Outcome::Gone);
    }
    // Demo content goes even when it was edited since: removing a demo
    // removes all of it. Only what the site's own records still depend on
    // stays (see `in_use`).
    if in_use(pool, item.kind, &item.item_id).await? {
        return Ok(Outcome::Kept);
    }
    let id = item.item_id.as_str();
    match item.kind {
        Kind::Posts | Kind::Pages => {
            // Its comments go with it, replies and likes included.
            for sql in [
                "DELETE FROM comment_likes WHERE comment_id IN (SELECT id FROM comments WHERE post_id = ?)",
                "DELETE FROM comment_reports WHERE comment_id IN (SELECT id FROM comments WHERE post_id = ?)",
                "UPDATE comments SET parent_id = NULL, in_reply_to_id = NULL WHERE post_id = ?",
                "DELETE FROM comments WHERE post_id = ?",
            ] {
                sqlx::query(sql).bind(id).execute(pool).await.map_err(dberr)?;
            }
            repos::posts::destroy(pool, id).await?
        }
        Kind::Tags => repos::tags::destroy(pool, id).await?,
        Kind::Users => repos::staff::delete_staff(pool, id).await?,
        Kind::Products => {
            repos::ecom::delete_product(pool, id).await?;
        }
        Kind::Listings => repos::directory::delete(pool, id).await?,
        Kind::ListingCategories => repos::directory::delete_category(pool, id).await?,
        Kind::Courses => repos::lms::delete_course(pool, id).await?,
        Kind::CourseCategories => repos::lms::delete_category(pool, id).await?,
        Kind::Services => {
            // Only sample bookings remain here: a real customer's keeps the
            // service (see `in_use`).
            sqlx::query("DELETE FROM booking_bookings WHERE service_id = ?")
                .bind(id)
                .execute(pool)
                .await
                .map_err(dberr)?;
            repos::booking::delete_service(pool, id).await?;
        }
        Kind::BookingStaff => {
            // The team member's Team & People profile was made with them:
            // it goes too, unless another app still has them.
            let person: Option<String> =
                sqlx::query_scalar("SELECT person_id FROM people_roles WHERE app = 'booking' AND id = ?")
                    .bind(id)
                    .fetch_optional(pool)
                    .await
                    .map_err(dberr)?;
            repos::booking::delete_staff(pool, id).await?;
            if let Some(person) = person {
                sqlx::query(
                    "DELETE FROM people WHERE id = ? AND NOT EXISTS (SELECT 1 FROM people_roles WHERE person_id = ?)",
                )
                .bind(&person)
                .bind(&person)
                .execute(pool)
                .await
                .map_err(dberr)?;
            }
        }
        Kind::ServiceCategories => repos::booking::delete_category(pool, id).await?,
        Kind::Members => {
            // Tool rows keyed by the member alone (forum and community
            // profiles, reading state, follows…) have no id of their own to
            // record. Ids are unique across tables, so any `_id` column
            // holding this member's id is about them (`from_id`, `to_id`…).
            for (table, has_id, refs) in crate::snapshot::tool_table_shapes(pool).await? {
                if has_id {
                    continue;
                }
                for col in &refs {
                    let sql = format!("DELETE FROM {} WHERE {col} = ?", crate::snapshot::quote_table(&table));
                    sqlx::query(&sql).bind(id).execute(pool).await.map_err(dberr)?;
                }
            }
            for sql in [
                "DELETE FROM members_newsletters WHERE member_id = ?",
                "DELETE FROM members_labels WHERE member_id = ?",
                "DELETE FROM members WHERE id = ?",
            ] {
                sqlx::query(sql).bind(id).execute(pool).await.map_err(dberr)?;
            }
        }
        Kind::Navigation => {}
    }
    Ok(Outcome::Deleted)
}

/// Any post still using a tag or author survives this removal, even when
/// it belongs to another dummy batch.
async fn in_use(pool: &Db, kind: Kind, id: &str) -> Result<bool> {
    let queries: &[&str] = match kind {
        // Sent as a newsletter: the send history refers to it.
        Kind::Posts | Kind::Pages => &["SELECT COUNT(*) FROM emails WHERE post_id = ?"],
        Kind::Tags => &["SELECT COUNT(*) FROM posts_tags WHERE tag_id = ?"],
        Kind::Users => &["SELECT COUNT(*) FROM posts_authors WHERE author_id = ?"],
        Kind::Products => &[
            "SELECT COUNT(*) FROM ecom_order_items WHERE product_id = ?",
        ],
        Kind::Members => &[
            "SELECT COUNT(*) FROM members_stripe_customers WHERE member_id = ?",
            "SELECT COUNT(*) FROM ecom_customers WHERE member_id = ?",
            "SELECT COUNT(*) FROM lms_enrollments WHERE member_id = ?",
            "SELECT COUNT(*) FROM booking_bookings WHERE member_id = ?",
        ],
        // Enrolled by somebody who is not a demo student.
        Kind::Courses => &["SELECT COUNT(*) FROM lms_enrollments WHERE course_id = ? AND member_id NOT IN (SELECT item_id FROM dummy_items WHERE kind = 'members')"],
        Kind::CourseCategories => &["SELECT COUNT(*) FROM lms_courses WHERE category_id = ?"],
        // Booked by a real customer: sample customers are all @example.com.
        Kind::Services => &["SELECT COUNT(*) FROM booking_bookings WHERE service_id = ? AND email NOT LIKE '%@example.com'"],
        Kind::BookingStaff => &[
            "SELECT COUNT(*) FROM booking_service_staff WHERE staff_id = ?",
            "SELECT COUNT(*) FROM booking_bookings WHERE staff_id = ? AND email NOT LIKE '%@example.com'",
        ],
        Kind::ServiceCategories => &["SELECT COUNT(*) FROM booking_services WHERE category_id = ?"],
        // A category somebody's own listing uses stays.
        Kind::ListingCategories => &["SELECT COUNT(*) FROM directory_listings WHERE category_id = ?"],
        Kind::Listings => &[],
        Kind::Navigation => &[],
    };
    for sql in queries {
        let count = sqlx::query_scalar::<_, i64>(sql).bind(id).fetch_one(pool).await.map_err(dberr)?;
        if count > 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

/// A menu link: `<setting key>|<url>`, fingerprinted by its label. Removed
/// only while a link with that exact label and address is still in the menu.
async fn remove_menu_link(pool: &Db, settings: &SettingsCache, item: &Item) -> Result<Outcome> {
    let Some((key, url)) = item.item_id.split_once('|') else {
        return Ok(Outcome::Gone);
    };
    if !matches!(key, "navigation" | "secondary_navigation") {
        return Ok(Outcome::Gone);
    }
    let Some(Value::Array(links)) = settings.get(key) else {
        return Ok(Outcome::Gone);
    };
    let same_url = |l: &Value| l.get("url").and_then(Value::as_str) == Some(url);
    let exact = |l: &Value| same_url(l) && l.get("label").and_then(Value::as_str) == Some(item.fingerprint.as_str());
    if !links.iter().any(same_url) {
        return Ok(Outcome::Gone);
    }
    if links.iter().filter(|link| exact(link)).count() != 1 {
        return Ok(Outcome::Kept);
    }
    let kept: Vec<Value> = links.into_iter().filter(|l| !exact(l)).collect();
    settings.set(pool, key, &Value::Array(kept)).await?;
    Ok(Outcome::Deleted)
}
