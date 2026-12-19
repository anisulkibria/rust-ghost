-- social: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE social_accounts (
  id              TEXT PRIMARY KEY,
  network         TEXT NOT NULL,
  name            TEXT NOT NULL DEFAULT '',
  credentials     TEXT NOT NULL,
  auto_share      INTEGER NOT NULL DEFAULT 0,
  template        TEXT NOT NULL DEFAULT '',
  status          TEXT NOT NULL DEFAULT 'untested',
  last_error      TEXT NOT NULL DEFAULT '',
  last_checked_at TEXT,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);

CREATE TABLE social_shares (
  id          TEXT PRIMARY KEY,
  account_id  TEXT NOT NULL,
  post_id     TEXT NOT NULL,
  body        TEXT NOT NULL,
  status      TEXT NOT NULL DEFAULT 'queued',
  trigger_kind TEXT NOT NULL DEFAULT 'manual',
  send_at     TEXT,
  sent_at     TEXT,
  remote_id   TEXT NOT NULL DEFAULT '',
  remote_url  TEXT NOT NULL DEFAULT '',
  error       TEXT NOT NULL DEFAULT '',
  attempts    INTEGER NOT NULL DEFAULT 0,
  created_by  TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL
);
CREATE INDEX social_shares_status_idx ON social_shares (status, send_at);
CREATE INDEX social_shares_post_idx ON social_shares (post_id);
CREATE INDEX social_shares_created_idx ON social_shares (created_at);
