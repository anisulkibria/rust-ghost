//! Tools → Reviews: the rules, the arithmetic and the markup.
//!
//! One review is about one *subject*: the business itself (`site`), or one
//! thing an app keeps — a course, a podcast show, a portfolio project, a
//! product, a directory listing, a property, a booking service, an event.
//! The apps used to keep reviews of their own (LMS course reviews, podcast
//! listener reviews, portfolio testimonials); they now read and write here,
//! so a site has one moderation queue, one set of rules and one look.
//!
//! A testimonial is a review with no stars (`rating` 0): a quote with a name,
//! a role and a company.
//!
//! What is here has no database: validation ([`ReviewInput::from_form`],
//! [`visitor_review`]), the summary ([`Summary`]), what a theme sees
//! ([`review_json`]) and the HTML a placeholder becomes ([`render`]). The
//! queries are `vuuut_db::repos::reviews`, the public half
//! `vuuut_front::reviews`.

use serde_json::{json, Value};
use std::collections::HashMap;

pub use crate::sliders::esc;

// ---------------------------------------------------------------------------
// vocabulary
// ---------------------------------------------------------------------------

/// What a review can be about: key, label (plural), the app that owns it.
pub const SUBJECTS: &[(&str, &str, &str)] = &[
    ("site", "The business", ""),
    ("course", "Courses", "lms"),
    ("show", "Podcast shows", "podcast"),
    ("project", "Portfolio projects", "portfolio"),
    ("product", "Products", "ecom"),
    ("listing", "Directory listings", "directories"),
    ("property", "Properties", "properties"),
    ("service", "Booking services", "booking"),
    ("event", "Events", "events"),
];

pub fn is_subject(key: &str) -> bool {
    SUBJECTS.iter().any(|(k, _, _)| *k == key)
}

pub fn subject_label(key: &str) -> &'static str {
    SUBJECTS.iter().find(|(k, _, _)| *k == key).map(|(_, l, _)| *l).unwrap_or("The business")
}

/// Where a review was written: key, label.
pub const SOURCES: &[(&str, &str)] = &[
    ("site", "On this site"),
    ("google", "Google"),
    ("facebook", "Facebook"),
    ("trustpilot", "Trustpilot"),
    ("yelp", "Yelp"),
    ("tripadvisor", "Tripadvisor"),
    ("apple", "Apple Podcasts"),
    ("spotify", "Spotify"),
    ("email", "Email"),
    ("social", "Social media"),
    ("direct", "Sent to us"),
    ("other", "Elsewhere"),
];

pub fn source_label(key: &str) -> &'static str {
    SOURCES.iter().find(|(k, _)| *k == key).map(|(_, l)| *l).unwrap_or("Elsewhere")
}

/// `pending` waits for an editor; `published` shows; `hidden` and `spam`
/// never show.
pub const STATUSES: &[(&str, &str)] =
    &[("pending", "Waiting"), ("published", "Published"), ("hidden", "Hidden"), ("spam", "Spam")];

pub fn is_status(key: &str) -> bool {
    STATUSES.iter().any(|(k, _)| *k == key)
}

/// How a block of reviews is laid out.
pub const LAYOUTS: &[(&str, &str, &str)] = &[
    ("grid", "Cards", "Cards in a grid, two or three across"),
    ("list", "List", "One under another, with the summary beside"),
    ("carousel", "Carousel", "A row that scrolls sideways"),
    ("quote", "Spotlight", "One big quote at a time"),
    ("badge", "Badge", "Only the score and the count"),
];

pub fn is_layout(key: &str) -> bool {
    LAYOUTS.iter().any(|(k, _, _)| *k == key)
}

pub const SETTING_COLLECT: &str = "reviews_collect";
pub const SETTING_MODERATE: &str = "reviews_moderate";
pub const SETTING_COURSES: &str = "reviews_courses";

/// Visitors' reviews sent faster than this are a bot's.
pub const MIN_FILL_MS: i64 = 3_000;
pub const MAX_BODY: usize = 5_000;
pub const MAX_REPLY: usize = 2_000;

/// What Settings → Reviews holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Who may write a review of the business on the site: `off`, `members`
    /// or `anyone`.
    pub collect: String,
    /// Which new reviews wait for approval: `all`, `visitors` (everybody who
    /// is not a signed-in member) or `none`.
    pub moderate: String,
    /// Students may review the courses they are enrolled on.
    pub courses: bool,
}

