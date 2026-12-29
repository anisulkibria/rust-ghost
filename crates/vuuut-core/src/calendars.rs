//! Tools → Calendars: the rules, the dates and the markup.
//!
//! A calendar is a set of dated entries shown on the site — term dates,
//! opening hours and holidays, a club's fixtures — as a month, a list or a
//! short "coming up". It can also show the Events app's sessions beside its
//! own entries. The Institute app's academic calendar is one of these
//! (`calendars.app = 'ims'`) rather than a table of its own.
//!
//! This module also owns what every app needs to put something in somebody
//! else's calendar: the month grid ([`month_grid`]), the iCalendar file
//! ([`ics_calendar`]) and the "Add to Google / Outlook" links. Events and
//! Booking call these rather than keeping copies.
//!
//! The queries are `vuuut_db::repos::calendars`, the public half
//! `vuuut_front::calendars`.

use crate::events::Recurrence;
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, Timelike, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;

pub use crate::sliders::esc;

/// The days a month grid shows: whole weeks from the one holding the 1st to
/// the one holding the last day. `week_start` 0 = Sunday, 1 = Monday.
pub fn month_grid(year: i32, month: u32, week_start: u32) -> Vec<NaiveDate> {
    let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else { return Vec::new() };
    let lead =
        if week_start == 0 { first.weekday().num_days_from_sunday() } else { first.weekday().num_days_from_monday() }
            as i64;
    let start = first - Duration::days(lead);
    let next =
        if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1) } else { NaiveDate::from_ymd_opt(year, month + 1, 1) }
            .unwrap_or(first);
    let days = (next - start).num_days();
    let weeks = (days + 6) / 7;
    (0..weeks * 7).map(|i| start + Duration::days(i)).collect()
}

fn ics_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace('\n', "\\n").replace('\r', "")
}

/// Fold a content line at 75 octets, as RFC 5545 asks, without splitting a
/// UTF-8 character.
fn fold(line: &str) -> String {
    let mut out = String::new();
    let mut width = 0;
    for c in line.chars() {
        let w = c.len_utf8();
        if width + w > 75 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += w;
    }
    out
}

/// One VEVENT for [`ics_calendar`].
#[derive(Debug, Clone, Default)]
pub struct IcsEvent {
    pub uid: String,
    pub start: Option<DateTime<Utc>>,
    pub end: Option<DateTime<Utc>>,
    pub all_day: bool,
    /// The event's zone, for all-day dates.
    pub tz: Option<chrono_tz::Tz>,
    pub summary: String,
    pub description: String,
    pub location: String,
    pub url: String,
    pub cancelled: bool,
    pub updated: Option<DateTime<Utc>>,
    /// A reminder this many minutes before the start.
    pub alarm_minutes: Option<i64>,
}

/// An iCalendar file with one VEVENT per occurrence. Feeds are expanded rather
/// than written as RRULEs: every calendar app reads plain events the same
/// way, and an exception or a cancellation needs nothing special.
pub fn ics_calendar(name: &str, events: &[IcsEvent]) -> String {
    let f = |d: DateTime<Utc>| d.format("%Y%m%dT%H%M%SZ").to_string();
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".into(),
        "PRODID:-//Vuuut//Calendars//EN".into(),
        "CALSCALE:GREGORIAN".into(),
        "METHOD:PUBLISH".into(),
        format!("X-WR-CALNAME:{}", ics_escape(name)),
        "X-PUBLISHED-TTL:PT1H".into(),
    ];
    for e in events {
        let (Some(start), Some(end)) = (e.start, e.end) else { continue };
        lines.push("BEGIN:VEVENT".into());
        lines.push(format!("UID:{}", e.uid));
        lines.push(format!("DTSTAMP:{}", f(e.updated.unwrap_or_else(Utc::now))));
        if e.all_day {
            let tz = e.tz.unwrap_or(chrono_tz::UTC);
            let sd = start.with_timezone(&tz).date_naive();
            let ed = end.with_timezone(&tz).date_naive().max(sd + Duration::days(1));
            lines.push(format!("DTSTART;VALUE=DATE:{}", sd.format("%Y%m%d")));
            lines.push(format!("DTEND;VALUE=DATE:{}", ed.format("%Y%m%d")));
        } else {
            lines.push(format!("DTSTART:{}", f(start)));
            lines.push(format!("DTEND:{}", f(end.max(start))));
        }
        lines.push(format!("SUMMARY:{}", ics_escape(&e.summary)));
        if !e.description.is_empty() {
            lines.push(format!("DESCRIPTION:{}", ics_escape(&e.description)));
        }
        if !e.location.is_empty() {
            lines.push(format!("LOCATION:{}", ics_escape(&e.location)));
        }
        if !e.url.is_empty() {
            lines.push(format!("URL:{}", e.url));
        }
        lines.push(format!("STATUS:{}", if e.cancelled { "CANCELLED" } else { "CONFIRMED" }));
        if let Some(m) = e.alarm_minutes.filter(|m| *m > 0) {
            lines.push("BEGIN:VALARM".into());
            lines.push(format!("TRIGGER:-PT{m}M"));
            lines.push("ACTION:DISPLAY".into());
            lines.push(format!("DESCRIPTION:{}", ics_escape(&e.summary)));
            lines.push("END:VALARM".into());
        }
        lines.push("END:VEVENT".into());
    }
    lines.push("END:VCALENDAR".into());
    lines.iter().map(|l| fold(l)).collect::<Vec<_>>().join("\r\n") + "\r\n"
}

/// "Add to Google Calendar".
pub fn google_calendar_url(
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    all_day: bool,
    tz: chrono_tz::Tz,
    summary: &str,
    details: &str,
    location: &str,
) -> String {
    let enc = crate::social_media::encode;
    let dates = if all_day {
        let sd = start.with_timezone(&tz).date_naive();
        let ed = end.with_timezone(&tz).date_naive().max(sd + Duration::days(1));
        format!("{}/{}", sd.format("%Y%m%d"), ed.format("%Y%m%d"))
    } else {
        let f = |d: DateTime<Utc>| d.format("%Y%m%dT%H%M%SZ").to_string();
        format!("{}/{}", f(start), f(end.max(start)))
    };
    format!(
        "https://calendar.google.com/calendar/render?action=TEMPLATE&text={}&dates={dates}&details={}&location={}",
        enc(summary),
        enc(details),
        enc(location)
    )
}

