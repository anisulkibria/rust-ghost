-- ecom: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE ecom_products (
  id                  TEXT PRIMARY KEY,
  handle              TEXT NOT NULL UNIQUE,
  title               TEXT NOT NULL,
  status              TEXT NOT NULL DEFAULT 'draft',
  description_lexical TEXT NOT NULL DEFAULT '',
  description_html    TEXT NOT NULL DEFAULT '',
  excerpt             TEXT NOT NULL DEFAULT '',
  vendor              TEXT NOT NULL DEFAULT '',
  product_type        TEXT NOT NULL DEFAULT '',
  tags                TEXT NOT NULL DEFAULT '',
  images              TEXT NOT NULL DEFAULT '[]',
  options             TEXT NOT NULL DEFAULT '[]',
  seo_title           TEXT NOT NULL DEFAULT '',
  seo_description     TEXT NOT NULL DEFAULT '',
  requires_shipping   INTEGER NOT NULL DEFAULT 1,
  taxable             INTEGER NOT NULL DEFAULT 1,
  featured            INTEGER NOT NULL DEFAULT 0,
  published_at        TEXT,
  created_at          TEXT NOT NULL,
  updated_at          TEXT NOT NULL
, download_limit INTEGER NOT NULL DEFAULT 0, download_days INTEGER NOT NULL DEFAULT 0, demo_url TEXT NOT NULL DEFAULT '', purchase_url TEXT NOT NULL DEFAULT '', polar_product TEXT NOT NULL DEFAULT '', gumroad_product TEXT NOT NULL DEFAULT '');
CREATE INDEX ecom_products_status_idx ON ecom_products (status, published_at);

CREATE TABLE ecom_variants (
  id               TEXT PRIMARY KEY,
  product_id       TEXT NOT NULL,
  title            TEXT NOT NULL DEFAULT 'Default Title',
  option1          TEXT NOT NULL DEFAULT '',
  option2          TEXT NOT NULL DEFAULT '',
  option3          TEXT NOT NULL DEFAULT '',
  sku              TEXT NOT NULL DEFAULT '',
  barcode          TEXT NOT NULL DEFAULT '',
  price_cents      INTEGER NOT NULL DEFAULT 0,
  compare_at_cents INTEGER NOT NULL DEFAULT 0,
  cost_cents       INTEGER NOT NULL DEFAULT 0,
  track_inventory  INTEGER NOT NULL DEFAULT 1,
  inventory        INTEGER NOT NULL DEFAULT 0,
  allow_backorder  INTEGER NOT NULL DEFAULT 0,
  weight_grams     INTEGER NOT NULL DEFAULT 0,
  image            TEXT NOT NULL DEFAULT '',
  position         INTEGER NOT NULL DEFAULT 0,
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL
);
CREATE INDEX ecom_variants_product_idx ON ecom_variants (product_id, position);

CREATE TABLE ecom_collections (
  id              TEXT PRIMARY KEY,
  handle          TEXT NOT NULL UNIQUE,
  title           TEXT NOT NULL,
  description     TEXT NOT NULL DEFAULT '',
  image           TEXT NOT NULL DEFAULT '',
  kind            TEXT NOT NULL DEFAULT 'manual',
  rules           TEXT NOT NULL DEFAULT '[]',
  match_all       INTEGER NOT NULL DEFAULT 1,
  sort            TEXT NOT NULL DEFAULT 'manual',
  published       INTEGER NOT NULL DEFAULT 1,
  seo_title       TEXT NOT NULL DEFAULT '',
  seo_description TEXT NOT NULL DEFAULT '',
  position        INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
, parent_id TEXT NOT NULL DEFAULT '');
CREATE INDEX ecom_collections_parent_idx ON ecom_collections (parent_id);

CREATE TABLE ecom_collection_products (
  collection_id TEXT NOT NULL,
  product_id    TEXT NOT NULL,
  position      INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (collection_id, product_id)
);
CREATE INDEX ecom_collection_products_product_idx ON ecom_collection_products (product_id);

