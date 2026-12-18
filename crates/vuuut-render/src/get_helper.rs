//! `{{#get}}` — in-template Content API queries — plus prev/next_post.
//!
//! Renders already run inside `spawn_blocking`, so blocking on the runtime
//! handle here is legal (mirrors Ghost's async helpers).
use handlebars::{
    Context, Handlebars, Helper, HelperDef, HelperResult, Output, RenderContext, Renderable,
};
use serde_json::{json, Map, Value};

use crate::helpers::HelperDeps;
use crate::util::current_value;

pub struct GetHelper {
    deps: HelperDeps,
}

impl GetHelper {
    pub fn new(deps: HelperDeps) -> Self {
        Self { deps }
    }
}

/// The resources `{{#get}}` accepts, from upstream `RESOURCES` in
/// `core/frontend/helpers/get.js`. Anything else sets `@data.error` and renders
/// `{{else}}` rather than quietly producing an empty list — a theme asking for
/// `{{#get "members"}}` is a theme bug, and Ghost says so.
///
/// Vuuut adds `products`: the online store's active products, so a theme can
/// show its catalogue anywhere (see [`browse_products`]).
///
/// And the directory's `listings`, `listing_categories` and `listing_places`
/// (see [`browse_directory`]).
const RESOURCES: &[&str] = &["posts", "pages", "tags", "authors", "tiers", "newsletters", "products", "collections", "listings", "listing_categories", "listing_places", "courses", "course_categories", "services", "service_categories", "booking_staff", "podcasts", "episodes", "podcast_people", "projects", "project_categories", "portfolio_services", "clients", "testimonials", "team_members", "resume", "skills", "events", "event_calendars", "jobs", "job_categories", "companies", "properties", "property_types", "agents", "property_cities", "community_posts", "community_members", "community_groups", "community_tags", "forum_topics", "forum_boards", "forum_categories", "forum_members", "forum_tags", "forms", "ims_programs", "ims_departments", "ims_staff", "ims_calendar", "ims_institute", "notices", "notice_categories", "notice_boards", "reviews", "review_summary", "calendars", "calendar_entries", "maps", "map_places", "people"];

/// Ghost's `optimization:maxLimit`. Since 6.x `limit="all"` is capped here too
/// rather than fetching the whole table.
const MAX_LIMIT: i64 = 100;

/// Upstream `applyLimitCap`: `all` and anything above the cap become the cap,
/// and an unparseable limit is treated as out of range rather than as 15.
fn apply_limit_cap(raw: &str) -> i64 {
    if raw.is_empty() {
        return 15;
    }
    if raw.eq_ignore_ascii_case("all") {
        return MAX_LIMIT;
    }
    match raw.parse::<i64>() {
        Ok(n) if n > 0 && n <= MAX_LIMIT => n,
        // A non-positive limit is not a request for everything; the rest of
        // this port reads it as "unset" and so does this.
        Ok(n) if n <= 0 => 15,
        // Above the cap, or not a number at all, both land on the cap.
        _ => MAX_LIMIT,
    }
}

fn apply_context_access(post: &mut Value, ctx: &Context) {
    let member = ctx.data().get("member").unwrap_or(&Value::Null);
    let status = member.get("status").and_then(Value::as_str);
    let tiers = member.get("tiers").and_then(Value::as_array).map(|tiers| tiers.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>()).unwrap_or_default();
    vuuut_core::models::apply_post_access(post, status, &tiers);
}

impl HelperDef for GetHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let resource = h
            .param(0)
            .and_then(|p| p.value().as_str())
            .unwrap_or("posts")
            .to_string();

        // Ghost warns and renders {{else}} for a resource it has no public
        // controller for, rather than returning an empty collection that looks
        // like "no results".
        if !RESOURCES.contains(&resource.as_str()) {
            if let Some(t) = h.inverse() {
                t.render(r, ctx, rc, out)?;
            }
            return Ok(());
        }

        // options from hash
        let limit_raw = h.hash_get("limit").map(|v| crate::get_helper::util2::value_string(v.value())).unwrap_or_default();
        let page: i64 = h.hash_get("page").and_then(|v| v.value().as_i64()).unwrap_or(1);
        let order = h.hash_get("order").and_then(|v| v.value().as_str()).map(str::to_string);
        let include = h.hash_get("include").and_then(|v| v.value().as_str()).map(str::to_string);
        // filter supports {{path}} interpolation against the current scope
        let filter_raw = h.hash_get("filter").and_then(|v| v.value().as_str()).map(str::to_string);
        let fields = h.hash_get("fields").and_then(|v| v.value().as_str()).map(str::to_string);
        let formats = h.hash_get("formats").and_then(|v| v.value().as_str()).map(str::to_string);
        // `id`/`slug` make this a read rather than a browse
        let read_by = h
            .hash_get("id")
            .map(|v| ("id", crate::get_helper::util2::value_string(v.value())))
            .or_else(|| {
                h.hash_get("slug").map(|v| ("slug", crate::get_helper::util2::value_string(v.value())))
            })
            .filter(|(_, v)| !v.is_empty());

        let deps = self.deps.clone();
        let this = current_value(rc, ctx);
        let globals = handlebars_globals(ctx);
        let filter = match (&read_by, filter_raw) {
            // A read is addressed by its own key; upstream ignores `filter`
            // for it because the controller takes none.
            (Some((key, value)), _) => Some(format!("{key}:'{}'", value.replace('\'', "\\'"))),
            (None, Some(f)) => Some(interpolate_filter(&f, &this, &globals)),
            (None, None) => None,
        };
        let resource_for_query = resource.clone();
        let is_read = read_by.is_some();
        // Vuuut: a page-builder Theme block (root `block`, see
        // vuuut-front's draw_theme_block) can choose the items of the
        // resource it names in `block.of` — `pick` (ids, in that order) or
        // just `count`. The template's own filter and limit are the default.
        let builder = ctx.data().get("block").filter(|b| !is_read && b["of"].as_str() == Some(resource.as_str()));
        let pick: Vec<String> = builder
            .and_then(|b| b["pick"].as_array())
            .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default();
        let count = builder.and_then(|b| b["count"].as_i64()).filter(|n| *n > 0);
        let filter = if pick.is_empty() { filter } else { None };
        let limit_for_query = if is_read {
            "1".to_string()
        } else if !pick.is_empty() {
            "all".to_string()
        } else if let Some(n) = count {
            n.to_string()
        } else {
            limit_raw
        };

        // The page's language, unless the entry is addressed by id or slug
        // (a read names exactly what it wants) or the theme's own filter
        // already chooses a language.
        let lang = page_language(rc, ctx).filter(|_| {
            !is_read && !filter.as_deref().is_some_and(|f| f.contains("locale"))
        });
        let member_status: Option<String> = ctx.data().get("member").and_then(|m| m.get("status")).and_then(Value::as_str).map(str::to_string);
        let runtime = deps.runtime.clone();
        let result: Result<(Value, Value), String> = runtime.block_on(async move {
            run_get(&deps, &resource_for_query, &filter, &limit_for_query, page, order.as_deref(), include.as_deref(), lang.as_ref(), member_status.as_deref())
                .await
                .map_err(|e| e.message())
        });

        match result {
            Ok((mut items, pagination)) => {
                if !pick.is_empty() {
                    if let Some(list) = items.as_array_mut() {
                        let mut chosen: Vec<Value> = pick.iter().filter_map(|id| list.iter().find(|i| i["id"].as_str() == Some(id.as_str())).cloned()).collect();
                        list.clear();
                        list.append(&mut chosen);
                    }
                }
                if matches!(resource.as_str(), "posts" | "pages") {
                    if let Some(items) = items.as_array_mut() {
                        for item in items { apply_context_access(item, ctx); }
                    }
                }
                if let Some(items) = items.as_array_mut() {
                    for item in items.iter_mut() {
                        apply_formats(item, formats.as_deref());
                        apply_fields(item, fields.as_deref(), &resource);
                    }
                }
                let mut data = Map::new();
                data.insert(resource.clone(), items);
                // Ghost's read controllers return no pagination meta, so a
                // theme cannot page through a single-record result.
                if !is_read {
                    data.insert("pagination".into(), pagination);
                }
                let mut block = handlebars::BlockContext::new();
                block.set_base_value(Value::Object(data.clone()));
                // `as |result pageInfo|` binds the items themselves, not the
                // wrapper — `{{#foreach result}}` has to see an array
                let items = data.get(&resource).cloned().unwrap_or(Value::Array(vec![]));
                let mut params = handlebars::BlockParams::new();
                if let Some((p1, p2)) = h.block_param_pair() {
                    params.add_value(p1, items)?;
                    params.add_value(p2, data.get("pagination").cloned().unwrap_or(Value::Null))?;
                } else if let Some(p1) = h.block_param() {
                    params.add_value(p1, items)?;
                }
                block.set_block_params(params);
                rc.push_block(block);
                if let Some(t) = h.template() {
                    t.render(r, ctx, rc, out)?;
                }
                rc.pop_block();
            }
            Err(_e) => {
                // Ghost renders {{else}} and sets data.error
                if let Some(t) = h.inverse() {
                    t.render(r, ctx, rc, out)?;
                }
            }
        }
        Ok(())
    }
}

/// The Handlebars globals an `@`-prefixed filter path reads.
///
/// They live on the root data object here (`site`, `config`, `member`,
/// `custom`, `labs`), which is exactly upstream's frame minus `_parent`/`root`.
fn handlebars_globals(ctx: &Context) -> Value {
    ctx.data().clone()
}

/// The content formats `{{#get}}` can select between.
///
/// Dropping the formats a theme did not ask for is the point of the option:
/// `formats="plaintext"` on a list of 100 posts is how a theme avoids shipping
/// 100 rendered post bodies it will not use.
const CONTENT_FORMATS: &[&str] = &["html", "plaintext"];

fn apply_formats(item: &mut Value, formats: Option<&str>) {
    let Some(formats) = formats else { return };
    let wanted: Vec<&str> = formats.split(',').map(str::trim).collect();
    let Value::Object(m) = item else { return };

    // `plaintext` is not part of the serialized post here — it is a column the
    // excerpt is derived from, not a field the serializer emits — so a theme
    // asking for it would otherwise get nothing at all: the html removed below
    // and no plaintext to replace it. Derived from the html the record does
    // carry, which is what the stored column holds anyway.
    if wanted.contains(&"plaintext") && !m.contains_key("plaintext") {
        if let Some(html) = m.get("html").and_then(Value::as_str) {
            let plain = crate::markdown::html_to_plaintext(html);
            m.insert("plaintext".into(), Value::String(plain));
        }
    }

    for format in CONTENT_FORMATS {
        if !wanted.contains(format) {
            m.remove(*format);
        }
    }
}

/// Narrow a record to the requested `fields`.
///
/// `url` is added back for posts, pages and tags the way upstream does: it is
/// attached by the serializer rather than being a column, and `{{url}}` in the
/// block would otherwise render empty for a theme that listed only
/// `fields="title,url"`-adjacent columns.
fn apply_fields(item: &mut Value, fields: Option<&str>, resource: &str) {
    let Some(fields) = fields else { return };
    let mut wanted: Vec<&str> = fields.split(',').map(str::trim).filter(|f| !f.is_empty()).collect();
    if wanted.is_empty() {
        return;
    }
    if matches!(resource, "posts" | "pages" | "tags") && !wanted.contains(&"url") {
        wanted.push("url");
    }
    if let Value::Object(m) = item {
        m.retain(|k, _| wanted.contains(&k.as_str()));
        // A listed field with no value still has to exist, or `{{#if}}` on it
        // reads as "key missing" instead of "empty".
        for field in wanted {
            m.entry(field.to_string()).or_insert(Value::Null);
        }
    }
}

