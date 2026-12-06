-- Tools → Navigations & Menus, two more settings:
--   navigation_locales_shared  []  language codes that show the default
--                                  language's primary and secondary menus
--                                  instead of their own (which are kept).
--   navigation_extra           []  extra menus for every language:
--                                  [{name, slug, items}], reached by
--                                  {{navigation type="<slug>"}}.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'multilingual','navigation_locales_shared','[]','array',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'site','navigation_extra','[]','array',datetime('now'),datetime('now'));
