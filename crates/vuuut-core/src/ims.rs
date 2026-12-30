//! Apps → Institute Management System: the rules.
//!
//! One institute — a **school**, a **college** or a **university** — run from
//! the admin (`/vuuut/ims/`) and shown on the site (`/institute/` unless
//! Settings move it). Everything here is pure: settings, the words each kind
//! of institute uses, the grade scale, fee and attendance arithmetic, and the
//! checks every form goes through. The queries are `vuuut_db::repos::ims`,
//! the emails and integrations `vuuut_api::ims`, the admin
//! `vuuut_admin_ui::ims` and the public pages `vuuut_front::ims`.
//!
//! ## One vocabulary per kind of institute
//!
//! A school admits pupils to *Grade 6, section A* and teaches *subjects*; a
//! university admits students to a *programme*, groups them in a *batch* and
//! teaches *courses*. The data is the same — [`Terms`] only changes the
//! words, so a school that becomes a college changes one setting.

use crate::directory::{clean, is_email};
use crate::top_pages::Top;

pub const SETTING_ENABLED: &str = "ims_enabled";
pub const SETTING_TYPE: &str = "ims_type";
pub const SETTING_NAME: &str = "ims_name";
pub const SETTING_TAGLINE: &str = "ims_tagline";
pub const SETTING_ABOUT: &str = "ims_about";
pub const SETTING_LOGO: &str = "ims_logo";
pub const SETTING_COVER: &str = "ims_cover";
pub const SETTING_ESTABLISHED: &str = "ims_established";
pub const SETTING_ACCREDITATION: &str = "ims_accreditation";
pub const SETTING_ADDRESS: &str = "ims_address";
pub const SETTING_PHONE: &str = "ims_phone";
pub const SETTING_EMAIL: &str = "ims_email";
pub const SETTING_HEAD_NAME: &str = "ims_head_name";
pub const SETTING_HEAD_TITLE: &str = "ims_head_title";
pub const SETTING_HEAD_PHOTO: &str = "ims_head_photo";
pub const SETTING_HEAD_MESSAGE: &str = "ims_head_message";
pub const SETTING_BASE_PATH: &str = "ims_base_path";
pub const SETTING_TOP_PAGES: &str = "ims_top_pages";
pub const SETTING_ADMISSIONS: &str = "ims_admissions";
pub const SETTING_RESULTS: &str = "ims_results";
pub const SETTING_PORTAL: &str = "ims_portal";
pub const SETTING_SHOW_STAFF: &str = "ims_show_staff";
pub const SETTING_PASS_PERCENT: &str = "ims_pass_percent";
pub const SETTING_NOTIFY_EMAIL: &str = "ims_notify_email";
pub const SETTING_APPLICANT_EMAIL: &str = "ims_applicant_email";
/// The weekly days off, `"6,7"` (Monday = 1). See [`parse_weekend`].
pub const SETTING_WEEKEND: &str = "ims_weekend";

/// Every setting this app owns, for the settings form and the tests.
pub const SETTINGS: &[&str] = &[
    SETTING_ENABLED,
    SETTING_TYPE,
    SETTING_NAME,
    SETTING_TAGLINE,
    SETTING_ABOUT,
    SETTING_LOGO,
    SETTING_COVER,
    SETTING_ESTABLISHED,
    SETTING_ACCREDITATION,
    SETTING_ADDRESS,
    SETTING_PHONE,
    SETTING_EMAIL,
    SETTING_HEAD_NAME,
    SETTING_HEAD_TITLE,
    SETTING_HEAD_PHOTO,
    SETTING_HEAD_MESSAGE,
    SETTING_BASE_PATH,
    SETTING_TOP_PAGES,
    SETTING_ADMISSIONS,
    SETTING_RESULTS,
    SETTING_PORTAL,
    SETTING_SHOW_STAFF,
    SETTING_PASS_PERCENT,
    SETTING_NOTIFY_EMAIL,
    SETTING_APPLICANT_EMAIL,
    SETTING_WEEKEND,
];

pub const DEFAULT_BASE: &str = "institute";
/// The institute's pages. The whole site is the institute's, so that is all of
/// them but its home page and its notices, which are on their own board.
pub const TOP_PAGES: crate::top_pages::Pages = crate::top_pages::Pages {
    enabled: SETTING_ENABLED,
    setting: SETTING_TOP_PAGES,
    list: &[
        "admissions",
        "admissions/*",
        "calendar",
        "departments",
        "departments/*",
        "faculty",
        "faculty/*",
        "portal",
        "programs",
        "programs/*",
        "results",
    ],
};
pub const DEFAULT_PASS: i64 = 40;

/// Addresses under the base that belong to the app's own pages.
pub const RESERVED_SLUGS: &[&str] = &[
    "assets",
    "programs",
    "departments",
    "faculty",
    "notices",
    "calendar",
    "admissions",
    "results",
    "portal",
    "apply",
];

pub const MAX_NAME: usize = 160;
pub const MAX_SUMMARY: usize = 400;
pub const MAX_TEXT: usize = 20_000;
/// A person cannot fill the admission form faster than this.
pub const MIN_FILL_MS: i64 = 4_000;

