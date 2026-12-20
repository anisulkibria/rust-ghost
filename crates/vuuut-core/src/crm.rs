//! Tools → CRM & Marketing Automation: the rules.
//!
//! Pure: no database, no HTTP. The lifecycle stages, the deal pipeline and
//! the scoring table (both editable, stored as JSON in `crm_config`), the
//! timeline's event kinds, the journey model (one trigger, a list of steps)
//! and the segment model (rules over contact fields).
//!
//! Everything read back from JSON is passed through a `normalize` here, so a
//! hand-edited or out-of-date row can never put an unknown stage, an unbounded
//! wait or an unknown field in front of the engine or the SQL compiler.

use crate::directory::{clean, clean_text, is_email};
use serde::{Deserialize, Serialize};

pub const MAX_NAME: usize = 191;
pub const MAX_TAGS: usize = 500;
pub const MAX_BODY: usize = 20_000;
pub const MAX_STEPS: usize = 40;
pub const MAX_RULES: usize = 20;

// ---------------------------------------------------------------------------
// lifecycle stages
// ---------------------------------------------------------------------------

/// key, label, tint. In funnel order: a contact moves rightwards.
pub const STAGES: &[(&str, &str, &str)] = &[
    ("subscriber", "Subscriber", "slate"),
    ("lead", "Lead", "blue"),
    ("mql", "Marketing qualified", "teal"),
    ("sql", "Sales qualified", "purple"),
    ("opportunity", "Opportunity", "amber"),
    ("customer", "Customer", "green"),
    ("evangelist", "Evangelist", "pink"),
    ("other", "Other", "slate"),
];

pub fn stage_key(raw: &str) -> Option<&'static str> {
    STAGES.iter().find(|(k, _, _)| *k == raw.trim()).map(|(k, _, _)| *k)
}

pub fn stage_label(key: &str) -> &'static str {
    STAGES.iter().find(|(k, _, _)| *k == key).map(|(_, l, _)| *l).unwrap_or("Other")
}

pub fn stage_tint(key: &str) -> &'static str {
    STAGES.iter().find(|(k, _, _)| *k == key).map(|(_, _, t)| *t).unwrap_or("slate")
}

pub fn stage_rank(key: &str) -> usize {
    // "other" ranks below everything so it never counts as a promotion.
    match key {
        "other" => 0,
        _ => STAGES.iter().position(|(k, _, _)| *k == key).map(|p| p + 1).unwrap_or(0),
    }
}

/// Automatic stage changes only ever move a contact forward: an order makes a
/// lead a customer, but a newsletter signup never makes a customer a
/// subscriber again. Staff can set any stage by hand.
pub fn promote(current: &str, to: &str) -> Option<&'static str> {
    let to = stage_key(to)?;
    (stage_rank(to) > stage_rank(current)).then_some(to)
}

// ---------------------------------------------------------------------------
// timeline event kinds
// ---------------------------------------------------------------------------

/// key, label, icon, default points, the stage it promotes to (if any).
/// The first block is read from other tools' tables; the second is written by
/// the CRM itself.
pub const EVENT_KINDS: &[(&str, &str, &str, i64, &str)] = &[
    ("member_signup", "Became a member", "person", 10, "subscriber"),
    ("member_paid", "Became a paid member", "card", 40, "customer"),
    ("form_submitted", "Submitted a form", "form", 15, "lead"),
    ("popup_lead", "Signed up through a popup", "campaign", 10, "lead"),
    ("order_placed", "Placed an order", "bag", 40, "customer"),
    ("booking_made", "Made a booking", "calendar", 20, "lead"),
    ("event_registered", "Registered for an event", "event", 15, "lead"),
    ("enquiry", "Sent an enquiry", "mail", 25, "lead"),
    ("course_enrolled", "Enrolled in a course", "school", 15, ""),
    ("email_opened", "Opened a newsletter", "eye", 2, ""),
    ("comment", "Commented", "comment", 5, ""),
    // written by the CRM
    ("contact_created", "Added to the CRM", "add", 0, ""),
    ("stage_changed", "Lifecycle stage changed", "trending", 0, ""),
    ("tag_added", "Tagged", "sell", 0, ""),
    ("deal_created", "Deal created", "work", 0, ""),
    ("deal_won", "Deal won", "star", 0, ""),
    ("deal_lost", "Deal lost", "close", 0, ""),
    ("email_sent", "Sent a journey email", "send", 0, ""),
    ("unsubscribed", "Unsubscribed from marketing email", "hide", 0, ""),
];