/// The short path forms Ghost understands, from upstream `pathAliases`.
///
/// `filter="tags:[{{post.tags}}]"` is the common one: on its own `post.tags`
/// is an array of tag objects, which is useless in a filter, so Ghost expands
/// it to every tag slug before interpolating.
fn path_alias(path: &str) -> &str {
    match path {
        "post.tags" => "post.tags[*].slug",
        "post.author" => "post.author.slug",
        other => other,
    }
}

/// Replace `{{path.to.value}}` inside a filter with the value(s) from scope.
///
/// Ported from upstream `resolvePaths`. Every lookup yields a *list* of
/// matches joined with commas, which is what makes `tags:[{{post.tags}}]`
/// expand to `tags:[one,two,three]`. `@`-prefixed paths read the Handlebars
/// globals (`@site`, `@custom`, …) instead of the current scope.
fn interpolate_filter(filter: &str, scope: &Value, globals: &Value) -> String {
    let mut out = String::with_capacity(filter.len());
    let mut rest = filter;
    while let Some(start) = rest.find("{{") {
        let Some(end_rel) = rest[start + 2..].find("}}") else { break };
        let end = start + 2 + end_rel;
        out.push_str(&rest[..start]);
        let raw = rest[start + 2..end].trim();
        // Handlebars writes literal segments as `.[my-key]`; the query form is
        // the same path without the leading dot.
        let path = path_alias(raw).replace(".[", "[");
        let matches = if let Some(global_path) = path.strip_prefix('@') {
            // Preprocessing rewrites `@site` to `@root.site` before the
            // template is parsed, so the path arrives either way.
            query_simple_path(globals, global_path.strip_prefix("root.").unwrap_or(global_path))
        } else {
            query_simple_path(scope, &path)
        };
        let joined: Vec<String> = matches
            .iter()
            .map(|v| match v {
                Value::String(s) => s.clone(),
                Value::Null => String::new(),
                other => other.to_string(),
            })
            .collect();
        out.push_str(&joined.join(","));
        rest = &rest[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Resolve a path like `post.tags[*].slug` to every value it matches.
///
/// Ported from upstream `querySimplePath`. The wildcard is the reason this
/// returns a list: `tags[*]` flattens the array into the working set so the
/// following `.slug` applies to each element. `tags[0]` keeps the single
/// element, and a path that matches nothing yields an empty list rather than
/// a null — a filter interpolating it gets an empty string, not "null".
fn query_simple_path(root: &Value, path: &str) -> Vec<Value> {
    let mut current = vec![root.clone()];
    for part in path.split('.') {
        if current.is_empty() || part.is_empty() {
            break;
        }
        let (key, bracket) = match (part.find('['), part.strip_suffix(']')) {
            (Some(open), Some(_)) => (&part[..open], Some(&part[open + 1..part.len() - 1])),
            _ => (part, None),
        };
        // Upstream validates each segment against `^\w+(\[(\*|\d+)\])?$` and
        // raises on anything else. Resolving to nothing is the same outcome for
        // a filter — an empty interpolation — without taking the render down.
        let valid_key = !key.is_empty() && key.chars().all(|c| c.is_alphanumeric() || c == '_');
        let valid_bracket =
            bracket.is_none_or(|b| b == "*" || (!b.is_empty() && b.chars().all(|c| c.is_ascii_digit())));
        if !valid_key || !valid_bracket {
            return Vec::new();
        }
        let next: Vec<Value> =
            current.iter().filter_map(|item| item.get(key).cloned()).collect();
        current = match bracket {
            Some("*") => next
                .into_iter()
                .flat_map(|item| match item {
                    Value::Array(a) => a,
                    _ => Vec::new(),
                })
                .collect(),
            Some(index) => {
                let index: usize = index.parse().unwrap_or(0);
                next.into_iter().filter_map(|item| item.get(index).cloned()).collect()
            }
            None => next,
        };
    }
    current
}

/// The language a page is being rendered in, on a multilingual site.
pub(crate) struct PageLanguage {
    current: String,
    default: String,
}

/// Read from `@site`, which `context::build_site_for_page` fills from the
/// request's URL prefix and the *current* settings — so a theme's
/// `{{#get "posts"}}` on the English home page lists English posts, on
/// `/bn/` Bengali ones, and a change of default language is followed on the
/// next render without anything else being told. `None` on a
/// single-language site, where the query stays exactly what it always was.
fn page_language(rc: &RenderContext<'_, '_>, ctx: &Context) -> Option<PageLanguage> {
    let site = crate::util::root_get(rc, ctx, "site");
    if site.get("is_multilingual").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    let current = site.get("locale").and_then(Value::as_str)?.to_string();
    // `@site.locales` lists the enabled languages with the default first.
    let default = site.get("locales").and_then(|l| l.get(0)).and_then(Value::as_str)?.to_string();
    Some(PageLanguage { current, default })
}

/// Query the DB the way the Content API would for a get helper.
async fn run_get(
    deps: &HelperDeps,
    resource: &str,
    filter: &Option<String>,
    limit_raw: &str,
    page: i64,
    order: Option<&str>,
    include: Option<&str>,
    lang: Option<&PageLanguage>,
    member_status: Option<&str>,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos;

    let limit: i64 = apply_limit_cap(limit_raw);
    let filter_expr = match filter {
        Some(f) if !f.trim().is_empty() => Some(vuuut_nql::parse(f)?),
        _ => None,
    };
    let includes_tags = include.map(|i| i.contains("tags")).unwrap_or(true);
    let includes_authors = include.map(|i| i.contains("authors")).unwrap_or(true);
    let includes_count = include.map(|i| i.contains("count")).unwrap_or(false);

    let resolve = &*deps.url_resolver;

    match resource {
        "posts" | "pages" => {
            let q = repos::posts::BrowsePosts {
                filter: filter_expr,
                order: order.map(str::to_string),
                limit,
                page,
                post_type: Some(resource.trim_end_matches('s').to_string()),
                public: true,
                include_authors: includes_authors,
                include_tags: includes_tags,
                locale: lang.map(|l| l.current.clone()),
                default_locale: lang.map(|l| l.default.clone()),
            };
            let res = repos::posts::browse(&deps.pool, &q).await?;
            let mut items = Vec::new();
            for p in &res.posts {
                let rel = repos::posts::load_relations(&deps.pool, std::slice::from_ref(p)).await?;
                let authors = rel.authors_for(&p.id);
                let tags = rel.tags_for(&p.id);
                let mut j = vuuut_core::models::post_to_json(p, &authors, &tags, "");
                j["url"] = json!(resolve(&j));
                crate::util::resolve_nested_urls(&mut j, resolve);
                items.push(j);
            }
            let pagination = vuuut_core::models::pagination_json(res.page, res.limit.max(1), res.total);
            Ok((Value::Array(items), pagination))
        }
        "tags" => {
            let (tags, total) = repos::tags::browse(
                &deps.pool,
                filter_expr.as_ref(),
                order,
                limit,
                page,
                true,
                includes_count,
            )
            .await?;
            // A tag with a language of its own is listed only in that
            // language; one with none belongs to every language.
            let items: Vec<Value> = tags
                .iter()
                .filter(|t| match (lang, t.locale.as_deref().filter(|c| !c.is_empty())) {
                    (Some(l), Some(code)) => code.eq_ignore_ascii_case(&l.current),
                    _ => true,
                })
                .map(|t| {
                    let mut j = vuuut_core::models::tag_to_json(t, None);
                    let url = crate::util::resolve_for_page(&j, lang.map(|l| l.current.as_str()), true, resolve);
                    if let Value::Object(m) = &mut j {
                        m.insert("url".into(), json!(url));
                    }
                    j
                })
                .collect();
            let pagination = vuuut_core::models::pagination_json(page, if limit > 0 { limit } else { 15 }, total);
            Ok((Value::Array(items), pagination))
        }
        "authors" | "users" => {
            let users = repos::users::list(&deps.pool, true).await?;
            let mut items: Vec<Value> = users
                .iter()
                .map(|u| {
                    let mut j = vuuut_core::models::user_public_json(u, None);
                    let url = crate::util::resolve_for_page(&j, lang.map(|l| l.current.as_str()), false, resolve);
                    if let Value::Object(m) = &mut j {
                        m.insert("url".into(), json!(url));
                    }
                    j
                })
                .collect();
            if let Some(f) = filter_expr.as_ref() {
                items.retain(|i| vuuut_nql::evaluate(f, i));
            }
            let total = items.len() as i64;
            let start = ((page.max(1) - 1) * if limit > 0 { limit } else { 15 }) as usize;
            let items: Vec<Value> = if limit < 0 { items } else { items.into_iter().skip(start).take(limit as usize).collect() };
            let pagination = vuuut_core::models::pagination_json(page, if limit > 0 { limit } else { 15 }, total);
            Ok((Value::Array(items), pagination))
        }
        "tiers" => {
            let (items, total) =
                repos::tiers::browse_public(&deps.pool, filter_expr.as_ref(), order, limit, page).await?;
            let pagination =
                vuuut_core::models::pagination_json(page, if limit > 0 { limit } else { 15 }, total);
            Ok((Value::Array(items), pagination))
        }
        "newsletters" => {
            let (items, total) =
                repos::tiers::browse_newsletters_public(&deps.pool, filter_expr.as_ref(), order, limit, page)
                    .await?;
            let pagination =
                vuuut_core::models::pagination_json(page, if limit > 0 { limit } else { 15 }, total);
            Ok((Value::Array(items), pagination))
        }
        "products" => browse_products(deps, filter_expr.as_ref(), order, limit, page).await,
        "collections" => browse_collections(deps, filter_expr.as_ref(), limit, page).await,
        "listings" | "listing_categories" | "listing_places" => browse_directory(deps, resource, filter_expr.as_ref(), order, limit, page).await,
        "courses" | "course_categories" => browse_courses(deps, resource, filter_expr.as_ref(), order, limit, page).await,
        "services" | "service_categories" | "booking_staff" => browse_booking(deps, resource, filter_expr.as_ref(), limit, page).await,
        "events" | "event_calendars" => browse_events(deps, resource, filter_expr.as_ref(), limit, page).await,
        "jobs" | "job_categories" | "companies" => browse_jobs(deps, resource, filter_expr.as_ref(), order, limit, page).await,
        "properties" | "property_types" | "agents" | "property_cities" => browse_properties(deps, resource, filter_expr.as_ref(), order, limit, page).await,
        "community_posts" | "community_members" | "community_groups" | "community_tags" => browse_community(deps, resource, filter_expr.as_ref(), order, limit, page).await,
        "forms" => browse_forms(deps, filter_expr.as_ref(), limit, page).await,
        "ims_programs" | "ims_departments" | "ims_staff" | "ims_institute" => browse_institute(deps, resource, filter_expr.as_ref(), limit, page).await,
        "notices" | "notice_categories" | "notice_boards" => browse_notices(deps, resource, filter_expr.as_ref(), limit, page).await,
        "forum_topics" | "forum_boards" | "forum_categories" | "forum_members" | "forum_tags" => browse_forums(deps, resource, filter_expr.as_ref(), order, limit, page, member_status).await,
        "podcasts" | "episodes" | "podcast_people" => browse_podcast(deps, resource, filter_expr.as_ref(), order, limit, page, member_status).await,
        "reviews" | "review_summary" | "testimonials" | "calendars" | "calendar_entries" | "ims_calendar" | "maps" | "map_places" | "people" => browse_tools(deps, resource, filter_expr.as_ref(), limit, page).await,
        "projects" | "project_categories" | "portfolio_services" | "clients" | "team_members" | "resume" | "skills" => browse_portfolio(deps, resource, filter_expr.as_ref(), order, limit, page).await,
        _ => Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, limit.max(1), 0))),
    }
}

