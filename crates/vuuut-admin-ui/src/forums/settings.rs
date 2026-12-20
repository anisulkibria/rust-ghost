//! Forum settings, Administrator only: whether the board is open and where,
//! who can read and who can post, moderation, the edit window, page size,
//! signatures, reply emails, blocked words, the guidelines and where reports
//! are emailed.

use super::*;
use vuuut_core::forums as c;

const SETTINGS: &str = "/vuuut/forums/settings/";

fn switch(name: &str, on: bool) -> String {
    format!(
        r#"<label class="switch"><input type="checkbox" name="{name}" value="1"{c}><span class="track"><span class="thumb"></span></span></label>"#,
        c = if on { " checked" } else { "" }
    )
}

fn row(icon: &str, tint: &str, title: &str, detail: &str, control: &str) -> String {
    format!(
        r#"<div class="row" style="align-items:center"><span class="ic tint-{tint}">{ic}</span><div class="body"><span class="title">{title}</span><span class="detail">{detail}</span></div><div class="trailing dr-control">{control}</div></div>"#,
        ic = svg(icon),
        title = esc(title),
        detail = esc(detail),
    )
}

fn select(name: &str, opts: &[(String, String)], current: &str) -> String {
    let o: String = opts
        .iter()
        .map(|(v, l)| {
            format!(
                r#"<option value="{v}"{s}>{l}</option>"#,
                v = esc(v),
                s = if v == current { " selected" } else { "" },
                l = esc(l)
            )
        })
        .collect();
    format!(
        r#"<label class="field fixed" style="margin:0;min-width:260px"><select name="{name}">{o}</select>{SELECT_CARET}</label>"#
    )
}

fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

