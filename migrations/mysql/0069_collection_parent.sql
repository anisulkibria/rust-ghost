-- Store collections in two levels (see the SQLite twin).
ALTER TABLE ecom_collections ADD COLUMN parent_id VARCHAR(24) NOT NULL DEFAULT '';
CREATE INDEX ecom_collections_parent_idx ON ecom_collections (parent_id);
