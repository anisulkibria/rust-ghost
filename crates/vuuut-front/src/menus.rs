//! Tools → Navigations & Menus → Mega menus: the public half.
//!
//! A theme never holds a mega menu, only a placeholder naming one
//! (`vuuut_core::menus::mega::placeholder`), written by `{{navigation}}` when a
//! mega menu replaces the primary menu, or by `{{mega_menu "handle"}}`.
//! [`expand_html`] runs over every page and swaps each placeholder for the
//! menu as it is *now* — with its Latest-posts and Tags blocks filled from
//! the database — so editing a menu updates every page at once.
//!
//! It also:
//!
//! * serves the runtime (`assets/megamenu.{css,js}`) under a hashed URL. The
//!   script reads the theme's colours and font so the panels look native,
//!   positions panels, and runs hover, click, keyboard and mobile behaviour;
//!   without it panels still open on hover and focus;
//! * adds a small dropdown stylesheet ([`NAV_DROPDOWN_CSS`]) to pages whose
//!   ordinary `{{navigation}}` has sub-menus, so nested menus work in themes
//!   that never planned for them;
//! * honours a signed `?vmm_preview=` from the admin's "Preview on your
//!   site" link ([`preview_layer`]): that menu, even if it is not the primary
//!   one, for that one address, never cached and never indexed.

use axum::extract::{Request, State};
use axum::http::{header, HeaderValue};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;
use vuuut_api::AppState;
use vuuut_core::menus::mega::{self as rules, MegaMenu, PostCard, RenderOpts, Resolved, TagLink};
use vuuut_db::repos;

static CSS: &str = include_str!("../assets/megamenu.css");
static JS: &str = include_str!("../assets/megamenu.js");

static PLACEHOLDER: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r#"<div class="vmm-slot" data-mega-menu="([a-z0-9-]{1,80})"></div>"#).expect("pattern")
});

fn version() -> &'static str {
    static V: LazyLock<String> = LazyLock::new(|| {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(CSS.as_bytes());
        h.update(JS.as_bytes());
        let hex = hex::encode(h.finalize());
        hex[..12].to_string()
    });
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/megamenu/assets/{v}/megamenu.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/megamenu.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/megamenu/assets/{v}/megamenu.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/megamenu.js"),
                )
                    .into_response()
            }),
        )
}

/// The stylesheet and script, as tags.
pub fn asset_tags() -> String {
    format!(
        r#"<link rel="stylesheet" href="{css}"><script defer src="{js}"></script>"#,
        css = rules::esc(&vuuut_core::url::base(&format!("/megamenu/assets/{}/megamenu.css", version()))),
        js = rules::esc(&vuuut_core::url::base(&format!("/megamenu/assets/{}/megamenu.js", version()))),
    )
}

// ---------------------------------------------------------------------------
// preview on the real site
// ---------------------------------------------------------------------------

tokio::task_local! {
    static PREVIEW: Option<String>;
}

/// The menu a genuine `?vmm_preview=` names for this request, if any.
pub fn preview_id() -> Option<String> {
    PREVIEW.try_with(Clone::clone).ok().flatten()
}

fn secret(state: &AppState) -> Option<String> {
    state.settings.get_str("admin_session_secret").filter(|s| !s.is_empty())
}

/// Outside the page cache: a preview page is neither served from it nor
/// worth keeping, and it is marked so nothing downstream keeps it either.
pub async fn preview_layer(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let token = req.uri().query().and_then(|q| {
        form_urlencoded::parse(q.as_bytes()).find(|(k, _)| k == "vmm_preview").map(|(_, v)| v.into_owned())
    });
    let Some(token) = token else { return next.run(req).await };
    let id = secret(&state).and_then(|s| rules::check_preview(&s, &token, chrono::Utc::now().timestamp()));
    let Some(id) = id else { return next.run(req).await };
    let mut resp = PREVIEW.scope(Some(id), next.run(req)).await;
    let h = resp.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store, private"));
    h.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    resp
}

/// What `site.mega_menu` should be for this request: a previewed menu wins
/// over the one in use.
pub fn site_handle(site: &mut Value) {
    if let (Some(id), Value::Object(m)) = (preview_id(), site) {
        m.insert("mega_menu".into(), Value::String(id));
    }
}

// ---------------------------------------------------------------------------
// expanding placeholders
// ---------------------------------------------------------------------------

