-- ============================================================================
-- 0064_maintenance.sql — Tools → Maintenance & Coming soon
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0064_maintenance.sql.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_mode','off','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_design','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_ends_at','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_auto_off','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_key','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_allow_paths','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_allow_ips','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_frame','full','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_retry_hours','1','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());
DELETE FROM settings WHERE `key` IN ('builder_maintenance', 'builder_maintenance_page');
