//! Tools → Tables: the rules and the renderer.
//!
//! A table is one JSON document ([`Table`]): its columns (each with a type
//! that decides how a cell is shown, aligned and sorted), its rows of cells,
//! what visitors can do with it (sort, search, page through, download), how
//! it looks, and how it behaves on a small screen. [`normalise`] is the one
//! way a document is made safe to store; [`render`] the one way it becomes
//! HTML — the admin's preview and the site both call it.
//!
//! ## Cells
//!
//! A text cell may hold a little HTML — bold, italics, links, line breaks,
//! lists — which goes through `comments::sanitize_rich_html` when it is
//! drawn, never when it is stored, so a stricter sanitizer later applies to
//! every table at once. The other column types read the cell as data:
//!
//! * any text cell — `[[Label | url]]` is a button
//! * `image` — `url` or `url | alt text`
//! * `link`, `button` — `url` or `Label | url`
//! * `rating` — `4.5` or `4.5/5`, out of five
//! * `check` — yes / no / partly (and ✓ ✗ 1 0 true false…); anything else
//!   shows as written
//! * `badge` — `text` or `text | #colour`
//! * `progress` — a number from 0 to 100
//! * `number`, `currency`, `percent`, `date` — shown as typed, sorted by
//!   their value
//!
//! ## Merged cells
//!
//! As in TablePress: a cell holding exactly `#colspan#` joins the cell to its
//! left, `#rowspan#` the cell above. Merging turns sorting off for that table
//! (a sorted table cannot keep cells that span rows).
//!
//! ## Where a table is shown
//!
//! Pages never hold a table, only [`placeholder`] naming it; the site swaps
//! it for the table as it is now (`vuuut_front::tables`).

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub use crate::sliders::{colour, safe_link, safe_media, slugify};

pub const MAX_COLS: usize = 40;
pub const MAX_ROWS: usize = 3000;
pub const MAX_CELL: usize = 4000;
pub const COLSPAN: &str = "#colspan#";
pub const ROWSPAN: &str = "#rowspan#";

pub const KINDS: &[(&str, &str)] = &[
    ("text", "Text"),
    ("number", "Number"),
    ("currency", "Money"),
    ("percent", "Percent"),
    ("date", "Date"),
    ("image", "Image"),
    ("link", "Link"),
    ("button", "Button"),
    ("rating", "Star rating"),
    ("check", "Yes / no"),
    ("badge", "Badge"),
    ("progress", "Progress bar"),
];
pub const ALIGNS: &[(&str, &str)] =
    &[("auto", "Automatic"), ("left", "Left"), ("center", "Centre"), ("right", "Right")];
pub const HIDES: &[(&str, &str)] =
    &[("", "Always shown"), ("phone", "Hide on small screens"), ("tablet", "Hide on small and medium screens")];
pub const ROW_KINDS: &[(&str, &str)] =
    &[("", "Normal"), ("highlight", "Highlighted"), ("group", "Group heading"), ("hidden", "Hidden")];
pub const THEMES: &[(&str, &str)] = &[
    ("clean", "Clean"),
    ("striped", "Striped"),
    ("bordered", "Grid lines"),
    ("minimal", "Minimal"),
    ("soft", "Soft cards"),
    ("bold", "Bold header"),
    ("paper", "Editorial"),
    ("midnight", "Midnight"),
];
pub const DENSITIES: &[(&str, &str)] = &[("compact", "Compact"), ("normal", "Comfortable"), ("roomy", "Roomy")];
pub const SIZES: &[(&str, &str)] = &[("s", "Small"), ("m", "Medium"), ("l", "Large")];
pub const FONTS: &[(&str, &str)] =
    &[("inherit", "Same as the site"), ("sans", "Sans-serif"), ("serif", "Serif"), ("mono", "Monospace")];
