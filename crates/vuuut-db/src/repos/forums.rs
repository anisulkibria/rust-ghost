//! Forums & Discussion Boards: the board's structure, topics and their
//! numbered posts, likes, forum profiles, read positions, watching,
//! bookmarks, notifications and reports.
//!
//! Every value is bound; `IN (…)` lists are built from `?` placeholders.
//! Long columns are MEDIUMTEXT on MySQL and read through
//! [`crate::types::Text`] after a COALESCE. Counters (replies, likes, a
//! forum's topics and posts, a member's posts) are recomputed with
//! `COUNT(*)` subqueries after each change rather than incremented, so they
//! cannot drift, and nothing uses `SUM()` (MySQL returns it as DECIMAL,
//! which `Any` cannot read) or an upsert (no portable spelling). The forum
//! pages are personal and never page-cached, so there is no `touch()`.

use super::dberr;
use crate::types::Text;
use crate::Db;
use chrono::{DateTime, Duration, Utc};
use std::collections::{HashMap, HashSet};
use vuuut_core::forums::{tags_to_db, ForumInput};
use vuuut_core::{dates, ids, Result};

pub fn parse_time(s: &str) -> Option<DateTime<Utc>> {
    dates::from_db_string(s)
}

fn marks(n: usize) -> String {
    vec!["?"; n.max(1)].join(", ")
}

fn like_term(s: &str) -> String {
    format!("%{}%", s.trim().to_lowercase().replace(['%', '_'], ""))
}

// ---------------------------------------------------------------------------
// the board: categories and forums
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Forum {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: String,
    pub slug: String,
    pub name: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub icon: String,
    pub tint: String,
    pub position: i64,
    pub read_access: String,
    pub post_access: String,
    pub layout: String,
    pub locked: i64,
    pub moderation: String,
    pub topic_count: i64,
    pub post_count: i64,
    pub last_topic_id: Option<String>,
    pub last_post_id: Option<String>,
    pub last_member_id: Option<String>,
    pub last_post_at: Option<String>,
    pub created_at: String,
}

impl Forum {
    pub fn is_category(&self) -> bool {
        self.kind == "category"
    }
    pub fn access(&self) -> vuuut_core::forums::Access {
        vuuut_core::forums::Access::from_key(&self.read_access)
    }
    pub fn posting(&self) -> vuuut_core::forums::PostAccess {
        vuuut_core::forums::PostAccess::from_key(&self.post_access)
    }
    pub fn qa(&self) -> bool {
        self.layout == "qa"
    }
}

const FORUM_COLS: &str = "id, parent_id, kind, slug, name, COALESCE(description, '') AS description, icon, tint, position, read_access, post_access, layout, locked, moderation, \
topic_count, post_count, last_topic_id, last_post_id, last_member_id, last_post_at, created_at";

