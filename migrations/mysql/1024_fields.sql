-- fields: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `custom_field_groups` (
  `id` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL,
  `description` varchar(500) NOT NULL DEFAULT '',
  `location` varchar(10) NOT NULL DEFAULT 'post',
  `tag` varchar(191) NOT NULL DEFAULT '',
  `fields` mediumtext NOT NULL,
  `active` smallint NOT NULL DEFAULT '1',
  `sort_order` int NOT NULL DEFAULT '0',
  `source` varchar(191) NOT NULL DEFAULT '',
  `created_at` varchar(30) NOT NULL,
  `updated_at` varchar(30) NOT NULL,
  `themes` varchar(1000) NOT NULL DEFAULT '',
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
