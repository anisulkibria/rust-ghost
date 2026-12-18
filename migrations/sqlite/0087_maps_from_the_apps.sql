-- 0087_maps_from_the_apps.sql — Maps & Places makes one map for each app
-- with located things (directory listings, properties, event venues) the
-- first time it is opened. This remembers which it has made, so a map
-- someone deletes is not made again.
INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'maps','maps_app_maps','','string',datetime('now'),datetime('now'));