/// `{{#get "products"}}`: the store's active products, newest first, as the
/// storefront would list them. Nothing at all while the store is switched
/// off, so a theme's `{{else}}` shows instead.
///
/// Each product is [`vuuut_db::repos::ecom::card_json`]: `title`, `url`,
/// `excerpt`, `vendor`, `product_type`, `tags`, `meta`, `image`, `price`
/// (formatted, `"Free"` at zero), `on_sale`, `sold_out`, `demo_url`, …,
/// plus `collections`: the handles of the published collections it is in.
///
/// `filter` is NQL over those fields; `order` takes `price asc|desc`,
/// `title asc`, `featured` or (default) newest.
async fn browse_products(
    deps: &HelperDeps,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    let per_page = if limit > 0 { limit } else { 15 };
    let order = order.unwrap_or("").to_ascii_lowercase();
    let sort = match order.trim() {
        "price asc" | "price" => "price_asc",
        "price desc" => "price_desc",
        "title asc" | "title" => "title",
        "featured" | "featured desc" => "newest",
        _ => "newest",
    };
    let Some(all) = catalogue::products(deps, sort).await? else {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    };
    let mut items: Vec<&Value> = all.iter().collect();
    if order.starts_with("featured") {
        // stable: featured first, newest order kept within each group
        items.sort_by_key(|i| !i["featured"].as_bool().unwrap_or(false));
    }
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 {
        items.into_iter().cloned().collect()
    } else {
        items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).cloned().collect()
    };
    Ok((Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total)))
}

/// `{{#get "collections"}}`: the store's published collections in their
/// admin order, each with `title`, `handle`/`slug`, `description`, `url`,
/// `feature_image` (its own, else its first product's), `product_count`,
/// `parent` (its department's handle, '' at the top), `top_level` and
/// `children_count`. Nothing while the store is off. `filter` is NQL over
/// those fields, e.g. `product_count:>0`, `top_level:true` (departments
/// only) or `parent:kids` (the collections under Kids).
async fn browse_collections(
    deps: &HelperDeps,
    filter: Option<&vuuut_nql::Expr>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    let per_page = if limit > 0 { limit } else { 15 };
    let Some(all) = catalogue::collections(deps).await? else {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    };
    let mut items: Vec<&Value> = all.iter().collect();
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 {
        items.into_iter().cloned().collect()
    } else {
        items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).cloned().collect()
    };
    Ok((Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total)))
}

/// The store's products and collections as `{{#get}}` sees them, built once
/// and kept until something that changes pages is written
/// ([`vuuut_db::content::generation`] moves: product, variant, collection,
/// setting and order writes all bump it) or 30 seconds pass. A store
/// homepage asks for products or collections ten times or more; each build
/// reads every product, variant and collection, so rebuilding per call made
/// such pages take seconds.
mod catalogue {
    use super::*;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    use vuuut_core::ecom as rules;
    use vuuut_db::repos::ecom as repo;

    const MAX_AGE: Duration = Duration::from_secs(30);

    /// `None` while the store is switched off.
    type List = Option<Arc<Vec<Value>>>;

    struct Built {
        generation: u64,
        pool: usize,
        at: Instant,
        products: std::collections::HashMap<&'static str, List>,
        collections: Option<List>,
    }

    static CACHE: Mutex<Option<Built>> = Mutex::new(None);

    /// The cache slot for this pool and generation, emptied when stale.
    fn with<R>(deps: &HelperDeps, f: impl FnOnce(&mut Built) -> R) -> R {
        let generation = vuuut_db::content::generation();
        let pool = Arc::as_ptr(&deps.pool) as usize;
        let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        let fresh = guard.as_ref().is_some_and(|b| b.generation == generation && b.pool == pool && b.at.elapsed() < MAX_AGE);
        if !fresh {
            *guard = Some(Built { generation, pool, at: Instant::now(), products: Default::default(), collections: None });
        }
        f(guard.as_mut().expect("just set"))
    }

    async fn settings(deps: &HelperDeps) -> vuuut_core::Result<rules::Settings> {
        let stored: std::collections::HashMap<String, String> =
            vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
        Ok(rules::Settings::read(|k| stored.get(k).cloned()))
    }

    /// Every active product as [`repo::card_json`] plus `collections`
    /// (handles of the published collections it is in) and `add_url`, in
    /// `sort` order (`newest`, `price_asc`, `price_desc`, `title`).
    pub(super) async fn products(deps: &HelperDeps, sort: &'static str) -> vuuut_core::Result<List> {
        if let Some(hit) = with(deps, |b| b.products.get(sort).cloned()) {
            return Ok(hit);
        }
        let generation = vuuut_db::content::generation();
        let settings = settings(deps).await?;
        let built: List = if !settings.enabled {
            None
        } else {
            let paths = rules::Paths::from_settings(&settings);
            let browse = repo::ProductBrowse { status: Some("active"), sort, limit: 1000, ..Default::default() };
            let (products, _) = repo::browse_products(&deps.pool, &browse).await?;
            let ids: Vec<String> = products.iter().map(|p| p.id.clone()).collect();
            let variants = repo::variants_for(&deps.pool, &ids).await;
            // product id → handles of the published collections it is in, so a
            // theme can ask for `filter="collections:themes"`
            let mut member_of: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
            let published: Vec<repo::Collection> = repo::collections(&deps.pool).await.into_iter().filter(|c| c.published != 0).collect();
            let in_each = repo::collections_product_ids(&deps.pool, &published, true).await;
            for c in &published {
                for id in in_each.get(&c.id).into_iter().flatten() {
                    member_of.entry(id.clone()).or_default().push(c.handle.clone());
                }
            }
            let add_url = vuuut_core::url::base(&paths.public_path("/shop/cart/add/"));
            let items: Vec<Value> = products
                .iter()
                .map(|p| {
                    let vs = variants.get(&p.id).map(Vec::as_slice).unwrap_or_default();
                    let url = vuuut_core::url::base(&paths.public_path(&format!("/shop/products/{}/", p.handle)));
                    let mut j = repo::card_json(p, vs, &settings, &url);
                    j["collections"] = json!(member_of.get(&p.id).cloned().unwrap_or_default());
                    j["add_url"] = json!(add_url);
                    j
                })
                .collect();
            Some(Arc::new(items))
        };
        // keep it only if nothing was written while it was being built
        if vuuut_db::content::generation() == generation {
            with(deps, |b| {
                b.products.insert(sort, built.clone());
            });
        }
        Ok(built)
    }

    /// The published collections in admin order, each with `title`,
    /// `handle`/`slug`, `description`, `url`, `feature_image`,
    /// `product_count`, `parent`, `top_level` and `children_count`.
    pub(super) async fn collections(deps: &HelperDeps) -> vuuut_core::Result<List> {
        if let Some(hit) = with(deps, |b| b.collections.clone()) {
            return Ok(hit);
        }
        let generation = vuuut_db::content::generation();
        let settings = settings(deps).await?;
        let built: List = if !settings.enabled {
            None
        } else {
            let paths = rules::Paths::from_settings(&settings);
            let all: Vec<repo::Collection> = repo::collections(&deps.pool).await.into_iter().filter(|c| c.published != 0).collect();
            let in_each = repo::collections_product_ids(&deps.pool, &all, true).await;
            // the first product of each collection without its own image, read in one go
            let firsts: Vec<String> = all.iter().filter(|c| c.image.is_empty()).filter_map(|c| in_each.get(&c.id).and_then(|ids| ids.first()).cloned()).collect();
            let first_images: std::collections::HashMap<String, String> =
                repo::products_by_ids(&deps.pool, &firsts).await.into_iter().map(|p| (p.id.clone(), p.first_image().unwrap_or_default())).collect();
            let none: Vec<String> = Vec::new();
            let items: Vec<Value> = all
                .iter()
                .map(|c| {
                    let ids = in_each.get(&c.id).unwrap_or(&none);
                    let image = if c.image.is_empty() { ids.first().and_then(|id| first_images.get(id)).cloned().unwrap_or_default() } else { c.image.clone() };
                    json!({
                        "id": c.id,
                        "title": c.title,
                        "handle": c.handle,
                        "slug": c.handle,
                        "description": c.description,
                        "feature_image": if image.is_empty() { Value::Null } else { json!(image) },
                        "product_count": ids.len(),
                        "url": vuuut_core::url::base(&paths.public_path(&format!("/shop/collections/{}/", c.handle))),
                        "parent": all.iter().find(|p| !c.parent_id.is_empty() && p.id == c.parent_id).map(|p| p.handle.clone()).unwrap_or_default(),
                        "top_level": c.parent_id.is_empty(),
                        "children_count": all.iter().filter(|x| x.parent_id == c.id).count(),
                    })
                })
                .collect();
            Some(Arc::new(items))
        };
        if vuuut_db::content::generation() == generation {
            with(deps, |b| b.collections = Some(built.clone()));
        }
        Ok(built)
    }
}

/// The public directory for themes. Nothing while the directory is off.
///
/// * `listings` — visible listings, as `vuuut_db::repos::directory::listing_json`
///   (`title`, `url`, `feature_image`, `summary`, `category.slug`, `place.slug`,
///   `price_signs`, `hours`, …). `order`: `featured` (default: featured first,
///   then newest), `newest`, `title asc`, `views desc`.
/// * `listing_categories` — categories with `count` (visible listings),
///   `url`, `feature_image`; empty ones too, so filter `count:>0` to hide them.
/// * `listing_places` — the towns listings are in: `name`, `slug`, `count`,
///   `url`, `feature_image` (a picture from one of its listings).
///
/// `filter` is NQL over those fields, e.g. `featured:true`,
/// `category.slug:cafes`, `place.slug:lisbon`.
async fn browse_directory(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_core::directory as rules;
    use vuuut_db::repos::directory as repo;

    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let settings = rules::Settings::read(|k| stored.get(k).cloned());
    if !settings.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let now = vuuut_core::dates::now_db();
    let cats = repo::categories(&deps.pool).await?;
    let mut items: Vec<Value> = match resource {
        "listing_categories" => {
            let counts: std::collections::HashMap<String, i64> = repo::category_counts(&deps.pool, &now).await.into_iter().collect();
            cats.iter().map(|c| repo::category_json(&settings, c, counts.get(&c.id).copied().unwrap_or(0))).collect()
        }
        "listing_places" => repo::places(&deps.pool, &now)
            .await
            .iter()
            .map(|(name, n, img)| repo::place_json(&settings, name, *n, Some(img)))
            .collect(),
        _ => {
            let (rows, _) = repo::browse(&deps.pool, &repo::Browse { visible_at: Some(&now), limit: 500, ..Default::default() }).await?;
            let mut rows = rows;
            match order.unwrap_or("").trim().to_ascii_lowercase().as_str() {
                "newest" | "published_at desc" => rows.sort_by(|a, b| b.published_at.cmp(&a.published_at)),
                "title" | "title asc" => rows.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase())),
                "views desc" | "popular" => rows.sort_by(|a, b| b.views.cmp(&a.views)),
                _ => {}
            }
            rows.iter().map(|l| repo::listing_json(&settings, l, &cats)).collect()
        }
    };
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 {
        items
    } else {
        items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).collect()
    };
    Ok((Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total)))
}

