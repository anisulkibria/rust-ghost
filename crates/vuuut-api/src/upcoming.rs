//! What this site is going to do next, without anybody asking it to.
//!
//! Scheduled posts, reminders, journeys, retries: each has a timer of its own
//! somewhere, and each timer only runs while the site does. A hosting
//! platform stops a site nobody visits, so before it does it asks here when
//! the site next has work, and starts it again in time.
//!
//! **A new timer has to be added to [`all`].** One that is missing still
//! works on a server that is always on, and quietly runs late on a hosted
//! one. The platform also wakes every site once a day, so late is at most a
//! day, not for ever.
use crate::AppState;
use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use vuuut_core::dates;

/// One thing the site will do.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Upcoming {
    /// `post`, `share`, `booking_reminder`…
    pub kind: &'static str,
    /// What a person would call it.
    pub title: String,
    pub at: DateTime<Utc>,
    /// Worth showing on a screen. Retries and polling are not.
    pub listed: bool,
}

/// How many of each kind are read. The first is what matters for waking up;
/// the rest are for the screen.
const EACH: i64 = 25;

fn when(at: &str) -> Option<DateTime<Utc>> {
    dates::from_db_string(at).or_else(|| DateTime::parse_from_rfc3339(at).ok().map(|d| d.with_timezone(&Utc)))
}

/// `(title, time)` rows, read as text so both databases give the same thing.
async fn pairs(state: &AppState, sql: &str) -> Vec<(String, DateTime<Utc>)> {
    pairs_after(state, sql, None).await
}

/// Queries that failed since the last call. A failed one only means a site
/// that may wake late, so [`all`] logs it and goes on; a test asks here that
/// there were none.
#[doc(hidden)]
pub fn failures() -> Vec<String> {
    std::mem::take(&mut *FAILED.lock().unwrap_or_else(|p| p.into_inner()))
}

static FAILED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// The same, with a time bound first: rows from now on.
async fn pairs_after(state: &AppState, sql: &str, after: Option<String>) -> Vec<(String, DateTime<Utc>)> {
    let sql = vuuut_db::dialect::sql_owned(sql);
    let mut query = sqlx::query_as::<_, (Option<vuuut_db::types::Text>, Option<vuuut_db::types::Text>)>(&sql);
    if let Some(after) = after {
        query = query.bind(after);
    }
    match query.bind(EACH).fetch_all(&state.db).await {
        Ok(rows) => rows
            .into_iter()
            .filter_map(|(title, at)| Some((title.map(|t| t.0).unwrap_or_default(), when(&at?.0)?)))
            .collect(),
        Err(e) => {
            tracing::warn!("upcoming: {e} in {sql}");
            let mut failed = FAILED.lock().unwrap_or_else(|p| p.into_inner());
            if failed.len() < 50 {
                failed.push(format!("{e} in {sql}"));
            }
            Vec::new()
        }
    }
}

fn now_db() -> Option<String> {
    Some(dates::now_db())
}

/// When the site next has to be running, if ever.
///
/// Work that has been due for a while is left out. It is waiting on something
/// other than the clock (a tool switched off with a step still pending, a
/// service that keeps refusing), and counting it would keep the site awake
/// for ever.
pub fn next(all: &[Upcoming], now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    all.iter().map(|u| u.at).filter(|at| *at > now - Duration::minutes(15)).min()
}

