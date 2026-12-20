//! Calendars (Tools → Calendars): the calendars and their dated entries.
//!
//! The Institute app's academic calendar is a row here with `app = 'ims'`
//! ([`for_app`] makes it on first use). A calendar with `events` on also
//! shows the Events app's sessions; that merge happens in
//! `vuuut_front::calendars`, which owns the clock and the site's zone.
//!
//! Every write empties the page cache: calendars show on pages that were not
//! themselves edited.

use super::dberr;
use crate::types::Text;
use crate::Db;
use chrono::NaiveDate;
use vuuut_core::calendars::{self as rules, CalendarInput, Entry, EntryInput, Item, Recur};
use vuuut_core::{dates, ids, Result};

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Calendar {
    pub id: String,
    pub name: String,
    pub slug: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub tint: String,
    pub public: i64,
    pub default_view: String,
    pub week_start: i64,
    pub events: i64,
    pub app: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl Calendar {
    pub fn is_public(&self) -> bool {
        self.public != 0
    }

    pub fn shows_events(&self) -> bool {
        self.events != 0
    }
}

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct EntryRow {
    pub id: String,
    pub calendar_id: String,
    pub title: String,
    pub kind: String,
    pub starts_on: String,
    pub ends_on: String,
    pub start_time: String,
    pub end_time: String,
    pub location: String,
    pub url: String,
    pub summary: String,
    pub recur: String,
    pub recur_until: String,
    #[sqlx(try_from = "Text")]
    pub recurrence: String,
    #[sqlx(try_from = "Text")]
    pub exdates: String,
    pub timezone: String,
    pub created_at: String,
    pub updated_at: String,
}

impl EntryRow {
    /// Parsed; `None` when the stored start is not a date.
    pub fn entry(&self) -> Option<Entry> {
        Some(Entry {
            id: self.id.clone(),
            calendar_id: self.calendar_id.clone(),
            title: self.title.clone(),
            kind: self.kind.clone(),
            starts_on: rules::date(&self.starts_on)?,
            ends_on: rules::date(&self.ends_on),
            start_time: rules::clock(&self.start_time),
            end_time: rules::clock(&self.end_time),
            location: self.location.clone(),
            url: self.url.clone(),
            summary: self.summary.clone(),
            recur: Recur::from_key(&self.recur),
            recur_until: rules::date(&self.recur_until),
            rule: vuuut_core::events::Recurrence::from_json(&self.recurrence),
            exdates: vuuut_core::events::exdates_from_json(&self.exdates),
            timezone: self.timezone.clone(),
        })
    }
}

const CAL_COLS: &str = "id, name, slug, description, tint, public, default_view, week_start, events, app, sort_order, created_at, updated_at";
const ENTRY_COLS: &str = "id, calendar_id, title, kind, starts_on, ends_on, start_time, end_time, location, url, summary, recur, recur_until, recurrence, exdates, timezone, created_at, updated_at";

pub async fn list(pool: &Db) -> Result<Vec<Calendar>> {
    sqlx::query_as::<_, Calendar>(&format!("SELECT {CAL_COLS} FROM calendars ORDER BY sort_order, name"))
        .fetch_all(pool)
        .await
        .map_err(dberr)
}

pub async fn find(pool: &Db, id: &str) -> Result<Option<Calendar>> {
    sqlx::query_as::<_, Calendar>(&format!("SELECT {CAL_COLS} FROM calendars WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)
}

/// By id or slug — what a card, a helper or a widget names.
pub async fn find_by_handle(pool: &Db, handle: &str) -> Result<Option<Calendar>> {
    sqlx::query_as::<_, Calendar>(&format!("SELECT {CAL_COLS} FROM calendars WHERE id = ? OR slug = ? LIMIT 1"))
        .bind(handle)
        .bind(handle)
        .fetch_optional(pool)
        .await
        .map_err(dberr)
}

/// The calendar an app reads (`ims`), made the first time it is asked for.
pub async fn for_app(pool: &Db, app: &str, name: &str, description: &str, tint: &str) -> Result<Calendar> {
    if let Some(c) = sqlx::query_as::<_, Calendar>(&format!(
        "SELECT {CAL_COLS} FROM calendars WHERE app = ? ORDER BY created_at LIMIT 1"
    ))
    .bind(app)
    .fetch_optional(pool)
    .await
    .map_err(dberr)?
    {
        return Ok(c);
    }
    let input = CalendarInput {
        name: name.into(),
        slug: vuuut_core::directory::slugify(name),
        description: description.into(),
        tint: tint.into(),
        public: true,
        default_view: "list".into(),
        week_start: 1,
        events: false,
    };
    let id = create(pool, &input).await?;
    sqlx::query("UPDATE calendars SET app = ? WHERE id = ?").bind(app).bind(&id).execute(pool).await.map_err(dberr)?;
    find(pool, &id).await?.ok_or_else(|| vuuut_core::VuuutError::Internal("calendar vanished".into()))
}

/// The calendar an app reads, if it has one yet.
pub async fn of_app(pool: &Db, app: &str) -> Option<Calendar> {
    sqlx::query_as::<_, Calendar>(&format!(
        "SELECT {CAL_COLS} FROM calendars WHERE app = ? ORDER BY created_at LIMIT 1"
    ))
    .bind(app)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

async fn free_slug(pool: &Db, base: &str, except: Option<&str>) -> Result<String> {
    let base = if base.is_empty() { "calendar" } else { base };
    for n in 1..200 {
        let candidate = if n == 1 { base.to_string() } else { format!("{base}-{n}") };
        let taken: Option<(String,)> = sqlx::query_as("SELECT id FROM calendars WHERE slug = ?")
            .bind(&candidate)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?;
        match taken {
            None => return Ok(candidate),
            Some((id,)) if Some(id.as_str()) == except => return Ok(candidate),
            _ => {}
        }
    }
    Ok(format!("{base}-{}", ids::random_hex(3)))
}

pub async fn create(pool: &Db, i: &CalendarInput) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let slug = free_slug(pool, &i.slug, None).await?;
    sqlx::query(&format!("INSERT INTO calendars ({CAL_COLS}) VALUES (?,?,?,?,?,?,?,?,?,'',0,?,?)"))
        .bind(&id)
        .bind(&i.name)
        .bind(&slug)
        .bind(&i.description)
        .bind(&i.tint)
        .bind(i.public as i64)
        .bind(&i.default_view)
        .bind(i.week_start)
        .bind(i.events as i64)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

pub async fn update(pool: &Db, id: &str, i: &CalendarInput) -> Result<()> {
    let slug = free_slug(pool, &i.slug, Some(id)).await?;
    sqlx::query("UPDATE calendars SET name = ?, slug = ?, description = ?, tint = ?, public = ?, default_view = ?, week_start = ?, events = ?, updated_at = ? WHERE id = ?")
        .bind(&i.name).bind(&slug).bind(&i.description).bind(&i.tint).bind(i.public as i64).bind(&i.default_view).bind(i.week_start).bind(i.events as i64)
        .bind(dates::now_db()).bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// A calendar and its entries. An app's calendar is refused: the app reads it.
pub async fn delete(pool: &Db, id: &str) -> Result<bool> {
    let Some(c) = find(pool, id).await? else { return Ok(false) };
    if !c.app.is_empty() {
        return Ok(false);
    }
    // What the apps filed in it is kept, just no longer filed anywhere.
    sqlx::query("UPDATE events SET calendar_id = NULL WHERE calendar_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("UPDATE booking_bookings SET calendar_id = '' WHERE calendar_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("UPDATE booking_services SET calendar_id = '' WHERE calendar_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM calendar_entries WHERE calendar_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM calendars WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(true)
}

/// What the apps have filed in each calendar: `calendar id → Uses`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Uses {
    pub events: i64,
    pub bookings: i64,
    pub services: i64,
}

impl Uses {
    pub fn total(&self) -> i64 {
        self.events + self.bookings + self.services
    }
}

pub async fn uses(pool: &Db) -> std::collections::HashMap<String, Uses> {
    let mut out: std::collections::HashMap<String, Uses> = std::collections::HashMap::new();
    let count = |sql: &'static str| async move {
        sqlx::query_as::<_, (String, i64)>(sql).fetch_all(pool).await.unwrap_or_default()
    };
    for (id, n) in count("SELECT calendar_id, COUNT(*) FROM events WHERE calendar_id IS NOT NULL AND calendar_id <> '' GROUP BY calendar_id").await {
        out.entry(id).or_default().events = n;
    }
    for (id, n) in count("SELECT calendar_id, COUNT(*) FROM booking_bookings WHERE calendar_id <> '' AND status <> 'cancelled' GROUP BY calendar_id").await {
        out.entry(id).or_default().bookings = n;
    }
    for (id, n) in
        count("SELECT calendar_id, COUNT(*) FROM booking_services WHERE calendar_id <> '' GROUP BY calendar_id").await
    {
        out.entry(id).or_default().services = n;
    }
    out
}

/// A booking as a calendar shows it: the service and the time, nothing about
/// the customer. Times are UTC as stored.
#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct BookedSlot {
    pub id: String,
    pub service: String,
    pub starts_at: String,
    pub ends_at: String,
}

/// The bookings filed in a calendar that overlap `from..to` (UTC, stored
/// form), cancelled ones left out.
pub async fn booked_slots(pool: &Db, calendar_id: &str, from: &str, to: &str) -> Vec<BookedSlot> {
    sqlx::query_as::<_, BookedSlot>(
        "SELECT b.id, s.name AS service, b.starts_at, b.ends_at FROM booking_bookings b JOIN booking_services s ON s.id = b.service_id \
         WHERE b.calendar_id = ? AND b.status IN ('pending', 'confirmed', 'completed', 'no_show') AND b.starts_at < ? AND b.ends_at > ? ORDER BY b.starts_at LIMIT 2000",
    )
    .bind(calendar_id)
    .bind(to)
    .bind(from)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// `booking id → calendar id`, for the bookings filed in one.
pub async fn booking_calendars(pool: &Db) -> std::collections::HashMap<String, String> {
    sqlx::query_as::<_, (String, String)>("SELECT id, calendar_id FROM booking_bookings WHERE calendar_id <> ''")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

/// The calendar a booking is filed in ('' for none).
pub async fn booking_calendar(pool: &Db, booking_id: &str) -> String {
    sqlx::query_scalar::<_, String>("SELECT calendar_id FROM booking_bookings WHERE id = ?")
        .bind(booking_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .unwrap_or_default()
}

pub async fn set_booking_calendar(pool: &Db, booking_id: &str, calendar_id: &str) -> Result<()> {
    sqlx::query("UPDATE booking_bookings SET calendar_id = ? WHERE id = ?")
        .bind(calendar_id)
        .bind(booking_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// The calendar a service's bookings go in by default ('' for none).
pub async fn service_calendar(pool: &Db, service_id: &str) -> String {
    sqlx::query_scalar::<_, String>("SELECT calendar_id FROM booking_services WHERE id = ?")
        .bind(service_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .unwrap_or_default()
}

pub async fn set_service_calendar(pool: &Db, service_id: &str, calendar_id: &str) -> Result<()> {
    sqlx::query("UPDATE booking_services SET calendar_id = ? WHERE id = ?")
        .bind(calendar_id)
        .bind(service_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// A new calendar named from an app's editor ("New calendar…"): public,
/// month view, everything else as the tool's own New calendar makes it.
pub async fn create_named(pool: &Db, name: &str) -> Result<String> {
    let mut form = std::collections::HashMap::new();
    form.insert("name".to_string(), name.to_string());
    form.insert("public".to_string(), "1".to_string());
    let i = CalendarInput::from_form(&form).map_err(vuuut_core::VuuutError::BadRequest)?;
    create(pool, &i).await
}

/// `calendar id → number of entries`.
pub async fn entry_counts(pool: &Db) -> std::collections::HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT calendar_id, COUNT(*) FROM calendar_entries GROUP BY calendar_id")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

pub async fn entries(pool: &Db, calendar_id: &str) -> Vec<EntryRow> {
    sqlx::query_as::<_, EntryRow>(&format!(
        "SELECT {ENTRY_COLS} FROM calendar_entries WHERE calendar_id = ? ORDER BY starts_on, start_time"
    ))
    .bind(calendar_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn entry(pool: &Db, id: &str) -> Option<EntryRow> {
    sqlx::query_as::<_, EntryRow>(&format!("SELECT {ENTRY_COLS} FROM calendar_entries WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_entry(pool: &Db, id: Option<&str>, calendar_id: &str, i: &EntryInput) -> Result<String> {
    let now = dates::now_db();
    let id = match id {
        Some(id) => {
            sqlx::query("UPDATE calendar_entries SET calendar_id = ?, title = ?, kind = ?, starts_on = ?, ends_on = ?, start_time = ?, end_time = ?, location = ?, url = ?, summary = ?, recur = ?, recur_until = ?, recurrence = ?, exdates = ?, timezone = ?, updated_at = ? WHERE id = ?")
                .bind(calendar_id).bind(&i.title).bind(&i.kind).bind(&i.starts_on).bind(&i.ends_on).bind(&i.start_time).bind(&i.end_time).bind(&i.location).bind(&i.url)
                .bind(&i.summary).bind(&i.recur).bind(&i.recur_until).bind(&i.recurrence).bind(&i.exdates).bind(&i.timezone).bind(&now).bind(id)
                .execute(pool)
                .await
                .map_err(dberr)?;
            id.to_string()
        }
        None => {
            let id = ids::new_id();
            sqlx::query(&format!(
                "INSERT INTO calendar_entries ({ENTRY_COLS}) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)"
            ))
            .bind(&id)
            .bind(calendar_id)
            .bind(&i.title)
            .bind(&i.kind)
            .bind(&i.starts_on)
            .bind(&i.ends_on)
            .bind(&i.start_time)
            .bind(&i.end_time)
            .bind(&i.location)
            .bind(&i.url)
            .bind(&i.summary)
            .bind(&i.recur)
            .bind(&i.recur_until)
            .bind(&i.recurrence)
            .bind(&i.exdates)
            .bind(&i.timezone)
            .bind(&now)
            .bind(&now)
            .execute(pool)
            .await
            .map_err(dberr)?;
            id
        }
    };
    crate::content::touch();
    Ok(id)
}

pub async fn delete_entry(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM calendar_entries WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// The occurrences of a calendar's own entries that touch `from..=to`,
/// soonest first.
///
/// `site_zone` is the site's time zone name: a date written in another
/// zone is moved to its clock.
pub async fn items(pool: &Db, cal: &Calendar, from: NaiveDate, to: NaiveDate, site_zone: &str) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    for row in entries(pool, &cal.id).await {
        let Some(e) = row.entry() else { continue };
        // A day either side, for a time that moves across midnight.
        for start in e.occurrences(from - chrono::Duration::days(1), to + chrono::Duration::days(1)) {
            let i = Item::from_entry_in(&e, start, &cal.name, &cal.slug, site_zone);
            if i.end < from || i.start > to {
                continue;
            }
            out.push(i);
        }
    }
    out.sort_by(|a, b| {
        (a.start, a.time.is_empty() == false, &a.time).cmp(&(b.start, b.time.is_empty() == false, &b.time))
    });
    out
}
