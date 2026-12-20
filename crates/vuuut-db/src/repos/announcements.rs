//! Announcements: Tools → Announcement keeps a list of bars, each with its
//! own audience, colour and time window.
//!
//! Ghost has one bar, held in the `announcement_*` settings. This keeps many
//! and lets `vuuut_api::announcements` copy the one that is live into those
//! settings, so everything that reads them — themes, the Admin API, the head
//! tag — keeps working. The members endpoint answers each visitor from here.
//!
//! "Live" is decided by time, not by a status: an announcement past its
//! `ends_at` is simply not live, so nothing has to run at the moment it
//! expires for it to stop showing.

use super::dberr;
use crate::types::Text;
use crate::Db;
use vuuut_core::{dates, ids, Result};

/// The audiences Ghost's bar knows, in Ghost's words.
pub const AUDIENCES: &[(&str, &str)] =
    &[("visitors", "Visitors"), ("free_members", "Free members"), ("paid_members", "Paid members")];

/// Ghost's three backgrounds.
pub const BACKGROUNDS: &[(&str, &str)] = &[("dark", "Dark"), ("light", "Light"), ("accent", "Accent colour")];

#[derive(Debug, Clone, PartialEq)]
pub struct Announcement {
    pub id: String,
    pub title: String,
    pub content: String,
    pub background: String,
    pub visibility: Vec<String>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    /// `on` or `off`.
    pub status: String,
    pub priority: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// Where an announcement stands at a moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Live,
    Scheduled,
    Expired,
    Off,
    /// On and in its window, but shown to nobody or saying nothing.
    Empty,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            State::Live => "Live",
            State::Scheduled => "Scheduled",
            State::Expired => "Expired",
            State::Off => "Off",
            State::Empty => "Shown to nobody",
        }
    }
}

impl Announcement {
    /// Where it stands at `now` (a DB-format UTC string; they sort as text).
    pub fn state_at(&self, now: &str) -> State {
        if self.status != "on" {
            return State::Off;
        }
        if self.ends_at.as_deref().is_some_and(|e| e <= now) {
            return State::Expired;
        }
        if self.starts_at.as_deref().is_some_and(|s| s > now) {
            return State::Scheduled;
        }
        if self.visibility.is_empty() || self.content.trim().is_empty() {
            return State::Empty;
        }
        State::Live
    }

    pub fn is_live_at(&self, now: &str) -> bool {
        self.state_at(now) == State::Live
    }

    pub fn shown_to(&self, audience: &str) -> bool {
        self.visibility.iter().any(|v| v == audience)
    }
}

/// The input every create and update goes through.
#[derive(Debug, Clone, Default)]
pub struct Input {
    pub title: String,
    pub content: String,
    pub background: String,
    pub visibility: Vec<String>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub status: String,
    pub priority: i64,
}

impl Input {
    /// Keep only what Ghost's bar can show; refuse what cannot be saved.
    pub fn clean(mut self) -> std::result::Result<Input, String> {
        self.title = self.title.trim().chars().take(191).collect();
        if self.title.is_empty() {
            self.title = self
                .content
                .trim()
                .lines()
                .next()
                .unwrap_or("Announcement")
                .chars()
                .take(60)
                .collect::<String>()
                .trim()
                .to_string();
        }
        if self.title.is_empty() {
            self.title = "Announcement".into();
        }
        self.content = self.content.trim().chars().take(5000).collect();
        if self.content.is_empty() {
            return Err("Write what the bar should say.".into());
        }
        if !BACKGROUNDS.iter().any(|(k, _)| *k == self.background) {
            self.background = "dark".into();
        }
        self.visibility.retain(|v| AUDIENCES.iter().any(|(k, _)| k == v));
        self.visibility.dedup();
        if self.status != "off" {
            self.status = "on".into();
        }
        self.priority = self.priority.clamp(-100, 100);
        if let (Some(s), Some(e)) = (&self.starts_at, &self.ends_at) {
            if e <= s {
                return Err("The end has to come after the start.".into());
            }
        }
        Ok(self)
    }
}

/// Stored as a JSON array; a comma list (or junk) is read as best it can be.
pub fn parse_visibility(raw: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(raw).unwrap_or_else(|_| {
        raw.split(',').map(|s| s.trim().trim_matches('"').to_string()).filter(|s| !s.is_empty()).collect()
    })
}

type Row = (String, String, Text, String, String, Option<String>, Option<String>, String, i64, String, String);
const COLS: &str =
    "id, title, content, background, visibility, starts_at, ends_at, status, priority, created_at, updated_at";

fn to_row(
    (id, title, content, background, visibility, starts_at, ends_at, status, priority, created_at, updated_at): Row,
) -> Announcement {
    Announcement {
        id,
        title,
        content: content.0,
        background,
        visibility: parse_visibility(&visibility),
        starts_at: starts_at.filter(|s| !s.is_empty()),
        ends_at: ends_at.filter(|s| !s.is_empty()),
        status,
        priority,
        created_at,
        updated_at,
    }
}