/// The booking pages for themes. Nothing while booking is off.
///
/// * `services` — bookable services as `vuuut_db::repos::booking::service_json`
///   (`name`, `url`, `book_url`, `feature_image`, `summary`, `duration`,
///   `price_label`, `free`, `group`, `category.slug`, `staff`, `featured`…).
/// * `service_categories` — categories with `count` and their `services`.
/// * `booking_staff` — the team: `name`, `title`, `photo`, `bio`, `url`,
///   `services`, `hours`.
async fn browse_booking(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, limit: i64, page: i64) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::booking as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::booking::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let services = repo::services(&deps.pool, true).await;
    let staff = repo::staff(&deps.pool, true).await;
    let cats = repo::categories(&deps.pool).await;
    let links = repo::links(&deps.pool).await;
    let people_for = |sid: &str| -> Vec<&repo::Staff> {
        let l: Vec<&String> = links.iter().filter(|(s, _)| s == sid).map(|(_, p)| p).collect();
        staff.iter().filter(|p| l.is_empty() || l.contains(&&p.id)).collect()
    };
    let mut items: Vec<Value> = match resource {
        "booking_staff" => staff.iter().map(|p| {
            let offered: Vec<&repo::Service> = services.iter().filter(|v| people_for(&v.id).iter().any(|x| x.id == p.id)).collect();
            repo::staff_json(&s, p, &offered)
        }).collect(),
        "service_categories" => cats.iter().map(|c| {
            let list: Vec<Value> = services.iter().filter(|v| v.category_id.as_deref() == Some(c.id.as_str())).map(|v| repo::service_json(&s, v, &cats, &people_for(&v.id))).collect();
            let mut j = repo::category_json(&s, c, list.len());
            j["services"] = Value::Array(list);
            j
        }).collect(),
        _ => services.iter().map(|v| repo::service_json(&s, v, &cats, &people_for(&v.id))).collect(),
    };
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 { items } else { items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).collect() };
    Ok((Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total)))
}

/// The site's forms (Tools → Forms), so a theme can put one on any page —
/// a quote request in a hero, say — without a post to hold it: `id`,
/// `name`, `fields` (how many) and `embed`, the form card's placeholder,
/// which the renderer swaps for the live form with a fresh token exactly as
/// it does in a post. Use it unescaped: `{{{embed}}}`. Closed forms are left
/// out. Filter by name, e.g. `filter="name:'Free estimate'"`.
async fn browse_forms(deps: &HelperDeps, filter: Option<&vuuut_nql::Expr>, limit: i64, page: i64) -> vuuut_core::Result<(Value, Value)> {
    let items: Vec<Value> = vuuut_db::repos::forms::list(&deps.pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|f| f.status == "active")
        .filter_map(|f| {
            let embed = crate::lexical::form_placeholder(&f.id)?;
            Some(json!({ "id": f.id, "name": f.name, "fields": f.fields.len(), "embed": embed }))
        })
        .collect();
    Ok(page_of(items, filter, limit, page))
}

