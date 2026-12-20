//! Tools → Tables: the public half.
//!
//! A post, a page, a theme template (`{{table "price-list"}}`) or a
//! page-builder layout never holds a table, only a placeholder naming one —
//! `vuuut_core::tables::placeholder`. [`expand_html`] runs over every page
//! this site renders and swaps each placeholder for the table as it is
//! *now*: editing a table updates every page it is on, a draft shows
//! nowhere, and a deleted one disappears everywhere at once.
//!
//! The markup comes from `vuuut_core::tables::render`, the same function the
//! admin's preview calls; it is complete without a script. The runtime
//! (`assets/tables.{css,js}`, served under a hash of both so they can be
//! cached for good) adds sorting, search, pages and the + of collapsed
//! columns.
//!
//! `/tables/{slug}.csv` is the visitor download, answered only for a live
//! table whose owner switched downloads on. Cells that a spreadsheet would
//! run as a formula are defused with a leading apostrophe.

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use std::collections::HashMap;
use std::sync::LazyLock;
use vuuut_api::AppState;
use vuuut_core::tables::{self as rules, RenderOpts, Table};
use vuuut_db::repos;

static CSS: &str = include_str!("../assets/tables.css");
static JS: &str = include_str!("../assets/tables.js");

static PLACEHOLDER: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r#"<div class="kg-card kg-table-card" data-table="([a-z0-9-]{1,80})"></div>"#).expect("pattern")
});

fn version() -> &'static str {
    static V: LazyLock<String> = LazyLock::new(|| {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(CSS.as_bytes());
        h.update(JS.as_bytes());
        let hex = format!("{:x}", h.finalize());
        hex[..12].to_string()
    });
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/tables/assets/{v}/tables.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/tables.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/tables/assets/{v}/tables.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/tables.js"),
                )
                    .into_response()
            }),
        )
        .route("/tables/{file}", get(download))
}

/// The stylesheet and script, as tags. Added once per page, before the first
/// table, so it is styled from its first paint.
pub fn asset_tags() -> String {
    format!(
        r#"<link rel="stylesheet" href="{css}"><script defer src="{js}"></script>"#,
        css = rules::esc(&vuuut_core::url::base(&format!("/tables/assets/{}/tables.css", version()))),
        js = rules::esc(&vuuut_core::url::base(&format!("/tables/assets/{}/tables.js", version()))),
    )
}

/// One table as HTML.
pub fn render(name: &str, slug: &str, data: &Table, dom_id: &str) -> String {
    let download_url = data.features.download.then(|| vuuut_core::url::base(&format!("/tables/{slug}.csv")));
    rules::render(data, &RenderOpts { dom_id, label: name, download_url })
}

/// Swap every table placeholder in `html` for its table. Cheap when there
/// are none: one substring test.
pub async fn expand_html(state: &AppState, html: String) -> String {
    if !html.contains("kg-table-card") || !PLACEHOLDER.is_match(&html) {
        return html;
    }
    let handles: Vec<String> = PLACEHOLDER.captures_iter(&html).map(|c| c[1].to_string()).collect();
    let mut found: HashMap<String, Option<(String, String, Table)>> = HashMap::new();
    let mut rendered: Vec<String> = Vec::with_capacity(handles.len());
    for (n, handle) in handles.iter().enumerate() {
        if !found.contains_key(handle) {
            let row = repos::tables::find_by_handle(&state.db, handle).await.ok().flatten();
            found.insert(handle.clone(), row.filter(|r| r.is_active()).map(|r| (r.name, r.slug, r.data)));
        }
        let Some((name, slug, data)) = &found[handle] else {
            rendered.push(String::new());
            continue;
        };
        // Random as well as counted: a page-builder layout is expanded before
        // the theme page around it, and both passes count from one.
        let dom_id = format!("vtb-{}{}", vuuut_core::ids::random_hex(4), n + 1);
        rendered.push(render(name, slug, data, &dom_id));
    }
    let mut assets_added = html.contains("/tables/assets/");
    let mut i = 0usize;
    PLACEHOLDER
        .replace_all(&html, |_: &regex::Captures<'_>| {
            let out = rendered.get(i).cloned().unwrap_or_default();
            i += 1;
            if out.is_empty() || assets_added {
                return out;
            }
            assets_added = true;
            format!("{}{out}", asset_tags())
        })
        .into_owned()
}

/// A spreadsheet cell: quoted when it must be, and never a formula.
fn csv_cell(v: &str) -> String {
    // A plain number (-5, +3.2) is data, not a formula.
    let number = v.trim().parse::<f64>().is_ok();
    let v = if !number && v.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{v}") } else { v.to_string() };
    if v.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v
    }
}

pub fn csv(t: &Table) -> String {
    let mut out = String::from("\u{feff}");
    for row in rules::to_csv_rows(t) {
        out.push_str(&row.iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    out
}

async fn download(State(state): State<AppState>, Path(file): Path<String>) -> Response {
    let Some(slug) = file.strip_suffix(".csv").filter(|s| rules::is_handle(s)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match repos::tables::find_by_handle(&state.db, slug).await.ok().flatten() {
        Some(row) if row.is_active() && row.data.features.download => (
            [
                (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
                (header::CONTENT_DISPOSITION, format!(r#"attachment; filename="{}.csv""#, row.slug)),
                (header::CACHE_CONTROL, "public, max-age=60".to_string()),
            ],
            csv(&row.data),
        )
            .into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_csv_cell_is_quoted_and_never_a_formula() {
        assert_eq!(csv_cell("plain"), "plain");
        assert_eq!(csv_cell("a,b"), "\"a,b\"");
        assert_eq!(csv_cell("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_cell("=HYPERLINK(\"x\")"), "\"'=HYPERLINK(\"\"x\"\")\"");
        assert_eq!(csv_cell("-5"), "-5");
        assert_eq!(csv_cell("-2+3"), "'-2+3");
    }
}
