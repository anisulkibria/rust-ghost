//! Tools → Maintenance & Coming soon (`/vuuut/maintenance/`).
//!
//! Close the site behind one page: a coming-soon page for a site that is not
//! open yet (200, `noindex`) or a maintenance page while work is done (503,
//! `Retry-After`). The page is a page-builder layout — a builder template of
//! kind `maintenance` — designed in the builder's own editor, with a canvas
//! that is the bare full-screen page (`canvas/{id}/`). Eight premade designs
//! ship with the tool (`vuuut_core::maintenance::PREMADE`); using one copies
//! it into a template of the site's own.
//!
//! Who still sees the site: signed-in staff (through `pass/`, which the
//! closed page calls — the admin cookie never reaches the site's paths),
//! anyone with the preview link, listed IP addresses, and listed addresses.
//!
//! Rules: `vuuut_core::maintenance`. The gate and the page:
//! `vuuut_front::maintenance`. Administrator only, except `pass/`, which is
//! any staff member.

use super::*;
use axum::http::HeaderValue;
use vuuut_core::maintenance::{self as rules, Frame, Mode, Settings};
use vuuut_db::repos::builder as brepo;

pub(crate) const BASE: &str = "/vuuut/maintenance/";
const EDITOR: &str = "/vuuut/builder/templates/";

async fn guard(state: &AppState, headers: &HeaderMap, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, Role::Administrator).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let (path, anchor) = path.split_once('#').map(|(p, a)| (p, format!("#{a}"))).unwrap_or((path, String::new()));
    let joiner = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{path}{joiner}{encoded}{anchor}")).into_response()
}

fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

fn valid_id(id: &str) -> bool {
    id.len() == 24 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

async fn designs(state: &AppState) -> Vec<brepo::Template> {
    brepo::templates(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|t| t.kind == rules::TEMPLATE_KIND)
        .collect()
}

/// The preview secret, made the first time anything needs it.
async fn ensure_key(state: &AppState) -> String {
    let s = settings(state);
    if !s.preview_key.is_empty() {
        return s.preview_key;
    }
    let key = rules::new_key();
    if let Err(e) = state.settings.set(&state.db, rules::KEY_PREVIEW_KEY, &serde_json::json!(key)).await {
        tracing::error!("maintenance: saving the preview key failed: {}", e.message());
    }
    key
}

fn preview_link(state: &AppState, key: &str) -> String {
    format!("{}/?{}={key}", state.site_url().trim_end_matches('/'), rules::PARAM)
}

fn shot(src: &str, label: &str) -> String {
    format!(
        r#"<div class="mx-shot" data-mx-shot><iframe src="{src}" title="{label}" loading="lazy" tabindex="-1" aria-hidden="true" scrolling="no"></iframe></div>"#,
        src = esc(src),
        label = esc(label),
    )
}

fn mode_chip(mode: Mode) -> &'static str {
    match mode {
        Mode::Off => r#"<span class="chip mx-chip-open">Site open</span>"#,
        Mode::ComingSoon => r#"<span class="chip scheduled">Coming soon</span>"#,
        Mode::Maintenance => r#"<span class="chip mx-chip-warn">Maintenance</span>"#,
    }
}

