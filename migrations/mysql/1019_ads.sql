-- ads: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `ad_advertisers` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `email` varchar(191) NOT NULL DEFAULT '',
  `website` varchar(500) NOT NULL DEFAULT '',
  `notes` varchar(1000) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ads` (
  `id` varchar(24) NOT NULL,
  `advertiser_id` varchar(24) DEFAULT NULL,
  `name` varchar(120) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'draft',
  `kind` varchar(20) NOT NULL DEFAULT 'image',
  `placement` varchar(20) NOT NULL DEFAULT 'post_bottom',
  `paragraph` int NOT NULL DEFAULT '3',
  `slot` varchar(40) NOT NULL DEFAULT '',
  `image` varchar(1000) NOT NULL DEFAULT '',
  `link` varchar(1000) NOT NULL DEFAULT '',
  `alt` varchar(200) NOT NULL DEFAULT '',
  `headline` varchar(90) NOT NULL DEFAULT '',
  `body` varchar(280) NOT NULL DEFAULT '',
  `cta` varchar(30) NOT NULL DEFAULT '',
  `code` varchar(6000) NOT NULL DEFAULT '',
  `audience` varchar(20) NOT NULL DEFAULT 'everyone',
  `device` varchar(20) NOT NULL DEFAULT 'all',
  `targeting` varchar(20) NOT NULL DEFAULT 'everywhere',
  `rules` varchar(2000) NOT NULL DEFAULT '',
  `weight` int NOT NULL DEFAULT '1',
  `starts_at` varchar(32) DEFAULT NULL,
  `ends_at` varchar(32) DEFAULT NULL,
  `max_impressions` bigint NOT NULL DEFAULT '0',
  `max_clicks` bigint NOT NULL DEFAULT '0',
  `cpm_cents` bigint NOT NULL DEFAULT '0',
  `cpc_cents` bigint NOT NULL DEFAULT '0',
  `impressions` bigint NOT NULL DEFAULT '0',
  `clicks` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `ads_status_idx` (`status`),
  KEY `ads_advertiser_idx` (`advertiser_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ad_daily` (
  `ad_id` varchar(24) NOT NULL,
  `day` varchar(10) NOT NULL,
  `impressions` bigint NOT NULL DEFAULT '0',
  `clicks` bigint NOT NULL DEFAULT '0',
  PRIMARY KEY (`ad_id`,`day`),
  KEY `ad_daily_day_idx` (`day`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
