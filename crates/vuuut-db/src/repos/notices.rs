//! Tools → Notice board: boards, their notices, categories and downloads.
//!
//! The rules (phases, file types, filters) are `vuuut_core::notices`; this
//! module only reads and writes. The body is `MEDIUMTEXT` on MySQL, so it is
//! read through [`Text`]. Counts are added up in Rust, never with `SUM()`
//! (MySQL answers `SUM` of an integer as `DECIMAL`, which `Any` cannot read).
//!
//! Every write that changes what a visitor sees empties the page cache
//! (`content::touch`): notices show on homepages and in themes, not only on
//! the board.

use super::dberr;
use crate::types::Text;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::notices::{self as rules, Board, Filters, Phase};
use vuuut_core::{dates, ids, Result};

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Notice {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub board_id: String,
    pub summary: String,
    pub body: Text,
    pub category_id: String,
    pub reference: String,
    pub issued_by: String,
    #[sqlx(try_from = "Text")]
    pub audience: String,
    pub priority: String,
    pub pinned: i64,
    pub status: String,
    pub published_at: String,
    pub expires_on: String,
    /// The date on the memo itself, `YYYY-MM-DD` or empty.
    pub issued_on: String,
    pub views: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl Notice {
    pub fn phase(&self) -> Phase {
        rules::phase(&self.status, &self.published_at, &self.expires_on, &dates::now_db())
    }
    /// Shown to visitors: live, or archived on a board that keeps an archive.
    pub fn is_public(&self, b: &Board) -> bool {
        b.visible && (matches!(self.phase(), Phase::Live) || (b.archive && self.phase() == Phase::Archived))
    }
    pub fn day(&self) -> &str {
        self.published_at.get(..10).unwrap_or("")
    }
}

const COLS: &str = "id, title, slug, board_id, summary, COALESCE(body, '') AS body, category_id, reference, issued_by, audience, priority, pinned, status, published_at, expires_on, issued_on, views, created_at, updated_at";

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Category {
    pub id: String,
    pub board_id: String,
    pub name: String,
    pub slug: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub tint: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct File {
    pub id: String,
    pub notice_id: String,
    pub name: String,
    pub ext: String,
    pub family: String,
    pub size: i64,
    pub path: String,
    pub url: String,
    pub downloads: i64,
    pub sort_order: i64,
}

const FILE_COLS: &str = "id, notice_id, name, ext, family, size, path, url, downloads, sort_order";

// ---------------------------------------------------------------------------
// boards
// ---------------------------------------------------------------------------

type BoardRow = (String, String, String, String, i64, i64, i64, i64, i64, String, i64);

fn board_of(r: BoardRow) -> Board {
    Board {
        id: r.0,
        name: r.1,
        path: r.2,
        intro: r.3,
        visible: r.4 != 0,
        archive: r.5 != 0,
        show_counts: r.6 != 0,
        per_page: r.7.clamp(5, 100),
        new_days: r.8.clamp(0, 90),
        deadline: rules::deadline_key(&r.9).to_string(),
        sort_order: r.10,
    }
}

const BOARD_COLS: &str =
    "id, name, path, intro, visible, archive, show_counts, per_page, new_days, deadline, sort_order";

pub async fn boards(pool: &Db) -> Vec<Board> {
    sqlx::query_as::<_, BoardRow>(&format!("SELECT {BOARD_COLS} FROM notice_boards ORDER BY sort_order, name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(board_of)
        .collect()
}

pub async fn board(pool: &Db, id: &str) -> Option<Board> {
    sqlx::query_as::<_, BoardRow>(&format!("SELECT {BOARD_COLS} FROM notice_boards WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .map(board_of)
}

pub async fn board_by_path(pool: &Db, path: &str) -> Option<Board> {
    sqlx::query_as::<_, BoardRow>(&format!("SELECT {BOARD_COLS} FROM notice_boards WHERE path = ?"))
        .bind(path)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .map(board_of)
}

/// Insert (empty `id`) or update a board; returns its id. The caller has
/// checked the path with `notices::clean_path` and that no other board has it.
pub async fn save_board(pool: &Db, b: &Board) -> Result<String> {
    let now = dates::now_db();
    let id = if b.id.is_empty() {
        let id = ids::new_id();
        sqlx::query("INSERT INTO notice_boards (id, name, path, intro, visible, archive, show_counts, per_page, new_days, deadline, sort_order, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)")
            .bind(&id).bind(&b.name).bind(&b.path).bind(&b.intro).bind(b.visible as i64).bind(b.archive as i64).bind(b.show_counts as i64).bind(b.per_page).bind(b.new_days).bind(rules::deadline_key(&b.deadline)).bind(b.sort_order).bind(&now).bind(&now)
            .execute(pool).await.map_err(dberr)?;
        id
    } else {
        sqlx::query("UPDATE notice_boards SET name = ?, path = ?, intro = ?, visible = ?, archive = ?, show_counts = ?, per_page = ?, new_days = ?, deadline = ?, sort_order = ?, updated_at = ? WHERE id = ?")
            .bind(&b.name).bind(&b.path).bind(&b.intro).bind(b.visible as i64).bind(b.archive as i64).bind(b.show_counts as i64).bind(b.per_page).bind(b.new_days).bind(rules::deadline_key(&b.deadline)).bind(b.sort_order).bind(&now).bind(&b.id)
            .execute(pool).await.map_err(dberr)?;
        b.id.clone()
    };
    crate::content::touch();
    Ok(id)
}

/// Delete an empty board and its categories. Refused (`Ok(false)`) while it
/// still has notices.
pub async fn delete_board(pool: &Db, id: &str) -> Result<bool> {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM notices WHERE board_id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(dberr)?;
    if n > 0 {
        return Ok(false);
    }
    sqlx::query("DELETE FROM categories WHERE app = 'notices' AND board_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM notice_boards WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(true)
}

/// How many notices (any phase) each board has.
pub async fn board_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT board_id, COUNT(*) FROM notices GROUP BY board_id")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

// ---------------------------------------------------------------------------
// notices
// ---------------------------------------------------------------------------

/// Every notice, newest first — the admin's list.
pub async fn all(pool: &Db) -> Vec<Notice> {
    sqlx::query_as::<_, Notice>(&format!(
        "SELECT {COLS} FROM notices ORDER BY CASE WHEN published_at = '' THEN created_at ELSE published_at END DESC"
    ))
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn find(pool: &Db, id: &str) -> Option<Notice> {
    sqlx::query_as::<_, Notice>(&format!("SELECT {COLS} FROM notices WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn by_slug(pool: &Db, slug: &str) -> Option<Notice> {
    sqlx::query_as::<_, Notice>(&format!("SELECT {COLS} FROM notices WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// A slug no other notice has, from the wanted one or the title.
pub async fn unique_slug(pool: &Db, wanted: &str, title: &str, except: Option<&str>) -> String {
    let base = rules::base_slug(wanted, title);
    let mut slug = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM notices WHERE slug = ? AND id <> ?")
            .bind(&slug)
            .bind(except.unwrap_or(""))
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

/// Insert (no `id`) or update a notice; returns its id.
pub async fn save(pool: &Db, id: Option<&str>, n: &Notice) -> Result<String> {
    let now = dates::now_db();
    let id = match id {
        Some(id) => {
            sqlx::query("UPDATE notices SET title = ?, slug = ?, board_id = ?, summary = ?, body = ?, category_id = ?, reference = ?, issued_by = ?, audience = ?, priority = ?, pinned = ?, status = ?, published_at = ?, expires_on = ?, issued_on = ?, updated_at = ? WHERE id = ?")
                .bind(&n.title).bind(&n.slug).bind(&n.board_id).bind(&n.summary).bind(Text(n.body.0.clone())).bind(&n.category_id).bind(&n.reference).bind(&n.issued_by)
                .bind(&n.audience).bind(&n.priority).bind(n.pinned).bind(&n.status).bind(&n.published_at).bind(&n.expires_on).bind(&n.issued_on).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            id.to_string()
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO notices (id, title, slug, board_id, summary, body, category_id, reference, issued_by, audience, priority, pinned, status, published_at, expires_on, issued_on, views, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,0,?,?)")
                .bind(&id).bind(&n.title).bind(&n.slug).bind(&n.board_id).bind(&n.summary).bind(Text(n.body.0.clone())).bind(&n.category_id).bind(&n.reference).bind(&n.issued_by)
                .bind(&n.audience).bind(&n.priority).bind(n.pinned).bind(&n.status).bind(&n.published_at).bind(&n.expires_on).bind(&n.issued_on).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            id
        }
    };
    crate::content::touch();
    Ok(id)
}

/// Delete a notice and its file rows; returns the stored paths of its files
/// so the caller can remove them from disk.
pub async fn delete(pool: &Db, id: &str) -> Result<Vec<String>> {
    let paths: Vec<String> = files(pool, id).await.into_iter().map(|f| f.path).filter(|p| !p.is_empty()).collect();
    sqlx::query("DELETE FROM notice_files WHERE notice_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM notices WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(paths)
}

pub async fn set_pinned(pool: &Db, id: &str, pinned: bool) -> Result<()> {
    sqlx::query("UPDATE notices SET pinned = ?, updated_at = ? WHERE id = ?")
        .bind(pinned as i64)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn count_view(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE notices SET views = views + 1 WHERE id = ?").bind(id).execute(pool).await;
}

/// The visitor-facing list: one page of public notices matching `f`, pinned
/// first (outside the archive), newest first, and how many match in all.
pub async fn public_page(pool: &Db, b: &Board, f: &Filters, category_id: Option<&str>) -> (Vec<Notice>, i64) {
    let now = dates::now_db();
    let today = now[..10].to_string();
    let mut sql = String::from(
        " FROM notices WHERE board_id = ? AND status = 'published' AND published_at <> '' AND published_at <= ?",
    );
    let mut binds: Vec<String> = vec![b.id.clone(), now.clone()];
    if f.archive {
        if !b.archive {
            return (Vec::new(), 0);
        }
        sql.push_str(" AND expires_on <> '' AND expires_on < ?");
    } else {
        sql.push_str(" AND (expires_on = '' OR expires_on >= ?)");
    }
    binds.push(today);
    if let Some(c) = category_id {
        sql.push_str(" AND category_id = ?");
        binds.push(c.to_string());
    }
    if !f.year.is_empty() {
        sql.push_str(" AND published_at LIKE ?");
        binds.push(format!("{}%", f.year));
    }
    for word in f.q.split_whitespace().take(8) {
        sql.push_str(" AND (title LIKE ? OR summary LIKE ? OR reference LIKE ? OR issued_by LIKE ? OR body LIKE ?)");
        let like = format!("%{}%", word.replace(['%', '_'], ""));
        for _ in 0..5 {
            binds.push(like.clone());
        }
    }
    if f.kind == "any" {
        sql.push_str(" AND EXISTS (SELECT 1 FROM notice_files nf WHERE nf.notice_id = notices.id)");
    } else if !f.kind.is_empty() {
        sql.push_str(" AND EXISTS (SELECT 1 FROM notice_files nf WHERE nf.notice_id = notices.id AND nf.family = ?)");
        binds.push(f.kind.clone());
    }
    let count_sql = format!("SELECT COUNT(*){sql}");
    let mut count = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &binds {
        count = count.bind(b.clone());
    }
    let total = count.fetch_one(pool).await.unwrap_or(0);
    let order = if f.archive { "published_at DESC" } else { "pinned DESC, published_at DESC" };
    let per = b.per_page;
    let offset = (f.page - 1).max(0) * per;
    let q = format!("SELECT {COLS}{sql} ORDER BY {order} LIMIT {per} OFFSET {offset}");
    let mut list = sqlx::query_as::<_, Notice>(&q);
    for b in &binds {
        list = list.bind(b.clone());
    }
    (list.fetch_all(pool).await.unwrap_or_default(), total)
}

/// The latest public notices of a board (pinned first).
pub async fn latest(pool: &Db, b: &Board, limit: i64) -> Vec<Notice> {
    let f = Filters { page: 1, ..Default::default() };
    let b = Board { per_page: limit.clamp(1, 100), ..b.clone() };
    public_page(pool, &b, &f, None).await.0
}

/// The latest live notices across every visible board, newest first (pinned
/// first), for homepages and themes.
pub async fn latest_everywhere(pool: &Db, boards: &[Board], limit: i64) -> Vec<Notice> {
    let mut all: Vec<Notice> = Vec::new();
    for b in boards.iter().filter(|b| b.visible) {
        all.extend(latest(pool, b, limit).await);
    }
    all.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.published_at.cmp(&a.published_at)));
    all.truncate(limit.max(1) as usize);
    all
}

/// The years that have public notices on a board, newest first.
pub async fn years(pool: &Db, board_id: &str) -> Vec<String> {
    let now = dates::now_db();
    let mut ys: Vec<String> = sqlx::query_scalar::<_, String>("SELECT DISTINCT SUBSTR(published_at, 1, 4) FROM notices WHERE board_id = ? AND status = 'published' AND published_at <> '' AND published_at <= ?")
        .bind(board_id)
        .bind(now)
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    ys.sort_by(|a, b| b.cmp(a));
    ys
}

/// How many notices are in each phase, for the admin's tiles and tabs.
pub fn phase_counts(list: &[Notice]) -> HashMap<&'static str, i64> {
    let mut m = HashMap::new();
    for n in list {
        *m.entry(n.phase().key()).or_insert(0) += 1;
    }
    m
}

// ---------------------------------------------------------------------------
// categories
// ---------------------------------------------------------------------------

/// Every category, or one board's.
pub async fn categories(pool: &Db, board_id: Option<&str>) -> Vec<Category> {
    match board_id {
        Some(b) => sqlx::query_as::<_, Category>("SELECT id, board_id, name, slug, description, tint, sort_order FROM categories WHERE app = 'notices' AND board_id = ? ORDER BY sort_order, name").bind(b).fetch_all(pool).await,
        None => sqlx::query_as::<_, Category>("SELECT id, board_id, name, slug, description, tint, sort_order FROM categories WHERE app = 'notices' ORDER BY sort_order, name").fetch_all(pool).await,
    }
    .unwrap_or_default()
}

pub async fn category_by_slug(pool: &Db, board_id: &str, slug: &str) -> Option<Category> {
    sqlx::query_as::<_, Category>("SELECT id, board_id, name, slug, description, tint, sort_order FROM categories WHERE app = 'notices' AND board_id = ? AND slug = ?").bind(board_id).bind(slug).fetch_optional(pool).await.ok().flatten()
}

/// How many notices (of any phase) each category has.
pub async fn category_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT category_id, COUNT(*) FROM notices GROUP BY category_id")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

pub async fn save_category(pool: &Db, id: Option<&str>, c: &Category) -> Result<String> {
    let now = dates::now_db();
    let slug = {
        let base = vuuut_core::directory::slugify(if c.slug.is_empty() { &c.name } else { &c.slug });
        let base = if base.is_empty() { "category".to_string() } else { base };
        let mut slug = base.clone();
        for n in 2..200 {
            let taken: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM categories WHERE app = 'notices' AND board_id = ? AND slug = ? AND id <> ?",
            )
            .bind(&c.board_id)
            .bind(&slug)
            .bind(id.unwrap_or(""))
            .fetch_one(pool)
            .await
            .unwrap_or(0);
            if taken == 0 {
                break;
            }
            slug = format!("{base}-{n}");
        }
        slug
    };
    let id = match id {
        Some(id) => {
            sqlx::query("UPDATE categories SET board_id = ?, name = ?, slug = ?, description = ?, tint = ?, sort_order = ?, updated_at = ? WHERE app = 'notices' AND id = ?")
                .bind(&c.board_id).bind(&c.name).bind(&slug).bind(&c.description).bind(&c.tint).bind(c.sort_order).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            id.to_string()
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO categories (app, id, board_id, name, slug, description, tint, sort_order, created_at, updated_at) VALUES ('notices', ?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&c.board_id).bind(&c.name).bind(&slug).bind(&c.description).bind(&c.tint).bind(c.sort_order).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            id
        }
    };
    crate::content::touch();
    Ok(id)
}

/// Delete a category; its notices become uncategorised.
pub async fn delete_category(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("UPDATE notices SET category_id = '' WHERE category_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM categories WHERE app = 'notices' AND id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

// ---------------------------------------------------------------------------
// files
// ---------------------------------------------------------------------------

pub async fn files(pool: &Db, notice_id: &str) -> Vec<File> {
    sqlx::query_as::<_, File>(&format!(
        "SELECT {FILE_COLS} FROM notice_files WHERE notice_id = ? ORDER BY sort_order, created_at"
    ))
    .bind(notice_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// The files of many notices at once, by notice id.
pub async fn files_for(pool: &Db, notice_ids: &[&str]) -> HashMap<String, Vec<File>> {
    let mut out: HashMap<String, Vec<File>> = HashMap::new();
    for chunk in notice_ids.chunks(200) {
        if chunk.is_empty() {
            continue;
        }
        let marks = vec!["?"; chunk.len()].join(",");
        let sql = format!(
            "SELECT {FILE_COLS} FROM notice_files WHERE notice_id IN ({marks}) ORDER BY sort_order, created_at"
        );
        let mut q = sqlx::query_as::<_, File>(&sql);
        for id in chunk {
            q = q.bind(*id);
        }
        for f in q.fetch_all(pool).await.unwrap_or_default() {
            out.entry(f.notice_id.clone()).or_default().push(f);
        }
    }
    out
}

pub async fn find_file(pool: &Db, id: &str) -> Option<File> {
    sqlx::query_as::<_, File>(&format!("SELECT {FILE_COLS} FROM notice_files WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn add_file(pool: &Db, f: &File) -> Result<String> {
    let id = ids::new_id();
    let next: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM notice_files WHERE notice_id = ?")
        .bind(&f.notice_id)
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    sqlx::query("INSERT INTO notice_files (id, notice_id, name, ext, family, size, path, url, downloads, sort_order, created_at) VALUES (?,?,?,?,?,?,?,?,0,?,?)")
        .bind(&id).bind(&f.notice_id).bind(&f.name).bind(&f.ext).bind(&f.family).bind(f.size).bind(&f.path).bind(&f.url).bind(next).bind(dates::now_db())
        .execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

pub async fn update_file(pool: &Db, id: &str, name: &str, sort_order: i64) -> Result<()> {
    sqlx::query("UPDATE notice_files SET name = ?, sort_order = ? WHERE id = ?")
        .bind(name)
        .bind(sort_order)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// Delete a file row; returns its stored path.
pub async fn delete_file(pool: &Db, id: &str) -> Result<Option<String>> {
    let path = find_file(pool, id).await.map(|f| f.path).filter(|p| !p.is_empty());
    sqlx::query("DELETE FROM notice_files WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(path)
}

pub async fn count_download(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE notice_files SET downloads = downloads + 1 WHERE id = ?").bind(id).execute(pool).await;
}

/// Whether another notice's file row points at the same stored file (a
/// duplicated notice shares its files).
pub async fn path_in_use(pool: &Db, path: &str) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM notice_files WHERE path = ?")
        .bind(path)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
        > 0
}

/// Every file's downloads, added up here.
pub async fn total_downloads(pool: &Db) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT downloads FROM notice_files")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .sum()
}

// ---------------------------------------------------------------------------
// JSON for themes
// ---------------------------------------------------------------------------

pub fn board_json(b: &Board, count: Option<i64>) -> serde_json::Value {
    serde_json::json!({
        "id": b.id, "name": b.name, "slug": b.key(), "path": b.path, "intro": b.intro,
        "url": b.link(""), "rss_url": b.link("rss/"), "archive_url": if b.archive { serde_json::json!(b.link("?archive=1")) } else { serde_json::Value::Null },
        "deadline": b.deadline,
        "count": count,
    })
}

pub fn file_json(b: &Board, f: &File) -> serde_json::Value {
    let (family, kind_label) = rules::file_kind(&f.ext).unwrap_or(("file", "File"));
    serde_json::json!({
        "id": f.id, "name": f.name, "ext": f.ext, "type": family, "type_label": kind_label, "ext_label": f.ext.to_ascii_uppercase(),
        "size": f.size, "size_label": rules::human_size(f.size),
        "downloads": if b.show_counts { serde_json::json!(f.downloads) } else { serde_json::Value::Null },
        "url": b.link(&format!("download/{}/{}", f.id, rules::download_filename(&f.name, &f.ext))),
        "view_url": f.url,
    })
}

pub fn category_json(b: &Board, c: &Category, count: Option<i64>) -> serde_json::Value {
    serde_json::json!({
        "id": c.id, "name": c.name, "slug": c.slug, "description": c.description, "tint": c.tint,
        "url": b.link(&format!("?category={}", c.slug)), "count": count, "board": b.key(),
    })
}

pub fn notice_json(b: &Board, n: &Notice, files: &[File], category: Option<&Category>) -> serde_json::Value {
    let day = n.day().to_string();
    let date = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d").ok();
    let age = date.map(|d| (chrono::Utc::now().date_naive() - d).num_days()).unwrap_or(i64::MAX);
    let phase = n.phase();
    serde_json::json!({
        "id": n.id, "title": n.title, "slug": n.slug, "summary": n.summary,
        "body_html": vuuut_core::directory::paragraphs(&n.body.0),
        "reference": n.reference, "issued_by": n.issued_by, "audience": n.audience,
        "priority": n.priority, "priority_label": rules::label(rules::PRIORITIES, &n.priority),
        "urgent": n.priority == "urgent", "important": n.priority == "important",
        "pinned": n.pinned != 0, "new": b.new_days > 0 && age >= 0 && age < b.new_days,
        "archived": phase == Phase::Archived,
        "date": day, "date_label": rules::human_date(&day),
        "day": day.get(8..10).unwrap_or(""),
        "month": date.map(|d| d.format("%b").to_string()).unwrap_or_default(),
        "year": day.get(..4).unwrap_or(""),
        "expires_on": n.expires_on, "expires_label": rules::human_date(&n.expires_on),
        // "Valid until" / "Last date" / "Closes", or "Expired" / "Closed"
        // once past, as the board words it; empty without an expiry date.
        "expires_caption": if n.expires_on.is_empty() { "" } else {
            let (open, past) = rules::deadline_words(&b.deadline);
            if phase == Phase::Archived { past } else { open }
        },
        "issued_on": n.issued_on, "issued_on_label": rules::human_date(&n.issued_on),
        "board": board_json(b, None),
        "category": category.map(|c| category_json(b, c, None)),
        "files": files.iter().map(|f| file_json(b, f)).collect::<Vec<_>>(),
        "file_count": files.len(), "has_files": !files.is_empty(),
        "url": b.link(&format!("{}/", n.slug)),
    })
}

/// Notices as theme JSON, with their boards, files and categories looked up
/// once. A notice whose board is gone is left out.
pub async fn notices_json(pool: &Db, boards: &[Board], list: &[Notice]) -> Vec<serde_json::Value> {
    let ids: Vec<&str> = list.iter().map(|n| n.id.as_str()).collect();
    let files = files_for(pool, &ids).await;
    let cats = categories(pool, None).await;
    list.iter()
        .filter_map(|n| {
            let b = boards.iter().find(|b| b.id == n.board_id)?;
            Some(notice_json(
                b,
                n,
                files.get(&n.id).map(Vec::as_slice).unwrap_or(&[]),
                cats.iter().find(|c| c.id == n.category_id),
            ))
        })
        .collect()
}
