//! Social Networking: the rules.
//!
//! What BuddyPress, BuddyBoss Platform and PeepSo have in common, on top of
//! the site's own members: profiles with a @handle, an activity stream with
//! comments and likes, groups (public, private on request, hidden by
//! invitation), following, private messages, notifications, blocking and
//! reporting, and the moderation a site owner needs to run it.
//!
//! Pure: no database, no HTTP. This module is the trust boundary for the
//! tool. Everything a member types is rebuilt here — [`ProfileInput`],
//! [`GroupInput`], [`clean_post`] — and stored as plain text; it becomes HTML
//! only through [`render_body`], which escapes first and then adds the only
//! markup a post may have: links (`rel="nofollow ugc"`), @mentions and
//! #hashtags.

use crate::directory::{clean, clean_text, is_email, safe_image, safe_url, slugify, slugify_ascii};
use chrono::{DateTime, Utc};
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

keyed!(Privacy {
    Public => "public", "Public — anyone can join and read";
    Private => "private", "Private — join on request; posts for members only";
    Hidden => "hidden", "Hidden — by invitation; not listed";
} default Public);

keyed!(GroupRole {
    Owner => "owner", "Owner";
    Admin => "admin", "Admin";
    Moderator => "moderator", "Moderator";
    Member => "member", "Member";
} default Member);

impl GroupRole {
    /// Can approve requests, hide posts and remove members.
    pub fn moderates(self) -> bool {
        matches!(self, GroupRole::Owner | GroupRole::Admin | GroupRole::Moderator)
    }
    /// Can change the group's details and people's roles.
    pub fn manages(self) -> bool {
        matches!(self, GroupRole::Owner | GroupRole::Admin)
    }
}

keyed!(Moderation {
    Off => "off", "Publish straight away";
    NewMembers => "new", "Hold the first 3 posts of each new member for approval";
    All => "all", "Hold every post for approval";
} default Off);

keyed!(MessagePolicy {
    Everyone => "everyone", "Anyone in the community";
    Following => "following", "Only people I follow";
    Nobody => "none", "Nobody";
} default Everyone);

pub const TINTS: [&str; 8] = ["blue", "teal", "green", "amber", "purple", "pink", "red", "slate"];
/// How many posts a new member has held when moderation is `new`.
pub const NEW_MEMBER_POSTS: i64 = 3;
pub const MAX_POST: usize = 5000;
pub const MAX_MESSAGE: usize = 5000;

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

pub const SETTING_ENABLED: &str = "community_enabled";
pub const SETTING_TITLE: &str = "community_title";
pub const SETTING_INTRO: &str = "community_intro";
pub const SETTING_BASE_PATH: &str = "community_base_path";
pub const SETTING_VISIBILITY: &str = "community_visibility";
pub const SETTING_WHO_CAN_JOIN: &str = "community_who_can_join";
pub const SETTING_MODERATION: &str = "community_moderation";
pub const SETTING_GROUP_CREATION: &str = "community_group_creation";
pub const SETTING_MESSAGING: &str = "community_messaging";
pub const SETTING_BLOCKED_WORDS: &str = "community_blocked_words";
pub const SETTING_PROFILE_FIELDS: &str = "community_profile_fields";
pub const SETTING_GUIDELINES: &str = "community_guidelines";
pub const SETTING_NOTIFY_EMAIL: &str = "community_notify_email";

