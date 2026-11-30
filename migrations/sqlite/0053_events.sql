-- ============================================================================
-- 0053_events.sql — Tools → Event Management & Calendars
-- ============================================================================
--
-- What The Events Calendar, Eventbrite, Luma, Meetup, Modern Events Calendar
-- and Sugar Calendar share: calendars to file events in, venues, one-off and
-- repeating events, RSVPs or ticket types with a price and a stock, a
-- waitlist, attendees who are checked in at the door, and calendar feeds
-- people can subscribe to.
--
-- `event_calendars` — a calendar events are filed in (Workshops, Meetups…).
--   tint        the colour it is drawn in, one of vuuut_core::events::TINTS
--   public      0 = staff-only: its events are not listed and no feed
--
-- `event_venues` — a place events happen.
--   map_url     an http(s) link to a map; empty = built from the address
--
-- `events` — one event, or the first of a series.
--   starts_at, ends_at   UTC; for an all-day event, midnight-to-midnight in
--                        the event's time zone
--   timezone    IANA zone the times were entered in; empty = settings
--   recurrence  JSON vuuut_core::events::Recurrence
--               {"freq":"weekly","interval":1,"days":[0,2],"until":"2027-06-30",
--                "count":0}; empty = one-off
--   exdates     JSON ["2027-01-05", …] local dates skipped in a series
--   mode        in_person | online | hybrid
--   online_url  the joining link; shown only to confirmed attendees
--   registration none (just listed) | rsvp (free sign-up) | tickets |
--               external (a link to Eventbrite, Luma, Meetup…)
--   capacity    places per occurrence; 0 = unlimited
--   waitlist    when full, take names on a waitlist instead of refusing
--   approval    sign-ups wait for staff to confirm
--   max_per_order  places one person can take at once
--   reg_opens_at, reg_closes_at   UTC, optional
--   questions   JSON [{"label","kind","required"}] asked on the form
--   status      draft | published | cancelled | postponed
--   visibility  public | unlisted (by link only) | members (signed-in members)
--
-- `event_tickets` — a ticket type on an event that sells tickets.
--   quantity    places of this type per occurrence; 0 = up to capacity
--   sales_start, sales_end   UTC, optional
--
-- `event_registrations` — one person's sign-up (one or more places).
--   ref         short public reference (EV-7H2Q-9XKM)
--   token       secret for the attendee's own page
--   occurrence  UTC start of the occurrence they signed up for
--   status      awaiting_payment | pending | confirmed | waitlisted |
--               cancelled
--   payment_status  none | unpaid | paid | refunded
--   lines       JSON [{"ticket_id","name","quantity","price_cents"}] — what
--               was taken; ticket_id is the first line's, for filtering
--   checked_in  places checked in so far (0 … quantity)
--
-- Ships switched off: no public events pages until somebody turns them on.
CREATE TABLE IF NOT EXISTS event_calendars (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  description TEXT NOT NULL DEFAULT '',
  tint        TEXT NOT NULL DEFAULT 'blue',
  public      INTEGER NOT NULL DEFAULT 1,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS event_venues (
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
);

CREATE TABLE IF NOT EXISTS events (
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
CREATE INDEX IF NOT EXISTS events_time_idx ON events (status, starts_at);
CREATE INDEX IF NOT EXISTS events_calendar_idx ON events (calendar_id);

CREATE TABLE IF NOT EXISTS event_tickets (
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
CREATE INDEX IF NOT EXISTS event_tickets_event_idx ON event_tickets (event_id, sort_order);

CREATE TABLE IF NOT EXISTS event_registrations (
  id             TEXT PRIMARY KEY,
  ref            TEXT NOT NULL UNIQUE,
  token          TEXT NOT NULL UNIQUE,
  event_id       TEXT NOT NULL,
  occurrence     TEXT NOT NULL,
  ticket_id      TEXT,
  quantity       INTEGER NOT NULL DEFAULT 1,
  lines          TEXT NOT NULL DEFAULT '',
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
CREATE INDEX IF NOT EXISTS event_registrations_event_idx ON event_registrations (event_id, occurrence, status);
CREATE INDEX IF NOT EXISTS event_registrations_email_idx ON event_registrations (email);
CREATE INDEX IF NOT EXISTS event_registrations_created_idx ON event_registrations (created_at);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'events','events_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_base_path','events','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_timezone','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_currency','USD','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_default_view','list','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_week_start','1','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_show_past','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_reminder_hours','24','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_cancel_hours','2','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_require_phone','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_show_attendees','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_terms','','string',datetime('now'),datetime('now'));
