//! Tools → Job Boards & Recruitment: the rules.
//!
//! What WP Job Manager, Simple Job Board and JobSearch have in common,
//! reduced to the parts that can be wrong: a job is posted by a company, in
//! a category, as one or more job types (full-time, contract…), on-site,
//! remote or hybrid, somewhere, for a salary range per year, month, week,
//! day or hour (or none shown). It closes to applications after its
//! deadline and leaves the board after it expires. Candidates apply on this
//! site with a CV and answers to the job's screening questions, or by email,
//! or on the company's own careers page. Visitors can sign up for alerts,
//! and — when the site allows it — post a job themselves for review.
//!
//! This module is the trust boundary for all of it. [`JobInput`],
//! [`CompanyInput`], [`ApplicationInput`], [`SubmissionInput`] and
//! [`AlertInput`] are rebuilt from a submitted form field by field: unknown
//! keys are dropped, every string is bounded and stripped of control
//! characters, URLs must be http(s), e-mail addresses are checked, numbers
//! are clamped, dates must be dates. [`resume_kind`] decides from the bytes,
//! never from the name or what the browser claimed, whether an uploaded file
//! is a CV we accept. [`Filters`] reduces a public search's query string to
//! known values, so nothing a visitor types is ever written into a link or a
//! query unchecked.
//!
//! No database and no HTTP here: the admin (`vuuut_admin_ui::jobs`), the
//! public board (`vuuut_front::jobs`) and the alert mailer call these
//! functions, so they cannot disagree.

use crate::directory::{clean, clean_phone, clean_text, is_email, parse_price, safe_image, safe_url, slugify};

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

pub const SETTING_ENABLED: &str = "jobs_enabled";
pub const SETTING_TITLE: &str = "jobs_title";
pub const SETTING_INTRO: &str = "jobs_intro";
pub const SETTING_PER_PAGE: &str = "jobs_per_page";
pub const SETTING_BASE_PATH: &str = "jobs_base_path";
pub const SETTING_SUBMISSIONS: &str = "jobs_submissions";
pub const SETTING_DURATION: &str = "jobs_duration_days";
pub const SETTING_APPLICATIONS: &str = "jobs_applications";
pub const SETTING_RESUME: &str = "jobs_resume";
pub const SETTING_NOTIFY_EMAIL: &str = "jobs_notify_email";
pub const SETTING_CANDIDATE_EMAIL: &str = "jobs_candidate_email";
pub const SETTING_SHOW_SALARY: &str = "jobs_show_salary";
pub const SETTING_HIDE_FILLED: &str = "jobs_hide_filled";
pub const SETTING_ALERTS: &str = "jobs_alerts";

pub const DEFAULT_TITLE: &str = "Jobs";
pub const DEFAULT_BASE: &str = "jobs";
pub const DEFAULT_PER_PAGE: i64 = 20;
pub const DEFAULT_DURATION: i64 = 30;
/// The board's own addresses; never a job's slug.
pub const RESERVED_SLUGS: &[&str] =
    &["assets", "category", "company", "companies", "post", "alerts", "feed", "search", "apply", "type", "remote"];

pub const MAX_TITLE: usize = 160;
pub const MAX_SUMMARY: usize = 300;
pub const MAX_PLAIN: usize = 20_000;
pub const MAX_RICH: usize = 200_000;
pub const MAX_SALARY_CENTS: i64 = 100_000_000_00;
pub const MAX_QUESTIONS: usize = 10;
/// A CV can be up to 5 MB.
pub const MAX_RESUME: usize = 5 * 1024 * 1024;
/// A person cannot fill the application form faster than this.
pub const MIN_FILL_MS: i64 = 3_000;

/// Where the board lives on the site; `jobs` unless changed.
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
        Self::new(get(SETTING_BASE_PATH).unwrap_or_default().trim_matches('"')).unwrap_or_default()
    }

    /// One to three lowercase segments, outside the other tools' roots.
    pub fn new(base: &str) -> Option<Self> {
        if base.trim().trim_matches('/').is_empty() {
            return Some(Self::default());
        }
        let clean = crate::ecom::clean_address(base)?;
        let first = clean.split('/').next().unwrap_or_default();
        if matches!(
            first,
            "shop"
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
        ) {
            return None;
        }
        Some(Paths { base: clean })
    }

    /// `/jobs/x/` → the address the visitor sees.
    pub fn public_path(&self, internal: &str) -> String {
        if self.base == DEFAULT_BASE {
            return internal.into();
        }
        match internal.strip_prefix("/jobs/") {
            Some(tail) => format!("/{}/{tail}", self.base),
            None if internal == "/jobs" => format!("/{}", self.base),
            None => internal.into(),
        }
    }

    /// A public address → the internal one, when it is inside the board.
    pub fn internal_path(&self, public: &str) -> Option<String> {
        if self.base == DEFAULT_BASE {
            return None;
        }
        let rest = public.strip_prefix('/')?.strip_prefix(self.base.as_str())?;
        if rest.is_empty() {
            return Some("/jobs".into());
        }
        rest.strip_prefix('/').map(|tail| format!("/jobs/{tail}"))
    }
}

/// Who may post a job from the site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Submissions {
    /// Only staff, in the admin.
    Off,
    /// Anyone; the job waits for a staff member to approve it.
    Review,
    /// Anyone; the job goes live at once.
    Publish,
}

impl Submissions {
    pub const ALL: [Submissions; 3] = [Submissions::Off, Submissions::Review, Submissions::Publish];
    pub fn key(self) -> &'static str {
        match self {
            Submissions::Off => "off",
            Submissions::Review => "review",
            Submissions::Publish => "publish",
        }
    }
    pub fn from_key(k: &str) -> Submissions {
        match k.trim().trim_matches('"') {
            "review" => Submissions::Review,
            "publish" => Submissions::Publish,
            _ => Submissions::Off,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Submissions::Off => "Staff only",
            Submissions::Review => "Anyone — approved by staff first",
            Submissions::Publish => "Anyone — live at once",
        }
    }
}

/// Whether the application form asks for a CV.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumeMode {
    Required,
    Optional,
    Off,
}

