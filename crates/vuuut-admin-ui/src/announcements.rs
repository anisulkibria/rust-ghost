//! Tools → Announcement: a list of announcement bars, each with its own
//! audience and its own window.
//!
//! The rows are [`vuuut_db::repos::announcements`]; what puts one on the site
//! is `vuuut_api::announcements`, which copies the strongest live row into
//! Ghost's single `announcement_*` settings and answers the widget per
//! visitor. Every write here calls its `sync` straight away, so a bar turned
//! off is gone on the next page load rather than up to 30 seconds later.
//!
//! Times are typed and shown in the site's timezone (Settings → General) and
//! stored as UTC, like everything else in the database.

use super::*;
use chrono::{NaiveDateTime, TimeZone};
use vuuut_db::repos::announcements::{self as repo, Announcement, State as AnnState, AUDIENCES, BACKGROUNDS};

const PATH: &str = "/vuuut/announcement/";

async fn guard(state: &AppState, headers: &HeaderMap, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, Role::Administrator).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn tz(state: &AppState) -> chrono_tz::Tz {
    state.settings.get_str("timezone").and_then(|t| t.parse().ok()).unwrap_or(chrono_tz::UTC)
}

/// A stored UTC time as a `datetime-local` value in the site's zone.
fn to_local_input(stored: Option<&str>, tz: chrono_tz::Tz) -> String {
    stored
        .and_then(vuuut_core::dates::from_db_string)
        .map(|dt| dt.with_timezone(&tz).format("%Y-%m-%dT%H:%M").to_string())
        .unwrap_or_default()
}

/// A `datetime-local` value, read in the site's zone, as a stored UTC time.
fn from_local_input(raw: &str, tz: chrono_tz::Tz) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let naive = NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M")
        .or_else(|_| NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S"))
        .ok()?;
    let utc = match tz.from_local_datetime(&naive) {
        chrono::LocalResult::Single(t) | chrono::LocalResult::Ambiguous(t, _) => t.with_timezone(&chrono::Utc),
        // A time skipped by a clock change: read it as UTC rather than drop it.
        chrono::LocalResult::None => chrono::Utc.from_utc_datetime(&naive),
    };
    Some(vuuut_core::dates::to_db_string(&utc))
}

/// `9 Dec 2026, 14:30` in the site's zone.
fn when(stored: &str, tz: chrono_tz::Tz) -> String {
    vuuut_core::dates::from_db_string(stored)
        .map(|dt| dt.with_timezone(&tz).format("%-d %b %Y, %H:%M").to_string())
        .unwrap_or_default()
}

/// "in 3 days", "2 hours ago" — the distance from now, roughly.
fn relative(stored: &str, now: &str) -> String {
    let (Some(t), Some(n)) = (vuuut_core::dates::from_db_string(stored), vuuut_core::dates::from_db_string(now)) else {
        return String::new();
    };
    let secs = (t - n).num_seconds();
    let a = secs.abs();
    let span = if a < 90 {
        return if secs >= 0 { "in a moment".into() } else { "just now".into() };
    } else if a < 3600 {
        countable(a / 60, "minute")
    } else if a < 86_400 * 2 {
        countable(a / 3600, "hour")
    } else {
        countable(a / 86_400, "day")
    };
    if secs >= 0 {
        format!("in {span}")
    } else {
        format!("{span} ago")
    }
}

fn state_chip(s: AnnState) -> (&'static str, &'static str) {
    match s {
        AnnState::Live => ("published", "Live"),
        AnnState::Scheduled => ("scheduled", "Scheduled"),
        AnnState::Expired => ("sent", "Expired"),
        AnnState::Off => ("", "Off"),
        AnnState::Empty => ("draft", "Shown to nobody"),
    }
}

fn audience_label(key: &str) -> &'static str {
    AUDIENCES.iter().find(|(k, _)| *k == key).map(|(_, l)| *l).unwrap_or("")
}