pub const WIDTHS: &[(&str, &str)] = &[
    ("full", "Full width of the column"),
    ("auto", "As wide as the content"),
    ("wide", "Wide — breaks out of the text"),
];
pub const POSITIONS: &[(&str, &str)] = &[("left", "Left"), ("center", "Centre")];
pub const MODES: &[(&str, &str)] = &[
    ("scroll", "Scroll sideways"),
    ("stack", "Stack rows into cards"),
    ("collapse", "Collapse columns behind a +"),
    ("none", "Squeeze to fit"),
];
/// Measured on the space the table has, not the screen: a table in a
/// narrow builder column stacks on a desktop too.
pub const BREAKS: &[(&str, &str)] = &[
    ("phone", "When it has under 640px — phones, sidebars"),
    ("tablet", "When it has under 900px — tablets, and most post columns"),
];
pub const PAGE_SIZES: &[i64] = &[0, 5, 10, 25, 50, 100];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Table {
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
    pub features: Features,
    pub style: Style,
    pub responsive: Responsive,
    pub source: Source,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Column {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub align: String,
    pub hide: String,
    /// Pixels; 0 is automatic.
    pub width: i64,
    pub sortable: bool,
    pub prefix: String,
    pub suffix: String,
    /// Picked out — the recommended plan in a comparison.
    pub highlight: bool,
    pub nowrap: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Row {
    pub id: String,
    pub cells: Vec<String>,
    /// `""`, `highlight`, `group` or `hidden`.
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Features {
    pub header: bool,
    pub footer: bool,
    /// The first column's cells are headers for their rows.
    pub row_header: bool,
    pub caption: String,
    pub note: String,
    pub sort: bool,
    /// A column id; empty is the order as typed.
    pub default_sort: String,
    pub default_dir: String,
    pub search: bool,
    pub search_placeholder: String,
    pub page_size: i64,
    pub hover: bool,
    pub sticky_header: bool,
    pub sticky_first: bool,
    /// Pixels; with a sticky header the table scrolls inside this height.
    pub max_height: i64,
    pub download: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Style {
    pub theme: String,
    pub accent: String,
    pub header_bg: String,
    pub header_fg: String,
    pub stripe: String,
    pub border: String,
    pub text: String,
    pub bg: String,
    pub density: String,
    pub size: String,
    pub font: String,
    pub radius: i64,
    pub width: String,
    pub position: String,
    pub shadow: bool,
    pub caps: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Responsive {
    pub mode: String,
    pub at: String,
}

/// Where the data was imported from, so it can be fetched again.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Source {
    pub url: String,
    pub imported_at: String,
}

impl Default for Column {
    fn default() -> Self {
        Column {
            id: String::new(),
            name: String::new(),
            kind: "text".into(),
            align: "auto".into(),
            hide: String::new(),
            width: 0,
            sortable: true,
            prefix: String::new(),
            suffix: String::new(),
            highlight: false,
            nowrap: false,
        }
    }
}

impl Default for Features {
    fn default() -> Self {
        Features {
            header: true,
            footer: false,
            row_header: false,
            caption: String::new(),
            note: String::new(),
            sort: true,
            default_sort: String::new(),
            default_dir: "asc".into(),
            search: false,
            search_placeholder: String::new(),
            page_size: 0,
            hover: true,
            sticky_header: false,
            sticky_first: false,
            max_height: 0,
            download: false,
        }
    }
}

impl Default for Style {
    fn default() -> Self {
        Style {
            theme: "clean".into(),
            accent: String::new(),
            header_bg: String::new(),
            header_fg: String::new(),
            stripe: String::new(),
            border: String::new(),
            text: String::new(),
            bg: String::new(),
            density: "normal".into(),
            size: "m".into(),
            font: "inherit".into(),
            radius: 12,
            width: "full".into(),
            position: "center".into(),
            shadow: false,
            caps: false,
        }
    }
}

impl Default for Responsive {
    fn default() -> Self {
        Responsive { mode: "scroll".into(), at: "phone".into() }
    }
}

impl Default for Table {
    fn default() -> Self {
        let columns: Vec<Column> = ["Name", "Detail", "Value"]
            .iter()
            .enumerate()
            .map(|(i, n)| Column { id: format!("c{}", i + 1), name: n.to_string(), ..Column::default() })
            .collect();
        let rows =
            (1..=3).map(|i| Row { id: format!("r{i}"), cells: vec![String::new(); 3], kind: String::new() }).collect();
        Table {
            columns,
            rows,
            features: Features::default(),
            style: Style::default(),
            responsive: Responsive::default(),
            source: Source::default(),
        }
    }
}

impl Table {
    /// Whether any cell is merged into a neighbour.
    pub fn has_merges(&self) -> bool {
        self.rows.iter().any(|r| r.kind != "hidden" && r.cells.iter().any(|c| c == COLSPAN || c == ROWSPAN))
    }
    /// Rows a visitor sees (not hidden), group headings included.
    pub fn visible_rows(&self) -> usize {
        self.rows.iter().filter(|r| r.kind != "hidden" && r.kind != "group").count()
    }
}

// ---------------------------------------------------------------------------
// normalising
// ---------------------------------------------------------------------------

fn pick(v: &str, list: &[(&str, &str)], default: &str) -> String {
    if list.iter().any(|(k, _)| *k == v) {
        v.to_string()
    } else {
        default.to_string()
    }
}

fn cap(v: &str, n: usize) -> String {
    let v: String = v.chars().filter(|c| !c.is_control() || *c == '\n' || *c == '\t').collect();
    v.chars().take(n).collect()
}

fn line(v: &str, n: usize) -> String {
    cap(&v.replace(['\n', '\r', '\t'], " "), n).trim().to_string()
}

/// Colours accept `#rgb`, `#rrggbb` and `#rrggbbaa`; empty is "use the
/// theme's".
fn colour_or_empty(v: &str) -> String {
    let v = v.trim().to_ascii_lowercase();
    let hex = v.strip_prefix('#').unwrap_or("");
    if matches!(hex.len(), 3 | 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        v
    } else {
        String::new()
    }
}

fn short_id(v: &str, prefix: char, i: usize, seen: &mut HashSet<String>) -> String {
    let mut id: String =
        v.chars().filter(|c| c.is_ascii_alphanumeric()).take(16).collect::<String>().to_ascii_lowercase();
    if id.is_empty() || seen.contains(&id) {
        let mut n = i + 1;
        loop {
            id = format!("{prefix}{n}");
            if !seen.contains(&id) {
                break;
            }
            n += 1;
        }
    }
    seen.insert(id.clone());
    id
}

/// The one way a table is made safe to store: choices kept to the lists on
/// offer, sizes clamped, colours checked, every row exactly as wide as the
/// columns, ids short and unique.
pub fn normalise(mut t: Table) -> Table {
    if t.columns.is_empty() {
        t.columns.push(Column { name: "Column 1".into(), ..Column::default() });
    }
    t.columns.truncate(MAX_COLS);
    let mut seen = HashSet::new();
    for (i, c) in t.columns.iter_mut().enumerate() {
        c.id = short_id(&c.id, 'c', i, &mut seen);
        c.name = line(&c.name, 200);
        c.kind = pick(&c.kind, KINDS, "text");
        c.align = pick(&c.align, ALIGNS, "auto");
        c.hide = pick(&c.hide, HIDES, "");
        c.width = if c.width <= 0 { 0 } else { c.width.clamp(40, 900) };
        c.prefix = line(&c.prefix, 12);
        c.suffix = line(&c.suffix, 12);
    }
    let width = t.columns.len();
    t.rows.truncate(MAX_ROWS);
    let mut seen = HashSet::new();
    for (i, r) in t.rows.iter_mut().enumerate() {
        r.id = short_id(&r.id, 'r', i, &mut seen);
        r.kind = pick(&r.kind, ROW_KINDS, "");
        r.cells.truncate(width);
        while r.cells.len() < width {
            r.cells.push(String::new());
        }
        for c in r.cells.iter_mut() {
            *c = cap(c, MAX_CELL).replace("\r\n", "\n").replace('\r', "\n");
        }
    }

    let f = &mut t.features;
    f.caption = line(&f.caption, 300);
    f.note = cap(&f.note, 1000).trim().to_string();
    if !t.columns.iter().any(|c| c.id == f.default_sort) {
        f.default_sort = String::new();
    }
    f.default_dir = if f.default_dir == "desc" { "desc".into() } else { "asc".into() };
    f.search_placeholder = line(&f.search_placeholder, 80);
    f.page_size = if PAGE_SIZES.contains(&f.page_size) { f.page_size } else { 0 };
    f.max_height = if f.max_height <= 0 { 0 } else { f.max_height.clamp(200, 2000) };

    let s = &mut t.style;
    s.theme = pick(&s.theme, THEMES, "clean");
    for c in [&mut s.accent, &mut s.header_bg, &mut s.header_fg, &mut s.stripe, &mut s.border, &mut s.text, &mut s.bg] {
        *c = colour_or_empty(c);
    }
    s.density = pick(&s.density, DENSITIES, "normal");
    s.size = pick(&s.size, SIZES, "m");
    s.font = pick(&s.font, FONTS, "inherit");
    s.radius = s.radius.clamp(0, 28);
    s.width = pick(&s.width, WIDTHS, "full");
    s.position = pick(&s.position, POSITIONS, "center");

    t.responsive.mode = pick(&t.responsive.mode, MODES, "scroll");
    t.responsive.at = pick(&t.responsive.at, BREAKS, "phone");

    let url = t.source.url.trim();
    t.source.url = if url.to_ascii_lowercase().starts_with("https://") { safe_link(url) } else { String::new() };
    t.source.imported_at = line(&t.source.imported_at, 40);
    t
}

pub fn parse(json: &str) -> Table {
    serde_json::from_str::<Table>(json).map(normalise).unwrap_or_default()
}

pub fn is_handle(v: &str) -> bool {
    crate::sliders::is_handle(v)
}

/// The element an editor card, a theme helper or a page-builder widget leaves
/// in a page; the site swaps it for the table each time the page is served.
pub fn placeholder(handle: &str) -> Option<String> {
    is_handle(handle).then(|| format!(r#"<div class="kg-card kg-table-card" data-table="{handle}"></div>"#))
}

// ---------------------------------------------------------------------------
// rendering
// ---------------------------------------------------------------------------

pub use crate::sliders::esc;

pub struct RenderOpts<'a> {
    pub dom_id: &'a str,
    pub label: &'a str,
    /// Where visitors download the table as CSV, when that is offered.
    pub download_url: Option<String>,
}

fn auto_align(kind: &str) -> &'static str {
    match kind {
        "number" | "currency" | "percent" => "right",
        "check" | "rating" | "badge" | "image" | "button" => "center",
        _ => "left",
    }
}

/// A number out of a cell as people write them: `1,299.50`, `$12`, `-4 %`,
/// `€ 1.200` is read as 1.2 (a dot is a decimal point).
pub fn number_of(v: &str) -> Option<f64> {
    let mut out = String::new();
    for c in v.chars() {
        match c {
            '0'..='9' | '.' => out.push(c),
            '-' | '−' if out.is_empty() => out.push('-'),
            _ => {}
        }
    }
    let n: f64 = out.parse().ok()?;
    // "1.2k" style shorthands
    let lower = v.trim().to_ascii_lowercase();
    let n = if lower.ends_with('k') {
        n * 1e3
    } else if lower.ends_with('m') && !lower.ends_with("pm") && !lower.ends_with("am") {
        n * 1e6
    } else if lower.ends_with('b') {
        n * 1e9
    } else {
        n
    };
    n.is_finite().then_some(n)
}

/// A date as `YYYY-MM-DD` for sorting, from the ways dates are usually
/// typed. Day-first for `05/12/2026`; `2026-12-05` and `5 December 2026`
/// and `December 5, 2026` are unambiguous.
pub fn date_key(v: &str) -> Option<String> {
    let v = v.trim();
    for f in [
        "%Y-%m-%d",
        "%Y/%m/%d",
        "%d/%m/%Y",
        "%d.%m.%Y",
        "%d-%m-%Y",
        "%d %B %Y",
        "%d %b %Y",
        "%B %d, %Y",
        "%b %d, %Y",
        "%B %d %Y",
        "%b %d %Y",
    ] {
        if let Ok(d) = chrono::NaiveDate::parse_from_str(v, f) {
            return Some(d.format("%Y-%m-%d").to_string());
        }
    }
    for f in ["%Y-%m-%d %H:%M", "%Y-%m-%dT%H:%M", "%Y-%m-%d %H:%M:%S"] {
        if let Ok(d) = chrono::NaiveDateTime::parse_from_str(v, f) {
            return Some(d.format("%Y-%m-%d %H:%M").to_string());
        }
    }
    if let Ok(t) = chrono::NaiveTime::parse_from_str(v, "%H:%M") {
        return Some(t.format("%H:%M").to_string());
    }
    None
}

fn split_pipe(v: &str) -> (&str, Option<&str>) {
    match v.rsplit_once('|') {
        Some((a, b)) => (a.trim(), Some(b.trim())),
        None => (v.trim(), None),
    }
}

fn yes_no(v: &str) -> Option<i8> {
    match v.trim().to_lowercase().as_str() {
        "yes" | "y" | "true" | "1" | "✓" | "✔" | "✔️" | "✅" | "included" | "on" => Some(1),
        "no" | "n" | "false" | "0" | "✗" | "✕" | "✘" | "×" | "❌" | "-" | "—" | "off" | "x" => Some(0),
        "partly" | "partial" | "some" | "~" | "limited" | "½" => Some(2),
        _ => None,
    }
}

fn hue(text: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in text.to_lowercase().bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h % 360
}

const ICON_YES: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9.5 16.2 5.3 12l-1.4 1.4 5.6 5.6L20.1 8.4 18.7 7z" fill="currentColor"/></svg>"#;
const ICON_NO: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M18.3 5.7 12 12l6.3 6.3-1.4 1.4L12 13.4l-6.3 6.3-1.4-1.4L10.6 12 4.3 5.7l1.4-1.4L12 10.6l6.3-6.3z" fill="currentColor"/></svg>"#;
const ICON_PART: &str =
    r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 11h14v2H5z" fill="currentColor"/></svg>"#;

/// One cell's inner HTML and the value it sorts by (if not its text).
pub fn cell_html(col: &Column, raw: &str) -> (String, Option<String>) {
    let v = raw.trim();
    if v.is_empty() {
        return (String::new(), None);
    }
    let wrap = |s: String| -> String {
        if col.prefix.is_empty() && col.suffix.is_empty() {
            s
        } else {
            format!("{}{s}{}", esc(&col.prefix), esc(&col.suffix))
        }
    };
    match col.kind.as_str() {
        "number" | "currency" | "percent" => {
            let shown = if col.kind == "percent" && col.suffix.is_empty() && !v.ends_with('%') {
                format!("{}%", esc(v))
            } else {
                esc(v)
            };
            (wrap(shown), number_of(v).map(|n| n.to_string()))
        }
        "date" => (wrap(esc(v)), date_key(v)),
        "image" => {
            let (url, alt) = split_pipe(v);
            let src = safe_media(url);
            if src.is_empty() {
                return (esc(v), None);
            }
            (
                format!(
                    r#"<img class="vtb-img" src="{}" alt="{}" loading="lazy" decoding="async">"#,
                    esc(&src),
                    esc(alt.unwrap_or(""))
                ),
                Some(alt.unwrap_or("").to_string()),
            )
        }
        "link" | "button" => {
            let (a, b) = split_pipe(v);
            let (label, url) = match b {
                Some(u) => (a, u),
                None => (a, a),
            };
            let href = safe_link(url);
            if href.is_empty() {
                return (esc(v), None);
            }
            let external = href.starts_with("http://") || href.starts_with("https://");
            let label = if label == url && external {
                label
                    .trim_start_matches("https://")
                    .trim_start_matches("http://")
                    .trim_start_matches("www.")
                    .trim_end_matches('/')
                    .to_string()
            } else {
                label.to_string()
            };
            let cls = if col.kind == "button" { "vtb-btn" } else { "vtb-link" };
            (
                format!(
                    r#"<a class="{cls}" href="{}"{}>{}</a>"#,
                    esc(&href),
                    if external { r#" target="_blank" rel="noopener""# } else { "" },
                    esc(&label)
                ),
                Some(label),
            )
        }
        "rating" => {
            let (n, out_of) = match v.split_once('/') {
                Some((a, b)) => (number_of(a), number_of(b)),
                None => (number_of(v), None),
            };
            let Some(n) = n else { return (esc(v), None) };
            let max = out_of.filter(|m| *m > 0.0).unwrap_or(5.0);
            let five = (n / max * 5.0).clamp(0.0, 5.0);
            let pct = (five / 5.0 * 100.0).round();
            let label = format!("{} out of 5", (five * 10.0).round() / 10.0);
            (
                format!(
                    r#"<span class="vtb-stars" style="--vtb-v:{pct}%" role="img" aria-label="{label}" title="{label}"></span>"#
                ),
                Some(five.to_string()),
            )
        }
        "check" => match yes_no(v) {
            Some(1) => {
                (format!(r#"<span class="vtb-yes" role="img" aria-label="Yes">{ICON_YES}</span>"#), Some("2".into()))
            }
            Some(0) => {
                (format!(r#"<span class="vtb-no" role="img" aria-label="No">{ICON_NO}</span>"#), Some("0".into()))
            }
            Some(_) => (
                format!(r#"<span class="vtb-part" role="img" aria-label="Partly">{ICON_PART}</span>"#),
                Some("1".into()),
            ),
            None => (esc(v), None),
        },
        "badge" => {
            let (text, c) = split_pipe(v);
            let custom = c.map(colour_or_empty).unwrap_or_default();
            let style = if custom.is_empty() { format!("--vtb-h:{}", hue(text)) } else { format!("--vtb-bc:{custom}") };
            (
                format!(
                    r#"<span class="vtb-badge{}" style="{style}">{}</span>"#,
                    if custom.is_empty() { "" } else { " vtb-badge-c" },
                    esc(text)
                ),
                Some(text.to_string()),
            )
        }
        "progress" => {
            let Some(n) = number_of(v) else { return (esc(v), None) };
            let p = n.clamp(0.0, 100.0);
            (
                format!(
                    r#"<span class="vtb-bar" role="img" aria-label="{p}%"><i style="width:{p}%"></i></span><span class="vtb-bar-n">{p}%</span>"#
                ),
                Some(n.to_string()),
            )
        }
        _ => (wrap(text_html(v)), None),
    }
}

/// A text cell: the little HTML it may hold, sanitised, with `[[Label | url]]`
/// drawn as a button — the sanitizer keeps no classes, so a button cannot be
/// written as HTML.
pub fn text_html(v: &str) -> String {
    let mut out = String::new();
    let mut rest = v;
    while let Some(start) = rest.find("[[") {
        let Some(len) = rest[start + 2..].find("]]") else { break };
        let inner = &rest[start + 2..start + 2 + len];
        out.push_str(&crate::comments::sanitize_rich_html(&rest[..start].replace('\n', "<br>")));
        let (label, url) = split_pipe(inner);
        let href = url.map(safe_link).unwrap_or_default();
        if href.is_empty() || label.is_empty() {
            out.push_str(&esc(&format!("[[{inner}]]")));
        } else {
            out.push_str(&format!(r#"<a class="vtb-btn" href="{}">{}</a>"#, esc(&href), esc(label)));
        }
        rest = &rest[start + 2 + len + 2..];
    }
    out.push_str(&crate::comments::sanitize_rich_html(&rest.replace('\n', "<br>")));
    out
}

/// For every visible body cell: drawn (with its spans) or covered by a
/// merged neighbour. Rows are indexes into `t.rows`; group rows break a
/// row span.
fn spans(t: &Table, rows: &[usize]) -> Vec<Vec<Option<(usize, usize)>>> {
    let w = t.columns.len();
    let mut out: Vec<Vec<Option<(usize, usize)>>> = vec![vec![Some((1, 1)); w]; rows.len()];
    for (ri, &r) in rows.iter().enumerate() {
        if t.rows[r].kind == "group" {
            continue;
        }
        for c in 0..w {
            if out[ri][c].is_none() {
                continue;
            }
            let cell = |rr: usize, cc: usize| t.rows[rows[rr]].cells.get(cc).map(String::as_str).unwrap_or("");
            let mut cs = 1;
            while c + cs < w && cell(ri, c + cs) == COLSPAN && out[ri][c + cs].is_some() {
                cs += 1;
            }
            let mut rs = 1;
            while ri + rs < rows.len() && t.rows[rows[ri + rs]].kind != "group" && cell(ri + rs, c) == ROWSPAN {
                rs += 1;
            }
            for dr in 0..rs {
                for dc in 0..cs {
                    if dr != 0 || dc != 0 {
                        out[ri + dr][c + dc] = None;
                    }
                }
            }
            out[ri][c] = Some((cs, rs));
        }
    }
    out
}

fn style_vars(s: &Style) -> String {
    let mut v = String::new();
    let mut put = |k: &str, c: &str| {
        if !c.is_empty() {
            v.push_str(&format!("--vtb-{k}:{c};"));
        }
    };
    put("accent", &s.accent);
    put("head-bg", &s.header_bg);
    put("head-fg", &s.header_fg);
    put("stripe", &s.stripe);
    put("border", &s.border);
    put("text", &s.text);
    put("bg", &s.bg);
    v.push_str(&format!("--vtb-radius:{}px;", s.radius));
    v
}

/// The table as HTML. Empty when there is nothing to show.
pub fn render(t: &Table, opts: &RenderOpts<'_>) -> String {
    let rows: Vec<usize> = t.rows.iter().enumerate().filter(|(_, r)| r.kind != "hidden").map(|(i, _)| i).collect();
    if t.columns.is_empty() || (rows.is_empty() && !t.features.header) {
        return String::new();
    }
    let f = &t.features;
    let s = &t.style;
    let merged = t.has_merges();
    let sortable = f.sort && !merged;
    let w = t.columns.len();

    let mut cls = format!(
        "vtb vtb-t-{} vtb-d-{} vtb-s-{} vtb-w-{} vtb-p-{} vtb-r-{} vtb-at-{} vtb-f-{}",
        s.theme, s.density, s.size, s.width, s.position, t.responsive.mode, t.responsive.at, s.font
    );
    for (on, c) in [
        (f.hover, "vtb-hover"),
        (f.sticky_header, "vtb-sticky-h"),
        (f.sticky_first, "vtb-sticky-c"),
        (s.shadow, "vtb-shadow"),
        (s.caps, "vtb-caps"),
        (f.row_header, "vtb-rowh"),
    ] {
        if on {
            cls.push(' ');
            cls.push_str(c);
        }
    }
    let default_sort = t.columns.iter().position(|c| c.id == f.default_sort);

    let col_attrs = |i: usize, c: &Column| -> String {
        let align = if c.align == "auto" { auto_align(&c.kind) } else { c.align.as_str() };
        let mut k = format!("vtb-k-{} vtb-a-{align}", c.kind);
        if !c.hide.is_empty() {
            k.push_str(&format!(" vtb-hide-{}", c.hide));
        }
        if c.highlight {
            k.push_str(" vtb-hl");
        }
        if c.nowrap {
            k.push_str(" vtb-nowrap");
        }
        let _ = i;
        k
    };

    let head_row = |with_sort: bool| -> String {
        let cells: String = t
            .columns
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let width = if c.width > 0 { format!(r#" style="width:{}px""#, c.width) } else { String::new() };
                let name = esc(&c.name);
                let inner = if with_sort && sortable && c.sortable {
                    format!(r#"<button type="button" class="vtb-sort">{name}<span class="vtb-arrow" aria-hidden="true"></span></button>"#)
                } else {
                    name
                };
                let aria = if with_sort && default_sort == Some(i) { format!(r#" aria-sort="{}""#, if f.default_dir == "desc" { "descending" } else { "ascending" }) } else { String::new() };
                format!(r#"<th scope="col" class="{}" data-col="{i}"{width}{aria}>{inner}</th>"#, col_attrs(i, c))
            })
            .collect();
        format!("<tr>{cells}</tr>")
    };

    let grid = spans(t, &rows);
    let mut body = String::new();
    for (ri, &r) in rows.iter().enumerate() {
        let row = &t.rows[r];
        if row.kind == "group" {
            let text = row
                .cells
                .iter()
                .find(|c| !c.trim().is_empty() && *c != COLSPAN && *c != ROWSPAN)
                .cloned()
                .unwrap_or_default();
            body.push_str(&format!(
                r#"<tr class="vtb-group"><th scope="colgroup" colspan="{w}">{}</th></tr>"#,
                text_html(&text)
            ));
            continue;
        }
        let mut tr = String::new();
        for (c, col) in t.columns.iter().enumerate() {
            let Some((cs, rs)) = grid[ri][c] else { continue };
            let raw = row.cells.get(c).map(String::as_str).unwrap_or("");
            let raw = if raw == COLSPAN || raw == ROWSPAN { "" } else { raw };
            let (html, key) = cell_html(col, raw);
            let mut attrs = format!(r#" class="{}" data-label="{}""#, col_attrs(c, col), esc(&col.name));
            if cs > 1 {
                attrs.push_str(&format!(r#" colspan="{cs}""#));
            }
            if rs > 1 {
                attrs.push_str(&format!(r#" rowspan="{rs}""#));
            }
            if let Some(k) = key {
                attrs.push_str(&format!(r#" data-sort="{}""#, esc(&k)));
            }
            let tag = if f.row_header && c == 0 { "th" } else { "td" };
            let scope = if tag == "th" { r#" scope="row""# } else { "" };
            tr.push_str(&format!("<{tag}{scope}{attrs}>{html}</{tag}>"));
        }
        let rc = if row.kind == "highlight" { r#" class="vtb-row-hl""# } else { "" };
        body.push_str(&format!("<tr{rc}>{tr}</tr>"));
    }

    let tools = if f.search || opts.download_url.is_some() {
        let search = if f.search {
            format!(
                r#"<label class="vtb-search"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10 3a7 7 0 1 0 4.2 12.6l4.6 4.6 1.4-1.4-4.6-4.6A7 7 0 0 0 10 3zm0 2a5 5 0 1 1 0 10 5 5 0 0 1 0-10z" fill="currentColor"/></svg><input type="search" placeholder="{}" aria-label="Search {}"></label>"#,
                esc(if f.search_placeholder.is_empty() { "Search…" } else { &f.search_placeholder }),
                esc(opts.label),
            )
        } else {
            String::new()
        };
        let dl = opts.download_url.as_deref().map(|u| format!(r#"<a class="vtb-dl" href="{}" download><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M11 4h2v9.2l3.3-3.3 1.4 1.4L12 17l-5.7-5.7 1.4-1.4 3.3 3.3zM5 19h14v2H5z" fill="currentColor"/></svg>CSV</a>"#, esc(u))).unwrap_or_default();
        format!(r#"<div class="vtb-tools">{search}{dl}</div>"#)
    } else {
        String::new()
    };

    let scroll_style =
        if f.max_height > 0 { format!(r#" style="max-height:{}px""#, f.max_height) } else { String::new() };
    let caption = if f.caption.is_empty() { String::new() } else { format!("<caption>{}</caption>", esc(&f.caption)) };
    let thead = if f.header { format!("<thead>{}</thead>", head_row(true)) } else { String::new() };
    let tfoot = if f.header && f.footer { format!("<tfoot>{}</tfoot>", head_row(false)) } else { String::new() };
    let note = if f.note.is_empty() {
        String::new()
    } else {
        format!(
            r#"<figcaption class="vtb-note">{}</figcaption>"#,
            crate::comments::sanitize_rich_html(&f.note.replace('\n', "<br>"))
        )
    };
    let label = if f.caption.is_empty() { format!(r#" aria-label="{}""#, esc(opts.label)) } else { String::new() };
    format!(
        r#"<figure class="{cls}" id="{id}" style="{vars}" data-vtb data-sort="{sort}" data-page-size="{ps}"{ds}>{tools}<div class="vtb-scroll" tabindex="0"{label}{scroll_style}><table class="vtb-table">{caption}{thead}<tbody>{body}</tbody>{tfoot}</table></div>{note}</figure>"#,
        id = esc(opts.dom_id),
        vars = esc(&format!("{}--vtb-cols:{w};", style_vars(s))),
        sort = if sortable { 1 } else { 0 },
        ps = f.page_size,
        ds = default_sort
            .filter(|_| sortable)
            .map(|i| format!(r#" data-default-sort="{i}" data-default-dir="{}""#, f.default_dir))
            .unwrap_or_default(),
    )
}

/// The table as CSV: the header row (when the table has one) and every row
/// a visitor sees, merge markers left blank.
pub fn to_csv_rows(t: &Table) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    if t.features.header {
        out.push(t.columns.iter().map(|c| c.name.clone()).collect());
    }
    for r in t.rows.iter().filter(|r| r.kind != "hidden") {
        out.push(
            r.cells.iter().map(|c| if c == COLSPAN || c == ROWSPAN { String::new() } else { c.clone() }).collect(),
        );
    }
    out
}

// ---------------------------------------------------------------------------
// premade tables
// ---------------------------------------------------------------------------

pub struct Template {
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub table: Table,
}

fn col(name: &str, kind: &str) -> Column {
    Column { name: name.into(), kind: kind.into(), ..Column::default() }
}

fn rows_of(data: &[&[&str]]) -> Vec<Row> {
    data.iter().map(|r| Row { cells: r.iter().map(|c| c.to_string()).collect(), ..Row::default() }).collect()
}

fn group(text: &str, width: usize) -> Row {
    let mut cells = vec![String::new(); width];
    cells[0] = text.into();
    Row { cells, kind: "group".into(), ..Row::default() }
}

fn styled(theme: &str) -> Style {
    Style { theme: theme.into(), ..Style::default() }
}

/// The starting points offered when a table is made. Each is an ordinary
/// table: every part of it can be changed.
pub fn templates() -> Vec<Template> {
    let mut list = Vec::new();

    list.push(Template {
        key: "blank",
        name: "Blank table",
        about: "Three columns, three rows — start from nothing.",
        table: Table::default(),
    });

    // pricing comparison: the plan columns are text, so one row can hold
    // ticks and the last one buttons
    {
        let mut cols =
            vec![col("Feature", "text"), col("Starter", "text"), col("Pro", "text"), col("Business", "text")];
        for c in cols.iter_mut().skip(1) {
            c.align = "center".into();
        }
        cols[2].highlight = true;
        let mut rows = rows_of(&[&["<b>Price</b>", "<b>$0</b>", "<b>$12</b> / month", "<b>$49</b> / month"]]);
        rows.push(group("Publishing", 4));
        rows.extend(rows_of(&[
            &["Unlimited posts", "✓", "✓", "✓"],
            &["Custom domain", "—", "✓", "✓"],
            &["Scheduled publishing", "—", "✓", "✓"],
            &["Team members", "1", "3", "Unlimited"],
        ]));
        rows.push(group("Growth", 4));
        rows.extend(rows_of(&[
            &["Newsletters", "Limited", "✓", "✓"],
            &["Paid memberships", "—", "✓", "✓"],
            &["Priority support", "—", "—", "✓"],
            &["", "[[Start free | /signup/]]", "[[Choose Pro | /signup/]]", "[[Talk to us | /contact/]]"],
        ]));
        let mut t = Table {
            columns: cols,
            rows,
            style: Style { theme: "soft".into(), accent: "#6d4aff".into(), ..Style::default() },
            ..Table::default()
        };
        t.features.sort = false;
        t.features.row_header = true;
        t.features.sticky_first = true;
        t.responsive.mode = "scroll".into();
        list.push(Template {
            key: "pricing",
            name: "Plan comparison",
            about: "Plans side by side with ticks, groups and a picked-out favourite.",
            table: t,
        });
    }

    // product specs
    {
        let cols = vec![col("Specification", "text"), col("Detail", "text")];
        let mut rows = vec![group("Display", 2)];
        rows.extend(rows_of(&[
            &["Size", "14.2-inch Liquid Retina"],
            &["Resolution", "3024 × 1964 pixels"],
            &["Brightness", "1,000 nits sustained"],
        ]));
        rows.push(group("Performance", 2));
        rows.extend(rows_of(&[
            &["Processor", "12-core CPU, 18-core GPU"],
            &["Memory", "18 GB unified memory"],
            &["Storage", "512 GB SSD"],
        ]));
        rows.push(group("Battery & weight", 2));
        rows.extend(rows_of(&[&["Battery life", "Up to 18 hours"], &["Weight", "1.6 kg"]]));
        let mut t = Table { columns: cols, rows, style: styled("bordered"), ..Table::default() };
        t.features.header = false;
        t.features.row_header = true;
        t.features.sort = false;
        t.columns[0].width = 220;
        t.responsive.mode = "stack".into();
        list.push(Template {
            key: "specs",
            name: "Specifications",
            about: "Two columns of label and detail, grouped — for products and listings.",
            table: t,
        });
    }

    // price list
    {
        let mut cols = vec![col("Dish", "text"), col("Notes", "badge"), col("Price", "currency")];
        cols[2].prefix = "£".into();
        let mut rows = vec![group("Starters", 3)];
        rows.extend(rows_of(&[
            &["Burrata, blood orange, basil", "Vegetarian", "9.50"],
            &["Charred leeks, romesco", "Vegan", "8.00"],
            &["Cured trout, rye, dill", "", "11.00"],
        ]));
        rows.push(group("Mains", 3));
        rows.extend(rows_of(&[
            &["Slow lamb shoulder, white beans", "", "24.00"],
            &["Wild mushroom risotto", "Vegetarian", "18.50"],
            &["Hake, mussels, saffron broth", "Chef's pick | #c2410c", "23.00"],
        ]));
        let mut t = Table {
            columns: cols,
            rows,
            style: Style { theme: "paper".into(), density: "roomy".into(), font: "serif".into(), ..Style::default() },
            ..Table::default()
        };
        t.features.header = false;
        t.features.sort = false;
        t.features.hover = false;
        t.responsive.mode = "none".into();
        list.push(Template {
            key: "menu",
            name: "Price list",
            about: "A menu or price list with sections, notes and prices.",
            table: t,
        });
    }

    // schedule with merged cells
    {
        let cols =
            vec![col("Time", "text"), col("Main stage", "text"), col("Studio", "text"), col("Workshop room", "text")];
        let rows = rows_of(&[
            &["09:00", "Welcome & keynote", COLSPAN, COLSPAN],
            &["10:00", "Designing for trust", "Live podcast taping", "Hands-on: data stories"],
            &["11:00", "The new newsletter", "Panel: paid media", ROWSPAN],
            &["12:00", "Lunch", COLSPAN, COLSPAN],
            &["13:30", "Growth without ads", "Reader Q&A", "Hands-on: newsletters"],
            &["15:00", "Closing talk", COLSPAN, COLSPAN],
        ]);
        let mut t = Table {
            columns: cols,
            rows,
            style: Style { theme: "striped".into(), accent: "#0f766e".into(), ..Style::default() },
            ..Table::default()
        };
        t.features.row_header = true;
        t.features.caption = "Saturday programme".into();
        t.columns[0].width = 90;
        t.columns[0].nowrap = true;
        t.responsive.mode = "stack".into();
        t.responsive.at = "phone".into();
        list.push(Template {
            key: "schedule",
            name: "Schedule",
            about: "A timetable with merged cells across rooms and slots.",
            table: t,
        });
    }

    // team directory with search + paging
    {
        let mut cols = vec![
            col("Photo", "image"),
            col("Name", "text"),
            col("Role", "text"),
            col("Team", "badge"),
            col("Location", "text"),
            col("Profile", "link"),
        ];
        cols[0].width = 72;
        cols[0].sortable = false;
        cols[4].hide = "phone".into();
        cols[5].hide = "phone".into();
        cols[5].sortable = false;
        let people: &[(&str, &str, &str, &str, &str)] = &[
            ("Amara Okafor", "Editor in chief", "Editorial", "Lagos", "1544005313-94ddf0286df2"),
            ("Jonas Weber", "Lead developer", "Product", "Berlin", "1500648767791-00dcc994a43e"),
            ("Mei Lin", "Data reporter", "Editorial", "Singapore", "1438761681033-6461ffad8d80"),
            ("Diego Ramos", "Head of growth", "Growth", "Mexico City", "1506794778202-cad84cf45f1d"),
            ("Sara Lindqvist", "Designer", "Product", "Stockholm", "1494790108377-be9c29b29330"),
            ("Kwame Mensah", "Audience editor", "Growth", "Accra", "1507003211169-0a1dd7228f2d"),
            ("Priya Nair", "Investigations", "Editorial", "Mumbai", "1531123897727-8f129e1688ce"),
            ("Tom Ellis", "Support lead", "Operations", "Leeds", "1519085360753-af0119f7cbe7"),
        ];
        let rows: Vec<Row> = people
            .iter()
            .map(|(n, r, team, loc, img)| Row {
                cells: vec![
                    format!("https://images.unsplash.com/photo-{img}?auto=format&fit=crop&w=160&h=160&q=70 | {n}"),
                    format!("<b>{n}</b>"),
                    r.to_string(),
                    team.to_string(),
                    loc.to_string(),
                    format!("Profile | /author/{}/", slugify(n)),
                ],
                ..Row::default()
            })
            .collect();
        let mut t = Table {
            columns: cols,
            rows,
            style: Style { theme: "clean".into(), shadow: true, ..Style::default() },
            ..Table::default()
        };
        t.features.search = true;
        t.features.search_placeholder = "Search the team…".into();
        t.features.page_size = 5;
        t.features.default_sort = "c2".into();
        t.responsive.mode = "collapse".into();
        list.push(Template {
            key: "directory",
            name: "Team directory",
            about: "Photos, badges and links — searchable, sortable, five to a page.",
            table: t,
        });
    }

    // leaderboard
    {
        let mut cols = vec![
            col("#", "number"),
            col("Product", "text"),
            col("Rating", "rating"),
            col("Reviews", "number"),
            col("Satisfaction", "progress"),
            col("Price", "currency"),
        ];
        cols[0].width = 56;
        cols[5].prefix = "$".into();
        cols[4].hide = "phone".into();
        cols[3].hide = "phone".into();
        let mut rows = rows_of(&[
            &["1", "<b>Northwind Pro</b>", "4.8", "2,140", "96", "129"],
            &["2", "<b>Atlas One</b>", "4.6", "1,872", "91", "99"],
            &["3", "<b>Halcyon Air</b>", "4.4", "960", "88", "149"],
            &["4", "<b>Meridian Lite</b>", "4.1", "1,305", "82", "59"],
            &["5", "<b>Corvid X</b>", "3.9", "644", "77", "79"],
        ]);
        rows[0].kind = "highlight".into();
        let mut t = Table {
            columns: cols,
            rows,
            style: Style { theme: "bold".into(), accent: "#e11d48".into(), caps: true, ..Style::default() },
            ..Table::default()
        };
        t.features.note = "Ratings from verified buyers, updated monthly.".into();
        t.responsive.mode = "collapse".into();
        list.push(Template {
            key: "ranking",
            name: "Ranking",
            about: "Stars, progress bars and prices in a sortable top-five.",
            table: t,
        });
    }

    // league table
    {
        let cols: Vec<Column> = ["Pos", "Club", "P", "W", "D", "L", "GD", "Pts"]
            .iter()
            .enumerate()
            .map(|(i, n)| col(n, if i == 1 { "text" } else { "number" }))
            .collect();
        let mut rows = rows_of(&[
            &["1", "Harbour City", "18", "13", "3", "2", "+24", "42"],
            &["2", "Riverside", "18", "12", "4", "2", "+19", "40"],
            &["3", "North End", "18", "11", "3", "4", "+12", "36"],
            &["4", "Old Town", "18", "9", "5", "4", "+6", "32"],
            &["5", "Westgate", "18", "8", "4", "6", "+2", "28"],
            &["6", "Ashford Rovers", "18", "6", "5", "7", "-3", "23"],
            &["7", "Kingsbridge", "18", "4", "4", "10", "-17", "16"],
            &["8", "Marsh Lane", "18", "2", "2", "14", "-43", "8"],
        ]);
        rows[0].kind = "highlight".into();
        let mut t = Table {
            columns: cols,
            rows,
            style: Style { theme: "midnight".into(), density: "compact".into(), ..Style::default() },
            ..Table::default()
        };
        t.columns[0].width = 56;
        t.columns[1].nowrap = true;
        t.features.sticky_first = false;
        t.features.default_sort = "c8".into();
        t.features.default_dir = "desc".into();
        t.responsive.mode = "scroll".into();
        list.push(Template {
            key: "league",
            name: "League table",
            about: "A dense, dark standings table, sorted by points.",
            table: t,
        });
    }

    // feature matrix / minimal
    {
        let mut cols = vec![
            col("", "text"),
            col("Ghost-style sites", "check"),
            col("Classic blogs", "check"),
            col("Site builders", "check"),
        ];
        cols[1].highlight = true;
        let rows = rows_of(&[
            &["Memberships built in", "yes", "no", "partly"],
            &["Newsletters built in", "yes", "no", "no"],
            &["Fast by default", "yes", "partly", "partly"],
            &["Own your audience", "yes", "yes", "no"],
            &["No plugins to update", "yes", "no", "yes"],
        ]);
        let mut t = Table {
            columns: cols,
            rows,
            style: Style { theme: "minimal".into(), accent: "#0ea5e9".into(), size: "l".into(), ..Style::default() },
            ..Table::default()
        };
        t.features.sort = false;
        t.features.row_header = true;
        t.responsive.mode = "none".into();
        list.push(Template {
            key: "matrix",
            name: "Feature matrix",
            about: "A clean yes / no comparison for a landing page.",
            table: t,
        });
    }

    list.into_iter()
        .map(|mut t| {
            t.table = normalise(t.table);
            t
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> RenderOpts<'static> {
        RenderOpts { dom_id: "t1", label: "Test", download_url: None }
    }

    #[test]
    fn rows_are_made_exactly_as_wide_as_the_columns_and_choices_are_kept_to_the_lists() {
        let t: Table = serde_json::from_str(r#"{"columns":[{"name":"A","kind":"nope"},{"name":"B","align":"sideways"}],"rows":[{"cells":["1"]},{"cells":["1","2","3"],"kind":"weird"}],"style":{"theme":"x","accent":"red","radius":99},"responsive":{"mode":"?"}}"#).unwrap();
        let t = normalise(t);
        assert_eq!(t.columns[0].kind, "text");
        assert_eq!(t.columns[1].align, "auto");
        assert!(t.rows.iter().all(|r| r.cells.len() == 2));
        assert_eq!(t.rows[1].kind, "");
        assert_eq!(t.style.theme, "clean");
        assert_eq!(t.style.accent, "");
        assert_eq!(t.style.radius, 28);
        assert_eq!(t.responsive.mode, "scroll");
        assert_ne!(t.columns[0].id, t.columns[1].id);
    }

    #[test]
    fn cells_are_escaped_or_sanitised_and_links_are_checked() {
        let mut t = Table::default();
        t.columns[1].kind = "link".into();
        t.columns[2].kind = "image".into();
        t.rows[0].cells = vec![
            "<script>alert(1)</script><b>ok</b>".into(),
            "Click | javascript:alert(1)".into(),
            "\" onerror=\"x".into(),
        ];
        let html = render(&normalise(t), &opts());
        assert!(!html.contains("<script>"));
        assert!(html.contains("<b>ok</b>"));
        assert!(!html.contains("href=\"javascript"));
        assert!(!html.contains("onerror=\"x"));
    }

    #[test]
    fn merge_markers_span_cells_and_turn_sorting_off() {
        let mut t = Table::default();
        t.rows[0].cells = vec!["wide".into(), COLSPAN.into(), "x".into()];
        t.rows[1].cells = vec!["tall".into(), "a".into(), "b".into()];
        t.rows[2].cells = vec![ROWSPAN.into(), "c".into(), "d".into()];
        let html = render(&normalise(t), &opts());
        assert!(html.contains(r#"colspan="2""#), "{html}");
        assert!(html.contains(r#"rowspan="2""#));
        assert!(html.contains(r#"data-sort="0""#));
        assert!(!html.contains(COLSPAN) && !html.contains(ROWSPAN));
    }

    #[test]
    fn typed_columns_draw_their_values_and_sort_keys() {
        let c = |k: &str| Column { kind: k.into(), ..Column::default() };
        assert_eq!(cell_html(&c("number"), "1,299.50").1.as_deref(), Some("1299.5"));
        assert_eq!(cell_html(&c("date"), "5 December 2026").1.as_deref(), Some("2026-12-05"));
        assert!(cell_html(&c("rating"), "4/5").0.contains("--vtb-v:80%"));
        assert!(cell_html(&c("check"), "yes").0.contains("vtb-yes"));
        assert!(cell_html(&c("check"), "maybe").0 == "maybe");
        assert!(cell_html(&c("progress"), "140").0.contains("width:100%"));
        assert!(cell_html(&c("button"), "Buy | /shop/").0.contains(r#"href="/shop/""#));
        assert!(cell_html(&c("badge"), "New | #ff0000").0.contains("--vtb-bc:#ff0000"));
        assert!(cell_html(&c("text"), "Go [[Buy | /shop/]] now")
            .0
            .contains(r#"<a class="vtb-btn" href="/shop/">Buy</a>"#));
        assert!(!cell_html(&c("text"), "[[x | javascript:alert(1)]]").0.contains("href"));
    }

    #[test]
    fn hidden_rows_stay_out_of_the_page_and_the_csv() {
        let mut t = Table::default();
        t.rows[1].cells[0] = "secret".into();
        t.rows[1].kind = "hidden".into();
        let t = normalise(t);
        assert!(!render(&t, &opts()).contains("secret"));
        assert!(!to_csv_rows(&t).iter().flatten().any(|c| c == "secret"));
    }

    #[test]
    fn every_template_renders_and_survives_a_round_trip() {
        for tpl in templates() {
            let html = render(&tpl.table, &opts());
            assert!(html.contains("<table"), "{}", tpl.key);
            let json = serde_json::to_string(&tpl.table).unwrap();
            assert_eq!(parse(&json), tpl.table, "{} changes when stored", tpl.key);
        }
    }

    #[test]
    fn a_placeholder_needs_a_clean_handle() {
        assert!(placeholder("price-list").unwrap().contains(r#"data-table="price-list""#));
        assert!(placeholder("a\"b").is_none());
        assert!(placeholder("").is_none());
    }
}
