//! Tools → Maps: the rules, the tiles and the markup.
//!
//! A map is a set of pins drawn over map tiles: an office, a chain of shops
//! with a list beside it, a service area. Its pins are its own places, or
//! come from an app — the Directory's listings, the Properties app's homes,
//! the Events app's venues — so a store locator never has to be kept in
//! step by hand.
//!
//! The apps draw every map through here too. A listing, a property or a
//! venue page asks for [`point_placeholder`], and the site swaps it for a
//! map in the style chosen under Settings → Maps, so one switch restyles
//! every map on the site.
//!
//! Maps are drawn by Leaflet over free tiles that need no key: OpenStreetMap and
//! Esri. (CARTO's basemaps now draw "API key required" — don't use them.) The page carries the pins as data; `assets/maps.js`
//! (front) loads Leaflet only when a map scrolls into view.
//!
//! The queries are `vuuut_db::repos::maps`, the public half
//! `vuuut_front::maps`.

use serde_json::{json, Value};
use std::collections::HashMap;

pub use crate::sliders::esc;

// ---------------------------------------------------------------------------
// tiles
// ---------------------------------------------------------------------------

/// A tile style: key, label, tile address, attribution, maximum zoom.
pub struct Style {
    pub key: &'static str,
    pub label: &'static str,
    pub about: &'static str,
    pub tiles: &'static str,
    pub attribution: &'static str,
    pub max_zoom: u8,
}

pub const STYLES: &[Style] = &[
    Style { key: "voyager", label: "Clear streets", about: "Soft colours, clear labels — fits most sites", tiles: "https://server.arcgisonline.com/ArcGIS/rest/services/World_Street_Map/MapServer/tile/{z}/{y}/{x}", attribution: "Tiles &copy; <a href=\"https://www.esri.com/\">Esri</a> — Esri, HERE, Garmin, &copy; <a href=\"https://www.openstreetmap.org/copyright\">OpenStreetMap</a> contributors", max_zoom: 19 },
    Style { key: "streets", label: "Streets", about: "The classic OpenStreetMap look", tiles: "https://tile.openstreetmap.org/{z}/{x}/{y}.png", attribution: "&copy; <a href=\"https://www.openstreetmap.org/copyright\">OpenStreetMap</a> contributors", max_zoom: 19 },
    Style { key: "light", label: "Light", about: "Pale and quiet, so the pins stand out", tiles: "https://server.arcgisonline.com/ArcGIS/rest/services/Canvas/World_Light_Gray_Base/MapServer/tile/{z}/{y}/{x}", attribution: "Tiles &copy; <a href=\"https://www.esri.com/\">Esri</a> — Esri, HERE, Garmin, &copy; <a href=\"https://www.openstreetmap.org/copyright\">OpenStreetMap</a> contributors", max_zoom: 16 },
    Style { key: "dark", label: "Dark", about: "For dark sites", tiles: "https://server.arcgisonline.com/ArcGIS/rest/services/Canvas/World_Dark_Gray_Base/MapServer/tile/{z}/{y}/{x}", attribution: "Tiles &copy; <a href=\"https://www.esri.com/\">Esri</a> — Esri, HERE, Garmin, &copy; <a href=\"https://www.openstreetmap.org/copyright\">OpenStreetMap</a> contributors", max_zoom: 16 },
    Style { key: "satellite", label: "Satellite", about: "Aerial photographs", tiles: "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}", attribution: "Imagery &copy; Esri, Maxar, Earthstar Geographics", max_zoom: 19 },
];

pub fn style(key: &str) -> &'static Style {
    STYLES.iter().find(|s| s.key == key).unwrap_or(&STYLES[0])
}

pub fn is_style(key: &str) -> bool {
    STYLES.iter().any(|s| s.key == key)
}

/// Pin colours.
pub const TINTS: &[(&str, &str, &str)] = &[
    ("red", "Red", "#e5484d"),
    ("blue", "Blue", "#3e63dd"),
    ("green", "Green", "#30a46c"),
    ("amber", "Amber", "#f5a524"),
    ("purple", "Purple", "#8e4ec6"),
    ("teal", "Teal", "#12a594"),
    ("pink", "Pink", "#d6409f"),
    ("slate", "Slate", "#3a3f46"),
];

pub fn tint_hex(key: &str) -> &'static str {
    TINTS.iter().find(|(k, _, _)| *k == key).map(|(_, _, h)| *h).unwrap_or("#e5484d")
}

