//! Tools → Polls: the rules, the results arithmetic and the markup.
//!
//! A poll is one JSON document ([`Poll`]) — the question, its answers and
//! every setting — stored whole, so a save is one write. Everything that
//! reads it goes through [`parse`], which runs [`normalise`]: a document from
//! an old version, a hand-edited backup or a hostile form comes out the same
//! shape, bounded and with only values the editor offers.
//!
//! The same [`render`] draws a poll on the site and in the admin's preview,
//! and [`render_results`] draws its results for both. Neither depends on
//! who is looking: the site serves polls from cached pages, so what differs
//! per visitor — whether they have voted, whether they may see results — is
//! asked of `/polls/api/{id}/` by the runtime after the page loads.
//!
//! Nine kinds ([`KINDS`]): single and multiple choice, image choice, yes/no,
//! star rating, Net Promoter Score, ranking, emoji reaction and open answer.
//! A ballot is checked against its poll by [`ballot`]; results are a count
//! per answer ([`Tally`]) turned into lines, percentages, an average, an
//! NPS or ranking points by [`summarise`].

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub use crate::sliders::{colour, esc, safe_media, slugify};

/// `(key, label, what it is, icon)`, in the order the new-poll screen shows.
pub const KINDS: &[(&str, &str, &str, &str)] = &[
    ("single", "Single choice", "Readers pick one answer from a list.", "radio"),
    ("multiple", "Multiple choice", "Readers tick several answers, with a minimum and a maximum.", "checklist"),
    ("image", "Image choice", "The answers are pictures — covers, products, designs.", "image"),
    ("yesno", "Yes or no", "Two big buttons; the quickest poll there is.", "thumbs"),
    ("rating", "Star rating", "One to five stars — or up to ten — with the average.", "star"),
    ("nps", "Net Promoter Score", "“How likely are you to recommend…” on a 0–10 scale, scored as NPS.", "gauge"),
    ("ranking", "Ranking", "Readers put the answers in order; scored by points.", "sort"),
    ("reaction", "Emoji reaction", "One tap on an emoji, counted live.", "mood"),
    ("open", "Open answer", "Readers write their own answer; you read them in Results.", "edit"),
];

pub const MAX_OPTIONS: usize = 20;
pub const MAX_LABEL: usize = 200;
pub const MAX_QUESTION: usize = 300;
pub const MAX_DESCRIPTION: usize = 1000;
pub const MAX_ANSWER: usize = 1000;

pub fn kind_label(kind: &str) -> &'static str {
    KINDS.iter().find(|k| k.0 == kind).map(|k| k.1).unwrap_or("Poll")
}

pub fn kind_icon(kind: &str) -> &'static str {
    KINDS.iter().find(|k| k.0 == kind).map(|k| k.3).unwrap_or("poll")
}

