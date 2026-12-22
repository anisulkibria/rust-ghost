//! Content API (`/vuuut/api/content/*`) — public reads with `?key=` auth.
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::Arc;
use vuuut_db::repos;
use vuuut_routing::RouterTree;

use crate::state::AppState;

/// The public Content API.
///
/// Takes the state so the brute-force layer below can reach the database:
/// `from_fn_with_state` needs it at construction time, and the alternative
/// was threading an address extractor through every one of these handlers.
pub fn content_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/posts/", get(browse_posts))
        .route("/posts", get(browse_posts))
        .route("/posts/slug/{slug}", get(read_post_by_slug))
        .route("/posts/slug/{slug}/", get(read_post_by_slug))
        .route("/posts/{id}", get(read_post_by_id))
        .route("/posts/{id}/", get(read_post_by_id))
        .route("/pages/", get(browse_pages))
        .route("/pages", get(browse_pages))
        .route("/pages/slug/{slug}", get(read_page_by_slug))
        .route("/pages/slug/{slug}/", get(read_page_by_slug))
        .route("/pages/{id}", get(read_page_by_id))
        .route("/pages/{id}/", get(read_page_by_id))
        .route("/tags/", get(browse_tags))
        .route("/tags", get(browse_tags))
        .route("/tags/slug/{slug}", get(read_tag_by_slug))
        .route("/tags/slug/{slug}/", get(read_tag_by_slug))
        .route("/tags/{id}", get(read_tag_by_id))
        .route("/tags/{id}/", get(read_tag_by_id))
        .route("/authors/", get(browse_authors))
        .route("/authors", get(browse_authors))
        .route("/authors/slug/{slug}", get(read_author_by_slug))
        .route("/authors/slug/{slug}/", get(read_author_by_slug))
        .route("/authors/{id}", get(read_author_by_id))
        .route("/authors/{id}/", get(read_author_by_id))
        .route("/settings/", get(read_settings))
        .route("/settings", get(read_settings))
        .route("/tiers/", get(browse_tiers))
        .route("/tiers", get(browse_tiers))
        .route("/newsletters/", get(browse_newsletters))
        .route("/newsletters", get(browse_newsletters))
        // Portal reads an offer and the recommendation list through the
        // Content API, not `/members/api` — `#/portal/offers/{id}` (where an
        // offer share link lands) and `#/portal/recommendations` both 404
        // without these. Registered with and without the trailing slash
        // because Portal builds the URL by concatenation.
        .route("/offers/{id}/", get(read_offer))
        .route("/offers/{id}", get(read_offer))
        .route("/recommendations/", get(browse_recommendations))
        .route("/recommendations", get(browse_recommendations))
        // Sodo Search's index feeds. It requests these without a trailing
        // slash tolerance of its own, so register both spellings.
        .route("/search-index/posts/", get(search_index_posts))
        .route("/search-index/posts", get(search_index_posts))
        .route("/search-index/authors/", get(search_index_authors))
        .route("/search-index/authors", get(search_index_authors))
        .route("/search-index/tags/", get(search_index_tags))
        .route("/search-index/tags", get(search_index_tags))
        .layer(axum::middleware::from_fn(crate::api_headers))
        .layer(axum::middleware::from_fn_with_state(state, content_key_brute))
        .layer(
            tower_http::cors::CorsLayer::new()
                .allow_origin(tower_http::cors::Any)
                .allow_methods([axum::http::Method::GET, axum::http::Method::HEAD, axum::http::Method::OPTIONS])
                .allow_headers(tower_http::cors::Any)
                .expose_headers([axum::http::HeaderName::from_static("content-version")])
                .max_age(std::time::Duration::from_secs(86_400)),
        )
}

// ---------------------------------------------------------------------------
// auth
// ---------------------------------------------------------------------------

