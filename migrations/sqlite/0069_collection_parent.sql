-- Store collections in two levels: a department (Kids) and the collections
-- under it (Girls 8Y–15Y). `parent_id` is the department's id, '' for a
-- top-level collection. One level only; the admin keeps it that way.
ALTER TABLE ecom_collections ADD COLUMN parent_id TEXT NOT NULL DEFAULT '';
CREATE INDEX IF NOT EXISTS ecom_collections_parent_idx ON ecom_collections (parent_id);