/// "Add to Outlook".
pub fn outlook_calendar_url(
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    all_day: bool,
    summary: &str,
    details: &str,
    location: &str,
) -> String {
    let enc = crate::social_media::encode;
    let f = |d: DateTime<Utc>| d.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    format!(
        "https://outlook.live.com/calendar/0/deeplink/compose?path=%2Fcalendar%2Faction%2Fcompose&rru=addevent&subject={}&startdt={}&enddt={}&allday={}&body={}&location={}",
        enc(summary), enc(&f(start)), enc(&f(end.max(start))), all_day, enc(details), enc(location)
    )
}

// ---------------------------------------------------------------------------
// calendars and entries
// ---------------------------------------------------------------------------

pub const TINTS: &[(&str, &str)] = &[
    ("blue", "Blue"),
    ("teal", "Teal"),
    ("green", "Green"),
    ("amber", "Amber"),
    ("purple", "Purple"),
    ("pink", "Pink"),
    ("red", "Red"),
    ("slate", "Slate"),
];

pub fn is_tint(v: &str) -> bool {
    TINTS.iter().any(|(k, _)| *k == v)
}

/// What an entry is: key, label, the tint it is drawn in.
pub const KINDS: &[(&str, &str, &str)] = &[
    ("event", "Event", "blue"),
    ("holiday", "Holiday", "green"),
    ("closure", "Closed", "slate"),
    ("term", "Term", "purple"),
    ("exam", "Exams", "red"),
    ("admission", "Admissions", "amber"),
    ("deadline", "Deadline", "pink"),
    ("meeting", "Meeting", "teal"),
    // A booking filed in the calendar from the Booking app, or a slot
    // marked taken by hand.
    ("booking", "Booked", "teal"),
    ("other", "Other", "slate"),
];

pub fn kind_label(k: &str) -> &'static str {
    KINDS.iter().find(|(key, _, _)| *key == k).map(|(_, l, _)| *l).unwrap_or("Event")
}

pub fn kind_tint(k: &str) -> &'static str {
    KINDS.iter().find(|(key, _, _)| *key == k).map(|(_, _, t)| *t).unwrap_or("blue")
}

pub const VIEWS: &[(&str, &str)] = &[("month", "Month"), ("list", "List"), ("agenda", "Coming up")];

pub fn is_view(v: &str) -> bool {
    VIEWS.iter().any(|(k, _)| *k == v)
}

pub const RECURS: &[(&str, &str)] =
    &[("none", "Does not repeat"), ("weekly", "Every week"), ("monthly", "Every month"), ("yearly", "Every year")];

fn line(s: &str, max: usize) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().chars().take(max).collect()
}

fn text(s: &str, max: usize) -> String {
    let s = s.replace("\r\n", "\n").replace('\r', "\n");
    s.chars().filter(|c| *c == '\n' || !c.is_control()).collect::<String>().trim().chars().take(max).collect()
}

/// An address an entry may link to: http(s), or a path on this site.
pub fn clean_url(v: &str) -> String {
    let v = v.trim();
    let ok = (v.starts_with("https://") || v.starts_with("http://") || (v.starts_with('/') && !v.starts_with("//")))
        && v.len() <= 500
        && !v.contains(['"', '<', '>', ' ', '\'']);
    if ok {
        v.to_string()
    } else {
        String::new()
    }
}

pub fn date(v: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(v.trim(), "%Y-%m-%d").ok()
}

pub fn clock(v: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(v.trim(), "%H:%M").ok()
}

/// `9 am`, `2:30 pm`.
pub fn clock_label(t: NaiveTime) -> String {
    crate::directory::clock_label((t.hour() * 60 + t.minute()) as u16)
}

/// A calendar as staff set it up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarInput {
    pub name: String,
    pub slug: String,
    pub description: String,
    pub tint: String,
    pub public: bool,
    pub default_view: String,
    pub week_start: i64,
    pub events: bool,
}

