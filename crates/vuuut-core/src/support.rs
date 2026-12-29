//! Tools → Live Chat & Customer Support: the rules.
//!
//! Live chat and a help desk, on the site itself:
//!
//! * **A chat widget** on every public page. A visitor opens it, reads the
//!   greeting, searches the help articles, and starts a conversation. Staff
//!   answer from the **inbox** in the admin, live. When nobody is there —
//!   outside business hours, or no agent has the admin open — the widget
//!   says so and takes a message with an email address instead, and the
//!   reply goes out by email.
//! * **An inbox**: conversations open, pending (waiting on the visitor) or
//!   resolved; assigned to an agent or not; private notes beside the
//!   replies; canned replies on a `/` shortcut; a rating at the end.
//!
//! This module is the trust boundary. A visitor is anonymous: what they
//! send is reduced by [`message`] and [`VisitorInput`], never trusted as
//! HTML, and turned into HTML only by [`render_text`] (escape first, then
//! links). A visitor is recognised by a random token in a first-party
//! cookie ([`COOKIE`]); only its hash ([`token_hash`]) is stored, so a
//! leaked database cannot be used to read somebody's conversation.
//!
//! No database and no HTTP here.

use crate::directory::{clean, clean_text, is_email, slugify_ascii};
use chrono::{DateTime, Datelike, Timelike, Utc};

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

pub const SETTING_ENABLED: &str = "support_enabled";
pub const SETTING_TITLE: &str = "support_title";
pub const SETTING_GREETING: &str = "support_greeting";
pub const SETTING_REPLY_TIME: &str = "support_reply_time";
pub const SETTING_AWAY: &str = "support_away_message";
pub const SETTING_COLOR: &str = "support_color";
pub const SETTING_POSITION: &str = "support_position";
pub const SETTING_PRECHAT: &str = "support_prechat";
pub const SETTING_AVAILABILITY: &str = "support_availability";
pub const SETTING_OFFLINE: &str = "support_offline";
pub const SETTING_HOURS_ENABLED: &str = "support_hours_enabled";
pub const SETTING_HOURS_DAYS: &str = "support_hours_days";
pub const SETTING_HOURS_OPEN: &str = "support_hours_open";
pub const SETTING_HOURS_CLOSE: &str = "support_hours_close";
pub const SETTING_TIMEZONE: &str = "support_timezone";
pub const SETTING_RATING: &str = "support_rating";
pub const SETTING_ARTICLES: &str = "support_articles";
pub const SETTING_NOTIFY_EMAIL: &str = "support_notify_email";
pub const SETTING_EMAIL_REPLIES: &str = "support_email_replies";
pub const SETTING_AUTO_CLOSE: &str = "support_auto_close_hours";
pub const SETTING_HIDE_PATHS: &str = "support_hide_paths";
pub const SETTING_SOUND: &str = "support_sound";

/// Every key the settings screen writes, for the migration test.
pub const SETTING_KEYS: &[&str] = &[
    SETTING_ENABLED,
    SETTING_TITLE,
    SETTING_GREETING,
    SETTING_REPLY_TIME,
    SETTING_AWAY,
    SETTING_COLOR,
    SETTING_POSITION,
    SETTING_PRECHAT,
    SETTING_AVAILABILITY,
    SETTING_OFFLINE,
    SETTING_HOURS_ENABLED,
    SETTING_HOURS_DAYS,
    SETTING_HOURS_OPEN,
    SETTING_HOURS_CLOSE,
    SETTING_TIMEZONE,
    SETTING_RATING,
    SETTING_ARTICLES,
    SETTING_NOTIFY_EMAIL,
    SETTING_EMAIL_REPLIES,
    SETTING_AUTO_CLOSE,
    SETTING_HIDE_PATHS,
    SETTING_SOUND,
];

