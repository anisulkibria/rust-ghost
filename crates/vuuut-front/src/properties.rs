//! The property catalogue: `/properties/` (or wherever Settings moves it).
//!
//! Homes for sale and to rent — the agency's own and, with IDX, the MLS's —
//! rendered inside the active theme's layout with their own markup (`vh-`).
//!
//! A theme can take over the catalogue (`properties/index.hbs`, also used
//! for a type), a property (`properties/property.hbs`), the agents
//! (`properties/agents.hbs`) and an agent (`properties/agent.hbs`). It gets
//! the listings as JSON (`vuuut_db::repos::properties::property_json`) and
//! the parts with rules — the search, the enquiry form, favourites, the map,
//! the mortgage calculator, the MLS disclaimers — as ready-made HTML in
//! `forms.*` and `parts.*`, so every check stays here. Templates keep a
//! `.vh` element with `data-base` and `data-member` (`properties.base_attrs`)
//! for `properties.js`. Saved homes, compare and saved searches keep the
//! catalogue's own markup.
//!
//! * `/properties/` — search: where, buy or rent, type, price, beds, baths,
//!   size, features, sort; results as cards with a map beside them
//!   (`/properties/map.json` sends the pins). Members save a search and are
//!   emailed new matches (`/properties/searches/`).
//! * `/properties/{slug}/` — a property: gallery, facts, description,
//!   features, floor plans, open houses, tour and video, the map, the
//!   mortgage calculator, the agent and the enquiry form, and for an MLS
//!   listing "Listing courtesy of", the MLS's disclaimer and logo, and when
//!   the data was last updated. With IDX's "sign in after N listings" on,
//!   a visitor past N sees the photos and the price, and a sign-in prompt.
//! * `/properties/type/{slug}/`, `/properties/agents/`,
//!   `/properties/agent/{slug}/`, `/properties/saved/`, `/properties/compare/`.
//!
//! Writes — an enquiry, a favourite, a saved search — come from this site
//! (`same_origin`). The enquiry form also has a hidden trap field, a
//! minimum time to fill, a per-address daily cap and a rate limit. Nothing a
//! visitor typed reaches a link or a query unchecked: searches go through
//! `vuuut_core::properties::Filters`. Pages are personal (favourites, the
//! sign-in count) and never page-cached.

use crate::routes::render_virtual_page_as;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Json, Router,
};
use chrono::Utc;
use serde_json::json;
use std::collections::HashMap;
use vuuut_api::AppState;
use vuuut_core::properties::{self as rules, Filters, Market, Purpose, Settings};
use vuuut_core::property_feeds::{self as idx, Frequency, IdxSettings};
use vuuut_db::repos::properties as repo;
use vuuut_db::repos::property_feeds as feeds;

const BASE: &str = "/properties/";
static CSS: &str = include_str!("../assets/properties.css");
static JS: &str = include_str!("../assets/properties.js");
const SEEN_COOKIE: &str = "vh-seen";

fn version(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:x}")
}
fn css_version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| version(CSS));
    &V
}
fn js_version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| version(JS));
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/properties/", get(catalogue))
        .route("/properties", get(|| async { Redirect::permanent(&link(BASE)) }))
        .route(
            "/properties/assets/{v}/properties.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/properties.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/properties/assets/{v}/properties.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/properties.js"),
                )
                    .into_response()
            }),
        )
        .route("/properties/map.json", get(map_json))
        .route("/properties/type/{slug}/", get(type_page))
        .route("/properties/agents/", get(agents_page))
        .route("/properties/agent/{slug}/", get(agent_page))
        .route("/properties/saved/", get(saved_page))
        .route("/properties/saved/merge/", post(saved_merge))
        .route("/properties/compare/", get(compare_page))
        .route("/properties/searches/", get(searches_page).post(search_save))
        .route("/properties/searches/{id}/", post(search_action))
        .route("/properties/{slug}/", get(property_page))
        .route("/properties/{slug}/enquire/", post(enquire))
        .route("/properties/{slug}/save/", post(favorite))
}

fn ptime(t: Option<&str>) -> Option<chrono::DateTime<Utc>> {
    t.and_then(vuuut_core::dates::from_db_string)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

tokio::task_local! {
    static PATHS: rules::Paths;
}

fn public(path: &str) -> String {
    PATHS.try_with(|p| p.public_path(path)).unwrap_or_else(|_| path.into())
}

fn link(path: &str) -> String {
    vuuut_core::url::base(&public(path))
}

/// Moves the catalogue to the address chosen in Settings.
pub(crate) async fn addresses(
    State(state): State<AppState>,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let paths = rules::Paths::read(|k| state.settings.get_str(k));
    if paths != rules::Paths::default() {
        let path = req.uri().path().to_string();
        let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        if let Some(internal) = paths.internal_path(&path) {
            if let Ok(uri) = format!("{internal}{query}").parse::<axum::http::Uri>() {
                *req.uri_mut() = uri;
            }
        } else if (path == "/properties" || path.starts_with(BASE)) && req.method() == axum::http::Method::GET {
            return Redirect::permanent(&format!("{}{query}", vuuut_core::url::base(&paths.public_path(&path))))
                .into_response();
        }
    }
    PATHS.scope(paths, next.run(req)).await
}

fn assets(map: bool) -> String {
    // Maps are drawn by Tools → Maps: its runtime fetches Leaflet (with its
    // integrity hash) only when the map is opened.
    let leaflet = if map { crate::maps::asset_tags() } else { String::new() };
    format!(
        r#"{leaflet}<link rel="stylesheet" href="{}"><script src="{}" defer></script>"#,
        link(&format!("/properties/assets/{}/properties.css", css_version())),
        link(&format!("/properties/assets/{}/properties.js", js_version())),
    )
}

fn property_url(p: &repo::Property) -> String {
    link(&format!("/properties/{}/", p.slug))
}

fn back_to(path: &str, kind: &str, msg: &str) -> Response {
    let (p, frag) = match path.split_once('#') {
        Some((a, b)) => (a, format!("#{b}")),
        None => (path, String::new()),
    };
    let j = if p.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{}{j}{kind}={}{frag}", link(p), vuuut_core::social_media::encode(msg))).into_response()
}

fn wants_json(headers: &HeaderMap) -> bool {
    headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("application/json"))
}

// ---------------------------------------------------------------------------
// who is looking, and what the catalogue knows
// ---------------------------------------------------------------------------

struct Ctx {
    s: Settings,
    is: IdxSettings,
    member: Option<vuuut_api::members::Member>,
    favs: Vec<String>,
    types: Vec<repo::PropertyType>,
    agents: Vec<repo::Agent>,
    feeds: Vec<feeds::Feed>,
    flash: Option<(bool, String)>,
}

async fn ctx(state: &AppState, headers: &HeaderMap, q: &HashMap<String, String>) -> Ctx {
    let s = Settings::read(|k| state.settings.get_str(k));
    let is = IdxSettings::read(|k| state.settings.get_str(k));
    let member = vuuut_api::members::current_member(state, headers).await;
    let favs = match &member {
        Some(m) => feeds::favorite_ids(&state.db, &m.id).await,
        None => Vec::new(),
    };
    let flash = q
        .get("ok")
        .map(|m| (false, m.chars().take(200).collect()))
        .or_else(|| q.get("error").map(|m| (true, m.chars().take(200).collect())));
    Ctx {
        s,
        is,
        member,
        favs,
        types: repo::types(&state.db).await,
        agents: repo::agents(&state.db, true).await,
        feeds: feeds::feeds(&state.db).await,
        flash,
    }
}

async fn open(state: &AppState, headers: &HeaderMap, q: &HashMap<String, String>, path: &str) -> Result<Ctx, Response> {
    let c = ctx(state, headers, q).await;
    if !c.s.enabled {
        return Err(crate::render::error_page(state, StatusCode::NOT_FOUND, &public(path), headers.clone()).await);
    }
    Ok(c)
}

async fn page(
    state: &AppState,
    headers: &HeaderMap,
    path: &str,
    title: &str,
    excerpt: &str,
    image: Option<String>,
    html: String,
) -> Response {
    let mut r = render_virtual_page_as(
        state,
        headers,
        &public(path),
        title,
        excerpt,
        html,
        image,
        false,
        &[],
        serde_json::Map::new(),
        &["properties"],
    )
    .await;
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    r
}

// ---------------------------------------------------------------------------
// theme templates
// ---------------------------------------------------------------------------

/// The `properties/*.hbs` templates the active theme has, of `names`.
async fn theme_templates(state: &AppState, names: &[&str]) -> Vec<String> {
    let theme = state.theme.read().await.clone();
    names.iter().filter(|n| theme.has_template(n)).map(|n| n.to_string()).collect()
}

