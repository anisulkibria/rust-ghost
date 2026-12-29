//! Meta title/description, body/post classes, `{{vuuut_head}}` and `{{vuuut_foot}}`.

use super::*;

// ---------------------------------------------------------------------------
// meta helpers (title/description) + class helpers
// ---------------------------------------------------------------------------

/// `{{meta_title}}` — the page title a theme puts in `<title>`.
///
/// Shares [`meta_title_text`] with `{{ghost_head}}`, which matters because
/// themes call this from `default.hbs`, where `this` is the layout's root and
/// not the post. Resolving it here against the block context instead left
/// every post page titled with the bare site name while `{{ghost_head}}` a few
/// lines below got it right.
///
/// `{{meta_title page=" (Page %)"}}` appends the suffix on paged routes, with
/// `%` standing in for the page number — Source, Wave and Journal all pass it.
pub struct MetaTitle;
impl HelperDef for MetaTitle {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        // The `page=` hash replaces the default paged suffix rather than
        // adding to it, or a theme that localises it would get both.
        let format = hash_str(h, "page");
        let t = meta_title_with(rc, ctx, format.as_deref());
        write_out(rc, out, &t, true)
    }
}

/// `{{meta_description}}` — the counterpart to [`MetaTitle`], and resolved the
/// same way so a theme's own `<meta name="description">` matches the one
/// `{{ghost_head}}` emits.
pub struct MetaDescription;
impl HelperDef for MetaDescription {
    fn call<'reg: 'rc, 'rc>(
        &self,
        _h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let d = meta_description_text(rc, ctx);
        write_out(rc, out, &d, true)
    }
}

pub struct BodyClass;
impl HelperDef for BodyClass {
    fn call<'reg: 'rc, 'rc>(
        &self,
        _h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let ctx_list: Vec<String> = root_get(rc, ctx, "context")
            .as_array()
            .map(|a| a.iter().filter_map(|c| c.as_str()).map(str::to_string).collect())
            .unwrap_or_default();
        let has = |name: &str| ctx_list.iter().any(|c| c == name);

        let this = current_value(rc, ctx);
        let page = this.get("page").filter(|v| v.is_object());
        let obj = this.get("post").filter(|v| v.is_object()).or(page);
        let slug_of =
            |v: Option<&Value>| v.and_then(|o| o.get("slug")).and_then(|s| s.as_str()).unwrap_or_default().to_string();

        // exactly one template class, chosen by the first matching context
        let mut classes: Vec<String> = Vec::new();
        if has("home") {
            classes.push("home-template".into());
        } else if has("post") && obj.is_some() && page.is_none() {
            classes.push("post-template".into());
        } else if has("page") && page.is_some() {
            classes.push("page-template".into());
            classes.push(format!("page-{}", slug_of(page)));
        } else if has("tag") && this.get("tag").is_some_and(|t| t.is_object()) {
            classes.push("tag-template".into());
            classes.push(format!("tag-{}", slug_of(this.get("tag"))));
        } else if has("author") && this.get("author").is_some_and(|a| a.is_object()) {
            classes.push("author-template".into());
            classes.push(format!("author-{}", slug_of(this.get("author"))));
        } else if has("private") {
            classes.push("private-template".into());
        }

        // plus one class per tag on the post or page being shown
        if let Some(tags) = obj.and_then(|o| o.get("tags")).and_then(|t| t.as_array()) {
            for tag in tags {
                if let Some(slug) = tag.get("slug").and_then(|s| s.as_str()) {
                    classes.push(format!("tag-{slug}"));
                }
            }
        }

        if has("paged") {
            classes.push("paged".into());
        }

        let site = root_get(rc, ctx, "site");
        let font = |key: &str| site.get(key).and_then(Value::as_str).unwrap_or("");
        classes.extend(vuuut_core::fonts::body_classes(font("heading_font"), font("body_font")));
        write_out(rc, out, classes.join(" ").trim(), false)
    }
}