/// Everything ahead, soonest first.
pub async fn all(state: &AppState) -> Vec<Upcoming> {
    let mut out: Vec<Upcoming> = Vec::new();
    let mut add = |kind: &'static str, listed: bool, rows: Vec<(String, DateTime<Utc>)>| {
        out.extend(rows.into_iter().map(|(title, at)| Upcoming { kind, title, at, listed }));
    };

    // `admin_ui::schedule`
    add(
        "post",
        true,
        pairs(state, "SELECT title, published_at FROM posts WHERE status = 'scheduled' AND published_at IS NOT NULL ORDER BY published_at LIMIT ?").await,
    );
    add(
        "share",
        true,
        pairs(state, "SELECT body, send_at FROM social_shares WHERE status = 'scheduled' AND send_at IS NOT NULL ORDER BY send_at LIMIT ?").await,
    );

    // Reminders go out a set number of hours before.
    let booking = crate::booking::settings(state);
    if booking.enabled && booking.reminder_hours > 0 {
        let before = Duration::hours(booking.reminder_hours);
        let rows = pairs_after(state, "SELECT name, starts_at FROM booking_bookings WHERE status = 'confirmed' AND reminded_at IS NULL AND starts_at > ? ORDER BY starts_at LIMIT ?", now_db()).await;
        add("booking_reminder", true, rows.into_iter().map(|(t, at)| (t, at - before)).collect());
    }
    let events = crate::events::settings(state);
    if events.enabled && events.reminder_hours > 0 {
        let before = Duration::hours(events.reminder_hours);
        let rows = pairs_after(state, "SELECT e.title, r.occurrence FROM event_registrations r JOIN events e ON e.id = r.event_id WHERE r.status = 'confirmed' AND r.reminded_at IS NULL AND r.occurrence > ? GROUP BY e.title, r.occurrence ORDER BY r.occurrence LIMIT ?", now_db()).await;
        add("event_reminder", true, rows.into_iter().map(|(t, at)| (t, at - before)).collect());
    }

    for feed in vuuut_db::repos::property_feeds::feeds(&state.db).await {
        if feed.active() && feed.sync_minutes > 0 {
            let at = match feed.last_sync_at.as_deref().and_then(when) {
                Some(last) => last + Duration::minutes(feed.sync_minutes),
                None => Utc::now(),
            };
            add("property_feed", true, vec![(feed.name.clone(), at)]);
        }
    }

    // Alert emails: due a fixed time after the last look. The instant ones
    // follow a new listing, and nothing adds a listing while the site sleeps.
    let gap = |frequency: &str| if frequency == "weekly" { Duration::hours(157) } else { Duration::hours(23) };
    let alerts = [
        "SELECT frequency, COALESCE(last_sent_at, created_at) FROM job_alerts WHERE status = 'active' ORDER BY COALESCE(last_sent_at, created_at) LIMIT ?",
        "SELECT frequency, COALESCE(last_checked_at, last_sent_at, created_at) FROM property_saved_searches WHERE frequency IN ('daily', 'weekly') ORDER BY COALESCE(last_checked_at, last_sent_at, created_at) LIMIT ?",
    ];
    for sql in alerts {
        let rows = pairs(state, sql).await;
        add("alert", false, rows.into_iter().map(|(f, at)| (String::new(), at + gap(&f))).collect());
    }

    add(
        "journey",
        false,
        pairs(state, "SELECT id, wake_at FROM crm_journey_runs WHERE status = 'waiting' ORDER BY wake_at LIMIT ?")
            .await,
    );
    add(
        "automation",
        false,
        pairs(
            state,
            "SELECT id, ready_at FROM automation_run_steps WHERE status = 'pending' ORDER BY ready_at LIMIT ?",
        )
        .await,
    );
    add(
        "gift",
        true,
        pairs(
            state,
            "SELECT kind, due_at FROM gift_jobs WHERE sent_at IS NULL AND attempts < 12 ORDER BY due_at LIMIT ?",
        )
        .await
        .into_iter()
        .map(|(kind, at)| (if kind == "deliver" { "Gift delivery" } else { "Gift reminder" }.to_string(), at))
        .collect(),
    );

    // Unfinished conversations with other services.
    add(
        "newsletter_figures",
        false,
        pairs(state, "SELECT id, updated_at FROM analytics_jobs WHERE status IN ('pending', 'running') AND attempts < 12 ORDER BY updated_at LIMIT ?").await,
    );
    add(
        "analytics",
        false,
        pairs(state, "SELECT id, available_at FROM click_outbox WHERE state = 'pending' ORDER BY available_at LIMIT ?")
            .await,
    );
    add(
        "social_web",
        false,
        pairs(state, "SELECT id, next_attempt_at FROM federation_deliveries WHERE delivered_at IS NULL AND attempts < 12 ORDER BY next_attempt_at LIMIT ?").await,
    );

    let schedule = crate::backups::Schedule::from_settings(state);
    if let Some(at) = crate::backups::next_due(schedule, &crate::backups::list(state).await) {
        add("backup", true, vec![("Backup".into(), at)]);
    }

    out.sort_by_key(|u| u.at);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stuck_work_does_not_keep_a_site_awake() {
        let now = Utc::now();
        let at = |minutes: i64| Upcoming {
            kind: "post",
            title: String::new(),
            at: now + Duration::minutes(minutes),
            listed: true,
        };
        assert_eq!(next(&[at(-600), at(90), at(200)], now), Some(at(90).at));
        assert_eq!(next(&[at(-2), at(90)], now), Some(at(-2).at), "just due is due");
        assert_eq!(next(&[at(-600)], now), None);
        assert_eq!(next(&[], now), None);
    }
}