/// The `properties` object every theme template gets.
async fn catalogue_json(state: &AppState, c: &Ctx, map: bool) -> serde_json::Value {
    let counts = repo::type_counts(&state.db, true).await;
    json!({
        "title": c.s.title,
        "intro": c.s.intro,
        "url": link(BASE),
        "buy_url": format!("{}?purpose=sale", link(BASE)),
        "rent_url": format!("{}?purpose=rent", link(BASE)),
        "agents_url": if c.agents.is_empty() { serde_json::Value::Null } else { json!(link("/properties/agents/")) },
        "saved_url": link("/properties/saved/"),
        "compare_url": link("/properties/compare/"),
        "searches_url": if c.member.is_some() && c.is.alerts { json!(link("/properties/searches/")) } else { serde_json::Value::Null },
        "member": c.member.is_some(),
        "saved_count": c.favs.len(),
        "currency": c.s.currency,
        "area_unit": c.s.area_unit.label(),
        "map": map,
        // The catalogue's script and styles (and Leaflet when there's a map).
        "assets": assets(map),
        "base_attrs": format!(r#"data-base="{}" data-member="{}""#, esc(&link(BASE)), if c.member.is_some() { "1" } else { "" }),
        "types": c.types.iter().map(|t| repo::type_json(&c.s, t, counts.get(&t.id).copied().unwrap_or(0))).collect::<Vec<_>>(),
    })
}

/// A listing as a theme sees it, with whether this visitor saved it.
fn listing_json(c: &Ctx, p: &repo::Property) -> serde_json::Value {
    let mut v = repo::property_json(&c.s, p, &c.types, &c.agents);
    v["saved"] = json!(c.favs.contains(&p.id));
    v["save_url"] = json!(link(&format!("/properties/{}/save/", p.slug)));
    v
}

/// Renders `template` with `data` (plus `properties` and `flash`), never cached.
#[allow(clippy::too_many_arguments)]
async fn theme_page(
    state: &AppState,
    headers: &HeaderMap,
    c: &Ctx,
    path: &str,
    title: &str,
    excerpt: &str,
    image: Option<String>,
    map: bool,
    templates: &[String],
    mut data: serde_json::Map<String, serde_json::Value>,
) -> Response {
    data.insert("properties".into(), catalogue_json(state, c, map).await);
    data.insert(
        "flash".into(),
        c.flash.as_ref().map(|(e, m)| json!({ "error": e, "message": m })).unwrap_or(serde_json::Value::Null),
    );
    let mut r = render_virtual_page_as(
        state,
        headers,
        &public(path),
        title,
        excerpt,
        String::new(),
        image,
        false,
        templates,
        data,
        &["properties"],
    )
    .await;
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    r
}

fn type_of<'a>(c: &'a Ctx, p: &repo::Property) -> Option<&'a repo::PropertyType> {
    p.type_id.as_deref().and_then(|id| c.types.iter().find(|t| t.id == id))
}

fn agent_of<'a>(c: &'a Ctx, p: &repo::Property) -> Option<&'a repo::Agent> {
    p.agent_id.as_deref().and_then(|id| c.agents.iter().find(|a| a.id == id))
}

fn feed_of<'a>(c: &'a Ctx, p: &repo::Property) -> Option<&'a feeds::Feed> {
    p.feed_id.as_deref().and_then(|id| c.feeds.iter().find(|f| f.id == id))
}

/// "3 bd · 2.5 ba · 1,850 sq ft"
fn specs(s: &Settings, p: &repo::Property) -> Vec<(String, &'static str)> {
    let mut v = Vec::new();
    if p.bedrooms > 0 {
        v.push((p.bedrooms.to_string(), if p.bedrooms == 1 { "bed" } else { "beds" }));
    }
    let b = p.baths_label();
    if !b.is_empty() {
        v.push((b, if p.bathrooms == 1 && p.half_baths == 0 { "bath" } else { "baths" }));
    }
    let a = rules::area_label(p.area, s.area_unit);
    if !a.is_empty() {
        let (n, unit) = a.split_once(' ').unwrap_or((&a, ""));
        v.push((n.to_string(), if unit == "m²" { "m²" } else { "sq ft" }));
    }
    v
}

