//! The affiliate side of the site: tracking, cloaked links and the portal.
//!
//! * [`track`] is site middleware. It serves cloaked links (`/go/slug` →
//!   the destination, counted), records a visit when any page is opened
//!   with `?ref=code` and remembers it in a first-party cookie, and credits
//!   a signup the first time a brand-new member arrives with that cookie.
//! * `/affiliates/` (or wherever Settings moves it) is the portal: for a
//!   visitor, what the programme pays and how to join; for a member, the
//!   application; for an affiliate, their dashboard — their link and a link
//!   builder, visits, referrals and earnings, payouts, creatives to use, and
//!   where to be paid. Rendered inside the theme with its own markup
//!   (`va-`).
//!
//! Writes come from this site (`same_origin`) and from a signed-in member.
//! Nothing a visitor typed reaches a link unchecked: codes and slugs are
//! reduced by `vuuut_core::affiliates`, and the link builder only builds
//! links to this site. Portal pages are personal and never page-cached;
//! cloaked-link redirects are `no-store` so every click is counted.

use crate::routes::render_virtual_page_as;
use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use chrono::Utc;
use std::collections::HashMap;
use vuuut_api::AppState;
use vuuut_core::affiliates::{self as rules, Settings};
use vuuut_db::repos::affiliates as repo;

const BASE: &str = "/affiliates/";
static CSS: &str = include_str!("../assets/affiliates.css");
static JS: &str = include_str!("../assets/affiliates.js");

fn version(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:x}")
}
fn css_version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| version(CSS));
    &V
}
fn js_version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| version(JS));
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/affiliates/", get(portal))
        .route("/affiliates", get(|| async { Redirect::permanent(&link(BASE)) }))
        .route(
            "/affiliates/assets/{v}/affiliates.css",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(CSS, "../assets/affiliates.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/affiliates/assets/{v}/affiliates.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
                    ],
                    vuuut_core::dev_asset!(JS, "../assets/affiliates.js"),
                )
                    .into_response()
            }),
        )
        .route("/affiliates/apply/", post(apply))
        .route("/affiliates/settings/", post(save_settings))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

tokio::task_local! {
    static PATHS: rules::Paths;
}

fn public(path: &str) -> String {
    PATHS.try_with(|p| p.public_path(path)).unwrap_or_else(|_| path.into())
}

fn link(path: &str) -> String {
    vuuut_core::url::base(&public(path))
}

fn back_to(path: &str, kind: &str, msg: &str) -> Response {
    let j = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{}{j}{kind}={}", link(path), vuuut_core::social_media::encode(msg))).into_response()
}

// ---------------------------------------------------------------------------
// the middleware
// ---------------------------------------------------------------------------

