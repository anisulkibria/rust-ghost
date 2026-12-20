//! CRM & Marketing Automation: every query.
//!
//! Contacts are one per lower-cased email. `sync` reads the other tools'
//! tables — members, form responses, popup leads, orders, bookings,
//! enquiries, course enrolments, newsletter opens, comments — into contacts
//! and timeline events. A source row is recorded once: `crm_events` has a
//! unique (kind, ref) and each source query skips rows already there, so a
//! sync can run as often as it likes and pick up only what is new.
//!
//! Segments are compiled here into bound SQL from the field whitelist in
//! `vuuut_core::crm`; a value is never spliced into the statement. String
//! concatenation is spelled per engine (`||` is OR on MySQL), because a
//! QueryBuilder never passes through the dialect translator.

use super::dberr;
use crate::types::Text;
use crate::Db;
use chrono::{Duration, Utc};
use sqlx::{Any, QueryBuilder};
use std::collections::{HashMap, HashSet};
use vuuut_core::crm::{self as rules, Config, Segment, Step, Trigger};
use vuuut_core::{dates, ids, Result};

fn now() -> String {
    dates::now_db()
}

pub fn ago(days: i64) -> String {
    dates::to_db_string(&(Utc::now() - Duration::days(days)))
}

pub fn from_now_secs(secs: i64) -> String {
    dates::to_db_string(&(Utc::now() + Duration::seconds(secs)))
}

fn concat(parts: &[&str]) -> String {
    match crate::pool::engine() {
        vuuut_core::database::Engine::Sqlite => parts.join(" || "),
        vuuut_core::database::Engine::MySql => format!("CONCAT({})", parts.join(", ")),
    }
}

fn like_escape(raw: &str) -> String {
    raw.replace('!', "!!").replace('%', "!%").replace('_', "!_")
}

// ---------------------------------------------------------------------------
// config
// ---------------------------------------------------------------------------

/// The pipeline and scoring table: one JSON document, the `crm_config` row
/// of `site_settings` (a one-row table of its own until 0090).
pub async fn config(pool: &Db) -> Config {
    crate::settings_store::get(pool, "crm_config")
        .await
        .filter(|r| !r.is_empty())
        .map(|r| Config::from_json(&r))
        .unwrap_or_default()
}

pub async fn save_config(pool: &Db, cfg: &Config) -> Result<()> {
    let data = serde_json::to_string(cfg).unwrap_or_default();
    crate::settings_store::put(pool, "crm", "crm_config", &data, "object").await
}

// ---------------------------------------------------------------------------
// contacts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Contact {
    pub id: String,
    pub email: String,
    pub name: String,
    pub phone: String,
    pub job_title: String,
    pub company_id: Option<String>,
    pub company_name: String,
    pub member_id: Option<String>,
    pub owner_id: Option<String>,
    pub stage: String,
    pub score: i64,
    pub manual_score: i64,
    #[sqlx(try_from = "Text")]
    pub source: String,
    pub tags: String,
    pub city: String,
    pub country: String,
    pub website: String,
    #[sqlx(try_from = "Text")]
    pub notes: String,
    pub unsubscribed: i64,
    pub unsub_token: String,
    pub last_activity_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Contact {
    pub fn display_name(&self) -> &str {
        if self.name.trim().is_empty() {
            &self.email
        } else {
            &self.name
        }
    }
}

const CONTACT_COLS: &str = "c.id, c.email, c.name, c.phone, c.job_title, c.company_id, COALESCE(co.name, '') AS company_name, c.member_id, c.owner_id, \
c.stage, c.score, c.manual_score, c.source, c.tags, c.city, c.country, c.website, COALESCE(c.notes, '') AS notes, c.unsubscribed, c.unsub_token, \
c.last_activity_at, c.created_at, c.updated_at";

const CONTACT_FROM: &str = " FROM crm_contacts c LEFT JOIN crm_companies co ON co.id = c.company_id";