fn window_line(a: &Announcement, now: &str, tz: chrono_tz::Tz) -> String {
    let start = a.starts_at.as_deref().filter(|s| !s.is_empty());
    let end = a.ends_at.as_deref().filter(|s| !s.is_empty());
    let from = match start {
        Some(s) if s > now => format!("Starts {} ({})", when(s, tz), relative(s, now)),
        Some(s) => format!("Since {}", when(s, tz)),
        None => "From the moment it is on".into(),
    };
    let to = match end {
        Some(e) if e > now => format!("ends {} ({})", when(e, tz), relative(e, now)),
        Some(e) => format!("ended {}", when(e, tz)),
        None => "no end date".into(),
    };
    format!("{from} · {to}")
}

/// The tabs: one per state, with counts.
fn tabs(list: &[Announcement], now: &str, active: &str) -> String {
    let count = |f: &dyn Fn(AnnState) -> bool| list.iter().filter(|a| f(a.state_at(now))).count();
    let tab = |key: &str, icon: &str, label: &str, n: usize| {
        let on = key == active;
        let href = if key == "all" { PATH.to_string() } else { format!("{PATH}?show={key}") };
        format!(
            r#"<a class="tt-tab{on}" href="{href}"{cur}>{ic}<span>{label}</span><span class="tt-count">{n}</span></a>"#,
            on = if on { " on" } else { "" },
            cur = if on { r#" aria-current="page""# } else { "" },
            ic = svg(icon),
        )
    };
    format!(
        r#"<nav class="tool-tabs rise" style="--i:1" aria-label="Announcements">{}{}{}{}{}</nav>"#,
        tab("all", "flag", "All", list.len()),
        tab("live", "eye", "Live", count(&|s| s == AnnState::Live)),
        tab("scheduled", "calendar", "Scheduled", count(&|s| s == AnnState::Scheduled)),
        tab("expired", "history", "Expired", count(&|s| s == AnnState::Expired)),
        tab("off", "lock", "Off", count(&|s| matches!(s, AnnState::Off | AnnState::Empty))),
    )
}

fn matches_tab(s: AnnState, tab: &str) -> bool {
    match tab {
        "live" => s == AnnState::Live,
        "scheduled" => s == AnnState::Scheduled,
        "expired" => s == AnnState::Expired,
        "off" => matches!(s, AnnState::Off | AnnState::Empty),
        _ => true,
    }
}

/// A small form button that posts to one of the row actions.
fn action_btn(id: &str, action: &str, icon: &str, label: &str, class: &str, confirm: Option<&str>) -> String {
    let onsubmit = confirm.map(|c| format!(r#" onsubmit="return confirm('{}')""#, esc(c))).unwrap_or_default();
    format!(
        r#"<form method="post" action="{PATH}{id}/{action}/"{onsubmit}><button class="btn {class} sm" type="submit" title="{label}">{ic}<span>{label}</span></button></form>"#,
        id = esc(id),
        ic = svg(icon),
        label = esc(label),
    )
}

fn card(a: &Announcement, now: &str, tz: chrono_tz::Tz) -> String {
    let s = a.state_at(now);
    let (chip, label) = state_chip(s);
    let audiences: String = if a.visibility.is_empty() {
        r#"<span class="an-aud none">Nobody</span>"#.into()
    } else {
        a.visibility.iter().map(|v| format!(r#"<span class="an-aud">{}</span>"#, esc(audience_label(v)))).collect()
    };
    let toggle = if a.status == "on" {
        action_btn(&a.id, "off", "lock", "Turn off", "text", None)
    } else {
        action_btn(&a.id, "on", "check", "Turn on", "tonal", None)
    };
    let expire = if matches!(s, AnnState::Live | AnnState::Scheduled | AnnState::Empty) {
        action_btn(
            &a.id,
            "expire",
            "history",
            "Expire now",
            "text",
            Some("End this announcement now? Its end time becomes now."),
        )
    } else {
        String::new()
    };
    let priority = if a.priority != 0 {
        format!(
            r#"<span class="an-pri" title="Priority — the higher wins when two are live for the same people">P{}</span>"#,
            a.priority
        )
    } else {
        String::new()
    };
    format!(
        r#"<article class="card an-card an-{state_class} rise" style="--i:2">
<a class="an-bar an-bg-{bg}" href="{PATH}{id}/" title="Edit">{content}</a>
<div class="an-meta">
<div class="an-main"><div class="an-title"><a href="{PATH}{id}/">{title}</a><span class="chip {chip}">{label}</span>{priority}</div>
<div class="an-when">{clock}<span>{window}</span></div>
<div class="an-auds">{eye}{audiences}</div></div>
<div class="an-actions">{toggle}{expire}
<a class="btn text sm" href="{PATH}{id}/" title="Edit">{edit}<span>Edit</span></a>
{dup}{del}</div></div></article>"#,
        state_class = label.to_lowercase().replace(' ', "-"),
        bg = esc(&a.background),
        id = esc(&a.id),
        content = vuuut_render::markdown::to_html(&a.content),
        title = esc(&a.title),
        clock = svg("calendar"),
        window = esc(&window_line(a, now, tz)),
        eye = svg("eye"),
        edit = svg("edit"),
        dup = action_btn(&a.id, "duplicate", "copy", "Duplicate", "text", None),
        del = action_btn(
            &a.id,
            "delete",
            "delete",
            "Delete",
            "text danger",
            Some("Delete this announcement? This cannot be undone.")
        ),
    )
}

// ---------------------------------------------------------------------------
// the list
// ---------------------------------------------------------------------------

pub(crate) async fn list_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let tz = tz(&state);
    let now = vuuut_core::dates::now_db();
    let list = repo::list(&state.db).await.unwrap_or_default();
    let show = q.get("show").map(String::as_str).unwrap_or("all");
    let live: Vec<&Announcement> = list.iter().filter(|a| a.is_live_at(&now)).collect();
    let scheduled: Vec<&Announcement> = list.iter().filter(|a| a.state_at(&now) == AnnState::Scheduled).collect();
    let next_start = scheduled.iter().filter_map(|a| a.starts_at.as_deref()).min();
    let next_end = live.iter().filter_map(|a| a.ends_at.as_deref()).min();
    let reached: Vec<&str> =
        AUDIENCES.iter().filter(|(k, _)| live.iter().any(|a| a.shown_to(k))).map(|(_, l)| *l).collect();

    let tiles = format!(
        r#"<div class="dr-tiles rise" style="--i:1">{}{}{}{}</div>"#,
        crate::crm::tile(
            "Live now",
            &live.len().to_string(),
            &match live.first() {
                Some(a) => format!("Top: {}", a.title),
                None => "No bar on the site".into(),
            },
            Some(&format!("{PATH}?show=live")),
            "eye",
            if live.is_empty() { "slate" } else { "green" },
        ),
        crate::crm::tile(
            "Scheduled",
            &scheduled.len().to_string(),
            &next_start
                .map(|s| format!("Next starts {}", relative(s, &now)))
                .unwrap_or_else(|| "Nothing queued".into()),
            Some(&format!("{PATH}?show=scheduled")),
            "calendar",
            "blue",
        ),
        crate::crm::tile(
            "Next to expire",
            &next_end.map(|e| relative(e, &now)).unwrap_or_else(|| "—".into()),
            &next_end.map(|e| when(e, tz)).unwrap_or_else(|| "No live bar has an end date".into()),
            None,
            "history",
            "amber",
        ),
        crate::crm::tile(
            "Reaching",
            &format!("{}/3", reached.len()),
            &if reached.is_empty() { "No audience right now".to_string() } else { reached.join(", ") },
            None,
            "group",
            "purple",
        ),
    );

    let shown: Vec<&Announcement> = list.iter().filter(|a| matches_tab(a.state_at(&now), show)).collect();
    let body = if list.is_empty() {
        format!(
            r#"<div class="card padded an-empty rise" style="--i:2">
<div class="an-bar an-bg-dark an-sample">Free shipping this weekend — <a>see the offer</a></div>
<p class="an-empty-title">No announcements yet</p>
<p class="muted">Write one bar for a sale that ends on Sunday, another for members only, and a third that
starts next month. Each turns itself on and off on time.</p>
<a class="btn" href="{PATH}new/">{add} New announcement</a></div>"#,
            add = svg("add"),
        )
    } else if shown.is_empty() {
        r#"<div class="card padded rise muted" style="--i:2;text-align:center">Nothing here.</div>"#.to_string()
    } else {
        shown.iter().map(|a| card(a, &now, tz)).collect()
    };

    let note = if list.len() > 1 {
        r#"<p class="muted an-note rise" style="--i:3">When two announcements are live for the same visitor, the one with the higher priority shows (then the newer). Times are in the site's timezone; bars appear and expire within half a minute of their time.</p>"#
    } else {
        ""
    };

    page_for_role(
        actor.role,
        "Announcement",
        "tools",
        Some(&actor.user),
        &format!(
            "{head}{banner}{tiles}{tabs}<div class=\"an-list\">{body}</div>{note}",
            head = crate::tools::tool_head(
                "announcement",
                None,
                &format!(r#"<a class="btn" href="{PATH}new/">{} New announcement</a>"#, svg("add")),
            ),
            banner = flash_banner(&q),
            tabs = tabs(&list, &now, show),
        ),
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// the editor
// ---------------------------------------------------------------------------

fn blank() -> Announcement {
    Announcement {
        id: String::new(),
        title: String::new(),
        content: String::new(),
        background: "dark".into(),
        visibility: AUDIENCES.iter().map(|(k, _)| k.to_string()).collect(),
        starts_at: None,
        ends_at: None,
        status: "on".into(),
        priority: 0,
        created_at: String::new(),
        updated_at: String::new(),
    }
}

pub(crate) async fn new_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    editor(&state, &actor, &blank(), true, &q)
}

pub(crate) async fn edit_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    match repo::find(&state.db, &id).await.ok().flatten() {
        Some(a) => editor(&state, &actor, &a, false, &q),
        None => tool_flash(PATH, "error", "That announcement could not be found."),
    }
}

fn editor(state: &AppState, actor: &Actor, a: &Announcement, new: bool, q: &HashMap<String, String>) -> Response {
    let tz = tz(state);
    let now = vuuut_core::dates::now_db();
    let action = if new { format!("{PATH}new/") } else { format!("{PATH}{}/", esc(&a.id)) };
    let swatches: String = BACKGROUNDS
        .iter()
        .map(|(k, l)| {
            format!(
                r#"<label class="an-swatch"><input type="radio" name="background" value="{k}" {ck}><span class="an-sw an-bg-{k}">Aa</span><span>{l}</span></label>"#,
                ck = if a.background == *k { "checked" } else { "" },
            )
        })
        .collect();
    let auds: String = AUDIENCES
        .iter()
        .map(|(k, l)| {
            format!(
                r#"<label class="fchip"><input type="checkbox" name="visibility" value="{k}" {ck}><span class="ck">{check}</span>{l}</label>"#,
                ck = if a.shown_to(k) { "checked" } else { "" },
                check = svg("check"),
            )
        })
        .collect();
    let state_line = if new {
        String::new()
    } else {
        let s = a.state_at(&now);
        let (chip, label) = state_chip(s);
        format!(r#"<span class="chip {chip}">{label}</span>"#)
    };
    let danger = if new {
        String::new()
    } else {
        format!(
            r#"<div class="card padded an-side-actions">
<span class="title">Quick actions</span>
<div class="an-actions">{expire}{dup}{del}</div></div>"#,
            expire = action_btn(&a.id, "expire", "history", "Expire now", "tonal", Some("End this announcement now?")),
            dup = action_btn(&a.id, "duplicate", "copy", "Duplicate", "text", None),
            del = action_btn(
                &a.id,
                "delete",
                "delete",
                "Delete",
                "text danger",
                Some("Delete this announcement? This cannot be undone.")
            ),
        )
    };
    let zone = state.settings.get_str("timezone").unwrap_or_else(|| "UTC".into());

    let body = format!(
        r#"{head}{banner}
<form method="post" action="{action}" id="an-form" class="an-editor">
<div class="an-col">
<div class="section">Message {state_line}</div>
<div class="card rows">
<div class="row"><span class="ic tint-amber">{flag}</span><div class="body"><label class="field" style="margin:0"><input name="title" value="{title}" placeholder=" " maxlength="191"><span>Name · only you see this</span></label></div></div>
<div class="row" style="align-items:flex-start"><span class="ic tint-amber">{notes}</span><div class="body"><label class="field" style="margin:0"><textarea name="content" rows="3" placeholder=" " required data-an-content>{content}</textarea><span>What the bar says · Markdown, links allowed</span></label></div></div>
<div class="row" style="align-items:flex-start"><span class="ic tint-amber">{palette}</span><div class="body"><span class="title" style="display:block;margin-bottom:8px">Background</span><div class="an-swatches">{swatches}</div></div></div>
</div>

<div class="section">Who sees it</div>
<div class="card rows"><div class="row" style="align-items:flex-start"><span class="ic tint-purple">{group}</span><div class="body"><div class="chips">{auds}</div>
<p class="muted" style="margin:8px 0 0">Untick everyone to park it without deleting it.</p></div></div></div>

<div class="section">When</div>
<div class="card rows">
<div class="row"><span class="ic tint-blue">{cal}</span><div class="body an-times">
<label class="field fixed" style="margin:0"><input type="datetime-local" name="starts_at" value="{starts}"><span>Show from · empty = now</span></label>
<label class="field fixed" style="margin:0"><input type="datetime-local" name="ends_at" value="{ends}"><span>Expire at · empty = never</span></label>
</div></div>
<div class="row"><span class="ic tint-blue">{hist}</span><div class="body"><span class="title">Quick end</span>
<div class="an-quick" data-an-quick>
<button type="button" class="btn text sm" data-hours="24">In 24 hours</button>
<button type="button" class="btn text sm" data-hours="72">In 3 days</button>
<button type="button" class="btn text sm" data-hours="168">In a week</button>
<button type="button" class="btn text sm" data-hours="720">In 30 days</button>
<button type="button" class="btn text sm" data-hours="0">No end</button></div>
<span class="detail">Times are in {zone}, the site's timezone.</span></div></div>
</div>

<div class="section">Status</div>
<div class="card rows">
<div class="row"><span class="ic tint-green">{check}</span><div class="body"><span class="title">Switched on</span><span class="detail">Off keeps it here but never shows it, whatever the dates say.</span></div>
<div class="trailing"><input type="hidden" name="status" value="off"><label class="switch" title="Switched on"><input type="checkbox" name="status" value="on" {on}><span class="track"><span class="thumb"></span></span></label></div></div>
<div class="row"><span class="ic tint-slate">{trend}</span><div class="body"><span class="title">Priority</span><span class="detail">When two are live for the same visitor, the higher number wins.</span></div>
<div class="trailing"><input class="an-pri-input" type="number" name="priority" min="-100" max="100" value="{priority}"></div></div>
</div>
</div>

<aside class="an-col an-aside">
<div class="section">Preview</div>
<div class="card an-preview">
<div class="an-browser"><span></span><span></span><span></span></div>
<div class="an-bar an-bg-{bg}" data-an-preview>{preview}</div>
<div class="an-page"><i></i><i></i><i style="width:60%"></i></div>
</div>
{danger}
</aside>
</form>
<script>
(function(){{
  var f=document.getElementById('an-form'); if(!f) return;
  var bar=f.querySelector('[data-an-preview]'), text=f.querySelector('[data-an-content]');
  function esc(s){{return s.replace(/[&<>"]/g,function(c){{return {{'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}}[c];}});}}
  function md(s){{s=esc(s.trim());return s.replace(/\[([^\]]+)\]\(([^)]+)\)/g,'<a>$1</a>').replace(/\*\*([^*]+)\*\*/g,'<strong>$1</strong>').replace(/\*([^*]+)\*/g,'<em>$1</em>')||'<span style="opacity:.6">Your announcement</span>';}}
  text.addEventListener('input',function(){{bar.innerHTML=md(text.value);}});
  f.querySelectorAll('input[name=background]').forEach(function(r){{r.addEventListener('change',function(){{bar.className='an-bar an-bg-'+r.value;}});}});
  var ends=f.querySelector('input[name=ends_at]'), starts=f.querySelector('input[name=starts_at]');
  function pad(n){{return (n<10?'0':'')+n;}}
  f.querySelectorAll('[data-an-quick] button').forEach(function(b){{b.addEventListener('click',function(){{
    var h=+b.dataset.hours; if(!h){{ends.value='';return;}}
    var base=starts.value?new Date(starts.value):new Date(); if(base<new Date()) base=new Date();
    var d=new Date(base.getTime()+h*3600e3);
    ends.value=d.getFullYear()+'-'+pad(d.getMonth()+1)+'-'+pad(d.getDate())+'T'+pad(d.getHours())+':'+pad(d.getMinutes());
  }});}});
}})();
</script>"#,
        head = crate::tools::tool_head_back("announcement", PATH, Some("an-form"), ""),
        banner = flash_banner(q),
        flag = svg("flag"),
        notes = svg("notes"),
        palette = svg("themes"),
        group = svg("group"),
        cal = svg("calendar"),
        hist = svg("history"),
        check = svg("check"),
        trend = svg("trending"),
        title = esc(&a.title),
        content = esc(&a.content),
        starts = to_local_input(a.starts_at.as_deref(), tz),
        ends = to_local_input(a.ends_at.as_deref(), tz),
        zone = esc(&zone),
        on = if a.status == "on" { "checked" } else { "" },
        priority = a.priority,
        bg = esc(&a.background),
        preview = if a.content.trim().is_empty() {
            r#"<span style="opacity:.6">Your announcement</span>"#.to_string()
        } else {
            vuuut_render::markdown::to_html(&a.content)
        },
    );
    page_for_role(
        actor.role,
        if new { "New announcement" } else { "Edit announcement" },
        "tools",
        Some(&actor.user),
        &body,
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// writes
// ---------------------------------------------------------------------------

fn input_from(form: &[(String, String)], tz: chrono_tz::Tz) -> repo::Input {
    let last = |k: &str| form.iter().rev().find(|(key, _)| key == k).map(|(_, v)| v.clone()).unwrap_or_default();
    repo::Input {
        title: last("title"),
        content: last("content"),
        background: last("background"),
        visibility: form.iter().filter(|(k, _)| k == "visibility").map(|(_, v)| v.clone()).collect(),
        starts_at: from_local_input(&last("starts_at"), tz),
        ends_at: from_local_input(&last("ends_at"), tz),
        // The hidden "off" comes first; a ticked switch posts "on" after it.
        status: if form.iter().any(|(k, v)| k == "status" && v == "on") { "on".into() } else { "off".into() },
        priority: last("priority").trim().parse().unwrap_or(0),
    }
}

/// Write the change through to the site straight away and say so.
async fn done(state: &AppState, path: &str, message: &str) -> Response {
    vuuut_api::announcements::sync(state).await;
    tool_saved(state, path, message)
}

pub(crate) async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let input = match input_from(&form, tz(&state)).clean() {
        Ok(i) => i,
        Err(msg) => return tool_flash(&format!("{PATH}new/"), "error", &msg),
    };
    match repo::create(&state.db, &input).await {
        Ok(_) => done(&state, PATH, "Announcement created.").await,
        Err(e) => {
            tracing::error!("announcements: create failed: {}", e.message());
            tool_flash(&format!("{PATH}new/"), "error", "That could not be saved.")
        }
    }
}

pub(crate) async fn save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let here = format!("{PATH}{id}/");
    if repo::find(&state.db, &id).await.ok().flatten().is_none() {
        return tool_flash(PATH, "error", "That announcement could not be found.");
    }
    let input = match input_from(&form, tz(&state)).clean() {
        Ok(i) => i,
        Err(msg) => return tool_flash(&here, "error", &msg),
    };
    match repo::update(&state.db, &id, &input).await {
        Ok(()) => done(&state, &here, "Announcement saved.").await,
        Err(e) => {
            tracing::error!("announcements: saving {id} failed: {}", e.message());
            tool_flash(&here, "error", "That could not be saved.")
        }
    }
}

/// `on`, `off`, `expire`, `duplicate` and `delete`, all from a row button.
pub(crate) async fn act(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, action)): Path<(String, String)>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let Some(a) = repo::find(&state.db, &id).await.ok().flatten() else {
        return tool_flash(PATH, "error", "That announcement could not be found.");
    };
    let back = headers
        .get(axum::http::header::REFERER)
        .and_then(|v| v.to_str().ok())
        .and_then(|r| r.find("/vuuut/announcement/").map(|i| r[i..].split('?').next().unwrap_or(PATH).to_string()))
        .unwrap_or_else(|| PATH.to_string());
    let result = match action.as_str() {
        "on" => repo::set_status(&state.db, &id, true).await.map(|_| "Turned on."),
        "off" => repo::set_status(&state.db, &id, false).await.map(|_| "Turned off — it is hidden now."),
        "expire" => repo::expire_now(&state.db, &id).await.map(|_| "Expired — it ended just now."),
        "duplicate" => {
            let copy = repo::Input {
                title: format!("{} (copy)", a.title),
                content: a.content.clone(),
                background: a.background.clone(),
                visibility: a.visibility.clone(),
                starts_at: a.starts_at.clone(),
                ends_at: a.ends_at.clone(),
                // A copy starts off, so two identical bars never go live at once.
                status: "off".into(),
                priority: a.priority,
            };
            match repo::create(&state.db, &copy).await {
                Ok(new_id) => {
                    return done(
                        &state,
                        &format!("{PATH}{new_id}/"),
                        "Duplicated — the copy is off until you turn it on.",
                    )
                    .await
                }
                Err(e) => Err(e),
            }
        }
        "delete" => {
            return match repo::delete(&state.db, &id).await {
                Ok(()) => done(&state, PATH, "Announcement deleted.").await,
                Err(_) => tool_flash(PATH, "error", "That could not be deleted."),
            };
        }
        _ => return tool_flash(PATH, "error", "Unknown action."),
    };
    match result {
        Ok(msg) => done(&state, &back, msg).await,
        Err(e) => {
            tracing::error!("announcements: {action} on {id} failed: {}", e.message());
            tool_flash(&back, "error", "That did not work.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_times_round_trip_through_the_site_zone() {
        let tz: chrono_tz::Tz = "Asia/Dhaka".parse().unwrap();
        let stored = from_local_input("2026-12-24T18:00", tz).unwrap();
        assert_eq!(stored, "2026-12-24 12:00:00");
        assert_eq!(to_local_input(Some(&stored), tz), "2026-12-24T18:00");
        assert_eq!(from_local_input("", tz), None);
        assert_eq!(from_local_input("junk", tz), None);
    }

    #[test]
    fn the_switch_and_checkboxes_are_read_from_repeated_fields() {
        let form = vec![
            ("content".to_string(), "Hi".to_string()),
            ("visibility".to_string(), "visitors".to_string()),
            ("visibility".to_string(), "paid_members".to_string()),
            ("status".to_string(), "off".to_string()),
            ("status".to_string(), "on".to_string()),
            ("priority".to_string(), "5".to_string()),
        ];
        let i = input_from(&form, chrono_tz::UTC);
        assert_eq!(i.visibility, vec!["visitors", "paid_members"]);
        assert_eq!(i.status, "on");
        assert_eq!(i.priority, 5);
        let off = input_from(&[("status".to_string(), "off".to_string())], chrono_tz::UTC);
        assert_eq!(off.status, "off");
    }
}