fn badge(p: &repo::Property) -> String {
    let m = p.market();
    let class = match m {
        Market::Available => {
            if p.purpose() == Purpose::Rent {
                "rent"
            } else {
                "sale"
            }
        }
        Market::UnderOffer => "offer",
        Market::Sold | Market::Let => "closed",
    };
    format!(r#"<span class="vh-badge vh-badge-{class}">{}</span>"#, esc(m.badge(p.purpose())))
}

fn heart(c: &Ctx, p: &repo::Property, big: bool) -> String {
    let on = c.favs.contains(&p.id);
    format!(
        r#"<form method="post" action="{a}" class="vh-fav-form" data-fav="{id}"><button type="submit" class="vh-fav{on}{big}" aria-pressed="{pr}" title="Save this home" aria-label="Save this home">{h}</button></form>"#,
        a = link(&format!("/properties/{}/save/", p.slug)),
        id = esc(&p.id),
        on = if on { " on" } else { "" },
        big = if big { " vh-fav-big" } else { "" },
        pr = on,
        h = if on { "♥" } else { "♡" },
    )
}

/// A property card.
fn card(c: &Ctx, p: &repo::Property) -> String {
    let t = type_of(c, p);
    let sp: String = specs(&c.s, p).iter().map(|(n, l)| format!("<span><b>{}</b> {}</span>", esc(n), l)).collect();
    let open =
        p.open_house_list().into_iter().find(|o| o.date.as_str() >= Utc::now().format("%Y-%m-%d").to_string().as_str());
    let courtesy = if p.is_idx() { idx::courtesy(&p.list_office, "") } else { String::new() };
    let new = ptime(p.published_at.as_deref()).is_some_and(|t| Utc::now() - t < chrono::Duration::days(7));
    format!(
        r#"<article class="vh-card" data-id="{id}"><a class="vh-card-img" href="{u}">{img}<span class="vh-card-badges">{badge}{new}{open}</span></a>{heart}
<label class="vh-compare-tick" title="Compare"><input type="checkbox" data-compare="{id}"> Compare</label>
<a class="vh-card-body" href="{u}"><span class="vh-price">{price}</span><span class="vh-specs">{sp}</span><span class="vh-card-title">{title}</span><span class="vh-card-loc">{loc}</span>{courtesy}</a></article>"#,
        id = esc(&p.id),
        u = property_url(p),
        img = if p.image.is_empty() {
            r#"<span class="vh-noimg">🏠</span>"#.to_string()
        } else {
            format!(r#"<img src="{}" alt="" loading="lazy">"#, esc(&p.image))
        },
        badge = badge(p),
        new = if new && p.market() == Market::Available {
            r#"<span class="vh-badge vh-badge-new">New</span>"#
        } else {
            ""
        },
        open = open
            .map(|o| format!(
                r#"<span class="vh-badge vh-badge-open">Open {}</span>"#,
                esc(&chrono::NaiveDate::parse_from_str(&o.date, "%Y-%m-%d")
                    .map(|d| d.format("%a %-d %b").to_string())
                    .unwrap_or_default())
            ))
            .unwrap_or_default(),
        heart = heart(c, p, false),
        price = esc(&p.price_label(&c.s.currency)),
        title = esc(&p.title),
        loc = esc(&[t.map(|t| t.name.clone()).unwrap_or_default(), p.short_location()]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")),
        courtesy = if courtesy.is_empty() {
            String::new()
        } else {
            format!(r#"<span class="vh-courtesy">{}</span>"#, esc(&courtesy))
        },
    )
}

/// The MLS's disclaimer and logo, when any listing on the page is theirs.
fn disclaimers(c: &Ctx, state: &AppState, shown: &[&repo::Property]) -> String {
    let mut ids: Vec<&str> = shown.iter().filter(|p| p.is_idx()).filter_map(|p| p.feed_id.as_deref()).collect();
    ids.sort();
    ids.dedup();
    let site = state.settings.get_str("title").unwrap_or_default();
    ids.iter()
        .filter_map(|id| c.feeds.iter().find(|f| f.id == *id))
        .map(|f| {
            let updated = f
                .last_sync_at
                .as_deref()
                .and_then(vuuut_core::dates::from_db_string)
                .map(|d| d.format("%-d %B %Y at %H:%M UTC").to_string())
                .unwrap_or_else(|| "recently".into());
            format!(
                r#"<aside class="vh-idx-note">{logo}<p>{text}</p></aside>"#,
                logo = if f.mls_logo.is_empty() {
                    String::new()
                } else {
                    format!(r#"<img src="{}" alt="{}" loading="lazy">"#, esc(&f.mls_logo), esc(&f.mls_name))
                },
                text = esc(&idx::disclaimer(&f.disclaimer, &f.mls_name, &site, &updated)),
            )
        })
        .collect()
}

fn flash(c: &Ctx) -> String {
    c.flash
        .as_ref()
        .map(|(e, m)| format!(r#"<p class="{}" role="status">{}</p>"#, if *e { "vh-error" } else { "vh-ok" }, esc(m)))
        .unwrap_or_default()
}

fn nav(c: &Ctx, active: &str) -> String {
    let item = |k: &str, l: &str, href: String| {
        format!(r#"<a class="vh-nav-item{on}" href="{href}">{l}</a>"#, on = if k == active { " on" } else { "" })
    };
    format!(
        r#"<nav class="vh-nav"><a class="vh-brand" href="{home}">{title}</a><span class="vh-nav-links">{buy}{rent}{agents}{saved}{searches}</span></nav>"#,
        home = link(BASE),
        title = esc(&c.s.title),
        buy = item("sale", "Buy", format!("{}?purpose=sale", link(BASE))),
        rent = item("rent", "Rent", format!("{}?purpose=rent", link(BASE))),
        agents =
            if c.agents.is_empty() { String::new() } else { item("agents", "Agents", link("/properties/agents/")) },
        saved = format!(
            r#"<a class="vh-nav-item{on}" href="{}">♡ Saved <span class="vh-count" data-saved-count>{}</span></a>"#,
            link("/properties/saved/"),
            if c.favs.is_empty() { String::new() } else { c.favs.len().to_string() },
            on = if active == "saved" { " on" } else { "" }
        ),
        searches = if c.member.is_some() && c.is.alerts {
            item("searches", "Alerts", link("/properties/searches/"))
        } else {
            String::new()
        },
    )
}

fn shell(c: &Ctx, active: &str, map: bool, main: &str) -> String {
    format!(
        r#"{assets}<div class="vh" data-base="{base}" data-member="{m}">{nav}{flash}{main}<div class="vh-compare-bar" data-compare-bar hidden><span data-compare-count></span><a class="vh-btn vh-btn-sm" data-compare-go href="{cmp}">Compare</a><button type="button" class="vh-link" data-compare-clear>Clear</button></div></div>"#,
        assets = assets(map),
        base = esc(&link(BASE)),
        m = if c.member.is_some() { "1" } else { "" },
        nav = nav(c, active),
        flash = flash(c),
        cmp = link("/properties/compare/"),
    )
}

// ---------------------------------------------------------------------------
// search
// ---------------------------------------------------------------------------

/// The query string's filters, with city and type checked against what exists.
async fn filters(state: &AppState, q: &HashMap<String, String>) -> Filters {
    let mut f = Filters::from_query(|k| q.get(k).cloned());
    if !f.city.is_empty() {
        let cities = repo::cities(&state.db).await;
        match cities.iter().find(|(c, _)| c.eq_ignore_ascii_case(&f.city)) {
            Some((c, _)) => f.city = c.clone(),
            None => {
                // An unknown place becomes a text search, so "Portland, ME" still finds Portland.
                f.q = if f.q.is_empty() { f.city.clone() } else { format!("{} {}", f.q, f.city) };
                f.city = String::new();
            }
        }
    }
    f
}

fn search_form(c: &Ctx, f: &Filters, cities: &[(String, i64)], action: &str) -> String {
    let opt = |v: &str, l: &str, cur: &str| {
        format!(r#"<option value="{}"{}>{}</option>"#, esc(v), if v == cur { " selected" } else { "" }, esc(l))
    };
    let types: String = std::iter::once(opt("", "Any type", &f.type_slug))
        .chain(c.types.iter().map(|t| opt(&t.slug, &t.name, &f.type_slug)))
        .collect();
    let beds: String = ["", "1", "2", "3", "4", "5"]
        .iter()
        .map(|b| {
            opt(
                b,
                if b.is_empty() { "Any beds" } else { b },
                &if f.beds > 0 { f.beds.to_string() } else { String::new() },
            )
            .replace(&format!(">{b}<"), &format!(">{b}+ beds<"))
        })
        .collect();
    let baths: String = ["", "1", "2", "3", "4"]
        .iter()
        .map(|b| {
            opt(
                b,
                if b.is_empty() { "Any baths" } else { b },
                &if f.baths > 0 { f.baths.to_string() } else { String::new() },
            )
            .replace(&format!(">{b}<"), &format!(">{b}+ baths<"))
        })
        .collect();
    let sorts: String = rules::SORTS.iter().map(|(k, l)| opt(k, l, f.sort)).collect();
    let city_list: String = cities.iter().map(|(cname, _)| format!(r#"<option value="{}">"#, esc(cname))).collect();
    let mut groups: Vec<&str> = Vec::new();
    for x in rules::FEATURES {
        if !groups.contains(&x.2) {
            groups.push(x.2);
        }
    }
    let feats: String = groups
        .iter()
        .map(|g| {
            format!(
                r#"<fieldset><legend>{g}</legend>{}</fieldset>"#,
                rules::FEATURES
                    .iter()
                    .filter(|x| x.2 == *g)
                    .map(|x| format!(
                        r#"<label><input type="checkbox" name="feature" value="{k}"{c}> {l}</label>"#,
                        k = x.0,
                        l = esc(x.1),
                        c = if f.features.contains(&x.0) { " checked" } else { "" }
                    ))
                    .collect::<String>()
            )
        })
        .collect();
    let purpose = |k: &str, l: &str| {
        format!(
            r#"<label class="vh-seg-opt"><input type="radio" name="purpose" value="{k}"{c}><span>{l}</span></label>"#,
            c = if f.purpose.unwrap_or("") == k { " checked" } else { "" }
        )
    };
    let more_open = !f.features.is_empty() || f.min_area > 0 || f.baths > 0;
    format!(
        r#"<form class="vh-search" method="get" action="{action}" data-search>
<div class="vh-seg">{a}{b}{cc}</div>
<div class="vh-search-row"><label class="vh-search-where"><span class="vh-sr">Where</span><input name="q" value="{qv}" placeholder="City, neighbourhood, address, ZIP or MLS #" list="vh-cities" autocomplete="off"></label><datalist id="vh-cities">{city_list}</datalist>
<select name="type" aria-label="Property type">{types}</select>
<span class="vh-price-range"><input name="min_price" inputmode="numeric" value="{minp}" placeholder="Min price" aria-label="Minimum price"><input name="max_price" inputmode="numeric" value="{maxp}" placeholder="Max price" aria-label="Maximum price"></span>
<select name="beds" aria-label="Bedrooms">{beds}</select>
<button class="vh-btn" type="submit">Search</button></div>
<details class="vh-more"{open}><summary>More filters{fc}</summary><div class="vh-more-body"><div class="vh-more-row"><select name="baths" aria-label="Bathrooms">{baths}</select>
<label class="vh-inline">Min size <input name="min_area" inputmode="numeric" value="{area}" placeholder="{unit}"></label>
<label class="vh-inline">Sort <select name="sort">{sorts}</select></label></div><div class="vh-feature-grid">{feats}</div></div></details></form>"#,
        a = purpose("", "All"),
        b = purpose("sale", "Buy"),
        cc = purpose("rent", "Rent"),
        qv = esc(&if f.city.is_empty() {
            f.q.clone()
        } else if f.q.is_empty() {
            f.city.clone()
        } else {
            format!("{} {}", f.q, f.city)
        }),
        minp = if f.min_price > 0 { (f.min_price / 100).to_string() } else { String::new() },
        maxp = if f.max_price > 0 { (f.max_price / 100).to_string() } else { String::new() },
        open = if more_open { " open" } else { "" },
        fc = if f.features.is_empty() { String::new() } else { format!(" · {}", f.features.len()) },
        area = if f.min_area > 0 { f.min_area.to_string() } else { String::new() },
        unit = c.s.area_unit.label(),
    )
}

/// The query string to keep on links: the checkbox features become one list.
fn normalized_query(q: &HashMap<String, String>, raw: Option<&str>) -> HashMap<String, String> {
    let mut m = q.clone();
    if let Some(r) = raw {
        let feats: Vec<String> =
            form_urlencoded::parse(r.as_bytes()).filter(|(k, _)| k == "feature").map(|(_, v)| v.into_owned()).collect();
        if !feats.is_empty() {
            m.insert("features".into(), feats.join(","));
        }
    }
    m
}

async fn catalogue(
    State(state): State<AppState>,
    headers: HeaderMap,
    uri: axum::http::Uri,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let c = match open(&state, &headers, &q, BASE).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let q = normalized_query(&q, uri.query());
    let f = filters(&state, &q).await;
    results_page(&state, &headers, &c, f, BASE, None).await
}

async fn type_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    uri: axum::http::Uri,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}type/{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(t) = c.types.iter().find(|t| t.slug == slug).cloned() else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    let q = normalized_query(&q, uri.query());
    let mut f = filters(&state, &q).await;
    f.type_slug = t.slug.clone();
    results_page(&state, &headers, &c, f, &path, Some(&t)).await
}

async fn results_page(
    state: &AppState,
    headers: &HeaderMap,
    c: &Ctx,
    f: Filters,
    path: &str,
    ty: Option<&repo::PropertyType>,
) -> Response {
    let map_style = vuuut_core::maps::style(&crate::maps::settings(state).style);
    let per = c.s.per_page;
    let (list, total) =
        vuuut_api::property_feeds::search(&state.db, &c.s, &f, per, (f.page - 1) * per, None, false).await;
    let cities = repo::cities(&state.db).await;
    let pages = ((total + per - 1) / per).max(1);
    let qs = f.query_string(0);
    let page_link = |n: i64| format!("{}?{}", link(path), f.query_string(n));
    let pager = if pages > 1 {
        let mut out = String::new();
        if f.page > 1 {
            out.push_str(&format!(
                r#"<a class="vh-page" href="{}" rel="prev">‹ Previous</a>"#,
                esc(&page_link(f.page - 1))
            ));
        }
        out.push_str(&format!(r#"<span class="vh-page-info">Page {} of {pages}</span>"#, f.page));
        if f.page < pages {
            out.push_str(&format!(
                r#"<a class="vh-page" href="{}" rel="next">Next ›</a>"#,
                esc(&page_link(f.page + 1))
            ));
        }
        format!(r#"<nav class="vh-pager">{out}</nav>"#)
    } else {
        String::new()
    };
    let cards: String = list.iter().map(|p| card(c, p)).collect();
    let heading = match (ty, f.purpose, f.city.is_empty()) {
        (Some(t), _, _) => {
            format!("{} {}", t.name, f.purpose.map(|p| if p == "rent" { "to rent" } else { "for sale" }).unwrap_or(""))
        }
        (None, Some("rent"), true) => "Homes to rent".into(),
        (None, Some(_), true) => "Homes for sale".into(),
        (None, Some("rent"), false) => format!("Homes to rent in {}", f.city),
        (None, Some(_), false) => format!("Homes for sale in {}", f.city),
        (None, None, false) => format!("Homes in {}", f.city),
        (None, None, true) => c.s.title.clone(),
    };
    let save = if f.is_empty() || !c.is.alerts {
        String::new()
    } else if c.member.is_some() {
        let opts: String = Frequency::ALL
            .iter()
            .map(|x| {
                format!(
                    r#"<option value="{}"{}>{}</option>"#,
                    x.key(),
                    if *x == Frequency::Daily { " selected" } else { "" },
                    esc(x.label())
                )
            })
            .collect();
        format!(
            r#"<details class="vh-save-search"><summary class="vh-btn vh-btn-ghost vh-btn-sm">🔔 Save search</summary><form method="post" action="{a}" class="vh-pop"><input type="hidden" name="query" value="{qs}"><label>Name<input name="name" value="{name}" maxlength="120"></label><label>Email me new matches<select name="frequency">{opts}</select></label><button class="vh-btn vh-btn-sm" type="submit">Save</button></form></details>"#,
            a = link("/properties/searches/"),
            qs = esc(&qs),
            name = esc(&idx::search_name(
                &f,
                ty.map(|t| t.name.as_str()).or_else(|| c
                    .types
                    .iter()
                    .find(|t| t.slug == f.type_slug)
                    .map(|t| t.name.as_str()))
            )),
        )
    } else {
        r##"<a class="vh-btn vh-btn-ghost vh-btn-sm" href="#/portal/signup" data-portal="signup">🔔 Get alerts for this search</a>"##.to_string()
    };
    let map_on = c.is.map && total > 0;
    let toggles = if map_on {
        r#"<div class="vh-view-toggle" role="group" aria-label="View"><button type="button" class="on" data-view="list">List</button><button type="button" data-view="split">Map</button></div>"#
    } else {
        ""
    };
    let refs: Vec<&repo::Property> = list.iter().collect();
    let intro = if f.is_empty() && ty.is_none() && !c.s.intro.is_empty() {
        format!(r#"<p class="vh-lede">{}</p>"#, esc(&c.s.intro))
    } else {
        ty.filter(|t| !t.description.is_empty())
            .map(|t| format!(r#"<p class="vh-lede">{}</p>"#, esc(&t.description)))
            .unwrap_or_default()
    };
    let quick = if f.is_empty() && ty.is_none() && !c.types.is_empty() {
        format!(
            r#"<div class="vh-quick">{}</div>"#,
            c.types
                .iter()
                .map(|t| format!(
                    r#"<a class="vh-chip" href="{}">{}</a>"#,
                    link(&format!("/properties/type/{}/", t.slug)),
                    esc(&t.name)
                ))
                .collect::<String>()
        )
    } else {
        String::new()
    };
    let templates = theme_templates(state, &["properties/index"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("heading".into(), json!(heading.trim()));
        data.insert(
            "intro".into(),
            json!(if f.is_empty() && ty.is_none() {
                c.s.intro.clone()
            } else {
                ty.map(|t| t.description.clone()).unwrap_or_default()
            }),
        );
        data.insert("total".into(), json!(total));
        data.insert("list".into(), json!(list.iter().map(|p| listing_json(c, p)).collect::<Vec<_>>()));
        data.insert("type".into(), ty.map(|t| repo::type_json(&c.s, t, total)).unwrap_or(serde_json::Value::Null));
        data.insert("searching".into(), json!(!f.is_empty()));
        data.insert("purpose".into(), json!(f.purpose));
        data.insert("map_src".into(), json!(format!("{}?{}", link("/properties/map.json"), qs)));
        data.insert(
            "pagination".into(),
            json!({
                "page": f.page, "pages": pages,
                "prev_url": if f.page > 1 { json!(page_link(f.page - 1)) } else { serde_json::Value::Null },
                "next_url": if f.page < pages { json!(page_link(f.page + 1)) } else { serde_json::Value::Null },
            }),
        );
        data.insert("forms".into(), json!({ "search": search_form(c, &f, &cities, &link(path)), "save_search": save }));
        data.insert("parts".into(), json!({ "disclaimers": disclaimers(c, state, &refs) }));
        return theme_page(state, headers, c, path, heading.trim(), &c.s.intro, None, map_on, &templates, data).await;
    }
    let main = format!(
        r#"<header class="vh-hero"><h1>{h}</h1>{intro}</header>{form}{quick}
<div class="vh-results-head"><span class="vh-count-line">{n}</span><span class="vh-row">{save}{toggles}</span></div>
<div class="vh-results" data-results data-map-src="{msrc}"><div class="vh-grid">{cards}</div><div class="vh-map" data-map data-tiles="{tiles}" data-attribution="{tattr}" data-max="{tmax}" hidden></div></div>{empty}{pager}{disc}"#,
        h = esc(heading.trim()),
        form = search_form(c, &f, &cities, &link(path)),
        n = esc(&format!("{total} {}", if total == 1 { "home" } else { "homes" })),
        msrc = esc(&format!("{}?{}", link("/properties/map.json"), qs)),
        tiles = esc(map_style.tiles),
        tattr = esc(map_style.attribution),
        tmax = map_style.max_zoom,
        empty = if list.is_empty() {
            r#"<div class="vh-empty"><b>No homes match yet.</b><p>Try a wider price range, fewer filters, or another area.</p></div>"#
        } else {
            ""
        },
        disc = disclaimers(c, state, &refs),
    );
    page(state, headers, path, &heading, &c.s.intro, None, shell(c, f.purpose.unwrap_or(""), map_on, &main)).await
}

/// Pins for the map: every match with coordinates (up to 1,000).
async fn map_json(
    State(state): State<AppState>,
    uri: axum::http::Uri,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let s = Settings::read(|k| state.settings.get_str(k));
    if !s.enabled {
        return StatusCode::NOT_FOUND.into_response();
    }
    let q = normalized_query(&q, uri.query());
    let f = filters(&state, &q).await;
    let (list, _) = vuuut_api::property_feeds::search(&state.db, &s, &f, 1000, 0, None, true).await;
    let pins: Vec<serde_json::Value> = list
        .iter()
        .filter_map(|p| {
            let (lat, lng) = p.public_coords()?;
            Some(json!({
                "id": p.id, "lat": lat, "lng": lng, "url": property_url(p), "title": p.title,
                "price": p.price_label(&s.currency), "image": p.image, "market": p.market().key(),
                "beds": p.bedrooms, "baths": p.baths_label(), "short": short_price(p.price_cents, p.price_poa != 0),
            }))
        })
        .collect();
    ([(header::CACHE_CONTROL, "private, max-age=60")], Json(json!({ "pins": pins }))).into_response()
}

/// "$450k", "$1.2m" — the label on a map pin.
fn short_price(cents: i64, poa: bool) -> String {
    let d = cents / 100;
    match d {
        _ if poa || d <= 0 => "POA".into(),
        0..=9_999 => format!("{d}"),
        10_000..=999_999 => format!("{}k", d / 1000),
        _ => format!("{:.1}m", d as f64 / 1_000_000.0).replace(".0m", "m"),
    }
}

// ---------------------------------------------------------------------------
// a property
// ---------------------------------------------------------------------------

fn seen_count(headers: &HeaderMap) -> i64 {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|c| c.split(';'))
        .find_map(|kv| kv.trim().strip_prefix(&format!("{SEEN_COOKIE}=")).and_then(|v| v.parse::<i64>().ok()))
        .unwrap_or(0)
        .clamp(0, 10_000)
}

async fn property_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(p) = repo::by_slug(&state.db, &slug).await.filter(|p| p.is_published()) else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    // IDX lead capture: past N listings, a visitor is asked to sign in.
    let seen = seen_count(&headers) + 1;
    let gated = c.member.is_none() && c.is.registration_after > 0 && seen > c.is.registration_after;
    if !gated {
        repo::add_view(&state.db, &p.id).await;
    }
    let t = type_of(&c, &p);
    let a = agent_of(&c, &p);
    let f = feed_of(&c, &p);
    let images = p.images();
    let today = Utc::now().date_naive();
    let gallery = match images.len() {
        0 => r#"<div class="vh-gallery vh-gallery-empty"><span class="vh-noimg">🏠</span></div>"#.to_string(),
        n => format!(
            r#"<div class="vh-gallery vh-gallery-{k}" data-gallery>{imgs}{all}</div>"#,
            k = n.min(5),
            imgs = images
                .iter()
                .take(5)
                .enumerate()
                .map(|(i, u)| format!(
                    r#"<a href="{u}" class="vh-gal-item" data-index="{i}"><img src="{u}" alt="" {lazy}></a>"#,
                    u = esc(u),
                    lazy = if i == 0 { "fetchpriority=\"high\"" } else { "loading=\"lazy\"" }
                ))
                .collect::<String>(),
            all = if n > 1 {
                format!(r#"<button type="button" class="vh-gal-all" data-gallery-open>▦ All {n} photos</button>"#)
            } else {
                String::new()
            },
        ),
    };
    let photo_list = format!(
        r#"<script type="application/json" data-photos>{}</script>"#,
        serde_json::to_string(&images).unwrap_or_default().replace('<', "\\u003c")
    );
    let mut facts: Vec<(String, String)> = Vec::new();
    for (n, l) in specs(&c.s, &p) {
        facts.push((n, l.to_string()));
    }
    if p.lot_area > 0 {
        facts.push((rules::area_label(p.lot_area, c.s.area_unit), "lot".into()));
    }
    if let Some(t) = t {
        facts.push((t.name.clone(), "type".into()));
    }
    if p.year_built > 0 {
        facts.push((p.year_built.to_string(), "built".into()));
    }
    if p.parking > 0 {
        facts.push((p.parking.to_string(), "parking".into()));
    }
    if let Some(dom) = idx::days_on_market(&p.list_date, today)
        .or_else(|| ptime(p.published_at.as_deref()).map(|d| (Utc::now() - d).num_days()))
    {
        if p.market() == Market::Available {
            facts.push((dom.to_string(), if dom == 1 { "day listed".into() } else { "days listed".into() }));
        }
    }
    let facts_html: String = facts
        .iter()
        .map(|(n, l)| format!(r#"<div class="vh-fact"><b>{}</b><span>{}</span></div>"#, esc(n), esc(l)))
        .collect();
    // Details table.
    let mut details: Vec<(&str, String)> = vec![("Status", p.market().badge(p.purpose()).to_string())];
    if !p.reference.is_empty() {
        details.push((if p.is_idx() { "MLS #" } else { "Reference" }, p.reference.clone()));
    }
    if p.rooms > 0 {
        details.push(("Rooms", p.rooms.to_string()));
    }
    if p.floors > 0 {
        details.push(("Storeys", p.floors.to_string()));
    }
    if !p.energy_rating.is_empty() {
        details.push(("Energy rating", p.energy_rating.clone()));
    }
    if !p.available_from.is_empty() {
        details.push(("Available from", p.available_from.clone()));
    }
    if p.deposit_cents > 0 {
        details.push(("Deposit", rules::amount(p.deposit_cents, &c.s.currency)));
    }
    if p.service_charge_cents > 0 {
        details.push((
            if p.is_idx() { "HOA / month" } else { "Service charge / month" },
            rules::amount(p.service_charge_cents, &c.s.currency),
        ));
    }
    if p.tax_cents > 0 {
        details.push(("Property tax / year", rules::amount(p.tax_cents, &c.s.currency)));
    }
    let details_html: String =
        details.iter().map(|(k, v)| format!("<div><dt>{}</dt><dd>{}</dd></div>", esc(k), esc(v))).collect();
    // Features.
    let keys = p.feature_keys();
    let mut groups: Vec<&str> = Vec::new();
    for x in rules::FEATURES {
        if keys.contains(&x.0) && !groups.contains(&x.2) {
            groups.push(x.2);
        }
    }
    let extra = p.extra_list();
    let features_html = if keys.is_empty() && extra.is_empty() {
        String::new()
    } else {
        format!(
            r#"<section class="vh-section"><h2>Features</h2><div class="vh-features">{}{}</div></section>"#,
            groups
                .iter()
                .map(|g| format!(
                    r#"<div><h3>{g}</h3><ul>{}</ul></div>"#,
                    rules::FEATURES
                        .iter()
                        .filter(|x| x.2 == *g && keys.contains(&x.0))
                        .map(|x| format!("<li>{}</li>", esc(x.1)))
                        .collect::<String>()
                ))
                .collect::<String>(),
            if extra.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<div><h3>Also</h3><ul>{}</ul></div>"#,
                    extra.iter().map(|x| format!("<li>{}</li>", esc(x))).collect::<String>()
                )
            },
        )
    };
    let plans = p.floor_plan_list();
    let plans_html = if plans.is_empty() {
        String::new()
    } else {
        format!(
            r#"<section class="vh-section"><h2>Floor plans</h2><div class="vh-plans">{}</div></section>"#,
            plans.iter().map(|fp| format!(r#"<a class="vh-plan" href="{u}" target="_blank" rel="noopener"><img src="{u}" alt="{t}" loading="lazy"><span>{t}{s}</span></a>"#, u = esc(&fp.image), t = esc(&fp.title), s = if fp.size.is_empty() { String::new() } else { format!(" · {}", esc(&fp.size)) })).collect::<String>()
        )
    };
    let upcoming: Vec<rules::OpenHouse> = p
        .open_house_list()
        .into_iter()
        .filter(|o| o.date.as_str() >= today.format("%Y-%m-%d").to_string().as_str())
        .collect();
    let opens_html = if upcoming.is_empty() {
        String::new()
    } else {
        format!(
            r#"<section class="vh-section vh-opens"><h2>Open houses</h2><ul>{}</ul></section>"#,
            upcoming
                .iter()
                .map(|o| format!(
                    "<li><b>{}</b>{}</li>",
                    esc(&chrono::NaiveDate::parse_from_str(&o.date, "%Y-%m-%d")
                        .map(|d| d.format("%A %-d %B").to_string())
                        .unwrap_or_default()),
                    if o.start.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " · {}{}",
                            esc(&o.start),
                            if o.end.is_empty() { String::new() } else { format!("–{}", esc(&o.end)) }
                        )
                    },
                ))
                .collect::<String>()
        )
    };
    let media_html = {
        let mut out = String::new();
        if let Some(tour) = rules::tour_embed(&p.tour_url) {
            out.push_str(&format!(r#"<div class="vh-frame"><iframe src="{}" title="Virtual tour" loading="lazy" allowfullscreen allow="xr-spatial-tracking; fullscreen"></iframe></div>"#, esc(&tour)));
        } else if !p.tour_url.is_empty() {
            out.push_str(&format!(r#"<p><a class="vh-btn vh-btn-ghost" href="{}" target="_blank" rel="noopener">Take the virtual tour ↗</a></p>"#, esc(&p.tour_url)));
        }
        if let Some((embed, frame)) = vuuut_core::lms::video_embed(&p.video_url) {
            out.push_str(&if frame { format!(r#"<div class="vh-frame"><iframe src="{}" title="Video tour" loading="lazy" allowfullscreen></iframe></div>"#, esc(&embed)) } else { format!(r#"<video src="{}" controls preload="metadata"></video>"#, esc(&embed)) });
        }
        if !p.brochure_url.is_empty() {
            out.push_str(&format!(r#"<p><a class="vh-btn vh-btn-ghost" href="{}" target="_blank" rel="noopener">⬇ Download the brochure</a></p>"#, esc(&p.brochure_url)));
        }
        if out.is_empty() {
            String::new()
        } else {
            format!(r#"<section class="vh-section"><h2>Tour</h2>{out}</section>"#)
        }
    };
    let map_html = match p.public_coords() {
        Some((lat, lng)) => format!(
            r#"<section class="vh-section"><h2>Location</h2><p class="vh-muted">{addr}{approx}</p>{map}<p><a class="vh-link" href="{dir}" target="_blank" rel="noopener">Directions ↗</a></p></section>"#,
            addr = esc(&p.public_address()),
            approx = if p.hide_address != 0 { " · the pin shows the area, not the exact address" } else { "" },
            map = vuuut_core::maps::point_placeholder(lat, lng, if p.hide_address != 0 { 14 } else { 16 }, &p.title),
            dir = esc(&vuuut_core::maps::directions_url(lat, lng)),
        ),
        None if !p.public_address().is_empty() => {
            format!(r#"<section class="vh-section"><h2>Location</h2><p>{}</p></section>"#, esc(&p.public_address()))
        }
        None => String::new(),
    };
    let mortgage = if c.s.mortgage
        && p.purpose() == Purpose::Sale
        && p.price_cents > 0
        && p.price_poa == 0
        && !p.market().closed()
    {
        let deposit = p.price_cents * c.s.deposit_pct / 100;
        let monthly = rules::monthly_payment(p.price_cents - deposit, c.s.rate_bp, c.s.term_years);
        format!(
            r#"<section class="vh-section vh-mortgage" data-mortgage data-currency="{cur}"><h2>Mortgage calculator</h2>
<div class="vh-mort-grid"><label>Price<input name="m_price" inputmode="numeric" value="{price}"></label><label>Deposit %<input name="m_dep" inputmode="decimal" value="{dep}"></label>
<label>Interest %<input name="m_rate" inputmode="decimal" value="{rate}"></label><label>Years<input name="m_years" inputmode="numeric" value="{years}"></label></div>
<p class="vh-mort-out">About <b data-mort-out>{monthly}</b> a month <span class="vh-muted">· an estimate, principal and interest only</span></p></section>"#,
            cur = esc(&c.s.currency),
            price = p.price_cents / 100,
            dep = c.s.deposit_pct,
            rate = rules::rate_label(c.s.rate_bp),
            years = c.s.term_years,
            monthly = esc(&rules::amount(monthly / 100 * 100, &c.s.currency)),
        )
    } else {
        String::new()
    };
    // The side: price, agent, enquiry form.
    let agent_html = match a {
        Some(a) => format!(
            r#"<div class="vh-agent"><a href="{u}">{photo}</a><div><a class="vh-agent-name" href="{u}">{n}</a><span>{title}</span>{contact}</div></div>"#,
            u = link(&format!("/properties/agent/{}/", a.slug)),
            photo = if a.photo.is_empty() {
                format!(r#"<span class="vh-agent-init">{}</span>"#, esc(&a.initials()))
            } else {
                format!(r#"<img src="{}" alt="">"#, esc(&a.photo))
            },
            n = esc(&a.name),
            title = esc(&[a.title.as_str(), a.agency.as_str()]
                .iter()
                .filter(|x| !x.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(", ")),
            contact = if c.s.show_agent_contact {
                [
                    (!a.phone.is_empty()).then(|| {
                        format!(r#"<a href="tel:{}">📞 {}</a>"#, esc(&a.phone.replace(' ', "")), esc(&a.phone))
                    }),
                    (!a.email.is_empty()).then(|| format!(r#"<a href="mailto:{e}">✉ {e}</a>"#, e = esc(&a.email))),
                ]
                .into_iter()
                .flatten()
                .collect::<String>()
            } else {
                String::new()
            },
        ),
        None => String::new(),
    };
    let started = Utc::now().timestamp_millis();
    let min_date = today.format("%Y-%m-%d").to_string();
    let enquiry = if c.s.enquiries && !p.market().closed() {
        format!(
            r#"<form class="vh-enquire" method="post" action="{a}" id="enquire" data-enquire>
<div class="vh-seg vh-seg-sm"><label class="vh-seg-opt"><input type="radio" name="kind" value="info" checked><span>Ask a question</span></label><label class="vh-seg-opt"><input type="radio" name="kind" value="viewing"><span>Book a viewing</span></label></div>
<input type="hidden" name="started" value="{started}"><label class="vh-trap" aria-hidden="true">Website<input name="website" tabindex="-1" autocomplete="off"></label>
<label>Name<input name="name" required maxlength="120" autocomplete="name" value="{name}"></label>
<label>Email<input name="email" type="email" required maxlength="191" autocomplete="email" value="{email}"></label>
<label>Phone <small>(optional)</small><input name="phone" type="tel" maxlength="40" autocomplete="tel"></label>
<div class="vh-viewing" data-viewing hidden><label>Preferred date<input name="preferred_date" type="date" min="{min_date}"></label><label>Time<select name="preferred_time"><option value="any">Any time</option><option value="morning">Morning</option><option value="afternoon">Afternoon</option><option value="evening">Evening</option></select></label></div>
<label>Message<textarea name="message" rows="4" maxlength="4000">{msg}</textarea></label>
<button class="vh-btn vh-btn-wide" type="submit">Send</button><p class="vh-fine">We'll only use your details to reply about this property.</p></form>"#,
            a = link(&format!("/properties/{}/enquire/", p.slug)),
            name = esc(c.member.as_ref().and_then(|m| m.name.clone()).as_deref().unwrap_or("")),
            email = esc(c.member.as_ref().map(|m| m.email.as_str()).unwrap_or("")),
            msg = esc(&format!("I'm interested in {} and would like to know more.", p.title)),
        )
    } else {
        String::new()
    };
    let courtesy = if p.is_idx() {
        format!(
            r#"<p class="vh-courtesy vh-courtesy-lg">{c}{mls}</p>"#,
            c = esc(&idx::courtesy(&p.list_office, &p.list_agent)),
            mls = f
                .filter(|f| !f.mls_name.is_empty())
                .map(|f| format!(" · Source: {}", esc(&f.mls_name)))
                .unwrap_or_default(),
        )
    } else {
        String::new()
    };
    let similar = {
        let tid = p.type_id.clone();
        let (others, _) = repo::browse(
            &state.db,
            &repo::Browse {
                public: true,
                show_sold: false,
                purpose: Some(p.purpose().key()),
                type_id: tid.as_deref(),
                city: Some(p.city.as_str()).filter(|x| !x.is_empty()),
                limit: 4,
                ..Default::default()
            },
        )
        .await
        .unwrap_or_default();
        let cards: String = others.iter().filter(|o| o.id != p.id).take(3).map(|o| card(&c, o)).collect();
        if cards.is_empty() {
            String::new()
        } else {
            format!(
                r#"<section class="vh-section"><h2>Similar homes nearby</h2><div class="vh-grid vh-grid-3">{cards}</div></section>"#
            )
        }
    };
    let description = p.description_markup();
    let body = if gated {
        format!(
            r##"<div class="vh-gate"><h2>See every detail, free</h2><p>Create a free account to keep browsing homes, save favourites and get alerts when new listings match what you're looking for.</p><div class="vh-row vh-center"><a class="vh-btn" href="#/portal/signup" data-portal="signup">Create a free account</a><a class="vh-btn vh-btn-ghost" href="#/portal/signin" data-portal="signin">Sign in</a></div></div>"##
        )
    } else {
        format!(
            r#"<div class="vh-facts">{facts_html}</div>{summary}<section class="vh-section vh-desc"><h2>About this home</h2><div class="vh-prose">{description}</div></section>
<section class="vh-section"><h2>Details</h2><dl class="vh-details">{details_html}</dl></section>{features_html}{plans_html}{opens_html}{media_html}{map_html}{mortgage}{courtesy}"#,
            summary = if p.summary.is_empty() {
                String::new()
            } else {
                format!(r#"<p class="vh-summary">{}</p>"#, esc(&p.summary))
            },
        )
    };
    let ld = json!({
        "@context": "https://schema.org",
        "@type": "RealEstateListing",
        "name": p.title,
        "url": vuuut_core::url::absolute(&state.site_url(), &property_url(&p)),
        "image": images,
        "description": if p.summary.is_empty() { vuuut_core::directory::clean(&p.description, 300) } else { p.summary.clone() },
        "datePosted": p.published_at.as_deref().map(|d| d.get(..10).unwrap_or(d).to_string()),
        "offers": {
            "@type": "Offer",
            "price": if p.price_poa == 0 && p.price_cents > 0 { Some(p.price_cents as f64 / 100.0) } else { None },
            "priceCurrency": c.s.currency,
            "availability": p.market().availability(),
            "businessFunction": if p.purpose() == Purpose::Rent { "http://purl.org/goodrelations/v1#LeaseOut" } else { "http://purl.org/goodrelations/v1#Sell" },
        },
        "address": { "@type": "PostalAddress", "streetAddress": if p.hide_address != 0 { String::new() } else { p.address.clone() }, "addressLocality": p.city, "addressRegion": p.region, "postalCode": p.postal_code, "addressCountry": p.country },
    });
    let templates = theme_templates(&state, &["properties/property"]).await;
    if !templates.is_empty() {
        let (others, _) = repo::browse(
            &state.db,
            &repo::Browse {
                public: true,
                show_sold: false,
                purpose: Some(p.purpose().key()),
                type_id: p.type_id.as_deref(),
                city: Some(p.city.as_str()).filter(|x| !x.is_empty()),
                limit: 4,
                ..Default::default()
            },
        )
        .await
        .unwrap_or_default();
        let mut pj = listing_json(&c, &p);
        pj["details"] = json!(details.iter().map(|(k, v)| json!({ "label": k, "value": v })).collect::<Vec<_>>());
        pj["days_listed"] = json!(if p.market() == Market::Available {
            idx::days_on_market(&p.list_date, today)
                .or_else(|| ptime(p.published_at.as_deref()).map(|d| (Utc::now() - d).num_days()))
        } else {
            None
        });
        pj["share_url"] = json!(vuuut_core::url::absolute(&state.site_url(), &property_url(&p)));
        let mut data = serde_json::Map::new();
        data.insert("property".into(), pj);
        data.insert("gated".into(), json!(gated));
        data.insert("agent".into(), a.map(|a| repo::agent_json(&c.s, a, 0)).unwrap_or(serde_json::Value::Null));
        data.insert(
            "similar".into(),
            json!(others.iter().filter(|o| o.id != p.id).take(3).map(|o| listing_json(&c, o)).collect::<Vec<_>>()),
        );
        data.insert("forms".into(), json!({ "enquiry": enquiry, "save": heart(&c, &p, true) }));
        data.insert("parts".into(), json!({
            "photos": photo_list,
            "mortgage": if gated { String::new() } else { mortgage.clone() },
            "media": if gated { String::new() } else { media_html.clone() },
            "map": if gated { String::new() } else { map_html.clone() },
            "courtesy": courtesy,
            "disclaimers": disclaimers(&c, &state, &[&p]),
            "json_ld": format!(r#"<script type="application/ld+json">{}</script>"#, ld.to_string().replace('<', "\\u003c")),
        }));
        let title = if p.seo_title.is_empty() { p.title.clone() } else { p.seo_title.clone() };
        let excerpt = if !p.seo_description.is_empty() { p.seo_description.clone() } else { p.summary.clone() };
        let mut r =
            theme_page(&state, &headers, &c, &path, &title, &excerpt, images.first().cloned(), false, &templates, data)
                .await;
        if c.member.is_none() && c.is.registration_after > 0 {
            if let Ok(v) =
                HeaderValue::from_str(&format!("{SEEN_COOKIE}={seen}; Path=/; Max-Age=2592000; SameSite=Lax"))
            {
                r.headers_mut().append(header::SET_COOKIE, v);
            }
        }
        return r;
    }
    let main = format!(
        r#"<nav class="vh-crumbs"><a href="{home}">{t}</a> › {tylink}<span>{title}</span></nav>
{gallery}{photo_list}
<div class="vh-detail"><div class="vh-detail-main"><header class="vh-detail-head"><div class="vh-row">{badge}{idxb}</div><h1>{title}</h1><p class="vh-address">{addr}</p></header>{body}{similar}</div>
<aside class="vh-detail-side"><div class="vh-side-card"><div class="vh-side-price">{price}</div><div class="vh-row vh-side-acts">{heart}<label class="vh-compare-tick vh-compare-inline"><input type="checkbox" data-compare="{id}"> Compare</label><button type="button" class="vh-link" data-share="{abs}">Share</button><button type="button" class="vh-link" onclick="window.print()">Print</button></div>{agent_html}{enquiry}</div></aside></div>
{disc}<script type="application/ld+json">{ld}</script>"#,
        home = link(BASE),
        t = esc(&c.s.title),
        tylink = t
            .map(|t| format!(r#"<a href="{}">{}</a> › "#, link(&format!("/properties/type/{}/", t.slug)), esc(&t.name)))
            .unwrap_or_default(),
        title = esc(&p.title),
        badge = badge(&p),
        idxb = if p.is_idx() && !p.mls_number.is_empty() {
            format!(r#"<span class="vh-muted vh-small">MLS # {}</span>"#, esc(&p.mls_number))
        } else {
            String::new()
        },
        addr = esc(&p.public_address()),
        price = esc(&p.price_label(&c.s.currency)),
        heart = heart(&c, &p, true),
        id = esc(&p.id),
        abs = esc(&vuuut_core::url::absolute(&state.site_url(), &property_url(&p))),
        disc = disclaimers(&c, &state, &[&p]),
        ld = ld.to_string().replace('<', "\\u003c"),
    );
    let title = if p.seo_title.is_empty() { p.title.clone() } else { p.seo_title.clone() };
    let excerpt = if !p.seo_description.is_empty() { p.seo_description.clone() } else { p.summary.clone() };
    let mut r =
        page(&state, &headers, &path, &title, &excerpt, images.first().cloned(), shell(&c, "", false, &main)).await;
    if c.member.is_none() && c.is.registration_after > 0 {
        if let Ok(v) = HeaderValue::from_str(&format!("{SEEN_COOKIE}={seen}; Path=/; Max-Age=2592000; SameSite=Lax")) {
            r.headers_mut().append(header::SET_COOKIE, v);
        }
    }
    r
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct EnquiryForm {
    kind: String,
    name: String,
    email: String,
    phone: String,
    message: String,
    preferred_date: String,
    preferred_time: String,
    website: String,
    started: String,
}

async fn enquire(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Form(f): Form<EnquiryForm>,
) -> Response {
    let back = format!("{BASE}{slug}/#enquire");
    let s = Settings::read(|k| state.settings.get_str(k));
    if !s.enabled || !s.enquiries {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    let Some(p) = repo::by_slug(&state.db, &slug).await.filter(|p| p.is_published() && !p.market().closed()) else {
        return back_to(BASE, "error", "That property is no longer available.");
    };
    // A filled trap or an inhumanly fast form: thank them and drop it.
    let fast = f.started.parse::<i64>().map(|t| Utc::now().timestamp_millis() - t < rules::MIN_FILL_MS).unwrap_or(true);
    if !f.website.trim().is_empty() || fast {
        return back_to(&back, "ok", "Thanks — your message has been sent.");
    }
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let get = |k: &str| -> Option<String> {
        Some(match k {
            "kind" => f.kind.clone(),
            "name" => f.name.clone(),
            "email" => f.email.clone(),
            "phone" => f.phone.clone(),
            "message" => f.message.clone(),
            "preferred_date" => f.preferred_date.clone(),
            "preferred_time" => f.preferred_time.clone(),
            _ => return None,
        })
    };
    let input = match rules::EnquiryInput::from_form(get, &today) {
        Ok(i) => i,
        Err(m) => return back_to(&back, "error", &m),
    };
    let since = vuuut_core::dates::to_db_string(&(Utc::now() - chrono::Duration::days(1)));
    if repo::enquiries_since(&state.db, &input.email, &since).await >= 5 {
        return back_to(&back, "error", "You've sent several enquiries today — the agent will be in touch.");
    }
    if vuuut_api::brute::check(
        &state.db,
        &format!("properties:enquiry:{}", input.email.to_lowercase()),
        &vuuut_api::brute::Budget { free_retries: 5, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 },
    )
    .await
    .is_err()
    {
        return back_to(&back, "error", "Please wait a little before sending another enquiry.");
    }
    if repo::insert_enquiry(&state.db, Some(&p), p.agent_id.as_deref(), &input).await.is_err() {
        return back_to(&back, "error", "Your message could not be sent. Please try again.");
    }
    let agent = match &p.agent_id {
        Some(a) => repo::find_agent(&state.db, a).await,
        None => None,
    };
    vuuut_api::properties::notify_enquiry(&state, &s, Some(&p), agent.as_ref(), &input).await;
    back_to(
        &back,
        "ok",
        if input.kind == "viewing" {
            "Thanks — your viewing request has been sent. We'll confirm a time with you."
        } else {
            "Thanks — your message has been sent."
        },
    )
}

/// Save or unsave a home. Members: stored. Visitors: the script keeps it.
async fn favorite(State(state): State<AppState>, headers: HeaderMap, Path(slug): Path<String>) -> Response {
    let back = format!("{BASE}{slug}/");
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    let Some(p) = repo::by_slug(&state.db, &slug).await.filter(|p| p.is_published()) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(m) = vuuut_api::members::current_member(&state, &headers).await else {
        return if wants_json(&headers) {
            (StatusCode::UNAUTHORIZED, Json(json!({ "guest": true }))).into_response()
        } else {
            back_to(&back, "error", "Sign in to keep your saved homes on every device.")
        };
    };
    let on = feeds::toggle_favorite(&state.db, &m.id, &p.id).await.unwrap_or(false);
    if wants_json(&headers) {
        return Json(json!({ "saved": on, "count": feeds::favorite_ids(&state.db, &m.id).await.len() }))
            .into_response();
    }
    back_to(&back, "ok", if on { "Saved." } else { "Removed from your saved homes." })
}

// ---------------------------------------------------------------------------
// saved, compare, agents
// ---------------------------------------------------------------------------

async fn saved_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}saved/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    // Members' saved homes are stored; a visitor's come from the browser.
    let ids = if c.member.is_some() {
        c.favs.clone()
    } else {
        rules::id_list(q.get("ids").map(String::as_str).unwrap_or(""), 100)
    };
    let list = repo::published_by_ids(&state.db, &ids).await;
    let cards: String = list.iter().map(|p| card(&c, p)).collect();
    let refs: Vec<&repo::Property> = list.iter().collect();
    let main = format!(
        r##"<header class="vh-hero"><h1>Saved homes</h1><p class="vh-lede">{lede}</p></header><div class="vh-grid" data-saved-grid data-guest="{guest}">{cards}</div>{empty}{disc}"##,
        lede = if c.member.is_some() {
            "Kept with your account, on every device.".to_string()
        } else {
            r##"Saved in this browser. <a href="#/portal/signup" data-portal="signup">Create a free account</a> to keep them everywhere and get alerts."##.to_string()
        },
        guest = if c.member.is_some() { "" } else { "1" },
        empty = if list.is_empty() {
            format!(
                r#"<div class="vh-empty"><b>Nothing saved yet.</b><p>Tap ♡ on any home to keep it here. <a href="{}">Browse homes →</a></p></div>"#,
                link(BASE)
            )
        } else {
            String::new()
        },
        disc = disclaimers(&c, &state, &refs),
    );
    page(&state, &headers, &path, "Saved homes", "", None, shell(&c, "saved", false, &main)).await
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct IdsForm {
    ids: String,
}

/// A visitor who signs in brings the homes they saved in the browser along.
async fn saved_merge(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<IdsForm>) -> Response {
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Some(m) = vuuut_api::members::current_member(&state, &headers).await else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let wanted = rules::id_list(&f.ids, 100);
    let real: Vec<String> = repo::published_by_ids(&state.db, &wanted).await.into_iter().map(|p| p.id).collect();
    feeds::add_favorites(&state.db, &m.id, &real).await;
    Json(json!({ "ok": true, "count": feeds::favorite_ids(&state.db, &m.id).await.len() })).into_response()
}

async fn compare_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}compare/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let ids = rules::id_list(q.get("ids").map(String::as_str).unwrap_or(""), 4);
    let list = repo::published_by_ids(&state.db, &ids).await;
    let row = |label: &str, f: &dyn Fn(&repo::Property) -> String| {
        format!(
            "<tr><th>{}</th>{}</tr>",
            esc(label),
            list.iter().map(|p| format!("<td>{}</td>", f(p))).collect::<String>()
        )
    };
    let dash = |s: String| if s.is_empty() { "—".to_string() } else { esc(&s) };
    let table = if list.len() < 2 {
        format!(
            r#"<div class="vh-empty"><b>Pick two to four homes to compare.</b><p>Tick “Compare” on the cards. <a href="{}">Browse homes →</a></p></div>"#,
            link(BASE)
        )
    } else {
        format!(
            r#"<div class="vh-compare-wrap"><table class="vh-compare"><thead><tr><th></th>{heads}</tr></thead><tbody>{rows}</tbody></table></div>"#,
            heads = list
                .iter()
                .map(|p| format!(
                    r#"<th><a href="{}">{}<span>{}</span></a></th>"#,
                    property_url(p),
                    if p.image.is_empty() {
                        String::new()
                    } else {
                        format!(r#"<img src="{}" alt="" loading="lazy">"#, esc(&p.image))
                    },
                    esc(&p.title)
                ))
                .collect::<String>(),
            rows = [
                row("Price", &|p| esc(&p.price_label(&c.s.currency))),
                row("Status", &|p| esc(p.market().badge(p.purpose()))),
                row("Type", &|p| dash(type_of(&c, p).map(|t| t.name.clone()).unwrap_or_default())),
                row("Bedrooms", &|p| dash(if p.bedrooms > 0 { p.bedrooms.to_string() } else { String::new() })),
                row("Bathrooms", &|p| dash(p.baths_label())),
                row("Floor area", &|p| dash(rules::area_label(p.area, c.s.area_unit))),
                row("Lot", &|p| dash(rules::area_label(p.lot_area, c.s.area_unit))),
                row("Price per unit", &|p| dash(if p.area > 0 && p.price_cents > 0 && p.purpose() == Purpose::Sale {
                    format!(
                        "{} / {}",
                        rules::amount(p.price_cents / p.area / 100 * 100, &c.s.currency),
                        c.s.area_unit.label()
                    )
                } else {
                    String::new()
                })),
                row("Year built", &|p| dash(if p.year_built > 0 { p.year_built.to_string() } else { String::new() })),
                row("Parking", &|p| dash(if p.parking > 0 { p.parking.to_string() } else { String::new() })),
                row("Location", &|p| dash(p.short_location())),
                row("Features", &|p| dash(
                    p.feature_keys().iter().filter_map(|k| rules::feature_label(k)).collect::<Vec<_>>().join(", ")
                )),
            ]
            .join(""),
        )
    };
    let main = format!(r#"<header class="vh-hero"><h1>Compare homes</h1></header>{table}"#);
    page(&state, &headers, &path, "Compare homes", "", None, shell(&c, "", false, &main)).await
}

fn agent_card(_c: &Ctx, a: &repo::Agent, count: i64) -> String {
    format!(
        r#"<a class="vh-agent-card" href="{u}">{photo}<b>{n}</b><span>{title}</span><small>{count}</small></a>"#,
        u = link(&format!("/properties/agent/{}/", a.slug)),
        photo = if a.photo.is_empty() {
            format!(r#"<span class="vh-agent-init vh-agent-init-lg">{}</span>"#, esc(&a.initials()))
        } else {
            format!(r#"<img src="{}" alt="" loading="lazy">"#, esc(&a.photo))
        },
        n = esc(&a.name),
        title = esc(&[a.title.as_str(), a.agency.as_str()]
            .iter()
            .filter(|x| !x.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" · ")),
        count = if count > 0 {
            format!("{count} {}", if count == 1 { "listing" } else { "listings" })
        } else {
            String::new()
        },
    )
}

async fn agents_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}agents/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let counts = repo::agent_counts(&state.db).await;
    let templates = theme_templates(&state, &["properties/agents"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert(
            "agents".into(),
            json!(c
                .agents
                .iter()
                .map(|a| repo::agent_json(&c.s, a, counts.get(&a.id).copied().unwrap_or(0)))
                .collect::<Vec<_>>()),
        );
        return theme_page(&state, &headers, &c, &path, "Our agents", "", None, false, &templates, data).await;
    }
    let cards: String = c.agents.iter().map(|a| agent_card(&c, a, counts.get(&a.id).copied().unwrap_or(0))).collect();
    let main = format!(r#"<header class="vh-hero"><h1>Our agents</h1></header><div class="vh-agents">{cards}</div>"#);
    page(&state, &headers, &path, "Our agents", "", None, shell(&c, "agents", false, &main)).await
}

async fn agent_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}agent/{slug}/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(a) = c.agents.iter().find(|a| a.slug == slug).cloned() else {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(&path), headers).await;
    };
    let (list, total) = repo::browse(
        &state.db,
        &repo::Browse {
            public: true,
            show_sold: c.s.show_sold,
            agent_id: Some(&a.id),
            limit: 48,
            ..Default::default()
        },
    )
    .await
    .unwrap_or_default();
    let templates = theme_templates(&state, &["properties/agent"]).await;
    if !templates.is_empty() {
        let mut data = serde_json::Map::new();
        data.insert("agent".into(), repo::agent_json(&c.s, &a, total));
        data.insert("list".into(), json!(list.iter().map(|p| listing_json(&c, p)).collect::<Vec<_>>()));
        data.insert("total".into(), json!(total));
        return theme_page(
            &state,
            &headers,
            &c,
            &path,
            &a.name,
            &a.title,
            if a.photo.is_empty() { None } else { Some(a.photo.clone()) },
            false,
            &templates,
            data,
        )
        .await;
    }
    let cards: String = list.iter().map(|p| card(&c, p)).collect();
    let main = format!(
        r#"<section class="vh-agent-hero">{photo}<div><h1>{n}</h1><p class="vh-lede">{title}</p>{contact}{bio}</div></section><h2 class="vh-h2">{count}</h2><div class="vh-grid">{cards}</div>"#,
        photo = if a.photo.is_empty() {
            format!(r#"<span class="vh-agent-init vh-agent-init-xl">{}</span>"#, esc(&a.initials()))
        } else {
            format!(r#"<img src="{}" alt="">"#, esc(&a.photo))
        },
        n = esc(&a.name),
        title = esc(&[a.title.as_str(), a.agency.as_str(), a.license.as_str()]
            .iter()
            .filter(|x| !x.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" · ")),
        contact = if c.s.show_agent_contact {
            format!(
                r#"<p class="vh-row">{}{}{}</p>"#,
                if a.phone.is_empty() {
                    String::new()
                } else {
                    format!(
                        r#"<a class="vh-btn vh-btn-ghost vh-btn-sm" href="tel:{}">📞 {}</a>"#,
                        esc(&a.phone.replace(' ', "")),
                        esc(&a.phone)
                    )
                },
                if a.email.is_empty() {
                    String::new()
                } else {
                    format!(
                        r#"<a class="vh-btn vh-btn-ghost vh-btn-sm" href="mailto:{e}">✉ Email</a>"#,
                        e = esc(&a.email)
                    )
                },
                if a.languages.is_empty() {
                    String::new()
                } else {
                    format!(r#"<span class="vh-muted">Speaks {}</span>"#, esc(&a.languages))
                },
            )
        } else {
            String::new()
        },
        bio = if a.bio.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="vh-prose">{}</div>"#, vuuut_core::directory::paragraphs(&a.bio))
        },
        count = esc(&format!("{total} {}", if total == 1 { "listing" } else { "listings" })),
    );
    page(
        &state,
        &headers,
        &path,
        &a.name,
        &a.title,
        if a.photo.is_empty() { None } else { Some(a.photo.clone()) },
        shell(&c, "agents", false, &main),
    )
    .await
}

// ---------------------------------------------------------------------------
// saved searches
// ---------------------------------------------------------------------------

async fn searches_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let path = format!("{BASE}searches/");
    let c = match open(&state, &headers, &q, &path).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let Some(m) = &c.member else {
        let main = r##"<header class="vh-hero"><h1>Listing alerts</h1></header><div class="vh-empty"><b>Sign in to see your saved searches.</b><p><a class="vh-btn" href="#/portal/signin" data-portal="signin">Sign in</a></p></div>"##;
        return page(&state, &headers, &path, "Listing alerts", "", None, shell(&c, "searches", false, main)).await;
    };
    let list = feeds::searches(&state.db, &m.id).await;
    let rows: String = list.iter().map(|sv| {
        let opts: String = Frequency::ALL.iter().map(|x| format!(r#"<option value="{}"{}>{}</option>"#, x.key(), if x.key() == sv.frequency { " selected" } else { "" }, esc(x.label()))).collect();
        format!(
            r#"<div class="vh-saved-search"><div><a href="{u}"><b>{n}</b></a><small>Saved {when}</small></div>
<form method="post" action="{a}" class="vh-row"><input type="hidden" name="action" value="frequency"><select name="frequency" aria-label="How often" onchange="this.form.submit()">{opts}</select><noscript><button class="vh-btn vh-btn-sm" type="submit">Update</button></noscript></form>
<form method="post" action="{a}" data-confirm="Delete this saved search?"><input type="hidden" name="action" value="delete"><button class="vh-link" type="submit">Delete</button></form></div>"#,
            u = esc(&format!("{}?{}", link(BASE), sv.query)),
            n = esc(&sv.name),
            when = esc(&sv.created_at.get(..10).unwrap_or("")),
            a = link(&format!("/properties/searches/{}/", sv.id)),
        )
    }).collect();
    let main = format!(
        r#"<header class="vh-hero"><h1>Listing alerts</h1><p class="vh-lede">We email you new homes that match, as often as you choose.</p></header><div class="vh-saved-list">{}</div>"#,
        if rows.is_empty() {
            format!(
                r#"<div class="vh-empty"><b>No saved searches yet.</b><p>Search for homes, then press “Save search”. <a href="{}">Start searching →</a></p></div>"#,
                link(BASE)
            )
        } else {
            rows
        },
    );
    page(&state, &headers, &path, "Listing alerts", "", None, shell(&c, "searches", false, &main)).await
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct SearchForm {
    name: String,
    query: String,
    frequency: String,
    action: String,
}

async fn search_save(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<SearchForm>) -> Response {
    let path = format!("{BASE}searches/");
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let is = IdxSettings::read(|k| state.settings.get_str(k));
    let Some(m) = vuuut_api::members::current_member(&state, &headers).await else {
        return back_to(BASE, "error", "Sign in to save searches.");
    };
    if !is.alerts {
        return back_to(BASE, "error", "Saved searches are switched off.");
    }
    // The query is rebuilt from its own filters: nothing else is stored.
    let pairs: HashMap<String, String> = form_urlencoded::parse(f.query.as_bytes()).into_owned().collect();
    let filters = Filters::from_query(|k| pairs.get(k).cloned());
    if filters.is_empty() {
        return back_to(BASE, "error", "Narrow your search a little before saving it.");
    }
    if feeds::searches(&state.db, &m.id).await.len() >= 20 {
        return back_to(&path, "error", "You can keep up to 20 saved searches. Delete one first.");
    }
    let name = vuuut_core::directory::clean(&f.name, 120);
    let name = if name.is_empty() { idx::search_name(&filters, None) } else { name };
    let query = filters.query_string(0);
    match feeds::save_search(&state.db, &m.id, &name, &query, Frequency::from_key(&f.frequency).key()).await {
        Ok(_) => back_to(&path, "ok", "Search saved. We'll email you new matches."),
        Err(_) => back_to(BASE, "error", "That could not be saved."),
    }
}

async fn search_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<SearchForm>,
) -> Response {
    let path = format!("{BASE}searches/");
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Some(m) = vuuut_api::members::current_member(&state, &headers).await else {
        return back_to(&path, "error", "Sign in first.");
    };
    let Some(sv) = (if vuuut_core::ids::is_objectid(&id) { feeds::find_search(&state.db, &id).await } else { None })
        .filter(|sv| sv.member_id == m.id)
    else {
        return back_to(&path, "error", "That search could not be found.");
    };
    match f.action.as_str() {
        "delete" => {
            let _ = feeds::delete_search(&state.db, &sv.id).await;
            back_to(&path, "ok", "Deleted.")
        }
        _ => {
            let _ = feeds::set_frequency(&state.db, &sv.id, Frequency::from_key(&f.frequency).key()).await;
            back_to(&path, "ok", "Updated.")
        }
    }
}
