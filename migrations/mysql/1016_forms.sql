-- forms: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `forms` (
  `id` varchar(24) NOT NULL,
  `name` varchar(191) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `fields` mediumtext NOT NULL,
  `submit_label` varchar(100) NOT NULL DEFAULT 'Send',
  `success_message` varchar(500) NOT NULL DEFAULT '',
  `notify_emails` varchar(1000) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `success_action` varchar(20) NOT NULL DEFAULT 'message',
  `success_url` varchar(2000) NOT NULL DEFAULT '',
  `success_link_label` varchar(100) NOT NULL DEFAULT '',
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `form_submissions` (
  `id` varchar(24) NOT NULL,
  `form_id` varchar(24) NOT NULL,
  `form_name` varchar(191) NOT NULL,
  `data` mediumtext NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'new',
  `nonce` varchar(32) NOT NULL,
  `ip` varchar(64) DEFAULT NULL,
  `user_agent` varchar(300) DEFAULT NULL,
  `page_path` varchar(500) DEFAULT NULL,
  `member_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `nonce` (`nonce`),
  KEY `form_submissions_form` (`form_id`,`created_at`),
  KEY `form_submissions_status` (`status`,`created_at`),
  KEY `form_submissions_created` (`created_at`),
  CONSTRAINT `form_submissions_form_fk` FOREIGN KEY (`form_id`) REFERENCES `forms` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
