//! Event Management: calendars, venues, events, ticket types and
//! registrations.
//!
//! Every value is bound. Long columns are MEDIUMTEXT on MySQL and are read
//! through [`crate::types::Text`] (`#[sqlx(try_from)]`) after a COALESCE, so
//! they arrive as strings on both engines. Writes that change what the public
//! events pages show call `content::touch()` so the page cache empties —
//! including every registration, because "places left" is on the page.
//! Times are stored as UTC in the database's usual `YYYY-MM-DD HH:MM:SS`.
//!
//! Repeating events are one row; their sessions are expanded in Rust by
//! `vuuut_core::events::occurrences`, and a registration names the session
//! it is for by its UTC start (`occurrence`).

use super::dberr;
use crate::types::Text;
use crate::Db;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use vuuut_core::events::{self as rules, EventInput, Settings};
use vuuut_core::{dates, ids, Result};

fn touch() {
    crate::content::touch();
}

pub fn db_time(d: DateTime<Utc>) -> String {
    dates::to_db_string(&d)
}

pub fn parse_time(s: &str) -> Option<DateTime<Utc>> {
    dates::from_db_string(s)
}

fn link(s: &Settings, internal: &str) -> String {
    vuuut_core::url::base(&s.paths.public_path(internal))
}

async fn unique_slug(pool: &Db, table: &str, wanted: &str, fallback: &str, except: &str) -> String {
    let base = match wanted {
        "" => vuuut_core::directory::slugify(fallback),
        w if rules::RESERVED_SLUGS.contains(&w) => format!("{w}-{}", vuuut_core::directory::slugify(fallback)),
        w => w.to_string(),
    };
    let base = if base.is_empty() { "event".to_string() } else { base };
    let mut candidate = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {table} WHERE slug = ? AND id <> ?"))
            .bind(&candidate)
            .bind(except)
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

// ---------------------------------------------------------------------------
// calendars
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Calendar {
    pub id: String,
    pub name: String,
    pub slug: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub tint: String,
    pub public: i64,
    pub sort_order: i64,
}

const CAL_COLS: &str = "id, name, slug, description, tint, public, sort_order";

/// The calendars events are filed in. Since 0084 these are the rows of
/// Tools → Calendars & Schedules (`calendars`) that hold at least one event —
/// the Events app has no calendars of its own. [`all_calendars`] is every
/// calendar, for choosing one.
pub async fn calendars(pool: &Db) -> Vec<Calendar> {
    sqlx::query_as::<_, Calendar>(&format!(
        "SELECT {CAL_COLS} FROM calendars WHERE id IN (SELECT calendar_id FROM events WHERE calendar_id IS NOT NULL) ORDER BY sort_order, name"
    ))
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Every calendar in Calendars & Schedules, whether or not it holds events.
pub async fn all_calendars(pool: &Db) -> Vec<Calendar> {
    sqlx::query_as::<_, Calendar>(&format!("SELECT {CAL_COLS} FROM calendars ORDER BY sort_order, name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_calendar(pool: &Db, id: &str) -> Option<Calendar> {
    sqlx::query_as::<_, Calendar>(&format!("SELECT {CAL_COLS} FROM calendars WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn calendar_by_slug(pool: &Db, slug: &str) -> Option<Calendar> {
    sqlx::query_as::<_, Calendar>(&format!("SELECT {CAL_COLS} FROM calendars WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_calendar(
    pool: &Db,
    id: Option<&str>,
    name: &str,
    slug: &str,
    description: &str,
    tint: &str,
    public: bool,
    sort: i64,
) -> Result<String> {
    touch();
    let now = dates::now_db();
    let id = match id {
        Some(id) => id.to_string(),
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO calendars (id, name, slug, created_at, updated_at) VALUES (?,?,?,?,?)")
                .bind(&id)
                .bind(name)
                .bind(ids::new_id())
                .bind(&now)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(dberr)?;
            id
        }
    };
    let slug = unique_slug(pool, "calendars", slug, name, &id).await;
    sqlx::query("UPDATE calendars SET name = ?, slug = ?, description = ?, tint = ?, public = ?, sort_order = ?, updated_at = ? WHERE id = ?")
        .bind(name).bind(&slug).bind(description).bind(tint).bind(i64::from(public)).bind(sort).bind(&now).bind(&id)
        .execute(pool).await.map_err(dberr)?;
    Ok(id)
}

pub async fn delete_calendar(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE events SET calendar_id = NULL WHERE calendar_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM calendars WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// venues
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Venue {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub address: String,
    pub city: String,
    pub country: String,
    pub map_url: String,
    pub website: String,
    pub capacity: i64,
    #[sqlx(try_from = "Text")]
    pub notes: String,
    /// Where to pin it on a map (0079); empty when not placed.
    pub latitude: String,
    pub longitude: String,
}

impl Venue {
    pub fn coords(&self) -> Option<(f64, f64)> {
        vuuut_core::maps::coords(&self.latitude, &self.longitude)
    }
    /// "Hall 2, 14 Willow Lane, Bath, UK".
    pub fn full_address(&self) -> String {
        [self.address.as_str(), self.city.as_str(), self.country.as_str()]
            .iter()
            .filter(|x| !x.trim().is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(", ")
    }
    pub fn map(&self) -> String {
        if !self.map_url.is_empty() {
            self.map_url.clone()
        } else {
            vuuut_core::maps::search_url(&self.full_address())
        }
    }
}

const VENUE_COLS: &str = "id, name, slug, address, city, country, map_url, website, capacity, COALESCE(notes, '') AS notes, latitude, longitude";

pub async fn venues(pool: &Db) -> Vec<Venue> {
    sqlx::query_as::<_, Venue>(&format!("SELECT {VENUE_COLS} FROM event_venues ORDER BY name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_venue(pool: &Db, id: &str) -> Option<Venue> {
    sqlx::query_as::<_, Venue>(&format!("SELECT {VENUE_COLS} FROM event_venues WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn venue_by_slug(pool: &Db, slug: &str) -> Option<Venue> {
    sqlx::query_as::<_, Venue>(&format!("SELECT {VENUE_COLS} FROM event_venues WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// The venue fields, already cleaned by the caller.
#[derive(Debug, Clone, Default)]
pub struct VenueInput {
    pub name: String,
    pub slug: String,
    pub address: String,
    pub city: String,
    pub country: String,
    pub map_url: String,
    pub website: String,
    pub capacity: i64,
    pub notes: String,
    pub latitude: String,
    pub longitude: String,
}

pub async fn save_venue(pool: &Db, id: Option<&str>, v: &VenueInput) -> Result<String> {
    touch();
    let now = dates::now_db();
    let id = match id {
        Some(id) => id.to_string(),
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO event_venues (id, name, slug, created_at, updated_at) VALUES (?,?,?,?,?)")
                .bind(&id)
                .bind(&v.name)
                .bind(ids::new_id())
                .bind(&now)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(dberr)?;
            id
        }
    };
    let slug = unique_slug(pool, "event_venues", &v.slug, &v.name, &id).await;
    sqlx::query("UPDATE event_venues SET name = ?, slug = ?, address = ?, city = ?, country = ?, map_url = ?, website = ?, capacity = ?, notes = ?, latitude = ?, longitude = ?, updated_at = ? WHERE id = ?")
        .bind(&v.name).bind(&slug).bind(&v.address).bind(&v.city).bind(&v.country).bind(&v.map_url).bind(&v.website).bind(v.capacity).bind(&v.notes).bind(&v.latitude).bind(&v.longitude).bind(&now).bind(&id)
        .execute(pool).await.map_err(dberr)?;
    Ok(id)
}

pub async fn delete_venue(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE events SET venue_id = NULL WHERE venue_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM event_venues WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// events
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Event {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub calendar_id: Option<String>,
    pub venue_id: Option<String>,
    pub summary: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    #[sqlx(try_from = "Text")]
    pub description_lexical: String,
    #[sqlx(try_from = "Text")]
    pub description_html: String,
    pub image: String,
    pub starts_at: String,
    pub ends_at: String,
    pub all_day: i64,
    pub timezone: String,
    #[sqlx(try_from = "Text")]
    pub recurrence: String,
    #[sqlx(try_from = "Text")]
    pub exdates: String,
    pub mode: String,
    pub location: String,
    pub online_url: String,
    pub registration: String,
    pub external_url: String,
    pub capacity: i64,
    pub waitlist: i64,
    pub approval: i64,
    pub max_per_order: i64,
    pub reg_opens_at: Option<String>,
    pub reg_closes_at: Option<String>,
    #[sqlx(try_from = "Text")]
    pub questions: String,
    pub organizer_name: String,
    pub organizer_email: String,
    pub status: String,
    pub visibility: String,
    pub featured: i64,
    pub cancel_reason: String,
    pub seo_title: String,
    pub seo_description: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Event {
    pub fn start(&self) -> DateTime<Utc> {
        parse_time(&self.starts_at).unwrap_or_else(Utc::now)
    }
    pub fn end(&self) -> DateTime<Utc> {
        parse_time(&self.ends_at).unwrap_or_else(|| self.start())
    }
    pub fn length(&self) -> Duration {
        (self.end() - self.start()).max(Duration::zero())
    }
    pub fn tz(&self, fallback: rules::Tz) -> rules::Tz {
        rules::event_tz(&self.timezone, fallback)
    }
    pub fn recurrence(&self) -> Option<rules::Recurrence> {
        rules::Recurrence::from_json(&self.recurrence)
    }
    pub fn exdates(&self) -> Vec<NaiveDate> {
        rules::exdates_from_json(&self.exdates)
    }
    pub fn status(&self) -> rules::Status {
        rules::Status::from_key(&self.status)
    }
    pub fn registration(&self) -> rules::Registration {
        rules::Registration::from_key(&self.registration)
    }
    pub fn mode(&self) -> rules::Mode {
        rules::Mode::from_key(&self.mode)
    }
    pub fn questions(&self) -> Vec<rules::Question> {
        rules::questions_from_json(&self.questions)
    }
    pub fn opens(&self) -> Option<DateTime<Utc>> {
        self.reg_opens_at.as_deref().and_then(parse_time)
    }
    pub fn closes(&self) -> Option<DateTime<Utc>> {
        self.reg_closes_at.as_deref().and_then(parse_time)
    }
    pub fn is_series(&self) -> bool {
        self.recurrence().is_some()
    }
    pub fn description_markup(&self) -> String {
        if self.description_html.trim().is_empty() {
            vuuut_core::directory::paragraphs(&self.description)
        } else {
            self.description_html.clone()
        }
    }
    /// Sessions overlapping `[from, to)`.
    pub fn sessions(&self, fallback: rules::Tz, from: DateTime<Utc>, to: DateTime<Utc>) -> Vec<rules::Occurrence> {
        rules::occurrences(
            self.start(),
            self.end(),
            self.tz(fallback),
            self.recurrence().as_ref(),
            &self.exdates(),
            from,
            to,
        )
    }
    /// The next session that has not ended, if any.
    pub fn next_session(&self, fallback: rules::Tz, now: DateTime<Utc>) -> Option<rules::Occurrence> {
        self.sessions(fallback, now, now + Duration::days(rules::HORIZON_DAYS)).into_iter().next()
    }
    pub fn session_at(&self, fallback: rules::Tz, at: DateTime<Utc>) -> Option<rules::Occurrence> {
        rules::occurrence_at(
            self.start(),
            self.end(),
            self.tz(fallback),
            self.recurrence().as_ref(),
            &self.exdates(),
            at,
        )
    }
    /// Listed on the public pages (and in feeds). Members-only events are
    /// listed for everyone; only signing up needs a member.
    pub fn is_listed(&self) -> bool {
        matches!(self.status.as_str(), "published" | "cancelled" | "postponed") && self.visibility != "unlisted"
    }
    /// Reachable by its own address.
    pub fn is_viewable(&self) -> bool {
        self.status != "draft"
    }
}

const EVENT_COLS: &str = "id, slug, title, calendar_id, venue_id, summary, COALESCE(description, '') AS description, \
COALESCE(description_lexical, '') AS description_lexical, COALESCE(description_html, '') AS description_html, image, starts_at, ends_at, all_day, timezone, \
COALESCE(recurrence, '') AS recurrence, COALESCE(exdates, '') AS exdates, mode, location, online_url, registration, external_url, capacity, waitlist, approval, \
max_per_order, reg_opens_at, reg_closes_at, COALESCE(questions, '') AS questions, organizer_name, organizer_email, status, visibility, featured, cancel_reason, \
seo_title, seo_description, created_at, updated_at";

/// Every event; `viewable_only` drops drafts. Sorted by first start.
pub async fn events(pool: &Db, viewable_only: bool) -> Vec<Event> {
    let filter = if viewable_only { " WHERE status <> 'draft'" } else { "" };
    sqlx::query_as::<_, Event>(&format!("SELECT {EVENT_COLS} FROM events{filter} ORDER BY starts_at, title"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_event(pool: &Db, id: &str) -> Option<Event> {
    sqlx::query_as::<_, Event>(&format!("SELECT {EVENT_COLS} FROM events WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn event_by_slug(pool: &Db, slug: &str) -> Option<Event> {
    sqlx::query_as::<_, Event>(&format!("SELECT {EVENT_COLS} FROM events WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

fn opt_time(d: Option<DateTime<Utc>>) -> Option<String> {
    d.map(db_time)
}

/// Just the title, summary and "When" of an event — what Calendars &
/// Schedules edits in place. Everything else (tickets, venue, description,
/// questions) is left as the Events editor saved it.
pub async fn set_schedule(pool: &Db, id: &str, i: &EventInput) -> Result<()> {
    touch();
    let recurrence = i.recurrence.as_ref().map(|r| r.to_json()).unwrap_or_default();
    sqlx::query("UPDATE events SET title = ?, summary = ?, starts_at = ?, ends_at = ?, all_day = ?, timezone = ?, recurrence = ?, exdates = ?, updated_at = ? WHERE id = ?")
        .bind(&i.title).bind(&i.summary).bind(db_time(i.starts_at)).bind(db_time(i.ends_at)).bind(i64::from(i.all_day)).bind(&i.timezone).bind(recurrence)
        .bind(rules::exdates_to_json(&i.exdates)).bind(dates::now_db()).bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Take an event out of its calendar (it stays in Events).
pub async fn unfile(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE events SET calendar_id = NULL, updated_at = ? WHERE id = ?")
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn save_event(pool: &Db, id: Option<&str>, i: &EventInput) -> Result<String> {
    touch();
    let now = dates::now_db();
    let id = match id {
        Some(id) => id.to_string(),
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO events (id, slug, title, starts_at, ends_at, created_at, updated_at) VALUES (?,?,?,?,?,?,?)")
                .bind(&id).bind(ids::new_id()).bind(&i.title).bind(db_time(i.starts_at)).bind(db_time(i.ends_at)).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            id
        }
    };
    let slug = unique_slug(pool, "events", &i.slug, &i.title, &id).await;
    let questions =
        if i.questions.is_empty() { String::new() } else { serde_json::to_string(&i.questions).unwrap_or_default() };
    let recurrence = i.recurrence.as_ref().map(|r| r.to_json()).unwrap_or_default();
    sqlx::query(
        "UPDATE events SET slug = ?, title = ?, calendar_id = ?, venue_id = ?, summary = ?, description = ?, description_lexical = ?, description_html = ?, image = ?, \
         starts_at = ?, ends_at = ?, all_day = ?, timezone = ?, recurrence = ?, exdates = ?, mode = ?, location = ?, online_url = ?, registration = ?, external_url = ?, \
         capacity = ?, waitlist = ?, approval = ?, max_per_order = ?, reg_opens_at = ?, reg_closes_at = ?, questions = ?, organizer_name = ?, organizer_email = ?, \
         status = ?, visibility = ?, featured = ?, seo_title = ?, seo_description = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&slug).bind(&i.title).bind(i.calendar_id.clone()).bind(i.venue_id.clone()).bind(&i.summary).bind(&i.description).bind(&i.description_lexical)
    .bind(&i.description_html).bind(&i.image).bind(db_time(i.starts_at)).bind(db_time(i.ends_at)).bind(i64::from(i.all_day)).bind(&i.timezone).bind(recurrence)
    .bind(rules::exdates_to_json(&i.exdates)).bind(&i.mode).bind(&i.location).bind(&i.online_url).bind(&i.registration).bind(&i.external_url).bind(i.capacity)
    .bind(i64::from(i.waitlist)).bind(i64::from(i.approval)).bind(i.max_per_order).bind(opt_time(i.reg_opens_at)).bind(opt_time(i.reg_closes_at)).bind(questions)
    .bind(&i.organizer_name).bind(&i.organizer_email).bind(&i.status).bind(&i.visibility).bind(i64::from(i.featured)).bind(&i.seo_title).bind(&i.seo_description)
    .bind(&now).bind(&id)
    .execute(pool)
    .await
    .map_err(dberr)?;
    // Ticket types: rows that came back with their id are updated, new rows
    // inserted, and the rest removed. Registrations keep their own copy of
    // what they bought (`ticket_lines`), so removing a type loses nothing sold.
    if i.registration == "tickets" {
        let existing = tickets(pool, &id).await;
        let mut kept: Vec<String> = Vec::new();
        for (n, t) in i.tickets.iter().enumerate() {
            if existing.iter().any(|e| e.id == t.id) {
                sqlx::query("UPDATE event_tickets SET name = ?, description = ?, price_cents = ?, quantity = ?, sales_start = ?, sales_end = ?, sort_order = ?, updated_at = ? WHERE id = ? AND event_id = ?")
                    .bind(&t.name).bind(&t.description).bind(t.price_cents).bind(t.quantity).bind(opt_time(t.sales_start)).bind(opt_time(t.sales_end)).bind(n as i64).bind(&now).bind(&t.id).bind(&id)
                    .execute(pool).await.map_err(dberr)?;
                kept.push(t.id.clone());
            } else {
                let tid = ids::new_id();
                sqlx::query("INSERT INTO event_tickets (id, event_id, name, description, price_cents, quantity, sales_start, sales_end, sort_order, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?)")
                    .bind(&tid).bind(&id).bind(&t.name).bind(&t.description).bind(t.price_cents).bind(t.quantity).bind(opt_time(t.sales_start)).bind(opt_time(t.sales_end)).bind(n as i64).bind(&now).bind(&now)
                    .execute(pool).await.map_err(dberr)?;
                kept.push(tid);
            }
        }
        for e in existing.iter().filter(|e| !kept.contains(&e.id)) {
            sqlx::query("DELETE FROM event_tickets WHERE id = ?").bind(&e.id).execute(pool).await.map_err(dberr)?;
        }
    }
    Ok(id)
}

/// The event's times moved by `delta`: move every registration with it, so
/// nobody is left signed up to a session that no longer exists.
pub async fn shift_registrations(pool: &Db, event_id: &str, delta: Duration) -> Result<u64> {
    if delta.is_zero() {
        return Ok(0);
    }
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT id, occurrence FROM event_registrations WHERE event_id = ?")
            .bind(event_id)
            .fetch_all(pool)
            .await
            .map_err(dberr)?;
    let mut n = 0;
    for (id, occ) in rows {
        if let Some(t) = parse_time(&occ) {
            sqlx::query("UPDATE event_registrations SET occurrence = ?, reminded_at = NULL WHERE id = ?")
                .bind(db_time(t + delta))
                .bind(&id)
                .execute(pool)
                .await
                .map_err(dberr)?;
            n += 1;
        }
    }
    touch();
    Ok(n)
}

pub async fn set_event_status(pool: &Db, id: &str, status: &str, reason: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE events SET status = ?, cancel_reason = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(reason)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Add a date to a series' exceptions (cancelling that one session).
pub async fn skip_session(pool: &Db, id: &str, date: NaiveDate) -> Result<()> {
    let Some(e) = find_event(pool, id).await else { return Ok(()) };
    let mut ex = e.exdates();
    if !ex.contains(&date) {
        ex.push(date);
        ex.sort_unstable();
    }
    touch();
    sqlx::query("UPDATE events SET exdates = ?, updated_at = ? WHERE id = ?")
        .bind(rules::exdates_to_json(&ex))
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// A draft copy with its ticket types, and no registrations.
pub async fn duplicate_event(pool: &Db, id: &str) -> Result<Option<String>> {
    let Some(e) = find_event(pool, id).await else { return Ok(None) };
    touch();
    let new_id = ids::new_id();
    let now = dates::now_db();
    let slug = unique_slug(pool, "events", &format!("{}-copy", e.slug), &e.title, &new_id).await;
    sqlx::query(&format!(
        "INSERT INTO events (id, slug, title, calendar_id, venue_id, summary, description, description_lexical, description_html, image, starts_at, ends_at, all_day, \
         timezone, recurrence, exdates, mode, location, online_url, registration, external_url, capacity, waitlist, approval, max_per_order, reg_opens_at, reg_closes_at, \
         questions, organizer_name, organizer_email, status, visibility, featured, cancel_reason, seo_title, seo_description, created_at, updated_at) \
         SELECT ?, ?, title, calendar_id, venue_id, summary, description, description_lexical, description_html, image, starts_at, ends_at, all_day, timezone, recurrence, \
         exdates, mode, location, online_url, registration, external_url, capacity, waitlist, approval, max_per_order, reg_opens_at, reg_closes_at, questions, \
         organizer_name, organizer_email, 'draft', visibility, 0, '', seo_title, seo_description, ?, ? FROM events WHERE id = ?"
    ))
    .bind(&new_id).bind(&slug).bind(&now).bind(&now).bind(id)
    .execute(pool).await.map_err(dberr)?;
    sqlx::query("UPDATE events SET title = ? WHERE id = ?")
        .bind(format!("{} (copy)", e.title).chars().take(200).collect::<String>())
        .bind(&new_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    for t in tickets(pool, id).await {
        sqlx::query("INSERT INTO event_tickets (id, event_id, name, description, price_cents, quantity, sales_start, sales_end, sort_order, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?)")
            .bind(ids::new_id()).bind(&new_id).bind(&t.name).bind(&t.description).bind(t.price_cents).bind(t.quantity).bind(&t.sales_start).bind(&t.sales_end).bind(t.sort_order).bind(&now).bind(&now)
            .execute(pool).await.map_err(dberr)?;
    }
    Ok(Some(new_id))
}

pub async fn delete_event(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("DELETE FROM event_registrations WHERE event_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM event_tickets WHERE event_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM events WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// tickets
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Ticket {
    pub id: String,
    pub event_id: String,
    pub name: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub price_cents: i64,
    pub quantity: i64,
    pub sales_start: Option<String>,
    pub sales_end: Option<String>,
    pub sort_order: i64,
}

impl Ticket {
    pub fn on_sale(&self, now: DateTime<Utc>) -> bool {
        rules::on_sale(
            self.sales_start.as_deref().and_then(parse_time),
            self.sales_end.as_deref().and_then(parse_time),
            now,
        )
    }
}

const TICKET_COLS: &str = "id, event_id, name, description, price_cents, quantity, sales_start, sales_end, sort_order";

pub async fn tickets(pool: &Db, event_id: &str) -> Vec<Ticket> {
    sqlx::query_as::<_, Ticket>(&format!(
        "SELECT {TICKET_COLS} FROM event_tickets WHERE event_id = ? ORDER BY sort_order, price_cents"
    ))
    .bind(event_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn all_tickets(pool: &Db) -> Vec<Ticket> {
    sqlx::query_as::<_, Ticket>(&format!("SELECT {TICKET_COLS} FROM event_tickets ORDER BY event_id, sort_order"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// registrations
// ---------------------------------------------------------------------------

/// One line of what a registration took.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Line {
    #[serde(default)]
    pub ticket_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub quantity: i64,
    #[serde(default)]
    pub price_cents: i64,
}

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Registration {
    pub id: String,
    pub r#ref: String,
    pub token: String,
    pub event_id: String,
    pub occurrence: String,
    pub ticket_id: Option<String>,
    pub quantity: i64,
    #[sqlx(try_from = "Text")]
    pub ticket_lines: String,
    pub status: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    #[sqlx(try_from = "Text")]
    pub answers: String,
    pub price_cents: i64,
    pub payment_status: String,
    pub payment_ref: String,
    pub member_id: Option<String>,
    #[sqlx(try_from = "Text")]
    pub source: String,
    pub checked_in: i64,
    pub checked_in_at: Option<String>,
    #[sqlx(try_from = "Text")]
    pub internal_note: String,
    pub reminded_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Registration {
    pub fn at(&self) -> DateTime<Utc> {
        parse_time(&self.occurrence).unwrap_or_else(Utc::now)
    }
    pub fn status(&self) -> rules::RegStatus {
        rules::RegStatus::from_key(&self.status)
    }
    pub fn lines(&self) -> Vec<Line> {
        let v: Vec<Line> = serde_json::from_str(&self.ticket_lines).unwrap_or_default();
        if v.is_empty() {
            vec![Line {
                ticket_id: self.ticket_id.clone().unwrap_or_default(),
                name: String::new(),
                quantity: self.quantity,
                price_cents: self.price_cents,
            }]
        } else {
            v
        }
    }
    /// "2 × Early bird, 1 × Student" — or "2 places" for an RSVP.
    pub fn what(&self) -> String {
        let named: Vec<String> = self
            .lines()
            .iter()
            .filter(|l| !l.name.is_empty())
            .map(|l| format!("{} × {}", l.quantity, l.name))
            .collect();
        if named.is_empty() {
            format!("{} place{}", self.quantity, if self.quantity == 1 { "" } else { "s" })
        } else {
            named.join(", ")
        }
    }
    pub fn answers(&self) -> Vec<(String, String)> {
        let v: Vec<Value> = serde_json::from_str(&self.answers).unwrap_or_default();
        v.iter().filter_map(|a| Some((a["label"].as_str()?.to_string(), a["value"].as_str()?.to_string()))).collect()
    }
    pub fn created(&self) -> DateTime<Utc> {
        parse_time(&self.created_at).unwrap_or_else(Utc::now)
    }
}

const REG_COLS: &str = "id, ref, token, event_id, occurrence, ticket_id, quantity, COALESCE(ticket_lines, '') AS ticket_lines, status, name, email, phone, \
COALESCE(answers, '') AS answers, price_cents, payment_status, payment_ref, member_id, source, checked_in, checked_in_at, COALESCE(internal_note, '') AS internal_note, \
reminded_at, created_at, updated_at";

pub async fn find_registration(pool: &Db, id: &str) -> Option<Registration> {
    sqlx::query_as::<_, Registration>(&format!("SELECT {REG_COLS} FROM event_registrations WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn registration_by_token(pool: &Db, token: &str) -> Option<Registration> {
    sqlx::query_as::<_, Registration>(&format!("SELECT {REG_COLS} FROM event_registrations WHERE token = ?"))
        .bind(token)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn registration_by_ref(pool: &Db, r: &str) -> Option<Registration> {
    sqlx::query_as::<_, Registration>(&format!("SELECT {REG_COLS} FROM event_registrations WHERE ref = ?"))
        .bind(r)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub struct NewRegistration<'a> {
    pub event_id: &'a str,
    pub occurrence: DateTime<Utc>,
    pub lines: &'a [Line],
    pub name: &'a str,
    pub email: &'a str,
    pub phone: &'a str,
    pub answers: &'a [(String, String)],
    pub status: &'a str,
    pub payment_status: &'a str,
    pub member_id: Option<&'a str>,
    pub source: &'a str,
}

pub async fn insert_registration(pool: &Db, n: &NewRegistration<'_>) -> Result<Registration> {
    touch();
    let id = ids::new_id();
    let now = dates::now_db();
    let answers = if n.answers.is_empty() {
        String::new()
    } else {
        Value::Array(n.answers.iter().map(|(l, v)| json!({ "label": l, "value": v })).collect()).to_string()
    };
    let quantity: i64 = n.lines.iter().map(|l| l.quantity).sum::<i64>().max(1);
    let price: i64 = n.lines.iter().map(|l| l.price_cents * l.quantity).sum();
    let ticket = n.lines.first().map(|l| l.ticket_id.clone()).filter(|t| !t.is_empty());
    let lines = if n.lines.iter().all(|l| l.name.is_empty()) {
        String::new()
    } else {
        serde_json::to_string(n.lines).unwrap_or_default()
    };
    let mut r#ref = rules::new_ref();
    for _ in 0..5 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_registrations WHERE ref = ?")
            .bind(&r#ref)
            .fetch_one(pool)
            .await
            .unwrap_or(0);
        if taken == 0 {
            break;
        }
        r#ref = rules::new_ref();
    }
    sqlx::query(
        "INSERT INTO event_registrations (id, ref, token, event_id, occurrence, ticket_id, quantity, ticket_lines, status, name, email, phone, answers, price_cents, \
         payment_status, payment_ref, member_id, source, checked_in, checked_in_at, internal_note, reminded_at, created_at, updated_at) \
         VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,'',?,?,0,NULL,'',NULL,?,?)",
    )
    .bind(&id).bind(&r#ref).bind(rules::new_token()).bind(n.event_id).bind(db_time(n.occurrence)).bind(ticket).bind(quantity).bind(lines).bind(n.status)
    .bind(n.name).bind(n.email).bind(n.phone).bind(answers).bind(price).bind(n.payment_status).bind(n.member_id).bind(n.source).bind(&now).bind(&now)
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(find_registration(pool, &id).await.unwrap_or_default())
}

pub async fn set_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE event_registrations SET status = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn set_paid(pool: &Db, id: &str, reference: &str, status: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE event_registrations SET payment_status = 'paid', payment_ref = ?, status = ?, updated_at = ? WHERE id = ?")
        .bind(reference).bind(status).bind(dates::now_db()).bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn set_payment_status(pool: &Db, id: &str, payment_status: &str) -> Result<()> {
    sqlx::query("UPDATE event_registrations SET payment_status = ?, updated_at = ? WHERE id = ?")
        .bind(payment_status)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Check `count` places in (0 = check out). Clamped to the registration's size.
pub async fn check_in(pool: &Db, id: &str, count: i64) -> Result<()> {
    let now = dates::now_db();
    sqlx::query("UPDATE event_registrations SET checked_in = CASE WHEN ? > quantity THEN quantity WHEN ? < 0 THEN 0 ELSE ? END, checked_in_at = CASE WHEN ? > 0 THEN ? ELSE NULL END, updated_at = ? WHERE id = ?")
        .bind(count).bind(count).bind(count).bind(count).bind(&now).bind(&now).bind(id)
        .execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn set_note(pool: &Db, id: &str, note: &str) -> Result<()> {
    sqlx::query("UPDATE event_registrations SET internal_note = ?, updated_at = ? WHERE id = ?")
        .bind(note)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn update_contact(pool: &Db, id: &str, name: &str, email: &str, phone: &str) -> Result<()> {
    sqlx::query("UPDATE event_registrations SET name = ?, email = ?, phone = ?, updated_at = ? WHERE id = ?")
        .bind(name)
        .bind(email)
        .bind(phone)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn delete_registration(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("DELETE FROM event_registrations WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Every registration for one event, optionally for one session, oldest first.
pub async fn for_event(pool: &Db, event_id: &str, occurrence: Option<DateTime<Utc>>) -> Vec<Registration> {
    match occurrence {
        Some(o) => sqlx::query_as::<_, Registration>(&format!(
            "SELECT {REG_COLS} FROM event_registrations WHERE event_id = ? AND occurrence = ? ORDER BY created_at, id"
        ))
        .bind(event_id)
        .bind(db_time(o))
        .fetch_all(pool)
        .await
        .unwrap_or_default(),
        None => sqlx::query_as::<_, Registration>(&format!(
            "SELECT {REG_COLS} FROM event_registrations WHERE event_id = ? ORDER BY occurrence, created_at, id"
        ))
        .bind(event_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default(),
    }
}

/// Places held for a session: in total, and per ticket type.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Taken {
    pub total: i64,
    pub by_ticket: HashMap<String, i64>,
    pub waitlisted: i64,
    pub checked_in: i64,
}

pub fn tally(regs: &[Registration]) -> Taken {
    let mut t = Taken::default();
    for r in regs {
        let st = r.status();
        if st.holds_place() {
            t.total += r.quantity;
            for l in r.lines() {
                if !l.ticket_id.is_empty() {
                    *t.by_ticket.entry(l.ticket_id).or_default() += l.quantity;
                }
            }
            t.checked_in += r.checked_in;
        } else if st == rules::RegStatus::Waitlisted {
            t.waitlisted += r.quantity;
        }
    }
    t
}

pub async fn taken(pool: &Db, event_id: &str, occurrence: DateTime<Utc>) -> Taken {
    tally(&for_event(pool, event_id, Some(occurrence)).await)
}

/// Places held per `(event, session start)`, for lists that show many events.
pub async fn taken_all(pool: &Db) -> HashMap<(String, String), i64> {
    // Added up here, not with SUM(): MySQL returns SUM of an integer as
    // DECIMAL, which the Any driver cannot decode.
    let rows: Vec<(String, String, i64)> = sqlx::query_as("SELECT event_id, occurrence, quantity FROM event_registrations WHERE status IN ('awaiting_payment', 'pending', 'confirmed')")
        .fetch_all(pool).await.unwrap_or_default();
    let mut out: HashMap<(String, String), i64> = HashMap::new();
    for (e, o, n) in rows {
        *out.entry((e, o)).or_default() += n;
    }
    out
}

#[derive(Debug, Default)]
pub struct Query<'a> {
    pub event_id: Option<&'a str>,
    pub occurrence: Option<DateTime<Utc>>,
    /// A status key, or `going` (confirmed), `active` (holds a place).
    pub status: Option<&'a str>,
    pub search: Option<&'a str>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn browse(pool: &Db, q: &Query<'_>) -> (Vec<Registration>, i64) {
    let mut wh: Vec<String> = Vec::new();
    let mut binds: Vec<String> = Vec::new();
    if let Some(e) = q.event_id {
        wh.push("event_id = ?".into());
        binds.push(e.into());
    }
    if let Some(o) = q.occurrence {
        wh.push("occurrence = ?".into());
        binds.push(db_time(o));
    }
    match q.status {
        Some("active") => wh.push("status IN ('awaiting_payment', 'pending', 'confirmed')".into()),
        Some("checked_in") => wh.push("checked_in > 0".into()),
        Some(s) if !s.is_empty() => {
            wh.push("status = ?".into());
            binds.push(s.into());
        }
        _ => {}
    }
    if let Some(s) = q.search.map(str::trim).filter(|s| !s.is_empty()) {
        wh.push("(LOWER(name) LIKE ? OR LOWER(email) LIKE ? OR ref LIKE ?)".into());
        let like = format!("%{}%", s.to_lowercase().replace('%', "").replace('_', ""));
        binds.push(like.clone());
        binds.push(like);
        binds.push(format!("%{}%", rules::normalize_ref(s).replace('%', "").replace('_', "")));
    }
    let filter = if wh.is_empty() { String::new() } else { format!(" WHERE {}", wh.join(" AND ")) };
    let count_sql = format!("SELECT COUNT(*) FROM event_registrations{filter}");
    let mut count = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &binds {
        count = count.bind(b.clone());
    }
    let total = count.fetch_one(pool).await.unwrap_or(0);
    let sql = format!("SELECT {REG_COLS} FROM event_registrations{filter} ORDER BY created_at DESC LIMIT ? OFFSET ?");
    let mut rows = sqlx::query_as::<_, Registration>(&sql);
    for b in &binds {
        rows = rows.bind(b.clone());
    }
    let rows = rows
        .bind(if q.limit > 0 { q.limit } else { 50 })
        .bind(q.offset.max(0))
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    (rows, total)
}

/// The waitlist for a session, first come first served.
pub async fn waitlist(pool: &Db, event_id: &str, occurrence: DateTime<Utc>) -> Vec<Registration> {
    for_event(pool, event_id, Some(occurrence)).await.into_iter().filter(|r| r.status == "waitlisted").collect()
}

/// Unpaid orders older than the hold are cancelled. Returns the sessions
/// that got places back, so their waitlists can move.
pub async fn expire_holds(pool: &Db) -> Vec<(String, DateTime<Utc>)> {
    let cutoff = db_time(Utc::now() - Duration::minutes(rules::PAYMENT_HOLD_MINUTES));
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT id, event_id, occurrence FROM event_registrations WHERE status = 'awaiting_payment' AND created_at < ?",
    )
    .bind(&cutoff)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut out: Vec<(String, DateTime<Utc>)> = Vec::new();
    for (id, event, occ) in rows {
        if sqlx::query("UPDATE event_registrations SET status = 'cancelled', updated_at = ? WHERE id = ? AND status = 'awaiting_payment'").bind(dates::now_db()).bind(&id).execute(pool).await.is_ok() {
            if let Some(o) = parse_time(&occ) {
                if !out.contains(&(event.clone(), o)) {
                    out.push((event, o));
                }
            }
        }
    }
    if !out.is_empty() {
        touch();
    }
    out
}

/// Confirmed registrations whose session starts within `hours` and that
/// have not been reminded.
pub async fn due_reminders(pool: &Db, hours: i64) -> Vec<Registration> {
    let now = Utc::now();
    sqlx::query_as::<_, Registration>(&format!("SELECT {REG_COLS} FROM event_registrations WHERE status = 'confirmed' AND reminded_at IS NULL AND occurrence > ? AND occurrence <= ? ORDER BY occurrence LIMIT 200"))
        .bind(db_time(now)).bind(db_time(now + Duration::hours(hours))).fetch_all(pool).await.unwrap_or_default()
}

pub async fn mark_reminded(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE event_registrations SET reminded_at = ? WHERE id = ?")
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await;
}

#[derive(Debug, Default, Clone)]
pub struct Stats {
    /// Registrations made in the last 30 days (any status but cancelled).
    pub registrations_30d: i64,
    pub places_30d: i64,
    pub revenue_30d: i64,
    pub waitlisted: i64,
    pub pending: i64,
    pub attendees: i64,
}

pub async fn stats(pool: &Db) -> Stats {
    let since = db_time(Utc::now() - Duration::days(30));
    let one = |sql: &'static str| async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(pool).await.unwrap_or(0) };
    // Summed in Rust: see `taken_all`.
    let rows: Vec<(i64, i64, String)> = sqlx::query_as("SELECT quantity, price_cents, payment_status FROM event_registrations WHERE status <> 'cancelled' AND created_at >= ?")
        .bind(&since).fetch_all(pool).await.unwrap_or_default();
    let registrations_30d = rows.len() as i64;
    let places_30d: i64 = rows.iter().map(|r| r.0).sum();
    let revenue_30d: i64 = rows.iter().filter(|r| r.2 == "paid").map(|r| r.1).sum();
    Stats {
        registrations_30d,
        places_30d,
        revenue_30d,
        waitlisted: one("SELECT COUNT(*) FROM event_registrations WHERE status = 'waitlisted'").await,
        pending: one("SELECT COUNT(*) FROM event_registrations WHERE status = 'pending'").await,
        attendees: one("SELECT COUNT(DISTINCT email) FROM event_registrations WHERE status <> 'cancelled'").await,
    }
}

/// `(YYYY-MM-DD, registrations)` since `since`.
pub async fn per_day(pool: &Db, since: &str) -> Vec<(String, i64)> {
    sqlx::query_as::<_, (String, i64)>("SELECT SUBSTR(created_at, 1, 10) AS d, COUNT(*) FROM event_registrations WHERE created_at >= ? AND status <> 'cancelled' GROUP BY SUBSTR(created_at, 1, 10)")
        .bind(since).fetch_all(pool).await.unwrap_or_default()
}

// ---------------------------------------------------------------------------
// what themes see
// ---------------------------------------------------------------------------

pub fn calendar_json(s: &Settings, c: &Calendar, count: usize) -> Value {
    json!({ "id": c.id, "name": c.name, "slug": c.slug, "description": c.description, "tint": c.tint, "count": count,
        "url": link(s, &format!("/events/calendar/{}/", c.slug)), "feed_url": link(s, &format!("/events/calendar/{}/feed.ics", c.slug)) })
}

pub fn venue_json(v: &Venue) -> Value {
    json!({ "name": v.name, "slug": v.slug, "address": v.full_address(), "street": v.address, "city": v.city, "country": v.country,
        "map_url": v.map(), "website": if v.website.is_empty() { Value::Null } else { json!(v.website) },
        // Drawn by Tools → Maps when the venue is placed: `{{{venue.map}}}`.
        "map": v.coords().map(|(lat, lng)| vuuut_core::maps::point_placeholder(lat, lng, 16, &v.name)),
        "directions_url": match v.coords() { Some((lat, lng)) => vuuut_core::maps::directions_url(lat, lng), None => vuuut_core::maps::directions_to(&v.full_address()) },
        "latitude": v.latitude, "longitude": v.longitude })
}

/// One session of an event, as themes and the public pages see it.
/// `taken` is the places held for that session.
#[allow(clippy::too_many_arguments)]
pub fn event_json(
    s: &Settings,
    site_tz: rules::Tz,
    e: &Event,
    o: &rules::Occurrence,
    cal: Option<&Calendar>,
    venue: Option<&Venue>,
    tickets: &[Ticket],
    taken: i64,
    now: DateTime<Utc>,
) -> Value {
    let tz = e.tz(site_tz);
    let local = o.start.with_timezone(&tz);
    let left = rules::places_left(e.capacity, taken);
    let url = link(s, &format!("/events/{}/", e.slug));
    let session_url = if e.is_series() { format!("{url}?at={}", o.start.timestamp()) } else { url.clone() };
    let prices: Vec<i64> = tickets.iter().map(|t| t.price_cents).collect();
    let (lo, hi) = (prices.iter().copied().min().unwrap_or(0), prices.iter().copied().max().unwrap_or(0));
    let price_label = match e.registration() {
        rules::Registration::Tickets if hi == 0 => "Free".to_string(),
        rules::Registration::Tickets if lo == hi => rules::format_price(lo, &s.currency),
        rules::Registration::Tickets => format!(
            "{} – {}",
            rules::format_price(lo.max(1), &s.currency).replace("Free", "0"),
            rules::format_price(hi, &s.currency)
        ),
        rules::Registration::Rsvp => "Free".to_string(),
        _ => String::new(),
    };
    let closed = rules::closed_reason(e.status(), e.registration(), o.start, e.opens(), e.closes(), now);
    let place = venue.map(|v| v.full_address()).filter(|a| !a.is_empty()).unwrap_or_else(|| e.location.clone());
    let mut out = json!({
        "id": e.id,
        "slug": e.slug,
        "title": e.title,
        "url": session_url,
        "event_url": url,
        "summary": e.summary,
        "excerpt": e.summary,
        "feature_image": if e.image.is_empty() { Value::Null } else { json!(e.image) },
        "start": o.start.to_rfc3339(),
        "end": o.end.to_rfc3339(),
        "timestamp": o.start.timestamp(),
        "date": local.format("%Y-%m-%d").to_string(),
        "day": local.format("%-d").to_string(),
        "month": local.format("%b").to_string(),
        "month_long": local.format("%B").to_string(),
        "year": local.format("%Y").to_string(),
        "weekday": local.format("%A").to_string(),
        "weekday_short": local.format("%a").to_string(),
        "time": if e.all_day != 0 { "All day".to_string() } else { rules::time_label(o.start, tz) },
        "end_time": if e.all_day != 0 { String::new() } else { rules::time_label(o.end, tz) },
        "when": rules::when_label(o.start, o.end, e.all_day != 0, tz),
        "all_day": e.all_day != 0,
        "timezone": tz.name(),
        "recurring": e.is_series(),
        "repeats": e.recurrence().map(|r| r.describe(e.start().with_timezone(&tz).date_naive())),
        "status": e.status,
        "cancelled": e.status == "cancelled",
        "postponed": e.status == "postponed",
        "featured": e.featured != 0,
    });
    let rest = json!({
        "mode": e.mode,
        "online": e.mode != "in_person",
        "in_person": e.mode != "online",
        "location": place,
        "venue": venue.map(venue_json),
        "calendar": cal.map(|c| json!({ "name": c.name, "slug": c.slug, "tint": c.tint, "url": link(s, &format!("/events/calendar/{}/", c.slug)) })),
        "tint": cal.map(|c| c.tint.clone()).unwrap_or_else(|| "blue".into()),
        "registration": e.registration,
        "register_url": if e.registration == "external" { json!(e.external_url) } else { json!(format!("{session_url}#register")) },
        "external": e.registration == "external",
        "price_label": price_label,
        "free": hi == 0,
        "capacity": e.capacity,
        "going": taken,
        "places_left": left,
        "sold_out": left == Some(0),
        "waitlist": e.waitlist != 0 && left == Some(0),
        "open": closed.is_none(),
        "closed_reason": closed,
        "organizer": if e.organizer_name.is_empty() { Value::Null } else { json!({ "name": e.organizer_name }) },
        "ics_url": link(s, &format!("/events/{}/event.ics", e.slug)) + &if e.is_series() { format!("?at={}", o.start.timestamp()) } else { String::new() },
        "tickets": tickets.iter().map(|t| json!({ "name": t.name, "description": t.description, "price": rules::format_price(t.price_cents, &s.currency), "price_cents": t.price_cents, "on_sale": t.on_sale(now) })).collect::<Vec<_>>(),
    });
    if let (Some(o), Value::Object(r)) = (out.as_object_mut(), rest) {
        o.extend(r);
    }
    out
}