impl ResumeMode {
    pub const ALL: [ResumeMode; 3] = [ResumeMode::Required, ResumeMode::Optional, ResumeMode::Off];
    pub fn key(self) -> &'static str {
        match self {
            ResumeMode::Required => "required",
            ResumeMode::Optional => "optional",
            ResumeMode::Off => "off",
        }
    }
    pub fn from_key(k: &str) -> ResumeMode {
        match k.trim().trim_matches('"') {
            "required" => ResumeMode::Required,
            "off" => ResumeMode::Off,
            _ => ResumeMode::Optional,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            ResumeMode::Required => "Required",
            ResumeMode::Optional => "Optional",
            ResumeMode::Off => "Don't ask",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub title: String,
    pub intro: String,
    pub per_page: i64,
    pub currency: String,
    pub submissions: Submissions,
    /// How many days a new job stays listed when no expiry date is set.
    pub duration_days: i64,
    /// The apply-on-this-site form.
    pub applications: bool,
    pub resume: ResumeMode,
    /// Where application notices go besides the company's own address.
    pub notify_email: String,
    /// Send candidates a "we've got your application" email.
    pub candidate_email: bool,
    pub show_salary: bool,
    /// Filled jobs leave the board (otherwise they stay, marked).
    pub hide_filled: bool,
    pub alerts: bool,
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
        let num = |k: &str, d: i64, lo: i64, hi: i64| {
            raw(k).and_then(|v| v.parse::<i64>().ok()).map(|n| n.clamp(lo, hi)).unwrap_or(d)
        };
        let title = clean(&raw(SETTING_TITLE).unwrap_or_default(), 60);
        Settings {
            enabled: flag(SETTING_ENABLED, false),
            title: if title.is_empty() { DEFAULT_TITLE.into() } else { title },
            intro: clean(&raw(SETTING_INTRO).unwrap_or_default(), 400),
            per_page: num(SETTING_PER_PAGE, DEFAULT_PER_PAGE, 1, 100),
            currency: crate::currency::preferred(&get),
            submissions: Submissions::from_key(&raw(SETTING_SUBMISSIONS).unwrap_or_default()),
            duration_days: num(SETTING_DURATION, DEFAULT_DURATION, 0, 365),
            applications: flag(SETTING_APPLICATIONS, true),
            resume: ResumeMode::from_key(&raw(SETTING_RESUME).unwrap_or_default()),
            notify_email: raw(SETTING_NOTIFY_EMAIL).filter(|e| is_email(e)).unwrap_or_default(),
            candidate_email: flag(SETTING_CANDIDATE_EMAIL, true),
            show_salary: flag(SETTING_SHOW_SALARY, true),
            hide_filled: flag(SETTING_HIDE_FILLED, false),
            alerts: flag(SETTING_ALERTS, true),
            paths: Paths::read(&get),
        }
    }
}

// ---------------------------------------------------------------------------
// the kinds of thing a job is
// ---------------------------------------------------------------------------

/// Is the job on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Draft,
    Pending,
    Published,
    Closed,
}

impl Status {
    pub const ALL: [Status; 4] = [Status::Draft, Status::Pending, Status::Published, Status::Closed];
    pub fn key(self) -> &'static str {
        match self {
            Status::Draft => "draft",
            Status::Pending => "pending",
            Status::Published => "published",
            Status::Closed => "closed",
        }
    }
    pub fn from_key(k: &str) -> Status {
        Status::ALL.into_iter().find(|s| s.key() == k.trim()).unwrap_or(Status::Draft)
    }
    pub fn label(self) -> &'static str {
        match self {
            Status::Draft => "Draft",
            Status::Pending => "Waiting for review",
            Status::Published => "Published",
            Status::Closed => "Closed",
        }
    }
}

/// key, label, schema.org `employmentType`.
pub const JOB_TYPES: &[(&str, &str, &str)] = &[
    ("full_time", "Full-time", "FULL_TIME"),
    ("part_time", "Part-time", "PART_TIME"),
    ("contract", "Contract", "CONTRACTOR"),
    ("temporary", "Temporary", "TEMPORARY"),
    ("freelance", "Freelance", "CONTRACTOR"),
    ("internship", "Internship", "INTERN"),
    ("volunteer", "Volunteer", "VOLUNTEER"),
];

pub fn job_type_label(key: &str) -> Option<&'static str> {
    JOB_TYPES.iter().find(|t| t.0 == key).map(|t| t.1)
}

/// Stored `full_time,contract` → the keys we know, in list order.
pub fn job_type_keys(stored: &str) -> Vec<&'static str> {
    let wanted: Vec<&str> = stored.split(',').map(str::trim).collect();
    JOB_TYPES.iter().filter(|t| wanted.contains(&t.0)).map(|t| t.0).collect()
}

/// Where the work is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Workplace {
    Onsite,
    Remote,
    Hybrid,
}

impl Workplace {
    pub const ALL: [Workplace; 3] = [Workplace::Onsite, Workplace::Hybrid, Workplace::Remote];
    pub fn key(self) -> &'static str {
        match self {
            Workplace::Onsite => "onsite",
            Workplace::Remote => "remote",
            Workplace::Hybrid => "hybrid",
        }
    }
    pub fn from_key(k: &str) -> Workplace {
        match k.trim() {
            "remote" => Workplace::Remote,
            "hybrid" => Workplace::Hybrid,
            _ => Workplace::Onsite,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Workplace::Onsite => "On-site",
            Workplace::Remote => "Remote",
            Workplace::Hybrid => "Hybrid",
        }
    }
}

/// key, label ("a year"), short suffix ("/yr"), schema.org `unitText`.
pub const SALARY_PERIODS: &[(&str, &str, &str, &str)] = &[
    ("year", "a year", "/yr", "YEAR"),
    ("month", "a month", "/mo", "MONTH"),
    ("week", "a week", "/wk", "WEEK"),
    ("day", "a day", "/day", "DAY"),
    ("hour", "an hour", "/hr", "HOUR"),
];

pub fn salary_period(key: &str) -> &'static (&'static str, &'static str, &'static str, &'static str) {
    SALARY_PERIODS.iter().find(|p| p.0 == key.trim()).unwrap_or(&SALARY_PERIODS[0])
}

pub const EXPERIENCE: &[(&str, &str)] = &[
    ("", "Any level"),
    ("entry", "Entry level"),
    ("mid", "Mid level"),
    ("senior", "Senior"),
    ("lead", "Lead / manager"),
    ("executive", "Director / executive"),
];

