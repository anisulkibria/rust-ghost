-- analytics: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `page_views` (
  `id` varchar(191) NOT NULL,
  `path` varchar(2000) NOT NULL,
  `viewer` varchar(64) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `referrer` varchar(191) DEFAULT NULL,
  `audience` varchar(20) NOT NULL DEFAULT 'public',
  `device` varchar(191) NOT NULL DEFAULT 'unknown',
  `browser` varchar(191) NOT NULL DEFAULT 'unknown',
  `referrer_source` varchar(191) DEFAULT NULL,
  `referrer_medium` varchar(191) DEFAULT NULL,
  `utm_source` varchar(191) DEFAULT NULL,
  `utm_medium` varchar(191) DEFAULT NULL,
  `utm_campaign` varchar(191) DEFAULT NULL,
  `country` varchar(2) DEFAULT NULL,
  `utm_term` varchar(1000) DEFAULT NULL,
  `utm_content` varchar(1000) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `page_views_created_at_idx` (`created_at`),
  KEY `page_views_viewer_idx` (`viewer`),
  KEY `page_views_referrer_idx` (`referrer`),
  KEY `page_views_realtime` (`created_at`,`viewer`),
  KEY `page_views_country_idx` (`country`),
  KEY `page_views_path_idx` (`path`(191),`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `tinybird_syncs` (
  `id` varchar(191) NOT NULL,
  `table_name` varchar(191) NOT NULL,
  `last_synced_updated_at` varchar(32) NOT NULL,
  `last_synced_id` varchar(24) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `table_name` (`table_name`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `search_queries` (
  `id` varchar(24) NOT NULL,
  `query` varchar(120) NOT NULL,
  `results` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `search_queries_created_idx` (`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