impl CalendarInput {
    pub fn from_form(form: &HashMap<String, String>) -> Result<CalendarInput, String> {
        let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        let name = line(get("name"), 120);
        if name.is_empty() {
            return Err("Give the calendar a name.".into());
        }
        let slug = crate::directory::slugify(if get("slug").trim().is_empty() { &name } else { get("slug") });
        let slug: String = slug.chars().take(80).collect::<String>().trim_matches('-').to_string();
        Ok(CalendarInput {
            slug: if slug.is_empty() { "calendar".into() } else { slug },
            name,
            description: line(get("description"), 500),
            tint: if is_tint(get("tint")) { get("tint").into() } else { "blue".into() },
            public: matches!(get("public"), "1" | "on" | "true"),
            default_view: if is_view(get("default_view")) { get("default_view").into() } else { "month".into() },
            week_start: if get("week_start") == "0" { 0 } else { 1 },
            events: matches!(get("events"), "1" | "on" | "true"),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recur {
    None,
    Weekly,
    Monthly,
    Yearly,
}

impl Recur {
    pub fn from_key(k: &str) -> Recur {
        match k {
            "weekly" => Recur::Weekly,
            "monthly" => Recur::Monthly,
            "yearly" => Recur::Yearly,
            _ => Recur::None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Recur::None => "none",
            Recur::Weekly => "weekly",
            Recur::Monthly => "monthly",
            Recur::Yearly => "yearly",
        }
    }
}

/// An entry as staff write it, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryInput {
    pub title: String,
    pub kind: String,
    pub starts_on: String,
    pub ends_on: String,
    pub start_time: String,
    pub end_time: String,
    pub location: String,
    pub url: String,
    pub summary: String,
    pub recur: String,
    pub recur_until: String,
    /// The full repeat rule, as the Events app stores it (JSON); empty for
    /// a one-off.
    pub recurrence: String,
    /// Days a repeat skips, JSON `["2027-01-05", …]`; empty for none.
    pub exdates: String,
    /// The zone its times are in; empty for the site's.
    pub timezone: String,
}

impl EntryInput {
    pub fn from_form(form: &HashMap<String, String>) -> Result<EntryInput, String> {
        let pairs: Vec<(String, String)> = form.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        EntryInput::from_pairs(&pairs)
    }

    /// The same "When" fields as an event (`start_date`, `start_time`,
    /// `end_date`, `end_time`, `all_day`, `timezone`, `repeat` …, `exdates`).
    /// The older names (`starts_on`, `ends_on`, `recur`, `recur_until`) are
    /// still read, so demo content written for them keeps loading.
    pub fn from_pairs(pairs: &[(String, String)]) -> Result<EntryInput, String> {
        let get = |k: &str| pairs.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str()).unwrap_or("");
        let all = |k: &str| pairs.iter().filter(|(n, _)| n == k).map(|(_, v)| v.as_str()).collect::<Vec<_>>();
        let either = |a: &str, b: &str| if get(a).trim().is_empty() { get(b) } else { get(a) };
        let title = line(get("title"), 200);
        if title.is_empty() {
            return Err("Give the entry a title.".into());
        }
        let Some(start) = date(either("start_date", "starts_on")) else {
            return Err("Choose the day it starts.".into());
        };
        let end = match either("end_date", "ends_on").trim() {
            "" => None,
            v => match date(v) {
                Some(d) if d < start => return Err("It can't end before it starts.".into()),
                Some(d) if d == start => None,
                Some(d) if (d - start).num_days() > 366 => return Err("An entry can last a year at most.".into()),
                Some(d) => Some(d),
                None => return Err("That end date isn't a date.".into()),
            },
        };
        let all_day = matches!(get("all_day"), "1" | "on" | "true") || get("start_time").trim().is_empty();
        let (st, et) = if all_day {
            (String::new(), String::new())
        } else {
            let Some(s) = clock(get("start_time")) else {
                return Err("Enter the start time as hours and minutes.".into());
            };
            let e = match get("end_time").trim() {
                "" => None,
                v => match clock(v) {
                    Some(e) if end.is_none() && e <= s => return Err("It can't end before it starts.".into()),
                    Some(e) => Some(e),
                    None => return Err("Enter the end time as hours and minutes.".into()),
                },
            };
            (s.format("%H:%M").to_string(), e.map(|e| e.format("%H:%M").to_string()).unwrap_or_default())
        };
        let rule = if pairs.iter().any(|(k, _)| k == "repeat") {
            let r = Recurrence {
                freq: get("repeat").to_string(),
                interval: get("repeat_interval").trim().parse().unwrap_or(1),
                days: all("repeat_days").iter().filter_map(|d| d.trim().parse::<u8>().ok()).collect(),
                until: if get("repeat_end") == "until" { date(get("repeat_until")) } else { None },
                count: if get("repeat_end") == "count" { get("repeat_count").trim().parse().unwrap_or(0) } else { 0 },
            }
            .normalized();
            if r.is_some() && get("repeat_end") == "until" && r.as_ref().is_some_and(|r| r.until.is_none()) {
                return Err("Choose the day the repeats end, or let it repeat with no end.".into());
            }
            r
        } else {
            let until = match get("recur_until").trim() {
                "" => None,
                v => Some(date(v).ok_or("Repeat until a day after it starts.")?),
            };
            match Recur::from_key(get("recur")) {
                Recur::None => None,
                r => Recurrence { freq: r.key().into(), interval: 1, days: Vec::new(), until, count: 0 }.normalized(),
            }
        };
        if rule.as_ref().and_then(|r| r.until).is_some_and(|u| u < start) {
            return Err("Repeat until a day after it starts.".into());
        }
        // The plain key older readers understand; the rule is the authority.
        let recur = match &rule {
            Some(r) => Recur::from_key(&r.freq),
            None => Recur::None,
        };
        let until = rule.as_ref().and_then(|r| r.until).map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default();
        let mut skips: Vec<NaiveDate> = if rule.is_some() {
            get("exdates").split(|c: char| c == ',' || c.is_whitespace()).filter_map(date).collect()
        } else {
            Vec::new()
        };
        skips.sort_unstable();
        skips.dedup();
        skips.truncate(crate::events::MAX_OCCURRENCES);
        let tz_name = get("timezone").trim();
        let timezone = if !tz_name.is_empty() && tz_name.parse::<chrono_tz::Tz>().is_ok() {
            tz_name.to_string()
        } else {
            String::new()
        };
        Ok(EntryInput {
            title,
            kind: if KINDS.iter().any(|(k, _, _)| *k == get("kind")) { get("kind").into() } else { "event".into() },
            starts_on: start.format("%Y-%m-%d").to_string(),
            ends_on: end.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default(),
            start_time: st,
            end_time: et,
            location: line(get("location"), 300),
            url: clean_url(get("url")),
            summary: text(get("summary"), 2000),
            recur: recur.key().into(),
            recur_until: until,
            recurrence: rule.map(|r| r.to_json()).unwrap_or_default(),
            exdates: crate::events::exdates_to_json(&skips),
            timezone,
        })
    }
}

/// A stored entry, parsed.
#[derive(Debug, Clone)]
pub struct Entry {
    pub id: String,
    pub calendar_id: String,
    pub title: String,
    pub kind: String,
    pub starts_on: NaiveDate,
    pub ends_on: Option<NaiveDate>,
    pub start_time: Option<NaiveTime>,
    pub end_time: Option<NaiveTime>,
    pub location: String,
    pub url: String,
    pub summary: String,
    pub recur: Recur,
    pub recur_until: Option<NaiveDate>,
    /// The full rule; when absent, `recur` / `recur_until` (older rows).
    pub rule: Option<Recurrence>,
    pub exdates: Vec<NaiveDate>,
    /// Empty: the site's zone.
    pub timezone: String,
}

impl Entry {
    /// How it repeats, or `None` for a one-off.
    pub fn rule(&self) -> Option<Recurrence> {
        self.rule.clone().or_else(|| match self.recur {
            Recur::None => None,
            r => Recurrence { freq: r.key().into(), interval: 1, days: Vec::new(), until: self.recur_until, count: 0 }
                .normalized(),
        })
    }

    /// "Every 2 weeks on Mon, Wed, until 30 Jun 2027", or empty.
    pub fn repeat_label(&self) -> String {
        self.rule().map(|r| r.describe(self.starts_on)).unwrap_or_default()
    }

    pub fn days(&self) -> i64 {
        self.ends_on.map(|e| (e - self.starts_on).num_days()).unwrap_or(0).max(0)
    }

    /// The first day of every occurrence that touches `from..=to`. The
    /// same rules as an event's sessions (every N days / weeks on chosen
    /// days / months / the nth weekday / years, until a day or N times,
    /// skipping some days), on dates, with no horizon: a holiday set to
    /// repeat every year in 2020 still shows in 2040.
    pub fn occurrences(&self, from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
        use crate::events::{add_months, nth_weekday, Freq};
        let span = Duration::days(self.days());
        let d0 = self.starts_on;
        let Some(rec) = self.rule() else {
            return if d0 <= to && d0 + span >= from { vec![d0] } else { Vec::new() };
        };
        let n = rec.interval.max(1) as i64;
        let last = rec.until.map(|u| u.min(to)).unwrap_or(to);
        let mut out = Vec::new();
        let mut seen: u32 = 0;
        let mut take = |d: NaiveDate| -> bool {
            if d > last || seen >= 20_000 {
                return false;
            }
            if d < d0 {
                return true;
            }
            seen += 1;
            if rec.count > 0 && seen > rec.count {
                return false;
            }
            if d + span >= from && !self.exdates.contains(&d) {
                out.push(d);
            }
            true
        };
        let month1 = d0.with_day(1).unwrap_or(d0);
        match rec.freq() {
            Freq::Once => {
                take(d0);
            }
            Freq::Daily => {
                let mut d = d0;
                while take(d) {
                    d += Duration::days(n);
                }
            }
            Freq::Weekly => {
                let days: Vec<u8> = if rec.days.is_empty() {
                    vec![d0.weekday().num_days_from_monday() as u8]
                } else {
                    rec.days.clone()
                };
                let mut monday = d0 - Duration::days(d0.weekday().num_days_from_monday() as i64);
                'weeks: while monday <= last {
                    for wd in &days {
                        if !take(monday + Duration::days(*wd as i64)) {
                            break 'weeks;
                        }
                    }
                    monday += Duration::weeks(n);
                }
            }
            Freq::Monthly | Freq::MonthlyNth => {
                let nth = (d0.day() - 1) / 7 + 1;
                let mut k = 0;
                loop {
                    let Some(m) = add_months(month1, k) else { break };
                    if m > last {
                        break;
                    }
                    // The 31st in a 30-day month: that month is skipped.
                    let d = if rec.freq() == Freq::Monthly {
                        add_months(d0, k)
                    } else {
                        nth_weekday(m.year(), m.month(), d0.weekday(), nth)
                    };
                    if let Some(d) = d {
                        if !take(d) {
                            break;
                        }
                    }
                    k += n;
                }
            }
            Freq::Yearly => {
                let mut k = 0;
                loop {
                    let Some(m) = add_months(month1, 12 * k) else { break };
                    if m > last {
                        break;
                    }
                    if let Some(d) = add_months(d0, 12 * k) {
                        if !take(d) {
                            break;
                        }
                    }
                    k += n;
                }
            }
        }
        out
    }
}

/// One occurrence, ready to draw: an entry's, or an Events app session's.
#[derive(Debug, Clone, Default)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub tint: String,
    pub start: NaiveDate,
    /// The last day, inclusive.
    pub end: NaiveDate,
    /// `7 pm – 9 pm`, or empty for all day.
    pub time: String,
    pub location: String,
    pub url: String,
    pub summary: String,
    pub calendar: String,
    pub calendar_slug: String,
    /// From the Events app rather than an entry of this calendar.
    pub session: bool,
}

