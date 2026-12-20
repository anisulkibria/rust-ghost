//! CRM → Deals: the pipeline board, won and lost, and one deal.
//!
//! The board works without script: each card has a stage menu that posts.
//! `crm.js` adds dragging, which posts the same move asking for JSON; the
//! server decides and the card goes back if it refuses.

use super::*;

pub(crate) fn status_chip(status: &str) -> &'static str {
    match status {
        "won" => r#"<span class="chip published">Won</span>"#,
        "lost" => r#"<span class="chip error">Lost</span>"#,
        _ => r#"<span class="chip scheduled">Open</span>"#,
    }
}

fn deal_card(d: &repo::Deal, cfg: &rules::Config, staff: &[(String, String)]) -> String {
    let stage_opts: String = cfg.pipeline.iter().map(|s| opt(&s.key, &s.label, &d.stage)).collect();
    let overdue =
        d.expected_close.as_deref().is_some_and(|c| c < chrono::Utc::now().format("%Y-%m-%d").to_string().as_str());
    format!(
        r#"<article class="crm-card" draggable="true" data-id="{id}"><a class="crm-card-title" href="{DEALS}{id}/">{title}</a>
<span class="crm-card-value">{value}</span>
<span class="crm-card-meta">{who}{close}</span>
<form class="crm-card-move" method="post" action="{DEALS}{id}/move/"><select name="stage" aria-label="Move to stage" onchange="this.form.requestSubmit()">{stage_opts}</select><noscript><button class="btn text small" type="submit">Move</button></noscript></form>
{owner}</article>"#,
        id = esc(&d.id),
        title = esc(&d.title),
        value = esc(&rules::money(d.value_cents, &d.currency)),
        who = match (d.contact_name.is_empty(), d.company_name.is_empty()) {
            (false, false) => format!("{} · {}", esc(&d.contact_name), esc(&d.company_name)),
            (false, true) => esc(&d.contact_name),
            (true, false) => esc(&d.company_name),
            _ => String::new(),
        },
        close = d
            .expected_close
            .as_deref()
            .map(|c| format!(
                r#"<span class="crm-card-close{}">{} {}</span>"#,
                if overdue { " late" } else { "" },
                svg("calendar"),
                esc(c)
            ))
            .unwrap_or_default(),
        owner = staff_name(staff, d.owner_id.as_deref())
            .map(|n| format!(
                r#"<span class="crm-card-owner" title="{n}">{}</span>"#,
                esc(&rules::initials(n, n)),
                n = esc(n)
            ))
            .unwrap_or_default(),
    )
}

