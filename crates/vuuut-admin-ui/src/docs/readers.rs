//! Feedback — what readers wrote under a page — and Searches — what they
//! looked for.

use super::*;

const FEEDBACK: &str = "/vuuut/docs/feedback/";
const SEARCHES: &str = "/vuuut/docs/searches/";

pub(crate) async fn feedback_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let done = q.get("show").is_some_and(|s| s == "done");
    let list = repo::feedback(&state.db, if done { "done" } else { "new" }).await;
    let spaces = all_spaces(&state).await;
    let articles = repo::articles(&state.db, None).await;
    let rows: String = list
        .iter()
        .map(|f| {
            let a = articles.iter().find(|a| a.id == f.article_id);
            let s = a.and_then(|a| spaces.iter().find(|s| s.id == a.space_id));
            let page = match (a, s) {
                (Some(a), Some(s)) => format!(r#"<a href="{}">{}</a>"#, article_href(s, &a.id), esc(&a.title)),
                _ => "A page that is gone".into(),
            };
            let from = if f.email.is_empty() {
                "No address left".to_string()
            } else {
                let subject = a.map(|a| a.title.as_str()).unwrap_or("");
                let query = form_urlencoded::byte_serialize(subject.as_bytes()).collect::<String>().replace('+', "%20");
                format!(r#"<a href="mailto:{0}?subject={query}">{0}</a>"#, esc(&f.email))
            };
            format!(
                r#"<article class="card padded dc-said"><header><b>{page}</b><span class="chip {chip}">{verdict}</span></header><p class="dc-quote">{comment}</p><footer><span class="muted">{from}, {day}</span>
<form method="post" action="{FEEDBACK}{id}/"><input type="hidden" name="show" value="{show}"><button class="btn small tonal" name="action" value="{act}">{act_label}</button><button class="btn small text danger" name="action" value="delete" data-dc-ask="Delete this feedback? This cannot be undone.">Delete</button></form></footer></article>"#,
                chip = if f.helpful != 0 { "published" } else { "error" },
                verdict = if f.helpful != 0 { "Helpful" } else { "Not helpful" },
                comment = esc(&f.comment),
                day = esc(&day(&f.created_at)),
                id = esc(&f.id),
                show = if done { "done" } else { "new" },
                act = if done { "new" } else { "done" },
                act_label = if done { "Move back" } else { "Done" },
            )
        })
        .collect();
    let body = format!(
        r#"{}{}<nav class="seg-bar" aria-label="Show"><a class="seg{}" href="{FEEDBACK}">New</a><a class="seg{}" href="{FEEDBACK}?show=done">Done</a></nav>{}"#,
        crate::tools::tool_head("docs", None, ""),
        flash_banner(&q),
        if done { "" } else { " on" },
        if done { " on" } else { "" },
        if rows.is_empty() {
            format!(
                r#"<div class="card nb-empty"><p class="muted">{}</p></div>"#,
                if done { "Nothing here." } else { "No new feedback. What readers write under a page arrives here." }
            )
        } else {
            format!(r#"<div class="dc-saids rise" style="--i:2">{rows}</div>"#)
        }
    );
    screen(&actor, "Feedback", body)
}

pub(crate) async fn feedback_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back =
        if f.get("show").is_some_and(|s| s == "done") { format!("{FEEDBACK}?show=done") } else { FEEDBACK.into() };
    if !is_id(&id) {
        return flash_to(&back, "error", "That could not be found.");
    }
    let (done, message) = match f.get("action").map(String::as_str) {
        Some("delete") => (repo::delete_feedback(&state.db, &id).await, "Deleted."),
        Some("new") => (repo::set_feedback_status(&state.db, &id, "new").await, "Moved back to New."),
        _ => (repo::set_feedback_status(&state.db, &id, "done").await, "Marked as done."),
    };
    match done {
        Ok(()) => flash_to(&back, "ok", message),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn searches_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let missing = q.get("show").is_some_and(|s| s == "missing");
    let all = repo::searched(&state.db, rules::SEARCH_LOG_DAYS).await;
    let spaces = all_spaces(&state).await;
    let rows: String = all
        .iter()
        .filter(|s| !missing || s.results == 0)
        .take(200)
        .map(|s| {
            let space = spaces.iter().find(|x| x.id == s.space_id);
            format!(
                r#"<tr><td><b>{}</b></td><td>{}</td><td class="num">{}</td><td class="num">{}</td><td>{}</td></tr>"#,
                esc(&s.query),
                esc(space.map(|x| x.name.as_str()).unwrap_or("")),
                s.times,
                if s.results == 0 {
                    r#"<span class="chip error">None</span>"#.to_string()
                } else {
                    s.results.to_string()
                },
                esc(&day(&s.last)),
            )
        })
        .collect();
    let logging = vuuut_api::docs::settings(&state).log_searches;
    let body = format!(
        r#"{}{}<nav class="seg-bar" aria-label="Show"><a class="seg{}" href="{SEARCHES}">Every search</a><a class="seg{}" href="{SEARCHES}?show=missing">Found nothing</a></nav>{}
<p class="muted">Searches are kept for {} days, without who searched.{}</p>{}"#,
        crate::tools::tool_head("docs", None, ""),
        flash_banner(&q),
        if missing { "" } else { " on" },
        if missing { " on" } else { "" },
        if rows.is_empty() {
            r#"<div class="card nb-empty"><p class="muted">No searches here yet.</p></div>"#.to_string()
        } else {
            format!(
                r#"<div class="card ec-table-card rise" style="--i:2"><table class="ec-table"><thead><tr><th>Words</th><th>In</th><th class="num">Times</th><th class="num">Pages found</th><th>Last</th></tr></thead><tbody>{rows}</tbody></table></div>"#
            )
        },
        rules::SEARCH_LOG_DAYS,
        if logging { "" } else { " Keeping them is turned off in Settings." },
        if all.is_empty() {
            String::new()
        } else {
            format!(
                r#"<form method="post" action="{SEARCHES}clear/"><button class="btn text small danger" type="submit" data-dc-ask="Delete every kept search?">Delete all searches</button></form>"#
            )
        },
    );
    screen(&actor, "Searches", body)
}

pub(crate) async fn searches_clear(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    match repo::clear_searches(&state.db).await {
        Ok(()) => flash_to(SEARCHES, "ok", "Every kept search is deleted."),
        Err(_) => flash_to(SEARCHES, "error", "They could not be deleted."),
    }
}
