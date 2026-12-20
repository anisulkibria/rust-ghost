//! Affiliates: everyone in the programme, filtered by status, and one
//! affiliate's page — the form (name, email, code, status, their own rate,
//! where to pay them, notes), their link, numbers, referrals and payouts.
//!
//! Adding an affiliate by email makes (or finds) the site member they will
//! sign in to the portal as. Approving a pending one sends the welcome email
//! with their link. Editor and above.

use super::*;

pub(crate) async fn people_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = aff_settings(&state);
    let status = rules::STATUSES.iter().map(|x| x.0).find(|k| q.get("status").map(String::as_str) == Some(*k));
    let list = repo::list(&state.db, status).await;
    let counts = repo::counts(&state.db).await;
    let stats = repo::stats_by_affiliate(&state.db).await;
    let seg = |key: Option<&str>, label: &str| {
        let n = match key {
            Some(k) => counts.get(k).copied().unwrap_or(0),
            None => counts.values().sum(),
        };
        format!(
            r#"<a class="chip{on}" href="{PEOPLE}{qs}">{label} <b>{n}</b></a>"#,
            on = if status == key { " on" } else { "" },
            qs = key.map(|k| format!("?status={k}")).unwrap_or_default(),
            label = esc(label)
        )
    };
    let rows: String = list
        .iter()
        .map(|a| {
            if a.status == "pending" {
                application_row(a)
            } else {
                affiliate_row(&s, a, &stats.get(&a.id).copied().unwrap_or_default())
            }
        })
        .collect();
    page_for_role(
        actor.role,
        "Affiliates",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}<div class="pr-chips rise" style="--i:2">{all}{segs}</div>
