-- ads: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE ad_advertisers (
  id         TEXT PRIMARY KEY,
  name       TEXT NOT NULL,
  email      TEXT NOT NULL DEFAULT '',
  website    TEXT NOT NULL DEFAULT '',
  notes      TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE ads (
  id              TEXT PRIMARY KEY,
  advertiser_id   TEXT,
  name            TEXT NOT NULL,
  status          TEXT NOT NULL DEFAULT 'draft',
  kind            TEXT NOT NULL DEFAULT 'image',
  placement       TEXT NOT NULL DEFAULT 'post_bottom',
  paragraph       INTEGER NOT NULL DEFAULT 3,
  slot            TEXT NOT NULL DEFAULT '',
  image           TEXT NOT NULL DEFAULT '',
  link            TEXT NOT NULL DEFAULT '',
  alt             TEXT NOT NULL DEFAULT '',
  headline        TEXT NOT NULL DEFAULT '',
  body            TEXT NOT NULL DEFAULT '',
  cta             TEXT NOT NULL DEFAULT '',
  code            TEXT NOT NULL DEFAULT '',
  audience        TEXT NOT NULL DEFAULT 'everyone',
  device          TEXT NOT NULL DEFAULT 'all',
  targeting       TEXT NOT NULL DEFAULT 'everywhere',
  rules           TEXT NOT NULL DEFAULT '',
  weight          INTEGER NOT NULL DEFAULT 1,
  starts_at       TEXT,
  ends_at         TEXT,
  max_impressions INTEGER NOT NULL DEFAULT 0,
  max_clicks      INTEGER NOT NULL DEFAULT 0,
  cpm_cents       INTEGER NOT NULL DEFAULT 0,
  cpc_cents       INTEGER NOT NULL DEFAULT 0,
  impressions     INTEGER NOT NULL DEFAULT 0,
  clicks          INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);
CREATE INDEX ads_status_idx ON ads (status);
CREATE INDEX ads_advertiser_idx ON ads (advertiser_id);

CREATE TABLE ad_daily (
  ad_id       TEXT NOT NULL,
  day         TEXT NOT NULL,
  impressions INTEGER NOT NULL DEFAULT 0,
  clicks      INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (ad_id, day)
);
CREATE INDEX ad_daily_day_idx ON ad_daily (day);
