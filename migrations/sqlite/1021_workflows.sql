-- workflows: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE workflow_items (
  post_id     TEXT PRIMARY KEY,
  stage       TEXT NOT NULL,
  assignee_id TEXT,
  reviewer_id TEXT,
  due_on      TEXT,
  priority    TEXT NOT NULL DEFAULT 'normal',
  updated_at  TEXT NOT NULL
);
CREATE INDEX workflow_items_assignee_idx ON workflow_items (assignee_id);
CREATE INDEX workflow_items_due_idx ON workflow_items (due_on);

CREATE TABLE workflow_checks (
  post_id   TEXT NOT NULL,
  check_key TEXT NOT NULL,
  done_by   TEXT NOT NULL DEFAULT '',
  done_at   TEXT NOT NULL,
  PRIMARY KEY (post_id, check_key)
);

CREATE TABLE workflow_notes (
  id         TEXT PRIMARY KEY,
  post_id    TEXT NOT NULL,
  author_id  TEXT NOT NULL,
  body       TEXT NOT NULL,
  created_at TEXT NOT NULL
);
CREATE INDEX workflow_notes_post_idx ON workflow_notes (post_id, created_at);
