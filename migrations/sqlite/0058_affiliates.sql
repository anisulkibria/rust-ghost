-- ============================================================================
-- 0058_affiliates.sql — Tools → Affiliate Marketing & Management
-- ============================================================================
--
-- What AffiliateWP (an affiliate programme) and Pretty Links /
-- ThirstyAffiliates (short, tracked links to other sites) have in common.
-- The rules for every column are `vuuut_core::affiliates`.
--
-- `affiliates` — a member of the site who promotes it for a commission.
--   member_id     the site member the affiliate signs in as (one each)
--   code          what goes in their links: /?ref=code
--   status        pending | active | inactive | rejected
--   rate_type     default | percentage | flat   (default = the programme's)
--   rate          hundredths of a percent, or cents, by rate_type
--
-- `affiliate_visits` — somebody arrived through an affiliate's link.
--   ip_hash       salted hash, never the address itself
--   referral_id   set when the visit turned into a referral
--
-- `affiliate_referrals` — something an affiliate is owed for.
--   kind          sale (a store order) | signup (a new member) |
--                 subscription (a referred member's payment) | manual
--   reference     the order, member or payment it is for; unique per kind,
--                 so a replayed webhook or a reloaded page cannot pay twice
--   status        pending (waiting for approval) | unpaid (approved, owed) |
--                 paid | rejected
--   amount_cents  what the customer paid; commission_cents what is owed
--
-- `affiliate_orders` — a store order placed by a referred visitor, held
--   until it is paid (then it becomes a referral) or never is.
-- `affiliate_payouts` — money sent to an affiliate, and the referrals it paid.
-- `affiliate_creatives` — banners and text the portal offers affiliates.
--
-- `affiliate_links` — cloaked links: /go/slug → somewhere else, counted.
--   redirect      301 | 302 | 307
--   forward_params pass the visitor's query string on
-- `affiliate_link_clicks` — clicks per link per day (one row each).
--
-- Ships switched off: no portal and no tracking until somebody turns it on.

CREATE TABLE IF NOT EXISTS affiliates (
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
CREATE INDEX IF NOT EXISTS affiliates_status_idx ON affiliates (status);

CREATE TABLE IF NOT EXISTS affiliate_visits (
  id           TEXT PRIMARY KEY,
  affiliate_id TEXT NOT NULL,
  url          TEXT NOT NULL DEFAULT '',
  referrer     TEXT NOT NULL DEFAULT '',
  campaign     TEXT NOT NULL DEFAULT '',
  ip_hash      TEXT NOT NULL DEFAULT '',
  referral_id  TEXT,
  created_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS affiliate_visits_affiliate_idx ON affiliate_visits (affiliate_id, created_at);
CREATE INDEX IF NOT EXISTS affiliate_visits_created_idx ON affiliate_visits (created_at);

CREATE TABLE IF NOT EXISTS affiliate_referrals (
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
CREATE INDEX IF NOT EXISTS affiliate_referrals_affiliate_idx ON affiliate_referrals (affiliate_id, status);
CREATE INDEX IF NOT EXISTS affiliate_referrals_status_idx ON affiliate_referrals (status, created_at);

CREATE TABLE IF NOT EXISTS affiliate_orders (
  order_id     TEXT PRIMARY KEY,
  affiliate_id TEXT NOT NULL,
  visit_id     TEXT,
  created_at   TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS affiliate_payouts (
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
CREATE INDEX IF NOT EXISTS affiliate_payouts_affiliate_idx ON affiliate_payouts (affiliate_id, created_at);

CREATE TABLE IF NOT EXISTS affiliate_creatives (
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

CREATE TABLE IF NOT EXISTS affiliate_links (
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

CREATE TABLE IF NOT EXISTS affiliate_link_clicks (
  link_id TEXT NOT NULL,
  day     TEXT NOT NULL,
  clicks  INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (link_id, day)
);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'affiliates','affiliates_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_terms','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_base_path','affiliates','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_param','ref','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_cookie_days','30','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_credit','last','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_rate_type','percentage','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_rate','20','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_signup_commission','0','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_recurring','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_auto_approve','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_auto_approve_referrals','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_min_payout','50','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_links_enabled','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_link_prefix','go','string',datetime('now'),datetime('now'));
