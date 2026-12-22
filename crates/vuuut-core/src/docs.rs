//! Apps → Docs & Updates: the rules.
//!
//! A site writes in one or more **spaces**, each of one [kind](KINDS):
//! Documentation at `/docs/`, a Helpdesk at `/helpdesk/`, product Updates at
//! `/updates/`. A space has **sections** and **articles**. What lives here is
//! everything that can be right or wrong about them, with no database and no HTTP, so the admin, the public pages,
//! the importer and the tests cannot disagree:
//!
//! * [`Space`] — where a space answers ([`clean_path`], [`match_space`]), how
//!   it is laid out and who may read it.
//! * [`ArticleInput`] — an article rebuilt from the editor's form. Nothing a
//!   form sends is stored without coming through it.
//! * [`contents`] — the "On this page" list, read from the article's own
//!   headings.
//! * [`search`] — ranking a reader's words over a space.
//! * [`read_import`] / [`export_file`] — a folder of Markdown files in and
//!   out. A folder is a section, a leading number is the order, front matter
//!   holds the rest, and links between files become links between articles.

use crate::directory::{clean, clean_text, slugify};
use crate::site_search;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Where spaces are answered inside the server; their public addresses are
/// rewritten onto it (`vuuut_front::docs::addresses`).
pub const INTERNAL: &str = "/doc-spaces";

pub const SETTING_ENABLED: &str = "docs_enabled";
pub const SETTING_FEEDBACK: &str = "docs_feedback";
pub const SETTING_LOG_SEARCHES: &str = "docs_log_searches";
pub const SETTING_NOTIFY_EMAIL: &str = "docs_notify_email";

pub const MAX_TITLE: usize = 191;
pub const MAX_SUMMARY: usize = 400;
pub const MAX_KEYWORDS: usize = 400;
/// The body, as Lexical or as HTML.
pub const MAX_BODY: usize = 1_000_000;
pub const MAX_COMMENT: usize = 2_000;
/// How long searches are kept for the Searches screen.
pub const SEARCH_LOG_DAYS: i64 = 90;
/// One import: files, and all of them together.
pub const MAX_IMPORT_FILES: usize = 2_000;
pub const MAX_IMPORT_BYTES: usize = 50 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Off: no space answers, and a page or route at the same address does.
    pub enabled: bool,
    /// "Was this helpful?" under every article.
    pub feedback: bool,
    pub log_searches: bool,
    pub notify_email: String,
}

impl Settings {
    pub fn read(get: impl Fn(&str) -> Option<serde_json::Value>) -> Self {
        let flag = |k: &str, default: bool| match get(k) {
            Some(serde_json::Value::Bool(b)) => b,
            Some(serde_json::Value::String(s)) => s == "true",
            _ => default,
        };
        Settings {
            enabled: flag(SETTING_ENABLED, false),
            feedback: flag(SETTING_FEEDBACK, true),
            log_searches: flag(SETTING_LOG_SEARCHES, true),
            notify_email: get(SETTING_NOTIFY_EMAIL)
                .and_then(|v| v.as_str().map(|s| s.trim().to_string()))
                .unwrap_or_default(),
        }
    }
}

// ---------------------------------------------------------------------------
// spaces
// ---------------------------------------------------------------------------

/// What a space holds: `(key, name, one item, what it is like, usual address)`.
pub const KINDS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "guide",
        "Documentation",
        "page",
        "Pages people read through: the contents beside every page, with previous and next.",
        "docs",
    ),
    ("help", "Helpdesk", "answer", "Questions people look up, grouped by subject, one answer at a time.", "helpdesk"),
    (
        "updates",
        "Updates",
        "update",
        "What changed in the product, newest first, each with its date, version and labels.",
        "updates",
    ),
];

/// The kind for a stored or posted key.
pub fn kind(key: &str) -> &'static (&'static str, &'static str, &'static str, &'static str, &'static str) {
    KINDS.iter().find(|k| k.0 == key.trim()).unwrap_or(&KINDS[0])
}

/// The space a site starts with for a kind.
pub fn first_space(key: &str) -> Space {
    let k = kind(key);
    Space {
        name: k.1.into(),
        path: k.4.into(),
        kind: k.0.into(),
        sort_order: KINDS.iter().position(|x| x.0 == k.0).unwrap_or(0) as i64,
        ..Default::default()
    }
}

/// What an update brings: `(key, name)`.
pub const LABELS: &[(&str, &str)] =
    &[("new", "New"), ("improved", "Improved"), ("fixed", "Fixed"), ("security", "Security"), ("removed", "Removed")];

