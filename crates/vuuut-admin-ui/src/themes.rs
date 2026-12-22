//! Settings -> Themes: the gallery, uploads, the file editor, activation and deletion.

use super::*;

// ---------------------------------------------------------------------------
// themes
// ---------------------------------------------------------------------------

/// Redirect back to the themes list carrying a one-shot banner.
pub(crate) fn themes_flash(kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    Redirect::to(&format!("/vuuut/themes/?{encoded}")).into_response()
}

/// VScan's verdict on a theme, as a collapsible summary for its row.
///
/// Empty for a theme with nothing wrong, which is the common case and should
/// not cost a line. Fatal findings are named first and separately: they are
/// the ones that stop the theme being activated at all.
pub(crate) fn theme_validation_summary(theme_dir: &std::path::Path) -> String {
    let report = vuuut_render::vscan::scan_cached(theme_dir);
    if report.findings.is_empty() {
        return String::new();
    }
    let count = |n: usize, one: &str, many: &str| match n {
        0 => String::new(),
        1 => format!("1 {one}"),
        n => format!("{n} {many}"),
    };
    let parts: Vec<String> = [
        count(report.errors().count(), "error", "errors"),
        count(report.warnings().count(), "warning", "warnings"),
        count(report.recommendations().count(), "recommendation", "recommendations"),
    ]
    .into_iter()
    .filter(|p| !p.is_empty())
    .collect();

    let mut rows = String::new();
    for finding in &report.findings {
        rows.push_str(&format!(
            r#"<li><code>{code}</code> <strong>{rule}</strong>{fatal}<br><span class="muted">{details}</span>{where_}</li>"#,
            code = esc(finding.code),
            rule = esc(&finding.rule),
            fatal = if finding.fatal { r#" <span class="chip draft">blocks activation</span>"# } else { "" },
            details = esc(&finding.details),
            where_ = if finding.failures.is_empty() {
                String::new()
            } else {
                // Enough to find it, not so many that the row becomes a log.
                let shown: Vec<String> = finding.failures.iter().take(5).map(|f| esc(f)).collect();
                let more = finding.failures.len().saturating_sub(shown.len());
                format!(
                    r#"<br><span class="muted"><code>{}</code>{}</span>"#,
                    shown.join("</code>, <code>"),
                    if more > 0 { format!(" and {more} more") } else { String::new() },
                )
            },
        ));
    }
    format!(
        r#"<details class="detail" style="margin-top:4px"><summary>Theme validation · {summary}</summary>
<ul style="margin:8px 0 0;padding-left:18px;line-height:1.6">{rows}</ul></details>"#,
        summary = esc(&parts.join(", ")),
        rows = rows,
    )
}

pub(crate) async fn themes_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let banner = match (q.get("ok"), q.get("error")) {
        (Some(m), _) => {
            format!(r#"<div class="banner ok rise" style="--i:1">{check}{}</div>"#, esc(m), check = svg("check"))
        }
        (_, Some(m)) => {
            format!(r#"<div class="banner error rise" style="--i:1">{warn}{}</div>"#, esc(m), warn = svg("flag"))
        }
        _ => String::new(),
    };

    let installed = vuuut_api::themes::list(&state);
    let gallery = crate::theme_catalog::browser(&installed);

    let themes_dir = state.config.themes_dir();
    let active = installed.iter().find(|t| t.active);
    let mut others: Vec<_> = installed.iter().filter(|t| !t.active).collect();
    others.sort_by_key(|t| display_name(&t.name).to_lowercase());
    let cards: String = others.iter().map(|t| installed_card(t, &themes_dir)).collect();
    // Two rows, then a button for the rest: a site with many themes should
    // not have to scroll past all of them to reach the theme browser.
    const FIRST: usize = 8;
    let more = if others.len() > FIRST {
        format!(
            r#"<label class="btn tonal thm-more"><input type="checkbox" id="thm-all" class="sr-only"><span class="when-few">Show all {n}</span><span class="when-all">Show fewer</span></label>"#,
            n = others.len(),
        )
    } else {
        String::new()
    };
    let library = if others.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="thm-head rise" style="--i:3"><div><div class="section big">Installed</div><p class="muted">{n} more {word} ready to switch to. Your content stays as it is.</p></div>{search}</div>
<div class="thm-grid rise" style="--i:3" id="thm-grid">{cards}</div>
<p class="thm-none" id="thm-none" hidden>No installed theme matches that.</p>
{more}"#,
            n = others.len(),
            word = if others.len() == 1 { "theme" } else { "themes" },
            search = if others.len() > 4 {
                format!(
                    r#"<div class="search">{}<input type="search" id="thm-search" placeholder="Search installed themes" aria-label="Search installed themes"></div>"#,
                    svg("search")
                )
            } else {
                String::new()
            },
        )
    };

    page_for_role(
        actor_role,
        "Themes",
        "themes",
        Some(&user),
        &format!(
            r#"<header class="page-head rise"><div><h1>Themes</h1><p class="sub">Design of the public site</p></div></header>
{banner}
<div class="thm-top">{active}
<form method="post" action="/vuuut/themes/upload/" enctype="multipart/form-data" class="card thm-install rise" style="--i:2" id="thm-install">
<label class="thm-drop"><input type="file" name="file" accept=".zip,application/zip" required class="sr-only">
<span class="thm-up" aria-hidden="true">{up}</span>
<b data-thm-file>Install a theme</b>
<span class="muted" data-thm-hint>Drop a theme .zip here, or click to choose one</span></label>
<button class="btn" type="submit">{up} Upload theme</button>
<p class="muted">Ghost themes work too. A theme that is already installed is replaced by the new copy.</p>
</form></div>
{library}
{gallery}
{preview_dialog}
<script>{js}</script>"#,
            active = active.map(|t| active_card(t, &themes_dir, &state.site_url())).unwrap_or_default(),
            up = svg("upload"),
            preview_dialog = theme_preview_dialog(),
            js = THEMES_PAGE_JS,
        ),
        true,
    )
    .into_response()
}

