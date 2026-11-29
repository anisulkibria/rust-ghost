-- ============================================================================
-- 0050_custom_fields.sql — Tools → Custom fields
-- ============================================================================
--
-- Named values on the posts and pages a site already has, instead of a new
-- content type (rules: `vuuut_core::custom_fields`).
--
-- `posts.custom_fields` — the post's values, one JSON object keyed by field
--   key, typed by field (number, boolean, array of strings, string). NULL or
--   absent reads as `{}`. Kept on the post row so every reader of a post —
--   themes, `{{#get}}`, the Content API, previews, exports — has them with no
--   extra query. Values of keys no group defines any more are kept.
--
-- `custom_field_groups` — the definitions.
--   `location`   post | page | both.
--   `tag`        a tag slug: shown only on posts with that tag; '' = always.
--   `fields`     JSON array of field definitions, in order.
--   `active`     0 hides the group in the editor; values stay on the posts.
--   `source`     the theme a group was added from ('' = made here).
ALTER TABLE posts ADD COLUMN custom_fields TEXT;

CREATE TABLE IF NOT EXISTS custom_field_groups (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  location    TEXT NOT NULL DEFAULT 'post',
  tag         TEXT NOT NULL DEFAULT '',
  fields      TEXT NOT NULL DEFAULT '[]',
  active      INTEGER NOT NULL DEFAULT 1,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  source      TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