/// The whole tree, in display order.
pub async fn all_forums(pool: &Db) -> Vec<Forum> {
    sqlx::query_as::<_, Forum>(&format!("SELECT {FORUM_COLS} FROM forum_forums ORDER BY position, name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_forum(pool: &Db, id: &str) -> Option<Forum> {
    sqlx::query_as::<_, Forum>(&format!("SELECT {FORUM_COLS} FROM forum_forums WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn forum_by_slug(pool: &Db, slug: &str) -> Option<Forum> {
    sqlx::query_as::<_, Forum>(&format!("SELECT {FORUM_COLS} FROM forum_forums WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

async fn unique_forum_slug(pool: &Db, wanted: &str, except: &str) -> String {
    let base = if wanted.is_empty() {
        "forum".to_string()
    } else if vuuut_core::forums::RESERVED_SLUGS.contains(&wanted) {
        format!("{wanted}-forum")
    } else {
        wanted.to_string()
    };
    let mut candidate = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM forum_forums WHERE slug = ? AND id <> ?")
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

/// Create or update a category or forum. `parent` has been checked by the caller.
pub async fn save_forum(pool: &Db, id: Option<&str>, f: &ForumInput, parent: Option<&str>) -> Result<String> {
    let now = dates::now_db();
    let id = match id {
        Some(id) => id.to_string(),
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO forum_forums (id, slug, name, created_at, updated_at) VALUES (?,?,?,?,?)")
                .bind(&id)
                .bind(ids::new_id())
                .bind(&f.name)
                .bind(&now)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(dberr)?;
            id
        }
    };
    let slug = unique_forum_slug(pool, &f.slug, &id).await;
    sqlx::query(
        "UPDATE forum_forums SET parent_id = ?, kind = ?, slug = ?, name = ?, description = ?, icon = ?, tint = ?, position = ?, read_access = ?, post_access = ?, layout = ?, locked = ?, moderation = ?, updated_at = ? WHERE id = ?",
    )
    .bind(parent).bind(&f.kind).bind(&slug).bind(&f.name).bind(&f.description).bind(&f.icon).bind(&f.tint).bind(f.position).bind(&f.read_access).bind(&f.post_access).bind(&f.layout).bind(i64::from(f.locked)).bind(&f.moderation).bind(&now).bind(&id)
    .execute(pool).await.map_err(dberr)?;
    Ok(id)
}

pub async fn set_forum_position(pool: &Db, id: &str, position: i64) -> Result<()> {
    sqlx::query("UPDATE forum_forums SET position = ? WHERE id = ?")
        .bind(position)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn child_count(pool: &Db, id: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM forum_forums WHERE parent_id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

/// Delete a forum (or an empty category) with every topic in it.
pub async fn delete_forum(pool: &Db, id: &str) -> Result<()> {
    let topics: Vec<String> = sqlx::query_scalar("SELECT id FROM forum_topics WHERE forum_id = ?")
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    for t in &topics {
        delete_topic(pool, t).await?;
    }
    sqlx::query("DELETE FROM forum_subscriptions WHERE target_kind = 'forum' AND target_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM forum_forums WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// A forum's topic and post counts and its newest post, recomputed.
pub async fn recount_forum(pool: &Db, forum_id: &str) {
    let _ = sqlx::query(
        "UPDATE forum_forums SET \
         topic_count = (SELECT COUNT(*) FROM forum_topics t WHERE t.forum_id = ? AND t.status = 'published'), \
         post_count = (SELECT COUNT(*) FROM forum_posts p JOIN forum_topics t ON t.id = p.topic_id WHERE t.forum_id = ? AND t.status = 'published' AND p.status = 'published') \
         WHERE id = ?",
    )
    .bind(forum_id).bind(forum_id).bind(forum_id)
    .execute(pool).await;
    let last: Option<(String, String, String, String)> = sqlx::query_as(
        "SELECT p.id, p.topic_id, p.member_id, p.created_at FROM forum_posts p JOIN forum_topics t ON t.id = p.topic_id \
         WHERE t.forum_id = ? AND t.status = 'published' AND p.status = 'published' ORDER BY p.created_at DESC, p.id DESC LIMIT 1",
    )
    .bind(forum_id).fetch_optional(pool).await.ok().flatten();
    let (post, topic, member, at) = match last {
        Some((p, t, m, a)) => (Some(p), Some(t), Some(m), Some(a)),
        None => (None, None, None, None),
    };
    let _ = sqlx::query("UPDATE forum_forums SET last_post_id = ?, last_topic_id = ?, last_member_id = ?, last_post_at = ? WHERE id = ?").bind(post).bind(topic).bind(member).bind(at).bind(forum_id).execute(pool).await;
}

// ---------------------------------------------------------------------------
// topics
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Topic {
    pub id: String,
    pub forum_id: String,
    pub member_id: String,
    pub title: String,
    pub slug: String,
    pub tags: String,
    pub status: String,
    pub sticky: i64,
    pub locked: i64,
    pub solved_post_id: Option<String>,
    pub view_count: i64,
    pub reply_count: i64,
    pub like_count: i64,
    pub last_number: i64,
    pub first_post_id: Option<String>,
    pub last_post_id: Option<String>,
    pub last_member_id: Option<String>,
    pub last_post_at: String,
    pub created_at: String,
}

impl Topic {
    pub fn tags(&self) -> Vec<String> {
        vuuut_core::forums::tags_from_db(&self.tags)
    }
    pub fn created(&self) -> DateTime<Utc> {
        parse_time(&self.created_at).unwrap_or_else(Utc::now)
    }
    pub fn last_at(&self) -> DateTime<Utc> {
        parse_time(&self.last_post_at).unwrap_or_else(Utc::now)
    }
}

const TOPIC_COLS: &str = "id, forum_id, member_id, title, slug, tags, status, sticky, locked, solved_post_id, view_count, reply_count, like_count, last_number, first_post_id, last_post_id, last_member_id, last_post_at, created_at";

pub async fn find_topic(pool: &Db, id: &str) -> Option<Topic> {
    sqlx::query_as::<_, Topic>(&format!("SELECT {TOPIC_COLS} FROM forum_topics WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn topic_by_slug(pool: &Db, slug: &str) -> Option<Topic> {
    sqlx::query_as::<_, Topic>(&format!("SELECT {TOPIC_COLS} FROM forum_topics WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn topics_by_ids(pool: &Db, ids: &[String]) -> HashMap<String, Topic> {
    let mut out = HashMap::new();
    for chunk in ids.chunks(200) {
        let sql = format!("SELECT {TOPIC_COLS} FROM forum_topics WHERE id IN ({})", marks(chunk.len()));
        let mut q = sqlx::query_as::<_, Topic>(&sql);
        for id in chunk {
            q = q.bind(id);
        }
        for t in q.fetch_all(pool).await.unwrap_or_default() {
            out.insert(t.id.clone(), t);
        }
    }
    out
}

async fn unique_topic_slug(pool: &Db, title: &str, except: &str) -> String {
    let wanted: String =
        vuuut_core::directory::slugify(title).chars().take(70).collect::<String>().trim_matches('-').to_string();
    let base = if wanted.is_empty() {
        "topic".to_string()
    } else if vuuut_core::forums::RESERVED_SLUGS.contains(&wanted.as_str()) {
        format!("{wanted}-topic")
    } else {
        wanted
    };
    let mut candidate = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM forum_topics WHERE slug = ? AND id <> ?")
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

pub struct NewTopic<'a> {
    pub forum_id: &'a str,
    pub member_id: &'a str,
    pub title: &'a str,
    pub tags: &'a [String],
    pub body: &'a str,
    /// `published` or `pending`.
    pub status: &'a str,
}

/// A topic and its opening post (number 1).
pub async fn create_topic(pool: &Db, n: &NewTopic<'_>) -> Result<(Topic, Post)> {
    let id = ids::new_id();
    let now = dates::now_db();
    let slug = unique_topic_slug(pool, n.title, &id).await;
    sqlx::query("INSERT INTO forum_topics (id, forum_id, member_id, title, slug, tags, status, last_member_id, last_post_at, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?)")
        .bind(&id).bind(n.forum_id).bind(n.member_id).bind(n.title).bind(&slug).bind(tags_to_db(n.tags)).bind(n.status).bind(n.member_id).bind(&now).bind(&now).bind(&now)
        .execute(pool).await.map_err(dberr)?;
    let post = create_post(
        pool,
        &NewPost { topic_id: &id, member_id: n.member_id, body: n.body, reply_to: None, status: n.status },
    )
    .await?;
    sqlx::query("UPDATE forum_topics SET first_post_id = ? WHERE id = ?")
        .bind(&post.id)
        .bind(&id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    recount_topic(pool, &id).await;
    Ok((find_topic(pool, &id).await.unwrap_or_default(), post))
}

/// Which topics a list shows. Every filter narrows.
#[derive(Debug, Default)]
pub struct TopicQuery<'a> {
    pub forum_id: Option<&'a str>,
    /// Only topics in these forums (the ones the viewer may read).
    pub forum_ids: Option<&'a [String]>,
    pub author: Option<&'a str>,
    pub tag: Option<&'a str>,
    /// In the title, or (with `search_posts`) in any post.
    pub search: Option<&'a str>,
    pub search_posts: bool,
    pub unanswered: bool,
    /// Topics this member has read before and that have news since.
    pub unread_for: Option<&'a str>,
    /// Topics this member watches.
    pub watched_by: Option<&'a str>,
    /// `None` — published (plus `pending_for`'s own); `Some("any")`; or a status.
    pub status: Option<&'a str>,
    pub pending_for: Option<&'a str>,
    /// `Some(true)` only announcements, `Some(false)` none of them.
    pub announcements: Option<bool>,
    pub sticky_first: bool,
    /// Created since (for "top this week").
    pub since: Option<&'a str>,
    /// `latest` (last post), `new` (created), `top` (likes and replies), `views`.
    pub order: &'a str,
    pub limit: i64,
    pub offset: i64,
}

fn topic_where(q: &TopicQuery<'_>) -> Option<(String, Vec<String>)> {
    let mut wh: Vec<String> = Vec::new();
    let mut binds: Vec<String> = Vec::new();
    match (q.status, q.pending_for) {
        (Some("any"), _) => {}
        (Some(s), _) => {
            wh.push("t.status = ?".into());
            binds.push(s.into());
        }
        (None, Some(m)) => {
            wh.push("(t.status = 'published' OR (t.status = 'pending' AND t.member_id = ?))".into());
            binds.push(m.into());
        }
        (None, None) => wh.push("t.status = 'published'".into()),
    }
    if let Some(f) = q.forum_id {
        wh.push("t.forum_id = ?".into());
        binds.push(f.into());
    }
    if let Some(list) = q.forum_ids {
        if list.is_empty() {
            return None;
        }
        wh.push(format!("t.forum_id IN ({})", marks(list.len())));
        binds.extend(list.iter().cloned());
    }
    if let Some(a) = q.author {
        wh.push("t.member_id = ?".into());
        binds.push(a.into());
    }
    if let Some(t) = q.tag {
        wh.push("t.tags LIKE ?".into());
        binds.push(format!("%,{t},%"));
    }
    if let Some(s) = q.search.map(str::trim).filter(|s| !s.is_empty()) {
        if q.search_posts {
            wh.push("(LOWER(t.title) LIKE ? OR t.id IN (SELECT p.topic_id FROM forum_posts p WHERE p.status = 'published' AND LOWER(p.body) LIKE ?))".into());
            binds.push(like_term(s));
            binds.push(like_term(s));
        } else {
            wh.push("LOWER(t.title) LIKE ?".into());
            binds.push(like_term(s));
        }
    }
    if q.unanswered {
        wh.push("t.reply_count = 0".into());
    }
    if let Some(m) = q.unread_for {
        wh.push(
            "t.id IN (SELECT r.topic_id FROM forum_reads r WHERE r.member_id = ? AND r.last_number < t.last_number)"
                .into(),
        );
        binds.push(m.into());
    }
    if let Some(m) = q.watched_by {
        wh.push(
            "t.id IN (SELECT s.target_id FROM forum_subscriptions s WHERE s.member_id = ? AND s.target_kind = 'topic')"
                .into(),
        );
        binds.push(m.into());
    }
    match q.announcements {
        Some(true) => wh.push("t.sticky = 2".into()),
        Some(false) => wh.push("t.sticky < 2".into()),
        None => {}
    }
    if let Some(s) = q.since {
        wh.push("t.created_at >= ?".into());
        binds.push(s.into());
    }
    let filter = if wh.is_empty() { String::new() } else { format!(" WHERE {}", wh.join(" AND ")) };
    Some((filter, binds))
}

/// A page of topics, and how many match in all.
pub async fn topics(pool: &Db, q: &TopicQuery<'_>) -> (Vec<Topic>, i64) {
    let Some((filter, binds)) = topic_where(q) else { return (Vec::new(), 0) };
    let count_sql = format!("SELECT COUNT(*) FROM forum_topics t{filter}");
    let mut c = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &binds {
        c = c.bind(b.clone());
    }
    let total = c.fetch_one(pool).await.unwrap_or(0);
    let order = match q.order {
        "new" => "t.created_at DESC",
        "top" => "t.like_count + t.reply_count DESC, t.view_count DESC, t.last_post_at DESC",
        "views" => "t.view_count DESC, t.last_post_at DESC",
        _ => "t.last_post_at DESC",
    };
    let order = if q.sticky_first { format!("t.sticky DESC, {order}") } else { order.to_string() };
    let cols = TOPIC_COLS.split(", ").map(|c| format!("t.{c}")).collect::<Vec<_>>().join(", ");
    let sql = format!("SELECT {cols} FROM forum_topics t{filter} ORDER BY {order}, t.id DESC LIMIT ? OFFSET ?");
    let mut qq = sqlx::query_as::<_, Topic>(&sql);
    for b in &binds {
        qq = qq.bind(b.clone());
    }
    let rows =
        qq.bind(if q.limit > 0 { q.limit } else { 20 }).bind(q.offset.max(0)).fetch_all(pool).await.unwrap_or_default();
    (rows, total)
}

pub async fn set_topic_flags(pool: &Db, id: &str, sticky: i64, locked: bool) -> Result<()> {
    sqlx::query("UPDATE forum_topics SET sticky = ?, locked = ?, updated_at = ? WHERE id = ?")
        .bind(sticky.clamp(0, 2))
        .bind(i64::from(locked))
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn edit_topic(pool: &Db, id: &str, title: &str, tags: &[String]) -> Result<()> {
    sqlx::query("UPDATE forum_topics SET title = ?, tags = ?, updated_at = ? WHERE id = ?")
        .bind(title)
        .bind(tags_to_db(tags))
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn move_topic(pool: &Db, id: &str, forum_id: &str) -> Result<()> {
    let old = find_topic(pool, id).await;
    sqlx::query("UPDATE forum_topics SET forum_id = ?, updated_at = ? WHERE id = ?")
        .bind(forum_id)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    if let Some(o) = old {
        recount_forum(pool, &o.forum_id).await;
    }
    recount_forum(pool, forum_id).await;
    Ok(())
}

/// Publish, hold or hide a topic; its opening post follows.
pub async fn set_topic_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    let now = dates::now_db();
    sqlx::query("UPDATE forum_topics SET status = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("UPDATE forum_posts SET status = ?, updated_at = ? WHERE topic_id = ? AND number = 1")
        .bind(status)
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    recount_topic(pool, id).await;
    Ok(())
}

pub async fn set_solved(pool: &Db, topic_id: &str, post_id: Option<&str>) -> Result<()> {
    let before = find_topic(pool, topic_id).await.and_then(|t| t.solved_post_id);
    sqlx::query("UPDATE forum_topics SET solved_post_id = ? WHERE id = ?")
        .bind(post_id)
        .bind(topic_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    for p in before.iter().map(String::as_str).chain(post_id) {
        if let Some(post) = find_post(pool, p).await {
            recount_profile(pool, &post.member_id).await;
        }
    }
    Ok(())
}

pub async fn add_view(pool: &Db, id: &str) {
    let _ =
        sqlx::query("UPDATE forum_topics SET view_count = view_count + 1 WHERE id = ?").bind(id).execute(pool).await;
}

/// A topic with every post, like, bookmark, read, watch, report and
/// notification that belongs to it.
pub async fn delete_topic(pool: &Db, id: &str) -> Result<()> {
    let topic = find_topic(pool, id).await;
    let posts: Vec<String> = sqlx::query_scalar("SELECT id FROM forum_posts WHERE topic_id = ?")
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    let authors: Vec<String> = sqlx::query_scalar("SELECT DISTINCT member_id FROM forum_posts WHERE topic_id = ?")
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    for chunk in posts.chunks(200) {
        for (table, filter) in [
            ("network_likes", "app = 'forums' AND post_id"),
            ("forum_bookmarks", "post_id"),
            ("network_reports", "app = 'forums' AND target_kind = 'post' AND target_id"),
        ] {
            let sql = format!("DELETE FROM {table} WHERE {filter} IN ({})", marks(chunk.len()));
            let mut q = sqlx::query(&sql);
            for p in chunk {
                q = q.bind(p);
            }
            q.execute(pool).await.map_err(dberr)?;
        }
    }
    for sql in [
        "DELETE FROM forum_posts WHERE topic_id = ?",
        "DELETE FROM forum_reads WHERE topic_id = ?",
        "DELETE FROM network_notifications WHERE app = 'forums' AND topic_id = ?",
        "DELETE FROM forum_subscriptions WHERE target_kind = 'topic' AND target_id = ?",
        "DELETE FROM forum_topics WHERE id = ?",
    ] {
        sqlx::query(sql).bind(id).execute(pool).await.map_err(dberr)?;
    }
    if let Some(t) = topic {
        recount_forum(pool, &t.forum_id).await;
    }
    for a in authors {
        recount_profile(pool, &a).await;
    }
    Ok(())
}

/// A topic's replies, likes, newest post and highest number, recomputed —
/// and its forum's, and its authors'.
pub async fn recount_topic(pool: &Db, topic_id: &str) {
    let _ = sqlx::query(
        "UPDATE forum_topics SET \
         reply_count = (SELECT COUNT(*) FROM forum_posts p WHERE p.topic_id = ? AND p.status = 'published' AND p.number > 1), \
         like_count = (SELECT COUNT(*) FROM network_likes l JOIN forum_posts p ON p.id = l.post_id WHERE l.app = 'forums' AND p.topic_id = ? AND p.status = 'published'), \
         last_number = COALESCE((SELECT MAX(p.number) FROM forum_posts p WHERE p.topic_id = ? AND p.status = 'published'), 1) \
         WHERE id = ?",
    )
    .bind(topic_id).bind(topic_id).bind(topic_id).bind(topic_id)
    .execute(pool).await;
    let last: Option<(String, String, String)> = sqlx::query_as("SELECT id, member_id, created_at FROM forum_posts WHERE topic_id = ? AND status = 'published' ORDER BY number DESC LIMIT 1")
        .bind(topic_id).fetch_optional(pool).await.ok().flatten();
    if let Some((p, m, at)) = last {
        let _ =
            sqlx::query("UPDATE forum_topics SET last_post_id = ?, last_member_id = ?, last_post_at = ? WHERE id = ?")
                .bind(p)
                .bind(m)
                .bind(at)
                .bind(topic_id)
                .execute(pool)
                .await;
    }
    if let Some(t) = find_topic(pool, topic_id).await {
        recount_forum(pool, &t.forum_id).await;
        recount_profile(pool, &t.member_id).await;
    }
}

// ---------------------------------------------------------------------------
// posts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Post {
    pub id: String,
    pub topic_id: String,
    pub member_id: String,
    pub number: i64,
    pub reply_to_id: Option<String>,
    #[sqlx(try_from = "Text")]
    pub body: String,
    pub status: String,
    pub like_count: i64,
    pub edit_count: i64,
    pub edited_at: Option<String>,
    pub created_at: String,
}

impl Post {
    pub fn created(&self) -> DateTime<Utc> {
        parse_time(&self.created_at).unwrap_or_else(Utc::now)
    }
}

const POST_COLS: &str = "id, topic_id, member_id, number, reply_to_id, COALESCE(body, '') AS body, status, like_count, edit_count, edited_at, created_at";
const P_COLS: &str = "p.id, p.topic_id, p.member_id, p.number, p.reply_to_id, COALESCE(p.body, '') AS body, p.status, p.like_count, p.edit_count, p.edited_at, p.created_at";

pub struct NewPost<'a> {
    pub topic_id: &'a str,
    pub member_id: &'a str,
    pub body: &'a str,
    pub reply_to: Option<&'a str>,
    pub status: &'a str,
}

/// A post at the end of its topic.
pub async fn create_post(pool: &Db, n: &NewPost<'_>) -> Result<Post> {
    let id = ids::new_id();
    let now = dates::now_db();
    let number: i64 =
        sqlx::query_scalar::<_, i64>("SELECT COALESCE(MAX(number), 0) FROM forum_posts WHERE topic_id = ?")
            .bind(n.topic_id)
            .fetch_one(pool)
            .await
            .unwrap_or(0)
            + 1;
    sqlx::query("INSERT INTO forum_posts (id, topic_id, member_id, number, reply_to_id, body, status, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?)")
        .bind(&id).bind(n.topic_id).bind(n.member_id).bind(number).bind(n.reply_to).bind(n.body).bind(n.status).bind(&now).bind(&now)
        .execute(pool).await.map_err(dberr)?;
    if number > 1 {
        recount_topic(pool, n.topic_id).await;
    }
    recount_profile(pool, n.member_id).await;
    touch_seen(pool, n.member_id).await;
    Ok(find_post(pool, &id).await.unwrap_or_default())
}

pub async fn find_post(pool: &Db, id: &str) -> Option<Post> {
    sqlx::query_as::<_, Post>(&format!("SELECT {POST_COLS} FROM forum_posts WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn posts_by_ids(pool: &Db, ids: &[String]) -> HashMap<String, Post> {
    let mut out = HashMap::new();
    for chunk in ids.chunks(200) {
        let sql = format!("SELECT {POST_COLS} FROM forum_posts WHERE id IN ({})", marks(chunk.len()));
        let mut q = sqlx::query_as::<_, Post>(&sql);
        for id in chunk {
            q = q.bind(id);
        }
        for p in q.fetch_all(pool).await.unwrap_or_default() {
            out.insert(p.id.clone(), p);
        }
    }
    out
}

/// The posts of a topic a reader sees: published, plus `viewer`'s own
/// held ones, or everything when `all` (moderators). Returns the page and
/// the total.
pub async fn topic_posts(
    pool: &Db,
    topic_id: &str,
    viewer: Option<&str>,
    all: bool,
    limit: i64,
    offset: i64,
) -> (Vec<Post>, i64) {
    let (filter, bind_viewer) = if all {
        ("topic_id = ?", false)
    } else {
        ("topic_id = ? AND (status = 'published' OR (status = 'pending' AND member_id = ?))", true)
    };
    let c_sql = format!("SELECT COUNT(*) FROM forum_posts WHERE {filter}");
    let mut c = sqlx::query_scalar::<_, i64>(&c_sql).bind(topic_id);
    if bind_viewer {
        c = c.bind(viewer.unwrap_or(""));
    }
    let total = c.fetch_one(pool).await.unwrap_or(0);
    let sql = format!("SELECT {POST_COLS} FROM forum_posts WHERE {filter} ORDER BY number LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, Post>(&sql).bind(topic_id);
    if bind_viewer {
        q = q.bind(viewer.unwrap_or(""));
    }
    (q.bind(limit.max(1)).bind(offset.max(0)).fetch_all(pool).await.unwrap_or_default(), total)
}

/// Where post `number` falls among the posts a reader sees (1-based).
pub async fn position_in_topic(pool: &Db, topic_id: &str, number: i64, viewer: Option<&str>, all: bool) -> i64 {
    let sql = if all {
        "SELECT COUNT(*) FROM forum_posts WHERE topic_id = ? AND number <= ? AND (? = '' OR ? <> '')"
    } else {
        "SELECT COUNT(*) FROM forum_posts WHERE topic_id = ? AND number <= ? AND (status = 'published' OR (status = 'pending' AND member_id = ? AND ? <> ''))"
    };
    let v = viewer.unwrap_or("");
    sqlx::query_scalar::<_, i64>(sql)
        .bind(topic_id)
        .bind(number)
        .bind(v)
        .bind(v)
        .fetch_one(pool)
        .await
        .unwrap_or(1)
        .max(1)
}

pub async fn edit_post(pool: &Db, id: &str, body: &str) -> Result<()> {
    let now = dates::now_db();
    sqlx::query(
        "UPDATE forum_posts SET body = ?, edit_count = edit_count + 1, edited_at = ?, updated_at = ? WHERE id = ?",
    )
    .bind(body)
    .bind(&now)
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(())
}

/// Publish, hold or hide one post. The opening post carries its topic.
pub async fn set_post_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    let Some(p) = find_post(pool, id).await else { return Ok(()) };
    if p.number == 1 {
        return set_topic_status(pool, &p.topic_id, status).await;
    }
    sqlx::query("UPDATE forum_posts SET status = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    recount_topic(pool, &p.topic_id).await;
    recount_profile(pool, &p.member_id).await;
    Ok(())
}

/// Delete one reply (the opening post deletes its whole topic).
pub async fn delete_post(pool: &Db, id: &str) -> Result<()> {
    let Some(p) = find_post(pool, id).await else { return Ok(()) };
    if p.number == 1 {
        return delete_topic(pool, &p.topic_id).await;
    }
    for sql in [
        "DELETE FROM network_likes WHERE app = 'forums' AND post_id = ?",
        "DELETE FROM forum_bookmarks WHERE post_id = ?",
        "DELETE FROM network_reports WHERE app = 'forums' AND target_kind = 'post' AND target_id = ?",
        "DELETE FROM network_notifications WHERE app = 'forums' AND post_id = ?",
        "DELETE FROM forum_posts WHERE id = ?",
    ] {
        sqlx::query(sql).bind(id).execute(pool).await.map_err(dberr)?;
    }
    sqlx::query("UPDATE forum_posts SET reply_to_id = NULL WHERE reply_to_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    if find_topic(pool, &p.topic_id).await.and_then(|t| t.solved_post_id).as_deref() == Some(id) {
        sqlx::query("UPDATE forum_topics SET solved_post_id = NULL WHERE id = ?")
            .bind(&p.topic_id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    recount_topic(pool, &p.topic_id).await;
    recount_profile(pool, &p.member_id).await;
    Ok(())
}

/// Published posts a member wrote in readable forums, newest first.
pub async fn member_posts(pool: &Db, member_id: &str, forum_ids: &[String], limit: i64) -> Vec<Post> {
    if forum_ids.is_empty() {
        return Vec::new();
    }
    let sql = format!(
        "SELECT {P_COLS} FROM forum_posts p JOIN forum_topics t ON t.id = p.topic_id WHERE p.member_id = ? AND p.status = 'published' AND t.status = 'published' AND t.forum_id IN ({}) ORDER BY p.created_at DESC LIMIT ?",
        marks(forum_ids.len())
    );
    let mut q = sqlx::query_as::<_, Post>(&sql).bind(member_id);
    for f in forum_ids {
        q = q.bind(f);
    }
    q.bind(limit).fetch_all(pool).await.unwrap_or_default()
}

/// Posts whose text matches, in readable forums, newest first.
pub async fn search_posts(pool: &Db, term: &str, forum_ids: &[String], limit: i64, offset: i64) -> (Vec<Post>, i64) {
    if forum_ids.is_empty() || term.trim().is_empty() {
        return (Vec::new(), 0);
    }
    let filter = format!(
        "FROM forum_posts p JOIN forum_topics t ON t.id = p.topic_id WHERE p.status = 'published' AND t.status = 'published' AND t.forum_id IN ({}) AND (LOWER(p.body) LIKE ? OR (p.number = 1 AND LOWER(t.title) LIKE ?))",
        marks(forum_ids.len())
    );
    let c_sql = format!("SELECT COUNT(*) {filter}");
    let mut c = sqlx::query_scalar::<_, i64>(&c_sql);
    for f in forum_ids {
        c = c.bind(f);
    }
    let total = c.bind(like_term(term)).bind(like_term(term)).fetch_one(pool).await.unwrap_or(0);
    let q_sql = format!("SELECT {P_COLS} {filter} ORDER BY p.created_at DESC LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, Post>(&q_sql);
    for f in forum_ids {
        q = q.bind(f);
    }
    (
        q.bind(like_term(term))
            .bind(like_term(term))
            .bind(limit)
            .bind(offset.max(0))
            .fetch_all(pool)
            .await
            .unwrap_or_default(),
        total,
    )
}

/// Staff list: posts by status, newest first.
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
    if let Some(s) = search.map(str::trim).filter(|s| !s.is_empty()) {
        wh.push("LOWER(body) LIKE ?");
        binds.push(like_term(s));
    }
    let filter = if wh.is_empty() { String::new() } else { format!(" WHERE {}", wh.join(" AND ")) };
    let c_sql = format!("SELECT COUNT(*) FROM forum_posts{filter}");
    let mut c = sqlx::query_scalar::<_, i64>(&c_sql);
    for b in &binds {
        c = c.bind(b.clone());
    }
    let total = c.fetch_one(pool).await.unwrap_or(0);
    let q_sql =
        format!("SELECT {POST_COLS} FROM forum_posts{filter} ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, Post>(&q_sql);
    for b in &binds {
        q = q.bind(b.clone());
    }
    (q.bind(limit.max(1)).bind(offset.max(0)).fetch_all(pool).await.unwrap_or_default(), total)
}

/// Published posts by a member, for the new-member moderation rule.
pub async fn published_count(pool: &Db, member_id: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM forum_posts WHERE member_id = ? AND status = 'published'")
        .bind(member_id)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

/// Like or unlike; returns whether it is liked now.
pub async fn toggle_like(pool: &Db, post_id: &str, member_id: &str) -> Result<bool> {
    let had = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM network_likes WHERE app = 'forums' AND post_id = ? AND member_id = ?",
    )
    .bind(post_id)
    .bind(member_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0;
    if had {
        sqlx::query("DELETE FROM network_likes WHERE app = 'forums' AND post_id = ? AND member_id = ?")
            .bind(post_id)
            .bind(member_id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    } else {
        sqlx::query("INSERT INTO network_likes (app, post_id, member_id, created_at) VALUES ('forums',?,?,?)")
            .bind(post_id)
            .bind(member_id)
            .bind(dates::now_db())
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    sqlx::query("UPDATE forum_posts SET like_count = (SELECT COUNT(*) FROM network_likes l WHERE l.app = 'forums' AND l.post_id = ?) WHERE id = ?").bind(post_id).bind(post_id).execute(pool).await.map_err(dberr)?;
    if let Some(p) = find_post(pool, post_id).await {
        let _ = sqlx::query("UPDATE forum_topics SET like_count = (SELECT COUNT(*) FROM network_likes l JOIN forum_posts p ON p.id = l.post_id WHERE l.app = 'forums' AND p.topic_id = ? AND p.status = 'published') WHERE id = ?")
            .bind(&p.topic_id).bind(&p.topic_id).execute(pool).await;
        recount_profile(pool, &p.member_id).await;
    }
    Ok(!had)
}

/// Which of `post_ids` `member` has liked.
pub async fn liked(pool: &Db, member_id: &str, post_ids: &[String]) -> HashSet<String> {
    if post_ids.is_empty() {
        return HashSet::new();
    }
    let sql = format!(
        "SELECT post_id FROM network_likes WHERE app = 'forums' AND member_id = ? AND post_id IN ({})",
        marks(post_ids.len())
    );
    let mut q = sqlx::query_scalar::<_, String>(&sql).bind(member_id);
    for id in post_ids {
        q = q.bind(id);
    }
    q.fetch_all(pool).await.unwrap_or_default().into_iter().collect()
}

/// Who replied in a topic (for "also replied" notifications).
pub async fn participant_ids(pool: &Db, topic_id: &str) -> Vec<String> {
    sqlx::query_scalar("SELECT DISTINCT member_id FROM forum_posts WHERE topic_id = ? AND status = 'published'")
        .bind(topic_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// profiles
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Profile {
    pub member_id: String,
    pub username: String,
    pub display_name: String,
    pub avatar: String,
    pub title: String,
    #[sqlx(try_from = "Text")]
    pub signature: String,
    pub role: String,
    pub status: String,
    pub email_replies: i64,
    pub topic_count: i64,
    pub post_count: i64,
    pub likes_received: i64,
    pub solutions: i64,
    pub last_seen_at: Option<String>,
    pub created_at: String,
}

impl Profile {
    pub fn active(&self) -> bool {
        self.status == "active"
    }
    pub fn moderator(&self) -> bool {
        self.role == "moderator"
    }
}

const PROFILE_COLS: &str = "member_id, handle AS username, display_name, avatar, title, COALESCE(signature, '') AS signature, role, status, email_replies, topic_count, post_count, likes_received, solutions, last_active_at AS last_seen_at, created_at";

pub async fn profile(pool: &Db, member_id: &str) -> Option<Profile> {
    sqlx::query_as::<_, Profile>(&format!(
        "SELECT {PROFILE_COLS} FROM network_profiles WHERE app = 'forums' AND member_id = ?"
    ))
    .bind(member_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

pub async fn profile_by_username(pool: &Db, username: &str) -> Option<Profile> {
    sqlx::query_as::<_, Profile>(&format!(
        "SELECT {PROFILE_COLS} FROM network_profiles WHERE app = 'forums' AND handle = ?"
    ))
    .bind(username)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

pub async fn profiles_by_ids(pool: &Db, ids: &[String]) -> HashMap<String, Profile> {
    let mut out = HashMap::new();
    let mut ids: Vec<&String> = ids.iter().collect();
    ids.sort();
    ids.dedup();
    for chunk in ids.chunks(200) {
        let sql = format!(
            "SELECT {PROFILE_COLS} FROM network_profiles WHERE app = 'forums' AND member_id IN ({})",
            marks(chunk.len())
        );
        let mut q = sqlx::query_as::<_, Profile>(&sql);
        for id in chunk {
            q = q.bind(*id);
        }
        for p in q.fetch_all(pool).await.unwrap_or_default() {
            out.insert(p.member_id.clone(), p);
        }
    }
    out
}

/// Which of `usernames` belong to someone.
pub async fn existing_usernames(pool: &Db, usernames: &[String]) -> HashSet<String> {
    if usernames.is_empty() {
        return HashSet::new();
    }
    let sql =
        format!("SELECT handle FROM network_profiles WHERE app = 'forums' AND handle IN ({})", marks(usernames.len()));
    let mut q = sqlx::query_scalar::<_, String>(&sql);
    for u in usernames {
        q = q.bind(u);
    }
    q.fetch_all(pool).await.unwrap_or_default().into_iter().collect()
}

pub async fn username_taken(pool: &Db, username: &str, except_member: &str) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM network_profiles WHERE app = 'forums' AND handle = ? AND member_id <> ?",
    )
    .bind(username)
    .bind(except_member)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0
}

/// A member's forum profile, made on first use with a free username.
pub async fn ensure_profile(pool: &Db, member_id: &str, name: &str, email: &str) -> Result<Profile> {
    if let Some(p) = profile(pool, member_id).await {
        return Ok(p);
    }
    let base = vuuut_core::forums::suggest_username(name, email);
    let mut username = base.clone();
    for n in 2..1000 {
        if !username_taken(pool, &username, member_id).await {
            break;
        }
        username = format!("{}{n}", base.chars().take(26).collect::<String>());
    }
    let display = if name.trim().is_empty() { username.clone() } else { vuuut_core::directory::clean(name, 120) };
    let now = dates::now_db();
    sqlx::query("INSERT INTO network_profiles (app, member_id, handle, display_name, last_active_at, created_at, updated_at) VALUES ('forums',?,?,?,?,?,?)")
        .bind(member_id).bind(&username).bind(&display).bind(&now).bind(&now).bind(&now).execute(pool).await.map_err(dberr)?;
    profile(pool, member_id).await.ok_or_else(|| vuuut_core::VuuutError::Db("forum profile vanished".into()))
}

pub struct ProfileUpdate<'a> {
    pub username: &'a str,
    pub display_name: &'a str,
    pub avatar: &'a str,
    pub signature: &'a str,
    pub email_replies: bool,
}

pub async fn update_profile(pool: &Db, member_id: &str, u: &ProfileUpdate<'_>) -> Result<()> {
    sqlx::query("UPDATE network_profiles SET handle = ?, display_name = ?, avatar = ?, signature = ?, email_replies = ?, updated_at = ? WHERE app = 'forums' AND member_id = ?")
        .bind(u.username).bind(u.display_name).bind(u.avatar).bind(u.signature).bind(i64::from(u.email_replies)).bind(dates::now_db()).bind(member_id)
        .execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn set_profile_status(pool: &Db, member_id: &str, status: &str) -> Result<()> {
    sqlx::query("UPDATE network_profiles SET status = ?, updated_at = ? WHERE app = 'forums' AND member_id = ?")
        .bind(status)
        .bind(dates::now_db())
        .bind(member_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn set_profile_role(pool: &Db, member_id: &str, role: &str, title: &str) -> Result<()> {
    sqlx::query(
        "UPDATE network_profiles SET role = ?, title = ?, updated_at = ? WHERE app = 'forums' AND member_id = ?",
    )
    .bind(role)
    .bind(title)
    .bind(dates::now_db())
    .bind(member_id)
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(())
}

pub async fn touch_seen(pool: &Db, member_id: &str) {
    let _ = sqlx::query("UPDATE network_profiles SET last_active_at = ? WHERE app = 'forums' AND member_id = ?")
        .bind(dates::now_db())
        .bind(member_id)
        .execute(pool)
        .await;
}

/// A member's counters, recomputed.
pub async fn recount_profile(pool: &Db, member_id: &str) {
    let _ = sqlx::query(
        "UPDATE network_profiles SET \
         topic_count = (SELECT COUNT(*) FROM forum_topics t WHERE t.member_id = ? AND t.status = 'published'), \
         post_count = (SELECT COUNT(*) FROM forum_posts p WHERE p.member_id = ? AND p.status = 'published'), \
         likes_received = (SELECT COUNT(*) FROM network_likes l JOIN forum_posts p ON p.id = l.post_id WHERE l.app = 'forums' AND p.member_id = ? AND p.status = 'published'), \
         solutions = (SELECT COUNT(*) FROM forum_topics t JOIN forum_posts p ON p.id = t.solved_post_id WHERE p.member_id = ?) \
         WHERE app = 'forums' AND member_id = ?",
    )
    .bind(member_id).bind(member_id).bind(member_id).bind(member_id).bind(member_id)
    .execute(pool).await;
}

/// Every counter on the board, recomputed (after a sample load or a big delete).
pub async fn recount_all(pool: &Db) {
    let topics: Vec<String> =
        sqlx::query_scalar("SELECT id FROM forum_topics").fetch_all(pool).await.unwrap_or_default();
    for t in &topics {
        let _ = sqlx::query("UPDATE forum_posts SET like_count = (SELECT COUNT(*) FROM network_likes l WHERE l.app = 'forums' AND l.post_id = forum_posts.id) WHERE topic_id = ?").bind(t).execute(pool).await;
        recount_topic(pool, t).await;
    }
    let forums: Vec<String> =
        sqlx::query_scalar("SELECT id FROM forum_forums").fetch_all(pool).await.unwrap_or_default();
    for f in &forums {
        recount_forum(pool, f).await;
    }
    let people: Vec<String> = sqlx::query_scalar("SELECT member_id FROM network_profiles WHERE app = 'forums'")
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    for p in &people {
        recount_profile(pool, p).await;
    }
}

#[derive(Debug, Default)]
pub struct Browse<'a> {
    pub search: Option<&'a str>,
    /// `posts`, `likes`, `new`, `name`, `seen`.
    pub order: &'a str,
    pub status: Option<&'a str>,
    pub role: Option<&'a str>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn profiles(pool: &Db, b: &Browse<'_>) -> (Vec<Profile>, i64) {
    let mut wh: Vec<&str> = Vec::new();
    let mut binds: Vec<String> = Vec::new();
    if let Some(s) = b.search.map(str::trim).filter(|s| !s.is_empty()) {
        wh.push("(LOWER(display_name) LIKE ? OR handle LIKE ?)");
        let like = like_term(s.trim_start_matches('@'));
        binds.push(like.clone());
        binds.push(like);
    }
    if let Some(st) = b.status {
        wh.push("status = ?");
        binds.push(st.into());
    }
    if let Some(r) = b.role {
        wh.push("role = ?");
        binds.push(r.into());
    }
    wh.insert(0, "app = 'forums'");
    let filter = format!(" WHERE {}", wh.join(" AND "));
    let order = match b.order {
        "new" => "created_at DESC",
        "likes" => "likes_received DESC, post_count DESC",
        "name" => "display_name",
        "seen" => "last_active_at DESC",
        _ => "post_count DESC, likes_received DESC",
    };
    let c_sql = format!("SELECT COUNT(*) FROM network_profiles{filter}");
    let mut c = sqlx::query_scalar::<_, i64>(&c_sql);
    for v in &binds {
        c = c.bind(v.clone());
    }
    let total = c.fetch_one(pool).await.unwrap_or(0);
    let q_sql = format!("SELECT {PROFILE_COLS} FROM network_profiles{filter} ORDER BY {order} LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, Profile>(&q_sql);
    for v in &binds {
        q = q.bind(v.clone());
    }
    (
        q.bind(if b.limit > 0 { b.limit } else { 30 }).bind(b.offset.max(0)).fetch_all(pool).await.unwrap_or_default(),
        total,
    )
}

/// People seen since `since`, most recent first.
pub async fn online(pool: &Db, since: &str, limit: i64) -> Vec<Profile> {
    sqlx::query_as::<_, Profile>(&format!("SELECT {PROFILE_COLS} FROM network_profiles WHERE app = 'forums' AND last_active_at >= ? ORDER BY last_active_at DESC LIMIT ?"))
        .bind(since).bind(limit).fetch_all(pool).await.unwrap_or_default()
}

/// Member email addresses and names, for reply emails.
pub async fn member_contacts(pool: &Db, ids: &[String]) -> HashMap<String, (String, String)> {
    if ids.is_empty() {
        return HashMap::new();
    }
    let sql = format!(
        "SELECT id, email, COALESCE(name, '') FROM members WHERE id IN ({}) AND email_disabled = 0",
        marks(ids.len())
    );
    let mut q = sqlx::query_as::<_, (String, String, String)>(&sql);
    for id in ids {
        q = q.bind(id);
    }
    q.fetch_all(pool).await.unwrap_or_default().into_iter().map(|(id, e, n)| (id, (e, n))).collect()
}

/// A member's status (`free`, `paid`, `comped`), for access checks.
pub async fn member_status(pool: &Db, member_id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT status FROM members WHERE id = ?")
        .bind(member_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn member_id_by_email(pool: &Db, email: &str) -> Option<String> {
    sqlx::query_scalar("SELECT id FROM members WHERE email = ?").bind(email).fetch_optional(pool).await.ok().flatten()
}

// ---------------------------------------------------------------------------
// reading, watching, bookmarks
// ---------------------------------------------------------------------------

/// Remember that `member` has seen a topic up to post `number`.
pub async fn mark_read(pool: &Db, member_id: &str, topic_id: &str, number: i64) {
    let now = dates::now_db();
    let current: Option<i64> =
        sqlx::query_scalar("SELECT last_number FROM forum_reads WHERE member_id = ? AND topic_id = ?")
            .bind(member_id)
            .bind(topic_id)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();
    let _ = match current {
        Some(n) if n >= number => return,
        Some(_) => {
            sqlx::query("UPDATE forum_reads SET last_number = ?, updated_at = ? WHERE member_id = ? AND topic_id = ?")
                .bind(number)
                .bind(&now)
                .bind(member_id)
                .bind(topic_id)
                .execute(pool)
                .await
        }
        None => {
            sqlx::query("INSERT INTO forum_reads (member_id, topic_id, last_number, updated_at) VALUES (?,?,?,?)")
                .bind(member_id)
                .bind(topic_id)
                .bind(number)
                .bind(&now)
                .execute(pool)
                .await
        }
    };
}

/// The highest post number `member` has seen in each of `topic_ids`.
pub async fn reads(pool: &Db, member_id: &str, topic_ids: &[String]) -> HashMap<String, i64> {
    if topic_ids.is_empty() {
        return HashMap::new();
    }
    let sql = format!(
        "SELECT topic_id, last_number FROM forum_reads WHERE member_id = ? AND topic_id IN ({})",
        marks(topic_ids.len())
    );
    let mut q = sqlx::query_as::<_, (String, i64)>(&sql).bind(member_id);
    for t in topic_ids {
        q = q.bind(t);
    }
    q.fetch_all(pool).await.unwrap_or_default().into_iter().collect()
}

/// Mark every topic a member can see as read up to now.
pub async fn mark_all_read(pool: &Db, member_id: &str, forum_ids: &[String]) {
    if forum_ids.is_empty() {
        return;
    }
    let sql = format!("SELECT id, last_number FROM forum_topics WHERE status = 'published' AND forum_id IN ({}) ORDER BY last_post_at DESC LIMIT 1000", marks(forum_ids.len()));
    let mut q = sqlx::query_as::<_, (String, i64)>(&sql);
    for f in forum_ids {
        q = q.bind(f);
    }
    for (t, n) in q.fetch_all(pool).await.unwrap_or_default() {
        mark_read(pool, member_id, &t, n).await;
    }
}

pub async fn is_watching(pool: &Db, member_id: &str, kind: &str, target: &str) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM forum_subscriptions WHERE member_id = ? AND target_kind = ? AND target_id = ?",
    )
    .bind(member_id)
    .bind(kind)
    .bind(target)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0
}

pub async fn watch(pool: &Db, member_id: &str, kind: &str, target: &str) -> Result<()> {
    if is_watching(pool, member_id, kind, target).await {
        return Ok(());
    }
    sqlx::query("INSERT INTO forum_subscriptions (member_id, target_kind, target_id, created_at) VALUES (?,?,?,?)")
        .bind(member_id)
        .bind(kind)
        .bind(target)
        .bind(dates::now_db())
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn unwatch(pool: &Db, member_id: &str, kind: &str, target: &str) -> Result<()> {
    sqlx::query("DELETE FROM forum_subscriptions WHERE member_id = ? AND target_kind = ? AND target_id = ?")
        .bind(member_id)
        .bind(kind)
        .bind(target)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn watchers(pool: &Db, kind: &str, target: &str) -> Vec<String> {
    sqlx::query_scalar("SELECT member_id FROM forum_subscriptions WHERE target_kind = ? AND target_id = ?")
        .bind(kind)
        .bind(target)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// Bookmark or un-bookmark; returns whether it is bookmarked now.
pub async fn toggle_bookmark(pool: &Db, member_id: &str, post_id: &str) -> Result<bool> {
    let had = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM forum_bookmarks WHERE member_id = ? AND post_id = ?")
        .bind(member_id)
        .bind(post_id)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
        > 0;
    if had {
        sqlx::query("DELETE FROM forum_bookmarks WHERE member_id = ? AND post_id = ?")
            .bind(member_id)
            .bind(post_id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    } else {
        sqlx::query("INSERT INTO forum_bookmarks (member_id, post_id, created_at) VALUES (?,?,?)")
            .bind(member_id)
            .bind(post_id)
            .bind(dates::now_db())
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(!had)
}

pub async fn bookmarked(pool: &Db, member_id: &str, post_ids: &[String]) -> HashSet<String> {
    if post_ids.is_empty() {
        return HashSet::new();
    }
    let sql =
        format!("SELECT post_id FROM forum_bookmarks WHERE member_id = ? AND post_id IN ({})", marks(post_ids.len()));
    let mut q = sqlx::query_scalar::<_, String>(&sql).bind(member_id);
    for id in post_ids {
        q = q.bind(id);
    }
    q.fetch_all(pool).await.unwrap_or_default().into_iter().collect()
}

/// A member's bookmarked posts, newest bookmark first.
pub async fn bookmarks(pool: &Db, member_id: &str, limit: i64) -> Vec<Post> {
    sqlx::query_as::<_, Post>(&format!("SELECT {P_COLS} FROM forum_bookmarks b JOIN forum_posts p ON p.id = b.post_id WHERE b.member_id = ? AND p.status = 'published' ORDER BY b.created_at DESC LIMIT ?"))
        .bind(member_id).bind(limit).fetch_all(pool).await.unwrap_or_default()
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
    pub topic_id: Option<String>,
    pub post_id: Option<String>,
    pub read_at: Option<String>,
    pub created_at: String,
}

/// Tell `member` that `actor` did `kind`. Nothing for oneself, and an
/// identical unread notice is not repeated.
pub async fn notify(pool: &Db, member: &str, actor: Option<&str>, kind: &str, topic: Option<&str>, post: Option<&str>) {
    if actor == Some(member) {
        return;
    }
    let dup: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM network_notifications WHERE app = 'forums' AND member_id = ? AND COALESCE(actor_id, '') = ? AND kind = ? AND COALESCE(topic_id, '') = ? AND COALESCE(post_id, '') = ? AND read_at IS NULL")
        .bind(member).bind(actor.unwrap_or("")).bind(kind).bind(topic.unwrap_or("")).bind(post.unwrap_or(""))
        .fetch_one(pool).await.unwrap_or(0);
    if dup > 0 {
        return;
    }
    let _ = sqlx::query("INSERT INTO network_notifications (id, app, member_id, actor_id, kind, topic_id, post_id, read_at, created_at) VALUES (?,'forums',?,?,?,?,?,NULL,?)")
        .bind(ids::new_id()).bind(member).bind(actor).bind(kind).bind(topic).bind(post).bind(dates::now_db())
        .execute(pool).await;
}

pub async fn notifications(pool: &Db, member: &str, limit: i64) -> Vec<Notification> {
    sqlx::query_as::<_, Notification>("SELECT id, member_id, actor_id, kind, topic_id, post_id, read_at, created_at FROM network_notifications WHERE app = 'forums' AND member_id = ? ORDER BY created_at DESC, id DESC LIMIT ?")
        .bind(member).bind(limit).fetch_all(pool).await.unwrap_or_default()
}

pub async fn unread_notifications(pool: &Db, member: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM network_notifications WHERE app = 'forums' AND member_id = ? AND read_at IS NULL",
    )
    .bind(member)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
}

pub async fn mark_notifications_read(pool: &Db, member: &str, topic: Option<&str>) {
    let now = dates::now_db();
    let _ = match topic {
        Some(t) => sqlx::query("UPDATE network_notifications SET read_at = ? WHERE app = 'forums' AND member_id = ? AND topic_id = ? AND read_at IS NULL").bind(now).bind(member).bind(t).execute(pool).await,
        None => sqlx::query("UPDATE network_notifications SET read_at = ? WHERE app = 'forums' AND member_id = ? AND read_at IS NULL").bind(now).bind(member).execute(pool).await,
    };
}

// ---------------------------------------------------------------------------
// reports
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Report {
    pub id: String,
    pub reporter_id: String,
    pub post_id: String,
    pub reason: String,
    pub status: String,
    #[sqlx(try_from = "Text")]
    pub note: String,
    pub created_at: String,
}

/// Flag a post; one open report per person per post.
pub async fn report(pool: &Db, reporter: &str, post: &str, reason: &str) -> Result<bool> {
    let open: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM network_reports WHERE app = 'forums' AND reporter_id = ? AND target_kind = 'post' AND target_id = ? AND status = 'open'").bind(reporter).bind(post).fetch_one(pool).await.unwrap_or(0);
    if open > 0 {
        return Ok(false);
    }
    sqlx::query("INSERT INTO network_reports (id, app, reporter_id, target_kind, target_id, reason, status, note, created_at) VALUES (?,'forums',?,'post',?,?,'open','',?)")
        .bind(ids::new_id()).bind(reporter).bind(post).bind(reason).bind(dates::now_db()).execute(pool).await.map_err(dberr)?;
    Ok(true)
}

pub async fn reports(pool: &Db, status: &str, limit: i64) -> Vec<Report> {
    sqlx::query_as::<_, Report>("SELECT id, reporter_id, target_id AS post_id, reason, status, note, created_at FROM network_reports WHERE app = 'forums' AND status = ? ORDER BY created_at DESC LIMIT ?")
        .bind(status).bind(limit).fetch_all(pool).await.unwrap_or_default()
}

pub async fn find_report(pool: &Db, id: &str) -> Option<Report> {
    sqlx::query_as::<_, Report>("SELECT id, reporter_id, target_id AS post_id, reason, status, note, created_at FROM network_reports WHERE app = 'forums' AND id = ?").bind(id).fetch_optional(pool).await.ok().flatten()
}

pub async fn set_report_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    sqlx::query("UPDATE network_reports SET status = ?, resolved_at = ? WHERE app = 'forums' AND id = ?")
        .bind(status)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Close every open report about one post.
pub async fn close_reports(pool: &Db, post: &str, status: &str, note: &str) -> Result<()> {
    sqlx::query("UPDATE network_reports SET status = ?, note = ?, resolved_at = ? WHERE app = 'forums' AND target_kind = 'post' AND target_id = ? AND status = 'open'").bind(status).bind(note).bind(dates::now_db()).bind(post).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// tags, stats, sample helpers
// ---------------------------------------------------------------------------

/// The most used tags on published topics in `forum_ids`.
pub async fn popular_tags(pool: &Db, forum_ids: &[String], limit: usize) -> Vec<(String, i64)> {
    if forum_ids.is_empty() {
        return Vec::new();
    }
    let sql = format!("SELECT tags FROM forum_topics WHERE status = 'published' AND tags <> '' AND forum_id IN ({}) ORDER BY last_post_at DESC LIMIT 5000", marks(forum_ids.len()));
    let mut q = sqlx::query_scalar::<_, String>(&sql);
    for f in forum_ids {
        q = q.bind(f);
    }
    let mut counts: HashMap<String, i64> = HashMap::new();
    for t in q.fetch_all(pool).await.unwrap_or_default() {
        for tag in vuuut_core::forums::tags_from_db(&t) {
            *counts.entry(tag).or_default() += 1;
        }
    }
    let mut v: Vec<(String, i64)> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(limit);
    v
}

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub forums: i64,
    pub topics: i64,
    pub posts: i64,
    pub members: i64,
    pub topics_30d: i64,
    pub posts_30d: i64,
    pub new_members_30d: i64,
    pub active_7d: i64,
    pub pending: i64,
    pub open_reports: i64,
    pub suspended: i64,
    pub unanswered: i64,
}

pub async fn stats(pool: &Db) -> Stats {
    let d30 = dates::to_db_string(&(Utc::now() - Duration::days(30)));
    let d7 = dates::to_db_string(&(Utc::now() - Duration::days(7)));
    let one = |sql: &'static str| async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(pool).await.unwrap_or(0) };
    let since = |sql: &'static str, at: String| async move {
        sqlx::query_scalar::<_, i64>(sql).bind(at).fetch_one(pool).await.unwrap_or(0)
    };
    Stats {
        forums: one("SELECT COUNT(*) FROM forum_forums WHERE kind = 'forum'").await,
        topics: one("SELECT COUNT(*) FROM forum_topics WHERE status = 'published'").await,
        posts: one("SELECT COUNT(*) FROM forum_posts WHERE status = 'published'").await,
        members: one("SELECT COUNT(*) FROM network_profiles WHERE app = 'forums'").await,
        topics_30d: since(
            "SELECT COUNT(*) FROM forum_topics WHERE status = 'published' AND created_at >= ?",
            d30.clone(),
        )
        .await,
        posts_30d: since(
            "SELECT COUNT(*) FROM forum_posts WHERE status = 'published' AND created_at >= ?",
            d30.clone(),
        )
        .await,
        new_members_30d: since("SELECT COUNT(*) FROM network_profiles WHERE app = 'forums' AND created_at >= ?", d30)
            .await,
        active_7d: since("SELECT COUNT(*) FROM network_profiles WHERE app = 'forums' AND last_active_at >= ?", d7)
            .await,
        pending: one("SELECT COUNT(*) FROM forum_posts WHERE status = 'pending'").await,
        open_reports: one("SELECT COUNT(*) FROM network_reports WHERE app = 'forums' AND status = 'open'").await,
        suspended: one("SELECT COUNT(*) FROM network_profiles WHERE app = 'forums' AND status = 'suspended'").await,
        unanswered: one("SELECT COUNT(*) FROM forum_topics WHERE status = 'published' AND reply_count = 0").await,
    }
}

/// `(YYYY-MM-DD, posts)` since `since`.
pub async fn per_day(pool: &Db, since: &str) -> Vec<(String, i64)> {
    sqlx::query_as::<_, (String, i64)>("SELECT SUBSTR(created_at, 1, 10) AS d, COUNT(*) FROM forum_posts WHERE created_at >= ? AND status = 'published' GROUP BY SUBSTR(created_at, 1, 10)")
        .bind(since).fetch_all(pool).await.unwrap_or_default()
}

/// Backdate a post (sample content).
pub async fn set_post_time(pool: &Db, id: &str, at: DateTime<Utc>) -> Result<()> {
    let t = dates::to_db_string(&at);
    sqlx::query("UPDATE forum_posts SET created_at = ?, updated_at = ? WHERE id = ?")
        .bind(&t)
        .bind(&t)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Backdate a topic's creation (sample content); its last post is recounted.
pub async fn set_topic_time(pool: &Db, id: &str, at: DateTime<Utc>, views: i64) -> Result<()> {
    let t = dates::to_db_string(&at);
    sqlx::query("UPDATE forum_topics SET created_at = ?, updated_at = ?, view_count = ? WHERE id = ?")
        .bind(&t)
        .bind(&t)
        .bind(views)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn set_seen(pool: &Db, member_id: &str, at: DateTime<Utc>, joined: DateTime<Utc>) {
    let _ = sqlx::query(
        "UPDATE network_profiles SET last_active_at = ?, created_at = ? WHERE app = 'forums' AND member_id = ?",
    )
    .bind(dates::to_db_string(&at))
    .bind(dates::to_db_string(&joined))
    .bind(member_id)
    .execute(pool)
    .await;
}
