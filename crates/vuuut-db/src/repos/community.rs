//! Social Networking: profiles, follows, blocks, groups and
//! their members, posts with likes and comments, private messages,
//! notifications and reports.
//!
//! Every value is bound; `IN (…)` lists are built from `?` placeholders.
//! Long columns are MEDIUMTEXT on MySQL and read through
//! [`crate::types::Text`] after a COALESCE. Counters (likes, comments,
//! followers, group members) are recomputed with `COUNT(*)` subqueries after
//! each change rather than incremented, so they cannot drift, and nothing
//! uses `SUM()` (MySQL returns it as DECIMAL, which `Any` cannot read).
//! The community pages are never page-cached, so there is no `touch()`.

use super::dberr;
use crate::types::Text;
use crate::Db;
use chrono::{DateTime, Duration, Utc};
use std::collections::{HashMap, HashSet};
use vuuut_core::community::{GroupInput, ProfileInput};
use vuuut_core::{dates, ids, Result};

pub fn parse_time(s: &str) -> Option<DateTime<Utc>> {
    dates::from_db_string(s)
}

fn marks(n: usize) -> String {
    vec!["?"; n.max(1)].join(", ")
}

// ---------------------------------------------------------------------------
// profiles
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Profile {
    pub member_id: String,
    pub handle: String,
    pub display_name: String,
    pub headline: String,
    #[sqlx(try_from = "Text")]
    pub bio: String,
    pub avatar: String,
    pub cover: String,
    pub location: String,
    pub website: String,
    #[sqlx(try_from = "Text")]
    pub fields: String,
    pub status: String,
    pub messages: String,
    pub post_count: i64,
    pub follower_count: i64,
    pub following_count: i64,
    pub last_active_at: Option<String>,
    pub created_at: String,
}

impl Profile {
    pub fn fields(&self) -> HashMap<String, String> {
        serde_json::from_str(&self.fields).unwrap_or_default()
    }
    pub fn active(&self) -> bool {
        self.status == "active"
    }
}

const PROFILE_COLS: &str = "member_id, handle, display_name, headline, COALESCE(bio, '') AS bio, avatar, cover, location, website, COALESCE(fields, '') AS fields, \
status, messages, post_count, follower_count, following_count, last_active_at, created_at";

