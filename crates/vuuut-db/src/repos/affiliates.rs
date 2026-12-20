//! Affiliate Marketing: affiliates, their visits, referrals and
//! payouts, the creatives they are offered, and cloaked links.
//!
//! Every value is bound; the few fragments written into SQL come from fixed
//! lists here. Money is summed in Rust, never with `SUM()`, which comes back
//! as DECIMAL on MySQL. A referral is unique per (kind, reference), so the
//! same order, member or payment can never be credited twice — an insert
//! that collides is reported as "already credited", not as an error. The
//! rules for every column are `vuuut_core::affiliates`.

use super::dberr;
use crate::types::Text;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::affiliates::{self as rules, AffiliateInput, CreativeInput, LinkInput, Rate, RateType};
use vuuut_core::{dates, ids, Result};

// ---------------------------------------------------------------------------
// affiliates
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Affiliate {
    pub id: String,
    pub member_id: String,
    pub code: String,
    pub name: String,
    pub email: String,
    pub status: String,
    pub rate_type: String,
    pub rate: i64,
    pub payment_email: String,
    pub website: String,
    // MEDIUMTEXT: MySQL hands these back as BLOB.
    #[sqlx(try_from = "Text")]
    pub promotion: String,
    #[sqlx(try_from = "Text")]
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Affiliate {
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }
    /// Their own rate, or `None` for the programme's.
    pub fn own_rate(&self) -> Option<Rate> {
        match self.rate_type.as_str() {
            "percentage" | "flat" => Some(Rate { kind: RateType::from_key(&self.rate_type), value: self.rate }),
            _ => None,
        }
    }
    pub fn rate(&self, s: &rules::Settings) -> Rate {
        self.own_rate().unwrap_or(s.rate)
    }
    pub fn initials(&self) -> String {
        self.name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase()
    }
}

const COLS: &str = "id, member_id, code, name, email, status, rate_type, rate, payment_email, website, COALESCE(promotion, '') AS promotion, COALESCE(notes, '') AS notes, created_at, updated_at";

pub async fn list(pool: &Db, status: Option<&str>) -> Vec<Affiliate> {
    match status {
        Some(s) => {
            sqlx::query_as::<_, Affiliate>(&format!(
                "SELECT {COLS} FROM affiliates WHERE status = ? ORDER BY created_at DESC, id DESC"
            ))
            .bind(s)
            .fetch_all(pool)
            .await
        }
        None => {
            sqlx::query_as::<_, Affiliate>(&format!("SELECT {COLS} FROM affiliates ORDER BY created_at DESC, id DESC"))
                .fetch_all(pool)
                .await
        }
    }
    .unwrap_or_default()
}

