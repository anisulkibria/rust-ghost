-- demos: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `dummy_batches` (
  `id` varchar(24) NOT NULL,
  `label` varchar(20) NOT NULL,
  `summary` varchar(300) NOT NULL,
  `created_by` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `dummy_items` (
  `id` varchar(24) NOT NULL,
  `batch_id` varchar(24) NOT NULL,
  `kind` varchar(20) NOT NULL,
  `item_id` varchar(600) NOT NULL,
  `fingerprint` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `detail` mediumtext,
  PRIMARY KEY (`id`),
  KEY `dummy_items_batch_idx` (`batch_id`),
  KEY `dummy_items_kind_idx` (`kind`,`item_id`(191))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
