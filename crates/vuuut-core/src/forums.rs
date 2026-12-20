//! Forums & Discussion Boards: the rules.
//!
//! A complete forum, on top of the site's own members: a board of categories
//! and forums (with subforums), each readable and writable by the audience it
//! names; topics made of numbered posts written in Markdown; stickies,
//! announcements, locks, Q&A forums with accepted answers, tags, likes,
//! @mentions, watching, bookmarks, unread tracking, ranks, reports and
//! moderation.
//!
//! Pure: no database, no HTTP. This module is the trust boundary for the
//! tool. Everything a member types is rebuilt here — [`ForumInput`],
//! [`TopicInput`], [`clean_body`], [`parse_tags`] — and a post becomes HTML
//! only through [`render_markdown`], which never lets raw HTML through (it
//! is shown as text), drops `javascript:`-style addresses, marks every link
//! `rel="nofollow ugc noopener"` and links the @usernames it is told exist.

use crate::directory::{clean, clean_text, is_email, slugify};
use comrak::{markdown_to_html, Options};
use std::collections::HashMap;

macro_rules! keyed {
    ($name:ident { $($variant:ident => $key:literal, $label:literal;)+ } default $def:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($variant),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
            pub fn key(self) -> &'static str { match self { $($name::$variant => $key),+ } }
            pub fn label(self) -> &'static str { match self { $($name::$variant => $label),+ } }
            pub fn from_key(k: &str) -> $name { Self::ALL.iter().copied().find(|x| x.key() == k.trim()).unwrap_or($name::$def) }
        }
    };
}

keyed!(Access {
    Everyone => "everyone", "Everyone";
    Members => "members", "Signed-in members";
    Paid => "paid", "Paid and comped members";
    Moderators => "moderators", "Moderators only";
} default Everyone);

keyed!(PostAccess {
    Members => "members", "Any member";
    Paid => "paid", "Paid and comped members";
    Moderators => "moderators", "Moderators only (announcements)";
} default Members);

keyed!(Layout {
    Discussion => "discussion", "Discussion — replies in order";
    Qa => "qa", "Questions & answers — the asker accepts an answer";
} default Discussion);

keyed!(Moderation {
    Off => "off", "Publish straight away";
    NewMembers => "new", "Hold the first 3 posts of each new member for approval";
    All => "all", "Hold every new topic and reply for approval";
} default Off);

keyed!(ForumModeration {
    Inherit => "inherit", "As the board's setting";
    Off => "off", "Publish straight away";
    All => "all", "Hold every new topic and reply";
} default Inherit);

pub const TINTS: [&str; 8] = ["blue", "teal", "green", "amber", "purple", "pink", "red", "slate"];
/// How many posts a new member has held when moderation is `new`.
pub const NEW_MEMBER_POSTS: i64 = 3;
pub const MAX_POST: usize = 20_000;
pub const MAX_TITLE: usize = 150;
pub const MIN_TITLE: usize = 5;
pub const MAX_TAGS: usize = 5;
pub const MAX_SIGNATURE: usize = 300;

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

pub const SETTING_ENABLED: &str = "forums_enabled";
pub const SETTING_TITLE: &str = "forums_title";
pub const SETTING_INTRO: &str = "forums_intro";
pub const SETTING_BASE_PATH: &str = "forums_base_path";
pub const SETTING_VISIBILITY: &str = "forums_visibility";
pub const SETTING_WHO_CAN_POST: &str = "forums_who_can_post";
pub const SETTING_MODERATION: &str = "forums_moderation";
pub const SETTING_EDIT_WINDOW: &str = "forums_edit_window";
pub const SETTING_PER_PAGE: &str = "forums_per_page";
pub const SETTING_SIGNATURES: &str = "forums_signatures";
pub const SETTING_EMAIL_REPLIES: &str = "forums_email_replies";
pub const SETTING_BLOCKED_WORDS: &str = "forums_blocked_words";
pub const SETTING_GUIDELINES: &str = "forums_guidelines";
pub const SETTING_NOTIFY_EMAIL: &str = "forums_notify_email";

