//! Apps → Institute Management System: what happens around the records —
//! emails, portal access, the other apps it works with, and report cards.
//!
//! * **Admissions** — an application sent from the site is acknowledged to
//!   the applicant (with its number, which the status page asks for) and
//!   announced to the institute's notify address. Every value is escaped
//!   into the HTML part; sending happens on a spawned task.
//! * **Portal access** — a student's or guardian's email becomes a site
//!   member through the regular signup path, and they get a magic link that
//!   opens the portal. The portal itself matches records by member or email
//!   (`vuuut_db::repos::ims::students_for_member`).
//! * **LMS** — a subject linked to a course in Apps → LMS enrols the
//!   program's students in it (`enrol_in_courses`).
//! * **E-commerce** — a fee plan linked to a store product: a paid order for
//!   that product, from a student's or guardian's email, settles that
//!   student's oldest open invoices of the plan ([`on_order_paid`], called
//!   from `ecom::on_paid`). The order is recorded against the payment, so a
//!   second call does nothing.
//! * **Report cards** — [`report`] gathers one student's published (or, for
//!   staff, all) exams with each subject's score and grade.

use crate::AppState;
use vuuut_core::ims::{self as rules, Settings};
use vuuut_db::repos::ims as repo;

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn site_url(state: &AppState) -> String {
    state.site_url().trim_end_matches('/').to_string()
}

/// An address inside the app, absolute.
pub fn public_url(state: &AppState, s: &Settings, internal: &str) -> String {
    vuuut_core::url::absolute(&site_url(state), &vuuut_core::url::base(&s.paths.public_path(internal)))
}

pub fn today() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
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
            tracing::warn!("ims: mail to {to} failed: {}", e.message());
        }
    });
}

