-- Tools → Navigations & Menus, two more settings (see the SQLite twin).
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'multilingual','navigation_locales_shared','[]','array',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'site','navigation_extra','[]','array',UTC_TIMESTAMP(),UTC_TIMESTAMP());
