-- reviews: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `reviews` (
  `id` varchar(24) NOT NULL,
  `subject` varchar(20) NOT NULL DEFAULT 'site',
  `subject_id` varchar(24) NOT NULL DEFAULT '',
  `member_id` varchar(24) NOT NULL DEFAULT '',
  `author` varchar(120) NOT NULL DEFAULT '',
  `email` varchar(191) NOT NULL DEFAULT '',
  `role` varchar(120) NOT NULL DEFAULT '',
  `company` varchar(120) NOT NULL DEFAULT '',
  `photo` varchar(500) NOT NULL DEFAULT '',
  `rating` int NOT NULL DEFAULT '5',
  `title` varchar(160) NOT NULL DEFAULT '',
  `body` varchar(5000) NOT NULL DEFAULT '',
  `source` varchar(20) NOT NULL DEFAULT 'site',
  `status` varchar(20) NOT NULL DEFAULT 'published',
  `featured` smallint NOT NULL DEFAULT '0',
  `sort_order` int NOT NULL DEFAULT '0',
  `reply` varchar(2000) NOT NULL DEFAULT '',
  `replied_at` varchar(32) NOT NULL DEFAULT '',
  `ip_hash` varchar(64) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `reviews_subject_idx` (`subject`,`subject_id`,`status`),
  KEY `reviews_status_idx` (`status`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