/// The labels in a stored or typed list, in the order of [`LABELS`].
pub fn labels(raw: &str) -> Vec<(&'static str, &'static str)> {
    let given: Vec<String> = raw.split(',').map(|l| l.trim().to_lowercase()).collect();
    LABELS.iter().filter(|l| given.iter().any(|g| g == l.0)).copied().collect()
}

pub const ACCESS: &[(&str, &str)] =
    &[("public", "Everyone"), ("members", "Signed-in members"), ("paid", "Paid members")];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    pub id: String,
    pub name: String,
    /// One to three lowercase segments, no slashes at the ends: "docs".
    pub path: String,
    pub intro: String,
    /// A key of [`KINDS`].
    pub kind: String,
    /// A hidden space shows nowhere.
    pub visible: bool,
    /// A key of [`ACCESS`].
    pub access: String,
    pub search_hint: String,
    pub contact_text: String,
    pub contact_label: String,
    pub contact_url: String,
    pub sort_order: i64,
}

impl Default for Space {
    fn default() -> Self {
        Space {
            id: String::new(),
            name: "Documentation".into(),
            path: "docs".into(),
            intro: String::new(),
            kind: "guide".into(),
            visible: true,
            access: "public".into(),
            search_hint: String::new(),
            contact_text: String::new(),
            contact_label: String::new(),
            contact_url: String::new(),
            sort_order: 0,
        }
    }
}

impl Space {
    /// An address in this space as the visitor sees it, with the install's
    /// base path: `link("menus/")` → `/docs/menus/`.
    pub fn link(&self, tail: &str) -> String {
        crate::url::base(&self.public_path(tail))
    }

    /// The same without the install's base path.
    pub fn public_path(&self, tail: &str) -> String {
        format!("/{}/{}", self.path, tail.trim_start_matches('/'))
    }

    /// The path as one word, for template names and theme filters:
    /// "help/pro" → "help-pro".
    pub fn key(&self) -> String {
        self.path.replace('/', "-")
    }

    pub fn is_guide(&self) -> bool {
        self.kind == "guide"
    }

    pub fn is_updates(&self) -> bool {
        self.kind == "updates"
    }

    /// Whether a reader may open it. `status` is the member's, empty for a
    /// visitor who is not signed in.
    pub fn admits(&self, status: &str) -> bool {
        match self.access.as_str() {
            "public" => true,
            "paid" => matches!(status, "paid" | "comped" | "gift"),
            _ => !status.is_empty(),
        }
    }
}

/// First segments a space may not take: the server's own roots and the other
/// apps'.
const TAKEN_ROOTS: &[&str] = &[
    "ghost",
    "vuuut",
    "members",
    "content",
    "assets",
    "public",
    "private",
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
    "institute",
    "affiliates",
    "notices",
    "notice-boards",
    "doc-spaces",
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
    "r",
    "rss",
    "unsubscribe",
    "webmentions",
    "cookies",
    "support",
    "ads",
    "popups",
    "go",
    "email",
];

/// A space's address from what was typed.
pub fn clean_path(raw: &str) -> Option<String> {
    let clean = crate::ecom::clean_address(raw.trim().trim_matches('/'))?;
    let first = clean.split('/').next().unwrap_or_default();
    (!clean.is_empty() && !TAKEN_ROOTS.contains(&first)).then_some(clean)
}

/// The space a public address belongs to, and the rest of the address after
/// the space's path ("" for its front page). The longest path wins, so
/// "help/pro" is found before "help".
pub fn match_space<'a>(spaces: &'a [Space], path: &str) -> Option<(&'a Space, String)> {
    let p = path.trim_start_matches('/');
    spaces
        .iter()
        .filter(|s| s.visible)
        .filter_map(|s| {
            let rest = p.strip_prefix(s.path.as_str())?;
            (rest.is_empty() || rest.starts_with('/')).then(|| (s, rest.trim_start_matches('/').to_string()))
        })
        .max_by_key(|(s, _)| s.path.len())
}

/// Slugs an article may not take: they are the space's own addresses.
pub const RESERVED_SLUGS: &[&str] = &["search", "assets", "page", "rss"];

/// An article's slug from the wanted one or its title.
pub fn base_slug(wanted: &str, title: &str) -> String {
    let slug = slugify(if wanted.trim().is_empty() { title } else { wanted });
    if slug.is_empty() {
        "article".into()
    } else if RESERVED_SLUGS.contains(&slug.as_str()) {
        format!("{slug}-article")
    } else {
        slug
    }
}

