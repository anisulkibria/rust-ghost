-- 0088_demo_settings.sql — demo content records the settings it changes
-- (a mega menu put in place of the main menu, extra menus, theme settings,
-- the directory switched on…) so removing the demo puts them back. The
-- value before and after doesn't fit the 191-character fingerprint, so it
-- goes in its own column.
ALTER TABLE dummy_items ADD COLUMN detail MEDIUMTEXT NULL;