pub fn is_tint(key: &str) -> bool {
    TINTS.iter().any(|(k, _, _)| *k == key)
}

/// Where a map's pins come from: key, label, what it reads.
pub const SOURCES: &[(&str, &str, &str)] = &[
    ("places", "Places you add", "Pins you place yourself"),
    ("listings", "Directory listings", "Every published listing with a location (Apps → Directories)"),
    ("properties", "Properties", "Every home on the market with a location (Apps → Properties)"),
    ("venues", "Event venues", "Every venue with a location (Apps → Events)"),
];

pub fn is_source(key: &str) -> bool {
    SOURCES.iter().any(|(k, _, _)| *k == key)
}

/// Leaflet 1.9.4, vendored in `vuuut-front/assets/apps/` and served by the
/// site (root-relative; put the base path in front), with its published
/// integrity hashes, which the vendored files match.
pub const LEAFLET_CSS: &str = "/public/apps/leaflet-1.9.4/leaflet.css";
pub const LEAFLET_CSS_SRI: &str = "sha256-p4NxAoJBhIIN+hmNHrzRCf9tD/miZyoHS5obTRR9BMY=";
pub const LEAFLET_JS: &str = "/public/apps/leaflet-1.9.4/leaflet.js";
pub const LEAFLET_JS_SRI: &str = "sha256-20nQCchB9co0qIjJZRGuk2/Z9VM+kNiyxNV1lvTlZBo=";

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

pub const SETTING_STYLE: &str = "maps_style";
pub const SETTING_PIN: &str = "maps_pin";
pub const SETTING_SCROLL: &str = "maps_scroll_zoom";

/// Settings → Maps: how every map on the site looks unless a map says
/// otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub style: String,
    pub pin: String,
    pub scroll_zoom: bool,
}

impl Settings {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Settings {
        Settings {
            style: get(SETTING_STYLE).filter(|v| is_style(v)).unwrap_or_else(|| "voyager".into()),
            pin: get(SETTING_PIN).filter(|v| is_tint(v)).unwrap_or_else(|| "red".into()),
            scroll_zoom: get(SETTING_SCROLL).is_some_and(|v| v == "true"),
        }
    }
}

// ---------------------------------------------------------------------------
// coordinates and links
// ---------------------------------------------------------------------------

/// Decimal degrees from two fields, when both are in range.
pub fn coords(lat: &str, lng: &str) -> Option<(f64, f64)> {
    let lat: f64 = lat.trim().parse().ok()?;
    let lng: f64 = lng.trim().parse().ok()?;
    ((-90.0..=90.0).contains(&lat)
        && (-180.0..=180.0).contains(&lng)
        && lat.is_finite()
        && lng.is_finite()
        && !(lat == 0.0 && lng == 0.0))
        .then_some((lat, lng))
}

/// Six decimals is ten centimetres; more is noise.
pub fn fmt_coord(v: f64) -> String {
    let s = format!("{v:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.to_string()
    }
}

/// "Get directions" to a point, in whatever map app the visitor uses.
pub fn directions_url(lat: f64, lng: f64) -> String {
    format!("https://www.google.com/maps/dir/?api=1&destination={},{}", fmt_coord(lat), fmt_coord(lng))
}

/// "Get directions" to an address, when there are no coordinates.
pub fn directions_to(address: &str) -> String {
    if address.trim().is_empty() {
        return String::new();
    }
    format!("https://www.google.com/maps/dir/?api=1&destination={}", crate::social_media::encode(address.trim()))
}

/// Look an address up on OpenStreetMap: no key, no tracking.
pub fn search_url(address: &str) -> String {
    if address.trim().is_empty() {
        return String::new();
    }
    format!("https://www.openstreetmap.org/search?query={}", crate::social_media::encode(address.trim()))
}

// ---------------------------------------------------------------------------
// input
// ---------------------------------------------------------------------------

fn line(s: &str, max: usize) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().chars().take(max).collect()
}

fn on(v: &str) -> bool {
    matches!(v, "1" | "on" | "true")
}

/// A map as staff set it up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapInput {
    pub name: String,
    pub slug: String,
    pub status: String,
    pub style: String,
    pub height: i64,
    pub zoom: i64,
    pub center_lat: String,
    pub center_lng: String,
    pub source: String,
    pub source_filter: String,
    pub show_list: bool,
    pub search: bool,
    pub scroll_zoom: bool,
    pub pin_tint: String,
}

