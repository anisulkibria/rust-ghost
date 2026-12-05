-- ============================================================================
-- 0062_images_webp.sql — Settings → Images → Convert uploads to WebP
-- ============================================================================
--
-- The row `SettingsCache::set` UPDATEs. OFF: it changes the format, and so
-- the file name, of what people upload — a decision somebody makes, not
-- something an upgrade does to them. It only acts with images_optimize on.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'images','images_webp','false','boolean',datetime('now'),datetime('now'));