pub fn event_label(kind: &str) -> &'static str {
    EVENT_KINDS.iter().find(|e| e.0 == kind).map(|e| e.1).unwrap_or("Activity")
}

pub fn event_icon(kind: &str) -> &'static str {
    EVENT_KINDS.iter().find(|e| e.0 == kind).map(|e| e.2).unwrap_or("history")
}

pub fn event_promotes_to(kind: &str) -> Option<&'static str> {
    EVENT_KINDS.iter().find(|e| e.0 == kind).map(|e| e.4).filter(|s| !s.is_empty())
}

/// The kinds a person scores for — the ones from outside the CRM.
pub fn scorable_kinds() -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str, i64, &'static str)>
{
    EVENT_KINDS.iter().take_while(|e| e.0 != "contact_created")
}

/// Kinds a journey can start from.
pub fn trigger_kinds() -> Vec<(&'static str, &'static str)> {
    EVENT_KINDS.iter().filter(|e| !matches!(e.0, "email_sent" | "unsubscribed")).map(|e| (e.0, e.1)).collect()
}

// ---------------------------------------------------------------------------
// config: pipeline + scoring
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PipelineStage {
    pub key: String,
    pub label: String,
    /// Win probability 0–100, for the weighted forecast.
    #[serde(default)]
    pub probability: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Config {
    #[serde(default)]
    pub pipeline: Vec<PipelineStage>,
    /// event kind → points. Missing kinds use the default.
    #[serde(default)]
    pub scoring: std::collections::BTreeMap<String, i64>,
    #[serde(default = "default_currency")]
    pub currency: String,
    /// A contact reaching this score is promoted to "Marketing qualified".
    #[serde(default = "default_mql")]
    pub mql_score: i64,
    /// Sender name on journey emails; empty = the site title.
    #[serde(default)]
    pub from_name: String,
}

fn default_currency() -> String {
    "USD".into()
}
fn default_mql() -> i64 {
    50
}

impl Default for Config {
    fn default() -> Self {
        Config {
            pipeline: default_pipeline(),
            scoring: Default::default(),
            currency: default_currency(),
            mql_score: default_mql(),
            from_name: String::new(),
        }
    }
}

pub fn default_pipeline() -> Vec<PipelineStage> {
    [
        ("new", "New", 10),
        ("qualified", "Qualified", 25),
        ("proposal", "Proposal", 50),
        ("negotiation", "Negotiation", 75),
        ("commit", "Commit", 90),
    ]
    .iter()
    .map(|(k, l, p)| PipelineStage { key: (*k).into(), label: (*l).into(), probability: *p })
    .collect()
}

impl Config {
    pub fn from_json(raw: &str) -> Config {
        serde_json::from_str::<Config>(raw).map(Config::normalize).unwrap_or_default()
    }

    pub fn normalize(mut self) -> Config {
        let mut seen = std::collections::HashSet::new();
        self.pipeline = self
            .pipeline
            .into_iter()
            .filter_map(|s| {
                let label = clean(&s.label, 40);
                let key = slug_key(if s.key.trim().is_empty() { &label } else { &s.key });
                (!label.is_empty() && !key.is_empty() && seen.insert(key.clone())).then(|| PipelineStage {
                    key,
                    label,
                    probability: s.probability.clamp(0, 100),
                })
            })
            .take(12)
            .collect();
        if self.pipeline.is_empty() {
            self.pipeline = default_pipeline();
        }
        self.scoring.retain(|k, v| {
            *v = (*v).clamp(-100, 1000);
            scorable_kinds().any(|e| e.0 == k)
        });
        self.currency = {
            let c = self.currency.trim().to_ascii_uppercase();
            if c.len() == 3 && c.chars().all(|ch| ch.is_ascii_alphabetic()) {
                c
            } else {
                default_currency()
            }
        };
        self.mql_score = self.mql_score.clamp(0, 100_000);
        self.from_name = clean(&self.from_name, 80);
        self
    }

    pub fn points(&self, kind: &str) -> i64 {
        self.scoring
            .get(kind)
            .copied()
            .unwrap_or_else(|| EVENT_KINDS.iter().find(|e| e.0 == kind).map(|e| e.3).unwrap_or(0))
    }

    pub fn stage(&self, key: &str) -> Option<&PipelineStage> {
        self.pipeline.iter().find(|s| s.key == key)
    }

    pub fn first_stage(&self) -> &str {
        &self.pipeline[0].key
    }
}

/// `"Needs Analysis!"` → `needs_analysis`.
pub fn slug_key(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.trim().to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    out.trim_end_matches('_').chars().take(40).collect()
}

// ---------------------------------------------------------------------------
// contacts
// ---------------------------------------------------------------------------

pub fn normalize_email(raw: &str) -> Option<String> {
    let e = raw.trim().to_lowercase();
    (e.len() <= 191 && is_email(&e)).then_some(e)
}

/// `"VIP, Webinar 2026 ,vip"` → `"vip,webinar 2026"`.
pub fn normalize_tags(raw: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for t in raw.split(',') {
        let t = clean(&t.to_lowercase(), 40);
        if !t.is_empty() && !out.contains(&t) {
            out.push(t);
        }
    }
    let mut joined = out.join(",");
    while joined.len() > MAX_TAGS {
        out.pop();
        joined = out.join(",");
    }
    joined
}

pub fn tag_list(tags: &str) -> Vec<&str> {
    tags.split(',').map(str::trim).filter(|t| !t.is_empty()).collect()
}

pub fn add_tag(tags: &str, tag: &str) -> String {
    normalize_tags(&format!("{tags},{tag}"))
}

pub fn remove_tag(tags: &str, tag: &str) -> String {
    let tag = tag.trim().to_lowercase();
    normalize_tags(&tag_list(tags).into_iter().filter(|t| *t != tag).collect::<Vec<_>>().join(","))
}

pub fn has_tag(tags: &str, tag: &str) -> bool {
    let tag = tag.trim().to_lowercase();
    tag_list(tags).contains(&tag.as_str())
}

pub fn first_name(name: &str, email: &str) -> String {
    name.split_whitespace()
        .next()
        .map(str::to_string)
        .unwrap_or_else(|| email.split('@').next().unwrap_or("").to_string())
}

pub fn initials(name: &str, email: &str) -> String {
    let src = if name.trim().is_empty() { email } else { name };
    let mut out: String = src.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect();
    if out.is_empty() {
        out = "?".into();
    }
    out.to_uppercase()
}

/// A stable tint per contact so an avatar keeps its colour.
pub fn tint_for(seed: &str) -> &'static str {
    const T: &[&str] = &["blue", "teal", "purple", "amber", "green", "pink"];
    let n = seed.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    T[(n as usize) % T.len()]
}

