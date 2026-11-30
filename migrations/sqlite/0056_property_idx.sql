-- ============================================================================
-- 0056_property_idx.sql — Tools → Properties: IDX (MLS listings on the site)
-- ============================================================================
--
-- IDX ("Internet Data Exchange") is how a broker shows the whole MLS — not
-- just their own listings — on their own site. Here a feed is a connection
-- to an MLS: the RESO Web API (OData, a bearer token from the MLS or its
-- vendor), or a JSON or CSV export at an address. Listings it brings in live
-- in `properties` beside the agency's own, marked `source = 'idx'`, and are
-- kept up to date by a scheduled sync; the MLS's rules travel with them:
-- "Listing courtesy of", the MLS's disclaimer and logo, and when the data
-- was last updated.
--
-- `properties`, new columns:
--   source          manual | idx
--   feed_id         the feed an IDX listing came from
--   listing_key     the feed's own key for it (RESO ListingKey), unique per feed
--   mls_number      the number buyers quote (RESO ListingId)
--   list_office, list_agent   who listed it — shown as "Listing courtesy of"
--   list_date       YYYY-MM-DD it came on the market (days on market)
--   mls_updated_at  the feed's ModificationTimestamp, for incremental syncs
--
-- `property_feeds`
--   kind            reso | json | csv
--   token           secret: the bearer token (RESO) — never shown back
--   resource        the OData resource, "Property" unless the MLS differs
--   odata_filter     an extra OData $filter (e.g. City eq 'Portland'), RESO only
--   office_id       only this office's listings (blank = the whole feed)
--   auto_publish    1 = new listings go live straight away
--   include_closed  1 = keep sold/leased listings (as Sold / Let)
--   sync_minutes    how often to sync; 0 = only when asked
--   status          active | paused
--   last_*          the last run, for the admin
-- `property_idx_runs` — one row per sync: what changed, or why it failed.
-- `property_saved_searches` — a member's saved search and how often to be
--   told about new matches: instant (hourly) | daily | weekly | off.
-- `property_alerts` — which listings a saved search has already sent.
-- `property_favorites` — a member's saved homes.
ALTER TABLE properties ADD COLUMN source TEXT NOT NULL DEFAULT 'manual';
ALTER TABLE properties ADD COLUMN feed_id TEXT;
ALTER TABLE properties ADD COLUMN listing_key TEXT NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN mls_number TEXT NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_office TEXT NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_agent TEXT NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_date TEXT NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN mls_updated_at TEXT NOT NULL DEFAULT '';
CREATE INDEX IF NOT EXISTS properties_feed_idx ON properties (feed_id, listing_key);
CREATE INDEX IF NOT EXISTS properties_source_idx ON properties (source, status);

CREATE TABLE IF NOT EXISTS property_feeds (
  id               TEXT PRIMARY KEY,
  name             TEXT NOT NULL,
  kind             TEXT NOT NULL DEFAULT 'reso',
  url              TEXT NOT NULL,
  token            TEXT NOT NULL DEFAULT '',
  resource         TEXT NOT NULL DEFAULT 'Property',
  odata_filter           TEXT NOT NULL DEFAULT '',
  office_id        TEXT NOT NULL DEFAULT '',
  mls_name         TEXT NOT NULL DEFAULT '',
  mls_logo         TEXT NOT NULL DEFAULT '',
  disclaimer       TEXT,
  auto_publish     INTEGER NOT NULL DEFAULT 1,
  include_closed   INTEGER NOT NULL DEFAULT 0,
  sync_minutes     INTEGER NOT NULL DEFAULT 360,
  status           TEXT NOT NULL DEFAULT 'active',
  last_sync_at     TEXT,
  last_full_at     TEXT,
  last_status      TEXT NOT NULL DEFAULT '',
  last_message     TEXT NOT NULL DEFAULT '',
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS property_idx_runs (
  id           TEXT PRIMARY KEY,
  feed_id      TEXT NOT NULL,
  full_sync    INTEGER NOT NULL DEFAULT 0,
  started_at   TEXT NOT NULL,
  finished_at  TEXT,
  added        INTEGER NOT NULL DEFAULT 0,
  updated      INTEGER NOT NULL DEFAULT 0,
  removed      INTEGER NOT NULL DEFAULT 0,
  skipped      INTEGER NOT NULL DEFAULT 0,
  status       TEXT NOT NULL DEFAULT 'running',
  message      TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS property_idx_runs_feed_idx ON property_idx_runs (feed_id, started_at);

CREATE TABLE IF NOT EXISTS property_saved_searches (
  id               TEXT PRIMARY KEY,
  member_id        TEXT NOT NULL,
  name             TEXT NOT NULL,
  query            TEXT NOT NULL DEFAULT '',
  frequency        TEXT NOT NULL DEFAULT 'daily',
  last_checked_at  TEXT,
  last_sent_at     TEXT,
  created_at       TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS property_saved_searches_member_idx ON property_saved_searches (member_id);

CREATE TABLE IF NOT EXISTS property_alerts (
  search_id    TEXT NOT NULL,
  property_id  TEXT NOT NULL,
  sent_at      TEXT NOT NULL,
  PRIMARY KEY (search_id, property_id)
);

CREATE TABLE IF NOT EXISTS property_favorites (
  member_id    TEXT NOT NULL,
  property_id  TEXT NOT NULL,
  created_at   TEXT NOT NULL,
  PRIMARY KEY (member_id, property_id)
);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'properties','properties_idx_registration','0','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_idx_alerts','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_map','true','boolean',datetime('now'),datetime('now'));
