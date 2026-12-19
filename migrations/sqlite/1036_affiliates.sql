-- affiliates: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE affiliates (
  id            TEXT PRIMARY KEY,
  member_id     TEXT NOT NULL UNIQUE,
  code          TEXT NOT NULL UNIQUE,
  name          TEXT NOT NULL,
  email         TEXT NOT NULL,
  status        TEXT NOT NULL DEFAULT 'pending',
  rate_type     TEXT NOT NULL DEFAULT 'default',
  rate          INTEGER NOT NULL DEFAULT 0,
  payment_email TEXT NOT NULL DEFAULT '',
  website       TEXT NOT NULL DEFAULT '',
  promotion     TEXT,
  notes         TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX affiliates_status_idx ON affiliates (status);

CREATE TABLE affiliate_visits (
  id           TEXT PRIMARY KEY,
  affiliate_id TEXT NOT NULL,
  url          TEXT NOT NULL DEFAULT '',
  referrer     TEXT NOT NULL DEFAULT '',
  campaign     TEXT NOT NULL DEFAULT '',
  ip_hash      TEXT NOT NULL DEFAULT '',
  referral_id  TEXT,
  created_at   TEXT NOT NULL
);
CREATE INDEX affiliate_visits_affiliate_idx ON affiliate_visits (affiliate_id, created_at);
CREATE INDEX affiliate_visits_created_idx ON affiliate_visits (created_at);

CREATE TABLE affiliate_referrals (
  id               TEXT PRIMARY KEY,
  affiliate_id     TEXT NOT NULL,
  visit_id         TEXT,
  kind             TEXT NOT NULL,
  reference        TEXT NOT NULL,
  description      TEXT NOT NULL DEFAULT '',
  amount_cents     INTEGER NOT NULL DEFAULT 0,
  commission_cents INTEGER NOT NULL DEFAULT 0,
  currency         TEXT NOT NULL DEFAULT 'USD',
  status           TEXT NOT NULL DEFAULT 'pending',
  payout_id        TEXT,
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL,
  UNIQUE (kind, reference)
);
CREATE INDEX affiliate_referrals_affiliate_idx ON affiliate_referrals (affiliate_id, status);
CREATE INDEX affiliate_referrals_status_idx ON affiliate_referrals (status, created_at);

CREATE TABLE affiliate_orders (
  order_id     TEXT PRIMARY KEY,
  affiliate_id TEXT NOT NULL,
  visit_id     TEXT,
  created_at   TEXT NOT NULL
);

CREATE TABLE affiliate_payouts (
  id           TEXT PRIMARY KEY,
  affiliate_id TEXT NOT NULL,
  amount_cents INTEGER NOT NULL,
  currency     TEXT NOT NULL DEFAULT 'USD',
  method       TEXT NOT NULL DEFAULT 'manual',
  reference    TEXT NOT NULL DEFAULT '',
  note         TEXT NOT NULL DEFAULT '',
  referrals    INTEGER NOT NULL DEFAULT 0,
  created_at   TEXT NOT NULL
);
CREATE INDEX affiliate_payouts_affiliate_idx ON affiliate_payouts (affiliate_id, created_at);

CREATE TABLE affiliate_creatives (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  kind        TEXT NOT NULL DEFAULT 'image',
  image       TEXT NOT NULL DEFAULT '',
  text        TEXT NOT NULL DEFAULT '',
  url         TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'active',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE affiliate_links (
  id             TEXT PRIMARY KEY,
  slug           TEXT NOT NULL UNIQUE,
  title          TEXT NOT NULL DEFAULT '',
  target_url     TEXT NOT NULL,
  redirect       INTEGER NOT NULL DEFAULT 307,
  nofollow       INTEGER NOT NULL DEFAULT 1,
  sponsored      INTEGER NOT NULL DEFAULT 1,
  forward_params INTEGER NOT NULL DEFAULT 0,
  category       TEXT NOT NULL DEFAULT '',
  notes          TEXT NOT NULL DEFAULT '',
  status         TEXT NOT NULL DEFAULT 'active',
  clicks         INTEGER NOT NULL DEFAULT 0,
  last_click_at  TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);

CREATE TABLE affiliate_link_clicks (
  link_id TEXT NOT NULL,
  day     TEXT NOT NULL,
  clicks  INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (link_id, day)
);
