//! Tools → Tables: the admin screens.
//!
//! The rules and the renderer are [`vuuut_core::tables`], the readers for
//! imported data [`vuuut_core::table_import`], the queries
//! [`vuuut_db::repos::tables`], and the public half — the runtime, the
//! visitor CSV and the swap of placeholders for tables — is
//! `vuuut_front::tables`. Here:
//!
//! * **Tables** (`/vuuut/tables/`) — every table as a card with a glimpse of
//!   its first rows, its size, whether it is live, and the theme line.
//! * **New** (`/vuuut/tables/new/`) — a name and a starting point: eight
//!   premade tables, or a spreadsheet file.
//! * **The editor** (`/vuuut/tables/{id}/`) — a spreadsheet grid with paste
//!   from Excel and Google Sheets, and settings for columns, features, style
//!   and small screens beside a live preview the server draws with the same
//!   function the site uses (`assets/tables-editor.js`).
//!
//! A table reaches a page three ways, all through one placeholder: the post
//! editor's Table card (`assets/veditor-tables.js`), `{{table "slug"}}` in a
//! theme, and the page builder's Table widget.
//!
//! ## The security contract
//!
//! Administrators only: a table shows on public pages. Every write is
//! origin-checked. What the editor posts is one JSON document the server
//! passes through `tables::normalise`; cells are sanitised when drawn. An
//! import from an address fetches over HTTPS only, from public addresses
//! only, with the address pinned for the request and every redirect checked
//! again — the same rules as federation lookups.

use super::*;
use vuuut_core::table_import as import;
use vuuut_core::tables::{self as rules, Column, Row, Table};
use vuuut_db::repos::tables as repo;

pub(crate) const BASE: &str = "/vuuut/tables/";
/// Biggest upload or fetched file read: an `.xlsx` of a few thousand rows is
/// well under this.
pub(crate) const MAX_IMPORT_BYTES: usize = 12 * 1024 * 1024;
/// A saved document: 3,000 rows of 40 columns of short text fits.
pub(crate) const MAX_SAVE_BODY: usize = 24 * 1024 * 1024;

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

fn json_error(status: StatusCode, message: &str) -> Response {
    (status, axum::Json(serde_json::json!({"error": message}))).into_response()
}

fn editor_hash() -> &'static str {
    static HASH: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../assets/tables-editor.js")));
    &HASH
}

fn usage_line(slug: &str) -> String {
    format!(r#"<code class="tbe-code" title="Use in a theme template">{{{{table "{}"}}}}</code>"#, esc(slug))
}

/// Cell text without markup, for glimpses in the admin.
fn plain(v: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in v.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            _ if !tag => out.push(c),
            _ => {}
        }
    }
    let out = out.replace("[[", "").replace("]]", "");
    let out = out.split('|').next().unwrap_or("").trim().to_string();
    if out == rules::COLSPAN || out == rules::ROWSPAN {
        String::new()
    } else {
        out
    }
}

