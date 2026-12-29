//! Tools → Notice board: the rules.
//!
//! A notice is a dated announcement with any number of downloads attached —
//! a circular as a PDF, an application form as a Word file, a result sheet as
//! a spreadsheet. The board is for any site that publishes such things: a
//! school, a ministry, a council, an NGO.
//!
//! What lives here, so the admin, the public pages, the theme resource and
//! the tests cannot disagree:
//!
//! * [`Board`] — a site has as many boards as it needs (Notices, Tenders,
//!   Recruitment), each at its own address ([`clean_path`], [`match_board`]).
//! * [`phase`] — draft, scheduled, live or archived, decided at read time
//!   from the status, the publish time and the expiry date.
//! * The file types a notice may carry ([`file_kind`]) — an allowlist, since
//!   the files are offered to every visitor — with their families, labels and
//!   [`human_size`].
//! * [`Filters`] — the list's search, category, year, file type, archive and
//!   page, read from a query string and written back as links.
//! * Small documents for the sample board ([`sample_pdf`], [`sample_csv`],
//!   [`sample_rtf`]), so a demo has real files to download.

use crate::directory::{clean, slugify, slugify_ascii};

/// The name a first board gets.
pub const DEFAULT_TITLE: &str = "Notice board";
/// The address a first board gets.
pub const DEFAULT_PATH: &str = "notices";
/// Where boards are answered inside the server; the public addresses are
/// rewritten onto it (`vuuut_front::notices::addresses`).
pub const INTERNAL: &str = "/notice-boards";
pub const MAX_TITLE: usize = 191;
pub const MAX_SUMMARY: usize = 500;
pub const MAX_BODY: usize = 50_000;
/// Downloads on one notice.
pub const MAX_FILES: usize = 20;
/// One download's size.
pub const MAX_FILE_BYTES: usize = 50 * 1024 * 1024;
/// A whole editor post: every new file at once, plus the form.
pub const MAX_FORM_BYTES: usize = MAX_FILES * MAX_FILE_BYTES + 1024 * 1024;

/// Slugs a notice may not take: they are the board's own addresses.
pub const RESERVED_SLUGS: &[&str] = &["rss", "download", "assets", "page", "archive", "category"];

pub const PRIORITIES: &[(&str, &str)] = &[("normal", "Normal"), ("important", "Important"), ("urgent", "Urgent")];

/// How a board words a notice's expiry date: `(key, admin label, while
/// open, once past)`. A circular is "Valid until"; a tender or a vacancy has
/// a "Last date" or "Closes", and is "Closed" afterwards.
pub const DEADLINES: &[(&str, &str, &str, &str)] = &[
    ("valid", "Valid until … / Expired", "Valid until", "Expired"),
    ("last", "Last date … / Closed", "Last date", "Closed"),
    ("closes", "Closes … / Closed", "Closes", "Closed"),
];

/// The deadline wording key, or the first one.
pub fn deadline_key(raw: &str) -> &'static str {
    DEADLINES.iter().find(|d| d.0 == raw).unwrap_or(&DEADLINES[0]).0
}

/// What a visitor reads beside an expiry date on a board with this
/// `deadline` wording: `(while open, once past)`.
pub fn deadline_words(deadline: &str) -> (&'static str, &'static str) {
    let d = DEADLINES.iter().find(|d| d.0 == deadline).unwrap_or(&DEADLINES[0]);
    (d.2, d.3)
}
pub const TINTS: &[(&str, &str)] = &[
    ("blue", "Blue"),
    ("green", "Green"),
    ("amber", "Amber"),
    ("red", "Red"),
    ("purple", "Purple"),
    ("teal", "Teal"),
    ("pink", "Pink"),
    ("slate", "Slate"),
];