/// Rate-limit rejected Content API keys, per caller address.
///
/// Matches upstream's `brute.contentApiKey`: the budget is generous (99
/// free tries an hour) because this is a public, cacheable API that a busy
/// site hits constantly, and it only counts **rejected** requests — the block
/// is reset whenever a request comes back under 400. Without that reset an
/// ordinary high-traffic site would lock itself out of its own front end.
///
/// A layer rather than a check inside [`authenticate`] so it covers every
/// route on this router, including ones added later.
async fn content_key_brute(
    axum::extract::State(state): axum::extract::State<AppState>,
    crate::brute::ClientAddr(peer): crate::brute::ClientAddr,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let ip = crate::brute::client_ip_for(&state, request.headers(), peer);
    let key = format!("content_api_key:{ip}");
    // Read-only on the way in, and charged only for a rejected request. This
    // API is public and cacheable and a busy front end hits it constantly, so
    // the successful path must not write to the database at all.
    let had_record = match crate::brute::peek(&state.db, &key, &crate::brute::CONTENT_API_KEY).await {
        Ok(had_record) => had_record,
        Err(blocked) => {
            let body = json!({ "errors": [{
                "message": blocked.message(),
                "errorType": "TooManyRequestsError",
            }]});
            let mut response = (StatusCode::TOO_MANY_REQUESTS, axum::Json(body)).into_response();
            if let Ok(value) = blocked.retry_after_secs().to_string().parse() {
                response.headers_mut().insert(header::RETRY_AFTER, value);
            }
            return response;
        }
    };
    let response = next.run(request).await;
    if response.status().as_u16() >= 400 {
        crate::brute::record_failure(&state.db, &key, &crate::brute::CONTENT_API_KEY).await;
    } else if had_record {
        // Upstream clears the block on an authorized request, so only
        // rejected ones accumulate — otherwise a site that mistyped its key
        // once would creep towards the cap over a day of normal traffic.
        // Skipped entirely when there was nothing to clear.
        crate::brute::reset(&state.db, &key).await;
    }
    response
}

/// Content API auth: a publishable `?key=<secret>` of a content-type key.
async fn authenticate(state: &AppState, params: &HashMap<String, String>) -> Result<(), Response> {
    if let Some(key) = params.get("key") {
        match repos::api_keys::find_by_secret(&state.db, key).await {
            Ok(Some(k)) if k.key_type == "content" => Ok(()),
            _ => Err(error_response(StatusCode::UNAUTHORIZED, "Unknown Content API key")),
        }
    } else {
        Err(error_response(StatusCode::UNAUTHORIZED, "Content API key is required"))
    }
}

fn error_response(status: StatusCode, message: &str) -> Response {
    let body = json!({ "errors": [{ "message": message, "errorType": "UnauthorizedError" }] });
    (status, axum::Json(body)).into_response()
}

fn error_from(e: vuuut_core::VuuutError) -> Response {
    let status = StatusCode::from_u16(e.status_code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let body = json!({ "errors": [e.to_api_json()] });
    (status, axum::Json(body)).into_response()
}

fn not_found(what: &str) -> Response {
    let body = json!({ "errors": [{ "message": format!("{what} could not be found"), "errorType": "NotFoundError" }] });
    (StatusCode::NOT_FOUND, axum::Json(body)).into_response()
}

// ---------------------------------------------------------------------------
// query parsing
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct BrowseParams {
    pub limit: i64,
    pub page: i64,
    pub order: Option<String>,
    pub filter: Option<String>,
    pub include: Vec<String>,
    pub fields: Vec<String>,
    pub formats: Vec<String>,
}

pub(crate) fn parse_browse(params: &HashMap<String, String>) -> BrowseParams {
    BrowseParams {
        limit: params
            .get("limit")
            .map(|l| if l == "all" { -1 } else { l.parse::<i64>().ok().filter(|n| *n > 0).unwrap_or(15).min(100) })
            .unwrap_or(15),
        page: params.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).clamp(1, 10_000_000),
        order: params.get("order").cloned(),
        filter: params.get("filter").cloned(),
        include: params
            .get("include")
            .map(|i| i.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect())
            .unwrap_or_default(),
        formats: params
            .get("formats")
            .or_else(|| params.get("fields"))
            .map(|s| s.split(',').map(str::trim).map(str::to_string).collect())
            .unwrap_or_else(|| vec!["html".into()]),
        fields: params
            .get("fields")
            .map(|i| i.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect())
            .unwrap_or_default(),
    }
}

/// Strip Content-API-forbidden fields from a serialized post.
fn public_post(j: &mut Value) {
    if let Value::Object(m) = j {
        for k in [
            "mobiledoc",
            "lexical",
            "markdown",
            "status",
            "type",
            "email_recipient_filter",
            "published_by",
            "newsletter_id",
            "locale",
            "email_subject",
            "show_title_and_feature_image",
        ] {
            m.remove(k);
        }
    }
}

/// Snapshot the router and wrap it as a URL resolver for the serializers here.
///
/// Delegates to `themes::url_resolver` rather than rebuilding the lookup:
/// that one resolves tags and authors through their taxonomy routes and adds
/// the install's base path, so the `url` an API client reads is the same URL a
/// theme would link to. A second local copy of this logic drifted from it
/// before — the API answered unprefixed paths while the site rendered
/// prefixed ones.
pub(crate) async fn resolve(state: &AppState) -> Arc<dyn Fn(&Value) -> String + Send + Sync> {
    let router: Arc<RouterTree> = state.router.read().await.clone();
    let resolver = crate::themes::url_resolver_live(router, state.settings.clone());
    let site = state.site_url();
    Arc::new(move |value| vuuut_core::url::absolute(&site, &resolver(value)))
}

