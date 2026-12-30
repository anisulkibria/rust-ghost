//! IMS settings: the institute (kind, name, contact, head's message), the
//! public site (on/off, address, admissions form, results lookup, portal,
//! faculty directory), the pass mark and grade scale, notifications, and
//! how the other apps plug in. Administrator and above.

use super::*;

const SETTINGS: &str = "/vuuut/ims/settings/";

fn row(icon: &str, tint: &str, title: &str, detail: &str, control: &str) -> String {
    format!(
        r#"<div class="row" style="align-items:center"><span class="ic tint-{tint}">{ic}</span><div class="body"><span class="title">{title}</span><span class="detail">{detail}</span></div><div class="trailing dr-control">{control}</div></div>"#,
        ic = svg(icon),
        title = esc(title),
        detail = esc(detail),
    )
}

/// The other apps and tools the institute uses, each with its state.
fn integrations(state: &AppState, s: &Settings) -> String {
    let on = |k: &str| state.settings.get_str(k).map(|v| v.trim_matches('"') == "true").unwrap_or(false);
    let t = s.terms();
    let item = |icon: &str, tint: &str, title: &str, what: &str, href: &str, live: Option<bool>| {
        format!(
            r#"<a class="row" href="{href}"><span class="ic tint-{tint}">{ic}</span><div class="body"><span class="title">{title}</span><span class="sub">{what}</span></div>{chip}</a>"#,
            ic = svg(icon),
            title = esc(title),
            what = esc(what),
            chip = match live {
                Some(true) => chip("published", "On"),
                Some(false) => chip("draft", "Off"),
                None => String::new(),
            },
        )
    };
    [
        item(
            "school",
            "blue",
            "Courses (LMS)",
            &format!(
                "Link a {} to an online course; enrol a whole {} from Academics.",
                t.subject.to_lowercase(),
                t.program.to_lowercase()
            ),
            "/vuuut/lms/",
            Some(on("lms_enabled")),
        ),
        item(
            "store",
            "green",
            "Store",
            "Link a fee plan to a product; paid orders settle invoices.",
            "/vuuut/ecom/",
            Some(on("ecom_enabled")),
        ),
        item(
            "forum",
            "purple",
            "Forums",
            "Class boards and parent forums; the portal links to them.",
            "/vuuut/forums/",
            Some(on("forums_enabled")),
        ),
        item(
            "work",
            "amber",
            "Job board",
            "Careers at the institute, or placements for graduates.",
            "/vuuut/jobs/",
            Some(on("jobs_enabled")),
        ),
        item(
            "calendar",
            "teal",
            "Events",
            "Open days, sports days and admissions fairs, with tickets.",
            "/vuuut/events/",
            Some(on("events_enabled")),
        ),
        item(
            "folder",
            "pink",
            "Portfolio",
            "Student work, theses and projects.",
            "/vuuut/portfolio/",
            Some(on("portfolio_enabled")),
        ),
        item(
            "megamenu",
            "slate",
            "Mega menus",
            "About · Academics · Admissions · Campus life menus.",
            "/vuuut/navigations/mega/",
            None,
        ),
        item("carousel", "slate", "Sliders", "The homepage hero and campus galleries.", "/vuuut/sliders/", None),
        item(
            "table",
            "slate",
            "Tables",
            "Fee schedules, bus routes, exam routines in posts and pages.",
            "/vuuut/tables/",
            None,
        ),
    ]
    .concat()
}

