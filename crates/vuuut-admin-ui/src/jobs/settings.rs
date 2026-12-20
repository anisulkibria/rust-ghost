//! Job board settings: whether the board is public and where, how it lists,
//! who may post jobs, how long a listing runs, applications and CVs,
//! notifications, salaries and alerts. Administrator and above. Saved
//! through `Settings::read`'s keys, the reader the public board uses.

use super::*;
use vuuut_core::jobs as j;

const SETTINGS: &str = "/vuuut/jobs/settings/";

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
        r#"<label class="field" style="margin:0;max-width:130px"><input name="{name}" value="{v}" placeholder=" "{extra} aria-label="{l}"><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

fn choice<T: Copy + PartialEq>(
    name: &str,
    label: &str,
    all: &[T],
    current: T,
    key: fn(T) -> &'static str,
    text: fn(T) -> &'static str,
) -> String {
    let opts: String = all
        .iter()
        .map(|x| {
            format!(
                r#"<option value="{}"{}>{}</option>"#,
                key(*x),
                if *x == current { " selected" } else { "" },
                esc(text(*x))
            )
        })
        .collect();
    format!(
        r#"<label class="field fixed" style="margin:0;min-width:220px"><select name="{name}">{opts}</select><span>{l}</span>{SELECT_CARET}</label>"#,
        l = esc(label)
    )
}

