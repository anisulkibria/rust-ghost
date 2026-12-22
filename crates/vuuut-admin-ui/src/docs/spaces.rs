//! Spaces: where each is, how it looks and who may read it; and a space's
//! pages in and out as Markdown files.

use super::*;
use std::io::{Read, Write};

const SPACES: &str = "/vuuut/docs/spaces/";
const IMPORT: &str = "/vuuut/docs/spaces/import/";
/// The largest upload: a zip, or the files themselves.
pub(crate) const IMPORT_BYTES: usize = 25 * 1024 * 1024;

pub(crate) async fn spaces_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let spaces = all_spaces(&state).await;
    let all = repo::articles(&state.db, None).await;
    let on = vuuut_api::docs::settings(&state).enabled;
    let edit = match q.get("new") {
        Some(kind) => {
            let mut s = rules::first_space(kind);
            s.sort_order = spaces.len() as i64;
            if spaces.iter().any(|x| x.path == s.path) {
                s.name.clear();
                s.path.clear();
            }
            Some(s)
        }
        None => q.get("edit").and_then(|id| spaces.iter().find(|s| &s.id == id)).cloned(),
    };
    let rows: String = spaces
        .iter()
        .map(|s| {
            let n = all.iter().filter(|a| a.space_id == s.id).count();
            let access = rules::ACCESS.iter().find(|a| a.0 == s.access).map(|a| a.1).unwrap_or("Everyone");
            let state = match (on, s.visible) {
                (_, false) => r#"<span class="chip draft">Hidden</span>"#,
                (true, true) => r#"<span class="chip published">On the site</span>"#,
                (false, true) => r#"<span class="chip draft">App is off</span>"#,
            };
            format!(
                r#"<tr><td><b>{name}</b><br><small class="muted">{kind}</small></td><td>{addr}</td><td>{access}</td><td class="num"><a href="{list}?space={id}">{n}</a></td><td>{state}</td><td class="ec-actions"><a class="btn text small" href="{SPACES}?edit={id}">Edit</a><a class="btn text small" href="{IMPORT}?space={id}">Import and export</a><form method="post" action="{SPACES}{id}/delete/" data-confirm="Delete “{name}”|Its {pages}, their feedback and its searches are deleted with it. This cannot be undone. Export it first to keep a copy."><button class="btn text small danger" type="submit">Delete</button></form></td></tr>"#,
                name = esc(&s.name),
                kind = rules::kind(&s.kind).1,
                addr = if on && s.visible {
                    format!(r#"<a href="{}" target="_blank" rel="noopener">/{}/</a>"#, esc(&s.link("")), esc(&s.path))
                } else {
                    format!(r#"<span class="muted">/{}/</span>"#, esc(&s.path))
                },
                list = kind_home(&s.kind),
                id = esc(&s.id),
                pages = counted(n, "page"),
            )
        })
        .collect();
    let site = state.site_url();
    let form = edit
        .map(|e| {
            let kinds: String = rules::KINDS
                .iter()
                .map(|k| {
                    format!(
                        r#"<label class="dc-kind"><input type="radio" name="kind" value="{}"{}><span>{}<b>{}</b><small>{}</small></span></label>"#,
                        k.0,
                        if k.0 == e.kind { " checked" } else { "" },
                        svg(kind_icon(k.0)),
                        k.1,
                        k.3
                    )
                })
                .collect();
            let access: Vec<(String, String)> = rules::ACCESS.iter().map(|a| (a.0.into(), a.1.into())).collect();
            format!(
                r#"<div class="section">{heading}</div><form method="post" action="{SPACES}" id="dc-space">{id}
<div class="dc-kinds">{kinds}</div>
<div class="card padded" style="margin-top:12px">{name}<label class="field"><textarea name="intro" rows="2" maxlength="600" placeholder=" ">{intro}</textarea><span>Introduction, under the title</span></label>
<label class="ec-urlfield" style="margin-top:12px"><span class="ec-urlfield-label">Address</span><span class="ec-urlfield-box"><span class="ec-urlfield-site">{site}/</span><input name="path" value="{path}" placeholder="docs" maxlength="80" spellcheck="false" autocomplete="off"><span class="ec-urlfield-site">/</span></span></label>
<p class="muted dc-hint">Up to three parts, such as “docs” or “help/pro”. While the app is on, a space answers before a page or a route with the same address.</p></div>
<div class="card rows" style="margin-top:12px">{visible}{who}</div>
<div class="section">Search and help</div><div class="card padded">{hint}
<p class="muted dc-hint">A box under every page, for readers who did not find an answer. Leave all three empty to show none.</p>{ct}<div class="wf-two">{cl}{cu}</div>{order}</div>
<div class="dc-form-act" style="margin-top:14px"><button class="btn" type="submit">{label}</button><a class="btn text" href="{SPACES}">Cancel</a></div></form>"#,
                heading = if e.id.is_empty() { "New space".into() } else { format!("Edit “{}”", esc(&e.name)) },
                id = if e.id.is_empty() {
                    String::new()
                } else {
                    format!(r#"<input type="hidden" name="id" value="{}">"#, esc(&e.id))
                },
                name = input("name", "Name", &e.name, r#" required maxlength="120""#),
                intro = esc(&e.intro),
                site = esc(site.trim_end_matches('/')),
                path = esc(&e.path),
                visible = row(
                    "globe",
                    if e.visible { "green" } else { "slate" },
                    "Show this space",
                    "Hidden, it answers nowhere and is in no search.",
                    &switch("visible", e.visible)
                ),
                who = row(
                    "lock",
                    "purple",
                    "Who can read it",
                    "Others see its name, its introduction and a way to sign in or join.",
                    &select("access", "Readers", &access, &e.access)
                ),
                hint = input("search_hint", "Words in the empty search box", &e.search_hint, r#" maxlength="120""#),
                ct = input("contact_text", "Text", &e.contact_text, r#" maxlength="400""#),
                cl = input("contact_label", "Button", &e.contact_label, r#" maxlength="60""#),
                cu = input("contact_url", "Where it goes: /contact/, https:// or mailto:", &e.contact_url, r#" maxlength="500""#),
                order = input("sort_order", "Place among the spaces", &e.sort_order.to_string(), r#" type="number" min="0" max="999""#),
                label = if e.id.is_empty() { "Add space" } else { "Save space" },
            )
        })
        .unwrap_or_default();
    let body = format!(
        r#"{head}{banner}{off}{form}<div class="section">Spaces</div><div class="card ec-table-card rise" style="--i:3"><table class="ec-table"><thead><tr><th>Space</th><th>Address</th><th>Readers</th><th class="num">Pages</th><th></th><th></th></tr></thead><tbody>{rows}</tbody></table></div>
<p class="muted">A site can have several of a kind, one for each product for example.</p>
<div class="section">For themes</div><div class="card padded"><p class="muted" style="margin:0">A theme can draw these pages itself with <code>docs/index.hbs</code> and <code>docs/article.hbs</code>, one kind with <code>docs/help.hbs</code> or <code>docs/updates.hbs</code>, or one space with a file named after its address. Anywhere else, <code>{{{{#get "doc_articles" filter="space.slug:docs"}}}}</code>, <code>doc_sections</code> and <code>doc_spaces</code> list them.</p></div>
<div class="section">Sample</div><div class="card padded nb-samples"><form method="post" action="{BASE}sample/" class="nb-sample"><div><b>Orchard, a project planner</b><br><small class="muted">Documentation, a helpdesk and updates for a made-up product, to see how it all looks. Tools → Demo content removes it again if you load it there.</small></div><button class="btn tonal small" type="submit">Load</button></form></div>"#,
        head = crate::tools::tool_head(
            "docs",
            None,
            &format!(r#"<a class="btn" href="{SPACES}?new=guide">{} New space</a>"#, svg("add"))
        ),
        banner = flash_banner(&q),
        off = off_note(&state, &actor),
    );
    screen(&actor, "Spaces", body)
}

pub(crate) async fn space_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let spaces = all_spaces(&state).await;
    let id = get("id");
    let back = if id.is_empty() {
        format!("{SPACES}?new={}", rules::kind(&get("kind")).0)
    } else {
        format!("{SPACES}?edit={id}")
    };
    if !id.is_empty() && !spaces.iter().any(|s| s.id == id) {
        return flash_to(SPACES, "error", "That space could not be found.");
    }
    let mut s = match rules::space_from_form(get) {
        Ok(s) => s,
        Err(m) => return flash_to(&back, "error", &m),
    };
    s.id = id;
    if vuuut_core::admin_address::suffix(&s.path, &state.admin_slug()).is_some() {
        return flash_to(&back, "error", "Choose an address outside the admin.");
    }
    if let Some(other) = spaces.iter().find(|x| x.path == s.path && x.id != s.id) {
        return flash_to(&back, "error", &format!("“{}” already has that address.", other.name));
    }
    match repo::save_space(&state.db, &s).await {
        Ok(_) => {
            fire_site_changed(&state);
            flash_to(SPACES, "ok", &format!("“{}” is saved.", s.name))
        }
        Err(e) => {
            tracing::error!("docs: saving a space failed: {}", e.message());
            flash_to(&back, "error", "That could not be saved.")
        }
    }
}

pub(crate) async fn space_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let Some(s) = repo::spaces(&state.db).await.into_iter().find(|s| s.id == id) else {
        return flash_to(SPACES, "error", "That space could not be found.");
    };
    match repo::delete_space(&state.db, &s.id).await {
        Ok(()) => {
            fire_site_changed(&state);
            flash_to(SPACES, "ok", &format!("“{}” is deleted.", s.name))
        }
        Err(e) => {
            tracing::error!("docs: deleting a space failed: {}", e.message());
            flash_to(SPACES, "error", "That could not be deleted.")
        }
    }
}

// ---------------------------------------------------------------------------
// Markdown in and out
// ---------------------------------------------------------------------------

pub(crate) async fn import_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let spaces = all_spaces(&state).await;
    let wanted = q.get("space").cloned().unwrap_or_default();
    let options: Vec<(String, String)> = spaces.iter().map(|s| (s.id.clone(), s.name.clone())).collect();
    let body = format!(
        r##"{head}{banner}<div class="dr-split dr-split-even">
<div><div class="section">Import</div><form class="card padded" method="post" action="{IMPORT}" enctype="multipart/form-data" data-no-boost>{to}
<label class="nb-drop"><input type="file" name="files" multiple required accept=".zip,.md,.markdown">{up}<b>Choose files</b><span>A .zip, or Markdown files. Up to {mb} MB.</span></label>
<label class="ec-check" style="margin-top:14px"><input type="checkbox" name="prune" value="1"><span>Also delete the pages of this space that are not in the import</span></label>
<div class="dc-form-act"><button class="btn" type="submit">Import</button></div></form></div>
<div><div class="section">Export</div><form class="card padded" method="get" action="{IMPORT}export.zip" data-no-boost>{from}<p class="muted">Every page with its section, order and details, as files the import reads back. Views and feedback are not in it.</p><div class="dc-form-act"><button class="btn tonal" type="submit">Download</button></div></form></div></div>
<div class="section">How the files are read</div><div class="card padded dc-prose"><ul>
<li>A folder is a section, and a number in front of a file or a folder is its place: <code>10-start/20-first-steps.md</code>.</li>
<li>The page's address comes from the file's name. Importing again updates the pages it finds and keeps their views and answers.</li>
<li>The top of a file can carry its details:<pre>---
title: First steps
summary: From signing up to your first project.
keywords: begin, tutorial
---</pre></li>
<li>It can also have <code>slug</code>, <code>draft: true</code>, <code>seo_title</code>, <code>seo_description</code> and <code>updated</code>, and for an update <code>published</code>, <code>version</code> and <code>labels: new, fixed</code>.</li>
<li>A file named <code>_index.md</code> in a folder names and describes the section, with <code>title</code> and <code>description</code>.</li>
<li>Links between the files, such as <code>../10-start/20-first-steps.md</code>, become links between the pages. Pictures are not brought in; use their web addresses.</li></ul></div>"##,
        head = crate::tools::tool_head_back("docs", SPACES, None, ""),
        banner = flash_banner(&q),
        to = select("space", "Into", &options, &wanted),
        from = select("space", "From", &options, &wanted),
        up = svg("upload"),
        mb = IMPORT_BYTES / 1024 / 1024,
    );
    screen(&actor, "Import and export", body)
}

/// The Markdown files of an upload, unpacked from zips.
fn unpack(name: &str, bytes: &[u8], out: &mut Vec<(String, String)>, left: &mut usize) -> Result<(), String> {
    if !name.to_lowercase().ends_with(".zip") {
        *left = left.checked_sub(bytes.len()).ok_or("That is too much at once. Import it in parts.")?;
        out.push((name.to_string(), String::from_utf8_lossy(bytes).into_owned()));
        return Ok(());
    }
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| "That zip file could not be read.")?;
    for i in 0..zip.len().min(20_000) {
        let Ok(file) = zip.by_index(i) else { continue };
        let Some(path) = file.enclosed_name().map(|p| p.to_string_lossy().replace('\\', "/")) else { continue };
        let low = path.to_lowercase();
        if file.is_dir() || !(low.ends_with(".md") || low.ends_with(".markdown")) {
            continue;
        }
        // Read no further than what is left, whatever the zip says its size is.
        let mut raw = Vec::new();
        file.take(*left as u64 + 1).read_to_end(&mut raw).map_err(|_| "That zip file could not be read.")?;
        *left = left.checked_sub(raw.len()).ok_or("That is too much at once. Import it in parts.")?;
        out.push((path, String::from_utf8_lossy(&raw).into_owned()));
    }
    Ok(())
}

pub(crate) async fn import_save(State(state): State<AppState>, headers: HeaderMap, mut mp: Multipart) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let (mut space, mut prune, mut files) = (String::new(), false, Vec::new());
    let mut left = rules::MAX_IMPORT_BYTES;
    let whole = "The upload did not arrive whole. Try again.";
    loop {
        let field = match mp.next_field().await {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(_) => return flash_to(IMPORT, "error", whole),
        };
        match field.name().unwrap_or("") {
            "space" => space = field.text().await.unwrap_or_default(),
            "prune" => prune = field.text().await.unwrap_or_default() == "1",
            "files" => {
                let name = field.file_name().unwrap_or("").to_string();
                let Ok(bytes) = field.bytes().await else { return flash_to(IMPORT, "error", whole) };
                if name.is_empty() {
                    continue;
                }
                if let Err(m) = unpack(&name, &bytes, &mut files, &mut left) {
                    return flash_to(IMPORT, "error", &m);
                }
            }
            _ => {}
        }
    }
    let Some(s) = all_spaces(&state).await.into_iter().find(|s| s.id == space) else {
        return flash_to(IMPORT, "error", "Choose the space to import into.");
    };
    let back = format!("{IMPORT}?space={}", s.id);
    let import = match rules::read_import(&files, |slug| s.link(&format!("{slug}/"))) {
        Ok(i) => i,
        Err(m) => return flash_to(&back, "error", &m),
    };
    match vuuut_api::docs::import(&state.db, &s, &import, prune).await {
        Ok(d) => {
            fire_site_changed(&state);
            let gone = if d.removed > 0 { format!(" and {} deleted", d.removed) } else { String::new() };
            flash_to(
                &format!("{}?space={}", kind_home(&s.kind), s.id),
                "ok",
                &format!(
                    "Imported into {}: {} added, {} updated, {} already the same{gone}.",
                    s.name, d.added, d.updated, d.unchanged
                ),
            )
        }
        Err(e) => {
            tracing::error!("docs: importing failed: {}", e.message());
            flash_to(&back, "error", "The import stopped part of the way. Check the logs, then run it again.")
        }
    }
}

pub(crate) async fn export_zip(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, false).await {
        return r;
    }
    let Some(s) = all_spaces(&state).await.into_iter().find(|s| Some(&s.id) == q.get("space")) else {
        return flash_to(IMPORT, "error", "Choose the space to export.");
    };
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (path, text) in vuuut_api::docs::export(&state.db, &s).await {
        let done = zip.start_file(path, options).is_ok() && zip.write_all(text.as_bytes()).is_ok();
        if !done {
            return flash_to(IMPORT, "error", "The export could not be made.");
        }
    }
    let Ok(file) = zip.finish() else {
        return flash_to(IMPORT, "error", "The export could not be made.");
    };
    (
        [
            (header::CONTENT_TYPE, "application/zip".to_string()),
            (header::CONTENT_DISPOSITION, format!(r#"attachment; filename="{}.zip""#, s.key())),
            (header::CACHE_CONTROL, "private, no-store".into()),
        ],
        file.into_inner(),
    )
        .into_response()
}