impl Settings {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Settings {
        let collect = get(SETTING_COLLECT)
            .filter(|v| ["off", "members", "anyone"].contains(&v.as_str()))
            .unwrap_or_else(|| "anyone".into());
        let moderate = get(SETTING_MODERATE)
            .filter(|v| ["all", "visitors", "none"].contains(&v.as_str()))
            .unwrap_or_else(|| "visitors".into());
        let courses = get(SETTING_COURSES).map(|v| v == "true").unwrap_or(true);
        Settings { collect, moderate, courses }
    }

    /// The status a new review from this writer starts in.
    pub fn first_status(&self, member: bool) -> &'static str {
        match self.moderate.as_str() {
            "none" => "published",
            "visitors" if member => "published",
            _ => "pending",
        }
    }

    /// Whether a visitor (`member` = signed in) may write about `subject`.
    pub fn may_write(&self, subject: &str, member: bool) -> bool {
        match subject {
            "course" => self.courses && member,
            _ => match self.collect.as_str() {
                "anyone" => true,
                "members" => member,
                _ => false,
            },
        }
    }
}

// ---------------------------------------------------------------------------
// input
// ---------------------------------------------------------------------------

/// A review as staff write or edit it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReviewInput {
    pub subject: String,
    pub subject_id: String,
    pub author: String,
    pub email: String,
    pub role: String,
    pub company: String,
    pub photo: String,
    pub rating: i64,
    pub title: String,
    pub body: String,
    pub source: String,
    pub status: String,
    pub featured: bool,
    pub sort_order: i64,
    pub reply: String,
    /// `YYYY-MM-DD` when the review was written somewhere else first; empty
    /// keeps the date it has.
    pub written_on: String,
}

fn clip(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}

/// One line: no control characters, no line breaks.
fn line(s: &str, max: usize) -> String {
    clip(&s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>(), max)
}

/// Text: line breaks kept (as `\n`), other control characters dropped.
fn text(s: &str, max: usize) -> String {
    let s = s.replace("\r\n", "\n").replace('\r', "\n");
    clip(&s.chars().filter(|c| *c == '\n' || !c.is_control()).collect::<String>(), max)
}

/// A photo: an address on this site (`/content/images/…`) or http(s).
pub fn clean_photo(v: &str) -> String {
    let v = v.trim();
    if v.starts_with('/') && !v.starts_with("//") || v.starts_with("https://") || v.starts_with("http://") {
        if v.len() <= 500 && !v.contains(['"', '<', '>', ' ']) {
            return v.to_string();
        }
    }
    String::new()
}

fn clean_email(v: &str) -> String {
    let v = v.trim().to_lowercase();
    let ok = v.len() <= 190
        && v.split_once('@')
            .is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.'))
        && !v.contains([' ', '<', '>', '"']);
    if ok {
        v
    } else {
        String::new()
    }
}

impl ReviewInput {
    /// From the admin's form. The subject is checked against the list; that
    /// the id names a real thing is the caller's job.
    pub fn from_form(form: &HashMap<String, String>) -> Result<ReviewInput, String> {
        let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        let subject = if is_subject(get("subject")) { get("subject").to_string() } else { "site".to_string() };
        let subject_id = if subject == "site" { String::new() } else { line(get("subject_id"), 24) };
        if subject != "site" && subject_id.is_empty() {
            return Err(format!(
                "Choose which of the {} this review is about.",
                subject_label(&subject).to_lowercase()
            ));
        }
        let author = line(get("author"), 120);
        if author.is_empty() {
            return Err("Enter the reviewer's name.".into());
        }
        let rating = get("rating").trim().parse::<i64>().unwrap_or(0).clamp(0, 5);
        let body = text(get("body"), MAX_BODY);
        if body.is_empty() && rating == 0 {
            return Err("Add the review's words or a star rating.".into());
        }
        let email = get("email").trim();
        let email = if email.is_empty() {
            String::new()
        } else {
            let e = clean_email(email);
            if e.is_empty() {
                return Err("That email address doesn't look right.".into());
            }
            e
        };
        let written_on = get("written_on").trim();
        let written_on = if written_on.is_empty() {
            String::new()
        } else {
            match chrono::NaiveDate::parse_from_str(written_on, "%Y-%m-%d") {
                Ok(d) if d <= chrono::Utc::now().date_naive() => d.format("%Y-%m-%d").to_string(),
                _ => return Err("Enter the date it was written as a day that has passed.".into()),
            }
        };
        Ok(ReviewInput {
            subject,
            subject_id,
            author,
            email,
            role: line(get("role"), 120),
            company: line(get("company"), 120),
            photo: clean_photo(get("photo")),
            rating,
            title: line(get("title"), 160),
            body,
            source: if SOURCES.iter().any(|(k, _)| *k == get("source")) {
                get("source").to_string()
            } else {
                "direct".into()
            },
            status: if is_status(get("status")) { get("status").to_string() } else { "published".into() },
            featured: matches!(get("featured"), "1" | "on" | "true"),
            sort_order: get("sort_order").trim().parse::<i64>().unwrap_or(0).clamp(-9999, 9999),
            reply: text(get("reply"), MAX_REPLY),
            written_on,
        })
    }
}

