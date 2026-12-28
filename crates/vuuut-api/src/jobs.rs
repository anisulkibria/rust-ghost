//! Job Boards & Recruitment: what happens around an application, a job
//! sent in from the site, and a job alert — the emails, the CV files, and
//! the loop that sends alert digests.
//!
//! * **CVs** are stored under `content/data/job-resumes/YYYY-MM/<random>.<ext>`
//!   — inside the data folder, which nothing serves to the public. Staff
//!   download one through the admin, which only opens a path that matches
//!   [`vuuut_core::jobs::valid_resume_path`]. The type is decided from the
//!   bytes ([`vuuut_core::jobs::resume_kind`]) before anything is written.
//! * **Emails** carry plain facts. A candidate's own address is in the body,
//!   never a header; every value is escaped into the HTML part. Sending
//!   happens on a spawned task, so a slow mail server never holds up the
//!   candidate's page.
//! * **Alerts** are double opt-in: signing up sends one confirmation email,
//!   and nothing else is sent until its link is followed. Every digest ends
//!   with a one-click unsubscribe link. [`spawn`] checks every ten minutes.
//!
//! The public forms themselves (`vuuut_front::jobs`) own the defences —
//! same-origin, honeypot, fill time, the per-address caps — and only call
//! this once the input is checked.

use crate::AppState;
use vuuut_core::jobs::{self as rules, ApplicationInput, Settings};
use vuuut_db::repos::jobs as repo;

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn site_url(state: &AppState) -> String {
    state.site_url().trim_end_matches('/').to_string()
}

/// A public board address, absolute.
pub fn public_url(state: &AppState, s: &Settings, internal: &str) -> String {
    vuuut_core::url::absolute(&site_url(state), &vuuut_core::url::base(&s.paths.public_path(internal)))
}

fn send(state: &AppState, to: &str, subject: String, html: String, text: String) {
    if to.is_empty() {
        return;
    }
    let site_title = state.settings.get_str("title").unwrap_or_default();
    let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &site_title, &state.site_url());
    let to = to.to_string();
    tokio::spawn(async move {
        let msg = vuuut_mail::Message { to: to.clone(), subject, html, text };
        if let Err(e) = vuuut_mail::send(&cfg, &msg).await {
            tracing::warn!("jobs: mail to {to} failed: {}", e.message());
        }
    });
}

