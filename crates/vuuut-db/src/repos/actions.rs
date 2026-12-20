//! Audit log (actions table).
//!
//! Settings → History reads it, and decides how long it is kept: the
//! `history_retention_days` setting (0 = for ever). Old entries are pruned
//! from [`record`] itself — at most once an hour per process — so a site
//! nobody opens the History screen on still keeps to its own rule.
use std::sync::atomic::{AtomicI64, Ordering};

use vuuut_core::{dates, ids, Result};
use crate::Db;

/// How many days of history to keep; `0` keeps everything.
pub const RETENTION_SETTING: &str = "history_retention_days";

/// The retention periods the settings screen offers, in days. Anything else
/// read from storage counts as "for ever": an audit log is never shortened
/// by a value nobody chose.
pub const RETENTION_DAYS: &[i64] = &[0, 30, 90, 180, 365, 730];

/// Unix seconds of the last prune this process ran.
static LAST_PRUNE: AtomicI64 = AtomicI64::new(0);

pub async fn record(
    pool: &Db,
    resource_type: &str,
    resource_id: &str,
    actor_id: &str,
    event: &str,
) -> Result<()> {
    let now = dates::now_db();
    let context = serde_json::json!({}).to_string();
    sqlx::query("INSERT INTO actions (id, resource_id, resource_type, actor_id, actor_type, event, context, created_at) VALUES (?, ?, ?, ?, 'user', ?, ?, ?)")
        .bind(&ids::new_id())
        .bind(resource_id)
        .bind(resource_type)
        .bind(actor_id)
        .bind(event)
        .bind(&context)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(super::dberr)?;
    prune_if_due(pool).await;
    Ok(())
}

/// A stored retention value reduced to one the screen offers.
pub fn retention_from(stored: &str) -> i64 {
    stored.trim().parse::<i64>().ok().filter(|d| RETENTION_DAYS.contains(d)).unwrap_or(0)
}

/// The retention rule as stored, read straight from the table — this crate
/// has the pool but not the settings cache.
pub async fn retention_days(pool: &Db) -> i64 {
    let sql = format!("SELECT value FROM {} WHERE `key` = ?", crate::settings_store::table_for(RETENTION_SETTING));
    // `value` is MEDIUMTEXT on MySQL, which arrives as a blob.
    let stored: Option<String> = sqlx::query_scalar::<_, crate::types::Text>(&sql)
        .bind(RETENTION_SETTING)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .map(|t| t.0);
    stored.as_deref().map(retention_from).unwrap_or(0)
}

/// Delete entries older than `days`. `days <= 0` deletes nothing.
pub async fn prune_older_than(pool: &Db, days: i64) -> Result<u64> {
    if days <= 0 {
        return Ok(0);
    }
    let cutoff = dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(days)));
    let res = sqlx::query("DELETE FROM actions WHERE created_at < ?")
        .bind(cutoff)
        .execute(pool)
        .await
        .map_err(super::dberr)?;
    Ok(res.rows_affected())
}

/// Apply the stored rule now, whatever the throttle says — for the settings
/// save, so a shorter period takes effect when it is chosen.
pub async fn prune_now(pool: &Db) -> Result<u64> {
    LAST_PRUNE.store(chrono::Utc::now().timestamp(), Ordering::Relaxed);
    prune_older_than(pool, retention_days(pool).await).await
}

async fn prune_if_due(pool: &Db) {
    let now = chrono::Utc::now().timestamp();
    let last = LAST_PRUNE.load(Ordering::Relaxed);
    if now - last < 3600 {
        return;
    }
    // Only the caller that wins the swap prunes; the rest carry on.
    if LAST_PRUNE.compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed).is_err() {
        return;
    }
    let _ = prune_older_than(pool, retention_days(pool).await).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_offered_periods_are_kept() {
        assert_eq!(retention_from("90"), 90);
        assert_eq!(retention_from(" 365 "), 365);
        assert_eq!(retention_from("0"), 0);
        // Not offered, negative, or not a number: keep everything.
        for bad in ["1", "-30", "", "forever", "99999"] {
            assert_eq!(retention_from(bad), 0, "{bad}");
        }
    }
}