/// The label of `key` in `list`, or empty.
pub fn label(list: &[(&str, &'static str)], key: &str) -> &'static str {
    list.iter().find(|(k, _)| *k == key).map(|(_, l)| *l).unwrap_or("")
}

/// `key` if it is in `list`, else the list's first key.
pub fn pick<'a>(list: &[(&'a str, &str)], key: &str) -> &'a str {
    list.iter().find(|(k, _)| *k == key).map(|(k, _)| *k).unwrap_or(list[0].0)
}

// ---------------------------------------------------------------------------
// boards
// ---------------------------------------------------------------------------

/// One board — Notices, Tenders, Recruitment — at its own address, with its
/// own settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    pub id: String,
    pub name: String,
    /// One to three lowercase segments, no slashes at the ends: "tenders".
    pub path: String,
    pub intro: String,
    /// A hidden board shows nowhere.
    pub visible: bool,
    /// Expired notices stay readable under "Archive".
    pub archive: bool,
    /// Show visitors how often each file was downloaded.
    pub show_counts: bool,
    pub per_page: i64,
    /// A notice is marked "New" for this many days.
    pub new_days: i64,
    /// How expiry dates are worded, a key of [`DEADLINES`].
    pub deadline: String,
    pub sort_order: i64,
}

impl Default for Board {
    fn default() -> Self {
        Board {
            id: String::new(),
            name: DEFAULT_TITLE.into(),
            path: DEFAULT_PATH.into(),
            intro: String::new(),
            visible: true,
            archive: true,
            show_counts: false,
            per_page: 20,
            new_days: 7,
            deadline: DEADLINES[0].0.into(),
            sort_order: 0,
        }
    }
}

impl Board {
    /// An address on this board, as the visitor sees it, with the install's
    /// base path: `link("x/")` → `/tenders/x/`.
    pub fn link(&self, tail: &str) -> String {
        crate::url::base(&format!("/{}/{}", self.path, tail.trim_start_matches('/')))
    }

    /// The path as one word, for template names and theme filters:
    /// "about/circulars" → "about-circulars".
    pub fn key(&self) -> String {
        self.path.replace('/', "-")
    }
}

/// First segments a board may not take: the server's own roots and the
/// other tools'.
const TAKEN_ROOTS: &[&str] = &[
    "ghost",
    "vuuut",
    "members",
    "content",
    "assets",
    "public",
    "shop",
    "directory",
    "courses",
    "book",
    "properties",
    "events",
    "community",
    "network",
    "forums",
    "podcast",
    "portfolio",
    "jobs",
    "doc-spaces",
    "institute",
    "affiliates",
    "tag",
    "author",
    "page",
    "search",
    "polls",
    "tables",
    "reviews",
    "calendars",
    "maps",
    "sliders",
    "forms",
    "p",
    "rss",
    "notice-boards",
    "unsubscribe",
    "webmentions",
    "cookies",
    "support",
    "ads",
    "popups",
    "go",
    "email",
];

/// A board's address from what was typed: one to three lowercase segments,
/// outside the server's and the other tools' roots.
pub fn clean_path(raw: &str) -> Option<String> {
    let clean = crate::ecom::clean_address(raw.trim().trim_matches('/'))?;
    let first = clean.split('/').next().unwrap_or_default();
    if clean.is_empty() || TAKEN_ROOTS.contains(&first) {
        return None;
    }
    Some(clean)
}

/// The board a public address belongs to, and the rest of the address after
/// the board's path ("" for the board itself). The longest path wins, so a
/// board at "about/circulars" is found before one at "about".
pub fn match_board<'a>(boards: &'a [Board], path: &str) -> Option<(&'a Board, String)> {
    let p = path.trim_start_matches('/');
    boards
        .iter()
        .filter_map(|b| {
            let rest = p.strip_prefix(b.path.as_str())?;
            if rest.is_empty() || rest.starts_with('/') {
                Some((b, rest.trim_start_matches('/').to_string()))
            } else {
                None
            }
        })
        .max_by_key(|(b, _)| b.path.len())
}

// ---------------------------------------------------------------------------
// phases
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Draft,
    Scheduled,
    Live,
    Archived,
}

