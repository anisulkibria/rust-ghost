//! `{{date}}`: moment-style formats, localised formats, relative time.

use super::*;

// ---------------------------------------------------------------------------
// date
// ---------------------------------------------------------------------------

pub struct DateHelper;
impl HelperDef for DateHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        // `{{date}}` with no argument formats the current scope's
        // published_at, falling back to "now" when there isn't one.
        let raw = match h.param(0).map(|p| p.value().clone()) {
            Some(v) => v,
            None => current_value(rc, ctx).get("published_at").cloned().unwrap_or(Value::Null),
        };
        let format = hash_str(h, "format").unwrap_or_else(|| "ll".into());
        let timezone = hash_str(h, "timezone")
            .or_else(|| root_get(rc, ctx, "site.timezone").as_str().map(str::to_string))
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| "Etc/UTC".into());
        let tz: chrono_tz::Tz = timezone.parse().unwrap_or(chrono_tz::Tz::UTC);

        let dt = raw
            .as_str()
            .and_then(parse_flexible)
            .unwrap_or_else(chrono::Utc::now);

        let formatted = if hash_flag(h, "timeago") {
            time_ago(&dt)
        } else {
            format_moment(&dt.with_timezone(&tz), &format)
        };
        write_out(rc, out, &formatted, false)
    }
}

pub(crate) fn parse_flexible(s: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    // ISO (API shape) or Ghost DB shape
    chrono::DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&chrono::Utc))
        .or_else(|| {
            chrono::NaiveDateTime::parse_from_str(s.trim_end_matches('Z').split_once('.').map(|(a, _)| a).unwrap_or(s), "%Y-%m-%dT%H:%M:%S")
                .ok()
                .map(|n| chrono::DateTime::from_naive_utc_and_offset(n, chrono::Utc))
        })
        .or_else(|| {
            chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")
                .ok()
                .map(|n| chrono::DateTime::from_naive_utc_and_offset(n, chrono::Utc))
        })
        .or_else(|| {
            chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
                .ok()
                .and_then(|d| d.and_hms_opt(0, 0, 0).map(|t| chrono::DateTime::from_naive_utc_and_offset(t, chrono::Utc)))
        })
}

/// moment.js' localized format tokens, in the `en` locale Ghost defaults to.
/// Longest first so `LLLL` is not read as `LLL` + `L`.
pub(crate) const LOCALIZED_FORMATS: &[(&str, &str)] = &[
    ("LTS", "h:mm:ss A"),
    ("LT", "h:mm A"),
    ("LLLL", "dddd, MMMM D, YYYY h:mm A"),
    ("LLL", "MMMM D, YYYY h:mm A"),
    ("LL", "MMMM D, YYYY"),
    ("L", "MM/DD/YYYY"),
    ("llll", "ddd, MMM D, YYYY h:mm A"),
    ("lll", "MMM D, YYYY h:mm A"),
    ("ll", "MMM D, YYYY"),
    ("l", "M/D/YYYY"),
];

/// Expand `ll`, `LLLL`, `LT`, … into the underlying token string. Text inside
/// `[…]` is literal in moment and is copied through untouched.
pub(crate) fn expand_localized(format: &str) -> String {
    let mut out = String::with_capacity(format.len());
    let mut rest = format;
    while !rest.is_empty() {
        if let Some(stripped) = rest.strip_prefix('[') {
            match stripped.find(']') {
                Some(end) => {
                    out.push_str(&rest[..end + 2]);
                    rest = &rest[end + 2..];
                }
                None => {
                    out.push_str(rest);
                    break;
                }
            }
            continue;
        }
        match LOCALIZED_FORMATS.iter().find(|(tok, _)| rest.starts_with(tok)) {
            Some((tok, pattern)) => {
                out.push_str(pattern);
                rest = &rest[tok.len()..];
            }
            None => {
                let ch = rest.chars().next().unwrap_or('\0');
                out.push(ch);
                rest = &rest[ch.len_utf8()..];
            }
        }
    }
    out
}

/// moment.js format tokens, longest match first.
pub(crate) const MOMENT_TOKENS: &[&str] = &[
    "YYYY", "YY", "MMMM", "MMM", "MM", "Mo", "M", "DDDD", "DDDo", "DDD", "DD", "Do", "D", "dddd",
    "ddd", "dd", "do", "d", "Qo", "Q", "ww", "w", "HH", "H", "hh", "h", "kk", "k", "mm", "m", "ss",
    "s", "SSS", "SS", "S", "A", "a", "ZZ", "Z", "zz", "z", "X", "x", "E", "e", "gggg", "GGGG",
];