/// Apply fields consistently to both read and browse responses.
pub(crate) fn select_fields(value: &mut Value, q: &BrowseParams) {
    if !q.fields.is_empty() {
        if let Some(object) = value.as_object_mut() {
            object.retain(|key, _| q.fields.contains(key));
        }
    }
}

pub use vuuut_core::models::public_html;

fn content_post(
    post: &vuuut_core::models::Post,
    authors: &[vuuut_core::models::User],
    tags: &[vuuut_core::models::Tag],
    q: &BrowseParams,
    site_url: &str,
    resolver: &dyn Fn(&Value) -> String,
) -> Value {
    let public_tags: Vec<_> = tags.iter().filter(|tag| tag.visibility == "public").cloned().collect();
    let mut value = vuuut_core::models::post_to_json(post, authors, &public_tags, "");
    value["url"] = json!(resolver(&value));
    // Public Content keys never grant access to a members-only body.
    let access = post.visibility == "public";
    let html = public_html(post);
    let plain = vuuut_render::markdown::html_to_plaintext(&html);
    value["access"] = json!(access);
    value["html"] = json!(vuuut_core::url::absolutize_html(site_url, &html));
    value["plaintext"] = json!(plain);
    if !access || html != post.html.as_deref().unwrap_or_default() {
        value["excerpt"] = json!(if html.is_empty() {
            String::new()
        } else {
            post.custom_excerpt
                .clone()
                .unwrap_or_else(|| vuuut_core::models::excerpt_from_plaintext(Some(&plain), 50).unwrap_or_default())
        });
    }
    for relation in ["authors", "tags"] {
        if q.include.iter().any(|include| include == relation) {
            if let Some(items) = value[relation].as_array_mut() {
                for item in items {
                    item["url"] = json!(resolver(item));
                    absolute_images(item, site_url);
                }
            }
            let primary = if relation == "authors" { "primary_author" } else { "primary_tag" };
            value[primary] = value[relation].as_array().and_then(|items| items.first()).cloned().unwrap_or(Value::Null);
        } else if let Some(object) = value.as_object_mut() {
            object.remove(relation);
            object.remove(if relation == "authors" { "primary_author" } else { "primary_tag" });
        }
    }
    absolute_images(&mut value, site_url);
    public_post(&mut value);
    for format in ["html", "plaintext"] {
        if !q.formats.iter().any(|f| f == format) {
            value.as_object_mut().unwrap().remove(format);
        }
    }
    select_fields(&mut value, q);
    value
}

fn absolute_images(value: &mut Value, site: &str) {
    for key in ["feature_image", "profile_image", "cover_image", "og_image", "twitter_image"] {
        if let Some(path) = value.get(key).and_then(Value::as_str) {
            value[key] = json!(vuuut_core::url::absolute(site, path));
        }
    }
}

// ---------------------------------------------------------------------------
// posts / pages
// ---------------------------------------------------------------------------

/// Post fields the Content API never shows, or shows only to readers who may
/// read the post, and so does not answer questions about. The key is public:
/// it is in the source of every page.
fn may_filter_on(key: &str) -> bool {
    !matches!(
        key,
        "html"
            | "plaintext"
            | "codeinjection_head"
            | "codeinjection_foot"
            | "published_by"
            | "email_recipient_filter"
            | "newsletter_id"
            | "posts_meta.email_subject"
    )
}

async fn browse_posts_impl(state: AppState, params: HashMap<String, String>, post_type: &'static str) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let q = parse_browse(&params);
    let filter = match q.filter.as_deref().map(vuuut_nql::parse).transpose() {
        Ok(f) => f,
        Err(e) => return error_from(e),
    };
    if let Some(Err(e)) = filter.as_ref().map(|f| vuuut_nql::only_keys(f, may_filter_on)) {
        return error_from(e);
    }

    let result = repos::posts::browse(
        &state.db,
        &repos::posts::BrowsePosts {
            filter,
            order: q.order.clone(),
            limit: q.limit,
            page: q.page,
            post_type: Some(post_type.to_string()),
            public: true,
            include_authors: true,
            include_tags: true,
            locale: None,
            default_locale: None,
        },
    )
    .await;

    match result {
        Ok(page) => {
            let resolver = resolve(&state).await;
            let rel = repos::posts::load_relations(&state.db, &page.posts).await.unwrap_or_default();
            let mut items = Vec::new();
            for p in &page.posts {
                let authors = rel.authors_for(&p.id);
                let tags = rel.tags_for(&p.id);
                let j = content_post(p, &authors, &tags, &q, &state.site_url(), &*resolver);
                items.push(j);
            }
            let doc = if post_type == "page" { "pages" } else { "posts" };
            envelope(doc, items, &q, page.total, page.page, page.limit)
        }
        Err(e) => error_from(e),
    }
}

