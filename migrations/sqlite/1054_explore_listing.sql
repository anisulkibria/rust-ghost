-- Settings → Sharing → Vuuut Explore: whether the public directory shows this
-- site. 'on', 'off', or empty while nobody has chosen.
INSERT INTO site_settings (id, `group`, key, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'explore', 'explore_listing', '', 'string', NULL, datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM site_settings WHERE key = 'explore_listing');
