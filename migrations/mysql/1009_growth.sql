-- growth: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `recommendations` (
  `id` varchar(191) NOT NULL,
  `url` varchar(2000) NOT NULL,
  `title` varchar(191) NOT NULL,
  `description` varchar(2000) DEFAULT NULL,
  `one_click_subscribe` smallint NOT NULL DEFAULT '0',
  `featured` smallint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  `excerpt` varchar(2000) DEFAULT NULL,
  `featured_image` varchar(2000) DEFAULT NULL,
  `favicon` varchar(2000) DEFAULT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `recommendation_click_events` (
  `id` varchar(191) NOT NULL,
  `recommendation_id` varchar(191) NOT NULL,
  `member_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `recommendation_click_events_recommendation_id_fk` (`recommendation_id`),
  CONSTRAINT `recommendation_click_events_recommendation_id_fk` FOREIGN KEY (`recommendation_id`) REFERENCES `recommendations` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `recommendation_subscribe_events` (
  `id` varchar(191) NOT NULL,
  `recommendation_id` varchar(191) NOT NULL,
  `member_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `recommendation_subscribe_events_recommendation_id_fk` (`recommendation_id`),
  CONSTRAINT `recommendation_subscribe_events_recommendation_id_fk` FOREIGN KEY (`recommendation_id`) REFERENCES `recommendations` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `mentions` (
  `id` varchar(191) NOT NULL,
  `source` varchar(2000) NOT NULL,
  `source_title` varchar(2000) DEFAULT NULL,
  `source_site_title` varchar(2000) DEFAULT NULL,
  `source_excerpt` varchar(2000) DEFAULT NULL,
  `source_author` varchar(2000) DEFAULT NULL,
  `source_featured_image` varchar(2000) DEFAULT NULL,
  `source_favicon` varchar(2000) DEFAULT NULL,
  `target` varchar(2000) NOT NULL,
  `resource_id` varchar(24) DEFAULT NULL,
  `resource_type` varchar(50) DEFAULT NULL,
  `payload` mediumtext,
  `deleted` smallint NOT NULL DEFAULT '0',
  `verified` smallint NOT NULL DEFAULT '0',
  `revalidation_failure_count` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `mentions_source_target_idx` (`source`(191),`target`(191)),
  KEY `mentions_resource_idx` (`resource_type`,`resource_id`),
  KEY `mentions_created_idx` (`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `mention_sends` (
  `id` varchar(191) NOT NULL,
  `source` varchar(2000) NOT NULL,
  `target` varchar(2000) NOT NULL,
  `endpoint` varchar(2000) DEFAULT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'pending',
  `error` varchar(2000) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `mention_sends_pair_idx` (`source`(191),`target`(191))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