/// A space rebuilt from the settings form. The caller checks that no other
/// space has the path.
pub fn space_from_form(get: impl Fn(&str) -> String) -> Result<Space, String> {
    let name = clean(&get("name"), 120);
    if name.is_empty() {
        return Err("A space needs a name.".into());
    }
    let wanted = get("path");
    let path = clean_path(if wanted.trim().is_empty() { &name } else { &wanted })
        .ok_or("That address is taken by another part of the site, or has characters it can't have.")?;
    let url = get("contact_url");
    let contact_url = if url.trim().is_empty() {
        String::new()
    } else {
        safe_link(&url).ok_or("The contact link must be a page on this site, an https address or mailto:.")?
    };
    Ok(Space {
        id: String::new(),
        name,
        path,
        intro: clean_text(&get("intro"), 600),
        kind: kind(&get("kind")).0.into(),
        visible: get("visible") == "1",
        access: ACCESS.iter().map(|a| a.0).find(|a| *a == get("access")).unwrap_or("public").into(),
        search_hint: clean(&get("search_hint"), 120),
        contact_text: clean(&get("contact_text"), 400),
        contact_label: clean(&get("contact_label"), 60),
        contact_url,
        sort_order: get("sort_order").trim().parse::<i64>().unwrap_or(0).clamp(0, 999),
    })
}

/// A page on this site, an http(s) address, `mailto:`, or a `#` link such as
/// `#chat`.
pub fn safe_link(raw: &str) -> Option<String> {
    let v = clean(raw, 500);
    if v.contains(['"', '<', '>', ' ']) {
        return None;
    }
    if (v.starts_with('/') && !v.starts_with("//")) || v.starts_with('#') {
        return Some(v);
    }
    if let Some(mail) = v.strip_prefix("mailto:") {
        return crate::directory::is_email(mail.split('?').next().unwrap_or_default()).then_some(v.clone());
    }
    crate::directory::safe_url(&v)
}

// ---------------------------------------------------------------------------
// articles
// ---------------------------------------------------------------------------

/// What saving the editor writes, except the body, which the admin renders.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArticleInput {
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub keywords: String,
    pub section_id: String,
    pub published: bool,
    pub featured: bool,
    /// An update's version, as the product writes it: "2.4".
    pub version: String,
    /// Keys of [`LABELS`], comma-separated.
    pub labels: String,
    /// The day of an update, `YYYY-MM-DD HH:MM:SS`; empty keeps what it had.
    pub published_at: String,
    pub seo_title: String,
    pub seo_description: String,
}

/// `labels` as they are stored.
pub fn label_keys(raw: &str) -> String {
    labels(raw).iter().map(|l| l.0).collect::<Vec<_>>().join(",")
}

impl ArticleInput {
    pub fn from_form(get: impl Fn(&str) -> String) -> Result<Self, String> {
        let title = clean(&get("title"), MAX_TITLE);
        if title.is_empty() {
            return Err("An article needs a title.".into());
        }
        // An update can be dated back, not forward: nothing here is scheduled.
        let published_at = stamp(&get("date"));
        if published_at.get(..10).unwrap_or_default() > &crate::dates::now_db()[..10] {
            return Err("The date can't be in the future.".into());
        }
        Ok(ArticleInput {
            slug: base_slug(&get("slug"), &title),
            title,
            summary: clean(&get("summary"), MAX_SUMMARY),
            keywords: clean(&get("keywords"), MAX_KEYWORDS),
            section_id: Some(get("section_id")).filter(|s| crate::ids::is_objectid(s)).unwrap_or_default(),
            published: get("status") == "published",
            featured: get("featured") == "1",
            version: clean(&get("version"), 40),
            labels: label_keys(&get("labels")),
            published_at,
            seo_title: clean(&get("seo_title"), 191),
            seo_description: clean(&get("seo_description"), 400),
        })
    }
}

fn untag(html: &str) -> String {
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
    TAG.replace_all(html, "")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .trim()
        .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: u8,
    pub id: String,
    pub text: String,
}

/// The article's `h2` and `h3` headings that can be linked to.
pub fn contents(html: &str) -> Vec<Heading> {
    static H: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<h([23])\b([^>]*)>(.*?)</h[23]>").unwrap());
    static ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bid="([^"]+)""#).unwrap());
    H.captures_iter(html)
        .filter_map(|c| {
            let id = ID.captures(&c[2])?[1].to_string();
            let text = untag(&c[3]);
            (!text.is_empty()).then(|| Heading { level: if &c[1] == "2" { 2 } else { 3 }, id, text })
        })
        .collect()
}

/// The share of answers that said yes, once there are any.
pub fn helpful_percent(yes: i64, no: i64) -> Option<i64> {
    (yes + no > 0).then(|| (yes * 100 + (yes + no) / 2) / (yes + no))
}

// ---------------------------------------------------------------------------
// search
// ---------------------------------------------------------------------------