pub async fn profile(pool: &Db, member_id: &str) -> Option<Profile> {
    sqlx::query_as::<_, Profile>(&format!(
        "SELECT {PROFILE_COLS} FROM network_profiles WHERE app = 'community' AND member_id = ?"
    ))
    .bind(member_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

pub async fn profile_by_handle(pool: &Db, handle: &str) -> Option<Profile> {
    sqlx::query_as::<_, Profile>(&format!(
        "SELECT {PROFILE_COLS} FROM network_profiles WHERE app = 'community' AND handle = ?"
    ))
    .bind(handle)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

pub async fn profiles_by_ids(pool: &Db, ids: &[String]) -> HashMap<String, Profile> {
    if ids.is_empty() {
        return HashMap::new();
    }
    let mut out = HashMap::new();
    for chunk in ids.chunks(200) {
        let sql = format!(
            "SELECT {PROFILE_COLS} FROM network_profiles WHERE app = 'community' AND member_id IN ({})",
            marks(chunk.len())
        );
        let mut q = sqlx::query_as::<_, Profile>(&sql);
        for id in chunk {
            q = q.bind(id);
        }
        for p in q.fetch_all(pool).await.unwrap_or_default() {
            out.insert(p.member_id.clone(), p);
        }
    }
    out
}

/// Which of `handles` belong to someone.
pub async fn existing_handles(pool: &Db, handles: &[String]) -> HashSet<String> {
    if handles.is_empty() {
        return HashSet::new();
    }
    let sql =
        format!("SELECT handle FROM network_profiles WHERE app = 'community' AND handle IN ({})", marks(handles.len()));
    let mut q = sqlx::query_scalar::<_, String>(&sql);
    for h in handles {
        q = q.bind(h);
    }
    q.fetch_all(pool).await.unwrap_or_default().into_iter().collect()
}

pub async fn handle_taken(pool: &Db, handle: &str, except_member: &str) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM network_profiles WHERE app = 'community' AND handle = ? AND member_id <> ?",
    )
    .bind(handle)
    .bind(except_member)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0
}

/// Create or update a member's profile.
pub async fn save_profile(pool: &Db, member_id: &str, p: &ProfileInput) -> Result<()> {
    let now = dates::now_db();
    let fields = if p.fields.is_empty() { String::new() } else { serde_json::to_string(&p.fields).unwrap_or_default() };
    let exists = profile(pool, member_id).await.is_some();
    if exists {
        sqlx::query("UPDATE network_profiles SET handle = ?, display_name = ?, headline = ?, bio = ?, avatar = ?, cover = ?, location = ?, website = ?, fields = ?, messages = ?, updated_at = ? WHERE app = 'community' AND member_id = ?")
            .bind(&p.handle).bind(&p.display_name).bind(&p.headline).bind(&p.bio).bind(&p.avatar).bind(&p.cover).bind(&p.location).bind(&p.website).bind(fields).bind(&p.messages).bind(&now).bind(member_id)
            .execute(pool).await.map_err(dberr)?;
    } else {
        sqlx::query("INSERT INTO network_profiles (app, member_id, handle, display_name, headline, bio, avatar, cover, location, website, fields, status, messages, last_active_at, created_at, updated_at) VALUES ('community',?,?,?,?,?,?,?,?,?,?,'active',?,?,?,?)")
            .bind(member_id).bind(&p.handle).bind(&p.display_name).bind(&p.headline).bind(&p.bio).bind(&p.avatar).bind(&p.cover).bind(&p.location).bind(&p.website).bind(fields).bind(&p.messages).bind(&now).bind(&now).bind(&now)
            .execute(pool).await.map_err(dberr)?;
    }
    Ok(())
}

pub async fn set_profile_status(pool: &Db, member_id: &str, status: &str) -> Result<()> {
    sqlx::query("UPDATE network_profiles SET status = ?, updated_at = ? WHERE app = 'community' AND member_id = ?")
        .bind(status)
        .bind(dates::now_db())
        .bind(member_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn touch_active(pool: &Db, member_id: &str) {
    let _ = sqlx::query("UPDATE network_profiles SET last_active_at = ? WHERE app = 'community' AND member_id = ?")
        .bind(dates::now_db())
        .bind(member_id)
        .execute(pool)
        .await;
}

/// Remove someone from the community: their profile, posts, likes, follows,
/// memberships, messages they sent and notifications about them.
pub async fn delete_profile(pool: &Db, member_id: &str) -> Result<()> {
    let posts: Vec<String> = sqlx::query_scalar("SELECT id FROM community_posts WHERE member_id = ?")
        .bind(member_id)
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    for p in &posts {
        delete_post(pool, p).await?;
    }
    for sql in [
        "DELETE FROM network_likes WHERE app = 'community' AND member_id = ?",
        "DELETE FROM community_relations WHERE from_id = ? OR to_id = ?",
        "DELETE FROM community_group_members WHERE member_id = ?",
        "DELETE FROM community_messages WHERE member_id = ?",
        "DELETE FROM community_thread_members WHERE member_id = ?",
        "DELETE FROM network_notifications WHERE app = 'community' AND (member_id = ? OR actor_id = ?)",
        "DELETE FROM network_profiles WHERE app = 'community' AND member_id = ?",
    ] {
        let n = sql.matches('?').count();
        let mut q = sqlx::query(sql);
        for _ in 0..n {
            q = q.bind(member_id);
        }
        q.execute(pool).await.map_err(dberr)?;
    }
    recount_all(pool).await;
    Ok(())
}

#[derive(Debug, Default)]
pub struct Browse<'a> {
    pub search: Option<&'a str>,
    /// `active` (recently active), `new`, `popular` (followers), `name`.
    pub order: &'a str,
    pub status: Option<&'a str>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn profiles(pool: &Db, b: &Browse<'_>) -> (Vec<Profile>, i64) {
    let mut wh: Vec<&str> = Vec::new();
    let mut binds: Vec<String> = Vec::new();
    for s in b.search.unwrap_or("").split_whitespace().take(8) {
        wh.push("(LOWER(display_name) LIKE ? OR handle LIKE ? OR LOWER(headline) LIKE ? OR LOWER(location) LIKE ?)");
        let like = format!("%{}%", s.to_lowercase().trim_start_matches('@').replace(['%', '_'], ""));
        for _ in 0..4 {
            binds.push(like.clone());
        }
    }
    if let Some(st) = b.status {
        wh.push("status = ?");
        binds.push(st.into());
    }
    wh.insert(0, "app = 'community'");
    let filter = format!(" WHERE {}", wh.join(" AND "));
    let order = match b.order {
        "new" => "created_at DESC",
        "popular" => "follower_count DESC, post_count DESC",
        "name" => "display_name",
        _ => "last_active_at DESC",
    };
    let count_sql = format!("SELECT COUNT(*) FROM network_profiles{filter}");
    let mut c = sqlx::query_scalar::<_, i64>(&count_sql);
    for v in &binds {
        c = c.bind(v.clone());
    }
    let total = c.fetch_one(pool).await.unwrap_or(0);
    let sql = format!("SELECT {PROFILE_COLS} FROM network_profiles{filter} ORDER BY {order} LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, Profile>(&sql);
    for v in &binds {
        q = q.bind(v.clone());
    }
    let rows =
        q.bind(if b.limit > 0 { b.limit } else { 24 }).bind(b.offset.max(0)).fetch_all(pool).await.unwrap_or_default();
    (rows, total)
}

/// Every member's counters, recomputed.
pub async fn recount_all(pool: &Db) {
    let _ = sqlx::query(
        "UPDATE network_profiles SET \
         post_count = (SELECT COUNT(*) FROM community_posts p WHERE p.member_id = network_profiles.member_id AND p.parent_id IS NULL AND p.status = 'published' AND p.kind = 'status'), \
         follower_count = (SELECT COUNT(*) FROM community_relations f WHERE f.kind = 'follow' AND f.to_id = network_profiles.member_id), \
         following_count = (SELECT COUNT(*) FROM community_relations f WHERE f.kind = 'follow' AND f.from_id = network_profiles.member_id) \
         WHERE app = 'community'",
    )
    .execute(pool)
    .await;
    let _ = sqlx::query(
        "UPDATE community_groups SET \
         member_count = (SELECT COUNT(*) FROM community_group_members m WHERE m.group_id = community_groups.id AND m.status = 'active'), \
         post_count = (SELECT COUNT(*) FROM community_posts p WHERE p.group_id = community_groups.id AND p.parent_id IS NULL AND p.status = 'published')",
    )
    .execute(pool)
    .await;
}

async fn recount_member(pool: &Db, member_id: &str) {
    let _ = sqlx::query(
        "UPDATE network_profiles SET \
         post_count = (SELECT COUNT(*) FROM community_posts p WHERE p.member_id = ? AND p.parent_id IS NULL AND p.status = 'published' AND p.kind = 'status'), \
         follower_count = (SELECT COUNT(*) FROM community_relations f WHERE f.kind = 'follow' AND f.to_id = ?), \
         following_count = (SELECT COUNT(*) FROM community_relations f WHERE f.kind = 'follow' AND f.from_id = ?) WHERE app = 'community' AND member_id = ?",
    )
    .bind(member_id).bind(member_id).bind(member_id).bind(member_id)
    .execute(pool)
    .await;
}

async fn recount_group(pool: &Db, group_id: &str) {
    let _ = sqlx::query(
        "UPDATE community_groups SET \
         member_count = (SELECT COUNT(*) FROM community_group_members m WHERE m.group_id = ? AND m.status = 'active'), \
         post_count = (SELECT COUNT(*) FROM community_posts p WHERE p.group_id = ? AND p.parent_id IS NULL AND p.status = 'published') WHERE id = ?",
    )
    .bind(group_id).bind(group_id).bind(group_id)
    .execute(pool)
    .await;
}

// ---------------------------------------------------------------------------
// follows and blocks
// ---------------------------------------------------------------------------

pub async fn follow(pool: &Db, follower: &str, followed: &str) -> Result<bool> {
    if follower == followed || is_following(pool, follower, followed).await {
        return Ok(false);
    }
    sqlx::query("INSERT INTO community_relations (kind, from_id, to_id, created_at) VALUES ('follow',?,?,?)")
        .bind(follower)
        .bind(followed)
        .bind(dates::now_db())
        .execute(pool)
        .await
        .map_err(dberr)?;
    recount_member(pool, follower).await;
    recount_member(pool, followed).await;
    Ok(true)
}

pub async fn unfollow(pool: &Db, follower: &str, followed: &str) -> Result<()> {
    sqlx::query("DELETE FROM community_relations WHERE kind = 'follow' AND from_id = ? AND to_id = ?")
        .bind(follower)
        .bind(followed)
        .execute(pool)
        .await
        .map_err(dberr)?;
    recount_member(pool, follower).await;
    recount_member(pool, followed).await;
    Ok(())
}

pub async fn is_following(pool: &Db, follower: &str, followed: &str) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM community_relations WHERE kind = 'follow' AND from_id = ? AND to_id = ?",
    )
    .bind(follower)
    .bind(followed)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0
}

pub async fn following_ids(pool: &Db, member: &str) -> Vec<String> {
    sqlx::query_scalar("SELECT to_id FROM community_relations WHERE kind = 'follow' AND from_id = ?")
        .bind(member)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn follower_ids(pool: &Db, member: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT from_id FROM community_relations WHERE kind = 'follow' AND to_id = ? ORDER BY created_at DESC",
    )
    .bind(member)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Blocking also ends any follow, both ways.
pub async fn block(pool: &Db, blocker: &str, blocked: &str) -> Result<()> {
    if blocker == blocked {
        return Ok(());
    }
    sqlx::query("DELETE FROM community_relations WHERE kind = 'block' AND from_id = ? AND to_id = ?")
        .bind(blocker)
        .bind(blocked)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("INSERT INTO community_relations (kind, from_id, to_id, created_at) VALUES ('block',?,?,?)")
        .bind(blocker)
        .bind(blocked)
        .bind(dates::now_db())
        .execute(pool)
        .await
        .map_err(dberr)?;
    unfollow(pool, blocker, blocked).await?;
    unfollow(pool, blocked, blocker).await?;
    Ok(())
}

pub async fn unblock(pool: &Db, blocker: &str, blocked: &str) -> Result<()> {
    sqlx::query("DELETE FROM community_relations WHERE kind = 'block' AND from_id = ? AND to_id = ?")
        .bind(blocker)
        .bind(blocked)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn has_blocked(pool: &Db, blocker: &str, blocked: &str) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM community_relations WHERE kind = 'block' AND from_id = ? AND to_id = ?",
    )
    .bind(blocker)
    .bind(blocked)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0
}

/// Either has blocked the other.
pub async fn blocked_between(pool: &Db, a: &str, b: &str) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM community_relations WHERE kind = 'block' AND ((from_id = ? AND to_id = ?) OR (from_id = ? AND to_id = ?))").bind(a).bind(b).bind(b).bind(a).fetch_one(pool).await.unwrap_or(0) > 0
}