impl Phase {
    pub fn key(self) -> &'static str {
        match self {
            Phase::Draft => "draft",
            Phase::Scheduled => "scheduled",
            Phase::Live => "live",
            Phase::Archived => "archived",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Phase::Draft => "Draft",
            Phase::Scheduled => "Scheduled",
            Phase::Live => "Live",
            Phase::Archived => "Archived",
        }
    }
    pub fn parse(s: &str) -> Option<Phase> {
        [Phase::Draft, Phase::Scheduled, Phase::Live, Phase::Archived].into_iter().find(|p| p.key() == s)
    }
}

/// Where a notice stands at `now` (UTC `YYYY-MM-DD HH:MM:SS`): a draft shows
/// nowhere, a future publish time waits, an expiry date before today (the
/// date part of `now`) archives it.
pub fn phase(status: &str, published_at: &str, expires_on: &str, now: &str) -> Phase {
    if status != "published" {
        return Phase::Draft;
    }
    if !published_at.is_empty() && published_at > now {
        return Phase::Scheduled;
    }
    let today = now.get(..10).unwrap_or(now);
    if !expires_on.is_empty() && expires_on < today {
        return Phase::Archived;
    }
    Phase::Live
}

// ---------------------------------------------------------------------------
// files
// ---------------------------------------------------------------------------

/// The extensions a notice may offer, each with its family and the name a
/// visitor reads. Anything else is refused: these files go to every visitor.
pub const FILE_TYPES: &[(&str, &str, &str)] = &[
    ("pdf", "pdf", "PDF"),
    ("doc", "doc", "Word"),
    ("docx", "doc", "Word"),
    ("odt", "doc", "Document"),
    ("rtf", "doc", "Document"),
    ("xls", "sheet", "Excel"),
    ("xlsx", "sheet", "Excel"),
    ("ods", "sheet", "Spreadsheet"),
    ("csv", "sheet", "CSV"),
    ("ppt", "slides", "PowerPoint"),
    ("pptx", "slides", "PowerPoint"),
    ("odp", "slides", "Slides"),
    ("txt", "text", "Text"),
    ("jpg", "image", "Image"),
    ("jpeg", "image", "Image"),
    ("png", "image", "Image"),
    ("webp", "image", "Image"),
    ("gif", "image", "Image"),
    ("zip", "archive", "ZIP"),
];

/// The families, as the list's "File type" filter offers them.
pub const FAMILIES: &[(&str, &str)] = &[
    ("pdf", "PDF"),
    ("doc", "Documents"),
    ("sheet", "Spreadsheets"),
    ("slides", "Presentations"),
    ("image", "Images"),
    ("archive", "ZIP archives"),
    ("text", "Text"),
];

/// `(family, label)` for an extension, when it is allowed.
pub fn file_kind(ext: &str) -> Option<(&'static str, &'static str)> {
    let e = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    FILE_TYPES.iter().find(|(x, _, _)| *x == e).map(|(_, f, l)| (*f, *l))
}

