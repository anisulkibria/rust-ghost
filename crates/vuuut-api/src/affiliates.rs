//! Affiliate Marketing: everything that happens around a
//! referral — recording a visit, crediting a sale, a signup or a recurring
//! payment, joining the programme, and the emails each sends.
//!
//! The hooks are deliberately small and called from the places that already
//! own the event:
//!
//! * `vuuut_front::affiliates::track` (site middleware) records a visit
//!   when a page is opened with `?ref=code`, sets the cookie, serves cloaked
//!   links, and credits a **signup** the first time a brand-new member
//!   arrives with the cookie.
//! * The store's checkout calls [`attach_order`] when an order is placed, and
//!   `ecom::on_paid` calls [`on_order_paid`] when it is paid — a **sale**.
//! * `members::events::record_payment_once` calls [`on_member_payment`] — a
//!   **subscription** commission, when the programme pays recurring
//!   commission and the member was referred.
//!
//! Each referral is unique per (kind, reference), so a webhook replayed or a
//! page reloaded never pays twice. Affiliates are never paid for their own
//! purchases or their own signup. Nothing here runs while the programme is
//! switched off.

use crate::AppState;
use vuuut_core::affiliates::{self as rules, Settings, Tracking};
use vuuut_db::repos::affiliates as repo;

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn site_url(state: &AppState) -> String {
    state.site_url().trim_end_matches('/').to_string()
}

/// A public portal address, absolute.
pub fn portal_url(state: &AppState, s: &Settings, internal: &str) -> String {
    vuuut_core::url::absolute(&site_url(state), &vuuut_core::url::base(&s.paths.public_path(internal)))
}

/// The salt visitor addresses are hashed with: this site's own secret.
pub fn salt(state: &AppState) -> String {
    state.settings.get_str("db_hash").unwrap_or_else(|| "vuuut-affiliates".into())
}

fn send(state: &AppState, to: &str, subject: String, html: String, text: String) {
    if to.is_empty() {
        return;
    }
    let title = state.settings.get_str("title").unwrap_or_default();
    let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &title, &state.site_url());
    let to = to.to_string();
    tokio::spawn(async move {
        let msg = vuuut_mail::Message { to: to.clone(), subject, html, text };
        if let Err(e) = vuuut_mail::send(&cfg, &msg).await {
            tracing::warn!("affiliates: mail to {to} failed: {}", e.message());
        }
    });
}

