//! Vuuut Explore: the public directory of Vuuut sites, served by the
//! `vuuut-explore` app. `docs/explore.md` is the contract this file follows
//! (endpoint, payload, what is never sent); change both together.
use crate::AppState;
use serde_json::json;
use std::time::Duration;

/// Where the directory is.
pub const EXPLORE: &str = "https://explore.vuuut.com";
/// Where a listed site sends its daily update.
pub const EXPLORE_URL: &str = "https://explore.vuuut.com/api/update";

/// What the owner chose in Settings → Sharing → Vuuut Explore. `None` while
/// nobody has.
pub fn chosen(state: &AppState) -> Option<bool> {
    match state.settings.get_str("explore_listing").as_deref() {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    }
}

/// On Vuuut Pro the platform tells Explore which sites there are, so nothing
/// has to be sent from here.
pub fn on_platform(state: &AppState) -> bool {
    !state.config.host_settings["platform"]["secret"].is_null()
}

/// Whether Explore shows this site: what the owner chose, and without a
/// choice, sites on the platform only. A site on its own server says nothing
/// about itself to anybody until it is told to.
pub fn listed(state: &AppState) -> bool {
    chosen(state).unwrap_or_else(|| on_platform(state))
}

/// Once a day for as long as the site is listed by choice. The first one
/// waits a random while, so that sites do not all send at once.
pub fn spawn(state: AppState) {
    if on_platform(&state) {
        return;
    }
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(300 + rand::random::<u64>() % 3300)).await;
        loop {
            if let Err(e) = ping(&state).await {
                tracing::info!("Vuuut Explore was not updated: {}", e.message());
            }
            tokio::time::sleep(Duration::from_secs(24 * 3600)).await;
        }
    });
}

pub async fn ping(state: &AppState) -> vuuut_core::Result<()> {
    if chosen(state) != Some(true) || on_platform(state) {
        return Ok(());
    }
    let url = state.site_url();
    let parsed = reqwest::Url::parse(&url).map_err(|e| vuuut_core::VuuutError::BadRequest(e.to_string()))?;
    // Local/private installations cannot be discovered from the public internet.
    if state.settings.get_bool("is_private")
        || parsed.host_str().is_none_or(|h| {
            h == "localhost"
                || h.parse::<std::net::IpAddr>().is_ok_and(|ip| match ip {
                    std::net::IpAddr::V4(ip) => {
                        ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified()
                    }
                    std::net::IpAddr::V6(ip) => ip.is_loopback() || ip.is_unspecified() || ip.is_unique_local(),
                })
        })
    {
        return Ok(());
    }
    let (total, first, last): (i64, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT COUNT(*),MIN(published_at),MAX(published_at) FROM posts WHERE status='published' AND type='post'",
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    if vuuut_core::staging::on() {
        return Err(vuuut_core::VuuutError::BadRequest(vuuut_core::staging::REFUSED.into()));
    }
    let mut payload = json!({"vuuut":vuuut_core::VERSION,"ghost":vuuut_core::GHOST_VERSION,"site_uuid":state.settings.get_str("site_uuid"),"url":url,"theme":state.settings.get_str("active_theme"),"facebook":state.settings.get_str("facebook"),"twitter":state.settings.get_str("twitter"),"posts_total":total,"posts_first":first,"posts_last":last});
    if state.settings.get_bool("explore_ping_growth") {
        let members: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM members")
            .fetch_one(&state.db)
            .await
            .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
        payload["members_total"] = json!(members);
        let live = vuuut_payments::StripeConfig::from_settings(&state.settings).is_some_and(|c| c.is_live());
        let mrr = if live {
            sqlx::query_as::<_,(Option<String>,f64)>("SELECT plan_currency,CAST(COALESCE(SUM(CASE WHEN plan_interval='year' THEN plan_amount/12.0 ELSE plan_amount END),0) AS DOUBLE) FROM subscriptions WHERE status='active' GROUP BY plan_currency").fetch_all(&state.db).await.unwrap_or_default().into_iter().map(|(currency,mrr)|json!({"currency":currency,"mrr":mrr})).collect::<Vec<_>>()
        } else {
            vec![]
        };
        payload["mrr"] = json!(mrr);
    }
    let response = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent(vuuut_core::user_agent("explore"))
        .build()
        .map_err(|e| vuuut_core::VuuutError::BadRequest(e.to_string()))?
        .post(EXPLORE_URL)
        .json(&payload)
        .send()
        .await
        .map_err(|e| vuuut_core::VuuutError::BadRequest(e.to_string()))?;
    if !response.status().is_success() {
        return Err(vuuut_core::VuuutError::BadRequest(format!("Explore returned {}", response.status())));
    }
    Ok(())
}