/// Where the public pages live unless Settings says otherwise.
pub const DEFAULT_BASE: &str = "network";
/// The prefix the routes are mounted under; every other base is mapped onto it.
pub const INTERNAL_BASE: &str = "community";
pub const DEFAULT_TITLE: &str = "Community";
/// Handles nobody may take: the community's own pages and staff-sounding names.
pub const RESERVED_HANDLES: &[&str] = &[
    "admin",
    "administrator",
    "moderator",
    "mod",
    "staff",
    "support",
    "help",
    "system",
    "root",
    "owner",
    "team",
    "everyone",
    "here",
    "me",
    "new",
    "members",
    "groups",
    "messages",
    "notifications",
    "settings",
    "join",
];
/// Group addresses that are the groups pages' own.
pub const RESERVED_SLUGS: &[&str] = &["new", "assets", "mine"];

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
                | "tag"
                | "author"
                | "p"
                | "members"
                | "search"
        ) {
            return None;
        }
        Some(Paths { base: clean })
    }
    pub fn public_path(&self, internal: &str) -> String {
        if self.base == INTERNAL_BASE {
            return internal.into();
        }
        match internal.strip_prefix("/community/") {
            Some(tail) => format!("/{}/{tail}", self.base),
            None if internal == "/community" => format!("/{}", self.base),
            None => internal.into(),
        }
    }
    pub fn internal_path(&self, public: &str) -> Option<String> {
        if self.base == INTERNAL_BASE {
            return None;
        }
        let rest = public.strip_prefix('/')?.strip_prefix(self.base.as_str())?;
        if rest.is_empty() {
            return Some("/community".into());
        }
        rest.strip_prefix('/').map(|t| format!("/community/{t}"))
    }
}

/// A profile question every member can answer (Settings → Profile fields).
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct ProfileField {
    pub key: String,
    pub label: String,
    /// `text` | `url` | `select`
    #[serde(default)]
    pub kind: String,
    /// For `select`.
    #[serde(default)]
    pub options: Vec<String>,
}

/// `Label` per line; `Label: a, b, c` makes a choice; `Label (link)` a link.
pub fn profile_fields_from_lines(raw: &str) -> Vec<ProfileField> {
    let mut out: Vec<ProfileField> = Vec::new();
    for line in raw.lines() {
        let line = clean(line, 300);
        if line.is_empty() {
            continue;
        }
        let (label, options) = match line.split_once(':') {
            Some((l, o)) => (
                l.trim().to_string(),
                o.split(',').map(|x| clean(x, 60)).filter(|x| !x.is_empty()).take(30).collect::<Vec<_>>(),
            ),
            None => (line.clone(), Vec::new()),
        };
        let (label, kind) = match label.strip_suffix("(link)") {
            Some(l) => (l.trim().to_string(), "url"),
            None if !options.is_empty() => (label, "select"),
            None => (label, "text"),
        };
        let label = clean(&label, 60);
        let key = slugify_ascii(&label).replace('-', "_");
        if key.is_empty() || out.iter().any(|f| f.key == key) {
            continue;
        }
        out.push(ProfileField { key, label, kind: kind.into(), options });
        if out.len() >= 12 {
            break;
        }
    }
    out
}