CREATE TABLE ecom_customers (
  id                TEXT PRIMARY KEY,
  email             TEXT NOT NULL UNIQUE,
  first_name        TEXT NOT NULL DEFAULT '',
  last_name         TEXT NOT NULL DEFAULT '',
  phone             TEXT NOT NULL DEFAULT '',
  accepts_marketing INTEGER NOT NULL DEFAULT 0,
  note              TEXT NOT NULL DEFAULT '',
  tags              TEXT NOT NULL DEFAULT '',
  address           TEXT NOT NULL DEFAULT '{}',
  member_id         TEXT,
  created_at        TEXT NOT NULL,
  updated_at        TEXT NOT NULL
);

CREATE TABLE ecom_orders (
  id                 TEXT PRIMARY KEY,
  number             INTEGER NOT NULL UNIQUE,
  token              TEXT NOT NULL UNIQUE,
  customer_id        TEXT,
  email              TEXT NOT NULL DEFAULT '',
  phone              TEXT NOT NULL DEFAULT '',
  status             TEXT NOT NULL DEFAULT 'open',
  financial_status   TEXT NOT NULL DEFAULT 'pending',
  fulfillment_status TEXT NOT NULL DEFAULT 'unfulfilled',
  currency           TEXT NOT NULL DEFAULT 'USD',
  subtotal_cents     INTEGER NOT NULL DEFAULT 0,
  discount_cents     INTEGER NOT NULL DEFAULT 0,
  shipping_cents     INTEGER NOT NULL DEFAULT 0,
  tax_cents          INTEGER NOT NULL DEFAULT 0,
  total_cents        INTEGER NOT NULL DEFAULT 0,
  refunded_cents     INTEGER NOT NULL DEFAULT 0,
  tax_included       INTEGER NOT NULL DEFAULT 0,
  discount_code      TEXT NOT NULL DEFAULT '',
  shipping_method    TEXT NOT NULL DEFAULT '',
  shipping_address   TEXT NOT NULL DEFAULT '{}',
  payment_method     TEXT NOT NULL DEFAULT 'manual',
  payment_ref        TEXT NOT NULL DEFAULT '',
  note               TEXT NOT NULL DEFAULT '',
  staff_note         TEXT NOT NULL DEFAULT '',
  tracking_company   TEXT NOT NULL DEFAULT '',
  tracking_number    TEXT NOT NULL DEFAULT '',
  tracking_url       TEXT NOT NULL DEFAULT '',
  source             TEXT NOT NULL DEFAULT 'web',
  restocked          INTEGER NOT NULL DEFAULT 0,
  paid_at            TEXT,
  fulfilled_at       TEXT,
  cancelled_at       TEXT,
  created_at         TEXT NOT NULL,
  updated_at         TEXT NOT NULL
, hosted_provider TEXT NULL, hosted_product_id TEXT NULL, hosted_checkout_id TEXT NOT NULL DEFAULT '', hosted_checkout_url TEXT NOT NULL DEFAULT '', hosted_receipt_id TEXT NULL);
CREATE INDEX ecom_orders_created_idx ON ecom_orders (created_at);
CREATE INDEX ecom_orders_customer_idx ON ecom_orders (customer_id);
CREATE INDEX ecom_orders_email_idx ON ecom_orders (email);
CREATE UNIQUE INDEX ecom_orders_hosted_receipt ON ecom_orders (hosted_provider, hosted_receipt_id);

