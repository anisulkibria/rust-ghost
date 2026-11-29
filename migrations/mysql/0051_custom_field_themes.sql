-- 0051_custom_field_themes.sql — Tools → Custom fields: which themes use a
-- group (MySQL twin; see the SQLite file). '' means every theme.
ALTER TABLE custom_field_groups ADD COLUMN `themes` VARCHAR(1000) NOT NULL DEFAULT '';