pub fn email_domain(email: &str) -> Option<&str> {
    const FREE: &[&str] = &[
        "gmail.com",
        "googlemail.com",
        "yahoo.com",
        "hotmail.com",
        "outlook.com",
        "live.com",
        "icloud.com",
        "me.com",
        "aol.com",
        "proton.me",
        "protonmail.com",
        "gmx.com",
        "yandex.com",
        "mail.com",
        "example.com",
    ];
    let d = email.rsplit_once('@')?.1;
    (!FREE.contains(&d)).then_some(d)
}

pub fn money(cents: i64, currency: &str) -> String {
    let symbol = crate::ecom::symbol(currency);
    let whole = cents.abs() / 100;
    let frac = cents.abs() % 100;
    let mut digits = whole.to_string();
    let mut grouped = String::new();
    while digits.len() > 3 {
        let tail = digits.split_off(digits.len() - 3);
        grouped = format!(",{tail}{grouped}");
    }
    grouped = format!("{digits}{grouped}");
    let sign = if cents < 0 { "-" } else { "" };
    if frac == 0 {
        format!("{sign}{symbol}{grouped}")
    } else {
        format!("{sign}{symbol}{grouped}.{frac:02}")
    }
}

/// `"1,250.50"` / `"$1250"` → 125050.
pub fn parse_money(raw: &str) -> i64 {
    let cleaned: String = raw.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    let mut parts = cleaned.splitn(2, '.');
    let whole: i64 = parts.next().and_then(|w| w.parse().ok()).unwrap_or(0);
    let frac: i64 =
        parts.next().map(|f| format!("{:0<2}", &f[..f.len().min(2)])).and_then(|f| f.parse().ok()).unwrap_or(0);
    (whole.min(1_000_000_000_000) * 100 + frac).max(0)
}

// ---------------------------------------------------------------------------
// activities
// ---------------------------------------------------------------------------

pub const ACTIVITY_KINDS: &[(&str, &str, &str)] = &[
    ("note", "Note", "notes"),
    ("call", "Call", "mic"),
    ("meeting", "Meeting", "calendar"),
    ("email", "Email", "mail"),
    ("task", "Task", "check"),
];

