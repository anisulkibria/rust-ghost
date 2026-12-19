-- sliders: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE sliders (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  status      VARCHAR(16) NOT NULL DEFAULT 'active',
  kind        VARCHAR(16) NOT NULL DEFAULT 'slider',
  data        TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX sliders_updated ON sliders(updated_at);