pub(crate) async fn ims_settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let site = state.site_url();
    let stored_name = state.settings.get_str(rules::SETTING_NAME).unwrap_or_default().trim_matches('"').to_string();
    let kinds: Vec<(String, String)> =
        rules::Kind::ALL.iter().map(|k| (k.key().to_string(), k.label().to_string())).collect();
    let scale = repo::scale(&state.db, s.kind).await;
    let mut grade_rows: String = scale
        .iter()
        .map(|g| format!(
            r#"<tr><td><input name="g_letter" value="{}" maxlength="4"></td><td><input name="g_min" value="{}" type="number" min="0" max="100"></td><td><input name="g_point" value="{}" inputmode="decimal"></td><td><input name="g_remark" value="{}" maxlength="40"></td></tr>"#,
            esc(&g.letter), g.min_percent, g.point, esc(&g.remark)))
        .collect();
    for _ in 0..2 {
        grade_rows.push_str(r#"<tr><td><input name="g_letter" maxlength="4"></td><td><input name="g_min" type="number" min="0" max="100"></td><td><input name="g_point" inputmode="decimal"></td><td><input name="g_remark" maxlength="40"></td></tr>"#);
    }
    let text = |k: &str| esc(state.settings.get_str(k).unwrap_or_default().trim_matches('"'));
    let body = format!(
        r#"{head}{banner}{app_sidebar}<form method="post" action="{SETTINGS}" id="ims-settings">
<div class="section">The institute</div><div class="card padded rise" style="--i:2">
<div class="wf-two">{kind}<label class="field"><input name="{n_key}" value="{name}" maxlength="120" placeholder="{site_title}"><span>Name (blank: the site's title)</span></label></div>
{tagline}{about}<div class="wf-two">{est}{accr}</div>{addr}<div class="wf-two">{phone}{email}</div><div class="wf-two">{logo}{cover}</div></div>
<div class="section">{head_l}'s message</div><div class="card padded"><div class="wf-two">{hname}{htitle}</div>{hphoto}{hmsg}</div>
<div class="section">The website</div><div class="card rows">
{enabled}{admissions}{results}{portal}{staff}{applicant}{top}</div>
<div class="card padded" style="margin-top:12px"><label class="ec-urlfield"><span class="ec-urlfield-label">Address</span>
<span class="ec-urlfield-box"><span class="ec-urlfield-site">{site}/</span><input name="{b_key}" value="{base}" placeholder="institute" maxlength="80" spellcheck="false" autocomplete="off"><span class="ec-urlfield-site">/</span></span></label>
<p class="muted" style="margin:8px 0 0">The home page. Its {progs}, {depts}, faculty, calendar, admissions, results and portal are here too when “General pages at the top of the site” is off. “school”, “college” or “campus” all work.</p>
<label class="field" style="margin-top:12px"><input name="{notify_key}" type="email" value="{notify}" maxlength="191" placeholder=" "><span>Send new applications to (blank: the site's staff email)</span></label></div>
<div class="section">School week</div><div class="card padded"><p class="muted" style="margin:0 0 10px">Tick the days the {kind_l} is closed every week. The timetable, registers, the portal and the website follow it — {week}.</p><div class="ims-weekdays">{weekend}</div></div>
<div class="section">Results</div><div class="card padded"><label class="field" style="max-width:220px"><input name="{pass_key}" type="number" min="1" max="100" value="{pass}"><span>Pass mark, % of a subject</span></label>
<table class="ec-table ims-grades"><thead><tr><th>Grade</th><th>From %</th><th>Point</th><th>Remark</th></tr></thead><tbody>{grade_rows}</tbody></table>
<p class="muted" style="margin:8px 0 0">Highest first. Leave a row's grade blank to remove it; clear every row to go back to the default scale for a {kind_l}.</p></div>
</form>
<div class="section">Works with</div><div class="card rows">{integrations}</div>
<p class="muted" style="margin-top:12px">Themes show the institute with <code>{{{{#get "ims_programs"}}}}</code>, <code>ims_departments</code>, <code>ims_staff</code> and <code>ims_calendar</code>, and templates in an <code>ims/</code> folder. Notices come from Tools → Notice board: <code>{{{{#get "notices"}}}}</code>.</p>"#,
        app_sidebar = crate::tools::sidebar_card("ims"),
        head = head(Some("ims-settings"), ""),
        banner = flash_banner(&q),
        kind = select(rules::SETTING_TYPE, "Kind of institute", &kinds, s.kind.key(), None, true),
        n_key = rules::SETTING_NAME,
        name = esc(&stored_name),
        site_title = esc(state.settings.get_str("title").unwrap_or_default().trim_matches('"')),
        tagline = input(rules::SETTING_TAGLINE, "Motto or tagline", &s.tagline, r#" maxlength="160""#),
        about = textarea(rules::SETTING_ABOUT, "About the institute", &s.about, 5, 4000),
        est = input(rules::SETTING_ESTABLISHED, "Established (year)", &s.established, r#" maxlength="20""#),
        accr =
            input(rules::SETTING_ACCREDITATION, "Affiliation / accreditation", &s.accreditation, r#" maxlength="200""#),
        addr = input(rules::SETTING_ADDRESS, "Address", &s.address, r#" maxlength="300""#),
        phone = input(rules::SETTING_PHONE, "Phone", &s.phone, r#" maxlength="40""#),
        email = input(rules::SETTING_EMAIL, "Email", &s.email, r#" type="email" maxlength="191""#),
        logo = input(rules::SETTING_LOGO, "Crest / logo address", &s.logo, r#" maxlength="500""#),
        cover = input(rules::SETTING_COVER, "Campus photo address", &s.cover, r#" maxlength="500""#),
        head_l = esc(s.terms().head),
        hname = input(rules::SETTING_HEAD_NAME, "Name", &s.head_name, r#" maxlength="120""#),
        htitle = input(
            rules::SETTING_HEAD_TITLE,
            &format!("Title (blank: {})", s.terms().head),
            &s.head_title,
            r#" maxlength="80""#
        ),
        hphoto = input(rules::SETTING_HEAD_PHOTO, "Photo address", &s.head_photo, r#" maxlength="500""#),
        hmsg = textarea(rules::SETTING_HEAD_MESSAGE, "Message", &s.head_message, 6, 4000),
        enabled = row(
            "globe",
            if s.enabled { "green" } else { "slate" },
            "Show the institute on the site",
            &format!("Public address {}", s.paths.public_path("/institute/")),
            &switch(rules::SETTING_ENABLED, s.enabled)
        ),
        admissions = row(
            "inbox",
            "blue",
            "Apply online",
            "The admission form, for programs with admissions open. Applicants get a reference to check their status.",
            &switch(rules::SETTING_ADMISSIONS, s.admissions)
        ),
        results = row(
            "list",
            "purple",
            "Result lookup",
            "Anyone with an admission number and date of birth sees published results.",
            &switch(rules::SETTING_RESULTS, s.results)
        ),
        portal = row(
            "person",
            "teal",
            "Student & guardian portal",
            "Signed-in members see their own attendance, results, timetable, fees and notices.",
            &switch(rules::SETTING_PORTAL, s.portal)
        ),
        staff = row(
            "group",
            "amber",
            "Faculty directory",
            "Listed staff, by department.",
            &switch(rules::SETTING_SHOW_STAFF, s.show_staff)
        ),
        applicant = row(
            "mail",
            "green",
            "Email applicants",
            "A confirmation with their reference, and the decision when it is made.",
            &switch(rules::SETTING_APPLICANT_EMAIL, s.applicant_email)
        ),
        site = esc(site.trim_end_matches('/')),
        b_key = rules::SETTING_BASE_PATH,
        base = esc(&s.paths.base),
        top = crate::top_pages::row(&state, &rules::TOP_PAGES, &s.paths.base),
        progs = esc(&s.terms().programs.to_lowercase()),
        depts = esc(&s.terms().departments.to_lowercase()),
        notify_key = rules::SETTING_NOTIFY_EMAIL,
        notify = text(rules::SETTING_NOTIFY_EMAIL),
        pass_key = rules::SETTING_PASS_PERCENT,
        pass = s.pass_percent,
        kind_l = esc(&s.kind.label().to_lowercase()),
        integrations = integrations(&state, &s),
        week = esc(&if s.weekend.is_empty() {
            "open every day".to_string()
        } else {
            format!("open {}, closed {}", s.school_week_label(), s.weekend_label())
        }),
        weekend = rules::DAYS
            .iter()
            .map(|(n, l, _)| checkbox(&format!("weekend_{n}"), l, s.weekend.contains(n)))
            .collect::<String>(),
    );
    screen(&actor, "Institute settings", body)
}

pub(crate) async fn ims_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let get = |k: &str| f.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or_default();
    let all = |k: &str| f.iter().filter(|(x, _)| x == k).map(|(_, v)| v.clone()).collect::<Vec<_>>();
    let current = ims_settings(&state);
    let Some(paths) = rules::Paths::new(&get(rules::SETTING_BASE_PATH)) else {
        return flash_to(
            SETTINGS,
            "error",
            "Enter an available address of up to three parts, using letters, numbers and dashes.",
        );
    };
    if paths.base != current.paths.base && vuuut_core::admin_address::suffix(&paths.base, &state.admin_slug()).is_some()
    {
        return flash_to(SETTINGS, "error", "Choose an address outside the admin.");
    }
    for k in [rules::SETTING_EMAIL, rules::SETTING_NOTIFY_EMAIL] {
        let v = get(k);
        if !v.trim().is_empty() && rules::clean_email(&v).is_empty() {
            return flash_to(SETTINGS, "error", "One of the emails does not look right.");
        }
    }
    // the school week: at least one day must stay open
    let off: Vec<i64> = (1..=7).filter(|d| get(&format!("weekend_{d}")) == "1").collect();
    if off.len() == 7 {
        return flash_to(SETTINGS, "error", "Leave at least one day of the week open.");
    }
    let weekend = rules::weekend_value(&off);
    // the grade scale
    let (letters, mins, points, remarks) = (all("g_letter"), all("g_min"), all("g_point"), all("g_remark"));
    let mut grades: Vec<vuuut_core::ims::Grade> = Vec::new();
    for (i, l) in letters.iter().enumerate() {
        let letter = vuuut_core::directory::clean(l, 4);
        if letter.is_empty() {
            continue;
        }
        let Some(min) = mins.get(i).and_then(|v| v.trim().parse::<i64>().ok()).filter(|n| (0..=100).contains(n)) else {
            return flash_to(SETTINGS, "error", "Each grade needs a starting percentage from 0 to 100.");
        };
        let point = points
            .get(i)
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|p| (0.0..=10.0).contains(p))
            .unwrap_or(0.0);
        grades.push(vuuut_core::ims::Grade {
            letter,
            min_percent: min,
            point,
            remark: vuuut_core::directory::clean(remarks.get(i).map(String::as_str).unwrap_or(""), 40),
        });
    }
    grades.sort_by_key(|a| std::cmp::Reverse(a.min_percent));
    grades.dedup_by(|a, b| a.min_percent == b.min_percent);
    let default = vuuut_core::ims::default_scale(rules::Kind::from_key(&get(rules::SETTING_TYPE)));
    let to_store: Vec<vuuut_core::ims::Grade> = if grades == default { Vec::new() } else { grades };
    if let Err(e) = repo::save_scale(&state.db, &to_store).await {
        tracing::error!("ims: saving the grade scale failed: {}", e.message());
        return flash_to(SETTINGS, "error", "Saving failed. Check the logs.");
    }

    let flag = |k: &str| get(k) == "1";
    let clean = |k: &str, max: usize| vuuut_core::directory::clean(&get(k), max);
    let writes = [
        (rules::SETTING_ENABLED, serde_json::json!(flag(rules::SETTING_ENABLED))),
        (rules::SETTING_TYPE, serde_json::json!(rules::Kind::from_key(&get(rules::SETTING_TYPE)).key())),
        (rules::SETTING_NAME, serde_json::json!(clean(rules::SETTING_NAME, 120))),
        (rules::SETTING_TAGLINE, serde_json::json!(clean(rules::SETTING_TAGLINE, 160))),
        (rules::SETTING_ABOUT, serde_json::json!(vuuut_core::directory::clean_text(&get(rules::SETTING_ABOUT), 4000))),
        (rules::SETTING_LOGO, serde_json::json!(rules::safe_url(&get(rules::SETTING_LOGO)))),
        (rules::SETTING_COVER, serde_json::json!(rules::safe_url(&get(rules::SETTING_COVER)))),
        (rules::SETTING_ESTABLISHED, serde_json::json!(clean(rules::SETTING_ESTABLISHED, 20))),
        (rules::SETTING_ACCREDITATION, serde_json::json!(clean(rules::SETTING_ACCREDITATION, 200))),
        (rules::SETTING_ADDRESS, serde_json::json!(clean(rules::SETTING_ADDRESS, 300))),
        (rules::SETTING_PHONE, serde_json::json!(rules::clean_phone(&get(rules::SETTING_PHONE)))),
        (rules::SETTING_EMAIL, serde_json::json!(rules::clean_email(&get(rules::SETTING_EMAIL)))),
        (rules::SETTING_HEAD_NAME, serde_json::json!(clean(rules::SETTING_HEAD_NAME, 120))),
        (rules::SETTING_HEAD_TITLE, serde_json::json!(clean(rules::SETTING_HEAD_TITLE, 80))),
        (rules::SETTING_HEAD_PHOTO, serde_json::json!(rules::safe_url(&get(rules::SETTING_HEAD_PHOTO)))),
        (
            rules::SETTING_HEAD_MESSAGE,
            serde_json::json!(vuuut_core::directory::clean_text(&get(rules::SETTING_HEAD_MESSAGE), 4000)),
        ),
        (rules::SETTING_BASE_PATH, serde_json::json!(paths.base)),
        (
            rules::SETTING_TOP_PAGES,
            crate::top_pages::chosen(&state, &rules::TOP_PAGES, |k| f.iter().any(|(n, _)| n == k)),
        ),
        (rules::SETTING_ADMISSIONS, serde_json::json!(flag(rules::SETTING_ADMISSIONS))),
        (rules::SETTING_RESULTS, serde_json::json!(flag(rules::SETTING_RESULTS))),
        (rules::SETTING_PORTAL, serde_json::json!(flag(rules::SETTING_PORTAL))),
        (rules::SETTING_SHOW_STAFF, serde_json::json!(flag(rules::SETTING_SHOW_STAFF))),
        (
            rules::SETTING_PASS_PERCENT,
            serde_json::json!(get(rules::SETTING_PASS_PERCENT)
                .trim()
                .parse::<i64>()
                .map(|n| n.clamp(1, 100))
                .unwrap_or(rules::DEFAULT_PASS)),
        ),
        (rules::SETTING_NOTIFY_EMAIL, serde_json::json!(rules::clean_email(&get(rules::SETTING_NOTIFY_EMAIL)))),
        (rules::SETTING_APPLICANT_EMAIL, serde_json::json!(flag(rules::SETTING_APPLICANT_EMAIL))),
        (rules::SETTING_WEEKEND, serde_json::json!(weekend)),
    ];
    if let Err(e) = state.settings.set_many(&state.db, &writes).await {
        tracing::error!("ims: saving settings failed: {}", e.message());
        return flash_to(SETTINGS, "error", "Saving failed. Check the logs.");
    }
    crate::tools::tool_saved(&state, SETTINGS, "Institute settings saved.")
}