fn envelope(doc: &str, items: Vec<Value>, q: &BrowseParams, total: i64, page: i64, limit: i64) -> Response {
    let pagination = vuuut_core::models::pagination_json(
        page,
        if q.limit < 0 {
            total.max(1)
        } else if limit > 0 {
            limit
        } else {
            15
        },
        total,
    );
    let mut m = Map::new();
    m.insert(doc.to_string(), Value::Array(items));
    m.insert("meta".into(), json!({ "pagination": pagination }));
    if let Some(items) = m.get_mut(doc).and_then(Value::as_array_mut) {
        for item in items {
            select_fields(item, q);
        }
    }
    ok_json(Value::Object(m))
}

fn ok_json(body: Value) -> Response {
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "public, max-age=0, s-maxage=60, stale-while-revalidate=120")],
        axum::Json(body),
    )
        .into_response()
}

async fn read_post_impl(
    state: AppState,
    params: HashMap<String, String>,
    by: BySelector,
    post_type: &'static str,
) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let found = match by {
        BySelector::Slug(slug) => repos::posts::find_by_slug(&state.db, &slug, post_type, true).await,
        BySelector::Id(id) => repos::posts::find_by_id(&state.db, &id)
            .await
            .map(|p| p.filter(|p| p.status == "published" && p.post_type == post_type)),
    };
    match found {
        Ok(Some(post)) => {
            let resolver = resolve(&state).await;
            let rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&post)).await.unwrap_or_default();
            let authors = rel.authors_for(&post.id);
            let tags = rel.tags_for(&post.id);
            let q = parse_browse(&params);
            let j = content_post(&post, &authors, &tags, &q, &state.site_url(), &*resolver);
            let mut m = Map::new();
            let doc = if post_type == "page" { "pages" } else { "posts" };
            m.insert(doc.to_string(), Value::Array(vec![j]));
            ok_json(Value::Object(m))
        }
        Ok(None) => not_found(post_type),
        Err(e) => error_from(e),
    }
}

enum BySelector {
    Slug(String),
    Id(String),
}

// ---------------------------------------------------------------------------
// handlers
// ---------------------------------------------------------------------------

async fn browse_posts(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> Response {
    browse_posts_impl(state, params, "post").await
}

async fn browse_pages(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> Response {
    browse_posts_impl(state, params, "page").await
}

async fn read_post_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    read_post_impl(state, params, BySelector::Slug(slug), "post").await
}

async fn read_post_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    read_post_impl(state, params, BySelector::Id(id), "post").await
}

async fn read_page_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    read_post_impl(state, params, BySelector::Slug(slug), "page").await
}

async fn read_page_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    read_post_impl(state, params, BySelector::Id(id), "page").await
}

// ---------------------------------------------------------------------------
// tags
// ---------------------------------------------------------------------------

async fn browse_tags(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let q = parse_browse(&params);
    let filter = match q.filter.as_deref().map(vuuut_nql::parse).transpose() {
        Ok(f) => f,
        Err(e) => return error_from(e),
    };
    let include_count = q.include.iter().any(|i| i == "count.posts");

    match repos::tags::browse(&state.db, filter.as_ref(), q.order.as_deref(), q.limit, q.page, true, include_count)
        .await
    {
        Ok((tags, total)) => {
            let resolver = resolve(&state).await;
            let items: Vec<Value> = tags
                .iter()
                .map(|t| {
                    let mut j = vuuut_core::models::tag_to_json(t, None);
                    absolute_images(&mut j, &state.site_url());
                    let url = resolver(&j);
                    if let Value::Object(m) = &mut j {
                        m.insert("url".into(), json!(url));
                    }
                    j
                })
                .collect();
            envelope("tags", items, &q, total, q.page, if q.limit > 0 { q.limit } else { 15 })
        }
        Err(e) => error_from(e),
    }
}