pub async fn find(pool: &Db, id: &str) -> Option<Affiliate> {
    sqlx::query_as::<_, Affiliate>(&format!("SELECT {COLS} FROM affiliates WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn by_member(pool: &Db, member_id: &str) -> Option<Affiliate> {
    sqlx::query_as::<_, Affiliate>(&format!("SELECT {COLS} FROM affiliates WHERE member_id = ?"))
        .bind(member_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn by_code(pool: &Db, code: &str) -> Option<Affiliate> {
    sqlx::query_as::<_, Affiliate>(&format!("SELECT {COLS} FROM affiliates WHERE code = ?"))
        .bind(code.to_lowercase())
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// A code no other affiliate has: `jane`, then `jane-2`…
pub async fn unique_code(pool: &Db, wanted: &str, except: Option<&str>) -> String {
    let base = if wanted.is_empty() { "partner".to_string() } else { wanted.to_string() };
    let mut candidate = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM affiliates WHERE code = ? AND id <> ?")
            .bind(&candidate)
            .bind(except.unwrap_or(""))
            .fetch_one(pool)
            .await
            .unwrap_or(0);
        if taken == 0 {
            return candidate;
        }
        candidate = format!("{base}-{n}");
    }
    format!("{base}-{}", ids::new_id())
}

fn rate_cols(r: Option<Rate>) -> (&'static str, i64) {
    match r {
        Some(r) => (r.kind.key(), r.value),
        None => ("default", 0),
    }
}

/// Create an affiliate for a member. Returns its id.
pub async fn insert(pool: &Db, member_id: &str, a: &AffiliateInput) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let code = unique_code(pool, &a.code, None).await;
    let (rt, rv) = rate_cols(a.rate);
    sqlx::query("INSERT INTO affiliates (id, member_id, code, name, email, status, rate_type, rate, payment_email, website, promotion, notes, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
        .bind(&id).bind(member_id).bind(&code).bind(&a.name).bind(&a.email).bind(&a.status).bind(rt).bind(rv).bind(&a.payment_email).bind(&a.website).bind(&a.promotion).bind(&a.notes).bind(&now).bind(&now)
        .execute(pool).await.map_err(dberr)?;
    Ok(id)
}

pub async fn update(pool: &Db, id: &str, a: &AffiliateInput) -> Result<()> {
    let code = unique_code(pool, &a.code, Some(id)).await;
    let (rt, rv) = rate_cols(a.rate);
    sqlx::query("UPDATE affiliates SET code = ?, name = ?, email = ?, status = ?, rate_type = ?, rate = ?, payment_email = ?, website = ?, promotion = ?, notes = ?, updated_at = ? WHERE id = ?")
        .bind(&code).bind(&a.name).bind(&a.email).bind(&a.status).bind(rt).bind(rv).bind(&a.payment_email).bind(&a.website).bind(&a.promotion).bind(&a.notes).bind(dates::now_db()).bind(id)
        .execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn set_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    sqlx::query("UPDATE affiliates SET status = ?, updated_at = ? WHERE id = ?")
        .bind(rules::status(status))
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// The affiliate's own changes from the portal: where to be paid.
pub async fn set_payment_email(pool: &Db, id: &str, email: &str) -> Result<()> {
    sqlx::query("UPDATE affiliates SET payment_email = ?, updated_at = ? WHERE id = ?")
        .bind(email)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// The affiliate and everything recorded for them. Payouts already sent
/// stay, as the record of money that left.
pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM affiliate_visits WHERE affiliate_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM affiliate_referrals WHERE affiliate_id = ? AND status <> 'paid'")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM affiliate_orders WHERE affiliate_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM affiliates WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT status, COUNT(*) FROM affiliates GROUP BY status")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

/// One affiliate's (or everybody's) numbers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub visits: i64,
    pub referrals: i64,
    pub pending_cents: i64,
    pub unpaid_cents: i64,
    pub paid_cents: i64,
    pub sales_cents: i64,
}

impl Stats {
    /// Referrals per visit, as a percentage with one decimal (`None` with
    /// no visits — a rate of nothing is not 0%).
    pub fn conversion(&self) -> Option<f64> {
        (self.visits > 0).then(|| (self.referrals as f64 * 1000.0 / self.visits as f64).round() / 10.0)
    }
}

/// Stats for one affiliate, or all of them, since `since` (or ever).
pub async fn stats(pool: &Db, affiliate_id: Option<&str>, since: Option<&str>) -> Stats {
    let mut s = Stats::default();
    let since = since.unwrap_or("0000");
    let visits = match affiliate_id {
        Some(a) => {
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM affiliate_visits WHERE affiliate_id = ? AND created_at >= ?",
            )
            .bind(a)
            .bind(since)
            .fetch_one(pool)
            .await
        }
        None => {
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM affiliate_visits WHERE created_at >= ?")
                .bind(since)
                .fetch_one(pool)
                .await
        }
    };
    s.visits = visits.unwrap_or(0);
    let rows = match affiliate_id {
        Some(a) => sqlx::query_as::<_, (String, i64, i64)>("SELECT status, commission_cents, amount_cents FROM affiliate_referrals WHERE affiliate_id = ? AND created_at >= ?").bind(a).bind(since).fetch_all(pool).await,
        None => sqlx::query_as::<_, (String, i64, i64)>("SELECT status, commission_cents, amount_cents FROM affiliate_referrals WHERE created_at >= ?").bind(since).fetch_all(pool).await,
    };
    for (status, c, amt) in rows.unwrap_or_default() {
        if status == "rejected" {
            continue;
        }
        s.referrals += 1;
        s.sales_cents += amt;
        match status.as_str() {
            "pending" => s.pending_cents += c,
            "unpaid" => s.unpaid_cents += c,
            "paid" => s.paid_cents += c,
            _ => {}
        }
    }
    s
}

/// Stats for every affiliate at once, keyed by id.
pub async fn stats_by_affiliate(pool: &Db) -> HashMap<String, Stats> {
    let mut out: HashMap<String, Stats> = HashMap::new();
    for (a, n) in
        sqlx::query_as::<_, (String, i64)>("SELECT affiliate_id, COUNT(*) FROM affiliate_visits GROUP BY affiliate_id")
            .fetch_all(pool)
            .await
            .unwrap_or_default()
    {
        out.entry(a).or_default().visits = n;
    }
    for (a, status, c, amt) in sqlx::query_as::<_, (String, String, i64, i64)>(
        "SELECT affiliate_id, status, commission_cents, amount_cents FROM affiliate_referrals",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
    {
        if status == "rejected" {
            continue;
        }
        let s = out.entry(a).or_default();
        s.referrals += 1;
        s.sales_cents += amt;
        match status.as_str() {
            "pending" => s.pending_cents += c,
            "unpaid" => s.unpaid_cents += c,
            "paid" => s.paid_cents += c,
            _ => {}
        }
    }
    out
}

// ---------------------------------------------------------------------------
// visits
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Visit {
    pub id: String,
    pub affiliate_id: String,
    pub url: String,
    pub referrer: String,
    pub campaign: String,
    pub ip_hash: String,
    pub referral_id: Option<String>,
    pub created_at: String,
}

const VISIT_COLS: &str = "id, affiliate_id, url, referrer, campaign, ip_hash, referral_id, created_at";

pub async fn insert_visit(
    pool: &Db,
    affiliate_id: &str,
    url: &str,
    referrer: &str,
    campaign: &str,
    ip_hash: &str,
) -> Result<String> {
    let id = ids::new_id();
    sqlx::query("INSERT INTO affiliate_visits (id, affiliate_id, url, referrer, campaign, ip_hash, referral_id, created_at) VALUES (?,?,?,?,?,?,NULL,?)")
        .bind(&id).bind(affiliate_id).bind(url).bind(referrer).bind(campaign).bind(ip_hash).bind(dates::now_db())
        .execute(pool).await.map_err(dberr)?;
    Ok(id)
}

/// The same person through the same affiliate's link within the last
/// `minutes`: their visit, so reloading a page does not inflate numbers.
pub async fn recent_visit(pool: &Db, affiliate_id: &str, ip_hash: &str, minutes: i64) -> Option<String> {
    let since = dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::minutes(minutes)));
    sqlx::query_scalar::<_, String>("SELECT id FROM affiliate_visits WHERE affiliate_id = ? AND ip_hash = ? AND created_at >= ? ORDER BY created_at DESC LIMIT 1")
        .bind(affiliate_id)
        .bind(ip_hash)
        .bind(since)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn visits(pool: &Db, affiliate_id: Option<&str>, limit: i64, offset: i64) -> (Vec<Visit>, i64) {
    let (clause, bind) = match affiliate_id {
        Some(a) => (" WHERE affiliate_id = ?", Some(a.to_string())),
        None => ("", None),
    };
    let count_sql = format!("SELECT COUNT(*) FROM affiliate_visits{clause}");
    let rows_sql =
        format!("SELECT {VISIT_COLS} FROM affiliate_visits{clause} ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?");
    let mut count = sqlx::query_scalar::<_, i64>(&count_sql);
    let mut rows = sqlx::query_as::<_, Visit>(&rows_sql);
    if let Some(b) = &bind {
        count = count.bind(b.clone());
        rows = rows.bind(b.clone());
    }
    let total = count.fetch_one(pool).await.unwrap_or(0);
    (rows.bind(limit.clamp(1, 1000)).bind(offset.max(0)).fetch_all(pool).await.unwrap_or_default(), total)
}

/// Visits per day since `since` (`YYYY-MM-DD`, n).
pub async fn visits_per_day(pool: &Db, affiliate_id: Option<&str>, since: &str) -> Vec<(String, i64)> {
    match affiliate_id {
        Some(a) => sqlx::query_as::<_, (String, i64)>("SELECT SUBSTR(created_at, 1, 10), COUNT(*) FROM affiliate_visits WHERE affiliate_id = ? AND created_at >= ? GROUP BY SUBSTR(created_at, 1, 10)").bind(a).bind(since).fetch_all(pool).await,
        None => sqlx::query_as::<_, (String, i64)>("SELECT SUBSTR(created_at, 1, 10), COUNT(*) FROM affiliate_visits WHERE created_at >= ? GROUP BY SUBSTR(created_at, 1, 10)").bind(since).fetch_all(pool).await,
    }
    .unwrap_or_default()
}

/// Landing pages that bring the most visits, for one affiliate or all.
pub async fn top_pages(pool: &Db, affiliate_id: Option<&str>, limit: i64) -> Vec<(String, i64)> {
    match affiliate_id {
        Some(a) => sqlx::query_as::<_, (String, i64)>("SELECT url, COUNT(*) FROM affiliate_visits WHERE affiliate_id = ? GROUP BY url ORDER BY COUNT(*) DESC, url LIMIT ?").bind(a).bind(limit).fetch_all(pool).await,
        None => sqlx::query_as::<_, (String, i64)>("SELECT url, COUNT(*) FROM affiliate_visits GROUP BY url ORDER BY COUNT(*) DESC, url LIMIT ?").bind(limit).fetch_all(pool).await,
    }
    .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// referrals
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Referral {
    pub id: String,
    pub affiliate_id: String,
    pub visit_id: Option<String>,
    pub kind: String,
    pub reference: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub amount_cents: i64,
    pub commission_cents: i64,
    pub currency: String,
    pub status: String,
    pub payout_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    /// The affiliate's name (empty if deleted).
    pub affiliate_name: String,
}

const REFERRAL_COLS: &str = "r.id, r.affiliate_id, r.visit_id, r.kind, r.reference, r.description, r.amount_cents, r.commission_cents, r.currency, r.status, r.payout_id, r.created_at, r.updated_at, COALESCE(a.name, '') AS affiliate_name";

/// What a new referral is.
#[derive(Debug, Clone, Default)]
pub struct NewReferral<'a> {
    pub affiliate_id: &'a str,
    pub visit_id: Option<&'a str>,
    pub kind: &'a str,
    pub reference: &'a str,
    pub description: &'a str,
    pub amount_cents: i64,
    pub commission_cents: i64,
    pub currency: &'a str,
    pub status: &'a str,
}

/// Record a referral. `Ok(None)` when this (kind, reference) was already
/// credited — to anybody.
pub async fn insert_referral(pool: &Db, r: &NewReferral<'_>) -> Result<Option<String>> {
    let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM affiliate_referrals WHERE kind = ? AND reference = ?")
        .bind(r.kind)
        .bind(r.reference)
        .fetch_one(pool)
        .await
        .map_err(dberr)?;
    if taken > 0 {
        return Ok(None);
    }
    let id = ids::new_id();
    let now = dates::now_db();
    let inserted = sqlx::query("INSERT INTO affiliate_referrals (id, affiliate_id, visit_id, kind, reference, description, amount_cents, commission_cents, currency, status, payout_id, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,NULL,?,?)")
        .bind(&id).bind(r.affiliate_id).bind(r.visit_id.map(str::to_string)).bind(r.kind).bind(r.reference).bind(r.description).bind(r.amount_cents).bind(r.commission_cents).bind(r.currency).bind(rules::referral_status(r.status)).bind(&now).bind(&now)
        .execute(pool)
        .await;
    match inserted {
        Ok(_) => {}
        // Two requests racing for the same order: the unique key decided.
        Err(e) if e.to_string().to_lowercase().contains("unique") || e.to_string().contains("Duplicate") => {
            return Ok(None)
        }
        Err(e) => return Err(dberr(e)),
    }
    if let Some(v) = r.visit_id {
        sqlx::query("UPDATE affiliate_visits SET referral_id = ? WHERE id = ? AND referral_id IS NULL")
            .bind(&id)
            .bind(v)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(Some(id))
}

pub async fn find_referral(pool: &Db, id: &str) -> Option<Referral> {
    sqlx::query_as::<_, Referral>(&format!("SELECT {REFERRAL_COLS} FROM affiliate_referrals r LEFT JOIN affiliates a ON a.id = r.affiliate_id WHERE r.id = ?")).bind(id).fetch_optional(pool).await.ok().flatten()
}

pub async fn referral_by_reference(pool: &Db, kind: &str, reference: &str) -> Option<Referral> {
    sqlx::query_as::<_, Referral>(&format!("SELECT {REFERRAL_COLS} FROM affiliate_referrals r LEFT JOIN affiliates a ON a.id = r.affiliate_id WHERE r.kind = ? AND r.reference = ?"))
        .bind(kind)
        .bind(reference)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

#[derive(Debug, Clone, Default)]
pub struct ReferralQuery<'a> {
    pub status: Option<&'a str>,
    pub affiliate_id: Option<&'a str>,
    pub kind: Option<&'a str>,
    pub payout_id: Option<&'a str>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn referrals(pool: &Db, q: &ReferralQuery<'_>) -> (Vec<Referral>, i64) {
    let mut clause = String::from(" WHERE 1 = 1");
    let mut binds: Vec<String> = Vec::new();
    for (col, v) in
        [("r.status", q.status), ("r.affiliate_id", q.affiliate_id), ("r.kind", q.kind), ("r.payout_id", q.payout_id)]
    {
        if let Some(v) = v {
            clause.push_str(&format!(" AND {col} = ?"));
            binds.push(v.into());
        }
    }
    let count_sql = format!("SELECT COUNT(*) FROM affiliate_referrals r{clause}");
    let mut count = sqlx::query_scalar::<_, i64>(&count_sql);
    let sql = format!("SELECT {REFERRAL_COLS} FROM affiliate_referrals r LEFT JOIN affiliates a ON a.id = r.affiliate_id{clause} ORDER BY r.created_at DESC, r.id DESC LIMIT ? OFFSET ?");
    let mut rows = sqlx::query_as::<_, Referral>(&sql);
    for b in &binds {
        count = count.bind(b.clone());
        rows = rows.bind(b.clone());
    }
    let total = count.fetch_one(pool).await.unwrap_or(0);
    (rows.bind(q.limit.clamp(1, 5000)).bind(q.offset.max(0)).fetch_all(pool).await.unwrap_or_default(), total)
}

/// Approve, reject or reopen a referral. A paid one stays paid: undo the
/// payout instead.
pub async fn set_referral_status(pool: &Db, id: &str, status: &str) -> Result<bool> {
    let status = rules::referral_status(status);
    if status == "paid" {
        return Ok(false);
    }
    let r = sqlx::query("UPDATE affiliate_referrals SET status = ?, updated_at = ? WHERE id = ? AND status <> 'paid'")
        .bind(status)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(r.rows_affected() == 1)
}

/// Reject the referral for `(kind, reference)` unless it was already paid —
/// a refunded order.
pub async fn reject_reference(pool: &Db, kind: &str, reference: &str) -> Result<bool> {
    let r = sqlx::query("UPDATE affiliate_referrals SET status = 'rejected', updated_at = ? WHERE kind = ? AND reference = ? AND status IN ('pending','unpaid')")
        .bind(dates::now_db())
        .bind(kind)
        .bind(reference)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(r.rows_affected() > 0)
}

pub async fn delete_referral(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("UPDATE affiliate_visits SET referral_id = NULL WHERE referral_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM affiliate_referrals WHERE id = ? AND status <> 'paid'")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn referral_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT status, COUNT(*) FROM affiliate_referrals GROUP BY status")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

/// Referrals per day since `since` (rejected ones left out).
pub async fn referrals_per_day(pool: &Db, affiliate_id: Option<&str>, since: &str) -> Vec<(String, i64)> {
    match affiliate_id {
        Some(a) => sqlx::query_as::<_, (String, i64)>("SELECT SUBSTR(created_at, 1, 10), COUNT(*) FROM affiliate_referrals WHERE affiliate_id = ? AND created_at >= ? AND status <> 'rejected' GROUP BY SUBSTR(created_at, 1, 10)").bind(a).bind(since).fetch_all(pool).await,
        None => sqlx::query_as::<_, (String, i64)>("SELECT SUBSTR(created_at, 1, 10), COUNT(*) FROM affiliate_referrals WHERE created_at >= ? AND status <> 'rejected' GROUP BY SUBSTR(created_at, 1, 10)").bind(since).fetch_all(pool).await,
    }
    .unwrap_or_default()
}

/// The affiliate a member was referred by, from their signup referral —
/// what recurring commissions follow.
pub async fn referrer_of_member(pool: &Db, member_id: &str) -> Option<(String, Option<String>)> {
    sqlx::query_as::<_, (String, Option<String>)>("SELECT affiliate_id, visit_id FROM affiliate_referrals WHERE kind = 'signup' AND reference = ? AND status <> 'rejected'")
        .bind(member_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// Remember which affiliate referred an order until it is paid.
pub async fn attach_order(pool: &Db, order_id: &str, affiliate_id: &str, visit_id: Option<&str>) -> Result<()> {
    let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM affiliate_orders WHERE order_id = ?")
        .bind(order_id)
        .fetch_one(pool)
        .await
        .map_err(dberr)?;
    if exists == 0 {
        sqlx::query("INSERT INTO affiliate_orders (order_id, affiliate_id, visit_id, created_at) VALUES (?,?,?,?)")
            .bind(order_id)
            .bind(affiliate_id)
            .bind(visit_id.map(str::to_string))
            .bind(dates::now_db())
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(())
}

/// The affiliate (and visit) an order was placed through.
pub async fn order_affiliate(pool: &Db, order_id: &str) -> Option<(String, Option<String>)> {
    sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT affiliate_id, visit_id FROM affiliate_orders WHERE order_id = ?",
    )
    .bind(order_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

// ---------------------------------------------------------------------------
// payouts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Payout {
    pub id: String,
    pub affiliate_id: String,
    pub amount_cents: i64,
    pub currency: String,
    pub method: String,
    pub reference: String,
    #[sqlx(try_from = "Text")]
    pub note: String,
    pub referrals: i64,
    pub created_at: String,
    pub affiliate_name: String,
    pub payment_email: String,
}

const PAYOUT_COLS: &str = "p.id, p.affiliate_id, p.amount_cents, p.currency, p.method, p.reference, p.note, p.referrals, p.created_at, COALESCE(a.name, '') AS affiliate_name, COALESCE(a.payment_email, '') AS payment_email";

/// Who is owed what now: (affiliate id, unpaid total, how many referrals),
/// biggest first. Only approved ("unpaid") referrals count.
pub async fn owed(pool: &Db) -> Vec<(String, i64, i64)> {
    let mut map: HashMap<String, (i64, i64)> = HashMap::new();
    for (a, c) in sqlx::query_as::<_, (String, i64)>(
        "SELECT affiliate_id, commission_cents FROM affiliate_referrals WHERE status = 'unpaid'",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
    {
        let e = map.entry(a).or_default();
        e.0 += c;
        e.1 += 1;
    }
    let mut v: Vec<(String, i64, i64)> = map.into_iter().map(|(a, (c, n))| (a, c, n)).collect();
    v.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
    v
}

/// Pay an affiliate everything approved and unpaid, in one payout. Reads
/// first, then writes in one transaction, so the payout always equals the
/// referrals it marks paid. `Ok(None)` when there was nothing to pay.
pub async fn create_payout(
    pool: &Db,
    affiliate_id: &str,
    method: &str,
    reference: &str,
    note: &str,
    currency: &str,
) -> Result<Option<String>> {
    let rows = sqlx::query_as::<_, (String, i64)>(
        "SELECT id, commission_cents FROM affiliate_referrals WHERE affiliate_id = ? AND status = 'unpaid'",
    )
    .bind(affiliate_id)
    .fetch_all(pool)
    .await
    .map_err(dberr)?;
    if rows.is_empty() {
        return Ok(None);
    }
    let total: i64 = rows.iter().map(|r| r.1).sum();
    let id = ids::new_id();
    let now = dates::now_db();
    let mut tx = pool.begin().await.map_err(dberr)?;
    sqlx::query("INSERT INTO affiliate_payouts (id, affiliate_id, amount_cents, currency, method, reference, note, referrals, created_at) VALUES (?,?,?,?,?,?,?,?,?)")
        .bind(&id).bind(affiliate_id).bind(total).bind(currency).bind(method).bind(reference).bind(note).bind(rows.len() as i64).bind(&now)
        .execute(&mut *tx).await.map_err(dberr)?;
    for (rid, _) in &rows {
        sqlx::query("UPDATE affiliate_referrals SET status = 'paid', payout_id = ?, updated_at = ? WHERE id = ? AND status = 'unpaid'").bind(&id).bind(&now).bind(rid).execute(&mut *tx).await.map_err(dberr)?;
    }
    tx.commit().await.map_err(dberr)?;
    Ok(Some(id))
}

pub async fn payouts(pool: &Db, affiliate_id: Option<&str>, limit: i64) -> Vec<Payout> {
    match affiliate_id {
        Some(a) => sqlx::query_as::<_, Payout>(&format!("SELECT {PAYOUT_COLS} FROM affiliate_payouts p LEFT JOIN affiliates a ON a.id = p.affiliate_id WHERE p.affiliate_id = ? ORDER BY p.created_at DESC, p.id DESC LIMIT ?")).bind(a).bind(limit).fetch_all(pool).await,
        None => sqlx::query_as::<_, Payout>(&format!("SELECT {PAYOUT_COLS} FROM affiliate_payouts p LEFT JOIN affiliates a ON a.id = p.affiliate_id ORDER BY p.created_at DESC, p.id DESC LIMIT ?")).bind(limit).fetch_all(pool).await,
    }
    .unwrap_or_default()
}

pub async fn find_payout(pool: &Db, id: &str) -> Option<Payout> {
    sqlx::query_as::<_, Payout>(&format!(
        "SELECT {PAYOUT_COLS} FROM affiliate_payouts p LEFT JOIN affiliates a ON a.id = p.affiliate_id WHERE p.id = ?"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

/// Undo a payout: its referrals are owed again.
pub async fn delete_payout(pool: &Db, id: &str) -> Result<()> {
    let mut tx = pool.begin().await.map_err(dberr)?;
    sqlx::query(
        "UPDATE affiliate_referrals SET status = 'unpaid', payout_id = NULL, updated_at = ? WHERE payout_id = ?",
    )
    .bind(dates::now_db())
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(dberr)?;
    sqlx::query("DELETE FROM affiliate_payouts WHERE id = ?").bind(id).execute(&mut *tx).await.map_err(dberr)?;
    tx.commit().await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// creatives
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Creative {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub image: String,
    pub text: String,
    pub url: String,
    pub status: String,
    pub sort_order: i64,
}

const CREATIVE_COLS: &str = "id, name, kind, image, text, url, status, sort_order";

pub async fn creatives(pool: &Db, active_only: bool) -> Vec<Creative> {
    let filter = if active_only { " WHERE status = 'active'" } else { "" };
    sqlx::query_as::<_, Creative>(&format!(
        "SELECT {CREATIVE_COLS} FROM affiliate_creatives{filter} ORDER BY sort_order, created_at"
    ))
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn find_creative(pool: &Db, id: &str) -> Option<Creative> {
    sqlx::query_as::<_, Creative>(&format!("SELECT {CREATIVE_COLS} FROM affiliate_creatives WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_creative(pool: &Db, id: Option<&str>, c: &CreativeInput) -> Result<String> {
    let now = dates::now_db();
    match id {
        Some(id) => {
            sqlx::query("UPDATE affiliate_creatives SET name = ?, kind = ?, image = ?, text = ?, url = ?, status = ?, updated_at = ? WHERE id = ?")
                .bind(&c.name).bind(&c.kind).bind(&c.image).bind(&c.text).bind(&c.url).bind(&c.status).bind(&now).bind(id).execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            let n: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM affiliate_creatives").fetch_one(pool).await.unwrap_or(0);
            sqlx::query("INSERT INTO affiliate_creatives (id, name, kind, image, text, url, status, sort_order, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&c.name).bind(&c.kind).bind(&c.image).bind(&c.text).bind(&c.url).bind(&c.status).bind(n).bind(&now).bind(&now).execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn delete_creative(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM affiliate_creatives WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// cloaked links
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Link {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub target_url: String,
    pub redirect: i64,
    pub nofollow: i64,
    pub sponsored: i64,
    pub forward_params: i64,
    pub category: String,
    #[sqlx(try_from = "Text")]
    pub notes: String,
    pub status: String,
    pub clicks: i64,
    pub last_click_at: Option<String>,
    pub created_at: String,
}

impl Link {
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }
    /// The `rel` a theme or the editor should put on links to it.
    pub fn rel(&self) -> String {
        let mut r = Vec::new();
        if self.nofollow != 0 {
            r.push("nofollow");
        }
        if self.sponsored != 0 {
            r.push("sponsored");
        }
        r.push("noopener");
        r.join(" ")
    }
}

const LINK_COLS: &str = "id, slug, title, target_url, redirect, nofollow, sponsored, forward_params, category, notes, status, clicks, last_click_at, created_at";

pub async fn links(pool: &Db, category: Option<&str>) -> Vec<Link> {
    match category {
        Some(c) => {
            sqlx::query_as::<_, Link>(&format!(
                "SELECT {LINK_COLS} FROM affiliate_links WHERE category = ? ORDER BY created_at DESC, id DESC"
            ))
            .bind(c)
            .fetch_all(pool)
            .await
        }
        None => {
            sqlx::query_as::<_, Link>(&format!(
                "SELECT {LINK_COLS} FROM affiliate_links ORDER BY created_at DESC, id DESC"
            ))
            .fetch_all(pool)
            .await
        }
    }
    .unwrap_or_default()
}

pub async fn find_link(pool: &Db, id: &str) -> Option<Link> {
    sqlx::query_as::<_, Link>(&format!("SELECT {LINK_COLS} FROM affiliate_links WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn link_by_slug(pool: &Db, slug: &str) -> Option<Link> {
    sqlx::query_as::<_, Link>(&format!("SELECT {LINK_COLS} FROM affiliate_links WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn link_slug_taken(pool: &Db, slug: &str, except: Option<&str>) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM affiliate_links WHERE slug = ? AND id <> ?")
        .bind(slug)
        .bind(except.unwrap_or(""))
        .fetch_one(pool)
        .await
        .unwrap_or(0)
        > 0
}

pub async fn save_link(pool: &Db, id: Option<&str>, l: &LinkInput) -> Result<String> {
    let now = dates::now_db();
    match id {
        Some(id) => {
            sqlx::query("UPDATE affiliate_links SET slug = ?, title = ?, target_url = ?, redirect = ?, nofollow = ?, sponsored = ?, forward_params = ?, category = ?, notes = ?, status = ?, updated_at = ? WHERE id = ?")
                .bind(&l.slug).bind(&l.title).bind(&l.target_url).bind(l.redirect).bind(i64::from(l.nofollow)).bind(i64::from(l.sponsored)).bind(i64::from(l.forward_params)).bind(&l.category).bind(&l.notes).bind(&l.status).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO affiliate_links (id, slug, title, target_url, redirect, nofollow, sponsored, forward_params, category, notes, status, clicks, last_click_at, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,0,NULL,?,?)")
                .bind(&id).bind(&l.slug).bind(&l.title).bind(&l.target_url).bind(l.redirect).bind(i64::from(l.nofollow)).bind(i64::from(l.sponsored)).bind(i64::from(l.forward_params)).bind(&l.category).bind(&l.notes).bind(&l.status).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn delete_link(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM affiliate_link_clicks WHERE link_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM affiliate_links WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Count a click: on the link, and on today's row.
pub async fn record_click(pool: &Db, id: &str) {
    let now = dates::now_db();
    let day = now.get(..10).unwrap_or_default().to_string();
    let _ = sqlx::query("UPDATE affiliate_links SET clicks = clicks + 1, last_click_at = ? WHERE id = ?")
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await;
    let updated = sqlx::query("UPDATE affiliate_link_clicks SET clicks = clicks + 1 WHERE link_id = ? AND day = ?")
        .bind(id)
        .bind(&day)
        .execute(pool)
        .await
        .map(|r| r.rows_affected())
        .unwrap_or(0);
    if updated == 0 {
        let inserted = sqlx::query("INSERT INTO affiliate_link_clicks (link_id, day, clicks) VALUES (?, ?, 1)")
            .bind(id)
            .bind(&day)
            .execute(pool)
            .await;
        if inserted.is_err() {
            // Another click made today's row first.
            let _ = sqlx::query("UPDATE affiliate_link_clicks SET clicks = clicks + 1 WHERE link_id = ? AND day = ?")
                .bind(id)
                .bind(&day)
                .execute(pool)
                .await;
        }
    }
}

/// Clicks per day since `since`, for one link or all.
pub async fn clicks_per_day(pool: &Db, link_id: Option<&str>, since: &str) -> Vec<(String, i64)> {
    let rows = match link_id {
        Some(l) => {
            sqlx::query_as::<_, (String, i64)>(
                "SELECT day, clicks FROM affiliate_link_clicks WHERE link_id = ? AND day >= ?",
            )
            .bind(l)
            .bind(since)
            .fetch_all(pool)
            .await
        }
        None => {
            sqlx::query_as::<_, (String, i64)>("SELECT day, clicks FROM affiliate_link_clicks WHERE day >= ?")
                .bind(since)
                .fetch_all(pool)
                .await
        }
    };
    let mut map: HashMap<String, i64> = HashMap::new();
    for (d, n) in rows.unwrap_or_default() {
        *map.entry(d).or_default() += n;
    }
    let mut v: Vec<(String, i64)> = map.into_iter().collect();
    v.sort();
    v
}

pub async fn link_categories(pool: &Db) -> Vec<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT DISTINCT category FROM affiliate_links WHERE category <> '' ORDER BY category",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}