/// Every announcement: the strongest first, then the newest.
pub async fn list(pool: &Db) -> Result<Vec<Announcement>> {
    let rows: Vec<Row> =
        sqlx::query_as(&format!("SELECT {COLS} FROM announcements ORDER BY priority DESC, created_at DESC"))
            .fetch_all(pool)
            .await
            .map_err(dberr)?;
    Ok(rows.into_iter().map(to_row).collect())
}

/// The live ones at `now`, in the order they win.
pub async fn live(pool: &Db, now: &str) -> Result<Vec<Announcement>> {
    Ok(list(pool).await?.into_iter().filter(|a| a.is_live_at(now)).collect())
}

pub async fn count(pool: &Db) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM announcements").fetch_one(pool).await.unwrap_or(0)
}

pub async fn find(pool: &Db, id: &str) -> Result<Option<Announcement>> {
    let row: Option<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM announcements WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    Ok(row.map(to_row))
}

pub async fn create(pool: &Db, input: &Input) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    sqlx::query("INSERT INTO announcements (id, title, content, background, visibility, starts_at, ends_at, status, priority, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(&input.title)
        .bind(&input.content)
        .bind(&input.background)
        .bind(serde_json::to_string(&input.visibility).unwrap_or_else(|_| "[]".into()))
        .bind(&input.starts_at)
        .bind(&input.ends_at)
        .bind(&input.status)
        .bind(input.priority)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

pub async fn update(pool: &Db, id: &str, input: &Input) -> Result<()> {
    sqlx::query("UPDATE announcements SET title = ?, content = ?, background = ?, visibility = ?, starts_at = ?, ends_at = ?, status = ?, priority = ?, updated_at = ? WHERE id = ?")
        .bind(&input.title)
        .bind(&input.content)
        .bind(&input.background)
        .bind(serde_json::to_string(&input.visibility).unwrap_or_else(|_| "[]".into()))
        .bind(&input.starts_at)
        .bind(&input.ends_at)
        .bind(&input.status)
        .bind(input.priority)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// Switch on or off by hand.
pub async fn set_status(pool: &Db, id: &str, on: bool) -> Result<()> {
    sqlx::query("UPDATE announcements SET status = ?, updated_at = ? WHERE id = ?")
        .bind(if on { "on" } else { "off" })
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// End it now: the window closes at this moment, so it reads as expired.
pub async fn expire_now(pool: &Db, id: &str) -> Result<()> {
    let now = dates::now_db();
    sqlx::query("UPDATE announcements SET ends_at = ?, updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM announcements WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(status: &str, starts: Option<&str>, ends: Option<&str>) -> Announcement {
        Announcement {
            id: "x".into(),
            title: "t".into(),
            content: "Sale".into(),
            background: "dark".into(),
            visibility: vec!["visitors".into()],
            starts_at: starts.map(Into::into),
            ends_at: ends.map(Into::into),
            status: status.into(),
            priority: 0,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn time_decides_live_scheduled_and_expired() {
        let now = "2026-12-09 12:00:00";
        assert_eq!(a("on", None, None).state_at(now), State::Live);
        assert_eq!(a("on", Some("2026-12-10 00:00:00"), None).state_at(now), State::Scheduled);
        assert_eq!(a("on", None, Some("2026-12-09 12:00:00")).state_at(now), State::Expired, "the end is exclusive");
        assert_eq!(a("off", None, None).state_at(now), State::Off);
        let mut nobody = a("on", None, None);
        nobody.visibility.clear();
        assert_eq!(nobody.state_at(now), State::Empty);
    }

    #[test]
    fn input_is_cleaned_and_a_backwards_window_refused() {
        let i = Input {
            content: " Big sale \n more ".into(),
            background: "neon".into(),
            visibility: vec!["visitors".into(), "robots".into()],
            status: "maybe".into(),
            ..Default::default()
        };
        let c = i.clean().unwrap();
        assert_eq!((c.title.as_str(), c.background.as_str(), c.status.as_str()), ("Big sale", "dark", "on"));
        assert_eq!(c.visibility, vec!["visitors".to_string()]);
        let bad = Input {
            content: "x".into(),
            starts_at: Some("2026-12-10 00:00:00".into()),
            ends_at: Some("2026-12-09 00:00:00".into()),
            ..Default::default()
        };
        assert!(bad.clean().is_err());
        assert_eq!(parse_visibility(r#"["visitors","paid_members"]"#).len(), 2);
        assert_eq!(
            parse_visibility("visitors, free_members"),
            vec!["visitors".to_string(), "free_members".to_string()]
        );
    }
}
