//! Tools → Affiliate Marketing: the rules.
//!
//! Two things site owners reach for AffiliateWP, Pretty Links and
//! ThirstyAffiliates to do:
//!
//! * **An affiliate programme.** Members apply to promote the site; each
//!   approved affiliate gets a code, and any page of the site with
//!   `?ref=code` on it records a visit and remembers the affiliate in a
//!   first-party cookie for N days. When that visitor buys in the store,
//!   becomes a member, or — if the programme pays recurring commission —
//!   pays a subscription, the affiliate is owed a commission: a percentage
//!   of the sale or a flat amount, the programme's rate or their own. Staff
//!   approve referrals, pay them out in batches and export the batch.
//! * **Cloaked links.** `/go/slug` sends a visitor somewhere else (usually
//!   somebody else's affiliate programme), counts the click, and lets the
//!   destination change without touching every post that links to it.
//!
//! This module is the trust boundary for both. Every form is rebuilt field
//! by field ([`AffiliateInput`], [`ApplicationInput`], [`LinkInput`],
//! [`CreativeInput`]); codes and slugs are reduced to `[a-z0-9-]`; link
//! targets must be absolute http(s); money is whole cents and rates are
//! hundredths of a percent, clamped. [`commission`] is the one place a
//! commission is worked out, and [`Tracking`] the one place the cookie is
//! read, so the store, the member hook and the admin cannot disagree.
//!
//! No database and no HTTP here.

use crate::directory::{clean, clean_text, is_email, parse_price, safe_image, safe_url, slugify, slugify_ascii};

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

pub const SETTING_ENABLED: &str = "affiliates_enabled";
pub const SETTING_TITLE: &str = "affiliates_title";
pub const SETTING_INTRO: &str = "affiliates_intro";
pub const SETTING_TERMS: &str = "affiliates_terms";
pub const SETTING_BASE_PATH: &str = "affiliates_base_path";
pub const SETTING_PARAM: &str = "affiliates_param";
pub const SETTING_COOKIE_DAYS: &str = "affiliates_cookie_days";
pub const SETTING_CREDIT: &str = "affiliates_credit";
pub const SETTING_RATE_TYPE: &str = "affiliates_rate_type";
pub const SETTING_RATE: &str = "affiliates_rate";
pub const SETTING_SIGNUP: &str = "affiliates_signup_commission";
pub const SETTING_RECURRING: &str = "affiliates_recurring";
pub const SETTING_AUTO_APPROVE: &str = "affiliates_auto_approve";
pub const SETTING_AUTO_REFERRALS: &str = "affiliates_auto_approve_referrals";
pub const SETTING_MIN_PAYOUT: &str = "affiliates_min_payout";
pub const SETTING_NOTIFY_EMAIL: &str = "affiliates_notify_email";
pub const SETTING_LINKS: &str = "affiliates_links_enabled";
pub const SETTING_LINK_PREFIX: &str = "affiliates_link_prefix";

pub const DEFAULT_TITLE: &str = "Affiliate programme";
pub const DEFAULT_BASE: &str = "affiliates";
pub const DEFAULT_PARAM: &str = "ref";
pub const DEFAULT_PREFIX: &str = "go";
/// The cookie that remembers which affiliate sent a visitor.
pub const COOKIE: &str = "vuuut-aff";

/// First segments no affiliate address may take: the admin, the APIs and
/// the other tools' public roots.
const TAKEN_ROOTS: &[&str] = &[
    "ghost",
    "vuuut",
    "members",
    "content",
    "assets",
    "public",
    "p",
    "rss",
    "sitemap.xml",
    "robots.txt",
    "shop",
    "directory",
    "courses",
    "book",
    "events",
    "community",
    "network",
    "forums",
    "properties",
    "jobs",
    "institute",
    "podcast",
    "portfolio",
    "search",
    "tag",
    "author",
    "page",
    "email",
    "unsubscribe",
    "webmentions",
    "forms",
    "cookies",
];

