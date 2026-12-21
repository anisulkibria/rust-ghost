-- E-commerce: the word under the store for its collections
-- (`/shop/collections/summer/` or, renamed, `/shop/categories/summer/`).
INSERT INTO site_settings (id, `group`, key, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'ecom', 'ecom_collections_path', 'collections', 'string', NULL, datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM site_settings WHERE key = 'ecom_collections_path');