/// One published article as search sees it: folded text to match, and the
/// body as written for the passage shown under the result.
#[derive(Debug, Clone, Default)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub section: String,
    pub url: String,
    pub body: String,
    n_title: String,
    n_summary: String,
    n_keywords: String,
    n_headings: String,
    n_body: String,
}

impl Entry {
    pub fn new(
        id: &str,
        title: &str,
        summary: &str,
        keywords: &str,
        html: &str,
        body: &str,
        section: &str,
        url: &str,
    ) -> Entry {
        let body: String = body.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60_000).collect();
        let headings = contents(html).into_iter().map(|h| h.text).collect::<Vec<_>>().join(" · ");
        Entry {
            id: id.into(),
            title: title.into(),
            summary: summary.into(),
            section: section.into(),
            url: url.into(),
            n_title: site_search::normalize(title),
            n_summary: site_search::normalize(summary),
            n_keywords: site_search::normalize(keywords),
            n_headings: site_search::normalize(&headings),
            n_body: site_search::normalize(&body),
            body,
        }
    }
}

/// Words a question is asked with, which say nothing about its answer.
const FILLER: &[&str] = &[
    "a", "an", "and", "are", "can", "cant", "do", "does", "doesn", "don", "for", "from", "get", "how", "i", "in", "is",
    "it", "me", "my", "of", "on", "or", "s", "t", "the", "to", "what", "when", "where", "why", "with", "you", "your",
];

/// How well `word` sits in a folded field: 0 absent, 1 inside a word, 2 at
/// the start of one, 3 a whole word.
fn fit(field: &str, word: &str) -> i64 {
    let mut best = 0;
    let mut from = 0;
    while let Some(at) = field[from..].find(word) {
        let start = from + at;
        let end = start + word.len();
        let left = !field[..start].chars().next_back().is_some_and(char::is_alphanumeric);
        let right = !field[end..].chars().next().is_some_and(char::is_alphanumeric);
        best = best.max(match (left, right) {
            (true, true) => 3,
            (true, false) => 2,
            _ => 1,
        });
        if best == 3 {
            break;
        }
        from = end;
    }
    best
}

fn score(e: &Entry, word: &str) -> i64 {
    // A short word inside another says nothing: "tax" yes, "ad" in "read" no.
    let worth = |field: &str, weight: i64| match fit(field, word) {
        3 => weight * 3,
        2 => weight * 2,
        1 if word.len() > 3 => weight,
        _ => 0,
    };
    worth(&e.n_title, 12)
        + worth(&e.n_keywords, 8)
        + worth(&e.n_headings, 6)
        + worth(&e.n_summary, 4)
        + worth(&e.n_body, 2)
}

/// The entries that answer `query`, best first, with their scores. Every word
/// has to be somewhere in an entry; when no entry has them all, those with
/// some are offered instead, so a question typed in full still finds a page.
pub fn search<'a>(entries: &'a [Entry], query: &str) -> Vec<(&'a Entry, i64)> {
    let all = site_search::terms(query);
    let mut words: Vec<String> = all.iter().filter(|w| !FILLER.contains(&w.as_str())).cloned().collect();
    if words.is_empty() {
        words = all;
    }
    if words.is_empty() {
        return Vec::new();
    }
    let phrase = words.join(" ");
    let mut hits: Vec<(&Entry, i64, usize)> = entries
        .iter()
        .filter_map(|e| {
            let scores: Vec<i64> = words.iter().map(|w| score(e, w)).collect();
            let found = scores.iter().filter(|s| **s > 0).count();
            let bonus = if words.len() > 1 && e.n_title.contains(&phrase) { 30 } else { 0 };
            (found > 0).then(|| (e, scores.iter().sum::<i64>() + bonus, found))
        })
        .collect();
    let most = hits.iter().map(|h| h.2).max().unwrap_or(0);
    hits.retain(|h| h.2 == most);
    hits.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.title.len().cmp(&b.0.title.len())));
    hits.into_iter().map(|(e, s, _)| (e, s)).collect()
}

/// The words shown under a result: its summary when a searched word is in it
/// or nothing better is, else the passage of the body around the match.
pub fn passage(e: &Entry, query: &str) -> String {
    let words: Vec<Vec<String>> =
        site_search::terms(query).into_iter().filter(|w| !FILLER.contains(&w.as_str())).map(|w| vec![w]).collect();
    let has = |field: &str| words.iter().flatten().any(|w| field.contains(w.as_str()));
    if !e.summary.is_empty() && (has(&e.n_summary) || !has(&e.n_body)) {
        return e.summary.clone();
    }
    site_search::snippet(&e.body, &words, 170).0
}