/// Where the portal lives on the site; `affiliates` unless changed.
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
        if TAKEN_ROOTS.contains(&first) {
            return None;
        }
        Some(Paths { base: clean })
    }

    pub fn public_path(&self, internal: &str) -> String {
        if self.base == DEFAULT_BASE {
            return internal.into();
        }
        match internal.strip_prefix("/affiliates/") {
            Some(tail) => format!("/{}/{tail}", self.base),
            None if internal == "/affiliates" => format!("/{}", self.base),
            None => internal.into(),
        }
    }

    pub fn internal_path(&self, public: &str) -> Option<String> {
        if self.base == DEFAULT_BASE {
            return None;
        }
        let rest = public.strip_prefix('/')?.strip_prefix(self.base.as_str())?;
        if rest.is_empty() {
            return Some("/affiliates".into());
        }
        rest.strip_prefix('/').map(|tail| format!("/affiliates/{tail}"))
    }
}

/// A one-segment prefix for cloaked links (`go`, `recommends`, `out`).
pub fn link_prefix(raw: &str) -> Option<String> {
    let p = slugify_ascii(raw.trim().trim_matches('/'));
    (!p.is_empty() && p.len() <= 30 && !TAKEN_ROOTS.contains(&p.as_str()) && p != DEFAULT_BASE).then_some(p)
}

/// The query parameter that carries a code: letters, digits, `_`, `-`.
pub fn param_name(raw: &str) -> Option<String> {
    let p = raw.trim().to_ascii_lowercase();
    let ok = !p.is_empty() && p.len() <= 20 && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        // Names the site already uses for something else.
        && !matches!(p.as_str(), "q" | "page" | "token" | "action" | "r" | "ok" | "error" | "uuid" | "key" | "utm_source" | "utm_medium" | "utm_campaign");
    ok.then_some(p)
}

/// Which affiliate gets the sale when a visitor came through two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Credit {
    First,
    Last,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateType {
    Percentage,
    Flat,
}

impl RateType {
    pub fn key(self) -> &'static str {
        match self {
            RateType::Percentage => "percentage",
            RateType::Flat => "flat",
        }
    }
    pub fn from_key(k: &str) -> RateType {
        if k.trim().trim_matches('"') == "flat" {
            RateType::Flat
        } else {
            RateType::Percentage
        }
    }
}

/// A rate: hundredths of a percent, or cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate {
    pub kind: RateType,
    pub value: i64,
}

impl Rate {
    /// `"20"` as a percentage → 2000; `"12.50"` flat → 1250.
    pub fn parse(kind: RateType, raw: &str) -> Option<Rate> {
        let value = match kind {
            RateType::Percentage => crate::properties::parse_rate(raw).filter(|bp| *bp <= 10_000)?,
            RateType::Flat => parse_price(raw).filter(|c| *c <= 10_000_000)?,
        };
        Some(Rate { kind, value })
    }

    /// What the admin field shows: `20`, `12.5`, `12.50`.
    pub fn input(self) -> String {
        match self.kind {
            RateType::Percentage => crate::properties::rate_label(self.value),
            RateType::Flat => format!("{}.{:02}", self.value / 100, self.value % 100),
        }
    }

