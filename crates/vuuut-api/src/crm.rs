//! CRM & Automations: the engine and the public half.
//!
//! The engine is one loop (`spawn`), every 30 seconds:
//!
//! 1. **sync** — read new rows from the other tools into contacts and
//!    timeline events (`repo::sync`);
//! 2. **trigger** — every unprocessed event is offered to every active
//!    journey; a match (and, if the journey has one, a segment match) enrols
//!    the contact, once per journey;
//! 3. **advance** — every run whose wake time has come executes steps until
//!    it reaches a wait, a failed condition or the end.
//!
//! Journey email is marketing email: it is never sent to a contact who
//! unsubscribed, a suppressed address or a member with email disabled, and
//! every message carries a one-click unsubscribe link (`/crm/unsubscribe/…`,
//! the only public route here, addressed by a random per-contact token).

use crate::AppState;
use axum::{
    extract::{Path, State},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use vuuut_core::crm::{self as rules, MergeData, Step};
use vuuut_db::repos::crm as repo;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        // Events recorded before this start were either handled by the last
        // run or predate every journey; the first sync below records the
        // backlog, which journeys then see as new. That backlog is history,
        // not news, so it is marked seen before journeys look at the queue.
        let first = repo::sync(&state.db).await;
        if first.events > 0 {
            tracing::info!("crm: imported {} event(s), {} new contact(s)", first.events, first.contacts);
        }
        repo::mark_all_processed(&state.db).await;
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
            tick(&state).await;
        }
    });
}

/// One pass of the engine. Also run from the admin after a change that
/// should show at once (enrolling by hand, say). Never runs twice at once.
pub async fn tick(state: &AppState) {
    if RUNNING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let report = repo::sync(&state.db).await;
    if report.events > 0 {
        tracing::debug!("crm: {} new event(s), {} new contact(s)", report.events, report.contacts);
    }
    trigger(state).await;
    advance(state).await;
    RUNNING.store(false, std::sync::atomic::Ordering::SeqCst);
}

/// Bring the CRM up to date before a page is drawn, at most every 15 s.
pub async fn refresh(state: &AppState) {
    static LAST: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
    {
        let mut last = LAST.lock().unwrap();
        if last.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(15)) {
            return;
        }
        *last = Some(std::time::Instant::now());
    }
    tick(state).await;
}

async fn trigger(state: &AppState) {
    let journeys = repo::active_journeys(&state.db).await;
    loop {
        let events = repo::unprocessed_events(&state.db, 500).await;
        if events.is_empty() {
            break;
        }
        for e in &events {
            for j in &journeys {
                if !j.trigger.matches(&e.kind, &e.detail) {
                    continue;
                }
                if !j.trigger.segment_id.is_empty() {
                    let Some(seg) = repo::find_segment(&state.db, &j.trigger.segment_id).await else { continue };
                    if !repo::contact_matches(&state.db, &e.contact_id, &seg.segment).await {
                        continue;
                    }
                }
                repo::enroll(&state.db, &j.id, &e.contact_id).await;
            }
        }
        let ids: Vec<String> = events.iter().map(|e| e.id.clone()).collect();
        repo::mark_processed(&state.db, &ids).await;
        if events.len() < 500 {
            break;
        }
    }
}

async fn advance(state: &AppState) {
    for _ in 0..10 {
        let runs = repo::due_runs(&state.db, 200).await;
        if runs.is_empty() {
            return;
        }
        for run in runs {
            run_one(state, run).await;
        }
    }
}

