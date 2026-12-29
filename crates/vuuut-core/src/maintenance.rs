//! Tools → Maintenance & Coming soon: the rules.
//!
//! While a mode is on, every visitor gets one page instead of the site; staff
//! who are signed in see the real site, and so does anyone holding the
//! preview link. The page is a page-builder layout stored as a builder
//! template of kind [`TEMPLATE_KIND`], so it is designed in the builder's own
//! editor, and drawn full screen — the theme's header and footer would only
//! lead to pages that are closed.
//!
//! * **Coming soon** answers `200` with `noindex`: the site is new and has
//!   nothing for search engines yet.
//! * **Maintenance** answers `503` with `Retry-After`: search engines keep
//!   what they have and come back.
//!
//! A mode can end by itself: with an end time and "turn off automatically",
//! [`Settings::effective`] reads as off from that moment, so nothing has to
//! run at the minute. Every countdown in the page counts to the same end
//! time ([`set_countdowns`]).
//!
//! The premade designs are builder layouts written by
//! `tools/builder-layouts/maintenance.py` into `assets/maintenance/`.

use serde_json::Value;

pub const KEY_MODE: &str = "maintenance_mode";
pub const KEY_DESIGN: &str = "maintenance_design";
pub const KEY_ENDS_AT: &str = "maintenance_ends_at";
pub const KEY_AUTO_OFF: &str = "maintenance_auto_off";
pub const KEY_PREVIEW_KEY: &str = "maintenance_key";
pub const KEY_ALLOW_PATHS: &str = "maintenance_allow_paths";
pub const KEY_ALLOW_IPS: &str = "maintenance_allow_ips";
pub const KEY_FRAME: &str = "maintenance_frame";
pub const KEY_RETRY_HOURS: &str = "maintenance_retry_hours";
pub const KEY_TITLE: &str = "maintenance_title";

pub const KEYS: &[&str] = &[
    KEY_MODE,
    KEY_DESIGN,
    KEY_ENDS_AT,
    KEY_AUTO_OFF,
    KEY_PREVIEW_KEY,
    KEY_ALLOW_PATHS,
    KEY_ALLOW_IPS,
    KEY_FRAME,
    KEY_RETRY_HOURS,
    KEY_TITLE,
];

/// The builder template kind of a maintenance or coming-soon page.
pub const TEMPLATE_KIND: &str = "maintenance";

/// The cookie the preview link sets, so a visitor holding it browses the
/// real site.
pub const COOKIE: &str = "vuuut-maintenance-pass";
/// The query parameter of the preview link.
pub const PARAM: &str = "site-preview";

pub const MAX_PATHS: usize = 40;
pub const MAX_IPS: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Off,
    ComingSoon,
    Maintenance,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Mode::Off => "off",
            Mode::ComingSoon => "coming_soon",
            Mode::Maintenance => "maintenance",
        }
    }
    pub fn from_key(s: &str) -> Mode {
        match s.trim().trim_matches('"') {
            "coming_soon" => Mode::ComingSoon,
            "maintenance" => Mode::Maintenance,
            _ => Mode::Off,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Mode::Off => "Off",
            Mode::ComingSoon => "Coming soon",
            Mode::Maintenance => "Maintenance",
        }
    }
    /// The HTTP status visitors get.
    pub fn status(self) -> u16 {
        match self {
            Mode::Maintenance => 503,
            _ => 200,
        }
    }
}

/// How the page is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    /// The design alone, filling the window.
    Full,
    /// Inside the active theme, with its header and footer.
    Theme,
}

impl Frame {
    pub fn key(self) -> &'static str {
        match self {
            Frame::Full => "full",
            Frame::Theme => "theme",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub mode: Mode,
    /// The builder template shown, or empty.
    pub design: String,
    /// `YYYY-MM-DDTHH:MM`, UTC, or empty.
    pub ends_at: String,
    pub auto_off: bool,
    /// The secret in the preview link; empty means no link.
    pub preview_key: String,
    /// Addresses that stay open: `/contact/`, or `/legal/*` for everything below.
    pub allow_paths: Vec<String>,
    /// Visitor IP addresses that see the real site.
    pub allow_ips: Vec<String>,
    pub frame: Frame,
    /// `Retry-After` for maintenance, in hours.
    pub retry_hours: u32,
    /// The browser tab title; empty uses the site's title.
    pub title: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::read(|_| None)
    }
}

/// `YYYY-MM-DDTHH:MM`, as typed into a `datetime-local` field, or `None`.
pub fn clean_time(s: &str) -> Option<String> {
    let t = s.trim().trim_matches('"');
    let t = t.get(..16).unwrap_or(t);
    chrono::NaiveDateTime::parse_from_str(t, "%Y-%m-%dT%H:%M").ok().map(|d| d.format("%Y-%m-%dT%H:%M").to_string())
}

