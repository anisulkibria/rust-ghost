//! Apps → Docs & Updates: spaces, sections, articles, and what readers say.
//!
//! The rules (addresses, search, Markdown files) are `vuuut_core::docs`; this
//! module only reads and writes. Bodies are `MEDIUMTEXT` on MySQL, so they are
//! read through [`Text`]; counts are added up in Rust, never with `SUM()`.
//!
//! Every write that changes what a visitor sees empties the page cache
//! (`content::touch`). A view and a vote do not: they show in the admin only.

use super::dberr;
use crate::types::Text;
use crate::Db;
use serde_json::json;
use std::collections::HashMap;
use vuuut_core::docs::{self as rules, ArticleInput, Space};
use vuuut_core::{dates, ids, Result};

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Article {
    pub id: String,
    pub space_id: String,
    /// A section, or empty for an article above the sections.
    pub section_id: String,
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub content_lexical: Text,
    pub content_html: Text,
    pub content_text: Text,
    pub keywords: String,
    /// An update's version and labels.
    pub version: String,
    pub labels: String,
    pub status: String,
    pub featured: i64,
    pub sort_order: i64,
    pub seo_title: String,
    pub seo_description: String,
    pub views: i64,
    pub helpful: i64,
    pub unhelpful: i64,
    pub published_at: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Article {
    pub fn is_published(&self) -> bool {
        self.status == "published"
    }
}

const HEAD: &str = "id, space_id, section_id, title, slug, summary";
const TAIL: &str = "keywords, version, labels, status, featured, sort_order, seo_title, seo_description, views, helpful, unhelpful, published_at, created_at, updated_at";

/// Everything.
fn cols() -> String {
    format!("{HEAD}, COALESCE(content_lexical, '') AS content_lexical, COALESCE(content_html, '') AS content_html, COALESCE(content_text, '') AS content_text, {TAIL}")
}

/// Without the bodies, for lists and menus.
fn light() -> String {
    format!("{HEAD}, '' AS content_lexical, '' AS content_html, '' AS content_text, {TAIL}")
}

#[derive(Debug, Clone, Default, PartialEq, sqlx::FromRow)]
pub struct Section {
    pub id: String,
    /// The space it is in (`categories.board_id`).
    pub board_id: String,
    pub name: String,
    pub slug: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub sort_order: i64,
}

const SECTION_COLS: &str = "id, board_id, name, slug, COALESCE(description, '') AS description, sort_order";

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Feedback {
    pub id: String,
    pub article_id: String,
    pub helpful: i64,
    #[sqlx(try_from = "Text")]
    pub comment: String,
    pub email: String,
    pub status: String,
    pub created_at: String,
}

// ---------------------------------------------------------------------------
// spaces
// ---------------------------------------------------------------------------

#[derive(sqlx::FromRow)]
struct SpaceRow {
    id: String,
    name: String,
    path: String,
    #[sqlx(try_from = "Text")]
    intro: String,
    kind: String,
    visible: i64,
    access: String,
    search_hint: String,
    contact_text: String,
    contact_label: String,
    contact_url: String,
    sort_order: i64,
}

fn space_of(r: SpaceRow) -> Space {
    Space {
        id: r.id,
        name: r.name,
        path: r.path,
        intro: r.intro,
        kind: r.kind,
        visible: r.visible != 0,
        access: r.access,
        search_hint: r.search_hint,
        contact_text: r.contact_text,
        contact_label: r.contact_label,
        contact_url: r.contact_url,
        sort_order: r.sort_order,
    }
}

const SPACE_COLS: &str =
    "id, name, path, intro, kind, visible, access, search_hint, contact_text, contact_label, contact_url, sort_order";

pub async fn spaces(pool: &Db) -> Vec<Space> {
    sqlx::query_as::<_, SpaceRow>(&format!("SELECT {SPACE_COLS} FROM docs_spaces ORDER BY sort_order, name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(space_of)
        .collect()
}

/// Insert (empty `id`) or update a space; returns its id. The caller has
/// checked that no other space has the path.
pub async fn save_space(pool: &Db, s: &Space) -> Result<String> {
    let now = dates::now_db();
    let id = if s.id.is_empty() {
        let id = ids::new_id();
        sqlx::query("INSERT INTO docs_spaces (id, name, path, intro, kind, visible, access, search_hint, contact_text, contact_label, contact_url, sort_order, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
            .bind(&id).bind(&s.name).bind(&s.path).bind(&s.intro).bind(&s.kind).bind(s.visible as i64).bind(&s.access).bind(&s.search_hint)
            .bind(&s.contact_text).bind(&s.contact_label).bind(&s.contact_url).bind(s.sort_order).bind(&now).bind(&now)
            .execute(pool).await.map_err(dberr)?;
        id
    } else {
        sqlx::query("UPDATE docs_spaces SET name = ?, path = ?, intro = ?, kind = ?, visible = ?, access = ?, search_hint = ?, contact_text = ?, contact_label = ?, contact_url = ?, sort_order = ?, updated_at = ? WHERE id = ?")
            .bind(&s.name).bind(&s.path).bind(&s.intro).bind(&s.kind).bind(s.visible as i64).bind(&s.access).bind(&s.search_hint)
            .bind(&s.contact_text).bind(&s.contact_label).bind(&s.contact_url).bind(s.sort_order).bind(&now).bind(&s.id)
            .execute(pool).await.map_err(dberr)?;
        s.id.clone()
    };
    crate::content::touch();
    Ok(id)
}

/// Delete a space with its sections, articles, feedback and searches.
pub async fn delete_space(pool: &Db, id: &str) -> Result<()> {
    for sql in [
        "DELETE FROM docs_feedback WHERE article_id IN (SELECT id FROM docs_articles WHERE space_id = ?)",
        "DELETE FROM docs_articles WHERE space_id = ?",
        "DELETE FROM docs_searches WHERE space_id = ?",
        "DELETE FROM categories WHERE app = 'docs' AND board_id = ?",
        "DELETE FROM docs_spaces WHERE id = ?",
    ] {
        sqlx::query(sql).bind(id).execute(pool).await.map_err(dberr)?;
    }
    crate::content::touch();
    Ok(())
}

// ---------------------------------------------------------------------------
// sections
// ---------------------------------------------------------------------------

/// Every section, or one space's, in order.
pub async fn sections(pool: &Db, space_id: Option<&str>) -> Vec<Section> {
    let sql = format!(
        "SELECT {SECTION_COLS} FROM categories WHERE app = 'docs'{} ORDER BY sort_order, name",
        if space_id.is_some() { " AND board_id = ?" } else { "" }
    );
    let mut q = sqlx::query_as::<_, Section>(&sql);
    if let Some(id) = space_id {
        q = q.bind(id);
    }
    q.fetch_all(pool).await.unwrap_or_default()
}

pub async fn section(pool: &Db, id: &str) -> Option<Section> {
    sqlx::query_as::<_, Section>(&format!("SELECT {SECTION_COLS} FROM categories WHERE app = 'docs' AND id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// Insert (empty `id`, at the end) or update a section; returns its id. Its
/// slug is made once, from the name.
pub async fn save_section(pool: &Db, s: &Section) -> Result<String> {
    let now = dates::now_db();
    if !s.id.is_empty() {
        sqlx::query("UPDATE categories SET name = ?, description = ?, updated_at = ? WHERE app = 'docs' AND id = ?")
            .bind(&s.name)
            .bind(&s.description)
            .bind(&now)
            .bind(&s.id)
            .execute(pool)
            .await
            .map_err(dberr)?;
        crate::content::touch();
        return Ok(s.id.clone());
    }
    let there = sections(pool, Some(&s.board_id)).await;
    let base = vuuut_core::directory::slugify(if s.slug.is_empty() { &s.name } else { &s.slug });
    let base = if base.is_empty() { "section".to_string() } else { base };
    let mut slug = base.clone();
    let mut n = 2;
    while there.iter().any(|x| x.slug == slug) {
        slug = format!("{base}-{n}");
        n += 1;
    }
    let order = there.iter().map(|x| x.sort_order + 1).max().unwrap_or(0);
    let id = ids::new_id();
    sqlx::query("INSERT INTO categories (app, id, board_id, name, slug, description, sort_order, created_at, updated_at) VALUES ('docs',?,?,?,?,?,?,?,?)")
        .bind(&id).bind(&s.board_id).bind(&s.name).bind(&slug).bind(&s.description).bind(order).bind(&now).bind(&now)
        .execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

/// Delete a section; its articles stay, above the sections.
pub async fn delete_section(pool: &Db, id: &str) -> Result<()> {
    for sql in [
        "UPDATE docs_articles SET section_id = '' WHERE section_id = ?",
        "DELETE FROM categories WHERE app = 'docs' AND id = ?",
    ] {
        sqlx::query(sql).bind(id).execute(pool).await.map_err(dberr)?;
    }
    crate::content::touch();
    Ok(())
}

// ---------------------------------------------------------------------------
// articles
// ---------------------------------------------------------------------------

/// Articles without their bodies, in the order they are read within a
/// section: every space's, or one's.
pub async fn articles(pool: &Db, space_id: Option<&str>) -> Vec<Article> {
    list(pool, &light(), space_id, false).await
}

/// One space's published articles with their bodies, for search.
pub async fn published_full(pool: &Db, space_id: &str) -> Vec<Article> {
    list(pool, &cols(), Some(space_id), true).await
}

/// Every article of a space with its body, for an export.
pub async fn articles_full(pool: &Db, space_id: &str) -> Vec<Article> {
    list(pool, &cols(), Some(space_id), false).await
}

async fn list(pool: &Db, cols: &str, space_id: Option<&str>, published: bool) -> Vec<Article> {
    let sql = format!(
        "SELECT {cols} FROM docs_articles WHERE 1 = 1{}{} ORDER BY sort_order, title",
        if space_id.is_some() { " AND space_id = ?" } else { "" },
        if published { " AND status = 'published'" } else { "" },
    );
    let mut q = sqlx::query_as::<_, Article>(&sql);
    if let Some(id) = space_id {
        q = q.bind(id);
    }
    q.fetch_all(pool).await.unwrap_or_default()
}

/// Updates, newest first.
pub fn by_date(mut list: Vec<Article>) -> Vec<Article> {
    list.sort_by(|a, b| b.published_at.cmp(&a.published_at).then_with(|| b.created_at.cmp(&a.created_at)));
    list
}

pub async fn find(pool: &Db, id: &str) -> Option<Article> {
    sqlx::query_as::<_, Article>(&format!("SELECT {} FROM docs_articles WHERE id = ?", cols()))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn by_slug(pool: &Db, space_id: &str, slug: &str) -> Option<Article> {
    sqlx::query_as::<_, Article>(&format!("SELECT {} FROM docs_articles WHERE space_id = ? AND slug = ?", cols()))
        .bind(space_id)
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// A slug no other article of the space has.
pub async fn unique_slug(pool: &Db, space_id: &str, base: &str, except: &str) -> String {
    let mut slug = base.to_string();
    for n in 2..1000 {
        let taken: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM docs_articles WHERE space_id = ? AND slug = ? AND id <> ?")
                .bind(space_id)
                .bind(&slug)
                .bind(except)
                .fetch_one(pool)
                .await
                .unwrap_or(0);
        if taken == 0 {
            break;
        }
        slug = format!("{base}-{n}");
    }
    slug
}

/// An article's body in the three forms it is stored in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Body {
    pub lexical: String,
    pub html: String,
    pub text: String,
}

/// Insert (no `id`, at the end of its section) or update an article; returns
/// its id. The slug is made unique in the space, and a section of another
/// space is dropped.
pub async fn save(pool: &Db, id: Option<&str>, space_id: &str, a: &ArticleInput, body: &Body) -> Result<String> {
    let now = dates::now_db();
    let section_id = match section(pool, &a.section_id).await {
        Some(s) if s.board_id == space_id => s.id,
        _ => String::new(),
    };
    let slug = unique_slug(pool, space_id, &a.slug, id.unwrap_or("")).await;
    let status = if a.published { "published" } else { "draft" };
    let existing = match id {
        Some(id) => find(pool, id).await,
        None => None,
    };
    let published_at = match &existing {
        _ if !a.published_at.is_empty() => a.published_at.clone(),
        Some(e) if !e.published_at.is_empty() => e.published_at.clone(),
        _ if a.published => now.clone(),
        _ => String::new(),
    };
    let place = match &existing {
        Some(e) if e.section_id == section_id && e.space_id == space_id => e.sort_order,
        _ => next_place(pool, space_id, &section_id).await,
    };
    let id = match id {
        Some(id) => {
            sqlx::query("UPDATE docs_articles SET space_id = ?, section_id = ?, title = ?, slug = ?, summary = ?, content_lexical = ?, content_html = ?, content_text = ?, keywords = ?, version = ?, labels = ?, status = ?, featured = ?, sort_order = ?, seo_title = ?, seo_description = ?, published_at = ?, updated_at = ? WHERE id = ?")
                .bind(space_id).bind(&section_id).bind(&a.title).bind(&slug).bind(&a.summary)
                .bind(Text(body.lexical.clone())).bind(Text(body.html.clone())).bind(Text(body.text.clone()))
                .bind(&a.keywords).bind(&a.version).bind(&a.labels).bind(status).bind(a.featured as i64).bind(place).bind(&a.seo_title).bind(&a.seo_description)
                .bind(&published_at).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            id.to_string()
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO docs_articles (id, space_id, section_id, title, slug, summary, content_lexical, content_html, content_text, keywords, version, labels, status, featured, sort_order, seo_title, seo_description, views, helpful, unhelpful, published_at, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,0,0,0,?,?,?)")
                .bind(&id).bind(space_id).bind(&section_id).bind(&a.title).bind(&slug).bind(&a.summary)
                .bind(Text(body.lexical.clone())).bind(Text(body.html.clone())).bind(Text(body.text.clone()))
                .bind(&a.keywords).bind(&a.version).bind(&a.labels).bind(status).bind(a.featured as i64).bind(place).bind(&a.seo_title).bind(&a.seo_description)
                .bind(&published_at).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            id
        }
    };
    crate::content::touch();
    Ok(id)
}

async fn next_place(pool: &Db, space_id: &str, section_id: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(
        "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM docs_articles WHERE space_id = ? AND section_id = ?",
    )
    .bind(space_id)
    .bind(section_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
}

/// The day an imported article says it was changed.
pub async fn set_updated(pool: &Db, id: &str, updated_at: &str) -> Result<()> {
    sqlx::query("UPDATE docs_articles SET updated_at = ? WHERE id = ?")
        .bind(updated_at)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Publish or unpublish.
pub async fn set_published(pool: &Db, id: &str, on: bool) -> Result<()> {
    let now = dates::now_db();
    if on {
        sqlx::query("UPDATE docs_articles SET published_at = ? WHERE id = ? AND published_at = ''")
            .bind(&now)
            .bind(id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    sqlx::query("UPDATE docs_articles SET status = ? WHERE id = ?")
        .bind(if on { "published" } else { "draft" })
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    for sql in ["DELETE FROM docs_feedback WHERE article_id = ?", "DELETE FROM docs_articles WHERE id = ?"] {
        sqlx::query(sql).bind(id).execute(pool).await.map_err(dberr)?;
    }
    crate::content::touch();
    Ok(())
}

/// Put a space's sections and articles in the order given: `sections` by id,
/// and `placed` as `(section id or "", article ids)`. Anything that is not
/// this space's is passed over, and anything not named keeps its place.
pub async fn arrange(pool: &Db, space_id: &str, order: &[String], placed: &[(String, Vec<String>)]) -> Result<()> {
    // Before the transaction: a pool of one connection has no second to give.
    let known: Vec<String> = sections(pool, Some(space_id)).await.into_iter().map(|s| s.id).collect();
    let mut tx = pool.begin().await.map_err(dberr)?;
    for (i, id) in order.iter().enumerate() {
        sqlx::query("UPDATE categories SET sort_order = ? WHERE app = 'docs' AND board_id = ? AND id = ?")
            .bind(i as i64)
            .bind(space_id)
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }
    for (section_id, articles) in placed {
        if !section_id.is_empty() && !known.contains(section_id) {
            continue;
        }
        for (i, id) in articles.iter().enumerate() {
            sqlx::query("UPDATE docs_articles SET section_id = ?, sort_order = ? WHERE space_id = ? AND id = ?")
                .bind(section_id)
                .bind(i as i64)
                .bind(space_id)
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(dberr)?;
        }
    }
    tx.commit().await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn count_view(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE docs_articles SET views = views + 1 WHERE id = ?").bind(id).execute(pool).await;
}

// ---------------------------------------------------------------------------
// what readers say, and what they looked for
// ---------------------------------------------------------------------------

/// Count a reader's yes or no.
pub async fn vote(pool: &Db, id: &str, helpful: bool) -> Result<()> {
    let col = if helpful { "helpful" } else { "unhelpful" };
    sqlx::query(&format!("UPDATE docs_articles SET {col} = {col} + 1 WHERE id = ?"))
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn add_feedback(pool: &Db, f: &Feedback) -> Result<()> {
    sqlx::query("INSERT INTO docs_feedback (id, article_id, helpful, comment, email, status, created_at) VALUES (?,?,?,?,?,'new',?)")
        .bind(ids::new_id()).bind(&f.article_id).bind(f.helpful).bind(&f.comment).bind(&f.email).bind(dates::now_db())
        .execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Written feedback, newest first: `status` `new` or `done`.
pub async fn feedback(pool: &Db, status: &str) -> Vec<Feedback> {
    sqlx::query_as::<_, Feedback>("SELECT id, article_id, helpful, comment, email, status, created_at FROM docs_feedback WHERE status = ? ORDER BY created_at DESC LIMIT 500")
        .bind(status)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn feedback_count(pool: &Db) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM docs_feedback WHERE status = 'new'").fetch_one(pool).await.unwrap_or(0)
}

pub async fn set_feedback_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    sqlx::query("UPDATE docs_feedback SET status = ? WHERE id = ?")
        .bind(if status == "done" { "done" } else { "new" })
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn delete_feedback(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM docs_feedback WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Keep a search, and drop those older than the log is kept for.
pub async fn log_search(pool: &Db, space_id: &str, query: &str, results: i64) {
    let _ = sqlx::query("INSERT INTO docs_searches (id, space_id, query, results, created_at) VALUES (?,?,?,?,?)")
        .bind(ids::new_id())
        .bind(space_id)
        .bind(query)
        .bind(results)
        .bind(dates::now_db())
        .execute(pool)
        .await;
    let old = chrono::Utc::now() - chrono::Duration::days(rules::SEARCH_LOG_DAYS);
    let _ = sqlx::query("DELETE FROM docs_searches WHERE created_at < ?")
        .bind(dates::to_db_string(&old))
        .execute(pool)
        .await;
}

pub async fn clear_searches(pool: &Db) -> Result<()> {
    sqlx::query("DELETE FROM docs_searches").execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// One thing readers search for: how often, what the last one found, when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Searched {
    pub space_id: String,
    pub query: String,
    pub times: i64,
    pub results: i64,
    pub last: String,
}

/// What was searched for in the last `days`, most often first.
pub async fn searched(pool: &Db, days: i64) -> Vec<Searched> {
    let since = dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(days)));
    let rows: Vec<(String, String, i64, String)> = sqlx::query_as(
        "SELECT space_id, query, results, created_at FROM docs_searches WHERE created_at >= ? ORDER BY created_at DESC LIMIT 20000",
    )
    .bind(since)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut at: HashMap<(String, String), usize> = HashMap::new();
    let mut out: Vec<Searched> = Vec::new();
    for (space_id, query, results, last) in rows {
        match at.get(&(space_id.clone(), query.clone())) {
            Some(i) => out[*i].times += 1,
            None => {
                at.insert((space_id.clone(), query.clone()), out.len());
                out.push(Searched { space_id, query, times: 1, results, last });
            }
        }
    }
    out.sort_by(|a, b| b.times.cmp(&a.times));
    out
}

// ---------------------------------------------------------------------------
// JSON for themes
// ---------------------------------------------------------------------------

pub fn space_json(s: &Space, count: Option<i64>) -> serde_json::Value {
    json!({
        "id": s.id, "name": s.name, "title": s.name, "slug": s.key(), "path": s.path, "intro": s.intro,
        "kind": s.kind, "guide": s.is_guide(), "help": s.kind == "help", "updates": s.is_updates(), "url": s.link(""),
        "search_url": s.link(""), "search_api": s.link("search.json"),
        "rss_url": if s.is_updates() { json!(s.link("rss/")) } else { json!(null) },
        "search_hint": if s.search_hint.is_empty() { "Search".into() } else { s.search_hint.clone() },
        "contact": if s.contact_text.is_empty() && s.contact_url.is_empty() { json!(null) } else {
            json!({ "text": s.contact_text, "label": s.contact_label, "url": s.contact_url })
        },
        "count": count,
    })
}

pub fn section_json(s: &Space, x: &Section, articles: Vec<serde_json::Value>) -> serde_json::Value {
    json!({
        "id": x.id, "name": x.name, "slug": x.slug, "description": x.description,
        "url": s.link(&format!("#{}", x.slug)), "count": articles.len(), "articles": articles,
        "space": space_json(s, None),
    })
}

/// An article for a list or a menu.
pub fn article_json(s: &Space, a: &Article, section: Option<&Section>) -> serde_json::Value {
    json!({
        "id": a.id, "title": a.title, "slug": a.slug, "summary": a.summary, "featured": a.featured != 0,
        "version": a.version, "labels": rules::labels(&a.labels).iter().map(|(k, l)| json!({ "key": k, "label": l })).collect::<Vec<_>>(),
        "date": a.published_at.get(..10).unwrap_or(""), "date_label": vuuut_core::notices::human_date(a.published_at.get(..10).unwrap_or("")),
        "url": s.link(&format!("{}/", a.slug)),
        "section": section.map(|x| json!({ "name": x.name, "slug": x.slug, "url": s.link(&format!("#{}", x.slug)) })),
        "space": space_json(s, None),
        "published_at": a.published_at, "updated_at": a.updated_at,
    })
}