// ---------------------------------------------------------------------------
// the kind of institute, and its words
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    School,
    College,
    University,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::School, Kind::College, Kind::University];

    pub fn from_key(k: &str) -> Self {
        match k.trim().trim_matches('"') {
            "college" => Kind::College,
            "university" => Kind::University,
            _ => Kind::School,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Kind::School => "school",
            Kind::College => "college",
            Kind::University => "university",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Kind::School => "School",
            Kind::College => "College",
            Kind::University => "University",
        }
    }
    pub fn terms(self) -> Terms {
        match self {
            Kind::School => Terms {
                program: "Class",
                programs: "Classes",
                section: "Section",
                sections: "Sections",
                subject: "Subject",
                subjects: "Subjects",
                staff: "Teacher",
                staff_plural: "Teachers",
                department: "Department",
                departments: "Departments",
                student: "Student",
                students: "Students",
                head: "Principal",
                session: "Academic year",
                term: "Term",
            },
            Kind::College => Terms {
                program: "Programme",
                programs: "Programmes",
                section: "Batch",
                sections: "Batches",
                subject: "Subject",
                subjects: "Subjects",
                staff: "Lecturer",
                staff_plural: "Faculty",
                department: "Department",
                departments: "Departments",
                student: "Student",
                students: "Students",
                head: "Principal",
                session: "Academic year",
                term: "Semester",
            },
            Kind::University => Terms {
                program: "Programme",
                programs: "Programmes",
                section: "Batch",
                sections: "Batches",
                subject: "Course",
                subjects: "Courses",
                staff: "Faculty member",
                staff_plural: "Faculty",
                department: "Department",
                departments: "Faculties & departments",
                student: "Student",
                students: "Students",
                head: "Vice-Chancellor",
                session: "Academic year",
                term: "Semester",
            },
        }
    }
}

/// The words a kind of institute uses for the same things.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Terms {
    pub program: &'static str,
    pub programs: &'static str,
    pub section: &'static str,
    pub sections: &'static str,
    pub subject: &'static str,
    pub subjects: &'static str,
    pub staff: &'static str,
    pub staff_plural: &'static str,
    pub department: &'static str,
    pub departments: &'static str,
    pub student: &'static str,
    pub students: &'static str,
    pub head: &'static str,
    pub session: &'static str,
    pub term: &'static str,
}

// ---------------------------------------------------------------------------
// where it lives
// ---------------------------------------------------------------------------

/// Where the institute's pages live on the site; `institute` unless changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    pub base: String,
    /// Admissions, Faculty and the like, outside the base.
    pub top: Top,
}

impl Default for Paths {
    fn default() -> Self {
        Paths { base: DEFAULT_BASE.into(), top: Top::default() }
    }
}

impl Paths {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Self {
        let base = Self::new(get(SETTING_BASE_PATH).unwrap_or_default().trim_matches('"')).unwrap_or_default().base;
        Paths { base, top: Top::read(&TOP_PAGES, get) }
    }

    /// One to three lowercase segments, outside the other apps' roots.
    pub fn new(base: &str) -> Option<Self> {
        if base.trim().trim_matches('/').is_empty() {
            return Some(Self::default());
        }
        let clean = crate::ecom::clean_address(base)?;
        let first = clean.split('/').next().unwrap_or_default();
        if matches!(
            first,
            "ghost"
                | "vuuut"
                | "members"
                | "content"
                | "assets"
                | "shop"
                | "directory"
                | "courses"
                | "book"
                | "properties"
                | "events"
                | "community"
                | "network"
                | "forums"
                | "podcast"
                | "portfolio"
                | "jobs"
                | "affiliates"
                | "tag"
                | "author"
                | "page"
                | "search"
        ) {
            return None;
        }
        Some(Paths { base: clean, top: Top::default() })
    }

    /// `/institute/x/` → the address the visitor sees.
    pub fn public_path(&self, internal: &str) -> String {
        if let Some(address) = internal.strip_prefix("/institute/").and_then(|tail| self.top.address(tail)) {
            return address;
        }
        if self.base == DEFAULT_BASE {
            return internal.into();
        }
        match internal.strip_prefix("/institute/") {
            Some(tail) => format!("/{}/{tail}", self.base),
            None if internal == "/institute" => format!("/{}", self.base),
            None => internal.into(),
        }
    }

    /// A public address → the internal one, when it is inside the app.
    pub fn internal_path(&self, public: &str) -> Option<String> {
        if let Some(page) = self.top.page(public) {
            return Some(format!("/institute/{page}"));
        }
        if self.base == DEFAULT_BASE {
            return None;
        }
        let rest = public.strip_prefix('/')?.strip_prefix(self.base.as_str())?;
        if rest.is_empty() {
            return Some("/institute".into());
        }
        rest.strip_prefix('/').map(|tail| format!("/institute/{tail}"))
    }
}

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Settings {
    pub enabled: bool,
    pub kind: Kind,
    /// The institute's name; the site's title when blank.
    pub name: String,
    pub tagline: String,
    pub about: String,
    pub logo: String,
    pub cover: String,
    pub established: String,
    pub accreditation: String,
    pub address: String,
    pub phone: String,
    pub email: String,
    pub head_name: String,
    pub head_title: String,
    pub head_photo: String,
    pub head_message: String,
    /// The online admission form.
    pub admissions: bool,
    /// The public result lookup (admission number + date of birth).
    pub results: bool,
    /// The student & guardian portal.
    pub portal: bool,
    /// The faculty directory.
    pub show_staff: bool,
    /// The pass mark, as a percentage of a subject's maximum.
    pub pass_percent: i64,
    pub notify_email: String,
    pub applicant_email: bool,
    pub currency: String,
    /// The days the institute is closed every week, Monday = 1 … Sunday = 7.
    /// Saturday and Sunday unless changed; Friday and Saturday in much of
    /// the Middle East and Bangladesh, Friday alone in some places.
    pub weekend: Vec<i64>,
    pub paths: Paths,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::read(|_| None)
    }
}

