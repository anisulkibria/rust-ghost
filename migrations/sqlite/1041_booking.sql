-- booking: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE booking_services (
  id                  TEXT PRIMARY KEY,
  slug                TEXT NOT NULL UNIQUE,
  name                TEXT NOT NULL,
  category_id         TEXT,
  summary             TEXT NOT NULL DEFAULT '',
  description         TEXT NOT NULL DEFAULT '',
  description_lexical TEXT NOT NULL DEFAULT '',
  description_html    TEXT NOT NULL DEFAULT '',
  image               TEXT NOT NULL DEFAULT '',
  tint                TEXT NOT NULL DEFAULT 'blue',
  duration_minutes    INTEGER NOT NULL DEFAULT 60,
  buffer_before       INTEGER NOT NULL DEFAULT 0,
  buffer_after        INTEGER NOT NULL DEFAULT 0,
  slot_interval       INTEGER NOT NULL DEFAULT 0,
  capacity            INTEGER NOT NULL DEFAULT 1,
  price_cents         INTEGER NOT NULL DEFAULT 0,
  payment             TEXT NOT NULL DEFAULT 'none',
  location_type       TEXT NOT NULL DEFAULT 'in_person',
  location            TEXT NOT NULL DEFAULT '',
  staff_mode          TEXT NOT NULL DEFAULT 'any',
  approval            INTEGER NOT NULL DEFAULT 0,
  min_notice          INTEGER NOT NULL DEFAULT 120,
  max_advance         INTEGER NOT NULL DEFAULT 60,
  external_url        TEXT NOT NULL DEFAULT '',
  questions           TEXT NOT NULL DEFAULT '',
  status              TEXT NOT NULL DEFAULT 'active',
  featured            INTEGER NOT NULL DEFAULT 0,
  seo_title           TEXT NOT NULL DEFAULT '',
  seo_description     TEXT NOT NULL DEFAULT '',
  sort_order          INTEGER NOT NULL DEFAULT 0,
  created_at          TEXT NOT NULL,
  updated_at          TEXT NOT NULL
, calendar_id TEXT NOT NULL DEFAULT '');
CREATE INDEX booking_services_status_idx ON booking_services (status, sort_order);

CREATE TABLE booking_service_staff (
  service_id  TEXT NOT NULL,
  staff_id    TEXT NOT NULL,
  PRIMARY KEY (service_id, staff_id)
);

CREATE TABLE booking_time_off (
  id          TEXT PRIMARY KEY,
  staff_id    TEXT,
  starts_at   TEXT NOT NULL,
  ends_at     TEXT NOT NULL,
  reason      TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL
);
CREATE INDEX booking_time_off_idx ON booking_time_off (starts_at, ends_at);

CREATE TABLE booking_bookings (
  id             TEXT PRIMARY KEY,
  ref            TEXT NOT NULL UNIQUE,
  token          TEXT NOT NULL UNIQUE,
  service_id     TEXT NOT NULL,
  staff_id       TEXT,
  starts_at      TEXT NOT NULL,
  ends_at        TEXT NOT NULL,
  seats          INTEGER NOT NULL DEFAULT 1,
  status         TEXT NOT NULL DEFAULT 'confirmed',
  name           TEXT NOT NULL,
  email          TEXT NOT NULL,
  phone          TEXT NOT NULL DEFAULT '',
  notes          TEXT NOT NULL DEFAULT '',
  answers        TEXT NOT NULL DEFAULT '',
  timezone       TEXT NOT NULL DEFAULT '',
  price_cents    INTEGER NOT NULL DEFAULT 0,
  payment_status TEXT NOT NULL DEFAULT 'none',
  payment_ref    TEXT NOT NULL DEFAULT '',
  member_id      TEXT,
  source         TEXT NOT NULL DEFAULT 'site',
  cancel_reason  TEXT NOT NULL DEFAULT '',
  internal_note  TEXT NOT NULL DEFAULT '',
  reminded_at    TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
, calendar_id TEXT NOT NULL DEFAULT '');
CREATE INDEX booking_bookings_time_idx ON booking_bookings (starts_at, status);
CREATE INDEX booking_bookings_staff_idx ON booking_bookings (staff_id, starts_at);
CREATE INDEX booking_bookings_email_idx ON booking_bookings (email);
CREATE INDEX booking_bookings_calendar_idx ON booking_bookings (calendar_id, starts_at);