CREATE TABLE ecom_order_items (
  id            TEXT PRIMARY KEY,
  order_id      TEXT NOT NULL,
  product_id    TEXT,
  variant_id    TEXT,
  title         TEXT NOT NULL,
  variant_title TEXT NOT NULL DEFAULT '',
  sku           TEXT NOT NULL DEFAULT '',
  image         TEXT NOT NULL DEFAULT '',
  unit_cents    INTEGER NOT NULL DEFAULT 0,
  quantity      INTEGER NOT NULL DEFAULT 1,
  total_cents   INTEGER NOT NULL DEFAULT 0,
  requires_shipping INTEGER NOT NULL DEFAULT 1,
  position      INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX ecom_order_items_order_idx ON ecom_order_items (order_id, position);
CREATE INDEX ecom_order_items_product_idx ON ecom_order_items (product_id);

CREATE TABLE ecom_order_events (
  id         TEXT PRIMARY KEY,
  order_id   TEXT NOT NULL,
  kind       TEXT NOT NULL,
  message    TEXT NOT NULL,
  actor      TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE INDEX ecom_order_events_order_idx ON ecom_order_events (order_id, created_at);

CREATE TABLE ecom_discounts (
  id                 TEXT PRIMARY KEY,
  code               TEXT NOT NULL UNIQUE,
  kind               TEXT NOT NULL DEFAULT 'percent',
  value              INTEGER NOT NULL DEFAULT 0,
  min_subtotal_cents INTEGER NOT NULL DEFAULT 0,
  usage_limit        INTEGER NOT NULL DEFAULT 0,
  once_per_customer  INTEGER NOT NULL DEFAULT 0,
  used_count         INTEGER NOT NULL DEFAULT 0,
  active             INTEGER NOT NULL DEFAULT 1,
  starts_at          TEXT,
  ends_at            TEXT,
  created_at         TEXT NOT NULL,
  updated_at         TEXT NOT NULL
);

CREATE TABLE ecom_shipping_rates (
  id                 TEXT PRIMARY KEY,
  name               TEXT NOT NULL,
  price_cents        INTEGER NOT NULL DEFAULT 0,
  min_subtotal_cents INTEGER NOT NULL DEFAULT 0,
  max_subtotal_cents INTEGER NOT NULL DEFAULT 0,
  countries          TEXT NOT NULL DEFAULT '',
  position           INTEGER NOT NULL DEFAULT 0,
  created_at         TEXT NOT NULL,
  updated_at         TEXT NOT NULL
);

CREATE TABLE ecom_carts (
  id            TEXT PRIMARY KEY,
  email         TEXT NOT NULL DEFAULT '',
  items         TEXT NOT NULL DEFAULT '[]',
  discount_code TEXT NOT NULL DEFAULT '',
  order_id      TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX ecom_carts_updated_idx ON ecom_carts (updated_at);

CREATE TABLE ecom_files (
  id           TEXT PRIMARY KEY,
  product_id   TEXT NOT NULL,
  name         TEXT NOT NULL,
  filename     TEXT NOT NULL,
  stored_name       TEXT NOT NULL,
  size_bytes   INTEGER NOT NULL DEFAULT 0,
  content_type TEXT NOT NULL DEFAULT 'application/octet-stream',
  position     INTEGER NOT NULL DEFAULT 0,
  created_at   TEXT NOT NULL
);
CREATE INDEX ecom_files_product_idx ON ecom_files (product_id, position);

CREATE TABLE ecom_downloads (
  id               TEXT PRIMARY KEY,
  order_id         TEXT NOT NULL,
  order_item_id    TEXT NOT NULL UNIQUE,
  product_id       TEXT NOT NULL,
  title            TEXT NOT NULL,
  email            TEXT NOT NULL,
  member_id        TEXT,
  download_count   INTEGER NOT NULL DEFAULT 0,
  download_limit   INTEGER NOT NULL DEFAULT 0,
  expires_at       TEXT,
  revoked          INTEGER NOT NULL DEFAULT 0,
  last_download_at TEXT,
  created_at       TEXT NOT NULL
);
CREATE INDEX ecom_downloads_email_idx ON ecom_downloads (email, created_at);
CREATE INDEX ecom_downloads_order_idx ON ecom_downloads (order_id);

CREATE TABLE ecom_download_log (
  id         TEXT PRIMARY KEY,
  grant_id   TEXT NOT NULL,
  file_id    TEXT NOT NULL,
  member_id  TEXT,
  ip         TEXT NOT NULL DEFAULT '',
  user_agent TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE INDEX ecom_download_log_grant_idx ON ecom_download_log (grant_id, created_at);

CREATE TABLE ecom_invoices (
  order_id    TEXT PRIMARY KEY,
  seq         INTEGER NOT NULL UNIQUE,
  number      TEXT NOT NULL,
  issued_at   TEXT NOT NULL
);
