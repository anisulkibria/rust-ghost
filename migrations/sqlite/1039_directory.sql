-- directory: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE directory_listings (
  id              TEXT PRIMARY KEY,
  slug            TEXT NOT NULL UNIQUE,
  title           TEXT NOT NULL,
  kind            TEXT NOT NULL DEFAULT 'directory',
  status          TEXT NOT NULL DEFAULT 'pending',
  category_id     TEXT,
  summary         TEXT NOT NULL DEFAULT '',
  description     TEXT NOT NULL DEFAULT '',
  image           TEXT NOT NULL DEFAULT '',
  website         TEXT NOT NULL DEFAULT '',
  email           TEXT NOT NULL DEFAULT '',
  phone           TEXT NOT NULL DEFAULT '',
  address         TEXT NOT NULL DEFAULT '',
  location        TEXT NOT NULL DEFAULT '',
  price_cents     INTEGER NOT NULL DEFAULT 0,
  price_type      TEXT NOT NULL DEFAULT 'none',
  keywords        TEXT NOT NULL DEFAULT '',
  featured        INTEGER NOT NULL DEFAULT 0,
  submitter_name  TEXT NOT NULL DEFAULT '',
  submitter_email TEXT NOT NULL DEFAULT '',
  member_id       TEXT,
  reject_reason   TEXT NOT NULL DEFAULT '',
  views           INTEGER NOT NULL DEFAULT 0,
  contact_clicks  INTEGER NOT NULL DEFAULT 0,
  expires_at      TEXT,
  published_at    TEXT,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
, description_lexical TEXT NOT NULL DEFAULT '', description_html TEXT NOT NULL DEFAULT '', logo TEXT NOT NULL DEFAULT '', gallery TEXT NOT NULL DEFAULT '', region TEXT NOT NULL DEFAULT '', postal_code TEXT NOT NULL DEFAULT '', country TEXT NOT NULL DEFAULT '', latitude TEXT NOT NULL DEFAULT '', longitude TEXT NOT NULL DEFAULT '', booking_url TEXT NOT NULL DEFAULT '', video_url TEXT NOT NULL DEFAULT '', hours TEXT NOT NULL DEFAULT '', hours_note TEXT NOT NULL DEFAULT '', price_level INTEGER NOT NULL DEFAULT 0, amenities TEXT NOT NULL DEFAULT '', payments TEXT NOT NULL DEFAULT '', socials TEXT NOT NULL DEFAULT '', established TEXT NOT NULL DEFAULT '', seo_title TEXT NOT NULL DEFAULT '', seo_description TEXT NOT NULL DEFAULT '');
CREATE INDEX directory_listings_status_idx ON directory_listings (status, published_at);
CREATE INDEX directory_listings_category_idx ON directory_listings (category_id);
CREATE INDEX directory_listings_submitter_idx ON directory_listings (submitter_email, created_at);