// ---------------------------------------------------------------------------
// the document
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Opt {
    /// Short and stable: votes are filed under it, so renaming an answer
    /// keeps its votes.
    pub id: String,
    pub label: String,
    /// Image choice: the picture.
    pub image: String,
    /// Emoji reaction (and, optionally, any list): shown before the label.
    pub emoji: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Schedule {
    /// UTC `YYYY-MM-DD HH:MM:SS`; empty = from the moment it is set live.
    pub starts_at: String,
    /// UTC; empty = until it is closed by hand.
    pub ends_at: String,
    /// Before it opens: `hide` (nothing shows until then) or `notice`
    /// ("Voting opens on…").
    pub before: String,
    /// After it ends: `results` (final results stay), `notice` (a line saying
    /// it has closed) or `hide` (it disappears).
    pub after: String,
    /// Close once this many votes are in; 0 = no limit.
    pub max_votes: u64,
}

impl Default for Schedule {
    fn default() -> Self {
        Schedule {
            starts_at: String::new(),
            ends_at: String::new(),
            before: "hide".into(),
            after: "results".into(),
            max_votes: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Voting {
    /// `anyone`, `members` (signed in) or `paid` (paid or complimentary).
    pub who: String,
    /// `once` per voter, or `daily` (once a day).
    pub repeat: String,
    /// With `once`: a voter may change their answer.
    pub allow_change: bool,
    /// One vote per network (address) as well as per browser — stricter,
    /// but an office or a school shares one address.
    pub per_network: bool,
}

impl Default for Voting {
    fn default() -> Self {
        Voting { who: "anyone".into(), repeat: "once".into(), allow_change: false, per_network: false }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ResultsRules {
    /// `after_vote`, `always`, `after_end` or `never` (staff only).
    pub show: String,
    pub counts: bool,
    pub percent: bool,
    pub total: bool,
    /// Mark the leading answer.
    pub winner: bool,
    /// `order` (as asked) or `votes` (most first).
    pub sort: String,
}

impl Default for ResultsRules {
    fn default() -> Self {
        ResultsRules {
            show: "after_vote".into(),
            counts: true,
            percent: true,
            total: true,
            winner: true,
            sort: "order".into(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Texts {
    pub button: String,
    pub thanks: String,
    pub closed: String,
    pub members: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Style {
    /// `auto` (follows the page), `light` or `dark`.
    pub theme: String,
    /// Empty = the site's accent colour.
    pub accent: String,
    /// `card`, `plain` (no box, sits in the text) or `bold` (a filled panel).
    pub layout: String,
    /// `content`, `wide` or `full` — as Ghost's own cards.
    pub width: String,
    pub align: String,
    pub radius: u32,
    /// Result bars: `solid`, `soft` or `striped`.
    pub bars: String,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            theme: "auto".into(),
            accent: String::new(),
            layout: "card".into(),
            width: "content".into(),
            align: "left".into(),
            radius: 16,
            bars: "solid".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Poll {
    pub kind: String,
    pub question: String,
    pub description: String,
    pub options: Vec<Opt>,
    /// Multiple choice (and image choice with `pick_many`): how many.
    pub min_choices: u32,
    pub max_choices: u32,
    /// Image choice: tick several rather than one.
    pub pick_many: bool,
    /// Single and multiple choice: an "Other" answer with a text box.
    pub allow_other: bool,
    pub other_label: String,
    /// Shown in a fresh order to each visitor (by the runtime, so cached
    /// pages still shuffle).
    pub shuffle: bool,
    /// Star rating: how many stars (3–10).
    pub scale: u32,
    /// Rating and NPS: the words under each end of the scale.
    pub low_label: String,
    pub high_label: String,
    pub schedule: Schedule,
    pub voting: Voting,
    pub results: ResultsRules,
    pub text: Texts,
    pub style: Style,
}

impl Default for Poll {
    fn default() -> Self {
        Poll {
            kind: "single".into(),
            question: String::new(),
            description: String::new(),
            options: Vec::new(),
            min_choices: 1,
            max_choices: 0,
            pick_many: false,
            allow_other: false,
            other_label: "Other".into(),
            shuffle: false,
            scale: 5,
            low_label: String::new(),
            high_label: String::new(),
            schedule: Schedule::default(),
            voting: Voting::default(),
            results: ResultsRules::default(),
            text: Texts::default(),
            style: Style::default(),
        }
    }
}

impl Poll {
    /// Kinds whose answers are the poll's own list.
    pub fn has_options(&self) -> bool {
        matches!(self.kind.as_str(), "single" | "multiple" | "image" | "yesno" | "ranking" | "reaction")
    }

    /// Kinds where one ballot names several answers.
    pub fn is_many(&self) -> bool {
        self.kind == "multiple" || (self.kind == "image" && self.pick_many)
    }

    /// The fixed answers of a scale: `1`…`scale` stars, or `0`…`10`.
    pub fn scale_values(&self) -> Vec<String> {
        match self.kind.as_str() {
            "rating" => (1..=self.scale).map(|n| n.to_string()).collect(),
            "nps" => (0..=10).map(|n| n.to_string()).collect(),
            _ => Vec::new(),
        }
    }

    /// Every answer a vote may be filed under, with what it is called.
    pub fn choices(&self) -> Vec<(String, String)> {
        if self.has_options() {
            let mut out: Vec<(String, String)> = self.options.iter().map(|o| (o.id.clone(), o.label.clone())).collect();
            if self.allow_other && matches!(self.kind.as_str(), "single" | "multiple") {
                out.push((OTHER.into(), self.other_label.clone()));
            }
            out
        } else {
            match self.kind.as_str() {
                "rating" => self
                    .scale_values()
                    .into_iter()
                    .map(|v| {
                        let label = if v == "1" { "1 star".to_string() } else { format!("{v} stars") };
                        (v, label)
                    })
                    .collect(),
                "nps" => self.scale_values().into_iter().map(|v| (v.clone(), v)).collect(),
                _ => Vec::new(),
            }
        }
    }

    pub fn button_label(&self) -> &str {
        if !self.text.button.is_empty() {
            &self.text.button
        } else if self.kind == "ranking" {
            "Submit ranking"
        } else if self.kind == "open" {
            "Send answer"
        } else {
            "Vote"
        }
    }

    pub fn thanks_text(&self) -> &str {
        if self.text.thanks.is_empty() {
            "Thanks — your vote is in."
        } else {
            &self.text.thanks
        }
    }
}

/// The id an "Other" answer is filed under.
pub const OTHER: &str = "other";

fn clip(s: &str, max: usize) -> String {
    let s: String = s.chars().filter(|c| !c.is_control() || *c == '\n').collect();
    s.trim().chars().take(max).collect()
}

fn one_line(s: &str, max: usize) -> String {
    clip(&s.replace(['\n', '\r', '\t'], " "), max)
}

fn pick(v: &str, allowed: &[&str], default: &str) -> String {
    if allowed.contains(&v) {
        v.to_string()
    } else {
        default.to_string()
    }
}

/// A datetime as stored, or empty: `YYYY-MM-DD HH:MM:SS` only.
pub fn clean_when(v: &str) -> String {
    let v = v.trim();
    if v.len() == 19 && chrono::NaiveDateTime::parse_from_str(v, "%Y-%m-%d %H:%M:%S").is_ok() {
        v.to_string()
    } else {
        String::new()
    }
}

fn valid_opt_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 12 && id != OTHER && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// A fresh answer id that is not in `taken`.
pub fn new_opt_id(taken: &[String]) -> String {
    loop {
        let id = format!("o{}", crate::ids::random_hex(5));
        if !taken.contains(&id) {
            return id;
        }
    }
}

/// A short emoji: up to eight characters, no letters, digits or markup.
fn clean_emoji(v: &str) -> String {
    let v: String = v.trim().chars().take(8).collect();
    if v.chars().any(|c| c.is_ascii_alphanumeric() || matches!(c, '<' | '>' | '&' | '"' | '\'') || c.is_control()) {
        String::new()
    } else {
        v
    }
}

/// Make any document safe and in range. Idempotent.
pub fn normalise(mut p: Poll) -> Poll {
    p.kind = pick(&p.kind, &KINDS.iter().map(|k| k.0).collect::<Vec<_>>(), "single");
    p.question = one_line(&p.question, MAX_QUESTION);
    p.description = clip(&p.description, MAX_DESCRIPTION);
    p.other_label = one_line(&p.other_label, 60);
    if p.other_label.is_empty() {
        p.other_label = "Other".into();
    }
    p.low_label = one_line(&p.low_label, 60);
    p.high_label = one_line(&p.high_label, 60);
    p.scale = p.scale.clamp(3, 10);

    // Answers: ids unique and well formed, labels bounded, no empties.
    let mut seen: Vec<String> = Vec::new();
    let mut opts = Vec::new();
    for o in p.options.into_iter().take(MAX_OPTIONS) {
        let label = one_line(&o.label, MAX_LABEL);
        let image = safe_media(&o.image);
        let emoji = clean_emoji(&o.emoji);
        if label.is_empty() && image.is_empty() && emoji.is_empty() {
            continue;
        }
        let id = if valid_opt_id(&o.id) && !seen.contains(&o.id) { o.id } else { new_opt_id(&seen) };
        seen.push(id.clone());
        opts.push(Opt { id, label, image, emoji });
    }
    p.options = opts;
    match p.kind.as_str() {
        "yesno" => {
            // Always exactly two, filed as yes and no.
            let yes =
                p.options.first().map(|o| o.label.clone()).filter(|l| !l.is_empty()).unwrap_or_else(|| "Yes".into());
            let no = p.options.get(1).map(|o| o.label.clone()).filter(|l| !l.is_empty()).unwrap_or_else(|| "No".into());
            let ye = p.options.first().map(|o| o.emoji.clone()).unwrap_or_default();
            let ne = p.options.get(1).map(|o| o.emoji.clone()).unwrap_or_default();
            p.options = vec![
                Opt {
                    id: "yes".into(),
                    label: yes,
                    image: String::new(),
                    emoji: if ye.is_empty() { "👍".into() } else { ye },
                },
                Opt {
                    id: "no".into(),
                    label: no,
                    image: String::new(),
                    emoji: if ne.is_empty() { "👎".into() } else { ne },
                },
            ];
        }
        "rating" | "nps" | "open" => p.options.clear(),
        _ => {}
    }
    if p.kind != "image" {
        p.pick_many = false;
    }
    if !matches!(p.kind.as_str(), "single" | "multiple") {
        p.allow_other = false;
    }
    if p.kind == "yesno" || p.kind == "reaction" {
        p.shuffle = false;
    }
    // Choice bounds, for the kinds that tick several.
    let n = p.options.len() as u32 + u32::from(p.allow_other);
    if p.kind == "multiple" || p.pick_many {
        p.min_choices = p.min_choices.clamp(1, n.max(1));
        if p.max_choices != 0 {
            p.max_choices = p.max_choices.clamp(p.min_choices, n.max(1));
        }
    } else {
        p.min_choices = 1;
        p.max_choices = 1;
    }

    let s = &mut p.schedule;
    s.starts_at = clean_when(&s.starts_at);
    s.ends_at = clean_when(&s.ends_at);
    if !s.starts_at.is_empty() && !s.ends_at.is_empty() && s.ends_at <= s.starts_at {
        s.ends_at.clear();
    }
    s.before = pick(&s.before, &["hide", "notice"], "hide");
    s.after = pick(&s.after, &["results", "notice", "hide"], "results");
    s.max_votes = s.max_votes.min(100_000_000);

    let v = &mut p.voting;
    v.who = pick(&v.who, &["anyone", "members", "paid"], "anyone");
    v.repeat = pick(&v.repeat, &["once", "daily"], "once");
    if v.repeat != "once" {
        v.allow_change = false;
    }

    let r = &mut p.results;
    r.show = pick(&r.show, &["after_vote", "always", "after_end", "never"], "after_vote");
    r.sort = pick(&r.sort, &["order", "votes"], "order");
    if !r.counts && !r.percent {
        r.percent = true;
    }

    let t = &mut p.text;
    t.button = one_line(&t.button, 40);
    t.thanks = one_line(&t.thanks, 200);
    t.closed = one_line(&t.closed, 200);
    t.members = one_line(&t.members, 200);

    let st = &mut p.style;
    st.theme = pick(&st.theme, &["auto", "light", "dark"], "auto");
    st.accent = if st.accent.trim().is_empty() { String::new() } else { colour(&st.accent, "") };
    st.layout = pick(&st.layout, &["card", "plain", "bold"], "card");
    st.width = pick(&st.width, &["content", "wide", "full"], "content");
    st.align = pick(&st.align, &["left", "center"], "left");
    st.radius = st.radius.min(32);
    st.bars = pick(&st.bars, &["solid", "soft", "striped"], "solid");
    p
}

pub fn parse(json: &str) -> Poll {
    normalise(serde_json::from_str(json).unwrap_or_default())
}

/// The placeholder a post, a theme or a layout holds.
pub fn placeholder(handle: &str) -> Option<String> {
    is_handle(handle).then(|| format!(r#"<div class="kg-card kg-poll-card" data-poll="{handle}"></div>"#))
}

pub fn is_handle(v: &str) -> bool {
    crate::sliders::is_handle(v)
}

// ---------------------------------------------------------------------------
// where it is in its life
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Draft,
    /// Live, but its start is still ahead.
    Upcoming,
    Open,
    /// Past its end date.
    Ended,
    /// Reached its vote limit.
    Full,
    /// Stopped by hand.
    Closed,
}

impl Phase {
    pub fn key(self) -> &'static str {
        match self {
            Phase::Draft => "draft",
            Phase::Upcoming => "upcoming",
            Phase::Open => "open",
            Phase::Ended => "ended",
            Phase::Full => "full",
            Phase::Closed => "closed",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Phase::Draft => "Draft",
            Phase::Upcoming => "Scheduled",
            Phase::Open => "Live",
            Phase::Ended => "Ended",
            Phase::Full => "Vote limit reached",
            Phase::Closed => "Closed",
        }
    }

    /// Over for good (until somebody changes the poll).
    pub fn is_over(self) -> bool {
        matches!(self, Phase::Ended | Phase::Full | Phase::Closed)
    }
}

/// `now` is a stored datetime string; they compare as text.
pub fn phase(status: &str, p: &Poll, now: &str, votes: u64) -> Phase {
    match status {
        "active" => {}
        "closed" => return Phase::Closed,
        _ => return Phase::Draft,
    }
    if !p.schedule.starts_at.is_empty() && now < p.schedule.starts_at.as_str() {
        return Phase::Upcoming;
    }
    if !p.schedule.ends_at.is_empty() && now >= p.schedule.ends_at.as_str() {
        return Phase::Ended;
    }
    if p.schedule.max_votes > 0 && votes >= p.schedule.max_votes {
        return Phase::Full;
    }
    Phase::Open
}

/// Whether the poll belongs on a page at all in this phase. An upcoming
/// poll set to hide is still drawn — hidden — so a cached page can show it
/// the moment it opens; an ended one set to hide never comes back.
pub fn on_page(p: &Poll, ph: Phase) -> bool {
    match ph {
        Phase::Draft => false,
        _ if ph.is_over() => p.schedule.after != "hide",
        _ => true,
    }
}

/// Whether results may be shown to a visitor.
pub fn results_visible(p: &Poll, ph: Phase, voted: bool) -> bool {
    if p.kind == "open" {
        // Written answers are read in the admin; the public sees a count.
        return voted || ph.is_over();
    }
    match p.results.show.as_str() {
        "always" => ph != Phase::Upcoming,
        "after_vote" => voted || (ph.is_over() && p.schedule.after == "results"),
        "after_end" => ph.is_over() && p.schedule.after != "hide",
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// a ballot
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ballot {
    /// `(answer id, position)` — position is the rank in a ranking, else 0.
    pub picks: Vec<(String, u32)>,
    /// An "Other" or open answer.
    pub text: String,
}

/// Check what a visitor sent against the poll. `input` is the form's pairs
/// in order: `choice` (repeated for several), `other`, `text`, and for a
/// ranking `rank` (ids in order, comma separated) or `rank_{id}` positions.
pub fn ballot(p: &Poll, input: &[(String, String)]) -> Result<Ballot, &'static str> {
    let all = |k: &str| -> Vec<String> {
        input.iter().filter(|(key, _)| key == k).map(|(_, v)| v.trim().to_string()).collect()
    };
    let first = |k: &str| all(k).into_iter().next().unwrap_or_default();
    match p.kind.as_str() {
        "open" => {
            let text = clip(&first("text"), MAX_ANSWER);
            if text.is_empty() {
                return Err("Write an answer first.");
            }
            Ok(Ballot { picks: Vec::new(), text })
        }
        "rating" | "nps" => {
            let v = first("choice");
            if !p.scale_values().contains(&v) {
                return Err(if p.kind == "rating" {
                    "Choose a rating first."
                } else {
                    "Choose a number from 0 to 10."
                });
            }
            Ok(Ballot { picks: vec![(v, 0)], text: String::new() })
        }
        "ranking" => {
            let ids: Vec<String> = p.options.iter().map(|o| o.id.clone()).collect();
            let mut order: Vec<String> =
                first("rank").split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            if order.is_empty() {
                // Without the script: a position chosen beside each answer.
                let mut placed: Vec<(u32, usize, String)> = ids
                    .iter()
                    .enumerate()
                    .map(|(i, id)| (first(&format!("rank_{id}")).parse::<u32>().unwrap_or(u32::MAX), i, id.clone()))
                    .collect();
                placed.sort();
                order = placed.into_iter().map(|(_, _, id)| id).collect();
            }
            let mut sorted = order.clone();
            sorted.sort();
            let mut want = ids.clone();
            want.sort();
            if sorted != want {
                return Err("Put every answer in order first.");
            }
            Ok(Ballot {
                picks: order.into_iter().enumerate().map(|(i, id)| (id, i as u32 + 1)).collect(),
                text: String::new(),
            })
        }
        _ => {
            let valid: Vec<String> = p.choices().into_iter().map(|(id, _)| id).collect();
            let mut picks: Vec<String> = Vec::new();
            for v in all("choice") {
                if valid.contains(&v) && !picks.contains(&v) {
                    picks.push(v);
                }
            }
            let mut text = String::new();
            if picks.iter().any(|v| v == OTHER) {
                text = one_line(&first("other"), 300);
                if text.is_empty() {
                    return Err("Say what your other answer is.");
                }
            }
            if p.is_many() {
                let n = picks.len() as u32;
                if n == 0 {
                    return Err("Choose at least one answer.");
                }
                if n < p.min_choices {
                    return Err("Choose a few more answers.");
                }
                if p.max_choices > 0 && n > p.max_choices {
                    return Err("That is more answers than this poll takes.");
                }
            } else {
                if picks.is_empty() {
                    return Err("Choose an answer first.");
                }
                picks.truncate(1);
            }
            Ok(Ballot { picks: picks.into_iter().map(|v| (v, 0)).collect(), text })
        }
    }
}

// ---------------------------------------------------------------------------
// results
// ---------------------------------------------------------------------------

/// What the database counts: ballots, and per answer how many picked it
/// and (rankings) the sum of positions it was given.
#[derive(Debug, Clone, Default)]
pub struct Tally {
    pub ballots: u64,
    pub counts: HashMap<String, u64>,
    pub position_sums: HashMap<String, u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Line {
    pub id: String,
    pub label: String,
    pub image: String,
    pub emoji: String,
    pub count: u64,
    /// Share of ballots (of points, for a ranking), 0–100.
    pub pct: f64,
    /// Ranking: Borda points (first of n gets n).
    pub points: u64,
    pub winner: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Summary {
    pub total: u64,
    pub lines: Vec<Line>,
    /// Star rating: the mean.
    pub average: Option<f64>,
    /// NPS: score (−100…100), promoters, passives, detractors.
    pub nps: Option<(i64, u64, u64, u64)>,
}

pub fn summarise(p: &Poll, t: &Tally) -> Summary {
    let total = t.ballots;
    let n = p.options.len() as u64;
    let opt = |id: &str| p.options.iter().find(|o| o.id == id);
    let mut lines: Vec<Line> = p
        .choices()
        .into_iter()
        .map(|(id, label)| {
            let count = t.counts.get(&id).copied().unwrap_or(0);
            let points = if p.kind == "ranking" {
                count * (n + 1) - t.position_sums.get(&id).copied().unwrap_or(0).min(count * (n + 1))
            } else {
                0
            };
            let o = opt(&id);
            Line {
                image: o.map(|o| o.image.clone()).unwrap_or_default(),
                emoji: o.map(|o| o.emoji.clone()).unwrap_or_default(),
                id,
                label,
                count,
                pct: 0.0,
                points,
                winner: false,
            }
        })
        .collect();
    if p.kind == "ranking" {
        let max = (total * n).max(1) as f64;
        for l in &mut lines {
            l.pct = l.points as f64 * 100.0 / max;
        }
    } else {
        for l in &mut lines {
            l.pct = if total == 0 { 0.0 } else { l.count as f64 * 100.0 / total as f64 };
        }
    }
    let score = |l: &Line| if p.kind == "ranking" { l.points } else { l.count };
    let top = lines.iter().map(score).max().unwrap_or(0);
    if top > 0 && !matches!(p.kind.as_str(), "rating" | "nps") {
        for l in &mut lines {
            l.winner = score(l) == top;
        }
    }
    if p.kind == "ranking" || (p.results.sort == "votes" && !matches!(p.kind.as_str(), "rating" | "nps")) {
        lines.sort_by(|a, b| score(b).cmp(&score(a)));
    }

    let mut s = Summary { total, lines, average: None, nps: None };
    if p.kind == "rating" && total > 0 {
        let sum: u64 = s.lines.iter().map(|l| l.id.parse::<u64>().unwrap_or(0) * l.count).sum();
        s.average = Some(sum as f64 / total as f64);
    }
    if p.kind == "nps" && total > 0 {
        let c = |r: std::ops::RangeInclusive<u64>| {
            s.lines.iter().filter(|l| l.id.parse::<u64>().is_ok_and(|v| r.contains(&v))).map(|l| l.count).sum::<u64>()
        };
        let (pro, pas, det) = (c(9..=10), c(7..=8), c(0..=6));
        let score = ((pro as f64 - det as f64) * 100.0 / total as f64).round() as i64;
        s.nps = Some((score, pro, pas, det));
    }
    s
}

/// A percentage as people read it: whole numbers, one decimal under 10.
pub fn pct_label(v: f64) -> String {
    if v > 0.0 && v < 10.0 && (v * 10.0).round() % 10.0 != 0.0 {
        format!("{:.1}%", v)
    } else {
        format!("{}%", v.round() as i64)
    }
}

pub fn plural(n: u64, one: &str, many: &str) -> String {
    let num = n.to_string();
    let grouped: String = {
        let mut out = String::new();
        for (i, c) in num.chars().enumerate() {
            if i > 0 && (num.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(c);
        }
        out
    };
    format!("{grouped} {}", if n == 1 { one } else { many })
}

// ---------------------------------------------------------------------------
// markup
// ---------------------------------------------------------------------------

pub struct RenderOpts<'a> {
    /// The element's id on the page.
    pub dom_id: &'a str,
    /// The poll's id, for the API.
    pub id: &'a str,
    /// `{site}/polls/api/{id}/` — empty in a preview, which posts nowhere.
    pub api: &'a str,
    pub phase: Phase,
    /// The site's timezone, for "closes on…".
    pub tz: chrono_tz::Tz,
}

fn when_label(stored: &str, tz: chrono_tz::Tz) -> String {
    use chrono::TimeZone;
    let Ok(naive) = chrono::NaiveDateTime::parse_from_str(stored, "%Y-%m-%d %H:%M:%S") else { return String::new() };
    let local = chrono::Utc.from_utc_datetime(&naive).with_timezone(&tz);
    local.format("%-d %B %Y, %H:%M").to_string()
}

fn style_vars(p: &Poll) -> String {
    let mut s = format!("--vpl-radius:{}px", p.style.radius);
    if !p.style.accent.is_empty() {
        s.push_str(&format!(
            ";--vpl-accent:{};--vpl-on-accent:{}",
            p.style.accent,
            crate::sliders::on_colour(&p.style.accent)
        ));
    }
    s
}

/// The poll with its voting form. Complete without a script: the form posts
/// to the API, which answers a plain page when the request is not the
/// runtime's.
pub fn render(p: &Poll, o: &RenderOpts) -> String {
    if !on_page(p, o.phase) && o.phase != Phase::Draft {
        return String::new();
    }
    let input_type = if p.is_many() { "checkbox" } else { "radio" };
    let opt_label = |opt: &Opt| -> String {
        let emoji = if opt.emoji.is_empty() {
            String::new()
        } else {
            format!(r#"<span class="vpl-emoji" aria-hidden="true">{}</span>"#, esc(&opt.emoji))
        };
        format!(r#"{emoji}<span class="vpl-text">{}</span>"#, esc(&opt.label))
    };

    let body = match p.kind.as_str() {
        "single" | "multiple" => {
            let mut items: String = p
                .options
                .iter()
                .map(|opt| {
                    format!(
                        r#"<label class="vpl-opt"><input type="{input_type}" name="choice" value="{id}"><span class="vpl-mark" aria-hidden="true"></span>{label}</label>"#,
                        id = esc(&opt.id),
                        label = opt_label(opt),
                    )
                })
                .collect();
            if p.allow_other {
                items.push_str(&format!(
                    r#"<label class="vpl-opt vpl-other"><input type="{input_type}" name="choice" value="{OTHER}"><span class="vpl-mark" aria-hidden="true"></span><span class="vpl-text">{l}</span><input class="vpl-other-input" type="text" name="other" maxlength="300" placeholder="{l}…" aria-label="{l}"></label>"#,
                    l = esc(&p.other_label),
                ));
            }
            format!(r#"<div class="vpl-opts" role="group">{items}</div>"#)
        }
        "image" => {
            let items: String = p
                .options
                .iter()
                .map(|opt| {
                    let img = if opt.image.is_empty() {
                        r#"<span class="vpl-img-ph" aria-hidden="true"></span>"#.to_string()
                    } else {
                        format!(r#"<img src="{}" alt="" loading="lazy">"#, esc(&opt.image))
                    };
                    format!(
                        r#"<label class="vpl-pic"><input type="{input_type}" name="choice" value="{id}"><span class="vpl-pic-frame">{img}<span class="vpl-tick" aria-hidden="true"></span></span><span class="vpl-pic-label">{label}</span></label>"#,
                        id = esc(&opt.id),
                        label = opt_label(opt),
                    )
                })
                .collect();
            format!(r#"<div class="vpl-pics vpl-n{}" role="group">{items}</div>"#, p.options.len().min(4))
        }
        "yesno" | "reaction" => {
            let items: String = p
                .options
                .iter()
                .map(|opt| {
                    format!(
                        r#"<label class="vpl-tap"><input type="radio" name="choice" value="{id}"><span class="vpl-tap-face">{emoji}<span class="vpl-text">{label}</span></span></label>"#,
                        id = esc(&opt.id),
                        emoji = if opt.emoji.is_empty() { String::new() } else { format!(r#"<span class="vpl-emoji" aria-hidden="true">{}</span>"#, esc(&opt.emoji)) },
                        label = esc(&opt.label),
                    )
                })
                .collect();
            format!(r#"<div class="vpl-taps vpl-taps-{}" role="radiogroup" data-instant>{items}</div>"#, p.kind)
        }
        "rating" => {
            // Highest first in the source, laid out right to left, so the
            // stars up to the hovered one light with CSS alone.
            let stars: String = (1..=p.scale)
                .rev()
                .map(|n| {
                    format!(
                        r#"<input type="radio" id="{d}-s{n}" name="choice" value="{n}"><label for="{d}-s{n}" title="{n} of {max}"><span class="vpl-sr">{n} of {max} stars</span><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2.6l2.9 6 6.6.8-4.9 4.5 1.3 6.5L12 17.2l-5.9 3.2 1.3-6.5L2.5 9.4l6.6-.8z"/></svg></label>"#,
                        d = esc(o.dom_id),
                        max = p.scale,
                    )
                })
                .collect();
            format!(r#"<div class="vpl-stars" role="radiogroup">{stars}</div>{ends}"#, ends = ends(p))
        }
        "nps" => {
            let cells: String = (0..=10)
                .map(|n| format!(r#"<label class="vpl-num"><input type="radio" name="choice" value="{n}"><span>{n}</span></label>"#))
                .collect();
            format!(r#"<div class="vpl-scale" role="radiogroup">{cells}</div>{ends}"#, ends = ends(p))
        }
        "ranking" => {
            let n = p.options.len();
            let items: String = p
                .options
                .iter()
                .enumerate()
                .map(|(i, opt)| {
                    let positions: String = (1..=n).map(|k| format!(r#"<option value="{k}"{s}>{k}</option>"#, s = if k == i + 1 { " selected" } else { "" })).collect();
                    format!(
                        r#"<li class="vpl-rank-item" data-id="{id}"><span class="vpl-grip" aria-hidden="true"></span><span class="vpl-pos">{pos}</span>{label}<select name="rank_{id}" aria-label="Position of {plain}">{positions}</select><span class="vpl-move"><button type="button" data-move="-1" aria-label="Move up">↑</button><button type="button" data-move="1" aria-label="Move down">↓</button></span></li>"#,
                        id = esc(&opt.id),
                        pos = i + 1,
                        label = opt_label(opt),
                        plain = esc(&opt.label),
                    )
                })
                .collect();
            format!(r#"<ol class="vpl-rank">{items}</ol><input type="hidden" name="rank" value="">"#)
        }
        "open" => format!(
            r#"<textarea class="vpl-answer" name="text" rows="3" maxlength="{MAX_ANSWER}" placeholder="Your answer…" aria-label="Your answer"></textarea>"#
        ),
        _ => String::new(),
    };

    let meta = {
        let mut bits: Vec<String> = Vec::new();
        if p.is_many() {
            bits.push(match (p.min_choices, p.max_choices) {
                (1, 0) => "Choose any".to_string(),
                (a, 0) => format!("Choose at least {a}"),
                (a, b) if a == b => format!("Choose {a}"),
                (1, b) => format!("Choose up to {b}"),
                (a, b) => format!("Choose {a}–{b}"),
            });
        }
        if !p.schedule.ends_at.is_empty() && o.phase == Phase::Open {
            bits.push(format!("Closes {}", when_label(&p.schedule.ends_at, o.tz)));
        }
        bits.into_iter().map(|b| format!("<span>{}</span>", esc(&b))).collect::<Vec<_>>().join("")
    };

    let notice = match o.phase {
        Phase::Upcoming if p.schedule.before == "notice" => {
            format!(r#"<p class="vpl-notice">Voting opens {}.</p>"#, esc(&when_label(&p.schedule.starts_at, o.tz)))
        }
        ph if ph.is_over() => format!(
            r#"<p class="vpl-notice">{}</p>"#,
            esc(if p.text.closed.is_empty() { "This poll has closed." } else { &p.text.closed })
        ),
        _ => String::new(),
    };
    let voting_open = o.phase == Phase::Open || o.phase == Phase::Draft;
    let instant = matches!(p.kind.as_str(), "yesno" | "reaction");
    let form = if voting_open {
        format!(
            r#"<form class="vpl-form" method="post"{action} novalidate>{body}<div class="vpl-foot">{button}<button type="button" class="vpl-peek" hidden>See results</button><span class="vpl-meta">{meta}</span></div><p class="vpl-msg" role="status" aria-live="polite"></p></form>"#,
            action = if o.api.is_empty() { String::new() } else { format!(r#" action="{}vote/""#, esc(o.api)) },
            button = if instant {
                format!(r#"<button type="submit" class="vpl-vote vpl-vote-quiet">{}</button>"#, esc(p.button_label()))
            } else {
                format!(r#"<button type="submit" class="vpl-vote">{}</button>"#, esc(p.button_label()))
            },
        )
    } else {
        String::new()
    };
    let hidden = o.phase == Phase::Upcoming && p.schedule.before == "hide";
    let desc = if p.description.is_empty() {
        String::new()
    } else {
        let paras: String = p
            .description
            .split("\n\n")
            .map(|para| format!("<p>{}</p>", esc(para.trim()).replace('\n', "<br>")))
            .collect();
        format!(r#"<div class="vpl-desc">{paras}</div>"#)
    };
    format!(
        r#"<div class="kg-card vpl vpl-{kind} vpl-l-{layout} vpl-t-{theme} vpl-w-{width} vpl-a-{align} vpl-b-{bars}{width_class}" id="{dom}" data-poll="{id}" data-phase="{phase}"{api}{shuffle}{many}{hidden} style="{vars}"><div class="vpl-inner"><div class="vpl-head"><span class="vpl-kicker">{kicker}</span><h3 class="vpl-q">{q}</h3>{desc}</div>{notice}{form}<div class="vpl-results" aria-live="polite"{results_hidden}></div></div></div>"#,
        kind = p.kind,
        layout = p.style.layout,
        theme = p.style.theme,
        width = p.style.width,
        align = p.style.align,
        bars = p.style.bars,
        width_class = match p.style.width.as_str() {
            "wide" => " kg-width-wide",
            "full" => " kg-width-full",
            _ => "",
        },
        dom = esc(o.dom_id),
        id = esc(o.id),
        phase = o.phase.key(),
        api = if o.api.is_empty() { String::new() } else { format!(r#" data-api="{}""#, esc(o.api)) },
        shuffle = if p.shuffle { " data-shuffle" } else { "" },
        many = if p.is_many() {
            format!(r#" data-min="{}" data-max="{}""#, p.min_choices, p.max_choices)
        } else {
            String::new()
        },
        hidden = if hidden { " hidden" } else { "" },
        vars = esc(&style_vars(p)),
        kicker = if o.phase.is_over() { "Poll · closed" } else { "Poll" },
        q = esc(&p.question),
        results_hidden = if o.phase.is_over() { "" } else { " hidden" },
    )
}

fn ends(p: &Poll) -> String {
    if p.low_label.is_empty() && p.high_label.is_empty() {
        return String::new();
    }
    format!(r#"<div class="vpl-ends"><span>{}</span><span>{}</span></div>"#, esc(&p.low_label), esc(&p.high_label))
}

/// Results as a visitor sees them. `note` is the line under them — "Thanks
/// — your vote is in." after voting.
pub fn render_results(p: &Poll, s: &Summary, note: &str) -> String {
    let r = &p.results;
    let total = if r.total {
        format!(
            r#"<span class="vpl-total">{}</span>"#,
            esc(&plural(
                s.total,
                if p.kind == "open" { "answer" } else { "vote" },
                if p.kind == "open" { "answers" } else { "votes" }
            ))
        )
    } else {
        String::new()
    };
    let figure = |l: &Line| -> String {
        let mut parts = Vec::new();
        if r.percent {
            parts.push(format!("<b>{}</b>", pct_label(l.pct)));
        }
        if r.counts {
            parts.push(format!(
                r#"<small>{}</small>"#,
                esc(&if p.kind == "ranking" {
                    plural(l.points, "pt", "pts")
                } else {
                    plural(l.count, "vote", "votes")
                })
            ));
        }
        parts.join(" ")
    };
    let bar =
        |l: &Line| format!(r#"<span class="vpl-bar"><i style="width:{:.2}%"></i></span>"#, l.pct.clamp(0.0, 100.0));
    let label = |l: &Line| {
        let emoji = if l.emoji.is_empty() {
            String::new()
        } else {
            format!(r#"<span class="vpl-emoji" aria-hidden="true">{}</span>"#, esc(&l.emoji))
        };
        format!(r#"{emoji}<span class="vpl-text">{}</span>"#, esc(&l.label))
    };
    let body = match p.kind.as_str() {
        "open" => format!(
            r#"<p class="vpl-open-done">{}</p>"#,
            esc(&plural(s.total, "reader has answered so far.", "readers have answered so far."))
        ),
        "rating" => {
            let avg = s.average.unwrap_or(0.0);
            let stars: String = (1..=p.scale)
                .map(|n| {
                    let fill = (avg - (n - 1) as f64).clamp(0.0, 1.0) * 100.0;
                    format!(r#"<span class="vpl-astar" style="--f:{fill:.0}%"></span>"#)
                })
                .collect();
            let rows: String = s
                .lines
                .iter()
                .rev()
                .map(|l| {
                    format!(
                        r#"<li><span class="vpl-r-label">{n}★</span>{bar}<span class="vpl-r-fig">{fig}</span></li>"#,
                        n = esc(&l.id),
                        bar = bar(l),
                        fig = figure(l)
                    )
                })
                .collect();
            format!(
                r#"<div class="vpl-avg"><b>{avg:.1}</b><span class="vpl-astars" aria-label="{avg:.1} out of {max}">{stars}</span><small>out of {max}</small></div><ul class="vpl-dist">{rows}</ul>"#,
                max = p.scale,
            )
        }
        "nps" => {
            let (score, pro, pas, det) = s.nps.unwrap_or((0, 0, 0, 0));
            let t = s.total.max(1) as f64;
            let seg = |n: u64, cls: &str, name: &str| {
                format!(
                    r#"<i class="vpl-nps-{cls}" style="flex:{n}" title="{name}: {}"></i>"#,
                    pct_label(n as f64 * 100.0 / t)
                )
            };
            format!(
                r#"<div class="vpl-nps"><div class="vpl-nps-score"><b>{sign}{score}</b><small>NPS</small></div><div class="vpl-nps-bar">{a}{b}{c}</div><ul class="vpl-nps-key"><li><i class="vpl-nps-pro"></i>Promoters {pp}</li><li><i class="vpl-nps-pas"></i>Passives {pa}</li><li><i class="vpl-nps-det"></i>Detractors {pd}</li></ul></div>"#,
                sign = if score > 0 { "+" } else { "" },
                a = seg(pro, "pro", "Promoters"),
                b = seg(pas, "pas", "Passives"),
                c = seg(det, "det", "Detractors"),
                pp = pct_label(pro as f64 * 100.0 / t),
                pa = pct_label(pas as f64 * 100.0 / t),
                pd = pct_label(det as f64 * 100.0 / t),
            )
        }
        "image" => {
            let items: String = s
                .lines
                .iter()
                .map(|l| {
                    let img = if l.image.is_empty() { r#"<span class="vpl-img-ph"></span>"#.to_string() } else { format!(r#"<img src="{}" alt="" loading="lazy">"#, esc(&l.image)) };
                    format!(
                        r#"<li class="{win}" data-choice="{cid}"><span class="vpl-pic-frame">{img}</span><span class="vpl-r-top"><span class="vpl-r-label">{label}</span><span class="vpl-r-fig">{fig}</span></span>{bar}</li>"#,
                        win = if r.winner && l.winner { "vpl-win" } else { "" },
                        cid = esc(&l.id),
                        label = label(l),
                        fig = figure(l),
                        bar = bar(l),
                    )
                })
                .collect();
            format!(r#"<ul class="vpl-res-pics vpl-n{}">{items}</ul>"#, s.lines.len().min(4))
        }
        "reaction" | "yesno" => {
            let items: String = s
                .lines
                .iter()
                .map(|l| {
                    format!(
                        r#"<li class="{win}" data-choice="{cid}"><span class="vpl-r-top"><span class="vpl-r-label">{label}</span><span class="vpl-r-fig">{fig}</span></span>{bar}</li>"#,
                        win = if r.winner && l.winner { "vpl-win" } else { "" },
                        cid = esc(&l.id),
                        label = label(l),
                        fig = figure(l),
                        bar = bar(l),
                    )
                })
                .collect();
            format!(r#"<ul class="vpl-res vpl-res-{}">{items}</ul>"#, p.kind)
        }
        _ => {
            let items: String = s
                .lines
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    format!(
                        r#"<li class="{win}" data-choice="{cid}"><span class="vpl-r-top"><span class="vpl-r-label">{rank}{label}</span><span class="vpl-r-fig">{fig}</span></span>{bar}</li>"#,
                        win = if r.winner && l.winner { "vpl-win" } else { "" },
                        cid = esc(&l.id),
                        rank = if p.kind == "ranking" { format!(r#"<span class="vpl-pos">{}</span>"#, i + 1) } else { String::new() },
                        label = label(l),
                        fig = figure(l),
                        bar = bar(l),
                    )
                })
                .collect();
            format!(r#"<ul class="vpl-res">{items}</ul>"#)
        }
    };
    let note = if note.is_empty() { String::new() } else { format!(r#"<span class="vpl-note">{}</span>"#, esc(note)) };
    format!(r#"<div class="vpl-res-wrap">{body}<div class="vpl-res-foot">{total}{note}</div></div>"#)
}

// ---------------------------------------------------------------------------
// starting points
// ---------------------------------------------------------------------------

fn opts(labels: &[(&str, &str)]) -> Vec<Opt> {
    labels
        .iter()
        .enumerate()
        .map(|(i, (emoji, label))| Opt {
            id: format!("o{}", i + 1),
            label: (*label).into(),
            image: String::new(),
            emoji: (*emoji).into(),
        })
        .collect()
}

/// A ready-made poll of each kind, for the new-poll screen.
pub fn template(kind: &str) -> Poll {
    let mut p = Poll { kind: kind.into(), ..Poll::default() };
    match kind {
        "multiple" => {
            p.question = "Which topics should we cover next?".into();
            p.options = opts(&[
                ("", "Guides and how-tos"),
                ("", "Interviews"),
                ("", "News analysis"),
                ("", "Reviews"),
                ("", "Behind the scenes"),
            ]);
            p.max_choices = 3;
            p.allow_other = true;
        }
        "image" => {
            p.question = "Which cover should we use?".into();
            p.options = opts(&[("", "Cover A"), ("", "Cover B"), ("", "Cover C")]);
        }
        "yesno" => {
            p.question = "Should we publish a weekly digest?".into();
            p.options = opts(&[("👍", "Yes"), ("👎", "No")]);
        }
        "rating" => {
            p.question = "How would you rate this article?".into();
            p.low_label = "Not useful".into();
            p.high_label = "Very useful".into();
            p.results.show = "always".into();
        }
        "nps" => {
            p.question = "How likely are you to recommend us to a friend?".into();
            p.low_label = "Not at all likely".into();
            p.high_label = "Extremely likely".into();
            p.results.show = "never".into();
            p.text.thanks = "Thank you — that really helps.".into();
        }
        "ranking" => {
            p.question = "Rank these features by how much you want them.".into();
            p.options = opts(&[("", "Dark mode"), ("", "Offline reading"), ("", "Audio versions"), ("", "Comments")]);
        }
        "reaction" => {
            p.question = "How did this story make you feel?".into();
            p.options = opts(&[("😍", "Love"), ("😂", "Funny"), ("😮", "Wow"), ("😢", "Sad"), ("😡", "Angry")]);
            p.results.show = "always".into();
            p.results.total = false;
        }
        "open" => {
            p.question = "What should we write about next?".into();
            p.text.thanks = "Thanks — we read every answer.".into();
        }
        _ => {
            p.kind = "single".into();
            p.question = "What do you read us for most?".into();
            p.options = opts(&[("", "News"), ("", "Deep dives"), ("", "Opinion"), ("", "The newsletter")]);
        }
    }
    normalise(p)
}

/// Made-up results for the admin's preview, so the results view can be
/// styled before anyone has voted.
pub fn sample_tally(p: &Poll) -> Tally {
    let mut t = Tally::default();
    let choices = p.choices();
    let weights = [42u64, 27, 18, 9, 4, 3, 2, 2, 1, 1, 1];
    match p.kind.as_str() {
        "rating" => {
            for (i, (id, _)) in choices.iter().enumerate() {
                let w = [1u64, 2, 6, 14, 22, 9, 6, 4, 2, 1][i.min(9)];
                t.counts.insert(id.clone(), w);
                t.ballots += w;
            }
        }
        "nps" => {
            for (id, _) in &choices {
                let v: u64 = id.parse().unwrap_or(0);
                let w = match v {
                    9 | 10 => 14,
                    7 | 8 => 9,
                    5 | 6 => 4,
                    _ => 1,
                };
                t.counts.insert(id.clone(), w);
                t.ballots += w;
            }
        }
        "ranking" => {
            t.ballots = 50;
            let n = p.options.len() as u64;
            for (i, o) in p.options.iter().enumerate() {
                t.counts.insert(o.id.clone(), 50);
                t.position_sums.insert(o.id.clone(), 50 * (i as u64 + 1).min(n));
            }
        }
        "open" => t.ballots = 12,
        _ => {
            for (i, (id, _)) in choices.iter().enumerate() {
                let w = weights[i.min(weights.len() - 1)];
                t.counts.insert(id.clone(), w);
                t.ballots += w;
            }
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn normalise_bounds_and_fixes_yes_no() {
        let mut p = template("yesno");
        p.options.push(Opt { id: "x".into(), label: "Maybe".into(), ..Opt::default() });
        let p = normalise(p);
        assert_eq!(p.options.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), ["yes", "no"]);

        let mut p = Poll { kind: "nonsense".into(), ..Poll::default() };
        p.options = vec![
            Opt { id: "BAD ID".into(), label: "A".into(), ..Opt::default() },
            Opt { id: "o1".into(), label: "B".into(), ..Opt::default() },
            Opt { id: "o1".into(), label: "C".into(), ..Opt::default() },
        ];
        p.style.accent = "red; background:url(x)".into();
        p.schedule.starts_at = "2026-12-20 10:00:00".into();
        p.schedule.ends_at = "2026-12-01 10:00:00".into();
        let p = normalise(p);
        assert_eq!(p.kind, "single");
        let ids: Vec<&str> = p.options.iter().map(|o| o.id.as_str()).collect();
        assert_eq!(ids.len(), 3);
        assert!(ids.iter().all(|id| valid_opt_id(id)));
        assert_eq!(ids[1], "o1");
        assert_ne!(ids[2], "o1", "a duplicate id is replaced");
        assert_eq!(p.style.accent, "");
        assert_eq!(p.schedule.ends_at, "", "an end before the start is dropped");
        assert_eq!(normalise(p.clone()), p, "idempotent");
    }

    #[test]
    fn the_phase_follows_status_schedule_and_limit() {
        let mut p = template("single");
        assert_eq!(phase("draft", &p, "2026-12-10 10:00:00", 0), Phase::Draft);
        assert_eq!(phase("closed", &p, "2026-12-10 10:00:00", 0), Phase::Closed);
        p.schedule.starts_at = "2026-12-11 00:00:00".into();
        p.schedule.ends_at = "2026-12-12 00:00:00".into();
        assert_eq!(phase("active", &p, "2026-12-10 10:00:00", 0), Phase::Upcoming);
        assert_eq!(phase("active", &p, "2026-12-11 10:00:00", 0), Phase::Open);
        assert_eq!(phase("active", &p, "2026-12-12 00:00:00", 0), Phase::Ended);
        p.schedule.max_votes = 5;
        assert_eq!(phase("active", &p, "2026-12-11 10:00:00", 5), Phase::Full);
    }

    #[test]
    fn ballots_are_checked_against_their_poll() {
        let p = template("multiple");
        let ids: Vec<String> = p.options.iter().map(|o| o.id.clone()).collect();
        assert!(ballot(&p, &pairs(&[])).is_err());
        let b =
            ballot(&p, &pairs(&[("choice", &ids[0]), ("choice", &ids[1]), ("choice", &ids[0]), ("choice", "nope")]))
                .unwrap();
        assert_eq!(b.picks.len(), 2, "duplicates and unknown answers are dropped");
        assert!(
            ballot(&p, &pairs(&[("choice", &ids[0]), ("choice", &ids[1]), ("choice", &ids[2]), ("choice", &ids[3])]))
                .is_err(),
            "max 3"
        );
        assert!(ballot(&p, &pairs(&[("choice", OTHER)])).is_err(), "other needs words");
        assert_eq!(ballot(&p, &pairs(&[("choice", OTHER), ("other", "Poetry")])).unwrap().text, "Poetry");

        let r = template("rating");
        assert!(ballot(&r, &pairs(&[("choice", "6")])).is_err());
        assert_eq!(ballot(&r, &pairs(&[("choice", "4")])).unwrap().picks, vec![("4".to_string(), 0)]);

        let k = template("ranking");
        let ids: Vec<String> = k.options.iter().map(|o| o.id.clone()).collect();
        let order = format!("{},{},{},{}", ids[2], ids[0], ids[3], ids[1]);
        let b = ballot(&k, &pairs(&[("rank", &order)])).unwrap();
        assert_eq!(b.picks[0], (ids[2].clone(), 1));
        assert!(
            ballot(&k, &pairs(&[("rank", &format!("{},{}", ids[0], ids[1]))])).is_err(),
            "every answer must be placed"
        );
        // Without the script: positions beside each answer.
        let b = ballot(
            &k,
            &pairs(&[
                (&format!("rank_{}", ids[0]), "4"),
                (&format!("rank_{}", ids[1]), "1"),
                (&format!("rank_{}", ids[2]), "2"),
                (&format!("rank_{}", ids[3]), "3"),
            ]),
        )
        .unwrap();
        assert_eq!(b.picks[0].0, ids[1]);
    }

    #[test]
    fn results_add_up() {
        let p = template("single");
        let mut t = Tally { ballots: 4, ..Tally::default() };
        t.counts.insert(p.options[0].id.clone(), 3);
        t.counts.insert(p.options[1].id.clone(), 1);
        let s = summarise(&p, &t);
        assert_eq!(s.lines[0].pct, 75.0);
        assert!(s.lines[0].winner && !s.lines[1].winner);

        let r = template("rating");
        let mut t = Tally { ballots: 2, ..Tally::default() };
        t.counts.insert("5".into(), 1);
        t.counts.insert("2".into(), 1);
        assert_eq!(summarise(&r, &t).average, Some(3.5));

        let n = template("nps");
        let mut t = Tally { ballots: 4, ..Tally::default() };
        t.counts.insert("10".into(), 2);
        t.counts.insert("8".into(), 1);
        t.counts.insert("3".into(), 1);
        assert_eq!(summarise(&n, &t).nps, Some((25, 2, 1, 1)));

        // A ranking: first of four gets four points.
        let k = template("ranking");
        let mut t = Tally { ballots: 1, ..Tally::default() };
        for (i, o) in k.options.iter().enumerate() {
            t.counts.insert(o.id.clone(), 1);
            t.position_sums.insert(o.id.clone(), i as u64 + 1);
        }
        let s = summarise(&k, &t);
        assert_eq!(s.lines[0].points, 4);
        assert_eq!(s.lines[3].points, 1);
    }

    #[test]
    fn results_show_when_the_rules_say() {
        let mut p = template("single");
        assert!(!results_visible(&p, Phase::Open, false));
        assert!(results_visible(&p, Phase::Open, true));
        assert!(results_visible(&p, Phase::Ended, false), "final results stay after the end");
        p.results.show = "never".into();
        assert!(!results_visible(&p, Phase::Ended, true));
        p.results.show = "after_end".into();
        assert!(!results_visible(&p, Phase::Open, true));
        assert!(results_visible(&p, Phase::Closed, false));
        p.schedule.after = "hide".into();
        assert!(!on_page(&p, Phase::Ended));
    }

    #[test]
    fn the_markup_escapes_what_staff_typed() {
        let mut p = template("single");
        p.question = r#"<script>alert(1)</script>"#.into();
        p.options[0].label = r#""><img src=x onerror=alert(1)>"#.into();
        let html = render(
            &normalise(p),
            &RenderOpts { dom_id: "vpl-1", id: "abc", api: "/polls/api/abc/", phase: Phase::Open, tz: chrono_tz::UTC },
        );
        assert!(!html.contains("<script>") && !html.contains("<img src=x"));
        assert!(html.contains(r#"action="/polls/api/abc/vote/""#));
        assert_eq!(placeholder("Bad Handle"), None);
        assert_eq!(placeholder("my-poll").unwrap(), r#"<div class="kg-card kg-poll-card" data-poll="my-poll"></div>"#);
    }
}