/// moment.js formatting → the equivalent chrono output.
pub(crate) fn format_moment(dt: &chrono::DateTime<chrono_tz::Tz>, format: &str) -> String {
    use chrono::{Datelike, Timelike};

    let expanded = expand_localized(format);
    let mut out = String::with_capacity(expanded.len());
    let mut rest = expanded.as_str();

    while !rest.is_empty() {
        // [literal text] is emitted verbatim, brackets stripped
        if let Some(stripped) = rest.strip_prefix('[') {
            match stripped.find(']') {
                Some(end) => {
                    out.push_str(&stripped[..end]);
                    rest = &stripped[end + 1..];
                }
                None => {
                    out.push_str(stripped);
                    break;
                }
            }
            continue;
        }

        let Some(tok) = MOMENT_TOKENS.iter().find(|t| rest.starts_with(**t)) else {
            let ch = rest.chars().next().unwrap_or('\0');
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
            continue;
        };

        let hour12 = if dt.hour() % 12 == 0 { 12 } else { dt.hour() % 12 };
        let rep = match *tok {
            "YYYY" => dt.format("%Y").to_string(),
            "YY" => dt.format("%y").to_string(),
            "gggg" | "GGGG" => dt.format("%Y").to_string(),
            "MMMM" => dt.format("%B").to_string(),
            "MMM" => dt.format("%b").to_string(),
            "MM" => format!("{:02}", dt.month()),
            "Mo" => ordinal(dt.month() as i64),
            "M" => dt.month().to_string(),
            "DDDD" => format!("{:03}", dt.ordinal()),
            "DDDo" => ordinal(dt.ordinal() as i64),
            "DDD" => dt.ordinal().to_string(),
            "DD" => format!("{:02}", dt.day()),
            "Do" => ordinal(dt.day() as i64),
            "D" => dt.day().to_string(),
            "dddd" => dt.format("%A").to_string(),
            "ddd" => dt.format("%a").to_string(),
            "dd" => dt.format("%a").to_string().chars().take(2).collect(),
            "do" => ordinal(dt.weekday().num_days_from_sunday() as i64),
            "d" | "e" => dt.weekday().num_days_from_sunday().to_string(),
            "E" => dt.weekday().number_from_monday().to_string(),
            "Qo" => ordinal(((dt.month() + 2) / 3) as i64),
            "Q" => ((dt.month() + 2) / 3).to_string(),
            "ww" => dt.format("%W").to_string(),
            "w" => dt.iso_week().week().to_string(),
            "HH" => format!("{:02}", dt.hour()),
            "H" => dt.hour().to_string(),
            "hh" => format!("{hour12:02}"),
            "h" => hour12.to_string(),
            // k is the 1-24 hour clock
            "kk" => format!("{:02}", if dt.hour() == 0 { 24 } else { dt.hour() }),
            "k" => if dt.hour() == 0 { 24 } else { dt.hour() }.to_string(),
            "mm" => format!("{:02}", dt.minute()),
            "m" => dt.minute().to_string(),
            "ss" => format!("{:02}", dt.second()),
            "s" => dt.second().to_string(),
            "SSS" => format!("{:03}", dt.timestamp_subsec_millis()),
            "SS" => format!("{:02}", dt.timestamp_subsec_millis() / 10),
            "S" => (dt.timestamp_subsec_millis() / 100).to_string(),
            "A" => if dt.hour() < 12 { "AM" } else { "PM" }.to_string(),
            "a" => if dt.hour() < 12 { "am" } else { "pm" }.to_string(),
            "ZZ" => dt.format("%z").to_string(),
            "Z" => dt.format("%:z").to_string(),
            "zz" | "z" => dt.format("%Z").to_string(),
            "X" => dt.timestamp().to_string(),
            "x" => dt.timestamp_millis().to_string(),
            _ => tok.to_string(),
        };
        out.push_str(&rep);
        rest = &rest[tok.len()..];
    }
    out
}

/// English ordinal suffix, as moment's `Do`/`Mo` tokens produce.
pub(crate) fn ordinal(n: i64) -> String {
    let suffix = match (n % 10, n % 100) {
        (1, 11) | (2, 12) | (3, 13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

pub(crate) fn time_ago(dt: &chrono::DateTime<chrono::Utc>) -> String {
    let secs = (chrono::Utc::now() - dt).num_seconds().max(0);
    match secs {
        s if s < 45 => "a few seconds ago".into(),
        s if s < 90 => "a minute ago".into(),
        s if s < 3600 => format!("{} minutes ago", s / 60),
        s if s < 7200 => "an hour ago".into(),
        s if s < 86400 => format!("{} hours ago", s / 3600),
        s if s < 172800 => "a day ago".into(),
        s if s < 2592000 => format!("{} days ago", s / 86400),
        s if s < 5184000 => "a month ago".into(),
        s if s < 31536000 => format!("{} months ago", s / 2592000),
        s if s < 63072000 => "a year ago".into(),
        s => format!("{} years ago", s / 31536000),
    }
}
