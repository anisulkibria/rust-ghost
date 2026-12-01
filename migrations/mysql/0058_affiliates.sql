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
  id            VARCHAR(24) PRIMARY KEY,
  member_id     VARCHAR(24) NOT NULL UNIQUE,
  code          VARCHAR(64) NOT NULL UNIQUE,
  name          VARCHAR(120) NOT NULL,
  email         VARCHAR(191) NOT NULL,
  status        VARCHAR(20) NOT NULL DEFAULT 'pending',
  rate_type     VARCHAR(20) NOT NULL DEFAULT 'default',
  rate          BIGINT NOT NULL DEFAULT 0,
  payment_email VARCHAR(191) NOT NULL DEFAULT '',
  website       VARCHAR(500) NOT NULL DEFAULT '',
  promotion     MEDIUMTEXT NULL,
  notes         MEDIUMTEXT NULL,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX affiliates_status_idx (status)
);

CREATE TABLE IF NOT EXISTS affiliate_visits (
  id           VARCHAR(24) PRIMARY KEY,
  affiliate_id VARCHAR(24) NOT NULL,
  url          VARCHAR(500) NOT NULL DEFAULT '',
  referrer     VARCHAR(500) NOT NULL DEFAULT '',
  campaign     VARCHAR(100) NOT NULL DEFAULT '',
  ip_hash      VARCHAR(64) NOT NULL DEFAULT '',
  referral_id  VARCHAR(24) NULL,
  created_at   VARCHAR(32) NOT NULL,
  INDEX affiliate_visits_affiliate_idx (affiliate_id, created_at),
  INDEX affiliate_visits_created_idx (created_at)
);

CREATE TABLE IF NOT EXISTS affiliate_referrals (
  id               VARCHAR(24) PRIMARY KEY,
  affiliate_id     VARCHAR(24) NOT NULL,
  visit_id         VARCHAR(24) NULL,
  kind             VARCHAR(20) NOT NULL,
  reference        VARCHAR(191) NOT NULL,
  description      VARCHAR(300) NOT NULL DEFAULT '',
  amount_cents     BIGINT NOT NULL DEFAULT 0,
  commission_cents BIGINT NOT NULL DEFAULT 0,
  currency         VARCHAR(10) NOT NULL DEFAULT 'USD',
  status           VARCHAR(20) NOT NULL DEFAULT 'pending',
  payout_id        VARCHAR(24) NULL,
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL,
  UNIQUE KEY affiliate_referrals_ref (kind, reference),
  INDEX affiliate_referrals_affiliate_idx (affiliate_id, status),
  INDEX affiliate_referrals_status_idx (status, created_at)
);

CREATE TABLE IF NOT EXISTS affiliate_orders (
  order_id     VARCHAR(24) PRIMARY KEY,
  affiliate_id VARCHAR(24) NOT NULL,
  visit_id     VARCHAR(24) NULL,
  created_at   VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS affiliate_payouts (
  id           VARCHAR(24) PRIMARY KEY,
  affiliate_id VARCHAR(24) NOT NULL,
  amount_cents BIGINT NOT NULL,
  currency     VARCHAR(10) NOT NULL DEFAULT 'USD',
  method       VARCHAR(20) NOT NULL DEFAULT 'manual',
  reference    VARCHAR(191) NOT NULL DEFAULT '',
  note         VARCHAR(500) NOT NULL DEFAULT '',
  referrals    INT NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  INDEX affiliate_payouts_affiliate_idx (affiliate_id, created_at)
);

CREATE TABLE IF NOT EXISTS affiliate_creatives (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  kind        VARCHAR(20) NOT NULL DEFAULT 'image',
  image       VARCHAR(500) NOT NULL DEFAULT '',
  text        VARCHAR(1000) NOT NULL DEFAULT '',
  url         VARCHAR(500) NOT NULL DEFAULT '',
  status      VARCHAR(20) NOT NULL DEFAULT 'active',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS affiliate_links (
  id             VARCHAR(24) PRIMARY KEY,
  slug           VARCHAR(120) NOT NULL UNIQUE,
  title          VARCHAR(160) NOT NULL DEFAULT '',
  target_url     VARCHAR(1000) NOT NULL,
  redirect       INT NOT NULL DEFAULT 307,
  nofollow       SMALLINT NOT NULL DEFAULT 1,
  sponsored      SMALLINT NOT NULL DEFAULT 1,
  forward_params SMALLINT NOT NULL DEFAULT 0,
  category       VARCHAR(80) NOT NULL DEFAULT '',
  notes          VARCHAR(500) NOT NULL DEFAULT '',
  status         VARCHAR(20) NOT NULL DEFAULT 'active',
  clicks         BIGINT NOT NULL DEFAULT 0,
  last_click_at  VARCHAR(32) NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS affiliate_link_clicks (
  link_id VARCHAR(24) NOT NULL,
  day     VARCHAR(10) NOT NULL,
  clicks  BIGINT NOT NULL DEFAULT 0,
  PRIMARY KEY (link_id, day)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_terms','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_base_path','affiliates','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_param','ref','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_cookie_days','30','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_credit','last','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_rate_type','percentage','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_rate','20','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_signup_commission','0','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_recurring','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_auto_approve','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_auto_approve_referrals','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_min_payout','50','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_links_enabled','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_link_prefix','go','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());