    /// `20%` or `$12.50`.
    pub fn label(self, currency: &str) -> String {
        match self.kind {
            RateType::Percentage => format!("{}%", crate::properties::rate_label(self.value)),
            RateType::Flat => format!("{} per sale", amount(self.value, currency)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub title: String,
    pub intro: String,
    pub terms: String,
    pub paths: Paths,
    pub param: String,
    pub cookie_days: i64,
    pub credit: Credit,
    pub rate: Rate,
    /// A flat amount for every new member an affiliate brings in.
    pub signup_cents: i64,
    /// Commission on every payment a referred member makes.
    pub recurring: bool,
    /// New affiliates are approved without review.
    pub auto_approve: bool,
    /// New referrals go straight to "unpaid" (owed) without review.
    pub auto_approve_referrals: bool,
    pub min_payout_cents: i64,
    pub notify_email: String,
    pub links: bool,
    pub link_prefix: String,
    pub currency: String,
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
        let kind = RateType::from_key(&raw(SETTING_RATE_TYPE).unwrap_or_default());
        Settings {
            enabled: flag(SETTING_ENABLED, false),
            title: if title.is_empty() { DEFAULT_TITLE.into() } else { title },
            intro: clean(&raw(SETTING_INTRO).unwrap_or_default(), 600),
            terms: clean_text(&raw(SETTING_TERMS).unwrap_or_default(), 20_000),
            paths: Paths::read(&get),
            param: raw(SETTING_PARAM).and_then(|p| param_name(&p)).unwrap_or_else(|| DEFAULT_PARAM.into()),
            cookie_days: raw(SETTING_COOKIE_DAYS)
                .and_then(|v| v.parse::<i64>().ok())
                .map(|n| n.clamp(1, 365))
                .unwrap_or(30),
            credit: if raw(SETTING_CREDIT).as_deref() == Some("first") { Credit::First } else { Credit::Last },
            rate: Rate::parse(kind, &raw(SETTING_RATE).unwrap_or_default())
                .unwrap_or(Rate { kind: RateType::Percentage, value: 2000 }),
            signup_cents: raw(SETTING_SIGNUP).and_then(|v| parse_price(&v)).unwrap_or(0),
            recurring: flag(SETTING_RECURRING, false),
            auto_approve: flag(SETTING_AUTO_APPROVE, false),
            auto_approve_referrals: flag(SETTING_AUTO_REFERRALS, false),
            min_payout_cents: raw(SETTING_MIN_PAYOUT).and_then(|v| parse_price(&v)).unwrap_or(5000),
            notify_email: raw(SETTING_NOTIFY_EMAIL).filter(|e| is_email(e)).unwrap_or_default(),
            links: flag(SETTING_LINKS, true),
            link_prefix: raw(SETTING_LINK_PREFIX)
                .and_then(|p| link_prefix(&p))
                .unwrap_or_else(|| DEFAULT_PREFIX.into()),
            currency: crate::currency::preferred(&get),
        }
    }
}

// ---------------------------------------------------------------------------
// money
// ---------------------------------------------------------------------------

pub fn amount(cents: i64, currency: &str) -> String {
    let neg = cents < 0;
    let s = crate::properties::amount(cents.abs(), currency);
    if neg {
        format!("−{s}")
    } else {
        s
    }
}

/// What an affiliate earns on a sale of `amount_cents`: a share of it,
/// rounded down to the cent, or a flat amount — never more than the sale.
pub fn commission(amount_cents: i64, rate: Rate) -> i64 {
    if amount_cents <= 0 {
        return 0;
    }
    match rate.kind {
        RateType::Percentage => amount_cents.saturating_mul(rate.value.clamp(0, 10_000)) / 10_000,
        RateType::Flat => rate.value.clamp(0, amount_cents),
    }
}

// ---------------------------------------------------------------------------
// affiliates
// ---------------------------------------------------------------------------

pub const STATUSES: &[(&str, &str)] =
    &[("pending", "Waiting for review"), ("active", "Active"), ("inactive", "Inactive"), ("rejected", "Rejected")];

pub fn status(k: &str) -> &'static str {
    STATUSES.iter().find(|s| s.0 == k.trim()).map(|s| s.0).unwrap_or("pending")
}

pub const REFERRAL_STATUSES: &[(&str, &str)] =
    &[("pending", "Pending"), ("unpaid", "Unpaid"), ("paid", "Paid"), ("rejected", "Rejected")];

pub fn referral_status(k: &str) -> &'static str {
    REFERRAL_STATUSES.iter().find(|s| s.0 == k.trim()).map(|s| s.0).unwrap_or("pending")
}

pub const KINDS: &[(&str, &str)] =
    &[("sale", "Sale"), ("signup", "Signup"), ("subscription", "Subscription"), ("manual", "Manual")];

