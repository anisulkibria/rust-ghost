//! Caching: the CDN connection. The page cache itself lives in
//! memory (`vuuut_api::caching`); only what must survive a restart is here.

use crate::Db;
use vuuut_core::{dates, Result};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Cdn {
    pub provider: String,
    pub zone: String,
    pub token: String,
    pub last_purge: Option<String>,
    pub last_error: String,
}

impl Cdn {
    pub fn connected(&self) -> bool {
        !self.zone.is_empty() && !self.token.is_empty()
    }
}

// The connection is `cdn_*` rows of `site_settings` since 0090 (it was the
// one-row `cdn_config` table). The API token is a SECRET row, so it never
// reaches the settings cache, the Admin API or a theme. `cdn_zone` existing
// is what "connected once" means.

const KEYS: &[&str] = &["cdn_provider", "cdn_zone", "cdn_token", "cdn_last_purge", "cdn_last_error"];

pub async fn cdn(pool: &Db) -> Option<Cdn> {
    use crate::settings_store::{get, secret};
    let zone = get(pool, "cdn_zone").await?;
    Some(Cdn {
        provider: get(pool, "cdn_provider").await.unwrap_or_else(|| "cloudflare".into()),
        zone,
        token: secret(pool, "cdn_token").await.unwrap_or_default(),
        last_purge: get(pool, "cdn_last_purge").await.filter(|v| !v.is_empty()),
        last_error: get(pool, "cdn_last_error").await.unwrap_or_default(),
    })
}

/// Save the connection. A blank token keeps the stored one — the form never
/// shows it back.
pub async fn save_cdn(pool: &Db, zone: &str, token: Option<&str>) -> Result<()> {
    use crate::settings_store::{put, set_secret};
    let existing = cdn(pool).await;
    let token = token.map(str::to_string).or_else(|| existing.as_ref().map(|c| c.token.clone())).unwrap_or_default();
    if existing.is_none() {
        put(pool, "caching", "cdn_provider", "cloudflare", "string").await?;
        put(pool, "caching", "cdn_last_error", "", "string").await?;
    }
    put(pool, "caching", "cdn_zone", zone, "string").await?;
    set_secret(pool, "caching", "cdn_token", &token).await
}

pub async fn forget_cdn(pool: &Db) -> Result<()> {
    crate::settings_store::remove(pool, KEYS).await
}

pub async fn record_purge(pool: &Db, error: &str) {
    use crate::settings_store::put;
    if cdn(pool).await.is_none() {
        return;
    }
    let _ = put(pool, "caching", "cdn_last_purge", &dates::now_db(), "string").await;
    let _ = put(pool, "caching", "cdn_last_error", &error.chars().take(300).collect::<String>(), "string").await;
}
