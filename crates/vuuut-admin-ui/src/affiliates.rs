//! Tools → Affiliate Marketing: the admin screens.
//!
//! The rules are [`vuuut_core::affiliates`], the queries
//! [`vuuut_db::repos::affiliates`], the hooks and emails
//! `vuuut_api::affiliates`, and the portal, tracking and cloaked links
//! `vuuut_front::affiliates`. Here:
//!
//! * **Overview** — affiliates, visits, referrals and money over thirty
//!   days, who is owed, applications to review, the top affiliates.
//! * **Affiliates** (`affiliates/people.rs`) — everyone in the programme,
//!   applications to approve, and one affiliate's page: their link, rate,
//!   numbers, referrals and payouts.
//! * **Referrals** (`affiliates/referrals.rs`) — approve, reject, add one by
//!   hand. **Payouts** (`affiliates/payouts.rs`) — pay everyone owed in one
//!   go, export the batch for PayPal or the bank, undo one.
//! * **Visits**, **Creatives** (banners and text links for the portal),
//!   **Links** (`affiliates/links.rs`, Pretty Links: cloaked `/go/` links
//!   with click counts) and **Settings**.
//!
//! ## The security contract
//!
//! Editor and above for everything but Settings and the sample loader
//! (Administrator) — and paying out, which moves money, is Administrator
//! too. Every write is origin-checked. Affiliates' addresses and earnings
//! are personal data; exports defuse formulas. Cloaked-link destinations
//! must be absolute http(s), checked in `vuuut_core::affiliates`.

use super::*;
use vuuut_core::affiliates::{self as rules, Settings};
use vuuut_db::repos::affiliates as repo;

mod creatives;
mod links;
mod payouts;
mod people;
mod referrals;
mod sample;
mod settings;
pub(crate) use creatives::*;
pub(crate) use links::*;
pub(crate) use payouts::*;
pub(crate) use people::*;
pub(crate) use referrals::*;
pub(crate) use sample::sample_load;
pub use sample::{seed_sample_affiliates, Loaded};
pub(crate) use settings::*;

const BASE: &str = "/vuuut/affiliates/";
const PEOPLE: &str = "/vuuut/affiliates/list/";
const REFERRALS: &str = "/vuuut/affiliates/referrals/";
const PAYOUTS: &str = "/vuuut/affiliates/payouts/";
const LINKS: &str = "/vuuut/affiliates/links/";

async fn guard(state: &AppState, headers: &HeaderMap, role: Role, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, role).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let (path, anchor) = path.split_once('#').map(|(p, a)| (p, format!("#{a}"))).unwrap_or((path, String::new()));
    let joiner = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{path}{joiner}{encoded}{anchor}")).into_response()
}

pub(crate) fn aff_settings(state: &AppState) -> Settings {
    vuuut_api::affiliates::settings(state)
}

fn money(cents: i64, s: &Settings) -> String {
    rules::amount(cents, &s.currency)
}

fn date(d: &str) -> String {
    esc(d.get(..10).unwrap_or(d))
}