impl Item {
    pub fn from_entry(e: &Entry, start: NaiveDate, calendar: &str, calendar_slug: &str) -> Item {
        Item::from_entry_in(e, start, calendar, calendar_slug, "")
    }

    /// As [`Item::from_entry`], with a timed entry written in another zone
    /// moved to `site_zone`'s clock (and day).
    pub fn from_entry_in(e: &Entry, start: NaiveDate, calendar: &str, calendar_slug: &str, site_zone: &str) -> Item {
        let own: Option<chrono_tz::Tz> = e.timezone.parse().ok();
        let site: chrono_tz::Tz = site_zone.trim().trim_matches('"').parse().unwrap_or(chrono_tz::UTC);
        if let (Some(z), Some(st)) = (own, e.start_time) {
            if z != site {
                let move_to = |d: NaiveDate, t: NaiveTime| {
                    crate::events::local_to_utc(z, d.and_time(t)).with_timezone(&site).naive_local()
                };
                let s = move_to(start, st);
                let en = e.end_time.map(|et| move_to(start + Duration::days(e.days()), et));
                let mut moved = e.clone();
                moved.timezone = String::new();
                moved.start_time = Some(s.time());
                moved.end_time = en.map(|x| x.time());
                moved.ends_on = en.map(|x| x.date()).filter(|d| *d > s.date());
                moved.starts_on = s.date();
                return Item::from_entry_in(&moved, s.date(), calendar, calendar_slug, "");
            }
        }
        let time = match (e.start_time, e.end_time) {
            (Some(s), Some(t)) => format!("{} – {}", clock_label(s), clock_label(t)),
            (Some(s), None) => clock_label(s),
            _ => String::new(),
        };
        Item {
            id: e.id.clone(),
            title: e.title.clone(),
            kind: e.kind.clone(),
            tint: kind_tint(&e.kind).to_string(),
            start,
            end: start + Duration::days(e.days()),
            time,
            location: e.location.clone(),
            url: e.url.clone(),
            summary: e.summary.clone(),
            calendar: calendar.to_string(),
            calendar_slug: calendar_slug.to_string(),
            session: false,
        }
    }

