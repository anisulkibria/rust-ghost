//! Tools → CRM & Automations: the admin screens.
//!
//! The rules are [`vuuut_core::crm`], the queries [`vuuut_db::repos::crm`],
//! and the engine (sync, journeys, email, unsubscribe) is
//! [`vuuut_api::crm`]. Here:
//!
//! * **Overview** (`/vuuut/crm/`) — the numbers, the funnel, the pipeline,
//!   what is due and what just happened.
//! * **Contacts** — one per email, gathered from every other tool; the list
//!   with filters, segments and bulk actions, and the contact page with its
//!   whole timeline, notes, tasks, deals and journeys. `crm/contacts.rs`.
//! * **Companies**, **Deals** (a drag-and-drop pipeline), **Tasks**,
//!   **Segments**, **Journeys** (marketing automation), **Settings** —
//!   `crm/*.rs`.
//!
//! Editor and above; Settings is Administrator only. Every write is
//! origin-checked and answers with a redirect. Ids are checked to be
//! object ids before they reach a query or a link.

use super::*;
use vuuut_core::crm as rules;
use vuuut_db::repos::crm as repo;

mod companies;
mod contacts;
mod deals;
mod journeys;
mod sample;
mod segments;
mod settings;
mod tasks;
pub(crate) use companies::*;
pub(crate) use contacts::*;
pub(crate) use deals::*;
pub(crate) use journeys::*;
pub(crate) use sample::crm_sample;
pub(crate) use segments::*;
pub(crate) use settings::*;
pub(crate) use tasks::*;

pub(crate) const BASE: &str = "/vuuut/crm/";
pub(crate) const CONTACTS: &str = "/vuuut/crm/contacts/";
pub(crate) const COMPANIES: &str = "/vuuut/crm/companies/";
pub(crate) const DEALS: &str = "/vuuut/crm/deals/";
pub(crate) const TASKS: &str = "/vuuut/crm/tasks/";
pub(crate) const SEGMENTS: &str = "/vuuut/crm/segments/";
pub(crate) const JOURNEYS: &str = "/vuuut/crm/journeys/";
/// Journeys and member sequences together: the Automations tab.
pub(crate) const AUTOMATIONS: &str = "/vuuut/crm/automations/";

pub(crate) async fn guard(state: &AppState, headers: &HeaderMap, role: Role, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, role).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

pub(crate) fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let joiner = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{path}{joiner}{encoded}")).into_response()
}

/// A posted form, keeping repeated names (checkbox lists, step rows).
pub(crate) struct F(pub Vec<(String, String)>);

impl F {
    pub(crate) fn get(&self, name: &str) -> String {
        self.0.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()).unwrap_or_default()
    }
    pub(crate) fn all(&self, name: &str) -> Vec<String> {
        self.0.iter().filter(|(k, _)| k == name).map(|(_, v)| v.clone()).collect()
    }
    /// An object id, or None for blank / malformed.
    pub(crate) fn id(&self, name: &str) -> Option<String> {
        valid_id(&self.get(name))
    }
    pub(crate) fn num(&self, name: &str) -> i64 {
        self.get(name).trim().parse().unwrap_or(0)
    }
}

pub(crate) fn valid_id(raw: &str) -> Option<String> {
    let raw = raw.trim();
    vuuut_core::ids::is_objectid(raw).then(|| raw.to_string())
}

pub(crate) fn opt(value: &str, label: &str, selected: &str) -> String {
    format!(
        r#"<option value="{v}"{s}>{l}</option>"#,
        v = esc(value),
        l = esc(label),
        s = if value == selected { " selected" } else { "" }
    )
}

pub(crate) fn stage_options(selected: &str, any: Option<&str>) -> String {
    any.map(|a| opt("", a, selected)).unwrap_or_default()
        + &*rules::STAGES.iter().map(|(k, l, _)| opt(k, l, selected)).collect::<String>()
}