/// A review a visitor sends from the site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisitorReview {
    pub rating: i64,
    pub author: String,
    pub email: String,
    pub title: String,
    pub body: String,
}

/// Check a visitor's form. A member's name and email come from their
/// account, so `member` skips asking for them.
pub fn visitor_review(form: &HashMap<String, String>, member: Option<(&str, &str)>) -> Result<VisitorReview, String> {
    let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
    let rating = get("rating").trim().parse::<i64>().unwrap_or(0);
    if !(1..=5).contains(&rating) {
        return Err("Choose a star rating from 1 to 5.".into());
    }
    let body = text(get("body"), MAX_BODY);
    if body.chars().count() < 10 {
        return Err("Tell people a little more — at least a sentence.".into());
    }
    let (author, email) = match member {
        Some((name, email)) => {
            (line(if name.trim().is_empty() { get("author") } else { name }, 120), clean_email(email))
        }
        None => (line(get("author"), 120), clean_email(get("email"))),
    };
    if author.is_empty() {
        return Err("Enter your name.".into());
    }
    if member.is_none() && email.is_empty() {
        return Err("Enter your email address. It is never shown.".into());
    }
    Ok(VisitorReview { rating, author, email, title: line(get("title"), 160), body })
}

// ---------------------------------------------------------------------------
// arithmetic
// ---------------------------------------------------------------------------

/// The score of a set of reviews. Reviews without stars are not counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Summary {
    pub count: i64,
    pub sum: i64,
    /// `[five, four, three, two, one]`.
    pub histogram: [i64; 5],
}

impl Summary {
    pub fn of(ratings: impl IntoIterator<Item = i64>) -> Summary {
        let mut s = Summary::default();
        for r in ratings {
            if (1..=5).contains(&r) {
                s.count += 1;
                s.sum += r;
                s.histogram[(5 - r) as usize] += 1;
            }
        }
        s
    }

    /// The average × 10, rounded half up: 4.75 → 48.
    pub fn average10(&self) -> i64 {
        if self.count == 0 {
            0
        } else {
            (self.sum * 20 + self.count) / (self.count * 2)
        }
    }

    /// `4.8`, or empty with nothing rated.
    pub fn average_label(&self) -> String {
        if self.count == 0 {
            String::new()
        } else {
            format!("{}.{}", self.average10() / 10, self.average10() % 10)
        }
    }

    /// How full the five stars are drawn: `96` for 4.8.
    pub fn percent(&self) -> i64 {
        self.average10() * 2
    }

    pub fn json(&self) -> Value {
        json!({
            "count": self.count,
            "average": if self.count == 0 { Value::Null } else { json!(self.average_label()) },
            "percent": self.percent(),
            "count_label": count_label(self.count),
            "bars": self.histogram.iter().enumerate().map(|(i, n)| json!({
                "stars": 5 - i as i64, "count": n,
                "percent": if self.count == 0 { 0 } else { n * 100 / self.count },
            })).collect::<Vec<_>>(),
        })
    }
}

pub fn count_label(n: i64) -> String {
    if n == 1 {
        "1 review".into()
    } else {
        format!("{n} reviews")
    }
}

// ---------------------------------------------------------------------------
// what a theme sees
// ---------------------------------------------------------------------------

/// A stored review, as the renderer needs it.
#[derive(Debug, Clone, Default)]
pub struct View {
    pub id: String,
    pub subject: String,
    pub subject_id: String,
    pub author: String,
    pub role: String,
    pub company: String,
    pub photo: String,
    pub rating: i64,
    pub title: String,
    pub body: String,
    pub source: String,
    pub featured: bool,
    pub member: bool,
    pub reply: String,
    /// `YYYY-MM-DD HH:MM:SS`, UTC.
    pub created_at: String,
}

pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn date_label(db: &str) -> String {
    chrono::NaiveDate::parse_from_str(db.get(..10).unwrap_or(""), "%Y-%m-%d")
        .map(|d| d.format("%-d %B %Y").to_string())
        .unwrap_or_default()
}

fn month_label(db: &str, fmt: &str) -> String {
    chrono::NaiveDate::parse_from_str(db.get(..10).unwrap_or(""), "%Y-%m-%d")
        .map(|d| d.format(fmt).to_string())
        .unwrap_or_default()
}