    pub fn on(&self, d: NaiveDate) -> bool {
        self.start <= d && d <= self.end
    }
}

/// `Mon 5 Jan 2027`, `5 – 9 Jan 2027`, `29 Dec 2026 – 2 Jan 2027`.
pub fn range_label(start: NaiveDate, end: NaiveDate) -> String {
    if end <= start {
        return start.format("%a %-d %b %Y").to_string();
    }
    if start.year() != end.year() {
        return format!("{} – {}", start.format("%-d %b %Y"), end.format("%-d %b %Y"));
    }
    if start.month() != end.month() {
        return format!("{} – {}", start.format("%-d %b"), end.format("%-d %b %Y"));
    }
    format!("{} – {}", start.format("%-d"), end.format("%-d %b %Y"))
}

/// One occurrence for themes (`{{#get "calendar_entries"}}`, and the
/// Institute's `ims_calendar`).
pub fn item_json(i: &Item, calendar_url: &str) -> Value {
    json!({
        "id": i.id,
        "title": i.title,
        "kind": i.kind,
        "kind_label": kind_label(&i.kind),
        "tint": i.tint,
        "date": i.start.format("%Y-%m-%d").to_string(),
        "end_date": i.end.format("%Y-%m-%d").to_string(),
        "starts_on": i.start.format("%Y-%m-%d").to_string(),
        "ends_on": if i.end > i.start { i.end.format("%Y-%m-%d").to_string() } else { String::new() },
        "day": i.start.format("%d").to_string(),
        "month": i.start.format("%b").to_string(),
        "month_long": i.start.format("%B").to_string(),
        "weekday": i.start.format("%a").to_string(),
        "year": i.start.year(),
        "when": range_label(i.start, i.end),
        "time": i.time,
        "all_day": i.time.is_empty(),
        "multi_day": i.end > i.start,
        "location": i.location,
        "url": if i.url.is_empty() { Value::Null } else { json!(i.url) },
        "summary": i.summary,
        "calendar": { "name": i.calendar, "slug": i.calendar_slug, "url": calendar_url },
    })
}

// ---------------------------------------------------------------------------
// the placeholder
// ---------------------------------------------------------------------------

/// Whether a reference to a calendar is well formed. A calendar has an address
/// of its own, so its handle can be in any script.
pub fn is_handle(v: &str) -> bool {
    (1..=80).contains(&v.chars().count()) && v == crate::directory::slugify(v)
}

