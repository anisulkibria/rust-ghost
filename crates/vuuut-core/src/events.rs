//! Event Management & Calendars: the rules.
//!
//! What the popular event tools share — The Events Calendar, Eventbrite,
//! Luma, Meetup, Modern Events Calendar, Sugar Calendar — in one tool:
//! calendars to file events in, venues, one-off and repeating events, free
//! RSVPs or ticket types with a price and a stock, a waitlist when an event
//! is full, approval, custom questions, check-in at the door, and calendar
//! feeds (`.ics`) people subscribe to.
//!
//! Pure: no database, no HTTP. This module is the trust boundary for the
//! tool — everything an editor or a visitor types is rebuilt here by
//! [`EventInput`], [`TicketRow`] or [`RegistrationInput`], bounded and
//! cleaned, before anything is stored. The heart is [`occurrences`], which
//! expands a [`Recurrence`] in the event's own time zone, so a 7 pm weekly
//! meetup stays at 7 pm across a daylight-saving change.

use crate::directory::{clean, clean_text, is_email, safe_image, safe_url, slugify};
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike, Utc};
use std::collections::HashMap;

/// Re-exported so crates without their own `chrono-tz` can name a zone.
pub use chrono_tz::Tz;

// ---------------------------------------------------------------------------
// vocabulary
// ---------------------------------------------------------------------------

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

keyed!(Status {
    Draft => "draft", "Draft";
    Published => "published", "Published";
    Postponed => "postponed", "Postponed";
    Cancelled => "cancelled", "Cancelled";
} default Draft);

keyed!(Visibility {
    Public => "public", "Public — listed on the events page";
    Unlisted => "unlisted", "Unlisted — only people with the link";
    Members => "members", "Members only — signed-in members";
} default Public);

keyed!(Mode {
    InPerson => "in_person", "In person";
    Online => "online", "Online";
    Hybrid => "hybrid", "In person and online";
} default InPerson);

keyed!(Registration {
    Rsvp => "rsvp", "Free RSVP";
    Tickets => "tickets", "Tickets";
    External => "external", "On another site (Eventbrite, Luma, Meetup…)";
    None => "none", "No sign-up — just list it";
} default Rsvp);

keyed!(RegStatus {
    AwaitingPayment => "awaiting_payment", "Awaiting payment";
    Pending => "pending", "Waiting for approval";
    Confirmed => "confirmed", "Going";
    Waitlisted => "waitlisted", "Waitlist";
    Cancelled => "cancelled", "Cancelled";
} default Pending);

impl RegStatus {
    /// Takes up places: nobody else can have them.
    pub fn holds_place(self) -> bool {
        matches!(self, RegStatus::AwaitingPayment | RegStatus::Pending | RegStatus::Confirmed)
    }
}

keyed!(Freq {
    Once => "none", "Does not repeat";
    Daily => "daily", "Daily";
    Weekly => "weekly", "Weekly";
    Monthly => "monthly", "Monthly, on the same date";
    MonthlyNth => "monthly_nth", "Monthly, on the same weekday (e.g. 2nd Tuesday)";
    Yearly => "yearly", "Yearly";
} default Once);

pub const TINTS: [&str; 8] = ["blue", "teal", "green", "amber", "purple", "pink", "red", "slate"];
pub const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

pub const SETTING_ENABLED: &str = "events_enabled";
pub const SETTING_TITLE: &str = "events_title";
pub const SETTING_INTRO: &str = "events_intro";
pub const SETTING_BASE_PATH: &str = "events_base_path";
pub const SETTING_TIMEZONE: &str = "events_timezone";
pub const SETTING_CURRENCY: &str = "events_currency";
pub const SETTING_DEFAULT_VIEW: &str = "events_default_view";
pub const SETTING_WEEK_START: &str = "events_week_start";
pub const SETTING_SHOW_PAST: &str = "events_show_past";
pub const SETTING_REMINDER_HOURS: &str = "events_reminder_hours";
pub const SETTING_CANCEL_HOURS: &str = "events_cancel_hours";
pub const SETTING_NOTIFY_EMAIL: &str = "events_notify_email";
pub const SETTING_REQUIRE_PHONE: &str = "events_require_phone";
pub const SETTING_SHOW_ATTENDEES: &str = "events_show_attendees";
pub const SETTING_TERMS: &str = "events_terms";

pub const DEFAULT_BASE: &str = "events";
pub const DEFAULT_TITLE: &str = "Events";
/// The events pages' own addresses; never an event's slug.
pub const RESERVED_SLUGS: &[&str] = &["assets", "calendar", "venue", "r", "paid", "feed", "feed.ics", "past", "month"];
/// Unpaid ticket orders hold their places this long.
pub const PAYMENT_HOLD_MINUTES: i64 = 30;
/// How far ahead a series is expanded, and how many dates at most.
pub const HORIZON_DAYS: i64 = 3 * 366;
pub const MAX_OCCURRENCES: usize = 500;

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
    /// A cleaned base address, or `None` when it is unusable or belongs to
    /// another tool.
    pub fn new(base: &str) -> Option<Self> {
        let b = base.trim().trim_matches('"').trim_matches('/');
        if b.is_empty() {
            return Some(Self::default());
        }
        let clean = crate::ecom::clean_address(b)?;
        if matches!(clean.split('/').next().unwrap_or_default(), "shop" | "directory" | "courses" | "podcast" | "portfolio" | "book" | "tag" | "author" | "p" | "members" | "search") {
            return None;
        }
        Some(Paths { base: clean })
    }
    pub fn public_path(&self, internal: &str) -> String {
        if self.base == DEFAULT_BASE {
            return internal.into();
        }
        match internal.strip_prefix("/events/") {
            Some(tail) => format!("/{}/{tail}", self.base),
            None if internal == "/events" => format!("/{}", self.base),
            None => internal.into(),
        }
    }
    pub fn internal_path(&self, public: &str) -> Option<String> {
        if self.base == DEFAULT_BASE {
            return None;
        }
        let rest = public.strip_prefix('/')?.strip_prefix(self.base.as_str())?;
        if rest.is_empty() {
            return Some("/events".into());
        }
        rest.strip_prefix('/').map(|t| format!("/events/{t}"))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub title: String,
    pub intro: String,
    /// IANA zone events are entered in by default; empty = the site's.
    pub timezone: String,
    pub currency: String,
    /// `list` | `month` — what `/events/` opens on.
    pub default_view: String,
    /// 0 = Sunday, 1 = Monday.
    pub week_start: u32,
    /// Offer the "Past events" archive.
    pub show_past: bool,
    /// Reminder email this many hours before; 0 = none.
    pub reminder_hours: i64,
    /// Attendees can cancel online until this many hours before.
    pub cancel_hours: i64,
    /// Where new sign-up notices go (besides the organiser).
    pub notify_email: String,
    pub require_phone: bool,
    /// Show "N going" on event pages.
    pub show_attendees: bool,
    /// Shown above the register button.
    pub terms: String,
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
        let num = |k: &str, d: i64, lo: i64, hi: i64| raw(k).and_then(|v| v.parse::<i64>().ok()).map(|n| n.clamp(lo, hi)).unwrap_or(d);
        let title = clean(&raw(SETTING_TITLE).unwrap_or_default(), 80);
        let currency = raw(SETTING_CURRENCY).map(|c| c.to_uppercase()).filter(|c| crate::directory::CURRENCIES.contains(&c.as_str())).unwrap_or_else(|| "USD".into());
        let tz = raw(SETTING_TIMEZONE).unwrap_or_default();
        Settings {
            enabled: flag(SETTING_ENABLED, false),
            title: if title.is_empty() { DEFAULT_TITLE.into() } else { title },
            intro: clean(&raw(SETTING_INTRO).unwrap_or_default(), 400),
            timezone: if tz.parse::<chrono_tz::Tz>().is_ok() { tz } else { String::new() },
            currency,
            default_view: if raw(SETTING_DEFAULT_VIEW).as_deref() == Some("month") { "month".into() } else { "list".into() },
            week_start: if num(SETTING_WEEK_START, 1, 0, 1) == 0 { 0 } else { 1 },
            show_past: flag(SETTING_SHOW_PAST, true),
            reminder_hours: num(SETTING_REMINDER_HOURS, 24, 0, 24 * 7),
            cancel_hours: num(SETTING_CANCEL_HOURS, 2, 0, 24 * 30),
            notify_email: raw(SETTING_NOTIFY_EMAIL).filter(|e| is_email(e)).unwrap_or_default(),
            require_phone: flag(SETTING_REQUIRE_PHONE, false),
            show_attendees: flag(SETTING_SHOW_ATTENDEES, true),
            terms: clean_text(&raw(SETTING_TERMS).unwrap_or_default(), 2000),
            paths: Paths::read(get),
        }
    }

    /// The default zone: the tool's own, else the site's, else UTC.
    pub fn tz(&self, site_timezone: &str) -> chrono_tz::Tz {
        self.timezone.parse().or_else(|_| site_timezone.trim().trim_matches('"').parse()).unwrap_or(chrono_tz::UTC)
    }
}