pub const DEFAULT_TITLE: &str = "Chat with us";
pub const DEFAULT_GREETING: &str = "Hi there 👋 Ask us anything — we're happy to help.";
pub const DEFAULT_REPLY_TIME: &str = "We typically reply in a few minutes";
pub const DEFAULT_AWAY: &str = "We're away right now. Leave a message and we'll get back to you by email.";
pub const DEFAULT_COLOR: &str = "#FF1A75";

/// The first-party cookie that recognises a returning visitor.
pub const COOKIE: &str = "vuuut-chat";
/// The longest message either side may send.
pub const MAX_MESSAGE: usize = 2000;
/// An agent whose inbox has not checked in for this long is not "online".
pub const PRESENCE_SECONDS: i64 = 120;

/// Where the widget sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Right,
    Left,
}

impl Position {
    pub fn key(self) -> &'static str {
        match self {
            Position::Right => "right",
            Position::Left => "left",
        }
    }
}

/// What the widget asks before the first message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreChat {
    /// Nothing: write straight away.
    None,
    /// Name and email offered, neither required.
    Optional,
    /// Name and email required before chatting.
    Required,
}

impl PreChat {
    pub fn key(self) -> &'static str {
        match self {
            PreChat::None => "none",
            PreChat::Optional => "optional",
            PreChat::Required => "required",
        }
    }
    pub fn from_key(k: &str) -> Self {
        match k {
            "none" => PreChat::None,
            "required" => PreChat::Required,
            _ => PreChat::Optional,
        }
    }
}

/// Whether the team is shown as online.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    /// Online while an agent has the inbox open (and within hours, if set).
    Auto,
    /// Always online — within hours, if set.
    Online,
    /// Always away: every chat is a left message.
    Away,
}

impl Availability {
    pub fn key(self) -> &'static str {
        match self {
            Availability::Auto => "auto",
            Availability::Online => "online",
            Availability::Away => "away",
        }
    }
    pub fn from_key(k: &str) -> Self {
        match k {
            "online" => Availability::Online,
            "away" => Availability::Away,
            _ => Availability::Auto,
        }
    }
}

/// Opening hours: which weekdays (Monday first), and from–to in minutes
/// after midnight, in the support timezone. `close < open` runs overnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hours {
    pub days: [bool; 7],
    pub open: u32,
    pub close: u32,
}

impl Default for Hours {
    fn default() -> Self {
        Hours { days: [true, true, true, true, true, false, false], open: 9 * 60, close: 17 * 60 }
    }
}

pub const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

impl Hours {
    /// `"1,2,3,4,5"` (1 = Monday) into a mask; anything else is ignored.
    pub fn parse_days(raw: &str) -> [bool; 7] {
        let mut days = [false; 7];
        for d in raw.split(',').filter_map(|d| d.trim().parse::<usize>().ok()) {
            if (1..=7).contains(&d) {
                days[d - 1] = true;
            }
        }
        days
    }
    pub fn days_key(&self) -> String {
        self.days
            .iter()
            .enumerate()
            .filter(|(_, on)| **on)
            .map(|(i, _)| (i + 1).to_string())
            .collect::<Vec<_>>()
            .join(",")
    }
    /// Whether `now` falls inside the hours, read in `tz`.
    pub fn is_open(&self, now: DateTime<Utc>, tz: chrono_tz::Tz) -> bool {
        let local = now.with_timezone(&tz);
        let day = local.weekday().num_days_from_monday() as usize;
        let minute = local.hour() * 60 + local.minute();
        if self.open == self.close {
            // Open all day on the days ticked.
            return self.days[day];
        }
        if self.open < self.close {
            return self.days[day] && minute >= self.open && minute < self.close;
        }
        // Overnight: the evening belongs to today, the small hours to yesterday.
        let yesterday = (day + 6) % 7;
        (self.days[day] && minute >= self.open) || (self.days[yesterday] && minute < self.close)
    }
    pub fn label(&self) -> String {
        let days: Vec<&str> = self.days.iter().zip(WEEKDAYS).filter(|(on, _)| **on).map(|(_, d)| d).collect();
        let days = if days.is_empty() { "No days".to_string() } else { days.join(", ") };
        format!("{days} · {}–{}", time_label(self.open), time_label(self.close))
    }
}