/// The one email layout: the institute's name, a lead line, a table of
/// facts, and a button.
fn layout(name: &str, lead: &str, rows: &[(&str, String)], button: Option<(&str, &str)>) -> String {
    let table: String = rows
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!(r#"<tr><td style="padding:9px 0;color:#6b6f76;width:150px;vertical-align:top;border-top:1px solid #eceef1">{k}</td><td style="padding:9px 0;border-top:1px solid #eceef1">{}</td></tr>"#, esc(v)))
        .collect();
    let button = button
        .map(|(label, href)| format!(r#"<p style="margin:22px 0 0"><a href="{}" style="display:inline-block;background:#1e3a8a;color:#fff;text-decoration:none;padding:12px 22px;border-radius:999px;font-weight:600">{}</a></p>"#, esc(href), esc(label)))
        .unwrap_or_default();
    format!(
        r#"<!doctype html><html><body style="margin:0;background:#f2f4f7;font-family:-apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif;color:#15181d">
<div style="max-width:580px;margin:28px auto;background:#fff;border-radius:16px;padding:30px 30px 26px;border:1px solid #e3e6ea">
<p style="margin:0 0 6px;font-weight:700;font-size:17px">{name}</p>
<p style="margin:0 0 18px;color:#4b5058">{lead}</p>
<table style="width:100%;border-collapse:collapse;font-size:14px">{table}</table>{button}</div></body></html>"#,
        name = esc(name),
        lead = esc(lead),
    )
}

fn text_of(lead: &str, rows: &[(&str, String)], link: Option<&str>) -> String {
    let mut t = format!("{lead}\n\n");
    for (k, v) in rows.iter().filter(|(_, v)| !v.is_empty()) {
        t.push_str(&format!("{k}: {v}\n"));
    }
    if let Some(l) = link {
        t.push_str(&format!("\n{l}\n"));
    }
    t
}

/// The emails an application sends: a receipt to the applicant (when
/// Settings ask for it) and a notice to the institute.
pub async fn notify_application(
    state: &AppState,
    s: &Settings,
    id: &str,
    reference: &str,
    a: &rules::ApplicationInput,
    program: &str,
) {
    let rows = vec![
        ("Application number", reference.to_string()),
        (s.terms().program, program.to_string()),
        ("Applicant", a.name.clone()),
        ("Date of birth", rules::human_date(&a.dob)),
        ("Email", a.email.clone()),
        ("Phone", a.phone.clone()),
        (
            "Guardian",
            [a.guardian_name.as_str(), a.guardian_phone.as_str(), a.guardian_email.as_str()]
                .iter()
                .filter(|x| !x.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" · "),
        ),
        (
            "Previous school",
            [a.previous_school.as_str(), a.previous_result.as_str()]
                .iter()
                .filter(|x| !x.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" · "),
        ),
    ];
    if s.applicant_email {
        let status = public_url(state, s, "/institute/admissions/status/");
        let lead = format!("Thank you for applying to {}. We have your application and will be in touch. Keep your application number: you can check its progress at any time.", s.name);
        send(
            state,
            &a.email,
            format!("Your application to {} ({reference})", s.name),
            layout(&s.name, &lead, &rows, Some(("Check your application", &status))),
            text_of(&lead, &rows, Some(&status)),
        );
    }
    let to = if s.notify_email.is_empty() { s.email.clone() } else { s.notify_email.clone() };
    if !to.is_empty() {
        let admin = format!("{}/vuuut/ims/admissions/{id}/", site_url(state));
        let lead = format!("A new application arrived from the site for {program}.");
        let mut extra = rows.clone();
        extra.push(("Message", a.message.clone()));
        send(
            state,
            &to,
            format!("New application: {} ({reference})", a.name),
            layout(&s.name, &lead, &extra, Some(("Review it", &admin))),
            text_of(&lead, &extra, Some(&admin)),
        );
    }
}

/// Tells the applicant their application was accepted, enrolled or turned down.
pub fn notify_decision(state: &AppState, s: &Settings, app: &repo::Application, program: &str) {
    let lead = match app.status.as_str() {
        "accepted" => format!(
            "Good news: your application to {} has been accepted. We will contact you about the next steps.",
            s.name
        ),
        "enrolled" => format!("Welcome to {}. You are now enrolled — your student record is ready.", s.name),
        "rejected" => {
            format!("Thank you for applying to {}. We are sorry that we cannot offer a place this time.", s.name)
        }
        _ => return,
    };
    let rows = vec![
        ("Application number", app.reference.clone()),
        (s.terms().program, program.to_string()),
        ("Applicant", app.name.clone()),
    ];
    let portal = (app.status == "enrolled" && s.portal).then(|| public_url(state, s, "/institute/portal/"));
    send(
        state,
        &app.email,
        format!("Your application to {} ({})", s.name, app.reference),
        layout(&s.name, &lead, &rows, portal.as_deref().map(|p| ("Open the student portal", p))),
        text_of(&lead, &rows, portal.as_deref()),
    );
}

/// Makes the student's (or else the guardian's) email a member, links the
/// record, and emails a magic link that opens the portal. Returns the email
/// the link went to.
pub async fn give_portal_access(state: &AppState, s: &Settings, student: &repo::Student) -> Option<String> {
    let email = if !student.email.is_empty() { student.email.clone() } else { student.guardian_email.clone() };
    if email.is_empty() {
        return None;
    }
    let name = if email == student.email { student.name.clone() } else { student.guardian_name.clone() };
    let (member_id, created) = crate::members::ensure_member_for_purchase(state, &email, Some(&name)).await?;
    if let Err(e) = repo::set_student_member(&state.db, &student.id, Some(&member_id)).await {
        tracing::error!("ims: linking {} to a member failed: {}", student.admission_no, e.message());
    }
    let portal = s.paths.public_path("/institute/portal/");
    let action = if created { "signup" } else { "signin" };
    if let Some(link) = crate::members::magic_link_for(state, &email, action, &portal).await {
        let (bg, to) = (state.clone(), email.clone());
        tokio::spawn(async move {
            let sent = if created {
                crate::members::send_signup_email(&bg, &to, &link).await
            } else {
                crate::members::send_signin_email(&bg, &to, &link).await
            };
            if let Err(e) = sent {
                tracing::warn!("ims: portal access email to {to} failed: {}", e.message());
            }
        });
    }
    Some(email)
}

/// Enrols a program's students — those with a linked member — in the LMS
/// courses its subjects point at. Returns how many enrolments were made.
pub async fn enrol_in_courses(state: &AppState, program_id: &str) -> usize {
    let subjects = repo::subjects_for_program(&state.db, program_id).await;
    let ids: Vec<String> = subjects.iter().filter_map(|s| s.lms_course_id.clone()).collect();
    if ids.is_empty() {
        return 0;
    }
    let courses = vuuut_db::repos::lms::courses_by_ids(&state.db, &ids).await;
    let (students, _) = repo::browse_students(
        &state.db,
        &repo::StudentQuery { program_id: Some(program_id), status: Some("active"), limit: 5000, ..Default::default() },
    )
    .await;
    let mut n = 0;
    for st in students.iter().filter(|s| s.member_id.is_some()) {
        let member = st.member_id.as_deref().unwrap_or_default();
        for c in &courses {
            if vuuut_db::repos::lms::enrollment(&state.db, &c.id, member).await.is_some() {
                continue;
            }
            match vuuut_db::repos::lms::enroll(&state.db, c, member, "ims", None).await {
                Ok(_) => n += 1,
                Err(e) => tracing::error!("ims: enrolling {} in {} failed: {}", st.admission_no, c.slug, e.message()),
            }
        }
    }
    n
}

/// A paid store order that includes a product linked to a fee plan settles
/// the buyer's student's oldest open invoices of that plan. The buyer is
/// matched by email (student or guardian); an admission number in the
/// order note picks the child when one guardian has several.
pub async fn on_order_paid(state: &AppState, order: &vuuut_db::repos::ecom::Order) -> usize {
    if order.email.is_empty() || repo::order_recorded(&state.db, &order.id).await {
        return 0;
    }
    let items = vuuut_db::repos::ecom::order_items(&state.db, &order.id).await;
    let pids: Vec<String> = items.iter().filter_map(|i| i.product_id.clone()).collect();
    let plans = repo::plans_for_products(&state.db, &pids).await;
    if plans.is_empty() {
        return 0;
    }
    let mut students = repo::students_for_member(&state.db, "", &order.email).await;
    let note = order.note.to_uppercase();
    students.sort_by_key(|s| !note.contains(&s.admission_no.to_uppercase()));
    let today = today();
    let mut settled = 0;
    for item in &items {
        let Some(plan) =
            item.product_id.as_deref().and_then(|pid| plans.iter().find(|p| p.product_id.as_deref() == Some(pid)))
        else {
            continue;
        };
        let mut left = item.total_cents;
        'students: for st in &students {
            let mut open: Vec<repo::Invoice> = repo::invoices_for_student(&state.db, &st.id)
                .await
                .into_iter()
                .filter(|i| i.is_open() && i.plan_id.as_deref() == Some(plan.id.as_str()))
                .collect();
            open.sort_by(|a, b| a.due_on.cmp(&b.due_on).then(a.issued_on.cmp(&b.issued_on)));
            for inv in open {
                if left <= 0 {
                    break 'students;
                }
                let pay = left.min(inv.balance());
                if pay <= 0 {
                    continue;
                }
                match repo::record_payment(
                    &state.db,
                    &inv,
                    pay,
                    "online",
                    &format!("Order #{}", order.number),
                    &today,
                    "Paid in the store",
                    Some(&order.id),
                )
                .await
                {
                    Ok(_) => {
                        left -= pay;
                        settled += 1;
                    }
                    Err(e) => tracing::error!(
                        "ims: recording order {} against {} failed: {}",
                        order.number,
                        inv.number,
                        e.message()
                    ),
                }
            }
        }
    }
    if settled > 0 {
        vuuut_db::repos::ecom::add_event(
            &state.db,
            &order.id,
            "fees",
            &format!("Settled {settled} fee invoice(s) in the Institute Management System."),
            "",
        )
        .await;
    }
    settled
}

// ---------------------------------------------------------------------------
// report cards
// ---------------------------------------------------------------------------

/// One subject on one exam.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ReportLine {
    pub subject: String,
    pub code: String,
    pub score: String,
    pub max: i64,
    pub percent: f64,
    pub grade: String,
    pub point: f64,
    pub absent: bool,
    pub passed: bool,
    pub remark: String,
}

/// One exam's report card.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Report {
    pub exam_id: String,
    pub exam: String,
    pub term: String,
    pub when: String,
    pub published: bool,
    pub lines: Vec<ReportLine>,
    pub summary: rules::Summary,
}

