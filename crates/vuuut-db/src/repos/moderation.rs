//! Tools → Moderation & Reports (migration 0081): one queue for what readers
//! report in the Forums, Social Networking and the comments.
//!
//! The reports stay where they were made. Forum and network reports have
//! their own rows and statuses ([`super::forums`], [`super::community`]).
//! Ghost's `comment_reports` only says who reported which comment, so a
//! reported comment is one item, open until staff decide — a
//! `moderation_marks` row — or hide it. A report newer than the mark opens
//! it again.

use super::dberr;
use crate::types::Text;
use crate::Db;
use vuuut_core::{dates, ids, Result, VuuutError};

/// The sources, as (key, label). Comments come last: only administrators
/// see them, as in the Comments screen.
pub const SOURCES: &[(&str, &str)] =
    &[("forums", "Forums"), ("networks", "Social Networking"), ("comments", "Comments")];

pub const STATUSES: &[(&str, &str)] = &[("open", "Open"), ("resolved", "Handled"), ("dismissed", "Dismissed")];

pub fn source_label(key: &str) -> &'static str {
    SOURCES.iter().find(|(k, _)| *k == key).map(|(_, l)| *l).unwrap_or("")
}

/// One thing in the queue.
#[derive(Debug, Clone, Default)]
pub struct Item {
    /// `forums`, `networks` or `comments`.
    pub source: &'static str,
    /// The report's id (forums, networks) or the comment's (comments).
    pub id: String,
    /// `post`, `member` or `comment`.
    pub target_kind: String,
    pub target_id: String,
    /// Who reported it: one for a forum or network report; everyone who
    /// reported a comment.
    pub reporters: Vec<String>,
    pub reason: String,
    pub status: String,
    pub note: String,
    /// The latest report.
    pub created_at: String,
}

impl Item {
    pub fn reports(&self) -> usize {
        self.reporters.len().max(1)
    }
}

#[derive(sqlx::FromRow)]
struct CommentReported {
    comment_id: String,
    n: i64,
    last: String,
}

#[derive(sqlx::FromRow)]
struct Mark {
    status: String,
    note: String,
    updated_at: String,
}

