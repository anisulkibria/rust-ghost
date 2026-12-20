//! Live chat settings: on or off, the widget's words and look, what it
//! asks first, when the team is shown as online, emails, and where the
//! widget is hidden. Administrator and above. Read back through
//! `vuuut_core::support::Settings::read`, the reader the widget uses.

use super::*;
use vuuut_core::support as r;

const SETTINGS: &str = "/vuuut/support/settings/";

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

fn sel(name: &str, label: &str, opts: &[(&str, &str)], cur: &str) -> String {
    let o: String = opts
        .iter()
        .map(|(k, l)| format!(r#"<option value="{k}"{s}>{l}</option>"#, s = if *k == cur { " selected" } else { "" }))
        .collect();
    format!(
        r#"<label class="field fixed" style="margin:0;min-width:210px"><select name="{name}">{o}</select><span>{label}</span>{SELECT_CARET}</label>"#
    )
}

fn text(name: &str, value: &str, label: &str, max: usize, placeholder: &str) -> String {
    format!(
        r#"<label class="field" style="margin:10px 0 0"><input name="{name}" value="{v}" maxlength="{max}" placeholder="{p}"><span>{l}</span></label>"#,
        v = esc(value),
        p = esc(placeholder),
        l = esc(label)
    )
}

pub(crate) async fn sp_settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = sp_settings(&state);
    let stored = |k: &str| state.settings.get_str(k).unwrap_or_default().trim_matches('"').to_string();
    let days: String = r::WEEKDAYS
        .iter()
        .enumerate()
        .map(|(i, d)| {
            format!(
                r#"<label class="sp-day"><input type="checkbox" name="day" value="{n}"{c}><span>{d}</span></label>"#,
                n = i + 1,
                c = if s.hours.days[i] { " checked" } else { "" }
            )
        })
        .collect();
    let zones: String = {
        let cur = s.timezone.clone();
        let mut names: Vec<&str> = chrono_tz::TZ_VARIANTS.iter().map(|t| t.name()).collect();
        names.sort_unstable();
        names
            .iter()
            .map(|n| format!(r#"<option value="{n}"{s}>{n}</option>"#, s = if *n == cur { " selected" } else { "" }))
            .collect()
    };
    let blocked = repo::blocked_visitors(&state.db).await;
    let blocked_html = if blocked.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">Blocked visitors</div><div class="card rows rise" style="--i:7">{}</div>"#,
            blocked.iter().map(|v| format!(r#"<div class="row"><span class="ic tint-red">{ic}</span><div class="body"><span class="title">{n}</span><span class="detail">{e} · last seen {when}</span></div></div>"#, ic = svg("block"), n = esc(&rules::display_name(&v.name, &v.email, 0).replace("Visitor #0", "Anonymous visitor")), e = esc(if v.email.is_empty() { "no email" } else { &v.email }), when = esc(&ago(&v.last_seen_at)))).collect::<String>()
        )
    };
    page_for_role(
        actor.role,
        "Live chat settings",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<form method="post" action="{SETTINGS}" id="sp-settings">
<div class="sp-settings-grid"><div>
<div class="section">The widget</div>
<div class="card rows rise" style="--i:2">
{enabled}
<div class="row"><div class="body">
{title}
<label class="field" style="margin:10px 0 0"><textarea name="{g_key}" rows="2" maxlength="300" placeholder=" ">{greeting}</textarea><span>Greeting</span></label>
{reply_time}
<label class="field" style="margin:10px 0 0"><textarea name="{a_key}" rows="2" maxlength="300" placeholder=" ">{away}</textarea><span>Away message — shown when nobody is available</span></label>
</div></div>
</div>
<div class="section">Look</div>
<div class="card rows rise" style="--i:3">
{color}
{position}
{sound}
</div>
<div class="section">Before the chat</div>
<div class="card rows rise" style="--i:4">
{prechat}
{articles}
{rating}
</div>
</div><div>
<div class="section">Availability</div>
<div class="card rows rise" style="--i:2">
{availability}
{offline}
{hours_on}
<div class="row"><div class="body"><span class="title">Opening hours</span><span class="detail">Outside these hours the team is shown as away.</span>
<div class="sp-days">{days}</div>
<div class="sp-hours-row"><label class="field" style="margin:0"><input type="time" name="{ho_key}" value="{open}"><span>Opens</span></label>
<label class="field" style="margin:0"><input type="time" name="{hc_key}" value="{close}"><span>Closes</span></label>
<label class="field fixed" style="margin:0;flex:1"><select name="{tz_key}">{zones}</select><span>Time zone</span>{SELECT_CARET}</label></div></div></div>
</div>
<div class="section">Email & follow-up</div>
<div class="card rows rise" style="--i:3">
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{n_key}" type="email" value="{notify}" maxlength="191" placeholder=" "><span>Email new conversations to — when nobody is in the inbox</span></label></div></div>
{email_replies}
{auto_close}
</div>
<div class="section">Where it appears</div>
<div class="card padded rise" style="--i:4">
<label class="field" style="margin:0"><textarea name="{hp_key}" rows="3" maxlength="4000" placeholder=" ">{hide}</textarea><span>Hide the widget on these paths, one per line (e.g. /shop/checkout/)</span></label>
<p class="muted" style="font-size:13px;margin:10px 0 0">Open the chat from any link: <code>href="&#35;chat"</code>, an element with <code>data-vuuut-chat</code>, or <code>vuuutChat.open()</code>.</p>
</div>
</div></div>
</form>
{blocked_html}
<script src="{ASSETS}/support-inbox.js?v={hash}" defer></script>"#,
            hash = crate::asset_hash(include_str!("../../assets/support-inbox.js")),
            head = crate::tools::tool_head_back("support", BASE, Some("sp-settings"), ""),
            tabs = tabs_for(&state, "settings", &actor).await,
            banner = flash_banner(&q),
            enabled = row("support", if s.enabled { "green" } else { "slate" }, "Show the chat widget", "A chat button on every page of the site.", &switch(r::SETTING_ENABLED, s.enabled)),
            title = text(r::SETTING_TITLE, &stored(r::SETTING_TITLE), "Title", 60, r::DEFAULT_TITLE),
            g_key = r::SETTING_GREETING,
            greeting = esc(&s.greeting),
            reply_time = text(r::SETTING_REPLY_TIME, &stored(r::SETTING_REPLY_TIME), "Reply time, shown while online", 80, r::DEFAULT_REPLY_TIME),
            a_key = r::SETTING_AWAY,
            away = esc(&s.away),
            color = row("tune", "pink", "Colour", "The button, the header and the visitor's messages.", &format!(r#"<span class="sp-color"><input type="color" value="{c}" data-sp-color aria-label="Pick a colour"><input name="{k}" value="{c}" maxlength="7" aria-label="Colour" data-sp-color-text></span>"#, c = esc(&s.color), k = r::SETTING_COLOR)),
            position = row("layout", "blue", "Position", "Which corner the button sits in.", &sel(r::SETTING_POSITION, "Corner", &[("right", "Bottom right"), ("left", "Bottom left")], s.position.key())),
            sound = row("mic", "purple", "Sounds", "A soft chime for new messages, for visitors and in the inbox.", &switch(r::SETTING_SOUND, s.sound)),
            prechat = row("person", "teal", "Ask who they are", "Name and email before the first message. A left message always asks for an email.", &sel(r::SETTING_PRECHAT, "Pre-chat form", &[("none", "Don't ask"), ("optional", "Ask, optional"), ("required", "Require name & email")], s.prechat.key())),
            articles = row("notes", "blue", "Help articles in the widget", "Visitors can search your articles before they write.", &switch(r::SETTING_ARTICLES, s.articles)),
            rating = row("star", "amber", "Ask for a rating", "When a conversation is resolved: 👍 or 👎 and a comment.", &switch(r::SETTING_RATING, s.rating)),
            availability = row("person", "green", "Show the team as", "Automatic: online while somebody has the inbox open.", &sel(r::SETTING_AVAILABILITY, "Availability", &[("auto", "Automatic"), ("online", "Always online"), ("away", "Always away")], s.availability.key())),
            offline = row("mail", "amber", "When nobody is available", "Take a message answered by email, or hide the button.", &sel(r::SETTING_OFFLINE, "Away mode", &[("form", "Take a message"), ("hide", "Hide the widget")], if s.offline_form { "form" } else { "hide" })),
            hours_on = row("calendar", "teal", "Opening hours", &if s.hours_enabled { s.hours.label() } else { "Off — availability alone decides.".into() }, &switch(r::SETTING_HOURS_ENABLED, s.hours_enabled)),
            ho_key = r::SETTING_HOURS_OPEN,
            hc_key = r::SETTING_HOURS_CLOSE,
            tz_key = r::SETTING_TIMEZONE,
            open = r::time_label(s.hours.open),
            close = r::time_label(s.hours.close),
            n_key = r::SETTING_NOTIFY_EMAIL,
            notify = esc(&s.notify_email),
            email_replies = row("send", "blue", "Email replies visitors miss", "A reply they haven't read within two minutes is emailed to them, if they gave an address.", &switch(r::SETTING_EMAIL_REPLIES, s.email_replies)),
            auto_close = row("history", "slate", "Resolve quiet conversations after", "Only ones waiting on the visitor. 0: never.", &format!(r#"<label class="field" style="margin:0;max-width:120px"><input name="{k}" type="number" min="0" max="720" value="{v}" placeholder=" "><span>Hours</span></label>"#, k = r::SETTING_AUTO_CLOSE, v = s.auto_close_hours)),
            hp_key = r::SETTING_HIDE_PATHS,
            hide = esc(&s.hide_paths.join("\n")),
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn sp_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    // Parsed by hand: the weekday boxes share one name.
    let pairs: Vec<(String, String)> = form_urlencoded::parse(&body).into_owned().collect();
    let get = |k: &str| pairs.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str()).unwrap_or("");
    let flag = |k: &str| get(k) == "1";
    let days: Vec<usize> = pairs
        .iter()
        .filter(|(n, _)| n == "day")
        .filter_map(|(_, v)| v.parse::<usize>().ok())
        .filter(|d| (1..=7).contains(d))
        .collect();
    let mut day_mask = [false; 7];
    for d in days {
        day_mask[d - 1] = true;
    }
    let color = if get(r::SETTING_COLOR).is_empty() {
        r::DEFAULT_COLOR.to_string()
    } else {
        match r::color(get(r::SETTING_COLOR)) {
            Some(c) => c,
            None => return flash_to(SETTINGS, "error", "Enter the colour as a hex code, like #FF1A75."),
        }
    };
    let (Some(open), Some(close)) = (
        r::parse_time(if get(r::SETTING_HOURS_OPEN).is_empty() { "09:00" } else { get(r::SETTING_HOURS_OPEN) }),
        r::parse_time(if get(r::SETTING_HOURS_CLOSE).is_empty() { "17:00" } else { get(r::SETTING_HOURS_CLOSE) }),
    ) else {
        return flash_to(SETTINGS, "error", "Enter opening hours as times, like 09:00.");
    };
    let tz = get(r::SETTING_TIMEZONE);
    if !tz.is_empty() && tz.parse::<chrono_tz::Tz>().is_err() {
        return flash_to(SETTINGS, "error", "Choose a time zone from the list.");
    }
    let notify = vuuut_core::directory::clean(get(r::SETTING_NOTIFY_EMAIL), 191);
    if !notify.is_empty() && !vuuut_core::directory::is_email(&notify) {
        return flash_to(SETTINGS, "error", "That notification address does not look right.");
    }
    let hours = r::Hours { days: day_mask, open, close };
    if flag(r::SETTING_HOURS_ENABLED) && hours.days_key().is_empty() {
        return flash_to(SETTINGS, "error", "Tick at least one day for the opening hours.");
    }
    let auto_close =
        get(r::SETTING_AUTO_CLOSE).trim().parse::<i64>().ok().filter(|n| (0..=720).contains(n)).unwrap_or(24);
    let pick = |k: &str, allowed: &[&'static str], d: &'static str| -> &'static str {
        allowed.iter().copied().find(|a| *a == get(k)).unwrap_or(d)
    };
    let clean = |k: &str, max: usize| vuuut_core::directory::clean(get(k), max);
    let writes = [
        (r::SETTING_ENABLED, serde_json::json!(flag(r::SETTING_ENABLED))),
        (r::SETTING_TITLE, serde_json::json!(clean(r::SETTING_TITLE, 60))),
        (r::SETTING_GREETING, serde_json::json!(clean(r::SETTING_GREETING, 300))),
        (r::SETTING_REPLY_TIME, serde_json::json!(clean(r::SETTING_REPLY_TIME, 80))),
        (r::SETTING_AWAY, serde_json::json!(clean(r::SETTING_AWAY, 300))),
        (r::SETTING_COLOR, serde_json::json!(color)),
        (r::SETTING_POSITION, serde_json::json!(pick(r::SETTING_POSITION, &["right", "left"], "right"))),
        (r::SETTING_SOUND, serde_json::json!(flag(r::SETTING_SOUND))),
        (
            r::SETTING_PRECHAT,
            serde_json::json!(pick(r::SETTING_PRECHAT, &["none", "optional", "required"], "optional")),
        ),
        (r::SETTING_ARTICLES, serde_json::json!(flag(r::SETTING_ARTICLES))),
        (r::SETTING_RATING, serde_json::json!(flag(r::SETTING_RATING))),
        (
            r::SETTING_AVAILABILITY,
            serde_json::json!(pick(r::SETTING_AVAILABILITY, &["auto", "online", "away"], "auto")),
        ),
        (r::SETTING_OFFLINE, serde_json::json!(pick(r::SETTING_OFFLINE, &["form", "hide"], "form"))),
        (r::SETTING_HOURS_ENABLED, serde_json::json!(flag(r::SETTING_HOURS_ENABLED))),
        (r::SETTING_HOURS_DAYS, serde_json::json!(hours.days_key())),
        (r::SETTING_HOURS_OPEN, serde_json::json!(r::time_label(open))),
        (r::SETTING_HOURS_CLOSE, serde_json::json!(r::time_label(close))),
        (r::SETTING_TIMEZONE, serde_json::json!(tz)),
        (r::SETTING_NOTIFY_EMAIL, serde_json::json!(notify)),
        (r::SETTING_EMAIL_REPLIES, serde_json::json!(flag(r::SETTING_EMAIL_REPLIES))),
        (r::SETTING_AUTO_CLOSE, serde_json::json!(auto_close)),
        (r::SETTING_HIDE_PATHS, serde_json::json!(r::hide_paths(get(r::SETTING_HIDE_PATHS)).join("\n"))),
    ];
    if let Err(e) = state.settings.set_many(&state.db, &writes).await {
        tracing::error!("support: saving settings failed: {}", e.message());
        return flash_to(SETTINGS, "error", "Saving failed. Check the logs.");
    }
    crate::tools::tool_saved(&state, SETTINGS, "Live chat settings saved.")
}