/// A student's report cards, newest exam first: only published exams unless
/// `all` (staff).
pub async fn report(state: &AppState, s: &Settings, student: &repo::Student, all: bool) -> Vec<Report> {
    let scores = repo::scores_for_student(&state.db, &student.id).await;
    if scores.is_empty() {
        return Vec::new();
    }
    let exams = repo::exams(&state.db).await;
    let subjects = repo::subjects(&state.db).await;
    let scale = repo::scale(&state.db, s.kind).await;
    let mut out = Vec::new();
    for e in exams.iter().filter(|e| all || e.is_published()) {
        let mine: Vec<&repo::Score> = scores.iter().filter(|x| x.exam_id == e.id).collect();
        if mine.is_empty() {
            continue;
        }
        let mut lines = Vec::new();
        let mut calc = Vec::new();
        let mut ordered: Vec<(&repo::Score, Option<&repo::Subject>)> =
            mine.iter().map(|x| (*x, subjects.iter().find(|s| s.id == x.subject_id))).collect();
        ordered.sort_by_key(|(_, sub)| sub.map(|s| (s.sort_order, s.code.clone(), s.name.clone())).unwrap_or_default());
        for (x, sub) in ordered {
            let pct = if x.absent != 0 { 0.0 } else { rules::percent(x.score, e.max_marks) };
            let g = rules::grade_for(&scale, pct);
            lines.push(ReportLine {
                subject: sub.map(|s| s.name.clone()).unwrap_or_else(|| "(removed subject)".into()),
                code: sub.map(|s| s.code.clone()).unwrap_or_default(),
                score: if x.absent != 0 { "Absent".into() } else { rules::score_label(x.score) },
                max: e.max_marks,
                percent: pct,
                grade: g.map(|g| g.letter.clone()).unwrap_or_default(),
                point: g.map(|g| g.point).unwrap_or(0.0),
                absent: x.absent != 0,
                passed: x.absent == 0 && pct + 1e-9 >= s.pass_percent as f64,
                remark: x.remark.clone(),
            });
            calc.push(rules::Line {
                score: x.score,
                max: e.max_marks,
                absent: x.absent != 0,
                credits: sub.map(|s| s.credits).unwrap_or(0),
            });
        }
        out.push(Report {
            exam_id: e.id.clone(),
            exam: e.name.clone(),
            term: e.term.clone(),
            when: rules::date_range(&e.starts_on, &e.ends_on),
            published: e.is_published(),
            summary: rules::summarise(&calc, &scale, s.pass_percent),
            lines,
        });
    }
    out
}
