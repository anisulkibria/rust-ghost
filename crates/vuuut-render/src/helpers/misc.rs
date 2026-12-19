//! Small helpers: length, concat, social, split, `{{link}}`/`{{link_class}}`, colours, readable_url, raw, log.

use super::*;

// ---------------------------------------------------------------------------
// misc small helpers / stubs
// ---------------------------------------------------------------------------

/// `{{length posts}}` — the count handlebars.js gets for free from JavaScript's
/// `array.length`.
///
/// Themes reach for it directly (`{{#match posts.length ">" 1}}`), but
/// handlebars-rust resolves paths against JSON, where an array has no `length`
/// member and indexing one with a name is an error rather than a miss. The
/// preprocessor turns those paths into calls to this helper; see
/// [`crate::preprocess::rewrite_length_paths`].
///
/// Objects are measured by their member count and strings by their characters,
/// which is what `.length` means for them in JavaScript too. Anything else —
/// including a path that resolved to nothing — is zero, so a `.length` test on
/// a missing collection reads as empty rather than blowing up.
pub struct Length;
impl HelperDef for Length {
    fn call_inner<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        _rc: &mut RenderContext<'reg, 'rc>,
    ) -> Result<handlebars::ScopedJson<'rc>, handlebars::RenderError> {
        let count = match h.param(0).map(|p| p.value()) {
            Some(Value::Array(a)) => a.len(),
            Some(Value::String(s)) => s.chars().count(),
            Some(Value::Object(m)) => m.len(),
            _ => 0,
        };
        Ok(handlebars::ScopedJson::Derived(Value::from(count)))
    }
}

/// `{{concat a b separator="-"}}`. Array arguments are flattened, so
/// `(concat "icons/" type)` and `(concat tag_names separator=", ")` both work.
pub struct Concat;
impl HelperDef for Concat {
    fn call_inner<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        _rc: &mut RenderContext<'reg, 'rc>,
    ) -> Result<handlebars::ScopedJson<'rc>, handlebars::RenderError> {
        let separator = hash_str(h, "separator").unwrap_or_default();
        let parts: Vec<String> = h
            .params()
            .iter()
            .flat_map(|p| match p.value() {
                Value::Array(a) => a.iter().map(value_to_plain).collect::<Vec<_>>(),
                other => vec![value_to_plain(other)],
            })
            .collect();
        Ok(handlebars::ScopedJson::Derived(Value::String(parts.join(&separator))))
    }
}

/// `{{#social_accounts @site}}` — iterate a source's configured social
/// accounts in canonical order, exposing `type`, `name`, `href` and
/// `username` per entry.
pub struct SocialAccounts;

impl SocialAccounts {
    pub(crate) fn accounts(source: &Value) -> Vec<Value> {
        crate::social::SOCIAL_PLATFORMS
            .iter()
            .filter_map(|(kind, source_key, name)| {
                let raw = source.get(*source_key)?.as_str()?.trim();
                if raw.is_empty() {
                    return None;
                }
                Some(json!({
                    "type": kind,
                    "name": name,
                    "href": crate::social::url_for(source_key, raw)?,
                    "username": raw,
                }))
            })
            .collect()
    }
}

impl HelperDef for SocialAccounts {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let site = match h.param(0) {
            Some(p) => p.value().clone(),
            None => root_get(rc, ctx, "site"),
        };
        let items = Self::accounts(&site);

        if items.is_empty() {
            if let Some(t) = h.inverse() {
                t.render(r, ctx, rc, out)?;
            }
            return Ok(());
        }

