-- reviews: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE reviews (
  id          TEXT PRIMARY KEY,
  subject     TEXT NOT NULL DEFAULT 'site',
  subject_id  TEXT NOT NULL DEFAULT '',
  member_id   TEXT NOT NULL DEFAULT '',
  author      TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  role        TEXT NOT NULL DEFAULT '',
  company     TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  rating      INTEGER NOT NULL DEFAULT 5,
  title       TEXT NOT NULL DEFAULT '',
  body        TEXT NOT NULL DEFAULT '',
  source      TEXT NOT NULL DEFAULT 'site',
  status      TEXT NOT NULL DEFAULT 'published',
  featured    INTEGER NOT NULL DEFAULT 0,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  reply       TEXT NOT NULL DEFAULT '',
  replied_at  TEXT NOT NULL DEFAULT '',
  ip_hash     TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX reviews_subject_idx ON reviews (subject, subject_id, status);
CREATE INDEX reviews_status_idx ON reviews (status, created_at);
