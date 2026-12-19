-- notices: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `notice_boards` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `path` varchar(80) NOT NULL,
  `intro` varchar(500) NOT NULL DEFAULT '',
  `visible` bigint NOT NULL DEFAULT '1',
  `archive` bigint NOT NULL DEFAULT '1',
  `show_counts` bigint NOT NULL DEFAULT '0',
  `per_page` bigint NOT NULL DEFAULT '20',
  `new_days` bigint NOT NULL DEFAULT '7',
  `sort_order` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `deadline` varchar(16) NOT NULL DEFAULT 'valid',
  PRIMARY KEY (`id`),
  UNIQUE KEY `path` (`path`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `notices` (
  `id` varchar(24) NOT NULL,
  `title` varchar(191) NOT NULL,
  `slug` varchar(191) NOT NULL,
  `board_id` varchar(24) NOT NULL DEFAULT '',
  `summary` varchar(500) NOT NULL DEFAULT '',
  `body` mediumtext,
  `category_id` varchar(24) NOT NULL DEFAULT '',
  `reference` varchar(120) NOT NULL DEFAULT '',
  `issued_by` varchar(160) NOT NULL DEFAULT '',
  `audience` varchar(160) NOT NULL DEFAULT '',
  `priority` varchar(16) NOT NULL DEFAULT 'normal',
  `pinned` bigint NOT NULL DEFAULT '0',
  `status` varchar(16) NOT NULL DEFAULT 'draft',
  `published_at` varchar(32) NOT NULL DEFAULT '',
  `expires_on` varchar(10) NOT NULL DEFAULT '',
  `views` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `issued_on` varchar(10) NOT NULL DEFAULT '',
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`),
  KEY `notices_live` (`board_id`,`status`,`published_at`),
  KEY `notices_category` (`category_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `notice_files` (
  `id` varchar(24) NOT NULL,
  `notice_id` varchar(24) NOT NULL,
  `name` varchar(191) NOT NULL,
  `ext` varchar(12) NOT NULL DEFAULT '',
  `family` varchar(16) NOT NULL DEFAULT 'file',
  `size` bigint NOT NULL DEFAULT '0',
  `path` varchar(400) NOT NULL DEFAULT '',
  `url` varchar(500) NOT NULL,
  `downloads` bigint NOT NULL DEFAULT '0',
  `sort_order` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `notice_files_notice` (`notice_id`,`sort_order`),
  KEY `notice_files_family` (`family`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