/// A search as it is kept for the Searches screen: folded and trimmed, and
/// nothing shorter than three letters.
pub fn log_form(query: &str) -> Option<String> {
    let q = site_search::normalize(&clean(query, 100)).split_whitespace().collect::<Vec<_>>().join(" ");
    (q.chars().count() >= 3).then_some(q)
}

// ---------------------------------------------------------------------------
// Markdown in and out
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportSection {
    pub slug: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportArticle {
    /// The section's slug, or empty.
    pub section: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub keywords: String,
    pub draft: bool,
    pub featured: bool,
    pub version: String,
    pub labels: String,
    /// The day of an update, as `updated_at`.
    pub published_at: String,
    pub seo_title: String,
    pub seo_description: String,
    /// `YYYY-MM-DD HH:MM:SS`, or empty.
    pub updated_at: String,
    pub markdown: String,
}

/// An import: sections in order, and articles in order within them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Import {
    pub sections: Vec<ImportSection>,
    pub articles: Vec<ImportArticle>,
}

/// `10-first-steps` → (10, "first-steps"). Without a number, the last place.
fn numbered(name: &str) -> (u32, &str) {
    match name.split_once(['-', '_', ' ', '.']) {
        Some((n, rest)) if !rest.is_empty() && n.len() <= 5 && n.bytes().all(|b| b.is_ascii_digit()) => {
            (n.parse().unwrap_or(u32::MAX), rest)
        }
        _ => (u32::MAX, name),
    }
}

/// `first-steps` → "First steps".
fn spoken(slug: &str) -> String {
    let words = slug.replace(['-', '_'], " ");
    let mut c = words.trim().chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// A file's front matter and its body.
fn front_matter(text: &str) -> (HashMap<String, String>, String) {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text).replace("\r\n", "\n");
    let Some((head, body)) = text.strip_prefix("---\n").and_then(|r| r.split_once("\n---\n")) else {
        return (HashMap::new(), text);
    };
    let map = match serde_yaml::from_str::<serde_yaml::Value>(head) {
        Ok(serde_yaml::Value::Mapping(m)) => m
            .into_iter()
            .filter_map(|(k, v)| {
                let value = match v {
                    serde_yaml::Value::String(s) => s,
                    serde_yaml::Value::Bool(b) => b.to_string(),
                    serde_yaml::Value::Number(n) => n.to_string(),
                    serde_yaml::Value::Sequence(l) => {
                        l.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")
                    }
                    _ => return None,
                };
                Some((k.as_str()?.to_lowercase(), value))
            })
            .collect(),
        _ => HashMap::new(),
    };
    (map, body.trim_start_matches('\n').to_string())
}

/// `2026-12-22`, with or without a time → a stored timestamp.
fn stamp(raw: &str) -> String {
    let v = raw.trim().replace('T', " ");
    let day = v.get(..10).unwrap_or_default();
    if chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").is_err() {
        return String::new();
    }
    let time = v.get(11..19).filter(|t| chrono::NaiveTime::parse_from_str(t, "%H:%M:%S").is_ok());
    format!("{day} {}", time.unwrap_or("00:00:00"))
}

/// `a/b/../c.md` → `a/c.md`.
fn resolve(dir: &str, target: &str) -> String {
    let mut out: Vec<&str> = if target.starts_with('/') { Vec::new() } else { dir.split('/').collect() };
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            p => out.push(p),
        }
    }
    out.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/")
}

