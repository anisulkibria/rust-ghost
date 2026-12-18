-- Step 2.18 (docs/table-consolidation.md): the four built-in integrations
-- carry Vuuut's name. Code finds them by slug
-- (repos::integrations::BUILTIN_RENAMES does the same after a restore).
UPDATE integrations SET slug = 'vuuut-internal-frontend', name = 'Vuuut Internal Frontend' WHERE slug = 'ghost-internal-frontend';
UPDATE integrations SET slug = 'vuuut-core-content', name = 'Vuuut Core Content API' WHERE slug = 'ghost-core-content';
UPDATE integrations SET slug = 'vuuut-scheduler', name = 'Vuuut Scheduler' WHERE slug = 'ghost-scheduler';
UPDATE integrations SET slug = 'vuuut-backup', name = 'Vuuut Backup' WHERE slug = 'ghost-backup';