pub fn kind_label(k: &str) -> &'static str {
    KINDS.iter().find(|s| s.0 == k).map(|s| s.1).unwrap_or("Referral")
}

/// A referral code: what goes after `?ref=`. 2–40 of `[a-z0-9-]`.
pub fn code(raw: &str) -> Option<String> {
    let c: String = slugify_ascii(raw).chars().take(40).collect::<String>().trim_matches('-').to_string();
    (c.len() >= 2).then_some(c)
}

/// The admin's affiliate form.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AffiliateInput {
    pub name: String,
    pub email: String,
    pub code: String,
    pub status: String,
    /// `None`: the programme's rate.
    pub rate: Option<Rate>,
    pub payment_email: String,
    pub website: String,
    pub promotion: String,
    pub notes: String,
}

impl AffiliateInput {
    pub fn from_form(pairs: &[(String, String)]) -> Result<AffiliateInput, String> {
        let get = |k: &str| pairs.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str()).unwrap_or("");
        let name = clean(get("name"), 120);
        if name.chars().count() < 2 {
            return Err("Give the affiliate a name.".into());
        }
        let email = clean(get("email"), 191).to_lowercase();
        if !is_email(&email) {
            return Err("Give the affiliate's email address — it is how they sign in.".into());
        }
        let code = code(if get("code").trim().is_empty() { &name } else { get("code") })
            .ok_or("The referral code needs at least two letters or digits.")?;
        let rate = match get("rate_type") {
            "percentage" | "flat" => {
                let kind = RateType::from_key(get("rate_type"));
                Some(Rate::parse(kind, get("rate")).ok_or(match kind {
                    RateType::Percentage => "Enter a percentage between 0 and 100.",
                    RateType::Flat => "Enter the flat commission as an amount, like 15 or 12.50.",
                })?)
            }
            _ => None,
        };
        let payment_email = clean(get("payment_email"), 191);
        if !payment_email.is_empty() && !is_email(&payment_email) {
            return Err("The payment email does not look right.".into());
        }
        Ok(AffiliateInput {
            name,
            email,
            code,
            status: status(get("status")).into(),
            rate,
            payment_email,
            website: safe_url(get("website")).ok_or("The website must start with https://.")?,
            promotion: clean_text(get("promotion"), 2000),
            notes: clean_text(get("notes"), 4000),
        })
    }
}

/// What a member sends to join the programme.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ApplicationInput {
    pub website: String,
    pub promotion: String,
    pub payment_email: String,
    pub code: Option<String>,
}

impl ApplicationInput {
    pub fn from_form(get: impl Fn(&str) -> Option<String>, terms_required: bool) -> Result<ApplicationInput, String> {
        let g = |k: &str| get(k).unwrap_or_default();
        if terms_required && !matches!(g("terms").as_str(), "1" | "on" | "true") {
            return Err("Please accept the programme's terms.".into());
        }
        let payment_email = clean(&g("payment_email"), 191);
        if !payment_email.is_empty() && !is_email(&payment_email) {
            return Err("Your payment email does not look right.".into());
        }
        let promotion = clean_text(&g("promotion"), 2000);
        if promotion.chars().count() < 10 {
            return Err("Tell us a little about how you'll promote us.".into());
        }
        let wanted = g("code");
        Ok(ApplicationInput {
            website: safe_url(&g("website")).ok_or("Your website must start with https://.")?,
            promotion,
            payment_email,
            code: if wanted.trim().is_empty() {
                None
            } else {
                Some(code(&wanted).ok_or("Your code needs at least two letters or digits.")?)
            },
        })
    }
}

// ---------------------------------------------------------------------------
// tracking
// ---------------------------------------------------------------------------

/// What the affiliate cookie says: which affiliate, which visit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tracking {
    pub affiliate_id: String,
    pub visit_id: String,
}

