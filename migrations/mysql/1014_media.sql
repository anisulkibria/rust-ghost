-- media: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `media_meta` (
  `path` varchar(400) NOT NULL,
  `kind` varchar(10) NOT NULL,
  `title` varchar(191) NOT NULL DEFAULT '',
  `alt` varchar(300) NOT NULL DEFAULT '',
  `caption` varchar(500) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`path`),
  KEY `media_meta_kind` (`kind`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