fn when(ends: &str) -> String {
    chrono::NaiveDateTime::parse_from_str(ends, "%Y-%m-%dT%H:%M")
        .map(|d| d.format("%-d %B %Y, %H:%M UTC").to_string())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// the page
// ---------------------------------------------------------------------------

pub(crate) async fn maintenance_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = settings(&state);
    let now = chrono::Utc::now();
    let mode = s.effective(now);
    let list = designs(&state).await;
    let current = list.iter().find(|t| t.id == s.design);
    let key = if s.preview_key.is_empty() { String::new() } else { s.preview_key.clone() };

    // --- status
    let seg = |m: Mode, icon: &str, hint: &str| {
        format!(
            r#"<button class="mx-seg{on}" type="submit" name="mode" value="{k}" aria-pressed="{pressed}"><span class="mx-seg-ic">{ic}</span><span><b>{l}</b><small>{hint}</small></span></button>"#,
            on = if s.mode == m { " on" } else { "" },
            pressed = s.mode == m,
            k = m.key(),
            ic = svg(icon),
            l = m.label(),
        )
    };
    let status_line = match mode {
        Mode::Off if s.expired(now) => format!("The site reopened by itself at {}.", when(&s.ends_at)),
        Mode::Off => "Everyone sees the site.".to_string(),
        Mode::ComingSoon => "Visitors see your coming-soon page (200, not indexed). You see the site because you are signed in.".to_string(),
        Mode::Maintenance => format!("Visitors see your maintenance page (503, search engines retry in {}). You see the site because you are signed in.", countable(s.retry_hours as i64, "hour")),
    };
    let ends_line = if s.ends_at.is_empty() {
        String::new()
    } else {
        format!(
            r#"<p class="mx-ends">{clock} Ends {w}{auto}</p>"#,
            clock = svg("calendar"),
            w = esc(&when(&s.ends_at)),
            auto = if s.auto_off {
                " — the site reopens by itself"
            } else {
                " — countdowns only; the site stays closed until you turn it off"
            },
        )
    };
    let design_name = current.map(|t| t.name.clone());
    let hero_preview = match current {
        Some(t) => shot(&format!("{BASE}designs/{}/preview/", t.id), &t.name),
        None => shot(
            &format!("{BASE}premade/{}/preview/", if s.mode == Mode::Maintenance { "greenhouse" } else { "aurora" }),
            "Default design",
        ),
    };
    let hero_actions = match current {
        Some(t) => format!(
            r#"<a class="btn" href="{EDITOR}{id}/edit/">{edit} Edit in page builder</a><a class="btn tonal" href="{BASE}designs/{id}/preview/" target="_blank" rel="noopener">{eye} Preview</a>"#,
            id = esc(&t.id),
            edit = svg("edit"),
            eye = svg("eye"),
        ),
        None => format!(r##"<a class="btn" href="#mx-premade">{} Choose a design</a>"##, svg("layout")),
    };
    let link_row = if key.is_empty() {
        format!(
            r#"<form method="post" action="{BASE}key/" class="mx-link"><span class="muted">Share the closed site with someone who is not signed in.</span><button class="btn text small" type="submit">{} Make a preview link</button></form>"#,
            svg("link")
        )
    } else {
        let link = preview_link(&state, &key);
        format!(
            r#"<div class="mx-link"><label class="field fixed" style="margin:0;flex:1"><input readonly value="{l}" data-mx-link><span>Preview link — opens the real site for a week</span></label><button class="btn tonal small" type="button" data-mx-copy>{copy} Copy</button><form method="post" action="{BASE}key/" data-confirm="Make a new link?|The old link, and every pass it gave out, stops working."><button class="btn text small" type="submit" title="New link">{refresh}</button></form></div>"#,
            l = esc(&link),
            copy = svg("copy"),
            refresh = svg("repeat"),
        )
    };
    let hero = format!(
        r#"<section class="card mx-hero mx-{mk} rise" style="--i:1">
<div class="mx-hero-main">
<div class="mx-state"><span class="mx-dot"></span><div><p class="mx-eyebrow">Right now</p><h2>{state_title}</h2></div>{chip}</div>
<p class="mx-status">{status_line}</p>{ends_line}
<form method="post" action="{BASE}mode/" class="mx-segs" aria-label="Mode">{off}{soon}{maint}</form>
<div class="mx-hero-design"><span class="muted">Design</span><b>{dname}</b></div>
<div class="mx-hero-actions">{hero_actions}</div>
{link_row}
</div>
<div class="mx-hero-shot"><div class="mx-browser"><span></span><span></span><span></span><em>{site}</em></div>{hero_preview}</div>
</section>"#,
        mk = mode.key(),
        state_title = match mode {
            Mode::Off => "The site is open",
            Mode::ComingSoon => "Coming soon is on",
            Mode::Maintenance => "Maintenance is on",
        },
        chip = mode_chip(mode),
        off = seg(Mode::Off, "globe", "Site is public"),
        soon = seg(Mode::ComingSoon, "flag", "Launch page · 200"),
        maint = seg(Mode::Maintenance, "lock", "Back soon · 503"),
        dname = esc(&design_name.unwrap_or_else(|| format!(
            "None chosen — visitors get “{}”",
            if s.mode == Mode::Maintenance { "Greenhouse" } else { "Aurora" }
        ))),
        site = esc(state.site_url().trim_start_matches("https://").trim_start_matches("http://")),
    );

    // --- the site's own designs
    let mine: String = list
        .iter()
        .map(|t| {
            let in_use = t.id == s.design;
            format!(
                r#"<article class="mx-card{cls}">
<a class="mx-card-shot" href="{EDITOR}{id}/edit/" title="Edit {name}">{shot}{badge}</a>
<div class="mx-card-body"><div><b>{name}</b><small class="muted">Edited {edited}</small></div>
<div class="mx-card-actions">{use_btn}<a class="btn tonal small" href="{EDITOR}{id}/edit/">{edit} Edit</a>
<a class="icon-btn" href="{BASE}designs/{id}/preview/" target="_blank" rel="noopener" title="Preview">{eye}</a>
<form method="post" action="{BASE}designs/{id}/duplicate/"><button class="icon-btn" type="submit" title="Duplicate">{copy}</button></form>
<form method="post" action="{BASE}designs/{id}/delete/" data-confirm="Delete “{name}”?|{warn}"><button class="icon-btn" type="submit" title="Delete">{del}</button></form></div></div></article>"#,
                cls = if in_use { " in-use" } else { "" },
                id = esc(&t.id),
                name = esc(&t.name),
                shot = shot(&format!("{BASE}designs/{}/preview/", t.id), &t.name),
                badge = if in_use { format!(r#"<span class="mx-badge">{} In use</span>"#, svg("check")) } else { String::new() },
                edited = esc(t.updated_at.get(..10).unwrap_or(&t.updated_at)),
                use_btn = if in_use { String::new() } else { format!(r#"<form method="post" action="{BASE}designs/{}/choose/"><button class="btn small" type="submit">Use</button></form>"#, esc(&t.id)) },
                edit = svg("edit"),
                eye = svg("eye"),
                copy = svg("copy"),
                del = svg("delete"),
                warn = if in_use { "It is the design in use; visitors get the default one until you choose another." } else { "It cannot be brought back." },
            )
        })
        .collect();
    let mine_section = if list.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="section">Your designs</div><div class="mx-grid rise" style="--i:2">{mine}</div>"#)
    };

    // --- premade
    let premade: String = rules::PREMADE
        .iter()
        .map(|p| {
            format!(
                r#"<article class="mx-card" data-mx-for="{for_}">
<a class="mx-card-shot" href="{BASE}premade/{key}/preview/" target="_blank" rel="noopener" title="Preview {name}" style="--mx-a:{a};--mx-b:{b};--mx-c:{c}">{shot}<span class="mx-badge mx-badge-soft">{made}</span></a>
<div class="mx-card-body"><div><b>{name}</b><small class="muted">{blurb}</small></div>
<form method="post" action="{BASE}premade/{key}/use/" class="mx-card-actions"><button class="btn small" type="submit">Use this design</button><button class="btn tonal small" type="submit" name="edit" value="1">{edit} Customise</button>
<a class="icon-btn" href="{BASE}premade/{key}/preview/" target="_blank" rel="noopener" title="Preview">{eye}</a></form></div></article>"#,
                for_ = p.made_for.key(),
                key = p.key,
                name = esc(p.name),
                blurb = esc(p.blurb),
                a = p.swatch[0],
                b = p.swatch[1],
                c = p.swatch[2],
                shot = shot(&format!("{BASE}premade/{}/preview/", p.key), p.name),
                made = p.made_for.label(),
                edit = svg("edit"),
                eye = svg("eye"),
            )
        })
        .collect();

    // --- settings
    let my_ip = vuuut_api::brute::client_ip_for(&state, &headers, None);
    let frame_opt = |f: Frame, l: &str| {
        format!(r#"<option value="{}"{}>{l}</option>"#, f.key(), if s.frame == f { " selected" } else { "" })
    };
    let switch = |name: &str, on: bool| {
        format!(
            r#"<label class="switch"><input type="checkbox" name="{name}" value="1"{c}><span class="track"><span class="thumb"></span></span></label>"#,
            c = if on { " checked" } else { "" }
        )
    };
    let form = format!(
        r#"<form id="mx-settings" method="post" action="{BASE}" class="mx-settings">
<div class="section" id="schedule">Schedule</div>
<div class="card padded rise" style="--i:4">
<div class="mx-when">
<label class="field fixed"><input type="datetime-local" name="ends_at_local" value="{ends}" data-mx-utc="{ends}"><span>Ends at <span data-mx-zone>(UTC)</span></span></label>
<input type="hidden" name="tz_offset" value="" data-mx-offset>
<div class="mx-quick"><button class="btn text small" type="button" data-mx-add="60">+1 hour</button><button class="btn text small" type="button" data-mx-add="1440">+1 day</button><button class="btn text small" type="button" data-mx-add="10080">+1 week</button><button class="btn text small" type="button" data-mx-clear>Clear</button></div>
</div>
<p class="muted mx-hint" data-mx-utc-hint>{utc_hint}</p>
<div class="mx-row"><span class="ic tint-green">{power}</span><div><b>Reopen the site at the end time</b><span class="muted">Off: the end time only drives the countdowns.</span></div>{auto}</div>
</div>

<div class="section" id="access">Who still sees the site</div>
<div class="card padded rise" style="--i:5">
<p class="muted mx-hint" style="margin-top:0">Signed-in staff always do, and so does anyone who opened the preview link above.</p>
<div class="mx-two">
<label class="field"><textarea name="allow_paths" rows="4" placeholder=" " maxlength="4000">{paths}</textarea><span>Addresses that stay open, one per line</span></label>
<div><label class="field"><textarea name="allow_ips" rows="4" placeholder=" " maxlength="2000">{ips}</textarea><span>IP addresses that see the site</span></label>
<p class="muted mx-hint">Yours: <code>{my_ip}</code> <button class="btn text small" type="button" data-mx-add-ip="{my_ip}">Add mine</button></p></div>
</div>
<p class="muted mx-hint"><code>/contact/</code> keeps one page open; <code>/legal/*</code> everything under it. The admin, sign-in, feeds, sitemaps and <code>robots.txt</code> are always open.</p>
</div>

<div class="section" id="display">Display</div>
<div class="card padded rise" style="--i:6">
<div class="mx-three">
<label class="field fixed"><select name="frame">{full}{theme}</select><span>Show the page</span>{caret}</label>
<label class="field"><input name="title" value="{title}" placeholder=" " maxlength="120"><span>Browser tab title (blank: “{default_title}”)</span></label>
<label class="field"><input name="retry_hours" type="number" min="1" max="168" value="{retry}" placeholder=" "><span>Maintenance: search engines retry after (hours)</span></label>
</div>
</div>
<div class="mx-save"><button class="btn" type="submit">{check} Save settings</button></div>
</form>"#,
        ends = esc(&s.ends_at),
        utc_hint = if s.ends_at.is_empty() {
            "Countdowns in your design count to this time.".to_string()
        } else {
            format!("Stored as {}. Countdowns in your design count to it.", esc(&when(&s.ends_at)))
        },
        power = svg("bolt"),
        auto = switch("auto_off", s.auto_off),
        paths = esc(&s.allow_paths.join("\n")),
        ips = esc(&s.allow_ips.join("\n")),
        my_ip = esc(&my_ip),
        full = frame_opt(Frame::Full, "Full screen — the design alone"),
        theme = frame_opt(Frame::Theme, "Inside the theme, with its header and footer"),
        caret = SELECT_CARET,
        title = esc(&s.title),
        default_title = esc(&format!("{} — coming soon", state.settings.get_str("title").unwrap_or_default())),
        retry = s.retry_hours,
        check = svg("check"),
    );

    let body = format!(
        r#"{head}{banner}{hero}{mine_section}
<div class="section mx-premade-head" id="mx-premade"><span>Premade designs</span><div class="mx-filter" role="tablist"><button type="button" class="on" data-mx-filter="all">All</button><button type="button" data-mx-filter="coming_soon">Coming soon</button><button type="button" data-mx-filter="maintenance">Maintenance</button></div></div>
<p class="muted mx-hint rise" style="--i:3">Each one is a page-builder layout: using it makes your own copy, which you can change freely in the editor.</p>
<div class="mx-grid rise" style="--i:3">{premade}</div>
{form}
<script src="{ASSETS}/maintenance.js?v={js}" defer></script>"#,
        head = crate::tools::tool_head("maintenance", None, ""),
        banner = flash_banner(&q),
        js = crate::asset_hash(include_str!("../assets/maintenance.js")),
    );
    page_for_role(
        actor.role,
        "Maintenance & Coming soon",
        "maintenance",
        Some(&actor.user),
        &format!(r#"<div class="mx">{body}</div>"#),
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// writes
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct ModeForm {
    mode: String,
}

pub(crate) async fn maintenance_mode(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<ModeForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let mode = Mode::from_key(&f.mode);
    if mode != Mode::Off {
        ensure_key(&state).await;
    }
    let mut writes = vec![(rules::KEY_MODE.to_string(), serde_json::json!(mode.key()))];
    // Turning a mode on again after it ended by itself would end at once:
    // the old end time goes.
    let s = settings(&state);
    if mode != Mode::Off && s.auto_off && s.ends().is_some_and(|e| e <= chrono::Utc::now()) {
        writes.push((rules::KEY_ENDS_AT.to_string(), serde_json::json!("")));
    }
    if let Err(e) = state
        .settings
        .set_many(&state.db, &writes.iter().map(|(k, v)| (k.as_str(), v.clone())).collect::<Vec<_>>())
        .await
    {
        tracing::error!("maintenance: saving the mode failed: {}", e.message());
        return flash_to(BASE, "error", "Saving failed — check the logs.");
    }
    vuuut_db::content::touch();
    let msg = match mode {
        Mode::Off => "The site is open again.",
        Mode::ComingSoon => "Coming soon is on. Visitors now see your coming-soon page.",
        Mode::Maintenance => "Maintenance is on. Visitors now see your maintenance page.",
    };
    crate::tools::tool_saved(&state, BASE, msg)
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct SettingsForm {
    ends_at_local: String,
    tz_offset: String,
    auto_off: Option<String>,
    allow_paths: String,
    allow_ips: String,
    frame: String,
    title: String,
    retry_hours: String,
}

/// The end time typed in the browser's own zone, as UTC. `tz_offset` is
/// `Date.getTimezoneOffset()` (minutes to add to local time to get UTC);
/// without a script it is empty and the time is taken as UTC.
fn to_utc(local: &str, offset: &str) -> Result<String, ()> {
    if local.trim().is_empty() {
        return Ok(String::new());
    }
    let t = rules::clean_time(local).ok_or(())?;
    let d = chrono::NaiveDateTime::parse_from_str(&t, "%Y-%m-%dT%H:%M").map_err(|_| ())?;
    let mins: i64 = offset.trim().parse().ok().filter(|m: &i64| m.abs() <= 16 * 60).unwrap_or(0);
    Ok((d + chrono::Duration::minutes(mins)).format("%Y-%m-%dT%H:%M").to_string())
}

pub(crate) async fn maintenance_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<SettingsForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let Ok(ends_at) = to_utc(&f.ends_at_local, &f.tz_offset) else {
        return flash_to(&format!("{BASE}#schedule"), "error", "That end time is not a date and time.");
    };
    let bad_paths: Vec<&str> =
        f.allow_paths.lines().map(str::trim).filter(|l| !l.is_empty() && rules::clean_path(l).is_none()).collect();
    if let Some(bad) = bad_paths.first() {
        return flash_to(
            &format!("{BASE}#access"),
            "error",
            &format!("“{bad}” is not an address on this site. Start each with / — for example /contact/ or /legal/*."),
        );
    }
    let bad_ips: Vec<&str> = f
        .allow_ips
        .split(['\n', ','])
        .map(str::trim)
        .filter(|l| !l.is_empty() && rules::clean_ip(l).is_none())
        .collect();
    if let Some(bad) = bad_ips.first() {
        return flash_to(&format!("{BASE}#access"), "error", &format!("“{bad}” is not an IP address."));
    }
    // Read back through the rules, so what is stored is what is used.
    let auto = if f.auto_off.is_some() { "true" } else { "false" };
    let read = Settings::read(|k| match k {
        k if k == rules::KEY_ALLOW_PATHS => Some(f.allow_paths.clone()),
        k if k == rules::KEY_ALLOW_IPS => Some(f.allow_ips.clone()),
        k if k == rules::KEY_FRAME => Some(f.frame.clone()),
        k if k == rules::KEY_TITLE => Some(f.title.trim().to_string()),
        k if k == rules::KEY_RETRY_HOURS => Some(f.retry_hours.clone()),
        _ => None,
    });
    let writes = [
        (rules::KEY_ENDS_AT, serde_json::json!(ends_at)),
        (rules::KEY_AUTO_OFF, serde_json::json!(auto == "true")),
        (rules::KEY_ALLOW_PATHS, serde_json::json!(read.allow_paths.join("\n"))),
        (rules::KEY_ALLOW_IPS, serde_json::json!(read.allow_ips.join("\n"))),
        (rules::KEY_FRAME, serde_json::json!(read.frame.key())),
        (rules::KEY_TITLE, serde_json::json!(read.title)),
        (rules::KEY_RETRY_HOURS, serde_json::json!(read.retry_hours.to_string())),
    ];
    if let Err(e) = state.settings.set_many(&state.db, &writes).await {
        tracing::error!("maintenance: saving settings failed: {}", e.message());
        return flash_to(BASE, "error", "Saving failed — check the logs.");
    }
    // The countdowns of every design follow the end time.
    if !ends_at.is_empty() {
        sync_countdowns(&state, &ends_at).await;
    }
    let s = settings(&state);
    if s.expired(chrono::Utc::now()) {
        return flash_to(
            BASE,
            "ok",
            "Saved. The end time has passed, so the site is open — set a later time to close it again.",
        );
    }
    crate::tools::tool_saved(&state, BASE, "Settings saved.")
}

/// Point the countdowns of every maintenance design at `ends_at` and draw
/// them again.
async fn sync_countdowns(state: &AppState, ends_at: &str) {
    let templates = brepo::templates_map(&state.db).await;
    for t in designs(state).await {
        let Ok(mut layout) = serde_json::from_str::<serde_json::Value>(&t.data) else { continue };
        if rules::set_countdowns(&mut layout, ends_at) == 0 {
            continue;
        }
        let html = crate::builder::draw(state, &layout, &t.id, &templates);
        if let Err(e) =
            brepo::update_template(&state.db, &t.id, &t.name, &layout.to_string(), &t.options, &html, t.active).await
        {
            tracing::error!("maintenance: countdown update failed: {}", e.message());
        }
    }
}

pub(crate) async fn maintenance_key(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let had = !settings(&state).preview_key.is_empty();
    if let Err(e) = state.settings.set(&state.db, rules::KEY_PREVIEW_KEY, &serde_json::json!(rules::new_key())).await {
        tracing::error!("maintenance: saving the preview key failed: {}", e.message());
        return flash_to(BASE, "error", "Saving failed — check the logs.");
    }
    flash_to(
        BASE,
        "ok",
        if had {
            "New preview link made. The old one no longer works."
        } else {
            "Preview link made. Anyone who opens it sees the site for a week."
        },
    )
}

/// A new template from a premade design. With `edit`, straight into the
/// editor.
pub(crate) async fn premade_use(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(p) = rules::premade(&key) else {
        return flash_to(BASE, "error", "That design does not exist.");
    };
    let Ok(raw) = serde_json::from_str::<serde_json::Value>(p.json) else {
        return flash_to(BASE, "error", "That design could not be read.");
    };
    let Ok(mut layout) = vuuut_core::builder::normalise(&raw) else {
        return flash_to(BASE, "error", "That design could not be read.");
    };
    let s = settings(&state);
    if !s.ends_at.is_empty() {
        rules::set_countdowns(&mut layout, &s.ends_at);
    }
    let taken: Vec<String> = designs(&state).await.into_iter().map(|t| t.name).collect();
    let mut name = p.name.to_string();
    let mut n = 2;
    while taken.contains(&name) {
        name = format!("{} {n}", p.name);
        n += 1;
    }
    let id = match brepo::create_template_full(
        &state.db,
        &name,
        rules::TEMPLATE_KIND,
        &layout.to_string(),
        "{}",
        "",
        false,
        &actor.user.id,
    )
    .await
    {
        Ok(id) => id,
        Err(e) => {
            tracing::error!("maintenance: creating a design failed: {}", e.message());
            return flash_to(BASE, "error", "Creating the design failed — check the logs.");
        }
    };
    let templates = brepo::templates_map(&state.db).await;
    let html = crate::builder::draw(&state, &layout, &id, &templates);
    let _ = brepo::set_template_html(&state.db, &id, &html).await;
    if let Err(e) = state.settings.set(&state.db, rules::KEY_DESIGN, &serde_json::json!(id)).await {
        tracing::error!("maintenance: choosing the design failed: {}", e.message());
    }
    vuuut_db::content::touch();
    if form.get("edit").is_some() {
        return Redirect::to(&format!("{EDITOR}{id}/edit/")).into_response();
    }
    let msg = match s.mode {
        Mode::Off => format!("“{name}” is ready and chosen. Turn a mode on above when you want visitors to see it."),
        _ => format!("“{name}” is ready, and visitors see it now."),
    };
    flash_to(BASE, "ok", &msg)
}

async fn design_or_back(state: &AppState, id: &str) -> Result<brepo::Template, Response> {
    if !valid_id(id) {
        return Err(flash_to(BASE, "error", "That design does not exist."));
    }
    match brepo::template(&state.db, id).await.ok().flatten() {
        Some(t) if t.kind == rules::TEMPLATE_KIND => Ok(t),
        _ => Err(flash_to(BASE, "error", "That design does not exist.")),
    }
}

pub(crate) async fn design_choose(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let t = match design_or_back(&state, &id).await {
        Ok(t) => t,
        Err(r) => return r,
    };
    if let Err(e) = state.settings.set(&state.db, rules::KEY_DESIGN, &serde_json::json!(t.id)).await {
        tracing::error!("maintenance: choosing the design failed: {}", e.message());
        return flash_to(BASE, "error", "Saving failed — check the logs.");
    }
    vuuut_db::content::touch();
    flash_to(BASE, "ok", &format!("“{}” is the design now.", t.name))
}

pub(crate) async fn design_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let t = match design_or_back(&state, &id).await {
        Ok(t) => t,
        Err(r) => return r,
    };
    let name: String = format!("{} copy", t.name).chars().take(120).collect();
    match brepo::create_template_full(
        &state.db,
        &name,
        rules::TEMPLATE_KIND,
        &t.data,
        &t.options,
        "",
        false,
        &actor.user.id,
    )
    .await
    {
        Ok(new_id) => {
            let templates = brepo::templates_map(&state.db).await;
            let layout: serde_json::Value =
                serde_json::from_str(&t.data).unwrap_or_else(|_| vuuut_core::builder::blank());
            let html = crate::builder::draw(&state, &layout, &new_id, &templates);
            let _ = brepo::set_template_html(&state.db, &new_id, &html).await;
            flash_to(BASE, "ok", &format!("Made “{name}”."))
        }
        Err(e) => {
            tracing::error!("maintenance: duplicating failed: {}", e.message());
            flash_to(BASE, "error", "Duplicating failed — check the logs.")
        }
    }
}

pub(crate) async fn design_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    delete_design(&state, &id).await
}

/// Delete a design; if it was the one in use, none is. Also what the Page
/// Builder's template delete calls for this kind.
pub(crate) async fn delete_design(state: &AppState, id: &str) -> Response {
    let t = match design_or_back(state, id).await {
        Ok(t) => t,
        Err(r) => return r,
    };
    if settings(state).design == t.id {
        if let Err(e) = state.settings.set(&state.db, rules::KEY_DESIGN, &serde_json::json!("")).await {
            tracing::error!("maintenance: clearing the design failed: {}", e.message());
        }
    }
    match brepo::delete_template(&state.db, &t.id).await {
        Ok(_) => {
            vuuut_db::content::touch();
            flash_to(BASE, "ok", &format!("Deleted “{}”.", t.name))
        }
        Err(e) => {
            tracing::error!("maintenance: deleting failed: {}", e.message());
            flash_to(BASE, "error", "Deleting failed — check the logs.")
        }
    }
}

// ---------------------------------------------------------------------------
// previews, the editor canvas and the staff pass
// ---------------------------------------------------------------------------

fn no_store(mut r: Response) -> Response {
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r.headers_mut().insert("x-robots-tag", HeaderValue::from_static("noindex"));
    r
}

pub(crate) async fn design_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, false).await {
        return r;
    }
    let s = settings(&state);
    if !valid_id(&id) {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    }
    let Some(body) = vuuut_front::maintenance::page_html(&state, &s, &id, "/", &headers, false).await else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    no_store(vuuut_front::maintenance::respond(&state, &s, body, "/", &headers).await)
}

pub(crate) async fn premade_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, false).await {
        return r;
    }
    let Some(p) = rules::premade(&key) else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    let mut layout: serde_json::Value = serde_json::from_str(p.json).unwrap_or(serde_json::Value::Null);
    let s = settings(&state);
    // A countdown that is running: the end time set here, else three days.
    let until = if s.ends().is_some_and(|e| e > chrono::Utc::now()) {
        s.ends_at.clone()
    } else {
        (chrono::Utc::now() + chrono::Duration::days(3) + chrono::Duration::hours(7))
            .format("%Y-%m-%dT%H:%M")
            .to_string()
    };
    rules::set_countdowns(&mut layout, &until);
    let body = format!(
        "{}{}",
        vuuut_front::builder_site::asset_tags(),
        vuuut_front::maintenance::draw(&state, &layout, &format!("pm{}", p.key))
    );
    let body = vuuut_front::builder_site::expand(&state, &body, None, None, &serde_json::Value::Null, "/").await;
    no_store(
        vuuut_front::maintenance::document(&state, &Settings { frame: Frame::Full, ..s }, &body).await.into_response(),
    )
}

/// The editor's canvas: the bare page, with an empty root the editor draws
/// into.
pub(crate) async fn design_canvas(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, false).await {
        return r;
    }
    if !valid_id(&id) {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    }
    let bs = vuuut_core::builder::Settings::read(|k| state.settings.get_str(k));
    let body = format!(
        r#"{}<div class="vb-page vb-editing" data-vb-canvas style="{}"></div>"#,
        vuuut_front::builder_site::asset_tags(),
        esc(&bs.css_vars())
    );
    let s = Settings { frame: Frame::Full, ..settings(&state) };
    no_store(vuuut_front::maintenance::document(&state, &s, &body).await.into_response())
}

/// Called by the closed page: a signed-in staff member gets the pass cookie
/// (204), anyone else nothing.
pub(crate) async fn maintenance_pass(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if require_role(&state, &headers, Role::Contributor).await.is_err() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let s = settings(&state);
    if s.effective(chrono::Utc::now()) == Mode::Off {
        return StatusCode::NO_CONTENT.into_response();
    }
    let key = ensure_key(&state).await;
    let mut r = StatusCode::NO_CONTENT.into_response();
    if let Ok(v) = HeaderValue::from_str(&vuuut_front::maintenance::pass_cookie(&state, &key)) {
        r.headers_mut().insert(header::SET_COOKIE, v);
    }
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

/// The Tools hub card's state.
pub(crate) fn hub_state(state: &AppState) -> (bool, String) {
    let s = settings(state);
    match s.effective(chrono::Utc::now()) {
        Mode::Off => (false, "Site open".into()),
        m => (true, format!("{} on", m.label())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_end_time_becomes_utc() {
        // Dhaka is UTC+6: getTimezoneOffset() is -360.
        assert_eq!(to_utc("2026-12-05T20:00", "-360").unwrap(), "2026-12-05T14:00");
        // New York in winter, UTC−5: +300.
        assert_eq!(to_utc("2026-12-05T09:00", "300").unwrap(), "2026-12-05T14:00");
        assert_eq!(to_utc("2026-12-05T14:00", "").unwrap(), "2026-12-05T14:00", "no script: taken as UTC");
        assert_eq!(to_utc("", "60").unwrap(), "");
        assert!(to_utc("tomorrow", "0").is_err());
        assert_eq!(to_utc("2026-12-05T14:00", "99999").unwrap(), "2026-12-05T14:00", "a silly offset is ignored");
    }
}
