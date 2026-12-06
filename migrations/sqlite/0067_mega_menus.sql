-- ============================================================================
-- 0067_mega_menus.sql — Tools → Navigations & Menus → Mega menus
-- ============================================================================
--
-- One row per mega menu. Its items, panels, blocks and settings are one JSON
-- document in `data`, read and made safe by
-- `vuuut_core::megamenu::{parse, normalise}`, so a save is one write.
--
--   name    what staff call it in the admin
--   slug    the handle themes use: {{mega_menu "main"}}; unique
--   items   how many top-level items — kept so the list need not parse JSON
--   data    the document (TEXT here, MEDIUMTEXT on MySQL; read through `types::Text`)
--
-- `mega_menu_primary` names the menu (by id) that `{{navigation}}` draws in
-- place of the primary navigation; empty means the ordinary menu.

CREATE TABLE IF NOT EXISTS mega_menus (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  items       INTEGER NOT NULL DEFAULT 0,
  data        TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS mega_menus_updated ON mega_menus(updated_at);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'site','mega_menu_primary','','string',datetime('now'),datetime('now'));
