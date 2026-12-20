//! CRM → Segments: saved audiences built from rules, counted live.

use super::*;

/// One rule row. Values come from a menu (stage, activity, owner, yes/no) or
/// a text box; `crm.js` shows the one the field needs, and without script
/// both show and the server reads the right one.
pub(crate) fn rule_row(r: &rules::Rule, staff: &[(String, String)], prefix: &str) -> String {
    let kind = rules::field_kind(&r.field).unwrap_or("text");
    let field_opts: String = rules::SEGMENT_FIELDS.iter().map(|(k, l, _)| opt(k, l, &r.field)).collect();
    let op_opts: String = rules::SEGMENT_OPS.iter().map(|(k, l)| opt(k, l, &r.op)).collect();
    let choice = |sel: &str| -> String {
        let mut s = String::new();
        s.push_str(r#"<optgroup label="Lifecycle stage" data-kind="stage">"#);
        s.push_str(&rules::STAGES.iter().map(|(k, l, _)| opt(&format!("stage:{k}"), l, sel)).collect::<String>());
        s.push_str(r#"</optgroup><optgroup label="Activity" data-kind="event">"#);
        s.push_str(&rules::EVENT_KINDS.iter().map(|e| opt(&format!("event:{}", e.0), e.1, sel)).collect::<String>());
        s.push_str(r#"</optgroup><optgroup label="Owner" data-kind="owner">"#);
        s.push_str(&opt("owner:", "Nobody", sel));
        s.push_str(&staff.iter().map(|(id, n)| opt(&format!("owner:{id}"), n, sel)).collect::<String>());
        s.push_str(r#"</optgroup><optgroup label="Yes / no" data-kind="bool">"#);
        s.push_str(&opt("bool:yes", "Yes", sel));
        s.push_str(&opt("bool:no", "No", sel));
        s.push_str("</optgroup>");
        s
    };
    let sel = match kind {
        "stage" | "event" | "owner" | "bool" => format!("{kind}:{}", r.value),
        _ => String::new(),
    };
    let text = match kind {
        "stage" | "event" | "owner" | "bool" => String::new(),
        _ => r.value.clone(),
    };
    format!(
        r#"<div class="crm-rule" data-kind="{kind}"><select name="{prefix}field" aria-label="Field" class="ec-in">{field_opts}</select>
<select name="{prefix}op" aria-label="Comparison" class="ec-in crm-rule-op">{op_opts}</select>
<select name="{prefix}choice" aria-label="Value" class="ec-in crm-rule-choice">{choices}</select>
<input name="{prefix}text" value="{text}" aria-label="Value" class="ec-in crm-rule-text" maxlength="120" placeholder="value">
<button class="icon-btn crm-rule-del" type="button" title="Remove rule" aria-label="Remove rule">{del}</button></div>"#,
        choices = choice(&sel),
        text = esc(&text),
        del = svg("close"),
    )
}

/// Read rule rows posted as parallel lists.
pub(crate) fn read_rules(f: &F, prefix: &str) -> Vec<rules::Rule> {
    let fields = f.all(&format!("{prefix}field"));
    let ops = f.all(&format!("{prefix}op"));
    let choices = f.all(&format!("{prefix}choice"));
    let texts = f.all(&format!("{prefix}text"));
    fields
        .iter()
        .enumerate()
        .filter_map(|(i, field)| {
            let kind = rules::field_kind(field)?;
            let value = match kind {
                "stage" | "event" | "owner" | "bool" => {
                    choices.get(i).and_then(|c| c.strip_prefix(&format!("{kind}:"))).unwrap_or("").to_string()
                }
                _ => texts.get(i).cloned().unwrap_or_default(),
            };
            if value.trim().is_empty() && kind != "owner" {
                return None;
            }
            Some(rules::Rule { field: field.clone(), op: ops.get(i).cloned().unwrap_or_default(), value })
        })
        .collect()
}

pub(crate) async fn segments_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let db = &state.db;
    let list = repo::segments(db).await;
    let mut rows = String::new();
    for s in &list {
        let n = repo::count_segment(db, &s.segment).await;
        rows.push_str(&format!(
            r#"<div class="row crm-row"><span class="ic tint-teal">{ic}</span><div class="body"><span class="title"><a href="{SEGMENTS}{id}/">{name}</a></span><span class="detail">{desc}</span></div>
<div class="trailing"><a class="btn tonal small" href="{CONTACTS}?segment={id}">{n}</a><a class="icon-btn" href="{SEGMENTS}{id}/" title="Edit">{edit}</a></div></div>"#,
            ic = svg("tune"), id = esc(&s.id), name = esc(&s.name), desc = esc(&s.segment.describe()), n = esc(&countable(n, "contact")), edit = svg("edit"),
        ));
    }
    let body = format!(
        r#"<p class="muted dr-lead rise" style="--i:2">A segment is a saved audience — "customers in Germany", "leads scoring 50+ with no owner". Filter the contact list by it, start a journey only for it, or add everyone in it to a journey at once.</p>
<div class="rise" style="--i:3">{}</div>"#,
        if list.is_empty() { empty("No segments yet.") } else { format!(r#"<div class="card rows">{rows}</div>"#) }
    );
    let head = crate::tools::tool_head_back(
        "crm",
        BASE,
        None,
        &format!(r#"<a class="btn" href="{SEGMENTS}new/">{} New segment</a>"#, svg("add")),
    );
    crm_page(&actor, "Segments", head, tabs_for(&state, "segments", &actor).await, flash_banner(&q), body)
}

async fn editor(
    state: &AppState,
    actor: &Actor,
    q: &HashMap<String, String>,
    saved: Option<repo::SavedSegment>,
) -> Response {
    let db = &state.db;
    let staff = repo::staff(db).await;
    let s = saved.clone().unwrap_or_else(|| repo::SavedSegment {
        segment: rules::Segment {
            all: true,
            rules: vec![rules::Rule { field: "stage".into(), op: "is".into(), value: "lead".into() }],
        },
        ..Default::default()
    });
    let action = match &saved {
        Some(s) => format!("{SEGMENTS}{}/", s.id),
        None => format!("{SEGMENTS}new/"),
    };
    let mut rows: String = s.segment.rules.iter().map(|r| rule_row(r, &staff, "")).collect();
    rows.push_str(&rule_row(&rules::Rule { field: "tag".into(), op: "is".into(), value: String::new() }, &staff, ""));
    let preview = if saved.is_some() {
        let n = repo::count_segment(db, &s.segment).await;
        let (sample, _) = repo::browse_contacts(
            db,
            &repo::ContactQuery {
                segment: Some(s.segment.clone()),
                limit: 12,
                page: 1,
                sort: "score".into(),
                ..Default::default()
            },
        )
        .await;
        format!(
            r#"<div class="section">{n} · top by score</div>{list}"#,
            n = esc(&countable(n, "contact")),
            list = if sample.is_empty() {
                empty("Nobody matches yet.")
            } else {
                format!(r#"<div class="card rows">{}</div><p style="margin:10px 4px"><a href="{CONTACTS}?segment={}">See all in Contacts →</a></p>"#, sample.iter().map(|c| format!(
                r#"<a class="row crm-row" href="{CONTACTS}{id}/">{av}<div class="body"><span class="title">{n}</span><span class="detail">{e}</span></div><div class="trailing">{chip}<span class="crm-score">{sc}</span></div></a>"#,
                id = esc(&c.id), av = avatar(&c.name, &c.email, ""), n = esc(c.display_name()), e = esc(&c.email), chip = stage_chip(&c.stage), sc = c.score,
            )).collect::<String>(), esc(&s.id))
            },
        )
    } else {
        String::new()
    };
    let body = format!(
        r#"<div class="crm-narrow rise" style="--i:2"><form class="card padded" method="post" action="{action}" id="crm-segment">
<label class="field"><input name="name" value="{name}" placeholder=" " required maxlength="120"><span>Segment name</span></label>
<p class="crm-match">Contacts matching <select name="all" class="ec-in"><option value="1"{all}>all</option><option value="0"{any}>any</option></select> of these rules:</p>
<div class="crm-rules" id="crm-rules">{rows}</div>
<p class="muted crm-hint">Blank rules are ignored. Text matches ignore case.</p>
<div class="crm-form-foot"><button class="btn" type="submit">{check} Save segment</button>{del}</div></form>{preview}</div>
<script src="{assets}/crm.js?v={hash}" defer></script>"#,
        name = esc(&s.name),
        all = if s.segment.all { " selected" } else { "" },
        any = if s.segment.all { "" } else { " selected" },
        check = svg("check"),
        del = if saved.is_some() { format!(r#"<button class="btn text danger" type="submit" form="crm-seg-del">{} Delete</button>"#, svg("delete")) } else { String::new() },
        assets = crate::ASSETS,
        hash = contacts::script_hash(),
    ) + &*saved.as_ref().map(|s| format!(r#"<form id="crm-seg-del" method="post" action="{SEGMENTS}{}/delete/" data-confirm="Delete this segment?|Journeys limited to it will stop starting."></form>"#, esc(&s.id))).unwrap_or_default();
    let title = if saved.is_some() { s.name.clone() } else { "New segment".into() };
    crm_page(
        actor,
        &title,
        crate::tools::tool_head_back("crm", SEGMENTS, None, ""),
        tabs_for(state, "segments", actor).await,
        flash_banner(q),
        body,
    )
}

pub(crate) async fn segment_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    editor(&state, &actor, &q, None).await
}

pub(crate) async fn segment_page(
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
        return not_found_page_for(actor.role, &actor.user, "That segment could not be found.");
    };
    let Some(s) = repo::find_segment(&state.db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That segment could not be found.");
    };
    editor(&state, &actor, &q, Some(s)).await
}

pub(crate) async fn segment_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    save(state, headers, None, form).await
}

pub(crate) async fn segment_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    match valid_id(&id) {
        Some(id) => save(state, headers, Some(id), form).await,
        None => flash_to(SEGMENTS, "error", "That segment could not be found."),
    }
}

async fn save(state: AppState, headers: HeaderMap, id: Option<String>, form: Vec<(String, String)>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let f = F(form);
    let seg = rules::Segment { all: f.get("all") != "0", rules: read_rules(&f, "") }.normalize();
    let back = id.as_ref().map(|i| format!("{SEGMENTS}{i}/")).unwrap_or_else(|| format!("{SEGMENTS}new/"));
    match repo::save_segment(&state.db, id.as_deref(), &f.get("name"), &seg).await {
        Ok(id) => flash_to(&format!("{SEGMENTS}{id}/"), "ok", "Segment saved."),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn segment_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(SEGMENTS, "error", "That segment could not be found.") };
    let _ = repo::delete_segment(&state.db, &id).await;
    flash_to(SEGMENTS, "ok", "Segment deleted.")
}
