-- 0087_maps_from_the_apps.sql — the MySQL twin of sqlite/0087; the notes are there.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'maps','maps_app_maps','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());