/// `"09:30"` into minutes after midnight.
pub fn parse_time(raw: &str) -> Option<u32> {
    let (h, m) = raw.trim().split_once(':')?;
    let (h, m) = (h.trim().parse::<u32>().ok()?, m.trim().parse::<u32>().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

pub fn time_label(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// A colour the widget may be painted with: `#rgb` or `#rrggbb`, nothing
/// that could close the style attribute it is written into.
pub fn color(raw: &str) -> Option<String> {
    let v = raw.trim();
    let hex = v.strip_prefix('#')?;
    ((hex.len() == 3 || hex.len() == 6) && hex.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| format!("#{}", hex.to_ascii_lowercase()))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub title: String,
    pub greeting: String,
    pub reply_time: String,
    pub away: String,
    pub color: String,
    pub position: Position,
    pub prechat: PreChat,
    pub availability: Availability,
    /// When away: take a message (`true`) or hide the widget (`false`).
    pub offline_form: bool,
    pub hours_enabled: bool,
    pub hours: Hours,
    pub timezone: String,
    pub rating: bool,
    pub articles: bool,
    pub notify_email: String,
    pub email_replies: bool,
    /// Resolve a conversation nobody has written in for this long. 0: never.
    pub auto_close_hours: i64,
    /// Path prefixes the widget is not shown on, one per line.
    pub hide_paths: Vec<String>,
    pub sound: bool,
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
        let text = |k: &str, max: usize, d: &str| {
            let v = clean(&raw(k).unwrap_or_default(), max);
            if v.is_empty() {
                d.to_string()
            } else {
                v
            }
        };
        let days = raw(SETTING_HOURS_DAYS).map(|d| Hours::parse_days(&d)).unwrap_or(Hours::default().days);
        let tz = raw(SETTING_TIMEZONE)
            .filter(|t| t.parse::<chrono_tz::Tz>().is_ok())
            .or_else(|| raw("timezone").filter(|t| t.parse::<chrono_tz::Tz>().is_ok()));
        Settings {
            enabled: flag(SETTING_ENABLED, false),
            title: text(SETTING_TITLE, 60, DEFAULT_TITLE),
            greeting: text(SETTING_GREETING, 300, DEFAULT_GREETING),
            reply_time: text(SETTING_REPLY_TIME, 80, DEFAULT_REPLY_TIME),
            away: text(SETTING_AWAY, 300, DEFAULT_AWAY),
            color: raw(SETTING_COLOR).and_then(|c| color(&c)).unwrap_or_else(|| DEFAULT_COLOR.to_ascii_lowercase()),
            position: if raw(SETTING_POSITION).as_deref() == Some("left") { Position::Left } else { Position::Right },
            prechat: PreChat::from_key(&raw(SETTING_PRECHAT).unwrap_or_default()),
            availability: Availability::from_key(&raw(SETTING_AVAILABILITY).unwrap_or_default()),
            offline_form: raw(SETTING_OFFLINE).as_deref() != Some("hide"),
            hours_enabled: flag(SETTING_HOURS_ENABLED, false),
            hours: Hours {
                days,
                open: raw(SETTING_HOURS_OPEN).and_then(|t| parse_time(&t)).unwrap_or(9 * 60),
                close: raw(SETTING_HOURS_CLOSE).and_then(|t| parse_time(&t)).unwrap_or(17 * 60),
            },
            timezone: tz.unwrap_or_else(|| "Etc/UTC".into()),
            rating: flag(SETTING_RATING, true),
            articles: flag(SETTING_ARTICLES, true),
            notify_email: raw(SETTING_NOTIFY_EMAIL).filter(|e| is_email(e)).unwrap_or_default(),
            email_replies: flag(SETTING_EMAIL_REPLIES, true),
            auto_close_hours: raw(SETTING_AUTO_CLOSE)
                .and_then(|v| v.parse::<i64>().ok())
                .map(|n| n.clamp(0, 24 * 30))
                .unwrap_or(24),
            hide_paths: hide_paths(&raw(SETTING_HIDE_PATHS).unwrap_or_default().replace("\\n", "\n")),
            sound: flag(SETTING_SOUND, true),
        }
    }

    pub fn tz(&self) -> chrono_tz::Tz {
        self.timezone.parse().unwrap_or(chrono_tz::UTC)
    }

    /// Whether the team is answering now. `agents_online` is the number of
    /// agents whose inbox checked in within [`PRESENCE_SECONDS`].
    pub fn online(&self, now: DateTime<Utc>, agents_online: i64) -> bool {
        if self.hours_enabled && !self.hours.is_open(now, self.tz()) {
            return false;
        }
        match self.availability {
            Availability::Away => false,
            Availability::Online => true,
            Availability::Auto => agents_online > 0,
        }
    }

    /// Whether the widget belongs on this path at all.
    pub fn shown_on(&self, path: &str) -> bool {
        !hidden_on(path, &self.hide_paths)
    }
}

/// One path prefix per line, each starting with `/`; at most 50.
pub fn hide_paths(raw: &str) -> Vec<String> {
    raw.lines().map(|l| clean(l, 200)).filter(|l| l.starts_with('/')).take(50).collect()
}

pub fn hidden_on(path: &str, prefixes: &[String]) -> bool {
    let path = &*crate::url::decode_path(path);
    prefixes.iter().any(|p| {
        let p = &*crate::url::decode_path(p);
        let p = p.trim_end_matches('*');
        if p == "/" {
            return path == "/";
        }
        path == p || path.starts_with(p) && (p.ends_with('/') || path[p.len()..].starts_with('/'))
    })
}

// ---------------------------------------------------------------------------
// what people send
// ---------------------------------------------------------------------------

/// A message as it will be stored: control characters gone (newlines
/// kept), at most [`MAX_MESSAGE`] characters, and not blank.
pub fn message(raw: &str) -> Option<String> {
    let body = clean_text(raw, MAX_MESSAGE);
    let body = body.trim();
    (!body.is_empty()).then(|| body.to_string())
}

/// One line for the inbox list and notifications.
pub fn preview(body: &str) -> String {
    let one: String = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() <= 120 {
        return one;
    }
    format!("{}…", one.chars().take(119).collect::<String>().trim_end())
}

/// What a visitor says about themselves. Both optional unless the pre-chat
/// form requires them; an address that is given must look like one.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VisitorInput {
    pub name: String,
    pub email: String,
}

impl VisitorInput {
    pub fn from(name: &str, email: &str, prechat: PreChat) -> Result<VisitorInput, &'static str> {
        let name = clean(name, 80);
        let email = clean(email, 191).to_ascii_lowercase();
        if !email.is_empty() && !is_email(&email) {
            return Err("That email address does not look right.");
        }
        if prechat == PreChat::Required && (name.is_empty() || email.is_empty()) {
            return Err("Please tell us your name and email address first.");
        }
        Ok(VisitorInput { name, email })
    }
}

