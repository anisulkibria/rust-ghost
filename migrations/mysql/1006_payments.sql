-- payments: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `products` (
  `id` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL,
  `slug` varchar(191) NOT NULL,
  `active` smallint NOT NULL DEFAULT '1',
  `welcome_page_url` varchar(2000) DEFAULT NULL,
  `visibility` varchar(50) NOT NULL DEFAULT 'none',
  `trial_days` bigint unsigned NOT NULL DEFAULT '0',
  `description` varchar(191) DEFAULT NULL,
  `type` varchar(50) NOT NULL DEFAULT 'paid',
  `currency` varchar(50) DEFAULT NULL,
  `monthly_price` bigint unsigned DEFAULT NULL,
  `yearly_price` bigint unsigned DEFAULT NULL,
  `monthly_price_id` varchar(24) DEFAULT NULL,
  `yearly_price_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_products` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `product_id` varchar(191) NOT NULL,
  `sort_order` bigint unsigned NOT NULL DEFAULT '0',
  `expiry_at` varchar(32) DEFAULT NULL,
  `subscription_id` varchar(191) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `members_products_member_id_fk` (`member_id`),
  KEY `members_products_product_id_fk2` (`product_id`),
  KEY `members_products_subscription` (`subscription_id`),
  CONSTRAINT `members_products_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE,
  CONSTRAINT `members_products_product_id_fk2` FOREIGN KEY (`product_id`) REFERENCES `products` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `posts_products` (
  `id` varchar(191) NOT NULL,
  `post_id` varchar(191) NOT NULL,
  `product_id` varchar(191) NOT NULL,
  `sort_order` bigint unsigned NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`),
  KEY `posts_products_post_id_fk` (`post_id`),
  KEY `posts_products_product_id_fk2` (`product_id`),
  CONSTRAINT `posts_products_post_id_fk` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE,
  CONSTRAINT `posts_products_product_id_fk2` FOREIGN KEY (`product_id`) REFERENCES `products` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `benefits` (
  `id` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL,
  `slug` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `products_benefits` (
  `id` varchar(191) NOT NULL,
  `product_id` varchar(191) NOT NULL,
  `benefit_id` varchar(191) NOT NULL,
  `sort_order` bigint unsigned NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`),
  KEY `products_benefits_product_id_fk` (`product_id`),
  KEY `products_benefits_benefit_id_fk2` (`benefit_id`),
  CONSTRAINT `products_benefits_benefit_id_fk2` FOREIGN KEY (`benefit_id`) REFERENCES `benefits` (`id`) ON DELETE CASCADE,
  CONSTRAINT `products_benefits_product_id_fk` FOREIGN KEY (`product_id`) REFERENCES `products` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `offers` (
  `id` varchar(191) NOT NULL,
  `active` smallint NOT NULL DEFAULT '0',
  `name` varchar(191) NOT NULL,
  `code` varchar(191) NOT NULL,
  `product_id` varchar(191) NOT NULL,
  `stripe_coupon_id` varchar(255) DEFAULT NULL,
  `interval` varchar(50) DEFAULT NULL,
  `currency` varchar(50) DEFAULT NULL,
  `discount_type` varchar(50) DEFAULT NULL,
  `discount_amount` bigint DEFAULT NULL,
  `duration` varchar(50) DEFAULT NULL,
  `duration_in_months` bigint DEFAULT NULL,
  `portal_title` varchar(191) DEFAULT NULL,
  `portal_description` varchar(2000) DEFAULT NULL,
  `redemption_type` varchar(50) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `name` (`name`),
  UNIQUE KEY `code` (`code`),
  UNIQUE KEY `stripe_coupon_id` (`stripe_coupon_id`),
  KEY `offers_product_id_fk` (`product_id`),
  CONSTRAINT `offers_product_id_fk` FOREIGN KEY (`product_id`) REFERENCES `products` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `subscriptions` (
  `id` varchar(191) NOT NULL,
  `customer_id` varchar(191) NOT NULL,
  `subscription_id` varchar(191) NOT NULL,
  `status` varchar(50) DEFAULT NULL,
  `cancel_at_period_end` smallint DEFAULT NULL,
  `current_period_end` varchar(32) DEFAULT NULL,
  `start_date` varchar(32) DEFAULT NULL,
  `default_payment_card_last4` varchar(4) DEFAULT NULL,
  `stripe_price_id` varchar(255) DEFAULT NULL,
  `plan_id` varchar(191) DEFAULT NULL,
  `plan_interval` varchar(50) DEFAULT NULL,
  `plan_currency` varchar(50) DEFAULT NULL,
  `plan_nickname` varchar(50) DEFAULT NULL,
  `plan_amount` bigint DEFAULT NULL,
  `mrr` double DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `subscription_id` (`subscription_id`),
  KEY `subscriptions_plan_id_fk` (`plan_id`),
  CONSTRAINT `subscriptions_plan_id_fk` FOREIGN KEY (`plan_id`) REFERENCES `products` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `stripe_products` (
  `id` varchar(191) NOT NULL,
  `stripe_product_id` varchar(255) NOT NULL,
  `product_id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `stripe_product_id` (`stripe_product_id`),
  KEY `stripe_products_product_id_fk` (`product_id`),
  CONSTRAINT `stripe_products_product_id_fk` FOREIGN KEY (`product_id`) REFERENCES `products` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `stripe_prices` (
  `id` varchar(191) NOT NULL,
  `stripe_price_id` varchar(255) NOT NULL,
  `stripe_product_id` varchar(255) NOT NULL,
  `active` smallint NOT NULL DEFAULT '1',
  `nickname` varchar(50) DEFAULT NULL,
  `amount` bigint DEFAULT NULL,
  `currency` varchar(50) DEFAULT NULL,
  `interval` varchar(50) DEFAULT NULL,
  `type` varchar(50) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `stripe_price_id` (`stripe_price_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `gift_links` (
  `token` varchar(191) NOT NULL,
  `post_id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`token`),
  KEY `gift_links_post_id` (`post_id`),
  CONSTRAINT `gift_links_post_id_fk` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `post_gift_links` (
  `post_id` varchar(191) NOT NULL,
  `gift_link_token` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`gift_link_token`),
  UNIQUE KEY `post_id` (`post_id`),
  CONSTRAINT `post_gift_links_gift_link_token_fk2` FOREIGN KEY (`gift_link_token`) REFERENCES `gift_links` (`token`) ON DELETE CASCADE,
  CONSTRAINT `post_gift_links_post_id_fk` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `machine_payment_attempts` (
  `credential_hash` varchar(191) NOT NULL,
  `post_id` varchar(1000) NOT NULL,
  `resource` varchar(1000) NOT NULL,
  `protocol` varchar(191) NOT NULL,
  `method` varchar(1000) NOT NULL,
  `amount` bigint NOT NULL,
  `currency` varchar(1000) NOT NULL,
  `status` varchar(191) NOT NULL DEFAULT 'pending',
  `reference` varchar(191) DEFAULT NULL,
  `created_at` varchar(191) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`credential_hash`),
  UNIQUE KEY `protocol` (`protocol`,`reference`),
  KEY `machine_payment_attempts_time` (`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `machine_payment_replay_store` (
  `key` varchar(191) NOT NULL,
  `value` varchar(4000) NOT NULL,
  PRIMARY KEY (`key`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `gift_jobs` (
  `token` varchar(191) NOT NULL,
  `kind` varchar(16) NOT NULL,
  `due_at` varchar(32) NOT NULL,
  `sent_at` varchar(32) DEFAULT NULL,
  `claimed_at` varchar(32) DEFAULT NULL,
  `attempts` bigint NOT NULL DEFAULT '0',
  `last_error` varchar(1000) DEFAULT NULL,
  PRIMARY KEY (`token`,`kind`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
