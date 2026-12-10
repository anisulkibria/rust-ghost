//! Reports: posts members flagged, with who flagged them and why, and the
//! action beside each. Acting on the post (hiding or deleting it) closes
//! every open report about it; "Dismiss" closes one without acting.

use super::*;

const REPORTS: &str = "/vuuut/forums/reports/";

pub(crate) async fn reports_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = forum_settings(&state);
    let status = match q.get("status").map(String::as_str) { Some("resolved") => "resolved", Some("dismissed") => "dismissed", _ => "open" };
    let list = repo::reports(&state.db, status, 200).await;
    let post_ids: Vec<String> = list.iter().map(|r| r.post_id.clone()).collect();
    let posts = repo::posts_by_ids(&state.db, &post_ids).await;
    let mut people: Vec<String> = list.iter().map(|r| r.reporter_id.clone()).collect();
    people.extend(posts.values().map(|p| p.member_id.clone()));
    let people = repo::profiles_by_ids(&state.db, &people).await;
    let tids: Vec<String> = posts.values().map(|p| p.topic_id.clone()).collect();
    let topics = repo::topics_by_ids(&state.db, &tids).await;
    let back = format!("{REPORTS}?status={status}");
    let rows: String = list.iter().map(|r| {
        let reporter = people.get(&r.reporter_id);
        let what = match posts.get(&r.post_id) {
            Some(p) => post_row(&s, p, people.get(&p.member_id), topics.get(&p.topic_id), &back),
            None => r#"<p class="muted">The post has since been deleted.</p>"#.to_string(),
        };
        let suspend = posts.get(&r.post_id).and_then(|p| people.get(&p.member_id)).filter(|a| a.active()).map(|a| {
            format!(
                r#"<form method="post" action="/vuuut/forums/members/{}/" data-confirm="Suspend @{}?|They can still read, but cannot post, like or report."><input type="hidden" name="action" value="suspend"><input type="hidden" name="back" value="{}"><button class="btn text small" type="submit">Suspend the author</button></form>"#,
                esc(&a.member_id), esc(&a.username), esc(&back),
            )
        }).unwrap_or_default();
        format!(
            r#"<div class="card padded cm-report"><div class="cm-report-head"><span>Reported by <b>{who}</b> · {ago}</span>{reason}</div><div class="rows">{what}</div>
<div class="cm-report-acts">{suspend}{close}</div></div>"#,
            who = esc(reporter.map(|p| p.display_name.as_str()).unwrap_or("a former member")),
            ago = esc(&when(&r.created_at)),
            reason = if r.reason.is_empty() { r#"<span class="muted">No reason given</span>"#.to_string() } else { format!(r#"<blockquote>{}</blockquote>"#, esc(&r.reason)) },
            close = if r.status == "open" {
                format!(r#"<form method="post" action="{REPORTS}{id}/"><input type="hidden" name="action" value="dismiss"><button class="btn text small" type="submit">Dismiss</button></form><form method="post" action="{REPORTS}{id}/"><input type="hidden" name="action" value="resolve"><button class="btn text small" type="submit">Mark handled</button></form>"#, id = esc(&r.id))
            } else {
                format!(r#"<span class="chip tonal">{}{}</span>"#, esc(&r.status), if r.note.is_empty() { String::new() } else { format!(" · {}", esc(&r.note)) })
            },
        )
    }).collect();
    let seg = |k: &str, l: &str| format!(r#"<a class="seg{on}" href="{REPORTS}?status={k}">{l}</a>"#, on = if k == status { " on" } else { "" });
    page_for_role(
        actor.role,
        "Forum reports",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}<div class="seg-bar rise" style="--i:2;margin:16px 0 12px">{a}{b}{c}</div><div class="cm-reports rise" style="--i:3">{body}</div>"#,
            head = crate::tools::tool_head_back("forums", BASE, None, ""),
            tabs = tabs_for(&state, "reports", &actor).await,
            banner = flash_banner(&q),
            a = seg("open", "Open"),
            b = seg("resolved", "Handled"),
            c = seg("dismissed", "Dismissed"),
            body = if rows.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">Nothing reported.</p></div>"#.to_string() } else { rows },
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn report_action(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>, Form(f): Form<ActionForm>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(REPORTS, "error", "That report could not be found.");
    }
    let Some(r) = repo::find_report(&state.db, &id).await else { return flash_to(REPORTS, "error", "That report could not be found.") };
    let status = match f.action.as_str() { "dismiss" => "dismissed", "resolve" => "resolved", _ => return flash_to(REPORTS, "error", "Unknown action.") };
    let _ = repo::set_report_status(&state.db, &r.id, status).await;
    flash_to(REPORTS, "ok", if status == "dismissed" { "Dismissed." } else { "Marked as handled." })
}
