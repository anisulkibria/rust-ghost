-- analytics: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE page_views (
    id TEXT PRIMARY KEY NOT NULL,
    path TEXT(2000) NOT NULL,
    viewer TEXT(64) NOT NULL,
    created_at TEXT NOT NULL
, referrer TEXT(191), audience TEXT(20) NOT NULL DEFAULT 'public', device TEXT NOT NULL DEFAULT 'unknown', browser TEXT NOT NULL DEFAULT 'unknown', referrer_source TEXT(191), referrer_medium TEXT(191), utm_source TEXT(191), utm_medium TEXT(191), utm_campaign TEXT(191), country TEXT(2), utm_term TEXT, utm_content TEXT);
CREATE INDEX page_views_created_at_idx ON page_views (created_at);
CREATE INDEX page_views_viewer_idx ON page_views (viewer);
CREATE INDEX page_views_referrer_idx ON page_views (referrer);
CREATE INDEX page_views_realtime ON page_views(created_at,viewer);
CREATE INDEX page_views_country_idx ON page_views (country);
CREATE INDEX page_views_path_idx ON page_views (path, created_at);

CREATE TABLE tinybird_syncs (
    id TEXT PRIMARY KEY NOT NULL,
    table_name TEXT(191) NOT NULL UNIQUE,
    last_synced_updated_at TEXT NOT NULL,
    last_synced_id TEXT(24) NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE search_queries (
  id         TEXT PRIMARY KEY,
  query      TEXT NOT NULL,
  results    INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
CREATE INDEX search_queries_created_idx ON search_queries (created_at);
