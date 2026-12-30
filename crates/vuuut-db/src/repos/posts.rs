//! Posts repository — browse with NQL filters, read, add, edit, destroy.
use crate::Db;
use sqlx::{Any, QueryBuilder};
use std::collections::BTreeSet;
use vuuut_core::{dates, ids, models::Post, slug, Result, VuuutError};
use vuuut_nql::{self, Expr};

use super::{attach_meta, dberr, PostRelations, PostRow, POST_COLS};

#[derive(Debug, Default, Clone)]
pub struct BrowsePosts {
    /// Extra NQL filters ANDed to the enforced ones.
    pub filter: Option<Expr>,
    /// `popular` is the most read of the last [`POPULAR_DAYS`]; otherwise
    /// columns, as in `published_at desc`.
    pub order: Option<String>,
    /// 15 default; negative = all.
    pub limit: i64,
    pub page: i64,
    /// Restrict to type: post/page (None = both).
    pub post_type: Option<String>,
    /// Content-API semantics: only published.
    pub public: bool,
    pub include_authors: bool,
    pub include_tags: bool,
    /// Restrict to one language. `None` means every language, which is what
    /// the admin lists and the Content API want.
    ///
    /// A pair rather than one code because the default language is stored as
    /// NULL and never backfilled (see `0014_multilingual.sql`): asking for it
    /// has to match both spellings, and asking for any other language must
    /// match only the explicit code. Getting that wrong shows every existing
    /// post in every language's archive.
    pub locale: Option<String>,
    pub default_locale: Option<String>,
}

#[derive(Debug)]
pub struct PostsPage {
    pub posts: Vec<Post>,
    pub total: i64,
    pub limit: i64,
    pub page: i64,
}

/// Admin list constraints are applied before counting, sorting and paging.
/// Keeping this separate avoids changing Content API ordering semantics.
#[derive(Debug, Default, Clone)]
pub struct AdminBrowsePosts {
    pub filter: Option<Expr>,
    pub post_type: String,
    pub author_id: Option<String>,
    pub search: String,
    pub status: Option<String>,
    pub sort: String,
    pub page: i64,
    pub limit: i64,
}

pub struct AdminPostsPage {
    pub listing: PostsPage,
    /// Counts omit the selected status, so tabs remain useful on every page.
    pub counts: std::collections::HashMap<String, i64>,
}

fn admin_query(sql: String, join: &str, q: &AdminBrowsePosts) -> Result<QueryBuilder<'static, Any>> {
    let mut query = QueryBuilder::new(sql);
    query.push(" FROM posts").push(join).push(" WHERE posts.type = ").push_bind(q.post_type.clone());
    if let Some(author) = &q.author_id {
        query
            .push(" AND EXISTS (SELECT 1 FROM posts_authors own WHERE own.post_id = posts.id AND own.author_id = ")
            .push_bind(author.clone())
            .push(")");
    }
    if let Some(expr) = &q.filter {
        let compiled = vuuut_nql::compile(expr, "posts")?;
        query.push(" AND (");
        push_clause_with_binds(&mut query, &compiled.clause, &compiled.binds);
        query.push(")");
    }
    if !q.search.trim().is_empty() {
        // `!` as the LIKE escape character, not `\`: a backslash has no
        // meaning inside a SQLite string but is an escape *inside the string
        // literal itself* on MySQL, where `ESCAPE '\'` never terminates and
        // the query dies with a syntax error. `!` means nothing to either
        // engine's lexer. The pattern is a bound parameter, not literal SQL,
        // so escaping it with `!` travels as plain data.
        // Every word has to be there somewhere, in any order.
        for word in q.search.split_whitespace().take(8) {
            let escaped = word.replace('!', "!!").replace('%', "!%").replace('_', "!_");
            let pattern = format!("%{escaped}%");
            query.push(" AND (posts.title LIKE ").push_bind(pattern.clone()).push(" ESCAPE '!'")
                .push(" OR posts.custom_excerpt LIKE ").push_bind(pattern.clone()).push(" ESCAPE '!'")
                .push(" OR posts.plaintext LIKE ").push_bind(pattern.clone()).push(" ESCAPE '!'")
                .push(" OR EXISTS (SELECT 1 FROM posts_authors pa JOIN users u ON u.id = pa.author_id WHERE pa.post_id = posts.id AND (u.name LIKE ")
                .push_bind(pattern.clone()).push(" ESCAPE '!' OR u.slug LIKE ").push_bind(pattern)
                .push(" ESCAPE '!'))) ");
        }
    }
    Ok(query)
}

/// How many entries match, by status. The status, order and page asked for
/// play no part in it.
pub async fn count_admin(pool: &Db, q: &AdminBrowsePosts) -> Result<std::collections::HashMap<String, i64>> {
    let mut grouped = admin_query("SELECT posts.status, COUNT(*)".into(), "", q)?;
    grouped.push(" GROUP BY posts.status");
    Ok(grouped.build_query_as::<(String, i64)>().fetch_all(pool).await.map_err(dberr)?.into_iter().collect())
}

/// How far back `order="popular"` looks, so an old hit makes room for new work.
pub const POPULAR_DAYS: i64 = 30;

/// ` LEFT JOIN … pv` giving every post its page views as `pv.views`, for a
/// query to sort by. `since` is a `WHERE` on `page_views`, or nothing.
///
/// Paths are counted first (a covering-index scan, a few hundred rows) and
/// only then matched to slugs; matching raw page_views per post (the old
/// correlated subquery in ORDER BY) ran the LIKE once per view per post, 3.8s
/// on 127k views. CROSS JOIN keeps the path aggregate as the outer loop, else
/// SQLite re-runs it for every post. Concatenation is spelled per engine: this
/// goes into a QueryBuilder, so the dialect translator never sees it, and `||`
/// is logical OR on MySQL.
fn views_join(since: &str) -> String {
    let (equals, prefix) = match crate::pool::engine() {
        vuuut_core::database::Engine::Sqlite => ("'/' || p.slug || '/'", "'/' || p.slug || '/%'"),
        vuuut_core::database::Engine::MySql => ("CONCAT('/', p.slug, '/')", "CONCAT('/', p.slug, '/%')"),
    };
    format!(
        " LEFT JOIN (SELECT p.id AS post_id, SUM(v.n) AS views \
         FROM (SELECT path, COUNT(*) AS n FROM page_views{since} GROUP BY path) v CROSS JOIN posts p \
         WHERE v.path = {equals} OR v.path LIKE {prefix} GROUP BY p.id) pv ON pv.post_id = posts.id"
    )
}

pub async fn browse_admin(pool: &Db, q: &AdminBrowsePosts) -> Result<AdminPostsPage> {
    let counts = count_admin(pool, q).await?;
    let total = q
        .status
        .as_ref()
        .map(|status| counts.get(status).copied().unwrap_or(0))
        .unwrap_or_else(|| counts.values().sum());
    let limit = q.limit.clamp(1, 100);
    let pages = ((total + limit - 1) / limit).max(1);
    let page = q.page.clamp(1, pages);
    let views_join = if q.sort == "views" { views_join("") } else { String::new() };
    let cols = POST_COLS.split(", ").map(|c| format!("posts.{c}")).collect::<Vec<_>>().join(", ");
    let mut query = admin_query(format!("SELECT {cols}"), &views_join, q)?;
    if let Some(status) = &q.status {
        query.push(" AND posts.status = ").push_bind(status.clone());
    }
    const DATE: &str = "COALESCE(CASE WHEN posts.status IN ('draft','scheduled') THEN posts.updated_at ELSE posts.published_at END, posts.updated_at, posts.created_at)";
    query.push(" ORDER BY ");
    match q.sort.as_str() {
        "oldest" => {
            query.push(format!("{DATE} ASC, posts.id ASC"));
        }
        "title" => {
            query.push("LOWER(COALESCE(posts.title, 'Untitled')) ASC, posts.id ASC");
        }
        "views" => {
            query.push(format!("COALESCE(pv.views, 0) DESC, {DATE} DESC, posts.id DESC"));
        }
        _ => {
            query.push(format!("{DATE} DESC, posts.id DESC"));
        }
    }
    query.push(" LIMIT ").push_bind(limit).push(" OFFSET ").push_bind((page - 1) * limit);
    let rows = query.build_query_as::<PostRow>().fetch_all(pool).await.map_err(dberr)?;
    let mut posts: Vec<Post> = rows.into_iter().map(Into::into).collect();
    let relations = load_relations(pool, &posts).await?;
    attach_meta(&mut posts, &relations);
    Ok(AdminPostsPage { listing: PostsPage { posts, total, limit, page }, counts })
}