/// The name a theme goes by: ours from the catalogue, Ghost's from its list,
/// and any other its folder's name, written as a name: `city-guide` is
/// "City Guide".
fn display_name(folder: &str) -> String {
    crate::theme_catalog::theme(folder)
        .map(|t| t.name)
        .or_else(|| vuuut_api::themes::OFFICIAL_THEMES.iter().find(|t| t.slug == folder).map(|t| t.name))
        .map_or_else(|| crate::demos::title_case(folder), str::to_string)
}

/// The screenshot a theme carries: where ours keep theirs, then the one its
/// `package.json` names, which is where Ghost themes put it. The named path
/// comes from an uploaded zip, so it may only be a picture inside the theme.
fn local_screenshot(dir: &std::path::Path) -> Option<std::path::PathBuf> {
    let named = std::fs::read_to_string(dir.join("package.json"))
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|pkg| pkg["screenshots"]["desktop"].as_str().map(str::to_string));
    [format!("{}/desktop.webp", crate::theme_catalog::SHOTS_DIR)]
        .into_iter()
        .chain(named)
        .filter(|rel| {
            std::path::Path::new(rel).components().all(|c| matches!(c, std::path::Component::Normal(_)))
                && screenshot_type(std::path::Path::new(rel)).is_some()
        })
        .map(|rel| dir.join(rel))
        .find(|path| path.is_file())
}

fn screenshot_type(path: &std::path::Path) -> Option<&'static str> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "webp" => Some("image/webp"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