pub fn profile_fields_to_lines(fields: &[ProfileField]) -> String {
    fields
        .iter()
        .map(|f| match f.kind.as_str() {
            "select" => format!("{}: {}", f.label, f.options.join(", ")),
            "url" => format!("{} (link)", f.label),
            _ => f.label.clone(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub title: String,
    pub intro: String,
    /// `public` — anyone can read; `members` — signed-in members only.
    pub visibility: String,
    /// `members` — any member; `paid` — paid (or comped) members.
    pub who_can_join: String,
    pub moderation: Moderation,
    /// `members` — any community member can start a group; `staff` — staff only.
    pub group_creation: String,
    pub messaging: bool,
    pub blocked_words: Vec<String>,
    pub profile_fields: Vec<ProfileField>,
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
        let fields: Vec<ProfileField> =
            get(SETTING_PROFILE_FIELDS).and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default();
        Settings {
            enabled: flag(SETTING_ENABLED, false),
            title: if title.is_empty() { DEFAULT_TITLE.into() } else { title },
            intro: clean(&raw(SETTING_INTRO).unwrap_or_default(), 400),
            visibility: if raw(SETTING_VISIBILITY).as_deref() == Some("members") {
                "members".into()
            } else {
                "public".into()
            },
            who_can_join: if raw(SETTING_WHO_CAN_JOIN).as_deref() == Some("paid") {
                "paid".into()
            } else {
                "members".into()
            },
            moderation: Moderation::from_key(&raw(SETTING_MODERATION).unwrap_or_default()),
            group_creation: if raw(SETTING_GROUP_CREATION).as_deref() == Some("staff") {
                "staff".into()
            } else {
                "members".into()
            },
            messaging: flag(SETTING_MESSAGING, true),
            blocked_words: blocked_words(&raw(SETTING_BLOCKED_WORDS).unwrap_or_default()),
            profile_fields: fields.into_iter().take(12).collect(),
            guidelines: clean_text(&raw(SETTING_GUIDELINES).unwrap_or_default(), 4000),
            notify_email: raw(SETTING_NOTIFY_EMAIL).filter(|e| is_email(e)).unwrap_or_default(),
            paths: Paths::read(get),
        }
    }

    /// May a member with this status join?
    pub fn can_join(&self, member_status: &str) -> bool {
        self.who_can_join != "paid" || matches!(member_status, "paid" | "comped")
    }
}

/// Words, comma- or line-separated, lower-cased, de-duplicated.
pub fn blocked_words(raw: &str) -> Vec<String> {
    let mut v: Vec<String> =
        raw.split([',', '\n']).map(|w| clean(w, 60).to_lowercase()).filter(|w| !w.is_empty()).collect();
    v.sort();
    v.dedup();
    v.truncate(500);
    v
}

/// The first blocked word `text` contains as a whole word, if any.
pub fn contains_blocked(text: &str, words: &[String]) -> Option<String> {
    if words.is_empty() {
        return None;
    }
    let lower = text.to_lowercase();
    let tokens: Vec<&str> =
        lower.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|t| !t.is_empty()).collect();
    words
        .iter()
        .find(|w| if w.contains(' ') { lower.contains(w.as_str()) } else { tokens.contains(&w.as_str()) })
        .cloned()
}

// ---------------------------------------------------------------------------
// input
// ---------------------------------------------------------------------------

/// A handle as typed: `@Ada_Lovelace` → `ada_lovelace`.
pub fn normalize_handle(raw: &str) -> String {
    raw.trim()
        .trim_start_matches('@')
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(30)
        .collect()
}

pub fn handle_problem(h: &str) -> Option<&'static str> {
    if h.len() < 3 {
        return Some("Your handle needs at least 3 letters, numbers or underscores.");
    }
    if !h.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return Some("Your handle must start with a letter.");
    }
    if RESERVED_HANDLES.contains(&h) {
        return Some("That handle is reserved. Please choose another.");
    }
    None
}

/// A handle suggestion from a name or an email.
pub fn suggest_handle(name: &str, email: &str) -> String {
    let from_name: String = crate::site_search::normalize(name)
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    let from_email = normalize_handle(email.split('@').next().unwrap_or(""));
    let mut h = if from_name.len() >= 3 { from_name } else { from_email };
    if !h.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        h = format!("m{h}");
    }
    while h.len() < 3 {
        h.push('x');
    }
    h.chars().take(24).collect()
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProfileInput {
    pub handle: String,
    pub display_name: String,
    pub headline: String,
    pub bio: String,
    pub avatar: String,
    pub cover: String,
    pub location: String,
    pub website: String,
    pub fields: HashMap<String, String>,
    pub messages: String,
}

