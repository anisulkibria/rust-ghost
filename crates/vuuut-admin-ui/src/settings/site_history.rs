//! Settings → History: the site's audit log (the `actions` table).
//!
//! A Tool until 2026-12-10, when it became a settings group with two tabs
//! over the address it always had:
//!
//! * **Activity** (`/vuuut/history/`) — the log, filtered by Ghost's
//!   exclusion chips, a page at a time, in the site's timezone, with a CSV
//!   export of whatever the filters show.
//! * **Settings** (`/vuuut/history/settings/`) — how long entries are kept,
//!   how many a page shows, and whether automatic entries (no staff member
//!   behind them) are listed.
//!
//! Pruning itself is `vuuut_db::repos::actions`: it runs as entries are
//! recorded, at most hourly, and once straight away when the period is saved.
//! Security's report reads the same table, so the period applies there too —
//! the setting says so.

use super::*;
use vuuut_db::repos::actions as log;

const BASE: &str = "/vuuut/history/";
const SETTINGS_PATH: &str = "/vuuut/history/settings/";

const SETTING_PAGE_SIZE: &str = "history_page_size";
const SETTING_SHOW_SYSTEM: &str = "history_show_system";

/// Entries per page the screen offers; anything else reads as the default.
const PAGE_SIZES: &[i64] = &[25, 50, 100, 200];
const DEFAULT_PAGE_SIZE: i64 = 50;

/// The most rows one CSV export carries.
const EXPORT_LIMIT: i64 = 50_000;

/// Which resource types each of Ghost's history filter groups covers. The
/// port records a few names Ghost does not, so each group names its own.
pub(crate) const HISTORY_RESOURCES: &[(&str, &str, &[&str])] = &[
    ("post", "Posts", &["post"]),
    ("page", "Pages", &["page"]),
    ("tag", "Tags", &["tag"]),
    ("tier", "Tiers & offers", &["tier", "product", "offer"]),
    ("setting", "Settings & staff", &["user", "users", "setting", "settings", "integrations", "members", "db"]),
];

pub(crate) const HISTORY_EVENTS: &[(&str, &str)] =
    &[("added", "Added"), ("edited", "Edited"), ("deleted", "Deleted"), ("published", "Published")];

fn page_size_from(stored: &str) -> i64 {
    stored.trim().parse::<i64>().ok().filter(|n| PAGE_SIZES.contains(n)).unwrap_or(DEFAULT_PAGE_SIZE)
}

struct Prefs {
    retention_days: i64,
    page_size: i64,
    show_system: bool,
}

fn prefs(state: &AppState) -> Prefs {
    Prefs {
        retention_days: log::retention_from(&state.settings.get_str(log::RETENTION_SETTING).unwrap_or_default()),
        page_size: page_size_from(&state.settings.get_str(SETTING_PAGE_SIZE).unwrap_or_default()),
        // On unless somebody turned it off: an unseeded key shows everything.
        show_system: state.settings.get_str(SETTING_SHOW_SYSTEM).map(|v| v != "false").unwrap_or(true),
    }
}

fn retention_label(days: i64) -> String {
    match days {
        0 => "Forever".into(),
        365 => "1 year".into(),
        730 => "2 years".into(),
        d => format!("{d} days"),
    }
}

