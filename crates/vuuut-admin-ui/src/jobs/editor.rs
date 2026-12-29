//! The job editor: the same two-column editor as a property, a store
//! product or a course. Down the middle: the title and the description in
//! Koenig, then cards for the role (type, workplace, level, openings), the
//! location, the salary, skills and benefits, how to apply with the
//! screening questions, and the search-engine listing. Down the side:
//! status and dates, organisation (company, category), the person who sent
//! it in, numbers and actions.
//!
//! The form posts without a script. `ecom-editor.js` adds the Koenig canvas,
//! the search preview and "Unsaved changes"; `jobs-editor.js` shows only the
//! fields the chosen way of applying needs, and the remote-region field only
//! for remote jobs. Neither is the authority: `JobInput::from_form` rebuilds
//! everything that arrives.

use super::*;
use vuuut_core::jobs::{ApplyMethod, Workplace};

fn field(name: &str, label: &str, value: &str, kind: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input type="{kind}" name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

fn area(name: &str, label: &str, value: &str, rows: u8, extra: &str) -> String {
    format!(
        r#"<label class="field"><textarea name="{name}" rows="{rows}" placeholder=" "{extra}>{v}</textarea><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

fn card(title: &str, icon: &str, tint: &str, body: &str, id: &str) -> String {
    format!(
        r#"<section class="card padded ec-card" id="{id}"><h2 class="ec-card-title"><span class="ic tint-{tint}">{ic}</span>{t}</h2>{body}</section>"#,
        ic = svg(icon),
        t = esc(title)
    )
}

fn check(name: &str, value: &str, label: &str, on: bool) -> String {
    format!(
        r#"<label class="ec-check"><input type="checkbox" name="{name}" value="{v}"{c}> {l}</label>"#,
        v = esc(value),
        c = if on { " checked" } else { "" },
        l = esc(label)
    )
}

fn select(name: &str, label: &str, opts: &[(String, String)], current: &str) -> String {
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
        r#"<label class="field fixed"><select name="{name}">{o}</select><span>{l}</span>{SELECT_CARET}</label>"#,
        l = esc(label)
    )
}

fn money(cents: i64) -> String {
    if cents <= 0 {
        String::new()
    } else if cents % 100 == 0 {
        (cents / 100).to_string()
    } else {
        format!("{}.{:02}", cents / 100, cents % 100)
    }
}

pub(crate) async fn listing_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    editor(&state, &actor, None, &q).await
}

pub(crate) async fn listing_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !vuuut_core::ids::is_objectid(&id) {
        return not_found_page_for(actor.role, &actor.user, "That job could not be found.");
    }
    let Some(j) = repo::find(&state.db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That job could not be found.");
    };
    editor(&state, &actor, Some(j), &q).await
}

