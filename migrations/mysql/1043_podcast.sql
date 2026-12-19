-- podcast: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `podcast_shows` (
  `id` varchar(24) NOT NULL,
  `slug` varchar(100) NOT NULL,
  `title` varchar(160) NOT NULL,
  `subtitle` varchar(255) NOT NULL DEFAULT '',
  `description` mediumtext,
  `artwork` varchar(500) NOT NULL DEFAULT '',
  `banner` varchar(500) NOT NULL DEFAULT '',
  `author` varchar(160) NOT NULL DEFAULT '',
  `owner_name` varchar(160) NOT NULL DEFAULT '',
  `owner_email` varchar(191) NOT NULL DEFAULT '',
  `category` varchar(80) NOT NULL DEFAULT '',
  `category2` varchar(80) NOT NULL DEFAULT '',
  `language` varchar(10) NOT NULL DEFAULT 'en',
  `explicit` smallint NOT NULL DEFAULT '0',
  `show_type` varchar(20) NOT NULL DEFAULT 'episodic',
  `copyright` varchar(200) NOT NULL DEFAULT '',
  `links` mediumtext,
  `funding_url` varchar(500) NOT NULL DEFAULT '',
  `funding_label` varchar(80) NOT NULL DEFAULT '',
  `guid` varchar(80) NOT NULL DEFAULT '',
  `locked` smallint NOT NULL DEFAULT '0',
  `complete` smallint NOT NULL DEFAULT '0',
  `new_feed_url` varchar(500) NOT NULL DEFAULT '',
  `tint` varchar(20) NOT NULL DEFAULT 'purple',
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `sort_order` int NOT NULL DEFAULT '0',
  `seo_title` varchar(70) NOT NULL DEFAULT '',
  `seo_description` varchar(320) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `podcast_episodes` (
  `id` varchar(24) NOT NULL,
  `show_id` varchar(24) NOT NULL,
  `slug` varchar(100) NOT NULL,
  `title` varchar(200) NOT NULL,
  `summary` varchar(400) NOT NULL DEFAULT '',
  `notes` mediumtext,
  `notes_lexical` mediumtext,
  `notes_html` mediumtext,
  `audio_url` varchar(1000) NOT NULL DEFAULT '',
  `audio_type` varchar(40) NOT NULL DEFAULT 'audio/mpeg',
  `audio_bytes` bigint NOT NULL DEFAULT '0',
  `duration` int NOT NULL DEFAULT '0',
  `video_url` varchar(500) NOT NULL DEFAULT '',
  `artwork` varchar(500) NOT NULL DEFAULT '',
  `season` int NOT NULL DEFAULT '0',
  `number` int NOT NULL DEFAULT '0',
  `episode_type` varchar(20) NOT NULL DEFAULT 'full',
  `explicit` smallint NOT NULL DEFAULT '0',
  `access` varchar(20) NOT NULL DEFAULT 'public',
  `status` varchar(20) NOT NULL DEFAULT 'draft',
  `published_at` varchar(32) DEFAULT NULL,
  `transcript` mediumtext,
  `chapters` mediumtext,
  `guid` varchar(300) NOT NULL DEFAULT '',
  `featured` smallint NOT NULL DEFAULT '0',
  `downloads` bigint NOT NULL DEFAULT '0',
  `seo_title` varchar(70) NOT NULL DEFAULT '',
  `seo_description` varchar(320) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `podcast_episodes_slug` (`show_id`,`slug`),
  KEY `podcast_episodes_show_idx` (`show_id`,`status`,`published_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `podcast_credits` (
  `owner_kind` varchar(10) NOT NULL,
  `owner_id` varchar(24) NOT NULL,
  `person_id` varchar(24) NOT NULL,
  `role` varchar(20) NOT NULL DEFAULT 'guest',
  `sort_order` int NOT NULL DEFAULT '0',
  PRIMARY KEY (`owner_kind`,`owner_id`,`person_id`),
  KEY `podcast_credits_person_idx` (`person_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `podcast_sponsors` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `tagline` varchar(240) NOT NULL DEFAULT '',
  `url` varchar(500) NOT NULL DEFAULT '',
  `logo` varchar(500) NOT NULL DEFAULT '',
  `promo_code` varchar(40) NOT NULL DEFAULT '',
  `active` smallint NOT NULL DEFAULT '1',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `podcast_episode_sponsors` (
  `episode_id` varchar(24) NOT NULL,
  `sponsor_id` varchar(24) NOT NULL,
  PRIMARY KEY (`episode_id`,`sponsor_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `podcast_downloads` (
  `id` varchar(24) NOT NULL,
  `episode_id` varchar(24) NOT NULL,
  `show_id` varchar(24) NOT NULL,
  `day` varchar(10) NOT NULL,
  `listener` varchar(40) NOT NULL,
  `app` varchar(40) NOT NULL DEFAULT 'Other',
  `country` varchar(2) NOT NULL DEFAULT '',
  `source` varchar(10) NOT NULL DEFAULT 'feed',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `podcast_downloads_once` (`episode_id`,`day`,`listener`),
  KEY `podcast_downloads_day_idx` (`day`,`show_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `podcast_requests` (
  `id` varchar(24) NOT NULL,
  `show_id` varchar(24) DEFAULT NULL,
  `kind` varchar(20) NOT NULL DEFAULT 'question',
  `name` varchar(120) NOT NULL,
  `email` varchar(191) NOT NULL,
  `topic` varchar(200) NOT NULL DEFAULT '',
  `message` mediumtext,
  `link` varchar(500) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'new',
  `note` mediumtext,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `podcast_requests_status_idx` (`status`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