pub(crate) async fn job_settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = job_settings(&state);
    let site = state.site_url();
    page_for_role(
        actor.role,
        "Job board settings",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
{app_sidebar}<form method="post" action="{SETTINGS}" id="jb-settings">
<div class="section">The board</div>
<div class="card rows rise" style="--i:2">
{enabled}
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{t_key}" value="{title}" maxlength="60" placeholder="{t_default}"><span>Title</span></label>
<label class="field" style="margin:10px 0 0"><textarea name="{i_key}" rows="2" maxlength="400" placeholder=" ">{intro}</textarea><span>Introduction, above the search</span></label></div></div>
{per}
{salary}
{filled}
{currency}
</div>
<div class="section">Address</div>
<div class="card padded rise" style="--i:3">
<label class="ec-urlfield"><span class="ec-urlfield-label">Board</span>
<span class="ec-urlfield-box"><span class="ec-urlfield-site">{site}/</span><input name="{b_key}" value="{base}" placeholder="jobs" maxlength="80" spellcheck="false" autocomplete="off"><span class="ec-urlfield-site">/job-title/</span></span></label>
<p class="muted" style="margin:8px 0 0">Jobs, categories (…/category/design/), companies (…/company/name/), posting a job, alerts and the RSS feed all live under this address — “careers” suits a company's own site.</p>
</div>
<div class="section">Posting jobs</div>
<div class="card rows rise" style="--i:3">
{subs}
{duration}
</div>
<div class="section">Applications</div>
<div class="card rows rise" style="--i:4">
{apps}
{resume}
<div class="row"><div class="body"><label class="field" style="margin:0"><input name="{n_key}" type="email" value="{notify}" maxlength="191" placeholder=" "><span>Also send every application and job post to (besides the company)</span></label></div></div>
{candidate}
</div>
<div class="section">Job alerts</div>
<div class="card rows rise" style="--i:5">
{alerts}
</div>
</form>"#,
            app_sidebar = crate::tools::sidebar_card("jobs"),
            head = crate::tools::tool_head_back("jobs", BASE, Some("jb-settings"), ""),
            tabs = tabs_for(&state, "settings", &actor).await,
            banner = flash_banner(&q),
            enabled = row("globe", if s.enabled { "green" } else { "slate" }, "Show the job board on the site", &format!("Public address {}", s.paths.public_path("/jobs/")), &switch(j::SETTING_ENABLED, s.enabled)),
            t_key = j::SETTING_TITLE,
            title = esc(state.settings.get_str(j::SETTING_TITLE).unwrap_or_default().trim_matches('"')),
            t_default = j::DEFAULT_TITLE,
            i_key = j::SETTING_INTRO,
            intro = esc(&s.intro),
            per = row("layout", "blue", "Jobs per page", "How many the board shows at once.", &small(j::SETTING_PER_PAGE, &s.per_page.to_string(), "Show", r#" type="number" min="1" max="100""#)),
            salary = row("sell", "green", "Show salaries", "On lists, job pages, alert emails and Google for Jobs. A job can still hide its own.", &switch(j::SETTING_SHOW_SALARY, s.show_salary)),
            filled = row("check", "teal", "Take filled jobs off the board", "Off: they stay, marked Filled, closed to applications.", &switch(j::SETTING_HIDE_FILLED, s.hide_filled)),
            currency = row("sell", "amber", "Currency", "Set in Payments.", &format!(r#"<a href="/vuuut/payments/#currency">{}</a>"#, esc(&s.currency))),
            b_key = j::SETTING_BASE_PATH,
            base = esc(&s.paths.base),
            site = esc(site.trim_end_matches('/')),
            subs = row("person", "purple", "Who can post a job", "From the “Post a job” page on the board. Posts from the site never go live as featured.", &choice(j::SETTING_SUBMISSIONS, "Posting", &j::Submissions::ALL, s.submissions, j::Submissions::key, j::Submissions::label)),
            duration = row("calendar", "amber", "Listing length", "Days a new job stays on the board when no expiry date is set. 0: until it is closed.", &small(j::SETTING_DURATION, &s.duration_days.to_string(), "Days", r#" type="number" min="0" max="365""#)),
            apps = row("mail", "blue", "Apply on this site", "The application form on job pages — CV, cover letter and screening questions. Off: only email and website applications.", &switch(j::SETTING_APPLICATIONS, s.applications)),
            resume = row("import", "red", "Ask for a CV", "PDF, Word, OpenDocument or RTF, up to 5 MB, checked by content. Kept privately; staff download them here.", &choice(j::SETTING_RESUME, "CV", &j::ResumeMode::ALL, s.resume, j::ResumeMode::key, j::ResumeMode::label)),
            n_key = j::SETTING_NOTIFY_EMAIL,
            notify = esc(&s.notify_email),
            candidate = row("check", "green", "Email candidates a confirmation", "“We've got your application” as soon as they apply.", &switch(j::SETTING_CANDIDATE_EMAIL, s.candidate_email)),
            alerts = row("mail", "amber", "Job alerts", "Visitors sign up for daily or weekly emails of new jobs matching a search, confirmed by email.", &switch(j::SETTING_ALERTS, s.alerts)),
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn job_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let current = job_settings(&state);
    let Some(paths) = j::Paths::new(form.get(j::SETTING_BASE_PATH).map(String::as_str).unwrap_or(&current.paths.base))
    else {
        return flash_to(
            SETTINGS,
            "error",
            "Enter an available address of up to three parts, using letters, numbers and dashes.",
        );
    };
    if paths != current.paths {
        let admin = state.admin_slug();
        if vuuut_core::admin_address::suffix(&paths.base, &admin).is_some() {
            return flash_to(SETTINGS, "error", "Choose an address outside the admin.");
        }
    }
    let notify = vuuut_core::directory::clean(form.get(j::SETTING_NOTIFY_EMAIL).map(String::as_str).unwrap_or(""), 191);
    if !notify.is_empty() && !vuuut_core::directory::is_email(&notify) {
        return flash_to(SETTINGS, "error", "That notification address does not look right.");
    }
    let flag = |k: &str| form.get(k).is_some_and(|v| v == "1");
    let int = |k: &str, d: i64, lo: i64, hi: i64| {
        form.get(k).and_then(|v| v.trim().parse::<i64>().ok()).filter(|n| (lo..=hi).contains(n)).unwrap_or(d)
    };
    let writes = [
        (j::SETTING_ENABLED, serde_json::json!(flag(j::SETTING_ENABLED))),
        (
            j::SETTING_TITLE,
            serde_json::json!(vuuut_core::directory::clean(
                form.get(j::SETTING_TITLE).map(String::as_str).unwrap_or(""),
                60
            )),
        ),
        (
            j::SETTING_INTRO,
            serde_json::json!(vuuut_core::directory::clean(
                form.get(j::SETTING_INTRO).map(String::as_str).unwrap_or(""),
                400
            )),
        ),
        (j::SETTING_PER_PAGE, serde_json::json!(int(j::SETTING_PER_PAGE, j::DEFAULT_PER_PAGE, 1, 100))),
        (j::SETTING_BASE_PATH, serde_json::json!(paths.base)),
        (
            j::SETTING_SUBMISSIONS,
            serde_json::json!(j::Submissions::from_key(
                form.get(j::SETTING_SUBMISSIONS).map(String::as_str).unwrap_or("")
            )
            .key()),
        ),
        (j::SETTING_DURATION, serde_json::json!(int(j::SETTING_DURATION, j::DEFAULT_DURATION, 0, 365))),
        (j::SETTING_APPLICATIONS, serde_json::json!(flag(j::SETTING_APPLICATIONS))),
        (
            j::SETTING_RESUME,
            serde_json::json!(
                j::ResumeMode::from_key(form.get(j::SETTING_RESUME).map(String::as_str).unwrap_or("")).key()
            ),
        ),
        (j::SETTING_NOTIFY_EMAIL, serde_json::json!(notify)),
        (j::SETTING_CANDIDATE_EMAIL, serde_json::json!(flag(j::SETTING_CANDIDATE_EMAIL))),
        (j::SETTING_SHOW_SALARY, serde_json::json!(flag(j::SETTING_SHOW_SALARY))),
        (j::SETTING_HIDE_FILLED, serde_json::json!(flag(j::SETTING_HIDE_FILLED))),
        (j::SETTING_ALERTS, serde_json::json!(flag(j::SETTING_ALERTS))),
    ];
    if let Err(e) = state.settings.set_many(&state.db, &writes).await {
        tracing::error!("jobs: saving settings failed: {}", e.message());
        return flash_to(SETTINGS, "error", "Saving failed. Check the logs.");
    }
    crate::tools::tool_saved(&state, SETTINGS, "Job board settings saved.")
}
