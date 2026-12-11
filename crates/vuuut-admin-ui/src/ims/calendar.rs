//! The academic calendar: terms, exams, holidays, events, admissions.
//! Notices are not here: the institute's notices live in Tools → Notice
//! board (its visible boards for everyone, the hidden "Student notices"
//! board for the portal), since migration 0078.

use super::*;

const CALENDAR: &str = "/vuuut/ims/calendar/";

pub(crate) async fn calendar_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let entries = repo::calendar(&state.db, "", 500).await;
    let edit = entries.iter().find(|e| Some(&e.id) == q.get("edit")).cloned().unwrap_or(repo::Entry { kind: "event".into(), ..Default::default() });
    let cal_rows: String = entries
        .iter()
        .map(|e| format!(
            r#"<tr><td><b>{t}</b><br><small class="muted">{sum}</small></td><td>{k}</td><td>{when}</td><td class="ec-actions"><a class="btn text small" href="{CALENDAR}?edit={id}#calendar">Edit</a><form method="post" action="{CALENDAR}{id}/delete/"><button class="btn text small danger" type="submit">Delete</button></form></td></tr>"#,
            t = esc(&e.title), sum = esc(&e.summary), k = rules::label(rules::CALENDAR_KINDS, &e.kind), when = esc(&rules::date_range(&e.starts_on, &e.ends_on)), id = esc(&e.id)))
        .collect();
    let cal_form = format!(
        r#"<form method="post" action="{CALENDAR}" class="ims-inline">{id}{title}{kind}{a}{b}{sum}<button class="btn tonal" type="submit">{label}</button></form>"#,
        id = if edit.id.is_empty() { String::new() } else { format!(r#"<input type="hidden" name="id" value="{}">"#, esc(&edit.id)) },
        title = input("title", "Title", &edit.title, r#" required maxlength="160""#),
        kind = select("kind", "Kind", &list_options(rules::CALENDAR_KINDS), &edit.kind, None, true),
        a = input("starts_on", "From", &edit.starts_on, r#" type="date" required"#),
        b = input("ends_on", "To (optional)", &edit.ends_on, r#" type="date""#),
        sum = input("summary", "Note", &edit.summary, r#" maxlength="300""#),
        label = if edit.id.is_empty() { "Add" } else { "Save" },
    );
    let body = format!(
        r#"{head}{banner}<div class="section" id="calendar">Academic calendar</div><div class="card ec-table-card rise" style="--i:2">{cal}<div class="ims-inline-wrap">{cal_form}</div></div>
<div class="card padded rise" style="--i:3;margin-top:16px"><p style="margin:0"><b>Notices</b> are written in Tools → Notice board. Its visible boards are the institute's public notices; notices on the hidden <b>Student notices</b> board (address <code>{student}</code>) show only in the student &amp; guardian portal.</p><p style="margin:12px 0 0"><a class="btn tonal" href="/vuuut/notices/">{ic} Open the Notice board</a></p></div>"#,
        head = head(&state, &actor, "calendar", None, "").await,
        banner = flash_banner(&q),
        cal = if cal_rows.is_empty() { r#"<p class="muted" style="padding:16px;margin:0">Nothing on the calendar yet.</p>"#.to_string() } else { format!(r#"<table class="ec-table"><tbody>{cal_rows}</tbody></table>"#) },
        student = rules::STUDENT_NOTICES_BOARD,
        ic = svg("campaign"),
    );
    screen(&actor, "Calendar", body)
}

pub(crate) async fn entry_save(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<HashMap<String, String>>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{CALENDAR}#calendar");
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let title = vuuut_core::directory::clean(&get("title"), 160);
    let starts = rules::date_or_empty(&get("starts_on"));
    if title.is_empty() || starts.is_empty() {
        return flash_to(&back, "error", "Give it a title and a date.");
    }
    let ends = rules::date_or_empty(&get("ends_on"));
    if !ends.is_empty() && ends < starts {
        return flash_to(&back, "error", "It ends before it starts.");
    }
    let e = repo::Entry { title, kind: rules::pick(rules::CALENDAR_KINDS, &get("kind")).to_string(), starts_on: starts, ends_on: ends, summary: vuuut_core::directory::clean(&get("summary"), 300), ..Default::default() };
    match repo::save_entry(&state.db, id_of(f.get("id")).as_deref(), &e).await {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn entry_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if is_id(&id) && repo::delete_entry(&state.db, &id).await.is_ok() {
        return flash_to(&format!("{CALENDAR}#calendar"), "ok", "Deleted.");
    }
    flash_to(CALENDAR, "error", "That could not be deleted.")
}
