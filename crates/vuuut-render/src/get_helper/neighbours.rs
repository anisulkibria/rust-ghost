//! `{{prev_post}}` / `{{next_post}}` and `{{#collection}}`.

use super::*;

// ---------------------------------------------------------------------------
// prev_post / next_post
// ---------------------------------------------------------------------------

/// The NQL filter Ghost's `prev_post`/`next_post` browse with.
///
/// Matches `core/frontend/helpers/prev_post.js`, including its asymmetry:
/// the previous post is looked for at `published_at:<=` and the next at `>`,
/// with the current post kept out by slug either way. That is what makes two
/// posts sharing a timestamp still resolve to each other instead of to
/// nothing.
///
/// `in` scopes the search the way Ghost does — `primary_tag`, `primary_author`
/// or `author` — and is ignored when the post has no such relation.
pub(crate) fn neighbour_filter(post: &Value, is_prev: bool, scope: Option<&str>) -> Option<String> {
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
                run_get(&deps, "posts", &Some(filter), "1", 1, Some(order), Some("authors,tags"), lang.as_ref(), None)
                    .await
                    .ok()?;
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
/// Matches `core/frontend/helpers/collection.js`, and faithful to a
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