impl ProfileInput {
    pub fn from_form(form: &HashMap<String, String>, defs: &[ProfileField]) -> Result<ProfileInput, String> {
        let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        let handle = normalize_handle(get("handle"));
        if let Some(p) = handle_problem(&handle) {
            return Err(p.into());
        }
        let display_name = clean(get("display_name"), 120);
        if display_name.chars().count() < 2 {
            return Err("Add the name people will see.".into());
        }
        let mut fields = HashMap::new();
        for d in defs {
            let v = clean(get(&format!("field_{}", d.key)), 300);
            if v.is_empty() {
                continue;
            }
            let v = match d.kind.as_str() {
                "url" => safe_url(&v)
                    .filter(|u| !u.is_empty())
                    .ok_or_else(|| format!("“{}” must be a web address (https://…).", d.label))?,
                "select" if !d.options.contains(&v) => continue,
                _ => v,
            };
            fields.insert(d.key.clone(), v);
        }
        Ok(ProfileInput {
            handle,
            display_name,
            headline: clean(get("headline"), 160),
            bio: clean_text(get("bio"), 2000),
            avatar: safe_image(get("avatar")).ok_or("The photo must be an image address.")?,
            cover: safe_image(get("cover")).ok_or("The cover must be an image address.")?,
            location: clean(get("location"), 120),
            website: safe_url(get("website")).ok_or("The website must start with https://.")?,
            fields,
            messages: MessagePolicy::from_key(get("messages")).key().into(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct GroupInput {
    pub name: String,
    pub slug: String,
    pub description: String,
    pub avatar: String,
    pub cover: String,
    pub tint: String,
    pub privacy: String,
}

impl GroupInput {
    pub fn from_form(form: &HashMap<String, String>) -> Result<GroupInput, String> {
        let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        let name = clean(get("name"), 120);
        if name.chars().count() < 3 {
            return Err("Give the group a name of at least 3 characters.".into());
        }
        let slug = slugify(get("slug"));
        let tint = get("tint");
        Ok(GroupInput {
            slug: if slug.is_empty() { slugify(&name) } else { slug },
            name,
            description: clean_text(get("description"), 2000),
            avatar: safe_image(get("avatar")).ok_or("The picture must be an image address.")?,
            cover: safe_image(get("cover")).ok_or("The cover must be an image address.")?,
            tint: if TINTS.contains(&tint) { tint.into() } else { "blue".into() },
            privacy: Privacy::from_key(get("privacy")).key().into(),
        })
    }
}

/// A post or comment as typed: control characters dropped, runs of blank
/// lines collapsed, bounded. `Err` when nothing is left or a blocked word
/// is in it.
pub fn clean_post(raw: &str, max: usize, blocked: &[String]) -> Result<String, String> {
    let text = clean_text(raw, max + 1);
    if text.chars().count() > max {
        return Err(format!("That's too long — keep it under {max} characters."));
    }
    let mut out = String::new();
    let mut blank = 0;
    for line in text.lines() {
        if line.trim().is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    let out = out.trim().to_string();
    if out.is_empty() {
        return Err("Write something first.".into());
    }
    if contains_blocked(&out, blocked).is_some() {
        return Err("Your post contains a word this community doesn't allow. Please rephrase it.".into());
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// output
// ---------------------------------------------------------------------------

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// The @handles a text mentions, in order, without repeats.
pub fn mentions(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '@' && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_')) {
            let h: String = chars[i + 1..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == '_').collect();
            let h = h.to_lowercase();
            if h.len() >= 3 && !out.contains(&h) {
                out.push(h.clone());
            }
            i += 1 + h.len();
            continue;
        }
        i += 1;
    }
    out
}

/// Plain text → the HTML of a post. Escapes everything, then turns into
/// links only: http(s) addresses (`rel="nofollow ugc noopener"`), @handles
/// that `is_member` knows (to `member_url`), and #hashtags (to `tag_url`).
/// Paragraphs on blank lines, `<br>` on single ones.
pub fn render_body(
    text: &str,
    is_member: impl Fn(&str) -> bool,
    member_url: impl Fn(&str) -> String,
    tag_url: impl Fn(&str) -> String,
) -> String {
    let render_line = |line: &str| -> String {
        let mut out = String::new();
        for (wi, word) in line.split(' ').enumerate() {
            if wi > 0 {
                out.push(' ');
            }
            // Peel trailing punctuation so "see https://x.io." links the address.
            let trimmed = word.trim_end_matches(['.', ',', '!', '?', ')', ';', ':', '"', '\'']);
            let tail = &word[trimmed.len()..];
            let lower = trimmed.to_ascii_lowercase();
            if (lower.starts_with("https://") || lower.starts_with("http://"))
                && trimmed.len() > 8
                && safe_url(trimmed).is_some_and(|u| !u.is_empty())
            {
                let shown: String = trimmed.split("://").nth(1).unwrap_or(trimmed).chars().take(48).collect();
                out.push_str(&format!(
                    r#"<a href="{}" rel="nofollow ugc noopener" target="_blank">{}{}</a>{}"#,
                    esc(trimmed),
                    esc(&shown),
                    if trimmed.len() > shown.len() + 8 { "…" } else { "" },
                    esc(tail)
                ));
                continue;
            }
            if let Some(h) = trimmed.strip_prefix('@') {
                let handle = normalize_handle(h);
                if handle.len() == h.len() && handle.len() >= 3 && is_member(&handle) {
                    out.push_str(&format!(
                        r#"<a class="vc-mention" href="{}">@{}</a>{}"#,
                        esc(&member_url(&handle)),
                        esc(h),
                        esc(tail)
                    ));
                    continue;
                }
            }
            if let Some(t) = trimmed.strip_prefix('#') {
                let tag: String = t.chars().filter(|c| crate::slug::is_word(*c) || *c == '_').collect();
                if !tag.is_empty()
                    && tag.chars().count() == t.chars().count()
                    && tag.chars().any(|c| c.is_alphabetic())
                    && tag.chars().count() <= 40
                {
                    out.push_str(&format!(
                        r#"<a class="vc-tag" href="{}">#{}</a>{}"#,
                        esc(&tag_url(&tag.to_lowercase())),
                        esc(t),
                        esc(tail)
                    ));
                    continue;
                }
            }
            out.push_str(&esc(word));
        }
        out
    };
    text.split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .map(|p| format!("<p>{}</p>", p.lines().map(render_line).collect::<Vec<_>>().join("<br>")))
        .collect()
}

/// "just now", "5m", "3h", "2d", then "4 Dec", then "4 Dec 2025".
pub fn ago(t: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let s = (now - t).num_seconds().max(0);
    match s {
        0..=59 => "just now".into(),
        60..=3599 => format!("{}m", s / 60),
        3600..=86_399 => format!("{}h", s / 3600),
        86_400..=604_799 => format!("{}d", s / 86_400),
        _ if t.format("%Y").to_string() == now.format("%Y").to_string() => t.format("%-d %b").to_string(),
        _ => t.format("%-d %b %Y").to_string(),
    }
}

/// What a notification says, after the actor's name.
pub fn notification_text(kind: &str) -> &'static str {
    match kind {
        "like" => "liked your post",
        "comment" => "commented on your post",
        "reply" => "also commented on a post you commented on",
        "mention" => "mentioned you",
        "follow" => "started following you",
        "group_request" => "asked to join your group",
        "group_approved" => "approved your request to join",
        "group_invite" => "invited you to a group",
        "message" => "sent you a message",
        _ => "did something",
    }
}

/// Initials for an avatar placeholder.
pub fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(v: &[(&str, &str)]) -> HashMap<String, String> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn handles_are_normalized_checked_and_suggested() {
        assert_eq!(normalize_handle("@Ada.Love_lace!"), "adalove_lace");
        assert!(handle_problem("ab").is_some());
        assert!(handle_problem("9lives").is_some());
        assert!(handle_problem("admin").is_some());
        assert!(handle_problem("ada").is_none());
        assert_eq!(suggest_handle("Zoë Ångström", "z@x.io"), "zoeangstrom");
        assert_eq!(suggest_handle("", "42@x.io"), "m42");
    }

    #[test]
    fn a_post_renders_escaped_with_only_links_mentions_and_tags() {
        let html = render_body(
            "Hi @ada & @nobody <script>alert(1)</script>\nsee https://example.com/a?b=1. #Rust_lang!\n\nnext",
            |h| h == "ada",
            |h| format!("/community/members/{h}/"),
            |t| format!("/community/?tag={t}"),
        );
        assert!(html.contains(r#"<a class="vc-mention" href="/community/members/ada/">@ada</a>"#));
        assert!(html.contains("@nobody"), "an unknown handle stays text");
        assert!(html.contains("&lt;script&gt;") && !html.contains("<script>"));
        assert!(
            html.contains(r#"href="https://example.com/a?b=1" rel="nofollow ugc noopener""#) && html.contains("</a>."),
            "trailing dot outside the link"
        );
        assert!(html.contains(r#"href="/community/?tag=rust_lang">#Rust_lang</a>!"#));
        assert!(html.contains("<br>") && html.matches("<p>").count() == 2);
        let js = render_body("javascript:alert(1) http://\"onmouseover=x", |_| false, |h| h.into(), |t| t.into());
        assert!(!js.contains("<a "), "{js}");
        assert_eq!(mentions("@Ada hi @ada, @bo @ben_k email@x.io"), vec!["ada", "ben_k"]);
    }

    #[test]
    fn posts_are_cleaned_bounded_and_filtered() {
        let words = blocked_words("darn, Heck\nheck");
        assert_eq!(words, vec!["darn", "heck"]);
        assert!(clean_post("  \n\n ", 100, &words).is_err());
        assert!(clean_post("oh DARN it", 100, &words).is_err());
        assert!(clean_post("darnation is fine", 100, &words).is_ok(), "whole words only");
        assert_eq!(clean_post("a\n\n\n\nb\u{0}", 100, &[]).unwrap(), "a\n\nb");
        assert!(clean_post(&"x".repeat(101), 100, &[]).unwrap_err().contains("100"));
    }

    #[test]
    fn profiles_and_groups_are_rebuilt() {
        let defs = profile_fields_from_lines("Company\nRole: Designer, Engineer, Other\nPortfolio (link)\nCompany");
        assert_eq!(defs.len(), 3);
        assert_eq!((defs[1].kind.as_str(), defs[2].kind.as_str()), ("select", "url"));
        assert_eq!(profile_fields_to_lines(&defs), "Company\nRole: Designer, Engineer, Other\nPortfolio (link)");
        let p = ProfileInput::from_form(
            &form(&[
                ("handle", "@Ada"),
                ("display_name", "Ada"),
                ("field_role", "Hacker"),
                ("field_company", "Analytical"),
                ("website", ""),
            ]),
            &defs,
        )
        .unwrap();
        assert_eq!(p.handle, "ada");
        assert_eq!(p.fields.get("company").map(String::as_str), Some("Analytical"));
        assert!(!p.fields.contains_key("role"), "a choice not offered is dropped");
        assert!(ProfileInput::from_form(
            &form(&[("handle", "ada"), ("display_name", "Ada"), ("field_portfolio", "javascript:x")]),
            &defs
        )
        .is_err());
        let g =
            GroupInput::from_form(&form(&[("name", "Book Club"), ("privacy", "sideways"), ("tint", "neon")])).unwrap();
        assert_eq!((g.slug.as_str(), g.privacy.as_str(), g.tint.as_str()), ("book-club", "public", "blue"));
        assert!(GroupRole::Moderator.moderates() && !GroupRole::Moderator.manages());
    }

    #[test]
    fn settings_paths_and_labels() {
        let s = Settings::read(|k| match k {
            SETTING_WHO_CAN_JOIN => Some("paid".into()),
            SETTING_MODERATION => Some("new".into()),
            SETTING_PROFILE_FIELDS => Some(r#"[{"key":"company","label":"Company","kind":"text"}]"#.into()),
            _ => None,
        });
        assert!(!s.can_join("free") && s.can_join("comped"));
        assert_eq!(s.moderation, Moderation::NewMembers);
        assert_eq!(s.profile_fields.len(), 1);
        assert_eq!(Paths::new("forum").unwrap().public_path("/community/groups/"), "/forum/groups/");
        assert!(Paths::new("events").is_none());
        let now = Utc::now();
        assert_eq!(ago(now - chrono::Duration::minutes(5), now), "5m");
        assert_eq!(initials("ada king"), "AK");
    }
}