pub fn activity_kind(raw: &str) -> Option<&'static str> {
    ACTIVITY_KINDS.iter().find(|(k, _, _)| *k == raw).map(|(k, _, _)| *k)
}

pub fn activity_label(kind: &str) -> &'static str {
    ACTIVITY_KINDS.iter().find(|(k, _, _)| *k == kind).map(|(_, l, _)| *l).unwrap_or("Note")
}

pub fn activity_icon(kind: &str) -> &'static str {
    ACTIVITY_KINDS.iter().find(|(k, _, _)| *k == kind).map(|(_, _, i)| *i).unwrap_or("notes")
}

// ---------------------------------------------------------------------------
// segments
// ---------------------------------------------------------------------------

/// field key, label, kind (text | number | stage | tag | days | bool | owner).
pub const SEGMENT_FIELDS: &[(&str, &str, &str)] = &[
    ("stage", "Lifecycle stage", "stage"),
    ("tag", "Tag", "tag"),
    ("score", "Lead score", "number"),
    ("source", "Source", "text"),
    ("email", "Email", "text"),
    ("name", "Name", "text"),
    ("company", "Company", "text"),
    ("country", "Country", "text"),
    ("owner", "Owner", "owner"),
    ("member", "Is a member", "bool"),
    ("unsubscribed", "Unsubscribed", "bool"),
    ("open_deal", "Has an open deal", "bool"),
    ("created_days", "Added in the last … days", "days"),
    ("active_days", "Active in the last … days", "days"),
    ("inactive_days", "No activity for … days", "days"),
    ("event", "Did (any time)", "event"),
];

/// op key, label, for which field kinds.
pub const SEGMENT_OPS: &[(&str, &str)] =
    &[("is", "is"), ("is_not", "is not"), ("contains", "contains"), ("gte", "at least"), ("lte", "at most")];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Rule {
    pub field: String,
    #[serde(default)]
    pub op: String,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Segment {
    /// true = every rule must hold; false = any one.
    #[serde(default = "yes")]
    pub all: bool,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

fn yes() -> bool {
    true
}

impl Default for Segment {
    fn default() -> Self {
        Segment { all: true, rules: Vec::new() }
    }
}

pub fn field_kind(field: &str) -> Option<&'static str> {
    SEGMENT_FIELDS.iter().find(|f| f.0 == field).map(|f| f.2)
}

pub fn field_label(field: &str) -> &'static str {
    SEGMENT_FIELDS.iter().find(|f| f.0 == field).map(|f| f.1).unwrap_or("?")
}

/// Ops that make sense for a field kind; the first is the default.
pub fn ops_for(kind: &str) -> &'static [&'static str] {
    match kind {
        "number" => &["gte", "lte", "is"],
        "text" => &["contains", "is", "is_not"],
        "stage" | "tag" | "owner" | "event" => &["is", "is_not"],
        "days" => &["lte"],
        _ => &["is"],
    }
}

impl Segment {
    pub fn from_json(raw: &str) -> Segment {
        serde_json::from_str::<Segment>(raw).map(Segment::normalize).unwrap_or_default()
    }

    /// Drop rules naming an unknown field, fix ops to ones the field takes,
    /// and bound the values. What survives is safe to compile.
    pub fn normalize(mut self) -> Segment {
        self.rules = self
            .rules
            .into_iter()
            .filter_map(|r| {
                let kind = field_kind(&r.field)?;
                let ops = ops_for(kind);
                let op = if ops.contains(&r.op.as_str()) { r.op } else { ops[0].to_string() };
                let value = match kind {
                    "number" => r.value.trim().parse::<i64>().ok()?.clamp(-1_000_000, 1_000_000).to_string(),
                    "days" => r.value.trim().parse::<i64>().ok()?.clamp(1, 3650).to_string(),
                    "bool" => {
                        if matches!(r.value.as_str(), "no" | "false" | "0") {
                            "no".into()
                        } else {
                            "yes".into()
                        }
                    }
                    "stage" => stage_key(&r.value)?.to_string(),
                    "event" => EVENT_KINDS.iter().find(|e| e.0 == r.value)?.0.to_string(),
                    "tag" => clean(&r.value.to_lowercase(), 40),
                    _ => clean(&r.value, 120),
                };
                if value.is_empty() && kind != "owner" {
                    return None;
                }
                Some(Rule { field: r.field, op, value })
            })
            .take(MAX_RULES)
            .collect();
        self
    }

