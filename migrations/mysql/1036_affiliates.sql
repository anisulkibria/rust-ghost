-- affiliates: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `affiliates` (
  `id` varchar(24) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `code` varchar(64) NOT NULL,
  `name` varchar(120) NOT NULL,
  `email` varchar(191) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'pending',
  `rate_type` varchar(20) NOT NULL DEFAULT 'default',
  `rate` bigint NOT NULL DEFAULT '0',
  `payment_email` varchar(191) NOT NULL DEFAULT '',
  `website` varchar(500) NOT NULL DEFAULT '',
  `promotion` mediumtext,
  `notes` mediumtext,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `member_id` (`member_id`),
  UNIQUE KEY `code` (`code`),
  KEY `affiliates_status_idx` (`status`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `affiliate_visits` (
  `id` varchar(24) NOT NULL,
  `affiliate_id` varchar(24) NOT NULL,
  `url` varchar(500) NOT NULL DEFAULT '',
  `referrer` varchar(500) NOT NULL DEFAULT '',
  `campaign` varchar(100) NOT NULL DEFAULT '',
  `ip_hash` varchar(64) NOT NULL DEFAULT '',
  `referral_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `affiliate_visits_affiliate_idx` (`affiliate_id`,`created_at`),
  KEY `affiliate_visits_created_idx` (`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `affiliate_referrals` (
  `id` varchar(24) NOT NULL,
  `affiliate_id` varchar(24) NOT NULL,
  `visit_id` varchar(24) DEFAULT NULL,
  `kind` varchar(20) NOT NULL,
  `reference` varchar(191) NOT NULL,
  `description` varchar(300) NOT NULL DEFAULT '',
  `amount_cents` bigint NOT NULL DEFAULT '0',
  `commission_cents` bigint NOT NULL DEFAULT '0',
  `currency` varchar(10) NOT NULL DEFAULT 'USD',
  `status` varchar(20) NOT NULL DEFAULT 'pending',
  `payout_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `affiliate_referrals_ref` (`kind`,`reference`),
  KEY `affiliate_referrals_affiliate_idx` (`affiliate_id`,`status`),
  KEY `affiliate_referrals_status_idx` (`status`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `affiliate_orders` (
  `order_id` varchar(24) NOT NULL,
  `affiliate_id` varchar(24) NOT NULL,
  `visit_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`order_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `affiliate_payouts` (
  `id` varchar(24) NOT NULL,
  `affiliate_id` varchar(24) NOT NULL,
  `amount_cents` bigint NOT NULL,
  `currency` varchar(10) NOT NULL DEFAULT 'USD',
  `method` varchar(20) NOT NULL DEFAULT 'manual',
  `reference` varchar(191) NOT NULL DEFAULT '',
  `note` varchar(500) NOT NULL DEFAULT '',
  `referrals` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `affiliate_payouts_affiliate_idx` (`affiliate_id`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `affiliate_creatives` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `kind` varchar(20) NOT NULL DEFAULT 'image',
  `image` varchar(500) NOT NULL DEFAULT '',
  `text` varchar(1000) NOT NULL DEFAULT '',
  `url` varchar(500) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `affiliate_links` (
  `id` varchar(24) NOT NULL,
  `slug` varchar(120) NOT NULL,
  `title` varchar(160) NOT NULL DEFAULT '',
  `target_url` varchar(1000) NOT NULL,
  `redirect` int NOT NULL DEFAULT '307',
  `nofollow` smallint NOT NULL DEFAULT '1',
  `sponsored` smallint NOT NULL DEFAULT '1',
  `forward_params` smallint NOT NULL DEFAULT '0',
  `category` varchar(80) NOT NULL DEFAULT '',
  `notes` varchar(500) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `clicks` bigint NOT NULL DEFAULT '0',
  `last_click_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `affiliate_link_clicks` (
  `link_id` varchar(24) NOT NULL,
  `day` varchar(10) NOT NULL,
  `clicks` bigint NOT NULL DEFAULT '0',
  PRIMARY KEY (`link_id`,`day`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