async fn mark(pool: &Db, source: &str, target: &str) -> Option<Mark> {
    sqlx::query_as::<_, Mark>(
        "SELECT status, note, updated_at FROM moderation_marks WHERE source = ? AND target_id = ?",
    )
    .bind(source)
    .bind(target)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

/// A reported comment, as one item: its status from the comment itself (a
/// hidden one is handled), else from the latest mark that is newer than
/// every report, else open.
async fn comment_items(pool: &Db) -> Vec<Item> {
    let rows = sqlx::query_as::<_, CommentReported>(
        "SELECT r.comment_id AS comment_id, COUNT(*) AS n, MAX(r.created_at) AS last FROM comment_reports r \
         JOIN comments c ON c.id = r.comment_id WHERE c.status <> 'deleted' GROUP BY r.comment_id ORDER BY MAX(r.created_at) DESC LIMIT 300",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let status: String = sqlx::query_scalar("SELECT status FROM comments WHERE id = ?")
            .bind(&r.comment_id)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten()
            .unwrap_or_default();
        let reporters: Vec<String> =
            sqlx::query_scalar("SELECT member_id FROM comment_reports WHERE comment_id = ? ORDER BY created_at")
                .bind(&r.comment_id)
                .fetch_all(pool)
                .await
                .unwrap_or_default();
        let m = mark(pool, "comments", &r.comment_id).await;
        let (state, note) = if status == "hidden" {
            ("resolved".to_string(), "Hidden".to_string())
        } else {
            match m {
                Some(m) if m.updated_at.as_str() >= r.last.as_str() => (m.status, m.note),
                _ => ("open".to_string(), String::new()),
            }
        };
        let _ = r.n;
        out.push(Item {
            source: "comments",
            id: r.comment_id.clone(),
            target_kind: "comment".into(),
            target_id: r.comment_id,
            reporters,
            reason: String::new(),
            status: state,
            note,
            created_at: r.last,
        });
    }
    out
}

/// The queue: every report with this status, newest first. `comments` is
/// whether the comments are included (administrators only).
pub async fn queue(pool: &Db, status: &str, source: Option<&str>, comments: bool) -> Vec<Item> {
    let mut out = Vec::new();
    if source.is_none_or(|s| s == "forums") {
        for r in super::forums::reports(pool, status, 300).await {
            out.push(Item {
                source: "forums",
                id: r.id,
                target_kind: "post".into(),
                target_id: r.post_id,
                reporters: vec![r.reporter_id],
                reason: r.reason,
                status: r.status,
                note: r.note,
                created_at: r.created_at,
            });
        }
    }
    if source.is_none_or(|s| s == "networks") {
        for r in super::community::reports(pool, status, 300).await {
            out.push(Item {
                source: "networks",
                id: r.id,
                target_kind: r.target_kind,
                target_id: r.target_id,
                reporters: vec![r.reporter_id],
                reason: r.reason,
                status: r.status,
                note: r.note,
                created_at: r.created_at,
            });
        }
    }
    if comments && source.is_none_or(|s| s == "comments") {
        out.extend(comment_items(pool).await.into_iter().filter(|i| i.status == status));
    }
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    out
}

/// Open reports by source: (forums, networks, comments).
pub async fn open_counts(pool: &Db) -> (i64, i64, i64) {
    let n = |sql: &'static str| async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(pool).await.unwrap_or(0) };
    let forums = n("SELECT COUNT(*) FROM network_reports WHERE app = 'forums' AND status = 'open'").await;
    let networks = n("SELECT COUNT(*) FROM network_reports WHERE app = 'community' AND status = 'open'").await;
    let comments = comment_items(pool).await.iter().filter(|i| i.status == "open").count() as i64;
    (forums, networks, comments)
}

/// Close (or reopen) one item. `status` is `resolved`, `dismissed` or
/// `open`.
pub async fn set(pool: &Db, source: &str, id: &str, status: &str, note: &str) -> Result<()> {
    if !STATUSES.iter().any(|(k, _)| *k == status) {
        return Err(VuuutError::BadRequest("Unknown status.".into()));
    }
    match source {
        "forums" => {
            super::forums::find_report(pool, id)
                .await
                .ok_or_else(|| VuuutError::BadRequest("That report could not be found.".into()))?;
            super::forums::set_report_status(pool, id, status).await
        }
        "networks" => {
            super::community::find_report(pool, id)
                .await
                .ok_or_else(|| VuuutError::BadRequest("That report could not be found.".into()))?;
            super::community::set_report_status(pool, id, status).await
        }
        "comments" => {
            let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM comment_reports WHERE comment_id = ?")
                .bind(id)
                .fetch_one(pool)
                .await
                .unwrap_or(0);
            if n == 0 {
                return Err(VuuutError::BadRequest("That comment has no reports.".into()));
            }
            let note: String = note.chars().take(500).collect();
            sqlx::query("DELETE FROM moderation_marks WHERE source = 'comments' AND target_id = ?")
                .bind(id)
                .execute(pool)
                .await
                .map_err(dberr)?;
            if status != "open" {
                sqlx::query("INSERT INTO moderation_marks (id, source, target_id, status, note, updated_at) VALUES (?, 'comments', ?, ?, ?, ?)")
                    .bind(ids::new_id()).bind(id).bind(status).bind(&note).bind(dates::now_db()).execute(pool).await.map_err(dberr)?;
            }
            Ok(())
        }
        _ => Err(VuuutError::BadRequest("Unknown source.".into())),
    }
}

/// A reported comment, for the queue: its text, author, post and status.
#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct CommentView {
    pub id: String,
    pub status: String,
    #[sqlx(try_from = "Text")]
    pub html: String,
    pub member_name: String,
    pub member_email: String,
    pub post_title: String,
    pub post_slug: String,
    pub created_at: String,
}

pub async fn comment(pool: &Db, id: &str) -> Option<CommentView> {
    sqlx::query_as::<_, CommentView>(
        "SELECT c.id, c.status, COALESCE(c.html, '') AS html, COALESCE(m.name, '') AS member_name, COALESCE(m.email, '') AS member_email, \
         COALESCE(p.title, '') AS post_title, COALESCE(p.slug, '') AS post_slug, c.created_at \
         FROM comments c LEFT JOIN members m ON m.id = c.member_id LEFT JOIN posts p ON p.id = c.post_id WHERE c.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

/// Members' names (or emails) by id, for "reported by".
pub async fn member_names(pool: &Db, ids: &[String]) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
    for id in ids {
        if out.contains_key(id) {
            continue;
        }
        let row: Option<(Option<String>, String)> = sqlx::query_as("SELECT name, email FROM members WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();
        if let Some((name, email)) = row {
            out.insert(id.clone(), name.filter(|n| !n.trim().is_empty()).unwrap_or(email));
        }
    }
    out
}