/// A canned reply: a shortcut typed after `/`, a title, the text.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CannedInput {
    pub shortcut: String,
    pub title: String,
    pub body: String,
}

impl CannedInput {
    pub fn from(shortcut: &str, title: &str, body: &str) -> Result<CannedInput, &'static str> {
        let shortcut: String = slugify_ascii(shortcut).chars().take(30).collect();
        let title = clean(title, 120);
        let Some(body) = message(body) else { return Err("Write the reply.") };
        if shortcut.is_empty() {
            return Err("Give the reply a shortcut, like hello or refund.");
        }
        Ok(CannedInput { title: if title.is_empty() { shortcut.clone() } else { title }, shortcut, body })
    }
}

/// A help article shown in the widget.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArticleInput {
    pub title: String,
    pub body: String,
    pub category: String,
    pub published: bool,
}

pub const MAX_ARTICLE: usize = 10_000;

impl ArticleInput {
    pub fn from(title: &str, body: &str, category: &str, published: bool) -> Result<ArticleInput, &'static str> {
        let title = clean(title, 160);
        let body = clean_text(body, MAX_ARTICLE).trim().to_string();
        if title.is_empty() {
            return Err("Give the article a title.");
        }
        if body.is_empty() {
            return Err("Write the article.");
        }
        Ok(ArticleInput { title, body, category: clean(category, 60), published })
    }
}

