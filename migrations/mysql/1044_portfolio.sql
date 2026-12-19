-- portfolio: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `portfolio_projects` (
  `id` varchar(24) NOT NULL,
  `slug` varchar(100) NOT NULL,
  `title` varchar(200) NOT NULL,
  `subtitle` varchar(240) NOT NULL DEFAULT '',
  `summary` varchar(400) NOT NULL DEFAULT '',
  `body` mediumtext,
  `body_lexical` mediumtext,
  `body_html` mediumtext,
  `cover` varchar(500) NOT NULL DEFAULT '',
  `gallery` mediumtext,
  `video_url` varchar(500) NOT NULL DEFAULT '',
  `client_id` varchar(24) DEFAULT NULL,
  `client_name` varchar(120) NOT NULL DEFAULT '',
  `year` int NOT NULL DEFAULT '0',
  `duration` varchar(60) NOT NULL DEFAULT '',
  `role` varchar(160) NOT NULL DEFAULT '',
  `industry` varchar(80) NOT NULL DEFAULT '',
  `location` varchar(120) NOT NULL DEFAULT '',
  `tools` varchar(1500) NOT NULL DEFAULT '',
  `live_url` varchar(500) NOT NULL DEFAULT '',
  `repo_url` varchar(500) NOT NULL DEFAULT '',
  `metrics` mediumtext,
  `credits` mediumtext,
  `testimonial_id` varchar(24) DEFAULT NULL,
  `accent` varchar(7) NOT NULL DEFAULT '',
  `layout` varchar(20) NOT NULL DEFAULT 'case_study',
  `featured` smallint NOT NULL DEFAULT '0',
  `status` varchar(20) NOT NULL DEFAULT 'draft',
  `password_hash` varchar(120) NOT NULL DEFAULT '',
  `sort_order` int NOT NULL DEFAULT '0',
  `views` bigint NOT NULL DEFAULT '0',
  `published_at` varchar(32) DEFAULT NULL,
  `seo_title` varchar(70) NOT NULL DEFAULT '',
  `seo_description` varchar(320) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`),
  KEY `portfolio_projects_status_idx` (`status`,`sort_order`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `portfolio_project_categories` (
  `project_id` varchar(24) NOT NULL,
  `category_id` varchar(24) NOT NULL,
  PRIMARY KEY (`project_id`,`category_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `portfolio_project_services` (
  `project_id` varchar(24) NOT NULL,
  `service_id` varchar(24) NOT NULL,
  PRIMARY KEY (`project_id`,`service_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `portfolio_services` (
  `id` varchar(24) NOT NULL,
  `slug` varchar(100) NOT NULL,
  `name` varchar(120) NOT NULL,
  `summary` varchar(300) NOT NULL DEFAULT '',
  `description` mediumtext,
  `image` varchar(500) NOT NULL DEFAULT '',
  `icon` varchar(20) NOT NULL DEFAULT 'spark',
  `price_from` bigint NOT NULL DEFAULT '0',
  `price_note` varchar(60) NOT NULL DEFAULT '',
  `deliverables` mediumtext,
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `featured` smallint NOT NULL DEFAULT '0',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `portfolio_clients` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `logo` varchar(500) NOT NULL DEFAULT '',
  `url` varchar(500) NOT NULL DEFAULT '',
  `industry` varchar(80) NOT NULL DEFAULT '',
  `featured` smallint NOT NULL DEFAULT '1',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `portfolio_entries` (
  `id` varchar(24) NOT NULL,
  `kind` varchar(20) NOT NULL DEFAULT 'work',
  `title` varchar(160) NOT NULL,
  `organisation` varchar(160) NOT NULL DEFAULT '',
  `location` varchar(120) NOT NULL DEFAULT '',
  `url` varchar(500) NOT NULL DEFAULT '',
  `date_from` varchar(7) NOT NULL DEFAULT '',
  `date_to` varchar(7) NOT NULL DEFAULT '',
  `ongoing` smallint NOT NULL DEFAULT '0',
  `description` mediumtext,
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `portfolio_skills` (
  `id` varchar(24) NOT NULL,
  `name` varchar(80) NOT NULL,
  `grp` varchar(60) NOT NULL DEFAULT '',
  `level` int NOT NULL DEFAULT '0',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `portfolio_enquiries` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `email` varchar(191) NOT NULL,
  `company` varchar(120) NOT NULL DEFAULT '',
  `phone` varchar(40) NOT NULL DEFAULT '',
  `budget` varchar(60) NOT NULL DEFAULT '',
  `timeline` varchar(80) NOT NULL DEFAULT '',
  `services` varchar(1500) NOT NULL DEFAULT '',
  `project` varchar(200) NOT NULL DEFAULT '',
  `message` mediumtext,
  `status` varchar(20) NOT NULL DEFAULT 'new',
  `note` mediumtext,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `portfolio_enquiries_status_idx` (`status`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