pub struct PostClass;
impl HelperDef for PostClass {
    fn call<'reg: 'rc, 'rc>(
        &self,
        _h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        // usable both at the top level of post.hbs (where the post sits under
        // `post`) and inside a {{#foreach posts}} block
        let post = this.get("post").filter(|v| v.is_object());
        let field = |name: &str| post.and_then(|p| p.get(name)).or_else(|| this.get(name));
        let truthy = |v: Option<&Value>| {
            !matches!(v, None | Some(Value::Null) | Some(Value::Bool(false)))
                && v != Some(&Value::String(String::new()))
        };

        let mut classes = vec!["post".to_string()];
        if let Some(tags) = field("tags").and_then(|t| t.as_array()) {
            for t in tags {
                if let Some(slug) = t.get("slug").and_then(|s| s.as_str()) {
                    classes.push(format!("tag-{slug}"));
                }
            }
        }
        if truthy(field("featured")) {
            classes.push("featured".into());
        }
        if !truthy(field("feature_image")) {
            classes.push("no-image".into());
        }
        if truthy(field("page")) || field("type").and_then(|t| t.as_str()) == Some("page") {
            classes.push("page".into());
        }
        write_out(rc, out, classes.join(" ").trim(), false)
    }
}

// ---------------------------------------------------------------------------
// ghost_head / ghost_foot
// ---------------------------------------------------------------------------

