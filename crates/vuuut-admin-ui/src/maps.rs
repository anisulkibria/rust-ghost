//! Tools → Maps & Places: the admin screens.
//!
//! The rules are [`vuuut_core::maps`], the queries [`vuuut_db::repos::maps`],
//! the public half `vuuut_front::maps` (the embed and its runtime).
//!
//! * **Maps** (`/vuuut/maps/`) — every saved map as a card, and a new one.
//! * **A map** (`/vuuut/maps/{id}/`) — its pins: places placed by hand
//!   (look an address up, or click the picker map), or every located thing
//!   of an app — directory listings, properties, event venues — narrowed by
//!   category or town. A live preview beside them.
//! * **Its settings** (`/vuuut/maps/{id}/settings/`) — look, height, zoom,
//!   centre, the list and search beside it, scroll-to-zoom.
//! * **Defaults** (`/vuuut/maps/settings/`) — the site's tile style and pin
//!   colour, used by every map that doesn't choose, and by the single-point
//!   maps the apps draw (a listing's, a property's, a venue's).
//!
//! Address look-up is the admin's browser asking OpenStreetMap's Nominatim
//! directly, only when staff press Find; the server sends nothing anywhere.

use super::*;
use crate::reviews::{flash_to, guard, input, row, seg_tabs, select, switch, textarea, tile, usage_card};
use vuuut_core::maps::{self as rules, MapInput, PlaceInput};
use vuuut_db::repos::maps::{self as repo, Map, Place};

pub(crate) const BASE: &str = "/vuuut/maps/";

fn screen(actor: &Actor, title: &str, body: String) -> Response {
    page_for_role(actor.role, title, "maps", Some(&actor.user), &body, true).into_response()
}

fn is_id(v: &str) -> bool {
    vuuut_core::ids::is_objectid(v)
}

async fn load(state: &AppState, id: &str) -> Option<Map> {
    if !is_id(id) {
        return None;
    }
    repo::find(&state.db, id).await.ok().flatten()
}

fn top_tabs(active: &str) -> String {
    seg_tabs(
        "Maps & Places",
        &[("maps", "Maps", BASE.to_string()), ("settings", "Defaults", format!("{BASE}settings/"))],
        active,
    )
}

/// "{{map "visit"}} · Places you add".
fn map_sub(m: &Map) -> String {
    format!("<code>{{{{map &quot;{}&quot;}}}}</code> · {}", esc(&m.slug), source_label(&m.source))
}

fn map_tabs(m: &Map, active: &str) -> String {
    seg_tabs(
        &m.name,
        &[("pins", "Pins", format!("{BASE}{}/", m.id)), ("settings", "Settings", format!("{BASE}{}/settings/", m.id))],
        active,
    )
}

fn style_options(with_default: bool) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> =
        if with_default { vec![(String::new(), "The site's default".into())] } else { Vec::new() };
    out.extend(rules::STYLES.iter().map(|s| (s.key.to_string(), format!("{} — {}", s.label, s.about))));
    out
}

fn tint_options(with_default: bool) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> =
        if with_default { vec![(String::new(), "The site's default".into())] } else { Vec::new() };
    out.extend(rules::TINTS.iter().map(|(k, l, _)| ((*k).to_string(), (*l).to_string())));
    out
}

fn source_label(key: &str) -> &'static str {
    rules::SOURCES.iter().find(|(k, _, _)| *k == key).map(|(_, l, _)| *l).unwrap_or("Places")
}

// ---------------------------------------------------------------------------
// the list
// ---------------------------------------------------------------------------

/// The maps the apps bring: one per app with located things, made the first
/// time Maps & Places is opened after the app has some — as the Institute's
/// academic calendar is made in Calendars & Schedules. Each is made once
/// (`maps_app_maps` remembers), so deleting one keeps it deleted.
const APP_MAPS: &[(&str, &str)] =
    &[("listings", "Directory listings"), ("properties", "Properties"), ("venues", "Event venues")];

pub(crate) async fn ensure_app_maps(state: &AppState) {
    let made = state.settings.get_str("maps_app_maps").unwrap_or_default();
    let mut done: Vec<String> = made.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect();
    let before = done.len();
    let list = repo::list(&state.db).await.unwrap_or_default();
    for (source, name) in APP_MAPS {
        if done.iter().any(|d| d == source) {
            continue;
        }
        if list.iter().any(|m| m.source == *source) {
            done.push(source.to_string());
            continue;
        }
        if !repo::source_rows(&state.db, source, "").await.iter().any(|r| r.pin().is_some()) {
            continue;
        }
        let mut form = HashMap::new();
        form.insert("name".to_string(), name.to_string());
        form.insert("source".to_string(), source.to_string());
        form.insert("status".to_string(), "active".to_string());
        let Ok(input) = MapInput::from_form(&form) else { continue };
        match repo::create(&state.db, &input).await {
            Ok(_) => done.push(source.to_string()),
            Err(e) => tracing::warn!("maps: making the {source} map failed: {}", e.message()),
        }
    }
    if done.len() != before {
        if let Err(e) = vuuut_db::repos::settings::upsert(&state.db, "maps_app_maps", &done.join(","), "string").await {
            tracing::warn!("maps: remembering the app maps failed: {}", e.message());
        }
        let _ = state.settings.reload(&state.db).await;
    }
}