/// Cloaked links, visit tracking, signup credit, and the portal's address.
pub(crate) async fn track(
    State(state): State<AppState>,
    vuuut_api::brute::ClientAddr(peer): vuuut_api::brute::ClientAddr,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let s = vuuut_api::affiliates::settings(&state);
    let path = vuuut_core::url::decode_path(req.uri().path());
    let query = req.uri().query().map(str::to_string);

    // 1. A cloaked link: /go/slug or /go/slug/.
    if s.links && matches!(*req.method(), Method::GET | Method::HEAD) {
        let prefix = format!("/{}/", s.link_prefix);
        if let Some(slug) =
            path.strip_prefix(&prefix).map(|t| t.trim_end_matches('/')).filter(|t| !t.is_empty() && !t.contains('/'))
        {
            if let Some(l) = repo::link_by_slug(&state.db, &slug.to_lowercase()).await.filter(|l| l.is_active()) {
                let ua = req.headers().get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
                if !rules::is_bot(ua) && *req.method() == Method::GET {
                    repo::record_click(&state.db, &l.id).await;
                }
                let to = rules::destination(&l.target_url, l.forward_params != 0, query.as_deref());
                let status = match l.redirect {
                    301 => StatusCode::MOVED_PERMANENTLY,
                    302 => StatusCode::FOUND,
                    _ => StatusCode::TEMPORARY_REDIRECT,
                };
                let mut r = status.into_response();
                if let Ok(v) = HeaderValue::from_str(&to) {
                    r.headers_mut().insert(header::LOCATION, v);
                }
                r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                r.headers_mut().insert(
                    header::HeaderName::from_static("x-robots-tag"),
                    HeaderValue::from_static("noindex, nofollow"),
                );
                r.headers_mut().insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer-when-downgrade"));
                return r;
            }
        }
    }

    // The portal's own address.
    let paths = s.paths.clone();
    if paths != rules::Paths::default() {
        let q = query.as_ref().map(|q| format!("?{q}")).unwrap_or_default();
        if let Some(internal) = paths.internal_path(&path) {
            if let Ok(uri) = format!("{internal}{q}").parse::<axum::http::Uri>() {
                *req.uri_mut() = uri;
            }
        } else if (path == "/affiliates" || path.starts_with(BASE)) && req.method() == Method::GET {
            return Redirect::permanent(&format!("{}{q}", vuuut_core::url::base(&paths.public_path(&path))))
                .into_response();
        }
    }

    if !s.enabled
        || path.starts_with("/vuuut")
        || path.starts_with("/members/api")
        || path.contains("/assets/")
        || path.starts_with("/content/")
    {
        return PATHS.scope(paths, next.run(req)).await;
    }

    // 2. A visit through an affiliate's link.
    let mut set_cookie: Option<String> = None;
    let headers = req.headers().clone();
    let code = query.as_deref().and_then(|q| {
        form_urlencoded::parse(q.as_bytes()).find(|(k, _)| k == s.param.as_str()).map(|(_, v)| v.into_owned())
    });
    if let (Some(code), true) = (code, *req.method() == Method::GET) {
        let existing =
            headers.get(header::COOKIE).and_then(|v| v.to_str().ok()).and_then(rules::Tracking::from_cookie_header);
        let member = vuuut_api::members::current_member(&state, &headers).await;
        let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
        let referrer = headers.get(header::REFERER).and_then(|v| v.to_str().ok()).unwrap_or("");
        let campaign = query
            .as_deref()
            .and_then(|q| {
                form_urlencoded::parse(q.as_bytes())
                    .find(|(k, _)| k == "campaign" || k == "utm_campaign")
                    .map(|(_, v)| v.into_owned())
            })
            .unwrap_or_default();
        let ip = peer.map(|p| p.to_string()).unwrap_or_default();
        if let vuuut_api::affiliates::Visit::Track(t) = vuuut_api::affiliates::record_visit(
            &state,
            &s,
            &code,
            &path,
            referrer,
            &campaign,
            &ip,
            ua,
            existing.as_ref(),
            member.as_ref().map(|m| m.id.as_str()),
        )
        .await
        {
            set_cookie = Some(vuuut_api::affiliates::cookie(&s, &t));
        }
    } else if let Some(t) =
        headers.get(header::COOKIE).and_then(|v| v.to_str().ok()).and_then(rules::Tracking::from_cookie_header)
    {
        // 3. A new member arriving with the cookie: credit the signup once.
        if *req.method() == Method::GET {
            if let Some(m) = vuuut_api::members::current_member(&state, &headers).await {
                let fresh = vuuut_core::dates::from_api_string(&m.created_at)
                    .is_some_and(|c| Utc::now() - c < chrono::Duration::hours(6));
                if fresh && repo::referral_by_reference(&state.db, "signup", &m.id).await.is_none() {
                    vuuut_api::affiliates::on_new_member(&state, &m.id, &m.email, &t).await;
                }
            }
        }
    }
    let mut response = PATHS.scope(paths, next.run(req)).await;
    if let Some(c) = set_cookie.and_then(|c| HeaderValue::from_str(&c).ok()) {
        response.headers_mut().append(header::SET_COOKIE, c);
    }
    response
}

// ---------------------------------------------------------------------------
// the portal
// ---------------------------------------------------------------------------

fn assets() -> String {
    format!(
        r#"<link rel="stylesheet" href="{}"><script src="{}" defer></script>"#,
        link(&format!("/affiliates/assets/{}/affiliates.css", css_version())),
        link(&format!("/affiliates/assets/{}/affiliates.js", js_version())),
    )
}