/// Conversation statuses, in the order the inbox shows them.
pub const STATUSES: &[(&str, &str)] = &[("open", "Open"), ("pending", "Pending"), ("resolved", "Resolved")];

pub fn status_key(raw: &str) -> Option<&'static str> {
    STATUSES.iter().find(|(k, _)| *k == raw).map(|(k, _)| *k)
}

/// Labels on a conversation: lowercase words, comma separated, at most 8.
pub fn labels(raw: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for l in raw.split(',') {
        let l: String = slugify_ascii(l).chars().take(24).collect();
        if !l.is_empty() && !out.contains(&l) && out.len() < 8 {
            out.push(l);
        }
    }
    out.join(",")
}

// ---------------------------------------------------------------------------
// the visitor's token
// ---------------------------------------------------------------------------

/// A fresh random token for the cookie: 32 hex characters.
pub fn new_token() -> String {
    use rand::RngCore;
    let mut b = [0u8; 16];
    rand::rng().fill_bytes(&mut b);
    hex::encode(b)
}

/// The only form the token is stored in.
pub fn token_hash(token: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(format!("vuuut-chat|{token}").as_bytes()))
}

/// The token from a `Cookie:` header, if it has the right shape.
pub fn token_from_cookie_header(header: &str) -> Option<String> {
    header
        .split(';')
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE)
        .map(|(_, v)| v.trim().to_string())
        .filter(|v| v.len() == 32 && v.chars().all(|c| c.is_ascii_hexdigit()))
}

pub fn ip_hash(ip: &str, salt: &str) -> String {
    crate::affiliates::ip_hash(ip, salt)
}

// ---------------------------------------------------------------------------
// text → HTML
// ---------------------------------------------------------------------------

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// A message as HTML: everything escaped, then http(s) links made
/// clickable and newlines turned into breaks. The only path from what a
/// visitor typed to markup.
pub fn render_text(body: &str) -> String {
    let mut out = String::with_capacity(body.len() + 16);
    for (i, line) in body.split('\n').enumerate() {
        if i > 0 {
            out.push_str("<br>");
        }
        for (j, word) in line.split(' ').enumerate() {
            if j > 0 {
                out.push(' ');
            }
            out.push_str(&link_word(word));
        }
    }
    out
}

fn link_word(word: &str) -> String {
    let lower = word.to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) || word.len() < 11 {
        return esc(word);
    }
    // Trailing punctuation belongs to the sentence, not the link.
    let cut = word.trim_end_matches(['.', ',', ')', '!', '?', ';', ':', '"', '\'']);
    let tail = &word[cut.len()..];
    format!(r#"<a href="{u}" target="_blank" rel="noopener nofollow ugc">{u}</a>{}"#, esc(tail), u = esc(cut))
}

/// "3m", "2h 5m", "4d" — how long a wait was.
pub fn duration_label(seconds: i64) -> String {
    let s = seconds.max(0);
    match s {
        0..=59 => format!("{s}s"),
        60..=3599 => format!("{}m", s / 60),
        3600..=86_399 => {
            let m = (s % 3600) / 60;
            if m == 0 {
                format!("{}h", s / 3600)
            } else {
                format!("{}h {m}m", s / 3600)
            }
        }
        _ => format!("{}d", s / 86_400),
    }
}

/// Up to two initials for an avatar.
pub fn initials(name: &str, email: &str) -> String {
    let from_name: String =
        name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase();
    if !from_name.is_empty() {
        return from_name;
    }
    email.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".into())
}

