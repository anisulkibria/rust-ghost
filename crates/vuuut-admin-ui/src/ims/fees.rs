//! Fees: plans (tuition, admission, transport…, optionally sold through a
//! store product so families can pay online), invoices raised one by one or
//! for a whole section, payments recorded at the counter or settled by a
//! store order, and printable invoices and receipts.

use super::*;

const FEES: &str = "/vuuut/ims/fees/";
const INVOICES: &str = "/vuuut/ims/fees/invoices/";
const PER_PAGE: i64 = 50;

fn fee_tabs(active: &str, admin: bool) -> String {
    let t = |k: &str, label: &str, href: &str| {
        format!(r#"<a class="chip-tab{}" href="{href}">{label}</a>"#, if k == active { " on" } else { "" })
    };
    format!(
        r#"<nav class="ims-subtabs">{}{}{}</nav>"#,
        t("invoices", "Invoices", INVOICES),
        t("payments", "Payments", &format!("{FEES}payments/")),
        if admin { t("plans", "Fee plans", &format!("{FEES}plans/")) } else { String::new() },
    )
}

pub(crate) async fn fees_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let today = today();
    let totals = repo::fee_totals(&state.db, &today).await;
    let status = q.get("status").map(String::as_str).filter(|v| rules::INVOICE_STATUSES.iter().any(|(k, _)| k == v));
    let overdue = q.get("overdue").is_some_and(|v| v == "1");
    let term = q.get("q").cloned().unwrap_or_default();
    let page: i64 = q.get("page").and_then(|p| p.parse().ok()).unwrap_or(1).max(1);
    let student = id_of(q.get("student"));
    let (list, total) = repo::browse_invoices(
        &state.db,
        &repo::InvoiceQuery {
            status,
            student_id: student.as_deref(),
            overdue_on: overdue.then_some(today.as_str()),
            q: &term,
            limit: PER_PAGE,
            offset: (page - 1) * PER_PAGE,
        },
    )
    .await;
    let mut names: HashMap<String, (String, String)> = HashMap::new();
    for inv in &list {
        if !names.contains_key(&inv.student_id) {
            if let Some(st) = repo::find_student(&state.db, &inv.student_id).await {
                names.insert(inv.student_id.clone(), (st.name, st.admission_no));
            }
        }
    }
    let rows: String = list
        .iter()
        .map(|i| {
            let (name, no) = names.get(&i.student_id).cloned().unwrap_or_default();
            let late = rules::overdue(&i.status, &i.due_on, &today);
            format!(
                r#"<tr><td><a href="{INVOICES}{id}/"><b>{num}</b></a><br><small class="muted">{title}</small></td><td><a href="/vuuut/ims/students/{sid}/">{name}</a><br><small class="muted">{no}</small></td><td>{due}{late}</td><td class="ec-num">{amt}</td><td class="ec-num">{bal}</td><td>{st}</td></tr>"#,
                id = esc(&i.id),
                num = esc(&i.number),
                title = esc(&i.title),
                sid = esc(&i.student_id),
                name = esc(&name),
                no = esc(&no),
                due = date(&i.due_on),
                late = if late { format!(" {}", chip("error", "Overdue")) } else { String::new() },
                amt = esc(&money(&s, i.amount_cents)),
                bal = esc(&money(&s, i.balance())),
                st = status_chip(&i.status),
            )
        })
        .collect();
    let pages = (total + PER_PAGE - 1) / PER_PAGE;
    let pager = if pages > 1 {
        let link = |p: i64| {
            let mut qs: Vec<(String, String)> =
                q.iter().filter(|(k, _)| k.as_str() != "page").map(|(k, v)| (k.clone(), v.clone())).collect();
            qs.push(("page".into(), p.to_string()));
            format!("{INVOICES}?{}", form_urlencoded::Serializer::new(String::new()).extend_pairs(qs).finish())
        };
        format!(
            r#"<div class="ims-pager">{}<span class="muted">Page {page} of {pages}</span>{}</div>"#,
            if page > 1 {
                format!(r#"<a class="btn text" href="{}">Previous</a>"#, esc(&link(page - 1)))
            } else {
                String::new()
            },
            if page < pages {
                format!(r#"<a class="btn text" href="{}">Next</a>"#, esc(&link(page + 1)))
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };
    let body = format!(
        r#"{head}{banner}
<div class="dr-tiles rise" style="--i:2">{a}{b}{c}{d}</div>{tabs}
<form class="ims-filters list-form" method="get" action="{INVOICES}">{stat}<label class="ims-check"><input type="checkbox" name="overdue" value="1"{od}> Overdue only</label><label class="field"><input name="q" value="{qv}" placeholder=" "><span>Invoice no., title or student</span></label><button class="btn tonal" type="submit">{ic} Filter</button></form>
<div class="card ec-table-card"><table class="ec-table"><thead><tr><th>Invoice</th><th>Student</th><th>Due</th><th class="ec-num">Amount</th><th class="ec-num">Balance</th><th>Status</th></tr></thead><tbody>{rows}</tbody></table>{empty}</div>{pager}"#,
        head = head(
            None,
            &format!(
                r#"<a class="btn text" href="{INVOICES}export.csv">{dl} Export CSV</a><a class="btn text" href="{INVOICES}bulk/">{grp} Bill a {sec}</a><a class="btn" href="{INVOICES}new/">{add} New invoice</a>"#,
                dl = svg("import"),
                grp = svg("group"),
                add = svg("add"),
                sec = esc(&s.terms().section.to_lowercase())
            )
        ),
        banner = flash_banner(&q),
        a = tile("Billed", &money(&s, totals.billed), "all open and paid invoices", None, "receipt", "blue"),
        b = tile(
            "Collected",
            &money(&s, totals.collected),
            "payments received",
            Some(&format!("{FEES}payments/")),
            "check",
            "green"
        ),
        c = tile(
            "Outstanding",
            &money(&s, totals.outstanding),
            &format!("{} open invoices", totals.open_count),
            Some(&format!("{INVOICES}?status=unpaid")),
            "inbox",
            "amber"
        ),
        d = tile(
            "Overdue",
            &money(&s, totals.overdue),
            &format!("{} invoices", totals.overdue_count),
            Some(&format!("{INVOICES}?overdue=1")),
            "calendar",
            "red"
        ),
        tabs = fee_tabs("invoices", actor.role.is_admin()),
        stat = select(
            "status",
            "Status",
            &list_options(rules::INVOICE_STATUSES),
            status.unwrap_or(""),
            Some("Any status"),
            false
        ),
        od = if overdue { " checked" } else { "" },
        qv = esc(&term),
        ic = svg("search"),
        empty = if list.is_empty() {
            r#"<p class="muted" style="padding:16px;margin:0">No invoices match.</p>"#.to_string()
        } else {
            String::new()
        },
    );
    screen(&actor, "Fees", body)
}

pub(crate) async fn payments_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let payments = repo::recent_payments(&state.db, 200).await;
    let mut rows = String::new();
    for p in &payments {
        let st = repo::find_student(&state.db, &p.student_id).await.unwrap_or_default();
        let inv = repo::find_invoice(&state.db, &p.invoice_id).await.unwrap_or_default();
        rows.push_str(&format!(
            r#"<tr><td>{d}</td><td><a href="{INVOICES}{iid}/">{num}</a></td><td>{name}</td><td>{m}{online}</td><td>{r}</td><td class="ec-num">{amt}</td><td><a class="btn text small" target="_blank" href="{FEES}payments/{id}/receipt/">Receipt</a></td></tr>"#,
            d = date(&p.paid_on),
            iid = esc(&p.invoice_id),
            num = esc(&inv.number),
            name = esc(&st.name),
            m = rules::label(rules::PAYMENT_METHODS, &p.method),
            online = if p.order_id.is_some() { format!(" {}", chip("published", "Store")) } else { String::new() },
            r = esc(&p.reference),
            amt = esc(&money(&s, p.amount_cents)),
            id = esc(&p.id),
        ));
    }
    let since = days_ago(30);
    let by_day = repo::collections_by_day(&state.db, &since).await;
    let month: i64 = by_day.iter().map(|(_, c)| c).sum();
    let body = format!(
        r#"{head}{banner}<div class="dr-tiles">{a}{b}</div>{tabs}
<div class="card ec-table-card"><table class="ec-table"><thead><tr><th>Paid</th><th>Invoice</th><th>Student</th><th>Method</th><th>Reference</th><th class="ec-num">Amount</th><th></th></tr></thead><tbody>{rows}</tbody></table>{empty}</div>"#,
        head = head(None, ""),
        banner = flash_banner(&q),
        a = tile(
            "Last 30 days",
            &money(&s, month),
            &format!("{} days with payments", by_day.len()),
            None,
            "receipt",
            "green"
        ),
        b = tile("Payments", &payments.len().to_string(), "most recent 200 below", None, "list", "blue"),
        tabs = fee_tabs("payments", actor.role.is_admin()),
        empty = if payments.is_empty() {
            r#"<p class="muted" style="padding:16px;margin:0">No payments yet.</p>"#.to_string()
        } else {
            String::new()
        },
    );
    screen(&actor, "Payments", body)
}

// ---------------------------------------------------------------------------
// plans
// ---------------------------------------------------------------------------

async fn store_products(state: &AppState) -> Vec<(String, String)> {
    vuuut_db::repos::ecom::browse_products(
        &state.db,
        &vuuut_db::repos::ecom::ProductBrowse { sort: "title", limit: 500, ..Default::default() },
    )
    .await
    .map(|(list, _)| list.into_iter().map(|p| (p.id, p.title)).collect())
    .unwrap_or_default()
}

pub(crate) async fn plans_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let t = s.terms();
    let plans = repo::fee_plans(&state.db).await;
    let programs = repo::programs(&state.db).await;
    let products = store_products(&state).await;
    let edit = plans.iter().find(|p| Some(&p.id) == q.get("edit")).cloned().unwrap_or(repo::FeePlan {
        frequency: "monthly".into(),
        active: 1,
        ..Default::default()
    });
    let rows: String = plans
        .iter()
        .map(|p| format!(
            r#"<tr><td><b>{n}</b><br><small class="muted">{sum}</small></td><td>{prog}</td><td class="ec-num">{amt}</td><td>{freq}</td><td>{prod}</td><td>{act}</td><td class="ec-actions"><a class="btn text small" href="{FEES}plans/?edit={id}">Edit</a><form method="post" action="{FEES}plans/{id}/delete/" data-confirm="Delete {n}|Invoices raised from it stay."><button class="btn text small danger" type="submit">Delete</button></form></td></tr>"#,
            n = esc(&p.name), sum = esc(&p.summary),
            prog = esc(&p.program_id.as_deref().and_then(|i| programs.iter().find(|x| x.id == i)).map(|x| x.name.clone()).unwrap_or_else(|| "All".into())),
            amt = esc(&money(&s, p.amount_cents)), freq = rules::label(rules::FEE_FREQUENCIES, &p.frequency),
            prod = p.product_id.as_deref().and_then(|i| products.iter().find(|(id, _)| id == i)).map(|(id, title)| format!(r#"<a href="/vuuut/ecom/products/{}/">{}</a>"#, esc(id), esc(title))).unwrap_or_default(),
            act = if p.active != 0 { chip("published", "Active") } else { chip("draft", "Off") }, id = esc(&p.id)))
        .collect();
    let form = format!(
        r#"<form method="post" action="{FEES}plans/" class="ims-inline">{id}{name}{prog}{amt}{freq}{prod}{sum}{act}<button class="btn tonal" type="submit">{label}</button></form>
<p class="muted" style="margin:8px 0 0">Link a store product and families can pay online: when its order is paid, the oldest open invoice from this plan for that student (matched by email, or the admission number in the order note) is settled.</p>"#,
        id = if edit.id.is_empty() {
            String::new()
        } else {
            format!(r#"<input type="hidden" name="id" value="{}">"#, esc(&edit.id))
        },
        name = input("name", "Name (Tuition, Admission, Transport)", &edit.name, r#" required maxlength="120""#),
        prog = select(
            "program",
            t.program,
            &program_options(&programs),
            edit.program_id.as_deref().unwrap_or(""),
            Some("All"),
            false
        ),
        amt = input(
            "amount",
            &format!("Amount ({})", s.currency),
            &if edit.amount_cents > 0 { rules::money_input(edit.amount_cents) } else { String::new() },
            r#" inputmode="decimal" required"#
        ),
        freq = select("frequency", "Billed", &list_options(rules::FEE_FREQUENCIES), &edit.frequency, None, true),
        prod = select(
            "product",
            "Pay online with store product",
            &products,
            edit.product_id.as_deref().unwrap_or(""),
            Some("None"),
            false
        ),
        sum = input("summary", "Note", &edit.summary, r#" maxlength="200""#),
        act = checkbox("active", "Active", edit.active != 0),
        label = if edit.id.is_empty() { "Add plan" } else { "Save" },
    );
    let body = format!(
        r#"{head}{banner}{tabs}<div class="card ec-table-card">{table}<div class="ims-inline-wrap">{form}</div></div>"#,
        head = head(None, ""),
        banner = flash_banner(&q),
        tabs = fee_tabs("plans", true),
        table = if rows.is_empty() {
            r#"<p class="muted" style="padding:16px;margin:0">No fee plans yet.</p>"#.to_string()
        } else {
            format!(
                r#"<table class="ec-table"><thead><tr><th>Plan</th><th>{}</th><th class="ec-num">Amount</th><th>Billed</th><th>Online</th><th></th><th></th></tr></thead><tbody>{rows}</tbody></table>"#,
                esc(t.program)
            )
        },
    );
    screen(&actor, "Fee plans", body)
}

pub(crate) async fn plan_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{FEES}plans/");
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let name = vuuut_core::directory::clean(&get("name"), 120);
    if name.is_empty() {
        return flash_to(&back, "error", "Name the plan.");
    }
    let Some(amount) = rules::parse_money(&get("amount")).filter(|a| *a > 0) else {
        return flash_to(&back, "error", "Give an amount above zero.");
    };
    let p = repo::FeePlan {
        name,
        program_id: id_of(f.get("program")),
        amount_cents: amount,
        frequency: rules::pick(rules::FEE_FREQUENCIES, &get("frequency")).to_string(),
        product_id: id_of(f.get("product")),
        summary: vuuut_core::directory::clean(&get("summary"), 200),
        active: (get("active") == "1") as i64,
        ..Default::default()
    };
    match repo::save_fee_plan(&state.db, id_of(f.get("id")).as_deref(), &p).await {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn plan_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{FEES}plans/");
    if is_id(&id) && repo::delete_fee_plan(&state.db, &id).await.is_ok() {
        return flash_to(&back, "ok", "Deleted.");
    }
    flash_to(&back, "error", "That could not be deleted.")
}

// ---------------------------------------------------------------------------
// invoices
// ---------------------------------------------------------------------------

fn plan_options(s: &Settings, plans: &[repo::FeePlan]) -> Vec<(String, String)> {
    plans
        .iter()
        .filter(|p| p.active != 0)
        .map(|p| (p.id.clone(), format!("{} — {}", p.name, money(s, p.amount_cents))))
        .collect()
}

pub(crate) async fn invoice_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let plans = repo::fee_plans(&state.db).await;
    let student = match id_of(q.get("student")) {
        Some(id) => repo::find_student(&state.db, &id).await,
        None => None,
    };
    let due = (chrono::Utc::now() + chrono::Duration::days(14)).format("%Y-%m-%d").to_string();
    let body = format!(
        r#"{head}{banner}<form id="ims-invoice" method="post" action="{INVOICES}new/" class="card padded" style="max-width:640px">
{who}{plan}{title}<div class="wf-two">{amt}{issued}</div>{due}{note}<p class="muted" style="margin:0">With a plan chosen, a blank title or amount is taken from the plan.</p></form>"#,
        head = crate::tools::tool_head_back("ims", INVOICES, Some("ims-invoice"), ""),
        banner = flash_banner(&q),
        who = input(
            "admission_no",
            &format!("{} admission number", s.terms().student),
            student.as_ref().map(|x| x.admission_no.as_str()).unwrap_or(""),
            r#" required maxlength="40""#
        ),
        plan = select("plan", "Fee plan", &plan_options(&s, &plans), "", Some("— (one-off)"), false),
        title = input("title", "Title (April tuition)", "", r#" maxlength="160""#),
        amt = input("amount", &format!("Amount ({})", s.currency), "", r#" inputmode="decimal""#),
        issued = input("issued_on", "Issued", &today(), r#" type="date" required"#),
        due = input("due_on", "Due", &due, r#" type="date" required"#),
        note = input("note", "Note on the invoice", "", r#" maxlength="300""#),
    );
    screen(&actor, "New invoice", body)
}

pub(crate) async fn invoice_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{INVOICES}new/");
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let Some(st) = repo::student_by_admission(&state.db, get("admission_no").trim()).await else {
        return flash_to(&back, "error", "No student has that admission number.");
    };
    let plan = match id_of(f.get("plan")) {
        Some(id) => repo::find_fee_plan(&state.db, &id).await,
        None => None,
    };
    let title = {
        let t = vuuut_core::directory::clean(&get("title"), 160);
        if t.is_empty() {
            plan.as_ref().map(|p| p.name.clone()).unwrap_or_default()
        } else {
            t
        }
    };
    if title.is_empty() {
        return flash_to(&format!("{back}?student={}", st.id), "error", "Give the invoice a title.");
    }
    let amount = match rules::parse_money(&get("amount")) {
        Some(a) if a > 0 => a,
        _ => match &plan {
            Some(p) if get("amount").trim().is_empty() => p.amount_cents,
            _ => return flash_to(&format!("{back}?student={}", st.id), "error", "Give an amount above zero."),
        },
    };
    let issued = rules::date_or_empty(&get("issued_on"));
    let due = rules::date_or_empty(&get("due_on"));
    if issued.is_empty() || due.is_empty() || due < issued {
        return flash_to(
            &format!("{back}?student={}", st.id),
            "error",
            "Give an issue date and a due date on or after it.",
        );
    }
    match repo::insert_invoice(
        &state.db,
        &st.id,
        plan.as_ref().map(|p| p.id.as_str()),
        &title,
        amount,
        &issued,
        &due,
        &vuuut_core::directory::clean(&get("note"), 300),
    )
    .await
    {
        Ok(id) => flash_to(&format!("{INVOICES}{id}/"), "ok", "Invoice raised."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn invoice_bulk_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let t = s.terms();
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let plans = repo::fee_plans(&state.db).await;
    let due = (chrono::Utc::now() + chrono::Duration::days(14)).format("%Y-%m-%d").to_string();
    let body = format!(
        r#"{head}{banner}<form id="ims-bulk-invoice" method="post" action="{INVOICES}bulk/" class="card padded" style="max-width:640px">
<p class="muted" style="margin-top:0">One invoice for every active {student} in a {section} or a whole {program}.</p>{prog}{sec}{plan}{title}<div class="wf-two">{issued}{due}</div></form>"#,
        head = crate::tools::tool_head_back("ims", INVOICES, Some("ims-bulk-invoice"), ""),
        banner = flash_banner(&q),
        student = esc(&t.student.to_lowercase()),
        section = esc(&t.section.to_lowercase()),
        program = esc(&t.program.to_lowercase()),
        prog = select("program", t.program, &program_options(&programs), "", Some("—"), false),
        sec = select(
            "section",
            &format!("or one {}", t.section.to_lowercase()),
            &section_options(&programs, &sections),
            "",
            Some("—"),
            false
        ),
        plan = select("plan", "Fee plan", &plan_options(&s, &plans), "", None, true),
        title = input("title", "Title (blank: the plan's name)", "", r#" maxlength="160""#),
        issued = input("issued_on", "Issued", &today(), r#" type="date" required"#),
        due = input("due_on", "Due", &due, r#" type="date" required"#),
    );
    screen(&actor, "Bill a group", body)
}

pub(crate) async fn invoice_bulk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{INVOICES}bulk/");
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let Some(plan) = (match id_of(f.get("plan")) {
        Some(id) => repo::find_fee_plan(&state.db, &id).await,
        None => None,
    }) else {
        return flash_to(&back, "error", "Choose a fee plan.");
    };
    let section = id_of(f.get("section"));
    let program = id_of(f.get("program"));
    if section.is_none() && program.is_none() {
        return flash_to(&back, "error", "Choose who to bill.");
    }
    let issued = rules::date_or_empty(&get("issued_on"));
    let due = rules::date_or_empty(&get("due_on"));
    if issued.is_empty() || due.is_empty() || due < issued {
        return flash_to(&back, "error", "Give an issue date and a due date on or after it.");
    }
    let title = {
        let t = vuuut_core::directory::clean(&get("title"), 160);
        if t.is_empty() {
            plan.name.clone()
        } else {
            t
        }
    };
    let (students, _) = repo::browse_students(
        &state.db,
        &repo::StudentQuery {
            section_id: section.as_deref(),
            program_id: if section.is_some() { None } else { program.as_deref() },
            status: Some("active"),
            limit: 5000,
            ..Default::default()
        },
    )
    .await;
    let mut n = 0;
    for st in &students {
        if repo::insert_invoice(&state.db, &st.id, Some(&plan.id), &title, plan.amount_cents, &issued, &due, "")
            .await
            .is_ok()
        {
            n += 1;
        }
    }
    flash_to(INVOICES, "ok", &format!("Raised {n} {}.", if n == 1 { "invoice" } else { "invoices" }))
}

pub(crate) async fn invoice_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(inv) = (if is_id(&id) { repo::find_invoice(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That invoice could not be found.");
    };
    let s = ims_settings(&state);
    let st = repo::find_student(&state.db, &inv.student_id).await.unwrap_or_default();
    let payments = repo::payments_for_invoice(&state.db, &inv.id).await;
    let pay_rows: String = payments
        .iter()
        .map(|p| format!(
            r#"<tr><td>{d}</td><td>{m}</td><td>{r}</td><td class="ec-num">{a}</td><td class="ec-actions"><a class="btn text small" target="_blank" href="{FEES}payments/{id}/receipt/">Receipt</a><form method="post" action="{FEES}payments/{id}/delete/" data-confirm="Remove this payment|The invoice's balance goes back up."><button class="btn text small danger" type="submit">Remove</button></form></td></tr>"#,
            d = date(&p.paid_on), m = rules::label(rules::PAYMENT_METHODS, &p.method), r = esc(&p.reference), a = esc(&money(&s, p.amount_cents)), id = esc(&p.id)))
        .collect();
    let pay_form = if inv.is_open() {
        format!(
            r#"<div class="section">Record a payment</div><div class="card padded"><form method="post" action="{INVOICES}{id}/pay/" class="ims-inline">{amt}{method}{paid}{reference}<button class="btn" type="submit">{ic} Record</button></form></div>"#,
            id = esc(&inv.id),
            amt = input(
                "amount",
                &format!("Amount ({})", s.currency),
                &rules::money_input(inv.balance()),
                r#" inputmode="decimal" required"#
            ),
            method = select("method", "Method", &list_options(rules::PAYMENT_METHODS), "cash", None, true),
            paid = input("paid_on", "Paid on", &today(), r#" type="date" required"#),
            reference = input("reference", "Reference (receipt book, transaction id)", "", r#" maxlength="120""#),
            ic = svg("check"),
        )
    } else {
        String::new()
    };
    let actions = format!(
        r#"<a class="btn text" target="_blank" href="{INVOICES}{id}/print/">{} Print</a>"#,
        svg("open"),
        id = esc(&inv.id)
    );
    let body = format!(
        r#"{head}{banner}<div class="dr-split"><div>
<div class="card padded"><div class="ims-inv-head"><div><h2>{num}</h2><p class="muted">{title}</p></div>{status}</div>
<dl class="ims-facts"><div><dt>Student</dt><dd><a href="/vuuut/ims/students/{sid}/">{name}</a> · {no}</dd></div><div><dt>Issued</dt><dd>{issued}</dd></div><div><dt>Due</dt><dd>{due}</dd></div><div><dt>Amount</dt><dd>{amt}</dd></div><div><dt>Paid</dt><dd>{paid}</dd></div><div><dt>Balance</dt><dd><b>{bal}</b></dd></div>{note}</dl></div>
{pay_form}
<div class="section">Payments</div><div class="card ec-table-card">{pays}</div></div>
<div><div class="section">Invoice</div><div class="card rows">
{void}
<form method="post" action="{INVOICES}{id}/delete/" data-confirm="Delete {num}|It and its payments are deleted. Void it instead to keep the record." class="row"><button class="row-btn danger" type="submit"{admin}><span class="ic tint-red">{del}</span><div class="body"><span class="title">Delete</span><span class="sub">Administrators only</span></div></button></form></div></div></div>"#,
        head = crate::tools::tool_head_back("ims", INVOICES, None, &actions),
        banner = flash_banner(&q),
        num = esc(&inv.number),
        title = esc(&inv.title),
        status = status_chip(&inv.status),
        sid = esc(&st.id),
        name = esc(&st.name),
        no = esc(&st.admission_no),
        issued = date(&inv.issued_on),
        due = date(&inv.due_on),
        amt = esc(&money(&s, inv.amount_cents)),
        paid = esc(&money(&s, inv.paid_cents)),
        bal = esc(&money(&s, inv.balance())),
        note = if inv.note.is_empty() {
            String::new()
        } else {
            format!(r#"<div><dt>Note</dt><dd>{}</dd></div>"#, esc(&inv.note))
        },
        pays = if pay_rows.is_empty() {
            r#"<p class="muted" style="padding:16px;margin:0">No payments yet.</p>"#.to_string()
        } else {
            format!(r#"<table class="ec-table"><tbody>{pay_rows}</tbody></table>"#)
        },
        void = if inv.status == "void" {
            String::new()
        } else {
            format!(
                r#"<form method="post" action="{INVOICES}{id}/void/" class="row" data-confirm="Void {num}|It stays on record with nothing owed."><button class="row-btn" type="submit"><span class="ic tint-amber">{x}</span><div class="body"><span class="title">Void</span><span class="sub">Nothing owed; kept on record</span></div></button></form>"#,
                id = esc(&inv.id),
                num = esc(&inv.number),
                x = svg("hide")
            )
        },
        id = esc(&inv.id),
        admin = if actor.role.is_admin() { "" } else { " disabled" },
        del = svg("delete"),
    );
    screen(&actor, &inv.number, body)
}

pub(crate) async fn invoice_pay(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{INVOICES}{id}/");
    let Some(inv) = (if is_id(&id) { repo::find_invoice(&state.db, &id).await } else { None }) else {
        return flash_to(INVOICES, "error", "That invoice could not be found.");
    };
    if !inv.is_open() {
        return flash_to(&back, "error", "This invoice is not open.");
    }
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let Some(amount) = rules::parse_money(&get("amount")).filter(|a| *a > 0) else {
        return flash_to(&back, "error", "Give an amount above zero.");
    };
    if amount > inv.balance() {
        return flash_to(&back, "error", "That is more than the balance.");
    }
    let paid_on = rules::date_or_empty(&get("paid_on"));
    let paid_on = if paid_on.is_empty() { today() } else { paid_on };
    match repo::record_payment(
        &state.db,
        &inv,
        amount,
        rules::pick(rules::PAYMENT_METHODS, &get("method")),
        &vuuut_core::directory::clean(&get("reference"), 120),
        &paid_on,
        "",
        None,
    )
    .await
    {
        Ok(_) => flash_to(&back, "ok", "Payment recorded. Its receipt is in the list below."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn invoice_void(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{INVOICES}{id}/");
    if is_id(&id) && repo::void_invoice(&state.db, &id).await.is_ok() {
        return flash_to(&back, "ok", "Voided.");
    }
    flash_to(&back, "error", "That could not be changed.")
}

pub(crate) async fn invoice_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if is_id(&id) && repo::delete_invoice(&state.db, &id).await.is_ok() {
        return flash_to(INVOICES, "ok", "Invoice deleted.");
    }
    flash_to(INVOICES, "error", "That could not be deleted.")
}

pub(crate) async fn payment_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !is_id(&id) {
        return flash_to(INVOICES, "error", "That payment could not be found.");
    }
    match repo::delete_payment(&state.db, &id).await {
        Ok(Some(inv)) => flash_to(&format!("{INVOICES}{inv}/"), "ok", "Payment removed."),
        Ok(None) => flash_to(INVOICES, "ok", "Payment removed."),
        Err(_) => flash_to(INVOICES, "error", "That could not be removed."),
    }
}

/// The invoice body, also printed from the student portal.
pub(crate) fn invoice_html(
    s: &Settings,
    inv: &repo::Invoice,
    st: &repo::Student,
    class: &str,
    payments: &[repo::Payment],
) -> String {
    let pays: String = payments
        .iter()
        .map(|p| {
            format!(
                r#"<tr><td>{}</td><td>{}</td><td>{}</td><td class="n">{}</td></tr>"#,
                esc(&rules::human_date(&p.paid_on)),
                rules::label(rules::PAYMENT_METHODS, &p.method),
                esc(&p.reference),
                esc(&money(s, p.amount_cents))
            )
        })
        .collect();
    format!(
        r#"<h1>Invoice {num}</h1><div class="kv"><div><span>Student</span><b>{name}</b></div><div><span>Admission no.</span><b>{no}</b></div><div><span>Class</span><b>{class}</b></div><div><span>Issued</span><b>{issued}</b></div><div><span>Due</span><b>{due}</b></div><div><span>Status</span><b>{status}</b></div></div>
<table><thead><tr><th>Item</th><th class="n">Amount</th></tr></thead><tbody><tr><td>{title}{note}</td><td class="n">{amt}</td></tr></tbody></table>
{pays}<div class="sum"><div><span class="muted">Amount</span><b>{amt}</b></div><div><span class="muted">Paid</span><b>{paid}</b></div><div><span class="muted">Balance</span><b>{bal}</b></div></div>"#,
        num = esc(&inv.number),
        name = esc(&st.name),
        no = esc(&st.admission_no),
        class = esc(class),
        issued = esc(&rules::human_date(&inv.issued_on)),
        due = esc(&rules::human_date(&inv.due_on)),
        status = rules::label(rules::INVOICE_STATUSES, &inv.status),
        title = esc(&inv.title),
        note = if inv.note.is_empty() {
            String::new()
        } else {
            format!(r#"<br><small class="muted">{}</small>"#, esc(&inv.note))
        },
        amt = esc(&money(s, inv.amount_cents)),
        pays = if pays.is_empty() {
            String::new()
        } else {
            format!(
                r#"<h3>Payments</h3><table><thead><tr><th>Date</th><th>Method</th><th>Reference</th><th class="n">Amount</th></tr></thead><tbody>{pays}</tbody></table>"#
            )
        },
        paid = esc(&money(s, inv.paid_cents)),
        bal = esc(&money(s, inv.balance())),
    )
}

pub(crate) async fn invoice_print(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(inv) = (if is_id(&id) { repo::find_invoice(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That invoice could not be found.");
    };
    let s = ims_settings(&state);
    let st = repo::find_student(&state.db, &inv.student_id).await.unwrap_or_default();
    let class = section_label(
        &repo::programs(&state.db).await,
        &repo::sections(&state.db).await,
        st.section_id.as_deref(),
        st.program_id.as_deref(),
    );
    let payments = repo::payments_for_invoice(&state.db, &inv.id).await;
    printable(&s, &format!("Invoice {}", inv.number), &invoice_html(&s, &inv, &st, &class, &payments))
}

pub(crate) async fn receipt(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(p) = (if is_id(&id) { repo::find_payment(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That payment could not be found.");
    };
    let s = ims_settings(&state);
    let inv = repo::find_invoice(&state.db, &p.invoice_id).await.unwrap_or_default();
    let st = repo::find_student(&state.db, &p.student_id).await.unwrap_or_default();
    let body = format!(
        r#"<h1>Payment receipt</h1><div class="kv"><div><span>Receipt</span><b>{rid}</b></div><div><span>Date</span><b>{d}</b></div><div><span>Received from</span><b>{name}</b></div><div><span>Admission no.</span><b>{no}</b></div><div><span>For invoice</span><b>{num} — {title}</b></div><div><span>Method</span><b>{m}{r}</b></div></div>
<div class="sum"><div><span class="muted">Received</span><b>{amt}</b></div><div><span class="muted">Balance on invoice</span><b>{bal}</b></div></div><div class="sig"><span>Received by</span><span>Accounts office</span></div>"#,
        rid = esc(&p.id[p.id.len().saturating_sub(8)..].to_uppercase()),
        d = esc(&rules::human_date(&p.paid_on)),
        name = esc(&st.name),
        no = esc(&st.admission_no),
        num = esc(&inv.number),
        title = esc(&inv.title),
        m = rules::label(rules::PAYMENT_METHODS, &p.method),
        r = if p.reference.is_empty() { String::new() } else { format!(" · {}", esc(&p.reference)) },
        amt = esc(&money(&s, p.amount_cents)),
        bal = esc(&money(&s, inv.balance())),
    );
    printable(&s, "Receipt", &body)
}

pub(crate) async fn invoices_csv(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let (list, _) = repo::browse_invoices(&state.db, &repo::InvoiceQuery { limit: 10000, ..Default::default() }).await;
    let mut out = String::from("Number,Admission no,Student,Title,Issued,Due,Amount,Paid,Balance,Status\n");
    let mut cache: HashMap<String, repo::Student> = HashMap::new();
    for i in &list {
        if !cache.contains_key(&i.student_id) {
            cache.insert(i.student_id.clone(), repo::find_student(&state.db, &i.student_id).await.unwrap_or_default());
        }
        let st = &cache[&i.student_id];
        let cells = [
            csv(&i.number),
            csv(&st.admission_no),
            csv(&st.name),
            csv(&i.title),
            csv(&i.issued_on),
            csv(&i.due_on),
            rules::money_input(i.amount_cents),
            rules::money_input(i.paid_cents),
            rules::money_input(i.balance()),
            csv(&i.status),
        ];
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    csv_response("invoices", out)
}
