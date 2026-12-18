-- 0085_maps_in_apps.sql — Maps for every app's located things.
-- The MySQL twin of sqlite/0085; the notes are there.
ALTER TABLE map_places ADD COLUMN app VARCHAR(20) NOT NULL DEFAULT '';
ALTER TABLE map_places ADD COLUMN item_id VARCHAR(24) NOT NULL DEFAULT '';
CREATE INDEX map_places_item_idx ON map_places (app, item_id);
