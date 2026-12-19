-- builder: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `builder_layouts` (
  `post_id` varchar(191) NOT NULL,
  `data` mediumtext NOT NULL,
  `html` mediumtext NOT NULL,
  `active` smallint NOT NULL DEFAULT '1',
  `updated_by` varchar(24) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`post_id`),
  CONSTRAINT `builder_layouts_post_fk` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `builder_revisions` (
  `id` varchar(24) NOT NULL,
  `post_id` varchar(191) NOT NULL,
  `data` mediumtext NOT NULL,
  `created_by` varchar(24) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `builder_revisions_post_idx` (`post_id`,`created_at`),
  CONSTRAINT `builder_revisions_post_fk` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `builder_templates` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `kind` varchar(16) NOT NULL DEFAULT 'section',
  `data` mediumtext NOT NULL,
  `created_by` varchar(24) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `options` varchar(4000) NOT NULL DEFAULT '{}',
  `active` smallint NOT NULL DEFAULT '0',
  `html` mediumtext,
  PRIMARY KEY (`id`),
  KEY `builder_templates_kind_idx` (`kind`,`active`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
