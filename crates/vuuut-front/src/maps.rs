//! Tools → Maps: the public half.
//!
//! Two placeholders, both swapped by [`expand_html`] on every page:
//!
//! * a saved map — `vuuut_core::maps::placeholder`, left by the editor card,
//!   `{{map "slug"}}` and the builder widget;
//! * one point — `vuuut_core::maps::point_placeholder`, which the apps put
//!   on a listing's, a property's or a venue's page.
//!
//! Both are drawn by `vuuut_core::maps::render` in the style chosen under
//! Settings → Maps (or the map's own), so one switch restyles every map on
//! the site. The page carries the pins as data and a plain list of places;
//! `assets/maps.js` loads Leaflet only when a map comes into view.
//!
//! A map whose pins come from an app reads them at request time: the
//! Directory's published listings, the Properties app's homes, the Events
//! app's venues — each linking to its page on the site.

use axum::http::header;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use std::sync::LazyLock;
use vuuut_api::AppState;
use vuuut_core::maps::{self as rules, Pin, Settings, View};
use vuuut_db::repos::maps::{self as repo, Map};

static CSS: &str = include_str!("../assets/maps.css");
static JS: &str = include_str!("../assets/maps.js");

static PLACEHOLDER: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(rules::PLACEHOLDER_PATTERN).expect("pattern"));
static POINT: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(rules::POINT_PATTERN).expect("pattern"));

fn version() -> &'static str {
    static V: LazyLock<String> = LazyLock::new(|| {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(CSS.as_bytes());
        h.update(JS.as_bytes());
        format!("{:x}", h.finalize())[..12].to_string()
    });
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/maps/assets/{v}/maps.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/maps.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/maps/assets/{v}/maps.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/maps.js"),
                )
                    .into_response()
            }),
        )
}

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

/// The stylesheet and the runtime. The runtime fetches Leaflet itself, with
/// its integrity hash, when the first map nears the screen.
pub fn asset_tags() -> String {
    format!(
        r#"<link rel="stylesheet" href="{css}"><script defer src="{js}" data-leaflet-css="{lc}" data-leaflet-css-sri="{lcs}" data-leaflet-js="{lj}" data-leaflet-js-sri="{ljs}"></script>"#,
        css = rules::esc(&vuuut_core::url::base(&format!("/maps/assets/{}/maps.css", version()))),
        js = rules::esc(&vuuut_core::url::base(&format!("/maps/assets/{}/maps.js", version()))),
        lc = rules::esc(&vuuut_core::url::base(rules::LEAFLET_CSS)),
        lcs = rules::LEAFLET_CSS_SRI,
        lj = rules::esc(&vuuut_core::url::base(rules::LEAFLET_JS)),
        ljs = rules::LEAFLET_JS_SRI,
    )
}

/// The pins of a saved map: its own places, or an app's located things.
/// The public address of an app's located thing, by the map source name.
fn url_maker(state: &AppState, source: &str) -> Box<dyn Fn(&str) -> String + Send + Sync> {
    let get = |k: &str| state.settings.get_str(k);
    match source {
        "listings" => {
            let s = vuuut_core::directory::Settings::read(get);
            Box::new(move |slug| vuuut_core::url::base(&s.paths.public_path(&format!("/directory/{slug}/"))))
        }
        "properties" => {
            let s = vuuut_core::properties::Settings::read(get);
            Box::new(move |slug| vuuut_core::url::base(&s.paths.public_path(&format!("/properties/{slug}/"))))
        }
        _ => {
            let s = vuuut_core::events::Settings::read(get);
            Box::new(move |slug| vuuut_core::url::base(&s.paths.public_path(&format!("/events/venue/{slug}/"))))
        }
    }
}

pub async fn pins(state: &AppState, map: &Map) -> Vec<Pin> {
    match map.source.as_str() {
        "places" => {
            // Its own places, and the apps' listings, properties and venues
            // put on it from their editors — those read live (0085).
            let mut out = Vec::new();
            for p in repo::places(&state.db, &map.id).await {
                if !p.is_linked() {
                    out.extend(p.pin());
                    continue;
                }
                let Some(row) = repo::linked_row(&state.db, &p.app, &p.item_id).await else { continue };
                if let Some(mut pin) = row.pin() {
                    pin.url = url_maker(state, &p.app)(&row.slug);
                    if !p.tint.is_empty() {
                        pin.tint = p.tint.clone();
                    }
                    out.push(pin);
                }
            }
            out
        }
        source => {
            let url_of = url_maker(state, source);
            repo::source_rows(&state.db, source, &map.source_filter)
                .await
                .iter()
                .filter_map(|r| {
                    let mut p = r.pin()?;
                    p.url = url_of(&r.slug);
                    Some(p)
                })
                .collect()
        }
    }
}

/// What the page needs to draw a saved map.
pub async fn view(state: &AppState, map: &Map) -> View {
    let s = settings(state);
    View {
        name: map.name.clone(),
        style: if map.style.is_empty() { s.style.clone() } else { map.style.clone() },
        height: map.height,
        zoom: map.zoom,
        center: rules::coords(&map.center_lat, &map.center_lng),
        pins: pins(state, map).await,
        show_list: map.show_list != 0,
        search: map.search != 0,
        scroll_zoom: map.scroll_zoom != 0 || s.scroll_zoom,
        pin_tint: if map.pin_tint.is_empty() { s.pin.clone() } else { map.pin_tint.clone() },
    }
}

/// Swap every map placeholder in `html` — saved maps and single points.
pub async fn expand_html(state: &AppState, html: String) -> String {
    if !html.contains("kg-map-card") {
        return html;
    }
    let mut html = html;
    let mut n = 0usize;
    let mut drew_any = false;
    if PLACEHOLDER.is_match(&html) {
        let handles: Vec<String> = PLACEHOLDER.captures_iter(&html).map(|c| c[1].to_string()).collect();
        let mut rendered = Vec::with_capacity(handles.len());
        for handle in &handles {
            n += 1;
            let out = match repo::find_by_handle(&state.db, handle).await.ok().flatten() {
                Some(m) if m.is_active() => {
                    rules::render(&view(state, &m).await, &format!("vmp-{}{n}", vuuut_core::ids::random_hex(3)))
                }
                _ => String::new(),
            };
            drew_any |= !out.is_empty();
            rendered.push(out);
        }
        let mut i = 0usize;
        html = PLACEHOLDER
            .replace_all(&html, |_: &regex::Captures<'_>| {
                let out = rendered.get(i).cloned().unwrap_or_default();
                i += 1;
                out
            })
            .into_owned();
    }
    if POINT.is_match(&html) {
        let s = settings(state);
        html = POINT
            .replace_all(&html, |c: &regex::Captures<'_>| {
                n += 1;
                let (Ok(lat), Ok(lng)) = (c[1].parse::<f64>(), c[2].parse::<f64>()) else { return String::new() };
                let Some((lat, lng)) = rules::coords(&lat.to_string(), &lng.to_string()) else { return String::new() };
                let zoom = c[3].parse::<i64>().unwrap_or(15);
                let pin = Pin { lat, lng, title: rules::unescape(&c[4]), ..Pin::default() };
                drew_any = true;
                rules::render(&View::point(&s, pin, zoom, 320), &format!("vmp-{}{n}", vuuut_core::ids::random_hex(3)))
            })
            .into_owned();
    }
    if drew_any && !html.contains("/maps/assets/") {
        // Once, before the first map, so it is styled from its first paint.
        if let Some(at) = html.find(r#"<div class="kg-card vmp"#) {
            html.insert_str(at, &asset_tags());
        }
    }
    html
}
