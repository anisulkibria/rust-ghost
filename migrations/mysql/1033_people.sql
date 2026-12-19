-- people: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `people` (
  `id` varchar(24) NOT NULL,
  `slug` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL,
  `title` varchar(160) NOT NULL DEFAULT '',
  `bio` varchar(5000) NOT NULL DEFAULT '',
  `photo` varchar(500) NOT NULL DEFAULT '',
  `email` varchar(191) NOT NULL DEFAULT '',
  `phone` varchar(40) NOT NULL DEFAULT '',
  `website` varchar(500) NOT NULL DEFAULT '',
  `links` varchar(2000) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`),
  KEY `people_status_idx` (`status`,`sort_order`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `people_roles` (
  `id` varchar(24) NOT NULL,
  `person_id` varchar(24) NOT NULL,
  `app` varchar(16) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `sort_order` bigint NOT NULL DEFAULT '0',
  `department_id` varchar(24) DEFAULT NULL,
  `kind` varchar(20) NOT NULL DEFAULT '',
  `data` mediumtext,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `people_roles_person_idx` (`person_id`),
  KEY `people_roles_app_idx` (`app`,`status`,`sort_order`),
  KEY `people_roles_department_idx` (`department_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
