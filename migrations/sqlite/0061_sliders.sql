-- ============================================================================
-- 0061_sliders.sql — Tools → Slider & Carousel
-- ============================================================================
--
-- One row per slider. Everything about it — kind, source, layout, motion,
-- navigation, style and the slides themselves — is one JSON document in
-- `data`, read and made safe by `vuuut_core::sliders::{parse, normalise}`.
-- Keeping it one document means a save is one write: a slider can never be
-- half old settings and half new slides.
--
--   name    what staff call it in the admin
--   slug    the handle themes use: {{slider "spring-sale"}}; unique
--   status  active (shown wherever it is placed) | draft (shows nothing)
--   kind    slider | carousel | ticker | gallery | coverflow — a copy of
--           data.kind, kept so the list can show it without parsing JSON
--   data    the document (TEXT here, MEDIUMTEXT on MySQL; read through
--           `types::Text`)
--
-- Posts and pages keep only a placeholder naming the slider
-- (<div class="kg-card kg-slider-card" data-slider="…">), so editing a
-- slider updates every page it is on, and deleting one removes it everywhere.

CREATE TABLE IF NOT EXISTS sliders (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  status      VARCHAR(16) NOT NULL DEFAULT 'active',
  kind        VARCHAR(16) NOT NULL DEFAULT 'slider',
  data        TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS sliders_updated ON sliders(updated_at);