impl Tracking {
    pub fn encode(&self) -> String {
        format!("{}.{}", self.affiliate_id, self.visit_id)
    }
    /// Only two object ids, so a forged cookie can at most name an
    /// affiliate (which a click on their link would have done anyway).
    pub fn decode(raw: &str) -> Option<Tracking> {
        let (a, v) = raw.trim().split_once('.')?;
        (crate::ids::is_objectid(a) && crate::ids::is_objectid(v))
            .then(|| Tracking { affiliate_id: a.into(), visit_id: v.into() })
    }
    /// The cookie's value from a `Cookie` header.
    pub fn from_cookie_header(header: &str) -> Option<Tracking> {
        header
            .split(';')
            .filter_map(|p| p.trim().split_once('='))
            .find(|(k, _)| *k == COOKIE)
            .and_then(|(_, v)| Tracking::decode(v))
    }
}

/// Crawlers, link previews and monitors: their "visits" are not people.
pub fn is_bot(user_agent: &str) -> bool {
    let ua = user_agent.to_ascii_lowercase();
    ua.is_empty()
        || [
            "bot",
            "crawl",
            "spider",
            "slurp",
            "preview",
            "facebookexternalhit",
            "embedly",
            "curl/",
            "wget",
            "python-requests",
            "headless",
            "monitor",
            "lighthouse",
        ]
        .iter()
        .any(|b| ua.contains(b))
}

/// A visitor's address, hashed with the site's own salt — enough to spot
/// one person clicking a link a hundred times, never the address itself.
pub fn ip_hash(ip: &str, salt: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(format!("{salt}|{ip}").as_bytes()))[..32].to_string()
}

/// `url` with `param=code` set (replacing one already there), for the
/// portal's link generator. Only this site's own addresses.
pub fn referral_url(url: &str, site: &str, param: &str, code: &str) -> Option<String> {
    let site = site.trim_end_matches('/');
    let u = url.trim();
    let u = if u.is_empty() {
        format!("{site}/")
    } else if u.starts_with('/') && !u.starts_with("//") {
        format!("{site}{u}")
    } else {
        u.to_string()
    };
    if !(u == site || u.starts_with(&format!("{site}/")) || u.starts_with(&format!("{site}?")))
        || u.chars().any(|c| c.is_whitespace() || matches!(c, '"' | '<' | '>'))
    {
        return None;
    }
    let (base, frag) =
        u.split_once('#').map(|(a, b)| (a.to_string(), format!("#{b}"))).unwrap_or((u.clone(), String::new()));
    let (path, query) =
        base.split_once('?').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((base.clone(), String::new()));
    let mut pairs: Vec<String> =
        query.split('&').filter(|p| !p.is_empty() && p.split('=').next() != Some(param)).map(str::to_string).collect();
    pairs.push(format!("{param}={code}"));
    Some(format!("{path}?{}{frag}", pairs.join("&")))
}

// ---------------------------------------------------------------------------
// cloaked links
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LinkInput {
    pub slug: String,
    pub title: String,
    pub target_url: String,
    pub redirect: i64,
    pub nofollow: bool,
    pub sponsored: bool,
    pub forward_params: bool,
    pub category: String,
    pub notes: String,
    pub status: String,
}

impl LinkInput {
    pub fn from_form(pairs: &[(String, String)]) -> Result<LinkInput, String> {
        let get = |k: &str| pairs.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str()).unwrap_or("");
        let on = |k: &str| matches!(get(k), "1" | "on" | "true");
        let target = clean(get("target_url"), 1000);
        let lower = target.to_ascii_lowercase();
        if !(lower.starts_with("https://") || lower.starts_with("http://"))
            || target.len() < 12
            || target.chars().any(|c| c.is_whitespace() || matches!(c, '"' | '<' | '>' | '\\'))
        {
            return Err("The destination must be a full address starting with https://.".into());
        }
        let title = clean(get("title"), 160);
        let slug_src = if get("slug").trim().is_empty() { title.as_str() } else { get("slug") };
        let slug: String = slugify(slug_src).chars().take(100).collect::<String>().trim_matches('-').to_string();
        if slug.is_empty() {
            return Err("Give the link an address (or a title to make one from).".into());
        }
        Ok(LinkInput {
            slug,
            title,
            target_url: target,
            redirect: match get("redirect").trim() {
                "301" => 301,
                "302" => 302,
                _ => 307,
            },
            nofollow: on("nofollow"),
            sponsored: on("sponsored"),
            forward_params: on("forward_params"),
            category: clean(get("category"), 80),
            notes: clean(get("notes"), 500),
            status: if get("status") == "disabled" { "disabled".into() } else { "active".into() },
        })
    }
}

