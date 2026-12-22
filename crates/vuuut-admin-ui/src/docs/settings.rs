//! Docs & Updates settings: whether the app is on the site, what readers can
//! tell you, and what is kept of their searches. Administrator and above.

use super::*;

const SETTINGS: &str = "/vuuut/docs/settings/";

pub(crate) async fn docs_settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = vuuut_api::docs::settings(&state);
    let where_to: Vec<String> =
        all_spaces(&state).await.iter().filter(|x| x.visible).map(|x| format!("/{}/", x.path)).collect();
    let body = format!(
        r#"{head}{banner}{sidebar}<form method="post" action="{SETTINGS}" id="dc-settings">
<div class="section">On the site</div><div class="card rows rise" style="--i:2">{enabled}</div>
<p class="muted">Each space has its own address, readers and introduction in <a href="/vuuut/docs/spaces/">Spaces</a>.</p>
<div class="section">Readers</div><div class="card rows rise" style="--i:3">{feedback}
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{n_key}" type="email" value="{notify}" maxlength="191" placeholder=" "><span>Email what readers write to</span></label></div></div>
{log}</div></form>"#,
        head = crate::tools::tool_head("docs", Some("dc-settings"), ""),
        banner = flash_banner(&q),
        sidebar = crate::tools::sidebar_card("docs"),
        enabled = row(
            "globe",
            if s.enabled { "green" } else { "slate" },
            "Show Docs & Updates on the site",
            &if where_to.is_empty() { "No space is shown yet.".into() } else { format!("At {}", where_to.join(", ")) },
            &switch(rules::SETTING_ENABLED, s.enabled)
        ),
        feedback = row(
            "check",
            "teal",
            "Ask “Was this helpful?”",
            "Under every page of documentation and every answer.",
            &switch(rules::SETTING_FEEDBACK, s.feedback)
        ),
        n_key = rules::SETTING_NOTIFY_EMAIL,
        notify = esc(&s.notify_email),
        log = row(
            "search",
            "blue",
            "Keep what readers search for",
            &format!(
                "The words and how many pages they found, for {} days. Never who searched.",
                rules::SEARCH_LOG_DAYS
            ),
            &switch(rules::SETTING_LOG_SEARCHES, s.log_searches)
        ),
    );
    screen(&actor, "Docs & Updates settings", body)
}

pub(crate) async fn docs_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let email = vuuut_core::directory::clean(f.get(rules::SETTING_NOTIFY_EMAIL).map(String::as_str).unwrap_or(""), 191);
    if !email.is_empty() && !vuuut_core::directory::is_email(&email) {
        return flash_to(SETTINGS, "error", "That email address does not look right.");
    }
    let flag = |k: &str| serde_json::json!(f.get(k).is_some_and(|v| v == "1"));
    let writes = [
        (rules::SETTING_ENABLED, flag(rules::SETTING_ENABLED)),
        (rules::SETTING_FEEDBACK, flag(rules::SETTING_FEEDBACK)),
        (rules::SETTING_LOG_SEARCHES, flag(rules::SETTING_LOG_SEARCHES)),
        (rules::SETTING_NOTIFY_EMAIL, serde_json::json!(email)),
    ];
    if let Err(e) = state.settings.set_many(&state.db, &writes).await {
        tracing::error!("docs: saving settings failed: {}", e.message());
        return flash_to(SETTINGS, "error", "Saving failed. Check the logs.");
    }
    crate::tools::tool_saved(&state, SETTINGS, "Settings saved.")
}