/// A small picture of the table: its header and first rows in its colours.
fn glimpse(t: &Table) -> String {
    let cols = t.columns.len().min(4);
    let head: String = t.columns.iter().take(cols).map(|c| format!("<b>{}</b>", esc(&plain(&c.name)))).collect();
    let rows: String = t
        .rows
        .iter()
        .filter(|r| r.kind != "hidden")
        .take(4)
        .map(|r| {
            if r.kind == "group" {
                return format!(
                    r#"<div class="tbe-g-row tbe-g-group"><i>{}</i></div>"#,
                    esc(&plain(r.cells.first().map(String::as_str).unwrap_or("")))
                );
            }
            let cells: String = r
                .cells
                .iter()
                .zip(&t.columns)
                .take(cols)
                .map(|(c, col)| {
                    if col.kind == "image" && !c.trim().is_empty() {
                        r#"<i class="tbe-g-img"></i>"#.to_string()
                    } else {
                        format!("<i>{}</i>", esc(&plain(c)))
                    }
                })
                .collect();
            format!(r#"<div class="tbe-g-row">{cells}</div>"#)
        })
        .collect();
    format!(
        r#"<div class="tbe-glimpse tbe-g-{theme}" style="--g-accent:{accent};--g-cols:{cols}">{head_row}{rows}</div>"#,
        theme = t.style.theme,
        accent = if t.style.accent.is_empty() { "var(--primary)".to_string() } else { t.style.accent.clone() },
        head_row = if t.features.header {
            format!(r#"<div class="tbe-g-row tbe-g-head">{head}</div>"#)
        } else {
            String::new()
        },
    )
}

// ---------------------------------------------------------------------------
// the list
// ---------------------------------------------------------------------------

pub(crate) async fn tables_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let rows = repo::list(&state.db).await.unwrap_or_else(|e| {
        tracing::error!("tables: list failed: {e}");
        Vec::new()
    });
    let live = rows.iter().filter(|r| r.is_active()).count();
    let body = if rows.is_empty() {
        format!(
            r#"<div class="card tbe-empty rise" style="--i:2"><div class="tbe-empty-art">{art}</div><h2>Build your first table</h2>
<p class="muted">Price lists, plan comparisons, specifications, schedules, rankings and directories — sortable, searchable and readable on a phone. Start from a premade table or bring in a spreadsheet.</p>
<a class="btn" href="{BASE}new/">{add} New table</a></div>"#,
            art = svg("table"),
            add = svg("add"),
        )
    } else {
        let cards: String = rows
            .iter()
            .map(|r| {
                let visible = r.data.visible_rows() as i64;
                format!(
                    r#"<article class="tbe-card"><a class="tbe-card-pic" href="{BASE}{id}/">{glimpse}</a>
<div class="tbe-card-body"><div class="tbe-card-top"><a class="tbe-card-name" href="{BASE}{id}/">{name}</a><span class="chip {status_cls}">{status}</span></div>
<div class="tbe-card-meta"><span>{cols}</span><span>{rows}</span><span>Edited {updated}</span></div>
{usage}
<div class="tbe-card-actions"><a class="btn small tonal" href="{BASE}{id}/">{edit} Edit</a>
<form method="post" action="{BASE}{id}/duplicate/"><button class="btn small text" type="submit">{copy} Duplicate</button></form>
<form method="post" action="{BASE}{id}/delete/" data-confirm="Delete “{name}”?|It disappears from every page it is on. This cannot be undone."><button class="btn small text danger" type="submit">{del} Delete</button></form></div></div></article>"#,
                    id = esc(&r.id),
                    glimpse = glimpse(&r.data),
                    name = esc(&r.name),
                    status_cls = if r.is_active() { "green" } else { "" },
                    status = if r.is_active() { "Live" } else { "Draft" },
                    cols = countable(r.data.columns.len() as i64, "column"),
                    rows = countable(visible, "row"),
                    updated = esc(r.updated_at.get(..10).unwrap_or(&r.updated_at)),
                    usage = usage_line(&r.slug),
                    edit = svg("edit"),
                    copy = svg("copy"),
                    del = svg("delete"),
                )
            })
            .collect();
        format!(r#"<div class="tbe-cards rise" style="--i:2">{cards}</div>"#)
    };
    page_for_role(
        actor.role,
        "Tables",
        "tables",
        Some(&actor.user),
        &format!(
            r#"{head}{banner}
<div class="tbe-intro rise" style="--i:1"><div><b>{total}</b> {tables} · <b>{live}</b> live</div>
<div class="tbe-how"><span>{i1} Posts &amp; pages: type <kbd>/table</kbd> in the editor</span><span>{i2} Themes: <code>{{{{table "slug"}}}}</code></span><span>{i3} Page builder: the Table widget</span></div></div>
{body}"#,
            head = crate::tools::tool_head("tables", None, &format!(r#"<a class="btn" href="{BASE}new/">{} New table</a>"#, svg("add"))),
            banner = flash_banner(&q),
            total = rows.len(),
            tables = if rows.len() == 1 { "table" } else { "tables" },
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

/// A whole document for a preview frame: the table on a plain page, with the
/// stylesheet and script the site loads.
fn preview_doc(name: &str, t: &Table, dark: bool, compact: bool) -> String {
    let html = vuuut_front::tables::render(name, "preview", t, "vtb-preview");
    let body =
        if html.is_empty() { r#"<p class="pv-empty">Add a row to see the table here.</p>"#.to_string() } else { html };
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Preview</title>
<style>html{{background:{bg};color-scheme:{scheme}}}body{{margin:0;padding:{pad};font:16px/1.6 ui-sans-serif,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;color:{fg}}}main{{max-width:{max};margin:0 auto}}.vtb{{margin:0!important}}.pv-empty{{text-align:center;opacity:.6;padding:60px 0}}</style>
{assets}</head><body><main>{body}</main></body></html>"#,
        bg = if dark {
            "#111317"
        } else if compact {
            "#ffffff"
        } else {
            "#f5f6f8"
        },
        fg = if dark { "#e5e7eb" } else { "#111827" },
        scheme = if dark { "dark" } else { "light" },
        pad = if compact { "22px 22px" } else { "36px 28px 56px" },
        max = if compact { "100%" } else { "880px" },
        assets = vuuut_front::tables::asset_tags(),
    )
}

pub(crate) async fn table_new_page(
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
                r#"<label class="tbe-tpl"><input type="radio" name="template" value="{key}"{checked}><span class="tbe-tpl-pic"><iframe title="{name}" srcdoc="{doc}" loading="lazy" tabindex="-1" aria-hidden="true" scrolling="no"></iframe></span><span class="tbe-tpl-name">{name}</span><span class="tbe-tpl-about">{about}</span></label>"#,
                key = t.key,
                checked = if i == 1 { " checked" } else { "" },
                doc = esc(&preview_doc(t.name, &t.table, false, true)),
                name = esc(t.name),
                about = esc(t.about),
            )
        })
        .collect();
    page_for_role(
        actor.role,
        "New table",
        "tables",
        Some(&actor.user),
        &format!(
            r#"{head}{banner}
<form class="tbe-new rise" style="--i:1" method="post" action="{BASE}new/">
<div class="card tbe-new-name"><label class="field"><input type="text" name="name" required maxlength="120" placeholder=" " autofocus><span>Name</span></label>
<button class="btn" type="submit">{add} Create table</button></div>
<div class="section">Start from</div>
<div class="tbe-tpls">{cards}</div></form>
<div class="section rise" style="--i:2">Or bring in a spreadsheet</div>
<form class="card padded tbe-new-file rise" style="--i:2" method="post" action="{BASE}new/import/" enctype="multipart/form-data">
<div class="tbe-new-file-row"><span class="ic tint-green">{upload}</span><div><b>Excel, CSV or a table file</b><span class="muted">.xlsx, .csv, .tsv or .txt — or a .json exported from another vuuut site. The first sheet of a workbook is read.</span></div></div>
<div class="tbe-new-file-fields">
<label class="field"><input type="text" name="name" maxlength="120" placeholder=" "><span>Name (blank: the file's name)</span></label>
<input type="file" name="file" required accept=".xlsx,.csv,.tsv,.txt,.json,text/csv,text/tab-separated-values,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet,application/json">
<label class="tbe-check"><input type="checkbox" name="header" value="1" checked> The first row holds the headings</label>
<button class="btn tonal" type="submit">{upload} Import</button></div>
</form>"#,
            head = crate::tools::tool_head_back("tables", BASE, None, ""),
            banner = flash_banner(&q),
            add = svg("add"),
            upload = svg("upload"),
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

pub(crate) async fn table_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<NewForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let name = f.name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        return flash_to(&format!("{BASE}new/"), "error", "Give the table a name of up to 120 characters.");
    }
    let doc = rules::templates().into_iter().find(|t| t.key == f.template).map(|t| t.table).unwrap_or_default();
    match repo::insert(&state.db, name, "active", &doc).await {
        Ok(id) => {
            Redirect::to(&format!("{BASE}{id}/?ok=Created.+Type+into+the+grid+or+paste+from+a+spreadsheet,+then+save."))
                .into_response()
        }
        Err(e) => {
            tracing::error!("tables: create failed: {e}");
            flash_to(&format!("{BASE}new/"), "error", "The table could not be created.")
        }
    }
}

/// A new table straight from a spreadsheet file.
pub(crate) async fn table_create_from_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut mp: Multipart,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let back = format!("{BASE}new/");
    let mut name = String::new();
    let mut header = false;
    let mut file: Option<(String, Vec<u8>)> = None;
    while let Ok(Some(field)) = mp.next_field().await {
        match field.name().unwrap_or("") {
            "name" => name = field.text().await.unwrap_or_default().trim().chars().take(120).collect(),
            "header" => header = true,
            "file" => {
                let fname = field.file_name().unwrap_or("").to_string();
                match field.bytes().await {
                    Ok(b) if b.len() <= MAX_IMPORT_BYTES => file = Some((fname, b.to_vec())),
                    Ok(_) => return flash_to(&back, "error", "That file is too big to import (12 MB at most)."),
                    Err(_) => return flash_to(&back, "error", "The file did not arrive. Try again."),
                }
            }
            _ => {}
        }
    }
    let Some((fname, bytes)) = file.filter(|(_, b)| !b.is_empty()) else {
        return flash_to(&back, "error", "Choose a file to import.");
    };
    let read = match read_file(&fname, &bytes) {
        Ok(r) => r,
        Err(e) => return flash_to(&back, "error", e),
    };
    let doc = match read {
        Read::Table(t) => t,
        Read::Rows(rows) => table_from_rows(rows, header),
    };
    if name.is_empty() {
        let stem = std::path::Path::new(&fname).file_stem().and_then(|s| s.to_str()).unwrap_or("Imported table");
        name = stem.replace(['_', '-'], " ").trim().chars().take(120).collect();
        if name.is_empty() {
            name = "Imported table".into();
        }
    }
    let rows = doc.rows.len();
    match repo::insert(&state.db, &name, "active", &doc).await {
        Ok(id) => flash_to(
            &format!("{BASE}{id}/"),
            "ok",
            &format!("Imported {}. Check the column types, then save.", countable(rows as i64, "row")),
        ),
        Err(e) => {
            tracing::error!("tables: import create failed: {e}");
            flash_to(&back, "error", "The table could not be created.")
        }
    }
}

// ---------------------------------------------------------------------------
// reading data in
// ---------------------------------------------------------------------------

// Built once per import and matched straight away; boxing the table buys nothing.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub(crate) enum Read {
    Rows(Vec<Vec<String>>),
    /// A whole table exported from vuuut, settings and all.
    Table(Table),
}

/// Text in whatever encoding a spreadsheet program saved it: UTF-8 (with or
/// without a BOM), UTF-16 with a BOM, else Windows-1252.
fn decode_text(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let units: Vec<u16> = rest.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = rest.as_chunks::<2>().0.iter().map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => {
            // Windows-1252: Latin-1 with curly quotes, dashes and the euro
            // where Latin-1 has control characters.
            const HIGH: [char; 32] = [
                '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
                '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
            ];
            bytes
                .iter()
                .map(|&b| if (0x80..0xA0).contains(&b) { HIGH[(b - 0x80) as usize] } else { b as char })
                .collect()
        }
    }
}

fn zip_part(zip: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>, name: &str) -> Result<Option<String>, &'static str> {
    use std::io::Read as _;
    let mut f = match zip.by_name(name) {
        Ok(f) => f,
        Err(_) => return Ok(None),
    };
    // A zip says how big a part unpacks to, but a hostile one can lie: read
    // at most the limit whatever it says.
    if f.size() > 64 * 1024 * 1024 {
        return Err("That workbook is too big to import.");
    }
    let mut out = Vec::new();
    (&mut f).take(64 * 1024 * 1024 + 1).read_to_end(&mut out).map_err(|_| "That workbook could not be unpacked.")?;
    if out.len() > 64 * 1024 * 1024 {
        return Err("That workbook is too big to import.");
    }
    Ok(Some(String::from_utf8_lossy(&out).into_owned()))
}

fn read_xlsx(bytes: &[u8]) -> Result<Vec<Vec<String>>, &'static str> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|_| "That is not an Excel workbook (.xlsx) this can open.")?;
    let workbook = zip_part(&mut zip, "xl/workbook.xml")?.ok_or("That is not an Excel workbook (.xlsx).")?;
    let rels = zip_part(&mut zip, "xl/_rels/workbook.xml.rels")?.unwrap_or_default();
    let path = import::first_sheet_path(&workbook, &rels).unwrap_or_else(|| "xl/worksheets/sheet1.xml".into());
    let sheet = zip_part(&mut zip, &path)?.ok_or("The workbook's first sheet could not be found.")?;
    let shared = match zip_part(&mut zip, "xl/sharedStrings.xml")? {
        Some(x) => import::shared_strings(&x).map_err(|e| e.0)?,
        None => Vec::new(),
    };
    let dates = match zip_part(&mut zip, "xl/styles.xml")? {
        Some(x) => import::date_styles(&x).unwrap_or_default(),
        None => Vec::new(),
    };
    import::xlsx_sheet(&sheet, &shared, &dates).map_err(|e| e.0)
}

/// Rows (or a whole table) from a file, by its contents first and its name
/// second.
pub(crate) fn read_file(name: &str, bytes: &[u8]) -> Result<Read, &'static str> {
    let lower = name.to_ascii_lowercase();
    if bytes.starts_with(b"PK\x03\x04") {
        if lower.ends_with(".ods") || lower.ends_with(".numbers") {
            return Err("Save the sheet as .xlsx or .csv first — that format is not read here.");
        }
        return read_xlsx(bytes).map(Read::Rows);
    }
    if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return Err("That is an old Excel file (.xls). Save it as .xlsx or .csv and import that.");
    }
    let text = decode_text(bytes);
    let trimmed = text.trim_start_matches('\u{feff}').trim_start();
    if lower.ends_with(".json") || (trimmed.starts_with('{') && trimmed.contains("\"columns\"")) {
        let t: Table = serde_json::from_str(trimmed).map_err(|_| "That JSON is not a table exported from vuuut.")?;
        return Ok(Read::Table(rules::normalise(t)));
    }
    if text.trim().is_empty() {
        return Err("That file is empty.");
    }
    Ok(Read::Rows(import::delimited(&text)))
}