/// The forums for themes: only what the visitor in hand may read (public
/// forums, plus members-only and paid ones for members who qualify), and
/// nothing while the forums are off or the whole board is members-only and
/// nobody is signed in.
///
/// * `forum_topics` — published topics, newest activity first (`order`:
///   `new`, `top`, `views`), announcements included: `title`, `url`,
///   `excerpt`, `tags` (`name`, `url`), `replies`, `views`, `likes`,
///   `posts`, `sticky`, `announcement`, `locked`, `solved`, `hot`, `ago`,
///   `last_ago`, `created_at`, `last_post_at`, `forum` (`name`, `slug`,
///   `url`, `icon`, `tint`), `author` and `last` (`name`, `username`,
///   `avatar` or `initials` and `tint`, `url`, `title`) and `participants`
///   (up to five people). Filter with NQL, e.g. `filter="solved:true"`,
///   `filter="forum.slug:help"`, `filter="announcement:false"`.
/// * `forum_boards` — forums (not categories): `name`, `slug`, `url`,
///   `description`, `icon`, `tint`, `topics`, `posts`, `qa`, `locked`,
///   `restricted`, `category` (`name`, `slug`, `tint`), `last` (`title`,
///   `url`, `ago`, `by`).
/// * `forum_categories` — top-level categories with their `forums` (as
///   above) and summed `topics` / `posts`.
/// * `forum_members` — active members, most liked first (`order="new"` for
///   the newest, `order="posts"` for the most posts): `name`, `username`,
///   `url`, `avatar`/`initials`/`tint`, `title`, `moderator`, `posts`,
///   `topics`, `likes`, `solutions`, `joined_ago`, `online`.
/// * `forum_tags` — popular tags: `tag`, `count`, `url`.
async fn browse_forums(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, order: Option<&str>, limit: i64, page: i64, member_status: Option<&str>) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_core::forums as rules;
    use vuuut_db::repos::forums as repo;
    use std::collections::HashMap;
    let per_page = if limit > 0 { limit } else { 15 };
    let empty = || Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    let stored: HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = rules::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled || (s.visibility == "members" && member_status.is_none()) {
        return empty();
    }
    let link = |p: &str| vuuut_core::url::base(&s.paths.public_path(p));
    let viewer = rules::Viewer::new(member_status, false, false);
    let tree = repo::all_forums(&deps.pool).await;
    let can_read = |f: &repo::Forum| {
        let mut cur = Some(f);
        let mut hops = 0;
        while let Some(x) = cur {
            if !x.access().allows(&viewer) {
                return false;
            }
            hops += 1;
            if hops > 8 {
                break;
            }
            cur = x.parent_id.as_ref().and_then(|p| tree.iter().find(|y| &y.id == p));
        }
        true
    };
    let readable: Vec<String> = tree.iter().filter(|f| !f.is_category() && can_read(f)).map(|f| f.id.clone()).collect();
    let now = chrono::Utc::now();
    let ago = |t: &str| repo::parse_time(t).map(|d| vuuut_core::community::ago(d, now)).unwrap_or_default();
    let tint_of = |name: &str| {
        let n: u32 = name.bytes().map(u32::from).sum();
        rules::TINTS[(n as usize) % rules::TINTS.len()]
    };
    let online_since = vuuut_core::dates::to_db_string(&(now - chrono::Duration::minutes(15)));
    let person = |p: &repo::Profile| {
        json!({
            "name": p.display_name,
            "username": p.username,
            "url": link(&format!("/forums/u/{}/", p.username)),
            "avatar": p.avatar,
            "initials": vuuut_core::community::initials(&p.display_name),
            "tint": tint_of(&p.username),
            "title": p.title,
            "moderator": p.moderator(),
            "posts": p.post_count,
            "topics": p.topic_count,
            "likes": p.likes_received,
            "solutions": p.solutions,
            "joined_ago": ago(&p.created_at),
            "online": p.last_seen_at.as_deref().is_some_and(|t| t >= online_since.as_str()),
        })
    };
    let category_of = |f: &repo::Forum| -> Option<&repo::Forum> {
        let mut cur = f.parent_id.as_ref().and_then(|p| tree.iter().find(|y| &y.id == p));
        while let Some(x) = cur {
            if x.is_category() {
                return Some(x);
            }
            cur = x.parent_id.as_ref().and_then(|p| tree.iter().find(|y| &y.id == p));
        }
        None
    };
    let board = |f: &repo::Forum, topics: &HashMap<String, repo::Topic>, people: &HashMap<String, repo::Profile>| {
        let last = f.last_topic_id.as_ref().and_then(|id| topics.get(id)).map(|t| {
            json!({
                "title": t.title,
                "url": f.last_post_id.as_deref().map(|p| link(&format!("/forums/p/{p}/"))).unwrap_or_else(|| link(&format!("/forums/t/{}/", t.slug))),
                "ago": ago(f.last_post_at.as_deref().unwrap_or("")),
                "by": f.last_member_id.as_ref().and_then(|m| people.get(m)).map(person),
            })
        });
        json!({
            "name": f.name,
            "slug": f.slug,
            "url": link(&format!("/forums/f/{}/", f.slug)),
            "description": f.description,
            "icon": f.icon,
            "glyph": if f.icon.is_empty() { vuuut_core::community::initials(&f.name).chars().take(1).collect::<String>() } else { f.icon.clone() },
            "tint": if f.tint.is_empty() { "blue" } else { f.tint.as_str() },
            "topics": f.topic_count,
            "posts": f.post_count,
            "qa": f.qa(),
            "locked": f.locked != 0,
            "restricted": f.access().badge(),
            "category": category_of(f).map(|c| json!({ "name": c.name, "slug": c.slug, "tint": c.tint })),
            "last": last,
        })
    };
    let items: Vec<Value> = match resource {
        "forum_tags" => repo::popular_tags(&deps.pool, &readable, 30)
            .await
            .into_iter()
            .map(|(t, n)| json!({ "tag": t, "count": n, "url": link(&format!("/forums/tags/{t}/")) }))
            .collect(),
        "forum_members" => {
            let o = match order {
                Some("new") => "new",
                Some("posts") => "posts",
                _ => "likes",
            };
            let (mut list, _) = repo::profiles(&deps.pool, &repo::Browse { order: o, status: Some("active"), limit: 200, ..Default::default() }).await;
            match o {
                "likes" => list.sort_by(|a, b| (b.likes_received, b.post_count).cmp(&(a.likes_received, a.post_count))),
                "posts" => list.sort_by(|a, b| b.post_count.cmp(&a.post_count)),
                _ => {}
            }
            list.iter().map(person).collect()
        }
        "forum_boards" | "forum_categories" => {
            let ids: Vec<String> = tree.iter().filter_map(|f| f.last_topic_id.clone()).collect();
            let topics = repo::topics_by_ids(&deps.pool, &ids).await;
            let pids: Vec<String> = tree.iter().filter_map(|f| f.last_member_id.clone()).collect();
            let people = repo::profiles_by_ids(&deps.pool, &pids).await;
            let forums: Vec<&repo::Forum> = tree.iter().filter(|f| !f.is_category() && readable.contains(&f.id)).collect();
            if resource == "forum_boards" {
                forums.iter().map(|f| board(f, &topics, &people)).collect()
            } else {
                tree.iter()
                    .filter(|c| c.is_category() && c.parent_id.is_none() && can_read(c))
                    .filter_map(|c| {
                        let inside: Vec<&&repo::Forum> = forums.iter().filter(|f| category_of(f).map(|x| x.id.as_str()) == Some(c.id.as_str())).collect();
                        if inside.is_empty() {
                            return None;
                        }
                        Some(json!({
                            "name": c.name,
                            "slug": c.slug,
                            "description": c.description,
                            "icon": c.icon,
                            "tint": if c.tint.is_empty() { "blue" } else { c.tint.as_str() },
                            "url": format!("{}#c-{}", link("/forums/"), c.slug),
                            "topics": inside.iter().map(|f| f.topic_count).sum::<i64>(),
                            "posts": inside.iter().map(|f| f.post_count).sum::<i64>(),
                            "forums": inside.iter().map(|f| board(f, &topics, &people)).collect::<Vec<_>>(),
                        }))
                    })
                    .collect()
            }
        }
        _ => {
            let o = match order {
                Some("new") => "new",
                Some("top") => "top",
                Some("views") => "views",
                _ => "latest",
            };
            // Enough rows for the page asked for, and for a filter to
            // narrow, without reading the whole board.
            let want = (per_page * page.max(1)).clamp(1, 60) + if filter.is_some() { 120 } else { 0 };
            let (topics, _) = repo::topics(&deps.pool, &repo::TopicQuery { forum_ids: Some(&readable), order: o, limit: want, ..Default::default() }).await;
            let first: Vec<String> = topics.iter().filter_map(|t| t.first_post_id.clone()).collect();
            let posts = repo::posts_by_ids(&deps.pool, &first).await;
            let mut who: Vec<String> = topics.iter().flat_map(|t| [Some(t.member_id.clone()), t.last_member_id.clone()]).flatten().collect();
            let mut parts: HashMap<String, Vec<String>> = HashMap::new();
            for t in topics.iter().take(24) {
                let ids = repo::participant_ids(&deps.pool, &t.id).await;
                who.extend(ids.iter().cloned());
                parts.insert(t.id.clone(), ids);
            }
            let people = repo::profiles_by_ids(&deps.pool, &who).await;
            let hot_since = vuuut_core::dates::to_db_string(&(now - chrono::Duration::days(3)));
            topics
                .iter()
                .filter_map(|t| {
                    let f = tree.iter().find(|f| f.id == t.forum_id)?;
                    let author = people.get(&t.member_id);
                    let mut participants: Vec<Value> = Vec::new();
                    if let Some(a) = author {
                        participants.push(person(a));
                    }
                    for id in parts.get(&t.id).map(Vec::as_slice).unwrap_or(&[]) {
                        if participants.len() >= 5 || id == &t.member_id {
                            continue;
                        }
                        if let Some(p) = people.get(id) {
                            participants.push(person(p));
                        }
                    }
                    let body = t.first_post_id.as_ref().and_then(|id| posts.get(id)).map(|p| {
                        // Line by line, so "platform.\nWhat's" reads as two sentences.
                        let flat = p.body.split('\n').map(rules::plain_text).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
                        if flat.chars().count() > 220 { format!("{}…", flat.chars().take(220).collect::<String>().trim_end()) } else { flat }
                    }).unwrap_or_default();
                    Some(json!({
                        "id": t.id,
                        "title": t.title,
                        "slug": t.slug,
                        "url": link(&format!("/forums/t/{}/", t.slug)),
                        "last_url": t.last_post_id.as_deref().map(|p| link(&format!("/forums/p/{p}/"))).unwrap_or_else(|| link(&format!("/forums/t/{}/", t.slug))),
                        "excerpt": body,
                        "tags": t.tags().iter().map(|g| json!({ "name": g, "url": link(&format!("/forums/tags/{g}/")) })).collect::<Vec<_>>(),
                        "replies": t.reply_count,
                        "posts": t.reply_count + 1,
                        "views": t.view_count,
                        "likes": t.like_count,
                        "sticky": t.sticky == 1,
                        "announcement": t.sticky == 2,
                        "locked": t.locked != 0,
                        "solved": t.solved_post_id.is_some(),
                        "hot": t.last_post_at.as_str() >= hot_since.as_str() && t.reply_count >= 5,
                        "ago": ago(&t.created_at),
                        "last_ago": ago(&t.last_post_at),
                        "created_at": t.created_at,
                        "last_post_at": t.last_post_at,
                        "forum": board(f, &HashMap::new(), &HashMap::new()),
                        "author": author.map(person),
                        "last": t.last_member_id.as_ref().and_then(|m| people.get(m)).map(person),
                        "participants": participants,
                    }))
                })
                .collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The community for themes: only what anyone may read, so nothing at all
/// while it is off or open to signed-in members only.
///
/// * `community_posts` — published posts, newest first, outside any group or
///   in public groups, by active members, as
///   `vuuut_db::repos::community::post_json`: `body_html`, `excerpt`,
///   `image`, `likes`, `comments`, `ago`, `url`, `author` (`name`, `handle`,
///   `avatar` or `initials` and `tint`, `url`), `group`. `order="popular"`
///   puts the most-liked first.
/// * `community_members` — active members, most-followed first (`order="new"`
///   for the newest): `name`, `handle`, `headline`, `avatar`, `followers`…
/// * `community_groups` — listed groups (not hidden), featured and biggest
///   first: `name`, `description`, `cover`, `private`, `members`, `url`.
/// * `community_tags` — trending #tags of the last two weeks: `tag`,
///   `count`, `url`.
async fn browse_community(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, order: Option<&str>, limit: i64, page: i64) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::community as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::community::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled || s.visibility != "public" {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let items: Vec<Value> = match resource {
        "community_members" => {
            let o = if order == Some("new") { "new" } else { "popular" };
            let (list, _) = repo::profiles(&deps.pool, &repo::Browse { order: o, status: Some("active"), limit: 200, ..Default::default() }).await;
            list.iter().map(|p| repo::profile_json(&s, p)).collect()
        }
        "community_groups" => repo::groups(&deps.pool, None, true, None).await.iter().filter(|g| g.privacy != "hidden").map(|g| repo::group_json(&s, g)).collect(),
        "community_tags" => {
            let base = vuuut_core::url::base(&s.paths.public_path("/community/"));
            repo::trending_tags(&deps.pool, 14, 20).await.into_iter().map(|(t, n)| serde_json::json!({ "tag": t, "count": n, "url": format!("{base}?tag={}", vuuut_core::social_media::encode(&t)) })).collect()
        }
        _ => {
            let public = repo::public_group_ids(&deps.pool).await;
            let mut posts = repo::feed(&deps.pool, &repo::Feed { visible_groups: Some(&public), limit: 200, ..Default::default() }).await;
            if order == Some("popular") {
                posts.sort_by(|a, b| (b.like_count + b.comment_count).cmp(&(a.like_count + a.comment_count)));
            }
            let ids: Vec<String> = posts.iter().map(|p| p.member_id.clone()).collect();
            let authors = repo::profiles_by_ids(&deps.pool, &ids).await;
            let groups = repo::groups(&deps.pool, None, false, None).await;
            posts.iter()
                .filter_map(|p| {
                    let a = authors.get(&p.member_id).filter(|a| a.active())?;
                    let g = p.group_id.as_deref().and_then(|id| groups.iter().find(|g| g.id == id));
                    Some(repo::post_json(&s, p, Some(a), g))
                })
                .collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The property catalogue for themes. Nothing while it is off.
///
/// * `properties` — published listings (sold and let ones only when the
///   catalogue shows them), newest first, as
///   `vuuut_db::repos::properties::property_json`: `title`, `url`, `price`,
///   `badge`, `for_sale`/`for_rent`, `feature_image`, `images`,
///   `bedrooms`, `baths`, `area_label`, `type.slug`, `agent`, `location`,
///   `city`, `featured`, `new`, `open_houses`… `order`: `featured` (featured
///   first), `price` (lowest first), `-price` (highest first). Filter with
///   NQL, e.g. `filter="featured:true"`, `filter="purpose:rent"`,
///   `filter="type.slug:house"` or `filter="city:Portland"`.
/// * `property_types` — types with `count` (published listings) and `url`.
/// * `agents` — active agents with `count` (their listings), `photo` or
///   `initials`, `url`; contact details only when the site shows them.
/// * `property_cities` — places with listings: `name`, `count`, `url`.
async fn browse_properties(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, order: Option<&str>, limit: i64, page: i64) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::properties as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::properties::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let types = repo::types(&deps.pool).await;
    let items: Vec<Value> = match resource {
        "property_types" => {
            let counts = repo::type_counts(&deps.pool, true).await;
            types.iter().map(|t| repo::type_json(&s, t, counts.get(&t.id).copied().unwrap_or(0))).collect()
        }
        "agents" => {
            let counts = repo::agent_counts(&deps.pool).await;
            repo::agents(&deps.pool, true).await.iter().filter(|a| a.is_active()).map(|a| repo::agent_json(&s, a, counts.get(&a.id).copied().unwrap_or(0))).collect()
        }
        "property_cities" => {
            let base = vuuut_core::url::base(&s.paths.public_path("/properties/"));
            repo::cities(&deps.pool).await.into_iter().map(|(name, n)| serde_json::json!({ "name": name, "count": n, "url": format!("{base}?city={}", vuuut_core::social_media::encode(&name)) })).collect()
        }
        _ => {
            let agents = repo::agents(&deps.pool, true).await;
            // The catalogue's own sorts: "" is featured first.
            let sort = match order { Some("featured") => "", Some("price") => "price_asc", Some("-price") => "price_desc", _ => "newest" };
            let (list, _) = repo::browse(&deps.pool, &repo::Browse { public: true, show_sold: s.show_sold, sort, limit: 500, ..Default::default() }).await?;
            list.iter().map(|p| repo::property_json(&s, p, &types, &agents)).collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The job board for themes. Nothing while the board is off.
///
/// * `jobs` — jobs visitors can see today, newest first (featured first with
///   `order="featured"`), as `vuuut_db::repos::jobs::job_json`: `title`,
///   `url`, `company.name`/`logo`/`initials`/`hue`, `category.slug`, `tint`,
///   `location`, `workplace` (`onsite`, `hybrid`, `remote`), `types`,
///   `salary`, `salary_short`, `level`, `featured`, `new`, `filled`, `posted`,
///   `skills`… Filter with NQL, e.g. `filter="featured:true"`,
///   `filter="workplace:remote"`, `filter="category.slug:design"` or
///   `filter="company.slug:lumen-health"`.
/// * `job_categories` — categories with `count` (open jobs) and `url`.
///   `order="count"` puts the busiest first.
/// * `companies` — active companies with `open_jobs`, `logo` or `initials` and
///   `hue`, `url`. `order="open"` puts the ones hiring most first; featured
///   companies come first otherwise.
async fn browse_jobs(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, order: Option<&str>, limit: i64, page: i64) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::jobs as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::jobs::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let categories = repo::categories(&deps.pool).await;
    let items: Vec<Value> = match resource {
        "job_categories" => {
            let counts = repo::category_counts(&deps.pool, true).await;
            let mut cats: Vec<(&repo::Category, i64)> = categories.iter().map(|c| (c, counts.get(&c.id).copied().unwrap_or(0))).collect();
            if order == Some("count") {
                cats.sort_by(|a, b| b.1.cmp(&a.1));
            }
            cats.into_iter().map(|(c, n)| repo::category_json(&s, c, n)).collect()
        }
        "companies" => {
            let counts = repo::company_counts(&deps.pool, true).await;
            let mut cos: Vec<(repo::Company, i64)> = repo::companies(&deps.pool, true).await.into_iter().filter(|c| c.is_active()).map(|c| { let n = counts.get(&c.id).copied().unwrap_or(0); (c, n) }).collect();
            if order == Some("open") {
                cos.sort_by(|a, b| b.1.cmp(&a.1));
            } else {
                cos.sort_by_key(|(c, _)| c.featured == 0);
            }
            cos.iter().map(|(c, n)| repo::company_json(&s, c, *n)).collect()
        }
        _ => {
            let companies = repo::companies(&deps.pool, false).await;
            let (mut jobs, _) = repo::browse(&deps.pool, &repo::Browse { public: true, hide_filled: s.hide_filled, limit: 500, ..Default::default() }).await?;
            if order == Some("featured") {
                jobs.sort_by_key(|j| !j.is_featured());
            }
            jobs.iter()
                .map(|j| {
                    let company = j.company_id.as_deref().and_then(|id| companies.iter().find(|c| c.id == id));
                    let category = j.category_id.as_deref().and_then(|id| categories.iter().find(|c| c.id == id));
                    repo::job_json(&s, j, company, category, &today)
                })
                .collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The institute for themes (Apps → Institute Management System). Nothing
/// while its website is off.
///
/// * `ims_programs` — public programs (`vuuut_db::repos::ims::program_json`):
///   `name`, `code`, `level`, `duration`, `fee`, `summary`, `url`,
///   `apply_url`, `admissions_open`, `department.slug`…
/// * `ims_departments` — with `head`, `programs` and `staff` counts.
/// * `ims_staff` — the listed staff, with `department.slug`.
/// * Notices moved to the Notice board tool: `{{#get "notices"}}` (below).
/// * `ims_calendar` — the academic calendar, which lives in Tools →
///   Calendars now (see [`browse_tools`]).
/// * `ims_institute` — one item: the institute itself
///   (`vuuut_db::repos::ims::institute_json`: `name`, `tagline`, `head`,
///   `established`, the `*_url`s…) plus headline `counts`, so a homepage can
///   show the head's message and the figures.
async fn browse_institute(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, limit: i64, page: i64) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::ims as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::ims::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let departments = repo::departments(&deps.pool).await;
    let dept = |id: Option<&str>| id.and_then(|i| departments.iter().find(|d| d.id == i));
    let items: Vec<Value> = match resource {
        "ims_departments" => {
            let programs = repo::programs(&deps.pool).await;
            let staff = repo::staff(&deps.pool).await;
            departments
                .iter()
                .map(|d| {
                    let p = programs.iter().filter(|x| x.is_public() && x.department_id.as_deref() == Some(d.id.as_str())).count() as i64;
                    let n = staff.iter().filter(|x| x.listed() && x.department_id.as_deref() == Some(d.id.as_str())).count() as i64;
                    let head = d.head_id.as_deref().and_then(|h| staff.iter().find(|x| x.id == h));
                    repo::department_json(&s, d, head, p, n)
                })
                .collect()
        }
        "ims_staff" if s.show_staff => repo::staff(&deps.pool).await.iter().filter(|p| p.listed()).map(|p| repo::staff_json(&s, p, dept(p.department_id.as_deref()))).collect(),
        "ims_staff" => Vec::new(),
        "ims_institute" => {
            let mut inst = repo::institute_json(&s);
            inst["counts"] = serde_json::json!(repo::headline_counts(&deps.pool).await);
            vec![inst]
        }
        _ => repo::programs(&deps.pool).await.iter().filter(|p| p.is_public()).map(|p| repo::program_json(&s, p, dept(p.department_id.as_deref()), 0)).collect(),
    };
    Ok(page_of(items, filter, limit, page))
}

/// Tools → Reviews, Calendars and Maps for themes.
///
/// * `reviews` — published reviews, featured first, as
///   `vuuut_core::reviews::review_json` (`author`, `initials`, `byline`,
///   `photo`, `rating`, `stars`, `stars_percent`, `title`, `body`,
///   `paragraphs`, `excerpt`, `source_label`, `verified`, `reply`,
///   `date_label`, `subject`, `subject_id`) plus `quote` (the body). Filter
///   with NQL: `filter="subject:site"`, `filter="rating:>=4+featured:true"`.
/// * `testimonials` — what Portfolio themes always read: reviews of the
///   business and of projects, the same fields plus `quote`.
/// * `review_summary` — scores: the business first (`subject:site`), then
///   each kind (`subject:course`, no `subject_id`), then each reviewed thing.
///   `average` ("4.8"), `count`, `count_label`, `percent`, `bars`.
/// * `calendars` — the public calendars, with `url`, `feed_url`, `count`.
/// * `calendar_entries` — what's coming up on the public calendars, soonest
///   first (repeats expanded), as `vuuut_core::calendars::item_json`:
///   `title`, `when`, `day`, `month`, `weekday`, `time`, `kind_label`,
///   `tint`, `location`, `url`, `calendar.slug`… Filter with
///   `filter="calendar.slug:term-dates"`.
/// * `ims_calendar` — the same, for the Institute app's academic calendar.
/// * `maps` — the live maps: `name`, `slug`, `places`, `address`,
///   `directions_url` (to the first place) and `embed` (`{{{embed}}}` draws it).
/// * `map_places` — every place on the live maps, with `map.slug`.
/// * `people` — Team & People: everyone shown, in their order, as
///   `vuuut_core::people::person_json`: `name`, `title`, `photo`,
///   `initials`, `bio_html`, `website`, `links` (`url`, `label`), `apps`.
///   Filter with `filter="apps:booking"`.
async fn browse_tools(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, limit: i64, page: i64) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::{calendars as cal_repo, maps as map_repo, reviews as rev_repo};
    let items: Vec<Value> = match resource {
        "reviews" | "testimonials" => {
            let rows = rev_repo::published(&deps.pool, None, None, false, 500).await;
            rows.iter()
                .filter(|r| resource == "reviews" || r.subject == "site" || r.subject == "project")
                .map(|r| {
                    let mut v = vuuut_core::reviews::review_json(&r.view());
                    v["quote"] = Value::String(r.body.clone());
                    v
                })
                .collect()
        }
        "review_summary" => {
            let rows = rev_repo::all_ratings(&deps.pool).await;
            let mut by_kind: std::collections::BTreeMap<String, Vec<i64>> = std::collections::BTreeMap::new();
            let mut by_one: std::collections::BTreeMap<(String, String), Vec<i64>> = std::collections::BTreeMap::new();
            for (subject, id, r) in rows {
                by_kind.entry(subject.clone()).or_default().push(r);
                if subject != "site" {
                    by_one.entry((subject, id)).or_default().push(r);
                }
            }
            let item = |subject: &str, id: &str, ratings: Vec<i64>| {
                let mut v = vuuut_core::reviews::Summary::of(ratings).json();
                v["subject"] = Value::String(subject.to_string());
                v["subject_id"] = Value::String(id.to_string());
                v
            };
            let mut out = vec![item("site", "", by_kind.remove("site").unwrap_or_default())];
            out.extend(by_kind.into_iter().map(|(k, r)| item(&k, "", r)));
            out.extend(by_one.into_iter().map(|((k, id), r)| item(&k, &id, r)));
            out
        }
        "calendars" => {
            let counts = cal_repo::entry_counts(&deps.pool).await;
            cal_repo::list(&deps.pool)
                .await?
                .iter()
                .filter(|c| c.is_public())
                .map(|c| {
                    serde_json::json!({
                        "id": c.id, "name": c.name, "slug": c.slug, "description": c.description, "tint": c.tint,
                        "url": vuuut_core::url::base(&format!("/calendars/{}/", c.slug)),
                        "feed_url": format!("{}{}", deps.site_origin.trim_end_matches('/'), vuuut_core::url::base(&format!("/calendars/{}.ics", c.slug))),
                        "count": counts.get(&c.id).copied().unwrap_or(0),
                    })
                })
                .collect()
        }
        "calendar_entries" | "ims_calendar" => {
            let tz: chrono_tz::Tz = vuuut_db::repos::settings::all(&deps.pool)
                .await?
                .into_iter()
                .find(|s| s.key == "timezone")
                .map(|s| s.value)
                .unwrap_or_default()
                .parse()
                .unwrap_or(chrono_tz::UTC);
            let today = chrono::Utc::now().with_timezone(&tz).date_naive();
            let cals: Vec<cal_repo::Calendar> = if resource == "ims_calendar" {
                cal_repo::of_app(&deps.pool, "ims").await.into_iter().collect()
            } else {
                cal_repo::list(&deps.pool).await?.into_iter().filter(|c| c.is_public()).collect()
            };
            let mut all: Vec<(vuuut_core::calendars::Item, String)> = Vec::new();
            for c in &cals {
                let url = vuuut_core::url::base(&format!("/calendars/{}/", c.slug));
                for i in cal_repo::items(&deps.pool, c, today, today + chrono::Duration::days(366), tz.name()).await {
                    all.push((i, url.clone()));
                }
            }
            all.sort_by(|a, b| (a.0.start, &a.0.time).cmp(&(b.0.start, &b.0.time)));
            all.truncate(500);
            all.iter().map(|(i, url)| vuuut_core::calendars::item_json(i, url)).collect()
        }
        "maps" => {
            let counts = map_repo::place_counts(&deps.pool).await;
            let mut out = Vec::new();
            for m in map_repo::list(&deps.pool).await?.into_iter().filter(|m| m.is_active()) {
                let first = if m.source == "places" { map_repo::places(&deps.pool, &m.id).await.into_iter().next() } else { None };
                out.push(serde_json::json!({
                    "id": m.id, "name": m.name, "slug": m.slug, "source": m.source,
                    "places": counts.get(&m.id).copied().unwrap_or(0),
                    "address": first.as_ref().map(|p| p.address.clone()).unwrap_or_default(),
                    "phone": first.as_ref().map(|p| p.phone.clone()).unwrap_or_default(),
                    "directions_url": first.as_ref().and_then(|p| p.pin()).map(|p| vuuut_core::maps::directions_url(p.lat, p.lng)),
                    "embed": vuuut_core::maps::placeholder(&m.slug).unwrap_or_default(),
                }));
            }
            out
        }
        "map_places" => {
            let mut out = Vec::new();
            for m in map_repo::list(&deps.pool).await?.into_iter().filter(|m| m.is_active() && m.source == "places") {
                for p in map_repo::places(&deps.pool, &m.id).await {
                    // An app's listing, property or venue reads from the app (0085).
                    let pin = if p.is_linked() { map_repo::linked_row(&deps.pool, &p.app, &p.item_id).await.and_then(|r| r.pin()) } else { p.pin() };
                    let Some(pin) = pin else { continue };
                    let p = if p.is_linked() {
                        map_repo::Place { title: pin.title.clone(), address: pin.address.clone(), phone: pin.phone.clone(), image: pin.image.clone(), category: pin.category.clone(), ..p }
                    } else {
                        p
                    };
                    out.push(serde_json::json!({
                        "id": p.id, "title": p.title, "address": p.address, "description": p.description, "url": p.url, "phone": p.phone,
                        "image": if p.image.is_empty() { Value::Null } else { Value::String(p.image.clone()) }, "category": p.category,
                        "latitude": pin.lat, "longitude": pin.lng, "directions_url": vuuut_core::maps::directions_url(pin.lat, pin.lng),
                        "map": { "name": m.name, "slug": m.slug },
                    }));
                }
            }
            out
        }
        "people" => vuuut_db::repos::people::views(&deps.pool).await.iter().map(vuuut_core::people::person_json).collect(),
        _ => Vec::new(),
    };
    Ok(page_of(items, filter, limit, page))
}

/// The notice boards for themes (Tools → Notice board). A site may run
/// several boards (Notices, Tenders, Recruitment…); hidden boards give
/// nothing.
///
/// * `notices` — public notices across the visible boards, pinned first then
///   newest, as `vuuut_db::repos::notices::notice_json`: `title`, `url`,
///   `summary`, `reference`, `date_label`, `day`, `month`, `pinned`,
///   `urgent`, `new`, `board.slug`, `board.name`, `category.name`, and
///   `files` — each with `name`, `ext_label`, `type` (pdf, doc, sheet…),
///   `size_label` and a download `url` — so a theme can offer the downloads
///   right on the list. Filter with NQL, e.g. `filter="board.slug:tenders"`,
///   `filter="category.slug:exams"` or `filter="has_files:true"`.
/// * `notice_categories` — with `count`, `url` and `board` (the board slug).
/// * `notice_boards` — visible boards with `name`, `slug`, `url`, `count`.
async fn browse_notices(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, limit: i64, page: i64) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::notices as repo;
    let boards: Vec<vuuut_core::notices::Board> = repo::boards(&deps.pool).await.into_iter().filter(|b| b.visible).collect();
    let items: Vec<Value> = match resource {
        "notice_boards" => {
            let counts = repo::board_counts(&deps.pool).await;
            boards.iter().map(|b| repo::board_json(b, counts.get(&b.id).copied())).collect()
        }
        "notice_categories" => {
            let counts = repo::category_counts(&deps.pool).await;
            let mut out = Vec::new();
            for b in &boards {
                for c in repo::categories(&deps.pool, Some(&b.id)).await {
                    out.push(repo::category_json(b, &c, counts.get(&c.id).copied()));
                }
            }
            out
        }
        _ => {
            let list = repo::latest_everywhere(&deps.pool, &boards, 200).await;
            repo::notices_json(&deps.pool, &boards, &list).await
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The events calendar for themes. Nothing while events are off.
///
/// * `events` — upcoming sessions (a repeating event appears once per
///   session) as `vuuut_db::repos::events::event_json`: `title`, `url`,
///   `when`, `day`, `month`, `time`, `feature_image`, `summary`, `location`,
///   `venue`, `calendar.slug`, `price_label`, `places_left`, `sold_out`,
///   `featured`, `recurring`… Filter with NQL, e.g. `filter="featured:true"`
///   or `filter="calendar.slug:workshops"`.
/// * `event_calendars` — public calendars with `count`, `url`, `feed_url`.
async fn browse_events(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, limit: i64, page: i64) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::events as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::events::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let zone = s.tz(stored.get("timezone").map(String::as_str).unwrap_or(""));
    let cals = repo::calendars(&deps.pool).await;
    let public_cal = |e: &repo::Event| e.calendar_id.as_deref().is_none_or(|id| cals.iter().any(|c| c.id == id && c.public != 0));
    let events: Vec<repo::Event> = repo::events(&deps.pool, true).await.into_iter().filter(|e| e.is_listed() && public_cal(e)).collect();
    let now = chrono::Utc::now();
    let items: Vec<Value> = match resource {
        "event_calendars" => cals.iter().filter(|c| c.public != 0).map(|c| repo::calendar_json(&s, c, events.iter().filter(|e| e.calendar_id.as_deref() == Some(c.id.as_str())).count())).collect(),
        _ => {
            let venues = repo::venues(&deps.pool).await;
            let tickets = repo::all_tickets(&deps.pool).await;
            let taken = repo::taken_all(&deps.pool).await;
            let mut sessions: Vec<(&repo::Event, vuuut_core::events::Occurrence)> = events.iter().flat_map(|e| e.sessions(zone, now, now + chrono::Duration::days(366)).into_iter().take(60).map(move |o| (e, o))).collect();
            sessions.sort_by_key(|(_, o)| o.start);
            sessions.into_iter().take(500).map(|(e, o)| {
                let cal = e.calendar_id.as_deref().and_then(|id| cals.iter().find(|c| c.id == id));
                let venue = e.venue_id.as_deref().and_then(|id| venues.iter().find(|v| v.id == id));
                let t: Vec<repo::Ticket> = if e.registration == "tickets" { tickets.iter().filter(|t| t.event_id == e.id).cloned().collect() } else { Vec::new() };
                let n = taken.get(&(e.id.clone(), repo::db_time(o.start))).copied().unwrap_or(0);
                repo::event_json(&s, zone, e, &o, cal, venue, &t, n, now)
            }).collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

fn page_of(items: Vec<Value>, filter: Option<&vuuut_nql::Expr>, limit: i64, page: i64) -> (Value, Value) {
    let per_page = if limit > 0 { limit } else { 15 };
    let mut items = items;
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 { items } else { items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).collect() };
    (Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total))
}

/// The podcast for themes. Nothing while the tool is off.
///
/// * `podcasts` — live shows as `vuuut_db::repos::podcast::show_json`
///   (`title`, `url`, `feed_url`, `artwork`, `subtitle`, `author`, `links`,
///   `hosts`, `episode_count`, …).
/// * `episodes` — published episodes, newest first, as `episode_json`
///   (`title`, `url`, `label`, `season`, `number`, `artwork`, `audio_url` —
///   only when the visitor may listen — `duration_label`, `date_label`,
///   `members_only`, `show.slug`, …). `order`: `oldest`, `popular`.
///   Filter e.g. `show.slug:my-show`, `featured:true`, `season:2`.
/// * `podcast_people` — hosts and guests with an episode: `name`, `url`,
///   `photo`, `title`.
async fn browse_podcast(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, order: Option<&str>, limit: i64, page: i64, member_status: Option<&str>) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::podcast as repo;
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::podcast::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, limit.max(1), 0)));
    }
    let shows = repo::shows(&deps.pool, true).await;
    let items: Vec<Value> = match resource {
        "podcasts" => {
            let counts = repo::episode_counts(&deps.pool).await;
            let mut v = Vec::new();
            for sh in &shows {
                let hosts = repo::credits(&deps.pool, "show", &sh.id).await;
                v.push(repo::show_json(&s, sh, &hosts, counts.get(&sh.id).map(|c| c.0).unwrap_or(0)));
            }
            v
        }
        "podcast_people" => {
            let credited = repo::all_credits(&deps.pool, "episode").await;
            let hosting = repo::all_credits(&deps.pool, "show").await;
            repo::people(&deps.pool).await.iter()
                .filter(|p| credited.values().chain(hosting.values()).any(|v| v.iter().any(|(pid, _)| pid == &p.id)))
                .map(|p| repo::person_json(&s, p, None)).collect()
        }
        _ => {
            let sort = match order.unwrap_or("").trim().to_ascii_lowercase().as_str() {
                "oldest" | "published_at asc" => "oldest",
                "popular" | "downloads desc" => "popular",
                _ => "newest",
            };
            let (eps, _) = repo::episodes(&deps.pool, &repo::EpisodeQuery { live: true, order: sort, limit: 1000, ..Default::default() }).await;
            eps.iter().filter_map(|e| shows.iter().find(|sh| sh.id == e.show_id).map(|sh| repo::episode_json(&s, sh, e, &[], &[], e.access().allows(member_status)))).collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The portfolio for themes. Nothing while the tool is off.
///
/// * `projects` — listed projects as `vuuut_db::repos::portfolio::project_json`
///   (`title`, `url`, `cover`, `summary`, `client`, `year`, `categories`,
///   `category_slugs`, `tools`, `featured`, `locked`, …). A protected
///   project never carries its body or gallery here. `order`: `newest`,
///   `popular`, `title`, `year`; default is the order set in the admin.
///   Filter e.g. `featured:true`, `primary_category:Branding`.
/// * `project_categories` — disciplines with `count`.
/// * `portfolio_services`, `clients`, `testimonials`, `team_members`,
///   `resume` (experience, education, awards… — filter `kind:work`), `skills`.
async fn browse_portfolio(deps: &HelperDeps, resource: &str, filter: Option<&vuuut_nql::Expr>, order: Option<&str>, limit: i64, page: i64) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::portfolio as repo;
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::portfolio::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, limit.max(1), 0)));
    }
    let items: Vec<Value> = match resource {
        "project_categories" => {
            let counts = repo::category_counts(&deps.pool).await;
            repo::categories(&deps.pool).await.iter().map(|c| repo::category_json(&s, c, counts.get(&c.id).copied().unwrap_or(0))).collect()
        }
        "portfolio_services" => repo::services(&deps.pool, true).await.iter().map(|v| repo::service_json(&s, v)).collect(),
        "clients" => repo::clients(&deps.pool).await.iter().map(repo::client_json).collect(),
        "team_members" => repo::team(&deps.pool, true).await.iter().map(|m| repo::member_json(&s, m)).collect(),
        "resume" => repo::entries(&deps.pool).await.iter().map(repo::entry_json).collect(),
        "skills" => repo::skills(&deps.pool).await.iter().map(repo::skill_json).collect(),
        _ => {
            let sort = match order.unwrap_or("").trim().to_ascii_lowercase().as_str() {
                "newest" | "published_at desc" => "newest",
                "popular" | "views desc" => "popular",
                "title" | "title asc" => "title",
                "year" | "year desc" => "year",
                _ => "",
            };
            let x = repo::Lookup::load(&deps.pool).await;
            let (rows, _) = repo::projects(&deps.pool, &repo::ProjectQuery { listed: true, order: sort, limit: 1000, ..Default::default() }).await;
            rows.iter().map(|p| repo::project_json(&s, p, &x, !p.protected())).collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The LMS catalogue for themes. Nothing while the LMS is off.
///
/// * `courses` — published courses as `vuuut_db::repos::lms::course_json`
///   (`title`, `url`, `feature_image`, `subtitle`, `category.slug`, `level`,
///   `price`, `free`, `rating`, `students`, `lessons`, `duration`,
///   `instructor`, …). `order`: default (featured, then the staff order),
///   `newest`, `popular`, `title`, `price`.
/// * `course_categories` — categories with `count` (published courses).
///
/// `filter` is NQL over those fields, e.g. `featured:true`, `free:true`,
/// `category.slug:design`, `level:beginner`.
async fn browse_courses(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::lms as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let settings = vuuut_core::lms::Settings::read(|k| stored.get(k).cloned());
    if !settings.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let x = repo::extras(&deps.pool).await;
    let mut items: Vec<Value> = match resource {
        "course_categories" => {
            let counts = repo::category_counts(&deps.pool).await;
            x.categories.iter().map(|c| repo::category_json(&settings, c, counts.get(&c.id).copied().unwrap_or(0))).collect()
        }
        _ => {
            let sort = match order.unwrap_or("").trim().to_ascii_lowercase().as_str() {
                "newest" | "published_at desc" => "newest",
                "popular" | "views desc" => "popular",
                "title" | "title asc" => "title",
                "price" | "price asc" => "price",
                _ => "",
            };
            let (rows, _) = repo::browse(&deps.pool, &repo::Browse { status: Some("published"), order: sort, limit: 500, ..Default::default() }).await?;
            rows.iter().map(|c| repo::course_json(&settings, c, &x)).collect()
        }
    };
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 {
        items
    } else {
        items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).collect()
    };
    Ok((Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total)))
}

// ---------------------------------------------------------------------------
// prev_post / next_post
// ---------------------------------------------------------------------------

/// The NQL filter Ghost's `prev_post`/`next_post` browse with.
///
/// Ported from `core/frontend/helpers/prev_post.js`, including its asymmetry:
/// the previous post is looked for at `published_at:<=` and the next at `>`,
/// with the current post kept out by slug either way. That is what makes two
/// posts sharing a timestamp still resolve to each other instead of to
/// nothing.
///
/// `in` scopes the search the way Ghost does — `primary_tag`, `primary_author`
/// or `author` — and is ignored when the post has no such relation.
fn neighbour_filter(post: &Value, is_prev: bool, scope: Option<&str>) -> Option<String> {
    let slug = post.get("slug")?.as_str()?;
    let published = post.get("published_at")?.as_str()?;
    // Serialized as `2026-10-24T09:30:58.000Z`, stored as `2026-10-24 09:30:58`
    // — NQL compares them as text, so the two have to be written the same way.
    let published = published.replace('T', " ");
    let published = published.split('.').next().unwrap_or(&published).trim_end_matches('Z');
    let op = if is_prev { "<=" } else { ">" };
    let mut filter = format!("slug:-{slug}+published_at:{op}'{published}'");

    let related = |key: &str| post.get(key).and_then(|v| v.get("slug")).and_then(Value::as_str);
    match scope {
        Some("primary_tag") => {
            if let Some(tag) = related("primary_tag") {
                filter.push_str(&format!("+primary_tag:{tag}"));
            }
        }
        Some("primary_author") => {
            if let Some(author) = related("primary_author") {
                filter.push_str(&format!("+primary_author:{author}"));
            }
        }
        Some("author") => {
            if let Some(author) = related("author") {
                filter.push_str(&format!("+author:{author}"));
            }
        }
        _ => {}
    }
    Some(filter)
}

pub struct PrevNextPost {
    deps: HelperDeps,
    is_prev: bool,
}

impl PrevNextPost {
    pub fn new(deps: HelperDeps, is_prev: bool) -> Self {
        Self { deps, is_prev }
    }
}

impl HelperDef for PrevNextPost {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let scope = h.hash_get("in").and_then(|v| v.value().as_str()).map(str::to_string);

        // Ghost renders the inverse for anything that is not a published post
        // — a page, a preview, the home page — rather than nothing at all.
        let is_post = this.get("id").and_then(|v| v.as_str()).is_some()
            && this.get("title").is_some()
            && this.get("page").and_then(Value::as_bool) != Some(true);
        let filter = match (is_post, neighbour_filter(&this, self.is_prev, scope.as_deref())) {
            (true, Some(f)) => f,
            _ => {
                if let Some(t) = h.inverse() {
                    t.render(r, ctx, rc, out)?;
                }
                return Ok(());
            }
        };

        let deps = self.deps.clone();
        let runtime = deps.runtime.clone();
        let order = if self.is_prev { "published_at desc" } else { "published_at asc" };
        // The neighbour in the same language: "next" on a Bengali post is
        // the next Bengali post.
        let lang = page_language(rc, ctx);
        let found: Option<Value> = runtime.block_on(async move {
            let (items, _) =
                run_get(&deps, "posts", &Some(filter), "1", 1, Some(order), Some("authors,tags"), lang.as_ref(), None).await.ok()?;
            items.as_array().and_then(|a| a.first().cloned())
        });

        if let Some(mut post) = found {
            apply_context_access(&mut post, ctx);
            let mut block = handlebars::BlockContext::new();
            block.set_base_value(post);
            rc.push_block(block);
            if let Some(t) = h.template() {
                t.render(r, ctx, rc, out)?;
            }
            rc.pop_block();
        } else if let Some(t) = h.inverse() {
            t.render(r, ctx, rc, out)?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// collection
// ---------------------------------------------------------------------------

/// `{{#collection "slug"}}` — a posts browse scoped to a routing collection.
///
/// Ported from `core/frontend/helpers/collection.js`, and faithful to a
/// surprise in it: upstream's `parseOptions` returns **only** a limit, and the
/// collection slug is forwarded to the posts controller as an option that
/// nothing in the model layer reads (it reaches only the cache key). So in
/// Ghost 6.73 this helper renders the publication's latest posts, defaulting
/// to three, and `filter`/`order`/`include` passed to it are discarded. It is
/// kept that way deliberately: a theme written against Ghost gets the same
/// output here. This is separate from YAML routing collections, which select
/// posts per route and work independently of this helper.
pub struct CollectionHelper {
    deps: HelperDeps,
}

impl CollectionHelper {
    pub fn new(deps: HelperDeps) -> Self {
        Self { deps }
    }
}

impl HelperDef for CollectionHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        // `limit="all"` and a missing limit both mean three here, not
        // everything — upstream's parseOptions, not the get helper's cap.
        let limit = h
            .hash_get("limit")
            .map(|v| util2::value_string(v.value()))
            .filter(|l| !l.is_empty() && !l.eq_ignore_ascii_case("all"))
            .map(|l| apply_limit_cap(&l))
            .unwrap_or(3);

        let deps = self.deps.clone();
        let runtime = deps.runtime.clone();
        let lang = page_language(rc, ctx);
        let result: Result<(Value, Value), String> = runtime.block_on(async move {
            run_get(&deps, "posts", &None, &limit.to_string(), 1, None, Some("authors,tags"), lang.as_ref(), None)
                .await
                .map_err(|e| e.message())
        });

        match result {
            Ok((mut items, pagination)) => {
                if let Some(items) = items.as_array_mut() {
                    for item in items {
                        apply_context_access(item, ctx);
                    }
                }
                let mut data = Map::new();
                data.insert("posts".into(), items);
                data.insert("pagination".into(), pagination);
                let mut block = handlebars::BlockContext::new();
                block.set_base_value(Value::Object(data.clone()));
                let items = data.get("posts").cloned().unwrap_or(Value::Array(vec![]));
                let mut params = handlebars::BlockParams::new();
                if let Some((p1, p2)) = h.block_param_pair() {
                    params.add_value(p1, items)?;
                    params.add_value(p2, data.get("pagination").cloned().unwrap_or(Value::Null))?;
                } else if let Some(p1) = h.block_param() {
                    params.add_value(p1, items)?;
                }
                block.set_block_params(params);
                rc.push_block(block);
                if let Some(t) = h.template() {
                    t.render(r, ctx, rc, out)?;
                }
                rc.pop_block();
            }
            Err(_) => {
                if let Some(t) = h.inverse() {
                    t.render(r, ctx, rc, out)?;
                }
            }
        }
        Ok(())
    }
}

// small util for hash values that may be string or number
pub mod util2 {
    pub fn value_string(v: &serde_json::Value) -> String {
        match v {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Number(n) => n.to_string(),
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn post_with_tags() -> Value {
        json!({
            "post": {
                "title": "One",
                "tags": [{ "slug": "news" }, { "slug": "sport" }],
                "author": { "slug": "jane" },
                "primary_tag": { "slug": "news" },
            }
        })
    }

    #[test]
    fn wildcard_expands_every_match_rather_than_the_first() {
        // The bug this replaces: `[*]` fell back to index 0, so a related-posts
        // block filtered on one tag instead of all of them.
        let found = query_simple_path(&post_with_tags(), "post.tags[*].slug");
        assert_eq!(found, vec![json!("news"), json!("sport")]);
    }

    #[test]
    fn numeric_index_still_selects_one_element() {
        assert_eq!(query_simple_path(&post_with_tags(), "post.tags[1].slug"), vec![json!("sport")]);
    }

    #[test]
    fn a_path_that_matches_nothing_yields_no_values() {
        assert!(query_simple_path(&post_with_tags(), "post.missing.slug").is_empty());
        assert!(query_simple_path(&post_with_tags(), "post.tags[9].slug").is_empty());
    }

    #[test]
    fn tag_alias_expands_to_every_slug_in_a_filter() {
        // `{{post.tags}}` on its own is an array of objects; Ghost's alias is
        // what turns it into something a filter can use.
        let filter = interpolate_filter(
            "tags:[{{post.tags}}]+id:-{{post.id}}",
            &post_with_tags(),
            &Value::Null,
        );
        assert_eq!(filter, "tags:[news,sport]+id:-");
    }

    #[test]
    fn author_alias_resolves_to_the_slug() {
        let filter = interpolate_filter("authors:{{post.author}}", &post_with_tags(), &Value::Null);
        assert_eq!(filter, "authors:jane");
    }

    #[test]
    fn globals_are_read_from_the_root_data_either_spelling() {
        let globals = json!({ "site": { "title": "Flux" } });
        let scope = json!({});
        assert_eq!(interpolate_filter("title:{{@site.title}}", &scope, &globals), "title:Flux");
        // preprocessing rewrites @site to @root.site before parsing
        assert_eq!(interpolate_filter("title:{{@root.site.title}}", &scope, &globals), "title:Flux");
    }

    #[test]
    fn handlebars_bracket_indexing_is_normalised() {
        // Handlebars writes array indexing as `.[0]`; the query form drops the
        // dot. Upstream's `path.replace(/\.\[/g, '[')` does exactly this.
        let scope = json!({ "post": { "tags": [{ "slug": "news" }] } });
        assert_eq!(interpolate_filter("x:{{post.tags.[0].slug}}", &scope, &Value::Null), "x:news");
    }

    #[test]
    fn an_unsupported_path_segment_resolves_to_nothing() {
        // Upstream raises IncorrectUsageError on a segment outside
        // `^\w+(\[(\*|\d+)\])?$`. Either way the theme gets no value rather
        // than a silently wrong one — the old code took element 0 here.
        let scope = json!({ "post": { "my-key": "value" } });
        assert!(query_simple_path(&scope, "post[my-key]").is_empty());
        assert_eq!(interpolate_filter("x:{{post.[my-key]}}", &scope, &Value::Null), "x:");
    }

    #[test]
    fn text_around_and_without_interpolation_is_preserved() {
        assert_eq!(interpolate_filter("featured:true", &json!({}), &Value::Null), "featured:true");
        // an unterminated mustache must not eat the rest of the filter
        assert_eq!(interpolate_filter("a{{b", &json!({}), &Value::Null), "a{{b");
    }

    #[test]
    fn limit_is_capped_at_ghosts_maximum() {
        assert_eq!(apply_limit_cap("5"), 5);
        assert_eq!(apply_limit_cap("100"), 100);
        assert_eq!(apply_limit_cap("500"), MAX_LIMIT);
        // `all` is no longer a whole-table fetch in Ghost 6
        assert_eq!(apply_limit_cap("all"), MAX_LIMIT);
        assert_eq!(apply_limit_cap("ALL"), MAX_LIMIT);
        assert_eq!(apply_limit_cap("nonsense"), MAX_LIMIT);
        assert_eq!(apply_limit_cap(""), 15);
    }

    #[test]
    fn fields_narrows_the_record_but_keeps_url() {
        let mut post = json!({ "id": "1", "title": "T", "html": "<p>x</p>", "url": "/t/" });
        apply_fields(&mut post, Some("title"), "posts");
        let obj = post.as_object().unwrap();
        assert_eq!(obj.len(), 2, "title and the serializer-attached url");
        assert_eq!(obj["title"], json!("T"));
        assert_eq!(obj["url"], json!("/t/"), "{{url}} in the block must still resolve");
        assert!(!obj.contains_key("html"), "the body was not asked for");
    }

    #[test]
    fn a_requested_field_with_no_value_stays_present() {
        let mut tier = json!({ "id": "1", "name": "Gold" });
        apply_fields(&mut tier, Some("name,description"), "tiers");
        assert_eq!(tier["description"], Value::Null);
        assert!(!tier.as_object().unwrap().contains_key("url"), "tiers have no url");
    }

    #[test]
    fn formats_drops_the_bodies_a_theme_did_not_ask_for() {
        let mut post = json!({ "title": "T", "html": "<p>x</p>", "plaintext": "x" });
        apply_formats(&mut post, Some("plaintext"));
        let obj = post.as_object().unwrap();
        assert!(!obj.contains_key("html"));
        assert_eq!(obj["plaintext"], json!("x"));
        assert_eq!(obj["title"], json!("T"), "formats only governs content formats");
    }

    #[test]
    fn plaintext_is_derived_when_the_record_carries_only_html() {
        // The serialized post has no `plaintext` key — it is a column the
        // excerpt comes from, not a serialized field — so asking for it alone
        // used to drop the html and supply nothing in its place.
        let mut post = json!({ "title": "T", "html": "<p>Hello <b>world</b></p>" });
        apply_formats(&mut post, Some("plaintext"));
        let obj = post.as_object().unwrap();
        assert!(!obj.contains_key("html"), "not asked for");
        assert!(
            obj["plaintext"].as_str().is_some_and(|p| p.contains("Hello") && p.contains("world")),
            "got {:?}",
            obj["plaintext"]
        );
    }

    #[test]
    fn asking_for_both_formats_keeps_both() {
        let mut post = json!({ "html": "<p>x</p>" });
        apply_formats(&mut post, Some("html,plaintext"));
        let obj = post.as_object().unwrap();
        assert_eq!(obj["html"], json!("<p>x</p>"));
        assert!(obj.contains_key("plaintext"));
    }

    #[test]
    fn a_record_with_no_html_is_not_given_an_empty_plaintext() {
        let mut tier = json!({ "name": "Gold" });
        apply_formats(&mut tier, Some("plaintext"));
        assert!(!tier.as_object().unwrap().contains_key("plaintext"), "nothing to derive it from");
    }

    #[test]
    fn no_formats_option_leaves_the_record_alone() {
        let mut post = json!({ "html": "<p>x</p>", "plaintext": "x" });
        apply_formats(&mut post, None);
        assert_eq!(post.as_object().unwrap().len(), 2);
    }

    #[test]
    fn the_resource_list_matches_upstream() {
        for resource in ["posts", "pages", "tags", "authors", "tiers", "newsletters"] {
            assert!(RESOURCES.contains(&resource), "{resource} is a public Ghost resource");
        }
        // Ghost has no public members controller; asking renders {{else}}
        assert!(!RESOURCES.contains(&"members"));
    }
}
