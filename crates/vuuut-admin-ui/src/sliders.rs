//! Tools → Slider & Carousel: the admin screens.
//!
//! The rules and the renderer are [`vuuut_core::sliders`], the queries
//! [`vuuut_db::repos::sliders`], and the public half — the runtime and the
//! swap of placeholders for sliders on every page — is
//! `vuuut_front::sliders`. Here:
//!
//! * **Sliders** (`/vuuut/sliders/`) — every slider as a card with its first
//!   slide, its kind, whether it is live, and the line a theme uses to show it.
//! * **New** (`/vuuut/sliders/new/`) — a name and a starting point: ten
//!   templates, from a hero slider to a logo ticker, each a normal slider
//!   that can be changed in every respect.
//! * **The editor** (`/vuuut/sliders/{id}/`) — settings down the left
//!   (`assets/sliders-editor.js`), a live preview on the right that the
//!   server renders with the same function the site uses, at desktop, tablet
//!   and phone widths.
//!
//! A slider reaches a page three ways, all through one placeholder
//! (`vuuut_core::sliders::placeholder`): the post and page editor's Slider
//! card (`assets/veditor-sliders.js`), `{{slider "slug"}}` in a theme, and the
//! page builder's Slider widget.
//!
//! ## The security contract
//!
//! Administrators only, like Forms: a slider shows on public pages. Every
//! write — save, preview, copy, delete — is origin-checked. The editor's
//! script is a convenience: what it posts is one JSON document that the
//! server parses and passes through `vuuut_core::sliders::normalise`, which
//! keeps only values on offer and only ordinary links and media addresses.
//! The preview is rendered by the server from that normalised document;
//! nothing the browser sends is placed in a page unescaped.

use super::*;
use vuuut_core::sliders::{self as rules, Slider};
use vuuut_db::repos::sliders as repo;

const BASE: &str = "/vuuut/sliders/";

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
        std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../assets/sliders-editor.js")));
    &HASH
}

fn kind_label(kind: &str) -> &'static str {
    rules::KINDS.iter().find(|(k, _, _)| *k == kind).map(|(_, l, _)| *l).unwrap_or("Slider")
}

