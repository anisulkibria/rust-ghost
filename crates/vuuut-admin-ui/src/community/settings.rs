//! Community settings, Administrator only: whether it is open and where,
//! who can read and who can join, moderation, who starts groups, private
//! messages, blocked words, the profile fields members fill in, the
//! guidelines shown on joining, and where reports are emailed.

use super::*;
use vuuut_core::community as c;

const SETTINGS: &str = "/vuuut/networks/settings/";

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

fn select(name: &str, opts: &[(&str, &str)], current: &str) -> String {
    let o: String = opts
        .iter()
        .map(|(v, l)| {
            format!(
                r#"<option value="{v}"{s}>{l}</option>"#,
                s = if *v == current { " selected" } else { "" },
                l = esc(l)
            )
        })
        .collect();
    format!(
        r#"<label class="field fixed" style="margin:0;min-width:260px"><select name="{name}">{o}</select>{SELECT_CARET}</label>"#
    )
}

pub(crate) async fn community_settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = community_settings(&state);
    let moderation: Vec<(&str, &str)> = c::Moderation::ALL.iter().map(|m| (m.key(), m.label())).collect();
    page_for_role(
        actor.role,
        "Community settings",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
{app_sidebar}<form method="post" action="{SETTINGS}" id="cm-settings">
<div class="section">The community</div>
<div class="card rows rise" style="--i:2">
{enabled}
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{t_key}" value="{title}" maxlength="80" placeholder="{t_def}"><span>Name</span></label>
<label class="field" style="margin:10px 0 0"><textarea name="{i_key}" rows="2" maxlength="400" placeholder=" ">{intro}</textarea><span>Welcome line, above the feed</span></label></div></div>
{visibility}
{join}
</div>
<div class="section">Address</div>
<div class="card padded rise" style="--i:3"><label class="ec-urlfield"><span class="ec-urlfield-label">Community</span>
<span class="ec-urlfield-box"><span class="ec-urlfield-site">{site}/</span><input name="{b_key}" value="{base}" placeholder="network" maxlength="80" spellcheck="false"><span class="ec-urlfield-site">/members/…</span></span></label></div>
<div class="section">Moderation</div>
<div class="card rows rise" style="--i:3">
{moderation}
{groups}
{messaging}
<div class="row"><div class="body"><label class="field" style="margin:0"><textarea name="{w_key}" rows="3" maxlength="8000" placeholder=" ">{words}</textarea><span>Blocked words — posts and messages containing them are refused (comma or one per line)</span></label></div></div>
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{n_key}" type="email" value="{notify}" maxlength="191" placeholder=" "><span>Email new reports to (optional)</span></label></div></div>
</div>
<div class="section">Profiles</div>
<div class="card padded rise" style="--i:4"><label class="field"><textarea name="{f_key}" rows="5" maxlength="4000" placeholder=" ">{fields}</textarea><span>Extra profile fields, one per line</span></label>
<p class="muted ec-hint">A plain line is a text answer (<code>Company</code>); <code>Role: Designer, Engineer, Other</code> is a choice; <code>Portfolio (link)</code> is a web address. Up to 12.</p></div>
<div class="section">Guidelines</div>
<div class="card padded rise" style="--i:4"><label class="field"><textarea name="{g_key}" rows="6" maxlength="4000" placeholder=" ">{guidelines}</textarea><span>Shown when someone joins, and beside the feed</span></label></div>
</form>"#,
            app_sidebar = crate::tools::sidebar_card("communities"),
            head = crate::tools::tool_head_back("communities", BASE, Some("cm-settings"), ""),
            tabs = tabs_for(&state, "settings", &actor).await,
            banner = flash_banner(&q),
            enabled = row("globe", if s.enabled { "green" } else { "slate" }, "Open the community", &format!("At {}", s.paths.public_path("/community/")), &switch(c::SETTING_ENABLED, s.enabled)),
            t_key = c::SETTING_TITLE,
            title = esc(state.settings.get_str(c::SETTING_TITLE).unwrap_or_default().trim_matches('"')),
            t_def = c::DEFAULT_TITLE,
            i_key = c::SETTING_INTRO,
            intro = esc(&s.intro),
            visibility = row("eye", "blue", "Who can read it", "Posting always needs a signed-in member with a profile.", &select(c::SETTING_VISIBILITY, &[("public", "Everyone — good for discovery"), ("members", "Signed-in members only")], &s.visibility)),
            join = row("person", "purple", "Who can join", "Members join with their site account.", &select(c::SETTING_WHO_CAN_JOIN, &[("members", "Any member, free or paid"), ("paid", "Paid and comped members only")], &s.who_can_join)),
            site = esc(state.site_url().trim_end_matches('/')),
            b_key = c::SETTING_BASE_PATH,
            base = esc(&s.paths.base),
            moderation = row("check", "amber", "New posts and comments", "Held posts wait in Activity → Awaiting approval.", &select(c::SETTING_MODERATION, &moderation, s.moderation.key())),
            groups = row("group", "teal", "Who can start groups", "Group owners run their own groups; staff can step in here.", &select(c::SETTING_GROUP_CREATION, &[("members", "Any community member"), ("staff", "Only the site's team")], &s.group_creation)),
            messaging = row("mail", "pink", "Private messages", "Members choose who may write to them; blocks always apply.", &switch(c::SETTING_MESSAGING, s.messaging)),
            w_key = c::SETTING_BLOCKED_WORDS,
            words = esc(&s.blocked_words.join(", ")),
            n_key = c::SETTING_NOTIFY_EMAIL,
            notify = esc(&s.notify_email),
            f_key = c::SETTING_PROFILE_FIELDS,
            fields = esc(&c::profile_fields_to_lines(&s.profile_fields)),
            g_key = c::SETTING_GUIDELINES,
            guidelines = esc(&s.guidelines),
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn community_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let current = community_settings(&state);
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
    let fields = c::profile_fields_from_lines(get(c::SETTING_PROFILE_FIELDS));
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
            c::SETTING_WHO_CAN_JOIN,
            serde_json::json!(if get(c::SETTING_WHO_CAN_JOIN) == "paid" { "paid" } else { "members" }),
        ),
        (c::SETTING_MODERATION, serde_json::json!(c::Moderation::from_key(get(c::SETTING_MODERATION)).key())),
        (
            c::SETTING_GROUP_CREATION,
            serde_json::json!(if get(c::SETTING_GROUP_CREATION) == "staff" { "staff" } else { "members" }),
        ),
        (c::SETTING_MESSAGING, serde_json::json!(flag(c::SETTING_MESSAGING))),
        (c::SETTING_BLOCKED_WORDS, serde_json::json!(c::blocked_words(get(c::SETTING_BLOCKED_WORDS)).join(", "))),
        (
            c::SETTING_PROFILE_FIELDS,
            serde_json::json!(if fields.is_empty() {
                String::new()
            } else {
                serde_json::to_string(&fields).unwrap_or_default()
            }),
        ),
        (c::SETTING_GUIDELINES, serde_json::json!(vuuut_core::directory::clean_text(get(c::SETTING_GUIDELINES), 4000))),
        (c::SETTING_NOTIFY_EMAIL, serde_json::json!(notify)),
    ];
    if let Err(e) = state.settings.set_many(&state.db, &writes).await {
        tracing::error!("community: saving settings failed: {}", e.message());
        return flash_to(SETTINGS, "error", "Saving failed. Check the logs.");
    }
    crate::tools::tool_saved(&state, SETTINGS, "Community settings saved.")
}
