//! Tools → Navigations & Menus → Mega menus: the admin screens.
//!
//! The rules, renderer and templates are [`vuuut_core::menus::mega`], the
//! queries [`vuuut_db::repos::menus`], and the public half — swapping
//! placeholders for menus, the runtime that adopts the theme's colours —
//! is `vuuut_front::megamenu`. Here, under `/vuuut/navigations/mega/`:
//!
//! * **Mega menus** — every menu as a card with a live picture of it open,
//!   which one (if any) replaces the site's primary menu, and the theme
//!   line that places it anywhere else.
//! * **New** — a name and a starting point: the templates, a blank menu, or
//!   the site's own primary navigation turned into dropdowns and panels.
//! * **The editor** — items, panels and blocks down the left
//!   (`assets/megamenu-editor.js`), a live preview on the right drawn by the
//!   same function the site uses, at desktop, tablet and phone widths, on a
//!   light or a dark page; and a signed "Preview on your site" link that
//!   shows the saved menu in the real theme to whoever holds it, for an hour.
//!
//! ## Primary menu
//!
//! The `mega_menu_primary` setting names the menu `{{navigation}}` draws in
//! place of the primary navigation, in every theme and in the page builder's
//! Nav menu widget. Empty means the ordinary menu.
//!
//! ## The security contract
//!
//! Administrators only, like the menus themselves: a mega menu is on every
//! page, and its HTML block is placed as written. Every write is
//! origin-checked. What the editor posts is one JSON document that the
//! server passes through `vuuut_core::menus::mega::normalise` before storing
//! or previewing it.

use crate::*;
use vuuut_core::menus::mega::{self as rules, MegaMenu};
use vuuut_db::repos::menus as repo;

const BASE: &str = "/vuuut/navigations/mega/";

async fn guard(state: &AppState, headers: &HeaderMap, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, Role::Administrator).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let joiner = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{path}{joiner}{encoded}")).into_response()
}

fn editor_hash() -> &'static str {
    static HASH: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../../assets/megamenu-editor.js")));
    &HASH
}

/// The two tabs of Navigations & Menus.
pub(crate) fn tabs(active: &str) -> String {
    let tab = |key: &str, label: &str, icon: &str, href: &str| {
        format!(
            r#"<a class="seg{on}" href="{href}">{ic} {label}<span style="width:8px"></span></a>"#,
            on = if key == active { " on" } else { "" },
            ic = svg(icon),
            label = esc(label),
        )
    };
    format!(
        r#"<div class="seg-bar mme-tabs rise" style="--i:1">{a}{b}{c}</div>"#,
        a = tab("menus", "Menus", "menu", "/vuuut/navigations/"),
        b = tab("mega", "Mega menus", "megamenu", BASE),
        c = tab("extra", "Extra menus", "list", "/vuuut/navigations/extra/"),
    )
}

/// The menu in use as the primary menu, if any.
pub(crate) async fn primary(state: &AppState) -> Option<repo::MegaMenuRow> {
    let handle = state.settings.get_str("mega_menu_primary").filter(|h| rules::is_handle(h))?;
    repo::find_by_handle(&state.db, &handle).await.ok().flatten()
}

/// The note on the Menus tab while a mega menu replaces the primary menu.
pub(crate) async fn active_notice(state: &AppState) -> String {
    let Some(row) = primary(state).await else { return String::new() };
    format!(
        r#"<div class="banner rise mme-notice" style="--i:1">{ic}<span>The <b>primary navigation</b> is replaced on the site by the mega menu <a href="{BASE}{id}/"><b>{name}</b></a>. The menu below still feeds <code>@site.navigation</code>, the secondary menu and anything using <code>{{{{navigation mega=false}}}}</code>.</span>
<form method="post" action="{BASE}primary/" class="inline"><input type="hidden" name="id" value=""><button class="btn small text" type="submit">Use the ordinary menu</button></form></div>"#,
        ic = svg("megamenu"),
        id = esc(&row.id),
        name = esc(&row.name),
    )
}