async fn run_one(state: &AppState, run: repo::Run) {
    let Some(journey) = repo::find_journey(&state.db, &run.journey_id).await else {
        repo::update_run(&state.db, &run.id, run.step, "exited", &run.wake_at, "The journey was deleted.").await;
        return;
    };
    if journey.status != "active" {
        // Paused: hold the run where it is and look again in a minute.
        repo::update_run(&state.db, &run.id, run.step, "waiting", &repo::from_now_secs(60), "").await;
        return;
    }
    let Some(contact) = repo::find_contact(&state.db, &run.contact_id).await else {
        repo::update_run(&state.db, &run.id, run.step, "exited", &run.wake_at, "The contact was deleted.").await;
        return;
    };
    let mut step = run.step.max(0) as usize;
    // A run normally sits on the step *after* a wait; executing a wait just
    // schedules the wake-up.
    while step < journey.steps.len() {
        let s = &journey.steps[step];
        match execute(state, &journey, &contact, s).await {
            Ok(Flow::Next) => step += 1,
            Ok(Flow::Sleep(secs)) => {
                repo::update_run(&state.db, &run.id, (step + 1) as i64, "waiting", &repo::from_now_secs(secs), "")
                    .await;
                return;
            }
            Ok(Flow::Exit(why)) => {
                repo::update_run(&state.db, &run.id, step as i64, "exited", &run.wake_at, &why).await;
                return;
            }
            Err(e) => {
                // Same step, same run: a retry after a mail outage, say. A
                // step that keeps failing is given up on after three tries.
                let attempts = if step as i64 == run.step { run.attempts + 1 } else { 1 };
                tracing::warn!(
                    "crm: journey {} step {} for {} (try {attempts}): {e}",
                    journey.id,
                    step + 1,
                    contact.id
                );
                if attempts >= MAX_ATTEMPTS {
                    repo::update_run(&state.db, &run.id, step as i64, "failed", &run.wake_at, &e).await;
                } else {
                    let wake = repo::from_now_secs(RETRY_SECS * attempts);
                    if step as i64 != run.step {
                        repo::update_run(&state.db, &run.id, step as i64, "waiting", &wake, &e).await;
                    }
                    repo::retry_run(&state.db, &run.id, step as i64, &wake, &format!("Will retry: {e}")).await;
                }
                return;
            }
        }
    }
    repo::update_run(&state.db, &run.id, step as i64, "done", &run.wake_at, "").await;
}

const MAX_ATTEMPTS: i64 = 3;
const RETRY_SECS: i64 = 15 * 60;

enum Flow {
    Next,
    Sleep(i64),
    Exit(String),
}

async fn merge_data(state: &AppState, contact: &repo::Contact) -> (String, String) {
    let site = state.settings.get_str("title").unwrap_or_default();
    let owner = match &contact.owner_id {
        Some(o) => repo::staff_email(&state.db, o).await.map(|(n, _)| n).unwrap_or_default(),
        None => String::new(),
    };
    (site, owner)
}