    pub fn describe(&self) -> String {
        if self.rules.is_empty() {
            return "Everyone".into();
        }
        let joiner = if self.all { " and " } else { " or " };
        self.rules
            .iter()
            .map(|r| {
                let kind = field_kind(&r.field).unwrap_or("text");
                let op = SEGMENT_OPS.iter().find(|o| o.0 == r.op).map(|o| o.1).unwrap_or("is");
                let value = match kind {
                    "stage" => stage_label(&r.value).to_string(),
                    "event" => event_label(&r.value).to_lowercase(),
                    "bool" => {
                        return format!(
                            "{} {}",
                            if r.value == "no" { "not" } else { "" },
                            field_label(&r.field).to_lowercase()
                        )
                        .trim()
                        .to_string()
                    }
                    "days" => return field_label(&r.field).replace('…', &r.value).to_lowercase(),
                    "owner" if r.value.is_empty() => "nobody".into(),
                    _ => r.value.clone(),
                };
                format!("{} {op} {value}", field_label(&r.field).to_lowercase())
            })
            .collect::<Vec<_>>()
            .join(joiner)
    }
}

// ---------------------------------------------------------------------------
// journeys
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Trigger {
    /// An event kind, or "manual" (only enrolled by hand or in bulk).
    #[serde(default)]
    pub kind: String,
    /// For stage_changed: the stage reached; for tag_added: the tag.
    /// Empty = any.
    #[serde(default)]
    pub detail: String,
    /// Only contacts in this segment enter.
    #[serde(default)]
    pub segment_id: String,
}

impl Trigger {
    pub fn normalize(mut self) -> Trigger {
        if self.kind != "manual" && !trigger_kinds().iter().any(|(k, _)| *k == self.kind) {
            self.kind = "manual".into();
        }
        self.detail = match self.kind.as_str() {
            "stage_changed" => stage_key(&self.detail).unwrap_or("").to_string(),
            "tag_added" => clean(&self.detail.to_lowercase(), 40),
            _ => String::new(),
        };
        self.segment_id = clean(&self.segment_id, 24);
        self
    }

    pub fn describe(&self) -> String {
        match self.kind.as_str() {
            "manual" => "Enrolled by hand".into(),
            "stage_changed" if !self.detail.is_empty() => format!("Becomes {}", stage_label(&self.detail)),
            "tag_added" if !self.detail.is_empty() => format!("Tagged “{}”", self.detail),
            k => event_label(k).to_string(),
        }
    }

    /// Does an event of `kind` with `detail` start this journey?
    pub fn matches(&self, kind: &str, detail: &str) -> bool {
        self.kind == kind && (self.detail.is_empty() || self.detail.eq_ignore_ascii_case(detail))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    Wait {
        amount: i64,
        unit: String,
    },
    Email {
        subject: String,
        body: String,
    },
    AddTag {
        tag: String,
    },
    RemoveTag {
        tag: String,
    },
    SetStage {
        stage: String,
    },
    AddScore {
        points: i64,
    },
    AssignOwner {
        owner_id: String,
    },
    CreateTask {
        title: String,
        due_days: i64,
    },
    CreateDeal {
        title: String,
        value_cents: i64,
    },
    NotifyOwner {
        subject: String,
        body: String,
    },
    /// Continue only if the contact matches; otherwise leave the journey.
    Condition {
        rule: Rule,
    },
}

pub const STEP_TYPES: &[(&str, &str, &str)] = &[
    ("wait", "Wait", "history"),
    ("email", "Send email", "send"),
    ("condition", "Only continue if…", "flow"),
    ("add_tag", "Add tag", "sell"),
    ("remove_tag", "Remove tag", "sell"),
    ("set_stage", "Set lifecycle stage", "trending"),
    ("add_score", "Add to lead score", "star"),
    ("assign_owner", "Assign owner", "person"),
    ("create_task", "Create task", "check"),
    ("create_deal", "Create deal", "work"),
    ("notify_owner", "Notify the owner", "mail"),
];

impl Step {
    pub fn type_key(&self) -> &'static str {
        match self {
            Step::Wait { .. } => "wait",
            Step::Email { .. } => "email",
            Step::AddTag { .. } => "add_tag",
            Step::RemoveTag { .. } => "remove_tag",
            Step::SetStage { .. } => "set_stage",
            Step::AddScore { .. } => "add_score",
            Step::AssignOwner { .. } => "assign_owner",
            Step::CreateTask { .. } => "create_task",
            Step::CreateDeal { .. } => "create_deal",
            Step::NotifyOwner { .. } => "notify_owner",
            Step::Condition { .. } => "condition",
        }
    }