pub fn experience_label(key: &str) -> &'static str {
    EXPERIENCE.iter().find(|e| e.0 == key && !key.is_empty()).map(|e| e.1).unwrap_or("")
}

/// How a candidate applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyMethod {
    /// The application form on this site.
    Form,
    /// An e-mail to `apply_email`.
    Email,
    /// The company's own careers page at `apply_url`.
    Url,
}

impl ApplyMethod {
    pub const ALL: [ApplyMethod; 3] = [ApplyMethod::Form, ApplyMethod::Email, ApplyMethod::Url];
    pub fn key(self) -> &'static str {
        match self {
            ApplyMethod::Form => "form",
            ApplyMethod::Email => "email",
            ApplyMethod::Url => "url",
        }
    }
    pub fn from_key(k: &str) -> ApplyMethod {
        match k.trim() {
            "email" => ApplyMethod::Email,
            "url" => ApplyMethod::Url,
            _ => ApplyMethod::Form,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            ApplyMethod::Form => "On this site — CV and questions",
            ApplyMethod::Email => "By email",
            ApplyMethod::Url => "On the company's website",
        }
    }
}

pub const COMPANY_SIZES: &[&str] = &["1–10", "11–50", "51–200", "201–500", "501–1,000", "1,001–5,000", "5,000+"];

// ---------------------------------------------------------------------------
// applications
// ---------------------------------------------------------------------------

/// key, label, chip class — the recruitment pipeline, in order.
pub const STAGES: &[(&str, &str, &str)] = &[
    ("new", "New", "scheduled"),
    ("reviewing", "Reviewing", "tonal"),
    ("shortlisted", "Shortlisted", "tonal"),
    ("interview", "Interview", "published"),
    ("offered", "Offered", "published"),
    ("hired", "Hired", "published"),
    ("rejected", "Rejected", "draft"),
];

pub fn stage(k: &str) -> &'static str {
    STAGES.iter().find(|s| s.0 == k.trim()).map(|s| s.0).unwrap_or("new")
}

pub fn stage_label(k: &str) -> &'static str {
    STAGES.iter().find(|s| s.0 == k.trim()).map(|s| s.1).unwrap_or("New")
}

/// Stages that mean the application is still being considered.
pub fn stage_open(k: &str) -> bool {
    !matches!(k, "hired" | "rejected")
}

// ---------------------------------------------------------------------------
// money and dates
// ---------------------------------------------------------------------------

/// Thousands separated; hundredths only when there are any.
pub fn amount(cents: i64, currency: &str) -> String {
    crate::properties::amount(cents, currency)
}

/// `$90,000 – $120,000 a year`, `From $25 an hour`, `Up to $4,000 a month`,
/// or empty when no salary was given.
pub fn salary_label(min: i64, max: i64, period: &str, currency: &str) -> String {
    let p = salary_period(period);
    match (min > 0, max > 0) {
        (false, false) => String::new(),
        (true, true) if min == max => format!("{} {}", amount(min, currency), p.1),
        (true, true) => format!("{} – {} {}", amount(min, currency), amount(max, currency), p.1),
        (true, false) => format!("From {} {}", amount(min, currency), p.1),
        (false, true) => format!("Up to {} {}", amount(max, currency), p.1),
    }
}

/// `$90k–$120k/yr` — the card's short form.
pub fn salary_short(min: i64, max: i64, period: &str, currency: &str) -> String {
    let p = salary_period(period);
    let symbol = crate::ecom::symbol(currency);
    let one = |c: i64| -> String {
        let whole = c / 100;
        let n = if whole >= 1_000_000 && whole % 100_000 == 0 {
            format!("{}.{}m", whole / 1_000_000, (whole % 1_000_000) / 100_000).replace(".0m", "m")
        } else if whole >= 10_000 && whole % 1000 == 0 {
            format!("{}k", whole / 1000)
        } else if whole >= 10_000 && whole % 100 == 0 {
            format!("{}.{}k", whole / 1000, (whole % 1000) / 100)
        } else {
            return amount(c, currency);
        };
        if symbol.is_empty() {
            format!("{n} {currency}")
        } else {
            format!("{symbol}{n}")
        }
    };
    match (min > 0, max > 0) {
        (false, false) => String::new(),
        (true, true) if min == max => format!("{}{}", one(min), p.2),
        (true, true) => format!("{}–{}{}", one(min), one(max), p.2),
        (true, false) => format!("{}+{}", one(min), p.2),
        (false, true) => format!("≤{}{}", one(max), p.2),
    }
}

/// `YYYY-MM-DD`, and a real day.
pub fn valid_date(d: &str) -> bool {
    d.len() == 10 && chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok()
}

