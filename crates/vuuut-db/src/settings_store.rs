//! Which table a setting lives in: Ghost's `settings`, or `site_settings`.
//!
//! The names are historical rather than descriptive: Ghost's `settings` also
//! holds site things (title, logo, navigation). The real split is *Ghost's
//! keys* versus *everything vuuut adds* — every app's and every tool's
//! settings, grouped by the `group` column (`ecom`, `ims`, `crm`…).
//!
//! Migration 0089 split them (see `docs/table-consolidation.md`, phase 1).
//! `settings` keeps exactly the keys Ghost itself defines, so it stays
//! Ghost-shaped. Every key vuuut added — the tools' and apps' switches,
//! paths, copy and options — lives in `site_settings`, which has the same
//! columns.
//!
//! Readers see one set: [`SettingsCache`](crate::SettingsCache) and
//! `repos::settings::all` read both tables. Writers go through
//! [`table_for`]. A new vuuut setting therefore needs its row seeded in
//! `site_settings`, by a migration and in `assets/default-settings.json`.
//!
//! Rows flagged [`SECRET`] are a tool's own credentials (a CDN token, the key
//! that signs private feeds). They are left out of [`READ_ALL`], so they
//! never reach the cache, the Admin API's settings list or a theme. Their
//! owning repo reads them by key, with [`secret`] and [`set_secret`].
use crate::Db;
use vuuut_core::{dates, ids, Result};

/// Ghost's own table.
pub const GHOST: &str = "settings";
/// Every setting Ghost doesn't define.
pub const SITE: &str = "site_settings";
/// The `flags` value that keeps a row out of every general read.
pub const SECRET: &str = "SECRET";

/// Every key in Ghost 6.73's `default-settings.json`, sorted. These, and
/// only these, stay in `settings`. The same list is in migration 0089.
pub const GHOST_KEYS: &[&str] = &[
    "accent_color",
    "active_theme",
    "admin_session_secret",
    "announcement_background",
    "announcement_content",
    "announcement_visibility",
    "blocked_email_domains",
    "bluesky",
    "body_font",
    "codeinjection_foot",
    "codeinjection_head",
    "comments_enabled",
    "cover_image",
    "db_hash",
    "default_content_visibility",
    "default_content_visibility_tiers",
    "description",
    "donations_currency",
    "donations_suggested_amount",
    "editor_default_email_recipients",
    "editor_default_email_recipients_filter",
    "email_track_clicks",
    "email_track_opens",
    "email_verification_required",
    "explore_ping",
    "explore_ping_growth",
    "facebook",
    "firstpromoter",
    "firstpromoter_id",
    "ghost_next_private_key",
    "ghost_previous_public_key",
    "ghost_private_key",
    "ghost_public_key",
    "heading_font",
    "icon",
    "indexnow_api_key",
    "instagram",
    "is_private",
    "labs",
    "last_mentions_report_email_timestamp",
    "linkedin",
    "llms_enabled",
    "locale",
    "logo",
    "machine_payments_amount",
    "machine_payments_currency",
    "machine_payments_deposit_address",
    "machine_payments_enabled",
    "machine_payments_secret",
    "machine_payments_stripe_profile_id",
    "mailgun_api_key",
    "mailgun_base_url",
    "mailgun_domain",
    "mastodon",
    "members_email_auth_secret",
    "members_monthly_price_id",
    "members_next_private_key",
    "members_otc_secret",
    "members_previous_public_key",
    "members_private_key",
    "members_public_key",
    "members_signup_access",
    "members_stripe_webhook_id",
    "members_stripe_webhook_secret",
    "members_support_address",
    "members_track_sources",
    "members_yearly_price_id",
    "meta_description",
    "meta_title",
    "navigation",
    "next_update_check",
    "notifications",
    "og_description",
    "og_image",
    "og_title",
    "outbound_link_tagging",
    "password",
    "pintura",
    "pintura_css_url",
    "pintura_js_url",
    "portal_account_gift_promotion",
    "portal_button",
    "portal_button_icon",
    "portal_button_signup_text",
    "portal_button_style",
    "portal_default_plan",
    "portal_name",
    "portal_plans",
    "portal_products",
    "portal_signup_checkbox_required",
    "portal_signup_gift_promotion",
    "portal_signup_terms_html",
    "public_hash",
    "recommendations_enabled",
    "require_email_mfa",
    "secondary_navigation",
    "shared_views",
    "site_uuid",
    "slack_url",
    "slack_username",
    "social_web",
    "stripe_billing_portal_configuration_id",
    "stripe_connect_account_id",
    "stripe_connect_display_name",
    "stripe_connect_livemode",
    "stripe_connect_publishable_key",
    "stripe_connect_secret_key",
    "stripe_plans",
    "stripe_publishable_key",
    "stripe_secret_key",
    "theme_session_secret",
    "threads",
    "tiktok",
    "timezone",
    "title",
    "transistor",
    "transistor_portal_button_text",
    "transistor_portal_description",
    "transistor_portal_enabled",
    "transistor_portal_heading",
    "transistor_portal_url_template",
    "twitter",
    "twitter_description",
    "twitter_image",
    "twitter_title",
    "unsplash",
    "version_notifications",
    "web_analytics",
    "youtube",
];

