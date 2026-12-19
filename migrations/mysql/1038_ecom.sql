-- ecom: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `ecom_products` (
  `id` varchar(24) NOT NULL,
  `handle` varchar(120) NOT NULL,
  `title` varchar(255) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'draft',
  `description_lexical` mediumtext NOT NULL,
  `description_html` mediumtext NOT NULL,
  `excerpt` varchar(500) NOT NULL DEFAULT '',
  `vendor` varchar(120) NOT NULL DEFAULT '',
  `product_type` varchar(120) NOT NULL DEFAULT '',
  `tags` varchar(500) NOT NULL DEFAULT '',
  `images` varchar(4000) NOT NULL DEFAULT '[]',
  `options` varchar(3000) NOT NULL DEFAULT '[]',
  `seo_title` varchar(120) NOT NULL DEFAULT '',
  `seo_description` varchar(320) NOT NULL DEFAULT '',
  `requires_shipping` smallint NOT NULL DEFAULT '1',
  `taxable` smallint NOT NULL DEFAULT '1',
  `featured` smallint NOT NULL DEFAULT '0',
  `published_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `download_limit` bigint NOT NULL DEFAULT '0',
  `download_days` bigint NOT NULL DEFAULT '0',
  `demo_url` varchar(500) NOT NULL DEFAULT '',
  `purchase_url` varchar(500) NOT NULL DEFAULT '',
  `polar_product` varchar(191) NOT NULL DEFAULT '',
  `gumroad_product` varchar(191) NOT NULL DEFAULT '',
  PRIMARY KEY (`id`),
  UNIQUE KEY `handle` (`handle`),
  KEY `ecom_products_status_idx` (`status`,`published_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_variants` (
  `id` varchar(24) NOT NULL,
  `product_id` varchar(24) NOT NULL,
  `title` varchar(255) NOT NULL DEFAULT 'Default Title',
  `option1` varchar(80) NOT NULL DEFAULT '',
  `option2` varchar(80) NOT NULL DEFAULT '',
  `option3` varchar(80) NOT NULL DEFAULT '',
  `sku` varchar(80) NOT NULL DEFAULT '',
  `barcode` varchar(80) NOT NULL DEFAULT '',
  `price_cents` bigint NOT NULL DEFAULT '0',
  `compare_at_cents` bigint NOT NULL DEFAULT '0',
  `cost_cents` bigint NOT NULL DEFAULT '0',
  `track_inventory` smallint NOT NULL DEFAULT '1',
  `inventory` bigint NOT NULL DEFAULT '0',
  `allow_backorder` smallint NOT NULL DEFAULT '0',
  `weight_grams` bigint NOT NULL DEFAULT '0',
  `image` varchar(500) NOT NULL DEFAULT '',
  `position` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `ecom_variants_product_idx` (`product_id`,`position`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_collections` (
  `id` varchar(24) NOT NULL,
  `handle` varchar(120) NOT NULL,
  `title` varchar(255) NOT NULL,
  `description` varchar(2000) NOT NULL DEFAULT '',
  `image` varchar(500) NOT NULL DEFAULT '',
  `kind` varchar(20) NOT NULL DEFAULT 'manual',
  `rules` varchar(2000) NOT NULL DEFAULT '[]',
  `match_all` smallint NOT NULL DEFAULT '1',
  `sort` varchar(20) NOT NULL DEFAULT 'manual',
  `published` smallint NOT NULL DEFAULT '1',
  `seo_title` varchar(120) NOT NULL DEFAULT '',
  `seo_description` varchar(320) NOT NULL DEFAULT '',
  `position` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `parent_id` varchar(24) NOT NULL DEFAULT '',
  PRIMARY KEY (`id`),
  UNIQUE KEY `handle` (`handle`),
  KEY `ecom_collections_parent_idx` (`parent_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_collection_products` (
  `collection_id` varchar(24) NOT NULL,
  `product_id` varchar(24) NOT NULL,
  `position` int NOT NULL DEFAULT '0',
  PRIMARY KEY (`collection_id`,`product_id`),
  KEY `ecom_collection_products_product_idx` (`product_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_customers` (
  `id` varchar(24) NOT NULL,
  `email` varchar(191) NOT NULL,
  `first_name` varchar(80) NOT NULL DEFAULT '',
  `last_name` varchar(80) NOT NULL DEFAULT '',
  `phone` varchar(40) NOT NULL DEFAULT '',
  `accepts_marketing` smallint NOT NULL DEFAULT '0',
  `note` varchar(2000) NOT NULL DEFAULT '',
  `tags` varchar(500) NOT NULL DEFAULT '',
  `address` varchar(1500) NOT NULL DEFAULT '{}',
  `member_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `email` (`email`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_orders` (
  `id` varchar(24) NOT NULL,
  `number` bigint NOT NULL,
  `token` varchar(64) NOT NULL,
  `customer_id` varchar(24) DEFAULT NULL,
  `email` varchar(191) NOT NULL DEFAULT '',
  `phone` varchar(40) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'open',
  `financial_status` varchar(24) NOT NULL DEFAULT 'pending',
  `fulfillment_status` varchar(24) NOT NULL DEFAULT 'unfulfilled',
  `currency` varchar(8) NOT NULL DEFAULT 'USD',
  `subtotal_cents` bigint NOT NULL DEFAULT '0',
  `discount_cents` bigint NOT NULL DEFAULT '0',
  `shipping_cents` bigint NOT NULL DEFAULT '0',
  `tax_cents` bigint NOT NULL DEFAULT '0',
  `total_cents` bigint NOT NULL DEFAULT '0',
  `refunded_cents` bigint NOT NULL DEFAULT '0',
  `tax_included` smallint NOT NULL DEFAULT '0',
  `discount_code` varchar(60) NOT NULL DEFAULT '',
  `shipping_method` varchar(120) NOT NULL DEFAULT '',
  `shipping_address` varchar(1500) NOT NULL DEFAULT '{}',
  `payment_method` varchar(20) NOT NULL DEFAULT 'manual',
  `payment_ref` varchar(255) NOT NULL DEFAULT '',
  `note` varchar(1000) NOT NULL DEFAULT '',
  `staff_note` varchar(2000) NOT NULL DEFAULT '',
  `tracking_company` varchar(80) NOT NULL DEFAULT '',
  `tracking_number` varchar(120) NOT NULL DEFAULT '',
  `tracking_url` varchar(500) NOT NULL DEFAULT '',
  `source` varchar(20) NOT NULL DEFAULT 'web',
  `restocked` smallint NOT NULL DEFAULT '0',
  `paid_at` varchar(32) DEFAULT NULL,
  `fulfilled_at` varchar(32) DEFAULT NULL,
  `cancelled_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `hosted_provider` varchar(12) DEFAULT NULL,
  `hosted_product_id` varchar(191) DEFAULT NULL,
  `hosted_checkout_id` varchar(191) NOT NULL DEFAULT '',
  `hosted_checkout_url` varchar(2083) NOT NULL DEFAULT '',
  `hosted_receipt_id` varchar(191) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `number` (`number`),
  UNIQUE KEY `token` (`token`),
  UNIQUE KEY `ecom_orders_hosted_receipt` (`hosted_provider`,`hosted_receipt_id`),
  KEY `ecom_orders_created_idx` (`created_at`),
  KEY `ecom_orders_customer_idx` (`customer_id`),
  KEY `ecom_orders_email_idx` (`email`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_order_items` (
  `id` varchar(24) NOT NULL,
  `order_id` varchar(24) NOT NULL,
  `product_id` varchar(24) DEFAULT NULL,
  `variant_id` varchar(24) DEFAULT NULL,
  `title` varchar(255) NOT NULL,
  `variant_title` varchar(255) NOT NULL DEFAULT '',
  `sku` varchar(80) NOT NULL DEFAULT '',
  `image` varchar(500) NOT NULL DEFAULT '',
  `unit_cents` bigint NOT NULL DEFAULT '0',
  `quantity` bigint NOT NULL DEFAULT '1',
  `total_cents` bigint NOT NULL DEFAULT '0',
  `requires_shipping` smallint NOT NULL DEFAULT '1',
  `position` int NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`),
  KEY `ecom_order_items_order_idx` (`order_id`,`position`),
  KEY `ecom_order_items_product_idx` (`product_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_order_events` (
  `id` varchar(24) NOT NULL,
  `order_id` varchar(24) NOT NULL,
  `kind` varchar(30) NOT NULL,
  `message` varchar(1000) NOT NULL,
  `actor` varchar(120) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `ecom_order_events_order_idx` (`order_id`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_discounts` (
  `id` varchar(24) NOT NULL,
  `code` varchar(60) NOT NULL,
  `kind` varchar(20) NOT NULL DEFAULT 'percent',
  `value` bigint NOT NULL DEFAULT '0',
  `min_subtotal_cents` bigint NOT NULL DEFAULT '0',
  `usage_limit` bigint NOT NULL DEFAULT '0',
  `once_per_customer` smallint NOT NULL DEFAULT '0',
  `used_count` bigint NOT NULL DEFAULT '0',
  `active` smallint NOT NULL DEFAULT '1',
  `starts_at` varchar(32) DEFAULT NULL,
  `ends_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `code` (`code`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_shipping_rates` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `price_cents` bigint NOT NULL DEFAULT '0',
  `min_subtotal_cents` bigint NOT NULL DEFAULT '0',
  `max_subtotal_cents` bigint NOT NULL DEFAULT '0',
  `countries` varchar(1000) NOT NULL DEFAULT '',
  `position` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_carts` (
  `id` varchar(64) NOT NULL,
  `email` varchar(191) NOT NULL DEFAULT '',
  `items` varchar(8000) NOT NULL DEFAULT '[]',
  `discount_code` varchar(60) NOT NULL DEFAULT '',
  `order_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `ecom_carts_updated_idx` (`updated_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_files` (
  `id` varchar(24) NOT NULL,
  `product_id` varchar(24) NOT NULL,
  `name` varchar(200) NOT NULL,
  `filename` varchar(200) NOT NULL,
  `stored_name` varchar(24) NOT NULL,
  `size_bytes` bigint NOT NULL DEFAULT '0',
  `content_type` varchar(120) NOT NULL DEFAULT 'application/octet-stream',
  `position` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `ecom_files_product_idx` (`product_id`,`position`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_downloads` (
  `id` varchar(24) NOT NULL,
  `order_id` varchar(24) NOT NULL,
  `order_item_id` varchar(24) NOT NULL,
  `product_id` varchar(24) NOT NULL,
  `title` varchar(255) NOT NULL,
  `email` varchar(191) NOT NULL,
  `member_id` varchar(24) DEFAULT NULL,
  `download_count` bigint NOT NULL DEFAULT '0',
  `download_limit` bigint NOT NULL DEFAULT '0',
  `expires_at` varchar(32) DEFAULT NULL,
  `revoked` smallint NOT NULL DEFAULT '0',
  `last_download_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `order_item_id` (`order_item_id`),
  KEY `ecom_downloads_email_idx` (`email`,`created_at`),
  KEY `ecom_downloads_order_idx` (`order_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_download_log` (
  `id` varchar(24) NOT NULL,
  `grant_id` varchar(24) NOT NULL,
  `file_id` varchar(24) NOT NULL,
  `member_id` varchar(24) DEFAULT NULL,
  `ip` varchar(64) NOT NULL DEFAULT '',
  `user_agent` varchar(300) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `ecom_download_log_grant_idx` (`grant_id`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ecom_invoices` (
  `order_id` varchar(24) NOT NULL,
  `seq` bigint NOT NULL,
  `number` varchar(80) NOT NULL,
  `issued_at` varchar(32) NOT NULL,
  PRIMARY KEY (`order_id`),
  UNIQUE KEY `ecom_invoices_seq` (`seq`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
