//! Referrals: what affiliates are owed for. Filter by status, kind or
//! affiliate; approve (pending → unpaid), reject, reopen, add one by hand
//! (a deal closed by phone), delete one that was a mistake. A paid referral
//! cannot be changed here — undo its payout instead. Editor and above.
//! Visits — every arrival through an affiliate link — are here too.

use super::*;

pub(crate) fn referral_row(_s: &Settings, r: &repo::Referral, actions: bool) -> String {
    let (chip, label) = referral_chip(&r.status);
    let buttons = if actions && r.status != "paid" {
        let b = |st: &str, text: &str, cls: &str| {
            format!(
                r#"<form method="post" action="{REFERRALS}{id}/status/"><input type="hidden" name="status" value="{st}"><button class="btn {cls} small" type="submit">{text}</button></form>"#,
                id = esc(&r.id)
            )
        };
        match r.status.as_str() {
            "pending" => format!("{}{}", b("unpaid", "Approve", ""), b("rejected", "Reject", "tonal")),
            "unpaid" => b("rejected", "Reject", "tonal"),
            _ => b("pending", "Reopen", "tonal"),
        }
    } else {
        String::new()
    };
    format!(
        r#"<div class="row dr-listing"><span class="ic tint-{tint}">{ic}</span>
<div class="body"><span class="title">{amt} <span class="chip {chip}">{label}</span> <span class="chip tonal">{kind}</span></span>
<span class="detail">{who}{desc} · {when}</span></div><div class="trailing jb-review">{buttons}</div></div>"#,
        tint = match r.kind.as_str() {
            "sale" => "green",
            "signup" => "blue",
            "subscription" => "purple",
            _ => "slate",
        },
        ic = svg(match r.kind.as_str() {
            "sale" => "sell",
            "signup" => "person",
            "subscription" => "calendar",
            _ => "edit",
        }),
        amt = esc(&rules::amount(r.commission_cents, &r.currency)),
        kind = esc(rules::kind_label(&r.kind)),
        who = if r.affiliate_name.is_empty() {
            String::new()
        } else {
            format!(r#"<a href="{PEOPLE}{}/">{}</a> · "#, esc(&r.affiliate_id), esc(&r.affiliate_name))
        },
        desc = esc(&r.description),
        when = date(&r.created_at),
    )
}

pub(crate) async fn referrals_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = aff_settings(&state);
    let status = rules::REFERRAL_STATUSES.iter().map(|x| x.0).find(|k| q.get("status").map(String::as_str) == Some(*k));
    let kind = rules::KINDS.iter().map(|x| x.0).find(|k| q.get("kind").map(String::as_str) == Some(*k));
    let people = repo::list(&state.db, None).await;
    let affiliate = q.get("affiliate").filter(|id| people.iter().any(|a| &a.id == *id)).cloned();
    let page: i64 = q.get("page").and_then(|p| p.parse().ok()).unwrap_or(1).clamp(1, 10_000);
    let per = 50;
    let (rows, total) = repo::referrals(
        &state.db,
        &repo::ReferralQuery {
            status,
            kind,
            affiliate_id: affiliate.as_deref(),
            limit: per,
            offset: (page - 1) * per,
            ..Default::default()
        },
    )
    .await;
    let counts = repo::referral_counts(&state.db).await;
    let keep = affiliate.as_ref().map(|a| format!("&amp;affiliate={a}")).unwrap_or_default();
    let seg = |key: Option<&str>, label: &str| {
        let n = match key {
            Some(k) => counts.get(k).copied().unwrap_or(0),
            None => counts.values().sum(),
        };
        format!(
            r#"<a class="chip{on}" href="{REFERRALS}?{st}{keep}">{label} <b>{n}</b></a>"#,
            on = if status == key { " on" } else { "" },
            st = key.map(|k| format!("status={k}")).unwrap_or_default(),
            label = esc(label)
        )
    };
    let people_opts: String = people
        .iter()
        .filter(|a| a.is_active())
        .map(|a| format!(r#"<option value="{}">{}</option>"#, esc(&a.id), esc(&a.name)))
        .collect();
    let pages = (total + per - 1) / per;
    let pager = if pages > 1 {
        let l = |n: i64| {
            format!("{REFERRALS}?page={n}{}{}", status.map(|s| format!("&amp;status={s}")).unwrap_or_default(), keep)
        };
        format!(
            r#"<nav class="pr-pager">{}<span class="muted">Page {page} of {pages}</span>{}</nav>"#,
            if page > 1 {
                format!(r#"<a class="btn text small" href="{}">← Newer</a>"#, l(page - 1))
            } else {
                String::new()
            },
            if page < pages {
                format!(r#"<a class="btn text small" href="{}">Older →</a>"#, l(page + 1))
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };
    page_for_role(
        actor.role,
        "Referrals",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}<div class="pr-chips rise" style="--i:2">{all}{segs}</div>
<div class="dr-split"><div class="rise" style="--i:3"><p class="muted dr-lead">{count}</p>{body}{pager}</div>
<form class="card padded rise" style="--i:4" method="post" action="{REFERRALS}new/"><div class="section" style="margin-top:0">Add a referral by hand</div>
<label class="field fixed"><select name="affiliate_id" required>{people_opts}</select><span>Affiliate</span>{caret}</label>
<label class="field"><input name="description" maxlength="300" placeholder=" " required><span>What for — e.g. Annual plan sold by phone</span></label>
<div class="ec-grid2"><label class="field"><input name="amount" inputmode="decimal" placeholder=" "><span>Sale amount ({cur})</span></label><label class="field"><input name="commission" inputmode="decimal" placeholder=" "><span>Commission (blank: their rate)</span></label></div>
<button class="btn" type="submit">{add} Add referral</button></form></div>"#,
            head = crate::tools::tool_head_back("affiliates", BASE, None, &format!(r#"<a class="btn text" href="{REFERRALS}export.csv">{} Export CSV</a>"#, svg("import"))),
            tabs = tabs_for(&state, "referrals", &actor).await,
            banner = flash_banner(&q),
            all = seg(None, "All"),
            segs = rules::REFERRAL_STATUSES.iter().map(|(k, l)| seg(Some(k), l)).collect::<String>(),
            count = esc(&countable(total, "referral")),
            body = if rows.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">Nothing here. Referrals appear when somebody who came through an affiliate link buys, joins or pays.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{}</div>"#, rows.iter().map(|r| referral_row(&s, r, true)).collect::<String>()) },
            caret = SELECT_CARET,
            cur = esc(&s.currency),
            add = svg("add"),
        ),
        true,
    )
    .into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct ReferralStatusForm {
    status: String,
}

pub(crate) async fn referral_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<ReferralStatusForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(REFERRALS, "error", "That referral could not be found.");
    }
    match repo::set_referral_status(&state.db, &id, &f.status).await {
        Ok(true) => flash_to(
            REFERRALS,
            "ok",
            match rules::referral_status(&f.status) {
                "unpaid" => "Approved — it will be in the next payout.",
                "rejected" => "Rejected.",
                _ => "Reopened.",
            },
        ),
        _ => flash_to(REFERRALS, "error", "A paid referral cannot be changed. Undo its payout first."),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct ManualForm {
    affiliate_id: String,
    description: String,
    amount: String,
    commission: String,
}

pub(crate) async fn referral_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<ManualForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let s = aff_settings(&state);
    let Some(a) = Some(f.affiliate_id.trim()).filter(|i| vuuut_core::ids::is_objectid(i)) else {
        return flash_to(REFERRALS, "error", "Choose an affiliate.");
    };
    let Some(a) = repo::find(&state.db, a).await else { return flash_to(REFERRALS, "error", "Choose an affiliate.") };
    let description = vuuut_core::directory::clean(&f.description, 300);
    if description.is_empty() {
        return flash_to(REFERRALS, "error", "Say what the referral is for.");
    }
    let Some(amount) = vuuut_core::directory::parse_price(&f.amount) else {
        return flash_to(REFERRALS, "error", "The sale amount is not a number.");
    };
    let commission = if f.commission.trim().is_empty() {
        rules::commission(amount, a.rate(&s))
    } else {
        match vuuut_core::directory::parse_price(&f.commission) {
            Some(c) => c,
            None => return flash_to(REFERRALS, "error", "The commission is not a number."),
        }
    };
    if commission <= 0 {
        return flash_to(
            REFERRALS,
            "error",
            "That would be a commission of nothing — give a sale amount or a commission.",
        );
    }
    let reference = vuuut_core::ids::new_id();
    match repo::insert_referral(
        &state.db,
        &repo::NewReferral {
            affiliate_id: &a.id,
            visit_id: None,
            kind: "manual",
            reference: &reference,
            description: &description,
            amount_cents: amount,
            commission_cents: commission,
            currency: &s.currency,
            status: "unpaid",
        },
    )
    .await
    {
        Ok(Some(_)) => {
            flash_to(REFERRALS, "ok", &format!("Added {} for {}.", rules::amount(commission, &s.currency), a.name))
        }
        _ => flash_to(REFERRALS, "error", "That could not be added."),
    }
}

pub(crate) async fn referral_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(REFERRALS, "error", "That referral could not be found.");
    }
    let _ = repo::delete_referral(&state.db, &id).await;
    flash_to(REFERRALS, "ok", "Referral deleted.")
}

pub(crate) async fn referrals_csv(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let (rows, _) = repo::referrals(&state.db, &repo::ReferralQuery { limit: 5000, ..Default::default() }).await;
    let cell = |v: &str| format!("\"{}\"", vuuut_core::forms::csv_safe(v).replace('"', "\"\""));
    let cents = |c: i64| format!("{}.{:02}", c / 100, (c % 100).abs());
    let mut out = String::from("date,affiliate,kind,description,status,sale_amount,commission,currency\n");
    for r in &rows {
        out.push_str(
            &[
                cell(&r.created_at),
                cell(&r.affiliate_name),
                cell(&r.kind),
                cell(&r.description),
                cell(&r.status),
                cell(&cents(r.amount_cents)),
                cell(&cents(r.commission_cents)),
                cell(&r.currency),
            ]
            .join(","),
        );
        out.push('\n');
    }
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"affiliate-referrals-{}.csv\"", crate::export_date_stamp()),
            ),
        ],
        out,
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// visits
// ---------------------------------------------------------------------------

pub(crate) async fn visits_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let people = repo::list(&state.db, None).await;
    let affiliate = q.get("affiliate").filter(|id| people.iter().any(|a| &a.id == *id)).cloned();
    let (rows, total) = repo::visits(&state.db, affiliate.as_deref(), 200, 0).await;
    let name = |id: &str| people.iter().find(|a| a.id == id).map(|a| a.name.clone()).unwrap_or_default();
    let list: String = rows
        .iter()
        .map(|v| {
            format!(
                r#"<tr><td>{when}</td><td><a href="{PEOPLE}{aid}/">{who}</a></td><td class="af-url">{url}</td><td class="af-url">{refr}</td><td>{camp}</td><td>{conv}</td></tr>"#,
                when = esc(v.created_at.get(..16).unwrap_or("")),
                aid = esc(&v.affiliate_id),
                who = esc(&name(&v.affiliate_id)),
                url = esc(&v.url),
                refr = esc(if v.referrer.is_empty() { "Direct" } else { &v.referrer }),
                camp = esc(&v.campaign),
                conv = if v.referral_id.is_some() { r#"<span class="chip published">Converted</span>"# } else { "" },
            )
        })
        .collect();
    let opts: String = std::iter::once(r#"<option value="">Everyone</option>"#.to_string())
        .chain(people.iter().map(|a| {
            format!(
                r#"<option value="{id}"{s}>{n}</option>"#,
                id = esc(&a.id),
                s = if affiliate.as_deref() == Some(a.id.as_str()) { " selected" } else { "" },
                n = esc(&a.name)
            )
        }))
        .collect();
    let pages = repo::top_pages(&state.db, affiliate.as_deref(), 8).await;
    page_for_role(
        actor.role,
        "Affiliate visits",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}
<form class="dr-filter pr-filter rise" style="--i:2" method="get"><label class="field fixed" style="margin:0;min-width:260px"><select name="affiliate">{opts}</select><span>Affiliate</span>{caret}</label><button class="btn tonal" type="submit">{search} Filter</button></form>
<div class="dr-split"><div class="rise" style="--i:3"><p class="muted dr-lead">{count} · the newest 200. Addresses are stored only as a salted hash.</p>
<div class="card padded af-table-wrap"><table class="af-table"><thead><tr><th>When</th><th>Affiliate</th><th>Landing page</th><th>From</th><th>Campaign</th><th></th></tr></thead><tbody>{list}</tbody></table>{empty}</div></div>
<div class="rise" style="--i:4"><div class="section" style="margin-top:0">Top landing pages</div><div class="card padded"><ol class="af-pages">{pages}</ol></div></div></div>"#,
            head = crate::tools::tool_head_back("affiliates", BASE, None, ""),
            tabs = tabs_for(&state, "visits", &actor).await,
            caret = SELECT_CARET,
            search = svg("search"),
            count = esc(&countable(total, "visit")),
            empty = if rows.is_empty() { r#"<p class="muted" style="margin:12px 0 0">No visits yet. They are recorded when somebody opens the site through an affiliate's link.</p>"# } else { "" },
            pages = pages.iter().map(|(u, n)| format!("<li><span>{}</span><b>{n}</b></li>", esc(u))).collect::<String>(),
        ),
        true,
    )
    .into_response()
}