/// The first slide as a small picture: its photo, else its colours.
fn thumb(data: &Slider) -> String {
    if data.source.kind != "manual" {
        return format!(
            r#"<div class="sle-thumb sle-thumb-dyn">{}<span>{}</span></div>"#,
            svg("posts"),
            if data.source.kind == "pages" { "Pages" } else { "Latest posts" }
        );
    }
    let first = data.slides.iter().find(|s| !s.hidden);
    let Some(s) = first else { return format!(r#"<div class="sle-thumb sle-thumb-empty">{}</div>"#, svg("carousel")) };
    let pic = rules::safe_media(&s.image);
    if !pic.is_empty() && !pic.to_ascii_lowercase().contains(".mp4") {
        return format!(
            r#"<div class="sle-thumb"><img src="{}" alt="" loading="lazy"><b>{}</b></div>"#,
            esc(&pic),
            esc(&s.heading.replace('|', ""))
        );
    }
    let a = rules::colour(&s.bg, "#334155");
    let b = rules::colour(&s.bg2, &a);
    format!(
        r#"<div class="sle-thumb" style="background:linear-gradient(135deg,{a},{b})"><b>{}</b></div>"#,
        esc(&s.heading.replace('|', ""))
    )
}

fn usage_line(slug: &str) -> String {
    format!(r#"<code class="sle-code" title="Use in a theme template">{{{{slider "{}"}}}}</code>"#, esc(slug))
}

// ---------------------------------------------------------------------------
// the list
// ---------------------------------------------------------------------------

pub(crate) async fn sliders_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let rows = repo::list(&state.db).await.unwrap_or_else(|e| {
        tracing::error!("sliders: list failed: {e}");
        Vec::new()
    });
    let live = rows.iter().filter(|r| r.is_active()).count();
    let body = if rows.is_empty() {
        format!(
            r#"<div class="card sle-empty rise" style="--i:2"><div class="sle-empty-art">{art}</div><h2>Make your first slider</h2>
<p class="muted">Hero banners, card carousels, testimonials, logo tickers, photo galleries and 3D coverflows — designed here, shown anywhere on the site.</p>
<a class="btn" href="{BASE}new/">{add} New slider</a></div>"#,
            art = svg("carousel"),
            add = svg("add"),
        )
    } else {
        let cards: String = rows
            .iter()
            .map(|r| {
                let count = if r.data.source.kind == "manual" { countable(r.data.slides.iter().filter(|s| !s.hidden).count() as i64, "slide") } else { format!("Up to {} {}", r.data.source.limit, if r.data.source.kind == "pages" { "pages" } else { "posts" }) };
                format!(
                    r#"<article class="sle-card"><a class="sle-card-pic" href="{BASE}{id}/">{thumb}</a>
<div class="sle-card-body"><div class="sle-card-top"><a class="sle-card-name" href="{BASE}{id}/">{name}</a><span class="chip {status_cls}">{status}</span></div>
<div class="sle-card-meta"><span>{kind}</span><span>{count}</span><span>Edited {updated}</span></div>
{usage}
<div class="sle-card-actions"><a class="btn small tonal" href="{BASE}{id}/">{edit} Edit</a>
<form method="post" action="{BASE}{id}/duplicate/"><button class="btn small text" type="submit">{copy} Duplicate</button></form>
<form method="post" action="{BASE}{id}/delete/" onsubmit="return confirm('Delete this slider? It disappears from every page it is on.')"><button class="btn small text danger" type="submit">{del} Delete</button></form></div></div></article>"#,
                    id = esc(&r.id),
                    thumb = thumb(&r.data),
                    name = esc(&r.name),
                    status_cls = if r.is_active() { "green" } else { "" },
                    status = if r.is_active() { "Live" } else { "Draft" },
                    kind = kind_label(&r.kind),
                    updated = esc(r.updated_at.get(..10).unwrap_or(&r.updated_at)),
                    usage = usage_line(&r.slug),
                    edit = svg("edit"),
                    copy = svg("copy"),
                    del = svg("delete"),
                )
            })
            .collect();
        format!(r#"<div class="sle-cards rise" style="--i:2">{cards}</div>"#)
    };
    page_for_role(
        actor.role,
        "Slider & Carousel",
        "sliders",
        Some(&actor.user),
        &format!(
            r#"{head}{banner}
<div class="sle-intro rise" style="--i:1"><div><b>{total}</b> {sliders} · <b>{live}</b> live</div>
<div class="sle-how"><span>{i1} Posts &amp; pages: type <kbd>/slider</kbd> in the editor</span><span>{i2} Themes: <code>{{{{slider "slug"}}}}</code></span><span>{i3} Page builder: the Slider &amp; Carousel widget</span></div></div>
{body}"#,
            head = crate::tools::tool_head("sliders", None, &format!(r#"<a class="btn" href="{BASE}new/">{} New slider</a>"#, svg("add"))),
            banner = flash_banner(&q),
            total = rows.len(),
            sliders = if rows.len() == 1 { "slider" } else { "sliders" },
            i1 = svg("posts"),
            i2 = svg("code"),
            i3 = svg("layout"),
        ),
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// new
// ---------------------------------------------------------------------------

pub(crate) async fn slider_new_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let cards: String = rules::templates()
        .iter()
        .enumerate()
        .map(|(i, t)| {
            format!(
                r#"<label class="sle-tpl"><input type="radio" name="template" value="{key}"{checked}><span class="sle-tpl-pic">{thumb}<i class="sle-tpl-kind">{kind}</i></span><span class="sle-tpl-name">{name}</span><span class="sle-tpl-about">{about}</span></label>"#,
                key = t.key,
                checked = if i == 0 { " checked" } else { "" },
                thumb = thumb(&t.slider),
                kind = kind_label(&t.slider.kind),
                name = esc(t.name),
                about = esc(t.about),
            )
        })
        .collect();
    page_for_role(
        actor.role,
        "New slider",
        "sliders",
        Some(&actor.user),
        &format!(
            r#"{head}{banner}
<form class="sle-new rise" style="--i:1" method="post" action="{BASE}new/">
<div class="card sle-new-name"><label class="field"><span>Name</span><input type="text" name="name" required maxlength="120" placeholder="Homepage hero" autofocus></label>
<button class="btn" type="submit">{add} Create slider</button></div>
<div class="section">Start from</div>
<div class="sle-tpls">{cards}</div></form>"#,
            head = crate::tools::tool_head_back("sliders", BASE, None, ""),
            banner = flash_banner(&q),
            add = svg("add"),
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
}

pub(crate) async fn slider_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<NewForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let name = f.name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        return flash_to(&format!("{BASE}new/"), "error", "Give the slider a name of up to 120 characters.");
    }
    let doc = rules::templates().into_iter().find(|t| t.key == f.template).map(|t| t.slider).unwrap_or_default();
    match repo::insert(&state.db, name, "active", &doc).await {
        Ok(id) => Redirect::to(&format!("{BASE}{id}/?ok=Created.+Change+anything,+then+save.")).into_response(),
        Err(e) => {
            tracing::error!("sliders: create failed: {e}");
            flash_to(&format!("{BASE}new/"), "error", "The slider could not be created.")
        }
    }
}

// ---------------------------------------------------------------------------
// the editor
// ---------------------------------------------------------------------------

/// The lists the editor's dropdowns offer, from the rules module, so the
/// labels and the allowed values are written in one place.
fn editor_meta() -> serde_json::Value {
    let pairs = |list: &[(&str, &str)]| list.iter().map(|(v, l)| serde_json::json!([v, l])).collect::<Vec<_>>();
    serde_json::json!({
        "kinds": rules::KINDS.iter().map(|(v, l, a)| serde_json::json!([v, l, a])).collect::<Vec<_>>(),
        "effects": pairs(rules::EFFECTS),
        "sources": pairs(rules::SOURCES),
        "heights": pairs(rules::HEIGHTS),
        "ratios": pairs(rules::RATIOS),
        "widths": pairs(rules::WIDTHS),
        "arrows": pairs(rules::ARROWS),
        "arrowPositions": pairs(rules::ARROW_POSITIONS),
        "dots": pairs(rules::DOTS),
        "tones": pairs(rules::TONES),
        "fonts": pairs(rules::FONTS),
        "sizes": pairs(rules::SIZES),
        "overlays": pairs(rules::OVERLAYS),
        "positions": pairs(rules::POSITIONS),
        "aligns": pairs(rules::ALIGNS),
        "focus": pairs(rules::FOCUS),
        "cards": pairs(rules::CARDS),
        "panels": pairs(rules::PANELS),
        "anims": pairs(rules::ANIMS),
        "maxSlides": rules::MAX_SLIDES,
        "previewUrl": vuuut_core::url::base("/vuuut/sliders/{id}/preview/"),
        "uploadUrl": vuuut_core::url::base("/vuuut/api/admin/images/upload/"),
    })
}

/// A whole document for the preview frame: the slider on a plain page, with
/// the same stylesheet and script the site loads.
async fn preview_doc(state: &AppState, name: &str, data: &Slider) -> String {
    let html = vuuut_front::sliders::render(state, name, data, "vsl-preview").await;
    let body = if html.is_empty() {
        let why =
            if data.source.kind == "manual" { "Add a slide to see it here." } else { "No published posts match yet." };
        format!(r#"<p class="pv-empty">{why}</p>"#)
    } else {
        html
    };
    let accent = state.settings.get_str("accent_color").unwrap_or_else(|| "#1f4e79".into());
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Preview</title>
<style>:root{{--ghost-accent-color:{accent}}}html{{background:#eef0f3}}body{{margin:0;padding:40px 28px 56px;font:16px/1.6 ui-sans-serif,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;color:#111827}}body.dark{{background:#0f1115;color:#e5e7eb}}main{{max-width:760px;margin:0 auto}}.vsl{{margin-top:0!important}}.pv-empty{{text-align:center;color:#6b7280;padding:80px 0}}</style>
{assets}</head><body><main>{body}</main></body></html>"#,
        accent = esc(&accent),
        assets = vuuut_front::sliders::asset_tags(),
    )
}

pub(crate) async fn slider_edit_page(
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
        return not_found_page_for(actor.role, &actor.user, "That slider does not exist.");
    }
    let Some(row) = repo::find(&state.db, &id).await.ok().flatten() else {
        return not_found_page_for(actor.role, &actor.user, "That slider does not exist. It may have been deleted.");
    };
    let json = serde_json::to_string(&row.data).unwrap_or_else(|_| "{}".into());
    let mut meta = editor_meta();
    meta["previewUrl"] =
        serde_json::Value::String(vuuut_core::url::base(&format!("/vuuut/sliders/{}/preview/", row.id)));
    // Unsplash, when the site has it switched on, beside Upload and the
    // media library in every photo field.
    meta["unsplash"] = crate::editor::unsplash_headers(&state);
    if let Some(accent) = state.settings.get_str("accent_color") {
        meta["accent"] = serde_json::Value::String(accent);
    }
    let preview = preview_doc(&state, &row.name, &row.data).await;
    // The tags a "Latest posts" slider can narrow to.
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

    page_for_role(
        actor.role,
        &format!("{} · Slider", row.name),
        "sliders",
        Some(&actor.user),
        &format!(
            r#"{head}{banner}
<form id="sle-form" class="sle" method="post" action="{BASE}{id}/">
<input type="hidden" name="data" id="sle-data" value="{json}">
<div class="sle-top card rise" style="--i:1">
<label class="field sle-name"><span>Name</span><input type="text" name="name" value="{name}" required maxlength="120"></label>
<label class="field sle-slug"><span>Theme handle</span><input type="text" name="slug" value="{slug}" maxlength="80" pattern="[a-z0-9\-]+" title="Lower-case letters, digits and hyphens"></label>
<label class="field fixed sle-status"><select name="status">{status}</select><span>Status</span>{caret}</label>
</div>
<div class="sle-grid rise" style="--i:2">
<aside class="sle-panel card" id="sle-panel" data-meta="{meta}">
<noscript><p class="muted">The slider designer needs JavaScript. You can still edit the slider's document directly — it is checked and cleaned when you save.</p>
<textarea name="data_raw" rows="24" class="sle-raw">{json}</textarea></noscript>
</aside>
<section class="sle-stage">
<div class="sle-bar"><div class="seg-bar sle-devices" role="group" aria-label="Preview width">
<button type="button" class="is-on" data-w="100%">{monitor} Desktop</button><button type="button" data-w="820px">Tablet</button><button type="button" data-w="390px">Phone</button></div>
<div class="sle-bar-right"><button type="button" class="btn small text" id="sle-dark" title="Preview on a dark page">{moon}</button><button type="button" class="btn small text" id="sle-replay">{repeat} Replay</button><span class="sle-state" id="sle-state" aria-live="polite"></span></div></div>
<div class="sle-frame-wrap"><iframe id="sle-preview" title="Slider preview" srcdoc="{preview}"></iframe></div>
<div class="card sle-embed"><div class="section">Show it on the site</div>
<div class="sle-embed-row"><span>{posts} In a post or page</span><p>In the editor, press <kbd>+</kbd> or type <kbd>/slider</kbd>, then choose <b>{name}</b>.</p></div>
<div class="sle-embed-row"><span>{code} In a theme template</span><p><code class="sle-copy" data-copy>{{{{slider "{slug}"}}}}</code></p></div>
<div class="sle-embed-row"><span>{layout} In the page builder</span><p>Add the <b>Slider &amp; Carousel</b> widget and pick <b>{name}</b>.</p></div>
</div>
</section></div></form>
<script src="{assets}/unsplash-picker.js" defer></script>
<script src="{assets}/media-picker.js?v={mp}" defer></script>
<script src="{assets}/sliders-editor.js?v={hash}" defer></script>"#,
            mp = crate::asset_hash(include_str!("../assets/media-picker.js")),
            head = crate::tools::tool_head_back(
                "sliders",
                BASE,
                Some("sle-form"),
                &format!(r#"<form method="post" action="{BASE}{id}/duplicate/" class="inline"><button class="btn text" type="submit">{} Duplicate</button></form>"#, svg("copy"), id = esc(&row.id)),
            ),
            banner = flash_banner(&q),
            id = esc(&row.id),
            json = esc(&json),
            name = esc(&row.name),
            slug = esc(&row.slug),
            status = select_options(&[("active", "Live — shown where it is placed"), ("draft", "Draft — shown nowhere")], &row.status),
            caret = SELECT_CARET,
            meta = esc(&meta.to_string()),
            monitor = svg("monitor"),
            moon = svg("moon"),
            repeat = svg("repeat"),
            preview = esc(&preview),
            posts = svg("posts"),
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
    status: String,
    data: String,
    /// The no-script textarea; wins when it is there.
    data_raw: String,
}

/// The posted document, parsed and normalised; `None` when it is not a
/// slider at all.
fn posted_doc(data: &str, raw: &str) -> Option<Slider> {
    let text = if raw.trim().is_empty() { data } else { raw };
    serde_json::from_str::<Slider>(text).ok().map(rules::normalise)
}

pub(crate) async fn slider_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<SaveForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(BASE, "error", "That slider does not exist.");
    }
    let here = format!("{BASE}{id}/");
    let name = f.name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        return flash_to(&here, "error", "Give the slider a name of up to 120 characters.");
    }
    let Some(doc) = posted_doc(&f.data, &f.data_raw) else {
        return flash_to(&here, "error", "The slider's settings could not be read, so nothing was saved.");
    };
    let status = if f.status == "draft" { "draft" } else { "active" };
    let slug = rules::slugify(if f.slug.trim().is_empty() { name } else { f.slug.trim() });
    match repo::update(&state.db, &id, name, &slug, status, &doc).await {
        Ok(()) => flash_to(&here, "ok", "Saved. Every page showing this slider now shows the new version."),
        Err(e) => {
            tracing::error!("sliders: save failed: {e}");
            flash_to(&here, "error", "The slider could not be saved.")
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct PreviewForm {
    name: String,
    data: String,
}

pub(crate) async fn slider_preview(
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
    let name = if f.name.trim().is_empty() { "Slider".to_string() } else { f.name.trim().chars().take(120).collect() };
    ([(header::CACHE_CONTROL, "no-store")], Html(preview_doc(&state, &name, &doc).await)).into_response()
}

pub(crate) async fn slider_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(BASE, "error", "That slider does not exist.");
    }
    match repo::duplicate(&state.db, &id).await {
        Ok(Some(new_id)) => {
            Redirect::to(&format!("{BASE}{new_id}/?ok=Copied.+The+copy+is+a+draft+until+you+make+it+live."))
                .into_response()
        }
        Ok(None) => flash_to(BASE, "error", "That slider does not exist."),
        Err(e) => {
            tracing::error!("sliders: duplicate failed: {e}");
            flash_to(BASE, "error", "The slider could not be copied.")
        }
    }
}

pub(crate) async fn slider_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(BASE, "error", "That slider does not exist.");
    }
    match repo::delete(&state.db, &id).await {
        Ok(()) => flash_to(BASE, "ok", "Deleted. It no longer shows on any page."),
        Err(e) => {
            tracing::error!("sliders: delete failed: {e}");
            flash_to(BASE, "error", "The slider could not be deleted.")
        }
    }
}

/// What the post editor's Slider card and the page builder's widget list:
/// names and a picture of the first slide, never anything else.
pub async fn editor_choices(state: &AppState) -> serde_json::Value {
    let rows = repo::list(&state.db).await.unwrap_or_default();
    serde_json::Value::Array(
        rows.iter()
            .map(|r| {
                let first = r.data.slides.iter().find(|s| !s.hidden);
                serde_json::json!({
                    "id": r.id,
                    "slug": r.slug,
                    "name": r.name,
                    "kind": kind_label(&r.kind),
                    "active": r.is_active(),
                    "slides": if r.data.source.kind == "manual" { r.data.slides.iter().filter(|s| !s.hidden).count() } else { 0 },
                    "dynamic": r.data.source.kind != "manual",
                    "image": first.map(|s| rules::safe_media(&s.image)).unwrap_or_default(),
                    "bg": first.map(|s| rules::colour(&s.bg, "")).unwrap_or_default(),
                    "bg2": first.map(|s| rules::colour(&s.bg2, "")).unwrap_or_default(),
                    "heading": first.map(|s| s.heading.replace('|', "")).unwrap_or_default(),
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_posted_document_is_normalised_before_it_is_used() {
        let doc =
            posted_doc(r#"{"kind":"nope","slides":[{"url":"javascript:x","heading":"<b>"}]}"#, "").expect("parses");
        assert_eq!(doc.kind, "slider");
        assert_eq!(doc.slides[0].url, "");
    }

    #[test]
    fn the_no_script_textarea_wins_when_it_is_filled() {
        let doc = posted_doc(r#"{"kind":"carousel"}"#, r#"{"kind":"ticker"}"#).expect("parses");
        assert_eq!(doc.kind, "ticker");
    }

    #[test]
    fn something_that_is_not_a_slider_is_refused() {
        assert!(posted_doc("not json", "").is_none());
    }

    #[test]
    fn the_theme_line_escapes_the_slug() {
        assert!(usage_line("a\"b").contains("a&quot;b"));
    }
}
