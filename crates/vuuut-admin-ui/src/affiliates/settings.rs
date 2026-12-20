//! Affiliate programme settings: on or off, the portal's address and words,
//! the link parameter and cookie, commissions, approval, payouts and
//! cloaked links. Administrator and above. Saved through `Settings::read`'s
//! keys, the reader the tracking middleware and the hooks use.

use super::*;
use vuuut_core::affiliates as a;

const SETTINGS: &str = "/vuuut/affiliates/settings/";

fn switch(name: &str, on: bool) -> String {
    format!(
        r#"<label class="switch"><input type="checkbox" name="{name}" value="1"{c}><span class="track"><span class="thumb"></span></span></label>"#,
        c = if on { " checked" } else { "" }
    )
}

fn row(icon: &str, tint: &str, title: &str, detail: &str, control: &str) -> String {
    format!(
        r#"<div class="row" style="align-items:center"><span class="ic tint-{tint}">{ic}</span>
<div class="body"><span class="title">{title}</span><span class="detail">{detail}</span></div>
<div class="trailing dr-control">{control}</div></div>"#,
        ic = svg(icon),
        title = esc(title),
        detail = esc(detail),
    )
}

fn small(name: &str, value: &str, label: &str, extra: &str) -> String {
    format!(
        r#"<label class="field" style="margin:0;max-width:140px"><input name="{name}" value="{v}" placeholder=" "{extra} aria-label="{l}"><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

fn sel(name: &str, label: &str, opts: &[(&str, &str)], cur: &str) -> String {
    let o: String = opts
        .iter()
        .map(|(k, l)| format!(r#"<option value="{k}"{s}>{l}</option>"#, s = if *k == cur { " selected" } else { "" }))
        .collect();
    format!(
        r#"<label class="field fixed" style="margin:0;min-width:190px"><select name="{name}">{o}</select><span>{label}</span>{SELECT_CARET}</label>"#
    )
}

pub(crate) async fn aff_settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = aff_settings(&state);
    let site = state.site_url().trim_end_matches('/').to_string();
    page_for_role(
        actor.role,
        "Affiliate settings",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<form method="post" action="{SETTINGS}" id="af-settings">
<div class="section">The programme</div>
<div class="card rows rise" style="--i:2">
{enabled}
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{t_key}" value="{title}" maxlength="80" placeholder="{t_default}"><span>Programme name</span></label>
<label class="field" style="margin:10px 0 0"><textarea name="{i_key}" rows="2" maxlength="600" placeholder=" ">{intro}</textarea><span>What it offers, at the top of the portal</span></label>
<label class="field" style="margin:10px 0 0"><textarea name="{terms_key}" rows="5" maxlength="20000" placeholder=" ">{terms}</textarea><span>Terms — applicants must accept them (blank: no terms box)</span></label></div></div>
</div>
<div class="section">Address & tracking</div>
<div class="card padded rise" style="--i:3">
<label class="ec-urlfield"><span class="ec-urlfield-label">Portal</span><span class="ec-urlfield-box"><span class="ec-urlfield-site">{site}/</span><input name="{b_key}" value="{base}" placeholder="affiliates" maxlength="80" spellcheck="false" autocomplete="off"><span class="ec-urlfield-site">/</span></span></label>
</div>
<div class="card rows rise" style="--i:3;margin-top:12px">
{param}
{cookie}
{credit}
</div>
<div class="section">Commission</div>
<div class="card rows rise" style="--i:4">
{rate}
{signup}
{recurring}
{auto}
{auto_refs}
{min}
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{n_key}" type="email" value="{notify}" maxlength="191" placeholder=" "><span>Send applications and referrals to review to</span></label></div></div>
</div>
<div class="section">Cloaked links</div>
<div class="card rows rise" style="--i:5">
{links}
{prefix}
</div>
</form>"#,
            head = crate::tools::tool_head_back("affiliates", BASE, Some("af-settings"), ""),
            tabs = tabs_for(&state, "settings", &actor).await,
            banner = flash_banner(&q),
            enabled = row("globe", if s.enabled { "green" } else { "slate" }, "Run the affiliate programme", &format!("Tracks ?{}= visits and opens the portal at {}", s.param, s.paths.public_path("/affiliates/")), &switch(a::SETTING_ENABLED, s.enabled)),
            t_key = a::SETTING_TITLE,
            title = esc(state.settings.get_str(a::SETTING_TITLE).unwrap_or_default().trim_matches('"')),
            t_default = a::DEFAULT_TITLE,
            i_key = a::SETTING_INTRO,
            intro = esc(&s.intro),
            terms_key = a::SETTING_TERMS,
            terms = esc(&s.terms),
            site = esc(&site),
            b_key = a::SETTING_BASE_PATH,
            base = esc(&s.paths.base),
            param = row("link", "blue", "Link parameter", &format!("Affiliate links look like {site}/?{}=code", s.param), &small(a::SETTING_PARAM, &s.param, "Parameter", r#" maxlength="20""#)),
            cookie = row("calendar", "teal", "Cookie length", "How long a visitor is credited to the affiliate who sent them.", &small(a::SETTING_COOKIE_DAYS, &s.cookie_days.to_string(), "Days", r#" type="number" min="1" max="365""#)),
            credit = row("person", "purple", "Who gets the credit", "When one visitor came through two affiliates.", &sel(a::SETTING_CREDIT, "Credit", &[("last", "The latest affiliate"), ("first", "The first affiliate")], if s.credit == a::Credit::First { "first" } else { "last" })),
            rate = row("sell", "green", "Default commission", "Each affiliate can have their own instead.", &format!(r#"<span style="display:flex;gap:8px">{}{}</span>"#, sel(a::SETTING_RATE_TYPE, "Type", &[("percentage", "Percentage of the sale"), ("flat", "Flat amount per sale")], s.rate.kind.key()), small(a::SETTING_RATE, &s.rate.input(), "Rate", r#" inputmode="decimal""#))),
            signup = row("group", "blue", "Per new member", &format!("A flat amount in {} for each member an affiliate brings in. 0: none.", s.currency), &small(a::SETTING_SIGNUP, &format!("{}.{:02}", s.signup_cents / 100, s.signup_cents % 100), "Amount", r#" inputmode="decimal""#)),
            recurring = row("calendar", "purple", "Recurring commission", "The affiliate's rate on every payment a member they referred makes — subscriptions, renewals.", &switch(a::SETTING_RECURRING, s.recurring)),
            auto = row("check", "green", "Approve affiliates automatically", "Off: applications wait for you in Affiliates.", &switch(a::SETTING_AUTO_APPROVE, s.auto_approve)),
            auto_refs = row("check", "amber", "Approve referrals automatically", "Off: new referrals wait as Pending, so a refund window can pass before they are owed.", &switch(a::SETTING_AUTO_REFERRALS, s.auto_approve_referrals)),
            min = row("chart", "slate", "Minimum payout", &format!("Affiliates are paid once their approved earnings reach this ({}).", s.currency), &small(a::SETTING_MIN_PAYOUT, &format!("{}.{:02}", s.min_payout_cents / 100, s.min_payout_cents % 100), "Amount", r#" inputmode="decimal""#)),
            n_key = a::SETTING_NOTIFY_EMAIL,
            notify = esc(&s.notify_email),
            links = row("link", "teal", "Cloaked links", "Serve the links in Links, whether or not the programme is running.", &switch(a::SETTING_LINKS, s.links)),
            prefix = row("layout", "slate", "Link prefix", &format!("Links look like {site}/{}/name", s.link_prefix), &small(a::SETTING_LINK_PREFIX, &s.link_prefix, "Prefix", r#" maxlength="30""#)),
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn aff_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let current = aff_settings(&state);
    let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
    let Some(paths) = a::Paths::new(if form.contains_key(a::SETTING_BASE_PATH) {
        get(a::SETTING_BASE_PATH)
    } else {
        &current.paths.base
    }) else {
        return flash_to(
            SETTINGS,
            "error",
            "Enter an available portal address of up to three parts, using letters, numbers and dashes.",
        );
    };
    if paths != current.paths && vuuut_core::admin_address::suffix(&paths.base, &state.admin_slug()).is_some() {
        return flash_to(SETTINGS, "error", "Choose an address outside the admin.");
    }
    let Some(param) =
        a::param_name(if get(a::SETTING_PARAM).is_empty() { &current.param } else { get(a::SETTING_PARAM) })
    else {
        return flash_to(
            SETTINGS,
            "error",
            "The link parameter must be a short word of letters, digits, - or _, and not one the site already uses.",
        );
    };
    let Some(prefix) = a::link_prefix(if get(a::SETTING_LINK_PREFIX).is_empty() {
        &current.link_prefix
    } else {
        get(a::SETTING_LINK_PREFIX)
    }) else {
        return flash_to(SETTINGS, "error", "Choose another link prefix — that one is taken by the site.");
    };
    if prefix == paths.base.split('/').next().unwrap_or_default() {
        return flash_to(SETTINGS, "error", "The link prefix and the portal need different addresses.");
    }
    let kind = a::RateType::from_key(get(a::SETTING_RATE_TYPE));
    let Some(rate) = a::Rate::parse(kind, if form.contains_key(a::SETTING_RATE) { get(a::SETTING_RATE) } else { "20" })
    else {
        return flash_to(SETTINGS, "error", "Enter the commission as a percentage between 0 and 100, or an amount.");
    };
    let money = |k: &str| vuuut_core::directory::parse_price(get(k));
    let (Some(signup), Some(min)) = (money(a::SETTING_SIGNUP), money(a::SETTING_MIN_PAYOUT)) else {
        return flash_to(SETTINGS, "error", "The signup amount and minimum payout must be amounts, like 5 or 50.00.");
    };
    let notify = vuuut_core::directory::clean(get(a::SETTING_NOTIFY_EMAIL), 191);
    if !notify.is_empty() && !vuuut_core::directory::is_email(&notify) {
        return flash_to(SETTINGS, "error", "That notification address does not look right.");
    }
    let flag = |k: &str| form.get(k).is_some_and(|v| v == "1");
    let days = get(a::SETTING_COOKIE_DAYS)
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|n| (1..=365).contains(n))
        .unwrap_or(current.cookie_days);
    let cents = |c: i64| format!("{}.{:02}", c / 100, c % 100);
    let writes = [
        (a::SETTING_ENABLED, serde_json::json!(flag(a::SETTING_ENABLED))),
        (a::SETTING_TITLE, serde_json::json!(vuuut_core::directory::clean(get(a::SETTING_TITLE), 80))),
        (a::SETTING_INTRO, serde_json::json!(vuuut_core::directory::clean(get(a::SETTING_INTRO), 600))),
        (a::SETTING_TERMS, serde_json::json!(vuuut_core::directory::clean_text(get(a::SETTING_TERMS), 20_000))),
        (a::SETTING_BASE_PATH, serde_json::json!(paths.base)),
        (a::SETTING_PARAM, serde_json::json!(param)),
        (a::SETTING_COOKIE_DAYS, serde_json::json!(days)),
        (a::SETTING_CREDIT, serde_json::json!(if get(a::SETTING_CREDIT) == "first" { "first" } else { "last" })),
        (a::SETTING_RATE_TYPE, serde_json::json!(rate.kind.key())),
        (a::SETTING_RATE, serde_json::json!(rate.input())),
        (a::SETTING_SIGNUP, serde_json::json!(cents(signup))),
        (a::SETTING_RECURRING, serde_json::json!(flag(a::SETTING_RECURRING))),
        (a::SETTING_AUTO_APPROVE, serde_json::json!(flag(a::SETTING_AUTO_APPROVE))),
        (a::SETTING_AUTO_REFERRALS, serde_json::json!(flag(a::SETTING_AUTO_REFERRALS))),
        (a::SETTING_MIN_PAYOUT, serde_json::json!(cents(min))),
        (a::SETTING_NOTIFY_EMAIL, serde_json::json!(notify)),
        (a::SETTING_LINKS, serde_json::json!(flag(a::SETTING_LINKS))),
        (a::SETTING_LINK_PREFIX, serde_json::json!(prefix)),
    ];
    if let Err(e) = state.settings.set_many(&state.db, &writes).await {
        tracing::error!("affiliates: saving settings failed: {}", e.message());
        return flash_to(SETTINGS, "error", "Saving failed. Check the logs.");
    }
    crate::tools::tool_saved(&state, SETTINGS, "Affiliate settings saved.")
}
