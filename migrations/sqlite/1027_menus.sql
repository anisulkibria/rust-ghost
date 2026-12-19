-- menus: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE mega_menus (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  items       INTEGER NOT NULL DEFAULT 0,
  data        TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX mega_menus_updated ON mega_menus(updated_at);