        let len = items.len();
        rc.push_block(handlebars::BlockContext::new());
        for (i, item) in items.iter().enumerate() {
            if let Some(block) = rc.block_mut() {
                block.set_base_value(item.clone());
                block.set_local_var("index", i.into());
                block.set_local_var("number", (i + 1).into());
                block.set_local_var("first", (i == 0).into());
                block.set_local_var("last", (i == len - 1).into());
                block.set_local_var("even", (i % 2 == 1).into());
                block.set_local_var("odd", (i % 2 == 0).into());
                let mut params = handlebars::BlockParams::new();
                if let Some(name) = h.block_param() {
                    params.add_value(name, item.clone())?;
                }
                block.set_block_params(params);
            }
            if let Some(t) = h.template() {
                t.render(r, ctx, rc, out)?;
            }
        }
        rc.pop_block();
        Ok(())
    }
}

/// `{{social_url type="facebook"}}` — the profile URL for a handle stored on
/// the current scope, falling back to the site settings.
pub struct SocialUrl {
    /// Fixed platform for the deprecated `{{facebook_url}}`/`{{twitter_url}}`
    /// aliases, which take the handle as a positional argument instead.
    pub fixed_platform: Option<&'static str>,
}
impl HelperDef for SocialUrl {
    fn call_inner<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
    ) -> Result<handlebars::ScopedJson<'rc>, handlebars::RenderError> {
        let null = || Ok(handlebars::ScopedJson::Derived(Value::Null));

        let Some(platform) = self.fixed_platform.map(str::to_string).or_else(|| hash_str(h, "type"))
        else {
            return null();
        };

        // an explicit handle wins, else the current scope's, else the site's
        let site = root_get(rc, ctx, "site");
        let this = current_value(rc, ctx);
        let username = h
            .param(0)
            .and_then(|p| p.value().as_str())
            .map(str::to_string)
            .or_else(|| this.get(&platform).and_then(|v| v.as_str()).map(str::to_string))
            .or_else(|| site.get(&platform).and_then(|v| v.as_str()).map(str::to_string))
            .filter(|u| !u.trim().is_empty());

        let Some(username) = username else { return null() };
        match crate::social::url_for(&platform, username.trim()) {
            Some(url) => Ok(handlebars::ScopedJson::Derived(Value::String(url))),
            None => null(),
        }
    }
}

/// `{{split str separator=","}}` returns an array, so it composes into
/// `{{#foreach (split tags)}}`; used as a block it iterates directly.
pub struct SplitHelper;
impl SplitHelper {
    fn parts(h: &Helper<'_>) -> Vec<Value> {
        let Some(input) = h.param(0).map(|p| p.value()) else {
            return Vec::new();
        };
        if input.is_null() {
            return Vec::new();
        }
        let s = value_to_plain(input);
        // the separator is a hash option; a second positional argument is
        // accepted too, which is how older themes write it
        let sep = hash_str(h, "separator")
            .or_else(|| h.param(1).map(|p| value_to_plain(p.value())))
            .unwrap_or_else(|| ",".into());
        if s.is_empty() {
            return Vec::new();
        }
        if sep.is_empty() {
            return s.chars().map(|c| Value::String(c.to_string())).collect();
        }
        let trim = hash_flag(h, "trim");
        let unique = hash_flag(h, "unique");
        let mut seen = std::collections::HashSet::new();
        s.split(sep.as_str())
            .map(|p| if trim { p.trim() } else { p })
            .filter(|p| !p.is_empty())
            .filter(|p| !unique || seen.insert(*p))
            .map(|p| Value::String(p.to_string()))
            .collect()
    }
}
impl HelperDef for SplitHelper {
    fn call_inner<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        _rc: &mut RenderContext<'reg, 'rc>,
    ) -> Result<handlebars::ScopedJson<'rc>, handlebars::RenderError> {
        Ok(handlebars::ScopedJson::Derived(Value::Array(Self::parts(h))))
    }

    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let parts = Self::parts(h);
        let Some(template) = h.template() else {
            // inline use: render the array the way handlebars would
            let joined: Vec<String> = parts.iter().map(value_to_plain).collect();
            return write_out(rc, out, &joined.join(","), true);
        };

        let len = parts.len();
        rc.push_block(handlebars::BlockContext::new());
        for (i, part) in parts.iter().enumerate() {
            if let Some(block) = rc.block_mut() {
                block.set_base_value(part.clone());
                block.set_local_var("index", i.into());
                block.set_local_var("number", (i + 1).into());
                block.set_local_var("first", (i == 0).into());
                block.set_local_var("last", (i == len - 1).into());
                let mut params = handlebars::BlockParams::new();
                if let Some(name) = h.block_param() {
                    params.add_value(name, part.clone())?;
                }
                block.set_block_params(params);
            }
            template.render(r, ctx, rc, out)?;
        }
        rc.pop_block();
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// link / link_class — active-state aware anchors
// ---------------------------------------------------------------------------

