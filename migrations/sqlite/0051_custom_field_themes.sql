-- ============================================================================
-- 0051_custom_field_themes.sql — Tools → Custom fields: which themes use a group
-- ============================================================================
--
-- `custom_field_groups.themes` — comma-separated theme folder names the group
--   is for; '' means every theme. While the active theme is not listed, the
--   group's panel is hidden in the editor. Values stay on the posts either
--   way, so switching back to the theme brings them straight back.
ALTER TABLE custom_field_groups ADD COLUMN themes TEXT NOT NULL DEFAULT '';
