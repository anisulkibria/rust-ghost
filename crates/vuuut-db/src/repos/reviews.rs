//! Reviews (Tools → Reviews): every review and testimonial on the site, of
//! the business or of one thing an app keeps (a course, a show, a project…).
//!
//! The apps read and write here: LMS course reviews (one per student and
//! course, [`upsert_by_member`]), podcast listener reviews, portfolio
//! testimonials ([`crate::repos::portfolio::testimonials`] reads through
//! [`published`]).
//!
//! Averages are worked out in Rust from the ratings, never with SQL `SUM`
//! (the MySQL `Any` driver cannot read a `DECIMAL`). Every write empties the
//! page cache: reviews show on pages that were not themselves edited.

use super::dberr;
use crate::types::Text;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::reviews::{self as rules, ReviewInput, Summary};
use vuuut_core::{dates, ids, Result};

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Review {
    pub id: String,
    pub subject: String,
    pub subject_id: String,
    pub member_id: String,
    pub author: String,
    pub email: String,
    pub role: String,
    pub company: String,
    pub photo: String,
    pub rating: i64,
    pub title: String,
    #[sqlx(try_from = "Text")]
    pub body: String,
    #[sqlx(try_from = "Text")]
    pub source: String,
    pub status: String,
    pub featured: i64,
    pub sort_order: i64,
    pub reply: String,
    pub replied_at: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Review {
    pub fn is_published(&self) -> bool {
        self.status == "published"
    }

    pub fn view(&self) -> rules::View {
        rules::View {
            id: self.id.clone(),
            subject: self.subject.clone(),
            subject_id: self.subject_id.clone(),
            author: self.author.clone(),
            role: self.role.clone(),
            company: self.company.clone(),
            photo: self.photo.clone(),
            rating: self.rating,
            title: self.title.clone(),
            body: self.body.clone(),
            source: self.source.clone(),
            featured: self.featured != 0,
            member: !self.member_id.is_empty(),
            reply: self.reply.clone(),
            created_at: self.created_at.clone(),
        }
    }
}

const COLS: &str = "id, subject, subject_id, member_id, author, email, role, company, photo, rating, title, body, source, status, featured, sort_order, reply, replied_at, created_at, updated_at";
/// Featured first, then the order staff set, then newest.
const ORDER: &str = "ORDER BY featured DESC, sort_order, created_at DESC";

/// What the admin's list filters on.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    pub subject: Option<String>,
    pub subject_id: Option<String>,
    pub status: Option<String>,
    pub rating: Option<i64>,
    pub q: Option<String>,
}

impl Filter {
    fn sql(&self) -> (String, Vec<String>) {
        let mut parts: Vec<&str> = Vec::new();
        let mut binds: Vec<String> = Vec::new();
        if let Some(s) = &self.subject {
            parts.push("subject = ?");
            binds.push(s.clone());
        }
        if let Some(s) = &self.subject_id {
            parts.push("subject_id = ?");
            binds.push(s.clone());
        }
        if let Some(s) = &self.status {
            parts.push("status = ?");
            binds.push(s.clone());
        }
        if let Some(r) = self.rating {
            parts.push(if r == 0 { "rating = 0 AND ? = '0'" } else { "rating = ?" });
            binds.push(r.to_string());
        }
        if let Some(q) = self.q.as_ref().filter(|q| !q.trim().is_empty()) {
            parts.push("(LOWER(author) LIKE ? OR LOWER(title) LIKE ? OR LOWER(body) LIKE ? OR LOWER(email) LIKE ?)");
            let like = format!("%{}%", q.trim().to_lowercase().replace(['%', '_'], ""));
            for _ in 0..4 {
                binds.push(like.clone());
            }
        }
        (if parts.is_empty() { String::new() } else { format!(" WHERE {}", parts.join(" AND ")) }, binds)
    }
}