fn enforce_exprs(q: &BrowsePosts) -> Vec<Expr> {
    let mut parts = Vec::new();
    if q.public {
        parts.push(cond("status", "published"));
    }
    if let Some(t) = &q.post_type {
        parts.push(cond("type", t));
    }
    if let Some(f) = &q.filter {
        parts.push(f.clone());
    }
    parts
}

/// The locale predicate for a browse, as raw SQL.
///
/// Not expressed in NQL: NQL has no way to say "this column is NULL or equals
/// this", and the default language needs exactly that. Written here, with the
/// code bound rather than interpolated.
fn locale_clause(q: &BrowsePosts) -> Option<(&'static str, String)> {
    let wanted = q.locale.as_deref()?.trim();
    if wanted.is_empty() {
        return None;
    }
    let is_default = q.default_locale.as_deref().is_some_and(|d| d.eq_ignore_ascii_case(wanted));
    if is_default {
        // NULL is the default language, so both spellings match.
        Some(("(posts.locale IS NULL OR posts.locale = ", wanted.to_string()))
    } else {
        Some(("(posts.locale = ", wanted.to_string()))
    }
}

fn cond(key: &str, value: &str) -> Expr {
    Expr::Cond(vuuut_nql::Cond {
        key: key.into(),
        cmp: vuuut_nql::Cmp::Eq,
        value: vuuut_nql::NqlValue::Str(value.into()),
    })
}

fn order_clause(order: Option<&str>) -> String {
    let allowed =
        ["published_at", "updated_at", "created_at", "title", "slug", "featured", "reading_time", "id", "status"];
    let default = "posts.published_at DESC, posts.id DESC".to_string();
    let Some(order) = order else { return default };
    let mut parts = Vec::new();
    for part in order.split(',') {
        let mut tokens = part.split_whitespace();
        let (Some(col), dir) = (tokens.next(), tokens.next().unwrap_or("DESC")) else {
            continue;
        };
        if !allowed.contains(&col) {
            continue;
        }
        let dir = if dir.eq_ignore_ascii_case("asc") { "ASC" } else { "DESC" };
        parts.push(format!("posts.{col} {dir}"));
    }
    if parts.is_empty() {
        default
    } else {
        parts.join(", ")
    }
}

/// Push a JSON bind value onto a QueryBuilder (writes the `?` too).
pub(crate) fn push_bind(qb: &mut QueryBuilder<'_, Any>, v: &serde_json::Value) {
    match v {
        serde_json::Value::String(s) => {
            qb.push_bind(s.clone());
        }
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                qb.push_bind(i);
            } else {
                qb.push_bind(n.as_f64().unwrap_or(0.0));
            }
        }
        serde_json::Value::Bool(b) => {
            qb.push_bind(*b);
        }
        serde_json::Value::Null => {
            qb.push_bind(Option::<String>::None);
        }
        other => {
            qb.push_bind(other.to_string());
        }
    }
}

/// Push a compiled NQL clause (with embedded `?` marks) and its binds,
/// interleaving text and placeholders — push_bind writes its own `?`, so
/// the clause must be split rather than pushed whole.
pub(crate) fn push_clause_with_binds(qb: &mut QueryBuilder<'_, Any>, clause: &str, binds: &[serde_json::Value]) {
    let mut parts = clause.split('?');
    if let Some(first) = parts.next() {
        qb.push(first);
    }
    for (part, val) in parts.zip(binds.iter()) {
        push_bind(qb, val);
        qb.push(part);
    }
}

/// ANDs the locale predicate onto a query that may or may not already have a
/// WHERE. Shared by the rows query and the count, which have to agree or the
/// pager counts pages that are not there.
fn push_locale(qb: &mut QueryBuilder<'_, Any>, q: &BrowsePosts, has_where: bool) {
    if let Some((open, code)) = locale_clause(q) {
        qb.push(if has_where { " AND " } else { " WHERE " });
        qb.push(open);
        qb.push_bind(code);
        qb.push(")");
    }
}

pub async fn browse(pool: &Db, q: &BrowsePosts) -> Result<PostsPage> {
    let enforced = enforce_exprs(q);
    let combined = enforced.into_iter().reduce(|a, b| Expr::And(vec![a, b]));

    let mut qb = QueryBuilder::<Any>::new("SELECT ");
    qb.push(POST_COLS);
    qb.push(" FROM posts");
    let popular = q.order.as_deref().map(str::trim) == Some("popular");
    if popular {
        // Only digits and dashes, made here, so it can stand in the SQL.
        let since = (chrono::Utc::now() - chrono::Duration::days(POPULAR_DAYS)).format("%Y-%m-%d");
        qb.push(views_join(&format!(" WHERE created_at >= '{since}'")));
    }

    let has_where = combined.is_some();
    if let Some(expr) = combined {
        let sql = vuuut_nql::compile(&expr, "posts")?;
        qb.push(" WHERE ");
        push_clause_with_binds(&mut qb, &sql.clause, &sql.binds);
    }
    push_locale(&mut qb, q, has_where);
    let limit = if q.limit > 0 { q.limit } else { 15 };
    let page = q.page.max(1);
    qb.push(" ORDER BY ");
    if popular {
        // Before a site has readers, the editor's featured posts lead.
        qb.push("COALESCE(pv.views, 0) DESC, posts.featured DESC, posts.published_at DESC, posts.id DESC");
    } else {
        qb.push(order_clause(q.order.as_deref()));
    }

    if q.limit >= 0 {
        qb.push(" LIMIT ");
        qb.push_bind(limit);
        qb.push(" OFFSET ");
        qb.push_bind((page - 1) * limit);
    }

    let rows: Vec<PostRow> = qb.build_query_as::<PostRow>().fetch_all(pool).await.map_err(dberr)?;

    // total count for pagination meta
    let mut cqb = QueryBuilder::<Any>::new("SELECT COUNT(*) FROM posts");
    let count_expr = enforce_count_expr(q);
    let count_has_where = count_expr.is_some();
    if let Some(expr) = count_expr {
        let sql = vuuut_nql::compile(&expr, "posts")?;
        cqb.push(" WHERE ");
        push_clause_with_binds(&mut cqb, &sql.clause, &sql.binds);
    }
    push_locale(&mut cqb, q, count_has_where);
    let total: i64 = cqb.build_query_scalar().fetch_one(pool).await.map_err(dberr)?;

    let mut posts: Vec<Post> = rows.into_iter().map(Into::into).collect();
    let rel = load_relations(pool, &posts).await?;
    attach_meta(&mut posts, &rel);
    Ok(PostsPage { posts, total, limit, page })
}

fn enforce_count_expr(q: &BrowsePosts) -> Option<Expr> {
    let parts = enforce_exprs(q);
    parts.into_iter().reduce(|a, b| Expr::And(vec![a, b]))
}