pub(crate) async fn deals_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let db = &state.db;
    let cfg = repo::config(db).await;
    let staff = repo::staff(db).await;
    let view = q.get("view").map(String::as_str).filter(|v| matches!(*v, "won" | "lost")).unwrap_or("board");
    let mine = q.get("who").map(String::as_str) == Some("me");
    let stats = repo::deal_stats(db, &cfg, &repo::ago(30)).await;
    let seg = |key: &str, label: &str, href: &str| {
        format!(r#"<a class="seg{}" href="{href}">{label}</a>"#, if key == view { " on" } else { "" })
    };
    let bar = format!(
        r#"<div class="crm-task-bar rise" style="--i:2"><div class="seg-bar">{a}{b}{c}</div>{who}
<p class="muted crm-deal-sum">{open} open · {value} · weighted {weighted}</p></div>"#,
        a = seg("board", "Pipeline", DEALS),
        b = seg("won", "Won", "/vuuut/crm/deals/?view=won"),
        c = seg("lost", "Lost", "/vuuut/crm/deals/?view=lost"),
        who = if view == "board" {
            format!(
                r#"<div class="seg-bar"><a class="seg{}" href="{DEALS}">Everyone's</a><a class="seg{}" href="{DEALS}?who=me">Mine</a></div>"#,
                if mine { "" } else { " on" },
                if mine { " on" } else { "" }
            )
        } else {
            String::new()
        },
        open = stats.open,
        value = esc(&rules::money(stats.open_value, &cfg.currency)),
        weighted = esc(&rules::money(stats.weighted, &cfg.currency)),
    );
    let body = if view == "board" {
        let deals = repo::open_deals(db, mine.then_some(actor.user.id.as_str())).await;
        let cols: String = cfg.pipeline.iter().map(|s| {
            let here: Vec<&repo::Deal> = deals.iter().filter(|d| d.stage == s.key).collect();
            let total: i64 = here.iter().map(|d| d.value_cents).sum();
            format!(
                r#"<section class="crm-col" data-stage="{key}"><header><b>{label}</b><span class="crm-count">{n}</span><small class="muted">{total} · {p}%</small></header>
<div class="crm-col-body">{cards}<p class="crm-col-empty"{hide}>Drop deals here</p></div>
<a class="crm-col-add" href="{DEALS}new/?stage={key}">{add} Add deal</a></section>"#,
                key = esc(&s.key), label = esc(&s.label), n = here.len(), total = esc(&rules::money(total, &cfg.currency)), p = s.probability,
                cards = here.iter().map(|d| deal_card(d, &cfg, &staff)).collect::<String>(),
                hide = if here.is_empty() { "" } else { " hidden" },
                add = svg("add"),
            )
        }).collect();
        format!(
            r#"{bar}<div class="crm-board rise" style="--i:3" id="crm-board">{cols}</div><script src="{assets}/crm.js?v={hash}" defer></script>"#,
            assets = crate::ASSETS,
            hash = contacts::script_hash()
        )
    } else {
        let deals = repo::closed_deals(db, view, 200).await;
        let rows = if deals.is_empty() {
            empty(if view == "won" { "No deals won yet." } else { "No deals lost." })
        } else {
            format!(r#"<div class="card rows">{}</div>"#, deals.iter().map(|d| format!(
                r#"<a class="row crm-row" href="{DEALS}{id}/"><div class="body"><span class="title">{t}</span><span class="detail">{who}{reason}</span></div><div class="trailing"><b>{v}</b><span class="muted">{when}</span></div></a>"#,
                id = esc(&d.id), t = esc(&d.title), v = esc(&rules::money(d.value_cents, &d.currency)),
                who = esc(&[d.contact_name.as_str(), d.company_name.as_str()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · ")),
                reason = if d.lost_reason.is_empty() { String::new() } else { format!(" — {}", esc(&d.lost_reason)) },
                when = esc(&d.closed_at.as_deref().map(ago).unwrap_or_default()),
            )).collect::<String>())
        };
        format!(r#"{bar}<div class="rise" style="--i:3">{rows}</div>"#)
    };
    let head = crate::tools::tool_head_back(
        "crm",
        BASE,
        None,
        &format!(r#"<a class="btn" href="{DEALS}new/">{} New deal</a>"#, svg("add")),
    );
    crm_page(&actor, "Deals", head, tabs_for(&state, "deals", &actor).await, flash_banner(&q), body)
}

async fn deal_form(state: &AppState, d: &repo::Deal, cfg: &rules::Config, action: &str, submit: &str) -> String {
    let staff = repo::staff(&state.db).await;
    let contacts = repo::contact_options(&state.db, 500).await;
    let companies = repo::company_options(&state.db).await;
    let mut contact_opts = opt("", "None", d.contact_id.as_deref().unwrap_or(""));
    // Keep the current contact choosable even when it is not among the recent ones.
    if let Some(cid) = &d.contact_id {
        if !contacts.iter().any(|(id, _)| id == cid) {
            contact_opts.push_str(&opt(cid, &d.contact_name, cid));
        }
    }
    contact_opts.push_str(
        &contacts.iter().map(|(id, n)| opt(id, n, d.contact_id.as_deref().unwrap_or(""))).collect::<String>(),
    );
    let company_opts = opt("", "From the contact", d.company_id.as_deref().unwrap_or(""))
        + &*companies.iter().map(|(id, n)| opt(id, n, d.company_id.as_deref().unwrap_or(""))).collect::<String>();
    format!(
        r#"<form class="card padded" method="post" action="{action}" id="crm-deal">
<label class="field"><input name="title" value="{title}" placeholder=" " required maxlength="191"><span>Deal name</span></label>
<div class="grid2"><label class="field"><input name="value" value="{value}" placeholder=" " inputmode="decimal" maxlength="20"><span>Value ({cur})</span></label>
<label class="field fixed"><select name="stage">{stages}</select><span>Stage</span>{SELECT_CARET}</label></div>
<div class="grid2"><label class="field fixed"><select name="contact_id">{contact_opts}</select><span>Contact</span>{SELECT_CARET}</label>
<label class="field fixed"><select name="company_id">{company_opts}</select><span>Company</span>{SELECT_CARET}</label></div>
<div class="grid2"><label class="field fixed"><input type="date" name="expected_close" value="{close}"><span>Expected close</span></label>
<label class="field fixed"><select name="owner_id">{owners}</select><span>Owner</span>{SELECT_CARET}</label></div>
<label class="field"><textarea name="notes" rows="3" placeholder=" " maxlength="20000">{notes}</textarea><span>Notes</span></label>
<button class="btn" type="submit">{check} {submit}</button></form>"#,
        title = esc(&d.title),
        value = if d.value_cents > 0 {
            esc(&format!("{}.{:02}", d.value_cents / 100, d.value_cents % 100).trim_end_matches(".00").to_string())
        } else {
            String::new()
        },
        cur = esc(&cfg.currency),
        stages = cfg.pipeline.iter().map(|s| opt(&s.key, &s.label, &d.stage)).collect::<String>(),
        close = esc(d.expected_close.as_deref().unwrap_or("")),
        owners = staff_options(&staff, d.owner_id.as_deref().unwrap_or(""), "Nobody"),
        notes = esc(&d.notes),
        check = svg("check"),
    )
}

fn read_deal(f: &F) -> repo::DealInput {
    repo::DealInput {
        title: f.get("title"),
        value_cents: rules::parse_money(&f.get("value")),
        stage: f.get("stage"),
        contact_id: f.id("contact_id"),
        company_id: f.id("company_id"),
        owner_id: f.id("owner_id"),
        expected_close: Some(f.get("expected_close")).filter(|s| !s.is_empty()),
        notes: f.get("notes"),
    }
}

pub(crate) async fn deal_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let cfg = repo::config(&state.db).await;
    let contact = match q.get("contact").and_then(|c| valid_id(c)) {
        Some(c) => repo::find_contact(&state.db, &c).await,
        None => None,
    };
    let d = repo::Deal {
        title: contact
            .as_ref()
            .map(|c| if c.company_name.is_empty() { c.display_name().to_string() } else { c.company_name.clone() })
            .unwrap_or_default(),
        stage: q
            .get("stage")
            .filter(|s| cfg.stage(s).is_some())
            .cloned()
            .unwrap_or_else(|| cfg.first_stage().to_string()),
        contact_id: contact.as_ref().map(|c| c.id.clone()),
        contact_name: contact.as_ref().map(|c| c.display_name().to_string()).unwrap_or_default(),
        company_id: q
            .get("company")
            .and_then(|c| valid_id(c))
            .or_else(|| contact.as_ref().and_then(|c| c.company_id.clone())),
        owner_id: Some(actor.user.id.clone()),
        expected_close: Some((chrono::Utc::now() + chrono::Duration::days(30)).format("%Y-%m-%d").to_string()),
        ..Default::default()
    };
    let body = format!(
        r#"<div class="crm-narrow rise" style="--i:2">{}</div>"#,
        deal_form(&state, &d, &cfg, &format!("{DEALS}new/"), "Create deal").await
    );
    crm_page(
        &actor,
        "New deal",
        crate::tools::tool_head_back("crm", DEALS, None, ""),
        tabs_for(&state, "deals", &actor).await,
        flash_banner(&q),
        body,
    )
}

pub(crate) async fn deal_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let cfg = repo::config(&state.db).await;
    match repo::save_deal(&state.db, None, &read_deal(&F(form)), &cfg).await {
        Ok(id) => {
            vuuut_api::crm::tick(&state).await;
            flash_to(&format!("{DEALS}{id}/"), "ok", "Deal created.")
        }
        Err(e) => flash_to(&format!("{DEALS}new/"), "error", &e.message()),
    }
}

