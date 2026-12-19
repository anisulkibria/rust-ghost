-- Vuuut is its own CMS: seeded settings stop pointing at Ghost's accounts
-- and CDN. Only rows still holding the old seed value change.
UPDATE settings SET value = '' WHERE `key` = 'cover_image' AND value = 'https://static.ghost.org/v5.0.0/images/publication-cover.jpg';
UPDATE settings SET value = '' WHERE `key` = 'facebook' AND value = 'ghost';
UPDATE settings SET value = '' WHERE `key` = 'twitter' AND value = '@ghost';
UPDATE settings SET value = 'Vuuut' WHERE `key` = 'slack_username' AND value = 'Ghost';
