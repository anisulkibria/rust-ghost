-- 0066_network_address.sql — Social Networking's public pages move from
-- /community/ to /network/ by default. Only sites still on the old default
-- move; a chosen address is left alone. Old links redirect.
UPDATE settings SET value = 'network' WHERE `key` = 'community_base_path' AND (value = 'community' OR value = '' OR value IS NULL);