impl Settings {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Settings {
        let raw = |k: &str| get(k).map(|v| v.trim().trim_matches('"').to_string()).unwrap_or_default();
        let flag = |k: &str, d: bool| match raw(k).as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => d,
        };
        let site_title = clean(&raw("title"), 120);
        let name = clean(&raw(SETTING_NAME), 120);
        Settings {
            enabled: flag(SETTING_ENABLED, false),
            kind: Kind::from_key(&raw(SETTING_TYPE)),
            name: if name.is_empty() {
                if site_title.is_empty() {
                    "Our institute".into()
                } else {
                    site_title
                }
            } else {
                name
            },
            tagline: clean(&raw(SETTING_TAGLINE), 160),
            about: crate::directory::clean_text(&raw(SETTING_ABOUT), 4_000),
            logo: safe_url(&raw(SETTING_LOGO)),
            cover: safe_url(&raw(SETTING_COVER)),
            established: clean(&raw(SETTING_ESTABLISHED), 20),
            accreditation: clean(&raw(SETTING_ACCREDITATION), 200),
            address: clean(&raw(SETTING_ADDRESS), 300),
            phone: clean(&raw(SETTING_PHONE), 40),
            email: Some(raw(SETTING_EMAIL)).filter(|e| is_email(e)).unwrap_or_default(),
            head_name: clean(&raw(SETTING_HEAD_NAME), 120),
            head_title: clean(&raw(SETTING_HEAD_TITLE), 80),
            head_photo: safe_url(&raw(SETTING_HEAD_PHOTO)),
            head_message: crate::directory::clean_text(&raw(SETTING_HEAD_MESSAGE), 4_000),
            admissions: flag(SETTING_ADMISSIONS, true),
            results: flag(SETTING_RESULTS, true),
            portal: flag(SETTING_PORTAL, true),
            show_staff: flag(SETTING_SHOW_STAFF, true),
            pass_percent: raw(SETTING_PASS_PERCENT).parse::<i64>().map(|n| n.clamp(1, 100)).unwrap_or(DEFAULT_PASS),
            notify_email: Some(raw(SETTING_NOTIFY_EMAIL)).filter(|e| is_email(e)).unwrap_or_default(),
            applicant_email: flag(SETTING_APPLICANT_EMAIL, true),
            currency: crate::currency::preferred(&get),
            weekend: parse_weekend(&raw(SETTING_WEEKEND)),
            paths: Paths::read(&get),
        }
    }

    pub fn terms(&self) -> Terms {
        self.kind.terms()
    }

    /// Whether `day` (Monday = 1 … Sunday = 7) is a working day.
    pub fn is_school_day(&self, day: i64) -> bool {
        !self.weekend.contains(&day)
    }

    /// The seven days in the order the school week runs: from the first
    /// working day after the weekend (Sunday when the weekend is Friday and
    /// Saturday, Monday when it is Saturday and Sunday).
    pub fn week_order(&self) -> Vec<i64> {
        let prev = |d: i64| if d == 1 { 7 } else { d - 1 };
        let start = (1..=7).find(|d| self.is_school_day(*d) && !self.is_school_day(prev(*d))).unwrap_or(1);
        (0..7).map(|i| (start - 1 + i) % 7 + 1).collect()
    }

    /// The working days, in [`Self::week_order`].
    pub fn school_days(&self) -> Vec<i64> {
        self.week_order().into_iter().filter(|d| self.is_school_day(*d)).collect()
    }

    /// "Sunday to Thursday" — the school week, for a page to print.
    pub fn school_week_label(&self) -> String {
        let days = self.school_days();
        let contiguous = days.windows(2).all(|w| w[1] == w[0] % 7 + 1);
        match (days.first(), days.last()) {
            (Some(a), Some(b)) if contiguous && days.len() > 2 => format!("{} to {}", day_name(*a), day_name(*b)),
            _ => days.iter().map(|d| day_name(*d)).collect::<Vec<_>>().join(", "),
        }
    }

    /// `day` (`YYYY-MM-DD`) if it is a working day, otherwise the working day
    /// before it — where a register opens by default.
    pub fn school_day_on_or_before(&self, day: &str) -> String {
        let Ok(mut d) = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d") else { return day.to_string() };
        for _ in 0..7 {
            if self.is_school_day(weekday(d)) {
                break;
            }
            d = d.pred_opt().unwrap_or(d);
        }
        d.format("%Y-%m-%d").to_string()
    }

    /// "Friday and Saturday".
    pub fn weekend_label(&self) -> String {
        let names: Vec<&str> =
            self.week_order().into_iter().filter(|d| !self.is_school_day(*d)).map(day_name).collect();
        match names.len() {
            0 => String::new(),
            1 => names[0].to_string(),
            n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
        }
    }
}