fn byline(role: &str, company: &str) -> String {
    match (role.is_empty(), company.is_empty()) {
        (false, false) => format!("{role}, {company}"),
        (false, true) => role.to_string(),
        (true, false) => company.to_string(),
        _ => String::new(),
    }
}

/// One review for themes (`{{#get "reviews"}}`). Every value is data, which
/// Handlebars escapes.
pub fn review_json(v: &View) -> Value {
    let excerpt: String = {
        let words: Vec<&str> = v.body.split_whitespace().collect();
        if words.len() > 40 {
            format!("{}…", words[..40].join(" "))
        } else {
            words.join(" ")
        }
    };
    json!({
        "id": v.id,
        "subject": v.subject,
        "subject_id": v.subject_id,
        "author": v.author,
        // The same as `author`, for themes: gscan reads a bare `{{author}}`
        // as Ghost's deprecated helper (GS001), so templates write `{{name}}`.
        "name": v.author,
        "initials": initials(&v.author),
        "role": v.role,
        "company": v.company,
        "byline": byline(&v.role, &v.company),
        "photo": if v.photo.is_empty() { Value::Null } else { json!(v.photo) },
        "rating": v.rating,
        "rated": v.rating > 0,
        "stars": "★".repeat(v.rating.clamp(0, 5) as usize),
        "stars_percent": v.rating.clamp(0, 5) * 20,
        "title": v.title,
        "body": v.body,
        "paragraphs": v.body.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).collect::<Vec<_>>(),
        "excerpt": excerpt,
        "source": v.source,
        "source_label": source_label(&v.source),
        "verified": v.member,
        "featured": v.featured,
        "reply": if v.reply.is_empty() { Value::Null } else { json!(v.reply) },
        "date": v.created_at.get(..10).unwrap_or(""),
        "date_label": date_label(&v.created_at),
        // "November 2026" and "Nov 2026", for themes that show only the month.
        "month_label": month_label(&v.created_at, "%B %Y"),
        "month_short": month_label(&v.created_at, "%b %Y"),
    })
}

// ---------------------------------------------------------------------------
// the placeholder
// ---------------------------------------------------------------------------

/// What a placement asks for. Every field has a default, so a theme can say
/// as little as `{{review_list}}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Embed {
    /// `site`, `featured`, `all` or `course:<id>`, `show:<id>`…
    pub of: String,
    pub layout: String,
    pub limit: i64,
    /// Lowest star rating shown (0 = all, quotes too).
    pub min: i64,
    pub summary: bool,
    pub form: bool,
}

impl Default for Embed {
    fn default() -> Self {
        Embed { of: "site".into(), layout: "grid".into(), limit: 6, min: 0, summary: true, form: false }
    }
}

/// `site`, `all`, `featured`, or `subject:id` with an object id.
pub fn is_target(v: &str) -> bool {
    match v.split_once(':') {
        None => matches!(v, "site" | "all" | "featured") || (is_subject(v) && v != "site"),
        Some((s, id)) => {
            is_subject(s)
                && s != "site"
                && !id.is_empty()
                && id.len() <= 24
                && id.chars().all(|c| c.is_ascii_alphanumeric())
        }
    }
}

impl Embed {
    pub fn clean(mut self) -> Embed {
        if !is_target(&self.of) {
            self.of = "site".into();
        }
        if !is_layout(&self.layout) {
            self.layout = "grid".into();
        }
        self.limit = self.limit.clamp(1, 50);
        self.min = self.min.clamp(0, 5);
        self
    }

    /// `(subject, subject_id)` the reviews come from; `None` = every subject.
    pub fn subject(&self) -> Option<(String, Option<String>)> {
        match self.of.split_once(':') {
            Some((s, id)) => Some((s.to_string(), Some(id.to_string()))),
            None if self.of == "all" || self.of == "featured" => None,
            None if self.of == "site" => Some(("site".into(), Some(String::new()))),
            None => Some((self.of.clone(), None)),
        }
    }
}

/// The element a card, a theme helper or a builder widget leaves in a page;
/// the site swaps it for the reviews each time the page is served. One exact
/// spelling, so one pattern finds it.
pub fn placeholder(e: &Embed) -> String {
    let e = e.clone().clean();
    format!(
        r#"<div class="kg-card kg-reviews-card" data-reviews="{}" data-layout="{}" data-limit="{}" data-min="{}" data-show="{}"></div>"#,
        e.of,
        e.layout,
        e.limit,
        e.min,
        match (e.summary, e.form) {
            (true, true) => "summary form",
            (true, false) => "summary",
            (false, true) => "form",
            _ => "none",
        }
    )
}