/// Port of `buildLinkClasses`: the `class=` classes, plus an active or
/// parent-active class when the href matches the page being rendered.
pub(crate) fn build_link_classes(h: &Helper<'_>, href: &str, site_url: &str, location: &str) -> Vec<String> {
    let relative_href = href.strip_prefix(site_url).unwrap_or(href);

    let mut classes: Vec<String> = hash_str(h, "class")
        .map(|c| c.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default();

    let active = h.hash_get("activeClass").map_or_else(
        || Some("nav-current".to_string()),
        |v| v.value().as_str().filter(|s| !s.is_empty()).map(str::to_string),
    );
    let parent_active = h.hash_get("parentActiveClass").map_or_else(
        || Some(format!("{}-parent", active.clone().unwrap_or_else(|| "nav-current".into()))),
        |v| v.value().as_str().filter(|s| !s.is_empty()).map(str::to_string),
    );

    if url_match(relative_href, location) {
        if let Some(c) = active {
            classes.push(c);
        }
    } else if url_parent_match(relative_href, location) {
        if let Some(c) = parent_active {
            classes.push(c);
        }
    }
    classes
}

/// Strip the anchor and the leading/trailing slashes, the way Ghost compares
/// a nav href against the current URL.
pub(crate) fn url_clean(url: &str) -> &str {
    let no_anchor = url.split('#').next().unwrap_or("");
    no_anchor.trim_matches('/')
}

pub(crate) fn url_match(href: &str, location: &str) -> bool {
    !location.is_empty() && url_clean(href) == url_clean(location)
}

/// True when `href` names an ancestor path of the current location.
pub(crate) fn url_parent_match(href: &str, location: &str) -> bool {
    if location.is_empty() {
        return false;
    }
    let loc: Vec<&str> = url_clean(location).split('/').collect();
    let hrf: Vec<&str> = url_clean(href).split('/').collect();
    if loc.len() <= hrf.len() {
        return false;
    }
    // Ghost only keeps the last comparison, so an href of one segment is a
    // parent when that segment matches
    hrf.last() == loc.get(hrf.len() - 1)
}

pub struct LinkClass;
impl HelperDef for LinkClass {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let Some(target) = h.hash_get("for") else {
            tracing::warn!("the {{{{link_class}}}} helper requires a for=\"\" attribute");
            return Ok(());
        };
        let href = value_to_plain(target.value());
        let site_url = root_get(rc, ctx, "site.url").as_str().unwrap_or_default().to_string();
        let location = root_get(rc, ctx, "relativeUrl").as_str().unwrap_or_default().to_string();
        let classes = build_link_classes(h, &href, &site_url, &location);
        write_out(rc, out, &classes.join(" "), false)
    }
}