/// The Activity and Settings tabs, the `tool-tabs` bar Staffs uses.
fn tabs(active: &str) -> String {
    let tab = |k: &str, icon: &str, label: &str, href: &str| {
        let on = k == active;
        format!(
            r#"<a class="tt-tab{on}" href="{href}"{current}>{ic}<span>{label}</span></a>"#,
            on = if on { " on" } else { "" },
            current = if on { r#" aria-current="page""# } else { "" },
            ic = svg(icon),
        )
    };
    format!(
        r#"<nav class="tool-tabs rise" style="--i:1" aria-label="History">{}{}</nav>"#,
        tab("activity", "history", "Activity", BASE),
        tab("settings", "tune", "Settings", SETTINGS_PATH),
    )
}

// ---------------------------------------------------------------------------
// the filtered query, shared by the screen and the export
// ---------------------------------------------------------------------------

/// What the chips leave in. Ghost's history filters are exclusions:
/// everything shows until you untick something. A submitted form is marked,
/// so a first load — where no box has been touched — is not read as
/// "everything excluded".
struct Filter {
    filtered: bool,
    excluded_events: Vec<&'static str>,
    excluded_names: Vec<&'static str>,
    show_system: bool,
}

impl Filter {
    fn from_query(q: &HashMap<String, String>, show_system: bool) -> Self {
        let filtered = q.contains_key("f");
        let excluded_events =
            HISTORY_EVENTS.iter().map(|(v, _)| *v).filter(|v| filtered && !q.contains_key(&format!("e_{v}"))).collect();
        // Expand the excluded groups to the resource names they actually cover.
        let excluded_names = HISTORY_RESOURCES
            .iter()
            .filter(|(k, _, _)| filtered && !q.contains_key(&format!("r_{k}")))
            .flat_map(|(_, _, names)| names.iter().copied())
            .collect();
        Filter { filtered, excluded_events, excluded_names, show_system }
    }

    fn shows_event(&self, v: &str) -> bool {
        !self.excluded_events.contains(&v)
    }

    fn shows_resource(&self, k: &str) -> bool {
        !self.filtered
            || HISTORY_RESOURCES
                .iter()
                .any(|(key, _, names)| *key == k && !names.iter().any(|n| self.excluded_names.contains(n)))
    }

    /// The chips as a query string, for the pager and the export link.
    fn query_string(&self) -> String {
        if !self.filtered {
            return String::new();
        }
        let mut s = form_urlencoded::Serializer::new(String::new());
        s.append_pair("f", "1");
        for (v, _) in HISTORY_EVENTS {
            if self.shows_event(v) {
                s.append_pair(&format!("e_{v}"), "1");
            }
        }
        for (k, _, _) in HISTORY_RESOURCES {
            if self.shows_resource(k) {
                s.append_pair(&format!("r_{k}"), "1");
            }
        }
        s.finish()
    }

    /// `limit` and `offset` are numbers this module worked out, never text
    /// from the request, so they are written into the statement.
    async fn fetch(&self, state: &AppState, limit: i64, offset: i64) -> Vec<Entry> {
        let mut sql = String::from(
            "SELECT a.event, a.resource_type, a.resource_id, a.created_at, u.name \
             FROM actions a LEFT JOIN users u ON u.id = a.actor_id WHERE 1=1",
        );
        for _ in &self.excluded_events {
            sql.push_str(" AND a.event != ?");
        }
        for _ in &self.excluded_names {
            sql.push_str(" AND a.resource_type != ?");
        }
        if !self.show_system {
            sql.push_str(" AND u.id IS NOT NULL");
        }
        sql.push_str(&format!(" ORDER BY a.created_at DESC LIMIT {} OFFSET {}", limit.max(1), offset.max(0)));

        let mut query = sqlx::query_as::<_, (String, String, Option<String>, String, Option<String>)>(&sql);
        for e in &self.excluded_events {
            query = query.bind(*e);
        }
        for r in &self.excluded_names {
            query = query.bind(*r);
        }
        query
            .fetch_all(&state.db)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|(event, resource_type, resource_id, created_at, actor)| Entry {
                event,
                resource_type,
                resource_id,
                created_at,
                actor: actor.map(|a| a.trim().to_string()).filter(|a| !a.is_empty()),
            })
            .collect()
    }
}

struct Entry {
    event: String,
    resource_type: String,
    resource_id: Option<String>,
    created_at: String,
    /// `None` for the scheduler, an integration, or a removed staff member.
    actor: Option<String>,
}

impl Entry {
    fn actor_label(&self) -> &str {
        self.actor.as_deref().unwrap_or("System")
    }

    /// Where the entry's subject can still be opened: posts and pages that
    /// were not the thing deleted.
    fn link(&self) -> Option<String> {
        let id = self.resource_id.as_deref().filter(|id| !id.is_empty())?;
        if self.event == "deleted" {
            return None;
        }
        match self.resource_type.as_str() {
            "post" => Some(format!("/vuuut/posts/{id}/")),
            "page" => Some(format!("/vuuut/pages/{id}/")),
            // A Workflows event: the id is the post it is about.
            "workflow" => Some(format!("/vuuut/posts/{id}/")),
            _ => None,
        }
    }
}