async fn read_tag_by(state: AppState, by: BySelector, params: HashMap<String, String>) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let found = match by {
        BySelector::Slug(slug) => repos::tags::find_by_slug(&state.db, &slug).await,
        BySelector::Id(id) => repos::tags::find_by_id(&state.db, &id).await,
    };
    match found {
        Ok(Some(t)) if t.visibility == "public" => {
            let resolver = resolve(&state).await;
            let mut j = vuuut_core::models::tag_to_json(&t, None);
            absolute_images(&mut j, &state.site_url());
            let url = resolver(&j);
            if let Value::Object(m) = &mut j {
                m.insert("url".into(), json!(url));
            }
            let q = parse_browse(&params);
            if q.include.iter().any(|include| include == "count.posts") {
                let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM posts_tags pt JOIN posts p ON p.id = pt.post_id WHERE pt.tag_id = ? AND p.status = 'published' AND p.type = 'post'")
                    .bind(&t.id).fetch_one(&state.db).await.unwrap_or(0);
                j["count"] = json!({"posts": count});
            }
            select_fields(&mut j, &q);
            ok_json(json!({ "tags": [j] }))
        }
        _ => not_found("tag"),
    }
}

async fn read_tag_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    read_tag_by(state, BySelector::Slug(slug), params).await
}

async fn read_tag_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    read_tag_by(state, BySelector::Id(id), params).await
}

// ---------------------------------------------------------------------------
// authors
// ---------------------------------------------------------------------------

async fn author_post_counts(state: &AppState) -> Result<HashMap<String, i64>, vuuut_core::VuuutError> {
    sqlx::query_as::<_, (String, i64)>("SELECT pa.author_id, COUNT(DISTINCT p.id) FROM posts_authors pa JOIN posts p ON p.id = pa.post_id WHERE p.status = 'published' AND p.type = 'post' GROUP BY pa.author_id")
        .fetch_all(&state.db).await.map(|rows| rows.into_iter().collect())
        .map_err(|error| vuuut_core::VuuutError::Db(error.to_string()))
}

fn sort_items(items: &mut [Value], order: Option<&str>) {
    let fields: Vec<_> = order
        .unwrap_or("name asc")
        .split(',')
        .map(|part| {
            let mut words = part.split_whitespace();
            (
                words.next().unwrap_or("name"),
                words.next().is_some_and(|direction| direction.eq_ignore_ascii_case("desc")),
            )
        })
        .collect();
    let at = |item: &Value, path: &str| {
        path.split('.').try_fold(item, |value, key| value.get(key)).cloned().unwrap_or(Value::Null)
    };
    items.sort_by(|left, right| {
        for (field, descending) in &fields {
            let (left, right) = (at(left, field), at(right, field));
            let comparison = match (left.as_i64(), right.as_i64()) {
                (Some(left), Some(right)) => left.cmp(&right),
                _ => left.as_str().unwrap_or("").cmp(right.as_str().unwrap_or("")),
            };
            if !comparison.is_eq() {
                return if *descending { comparison.reverse() } else { comparison };
            }
        }
        std::cmp::Ordering::Equal
    });
}

async fn browse_authors(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let q = parse_browse(&params);
    let filter = match q.filter.as_deref().map(vuuut_nql::parse).transpose() {
        Ok(f) => f,
        Err(e) => return error_from(e),
    };
    let counts = match author_post_counts(&state).await {
        Ok(counts) => counts,
        Err(error) => return error_from(error),
    };
    // Switched off in Search and Filtering: an empty list, which Sodo reads
    // as "no authors section".
    if !crate::site_search::settings(&state).show_authors {
        return ok_json(json!({ "authors": [] }));
    }
    match repos::users::list(&state.db, true).await {
        Ok(users) => {
            let resolver = resolve(&state).await;
            let mut items: Vec<Value> = users
                .iter()
                .filter(|u| counts.get(&u.id).copied().unwrap_or(0) > 0)
                .map(|u| {
                    let mut j = vuuut_core::models::user_public_json(u, None);
                    absolute_images(&mut j, &state.site_url());
                    if q.include.iter().any(|include| include == "count.posts") {
                        j["count"] = json!({"posts": counts.get(&u.id).unwrap_or(&0)});
                    }
                    let url = resolver(&j);
                    if let Value::Object(m) = &mut j {
                        m.insert("url".into(), json!(url));
                    }
                    j
                })
                .collect();
            if let Some(f) = &filter {
                items.retain(|i| vuuut_nql::evaluate(f, i));
            }
            sort_items(&mut items, q.order.as_deref());
            let total = items.len() as i64;
            let start = ((q.page.max(1) - 1) * q.limit.max(1)) as usize;
            let items: Vec<Value> =
                if q.limit < 0 { items } else { items.into_iter().skip(start).take(q.limit as usize).collect() };
            envelope("authors", items, &q, total, q.page, q.limit)
        }
        Err(e) => error_from(e),
    }
}