/// Rows that belong to these posts, each post's in the order asked for.
///
/// A page of a theme shows its posts a few at a time and asks for each few, so
/// reading a whole table here cost a site with a thousand posts most of the
/// time of every page.
async fn of_posts<T>(pool: &Db, post_ids: &BTreeSet<&str>, select: &str, order: &str) -> Result<Vec<T>>
where
    T: for<'r> sqlx::FromRow<'r, sqlx::any::AnyRow> + Send + Unpin,
{
    let ids: Vec<&str> = post_ids.iter().copied().collect();
    let mut out = Vec::new();
    // SQLite and MySQL both take this many in one question without trouble.
    for some in ids.chunks(500) {
        let mut q = QueryBuilder::<Any>::new(select);
        q.push(" WHERE post_id IN (");
        let mut list = q.separated(", ");
        for id in some {
            list.push_bind(id.to_string());
        }
        q.push(") ").push(order);
        out.extend(q.build_query_as::<T>().fetch_all(pool).await.map_err(dberr)?);
    }
    Ok(out)
}

/// Load authors/tags/meta for a batch of posts (avoids N+1).
pub async fn load_relations(pool: &Db, posts: &[Post]) -> Result<PostRelations> {
    if posts.is_empty() {
        return Ok(PostRelations::default());
    }
    let post_ids: BTreeSet<&str> = posts.iter().map(|p| p.id.as_str()).collect();
    let mut rel = PostRelations::default();

    let author_rows: Vec<(String, String)> =
        of_posts(pool, &post_ids, "SELECT post_id, author_id FROM posts_authors", "ORDER BY sort_order, id").await?;
    let author_ids: BTreeSet<String> = author_rows.iter().map(|(_, a)| a.clone()).collect();
    rel.post_authors = author_rows;
    if !author_ids.is_empty() {
        rel.authors = super::users::find_by_ids(pool, &author_ids).await?;
    }

    let tag_rows: Vec<(String, String)> =
        of_posts(pool, &post_ids, "SELECT post_id, tag_id FROM posts_tags", "ORDER BY sort_order, id").await?;
    let tag_ids: BTreeSet<String> = tag_rows.iter().map(|(_, t)| t.clone()).collect();
    rel.post_tags = tag_rows;
    if !tag_ids.is_empty() {
        rel.tags = super::tags::find_by_ids(pool, &tag_ids).await?;
    }

    rel.post_tiers =
        of_posts(pool, &post_ids, "SELECT post_id, product_id FROM posts_products", "ORDER BY sort_order").await?;

    let meta_rows: Vec<super::MetaRow> = of_posts(
        pool,
        &post_ids,
        "SELECT post_id, og_image, og_title, og_description, twitter_image, twitter_title, twitter_description, meta_title, meta_description, email_subject, email_preview, frontmatter, feature_image_alt, feature_image_caption FROM posts_meta",
        "",
    )
    .await?;
    rel.meta = meta_rows.into_iter().map(Into::into).collect();

    Ok(rel)
}

pub async fn find_by_slug(pool: &Db, slug_: &str, post_type: &str, public: bool) -> Result<Option<Post>> {
    let post = sqlx::query_as::<_, PostRow>(&format!(
        "SELECT {POST_COLS} FROM posts WHERE slug = ? AND type = ? {} LIMIT 1",
        if public { "AND status = 'published'" } else { "" }
    ))
    .bind(slug_)
    .bind(post_type)
    .fetch_optional(pool)
    .await
    .map_err(dberr)?
    .map(Into::into);
    let Some(mut post) = post else { return Ok(None) };
    let rel = load_relations(pool, std::slice::from_ref(&post)).await?;
    attach_meta(std::slice::from_mut(&mut post), &rel);
    Ok(Some(post))
}

/// Which of `slugs` are in use: by a published post or page or, with
/// `archives`, by a tag or an author. The page every new site starts with does
/// not count while it is as it came.
pub async fn slugs_in_use(pool: &Db, slugs: &[&str], archives: bool) -> Result<Vec<String>> {
    let marks = vec!["?"; slugs.len()].join(",");
    let mut sql = format!(
        "SELECT slug FROM posts WHERE status = 'published' AND slug IN ({marks}) \
         AND NOT (COALESCE(markdown, '') = ? AND COALESCE(lexical, '') = '' AND updated_at = created_at)"
    );
    if archives {
        sql = format!(
            "SELECT slug FROM tags WHERE slug IN ({marks}) UNION SELECT slug FROM users WHERE slug IN ({marks})"
        );
    }
    let mut query = sqlx::query_scalar::<_, String>(&sql);
    for slug in slugs.iter().chain(slugs.iter().filter(|_| archives)) {
        query = query.bind(*slug);
    }
    if !archives {
        query = query.bind(crate::seed::STARTER_PAGE);
    }
    query.fetch_all(pool).await.map_err(dberr)
}