fn layout(site: &str, lead: &str, rows: &[(&str, String)], button: Option<(&str, &str)>) -> String {
    let table: String = rows
        .iter()
        .map(|(k, v)| format!(r#"<tr><td style="padding:9px 0;color:#6b6f76;width:130px;border-top:1px solid #eceef1">{k}</td><td style="padding:9px 0;border-top:1px solid #eceef1">{}</td></tr>"#, esc(v)))
        .collect();
    let button = button
        .map(|(l, h)| format!(r#"<p style="margin:0"><a href="{}" style="display:inline-block;background:#15803d;color:#fff;text-decoration:none;padding:12px 22px;border-radius:999px;font-weight:600">{}</a></p>"#, esc(h), esc(l)))
        .unwrap_or_default();
    format!(
        r#"<!doctype html><html><body style="margin:0;background:#f2f4f3;font-family:-apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif;color:#15181d">
<div style="max-width:560px;margin:28px auto;background:#fff;border-radius:16px;padding:30px;border:1px solid #e3e6e4">
<p style="margin:0 0 6px;font-weight:700;font-size:17px">{}</p><p style="margin:0 0 18px;color:#4b5058">{}</p>{}{button}</div></body></html>"#,
        esc(site),
        esc(lead),
        if table.is_empty() {
            String::new()
        } else {
            format!(
                r#"<table style="width:100%;border-collapse:collapse;margin:0 0 18px;font-size:15px">{table}</table>"#
            )
        },
    )
}

fn staff_address(state: &AppState, s: &Settings) -> String {
    if !s.notify_email.is_empty() {
        return s.notify_email.clone();
    }
    state.settings.get_str("members_support_address").filter(|e| vuuut_core::directory::is_email(e)).unwrap_or_default()
}

// ---------------------------------------------------------------------------
// visits
// ---------------------------------------------------------------------------

/// What a page view with `?ref=code` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Visit {
    /// Recorded (or recognised as the same visit); set this cookie.
    Track(Tracking),
    /// Unknown code, an inactive affiliate, a bot, the affiliate themself,
    /// or first-click credit already held by somebody else.
    Ignore,
}

/// Record a visit through an affiliate's link.
#[allow(clippy::too_many_arguments)]
pub async fn record_visit(
    state: &AppState,
    s: &Settings,
    code: &str,
    url: &str,
    referrer: &str,
    campaign: &str,
    ip: &str,
    user_agent: &str,
    existing: Option<&Tracking>,
    member_id: Option<&str>,
) -> Visit {
    if !s.enabled || rules::is_bot(user_agent) {
        return Visit::Ignore;
    }
    let Some(code) = rules::code(code) else { return Visit::Ignore };
    let Some(a) = repo::by_code(&state.db, &code).await.filter(|a| a.is_active()) else { return Visit::Ignore };
    if member_id.is_some_and(|m| m == a.member_id) {
        return Visit::Ignore;
    }
    if let Some(t) = existing {
        if t.affiliate_id == a.id {
            return Visit::Track(t.clone());
        }
        // First-click credit: whoever sent them first keeps them.
        if s.credit == rules::Credit::First
            && repo::find(&state.db, &t.affiliate_id).await.is_some_and(|x| x.is_active())
        {
            return Visit::Ignore;
        }
    }
    let hash = rules::ip_hash(ip, &salt(state));
    let visit_id = match repo::recent_visit(&state.db, &a.id, &hash, 30).await {
        Some(v) => v,
        None => match repo::insert_visit(
            &state.db,
            &a.id,
            &vuuut_core::directory::clean(url, 500),
            &vuuut_core::directory::clean(referrer, 500),
            &vuuut_core::directory::clean(campaign, 100),
            &hash,
        )
        .await
        {
            Ok(v) => v,
            Err(_) => return Visit::Ignore,
        },
    };
    Visit::Track(Tracking { affiliate_id: a.id, visit_id })
}

/// The cookie header that remembers a visit for the programme's N days.
pub fn cookie(s: &Settings, t: &Tracking) -> String {
    format!("{}={}; Path=/; Max-Age={}; SameSite=Lax; HttpOnly", rules::COOKIE, t.encode(), s.cookie_days * 86_400)
}

/// The visit a request carries, if it names an active affiliate.
pub async fn current(state: &AppState, headers: &axum::http::HeaderMap) -> Option<(repo::Affiliate, Tracking)> {
    let raw = headers.get(axum::http::header::COOKIE).and_then(|v| v.to_str().ok())?;
    let t = Tracking::from_cookie_header(raw)?;
    let a = repo::find(&state.db, &t.affiliate_id).await.filter(|a| a.is_active())?;
    Some((a, t))
}

// ---------------------------------------------------------------------------
// conversions
// ---------------------------------------------------------------------------

fn initial_status(s: &Settings) -> &'static str {
    if s.auto_approve_referrals {
        "unpaid"
    } else {
        "pending"
    }
}

/// The store has placed an order: remember who referred it.
pub async fn attach_order(state: &AppState, headers: &axum::http::HeaderMap, order_id: &str, buyer_email: &str) {
    let s = settings(state);
    if !s.enabled {
        return;
    }
    let Some((a, t)) = current(state, headers).await else { return };
    // An affiliate's own order is not a referral.
    if a.email.eq_ignore_ascii_case(buyer_email.trim()) {
        return;
    }
    let _ = repo::attach_order(&state.db, order_id, &a.id, Some(&t.visit_id)).await;
}

/// The order is paid: credit the affiliate who referred it. Commission is on
/// what the customer paid for the goods — after discounts, before shipping
/// and tax.
pub async fn on_order_paid(state: &AppState, order: &vuuut_db::repos::ecom::Order) {
    let s = settings(state);
    if !s.enabled || order.financial_status != "paid" {
        return;
    }
    let Some((aid, visit)) = repo::order_affiliate(&state.db, &order.id).await else { return };
    let Some(a) = repo::find(&state.db, &aid).await.filter(|a| a.is_active()) else { return };
    if a.email.eq_ignore_ascii_case(order.email.trim()) {
        return;
    }
    let base = (order.subtotal_cents - order.discount_cents).max(0);
    let commission = rules::commission(base, a.rate(&s));
    let description = format!("Order #{} — {}", order.number, rules::amount(base, &order.currency));
    let r = repo::insert_referral(
        &state.db,
        &repo::NewReferral {
            affiliate_id: &a.id,
            visit_id: visit.as_deref(),
            kind: "sale",
            reference: &order.id,
            description: &description,
            amount_cents: base,
            commission_cents: commission,
            currency: &order.currency,
            status: initial_status(&s),
        },
    )
    .await;
    if let Ok(Some(_)) = r {
        notify_referral(state, &s, &a, "sale", &description, commission, &order.currency).await;
    }
}

/// A refunded order is not owed — unless it was already paid out.
pub async fn on_order_refunded(state: &AppState, order_id: &str) {
    let _ = repo::reject_reference(&state.db, "sale", order_id).await;
}

/// A brand-new member arrived carrying an affiliate's cookie.
pub async fn on_new_member(state: &AppState, member_id: &str, member_email: &str, t: &Tracking) {
    let s = settings(state);
    if !s.enabled {
        return;
    }
    let Some(a) = repo::find(&state.db, &t.affiliate_id).await.filter(|a| a.is_active()) else { return };
    if a.member_id == member_id || a.email.eq_ignore_ascii_case(member_email) {
        return;
    }
    let description = "New member signup".to_string();
    let currency = s.currency.clone();
    let r = repo::insert_referral(
        &state.db,
        &repo::NewReferral {
            affiliate_id: &a.id,
            visit_id: Some(&t.visit_id),
            kind: "signup",
            reference: member_id,
            description: &description,
            amount_cents: 0,
            commission_cents: s.signup_cents,
            currency: &currency,
            // A signup that pays nothing is a record, not a debt.
            status: if s.signup_cents == 0 { "unpaid" } else { initial_status(&s) },
        },
    )
    .await;
    if let (Ok(Some(_)), true) = (r, s.signup_cents > 0) {
        notify_referral(state, &s, &a, "signup", &description, s.signup_cents, &currency).await;
    }
}

/// A member paid (a subscription, usually). With recurring commission on,
/// the affiliate who referred them earns their rate on it.
pub async fn on_member_payment(
    state: &AppState,
    member_id: &str,
    amount_cents: i64,
    currency: Option<&str>,
    provider_id: &str,
) {
    let s = settings(state);
    if !s.enabled || !s.recurring || amount_cents <= 0 || provider_id.is_empty() {
        return;
    }
    let Some((aid, visit)) = repo::referrer_of_member(&state.db, member_id).await else { return };
    let Some(a) = repo::find(&state.db, &aid).await.filter(|a| a.is_active()) else { return };
    let currency = currency.map(|c| c.to_uppercase()).unwrap_or_else(|| s.currency.clone());
    let commission = rules::commission(amount_cents, a.rate(&s));
    let description = format!("Member payment — {}", rules::amount(amount_cents, &currency));
    if let Ok(Some(_)) = repo::insert_referral(
        &state.db,
        &repo::NewReferral {
            affiliate_id: &a.id,
            visit_id: visit.as_deref(),
            kind: "subscription",
            reference: provider_id,
            description: &description,
            amount_cents,
            commission_cents: commission,
            currency: &currency,
            status: initial_status(&s),
        },
    )
    .await
    {
        notify_referral(state, &s, &a, "subscription", &description, commission, &currency).await;
    }
}

async fn notify_referral(
    state: &AppState,
    s: &Settings,
    a: &repo::Affiliate,
    kind: &str,
    what: &str,
    commission: i64,
    currency: &str,
) {
    let site = state.settings.get_str("title").unwrap_or_default();
    let portal = portal_url(state, s, "/affiliates/");
    let rows = vec![
        ("For", what.to_string()),
        ("Commission", rules::amount(commission, currency)),
        ("Status", if s.auto_approve_referrals { "Approved".into() } else { "Waiting for approval".into() }),
    ];
    let lead = format!(
        "Nice work, {} — you've earned a new {} referral.",
        a.name.split_whitespace().next().unwrap_or(&a.name),
        rules::kind_label(kind).to_lowercase()
    );
    send(
        state,
        &a.email,
        format!("New referral: {}", rules::amount(commission, currency)),
        layout(&site, &lead, &rows, Some(("Open your dashboard", &portal))),
        format!("{lead}\n\n{what}\nCommission: {}\n\n{portal}\n", rules::amount(commission, currency)),
    );
    let staff = staff_address(state, s);
    if !staff.is_empty() && !s.auto_approve_referrals {
        let admin = format!("{}/vuuut/affiliates/referrals/?status=pending", site_url(state));
        send(
            state,
            &staff,
            format!("Referral to review: {} for {}", rules::amount(commission, currency), a.name),
            layout(
                &site,
                &format!("{} earned a referral that needs approval.", a.name),
                &rows,
                Some(("Review referrals", &admin)),
            ),
            format!("{}\n{what}\n{admin}\n", a.name),
        );
    }
}

// ---------------------------------------------------------------------------
// joining
// ---------------------------------------------------------------------------

/// A member applies to join. Returns the new affiliate's status.
pub async fn apply(
    state: &AppState,
    s: &Settings,
    member: &crate::members::Member,
    input: &rules::ApplicationInput,
) -> vuuut_core::Result<String> {
    let name = member
        .name
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| member.email.split('@').next().unwrap_or("Partner").to_string());
    let status = if s.auto_approve { "active" } else { "pending" };
    let wanted = input.code.clone().unwrap_or_else(|| rules::code(&name).unwrap_or_else(|| "partner".into()));
    let a = rules::AffiliateInput {
        name: vuuut_core::directory::clean(&name, 120),
        email: member.email.to_lowercase(),
        code: wanted,
        status: status.into(),
        rate: None,
        payment_email: if input.payment_email.is_empty() { member.email.clone() } else { input.payment_email.clone() },
        website: input.website.clone(),
        promotion: input.promotion.clone(),
        notes: String::new(),
    };
    let id = repo::insert(&state.db, &member.id, &a).await?;
    let site = state.settings.get_str("title").unwrap_or_default();
    let staff = staff_address(state, s);
    let admin = format!("{}/vuuut/affiliates/list/{id}/", site_url(state));
    let rows = vec![
        ("Name", a.name.clone()),
        ("Email", a.email.clone()),
        ("Website", a.website.clone()),
        ("How they'll promote", a.promotion.clone()),
    ];
    send(
        state,
        &staff,
        format!("New affiliate {}: {}", if status == "active" { "joined" } else { "application" }, a.name),
        layout(
            &site,
            if status == "active" {
                "Somebody joined your affiliate programme."
            } else {
                "Somebody applied to your affiliate programme."
            },
            &rows,
            Some(("Open in the admin", &admin)),
        ),
        format!("{}\n{admin}\n", a.name),
    );
    if status == "active" {
        welcome(state, s, &id).await;
    }
    Ok(status.into())
}

/// The "you're in" email, with their link.
pub async fn welcome(state: &AppState, s: &Settings, affiliate_id: &str) {
    let Some(a) = repo::find(&state.db, affiliate_id).await else { return };
    let site = state.settings.get_str("title").unwrap_or_default();
    let link = format!("{}/?{}={}", site_url(state), s.param, a.code);
    let portal = portal_url(state, s, "/affiliates/");
    let rows = vec![
        ("Your link", link.clone()),
        ("Commission", a.rate(s).label(&s.currency)),
        ("Cookie", format!("{} days", s.cookie_days)),
    ];
    send(
        state,
        &a.email,
        format!("You're in: {} affiliate programme", site),
        layout(&site, "Welcome to the affiliate programme. Share your link — any page of the site works with your code on the end.", &rows, Some(("Open your dashboard", &portal))),
        format!("Welcome to the affiliate programme.\n\nYour link: {link}\nDashboard: {portal}\n"),
    );
}