async fn editor(state: &AppState, actor: &Actor, j: Option<repo::Job>, q: &HashMap<String, String>) -> Response {
    let s = job_settings(state);
    let today = today();
    let companies = repo::companies(&state.db, false).await;
    let categories = repo::categories(&state.db).await;
    let get = |f: fn(&repo::Job) -> &str| j.as_ref().map(f).unwrap_or("").to_string();
    let n = |f: fn(&repo::Job) -> i64| j.as_ref().map(f).unwrap_or(0);
    let status = Status::from_key(j.as_ref().map(|j| j.status.as_str()).unwrap_or("draft"));
    let workplace = j.as_ref().map(|j| j.workplace()).unwrap_or(Workplace::Onsite);
    let method = j.as_ref().map(|j| j.apply_method()).unwrap_or(ApplyMethod::Form);
    let action = match &j {
        Some(j) => format!("{LISTINGS}{}/", esc(&j.id)),
        None => format!("{LISTINGS}new/"),
    };
    // A company can be preselected from its page: /listings/new/?company=…
    let preset_company =
        q.get("company").filter(|c| companies.iter().any(|x| &x.id == *c)).cloned().unwrap_or_default();

    let lexical = get(|j| &j.description_lexical);
    let legacy_html = j.as_ref().map(|j| j.description_markup()).unwrap_or_default();
    let initial = if !lexical.trim().is_empty() {
        Some(lexical)
    } else {
        vuuut_render::lexical::wrap_existing(Some(""), Some(&legacy_html))
    };
    let initial = initial.map(|x| vuuut_core::url::base_assets(&vuuut_core::url::unbase_assets(&x)));
    let config = serde_json::json!({
        "lexical": initial,
        "placeholder": "About the role, what they'll do, who you're looking for, how you work…",
        "siteUrl": state.site_url(),
        "siteTitle": state.settings.get_str("title").unwrap_or_default(),
        "siteDescription": state.settings.get_str("description").unwrap_or_default(),
        "membersEnabled": false,
        "stripeEnabled": false,
        "basePath": vuuut_core::url::subdir(),
        "unsplash": serde_json::Value::Null,
        "pinturaConfig": serde_json::Value::Null,
    });

    // The role.
    let chosen_types = j.as_ref().map(|j| j.type_keys()).unwrap_or_else(|| vec!["full_time"]);
    let workplaces: String = Workplace::ALL
        .iter()
        .map(|w| format!(r#"<label class="dr-kind jb-kind"><input type="radio" name="workplace" value="{k}"{c}><b>{l}</b></label>"#, k = w.key(), c = if *w == workplace { " checked" } else { "" }, l = w.label()))
        .collect();
    let levels: Vec<(String, String)> = rules::EXPERIENCE.iter().map(|(k, l)| (k.to_string(), l.to_string())).collect();
    let role = format!(
        r#"<div class="ec-sublabel">Job type</div><div class="dr-checks jb-checks">{types}</div>
<div class="ec-sublabel">Where the work is done</div><div class="pr-kinds jb-kinds">{workplaces}</div>
<div class="ec-grid2">{level}{positions}</div>"#,
        types = rules::JOB_TYPES
            .iter()
            .map(|t| check("job_type", t.0, t.1, chosen_types.contains(&t.0)))
            .collect::<String>(),
        level = select("experience", "Level", &levels, &get(|j| &j.experience)),
        positions =
            field("positions", "Openings", &n(|j| j.positions).max(1).to_string(), "number", r#" min="1" max="999""#),
    );

    let location = format!(
        r#"<div class="pr-grid3">{city}{region}{country}</div>
<div class="jb-only-remote">{remote}</div>
<p class="muted ec-hint">For a remote job, the city and country are where the company is (or leave them blank); “Remote from” says where candidates may live.</p>"#,
        city = field("city", "City", &get(|j| &j.city), "text", r#" maxlength="80""#),
        region = field("region", "State / region", &get(|j| &j.region), "text", r#" maxlength="80""#),
        country = field("country", "Country", &get(|j| &j.country), "text", r#" maxlength="60""#),
        remote = field(
            "remote_region",
            "Remote from — e.g. Europe, US time zones, anywhere",
            &get(|j| &j.remote_region),
            "text",
            r#" maxlength="120""#
        ),
    );

    let periods: Vec<(String, String)> =
        rules::SALARY_PERIODS.iter().map(|p| (p.0.to_string(), format!("Per {}", p.0))).collect();
    let salary = format!(
        r#"<div class="pr-grid3">{min}{max}{period}</div>{hidden}
<p class="muted ec-hint">In {cur} (set in Payments). Give a range, a floor or a ceiling — or leave both blank. Listings with a salary get more applications, and Google for Jobs shows it.</p>"#,
        min = field("salary_min", "From", &money(n(|j| j.salary_min_cents)), "text", r#" inputmode="decimal""#),
        max = field("salary_max", "To", &money(n(|j| j.salary_max_cents)), "text", r#" inputmode="decimal""#),
        period = select("salary_period", "Per", &periods, &{
            let p = get(|j| &j.salary_period);
            if p.is_empty() {
                "year".into()
            } else {
                p
            }
        }),
        hidden = check("salary_hidden", "1", "Don't show the salary on the site", n(|j| j.salary_hidden) != 0),
        cur = esc(&s.currency),
    );

    let skills = format!(
        "{skills}{benefits}",
        skills = field(
            "skills",
            "Skills — comma-separated (e.g. interface design, user research, prototyping)",
            &get(|j| &j.skills),
            "text",
            r#" maxlength="400""#
        ),
        benefits = area(
            "benefits",
            "Benefits — one per line (e.g. 30 days' holiday, Private health cover)",
            &get(|j| &j.benefits),
            4,
            r#" maxlength="4000""#
        ),
    );

    let methods: String = ApplyMethod::ALL
        .iter()
        .map(|m| format!(r#"<label class="dr-kind jb-kind"><input type="radio" name="apply_method" value="{k}"{c}><b>{l}</b></label>"#, k = m.key(), c = if *m == method { " checked" } else { "" }, l = esc(m.label())))
        .collect();
    let apply = format!(
        r#"<div class="jb-methods">{methods}</div>
<div class="jb-only-email">{email}</div><div class="jb-only-url">{url}</div>
<div class="jb-only-form">{questions}<p class="muted ec-hint">Up to {max} questions, one per line. Candidates must answer each; their answers sit beside their CV in Applications.{cv}</p></div>"#,
        email =
            field("apply_email", "Email applications go to", &get(|j| &j.apply_email), "email", r#" maxlength="191""#),
        url = field(
            "apply_url",
            "Application page on your site",
            &get(|j| &j.apply_url),
            "url",
            r#" maxlength="500" placeholder="https://""#
        ),
        questions =
            area("questions", "Screening questions — one per line", &get(|j| &j.questions), 4, r#" maxlength="4000""#),
        max = rules::MAX_QUESTIONS,
        cv = match s.resume {
            rules::ResumeMode::Required => " A CV is required (Settings).",
            rules::ResumeMode::Optional => " A CV is optional (Settings).",
            rules::ResumeMode::Off => " CVs are switched off (Settings).",
        },
    );

    let seo = format!(
        r#"<div class="ec-serp"><span class="ec-serp-url" id="ec-serp-url">{site}{prefix}<b>{slug}</b>/</span><span class="ec-serp-title" id="ec-serp-title">{st}</span><span class="ec-serp-desc" id="ec-serp-desc">{sd}</span></div>
{t}{d}{h}{kw}"#,
        site = esc(state.site_url().trim_end_matches('/')),
        prefix = esc(&s.paths.public_path("/jobs/")),
        slug = esc(&get(|j| &j.slug)),
        st = esc(&{
            let t = get(|j| &j.seo_title);
            if t.is_empty() {
                get(|j| &j.title)
            } else {
                t
            }
        }),
        sd = esc(&{
            let d = get(|j| &j.seo_description);
            if d.is_empty() {
                get(|j| &j.summary)
            } else {
                d
            }
        }),
        t = field("seo_title", "Page title", &get(|j| &j.seo_title), "text", r#" maxlength="70" id="ec-seo-title""#),
        d = area(
            "seo_description",
            "Meta description",
            &get(|j| &j.seo_description),
            2,
            r#" maxlength="320" id="ec-seo-desc""#
        ),
        h = field(
            "slug",
            "Address on the site",
            &get(|j| &j.slug),
            "text",
            r#" maxlength="100" pattern="[\p{L}\p{M}\p{N}\-]*" id="ec-handle""#
        ),
        kw = field("keywords", "Keywords for search (not shown)", &get(|j| &j.keywords), "text", r#" maxlength="200""#),
    );

    // Side: status and dates.
    let status_opts: Vec<(String, String)> =
        Status::ALL.iter().map(|x| (x.key().to_string(), x.label().to_string())).collect();
    let view = j
        .as_ref()
        .filter(|j| j.is_live(&today) && s.enabled)
        .map(|j| {
            format!(
                r#"<a class="btn text small" href="{}" target="_blank" rel="noopener">{} View on the site</a>"#,
                public_href(&s, &format!("/jobs/{}/", j.slug)),
                svg("open")
            )
        })
        .unwrap_or_default();
    let expired_note = j.as_ref().filter(|j| j.is_published() && j.is_expired(&today)).map(|_| {
        r#"<div class="banner warn" style="margin:0 0 12px">This job has expired and is off the board. Set a new expiry date, or use Renew.</div>"#.to_string()
    }).unwrap_or_default();
    let quick = match &j {
        Some(job) if job.status == "pending" => format!(
            r#"<div class="jb-quick"><button class="btn small" type="submit" form="jb-approve">{} Approve &amp; publish</button><button class="btn tonal small" type="submit" form="jb-reject">Reject</button></div>"#,
            svg("check")
        ),
        Some(job) if job.is_published() => format!(
            r#"<div class="jb-quick"><button class="btn tonal small" type="submit" form="jb-filled">{}</button>{renew}</div>"#,
            if job.is_filled() { "Reopen" } else { "Mark as filled" },
            renew = if job.is_expired(&today)
                || job.expires_at.as_str() <= rules::date_after(&today, 7).as_str() && !job.expires_at.is_empty()
            {
                r#"<button class="btn tonal small" type="submit" form="jb-renew">Renew</button>"#
            } else {
                ""
            },
        ),
        _ => String::new(),
    };
    let status_card = card(
        "Status",
        "eye",
        "green",
        &format!(
            r#"{chips}{expired_note}{sel}{deadline}{expires}<p class="muted ec-hint">Applications close after the closing date; the job leaves the board after the expiry date. Blank expiry: {days} days from today.</p>{feat}{filled}{quick}{view}"#,
            chips = j
                .as_ref()
                .map(|job| {
                    let (k, l) = status_chip(job, &today);
                    format!(r#"<p style="margin:0 0 10px"><span class="chip {k}">{l}</span></p>"#)
                })
                .unwrap_or_default(),
            sel = select("status", "Status", &status_opts, status.key()),
            deadline = field("deadline", "Closing date for applications", &get(|j| &j.deadline), "date", ""),
            expires = field("expires_at", "Listing expires", &get(|j| &j.expires_at), "date", ""),
            days = if s.duration_days > 0 { s.duration_days } else { rules::DEFAULT_DURATION },
            feat = check("featured", "1", "Featured — shown first and highlighted", n(|j| j.featured) != 0),
            filled = check(
                "filled",
                "1",
                "Position filled — stays listed, marked filled, closed to applications",
                n(|j| j.filled) != 0
            ),
        ),
        "jb-status",
    );

    // Side: organisation.
    let mut company_opts = vec![(String::new(), "No company".to_string())];
    company_opts.extend(companies.iter().map(|c| {
        (
            c.id.clone(),
            match c.status.as_str() {
                "active" => c.name.clone(),
                st => format!("{} ({st})", c.name),
            },
        )
    }));
    let mut cat_opts = vec![(String::new(), "No category".to_string())];
    cat_opts.extend(categories.iter().map(|c| (c.id.clone(), c.name.clone())));
    let org = card(
        "Organisation",
        "folder",
        "blue",
        &format!(
            "{c}{k}{links}",
            c = select("company_id", "Company", &company_opts, &{
                let c = get(|j| j.company_id.as_deref().unwrap_or(""));
                if c.is_empty() {
                    preset_company.clone()
                } else {
                    c
                }
            }),
            k = select("category_id", "Category", &cat_opts, &get(|j| j.category_id.as_deref().unwrap_or(""))),
            links = if companies.is_empty() {
                format!(
                    r#"<p class="muted ec-hint"><a href="{COMPANIES}new/">Add a company</a> to show its logo and send it applications.</p>"#
                )
            } else if actor.role.is_admin() && categories.is_empty() {
                r#"<p class="muted ec-hint"><a href="/vuuut/jobs/categories/">Add categories</a> — Engineering, Design, Sales… — to group jobs.</p>"#.to_string()
            } else {
                String::new()
            },
        ),
        "jb-org",
    );

    let submitter = match &j {
        Some(job) if !job.submitter_email.is_empty() => card(
            "Sent in from the site",
            "person",
            "amber",
            &format!(
                r#"<p style="margin:0">{name}<br><a href="mailto:{email}">{email}</a></p><p class="muted ec-hint">Sent {when}.</p>
<input type="hidden" name="submitter_name" value="{name}"><input type="hidden" name="submitter_email" value="{email}">"#,
                name = esc(&job.submitter_name),
                email = esc(&job.submitter_email),
                when = date(&job.created_at),
            ),
            "jb-submitter",
        ),
        _ => String::new(),
    };

    let numbers = match &j {
        Some(job) => {
            let counts = repo::application_counts(&state.db, Some(&job.id)).await;
            let stages: String = rules::STAGES
                .iter()
                .filter_map(|(k, l, _)| {
                    counts.get(*k).filter(|n| **n > 0).map(|n| {
                        format!(
                            r#"<a class="chip" href="{APPLICATIONS}?job={id}&amp;status={k}">{l} <b>{n}</b></a>"#,
                            id = esc(&job.id)
                        )
                    })
                })
                .collect();
            card(
                "Numbers",
                "chart",
                "green",
                &format!(
                    r#"<div class="ec-kpis lm-kpis"><div><b>{views}</b><span class="muted">page views</span></div><div><b>{apps}</b><span class="muted">applications</span></div></div>
<div class="pr-chips" style="margin-top:10px">{stages}</div>
<p class="muted ec-hint"><a href="{APPLICATIONS}?job={id}&amp;view=board">Open the pipeline</a> · created {created}{published}</p>"#,
                    views = job.views,
                    apps = job.applications,
                    id = esc(&job.id),
                    created = date(&job.created_at),
                    published =
                        job.published_at.as_deref().map(|p| format!(" · published {}", date(p))).unwrap_or_default(),
                ),
                "jb-numbers",
            )
        }
        None => String::new(),
    };
    let actions = match &j {
        Some(_) => format!(
            r#"<section class="card padded ec-card"><div class="ec-side-actions"><button class="btn text" type="submit" form="jb-duplicate">{dup} Duplicate job</button><button class="btn text danger" type="submit" form="jb-delete">{del} Delete job</button></div></section>"#,
            dup = svg("copy"),
            del = svg("delete"),
        ),
        None => String::new(),
    };

    let main = format!(
        r#"<section class="card padded ec-card ec-titlecard">{title}{summary}
<div class="ec-sublabel">Description</div>
<div class="ec-koenig"><div id="veditor-mount" data-config="{config}"></div></div>
<input type="hidden" name="description_lexical" id="ec-lexical" value="">
<div id="ec-desc-fallback"><label class="field"><textarea name="description" rows="10" placeholder=" " maxlength="20000">{plain}</textarea><span>Description (plain text)</span></label></div>
</section>
{role}{location}{salary}{skills}{apply}{seo}"#,
        title = field(
            "title",
            "Job title — e.g. Senior product designer",
            &get(|j| &j.title),
            "text",
            r#" required maxlength="160" id="ec-title""#
        ),
        summary = field(
            "summary",
            "One line for lists and search results",
            &get(|j| &j.summary),
            "text",
            r#" maxlength="300""#
        ),
        config = esc(&config.to_string()),
        plain = esc(&get(|j| &j.description)),
        role = card("The role", "work", "blue", &role, "jb-role"),
        location = card("Location", "pin", "red", &location, "jb-location"),
        salary = card("Salary", "sell", "green", &salary, "jb-salary"),
        skills = card("Skills & benefits", "star", "amber", &skills, "jb-skills"),
        apply = card("How to apply", "mail", "purple", &apply, "jb-apply"),
        seo = card("Search engine listing", "search", "slate", &seo, "jb-seo"),
    );
    let side = format!("{status_card}{org}{submitter}{numbers}{actions}");

    let forms = match &j {
        Some(job) => format!(
            r#"<form method="post" action="{LISTINGS}{id}/delete/" id="jb-delete" data-confirm="Delete “{t}”|Its applications stay in Applications, marked with no job. It cannot be undone."></form>
<form method="post" action="{LISTINGS}{id}/duplicate/" id="jb-duplicate"></form>
<form method="post" action="{LISTINGS}{id}/state/" id="jb-approve"><input type="hidden" name="action" value="approve"><input type="hidden" name="back" value="edit"></form>
<form method="post" action="{LISTINGS}{id}/state/" id="jb-reject"><input type="hidden" name="action" value="reject"><input type="hidden" name="back" value="edit"></form>
<form method="post" action="{LISTINGS}{id}/state/" id="jb-filled"><input type="hidden" name="action" value="{fill}"><input type="hidden" name="back" value="edit"></form>
<form method="post" action="{LISTINGS}{id}/state/" id="jb-renew"><input type="hidden" name="action" value="renew"><input type="hidden" name="back" value="edit"></form>"#,
            id = esc(&job.id),
            t = esc(&job.title),
            fill = if job.is_filled() { "unfilled" } else { "filled" },
        ),
        None => String::new(),
    };
    let heading = j.as_ref().map(|j| j.title.clone()).unwrap_or_else(|| "New job".into());
    let sub = match &j {
        Some(job) => [
            job.company_id
                .as_deref()
                .and_then(|id| companies.iter().find(|c| c.id == id))
                .map(|c| c.name.clone())
                .unwrap_or_default(),
            job.location_label(),
            job.salary_short(&s.currency),
        ]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(" · "),
        None => "The role, where it is, what it pays and how to apply — then publish.".into(),
    };
    let body = format!(
        r#"<style>html {{ font-size: 62.5%; }}</style>
<header class="page-head rise ec-edit-head"><a class="icon-btn" style="transform:rotate(180deg)" href="{LISTINGS}" title="Back to jobs">{back}</a>
<div><h1>{h}</h1><p class="sub">{sub}</p></div>
<div class="actions"><span class="save-state" id="ec-save-state" aria-live="polite"></span><button class="btn" type="submit" form="jb-job">{check} {save}</button></div></header>
{banner}{forms}
<form id="jb-job" class="ec-edit jb-edit jb-wp-{wp} jb-apply-{am}" method="post" action="{action}">
<div class="ec-edit-main">{main}</div><aside class="ec-edit-side">{side}</aside></form>
<script src="{ASSETS}/react.js" defer></script>
<script src="{ASSETS}/react-jsx.js" defer></script>
<script src="{ASSETS}/react-dom.js" defer></script>
<script src="{ASSETS}/koenig-lexical.js" defer></script>
<script src="{ASSETS}/veditor-integrations.js" defer></script>
<script src="{ASSETS}/ecom-editor.js?v={ecom}" defer></script>
<script src="{ASSETS}/jobs-editor.js?v={hash}" defer></script>"#,
        back = svg("chevron"),
        h = esc(&heading),
        sub = esc(&sub),
        check = svg("check"),
        save = if j.is_none() { "Create" } else { "Save" },
        banner = flash_banner(q),
        wp = workplace.key(),
        am = method.key(),
        hash = editor_script_hash(),
        ecom = crate::asset_hash(crate::assets::ECOM_EDITOR_JS),
    );
    page_for_role(actor.role, &heading, "tools", Some(&actor.user), &format!(r#"<div class="ec">{body}</div>"#), true)
        .into_response()
}

pub(crate) fn editor_script_hash() -> &'static str {
    static HASH: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../../assets/jobs-editor.js")));
    &HASH
}

/// The job form, rebuilt: the fields through `JobInput::from_form`, the
/// description through the post renderer.
async fn read_form(state: &AppState, pairs: &[(String, String)]) -> Result<rules::JobInput, String> {
    let companies = repo::companies(&state.db, false).await;
    let categories = repo::categories(&state.db).await;
    let s = job_settings(state);
    let days = if s.duration_days > 0 { s.duration_days } else { rules::DEFAULT_DURATION };
    let mut input = rules::JobInput::from_form(pairs, &today(), days, |kind, id| match kind {
        "company" => companies.iter().any(|t| t.id == id),
        "category" => categories.iter().any(|a| a.id == id),
        _ => false,
    })?;
    for price in [input.salary_min_cents, input.salary_max_cents] {
        if vuuut_core::currency::fixed_price_to_minor(price, &s.currency).is_none() {
            return Err("Enter whole amounts for this currency.".into());
        }
    }
    let lexical = pairs.iter().find(|(k, _)| k == "description_lexical").map(|(_, v)| v.clone()).unwrap_or_default();
    if lexical.trim().starts_with('{') {
        let lexical = vuuut_core::url::unbase_assets(&lexical);
        let html = vuuut_render::lexical::to_html(&lexical);
        if lexical.len() > rules::MAX_RICH || html.len() > rules::MAX_RICH {
            return Err("The description is too long.".into());
        }
        let plain = vuuut_render::markdown::html_to_plaintext(&html);
        input.description = vuuut_core::directory::clean_text(&plain, rules::MAX_PLAIN);
        let empty = plain.trim().is_empty() && !html.contains("<img") && !html.contains("<iframe");
        input.description_html = if empty { String::new() } else { html };
        input.description_lexical = if empty { String::new() } else { lexical };
    }
    Ok(input)
}

pub(crate) async fn listing_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let input = match read_form(&state, &form).await {
        Ok(i) => i,
        Err(m) => return flash_to(&format!("{LISTINGS}new/"), "error", &m),
    };
    match repo::insert(&state.db, &input).await {
        Ok(id) => flash_to(
            &format!("{LISTINGS}{id}/"),
            "ok",
            if input.status == "published" { "Job created and published." } else { "Job created as a draft." },
        ),
        Err(e) => {
            tracing::error!("jobs: creating a job failed: {}", e.message());
            flash_to(&format!("{LISTINGS}new/"), "error", "The job could not be saved.")
        }
    }
}

pub(crate) async fn listing_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || repo::find(&state.db, &id).await.is_none() {
        return flash_to(LISTINGS, "error", "That job could not be found.");
    }
    let back = format!("{LISTINGS}{id}/");
    let input = match read_form(&state, &form).await {
        Ok(i) => i,
        Err(m) => return flash_to(&back, "error", &m),
    };
    match repo::update(&state.db, &id, &input).await {
        Ok(()) => {
            // Publishing a job sent in from the site shows its company too.
            if input.status == "published" {
                let _ = repo::set_state(&state.db, &id, None, None, None).await;
            }
            flash_to(&back, "ok", "Saved.")
        }
        Err(e) => {
            tracing::error!("jobs: saving {id} failed: {}", e.message());
            flash_to(&back, "error", "The job could not be saved.")
        }
    }
}

pub(crate) async fn listing_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(LISTINGS, "error", "That job could not be found.");
    }
    match repo::delete(&state.db, &id).await {
        Ok(()) => flash_to(LISTINGS, "ok", "Job deleted."),
        Err(_) => flash_to(LISTINGS, "error", "That could not be deleted."),
    }
}

pub(crate) async fn listing_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(LISTINGS, "error", "That job could not be found.");
    }
    let s = job_settings(&state);
    match repo::duplicate(&state.db, &id, if s.duration_days > 0 { s.duration_days } else { rules::DEFAULT_DURATION })
        .await
    {
        Ok(Some(new_id)) => flash_to(&format!("{LISTINGS}{new_id}/"), "ok", "Duplicated as a draft."),
        _ => flash_to(&format!("{LISTINGS}{id}/"), "error", "That could not be duplicated."),
    }
}
