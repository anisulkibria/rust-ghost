//! Payouts: who is owed what, paying them, and the record of what was paid.
//!
//! "Pay" marks every approved, unpaid referral of an affiliate as paid in
//! one payout (`repo::create_payout`, a single transaction). Nothing here
//! sends money: staff pay through PayPal, the bank or Stripe, and record it
//! — the batch CSV is in PayPal's mass-payment format (email, amount,
//! currency, id, note). Undoing a payout makes its referrals owed again.
//! Paying moves money, so it is Administrator only.

use super::*;

pub(crate) fn payout_row(_s: &Settings, p: &repo::Payout) -> String {
    format!(
        r#"<div class="row dr-listing"><span class="ic tint-green">{ic}</span><div class="body"><span class="title">{amt} <span class="chip tonal">{method}</span></span>
<span class="detail">{who}{n} referrals · {when}{refr}</span></div>
<div class="trailing"><a class="btn text small" href="{PAYOUTS}{id}/export.csv">CSV</a><form method="post" action="{PAYOUTS}{id}/delete/" data-confirm="Undo this payout|Its {n} referrals become unpaid again. Do this only if the money did not go out."><button class="icon-btn" type="submit" title="Undo payout">{undo}</button></form></div></div>"#,
        ic = svg("sell"),
        amt = esc(&rules::amount(p.amount_cents, &p.currency)),
        method = esc(&p.method),
        who = if p.affiliate_name.is_empty() { String::new() } else { format!("{} · ", esc(&p.affiliate_name)) },
        n = p.referrals,
        when = date(&p.created_at),
        refr = if p.reference.is_empty() { String::new() } else { format!(" · ref. {}", esc(&p.reference)) },
        id = esc(&p.id),
        undo = svg("delete"),
    )
}

pub(crate) async fn payouts_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = aff_settings(&state);
    let people = repo::list(&state.db, None).await;
    let owed = repo::owed(&state.db).await;
    let admin = actor.role.is_admin();
    let rows: String = owed
        .iter()
        .filter_map(|(aid, cents, n)| {
            let a = people.iter().find(|p| &p.id == aid)?;
            let ready = *cents >= s.min_payout_cents;
            Some(format!(
                r#"<div class="row dr-listing"><span class="lm-avatar">{ini}</span><div class="body"><span class="title"><a href="{PEOPLE}{id}/">{name}</a> {chip}</span>
<span class="detail">{n} · pay to {pay}</span></div><div class="trailing jb-review"><b class="af-owed">{amt}</b>{btn}</div></div>"#,
                ini = esc(&a.initials()),
                id = esc(&a.id),
                name = esc(&a.name),
                chip = if ready { r#"<span class="chip published">Ready</span>"#.to_string() } else { format!(r#"<span class="chip draft">Under {}</span>"#, esc(&rules::amount(s.min_payout_cents, &s.currency))) },
                n = countable(*n, "approved referral"),
                pay = esc(if a.payment_email.is_empty() { &a.email } else { &a.payment_email }),
                amt = esc(&rules::amount(*cents, &s.currency)),
                btn = if admin { format!(r#"<form method="post" action="{PAYOUTS}pay/"><input type="hidden" name="affiliate_id" value="{id}"><button class="btn small" type="submit">Mark paid</button></form>"#, id = esc(&a.id)) } else { String::new() },
            ))
        })
        .collect();
    let ready_total: i64 = owed.iter().filter(|o| o.1 >= s.min_payout_cents).map(|o| o.1).sum();
    let ready_n = owed.iter().filter(|o| o.1 >= s.min_payout_cents).count();
    let history = repo::payouts(&state.db, None, 100).await;
    page_for_role(
        actor.role,
        "Payouts",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="card padded af-paybar rise" style="--i:2"><div><b>{ready_total}</b><span class="muted">ready to pay to {ready_who} (balances of {min} or more)</span></div>{payall}</div>
<div class="dr-split"><div class="rise" style="--i:3"><div class="section" style="margin-top:0">Owed now</div>{owed}</div>
<div class="rise" style="--i:4"><div class="section" style="margin-top:0">Paid</div>{history}</div></div>"#,
            head = crate::tools::tool_head_back("affiliates", BASE, None, &format!(r#"<a class="btn text" href="{PAYOUTS}owed.csv">{} Export what's owed (PayPal)</a>"#, svg("import"))),
            tabs = tabs_for(&state, "payouts", &actor).await,
            banner = flash_banner(&q),
            ready_total = esc(&rules::amount(ready_total, &s.currency)),
            ready_who = countable(ready_n as i64, "affiliate"),
            min = esc(&rules::amount(s.min_payout_cents, &s.currency)),
            payall = if admin && ready_n > 0 {
                format!(
                    r#"<form method="post" action="{PAYOUTS}pay/" class="af-payall" data-confirm="Mark {ready_n} affiliates paid|Do this after the money has gone out. Each gets one payout covering all their approved referrals."><input type="hidden" name="affiliate_id" value="all"><label class="field fixed" style="margin:0"><select name="method"><option value="paypal">PayPal</option><option value="bank">Bank transfer</option><option value="stripe">Stripe</option><option value="other">Other</option></select><span>Paid by</span>{SELECT_CARET}</label><button class="btn" type="submit">{ic} Mark all ready as paid</button></form>"#,
                    ic = svg("check"),
                )
            } else {
                String::new()
            },
            owed = if rows.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">Nobody is owed anything. Approved referrals appear here.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{rows}</div>"#) },
            history = if history.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">No payouts yet.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{}</div>"#, history.iter().map(|p| payout_row(&s, p)).collect::<String>()) },
        ),
        true,
    )
    .into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct PayForm {
    affiliate_id: String,
    method: String,
    reference: String,
}

pub(crate) async fn payout_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<PayForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let s = aff_settings(&state);
    let method = match f.method.as_str() {
        "paypal" | "bank" | "stripe" | "other" => f.method.as_str(),
        _ => "manual",
    };
    let reference = vuuut_core::directory::clean(&f.reference, 191);
    let targets: Vec<String> = if f.affiliate_id == "all" {
        repo::owed(&state.db).await.into_iter().filter(|o| o.1 >= s.min_payout_cents).map(|o| o.0).collect()
    } else if vuuut_core::ids::is_objectid(&f.affiliate_id) {
        vec![f.affiliate_id.clone()]
    } else {
        return flash_to(PAYOUTS, "error", "Choose who was paid.");
    };
    let mut made = 0;
    for a in &targets {
        if let Ok(Some(_)) = repo::create_payout(&state.db, a, method, &reference, "", &s.currency).await {
            made += 1;
        }
    }
    match made {
        0 => flash_to(PAYOUTS, "error", "There was nothing to pay."),
        1 => flash_to(PAYOUTS, "ok", "Payout recorded."),
        n => flash_to(PAYOUTS, "ok", &format!("{n} payouts recorded.")),
    }
}

pub(crate) async fn payout_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(PAYOUTS, "error", "That payout could not be found.");
    }
    match repo::delete_payout(&state.db, &id).await {
        Ok(()) => flash_to(PAYOUTS, "ok", "Payout undone — its referrals are owed again."),
        Err(_) => flash_to(PAYOUTS, "error", "That could not be undone."),
    }
}

fn csv(name: &str, body: String) -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}-{}.csv\"", crate::export_date_stamp()),
            ),
        ],
        body,
    )
        .into_response()
}