pub(crate) fn staff_options(staff: &[(String, String)], selected: &str, none: &str) -> String {
    opt("", none, selected) + &*staff.iter().map(|(id, n)| opt(id, n, selected)).collect::<String>()
}

pub(crate) fn staff_name<'a>(staff: &'a [(String, String)], id: Option<&str>) -> Option<&'a str> {
    id.and_then(|id| staff.iter().find(|(s, _)| s == id).map(|(_, n)| n.as_str()))
}

pub(crate) fn stage_chip(stage: &str) -> String {
    format!(
        r#"<span class="chip crm-chip tint-{t}">{l}</span>"#,
        t = rules::stage_tint(stage),
        l = esc(rules::stage_label(stage))
    )
}

pub(crate) fn avatar(name: &str, email: &str, size: &str) -> String {
    format!(
        r#"<span class="crm-avatar {size} tint-{t}" aria-hidden="true">{i}</span>"#,
        t = rules::tint_for(email),
        i = esc(&rules::initials(name, email)),
    )
}

pub(crate) fn tag_chips(tags: &str) -> String {
    rules::tag_list(tags)
        .iter()
        .map(|t| format!(r#"<a class="crm-tag" href="{CONTACTS}?tag={u}">{l}</a>"#, u = esc(&urlencode(t)), l = esc(t)))
        .collect()
}

pub(crate) fn urlencode(s: &str) -> String {
    form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

/// "just now", "5 min ago", "3 days ago", "12 Mar 2026".
pub(crate) fn ago(db: &str) -> String {
    let Some(t) = vuuut_core::dates::from_db_string(db) else { return String::new() };
    let secs = (chrono::Utc::now() - t).num_seconds();
    match secs {
        s if s < 0 => in_future(-s, &t),
        s if s < 60 => "just now".into(),
        s if s < 3600 => format!("{} min ago", s / 60),
        s if s < 86_400 => format!("{} hr ago", s / 3600),
        s if s < 86_400 * 30 => {
            let d = s / 86_400;
            format!("{d} day{} ago", if d == 1 { "" } else { "s" })
        }
        _ => t.format("%-d %b %Y").to_string(),
    }
}

fn in_future(secs: i64, t: &chrono::DateTime<chrono::Utc>) -> String {
    match secs {
        s if s < 3600 => format!("in {} min", (s / 60).max(1)),
        s if s < 86_400 => format!("in {} hr", s / 3600),
        s if s < 86_400 * 30 => {
            let d = s / 86_400;
            format!("in {d} day{}", if d == 1 { "" } else { "s" })
        }
        _ => t.format("%-d %b %Y").to_string(),
    }
}

/// A due date as a chip: overdue in red, today in amber.
pub(crate) fn due_chip(due: Option<&str>, done: bool) -> String {
    let Some(due) = due else { return String::new() };
    let Some(t) = vuuut_core::dates::from_db_string(due) else { return String::new() };
    let today = chrono::Utc::now().date_naive();
    let d = t.date_naive();
    let (cls, label) = if done {
        ("tonal", t.format("%-d %b").to_string())
    } else if d < today {
        ("error", format!("Overdue · {}", t.format("%-d %b")))
    } else if d == today {
        ("draft", "Today".to_string())
    } else if d == today.succ_opt().unwrap_or(today) {
        ("scheduled", "Tomorrow".to_string())
    } else {
        ("tonal", t.format("%a %-d %b").to_string())
    };
    format!(r#"<span class="chip {cls}">{}</span>"#, esc(&label))
}

pub(crate) fn empty(msg: &str) -> String {
    format!(r#"<div class="card padded"><p class="muted" style="margin:0">{}</p></div>"#, esc(msg))
}

pub(crate) fn tile(label: &str, value: &str, detail: &str, href: Option<&str>, icon: &str, tint: &str) -> String {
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

pub(crate) async fn tabs_for(state: &AppState, active: &str, actor: &Actor) -> String {
    let (_, overdue, today) = repo::task_counts(&state.db, Some(&actor.user.id)).await;
    let tab = |key: &str, label: &str, href: &str, badge: i64| {
        format!(
            r#"<a class="seg{on}" href="{href}">{label}{b}<span style="width:8px"></span></a>"#,
            on = if key == active { " on" } else { "" },
            label = esc(label),
            b = if badge > 0 { format!(r#" <span class="lm-badge">{badge}</span>"#) } else { String::new() },
        )
    };
    let mut out = String::from(r#"<div class="seg-bar rise crm-tabs" style="--i:1">"#);
    out.push_str(&tab("overview", "Overview", BASE, 0));
    out.push_str(&tab("contacts", "Contacts", CONTACTS, 0));
    out.push_str(&tab("companies", "Companies", COMPANIES, 0));
    out.push_str(&tab("deals", "Deals", DEALS, 0));
    out.push_str(&tab("tasks", "Tasks", TASKS, overdue + today));
    out.push_str(&tab("segments", "Segments", SEGMENTS, 0));
    out.push_str(&tab("automations", "Automations", AUTOMATIONS, 0));
    if actor.role.is_admin() {
        out.push_str(&tab("settings", "Settings", "/vuuut/crm/settings/", 0));
    }
    out.push_str("</div>");
    out
}

/// The page shell every CRM screen shares.
pub(crate) fn crm_page(
    actor: &Actor,
    title: &str,
    head: String,
    tabs: String,
    banner: String,
    body: String,
) -> Response {
    page_for_role(actor.role, title, "tools", Some(&actor.user), &format!("{head}{tabs}{banner}{body}"), true)
        .into_response()
}

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------

pub(crate) async fn crm_overview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    vuuut_api::crm::refresh(&state).await;
    let db = &state.db;
    let cfg = repo::config(db).await;
    let total = repo::contact_count(db, None).await;
    let new30 = repo::contact_count(db, Some(&repo::ago(30))).await;
    let stats = repo::deal_stats(db, &cfg, &repo::ago(30)).await;
    let (open_tasks, overdue, due_today) = repo::task_counts(db, None).await;
    let stages = repo::stage_counts(db).await;
    let sent30 = repo::emails_sent_since(db, &repo::ago(30)).await;
    let journeys = repo::journeys(db).await;
    let live = journeys.iter().filter(|j| j.status == "active").count();
    let members_live = crate::automations::member_totals(&state).await.0;

    // The lifecycle funnel: one bar per stage, widths against the biggest.
    let peak = rules::STAGES.iter().map(|(k, _, _)| stages.get(*k).copied().unwrap_or(0)).max().unwrap_or(0).max(1);
    let funnel: String = rules::STAGES
        .iter()
        .filter(|(k, _, _)| *k != "other" || stages.get(*k).copied().unwrap_or(0) > 0)
        .map(|(k, l, t)| {
            let n = stages.get(*k).copied().unwrap_or(0);
            format!(
                r#"<a class="crm-funnel-row" href="{CONTACTS}?stage={k}"><span class="crm-funnel-label">{l}</span><span class="crm-funnel-track"><span class="crm-funnel-bar tint-{t}" style="width:{w}%"></span></span><b>{n}</b></a>"#,
                w = (n * 100 / peak).max(if n > 0 { 3 } else { 0 }),
            )
        })
        .collect();

    // The pipeline by stage.
    let open = repo::open_deals(db, None).await;
    let pv_peak = cfg
        .pipeline
        .iter()
        .map(|s| open.iter().filter(|d| d.stage == s.key).map(|d| d.value_cents).sum::<i64>())
        .max()
        .unwrap_or(0)
        .max(1);
    let pipeline: String = cfg
        .pipeline
        .iter()
        .map(|s| {
            let deals: Vec<&repo::Deal> = open.iter().filter(|d| d.stage == s.key).collect();
            let value: i64 = deals.iter().map(|d| d.value_cents).sum();
            format!(
                r#"<div class="crm-pipe-col"><span class="crm-pipe-bar" style="--h:{h}"></span><b>{v}</b><span class="muted">{label} · {n}</span></div>"#,
                h = (value * 100 / pv_peak).max(if deals.is_empty() { 2 } else { 6 }),
                v = esc(&rules::money(value, &cfg.currency)),
                label = esc(&s.label),
                n = deals.len(),
            )
        })
        .collect();

    // New contacts per day, thirty bars.
    let per: HashMap<String, i64> = repo::contacts_per_day(db, &repo::ago(30)).await.into_iter().collect();
    let days: Vec<(String, i64)> = (0..30)
        .rev()
        .map(|i| {
            let d = (chrono::Utc::now() - chrono::Duration::days(i)).format("%Y-%m-%d").to_string();
            let v = per.get(&d).copied().unwrap_or(0);
            (d, v)
        })
        .collect();
    let dpeak = days.iter().map(|(_, v)| *v).max().unwrap_or(0).max(1);
    let chart = format!(
        r#"<div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{new30}</b><span class="muted">new contacts in the last 30 days</span></div><div class="lm-chart">{}</div></div>"#,
        days.iter()
            .map(|(d, v)| format!(
                r#"<span title="{d}: {v}" style="--h:{}%"></span>"#,
                (v * 100 / dpeak).max(if *v > 0 { 6 } else { 2 })
            ))
            .collect::<String>()
    );

    let my_tasks = repo::tasks(db, "open", Some(&actor.user.id)).await;
    let tasks_html = if my_tasks.is_empty() {
        empty("Nothing on your list. Tasks you or a journey create show here.")
    } else {
        format!(
            r#"<div class="card rows">{}</div>"#,
            my_tasks.iter().take(6).map(|t| tasks::task_row(t, &[], TASKS)).collect::<String>()
        )
    };

    let hot = repo::browse_contacts(
        db,
        &repo::ContactQuery {
            sort: "score".into(),
            limit: 6,
            page: 1,
            segment: Some(rules::Segment {
                all: true,
                rules: vec![rules::Rule { field: "stage".into(), op: "is_not".into(), value: "customer".into() }],
            }),
            ..Default::default()
        },
    )
    .await
    .0;
    let hot_html = if hot.is_empty() {
        empty("No leads yet.")
    } else {
        format!(r#"<div class="card rows">{}</div>"#, hot.iter().map(|c| format!(
            r#"<a class="row crm-row" href="{CONTACTS}{id}/">{av}<div class="body"><span class="title">{name}</span><span class="detail">{email}</span></div><div class="trailing">{chip}<span class="crm-score" title="Lead score">{score}</span></div></a>"#,
            id = esc(&c.id), av = avatar(&c.name, &c.email, ""), name = esc(c.display_name()), email = esc(&c.email), chip = stage_chip(&c.stage), score = c.score,
        )).collect::<String>())
    };

    let feed = repo::recent_events(db, 12).await;
    let feed_html = if feed.is_empty() {
        empty("Activity from members, forms, orders, bookings and journeys appears here.")
    } else {
        format!(r#"<div class="card padded crm-feed">{}</div>"#, feed.iter().map(|(e, name)| format!(
            r#"<a class="crm-feed-item" href="{CONTACTS}{cid}/"><span class="crm-feed-ic">{ic}</span><span><b>{name}</b> <span>{title}</span><small class="muted">{when}</small></span></a>"#,
            cid = esc(&e.contact_id), ic = svg(rules::event_icon(&e.kind)), name = esc(name), title = esc(&e.title), when = esc(&ago(&e.occurred_at)),
        )).collect::<String>())
    };

    let empty_state = if total == 0 {
        format!(
            r#"<div class="card padded lm-empty rise" style="--i:3"><span class="ic tint-blue">{ic}</span><h3>Your contacts will gather here</h3>
<p class="muted">Members, form responses, popup signups, orders, bookings and enquiries become contacts on their own, with everything they did on one timeline. Add someone by hand, or load sample data to look around.</p>
<div class="lm-empty-actions"><a class="btn" href="{CONTACTS}new/">{add} New contact</a><form method="post" action="/vuuut/crm/sample/"><button class="btn tonal" type="submit">{box_} Load sample CRM data</button></form></div></div>"#,
            ic = svg("group"),
            add = svg("add"),
            box_ = svg("box"),
        )
    } else {
        String::new()
    };

    let win_rate = if stats.won_count + stats.lost_count > 0 {
        format!("{}% win rate", stats.won_count * 100 / (stats.won_count + stats.lost_count))
    } else {
        "No deals closed yet".into()
    };
    let body = format!(
        r#"{empty_state}
<div class="dr-tiles rise" style="--i:3">{a}{b}{c}{d}{e}</div>
<div class="crm-overview rise" style="--i:4">
<div><div class="section">Lifecycle</div><div class="card padded crm-funnel">{funnel}</div>
<div class="section">Pipeline · {weighted} weighted</div><div class="card padded"><div class="crm-pipe">{pipeline}</div></div>
<div class="section">Growth</div>{chart}</div>
<div><div class="section">My tasks</div>{tasks_html}
<div class="section">Hottest leads</div>{hot_html}
<div class="section">Latest activity</div>{feed_html}</div></div>"#,
        a = tile("Contacts", &total.to_string(), &format!("+{new30} in 30 days"), Some(CONTACTS), "group", "blue"),
        b = tile(
            "Open pipeline",
            &rules::money(stats.open_value, &cfg.currency),
            &format!("{} open deal{}", stats.open, if stats.open == 1 { "" } else { "s" }),
            Some(DEALS),
            "trending",
            "purple"
        ),
        c = tile(
            "Won · 30 days",
            &rules::money(stats.won_value, &cfg.currency),
            &win_rate,
            Some("/vuuut/crm/deals/?view=won"),
            "star",
            "green"
        ),
        d = tile(
            "Tasks",
            &open_tasks.to_string(),
            &format!("{overdue} overdue · {due_today} today"),
            Some(TASKS),
            "check",
            if overdue > 0 { "amber" } else { "slate" }
        ),
        e = tile(
            "Automations",
            &(live + members_live).to_string(),
            &format!("live · {sent30} emails in 30 days"),
            Some(AUTOMATIONS),
            "flow",
            "teal"
        ),
        weighted = esc(&rules::money(stats.weighted, &cfg.currency)),
    );
    let head = crate::tools::tool_head(
        "crm",
        None,
        &format!(
            r#"<form method="post" action="/vuuut/crm/sync/"><button class="btn text" type="submit" title="Read new members, responses, orders and bookings now">{sync} Sync</button></form><a class="btn tonal" href="{DEALS}new/">{add} New deal</a><a class="btn" href="{CONTACTS}new/">{add} New contact</a>"#,
            sync = svg("repeat"),
            add = svg("add"),
        ),
    );
    crm_page(&actor, "CRM & Automations", head, tabs_for(&state, "overview", &actor).await, flash_banner(&q), body)
}

pub(crate) async fn crm_sync(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let report = repo::sync(&state.db).await;
    vuuut_api::crm::tick(&state).await;
    let msg = match (report.contacts, report.events) {
        (0, 0) => "Everything is up to date.".to_string(),
        (c, e) => format!(
            "Synced: {} new contact{}, {} new activit{}.",
            c,
            if c == 1 { "" } else { "s" },
            e,
            if e == 1 { "y" } else { "ies" }
        ),
    };
    flash_to(BASE, "ok", &msg)
}