/// Where a click goes: the target, with the visitor's query string added
/// when the link forwards it (the target's own parameters win).
pub fn destination(target: &str, forward: bool, visitor_query: Option<&str>) -> String {
    let q = match visitor_query.filter(|q| forward && !q.is_empty()) {
        Some(q) => q,
        None => return target.to_string(),
    };
    let (base, frag) = target
        .split_once('#')
        .map(|(a, b)| (a.to_string(), format!("#{b}")))
        .unwrap_or((target.to_string(), String::new()));
    let existing: Vec<&str> = base
        .split_once('?')
        .map(|(_, qs)| qs.split('&').filter_map(|p| p.split('=').next()).collect())
        .unwrap_or_default();
    let extra: Vec<&str> =
        q.split('&').filter(|p| !p.is_empty() && !existing.contains(&p.split('=').next().unwrap_or(""))).collect();
    if extra.is_empty() {
        return target.to_string();
    }
    let joiner = if base.contains('?') { '&' } else { '?' };
    format!("{base}{joiner}{}{frag}", extra.join("&"))
}

// ---------------------------------------------------------------------------
// creatives
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CreativeInput {
    pub name: String,
    pub kind: String,
    pub image: String,
    pub text: String,
    pub url: String,
    pub status: String,
}

impl CreativeInput {
    pub fn from_form(pairs: &[(String, String)]) -> Result<CreativeInput, String> {
        let get = |k: &str| pairs.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str()).unwrap_or("");
        let name = clean(get("name"), 120);
        if name.is_empty() {
            return Err("Give the creative a name.".into());
        }
        let kind = if get("kind") == "text" { "text" } else { "image" };
        let image = safe_image(get("image")).ok_or("The image must be an https:// or /content/images/ address.")?;
        if kind == "image" && image.is_empty() {
            return Err("An image creative needs an image.".into());
        }
        let url = clean(get("url"), 500);
        if !url.is_empty() && !url.starts_with('/') && safe_url(&url).filter(|u| !u.is_empty()).is_none() {
            return Err("The landing page must be a path on this site or an https:// address.".into());
        }
        Ok(CreativeInput {
            name,
            kind: kind.into(),
            image,
            text: clean_text(get("text"), 1000),
            url,
            status: if get("status") == "hidden" { "hidden".into() } else { "active".into() },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commissions_are_a_share_or_a_flat_amount_never_more_than_the_sale() {
        let pct = Rate::parse(RateType::Percentage, "20").unwrap();
        assert_eq!(pct.value, 2000);
        assert_eq!(commission(12_345, pct), 2_469);
        assert_eq!(commission(0, pct), 0);
        assert_eq!(commission(-500, pct), 0);
        let flat = Rate::parse(RateType::Flat, "15").unwrap();
        assert_eq!(commission(10_000, flat), 1_500);
        assert_eq!(commission(900, flat), 900, "never more than the sale");
        assert!(Rate::parse(RateType::Percentage, "150").is_none());
        assert!(Rate::parse(RateType::Percentage, "abc").is_none());
        assert_eq!(pct.label("USD"), "20%");
        assert_eq!(Rate::parse(RateType::Percentage, "12.5").unwrap().input(), "12.5");
    }

    #[test]
    fn the_cookie_names_two_ids_or_nothing() {
        let t =
            Tracking { affiliate_id: "0123456789abcdef01234567".into(), visit_id: "76543210fedcba9876543210".into() };
        assert_eq!(Tracking::decode(&t.encode()), Some(t.clone()));
        assert_eq!(Tracking::from_cookie_header(&format!("a=b; {COOKIE}={}; c=d", t.encode())), Some(t));
        assert!(Tracking::decode("'; DROP TABLE affiliates; --.x").is_none());
        assert!(Tracking::decode("abc").is_none());
    }

    #[test]
    fn codes_slugs_and_params_are_reduced_to_safe_characters() {
        assert_eq!(code("Jane Doe!").as_deref(), Some("jane-doe"));
        assert_eq!(code("<script>").as_deref(), Some("script"));
        assert!(code("!").is_none());
        assert_eq!(param_name("Aff").as_deref(), Some("aff"));
        assert!(param_name("q").is_none() && param_name("a b").is_none() && param_name("").is_none());
        assert_eq!(link_prefix("/Recommends/").as_deref(), Some("recommends"));
        assert!(link_prefix("ghost").is_none() && link_prefix("shop").is_none());
    }

    #[test]
    fn a_referral_url_stays_on_this_site_and_replaces_an_old_code() {
        let site = "https://example.com";
        assert_eq!(referral_url("", site, "ref", "jane").as_deref(), Some("https://example.com/?ref=jane"));
        assert_eq!(
            referral_url("/shop/?ref=old&x=1#top", site, "ref", "jane").as_deref(),
            Some("https://example.com/shop/?x=1&ref=jane#top")
        );
        assert!(referral_url("https://evil.example/", site, "ref", "jane").is_none());
        assert!(referral_url("https://example.com.evil.example/", site, "ref", "jane").is_none());
        assert!(referral_url("//evil.example/", site, "ref", "jane").is_none());
    }

    #[test]
    fn a_cloaked_link_needs_a_real_destination() {
        let p = |v: &[(&str, &str)]| v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
        assert!(LinkInput::from_form(&p(&[("target_url", "javascript:alert(1)"), ("slug", "x")])).is_err());
        assert!(LinkInput::from_form(&p(&[("target_url", "/local"), ("slug", "x")])).is_err());
        let l = LinkInput::from_form(&p(&[
            ("target_url", "https://shop.example/p?aff=9"),
            ("title", "Best Camera!"),
            ("redirect", "999"),
        ]))
        .unwrap();
        assert_eq!((l.slug.as_str(), l.redirect), ("best-camera", 307));
        assert_eq!(
            destination("https://shop.example/p?aff=9", true, Some("utm_source=x&aff=evil")),
            "https://shop.example/p?aff=9&utm_source=x"
        );
        assert_eq!(destination("https://shop.example/p", false, Some("a=1")), "https://shop.example/p");
    }

    #[test]
    fn bots_do_not_count_as_visits() {
        assert!(is_bot("Googlebot/2.1"));
        assert!(is_bot(""));
        assert!(is_bot("facebookexternalhit/1.1"));
        assert!(!is_bot("Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15 Safari/605.1.15"));
    }

    #[test]
    fn an_application_needs_terms_and_a_word_on_promotion() {
        let get = |terms: &'static str| {
            move |k: &str| {
                Some(
                    match k {
                        "terms" => terms,
                        "promotion" => "I write a camera blog.",
                        "website" => "https://jane.example",
                        _ => return None,
                    }
                    .to_string(),
                )
            }
        };
        assert!(ApplicationInput::from_form(get(""), true).is_err());
        assert!(ApplicationInput::from_form(get("1"), true).is_ok());
        assert!(ApplicationInput::from_form(get(""), false).is_ok());
    }

    #[test]
    fn the_portal_cannot_move_onto_another_tools_address() {
        assert_eq!(Paths::new("partners").unwrap().public_path("/affiliates/x/"), "/partners/x/");
        assert!(Paths::new("shop").is_none() && Paths::new("ghost").is_none());
    }
}
