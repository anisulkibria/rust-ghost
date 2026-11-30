//! Reports: what members flagged — a post, a person or a group — with who
//! flagged it and why, and the action to take right beside it. Acting on
//! the thing (hiding a post, suspending someone) closes every open report
//! about it; "Dismiss" closes one without acting.

use super::*;

const REPORTS: &str = "/ghost/communities/reports/";

pub(crate) async fn reports_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = community_settings(&state);
    let status = match q.get("status").map(String::as_str) { Some("resolved") => "resolved", Some("dismissed") => "dismissed", _ => "open" };
    let list = repo::reports(&state.db, status, 200).await;
    let mut ids: Vec<String> = list.iter().map(|r| r.reporter_id.clone()).collect();
    ids.extend(list.iter().filter(|r| r.target_kind == "member").map(|r| r.target_id.clone()));
    let mut posts = HashMap::new();
    for r in list.iter().filter(|r| r.target_kind == "post") {
        if let Some(p) = repo::find_post(&state.db, &r.target_id).await {
            ids.push(p.member_id.clone());
            posts.insert(r.target_id.clone(), p);
        }
    }
    let people = repo::profiles_by_ids(&state.db, &ids).await;
    let now = chrono::Utc::now();
    let rows: String = list.iter().map(|r| {
        let reporter = people.get(&r.reporter_id);
        let back = format!("{REPORTS}?status={status}");
        let (what, actions) = match r.target_kind.as_str() {
            "post" => match posts.get(&r.target_id) {
                Some(p) => (
                    post_row(&s, p, people.get(&p.member_id), None, &back),
                    String::new(),
                ),
                None => (r#"<p class="muted">The post has since been deleted.</p>"#.to_string(), String::new()),
            },
            "member" => match people.get(&r.target_id) {
                Some(p) => (
                    format!(r#"<div class="row dr-listing">{}<div class="body"><span class="title">{} <span class="muted">@{}</span></span><span class="detail"><a href="{}" target="_blank" rel="noopener">View profile</a></span></div></div>"#, avatar(Some(p)), esc(&p.display_name), esc(&p.handle), public_href(&s, &format!("/community/members/{}/", p.handle))),
                    if p.status == "active" { format!(r#"<form method="post" action="{MEMBERS}{}/" data-confirm="Suspend @{}?"><input type="hidden" name="action" value="suspend"><input type="hidden" name="back" value="{}"><button class="btn tonal small" type="submit">Suspend</button></form>"#, esc(&p.member_id), esc(&p.handle), esc(&back)) } else { String::new() },
                ),
                None => (r#"<p class="muted">That person has left the community.</p>"#.to_string(), String::new()),
            },
            _ => (format!(r#"<p class="muted">{} {}</p>"#, esc(&r.target_kind), esc(&r.target_id)), String::new()),
        };
        format!(
            r#"<div class="card padded cm-report"><div class="cm-report-head"><span>Reported by <b>{who}</b> · {ago}</span>{reason}</div><div class="rows">{what}</div>
<div class="cm-report-acts">{actions}{close}</div></div>"#,
            who = esc(reporter.map(|p| p.display_name.as_str()).unwrap_or("a former member")),
            ago = esc(&repo::parse_time(&r.created_at).map(|d| rules::ago(d, now)).unwrap_or_default()),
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
        "Community reports",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}<div class="seg-bar rise" style="--i:2;margin:16px 0 12px">{a}{b}{c}</div><div class="cm-reports rise" style="--i:3">{body}</div>"#,
            head = crate::tools::tool_head_back("communities", BASE, None, ""),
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