    /// A blank step of a type, for "add step".
    pub fn blank(kind: &str) -> Option<Step> {
        Some(match kind {
            "wait" => Step::Wait { amount: 1, unit: "days".into() },
            "email" => Step::Email { subject: "Hi {{first_name}}".into(), body: "Hi {{first_name}},\n\n".into() },
            "add_tag" => Step::AddTag { tag: String::new() },
            "remove_tag" => Step::RemoveTag { tag: String::new() },
            "set_stage" => Step::SetStage { stage: "mql".into() },
            "add_score" => Step::AddScore { points: 10 },
            "assign_owner" => Step::AssignOwner { owner_id: String::new() },
            "create_task" => Step::CreateTask { title: "Follow up with {{name}}".into(), due_days: 1 },
            "create_deal" => Step::CreateDeal { title: "{{name}}".into(), value_cents: 0 },
            "notify_owner" => Step::NotifyOwner {
                subject: "{{name}} needs attention".into(),
                body: "{{name}} ({{email}}) reached this step.".into(),
            },
            "condition" => {
                Step::Condition { rule: Rule { field: "score".into(), op: "gte".into(), value: "20".into() } }
            }
            _ => return None,
        })
    }

    pub fn normalize(self) -> Option<Step> {
        Some(match self {
            Step::Wait { amount, unit } => {
                let unit =
                    if matches!(unit.as_str(), "minutes" | "hours" | "days" | "weeks") { unit } else { "days".into() };
                Step::Wait { amount: amount.clamp(1, 365), unit }
            }
            Step::Email { subject, body } => {
                Step::Email { subject: clean(&subject, 200), body: clean_text(&body, MAX_BODY) }
            }
            Step::AddTag { tag } => Step::AddTag { tag: clean(&tag.to_lowercase(), 40) },
            Step::RemoveTag { tag } => Step::RemoveTag { tag: clean(&tag.to_lowercase(), 40) },
            Step::SetStage { stage } => Step::SetStage { stage: stage_key(&stage).unwrap_or("lead").into() },
            Step::AddScore { points } => Step::AddScore { points: points.clamp(-1000, 1000) },
            Step::AssignOwner { owner_id } => Step::AssignOwner { owner_id: clean(&owner_id, 24) },
            Step::CreateTask { title, due_days } => {
                Step::CreateTask { title: clean(&title, 200), due_days: due_days.clamp(0, 365) }
            }
            Step::CreateDeal { title, value_cents } => {
                Step::CreateDeal { title: clean(&title, 191), value_cents: value_cents.clamp(0, 100_000_000_000) }
            }
            Step::NotifyOwner { subject, body } => {
                Step::NotifyOwner { subject: clean(&subject, 200), body: clean_text(&body, 4000) }
            }
            Step::Condition { rule } => {
                let seg = Segment { all: true, rules: vec![rule] }.normalize();
                Step::Condition { rule: seg.rules.into_iter().next()? }
            }
        })
    }

    /// The step's delay before the *next* step, in seconds.
    pub fn delay_secs(&self) -> i64 {
        match self {
            Step::Wait { amount, unit } => {
                amount
                    * match unit.as_str() {
                        "minutes" => 60,
                        "hours" => 3600,
                        "weeks" => 7 * 86_400,
                        _ => 86_400,
                    }
            }
            _ => 0,
        }
    }

    pub fn summary(&self, cfg: &Config) -> String {
        match self {
            Step::Wait { amount, unit } => {
                let unit = if *amount == 1 { unit.trim_end_matches('s') } else { unit.as_str() };
                format!("Wait {amount} {unit}")
            }
            Step::Email { subject, .. } => format!("Email “{subject}”"),
            Step::AddTag { tag } => format!("Add tag “{tag}”"),
            Step::RemoveTag { tag } => format!("Remove tag “{tag}”"),
            Step::SetStage { stage } => format!("Set stage to {}", stage_label(stage)),
            Step::AddScore { points } => format!("{}{points} lead score", if *points >= 0 { "+" } else { "" }),
            Step::AssignOwner { owner_id } => {
                if owner_id.is_empty() {
                    "Assign owner (round robin)".into()
                } else {
                    "Assign owner".into()
                }
            }
            Step::CreateTask { title, due_days } => {
                format!("Task “{title}”, due in {due_days} day{}", if *due_days == 1 { "" } else { "s" })
            }
            Step::CreateDeal { title, value_cents } => {
                format!("Deal “{title}” · {}", money(*value_cents, &cfg.currency))
            }
            Step::NotifyOwner { subject, .. } => format!("Notify owner: “{subject}”"),
            Step::Condition { rule } => {
                format!("Only if {}", Segment { all: true, rules: vec![rule.clone()] }.describe())
            }
        }
    }
}