pub const DEFAULT_BASE: &str = "forums";
pub const DEFAULT_TITLE: &str = "Forums";
/// Usernames nobody may take: the board's own pages and staff-sounding names.
pub const RESERVED_USERNAMES: &[&str] = &[
    "admin",
    "administrator",
    "moderator",
    "mod",
    "mods",
    "staff",
    "support",
    "help",
    "system",
    "root",
    "owner",
    "team",
    "everyone",
    "here",
    "all",
    "me",
    "new",
    "guest",
    "anonymous",
    "forums",
    "forum",
];
/// Forum and topic addresses that are the board's own pages.
pub const RESERVED_SLUGS: &[&str] = &["new", "assets", "latest", "search", "rss", "watch"];
/// The edit windows Settings offers, in minutes (0 = no limit).
pub const EDIT_WINDOWS: &[(i64, &str)] =
    &[(0, "Any time"), (5, "5 minutes"), (15, "15 minutes"), (60, "An hour"), (1440, "A day"), (10080, "A week")];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    pub base: String,
}

impl Default for Paths {
    fn default() -> Self {
        Paths { base: DEFAULT_BASE.into() }
    }
}

impl Paths {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Self {
        Self::new(&get(SETTING_BASE_PATH).unwrap_or_default()).unwrap_or_default()
    }
    pub fn new(base: &str) -> Option<Self> {
        let b = base.trim().trim_matches('"').trim_matches('/');
        if b.is_empty() {
            return Some(Self::default());
        }
        let clean = crate::ecom::clean_address(b)?;
        if matches!(
            clean.split('/').next().unwrap_or_default(),
            "shop"
                | "directory"
                | "courses"
                | "podcast"
                | "portfolio"
                | "book"
                | "events"
                | "community"
                | "network"
                | "tag"
                | "author"
                | "p"
                | "members"
                | "search"
                | "rss"
        ) {
            return None;
        }
        Some(Paths { base: clean })
    }
    pub fn public_path(&self, internal: &str) -> String {
        if self.base == DEFAULT_BASE {
            return internal.into();
        }
        match internal.strip_prefix("/forums/") {
            Some(tail) => format!("/{}/{tail}", self.base),
            None if internal == "/forums" => format!("/{}", self.base),
            None => internal.into(),
        }
    }
    pub fn internal_path(&self, public: &str) -> Option<String> {
        if self.base == DEFAULT_BASE {
            return None;
        }
        let rest = public.strip_prefix('/')?.strip_prefix(self.base.as_str())?;
        if rest.is_empty() {
            return Some("/forums".into());
        }
        rest.strip_prefix('/').map(|t| format!("/forums/{t}"))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub title: String,
    pub intro: String,
    /// `public` — anyone can read the public forums; `members` — the whole
    /// board needs a signed-in member.
    pub visibility: String,
    /// `members` — any member may post; `paid` — paid (or comped) members.
    pub who_can_post: String,
    pub moderation: Moderation,
    /// Minutes after posting that an author may still edit or delete; 0 = always.
    pub edit_window: i64,
    pub per_page: i64,
    pub signatures: bool,
    pub email_replies: bool,
    pub blocked_words: Vec<String>,
    pub guidelines: String,
    pub notify_email: String,
    pub paths: Paths,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::read(|_| None)
    }
}

impl Settings {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Settings {
        let raw = |k: &str| get(k).map(|v| v.trim().trim_matches('"').to_string());
        let flag = |k: &str, d: bool| match raw(k).as_deref() {
            Some("true") | Some("1") => true,
            Some("false") | Some("0") => false,
            _ => d,
        };
        let title = clean(&raw(SETTING_TITLE).unwrap_or_default(), 80);
        let window = raw(SETTING_EDIT_WINDOW)
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|w| EDIT_WINDOWS.iter().any(|(m, _)| m == w))
            .unwrap_or(0);
        Settings {
            enabled: flag(SETTING_ENABLED, false),
            title: if title.is_empty() { DEFAULT_TITLE.into() } else { title },
            intro: clean(&raw(SETTING_INTRO).unwrap_or_default(), 400),
            visibility: if raw(SETTING_VISIBILITY).as_deref() == Some("members") {
                "members".into()
            } else {
                "public".into()
            },
            who_can_post: if raw(SETTING_WHO_CAN_POST).as_deref() == Some("paid") {
                "paid".into()
            } else {
                "members".into()
            },
            moderation: Moderation::from_key(&raw(SETTING_MODERATION).unwrap_or_default()),
            edit_window: window,
            per_page: raw(SETTING_PER_PAGE).and_then(|v| v.parse::<i64>().ok()).unwrap_or(20).clamp(10, 50),
            signatures: flag(SETTING_SIGNATURES, true),
            email_replies: flag(SETTING_EMAIL_REPLIES, true),
            blocked_words: crate::community::blocked_words(&raw(SETTING_BLOCKED_WORDS).unwrap_or_default()),
            guidelines: clean_text(&raw(SETTING_GUIDELINES).unwrap_or_default(), 4000),
            notify_email: raw(SETTING_NOTIFY_EMAIL).filter(|e| is_email(e)).unwrap_or_default(),
            paths: Paths::read(get),
        }
    }
}