/// Whether today (UTC) is a working day.
pub fn is_school_day_today(s: &Settings) -> bool {
    s.is_school_day(weekday(chrono::Utc::now().date_naive()))
}

/// Monday = 1 … Sunday = 7.
pub fn weekday(d: chrono::NaiveDate) -> i64 {
    chrono::Datelike::weekday(&d).number_from_monday() as i64
}

/// The weekday of a `YYYY-MM-DD`, Monday = 1.
pub fn weekday_of(day: &str) -> Option<i64> {
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok().map(weekday)
}

/// The stored weekend, `"6,7"`. Anything unreadable, or a "weekend" that
/// closes all seven days, falls back to Saturday and Sunday.
pub fn parse_weekend(raw: &str) -> Vec<i64> {
    if raw.trim() == "none" {
        return Vec::new();
    }
    let mut days: Vec<i64> =
        raw.split(',').filter_map(|d| d.trim().parse::<i64>().ok()).filter(|d| (1..=7).contains(d)).collect();
    days.sort();
    days.dedup();
    if days.is_empty() || days.len() == 7 {
        return DEFAULT_WEEKEND.to_vec();
    }
    days
}

/// The weekend as stored: `"5,6"`, or `"none"` for a seven-day week.
pub fn weekend_value(days: &[i64]) -> String {
    let mut d: Vec<i64> = days.iter().copied().filter(|d| (1..=7).contains(d)).collect();
    d.sort();
    d.dedup();
    if d.is_empty() {
        "none".into()
    } else {
        d.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
    }
}

pub const DEFAULT_WEEKEND: [i64; 2] = [6, 7];

/// An image or link address a theme may print: site-relative or http(s).
pub fn safe_url(raw: &str) -> String {
    let v = raw.trim();
    if v.is_empty() || v.len() > 500 || v.chars().any(|c| c.is_control() || c == '"' || c == '<' || c == '>') {
        return String::new();
    }
    if v.starts_with('/') && !v.starts_with("//") || v.starts_with("https://") || v.starts_with("http://") {
        v.to_string()
    } else {
        String::new()
    }
}

// ---------------------------------------------------------------------------
// fixed lists
// ---------------------------------------------------------------------------

/// `(key, label)` lists every select in the app is built from, and every
/// submitted value is checked against.
pub const STUDENT_STATUSES: &[(&str, &str)] =
    &[("active", "Active"), ("graduated", "Graduated"), ("left", "Left"), ("suspended", "Suspended")];
pub const APPLICATION_STATUSES: &[(&str, &str)] = &[
    ("new", "New"),
    ("reviewing", "Reviewing"),
    ("accepted", "Accepted"),
    ("rejected", "Rejected"),
    ("enrolled", "Enrolled"),
];
pub const ATTENDANCE: &[(&str, &str)] =
    &[("present", "Present"), ("absent", "Absent"), ("late", "Late"), ("excused", "Excused")];
pub const STAFF_KINDS: &[(&str, &str)] =
    &[("teaching", "Teaching"), ("admin", "Administration"), ("support", "Support")];
pub const DEPARTMENT_KINDS: &[(&str, &str)] =
    &[("faculty", "Faculty"), ("department", "Department"), ("office", "Office")];

/// What the head of a department is called. The institute's own head (the
/// Vice-Chancellor, the principal) is `Terms::head`; a faculty is led by a
/// dean and a department by its head, so these never borrow that title.
pub fn department_head_title(kind: &str) -> &'static str {
    match kind {
        "faculty" => "Dean",
        "office" => "Head of office",
        _ => "Head of department",
    }
}
pub const SUBJECT_KINDS: &[(&str, &str)] =
    &[("core", "Core"), ("elective", "Elective"), ("lab", "Lab / practical"), ("activity", "Activity")];
pub const FEE_FREQUENCIES: &[(&str, &str)] = &[
    ("once", "One-off"),
    ("monthly", "Monthly"),
    ("term", "Per term"),
    ("semester", "Per semester"),
    ("yearly", "Yearly"),
];
pub const PAYMENT_METHODS: &[(&str, &str)] = &[
    ("cash", "Cash"),
    ("bank", "Bank transfer"),
    ("card", "Card"),
    ("cheque", "Cheque"),
    ("online", "Online (store)"),
    ("waiver", "Waiver / scholarship"),
];
pub const INVOICE_STATUSES: &[(&str, &str)] =
    &[("unpaid", "Unpaid"), ("partial", "Part paid"), ("paid", "Paid"), ("void", "Void")];
/// The hidden Notice board board for students and guardians: its notices
/// show in the portal, nowhere else. The institute's public notices are the
/// visible boards' (Tools → Notice board).
pub const STUDENT_NOTICES_BOARD: &str = "student-notices";
pub const CALENDAR_KINDS: &[(&str, &str)] =
    &[("term", "Term"), ("exam", "Exams"), ("holiday", "Holiday"), ("event", "Event"), ("admission", "Admissions")];