/// Render `key="value"` pairs as `data-*` attributes, skipping empties —
/// Ghost's `getDataAttributes`.
pub(crate) fn data_attributes(pairs: &[(&str, String)]) -> String {
    pairs
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!(r#"data-{}="{}""#, k, html_escape(v)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The Portal script plus the engine-rendered CTA styles.
///
/// Portal is what turns every `data-portal` attribute and `#/portal/*` href a
/// theme emits into a working signup/signin/account modal; without this tag
/// those links are inert anchors. It reads site config from
/// `/members/api/site/` and the Content API, and authenticates against
/// `/members/api/*`.
///
/// Ghost skips Portal entirely only when members, donations *and*
/// recommendations are all off, since each of the three needs it.
pub fn members_helper(site: &serde_json::Value, origin: &str, frontend_key: &str) -> String {
    let flag = |k: &str| match site.get(k) {
        Some(serde_json::Value::Bool(b)) => *b,
        Some(serde_json::Value::String(s)) => s == "true",
        _ => false,
    };
    if !flag("members_enabled") && !flag("donations_enabled") && !flag("recommendations_enabled") {
        return String::new();
    }

    let locale = site.get("locale").and_then(|l| l.as_str()).unwrap_or("en");
    let attrs = data_attributes(&[
        ("i18n", "true".into()),
        ("ghost", origin.to_string()),
        ("key", frontend_key.to_string()),
        ("api", format!("{origin}/vuuut/api/content/")),
        ("locale", locale.to_string()),
    ]);
    let mut out = format!(
        r#"<script defer src="{}" {attrs} crossorigin="anonymous"></script>"#,
        crate::apps::portal_script_url()
    );
    out.push_str(&format!(r#"<style id="gh-members-styles">{}</style>"#, crate::apps::MEMBERS_CTA_STYLES));
    // Stripe's SDK only matters once a paid tier exists; Portal loads its
    // checkout flows against it.
    if flag("paid_members_enabled") {
        out.push_str(r#"<script async src="https://js.stripe.com/v3/"></script>"#);
    }
    out
}

/// The Sodo Search script — the overlay behind every `data-ghost-search`
/// button and `#/search` link. It builds a client-side FlexSearch index from
/// `/vuuut/api/content/search-index/{posts,authors,tags}/`, so the key here
/// must be a Content API key.
///
/// `admin_origin` is an origin, not a path: the upstream Sodo Search script
/// appends `/ghost/api/content/...` to it itself (served by the `/ghost/api`
/// alias), so passing `admin_url()` (which ends in `/vuuut`) would produce
/// `/vuuut/ghost/api/...`.
pub(crate) fn search_helper(site: &serde_json::Value, admin_origin: &str, frontend_key: &str) -> String {
    let locale = site.get("locale").and_then(|l| l.as_str()).unwrap_or("en");
    let attrs = data_attributes(&[
        ("key", frontend_key.to_string()),
        ("styles", crate::apps::sodo_search_styles_url()),
        ("sodo-search", admin_origin.to_string()),
        ("locale", locale.to_string()),
    ]);
    format!(
        r#"<script defer src="{}" {attrs} crossorigin="anonymous"></script>"#,
        crate::apps::sodo_search_script_url()
    )
}

pub struct VuuutHead;
impl HelperDef for VuuutHead {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let _ = (h, ctx);
        let site = root_get(rc, ctx, "site");
        // The routed post/page/tag/author, not the layout's block context —
        // this is what lets a post's own settings override the site's.
        let this = current_resource(rc, ctx);
        let origin = site.get("url").and_then(|u| u.as_str()).unwrap_or("").to_string();
        let relative = root_get(rc, ctx, "relativeUrl").as_str().unwrap_or("/").to_string();
        let mut tags: Vec<String> = Vec::new();

        // Everything a search engine or a social network reads is resolved in
        // one place; see `crate::seo` for the precedence rules and why they
        // are not inline here.
        //
        // Note what this does *not* emit: a `<title>`. Ghost's `ghost_head`
        // never has — the theme owns it, through `<title>{{meta_title}}</title>`
        // in its default layout, and gscan requires that tag to be there. This
        // helper emitting one too put two `<title>` elements in every page,
        // which is a validation error and leaves which one wins up to the
        // parser.
        let meta = crate::seo::PageMeta {
            site: site.clone(),
            resource: this.clone(),
            context: root_get(rc, ctx, "context")
                .as_array()
                .map(|a| a.iter().filter_map(|c| c.as_str()).map(str::to_string).collect())
                .unwrap_or_default(),
            origin: origin.trim_end_matches('/').to_string(),
            relative_url: relative.clone(),
            pagination: root_get(rc, ctx, "pagination"),
            meta_title: crate::helpers::meta_title_text(rc, ctx),
            meta_description: crate::helpers::meta_description_text(rc, ctx),
            structured_data: vuuut_core::seo::flag(&site, "seo_structured_data"),
        };

        let desc = meta.meta_description.clone();
        if !desc.is_empty() {
            tags.push(format!(r#"<meta name="description" content="{}" />"#, html_escape(&desc)));
        }

        // The publication icon, which is also what a search result and a
        // browser tab show. Ghost emits it only when one has been uploaded:
        // with no icon the request would 302 to the built-in default, and a
        // redirecting favicon is slower than no tag at all.
        if let Some(icon) = site.get("icon").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            let kind = match icon.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
                Some("png") => "png",
                Some("svg") => "svg+xml",
                Some("jpg") | Some("jpeg") => "jpeg",
                Some("webp") => "webp",
                _ => "x-icon",
            };
            tags.push(format!(r#"<link rel="icon" href="{}" type="image/{kind}" />"#, html_escape(icon)));
        }

        let canonical = meta.canonical();
        tags.push(format!(r#"<link rel="canonical" href="{}" />"#, html_escape(&canonical)));

        // The Markdown source of this entry, for AI tooling that prefers it to
        // parsing the page. Only on a post or page, only when Settings → Meta
        // data has the LLM switch on, and never on a private site — the same
        // three conditions that decide whether the `.md` URL resolves at all.
        let ctx_list = root_get(rc, ctx, "context");
        // A tool's own page (a product, an event, a job…) renders as a
        // page whose post id starts with `virtual`; there is no stored
        // entry behind it, so no `.md` either.
        let is_virtual =
            root_get(rc, ctx, "post").get("id").and_then(Value::as_str).is_some_and(|id| id.starts_with("virtual"));
        let is_entry = !is_virtual
            && ctx_list
                .as_array()
                .map(|c| c.iter().any(|v| matches!(v.as_str(), Some("post") | Some("page"))))
                .unwrap_or(false);
        let llms_on = !matches!(site.get("llms_enabled"), Some(Value::Bool(false)))
            && site.get("llms_enabled").and_then(|v| v.as_str()) != Some("false");
        let private = matches!(site.get("is_private"), Some(Value::Bool(true)))
            || site.get("is_private").and_then(|v| v.as_str()) == Some("true");
        // Built from the page's own address: a canonical may name another
        // site, or the root. A page shown as the homepage has none there.
        let at_root = ctx_list.as_array().is_some_and(|c| c.iter().any(|v| v.as_str() == Some("home")));
        if is_entry && !at_root && llms_on && !private {
            tags.push(format!(
                r#"<link rel="alternate" type="text/markdown" href="{}.md" />"#,
                html_escape(meta.url().trim_end_matches('/'))
            ));
        }

        // Whether this page should be indexed at all.
        //
        // Three cases say no outright. A **preview** is an unpublished draft
        // behind a URL that is meant to be shareable with one reviewer, so
        // Ghost gives it `noindex,nofollow` and a `same-origin` referrer, and
        // so does this. An **error page** carries its status code, which is
        // already enough for a crawler, but a 404 that gets indexed anyway is
        // a page in the results that says "Page not found" — cheap to prevent.
        // Neither is followed: there is nothing on either worth crawling.
        //
        // The three archive switches are Vuuut's own and all default to
        // off (see `vuuut_core::seo::BOOL_SETTINGS`). Those keep `follow`:
        // telling a crawler not to *list* a tag archive is not a reason to
        // stop it reaching the posts on it.
        let is_error = meta.context.iter().any(|c| c.starts_with("error-"));
        let is_preview = meta.has("preview");
        if is_preview || is_error {
            tags.push(r#"<meta name="robots" content="noindex,nofollow" />"#.into());
        } else if (meta.has("tag") && vuuut_core::seo::flag(&site, "seo_noindex_tag_pages"))
            || (meta.has("author") && vuuut_core::seo::flag(&site, "seo_noindex_author_pages"))
            || (meta.has("paged") && vuuut_core::seo::flag(&site, "seo_noindex_paged_pages"))
        {
            tags.push(r#"<meta name="robots" content="noindex,follow" />"#.into());
        }
        tags.push(format!(
            r#"<meta name="referrer" content="{}" />"#,
            if is_preview { "same-origin" } else { vuuut_core::seo::referrer_policy(&site) }
        ));

        // Every language this page exists in. Beside the canonical link
        // because they answer the same question a crawler is asking —
        // "which URL is the real one for this content" — and `hreflang`
        // answers it per language rather than picking one.
        if vuuut_core::locales::hreflang_enabled(&site) {
            let translations = root_get(rc, ctx, "translations");
            // `@site.locale` is the language of *this page*; the site's
            // default is the first of `@site.locales`. Reading the former
            // pointed `x-default` at the Bengali URL on every Bengali page.
            let default_locale = site.get("locales").and_then(|l| l.get(0)).and_then(Value::as_str).unwrap_or("en");
            tags.extend(meta.hreflang_tags(&translations, default_locale));
        }

        // The rest of a paginated sequence. These stay on a paged archive
        // even though the social tags do not: prev/next is exactly how a
        // crawler is told that page 2 continues page 1 rather than duplicating
        // it.
        if let Some(prev) = meta.prev_url() {
            tags.push(format!(r#"<link rel="prev" href="{}" />"#, html_escape(&prev)));
        }
        if let Some(next) = meta.next_url() {
            tags.push(format!(r#"<link rel="next" href="{}" />"#, html_escape(&next)));
        }

        // Open Graph, Twitter cards and the schema.org block — suppressed
        // together on a paged archive and when structured data is switched
        // off, which is the decision `PageMeta` makes.
        tags.extend(meta.structured_data_tags());
        if let Some(schema) = meta.schema_tag() {
            tags.push(schema);
        }

        // generator. "Vuuut", matching the RSS feed's <generator>. It said
        // "Ghost x.y" — Ghost's version number, which describes the API this
        // port is compatible with, not the software that rendered the page.
        tags.push(r#"<meta name="generator" content="Vuuut" />"#.to_string());

        // RSS alternate (site feed) — the feed of this page's language:
        // `/bn/rss/` carries the Bengali posts, as `/bn/` lists them.
        let feed_prefix = match (
            site.get("is_multilingual").and_then(Value::as_bool),
            site.get("locale").and_then(Value::as_str),
            site.get("locales").and_then(|l| l.get(0)).and_then(Value::as_str),
        ) {
            (Some(true), Some(current), Some(default)) if !current.eq_ignore_ascii_case(default) => {
                format!("/{}", current.to_ascii_lowercase())
            }
            _ => String::new(),
        };
        tags.push(format!(
            r#"<link rel="alternate" type="application/rss+xml" title="{}" href="{}{}{}" />"#,
            html_escape(site.get("title").and_then(|t| t.as_str()).unwrap_or("")),
            origin.trim_end_matches('/'),
            feed_prefix,
            html_escape(site.get("feed_path").and_then(Value::as_str).unwrap_or("/rss/"))
        ));

        // Koenig card assets. A post can contain a gallery, a toggle or an
        // audio player whatever theme is active, so the styles that go with
        // them come from here rather than from the theme — the same split
        // Ghost makes. A theme turns them off with `card_assets: false` in
        // its package.json, usually because it styles the cards itself.
        let config = root_get(rc, ctx, "config");
        if config.get("card_assets").and_then(Value::as_bool).unwrap_or(true) {
            let version = config.get("card_assets_version").and_then(Value::as_str).unwrap_or("1");
            let js = vuuut_core::url::base(&format!("/public/cards.min.js?v={version}"));
            let css = vuuut_core::url::base(&format!("/public/cards.min.css?v={version}"));
            tags.push(format!(r#"<script defer src="{js}"></script>"#));
            tags.push(format!(r#"<link rel="stylesheet" type="text/css" href="{css}">"#));
        }

        // The comment-count script, which fills in every `{{comment_count}}`
        // placeholder on the page from one request to
        // `/members/api/comments/counts/`. It goes in whenever comments are
        // on at all, not just on posts: an index page is exactly where the
        // counts are wanted, and that is the page with no comments on it.
        let comments_enabled = site.get("comments_enabled").and_then(|v| v.as_str()).unwrap_or("off");
        if comments_enabled != "off" {
            let src = vuuut_core::url::base("/public/comment-counts.min.js");
            let api = vuuut_core::url::absolute(&origin, &vuuut_core::url::base("/members/api/comments/counts/"));
            tags.push(format!(
                r#"<script defer src="{src}" data-ghost-comments-counts-api="{}"></script>"#,
                html_escape(&api)
            ));
        }

        // accent color css var
        if let Some(accent) = site.get("accent_color").and_then(|a| a.as_str()).filter(|a| !a.is_empty()) {
            tags.push(format!(r#"<style>:root {{--ghost-accent-color: {accent};}}</style>"#));
        }

        // The site's own fonts (Settings → General → Typography): Google's
        // embed when one of them is Google's, and the variables themes read.
        let font = |key: &str| site.get(key).and_then(Value::as_str).unwrap_or("");
        tags.extend(vuuut_core::fonts::head_tags(font("heading_font"), font("body_font")));

        // The language switcher dropdown, on a page whose menu carries the
        // switcher. Injected like Portal so that no theme has to change; it
        // needs no API key.
        if let Some(switcher) = crate::language_switcher::head_tags(&site["language_switcher"]) {
            tags.push(switcher);
        }

        // Portal, then Sodo Search — Ghost's order. Both need the frontend
        // Content API key, which the render root carries; with no key the
        // scripts would load but every request they make would 401, so skip
        // them rather than emit tags that cannot work.
        let frontend_key = root_get(rc, ctx, "frontendKey").as_str().unwrap_or("").to_string();
        if !frontend_key.is_empty() {
            let origin = origin.trim_end_matches('/');
            let members = members_helper(&site, origin, &frontend_key);
            if !members.is_empty() {
                tags.push(members);
            }
            // Tools → Search and Filtering can swap Sodo for the built-in
            // engine (added by the renderer) or turn search off.
            let engine = site.get("search_engine").and_then(|v| v.as_str()).unwrap_or_default();
            if vuuut_core::site_search::Engine::from_key(engine) == vuuut_core::site_search::Engine::Sodo {
                tags.push(search_helper(&site, origin, &frontend_key));
            }
            // And the skin both of them wear — see `crate::system_skin`.
            let shop = root_get(rc, ctx, "shop");
            tags.push(crate::system_skin::head_tag(shop.get("dashboard_url").and_then(Value::as_str)));
        }

        // Then the announcement bar and the webmention endpoint, in Ghost's
        // order. Neither needs the Content API key: the bar reads
        // `/members/api/announcement/`, and the link is just a link.
        let announcement = announcement_bar(&site, &origin);
        if !announcement.is_empty() {
            tags.push(announcement);
        }
        tags.push(webmention_discovery(&origin));

        // code injection: site head, then post head
        if let Some(ci) = site.get("codeinjection_head").and_then(|c| c.as_str()).filter(|c| !c.is_empty()) {
            tags.push(ci.to_string());
        }
        if let Some(ci) = this.get("codeinjection_head").and_then(|c| c.as_str()).filter(|c| !c.is_empty()) {
            tags.push(ci.to_string());
        }

        write_out(rc, out, &format!("\n    {}\n", tags.join("\n    ")), false)
    }
}

/// The announcement bar (Ghost's Settings → Site → Announcement bar).
///
/// This emits Ghost's own widget rather than the markup, because the bar is
/// one of the few things on a page that cannot be decided on the server. The
/// audience is per-member — `announcement_visibility` holds some mix of
/// `visitors`, `free_members` and `paid_members` — so the answer differs by
/// visitor on a URL that is otherwise identical and cacheable; and a visitor
/// who dismisses the bar expects it to stay dismissed, which the script
/// remembers in `localStorage`. The content itself comes from
/// `/members/api/announcement/`, which applies the visibility rules against
/// the member cookie on the request.
///
/// The tag goes out whenever there is something to announce *and* somebody to
/// announce it to; an empty visibility list means nobody, so no tag.
pub(crate) fn announcement_bar(site: &serde_json::Value, origin: &str) -> String {
    let filled = site.get("announcement_content").and_then(|c| c.as_str()).is_some_and(|c| !c.is_empty())
        && site.get("announcement_visibility").and_then(|v| v.as_array()).is_some_and(|a| !a.is_empty());
    if !filled {
        return String::new();
    }
    let api = vuuut_core::url::absolute(origin, &vuuut_core::url::base("/members/api/announcement/"));
    let attrs = data_attributes(&[("announcement-bar", origin.trim_end_matches('/').to_string()), ("api-url", api)]);
    format!(
        r#"<script defer src="{}" {attrs} crossorigin="anonymous"></script>"#,
        crate::apps::announcement_bar_script_url()
    )
}

/// `<link rel="webmention">`, which is how another site finds out where to
/// send a webmention when it links to this one.
///
/// Without it the receiver in `vuuut_api::mentions` is unreachable by anything
/// that follows the protocol: a sender discovers the endpoint from the target
/// page, and a page that advertises nothing gets no mentions. Ghost emits this
/// unconditionally, social web setting or not, since the endpoint exists
/// either way.
pub(crate) fn webmention_discovery(origin: &str) -> String {
    format!(
        r#"<link href="{}" rel="webmention">"#,
        html_escape(&vuuut_core::url::absolute(origin, &vuuut_core::url::base("/webmentions/receive/")))
    )
}

pub struct VuuutFoot;
impl HelperDef for VuuutFoot {
    fn call<'reg: 'rc, 'rc>(
        &self,
        _h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let site = root_get(rc, ctx, "site");
        let this = current_value(rc, ctx);
        let mut parts = Vec::new();
        if let Some(ci) = site.get("codeinjection_foot").and_then(|c| c.as_str()).filter(|c| !c.is_empty()) {
            parts.push(ci.to_string());
        }
        if let Some(ci) = this.get("codeinjection_foot").and_then(|c| c.as_str()).filter(|c| !c.is_empty()) {
            parts.push(ci.to_string());
        }
        let tracker = root_get(rc, ctx, "config.click_tracker");
        if let (Some(base), Some(collection)) =
            (tracker.get("base").and_then(|v| v.as_str()), tracker.get("collection").and_then(|v| v.as_str()))
        {
            parts.push(format!(
                r#"<script defer src="{}/tracker.js" data-website="{}"{}{}{}></script>"#,
                handlebars::html_escape(base),
                handlebars::html_escape(collection),
                if tracker.get("consent").and_then(|v| v.as_bool()) == Some(true) {
                    " data-consent=\"required\""
                } else {
                    " data-consent=\"anonymous\""
                },
                if tracker.get("engagement").and_then(|v| v.as_bool()) == Some(true) {
                    " data-engagement=\"true\""
                } else {
                    ""
                },
                if tracker.get("persistent").and_then(|v| v.as_bool()) == Some(true) {
                    " data-identity=\"persistent\""
                } else {
                    ""
                }
            ));
        }
        // The store's cart badge: pages are cached for everyone, so the
        // count they were rendered with is not this visitor's. The script
        // asks the store and fills `[data-vs-cart-count]`. Only while the
        // store is on, which is when `shop` is in the page data.
        let shop = root_get(rc, ctx, "shop");
        if let (Some(src), Some(count)) =
            (shop.get("count_script_url").and_then(|v| v.as_str()), shop.get("count_url").and_then(|v| v.as_str()))
        {
            parts.push(format!(
                r#"<script defer src="{}" data-count-url="{}"></script>"#,
                handlebars::html_escape(src),
                handlebars::html_escape(count)
            ));
        }
        parts.push(demo_bar(&root_get(rc, ctx, "config.demo_bar")));
        let parts: Vec<String> = parts.into_iter().filter(|p| !p.is_empty()).collect();
        write_out(rc, out, &parts.join("\n"), false)
    }
}

/// The strip along the bottom of a theme demo: which theme it is, what it
/// costs and where to get it. Styled inline and under names of its own, so it
/// looks the same in every theme and no theme can break it.
fn demo_bar(bar: &serde_json::Value) -> String {
    let text = |k: &str| bar.get(k).and_then(|v| v.as_str()).map(handlebars::html_escape).unwrap_or_default();
    let name = text("name");
    if name.is_empty() {
        return String::new();
    }
    let price = text("price");
    let label =
        if price.is_empty() { format!("<b>{name}</b> theme demo") } else { format!("<b>{name}</b> theme, {price}") };
    let buy = match text("url") {
        url if url.is_empty() => String::new(),
        url => format!(r#"<a class="vuuut-db-buy" href="{url}" target="_blank" rel="noopener">Get this theme</a>"#),
    };
    let admin = match text("admin") {
        url if url.is_empty() => String::new(),
        url => format!(r#"<a href="{url}" target="_blank" rel="noopener nofollow">See the admin</a>"#),
    };
    format!(
        r#"<style>.vuuut-db{{position:fixed;left:50%;bottom:14px;transform:translateX(-50%);z-index:2147483000;display:flex;align-items:center;gap:14px;max-width:calc(100vw - 24px);box-sizing:border-box;padding:8px 8px 8px 18px;border-radius:999px;background:#1c1719;color:#fff;font:500 14px/1.2 system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;box-shadow:0 8px 30px rgba(0,0,0,.28)}}.vuuut-db span{{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}.vuuut-db a{{color:#fff;text-decoration:underline;text-underline-offset:3px;white-space:nowrap}}.vuuut-db a.vuuut-db-buy{{background:#fff;color:#1c1719;text-decoration:none;padding:9px 16px;border-radius:999px}}@media (max-width:560px){{.vuuut-db{{gap:10px;font-size:13px}}.vuuut-db a:not(.vuuut-db-buy){{display:none}}}}@media print{{.vuuut-db{{display:none}}}}</style><div class="vuuut-db" role="note" aria-label="Theme demo"><span>{label}</span>{admin}{buy}</div>"#
    )
}

/// The title of the page being rendered — Ghost's `meta/title.js`.
///
/// `page_format` is the suffix a paged archive gets, with `%` standing in for
/// the page number; `None` means Ghost's own default of `" (Page N)"`. It is
/// a parameter because `{{meta_title page=(t " (Page %)")}}` is how a theme
/// localises that suffix (Source does exactly that), and the helper and
/// `{{ghost_head}}` must not disagree about the result.
///
/// Three things here are easy to get wrong, and all three were:
///
/// * **A post or page is titled with its own title, nothing appended.** Ghost
///   returns `post.meta_title || post.title` and stops. Appending
///   `" - {site title}"` to every post — which this did — is a choice some
///   sites want, so it survives as the `seo_append_site_title` setting, off
///   by default.
/// * **The home page is the site title**, or the SEO title if one is set.
///   Not the title and the description joined.
/// * **A tag or author archive *does* get the site title appended** — that
///   one is Ghost's own behaviour, and a tag's `meta_title` replaces the
///   whole thing rather than just the name.
pub fn meta_title_text(rc: &RenderContext, ctx: &Context) -> String {
    meta_title_with(rc, ctx, None)
}

pub fn meta_title_with(rc: &RenderContext, ctx: &Context, page_format: Option<&str>) -> String {
    let this = current_resource(rc, ctx);
    let site = root_get(rc, ctx, "site");
    let site_title = root_get(rc, ctx, "site.title").as_str().unwrap_or_default().to_string();
    let ctx_list = root_get(rc, ctx, "context");
    let has = |name: &str| ctx_list.as_array().map(|a| a.iter().any(|c| c.as_str() == Some(name))).unwrap_or(false);
    let own =
        |key: &str| this.get(key).and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);

    // The suffix a page past the first carries. Ghost keys this off
    // `pagination.total > 1`, which counts *posts* and so labels the only
    // page of a short archive "(Page 1)"; this reads the page number, which
    // is what the suffix claims to be about.
    let page = root_get(rc, ctx, "pagination.page").as_u64().unwrap_or(1);
    let page_suffix =
        if page > 1 { page_format.unwrap_or(" (Page %)").replace('%', &page.to_string()) } else { String::new() };
    let with_site = |text: String| match site_title.is_empty() {
        true => format!("{text}{page_suffix}"),
        false => format!("{text} - {site_title}{page_suffix}"),
    };

    if has("home") {
        let site_meta = root_get(rc, ctx, "site.meta_title").as_str().unwrap_or_default().trim().to_string();
        return if site_meta.is_empty() { site_title } else { site_meta };
    }
    if has("author") && this.get("id").is_some() {
        return match own("meta_title") {
            Some(t) => t,
            None => with_site(own("name").unwrap_or_default()),
        };
    }
    if has("tag") && this.get("id").is_some() {
        return match own("meta_title") {
            Some(t) => t,
            None => with_site(own("name").unwrap_or_default()),
        };
    }
    if has("post") || has("page") {
        let title = own("meta_title").or_else(|| own("title")).unwrap_or_default();
        if title.is_empty() {
            return site_title;
        }
        // The site title is appended only if this site asked for it.
        return if vuuut_core::seo::flag(&site, "seo_append_site_title") && !site_title.is_empty() {
            format!("{title} - {site_title}")
        } else {
            title
        };
    }
    format!("{site_title}{page_suffix}")
}

pub fn meta_description_text(rc: &RenderContext, ctx: &Context) -> String {
    let this = current_resource(rc, ctx);
    let ctx_list = root_get(rc, ctx, "context");
    let is_home = ctx_list.as_array().map(|a| a.iter().any(|c| c.as_str() == Some("home"))).unwrap_or(false);
    if is_home {
        let meta = root_get(rc, ctx, "site.meta_description");
        let desc = root_get(rc, ctx, "site.description");
        meta.as_str()
            .filter(|s| !s.is_empty())
            .or_else(|| desc.as_str().filter(|s| !s.is_empty()))
            .unwrap_or_default()
            .to_string()
    } else {
        // Only what a person wrote. Ghost stops here deliberately: it does
        // *not* fall through to the automated 50-word excerpt, because a
        // truncated first paragraph is a worse search snippet than the one a
        // crawler composes from the page itself — and emitting one would hide
        // the gap from the SEO report, which reads the same chain.
        //
        // The card descriptions do keep falling through to the excerpt; that
        // chain lives in `crate::seo::PageMeta::card_description`, because a
        // share preview with no text is just a grey box.
        this.get("meta_description")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .or_else(|| this.get("custom_excerpt").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()))
            .or_else(|| this.get("description").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()))
            .or_else(|| this.get("bio").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()))
            .unwrap_or_default()
            .trim()
            .to_string()
    }
}

pub(crate) fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// lodash's `_.escape`, which `{{excerpt}}` runs its text through.
pub(crate) fn html_escape_full(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;")
}

/// handlebars' `escapeExpression`, which escapes two more characters than
/// lodash does. Ghost uses this one in `{{title}}`, `{{tags}}`, `{{tiers}}`.
pub(crate) fn escape_expression(s: &str) -> String {
    html_escape_full(s).replace('`', "&#x60;").replace('=', "&#x3D;")
}
