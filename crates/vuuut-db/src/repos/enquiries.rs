//! Tools → Enquiries: one inbox for what visitors send through the apps —
//! Real Estate enquiries and viewing requests, Portfolio project briefs,
//! Podcast listener requests (guests, questions, feedback, sponsorship).
//!
//! Nothing moves: each app keeps its own table, its public form and its own
//! statuses (a property enquiry goes to "Viewing booked", a brief to
//! "Proposal sent"). The inbox reads them side by side and saves through
//! the app's own functions. To filter across apps every status falls in
//! one of four stages — new, in progress, closed, spam ([`stage`]).

use std::collections::HashMap;
use vuuut_core::{Result, VuuutError};

use crate::Db;

pub const SOURCES: &[(&str, &str)] =
    &[("properties", "Real Estate"), ("portfolio", "Portfolio"), ("podcast", "Podcast")];

pub const STAGES: &[(&str, &str)] = &[("new", "New"), ("open", "In progress"), ("closed", "Closed"), ("spam", "Spam")];

pub fn source_label(key: &str) -> &'static str {
    SOURCES.iter().find(|(k, _)| *k == key).map(|(_, l)| *l).unwrap_or("")
}

/// The source's own statuses, as (key, label).
pub fn statuses(source: &str) -> Vec<(String, String)> {
    match source {
        "properties" => {
            vuuut_core::properties::ENQUIRY_STATUSES.iter().map(|(k, l)| (k.to_string(), l.to_string())).collect()
        }
        "portfolio" => vuuut_core::portfolio::EnquiryStatus::options(),
        "podcast" => vuuut_core::podcast::RequestStatus::options(),
        _ => Vec::new(),
    }
}

/// Where a source's status falls: `new`, `open`, `closed` or `spam`.
pub fn stage(source: &str, status: &str) -> &'static str {
    match (source, status) {
        (_, "new") => "new",
        (_, "spam") => "spam",
        ("properties", "contacted" | "viewing") | ("portfolio", "replied" | "proposal") | ("podcast", "accepted") => {
            "open"
        }
        _ => "closed",
    }
}

/// One enquiry, from whichever app.
#[derive(Debug, Clone, Default)]
pub struct Item {
    pub source: &'static str,
    pub id: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    /// What it is about: the property, the project, the request's topic.
    pub subject: String,
    /// What kind: "Viewing request", "Project brief", "Wants to be a guest"…
    pub kind: String,
    pub message: String,
    /// Further answers, as (label, value): budget, timeline, a link…
    pub details: Vec<(String, String)>,
    pub status: String,
    pub note: String,
    pub created_at: String,
    /// The app's own page for it, when there is one.
    pub admin_href: Option<String>,
    /// The thing it is about (a property's id), for `?property=`.
    pub about_id: Option<String>,
}

impl Item {
    pub fn stage(&self) -> &'static str {
        stage(self.source, &self.status)
    }

    pub fn status_label(&self) -> String {
        statuses(self.source)
            .into_iter()
            .find(|(k, _)| *k == self.status)
            .map(|(_, l)| l)
            .unwrap_or_else(|| self.status.clone())
    }
}

fn kv(label: &str, value: &str) -> Option<(String, String)> {
    let v = value.trim();
    if v.is_empty() {
        None
    } else {
        Some((label.to_string(), v.to_string()))
    }
}

async fn properties(pool: &Db) -> Vec<Item> {
    use super::properties as p;
    let mut rows = p::browse_enquiries(
        pool,
        &p::EnquiryQuery { status: None, property_id: None, kind: None, limit: 500, offset: 0 },
    )
    .await
    .0;
    rows.extend(
        p::browse_enquiries(
            pool,
            &p::EnquiryQuery { status: Some("spam"), property_id: None, kind: None, limit: 200, offset: 0 },
        )
        .await
        .0,
    );
    rows.into_iter()
        .map(|e| {
            let viewing = e.kind == "viewing";
            let when = [e.preferred_date.as_str(), e.preferred_time.as_str()]
                .iter()
                .filter(|x| !x.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" · ");
            Item {
                source: "properties",
                admin_href: Some(format!("/vuuut/properties/enquiries/{}/", e.id)),
                subject: if e.property_title.is_empty() {
                    if e.property_id.is_some() {
                        "A deleted property".into()
                    } else {
                        "General enquiry".into()
                    }
                } else {
                    e.property_title
                },
                kind: if viewing { "Viewing request".into() } else { "Enquiry".into() },
                details: [kv("Preferred time", &when)].into_iter().flatten().collect(),
                about_id: e.property_id,
                id: e.id,
                name: e.name,
                email: e.email,
                phone: e.phone,
                message: e.message,
                status: e.status,
                note: e.note,
                created_at: e.created_at,
            }
        })
        .collect()
}