// ---------------------------------------------------------------------------
// who may do what
// ---------------------------------------------------------------------------

/// Who is looking, as far as access goes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Viewer {
    /// A signed-in site member.
    pub member: bool,
    /// Paid or comped.
    pub paid: bool,
    /// A forum moderator (or staff acting as one).
    pub moderator: bool,
    /// Suspended from posting.
    pub suspended: bool,
}

impl Viewer {
    pub fn new(member_status: Option<&str>, moderator: bool, suspended: bool) -> Viewer {
        Viewer {
            member: member_status.is_some(),
            paid: matches!(member_status, Some("paid" | "comped")),
            moderator,
            suspended,
        }
    }
}

impl Access {
    pub fn allows(self, v: &Viewer) -> bool {
        v.moderator
            || match self {
                Access::Everyone => true,
                Access::Members => v.member,
                Access::Paid => v.paid,
                Access::Moderators => false,
            }
    }
    /// A short badge for a non-public forum.
    pub fn badge(self) -> Option<&'static str> {
        match self {
            Access::Everyone => None,
            Access::Members => Some("Members"),
            Access::Paid => Some("Paid members"),
            Access::Moderators => Some("Staff"),
        }
    }
}

impl PostAccess {
    pub fn allows(self, v: &Viewer) -> bool {
        if v.suspended || !v.member {
            return false;
        }
        v.moderator
            || match self {
                PostAccess::Members => true,
                PostAccess::Paid => v.paid,
                PostAccess::Moderators => false,
            }
    }
}

/// Is a post still inside its author's edit window?
pub fn within_edit_window(
    created: chrono::DateTime<chrono::Utc>,
    now: chrono::DateTime<chrono::Utc>,
    window_minutes: i64,
) -> bool {
    window_minutes <= 0 || (now - created).num_minutes() < window_minutes
}

/// A member's rank from how much they have posted.
pub fn rank(posts: i64) -> &'static str {
    match posts {
        ..=9 => "New member",
        10..=49 => "Member",
        50..=199 => "Regular",
        200..=999 => "Veteran",
        _ => "Legend",
    }
}

// ---------------------------------------------------------------------------
// input
// ---------------------------------------------------------------------------

/// A username as typed: `@Ada_Lovelace` → `ada_lovelace`.
pub fn normalize_username(raw: &str) -> String {
    raw.trim()
        .trim_start_matches('@')
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(30)
        .collect()
}

pub fn username_problem(u: &str) -> Option<&'static str> {
    if u.len() < 3 {
        return Some("Your username needs at least 3 letters, numbers or underscores.");
    }
    if !u.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return Some("Your username must start with a letter.");
    }
    if RESERVED_USERNAMES.contains(&u) {
        return Some("That username is reserved. Please choose another.");
    }
    None
}

/// A username suggestion from a name or an email.
pub fn suggest_username(name: &str, email: &str) -> String {
    let from_name: String = crate::site_search::normalize(name)
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    let from_email = normalize_username(email.split('@').next().unwrap_or(""));
    let mut u = if from_name.len() >= 3 { from_name } else { from_email };
    if !u.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        u = format!("m{u}");
    }
    while u.len() < 3 {
        u.push('x');
    }
    let u: String = u.chars().take(24).collect();
    if RESERVED_USERNAMES.contains(&u.as_str()) {
        format!("{u}1")
    } else {
        u
    }
}