/// The pattern for [`placeholder`]: groups are of, layout, limit, min, show.
pub const PLACEHOLDER_PATTERN: &str = r#"<div class="kg-card kg-reviews-card" data-reviews="([a-z0-9:]{1,40})" data-layout="([a-z]{1,12})" data-limit="([0-9]{1,3})" data-min="([0-9])" data-show="([a-z ]{1,20})"></div>"#;

pub fn embed_from_parts(of: &str, layout: &str, limit: &str, min: &str, show: &str) -> Embed {
    Embed {
        of: of.to_string(),
        layout: layout.to_string(),
        limit: limit.parse().unwrap_or(6),
        min: min.parse().unwrap_or(0),
        summary: show.split(' ').any(|w| w == "summary"),
        form: show.split(' ').any(|w| w == "form"),
    }
    .clean()
}

// ---------------------------------------------------------------------------
// markup
// ---------------------------------------------------------------------------

/// Five stars filled to `percent`, with the number for screen readers.
pub fn stars(percent: i64, label: &str) -> String {
    format!(
        r#"<span class="vrv-stars" style="--vrv-fill:{}%" role="img" aria-label="{}"></span>"#,
        percent.clamp(0, 100),
        esc(label)
    )
}

fn paragraphs(body: &str) -> String {
    body.split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| format!("<p>{}</p>", esc(p).replace('\n', "<br>")))
        .collect()
}