/// Swap every mega menu placeholder in `html` for its menu. Cheap when there
/// are none: one substring test. `path` is the page's own path, to mark the
/// current item.
pub async fn expand_html(state: &AppState, html: String, path: &str) -> String {
    let html = inject_nav_dropdown(html);
    if !html.contains("vmm-slot") || !PLACEHOLDER.is_match(&html) {
        return html;
    }
    let handles: Vec<String> = PLACEHOLDER.captures_iter(&html).map(|c| c[1].to_string()).collect();
    let mut found: HashMap<String, Option<(String, MegaMenu)>> = HashMap::new();
    let mut rendered: Vec<String> = Vec::with_capacity(handles.len());
    for (n, handle) in handles.iter().enumerate() {
        if !found.contains_key(handle) {
            let row = repos::menus::find_by_handle(&state.db, handle).await.ok().flatten();
            found.insert(handle.clone(), row.map(|r| (r.name, r.data)));
        }
        match &found[handle] {
            Some((name, data)) => {
                let dom_id = format!("vmm-{}{}", vuuut_core::ids::random_hex(3), n + 1);
                rendered.push(render(state, name, data, &dom_id, path, None).await);
            }
            None => rendered.push(String::new()),
        }
    }
    let mut assets_added = html.contains("/megamenu/assets/");
    let mut i = 0usize;
    PLACEHOLDER
        .replace_all(&html, |_: &regex::Captures<'_>| {
            let out = rendered.get(i).cloned().unwrap_or_default();
            i += 1;
            if out.is_empty() || assets_added {
                return out;
            }
            assets_added = true;
            format!("{}{out}", asset_tags())
        })
        .into_owned()
}

/// One mega menu as HTML, its posts and tags fetched.
pub async fn render(
    state: &AppState,
    name: &str,
    data: &MegaMenu,
    dom_id: &str,
    path: &str,
    open: Option<&str>,
) -> String {
    let resolved = resolve(state, data).await;
    let links = vuuut_core::top_pages::Links::read(|k| state.settings.get_str(k));
    let base = |u: &str| vuuut_core::url::base(&links.now(u));
    rules::render(data, &resolved, &RenderOpts { dom_id, label: name, current_path: path, base: &base, open })
}

/// What the menu's Latest-posts and Tags blocks show.
pub async fn resolve(state: &AppState, data: &MegaMenu) -> Resolved {
    let mut out = Resolved::default();
    for (key, tag, limit) in rules::posts_wanted(data) {
        out.posts.insert(key, latest_posts(state, &tag, limit).await);
    }
    if rules::wants_tags(data) {
        if let Ok((tags, _)) = repos::tags::browse(&state.db, None, Some("count.posts desc"), 24, 1, true, true).await {
            out.tags = tags
                .into_iter()
                .filter(|t| t.count_posts.unwrap_or(0) > 0)
                .filter_map(|t| {
                    let slug = t.slug?;
                    Some(TagLink {
                        name: t.name.unwrap_or_else(|| slug.clone()),
                        url: vuuut_core::url::base(&format!("/tag/{slug}/")),
                        count: t.count_posts.unwrap_or(0),
                    })
                })
                .collect();
        }
    }
    out
}