pub const GENDERS: &[(&str, &str)] = &[("female", "Female"), ("male", "Male"), ("other", "Other")];
pub const DAYS: &[(i64, &str, &str)] = &[
    (1, "Monday", "Mon"),
    (2, "Tuesday", "Tue"),
    (3, "Wednesday", "Wed"),
    (4, "Thursday", "Thu"),
    (5, "Friday", "Fri"),
    (6, "Saturday", "Sat"),
    (7, "Sunday", "Sun"),
];

/// The label of `key` in `list`, or empty when it is not one.
pub fn label(list: &[(&str, &'static str)], key: &str) -> &'static str {
    list.iter().find(|(k, _)| *k == key).map(|(_, l)| *l).unwrap_or("")
}

/// `key` when it is in `list`, otherwise the list's first key.
pub fn pick<'a>(list: &[(&'a str, &str)], key: &str) -> &'a str {
    list.iter().find(|(k, _)| *k == key).map(|(k, _)| *k).unwrap_or(list[0].0)
}

pub fn day_name(day: i64) -> &'static str {
    DAYS.iter().find(|d| d.0 == day).map(|d| d.1).unwrap_or("")
}

// ---------------------------------------------------------------------------
// checks
// ---------------------------------------------------------------------------

/// `YYYY-MM-DD`, and a real day.
pub fn valid_date(d: &str) -> bool {
    d.len() == 10 && chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok()
}

/// `HH:MM`, 24-hour.
pub fn valid_time(t: &str) -> bool {
    t.len() == 5 && chrono::NaiveTime::parse_from_str(t, "%H:%M").is_ok()
}

/// A date the forms accept: a real `YYYY-MM-DD`, or empty.
pub fn date_or_empty(raw: &str) -> String {
    let d = raw.trim();
    if valid_date(d) {
        d.to_string()
    } else {
        String::new()
    }
}

/// A phone number as typed, with anything that is not part of one dropped.
pub fn clean_phone(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '+' | ' ' | '-' | '(' | ')' | '.'))
        .take(40)
        .collect::<String>()
        .trim()
        .to_string()
}

/// An email, lower-cased, or empty when it is not one.
pub fn clean_email(raw: &str) -> String {
    let e = raw.trim().to_lowercase();
    if e.len() <= 191 && is_email(&e) {
        e
    } else {
        String::new()
    }
}

/// A short code (subject codes, admission numbers): letters, digits and
/// `- / . _`, upper-cased.
pub fn clean_code(raw: &str, max: usize) -> String {
    raw.trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '/' | '.' | '_'))
        .take(max)
        .collect::<String>()
        .to_uppercase()
}

/// Money typed as `1,250.50` → cents. Negative and unreadable amounts are
/// `None`.
pub fn parse_money(raw: &str) -> Option<i64> {
    let s: String = raw.trim().chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    if s.is_empty() {
        return None;
    }
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    let whole: i64 = if whole.is_empty() { 0 } else { whole.parse().ok()? };
    let frac: String = format!("{frac:0<2}").chars().take(2).collect();
    let cents = whole.checked_mul(100)?.checked_add(frac.parse::<i64>().ok()?)?;
    (cents <= 1_000_000_000_00).then_some(cents)
}

/// Cents as the form shows them: `1250.5` → `1250.50`.
pub fn money_input(cents: i64) -> String {
    if cents == 0 {
        return String::new();
    }
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// `$1,250.50`.
pub fn amount(cents: i64, currency: &str) -> String {
    crate::properties::amount(cents, currency)
}

/// A score typed as `72.5` — up to `max`, never negative.
pub fn parse_score(raw: &str, max: i64) -> Option<f64> {
    let v: f64 = raw.trim().replace(',', ".").parse().ok()?;
    (v.is_finite() && v >= 0.0 && v <= max as f64).then(|| (v * 100.0).round() / 100.0)
}

/// `72.5` stays `72.5`, `80.0` is `80`.
pub fn score_label(v: f64) -> String {
    if (v - v.round()).abs() < 0.005 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.1}")
    }
}

// ---------------------------------------------------------------------------
// numbers people quote
// ---------------------------------------------------------------------------

/// `APP-2026-0042`.
pub fn application_ref(year: i32, n: i64) -> String {
    format!("APP-{year}-{n:04}")
}

/// `INV-2026-00042`.
pub fn invoice_number(year: i32, n: i64) -> String {
    format!("INV-{year}-{n:05}")
}

/// `2026-0042` — a new admission number, when staff leave it blank.
pub fn admission_number(year: i32, n: i64) -> String {
    format!("{year}-{n:04}")
}

// ---------------------------------------------------------------------------
// grades
// ---------------------------------------------------------------------------

/// One step of a grade scale.
#[derive(Debug, Clone, PartialEq)]
pub struct Grade {
    pub letter: String,
    pub min_percent: i64,
    pub point: f64,
    pub remark: String,
}

