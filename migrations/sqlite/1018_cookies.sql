-- cookies: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE cookie_declarations (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  provider    TEXT NOT NULL DEFAULT '',
  category    TEXT NOT NULL DEFAULT 'necessary',
  duration    TEXT NOT NULL DEFAULT '',
  purpose     TEXT NOT NULL DEFAULT '',
  tracker_key TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE cookie_consents (
  id         TEXT PRIMARY KEY,
  consent_id TEXT NOT NULL,
  action     TEXT NOT NULL,
  categories TEXT NOT NULL,
  revision   INTEGER NOT NULL DEFAULT 1,
  gpc        INTEGER NOT NULL DEFAULT 0,
  page       TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE INDEX cookie_consents_created_idx ON cookie_consents (created_at);
CREATE INDEX cookie_consents_consent_idx ON cookie_consents (consent_id);
