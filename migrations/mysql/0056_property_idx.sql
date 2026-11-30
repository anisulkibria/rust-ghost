-- 0056_property_idx.sql — Tools → Properties: IDX (MySQL; written by hand
-- from migrations/sqlite/0056_property_idx.sql, which documents the tables).
ALTER TABLE properties ADD COLUMN source VARCHAR(20) NOT NULL DEFAULT 'manual';
ALTER TABLE properties ADD COLUMN feed_id VARCHAR(24) NULL;
ALTER TABLE properties ADD COLUMN listing_key VARCHAR(120) NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN mls_number VARCHAR(60) NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_office VARCHAR(191) NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_agent VARCHAR(191) NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_date VARCHAR(32) NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN mls_updated_at VARCHAR(40) NOT NULL DEFAULT '';
CREATE INDEX properties_feed_idx ON properties (feed_id, listing_key);
CREATE INDEX properties_source_idx ON properties (source, status);

CREATE TABLE IF NOT EXISTS property_feeds (
  id               VARCHAR(24) PRIMARY KEY,
  name             VARCHAR(191) NOT NULL,
  kind             VARCHAR(20) NOT NULL DEFAULT 'reso',
  url              VARCHAR(500) NOT NULL,
  token            VARCHAR(2000) NOT NULL DEFAULT '',
  resource         VARCHAR(60) NOT NULL DEFAULT 'Property',
  odata_filter           VARCHAR(1000) NOT NULL DEFAULT '',
  office_id        VARCHAR(60) NOT NULL DEFAULT '',
  mls_name         VARCHAR(191) NOT NULL DEFAULT '',
  mls_logo         VARCHAR(500) NOT NULL DEFAULT '',
  disclaimer       MEDIUMTEXT NULL,
  auto_publish     SMALLINT NOT NULL DEFAULT 1,
  include_closed   SMALLINT NOT NULL DEFAULT 0,
  sync_minutes     BIGINT NOT NULL DEFAULT 360,
  status           VARCHAR(20) NOT NULL DEFAULT 'active',
  last_sync_at     VARCHAR(32) NULL,
  last_full_at     VARCHAR(32) NULL,
  last_status      VARCHAR(20) NOT NULL DEFAULT '',
  last_message     VARCHAR(1000) NOT NULL DEFAULT '',
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS property_idx_runs (
  id           VARCHAR(24) PRIMARY KEY,
  feed_id      VARCHAR(24) NOT NULL,
  full_sync    SMALLINT NOT NULL DEFAULT 0,
  started_at   VARCHAR(32) NOT NULL,
  finished_at  VARCHAR(32) NULL,
  added        BIGINT NOT NULL DEFAULT 0,
  updated      BIGINT NOT NULL DEFAULT 0,
  removed      BIGINT NOT NULL DEFAULT 0,
  skipped      BIGINT NOT NULL DEFAULT 0,
  status       VARCHAR(20) NOT NULL DEFAULT 'running',
  message      VARCHAR(1000) NOT NULL DEFAULT '',
  INDEX property_idx_runs_feed_idx (feed_id, started_at)
);

CREATE TABLE IF NOT EXISTS property_saved_searches (
  id               VARCHAR(24) PRIMARY KEY,
  member_id        VARCHAR(24) NOT NULL,
  name             VARCHAR(191) NOT NULL,
  query            VARCHAR(1000) NOT NULL DEFAULT '',
  frequency        VARCHAR(20) NOT NULL DEFAULT 'daily',
  last_checked_at  VARCHAR(32) NULL,
  last_sent_at     VARCHAR(32) NULL,
  created_at       VARCHAR(32) NOT NULL,
  INDEX property_saved_searches_member_idx (member_id)
);

CREATE TABLE IF NOT EXISTS property_alerts (
  search_id    VARCHAR(24) NOT NULL,
  property_id  VARCHAR(24) NOT NULL,
  sent_at      VARCHAR(32) NOT NULL,
  PRIMARY KEY (search_id, property_id)
);

CREATE TABLE IF NOT EXISTS property_favorites (
  member_id    VARCHAR(24) NOT NULL,
  property_id  VARCHAR(24) NOT NULL,
  created_at   VARCHAR(32) NOT NULL,
  PRIMARY KEY (member_id, property_id)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'properties','properties_idx_registration','0','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_idx_alerts','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_map','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());