/// A column's type guessed from its values: all numbers, all money, all
/// dates, all pictures… Text unless every filled cell agrees.
pub(crate) fn guess_kind(values: &[&str]) -> (String, String) {
    let filled: Vec<&str> = values.iter().map(|v| v.trim()).filter(|v| !v.is_empty()).collect();
    if filled.is_empty() {
        return ("text".into(), String::new());
    }
    let all = |f: &dyn Fn(&str) -> bool| filled.iter().all(|v| f(v));
    let image = |v: &str| {
        let l = v.to_ascii_lowercase();
        (l.starts_with("https://") || l.starts_with("http://") || l.starts_with('/'))
            && [".jpg", ".jpeg", ".png", ".webp", ".gif", ".avif", ".svg"]
                .iter()
                .any(|e| l.split(['?', '#']).next().unwrap_or("").ends_with(e))
    };
    let url = |v: &str| {
        let l = v.to_ascii_lowercase();
        l.starts_with("https://") || l.starts_with("http://")
    };
    let yes_no = |v: &str| {
        matches!(v.to_lowercase().as_str(), "yes" | "no" | "y" | "n" | "true" | "false" | "✓" | "✗" | "✔" | "x" | "-")
    };
    let plain_number = |v: &str| v.replace([',', ' '], "").parse::<f64>().is_ok();
    if all(&image) {
        return ("image".into(), String::new());
    }
    if all(&url) {
        return ("link".into(), String::new());
    }
    if all(&yes_no) && filled.iter().any(|v| v.chars().any(|c| c.is_alphabetic() || !c.is_ascii())) {
        return ("check".into(), String::new());
    }
    if all(&|v: &str| v.ends_with('%') && plain_number(v.trim_end_matches('%').trim())) {
        return ("percent".into(), String::new());
    }
    for sym in ["$", "€", "£", "¥", "₹", "৳", "₩", "₦", "R$", "CHF "] {
        if all(&|v: &str| {
            let v = v.trim_start_matches('-');
            v.starts_with(sym) && plain_number(v[sym.len()..].trim())
        }) {
            return ("currency".into(), sym.trim().to_string());
        }
    }
    if all(&plain_number) {
        return ("number".into(), String::new());
    }
    if all(&|v: &str| rules::date_key(v).is_some_and(|k| k.len() >= 10)) {
        return ("date".into(), String::new());
    }
    ("text".into(), String::new())
}