pub struct LinkHelper;
impl HelperDef for LinkHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let Some(href) = h.hash_get("href").map(|v| value_to_plain(v.value())) else {
            tracing::warn!("the {{{{#link}}}}{{{{/link}}}} helper requires an href=\"\" attribute");
            return Ok(());
        };
        let site_url = root_get(rc, ctx, "site.url").as_str().unwrap_or_default().to_string();
        let location = root_get(rc, ctx, "relativeUrl").as_str().unwrap_or_default().to_string();
        let classes = build_link_classes(h, &href, &site_url, &location);

        // every hash option other than the ones we interpret becomes an
        // attribute on the anchor
        const MANAGED: &[&str] = &["href", "class", "activeClass", "parentActiveClass"];
        let attrs: String = h
            .hash()
            .iter()
            .filter(|(k, _)| !MANAGED.contains(&k.to_string().as_str()))
            .map(|(k, v)| format!(r#"{k}="{}""#, html_escape(&value_to_plain(v.value()))))
            .collect::<Vec<_>>()
            .join(" ");

        let mut open = String::from("<a");
        if !classes.is_empty() {
            open.push_str(&format!(r#" class="{}""#, classes.join(" ")));
        }
        // the href is written by the theme in site terms; the active-class
        // comparison above wants that form, the anchor wants the base path on
        open.push_str(&format!(r#" href="{}""#, html_escape(&vuuut_core::url::base(&href))));
        if !attrs.is_empty() {
            open.push(' ');
            open.push_str(&attrs);
        }
        open.push('>');

        out.write(&open)?;
        if let Some(t) = h.template() {
            t.render(r, ctx, rc, out)?;
        }
        out.write("</a>")?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// colour helpers
// ---------------------------------------------------------------------------

pub struct ColorToRgba;
impl HelperDef for ColorToRgba {
    fn call_inner<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        _rc: &mut RenderContext<'reg, 'rc>,
    ) -> Result<handlebars::ScopedJson<'rc>, handlebars::RenderError> {
        let color = h.param(0).map(|p| value_to_plain(p.value())).unwrap_or_default();
        let alpha = h.param(1).map(|p| p.value()).and_then(|v| {
            v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        });
        Ok(handlebars::ScopedJson::Derived(json!(crate::color::to_rgba_string(&color, alpha))))
    }
}

pub struct ContrastTextColor;
impl HelperDef for ContrastTextColor {
    fn call_inner<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        _rc: &mut RenderContext<'reg, 'rc>,
    ) -> Result<handlebars::ScopedJson<'rc>, handlebars::RenderError> {
        let color = h.param(0).map(|p| value_to_plain(p.value())).unwrap_or_default();
        Ok(handlebars::ScopedJson::Derived(json!(crate::color::contrast_text_color(&color))))
    }
}

// ---------------------------------------------------------------------------
// readable_url / raw / log
// ---------------------------------------------------------------------------

/// `{{readable_url "https://www.google.com/x/?q=1"}}` → `google.com/x`.
pub struct ReadableUrl;
impl HelperDef for ReadableUrl {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let Some(input) = h.param(0).and_then(|p| p.value().as_str()).filter(|s| !s.is_empty())
        else {
            return Ok(());
        };
        write_out(rc, out, &readable_url(input), false)
    }
}

/// Host without `www.`, plus the path without its trailing slash. A string
/// that is not a URL is returned unchanged, as Ghost does.
pub(crate) fn readable_url(input: &str) -> String {
    let Some((_scheme, rest)) = input.split_once("://") else {
        return input.to_string();
    };
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let host = authority
        .rsplit('@')
        .next()
        .unwrap_or(authority)
        .split(':')
        .next()
        .unwrap_or(authority);
    if host.is_empty() {
        return input.to_string();
    }
    let path = path.split(['?', '#']).next().unwrap_or("");
    format!("{}{}", host.strip_prefix("www.").unwrap_or(host), path.trim_end_matches('/'))
}

/// `{{{{raw}}}}…{{{{/raw}}}}` — emit the block body without interpreting it.
pub struct RawHelper;
impl HelperDef for RawHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        if let Some(t) = h.template() {
            t.render(r, ctx, rc, out)?;
        }
        Ok(())
    }
}

/// `{{log value}}` — writes to the server log, never to the page.
pub struct LogHelper;
impl HelperDef for LogHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        _rc: &mut RenderContext<'reg, 'rc>,
        _out: &mut dyn Output,
    ) -> HelperResult {
        for p in h.params() {
            tracing::info!(target: "theme", "{}", p.value());
        }
        Ok(())
    }
}
