//! `{{tags}}`/`{{authors}}` lists, `{{navigation}}`, `{{pagination}}`.

use super::*;

// ---------------------------------------------------------------------------
// tags / authors lists
// ---------------------------------------------------------------------------

pub struct TagsList {
    pub is_authors: bool,
}
impl HelperDef for TagsList {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let field = if self.is_authors { "authors" } else { "tags" };
        // only the literal string "false" turns autolinking off
        let autolink = hash_str(h, "autolink").as_deref() != Some("false");
        let separator = hash_str(h, "separator").unwrap_or_else(|| ", ".into());
        let prefix = hash_str(h, "prefix").unwrap_or_default();
        let suffix = hash_str(h, "suffix").unwrap_or_default();
        let visibility = hash_str(h, "visibility");

        let items = this.get(field).and_then(|f| f.as_array()).cloned().unwrap_or_default();
        // visibility is applied first, then the from/to/limit window
        let rendered: Vec<String> = items
            .iter()
            .filter(|t| visibility_keeps(t, visibility.as_deref()))
            .map(|t| {
                let name = escape_expression(t.get("name").and_then(|n| n.as_str()).unwrap_or_default());
                match (autolink, t.get("url").and_then(|u| u.as_str())) {
                    (true, Some(url)) => format!(r#"<a href="{}">{name}</a>"#, encode_uri(url)),
                    _ => name,
                }
            })
            .collect();

        if rendered.is_empty() {
            return Ok(());
        }

        // `from` is 1-indexed; `to` defaults to from+limit, then to the end
        let len = rendered.len();
        let from = hash_count(h, "from").unwrap_or(1).saturating_sub(1);
        let to = hash_count(h, "to").or_else(|| hash_count(h, "limit").map(|l| l + from)).unwrap_or(len).min(len);
        let window = if from >= to { &[][..] } else { &rendered[from..to] };

        if window.is_empty() {
            return Ok(());
        }
        write_out(rc, out, &format!("{prefix}{}{suffix}", window.join(&separator)), false)
    }
}

// ---------------------------------------------------------------------------
// navigation / pagination
// ---------------------------------------------------------------------------

/// `{{navigation}}` / `{{navigation type="secondary"}}` /
/// `{{navigation type="footer-links"}}` (an extra menu, by its handle).
pub struct Navigation;
impl HelperDef for Navigation {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let kind = hash_str(h, "type").unwrap_or_default();
        let secondary = kind == "secondary";
        // `type="footer-links"`: an extra menu from Tools → Navigations &
        // Menus, drawn by the theme's own `navigation` partial.
        let extra = (!kind.is_empty() && kind != "primary" && !secondary).then_some(kind);
        // Tools → Navigations & Menus: a mega menu chosen to replace the
        // primary menu. Only its placeholder is written here; the site swaps
        // it for the menu after rendering (`vuuut_front::megamenu`), because
        // a mega menu can show posts and that takes the database.
        // `{{navigation mega=false}}` keeps the ordinary menu — for a footer
        // that repeats the primary links, say.
        let mega_off = h
            .hash_get("mega")
            .is_some_and(|v| matches!(v.value(), Value::Bool(false)) || v.value().as_str() == Some("false"));
        if !secondary && extra.is_none() && !mega_off {
            if let Some(html) =
                root_get(rc, ctx, "site.mega_menu").as_str().and_then(vuuut_core::menus::mega::placeholder)
            {
                return write_out(rc, out, &html, false);
            }
        }
        let nav = match &extra {
            // An unknown handle draws nothing, like an empty menu.
            Some(slug) => root_get(rc, ctx, "site.menus").get(slug.as_str()).cloned().unwrap_or(Value::Array(vec![])),
            None => root_get(rc, ctx, if secondary { "site.secondary_navigation" } else { "site.navigation" }),
        };
        let Some(items) = nav.as_array().cloned() else {
            tracing::warn!("navigation data is not an object");
            return Ok(());
        };
        // {{navigation}} is a no-op when nothing is configured
        if items.is_empty() {
            return Ok(());
        }

        let relative = root_get(rc, ctx, "relativeUrl").as_str().unwrap_or("/").to_string();
        let marked = mark_nav(&items, &relative, 0);
        let mut data = Map::new();
        data.insert("navigation".into(), Value::Array(marked));
        data.insert("isSecondary".into(), Value::Bool(secondary));
        if let Some(slug) = &extra {
            data.insert("menu".into(), Value::String(slug.clone()));
        }
        // the helper forwards its own attributes into the partial's scope
        for (k, v) in h.hash() {
            if *k != "type" {
                data.insert((*k).to_string(), v.value().clone());
            }
        }

        let mut block = handlebars::BlockContext::new();
        block.set_base_value(Value::Object(data));
        rc.push_block(block);
        let template =
            if secondary && r.has_template("secondary_navigation") { "secondary_navigation" } else { "navigation" };
        let rendered = r.get_template(template).map(|tpl| tpl.render(r, ctx, rc, out));
        rc.pop_block();
        rendered.transpose()?;
        Ok(())
    }
}

