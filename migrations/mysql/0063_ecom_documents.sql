-- ============================================================================
-- 0063_ecom_documents.sql — Store → Invoices & packing slips
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0063_ecom_documents.sql.
--
-- ecom_invoices: one row per order that has had an invoice made. The number
-- is its own gap-free sequence (`seq`, unique, so two invoices made at the
-- same instant cannot share one), spelled out once in `number` with the
-- prefix in force when it was issued, and never changed after. Not a column
-- on ecom_orders: most orders never need one, and an order's own insert stays
-- as it was.
--
-- The settings rows exist so `SettingsCache::set` has something to UPDATE;
-- their values are the ones vuuut_core::ecom_docs reads as defaults.
CREATE TABLE IF NOT EXISTS ecom_invoices (
  order_id    VARCHAR(24) NOT NULL PRIMARY KEY,
  seq         BIGINT NOT NULL,
  number      VARCHAR(80) NOT NULL,
  issued_at   VARCHAR(32) NOT NULL,
  UNIQUE KEY ecom_invoices_seq (seq)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_company','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_address','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_tax_label','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_tax_id','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_contact','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_logo','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_footer','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_prefix','INV-','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_suffix','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_padding','5','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_start','1','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_paper','a4','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_accent','#984059','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_show_sku','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_slip_prices','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_attach','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_customer','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());
