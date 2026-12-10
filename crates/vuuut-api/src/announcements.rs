//! Keeps Ghost's single announcement bar in step with Tools → Announcement's
//! list.
//!
//! The list is the truth (`vuuut_db::repos::announcements`). Every 30
//! seconds, and straight after an edit, the top live announcement is copied
//! into Ghost's `announcement_content` / `announcement_background` settings,
//! and `announcement_visibility` becomes every audience some live
//! announcement is shown to. That is what makes the head tag appear and
//! vanish on time, and what the Admin API reports. Which announcement a
//! given visitor sees is decided per request by [`for_audience`].
//!
//! A site with no rows at all is left alone, so an announcement set through
//! Ghost's own settings API still behaves as it always did.

use crate::AppState;
use serde_json::json;
use vuuut_db::repos::announcements as repo;

pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        loop {
            sync(&state).await;
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        }
    });
}

/// Copy the live state into Ghost's settings, writing only what changed.
pub async fn sync(state: &AppState) {
    if repo::count(&state.db).await == 0 {
        return;
    }
    let now = vuuut_core::dates::now_db();
    let live = repo::live(&state.db, &now).await.unwrap_or_default();
    let (content, background) = match live.first() {
        Some(a) => (a.content.clone(), a.background.clone()),
        None => (String::new(), state.settings.get_str("announcement_background").unwrap_or_else(|| "dark".into())),
    };
    let mut audiences: Vec<String> = Vec::new();
    for (key, _) in repo::AUDIENCES {
        if live.iter().any(|a| a.shown_to(key)) {
            audiences.push((*key).to_string());
        }
    }
    let mut changed = false;
    if state.settings.get_str("announcement_content").unwrap_or_default() != content {
        changed |= state.settings.set(&state.db, "announcement_content", &json!(content)).await.is_ok();
    }
    if state.settings.get_str("announcement_background").unwrap_or_default() != background {
        changed |= state.settings.set(&state.db, "announcement_background", &json!(background)).await.is_ok();
    }
    let stored: Vec<String> = match state.settings.get("announcement_visibility") {
        Some(serde_json::Value::Array(a)) => a.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
        Some(serde_json::Value::String(s)) => repo::parse_visibility(&s),
        _ => Vec::new(),
    };
    if stored != audiences {
        changed |= state.settings.set(&state.db, "announcement_visibility", &json!(audiences)).await.is_ok();
    }
    if changed {
        vuuut_db::content::touch();
        crate::webhooks::fire(state, "site.changed", json!({}));
    }
}

/// The announcement one visitor sees right now: the strongest live one shown
/// to their audience. `None` when the list is empty — the caller then falls
/// back to Ghost's settings.
pub async fn for_audience(state: &AppState, audience: &str) -> Option<Option<repo::Announcement>> {
    if repo::count(&state.db).await == 0 {
        return None;
    }
    let now = vuuut_core::dates::now_db();
    let live = repo::live(&state.db, &now).await.unwrap_or_default();
    Some(live.into_iter().find(|a| a.shown_to(audience)))
}