async fn read_author_by(state: AppState, by: BySelector, params: HashMap<String, String>) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let found = match by {
        BySelector::Slug(slug) => repos::users::find_by_slug(&state.db, &slug).await,
        BySelector::Id(id) => repos::users::find_by_id(&state.db, &id).await,
    };
    match found {
        Ok(Some(u)) if u.status.as_deref() == Some("active") && u.visibility.as_deref() == Some("public") => {
            let counts = match author_post_counts(&state).await {
                Ok(counts) => counts,
                Err(error) => return error_from(error),
            };
            let count = counts.get(&u.id).copied().unwrap_or(0);
            if count == 0 {
                return not_found("author");
            }
            let q = parse_browse(&params);
            let resolver = resolve(&state).await;
            let mut j = vuuut_core::models::user_public_json(&u, None);
            absolute_images(&mut j, &state.site_url());
            let url = resolver(&j);
            if let Value::Object(m) = &mut j {
                m.insert("url".into(), json!(url));
            }
            if q.include.iter().any(|include| include == "count.posts") {
                j["count"] = json!({"posts": count});
            }
            select_fields(&mut j, &q);
            ok_json(json!({ "authors": [j] }))
        }
        _ => not_found("author"),
    }
}

async fn read_author_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    read_author_by(state, BySelector::Slug(slug), params).await
}

async fn read_author_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    read_author_by(state, BySelector::Id(id), params).await
}

// ---------------------------------------------------------------------------
// search-index: the three feeds Sodo Search builds its client-side index from
// ---------------------------------------------------------------------------

/// Sodo Search downloads each feed once per page load and indexes it in the
/// browser, so these are deliberately flat, unpaginated and trimmed to the
/// exact column set Ghost's `search-index-public` controller returns — any
/// extra field is dead weight in every visitor's download.
const SEARCH_INDEX_LIMIT: i64 = 10_000;

fn pick(j: &Value, keys: &[&str]) -> Value {
    let mut out = Map::new();
    if let Value::Object(o) = j {
        for k in keys {
            out.insert((*k).to_string(), o.get(*k).cloned().unwrap_or(Value::Null));
        }
    }
    Value::Object(out)
}

async fn search_index_posts(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    // Tools → Search and Filtering decides what Sodo may index: pages or not,
    // members-only posts or not, excluded tags, and whether the start of a
    // public body rides along in the excerpt (Sodo searches title and excerpt
    // only). The rule is `Settings::admits`, the same one the built-in engine
    // uses, so switching engines never changes what can be found.
    let search = crate::site_search::settings(&state);
    let mut tags_of: HashMap<String, Vec<String>> = HashMap::new();
    if !search.exclude_tags.is_empty() {
        for (post, _, slug) in repos::site_search::post_tags(&state.db).await.unwrap_or_default() {
            tags_of.entry(post).or_default().push(slug);
        }
    }
    let result = repos::posts::browse(
        &state.db,
        &repos::posts::BrowsePosts {
            filter: None,
            order: Some("updated_at DESC".into()),
            limit: SEARCH_INDEX_LIMIT,
            page: 1,
            post_type: if search.include_pages { None } else { Some("post".into()) },
            public: true,
            include_authors: false,
            include_tags: false,
            locale: None,
            default_locale: None,
        },
    )
    .await;
    match result {
        Ok(page) => {
            let resolver = resolve(&state).await;
            let items: Vec<Value> = page
                .posts
                .iter()
                .filter(|p| {
                    let kind = if p.post_type == "page" {
                        vuuut_core::site_search::Kind::Page
                    } else {
                        vuuut_core::site_search::Kind::Post
                    };
                    search.admits(kind, &p.visibility, tags_of.get(&p.id).map(Vec::as_slice).unwrap_or(&[]))
                })
                .map(|p| {
                    let mut j = vuuut_core::models::post_to_json(p, &[], &[], "");
                    j["url"] = json!(resolver(&j));
                    let excerpt = j.get("excerpt").and_then(Value::as_str).unwrap_or("").to_string();
                    j["excerpt"] = json!(vuuut_core::site_search::sodo_excerpt(
                        &excerpt,
                        p.plaintext.as_deref().unwrap_or(""),
                        &p.visibility,
                        search.full_text,
                    ));
                    pick(&j, &["id", "slug", "title", "excerpt", "url", "updated_at", "visibility"])
                })
                .collect();
            ok_json(json!({ "posts": items }))
        }
        Err(e) => error_from(e),
    }
}

