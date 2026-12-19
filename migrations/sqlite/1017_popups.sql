-- popups: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE popups (
  id              TEXT PRIMARY KEY,
  name            TEXT NOT NULL,
  status          TEXT NOT NULL DEFAULT 'draft',   -- draft | live
  kind            TEXT NOT NULL DEFAULT 'modal',   -- modal | slide_in | bar
  heading         TEXT NOT NULL DEFAULT '',
  body            TEXT NOT NULL DEFAULT '',
  button_label    TEXT NOT NULL DEFAULT '',
  button_url      TEXT NOT NULL DEFAULT '',        -- blank when it captures an address
  success_message TEXT NOT NULL DEFAULT '',
  capture_email   INTEGER NOT NULL DEFAULT 1,
  capture_name    INTEGER NOT NULL DEFAULT 0,
  trigger_kind    TEXT NOT NULL DEFAULT 'delay',   -- delay | scroll | exit
  trigger_value   INTEGER NOT NULL DEFAULT 5,
  frequency       TEXT NOT NULL DEFAULT 'once',    -- once | days | always
  frequency_days  INTEGER NOT NULL DEFAULT 0,
  audience        TEXT NOT NULL DEFAULT 'logged_out',
  targeting       TEXT NOT NULL DEFAULT 'everywhere',
  paths           TEXT NOT NULL DEFAULT '',        -- one prefix per line
  starts_at       TEXT,
  ends_at         TEXT,
  impressions     INTEGER NOT NULL DEFAULT 0,
  submissions     INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
, surface TEXT NOT NULL DEFAULT 'any');
CREATE INDEX popups_status_idx ON popups (status);

CREATE TABLE popup_leads (
  id         TEXT PRIMARY KEY,
  popup_id   TEXT NOT NULL,
  email      TEXT NOT NULL,
  name       TEXT NOT NULL DEFAULT '',
  source_url TEXT NOT NULL DEFAULT '',
  member_id  TEXT,
  created_at TEXT NOT NULL
);
CREATE INDEX popup_leads_popup_idx ON popup_leads (popup_id, created_at);
CREATE INDEX popup_leads_email_idx ON popup_leads (popup_id, email);