pub(crate) async fn maps_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    ensure_app_maps(&state).await;
    let list = repo::list(&state.db).await.unwrap_or_default();
    let counts = repo::place_counts(&state.db).await;
    let s = vuuut_front::maps::settings(&state);
    let mut cards = String::new();
    let mut pins_total = 0usize;
    for m in &list {
        let n = if m.source == "places" {
            counts.get(&m.id).copied().unwrap_or(0) as usize
        } else {
            vuuut_front::maps::pins(&state, m).await.len()
        };
        pins_total += n;
        let style = rules::style(if m.style.is_empty() { &s.style } else { &m.style });
        cards.push_str(&format!(
            r#"<a class="card padded mp-card mp-s-{skey}" href="{BASE}{id}/"><span class="mp-thumb" aria-hidden="true">{dots}</span><span class="mp-name">{name}</span>
<span class="mp-meta">{n} pin{s} · {source} · {style}</span><span class="mp-foot">{status}<code>{{{{map "{slug}"}}}}</code></span></a>"#,
            skey = style.key,
            dots = [("28%", "42%"), ("61%", "30%"), ("47%", "66%")].iter().take(n.min(3)).map(|(x, y)| format!(r#"<i style="--x:{x};--y:{y}"></i>"#)).collect::<String>(),
            id = esc(&m.id),
            name = esc(&m.name),
            s = if n == 1 { "" } else { "s" },
            source = esc(source_label(&m.source)),
            style = esc(style.label),
            status = if m.is_active() { r#"<span class="chip published">Active</span>"# } else { r#"<span class="chip draft">Draft</span>"# },
            slug = esc(&m.slug),
        ));
    }
    let new_card = format!(
        r#"<form class="card padded mp-new" method="post" action="{BASE}new/"><span class="mp-name">New map</span>{name}<small class="muted mp-eg">Our shops, Find us, Delivery area…</small><label class="field fixed"><select name="source">{sources}</select><span>Pins</span>{SELECT_CARET}</label><button class="btn tonal" type="submit">{add} Create</button></form>"#,
        name = input("name", "Name", "", r#" required maxlength="120""#),
        sources =
            rules::SOURCES.iter().map(|(k, l, _)| format!(r#"<option value="{k}">{l}</option>"#)).collect::<String>(),
        add = svg("add"),
    );
    let body = format!(
        r#"{head}{tabs}{banner}<div class="dr-tiles rise" style="--i:2">{a}{b}{c}</div><div class="cl-grid rise" style="--i:3">{cards}{new_card}</div>{usage}"#,
        head = crate::tools::tool_head("maps", None, ""),
        tabs = top_tabs("maps"),
        banner = flash_banner(&q),
        a = tile("Maps", &list.len().to_string(), &format!("{} active", list.iter().filter(|m| m.is_active()).count()), "map", "teal"),
        b = tile("Pins", &pins_total.to_string(), "across every map", "place", "red"),
        c = tile("Style", rules::style(&s.style).label, "the site's default look", "layout", "blue"),
        usage = usage_card(&[
            ("In a post, page or the builder", "Type / in the editor and choose Map, or drag the Map widget and pick a saved map — or type an address.", String::new()),
            ("In a theme", "Draw a saved map, or one point.", r#"{{map "our-shops"}}  ·  {{map lat="51.5072" lng="-0.1276" title="Our office"}}  ·  {{#get "map_places" filter="map:our-shops"}}…{{/get}}"#.into()),
            ("The apps", "Directory listings, properties and event venues with a location draw their own map in the site's style, with a Directions link — and each can be put on one of these maps from its editor (Show on a map, or New map…). It moves with the listing and leaves the map while unpublished.", String::new()),
            ("No keys, no tracking", "Tiles come from OpenStreetMap or Esri, with no account; Leaflet loads only when a map nears the screen.", String::new()),
        ]),
    );
    screen(&actor, "Maps & Places", body)
}

pub(crate) async fn map_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let mut form = f.clone();
    form.insert("show_list".into(), "1".into());
    let i = match MapInput::from_form(&form) {
        Ok(i) => i,
        Err(e) => return flash_to(BASE, "error", &e),
    };
    match repo::create(&state.db, &i).await {
        Ok(id) => flash_to(
            &format!("{BASE}{id}/"),
            "ok",
            if i.source == "places" { "Map created. Add its first place." } else { "Map created." },
        ),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

// ---------------------------------------------------------------------------
// one map: pins + preview
// ---------------------------------------------------------------------------

/// A linked place's app, as the list names it, and its editor (0085).
fn linked_app(app: &str, item_id: &str) -> (&'static str, String) {
    match app {
        "listings" => ("Directory listing", format!("/vuuut/directories/listings/{item_id}/")),
        "properties" => ("Property", format!("/vuuut/properties/listings/{item_id}/")),
        _ => ("Event venue", format!("/vuuut/events/venues/?edit={item_id}")),
    }
}

/// An app's listing, property or venue, placed from here: its address and
/// position are the app's own, so this writes them there.
fn item_form(m: &Map, app: &str, r: &repo::SourceRow, style: &rules::Style) -> String {
    let (label, href) = linked_app(app, &r.id);
    format!(
        r#"<form id="mp-place" method="post" action="{BASE}{map}/items/{app}/{id}/" class="card padded mp-place">
<div class="cl-entry-head"><b>{title}</b><a class="btn text small" href="{BASE}{map}/">Close</a></div>
<p class="muted mp-hint">{label} — its address and position are saved in the app, so its own page and every map move with it. Everything else: <a href="{href}">open it in its app</a>.</p>
<div class="mp-find">{address}<button class="btn tonal" type="button" data-mp-find>Find</button></div><p class="muted mp-hint" data-mp-found>Find looks the address up on OpenStreetMap. Or click the map, or drag the pin.</p>
<div class="mp-picker" data-mp-picker data-home="" data-tiles="{tiles}" data-attribution="{attr}" data-max="{max}"></div>
{town}<div class="wf-two">{lat}{lng}</div><p class="muted mp-hint">Clear both to take it off the maps.</p>
<div class="cl-entry-actions"><button class="btn" type="submit">Save location</button></div></form>"#,
        map = esc(&m.id),
        app = esc(app),
        id = esc(&r.id),
        title = esc(&r.title),
        label = esc(label),
        href = esc(&href),
        address = input("address", "Street address", &r.street, r#" maxlength="300" data-mp-address"#),
        town = input("town", "Town or city", &r.town, r#" maxlength="120""#),
        tiles = esc(style.tiles),
        attr = esc(style.attribution),
        max = style.max_zoom,
        lat = input("latitude", "Latitude", &r.latitude, r#" inputmode="decimal" data-mp-lat"#),
        lng = input("longitude", "Longitude", &r.longitude, r#" inputmode="decimal" data-mp-lng"#),
    )
}

/// `?item=listings:<id>` — the app row open in the side form.
async fn open_item(state: &AppState, q: &HashMap<String, String>) -> Option<(String, repo::SourceRow)> {
    let (app, id) = q.get("item")?.split_once(':')?;
    if !repo::LINKED_APPS.contains(&app) || !is_id(id) {
        return None;
    }
    repo::app_row(&state.db, app, id).await.map(|r| (app.to_string(), r))
}

/// POST `/vuuut/maps/{id}/items/{app}/{item}/`.
pub(crate) async fn item_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, app, item)): Path<(String, String, String)>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(m) = load(&state, &id).await else { return flash_to(BASE, "error", "That map could not be found.") };
    let back = format!("{BASE}{}/?item={app}:{item}#mp-place", m.id);
    if !repo::LINKED_APPS.contains(&app.as_str())
        || !is_id(&item)
        || repo::app_row(&state.db, &app, &item).await.is_none()
    {
        return flash_to(&format!("{BASE}{}/", m.id), "error", "That could not be found.");
    }
    let get = |k: &str| f.get(k).map(|v| v.trim().to_string()).unwrap_or_default();
    let (lat, lng) = (get("latitude"), get("longitude"));
    let (lat, lng) = if lat.is_empty() && lng.is_empty() {
        (String::new(), String::new())
    } else {
        match rules::coords(&lat, &lng) {
            Some((a, b)) => (format!("{a}"), format!("{b}")),
            None => {
                return flash_to(
                    &back,
                    "error",
                    "The latitude must be between -90 and 90 and the longitude between -180 and 180.",
                )
            }
        }
    };
    let clean = |v: String, n: usize| vuuut_core::directory::clean(&v, n);
    match repo::set_app_location(
        &state.db,
        &app,
        &item,
        &clean(get("address"), 300),
        &clean(get("town"), 120),
        &lat,
        &lng,
    )
    .await
    {
        Ok(()) => flash_to(
            &back,
            "ok",
            if lat.is_empty() { "Saved — off the maps until it has a position." } else { "Location saved." },
        ),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

fn place_form(m: &Map, p: &Place, style: &rules::Style, home: &str) -> String {
    format!(
        r#"<form id="mp-place" method="post" action="{BASE}{map}/places/" class="card padded mp-place"><input type="hidden" name="place_id" value="{id}">
<div class="cl-entry-head"><b>{heading}</b>{cancel}</div>{title}
<div class="mp-find">{address}<button class="btn tonal" type="button" data-mp-find>Find</button></div><p class="muted mp-hint" data-mp-found>Find looks the address up on OpenStreetMap. Or click the map, or drag the pin.</p>
<div class="mp-picker" data-mp-picker data-home="{home}" data-tiles="{tiles}" data-attribution="{attr}" data-max="{max}"></div>
<div class="wf-two">{lat}{lng}</div>{desc}<div class="wf-two">{url}{phone}</div><div class="wf-two">{category}{tint}</div>{image}
<div class="cl-entry-actions"><button class="btn" type="submit">{save}</button></div></form>"#,
        map = esc(&m.id),
        id = esc(&p.id),
        heading = if p.id.is_empty() { "Add a place" } else { "Edit this place" },
        cancel = if p.id.is_empty() {
            String::new()
        } else {
            format!(r#"<a class="btn text small" href="{BASE}{}/">New place instead</a>"#, esc(&m.id))
        },
        title = input("title", "Name", &p.title, r#" required maxlength="160""#),
        address = input("address", "Address", &p.address, r#" maxlength="300" data-mp-address"#),
        tiles = esc(style.tiles),
        attr = esc(style.attribution),
        max = style.max_zoom,
        lat = input("latitude", "Latitude", &p.latitude, r#" required inputmode="decimal" data-mp-lat"#),
        lng = input("longitude", "Longitude", &p.longitude, r#" required inputmode="decimal" data-mp-lng"#),
        desc = textarea("description", "About it (shown when the pin is clicked)", &p.description, 2, 1000),
        url = input("url", "Link (optional)", &p.url, r#" maxlength="500""#),
        phone = input("phone", "Phone (optional)", &p.phone, r#" maxlength="60""#),
        category = input("category", "Group (optional — a list filter)", &p.category, r#" maxlength="80""#),
        tint = select("tint", "Pin colour", &tint_options(true), &p.tint),
        image = input("image", "Photo address (optional)", &p.image, r#" maxlength="500""#),
        save = if p.id.is_empty() { "Add place" } else { "Save place" },
        home = esc(home),
    )
}

/// The picker map and the address look-up. Leaflet comes from the maps
/// runtime (`window.VuuutMaps.load`), with its integrity hash.
const PLACE_SCRIPT: &str = r#"<script>(()=>{const f=document.getElementById('mp-place');if(!f)return;const box=f.querySelector('[data-mp-picker]'),la=f.querySelector('[data-mp-lat]'),ln=f.querySelector('[data-mp-lng]'),ad=f.querySelector('[data-mp-address]'),note=f.querySelector('[data-mp-found]');let map,pin;
const r6=v=>Math.round(v*1e6)/1e6;const set=(a,b,move)=>{la.value=r6(a);ln.value=r6(b);if(!map)return;if(!pin){pin=L.marker([a,b],{draggable:true}).addTo(map);pin.on('dragend',()=>{const p=pin.getLatLng();set(p.lat,p.lng,false);});}else pin.setLatLng([a,b]);if(move)map.setView([a,b],Math.max(map.getZoom(),15));};
const start=()=>{if(!window.VuuutMaps){setTimeout(start,150);return;}VuuutMaps.load().then(L=>{map=L.map(box,{scrollWheelZoom:false});L.tileLayer(box.dataset.tiles,{maxZoom:19,maxNativeZoom:+box.dataset.max||19,attribution:box.dataset.attribution,subdomains:'abcd'}).addTo(map);
const a=parseFloat(la.value),b=parseFloat(ln.value);if(!isNaN(a)&&!isNaN(b)){map.setView([a,b],15);set(a,b,false);}else{const h=(box.dataset.home||'').split(',').map(Number);if(h.length===2&&!isNaN(h[0])&&!isNaN(h[1]))map.setView(h,13);else map.setView([20,0],2);}map.on('click',e=>set(e.latlng.lat,e.latlng.lng,false));}).catch(()=>{box.hidden=true;});};start();
[la,ln].forEach(i=>i.addEventListener('change',()=>{const a=parseFloat(la.value),b=parseFloat(ln.value);if(!isNaN(a)&&!isNaN(b))set(a,b,true);}));
f.querySelector('[data-mp-find]').addEventListener('click',()=>{const q=ad.value.trim();if(!q){ad.focus();return;}note.textContent='Looking it up…';fetch('https://nominatim.openstreetmap.org/search?format=json&limit=1&q='+encodeURIComponent(q),{headers:{'Accept':'application/json'}}).then(r=>r.json()).then(d=>{if(!d.length){note.textContent='No match — try adding the town or country, or click the map.';return;}set(+d[0].lat,+d[0].lon,true);note.textContent='Found: '+d[0].display_name+'. Drag the pin to fine-tune.';}).catch(()=>{note.textContent='The look-up didn’t answer. Click the map instead.';});});})();</script>"#;

pub(crate) async fn map_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(m) = load(&state, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That map could not be found.");
    };
    let s = vuuut_front::maps::settings(&state);
    let style = rules::style(if m.style.is_empty() { &s.style } else { &m.style });
    let item_open = open_item(&state, &q).await;
    let left = if m.source == "places" {
        let places = repo::places(&state.db, &m.id).await;
        // An app's listing, property or venue is edited in its app.
        let editing = q.get("place").and_then(|pid| places.iter().find(|p| &p.id == pid && !p.is_linked())).cloned();
        let mut linked_detail: HashMap<String, (String, String)> = HashMap::new();
        for p in places.iter().filter(|p| p.is_linked()) {
            let (app, _) = linked_app(&p.app, &p.item_id);
            let href = format!("{BASE}{}/?item={}:{}#mp-place", m.id, p.app, p.item_id);
            let shown =
                repo::linked_row(&state.db, &p.app, &p.item_id).await.and_then(|r| r.pin().map(|pin| pin.address));
            let detail = match shown {
                Some(addr) => {
                    [app, addr.as_str()].iter().filter(|v| !v.is_empty()).copied().collect::<Vec<_>>().join(" · ")
                }
                None => format!("{app} · not on the map now: unpublished, no position or a hidden address"),
            };
            linked_detail.insert(p.id.clone(), (detail, href));
        }
        let items: String = places
            .iter()
            .enumerate()
            .map(|(n, p)| {
                let on = editing.as_ref().is_some_and(|e| e.id == p.id);
                let (detail, href) = linked_detail.get(&p.id).cloned().unwrap_or_else(|| {
                    ([p.address.as_str(), p.category.as_str()].iter().filter(|v| !v.is_empty()).copied().collect::<Vec<_>>().join(" · "), format!("{BASE}{}/?place={}#mp-place", m.id, p.id))
                });
                format!(
                    r#"<li class="cl-item{cls}"><span class="mp-dot" style="--c:{hex}"></span><a href="{href}"><b>{title}</b><small class="muted">{detail}</small></a><span class="mp-moves">{up}{down}</span><form method="post" action="{BASE}{map}/places/{id}/delete/" data-confirm="Remove this place|“{title}” comes off the map."><button class="icon-btn" type="submit" title="Remove">{del}</button></form></li>"#,
                    cls = if on { " on" } else { "" },
                    hex = rules::tint_hex(if p.tint.is_empty() { if m.pin_tint.is_empty() { &s.pin } else { &m.pin_tint } } else { &p.tint }),
                    map = esc(&m.id),
                    id = esc(&p.id),
                    title = esc(&p.title),
                    href = esc(&href),
                    detail = esc(&detail),
                    up = if n > 0 { format!(r#"<form method="post" action="{BASE}{}/places/{}/move/?dir=up"><button class="icon-btn" type="submit" title="Move up">↑</button></form>"#, esc(&m.id), esc(&p.id)) } else { String::new() },
                    down = if n + 1 < places.len() { format!(r#"<form method="post" action="{BASE}{}/places/{}/move/?dir=down"><button class="icon-btn" type="submit" title="Move down">↓</button></form>"#, esc(&m.id), esc(&p.id)) } else { String::new() },
                    del = svg("delete"),
                )
            })
            .collect();
        let blank = Place::default();
        format!(
            r#"<div class="section">Places <span class="muted">{n}</span></div>{list}{form}{script}"#,
            n = places.len(),
            list = if places.is_empty() {
                r#"<p class="muted cl-none">No places yet. Add the first with the form below.</p>"#.to_string()
            } else {
                format!(r#"<ul class="cl-items card">{items}</ul>"#)
            },
            form = match &item_open {
                Some((app, r)) => item_form(&m, app, r, style),
                None => place_form(
                    &m,
                    editing.as_ref().unwrap_or(&blank),
                    style,
                    &places
                        .iter()
                        .find_map(|p| vuuut_core::maps::coords(&p.latitude, &p.longitude))
                        .map(|(a, b)| format!("{a},{b}"))
                        .unwrap_or_default()
                ),
            },
            script = PLACE_SCRIPT,
        )
    } else {
        // Every located listing, property or venue — each opens here to be
        // moved; those with no position yet are offered to place.
        let rows = repo::source_rows(&state.db, &m.source, &m.source_filter).await;
        let unplaced = repo::unplaced_rows(&state.db, &m.source).await;
        let hex = rules::tint_hex(if m.pin_tint.is_empty() { &s.pin } else { &m.pin_tint });
        let row_li = |r: &repo::SourceRow, placed: bool| {
            let on = item_open.as_ref().is_some_and(|(_, o)| o.id == r.id);
            format!(
                r#"<li class="cl-item{cls}"><span class="mp-dot" style="--c:{c}"></span><a href="{BASE}{map}/?item={src}:{id}#mp-place"><b>{title}</b><small class="muted">{detail}</small></a></li>"#,
                cls = if on { " on" } else { "" },
                c = if placed { hex } else { "#9aa0a6" },
                map = esc(&m.id),
                src = esc(&m.source),
                id = esc(&r.id),
                title = esc(&r.title),
                detail = esc(&if placed {
                    if r.hidden != 0 {
                        format!("{} · address hidden by the owner", r.town)
                    } else {
                        r.address()
                    }
                } else {
                    "No position yet — open it to place it".to_string()
                }),
            )
        };
        let items: String = rows.iter().take(300).map(|r| row_li(r, true)).collect();
        let waiting: String = unplaced.iter().map(|r| row_li(r, false)).collect();
        let (app, href) = match m.source.as_str() {
            "listings" => ("Directories", "/vuuut/directories/"),
            "properties" => ("Real Estate & Property", "/vuuut/properties/"),
            _ => ("Events → Venues", "/vuuut/events/venues/"),
        };
        format!(
            r#"<div class="banner info">{info}<span class="msg">The pins are every {what} with a location, from <a href="{href}">{app}</a>. Open one to move it — it moves there too. Choose which in <a href="{BASE}{id}/settings/">Settings</a>.</span></div><div class="section">Pins <span class="muted">{n}</span></div>{list}{waiting}{form}{script}"#,
            info = svg("info"),
            what = source_label(&m.source).to_lowercase().trim_end_matches('s').to_string(),
            id = esc(&m.id),
            n = rows.len(),
            list = if rows.is_empty() {
                r#"<p class="muted cl-none">Nothing has a position yet.</p>"#.to_string()
            } else {
                format!(r#"<ul class="cl-items card">{items}</ul>"#)
            },
            waiting = if waiting.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<div class="section">Not on the map yet <span class="muted">{}</span></div><ul class="cl-items card">{waiting}</ul>"#,
                    unplaced.len()
                )
            },
            form = item_open.as_ref().map(|(app, r)| item_form(&m, app, r, style)).unwrap_or_default(),
            script = if item_open.is_some() { PLACE_SCRIPT } else { "" },
        )
    };
    let body = format!(
        r#"{head}{tabs}{banner}<div class="cl-split rise" style="--i:3"><div>{left}</div><div><div class="section">Preview</div><div class="card cl-preview mp-preview"><iframe src="{BASE}{id}/preview/" title="Preview" loading="lazy" style="height:{h}px"></iframe></div>
<p class="muted mp-hint">Show it with <code>{{{{map "{slug}"}}}}</code> in a theme, or the Map card in the editor.</p></div></div>{assets}"#,
        head = crate::tools::item_head(
            "maps",
            BASE,
            &m.name,
            &map_sub(&m),
            None,
            if m.is_active() { "" } else { r#"<span class="chip draft">Draft</span>"# }
        ),
        tabs = map_tabs(&m, "pins"),
        banner = flash_banner(&q),
        id = esc(&m.id),
        h = m.height.clamp(200, 900) + 30,
        slug = esc(&m.slug),
        assets = vuuut_front::maps::asset_tags(),
    );
    screen(&actor, &m.name, body)
}

pub(crate) async fn place_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(m) = load(&state, &id).await else { return flash_to(BASE, "error", "That map could not be found.") };
    let back = format!("{BASE}{}/", m.id);
    let place_id = f.get("place_id").filter(|v| is_id(v)).cloned();
    if let Some(pid) = &place_id {
        if !repo::place(&state.db, pid).await.is_some_and(|p| p.map_id == m.id && !p.is_linked()) {
            return flash_to(&back, "error", "That place could not be found.");
        }
    }
    let i = match PlaceInput::from_form(&f) {
        Ok(i) => i,
        Err(e) => {
            return flash_to(
                &place_id.map(|p| format!("{back}?place={p}#mp-place")).unwrap_or(format!("{back}#mp-place")),
                "error",
                &e,
            )
        }
    };
    match repo::save_place(&state.db, place_id.as_deref(), &m.id, &i).await {
        Ok(_) => flash_to(&back, "ok", if place_id.is_some() { "Place saved." } else { "Place added." }),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn place_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, pid)): Path<(String, String)>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(m) = load(&state, &id).await else { return flash_to(BASE, "error", "That map could not be found.") };
    let back = format!("{BASE}{}/", m.id);
    if !is_id(&pid) {
        return flash_to(&back, "error", "That place could not be found.");
    }
    match repo::delete_place(&state.db, &m.id, &pid).await {
        Ok(()) => flash_to(&back, "ok", "Place removed."),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn place_move(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, pid)): Path<(String, String)>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(m) = load(&state, &id).await else { return flash_to(BASE, "error", "That map could not be found.") };
    let back = format!("{BASE}{}/", m.id);
    if !is_id(&pid) {
        return flash_to(&back, "error", "That place could not be found.");
    }
    match repo::move_place(&state.db, &m.id, &pid, q.get("dir").map(String::as_str) == Some("up")).await {
        Ok(()) => Redirect::to(&back).into_response(),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

/// The map as the site draws it, standalone, for the preview frame.
pub(crate) async fn map_preview(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let Some(m) = load(&state, &id).await else { return (StatusCode::NOT_FOUND, "not found").into_response() };
    let view = vuuut_front::maps::view(&state, &m).await;
    let html = rules::render(&view, "mp-preview");
    let accent = state.settings.get_str("accent_color").unwrap_or_else(|| "#3a5ccc".into());
    Html(format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Preview</title>
<style>:root{{--ghost-accent-color:{accent}}}.vmp{{margin:0!important}}body{{margin:0;padding:14px;font:15px/1.5 ui-sans-serif,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;color:#15171a;background:#fff}}.vmp{{margin:0!important}}</style>{assets}</head><body>{html}</body></html>"#,
        accent = esc(&accent),
        assets = vuuut_front::maps::asset_tags(),
    ))
    .into_response()
}

// ---------------------------------------------------------------------------
// a map's settings
// ---------------------------------------------------------------------------

pub(crate) async fn map_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(m) = load(&state, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That map could not be found.");
    };
    let mut filters: Vec<(String, String)> = Vec::new();
    for (key, _, _) in rules::SOURCES.iter().filter(|(k, _, _)| *k != "places") {
        for (slug, name) in repo::source_filters(&state.db, key).await {
            filters.push((format!("{key}|{slug}"), name));
        }
    }
    let filter_opts: String =
        std::iter::once(format!(r#"<option value="" data-source="">Everything with a location</option>"#))
            .chain(filters.iter().map(|(v, name)| {
                let (src, slug) = v.split_once('|').unwrap_or(("", ""));
                format!(
                    r#"<option value="{slug}" data-source="{src}"{s}>{name}</option>"#,
                    slug = esc(slug),
                    src = esc(src),
                    s = if m.source == src && m.source_filter == slug { " selected" } else { "" },
                    name = esc(name)
                )
            }))
            .collect();
    let body = format!(
        r#"{head}{tabs}{banner}<form id="mp-settings" method="post" action="{BASE}{id}/settings/" class="dr-split rise" style="--i:2">
<div><div class="card padded">{name}{slug}{status}</div>
<div class="section">Pins</div><div class="card padded"><label class="field fixed"><select name="source" data-mp-source>{sources}</select><span>Where the pins come from</span>{SELECT_CARET}</label><label class="field fixed" data-mp-filter><select name="source_filter">{filter_opts}</select><span>Only</span>{SELECT_CARET}</label>{pin}</div></div>
<div><div class="section">Look</div><div class="card padded">{style}<div class="wf-two">{height}{zoom}</div><div class="wf-two">{clat}{clng}</div><p class="muted mp-hint">Leave zoom and centre blank to fit every pin.</p></div>
<div class="section">Around it</div><div class="card rows">{list}{search}{scroll}</div></div></form>
<div class="nb-danger"><form method="post" action="{BASE}{id}/duplicate/"><button class="btn tonal small" type="submit">{dup} Duplicate</button></form><form method="post" action="{BASE}{id}/delete/" data-confirm="Delete this map|“{name_raw}” and its places are deleted. Pages that show it show nothing."><button class="btn tonal danger small" type="submit">{del} Delete map</button></form></div>
<script>(()=>{{const s=document.querySelector('[data-mp-source]'),w=document.querySelector('[data-mp-filter]'),f=w.querySelector('select');const sync=()=>{{w.hidden=s.value==='places';[...f.options].forEach(o=>{{if(!o.dataset.source)return;const ok=o.dataset.source===s.value;o.hidden=!ok;o.disabled=!ok;if(!ok&&o.selected)f.value='';}});}};s.addEventListener('change',sync);sync();}})();</script>"#,
        head = crate::tools::item_head("maps", BASE, &m.name, &map_sub(&m), Some("mp-settings"), ""),
        tabs = map_tabs(&m, "settings"),
        banner = flash_banner(&q),
        id = esc(&m.id),
        name = input("name", "Name", &m.name, r#" required maxlength="120""#),
        slug = input("slug", "Handle — {{map \"…\"}}", &m.slug, r#" maxlength="80" pattern="[a-z0-9\-]*""#),
        status = select(
            "status",
            "Status",
            &[
                ("active".into(), "Active — shows wherever it's placed".into()),
                ("draft".into(), "Draft — shows nowhere".into())
            ],
            &m.status
        ),
        sources = rules::SOURCES
            .iter()
            .map(|(k, l, about)| format!(
                r#"<option value="{k}" title="{a}"{s}>{l}</option>"#,
                a = esc(about),
                s = if *k == m.source { " selected" } else { "" }
            ))
            .collect::<String>(),
        pin = select("pin_tint", "Pin colour", &tint_options(true), &m.pin_tint),
        style = select("style", "Map style", &style_options(true), &m.style),
        height = input("height", "Height (px)", &m.height.to_string(), r#" type="number" min="200" max="900""#),
        zoom = input(
            "zoom",
            "Zoom (1–19, blank: fit)",
            &if m.zoom > 0 { m.zoom.to_string() } else { String::new() },
            r#" type="number" min="0" max="19""#
        ),
        clat = input("center_lat", "Centre latitude", &m.center_lat, r#" inputmode="decimal""#),
        clng = input("center_lng", "Centre longitude", &m.center_lng, r#" inputmode="decimal""#),
        list = row(
            "list",
            "blue",
            "List beside the map",
            "Every pin as a list; clicking one opens it on the map.",
            &switch("show_list", m.show_list != 0)
        ),
        search = row(
            "search",
            "purple",
            "Search box",
            "Filter the pins by name, address or group.",
            &switch("search", m.search != 0)
        ),
        scroll = row(
            "tune",
            "slate",
            "Zoom with the scroll wheel",
            "Off: visitors hold Ctrl (⌘ on a Mac), so the page scrolls past the map.",
            &switch("scroll_zoom", m.scroll_zoom != 0)
        ),
        name_raw = esc(&m.name),
        dup = svg("copy"),
        del = svg("delete"),
    );
    screen(&actor, &format!("{} settings", m.name), body)
}

pub(crate) async fn map_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(m) = load(&state, &id).await else { return flash_to(BASE, "error", "That map could not be found.") };
    let back = format!("{BASE}{}/settings/", m.id);
    let i = match MapInput::from_form(&f) {
        Ok(i) => i,
        Err(e) => return flash_to(&back, "error", &e),
    };
    match repo::update(&state.db, &m.id, &i).await {
        Ok(()) => flash_to(&back, "ok", "Saved."),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn map_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(m) = load(&state, &id).await else { return flash_to(BASE, "error", "That map could not be found.") };
    match repo::delete(&state.db, &m.id).await {
        Ok(()) => flash_to(BASE, "ok", "Map deleted."),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

pub(crate) async fn map_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(m) = load(&state, &id).await else { return flash_to(BASE, "error", "That map could not be found.") };
    match repo::duplicate(&state.db, &m.id).await {
        Ok(Some(new_id)) => flash_to(&format!("{BASE}{new_id}/settings/"), "ok", "Copied. Rename the copy."),
        Ok(None) => flash_to(BASE, "error", "That map could not be found."),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

// ---------------------------------------------------------------------------
// site defaults
// ---------------------------------------------------------------------------

pub(crate) async fn defaults_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = vuuut_front::maps::settings(&state);
    let body = format!(
        r#"{head}{tabs}{banner}<form id="mp-defaults" method="post" action="{BASE}settings/" class="rise" style="--i:2">
<div class="section">Every map</div><div class="card padded">{style}{pin}</div><div class="card rows">{scroll}</div>
<p class="muted mp-hint">A saved map can choose its own style and pin colour. The single-point maps the apps draw — a listing's, a property's, a venue's — always use these.</p></form>"#,
        head = crate::tools::tool_head("maps", Some("mp-defaults"), ""),
        tabs = top_tabs("settings"),
        banner = flash_banner(&q),
        style = select(rules::SETTING_STYLE, "Map style", &style_options(false), &s.style),
        pin = select(rules::SETTING_PIN, "Pin colour", &tint_options(false), &s.pin),
        scroll = row(
            "tune",
            "slate",
            "Zoom with the scroll wheel everywhere",
            "Off: visitors hold Ctrl (⌘ on a Mac) to zoom, so the page scrolls past maps.",
            &switch(rules::SETTING_SCROLL, s.scroll_zoom)
        ),
    );
    screen(&actor, "Map defaults", body)
}

pub(crate) async fn defaults_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{BASE}settings/");
    let style = f.get(rules::SETTING_STYLE).filter(|v| rules::is_style(v)).cloned().unwrap_or_else(|| "voyager".into());
    let pin = f.get(rules::SETTING_PIN).filter(|v| rules::is_tint(v)).cloned().unwrap_or_else(|| "red".into());
    let writes = [
        (rules::SETTING_STYLE, serde_json::json!(style)),
        (rules::SETTING_PIN, serde_json::json!(pin)),
        (
            rules::SETTING_SCROLL,
            serde_json::json!(if f.get(rules::SETTING_SCROLL).is_some_and(|v| !v.is_empty()) {
                "true"
            } else {
                "false"
            }),
        ),
    ];
    match state.settings.set_many(&state.db, &writes).await {
        Ok(()) => flash_to(&back, "ok", "Saved."),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn hub_state(state: &AppState) -> (bool, String) {
    let n = repo::list(&state.db).await.map(|l| l.iter().filter(|m| m.is_active()).count()).unwrap_or(0);
    (
        n > 0,
        match n {
            0 => "None yet".into(),
            1 => "1 map".into(),
            n => format!("{n} maps"),
        },
    )
}

/// What the editor's Map card offers.
pub(crate) async fn editor_choices(state: &AppState) -> serde_json::Value {
    let counts = repo::place_counts(&state.db).await;
    serde_json::Value::Array(
        repo::list(&state.db)
            .await
            .unwrap_or_default()
            .iter()
            .map(|m| {
                let detail = if m.source == "places" {
                    let n = counts.get(&m.id).copied().unwrap_or(0);
                    format!("{n} place{}", if n == 1 { "" } else { "s" })
                } else {
                    format!("Every {} with a location", source_label(&m.source).to_lowercase().trim_end_matches('s'))
                };
                serde_json::json!({"id": m.id, "name": m.name, "active": m.is_active(), "detail": detail})
            })
            .collect(),
    )
}