impl MapInput {
    pub fn from_form(form: &HashMap<String, String>) -> Result<MapInput, String> {
        let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        let name = line(get("name"), 120);
        if name.is_empty() {
            return Err("Give the map a name.".into());
        }
        let slug = crate::directory::slugify_ascii(if get("slug").trim().is_empty() { &name } else { get("slug") });
        let slug: String = slug.chars().take(80).collect::<String>().trim_matches('-').to_string();
        let (center_lat, center_lng) = match (get("center_lat").trim(), get("center_lng").trim()) {
            ("", "") => (String::new(), String::new()),
            (a, b) => match coords(a, b) {
                Some((la, ln)) => (fmt_coord(la), fmt_coord(ln)),
                None => return Err("The centre needs a latitude (-90 to 90) and a longitude (-180 to 180).".into()),
            },
        };
        Ok(MapInput {
            slug: if slug.is_empty() { "map".into() } else { slug },
            name,
            status: if get("status") == "draft" { "draft".into() } else { "active".into() },
            style: if is_style(get("style")) { get("style").into() } else { String::new() },
            height: get("height").trim().parse::<i64>().unwrap_or(420).clamp(200, 900),
            zoom: get("zoom").trim().parse::<i64>().unwrap_or(0).clamp(0, 19),
            center_lat,
            center_lng,
            source: if is_source(get("source")) { get("source").into() } else { "places".into() },
            source_filter: crate::directory::slugify(get("source_filter")).chars().take(120).collect(),
            show_list: on(get("show_list")),
            search: on(get("search")),
            scroll_zoom: on(get("scroll_zoom")),
            pin_tint: if is_tint(get("pin_tint")) { get("pin_tint").into() } else { String::new() },
        })
    }
}

/// A pin as staff place it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceInput {
    pub title: String,
    pub latitude: String,
    pub longitude: String,
    pub address: String,
    pub description: String,
    pub url: String,
    pub phone: String,
    pub image: String,
    pub tint: String,
    pub category: String,
}

impl PlaceInput {
    pub fn from_form(form: &HashMap<String, String>) -> Result<PlaceInput, String> {
        let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        let title = line(get("title"), 160);
        if title.is_empty() {
            return Err("Give the place a name.".into());
        }
        let Some((lat, lng)) = coords(get("latitude"), get("longitude")) else {
            return Err("Place the pin: enter its latitude and longitude, or look the address up.".into());
        };
        Ok(PlaceInput {
            title,
            latitude: fmt_coord(lat),
            longitude: fmt_coord(lng),
            address: line(get("address"), 300),
            description: line(get("description"), 1000),
            url: crate::calendars::clean_url(get("url")),
            phone: line(get("phone"), 60).chars().filter(|c| c.is_ascii_digit() || " +-().".contains(*c)).collect(),
            image: crate::reviews::clean_photo(get("image")),
            tint: if is_tint(get("tint")) { get("tint").into() } else { String::new() },
            category: line(get("category"), 80),
        })
    }
}

// ---------------------------------------------------------------------------
// drawing
// ---------------------------------------------------------------------------

/// One pin, from a place or an app.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pin {
    pub lat: f64,
    pub lng: f64,
    pub title: String,
    pub address: String,
    pub description: String,
    pub url: String,
    pub phone: String,
    pub image: String,
    pub tint: String,
    pub category: String,
    /// A few characters drawn on the pin itself (a price), or empty.
    pub label: String,
}

/// Everything a map on a page needs.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub name: String,
    pub style: String,
    pub height: i64,
    /// 0 fits every pin.
    pub zoom: i64,
    pub center: Option<(f64, f64)>,
    pub pins: Vec<Pin>,
    pub show_list: bool,
    pub search: bool,
    pub scroll_zoom: bool,
    pub pin_tint: String,
}

impl View {
    /// One pin on its own — a listing's, a property's, a venue's.
    pub fn point(s: &Settings, pin: Pin, zoom: i64, height: i64) -> View {
        View {
            name: pin.title.clone(),
            style: s.style.clone(),
            height,
            zoom,
            center: None,
            pins: vec![pin],
            show_list: false,
            search: false,
            scroll_zoom: s.scroll_zoom,
            pin_tint: s.pin.clone(),
        }
    }
}