fn card(v: &View, big: bool) -> String {
    let face = if v.photo.is_empty() {
        format!(r#"<span class="vrv-face" aria-hidden="true">{}</span>"#, esc(&initials(&v.author)))
    } else {
        format!(r#"<img class="vrv-face" src="{}" alt="" loading="lazy" width="44" height="44">"#, esc(&v.photo))
    };
    let by = byline(&v.role, &v.company);
    let meta = {
        let mut parts = Vec::new();
        if !by.is_empty() {
            parts.push(esc(&by));
        }
        if v.member {
            parts.push(r#"<span class="vrv-verified">Verified</span>"#.to_string());
        } else if v.source != "site" && v.source != "direct" {
            parts.push(format!("via {}", esc(source_label(&v.source))));
        }
        let d = date_label(&v.created_at);
        if !d.is_empty() && v.rating > 0 {
            parts.push(format!(r#"<time datetime="{}">{}</time>"#, esc(v.created_at.get(..10).unwrap_or("")), esc(&d)));
        }
        parts.join(r#"<span aria-hidden="true"> · </span>"#)
    };
    let rated = if v.rating > 0 { stars(v.rating * 20, &format!("{} out of 5", v.rating)) } else { String::new() };
    let reply = if v.reply.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="vrv-reply"><b>Our reply</b>{}</div>"#, paragraphs(&v.reply))
    };
    format!(
        r#"<figure class="vrv-card{feat}{big}">{rated}{title}<blockquote class="vrv-body">{body}</blockquote>{reply}<figcaption class="vrv-by">{face}<span><b>{author}</b>{meta}</span></figcaption></figure>"#,
        feat = if v.featured { " is-featured" } else { "" },
        big = if big { " is-big" } else { "" },
        title =
            if v.title.is_empty() { String::new() } else { format!(r#"<h3 class="vrv-title">{}</h3>"#, esc(&v.title)) },
        body = paragraphs(&v.body),
        author = esc(&v.author),
        meta = if meta.is_empty() { String::new() } else { format!("<small>{meta}</small>") },
    )
}

/// The score with its bars, or the compact badge.
pub fn summary_html(s: &Summary, compact: bool) -> String {
    if s.count == 0 {
        return String::new();
    }
    let avg = s.average_label();
    if compact {
        return format!(
            r#"<div class="vrv-badge"><b class="vrv-score">{avg}</b>{stars}<span>{count}</span></div>"#,
            stars = stars(s.percent(), &format!("{avg} out of 5")),
            count = esc(&count_label(s.count)),
        );
    }
    let bars: String = s
        .histogram
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let pct = n * 100 / s.count.max(1);
            format!(r#"<li><span>{}★</span><i><em style="width:{pct}%"></em></i><span>{n}</span></li>"#, 5 - i)
        })
        .collect();
    format!(
        r#"<div class="vrv-summary"><div class="vrv-summary-score"><b class="vrv-score">{avg}</b>{stars}<span>{count}</span></div><ul class="vrv-bars" aria-label="How the ratings split">{bars}</ul></div>"#,
        stars = stars(s.percent(), &format!("{avg} out of 5")),
        count = esc(&format!("Based on {}", count_label(s.count))),
    )
}

/// What [`render`] needs besides the reviews.
pub struct RenderOpts<'a> {
    pub dom_id: &'a str,
    /// The visitor's form, already drawn (it needs an address and a clock),
    /// or empty.
    pub form: &'a str,
    /// A plain sentence for when there is nothing to show yet; empty hides
    /// the block entirely.
    pub empty: &'a str,
}

/// A block of reviews: the summary, the cards in their layout, the form.
pub fn render(e: &Embed, reviews: &[View], summary: &Summary, o: &RenderOpts<'_>) -> String {
    let shown: Vec<&View> = reviews.iter().filter(|r| e.min == 0 || r.rating >= e.min).take(e.limit as usize).collect();
    if e.layout == "badge" {
        let badge = summary_html(summary, true);
        return if badge.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="kg-card vrv vrv-badge-only" id="{}">{badge}</div>"#, esc(o.dom_id))
        };
    }
    if shown.is_empty() && o.form.is_empty() && o.empty.is_empty() {
        return String::new();
    }
    let cards: String = if e.layout == "quote" {
        shown
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let c = card(r, true);
                if i == 0 {
                    c
                } else {
                    c.replacen("<figure class=\"vrv-card", "<figure hidden class=\"vrv-card", 1)
                }
            })
            .collect()
    } else {
        shown.iter().map(|r| card(r, false)).collect()
    };
    let list = if shown.is_empty() {
        format!(r#"<p class="vrv-empty">{}</p>"#, esc(o.empty))
    } else {
        let nav = if (e.layout == "carousel" || e.layout == "quote") && shown.len() > 1 {
            r#"<div class="vrv-nav"><button type="button" class="vrv-prev" aria-label="Previous review">‹</button><button type="button" class="vrv-next" aria-label="Next review">›</button></div>"#
        } else {
            ""
        };
        format!(r#"<div class="vrv-cards" data-count="{}">{cards}</div>{nav}"#, shown.len())
    };
    let summary = if e.summary { summary_html(summary, false) } else { String::new() };
    let form = if o.form.is_empty() {
        String::new()
    } else {
        format!(
            r#"<details class="vrv-write"{open}><summary class="vrv-write-btn">Write a review</summary>{f}</details>"#,
            open = if shown.is_empty() { " open" } else { "" },
            f = o.form
        )
    };
    format!(
        r#"<section class="kg-card vrv vrv-{layout}" id="{id}" data-vrv>{head}{list}</section>"#,
        layout = e.layout,
        id = esc(o.dom_id),
        head = if summary.is_empty() && form.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="vrv-head">{summary}{form}</div>"#)
        },
    )
}

/// A visitor's form. `action` posts to `/reviews/api/submit/`; `hidden`
/// holds the inputs the caller adds (subject, return address).
pub fn form_html(dom_id: &str, action: &str, hidden: &[(&str, &str)], started_ms: i64, member: Option<&str>) -> String {
    let id = esc(dom_id);
    let radios: String = (1..=5)
        .rev()
        .map(|n| format!(r#"<input type="radio" id="{id}-r{n}" name="rating" value="{n}" required><label for="{id}-r{n}" title="{n} star{s}">★</label>"#, s = if n == 1 { "" } else { "s" }))
        .collect();
    let hidden: String =
        hidden.iter().map(|(k, v)| format!(r#"<input type="hidden" name="{}" value="{}">"#, esc(k), esc(v))).collect();
    let who = match member {
        Some(name) => format!(r#"<p class="vrv-as">Posting as <b>{}</b></p>"#, esc(name)),
        None => r#"<div class="vrv-row"><label><span>Your name</span><input name="author" maxlength="120" required autocomplete="name"></label><label><span>Email <small>(never shown)</small></span><input type="email" name="email" maxlength="190" required autocomplete="email"></label></div>"#.to_string(),
    };
    format!(
        r#"<form class="vrv-form" method="post" action="{action}" data-vrv-form>{hidden}<input type="hidden" name="t" value="{started_ms}">
<fieldset class="vrv-rate"><legend>Your rating</legend><div class="vrv-rate-stars">{radios}</div></fieldset>
{who}<label><span>Title <small>(optional)</small></span><input name="title" maxlength="160"></label>
<label><span>Your review</span><textarea name="body" rows="5" minlength="10" maxlength="{MAX_BODY}" required></textarea></label>
<label class="vrv-hp" aria-hidden="true">Leave this empty<input name="website_url" tabindex="-1" autocomplete="off"></label>
<p class="vrv-msg" role="status" hidden></p><button class="vrv-send" type="submit">Post review</button></form>"#,
        action = esc(action),
    )
}

// ---------------------------------------------------------------------------
// sample reviews
// ---------------------------------------------------------------------------

/// Reviews a demo site starts with, by trade: (author, role, rating, title,
/// body, source). Used by the tool's sample and by theme demos.
pub fn sample(kind: &str) -> Vec<(&'static str, &'static str, i64, &'static str, &'static str, &'static str)> {
    match kind {
        "dental" => vec![
            ("Maya R.", "Patient since 2021", 5, "Not scared any more", "I've avoided dentists for years. Dr. Okafor explained every step before she did it and the cleaning didn't hurt once. I've booked my next check-up already.", "google"),
            ("Tom H.", "Emergency visit", 5, "Seen within the hour", "Cracked a molar on a Saturday morning and they found me a slot before lunch. Clear prices up front, no surprises on the bill.", "google"),
            ("Priya S.", "Invisalign patient", 5, "Straight teeth at 34", "Eight months of aligners and the result is better than I hoped. Every check-in was on time and the team remembered my name.", "site"),
            ("Daniel K.", "Family plan", 4, "Great with the kids", "Our two boys actually ask to go. The waiting room is calm and the hygienist made it into a game. Parking can be tight at school pick-up time.", "facebook"),
            ("Hannah L.", "Whitening", 5, "", "Friendly, quick and honest about what whitening could and couldn't do. Six shades lighter in one visit.", "google"),
            ("Marcus B.", "New patient", 5, "", "Booked online at 11pm, got a reminder the day before, in and out in forty minutes. This is how it should work.", "site"),
        ],
        "law" => vec![
            ("Elena V.", "Employment dispute", 5, "Calm, clear and on our side", "They told us honestly what our chances were and what it would cost before we spent a penny. The settlement came in above what we expected.", "google"),
            ("James O.", "Property purchase", 5, "Every deadline met", "Our completion date never moved. Every document came with a plain-English note explaining what we were signing.", "site"),
            ("Sofia M.", "Family matter", 5, "", "A hard year made easier. I always knew who was handling my case and I never waited more than a day for an answer.", "google"),
            ("Robert C.", "Small business owner", 4, "Worth every hour billed", "Thorough contract review that caught two clauses we would have regretted. Fixed fee as quoted.", "trustpilot"),
            ("Aisha N.", "Immigration", 5, "", "Patient with all my questions and precise with the paperwork. My visa came through first time.", "google"),
        ],
        "trades" => vec![
            ("Linda P.", "Homeowner, Maple Street", 5, "Fixed the same day", "Our system died in a heatwave. They came out the same afternoon, showed me the failed part and had it running by six. Fair price, tidy work.", "google"),
            ("Greg W.", "Full replacement", 5, "Quote matched the invoice", "Three companies quoted. These were the only ones who measured properly and explained the options. The final bill was exactly the quote.", "google"),
            ("Carmen D.", "Maintenance plan", 5, "", "Two years on the plan and not one breakdown. They text before they arrive and always wear shoe covers.", "facebook"),
            ("Steve A.", "Emergency call-out", 4, "Late night rescue", "Answered at 11pm on a Sunday. Cost more than daytime of course, but they told me the rate before they set off.", "yelp"),
            ("Nadia F.", "Inspection", 5, "Honest about what didn't need doing", "They could have sold me a new unit. Instead they cleaned and serviced the old one and told me it had years left.", "google"),
            ("Owen T.", "New build", 5, "", "Clean install, neat pipework, and they walked us through the thermostat before leaving.", "site"),
        ],
        "studio" => vec![
            ("Clara Jensen", "Founder, Northwind Coffee", 5, "", "They took a vague brief and turned it into a brand our customers recognise from across the street. On time, on budget, and a pleasure to work with.", "direct"),
            ("Marco Ruiz", "Head of Marketing, Fieldnote", 5, "", "The most thoughtful studio we've hired. Every decision came with a reason, and the launch doubled our sign-ups.", "direct"),
            ("Ines Duarte", "Owner, Casa Duarte", 5, "", "Our home finally feels like us. Every room was considered, and they found craftspeople we would never have found ourselves.", "direct"),
        ],
        _ => vec![
            ("Sarah M.", "Customer", 5, "Exactly what I needed", "Friendly, quick and genuinely helpful from the first message to the last. I'd recommend them to anyone.", "google"),
            ("David L.", "Customer", 5, "", "Clear prices, no pressure and great follow-up. Five stars without hesitation.", "site"),
            ("Amira K.", "Customer", 4, "Very good", "Really pleased with the result. Took a day longer than planned, but they kept me updated throughout.", "google"),
            ("Chris P.", "Customer", 5, "", "Professional and kind. They went the extra mile and it showed.", "facebook"),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn the_average_rounds_half_up_and_skips_quotes() {
        let s = Summary::of([5, 5, 4, 5, 0]);
        assert_eq!(s.count, 4);
        assert_eq!(s.average_label(), "4.8");
        assert_eq!(s.percent(), 96);
        assert_eq!(s.histogram, [3, 1, 0, 0, 0]);
        assert_eq!(Summary::of([]).average_label(), "");
        assert_eq!(Summary::of([4, 5]).average_label(), "4.5");
    }

    #[test]
    fn a_staff_review_is_cleaned() {
        let r = ReviewInput::from_form(&form(&[
            ("author", "  Ann \u{7}Lee "),
            ("rating", "9"),
            ("body", "Great\r\nwork"),
            ("source", "nope"),
            ("status", "bad"),
        ]))
        .unwrap();
        assert_eq!(r.author, "Ann  Lee");
        assert_eq!(r.rating, 5);
        assert_eq!(r.body, "Great\nwork");
        assert_eq!(r.source, "direct");
        assert_eq!(r.status, "published");
        assert_eq!(r.subject, "site");
        assert!(ReviewInput::from_form(&form(&[("author", "A"), ("subject", "course")])).is_err());
        assert!(ReviewInput::from_form(&form(&[("author", "A"), ("rating", "0")])).is_err());
        assert!(ReviewInput::from_form(&form(&[("author", "A"), ("rating", "3"), ("photo", "javascript:alert(1)")]))
            .unwrap()
            .photo
            .is_empty());
    }

    #[test]
    fn a_visitor_needs_stars_words_name_and_email() {
        assert!(visitor_review(
            &form(&[("rating", "5"), ("author", "Jo"), ("email", "jo@example.com"), ("body", "Short")]),
            None
        )
        .is_err());
        assert!(visitor_review(
            &form(&[("rating", "6"), ("author", "Jo"), ("email", "jo@example.com"), ("body", "Long enough words")]),
            None
        )
        .is_err());
        assert!(
            visitor_review(&form(&[("rating", "4"), ("author", "Jo"), ("body", "Long enough words")]), None).is_err()
        );
        let ok = visitor_review(
            &form(&[("rating", "4"), ("author", "Jo"), ("email", "JO@Example.com"), ("body", "Long enough words")]),
            None,
        )
        .unwrap();
        assert_eq!(ok.email, "jo@example.com");
        let m = visitor_review(
            &form(&[("rating", "4"), ("body", "Long enough words")]),
            Some(("Member Name", "m@example.com")),
        )
        .unwrap();
        assert_eq!(m.author, "Member Name");
    }

    #[test]
    fn who_waits_for_approval() {
        let s = Settings::read(|_| None);
        assert_eq!(s.first_status(false), "pending");
        assert_eq!(s.first_status(true), "published");
        let all = Settings::read(|k| (k == SETTING_MODERATE).then(|| "all".to_string()));
        assert_eq!(all.first_status(true), "pending");
        assert!(s.may_write("site", false));
        assert!(!s.may_write("course", false));
        let off = Settings::read(|k| (k == SETTING_COLLECT).then(|| "off".to_string()));
        assert!(!off.may_write("site", true));
    }

    #[test]
    fn the_placeholder_round_trips_and_refuses_junk() {
        let e =
            Embed { of: "course:abc123".into(), layout: "list".into(), limit: 3, min: 4, summary: true, form: true };
        let html = placeholder(&e);
        let re = regex::Regex::new(PLACEHOLDER_PATTERN).unwrap();
        let c = re.captures(&html).unwrap();
        assert_eq!(embed_from_parts(&c[1], &c[2], &c[3], &c[4], &c[5]), e);
        let junk = placeholder(&Embed { of: "\"><script>".into(), layout: "x".into(), limit: 999, ..Embed::default() });
        assert!(junk.contains(r#"data-reviews="site""#) && junk.contains(r#"data-limit="50""#));
        assert!(!is_target("course:"));
        assert!(!is_target("site:abc"));
    }

    #[test]
    fn the_markup_escapes_everything() {
        let v = View {
            author: "<b>x</b>".into(),
            body: "a <script>\n\nb".into(),
            rating: 5,
            source: "google".into(),
            created_at: "2026-12-01 10:00:00".into(),
            ..View::default()
        };
        let html =
            render(&Embed::default(), &[v], &Summary::of([5]), &RenderOpts { dom_id: "r1", form: "", empty: "" });
        assert!(!html.contains("<script>") && html.contains("&lt;script&gt;"));
        assert!(html.contains("via Google") && html.contains("<p>b</p>"));
        assert!(render(&Embed::default(), &[], &Summary::default(), &RenderOpts { dom_id: "r", form: "", empty: "" })
            .is_empty());
    }
}
