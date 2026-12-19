-- properties: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE properties (
  id                   TEXT PRIMARY KEY,
  slug                 TEXT NOT NULL UNIQUE,
  title                TEXT NOT NULL,
  status               TEXT NOT NULL DEFAULT 'draft',
  purpose              TEXT NOT NULL DEFAULT 'sale',
  market               TEXT NOT NULL DEFAULT 'available',
  type_id              TEXT,
  agent_id             TEXT,
  reference            TEXT NOT NULL DEFAULT '',
  price_cents          INTEGER NOT NULL DEFAULT 0,
  price_poa            INTEGER NOT NULL DEFAULT 0,
  price_prefix         TEXT NOT NULL DEFAULT '',
  rent_period          TEXT NOT NULL DEFAULT '',
  deposit_cents        INTEGER NOT NULL DEFAULT 0,
  service_charge_cents INTEGER NOT NULL DEFAULT 0,
  tax_cents            INTEGER NOT NULL DEFAULT 0,
  summary              TEXT NOT NULL DEFAULT '',
  description          TEXT,
  description_lexical  TEXT,
  description_html     TEXT,
  image                TEXT NOT NULL DEFAULT '',
  gallery              TEXT,
  bedrooms             INTEGER NOT NULL DEFAULT 0,
  bathrooms            INTEGER NOT NULL DEFAULT 0,
  half_baths           INTEGER NOT NULL DEFAULT 0,
  rooms                INTEGER NOT NULL DEFAULT 0,
  parking              INTEGER NOT NULL DEFAULT 0,
  area                 INTEGER NOT NULL DEFAULT 0,
  lot_area             INTEGER NOT NULL DEFAULT 0,
  year_built           INTEGER NOT NULL DEFAULT 0,
  floors               INTEGER NOT NULL DEFAULT 0,
  energy_rating        TEXT NOT NULL DEFAULT '',
  available_from       TEXT NOT NULL DEFAULT '',
  address              TEXT NOT NULL DEFAULT '',
  neighborhood         TEXT NOT NULL DEFAULT '',
  city                 TEXT NOT NULL DEFAULT '',
  region               TEXT NOT NULL DEFAULT '',
  postal_code          TEXT NOT NULL DEFAULT '',
  country              TEXT NOT NULL DEFAULT '',
  latitude             TEXT NOT NULL DEFAULT '',
  longitude            TEXT NOT NULL DEFAULT '',
  hide_address         INTEGER NOT NULL DEFAULT 0,
  features             TEXT NOT NULL DEFAULT '',
  extra_features       TEXT,
  floor_plans          TEXT,
  open_houses          TEXT,
  video_url            TEXT NOT NULL DEFAULT '',
  tour_url             TEXT NOT NULL DEFAULT '',
  brochure_url         TEXT NOT NULL DEFAULT '',
  featured             INTEGER NOT NULL DEFAULT 0,
  keywords             TEXT NOT NULL DEFAULT '',
  seo_title            TEXT NOT NULL DEFAULT '',
  seo_description      TEXT NOT NULL DEFAULT '',
  views                INTEGER NOT NULL DEFAULT 0,
  enquiries            INTEGER NOT NULL DEFAULT 0,
  published_at         TEXT,
  closed_at            TEXT,
  created_at           TEXT NOT NULL,
  updated_at           TEXT NOT NULL
, source TEXT NOT NULL DEFAULT 'manual', feed_id TEXT, listing_key TEXT NOT NULL DEFAULT '', mls_number TEXT NOT NULL DEFAULT '', list_office TEXT NOT NULL DEFAULT '', list_agent TEXT NOT NULL DEFAULT '', list_date TEXT NOT NULL DEFAULT '', mls_updated_at TEXT NOT NULL DEFAULT '');
CREATE INDEX properties_status_idx ON properties (status, purpose, market);
CREATE INDEX properties_type_idx ON properties (type_id);
CREATE INDEX properties_agent_idx ON properties (agent_id);
CREATE INDEX properties_city_idx ON properties (city);
CREATE INDEX properties_price_idx ON properties (price_cents);
CREATE INDEX properties_feed_idx ON properties (feed_id, listing_key);
CREATE INDEX properties_source_idx ON properties (source, status);

CREATE TABLE property_enquiries (
  id             TEXT PRIMARY KEY,
  property_id    TEXT,
  agent_id       TEXT,
  kind           TEXT NOT NULL DEFAULT 'info',
  status         TEXT NOT NULL DEFAULT 'new',
  name           TEXT NOT NULL,
  email          TEXT NOT NULL,
  phone          TEXT NOT NULL DEFAULT '',
  message        TEXT,
  preferred_date TEXT NOT NULL DEFAULT '',
  preferred_time TEXT NOT NULL DEFAULT '',
  note           TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX property_enquiries_status_idx ON property_enquiries (status, created_at);
CREATE INDEX property_enquiries_property_idx ON property_enquiries (property_id);
CREATE INDEX property_enquiries_email_idx ON property_enquiries (email);

CREATE TABLE property_feeds (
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

CREATE TABLE property_idx_runs (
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
CREATE INDEX property_idx_runs_feed_idx ON property_idx_runs (feed_id, started_at);

CREATE TABLE property_saved_searches (
  id               TEXT PRIMARY KEY,
  member_id        TEXT NOT NULL,
  name             TEXT NOT NULL,
  query            TEXT NOT NULL DEFAULT '',
  frequency        TEXT NOT NULL DEFAULT 'daily',
  last_checked_at  TEXT,
  last_sent_at     TEXT,
  created_at       TEXT NOT NULL
);
CREATE INDEX property_saved_searches_member_idx ON property_saved_searches (member_id);

CREATE TABLE property_alerts (
  search_id    TEXT NOT NULL,
  property_id  TEXT NOT NULL,
  sent_at      TEXT NOT NULL,
  PRIMARY KEY (search_id, property_id)
);

CREATE TABLE property_favorites (
  member_id    TEXT NOT NULL,
  property_id  TEXT NOT NULL,
  created_at   TEXT NOT NULL,
  PRIMARY KEY (member_id, property_id)
);
