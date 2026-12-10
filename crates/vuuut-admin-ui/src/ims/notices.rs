//! Notices (the notice board: everyone, students & guardians, or staff) and
//! the academic calendar (terms, exams, holidays, events, admissions).

use super::*;

const NOTICES: &str = "/vuuut/ims/notices/";

pub(crate) async fn notices_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let notices = repo::notices(&state.db, None, 500).await;
    let entries = repo::calendar(&state.db, "", 500).await;
    let edit = entries.iter().find(|e| Some(&e.id) == q.get("edit")).cloned().unwrap_or(repo::Entry { kind: "event".into(), ..Default::default() });
    let rows: String = notices
        .iter()
        .map(|n| format!(
            r#"<tr><td><a href="{NOTICES}{id}/"><b>{t}</b></a>{pin}<br><small class="muted">{sum}</small></td><td>{cat}</td><td>{aud}</td><td>{when}</td><td>{st}</td></tr>"#,
            id = esc(&n.id), t = esc(&n.title), pin = if n.pinned != 0 { format!(" {}", chip("scheduled", "Pinned")) } else { String::new() },
            sum = esc(&n.summary), cat = rules::label(rules::NOTICE_CATEGORIES, &n.category), aud = rules::label(rules::AUDIENCES, &n.audience),
            when = date(n.published_at.as_deref().unwrap_or("").get(..10).unwrap_or("")),
            st = if n.is_live() { chip("published", "Published") } else { chip("draft", "Draft") }))
        .collect();
    let cal_rows: String = entries
        .iter()
        .map(|e| format!(
            r#"<tr><td><b>{t}</b><br><small class="muted">{sum}</small></td><td>{k}</td><td>{when}</td><td class="ec-actions"><a class="btn text small" href="{NOTICES}?edit={id}#calendar">Edit</a><form method="post" action="{NOTICES}calendar/{id}/delete/"><button class="btn text small danger" type="submit">Delete</button></form></td></tr>"#,
            t = esc(&e.title), sum = esc(&e.summary), k = rules::label(rules::CALENDAR_KINDS, &e.kind), when = esc(&rules::date_range(&e.starts_on, &e.ends_on)), id = esc(&e.id)))
        .collect();
    let cal_form = format!(
        r#"<form method="post" action="{NOTICES}calendar/" class="ims-inline">{id}{title}{kind}{a}{b}{sum}<button class="btn tonal" type="submit">{label}</button></form>"#,
        id = if edit.id.is_empty() { String::new() } else { format!(r#"<input type="hidden" name="id" value="{}">"#, esc(&edit.id)) },
        title = input("title", "Title", &edit.title, r#" required maxlength="160""#),
        kind = select("kind", "Kind", &list_options(rules::CALENDAR_KINDS), &edit.kind, None, true),
        a = input("starts_on", "From", &edit.starts_on, r#" type="date" required"#),
        b = input("ends_on", "To (optional)", &edit.ends_on, r#" type="date""#),
        sum = input("summary", "Note", &edit.summary, r#" maxlength="300""#),
        label = if edit.id.is_empty() { "Add" } else { "Save" },
    );
    let body = format!(
        r#"{head}{banner}<div class="card ec-table-card rise" style="--i:2">{table}</div>
<div class="section" id="calendar">Academic calendar</div><div class="card ec-table-card">{cal}<div class="ims-inline-wrap">{cal_form}</div></div>"#,
        head = head(&state, &actor, "notices", None, &format!(r#"<a class="btn" href="{NOTICES}new/">{} New notice</a>"#, svg("add"))).await,
        banner = flash_banner(&q),
        table = if rows.is_empty() { r#"<p class="muted" style="padding:16px;margin:0">No notices yet.</p>"#.to_string() } else { format!(r#"<table class="ec-table"><thead><tr><th>Notice</th><th>Category</th><th>For</th><th>Date</th><th></th></tr></thead><tbody>{rows}</tbody></table>"#) },
        cal = if cal_rows.is_empty() { r#"<p class="muted" style="padding:16px;margin:0">Nothing on the calendar yet.</p>"#.to_string() } else { format!(r#"<table class="ec-table"><tbody>{cal_rows}</tbody></table>"#) },
    );
    screen(&actor, "Notices", body)
}

fn notice_form(n: &repo::Notice, action: &str) -> String {
    format!(
        r#"<form id="ims-notice" method="post" action="{action}" class="dr-split"><div><div class="card padded">{title}{summary}{body}{att}</div></div>
<div><div class="section">Publish</div><div class="card padded">{status}{cat}{aud}{when}<div class="ims-switch-row"><span><b>Pin to the top</b></span>{pin}</div></div></div></form>"#,
        title = input("title", "Title", &n.title, r#" required maxlength="160""#),
        summary = input("summary", "Summary (one line)", &n.summary, r#" maxlength="300""#),
        body = textarea("body", "The notice", &n.body, 12, 20000),
        att = input("attachment", "Attachment address (PDF circular, form…)", &n.attachment, r#" maxlength="500""#),
        status = select("status", "Status", &[("published".into(), "Published".into()), ("draft".into(), "Draft".into())], if n.status.is_empty() { "published" } else { &n.status }, None, true),
        cat = select("category", "Category", &list_options(rules::NOTICE_CATEGORIES), if n.category.is_empty() { "general" } else { &n.category }, None, true),
        aud = select("audience", "Who sees it", &list_options(rules::AUDIENCES), if n.audience.is_empty() { "public" } else { &n.audience }, None, true),
        when = input("published_on", "Date", n.published_at.as_deref().and_then(|d| d.get(..10)).unwrap_or(""), r#" type="date""#),
        pin = switch("pinned", n.pinned != 0),
    )
}

pub(crate) async fn notice_new(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let n = repo::Notice { status: "published".into(), audience: "public".into(), published_at: Some(today()), ..Default::default() };
    let body = format!("{}{}{}", crate::tools::tool_head_back("ims", NOTICES, Some("ims-notice"), ""), flash_banner(&q), notice_form(&n, &format!("{NOTICES}new/")));
    screen(&actor, "New notice", body)
}

pub(crate) async fn notice_page(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(n) = (if is_id(&id) { repo::find_notice(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That notice could not be found.");
    };
    let s = ims_settings(&state);
    let view = if n.is_live() && n.audience == "public" && s.enabled {
        format!(r#"<a class="btn text" target="_blank" href="{}">{} View</a>"#, esc(&vuuut_api::ims::public_url(&state, &s, &format!("/institute/notices/{}/", n.slug))), svg("open"))
    } else {
        String::new()
    };
    let body = format!(
        r#"{}{}{}<form method="post" action="{NOTICES}{id}/delete/" style="margin-top:14px" data-confirm="Delete this notice"><button class="btn tonal danger small" type="submit">{del} Delete</button></form>"#,
        crate::tools::tool_head_back("ims", NOTICES, Some("ims-notice"), &view),
        flash_banner(&q),
        notice_form(&n, &format!("{NOTICES}{}/", esc(&n.id))),
        id = esc(&n.id),
        del = svg("delete"),
    );
    screen(&actor, &n.title, body)
}

async fn notice_from(state: &AppState, f: &HashMap<String, String>, id: Option<&str>) -> Result<repo::Notice, &'static str> {
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let title = vuuut_core::directory::clean(&get("title"), 160);
    if title.is_empty() {
        return Err("Give the notice a title.");
    }
    let existing = match id {
        Some(i) => repo::find_notice(&state.db, i).await,
        None => None,
    };
    let slug = match existing.as_ref().map(|n| n.slug.clone()).filter(|s| !s.is_empty()) {
        Some(s) => s,
        None => repo::unique_slug(&state.db, "ims_notices", &title, id).await,
    };
    let status = if get("status") == "draft" { "draft" } else { "published" };
    let day = rules::date_or_empty(&get("published_on"));
    let published_at = if !day.is_empty() {
        Some(format!("{day} 08:00:00"))
    } else if status == "published" {
        Some(existing.and_then(|n| n.published_at).unwrap_or_else(vuuut_core::dates::now_db))
    } else {
        None
    };
    Ok(repo::Notice {
        title,
        slug,
        category: rules::pick(rules::NOTICE_CATEGORIES, &get("category")).to_string(),
        summary: vuuut_core::directory::clean(&get("summary"), 300),
        body: vuuut_core::directory::clean_text(&get("body"), 20000),
        audience: rules::pick(rules::AUDIENCES, &get("audience")).to_string(),
        pinned: (get("pinned") == "1") as i64,
        attachment: rules::safe_url(&get("attachment")),
        status: status.into(),
        published_at,
        ..Default::default()
    })
}

pub(crate) async fn notice_create(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<HashMap<String, String>>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{NOTICES}new/");
    let n = match notice_from(&state, &f, None).await {
        Ok(n) => n,
        Err(m) => return flash_to(&back, "error", m),
    };
    match repo::save_notice(&state.db, None, &n).await {
        Ok(id) => flash_to(&format!("{NOTICES}{id}/"), "ok", if n.is_live() { "Published." } else { "Saved as a draft." }),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn notice_save(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>, Form(f): Form<HashMap<String, String>>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{NOTICES}{id}/");
    if !is_id(&id) {
        return flash_to(NOTICES, "error", "That notice could not be found.");
    }
    let n = match notice_from(&state, &f, Some(&id)).await {
        Ok(n) => n,
        Err(m) => return flash_to(&back, "error", m),
    };
    match repo::save_notice(&state.db, Some(&id), &n).await {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn notice_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if is_id(&id) && repo::delete_notice(&state.db, &id).await.is_ok() {
        return flash_to(NOTICES, "ok", "Deleted.");
    }
    flash_to(NOTICES, "error", "That could not be deleted.")
}

pub(crate) async fn entry_save(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<HashMap<String, String>>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{NOTICES}#calendar");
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
        return flash_to(&format!("{NOTICES}#calendar"), "ok", "Deleted.");
    }
    flash_to(NOTICES, "error", "That could not be deleted.")
}
