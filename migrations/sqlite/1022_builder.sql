-- builder: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE builder_layouts (
  post_id     TEXT PRIMARY KEY REFERENCES posts(id) ON DELETE CASCADE,
  data        TEXT NOT NULL,
  html        TEXT NOT NULL,
  active      INTEGER NOT NULL DEFAULT 1,
  updated_by  TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE builder_revisions (
  id          TEXT PRIMARY KEY,
  post_id     TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
  data        TEXT NOT NULL,
  created_by  TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL
);
CREATE INDEX builder_revisions_post_idx ON builder_revisions (post_id, created_at);

CREATE TABLE builder_templates (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  kind        TEXT NOT NULL DEFAULT 'section',
  data        TEXT NOT NULL,
  created_by  TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
, options TEXT NOT NULL DEFAULT '{}', active INTEGER NOT NULL DEFAULT 0, html TEXT NOT NULL DEFAULT '');
CREATE INDEX builder_templates_kind_idx ON builder_templates (kind, active);
