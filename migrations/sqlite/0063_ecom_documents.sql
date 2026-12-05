-- ============================================================================
-- 0063_ecom_documents.sql — Store → Invoices & packing slips
-- ============================================================================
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
  order_id    TEXT PRIMARY KEY,
  seq         INTEGER NOT NULL UNIQUE,
  number      TEXT NOT NULL,
  issued_at   TEXT NOT NULL
);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'ecom','ecom_doc_company','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_address','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_tax_label','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_tax_id','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_contact','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_logo','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_footer','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_prefix','INV-','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_suffix','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_padding','5','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_start','1','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_paper','a4','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_accent','#984059','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_show_sku','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_slip_prices','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_attach','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_customer','true','boolean',datetime('now'),datetime('now'));