/// `today` plus `days`, as `YYYY-MM-DD`; empty when `days` is 0 (never).
pub fn date_after(today: &str, days: i64) -> String {
    if days <= 0 {
        return String::new();
    }
    chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d")
        .map(|d| (d + chrono::Duration::days(days)).format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

/// Has the listing expired (its last day was before today)?
pub fn expired(expires_at: &str, today: &str) -> bool {
    !expires_at.is_empty() && expires_at < today
}

/// Are applications closed (the deadline was before today)?
pub fn past_deadline(deadline: &str, today: &str) -> bool {
    !deadline.is_empty() && deadline < today
}

/// "Posted 3 days ago" style, from a stored timestamp's day.
pub fn posted_ago(day: &str, today: &str) -> String {
    let (Ok(a), Ok(b)) = (
        chrono::NaiveDate::parse_from_str(day.get(..10).unwrap_or(day), "%Y-%m-%d"),
        chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d"),
    ) else {
        return String::new();
    };
    match (b - a).num_days() {
        i64::MIN..=0 => "Today".into(),
        1 => "Yesterday".into(),
        n @ 2..=13 => format!("{n} days ago"),
        n @ 14..=59 => format!("{} weeks ago", n / 7),
        n => format!("{} months ago", n / 30),
    }
}

/// The screening questions a job asks, one per line.
pub fn question_list(stored: &str) -> Vec<String> {
    stored.lines().map(|l| clean(l, 200)).filter(|l| !l.is_empty()).take(MAX_QUESTIONS).collect()
}

/// Comma-separated skills, cleaned, distinct, at most 20.
pub fn skill_list(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in raw.split(',').map(|s| clean(s, 40)).filter(|s| !s.is_empty()) {
        if !out.iter().any(|x| x.eq_ignore_ascii_case(&s)) {
            out.push(s);
        }
        if out.len() >= 20 {
            break;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// the job form
// ---------------------------------------------------------------------------

/// The job form, rebuilt. `known(kind, id)` answers whether an id the form
/// names (`company`, `category`) exists.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct JobInput {
    pub title: String,
    pub slug: String,
    pub status: String,
    pub company_id: Option<String>,
    pub category_id: Option<String>,
    pub job_types: Vec<String>,
    pub workplace: String,
    pub city: String,
    pub region: String,
    pub country: String,
    pub remote_region: String,
    pub salary_min_cents: i64,
    pub salary_max_cents: i64,
    pub salary_period: String,
    pub salary_hidden: bool,
    pub experience: String,
    pub positions: i64,
    pub summary: String,
    pub description: String,
    pub description_lexical: String,
    pub description_html: String,
    pub skills: Vec<String>,
    pub benefits: String,
    pub questions: Vec<String>,
    pub apply_method: String,
    pub apply_email: String,
    pub apply_url: String,
    pub deadline: String,
    pub expires_at: String,
    pub featured: bool,
    pub filled: bool,
    pub submitter_name: String,
    pub submitter_email: String,
    pub keywords: String,
    pub seo_title: String,
    pub seo_description: String,
}

/// The parts of a job form staff and public posters share: everything a job
/// says about itself, without its status, company or SEO.
fn job_core(
    get: &dyn Fn(&str) -> String,
    all: &dyn Fn(&str) -> Vec<String>,
    today: &str,
    default_days: i64,
) -> Result<JobInput, String> {
    let on = |k: &str| matches!(get(k).as_str(), "1" | "on" | "true");
    let title = clean(&get("title"), MAX_TITLE);
    if title.chars().count() < 3 {
        return Err("Give the job a title of at least three characters.".into());
    }
    let money = |k: &str, what: &str| -> Result<i64, String> {
        let c = parse_price(&get(k)).ok_or_else(|| format!("The {what} is not a number."))?;
        if c > MAX_SALARY_CENTS {
            Err(format!("The {what} is too large."))
        } else {
            Ok(c)
        }
    };
    let mut min = money("salary_min", "lowest salary")?;
    let mut max = money("salary_max", "highest salary")?;
    if min > 0 && max > 0 && max < min {
        std::mem::swap(&mut min, &mut max);
    }
    let wanted = all("job_type");
    let job_types: Vec<String> =
        JOB_TYPES.iter().filter(|t| wanted.iter().any(|w| w == t.0)).map(|t| t.0.to_string()).collect();
    let method = ApplyMethod::from_key(&get("apply_method"));
    let apply_email = clean(&get("apply_email"), 191);
    if !apply_email.is_empty() && !is_email(&apply_email) {
        return Err("The application email address does not look right.".into());
    }
    let apply_url = safe_url(&get("apply_url")).ok_or("The application address must start with https://.")?;
    match method {
        ApplyMethod::Email if apply_email.is_empty() => return Err("Give the email address applications go to.".into()),
        ApplyMethod::Url if apply_url.is_empty() => {
            return Err("Give the address of the page where people apply.".into())
        }
        _ => {}
    }
    let deadline = get("deadline").trim().to_string();
    let deadline = if deadline.is_empty() {
        String::new()
    } else if valid_date(&deadline) {
        deadline
    } else {
        return Err("The closing date is not a date.".into());
    };
    let expires = get("expires_at").trim().to_string();
    let expires_at = if expires.is_empty() {
        // No expiry chosen: the board's default length, but never before
        // the closing date.
        let d = date_after(today, default_days);
        if !d.is_empty() && !deadline.is_empty() && d < deadline {
            deadline.clone()
        } else {
            d
        }
    } else if valid_date(&expires) {
        expires
    } else {
        return Err("The expiry date is not a date.".into());
    };
    let experience = get("experience");
    Ok(JobInput {
        slug: {
            let s = slugify(&get("slug"));
            if s.is_empty() {
                slugify(&title)
            } else {
                s
            }
        },
        title,
        status: Status::Draft.key().into(),
        company_id: None,
        category_id: None,
        job_types: if job_types.is_empty() { vec!["full_time".into()] } else { job_types },
        workplace: Workplace::from_key(&get("workplace")).key().into(),
        city: clean(&get("city"), 80),
        region: clean(&get("region"), 80),
        country: clean(&get("country"), 60),
        remote_region: clean(&get("remote_region"), 120),
        salary_min_cents: min,
        salary_max_cents: max,
        salary_period: salary_period(&get("salary_period")).0.into(),
        salary_hidden: on("salary_hidden"),
        experience: EXPERIENCE.iter().find(|e| e.0 == experience.trim()).map(|e| e.0).unwrap_or("").into(),
        positions: get("positions").trim().parse::<i64>().ok().map(|n| n.clamp(1, 999)).unwrap_or(1),
        summary: clean(&get("summary"), MAX_SUMMARY),
        description: clean_text(&get("description"), MAX_PLAIN),
        description_lexical: String::new(),
        description_html: String::new(),
        skills: skill_list(&get("skills")),
        benefits: clean_text(&get("benefits"), 4000)
            .lines()
            .map(|l| clean(l.trim_start_matches(['-', '*', '•', ' ']), 120))
            .filter(|l| !l.is_empty())
            .take(30)
            .collect::<Vec<_>>()
            .join("\n"),
        questions: question_list(&clean_text(&get("questions"), 4000)),
        apply_method: method.key().into(),
        apply_email,
        apply_url,
        deadline,
        expires_at,
        featured: false,
        filled: false,
        submitter_name: String::new(),
        submitter_email: String::new(),
        keywords: String::new(),
        seo_title: String::new(),
        seo_description: String::new(),
    })
}

impl JobInput {
    /// The admin's job form.
    pub fn from_form(
        pairs: &[(String, String)],
        today: &str,
        default_days: i64,
        known: impl Fn(&str, &str) -> bool,
    ) -> Result<JobInput, String> {
        let get = |k: &str| pairs.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or_default();
        let all = |k: &str| pairs.iter().filter(|(x, _)| x == k).map(|(_, v)| v.clone()).collect::<Vec<_>>();
        let on = |k: &str| matches!(get(k).as_str(), "1" | "on" | "true");
        let mut i = job_core(&get, &all, today, default_days)?;
        let id_of = |k: &str, kind: &str| {
            Some(get(k).trim().to_string()).filter(|v| !v.is_empty() && crate::ids::is_objectid(v) && known(kind, v))
        };
        i.status = Status::from_key(&get("status")).key().into();
        i.company_id = id_of("company_id", "company");
        i.category_id = id_of("category_id", "category");
        i.featured = on("featured");
        i.filled = on("filled");
        i.keywords = clean(&get("keywords"), 200);
        i.seo_title = clean(&get("seo_title"), 70);
        i.seo_description = clean(&get("seo_description"), 320);
        // The submitter is kept as it was; the admin form re-sends it.
        i.submitter_name = clean(&get("submitter_name"), 120);
        let se = clean(&get("submitter_email"), 191);
        i.submitter_email = if is_email(&se) { se } else { String::new() };
        Ok(i)
    }
}

/// A job posted from the site: the job, the company it is for, and who sent
/// it. Never published by itself unless Settings say so; never featured.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SubmissionInput {
    pub job: JobInput,
    pub company: CompanyInput,
}

impl SubmissionInput {
    pub fn from_form(
        get: impl Fn(&str) -> Option<String>,
        today: &str,
        default_days: i64,
        known_category: impl Fn(&str) -> bool,
    ) -> Result<SubmissionInput, String> {
        let g = |k: &str| get(k).unwrap_or_default();
        let all =
            |k: &str| g(k).split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect::<Vec<_>>();
        let name = clean(&g("your_name"), 120);
        if name.chars().count() < 2 {
            return Err("Please tell us your name.".into());
        }
        let email = clean(&g("your_email"), 191);
        if !is_email(&email) {
            return Err("Please give an email address we can reach you at.".into());
        }
        let company_name = clean(&g("company_name"), 160);
        if company_name.chars().count() < 2 {
            return Err("Please give the company's name.".into());
        }
        let website = safe_url(&g("company_website")).ok_or("The company website must start with https://.")?;
        let logo = safe_image(&g("company_logo")).ok_or("The logo must be an https:// address.")?;
        // Applications by email go to the poster unless they name another
        // address.
        let with_default = |k: &str| match k {
            "apply_email" => Some(g("apply_email")).filter(|v| !v.trim().is_empty()).unwrap_or_else(|| email.clone()),
            _ => g(k),
        };
        let mut job = job_core(&with_default, &all, today, default_days)?;
        if job.description.chars().count() < 30 {
            return Err("Please describe the job in a few sentences.".into());
        }
        // The public form names a category by slug-free id; check it.
        let cat = g("category_id");
        job.category_id = Some(cat.trim().to_string()).filter(|c| crate::ids::is_objectid(c) && known_category(c));
        job.status = Status::Pending.key().into();
        job.submitter_name = name;
        job.submitter_email = email.clone();
        if job.apply_method == ApplyMethod::Email.key() && job.apply_email.is_empty() {
            job.apply_email = email.clone();
        }
        let company = CompanyInput {
            slug: slugify(&company_name),
            name: company_name,
            tagline: clean(&g("company_tagline"), 200),
            website,
            logo,
            email,
            status: "pending".into(),
            ..Default::default()
        };
        Ok(SubmissionInput { job, company })
    }
}

// ---------------------------------------------------------------------------
// companies
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CompanyInput {
    pub name: String,
    pub slug: String,
    pub tagline: String,
    pub description: String,
    pub logo: String,
    pub website: String,
    pub email: String,
    pub phone: String,
    pub industry: String,
    pub size: String,
    pub location: String,
    pub linkedin: String,
    pub twitter: String,
    pub featured: bool,
    /// active | hidden | pending
    pub status: String,
}

impl CompanyInput {
    pub fn from_form(pairs: &[(String, String)]) -> Result<CompanyInput, String> {
        let get = |k: &str| pairs.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str()).unwrap_or("");
        let name = clean(get("name"), 160);
        if name.chars().count() < 2 {
            return Err("Give the company a name.".into());
        }
        let email = clean(get("email"), 191);
        if !email.is_empty() && !is_email(&email) {
            return Err("That email address does not look right.".into());
        }
        let url =
            |k: &str, what: &str| safe_url(get(k)).ok_or_else(|| format!("The {what} must be an https:// address."));
        let size = get("size").trim();
        Ok(CompanyInput {
            slug: {
                let s = slugify(get("slug"));
                if s.is_empty() {
                    slugify(&name)
                } else {
                    s
                }
            },
            name,
            tagline: clean(get("tagline"), 200),
            description: clean_text(get("description"), 8000),
            logo: safe_image(get("logo")).ok_or("The logo must be an https:// or /content/images/ address.")?,
            website: url("website", "website")?,
            email,
            phone: clean_phone(get("phone")).ok_or("That phone number does not look right.")?,
            industry: clean(get("industry"), 120),
            size: COMPANY_SIZES.iter().find(|s| **s == size).map(|s| s.to_string()).unwrap_or_default(),
            location: clean(get("location"), 120),
            linkedin: url("linkedin", "LinkedIn page")?,
            twitter: url("twitter", "X / Twitter page")?,
            featured: matches!(get("featured"), "1" | "on" | "true"),
            status: match get("status") {
                "hidden" => "hidden",
                "pending" => "pending",
                _ => "active",
            }
            .into(),
        })
    }
}

// ---------------------------------------------------------------------------
// what a candidate sends
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Answer {
    pub q: String,
    pub a: String,
}

pub fn answers_from_json(raw: &str) -> Vec<Answer> {
    serde_json::from_str::<Vec<Answer>>(raw).unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ApplicationInput {
    pub name: String,
    pub email: String,
    pub phone: String,
    pub location: String,
    pub linkedin: String,
    pub portfolio: String,
    pub cover_letter: String,
    /// Each of the job's questions with what was answered, in order.
    pub answers: Vec<Answer>,
}

impl ApplicationInput {
    /// `questions` are the job's own, so a form cannot invent new ones; the
    /// answers are read as `answer_0`, `answer_1`… and every one is required.
    pub fn from_form(get: impl Fn(&str) -> Option<String>, questions: &[String]) -> Result<ApplicationInput, String> {
        let g = |k: &str| get(k).unwrap_or_default();
        let name = clean(&g("name"), 120);
        if name.chars().count() < 2 {
            return Err("Please tell us your name.".into());
        }
        let email = clean(&g("email"), 191);
        if !is_email(&email) {
            return Err("Please give an email address we can reach you at.".into());
        }
        let phone = clean_phone(&g("phone")).ok_or("That phone number does not look right.")?;
        let linkedin = safe_url(&g("linkedin")).ok_or("Your LinkedIn address must start with https://.")?;
        let portfolio =
            safe_url(&g("portfolio")).ok_or("Your website or portfolio address must start with https://.")?;
        let mut answers = Vec::new();
        for (i, q) in questions.iter().enumerate().take(MAX_QUESTIONS) {
            let a = clean_text(&g(&format!("answer_{i}")), 2000);
            if a.is_empty() {
                return Err(format!("Please answer: {q}"));
            }
            answers.push(Answer { q: q.clone(), a });
        }
        Ok(ApplicationInput {
            name,
            email,
            phone,
            location: clean(&g("location"), 120),
            linkedin,
            portfolio,
            cover_letter: clean_text(&g("cover_letter"), 8000),
            answers,
        })
    }
}

/// What an uploaded CV is, decided from its first bytes. PDF, Word (DOCX and
/// the old DOC), OpenDocument text and RTF; nothing else, whatever the name
/// says. Returns (extension, MIME type).
pub fn resume_kind(bytes: &[u8], file_name: &str) -> Option<(&'static str, &'static str)> {
    let lower = file_name.to_ascii_lowercase();
    match bytes {
        [b'%', b'P', b'D', b'F', b'-', ..] => Some(("pdf", "application/pdf")),
        [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1, ..] => Some(("doc", "application/msword")),
        [b'{', b'\\', b'r', b't', b'f', ..] => Some(("rtf", "application/rtf")),
        // Both DOCX and ODT are zip files; the name tells them apart, and a
        // zip that claims neither is refused.
        [b'P', b'K', 0x03, 0x04, ..] if lower.ends_with(".docx") => {
            Some(("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"))
        }
        [b'P', b'K', 0x03, 0x04, ..] if lower.ends_with(".odt") => {
            Some(("odt", "application/vnd.oasis.opendocument.text"))
        }
        _ => None,
    }
}

/// A file name safe to show and to put in a `Content-Disposition`: letters,
/// digits, dots, dashes and underscores, at most 120 characters.
pub fn safe_file_name(raw: &str, ext: &str) -> String {
    let stem = raw.rsplit(['/', '\\']).next().unwrap_or(raw);
    let stem = stem.rsplit_once('.').map(|(a, _)| a).unwrap_or(stem);
    let mut s: String = crate::site_search::normalize(stem)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') { c } else { '-' })
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    let s: String = s.trim_matches('-').chars().take(100).collect();
    format!("{}.{ext}", if s.is_empty() { "cv" } else { &s })
}

/// A stored CV path: `YYYY-MM/<24 hex>.<ext>`, nothing else — the only shape
/// the download handler will open.
pub fn valid_resume_path(p: &str) -> bool {
    let Some((month, file)) = p.split_once('/') else { return false };
    let Some((stem, ext)) = file.split_once('.') else { return false };
    month.len() == 7
        && month.chars().enumerate().all(|(i, c)| if i == 4 { c == '-' } else { c.is_ascii_digit() })
        && stem.len() == 24
        && stem.chars().all(|c| c.is_ascii_hexdigit())
        && matches!(ext, "pdf" | "doc" | "docx" | "odt" | "rtf")
}

// ---------------------------------------------------------------------------
// alerts
// ---------------------------------------------------------------------------

pub const FREQUENCIES: &[(&str, &str)] = &[("daily", "Daily"), ("weekly", "Weekly")];

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AlertInput {
    pub email: String,
    pub keywords: String,
    pub category_id: Option<String>,
    pub job_type: String,
    pub workplace: String,
    pub location: String,
    pub frequency: String,
}

impl AlertInput {
    pub fn from_form(
        get: impl Fn(&str) -> Option<String>,
        known_category: impl Fn(&str) -> bool,
    ) -> Result<AlertInput, String> {
        let g = |k: &str| get(k).unwrap_or_default();
        let email = clean(&g("email"), 191);
        if !is_email(&email) {
            return Err("Please give an email address to send the alerts to.".into());
        }
        let cat = g("category_id");
        let jt = g("job_type");
        let wp = g("workplace");
        let fq = g("frequency");
        Ok(AlertInput {
            email,
            keywords: clean(&g("keywords"), 100),
            category_id: Some(cat.trim().to_string()).filter(|c| crate::ids::is_objectid(c) && known_category(c)),
            job_type: JOB_TYPES.iter().find(|t| t.0 == jt.trim()).map(|t| t.0).unwrap_or("").into(),
            workplace: Workplace::ALL.iter().map(|w| w.key()).find(|w| *w == wp.trim()).unwrap_or("").into(),
            location: clean(&g("location"), 80),
            frequency: if fq.trim() == "weekly" { "weekly".into() } else { "daily".into() },
        })
    }

    /// "Remote design jobs in Berlin" — how an alert is named in emails.
    pub fn describe(&self, category: Option<&str>) -> String {
        let mut words: Vec<String> = Vec::new();
        if !self.workplace.is_empty() {
            words.push(Workplace::from_key(&self.workplace).label().to_string());
        }
        if let Some(l) = job_type_label(&self.job_type) {
            words.push(l.to_lowercase());
        }
        if !self.keywords.is_empty() {
            words.push(format!("“{}”", self.keywords));
        }
        if let Some(c) = category {
            words.push(c.to_string());
        }
        words.push("jobs".into());
        let mut s = words.join(" ");
        if !self.location.is_empty() {
            s.push_str(&format!(" in {}", self.location));
        }
        let mut c = s.chars();
        match c.next() {
            Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            None => s,
        }
    }
}

/// Is an alert due? Daily ones after 20 hours, weekly after 6.5 days, so a
/// slightly late loop never skips a run.
pub fn alert_due(frequency: &str, last_sent_hours_ago: Option<i64>) -> bool {
    match last_sent_hours_ago {
        None => true,
        Some(h) if frequency == "weekly" => h >= 156,
        Some(h) => h >= 20,
    }
}

// ---------------------------------------------------------------------------
// public search
// ---------------------------------------------------------------------------

pub const SORTS: &[(&str, &str)] =
    &[("", "Featured first"), ("newest", "Newest"), ("salary", "Highest salary"), ("closing", "Closing soonest")];

/// A public search, reduced to values the board knows. Each field is checked
/// here, so a link rebuilt from it carries nothing a visitor typed except
/// the free-text query and place, which are percent-encoded where used.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Filters {
    pub q: String,
    pub location: String,
    /// A category's slug; checked against the stored ones by the caller.
    pub category: String,
    pub job_type: Option<&'static str>,
    pub workplace: Option<&'static str>,
    pub experience: Option<&'static str>,
    /// Lowest acceptable top of the range, in cents a year.
    pub min_salary: i64,
    pub sort: &'static str,
    pub page: i64,
}

impl Filters {
    pub fn from_query(get: impl Fn(&str) -> Option<String>) -> Filters {
        let jt = get("type").unwrap_or_default();
        let wp = get("workplace").unwrap_or_default();
        let ex = get("experience").unwrap_or_default();
        Filters {
            q: get("q").map(|v| clean(&v, 100)).unwrap_or_default(),
            location: get("location").map(|v| clean(&v, 80)).unwrap_or_default(),
            category: get("category").map(|v| slugify(&v)).unwrap_or_default(),
            job_type: JOB_TYPES.iter().map(|t| t.0).find(|t| *t == jt.trim()),
            workplace: Workplace::ALL.iter().map(|w| w.key()).find(|w| *w == wp.trim()),
            experience: EXPERIENCE.iter().map(|e| e.0).find(|e| !e.is_empty() && *e == ex.trim()),
            min_salary: get("min_salary")
                .and_then(|v| parse_price(&v))
                .filter(|c| *c > 0 && *c <= MAX_SALARY_CENTS)
                .unwrap_or(0),
            sort: SORTS.iter().find(|s| Some(s.0) == get("sort").as_deref().map(str::trim)).map(|s| s.0).unwrap_or(""),
            page: get("page").and_then(|p| p.parse().ok()).unwrap_or(1).clamp(1, 10_000),
        }
    }

    /// The query string for this search on another page (`page` 0 or 1:
    /// without it). `category` must already have been checked by the caller.
    pub fn query_string(&self, page: i64) -> String {
        let enc = crate::social_media::encode;
        let mut p: Vec<String> = Vec::new();
        if !self.q.is_empty() {
            p.push(format!("q={}", enc(&self.q)));
        }
        if !self.location.is_empty() {
            p.push(format!("location={}", enc(&self.location)));
        }
        if !self.category.is_empty() {
            p.push(format!("category={}", enc(&self.category)));
        }
        if let Some(x) = self.job_type {
            p.push(format!("type={x}"));
        }
        if let Some(x) = self.workplace {
            p.push(format!("workplace={x}"));
        }
        if let Some(x) = self.experience {
            p.push(format!("experience={x}"));
        }
        if self.min_salary > 0 {
            p.push(format!("min_salary={}", self.min_salary / 100));
        }
        if !self.sort.is_empty() {
            p.push(format!("sort={}", self.sort));
        }
        if page > 1 {
            p.push(format!("page={page}"));
        }
        p.join("&")
    }

    pub fn is_empty(&self) -> bool {
        self.q.is_empty()
            && self.location.is_empty()
            && self.category.is_empty()
            && self.job_type.is_none()
            && self.workplace.is_none()
            && self.experience.is_none()
            && self.min_salary == 0
    }
}

/// A salary in cents per `period` → roughly per year, for comparing and
/// sorting across periods (2,080 working hours, 260 days, 52 weeks).
pub fn yearly(cents: i64, period: &str) -> i64 {
    match salary_period(period).0 {
        "month" => cents.saturating_mul(12),
        "week" => cents.saturating_mul(52),
        "day" => cents.saturating_mul(260),
        "hour" => cents.saturating_mul(2080),
        _ => cents,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn a_job_form_is_rebuilt_and_unknown_ids_are_dropped() {
        let p = pairs(&[
            ("title", "  Senior <b>Rust</b> engineer \u{7}"),
            ("status", "published"),
            ("company_id", "000000000000000000000001"),
            ("category_id", "nope"),
            ("job_type", "contract"),
            ("job_type", "bogus"),
            ("workplace", "remote"),
            ("salary_min", "120,000"),
            ("salary_max", "90000"),
            ("salary_period", "fortnight"),
            ("skills", "Rust, rust, SQL, , Tokio"),
            ("questions", "Why us?\n\nWhen can you start?"),
            ("apply_method", "form"),
        ]);
        let i = JobInput::from_form(&p, "2026-11-30", 30, |kind, _| kind == "company").unwrap();
        assert_eq!(i.title, "Senior <b>Rust</b> engineer");
        assert_eq!(i.status, "published");
        assert_eq!(i.company_id.as_deref(), Some("000000000000000000000001"));
        assert_eq!(i.category_id, None);
        assert_eq!(i.job_types, vec!["contract".to_string()]);
        assert_eq!(i.workplace, "remote");
        // A reversed range is put the right way round.
        assert_eq!((i.salary_min_cents, i.salary_max_cents), (9_000_000, 12_000_000));
        assert_eq!(i.salary_period, "year");
        assert_eq!(i.skills, vec!["Rust", "SQL", "Tokio"]);
        assert_eq!(i.questions, vec!["Why us?", "When can you start?"]);
        assert_eq!(i.expires_at, "2026-12-30");
    }

    #[test]
    fn the_default_expiry_never_comes_before_the_closing_date() {
        let p = pairs(&[("title", "Barista"), ("deadline", "2027-03-01")]);
        let i = JobInput::from_form(&p, "2026-11-30", 30, |_, _| false).unwrap();
        assert_eq!(i.expires_at, "2027-03-01");
        let p = pairs(&[("title", "Barista"), ("deadline", "31/12/2026")]);
        assert!(JobInput::from_form(&p, "2026-11-30", 30, |_, _| false).is_err());
    }

    #[test]
    fn email_and_url_applications_need_somewhere_to_go() {
        let p = pairs(&[("title", "Chef"), ("apply_method", "email")]);
        assert!(JobInput::from_form(&p, "2026-11-30", 30, |_, _| false).is_err());
        let p = pairs(&[("title", "Chef"), ("apply_method", "url"), ("apply_url", "javascript:alert(1)")]);
        assert!(JobInput::from_form(&p, "2026-11-30", 30, |_, _| false).is_err());
        let p = pairs(&[("title", "Chef"), ("apply_method", "url"), ("apply_url", "https://example.com/careers")]);
        assert_eq!(
            JobInput::from_form(&p, "2026-11-30", 30, |_, _| false).unwrap().apply_url,
            "https://example.com/careers"
        );
    }

    #[test]
    fn a_public_submission_is_always_pending_and_never_featured() {
        let get = |k: &str| {
            Some(
                match k {
                    "your_name" => "Ada",
                    "your_email" => "ada@example.com",
                    "company_name" => "Analytical Engines Ltd",
                    "title" => "Mechanic",
                    "description" => {
                        "Look after the difference engine, oil the gears and keep the punch cards in order."
                    }
                    "featured" => "1",
                    "status" => "published",
                    "apply_method" => "email",
                    _ => return None,
                }
                .to_string(),
            )
        };
        let s = SubmissionInput::from_form(get, "2026-11-30", 30, |_| true).unwrap();
        assert_eq!(s.job.status, "pending");
        assert!(!s.job.featured);
        assert_eq!(s.job.apply_email, "ada@example.com");
        assert_eq!(s.company.status, "pending");
        assert_eq!(s.company.slug, "analytical-engines-ltd");
    }

    #[test]
    fn every_screening_question_must_be_answered_and_extra_answers_are_ignored() {
        let qs = vec!["Notice period?".to_string()];
        let base = |extra: Option<&'static str>| {
            move |k: &str| -> Option<String> {
                Some(match k {
                    "name" => "Grace".into(),
                    "email" => "grace@example.com".into(),
                    "answer_0" => extra?.into(),
                    "answer_1" => "sneaky".into(),
                    _ => return None,
                })
            }
        };
        assert!(ApplicationInput::from_form(base(None), &qs).is_err());
        let a = ApplicationInput::from_form(base(Some("Four weeks")), &qs).unwrap();
        assert_eq!(a.answers, vec![Answer { q: "Notice period?".into(), a: "Four weeks".into() }]);
    }

    #[test]
    fn a_cv_is_recognised_by_its_bytes_not_its_name() {
        assert_eq!(resume_kind(b"%PDF-1.7 ...", "cv.exe").map(|k| k.0), Some("pdf"));
        assert_eq!(resume_kind(b"PK\x03\x04....", "cv.docx").map(|k| k.0), Some("docx"));
        assert_eq!(resume_kind(b"PK\x03\x04....", "cv.zip"), None);
        assert_eq!(resume_kind(b"<html><script>", "cv.pdf"), None);
        assert_eq!(resume_kind(b"<svg onload=x>", "cv.svg"), None);
    }

    #[test]
    fn stored_cv_paths_cannot_climb_out_of_their_folder() {
        assert!(valid_resume_path("2026-11/0123456789abcdef01234567.pdf"));
        assert!(!valid_resume_path("../../etc/passwd"));
        assert!(!valid_resume_path("2026-11/../../0123456789abcdef0123.pdf"));
        assert!(!valid_resume_path("2026-11/0123456789abcdef01234567.html"));
        assert_eq!(safe_file_name("../Ada Lovelace CV (final).PDF", "pdf"), "ada-lovelace-cv-final.pdf");
        assert_eq!(safe_file_name("\"><script>.pdf", "pdf"), "script.pdf");
    }

    #[test]
    fn salaries_read_naturally() {
        assert_eq!(salary_label(9_000_000, 12_000_000, "year", "USD"), "$90,000 – $120,000 a year");
        assert_eq!(salary_label(2_500, 0, "hour", "USD"), "From $25 an hour");
        assert_eq!(salary_label(0, 0, "year", "USD"), "");
        assert_eq!(salary_short(9_000_000, 12_000_000, "year", "USD"), "$90k–$120k/yr");
        assert_eq!(salary_short(2_500, 0, "hour", "USD"), "$25+/hr");
        assert_eq!(yearly(2_500, "hour"), 5_200_000);
    }

    #[test]
    fn forged_search_filters_collapse_to_known_values() {
        let f = Filters::from_query(|k| {
            Some(
                match k {
                    "type" => "<script>",
                    "workplace" => "remote",
                    "category" => "Design & UX",
                    "min_salary" => "abc",
                    "sort" => "drop table",
                    "page" => "-4",
                    _ => return None,
                }
                .to_string(),
            )
        });
        assert_eq!(
            (f.job_type, f.workplace, f.category.as_str(), f.min_salary, f.sort, f.page),
            (None, Some("remote"), "design-ux", 0, "", 1)
        );
        assert_eq!(f.query_string(2), "category=design-ux&workplace=remote&page=2");
    }

    #[test]
    fn expiry_and_deadlines_are_whole_days() {
        assert!(!expired("2026-11-30", "2026-11-30"));
        assert!(expired("2026-11-29", "2026-11-30"));
        assert!(!expired("", "2026-11-30"));
        assert!(past_deadline("2026-11-01", "2026-11-30"));
        assert_eq!(posted_ago("2026-11-28 10:00:00", "2026-11-30"), "2 days ago");
    }

    #[test]
    fn alerts_are_due_on_their_schedule() {
        assert!(alert_due("daily", None));
        assert!(!alert_due("daily", Some(5)));
        assert!(alert_due("daily", Some(21)));
        assert!(!alert_due("weekly", Some(100)));
        assert!(alert_due("weekly", Some(160)));
        let a = AlertInput {
            workplace: "remote".into(),
            job_type: "contract".into(),
            location: "Berlin".into(),
            ..Default::default()
        };
        assert_eq!(a.describe(Some("Design")), "Remote contract Design jobs in Berlin");
    }

    #[test]
    fn the_board_cannot_move_onto_another_tools_address() {
        assert_eq!(Paths::new("careers").unwrap().public_path("/jobs/x/"), "/careers/x/");
        assert_eq!(Paths::new("careers").unwrap().internal_path("/careers/x/").as_deref(), Some("/jobs/x/"));
        assert!(Paths::new("shop").is_none());
        assert!(Paths::new("events").is_none());
        assert_eq!(Paths::new("").unwrap(), Paths::default());
    }
}