pub async fn list(pool: &Db, f: &Filter, limit: i64, offset: i64) -> Result<Vec<Review>> {
    let (cond, binds) = f.sql();
    let sql = format!("SELECT {COLS} FROM reviews{cond} ORDER BY created_at DESC LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, Review>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    q.bind(limit).bind(offset).fetch_all(pool).await.map_err(dberr)
}

pub async fn count(pool: &Db, f: &Filter) -> i64 {
    let (cond, binds) = f.sql();
    let sql = format!("SELECT COUNT(*) FROM reviews{cond}");
    let mut q = sqlx::query_scalar::<_, i64>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    q.fetch_one(pool).await.unwrap_or(0)
}

/// `status → how many`.
pub async fn status_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT status, COUNT(*) FROM reviews GROUP BY status")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

/// `subject → how many`, published only.
pub async fn subject_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>(
        "SELECT subject, COUNT(*) FROM reviews WHERE status = 'published' GROUP BY subject",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .collect()
}

pub async fn find(pool: &Db, id: &str) -> Result<Option<Review>> {
    sqlx::query_as::<_, Review>(&format!("SELECT {COLS} FROM reviews WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)
}

/// Published reviews of a subject. `subject_id` `None` takes every one of
/// that subject (every course); `subject` `None` takes every subject.
pub async fn published(
    pool: &Db,
    subject: Option<&str>,
    subject_id: Option<&str>,
    featured_only: bool,
    limit: i64,
) -> Vec<Review> {
    let mut sql = format!("SELECT {COLS} FROM reviews WHERE status = 'published'");
    if subject.is_some() {
        sql.push_str(" AND subject = ?");
    }
    if subject_id.is_some() {
        sql.push_str(" AND subject_id = ?");
    }
    if featured_only {
        sql.push_str(" AND featured = 1");
    }
    sql.push_str(&format!(" {ORDER} LIMIT ?"));
    let mut q = sqlx::query_as::<_, Review>(&sql);
    if let Some(s) = subject {
        q = q.bind(s);
    }
    if let Some(s) = subject_id {
        q = q.bind(s);
    }
    q.bind(limit.clamp(1, 500)).fetch_all(pool).await.unwrap_or_default()
}

/// The score of a subject's published reviews.
pub async fn summary(pool: &Db, subject: Option<&str>, subject_id: Option<&str>) -> Summary {
    let mut sql = String::from("SELECT rating FROM reviews WHERE status = 'published' AND rating > 0");
    if subject.is_some() {
        sql.push_str(" AND subject = ?");
    }
    if subject_id.is_some() {
        sql.push_str(" AND subject_id = ?");
    }
    let mut q = sqlx::query_scalar::<_, i64>(&sql);
    if let Some(s) = subject {
        q = q.bind(s);
    }
    if let Some(s) = subject_id {
        q = q.bind(s);
    }
    Summary::of(q.fetch_all(pool).await.unwrap_or_default())
}

/// Every subject id of one kind with its score: course cards show theirs.
pub async fn summaries(pool: &Db, subject: &str) -> HashMap<String, Summary> {
    let rows = sqlx::query_as::<_, (String, i64)>(
        "SELECT subject_id, rating FROM reviews WHERE status = 'published' AND rating > 0 AND subject = ?",
    )
    .bind(subject)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut by: HashMap<String, Vec<i64>> = HashMap::new();
    for (id, r) in rows {
        by.entry(id).or_default().push(r);
    }
    by.into_iter().map(|(k, v)| (k, Summary::of(v))).collect()
}

/// `(subject, subject_id, rating)` of every published, rated review.
pub async fn all_ratings(pool: &Db) -> Vec<(String, String, i64)> {
    sqlx::query_as::<_, (String, String, i64)>(
        "SELECT subject, subject_id, rating FROM reviews WHERE status = 'published' AND rating > 0",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// A member's own review of a subject, whatever its status.
pub async fn by_member(pool: &Db, subject: &str, subject_id: &str, member_id: &str) -> Option<Review> {
    sqlx::query_as::<_, Review>(&format!(
        "SELECT {COLS} FROM reviews WHERE subject = ? AND subject_id = ? AND member_id = ? ORDER BY created_at LIMIT 1"
    ))
    .bind(subject)
    .bind(subject_id)
    .bind(member_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

/// How many reviews one visitor (by address hash) sent since `since`.
pub async fn sent_since(pool: &Db, ip_hash: &str, since: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM reviews WHERE ip_hash = ? AND created_at >= ?")
        .bind(ip_hash)
        .bind(since)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

/// Staff write a review (or a testimonial).
pub async fn insert(pool: &Db, i: &ReviewInput) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let created = if i.written_on.is_empty() { now.clone() } else { format!("{} 12:00:00", i.written_on) };
    sqlx::query(
        "INSERT INTO reviews (id, subject, subject_id, member_id, author, email, role, company, photo, rating, title, body, source, status, featured, sort_order, reply, replied_at, ip_hash, created_at, updated_at) \
         VALUES (?,?,?,'',?,?,?,?,?,?,?,?,?,?,?,?,?,?,'',?,?)",
    )
    .bind(&id).bind(&i.subject).bind(&i.subject_id).bind(&i.author).bind(&i.email).bind(&i.role).bind(&i.company).bind(&i.photo)
    .bind(i.rating).bind(&i.title).bind(&i.body).bind(&i.source).bind(&i.status).bind(i.featured as i64).bind(i.sort_order)
    .bind(&i.reply).bind(if i.reply.is_empty() { String::new() } else { now.clone() }).bind(&created).bind(&now)
    .execute(pool)
    .await
    .map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

pub async fn update(pool: &Db, id: &str, i: &ReviewInput) -> Result<()> {
    let now = dates::now_db();
    let before = find(pool, id).await?;
    let replied = match &before {
        Some(b) if b.reply == i.reply => b.replied_at.clone(),
        _ if i.reply.is_empty() => String::new(),
        _ => now.clone(),
    };
    sqlx::query(
        "UPDATE reviews SET subject = ?, subject_id = ?, author = ?, email = ?, role = ?, company = ?, photo = ?, rating = ?, title = ?, body = ?, source = ?, status = ?, \
         featured = ?, sort_order = ?, reply = ?, replied_at = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&i.subject).bind(&i.subject_id).bind(&i.author).bind(&i.email).bind(&i.role).bind(&i.company).bind(&i.photo).bind(i.rating)
    .bind(&i.title).bind(&i.body).bind(&i.source).bind(&i.status).bind(i.featured as i64).bind(i.sort_order).bind(&i.reply).bind(&replied).bind(&now).bind(id)
    .execute(pool)
    .await
    .map_err(dberr)?;
    if !i.written_on.is_empty() {
        sqlx::query("UPDATE reviews SET created_at = ? WHERE id = ?")
            .bind(format!("{} 12:00:00", i.written_on))
            .bind(id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    crate::content::touch();
    Ok(())
}

/// A review a visitor (or a signed-in member) sent from the site.
#[allow(clippy::too_many_arguments)]
pub async fn insert_visitor(
    pool: &Db,
    subject: &str,
    subject_id: &str,
    member_id: &str,
    v: &rules::VisitorReview,
    status: &str,
    ip_hash: &str,
) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    sqlx::query(
        "INSERT INTO reviews (id, subject, subject_id, member_id, author, email, role, company, photo, rating, title, body, source, status, featured, sort_order, reply, replied_at, ip_hash, created_at, updated_at) \
         VALUES (?,?,?,?,?,?,'','','',?,?,?,'site',?,0,0,'','',?,?,?)",
    )
    .bind(&id).bind(subject).bind(subject_id).bind(member_id).bind(&v.author).bind(&v.email).bind(v.rating).bind(&v.title).bind(&v.body)
    .bind(status).bind(ip_hash).bind(&now).bind(&now)
    .execute(pool)
    .await
    .map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

/// One review per member and subject: a second one replaces the first (an
/// LMS student editing their course review).
pub async fn upsert_by_member(
    pool: &Db,
    subject: &str,
    subject_id: &str,
    member_id: &str,
    v: &rules::VisitorReview,
    status: &str,
) -> Result<String> {
    if let Some(old) = by_member(pool, subject, subject_id, member_id).await {
        sqlx::query("UPDATE reviews SET author = ?, email = ?, rating = ?, title = ?, body = ?, status = ?, updated_at = ? WHERE id = ?")
            .bind(&v.author).bind(&v.email).bind(v.rating).bind(&v.title).bind(&v.body).bind(status).bind(dates::now_db()).bind(&old.id)
            .execute(pool)
            .await
            .map_err(dberr)?;
        crate::content::touch();
        return Ok(old.id);
    }
    insert_visitor(pool, subject, subject_id, member_id, v, status, "").await
}

pub async fn set_status(pool: &Db, ids: &[String], status: &str) -> Result<u64> {
    if !rules::is_status(status) || ids.is_empty() {
        return Ok(0);
    }
    let mut n = 0;
    let now = dates::now_db();
    for id in ids {
        n += sqlx::query("UPDATE reviews SET status = ?, updated_at = ? WHERE id = ?")
            .bind(status)
            .bind(&now)
            .bind(id)
            .execute(pool)
            .await
            .map_err(dberr)?
            .rows_affected();
    }
    crate::content::touch();
    Ok(n)
}

pub async fn set_featured(pool: &Db, id: &str, featured: bool) -> Result<()> {
    sqlx::query("UPDATE reviews SET featured = ?, updated_at = ? WHERE id = ?")
        .bind(featured as i64)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn set_reply(pool: &Db, id: &str, reply: &str) -> Result<()> {
    let now = dates::now_db();
    sqlx::query("UPDATE reviews SET reply = ?, replied_at = ?, updated_at = ? WHERE id = ?")
        .bind(reply)
        .bind(if reply.is_empty() { String::new() } else { now.clone() })
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn delete(pool: &Db, ids: &[String]) -> Result<u64> {
    // A portfolio project that showed one of these shows none.
    for id in ids {
        let _ = sqlx::query("UPDATE portfolio_projects SET testimonial_id = NULL WHERE testimonial_id = ?")
            .bind(id)
            .execute(pool)
            .await;
    }
    let mut n = 0;
    for id in ids {
        n += sqlx::query("DELETE FROM reviews WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await
            .map_err(dberr)?
            .rows_affected();
    }
    crate::content::touch();
    Ok(n)
}

/// When an app deletes the thing reviewed (a course, a show), its reviews
/// go with it.
pub async fn delete_subject(pool: &Db, subject: &str, subject_id: &str) -> Result<()> {
    sqlx::query("DELETE FROM reviews WHERE subject = ? AND subject_id = ?")
        .bind(subject)
        .bind(subject_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// Every reviewed thing an app owns, by id, with its name — for the admin's
/// subject picker and labels. Missing tables give nothing.
pub async fn subject_names(pool: &Db, subject: &str) -> Vec<(String, String)> {
    let sql = match subject {
        "course" => "SELECT id, title FROM lms_courses ORDER BY title",
        "show" => "SELECT id, title FROM podcast_shows ORDER BY title",
        "project" => "SELECT id, title FROM portfolio_projects ORDER BY title",
        "product" => "SELECT id, title FROM ecom_products ORDER BY title",
        "listing" => "SELECT id, title FROM directory_listings ORDER BY title",
        "property" => "SELECT id, title FROM properties ORDER BY title",
        "service" => "SELECT id, name FROM booking_services ORDER BY name",
        "event" => "SELECT id, title FROM events ORDER BY title",
        _ => return Vec::new(),
    };
    sqlx::query_as::<_, (String, String)>(sql).fetch_all(pool).await.unwrap_or_default()
}

/// The name of one reviewed thing, or empty.
pub async fn subject_name(pool: &Db, subject: &str, subject_id: &str) -> String {
    subject_names(pool, subject).await.into_iter().find(|(id, _)| id == subject_id).map(|(_, n)| n).unwrap_or_default()
}

/// Seed a trade's sample reviews about the business, published, the first
/// three featured — unless the site already has reviews of the business.
/// Returns how many were added.
pub async fn seed_sample(pool: &Db, kind: &str) -> Result<usize> {
    if count(pool, &Filter { subject: Some("site".into()), ..Default::default() }).await > 0 {
        return Ok(0);
    }
    let today = chrono::Utc::now().date_naive();
    let rows = rules::sample(kind);
    for (n, (author, role, rating, title, body, source)) in rows.iter().enumerate() {
        let i = ReviewInput {
            subject: "site".into(),
            author: (*author).into(),
            role: (*role).into(),
            rating: *rating,
            title: (*title).into(),
            body: (*body).into(),
            source: (*source).into(),
            status: "published".into(),
            featured: n < 3,
            written_on: (today - chrono::Duration::days(9 + 17 * n as i64)).format("%Y-%m-%d").to_string(),
            ..Default::default()
        };
        insert(pool, &i).await?;
    }
    Ok(rows.len())
}

/// Move a review onto `subject`/`subject_id` — what an app's editor does when
/// it takes a review that exists (Tools → Reviews' "Add" in choosing mode).
pub async fn set_subject(pool: &Db, id: &str, subject: &str, subject_id: &str) -> Result<()> {
    sqlx::query("UPDATE reviews SET subject = ?, subject_id = ?, updated_at = ? WHERE id = ?")
        .bind(subject)
        .bind(subject_id)
        .bind(vuuut_core::dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}
