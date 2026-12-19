-- federation: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `signing_keys` (
  `id` varchar(191) NOT NULL,
  `private_pem` varchar(4000) NOT NULL,
  `public_pem` varchar(4000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `federation_activities` (
  `id` varchar(191) NOT NULL,
  `activity_type` varchar(1000) NOT NULL,
  `object_id` varchar(1000) DEFAULT NULL,
  `body` varchar(4000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `undone` smallint NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `federation_received` (
  `id` varchar(191) NOT NULL,
  `actor` varchar(1000) NOT NULL,
  `activity_type` varchar(1000) NOT NULL,
  `body` varchar(4000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `read_at` varchar(32) DEFAULT NULL,
  `undone` smallint NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `federation_objects` (
  `id` varchar(191) NOT NULL,
  `actor` varchar(1000) NOT NULL,
  `object_type` varchar(1000) NOT NULL,
  `content` varchar(4000) NOT NULL,
  `url` varchar(1000) NOT NULL,
  `in_reply_to` varchar(191) DEFAULT NULL,
  `published_at` varchar(191) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `local` smallint NOT NULL DEFAULT '0',
  `deleted` smallint NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`),
  KEY `federation_reader` (`published_at`),
  KEY `federation_objects_replies` (`in_reply_to`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `federation_deliveries` (
  `id` varchar(191) NOT NULL,
  `activity_id` varchar(191) NOT NULL,
  `inbox` varchar(191) NOT NULL,
  `attempts` bigint NOT NULL DEFAULT '0',
  `next_attempt_at` varchar(32) NOT NULL,
  `delivered_at` varchar(32) DEFAULT NULL,
  `last_error` varchar(1000) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `activity_id` (`activity_id`,`inbox`),
  CONSTRAINT `federation_deliveries_activity_id_fk` FOREIGN KEY (`activity_id`) REFERENCES `federation_activities` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `federation_actors` (
  `actor` varchar(191) NOT NULL,
  `handle` varchar(1000) NOT NULL,
  `name` varchar(1000) DEFAULT NULL,
  `avatar` varchar(1000) DEFAULT NULL,
  `summary` varchar(4000) DEFAULT NULL,
  `url` varchar(1000) DEFAULT NULL,
  `followers` bigint DEFAULT NULL,
  `following` bigint DEFAULT NULL,
  `posts` bigint DEFAULT NULL,
  `fetched_at` varchar(32) NOT NULL,
  PRIMARY KEY (`actor`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `federation_interactions` (
  `id` varchar(191) NOT NULL,
  `actor` varchar(191) NOT NULL,
  `object` varchar(191) NOT NULL,
  `kind` varchar(191) NOT NULL,
  `activity` varchar(4000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `federation_interactions_unique` (`actor`,`object`,`kind`),
  KEY `federation_interactions_object` (`object`,`kind`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `federation_relations` (
  `kind` varchar(16) NOT NULL,
  `actor` varchar(191) NOT NULL,
  `inbox` varchar(1000) NOT NULL DEFAULT '',
  `follow_id` varchar(1000) NOT NULL DEFAULT '',
  `accepted` smallint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`kind`,`actor`),
  KEY `federation_relations_created_idx` (`kind`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
