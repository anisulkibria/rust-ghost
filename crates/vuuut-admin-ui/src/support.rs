//! Tools → Live Chat & Customer Support: the admin screens.
//!
//! The rules are [`vuuut_core::support`], the queries
//! [`vuuut_db::repos::support`], and the widget, its JSON and the emails
//! `vuuut_api::support`. Here:
//!
//! * **Overview** — conversations over thirty days, first-response time,
//!   satisfaction, when people write, who answered, the latest threads.
//! * **Inbox** (`support/inbox.rs`) — the live, three-pane inbox: the
//!   conversation list, the thread with its reply box (replies and private
//!   notes, canned replies on `/`), and the visitor beside it. It works
//!   with plain forms; `assets/support-inbox.js` makes it live.
//! * **Canned replies** (`support/canned.rs`), **Help articles**
//!   (`support/articles.rs`, what the widget's search finds) and
//!   **Settings** (`support/settings.rs`).
//!
//! ## The security contract
//!
//! Editor and above for the inbox, canned replies and articles (the
//! Permissions tool can open the inbox to Authors); Administrator for
//! Settings, the sample loader and deleting a conversation. Every write is
//! origin-checked. Everything a visitor typed reaches the page through
//! `vuuut_core::support::render_text` or `esc`, never raw.

use super::*;
use vuuut_core::support::{self as rules, Settings};
use vuuut_db::repos::support as repo;

mod articles;
mod canned;
mod inbox;
mod sample;
mod settings;
pub(crate) use articles::*;
pub(crate) use canned::*;
pub(crate) use inbox::*;
pub(crate) use sample::sample_load;
pub use sample::{seed_sample_support, Loaded};
pub(crate) use settings::*;

const BASE: &str = "/vuuut/support/";
const INBOX: &str = "/vuuut/support/inbox/";
const CANNED: &str = "/vuuut/support/canned/";
const ARTICLES: &str = "/vuuut/support/articles/";

async fn guard(state: &AppState, headers: &HeaderMap, role: Role, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, role).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let (path, anchor) = path.split_once('#').map(|(p, a)| (p, format!("#{a}"))).unwrap_or((path, String::new()));
    let joiner = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{path}{joiner}{encoded}{anchor}")).into_response()
}

pub(crate) fn sp_settings(state: &AppState) -> Settings {
    vuuut_api::support::settings(state)
}

/// Whether an id has the shape of one of ours — checked before it is used
/// in a link or a query.
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 32 && id.chars().all(|c| c.is_ascii_alphanumeric())
}