/// An event's zone: its own when it has a valid one, else `fallback`.
pub fn event_tz(own: &str, fallback: chrono_tz::Tz) -> chrono_tz::Tz {
    own.trim().parse().unwrap_or(fallback)
}

pub fn format_price(cents: i64, currency: &str) -> String {
    if cents <= 0 {
        return "Free".into();
    }
    crate::directory::format_price(cents, currency, crate::directory::PriceType::Fixed).unwrap_or_default()
}

// ---------------------------------------------------------------------------
// recurrence
// ---------------------------------------------------------------------------

/// How a series repeats. Stored as JSON on the event; `freq: none` (or an
/// empty column) is a one-off.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Recurrence {
    #[serde(default)]
    pub freq: String,
    /// Every `interval` days / weeks / months / years.
    #[serde(default)]
    pub interval: u32,
    /// For weekly: the weekdays, 0 = Monday … 6 = Sunday. Empty = the start's.
    #[serde(default)]
    pub days: Vec<u8>,
    /// Last local date a session may fall on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<NaiveDate>,
    /// At most this many sessions; 0 = no limit.
    #[serde(default)]
    pub count: u32,
}

impl Recurrence {
    pub fn from_json(raw: &str) -> Option<Recurrence> {
        let r: Recurrence = serde_json::from_str(raw).ok()?;
        r.normalized()
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    pub fn freq(&self) -> Freq {
        Freq::from_key(&self.freq)
    }
    /// `None` for a one-off; otherwise bounded and de-duplicated.
    pub fn normalized(mut self) -> Option<Recurrence> {
        let f = self.freq();
        if f == Freq::Once {
            return None;
        }
        self.freq = f.key().into();
        self.interval = self.interval.clamp(1, 99);
        self.days.retain(|d| *d < 7);
        self.days.sort_unstable();
        self.days.dedup();
        if f != Freq::Weekly {
            self.days.clear();
        }
        self.count = self.count.min(MAX_OCCURRENCES as u32);
        Some(self)
    }

    /// "Every week on Tue, Thu, until 30 Jun 2027".
    pub fn describe(&self, start_local: NaiveDate) -> String {
        let n = self.interval.max(1);
        let unit = |one: &str, many: &str| if n == 1 { format!("Every {one}") } else { format!("Every {n} {many}") };
        let mut s = match self.freq() {
            Freq::Once => return "Once".into(),
            Freq::Daily => unit("day", "days"),
            Freq::Weekly => {
                let days: Vec<&str> = if self.days.is_empty() { vec![WEEKDAYS[start_local.weekday().num_days_from_monday() as usize]] } else { self.days.iter().map(|d| WEEKDAYS[*d as usize]).collect() };
                format!("{} on {}", unit("week", "weeks"), days.join(", "))
            }
            Freq::Monthly => format!("{} on the {}", unit("month", "months"), ordinal(start_local.day())),
            Freq::MonthlyNth => {
                let nth = (start_local.day() - 1) / 7 + 1;
                let which = if nth >= 5 { "last".to_string() } else { ordinal(nth) };
                format!("{} on the {which} {}", unit("month", "months"), start_local.format("%A"))
            }
            Freq::Yearly => format!("{} on {}", unit("year", "years"), start_local.format("%-d %B")),
        };
        if let Some(u) = self.until {
            s.push_str(&format!(", until {}", u.format("%-d %b %Y")));
        } else if self.count > 0 {
            s.push_str(&format!(", {} times", self.count));
        }
        s
    }
}

pub fn ordinal(n: u32) -> String {
    let suffix = match (n % 10, n % 100) {
        (1, x) if x != 11 => "st",
        (2, x) if x != 12 => "nd",
        (3, x) if x != 13 => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// `["2027-01-05", …]` → dates; anything unparseable is dropped.
pub fn exdates_from_json(raw: &str) -> Vec<NaiveDate> {
    let v: Vec<String> = serde_json::from_str(raw).unwrap_or_default();
    let mut out: Vec<NaiveDate> = v.iter().filter_map(|d| NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").ok()).collect();
    out.sort_unstable();
    out.dedup();
    out.truncate(MAX_OCCURRENCES);
    out
}

pub fn exdates_to_json(d: &[NaiveDate]) -> String {
    if d.is_empty() {
        return String::new();
    }
    serde_json::to_string(&d.iter().map(|x| x.format("%Y-%m-%d").to_string()).collect::<Vec<_>>()).unwrap_or_default()
}

/// A local wall-clock time; in a DST gap, the first valid instant after it.
pub fn local_to_utc(tz: chrono_tz::Tz, dt: NaiveDateTime) -> DateTime<Utc> {
    match tz.from_local_datetime(&dt) {
        chrono::LocalResult::Single(x) => x.with_timezone(&Utc),
        chrono::LocalResult::Ambiguous(a, _) => a.with_timezone(&Utc),
        chrono::LocalResult::None => tz.from_local_datetime(&(dt + Duration::hours(1))).earliest().map(|x| x.with_timezone(&Utc)).unwrap_or_else(|| Utc.from_utc_datetime(&dt)),
    }
}

fn add_months(d: NaiveDate, months: i64) -> Option<NaiveDate> {
    let total = d.year() as i64 * 12 + d.month0() as i64 + months;
    let (y, m) = ((total.div_euclid(12)) as i32, (total.rem_euclid(12)) as u32 + 1);
    NaiveDate::from_ymd_opt(y, m, d.day())
}

/// The `nth` (1-based; 5 = last) `weekday` of the month `y`-`m`.
fn nth_weekday(y: i32, m: u32, weekday: chrono::Weekday, nth: u32) -> Option<NaiveDate> {
    if nth >= 5 {
        let next = if m == 12 { NaiveDate::from_ymd_opt(y + 1, 1, 1)? } else { NaiveDate::from_ymd_opt(y, m + 1, 1)? };
        let mut d = next.pred_opt()?;
        while d.weekday() != weekday {
            d = d.pred_opt()?;
        }
        return Some(d);
    }
    let first = NaiveDate::from_ymd_opt(y, m, 1)?;
    let offset = (7 + weekday.num_days_from_monday() as i64 - first.weekday().num_days_from_monday() as i64) % 7;
    let d = first + Duration::days(offset + 7 * (nth as i64 - 1));
    (d.month() == m).then_some(d)
}

/// One session of an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occurrence {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    /// 0 for the first session of a series.
    pub index: usize,
}

/// Every session of an event that overlaps `[from, to)`, in order. A one-off
/// is a single session. Expansion happens on local dates in `tz`, keeping the
/// wall-clock start, so DST never moves a 7 pm event to 6 pm. Bounded by
/// [`HORIZON_DAYS`] and [`MAX_OCCURRENCES`].
pub fn occurrences(start: DateTime<Utc>, end: DateTime<Utc>, tz: chrono_tz::Tz, rec: Option<&Recurrence>, exdates: &[NaiveDate], from: DateTime<Utc>, to: DateTime<Utc>) -> Vec<Occurrence> {
    let length = (end - start).max(Duration::zero());
    let Some(rec) = rec else {
        return if start < to && (end > from || (length.is_zero() && start >= from)) { vec![Occurrence { start, end, index: 0 }] } else { Vec::new() };
    };
    let local = start.with_timezone(&tz).naive_local();
    let (d0, t0) = (local.date(), local.time());
    let horizon = d0 + Duration::days(HORIZON_DAYS);
    let last = rec.until.map(|u| u.min(horizon)).unwrap_or(horizon);
    let n = rec.interval.max(1) as i64;
    let mut dates: Vec<NaiveDate> = Vec::new();
    let push = |d: NaiveDate, dates: &mut Vec<NaiveDate>| -> bool {
        if d > last || dates.len() >= MAX_OCCURRENCES || (rec.count > 0 && dates.len() >= rec.count as usize) {
            return false;
        }
        if d >= d0 {
            dates.push(d);
        }
        true
    };
    match rec.freq() {
        Freq::Once => {
            dates.push(d0);
        }
        Freq::Daily => {
            let mut d = d0;
            while push(d, &mut dates) {
                d += Duration::days(n);
            }
        }
        Freq::Weekly => {
            let days: Vec<u8> = if rec.days.is_empty() { vec![d0.weekday().num_days_from_monday() as u8] } else { rec.days.clone() };
            let mut monday = d0 - Duration::days(d0.weekday().num_days_from_monday() as i64);
            'weeks: loop {
                for wd in &days {
                    let d = monday + Duration::days(*wd as i64);
                    if d < d0 {
                        continue;
                    }
                    if !push(d, &mut dates) {
                        break 'weeks;
                    }
                }
                monday += Duration::weeks(n);
                if monday > last {
                    break;
                }
            }
        }
        Freq::Monthly => {
            let mut k = 0;
            while k < 12 * 50 {
                match add_months(d0, k) {
                    Some(d) => {
                        if !push(d, &mut dates) {
                            break;
                        }
                    }
                    // The 31st in a 30-day month: that month is skipped, as
                    // every calendar app does.
                    None if add_months(d0.with_day(1).unwrap_or(d0), k).is_some_and(|m| m > last) => break,
                    None => {}
                }
                k += n;
            }
        }
        Freq::MonthlyNth => {
            let nth = (d0.day() - 1) / 7 + 1;
            let mut k = 0;
            while k < 12 * 50 {
                let Some(m) = add_months(d0.with_day(1).unwrap_or(d0), k) else { break };
                if m > last {
                    break;
                }
                if let Some(d) = nth_weekday(m.year(), m.month(), d0.weekday(), nth) {
                    if !push(d, &mut dates) {
                        break;
                    }
                }
                k += n;
            }
        }
        Freq::Yearly => {
            let mut k = 0;
            while k < 50 {
                if let Some(d) = add_months(d0, 12 * k) {
                    if !push(d, &mut dates) {
                        break;
                    }
                } else if d0.with_year(d0.year() + k as i32).is_none() && NaiveDate::from_ymd_opt(d0.year() + k as i32, 1, 1).is_some_and(|y| y > last) {
                    break;
                }
                k += n;
            }
        }
    }
    dates
        .into_iter()
        .enumerate()
        .filter(|(_, d)| !exdates.contains(d))
        .map(|(i, d)| {
            let s = local_to_utc(tz, d.and_time(t0));
            Occurrence { start: s, end: s + length, index: i }
        })
        .filter(|o| o.start < to && (o.end > from || (length.is_zero() && o.start >= from)))
        .collect()
}

/// The session starting exactly at `at`, if the event has one.
pub fn occurrence_at(start: DateTime<Utc>, end: DateTime<Utc>, tz: chrono_tz::Tz, rec: Option<&Recurrence>, exdates: &[NaiveDate], at: DateTime<Utc>) -> Option<Occurrence> {
    occurrences(start, end, tz, rec, exdates, at - Duration::seconds(1), at + Duration::seconds(1)).into_iter().find(|o| o.start == at)
}

// ---------------------------------------------------------------------------
// input
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Question {
    pub label: String,
    /// `text` | `long` | `yesno`
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub required: bool,
}

pub fn questions_from_json(raw: &str) -> Vec<Question> {
    let v: Vec<Question> = serde_json::from_str(raw).unwrap_or_default();
    v.into_iter()
        .filter_map(|q| {
            let label = clean(&q.label, 160);
            (!label.is_empty()).then(|| Question { label, kind: if matches!(q.kind.as_str(), "long" | "yesno") { q.kind } else { "text".into() }, required: q.required })
        })
        .take(12)
        .collect()
}

/// `2026-12-06` + `19:30` → a local date-time. An empty time is midnight.
pub fn parse_local(date: &str, time: &str) -> Option<NaiveDateTime> {
    let d = NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").ok()?;
    let t = if time.trim().is_empty() { NaiveTime::MIN } else { NaiveTime::parse_from_str(time.trim(), "%H:%M").or_else(|_| NaiveTime::parse_from_str(time.trim(), "%H:%M:%S")).ok()? };
    Some(d.and_time(t))
}

/// One ticket-type row from the editor. Rows are positional in the form
/// (`t_id`, `t_name`, `t_price`, `t_qty`, `t_desc`, `t_start`, `t_end`, each
/// repeated in order); a row without a name is dropped.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TicketRow {
    /// The existing ticket's id when editing; empty for a new row.
    pub id: String,
    pub name: String,
    pub description: String,
    pub price_cents: i64,
    pub quantity: i64,
    pub sales_start: Option<DateTime<Utc>>,
    pub sales_end: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EventInput {
    pub title: String,
    pub slug: String,
    pub calendar_id: Option<String>,
    pub venue_id: Option<String>,
    pub summary: String,
    pub description: String,
    pub description_lexical: String,
    pub description_html: String,
    pub image: String,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub all_day: bool,
    pub timezone: String,
    pub recurrence: Option<Recurrence>,
    pub exdates: Vec<NaiveDate>,
    pub mode: String,
    pub location: String,
    pub online_url: String,
    pub registration: String,
    pub external_url: String,
    pub capacity: i64,
    pub waitlist: bool,
    pub approval: bool,
    pub max_per_order: i64,
    pub reg_opens_at: Option<DateTime<Utc>>,
    pub reg_closes_at: Option<DateTime<Utc>>,
    pub questions: Vec<Question>,
    pub organizer_name: String,
    pub organizer_email: String,
    pub status: String,
    pub visibility: String,
    pub featured: bool,
    pub seo_title: String,
    pub seo_description: String,
    pub tickets: Vec<TicketRow>,
}

impl EventInput {
    /// `exists(kind, id)` answers whether a `calendar` or `venue` id is real;
    /// `default_tz` is used when the form names no valid zone.
    pub fn from_form(pairs: &[(String, String)], default_tz: chrono_tz::Tz, exists: impl Fn(&str, &str) -> bool) -> Result<EventInput, String> {
        let form: HashMap<&str, &str> = pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        let get = |k: &str| form.get(k).copied().unwrap_or("");
        let all = |k: &str| pairs.iter().filter(|(n, _)| n == k).map(|(_, v)| v.as_str()).collect::<Vec<_>>();
        let num = |k: &str, d: i64, lo: i64, hi: i64| get(k).trim().parse::<i64>().ok().map(|n| n.clamp(lo, hi)).unwrap_or(d);
        let title = clean(get("title"), 200);
        if title.chars().count() < 2 {
            return Err("Give the event a title.".into());
        }
        let tz_name = get("timezone").trim();
        let tz: chrono_tz::Tz = tz_name.parse().unwrap_or(default_tz);
        let timezone = if tz_name.parse::<chrono_tz::Tz>().is_ok() { tz_name.to_string() } else { String::new() };
        let all_day = get("all_day") == "1";
        let start_local = parse_local(get("start_date"), if all_day { "" } else { get("start_time") }).ok_or("Choose the date the event starts.")?;
        let end_local = match parse_local(if get("end_date").trim().is_empty() { get("start_date") } else { get("end_date") }, if all_day { "" } else { get("end_time") }) {
            Some(e) if all_day => e + Duration::days(1),
            Some(e) if !get("end_time").trim().is_empty() || !get("end_date").trim().is_empty() => e,
            _ if all_day => start_local + Duration::days(1),
            _ => start_local + Duration::hours(1),
        };
        if end_local < start_local {
            return Err("The event ends before it starts — check the end date and time.".into());
        }
        if end_local - start_local > Duration::days(60) {
            return Err("An event can last at most 60 days. For longer, use a repeating event.".into());
        }
        let starts_at = local_to_utc(tz, start_local);
        let ends_at = local_to_utc(tz, end_local);
        let recurrence = Recurrence {
            freq: get("repeat").to_string(),
            interval: get("repeat_interval").trim().parse().unwrap_or(1),
            days: all("repeat_days").iter().filter_map(|d| d.trim().parse::<u8>().ok()).collect(),
            until: if get("repeat_end") == "until" { NaiveDate::parse_from_str(get("repeat_until").trim(), "%Y-%m-%d").ok() } else { None },
            count: if get("repeat_end") == "count" { get("repeat_count").trim().parse().unwrap_or(0) } else { 0 },
        }
        .normalized();
        if let (Some(r), true) = (&recurrence, get("repeat_end") == "until") {
            match r.until {
                None => return Err("Choose the date the series ends, or let it repeat with no end.".into()),
                Some(u) if u < start_local.date() => return Err("The series ends before its first session.".into()),
                _ => {}
            }
        }
        let exdates: Vec<NaiveDate> = {
            let mut v: Vec<NaiveDate> = get("exdates").split(|c: char| c == ',' || c == '\n' || c.is_whitespace()).filter_map(|d| NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").ok()).collect();
            v.sort_unstable();
            v.dedup();
            v.truncate(MAX_OCCURRENCES);
            v
        };
        let mode = Mode::from_key(get("mode"));
        let online_url = safe_url(get("online_url")).ok_or("The online link must be an http(s) address.")?;
        let registration = Registration::from_key(get("registration"));
        let external_url = safe_url(get("external_url")).ok_or("The external sign-up link must be an http(s) address.")?;
        if registration == Registration::External && external_url.is_empty() {
            return Err("Add the link where people sign up, or choose another kind of registration.".into());
        }
        let organizer_email = clean(get("organizer_email"), 191).to_lowercase();
        if !organizer_email.is_empty() && !is_email(&organizer_email) {
            return Err("The organiser's email does not look right.".into());
        }
        let reg_time = |d: &str, t: &str| parse_local(get(d), get(t)).map(|x| local_to_utc(tz, x));
        let reg_opens_at = reg_time("reg_opens_date", "reg_opens_time");
        let reg_closes_at = reg_time("reg_closes_date", "reg_closes_time");
        if let (Some(o), Some(c)) = (reg_opens_at, reg_closes_at) {
            if c <= o {
                return Err("Registration closes before it opens.".into());
            }
        }
        // Ticket rows, positional.
        let mut tickets = Vec::new();
        if registration == Registration::Tickets {
            let ids = all("t_id");
            let names = all("t_name");
            let prices = all("t_price");
            let qtys = all("t_qty");
            let descs = all("t_desc");
            let starts = all("t_start");
            let ends = all("t_end");
            for (i, name) in names.iter().enumerate() {
                let name = clean(name, 120);
                if name.is_empty() {
                    continue;
                }
                let price_cents = crate::directory::parse_price(prices.get(i).copied().unwrap_or("")).ok_or_else(|| format!("The price of “{name}” must be a number, like 25 or 12.50."))?;
                let at = |v: Option<&&str>| v.and_then(|s| NaiveDateTime::parse_from_str(s.trim(), "%Y-%m-%dT%H:%M").ok()).map(|x| local_to_utc(tz, x));
                let id = ids.get(i).map(|s| s.trim().to_string()).filter(|s| crate::ids::is_objectid(s)).unwrap_or_default();
                tickets.push(TicketRow {
                    id,
                    name,
                    description: clean(descs.get(i).copied().unwrap_or(""), 300),
                    price_cents,
                    quantity: qtys.get(i).and_then(|q| q.trim().parse::<i64>().ok()).unwrap_or(0).clamp(0, 100_000),
                    sales_start: at(starts.get(i)),
                    sales_end: at(ends.get(i)),
                });
                if tickets.len() >= 20 {
                    break;
                }
            }
            if tickets.is_empty() {
                return Err("Add at least one ticket type, or choose free RSVP.".into());
            }
        }
        let slug = slugify(get("slug"));
        Ok(EventInput {
            slug: if slug.is_empty() { slugify(&title) } else { slug },
            title,
            calendar_id: Some(get("calendar_id").trim().to_string()).filter(|c| !c.is_empty() && exists("calendar", c)),
            venue_id: if mode == Mode::Online { None } else { Some(get("venue_id").trim().to_string()).filter(|c| !c.is_empty() && exists("venue", c)) },
            summary: clean(get("summary"), 300),
            description: clean_text(get("description"), 20_000),
            description_lexical: String::new(),
            description_html: String::new(),
            image: safe_image(get("image")).ok_or("The image must be an image address.")?,
            starts_at,
            ends_at,
            all_day,
            timezone,
            recurrence,
            exdates,
            mode: mode.key().into(),
            location: if mode == Mode::Online { String::new() } else { clean(get("location"), 300) },
            online_url: if mode == Mode::InPerson { String::new() } else { online_url },
            registration: registration.key().into(),
            external_url,
            capacity: num("capacity", 0, 0, 1_000_000),
            waitlist: get("waitlist") == "1",
            approval: get("approval") == "1",
            max_per_order: num("max_per_order", 4, 1, 50),
            reg_opens_at,
            reg_closes_at,
            questions: questions_from_json(get("questions")),
            organizer_name: clean(get("organizer_name"), 160),
            organizer_email,
            status: Status::from_key(get("status")).key().into(),
            visibility: Visibility::from_key(get("visibility")).key().into(),
            featured: get("featured") == "1",
            seo_title: clean(get("seo_title"), 70),
            seo_description: clean(get("seo_description"), 320),
            tickets,
        })
    }
}

/// What one person asks for on the registration form.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RegistrationInput {
    pub name: String,
    pub email: String,
    pub phone: String,
    pub answers: Vec<(String, String)>,
    /// `(ticket id, quantity)`; for an RSVP one entry with an empty id.
    pub lines: Vec<(String, i64)>,
}

impl RegistrationInput {
    pub fn quantity(&self) -> i64 {
        self.lines.iter().map(|(_, q)| q).sum()
    }

    /// `ticket_ids` are the event's ticket types (empty for an RSVP).
    /// Quantities come from `qty_<ticket id>` or, for an RSVP, `quantity`.
    pub fn from_form(form: &HashMap<String, String>, questions: &[Question], ticket_ids: &[String], require_phone: bool, max_per_order: i64) -> Result<RegistrationInput, String> {
        let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        let name = clean(get("name"), 120);
        if name.chars().count() < 2 {
            return Err("Please add your name.".into());
        }
        let email = clean(get("email"), 191).to_lowercase();
        if !is_email(&email) {
            return Err("Please add a valid email address — your confirmation goes there.".into());
        }
        let phone = crate::directory::clean_phone(get("phone")).ok_or("That phone number does not look right.")?;
        if require_phone && phone.is_empty() {
            return Err("Please add a phone number.".into());
        }
        let mut answers = Vec::new();
        for (i, q) in questions.iter().enumerate() {
            let v = clean_text(get(&format!("q{i}")), 2000);
            if q.required && v.trim().is_empty() {
                return Err(format!("Please answer “{}”.", q.label));
            }
            if !v.is_empty() {
                answers.push((q.label.clone(), v));
            }
        }
        let max = max_per_order.clamp(1, 50);
        let lines: Vec<(String, i64)> = if ticket_ids.is_empty() {
            vec![(String::new(), get("quantity").trim().parse::<i64>().unwrap_or(1).clamp(1, max))]
        } else {
            ticket_ids.iter().map(|id| (id.clone(), get(&format!("qty_{id}")).trim().parse::<i64>().unwrap_or(0).clamp(0, max))).filter(|(_, q)| *q > 0).collect()
        };
        let total: i64 = lines.iter().map(|(_, q)| q).sum();
        if total == 0 {
            return Err("Choose how many tickets you'd like.".into());
        }
        if total > max {
            return Err(format!("You can take up to {max} place{} at once.", if max == 1 { "" } else { "s" }));
        }
        Ok(RegistrationInput { name, email, phone, answers, lines })
    }
}

// ---------------------------------------------------------------------------
// places
// ---------------------------------------------------------------------------

/// Places left of `capacity` once `taken` are gone; `None` = unlimited.
pub fn places_left(capacity: i64, taken: i64) -> Option<i64> {
    (capacity > 0).then(|| (capacity - taken).max(0))
}

/// Why sign-up is closed right now, in words; `None` when it is open.
pub fn closed_reason(status: Status, registration: Registration, start: DateTime<Utc>, opens: Option<DateTime<Utc>>, closes: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Option<String> {
    match status {
        Status::Cancelled => return Some("This event has been cancelled.".into()),
        Status::Postponed => return Some("This event is postponed — new dates are coming.".into()),
        Status::Draft => return Some("This event is not published yet.".into()),
        Status::Published => {}
    }
    if matches!(registration, Registration::None | Registration::External) {
        return None;
    }
    if let Some(o) = opens.filter(|o| *o > now) {
        return Some(format!("Registration opens {}.", o.format("%-d %b %Y")));
    }
    if closes.is_some_and(|c| c <= now) || start <= now {
        return Some("Registration has closed.".into());
    }
    None
}

/// Is a ticket type on sale at `now`?
pub fn on_sale(start: Option<DateTime<Utc>>, end: Option<DateTime<Utc>>, now: DateTime<Utc>) -> bool {
    start.is_none_or(|s| s <= now) && end.is_none_or(|e| e > now)
}

// ---------------------------------------------------------------------------
// references
// ---------------------------------------------------------------------------

/// `EV-7H2Q-9XKM`: short, no look-alikes.
pub fn new_ref() -> String {
    const A: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let pick = || A[crate::ids::random_below(A.len() as u32) as usize] as char;
    let part = |n: usize| (0..n).map(|_| pick()).collect::<String>();
    format!("EV-{}-{}", part(4), part(4))
}

pub fn new_token() -> String {
    crate::ids::random_hex(24)
}

pub fn is_token(s: &str) -> bool {
    s.len() == 48 && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// A reference typed at the door: upper-cased, spaces dropped.
pub fn normalize_ref(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase()
}

// ---------------------------------------------------------------------------
// labels
// ---------------------------------------------------------------------------

pub fn time_label(d: DateTime<Utc>, tz: chrono_tz::Tz) -> String {
    let l = d.with_timezone(&tz);
    crate::directory::clock_label((l.hour() * 60 + l.minute()) as u16)
}

pub fn day_label(d: DateTime<Utc>, tz: chrono_tz::Tz) -> String {
    d.with_timezone(&tz).format("%A %-d %B %Y").to_string()
}

/// "Sat 6 Dec 2026 · 7 pm – 9:30 pm", "6 – 8 Dec 2026", "Sat 6 Dec 2026 · All day".
pub fn when_label(start: DateTime<Utc>, end: DateTime<Utc>, all_day: bool, tz: chrono_tz::Tz) -> String {
    let (s, e) = (start.with_timezone(&tz), end.with_timezone(&tz));
    if all_day {
        let last = (e - Duration::seconds(1)).date_naive().max(s.date_naive());
        if last == s.date_naive() {
            return format!("{} · All day", s.format("%a %-d %b %Y"));
        }
        if last.month() == s.month() && last.year() == s.year() {
            return format!("{} – {}", s.format("%-d"), last.format("%-d %b %Y"));
        }
        return format!("{} – {}", s.format("%-d %b"), last.format("%-d %b %Y"));
    }
    if s.date_naive() == e.date_naive() || end <= start {
        let tail = if end > start { format!(" – {}", time_label(end, tz)) } else { String::new() };
        return format!("{} · {}{tail}", s.format("%a %-d %b %Y"), time_label(start, tz));
    }
    format!("{}, {} – {}, {}", s.format("%a %-d %b"), time_label(start, tz), e.format("%a %-d %b %Y"), time_label(end, tz))
}

/// `90` → `1 hr 30 min`.
pub fn duration_label(minutes: i64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) if h % 24 == 0 && h >= 24 => format!("{} day{}", h / 24, if h == 24 { "" } else { "s" }),
        (h, 0) => format!("{h} hr"),
        (h, m) => format!("{h} hr {m} min"),
    }
}

/// The days a month grid shows: whole weeks from the one holding the 1st to
/// the one holding the last day. `week_start` 0 = Sunday, 1 = Monday.
pub fn month_grid(year: i32, month: u32, week_start: u32) -> Vec<NaiveDate> {
    let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else { return Vec::new() };
    let lead = if week_start == 0 { first.weekday().num_days_from_sunday() } else { first.weekday().num_days_from_monday() } as i64;
    let start = first - Duration::days(lead);
    let next = if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1) } else { NaiveDate::from_ymd_opt(year, month + 1, 1) }.unwrap_or(first);
    let days = (next - start).num_days();
    let weeks = (days + 6) / 7;
    (0..weeks * 7).map(|i| start + Duration::days(i)).collect()
}

