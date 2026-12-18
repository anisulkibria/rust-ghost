-- Table consolidation step 2.4 (docs/table-consolidation.md).
--
-- Two one-to-one side tables become columns on their parent:
-- * ecom_payment_products (a product's Polar / Gumroad product ids)
--   -> ecom_products.polar_product, gumroad_product
-- * ecom_hosted_payments (an order's hosted-checkout state)
--   -> ecom_orders.hosted_provider, hosted_product_id, hosted_checkout_id,
--      hosted_checkout_url, hosted_receipt_id. The unique (provider,
--      receipt) pair that makes settling a receipt happen once stays, as a
--      unique index; orders that never used a hosted checkout leave both
--      NULL, which a unique index allows on both engines.
--
-- ecom_invoices stays a table on purpose: an invoice outlives its order, so
-- that a deleted order's number is never handed out again.
--
-- Also: ecom_files.stored -> stored_name. `stored` is reserved in MySQL.
ALTER TABLE ecom_products ADD COLUMN polar_product TEXT NOT NULL DEFAULT '';
ALTER TABLE ecom_products ADD COLUMN gumroad_product TEXT NOT NULL DEFAULT '';
UPDATE ecom_products SET
    polar_product = (SELECT p.polar_product FROM ecom_payment_products p WHERE p.product_id = ecom_products.id),
    gumroad_product = (SELECT p.gumroad_product FROM ecom_payment_products p WHERE p.product_id = ecom_products.id)
WHERE id IN (SELECT product_id FROM ecom_payment_products);

ALTER TABLE ecom_orders ADD COLUMN hosted_provider TEXT NULL;
ALTER TABLE ecom_orders ADD COLUMN hosted_product_id TEXT NULL;
ALTER TABLE ecom_orders ADD COLUMN hosted_checkout_id TEXT NOT NULL DEFAULT '';
ALTER TABLE ecom_orders ADD COLUMN hosted_checkout_url TEXT NOT NULL DEFAULT '';
ALTER TABLE ecom_orders ADD COLUMN hosted_receipt_id TEXT NULL;
UPDATE ecom_orders SET
    hosted_provider = (SELECT h.provider FROM ecom_hosted_payments h WHERE h.order_id = ecom_orders.id),
    hosted_product_id = (SELECT h.product_id FROM ecom_hosted_payments h WHERE h.order_id = ecom_orders.id),
    hosted_checkout_id = (SELECT h.checkout_id FROM ecom_hosted_payments h WHERE h.order_id = ecom_orders.id),
    hosted_checkout_url = (SELECT h.checkout_url FROM ecom_hosted_payments h WHERE h.order_id = ecom_orders.id),
    hosted_receipt_id = (SELECT h.receipt_id FROM ecom_hosted_payments h WHERE h.order_id = ecom_orders.id)
WHERE id IN (SELECT order_id FROM ecom_hosted_payments);
CREATE UNIQUE INDEX ecom_orders_hosted_receipt ON ecom_orders (hosted_provider, hosted_receipt_id);

DROP TABLE ecom_payment_products;
DROP TABLE ecom_hosted_payments;

ALTER TABLE ecom_files RENAME COLUMN stored TO stored_name;
