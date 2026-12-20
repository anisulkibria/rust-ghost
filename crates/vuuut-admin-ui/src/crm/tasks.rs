//! CRM → Tasks: everything somebody has to do, by due date.

use super::*;

/// A task's due time from a date field: end of the working day, UTC.
pub(crate) fn due_from(date: &str, kind: &str) -> Option<String> {
    if kind != "task" {
        return None;
    }
    chrono::NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").ok().map(|d| format!("{d} 17:00:00"))
}

/// One task as a row with a tick box. `back` is where the toggle returns to.
pub(crate) fn task_row(t: &repo::Activity, staff: &[(String, String)], back: &str) -> String {
    let done = t.done_at.is_some();
    let who = staff_name(staff, t.owner_id.as_deref()).map(|n| format!(" · {}", esc(n))).unwrap_or_default();
    format!(
        r#"<div class="row crm-task{cls}"><form method="post" action="{TASKS}{id}/done/"><input type="hidden" name="done" value="{flip}"><input type="hidden" name="back" value="{back}">
<button class="crm-tick" type="submit" title="{tip}" aria-label="{tip}">{tick}</button></form>
<div class="body"><span class="title">{subject}</span><span class="detail">{contact}{deal}{who}</span></div><div class="trailing">{due}</div></div>"#,
        cls = if done { " done" } else { "" },
        id = esc(&t.id),
        flip = if done { "0" } else { "1" },
        back = esc(back),
        tip = if done { "Mark not done" } else { "Mark done" },
        tick = if done { svg("check") } else { String::new() },
        subject = esc(if t.subject.is_empty() { t.body.lines().next().unwrap_or("Task") } else { &t.subject }),
        contact = t
            .contact_id
            .as_ref()
            .map(|c| format!(r#"<a href="{CONTACTS}{}/">{}</a>"#, esc(c), esc(&t.contact_name)))
            .unwrap_or_default(),
        deal = t
            .deal_id
            .as_ref()
            .map(|d| format!(
                r#"{}<a href="{DEALS}{}/">{}</a>"#,
                if t.contact_id.is_some() { " · " } else { "" },
                esc(d),
                esc(&t.deal_title)
            ))
            .unwrap_or_default(),
        due = due_chip(t.due_at.as_deref(), done),
    )
}

pub(crate) async fn tasks_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let db = &state.db;
    let view = q
        .get("view")
        .map(String::as_str)
        .filter(|v| matches!(*v, "open" | "overdue" | "today" | "upcoming" | "done"))
        .unwrap_or("open");
    let mine = q.get("who").map(String::as_str) != Some("all");
    let owner = mine.then_some(actor.user.id.as_str());
    let list = repo::tasks(db, view, owner).await;
    let (open, overdue, today) = repo::task_counts(db, owner).await;
    let staff = repo::staff(db).await;
    let contacts = repo::contact_options(db, 300).await;
    let who = if mine { "" } else { "&amp;who=all" };
    let chip = |key: &str, label: String| {
        format!(
            r#"<a class="seg{on}" href="{TASKS}?view={key}{who}">{label}</a>"#,
            on = if key == view { " on" } else { "" },
            label = esc(&label)
        )
    };
    let back = format!("{TASKS}?view={view}{}", if mine { "" } else { "&who=all" });
    let rows = if list.is_empty() {
        empty(match view {
            "done" => "Nothing finished yet.",
            "overdue" => "Nothing overdue.",
            "today" => "Nothing due today.",
            _ => "Nothing to do. Add a task below, or let a journey create them.",
        })
    } else {
        format!(
            r#"<div class="card rows">{}</div>"#,
            list.iter().map(|t| task_row(t, &staff, &back)).collect::<String>()
        )
    };
    let contact_opts = opt("", "No contact", "") + &*contacts.iter().map(|(id, n)| opt(id, n, "")).collect::<String>();
    let body = format!(
        r#"<div class="crm-task-bar rise" style="--i:2"><div class="seg-bar">{a}{b}{c}{d}{e}</div>
<div class="seg-bar"><a class="seg{m_on}" href="{TASKS}?view={view}">Mine</a><a class="seg{a_on}" href="{TASKS}?view={view}&amp;who=all">Everyone's</a></div></div>
<form class="card padded crm-quick-task rise" style="--i:3" method="post" action="{TASKS}new/">
<label class="field" style="margin:0;flex:2"><input name="subject" placeholder=" " required maxlength="300"><span>New task</span></label>
<label class="field fixed" style="margin:0"><input type="date" name="due" value="{tomorrow}"><span>Due</span></label>
<label class="field fixed" style="margin:0"><select name="contact_id">{contact_opts}</select><span>Contact</span>{SELECT_CARET}</label>
<label class="field fixed" style="margin:0"><select name="owner_id">{owners}</select><span>Assign to</span>{SELECT_CARET}</label>
<button class="btn" type="submit">{add} Add</button></form>
<div class="rise" style="--i:4">{rows}</div>"#,
        a = chip("open", format!("Open · {open}")),
        b = chip("overdue", format!("Overdue · {overdue}")),
        c = chip("today", format!("Today · {today}")),
        d = chip("upcoming", "Upcoming".into()),
        e = chip("done", "Done".into()),
        m_on = if mine { " on" } else { "" },
        a_on = if mine { "" } else { " on" },
        tomorrow = (chrono::Utc::now() + chrono::Duration::days(1)).format("%Y-%m-%d"),
        owners = staff_options(&staff, &actor.user.id, "Nobody"),
        add = svg("add"),
    );
    crm_page(
        &actor,
        "Tasks",
        crate::tools::tool_head_back("crm", BASE, None, ""),
        tabs_for(&state, "tasks", &actor).await,
        flash_banner(&q),
        body,
    )
}

pub(crate) async fn task_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let f = F(form);
    let contact_id = f.id("contact_id");
    let company_id = match &contact_id {
        Some(c) => repo::find_contact(&state.db, c).await.and_then(|c| c.company_id),
        None => None,
    };
    let input = repo::ActivityInput {
        kind: "task".into(),
        subject: f.get("subject"),
        body: String::new(),
        contact_id,
        company_id,
        deal_id: f.id("deal_id"),
        owner_id: f.id("owner_id"),
        due_at: due_from(&f.get("due"), "task"),
    };
    let back = f.get("back");
    let back = if back.starts_with("/vuuut/crm/") && !back.contains("//") { back } else { TASKS.to_string() };
    match repo::add_activity(&state.db, &input, &actor.user.id).await {
        Ok(_) => flash_to(&back, "ok", "Task added."),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn task_done(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let f = F(form);
    let back = f.get("back");
    let back = if back.starts_with("/vuuut/crm/") && !back.contains("//") { back } else { TASKS.to_string() };
    let Some(id) = valid_id(&id) else { return flash_to(&back, "error", "That task could not be found.") };
    let done = f.get("done") == "1";
    match repo::set_task_done(&state.db, &id, done).await {
        Ok(()) => flash_to(&back, "ok", if done { "Done." } else { "Reopened." }),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}