pub async fn find_by_id(pool: &Db, id: &str) -> Result<Option<Post>> {
    let post = sqlx::query_as::<_, PostRow>(&format!("SELECT {POST_COLS} FROM posts WHERE id = ? LIMIT 1"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?
        .map(Into::into);
    let Some(mut post) = post else { return Ok(None) };
    let rel = load_relations(pool, std::slice::from_ref(&post)).await?;
    attach_meta(std::slice::from_mut(&mut post), &rel);
    Ok(Some(post))
}

pub async fn find_by_uuid(pool: &Db, uuid: &str) -> Result<Option<Post>> {
    let post = sqlx::query_as::<_, PostRow>(&format!("SELECT {POST_COLS} FROM posts WHERE uuid = ? LIMIT 1"))
        .bind(uuid)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?
        .map(Into::into);
    let Some(mut post) = post else { return Ok(None) };
    let rel = load_relations(pool, std::slice::from_ref(&post)).await?;
    attach_meta(std::slice::from_mut(&mut post), &rel);
    Ok(Some(post))
}

/// Input for creating a post; html/plaintext/reading-time are precomputed
/// by the caller (the markdown pipeline lives in vuuut-render).
#[derive(Debug, Default, Clone)]
pub struct NewPost {
    pub title: String,
    pub slug: Option<String>,
    /// Koenig's editor state. Posts written in the admin editor carry this;
    /// `markdown` is the older path and the two are mutually exclusive in
    /// practice — whichever is set is the source the editor reopens.
    pub lexical: Option<String>,
    pub markdown: Option<String>,
    pub html: Option<String>,
    pub plaintext: Option<String>,
    pub custom_excerpt: Option<String>,
    pub feature_image: Option<String>,
    pub featured: bool,
    pub post_type: String,
    pub status: String,
    pub visibility: String,
    pub published_at: Option<String>,
    pub codeinjection_head: Option<String>,
    pub codeinjection_foot: Option<String>,
    pub custom_template: Option<String>,
    pub canonical_url: Option<String>,
    /// `None` keeps Ghost's default of showing both.
    pub show_title_and_feature_image: Option<bool>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub og_title: Option<String>,
    pub og_description: Option<String>,
    pub og_image: Option<String>,
    pub twitter_title: Option<String>,
    pub twitter_description: Option<String>,
    pub twitter_image: Option<String>,
    pub email_subject: Option<String>,
    pub feature_image_alt: Option<String>,
    pub feature_image_caption: Option<String>,
    pub author_ids: Vec<String>,
    pub tag_ids: Vec<String>,
    pub tier_ids: Vec<String>,
    pub reading_time: i64,
    /// Tools → Custom fields: the values as a JSON object, already checked
    /// by `vuuut_core::custom_fields`. `None` stores nothing.
    pub custom_fields: Option<String>,
}

pub async fn slug_exists(pool: &Db, slug_: &str, post_type: &str, self_id: Option<&str>) -> Result<bool> {
    let count: i64 = match self_id {
        Some(id) => {
            sqlx::query_scalar("SELECT COUNT(*) FROM posts WHERE slug = ? AND type = ? AND id != ?")
                .bind(slug_)
                .bind(post_type)
                .bind(id)
                .fetch_one(pool)
                .await
        }
        None => {
            sqlx::query_scalar("SELECT COUNT(*) FROM posts WHERE slug = ? AND type = ?")
                .bind(slug_)
                .bind(post_type)
                .fetch_one(pool)
                .await
        }
    }
    .map_err(dberr)?;
    Ok(count > 0)
}

pub async fn generate_unique_slug(pool: &Db, title: &str, post_type: &str, self_id: Option<&str>) -> Result<String> {
    let mut s = slug::cut(&slug::for_url(title), slug::LONGEST);
    if s.is_empty() {
        s = format!("{post_type}-1");
    }
    let protected = ["vuuut", "ghost", "rss", "amp", "feed"];
    if protected.contains(&s.as_str()) {
        s = format!("{s}-{post_type}");
    }
    let mut candidate = s.clone();
    let mut i = 1;
    while slug_exists(pool, &candidate, post_type, self_id).await? {
        i += 1;
        candidate = format!("{s}-{i}");
    }
    Ok(candidate)
}

/// Return a content field to stored form before it is persisted.
///
/// Everything Vuuut serves carries the install's base path, so content
/// round-tripped through the editor or the Admin API comes back with
/// `/blog/content/images/…` in it. Normalizing on the way in keeps the base
/// path out of the database, so moving the site to a different path stays a
/// config change rather than a data migration.
///
/// A no-op for an install at a domain root.
fn stored(v: &Option<String>) -> Option<String> {
    v.as_deref().map(vuuut_core::url::unbase_assets)
}

/// [`stored`] for rendered HTML, which also carries internal links.
///
/// `unbase_assets` only normalizes Ghost's own asset trees, where a textual
/// match is unambiguous. HTML can be read more precisely than that, so every
/// URL attribute is normalized here — including `href="/blog/about/"`, which
/// is what someone gets by pasting a link out of their address bar. Without
/// this it would be stored with the base path already on it and come back out
/// of the renderer as `/blog/blog/about/`.
fn stored_html(v: &Option<String>) -> Option<String> {
    v.as_deref().map(vuuut_core::url::unrewrite_html).map(|h| vuuut_core::url::unbase_assets(&h))
}

pub async fn insert(pool: &Db, new: &NewPost, author_id: &str) -> Result<Post> {
    crate::content::touch();
    let id = ids::new_id();
    let now = dates::now_db();
    let now_dt = chrono::Utc::now();
    let post_type = if new.post_type.is_empty() { "post".into() } else { new.post_type.clone() };
    let slug_ = match &new.slug {
        Some(s) if !s.trim().is_empty() => {
            let s2 = slug::for_url(s);
            if slug_exists(pool, &s2, &post_type, None).await? {
                generate_unique_slug(pool, &s2, &post_type, None).await?
            } else {
                s2
            }
        }
        _ => generate_unique_slug(pool, &new.title, &post_type, None).await?,
    };

    let status = if new.status.is_empty() { "draft".to_string() } else { new.status.clone() };
    let published_at = if status == "published" {
        Some(new.published_at.clone().unwrap_or_else(|| dates::to_db_string(&now_dt)))
    } else {
        new.published_at.clone()
    };

    let reading_time = if new.reading_time > 0 { new.reading_time } else { 1 };

    super::tiers::validate_post_tiers(
        pool,
        if new.visibility.is_empty() { "public" } else { &new.visibility },
        &new.tier_ids,
    )
    .await?;
    if new.visibility == "tiers" && new.tier_ids.is_empty() && status != "draft" {
        return Err(VuuutError::ValidationError {
            message: "Choose at least one paid tier before publishing.".into(),
            context: Some("tiers".into()),
        });
    }
    let mut tx = pool.begin().await.map_err(dberr)?;
    sqlx::query("INSERT INTO posts (id, uuid, title, slug, lexical, markdown, html, plaintext, type, status, visibility, featured, feature_image, custom_excerpt, reading_time, codeinjection_head, codeinjection_foot, custom_template, canonical_url, created_at, updated_at, published_at, published_by, show_title_and_feature_image, custom_fields) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(ids::random_hex(16))
        .bind(&new.title)
        .bind(&slug_)
        .bind(stored(&new.lexical))
        .bind(stored(&new.markdown))
        .bind(stored_html(&new.html))
        .bind(&new.plaintext)
        .bind(&post_type)
        .bind(&status)
        .bind(if new.visibility.is_empty() { "public" } else { new.visibility.as_str() })
        .bind(new.featured)
        .bind(stored(&new.feature_image))
        .bind(&new.custom_excerpt)
        .bind(reading_time)
        .bind(&new.codeinjection_head)
        .bind(&new.codeinjection_foot)
        .bind(&new.custom_template)
        .bind(&new.canonical_url)
        .bind(&now)
        .bind(&now)
        .bind(&published_at)
        .bind(author_id)
        .bind(new.show_title_and_feature_image.unwrap_or(true))
        .bind(&new.custom_fields)
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;

    let meta = [
        &new.meta_title,
        &new.meta_description,
        &new.og_title,
        &new.og_description,
        &new.og_image,
        &new.twitter_title,
        &new.twitter_description,
        &new.twitter_image,
        &new.email_subject,
        &new.feature_image_alt,
        &new.feature_image_caption,
    ];
    if meta.iter().any(|v| v.is_some()) {
        sqlx::query("INSERT INTO posts_meta (id, post_id, meta_title, meta_description, og_title, og_description, og_image, twitter_title, twitter_description, twitter_image, email_subject, feature_image_alt, feature_image_caption) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")
            .bind(ids::new_id())
            .bind(&id)
            .bind(&new.meta_title)
            .bind(&new.meta_description)
            .bind(&new.og_title)
            .bind(&new.og_description)
            .bind(&new.og_image)
            .bind(&new.twitter_title)
            .bind(&new.twitter_description)
            .bind(&new.twitter_image)
            .bind(&new.email_subject)
            .bind(&new.feature_image_alt)
            .bind(&new.feature_image_caption)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }

    let mut author_ids = new.author_ids.clone();
    if author_ids.is_empty() {
        author_ids.push(author_id.to_string());
    }
    for (i, aid) in author_ids.iter().enumerate() {
        sqlx::query("INSERT INTO posts_authors (id, post_id, author_id, sort_order) VALUES (?, ?, ?, ?)")
            .bind(ids::new_id())
            .bind(&id)
            .bind(aid)
            .bind(i as i64)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }

    for (i, tid) in new.tag_ids.iter().enumerate() {
        sqlx::query("INSERT INTO posts_tags (id, post_id, tag_id, sort_order) VALUES (?, ?, ?, ?)")
            .bind(ids::new_id())
            .bind(&id)
            .bind(tid)
            .bind(i as i64)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }

    for (order, tier) in new.tier_ids.iter().collect::<BTreeSet<_>>().into_iter().enumerate() {
        sqlx::query("INSERT INTO posts_products (id, post_id, product_id, sort_order) VALUES (?, ?, ?, ?)")
            .bind(ids::new_id())
            .bind(&id)
            .bind(tier)
            .bind(order as i64)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }
    tx.commit().await.map_err(dberr)?;
    find_by_id(pool, &id).await?.ok_or_else(|| VuuutError::Internal("post vanished after insert".into()))
}

/// Editable fields (None = unchanged).
#[derive(Debug, Default, Clone)]
pub struct PostChanges {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub lexical: Option<String>,
    pub markdown: Option<String>,
    pub html: Option<String>,
    pub plaintext: Option<String>,
    pub custom_excerpt: Option<String>,
    pub feature_image: Option<String>,
    pub featured: Option<bool>,
    pub status: Option<String>,
    pub visibility: Option<String>,
    pub published_at: Option<String>,
    pub codeinjection_head: Option<String>,
    pub codeinjection_foot: Option<String>,
    pub custom_template: Option<String>,
    pub canonical_url: Option<String>,
    pub show_title_and_feature_image: Option<bool>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub og_title: Option<String>,
    pub og_description: Option<String>,
    pub og_image: Option<String>,
    pub twitter_title: Option<String>,
    pub twitter_description: Option<String>,
    pub twitter_image: Option<String>,
    pub email_subject: Option<String>,
    pub feature_image_alt: Option<String>,
    pub feature_image_caption: Option<String>,
    pub reading_time: Option<i64>,
    pub tag_ids: Option<Vec<String>>,
    pub tier_ids: Option<Vec<String>>,
    pub author_ids: Option<Vec<String>>,
    /// Fields the caller is editing: a key listed here is written even when
    /// its value is `None`, which is how a settings field gets *cleared*.
    /// Everything else keeps the value already in the row, so a partial
    /// update cannot blank a column it never offered.
    pub clearing: Vec<&'static str>,
    /// The language this entry is written in. `Some("")` clears it back to
    /// the site default, which is stored as NULL.
    pub locale: Option<String>,
    /// Whether somebody asked for this save, as opposed to it being one of
    /// the editor's autosaves — Ghost's `forceRevision`.
    ///
    /// Decides whether a changed draft earns a place in the history now or
    /// waits for the ten-minute interval; see
    /// [`vuuut_core::revisions::should_generate`]. Defaults to `false`, which
    /// is the conservative end: a caller that does not say is treated as a
    /// background save and so cannot fill the history on its own.
    pub explicit_save: bool,
    /// Who is making this edit, for the revision this update snapshots.
    ///
    /// Not part of the post: it is written to `post_revisions.author_id` and
    /// nowhere else, which is what lets Post history say *who* changed
    /// something rather than only when. `None` for an edit with no human
    /// behind it — the scheduler publishing a post on its date — and the
    /// history shows those as the system.
    pub editor_id: Option<String>,
    /// Tools → Custom fields: the post's whole values object, already merged
    /// and checked by the caller. `None` leaves the column as it is.
    pub custom_fields: Option<String>,
}

/// How many revisions this post has, and when the newest was taken.
///
/// Both in one round trip, because [`update`] needs both on every save and
/// this sits on the editor's autosave path.
async fn revision_state(pool: &Db, post_id: &str) -> (i64, Option<i64>) {
    sqlx::query_as::<_, (i64, Option<i64>)>("SELECT COUNT(*), MAX(created_at_ts) FROM post_revisions WHERE post_id = ?")
        .bind(post_id)
        .fetch_one(pool)
        .await
        .unwrap_or((0, None))
}

/// Drop everything past Ghost's [`vuuut_core::revisions::MAX_REVISIONS`],
/// oldest first.
///
/// Expressed as "delete the ones not in the newest 25" rather than
/// "delete where rank > 25": no window functions, which keeps it identical on
/// SQLite and MySQL. The subquery is materialised by the `LIMIT`, which is
/// also what makes MySQL accept a `DELETE` whose subquery names the table it
/// is deleting from.
async fn prune_revisions(tx: &mut sqlx::Transaction<'_, sqlx::Any>, post_id: &str) -> Result<()> {
    sqlx::query(
        "DELETE FROM post_revisions WHERE post_id = ? AND id NOT IN \
         (SELECT id FROM (SELECT id FROM post_revisions WHERE post_id = ? \
           ORDER BY created_at_ts DESC, id DESC LIMIT ?) AS keep)",
    )
    .bind(post_id)
    .bind(post_id)
    .bind(vuuut_core::revisions::MAX_REVISIONS)
    .execute(&mut **tx)
    .await
    .map_err(dberr)?;
    Ok(())
}

pub async fn update(pool: &Db, id: &str, changes: &PostChanges) -> Result<Post> {
    crate::content::touch();
    let existing = find_by_id(pool, id)
        .await?
        .ok_or(vuuut_core::VuuutError::NotFoundError { message: "not found".into(), context: None })?;

    let now = dates::now_db();
    let title = changes.title.clone().unwrap_or_else(|| existing.title.clone().unwrap_or_default());
    let slug_ = match &changes.slug {
        Some(s) if !s.trim().is_empty() && s != &existing.slug.clone().unwrap_or_default() => {
            let s2 = slug::for_url(s);
            if slug_exists(pool, &s2, &existing.post_type, Some(id)).await? {
                generate_unique_slug(pool, &s2, &existing.post_type, Some(id)).await?
            } else {
                s2
            }
        }
        _ => existing.slug.clone().unwrap_or_default(),
    };
    let status = changes.status.clone().unwrap_or_else(|| existing.status.clone());
    let published_at = if status == "published" && existing.published_at.is_none() {
        Some(changes.published_at.clone().unwrap_or_else(|| now.clone()))
    } else if let Some(pa) = &changes.published_at {
        Some(pa.clone())
    } else {
        existing.published_at.clone()
    };

    // `None` normally means "leave it alone", but a field the caller named in
    // `clearing` is one it is editing, so an empty value there is an erasure.
    let pick = |new: &Option<String>, old: &Option<String>, field: &str| -> Option<String> {
        match new {
            Some(v) => Some(v.clone()),
            None if changes.clearing.contains(&field) => None,
            None => old.clone(),
        }
    };

    let visibility = changes.visibility.as_deref().unwrap_or(&existing.visibility);
    let tiers = changes.tier_ids.as_ref().unwrap_or(&existing.tier_ids);
    super::tiers::validate_post_tiers(pool, visibility, tiers).await?;
    if visibility == "tiers" && tiers.is_empty() && status != "draft" {
        return Err(VuuutError::ValidationError {
            message: "Choose at least one paid tier before publishing.".into(),
            context: Some("tiers".into()),
        });
    }
    // Whether this save earns a place in the post's history, and why. Ghost's
    // rule, in `vuuut_core::revisions` — the editor autosaves three seconds
    // after typing stops, and snapshotting every one of those is what made
    // this table grow without bound.
    //
    // The four fields compared are the four Ghost compares: the body, the
    // title, the feature image and the excerpt. They are read against
    // `existing`, which in Vuuut's convention is exactly what the
    // snapshot below would hold — so "nothing changed" means "the version we
    // would keep is the one we already have".
    let next_lexical = pick(&changes.lexical, &existing.lexical, "lexical");
    let next_feature_image = pick(&changes.feature_image, &existing.feature_image, "feature_image");
    let next_excerpt = pick(&changes.custom_excerpt, &existing.custom_excerpt, "custom_excerpt");
    let content_changed = next_lexical != existing.lexical
        || Some(title.clone()) != existing.title
        || next_feature_image != existing.feature_image
        || next_excerpt != existing.custom_excerpt;
    let (revision_count, last_revision_ms) = revision_state(pool, id).await;
    let reason = vuuut_core::revisions::should_generate(
        &vuuut_core::revisions::Save {
            content_changed,
            has_revisions: revision_count > 0,
            last_revision_ms,
            // Ghost reads these off the status transition, not off a flag.
            unpublishing: existing.status == "published" && status == "draft",
            publishing: existing.status != "published" && status == "published",
            explicit: changes.explicit_save,
        },
        chrono::Utc::now().timestamp_millis(),
    );

    // Read before the transaction opens, never inside it. `snapshot` takes a
    // connection of its own, and a pool sized for one — which is what a
    // SQLite test database is — would then be waiting on the connection the
    // transaction is already holding. That deadlock is a `pool timed out`
    // error on every single save, so it is not a subtle one.
    let snapshot_json = match reason {
        Some(_) => {
            let snapshot = super::publishing::snapshot(pool, existing.clone()).await?;
            Some(serde_json::to_string(&snapshot).map_err(|e| VuuutError::Internal(e.to_string()))?)
        }
        None => None,
    };

    let mut tx = pool.begin().await.map_err(dberr)?;
    if let (Some(reason), Some(snapshot_json)) = (reason, snapshot_json) {
        sqlx::query("INSERT INTO post_revisions (id,post_id,lexical,created_at_ts,created_at,author_id,reason,feature_image,feature_image_caption,snapshot) VALUES (?,?,?,?,?,?,?,?,?,?)")
            .bind(ids::new_id()).bind(id).bind(&existing.lexical).bind(chrono::Utc::now().timestamp_millis())
            .bind(&now).bind(changes.editor_id.as_deref()).bind(reason.as_str())
            .bind(&existing.feature_image).bind(existing.meta.as_ref().and_then(|m|m.feature_image_caption.as_ref()))
            .bind(snapshot_json).execute(&mut *tx).await.map_err(dberr)?;
        prune_revisions(&mut tx, id).await?;
    }
    sqlx::query("UPDATE posts SET title = ?, slug = ?, lexical = ?, markdown = ?, html = ?, plaintext = ?, custom_excerpt = ?, feature_image = ?, featured = ?, status = ?, visibility = ?, locale = ?, published_at = ?, codeinjection_head = ?, codeinjection_foot = ?, custom_template = ?, canonical_url = ?, show_title_and_feature_image = ?, reading_time = ?, custom_fields = COALESCE(?, custom_fields), updated_at = ? WHERE id = ?")
        .bind(&title)
        .bind(&slug_)
        .bind(stored(&pick(&changes.lexical, &existing.lexical, "lexical")))
        .bind(stored(&pick(&changes.markdown, &existing.markdown, "markdown")))
        .bind(stored_html(&pick(&changes.html, &existing.html, "html")))
        .bind(pick(&changes.plaintext, &existing.plaintext, "plaintext"))
        .bind(pick(&changes.custom_excerpt, &existing.custom_excerpt, "custom_excerpt"))
        .bind(stored(&pick(&changes.feature_image, &existing.feature_image, "feature_image")))
        .bind(changes.featured.unwrap_or(existing.featured))
        .bind(&status)
        .bind(changes.visibility.clone().unwrap_or_else(|| existing.visibility.clone()))
        // An empty string is "the site default", which is stored as NULL —
        // the migration never backfills it, so this is the one spelling that
        // survives a later change of publication language.
        .bind(match changes.locale.as_deref() {
            Some("") => None,
            Some(code) => Some(code.to_string()),
            None => existing.locale.clone(),
        })
        .bind(&published_at)
        .bind(pick(&changes.codeinjection_head, &existing.codeinjection_head, "codeinjection_head"))
        .bind(pick(&changes.codeinjection_foot, &existing.codeinjection_foot, "codeinjection_foot"))
        .bind(pick(&changes.custom_template, &existing.custom_template, "custom_template"))
        .bind(pick(&changes.canonical_url, &existing.canonical_url, "canonical_url"))
        .bind(changes.show_title_and_feature_image.unwrap_or(existing.show_title_and_feature_image))
        .bind(changes.reading_time.unwrap_or(existing.reading_time))
        .bind(&changes.custom_fields)
        .bind(&now)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;

    let old_meta = existing.meta.clone().unwrap_or_default();
    let meta_fields: [(&str, Option<String>, Option<String>); 9] = [
        ("meta_title", changes.meta_title.clone(), old_meta.meta_title.clone()),
        ("meta_description", changes.meta_description.clone(), old_meta.meta_description.clone()),
        ("og_title", changes.og_title.clone(), old_meta.og_title.clone()),
        ("og_description", changes.og_description.clone(), old_meta.og_description.clone()),
        ("og_image", changes.og_image.clone(), old_meta.og_image.clone()),
        ("twitter_title", changes.twitter_title.clone(), old_meta.twitter_title.clone()),
        ("twitter_description", changes.twitter_description.clone(), old_meta.twitter_description.clone()),
        ("twitter_image", changes.twitter_image.clone(), old_meta.twitter_image.clone()),
        ("email_subject", changes.email_subject.clone(), old_meta.email_subject.clone()),
    ];
    let touches_meta = meta_fields.iter().any(|(field, new, _)| new.is_some() || changes.clearing.contains(field))
        || changes.feature_image_alt.is_some()
        || changes.feature_image_caption.is_some()
        || changes.clearing.contains(&"feature_image_alt")
        || changes.clearing.contains(&"feature_image_caption");

    if touches_meta {
        let resolved: Vec<Option<String>> = meta_fields.iter().map(|(field, new, old)| pick(new, old, field)).collect();
        sqlx::query(
            crate::dialect::sql("INSERT INTO posts_meta (id, post_id, meta_title, meta_description, og_title, og_description, og_image, twitter_title, twitter_description, twitter_image, email_subject, feature_image_alt, feature_image_caption) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(post_id) DO UPDATE SET meta_title = excluded.meta_title, meta_description = excluded.meta_description, og_title = excluded.og_title, og_description = excluded.og_description, og_image = excluded.og_image, twitter_title = excluded.twitter_title, twitter_description = excluded.twitter_description, twitter_image = excluded.twitter_image, email_subject = excluded.email_subject, feature_image_alt = excluded.feature_image_alt, feature_image_caption = excluded.feature_image_caption"),
        )
        .bind(ids::new_id())
        .bind(id)
        .bind(&resolved[0])
        .bind(&resolved[1])
        .bind(&resolved[2])
        .bind(&resolved[3])
        .bind(&resolved[4])
        .bind(&resolved[5])
        .bind(&resolved[6])
        .bind(&resolved[7])
        .bind(&resolved[8])
        .bind(pick(&changes.feature_image_alt, &old_meta.feature_image_alt, "feature_image_alt"))
        .bind(pick(&changes.feature_image_caption, &old_meta.feature_image_caption, "feature_image_caption"))
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;
    }

    if let Some(tag_ids) = &changes.tag_ids {
        sqlx::query("DELETE FROM posts_tags WHERE post_id = ?").bind(id).execute(&mut *tx).await.map_err(dberr)?;
        for (i, tid) in tag_ids.iter().enumerate() {
            sqlx::query("INSERT INTO posts_tags (id, post_id, tag_id, sort_order) VALUES (?, ?, ?, ?)")
                .bind(ids::new_id())
                .bind(id)
                .bind(tid)
                .bind(i as i64)
                .execute(&mut *tx)
                .await
                .map_err(dberr)?;
        }
    }
    if let Some(author_ids) = &changes.author_ids {
        sqlx::query("DELETE FROM posts_authors WHERE post_id = ?").bind(id).execute(&mut *tx).await.map_err(dberr)?;
        for (i, aid) in author_ids.iter().enumerate() {
            sqlx::query("INSERT INTO posts_authors (id, post_id, author_id, sort_order) VALUES (?, ?, ?, ?)")
                .bind(ids::new_id())
                .bind(id)
                .bind(aid)
                .bind(i as i64)
                .execute(&mut *tx)
                .await
                .map_err(dberr)?;
        }
    }

    if let Some(tiers) = &changes.tier_ids {
        sqlx::query("DELETE FROM posts_products WHERE post_id = ?").bind(id).execute(&mut *tx).await.map_err(dberr)?;
        for (order, tier) in tiers.iter().collect::<BTreeSet<_>>().into_iter().enumerate() {
            sqlx::query("INSERT INTO posts_products (id, post_id, product_id, sort_order) VALUES (?, ?, ?, ?)")
                .bind(ids::new_id())
                .bind(id)
                .bind(tier)
                .bind(order as i64)
                .execute(&mut *tx)
                .await
                .map_err(dberr)?;
        }
    }
    tx.commit().await.map_err(dberr)?;
    find_by_id(pool, id).await?.ok_or_else(|| VuuutError::Internal("post vanished after update".into()))
}

// ---------------------------------------------------------------------------
// scheduling
// ---------------------------------------------------------------------------

/// What should happen to a post when its scheduled time arrives.
///
/// A scheduled post is written now and delivered later, so the decision the
/// author made at writing time has to be stored rather than acted on. Ghost
/// keeps the same two facts in the same two columns: `email_recipient_filter`
/// on the post, and `email_only` on its meta row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Delivery {
    /// Email it to the newsletter's subscribers. The post's own visibility
    /// still decides which of them, at send time.
    pub email: bool,
    /// Deliver it to subscribers without listing it on the site — Ghost's
    /// `sent` status.
    pub email_only: bool,
}

impl Delivery {
    /// How it is stored on the post row. `all` is Ghost's filter for "every
    /// subscriber the post's visibility allows".
    fn filter(self) -> Option<&'static str> {
        self.email.then_some("all")
    }

    /// The status the post takes when it goes out.
    pub fn status(self) -> &'static str {
        if self.email_only {
            "sent"
        } else {
            "published"
        }
    }
}