/// The lowercase extension of a filename, or empty.
pub fn extension(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .filter(|e| e.len() <= 8 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_default()
}

/// The `accept` attribute for the editor's file picker.
pub fn accept_attr() -> String {
    FILE_TYPES.iter().map(|(e, _, _)| format!(".{e}")).collect::<Vec<_>>().join(",")
}

/// What a visitor reads for a file: the name given, else the uploaded
/// filename without its extension, tidied.
pub fn display_name(given: &str, filename: &str) -> String {
    let given = clean(given, 160);
    if !given.is_empty() {
        return given;
    }
    let stem = filename.rsplit_once('.').map(|(s, _)| s).unwrap_or(filename);
    let tidy = clean(&stem.replace(['_', '-'], " "), 160);
    if tidy.is_empty() {
        "Download".into()
    } else {
        tidy
    }
}

/// The filename a download is saved as: the visitor-facing name, slugged,
/// with its extension.
pub fn download_filename(name: &str, ext: &str) -> String {
    let stem = slugify_ascii(name);
    let stem = if stem.is_empty() { "download".to_string() } else { stem.chars().take(80).collect() };
    if ext.is_empty() {
        stem
    } else {
        format!("{stem}.{ext}")
    }
}

/// "240 KB", "1.4 MB".
pub fn human_size(bytes: i64) -> String {
    let b = bytes.max(0) as f64;
    if b < 1024.0 {
        format!("{} B", bytes.max(0))
    } else if b < 1024.0 * 1024.0 {
        format!("{:.0} KB", (b / 1024.0).max(1.0))
    } else if b < 1024.0 * 1024.0 * 1024.0 {
        let mb = b / 1024.0 / 1024.0;
        if mb < 10.0 {
            format!("{mb:.1} MB")
        } else {
            format!("{mb:.0} MB")
        }
    } else {
        format!("{:.1} GB", b / 1024.0 / 1024.0 / 1024.0)
    }
}

// ---------------------------------------------------------------------------
// input
// ---------------------------------------------------------------------------

/// `YYYY-MM-DD`, a real day, or empty.
pub fn date_or_empty(raw: &str) -> String {
    let v = raw.trim();
    if v.len() == 10 && chrono::NaiveDate::parse_from_str(v, "%Y-%m-%d").is_ok() {
        v.to_string()
    } else {
        String::new()
    }
}

/// A slug for a notice: the wanted one or the title's, never a reserved one.
pub fn base_slug(wanted: &str, title: &str) -> String {
    let s = slugify(if wanted.trim().is_empty() { title } else { wanted });
    let s: String = s.chars().take(150).collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() {
        "notice".into()
    } else if RESERVED_SLUGS.contains(&s.as_str()) {
        format!("{s}-notice")
    } else {
        s
    }
}

/// "14 December 2026".
pub fn human_date(day: &str) -> String {
    chrono::NaiveDate::parse_from_str(day.get(..10).unwrap_or(day), "%Y-%m-%d")
        .map(|d| d.format("%-d %B %Y").to_string())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// the list's filters
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filters {
    pub q: String,
    /// A category slug.
    pub category: String,
    /// `YYYY`.
    pub year: String,
    /// A file family; `any` = notices with at least one download.
    pub kind: String,
    pub archive: bool,
    pub page: i64,
}

impl Filters {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Filters {
        let year = get("year").unwrap_or_default();
        let kind = get("type").unwrap_or_default();
        Filters {
            q: clean(&get("q").unwrap_or_default(), 100),
            category: slugify(&get("category").unwrap_or_default()).chars().take(120).collect(),
            year: if year.len() == 4 && year.chars().all(|c| c.is_ascii_digit()) { year } else { String::new() },
            kind: if kind == "any" || FAMILIES.iter().any(|(k, _)| *k == kind) { kind } else { String::new() },
            archive: get("archive").is_some_and(|v| v == "1"),
            page: get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).clamp(1, 10_000),
        }
    }

    /// Whether anything narrows the list (the archive alone does not).
    pub fn narrowed(&self) -> bool {
        !self.q.is_empty() || !self.category.is_empty() || !self.year.is_empty() || !self.kind.is_empty()
    }

    /// The query string for these filters, with `page` (1 = left out).
    pub fn query(&self, page: i64) -> String {
        let mut parts: Vec<String> = Vec::new();
        let mut put = |k: &str, v: &str| parts.push(format!("{k}={}", crate::social_media::encode(v)));
        if !self.q.is_empty() {
            put("q", &self.q);
        }
        if !self.category.is_empty() {
            put("category", &self.category);
        }
        if !self.year.is_empty() {
            put("year", &self.year);
        }
        if !self.kind.is_empty() {
            put("type", &self.kind);
        }
        if self.archive {
            put("archive", "1");
        }
        if page > 1 {
            put("page", &page.to_string());
        }
        let q = parts.join("&");
        if q.is_empty() {
            q
        } else {
            format!("?{q}")
        }
    }
}

// ---------------------------------------------------------------------------
// sample documents
// ---------------------------------------------------------------------------

fn pdf_text(s: &str) -> String {
    // WinAnsi covers what the samples use; anything else becomes "-".
    s.chars()
        .map(|c| match c {
            '(' => "\\(".to_string(),
            ')' => "\\)".to_string(),
            '\\' => "\\\\".to_string(),
            '–' | '—' => "-".to_string(),
            '’' | '‘' => "'".to_string(),
            '“' | '”' => "\"".to_string(),
            c if c.is_ascii() && !c.is_control() => c.to_string(),
            _ => "-".to_string(),
        })
        .collect()
}

/// Break `text` into lines of at most `width` characters.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    lines
}