pub fn steps_from_json(raw: &str) -> Vec<Step> {
    serde_json::from_str::<Vec<serde_json::Value>>(raw)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| serde_json::from_value::<Step>(v).ok())
        .filter_map(Step::normalize)
        .take(MAX_STEPS)
        .collect()
}

pub fn trigger_from_json(raw: &str) -> Trigger {
    serde_json::from_str::<Trigger>(raw).unwrap_or_default().normalize()
}

// ---------------------------------------------------------------------------
// merge tags
// ---------------------------------------------------------------------------

pub struct MergeData<'a> {
    pub name: &'a str,
    pub email: &'a str,
    pub company: &'a str,
    pub site_title: &'a str,
    pub owner_name: &'a str,
}

/// Replace `{{first_name}}`, `{{name}}`, `{{email}}`, `{{company}}`,
/// `{{site_title}}`, `{{owner_name}}`. `{{first_name|there}}` falls back to
/// "there" when the contact has no name. Unknown tags are left out, never
/// left in for a reader to see.
pub fn merge(template: &str, d: &MergeData) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let inner = after[..end].trim();
        let (key, fallback) = inner.split_once('|').map(|(k, f)| (k.trim(), f.trim())).unwrap_or((inner, ""));
        let value = match key {
            "first_name" => {
                if d.name.trim().is_empty() {
                    String::new()
                } else {
                    first_name(d.name, d.email)
                }
            }
            "name" => d.name.trim().to_string(),
            "email" => d.email.to_string(),
            "company" => d.company.to_string(),
            "site_title" => d.site_title.to_string(),
            "owner_name" => d.owner_name.to_string(),
            _ => String::new(),
        };
        out.push_str(if value.is_empty() { fallback } else { &value });
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------
// CSV
// ---------------------------------------------------------------------------