/// A post as typed: control characters dropped, bounded, not empty, and
/// free of blocked words. Markdown is kept exactly as written.
pub fn clean_body(raw: &str, blocked: &[String]) -> Result<String, String> {
    let text = clean_text(raw, MAX_POST + 1);
    if text.chars().count() > MAX_POST {
        return Err(format!("That's too long — keep it under {MAX_POST} characters."));
    }
    let text: String = text.lines().map(str::trim_end).collect::<Vec<_>>().join("\n").trim().to_string();
    if text.chars().filter(|c| !c.is_whitespace()).count() < 2 {
        return Err("Write a little more first.".into());
    }
    if crate::community::contains_blocked(&text, blocked).is_some() {
        return Err("Your post contains a word this board doesn't allow. Please rephrase it.".into());
    }
    Ok(text)
}

pub fn clean_title(raw: &str, blocked: &[String]) -> Result<String, String> {
    let t = clean(raw, MAX_TITLE + 1).split_whitespace().collect::<Vec<_>>().join(" ");
    let n = t.chars().count();
    if n < MIN_TITLE {
        return Err(format!("Give the topic a title of at least {MIN_TITLE} characters."));
    }
    if n > MAX_TITLE {
        return Err(format!("Keep the title under {MAX_TITLE} characters."));
    }
    if crate::community::contains_blocked(&t, blocked).is_some() {
        return Err("The title contains a word this board doesn't allow.".into());
    }
    Ok(t)
}

/// Tags as typed (`Rust, getting started  #help`) → `["rust", "getting-started", "help"]`.
pub fn parse_tags(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in raw.split([',', ' ', '\n', '#']) {
        let t: String = slugify(part).chars().take(30).collect::<String>().trim_matches('-').to_string();
        if t.len() >= 2 && !out.contains(&t) {
            out.push(t);
        }
        if out.len() >= MAX_TAGS {
            break;
        }
    }
    out
}

/// Tags as stored: `,a,b,` so one can be found with `LIKE '%,a,%'`.
pub fn tags_to_db(tags: &[String]) -> String {
    if tags.is_empty() {
        String::new()
    } else {
        format!(",{},", tags.join(","))
    }
}

pub fn tags_from_db(raw: &str) -> Vec<String> {
    raw.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect()
}

/// One forum or category, rebuilt from the admin's form. The parent is
/// checked against the tree by the caller.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ForumInput {
    pub kind: String,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub icon: String,
    pub tint: String,
    pub position: i64,
    pub read_access: String,
    pub post_access: String,
    pub layout: String,
    pub locked: bool,
    pub moderation: String,
}

impl ForumInput {
    pub fn from_form(form: &HashMap<String, String>) -> Result<ForumInput, String> {
        let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        let name = clean(get("name"), 120);
        if name.chars().count() < 2 {
            return Err("Give it a name of at least 2 characters.".into());
        }
        let slug = slugify(get("slug"));
        let tint = get("tint");
        let icon: String =
            clean(get("icon"), 16).chars().filter(|c| !c.is_ascii_punctuation() || *c == '#').take(4).collect();
        Ok(ForumInput {
            kind: if get("kind") == "category" { "category".into() } else { "forum".into() },
            slug: if slug.is_empty() { slugify(&name) } else { slug },
            name,
            description: clean_text(get("description"), 1000),
            icon,
            tint: if TINTS.contains(&tint) { tint.into() } else { "blue".into() },
            position: get("position").trim().parse::<i64>().unwrap_or(0).clamp(-9999, 9999),
            read_access: Access::from_key(get("read_access")).key().into(),
            post_access: PostAccess::from_key(get("post_access")).key().into(),
            layout: Layout::from_key(get("layout")).key().into(),
            locked: get("locked") == "1",
            moderation: ForumModeration::from_key(get("moderation")).key().into(),
        })
    }
}

/// A new topic: its title, opening post and tags.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TopicInput {
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
}

impl TopicInput {
    pub fn from_form(form: &HashMap<String, String>, blocked: &[String]) -> Result<TopicInput, String> {
        let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        Ok(TopicInput {
            title: clean_title(get("title"), blocked)?,
            body: clean_body(get("body"), blocked)?,
            tags: parse_tags(get("tags")),
        })
    }
}

