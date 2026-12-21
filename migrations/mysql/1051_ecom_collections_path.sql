-- E-commerce: the word under the store for its collections
-- (`/shop/collections/summer/` or, renamed, `/shop/categories/summer/`).
INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'ecom', 'ecom_collections_path', 'collections', 'string', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'ecom_collections_path');