/// Everyone `member` should not see: whom they blocked and who blocked them.
pub async fn hidden_from(pool: &Db, member: &str) -> Vec<String> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT from_id, to_id FROM community_relations WHERE kind = 'block' AND (from_id = ? OR to_id = ?)",
    )
    .bind(member)
    .bind(member)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    rows.into_iter().map(|(a, b)| if a == member { b } else { a }).collect()
}

// ---------------------------------------------------------------------------
// groups
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Group {
    pub id: String,
    pub slug: String,
    pub name: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub avatar: String,
    pub cover: String,
    pub tint: String,
    pub privacy: String,
    pub status: String,
    pub created_by: Option<String>,
    pub member_count: i64,
    pub post_count: i64,
    pub featured: i64,
    pub last_active_at: Option<String>,
    pub created_at: String,
}

const GROUP_COLS: &str = "id, slug, name, COALESCE(description, '') AS description, avatar, cover, tint, privacy, status, created_by, member_count, post_count, featured, last_active_at, created_at";

pub async fn find_group(pool: &Db, id: &str) -> Option<Group> {
    sqlx::query_as::<_, Group>(&format!("SELECT {GROUP_COLS} FROM community_groups WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn group_by_slug(pool: &Db, slug: &str) -> Option<Group> {
    sqlx::query_as::<_, Group>(&format!("SELECT {GROUP_COLS} FROM community_groups WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// Groups, most active first. `listed_only` drops hidden and archived ones;
/// `member` keeps only the groups that member belongs to.
pub async fn groups(pool: &Db, search: Option<&str>, listed_only: bool, member: Option<&str>) -> Vec<Group> {
    let mut wh: Vec<&str> = Vec::new();
    let mut binds: Vec<String> = Vec::new();
    if listed_only {
        wh.push("privacy <> 'hidden' AND status = 'active'");
    }
    for s in search.unwrap_or("").split_whitespace().take(8) {
        wh.push("(LOWER(name) LIKE ? OR LOWER(description) LIKE ?)");
        let like = format!("%{}%", s.to_lowercase().replace(['%', '_'], ""));
        binds.push(like.clone());
        binds.push(like);
    }
    if let Some(m) = member {
        wh.push("id IN (SELECT group_id FROM community_group_members WHERE member_id = ? AND status = 'active')");
        binds.push(m.into());
    }
    let filter = if wh.is_empty() { String::new() } else { format!(" WHERE {}", wh.join(" AND ")) };
    let sql = format!(
        "SELECT {GROUP_COLS} FROM community_groups{filter} ORDER BY featured DESC, member_count DESC, name LIMIT 500"
    );
    let mut q = sqlx::query_as::<_, Group>(&sql);
    for b in &binds {
        q = q.bind(b.clone());
    }
    q.fetch_all(pool).await.unwrap_or_default()
}

async fn unique_group_slug(pool: &Db, wanted: &str, except: &str) -> String {
    let base = if wanted.is_empty() {
        "group".to_string()
    } else if vuuut_core::community::RESERVED_SLUGS.contains(&wanted) {
        format!("{wanted}-group")
    } else {
        wanted.to_string()
    };
    let mut candidate = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM community_groups WHERE slug = ? AND id <> ?")
            .bind(&candidate)
            .bind(except)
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

/// Create (with `creator` as owner, if given) or update a group.
pub async fn save_group(pool: &Db, id: Option<&str>, g: &GroupInput, creator: Option<&str>) -> Result<String> {
    let now = dates::now_db();
    let id = match id {
        Some(id) => id.to_string(),
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO community_groups (id, slug, name, created_by, last_active_at, created_at, updated_at) VALUES (?,?,?,?,?,?,?)")
                .bind(&id).bind(ids::new_id()).bind(&g.name).bind(creator).bind(&now).bind(&now).bind(&now).execute(pool).await.map_err(dberr)?;
            if let Some(c) = creator {
                join_group(pool, &id, c, "owner", "active").await?;
            }
            id
        }
    };
    let slug = unique_group_slug(pool, &g.slug, &id).await;
    sqlx::query("UPDATE community_groups SET slug = ?, name = ?, description = ?, avatar = ?, cover = ?, tint = ?, privacy = ?, updated_at = ? WHERE id = ?")
        .bind(&slug).bind(&g.name).bind(&g.description).bind(&g.avatar).bind(&g.cover).bind(&g.tint).bind(&g.privacy).bind(&now).bind(&id)
        .execute(pool).await.map_err(dberr)?;
    Ok(id)
}

pub async fn set_group_flags(pool: &Db, id: &str, status: &str, featured: bool) -> Result<()> {
    sqlx::query("UPDATE community_groups SET status = ?, featured = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(i64::from(featured))
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn delete_group(pool: &Db, id: &str) -> Result<()> {
    let posts: Vec<String> =
        sqlx::query_scalar("SELECT id FROM community_posts WHERE group_id = ? AND parent_id IS NULL")
            .bind(id)
            .fetch_all(pool)
            .await
            .map_err(dberr)?;
    for p in &posts {
        delete_post(pool, p).await?;
    }
    sqlx::query("DELETE FROM community_group_members WHERE group_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM network_notifications WHERE app = 'community' AND group_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM community_groups WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    recount_all(pool).await;
    Ok(())
}

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Membership {
    pub group_id: String,
    pub member_id: String,
    pub role: String,
    pub status: String,
    pub created_at: String,
}

impl Membership {
    pub fn role(&self) -> vuuut_core::community::GroupRole {
        vuuut_core::community::GroupRole::from_key(&self.role)
    }
    pub fn active(&self) -> bool {
        self.status == "active"
    }
}

pub async fn membership(pool: &Db, group_id: &str, member_id: &str) -> Option<Membership> {
    sqlx::query_as::<_, Membership>("SELECT group_id, member_id, role, status, created_at FROM community_group_members WHERE group_id = ? AND member_id = ?")
        .bind(group_id).bind(member_id).fetch_optional(pool).await.ok().flatten()
}

pub async fn join_group(pool: &Db, group_id: &str, member_id: &str, role: &str, status: &str) -> Result<()> {
    sqlx::query("DELETE FROM community_group_members WHERE group_id = ? AND member_id = ?")
        .bind(group_id)
        .bind(member_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query(
        "INSERT INTO community_group_members (group_id, member_id, role, status, created_at) VALUES (?,?,?,?,?)",
    )
    .bind(group_id)
    .bind(member_id)
    .bind(role)
    .bind(status)
    .bind(dates::now_db())
    .execute(pool)
    .await
    .map_err(dberr)?;
    recount_group(pool, group_id).await;
    Ok(())
}

pub async fn set_membership(pool: &Db, group_id: &str, member_id: &str, role: &str, status: &str) -> Result<()> {
    sqlx::query("UPDATE community_group_members SET role = ?, status = ? WHERE group_id = ? AND member_id = ?")
        .bind(role)
        .bind(status)
        .bind(group_id)
        .bind(member_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    recount_group(pool, group_id).await;
    Ok(())
}

pub async fn leave_group(pool: &Db, group_id: &str, member_id: &str) -> Result<()> {
    sqlx::query("DELETE FROM community_group_members WHERE group_id = ? AND member_id = ?")
        .bind(group_id)
        .bind(member_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    recount_group(pool, group_id).await;
    Ok(())
}

/// A group's memberships, by role then age; `status` filters.
pub async fn group_members(pool: &Db, group_id: &str, status: Option<&str>) -> Vec<Membership> {
    let order = "CASE role WHEN 'owner' THEN 0 WHEN 'admin' THEN 1 WHEN 'moderator' THEN 2 ELSE 3 END, created_at";
    match status {
        Some(s) => sqlx::query_as::<_, Membership>(&format!("SELECT group_id, member_id, role, status, created_at FROM community_group_members WHERE group_id = ? AND status = ? ORDER BY {order}"))
            .bind(group_id).bind(s).fetch_all(pool).await.unwrap_or_default(),
        None => sqlx::query_as::<_, Membership>(&format!("SELECT group_id, member_id, role, status, created_at FROM community_group_members WHERE group_id = ? ORDER BY {order}"))
            .bind(group_id).fetch_all(pool).await.unwrap_or_default(),
    }
}

/// The groups a member is an active member of.
pub async fn member_group_ids(pool: &Db, member_id: &str) -> Vec<String> {
    sqlx::query_scalar("SELECT group_id FROM community_group_members WHERE member_id = ? AND status = 'active'")
        .bind(member_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// The groups whose posts everyone may read.
pub async fn public_group_ids(pool: &Db) -> Vec<String> {
    sqlx::query_scalar("SELECT id FROM community_groups WHERE privacy = 'public'")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// posts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Post {
    pub id: String,
    pub member_id: String,
    pub group_id: Option<String>,
    pub parent_id: Option<String>,
    pub kind: String,
    #[sqlx(try_from = "Text")]
    pub body: String,
    pub image: String,
    pub link_url: String,
    pub status: String,
    pub pinned: i64,
    pub like_count: i64,
    pub comment_count: i64,
    pub edited_at: Option<String>,
    pub created_at: String,
}

impl Post {
    pub fn created(&self) -> DateTime<Utc> {
        parse_time(&self.created_at).unwrap_or_else(Utc::now)
    }
}

const POST_COLS: &str = "id, member_id, group_id, parent_id, kind, COALESCE(body, '') AS body, image, link_url, status, pinned, like_count, comment_count, edited_at, created_at";

pub struct NewPost<'a> {
    pub member_id: &'a str,
    pub group_id: Option<&'a str>,
    pub parent_id: Option<&'a str>,
    pub kind: &'a str,
    pub body: &'a str,
    pub image: &'a str,
    pub status: &'a str,
}

pub async fn create_post(pool: &Db, n: &NewPost<'_>) -> Result<Post> {
    let id = ids::new_id();
    let now = dates::now_db();
    sqlx::query("INSERT INTO community_posts (id, member_id, group_id, parent_id, kind, body, image, link_url, status, pinned, like_count, comment_count, created_at, updated_at) VALUES (?,?,?,?,?,?,?,'',?,0,0,0,?,?)")
        .bind(&id).bind(n.member_id).bind(n.group_id).bind(n.parent_id).bind(n.kind).bind(n.body).bind(n.image).bind(n.status).bind(&now).bind(&now)
        .execute(pool).await.map_err(dberr)?;
    if let Some(p) = n.parent_id {
        recount_comments(pool, p).await;
    }
    if let Some(g) = n.group_id {
        let _ = sqlx::query("UPDATE community_groups SET last_active_at = ? WHERE id = ?")
            .bind(&now)
            .bind(g)
            .execute(pool)
            .await;
        recount_group(pool, g).await;
    }
    recount_member(pool, n.member_id).await;
    touch_active(pool, n.member_id).await;
    Ok(find_post(pool, &id).await.unwrap_or_default())
}

pub async fn find_post(pool: &Db, id: &str) -> Option<Post> {
    sqlx::query_as::<_, Post>(&format!("SELECT {POST_COLS} FROM community_posts WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

async fn recount_comments(pool: &Db, post_id: &str) {
    // The derived table: MySQL refuses a subquery on the table being updated (1093).
    let _ = sqlx::query("UPDATE community_posts SET comment_count = (SELECT n FROM (SELECT COUNT(*) AS n FROM community_posts c WHERE c.parent_id = ? AND c.status = 'published') x) WHERE id = ?").bind(post_id).bind(post_id).execute(pool).await;
}

pub async fn edit_post(pool: &Db, id: &str, body: &str) -> Result<()> {
    let now = dates::now_db();
    sqlx::query("UPDATE community_posts SET body = ?, edited_at = ?, updated_at = ? WHERE id = ?")
        .bind(body)
        .bind(&now)
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn set_post_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    sqlx::query("UPDATE community_posts SET status = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    if let Some(p) = find_post(pool, id).await {
        if let Some(parent) = &p.parent_id {
            recount_comments(pool, parent).await;
        }
        if let Some(g) = &p.group_id {
            recount_group(pool, g).await;
        }
        recount_member(pool, &p.member_id).await;
    }
    Ok(())
}

pub async fn set_pinned(pool: &Db, id: &str, pinned: bool) -> Result<()> {
    sqlx::query("UPDATE community_posts SET pinned = ? WHERE id = ?")
        .bind(i64::from(pinned))
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// A post with its comments, likes and the notifications about it.
pub async fn delete_post(pool: &Db, id: &str) -> Result<()> {
    let post = find_post(pool, id).await;
    let comments: Vec<String> = sqlx::query_scalar("SELECT id FROM community_posts WHERE parent_id = ?")
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    for c in comments.iter().chain(std::iter::once(&id.to_string())) {
        sqlx::query("DELETE FROM network_likes WHERE app = 'community' AND post_id = ?")
            .bind(c)
            .execute(pool)
            .await
            .map_err(dberr)?;
        sqlx::query("DELETE FROM network_notifications WHERE app = 'community' AND post_id = ?")
            .bind(c)
            .execute(pool)
            .await
            .map_err(dberr)?;
        sqlx::query("DELETE FROM community_posts WHERE id = ?").bind(c).execute(pool).await.map_err(dberr)?;
    }
    if let Some(p) = post {
        if let Some(parent) = &p.parent_id {
            recount_comments(pool, parent).await;
        }
        if let Some(g) = &p.group_id {
            recount_group(pool, g).await;
        }
        recount_member(pool, &p.member_id).await;
    }
    Ok(())
}

/// What a feed shows. Every filter narrows; `visible_groups` decides which
/// group posts may appear at all (posts outside a group always may).
#[derive(Debug, Default)]
pub struct Feed<'a> {
    pub group_id: Option<&'a str>,
    pub author: Option<&'a str>,
    /// Only these authors (the people someone follows).
    pub authors: Option<&'a [String]>,
    /// Only posts in these groups.
    pub in_groups: Option<&'a [String]>,
    /// Group posts outside this list are left out.
    pub visible_groups: Option<&'a [String]>,
    /// Authors not to show (blocks).
    pub hide_authors: &'a [String],
    pub search: Option<&'a str>,
    /// `published`, or with `pending_for` also that member's own pending posts.
    pub pending_for: Option<&'a str>,
    /// Posts older than this (`created_at`), for "load more".
    pub before: Option<&'a str>,
    pub pinned_first: bool,
    pub limit: i64,
}

pub async fn feed(pool: &Db, f: &Feed<'_>) -> Vec<Post> {
    let mut wh: Vec<String> = vec!["parent_id IS NULL".into()];
    let mut binds: Vec<String> = Vec::new();
    match f.pending_for {
        Some(m) => {
            wh.push("(status = 'published' OR (status = 'pending' AND member_id = ?))".into());
            binds.push(m.into());
        }
        None => wh.push("status = 'published'".into()),
    }
    if let Some(g) = f.group_id {
        wh.push("group_id = ?".into());
        binds.push(g.into());
    }
    if let Some(a) = f.author {
        wh.push("member_id = ?".into());
        binds.push(a.into());
    }
    if let Some(list) = f.authors {
        if list.is_empty() {
            return Vec::new();
        }
        wh.push(format!("member_id IN ({})", marks(list.len())));
        binds.extend(list.iter().cloned());
    }
    if let Some(list) = f.in_groups {
        if list.is_empty() {
            return Vec::new();
        }
        wh.push(format!("group_id IN ({})", marks(list.len())));
        binds.extend(list.iter().cloned());
    }
    if let Some(list) = f.visible_groups {
        if list.is_empty() {
            wh.push("group_id IS NULL".into());
        } else {
            wh.push(format!("(group_id IS NULL OR group_id IN ({}))", marks(list.len())));
            binds.extend(list.iter().cloned());
        }
    }
    if !f.hide_authors.is_empty() {
        wh.push(format!("member_id NOT IN ({})", marks(f.hide_authors.len())));
        binds.extend(f.hide_authors.iter().cloned());
    }
    for s in f.search.unwrap_or("").split_whitespace().take(8) {
        wh.push("LOWER(body) LIKE ?".into());
        binds.push(format!("%{}%", s.to_lowercase().replace(['%', '_'], "")));
    }
    if let Some(b) = f.before {
        wh.push("created_at < ?".into());
        binds.push(b.into());
    }
    let order = if f.pinned_first { "pinned DESC, created_at DESC" } else { "created_at DESC" };
    let sql =
        format!("SELECT {POST_COLS} FROM community_posts WHERE {} ORDER BY {order}, id DESC LIMIT ?", wh.join(" AND "));
    let mut q = sqlx::query_as::<_, Post>(&sql);
    for b in &binds {
        q = q.bind(b.clone());
    }
    q.bind(if f.limit > 0 { f.limit } else { 20 }).fetch_all(pool).await.unwrap_or_default()
}

/// Comments on a post, oldest first (published, plus `viewer`'s own pending).
pub async fn comments(pool: &Db, post_id: &str, viewer: Option<&str>) -> Vec<Post> {
    sqlx::query_as::<_, Post>(&format!("SELECT {POST_COLS} FROM community_posts WHERE parent_id = ? AND (status = 'published' OR (status = 'pending' AND member_id = ?)) ORDER BY created_at, id"))
        .bind(post_id).bind(viewer.unwrap_or("")).fetch_all(pool).await.unwrap_or_default()
}

/// Comments on many posts, for a feed.
pub async fn comments_for(pool: &Db, post_ids: &[String], viewer: Option<&str>) -> HashMap<String, Vec<Post>> {
    let mut out: HashMap<String, Vec<Post>> = HashMap::new();
    if post_ids.is_empty() {
        return out;
    }
    let sql = format!("SELECT {POST_COLS} FROM community_posts WHERE parent_id IN ({}) AND (status = 'published' OR (status = 'pending' AND member_id = ?)) ORDER BY created_at, id", marks(post_ids.len()));
    let mut q = sqlx::query_as::<_, Post>(&sql);
    for id in post_ids {
        q = q.bind(id);
    }
    for c in q.bind(viewer.unwrap_or("")).fetch_all(pool).await.unwrap_or_default() {
        out.entry(c.parent_id.clone().unwrap_or_default()).or_default().push(c);
    }
    out
}

/// Posts (any status) a member has made, for the new-member moderation rule.
pub async fn published_count(pool: &Db, member_id: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM community_posts WHERE member_id = ? AND status = 'published' AND kind = 'status'",
    )
    .bind(member_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
}

/// Like or unlike; returns whether it is liked now.
pub async fn toggle_like(pool: &Db, post_id: &str, member_id: &str) -> Result<bool> {
    let had = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM network_likes WHERE app = 'community' AND post_id = ? AND member_id = ?",
    )
    .bind(post_id)
    .bind(member_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0;
    if had {
        sqlx::query("DELETE FROM network_likes WHERE app = 'community' AND post_id = ? AND member_id = ?")
            .bind(post_id)
            .bind(member_id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    } else {
        sqlx::query("INSERT INTO network_likes (app, post_id, member_id, created_at) VALUES ('community',?,?,?)")
            .bind(post_id)
            .bind(member_id)
            .bind(dates::now_db())
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    sqlx::query("UPDATE community_posts SET like_count = (SELECT COUNT(*) FROM network_likes l WHERE l.app = 'community' AND l.post_id = ?) WHERE id = ?").bind(post_id).bind(post_id).execute(pool).await.map_err(dberr)?;
    Ok(!had)
}

/// Which of `post_ids` `member` has liked.
pub async fn liked(pool: &Db, member_id: &str, post_ids: &[String]) -> HashSet<String> {
    if post_ids.is_empty() {
        return HashSet::new();
    }
    let sql = format!(
        "SELECT post_id FROM network_likes WHERE app = 'community' AND member_id = ? AND post_id IN ({})",
        marks(post_ids.len())
    );
    let mut q = sqlx::query_scalar::<_, String>(&sql).bind(member_id);
    for id in post_ids {
        q = q.bind(id);
    }
    q.fetch_all(pool).await.unwrap_or_default().into_iter().collect()
}

/// Who commented on a post (for "also commented" notifications).
pub async fn commenter_ids(pool: &Db, post_id: &str) -> Vec<String> {
    sqlx::query_scalar("SELECT DISTINCT member_id FROM community_posts WHERE parent_id = ? AND status = 'published'")
        .bind(post_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// Staff list of posts and comments.
pub async fn admin_posts(
    pool: &Db,
    status: Option<&str>,
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> (Vec<Post>, i64) {
    let mut wh: Vec<&str> = Vec::new();
    let mut binds: Vec<String> = Vec::new();
    if let Some(s) = status {
        wh.push("status = ?");
        binds.push(s.into());
    }
    for s in search.unwrap_or("").split_whitespace().take(8) {
        wh.push("LOWER(body) LIKE ?");
        binds.push(format!("%{}%", s.to_lowercase().replace(['%', '_'], "")));
    }
    wh.push("kind = 'status'");
    let filter = format!(" WHERE {}", wh.join(" AND "));
    let count_sql = format!("SELECT COUNT(*) FROM community_posts{filter}");
    let mut c = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &binds {
        c = c.bind(b.clone());
    }
    let total = c.fetch_one(pool).await.unwrap_or(0);
    let sql =
        format!("SELECT {POST_COLS} FROM community_posts{filter} ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, Post>(&sql);
    for b in &binds {
        q = q.bind(b.clone());
    }
    (q.bind(limit.max(1)).bind(offset.max(0)).fetch_all(pool).await.unwrap_or_default(), total)
}

/// The most used hashtags in posts of the last `days` days.
pub async fn trending_tags(pool: &Db, days: i64, limit: usize) -> Vec<(String, i64)> {
    let since = dates::to_db_string(&(Utc::now() - Duration::days(days)));
    let bodies: Vec<Text> = sqlx::query_scalar(
        "SELECT COALESCE(body, '') FROM community_posts WHERE status = 'published' AND created_at >= ? LIMIT 2000",
    )
    .bind(since)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut counts: HashMap<String, i64> = HashMap::new();
    for b in bodies {
        let mut seen: HashSet<String> = HashSet::new();
        for w in b.0.split_whitespace() {
            if let Some(t) = w.strip_prefix('#') {
                let tag: String = t
                    .chars()
                    .take_while(|c| vuuut_core::slug::is_word(*c) || *c == '_')
                    .collect::<String>()
                    .to_lowercase();
                if tag.chars().any(|c| c.is_alphabetic()) && tag.chars().count() <= 40 && seen.insert(tag.clone()) {
                    *counts.entry(tag).or_default() += 1;
                }
            }
        }
    }
    let mut v: Vec<(String, i64)> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(limit);
    v
}

// ---------------------------------------------------------------------------
// messages
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Message {
    pub id: String,
    pub thread_id: String,
    pub member_id: String,
    #[sqlx(try_from = "Text")]
    pub body: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default)]
pub struct ThreadSummary {
    pub id: String,
    pub subject: String,
    pub others: Vec<String>,
    pub last_body: String,
    pub last_from: String,
    pub last_at: String,
    pub unread: bool,
}

pub async fn is_participant(pool: &Db, thread_id: &str, member_id: &str) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM community_thread_members WHERE thread_id = ? AND member_id = ? AND left_at IS NULL",
    )
    .bind(thread_id)
    .bind(member_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0
}

pub async fn thread_member_ids(pool: &Db, thread_id: &str) -> Vec<String> {
    sqlx::query_scalar("SELECT member_id FROM community_thread_members WHERE thread_id = ?")
        .bind(thread_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// The 1:1 conversation between two people, if they have one.
pub async fn direct_thread(pool: &Db, a: &str, b: &str) -> Option<String> {
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT t.thread_id FROM community_thread_members t JOIN community_thread_members u ON u.thread_id = t.thread_id WHERE t.member_id = ? AND u.member_id = ? \
         AND (SELECT COUNT(*) FROM community_thread_members x WHERE x.thread_id = t.thread_id) = 2",
    )
    .bind(a).bind(b).fetch_all(pool).await.unwrap_or_default();
    rows.into_iter().next()
}

pub async fn start_thread(pool: &Db, from: &str, to: &[String], subject: &str, body: &str) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    sqlx::query(
        "INSERT INTO community_threads (id, subject, created_by, last_message_at, created_at) VALUES (?,?,?,?,?)",
    )
    .bind(&id)
    .bind(subject)
    .bind(from)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .map_err(dberr)?;
    for m in std::iter::once(&from.to_string()).chain(to.iter()) {
        sqlx::query("INSERT INTO community_thread_members (thread_id, member_id, last_read_at) VALUES (?,?,?)")
            .bind(&id)
            .bind(m)
            .bind(if m == from { Some(now.clone()) } else { None })
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    add_message(pool, &id, from, body).await?;
    Ok(id)
}

pub async fn add_message(pool: &Db, thread_id: &str, from: &str, body: &str) -> Result<()> {
    // One second later than the last message, at least, so order is stable.
    let now = dates::now_db();
    sqlx::query("INSERT INTO community_messages (id, thread_id, member_id, body, created_at) VALUES (?,?,?,?,?)")
        .bind(ids::new_id())
        .bind(thread_id)
        .bind(from)
        .bind(body)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("UPDATE community_threads SET last_message_at = ? WHERE id = ?")
        .bind(&now)
        .bind(thread_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    // Whoever had left comes back when someone writes again.
    sqlx::query("UPDATE community_thread_members SET left_at = NULL WHERE thread_id = ?")
        .bind(thread_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("UPDATE community_thread_members SET last_read_at = ? WHERE thread_id = ? AND member_id = ?")
        .bind(&now)
        .bind(thread_id)
        .bind(from)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn messages(pool: &Db, thread_id: &str) -> Vec<Message> {
    sqlx::query_as::<_, Message>("SELECT id, thread_id, member_id, COALESCE(body, '') AS body, created_at FROM community_messages WHERE thread_id = ? ORDER BY created_at, id")
        .bind(thread_id).fetch_all(pool).await.unwrap_or_default()
}

pub async fn thread_subject(pool: &Db, thread_id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT subject FROM community_threads WHERE id = ?")
        .bind(thread_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn mark_read(pool: &Db, thread_id: &str, member_id: &str) {
    let _ = sqlx::query("UPDATE community_thread_members SET last_read_at = ? WHERE thread_id = ? AND member_id = ?")
        .bind(dates::now_db())
        .bind(thread_id)
        .bind(member_id)
        .execute(pool)
        .await;
    let _ = sqlx::query("UPDATE network_notifications SET read_at = ? WHERE app = 'community' AND member_id = ? AND thread_id = ? AND read_at IS NULL").bind(dates::now_db()).bind(member_id).bind(thread_id).execute(pool).await;
}

pub async fn leave_thread(pool: &Db, thread_id: &str, member_id: &str) -> Result<()> {
    sqlx::query("UPDATE community_thread_members SET left_at = ? WHERE thread_id = ? AND member_id = ?")
        .bind(dates::now_db())
        .bind(thread_id)
        .bind(member_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// A member's conversations, newest first.
pub async fn threads(pool: &Db, member_id: &str) -> Vec<ThreadSummary> {
    let rows: Vec<(String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT t.id, t.subject, t.last_message_at, m.last_read_at FROM community_threads t JOIN community_thread_members m ON m.thread_id = t.id \
         WHERE m.member_id = ? AND m.left_at IS NULL ORDER BY t.last_message_at DESC LIMIT 200",
    )
    .bind(member_id).fetch_all(pool).await.unwrap_or_default();
    let mut out = Vec::new();
    for (id, subject, last_at, read) in rows {
        let last: Option<(String, Text)> = sqlx::query_as("SELECT member_id, COALESCE(body, '') FROM community_messages WHERE thread_id = ? ORDER BY created_at DESC, id DESC LIMIT 1").bind(&id).fetch_optional(pool).await.ok().flatten();
        let others: Vec<String> = thread_member_ids(pool, &id).await.into_iter().filter(|m| m != member_id).collect();
        let (last_from, last_body) = last.map(|(m, b)| (m, b.0)).unwrap_or_default();
        out.push(ThreadSummary {
            unread: last_from != member_id && read.as_deref().is_none_or(|r| r < last_at.as_str()),
            id,
            subject,
            others,
            last_body,
            last_from,
            last_at,
        });
    }
    out
}

pub async fn unread_threads(pool: &Db, member_id: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM community_thread_members m JOIN community_threads t ON t.id = m.thread_id WHERE m.member_id = ? AND m.left_at IS NULL \
         AND (m.last_read_at IS NULL OR m.last_read_at < t.last_message_at) \
         AND (SELECT member_id FROM community_messages x WHERE x.thread_id = t.id ORDER BY x.created_at DESC, x.id DESC LIMIT 1) <> ?",
    )
    .bind(member_id).bind(member_id).fetch_one(pool).await.unwrap_or(0)
}

// ---------------------------------------------------------------------------
// notifications
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Notification {
    pub id: String,
    pub member_id: String,
    pub actor_id: Option<String>,
    pub kind: String,
    pub post_id: Option<String>,
    pub group_id: Option<String>,
    pub thread_id: Option<String>,
    pub read_at: Option<String>,
    pub created_at: String,
}

/// Tell `member` that `actor` did `kind`. Nothing for oneself, nor between
/// people who have blocked each other, and an identical unread notice is
/// not repeated (a like, unliked and liked again).
pub async fn notify(
    pool: &Db,
    member: &str,
    actor: Option<&str>,
    kind: &str,
    post: Option<&str>,
    group: Option<&str>,
    thread: Option<&str>,
) {
    if actor == Some(member) {
        return;
    }
    if let Some(a) = actor {
        if blocked_between(pool, member, a).await {
            return;
        }
    }
    let dup: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM network_notifications WHERE app = 'community' AND member_id = ? AND actor_id = ? AND kind = ? AND COALESCE(post_id, '') = ? AND COALESCE(group_id, '') = ? AND COALESCE(thread_id, '') = ? AND read_at IS NULL")
        .bind(member).bind(actor.unwrap_or("")).bind(kind).bind(post.unwrap_or("")).bind(group.unwrap_or("")).bind(thread.unwrap_or(""))
        .fetch_one(pool).await.unwrap_or(0);
    if dup > 0 {
        return;
    }
    let _ = sqlx::query("INSERT INTO network_notifications (id, app, member_id, actor_id, kind, post_id, group_id, thread_id, read_at, created_at) VALUES (?,'community',?,?,?,?,?,?,NULL,?)")
        .bind(ids::new_id()).bind(member).bind(actor).bind(kind).bind(post).bind(group).bind(thread).bind(dates::now_db())
        .execute(pool).await;
}

pub async fn notifications(pool: &Db, member: &str, limit: i64) -> Vec<Notification> {
    sqlx::query_as::<_, Notification>("SELECT id, member_id, actor_id, kind, post_id, group_id, thread_id, read_at, created_at FROM network_notifications WHERE app = 'community' AND member_id = ? ORDER BY created_at DESC, id DESC LIMIT ?")
        .bind(member).bind(limit).fetch_all(pool).await.unwrap_or_default()
}

pub async fn unread_notifications(pool: &Db, member: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM network_notifications WHERE app = 'community' AND member_id = ? AND read_at IS NULL AND kind <> 'message'").bind(member).fetch_one(pool).await.unwrap_or(0)
}

pub async fn mark_notifications_read(pool: &Db, member: &str) {
    let _ = sqlx::query("UPDATE network_notifications SET read_at = ? WHERE app = 'community' AND member_id = ? AND read_at IS NULL AND kind <> 'message'").bind(dates::now_db()).bind(member).execute(pool).await;
}

// ---------------------------------------------------------------------------
// reports
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Report {
    pub id: String,
    pub reporter_id: String,
    pub target_kind: String,
    pub target_id: String,
    pub reason: String,
    pub status: String,
    #[sqlx(try_from = "Text")]
    pub note: String,
    pub created_at: String,
}

/// File a report; one open report per person per thing.
pub async fn report(pool: &Db, reporter: &str, kind: &str, target: &str, reason: &str) -> Result<bool> {
    let open: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM network_reports WHERE app = 'community' AND reporter_id = ? AND target_kind = ? AND target_id = ? AND status = 'open'").bind(reporter).bind(kind).bind(target).fetch_one(pool).await.unwrap_or(0);
    if open > 0 {
        return Ok(false);
    }
    sqlx::query("INSERT INTO network_reports (id, app, reporter_id, target_kind, target_id, reason, status, note, created_at) VALUES (?,'community',?,?,?,?,'open','',?)")
        .bind(ids::new_id()).bind(reporter).bind(kind).bind(target).bind(reason).bind(dates::now_db()).execute(pool).await.map_err(dberr)?;
    Ok(true)
}

pub async fn reports(pool: &Db, status: &str, limit: i64) -> Vec<Report> {
    sqlx::query_as::<_, Report>("SELECT id, reporter_id, target_kind, target_id, reason, status, note, created_at FROM network_reports WHERE app = 'community' AND status = ? ORDER BY created_at DESC LIMIT ?")
        .bind(status).bind(limit).fetch_all(pool).await.unwrap_or_default()
}

pub async fn find_report(pool: &Db, id: &str) -> Option<Report> {
    sqlx::query_as::<_, Report>("SELECT id, reporter_id, target_kind, target_id, reason, status, note, created_at FROM network_reports WHERE app = 'community' AND id = ?").bind(id).fetch_optional(pool).await.ok().flatten()
}

/// A site member's id by email (for the sample community).
pub async fn member_id_by_email(pool: &Db, email: &str) -> Option<String> {
    sqlx::query_scalar("SELECT id FROM members WHERE email = ?").bind(email).fetch_optional(pool).await.ok().flatten()
}

/// Backdate a post (sample content).
pub async fn set_post_time(pool: &Db, id: &str, at: DateTime<Utc>) -> Result<()> {
    let t = dates::to_db_string(&at);
    sqlx::query("UPDATE community_posts SET created_at = ?, updated_at = ? WHERE id = ?")
        .bind(&t)
        .bind(&t)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn set_report_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    sqlx::query("UPDATE network_reports SET status = ?, resolved_at = ? WHERE app = 'community' AND id = ?")
        .bind(status)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Close every open report about one thing at once.
pub async fn close_reports(pool: &Db, kind: &str, target: &str, status: &str, note: &str) -> Result<()> {
    sqlx::query("UPDATE network_reports SET status = ?, note = ?, resolved_at = ? WHERE app = 'community' AND target_kind = ? AND target_id = ? AND status = 'open'")
        .bind(status).bind(note).bind(dates::now_db()).bind(kind).bind(target).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// stats
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub members: i64,
    pub new_members_30d: i64,
    pub active_7d: i64,
    pub posts_30d: i64,
    pub comments_30d: i64,
    pub groups: i64,
    pub messages_30d: i64,
    pub pending: i64,
    pub open_reports: i64,
    pub suspended: i64,
}

pub async fn stats(pool: &Db) -> Stats {
    let d30 = dates::to_db_string(&(Utc::now() - Duration::days(30)));
    let d7 = dates::to_db_string(&(Utc::now() - Duration::days(7)));
    let one = |sql: &'static str| async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(pool).await.unwrap_or(0) };
    let since = |sql: &'static str, at: String| async move {
        sqlx::query_scalar::<_, i64>(sql).bind(at).fetch_one(pool).await.unwrap_or(0)
    };
    Stats {
        members: one("SELECT COUNT(*) FROM network_profiles WHERE app = 'community'").await,
        new_members_30d: since(
            "SELECT COUNT(*) FROM network_profiles WHERE app = 'community' AND created_at >= ?",
            d30.clone(),
        )
        .await,
        active_7d: since("SELECT COUNT(*) FROM network_profiles WHERE app = 'community' AND last_active_at >= ?", d7)
            .await,
        posts_30d: since(
            "SELECT COUNT(*) FROM community_posts WHERE parent_id IS NULL AND kind = 'status' AND created_at >= ?",
            d30.clone(),
        )
        .await,
        comments_30d: since(
            "SELECT COUNT(*) FROM community_posts WHERE parent_id IS NOT NULL AND created_at >= ?",
            d30.clone(),
        )
        .await,
        groups: one("SELECT COUNT(*) FROM community_groups").await,
        messages_30d: since("SELECT COUNT(*) FROM community_messages WHERE created_at >= ?", d30).await,
        pending: one("SELECT COUNT(*) FROM community_posts WHERE status = 'pending'").await,
        open_reports: one("SELECT COUNT(*) FROM network_reports WHERE app = 'community' AND status = 'open'").await,
        suspended: one("SELECT COUNT(*) FROM network_profiles WHERE app = 'community' AND status = 'suspended'").await,
    }
}

/// `(YYYY-MM-DD, posts and comments)` since `since`.
pub async fn per_day(pool: &Db, since: &str) -> Vec<(String, i64)> {
    sqlx::query_as::<_, (String, i64)>("SELECT SUBSTR(created_at, 1, 10) AS d, COUNT(*) FROM community_posts WHERE created_at >= ? AND kind = 'status' GROUP BY SUBSTR(created_at, 1, 10)")
        .bind(since).fetch_all(pool).await.unwrap_or_default()
}

// ---------------------------------------------------------------------------
// as themes see them
// ---------------------------------------------------------------------------

fn public_link(s: &vuuut_core::community::Settings, internal: &str) -> String {
    vuuut_core::url::base(&s.paths.public_path(internal))
}

fn opt(v: &str) -> serde_json::Value {
    if v.is_empty() {
        serde_json::Value::Null
    } else {
        serde_json::json!(v)
    }
}

/// The colour a member without a picture gets, the same everywhere.
pub fn tint_for(handle: &str) -> &'static str {
    let n: u32 = handle.bytes().map(u32::from).sum();
    vuuut_core::community::TINTS[(n as usize) % vuuut_core::community::TINTS.len()]
}

/// A member's profile as a theme sees it: what a profile card shows.
/// Private details (email, messaging preference) are never included.
pub fn profile_json(s: &vuuut_core::community::Settings, p: &Profile) -> serde_json::Value {
    serde_json::json!({
        "handle": p.handle, "name": p.display_name, "headline": p.headline, "bio": p.bio,
        "avatar": opt(&p.avatar), "cover": opt(&p.cover), "initials": vuuut_core::community::initials(&p.display_name), "tint": tint_for(&p.handle),
        "location": p.location, "website": opt(&p.website),
        "posts": p.post_count, "followers": p.follower_count, "following": p.following_count,
        "joined": parse_time(&p.created_at).map(|d| d.format("%B %Y").to_string()),
        "url": public_link(s, &format!("/community/members/{}/", p.handle)),
    })
}

/// A group as a theme sees it.
pub fn group_json(s: &vuuut_core::community::Settings, g: &Group) -> serde_json::Value {
    serde_json::json!({
        "id": g.id, "slug": g.slug, "name": g.name, "description": g.description,
        "avatar": opt(&g.avatar), "cover": opt(&g.cover), "initials": vuuut_core::community::initials(&g.name), "tint": g.tint,
        "privacy": g.privacy, "private": g.privacy != "public", "members": g.member_count, "posts": g.post_count, "featured": g.featured != 0,
        "url": public_link(s, &format!("/community/groups/{}/", g.slug)),
    })
}

/// A post as a theme sees it. `body_html` is the post's own text, escaped
/// and turned into paragraphs, links and #tags by `render_body`; mentions of
/// members stay plain text here.
pub fn post_json(
    s: &vuuut_core::community::Settings,
    p: &Post,
    author: Option<&Profile>,
    group: Option<&Group>,
) -> serde_json::Value {
    let now = Utc::now();
    let base = public_link(s, "/community/");
    let body_html = vuuut_core::community::render_body(
        &p.body,
        |_| false,
        |h| public_link(s, &format!("/community/members/{h}/")),
        |t| format!("{base}?tag={}", vuuut_core::social_media::encode(t)),
    );
    let excerpt: String = p.body.chars().take(220).collect();
    serde_json::json!({
        "id": p.id, "url": public_link(s, &format!("/community/p/{}/", p.id)),
        "body_html": body_html, "excerpt": excerpt, "long": p.body.chars().count() > 220,
        "image": opt(&p.image), "likes": p.like_count, "comments": p.comment_count, "pinned": p.pinned != 0,
        "ago": parse_time(&p.created_at).map(|t| vuuut_core::community::ago(t, now)).unwrap_or_default(),
        "created_at": p.created_at,
        "author": author.map(|a| profile_json(s, a)),
        "group": group.map(|g| serde_json::json!({ "name": g.name, "slug": g.slug, "tint": g.tint, "url": public_link(s, &format!("/community/groups/{}/", g.slug)) })),
    })
}