fn tabs(active: &str, admin: bool, pending_people: i64, pending_refs: i64) -> String {
    let tab = |key: &str, label: &str, href: &str, badge: i64| {
        format!(
            r#"<a class="seg{on}" href="{href}">{label}{b}<span style="width:8px"></span></a>"#,
            on = if key == active { " on" } else { "" },
            label = esc(label),
            b = if badge > 0 { format!(r#" <span class="lm-badge">{badge}</span>"#) } else { String::new() },
        )
    };
    format!(
        r#"<div class="seg-bar rise" style="--i:1">{}{}{}{}{}{}{}{}</div>"#,
        tab("overview", "Overview", BASE, 0),
        tab("people", "Affiliates", PEOPLE, pending_people),
        tab("referrals", "Referrals", REFERRALS, pending_refs),
        tab("payouts", "Payouts", PAYOUTS, 0),
        tab("visits", "Visits", "/vuuut/affiliates/visits/", 0),
        tab("creatives", "Creatives", "/vuuut/affiliates/creatives/", 0),
        tab("links", "Links", LINKS, 0),
        if admin { tab("settings", "Settings", "/vuuut/affiliates/settings/", 0) } else { String::new() },
    )
}

async fn tabs_for(state: &AppState, active: &str, actor: &Actor) -> String {
    let p = repo::counts(&state.db).await.get("pending").copied().unwrap_or(0);
    let r = repo::referral_counts(&state.db).await.get("pending").copied().unwrap_or(0);
    tabs(active, actor.role.is_admin(), p, r)
}

fn tile(label: &str, value: &str, detail: &str, href: Option<&str>, icon: &str, tint: &str) -> String {
    let body = format!(
        r#"<span class="ic tint-{tint}">{ic}</span><span class="dr-tile-value">{value}</span><span class="dr-tile-label">{label}</span><span class="dr-tile-detail">{detail}</span>"#,
        ic = svg(icon),
        value = esc(value),
        label = esc(label),
        detail = esc(detail),
    );
    match href {
        Some(h) => format!(r#"<a class="card padded dr-tile" href="{h}">{body}</a>"#),
        None => format!(r#"<div class="card padded dr-tile">{body}</div>"#),
    }
}

fn status_chip(status: &str) -> (&'static str, &'static str) {
    match status {
        "active" => ("published", "Active"),
        "pending" => ("scheduled", "To review"),
        "inactive" => ("draft", "Inactive"),
        _ => ("error", "Rejected"),
    }
}

fn referral_chip(status: &str) -> (&'static str, &'static str) {
    match status {
        "pending" => ("scheduled", "Pending"),
        "unpaid" => ("tonal", "Unpaid"),
        "paid" => ("published", "Paid"),
        _ => ("error", "Rejected"),
    }
}

/// Thirty bars, one a day, from (day, n) pairs.
fn bars(series: &[(String, i64)], label: &str) -> String {
    let map: HashMap<&str, i64> = series.iter().map(|(d, n)| (d.as_str(), *n)).collect();
    let days: Vec<(String, i64)> = (0..30)
        .rev()
        .map(|i| {
            let d = (chrono::Utc::now() - chrono::Duration::days(i)).format("%Y-%m-%d").to_string();
            let v = map.get(d.as_str()).copied().unwrap_or(0);
            (d, v)
        })
        .collect();
    let peak = days.iter().map(|d| d.1).max().unwrap_or(0).max(1);
    format!(
        r#"<div class="lm-chart" role="img" aria-label="{label} per day">{}</div>"#,
        days.iter()
            .map(|(d, v)| format!(
                r#"<span title="{d}: {v}" style="--h:{h}%"></span>"#,
                h = (v * 100 / peak).max(if *v > 0 { 6 } else { 2 })
            ))
            .collect::<String>()
    )
}

pub(crate) fn affiliate_row(s: &Settings, a: &repo::Affiliate, st: &repo::Stats) -> String {
    let (chip, label) = status_chip(&a.status);
    format!(
        r#"<div class="row dr-listing"><span class="lm-avatar">{initials}</span>
<div class="body"><span class="title"><a href="{PEOPLE}{id}/">{name}</a> <span class="chip {chip}">{label}</span>{rate}</span>
<span class="detail">{email} · ref={code} · since {since}</span></div>
<div class="trailing af-nums"><span title="Visits">{v}<small>visits</small></span><span title="Referrals">{r}<small>referrals</small></span><span title="Owed">{owed}<small>unpaid</small></span><span title="Paid">{paid}<small>paid</small></span></div></div>"#,
        initials = esc(&a.initials()),
        id = esc(&a.id),
        name = esc(&a.name),
        rate = a
            .own_rate()
            .map(|r| format!(r#" <span class="chip tonal">{}</span>"#, esc(&r.label(&s.currency))))
            .unwrap_or_default(),
        email = esc(&a.email),
        code = esc(&a.code),
        since = date(&a.created_at),
        v = st.visits,
        r = st.referrals,
        owed = esc(&money(st.unpaid_cents, s)),
        paid = esc(&money(st.paid_cents, s)),
    )
}

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------

pub(crate) async fn affiliates_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = aff_settings(&state);
    let since = vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(30)));
    let counts = repo::counts(&state.db).await;
    let n = |k: &str| counts.get(k).copied().unwrap_or(0);
    let month = repo::stats(&state.db, None, Some(&since)).await;
    let all = repo::stats(&state.db, None, None).await;
    let rc = repo::referral_counts(&state.db).await;
    let owed = repo::owed(&state.db).await;
    let ready = owed.iter().filter(|o| o.1 >= s.min_payout_cents).count();
    let link_clicks: i64 = repo::clicks_per_day(&state.db, None, &since[..10]).await.iter().map(|x| x.1).sum();

    let live = if s.enabled {
        format!(
            r#"<div class="card padded dr-live rise" style="--i:2"><span class="ic tint-green">{ic}</span><div><b>The affiliate programme is live</b>
<p class="muted">Portal at <a href="{href}" target="_blank" rel="noopener">{site}{home}</a> · links look like {site}/?{param}=<i>code</i> · {cookie}-day cookie · {rate}</p></div></div>"#,
            ic = svg("globe"),
            href = vuuut_core::url::base(&s.paths.public_path("/affiliates/")),
            site = esc(state.site_url().trim_end_matches('/')),
            home = esc(&s.paths.public_path("/affiliates/")),
            param = esc(&s.param),
            cookie = s.cookie_days,
            rate = esc(&s.rate.label(&s.currency)),
        )
    } else {
        format!(
            r#"<div class="card padded dr-live dr-off rise" style="--i:2"><span class="ic tint-amber">{ic}</span><div><b>The affiliate programme is switched off.</b>
<p class="muted">No visits are tracked and the portal is closed. Cloaked links at /{prefix}/ work either way{links_off}.</p></div>{btn}</div>"#,
            ic = svg("hide"),
            prefix = esc(&s.link_prefix),
            links_off = if s.links { "" } else { " — but they are switched off too" },
            btn = if actor.role.is_admin() {
                format!(r#"<a class="btn" href="/vuuut/affiliates/settings/">{} Settings</a>"#, svg("settings"))
            } else {
                String::new()
            },
        )
    };

    let refs = repo::referrals_per_day(&state.db, None, &since).await;
    let visits = repo::visits_per_day(&state.db, None, &since).await;
    let chart = format!(
        r#"<div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{}</b><span class="muted">visits in the last 30 days · {} referrals · {} conversion</span></div>{}</div>"#,
        month.visits,
        month.referrals,
        month.conversion().map(|c| format!("{c}%")).unwrap_or_else(|| "—".into()),
        bars(&visits, "Visits"),
    );
    let refs_chart = format!(
        r#"<div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{}</b><span class="muted">earned by affiliates in 30 days, on {} of sales</span></div>{}</div>"#,
        esc(&money(month.pending_cents + month.unpaid_cents + month.paid_cents, &s)),
        esc(&money(month.sales_cents, &s)),
        bars(&refs, "Referrals")
    );

    let pending = repo::list(&state.db, Some("pending")).await;
    let review = if pending.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">Applications to review</div><div class="card rows">{}</div>"#,
            pending.iter().take(6).map(application_row).collect::<String>()
        )
    };
    let stats = repo::stats_by_affiliate(&state.db).await;
    let mut people = repo::list(&state.db, Some("active")).await;
    people.sort_by_key(|a| {
        std::cmp::Reverse(stats.get(&a.id).map(|s| s.unpaid_cents + s.paid_cents + s.pending_cents).unwrap_or(0))
    });
    let top = if people.is_empty() && pending.is_empty() {
        format!(
            r#"<div class="card padded lm-empty"><span class="ic tint-green">{ic}</span><h3>Start your affiliate programme</h3>
<p class="muted">Set a commission, switch the programme on, and members can apply from the portal. Or add an affiliate yourself — or load a sample programme you can edit.</p>
<div class="lm-empty-actions"><a class="btn" href="{PEOPLE}new/">{add} New affiliate</a>{sample}</div></div>"#,
            ic = svg("handshake"),
            add = svg("add"),
            sample = if actor.role.is_admin() {
                format!(
                    r#"<form method="post" action="/vuuut/affiliates/sample/"><button class="btn tonal" type="submit">{} Load sample programme</button></form>"#,
                    svg("box")
                )
            } else {
                String::new()
            },
        )
    } else {
        format!(
            r#"<div class="card rows">{}</div>"#,
            people
                .iter()
                .take(6)
                .map(|a| affiliate_row(&s, a, &stats.get(&a.id).copied().unwrap_or_default()))
                .collect::<String>()
        )
    };

    page_for_role(
        actor.role,
        "Affiliate Marketing",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}{live}
<div class="dr-tiles rise" style="--i:3">{a}{b}{c}{d}{e}</div>
<div class="lm-overview rise" style="--i:4"><div><div class="section">Traffic</div>{chart}<div class="section">Commission</div>{refs_chart}</div>
<div>{review}<div class="section">Top affiliates</div>{top}</div></div>"#,
            head = crate::tools::tool_head("affiliates", None, &format!(r#"<a class="btn text" href="{LINKS}new/">{l} New link</a><a class="btn" href="{PEOPLE}new/">{add} New affiliate</a>"#, l = svg("link"), add = svg("add"))),
            tabs = tabs("overview", actor.role.is_admin(), n("pending"), rc.get("pending").copied().unwrap_or(0)),
            banner = flash_banner(&q),
            a = tile("Active affiliates", &n("active").to_string(), &match n("pending") { 1 => "1 application waiting".to_string(), k => format!("{k} applications waiting") }, Some(PEOPLE), "group", "green"),
            b = tile("Referrals to approve", &rc.get("pending").copied().unwrap_or(0).to_string(), &format!("{} pending", money(all.pending_cents, &s)), Some(&format!("{REFERRALS}?status=pending")), "check", if rc.get("pending").copied().unwrap_or(0) > 0 { "amber" } else { "slate" }),
            c = tile("Owed to affiliates", &money(all.unpaid_cents, &s), &format!("{ready} ready to pay"), Some(PAYOUTS), "sell", "blue"),
            d = tile("Paid out", &money(all.paid_cents, &s), &format!("on {} of referred sales", money(all.sales_cents, &s)), Some(PAYOUTS), "chart", "purple"),
            e = tile("Link clicks", &link_clicks.to_string(), "Cloaked links, 30 days", Some(LINKS), "link", "teal"),
        ),
        true,
    )
    .into_response()
}

fn application_row(a: &repo::Affiliate) -> String {
    format!(
        r#"<div class="row dr-listing"><span class="lm-avatar">{initials}</span><div class="body"><span class="title"><a href="{PEOPLE}{id}/">{name}</a></span><span class="detail">{email} · applied {when}</span></div>
<div class="trailing jb-review"><form method="post" action="{PEOPLE}{id}/status/"><input type="hidden" name="status" value="active"><button class="btn small" type="submit">{ok} Approve</button></form>
<form method="post" action="{PEOPLE}{id}/status/"><input type="hidden" name="status" value="rejected"><button class="btn tonal small" type="submit">Reject</button></form></div></div>"#,
        initials = esc(&a.initials()),
        id = esc(&a.id),
        name = esc(&a.name),
        email = esc(&a.email),
        when = date(&a.created_at),
        ok = svg("check"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hostile_affiliate_name_is_escaped_in_the_lists() {
        let a = repo::Affiliate {
            id: "x".into(),
            name: "<img src=x onerror=alert(1)>".into(),
            email: "a@b.c".into(),
            code: "x".into(),
            status: "active".into(),
            ..Default::default()
        };
        let html = affiliate_row(&Settings::default(), &a, &repo::Stats::default());
        assert!(!html.contains("<img src=x") && html.contains("&lt;img src=x"));
        assert!(!application_row(&a).contains("<img src=x"));
    }

    #[test]
    fn the_chart_always_has_thirty_days() {
        let html = bars(&[], "Visits");
        assert_eq!(html.matches("<span ").count(), 30);
    }
}