// ---------------------------------------------------------------------------
// calendars
// ---------------------------------------------------------------------------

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
}

/// An iCalendar file with one VEVENT per session. Feeds are expanded rather
/// than written as RRULEs: every calendar app reads plain events the same
/// way, and an exception or a cancellation needs nothing special.
pub fn ics_calendar(name: &str, events: &[IcsEvent]) -> String {
    let f = |d: DateTime<Utc>| d.format("%Y%m%dT%H%M%SZ").to_string();
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".into(),
        "PRODID:-//Vuuut//Events//EN".into(),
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
        lines.push("END:VEVENT".into());
    }
    lines.push("END:VCALENDAR".into());
    lines.iter().map(|l| fold(l)).collect::<Vec<_>>().join("\r\n") + "\r\n"
}

/// "Add to Google Calendar".
pub fn google_calendar_url(start: DateTime<Utc>, end: DateTime<Utc>, all_day: bool, tz: chrono_tz::Tz, summary: &str, details: &str, location: &str) -> String {
    let enc = crate::social_media::encode;
    let dates = if all_day {
        let sd = start.with_timezone(&tz).date_naive();
        let ed = end.with_timezone(&tz).date_naive().max(sd + Duration::days(1));
        format!("{}/{}", sd.format("%Y%m%d"), ed.format("%Y%m%d"))
    } else {
        let f = |d: DateTime<Utc>| d.format("%Y%m%dT%H%M%SZ").to_string();
        format!("{}/{}", f(start), f(end.max(start)))
    };
    format!("https://calendar.google.com/calendar/render?action=TEMPLATE&text={}&dates={dates}&details={}&location={}", enc(summary), enc(details), enc(location))
}