/// Is `kind`'s setting for a forum holding new posts? `published` is how
/// many posts the author already has published.
pub fn holds(board: Moderation, forum: ForumModeration, published: i64) -> bool {
    match forum {
        ForumModeration::All => true,
        ForumModeration::Off => false,
        ForumModeration::Inherit => match board {
            Moderation::Off => false,
            Moderation::All => true,
            Moderation::NewMembers => published < NEW_MEMBER_POSTS,
        },
    }
}

// ---------------------------------------------------------------------------
// output
// ---------------------------------------------------------------------------

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn options() -> Options<'static> {
    let mut o = Options::default();
    o.extension.autolink = true;
    o.extension.strikethrough = true;
    o.extension.table = true;
    o.extension.tasklist = true;
    o.render.hardbreaks = true;
    // Raw HTML is shown as text, never passed through; dangerous link
    // schemes are dropped because `unsafe_` is off.
    o.render.unsafe_ = false;
    o.render.escape = true;
    o
}

/// Markdown without its code: fenced blocks and `inline code` removed, so
/// an @name in an example is not a mention.
fn without_code(text: &str) -> String {
    let mut out = String::new();
    let mut fenced = false;
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced || line.starts_with("    ") || line.starts_with('\t') {
            continue;
        }
        let mut inline = false;
        for c in line.chars() {
            if c == '`' {
                inline = !inline;
            } else if !inline {
                out.push(c);
            }
        }
        out.push('\n');
    }
    out
}

/// Pull `@username`s out of text: lower-cased, in order, without repeats.
fn scan_mentions(text: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let bytes: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < bytes.len() {
        let (pos, c) = bytes[i];
        let prev_ok = i == 0 || !(bytes[i - 1].1.is_alphanumeric() || matches!(bytes[i - 1].1, '_' | '/' | '@' | '.'));
        if c == '@' && prev_ok {
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j].1.is_ascii_alphanumeric() || bytes[j].1 == '_') {
                j += 1;
            }
            let end = if j < bytes.len() { bytes[j].0 } else { text.len() };
            let name = &text[pos + 1..end];
            if name.len() >= 3 && name.len() <= 30 && name.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
                out.push((pos, end, name.to_lowercase()));
            }
            i = j.max(i + 1);
            continue;
        }
        i += 1;
    }
    out
}

/// The @usernames a post mentions (code excluded), in order, without repeats.
pub fn mentions(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (_, _, m) in scan_mentions(&without_code(text)) {
        if !out.contains(&m) {
            out.push(m);
        }
    }
    out
}

/// Markdown → the HTML of a post. Raw HTML in the source is escaped and
/// shown as typed; links get `rel="nofollow ugc noopener"`; pictures load
/// lazily; and @usernames that `is_user` knows link to `user_url` — except
/// inside code and existing links.
pub fn render_markdown(text: &str, is_user: impl Fn(&str) -> bool, user_url: impl Fn(&str) -> String) -> String {
    let html = markdown_to_html(text, &options());
    let html = html
        .replace("<a href=\"", "<a rel=\"nofollow ugc noopener\" href=\"")
        .replace("<img src=\"", "<img loading=\"lazy\" src=\"");
    // Walk the HTML: tags are copied; text outside <code>, <pre> and <a>
    // has its @mentions linked.
    let mut out = String::with_capacity(html.len() + 64);
    let mut rest = html.as_str();
    let mut skip = 0i32;
    while !rest.is_empty() {
        match rest.find('<') {
            Some(0) => {
                let end = rest.find('>').map(|e| e + 1).unwrap_or(rest.len());
                let tag = &rest[..end];
                let name: String = tag
                    .trim_start_matches('<')
                    .trim_start_matches('/')
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric())
                    .collect::<String>()
                    .to_ascii_lowercase();
                if matches!(name.as_str(), "code" | "pre" | "a") {
                    if tag.starts_with("</") {
                        skip -= 1
                    } else {
                        skip += 1
                    }
                }
                out.push_str(tag);
                rest = &rest[end..];
            }
            found => {
                let end = found.unwrap_or(rest.len());
                let segment = &rest[..end];
                if skip > 0 || !segment.contains('@') {
                    out.push_str(segment);
                } else {
                    let mut last = 0;
                    for (s, e, name) in scan_mentions(segment) {
                        if is_user(&name) {
                            out.push_str(&segment[last..s]);
                            out.push_str(&format!(
                                r#"<a class="vq-mention" href="{}">@{}</a>"#,
                                esc(&user_url(&name)),
                                &segment[s + 1..e]
                            ));
                            last = e;
                        }
                    }
                    out.push_str(&segment[last..]);
                }
                rest = &rest[end..];
            }
        }
    }
    out
}

