-- calendars: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE calendars (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  slug          TEXT NOT NULL UNIQUE,
  description   TEXT NOT NULL DEFAULT '',
  tint          TEXT NOT NULL DEFAULT 'blue',
  public        INTEGER NOT NULL DEFAULT 1,
  default_view  TEXT NOT NULL DEFAULT 'month',
  week_start    INTEGER NOT NULL DEFAULT 1,
  events        INTEGER NOT NULL DEFAULT 0,
  app           TEXT NOT NULL DEFAULT '',
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE calendar_entries (
  id           TEXT PRIMARY KEY,
  calendar_id  TEXT NOT NULL,
  title        TEXT NOT NULL,
  kind         TEXT NOT NULL DEFAULT 'event',
  starts_on    TEXT NOT NULL,
  ends_on      TEXT NOT NULL DEFAULT '',
  start_time   TEXT NOT NULL DEFAULT '',
  end_time     TEXT NOT NULL DEFAULT '',
  location     TEXT NOT NULL DEFAULT '',
  url          TEXT NOT NULL DEFAULT '',
  summary      TEXT NOT NULL DEFAULT '',
  recur        TEXT NOT NULL DEFAULT 'none',
  recur_until  TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
, recurrence TEXT NOT NULL DEFAULT '', exdates TEXT NOT NULL DEFAULT '', timezone TEXT NOT NULL DEFAULT '');
CREATE INDEX calendar_entries_cal_idx ON calendar_entries (calendar_id, starts_on);