/// The partial's view of a menu: Ghost's `url`, `label`, `slug` and
/// `current`, plus what sub-menus need — `children` (marked the same way),
/// `has_children`, `current_ancestor` (something under it is the current
/// page), `depth`, the item's own `class` from Tools → Navigations & Menus,
/// and `classes` — `nav-{slug}`, `nav-has-children`, `nav-current-ancestor`
/// and that class — which the built-in partial hands to `link_class`.
pub(crate) fn mark_nav(items: &[Value], relative: &str, depth: usize) -> Vec<Value> {
    items
        .iter()
        .map(|item| {
            let url = item.get("url").and_then(|u| u.as_str()).unwrap_or_default();
            let label = item.get("label").and_then(|l| l.as_str()).unwrap_or_default();
            let class = item
                .get("class")
                .and_then(|c| c.as_str())
                .map(vuuut_core::menus::mega::css_classes)
                .unwrap_or_default();
            let slug = vuuut_core::slug::safe_string(label);
            // `build_site` has already put the base path on these, so the
            // current-page test takes it back off: `relative` is the request
            // path, which arrives stripped
            let current = is_current_nav(relative, vuuut_core::url::strip(url));
            let children = item
                .get("children")
                .and_then(Value::as_array)
                .map(|k| mark_nav(k, relative, depth + 1))
                .unwrap_or_default();
            let ancestor = children.iter().any(|c| c["current"] == json!(true) || c["current_ancestor"] == json!(true));
            // The built-in partial passes these through `link_class`, which
            // adds Ghost's own `nav-current` / `nav-current-parent`.
            let mut classes = format!("nav-{slug}");
            if ancestor {
                classes.push_str(" nav-current-ancestor");
            }
            if !children.is_empty() {
                classes.push_str(" nav-has-children");
            }
            for c in class.split_whitespace() {
                if !classes.split(' ').any(|have| have == c) {
                    classes.push(' ');
                    classes.push_str(c);
                }
            }
            let mut marked = json!({
                "url": url,
                "label": label,
                // Ghost slugifies the label, not the URL
                "slug": slug,
                "current": current,
                "current_ancestor": ancestor,
                "class": class,
                "classes": classes,
                "depth": depth,
                "has_children": !children.is_empty(),
                "children": children,
            });
            // The language switcher's item (see `context::Switcher`),
            // so the built-in partial can give it a class of its own.
            if item.get("lang_switcher").and_then(Value::as_bool) == Some(true) {
                marked["lang_switcher"] = json!(true);
            }
            marked
        })
        .collect()
}

/// Ghost compares nav URLs to the current one after stripping trailing
/// slashes — an exact match only, not a prefix match.
pub(crate) fn is_current_nav(relative: &str, url: &str) -> bool {
    url.trim_end_matches('/') == relative.trim_end_matches('/')
}

pub struct Pagination;
impl HelperDef for Pagination {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let Some(Value::Object(p)) = this.get("pagination").cloned() else {
            tracing::warn!("the {{{{pagination}}}} helper was used outside of a paginated context");
            return Ok(());
        };
        for required in ["page", "pages", "total", "limit"] {
            if !p.contains_key(required) {
                tracing::warn!("all values must be defined for page, pages, limit and total");
                return Ok(());
            }
        }

        // the partial sees the pagination properties at the top level as well
        // as the object itself, plus anything passed to the helper
        let mut data = match this {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        for (k, v) in &p {
            data.insert(k.clone(), v.clone());
        }
        data.insert("pagination".into(), Value::Object(p.clone()));
        for (k, v) in h.hash() {
            data.insert((*k).to_string(), v.value().clone());
        }

        // a ready-made page list, for themes that render numbered pagination
        let page = p.get("page").and_then(|v| v.as_i64()).unwrap_or(1);
        let pages = p.get("pages").and_then(|v| v.as_i64()).unwrap_or(1);
        let base = paginated_base(root_get(rc, ctx, "relativeUrl").as_str().unwrap_or("/"));
        let list: Vec<Value> =
            (1..=pages).map(|i| json!({ "page": i, "url": paginated_url(&base, i), "current": i == page })).collect();
        data.insert("pages_list".into(), Value::Array(list));

        let mut block = handlebars::BlockContext::new();
        block.set_base_value(Value::Object(data));
        rc.push_block(block);
        let rendered = r.get_template("pagination").map(|tpl| tpl.render(r, ctx, rc, out));
        rc.pop_block();
        rendered.transpose()?;
        Ok(())
    }
}

/// Strip any `/page/N/` suffix off the current URL, leaving the channel's
/// own base (`""` for the index channel, `/tag/foo` for a tag archive).
pub(crate) fn paginated_base(relative_url: &str) -> String {
    match relative_url.find("/page/") {
        Some(i) => relative_url[..i].to_string(),
        None => relative_url.trim_end_matches('/').to_string(),
    }
}

/// `base` comes from the request path, which arrives with the install's base
/// path stripped, so the result is put back into browser terms here — both
/// callers (`{{pagination}}` and `{{page_url}}`) write it straight out.
pub(crate) fn paginated_url(base: &str, page: i64) -> String {
    let tail = if page > 1 { format!("/page/{page}/") } else { "/".to_string() };
    let path = if base.is_empty() { tail } else { format!("{base}{tail}") };
    vuuut_core::url::base(&path)
}