/// A post as plain text, for excerpts, search results and emails.
pub fn plain_text(text: &str) -> String {
    let arena = comrak::Arena::new();
    let root = comrak::parse_document(&arena, text, &options());
    comrak::html::collect_text(root).split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn excerpt(text: &str, n: usize) -> String {
    let flat = plain_text(text);
    if flat.chars().count() > n {
        format!("{}…", flat.chars().take(n).collect::<String>().trim_end())
    } else {
        flat
    }
}

/// The Markdown a "Quote" button starts a reply with.
pub fn quote(username: &str, body: &str) -> String {
    let quoted: String = body.lines().take(40).map(|l| format!("> {l}\n")).collect();
    format!("> **@{username}** wrote:\n{quoted}\n")
}

/// What a notification says, after the actor's name.
pub fn notification_text(kind: &str) -> &'static str {
    match kind {
        "reply" => "replied to",
        "mention" => "mentioned you in",
        "quote" => "quoted you in",
        "like" => "liked your post in",
        "solved" => "accepted your answer in",
        "watching" => "posted in",
        "new_topic" => "started a new topic",
        "moved" => "moved your topic",
        _ => "posted in",
    }
}

/// How many pages `total` items fill at `per` a page (at least one).
pub fn pages(total: i64, per: i64) -> i64 {
    ((total.max(0) + per.max(1) - 1) / per.max(1)).max(1)
}

/// The page post number `n` (1-based) is on.
pub fn page_of(n: i64, per: i64) -> i64 {
    ((n.max(1) - 1) / per.max(1)) + 1
}