pub(crate) async fn forums_settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = forum_settings(&state);
    let moderation: Vec<(String, String)> =
        c::Moderation::ALL.iter().map(|m| (m.key().to_string(), m.label().to_string())).collect();
    let windows: Vec<(String, String)> = c::EDIT_WINDOWS.iter().map(|(m, l)| (m.to_string(), l.to_string())).collect();
    let per_page: Vec<(String, String)> =
        [10, 15, 20, 30, 50].iter().map(|n| (n.to_string(), format!("{n} a page"))).collect();
    page_for_role(
        actor.role,
        "Forum settings",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
{app_sidebar}<form method="post" action="{SETTINGS}" id="fo-settings">
<div class="section">The board</div>
<div class="card rows rise" style="--i:2">
{enabled}
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{t_key}" value="{title}" maxlength="80" placeholder="{t_def}"><span>Name</span></label>
<label class="field" style="margin:10px 0 0"><textarea name="{i_key}" rows="2" maxlength="400" placeholder=" ">{intro}</textarea><span>Welcome line, under the name</span></label></div></div>
{visibility}
{who_posts}
</div>
<div class="section">Address</div>
<div class="card padded rise" style="--i:3"><label class="ec-urlfield"><span class="ec-urlfield-label">Forums</span>
<span class="ec-urlfield-box"><span class="ec-urlfield-site">{site}/</span><input name="{b_key}" value="{base}" placeholder="forums" maxlength="80" spellcheck="false"><span class="ec-urlfield-site">/t/…</span></span></label>
<p class="muted ec-hint">An RSS feed of new topics in public forums is at <code>{rss}</code>.</p></div>
<div class="section">Posting</div>
<div class="card rows rise" style="--i:3">
{moderation}
{window}
{per_page}
{signatures}
{emails}
<div class="row"><div class="body"><label class="field" style="margin:0"><textarea name="{w_key}" rows="3" maxlength="8000" placeholder=" ">{words}</textarea><span>Blocked words — topics, posts and signatures containing them are refused (comma or one per line)</span></label></div></div>
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{n_key}" type="email" value="{notify}" maxlength="191" placeholder=" "><span>Email new reports to (optional)</span></label></div></div>
</div>
<div class="section">Guidelines</div>
<div class="card padded rise" style="--i:4"><label class="field"><textarea name="{g_key}" rows="6" maxlength="4000" placeholder=" ">{guidelines}</textarea><span>Shown beside the board and before someone starts a topic</span></label></div>
</form>"#,
            app_sidebar = crate::tools::sidebar_card("forums"),
            head = crate::tools::tool_head_back("forums", BASE, Some("fo-settings"), ""),
            tabs = tabs_for(&state, "settings", &actor).await,
            banner = flash_banner(&q),
            enabled = row("globe", if s.enabled { "green" } else { "slate" }, "Open the forums", &format!("At {}", s.paths.public_path("/forums/")), &switch(c::SETTING_ENABLED, s.enabled)),
            t_key = c::SETTING_TITLE,
            title = esc(state.settings.get_str(c::SETTING_TITLE).unwrap_or_default().trim_matches('"')),
            t_def = c::DEFAULT_TITLE,
            i_key = c::SETTING_INTRO,
            intro = esc(&s.intro),
            visibility = row("eye", "blue", "Who can read", "Each forum can be narrowed further in Structure.", &select(c::SETTING_VISIBILITY, &pairs(&[("public", "Everyone — good for search engines"), ("members", "Signed-in members only")]), &s.visibility)),
            who_posts = row("person", "purple", "Who can post", "Members sign in with their site account.", &select(c::SETTING_WHO_CAN_POST, &pairs(&[("members", "Any member, free or paid"), ("paid", "Paid and comped members only")]), &s.who_can_post)),
            site = esc(state.site_url().trim_end_matches('/')),
            b_key = c::SETTING_BASE_PATH,
            base = esc(&s.paths.base),
            rss = esc(&s.paths.public_path("/forums/rss/")),
            moderation = row("check", "amber", "New topics and replies", "Held posts wait in Queue; a forum can override this.", &select(c::SETTING_MODERATION, &moderation, s.moderation.key())),
            window = row("history", "teal", "Authors can edit and delete", "Moderators can always edit.", &select(c::SETTING_EDIT_WINDOW, &windows, &s.edit_window.to_string())),
            per_page = row("list", "slate", "Topics and posts per page", "", &select(c::SETTING_PER_PAGE, &per_page, &s.per_page.to_string())),
            signatures = row("edit", "pink", "Signatures", "A short line members can show under their posts.", &switch(c::SETTING_SIGNATURES, s.signatures)),
            emails = row("mail", "green", "Reply emails", "Members are emailed about replies and watched topics, unless they turn it off.", &switch(c::SETTING_EMAIL_REPLIES, s.email_replies)),
            w_key = c::SETTING_BLOCKED_WORDS,
            words = esc(&s.blocked_words.join(", ")),
            n_key = c::SETTING_NOTIFY_EMAIL,
            notify = esc(&s.notify_email),
            g_key = c::SETTING_GUIDELINES,
            guidelines = esc(&s.guidelines),
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn forums_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let current = forum_settings(&state);
    let Some(paths) = c::Paths::new(form.get(c::SETTING_BASE_PATH).map(String::as_str).unwrap_or(&current.paths.base))
    else {
        return flash_to(
            SETTINGS,
            "error",
            "Enter an available address of up to three parts, using letters, numbers and dashes.",
        );
    };
    if paths != current.paths && vuuut_core::admin_address::suffix(&paths.base, &state.admin_slug()).is_some() {
        return flash_to(SETTINGS, "error", "Choose an address outside the admin.");
    }
    let flag = |k: &str| form.get(k).is_some_and(|v| v == "1");
    let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
    let notify = vuuut_core::directory::clean(get(c::SETTING_NOTIFY_EMAIL), 191).to_lowercase();
    if !notify.is_empty() && !vuuut_core::directory::is_email(&notify) {
        return flash_to(SETTINGS, "error", "The report email does not look right.");
    }
    let window = get(c::SETTING_EDIT_WINDOW)
        .parse::<i64>()
        .ok()
        .filter(|w| c::EDIT_WINDOWS.iter().any(|(m, _)| m == w))
        .unwrap_or(0);
    let per = get(c::SETTING_PER_PAGE).parse::<i64>().ok().unwrap_or(20).clamp(10, 50);
    let writes = [
        (c::SETTING_ENABLED, serde_json::json!(flag(c::SETTING_ENABLED))),
        (c::SETTING_TITLE, serde_json::json!(vuuut_core::directory::clean(get(c::SETTING_TITLE), 80))),
        (c::SETTING_INTRO, serde_json::json!(vuuut_core::directory::clean(get(c::SETTING_INTRO), 400))),
        (c::SETTING_BASE_PATH, serde_json::json!(paths.base)),
        (
            c::SETTING_VISIBILITY,
            serde_json::json!(if get(c::SETTING_VISIBILITY) == "members" { "members" } else { "public" }),
        ),
        (
            c::SETTING_WHO_CAN_POST,
            serde_json::json!(if get(c::SETTING_WHO_CAN_POST) == "paid" { "paid" } else { "members" }),
        ),
        (c::SETTING_MODERATION, serde_json::json!(c::Moderation::from_key(get(c::SETTING_MODERATION)).key())),
        (c::SETTING_EDIT_WINDOW, serde_json::json!(window.to_string())),
        (c::SETTING_PER_PAGE, serde_json::json!(per.to_string())),
        (c::SETTING_SIGNATURES, serde_json::json!(flag(c::SETTING_SIGNATURES))),
        (c::SETTING_EMAIL_REPLIES, serde_json::json!(flag(c::SETTING_EMAIL_REPLIES))),
        (
            c::SETTING_BLOCKED_WORDS,
            serde_json::json!(vuuut_core::community::blocked_words(get(c::SETTING_BLOCKED_WORDS)).join(", ")),
        ),
        (c::SETTING_GUIDELINES, serde_json::json!(vuuut_core::directory::clean_text(get(c::SETTING_GUIDELINES), 4000))),
        (c::SETTING_NOTIFY_EMAIL, serde_json::json!(notify)),
    ];
    if let Err(e) = state.settings.set_many(&state.db, &writes).await {
        tracing::error!("forums: saving settings failed: {}", e.message());
        return flash_to(SETTINGS, "error", "Saving failed. Check the logs.");
    }
    crate::tools::tool_saved(&state, SETTINGS, "Forum settings saved.")
}