/// The scale a new institute starts with: the common 4.0 scale for a college
/// or university, and letter grades with a 5-point scale for a school.
pub fn default_scale(kind: Kind) -> Vec<Grade> {
    let rows: &[(&str, i64, f64, &str)] = match kind {
        Kind::School => &[
            ("A+", 90, 5.0, "Outstanding"),
            ("A", 80, 4.5, "Excellent"),
            ("B", 70, 4.0, "Very good"),
            ("C", 60, 3.5, "Good"),
            ("D", 50, 3.0, "Satisfactory"),
            ("E", 40, 2.0, "Pass"),
            ("F", 0, 0.0, "Needs improvement"),
        ],
        Kind::College | Kind::University => &[
            ("A", 90, 4.0, "Excellent"),
            ("A-", 85, 3.7, "Very good"),
            ("B+", 80, 3.3, "Good"),
            ("B", 75, 3.0, "Good"),
            ("B-", 70, 2.7, "Above average"),
            ("C+", 65, 2.3, "Average"),
            ("C", 60, 2.0, "Average"),
            ("D", 50, 1.0, "Pass"),
            ("F", 0, 0.0, "Fail"),
        ],
    };
    rows.iter()
        .map(|(l, m, p, r)| Grade { letter: (*l).into(), min_percent: *m, point: *p, remark: (*r).into() })
        .collect()
}

/// The grade for `percent` on `scale` — the highest step it reaches. An empty
/// scale grades nothing.
pub fn grade_for(scale: &[Grade], percent: f64) -> Option<&Grade> {
    let mut best: Option<&Grade> = None;
    for g in scale {
        if percent + 1e-9 >= g.min_percent as f64 && best.is_none_or(|b| g.min_percent > b.min_percent) {
            best = Some(g);
        }
    }
    best
}

pub fn percent(score: f64, max: i64) -> f64 {
    if max <= 0 {
        0.0
    } else {
        (score / max as f64 * 1000.0).round() / 10.0
    }
}

/// One subject's line on a report card.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub score: f64,
    pub max: i64,
    pub absent: bool,
    /// Credits weight the grade point average; 0 counts as 1.
    pub credits: i64,
}

/// What a set of lines adds up to.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Summary {
    pub total: f64,
    pub max: i64,
    pub percent: f64,
    pub grade: String,
    pub gpa: f64,
    pub passed: bool,
    pub subjects: usize,
    pub failed: usize,
}

/// Total, percentage, overall grade, credit-weighted GPA, and whether every
/// subject reached `pass_percent` (an absence fails that subject).
pub fn summarise(lines: &[Line], scale: &[Grade], pass_percent: i64) -> Summary {
    let total: f64 = lines.iter().filter(|l| !l.absent).map(|l| l.score).sum();
    let max: i64 = lines.iter().map(|l| l.max).sum();
    let pct = percent(total, max);
    let mut points = 0.0;
    let mut credits = 0i64;
    let mut failed = 0usize;
    for l in lines {
        let p = if l.absent { 0.0 } else { percent(l.score, l.max) };
        if l.absent || p + 1e-9 < pass_percent as f64 {
            failed += 1;
        }
        let w = l.credits.max(1);
        points += grade_for(scale, p).map(|g| g.point).unwrap_or(0.0) * w as f64;
        credits += w;
    }
    let gpa = if credits == 0 { 0.0 } else { (points / credits as f64 * 100.0).round() / 100.0 };
    Summary {
        total: (total * 100.0).round() / 100.0,
        max,
        percent: pct,
        grade: grade_for(scale, pct).map(|g| g.letter.clone()).unwrap_or_default(),
        gpa,
        passed: !lines.is_empty() && failed == 0,
        subjects: lines.len(),
        failed,
    }
}

// ---------------------------------------------------------------------------
// attendance and fees
// ---------------------------------------------------------------------------

/// Days marked by status, and the attendance rate: present and late count
/// as attended, excused days are left out of the count altogether.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct AttendanceSummary {
    pub present: i64,
    pub absent: i64,
    pub late: i64,
    pub excused: i64,
    pub rate: f64,
}

pub fn attendance(counts: &[(String, i64)]) -> AttendanceSummary {
    let n = |k: &str| counts.iter().filter(|(s, _)| s == k).map(|(_, v)| *v).sum::<i64>();
    let (present, absent, late, excused) = (n("present"), n("absent"), n("late"), n("excused"));
    let counted = present + absent + late;
    let rate = if counted == 0 { 0.0 } else { ((present + late) as f64 / counted as f64 * 1000.0).round() / 10.0 };
    AttendanceSummary { present, absent, late, excused, rate }
}

/// An invoice's status from what is owed and paid. A void invoice stays void.
pub fn invoice_status(current: &str, amount: i64, paid: i64) -> &'static str {
    if current == "void" {
        "void"
    } else if paid <= 0 {
        if amount <= 0 {
            "paid"
        } else {
            "unpaid"
        }
    } else if paid >= amount {
        "paid"
    } else {
        "partial"
    }
}

/// Is the invoice past its due day and not settled.
pub fn overdue(status: &str, due_on: &str, today: &str) -> bool {
    matches!(status, "unpaid" | "partial") && !due_on.is_empty() && due_on < today
}

/// Age in whole years on `today`, from a `YYYY-MM-DD` birth date.
pub fn age(dob: &str, today: &str) -> Option<i64> {
    let b = chrono::NaiveDate::parse_from_str(dob, "%Y-%m-%d").ok()?;
    let t = chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d").ok()?;
    use chrono::Datelike;
    let mut years = (t.year() - b.year()) as i64;
    if (t.month(), t.day()) < (b.month(), b.day()) {
        years -= 1;
    }
    (years >= 0).then_some(years)
}

