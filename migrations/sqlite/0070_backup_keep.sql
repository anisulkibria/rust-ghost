-- ============================================================================
-- 0070_backup_keep.sql — how many backups are kept
-- ============================================================================
--
-- Until now always ten (vuuut_api::backups::MAX_BACKUPS); Backup & Migration
-- lets the site choose. Read by vuuut_api::backups::keep.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'backups','backup_keep','10','number',datetime('now'),datetime('now'));