/// "Add to Outlook".
pub fn outlook_calendar_url(start: DateTime<Utc>, end: DateTime<Utc>, all_day: bool, summary: &str, details: &str, location: &str) -> String {
    let enc = crate::social_media::encode;
    let f = |d: DateTime<Utc>| d.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    format!(
        "https://outlook.live.com/calendar/0/deeplink/compose?path=%2Fcalendar%2Faction%2Fcompose&rru=addevent&subject={}&startdt={}&enddt={}&allday={}&body={}&location={}",
        enc(summary), enc(&f(start)), enc(&f(end.max(start))), all_day, enc(details), enc(location)
    )
}

/// A map link for an address: OpenStreetMap search, no API key, no tracking.
pub fn map_link(address: &str) -> String {
    if address.trim().is_empty() {
        return String::new();
    }
    format!("https://www.openstreetmap.org/search?query={}", crate::social_media::encode(address.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(y: i32, m: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, h, mi, 0).unwrap()
    }
    fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn a_one_off_is_a_single_session_inside_the_window_only() {
        let (s, e) = (utc(2027, 1, 5, 18, 0), utc(2027, 1, 5, 20, 0));
        assert_eq!(occurrences(s, e, chrono_tz::UTC, None, &[], utc(2027, 1, 1, 0, 0), utc(2027, 2, 1, 0, 0)).len(), 1);
        assert!(occurrences(s, e, chrono_tz::UTC, None, &[], utc(2027, 1, 6, 0, 0), utc(2027, 2, 1, 0, 0)).is_empty());
        // Still running at the window's start: it overlaps, so it counts.
        assert_eq!(occurrences(s, e, chrono_tz::UTC, None, &[], utc(2027, 1, 5, 19, 0), utc(2027, 2, 1, 0, 0)).len(), 1);
    }

    #[test]
    fn a_weekly_series_keeps_its_wall_clock_time_across_daylight_saving() {
        let tz: chrono_tz::Tz = "Europe/London".parse().unwrap();
        // Thursday 18 March 2027, 19:00 GMT; clocks go forward on 28 March.
        let s = local_to_utc(tz, parse_local("2027-03-18", "19:00").unwrap());
        let r = Recurrence { freq: "weekly".into(), interval: 1, days: vec![], until: None, count: 3 }.normalized().unwrap();
        let o = occurrences(s, s + Duration::hours(2), tz, Some(&r), &[], utc(2027, 1, 1, 0, 0), utc(2028, 1, 1, 0, 0));
        assert_eq!(o.len(), 3);
        for x in &o {
            assert_eq!(time_label(x.start, tz), "7 pm");
        }
        assert_eq!(o[1].start - o[0].start, Duration::hours(7 * 24), "before the change: a whole week");
        assert_eq!(o[2].start - o[1].start, Duration::hours(7 * 24 - 1), "across it: an hour short in UTC");
    }

    #[test]
    fn weekly_on_several_days_with_an_interval_until_a_date_and_exceptions() {
        let tz = chrono_tz::UTC;
        let s = utc(2027, 3, 1, 9, 0); // Monday
        let r = Recurrence { freq: "weekly".into(), interval: 2, days: vec![0, 2], until: NaiveDate::from_ymd_opt(2027, 3, 31), count: 0 }.normalized().unwrap();
        let ex = [NaiveDate::from_ymd_opt(2027, 3, 15).unwrap()];
        let o = occurrences(s, s + Duration::hours(1), tz, Some(&r), &ex, utc(2027, 1, 1, 0, 0), utc(2028, 1, 1, 0, 0));
        let days: Vec<String> = o.iter().map(|x| x.start.format("%d").to_string()).collect();
        assert_eq!(days, ["01", "03", "17", "29", "31"]);
        assert_eq!(o[2].index, 3, "an exception keeps the numbering of the sessions after it");
        assert_eq!(r.describe(s.date_naive()), "Every 2 weeks on Mon, Wed, until 31 Mar 2027");
    }

    #[test]
    fn monthly_skips_short_months_and_nth_weekday_follows_the_weekday() {
        let tz = chrono_tz::UTC;
        let s = utc(2027, 1, 31, 10, 0);
        let r = Recurrence { freq: "monthly".into(), interval: 1, days: vec![], until: None, count: 4 }.normalized().unwrap();
        let o = occurrences(s, s, tz, Some(&r), &[], utc(2027, 1, 1, 0, 0), utc(2028, 1, 1, 0, 0));
        let m: Vec<String> = o.iter().map(|x| x.start.format("%m-%d").to_string()).collect();
        assert_eq!(m, ["01-31", "03-31", "05-31", "07-31"]);

        let s = utc(2027, 1, 12, 18, 0); // 2nd Tuesday
        let r = Recurrence { freq: "monthly_nth".into(), interval: 1, days: vec![], until: None, count: 3 }.normalized().unwrap();
        let o = occurrences(s, s, tz, Some(&r), &[], utc(2027, 1, 1, 0, 0), utc(2028, 1, 1, 0, 0));
        let m: Vec<String> = o.iter().map(|x| x.start.format("%m-%d %a").to_string()).collect();
        assert_eq!(m, ["01-12 Tue", "02-09 Tue", "03-09 Tue"]);
        assert_eq!(r.describe(s.date_naive()), "Every month on the 2nd Tuesday, 3 times");
    }

    #[test]
    fn an_endless_series_is_bounded() {
        let s = utc(2027, 1, 1, 8, 0);
        let r = Recurrence { freq: "daily".into(), interval: 1, ..Default::default() }.normalized().unwrap();
        let o = occurrences(s, s, chrono_tz::UTC, Some(&r), &[], utc(2000, 1, 1, 0, 0), utc(2100, 1, 1, 0, 0));
        assert_eq!(o.len(), MAX_OCCURRENCES);
        assert!(Recurrence { freq: "nonsense".into(), ..Default::default() }.normalized().is_none());
        assert!(occurrence_at(s, s, chrono_tz::UTC, Some(&r), &[], utc(2027, 1, 3, 8, 0)).is_some());
        assert!(occurrence_at(s, s, chrono_tz::UTC, Some(&r), &[], utc(2027, 1, 3, 8, 30)).is_none());
    }

    #[test]
    fn the_event_form_is_rebuilt_and_bounded() {
        let tz: chrono_tz::Tz = "America/New_York".parse().unwrap();
        let f = pairs(&[
            ("title", "  Winter Makers Meetup "), ("start_date", "2027-01-14"), ("start_time", "18:30"), ("end_time", "21:00"),
            ("calendar_id", "cal1"), ("venue_id", "forged"), ("mode", "hybrid"), ("online_url", "https://meet.example/x"),
            ("registration", "tickets"), ("t_name", "Early bird"), ("t_price", "10"), ("t_qty", "20"), ("t_id", "not-an-id"),
            ("t_name", ""), ("t_price", ""), ("t_qty", ""), ("t_id", ""),
            ("repeat", "weekly"), ("repeat_days", "3"), ("repeat_days", "9"), ("repeat_end", "count"), ("repeat_count", "6"),
            ("status", "published"), ("visibility", "sideways"), ("capacity", "-4"),
        ]);
        let e = EventInput::from_form(&f, tz, |k, v| k == "calendar" && v == "cal1").unwrap();
        assert_eq!(e.title, "Winter Makers Meetup");
        assert_eq!(e.slug, "winter-makers-meetup");
        assert_eq!(e.starts_at, utc(2027, 1, 14, 23, 30), "entered in the default zone");
        assert_eq!(e.ends_at - e.starts_at, Duration::minutes(150));
        assert_eq!((e.calendar_id.as_deref(), e.venue_id.as_deref()), (Some("cal1"), None));
        assert_eq!(e.tickets.len(), 1);
        assert_eq!((e.tickets[0].price_cents, e.tickets[0].quantity, e.tickets[0].id.as_str()), (1000, 20, ""));
        let r = e.recurrence.unwrap();
        assert_eq!((r.days.clone(), r.count), (vec![3], 6));
        assert_eq!((e.visibility.as_str(), e.capacity), ("public", 0));

        let bad = pairs(&[("title", "X y"), ("start_date", "2027-01-14"), ("start_time", "18:00"), ("end_date", "2027-01-13"), ("end_time", "18:00")]);
        assert!(EventInput::from_form(&bad, tz, |_, _| false).unwrap_err().contains("ends before"));
        let day = pairs(&[("title", "Fair"), ("start_date", "2027-05-01"), ("end_date", "2027-05-02"), ("all_day", "1")]);
        let e = EventInput::from_form(&day, chrono_tz::UTC, |_, _| false).unwrap();
        assert_eq!(e.ends_at - e.starts_at, Duration::days(2), "all-day end is exclusive");
        assert_eq!(when_label(e.starts_at, e.ends_at, true, chrono_tz::UTC), "1 – 2 May 2027");
        let ext = pairs(&[("title", "Gala"), ("start_date", "2027-05-01"), ("registration", "external"), ("external_url", "javascript:alert(1)")]);
        assert!(EventInput::from_form(&ext, chrono_tz::UTC, |_, _| false).is_err());
    }

    #[test]
    fn registrations_are_checked_and_quantities_bounded() {
        let qs = questions_from_json(r#"[{"label":"Dietary needs?","kind":"long","required":true},{"label":""}]"#);
        assert_eq!(qs.len(), 1);
        let mut f: HashMap<String, String> = [("name", "Ada Lovelace"), ("email", "ADA@Example.com")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        assert!(RegistrationInput::from_form(&f, &qs, &[], false, 4).unwrap_err().contains("Dietary"));
        f.insert("q0".into(), "None".into());
        f.insert("quantity".into(), "99".into());
        let r = RegistrationInput::from_form(&f, &qs, &[], false, 4).unwrap();
        assert_eq!((r.email.as_str(), r.quantity()), ("ada@example.com", 4));
        let ids = vec!["a".to_string(), "b".to_string()];
        f.insert("qty_a".into(), "3".into());
        f.insert("qty_b".into(), "2".into());
        assert!(RegistrationInput::from_form(&f, &qs, &ids, false, 4).unwrap_err().contains("up to 4"));
        f.insert("qty_b".into(), "0".into());
        assert_eq!(RegistrationInput::from_form(&f, &qs, &ids, false, 4).unwrap().lines, vec![("a".to_string(), 3)]);
        f.remove("qty_a");
        assert!(RegistrationInput::from_form(&f, &qs, &ids, false, 4).is_err(), "no tickets chosen");
    }

    #[test]
    fn places_sale_windows_and_closing() {
        assert_eq!(places_left(0, 50), None);
        assert_eq!(places_left(10, 12), Some(0));
        let now = utc(2027, 1, 1, 0, 0);
        assert!(on_sale(None, None, now));
        assert!(!on_sale(Some(now + Duration::days(1)), None, now));
        assert!(!on_sale(None, Some(now), now));
        let start = now + Duration::days(3);
        assert!(closed_reason(Status::Published, Registration::Rsvp, start, None, None, now).is_none());
        assert!(closed_reason(Status::Cancelled, Registration::Rsvp, start, None, None, now).unwrap().contains("cancelled"));
        assert!(closed_reason(Status::Published, Registration::Rsvp, start, None, Some(now), now).unwrap().contains("closed"));
        assert!(closed_reason(Status::Published, Registration::External, now - Duration::days(1), None, None, now).is_none());
    }

    #[test]
    fn calendar_files_escape_fold_and_mark_all_day_dates() {
        let long = "A very long title, with commas; and semicolons — that goes on well past the seventy-five octet line limit";
        let ics = ics_calendar("Workshops", &[
            IcsEvent { uid: "a@x".into(), start: Some(utc(2027, 1, 5, 18, 0)), end: Some(utc(2027, 1, 5, 20, 0)), summary: long.into(), description: "x\ny".into(), url: "https://e.x/".into(), ..Default::default() },
            IcsEvent { uid: "b@x".into(), start: Some(utc(2027, 2, 1, 0, 0)), end: Some(utc(2027, 2, 3, 0, 0)), all_day: true, summary: "Fair".into(), cancelled: true, ..Default::default() },
        ]);
        assert!(ics.contains("X-WR-CALNAME:Workshops"));
        assert!(ics.contains("DESCRIPTION:x\\ny"));
        assert!(ics.contains("DTSTART;VALUE=DATE:20270201") && ics.contains("DTEND;VALUE=DATE:20270203"));
        assert!(ics.contains("STATUS:CANCELLED"));
        assert!(ics.lines().all(|l| l.trim_end_matches('\r').len() <= 75));
        assert_eq!(ics.matches("BEGIN:VEVENT").count(), 2);
    }

    #[test]
    fn labels_paths_and_grids() {
        let tz = chrono_tz::UTC;
        assert_eq!(when_label(utc(2026, 12, 5, 19, 0), utc(2026, 12, 5, 21, 30), false, tz), "Sat 5 Dec 2026 · 7 pm – 9:30 pm");
        assert_eq!(when_label(utc(2026, 12, 5, 19, 0), utc(2026, 12, 6, 2, 0), false, tz), "Sat 5 Dec, 7 pm – Sun 6 Dec 2026, 2 am");
        assert_eq!(ordinal(22), "22nd");
        assert_eq!(ordinal(13), "13th");
        assert_eq!(Paths::new("whats-on").unwrap().public_path("/events/x/"), "/whats-on/x/");
        assert_eq!(Paths::new("whats-on").unwrap().internal_path("/whats-on/x/").as_deref(), Some("/events/x/"));
        assert!(Paths::new("shop").is_none() && Paths::new("book/x").is_none());
        let g = month_grid(2027, 2, 1); // Feb 2027 starts on a Monday
        assert_eq!(g.len(), 28);
        assert_eq!(g[0], NaiveDate::from_ymd_opt(2027, 2, 1).unwrap());
        let g = month_grid(2027, 2, 0);
        assert_eq!(g[0], NaiveDate::from_ymd_opt(2027, 1, 31).unwrap());
        assert_eq!(g.len() % 7, 0);
        assert!(new_ref().starts_with("EV-") && is_token(&new_token()));
        assert_eq!(normalize_ref(" ev-ab12 cd34 "), "EV-AB12CD34");
        assert!(map_link("1 Main St, Bath").contains("openstreetmap"));
    }
}
