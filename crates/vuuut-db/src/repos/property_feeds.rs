//! Tools → Properties: IDX — feeds, sync runs, the listings feeds bring in,
//! and what members keep: favourites, saved searches and the alerts sent.
//!
//! A feed's listings live in `properties` with `source = 'idx'`, matched on
//! `(feed_id, listing_key)`, so a sync inserts what is new, updates what
//! changed (keeping anything staff set by hand: featured, the agent, the
//! SEO fields) and takes down what the MLS withdrew. Every value is bound.
//! The token is stored for the server's use only; the admin never shows it.

use super::dberr;
use super::properties as props;
use crate::types::Text;
use crate::Db;
use chrono::Utc;
use vuuut_core::property_feeds::{FeedInput, IdxListing};
use vuuut_core::{dates, ids, Result};

// ---------------------------------------------------------------------------
// feeds
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Feed {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub url: String,
    pub token: String,
    pub resource: String,
    pub odata_filter: String,
    pub office_id: String,
    pub mls_name: String,
    pub mls_logo: String,
    #[sqlx(try_from = "crate::types::Text")]
    pub disclaimer: String,
    pub auto_publish: i64,
    pub include_closed: i64,
    pub sync_minutes: i64,
    pub status: String,
    pub last_sync_at: Option<String>,
    pub last_full_at: Option<String>,
    pub last_status: String,
    pub last_message: String,
    pub created_at: String,
}

impl Feed {
    pub fn active(&self) -> bool {
        self.status == "active"
    }
    /// Is a scheduled sync due?
    pub fn due(&self, now: chrono::DateTime<Utc>) -> bool {
        if !self.active() || self.sync_minutes <= 0 {
            return false;
        }
        match self.last_sync_at.as_deref().and_then(dates::from_db_string) {
            Some(t) => (now - t).num_minutes() >= self.sync_minutes,
            None => true,
        }
    }
    /// A full sync (which also takes down what has vanished) at least daily.
    pub fn full_due(&self, now: chrono::DateTime<Utc>) -> bool {
        match self.last_full_at.as_deref().and_then(dates::from_db_string) {
            Some(t) => (now - t).num_hours() >= 24,
            None => true,
        }
    }
}

const FEED_COLS: &str = "id, name, kind, url, token, resource, odata_filter, office_id, mls_name, mls_logo, COALESCE(disclaimer, '') AS disclaimer, auto_publish, include_closed, \
sync_minutes, status, last_sync_at, last_full_at, last_status, last_message, created_at";

