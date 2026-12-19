-- members: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `members` (
  `id` varchar(191) NOT NULL,
  `uuid` varchar(36) DEFAULT NULL,
  `transient_id` varchar(191) NOT NULL,
  `email` varchar(191) NOT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'free',
  `name` varchar(191) DEFAULT NULL,
  `expertise` varchar(50) DEFAULT NULL,
  `note` varchar(2000) DEFAULT NULL,
  `geolocation` varchar(2000) DEFAULT NULL,
  `enable_comment_notifications` smallint NOT NULL DEFAULT '1',
  `enable_updates_and_announcements` smallint DEFAULT NULL,
  `email_count` bigint unsigned NOT NULL DEFAULT '0',
  `email_opened_count` bigint unsigned NOT NULL DEFAULT '0',
  `email_open_rate` bigint unsigned DEFAULT NULL,
  `email_disabled` smallint NOT NULL DEFAULT '0',
  `last_seen_at` varchar(32) DEFAULT NULL,
  `last_commented_at` varchar(32) DEFAULT NULL,
  `commenting` varchar(4000) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  `offer_id` varchar(191) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `transient_id` (`transient_id`),
  UNIQUE KEY `email` (`email`),
  UNIQUE KEY `uuid` (`uuid`),
  KEY `members_created_at_idx` (`created_at`,`id`),
  KEY `members_email_disabled_idx` (`email_disabled`),
  KEY `members_offer_id_index` (`offer_id`),
  CONSTRAINT `members_offer_id_fk` FOREIGN KEY (`offer_id`) REFERENCES `offers` (`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `labels` (
  `id` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  `slug` varchar(1000) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `labels_name_unique` (`name`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TRIGGER `labels_slug_on_insert` BEFORE INSERT ON `labels` FOR EACH ROW
SET NEW.slug = IFNULL(NEW.slug, LOWER(REPLACE(NEW.name, ' ', '-')));

CREATE TABLE `members_labels` (
  `id` varchar(191) NOT NULL,
  `label_id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `sort_order` bigint unsigned NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`),
  UNIQUE KEY `members_labels_unique` (`member_id`,`label_id`),
  KEY `members_labels_label_id_fk` (`label_id`),
  CONSTRAINT `members_labels_label_id_fk` FOREIGN KEY (`label_id`) REFERENCES `labels` (`id`) ON DELETE CASCADE,
  CONSTRAINT `members_labels_member_id_fk2` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_created_events` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `source` varchar(50) NOT NULL DEFAULT 'admin',
  `created_at` varchar(32) NOT NULL,
  `attribution_id` varchar(24) DEFAULT NULL,
  `attribution_type` varchar(50) DEFAULT NULL,
  `attribution_url` varchar(2000) DEFAULT NULL,
  `referrer_source` varchar(191) DEFAULT NULL,
  `referrer_medium` varchar(191) DEFAULT NULL,
  `referrer_url` varchar(2000) DEFAULT NULL,
  `utm_source` varchar(191) DEFAULT NULL,
  `utm_medium` varchar(191) DEFAULT NULL,
  `utm_campaign` varchar(191) DEFAULT NULL,
  `utm_term` varchar(191) DEFAULT NULL,
  `utm_content` varchar(191) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `members_created_events_idx` (`member_id`,`source`),
  KEY `members_created_events_attribution_idx` (`attribution_type`,`attribution_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_stripe_customers` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `customer_id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `customer_id` (`customer_id`),
  KEY `members_stripe_customers_member_id_fk` (`member_id`),
  CONSTRAINT `members_stripe_customers_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_metafields` (
  `id` varchar(24) NOT NULL,
  `key` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL,
  `type` varchar(50) NOT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'active',
  `member_access` varchar(50) NOT NULL DEFAULT 'none',
  `sort_order` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `key` (`key`),
  UNIQUE KEY `name` (`name`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_metafield_values` (
  `id` varchar(24) NOT NULL,
  `metafield_key` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `path` varchar(191) NOT NULL DEFAULT '',
  `value_text` varchar(4000) DEFAULT NULL,
  `written_by_type` varchar(50) NOT NULL,
  `written_by_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `members_metafield_values_leaf_unique` (`member_id`,`metafield_key`,`path`),
  KEY `members_metafield_values_key_path_index` (`metafield_key`,`path`),
  CONSTRAINT `members_metafield_values_member_id_fk2` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE,
  CONSTRAINT `members_metafield_values_metafield_key_fk` FOREIGN KEY (`metafield_key`) REFERENCES `members_metafields` (`key`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_metafield_bindings` (
  `id` varchar(24) NOT NULL,
  `port` varchar(191) NOT NULL,
  `metafield_key` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `port` (`port`),
  KEY `members_metafield_bindings_key_index` (`metafield_key`),
  CONSTRAINT `members_metafield_bindings_metafield_key_fk` FOREIGN KEY (`metafield_key`) REFERENCES `members_metafields` (`key`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_metafield_change_events` (
  `id` varchar(24) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `written_by_type` varchar(50) NOT NULL,
  `written_by_id` varchar(24) DEFAULT NULL,
  `source` varchar(50) NOT NULL,
  `metafields` varchar(4000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `members_metafield_change_events_member_id_index` (`member_id`),
  CONSTRAINT `members_metafield_change_events_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_feedback` (
  `id` varchar(191) NOT NULL,
  `score` bigint unsigned NOT NULL DEFAULT '0',
  `member_id` varchar(191) NOT NULL,
  `post_id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `members_feedback_member_post_idx` (`member_id`,`post_id`),
  KEY `members_feedback_post_id_fk2` (`post_id`),
  CONSTRAINT `members_feedback_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE,
  CONSTRAINT `members_feedback_post_id_fk2` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_login_events` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `members_login_events_member_idx` (`member_id`,`created_at`),
  CONSTRAINT `members_login_events_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_status_events` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `from_status` varchar(50) DEFAULT NULL,
  `to_status` varchar(50) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `members_status_events_member_idx` (`member_id`,`created_at`),
  CONSTRAINT `members_status_events_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_email_change_events` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `from_email` varchar(191) DEFAULT NULL,
  `to_email` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `members_email_change_events_member_idx` (`member_id`,`created_at`),
  CONSTRAINT `members_email_change_events_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_subscribe_events` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `newsletter_id` varchar(24) DEFAULT NULL,
  `subscribed` smallint NOT NULL DEFAULT '1',
  `source` varchar(50) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `members_subscribe_events_member_idx` (`member_id`,`created_at`),
  CONSTRAINT `members_subscribe_events_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_subscription_created_events` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `subscription_id` varchar(24) DEFAULT NULL,
  `attribution_id` varchar(24) DEFAULT NULL,
  `attribution_type` varchar(50) DEFAULT NULL,
  `attribution_url` varchar(2000) DEFAULT NULL,
  `referrer_source` varchar(191) DEFAULT NULL,
  `referrer_medium` varchar(191) DEFAULT NULL,
  `referrer_url` varchar(2000) DEFAULT NULL,
  `utm_source` varchar(191) DEFAULT NULL,
  `utm_medium` varchar(191) DEFAULT NULL,
  `utm_campaign` varchar(191) DEFAULT NULL,
  `utm_term` varchar(191) DEFAULT NULL,
  `utm_content` varchar(191) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `members_subscription_created_events_member_idx` (`member_id`,`created_at`),
  KEY `members_subscription_created_events_attribution_idx` (`attribution_type`,`attribution_id`),
  CONSTRAINT `members_subscription_created_events_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_paid_subscription_events` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `type` varchar(50) NOT NULL,
  `subscription_id` varchar(24) DEFAULT NULL,
  `from_plan` varchar(191) DEFAULT NULL,
  `to_plan` varchar(191) DEFAULT NULL,
  `from_status` varchar(50) DEFAULT NULL,
  `to_status` varchar(50) DEFAULT NULL,
  `currency` varchar(3) DEFAULT NULL,
  `source` varchar(50) DEFAULT NULL,
  `mrr_delta` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `members_paid_subscription_events_member_idx` (`member_id`,`created_at`),
  KEY `members_paid_subscription_events_created_idx` (`created_at`),
  CONSTRAINT `members_paid_subscription_events_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_payment_events` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `amount` bigint NOT NULL DEFAULT '0',
  `currency` varchar(3) DEFAULT NULL,
  `source` varchar(50) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `members_payment_events_member_idx` (`member_id`,`created_at`),
  CONSTRAINT `members_payment_events_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_product_events` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `product_id` varchar(24) DEFAULT NULL,
  `action` varchar(50) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `members_product_events_member_idx` (`member_id`,`created_at`),
  CONSTRAINT `members_product_events_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_cancel_events` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `subscription_id` varchar(24) DEFAULT NULL,
  `from_plan` varchar(191) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `members_cancel_events_member_idx` (`member_id`,`created_at`),
  CONSTRAINT `members_cancel_events_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