/// One allowed address: a path starting with `/`, optionally ending in `*`.
/// The admin, the members API and assets are always open, so they are not
/// needed here.
pub fn clean_path(s: &str) -> Option<String> {
    let t = s.trim();
    let t = t.split(['?', '#']).next().unwrap_or("");
    if !t.starts_with('/')
        || t.len() > 200
        || t.contains("..")
        || t.chars().any(|c| c.is_whitespace() || c.is_control() || c == '<' || c == '>' || c == '"')
    {
        return None;
    }
    if t.contains('*') && (!t.ends_with('*') || t.matches('*').count() > 1) {
        return None;
    }
    Some(t.to_string())
}

pub fn clean_ip(s: &str) -> Option<String> {
    s.trim().parse::<std::net::IpAddr>().ok().map(|ip| ip.to_string())
}

fn list(raw: &str, max: usize, clean: fn(&str) -> Option<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in raw.split(['\n', ',']).filter_map(clean) {
        if !out.contains(&v) && out.len() < max {
            out.push(v);
        }
    }
    out
}

impl Settings {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Settings {
        let text = |k: &str| get(k).unwrap_or_default().trim().trim_matches('"').to_string();
        Settings {
            mode: Mode::from_key(&text(KEY_MODE)),
            design: text(KEY_DESIGN).chars().filter(|c| c.is_ascii_alphanumeric()).take(40).collect(),
            ends_at: clean_time(&text(KEY_ENDS_AT)).unwrap_or_default(),
            auto_off: matches!(text(KEY_AUTO_OFF).as_str(), "true" | "1"),
            preview_key: text(KEY_PREVIEW_KEY).chars().filter(|c| c.is_ascii_alphanumeric()).take(64).collect(),
            allow_paths: list(&get(KEY_ALLOW_PATHS).unwrap_or_default(), MAX_PATHS, clean_path),
            allow_ips: list(&get(KEY_ALLOW_IPS).unwrap_or_default(), MAX_IPS, clean_ip),
            frame: if text(KEY_FRAME) == "theme" { Frame::Theme } else { Frame::Full },
            retry_hours: text(KEY_RETRY_HOURS).parse::<u32>().ok().map(|h| h.clamp(1, 168)).unwrap_or(1),
            title: text(KEY_TITLE).chars().take(120).collect(),
        }
    }

    /// The end time as a moment, if there is one.
    pub fn ends(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        chrono::NaiveDateTime::parse_from_str(&self.ends_at, "%Y-%m-%dT%H:%M").ok().map(|d| d.and_utc())
    }

    /// Whether the mode ended by itself at its end time.
    pub fn expired(&self, now: chrono::DateTime<chrono::Utc>) -> bool {
        self.mode != Mode::Off && self.auto_off && self.ends().is_some_and(|e| now >= e)
    }

    /// The mode in force at `now`.
    pub fn effective(&self, now: chrono::DateTime<chrono::Utc>) -> Mode {
        if self.expired(now) {
            Mode::Off
        } else {
            self.mode
        }
    }

    /// Whether `path` stays open while a mode is on.
    pub fn path_open(&self, path: &str) -> bool {
        let path = crate::url::decode_path(path);
        self.allow_paths.iter().any(|p| {
            let p = crate::url::decode_path(p);
            match p.strip_suffix('*') {
                Some(prefix) => path.starts_with(prefix),
                None => path.trim_end_matches('/') == p.trim_end_matches('/'),
            }
        })
    }

    pub fn ip_open(&self, ip: Option<std::net::IpAddr>) -> bool {
        ip.is_some_and(|ip| self.allow_ips.iter().any(|a| a.parse::<std::net::IpAddr>().ok() == Some(ip)))
    }

    /// Whether `given` is the preview secret. Compared in constant time.
    pub fn key_matches(&self, given: &str) -> bool {
        let a = self.preview_key.as_bytes();
        let b = given.as_bytes();
        if a.is_empty() || a.len() != b.len() {
            return false;
        }
        a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
    }
}

/// A new preview secret.
pub fn new_key() -> String {
    crate::ids::random_hex(16)
}

/// Point every countdown in `layout` at `until` (`YYYY-MM-DDTHH:MM`, UTC).
/// Evergreen countdowns (per visitor) are left alone. Returns how many
/// changed.
pub fn set_countdowns(layout: &mut Value, until: &str) -> usize {
    let mut n = 0;
    walk(layout, &mut |w| {
        if w.get("t").and_then(Value::as_str) == Some("countdown") {
            let s = &mut w["s"];
            if !s.is_object() {
                *s = Value::Object(Default::default());
            }
            if s.get("mode").and_then(Value::as_str) == Some("evergreen") {
                return;
            }
            if s.get("until").and_then(Value::as_str) != Some(until) {
                s["until"] = Value::String(until.to_string());
                n += 1;
            }
        }
    });
    n
}