async fn page(state: &AppState, headers: &HeaderMap, title: &str, html: String) -> Response {
    let mut r = render_virtual_page_as(
        state,
        headers,
        &public(BASE),
        title,
        "",
        format!(r#"{}<div class="va">{html}</div>"#, assets()),
        None,
        false,
        &[],
        serde_json::Map::new(),
        &["affiliates"],
    )
    .await;
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    r
}

fn flash(q: &HashMap<String, String>) -> String {
    q.get("ok")
        .map(|m| format!(r#"<p class="va-ok" role="status">{}</p>"#, esc(&m.chars().take(240).collect::<String>())))
        .or_else(|| {
            q.get("error").map(|m| {
                format!(r#"<p class="va-error" role="status">{}</p>"#, esc(&m.chars().take(240).collect::<String>()))
            })
        })
        .unwrap_or_default()
}

fn terms_block(s: &Settings) -> String {
    if s.terms.is_empty() {
        return String::new();
    }
    format!(
        r#"<details class="va-terms"><summary>Programme terms</summary><div class="va-prose">{}</div></details>"#,
        vuuut_core::directory::paragraphs(&s.terms)
    )
}

fn perks(s: &Settings) -> String {
    let mut items = vec![
        (
            "Commission",
            s.rate.label(&s.currency),
            if s.recurring {
                "on every sale and every payment a referred member makes".to_string()
            } else {
                "on every sale you refer".to_string()
            },
        ),
        ("Cookie", format!("{} days", s.cookie_days), "we remember who sent a visitor for this long".into()),
        (
            "Payouts",
            format!("From {}", rules::amount(s.min_payout_cents, &s.currency)),
            "paid once your approved earnings reach this".into(),
        ),
    ];
    if s.signup_cents > 0 {
        items.insert(
            1,
            ("Per signup", rules::amount(s.signup_cents, &s.currency), "for every new member you bring in".into()),
        );
    }
    format!(
        r#"<div class="va-perks">{}</div>"#,
        items.iter().map(|(k, v, d)| format!(r#"<div class="va-perk"><span class="va-perk-k">{}</span><b>{}</b><span class="va-muted">{}</span></div>"#, esc(k), esc(v), esc(d))).collect::<String>()
    )
}

async fn portal(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let s = vuuut_api::affiliates::settings(&state);
    if !s.enabled {
        return crate::render::error_page(&state, StatusCode::NOT_FOUND, &public(BASE), headers).await;
    }
    let member = vuuut_api::members::current_member(&state, &headers).await;
    let affiliate = match &member {
        Some(m) => repo::by_member(&state.db, &m.id).await,
        None => None,
    };
    let hero = |sub: &str| {
        format!(
            r#"<header class="va-hero"><span class="va-kicker">Partner with us</span><h1>{}</h1><p class="va-lede">{}</p></header>"#,
            esc(&s.title),
            esc(sub)
        )
    };
    let intro = if s.intro.is_empty() {
        "Earn a commission when the people you send here buy or join.".to_string()
    } else {
        s.intro.clone()
    };
    let html = match (&member, &affiliate) {
        (None, _) => format!(
            r##"{flash}{hero}{perks}<div class="va-card va-join"><div><h2>Join in a minute</h2><p class="va-muted">Create a free account (or sign in), then tell us how you'll promote us.</p></div>
<div class="va-row"><a class="va-btn" href="#/portal/signup" data-portal="signup">Create an account</a><a class="va-btn va-btn-ghost" href="#/portal/signin" data-portal="signin">Sign in</a></div></div>{terms}"##,
            flash = flash(&q),
            hero = hero(&intro),
            perks = perks(&s),
            terms = terms_block(&s),
        ),
        (Some(m), None) => format!(
            r#"{flash}{hero}{perks}<form class="va-card va-form" method="post" action="{a}"><h2>Apply to join</h2>
<p class="va-muted">Signed in as {email}.</p>
<label>Your website or channel <small>(optional)</small><input name="website" type="url" maxlength="500" placeholder="https://"></label>
<label>How will you promote us?<textarea name="promotion" rows="4" maxlength="2000" required placeholder="A blog, a newsletter, YouTube, a community you run…"></textarea></label>
<div class="va-grid2"><label>Email for payouts (PayPal or bank) <small>(optional)</small><input name="payment_email" type="email" maxlength="191" value="{email}"></label>
<label>Preferred code <small>(optional)</small><input name="code" maxlength="40" pattern="[A-Za-z0-9\-]*" placeholder="yourname"></label></div>
{terms}{agree}<button class="va-btn" type="submit">{btn}</button></form>"#,
            flash = flash(&q),
            hero = hero(&intro),
            perks = perks(&s),
            a = link("/affiliates/apply/"),
            email = esc(&m.email),
            terms = terms_block(&s),
            agree = if s.terms.is_empty() {
                String::new()
            } else {
                r#"<label class="va-check"><input type="checkbox" name="terms" value="1" required> I agree to the programme terms</label>"#.to_string()
            },
            btn = if s.auto_approve { "Join the programme" } else { "Send application" },
        ),
        (Some(_), Some(a)) if a.status == "pending" => format!(
            r#"{flash}{hero}<div class="va-card va-state"><span class="va-state-ic">⏳</span><h2>Thanks — your application is in</h2><p class="va-muted">We'll email you as soon as it has been reviewed.</p></div>"#,
            flash = flash(&q),
            hero = hero(&intro),
        ),
        (Some(_), Some(a)) if a.status != "active" => format!(
            r#"{flash}{hero}<div class="va-card va-state"><h2>Your affiliate account is not active</h2><p class="va-muted">If you think this is a mistake, reply to any email from us.</p></div>"#,
            flash = flash(&q),
            hero = hero(&intro),
        ),
        (Some(_), Some(a)) => dashboard(&state, &s, a, &q).await,
    };
    page(&state, &headers, &s.title, html).await
}

async fn dashboard(state: &AppState, s: &Settings, a: &repo::Affiliate, q: &HashMap<String, String>) -> String {
    let site = state.site_url().trim_end_matches('/').to_string();
    let my_link = format!("{site}/?{}={}", s.param, a.code);
    let all = repo::stats(&state.db, Some(&a.id), None).await;
    let since = vuuut_core::dates::to_db_string(&(Utc::now() - chrono::Duration::days(30)));
    let month = repo::stats(&state.db, Some(&a.id), Some(&since)).await;
    let rate = a.rate(s);

    // Thirty days of visits, with referrals marked.
    let visits: HashMap<String, i64> = repo::visits_per_day(&state.db, Some(&a.id), &since).await.into_iter().collect();
    let refs: HashMap<String, i64> =
        repo::referrals_per_day(&state.db, Some(&a.id), &since).await.into_iter().collect();
    let days: Vec<(String, i64, i64)> = (0..30)
        .rev()
        .map(|i| {
            let d = (Utc::now() - chrono::Duration::days(i)).format("%Y-%m-%d").to_string();
            let v = visits.get(&d).copied().unwrap_or(0);
            let r = refs.get(&d).copied().unwrap_or(0);
            (d, v, r)
        })
        .collect();
    let peak = days.iter().map(|d| d.1).max().unwrap_or(0).max(1);
    let chart: String = days
        .iter()
        .map(|(d, v, r)| {
            format!(
                r#"<span class="va-bar{c}" style="--h:{h}%" title="{d}: {v} visits, {r} referrals"></span>"#,
                c = if *r > 0 { " va-bar-hit" } else { "" },
                h = (v * 100 / peak).max(if *v > 0 { 6 } else { 3 })
            )
        })
        .collect();

    let (list, _) =
        repo::referrals(&state.db, &repo::ReferralQuery { affiliate_id: Some(&a.id), limit: 25, ..Default::default() })
            .await;
    let rows: String = list
        .iter()
        .map(|r| {
            format!(
                r#"<tr><td>{date}</td><td><span class="va-kind">{kind}</span> {desc}</td><td class="va-num">{amt}</td><td><span class="va-status va-status-{st}">{stl}</span></td></tr>"#,
                date = esc(r.created_at.get(..10).unwrap_or("")),
                kind = esc(rules::kind_label(&r.kind)),
                desc = esc(&r.description),
                amt = esc(&rules::amount(r.commission_cents, &r.currency)),
                st = esc(&r.status),
                stl = esc(rules::REFERRAL_STATUSES.iter().find(|x| x.0 == r.status).map(|x| x.1).unwrap_or("")),
            )
        })
        .collect();
    let payouts = repo::payouts(&state.db, Some(&a.id), 20).await;
    let payout_rows: String = payouts
        .iter()
        .map(|p| {
            format!(
                r#"<tr><td>{}</td><td>{} referrals · {}</td><td class="va-num">{}</td></tr>"#,
                esc(p.created_at.get(..10).unwrap_or("")),
                p.referrals,
                esc(&p.method),
                esc(&rules::amount(p.amount_cents, &p.currency))
            )
        })
        .collect();
    let creatives = repo::creatives(&state.db, true).await;
    let creative_cards: String = creatives
        .iter()
        .map(|c| {
            let target = rules::referral_url(if c.url.is_empty() { "/" } else { &c.url }, &site, &s.param, &a.code).unwrap_or_else(|| my_link.clone());
            let snippet = if c.kind == "image" {
                format!(r#"<a href="{t}"><img src="{i}" alt="{alt}"></a>"#, t = esc(&target), i = esc(&vuuut_core::url::absolute(&site, &c.image)), alt = esc(&c.name))
            } else {
                format!(r#"<a href="{t}">{x}</a>"#, t = esc(&target), x = esc(if c.text.is_empty() { &c.name } else { &c.text }))
            };
            format!(
                r#"<div class="va-creative">{preview}<b>{name}</b><textarea readonly rows="3" aria-label="HTML for {name}">{code}</textarea><button type="button" class="va-btn va-btn-sm va-btn-ghost" data-copy-prev>Copy HTML</button></div>"#,
                preview = if c.kind == "image" { format!(r#"<img src="{}" alt="" loading="lazy">"#, esc(&c.image)) } else { format!(r#"<p class="va-creative-text">{}</p>"#, esc(&c.text)) },
                name = esc(&c.name),
                code = esc(&snippet),
            )
        })
        .collect();
    let top = repo::top_pages(&state.db, Some(&a.id), 5).await;
    let conv = all.conversion().map(|c| format!("{c}%")).unwrap_or_else(|| "—".into());
    let tile = |label: &str, value: &str, detail: &str| {
        format!(
            r#"<div class="va-tile"><span class="va-muted">{}</span><b>{}</b><span class="va-muted va-small">{}</span></div>"#,
            esc(label),
            esc(value),
            esc(detail)
        )
    };
    format!(
        r#"{flash}<header class="va-dash-head"><div><span class="va-kicker">Affiliate dashboard</span><h1>Hi, {first}</h1><p class="va-muted">You earn {rate}{rec}. Visitors are credited to you for {days} days.</p></div></header>
<section class="va-card va-link-card"><h2>Your referral link</h2>
<div class="va-copy"><input readonly value="{my_link}" aria-label="Your referral link" data-copy-src><button type="button" class="va-btn" data-copy>Copy</button></div>
<p class="va-muted va-small">Add <code>?{param}={code}</code> to any page of the site — a post, a product, the store — and it counts.</p>
<form class="va-builder" data-builder data-site="{site}" data-param="{param}" data-code="{code}"><label>Link to a specific page<input name="url" placeholder="Paste a page address from this site"></label><output data-built></output></form></section>
<div class="va-tiles">{t1}{t2}{t3}{t4}{t5}</div>
<section class="va-card"><div class="va-chart-head"><h2>Last 30 days</h2><span class="va-muted va-small"><span class="va-key"></span> visits <span class="va-key va-key-hit"></span> days with referrals</span></div><div class="va-chart" role="img" aria-label="Visits per day">{chart}</div></section>
<div class="va-grid2 va-split">
<section class="va-card"><h2>Referrals</h2>{ref_table}</section>
<section class="va-card"><h2>Top landing pages</h2>{pages}<h2 style="margin-top:22px">Payouts</h2>{payout_table}</section></div>
{creatives}
<form class="va-card va-form" method="post" action="{settings}"><h2>Payment details</h2><label>Email for payouts (PayPal or bank)<input name="payment_email" type="email" maxlength="191" value="{pay}"></label><button class="va-btn va-btn-ghost" type="submit">Save</button></form>
{terms}"#,
        flash = flash(q),
        first = esc(a.name.split_whitespace().next().unwrap_or(&a.name)),
        rate = esc(&rate.label(&s.currency)),
        rec = if s.recurring { ", including on referred members' payments" } else { "" },
        days = s.cookie_days,
        my_link = esc(&my_link),
        param = esc(&s.param),
        code = esc(&a.code),
        site = esc(&site),
        t1 = tile("Visits", &all.visits.to_string(), &format!("{} in 30 days", month.visits)),
        t2 = tile("Referrals", &all.referrals.to_string(), &format!("{conv} of visits")),
        t3 = tile("Waiting for approval", &rules::amount(all.pending_cents, &s.currency), "pending"),
        t4 = tile(
            "Unpaid earnings",
            &rules::amount(all.unpaid_cents, &s.currency),
            &format!("paid out from {}", rules::amount(s.min_payout_cents, &s.currency))
        ),
        t5 = tile("Paid to you", &rules::amount(all.paid_cents, &s.currency), &format!("{} payouts", payouts.len())),
        ref_table = if rows.is_empty() {
            r#"<p class="va-muted">No referrals yet. Share your link — the first one shows up here.</p>"#.to_string()
        } else {
            format!(
                r#"<div class="va-table-wrap"><table class="va-table"><thead><tr><th>Date</th><th>For</th><th class="va-num">Commission</th><th>Status</th></tr></thead><tbody>{rows}</tbody></table></div>"#
            )
        },
        pages = if top.is_empty() {
            r#"<p class="va-muted">Nothing yet.</p>"#.to_string()
        } else {
            format!(
                r#"<ol class="va-pages">{}</ol>"#,
                top.iter().map(|(u, n)| format!("<li><span>{}</span><b>{n}</b></li>", esc(u))).collect::<String>()
            )
        },
        payout_table = if payout_rows.is_empty() {
            r#"<p class="va-muted">No payouts yet.</p>"#.to_string()
        } else {
            format!(r#"<table class="va-table"><tbody>{payout_rows}</tbody></table>"#)
        },
        creatives = if creative_cards.is_empty() {
            String::new()
        } else {
            format!(
                r#"<section class="va-card"><h2>Banners &amp; text links</h2><p class="va-muted va-small">Each already carries your code. Copy the HTML into your site.</p><div class="va-creatives">{creative_cards}</div></section>"#
            )
        },
        settings = link("/affiliates/settings/"),
        pay = esc(&a.payment_email),
        terms = terms_block(s),
    )
}

async fn apply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let s = vuuut_api::affiliates::settings(&state);
    if !s.enabled {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    let Some(member) = vuuut_api::members::current_member(&state, &headers).await else {
        return back_to(BASE, "error", "Please sign in first.");
    };
    if repo::by_member(&state.db, &member.id).await.is_some() {
        return back_to(BASE, "ok", "You've already applied.");
    }
    let input = match rules::ApplicationInput::from_form(|k| form.get(k).cloned(), !s.terms.is_empty()) {
        Ok(i) => i,
        Err(m) => return back_to(BASE, "error", &m),
    };
    match vuuut_api::affiliates::apply(&state, &s, &member, &input).await {
        Ok(st) if st == "active" => back_to(BASE, "ok", "Welcome aboard — here's your link."),
        Ok(_) => back_to(BASE, "ok", "Thanks — we'll review your application and email you."),
        Err(_) => back_to(BASE, "error", "Your application could not be saved. Please try again."),
    }
}

async fn save_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This did not come from the site.").into_response();
    }
    let Some(member) = vuuut_api::members::current_member(&state, &headers).await else {
        return back_to(BASE, "error", "Please sign in first.");
    };
    let Some(a) = repo::by_member(&state.db, &member.id).await.filter(|a| a.is_active()) else {
        return back_to(BASE, "error", "Your affiliate account is not active.");
    };
    let email = vuuut_core::directory::clean(form.get("payment_email").map(String::as_str).unwrap_or(""), 191);
    if !email.is_empty() && !vuuut_core::directory::is_email(&email) {
        return back_to(BASE, "error", "That email address does not look right.");
    }
    let _ = repo::set_payment_email(&state.db, &a.id, &email).await;
    back_to(BASE, "ok", "Saved.")
}
