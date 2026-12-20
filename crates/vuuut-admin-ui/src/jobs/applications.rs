//! Applications: every candidate, as a list or as a pipeline board with a
//! column per stage (New → Reviewing → Shortlisted → Interview → Offered →
//! Hired, and Rejected). Open one to read the cover letter and the answers
//! to the screening questions, download the CV, rate it, move it, keep a
//! private note, and reply by email.
//!
//! Personal data, so Editor and above, never public. A CV is read back only
//! through `vuuut_api::jobs::read_resume`, which opens nothing but a path the
//! rules module recognises, and is sent as an attachment with `nosniff`, so
//! a browser never renders an uploaded file inside the admin's origin. The
//! export defuses formulas.

use super::*;

/// The list's filters, reduced to known values.
struct Filters {
    status: Option<&'static str>,
    job: Option<repo::Job>,
    q: String,
    board: bool,
    page: i64,
}

impl Filters {
    /// The query string for these filters (without `page`), already escaped
    /// for an attribute.
    fn query(&self, view: Option<&str>) -> String {
        let mut p: Vec<String> = Vec::new();
        if let Some(s) = self.status {
            p.push(format!("status={s}"));
        }
        if let Some(j) = &self.job {
            p.push(format!("job={}", j.id));
        }
        if !self.q.is_empty() {
            p.push(format!("q={}", vuuut_core::social_media::encode(&self.q)));
        }
        match view.unwrap_or(if self.board { "board" } else { "" }) {
            "board" => p.push("view=board".into()),
            _ => {}
        }
        esc(&p.join("&"))
    }
}

async fn filters(state: &AppState, q: &HashMap<String, String>) -> Filters {
    Filters {
        status: rules::STAGES.iter().map(|s| s.0).find(|k| q.get("status").map(String::as_str) == Some(*k)),
        job: match q.get("job").filter(|id| vuuut_core::ids::is_objectid(id)) {
            Some(id) => repo::find(&state.db, id).await,
            None => None,
        },
        q: vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80),
        board: q.get("view").map(String::as_str) == Some("board"),
        page: q.get("page").and_then(|p| p.parse().ok()).unwrap_or(1).clamp(1, 10_000),
    }
}