pub async fn find_contact(pool: &Db, id: &str) -> Option<Contact> {
    sqlx::query_as::<_, Contact>(&format!("SELECT {CONTACT_COLS}{CONTACT_FROM} WHERE c.id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn find_contact_by_email(pool: &Db, email: &str) -> Option<Contact> {
    sqlx::query_as::<_, Contact>(&format!("SELECT {CONTACT_COLS}{CONTACT_FROM} WHERE c.email = ?"))
        .bind(email.trim().to_lowercase())
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn find_contact_by_token(pool: &Db, token: &str) -> Option<Contact> {
    if token.len() < 16 {
        return None;
    }
    sqlx::query_as::<_, Contact>(&format!("SELECT {CONTACT_COLS}{CONTACT_FROM} WHERE c.unsub_token = ?"))
        .bind(token)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

#[derive(Debug, Default)]
pub struct ContactQuery {
    pub search: String,
    pub stage: String,
    pub tag: String,
    pub owner: String,
    pub company_id: String,
    pub segment: Option<Segment>,
    pub sort: String,
    pub page: i64,
    pub limit: i64,
}

/// Append a segment's rules as one parenthesised condition on alias `c`.
pub fn push_segment(qb: &mut QueryBuilder<'static, Any>, seg: &Segment) {
    if seg.rules.is_empty() {
        qb.push(" 1 = 1");
        return;
    }
    let joiner = if seg.all { " AND " } else { " OR " };
    qb.push(" (");
    for (i, r) in seg.rules.iter().enumerate() {
        if i > 0 {
            qb.push(joiner);
        }
        push_rule(qb, r);
    }
    qb.push(")");
}

fn push_rule(qb: &mut QueryBuilder<'static, Any>, r: &rules::Rule) {
    let negate = r.op == "is_not";
    let text = |qb: &mut QueryBuilder<'static, Any>, col: &str| match r.op.as_str() {
        "contains" => {
            qb.push(format!("{col} LIKE ")).push_bind(format!("%{}%", like_escape(&r.value))).push(" ESCAPE '!'");
        }
        "is_not" => {
            qb.push(format!("LOWER({col}) <> ")).push_bind(r.value.to_lowercase());
        }
        _ => {
            qb.push(format!("LOWER({col}) = ")).push_bind(r.value.to_lowercase());
        }
    };
    let yes = r.value != "no";
    match r.field.as_str() {
        "stage" => {
            qb.push(if negate { "c.stage <> " } else { "c.stage = " }).push_bind(r.value.clone());
        }
        "tag" => {
            let wrapped = concat(&["','", "c.tags", "','"]);
            qb.push(format!("{wrapped} {}LIKE ", if negate { "NOT " } else { "" }))
                .push_bind(format!("%,{},%", like_escape(&r.value)))
                .push(" ESCAPE '!'");
        }
        "score" => {
            let op = match r.op.as_str() {
                "lte" => "<=",
                "is" => "=",
                _ => ">=",
            };
            qb.push(format!("c.score {op} ")).push_bind(r.value.parse::<i64>().unwrap_or(0));
        }
        "source" => text(qb, "c.source"),
        "email" => text(qb, "c.email"),
        "name" => text(qb, "c.name"),
        "country" => text(qb, "c.country"),
        "company" => {
            qb.push(if negate { "NOT " } else { "" })
                .push("EXISTS (SELECT 1 FROM crm_companies sco WHERE sco.id = c.company_id AND ");
            let inner = rules::Rule { op: if r.op == "is_not" { "is".into() } else { r.op.clone() }, ..r.clone() };
            match inner.op.as_str() {
                "contains" => {
                    qb.push("sco.name LIKE ").push_bind(format!("%{}%", like_escape(&inner.value))).push(" ESCAPE '!'");
                }
                _ => {
                    qb.push("LOWER(sco.name) = ").push_bind(inner.value.to_lowercase());
                }
            }
            qb.push(")");
        }
        "owner" => {
            if r.value.is_empty() {
                qb.push(if negate { "c.owner_id IS NOT NULL" } else { "c.owner_id IS NULL" });
            } else if negate {
                qb.push("(c.owner_id IS NULL OR c.owner_id <> ").push_bind(r.value.clone()).push(")");
            } else {
                qb.push("c.owner_id = ").push_bind(r.value.clone());
            }
        }
        "member" => {
            qb.push(if yes { "c.member_id IS NOT NULL" } else { "c.member_id IS NULL" });
        }
        "unsubscribed" => {
            qb.push(if yes { "c.unsubscribed <> 0" } else { "c.unsubscribed = 0" });
        }
        "open_deal" => {
            qb.push(if yes { "" } else { "NOT " })
                .push("EXISTS (SELECT 1 FROM crm_deals sd WHERE sd.contact_id = c.id AND sd.status = 'open')");
        }
        "created_days" => {
            qb.push("c.created_at >= ").push_bind(ago(r.value.parse().unwrap_or(30)));
        }
        "active_days" => {
            qb.push("c.last_activity_at >= ").push_bind(ago(r.value.parse().unwrap_or(30)));
        }
        "inactive_days" => {
            qb.push("(c.last_activity_at IS NULL OR c.last_activity_at < ")
                .push_bind(ago(r.value.parse().unwrap_or(30)))
                .push(")");
        }
        "event" => {
            qb.push(if negate { "NOT " } else { "" })
                .push("EXISTS (SELECT 1 FROM crm_events se WHERE se.contact_id = c.id AND se.kind = ")
                .push_bind(r.value.clone())
                .push(")");
        }
        _ => {
            qb.push("1 = 0");
        }
    }
}

fn push_contact_filters(qb: &mut QueryBuilder<'static, Any>, q: &ContactQuery) {
    qb.push(" WHERE 1 = 1");
    if !q.search.trim().is_empty() {
        let p = format!("%{}%", like_escape(q.search.trim()));
        qb.push(" AND (c.email LIKE ")
            .push_bind(p.clone())
            .push(" ESCAPE '!' OR c.name LIKE ")
            .push_bind(p.clone())
            .push(" ESCAPE '!' OR c.phone LIKE ")
            .push_bind(p.clone())
            .push(" ESCAPE '!' OR co.name LIKE ")
            .push_bind(p)
            .push(" ESCAPE '!')");
    }
    if !q.stage.is_empty() {
        qb.push(" AND c.stage = ").push_bind(q.stage.clone());
    }
    if !q.tag.is_empty() {
        let wrapped = concat(&["','", "c.tags", "','"]);
        qb.push(format!(" AND {wrapped} LIKE ")).push_bind(format!("%,{},%", like_escape(&q.tag))).push(" ESCAPE '!'");
    }
    match q.owner.as_str() {
        "" => {}
        "none" => {
            qb.push(" AND c.owner_id IS NULL");
        }
        o => {
            qb.push(" AND c.owner_id = ").push_bind(o.to_string());
        }
    }
    if !q.company_id.is_empty() {
        qb.push(" AND c.company_id = ").push_bind(q.company_id.clone());
    }
    if let Some(seg) = &q.segment {
        qb.push(" AND");
        push_segment(qb, seg);
    }
}

pub async fn browse_contacts(pool: &Db, q: &ContactQuery) -> (Vec<Contact>, i64) {
    let mut count: QueryBuilder<'static, Any> = QueryBuilder::new(format!("SELECT COUNT(*){CONTACT_FROM}"));
    push_contact_filters(&mut count, q);
    let total: i64 = count.build_query_scalar().fetch_one(pool).await.unwrap_or(0);
    let limit = q.limit.clamp(1, 500);
    let page = q.page.max(1);
    let mut qb: QueryBuilder<'static, Any> = QueryBuilder::new(format!("SELECT {CONTACT_COLS}{CONTACT_FROM}"));
    push_contact_filters(&mut qb, q);
    qb.push(match q.sort.as_str() {
        "score" => " ORDER BY c.score DESC, c.created_at DESC",
        "name" => " ORDER BY LOWER(CASE WHEN c.name = '' THEN c.email ELSE c.name END) ASC",
        "oldest" => " ORDER BY c.created_at ASC",
        "active" => " ORDER BY CASE WHEN c.last_activity_at IS NULL THEN 1 ELSE 0 END, c.last_activity_at DESC",
        _ => " ORDER BY c.created_at DESC, c.id DESC",
    });
    qb.push(" LIMIT ").push_bind(limit).push(" OFFSET ").push_bind((page - 1) * limit);
    let rows = qb.build_query_as::<Contact>().fetch_all(pool).await.unwrap_or_else(|e| {
        tracing::error!("crm: browse contacts: {e}");
        Vec::new()
    });
    (rows, total)
}

pub async fn count_segment(pool: &Db, seg: &Segment) -> i64 {
    let mut qb: QueryBuilder<'static, Any> = QueryBuilder::new(format!("SELECT COUNT(*){CONTACT_FROM} WHERE"));
    push_segment(&mut qb, seg);
    qb.build_query_scalar().fetch_one(pool).await.unwrap_or(0)
}

pub async fn contact_matches(pool: &Db, contact_id: &str, seg: &Segment) -> bool {
    let mut qb: QueryBuilder<'static, Any> = QueryBuilder::new(format!("SELECT COUNT(*){CONTACT_FROM} WHERE c.id = "));
    qb.push_bind(contact_id.to_string()).push(" AND");
    push_segment(&mut qb, seg);
    qb.build_query_scalar::<i64>().fetch_one(pool).await.unwrap_or(0) > 0
}

pub async fn segment_contact_ids(pool: &Db, seg: &Segment, limit: i64) -> Vec<String> {
    let mut qb: QueryBuilder<'static, Any> = QueryBuilder::new(format!("SELECT c.id{CONTACT_FROM} WHERE"));
    push_segment(&mut qb, seg);
    qb.push(" LIMIT ").push_bind(limit);
    qb.build_query_scalar().fetch_all(pool).await.unwrap_or_default()
}

#[derive(Debug, Default, Clone)]
pub struct ContactInput {
    pub email: String,
    pub name: String,
    pub phone: String,
    pub job_title: String,
    pub company_id: Option<String>,
    pub owner_id: Option<String>,
    pub stage: String,
    pub manual_score: i64,
    pub tags: String,
    pub city: String,
    pub country: String,
    pub website: String,
    pub notes: String,
}

/// Find or create the contact for an email. Returns (id, created).
pub async fn ensure_contact(
    pool: &Db,
    email: &str,
    name: &str,
    phone: &str,
    source: &str,
    stage: &str,
    at: &str,
) -> Result<(String, bool)> {
    let Some(email) = rules::normalize_email(email) else {
        return Err(vuuut_core::VuuutError::BadRequest("Enter a valid email address.".into()));
    };
    if let Some((id, old_name, old_phone)) =
        sqlx::query_as::<_, (String, String, String)>("SELECT id, name, phone FROM crm_contacts WHERE email = ?")
            .bind(&email)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?
    {
        // Fill blanks from a later source, never overwrite what is there.
        if (old_name.is_empty() && !name.trim().is_empty()) || (old_phone.is_empty() && !phone.trim().is_empty()) {
            sqlx::query("UPDATE crm_contacts SET name = CASE WHEN name = '' THEN ? ELSE name END, phone = CASE WHEN phone = '' THEN ? ELSE phone END WHERE id = ?")
                .bind(vuuut_core::directory::clean(name, rules::MAX_NAME)).bind(vuuut_core::directory::clean(phone, 50)).bind(&id).execute(pool).await.map_err(dberr)?;
        }
        return Ok((id, false));
    }
    let id = ids::new_id();
    let created = if at.is_empty() { now() } else { at.to_string() };
    let member_id: Option<String> = sqlx::query_scalar("SELECT id FROM members WHERE LOWER(email) = ?")
        .bind(&email)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    let res = sqlx::query(
        "INSERT INTO crm_contacts (id, email, name, phone, member_id, stage, source, unsub_token, last_activity_at, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id).bind(&email).bind(vuuut_core::directory::clean(name, rules::MAX_NAME)).bind(vuuut_core::directory::clean(phone, 50))
    .bind(member_id).bind(rules::stage_key(stage).unwrap_or("lead")).bind(source).bind(ids::random_hex(24)).bind(&created).bind(&created).bind(now())
    .execute(pool)
    .await;
    match res {
        Ok(_) => {
            log_event(
                pool,
                &id,
                "contact_created",
                &id,
                "Added to the CRM",
                &format!("From {}", source_label(source)),
                "",
                0,
                &created,
            )
            .await;
            Ok((id, true))
        }
        // Lost a race with another writer for the same email: theirs wins.
        Err(e) if e.as_database_error().map(|d| d.is_unique_violation()).unwrap_or(false) => {
            let id: String = sqlx::query_scalar("SELECT id FROM crm_contacts WHERE email = ?")
                .bind(&email)
                .fetch_one(pool)
                .await
                .map_err(dberr)?;
            Ok((id, false))
        }
        Err(e) => Err(dberr(e)),
    }
}

pub fn source_label(source: &str) -> &'static str {
    match source {
        "member" => "membership",
        "form" => "a form",
        "popup" => "a popup",
        "order" => "the shop",
        "booking" => "a booking",
        "event" => "an event",
        "enquiry" => "an enquiry",
        "course" => "a course",
        "newsletter" => "the newsletter",
        "comment" => "a comment",
        "import" => "an import",
        "journey" => "a journey",
        _ => "staff",
    }
}

pub async fn create_contact(pool: &Db, input: &ContactInput, by: &str) -> Result<String> {
    let (id, created) =
        ensure_contact(pool, &input.email, &input.name, &input.phone, "manual", &input.stage, "").await?;
    if !created {
        return Err(vuuut_core::VuuutError::BadRequest("A contact with that email already exists.".into()));
    }
    update_contact(pool, &id, input, by).await?;
    Ok(id)
}

pub async fn update_contact(pool: &Db, id: &str, input: &ContactInput, by: &str) -> Result<()> {
    let before = find_contact(pool, id)
        .await
        .ok_or_else(|| vuuut_core::VuuutError::NotFoundError { message: "Contact not found.".into(), context: None })?;
    let email = rules::normalize_email(&input.email)
        .ok_or_else(|| vuuut_core::VuuutError::BadRequest("Enter a valid email address.".into()))?;
    let tags = rules::normalize_tags(&input.tags);
    let stage = rules::stage_key(&input.stage).unwrap_or(&before.stage).to_string();
    let res = sqlx::query(
        "UPDATE crm_contacts SET email = ?, name = ?, phone = ?, job_title = ?, company_id = ?, owner_id = ?, manual_score = ?, tags = ?, city = ?, country = ?, website = ?, notes = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&email).bind(vuuut_core::directory::clean(&input.name, rules::MAX_NAME)).bind(vuuut_core::directory::clean(&input.phone, 50))
    .bind(vuuut_core::directory::clean(&input.job_title, 120)).bind(input.company_id.clone()).bind(input.owner_id.clone())
    .bind(input.manual_score.clamp(-100_000, 100_000)).bind(&tags).bind(vuuut_core::directory::clean(&input.city, 100))
    .bind(vuuut_core::directory::clean(&input.country, 100)).bind(vuuut_core::directory::safe_url(&input.website).unwrap_or_default())
    .bind(vuuut_core::directory::clean_text(&input.notes, rules::MAX_BODY)).bind(now()).bind(id)
    .execute(pool)
    .await;
    if let Err(e) = res {
        if e.as_database_error().map(|d| d.is_unique_violation()).unwrap_or(false) {
            return Err(vuuut_core::VuuutError::BadRequest("Another contact already has that email.".into()));
        }
        return Err(dberr(e));
    }
    for t in rules::tag_list(&tags) {
        if !rules::has_tag(&before.tags, t) {
            log_event(pool, id, "tag_added", &ids::new_id(), &format!("Tagged “{t}”"), t, "", 0, &now()).await;
        }
    }
    set_stage(pool, id, &stage, by).await?;
    recompute_score(pool, id).await;
    Ok(())
}

/// Change a contact's stage and record it. No-op if unchanged.
pub async fn set_stage(pool: &Db, id: &str, stage: &str, by: &str) -> Result<bool> {
    let Some(stage) = rules::stage_key(stage) else { return Ok(false) };
    let current: Option<String> = sqlx::query_scalar("SELECT stage FROM crm_contacts WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    let Some(current) = current else { return Ok(false) };
    if current == stage {
        return Ok(false);
    }
    sqlx::query("UPDATE crm_contacts SET stage = ?, updated_at = ? WHERE id = ?")
        .bind(stage)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    let by = if by.is_empty() { String::new() } else { format!(" · {by}") };
    log_event(
        pool,
        id,
        "stage_changed",
        &ids::new_id(),
        &format!("{} → {}", rules::stage_label(&current), rules::stage_label(stage)),
        stage,
        "",
        0,
        &now(),
    )
    .await;
    let _ = by;
    Ok(true)
}

pub async fn add_tag(pool: &Db, id: &str, tag: &str) -> Result<()> {
    let tag = vuuut_core::directory::clean(&tag.to_lowercase(), 40);
    if tag.is_empty() {
        return Ok(());
    }
    let tags: Option<String> = sqlx::query_scalar("SELECT tags FROM crm_contacts WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    let Some(tags) = tags else { return Ok(()) };
    if rules::has_tag(&tags, &tag) {
        return Ok(());
    }
    sqlx::query("UPDATE crm_contacts SET tags = ?, updated_at = ? WHERE id = ?")
        .bind(rules::add_tag(&tags, &tag))
        .bind(now())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    log_event(pool, id, "tag_added", &ids::new_id(), &format!("Tagged “{tag}”"), &tag, "", 0, &now()).await;
    Ok(())
}

pub async fn remove_tag(pool: &Db, id: &str, tag: &str) -> Result<()> {
    let tags: Option<String> = sqlx::query_scalar("SELECT tags FROM crm_contacts WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    if let Some(tags) = tags {
        sqlx::query("UPDATE crm_contacts SET tags = ?, updated_at = ? WHERE id = ?")
            .bind(rules::remove_tag(&tags, tag))
            .bind(now())
            .bind(id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    Ok(())
}

pub async fn set_owner(pool: &Db, id: &str, owner: Option<&str>) -> Result<()> {
    sqlx::query("UPDATE crm_contacts SET owner_id = ?, updated_at = ? WHERE id = ?")
        .bind(owner.map(str::to_string))
        .bind(now())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn add_manual_score(pool: &Db, id: &str, points: i64) -> Result<()> {
    sqlx::query("UPDATE crm_contacts SET manual_score = manual_score + ? WHERE id = ?")
        .bind(points)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    recompute_score(pool, id).await;
    Ok(())
}

pub async fn set_unsubscribed(pool: &Db, id: &str, unsubscribed: bool) -> Result<()> {
    sqlx::query("UPDATE crm_contacts SET unsubscribed = ?, updated_at = ? WHERE id = ?")
        .bind(unsubscribed as i64)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    if unsubscribed {
        log_event(pool, id, "unsubscribed", &ids::new_id(), "Unsubscribed from marketing email", "", "", 0, &now())
            .await;
    }
    Ok(())
}

pub async fn delete_contact(pool: &Db, id: &str) -> Result<()> {
    let mut tx = pool.begin().await.map_err(dberr)?;
    for sql in [
        "DELETE FROM crm_events WHERE contact_id = ?",
        "DELETE FROM crm_journey_runs WHERE contact_id = ?",
        "DELETE FROM crm_activities WHERE contact_id = ?",
        "UPDATE crm_deals SET contact_id = NULL WHERE contact_id = ?",
        "DELETE FROM crm_contacts WHERE id = ?",
    ] {
        sqlx::query(sql).bind(id).execute(&mut *tx).await.map_err(dberr)?;
    }
    tx.commit().await.map_err(dberr)
}

/// score = manual + the points of every event. Promotes to "Marketing
/// qualified" when the score first reaches the configured bar.
pub async fn recompute_score(pool: &Db, id: &str) {
    let points: i64 =
        sqlx::query_scalar("SELECT CAST(COALESCE(SUM(points), 0) AS SIGNED) FROM crm_events WHERE contact_id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap_or(0);
    let _ = sqlx::query("UPDATE crm_contacts SET score = manual_score + ? WHERE id = ?")
        .bind(points)
        .bind(id)
        .execute(pool)
        .await;
    let cfg = config(pool).await;
    if cfg.mql_score > 0 {
        if let Ok(Some((stage, score))) =
            sqlx::query_as::<_, (String, i64)>("SELECT stage, score FROM crm_contacts WHERE id = ?")
                .bind(id)
                .fetch_optional(pool)
                .await
        {
            if score >= cfg.mql_score {
                if let Some(to) = rules::promote(&stage, "mql") {
                    let _ = set_stage(pool, id, to, "score").await;
                }
            }
        }
    }
}

/// After the scoring table changes: re-price every event, then every score.
pub async fn rescore_all(pool: &Db, cfg: &Config) -> Result<()> {
    for e in rules::scorable_kinds() {
        sqlx::query("UPDATE crm_events SET points = ? WHERE kind = ?")
            .bind(cfg.points(e.0))
            .bind(e.0)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    sqlx::query("UPDATE crm_contacts SET score = manual_score + COALESCE((SELECT SUM(e.points) FROM crm_events e WHERE e.contact_id = crm_contacts.id), 0)")
        .execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn stage_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT stage, COUNT(*) FROM crm_contacts GROUP BY stage")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

pub async fn all_tags(pool: &Db) -> Vec<(String, i64)> {
    let rows: Vec<String> =
        sqlx::query_scalar("SELECT tags FROM crm_contacts WHERE tags <> ''").fetch_all(pool).await.unwrap_or_default();
    let mut counts: HashMap<String, i64> = HashMap::new();
    for t in rows.iter().flat_map(|t| rules::tag_list(t)) {
        *counts.entry(t.to_string()).or_default() += 1;
    }
    let mut out: Vec<(String, i64)> = counts.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

pub async fn contact_count(pool: &Db, since: Option<&str>) -> i64 {
    match since {
        Some(s) => sqlx::query_scalar("SELECT COUNT(*) FROM crm_contacts WHERE created_at >= ?")
            .bind(s)
            .fetch_one(pool)
            .await
            .unwrap_or(0),
        None => sqlx::query_scalar("SELECT COUNT(*) FROM crm_contacts").fetch_one(pool).await.unwrap_or(0),
    }
}

pub async fn contacts_per_day(pool: &Db, since: &str) -> Vec<(String, i64)> {
    sqlx::query_as::<_, (String, i64)>("SELECT substr(created_at, 1, 10), COUNT(*) FROM crm_contacts WHERE created_at >= ? GROUP BY substr(created_at, 1, 10)")
        .bind(since).fetch_all(pool).await.unwrap_or_default()
}

pub async fn source_counts(pool: &Db) -> Vec<(String, i64)> {
    sqlx::query_as::<_, (String, i64)>(
        "SELECT source, COUNT(*) FROM crm_contacts GROUP BY source ORDER BY COUNT(*) DESC",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn contacts_by_ids(pool: &Db, ids: &[String]) -> Vec<Contact> {
    if ids.is_empty() {
        return Vec::new();
    }
    let mut qb: QueryBuilder<'static, Any> =
        QueryBuilder::new(format!("SELECT {CONTACT_COLS}{CONTACT_FROM} WHERE c.id IN ("));
    let mut sep = qb.separated(", ");
    for id in ids.iter().take(500) {
        sep.push_bind(id.clone());
    }
    qb.push(")");
    qb.build_query_as::<Contact>().fetch_all(pool).await.unwrap_or_default()
}

/// For pickers: id, label.
pub async fn contact_options(pool: &Db, limit: i64) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, String)>(
        "SELECT id, CASE WHEN name = '' THEN email ELSE name END FROM crm_contacts ORDER BY updated_at DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// events (the timeline and the journey queue)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Event {
    pub id: String,
    pub contact_id: String,
    pub kind: String,
    pub r#ref: String,
    pub title: String,
    pub detail: String,
    pub link: String,
    pub points: i64,
    pub occurred_at: String,
}

const EVENT_COLS: &str = "id, contact_id, kind, ref, title, detail, link, points, occurred_at";

/// Record an event once. Returns true if it was new.
#[allow(clippy::too_many_arguments)]
pub async fn log_event(
    pool: &Db,
    contact_id: &str,
    kind: &str,
    r#ref: &str,
    title: &str,
    detail: &str,
    link: &str,
    points: i64,
    at: &str,
) -> bool {
    let at = if at.is_empty() { now() } else { at.to_string() };
    let res = sqlx::query(
        "INSERT INTO crm_events (id, contact_id, kind, ref, title, detail, link, points, processed, occurred_at, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0, ?, ?)",
    )
    .bind(ids::new_id()).bind(contact_id).bind(kind).bind(vuuut_core::directory::clean(r#ref, 80))
    .bind(vuuut_core::directory::clean(title, 300)).bind(vuuut_core::directory::clean(detail, 500)).bind(vuuut_core::directory::clean(link, 300))
    .bind(points).bind(&at).bind(now())
    .execute(pool)
    .await;
    if res.is_ok() {
        let _ = sqlx::query("UPDATE crm_contacts SET last_activity_at = ? WHERE id = ? AND (last_activity_at IS NULL OR last_activity_at < ?)")
            .bind(&at).bind(contact_id).bind(&at).execute(pool).await;
    }
    res.is_ok()
}

pub async fn timeline(pool: &Db, contact_id: &str, limit: i64) -> Vec<Event> {
    sqlx::query_as::<_, Event>(&format!(
        "SELECT {EVENT_COLS} FROM crm_events WHERE contact_id = ? ORDER BY occurred_at DESC, created_at DESC LIMIT ?"
    ))
    .bind(contact_id)
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn recent_events(pool: &Db, limit: i64) -> Vec<(Event, String)> {
    let rows = sqlx::query_as::<_, Event>(&format!("SELECT {EVENT_COLS} FROM crm_events WHERE kind NOT IN ('contact_created', 'tag_added') ORDER BY occurred_at DESC LIMIT ?"))
        .bind(limit).fetch_all(pool).await.unwrap_or_default();
    let ids: Vec<String> = rows.iter().map(|e| e.contact_id.clone()).collect::<HashSet<_>>().into_iter().collect();
    let names: HashMap<String, String> =
        contacts_by_ids(pool, &ids).await.into_iter().map(|c| (c.id.clone(), c.display_name().to_string())).collect();
    rows.into_iter()
        .map(|e| {
            let n = names.get(&e.contact_id).cloned().unwrap_or_default();
            (e, n)
        })
        .collect()
}

pub async fn unprocessed_events(pool: &Db, limit: i64) -> Vec<Event> {
    sqlx::query_as::<_, Event>(&format!(
        "SELECT {EVENT_COLS} FROM crm_events WHERE processed = 0 ORDER BY created_at ASC LIMIT ?"
    ))
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn mark_processed(pool: &Db, ids: &[String]) {
    for chunk in ids.chunks(200) {
        let mut qb: QueryBuilder<'static, Any> = QueryBuilder::new("UPDATE crm_events SET processed = 1 WHERE id IN (");
        let mut sep = qb.separated(", ");
        for id in chunk {
            sep.push_bind(id.clone());
        }
        qb.push(")");
        let _ = qb.build().execute(pool).await;
    }
}

/// Events recorded before journeys existed must not all fire at once when the
/// first journey goes live: mark everything older than now as seen.
pub async fn mark_all_processed(pool: &Db) {
    let _ = sqlx::query("UPDATE crm_events SET processed = 1 WHERE processed = 0").execute(pool).await;
}

// ---------------------------------------------------------------------------
// sync: other tools' rows → contacts + events
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, Copy)]
pub struct SyncReport {
    pub events: usize,
    pub contacts: usize,
}

struct Incoming {
    kind: &'static str,
    source: &'static str,
    r#ref: String,
    email: String,
    name: String,
    phone: String,
    title: String,
    detail: String,
    link: String,
    at: String,
}

const BATCH: i64 = 2000;

fn not_seen(kind: &str, col: &str) -> String {
    format!("NOT EXISTS (SELECT 1 FROM crm_events e WHERE e.kind = '{kind}' AND e.ref = {col})")
}

async fn gather(pool: &Db) -> Vec<Incoming> {
    let mut out: Vec<Incoming> = Vec::new();

    // members
    let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT m.id, m.email, COALESCE(m.name, ''), m.status, m.created_at FROM members m WHERE {} LIMIT {BATCH}",
        not_seen("member_signup", "m.id")
    ))
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    for (id, email, name, status, at) in rows {
        out.push(Incoming {
            kind: "member_signup",
            source: "member",
            r#ref: id.clone(),
            email,
            name,
            phone: String::new(),
            title: "Became a member".into(),
            detail: format!("{} member", status),
            link: format!("/vuuut/members/{id}/"),
            at,
        });
    }
    let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT m.id, m.email, COALESCE(m.name, ''), m.status, m.updated_at FROM members m WHERE m.status IN ('paid', 'comped') AND {} LIMIT {BATCH}",
        not_seen("member_paid", "m.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, email, name, status, at) in rows {
        out.push(Incoming {
            kind: "member_paid",
            source: "member",
            r#ref: id.clone(),
            email,
            name,
            phone: String::new(),
            title: if status == "comped" { "Given complimentary access".into() } else { "Became a paid member".into() },
            detail: String::new(),
            link: format!("/vuuut/members/{id}/"),
            at,
        });
    }

    // form responses: the email is whichever answer holds one
    // `data` is MEDIUMTEXT: MySQL hands it back as a blob, hence `Text`.
    let rows: Vec<(String, String, Text, Option<String>, String, String)> = sqlx::query_as(&format!(
        "SELECT s.id, s.form_name, COALESCE(s.data, ''), s.member_id, s.created_at, COALESCE(s.page_path, '') FROM form_submissions s WHERE s.status <> 'spam' AND {} LIMIT {BATCH}",
        not_seen("form_submitted", "s.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, form, data, member_id, at, path) in rows {
        let answers = vuuut_core::forms::parse_answers(&data.0);
        let mut email = answers
            .iter()
            .find(|a| a.kind == "email" && rules::normalize_email(&a.value).is_some())
            .or_else(|| answers.iter().find(|a| rules::normalize_email(&a.value).is_some()))
            .map(|a| a.value.clone())
            .unwrap_or_default();
        if email.is_empty() {
            if let Some(mid) = member_id {
                email = sqlx::query_scalar("SELECT email FROM members WHERE id = ?")
                    .bind(mid)
                    .fetch_optional(pool)
                    .await
                    .ok()
                    .flatten()
                    .unwrap_or_default();
            }
        }
        let name = answers
            .iter()
            .find(|a| {
                let l = a.label.to_lowercase();
                l.contains("name") && !l.contains("company") && !l.contains("user")
            })
            .map(|a| a.value.clone())
            .unwrap_or_default();
        let phone = answers
            .iter()
            .find(|a| a.kind == "tel" || a.label.to_lowercase().contains("phone"))
            .map(|a| a.value.clone())
            .unwrap_or_default();
        out.push(Incoming {
            kind: "form_submitted",
            source: "form",
            r#ref: id.clone(),
            email,
            name,
            phone,
            title: format!("Submitted “{form}”"),
            detail: path,
            link: format!("/vuuut/forms/responses/{id}/"),
            at,
        });
    }

    // popup leads
    let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT l.id, l.email, COALESCE(l.name, ''), COALESCE(l.source_url, ''), l.created_at FROM popup_leads l WHERE {} LIMIT {BATCH}",
        not_seen("popup_lead", "l.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, email, name, url, at) in rows {
        out.push(Incoming {
            kind: "popup_lead",
            source: "popup",
            r#ref: id,
            email,
            name,
            phone: String::new(),
            title: "Signed up through a popup".into(),
            detail: url,
            link: "/vuuut/popups/".into(),
            at,
        });
    }

    // orders
    let rows: Vec<(String, i64, String, String, i64, String, String, String)> = sqlx::query_as(&format!(
        "SELECT o.id, o.number, o.email, COALESCE(o.phone, ''), o.total_cents, o.currency, o.status, o.created_at FROM ecom_orders o WHERE o.email <> '' AND {} LIMIT {BATCH}",
        not_seen("order_placed", "o.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, number, email, phone, total, currency, status, at) in rows {
        let name: String = sqlx::query_scalar(&format!(
            "SELECT TRIM({}) FROM ecom_customers WHERE email = ?",
            concat(&["COALESCE(first_name, '')", "' '", "COALESCE(last_name, '')"])
        ))
        .bind(&email)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .unwrap_or_default();
        out.push(Incoming {
            kind: "order_placed",
            source: "order",
            r#ref: id.clone(),
            email,
            name,
            phone,
            title: format!("Order #{number} · {}", rules::money(total, &currency)),
            detail: status,
            link: format!("/vuuut/ecom/orders/{id}/"),
            at,
        });
    }

    // bookings
    let rows: Vec<(String, String, String, String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT b.id, b.email, b.name, COALESCE(b.phone, ''), COALESCE(s.name, ''), b.starts_at, b.created_at FROM booking_bookings b LEFT JOIN booking_services s ON s.id = b.service_id WHERE b.email <> '' AND {} LIMIT {BATCH}",
        not_seen("booking_made", "b.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, email, name, phone, service, starts, at) in rows {
        out.push(Incoming {
            kind: "booking_made",
            source: "booking",
            r#ref: id.clone(),
            email,
            name,
            phone,
            title: format!("Booked {}", if service.is_empty() { "an appointment".to_string() } else { service }),
            detail: format!("For {}", &starts[..starts.len().min(16)]),
            link: format!("/vuuut/booking/bookings/{id}/"),
            at,
        });
    }

    // event registrations (Tools → Events)
    let rows: Vec<(String, String, String, String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT r.id, r.email, r.name, COALESCE(r.phone, ''), COALESCE(ev.title, ''), r.occurrence, r.created_at FROM event_registrations r LEFT JOIN events ev ON ev.id = r.event_id WHERE r.email <> '' AND r.status <> 'cancelled' AND {} LIMIT {BATCH}",
        not_seen("event_registered", "r.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, email, name, phone, title, at_time, at) in rows {
        out.push(Incoming {
            kind: "event_registered",
            source: "event",
            r#ref: id.clone(),
            email,
            name,
            phone,
            title: format!("Registered for {}", if title.is_empty() { "an event".to_string() } else { title }),
            detail: format!("For {}", &at_time[..at_time.len().min(16)]),
            link: format!("/vuuut/events/registrations/{id}/"),
            at,
        });
    }

    // enquiries: portfolio, property, podcast
    let rows: Vec<(String, String, String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT q.id, q.email, q.name, COALESCE(q.phone, ''), COALESCE(q.project, ''), q.created_at FROM portfolio_enquiries q WHERE q.email <> '' AND {} LIMIT {BATCH}",
        not_seen("enquiry", "q.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, email, name, phone, project, at) in rows {
        out.push(Incoming {
            kind: "enquiry",
            source: "enquiry",
            r#ref: id.clone(),
            email,
            name,
            phone,
            title: "Sent a project enquiry".into(),
            detail: project,
            link: format!("/vuuut/portfolio/enquiries/{id}/"),
            at,
        });
    }
    let rows: Vec<(String, String, String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT q.id, q.email, q.name, COALESCE(q.phone, ''), q.kind, q.created_at FROM property_enquiries q WHERE q.email <> '' AND {} LIMIT {BATCH}",
        not_seen("enquiry", "q.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, email, name, phone, kind, at) in rows {
        out.push(Incoming {
            kind: "enquiry",
            source: "enquiry",
            r#ref: id,
            email,
            name,
            phone,
            title: format!("Property {}", kind.replace('_', " ")),
            detail: String::new(),
            link: "/vuuut/properties/enquiries/".into(),
            at,
        });
    }
    let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT q.id, q.email, q.name, q.kind, q.created_at FROM podcast_requests q WHERE q.email <> '' AND {} LIMIT {BATCH}",
        not_seen("enquiry", "q.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, email, name, kind, at) in rows {
        out.push(Incoming {
            kind: "enquiry",
            source: "enquiry",
            r#ref: id,
            email,
            name,
            phone: String::new(),
            title: format!("Podcast {} request", kind.replace('_', " ")),
            detail: String::new(),
            link: "/vuuut/podcast/requests/".into(),
            at,
        });
    }

    // course enrolments
    let rows: Vec<(String, String, String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT en.id, m.email, COALESCE(m.name, ''), COALESCE(co.title, ''), en.course_id, en.created_at FROM lms_enrollments en JOIN members m ON m.id = en.member_id LEFT JOIN lms_courses co ON co.id = en.course_id WHERE {} LIMIT {BATCH}",
        not_seen("course_enrolled", "en.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, email, name, course, course_id, at) in rows {
        out.push(Incoming {
            kind: "course_enrolled",
            source: "course",
            r#ref: id,
            email,
            name,
            phone: String::new(),
            title: format!("Enrolled in {}", if course.is_empty() { "a course".to_string() } else { course }),
            detail: String::new(),
            link: format!("/vuuut/lms/courses/{course_id}/"),
            at,
        });
    }

    // newsletter opens
    let rows: Vec<(String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT r.id, r.email_address, COALESCE(em.subject, ''), r.opened_at FROM email_recipients r LEFT JOIN emails em ON em.id = r.email_id WHERE r.opened_at IS NOT NULL AND {} LIMIT {BATCH}",
        not_seen("email_opened", "r.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, email, subject, at) in rows {
        out.push(Incoming {
            kind: "email_opened",
            source: "newsletter",
            r#ref: id,
            email,
            name: String::new(),
            phone: String::new(),
            title: format!("Opened “{subject}”"),
            detail: String::new(),
            link: String::new(),
            at,
        });
    }

    // comments
    let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(&format!(
        "SELECT cm.id, m.email, COALESCE(m.name, ''), COALESCE(p.title, ''), cm.created_at FROM comments cm JOIN members m ON m.id = cm.member_id LEFT JOIN posts p ON p.id = cm.post_id WHERE cm.status = 'published' AND {} LIMIT {BATCH}",
        not_seen("comment", "cm.id")
    )).fetch_all(pool).await.unwrap_or_default();
    for (id, email, name, title, at) in rows {
        out.push(Incoming {
            kind: "comment",
            source: "comment",
            r#ref: id,
            email,
            name,
            phone: String::new(),
            title: format!("Commented on “{title}”"),
            detail: String::new(),
            link: "/vuuut/comments/".into(),
            at,
        });
    }

    out
}

/// Pull everything new from the other tools. Safe to run any time.
pub async fn sync(pool: &Db) -> SyncReport {
    let cfg = config(pool).await;
    let mut incoming = gather(pool).await;
    // Oldest first, so a contact's source is the first thing they did.
    incoming.sort_by(|a, b| a.at.cmp(&b.at));
    let mut report = SyncReport::default();
    let mut touched: HashSet<String> = HashSet::new();
    let mut ids_by_email: HashMap<String, String> = HashMap::new();
    for inc in incoming {
        let Some(email) = rules::normalize_email(&inc.email) else { continue };
        let first_stage = if inc.kind == "member_signup" { "subscriber" } else { "lead" };
        let id = match ids_by_email.get(&email) {
            Some(id) => id.clone(),
            None => match ensure_contact(pool, &email, &inc.name, &inc.phone, inc.source, first_stage, &inc.at).await {
                Ok((id, created)) => {
                    if created {
                        report.contacts += 1;
                    }
                    ids_by_email.insert(email.clone(), id.clone());
                    id
                }
                Err(_) => continue,
            },
        };
        if log_event(pool, &id, inc.kind, &inc.r#ref, &inc.title, &inc.detail, &inc.link, cfg.points(inc.kind), &inc.at)
            .await
        {
            report.events += 1;
            touched.insert(id.clone());
            if inc.kind == "member_signup" {
                let _ = sqlx::query("UPDATE crm_contacts SET member_id = ? WHERE id = ? AND member_id IS NULL")
                    .bind(&inc.r#ref)
                    .bind(&id)
                    .execute(pool)
                    .await;
            }
            if let Some(to) = rules::event_promotes_to(inc.kind) {
                let current: String = sqlx::query_scalar("SELECT stage FROM crm_contacts WHERE id = ?")
                    .bind(&id)
                    .fetch_one(pool)
                    .await
                    .unwrap_or_default();
                if let Some(to) = rules::promote(&current, to) {
                    let _ = set_stage(pool, &id, to, "").await;
                }
            }
        }
    }
    for id in touched {
        recompute_score(pool, &id).await;
    }
    report
}

// ---------------------------------------------------------------------------
// companies
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Company {
    pub id: String,
    pub name: String,
    pub domain: String,
    pub industry: String,
    pub size: String,
    pub phone: String,
    pub city: String,
    pub country: String,
    pub owner_id: Option<String>,
    #[sqlx(try_from = "Text")]
    pub notes: String,
    pub contacts: i64,
    pub open_deals: i64,
    pub open_value: i64,
    pub created_at: String,
}

const COMPANY_SELECT: &str = "SELECT co.id, co.name, co.domain, co.industry, co.size, co.phone, co.city, co.country, co.owner_id, COALESCE(co.notes, '') AS notes, \
(SELECT COUNT(*) FROM crm_contacts c WHERE c.company_id = co.id) AS contacts, \
(SELECT COUNT(*) FROM crm_deals d WHERE d.company_id = co.id AND d.status = 'open') AS open_deals, \
CAST((SELECT COALESCE(SUM(d.value_cents), 0) FROM crm_deals d WHERE d.company_id = co.id AND d.status = 'open') AS SIGNED) AS open_value, \
co.created_at FROM crm_companies co";

pub async fn companies(pool: &Db, search: &str) -> Vec<Company> {
    if search.trim().is_empty() {
        sqlx::query_as::<_, Company>(&format!("{COMPANY_SELECT} ORDER BY LOWER(co.name)"))
            .fetch_all(pool)
            .await
            .unwrap_or_default()
    } else {
        let p = format!("%{}%", like_escape(search.trim()));
        sqlx::query_as::<_, Company>(&format!(
            "{COMPANY_SELECT} WHERE co.name LIKE ? ESCAPE '!' OR co.domain LIKE ? ESCAPE '!' ORDER BY LOWER(co.name)"
        ))
        .bind(p.clone())
        .bind(p)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
    }
}

pub async fn find_company(pool: &Db, id: &str) -> Option<Company> {
    sqlx::query_as::<_, Company>(&format!("{COMPANY_SELECT} WHERE co.id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn company_options(pool: &Db) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, String)>("SELECT id, name FROM crm_companies ORDER BY LOWER(name)")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

#[derive(Debug, Default, Clone)]
pub struct CompanyInput {
    pub name: String,
    pub domain: String,
    pub industry: String,
    pub size: String,
    pub phone: String,
    pub city: String,
    pub country: String,
    pub owner_id: Option<String>,
    pub notes: String,
}

pub async fn save_company(pool: &Db, id: Option<&str>, c: &CompanyInput) -> Result<String> {
    use vuuut_core::directory::{clean, clean_text};
    let name = clean(&c.name, 191);
    if name.is_empty() {
        return Err(vuuut_core::VuuutError::BadRequest("Give the company a name.".into()));
    }
    let domain = clean(
        &c.domain
            .to_lowercase()
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_start_matches("www.")
            .trim_end_matches('/'),
        191,
    );
    let n = now();
    let id = match id {
        Some(id) => {
            sqlx::query("UPDATE crm_companies SET name = ?, domain = ?, industry = ?, size = ?, phone = ?, city = ?, country = ?, owner_id = ?, notes = ?, updated_at = ? WHERE id = ?")
                .bind(&name).bind(&domain).bind(clean(&c.industry, 100)).bind(clean(&c.size, 40)).bind(clean(&c.phone, 50)).bind(clean(&c.city, 100)).bind(clean(&c.country, 100))
                .bind(c.owner_id.clone()).bind(clean_text(&c.notes, rules::MAX_BODY)).bind(&n).bind(id).execute(pool).await.map_err(dberr)?;
            id.to_string()
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO crm_companies (id, name, domain, industry, size, phone, city, country, owner_id, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")
                .bind(&id).bind(&name).bind(&domain).bind(clean(&c.industry, 100)).bind(clean(&c.size, 40)).bind(clean(&c.phone, 50)).bind(clean(&c.city, 100)).bind(clean(&c.country, 100))
                .bind(c.owner_id.clone()).bind(clean_text(&c.notes, rules::MAX_BODY)).bind(&n).bind(&n).execute(pool).await.map_err(dberr)?;
            id
        }
    };
    Ok(id)
}

/// Find a company by name (case-insensitive), creating it if new.
pub async fn company_by_name(pool: &Db, name: &str) -> Result<Option<String>> {
    let name = vuuut_core::directory::clean(name, 191);
    if name.is_empty() {
        return Ok(None);
    }
    if let Some(id) = sqlx::query_scalar::<_, String>("SELECT id FROM crm_companies WHERE LOWER(name) = ?")
        .bind(name.to_lowercase())
        .fetch_optional(pool)
        .await
        .map_err(dberr)?
    {
        return Ok(Some(id));
    }
    save_company(pool, None, &CompanyInput { name, ..Default::default() }).await.map(Some)
}

/// Group contacts with a business email domain into companies.
pub async fn companies_from_domains(pool: &Db) -> Result<usize> {
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT id, email FROM crm_contacts WHERE company_id IS NULL")
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    let mut by_domain: HashMap<String, Vec<String>> = HashMap::new();
    for (id, email) in rows {
        if let Some(d) = rules::email_domain(&email) {
            by_domain.entry(d.to_string()).or_default().push(id);
        }
    }
    let mut linked = 0;
    for (domain, contact_ids) in by_domain {
        let existing: Option<String> = sqlx::query_scalar("SELECT id FROM crm_companies WHERE domain = ?")
            .bind(&domain)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?;
        let company_id = match existing {
            Some(id) => id,
            None => {
                let label = domain.split('.').next().unwrap_or(&domain);
                let mut name: String = label.chars().take(1).flat_map(char::to_uppercase).collect();
                name.push_str(&label.chars().skip(1).collect::<String>());
                save_company(pool, None, &CompanyInput { name, domain: domain.clone(), ..Default::default() }).await?
            }
        };
        for cid in contact_ids {
            sqlx::query("UPDATE crm_contacts SET company_id = ? WHERE id = ?")
                .bind(&company_id)
                .bind(&cid)
                .execute(pool)
                .await
                .map_err(dberr)?;
            linked += 1;
        }
    }
    Ok(linked)
}

pub async fn delete_company(pool: &Db, id: &str) -> Result<()> {
    let mut tx = pool.begin().await.map_err(dberr)?;
    for sql in [
        "UPDATE crm_contacts SET company_id = NULL WHERE company_id = ?",
        "UPDATE crm_deals SET company_id = NULL WHERE company_id = ?",
        "UPDATE crm_activities SET company_id = NULL WHERE company_id = ?",
        "DELETE FROM crm_companies WHERE id = ?",
    ] {
        sqlx::query(sql).bind(id).execute(&mut *tx).await.map_err(dberr)?;
    }
    tx.commit().await.map_err(dberr)
}

// ---------------------------------------------------------------------------
// deals
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Deal {
    pub id: String,
    pub title: String,
    pub value_cents: i64,
    pub currency: String,
    pub stage: String,
    pub status: String,
    pub contact_id: Option<String>,
    pub contact_name: String,
    pub company_id: Option<String>,
    pub company_name: String,
    pub owner_id: Option<String>,
    pub expected_close: Option<String>,
    pub lost_reason: String,
    pub position: i64,
    #[sqlx(try_from = "Text")]
    pub notes: String,
    pub closed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

const DEAL_SELECT: &str = "SELECT d.id, d.title, d.value_cents, d.currency, d.stage, d.status, d.contact_id, \
COALESCE(CASE WHEN c.name = '' THEN c.email ELSE c.name END, '') AS contact_name, d.company_id, COALESCE(co.name, '') AS company_name, d.owner_id, \
d.expected_close, d.lost_reason, d.position, COALESCE(d.notes, '') AS notes, d.closed_at, d.created_at, d.updated_at \
FROM crm_deals d LEFT JOIN crm_contacts c ON c.id = d.contact_id LEFT JOIN crm_companies co ON co.id = d.company_id";

pub async fn find_deal(pool: &Db, id: &str) -> Option<Deal> {
    sqlx::query_as::<_, Deal>(&format!("{DEAL_SELECT} WHERE d.id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn open_deals(pool: &Db, owner: Option<&str>) -> Vec<Deal> {
    match owner {
        Some(o) => sqlx::query_as::<_, Deal>(&format!(
            "{DEAL_SELECT} WHERE d.status = 'open' AND d.owner_id = ? ORDER BY d.position, d.created_at"
        ))
        .bind(o)
        .fetch_all(pool)
        .await
        .unwrap_or_default(),
        None => sqlx::query_as::<_, Deal>(&format!(
            "{DEAL_SELECT} WHERE d.status = 'open' ORDER BY d.position, d.created_at"
        ))
        .fetch_all(pool)
        .await
        .unwrap_or_default(),
    }
}

pub async fn closed_deals(pool: &Db, status: &str, limit: i64) -> Vec<Deal> {
    sqlx::query_as::<_, Deal>(&format!("{DEAL_SELECT} WHERE d.status = ? ORDER BY d.closed_at DESC LIMIT ?"))
        .bind(status)
        .bind(limit)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn deals_for_contact(pool: &Db, contact_id: &str) -> Vec<Deal> {
    sqlx::query_as::<_, Deal>(&format!("{DEAL_SELECT} WHERE d.contact_id = ? ORDER BY d.created_at DESC"))
        .bind(contact_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn deals_for_company(pool: &Db, company_id: &str) -> Vec<Deal> {
    sqlx::query_as::<_, Deal>(&format!("{DEAL_SELECT} WHERE d.company_id = ? ORDER BY d.created_at DESC"))
        .bind(company_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

#[derive(Debug, Default, Clone)]
pub struct DealInput {
    pub title: String,
    pub value_cents: i64,
    pub stage: String,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub owner_id: Option<String>,
    pub expected_close: Option<String>,
    pub notes: String,
}

pub async fn save_deal(pool: &Db, id: Option<&str>, d: &DealInput, cfg: &Config) -> Result<String> {
    use vuuut_core::directory::{clean, clean_text};
    let title = clean(&d.title, 191);
    if title.is_empty() {
        return Err(vuuut_core::VuuutError::BadRequest("Give the deal a name.".into()));
    }
    let stage = cfg.stage(&d.stage).map(|s| s.key.clone()).unwrap_or_else(|| cfg.first_stage().to_string());
    let close = d
        .expected_close
        .as_deref()
        .filter(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok())
        .map(str::to_string);
    // A deal for a contact at a company belongs to that company too.
    let company_id = match (&d.company_id, &d.contact_id) {
        (Some(c), _) => Some(c.clone()),
        (None, Some(contact)) => {
            sqlx::query_scalar::<_, Option<String>>("SELECT company_id FROM crm_contacts WHERE id = ?")
                .bind(contact)
                .fetch_optional(pool)
                .await
                .ok()
                .flatten()
                .flatten()
        }
        _ => None,
    };
    let n = now();
    match id {
        Some(id) => {
            sqlx::query("UPDATE crm_deals SET title = ?, value_cents = ?, stage = ?, contact_id = ?, company_id = ?, owner_id = ?, expected_close = ?, notes = ?, updated_at = ? WHERE id = ?")
                .bind(&title).bind(d.value_cents.max(0)).bind(&stage).bind(d.contact_id.clone()).bind(company_id).bind(d.owner_id.clone()).bind(close)
                .bind(clean_text(&d.notes, rules::MAX_BODY)).bind(&n).bind(id).execute(pool).await.map_err(dberr)?;
            Ok(id.to_string())
        }
        None => {
            let id = ids::new_id();
            let pos: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(position), 0) + 1 FROM crm_deals WHERE stage = ?")
                .bind(&stage)
                .fetch_one(pool)
                .await
                .unwrap_or(0);
            sqlx::query("INSERT INTO crm_deals (id, title, value_cents, currency, stage, status, contact_id, company_id, owner_id, expected_close, position, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 'open', ?, ?, ?, ?, ?, ?, ?, ?)")
                .bind(&id).bind(&title).bind(d.value_cents.max(0)).bind(&cfg.currency).bind(&stage).bind(d.contact_id.clone()).bind(company_id).bind(d.owner_id.clone()).bind(close)
                .bind(pos).bind(clean_text(&d.notes, rules::MAX_BODY)).bind(&n).bind(&n).execute(pool).await.map_err(dberr)?;
            if let Some(c) = &d.contact_id {
                log_event(
                    pool,
                    c,
                    "deal_created",
                    &id,
                    &format!("Deal “{title}” created"),
                    &rules::money(d.value_cents, &cfg.currency),
                    &format!("/vuuut/crm/deals/{id}/"),
                    0,
                    &n,
                )
                .await;
                if let Ok(Some(stage)) = sqlx::query_scalar::<_, String>("SELECT stage FROM crm_contacts WHERE id = ?")
                    .bind(c)
                    .fetch_optional(pool)
                    .await
                {
                    if let Some(to) = rules::promote(&stage, "opportunity") {
                        let _ = set_stage(pool, c, to, "").await;
                    }
                }
            }
            Ok(id)
        }
    }
}

/// Move a deal to a stage, at a position among that stage's deals.
pub async fn move_deal(pool: &Db, id: &str, stage: &str, before: Option<&str>) -> Result<()> {
    let mut ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM crm_deals WHERE stage = ? AND status = 'open' AND id <> ? ORDER BY position, created_at",
    )
    .bind(stage)
    .bind(id)
    .fetch_all(pool)
    .await
    .map_err(dberr)?;
    let at = before.and_then(|b| ids.iter().position(|x| x == b)).unwrap_or(ids.len());
    ids.insert(at, id.to_string());
    let mut tx = pool.begin().await.map_err(dberr)?;
    sqlx::query("UPDATE crm_deals SET stage = ?, updated_at = ? WHERE id = ?")
        .bind(stage)
        .bind(now())
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;
    for (i, d) in ids.iter().enumerate() {
        sqlx::query("UPDATE crm_deals SET position = ? WHERE id = ?")
            .bind(i as i64)
            .bind(d)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }
    tx.commit().await.map_err(dberr)
}

pub async fn close_deal(pool: &Db, id: &str, won: bool, reason: &str) -> Result<()> {
    let deal = find_deal(pool, id)
        .await
        .ok_or_else(|| vuuut_core::VuuutError::NotFoundError { message: "Deal not found.".into(), context: None })?;
    let n = now();
    sqlx::query("UPDATE crm_deals SET status = ?, lost_reason = ?, closed_at = ?, updated_at = ? WHERE id = ?")
        .bind(if won { "won" } else { "lost" })
        .bind(vuuut_core::directory::clean(reason, 300))
        .bind(&n)
        .bind(&n)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    if let Some(c) = &deal.contact_id {
        let kind = if won { "deal_won" } else { "deal_lost" };
        log_event(
            pool,
            c,
            kind,
            &format!("{id}:{}", ids::random_hex(4)),
            &format!("Deal “{}” {}", deal.title, if won { "won" } else { "lost" }),
            &rules::money(deal.value_cents, &deal.currency),
            &format!("/vuuut/crm/deals/{id}/"),
            0,
            &n,
        )
        .await;
        if won {
            if let Ok(Some(stage)) = sqlx::query_scalar::<_, String>("SELECT stage FROM crm_contacts WHERE id = ?")
                .bind(c)
                .fetch_optional(pool)
                .await
            {
                if let Some(to) = rules::promote(&stage, "customer") {
                    let _ = set_stage(pool, c, to, "").await;
                }
            }
        }
    }
    Ok(())
}

pub async fn reopen_deal(pool: &Db, id: &str) -> Result<()> {
    sqlx::query(
        "UPDATE crm_deals SET status = 'open', closed_at = NULL, lost_reason = '', updated_at = ? WHERE id = ?",
    )
    .bind(now())
    .bind(id)
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(())
}

pub async fn delete_deal(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("UPDATE crm_activities SET deal_id = NULL WHERE deal_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM crm_deals WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

#[derive(Debug, Default, Clone)]
pub struct DealStats {
    pub open: i64,
    pub open_value: i64,
    pub weighted: i64,
    pub won_count: i64,
    pub won_value: i64,
    pub lost_count: i64,
}

pub async fn deal_stats(pool: &Db, cfg: &Config, since: &str) -> DealStats {
    let open: Vec<(String, i64)> = sqlx::query_as("SELECT stage, value_cents FROM crm_deals WHERE status = 'open'")
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    let mut s = DealStats { open: open.len() as i64, ..Default::default() };
    for (stage, v) in &open {
        s.open_value += v;
        s.weighted += v * cfg.stage(stage).map(|x| x.probability).unwrap_or(0) / 100;
    }
    let closed: Vec<(String, i64)> =
        sqlx::query_as("SELECT status, value_cents FROM crm_deals WHERE status IN ('won', 'lost') AND closed_at >= ?")
            .bind(since)
            .fetch_all(pool)
            .await
            .unwrap_or_default();
    for (status, v) in closed {
        if status == "won" {
            s.won_count += 1;
            s.won_value += v;
        } else {
            s.lost_count += 1;
        }
    }
    s
}

// ---------------------------------------------------------------------------
// activities & tasks
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Activity {
    pub id: String,
    pub kind: String,
    pub subject: String,
    #[sqlx(try_from = "Text")]
    pub body: String,
    pub contact_id: Option<String>,
    pub contact_name: String,
    pub company_id: Option<String>,
    pub deal_id: Option<String>,
    pub deal_title: String,
    pub owner_id: Option<String>,
    pub created_by: Option<String>,
    pub due_at: Option<String>,
    pub done_at: Option<String>,
    pub created_at: String,
}

const ACTIVITY_SELECT: &str = "SELECT a.id, a.kind, a.subject, COALESCE(a.body, '') AS body, a.contact_id, \
COALESCE(CASE WHEN c.name = '' THEN c.email ELSE c.name END, '') AS contact_name, a.company_id, a.deal_id, COALESCE(d.title, '') AS deal_title, \
a.owner_id, a.created_by, a.due_at, a.done_at, a.created_at \
FROM crm_activities a LEFT JOIN crm_contacts c ON c.id = a.contact_id LEFT JOIN crm_deals d ON d.id = a.deal_id";

#[derive(Debug, Default, Clone)]
pub struct ActivityInput {
    pub kind: String,
    pub subject: String,
    pub body: String,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub deal_id: Option<String>,
    pub owner_id: Option<String>,
    pub due_at: Option<String>,
}

pub async fn add_activity(pool: &Db, a: &ActivityInput, by: &str) -> Result<String> {
    use vuuut_core::directory::{clean, clean_text};
    let kind = rules::activity_kind(&a.kind).unwrap_or("note");
    let subject = clean(&a.subject, 300);
    let body = clean_text(&a.body, rules::MAX_BODY);
    if subject.is_empty() && body.is_empty() {
        return Err(vuuut_core::VuuutError::BadRequest("Write something first.".into()));
    }
    let id = ids::new_id();
    let n = now();
    sqlx::query("INSERT INTO crm_activities (id, kind, subject, body, contact_id, company_id, deal_id, owner_id, created_by, due_at, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(&id).bind(kind).bind(&subject).bind(&body).bind(a.contact_id.clone()).bind(a.company_id.clone()).bind(a.deal_id.clone())
        .bind(a.owner_id.clone().or_else(|| (!by.is_empty()).then(|| by.to_string()))).bind((!by.is_empty()).then(|| by.to_string())).bind(a.due_at.clone()).bind(&n).bind(&n)
        .execute(pool).await.map_err(dberr)?;
    if let Some(c) = &a.contact_id {
        if kind != "task" {
            let _ = sqlx::query("UPDATE crm_contacts SET last_activity_at = ? WHERE id = ?")
                .bind(&n)
                .bind(c)
                .execute(pool)
                .await;
        }
    }
    Ok(id)
}

pub async fn activities_for(pool: &Db, col: &str, id: &str) -> Vec<Activity> {
    let col = match col {
        "deal" => "a.deal_id",
        "company" => "a.company_id",
        _ => "a.contact_id",
    };
    sqlx::query_as::<_, Activity>(&format!("{ACTIVITY_SELECT} WHERE {col} = ? ORDER BY CASE WHEN a.kind = 'task' AND a.done_at IS NULL THEN 0 ELSE 1 END, a.created_at DESC LIMIT 200"))
        .bind(id).fetch_all(pool).await.unwrap_or_default()
}

pub async fn find_activity(pool: &Db, id: &str) -> Option<Activity> {
    sqlx::query_as::<_, Activity>(&format!("{ACTIVITY_SELECT} WHERE a.id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// view: open | overdue | today | upcoming | done.
pub async fn tasks(pool: &Db, view: &str, owner: Option<&str>) -> Vec<Activity> {
    let today_end = format!("{} 23:59:59", Utc::now().format("%Y-%m-%d"));
    let today_start = format!("{} 00:00:00", Utc::now().format("%Y-%m-%d"));
    let mut qb: QueryBuilder<'static, Any> = QueryBuilder::new(format!("{ACTIVITY_SELECT} WHERE a.kind = 'task'"));
    match view {
        "done" => {
            qb.push(" AND a.done_at IS NOT NULL");
        }
        "overdue" => {
            qb.push(" AND a.done_at IS NULL AND a.due_at < ").push_bind(today_start);
        }
        "today" => {
            qb.push(" AND a.done_at IS NULL AND a.due_at >= ")
                .push_bind(today_start)
                .push(" AND a.due_at <= ")
                .push_bind(today_end);
        }
        "upcoming" => {
            qb.push(" AND a.done_at IS NULL AND (a.due_at IS NULL OR a.due_at > ").push_bind(today_end).push(")");
        }
        _ => {
            qb.push(" AND a.done_at IS NULL");
        }
    }
    if let Some(o) = owner {
        qb.push(" AND a.owner_id = ").push_bind(o.to_string());
    }
    qb.push(if view == "done" {
        " ORDER BY a.done_at DESC LIMIT 200"
    } else {
        " ORDER BY CASE WHEN a.due_at IS NULL THEN 1 ELSE 0 END, a.due_at ASC, a.created_at ASC LIMIT 500"
    });
    qb.build_query_as::<Activity>().fetch_all(pool).await.unwrap_or_default()
}

pub async fn task_counts(pool: &Db, owner: Option<&str>) -> (i64, i64, i64) {
    let today_start = format!("{} 00:00:00", Utc::now().format("%Y-%m-%d"));
    let today_end = format!("{} 23:59:59", Utc::now().format("%Y-%m-%d"));
    let count = |extra: &'static str, binds: Vec<String>| {
        let mut qb: QueryBuilder<'static, Any> =
            QueryBuilder::new("SELECT COUNT(*) FROM crm_activities WHERE kind = 'task' AND done_at IS NULL");
        let mut parts = extra.split('?');
        qb.push(parts.next().unwrap_or(""));
        for (b, rest) in binds.into_iter().zip(parts) {
            qb.push_bind(b).push(rest);
        }
        if let Some(o) = owner {
            qb.push(" AND owner_id = ").push_bind(o.to_string());
        }
        qb
    };
    let open: i64 = count("", vec![]).build_query_scalar().fetch_one(pool).await.unwrap_or(0);
    let overdue: i64 =
        count(" AND due_at < ?", vec![today_start.clone()]).build_query_scalar().fetch_one(pool).await.unwrap_or(0);
    let today: i64 = count(" AND due_at >= ? AND due_at <= ?", vec![today_start, today_end])
        .build_query_scalar()
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    (open, overdue, today)
}

pub async fn set_task_done(pool: &Db, id: &str, done: bool) -> Result<()> {
    let n = now();
    sqlx::query("UPDATE crm_activities SET done_at = ?, updated_at = ? WHERE id = ? AND kind = 'task'")
        .bind(done.then(|| n.clone()))
        .bind(&n)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn delete_activity(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM crm_activities WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// segments
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct SavedSegment {
    pub id: String,
    pub name: String,
    pub segment: Segment,
}

pub async fn segments(pool: &Db) -> Vec<SavedSegment> {
    sqlx::query_as::<_, (String, String, crate::types::Text)>(
        "SELECT id, name, COALESCE(rules, '') FROM crm_segments ORDER BY LOWER(name)",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|(id, name, r)| SavedSegment { id, name, segment: Segment::from_json(&r.0) })
    .collect()
}

pub async fn find_segment(pool: &Db, id: &str) -> Option<SavedSegment> {
    sqlx::query_as::<_, (String, String, crate::types::Text)>(
        "SELECT id, name, COALESCE(rules, '') FROM crm_segments WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .map(|(id, name, r)| SavedSegment { id, name, segment: Segment::from_json(&r.0) })
}

pub async fn save_segment(pool: &Db, id: Option<&str>, name: &str, seg: &Segment) -> Result<String> {
    let name = vuuut_core::directory::clean(name, 120);
    if name.is_empty() {
        return Err(vuuut_core::VuuutError::BadRequest("Give the segment a name.".into()));
    }
    let rules_json = serde_json::to_string(&seg.clone().normalize()).unwrap_or_default();
    let n = now();
    match id {
        Some(id) => {
            sqlx::query("UPDATE crm_segments SET name = ?, rules = ?, updated_at = ? WHERE id = ?")
                .bind(&name)
                .bind(&rules_json)
                .bind(&n)
                .bind(id)
                .execute(pool)
                .await
                .map_err(dberr)?;
            Ok(id.to_string())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO crm_segments (id, name, rules, created_at, updated_at) VALUES (?, ?, ?, ?, ?)")
                .bind(&id)
                .bind(&name)
                .bind(&rules_json)
                .bind(&n)
                .bind(&n)
                .execute(pool)
                .await
                .map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn delete_segment(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM crm_segments WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// journeys
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct Journey {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: String,
    pub trigger: Trigger,
    pub steps: Vec<Step>,
    pub created_at: String,
    pub updated_at: String,
}

// `trigger_def` and `steps` are MEDIUMTEXT: MySQL hands them back as blobs.
type JourneyRow = (String, String, String, String, Text, Text, String, String);

fn to_journey((id, name, description, status, t, s, created_at, updated_at): JourneyRow) -> Journey {
    Journey {
        id,
        name,
        description,
        status,
        trigger: rules::trigger_from_json(&t.0),
        steps: rules::steps_from_json(&s.0),
        created_at,
        updated_at,
    }
}

const JOURNEY_COLS: &str =
    "id, name, description, status, COALESCE(trigger_def, ''), COALESCE(steps, ''), created_at, updated_at";

pub async fn journeys(pool: &Db) -> Vec<Journey> {
    sqlx::query_as::<_, JourneyRow>(&format!("SELECT {JOURNEY_COLS} FROM crm_journeys ORDER BY CASE status WHEN 'active' THEN 0 WHEN 'paused' THEN 1 ELSE 2 END, LOWER(name)"))
        .fetch_all(pool).await.unwrap_or_default().into_iter().map(to_journey).collect()
}

pub async fn active_journeys(pool: &Db) -> Vec<Journey> {
    sqlx::query_as::<_, JourneyRow>(&format!("SELECT {JOURNEY_COLS} FROM crm_journeys WHERE status = 'active'"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(to_journey)
        .collect()
}

pub async fn find_journey(pool: &Db, id: &str) -> Option<Journey> {
    sqlx::query_as::<_, JourneyRow>(&format!("SELECT {JOURNEY_COLS} FROM crm_journeys WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .map(to_journey)
}

pub async fn save_journey(
    pool: &Db,
    id: Option<&str>,
    name: &str,
    description: &str,
    trigger: &Trigger,
    steps: &[Step],
) -> Result<String> {
    let name = vuuut_core::directory::clean(name, 120);
    if name.is_empty() {
        return Err(vuuut_core::VuuutError::BadRequest("Give the journey a name.".into()));
    }
    let t = serde_json::to_string(&trigger.clone().normalize()).unwrap_or_default();
    let s = serde_json::to_string(
        &steps.iter().cloned().filter_map(Step::normalize).take(rules::MAX_STEPS).collect::<Vec<_>>(),
    )
    .unwrap_or_default();
    let n = now();
    match id {
        Some(id) => {
            sqlx::query("UPDATE crm_journeys SET name = ?, description = ?, trigger_def = ?, steps = ?, updated_at = ? WHERE id = ?")
                .bind(&name).bind(vuuut_core::directory::clean(description, 300)).bind(&t).bind(&s).bind(&n).bind(id).execute(pool).await.map_err(dberr)?;
            Ok(id.to_string())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO crm_journeys (id, name, description, status, trigger_def, steps, created_at, updated_at) VALUES (?, ?, ?, 'draft', ?, ?, ?, ?)")
                .bind(&id).bind(&name).bind(vuuut_core::directory::clean(description, 300)).bind(&t).bind(&s).bind(&n).bind(&n).execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn set_journey_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    let status = match status {
        "active" => "active",
        "paused" => "paused",
        _ => "draft",
    };
    sqlx::query("UPDATE crm_journeys SET status = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn delete_journey(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM crm_journey_runs WHERE journey_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM crm_journeys WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Run {
    pub id: String,
    pub journey_id: String,
    pub contact_id: String,
    pub step: i64,
    pub status: String,
    pub wake_at: String,
    pub last_error: String,
    pub attempts: i64,
    pub created_at: String,
    pub updated_at: String,
}

const RUN_COLS: &str =
    "id, journey_id, contact_id, step, status, wake_at, last_error, attempts, created_at, updated_at";

/// Put a contact into a journey. False if they have been through it already.
pub async fn enroll(pool: &Db, journey_id: &str, contact_id: &str) -> bool {
    let n = now();
    sqlx::query("INSERT INTO crm_journey_runs (id, journey_id, contact_id, step, status, wake_at, created_at, updated_at) VALUES (?, ?, ?, 0, 'waiting', ?, ?, ?)")
        .bind(ids::new_id()).bind(journey_id).bind(contact_id).bind(&n).bind(&n).bind(&n)
        .execute(pool).await.is_ok()
}

pub async fn due_runs(pool: &Db, limit: i64) -> Vec<Run> {
    sqlx::query_as::<_, Run>(&format!(
        "SELECT {RUN_COLS} FROM crm_journey_runs WHERE status = 'waiting' AND wake_at <= ? ORDER BY wake_at LIMIT ?"
    ))
    .bind(now())
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Move a run on. Reaching a new step clears the retry count.
pub async fn update_run(pool: &Db, id: &str, step: i64, status: &str, wake_at: &str, error: &str) {
    let _ = sqlx::query("UPDATE crm_journey_runs SET step = ?, status = ?, wake_at = ?, last_error = ?, attempts = 0, updated_at = ? WHERE id = ?")
        .bind(step).bind(status).bind(wake_at).bind(vuuut_core::directory::clean(error, 500)).bind(now()).bind(id).execute(pool).await;
}

/// A step failed for a reason that may pass (a mail outage): try it again later.
pub async fn retry_run(pool: &Db, id: &str, step: i64, wake_at: &str, error: &str) {
    let _ = sqlx::query("UPDATE crm_journey_runs SET step = ?, status = 'waiting', wake_at = ?, last_error = ?, attempts = attempts + 1, updated_at = ? WHERE id = ?")
        .bind(step).bind(wake_at).bind(vuuut_core::directory::clean(error, 500)).bind(now()).bind(id).execute(pool).await;
}

pub async fn runs_for_contact(pool: &Db, contact_id: &str) -> Vec<(Run, String)> {
    sqlx::query_as::<_, (String, String, String, i64, String, String, String, i64, String, String, String)>(
        "SELECT r.id, r.journey_id, r.contact_id, r.step, r.status, r.wake_at, r.last_error, r.attempts, r.created_at, r.updated_at, COALESCE(j.name, '') FROM crm_journey_runs r LEFT JOIN crm_journeys j ON j.id = r.journey_id WHERE r.contact_id = ? ORDER BY r.created_at DESC",
    )
    .bind(contact_id).fetch_all(pool).await.unwrap_or_default().into_iter()
    .map(|(id, journey_id, contact_id, step, status, wake_at, last_error, attempts, created_at, updated_at, name)| (Run { id, journey_id, contact_id, step, status, wake_at, last_error, attempts, created_at, updated_at }, name))
    .collect()
}

pub async fn runs_for_journey(pool: &Db, journey_id: &str, limit: i64) -> Vec<(Run, String)> {
    sqlx::query_as::<_, (String, String, String, i64, String, String, String, i64, String, String, String)>(
        "SELECT r.id, r.journey_id, r.contact_id, r.step, r.status, r.wake_at, r.last_error, r.attempts, r.created_at, r.updated_at, COALESCE(CASE WHEN c.name = '' THEN c.email ELSE c.name END, '') FROM crm_journey_runs r LEFT JOIN crm_contacts c ON c.id = r.contact_id WHERE r.journey_id = ? ORDER BY r.updated_at DESC LIMIT ?",
    )
    .bind(journey_id).bind(limit).fetch_all(pool).await.unwrap_or_default().into_iter()
    .map(|(id, journey_id, contact_id, step, status, wake_at, last_error, attempts, created_at, updated_at, name)| (Run { id, journey_id, contact_id, step, status, wake_at, last_error, attempts, created_at, updated_at }, name))
    .collect()
}

/// journey id → (waiting, done, exited, failed)
pub async fn run_counts(pool: &Db) -> HashMap<String, (i64, i64, i64, i64)> {
    let rows: Vec<(String, String, i64)> =
        sqlx::query_as("SELECT journey_id, status, COUNT(*) FROM crm_journey_runs GROUP BY journey_id, status")
            .fetch_all(pool)
            .await
            .unwrap_or_default();
    let mut out: HashMap<String, (i64, i64, i64, i64)> = HashMap::new();
    for (j, s, n) in rows {
        let e = out.entry(j).or_default();
        match s.as_str() {
            "waiting" => e.0 += n,
            "done" => e.1 += n,
            "exited" => e.2 += n,
            _ => e.3 += n,
        }
    }
    out
}

/// How many runs are sitting at each step of a journey.
pub async fn step_counts(pool: &Db, journey_id: &str) -> HashMap<i64, i64> {
    sqlx::query_as::<_, (i64, i64)>(
        "SELECT step, COUNT(*) FROM crm_journey_runs WHERE journey_id = ? AND status = 'waiting' GROUP BY step",
    )
    .bind(journey_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .collect()
}

pub async fn emails_sent_since(pool: &Db, since: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM crm_events WHERE kind = 'email_sent' AND occurred_at >= ?")
        .bind(since)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

/// Staff who can own contacts: id, name.
pub async fn staff(pool: &Db) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, String)>(
        "SELECT id, name FROM users WHERE status <> 'inactive' AND status <> 'locked' ORDER BY LOWER(name)",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn staff_email(pool: &Db, id: &str) -> Option<(String, String)> {
    sqlx::query_as::<_, (String, String)>("SELECT name, email FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn is_suppressed(pool: &Db, email: &str, member_id: Option<&str>) -> bool {
    let suppressed: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM email_suppressions WHERE email = ?")
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    if suppressed > 0 {
        return true;
    }
    if let Some(m) = member_id {
        let disabled: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM members WHERE id = ? AND email_disabled <> 0")
            .bind(m)
            .fetch_one(pool)
            .await
            .unwrap_or(0);
        return disabled > 0;
    }
    false
}

/// Wipe everything the CRM owns (the site's "delete all content").
pub const TABLES: &[&str] = &[
    "crm_journey_runs",
    "crm_journeys",
    "crm_segments",
    "crm_events",
    "crm_activities",
    "crm_deals",
    "crm_contacts",
    "crm_companies",
];