/// `GET /vuuut/themes/{name}/screenshot/`: an installed theme's own picture.
pub(crate) async fn theme_screenshot(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    // Looked up among the installed themes rather than joined onto the
    // folder, so the name in the address cannot lead anywhere else.
    let themes = vuuut_render::list_themes(&state.config.themes_dir());
    let Some(path) = themes.into_iter().find(|(n, _)| *n == name).and_then(|(_, dir)| local_screenshot(&dir)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let kind = screenshot_type(&path).unwrap_or("application/octet-stream");
    match tokio::fs::read(&path).await {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, kind),
                (header::CACHE_CONTROL, "private, max-age=3600"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            bytes,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

/// A theme's picture for its card, over its initial, which is what shows
/// when it has none.
fn theme_shot(folder: &str, themes_dir: &std::path::Path) -> String {
    let src = if let Some(path) = local_screenshot(&themes_dir.join(folder)) {
        // The day it was taken is in the address: a new one shows at once.
        let taken = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        let taken = taken.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        Some(format!("/vuuut/themes/{folder}/screenshot/?v={taken}"))
    } else if vuuut_api::themes::OFFICIAL_THEMES.iter().any(|t| t.slug == folder) {
        Some(format!("/vuuut/themes/official/{folder}/thumbnail.png"))
    } else {
        None
    };
    let initial = display_name(folder).chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    format!(
        r#"<span class="thm-shot" aria-hidden="true"><i>{initial}</i>{img}</span>"#,
        initial = esc(&initial),
        img = src
            .map(|src| format!(
                r#"<img src="{}" alt="" loading="lazy" decoding="async" onerror="this.remove()">"#,
                esc(&src)
            ))
            .unwrap_or_default(),
    )
}

/// `v1.2.0 · Digital agency`
fn theme_meta(t: &vuuut_api::themes::InstalledTheme) -> String {
    let kind = crate::theme_catalog::theme(&t.name)
        .map(|c| c.kind)
        .or_else(|| vuuut_api::themes::OFFICIAL_THEMES.iter().find(|o| o.slug == t.name).map(|o| o.category));
    [t.version.as_ref().map(|v| format!("v{v}")), kind.map(str::to_string)]
        .into_iter()
        .flatten()
        .map(|part| esc(&part))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The theme the site is wearing, given the room to say so.
fn active_card(t: &vuuut_api::themes::InstalledTheme, themes_dir: &std::path::Path, site: &str) -> String {
    format!(
        r#"<section class="card thm-active rise" style="--i:1" aria-label="Active theme">{shot}
<div class="thm-info"><span class="chip published">Active</span>
<h2>{name}</h2><p class="muted thm-meta">{meta}</p>{description}{validation}
<div class="thm-acts"><a class="btn" href="/vuuut/customizations/">{brush} Customize</a>
<a class="btn tonal" href="/vuuut/themes/{folder}/edit/">{code} Edit code</a>
<a class="btn text" href="{site}" target="_blank" rel="noopener">{open} View site</a></div></div></section>"#,
        shot = theme_shot(&t.name, themes_dir),
        name = esc(&display_name(&t.name)),
        meta = theme_meta(t),
        description = match t.description.as_deref().filter(|d| !d.is_empty()) {
            Some(d) => format!("<p>{}</p>", esc(d)),
            None => String::new(),
        },
        validation = theme_validation_summary(&themes_dir.join(&t.name)),
        folder = esc(&t.name),
        site = esc(site),
        brush = svg("themes"),
        code = svg("code"),
        open = svg("open"),
    )
}

/// One of the other installed themes.
fn installed_card(t: &vuuut_api::themes::InstalledTheme, themes_dir: &std::path::Path) -> String {
    let name = display_name(&t.name);
    let action = match &t.error {
        // Why, in words on the card: a tooltip is no use on a phone.
        Some(_) => r#"<span class="chip error">Can't be activated</span>"#.to_string(),
        None => format!(
            r#"<form method="post" action="/vuuut/themes/{folder}/activate/"><button class="btn tonal small" type="submit">Activate</button></form>"#,
            folder = esc(&t.name),
        ),
    };
    let description = t.description.as_deref().unwrap_or("");
    format!(
        r#"<article class="card thm-card" data-search="{search}">{shot}
<div class="thm-body"><h3>{name}</h3><p class="muted thm-meta">{meta}</p>
<p class="thm-desc" title="{description}">{description}</p>{validation}
<div class="thm-acts">{action}<a class="icon-btn" href="/vuuut/themes/{folder}/edit/" title="Edit code" aria-label="Edit the code of {name}">{code}</a>
<form method="post" action="/vuuut/themes/{folder}/delete/" data-confirm="Delete theme|The {name} theme will be removed."><button class="icon-btn danger" title="Delete" aria-label="Delete {name}">{del}</button></form></div></div></article>"#,
        search = esc(&format!("{name} {} {} {description}", t.name, theme_meta(t)).to_lowercase()),
        shot = theme_shot(&t.name, themes_dir),
        name = esc(&name),
        meta = theme_meta(t),
        description = esc(description),
        validation = match &t.error {
            Some(why) if theme_validation_summary(&themes_dir.join(&t.name)).is_empty() =>
                format!(r#"<p class="thm-why">{}</p>"#, esc(why)),
            _ => theme_validation_summary(&themes_dir.join(&t.name)),
        },
        folder = esc(&t.name),
        code = svg("code"),
        del = svg("delete"),
    )
}

/// Searching the installed themes, and dropping a zip on the install card.
/// Without it the list is all there and the file box is an ordinary one.
const THEMES_PAGE_JS: &str = r#"
(function () {
  var box = document.getElementById('thm-search');
  var grid = document.getElementById('thm-grid');
  if (box && grid) box.addEventListener('input', function () {
    var wanted = box.value.trim().toLowerCase(), shown = 0;
    grid.classList.toggle('searching', !!wanted);
    grid.querySelectorAll('.thm-card').forEach(function (card) {
      var hit = card.dataset.search.indexOf(wanted) !== -1;
      card.classList.toggle('miss', !hit);
      if (hit) shown++;
    });
    document.getElementById('thm-none').hidden = shown > 0;
  });

  var form = document.getElementById('thm-install');
  var file = form.querySelector('input[type=file]');
  var name = form.querySelector('[data-thm-file]'), hint = form.querySelector('[data-thm-hint]');
  var before = [name.textContent, hint.textContent];
  function paint() {
    var picked = file.files[0];
    form.classList.toggle('picked', !!picked);
    name.textContent = picked ? picked.name : before[0];
    hint.textContent = picked ? (picked.size / 1048576).toFixed(1) + ' MB. Click to choose another' : before[1];
  }
  file.addEventListener('change', paint);
  ['dragenter', 'dragover'].forEach(function (type) {
    form.addEventListener(type, function (e) { e.preventDefault(); form.classList.add('over'); });
  });
  form.addEventListener('dragleave', function (e) { if (!form.contains(e.relatedTarget)) form.classList.remove('over'); });
  form.addEventListener('drop', function (e) {
    e.preventDefault();
    form.classList.remove('over');
    if (!e.dataTransfer.files.length) return;
    file.files = e.dataTransfer.files;
    paint();
  });
  // uploaded in place: back to an empty box
  document.addEventListener('vuuut:patched', function () { file.value = ''; paint(); });
})();
"#;

/// The modal a gallery card's Preview opens: the theme's live demo in a
/// frame, with a width toggle, a way out to a real tab, and the card's own
/// button (Install, Activate, Get theme) repeated so a decision made while
/// looking at the demo does not mean closing it and finding the card again.
///
/// One dialog serves every card. The links that open it are ordinary
/// `target="_blank"` links carrying `data-theme-preview`, so with the script
/// absent — or on a modified click — they open the demo in a tab as before.
pub(crate) fn theme_preview_dialog() -> String {
    format!(
        r#"<dialog class="theme-preview" id="theme-preview" data-device="desktop" aria-labelledby="tp-name">
<div class="tp-bar">
<h2 class="tp-name" id="tp-name"></h2>
<div class="tp-devices" role="group" aria-label="Preview width">
<button type="button" data-device="desktop" aria-pressed="true">Desktop</button>
<button type="button" data-device="tablet" aria-pressed="false">Tablet</button>
<button type="button" data-device="mobile" aria-pressed="false">Mobile</button>
</div>
<button type="button" class="btn small tp-action" hidden></button>
<a class="icon-btn tp-open" href="about:blank" target="_blank" rel="noopener noreferrer" title="Open in a new tab" aria-label="Open in a new tab">{open}</a>
<button type="button" class="icon-btn tp-close" title="Close" aria-label="Close preview">{close}</button>
</div>
<div class="tp-stage"><iframe title="Theme demo" src="about:blank" referrerpolicy="no-referrer" sandbox="allow-scripts allow-same-origin allow-forms allow-popups"></iframe></div>
</dialog>
<script>{js}</script>"#,
        open = svg("open"),
        close = svg("close"),
        js = THEME_PREVIEW_JS,
    )
}

pub(crate) const THEME_PREVIEW_JS: &str = r#"
(function () {
  var dlg = document.getElementById('theme-preview');
  if (!dlg || !dlg.showModal) return;
  var frame = dlg.querySelector('iframe');
  var nameEl = dlg.querySelector('.tp-name');
  var openEl = dlg.querySelector('.tp-open');
  var actionEl = dlg.querySelector('.tp-action');
  // The card button the toolbar's action stands in for.
  var original = null;

  document.addEventListener('click', function (e) {
    var link = e.target.closest && e.target.closest('a[data-theme-preview]');
    if (!link) return;
    // A modified or middle click is someone asking for a tab; let them.
    if (e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    e.preventDefault();

    nameEl.textContent = link.getAttribute('data-theme-preview');
    var kind = link.getAttribute('data-theme-kind');
    if (kind) {
      var small = document.createElement('small');
      small.textContent = kind;
      nameEl.appendChild(small);
    }
    openEl.href = link.href;

    // Repeat the card's own button, whatever it currently is. An active
    // theme has a chip there instead, and so nothing to repeat.
    var card = link.closest('.card');
    original = card && card.querySelector('.actions .btn:not([data-theme-preview])');
    actionEl.hidden = !original;
    if (original) actionEl.textContent = original.textContent;

    frame.classList.remove('ready');
    frame.src = link.href;
    dlg.showModal();
  });

  frame.addEventListener('load', function () {
    if (frame.getAttribute('src') !== 'about:blank') frame.classList.add('ready');
  });

  dlg.querySelector('.tp-close').addEventListener('click', function () { dlg.close(); });
  // A click that lands on the dialog itself is on its backdrop: the toolbar
  // and the stage cover every pixel inside it.
  dlg.addEventListener('click', function (e) { if (e.target === dlg) dlg.close(); });
  // Unload the demo on the way out, so it stops playing, polling and holding
  // memory behind a closed dialog.
  dlg.addEventListener('close', function () {
    frame.classList.remove('ready');
    frame.src = 'about:blank';
  });

  // Close first, then press the card's button: the checkout overlay and the
  // confirm dialogs would otherwise open underneath a modal dialog.
  actionEl.addEventListener('click', function () {
    var target = original;
    dlg.close();
    if (target) target.click();
  });

  dlg.querySelector('.tp-devices').addEventListener('click', function (e) {
    var btn = e.target.closest('button[data-device]');
    if (!btn) return;
    dlg.setAttribute('data-device', btn.getAttribute('data-device'));
    Array.prototype.forEach.call(this.querySelectorAll('button'), function (b) {
      b.setAttribute('aria-pressed', b === btn ? 'true' : 'false');
    });
  });
})();
"#;

/// Ghost's official themes, as small cards: the marketplace screenshot, the
/// name with a Free tag, and one button whose job depends on whether the
/// theme is already here.
///
/// `installed` is the themes already under `content/themes/`, so an entry
/// that is installed offers Activate (or reads Active) instead of downloading
/// it a second time.
pub(crate) fn official_theme_cards(
    installed: &[vuuut_api::themes::InstalledTheme],
    themes: &[&vuuut_api::themes::OfficialTheme],
) -> String {
    themes
        .iter()
        .map(|t| {
            let local = installed.iter().find(|i| i.name == t.slug);

            let action = match local {
                Some(i) if i.active => r#"<span class="chip published" style="flex:1;justify-content:center">Active</span>"#.to_string(),
                Some(_) => format!(
                    r#"<form method="post" action="/vuuut/themes/{slug}/activate/"><button class="btn tonal small" type="submit">Activate</button></form>"#,
                    slug = esc(t.slug)
                ),
                None => format!(
                    r#"<form method="post" action="/vuuut/themes/official/{slug}/install/"><button class="btn tonal small" type="submit">Install</button></form>"#,
                    slug = esc(t.slug)
                ),
            };

            format!(
                r#"<div class="card rise" data-filterable>
<a class="shot" href="{preview}" target="_blank" rel="noopener noreferrer" tabindex="-1" aria-hidden="true" data-theme-preview="{name}" data-theme-kind="{category}"><img src="/vuuut/themes/official/{slug}/thumbnail.png" alt="" width="600" height="750" loading="lazy" decoding="async" onerror="this.remove()"></a>
<div class="meta"><div class="body"><span class="title">{name}<span class="chip free">Free</span></span><span class="detail">{category}</span></div></div>
<div class="actions"><a class="btn outlined small" href="{preview}" target="_blank" rel="noopener noreferrer" data-theme-preview="{name}" data-theme-kind="{category}">Preview</a>{action}</div>
</div>"#,
                slug = esc(t.slug),
                preview = esc(t.preview_url),
                name = esc(t.name),
                category = esc(t.category),
                action = action,
            )
        })
        .collect()
}

/// Turn a multipart error into something an operator can act on.
///
/// The over-sized case is worth naming: axum reports it as a generic
/// "Error parsing `multipart/form-data` request", which gives no hint that a
/// size ceiling was hit. The status is the reliable signal — the message text
/// is not.
pub(crate) fn upload_error_message(err: &axum::extract::multipart::MultipartError) -> String {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        format!("That file is larger than the {} MB upload limit.", MAX_UPLOAD_BYTES / (1024 * 1024))
    } else {
        format!("Upload failed: {err}")
    }
}

pub(crate) async fn theme_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    loop {
        // `while let Ok(Some(_))` would treat a transport error as "no more
        // fields" and report the misleading "no file uploaded" — which is
        // how an over-sized body used to fail silently.
        let field = match multipart.next_field().await {
            Ok(Some(f)) => f,
            Ok(None) => return themes_flash("error", "No theme file was uploaded."),
            Err(e) => return themes_flash("error", &upload_error_message(&e)),
        };
        if field.name() != Some("file") {
            continue;
        }
        let filename = field.file_name().unwrap_or("theme.zip").to_string();
        let data = match field.bytes().await {
            Ok(d) => d.to_vec(),
            Err(e) => return themes_flash("error", &upload_error_message(&e)),
        };
        return match vuuut_api::themes::install_zip(&state, &filename, data).await {
            Ok(name) => themes_flash("ok", &format!("Theme '{name}' uploaded.")),
            Err(e) => themes_flash("error", &e.message()),
        };
    }
}

/// A gallery thumbnail, served with a week-long cache window.
///
/// The bytes come from Ghost's marketplace and are kept under `content/cache/`
/// after the first request, so the themes page costs one round trip per theme
/// ever rather than one per visit. The artwork for a published theme is
/// fixed, which is what makes `immutable` honest here.
pub(crate) async fn theme_official_thumbnail(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    match vuuut_api::themes::official_thumbnail(&state, &slug).await {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "image/png".to_string()),
                (
                    header::CACHE_CONTROL,
                    format!("public, max-age={}, immutable", vuuut_api::themes::THUMBNAIL_MAX_AGE_SECONDS),
                ),
            ],
            bytes,
        )
            .into_response(),
        // The gallery drops an image it cannot load, so a miss here just
        // leaves the card's placeholder panel.
        Err(e) => (StatusCode::NOT_FOUND, e.message()).into_response(),
    }
}

/// One-click install of an official theme: download the archive from GitHub
/// and unpack it like an upload. The active theme is left alone, so an
/// operator can install, preview and then activate deliberately.
pub(crate) async fn theme_install_official(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    match vuuut_api::themes::install_official(&state, &slug).await {
        Ok(name) => themes_flash("ok", &format!("Theme '{name}' installed. Activate it when you're ready.")),
        Err(e) => themes_flash("error", &format!("Could not install that theme: {}", e.message())),
    }
}

// --- theme code editor -------------------------------------------------------

pub(crate) fn theme_edit_flash(theme: &str, file: &str, kind: &str, message: &str) -> Response {
    let mut qs = form_urlencoded::Serializer::new(String::new());
    if !file.is_empty() {
        qs.append_pair("file", file);
    }
    qs.append_pair(kind, message);
    Redirect::to(&format!("/vuuut/themes/{theme}/edit/?{}", qs.finish())).into_response()
}

/// A theme's files as a tree, the way an editor shows them.
///
/// Built from the flat relative paths rather than by walking the directory
/// again, so the tree can only ever contain files the editor would list.
#[derive(Default)]
pub(crate) struct FileTree {
    /// Sub-directories by name, in path order.
    pub(crate) dirs: Vec<(String, FileTree)>,
    /// `(relative path, leaf name)` for the files directly in this directory.
    pub(crate) files: Vec<(String, String)>,
}

impl FileTree {
    fn insert(&mut self, rel: &str, rest: &str) {
        match rest.split_once('/') {
            Some((head, tail)) => {
                // Linear scan rather than a map: a theme has a handful of
                // directories, and this preserves the sorted input order.
                if let Some(i) = self.dirs.iter().position(|(n, _)| n == head) {
                    self.dirs[i].1.insert(rel, tail);
                } else {
                    let mut child = FileTree::default();
                    child.insert(rel, tail);
                    self.dirs.push((head.to_string(), child));
                }
            }
            None => self.files.push((rel.to_string(), rest.to_string())),
        }
    }

    pub(crate) fn build(paths: &[String]) -> Self {
        let mut root = FileTree::default();
        for p in paths {
            root.insert(p, p);
        }
        root
    }
}

/// Render the tree as nested `<details>` elements.
///
/// `<details>` gives the open/close behaviour, the disclosure state and
/// keyboard operation for free, so the explorer needs no script of its own —
/// which also means it still works on the first paint, before the page's
/// JavaScript has run. Directories on the path to the open file start
/// expanded; everything else starts closed, so a theme with a deep `assets`
/// tree does not bury the templates under it.
pub(crate) fn render_file_tree(tree: &FileTree, theme: &str, open: &str, prefix: &str, depth: usize) -> String {
    let mut out = String::new();
    for (dir_name, child) in &tree.dirs {
        let path = if prefix.is_empty() { dir_name.clone() } else { format!("{prefix}/{dir_name}") };
        let holds_open = open.starts_with(&format!("{path}/"));
        out.push_str(&format!(
            r#"<details class="fdir"{open_attr}><summary style="--d:{depth}"><span class="tw">{chev}</span><span class="fic">{folder}</span>{name}</summary>{kids}</details>"#,
            open_attr = if holds_open { " open" } else { "" },
            depth = depth,
            chev = svg("chevron"),
            folder = svg("folder"),
            name = esc(dir_name),
            kids = render_file_tree(child, theme, open, &path, depth + 1),
        ));
    }
    for (rel, leaf) in &tree.files {
        let editable = vuuut_api::themes::is_editable(rel);
        out.push_str(&format!(
            r#"<a class="frow{on}" style="--d:{depth}" href="/vuuut/themes/{theme}/edit/?file={enc}" title="{full}"><span class="fic">{ic}</span><span class="fname">{leaf}</span>{chip}</a>"#,
            on = if rel == open { " active" } else { "" },
            depth = depth,
            theme = esc(theme),
            enc = esc(&form_urlencoded::byte_serialize(rel.as_bytes()).collect::<String>()),
            full = esc(rel),
            ic = svg(if editable { "file" } else { "image" }),
            leaf = esc(leaf),
            chip = if editable { "" } else { r#"<span class="chip draft">binary</span>"# },
        ));
    }
    out
}

/// Ghost's theme code editor: the theme's files on the left, the open one in
/// a textarea on the right.
pub(crate) async fn theme_edit_page(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let files = vuuut_api::themes::theme_files(&state, &name);
    if files.is_empty() {
        return not_found_page_for(actor_role, &user, "That theme could not be read.");
    }
    // Default to the file a publisher most likely came to change.
    let open = q
        .get("file")
        .cloned()
        .filter(|f| files.contains(f))
        .or_else(|| files.iter().find(|f| f.as_str() == "index.hbs").cloned())
        .or_else(|| files.iter().find(|f| vuuut_api::themes::is_editable(f)).cloned())
        .unwrap_or_default();

    let editable = vuuut_api::themes::is_editable(&open);
    let contents = if editable {
        vuuut_api::themes::theme_file_path(&state, &name, &open)
            .ok()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .unwrap_or_default()
    } else {
        String::new()
    };

    let tree = render_file_tree(&FileTree::build(&files), &name, &open, "", 0);

    let editor = if editable {
        // Two sibling forms, never nested. A `<form>` inside a `<form>` is
        // dropped by the parser while its children are kept, which put the
        // delete form's hidden `file` input into the save form — the save
        // then posted `file` twice ("duplicate field `file`") and the Delete
        // button submitted the save form instead of deleting. The save
        // controls reach their form by id, so the markup can stay flat.
        format!(
            r#"<form method="post" action="/vuuut/themes/{theme}/edit/" id="theme-file-form">
<input type="hidden" name="file" value="{file}">
<div class="ced" data-lang="{lang}">
<div class="ced-bar"><span>{file}</span><span class="lang">{lang_label}</span></div>
<div class="ced-body">
<div class="ced-gut" aria-hidden="true"></div>
<div class="ced-wrap">
<pre class="ced-layer ced-hl" aria-hidden="true"></pre>
<textarea class="ced-layer ced-in" name="contents" spellcheck="false" autocapitalize="off" autocorrect="off" autocomplete="off" aria-label="{file} contents">{contents}</textarea>
</div></div></div>
</form>
<div style="display:flex;gap:10px;margin-top:12px;align-items:center;flex-wrap:wrap">
<button class="btn" type="submit" form="theme-file-form">{check} Save file</button>
<form method="post" action="/vuuut/themes/{theme}/edit/delete/" data-confirm="Delete file|&#8220;{file}&#8221; will be removed from the theme.">
<input type="hidden" name="file" value="{file}">
<button class="btn tonal small danger" type="submit">Delete file</button></form>
</div>
<p class="muted" style="margin:12px 0 0">Saving reloads the theme immediately. A template that fails to parse will be reported here rather than breaking the site. Tab indents, Shift+Tab outdents, Ctrl/⌘+S saves.</p>"#,
            theme = esc(&name),
            file = esc(&open),
            contents = esc(&contents),
            check = svg("check"),
            lang = vuuut_api::themes::editor_language(&open),
            lang_label = vuuut_api::themes::editor_language(&open),
        )
    } else {
        format!(
            r#"<div class="card padded"><p class="muted" style="margin:0">{file} is not a text file, so it cannot be edited here. Replace it by uploading a new version of the theme.</p></div>"#,
            file = esc(&open),
        )
    };

    page_for_role(actor_role,
        "Edit theme",
        "themes",
        Some(&user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="/vuuut/themes/" title="Back to themes">{back}</a>
<div><h1>{name}</h1><p class="sub">Editing theme files</p></div></header>
{banner}
<div style="display:grid;grid-template-columns:minmax(220px,300px) 1fr;gap:18px;align-items:start">
<div>
<div class="section" style="margin-top:0">Files</div>
<div class="card rise ftree" style="--i:1">{tree}</div>
<div class="card padded rise" style="--i:2">
<form method="post" action="/vuuut/themes/{theme}/edit/new/" class="inline-form">
<label class="field" style="flex:1;min-width:140px;margin:0"><input name="file" placeholder="partials/thing.hbs" required><span>New file</span></label>
<button class="btn tonal small" type="submit">Create</button>
</form></div>
</div>
<div><div class="section" style="margin-top:0">{open_label}</div>{editor}</div>
</div>"#,
            back = svg("chevron"),
            banner = flash_banner(&q),
            name = esc(&name),
            theme = esc(&name),
            tree = tree,
            open_label = esc(if open.is_empty() { "No file open" } else { &open }),
            editor = editor,
        ),
        true,
    )
    .into_response()
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub(crate) struct ThemeFileForm {
    file: String,
    contents: String,
}

pub(crate) async fn theme_file_save(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Form(form): Form<ThemeFileForm>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    if !vuuut_api::themes::is_editable(&form.file) {
        return theme_edit_flash(&name, "", "error", "That file cannot be edited here.");
    }
    let path = match vuuut_api::themes::theme_file_path(&state, &name, &form.file) {
        Ok(p) => p,
        Err(e) => return theme_edit_flash(&name, "", "error", &e.message()),
    };
    // Browsers submit CRLF in a textarea; a theme file with those line endings
    // still works, but it would rewrite the whole file on first save.
    let contents = form.contents.replace("\r\n", "\n");
    if let Err(e) = std::fs::write(&path, contents) {
        return theme_edit_flash(&name, &form.file, "error", &format!("Could not write it: {e}"));
    }
    match reload_if_active(&state, &name).await {
        Some(err) => {
            theme_edit_flash(&name, &form.file, "error", &format!("Saved, but the theme would not reload: {err}"))
        }
        None => theme_edit_flash(&name, &form.file, "ok", "File saved."),
    }
}

/// Recompile the theme if it is the one being served, reporting why not.
///
/// The active theme is compiled in memory, so a file written to disk does
/// nothing until it is reloaded — and that applies to creating and deleting a
/// template just as much as to editing one. Returns the failure, if the
/// reload found the theme in a state it cannot render.
pub(crate) async fn reload_if_active(state: &AppState, name: &str) -> Option<String> {
    if vuuut_api::themes::active_theme_name(state) != name {
        return None;
    }
    vuuut_api::themes::activate(state, name).await.err().map(|e| e.message())
}

pub(crate) async fn theme_file_new(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Form(form): Form<ThemeFileForm>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let rel = form.file.trim().trim_start_matches('/').to_string();
    if !vuuut_api::themes::is_editable(&rel) {
        return theme_edit_flash(&name, "", "error", "Give the file an editable extension, such as .hbs or .css.");
    }
    let path = match vuuut_api::themes::theme_file_path(&state, &name, &rel) {
        Ok(p) => p,
        Err(e) => return theme_edit_flash(&name, "", "error", &e.message()),
    };
    if path.exists() {
        return theme_edit_flash(&name, &rel, "error", "That file already exists.");
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Err(e) = std::fs::write(&path, "") {
        return theme_edit_flash(&name, "", "error", &format!("Could not create it: {e}"));
    }
    // A new partial is not loadable until the theme is recompiled, so a
    // template referencing it would 500 in the window before the next save.
    match reload_if_active(&state, &name).await {
        Some(err) => theme_edit_flash(&name, &rel, "error", &format!("Created, but the theme would not reload: {err}")),
        None => theme_edit_flash(&name, &rel, "ok", "File created."),
    }
}

pub(crate) async fn theme_file_delete(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Form(form): Form<ThemeFileForm>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let path = match vuuut_api::themes::theme_file_path(&state, &name, &form.file) {
        Ok(p) => p,
        Err(e) => return theme_edit_flash(&name, "", "error", &e.message()),
    };
    if let Err(e) = std::fs::remove_file(&path) {
        return theme_edit_flash(&name, &form.file, "error", &format!("Could not delete it: {e}"));
    }
    // Deleting a template the theme still references is the one case where the
    // reload is load-bearing: saying so here is what tells the publisher to
    // put it back, rather than letting the site 500 on the next request.
    match reload_if_active(&state, &name).await {
        Some(err) => theme_edit_flash(&name, "", "error", &format!("Deleted, but the theme would not reload: {err}")),
        None => theme_edit_flash(&name, "", "ok", "File deleted."),
    }
}

pub(crate) async fn theme_activate(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    match vuuut_api::themes::activate(&state, &name).await {
        Ok(()) => {
            // A new active theme re-renders every page on the site.
            fire_site_changed(&state);
            themes_flash("ok", &format!("Theme '{name}' is now active."))
        }
        Err(e) => themes_flash("error", &e.message()),
    }
}

pub(crate) async fn theme_delete(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    match vuuut_api::themes::delete(&state, &name).await {
        Ok(()) => themes_flash("ok", &format!("Theme '{name}' deleted.")),
        Err(e) => themes_flash("error", &e.message()),
    }
}