async fn latest_posts(state: &AppState, tag: &str, limit: i64) -> Vec<PostCard> {
    // `tag_slug` keeps only letters, digits and dashes, so this cannot change the filter.
    let tag = rules::tag_slug(tag);
    let filter = if tag.is_empty() { None } else { vuuut_nql::parse(&format!("tag:{tag}")).ok() };
    let page = repos::posts::browse(
        &state.db,
        &repos::posts::BrowsePosts {
            filter,
            order: Some("published_at desc".into()),
            limit: limit.clamp(1, 12),
            page: 1,
            post_type: Some("post".into()),
            public: true,
            include_authors: false,
            include_tags: true,
            ..Default::default()
        },
    )
    .await;
    let posts = page.map(|p| p.posts).unwrap_or_default();
    let json = crate::routes::posts_page_json(state, &posts, &Value::Null).await;
    json.iter()
        .map(|p| {
            let s = |k: &str| p[k].as_str().unwrap_or("").to_string();
            let excerpt = p["custom_excerpt"].as_str().or(p["excerpt"].as_str()).unwrap_or("");
            let short: String = excerpt.chars().take(110).collect();
            PostCard {
                title: s("title"),
                url: rules::safe_link(&s("url")),
                image: rules::safe_media(&s("feature_image")),
                excerpt: if excerpt.chars().count() > 110 { format!("{}…", short.trim_end()) } else { short },
                date: p["published_at"]
                    .as_str()
                    .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok())
                    .map(|d| d.format("%-d %b %Y").to_string())
                    .unwrap_or_default(),
                tag: p["primary_tag"]["name"].as_str().unwrap_or("").to_string(),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// dropdowns for the ordinary menu
// ---------------------------------------------------------------------------

/// Dropdowns for `{{navigation}}`'s built-in partial (`ul.nav-sub` inside
/// `li.nav-has-children`): hidden until hover or keyboard focus, panels in
/// the colours behind the menu (read by the script below), static and
/// indented on narrow screens where themes stack their menu. A theme with its
/// own navigation partial styles its own markup and never sees this.
pub const NAV_DROPDOWN_CSS: &str = r#"<style id="vuuut-nav-dropdown">
.nav li.nav-has-children{position:relative}
.nav li.nav-has-children>a::after{content:"";display:inline-block;width:.38em;height:.38em;margin-left:.45em;border:solid currentColor;border-width:0 1.5px 1.5px 0;transform:translateY(-.2em) rotate(45deg);opacity:.7}
.nav .nav-sub{position:absolute;top:100%;left:0;z-index:1000;min-width:210px;margin:0;padding:6px;list-style:none;display:block;text-align:left;visibility:hidden;opacity:0;transform:translateY(6px);transition:opacity .16s,transform .16s,visibility 0s .16s;background:var(--vuuut-nav-bg,#fff);color:var(--vuuut-nav-fg,#15171a);border-radius:10px;box-shadow:0 14px 36px rgba(0,0,0,.16),0 0 0 1px rgba(127,127,127,.16)}
.nav li:hover>.nav-sub,.nav li:focus-within>.nav-sub{visibility:visible;opacity:1;transform:none;transition-delay:0s}
.nav .nav-sub li{display:block;margin:0;padding:0;float:none}
.nav .nav-sub a{display:block;padding:8px 12px;border-radius:7px;white-space:nowrap;color:inherit;text-decoration:none;opacity:1;font-size:.95em}
.nav .nav-sub a:hover,.nav .nav-sub a:focus-visible{background:color-mix(in srgb,currentColor 8%,transparent)}
.nav .nav-sub li.nav-has-children>a::after{transform:translateY(-.1em) rotate(-45deg)}
.nav .nav-sub .nav-sub{top:-6px;left:100%}
@media (max-width:767px){.nav .nav-sub,.nav .nav-sub .nav-sub{position:static;visibility:visible;opacity:1;transform:none;box-shadow:none;background:none;color:inherit;padding:0 0 0 1em;min-width:0}.nav li.nav-has-children>a::after{display:none}}
</style><script>(function(){function bg(e){for(;e&&e.nodeType===1;e=e.parentElement){var c=getComputedStyle(e).backgroundColor,m=c.match(/[\d.]+/g);if(m&&(m.length<4||+m[3]>.6))return c}return'#fff'}function run(){document.querySelectorAll('.nav').forEach(function(n){if(!n.querySelector('.nav-sub'))return;n.style.setProperty('--vuuut-nav-bg',bg(n));n.style.setProperty('--vuuut-nav-fg',getComputedStyle(n).color)})}document.readyState==='loading'?document.addEventListener('DOMContentLoaded',run):run()})();</script>"#;

fn inject_nav_dropdown(html: String) -> String {
    if !html.contains(r#"<ul class="nav-sub">"#) || html.contains("vuuut-nav-dropdown") {
        return html;
    }
    match html.find("</head>") {
        Some(i) => {
            let mut out = String::with_capacity(html.len() + NAV_DROPDOWN_CSS.len());
            out.push_str(&html[..i]);
            out.push_str(NAV_DROPDOWN_CSS);
            out.push_str(&html[i..]);
            out
        }
        None => html,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dropdown_css_is_added_once_and_only_when_needed() {
        let plain = "<html><head></head><body><ul class=\"nav\"></ul></body></html>".to_string();
        assert_eq!(inject_nav_dropdown(plain.clone()), plain);
        let nested =
            "<html><head></head><body><ul class=\"nav\"><li><ul class=\"nav-sub\"></ul></li></ul></body></html>"
                .to_string();
        let once = inject_nav_dropdown(nested);
        assert_eq!(once.matches("vuuut-nav-dropdown").count(), 1);
        assert_eq!(inject_nav_dropdown(once.clone()), once);
    }

    #[test]
    fn the_placeholder_pattern_matches_what_core_writes() {
        let p = rules::placeholder("main-menu").unwrap();
        assert!(PLACEHOLDER.is_match(&p));
    }
}
