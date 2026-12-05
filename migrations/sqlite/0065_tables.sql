-- ============================================================================
-- 0065_tables.sql — Tools → Tables
-- ============================================================================
--
-- One row per table. Columns, rows of cells, features, style and responsive
-- behaviour are one JSON document in `data`, read and made safe by
-- `vuuut_core::tables::{parse, normalise}`, so a save is one write.
--
--   name    what staff call it in the admin
--   slug    the handle themes use: {{table "price-list"}}; unique
--   status  active (shown wherever it is placed) | draft (shows nothing)
--   cols    how many columns, rows how many rows — copies kept so the list
--           can show them without parsing JSON
--   data    the document (TEXT here, MEDIUMTEXT on MySQL; read through `types::Text`)
--
-- The name is data_tables because TABLES is a MySQL keyword.
--
-- Posts and pages keep only a placeholder naming the table
-- (<div class="kg-card kg-table-card" data-table="…">), so editing a table
-- updates every page it is on, and deleting one removes it everywhere.

CREATE TABLE IF NOT EXISTS data_tables (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  status      VARCHAR(16) NOT NULL DEFAULT 'active',
  cols        INTEGER NOT NULL DEFAULT 0,
  rows_count  INTEGER NOT NULL DEFAULT 0,
  data        TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS data_tables_updated ON data_tables(updated_at);