pub async fn feeds(pool: &Db) -> Vec<Feed> {
    sqlx::query_as::<_, Feed>(&format!("SELECT {FEED_COLS} FROM property_feeds ORDER BY name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_feed(pool: &Db, id: &str) -> Option<Feed> {
    sqlx::query_as::<_, Feed>(&format!("SELECT {FEED_COLS} FROM property_feeds WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_feed(pool: &Db, id: Option<&str>, f: &FeedInput) -> Result<String> {
    let now = dates::now_db();
    let id = match id {
        Some(id) => id.to_string(),
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO property_feeds (id, name, url, created_at, updated_at) VALUES (?,?,?,?,?)")
                .bind(&id)
                .bind(&f.name)
                .bind(&f.url)
                .bind(&now)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(dberr)?;
            id
        }
    };
    sqlx::query(
        "UPDATE property_feeds SET name = ?, kind = ?, url = ?, resource = ?, odata_filter = ?, office_id = ?, mls_name = ?, mls_logo = ?, disclaimer = ?, \
         auto_publish = ?, include_closed = ?, sync_minutes = ?, status = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&f.name).bind(&f.kind).bind(&f.url).bind(&f.resource).bind(&f.odata_filter).bind(&f.office_id).bind(&f.mls_name).bind(&f.mls_logo).bind(&f.disclaimer)
    .bind(i64::from(f.auto_publish)).bind(i64::from(f.include_closed)).bind(f.sync_minutes).bind(&f.status).bind(&now).bind(&id)
    .execute(pool).await.map_err(dberr)?;
    if let Some(t) = &f.token {
        sqlx::query("UPDATE property_feeds SET token = ? WHERE id = ?")
            .bind(t)
            .bind(&id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(id)
}

/// Delete a feed, its runs and every listing it brought in.
pub async fn delete_feed(pool: &Db, id: &str) -> Result<usize> {
    let listings: Vec<String> = sqlx::query_scalar("SELECT id FROM properties WHERE feed_id = ? AND source = 'idx'")
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    for p in &listings {
        remove_listing(pool, p).await?;
    }
    sqlx::query("DELETE FROM property_idx_runs WHERE feed_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM property_feeds WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(listings.len())
}

pub async fn listing_count(pool: &Db, feed_id: &str) -> (i64, i64) {
    let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM properties WHERE feed_id = ? AND source = 'idx'")
        .bind(feed_id)
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let live = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM properties WHERE feed_id = ? AND source = 'idx' AND status = 'published'",
    )
    .bind(feed_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    (total, live)
}

/// The newest `ModificationTimestamp` a feed has delivered.
pub async fn high_water(pool: &Db, feed_id: &str) -> Option<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT MAX(mls_updated_at) FROM properties WHERE feed_id = ? AND source = 'idx' AND mls_updated_at <> ''",
    )
    .bind(feed_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .filter(|s| !s.is_empty())
}

// ---------------------------------------------------------------------------
// runs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Run {
    pub id: String,
    pub feed_id: String,
    pub full_sync: i64,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub added: i64,
    pub updated: i64,
    pub removed: i64,
    pub skipped: i64,
    pub status: String,
    #[sqlx(try_from = "Text")]
    pub message: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    pub added: i64,
    pub updated: i64,
    pub removed: i64,
    pub skipped: i64,
}

pub async fn start_run(pool: &Db, feed_id: &str, full: bool) -> Result<String> {
    let id = ids::new_id();
    sqlx::query(
        "INSERT INTO property_idx_runs (id, feed_id, full_sync, started_at, status) VALUES (?,?,?,?,'running')",
    )
    .bind(&id)
    .bind(feed_id)
    .bind(i64::from(full))
    .bind(dates::now_db())
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(id)
}

/// Close a run and record its outcome on the feed.
pub async fn finish_run(
    pool: &Db,
    run_id: &str,
    feed_id: &str,
    full: bool,
    t: Tally,
    error: Option<&str>,
) -> Result<()> {
    let now = dates::now_db();
    let (status, message) = match error {
        Some(e) => ("error", e.chars().take(900).collect::<String>()),
        None => ("ok", format!("{} new, {} updated, {} taken down", t.added, t.updated, t.removed)),
    };
    sqlx::query("UPDATE property_idx_runs SET finished_at = ?, added = ?, updated = ?, removed = ?, skipped = ?, status = ?, message = ? WHERE id = ?")
        .bind(&now).bind(t.added).bind(t.updated).bind(t.removed).bind(t.skipped).bind(status).bind(&message).bind(run_id)
        .execute(pool).await.map_err(dberr)?;
    sqlx::query("UPDATE property_feeds SET last_sync_at = ?, last_status = ?, last_message = ? WHERE id = ?")
        .bind(&now)
        .bind(status)
        .bind(&message)
        .bind(feed_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    if full && error.is_none() {
        sqlx::query("UPDATE property_feeds SET last_full_at = ? WHERE id = ?")
            .bind(&now)
            .bind(feed_id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(())
}

pub async fn runs(pool: &Db, feed_id: &str, limit: i64) -> Vec<Run> {
    sqlx::query_as::<_, Run>("SELECT id, feed_id, full_sync, started_at, finished_at, added, updated, removed, skipped, status, message FROM property_idx_runs WHERE feed_id = ? ORDER BY started_at DESC, id DESC LIMIT ?")
        .bind(feed_id).bind(limit).fetch_all(pool).await.unwrap_or_default()
}

/// A run left `running` by a restart is closed as interrupted.
pub async fn close_stale_runs(pool: &Db) {
    let _ = sqlx::query("UPDATE property_idx_runs SET status = 'error', message = 'Interrupted (the server restarted)', finished_at = ? WHERE status = 'running'").bind(dates::now_db()).execute(pool).await;
}

// ---------------------------------------------------------------------------
// listings from feeds
// ---------------------------------------------------------------------------

pub async fn find_by_key(pool: &Db, feed_id: &str, key: &str) -> Option<props::Property> {
    let id: Option<String> =
        sqlx::query_scalar("SELECT id FROM properties WHERE feed_id = ? AND listing_key = ? AND source = 'idx'")
            .bind(feed_id)
            .bind(key)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();
    props::find(pool, &id?).await
}

/// The catalogue's type of this name, made if it is missing.
pub async fn type_id_for(pool: &Db, name: &str) -> Result<String> {
    let slug = vuuut_core::directory::slugify(name);
    if let Some(t) = props::type_by_slug(pool, &slug).await {
        return Ok(t.id);
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM categories WHERE app = 'properties'")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    props::save_type(pool, None, name, &slug, "", "", "blue", n).await
}

pub enum Upsert {
    Added,
    Updated,
    Unchanged,
    Removed,
    Skipped,
}

/// Bring one listing in from a feed: insert, update, or take down.
pub async fn upsert_listing(pool: &Db, feed: &props_feed::FeedRef<'_>, l: &IdxListing) -> Result<Upsert> {
    let existing = find_by_key(pool, feed.id, &l.key).await;
    let keep = match l.market {
        None => false,
        Some(m) => !m.closed() || feed.include_closed,
    };
    if !keep {
        return Ok(match existing {
            Some(p) => {
                remove_listing(pool, &p.id).await?;
                Upsert::Removed
            }
            None => Upsert::Skipped,
        });
    }
    if l.photos.is_empty() && l.address.is_empty() && l.price_cents == 0 {
        return Ok(Upsert::Skipped);
    }
    let type_id = Some(type_id_for(pool, &l.type_name).await?);
    match existing {
        Some(p) => {
            if !l.modified.is_empty() && p.mls_updated_at == l.modified {
                return Ok(Upsert::Unchanged);
            }
            let mut input = vuuut_core::property_feeds::to_input(l, type_id, p.is_published());
            // What staff chose by hand stays.
            input.slug = p.slug.clone();
            input.status = p.status.clone();
            input.featured = p.is_featured();
            input.agent_id = p.agent_id.clone();
            input.seo_title = p.seo_title.clone();
            input.seo_description = p.seo_description.clone();
            if !p.description_html.is_empty() {
                input.description_html = p.description_html.clone();
                input.description_lexical = p.description_lexical.clone();
            }
            props::update(pool, &p.id, &input).await?;
            set_idx_fields(pool, &p.id, feed.id, l).await?;
            Ok(Upsert::Updated)
        }
        None => {
            let input = vuuut_core::property_feeds::to_input(l, type_id, feed.auto_publish);
            let id = props::insert(pool, &input).await?;
            set_idx_fields(pool, &id, feed.id, l).await?;
            Ok(Upsert::Added)
        }
    }
}

/// What a feed needs to know to bring listings in.
pub mod props_feed {
    pub struct FeedRef<'a> {
        pub id: &'a str,
        pub auto_publish: bool,
        pub include_closed: bool,
    }
}

async fn set_idx_fields(pool: &Db, id: &str, feed_id: &str, l: &IdxListing) -> Result<()> {
    sqlx::query("UPDATE properties SET source = 'idx', feed_id = ?, listing_key = ?, mls_number = ?, list_office = ?, list_agent = ?, list_date = ?, mls_updated_at = ? WHERE id = ?")
        .bind(feed_id).bind(&l.key).bind(&l.mls_number).bind(&l.list_office).bind(&l.list_agent).bind(&l.list_date).bind(&l.modified).bind(id)
        .execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Take an IDX listing down for good: it, and members' favourites of it.
pub async fn remove_listing(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM property_favorites WHERE property_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM property_alerts WHERE property_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    props::delete(pool, id).await
}

/// After a full sync: take down this feed's listings the feed no longer has.
pub async fn remove_missing(pool: &Db, feed_id: &str, seen: &std::collections::HashSet<String>) -> Result<i64> {
    let all: Vec<(String, String)> =
        sqlx::query_as("SELECT id, listing_key FROM properties WHERE feed_id = ? AND source = 'idx'")
            .bind(feed_id)
            .fetch_all(pool)
            .await
            .map_err(dberr)?;
    let mut n = 0;
    for (id, key) in all {
        if !seen.contains(&key) {
            remove_listing(pool, &id).await?;
            n += 1;
        }
    }
    Ok(n)
}

// ---------------------------------------------------------------------------
// favourites
// ---------------------------------------------------------------------------

/// Save or unsave; returns whether it is saved now.
pub async fn toggle_favorite(pool: &Db, member_id: &str, property_id: &str) -> Result<bool> {
    let had =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM property_favorites WHERE member_id = ? AND property_id = ?")
            .bind(member_id)
            .bind(property_id)
            .fetch_one(pool)
            .await
            .unwrap_or(0)
            > 0;
    if had {
        sqlx::query("DELETE FROM property_favorites WHERE member_id = ? AND property_id = ?")
            .bind(member_id)
            .bind(property_id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    } else {
        sqlx::query("INSERT INTO property_favorites (member_id, property_id, created_at) VALUES (?,?,?)")
            .bind(member_id)
            .bind(property_id)
            .bind(dates::now_db())
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(!had)
}

/// Add several at once (a visitor's saved list, kept when they sign in).
pub async fn add_favorites(pool: &Db, member_id: &str, ids: &[String]) {
    for id in ids.iter().take(100) {
        let had = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM property_favorites WHERE member_id = ? AND property_id = ?",
        )
        .bind(member_id)
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
            > 0;
        if !had {
            let _ = sqlx::query("INSERT INTO property_favorites (member_id, property_id, created_at) VALUES (?,?,?)")
                .bind(member_id)
                .bind(id)
                .bind(dates::now_db())
                .execute(pool)
                .await;
        }
    }
}

pub async fn favorite_ids(pool: &Db, member_id: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT property_id FROM property_favorites WHERE member_id = ? ORDER BY created_at DESC LIMIT 200",
    )
    .bind(member_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// How many members saved each property, for the admin.
pub async fn favorite_count(pool: &Db, property_id: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM property_favorites WHERE property_id = ?")
        .bind(property_id)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// saved searches and alerts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct SavedSearch {
    pub id: String,
    pub member_id: String,
    pub name: String,
    pub query: String,
    pub frequency: String,
    pub last_checked_at: Option<String>,
    pub last_sent_at: Option<String>,
    pub created_at: String,
}

const SEARCH_COLS: &str = "id, member_id, name, query, frequency, last_checked_at, last_sent_at, created_at";

pub async fn save_search(pool: &Db, member_id: &str, name: &str, query: &str, frequency: &str) -> Result<String> {
    let id = ids::new_id();
    sqlx::query("INSERT INTO property_saved_searches (id, member_id, name, query, frequency, last_checked_at, created_at) VALUES (?,?,?,?,?,?,?)")
        .bind(&id).bind(member_id).bind(name).bind(query).bind(frequency).bind(dates::now_db()).bind(dates::now_db())
        .execute(pool).await.map_err(dberr)?;
    Ok(id)
}

pub async fn searches(pool: &Db, member_id: &str) -> Vec<SavedSearch> {
    sqlx::query_as::<_, SavedSearch>(&format!(
        "SELECT {SEARCH_COLS} FROM property_saved_searches WHERE member_id = ? ORDER BY created_at DESC"
    ))
    .bind(member_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn find_search(pool: &Db, id: &str) -> Option<SavedSearch> {
    sqlx::query_as::<_, SavedSearch>(&format!("SELECT {SEARCH_COLS} FROM property_saved_searches WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn set_frequency(pool: &Db, id: &str, frequency: &str) -> Result<()> {
    sqlx::query("UPDATE property_saved_searches SET frequency = ? WHERE id = ?")
        .bind(frequency)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn delete_search(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM property_alerts WHERE search_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM property_saved_searches WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Every saved search that may send (frequency not off).
pub async fn alerting_searches(pool: &Db) -> Vec<SavedSearch> {
    sqlx::query_as::<_, SavedSearch>(&format!(
        "SELECT {SEARCH_COLS} FROM property_saved_searches WHERE frequency <> 'off' ORDER BY created_at LIMIT 5000"
    ))
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Of `ids`, the ones this search has not sent yet.
pub async fn unsent(pool: &Db, search_id: &str, ids: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for id in ids {
        let sent = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM property_alerts WHERE search_id = ? AND property_id = ?",
        )
        .bind(search_id)
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
            > 0;
        if !sent {
            out.push(id.clone());
        }
    }
    out
}

pub async fn mark_sent(pool: &Db, search_id: &str, ids: &[String], sent: bool) -> Result<()> {
    let now = dates::now_db();
    for id in ids {
        sqlx::query("INSERT INTO property_alerts (search_id, property_id, sent_at) VALUES (?,?,?)")
            .bind(search_id)
            .bind(id)
            .bind(&now)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    if sent {
        sqlx::query("UPDATE property_saved_searches SET last_sent_at = ?, last_checked_at = ? WHERE id = ?")
            .bind(&now)
            .bind(&now)
            .bind(search_id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    } else {
        sqlx::query("UPDATE property_saved_searches SET last_checked_at = ? WHERE id = ?")
            .bind(&now)
            .bind(search_id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(())
}

/// Saved searches and favourites, site-wide, for the admin.
pub async fn lead_counts(pool: &Db) -> (i64, i64, i64) {
    let searches =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM property_saved_searches").fetch_one(pool).await.unwrap_or(0);
    let alerting =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM property_saved_searches WHERE frequency <> 'off'")
            .fetch_one(pool)
            .await
            .unwrap_or(0);
    let favs =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM property_favorites").fetch_one(pool).await.unwrap_or(0);
    (searches, alerting, favs)
}

/// The newest saved searches with their members' emails, for the admin.
pub async fn recent_searches(pool: &Db, limit: i64) -> Vec<(SavedSearch, String, String)> {
    let rows = sqlx::query_as::<_, SavedSearch>(&format!(
        "SELECT {SEARCH_COLS} FROM property_saved_searches ORDER BY created_at DESC LIMIT ?"
    ))
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut out = Vec::new();
    for s in rows {
        let who: Option<(String, String)> =
            sqlx::query_as("SELECT email, COALESCE(name, '') FROM members WHERE id = ?")
                .bind(&s.member_id)
                .fetch_optional(pool)
                .await
                .ok()
                .flatten();
        let (email, name) = who.unwrap_or_default();
        out.push((s, email, name));
    }
    out
}

pub async fn member_contact(pool: &Db, member_id: &str) -> Option<(String, String, String)> {
    sqlx::query_as::<_, (String, String, String)>(
        "SELECT email, COALESCE(name, ''), uuid FROM members WHERE id = ? AND email_disabled = 0",
    )
    .bind(member_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}
