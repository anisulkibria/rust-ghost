-- workflows: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `workflow_items` (
  `post_id` varchar(24) NOT NULL,
  `stage` varchar(30) NOT NULL,
  `assignee_id` varchar(24) DEFAULT NULL,
  `reviewer_id` varchar(24) DEFAULT NULL,
  `due_on` varchar(10) DEFAULT NULL,
  `priority` varchar(10) NOT NULL DEFAULT 'normal',
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`post_id`),
  KEY `workflow_items_assignee_idx` (`assignee_id`),
  KEY `workflow_items_due_idx` (`due_on`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `workflow_checks` (
  `post_id` varchar(24) NOT NULL,
  `check_key` varchar(80) NOT NULL,
  `done_by` varchar(24) NOT NULL DEFAULT '',
  `done_at` varchar(32) NOT NULL,
  PRIMARY KEY (`post_id`,`check_key`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `workflow_notes` (
  `id` varchar(24) NOT NULL,
  `post_id` varchar(24) NOT NULL,
  `author_id` varchar(24) NOT NULL,
  `body` varchar(2000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `workflow_notes_post_idx` (`post_id`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