/// The columns for imported rows: headings from the first row (or "Column
/// N"), types guessed from the values. Money columns lose the symbol from
/// their cells — it becomes the column's prefix.
pub(crate) fn columns_for(rows: &mut Vec<Vec<String>>, header: bool) -> Vec<Column> {
    let width = rows.iter().map(Vec::len).max().unwrap_or(0).clamp(1, rules::MAX_COLS);
    let names: Vec<String> = if header && !rows.is_empty() { rows.remove(0) } else { Vec::new() };
    (0..width)
        .map(|i| {
            let values: Vec<&str> = rows.iter().map(|r| r.get(i).map(String::as_str).unwrap_or("")).collect();
            let (kind, prefix) = guess_kind(&values);
            if kind == "currency" && !prefix.is_empty() {
                for r in rows.iter_mut() {
                    if let Some(c) = r.get_mut(i) {
                        let neg = c.trim().starts_with('-');
                        let v = c.trim().trim_start_matches('-').trim_start_matches(prefix.as_str()).trim().to_string();
                        *c = if neg { format!("-{v}") } else { v };
                    }
                }
            }
            Column {
                id: format!("c{}", i + 1),
                name: names.get(i).map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| {
                    if header {
                        String::new()
                    } else {
                        format!("Column {}", i + 1)
                    }
                }),
                kind,
                prefix,
                ..Column::default()
            }
        })
        .collect()
}