/// What the inbox calls somebody who gave no name.
pub fn display_name(name: &str, email: &str, number: i64) -> String {
    if !name.trim().is_empty() {
        name.trim().to_string()
    } else if !email.trim().is_empty() {
        email.trim().to_string()
    } else {
        format!("Visitor #{number}")
    }
}

/// A browser and system, roughly, from a User-Agent — for the sidebar.
pub fn browser_label(ua: &str) -> String {
    let browser = if ua.contains("Edg/") {
        "Edge"
    } else if ua.contains("OPR/") {
        "Opera"
    } else if ua.contains("Firefox/") {
        "Firefox"
    } else if ua.contains("Chrome/") {
        "Chrome"
    } else if ua.contains("Safari/") {
        "Safari"
    } else {
        ""
    };
    let os = if ua.contains("iPhone") || ua.contains("iPad") {
        "iOS"
    } else if ua.contains("Android") {
        "Android"
    } else if ua.contains("Mac OS X") {
        "macOS"
    } else if ua.contains("Windows") {
        "Windows"
    } else if ua.contains("Linux") {
        "Linux"
    } else {
        ""
    };
    match (browser, os) {
        ("", "") => "Unknown browser".into(),
        (b, "") => b.into(),
        ("", o) => o.into(),
        (b, o) => format!("{b} on {o}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn defaults_change_nothing_until_switched_on() {
        let s = Settings::default();
        assert!(!s.enabled);
        assert_eq!(s.title, DEFAULT_TITLE);
        assert_eq!(s.prechat, PreChat::Optional);
        assert_eq!(s.availability, Availability::Auto);
        assert!(s.offline_form && s.rating && s.articles && s.email_replies);
        assert_eq!(s.auto_close_hours, 24);
    }

    #[test]
    fn a_colour_cannot_escape_its_attribute() {
        assert_eq!(color("#ABC").as_deref(), Some("#abc"));
        assert_eq!(color("#12aB34").as_deref(), Some("#12ab34"));
        assert_eq!(color("red"), None);
        assert_eq!(color("#123\";x"), None);
        assert_eq!(color("#12345"), None);
    }

    #[test]
    fn rendering_escapes_before_linking() {
        let html = render_text("<script>alert(1)</script>\nsee https://example.com/a?b=1&c=2.");
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(html
            .contains(r#"<a href="https://example.com/a?b=1&amp;c=2" target="_blank" rel="noopener nofollow ugc">"#));
        assert!(html.ends_with("</a>."));
        assert!(html.contains("<br>"));
        // A quote cannot break out of the href.
        let html = render_text(r#"https://x.com/"onmouseover="alert(1)"#);
        assert!(!html.contains(r#""onmouseover"#));
        // Only http(s) becomes a link.
        assert!(!render_text("javascript:alert(1)").contains("<a"));
    }

    #[test]
    fn messages_are_trimmed_bounded_and_never_blank() {
        assert_eq!(message("  \n "), None);
        assert_eq!(message(" hi\u{0}there \n").as_deref(), Some("hithere"));
        assert_eq!(message(&"x".repeat(5000)).unwrap().chars().count(), MAX_MESSAGE);
        assert_eq!(preview("a\n\nb   c"), "a b c");
        assert!(preview(&"word ".repeat(60)).ends_with('…'));
    }

    #[test]
    fn the_prechat_form_is_enforced_only_when_required() {
        assert!(VisitorInput::from("", "", PreChat::Optional).is_ok());
        assert!(VisitorInput::from("Ann", "", PreChat::Required).is_err());
        assert!(VisitorInput::from("Ann", "not-an-address", PreChat::None).is_err());
        let v = VisitorInput::from(" Ann ", "ANN@Example.com", PreChat::Required).unwrap();
        assert_eq!((v.name.as_str(), v.email.as_str()), ("Ann", "ann@example.com"));
    }

    #[test]
    fn hours_work_in_the_support_timezone_and_overnight() {
        let tz: chrono_tz::Tz = "Asia/Dhaka".parse().unwrap(); // UTC+6
        let h = Hours::default(); // Mon–Fri 09:00–17:00
                                  // Monday 2026-11-30 03:30 UTC = 09:30 in Dhaka.
        assert!(h.is_open(Utc.with_ymd_and_hms(2026, 11, 30, 3, 30, 0).unwrap(), tz));
        // 02:30 UTC = 08:30 — not yet.
        assert!(!h.is_open(Utc.with_ymd_and_hms(2026, 11, 30, 2, 30, 0).unwrap(), tz));
        // Saturday.
        assert!(!h.is_open(Utc.with_ymd_and_hms(2026, 12, 5, 6, 0, 0).unwrap(), tz));
        // Overnight 22:00–06:00 on Monday only: Tuesday 02:00 local is still Monday's shift.
        let night = Hours { days: [true, false, false, false, false, false, false], open: 22 * 60, close: 6 * 60 };
        assert!(night.is_open(Utc.with_ymd_and_hms(2026, 11, 30, 22, 30, 0).unwrap(), chrono_tz::UTC));
        assert!(!night.is_open(Utc.with_ymd_and_hms(2026, 11, 30, 21, 59, 0).unwrap(), chrono_tz::UTC));
        assert!(night.is_open(Utc.with_ymd_and_hms(2026, 12, 1, 2, 0, 0).unwrap(), chrono_tz::UTC));
        assert!(!night.is_open(Utc.with_ymd_and_hms(2026, 12, 2, 2, 0, 0).unwrap(), chrono_tz::UTC));
        assert_eq!(Hours::parse_days("1,3,9,x,7"), [true, false, true, false, false, false, true]);
        assert_eq!(parse_time("24:00"), None);
        assert_eq!(parse_time("7:05"), Some(425));
    }

    #[test]
    fn online_follows_availability_and_hours() {
        let mut s = Settings::default();
        let now = Utc.with_ymd_and_hms(2026, 12, 5, 12, 0, 0).unwrap(); // Saturday
        assert!(!s.online(now, 0));
        assert!(s.online(now, 1));
        s.availability = Availability::Away;
        assert!(!s.online(now, 3));
        s.availability = Availability::Online;
        assert!(s.online(now, 0));
        s.hours_enabled = true;
        assert!(!s.online(now, 0));
    }

    #[test]
    fn hidden_paths_match_whole_segments() {
        let p = hide_paths("/shop\n/checkout/\nnot-a-path\n/");
        assert_eq!(p.len(), 3);
        assert!(
            hidden_on("/shop", &p)
                && hidden_on("/shop/cart/", &p)
                && hidden_on("/checkout/x", &p)
                && hidden_on("/", &p)
        );
        assert!(!hidden_on("/shopping/", &p) && !hidden_on("/about/", &p));
    }

    #[test]
    fn tokens_are_only_accepted_in_their_own_shape() {
        let t = new_token();
        assert_eq!(t.len(), 32);
        assert_eq!(token_from_cookie_header(&format!("a=b; {COOKIE}={t}; c=d")).as_deref(), Some(t.as_str()));
        assert_eq!(token_from_cookie_header(&format!("{COOKIE}=../../etc")), None);
        assert_ne!(token_hash(&t), t);
    }

    #[test]
    fn canned_replies_and_labels_are_reduced() {
        let c = CannedInput::from("Refund Policy!", "", "We refund within 30 days.").unwrap();
        assert_eq!(c.shortcut, "refund-policy");
        assert_eq!(c.title, "refund-policy");
        assert!(CannedInput::from("", "", "x").is_err());
        assert_eq!(labels("Billing, bug,billing, <b>"), "billing,bug,b");
        assert_eq!(status_key("resolved"), Some("resolved"));
        assert_eq!(status_key("deleted"), None);
    }

    #[test]
    fn labels_for_people_and_waits() {
        assert_eq!(display_name("", "", 7), "Visitor #7");
        assert_eq!(initials("ann lee", ""), "AL");
        assert_eq!(duration_label(3700), "1h 1m");
        assert_eq!(browser_label("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130 Safari/537.36"), "Chrome on macOS");
    }
}
