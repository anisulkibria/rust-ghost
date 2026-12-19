-- cookies: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `cookie_declarations` (
  `id` varchar(24) NOT NULL,
  `name` varchar(100) NOT NULL,
  `provider` varchar(100) NOT NULL DEFAULT '',
  `category` varchar(20) NOT NULL DEFAULT 'necessary',
  `duration` varchar(40) NOT NULL DEFAULT '',
  `purpose` varchar(300) NOT NULL DEFAULT '',
  `tracker_key` varchar(40) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `cookie_consents` (
  `id` varchar(24) NOT NULL,
  `consent_id` varchar(36) NOT NULL,
  `action` varchar(20) NOT NULL,
  `categories` varchar(80) NOT NULL,
  `revision` int NOT NULL DEFAULT '1',
  `gpc` smallint NOT NULL DEFAULT '0',
  `page` varchar(300) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `cookie_consents_created_idx` (`created_at`),
  KEY `cookie_consents_consent_idx` (`consent_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