/// A one-page A4 PDF: a letterhead line, a title, a reference line and the
/// body text. Only for sample notices; real notices carry real files.
pub fn sample_pdf(org: &str, title: &str, meta: &str, body: &str) -> Vec<u8> {
    let mut ops = String::new();
    ops.push_str("0.15 0.22 0.38 rg 0 800 595 42 re f\n");
    ops.push_str(&format!("BT /F2 13 Tf 1 1 1 rg 50 815 Td ({}) Tj ET\n", pdf_text(org)));
    ops.push_str(&format!("BT /F2 18 Tf 0.1 0.1 0.12 rg 50 760 Td ({}) Tj ET\n", pdf_text(title)));
    ops.push_str(&format!("BT /F1 10 Tf 0.4 0.4 0.45 rg 50 740 Td ({}) Tj ET\n", pdf_text(meta)));
    ops.push_str("0.85 0.85 0.88 RG 50 728 m 545 728 l S\n");
    let mut y = 700;
    for line in wrap(body, 88).into_iter().take(48) {
        ops.push_str(&format!("BT /F1 11 Tf 0.15 0.15 0.18 rg 50 {y} Td ({}) Tj ET\n", pdf_text(&line)));
        y -= 15;
    }
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 4 0 R /F2 5 0 R >> >> /Contents 6 0 R >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_string(),
        format!("<< /Length {} >>\nstream\n{ops}endstream", ops.len()),
    ];
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (i, o) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.push_str(&format!("{} 0 obj\n{o}\nendobj\n", i + 1));
    }
    let xref = out.len();
    out.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1));
    for o in offsets {
        out.push_str(&format!("{o:010} 00000 n \n"));
    }
    out.push_str(&format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1));
    out.into_bytes()
}

/// A CSV with a header row; cells are quoted when they need to be.
pub fn sample_csv(rows: &[&[&str]]) -> Vec<u8> {
    let cell =
        |c: &str| if c.contains([',', '"', '\n']) { format!("\"{}\"", c.replace('"', "\"\"")) } else { c.to_string() };
    rows.iter()
        .map(|r| r.iter().map(|c| cell(c)).collect::<Vec<_>>().join(","))
        .collect::<Vec<_>>()
        .join("\r\n")
        .into_bytes()
}