pub(crate) fn table_from_rows(mut rows: Vec<Vec<String>>, header: bool) -> Table {
    let columns = columns_for(&mut rows, header);
    let t = Table {
        columns,
        rows: rows.into_iter().map(|cells| Row { cells, ..Row::default() }).collect(),
        ..Table::default()
    };
    let mut t = rules::normalise(t);
    t.features.header = header || t.columns.iter().any(|c| !c.name.is_empty());
    if t.rows.len() > 15 {
        t.features.search = true;
        t.features.page_size = 25;
    }
    t
}

fn public_ip(ip: std::net::IpAddr) -> bool {
    use std::net::IpAddr;
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, ..] = ip.octets();
            !ip.is_private()
                && !ip.is_loopback()
                && !ip.is_link_local()
                && !ip.is_unspecified()
                && !ip.is_multicast()
                && !ip.is_broadcast()
                && !ip.is_documentation()
                && a != 0
                && a < 224
                && !(a == 100 && (64..128).contains(&b))
        }
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(v4) => public_ip(IpAddr::V4(v4)),
            None => {
                !ip.is_loopback()
                    && !ip.is_unspecified()
                    && !ip.is_multicast()
                    && !ip.is_unique_local()
                    && !ip.is_unicast_link_local()
                    && ip.segments()[0] != 0
                    && !(ip.segments()[0] == 0x2001 && ip.segments()[1] == 0xdb8)
            }
        },
    }
}

/// A Google Sheets address as the CSV of that sheet: an editing or viewing
/// link becomes its export link (the sheet must be shared with anyone who
/// has the link, or published). Other addresses are left as they are.
pub(crate) fn sheet_csv_url(url: &str) -> String {
    let Ok(u) = reqwest::Url::parse(url.trim()) else { return url.trim().to_string() };
    if u.host_str() != Some("docs.google.com") {
        return url.trim().to_string();
    }
    let path = u.path();
    let Some(rest) = path.strip_prefix("/spreadsheets/d/") else { return url.trim().to_string() };
    let id = rest.split('/').next().unwrap_or("");
    if id == "e" || path.contains("/pub") {
        // a "Publish to web" link: ask for CSV
        let mut u = u.clone();
        let pairs: Vec<(String, String)> =
            u.query_pairs().filter(|(k, _)| k != "output").map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
        u.query_pairs_mut().clear().extend_pairs(pairs).append_pair("output", "csv");
        return u.to_string();
    }
    let gid = u
        .fragment()
        .and_then(|f| f.split('&').find_map(|p| p.strip_prefix("gid=")))
        .map(str::to_string)
        .or_else(|| u.query_pairs().find(|(k, _)| k == "gid").map(|(_, v)| v.into_owned()))
        .filter(|g| g.chars().all(|c| c.is_ascii_digit()));
    let id: String = id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    match gid {
        Some(g) => format!("https://docs.google.com/spreadsheets/d/{id}/export?format=csv&gid={g}"),
        None => format!("https://docs.google.com/spreadsheets/d/{id}/export?format=csv"),
    }
}

