-- categories: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `categories` (
  `id` varchar(24) NOT NULL,
  `app` varchar(16) NOT NULL,
  `board_id` varchar(24) NOT NULL DEFAULT '',
  `name` varchar(120) NOT NULL,
  `slug` varchar(120) NOT NULL,
  `description` varchar(600) NOT NULL DEFAULT '',
  `tint` varchar(20) NOT NULL DEFAULT 'blue',
  `image` varchar(500) NOT NULL DEFAULT '',
  `sort_order` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `categories_app_board_slug` (`app`,`board_id`,`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