pub(crate) async fn applications_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let f = filters(&state, &q).await;
    let counts = repo::application_counts(&state.db, f.job.as_ref().map(|j| j.id.as_str())).await;
    let total_all: i64 = counts.values().sum();

    let job_opts: String = {
        let (jobs, _) = repo::browse(&state.db, &repo::Browse { sort: "updated", limit: 300, ..Default::default() })
            .await
            .unwrap_or_default();
        std::iter::once(r#"<option value="">All jobs</option>"#.to_string())
            .chain(jobs.iter().map(|j| {
                format!(
                    r#"<option value="{id}"{s}>{t} ({n})</option>"#,
                    id = esc(&j.id),
                    s = if f.job.as_ref().is_some_and(|x| x.id == j.id) { " selected" } else { "" },
                    t = esc(&j.title),
                    n = j.applications
                )
            }))
            .collect()
    };
    let toolbar = format!(
        r#"<form class="dr-filter pr-filter rise" style="--i:2" method="get" action="{APPLICATIONS}">
<label class="field" style="margin:0;flex:2"><input type="search" name="q" value="{q}" placeholder=" " maxlength="80"><span>Search name or email</span></label>
<label class="field fixed" style="margin:0;flex:2"><select name="job">{job_opts}</select><span>Job</span>{caret}</label>
{view}<button class="btn tonal" type="submit">{search} Filter</button>
<div class="seg-bar jb-view" role="group" aria-label="View"><a class="seg{list_on}" href="{APPLICATIONS}?{list_q}">List</a><a class="seg{board_on}" href="{APPLICATIONS}?{board_q}">Pipeline</a></div></form>"#,
        q = esc(&f.q),
        caret = SELECT_CARET,
        search = svg("search"),
        view = if f.board { r#"<input type="hidden" name="view" value="board">"# } else { "" },
        list_on = if f.board { "" } else { " on" },
        board_on = if f.board { " on" } else { "" },
        list_q = f.query(Some("list")),
        board_q = f.query(Some("board")),
    );

    let body = if f.board {
        board(&state, &f).await
    } else {
        let per = 50;
        let (rows, total) = repo::browse_applications(
            &state.db,
            &repo::ApplicationQuery {
                status: f.status,
                job_id: f.job.as_ref().map(|j| j.id.as_str()),
                q: Some(f.q.as_str()),
                limit: per,
                offset: (f.page - 1) * per,
                ..Default::default()
            },
        )
        .await;
        let base_q = Filters { status: None, job: f.job.clone(), q: f.q.clone(), board: false, page: 1 }.query(None);
        let seg = |key: Option<&str>, label: &str| {
            let n = match key {
                Some(k) => counts.get(k).copied().unwrap_or(0),
                None => total_all,
            };
            let href = match key {
                Some(k) => format!("{APPLICATIONS}?status={k}{}{base_q}", if base_q.is_empty() { "" } else { "&amp;" }),
                None => format!("{APPLICATIONS}?{base_q}"),
            };
            format!(
                r#"<a class="chip{on}" href="{href}">{label} <b>{n}</b></a>"#,
                on = if f.status == key { " on" } else { "" },
                label = esc(label)
            )
        };
        let chips = format!(
            r#"<div class="pr-chips rise" style="--i:2">{}{}</div>"#,
            seg(None, "All"),
            rules::STAGES.iter().map(|(k, l, _)| seg(Some(k), l)).collect::<String>()
        );
        let pages = (total + per - 1) / per;
        let pager = if pages > 1 {
            let link = |n: i64| format!("{APPLICATIONS}?page={n}&amp;{}", f.query(None));
            format!(
                r#"<nav class="pr-pager">{}<span class="muted">Page {} of {pages}</span>{}</nav>"#,
                if f.page > 1 {
                    format!(r#"<a class="btn text small" href="{}">← Newer</a>"#, link(f.page - 1))
                } else {
                    String::new()
                },
                f.page,
                if f.page < pages {
                    format!(r#"<a class="btn text small" href="{}">Older →</a>"#, link(f.page + 1))
                } else {
                    String::new()
                },
            )
        } else {
            String::new()
        };
        format!(
            r#"{chips}<p class="muted dr-lead">{count}</p><div class="rise" style="--i:3">{list}</div>{pager}"#,
            count = esc(&countable(total, "application")),
            list = if rows.is_empty() {
                r#"<div class="card padded"><p class="muted" style="margin:0">Nothing here. Candidates who apply on a job page arrive here, with their CV and answers.</p></div>"#.to_string()
            } else {
                format!(r#"<div class="card rows">{}</div>"#, rows.iter().map(application_row).collect::<String>())
            },
        )
    };

    page_for_role(
        actor.role,
        "Applications",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}{about}{toolbar}{body}"#,
            head = crate::tools::tool_head_back("jobs", BASE, None, &format!(r#"<a class="btn text" href="{APPLICATIONS}export.csv">{} Export CSV</a>"#, svg("import"))),
            tabs = tabs_for(&state, "applications", &actor).await,
            banner = flash_banner(&q),
            about = f.job.as_ref().map(|j| format!(r#"<p class="dr-lead">For <a href="{LISTINGS}{id}/">{t}</a> · <a href="{APPLICATIONS}">all applications</a></p>"#, id = esc(&j.id), t = esc(&j.title))).unwrap_or_default(),
        ),
        true,
    )
    .into_response()
}

/// The pipeline: a column per stage, each card a candidate with a one-step
/// "move to" form, so it works without a script.
async fn board(state: &AppState, f: &Filters) -> String {
    let (rows, _) = repo::browse_applications(
        &state.db,
        &repo::ApplicationQuery {
            job_id: f.job.as_ref().map(|j| j.id.as_str()),
            q: Some(f.q.as_str()),
            limit: 1000,
            ..Default::default()
        },
    )
    .await;
    let back = format!("{APPLICATIONS}?{}", f.query(Some("board")));
    let columns: String = rules::STAGES
        .iter()
        .map(|(key, label, _)| {
            let cards: Vec<&repo::Application> = rows.iter().filter(|a| a.status == *key).collect();
            let moves = |a: &repo::Application| -> String {
                let opts: String = rules::STAGES.iter().map(|(k, l, _)| format!(r#"<option value="{k}"{s}>{l}</option>"#, s = if k == key { " selected" } else { "" })).collect();
                format!(
                    r#"<form method="post" action="{APPLICATIONS}{id}/stage/" class="jb-move"><input type="hidden" name="back" value="{back}"><select name="status" aria-label="Move to" data-autosubmit>{opts}</select><noscript><button class="btn text small" type="submit">Move</button></noscript></form>"#,
                    id = esc(&a.id),
                )
            };
            format!(
                r#"<section class="jb-col jb-col-{key}"><header><b>{label}</b><span class="muted">{n}</span></header><div class="jb-col-cards">{cards}</div></section>"#,
                n = cards.len(),
                cards = if cards.is_empty() {
                    r#"<p class="muted jb-col-empty">Nobody here.</p>"#.to_string()
                } else {
                    cards
                        .iter()
                        .map(|a| {
                            format!(
                                r#"<article class="card jb-card"><a class="jb-card-name" href="{APPLICATIONS}{id}/">{name}</a><span class="muted jb-card-job">{job}</span>
<span class="jb-card-meta">{stars}{cv}<span class="muted">{when}</span></span>{moves}</article>"#,
                                id = esc(&a.id),
                                name = esc(&a.name),
                                job = esc(if a.job_title.is_empty() { "—" } else { &a.job_title }),
                                stars = if a.rating > 0 { format!(r#"<span class="jb-stars">{}</span>"#, "★".repeat(a.rating as usize)) } else { String::new() },
                                cv = if a.has_resume() { r#"<span class="chip tonal">CV</span>"# } else { "" },
                                when = date(&a.created_at),
                                moves = moves(a),
                            )
                        })
                        .collect()
                },
            )
        })
        .collect();
    format!(
        r#"<div class="jb-board rise" style="--i:3">{columns}</div><script src="{ASSETS}/jobs-editor.js?v={}" defer></script>"#,
        super::editor::editor_script_hash()
    )
}

pub(crate) async fn application_page(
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
        return not_found_page_for(actor.role, &actor.user, "That application could not be found.");
    }
    let Some(a) = repo::find_application(&state.db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That application could not be found.");
    };
    let s = job_settings(&state);
    let job = match &a.job_id {
        Some(j) => repo::find(&state.db, j).await,
        None => None,
    };
    let company = match a.company_id.as_deref().or(job.as_ref().and_then(|j| j.company_id.as_deref())) {
        Some(c) => repo::find_company(&state.db, c).await,
        None => None,
    };
    let stage = rules::STAGES.iter().find(|x| x.0 == a.status).copied().unwrap_or(rules::STAGES[0]);
    let mut facts: Vec<(&str, String)> = vec![("Email", a.email.clone())];
    if !a.phone.is_empty() {
        facts.push(("Phone", a.phone.clone()));
    }
    if !a.location.is_empty() {
        facts.push(("Based in", a.location.clone()));
    }
    if let Some(c) = &company {
        facts.push(("Company", c.name.clone()));
    }
    facts.push(("Applied", a.created_at.get(..16).unwrap_or(&a.created_at).to_string()));
    let links: String = [("LinkedIn", &a.linkedin), ("Portfolio", &a.portfolio)]
        .iter()
        .filter(|(_, u)| u.starts_with("https://") || u.starts_with("http://"))
        .map(|(l, u)| {
            format!(
                r#"<a class="btn tonal small" href="{}" target="_blank" rel="noopener noreferrer nofollow">{l} ↗</a>"#,
                esc(u)
            )
        })
        .collect();
    // A mailto only to an address that passed `is_email` when it was stored.
    let reply = if vuuut_core::directory::is_email(&a.email) {
        let subject = format!(
            "Your application{}",
            if a.job_title.is_empty() { String::new() } else { format!(": {}", a.job_title) }
        );
        format!(
            r#"<a class="btn" href="mailto:{to}?subject={sub}">{ic} Email {first}</a>"#,
            to = esc(&a.email),
            sub = esc(&vuuut_core::social_media::encode(&subject)),
            ic = svg("mail"),
            first = esc(a.name.split_whitespace().next().unwrap_or(&a.name))
        )
    } else {
        String::new()
    };
    let resume = if a.has_resume() {
        format!(
            r#"<a class="card padded jb-cv" href="{APPLICATIONS}{id}/resume/"><span class="ic tint-red">{ic}</span><div><b>{name}</b><span class="muted">{kb} KB · download</span></div></a>"#,
            id = esc(&a.id),
            ic = svg("import"),
            name = esc(&a.resume_name),
            kb = (a.resume_size + 1023) / 1024,
        )
    } else {
        r#"<p class="muted">No CV attached.</p>"#.to_string()
    };
    let answers: String = a
        .answer_list()
        .iter()
        .map(|x| format!(r#"<div class="jb-answer"><b>{}</b><p>{}</p></div>"#, esc(&x.q), esc(&x.a)))
        .collect();
    let stage_opts: String = rules::STAGES
        .iter()
        .map(|(k, l, _)| {
            format!(r#"<option value="{k}"{s}>{l}</option>"#, s = if *k == a.status { " selected" } else { "" })
        })
        .collect();
    let stars: String = (1..=5)
        .rev()
        .map(|n| format!(r#"<input type="radio" name="rating" value="{n}" id="jb-r{n}"{c}><label for="jb-r{n}" title="{n} of 5">★</label>"#, c = if a.rating == n { " checked" } else { "" }))
        .collect();
    let job_card = match &job {
        Some(j) => format!(
            r#"<div class="section">Job</div><div class="card rows">{}</div>"#,
            job_row(&s, j, &company.iter().cloned().collect::<Vec<_>>(), &repo::categories(&state.db).await, &today())
        ),
        None if a.job_id.is_some() => r#"<div class="section">Job</div><div class="card padded"><p class="muted" style="margin:0">The job has since been deleted.</p></div>"#.to_string(),
        None => r#"<div class="section">Job</div><div class="card padded"><p class="muted" style="margin:0">The job has since been deleted.</p></div>"#.to_string(),
    };
    let body = format!(
        r#"{head}{banner}
<div class="dr-split">
<div class="rise" style="--i:2"><div class="card padded jb-app">
<div class="jb-app-head"><span class="lm-avatar lm-avatar-lg">{initial}</span><div><h2>{name}</h2><p class="muted">{job_title}</p><p style="margin:6px 0 0"><span class="chip {chip}">{label}</span>{rating}</p></div></div>
<dl class="pr-facts-list">{facts}</dl>
<div class="pr-form-actions" style="justify-content:flex-start">{reply}{links}</div>
<div class="section">CV</div>{resume}
{cover}{answers}</div>{job_card}</div>
<form class="card padded rise jb-follow" style="--i:3" method="post" action="{APPLICATIONS}{id}/">
<div class="section" style="margin-top:0">Follow-up</div>
<label class="field fixed"><select name="status">{stage_opts}</select><span>Stage</span>{caret}</label>
<div class="ec-sublabel">Rating</div><div class="jb-rate"><input type="radio" name="rating" value="0" id="jb-r0"{unrated}><label for="jb-r0" class="jb-rate-clear" title="Not rated">×</label>{stars}</div>
<label class="field"><textarea name="note" rows="8" maxlength="4000" placeholder=" ">{note}</textarea><span>Private note — only staff see it</span></label>
<div class="pr-form-actions"><button class="btn text danger" type="submit" form="jb-app-delete">{del} Delete</button><button class="btn" type="submit">{check} Save</button></div></form>
</div>
<form method="post" action="{APPLICATIONS}{id}/delete/" id="jb-app-delete" data-confirm="Delete this application|Their CV is deleted too. It cannot be undone."></form>"#,
        head = crate::tools::tool_head_back("jobs", APPLICATIONS, None, ""),
        banner = flash_banner(&q),
        initial = esc(&a.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default()),
        name = esc(&a.name),
        job_title = esc(if a.job_title.is_empty() { "A job since deleted" } else { &a.job_title }),
        chip = stage.2,
        label = stage.1,
        rating = if a.rating > 0 {
            format!(r#" <span class="jb-stars">{}</span>"#, "★".repeat(a.rating as usize))
        } else {
            String::new()
        },
        facts = facts.iter().map(|(k, v)| format!("<dt>{k}</dt><dd>{}</dd>", esc(v))).collect::<String>(),
        cover = if a.cover_letter.is_empty() {
            String::new()
        } else {
            format!(
                r#"<div class="section">Cover letter</div><blockquote class="pr-message">{}</blockquote>"#,
                esc(&a.cover_letter)
            )
        },
        answers = if answers.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="section">Screening questions</div>{answers}"#)
        },
        id = esc(&a.id),
        caret = SELECT_CARET,
        unrated = if a.rating == 0 { " checked" } else { "" },
        note = esc(&a.note),
        del = svg("delete"),
        check = svg("check"),
    );
    page_for_role(actor.role, &format!("Application from {}", a.name), "tools", Some(&actor.user), &body, true)
        .into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct ApplicationForm {
    status: String,
    rating: String,
    note: String,
    back: String,
}

pub(crate) async fn application_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<ApplicationForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || repo::find_application(&state.db, &id).await.is_none() {
        return flash_to(APPLICATIONS, "error", "That application could not be found.");
    }
    let back = format!("{APPLICATIONS}{id}/");
    let rating = f.rating.trim().parse::<i64>().unwrap_or(0).clamp(0, 5);
    match repo::save_application(&state.db, &id, &f.status, rating, &vuuut_core::directory::clean_text(&f.note, 4000))
        .await
    {
        Ok(()) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

/// Move a candidate from the pipeline board, then back to the board.
pub(crate) async fn application_stage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<ApplicationForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    // Only ever back into the applications screen.
    let back = if f.back.starts_with(APPLICATIONS) && !f.back.contains("//") && !f.back.contains(['\r', '\n', '"', '<'])
    {
        f.back.replace("&amp;", "&")
    } else {
        format!("{APPLICATIONS}?view=board")
    };
    if !vuuut_core::ids::is_objectid(&id) || repo::find_application(&state.db, &id).await.is_none() {
        return flash_to(&back, "error", "That application could not be found.");
    }
    match repo::set_stage(&state.db, &id, &f.status).await {
        Ok(()) => flash_to(&back, "ok", &format!("Moved to {}.", rules::stage_label(&f.status))),
        Err(_) => flash_to(&back, "error", "That could not be moved."),
    }
}

pub(crate) async fn application_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(APPLICATIONS, "error", "That application could not be found.");
    }
    match repo::delete_application(&state.db, &id).await {
        Ok(path) => {
            if let Some(p) = path {
                vuuut_api::jobs::delete_resume(&state, &p).await;
            }
            flash_to(APPLICATIONS, "ok", "Application and CV deleted.")
        }
        Err(_) => flash_to(APPLICATIONS, "error", "That could not be deleted."),
    }
}

/// Download a candidate's CV. Always an attachment, never rendered: the
/// file is whatever a stranger uploaded.
pub(crate) async fn application_resume(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(a) = repo::find_application(&state.db, &id).await else { return StatusCode::NOT_FOUND.into_response() };
    let Some(bytes) = vuuut_api::jobs::read_resume(&state, &a.resume_path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let ext = a.resume_path.rsplit('.').next().unwrap_or("pdf");
    let mime = match ext {
        "pdf" => "application/pdf",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "odt" => "application/vnd.oasis.opendocument.text",
        "rtf" => "application/rtf",
        _ => "application/octet-stream",
    };
    let name = rules::safe_file_name(&a.resume_name, ext);
    (
        [
            (header::CONTENT_TYPE, mime.to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{name}\"")),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
            (header::CACHE_CONTROL, "private, no-store".to_string()),
            (header::CONTENT_SECURITY_POLICY, "default-src 'none'; sandbox".to_string()),
        ],
        bytes,
    )
        .into_response()
}

/// Every application, for a spreadsheet.
pub(crate) async fn applications_csv(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let (rows, _) =
        repo::browse_applications(&state.db, &repo::ApplicationQuery { limit: 5000, ..Default::default() }).await;
    let cell = |v: &str| format!("\"{}\"", vuuut_core::forms::csv_safe(v).replace('"', "\"\""));
    let mut out = String::from(
        "applied,job,stage,rating,name,email,phone,location,linkedin,portfolio,cv,cover_letter,answers,note\n",
    );
    for a in &rows {
        let answers = a.answer_list().iter().map(|x| format!("{}: {}", x.q, x.a)).collect::<Vec<_>>().join(" | ");
        out.push_str(
            &[
                cell(&a.created_at),
                cell(&a.job_title),
                cell(&a.status),
                cell(&a.rating.to_string()),
                cell(&a.name),
                cell(&a.email),
                cell(&a.phone),
                cell(&a.location),
                cell(&a.linkedin),
                cell(&a.portfolio),
                cell(if a.has_resume() { &a.resume_name } else { "" }),
                cell(&a.cover_letter),
                cell(&answers),
                cell(&a.note),
            ]
            .join(","),
        );
        out.push('\n');
    }
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"job-applications-{}.csv\"", crate::export_date_stamp()),
            ),
        ],
        out,
    )
        .into_response()
}
