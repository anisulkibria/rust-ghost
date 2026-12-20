//! Tools → Slider & Carousel: the public half.
//!
//! A post, a page, a theme template (`{{slider "spring-sale"}}`) or a
//! page-builder layout never holds a slider, only a placeholder naming one —
//! `vuuut_core::sliders::placeholder`. [`expand_html`] runs over every page
//! this site renders and swaps each placeholder for the slider as it is
//! *now*: editing a slider updates every page it is on, a draft shows
//! nowhere, and a deleted one disappears everywhere at once.
//!
//! The markup comes from `vuuut_core::sliders::render`, the same function the
//! admin's preview calls. This module adds what needs the database: finding
//! the slider, and building slides from posts or pages when that is the
//! slider's source. Post slides carry only what the Content API would show
//! anyone — title, excerpt, feature image, primary tag, date, URL.
//!
//! It also serves the runtime (`assets/sliders.{css,js}`) under a URL that
//! carries a hash of the files, so they can be cached for good. The script
//! decides nothing: every slide is already in the page, and without it the
//! slider is a strip that scrolls.

use axum::http::header;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;
use vuuut_api::AppState;
use vuuut_core::sliders::{self as rules, RenderOpts, Slide, Slider};
use vuuut_db::repos;

static CSS: &str = include_str!("../assets/sliders.css");
static JS: &str = include_str!("../assets/sliders.js");

static PLACEHOLDER: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r#"<div class="kg-card kg-slider-card" data-slider="([a-z0-9-]{1,80})"></div>"#).expect("pattern")
});

fn version() -> &'static str {
    static V: LazyLock<String> = LazyLock::new(|| {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(CSS.as_bytes());
        h.update(JS.as_bytes());
        let hex = format!("{:x}", h.finalize());
        hex[..12].to_string()
    });
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/sliders/assets/{v}/sliders.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/sliders.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/sliders/assets/{v}/sliders.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/sliders.js"),
                )
                    .into_response()
            }),
        )
}

/// The stylesheet and script, as tags. Added once per page, before the first
/// slider, so the slider is styled from its first paint.
pub fn asset_tags() -> String {
    format!(
        r#"<link rel="stylesheet" href="{css}"><script defer src="{js}"></script>"#,
        css = rules::esc(&vuuut_core::url::base(&format!("/sliders/assets/{}/sliders.css", version()))),
        js = rules::esc(&vuuut_core::url::base(&format!("/sliders/assets/{}/sliders.js", version()))),
    )
}

/// Swap every slider placeholder in `html` for its slider. Cheap when there
/// are none: one substring test.
pub async fn expand_html(state: &AppState, html: String) -> String {
    if !html.contains("kg-slider-card") || !PLACEHOLDER.is_match(&html) {
        return html;
    }
    let mut found: HashMap<String, Option<(String, Slider)>> = HashMap::new();
    let handles: Vec<String> = PLACEHOLDER.captures_iter(&html).map(|c| c[1].to_string()).collect();
    let mut instance = 0usize;
    // Each placeholder renders on its own, so two copies of one slider get
    // two element ids.
    let mut rendered: Vec<String> = Vec::with_capacity(handles.len());
    for handle in &handles {
        if !found.contains_key(handle) {
            let row = repos::sliders::find_by_handle(&state.db, handle).await.ok().flatten();
            found.insert(handle.clone(), row.filter(|r| r.is_active()).map(|r| (r.name, r.data)));
        }
        let Some((name, data)) = &found[handle] else {
            rendered.push(String::new());
            continue;
        };
        instance += 1;
        // Random as well as counted: a page-builder layout is expanded before
        // the theme page around it, and both passes count from one.
        let dom_id = format!("vsl-{}{instance}", vuuut_core::ids::random_hex(4));
        rendered.push(render(state, name, data, &dom_id).await);
    }
    // A page-builder layout is expanded on its own first and then sits inside
    // the theme page, so the second pass may find the tags already there.
    let mut assets_added = html.contains("/sliders/assets/");
    let mut i = 0usize;
    PLACEHOLDER
        .replace_all(&html, |_: &regex::Captures<'_>| {
            let out = rendered.get(i).cloned().unwrap_or_default();
            i += 1;
            if out.is_empty() {
                return out;
            }
            if assets_added {
                out
            } else {
                assets_added = true;
                format!("{}{out}", asset_tags())
            }
        })
        .into_owned()
}

/// One slider as HTML, its slides fetched when they come from posts.
pub async fn render(state: &AppState, name: &str, data: &Slider, dom_id: &str) -> String {
    let slides = slides_for(state, data).await;
    rules::render(data, &slides, &RenderOpts { dom_id, label: name })
}

/// The slides to show: the slider's own, or ones made from posts or pages.
pub async fn slides_for(state: &AppState, data: &Slider) -> Vec<Slide> {
    let src = &data.source;
    if src.kind == "manual" {
        return data.slides.clone();
    }
    let mut filters: Vec<String> = Vec::new();
    // `tag_slug` keeps only [a-z0-9-], so this cannot change the filter's
    // meaning.
    let tag = rules::tag_slug(&src.tag);
    if !tag.is_empty() {
        filters.push(format!("tag:{tag}"));
    }
    if src.featured {
        filters.push("featured:true".into());
    }
    let filter = if filters.is_empty() { None } else { vuuut_nql::parse(&filters.join("+")).ok() };
    let kind = if src.kind == "pages" { "page" } else { "post" };
    let page = repos::posts::browse(
        &state.db,
        &repos::posts::BrowsePosts {
            filter,
            order: Some("published_at desc".into()),
            limit: src.limit.clamp(1, 24),
            page: 1,
            post_type: Some(kind.into()),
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
        .enumerate()
        .map(|(i, p)| {
            let s = |k: &str| p[k].as_str().unwrap_or("").to_string();
            let url = s("url");
            let excerpt = if src.show_excerpt {
                let e = p["custom_excerpt"].as_str().or(p["excerpt"].as_str()).unwrap_or("");
                let short: String = e.chars().take(170).collect();
                if e.chars().count() > 170 {
                    format!("{}…", short.trim_end())
                } else {
                    short
                }
            } else {
                String::new()
            };
            let eyebrow = if src.show_meta {
                let tag = p["primary_tag"]["name"].as_str().unwrap_or("");
                let date = p["published_at"]
                    .as_str()
                    .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok())
                    .map(|d| d.format("%-d %B %Y").to_string())
                    .unwrap_or_default();
                [tag.to_string(), date].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ")
            } else {
                String::new()
            };
            let slide = Slide {
                id: format!("p{i}"),
                image: s("feature_image"),
                alt: s("feature_image_alt"),
                bg: if p["feature_image"].as_str().is_none() { "#1f2937".into() } else { String::new() },
                bg2: if p["feature_image"].as_str().is_none() { "#4b5563".into() } else { String::new() },
                eyebrow,
                heading: s("title").replace('|', "/"),
                text: excerpt,
                button: src.button.clone(),
                url: url.clone(),
                link: url,
                anim: "fade-up".into(),
                ..Default::default()
            };
            // The same rules as a typed slide: a post's feature image or URL
            // that is not an ordinary address is dropped here too.
            let mut doc = Slider { slides: vec![slide], ..Slider::default() };
            doc = rules::normalise(doc);
            doc.slides.pop().unwrap_or_default()
        })
        .collect()
}