<p class="muted dr-lead">{count}</p><div class="rise" style="--i:3">{body}</div>"#,
            head = crate::tools::tool_head_back("affiliates", BASE, None, &format!(r#"<a class="btn" href="{PEOPLE}new/">{} New affiliate</a>"#, svg("add"))),
            tabs = tabs_for(&state, "people", &actor).await,
            banner = flash_banner(&q),
            all = seg(None, "All"),
            segs = rules::STATUSES.iter().map(|(k, l)| seg(Some(k), if *k == "pending" { "To review" } else { l })).collect::<String>(),
            count = esc(&countable(list.len() as i64, "affiliate")),
            body = if list.is_empty() {
                format!(r#"<div class="card padded"><p class="muted" style="margin:0 0 12px">Nobody here yet. Members apply from the portal, or add somebody yourself.</p><a class="btn" href="{PEOPLE}new/">{} New affiliate</a></div>"#, svg("add"))
            } else {
                format!(r#"<div class="card rows">{rows}</div>"#)
            },
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn person_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    editor(&state, &actor, None, &q).await
}

pub(crate) async fn person_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !vuuut_core::ids::is_objectid(&id) {
        return not_found_page_for(actor.role, &actor.user, "That affiliate could not be found.");
    }
    let Some(a) = repo::find(&state.db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That affiliate could not be found.");
    };
    editor(&state, &actor, Some(a), &q).await
}

async fn editor(state: &AppState, actor: &Actor, a: Option<repo::Affiliate>, q: &HashMap<String, String>) -> Response {
    let s = aff_settings(state);
    let get = |f: fn(&repo::Affiliate) -> &str| a.as_ref().map(f).unwrap_or("").to_string();
    let field = |name: &str, label: &str, value: &str, kind: &str, extra: &str| {
        format!(
            r#"<label class="field"><input type="{kind}" name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
            v = esc(value),
            l = esc(label)
        )
    };
    let action = match &a {
        Some(a) => format!("{PEOPLE}{}/", esc(&a.id)),
        None => format!("{PEOPLE}new/"),
    };
    let own = a.as_ref().and_then(|a| a.own_rate());
    let rate_type = own.map(|r| r.kind.key()).unwrap_or("default");
    let rate_opts: String = [
        ("default", format!("The programme's rate ({})", s.rate.label(&s.currency))),
        ("percentage", "A percentage of each sale".into()),
        ("flat", "A flat amount per sale".into()),
    ]
    .iter()
    .map(|(k, l)| {
        format!(
            r#"<option value="{k}"{sel}>{l}</option>"#,
            sel = if *k == rate_type { " selected" } else { "" },
            l = esc(l)
        )
    })
    .collect();
    let status_now = a.as_ref().map(|a| a.status.as_str()).unwrap_or("active");
    let status_opts: String = rules::STATUSES
        .iter()
        .map(|(k, l)| {
            format!(r#"<option value="{k}"{s}>{l}</option>"#, s = if *k == status_now { " selected" } else { "" })
        })
        .collect();

    let side = match &a {
        Some(af) => {
            let st = repo::stats(&state.db, Some(&af.id), None).await;
            let site = state.site_url().trim_end_matches('/').to_string();
            let link = format!("{site}/?{}={}", s.param, af.code);
            let (refs, total) = repo::referrals(&state.db, &repo::ReferralQuery { affiliate_id: Some(&af.id), limit: 8, ..Default::default() }).await;
            let payouts = repo::payouts(&state.db, Some(&af.id), 5).await;
            let since = vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(30)));
            format!(
                r#"<div class="card padded af-link"><div class="ec-sublabel">Their link</div><code>{link}</code>
<p class="muted ec-hint">Any page of the site with <code>?{param}={code}</code> on the end.</p></div>
<div class="af-mini"><div><b>{v}</b><span class="muted">visits</span></div><div><b>{r}</b><span class="muted">referrals</span></div><div><b>{conv}</b><span class="muted">conversion</span></div></div>
<div class="af-mini"><div><b>{pend}</b><span class="muted">pending</span></div><div><b>{unpaid}</b><span class="muted">unpaid</span></div><div><b>{paid}</b><span class="muted">paid</span></div></div>
<div class="card padded lm-chart-card"><span class="muted">Visits, 30 days</span>{chart}</div>
<div class="section">Referrals</div>{refs}{more}
<div class="section">Payouts</div>{payouts}"#,
                link = esc(&link),
                param = esc(&s.param),
                code = esc(&af.code),
                v = st.visits,
                r = st.referrals,
                conv = st.conversion().map(|c| format!("{c}%")).unwrap_or_else(|| "—".into()),
                pend = esc(&money(st.pending_cents, &s)),
                unpaid = esc(&money(st.unpaid_cents, &s)),
                paid = esc(&money(st.paid_cents, &s)),
                chart = bars(&repo::visits_per_day(&state.db, Some(&af.id), &since).await, "Visits"),
                refs = if refs.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">None yet.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{}</div>"#, refs.iter().map(|r| referral_row(&s, r, false)).collect::<String>()) },
                more = if total > 8 { format!(r#"<p class="muted"><a href="{REFERRALS}?affiliate={}">All {total}</a></p>"#, esc(&af.id)) } else { String::new() },
                payouts = if payouts.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">Nothing paid yet.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{}</div>"#, payouts.iter().map(|p| payout_row(&s, p)).collect::<String>()) },
            )
        }
        None => r#"<div class="card padded"><p class="muted" style="margin:0">Adding somebody by email makes them a member of the site (if they are not already), which is how they sign in to the affiliate portal. Active affiliates are emailed their link.</p></div>"#.to_string(),
    };
    let heading = a.as_ref().map(|a| a.name.clone()).unwrap_or_else(|| "New affiliate".into());
    let body = format!(
        r#"{head}{banner}
<div class="dr-split">
<form class="card padded rise" style="--i:2" method="post" action="{action}" id="af-person">
<div class="ec-grid2">{name}{email}</div>
<div class="ec-grid2">{code}<label class="field fixed"><select name="status">{status_opts}</select><span>Status</span>{caret}</label></div>
<div class="ec-grid2"><label class="field fixed"><select name="rate_type">{rate_opts}</select><span>Commission</span>{caret}</label>{rate}</div>
<div class="ec-grid2">{pay}{web}</div>
<label class="field"><textarea name="promotion" rows="3" maxlength="2000" placeholder=" ">{promo}</textarea><span>How they promote the site</span></label>
<label class="field"><textarea name="notes" rows="3" maxlength="4000" placeholder=" ">{notes}</textarea><span>Private notes — only staff see them</span></label>
<div class="pr-form-actions">{delete}<button class="btn" type="submit">{check} {save}</button></div>
</form>
<div class="rise" style="--i:3">{side}</div></div>{del_form}"#,
        head = crate::tools::tool_head_back("affiliates", PEOPLE, None, ""),
        banner = flash_banner(q),
        name = field("name", "Name", &get(|a| &a.name), "text", r#" required maxlength="120""#),
        email = field("email", "Email — they sign in with it", &get(|a| &a.email), "email", r#" required maxlength="191""#),
        code = field("code", "Referral code (blank: from the name)", &get(|a| &a.code), "text", r#" maxlength="40" pattern="[A-Za-z0-9\-]*""#),
        caret = SELECT_CARET,
        rate = field("rate", "Rate — 15 for 15%, or an amount", &own.map(|r| r.input()).unwrap_or_default(), "text", r#" inputmode="decimal""#),
        pay = field("payment_email", "Payment email (PayPal / bank)", &get(|a| &a.payment_email), "email", r#" maxlength="191""#),
        web = field("website", "Website", &get(|a| &a.website), "url", r#" maxlength="500" placeholder="https://""#),
        promo = esc(&get(|a| &a.promotion)),
        notes = esc(&get(|a| &a.notes)),
        delete = if a.is_some() { format!(r#"<button class="btn text danger" type="submit" form="af-person-delete">{} Delete</button>"#, svg("delete")) } else { String::new() },
        check = svg("check"),
        save = if a.is_some() { "Save" } else { "Add affiliate" },
        del_form = a.as_ref().map(|a| format!(r#"<form method="post" action="{PEOPLE}{id}/delete/" id="af-person-delete" data-confirm="Delete {n}|Their visits and unpaid referrals go too. Payouts already sent stay on record. Their member account is not touched."></form>"#, id = esc(&a.id), n = esc(&a.name))).unwrap_or_default(),
    );
    page_for_role(actor.role, &heading, "tools", Some(&actor.user), &body, true).into_response()
}

pub(crate) async fn person_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{PEOPLE}new/");
    let input = match rules::AffiliateInput::from_form(&form) {
        Ok(i) => i,
        Err(m) => return flash_to(&back, "error", &m),
    };
    let Some((member_id, _)) =
        vuuut_api::members::ensure_member_for_purchase(&state, &input.email, Some(&input.name)).await
    else {
        return flash_to(&back, "error", "A member account could not be made for that address.");
    };
    if repo::by_member(&state.db, &member_id).await.is_some() {
        return flash_to(&back, "error", "That person is already an affiliate.");
    }
    match repo::insert(&state.db, &member_id, &input).await {
        Ok(id) => {
            if input.status == "active" {
                vuuut_api::affiliates::welcome(&state, &aff_settings(&state), &id).await;
            }
            flash_to(&format!("{PEOPLE}{id}/"), "ok", "Affiliate added.")
        }
        Err(e) => {
            tracing::error!("affiliates: adding failed: {}", e.message());
            flash_to(&back, "error", "The affiliate could not be saved.")
        }
    }
}

pub(crate) async fn person_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(PEOPLE, "error", "That affiliate could not be found.");
    }
    let Some(old) = repo::find(&state.db, &id).await else {
        return flash_to(PEOPLE, "error", "That affiliate could not be found.");
    };
    let back = format!("{PEOPLE}{id}/");
    let input = match rules::AffiliateInput::from_form(&form) {
        Ok(i) => i,
        Err(m) => return flash_to(&back, "error", &m),
    };
    match repo::update(&state.db, &id, &input).await {
        Ok(()) => {
            if old.status != "active" && input.status == "active" {
                vuuut_api::affiliates::welcome(&state, &aff_settings(&state), &id).await;
            }
            flash_to(&back, "ok", "Saved.")
        }
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct StatusForm {
    status: String,
}

/// Approve or reject from a list.
pub(crate) async fn person_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<StatusForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(PEOPLE, "error", "That affiliate could not be found.");
    }
    let Some(old) = repo::find(&state.db, &id).await else {
        return flash_to(PEOPLE, "error", "That affiliate could not be found.");
    };
    let status = rules::status(&f.status);
    if repo::set_status(&state.db, &id, status).await.is_err() {
        return flash_to(PEOPLE, "error", "That could not be changed.");
    }
    if old.status != "active" && status == "active" {
        vuuut_api::affiliates::welcome(&state, &aff_settings(&state), &id).await;
    }
    flash_to(
        PEOPLE,
        "ok",
        &format!(
            "{} is now {}.",
            old.name,
            rules::STATUSES.iter().find(|x| x.0 == status).map(|x| x.1.to_lowercase()).unwrap_or_default()
        ),
    )
}

pub(crate) async fn person_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(PEOPLE, "error", "That affiliate could not be found.");
    }
    match repo::delete(&state.db, &id).await {
        Ok(()) => flash_to(PEOPLE, "ok", "Affiliate deleted."),
        Err(_) => flash_to(PEOPLE, "error", "That could not be deleted."),
    }
}
