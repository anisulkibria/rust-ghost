-- ============================================================================
-- 0062_images_webp.sql — Settings → Images → Convert uploads to WebP
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0062_images_webp.sql.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'images','images_webp','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());