async fn execute(
    state: &AppState,
    journey: &repo::Journey,
    contact: &repo::Contact,
    step: &Step,
) -> Result<Flow, String> {
    let db = &state.db;
    let (site, owner_name) = merge_data(state, contact).await;
    let d = MergeData {
        name: &contact.name,
        email: &contact.email,
        company: &contact.company_name,
        site_title: &site,
        owner_name: &owner_name,
    };
    let err = |e: vuuut_core::VuuutError| e.message();
    match step {
        Step::Wait { .. } => Ok(Flow::Sleep(step.delay_secs())),
        Step::Email { subject, body } => {
            // An opted-out contact skips the email, not the journey: the
            // task, the tag and the owner alert after it still happen.
            if contact.unsubscribed != 0 || repo::is_suppressed(db, &contact.email, contact.member_id.as_deref()).await
            {
                return Ok(Flow::Next);
            }
            send_marketing(state, contact, &rules::merge(subject, &d), &rules::merge(body, &d), Some(&journey.name))
                .await?;
            Ok(Flow::Next)
        }
        Step::AddTag { tag } => repo::add_tag(db, &contact.id, tag).await.map(|_| Flow::Next).map_err(err),
        Step::RemoveTag { tag } => repo::remove_tag(db, &contact.id, tag).await.map(|_| Flow::Next).map_err(err),
        Step::SetStage { stage } => {
            repo::set_stage(db, &contact.id, stage, "journey").await.map(|_| Flow::Next).map_err(err)
        }
        Step::AddScore { points } => {
            repo::add_manual_score(db, &contact.id, *points).await.map(|_| Flow::Next).map_err(err)
        }
        Step::AssignOwner { owner_id } => {
            let owner = if owner_id.is_empty() {
                // Round robin over staff: whoever owns the fewest contacts.
                let staff = repo::staff(db).await;
                let mut best: Option<(i64, String)> = None;
                for (id, _) in staff {
                    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM crm_contacts WHERE owner_id = ?")
                        .bind(&id)
                        .fetch_one(db)
                        .await
                        .unwrap_or(0);
                    if best.as_ref().is_none_or(|(b, _)| n < *b) {
                        best = Some((n, id));
                    }
                }
                best.map(|(_, id)| id)
            } else {
                Some(owner_id.clone())
            };
            repo::set_owner(db, &contact.id, owner.as_deref()).await.map(|_| Flow::Next).map_err(err)
        }
        Step::CreateTask { title, due_days } => {
            let due =
                format!("{} 17:00:00", (chrono::Utc::now() + chrono::Duration::days(*due_days)).format("%Y-%m-%d"));
            repo::add_activity(
                db,
                &repo::ActivityInput {
                    kind: "task".into(),
                    subject: rules::merge(title, &d),
                    body: format!("Created by the journey “{}”.", journey.name),
                    contact_id: Some(contact.id.clone()),
                    owner_id: contact.owner_id.clone(),
                    due_at: Some(due),
                    ..Default::default()
                },
                "",
            )
            .await
            .map(|_| Flow::Next)
            .map_err(err)
        }
        Step::CreateDeal { title, value_cents } => {
            let cfg = repo::config(db).await;
            repo::save_deal(
                db,
                None,
                &repo::DealInput {
                    title: rules::merge(title, &d),
                    value_cents: *value_cents,
                    stage: cfg.first_stage().to_string(),
                    contact_id: Some(contact.id.clone()),
                    owner_id: contact.owner_id.clone(),
                    ..Default::default()
                },
                &cfg,
            )
            .await
            .map(|_| Flow::Next)
            .map_err(err)
        }
        Step::NotifyOwner { subject, body } => {
            let to = match &contact.owner_id {
                Some(o) => repo::staff_email(db, o).await.map(|(_, e)| e),
                None => None,
            };
            // No owner: tell the site's owner, so nobody's lead goes unseen.
            let to = match to {
                Some(t) => t,
                None => sqlx::query_scalar::<_, String>("SELECT u.email FROM users u JOIN roles_users ru ON ru.user_id = u.id JOIN roles r ON r.id = ru.role_id WHERE r.name = 'Owner' LIMIT 1")
                    .fetch_optional(db).await.ok().flatten().unwrap_or_default(),
            };
            if to.is_empty() {
                return Ok(Flow::Next);
            }
            let link = format!("{}/vuuut/crm/contacts/{}/", state.site_url().trim_end_matches('/'), contact.id);
            let text = format!("{}\n\nOpen the contact: {link}", rules::merge(body, &d));
            let html = wrap(&site, &format!("{}<p style=\"margin:22px 0 0\"><a href=\"{}\" style=\"background:#15171a;color:#fff;padding:10px 16px;border-radius:999px;text-decoration:none\">Open {}</a></p>", paragraphs(&rules::merge(body, &d)), esc(&link), esc(contact.display_name())), "");
            deliver(state, &to, &rules::merge(subject, &d), html, text).await?;
            Ok(Flow::Next)
        }
        Step::Condition { rule } => {
            let seg = rules::Segment { all: true, rules: vec![rule.clone()] };
            if repo::contact_matches(db, &contact.id, &seg).await {
                Ok(Flow::Next)
            } else {
                Ok(Flow::Exit(format!("Did not match: {}", seg.describe())))
            }
        }
    }
}

fn paragraphs(text: &str) -> String {
    vuuut_render::markdown::to_html(text)
}

fn wrap(site: &str, body: &str, footer: &str) -> String {
    format!(
        r#"<!doctype html><html><body style="margin:0;background:#f4f2ee;font-family:-apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif;color:#1b1f1d;line-height:1.55">
<div style="max-width:580px;margin:28px auto;background:#fff;border-radius:16px;padding:30px 30px 26px;border:1px solid #e7e2d9">{body}</div>
<p style="text-align:center;color:#8a867d;font-size:12px;margin:0 0 28px">{site}{footer}</p></body></html>"#,
        site = esc(site)
    )
}

async fn deliver(state: &AppState, to: &str, subject: &str, html: String, text: String) -> Result<(), String> {
    let site_title = state.settings.get_str("title").unwrap_or_default();
    let cfg = repo::config(&state.db).await;
    let from = if cfg.from_name.is_empty() { site_title } else { cfg.from_name.clone() };
    let mail = vuuut_mail::MailConfig::from_settings(&state.settings, &from, &state.site_url());
    let msg = vuuut_mail::Message { to: to.to_string(), subject: subject.to_string(), html, text };
    vuuut_mail::send(&mail, &msg).await.map_err(|e| e.message())
}

pub fn unsubscribe_url(state: &AppState, token: &str) -> String {
    format!("{}/crm/unsubscribe/{token}/", state.site_url().trim_end_matches('/'))
}