/// Read a folder of Markdown files: `(path, text)` pairs, `/` between
/// folders. The folder a file is in is its section; `_index.md` in a folder
/// names and describes it; a number in front of a file or folder is its
/// place. `link` makes an article's address from its slug, for the links
/// between files.
pub fn read_import(files: &[(String, String)], link: impl Fn(&str) -> String) -> Result<Import, String> {
    let mut pages: Vec<(&str, &str, &str)> = files
        .iter()
        .filter(|(p, _)| {
            let low = p.to_lowercase();
            (low.ends_with(".md") || low.ends_with(".markdown"))
                && !p.split('/').any(|s| s.starts_with('.') || s == "__MACOSX" || s == "node_modules")
        })
        .map(|(p, text)| {
            let p = p.trim_matches('/');
            let (dir, name) = p.rsplit_once('/').unwrap_or(("", p));
            (dir, name, text.as_str())
        })
        .collect();
    if pages.is_empty() {
        return Err("There are no Markdown files (.md) in it.".into());
    }
    if pages.len() > MAX_IMPORT_FILES {
        return Err(format!("That is more than {MAX_IMPORT_FILES} files. Import it in parts."));
    }
    // By number, then by name; the same for the folders above.
    let place = |dir: &str| -> Vec<(u32, String)> {
        dir.split('/')
            .map(|d| {
                let (n, rest) = numbered(d);
                (n, rest.to_lowercase())
            })
            .collect()
    };
    pages.sort_by_cached_key(|(dir, name, _)| {
        let (n, rest) = numbered(name);
        (place(dir), n, rest.to_lowercase())
    });
    let is_index = |name: &str| matches!(name.to_lowercase().as_str(), "_index.md" | "_index.markdown");
    // One folder and nothing said about it is the folder that was zipped,
    // not a section.
    let only_folder = {
        let first = pages[0].0;
        pages.iter().all(|(d, n, _)| *d == first && !is_index(n))
    };

    let mut out = Import::default();
    let mut slug_of: HashMap<String, String> = HashMap::new();
    let mut sources: Vec<String> = Vec::new();
    for (dir, name, text) in &pages {
        let (meta, body) = front_matter(text);
        let get =
            |keys: &[&str]| keys.iter().find_map(|k| meta.get(*k)).map(|v| v.trim().to_string()).unwrap_or_default();
        let folder = dir.rsplit('/').next().unwrap_or_default();
        let mut section = String::new();
        if !only_folder && !folder.is_empty() {
            section = slugify(numbered(folder).1);
            if !section.is_empty() && !out.sections.iter().any(|s| s.slug == section) {
                out.sections.push(ImportSection {
                    slug: section.clone(),
                    name: spoken(numbered(folder).1),
                    ..Default::default()
                });
            }
        }
        if is_index(name) {
            if let Some(s) = out.sections.iter_mut().find(|s| s.slug == section) {
                let title = clean(&get(&["title", "name"]), 80);
                if !title.is_empty() {
                    s.name = title;
                }
                s.description = clean(&get(&["description", "summary", "excerpt"]), 300);
            }
            continue;
        }
        let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
        let (_, stem) = numbered(stem);
        let mut body = body;
        let mut title = clean(&get(&["title"]), MAX_TITLE);
        if title.is_empty() {
            // The first line's `# Heading` is the title, and is not repeated.
            let start = body.trim_start().to_string();
            if let Some(rest) = start.strip_prefix("# ") {
                let (line, rest) = rest.split_once('\n').unwrap_or((rest, ""));
                title = clean(&line.replace(['*', '`'], ""), MAX_TITLE);
                body = rest.trim_start_matches('\n').to_string();
            } else {
                title = spoken(stem);
            }
        }
        let wanted = get(&["slug"]);
        let mut slug = base_slug(if wanted.is_empty() { stem } else { &wanted }, &title);
        if out.articles.iter().any(|a| a.slug == slug) {
            let base = slug.clone();
            let mut n = 2;
            while out.articles.iter().any(|a| a.slug == slug) {
                slug = format!("{base}-{n}");
                n += 1;
            }
        }
        slug_of.insert(resolve(dir, name), slug.clone());
        sources.push(dir.to_string());
        out.articles.push(ImportArticle {
            section,
            slug,
            title,
            summary: clean(&get(&["summary", "excerpt", "description"]), MAX_SUMMARY),
            keywords: clean(&get(&["keywords", "tags"]), MAX_KEYWORDS),
            draft: get(&["draft"]) == "true" || get(&["status"]) == "draft",
            featured: get(&["featured"]) == "true",
            version: clean(&get(&["version"]), 40),
            labels: label_keys(&get(&["labels"])),
            published_at: stamp(&get(&["published", "published_at", "date"])),
            seo_title: clean(&get(&["seo_title", "meta_title"]), 191),
            seo_description: clean(&get(&["seo_description", "meta_description"]), 400),
            updated_at: stamp(&get(&["updated", "updated_at", "lastmod"])),
            markdown: body.trim_end().to_string(),
        });
    }
    if out.articles.is_empty() {
        return Err("There are no articles in it, only section files.".into());
    }
    // [Menus](../design/20-menus.md#extra) → the article's address.
    static LINK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\]\(([^)\s:#]+\.(?:md|markdown))(#[^)\s]*)?\)").unwrap());
    for (a, dir) in out.articles.iter_mut().zip(&sources) {
        a.markdown = LINK
            .replace_all(&a.markdown, |c: &regex::Captures<'_>| match slug_of.get(&resolve(dir, &c[1])) {
                Some(slug) => format!("]({}{})", link(slug), c.get(2).map_or("", |m| m.as_str())),
                None => c[0].to_string(),
            })
            .into_owned();
    }
    Ok(out)
}