/// Record what a scheduled post should do when its time comes.
pub async fn set_delivery(pool: &Db, post_id: &str, delivery: Delivery) -> Result<()> {
    crate::content::touch();
    sqlx::query("UPDATE posts SET email_recipient_filter = ? WHERE id = ?")
        .bind(delivery.filter())
        .bind(post_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    // `post_id` is unique, so this is an upsert: a post whose meta row does
    // not exist yet is the common case for one scheduled straight away.
    sqlx::query(crate::dialect::sql(
        "INSERT INTO posts_meta (id, post_id, email_only) VALUES (?, ?, ?) \
         ON CONFLICT(post_id) DO UPDATE SET email_only = excluded.email_only",
    ))
    .bind(ids::new_id())
    .bind(post_id)
    .bind(delivery.email_only)
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(())
}

/// What one post is set to do, so the editor can show the choice it is
/// holding rather than offering a fresh one and quietly dropping it.
pub async fn delivery(pool: &Db, post_id: &str) -> Delivery {
    // Booleans are 0/1 integers; `Any` does not decode one as a `bool`.
    let row: Option<(Option<crate::types::Text>, Option<i64>)> = sqlx::query_as(
        "SELECT p.email_recipient_filter, m.email_only FROM posts p \
         LEFT JOIN posts_meta m ON m.post_id = p.id WHERE p.id = ?",
    )
    .bind(post_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();
    match row {
        Some((filter, email_only)) => Delivery {
            // MEDIUMTEXT on MySQL, read through `Text`.
            email: filter.map(|t| t.0).is_some_and(|f| !f.is_empty() && f != "none"),
            email_only: email_only.unwrap_or(0) != 0,
        },
        None => Delivery::default(),
    }
}

/// A scheduled post whose time has come.
#[derive(Debug, Clone)]
pub struct DuePost {
    pub id: String,
    pub delivery: Delivery,
}

/// Scheduled posts due at or before `now`, oldest first.
///
/// "At or before" rather than "since the last check" on purpose: anything
/// whose moment passed while the server was down is picked up by the first
/// run after it starts, which is the behaviour an author expects from a date
/// they set days ago.
pub async fn due_scheduled(pool: &Db, now: &str) -> Result<Vec<DuePost>> {
    // Booleans are 0/1 integers; `Any` does not decode one as a `bool`.
    let rows: Vec<(String, Option<crate::types::Text>, Option<i64>)> = sqlx::query_as(
        "SELECT p.id, p.email_recipient_filter, m.email_only \
         FROM posts p LEFT JOIN posts_meta m ON m.post_id = p.id \
         WHERE p.status = 'scheduled' AND p.published_at IS NOT NULL AND p.published_at <= ? \
         ORDER BY p.published_at",
    )
    .bind(now)
    .fetch_all(pool)
    .await
    .map_err(dberr)?;

    Ok(rows
        .into_iter()
        .map(|(id, filter, email_only)| (id, filter.map(|t| t.0), email_only))
        .map(|(id, filter, email_only)| DuePost {
            id,
            delivery: Delivery {
                // Any filter at all means "email this"; Ghost writes `none`
                // for a post that is not going out, and so do we.
                email: filter.is_some_and(|f| !f.is_empty() && f != "none"),
                email_only: email_only.unwrap_or(0) != 0,
            },
        })
        .collect())
}

pub async fn destroy(pool: &Db, id: &str) -> Result<()> {
    crate::content::touch();
    let res = sqlx::query("DELETE FROM posts WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    if res.rows_affected() == 0 {
        return Err(vuuut_core::VuuutError::NotFoundError { message: "not found".into(), context: None });
    }
    Ok(())
}

/// All published posts (posts + pages) for sitemap/RSS/url registries.
pub async fn all_published(pool: &Db) -> Result<Vec<Post>> {
    let rows = sqlx::query_as::<_, PostRow>(&format!(
        "SELECT {POST_COLS} FROM posts WHERE status = 'published' ORDER BY published_at DESC"
    ))
    .fetch_all(pool)
    .await
    .map_err(dberr)?;
    Ok(rows.into_iter().map(Into::into).collect())
}

#[cfg(test)]
mod admin_list_tests {
    use super::*;

    /// Returns the `TestDb` with the pool, so a MySQL fixture's database
    /// lives as long as the test using it — see `transfer::tests::fixture`.
    async fn fixture() -> (crate::pool::TestDb, Db) {
        let test_db = crate::pool::connect_test().await.unwrap();
        let pool = test_db.pool();
        for (id, name) in [("alex", "Writer Alpha"), ("other", "Other Writer")] {
            sqlx::query(crate::dialect::sql(
                "INSERT INTO users(id,name,slug,email,password,created_at) VALUES(?,?,?,?,?,datetime('now'))",
            ))
            .bind(id)
            .bind(name)
            .bind(id)
            .bind(format!("{id}@example.test"))
            .bind("unused")
            .execute(&pool)
            .await
            .unwrap();
        }
        sqlx::query(crate::dialect::sql(
            "INSERT INTO tags(id,name,slug,created_at) VALUES('news','News','news',datetime('now'))",
        ))
        .execute(&pool)
        .await
        .unwrap();
        for index in 0..170 {
            let id = format!("p{index:03}");
            let date = format!("2026-01-01 00:{:02}:{:02}", index / 60, index % 60);
            sqlx::query("INSERT INTO posts(id,uuid,title,slug,type,status,created_at,updated_at,published_at,plaintext,custom_excerpt) VALUES(?,?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&id).bind(if index == 0 { "Archive needle".into() } else { format!("Entry {index:03}") })
                .bind(&id).bind(if index < 135 { "post" } else { "page" })
                .bind(if index % 3 == 0 { "draft" } else { "published" })
                .bind(&date).bind(&date).bind(&date).bind("Ordinary body")
                .bind(if index == 5 { "100% ready_under_score" } else { "An excerpt" })
                .execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO posts_authors(id,post_id,author_id) VALUES(?,?,?)")
                .bind(format!("a{index}"))
                .bind(&id)
                .bind(if index % 50 == 0 { "alex" } else { "other" })
                .execute(&pool)
                .await
                .unwrap();
            if index == 0 || index == 134 {
                sqlx::query("INSERT INTO posts_tags(id,post_id,tag_id) VALUES(?,?,'news')")
                    .bind(format!("t{index}"))
                    .bind(&id)
                    .execute(&pool)
                    .await
                    .unwrap();
            }
        }
        for i in 0..5 {
            sqlx::query(crate::dialect::sql(
                "INSERT INTO page_views(id,path,viewer,created_at) VALUES(?,'/p001/',?,datetime('now'))",
            ))
            .bind(format!("v{i}"))
            .bind(format!("viewer{i}"))
            .execute(&pool)
            .await
            .unwrap();
        }
        (test_db, pool)
    }

    fn query() -> AdminBrowsePosts {
        AdminBrowsePosts { post_type: "post".into(), sort: "newest".into(), limit: 25, page: 1, ..Default::default() }
    }

    #[tokio::test]
    async fn popular_is_the_most_read_lately_then_featured_then_newest() {
        let (_test_db, pool) = fixture().await;
        // p004 was read a lot, but long ago; p007 is featured and unread.
        for i in 0..9 {
            sqlx::query("INSERT INTO page_views(id,path,viewer,created_at) VALUES(?,'/p004/',?,'2020-01-01 00:00:00')")
                .bind(format!("old{i}"))
                .bind(format!("viewer{i}"))
                .execute(&pool)
                .await
                .unwrap();
        }
        sqlx::query(crate::dialect::sql(
            "INSERT INTO page_views(id,path,viewer,created_at) VALUES('one','/p002/','viewer',datetime('now'))",
        ))
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query("UPDATE posts SET featured = 1 WHERE id = 'p007'").execute(&pool).await.unwrap();
        let q = BrowsePosts {
            filter: Some(vuuut_nql::parse("id:-p010").unwrap()),
            order: Some("popular".into()),
            limit: 4,
            page: 1,
            post_type: Some("post".into()),
            public: true,
            include_authors: false,
            include_tags: false,
            locale: None,
            default_locale: None,
        };
        let listing = browse(&pool, &q).await.unwrap();
        let ids: Vec<&str> = listing.posts.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids[..3], ["p001", "p002", "p007"], "{ids:?}");
        assert_eq!(listing.total, 89, "the count does not change with the order");
    }

    #[tokio::test]
    async fn pagination_reaches_every_record_and_clamps_stale_page_numbers() {
        let (_test_db, pool) = fixture().await;
        let mut ids = BTreeSet::new();
        for page in 1..=6 {
            let result = browse_admin(&pool, &AdminBrowsePosts { page, ..query() }).await.unwrap();
            assert_eq!(result.listing.total, 135);
            assert_eq!(result.counts.get("draft"), Some(&45));
            assert_eq!(result.counts.get("published"), Some(&90));
            for post in result.listing.posts {
                assert!(ids.insert(post.id));
            }
        }
        assert_eq!(ids.len(), 135);
        let last = browse_admin(&pool, &AdminBrowsePosts { page: i64::MAX, ..query() }).await.unwrap();
        assert_eq!(last.listing.page, 6);
        assert_eq!(last.listing.posts.len(), 10);
        let first = browse_admin(&pool, &AdminBrowsePosts { page: -8, ..query() }).await.unwrap();
        assert_eq!(first.listing.page, 1);
        let pages = browse_admin(&pool, &AdminBrowsePosts { post_type: "page".into(), ..query() }).await.unwrap();
        assert_eq!(pages.listing.total, 35);
        assert!(pages.listing.posts.iter().all(|post| post.post_type == "page"));
    }

    #[tokio::test]
    async fn search_covers_old_titles_authors_excerpts_and_literal_wildcards() {
        let (_test_db, pool) = fixture().await;
        for (search, expected) in
            [("needle", 1), ("Writer Alpha", 3), ("100% ready", 1), ("%", 1), ("_", 1), ("' OR 1=1 --", 0)]
        {
            let result = browse_admin(&pool, &AdminBrowsePosts { search: search.into(), ..query() }).await.unwrap();
            assert_eq!(result.listing.total, expected, "search {search}");
        }
        let found = browse_admin(&pool, &AdminBrowsePosts { search: "needle".into(), ..query() }).await.unwrap();
        assert_eq!(found.listing.posts[0].id, "p000");
    }

    #[tokio::test]
    async fn status_tags_and_author_access_are_applied_before_pagination() {
        let (_test_db, pool) = fixture().await;
        let tagged = browse_admin(
            &pool,
            &AdminBrowsePosts {
                filter: Some(vuuut_nql::parse("tag:news").unwrap()),
                status: Some("draft".into()),
                ..query()
            },
        )
        .await
        .unwrap();
        assert_eq!(tagged.listing.total, 1);
        assert_eq!(tagged.listing.posts[0].id, "p000");
        assert_eq!(tagged.counts.get("published"), Some(&1));
        let own =
            browse_admin(&pool, &AdminBrowsePosts { author_id: Some("alex".into()), limit: 1, page: 3, ..query() })
                .await
                .unwrap();
        assert_eq!(own.listing.total, 3);
        assert_eq!(own.listing.posts[0].id, "p000");
        let empty = browse_admin(
            &pool,
            &AdminBrowsePosts { filter: Some(vuuut_nql::parse("tag:missing").unwrap()), page: 8, ..query() },
        )
        .await
        .unwrap();
        assert_eq!(empty.listing.total, 0);
        assert_eq!(empty.listing.page, 1);
    }

    #[tokio::test]
    async fn each_sort_ranks_the_entire_collection_before_limiting() {
        let (_test_db, pool) = fixture().await;
        for (sort, expected) in [("newest", "p134"), ("oldest", "p000"), ("title", "p000"), ("views", "p001")] {
            let result =
                browse_admin(&pool, &AdminBrowsePosts { sort: sort.into(), limit: 1, ..query() }).await.unwrap();
            assert_eq!(result.listing.posts[0].id, expected, "sort {sort}");
        }
    }
}

#[cfg(test)]
mod relation_tests {
    use super::*;

    /// More posts than one question takes, each with tags in an order that is
    /// neither that of their ids nor of their names.
    #[tokio::test]
    async fn every_post_gets_its_own_tags_and_details() {
        let test_db = crate::pool::connect_test().await.unwrap();
        let db = test_db.pool();
        crate::seed::seed_if_empty(&db).await.unwrap();
        let owner =
            crate::repos::users::setup_owner(&db, "Owner", "owner@example.test", "a-good-password").await.unwrap();
        let (mut posts, mut links, mut authors, mut metas) = (vec![], vec![], vec![], vec![]);
        for n in 0..620 {
            let id = format!("post-{n:04}");
            posts.push(serde_json::json!({"id": id, "slug": id, "title": id, "type": "post", "status": "published", "published_at": "2026-01-01 00:00:00"}));
            for (sort, tag) in [format!("tag-{}", n % 3), "tag-shared".to_string()].into_iter().rev().enumerate() {
                links.push(serde_json::json!({"id": format!("l{n:04}{sort}"), "post_id": id, "tag_id": tag, "sort_order": sort}));
            }
            authors.push(
                serde_json::json!({"id": format!("a{n:04}"), "post_id": id, "author_id": owner.id, "sort_order": 0}),
            );
            metas
                .push(serde_json::json!({"id": format!("m{n:04}"), "post_id": id, "meta_title": format!("Title {n}")}));
        }
        let tag = |id: &str| serde_json::json!({"id": id, "slug": id, "name": id, "visibility": "public"});
        let data = serde_json::json!({
            "tags": [tag("tag-0"), tag("tag-1"), tag("tag-2"), tag("tag-shared")],
            "posts": posts, "posts_tags": links, "posts_authors": authors, "posts_meta": metas,
        });
        crate::transfer::import(&db, &data, &owner.id).await.unwrap();

        let ids: Vec<(String,)> =
            sqlx::query_as("SELECT id FROM posts WHERE slug LIKE 'post-0%'").fetch_all(&db).await.unwrap();
        assert_eq!(ids.len(), 620);
        let ids: BTreeSet<&str> = ids.iter().map(|(id,)| id.as_str()).collect();
        let tags_of = |rows: Vec<(String, String)>| {
            let mut of: std::collections::HashMap<String, Vec<String>> = Default::default();
            rows.into_iter().for_each(|(post, tag)| of.entry(post).or_default().push(tag));
            of
        };
        let ask = "SELECT post_id, tag_id FROM posts_tags";
        let all = tags_of(of_posts(&db, &ids, ask, "ORDER BY sort_order, id").await.unwrap());
        assert_eq!(all.len(), 620);
        for (post, tags) in &all {
            let n: usize = post.strip_prefix("post-").unwrap().parse().unwrap();
            assert_eq!(tags, &["tag-shared".to_string(), format!("tag-{}", n % 3)], "{post}");
        }

        let one = find_by_slug(&db, "post-0457", "post", true).await.unwrap().unwrap();
        let rel = load_relations(&db, std::slice::from_ref(&one)).await.unwrap();
        assert_eq!(rel.post_tags, [("post-0457".into(), "tag-shared".into()), ("post-0457".into(), "tag-1".into())]);
        assert_eq!(rel.post_authors, [("post-0457".to_string(), owner.id.clone())]);
        assert_eq!((rel.tags.len(), rel.authors.len(), rel.meta.len()), (2, 1, 1), "nothing of another post");
    }
}
