//! CRM → Journeys: marketing automation.
//!
//! A journey is a trigger and a column of steps. The editor is one form: the
//! trigger, then every step as a card with its own fields, posted as
//! indexed names (`s3_subject`). Adding, moving and removing a step submit
//! the same form with a button value, so nothing typed is ever lost and no
//! script is needed. Status (draft → active ⇄ paused) is a separate post.

use super::*;
use vuuut_core::crm::Step;

pub(crate) fn run_chip(status: &str) -> &'static str {
    match status {
        "waiting" => r#"<span class="chip scheduled">In progress</span>"#,
        "done" => r#"<span class="chip published">Completed</span>"#,
        "exited" => r#"<span class="chip tonal">Left</span>"#,
        _ => r#"<span class="chip error">Failed</span>"#,
    }
}

fn status_chip(status: &str) -> &'static str {
    match status {
        "active" => r#"<span class="chip published">Live</span>"#,
        "paused" => r#"<span class="chip draft">Paused</span>"#,
        _ => r#"<span class="chip tonal">Draft</span>"#,
    }
}

/// Ready-made journeys: key, name, description, trigger, steps.
fn templates() -> Vec<(&'static str, &'static str, &'static str, rules::Trigger, Vec<Step>)> {
    let t = |kind: &str, detail: &str| rules::Trigger {
        kind: kind.into(),
        detail: detail.into(),
        segment_id: String::new(),
    };
    vec![
        ("welcome", "Welcome new leads", "Say hello when someone fills in a form, follow up, and hand warm leads to sales.", t("form_submitted", ""), vec![
            Step::Email { subject: "Thanks for getting in touch, {{first_name|there}}".into(), body: "Hi {{first_name|there}},\n\nThanks for reaching out to {{site_title}} — we've got your message and will reply shortly.\n\nIn the meantime, here's what people usually ask us first…\n\n— {{owner_name|The team}}".into() },
            Step::Wait { amount: 2, unit: "days".into() },
            Step::Email { subject: "A quick follow-up".into(), body: "Hi {{first_name|there}},\n\nJust checking in — did you find what you were looking for? Reply to this email and it comes straight to us.".into() },
            Step::Condition { rule: rules::Rule { field: "score".into(), op: "gte".into(), value: "30".into() } },
            Step::NotifyOwner { subject: "Warm lead: {{name}}".into(), body: "{{name}} ({{email}}) filled in a form and kept engaging. Worth a call.".into() },
        ]),
        ("hot_lead", "Hot lead hand-off", "When a contact becomes marketing qualified, give them an owner and a call task.", t("stage_changed", "mql"), vec![
            Step::AssignOwner { owner_id: String::new() },
            Step::CreateTask { title: "Call {{name}}".into(), due_days: 1 },
            Step::NotifyOwner { subject: "New qualified lead: {{name}}".into(), body: "{{name}} ({{email}}{{company}}) just became marketing qualified and is yours. A call task is on your list for tomorrow.".into() },
            Step::SetStage { stage: "sql".into() },
        ]),
        ("post_purchase", "After the first order", "Thank buyers, ask for a review two weeks later, tag them as customers.", t("order_placed", ""), vec![
            Step::AddTag { tag: "customer".into() },
            Step::Wait { amount: 1, unit: "days".into() },
            Step::Email { subject: "Thank you for your order, {{first_name|friend}}".into(), body: "Hi {{first_name|there}},\n\nThank you for buying from {{site_title}}. If anything isn't right, just reply — we'll fix it.".into() },
            Step::Wait { amount: 14, unit: "days".into() },
            Step::Email { subject: "How are you getting on?".into(), body: "Hi {{first_name|there}},\n\nIt's been a couple of weeks — we'd love to hear what you think. A short reply helps us more than you'd guess.".into() },
        ]),
        ("booking_follow_up", "Booking follow-up", "Check in after a booking and invite them back.", t("booking_made", ""), vec![
            Step::Wait { amount: 3, unit: "days".into() },
            Step::Email { subject: "How was your visit?".into(), body: "Hi {{first_name|there}},\n\nThanks for booking with {{site_title}}. How did it go? Reply and tell us — and when you're ready, book your next one on our site.".into() },
            Step::AddScore { points: 10 },
        ]),
        ("win_back", "Win back quiet contacts", "Add a segment of inactive people by hand; one nudge, then tag who stayed quiet.", t("manual", ""), vec![
            Step::Email { subject: "We miss you, {{first_name|there}}".into(), body: "Hi {{first_name|there}},\n\nIt's been a while! Here's what's new at {{site_title}} since you last stopped by…".into() },
            Step::Wait { amount: 7, unit: "days".into() },
            Step::Condition { rule: rules::Rule { field: "active_days".into(), op: "lte".into(), value: "7".into() } },
            Step::AddTag { tag: "re-engaged".into() },
        ]),
    ]
}

