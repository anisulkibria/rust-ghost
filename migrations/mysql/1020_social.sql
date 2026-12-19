-- social: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `social_accounts` (
  `id` varchar(24) NOT NULL,
  `network` varchar(20) NOT NULL,
  `name` varchar(191) NOT NULL DEFAULT '',
  `credentials` varchar(4000) NOT NULL,
  `auto_share` smallint NOT NULL DEFAULT '0',
  `template` varchar(1000) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'untested',
  `last_error` varchar(500) NOT NULL DEFAULT '',
  `last_checked_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `social_shares` (
  `id` varchar(24) NOT NULL,
  `account_id` varchar(24) NOT NULL,
  `post_id` varchar(24) NOT NULL,
  `body` varchar(5000) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'queued',
  `trigger_kind` varchar(20) NOT NULL DEFAULT 'manual',
  `send_at` varchar(32) DEFAULT NULL,
  `sent_at` varchar(32) DEFAULT NULL,
  `remote_id` varchar(191) NOT NULL DEFAULT '',
  `remote_url` varchar(500) NOT NULL DEFAULT '',
  `error` varchar(500) NOT NULL DEFAULT '',
  `attempts` int NOT NULL DEFAULT '0',
  `created_by` varchar(24) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `social_shares_status_idx` (`status`,`send_at`),
  KEY `social_shares_post_idx` (`post_id`),
  KEY `social_shares_created_idx` (`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