/// "1.2k" for big counts.
pub fn compact(n: i64) -> String {
    match n {
        ..=999 => n.to_string(),
        1000..=9_999 => format!("{:.1}k", n as f64 / 1000.0).replace(".0k", "k"),
        10_000..=999_999 => format!("{}k", n / 1000),
        _ => format!("{:.1}m", n as f64 / 1_000_000.0).replace(".0m", "m"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, Utc};

    fn form(v: &[(&str, &str)]) -> HashMap<String, String> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn markdown_is_safe_and_mentions_link() {
        let html = render_markdown(
            "Hi @ada and @nobody <script>alert(1)</script>\n\n**bold** [x](javascript:alert(1)) [ok](https://example.com)\n\n`@ada in code`\n\n```\n@ada fenced\n```\n\nmail ada@example.com",
            |u| u == "ada",
            |u| format!("/forums/u/{u}/"),
        );
        assert!(html.contains(r#"<a class="vq-mention" href="/forums/u/ada/">@ada</a>"#), "{html}");
        assert!(html.contains("@nobody") && !html.contains("/forums/u/nobody/"));
        assert!(!html.contains("<script>") && html.contains("&lt;script&gt;"), "raw html is text: {html}");
        assert!(!html.contains("javascript:"), "{html}");
        assert!(html.contains(r#"<a rel="nofollow ugc noopener" href="https://example.com">ok</a>"#));
        assert_eq!(html.matches("vq-mention").count(), 1, "not in code, not in an email address: {html}");
        assert!(html.contains("<strong>bold</strong>"));
        assert_eq!(mentions("@Ada hi @ada, `@ben` @bo @carol_k x@y.io"), vec!["ada", "carol_k"]);
    }

    #[test]
    fn bodies_titles_and_tags_are_cleaned() {
        let words = crate::community::blocked_words("darn");
        assert!(clean_body("  \n ", &[]).is_err());
        assert!(clean_body("oh darn", &words).is_err());
        assert_eq!(clean_body("a  \nb\u{0}  ", &[]).unwrap(), "a\nb");
        assert!(clean_title("hey", &[]).is_err());
        assert_eq!(clean_title("  How   do I  start? ", &[]).unwrap(), "How do I start?");
        assert_eq!(parse_tags("Rust, getting started  #Help, rust, x"), vec!["rust", "getting", "started", "help"]);
        assert_eq!(tags_to_db(&["a".into(), "bb".into()]), ",a,bb,");
        assert_eq!(tags_from_db(",a,bb,"), vec!["a", "bb"]);
        assert_eq!(excerpt("**Hello** _world_ and [a link](https://x.io)", 100), "Hello world and a link");
        assert!(quote("ada", "one\ntwo").starts_with("> **@ada** wrote:\n> one\n> two\n"));
    }

    #[test]
    fn usernames_access_and_moderation() {
        assert_eq!(normalize_username("@Ada.Love_lace!"), "adalove_lace");
        assert!(
            username_problem("ab").is_some()
                && username_problem("9x9").is_some()
                && username_problem("admin").is_some()
        );
        assert!(username_problem("ada").is_none());
        assert_eq!(suggest_username("Zoë Ångström", "z@x.io"), "zoeangstrom");
        assert_eq!(suggest_username("", "42@x.io"), "m42");
        let guest = Viewer::default();
        let free = Viewer::new(Some("free"), false, false);
        let paid = Viewer::new(Some("paid"), false, false);
        let suspended = Viewer::new(Some("paid"), false, true);
        let moderator = Viewer::new(Some("free"), true, false);
        assert!(Access::Everyone.allows(&guest) && !Access::Members.allows(&guest) && Access::Members.allows(&free));
        assert!(
            !Access::Paid.allows(&free)
                && Access::Paid.allows(&paid)
                && Access::Moderators.allows(&moderator)
                && !Access::Moderators.allows(&paid)
        );
        assert!(
            !PostAccess::Members.allows(&guest)
                && PostAccess::Members.allows(&free)
                && !PostAccess::Members.allows(&suspended)
        );
        assert!(!PostAccess::Moderators.allows(&paid) && PostAccess::Moderators.allows(&moderator));
        assert!(
            holds(Moderation::NewMembers, ForumModeration::Inherit, 2)
                && !holds(Moderation::NewMembers, ForumModeration::Inherit, 3)
        );
        assert!(holds(Moderation::Off, ForumModeration::All, 99) && !holds(Moderation::All, ForumModeration::Off, 0));
        let now = Utc::now();
        assert!(within_edit_window(now - Duration::days(400), now, 0));
        assert!(
            within_edit_window(now - Duration::minutes(4), now, 5)
                && !within_edit_window(now - Duration::minutes(6), now, 5)
        );
        assert_eq!((rank(0), rank(10), rank(1500)), ("New member", "Member", "Legend"));
    }

    #[test]
    fn forms_settings_paths_and_paging() {
        let f = ForumInput::from_form(&form(&[
            ("name", "Help & Support"),
            ("read_access", "sideways"),
            ("tint", "neon"),
            ("position", "x"),
            ("icon", "💬<b>"),
        ]))
        .unwrap();
        assert_eq!(
            (f.slug.as_str(), f.read_access.as_str(), f.tint.as_str(), f.position, f.kind.as_str()),
            ("help-support", "everyone", "blue", 0, "forum")
        );
        assert!(!f.icon.contains('<'));
        assert!(ForumInput::from_form(&form(&[("name", "x")])).is_err());
        let t = TopicInput::from_form(
            &form(&[("title", "Getting started"), ("body", "Where do I begin?"), ("tags", "intro")]),
            &[],
        )
        .unwrap();
        assert_eq!(t.tags, vec!["intro"]);
        let s = Settings::read(|k| match k {
            SETTING_MODERATION => Some("new".into()),
            SETTING_EDIT_WINDOW => Some("17".into()),
            SETTING_PER_PAGE => Some("500".into()),
            _ => None,
        });
        assert_eq!(
            (s.moderation, s.edit_window, s.per_page, s.title.as_str()),
            (Moderation::NewMembers, 0, 50, "Forums")
        );
        assert_eq!(Paths::new("community/board").map(|p| p.base), None);
        let p = Paths::new("discuss").unwrap();
        assert_eq!(p.public_path("/forums/t/x/"), "/discuss/t/x/");
        assert_eq!(p.internal_path("/discuss/t/x/").as_deref(), Some("/forums/t/x/"));
        assert_eq!((pages(0, 20), pages(41, 20), page_of(21, 20), page_of(20, 20)), (1, 3, 2, 1));
        assert_eq!((compact(999).as_str(), compact(1200).as_str(), compact(15_400).as_str()), ("999", "1.2k", "15k"));
    }
}