fn walk(v: &mut Value, f: &mut dyn FnMut(&mut Value)) {
    match v {
        Value::Object(_) => {
            f(v);
            if let Value::Object(m) = v {
                for (_, child) in m.iter_mut() {
                    walk(child, f);
                }
            }
        }
        Value::Array(a) => {
            for child in a {
                walk(child, f);
            }
        }
        _ => {}
    }
}

/// Whether a layout has a countdown that follows the end time.
pub fn has_countdown(layout: &Value) -> bool {
    let mut found = false;
    let mut copy = layout.clone();
    walk(&mut copy, &mut |w| {
        if w.get("t").and_then(Value::as_str) == Some("countdown")
            && w["s"].get("mode").and_then(Value::as_str) != Some("evergreen")
        {
            found = true;
        }
    });
    found
}

// ---------------------------------------------------------------------------
// premade designs
// ---------------------------------------------------------------------------

/// A design that ships with the tool.
pub struct Premade {
    pub key: &'static str,
    pub name: &'static str,
    /// Which mode it was written for; either works in both.
    pub made_for: Mode,
    pub blurb: &'static str,
    /// Three colours for the card when there is no preview yet.
    pub swatch: [&'static str; 3],
    pub json: &'static str,
}

macro_rules! premade {
    ($key:literal, $name:literal, $mode:expr, $blurb:literal, $swatch:expr) => {
        Premade {
            key: $key,
            name: $name,
            made_for: $mode,
            blurb: $blurb,
            swatch: $swatch,
            json: include_str!(concat!("../assets/maintenance/", $key, ".json")),
        }
    };
}

pub const PREMADE: &[Premade] = &[
    premade!(
        "aurora",
        "Aurora",
        Mode::ComingSoon,
        "Northern lights over deep night, a glass countdown and a signup.",
        ["#0b1026", "#7c5cff", "#2de2c4"]
    ),
    premade!(
        "broadsheet",
        "Broadsheet",
        Mode::ComingSoon,
        "An editorial front page: big serif headline, what to expect, a quiet countdown.",
        ["#f3ede3", "#1d1a16", "#b4432c"]
    ),
    premade!(
        "horizon",
        "Horizon",
        Mode::ComingSoon,
        "A full-bleed landscape at first light, white type and a signup.",
        ["#1b2a3a", "#f2c48d", "#ffffff"]
    ),
    premade!(
        "voltage",
        "Voltage",
        Mode::ComingSoon,
        "A launch page in black and electric lime, with typing headline and ticker.",
        ["#0a0a0a", "#c6ff3d", "#f5f5f5"]
    ),
    premade!(
        "greenhouse",
        "Greenhouse",
        Mode::Maintenance,
        "A calm card on sage: what is being done, how far along, when it is back.",
        ["#e9efe7", "#2f5d50", "#ffffff"]
    ),
    premade!(
        "blueprint",
        "Blueprint",
        Mode::Maintenance,
        "A technical status board on drafting blue, with each job's progress.",
        ["#0e3a66", "#8fd3ff", "#ffffff"]
    ),
    premade!(
        "swiss",
        "Swiss",
        Mode::Maintenance,
        "White space, one red dot and a precise return time.",
        ["#ffffff", "#111111", "#e30613"]
    ),
    premade!(
        "nightshift",
        "Night shift",
        Mode::Maintenance,
        "Stars over the mountains: back before sunrise.",
        ["#090d1a", "#f6c667", "#c9d3ff"]
    ),
];

pub fn premade(key: &str) -> Option<&'static Premade> {
    PREMADE.iter().find(|p| p.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn with(pairs: &[(&str, &str)]) -> Settings {
        Settings::read(|k| pairs.iter().find(|(key, _)| *key == k).map(|(_, v)| v.to_string()))
    }

    #[test]
    fn missing_rows_mean_off_and_full_screen() {
        let s = Settings::default();
        assert_eq!(s.mode, Mode::Off);
        assert_eq!(s.frame, Frame::Full);
        assert_eq!(s.retry_hours, 1);
        assert!(s.allow_paths.is_empty() && s.preview_key.is_empty());
    }

    #[test]
    fn a_mode_with_an_end_turns_itself_off_only_when_asked() {
        let s = with(&[(KEY_MODE, "maintenance"), (KEY_ENDS_AT, "2026-12-05T14:00"), (KEY_AUTO_OFF, "true")]);
        let before = chrono::Utc.with_ymd_and_hms(2026, 12, 5, 13, 59, 0).unwrap();
        let after = chrono::Utc.with_ymd_and_hms(2026, 12, 5, 14, 0, 0).unwrap();
        assert_eq!(s.effective(before), Mode::Maintenance);
        assert_eq!(s.effective(after), Mode::Off);
        let stays = with(&[(KEY_MODE, "maintenance"), (KEY_ENDS_AT, "2026-12-05T14:00")]);
        assert_eq!(
            stays.effective(after),
            Mode::Maintenance,
            "without auto-off the end time is only for the countdown"
        );
    }

    #[test]
    fn open_paths_match_exactly_or_by_prefix() {
        let s = with(&[(KEY_ALLOW_PATHS, "/contact/\n/legal/*\nnot-a-path\n/a/../b/\n/x*y")]);
        assert_eq!(s.allow_paths, vec!["/contact/", "/legal/*"]);
        assert!(s.path_open("/contact/") && s.path_open("/contact"));
        assert!(s.path_open("/legal/privacy/"));
        assert!(!s.path_open("/contacts/") && !s.path_open("/"));
    }

    #[test]
    fn ips_and_the_preview_key_are_checked_strictly() {
        let s = with(&[(KEY_ALLOW_IPS, "203.0.113.9, nonsense, ::1"), (KEY_PREVIEW_KEY, "abc123")]);
        assert_eq!(s.allow_ips, vec!["203.0.113.9", "::1"]);
        assert!(s.ip_open("203.0.113.9".parse().ok()));
        assert!(!s.ip_open("203.0.113.10".parse().ok()) && !s.ip_open(None));
        assert!(s.key_matches("abc123"));
        assert!(!s.key_matches("abc12") && !s.key_matches(""));
        assert!(!Settings::default().key_matches(""), "no key, no link");
    }

    #[test]
    fn countdowns_follow_the_end_time_but_evergreen_ones_do_not() {
        let mut l = serde_json::json!({"sections": [{"cols": [{"items": [
            {"t": "countdown", "s": {"until": "2020-01-01T00:00"}},
            {"t": "inner", "cols": [{"items": [{"t": "countdown", "s": {"mode": "evergreen", "hours": 3}}]}]},
            {"t": "heading", "s": {"text": "Hi"}}
        ]}]}]});
        assert!(has_countdown(&l));
        assert_eq!(set_countdowns(&mut l, "2026-12-24T18:00"), 1);
        assert_eq!(l["sections"][0]["cols"][0]["items"][0]["s"]["until"], "2026-12-24T18:00");
        assert!(l["sections"][0]["cols"][0]["items"][1]["cols"][0]["items"][0]["s"].get("until").is_none());
        assert_eq!(set_countdowns(&mut l, "2026-12-24T18:00"), 0, "nothing left to change");
    }

    #[test]
    fn every_premade_design_is_a_valid_layout() {
        assert!(PREMADE.len() >= 8);
        for p in PREMADE {
            let v: Value = serde_json::from_str(p.json).unwrap_or_else(|e| panic!("{}: {e}", p.key));
            let n = crate::builder::normalise(&v).unwrap_or_else(|e| panic!("{}: {e:?}", p.key));
            assert!(!n["sections"].as_array().unwrap().is_empty(), "{}", p.key);
            let html = crate::builder::render(&n, &crate::builder::Settings::read(|_| None));
            assert!(html.contains("vb-page"), "{}", p.key);
        }
        assert_eq!(PREMADE.iter().filter(|p| p.made_for == Mode::ComingSoon).count(), 4);
        // The builder drops what it does not know without a word, so a
        // misspelt key in the generator would silently do nothing.
        fn same(a: &Value, b: &Value, at: &str, lost: &mut Vec<String>) {
            match (a, b) {
                (Value::Object(x), Value::Object(y)) => {
                    for (k, v) in x {
                        match y.get(k) {
                            Some(w) => same(v, w, &format!("{at}.{k}"), lost),
                            None => lost.push(format!("{at}.{k}")),
                        }
                    }
                }
                (Value::Array(x), Value::Array(y)) => {
                    if x.len() != y.len() {
                        lost.push(format!("{at}[{} → {}]", x.len(), y.len()));
                    }
                    for (i, (v, w)) in x.iter().zip(y).enumerate() {
                        same(v, w, &format!("{at}[{i}]"), lost);
                    }
                }
                _ => {}
            }
        }
        for p in PREMADE {
            let v: Value = serde_json::from_str(p.json).unwrap();
            let n = crate::builder::normalise(&v).unwrap();
            let mut lost = Vec::new();
            same(&v["sections"], &n["sections"], p.key, &mut lost);
            same(&v["page"], &n["page"], &format!("{}.page", p.key), &mut lost);
            assert!(lost.is_empty(), "settings the builder dropped: {lost:#?}");
        }
        assert_eq!(PREMADE.iter().filter(|p| p.made_for == Mode::Maintenance).count(), 4);
    }
}