/// The data the runtime draws from. It goes in an attribute, escaped.
pub fn config_json(v: &View) -> Value {
    let st = style(&v.style);
    json!({
        "tiles": st.tiles,
        "attribution": st.attribution,
        "maxZoom": st.max_zoom,
        "zoom": v.zoom,
        "center": v.center.map(|(a, b)| json!([a, b])),
        "scroll": v.scroll_zoom,
        "pin": tint_hex(&v.pin_tint),
        "pins": v.pins.iter().map(|p| json!({
            "lat": p.lat, "lng": p.lng, "title": p.title, "address": p.address, "text": p.description,
            "url": p.url, "phone": p.phone, "image": p.image, "label": p.label,
            "tint": if p.tint.is_empty() { Value::Null } else { json!(tint_hex(&p.tint)) },
            "dir": directions_url(p.lat, p.lng),
        })).collect::<Vec<_>>(),
    })
}

fn place_row(i: usize, p: &Pin) -> String {
    let addr = if p.address.is_empty() {
        String::new()
    } else {
        format!(r#"<span class="vmp-addr">{}</span>"#, esc(&p.address))
    };
    let text = if p.description.is_empty() {
        String::new()
    } else {
        format!(r#"<span class="vmp-text">{}</span>"#, esc(&p.description))
    };
    let links = {
        let mut l = vec![format!(
            r#"<a href="{}" target="_blank" rel="noopener">Directions</a>"#,
            esc(&directions_url(p.lat, p.lng))
        )];
        if !p.phone.is_empty() {
            l.push(format!(r#"<a href="tel:{}">{}</a>"#, esc(&p.phone.replace(' ', "")), esc(&p.phone)));
        }
        if !p.url.is_empty() {
            l.push(format!(r#"<a href="{}">More</a>"#, esc(&p.url)));
        }
        l.join("")
    };
    format!(
        r#"<li class="vmp-place" data-i="{i}"{cat}><button type="button" class="vmp-go"><i class="vmp-dot"{tint} aria-hidden="true"></i><b>{title}</b>{addr}{text}</button><span class="vmp-links">{links}</span></li>"#,
        cat = if p.category.is_empty() { String::new() } else { format!(r#" data-cat="{}""#, esc(&p.category)) },
        tint = if p.tint.is_empty() { String::new() } else { format!(r#" style="background:{}""#, tint_hex(&p.tint)) },
        title = esc(&p.title),
    )
}

/// A map block. Readable without its script: the places are a list with
/// directions links, and the canvas says what it is.
pub fn render(v: &View, dom_id: &str) -> String {
    if v.pins.is_empty() && v.center.is_none() {
        return String::new();
    }
    let list = if v.show_list && !v.pins.is_empty() {
        let rows: String = v.pins.iter().enumerate().map(|(i, p)| place_row(i, p)).collect();
        let search = if v.search && v.pins.len() > 3 {
            r#"<label class="vmp-search"><span class="vmp-sr">Find a place</span><input type="search" placeholder="Find a place…" data-vmp-search></label>"#
        } else {
            ""
        };
        format!(
            r#"<div class="vmp-side">{search}<ol class="vmp-places">{rows}</ol><p class="vmp-none" hidden>No place matches.</p></div>"#
        )
    } else {
        // Still in the page for people without the script.
        let first = v
            .pins
            .first()
            .map(|p| {
                format!(
                    r#"<a href="{}" target="_blank" rel="noopener">{}</a>"#,
                    esc(&directions_url(p.lat, p.lng)),
                    esc(if v.pins.len() == 1 { "Get directions" } else { "Directions to the first place" })
                )
            })
            .unwrap_or_default();
        format!(r#"<noscript><p class="vmp-noscript">{first}</p></noscript>"#)
    };
    format!(
        r#"<div class="kg-card vmp{with_list}" id="{id}" data-vmp="{cfg}"><div class="vmp-canvas" style="height:{h}px" role="region" aria-label="{label}"><p class="vmp-loading">Map of {name}</p></div>{list}</div>"#,
        with_list = if v.show_list && !v.pins.is_empty() { " vmp-with-list" } else { "" },
        id = esc(dom_id),
        cfg = esc(&config_json(v).to_string()),
        h = v.height.clamp(160, 900),
        label = esc(&format!("Map: {}", v.name)),
        name = esc(&v.name),
    )
}

// ---------------------------------------------------------------------------
// placeholders
// ---------------------------------------------------------------------------

/// A saved map, by its handle.
pub fn placeholder(handle: &str) -> Option<String> {
    crate::sliders::is_handle(handle).then(|| format!(r#"<div class="kg-card kg-map-card" data-map="{handle}"></div>"#))
}

pub const PLACEHOLDER_PATTERN: &str = r#"<div class="kg-card kg-map-card" data-map="([a-z0-9-]{1,80})"></div>"#;

/// One point — what an app page asks for. The site draws it in the style
/// from Settings → Maps. The title is escaped into the attribute and read
/// back by [`POINT_PATTERN`].
pub fn point_placeholder(lat: f64, lng: f64, zoom: i64, title: &str) -> String {
    let title: String = title.chars().filter(|c| !c.is_control()).take(120).collect();
    format!(
        r#"<div class="kg-card kg-map-card" data-point="{},{},{}" data-title="{}"></div>"#,
        fmt_coord(lat),
        fmt_coord(lng),
        zoom.clamp(1, 19),
        esc(&title).replace('|', "&#124;"),
    )
}

pub const POINT_PATTERN: &str = r#"<div class="kg-card kg-map-card" data-point="(-?[0-9.]{1,12}),(-?[0-9.]{1,12}),([0-9]{1,2})" data-title="([^"<>]{0,800})"></div>"#;

/// Undo the escaping [`point_placeholder`] did.
pub fn unescape(s: &str) -> String {
    s.replace("&#124;", "|")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn coordinates_are_checked_and_trimmed() {
        assert_eq!(coords(" 51.5072 ", "-0.1276"), Some((51.5072, -0.1276)));
        assert_eq!(coords("91", "0"), None);
        assert_eq!(coords("0", "0"), None);
        assert_eq!(coords("x", "1"), None);
        assert_eq!(fmt_coord(51.50720000), "51.5072");
        assert_eq!(fmt_coord(-0.12345678), "-0.123457");
        assert!(directions_url(51.5, -0.12).ends_with("destination=51.5,-0.12"));
        assert!(search_url("1 Main St, Bath").contains("openstreetmap") && search_url(" ").is_empty());
    }

    #[test]
    fn forms_are_cleaned() {
        let m = MapInput::from_form(&form(&[
            ("name", "Our shops"),
            ("height", "5000"),
            ("style", "neon"),
            ("source", "weird"),
            ("center_lat", ""),
            ("center_lng", ""),
        ]))
        .unwrap();
        assert_eq!((m.slug.as_str(), m.height, m.style.as_str(), m.source.as_str()), ("our-shops", 900, "", "places"));
        assert!(MapInput::from_form(&form(&[("name", "x"), ("center_lat", "200"), ("center_lng", "1")])).is_err());
        assert!(PlaceInput::from_form(&form(&[("title", "Office")])).is_err());
        let p = PlaceInput::from_form(&form(&[
            ("title", "Office"),
            ("latitude", "40.7128"),
            ("longitude", "-74.006"),
            ("url", "javascript:x"),
            ("phone", "+1 (212) 555-0100<script>"),
        ]))
        .unwrap();
        assert_eq!((p.url.as_str(), p.phone.as_str()), ("", "+1 (212) 555-0100"));
    }

    #[test]
    fn the_markup_carries_escaped_data_and_a_fallback() {
        let s = Settings::read(|_| None);
        let v = View::point(&s, Pin { lat: 1.5, lng: 2.5, title: "<b>\"Hi\"</b>".into(), ..Pin::default() }, 15, 320);
        let html = render(&v, "m1");
        assert!(!html.contains("<b>") && html.contains("&lt;b&gt;"));
        assert!(html.contains("data-vmp=\"{") && html.contains("Get directions"));
        assert!(render(&View { pins: vec![], center: None, ..v }, "m2").is_empty());
    }

    #[test]
    fn a_point_placeholder_round_trips() {
        let ph = point_placeholder(51.5, -0.12, 15, "Café \"Ünder\" | <x>");
        let re = regex::Regex::new(POINT_PATTERN).unwrap();
        let c = re.captures(&ph).expect("matches");
        assert_eq!((&c[1], &c[2], &c[3]), ("51.5", "-0.12", "15"));
        assert_eq!(unescape(&c[4]), "Café \"Ünder\" | <x>");
        assert!(placeholder("office").unwrap().contains(r#"data-map="office""#));
        assert!(placeholder("No").is_none());
    }
}
