-- ============================================================================
-- 0064_maintenance.sql — Tools → Maintenance & Coming soon
-- ============================================================================
--
-- The tool's settings, and the end of the Page Builder's own maintenance
-- switch (builder_maintenance / builder_maintenance_page), which it replaces.
-- The page it shows is a builder template of kind 'maintenance', so no table.
-- Off by default: closing a site is somebody's decision.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'maintenance','maintenance_mode','off','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_design','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_ends_at','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_auto_off','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_key','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_allow_paths','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_allow_ips','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_frame','full','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_retry_hours','1','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_title','','string',datetime('now'),datetime('now'));
DELETE FROM settings WHERE key IN ('builder_maintenance', 'builder_maintenance_page');
