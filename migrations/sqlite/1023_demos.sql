-- demos: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE dummy_batches (
  id          TEXT PRIMARY KEY,
  label       TEXT NOT NULL,
  summary     TEXT NOT NULL,
  created_by  TEXT,
  created_at  TEXT NOT NULL
);

CREATE TABLE dummy_items (
  id          TEXT PRIMARY KEY,
  batch_id    TEXT NOT NULL,
  kind        TEXT NOT NULL,
  item_id     TEXT NOT NULL,
  fingerprint TEXT NOT NULL,
  created_at  TEXT NOT NULL
, detail TEXT);
CREATE INDEX dummy_items_batch_idx ON dummy_items (batch_id);
CREATE INDEX dummy_items_kind_idx ON dummy_items (kind, item_id);