/// A small RTF document (opens in Word, Pages and LibreOffice): a title and
/// paragraphs, with blank lines to fill in.
pub fn sample_rtf(title: &str, paragraphs: &[&str]) -> Vec<u8> {
    let esc = |s: &str| -> String {
        s.chars()
            .map(|c| match c {
                '\\' | '{' | '}' => format!("\\{c}"),
                c if c.is_ascii() => c.to_string(),
                c => format!("\\u{}?", c as u32 as i16),
            })
            .collect()
    };
    let mut s = String::from("{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0 Helvetica;}}\\fs22\n");
    s.push_str(&format!("{{\\b\\fs32 {}}}\\par\\par\n", esc(title)));
    for p in paragraphs {
        s.push_str(&format!("{}\\par\\par\n", esc(p)));
    }
    s.push('}');
    s.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_follow_status_schedule_and_expiry() {
        let now = "2026-12-11 09:00:00";
        assert_eq!(phase("draft", "2026-12-01 08:00:00", "", now), Phase::Draft);
        assert_eq!(phase("published", "2026-12-12 08:00:00", "", now), Phase::Scheduled);
        assert_eq!(phase("published", "2026-12-01 08:00:00", "", now), Phase::Live);
        assert_eq!(
            phase("published", "2026-12-01 08:00:00", "2026-12-11", now),
            Phase::Live,
            "live through its last day"
        );
        assert_eq!(phase("published", "2026-12-01 08:00:00", "2026-12-10", now), Phase::Archived);
    }

    #[test]
    fn only_allowed_files_and_sizes_read_well() {
        assert_eq!(file_kind("PDF"), Some(("pdf", "PDF")));
        assert_eq!(file_kind(".xlsx"), Some(("sheet", "Excel")));
        assert_eq!(file_kind("exe"), None);
        assert_eq!(file_kind("html"), None);
        assert_eq!(extension("Form.v2.DOCX"), "docx");
        assert_eq!(extension("noext"), "");
        assert_eq!(human_size(900), "900 B");
        assert_eq!(human_size(240 * 1024), "240 KB");
        assert_eq!(human_size(1_468_006), "1.4 MB");
        assert_eq!(display_name("", "admission_form-2027.pdf"), "admission form 2027");
        assert_eq!(download_filename("Admission form 2027", "pdf"), "admission-form-2027.pdf");
    }

    #[test]
    fn board_addresses_are_checked_and_matched() {
        assert_eq!(clean_path("/Tenders/").as_deref(), Some("tenders"));
        assert_eq!(clean_path("about/circulars").as_deref(), Some("about/circulars"));
        assert!(clean_path("jobs").is_none());
        assert!(clean_path("vuuut/x").is_none());
        assert!(clean_path("").is_none());
        let b = |id: &str, path: &str| Board { id: id.into(), path: path.into(), ..Default::default() };
        let boards = vec![b("1", "about"), b("2", "about/circulars"), b("3", "tenders")];
        let (hit, rest) = match_board(&boards, "/about/circulars/fees/").unwrap();
        assert_eq!((hit.id.as_str(), rest.as_str()), ("2", "fees/"));
        assert_eq!(match_board(&boards, "/tenders").unwrap().1, "");
        assert!(match_board(&boards, "/tendersx/").is_none());
        assert_eq!(boards[1].key(), "about-circulars");
        assert_eq!(base_slug("", "RSS"), "rss-notice");
    }

    #[test]
    fn filters_round_trip_through_the_query() {
        let q: std::collections::HashMap<&str, &str> =
            [("q", "fees"), ("category", "Exams"), ("year", "2026"), ("type", "pdf"), ("archive", "1"), ("page", "2")]
                .into();
        let f = Filters::read(|k| q.get(k).map(|v| v.to_string()));
        assert_eq!(f.category, "exams");
        assert_eq!(f.query(3), "?q=fees&category=exams&year=2026&type=pdf&archive=1&page=3");
        let bad: std::collections::HashMap<&str, &str> = [("year", "20x6"), ("type", "exe")].into();
        let f = Filters::read(|k| bad.get(k).map(|v| v.to_string()));
        assert!(f.year.is_empty() && f.kind.is_empty() && !f.narrowed());
    }

    #[test]
    fn sample_documents_are_well_formed() {
        let pdf = sample_pdf("Brightwater", "Fee schedule (2027)", "Ref. BW/2026/14", "Line one.\nLine two.");
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.starts_with("%PDF-1.4") && text.trim_end().ends_with("%%EOF"));
        assert!(text.contains("Fee schedule \\(2027\\)"));
        assert_eq!(
            String::from_utf8(sample_csv(&[&["Name", "Note"], &["A, B", "x"]])).unwrap(),
            "Name,Note\r\n\"A, B\",x"
        );
        assert!(String::from_utf8(sample_rtf("Form", &["Name: ____"])).unwrap().starts_with("{\\rtf1"));
    }
}