/// The one email layout: the site's name, a lead line, a table of facts, an
/// optional quoted block, and a button.
fn layout(
    site: &str,
    lead: &str,
    rows: &[(&str, String)],
    quote: &str,
    extra_html: &str,
    button: Option<(&str, &str)>,
) -> String {
    let table: String = rows
        .iter()
        .map(|(k, v)| format!(r#"<tr><td style="padding:9px 0;color:#6b6f76;width:120px;vertical-align:top;border-top:1px solid #eceef1">{k}</td><td style="padding:9px 0;border-top:1px solid #eceef1">{}</td></tr>"#, esc(v)))
        .collect();
    let quote = if quote.is_empty() {
        String::new()
    } else {
        format!(
            r#"<p style="margin:0 0 20px;white-space:pre-wrap;padding:14px 16px;background:#f5f6f8;border-radius:12px">{}</p>"#,
            esc(quote)
        )
    };
    let button = button
        .map(|(label, href)| format!(r#"<p style="margin:0"><a href="{}" style="display:inline-block;background:#1d4ed8;color:#fff;text-decoration:none;padding:12px 22px;border-radius:999px;font-weight:600">{}</a></p>"#, esc(href), esc(label)))
        .unwrap_or_default();
    format!(
        r#"<!doctype html><html><body style="margin:0;background:#f2f4f7;font-family:-apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif;color:#15181d">
<div style="max-width:580px;margin:28px auto;background:#fff;border-radius:16px;padding:30px 30px 26px;border:1px solid #e3e6ea">
<p style="margin:0 0 6px;font-weight:700;font-size:17px">{site}</p>
<p style="margin:0 0 18px;color:#4b5058">{lead}</p>
{table_wrap}{quote}{extra_html}{button}</div></body></html>"#,
        site = esc(site),
        lead = esc(lead),
        table_wrap = if table.is_empty() {
            String::new()
        } else {
            format!(
                r#"<table style="width:100%;border-collapse:collapse;margin:0 0 18px;font-size:15px">{table}</table>"#
            )
        },
    )
}

fn site_title(state: &AppState) -> String {
    state.settings.get_str("title").unwrap_or_default()
}

// ---------------------------------------------------------------------------
// CVs
// ---------------------------------------------------------------------------

fn resume_root(state: &AppState) -> std::path::PathBuf {
    state.config.data_dir().join("job-resumes")
}

/// Check and store an uploaded CV. Returns what to record with the
/// application, or a message for the candidate.
pub async fn store_resume(state: &AppState, file_name: &str, bytes: &[u8]) -> Result<repo::Resume, String> {
    if bytes.len() > rules::MAX_RESUME {
        return Err("Your CV can be up to 5 MB.".into());
    }
    let Some((ext, mime)) = rules::resume_kind(bytes, file_name) else {
        return Err("Please upload your CV as a PDF, Word (DOC or DOCX), OpenDocument or RTF file.".into());
    };
    let month = chrono::Utc::now().format("%Y-%m").to_string();
    let rel = format!("{month}/{}.{ext}", vuuut_core::ids::new_id());
    let dir = resume_root(state).join(&month);
    if let Err(e) = tokio::fs::create_dir_all(&dir).await {
        tracing::error!("jobs: could not create {}: {e}", dir.display());
        return Err("Your CV could not be saved. Please try again.".into());
    }
    if let Err(e) = tokio::fs::write(resume_root(state).join(&rel), bytes).await {
        tracing::error!("jobs: could not write a CV: {e}");
        return Err("Your CV could not be saved. Please try again.".into());
    }
    Ok(repo::Resume {
        path: rel,
        name: rules::safe_file_name(file_name, ext),
        mime: mime.into(),
        size: bytes.len() as i64,
    })
}

/// A stored CV's bytes, for staff. `None` for any path that is not one we
/// wrote.
pub async fn read_resume(state: &AppState, path: &str) -> Option<Vec<u8>> {
    if !rules::valid_resume_path(path) {
        return None;
    }
    tokio::fs::read(resume_root(state).join(path)).await.ok()
}

pub async fn delete_resume(state: &AppState, path: &str) {
    if rules::valid_resume_path(path) {
        let _ = tokio::fs::remove_file(resume_root(state).join(path)).await;
    }
}

// ---------------------------------------------------------------------------
// applications
// ---------------------------------------------------------------------------

/// The rows of facts in an application email.
pub fn application_facts(
    s: &Settings,
    job: &repo::Job,
    company: Option<&repo::Company>,
    a: &ApplicationInput,
    resume: Option<&repo::Resume>,
) -> Vec<(&'static str, String)> {
    let mut rows = vec![("Job", job.title.clone())];
    if let Some(c) = company {
        rows.push(("Company", c.name.clone()));
    }
    rows.push(("Candidate", a.name.clone()));
    rows.push(("Email", a.email.clone()));
    if !a.phone.is_empty() {
        rows.push(("Phone", a.phone.clone()));
    }
    if !a.location.is_empty() {
        rows.push(("Based in", a.location.clone()));
    }
    if !a.linkedin.is_empty() {
        rows.push(("LinkedIn", a.linkedin.clone()));
    }
    if !a.portfolio.is_empty() {
        rows.push(("Portfolio", a.portfolio.clone()));
    }
    if let Some(r) = resume {
        rows.push(("CV", format!("{} ({} KB) — download it in the admin", r.name, (r.size + 1023) / 1024)));
    }
    let _ = s;
    rows
}

/// Tell the company and the site's notification address, and — when
/// Settings say so — thank the candidate.
pub async fn notify_application(
    state: &AppState,
    s: &Settings,
    job: &repo::Job,
    company: Option<&repo::Company>,
    app_id: &str,
    a: &ApplicationInput,
    resume: Option<&repo::Resume>,
) {
    let site = site_title(state);
    let rows = application_facts(s, job, company, a, resume);
    let admin = format!("{}/vuuut/jobs/applications/{app_id}/", site_url(state));
    let answers: String = a
        .answers
        .iter()
        .map(|x| format!(r#"<p style="margin:0 0 4px;color:#6b6f76;font-size:14px">{}</p><p style="margin:0 0 14px;white-space:pre-wrap">{}</p>"#, esc(&x.q), esc(&x.a)))
        .collect();
    let html = layout(
        &site,
        "Somebody has applied for this job.",
        &rows,
        &a.cover_letter,
        &answers,
        Some(("Open the application", &admin)),
    );
    let text = format!(
        "New application: {}\n\n{}\n\n{}\n\n{}\nOpen the application: {admin}\n",
        job.title,
        rows.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("\n"),
        a.cover_letter,
        a.answers.iter().map(|x| format!("{}\n{}\n", x.q, x.a)).collect::<String>(),
    );
    let subject = format!("New application: {} — {}", job.title, a.name);
    let mut sent: Vec<String> = Vec::new();
    // The company's address, unless the job routes applications elsewhere.
    let company_to = if job.apply_method() == rules::ApplyMethod::Email {
        job.apply_email.clone()
    } else {
        company.map(|c| c.email.clone()).unwrap_or_default()
    };
    for to in [company_to, s.notify_email.clone()] {
        let key = to.to_lowercase();
        if !to.is_empty() && !sent.contains(&key) {
            send(state, &to, subject.clone(), html.clone(), text.clone());
            sent.push(key);
        }
    }
    if s.candidate_email {
        let who = company.map(|c| c.name.clone()).unwrap_or_else(|| site.clone());
        let lead = format!(
            "Thanks, {} — your application has been received. {who} will be in touch if your experience is a match.",
            a.name.split_whitespace().next().unwrap_or(&a.name)
        );
        let job_url = public_url(state, s, &format!("/jobs/{}/", job.slug));
        let html = layout(
            &site,
            &lead,
            &[("Job", job.title.clone()), ("Company", who.clone())],
            "",
            "",
            Some(("See the job", &job_url)),
        );
        let text = format!("{lead}\n\nJob: {}\nCompany: {who}\n{job_url}\n", job.title);
        send(state, &a.email, format!("Your application: {}", job.title), html, text);
    }
}

/// A job sent in from the site: tell staff it needs review (or went live),
/// and tell the poster what happens next.
pub async fn notify_submission(state: &AppState, s: &Settings, job: &repo::Job, company: &str, live: bool) {
    let site = site_title(state);
    let admin = format!("{}/vuuut/jobs/listings/{}/", site_url(state), job.id);
    let rows = vec![
        ("Job", job.title.clone()),
        ("Company", company.to_string()),
        ("Sent by", format!("{} <{}>", job.submitter_name, job.submitter_email)),
    ];
    let lead = if live {
        "A job was posted from the site and is live."
    } else {
        "A job was posted from the site and is waiting for your review."
    };
    let html = layout(
        &site,
        lead,
        &rows,
        &job.summary,
        "",
        Some((if live { "Open the job" } else { "Review the job" }, &admin)),
    );
    let text = format!(
        "{lead}\n\n{}\n\n{admin}\n",
        rows.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("\n")
    );
    let staff = if s.notify_email.is_empty() {
        state
            .settings
            .get_str("members_support_address")
            .filter(|e| vuuut_core::directory::is_email(e))
            .unwrap_or_default()
    } else {
        s.notify_email.clone()
    };
    send(
        state,
        &staff,
        format!("{}: {}", if live { "New job posted" } else { "Job to review" }, job.title),
        html,
        text,
    );
    if vuuut_core::directory::is_email(&job.submitter_email) {
        let lead = if live {
            "Thanks — your job is now live on the board."
        } else {
            "Thanks — we've received your job. It will appear on the board once it has been reviewed."
        };
        let path = if live { format!("/jobs/{}/", job.slug) } else { "/jobs/".to_string() };
        let url = public_url(state, s, &path);
        let html = layout(
            &site,
            lead,
            &[("Job", job.title.clone()), ("Company", company.to_string())],
            "",
            "",
            Some((if live { "See your job" } else { "Visit the board" }, &url)),
        );
        send(
            state,
            &job.submitter_email,
            format!("Your job post: {}", job.title),
            html,
            format!("{lead}\n\n{}\n{url}\n", job.title),
        );
    }
}

// ---------------------------------------------------------------------------
// alerts
// ---------------------------------------------------------------------------

/// Send the "confirm your job alert" email.
pub async fn send_alert_confirmation(state: &AppState, s: &Settings, alert: &repo::Alert, category: Option<&str>) {
    let site = site_title(state);
    let what = alert.input().describe(category);
    let confirm = public_url(state, s, &format!("/jobs/alerts/confirm/{}/", alert.token));
    let lead = format!("Please confirm you'd like a {} email of new {}. If you didn't ask for this, ignore this message and nothing will be sent.", alert.frequency, what.to_lowercase());
    let html = layout(&site, &lead, &[], "", "", Some(("Confirm my job alert", &confirm)));
    send(
        state,
        &alert.email,
        format!("Confirm your job alert: {what}"),
        html,
        format!("{lead}\n\nConfirm: {confirm}\n"),
    );
}

/// The jobs an alert would send now: live, posted since `since`, matching.
pub async fn alert_matches(state: &AppState, s: &Settings, alert: &repo::Alert, since: &str) -> Vec<repo::Job> {
    let terms = vuuut_core::directory::search_terms(&alert.keywords);
    let (jobs, _) = repo::browse(
        &state.db,
        &repo::Browse {
            terms: &terms,
            category_id: alert.category_id.as_deref(),
            job_type: Some(alert.job_type.as_str()).filter(|t| !t.is_empty()),
            workplace: Some(alert.workplace.as_str()).filter(|t| !t.is_empty()),
            location: Some(alert.location.as_str()).filter(|t| !t.is_empty()),
            since: Some(since),
            public: true,
            hide_filled: true,
            sort: "newest",
            limit: 25,
            ..Default::default()
        },
    )
    .await
    .unwrap_or_default();
    let _ = s;
    jobs
}

/// Send every due alert that has new matches. Returns how many emails went.
pub async fn run_alerts(state: &AppState) -> usize {
    let s = settings(state);
    if !s.enabled || !s.alerts {
        return 0;
    }
    let now = chrono::Utc::now();
    let now_db = vuuut_core::dates::to_db_string(&now);
    let categories = repo::categories(&state.db).await;
    let companies = repo::companies(&state.db, false).await;
    let site = site_title(state);
    let mut sent = 0;
    for alert in repo::active_alerts(&state.db).await {
        let last = alert.last_sent_at.as_deref().and_then(vuuut_core::dates::from_db_string);
        if !rules::alert_due(&alert.frequency, last.map(|l| (now - l).num_hours())) {
            continue;
        }
        let since = alert.last_sent_at.clone().unwrap_or_else(|| alert.created_at.clone());
        let jobs = alert_matches(state, &s, &alert, &since).await;
        // Due either way: an empty run still moves the clock on, so the next
        // email covers only what is new.
        let _ = repo::mark_alert_sent(&state.db, &alert.id, &now_db).await;
        if jobs.is_empty() {
            continue;
        }
        let cat =
            alert.category_id.as_deref().and_then(|id| categories.iter().find(|c| c.id == id)).map(|c| c.name.as_str());
        let what = alert.input().describe(cat);
        let list: String = jobs
            .iter()
            .map(|j| {
                let company = j.company_id.as_deref().and_then(|id| companies.iter().find(|c| c.id == id)).map(|c| c.name.clone()).unwrap_or_default();
                let bits = [company, j.location_label(), if s.show_salary { j.salary_label(&s.currency) } else { String::new() }].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
                format!(
                    r#"<p style="margin:0 0 16px"><a href="{u}" style="color:#1d4ed8;font-weight:600;font-size:16px;text-decoration:none">{t}</a><br><span style="color:#6b6f76;font-size:14px">{b}</span></p>"#,
                    u = esc(&public_url(state, &s, &format!("/jobs/{}/", j.slug))),
                    t = esc(&j.title),
                    b = esc(&bits),
                )
            })
            .collect();
        let unsubscribe = public_url(state, &s, &format!("/jobs/alerts/unsubscribe/{}/", alert.token));
        let footer = format!(
            r#"<p style="margin:18px 0 0;color:#8a8f97;font-size:13px">You asked for {} emails of {}. <a href="{}" style="color:#8a8f97">Unsubscribe</a></p>"#,
            esc(&alert.frequency),
            esc(&what.to_lowercase()),
            esc(&unsubscribe)
        );
        let lead = format!(
            "{} new {} since the last email.",
            jobs.len(),
            if jobs.len() == 1 { "job matches" } else { "jobs match" }
        );
        let board = public_url(state, &s, "/jobs/");
        // The unsubscribe line goes last, under the button.
        let html = layout(&site, &lead, &[], "", &list, Some(("See all jobs", &board))).replacen(
            "</div></body>",
            &format!("{footer}</div></body>"),
            1,
        );
        let text = format!(
            "{lead}\n\n{}\n\nUnsubscribe: {unsubscribe}\n",
            jobs.iter()
                .map(|j| format!("{}\n{}\n", j.title, public_url(state, &s, &format!("/jobs/{}/", j.slug))))
                .collect::<Vec<_>>()
                .join("\n")
        );
        send(
            state,
            &alert.email,
            format!("{}: {}", what, jobs.first().map(|j| j.title.as_str()).unwrap_or("")),
            html,
            text,
        );
        sent += 1;
    }
    sent
}

/// The alert mailer: every ten minutes, send what is due.
pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        // Give the server a moment to finish starting.
        tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        loop {
            let n = run_alerts(&state).await;
            if n > 0 {
                tracing::info!("jobs: sent {n} job alert emails");
            }
            tokio::time::sleep(std::time::Duration::from_secs(600)).await;
        }
    });
}