/// `14 March 2026`.
pub fn human_date(d: &str) -> String {
    chrono::NaiveDate::parse_from_str(d.get(..10).unwrap_or(d), "%Y-%m-%d")
        .map(|d| d.format("%-d %B %Y").to_string())
        .unwrap_or_default()
}

/// `14 Mar` – `2 Apr 2026`, or one day.
pub fn date_range(from: &str, to: &str) -> String {
    let parse = |d: &str| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok();
    match (parse(from), parse(to)) {
        (Some(a), Some(b)) if b > a => {
            use chrono::Datelike;
            if a.year() == b.year() {
                format!("{} – {}", a.format("%-d %b"), b.format("%-d %b %Y"))
            } else {
                format!("{} – {}", a.format("%-d %b %Y"), b.format("%-d %b %Y"))
            }
        }
        (Some(a), _) => a.format("%-d %b %Y").to_string(),
        _ => String::new(),
    }
}

/// A person's initials for an avatar: "Amara Okafor" → "AO".
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

/// A stable hue for a name's avatar.
pub fn hue(name: &str) -> u32 {
    name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 360
}

/// The input of the public admission form, checked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApplicationInput {
    pub program_id: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub dob: String,
    pub gender: String,
    pub address: String,
    pub guardian_name: String,
    pub guardian_phone: String,
    pub guardian_email: String,
    pub previous_school: String,
    pub previous_result: String,
    pub message: String,
}

