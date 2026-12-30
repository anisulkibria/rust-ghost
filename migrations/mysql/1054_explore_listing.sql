-- Settings → Sharing → Vuuut Explore: whether the public directory shows this
-- site. 'on', 'off', or empty while nobody has chosen.
INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'explore', 'explore_listing', '', 'string', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'explore_listing');