fn tabs(active: &str, admin: bool, unread: i64) -> String {
    let tab = |key: &str, label: &str, href: &str, badge: i64| {
        format!(
            r#"<a class="seg{on}" href="{href}">{label}{b}<span style="width:8px"></span></a>"#,
            on = if key == active { " on" } else { "" },
            label = esc(label),
            b = if badge > 0 {
                format!(r#" <span class="lm-badge" data-sp-unread>{badge}</span>"#)
            } else {
                String::new()
            },
        )
    };
    format!(
        r#"<div class="seg-bar rise" style="--i:1">{}{}{}{}{}</div>"#,
        tab("overview", "Overview", BASE, 0),
        tab("inbox", "Inbox", INBOX, unread),
        tab("canned", "Canned replies", CANNED, 0),
        tab("articles", "Help articles", ARTICLES, 0),
        if admin { tab("settings", "Settings", "/vuuut/support/settings/", 0) } else { String::new() },
    )
}

async fn tabs_for(state: &AppState, active: &str, actor: &Actor) -> String {
    let c = repo::counts(&state.db, &actor.user.id).await;
    tabs(active, actor.role.is_admin(), c.unread)
}

fn tile(label: &str, value: &str, detail: &str, href: Option<&str>, icon: &str, tint: &str) -> String {
    let body = format!(
        r#"<span class="ic tint-{tint}">{ic}</span><span class="dr-tile-value">{value}</span><span class="dr-tile-label">{label}</span><span class="dr-tile-detail">{detail}</span>"#,
        ic = svg(icon),
        value = esc(value),
        label = esc(label),
        detail = esc(detail),
    );
    match href {
        Some(h) => format!(r#"<a class="card padded dr-tile" href="{h}">{body}</a>"#),
        None => format!(r#"<div class="card padded dr-tile">{body}</div>"#),
    }
}

/// Thirty bars, one a day, from (day, n) pairs.
fn bars(series: &[(String, i64)], label: &str) -> String {
    let map: HashMap<&str, i64> = series.iter().map(|(d, n)| (d.as_str(), *n)).collect();
    let days: Vec<(String, i64)> = (0..30)
        .rev()
        .map(|i| {
            let d = (chrono::Utc::now() - chrono::Duration::days(i)).format("%Y-%m-%d").to_string();
            let v = map.get(d.as_str()).copied().unwrap_or(0);
            (d, v)
        })
        .collect();
    let peak = days.iter().map(|d| d.1).max().unwrap_or(0).max(1);
    format!(
        r#"<div class="lm-chart" role="img" aria-label="{label} per day">{}</div>"#,
        days.iter()
            .map(|(d, v)| format!(
                r#"<span title="{d}: {v}" style="--h:{h}%"></span>"#,
                h = (v * 100 / peak).max(if *v > 0 { 6 } else { 2 })
            ))
            .collect::<String>()
    )
}

pub(crate) fn status_chip(status: &str) -> (&'static str, &'static str) {
    match status {
        "open" => ("published", "Open"),
        "pending" => ("scheduled", "Pending"),
        _ => ("draft", "Resolved"),
    }
}

/// "just now", "4m", "3h", "2d", or the date.
pub(crate) fn ago(db: &str) -> String {
    let Some(t) = vuuut_core::dates::from_db_string(db) else { return String::new() };
    let s = (chrono::Utc::now() - t).num_seconds();
    match s {
        i64::MIN..=44 => "now".into(),
        45..=3599 => format!("{}m", (s / 60).max(1)),
        3600..=86_399 => format!("{}h", s / 3600),
        86_400..=604_799 => format!("{}d", s / 86_400),
        _ => db.get(..10).unwrap_or(db).to_string(),
    }
}

/// The avatar colour for a conversation: one of the admin tints, by number.
pub(crate) fn tint_for(n: i64) -> &'static str {
    ["blue", "green", "purple", "amber", "teal", "pink"][(n.unsigned_abs() % 6) as usize]
}

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------

pub(crate) async fn support_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = sp_settings(&state);
    let since = vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(30)));
    let counts = repo::counts(&state.db, &actor.user.id).await;
    let st = repo::stats(&state.db, &since).await;
    let online = vuuut_api::support::online_agents(&state).await;
    let is_online = s.online(chrono::Utc::now(), online.len() as i64);

    let live = if s.enabled {
        format!(
            r#"<div class="card padded dr-live rise" style="--i:2"><span class="ic tint-{tint}">{ic}</span><div><b>{head}</b>
<p class="muted">The chat widget is on every page of the site{hours}. {who}</p></div><a class="btn tonal" href="{site}/#chat" target="_blank" rel="noopener">{open} Try the widget</a></div>"#,
            tint = if is_online { "green" } else { "amber" },
            ic = svg("support"),
            head = if is_online {
                "Live chat is on — visitors see you as online"
            } else {
                "Live chat is on — visitors see you as away"
            },
            hours = if s.hours_enabled { format!(" · hours {}", esc(&s.hours.label())) } else { String::new() },
            who = match (s.availability, online.len()) {
                (rules::Availability::Away, _) =>
                    "Availability is set to always away, so every chat becomes a message answered by email.".to_string(),
                (rules::Availability::Online, _) => "Availability is set to always online.".to_string(),
                (_, 0) => "Nobody has the inbox open, so new chats are taken as messages. Open the inbox to go online."
                    .to_string(),
                (_, n) => format!(
                    "{} in the inbox now: {}.",
                    if n == 1 { "1 agent".to_string() } else { format!("{n} agents") },
                    esc(&online.iter().map(|o| o.1.clone()).collect::<Vec<_>>().join(", "))
                ),
            },
            site = esc(state.site_url().trim_end_matches('/')),
            open = svg("globe"),
        )
    } else {
        format!(
            r#"<div class="card padded dr-live dr-off rise" style="--i:2"><span class="ic tint-amber">{ic}</span><div><b>Live chat is switched off.</b>
<p class="muted">No widget is shown on the site. The inbox, canned replies and help articles can be set up first.</p></div>{btn}</div>"#,
            ic = svg("hide"),
            btn = if actor.role.is_admin() {
                format!(r#"<a class="btn" href="/vuuut/support/settings/">{} Settings</a>"#, svg("settings"))
            } else {
                String::new()
            },
        )
    };

    let per_day = repo::per_day(&state.db, &since).await;
    let chart = format!(
        r#"<div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{}</b><span class="muted">conversations in the last 30 days · {} messages · {} unanswered</span></div>{}</div>"#,
        st.conversations,
        st.messages,
        st.missed,
        bars(&per_day, "Conversations"),
    );
    let hours = repo::busy_hours(&state.db, &since).await;
    let peak = hours.iter().copied().max().unwrap_or(0).max(1);
    let hours_chart = format!(
        r#"<div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{total}</b><span class="muted">visitor messages by hour of the day (UTC), 30 days</span></div>
<div class="lm-chart sp-hours" role="img" aria-label="Messages by hour">{}</div><div class="sp-hours-axis"><span>00</span><span>06</span><span>12</span><span>18</span><span>23</span></div></div>"#,
        hours
            .iter()
            .enumerate()
            .map(|(h, n)| format!(
                r#"<span title="{h:02}:00 — {n}" style="--h:{}%"></span>"#,
                (n * 100 / peak).max(if *n > 0 { 6 } else { 2 })
            ))
            .collect::<String>(),
        total = hours.iter().sum::<i64>(),
    );

    let agents = repo::agent_stats(&state.db, &since).await;
    let team = if agents.is_empty() {
        r#"<div class="card padded"><p class="muted" style="margin:0">Nobody has replied to a conversation in the last 30 days.</p></div>"#.to_string()
    } else {
        format!(
            r#"<div class="card rows">{}</div>"#,
            agents.iter().take(6).map(|(id, name, replies, resolved)| format!(
                r#"<div class="row"><span class="lm-avatar">{ini}</span><div class="body"><span class="title">{name}{on}</span><span class="detail">{replies} replies · {resolved} resolved</span></div></div>"#,
                ini = esc(&rules::initials(name, "")),
                name = esc(name),
                on = if online.iter().any(|o| &o.0 == id) { r#" <span class="chip published">Online</span>"# } else { "" },
            )).collect::<String>()
        )
    };

    let recent = repo::list(&state.db, &repo::Filter { me: &actor.user.id, ..Default::default() }, 6).await;
    let latest = if recent.is_empty() {
        format!(
            r#"<div class="card padded lm-empty"><span class="ic tint-pink">{ic}</span><h3>No conversations yet</h3>
<p class="muted">Switch the widget on and visitors can message you from any page. Add canned replies and help articles first, or load a sample inbox to try it out.</p>
<div class="lm-empty-actions">{settings}{sample}</div></div>"#,
            ic = svg("support"),
            settings = if actor.role.is_admin() {
                format!(r#"<a class="btn" href="/vuuut/support/settings/">{} Set up the widget</a>"#, svg("settings"))
            } else {
                String::new()
            },
            sample = if actor.role.is_admin() {
                format!(
                    r#"<form method="post" action="/vuuut/support/sample/"><button class="btn tonal" type="submit">{} Load sample inbox</button></form>"#,
                    svg("box")
                )
            } else {
                String::new()
            },
        )
    } else {
        format!(
            r#"<div class="card rows sp-recent">{}</div>"#,
            recent.iter().map(|c| inbox::list_row(c, None, "")).collect::<String>()
        )
    };

    page_for_role(
        actor.role,
        "Live Chat & Customer Support",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}{live}
<div class="dr-tiles rise" style="--i:3">{a}{b}{c}{d}{e}</div>
<div class="lm-overview rise" style="--i:4"><div><div class="section">Conversations</div>{chart}<div class="section">Busy hours</div>{hours_chart}</div>
<div><div class="section">Latest conversations</div>{latest}<div class="section">Team, 30 days</div>{team}</div></div>"#,
            head = crate::tools::tool_head("support", None, &format!(r#"<a class="btn" href="{INBOX}">{} Open inbox</a>"#, svg("inbox"))),
            tabs = tabs("overview", actor.role.is_admin(), counts.unread),
            banner = flash_banner(&q),
            a = tile("Open", &counts.open.to_string(), &format!("{} unassigned · {} yours", counts.unassigned, counts.mine), Some(INBOX), "inbox", "blue"),
            b = tile("Waiting for a reply", &counts.unread.to_string(), "Unread visitor messages", Some(&format!("{INBOX}?status=open")), "support", if counts.unread > 0 { "red" } else { "slate" }),
            c = tile("First response", &st.median_first_response.map(rules::duration_label).unwrap_or_else(|| "—".into()), &st.first_response_avg.map(|a| format!("median · {} average", rules::duration_label(a))).unwrap_or_else(|| "median, 30 days".into()), None, "history", "teal"),
            d = tile("Satisfaction", &st.csat().map(|c| format!("{c}%")).unwrap_or_else(|| "—".into()), &format!("{} 👍 · {} 👎", st.good, st.bad), None, "check", "green"),
            e = tile("Resolved", &st.resolved.to_string(), &format!("of {} in 30 days", st.conversations), Some(&format!("{INBOX}?status=resolved")), "chart", "purple"),
        ),
        true,
    )
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_checked_before_use() {
        assert!(valid_id("67a1b2c3d4e5f60718293a4b"));
        assert!(!valid_id("../x"));
        assert!(!valid_id(""));
        assert!(!valid_id("a\"b"));
    }

    #[test]
    fn the_chart_always_has_thirty_days() {
        assert_eq!(bars(&[], "x").matches("<span ").count(), 30);
    }
}