impl ApplicationInput {
    /// Reads and cleans a submitted form. `Err` is the message for the
    /// applicant.
    pub fn from_form(get: impl Fn(&str) -> String, needs_guardian: bool) -> Result<Self, &'static str> {
        let i = ApplicationInput {
            program_id: get("program").trim().to_string(),
            name: clean(&get("name"), 120),
            email: clean_email(&get("email")),
            phone: clean_phone(&get("phone")),
            dob: date_or_empty(&get("dob")),
            gender: GENDERS
                .iter()
                .find(|(k, _)| *k == get("gender").trim())
                .map(|(k, _)| (*k).to_string())
                .unwrap_or_default(),
            address: clean(&get("address"), 300),
            guardian_name: clean(&get("guardian_name"), 120),
            guardian_phone: clean_phone(&get("guardian_phone")),
            guardian_email: clean_email(&get("guardian_email")),
            previous_school: clean(&get("previous_school"), 200),
            previous_result: clean(&get("previous_result"), 120),
            message: crate::directory::clean_text(&get("message"), 3_000),
        };
        if i.name.chars().count() < 2 {
            return Err("Please give the applicant's full name.");
        }
        if i.email.is_empty() {
            return Err("Please give an email address we can reply to.");
        }
        if i.program_id.is_empty() {
            return Err("Please choose what you are applying for.");
        }
        if i.dob.is_empty() {
            return Err("Please give the applicant's date of birth.");
        }
        if needs_guardian && i.guardian_name.is_empty() {
            return Err("Please give a parent's or guardian's name.");
        }
        Ok(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_institute_has_its_own_words() {
        assert_eq!(Kind::School.terms().program, "Class");
        assert_eq!(Kind::University.terms().subjects, "Courses");
        assert_eq!(Kind::College.terms().section, "Batch");
        assert_eq!(Kind::from_key("\"university\""), Kind::University);
        assert_eq!(Kind::from_key("nonsense"), Kind::School);
    }

    #[test]
    fn the_address_moves_but_not_onto_another_app() {
        let p = Paths::new("campus").unwrap();
        assert_eq!(p.public_path("/institute/programs/"), "/campus/programs/");
        assert_eq!(p.internal_path("/campus/programs/").as_deref(), Some("/institute/programs/"));
        assert_eq!(p.internal_path("/elsewhere/"), None);
        assert!(Paths::new("shop").is_none());
        assert!(Paths::new("ghost/x").is_none());
        assert_eq!(Paths::new("").unwrap(), Paths::default());
        assert_eq!(Paths::default().public_path("/institute/"), "/institute/");
    }

    #[test]
    fn grades_take_the_highest_step_reached() {
        let scale = default_scale(Kind::University);
        assert_eq!(grade_for(&scale, 92.0).unwrap().letter, "A");
        assert_eq!(grade_for(&scale, 85.0).unwrap().letter, "A-");
        assert_eq!(grade_for(&scale, 84.99).unwrap().letter, "B+");
        assert_eq!(grade_for(&scale, 3.0).unwrap().letter, "F");
        assert!(grade_for(&[], 50.0).is_none());
    }

    #[test]
    fn a_report_card_adds_up_and_an_absence_fails_the_subject() {
        let scale = default_scale(Kind::College);
        let lines = [
            Line { score: 90.0, max: 100, absent: false, credits: 4 },
            Line { score: 70.0, max: 100, absent: false, credits: 2 },
        ];
        let s = summarise(&lines, &scale, 40);
        assert_eq!(s.total, 160.0);
        assert_eq!(s.percent, 80.0);
        assert_eq!(s.grade, "B+");
        assert_eq!(s.gpa, ((4.0 * 4.0 + 2.7 * 2.0) / 6.0 * 100.0_f64).round() / 100.0);
        assert!(s.passed);
        let with_absence = [lines[0].clone(), Line { score: 0.0, max: 100, absent: true, credits: 0 }];
        let s = summarise(&with_absence, &scale, 40);
        assert!(!s.passed);
        assert_eq!(s.failed, 1);
        assert!(!summarise(&[], &scale, 40).passed);
    }

    #[test]
    fn attendance_counts_late_as_attended_and_leaves_excused_out() {
        let a = attendance(&[("present".into(), 7), ("late".into(), 1), ("absent".into(), 2), ("excused".into(), 5)]);
        assert_eq!(a.rate, 80.0);
        assert_eq!(a.excused, 5);
        assert_eq!(attendance(&[]).rate, 0.0);
    }

    #[test]
    fn money_and_scores_are_read_strictly() {
        assert_eq!(parse_money("1,250.5"), Some(125_050));
        assert_eq!(parse_money("12"), Some(1_200));
        assert_eq!(parse_money(""), None);
        assert_eq!(money_input(125_050), "1250.50");
        assert_eq!(parse_score("72,5", 100), Some(72.5));
        assert_eq!(parse_score("101", 100), None);
        assert_eq!(parse_score("-1", 100), None);
        assert_eq!(score_label(80.0), "80");
        assert_eq!(score_label(72.5), "72.5");
    }

    #[test]
    fn invoices_settle_by_what_was_paid() {
        assert_eq!(invoice_status("unpaid", 1000, 0), "unpaid");
        assert_eq!(invoice_status("unpaid", 1000, 400), "partial");
        assert_eq!(invoice_status("partial", 1000, 1000), "paid");
        assert_eq!(invoice_status("void", 1000, 1000), "void");
        assert!(overdue("partial", "2026-01-01", "2026-02-01"));
        assert!(!overdue("paid", "2026-01-01", "2026-02-01"));
    }

    #[test]
    fn the_admission_form_is_checked() {
        let form = |k: &str| match k {
            "name" => "Amara Okafor".to_string(),
            "email" => " Amara@Example.COM ".to_string(),
            "program" => "abc".to_string(),
            "dob" => "2014-03-02".to_string(),
            "phone" => "+1 (555) 010-<b>".to_string(),
            _ => String::new(),
        };
        let a = ApplicationInput::from_form(form, false).unwrap();
        assert_eq!(a.email, "amara@example.com");
        assert_eq!(a.phone, "+1 (555) 010-");
        assert_eq!(ApplicationInput::from_form(form, true).unwrap_err(), "Please give a parent's or guardian's name.");
        assert!(ApplicationInput::from_form(|k| if k == "dob" { "2014-02-30".into() } else { form(k) }, false).is_err());
    }

    #[test]
    fn small_helpers() {
        assert_eq!(age("2014-03-02", "2026-03-01"), Some(11));
        assert_eq!(age("2014-03-02", "2026-03-02"), Some(12));
        assert_eq!(initials("Amara  Okafor-Bell"), "AO");
        assert_eq!(application_ref(2026, 42), "APP-2026-0042");
        assert_eq!(invoice_number(2026, 7), "INV-2026-00007");
        assert_eq!(safe_url("javascript:alert(1)"), "");
        assert_eq!(safe_url("//evil.example/x"), "");
        assert_eq!(safe_url("/content/images/a.jpg"), "/content/images/a.jpg");
        assert_eq!(clean_code(" bio-101 <x>", 20), "BIO-101X");
        assert_eq!(date_range("2026-03-14", "2026-04-02"), "14 Mar – 2 Apr 2026");
        assert!(valid_time("08:30") && !valid_time("8:30") && !valid_time("25:00"));
    }

    #[test]
    fn the_school_week_follows_the_weekend() {
        let mut s = Settings::default();
        assert_eq!(s.weekend, vec![6, 7]);
        assert_eq!(s.school_days(), vec![1, 2, 3, 4, 5]);
        assert_eq!(s.school_week_label(), "Monday to Friday");
        assert_eq!(s.weekend_label(), "Saturday and Sunday");
        s.weekend = parse_weekend("5,6");
        assert_eq!(s.school_days(), vec![7, 1, 2, 3, 4]);
        assert_eq!(s.school_week_label(), "Sunday to Thursday");
        assert_eq!(s.weekend_label(), "Friday and Saturday");
        s.weekend = parse_weekend("5");
        assert_eq!(s.school_days(), vec![6, 7, 1, 2, 3, 4]);
        assert_eq!(parse_weekend("1,2,3,4,5,6,7"), vec![6, 7]);
        assert_eq!(parse_weekend("junk"), vec![6, 7]);
        assert!(parse_weekend("none").is_empty());
        assert_eq!(weekend_value(&[6, 5, 6]), "5,6");
        assert_eq!(weekend_value(&[]), "none");
        s.weekend = vec![5, 6];
        // 2026-12-11 is a Friday: the register opens on Thursday the 10th
        assert_eq!(s.school_day_on_or_before("2026-12-12"), "2026-12-10");
        assert_eq!(s.school_day_on_or_before("2026-12-13"), "2026-12-13");
    }
}