/// RFC 4180-ish: commas (or semicolons, if the first line has more of them),
/// double-quoted fields with "" escapes, CRLF or LF. Blank lines dropped.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let text = text.trim_start_matches('\u{feff}');
    let first = text.lines().next().unwrap_or("");
    let sep = if first.matches(';').count() > first.matches(',').count() { ';' } else { ',' };
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if quoted {
            match ch {
                '"' if chars.peek() == Some(&'"') => {
                    field.push('"');
                    chars.next();
                }
                '"' => quoted = false,
                _ => field.push(ch),
            }
            continue;
        }
        match ch {
            '"' if field.is_empty() => quoted = true,
            c if c == sep => row.push(std::mem::take(&mut field)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                if row.iter().any(|f| !f.trim().is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            _ => field.push(ch),
        }
    }
    row.push(field);
    if row.iter().any(|f| !f.trim().is_empty()) {
        rows.push(row);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn promotion_only_moves_forward() {
        assert_eq!(promote("lead", "customer"), Some("customer"));
        assert_eq!(promote("customer", "subscriber"), None);
        assert_eq!(promote("customer", "customer"), None);
        assert_eq!(promote("other", "subscriber"), Some("subscriber"));
        assert_eq!(promote("lead", "nonsense"), None);
    }

    #[test]
    fn tags_are_normalized_deduplicated_and_bounded() {
        assert_eq!(normalize_tags(" VIP, Webinar 2026 ,vip,, "), "vip,webinar 2026");
        assert_eq!(add_tag("a,b", "B"), "a,b");
        assert_eq!(remove_tag("a,b,c", " B "), "a,c");
        assert!(has_tag("a,webinar", "Webinar"));
        assert!(
            normalize_tags(&"x".repeat(30).repeat(1).chars().chain(",".chars()).cycle().take(5000).collect::<String>())
                .len()
                <= MAX_TAGS
        );
    }

    #[test]
    fn config_normalizes_pipeline_and_scoring() {
        let c = Config::from_json(
            r#"{"pipeline":[{"key":"","label":"Needs Analysis!","probability":300},{"key":"x","label":""},{"key":"needs_analysis","label":"Dup"}],"scoring":{"order_placed":5000,"bogus":3},"currency":"eur"}"#,
        );
        assert_eq!(c.pipeline.len(), 1);
        assert_eq!(c.pipeline[0].key, "needs_analysis");
        assert_eq!(c.pipeline[0].probability, 100);
        assert_eq!(c.scoring.get("order_placed"), Some(&1000));
        assert!(!c.scoring.contains_key("bogus"));
        assert_eq!(c.currency, "EUR");
        assert_eq!(c.points("form_submitted"), 15);
        assert_eq!(Config::from_json("garbage").pipeline, default_pipeline());
    }

    #[test]
    fn segments_drop_unknown_fields_and_fix_ops() {
        let s = Segment::from_json(
            r#"{"all":false,"rules":[{"field":"score","op":"contains","value":"30"},{"field":"password","op":"is","value":"x"},{"field":"stage","op":"is","value":"nope"},{"field":"member","op":"is","value":"no"},{"field":"created_days","op":"is","value":"99999"}]}"#,
        );
        assert!(!s.all);
        assert_eq!(s.rules.len(), 3);
        assert_eq!(s.rules[0], Rule { field: "score".into(), op: "gte".into(), value: "30".into() });
        assert_eq!(s.rules[1].value, "no");
        assert_eq!(s.rules[2].value, "3650");
        assert_eq!(s.describe(), "lead score at least 30 or not is a member or added in the last 3650 days");
    }

    #[test]
    fn steps_are_bounded_and_unknown_types_dropped() {
        let steps = steps_from_json(
            r#"[{"type":"wait","amount":9999,"unit":"years"},{"type":"explode"},{"type":"set_stage","stage":"bogus"},{"type":"condition","rule":{"field":"nope"}}]"#,
        );
        assert_eq!(
            steps,
            vec![Step::Wait { amount: 365, unit: "days".into() }, Step::SetStage { stage: "lead".into() }]
        );
        assert_eq!(steps[0].delay_secs(), 365 * 86_400);
        for (k, _, _) in STEP_TYPES {
            let s = Step::blank(k).unwrap();
            assert_eq!(s.type_key(), *k);
            assert!(s.clone().normalize().is_some());
        }
    }

    #[test]
    fn triggers_normalize_and_match() {
        let t = trigger_from_json(r#"{"kind":"stage_changed","detail":"customer"}"#);
        assert!(t.matches("stage_changed", "customer"));
        assert!(!t.matches("stage_changed", "lead"));
        assert_eq!(trigger_from_json(r#"{"kind":"rm -rf"}"#).kind, "manual");
        assert!(trigger_from_json(r#"{"kind":"form_submitted","detail":"x"}"#).matches("form_submitted", "anything"));
    }

    #[test]
    fn merge_tags_fill_fall_back_and_drop_unknowns() {
        let d = MergeData {
            name: "Ada Lovelace",
            email: "ada@x.io",
            company: "Engines",
            site_title: "Site",
            owner_name: "Sam",
        };
        assert_eq!(merge("Hi {{first_name}} at {{ company }}{{secret}}!", &d), "Hi Ada at Engines!");
        let anon = MergeData { name: "", ..d };
        assert_eq!(merge("Hi {{first_name|there}}, {{unclosed", &anon), "Hi there, {{unclosed");
    }

    #[test]
    fn money_round_trips() {
        assert_eq!(parse_money("$1,250.5"), 125050);
        assert_eq!(parse_money("abc"), 0);
        assert_eq!(money(125050, "USD"), "$1,250.50");
        assert_eq!(money(100000000, "USD"), "$1,000,000");
    }

    #[test]
    fn csv_parses_quotes_separators_and_blank_lines() {
        let rows = parse_csv("\u{feff}email,name\r\n\"a@x.io\",\"Lovelace, Ada \"\"Countess\"\"\"\n\n b@y.io ,Bob");
        assert_eq!(
            rows,
            vec![
                vec!["email".to_string(), "name".into()],
                vec!["a@x.io".into(), "Lovelace, Ada \"Countess\"".into()],
                vec![" b@y.io ".into(), "Bob".into()]
            ]
        );
        assert_eq!(parse_csv("email;name\na@x.io;A")[1], vec!["a@x.io".to_string(), "A".into()]);
    }

    #[test]
    fn emails_and_domains() {
        assert_eq!(normalize_email("  Ada@X.io "), Some("ada@x.io".into()));
        assert_eq!(normalize_email("nope"), None);
        assert_eq!(email_domain("a@acme.com"), Some("acme.com"));
        assert_eq!(email_domain("a@gmail.com"), None);
        assert_eq!(slug_key("Needs Analysis!"), "needs_analysis");
    }
}