/// A whole page for a preview frame: a mock site header holding the menu,
/// on a light or dark page, in the site's accent colour.
async fn preview_doc(state: &AppState, name: &str, data: &MegaMenu, open: Option<&str>, dark: bool) -> String {
    let html = vuuut_front::menus::render(state, name, data, "vmm-preview", "/", open).await;
    let accent = state
        .settings
        .get_str("accent_color")
        .map(|c| rules::colour(&c, "#ff1a75"))
        .unwrap_or_else(|| "#ff1a75".into());
    let title = state.settings.get_str("title").unwrap_or_else(|| "Your site".into());
    let body = if data.items.is_empty() {
        r#"<p class="pv-empty">Add an item to see the menu here.</p>"#.to_string()
    } else {
        html
    };
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Preview</title>
<style>:root{{--ghost-accent-color:{accent}}}
html,body{{margin:0;min-height:100%}}body{{font:16px/1.6 ui-sans-serif,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;background:#f6f7f9;color:#15171a}}
body.dark{{background:#0f1115;color:#e8eaee}}
header{{background:#fff;border-bottom:1px solid rgba(0,0,0,.07);position:relative;z-index:5}}body.dark header{{background:#16191f;border-color:rgba(255,255,255,.07)}}
.bar{{max-width:1240px;margin:0 auto;padding:14px 24px;display:flex;align-items:center;gap:28px}}
.logo{{font-weight:800;font-size:1.2rem;letter-spacing:-.02em;white-space:nowrap;display:flex;align-items:center;gap:10px}}.logo i{{width:28px;height:28px;border-radius:8px;background:var(--ghost-accent-color);display:inline-block}}
.bar .vmm{{flex:1}}.bar .vmm-bar{{justify-content:flex-end}}
main{{max-width:1240px;margin:0 auto;padding:56px 24px;display:grid;grid-template-columns:2fr 1fr;gap:32px}}
main span{{display:block;border-radius:14px;background:rgba(0,0,0,.05)}}body.dark main span{{background:rgba(255,255,255,.05)}}
main .h{{height:44px;width:70%;margin-bottom:18px}}main .t{{height:14px;margin:10px 0}}main .b{{height:260px}}
.pv-empty{{flex:1;text-align:right;color:#8a8f98;margin:0}}
@media (max-width:700px){{main{{grid-template-columns:1fr}}}}</style>
{assets}</head><body class="{cls}"><header><div class="bar"><div class="logo"><i></i>{title}</div>{body}</div></header>
<main><div><span class="h"></span><span class="t"></span><span class="t"></span><span class="t" style="width:80%"></span><span class="b" style="margin-top:28px"></span></div><div><span class="b"></span></div></main></body></html>"#,
        assets = vuuut_front::menus::asset_tags(),
        cls = if dark { "dark" } else { "" },
        title = esc(&title),
    )
}

/// The item a picture of the menu should show open: the template's
/// showcase, else the first item that opens anything.
fn first_open(data: &MegaMenu) -> Option<&str> {
    data.items
        .iter()
        .find(|i| i.kind == "mega" && !i.panel.blocks.is_empty())
        .or_else(|| data.items.iter().find(|i| i.kind == "dropdown" && !i.children.is_empty()))
        .map(|i| i.id.as_str())
}

/// A scaled-down live picture: the preview page in a frame drawn at
/// desktop width and shrunk to fit its card.
fn thumb_frame(doc: &str) -> String {
    format!(
        r#"<div class="mme-thumb" data-mme-thumb><iframe title="Mega menu preview" loading="lazy" tabindex="-1" aria-hidden="true" srcdoc="{}"></iframe></div>"#,
        esc(doc)
    )
}

const THUMB_SCRIPT: &str = r#"<script>(function(){function fit(){document.querySelectorAll('[data-mme-thumb]').forEach(function(t){var f=t.querySelector('iframe');if(f)f.style.transform='scale('+(t.clientWidth/1280)+')'})}fit();addEventListener('resize',fit);document.addEventListener('vuuut:patched',fit)})();</script>"#;

fn usage_line(slug: &str) -> String {
    format!(r#"<code class="sle-code" title="Use in a theme template">{{{{mega_menu "{}"}}}}</code>"#, esc(slug))
}

// ---------------------------------------------------------------------------
// the list
// ---------------------------------------------------------------------------

pub(crate) async fn list_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let rows = repo::list(&state.db).await.unwrap_or_else(|e| {
        tracing::error!("megamenu: list failed: {e}");
        Vec::new()
    });
    let in_use = primary(&state).await.map(|r| r.id);
    let body = if rows.is_empty() {
        format!(
            r#"<div class="card sle-empty rise" style="--i:2"><div class="sle-empty-art">{art}</div><h2>Build a mega menu</h2>
<p class="muted">Full-width panels with columns of links, icons, latest posts, images and calls to action — or tidy dropdowns with fly-outs. Start from a template; it takes on your theme's colours and fonts.</p>
<a class="btn" href="{BASE}new/">{add} New mega menu</a></div>"#,
            art = svg("megamenu"),
            add = svg("add"),
        )
    } else {
        let mut cards = String::new();
        for r in &rows {
            let live = in_use.as_deref() == Some(r.id.as_str());
            let doc = preview_doc(&state, &r.name, &r.data, first_open(&r.data), false).await;
            let toggle = if live {
                format!(
                    r#"<form method="post" action="{BASE}primary/"><input type="hidden" name="id" value=""><button class="btn small text" type="submit">Stop using</button></form>"#
                )
            } else {
                format!(
                    r#"<form method="post" action="{BASE}primary/"><input type="hidden" name="id" value="{id}"><button class="btn small tonal" type="submit">{ic} Use as primary menu</button></form>"#,
                    id = esc(&r.id),
                    ic = svg("check")
                )
            };
            cards.push_str(&format!(
                r#"<article class="sle-card mme-card{live_cls}"><a class="mme-card-pic" href="{BASE}{id}/">{thumb}</a>
<div class="sle-card-body"><div class="sle-card-top"><a class="sle-card-name" href="{BASE}{id}/">{name}</a>{chip}</div>
<div class="sle-card-meta"><span>{items}</span><span>{panels}</span><span>Edited {updated}</span></div>
{usage}
<div class="sle-card-actions"><a class="btn small tonal" href="{BASE}{id}/">{edit} Edit</a>{toggle}
<form method="post" action="{BASE}{id}/duplicate/"><button class="btn small text" type="submit">{copy} Duplicate</button></form>
<form method="post" action="{BASE}{id}/delete/" onsubmit="return confirm('Delete this mega menu? If it is the primary menu, the site goes back to the ordinary menu.')"><button class="btn small text danger" type="submit">{del} Delete</button></form></div></div></article>"#,
                live_cls = if live { " is-live" } else { "" },
                id = esc(&r.id),
                thumb = thumb_frame(&doc),
                name = esc(&r.name),
                chip = if live { r#"<span class="chip green">Primary menu</span>"# } else { "" },
                items = countable(r.data.items.len() as i64, "item"),
                panels = countable(r.data.items.iter().filter(|i| i.kind == "mega").count() as i64, "panel"),
                updated = esc(r.updated_at.get(..10).unwrap_or(&r.updated_at)),
                usage = usage_line(&r.slug),
                edit = svg("edit"),
                copy = svg("copy"),
                del = svg("delete"),
            ));
        }
        format!(r#"<div class="mme-cards rise" style="--i:2">{cards}</div>"#)
    };
    let status = match rows.iter().find(|r| in_use.as_deref() == Some(r.id.as_str())) {
        Some(r) => format!(r#"<b>{}</b> replaces the primary menu on every page."#, esc(&r.name)),
        None => r#"The site shows its <a href="/vuuut/navigations/">ordinary menu</a>. Choose <b>Use as primary menu</b> on a mega menu to replace it."#.into(),
    };
    page_for_role(
        actor.role,
        "Mega menus",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="sle-intro rise" style="--i:1"><div>{status}</div>
<div class="sle-how"><span>{i1} Replaces <code>{{{{navigation}}}}</code> in any theme</span><span>{i2} Or place one: <code>{{{{mega_menu "slug"}}}}</code></span><span>{i3} Page builder: the Nav menu widget</span></div></div>
{body}{script}"#,
            head = crate::tools::tool_head("navigations", None, &format!(r#"<a class="btn" href="{BASE}new/">{} New mega menu</a>"#, svg("add"))),
            tabs = tabs("mega"),
            banner = flash_banner(&q),
            i1 = svg("menu"),
            i2 = svg("code"),
            i3 = svg("layout"),
            script = THUMB_SCRIPT,
        ),
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// new
// ---------------------------------------------------------------------------

pub(crate) async fn new_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let mut cards = String::new();
    for (i, t) in rules::templates().iter().enumerate() {
        let doc = preview_doc(&state, t.name, &t.menu, Some(t.showcase), false).await;
        cards.push_str(&format!(
            r#"<label class="sle-tpl mme-tpl"><input type="radio" name="template" value="{key}"{checked}><span class="mme-tpl-pic">{thumb}</span><span class="sle-tpl-name">{name}</span><span class="sle-tpl-about">{about}</span></label>"#,
            key = t.key,
            checked = if i == 0 { " checked" } else { "" },
            thumb = thumb_frame(&doc),
            name = esc(t.name),
            about = esc(t.about),
        ));
    }
    let nav = state.settings.get("navigation").map(|v| match v {
        serde_json::Value::String(s) => serde_json::from_str(&s).unwrap_or(serde_json::Value::Null),
        v => v,
    });
    let from_nav = rules::from_navigation(&nav.unwrap_or(serde_json::Value::Null));
    let nav_doc = preview_doc(&state, "Primary", &from_nav, first_open(&from_nav), false).await;
    cards.push_str(&format!(
        r#"<label class="sle-tpl mme-tpl"><input type="radio" name="template" value="from-nav"><span class="mme-tpl-pic">{thumb}</span><span class="sle-tpl-name">From my primary menu</span><span class="sle-tpl-about">Your current menu: items with sub-items become dropdowns, and deeper ones become panels with a column each.</span></label>
<label class="sle-tpl mme-tpl"><input type="radio" name="template" value="blank"><span class="mme-tpl-pic mme-tpl-blank">{blank}</span><span class="sle-tpl-name">Blank</span><span class="sle-tpl-about">Start with nothing and build it item by item.</span></label>"#,
        thumb = thumb_frame(&nav_doc),
        blank = svg("add"),
    ));
    page_for_role(
        actor.role,
        "New mega menu",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{banner}
<form class="sle-new rise" style="--i:1" method="post" action="{BASE}new/">
<div class="card sle-new-name"><label class="field"><span>Name</span><input type="text" name="name" required maxlength="120" placeholder="Main menu" autofocus></label>
<label class="switch-row mme-use"><input type="checkbox" name="primary" value="1"> Use it as the primary menu straight away</label>
<button class="btn" type="submit">{add} Create mega menu</button></div>
<div class="section">Start from a template — every one adapts to your theme's colours and fonts</div>
<div class="sle-tpls mme-tpls">{cards}</div></form>{script}"#,
            head = crate::tools::tool_head_back("navigations", BASE, None, ""),
            banner = flash_banner(&q),
            add = svg("add"),
            script = THUMB_SCRIPT,
        ),
        true,
    )
    .into_response()
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct NewForm {
    name: String,
    template: String,
    primary: String,
}

pub(crate) async fn create(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<NewForm>) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let name = f.name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        return flash_to(&format!("{BASE}new/"), "error", "Give the mega menu a name of up to 120 characters.");
    }
    let doc = match f.template.as_str() {
        "blank" => MegaMenu::default(),
        "from-nav" => {
            let nav = state.settings.get("navigation").map(|v| match v {
                serde_json::Value::String(s) => serde_json::from_str(&s).unwrap_or(serde_json::Value::Null),
                v => v,
            });
            rules::from_navigation(&nav.unwrap_or(serde_json::Value::Null))
        }
        key => rules::templates().into_iter().find(|t| t.key == key).map(|t| t.menu).unwrap_or_default(),
    };
    match repo::insert(&state.db, name, &doc).await {
        Ok(id) => {
            if f.primary == "1" {
                if let Err(e) =
                    state.settings.set(&state.db, "mega_menu_primary", &serde_json::Value::String(id.clone())).await
                {
                    tracing::error!("megamenu: set primary failed: {}", e.message());
                }
                fire_site_changed(&state);
            }
            Redirect::to(&format!("{BASE}{id}/?ok=Created.+Change+anything,+then+save.")).into_response()
        }
        Err(e) => {
            tracing::error!("megamenu: create failed: {e}");
            flash_to(&format!("{BASE}new/"), "error", "The mega menu could not be created.")
        }
    }
}

// ---------------------------------------------------------------------------
// the editor
// ---------------------------------------------------------------------------

/// The lists the editor's controls offer, from the rules module, so labels
/// and allowed values are written in one place.
fn editor_meta(id: &str) -> serde_json::Value {
    let pairs = |list: &[(&str, &str)]| list.iter().map(|(v, l)| serde_json::json!([v, l])).collect::<Vec<_>>();
    serde_json::json!({
        "itemKinds": pairs(rules::ITEM_KINDS),
        "itemStyles": pairs(rules::ITEM_STYLES),
        "badgeTones": pairs(rules::BADGE_TONES),
        "blockKinds": rules::BLOCK_KINDS.iter().map(|(v, l, a)| serde_json::json!([v, l, a])).collect::<Vec<_>>(),
        "linkStyles": pairs(rules::LINK_STYLES),
        "postLayouts": pairs(rules::POST_LAYOUTS),
        "ctaTones": pairs(rules::CTA_TONES),
        "panelWidths": pairs(rules::PANEL_WIDTHS),
        "looks": pairs(rules::LOOKS),
        "triggers": pairs(rules::TRIGGERS),
        "animations": pairs(rules::ANIMATIONS),
        "widths": pairs(rules::WIDTHS),
        "alignTo": pairs(rules::ALIGN_TO),
        "mobile": pairs(rules::MOBILE),
        "colorModes": pairs(rules::COLOR_MODES),
        "shadows": pairs(rules::SHADOWS),
        "topHovers": pairs(rules::TOP_HOVERS),
        "fontSizes": pairs(rules::FONT_SIZES),
        "icons": vuuut_core::builder::ICONS.iter().map(|(k, d)| serde_json::json!([k, d])).collect::<Vec<_>>(),
        "tags": [],
        "previewUrl": vuuut_core::url::base(&format!("{BASE}{id}/preview/")),
        "uploadUrl": vuuut_core::url::base("/vuuut/api/admin/images/upload/"),
    })
}

pub(crate) async fn edit_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !vuuut_core::ids::is_objectid(&id) {
        return not_found_page_for(actor.role, &actor.user, "That mega menu does not exist.");
    }
    let Some(row) = repo::find(&state.db, &id).await.ok().flatten() else {
        return not_found_page_for(actor.role, &actor.user, "That mega menu does not exist. It may have been deleted.");
    };
    let json = serde_json::to_string(&row.data).unwrap_or_else(|_| "{}".into());
    let mut meta = editor_meta(&row.id);
    let tags: Vec<serde_json::Value> = vuuut_db::repos::tags::all_public(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(|t| {
            let slug = t.slug?;
            let name = t.name.unwrap_or_else(|| slug.clone());
            Some(serde_json::json!([slug, name]))
        })
        .collect();
    meta["tags"] = serde_json::Value::Array(tags);
    meta["unsplash"] = crate::editor::unsplash_headers(&state);
    let is_primary = primary(&state).await.is_some_and(|p| p.id == row.id);
    let site_preview = state
        .settings
        .get_str("admin_session_secret")
        .filter(|s| !s.is_empty())
        .map(|secret| {
            format!(
                "{}?vmm_preview={}",
                vuuut_core::url::base("/"),
                rules::preview_token(&secret, &row.id, chrono::Utc::now().timestamp())
            )
        })
        .unwrap_or_default();
    let preview = preview_doc(&state, &row.name, &row.data, first_open(&row.data), false).await;

    page_for_role(
        actor.role,
        &format!("{} · Mega menu", row.name),
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{banner}
<form id="mme-form" class="sle mme" method="post" action="{BASE}{id}/">
<input type="hidden" name="data" id="mme-data" value="{json}">
<div class="sle-top card rise mme-top" style="--i:1">
<label class="field sle-name"><span>Name</span><input type="text" name="name" value="{name}" required maxlength="120"></label>
<label class="field sle-slug"><span>Theme handle</span><input type="text" name="slug" value="{slug}" maxlength="80" pattern="[a-z0-9\-]+" title="Lower-case letters, digits and hyphens"></label>
<label class="mme-primary"><span class="switch"><input type="checkbox" name="primary" value="1"{checked}><span class="track"><span class="thumb"></span></span></span><span><b>Primary menu</b><small>Replace <code>{{{{navigation}}}}</code> on the site</small></span></label>
</div>
<div class="sle-grid mme-grid rise" style="--i:2">
<aside class="sle-panel card mme-panel" id="mme-panel" data-meta="{meta}">
<noscript><p class="muted">The mega menu builder needs JavaScript. You can still edit the menu's document directly — it is checked and cleaned when you save.</p>
<textarea name="data_raw" rows="24" class="sle-raw">{json}</textarea></noscript>
</aside>
<section class="sle-stage">
<div class="sle-bar"><div class="seg-bar sle-devices" role="group" aria-label="Preview width">
<button type="button" class="is-on" data-w="1280">{monitor} Desktop</button><button type="button" data-w="820">Tablet</button><button type="button" data-w="390">Phone</button></div>
<div class="sle-bar-right"><button type="button" class="btn small text" id="mme-dark" title="Preview on a dark page — the menu takes the page's colours">{moon}</button>{site}<span class="sle-state" id="mme-state" aria-live="polite"></span></div></div>
<div class="mme-openbar" id="mme-openbar" aria-label="Show open"></div>
<div class="sle-frame-wrap mme-frame-wrap"><iframe id="mme-preview" title="Mega menu preview" srcdoc="{preview}"></iframe></div>
<div class="card sle-embed"><div class="section">Show it on the site</div>
<div class="sle-embed-row"><span>{menu} As the primary menu</span><p>Switch on <b>Primary menu</b> above. Every theme's <code>{{{{navigation}}}}</code> draws this instead, in the theme's own colours and fonts.</p></div>
<div class="sle-embed-row"><span>{code} Anywhere in a theme</span><p><code class="sle-copy" data-copy>{{{{mega_menu "{slug}"}}}}</code></p></div>
<div class="sle-embed-row"><span>{layout} In the page builder</span><p>The <b>Nav menu</b> widget shows the primary mega menu when one is in use.</p></div>
</div>
</section></div></form>
<script src="{assets}/unsplash-picker.js" defer></script>
<script src="{assets}/media-picker.js?v={mp}" defer></script>
<script src="{assets}/megamenu-editor.js?v={hash}" defer></script>"#,
            mp = crate::asset_hash(include_str!("../../assets/media-picker.js")),
            head = crate::tools::tool_head_back(
                "navigations",
                BASE,
                Some("mme-form"),
                &format!(r#"<form method="post" action="{BASE}{id}/duplicate/" class="inline"><button class="btn text" type="submit">{} Duplicate</button></form>"#, svg("copy"), id = esc(&row.id)),
            ),
            banner = flash_banner(&q),
            id = esc(&row.id),
            json = esc(&json),
            name = esc(&row.name),
            slug = esc(&row.slug),
            checked = if is_primary { " checked" } else { "" },
            meta = esc(&meta.to_string()),
            monitor = svg("monitor"),
            moon = svg("moon"),
            site = if site_preview.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<a class="btn small tonal" id="mme-site" href="{}" target="_blank" rel="noopener" title="Your real site, in your theme, with this menu as last saved. The link works for an hour.">{} Preview on your site</a>"#,
                    esc(&site_preview),
                    svg("eye")
                )
            },
            preview = esc(&preview),
            menu = svg("menu"),
            code = svg("code"),
            layout = svg("layout"),
            assets = ASSETS,
            hash = editor_hash(),
        ),
        true,
    )
    .into_response()
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct SaveForm {
    name: String,
    slug: String,
    data: String,
    data_raw: String,
    primary: String,
}

fn posted_doc(data: &str, raw: &str) -> Option<MegaMenu> {
    let text = if raw.trim().is_empty() { data } else { raw };
    serde_json::from_str::<MegaMenu>(text).ok().map(rules::normalise)
}

pub(crate) async fn save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<SaveForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(BASE, "error", "That mega menu does not exist.");
    }
    let here = format!("{BASE}{id}/");
    let name = f.name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        return flash_to(&here, "error", "Give the mega menu a name of up to 120 characters.");
    }
    let Some(doc) = posted_doc(&f.data, &f.data_raw) else {
        return flash_to(&here, "error", "The menu could not be read, so nothing was saved.");
    };
    let slug = rules::slugify(if f.slug.trim().is_empty() { name } else { f.slug.trim() });
    if let Err(e) = repo::update(&state.db, &id, name, &slug, &doc).await {
        tracing::error!("megamenu: save failed: {e}");
        return flash_to(&here, "error", "The mega menu could not be saved.");
    }
    // The switch: on names this menu; off clears it only if it was this one.
    let current = state.settings.get_str("mega_menu_primary").unwrap_or_default();
    let wanted = if f.primary == "1" {
        id.clone()
    } else if current == id {
        String::new()
    } else {
        current.clone()
    };
    if wanted != current {
        if let Err(e) =
            state.settings.set(&state.db, "mega_menu_primary", &serde_json::Value::String(wanted.clone())).await
        {
            return flash_to(&here, "error", &e.message());
        }
    }
    fire_site_changed(&state);
    let msg = if f.primary == "1" { "Saved. It is the primary menu on every page now." } else { "Saved." };
    flash_to(&here, "ok", msg)
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct PreviewForm {
    name: String,
    data: String,
    open: String,
    dark: String,
}

pub(crate) async fn preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<PreviewForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    let doc = posted_doc(&f.data, "").unwrap_or_default();
    let name = if f.name.trim().is_empty() { "Menu".to_string() } else { f.name.trim().chars().take(120).collect() };
    let open: String = f.open.chars().filter(|c| c.is_ascii_alphanumeric()).take(16).collect();
    let open = if open.is_empty() { None } else { Some(open.as_str()) };
    ([(header::CACHE_CONTROL, "no-store")], Html(preview_doc(&state, &name, &doc, open, f.dark == "1").await))
        .into_response()
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct PrimaryForm {
    id: String,
}

pub(crate) async fn set_primary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<PrimaryForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let id = f.id.trim();
    let back = headers
        .get(header::REFERER)
        .and_then(|r| r.to_str().ok())
        .filter(|r| r.contains("/navigations/") && !r.contains("/mega/new/"))
        .map(
            |r| if r.ends_with("/navigations/") || r.contains("/navigations/?") { "/vuuut/navigations/" } else { BASE },
        )
        .unwrap_or(BASE);
    if !id.is_empty() {
        if !vuuut_core::ids::is_objectid(id) || repo::find(&state.db, id).await.ok().flatten().is_none() {
            return flash_to(back, "error", "That mega menu does not exist.");
        }
    }
    if let Err(e) = state.settings.set(&state.db, "mega_menu_primary", &serde_json::Value::String(id.to_string())).await
    {
        return flash_to(back, "error", &e.message());
    }
    vuuut_db::content::touch();
    fire_site_changed(&state);
    flash_to(
        back,
        "ok",
        if id.is_empty() {
            "The site shows its ordinary menu again."
        } else {
            "Done. That mega menu is the primary menu on every page now."
        },
    )
}

pub(crate) async fn duplicate(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(BASE, "error", "That mega menu does not exist.");
    }
    match repo::duplicate(&state.db, &id).await {
        Ok(Some(new_id)) => Redirect::to(&format!("{BASE}{new_id}/?ok=Copied.")).into_response(),
        Ok(None) => flash_to(BASE, "error", "That mega menu does not exist."),
        Err(e) => {
            tracing::error!("megamenu: duplicate failed: {e}");
            flash_to(BASE, "error", "The mega menu could not be copied.")
        }
    }
}

pub(crate) async fn delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(BASE, "error", "That mega menu does not exist.");
    }
    let was_primary = primary(&state).await.is_some_and(|p| p.id == id);
    match repo::delete(&state.db, &id).await {
        Ok(()) => {
            if was_primary {
                let _ =
                    state.settings.set(&state.db, "mega_menu_primary", &serde_json::Value::String(String::new())).await;
            }
            fire_site_changed(&state);
            flash_to(
                BASE,
                "ok",
                if was_primary { "Deleted. The site shows its ordinary menu again." } else { "Deleted." },
            )
        }
        Err(e) => {
            tracing::error!("megamenu: delete failed: {e}");
            flash_to(BASE, "error", "The mega menu could not be deleted.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_posted_document_is_normalised_before_it_is_used() {
        let doc =
            posted_doc(r#"{"items":[{"label":"A","url":"javascript:x","kind":"mega","panel":{"columns":99}}]}"#, "")
                .expect("parses");
        assert_eq!(doc.items[0].url, "");
        assert_eq!(doc.items[0].panel.columns, 6);
    }

    #[test]
    fn something_that_is_not_a_menu_is_refused() {
        assert!(posted_doc("nope", "").is_none());
    }

    #[test]
    fn the_theme_line_escapes_the_slug() {
        assert!(usage_line("a\"b").contains("a&quot;b"));
    }
}