pub(crate) async fn deal_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(id) = valid_id(&id) else {
        return not_found_page_for(actor.role, &actor.user, "That deal could not be found.");
    };
    let db = &state.db;
    let Some(d) = repo::find_deal(db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That deal could not be found.");
    };
    let cfg = repo::config(db).await;
    let staff = repo::staff(db).await;
    let acts = repo::activities_for(db, "deal", &id).await;
    let base = format!("{DEALS}{id}/");
    let stage = cfg.stage(&d.stage);
    // A progress strip of the pipeline with this deal's place lit.
    let pos = cfg.pipeline.iter().position(|s| s.key == d.stage).unwrap_or(0);
    let strip: String = cfg.pipeline.iter().enumerate().map(|(i, s)| format!(
        r#"<form method="post" action="{base}move/"><input type="hidden" name="stage" value="{k}"><button class="crm-step{cls}" type="submit"{dis}>{l}</button></form>"#,
        k = esc(&s.key), l = esc(&s.label),
        cls = if d.status != "open" { "" } else if i < pos { " past" } else if i == pos { " on" } else { "" },
        dis = if d.status != "open" { " disabled" } else { "" },
    )).collect();
    let close = if d.status == "open" {
        format!(
            r#"<div class="crm-close"><form method="post" action="{base}close/"><input type="hidden" name="won" value="1"><button class="btn crm-won" type="submit">{star} Won</button></form>
<form method="post" action="{base}close/" class="crm-inline"><input type="hidden" name="won" value="0"><label class="field" style="margin:0"><input name="reason" placeholder=" " maxlength="300"><span>Why lost? (optional)</span></label><button class="btn tonal" type="submit">Lost</button></form></div>"#,
            star = svg("star"),
        )
    } else {
        format!(
            r#"<div class="crm-close">{} <span class="muted">{}{}</span><form method="post" action="{base}reopen/"><button class="btn text" type="submit">Reopen</button></form></div>"#,
            status_chip(&d.status),
            esc(&d.closed_at.as_deref().map(ago).unwrap_or_default()),
            if d.lost_reason.is_empty() { String::new() } else { format!(" — {}", esc(&d.lost_reason)) }
        )
    };
    let acts_html = if acts.is_empty() {
        empty("No notes or tasks on this deal yet.")
    } else {
        format!(r#"<div class="card padded crm-timeline">{}</div>"#, acts.iter().map(|a| format!(
            r#"<div class="crm-tl-item crm-tl-staff"><span class="crm-tl-ic tint-blue">{ic}</span><div class="crm-tl-body"><div class="crm-tl-head"><b>{label}{subject}</b><small class="muted">{when}</small></div>{body}</div></div>"#,
            ic = svg(rules::activity_icon(&a.kind)), label = esc(rules::activity_label(&a.kind)),
            subject = if a.subject.is_empty() { String::new() } else { format!(" · {}", esc(&a.subject)) },
            when = esc(&a.due_at.as_deref().filter(|_| a.kind == "task" && a.done_at.is_none()).map(|d| format!("due {}", ago(d))).unwrap_or_else(|| ago(&a.created_at))),
            body = if a.body.is_empty() { String::new() } else { format!(r#"<div class="crm-tl-text">{}</div>"#, esc(&a.body).replace('\n', "<br>")) },
        )).collect::<String>())
    };
    let note = format!(
        r#"<form class="card padded crm-composer" method="post" action="{base}activities/"><div class="crm-kinds">{kinds}</div>
<label class="field"><textarea name="body" rows="2" placeholder=" " required maxlength="20000"></textarea><span>Add a note, call, meeting or task</span></label>
<div class="crm-composer-foot"><label class="field fixed crm-due" style="margin:0"><input type="date" name="due"><span>Due (tasks)</span></label><button class="btn" type="submit">{add} Add</button></div></form>"#,
        kinds = rules::ACTIVITY_KINDS.iter().enumerate().map(|(i, (k, l, ic))| format!(r#"<label class="crm-kind"><input type="radio" name="kind" value="{k}"{c}><span>{ic} {l}</span></label>"#, c = if i == 0 { " checked" } else { "" }, ic = svg(ic))).collect::<String>(),
        add = svg("add"),
    );
    let body = format!(
        r#"<div class="rise" style="--i:2"><section class="card padded crm-deal-hero"><div><h2>{title}</h2><p class="crm-hero-sub"><b>{value}</b>{stage_l}{who}{owner}</p></div>{close}</section>
<div class="crm-steps">{strip}</div>
<div class="crm-contact-grid"><div>{note}<div class="section">Activity</div>{acts_html}</div>
<aside>{form}<form method="post" action="{base}delete/" data-confirm="Delete this deal?" class="crm-danger"><button class="btn text small danger" type="submit">{del} Delete deal</button></form></aside></div></div>"#,
        title = esc(&d.title),
        value = esc(&rules::money(d.value_cents, &d.currency)),
        stage_l = stage.map(|s| format!(" · {} ({}%)", esc(&s.label), s.probability)).unwrap_or_default(),
        who = d
            .contact_id
            .as_ref()
            .map(|c| format!(r#" · <a href="{CONTACTS}{}/">{}</a>"#, esc(c), esc(&d.contact_name)))
            .unwrap_or_default()
            + &*d
                .company_id
                .as_ref()
                .map(|c| format!(r#" · <a href="{COMPANIES}{}/">{}</a>"#, esc(c), esc(&d.company_name)))
                .unwrap_or_default(),
        owner = staff_name(&staff, d.owner_id.as_deref()).map(|n| format!(" · {}", esc(n))).unwrap_or_default(),
        form = deal_form(&state, &d, &cfg, &base, "Save").await,
        del = svg("delete"),
    );
    crm_page(
        &actor,
        &d.title,
        crate::tools::tool_head_back("crm", DEALS, None, ""),
        tabs_for(&state, "deals", &actor).await,
        flash_banner(&q),
        body,
    )
}

pub(crate) async fn deal_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(DEALS, "error", "That deal could not be found.") };
    let cfg = repo::config(&state.db).await;
    match repo::save_deal(&state.db, Some(&id), &read_deal(&F(form)), &cfg).await {
        Ok(_) => flash_to(&format!("{DEALS}{id}/"), "ok", "Saved."),
        Err(e) => flash_to(&format!("{DEALS}{id}/"), "error", &e.message()),
    }
}

/// Move to a stage. With `Accept: application/json` (the board's drag) the
/// answer is JSON; otherwise a redirect back to where the form was.
pub(crate) async fn deal_move(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let json =
        headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|v| v.contains("application/json"));
    let reply = |ok: bool, msg: &str, back: &str| -> Response {
        if json {
            let code = if ok { StatusCode::OK } else { StatusCode::UNPROCESSABLE_ENTITY };
            (code, axum::Json(serde_json::json!({ "ok": ok, "message": msg }))).into_response()
        } else {
            flash_to(back, if ok { "ok" } else { "error" }, msg)
        }
    };
    let Some(id) = valid_id(&id) else { return reply(false, "That deal could not be found.", DEALS) };
    let f = F(form);
    let cfg = repo::config(&state.db).await;
    let Some(stage) = cfg.stage(&f.get("stage")).cloned() else {
        return reply(false, "That stage does not exist.", DEALS);
    };
    let Some(d) = repo::find_deal(&state.db, &id).await else {
        return reply(false, "That deal could not be found.", DEALS);
    };
    if d.status != "open" {
        return reply(false, "Reopen the deal before moving it.", &format!("{DEALS}{id}/"));
    }
    let back = if headers
        .get(header::REFERER)
        .and_then(|r| r.to_str().ok())
        .is_some_and(|r| r.contains(&format!("/deals/{id}/")))
    {
        format!("{DEALS}{id}/")
    } else {
        DEALS.to_string()
    };
    match repo::move_deal(&state.db, &id, &stage.key, f.id("before").as_deref()).await {
        Ok(()) => reply(true, &format!("Moved to {}.", stage.label), &back),
        Err(e) => reply(false, &e.message(), &back),
    }
}

pub(crate) async fn deal_close(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(DEALS, "error", "That deal could not be found.") };
    let f = F(form);
    let won = f.get("won") == "1";
    match repo::close_deal(&state.db, &id, won, &f.get("reason")).await {
        Ok(()) => {
            vuuut_api::crm::tick(&state).await;
            flash_to(&format!("{DEALS}{id}/"), "ok", if won { "Won. Nicely done." } else { "Marked lost." })
        }
        Err(e) => flash_to(&format!("{DEALS}{id}/"), "error", &e.message()),
    }
}

pub(crate) async fn deal_reopen(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(DEALS, "error", "That deal could not be found.") };
    let _ = repo::reopen_deal(&state.db, &id).await;
    flash_to(&format!("{DEALS}{id}/"), "ok", "Reopened.")
}

pub(crate) async fn deal_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(DEALS, "error", "That deal could not be found.") };
    match repo::delete_deal(&state.db, &id).await {
        Ok(()) => flash_to(DEALS, "ok", "Deal deleted."),
        Err(e) => flash_to(&format!("{DEALS}{id}/"), "error", &e.message()),
    }
}

pub(crate) async fn deal_activity(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(id) = valid_id(&id) else { return flash_to(DEALS, "error", "That deal could not be found.") };
    let back = format!("{DEALS}{id}/");
    let Some(d) = repo::find_deal(&state.db, &id).await else {
        return flash_to(DEALS, "error", "That deal could not be found.");
    };
    let f = F(form);
    let input = repo::ActivityInput {
        kind: f.get("kind"),
        subject: String::new(),
        body: f.get("body"),
        contact_id: d.contact_id.clone(),
        company_id: d.company_id.clone(),
        deal_id: Some(id.clone()),
        owner_id: d.owner_id.clone(),
        due_at: tasks::due_from(&f.get("due"), &f.get("kind")),
    };
    match repo::add_activity(&state.db, &input, &actor.user.id).await {
        Ok(_) => flash_to(&back, "ok", "Added."),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}