/// Fetch a CSV (or an .xlsx) from a public HTTPS address. See the module
/// docs for the rules.
pub(crate) async fn fetch(url: &str) -> Result<(String, Vec<u8>), String> {
    let mut current = reqwest::Url::parse(url.trim()).map_err(|_| "That is not a web address.".to_string())?;
    for _ in 0..5 {
        if current.scheme() != "https" || !current.username().is_empty() || current.password().is_some() {
            return Err("Only https:// addresses can be imported.".into());
        }
        let host = current.host_str().ok_or("That address has no host.")?.to_string();
        let port = current.port_or_known_default().unwrap_or(443);
        let addrs: Vec<std::net::SocketAddr> =
            tokio::time::timeout(std::time::Duration::from_secs(5), tokio::net::lookup_host((host.as_str(), port)))
                .await
                .map_err(|_| "Looking up that address took too long.".to_string())?
                .map_err(|_| "That address could not be found.".to_string())?
                .collect();
        if addrs.is_empty() || addrs.iter().any(|a| !public_ip(a.ip())) {
            return Err("That address is not on the public internet.".into());
        }
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(&host, &addrs)
            .user_agent(vuuut_core::user_agent("table import"))
            .build()
            .map_err(|_| "The import could not start.".to_string())?;
        let mut resp =
            client.get(current.clone()).send().await.map_err(|_| "That address did not answer.".to_string())?;
        if resp.status().is_redirection() {
            let loc = resp
                .headers()
                .get(header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or("That address redirected nowhere.")?;
            current = current.join(loc).map_err(|_| "That address redirected somewhere unreadable.".to_string())?;
            continue;
        }
        if !resp.status().is_success() {
            return Err(match resp.status().as_u16() {
                401 | 403 => "That sheet is not shared publicly. In Google Sheets, share it with “Anyone with the link”, or use File → Share → Publish to web → CSV.".into(),
                404 => "Nothing was found at that address.".into(),
                s => format!("That address answered with an error ({s})."),
            });
        }
        let ctype =
            resp.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
        let mut body = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(|_| "The download broke off.".to_string())? {
            body.extend_from_slice(&chunk);
            if body.len() > MAX_IMPORT_BYTES {
                return Err("That file is too big to import (12 MB at most).".into());
            }
        }
        if ctype.contains("text/html") {
            return Err("That address is a web page, not a spreadsheet. For Google Sheets, use File → Share → Publish to web and choose CSV, or share the sheet with anyone who has the link.".into());
        }
        let name = current.path_segments().and_then(|mut s| s.next_back().map(str::to_string)).unwrap_or_default();
        let name = if ctype.contains("spreadsheetml") { format!("{name}.xlsx") } else { name };
        return Ok((name, body));
    }
    Err("That address redirected too many times.".into())
}

/// `POST /vuuut/tables/{id}/import/` — rows from a file, pasted text or an
/// address, for the editor to put into the grid. Nothing is saved here.
pub(crate) async fn table_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    mut mp: Multipart,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return json_error(StatusCode::NOT_FOUND, "That table does not exist.");
    }
    let mut header = false;
    let mut text = String::new();
    let mut url = String::new();
    let mut file: Option<(String, Vec<u8>)> = None;
    while let Ok(Some(field)) = mp.next_field().await {
        match field.name().unwrap_or("") {
            "header" => header = field.text().await.unwrap_or_default() == "1",
            "text" => text = field.text().await.unwrap_or_default(),
            "url" => url = field.text().await.unwrap_or_default(),
            "file" => {
                let fname = field.file_name().unwrap_or("").to_string();
                match field.bytes().await {
                    Ok(b) if b.len() <= MAX_IMPORT_BYTES => file = Some((fname, b.to_vec())),
                    Ok(_) => {
                        return json_error(
                            StatusCode::PAYLOAD_TOO_LARGE,
                            "That file is too big to import (12 MB at most).",
                        )
                    }
                    Err(_) => return json_error(StatusCode::BAD_REQUEST, "The file did not arrive. Try again."),
                }
            }
            _ => {}
        }
    }
    let mut source = String::new();
    let read = if let Some((name, bytes)) = file.filter(|(_, b)| !b.is_empty()) {
        read_file(&name, &bytes).map_err(str::to_string)
    } else if !url.trim().is_empty() {
        let target = sheet_csv_url(&url);
        match fetch(&target).await {
            Ok((name, bytes)) => {
                source = url.trim().chars().take(2000).collect();
                read_file(&name, &bytes).map_err(str::to_string)
            }
            Err(e) => Err(e),
        }
    } else if !text.trim().is_empty() {
        Ok(Read::Rows(import::delimited(&text)))
    } else {
        Err("Choose a file, paste some rows, or give an address.".to_string())
    };
    match read {
        Err(e) => json_error(StatusCode::UNPROCESSABLE_ENTITY, &e),
        Ok(Read::Table(t)) => axum::Json(serde_json::json!({"table": t})).into_response(),
        Ok(Read::Rows(mut rows)) => {
            if rows.is_empty() {
                return json_error(StatusCode::UNPROCESSABLE_ENTITY, "No rows were found in that.");
            }
            let columns = columns_for(&mut rows, header);
            axum::Json(serde_json::json!({"columns": columns, "rows": rows, "source": source, "importedAt": vuuut_core::dates::now_db()})).into_response()
        }
    }
}

// ---------------------------------------------------------------------------
// the editor
// ---------------------------------------------------------------------------

fn editor_meta(id: &str) -> serde_json::Value {
    let pairs = |list: &[(&str, &str)]| list.iter().map(|(v, l)| serde_json::json!([v, l])).collect::<Vec<_>>();
    serde_json::json!({
        "kinds": pairs(rules::KINDS),
        "aligns": pairs(rules::ALIGNS),
        "hides": pairs(rules::HIDES),
        "rowKinds": pairs(rules::ROW_KINDS),
        "themes": pairs(rules::THEMES),
        "densities": pairs(rules::DENSITIES),
        "sizes": pairs(rules::SIZES),
        "fonts": pairs(rules::FONTS),
        "widths": pairs(rules::WIDTHS),
        "positions": pairs(rules::POSITIONS),
        "modes": pairs(rules::MODES),
        "breaks": pairs(rules::BREAKS),
        "pageSizes": rules::PAGE_SIZES,
        "maxRows": rules::MAX_ROWS,
        "maxCols": rules::MAX_COLS,
        "previewUrl": vuuut_core::url::base(&format!("{BASE}{id}/preview/")),
        "importUrl": vuuut_core::url::base(&format!("{BASE}{id}/import/")),
        "exportCsv": vuuut_core::url::base(&format!("{BASE}{id}/export.csv")),
        "exportJson": vuuut_core::url::base(&format!("{BASE}{id}/export.json")),
    })
}