/// Whether Ghost itself defines `key`.
pub fn is_ghost(key: &str) -> bool {
    GHOST_KEYS.binary_search(&key).is_ok()
}

/// The table that holds `key`.
pub fn table_for(key: &str) -> &'static str {
    if is_ghost(key) {
        GHOST
    } else {
        SITE
    }
}

/// Both tables as one, minus secrets, with `settings`' columns in its order.
/// Use as a subquery: `SELECT … FROM ({READ_ALL}) s WHERE …`.
pub const READ_ALL: &str = "SELECT id, `group`, `key`, value, type, flags, created_at, updated_at FROM settings \
     UNION ALL SELECT id, `group`, `key`, value, type, flags, created_at, updated_at FROM site_settings \
     WHERE COALESCE(flags, '') <> 'SECRET'";

/// A tool's secret, by key. `None` when it has never been set.
pub async fn secret(pool: &Db, key: &str) -> Option<String> {
    sqlx::query_scalar::<_, crate::types::Text>("SELECT value FROM site_settings WHERE `key` = ? AND flags = 'SECRET'")
        .bind(key)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .map(|v| v.0)
}

/// Store a tool's secret, creating the row the first time.
pub async fn set_secret(pool: &Db, group: &str, key: &str, value: &str) -> Result<()> {
    let now = dates::now_db();
    let updated = sqlx::query("UPDATE site_settings SET value = ?, flags = 'SECRET', updated_at = ? WHERE `key` = ?")
        .bind(value)
        .bind(&now)
        .bind(key)
        .execute(pool)
        .await
        .map_err(crate::repos::dberr)?;
    if updated.rows_affected() == 0 {
        sqlx::query(
            "INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at) \
             VALUES (?, ?, ?, ?, 'string', 'SECRET', ?, ?)",
        )
        .bind(ids::new_id())
        .bind(group)
        .bind(key)
        .bind(value)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(crate::repos::dberr)?;
    }
    Ok(())
}

/// One setting's stored text, secret or not. For a tool's repo reading its
/// own keys; everything else reads through the settings cache.
pub async fn get(pool: &Db, key: &str) -> Option<String> {
    let sql = format!("SELECT value FROM {} WHERE `key` = ?", table_for(key));
    sqlx::query_scalar::<_, Option<crate::types::Text>>(&sql)
        .bind(key)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .flatten()
        .map(|v| v.0)
}

/// Write one ordinary (not secret) vuuut setting, creating its row under
/// `group` the first time. `typ` is the settings type: `string`, `boolean`,
/// `number` or `object`.
pub async fn put(pool: &Db, group: &str, key: &str, value: &str, typ: &str) -> Result<()> {
    let now = dates::now_db();
    let updated = sqlx::query("UPDATE site_settings SET value = ?, type = ?, updated_at = ? WHERE `key` = ?")
        .bind(value)
        .bind(typ)
        .bind(&now)
        .bind(key)
        .execute(pool)
        .await
        .map_err(crate::repos::dberr)?;
    if updated.rows_affected() == 0 {
        sqlx::query(
            "INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, NULL, ?, ?)",
        )
        .bind(ids::new_id())
        .bind(group)
        .bind(key)
        .bind(value)
        .bind(typ)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(crate::repos::dberr)?;
    }
    Ok(())
}

/// Remove vuuut settings outright (a tool forgetting a connection).
pub async fn remove(pool: &Db, keys: &[&str]) -> Result<()> {
    for key in keys {
        sqlx::query("DELETE FROM site_settings WHERE `key` = ?")
            .bind(key)
            .execute(pool)
            .await
            .map_err(crate::repos::dberr)?;
    }
    Ok(())
}

/// A tool's secret, made with `make` the first time it is asked for.
///
/// Two requests racing here agree: the insert only fills an empty slot (the
/// key is unique), and both then read whichever value landed first.
pub async fn secret_or_create(pool: &Db, group: &str, key: &str, make: impl FnOnce() -> String) -> String {
    if let Some(s) = secret(pool, key).await.filter(|s| !s.is_empty()) {
        return s;
    }
    let made = make();
    let now = dates::now_db();
    let _ = sqlx::query(&crate::dialect::sql_owned(
        "INSERT OR IGNORE INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at) VALUES (?, ?, ?, ?, 'string', 'SECRET', ?, ?)",
    ))
    .bind(ids::new_id())
    .bind(group)
    .bind(key)
    .bind(&made)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await;
    secret(pool, key).await.filter(|s| !s.is_empty()).unwrap_or(made)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_list_is_sorted_so_lookups_work() {
        assert!(GHOST_KEYS.windows(2).all(|w| w[0] < w[1]), "GHOST_KEYS must stay sorted");
        assert_eq!(GHOST_KEYS.len(), 129);
    }

    #[test]
    fn keys_route_to_their_table() {
        assert_eq!(table_for("title"), GHOST);
        assert_eq!(table_for("db_hash"), GHOST);
        assert_eq!(table_for("ecom_enabled"), SITE);
        assert_eq!(table_for("site_currency"), SITE);
    }
}