/// `view` is `default` (the calendar's own) or one of [`VIEWS`].
pub fn placeholder(handle: &str, view: &str) -> Option<String> {
    let view = if is_view(view) { view } else { "default" };
    is_handle(handle)
        .then(|| format!(r#"<div class="kg-card kg-calendar-card" data-calendar="{handle}" data-view="{view}"></div>"#))
}

pub const PLACEHOLDER_PATTERN: &str = r#"<div class="kg-card kg-calendar-card" data-calendar="([\p{L}\p{M}\p{N}-]{1,80})" data-view="([a-z]{1,8})"></div>"#;

// ---------------------------------------------------------------------------
// markup
// ---------------------------------------------------------------------------

/// What [`render`] needs to know about the calendar and the page.
pub struct RenderOpts<'a> {
    pub dom_id: &'a str,
    pub name: &'a str,
    pub slug: &'a str,
    pub tint: &'a str,
    pub view: &'a str,
    pub week_start: u32,
    /// The month shown (the 1st), for the month view.
    pub month: NaiveDate,
    pub today: NaiveDate,
    /// The calendar's own page, to which the month arrows and view tabs link
    /// (a script swaps the block in place instead).
    pub page_url: &'a str,
    /// The address of the subscription feed, or empty for none.
    pub feed_url: &'a str,
    /// Draw the calendar's name above it.
    pub title: bool,
}

fn month_q(m: NaiveDate) -> String {
    m.format("%Y-%m").to_string()
}

fn chip(i: &Item) -> String {
    let inner = format!(
        r#"<i class="vcl-dot" aria-hidden="true"></i><span class="vcl-t">{time}{title}</span>"#,
        time = if i.time.is_empty() {
            String::new()
        } else {
            format!(
                "<small>{}</small> ",
                esc(i.time.split(' ').take(2).collect::<Vec<_>>().join(" ").trim_end_matches(" –"))
            )
        },
        title = esc(&i.title),
    );
    let tip = format!(
        "{}{}{}",
        i.title,
        if i.time.is_empty() { String::new() } else { format!(" · {}", i.time) },
        if i.location.is_empty() { String::new() } else { format!(" · {}", i.location) }
    );
    if i.url.is_empty() {
        format!(r#"<span class="vcl-chip tint-{t}" title="{tip}">{inner}</span>"#, t = esc(&i.tint), tip = esc(&tip))
    } else {
        format!(
            r#"<a class="vcl-chip tint-{t}" href="{u}" title="{tip}">{inner}</a>"#,
            t = esc(&i.tint),
            u = esc(&i.url),
            tip = esc(&tip)
        )
    }
}

fn month_view(o: &RenderOpts<'_>, items: &[Item]) -> String {
    let days = month_grid(o.month.year(), o.month.month(), o.week_start);
    let names: Vec<&str> = if o.week_start == 0 {
        vec!["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
    } else {
        vec!["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    };
    let head: String = names.iter().map(|n| format!(r#"<span role="columnheader">{n}</span>"#)).collect();
    let cells: String = days
        .chunks(7)
        .map(|week| {
            let row: String = week
                .iter()
                .map(|d| {
                    let on: Vec<&Item> = items.iter().filter(|i| i.on(*d)).collect();
                    let shown: String = on.iter().take(3).map(|i| chip(i)).collect();
                    let more = if on.len() > 3 { format!(r#"<span class="vcl-more">+{} more</span>"#, on.len() - 3) } else { String::new() };
                    format!(
                        r#"<div role="gridcell" class="vcl-day{out}{today}{busy}"><span class="vcl-n" aria-label="{label}">{n}</span>{shown}{more}</div>"#,
                        out = if d.month() != o.month.month() { " is-out" } else { "" },
                        today = if *d == o.today { " is-today" } else { "" },
                        busy = if on.is_empty() { "" } else { " is-busy" },
                        label = d.format("%A %-d %B"),
                        n = d.day(),
                    )
                })
                .collect();
            format!(r#"<div role="row" class="vcl-week">{row}</div>"#)
        })
        .collect();
    // The month's entries as a list too: what a phone shows, and what a
    // screen reader reads.
    let in_month: Vec<&Item> = items.iter().filter(|i| i.end >= o.month && i.start <= last_of_month(o.month)).collect();
    format!(
        r#"<div class="vcl-grid" role="grid" aria-label="{label}"><div role="row" class="vcl-week vcl-head">{head}</div>{cells}</div>{list}"#,
        label = esc(&o.month.format("%B %Y").to_string()),
        list = list_rows(&in_month, "vcl-month-list", "Nothing on this month."),
    )
}

fn last_of_month(m: NaiveDate) -> NaiveDate {
    m.checked_add_months(chrono::Months::new(1)).map(|n| n - Duration::days(1)).unwrap_or(m)
}

fn list_rows(items: &[&Item], class: &str, empty: &str) -> String {
    if items.is_empty() {
        return format!(r#"<p class="vcl-empty {class}">{}</p>"#, esc(empty));
    }
    let rows: String = items
        .iter()
        .map(|i| {
            let title = if i.url.is_empty() { esc(&i.title) } else { format!(r#"<a href="{}">{}</a>"#, esc(&i.url), esc(&i.title)) };
            let meta: Vec<String> = [
                if i.time.is_empty() { if i.end > i.start { range_label(i.start, i.end) } else { Default::default() } } else { i.time.clone() },
                i.location.clone(),
            ]
            .into_iter()
            .filter(|s| !s.is_empty())
            .map(|s| esc(&s))
            .collect();
            format!(
                r#"<li class="vcl-row tint-{tint}"><time class="vcl-date" datetime="{iso}"><b>{d}</b><span>{m}</span></time><div><span class="vcl-kind">{kind}</span><h4>{title}</h4>{meta}{summary}</div></li>"#,
                tint = esc(&i.tint),
                iso = i.start.format("%Y-%m-%d"),
                d = i.start.day(),
                m = i.start.format("%b"),
                kind = esc(kind_label(&i.kind)),
                meta = if meta.is_empty() { String::new() } else { format!(r#"<p class="vcl-meta">{}</p>"#, meta.join(" · ")) },
                summary = if i.summary.is_empty() { String::new() } else { format!(r#"<p class="vcl-sum">{}</p>"#, esc(&i.summary)) },
            )
        })
        .collect();
    format!(r#"<ol class="vcl-list {class}">{rows}</ol>"#)
}

fn grouped_list(items: &[Item], empty: &str) -> String {
    if items.is_empty() {
        return format!(r#"<p class="vcl-empty">{}</p>"#, esc(empty));
    }
    let mut out = String::new();
    let mut current: Option<(i32, u32)> = None;
    let mut bucket: Vec<&Item> = Vec::new();
    let flush = |out: &mut String, key: Option<(i32, u32)>, bucket: &mut Vec<&Item>| {
        if let Some((y, m)) = key {
            let label = NaiveDate::from_ymd_opt(y, m, 1).map(|d| d.format("%B %Y").to_string()).unwrap_or_default();
            out.push_str(&format!(
                r#"<section class="vcl-group"><h3>{}</h3>{}</section>"#,
                esc(&label),
                list_rows(bucket, "", "")
            ));
        }
        bucket.clear();
    };
    for i in items {
        let key = (i.start.year(), i.start.month());
        if current != Some(key) {
            flush(&mut out, current, &mut bucket);
            current = Some(key);
        }
        bucket.push(i);
    }
    flush(&mut out, current, &mut bucket);
    out
}

/// A calendar block: its bar (name, arrows, views, subscribe) and the view.
/// `items` holds the occurrences the view needs: the month's for `month`,
/// what lies ahead for `list` and `agenda`.
pub fn render(o: &RenderOpts<'_>, items: &[Item]) -> String {
    let view = if is_view(o.view) { o.view } else { "month" };
    let href = |view: &str, month: NaiveDate| format!("{}?view={view}&month={}", o.page_url, month_q(month));
    let prev = o.month.checked_sub_months(chrono::Months::new(1)).unwrap_or(o.month);
    let next = o.month.checked_add_months(chrono::Months::new(1)).unwrap_or(o.month);
    let tabs: String = VIEWS
        .iter()
        .filter(|(k, _)| *k != "agenda")
        .map(|(k, l)| {
            format!(
                r#"<a class="vcl-tab{on}" href="{h}" data-vcl-go="{k}:{m}"{cur}>{l}</a>"#,
                on = if *k == view { " on" } else { "" },
                h = esc(&href(k, o.month)),
                m = month_q(o.month),
                cur = if *k == view { r#" aria-current="true""# } else { "" }
            )
        })
        .collect();
    let nav = if view == "month" {
        format!(
            r#"<div class="vcl-nav"><a class="vcl-arrow" href="{p}" data-vcl-go="month:{pm}" aria-label="Previous month">‹</a><h3 class="vcl-label">{label}</h3><a class="vcl-arrow" href="{n}" data-vcl-go="month:{nm}" aria-label="Next month">›</a>{today}</div>"#,
            p = esc(&href("month", prev)),
            n = esc(&href("month", next)),
            pm = month_q(prev),
            nm = month_q(next),
            label = esc(&o.month.format("%B %Y").to_string()),
            today = if o.month.year() == o.today.year() && o.month.month() == o.today.month() {
                String::new()
            } else {
                let t = o.today.with_day(1).unwrap_or(o.today);
                format!(
                    r#"<a class="vcl-today" href="{}" data-vcl-go="month:{}">Today</a>"#,
                    esc(&href("month", t)),
                    month_q(t)
                )
            },
        )
    } else {
        String::new()
    };
    let subscribe = if o.feed_url.is_empty() {
        String::new()
    } else {
        let webcal = o.feed_url.replacen("https://", "webcal://", 1).replacen("http://", "webcal://", 1);
        format!(
            r#"<details class="vcl-sub"><summary>Subscribe</summary><div class="vcl-sub-menu"><a href="https://calendar.google.com/calendar/r?cid={g}" target="_blank" rel="noopener">Google Calendar</a><a href="{w}">Apple Calendar</a><a href="https://outlook.live.com/calendar/0/addfromweb?url={g}&amp;name={n}" target="_blank" rel="noopener">Outlook</a><a href="{f}" download>Download .ics</a></div></details>"#,
            g = crate::social_media::encode(&webcal),
            w = esc(&webcal),
            n = crate::social_media::encode(o.name),
            f = esc(o.feed_url),
        )
    };
    let body = match view {
        "month" => month_view(o, items),
        "agenda" => {
            let refs: Vec<&Item> = items.iter().collect();
            list_rows(&refs, "vcl-agenda", "Nothing coming up.")
        }
        _ => grouped_list(items, "Nothing coming up."),
    };
    let bar = if view == "agenda" && !o.title {
        String::new()
    } else {
        format!(
            r#"<div class="vcl-bar">{title}{nav}<div class="vcl-tools">{tabs}{subscribe}</div></div>"#,
            title = if o.title {
                format!(r#"<h2 class="vcl-name"><i class="vcl-dot tint-{}"></i>{}</h2>"#, esc(o.tint), esc(o.name))
            } else {
                String::new()
            },
            tabs = if view == "agenda" {
                String::new()
            } else {
                format!(r#"<nav class="vcl-tabs" aria-label="View">{tabs}</nav>"#)
            },
        )
    };
    format!(
        r#"<section class="kg-card vcl vcl-{view}" id="{id}" data-vcl="{slug}" data-vcl-view="{view}">{bar}{body}</section>"#,
        id = esc(o.dom_id),
        slug = esc(o.slug),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn utc(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, h, min, 0).unwrap()
    }

    fn day(s: &str) -> NaiveDate {
        date(s).unwrap()
    }

    fn form(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn calendar_files_escape_fold_and_mark_all_day_dates() {
        let long =
            "A very long title, with commas; and semicolons — that goes on well past the seventy-five octet line limit";
        let ics = ics_calendar(
            "Workshops",
            &[
                IcsEvent {
                    uid: "a@x".into(),
                    start: Some(utc(2027, 1, 5, 18, 0)),
                    end: Some(utc(2027, 1, 5, 20, 0)),
                    summary: long.into(),
                    description: "x\ny".into(),
                    url: "https://e.x/".into(),
                    ..Default::default()
                },
                IcsEvent {
                    uid: "b@x".into(),
                    start: Some(utc(2027, 2, 1, 0, 0)),
                    end: Some(utc(2027, 2, 3, 0, 0)),
                    all_day: true,
                    summary: "Fair".into(),
                    cancelled: true,
                    ..Default::default()
                },
            ],
        );
        assert!(ics.contains("X-WR-CALNAME:Workshops"));
        assert!(ics.contains("DESCRIPTION:x\\ny"));
        assert!(ics.contains("DTSTART;VALUE=DATE:20270201") && ics.contains("DTEND;VALUE=DATE:20270203"));
        assert!(ics.contains("STATUS:CANCELLED"));
        assert!(ics.lines().all(|l| l.trim_end_matches('\r').len() <= 75));
        assert_eq!(ics.matches("BEGIN:VEVENT").count(), 2);
    }

    #[test]
    fn month_grids_are_whole_weeks() {
        let g = month_grid(2027, 2, 1); // Feb 2027 starts on a Monday
        assert_eq!(g.len(), 28);
        assert_eq!(g[0], NaiveDate::from_ymd_opt(2027, 2, 1).unwrap());
        let g = month_grid(2027, 2, 0);
        assert_eq!(g[0], NaiveDate::from_ymd_opt(2027, 1, 31).unwrap());
        assert_eq!(g.len() % 7, 0);
    }

    #[test]
    fn a_reminder_goes_in_when_asked() {
        let ics = ics_calendar(
            "Booking",
            &[IcsEvent {
                uid: "a@x".into(),
                start: Some(utc(2027, 1, 5, 9, 0)),
                end: Some(utc(2027, 1, 5, 10, 0)),
                summary: "Visit".into(),
                alarm_minutes: Some(60),
                ..Default::default()
            }],
        );
        assert!(ics.contains("TRIGGER:-PT60M") && ics.contains("END:VALARM"));
    }

    #[test]
    fn entries_are_checked() {
        let ok = EntryInput::from_form(&form(&[
            ("title", " Sports day "),
            ("starts_on", "2027-03-04"),
            ("start_time", "09:00"),
            ("end_time", "15:30"),
            ("kind", "zzz"),
            ("url", "javascript:x"),
        ]))
        .unwrap();
        assert_eq!(
            (ok.title.as_str(), ok.kind.as_str(), ok.start_time.as_str(), ok.url.as_str()),
            ("Sports day", "event", "09:00", "")
        );
        let all_day = EntryInput::from_form(&form(&[
            ("title", "Half term"),
            ("starts_on", "2027-02-15"),
            ("ends_on", "2027-02-19"),
            ("start_time", "09:00"),
            ("all_day", "1"),
        ]))
        .unwrap();
        assert_eq!((all_day.start_time.as_str(), all_day.ends_on.as_str()), ("", "2027-02-19"));
        assert!(EntryInput::from_form(&form(&[
            ("title", "x"),
            ("starts_on", "2027-02-15"),
            ("ends_on", "2027-02-14")
        ]))
        .is_err());
        assert!(EntryInput::from_form(&form(&[
            ("title", "x"),
            ("starts_on", "2027-02-15"),
            ("start_time", "10:00"),
            ("end_time", "09:00")
        ]))
        .is_err());
        assert!(EntryInput::from_form(&form(&[("title", "x"), ("starts_on", "nope")])).is_err());
        let same =
            EntryInput::from_form(&form(&[("title", "x"), ("starts_on", "2027-02-15"), ("ends_on", "2027-02-15")]))
                .unwrap();
        assert_eq!(same.ends_on, "");
    }

    fn entry(start: &str, end: Option<&str>, recur: Recur, until: Option<&str>) -> Entry {
        Entry {
            id: "e".into(),
            calendar_id: "c".into(),
            title: "T".into(),
            kind: "event".into(),
            starts_on: day(start),
            ends_on: end.map(day),
            start_time: None,
            end_time: None,
            location: String::new(),
            url: String::new(),
            summary: String::new(),
            recur,
            recur_until: until.map(day),
            rule: None,
            exdates: Vec::new(),
            timezone: String::new(),
        }
    }

    #[test]
    fn repeats_expand_inside_the_window() {
        let w = entry("2027-01-04", None, Recur::Weekly, Some("2027-01-25"));
        assert_eq!(w.occurrences(day("2027-01-01"), day("2027-12-31")).len(), 4);
        let m = entry("2027-01-31", None, Recur::Monthly, None);
        let got = m.occurrences(day("2027-01-01"), day("2027-06-30"));
        assert_eq!(got, vec![day("2027-01-31"), day("2027-03-31"), day("2027-05-31")]);
        let y = entry("2020-12-25", None, Recur::Yearly, None);
        assert_eq!(y.occurrences(day("2027-01-01"), day("2027-12-31")), vec![day("2027-12-25")]);
        // a multi-day entry that began before the window still shows
        let span = entry("2026-12-30", Some("2027-01-02"), Recur::None, None);
        assert_eq!(span.occurrences(day("2027-01-01"), day("2027-01-31")).len(), 1);
    }

    #[test]
    fn dates_repeat_like_events() {
        let p = |v: &[(&str, &str)]| v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
        // Every 2 weeks on Mon and Wed, 5 times, skipping one day.
        let i = EntryInput::from_pairs(&p(&[
            ("title", "Clinic"),
            ("start_date", "2027-01-04"),
            ("start_time", "09:00"),
            ("end_time", "12:00"),
            ("repeat", "weekly"),
            ("repeat_interval", "2"),
            ("repeat_days", "0"),
            ("repeat_days", "2"),
            ("repeat_end", "count"),
            ("repeat_count", "5"),
            ("exdates", "2027-01-18"),
        ]))
        .unwrap();
        let mut e = entry("2027-01-04", None, Recur::None, None);
        e.rule = Recurrence::from_json(&i.recurrence);
        e.exdates = crate::events::exdates_from_json(&i.exdates);
        assert_eq!(
            e.occurrences(day("2027-01-01"), day("2027-12-31")),
            vec![day("2027-01-04"), day("2027-01-06"), day("2027-01-20"), day("2027-02-01")]
        );
        assert_eq!(e.repeat_label(), "Every 2 weeks on Mon, Wed, 5 times");
        // Old rows and old forms still mean what they meant.
        let old = EntryInput::from_form(&form(&[
            ("title", "x"),
            ("starts_on", "2027-01-04"),
            ("recur", "weekly"),
            ("recur_until", "2027-01-25"),
        ]))
        .unwrap();
        assert!(old.recurrence.contains("weekly") && old.recur == "weekly" && old.recur_until == "2027-01-25");
        assert!(EntryInput::from_pairs(&p(&[
            ("title", "x"),
            ("start_date", "2027-01-04"),
            ("repeat", "weekly"),
            ("repeat_end", "until")
        ]))
        .is_err());
    }

    #[test]
    fn a_time_in_another_zone_shows_on_the_sites_clock() {
        let mut e = entry("2027-01-05", None, Recur::None, None);
        e.start_time = clock("23:00");
        e.timezone = "Asia/Dhaka".into();
        let i = Item::from_entry_in(&e, e.starts_on, "C", "c", "Europe/London");
        assert_eq!((i.start, i.time.as_str()), (day("2027-01-05"), "5 pm"));
        e.timezone = "America/New_York".into();
        let i = Item::from_entry_in(&e, e.starts_on, "C", "c", "Europe/London");
        assert_eq!(i.start, day("2027-01-06"));
    }

    #[test]
    fn labels_and_the_placeholder() {
        assert_eq!(range_label(day("2027-01-05"), day("2027-01-09")), "5 – 9 Jan 2027");
        assert_eq!(range_label(day("2026-12-30"), day("2027-01-02")), "30 Dec 2026 – 2 Jan 2027");
        assert_eq!(range_label(day("2027-01-05"), day("2027-01-05")), "Tue 5 Jan 2027");
        assert!(placeholder("term-dates", "list").unwrap().contains(r#"data-view="list""#));
        assert!(placeholder("term-dates", "weird").unwrap().contains(r#"data-view="default""#));
        assert!(placeholder("Bad Handle", "list").is_none());
    }

    #[test]
    fn the_month_view_escapes_and_marks_today() {
        let mut e = entry("2027-01-05", None, Recur::None, None);
        e.title = "<script>".into();
        let items = vec![Item::from_entry(&e, e.starts_on, "Cal", "cal")];
        let o = RenderOpts {
            dom_id: "c1",
            name: "Cal",
            slug: "cal",
            tint: "blue",
            view: "month",
            week_start: 1,
            month: day("2027-01-01"),
            today: day("2027-01-05"),
            page_url: "/calendars/cal/",
            feed_url: "https://x.test/calendars/cal.ics",
            title: true,
        };
        let html = render(&o, &items);
        assert!(!html.contains("<script>") && html.contains("&lt;script&gt;"));
        assert!(html.contains("is-today") && html.contains("webcal://x.test/calendars/cal.ics"));
        assert!(html.contains("month=2026-12") && html.contains("month=2027-02"));
    }
}