async fn search_index_authors(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    match repos::users::list(&state.db, true).await {
        Ok(users) => {
            let resolver = resolve(&state).await;
            let items: Vec<Value> = users
                .iter()
                .take(SEARCH_INDEX_LIMIT as usize)
                .map(|u| {
                    let mut j = vuuut_core::models::user_public_json(u, None);
                    absolute_images(&mut j, &state.site_url());
                    let url = resolver(&j);
                    if let Value::Object(m) = &mut j {
                        m.insert("url".into(), json!(url));
                    }
                    pick(&j, &["id", "slug", "name", "url", "profile_image"])
                })
                .collect();
            ok_json(json!({ "authors": items }))
        }
        Err(e) => error_from(e),
    }
}

async fn search_index_tags(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    // `public = true` is the repo's `visibility:public` filter, matching
    // Ghost's `filter: 'visibility:public'` here — internal (`#`) tags stay
    // out of the search index.
    let search = crate::site_search::settings(&state);
    if !search.show_tags {
        return ok_json(json!({ "tags": [] }));
    }
    match repos::tags::browse(&state.db, None, Some("updated_at DESC"), SEARCH_INDEX_LIMIT, 1, true, false).await {
        Ok((tags, _total)) => {
            let resolver = resolve(&state).await;
            let items: Vec<Value> = tags
                .iter()
                .filter(|t| !t.slug.as_ref().is_some_and(|s| search.exclude_tags.contains(s)))
                .map(|t| {
                    let mut j = vuuut_core::models::tag_to_json(t, None);
                    absolute_images(&mut j, &state.site_url());
                    let url = resolver(&j);
                    if let Value::Object(m) = &mut j {
                        m.insert("url".into(), json!(url));
                    }
                    pick(&j, &["id", "slug", "name", "url"])
                })
                .collect();
            ok_json(json!({ "tags": items }))
        }
        Err(e) => error_from(e),
    }
}

// ---------------------------------------------------------------------------
// settings / tiers / newsletters
// ---------------------------------------------------------------------------

/// Wrap the public site settings in the Content API envelope.
///
/// `settings` is a bare object, not a one-element array. The Admin API returns
/// settings as a `{key, value}` list, but the Content API returns a single
/// flat object (Ghost's output serializer skips the array wrapper when
/// `isContentAPI`), and Portal depends on that: it does
/// `[{settings: S}] = ...; site = {...S}`. Spreading an array would file every
/// setting under the key `0`, leaving `members_signup_access` and
/// `portal_plans` undefined and the signup/signin modal empty.
fn settings_envelope(site: Value) -> Value {
    json!({ "settings": site, "meta": {} })
}

async fn read_settings(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let site = vuuut_render::context::build_site(&state.settings, &state.site_url(), &state.admin_url());
    ok_json(settings_envelope(site))
}

/// Every active tier, in Ghost's `tiers` content shape.
///
/// Portal is the demanding reader here. It turns `currency` plus
/// `monthly_price`/`yearly_price` into the price objects its signup and
/// account-plan screens render, derives which plans to offer from
/// `visibility`, and needs the **free** tier in the list as well — without it
/// `portal_plans: ["free"]` is filtered away and the signup modal offers
/// nothing. A free tier carries no price, which is why those three fields are
/// dropped for it rather than sent as null.
async fn browse_tiers(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let p = parse_browse(&params);
    let filter = match p.filter.as_deref().filter(|f| !f.trim().is_empty()).map(vuuut_nql::parse) {
        Some(Ok(expr)) => Some(expr),
        Some(Err(e)) => return error_from(e),
        None => None,
    };
    let (mut items, total) =
        match repos::tiers::browse_public(&state.db, filter.as_ref(), p.order.as_deref(), p.limit, p.page).await {
            Ok(found) => found,
            Err(e) => return error_from(e),
        };
    // The free tier is offered whenever the plans Portal is given include
    // free — including when open signup puts it there (see
    // `vuuut_core::memberships::offered_plans`); Portal hides a free tier
    // whose visibility is `none` even when the plan is listed.
    let site = vuuut_render::context::build_site(&state.settings, &state.site_url(), &state.admin_url());
    let free_offered = site["portal_plans"].as_array().is_some_and(|a| a.iter().any(|v| v == "free"));
    for item in items.iter_mut() {
        if free_offered && item["type"] == "free" {
            item["visibility"] = json!("public");
        }
        select_fields(item, &p);
    }
    let pagination =
        vuuut_core::models::pagination_json(p.page, if p.limit > 0 { p.limit } else { total.max(1) }, total);
    ok_json(json!({ "tiers": items, "meta": { "pagination": pagination } }))
}