fn cents(c: i64) -> String {
    format!("{}.{:02}", c / 100, c % 100)
}

/// Everyone owed at least the minimum, in PayPal's mass-payment columns:
/// recipient, amount, currency, unique id, note. No header row — PayPal's
/// upload expects none.
pub(crate) async fn owed_csv(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let s = aff_settings(&state);
    let people = repo::list(&state.db, None).await;
    let cell = |v: &str| format!("\"{}\"", vuuut_core::forms::csv_safe(v).replace('"', "\"\""));
    let title = state.settings.get_str("title").unwrap_or_default();
    let mut out = String::new();
    for (aid, owed, _) in repo::owed(&state.db).await.into_iter().filter(|o| o.1 >= s.min_payout_cents) {
        let Some(a) = people.iter().find(|p| p.id == aid) else { continue };
        let to = if a.payment_email.is_empty() { &a.email } else { &a.payment_email };
        out.push_str(
            &[
                cell(to),
                cell(&cents(owed)),
                cell(&s.currency),
                cell(&a.code),
                cell(&format!("{title} affiliate commission")),
            ]
            .join(","),
        );
        out.push('\n');
    }
    csv("affiliate-payouts-owed", out)
}

/// One payout's referrals, for the affiliate or the books.
pub(crate) async fn payout_csv(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || repo::find_payout(&state.db, &id).await.is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let (rows, _) =
        repo::referrals(&state.db, &repo::ReferralQuery { payout_id: Some(&id), limit: 5000, ..Default::default() })
            .await;
    let cell = |v: &str| format!("\"{}\"", vuuut_core::forms::csv_safe(v).replace('"', "\"\""));
    let mut out = String::from("date,affiliate,kind,description,sale_amount,commission,currency\n");
    for r in &rows {
        out.push_str(
            &[
                cell(&r.created_at),
                cell(&r.affiliate_name),
                cell(&r.kind),
                cell(&r.description),
                cell(&cents(r.amount_cents)),
                cell(&cents(r.commission_cents)),
                cell(&r.currency),
            ]
            .join(","),
        );
        out.push('\n');
    }
    csv("affiliate-payout", out)
}
