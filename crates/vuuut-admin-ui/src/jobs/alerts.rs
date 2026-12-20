//! Job alerts: who has asked to be emailed new jobs, for which search, and
//! whether they confirmed. Staff can remove one (somebody asked by reply),
//! or send the due digests now instead of waiting for the next run. The
//! addresses are personal data: Editor and above, and the confirm and
//! unsubscribe tokens are never shown.

use super::*;

const ALERTS: &str = "/vuuut/jobs/alerts/";

pub(crate) async fn alerts_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = job_settings(&state);
    let alerts = repo::alerts(&state.db, 1000).await;
    let counts = repo::alert_counts(&state.db).await;
    let categories = repo::categories(&state.db).await;
    let rows: String = alerts
        .iter()
        .map(|a| {
            let cat = a.category_id.as_deref().and_then(|id| categories.iter().find(|c| c.id == id)).map(|c| c.name.as_str());
            format!(
                r#"<div class="row dr-listing"><span class="lm-avatar">{initial}</span>
<div class="body"><span class="title">{email} <span class="chip {chip}">{status}</span> <span class="chip tonal">{freq}</span></span>
<span class="detail">{what} · since {since}{last}</span></div>
<div class="trailing"><form method="post" action="{ALERTS}{id}/delete/" data-confirm="Remove this alert|{email} will get no more job alerts for this search."><button class="icon-btn" type="submit" title="Remove">{del}</button></form></div></div>"#,
                initial = esc(&a.email.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default()),
                email = esc(&a.email),
                chip = if a.status == "active" { "published" } else { "scheduled" },
                status = if a.status == "active" { "Active" } else { "Not confirmed" },
                freq = esc(if a.frequency == "weekly" { "Weekly" } else { "Daily" }),
                what = esc(&a.input().describe(cat)),
                since = date(&a.created_at),
                last = a.last_sent_at.as_deref().filter(|_| a.status == "active").map(|l| format!(" · last checked {}", date(l))).unwrap_or_default(),
                id = esc(&a.id),
                del = svg("delete"),
            )
        })
        .collect();
    page_for_role(
        actor.role,
        "Job alerts",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}{off}
<p class="muted dr-lead">{active} active · {pending} waiting for confirmation. Visitors sign up on the board; each confirms by email, and every alert email has a one-click unsubscribe link. Digests go out {schedule}.</p>
<div class="rise" style="--i:2">{body}</div>"#,
            head = crate::tools::tool_head_back("jobs", BASE, None, &format!(r#"<form method="post" action="{ALERTS}send/"><button class="btn tonal" type="submit">{} Send due alerts now</button></form>"#, svg("mail"))),
            tabs = tabs_for(&state, "alerts", &actor).await,
            banner = flash_banner(&q),
            off = if s.alerts { String::new() } else { r#"<div class="banner warn rise" style="--i:1">Job alerts are switched off in Settings — nobody can sign up and no digests are sent.</div>"#.to_string() },
            active = counts.get("active").copied().unwrap_or(0),
            pending = counts.get("pending").copied().unwrap_or(0),
            schedule = "daily or weekly, as each subscriber chose",
            body = if alerts.is_empty() {
                r#"<div class="card padded"><p class="muted" style="margin:0">Nobody has signed up yet. The “Get new jobs by email” box is beside every search on the board.</p></div>"#.to_string()
            } else {
                format!(r#"<div class="card rows">{rows}</div>"#)
            },
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn alert_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(ALERTS, "error", "That alert could not be found.");
    }
    match repo::delete_alert(&state.db, &id).await {
        Ok(()) => flash_to(ALERTS, "ok", "Alert removed."),
        Err(_) => flash_to(ALERTS, "error", "That could not be removed."),
    }
}

pub(crate) async fn alerts_send(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let n = vuuut_api::jobs::run_alerts(&state).await;
    flash_to(
        ALERTS,
        "ok",
        &match n {
            0 => "Nothing was due — every subscriber is up to date.".to_string(),
            1 => "Sent 1 alert email.".to_string(),
            n => format!("Sent {n} alert emails."),
        },
    )
}
