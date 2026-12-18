-- ============================================================================
-- 0090_config_tables_to_settings.sql — table consolidation, phase 1b
-- ============================================================================
--
-- Five one-row config tables become rows of `site_settings`. Their
-- secrets are flagged SECRET, which keeps them out of the settings cache,
-- the Admin API's settings list and themes; each tool's repo reads them by
-- key through `vuuut_db::settings_store`. `click_connection` stays: its
-- triggers on core tables depend on its row lock.
--
-- See docs/table-consolidation.md.

-- Forms
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'forms', 'forms_notify_enabled', CASE WHEN notify_enabled <> 0 THEN 'true' ELSE 'false' END, 'boolean', NULL, datetime('now'), datetime('now') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'forms', 'forms_notify_emails', COALESCE(notify_emails, ''), 'string', NULL, datetime('now'), datetime('now') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'forms', 'forms_store_ip', CASE WHEN store_ip <> 0 THEN 'true' ELSE 'false' END, 'boolean', NULL, datetime('now'), datetime('now') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'forms', 'forms_retention_days', CAST(retention_days AS TEXT), 'number', NULL, datetime('now'), datetime('now') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'forms', 'forms_signing_secret', secret, 'string', 'SECRET', datetime('now'), datetime('now') FROM forms_config WHERE id = 1 AND secret <> '';

-- CRM: the pipeline and scoring table, one JSON document
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'crm', 'crm_config', data, 'object', NULL, datetime('now'), datetime('now') FROM crm_config WHERE id = 1 AND data IS NOT NULL AND data <> '';

-- Podcast: private-feed signing secret and listener-hash salt
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'podcast', 'podcast_feed_secret', secret, 'string', 'SECRET', datetime('now'), datetime('now') FROM podcast_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'podcast', 'podcast_listener_salt', salt, 'string', 'SECRET', datetime('now'), datetime('now') FROM podcast_config WHERE id = 1;

-- Portfolio: the secret that signs unlock cookies
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'portfolio', 'portfolio_unlock_secret', secret, 'string', 'SECRET', datetime('now'), datetime('now') FROM portfolio_config WHERE id = 1;

-- Caching: the CDN connection, only if one was made
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'caching', 'cdn_provider', provider, 'string', NULL, datetime('now'), datetime('now') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'caching', 'cdn_zone', zone, 'string', NULL, datetime('now'), datetime('now') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'caching', 'cdn_token', token, 'string', 'SECRET', datetime('now'), datetime('now') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'caching', 'cdn_last_purge', COALESCE(last_purge, ''), 'string', NULL, datetime('now'), datetime('now') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'caching', 'cdn_last_error', COALESCE(last_error, ''), 'string', NULL, datetime('now'), datetime('now') FROM cdn_config WHERE id = 'default';

DROP TABLE forms_config;
DROP TABLE crm_config;
DROP TABLE podcast_config;
DROP TABLE portfolio_config;
DROP TABLE cdn_config;