/// One `key: "value"` line of front matter.
fn front_line(key: &str, value: &str) -> String {
    if value.is_empty() {
        String::new()
    } else {
        // A JSON string is a YAML string.
        format!("{key}: {}\n", serde_json::Value::String(value.into()))
    }
}

/// An article as the file [`read_import`] reads back.
pub fn export_file(a: &ImportArticle) -> String {
    let mut out = String::from("---\n");
    out.push_str(&front_line("title", &a.title));
    out.push_str(&front_line("slug", &a.slug));
    out.push_str(&front_line("summary", &a.summary));
    out.push_str(&front_line("keywords", &a.keywords));
    out.push_str(&front_line("seo_title", &a.seo_title));
    out.push_str(&front_line("seo_description", &a.seo_description));
    out.push_str(&front_line("updated", &a.updated_at));
    out.push_str(&front_line("published", &a.published_at));
    out.push_str(&front_line("version", &a.version));
    out.push_str(&front_line("labels", &a.labels.replace(',', ", ")));
    if a.draft {
        out.push_str("draft: true\n");
    }
    if a.featured {
        out.push_str("featured: true\n");
    }
    out.push_str("---\n\n");
    out.push_str(a.markdown.trim());
    out.push('\n');
    out
}

/// A section as its folder's `_index.md`.
pub fn export_section(name: &str, description: &str) -> String {
    format!("---\n{}{}---\n", front_line("title", name), front_line("description", description))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn space(path: &str) -> Space {
        Space { id: path.into(), path: path.into(), ..Default::default() }
    }

    #[test]
    fn a_space_cannot_take_an_address_the_site_needs() {
        assert_eq!(clean_path("/Docs/"), Some("docs".into()));
        assert_eq!(clean_path("help/pro"), Some("help/pro".into()));
        for taken in ["", "shop", "vuuut/docs", "members", "doc-spaces", "a/b/c/d"] {
            assert_eq!(clean_path(taken), None, "{taken}");
        }
    }

    #[test]
    fn the_longest_space_answers_and_a_hidden_one_does_not() {
        let mut all = vec![space("help"), space("help/pro")];
        let hit = |all: &[Space], p: &str| match_space(all, p).map(|(s, rest)| (s.path.clone(), rest));
        assert_eq!(hit(&all, "/help/pro/billing/"), Some(("help/pro".into(), "billing/".into())));
        assert_eq!(hit(&all, "/help/billing/"), Some(("help".into(), "billing/".into())));
        assert_eq!(hit(&all, "/helpful/"), None);
        all[1].visible = false;
        assert_eq!(hit(&all, "/help/pro/"), Some(("help".into(), "pro/".into())));
    }

    #[test]
    fn a_space_opens_for_those_it_says() {
        let s = |access: &str| Space { access: access.into(), ..Default::default() };
        assert!(s("public").admits(""));
        assert!(!s("members").admits("") && s("members").admits("free"));
        assert!(!s("paid").admits("free") && s("paid").admits("comped"));
    }

    #[test]
    fn contact_links_cannot_run_scripts() {
        for ok in ["/contact/", "#chat", "https://example.com/help", "mailto:help@example.com?subject=Hi"] {
            assert_eq!(safe_link(ok).as_deref(), Some(ok));
        }
        for bad in ["javascript:alert(1)", "//evil.test", "mailto:nobody", "/a\"onclick=x"] {
            assert_eq!(safe_link(bad), None, "{bad}");
        }
    }

    #[test]
    fn an_update_keeps_known_labels_and_a_real_past_date() {
        let form = |date: &str| {
            let date = date.to_string();
            ArticleInput::from_form(move |k| match k {
                "title" => "Faster search".into(),
                "labels" => "Fixed, new,<b>".into(),
                "date" => date.clone(),
                _ => String::new(),
            })
        };
        let a = form("2026-01-02").unwrap();
        assert_eq!((a.labels.as_str(), a.published_at.as_str()), ("new,fixed", "2026-01-02 00:00:00"));
        assert_eq!(form("soon").unwrap().published_at, "");
        assert!(form("2999-01-01").is_err());
    }

    #[test]
    fn contents_lists_headings_that_can_be_linked() {
        let html = r#"<h2 id="set-up">Set <em>up</em></h2><p>x</p><h3 id="a-b">A &amp; B</h3><h2>No id</h2><h4 id="deep">Deep</h4>"#;
        let c = contents(html);
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].level, c[0].id.as_str(), c[0].text.as_str()), (2, "set-up", "Set up"));
        assert_eq!((c[1].level, c[1].text.as_str()), (3, "A & B"));
    }

    fn entries() -> Vec<Entry> {
        let e = |id: &str, title: &str, summary: &str, body: &str| {
            Entry::new(id, title, summary, "", &format!("<h2 id=\"x\">{title}</h2>"), body, "", "/")
        };
        vec![
            e("menus", "Menus", "The main and footer menus.", "Drag items to reorder them. A logo is in General."),
            e("general", "General settings", "Logo, colours and time zone.", "Upload a publication logo."),
            e("pay", "Payments", "Connecting Stripe.", "Card payments. Read about tax."),
        ]
    }

    #[test]
    fn search_puts_what_a_page_is_about_first() {
        let all = entries();
        let ids = |q: &str| search(&all, q).iter().map(|(e, _)| e.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids("menus"), ["menus"]);
        assert_eq!(ids("logo"), ["general", "menus"]);
        // A question typed in full, and a word nobody wrote.
        assert_eq!(ids("How do I change my logo?")[0], "general");
        assert_eq!(ids("stripe unicorns"), ["pay"]);
        assert!(ids("unicorns").is_empty() && ids("  ").is_empty());
        // "ad" is inside "read"; that is not a match.
        assert!(ids("ad").is_empty());
    }

    #[test]
    fn a_result_shows_the_words_it_was_found_by() {
        let all = entries();
        assert_eq!(passage(&all[2], "stripe"), "Connecting Stripe.");
        assert!(passage(&all[2], "tax").contains("tax"));
    }

    #[test]
    fn a_folder_of_markdown_becomes_sections_and_linked_articles() {
        let f = |p: &str, t: &str| (p.to_string(), t.to_string());
        let files = [
            f("docs/20-design/20-menus.md", "---\ntitle: \"Menus: main & footer\"\nexcerpt: Two menus.\nupdated: 2026-12-22\n---\nSee [start](../10-start/10-first-steps.md#one), [web](https://a.test/x.md)."),
            f("docs/20-design/10-themes.md", "# Themes\n\nPick one."),
            f("docs/10-start/_index.md", "---\ntitle: Getting started\ndescription: Begin here.\n---\n"),
            f("docs/10-start/10-first-steps.md", "Hello."),
            f("docs/10-start/.hidden.md", "no"),
            f("docs/10-start/photo.png", "no"),
        ];
        let i = read_import(&files, |slug| format!("/docs/{slug}/")).unwrap();
        assert_eq!(
            i.sections.iter().map(|s| (s.slug.as_str(), s.name.as_str())).collect::<Vec<_>>(),
            [("start", "Getting started"), ("design", "Design")]
        );
        assert_eq!(i.sections[0].description, "Begin here.");
        let titles: Vec<&str> = i.articles.iter().map(|a| a.title.as_str()).collect();
        assert_eq!(titles, ["First steps", "Themes", "Menus: main & footer"]);
        assert_eq!(i.articles[1].markdown, "Pick one.");
        let menus = &i.articles[2];
        assert_eq!(
            (menus.slug.as_str(), menus.section.as_str(), menus.summary.as_str()),
            ("menus", "design", "Two menus.")
        );
        assert_eq!(menus.updated_at, "2026-12-22 00:00:00");
        assert!(
            menus.markdown.contains("[start](/docs/first-steps/#one)")
                && menus.markdown.contains("(https://a.test/x.md)")
        );
    }

    #[test]
    fn one_zipped_folder_is_not_a_section_and_nothing_is_an_error() {
        let f = |p: &str| (p.to_string(), "text".to_string());
        let i = read_import(&[f("help/a.md"), f("help/b.md")], |s| s.into()).unwrap();
        assert!(i.sections.is_empty() && i.articles.iter().all(|a| a.section.is_empty()));
        assert!(read_import(&[f("help/a.txt")], |s| s.into()).is_err());
        // Two files with one name keep both.
        let i = read_import(&[f("x/a.md"), f("y/a.md")], |s| s.into()).unwrap();
        assert_eq!(i.articles.iter().map(|a| a.slug.as_str()).collect::<Vec<_>>(), ["a", "a-2"]);
    }

    #[test]
    fn an_export_reads_back_as_it_was() {
        let a = ImportArticle {
            slug: "tax".into(),
            title: "Tax: \"VAT\" & GST".into(),
            summary: "One rate.".into(),
            keywords: "vat, gst".into(),
            draft: true,
            featured: true,
            version: "2.4".into(),
            labels: "new,fixed".into(),
            published_at: "2026-12-20 00:00:00".into(),
            updated_at: "2026-12-22 08:00:00".into(),
            markdown: "Set a **rate**.\n\n---\n\nMore.".into(),
            ..Default::default()
        };
        let i = read_import(&[("10-tax.md".into(), export_file(&a))], |s| s.into()).unwrap();
        assert_eq!(i.articles, [a]);
    }
}