pub(crate) async fn table_edit_page(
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
        return not_found_page_for(actor.role, &actor.user, "That table does not exist.");
    }
    let Some(row) = repo::find(&state.db, &id).await.ok().flatten() else {
        return not_found_page_for(actor.role, &actor.user, "That table does not exist. It may have been deleted.");
    };
    let json = serde_json::to_string(&row.data).unwrap_or_else(|_| "{}".into());
    let mut meta = editor_meta(&row.id);
    meta["unsplash"] = crate::editor::unsplash_headers(&state);
    let preview = preview_doc(&row.name, &row.data, false, false);
    page_for_role(
        actor.role,
        &format!("{} · Table", row.name),
        "tables",
        Some(&actor.user),
        &format!(
            r#"{head}{banner}
<form id="tbe-form" class="tbe" method="post" action="{BASE}{id}/">
<input type="hidden" name="data" id="tbe-data" value="{json}">
<div class="tbe-top card rise" style="--i:1">
<label class="field tbe-name"><input type="text" name="name" value="{name}" required maxlength="120" placeholder=" "><span>Name</span></label>
<label class="field tbe-slug"><input type="text" name="slug" value="{slug}" maxlength="80" pattern="[a-z0-9\-]+" title="Lower-case letters, digits and hyphens" placeholder=" "><span>Theme handle</span></label>
<label class="field fixed tbe-status"><select name="status">{status}</select><span>Status</span>{caret}</label>
</div>
<div id="tbe" class="tbe-app rise" style="--i:2" data-meta="{meta}" data-preview="{preview}">
<noscript><div class="card padded"><p class="muted">The table editor needs JavaScript. You can still edit the table's document directly — it is checked and cleaned when you save.</p>
<textarea name="data_raw" rows="24" class="tbe-raw">{json}</textarea></div></noscript>
</div>
<div class="card tbe-embed rise" style="--i:3"><div class="section">Show it on the site</div>
<div class="tbe-embed-row"><span>{posts} In a post or page</span><p>In the editor, press <kbd>+</kbd> or type <kbd>/table</kbd>, then choose <b>{name}</b>.</p></div>
<div class="tbe-embed-row"><span>{code} In a theme template</span><p><code class="tbe-copy" data-copy>{{{{table "{slug}"}}}}</code></p></div>
<div class="tbe-embed-row"><span>{layout} In the page builder</span><p>Add the <b>Table</b> widget and pick <b>{name}</b>.</p></div>
</div>
</form>
<script src="{assets}/unsplash-picker.js" defer></script>
<script src="{assets}/media-picker.js?v={mp}" defer></script>
<script src="{assets}/tables-editor.js?v={hash}" defer></script>"#,
            mp = crate::asset_hash(include_str!("../assets/media-picker.js")),
            head = crate::tools::tool_head_back(
                "tables",
                BASE,
                Some("tbe-form"),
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
/// table at all.
fn posted_doc(data: &str, raw: &str) -> Option<Table> {
    let text = if raw.trim().is_empty() { data } else { raw };
    serde_json::from_str::<Table>(text).ok().map(rules::normalise)
}

pub(crate) async fn table_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<SaveForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(BASE, "error", "That table does not exist.");
    }
    let here = format!("{BASE}{id}/");
    let name = f.name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        return flash_to(&here, "error", "Give the table a name of up to 120 characters.");
    }
    let Some(doc) = posted_doc(&f.data, &f.data_raw) else {
        return flash_to(&here, "error", "The table could not be read, so nothing was saved.");
    };
    let status = if f.status == "draft" { "draft" } else { "active" };
    let slug = rules::slugify(if f.slug.trim().is_empty() { name } else { f.slug.trim() });
    match repo::update(&state.db, &id, name, &slug, status, &doc).await {
        Ok(()) => flash_to(&here, "ok", "Saved. Every page showing this table now shows the new version."),
        Err(e) => {
            tracing::error!("tables: save failed: {e}");
            flash_to(&here, "error", "The table could not be saved.")
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct PreviewForm {
    name: String,
    data: String,
    dark: String,
}

pub(crate) async fn table_preview(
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
    let name = if f.name.trim().is_empty() { "Table".to_string() } else { f.name.trim().chars().take(120).collect() };
    ([(header::CACHE_CONTROL, "no-store")], Html(preview_doc(&name, &doc, f.dark == "1", false))).into_response()
}

pub(crate) async fn table_export(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, file)): Path<(String, String)>,
) -> Response {
    if let Err(r) = guard(&state, &headers, false).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(row) = repo::find(&state.db, &id).await.ok().flatten() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let (ctype, body, ext) = match file.as_str() {
        "export.csv" => ("text/csv; charset=utf-8", vuuut_front::tables::csv(&row.data), "csv"),
        "export.json" => ("application/json", serde_json::to_string_pretty(&row.data).unwrap_or_default(), "json"),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    (
        [
            (header::CONTENT_TYPE, ctype.to_string()),
            (header::CONTENT_DISPOSITION, format!(r#"attachment; filename="{}.{ext}""#, row.slug)),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        body,
    )
        .into_response()
}

pub(crate) async fn table_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(BASE, "error", "That table does not exist.");
    }
    match repo::duplicate(&state.db, &id).await {
        Ok(Some(new_id)) => {
            Redirect::to(&format!("{BASE}{new_id}/?ok=Copied.+The+copy+is+a+draft+until+you+make+it+live."))
                .into_response()
        }
        Ok(None) => flash_to(BASE, "error", "That table does not exist."),
        Err(e) => {
            tracing::error!("tables: duplicate failed: {e}");
            flash_to(BASE, "error", "The table could not be copied.")
        }
    }
}

pub(crate) async fn table_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(BASE, "error", "That table does not exist.");
    }
    match repo::delete(&state.db, &id).await {
        Ok(()) => flash_to(BASE, "ok", "Deleted. It no longer shows on any page."),
        Err(e) => {
            tracing::error!("tables: delete failed: {e}");
            flash_to(BASE, "error", "The table could not be deleted.")
        }
    }
}

/// What the post editor's Table card lists: names, sizes and a glimpse of
/// the first rows as plain text — never markup.
pub async fn editor_choices(state: &AppState) -> serde_json::Value {
    let rows = repo::list(&state.db).await.unwrap_or_default();
    serde_json::Value::Array(
        rows.iter()
            .map(|r| {
                let cols = r.data.columns.len().min(4);
                let head: Vec<String> = r.data.columns.iter().take(cols).map(|c| plain(&c.name)).collect();
                let body: Vec<Vec<String>> = r
                    .data
                    .rows
                    .iter()
                    .filter(|x| x.kind != "hidden" && x.kind != "group")
                    .take(3)
                    .map(|x| x.cells.iter().take(cols).map(|c| plain(c)).collect())
                    .collect();
                serde_json::json!({
                    "id": r.id,
                    "slug": r.slug,
                    "name": r.name,
                    "active": r.is_active(),
                    "cols": r.data.columns.len(),
                    "rows": r.data.visible_rows(),
                    "accent": r.data.style.accent,
                    "theme": r.data.style.theme,
                    "header": if r.data.features.header { head } else { Vec::new() },
                    "body": body,
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_types_are_guessed_from_their_values() {
        assert_eq!(guess_kind(&["1", "2,400", "", "3.5"]).0, "number");
        assert_eq!(guess_kind(&["$12", "$1,200.50", "-$3"]), ("currency".into(), "$".into()));
        assert_eq!(guess_kind(&["12%", "4.5 %"]).0, "percent");
        assert_eq!(guess_kind(&["2026-12-05", "5 December 2026"]).0, "date");
        assert_eq!(guess_kind(&["https://x.test/a.jpg?w=2", "/content/images/b.png"]).0, "image");
        assert_eq!(guess_kind(&["https://x.test/", "https://y.test/page"]).0, "link");
        assert_eq!(guess_kind(&["yes", "no", "Yes"]).0, "check");
        assert_eq!(guess_kind(&["1", "0"]).0, "number", "digits alone are numbers, not ticks");
        assert_eq!(guess_kind(&["apple", "2"]).0, "text");
    }

    #[test]
    fn money_columns_take_the_symbol_as_their_prefix() {
        let t = table_from_rows(
            vec![
                vec!["Item".into(), "Price".into()],
                vec!["Tea".into(), "£3.50".into()],
                vec!["Cake".into(), "-£1".into()],
            ],
            true,
        );
        assert_eq!(t.columns[1].kind, "currency");
        assert_eq!(t.columns[1].prefix, "£");
        assert_eq!(t.rows[0].cells[1], "3.50");
        assert_eq!(t.rows[1].cells[1], "-1");
        assert_eq!(t.columns[0].name, "Item");
    }

    #[test]
    fn google_sheets_links_become_csv_exports() {
        assert_eq!(
            sheet_csv_url("https://docs.google.com/spreadsheets/d/abc_123-X/edit#gid=42"),
            "https://docs.google.com/spreadsheets/d/abc_123-X/export?format=csv&gid=42"
        );
        assert_eq!(
            sheet_csv_url("https://docs.google.com/spreadsheets/d/abc/edit?usp=sharing"),
            "https://docs.google.com/spreadsheets/d/abc/export?format=csv"
        );
        assert!(sheet_csv_url("https://docs.google.com/spreadsheets/d/e/2PACX/pubhtml?gid=0&single=true")
            .ends_with("output=csv"));
        assert_eq!(sheet_csv_url("https://example.com/data.csv"), "https://example.com/data.csv");
    }

    #[test]
    fn private_addresses_are_not_fetched() {
        for ip in [
            "127.0.0.1",
            "10.0.0.8",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "::1",
            "fc00::1",
            "::ffff:127.0.0.1",
        ] {
            assert!(!public_ip(ip.parse().unwrap()), "{ip}");
        }
        assert!(public_ip("1.1.1.1".parse().unwrap()));
    }

    #[tokio::test]
    async fn only_https_is_fetched() {
        assert!(fetch("http://example.com/a.csv").await.unwrap_err().contains("https"));
        assert!(fetch("https://127.0.0.1/a.csv").await.unwrap_err().contains("public"));
    }

    #[test]
    fn files_are_read_by_their_contents() {
        assert!(matches!(read_file("a.csv", b"a,b\n1,2"), Ok(Read::Rows(r)) if r.len() == 2));
        assert!(read_file("old.xls", &[0xD0, 0xCF, 0x11, 0xE0, 0, 0]).unwrap_err().contains(".xlsx"));
        assert!(matches!(
            read_file("t.json", serde_json::to_string(&Table::default()).unwrap().as_bytes()),
            Ok(Read::Table(_))
        ));
        // Windows-1252 text from an old spreadsheet program
        let Ok(Read::Rows(r)) = read_file("w.csv", b"Price\n\x80 5") else { panic!() };
        assert_eq!(r[1][0], "€ 5");
    }

    #[test]
    fn a_posted_document_is_normalised() {
        let doc = posted_doc(r#"{"columns":[{"name":"A","kind":"evil"}],"rows":[{"cells":["x","y"]}]}"#, "").unwrap();
        assert_eq!(doc.columns[0].kind, "text");
        assert_eq!(doc.rows[0].cells.len(), 1);
        assert!(posted_doc("nope", "").is_none());
    }
}