/// Active newsletters, in Ghost's `newsletters` content shape.
///
/// `subscribe_on_signup` and `visibility` are the two that matter beyond
/// display: the first decides which boxes Portal pre-ticks on the signup and
/// account screens, the second whether a newsletter is offered to a given
/// visitor at all. Both are editable in Settings → Membership, so hard-coding
/// them silently discarded the publisher's choice. `sort_order` is what Portal
/// sorts the list by.
async fn browse_newsletters(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let p = parse_browse(&params);
    let filter = match p.filter.as_deref().filter(|f| !f.trim().is_empty()).map(vuuut_nql::parse) {
        Some(Ok(expr)) => Some(expr),
        Some(Err(e)) => return error_from(e),
        None => None,
    };
    let (mut items, total) =
        match repos::tiers::browse_newsletters_public(&state.db, filter.as_ref(), p.order.as_deref(), p.limit, p.page)
            .await
        {
            Ok(found) => found,
            Err(e) => return error_from(e),
        };
    for item in items.iter_mut() {
        select_fields(item, &p);
    }
    let pagination =
        vuuut_core::models::pagination_json(p.page, if p.limit > 0 { p.limit } else { total.max(1) }, total);
    ok_json(json!({ "newsletters": items, "meta": { "pagination": pagination } }))
}

/// One offer, as Portal reads it on `#/portal/offers/{id}`.
///
/// This is where an offer share link ends up: the frontend turns
/// `site.com/<code>` into that hash, and Portal then asks the Content API for
/// the discount to show. An archived offer must not resolve, or a withdrawn
/// code would keep advertising its price.
async fn read_offer(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let offer = repos::offers::find_by_id(&state.db, &id).await.ok().flatten();
    let Some(offer) = offer.filter(|o| o.active) else {
        return not_found("Offer");
    };
    ok_json(json!({ "offers": [crate::members::offer_public_json(&offer)] }))
}

/// The recommended publications Portal lists on `#/portal/recommendations`.
///
/// Favicon, featured image and excerpt come off the row now that they are
/// stored, so Portal's publication badges render instead of falling back to a
/// blank square. `filter`, `order`, `fields` and real pagination metadata are
/// applied the way the post and tag endpoints apply them — a client paging
/// this list needs `meta.pagination.pages` to know when to stop.
async fn browse_recommendations(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if let Err(resp) = authenticate(&state, &params).await {
        return resp;
    }
    let p = parse_browse(&params);
    let filter = match p.filter.as_deref().filter(|f| !f.trim().is_empty()).map(vuuut_nql::parse) {
        Some(Ok(expr)) => Some(expr),
        Some(Err(e)) => return error_from(e),
        None => None,
    };
    let q =
        repos::recommendations::BrowseRecommendations { filter, order: p.order.clone(), limit: p.limit, page: p.page };
    let (mut items, total) = match repos::recommendations::browse(&state.db, &q).await {
        Ok(found) => found,
        Err(e) => return error_from(e),
    };
    for item in items.iter_mut() {
        select_fields(item, &p);
    }
    let pagination =
        vuuut_core::models::pagination_json(p.page, if p.limit > 0 { p.limit } else { total.max(1) }, total);
    ok_json(json!({ "recommendations": items, "meta": { "pagination": pagination } }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_settings_are_a_flat_object_not_an_array() {
        let env = settings_envelope(json!({ "members_signup_access": "all", "portal_plans": ["free"] }));
        let settings = &env["settings"];
        assert!(settings.is_object(), "Portal spreads this value into its site object");
        // read the way Portal reads it, rather than just asserting the type
        assert_eq!(settings["members_signup_access"], json!("all"));
        assert_eq!(settings["portal_plans"], json!(["free"]));
        assert!(env["meta"].is_object());
    }

    #[test]
    fn search_index_picks_exactly_ghosts_columns() {
        // Sodo Search ships these to every visitor, so an extra field is
        // payload for everyone; a missing one breaks the result card.
        let post = json!({
            "id": "1", "slug": "s", "title": "t", "excerpt": "e", "url": "/s/",
            "updated_at": "2026-01-01", "visibility": "public",
            "html": "<p>huge</p>", "plaintext": "huge",
        });
        let picked = pick(&post, &["id", "slug", "title", "excerpt", "url", "updated_at", "visibility"]);
        let obj = picked.as_object().unwrap();
        assert_eq!(obj.len(), 7);
        assert!(!obj.contains_key("html"), "post bodies must not reach the search index");
        assert_eq!(obj["title"], json!("t"));
    }

    #[test]
    fn pick_keeps_missing_keys_as_null() {
        // an author with no profile_image must still carry the key, since
        // Sodo Search reads it positionally when rendering avatars
        let picked = pick(&json!({ "id": "1" }), &["id", "profile_image"]);
        assert_eq!(picked["profile_image"], Value::Null);
    }
}
