-- ============================================================================
-- 0085_maps_in_apps.sql — Tools → Maps for every app's located things
-- ============================================================================
--
-- Like tags: a directory listing, a property or an event venue is put on a
-- map from its editor — one that exists, or a new one named there. It is a
-- place on that map that points at the app's row instead of holding its own
-- position:
--   app      '' (a place of the map's own) | listings | properties | venues
--   item_id  the listing / property / venue id
-- Its pin is read from the app when the map is drawn, so it moves with the
-- listing and leaves the map while the listing is unpublished, has no
-- position, or (a property) hides its address. `title` keeps the name for the
-- admin's list.
ALTER TABLE map_places ADD COLUMN app TEXT NOT NULL DEFAULT '';
ALTER TABLE map_places ADD COLUMN item_id TEXT NOT NULL DEFAULT '';
CREATE INDEX IF NOT EXISTS map_places_item_idx ON map_places (app, item_id);