fn when(stored: &str, timezone: &str) -> String {
    let date = vuuut_core::dates::short_date_in_zone(stored, timezone);
    let time = vuuut_core::dates::clock_in_zone(stored, timezone);
    if date.is_empty() {
        return stored.to_string();
    }
    format!("{date} at {time}")
}

fn timezone(state: &AppState) -> String {
    state.settings.get_str("timezone").unwrap_or_else(|| "Etc/UTC".into())
}

// ---------------------------------------------------------------------------
// Activity
// ---------------------------------------------------------------------------

pub(crate) async fn history_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let p = prefs(&state);
    let filter = Filter::from_query(&q, p.show_system);
    let page: i64 = q.get("page").and_then(|v| v.parse().ok()).filter(|n| *n >= 1 && *n <= 100_000).unwrap_or(1);
    // One more than a page, to know whether there is an older one.
    let mut entries = filter.fetch(&state, p.page_size + 1, (page - 1) * p.page_size).await;
    let has_older = entries.len() as i64 > p.page_size;
    entries.truncate(p.page_size as usize);

    let chip = |name: String, label: &str, on: bool| {
        format!(
            r#"<label class="fchip"><input type="checkbox" name="{name}" value="1"{ck} onchange="this.form.submit()"><span class="ck">{check}</span>{label}</label>"#,
            name = esc(&name),
            label = esc(label),
            ck = if on { " checked" } else { "" },
            check = svg("check"),
        )
    };
    let filter_bar = format!(
        r#"<form method="get" action="{BASE}" class="card padded rise" style="--i:2">
<input type="hidden" name="f" value="1">
<span class="detail" style="display:block;margin-bottom:8px">Event</span>
<div class="chips">{events}</div>
<span class="detail" style="display:block;margin:14px 0 8px">Resource</span>
<div class="chips">{resources}</div>
<noscript><div style="margin-top:12px"><button class="btn tonal small" type="submit">Apply</button></div></noscript>
</form>"#,
        events =
            HISTORY_EVENTS.iter().map(|(v, l)| chip(format!("e_{v}"), l, filter.shows_event(v))).collect::<String>(),
        resources = HISTORY_RESOURCES
            .iter()
            .map(|(k, l, _)| chip(format!("r_{k}"), l, filter.shows_resource(k)))
            .collect::<String>(),
    );

    let tz = timezone(&state);
    let mut rows = String::new();
    if entries.is_empty() {
        rows = if page > 1 {
            r#"<div class="row"><div class="body"><span class="muted">Nothing further back.</span></div></div>"#.into()
        } else {
            r#"<div class="row"><div class="body"><span class="muted">Nothing has happened yet — edits and publishes show up here.</span></div></div>"#.into()
        };
    }
    for e in &entries {
        let subject = esc(&e.resource_type);
        let subject = match e.link() {
            Some(href) => format!(r#"<a href="{}">{subject}</a>"#, esc(&href)),
            None => subject,
        };
        rows.push_str(&format!(
            r#"<div class="row"><span class="ic tint-{tint}">{ic}</span>
<div class="body"><span class="title">{actor} {event} {subject}</span><span class="detail">{when}</span></div>
<div class="trailing"><span class="chip tonal" title="{rid_full}">{rid}</span></div></div>"#,
            tint = if e.actor.is_some() { "slate" } else { "amber" },
            ic = svg(if e.actor.is_some() { "history" } else { "settings" }),
            actor = esc(e.actor_label()),
            event = esc(&e.event),
            when = esc(&when(&e.created_at, &tz)),
            rid_full = esc(e.resource_id.as_deref().unwrap_or("")),
            rid = esc(e.resource_id.as_deref().map(|r| &r[..8.min(r.len())]).unwrap_or("—")),
        ));
    }

    let qs = filter.query_string();
    let page_link = |n: i64| {
        let mut s = qs.clone();
        if n > 1 {
            if !s.is_empty() {
                s.push('&');
            }
            s.push_str(&format!("page={n}"));
        }
        if s.is_empty() {
            BASE.to_string()
        } else {
            format!("{BASE}?{s}")
        }
    };
    let pager = if page > 1 || has_older {
        format!(
            r#"<div class="rise" style="--i:4;display:flex;gap:8px;align-items:center;justify-content:flex-end;margin-top:10px">{newer}<span class="muted">Page {page}</span>{older}</div>"#,
            newer = if page > 1 {
                format!(r#"<a class="btn tonal small" href="{}">Newer</a>"#, esc(&page_link(page - 1)))
            } else {
                String::new()
            },
            older = if has_older {
                format!(r#"<a class="btn tonal small" href="{}">Older</a>"#, esc(&page_link(page + 1)))
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };

    let export_href = if qs.is_empty() { format!("{BASE}export.csv") } else { format!("{BASE}export.csv?{qs}") };
    let export =
        format!(r#"<a class="btn text" href="{}" data-no-boost>{} Export CSV</a>"#, esc(&export_href), svg("import"),);
    let kept = match p.retention_days {
        0 => "Entries are kept forever.".to_string(),
        d => format!("Entries older than {} are removed.", retention_label(d).to_lowercase()),
    };
    let system_note = if p.show_system { "" } else { " Automatic entries are hidden." };

    page_for_role(
        actor_role,
        "History",
        "settings",
        Some(&user),
        &format!(
            r#"{head}{tabs}
<div class="section">Filter</div>
{filter_bar}
<div class="section">Site activity</div>
<div class="card rows rise" style="--i:3">{rows}</div>
{pager}
<p class="muted" style="margin:8px 0 0 16px">{kept}{system_note} <a href="{SETTINGS_PATH}">Change</a></p>"#,
            head = crate::settings_head("history", None, &export),
            tabs = tabs("activity"),
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn history_export(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let p = prefs(&state);
    let entries = Filter::from_query(&q, p.show_system).fetch(&state, EXPORT_LIMIT, 0).await;
    let tz = timezone(&state);
    let cell = |v: &str| format!("\"{}\"", vuuut_core::forms::csv_safe(v).replace('"', "\"\""));
    let mut out = String::from("when_utc,when_local,actor,event,resource_type,resource_id\n");
    for e in &entries {
        out.push_str(
            &[
                cell(&e.created_at),
                cell(&when(&e.created_at, &tz)),
                cell(e.actor_label()),
                cell(&e.event),
                cell(&e.resource_type),
                cell(e.resource_id.as_deref().unwrap_or("")),
            ]
            .join(","),
        );
        out.push('\n');
    }
    crate::ads::csv_response(out, &format!("history-{}.csv", crate::export_date_stamp()))
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

pub(crate) async fn history_settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let p = prefs(&state);

    let (count, oldest): (i64, Option<String>) =
        sqlx::query_as("SELECT COUNT(*), MIN(created_at) FROM actions").fetch_one(&state.db).await.unwrap_or((0, None));
    let stored = match (count, oldest) {
        (0, _) | (_, None) => "Nothing is stored yet.".to_string(),
        (n, Some(o)) => format!(
            "{} stored, the oldest from {}.",
            if n == 1 { "1 entry".to_string() } else { format!("{n} entries") },
            when(&o, &timezone(&state)),
        ),
    };

    let select = |name: &str, title: &str, options: String| {
        format!(
            r#"<div class="selbox"><select name="{name}" aria-label="{title}" form="history-settings">{options}</select>{car}</div>"#,
            name = esc(name),
            title = esc(title),
            car = SELECT_CARET,
        )
    };
    let option = |value: i64, label: &str, on: bool| {
        format!(r#"<option value="{value}"{sel}>{}</option>"#, esc(label), sel = if on { " selected" } else { "" })
    };
    let row = |icon: &str, tint: &str, title: &str, detail: &str, control: String| {
        format!(
            r#"<div class="row"><span class="ic tint-{tint}">{ic}</span>
<div class="body"><span class="title">{title}</span><span class="detail">{detail}</span></div>
<div class="trailing">{control}</div></div>"#,
            ic = svg(icon),
            title = esc(title),
            detail = esc(detail),
        )
    };

    let retention = row(
        "history",
        "slate",
        "Keep history for",
        "Older entries are deleted for good. Security's sign-in and access report reads the same log.",
        select(
            log::RETENTION_SETTING,
            "Keep history for",
            log::RETENTION_DAYS.iter().map(|d| option(*d, &retention_label(*d), *d == p.retention_days)).collect(),
        ),
    );
    let page_size = row(
        "list",
        "blue",
        "Entries per page",
        "How many entries the Activity tab lists before Older.",
        select(
            SETTING_PAGE_SIZE,
            "Entries per page",
            PAGE_SIZES.iter().map(|n| option(*n, &n.to_string(), *n == p.page_size)).collect(),
        ),
    );
    let system = row(
        "settings",
        "amber",
        "Show automatic entries",
        "Changes with no staff member behind them — scheduled publishing, integrations, imports. They are still recorded when hidden.",
        format!(
            r#"<label class="switch"><input type="checkbox" name="{SETTING_SHOW_SYSTEM}" value="1"{ck} form="history-settings"><span class="track"><span class="thumb"></span></span></label>"#,
            ck = if p.show_system { " checked" } else { "" },
        ),
    );

    page_for_role(
        actor_role,
        "History settings",
        "settings",
        Some(&user),
        &format!(
            r#"{head}{tabs}{banner}
<form method="post" action="{SETTINGS_PATH}" id="history-settings">
<div class="settings">
<div class="section">Retention</div>
<div class="card rows rise" style="--i:2">{retention}</div>
<p class="muted" style="margin:8px 0 0 16px">{stored}</p>
<div class="section">Display</div>
<div class="card rows rise" style="--i:3">{page_size}{system}</div>
</div>
</form>"#,
            head = crate::settings_head("history", Some("history-settings"), ""),
            tabs = tabs("settings"),
            banner = flash_banner(&q),
            stored = esc(&stored),
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn history_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(posted): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response();
    }
    // Only values the page offered are stored; a forged retention period
    // would otherwise be a way to empty the audit log.
    let retention = log::retention_from(posted.get(log::RETENTION_SETTING).map(String::as_str).unwrap_or(""));
    let page_size = page_size_from(posted.get(SETTING_PAGE_SIZE).map(String::as_str).unwrap_or(""));
    // An unchecked checkbox is absent from the post, not present-and-false.
    let show_system = posted.get(SETTING_SHOW_SYSTEM).is_some_and(|v| v == "1");

    let saved = state
        .settings
        .set_many(
            &state.db,
            &[
                (log::RETENTION_SETTING, serde_json::json!(retention.to_string())),
                (SETTING_PAGE_SIZE, serde_json::json!(page_size.to_string())),
                (SETTING_SHOW_SYSTEM, serde_json::Value::Bool(show_system)),
            ],
        )
        .await;
    if saved.is_err() {
        return crate::tools::tool_flash(SETTINGS_PATH, "error", "Saving failed — check the logs.");
    }
    let message = match log::prune_now(&state.db).await {
        Ok(0) | Err(_) => "History settings saved.".to_string(),
        Ok(1) => "History settings saved. 1 old entry was removed.".to_string(),
        Ok(n) => format!("History settings saved. {n} old entries were removed."),
    };
    crate::tools::tool_flash(SETTINGS_PATH, "ok", &message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_offered_page_sizes_are_kept() {
        assert_eq!(page_size_from("100"), 100);
        for bad in ["", "7", "-1", "1000000", "all"] {
            assert_eq!(page_size_from(bad), DEFAULT_PAGE_SIZE, "{bad}");
        }
    }

    #[test]
    fn an_untouched_filter_excludes_nothing_and_adds_no_query() {
        let f = Filter::from_query(&HashMap::new(), true);
        assert!(f.excluded_events.is_empty() && f.excluded_names.is_empty());
        assert_eq!(f.query_string(), "");
    }

    #[test]
    fn a_submitted_filter_round_trips_through_its_query_string() {
        let q: HashMap<String, String> = [("f", "1"), ("e_edited", "1"), ("r_post", "1")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let f = Filter::from_query(&q, true);
        assert!(f.shows_event("edited") && !f.shows_event("deleted"));
        assert!(f.shows_resource("post") && !f.shows_resource("tag"));
        let again: HashMap<String, String> = form_urlencoded::parse(f.query_string().as_bytes()).into_owned().collect();
        assert_eq!(again, q);
    }
}