/// The old Journeys tab: journeys now live on the Automations tab.
pub(crate) async fn journeys_page(Query(q): Query<HashMap<String, String>>) -> Response {
    let query: String = form_urlencoded::Serializer::new(String::new()).extend_pairs(q.iter()).finish();
    let to = if query.is_empty() { AUTOMATIONS.to_string() } else { format!("{AUTOMATIONS}?{query}") };
    Redirect::permanent(&to).into_response()
}

/// CRM → Automations: contact journeys and member email sequences, the two
/// engines that send email on a trigger, side by side.
pub(crate) async fn automations_hub(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let db = &state.db;
    let list = repo::journeys(db).await;
    let counts = repo::run_counts(db).await;
    let cfg = repo::config(db).await;
    let sent30 = repo::emails_sent_since(db, &repo::ago(30)).await;
    let live = list.iter().filter(|j| j.status == "active").count();
    let waiting: i64 = counts.values().map(|c| c.0 as i64).sum();
    let admin = actor.role.is_admin();
    let (members_live, members_waiting) = if admin { crate::automations::member_totals(&state).await } else { (0, 0) };

    let rows: String = list.iter().map(|j| {
        let (w, d, x, f) = counts.get(&j.id).copied().unwrap_or_default();
        format!(
            r#"<a class="card padded crm-journey" href="{JOURNEYS}{id}/"><div class="crm-journey-head"><span class="ic tint-teal">{ic}</span><div><b>{name}</b><span class="muted">{trigger} · {n} step{s}</span></div>{chip}</div>
<p class="crm-journey-steps">{steps}</p>
<div class="crm-journey-stats"><span><b>{total}</b> entered</span><span><b>{w}</b> in progress</span><span><b>{d}</b> completed</span>{x}{f}</div></a>"#,
            id = esc(&j.id), ic = svg("flow"), name = esc(&j.name), trigger = esc(&j.trigger.describe()), n = j.steps.len(), s = if j.steps.len() == 1 { "" } else { "s" },
            chip = status_chip(&j.status),
            steps = j.steps.iter().take(5).map(|s| format!(r#"<span>{} {}</span>"#, svg(step_icon(s.type_key())), esc(&s.summary(&cfg)))).collect::<Vec<_>>().join(r#"<i aria-hidden="true">→</i>"#),
            total = w + d + x + f,
            x = if x > 0 { format!("<span><b>{x}</b> left</span>") } else { String::new() },
            f = if f > 0 { format!(r#"<span class="crm-bad"><b>{f}</b> failed</span>"#) } else { String::new() },
        )
    }).collect();
    let tpl: String = templates().iter().map(|(k, n, d, t, steps)| format!(
        r#"<form method="post" action="{JOURNEYS}templates/{k}/" class="card padded crm-template"><b>{n}</b><p class="muted">{d}</p><p class="crm-template-meta">{tr} · {c} steps</p><button class="btn tonal small" type="submit">{add} Use this</button></form>"#,
        n = esc(n), d = esc(d), tr = esc(&t.describe()), c = steps.len(), add = svg("add"),
    )).collect();

    let tiles = format!(
        r#"<div class="dr-tiles rise" style="--i:2">{a}{b}{c}{d}</div>"#,
        a = tile(
            "Live journeys",
            &live.to_string(),
            &format!("of {} journey{}", list.len(), if list.len() == 1 { "" } else { "s" }),
            Some("#journeys"),
            "flow",
            "teal"
        ),
        b = if admin {
            tile(
                "Live member sequences",
                &members_live.to_string(),
                if crate::automations::system_off(&state) {
                    "switched off in Features"
                } else {
                    "start when someone joins"
                },
                Some("#members"),
                "mail",
                "purple",
            )
        } else {
            tile("Contacts in journeys", &waiting.to_string(), "partway through right now", None, "group", "purple")
        },
        c = tile(
            "In progress",
            &(waiting + members_waiting).to_string(),
            "people partway through",
            None,
            "history",
            "amber"
        ),
        d = tile("Emails · 30 days", &sent30.to_string(), "sent by journeys", None, "send", "blue"),
    );

    let journeys = format!(
        r#"<div class="crm-auto-head rise" style="--i:3" id="journeys"><div><div class="section" style="margin:0">Contact journeys</div>
<p class="muted">For everyone in the CRM — leads, buyers, bookers, members. Start on a form, an order, a booking, a stage or tag change, or by hand from a segment; email, wait, branch, score, tag, assign and create tasks.</p></div>
<a class="btn tonal small" href="{JOURNEYS}new/">{add} New journey</a></div>
<div class="rise" style="--i:3">{list}</div>
<div class="section rise" style="--i:4">Start a journey from a template</div><div class="crm-templates rise" style="--i:4">{tpl}</div>"#,
        add = svg("add"),
        list = if list.is_empty() {
            empty("No journeys yet — start from a template below or build one from scratch.")
        } else {
            format!(r#"<div class="crm-journeys">{rows}</div>"#)
        },
    );

    let members = if admin {
        let view = q.get("view").map(String::as_str).unwrap_or("active");
        format!(
            r#"<div class="crm-auto-head rise" style="--i:5" id="members"><div><div class="section" style="margin:0">Member email sequences</div>
<p class="muted">Welcome flows for your members. They start when someone signs up free or paid, send emails written in the post editor, and work with the Admin API and apps.</p></div></div>
<div class="rise" style="--i:5">{list}</div>"#,
            list = crate::automations::member_section(&state, view).await,
        )
    } else {
        String::new()
    };

    let body = format!(
        r#"{tiles}{journeys}{members}
<p class="muted rise" style="--i:6;margin:18px 4px 0">Journeys check for new activity every 30 seconds and take each contact through once. Every email respects unsubscribes and suppressions and carries an unsubscribe link.</p>"#,
    );
    let head = crate::tools::tool_head_back(
        "crm",
        BASE,
        None,
        &format!(r#"<a class="btn" href="{JOURNEYS}new/">{} New journey</a>"#, svg("add")),
    );
    crm_page(&actor, "Automations", head, tabs_for(&state, "automations", &actor).await, flash_banner(&q), body)
}

fn step_icon(kind: &str) -> &'static str {
    rules::STEP_TYPES.iter().find(|s| s.0 == kind).map(|s| s.2).unwrap_or("flow")
}

fn step_label(kind: &str) -> &'static str {
    rules::STEP_TYPES.iter().find(|s| s.0 == kind).map(|s| s.1).unwrap_or("Step")
}

fn step_fields(i: usize, s: &Step, staff: &[(String, String)], cfg: &rules::Config) -> String {
    let p = format!("s{i}_");
    let input = |name: &str, label: &str, value: &str, extra: &str| {
        format!(
            r#"<label class="field"><input name="{p}{name}" value="{v}" placeholder=" " {extra}><span>{label}</span></label>"#,
            v = esc(value)
        )
    };
    let area = |name: &str, label: &str, value: &str, rows: u8| {
        format!(
            r#"<label class="field"><textarea name="{p}{name}" rows="{rows}" placeholder=" " maxlength="20000">{v}</textarea><span>{label}</span></label>"#,
            v = esc(value)
        )
    };
    match s {
        Step::Wait { amount, unit } => format!(
            r#"<div class="crm-step-row"><label class="field" style="margin:0"><input type="number" name="{p}amount" value="{amount}" min="1" max="365" placeholder=" "><span>Wait</span></label>
<label class="field fixed" style="margin:0"><select name="{p}unit">{units}</select><span>Unit</span>{SELECT_CARET}</label></div>"#,
            units = ["minutes", "hours", "days", "weeks"].iter().map(|u| opt(u, u, unit)).collect::<String>(),
        ),
        Step::Email { subject, body } => format!(
            "{}{}<p class=\"muted crm-hint\">Markdown. Merge tags: {{{{first_name}}}}, {{{{name}}}}, {{{{company}}}}, {{{{site_title}}}}, {{{{owner_name}}}}; a fallback goes after a bar: {{{{first_name|there}}}}. An unsubscribe link is added.</p>",
            input("subject", "Subject", subject, r#"maxlength="200" required"#), area("body", "Message", body, 6)
        ),
        Step::AddTag { tag } | Step::RemoveTag { tag } => input("tag", "Tag", tag, r#"maxlength="40" required"#),
        Step::SetStage { stage } => format!(r#"<label class="field fixed"><select name="{p}stage">{}</select><span>Stage</span>{SELECT_CARET}</label>"#, stage_options(stage, None)),
        Step::AddScore { points } => input("points", "Points (negative to subtract)", &points.to_string(), r#"type="number" min="-1000" max="1000""#),
        Step::AssignOwner { owner_id } => format!(r#"<label class="field fixed"><select name="{p}owner_id">{}</select><span>Owner</span>{SELECT_CARET}</label>"#, staff_options(staff, owner_id, "Round robin — whoever owns fewest")),
        Step::CreateTask { title, due_days } => format!(r#"<div class="crm-step-row">{}{}</div>"#, input("title", "Task", title, r#"maxlength="200" required"#), input("due_days", "Due in days", &due_days.to_string(), r#"type="number" min="0" max="365""#)),
        Step::CreateDeal { title, value_cents } => format!(r#"<div class="crm-step-row">{}{}</div>"#, input("title", "Deal name", title, r#"maxlength="191" required"#), input("value", &format!("Value ({})", cfg.currency), &if *value_cents > 0 { (value_cents / 100).to_string() } else { String::new() }, r#"inputmode="decimal""#)),
        Step::NotifyOwner { subject, body } => format!("{}{}<p class=\"muted crm-hint\">Goes to the contact's owner, or to the site owner when nobody owns them, with a link to the contact.</p>", input("subject", "Subject", subject, r#"maxlength="200" required"#), area("body", "Message", body, 3)),
        Step::Condition { rule } => format!(r#"<div class="crm-rules">{}</div><p class="muted crm-hint">Contacts who don't match leave the journey here.</p>"#, segments::rule_row(rule, staff, &p).replace(r#"<button class="icon-btn crm-rule-del" type="button" title="Remove rule" aria-label="Remove rule">"#, r#"<button class="icon-btn crm-rule-del" type="button" hidden>"#)),
    }
}

fn read_step(f: &F, i: usize) -> Option<Step> {
    let g = |n: &str| f.get(&format!("s{i}_{n}"));
    let step = match g("type").as_str() {
        "wait" => Step::Wait { amount: g("amount").parse().unwrap_or(1), unit: g("unit") },
        "email" => Step::Email { subject: g("subject"), body: g("body") },
        "add_tag" => Step::AddTag { tag: g("tag") },
        "remove_tag" => Step::RemoveTag { tag: g("tag") },
        "set_stage" => Step::SetStage { stage: g("stage") },
        "add_score" => Step::AddScore { points: g("points").parse().unwrap_or(0) },
        "assign_owner" => Step::AssignOwner { owner_id: valid_id(&g("owner_id")).unwrap_or_default() },
        "create_task" => Step::CreateTask { title: g("title"), due_days: g("due_days").parse().unwrap_or(1) },
        "create_deal" => Step::CreateDeal { title: g("title"), value_cents: rules::parse_money(&g("value")) },
        "notify_owner" => Step::NotifyOwner { subject: g("subject"), body: g("body") },
        "condition" => Step::Condition { rule: segments::read_rules(f, &format!("s{i}_")).into_iter().next()? },
        _ => return None,
    };
    step.normalize()
}

async fn editor(state: &AppState, actor: &Actor, q: &HashMap<String, String>, j: Option<repo::Journey>) -> Response {
    let db = &state.db;
    let staff = repo::staff(db).await;
    let cfg = repo::config(db).await;
    let segs = repo::segments(db).await;
    let journey = j.clone().unwrap_or_else(|| repo::Journey {
        trigger: rules::Trigger { kind: "form_submitted".into(), ..Default::default() },
        ..Default::default()
    });
    let action = match &j {
        Some(j) => format!("{JOURNEYS}{}/", j.id),
        None => format!("{JOURNEYS}new/"),
    };
    let waiting = match &j {
        Some(j) => repo::step_counts(db, &j.id).await,
        None => HashMap::new(),
    };
    let n = journey.steps.len();

    let trigger_opts = opt("manual", "Added by hand or from a segment", &journey.trigger.kind)
        + &*rules::trigger_kinds().iter().map(|(k, l)| opt(k, l, &journey.trigger.kind)).collect::<String>();
    let seg_opts = opt("", "Everyone", &journey.trigger.segment_id)
        + &*segs.iter().map(|s| opt(&s.id, &s.name, &journey.trigger.segment_id)).collect::<String>();
    let detail_stage = rules::stage_key(&journey.trigger.detail).unwrap_or("");
    let trigger = format!(
        r#"<section class="card padded crm-trigger"><div class="crm-step-badge tint-green">{bolt} Starts when</div>
<div class="grid2"><label class="field fixed"><select name="trigger_kind" id="crm-trigger-kind">{trigger_opts}</select><span>Trigger</span>{SELECT_CARET}</label>
<label class="field fixed"><select name="trigger_segment">{seg_opts}</select><span>Only for contacts in</span>{SELECT_CARET}</label></div>
<div class="grid2 crm-trigger-detail"><label class="field fixed" data-for="stage_changed"><select name="trigger_stage">{stage_opts}</select><span>…the stage becomes</span>{SELECT_CARET}</label>
<label class="field" data-for="tag_added"><input name="trigger_tag" value="{tag}" placeholder=" " maxlength="40"><span>…the tag is (blank: any tag)</span></label></div></section>"#,
        bolt = svg("flow"),
        stage_opts = stage_options(detail_stage, Some("Any stage")),
        tag = esc(if journey.trigger.kind == "tag_added" { &journey.trigger.detail } else { "" }),
    );

    let steps: String = journey.steps.iter().enumerate().map(|(i, s)| {
        let here = waiting.get(&(i as i64)).copied().unwrap_or(0);
        format!(
            r#"<div class="crm-connector" aria-hidden="true"></div><section class="card padded crm-jstep" id="step-{num}"><input type="hidden" name="s{i}_type" value="{ty}">
<header><span class="crm-step-badge">{ic} {num}. {label}</span>{here}<span class="crm-step-tools">
<button class="icon-btn small" name="op" value="up:{i}" title="Move up" aria-label="Move up"{up}>{upi}</button><button class="icon-btn small" name="op" value="down:{i}" title="Move down" aria-label="Move down"{down}>{downi}</button>
<button class="icon-btn small danger" name="op" value="del:{i}" title="Remove step" aria-label="Remove step" formnovalidate>{del}</button></span></header>{fields}</section>"#,
            num = i + 1, ty = s.type_key(), ic = svg(step_icon(s.type_key())), label = esc(step_label(s.type_key())),
            here = if here > 0 { format!(r#"<span class="chip scheduled" title="Contacts waiting to reach this step">{here} waiting</span>"#) } else { String::new() },
            up = if i == 0 { " disabled" } else { "" }, down = if i + 1 == n { " disabled" } else { "" },
            upi = svg("up"), downi = svg("down"), del = svg("delete"),
            fields = step_fields(i, s, &staff, &cfg),
        )
    }).collect();
    let add_menu: String = rules::STEP_TYPES
        .iter()
        .map(|(k, l, ic)| {
            format!(
                r#"<button class="crm-add-step" name="add" value="{k}" type="submit" formnovalidate>{} {}</button>"#,
                svg(ic),
                esc(l)
            )
        })
        .collect();

    let side = match &j {
        Some(j) => {
            let counts = repo::run_counts(db).await.get(&j.id).copied().unwrap_or_default();
            let runs = repo::runs_for_journey(db, &j.id, 25).await;
            let status_btns = match j.status.as_str() {
                "active" => format!(r#"<form method="post" action="{JOURNEYS}{id}/status/"><input type="hidden" name="status" value="paused"><button class="btn tonal" type="submit">Pause</button></form>"#, id = esc(&j.id)),
                _ => format!(r#"<form method="post" action="{JOURNEYS}{id}/status/"><input type="hidden" name="status" value="active"><button class="btn" type="submit"{dis}>{play} {label}</button></form>"#,
                    id = esc(&j.id), play = svg("play"), label = if j.status == "paused" { "Resume" } else { "Go live" }, dis = if j.steps.is_empty() { " disabled title=\"Add a step first\"" } else { "" }),
            };
            let seg_enroll = if segs.is_empty() { String::new() } else {
                format!(r#"<form class="card padded" method="post" action="{JOURNEYS}{id}/enroll/"><b>Add contacts now</b><p class="muted crm-hint">Everyone in a segment who has not been through this journey.</p>
<div class="crm-inline"><label class="field fixed" style="margin:0;flex:1"><select name="segment">{opts}</select><span>Segment</span>{SELECT_CARET}</label><button class="btn tonal small" type="submit">Add</button></div></form>"#,
                    id = esc(&j.id), opts = segs.iter().map(|s| opt(&s.id, &s.name, "")).collect::<String>())
            };
            format!(
                r#"<section class="card padded crm-jstatus"><div class="crm-jstatus-head">{chip}<span class="muted">{trigger}</span></div>
<div class="crm-jstats"><span><b>{w}</b>in progress</span><span><b>{d}</b>completed</span><span><b>{x}</b>left</span><span class="{fcls}"><b>{f}</b>failed</span></div>{status_btns}</section>
{seg_enroll}<div class="section">Recent</div>{runs}
<form method="post" action="{JOURNEYS}{id}/delete/" data-confirm="Delete this journey?|Contacts in it stop where they are." class="crm-danger"><button class="btn text small danger" type="submit">{del} Delete journey</button></form>"#,
                chip = status_chip(&j.status), trigger = esc(&j.trigger.describe()), w = counts.0, d = counts.1, x = counts.2, f = counts.3, fcls = if counts.3 > 0 { "crm-bad" } else { "" },
                runs = if runs.is_empty() { r#"<p class="muted crm-side-empty">Nobody has entered yet.</p>"#.to_string() } else { format!(r#"<div class="card rows">{}</div>"#, runs.iter().map(|(r, name)| format!(
                    r#"<a class="row crm-row" href="{CONTACTS}{cid}/"><div class="body"><span class="title">{n}</span><span class="detail">{d}</span></div><div class="trailing">{chip}</div></a>"#,
                    cid = esc(&r.contact_id), n = esc(name),
                    d = esc(&match r.status.as_str() { "waiting" => format!("Step {} · {}", r.step + 1, ago(&r.wake_at)), _ if !r.last_error.is_empty() => r.last_error.clone(), _ => ago(&r.updated_at) }),
                    chip = run_chip(&r.status),
                )).collect::<String>()) },
                id = esc(&j.id), del = svg("delete"),
            )
        }
        None => r#"<section class="card padded"><b>How journeys work</b><p class="muted">Pick what starts it, then add steps. Save it as a draft, then go live. Only activity from after it goes live starts it — or add a segment by hand.</p></section>"#.to_string(),
    };

    let body = format!(
        r#"<form class="crm-jedit rise" style="--i:2" method="post" action="{action}" id="crm-journey">
<div class="crm-contact-grid"><div>
<section class="card padded"><div class="grid2"><label class="field"><input name="name" value="{name}" placeholder=" " required maxlength="120"><span>Journey name</span></label>
<label class="field"><input name="description" value="{desc}" placeholder=" " maxlength="300"><span>What it's for</span></label></div></section>
{trigger}{steps}
<div class="crm-connector" aria-hidden="true"></div><details class="card padded crm-add"{open_add}><summary>{add} Add a step</summary><div class="crm-add-grid">{add_menu}</div></details>
<div class="crm-connector end" aria-hidden="true"></div><div class="crm-exit">{exit} Journey complete</div>
<div class="crm-form-foot"><button class="btn" type="submit">{check} Save</button></div>
</div><aside>{side}</aside></div></form>
<script src="{assets}/crm.js?v={hash}" defer></script>"#,
        name = esc(&journey.name),
        desc = esc(&journey.description),
        open_add = if journey.steps.is_empty() { " open" } else { "" },
        add = svg("add"),
        exit = svg("check"),
        check = svg("check"),
        assets = crate::ASSETS,
        hash = contacts::script_hash(),
    );
    let title = if j.is_some() { journey.name.clone() } else { "New journey".into() };
    crm_page(
        actor,
        &title,
        crate::tools::tool_head_back(
            "crm",
            AUTOMATIONS,
            None,
            r#"<button class="btn" type="submit" form="crm-journey">Save</button>"#,
        ),
        tabs_for(state, "automations", actor).await,
        flash_banner(q),
        body,
    )
}

pub(crate) async fn journey_new(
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

pub(crate) async fn journey_page(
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
        return not_found_page_for(actor.role, &actor.user, "That journey could not be found.");
    };
    let Some(j) = repo::find_journey(&state.db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That journey could not be found.");
    };
    editor(&state, &actor, &q, Some(j)).await
}

pub(crate) async fn journey_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    save(state, headers, None, form).await
}

pub(crate) async fn journey_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    match valid_id(&id) {
        Some(id) => save(state, headers, Some(id), form).await,
        None => flash_to(AUTOMATIONS, "error", "That journey could not be found."),
    }
}

async fn save(state: AppState, headers: HeaderMap, id: Option<String>, form: Vec<(String, String)>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let f = F(form);
    let kind = f.get("trigger_kind");
    let trigger = rules::Trigger {
        detail: match kind.as_str() {
            "stage_changed" => f.get("trigger_stage"),
            "tag_added" => f.get("trigger_tag"),
            _ => String::new(),
        },
        segment_id: f.id("trigger_segment").unwrap_or_default(),
        kind,
    };
    let count = (0..rules::MAX_STEPS).take_while(|i| !f.get(&format!("s{i}_type")).is_empty()).count();
    let mut steps: Vec<Step> = (0..count).filter_map(|i| read_step(&f, i)).collect();
    let mut anchor = String::new();
    let op = f.get("op");
    if let Some((what, at)) = op.split_once(':') {
        if let Ok(i) = at.parse::<usize>() {
            match what {
                "up" if i > 0 && i < steps.len() => {
                    steps.swap(i, i - 1);
                    anchor = format!("#step-{i}");
                }
                "down" if i + 1 < steps.len() => {
                    steps.swap(i, i + 1);
                    anchor = format!("#step-{}", i + 2);
                }
                "del" if i < steps.len() => {
                    steps.remove(i);
                }
                _ => {}
            }
        }
    }
    let add = f.get("add");
    if let Some(s) = rules::Step::blank(&add) {
        if steps.len() < rules::MAX_STEPS {
            steps.push(s);
            anchor = format!("#step-{}", steps.len());
        }
    }
    let name = {
        let n = f.get("name");
        if n.trim().is_empty() {
            "Untitled journey".to_string()
        } else {
            n
        }
    };
    match repo::save_journey(&state.db, id.as_deref(), &name, &f.get("description"), &trigger, &steps).await {
        Ok(id) => {
            let msg = if !add.is_empty() {
                "Step added."
            } else if !op.is_empty() {
                "Updated."
            } else {
                "Journey saved."
            };
            let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair("ok", msg).finish();
            Redirect::to(&format!("{JOURNEYS}{id}/?{encoded}{anchor}")).into_response()
        }
        Err(e) => flash_to(
            &id.map(|i| format!("{JOURNEYS}{i}/")).unwrap_or_else(|| format!("{JOURNEYS}new/")),
            "error",
            &e.message(),
        ),
    }
}

pub(crate) async fn journey_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some((_, name, desc, trigger, steps)) = templates().into_iter().find(|t| t.0 == key) else {
        return flash_to(AUTOMATIONS, "error", "That template does not exist.");
    };
    match repo::save_journey(&state.db, None, name, desc, &trigger, &steps).await {
        Ok(id) => flash_to(&format!("{JOURNEYS}{id}/"), "ok", "Created as a draft — check the wording, then go live."),
        Err(e) => flash_to(AUTOMATIONS, "error", &e.message()),
    }
}

pub(crate) async fn journey_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(AUTOMATIONS, "error", "That journey could not be found.") };
    let back = format!("{JOURNEYS}{id}/");
    let Some(j) = repo::find_journey(&state.db, &id).await else {
        return flash_to(AUTOMATIONS, "error", "That journey could not be found.");
    };
    let status = F(form).get("status");
    if status == "active" && j.steps.is_empty() {
        return flash_to(&back, "error", "Add at least one step before going live.");
    }
    if status == "active" {
        // Everything already recorded is history; only what happens from now
        // on should start this journey.
        vuuut_api::crm::tick(&state).await;
    }
    match repo::set_journey_status(&state.db, &id, &status).await {
        Ok(()) => flash_to(
            &back,
            "ok",
            match status.as_str() {
                "active" => "Live. New activity that matches will start it.",
                "paused" => "Paused. Contacts in it wait where they are.",
                _ => "Saved as draft.",
            },
        ),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn journey_enroll(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(AUTOMATIONS, "error", "That journey could not be found.") };
    let back = format!("{JOURNEYS}{id}/");
    let Some(seg_id) = F(form).id("segment") else { return flash_to(&back, "error", "Choose a segment.") };
    let Some(seg) = repo::find_segment(&state.db, &seg_id).await else {
        return flash_to(&back, "error", "That segment no longer exists.");
    };
    let ids = repo::segment_contact_ids(&state.db, &seg.segment, 10_000).await;
    let mut added = 0;
    for c in &ids {
        if repo::enroll(&state.db, &id, c).await {
            added += 1;
        }
    }
    vuuut_api::crm::tick(&state).await;
    flash_to(&back, "ok", &format!("Added {added} contact{} from “{}”.", if added == 1 { "" } else { "s" }, seg.name))
}

pub(crate) async fn journey_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(AUTOMATIONS, "error", "That journey could not be found.") };
    let _ = repo::delete_journey(&state.db, &id).await;
    flash_to(AUTOMATIONS, "ok", "Journey deleted.")
}
