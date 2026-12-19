-- maps: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE maps (
  id             TEXT PRIMARY KEY,
  name           TEXT NOT NULL,
  slug           TEXT NOT NULL UNIQUE,
  status         TEXT NOT NULL DEFAULT 'active',
  style          TEXT NOT NULL DEFAULT '',
  height         INTEGER NOT NULL DEFAULT 420,
  zoom           INTEGER NOT NULL DEFAULT 0,
  center_lat     TEXT NOT NULL DEFAULT '',
  center_lng     TEXT NOT NULL DEFAULT '',
  source         TEXT NOT NULL DEFAULT 'places',
  source_filter  TEXT NOT NULL DEFAULT '',
  show_list      INTEGER NOT NULL DEFAULT 1,
  search         INTEGER NOT NULL DEFAULT 0,
  scroll_zoom    INTEGER NOT NULL DEFAULT 0,
  pin_tint       TEXT NOT NULL DEFAULT '',
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);

CREATE TABLE map_places (
  id           TEXT PRIMARY KEY,
  map_id       TEXT NOT NULL,
  title        TEXT NOT NULL,
  latitude     TEXT NOT NULL DEFAULT '',
  longitude    TEXT NOT NULL DEFAULT '',
  address      TEXT NOT NULL DEFAULT '',
  description  TEXT NOT NULL DEFAULT '',
  url          TEXT NOT NULL DEFAULT '',
  phone        TEXT NOT NULL DEFAULT '',
  image        TEXT NOT NULL DEFAULT '',
  tint         TEXT NOT NULL DEFAULT '',
  category     TEXT NOT NULL DEFAULT '',
  sort_order   INTEGER NOT NULL DEFAULT 0,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
, app TEXT NOT NULL DEFAULT '', item_id TEXT NOT NULL DEFAULT '');
CREATE INDEX map_places_map_idx ON map_places (map_id, sort_order);
CREATE INDEX map_places_item_idx ON map_places (app, item_id);
