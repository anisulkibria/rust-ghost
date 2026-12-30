-- The apps' general pages at the top of the site: `/about/` and `/contact/`
-- rather than `/portfolio/about/` and `/portfolio/contact/`. One switch per
-- app; on, unless a site's address is partly another website's (see
-- `vuuut_core::top_pages`).
INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'portfolio', 'portfolio_top_pages', 'true', 'boolean', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'portfolio_top_pages');
INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'ims', 'ims_top_pages', 'true', 'boolean', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'ims_top_pages');
INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'properties', 'properties_top_pages', 'true', 'boolean', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'properties_top_pages');
INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'ecom', 'ecom_top_pages', 'true', 'boolean', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'ecom_top_pages');