/// Send one marketing email to a contact, honouring every opt-out, and record
/// it on the timeline. `journey` is the journey's name, or None for a message
/// written by staff (which is recorded as an activity by the caller).
pub async fn send_marketing(
    state: &AppState,
    contact: &repo::Contact,
    subject: &str,
    body_md: &str,
    journey: Option<&str>,
) -> Result<(), String> {
    if contact.unsubscribed != 0 {
        return Err("The contact unsubscribed from marketing email.".into());
    }
    if repo::is_suppressed(&state.db, &contact.email, contact.member_id.as_deref()).await {
        return Err("The address is suppressed (bounced, complained or email disabled).".into());
    }
    let site = state.settings.get_str("title").unwrap_or_default();
    let unsub = unsubscribe_url(state, &contact.unsub_token);
    let html = wrap(
        &site,
        &paragraphs(body_md),
        &format!(r#" · <a href="{}" style="color:#8a867d">Unsubscribe</a>"#, esc(&unsub)),
    );
    let text = format!("{body_md}\n\n—\n{site}\nUnsubscribe: {unsub}");
    deliver(state, &contact.email, subject, html, text).await?;
    // A message staff wrote is recorded by the caller as an activity.
    if let Some(j) = journey {
        repo::log_event(
            &state.db,
            &contact.id,
            "email_sent",
            &vuuut_core::ids::new_id(),
            &format!("Sent “{subject}” · {j}"),
            "",
            "",
            0,
            "",
        )
        .await;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// public: one-click unsubscribe
// ---------------------------------------------------------------------------

pub fn public_router() -> Router<AppState> {
    Router::new().route("/crm/unsubscribe/{token}/", get(unsubscribe_page).post(unsubscribe_post))
}

fn page(site: &str, title: &str, body: &str) -> Response {
    let mut r = Html(format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>{title} · {site}</title>
<style>body{{margin:0;min-height:100vh;display:grid;place-items:center;background:#f4f2ee;font-family:-apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif;color:#1b1f1d}}main{{max-width:440px;margin:24px;background:#fff;border:1px solid #e7e2d9;border-radius:20px;padding:32px;text-align:center}}h1{{font-size:22px;margin:0 0 10px}}p{{color:#5d5a53;line-height:1.55}}button{{font:inherit;background:#15171a;color:#fff;border:0;border-radius:999px;padding:11px 20px;cursor:pointer}}</style></head>
<body><main><h1>{title}</h1>{body}</main></body></html>"#,
        site = esc(site),
        title = esc(title),
    ))
    .into_response();
    r.headers_mut().insert(axum::http::header::CACHE_CONTROL, "no-store".parse().unwrap());
    r
}

async fn unsubscribe_page(State(state): State<AppState>, Path(token): Path<String>) -> Response {
    let site = state.settings.get_str("title").unwrap_or_default();
    match repo::find_contact_by_token(&state.db, &token).await {
        None => page(&site, "Link not recognised", "<p>This unsubscribe link is not valid any more.</p>"),
        Some(c) if c.unsubscribed != 0 => page(
            &site,
            "You're unsubscribed",
            &format!("<p>{} will not get marketing email from {} again.</p>", esc(&c.email), esc(&site)),
        ),
        // A GET only asks: mail scanners follow links, and a scanner must not
        // unsubscribe anyone. The button (and RFC 8058 one-click POST) does.
        Some(c) => page(
            &site,
            "Unsubscribe?",
            &format!(
                r#"<p>Stop marketing email from {site} to {email}?</p><form method="post"><button type="submit">Unsubscribe</button></form>"#,
                site = esc(&site),
                email = esc(&c.email)
            ),
        ),
    }
}

async fn unsubscribe_post(State(state): State<AppState>, Path(token): Path<String>) -> Response {
    let site = state.settings.get_str("title").unwrap_or_default();
    match repo::find_contact_by_token(&state.db, &token).await {
        None => page(&site, "Link not recognised", "<p>This unsubscribe link is not valid any more.</p>"),
        Some(c) => {
            if c.unsubscribed == 0 {
                let _ = repo::set_unsubscribed(&state.db, &c.id, true).await;
            }
            page(
                &site,
                "You're unsubscribed",
                &format!("<p>{} will not get marketing email from {} again.</p>", esc(&c.email), esc(&site)),
            )
        }
    }
}