async fn portfolio(pool: &Db) -> Vec<Item> {
    super::portfolio::enquiries(pool, None, 700)
        .await
        .into_iter()
        .map(|e| Item {
            source: "portfolio",
            admin_href: Some(format!("/vuuut/portfolio/enquiries/{}/", e.id)),
            subject: [e.project.trim(), e.company.trim(), e.services.trim()]
                .into_iter()
                .find(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| {
                    let m: String = e.message.split_whitespace().collect::<Vec<_>>().join(" ");
                    if m.chars().count() > 60 {
                        format!("{}…", m.chars().take(60).collect::<String>())
                    } else if m.is_empty() {
                        "No subject".into()
                    } else {
                        m
                    }
                }),
            kind: "Project brief".into(),
            about_id: None,
            details: [
                kv("Company", &e.company),
                kv("Services", &e.services),
                kv("Budget", &e.budget),
                kv("Timeline", &e.timeline),
            ]
            .into_iter()
            .flatten()
            .collect(),
            id: e.id,
            name: e.name,
            email: e.email,
            phone: e.phone,
            message: e.message,
            status: e.status,
            note: e.note,
            created_at: e.created_at,
        })
        .collect()
}

async fn podcast(pool: &Db) -> Vec<Item> {
    let shows: HashMap<String, String> =
        super::podcast::shows(pool, false).await.into_iter().map(|s| (s.id, s.title)).collect();
    super::podcast::requests(pool, None, None, 700)
        .await
        .into_iter()
        .map(|r| Item {
            source: "podcast",
            admin_href: None,
            subject: if r.topic.trim().is_empty() {
                r.show_id.as_ref().and_then(|s| shows.get(s)).cloned().unwrap_or_else(|| "The podcast".into())
            } else {
                r.topic.clone()
            },
            kind: vuuut_core::podcast::RequestKind::from_key(&r.kind).label().to_string(),
            about_id: r.show_id.clone(),
            details: [
                kv("Show", r.show_id.as_ref().and_then(|s| shows.get(s)).map(String::as_str).unwrap_or("")),
                kv("Link", &r.link),
            ]
            .into_iter()
            .flatten()
            .collect(),
            id: r.id,
            name: r.name,
            email: r.email,
            phone: String::new(),
            message: r.message,
            status: r.status,
            note: r.note,
            created_at: r.created_at,
        })
        .collect()
}

/// Every enquiry, newest first; `source` narrows it to one app.
pub async fn all(pool: &Db, source: Option<&str>) -> Vec<Item> {
    let mut out = Vec::new();
    if source.is_none_or(|s| s == "properties") {
        out.extend(properties(pool).await);
    }
    if source.is_none_or(|s| s == "portfolio") {
        out.extend(portfolio(pool).await);
    }
    if source.is_none_or(|s| s == "podcast") {
        out.extend(podcast(pool).await);
    }
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at).then_with(|| b.id.cmp(&a.id)));
    out
}

/// New enquiries by source.
pub async fn new_counts(pool: &Db) -> HashMap<&'static str, i64> {
    let n = |sql: &'static str| async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(pool).await.unwrap_or(0) };
    HashMap::from([
        ("properties", n("SELECT COUNT(*) FROM property_enquiries WHERE status = 'new'").await),
        ("portfolio", n("SELECT COUNT(*) FROM portfolio_enquiries WHERE status = 'new'").await),
        ("podcast", n("SELECT COUNT(*) FROM podcast_requests WHERE status = 'new'").await),
    ])
}

/// Set an enquiry's status (one of its app's) and note.
pub async fn save(pool: &Db, source: &str, id: &str, status: &str, note: &str) -> Result<()> {
    if !statuses(source).iter().any(|(k, _)| k == status) {
        return Err(VuuutError::BadRequest("Choose a status.".into()));
    }
    let note: String = note.trim().chars().take(4000).collect();
    let missing = || VuuutError::BadRequest("That enquiry could not be found.".into());
    match source {
        "properties" => {
            super::properties::find_enquiry(pool, id).await.ok_or_else(missing)?;
            super::properties::save_enquiry(pool, id, status, &note).await
        }
        "portfolio" => {
            super::portfolio::find_enquiry(pool, id).await.ok_or_else(missing)?;
            super::portfolio::update_enquiry(pool, id, status, &note).await
        }
        "podcast" => {
            super::podcast::find_request(pool, id).await.ok_or_else(missing)?;
            super::podcast::update_request(pool, id, status, &note).await
        }
        _ => Err(VuuutError::BadRequest("Unknown source.".into())),
    }
}

pub async fn delete(pool: &Db, source: &str, id: &str) -> Result<()> {
    match source {
        "properties" => super::properties::delete_enquiry(pool, id).await,
        "portfolio" => super::portfolio::delete_enquiry(pool, id).await,
        "podcast" => super::podcast::delete_request(pool, id).await,
        _ => Err(VuuutError::BadRequest("Unknown source.".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_status_has_a_stage_and_new_and_spam_line_up() {
        for (s, _) in SOURCES {
            let all = statuses(s);
            assert!(!all.is_empty(), "{s}");
            assert!(all.iter().any(|(k, _)| k == "new"), "{s} has new");
            for (k, _) in &all {
                assert!(STAGES.iter().any(|(st, _)| *st == stage(s, k)));
            }
        }
        assert_eq!(stage("properties", "viewing"), "open");
        assert_eq!(stage("portfolio", "won"), "closed");
        assert_eq!(stage("podcast", "accepted"), "open");
        assert_eq!(stage("portfolio", "spam"), "spam");
    }
}
