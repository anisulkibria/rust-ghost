-- events: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE event_venues (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  address     TEXT NOT NULL DEFAULT '',
  city        TEXT NOT NULL DEFAULT '',
  country     TEXT NOT NULL DEFAULT '',
  map_url     TEXT NOT NULL DEFAULT '',
  website     TEXT NOT NULL DEFAULT '',
  capacity    INTEGER NOT NULL DEFAULT 0,
  notes       TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
, latitude TEXT NOT NULL DEFAULT '', longitude TEXT NOT NULL DEFAULT '');

CREATE TABLE events (
  id                  TEXT PRIMARY KEY,
  slug                TEXT NOT NULL UNIQUE,
  title               TEXT NOT NULL,
  calendar_id         TEXT,
  venue_id            TEXT,
  summary             TEXT NOT NULL DEFAULT '',
  description         TEXT NOT NULL DEFAULT '',
  description_lexical TEXT NOT NULL DEFAULT '',
  description_html    TEXT NOT NULL DEFAULT '',
  image               TEXT NOT NULL DEFAULT '',
  starts_at           TEXT NOT NULL,
  ends_at             TEXT NOT NULL,
  all_day             INTEGER NOT NULL DEFAULT 0,
  timezone            TEXT NOT NULL DEFAULT '',
  recurrence          TEXT NOT NULL DEFAULT '',
  exdates             TEXT NOT NULL DEFAULT '',
  mode                TEXT NOT NULL DEFAULT 'in_person',
  location            TEXT NOT NULL DEFAULT '',
  online_url          TEXT NOT NULL DEFAULT '',
  registration        TEXT NOT NULL DEFAULT 'rsvp',
  external_url        TEXT NOT NULL DEFAULT '',
  capacity            INTEGER NOT NULL DEFAULT 0,
  waitlist            INTEGER NOT NULL DEFAULT 1,
  approval            INTEGER NOT NULL DEFAULT 0,
  max_per_order       INTEGER NOT NULL DEFAULT 4,
  reg_opens_at        TEXT,
  reg_closes_at       TEXT,
  questions           TEXT NOT NULL DEFAULT '',
  organizer_name      TEXT NOT NULL DEFAULT '',
  organizer_email     TEXT NOT NULL DEFAULT '',
  status              TEXT NOT NULL DEFAULT 'draft',
  visibility          TEXT NOT NULL DEFAULT 'public',
  featured            INTEGER NOT NULL DEFAULT 0,
  cancel_reason       TEXT NOT NULL DEFAULT '',
  seo_title           TEXT NOT NULL DEFAULT '',
  seo_description     TEXT NOT NULL DEFAULT '',
  created_at          TEXT NOT NULL,
  updated_at          TEXT NOT NULL
);
CREATE INDEX events_time_idx ON events (status, starts_at);
CREATE INDEX events_calendar_idx ON events (calendar_id);

CREATE TABLE event_tickets (
  id            TEXT PRIMARY KEY,
  event_id      TEXT NOT NULL,
  name          TEXT NOT NULL,
  description   TEXT NOT NULL DEFAULT '',
  price_cents   INTEGER NOT NULL DEFAULT 0,
  quantity      INTEGER NOT NULL DEFAULT 0,
  sales_start   TEXT,
  sales_end     TEXT,
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX event_tickets_event_idx ON event_tickets (event_id, sort_order);

CREATE TABLE event_registrations (
  id             TEXT PRIMARY KEY,
  ref            TEXT NOT NULL UNIQUE,
  token          TEXT NOT NULL UNIQUE,
  event_id       TEXT NOT NULL,
  occurrence     TEXT NOT NULL,
  ticket_id      TEXT,
  quantity       INTEGER NOT NULL DEFAULT 1,
  ticket_lines          TEXT NOT NULL DEFAULT '',
  status         TEXT NOT NULL DEFAULT 'confirmed',
  name           TEXT NOT NULL,
  email          TEXT NOT NULL,
  phone          TEXT NOT NULL DEFAULT '',
  answers        TEXT NOT NULL DEFAULT '',
  price_cents    INTEGER NOT NULL DEFAULT 0,
  payment_status TEXT NOT NULL DEFAULT 'none',
  payment_ref    TEXT NOT NULL DEFAULT '',
  member_id      TEXT,
  source         TEXT NOT NULL DEFAULT 'site',
  checked_in     INTEGER NOT NULL DEFAULT 0,
  checked_in_at  TEXT,
  internal_note  TEXT NOT NULL DEFAULT '',
  reminded_at    TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX event_registrations_event_idx ON event_registrations (event_id, occurrence, status);
CREATE INDEX event_registrations_email_idx ON event_registrations (email);
CREATE INDEX event_registrations_created_idx ON event_registrations (created_at);
