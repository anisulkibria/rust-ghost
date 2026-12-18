-- ============================================================================
-- 0089_site_settings.sql (MySQL twin) — table consolidation, phase 1a
-- ============================================================================
--
-- `settings` keeps exactly the 129 keys Ghost 6.73 defines
-- (default-settings.json). Every key vuuut added moves, row for row with its
-- id, to `site_settings`, which has the same columns. Code routes by key
-- through `vuuut_db::settings_store`; readers see both tables as one.
--
-- From here on a migration that adds a vuuut setting inserts it into
-- `site_settings`, not `settings`.
--
-- See docs/table-consolidation.md.

CREATE TABLE IF NOT EXISTS site_settings (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `group` VARCHAR(50) NOT NULL DEFAULT 'core',
    `key` VARCHAR(50) NOT NULL UNIQUE,
    `value` MEDIUMTEXT ,
    `type` VARCHAR(50) NOT NULL DEFAULT 'string',
    `flags` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT INTO site_settings (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT `id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at` FROM settings
WHERE `key` NOT IN (
  'accent_color', 'active_theme', 'admin_session_secret', 'announcement_background', 'announcement_content', 'announcement_visibility',
  'blocked_email_domains', 'bluesky', 'body_font', 'codeinjection_foot', 'codeinjection_head', 'comments_enabled',
  'cover_image', 'db_hash', 'default_content_visibility', 'default_content_visibility_tiers', 'description', 'donations_currency',
  'donations_suggested_amount', 'editor_default_email_recipients', 'editor_default_email_recipients_filter', 'email_track_clicks', 'email_track_opens', 'email_verification_required',
  'explore_ping', 'explore_ping_growth', 'facebook', 'firstpromoter', 'firstpromoter_id', 'ghost_next_private_key',
  'ghost_previous_public_key', 'ghost_private_key', 'ghost_public_key', 'heading_font', 'icon', 'indexnow_api_key',
  'instagram', 'is_private', 'labs', 'last_mentions_report_email_timestamp', 'linkedin', 'llms_enabled',
  'locale', 'logo', 'machine_payments_amount', 'machine_payments_currency', 'machine_payments_deposit_address', 'machine_payments_enabled',
  'machine_payments_secret', 'machine_payments_stripe_profile_id', 'mailgun_api_key', 'mailgun_base_url', 'mailgun_domain', 'mastodon',
  'members_email_auth_secret', 'members_monthly_price_id', 'members_next_private_key', 'members_otc_secret', 'members_previous_public_key', 'members_private_key',
  'members_public_key', 'members_signup_access', 'members_stripe_webhook_id', 'members_stripe_webhook_secret', 'members_support_address', 'members_track_sources',
  'members_yearly_price_id', 'meta_description', 'meta_title', 'navigation', 'next_update_check', 'notifications',
  'og_description', 'og_image', 'og_title', 'outbound_link_tagging', 'password', 'pintura',
  'pintura_css_url', 'pintura_js_url', 'portal_account_gift_promotion', 'portal_button', 'portal_button_icon', 'portal_button_signup_text',
  'portal_button_style', 'portal_default_plan', 'portal_name', 'portal_plans', 'portal_products', 'portal_signup_checkbox_required',
  'portal_signup_gift_promotion', 'portal_signup_terms_html', 'public_hash', 'recommendations_enabled', 'require_email_mfa', 'secondary_navigation',
  'shared_views', 'site_uuid', 'slack_url', 'slack_username', 'social_web', 'stripe_billing_portal_configuration_id',
  'stripe_connect_account_id', 'stripe_connect_display_name', 'stripe_connect_livemode', 'stripe_connect_publishable_key', 'stripe_connect_secret_key', 'stripe_plans',
  'stripe_publishable_key', 'stripe_secret_key', 'theme_session_secret', 'threads', 'tiktok', 'timezone',
  'title', 'transistor', 'transistor_portal_button_text', 'transistor_portal_description', 'transistor_portal_enabled', 'transistor_portal_heading',
  'transistor_portal_url_template', 'twitter', 'twitter_description', 'twitter_image', 'twitter_title', 'unsplash',
  'version_notifications', 'web_analytics', 'youtube'
);

DELETE FROM settings WHERE `key` NOT IN (
  'accent_color', 'active_theme', 'admin_session_secret', 'announcement_background', 'announcement_content', 'announcement_visibility',
  'blocked_email_domains', 'bluesky', 'body_font', 'codeinjection_foot', 'codeinjection_head', 'comments_enabled',
  'cover_image', 'db_hash', 'default_content_visibility', 'default_content_visibility_tiers', 'description', 'donations_currency',
  'donations_suggested_amount', 'editor_default_email_recipients', 'editor_default_email_recipients_filter', 'email_track_clicks', 'email_track_opens', 'email_verification_required',
  'explore_ping', 'explore_ping_growth', 'facebook', 'firstpromoter', 'firstpromoter_id', 'ghost_next_private_key',
  'ghost_previous_public_key', 'ghost_private_key', 'ghost_public_key', 'heading_font', 'icon', 'indexnow_api_key',
  'instagram', 'is_private', 'labs', 'last_mentions_report_email_timestamp', 'linkedin', 'llms_enabled',
  'locale', 'logo', 'machine_payments_amount', 'machine_payments_currency', 'machine_payments_deposit_address', 'machine_payments_enabled',
  'machine_payments_secret', 'machine_payments_stripe_profile_id', 'mailgun_api_key', 'mailgun_base_url', 'mailgun_domain', 'mastodon',
  'members_email_auth_secret', 'members_monthly_price_id', 'members_next_private_key', 'members_otc_secret', 'members_previous_public_key', 'members_private_key',
  'members_public_key', 'members_signup_access', 'members_stripe_webhook_id', 'members_stripe_webhook_secret', 'members_support_address', 'members_track_sources',
  'members_yearly_price_id', 'meta_description', 'meta_title', 'navigation', 'next_update_check', 'notifications',
  'og_description', 'og_image', 'og_title', 'outbound_link_tagging', 'password', 'pintura',
  'pintura_css_url', 'pintura_js_url', 'portal_account_gift_promotion', 'portal_button', 'portal_button_icon', 'portal_button_signup_text',
  'portal_button_style', 'portal_default_plan', 'portal_name', 'portal_plans', 'portal_products', 'portal_signup_checkbox_required',
  'portal_signup_gift_promotion', 'portal_signup_terms_html', 'public_hash', 'recommendations_enabled', 'require_email_mfa', 'secondary_navigation',
  'shared_views', 'site_uuid', 'slack_url', 'slack_username', 'social_web', 'stripe_billing_portal_configuration_id',
  'stripe_connect_account_id', 'stripe_connect_display_name', 'stripe_connect_livemode', 'stripe_connect_publishable_key', 'stripe_connect_secret_key', 'stripe_plans',
  'stripe_publishable_key', 'stripe_secret_key', 'theme_session_secret', 'threads', 'tiktok', 'timezone',
  'title', 'transistor', 'transistor_portal_button_text', 'transistor_portal_description', 'transistor_portal_enabled', 'transistor_portal_heading',
  'transistor_portal_url_template', 'twitter', 'twitter_description', 'twitter_image', 'twitter_title', 'unsplash',
  'version_notifications', 'web_analytics', 'youtube'
);
