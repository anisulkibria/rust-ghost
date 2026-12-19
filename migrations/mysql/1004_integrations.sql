-- integrations: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `integrations` (
  `id` varchar(191) NOT NULL,
  `type` varchar(50) NOT NULL DEFAULT 'custom',
  `name` varchar(191) NOT NULL,
  `slug` varchar(191) NOT NULL,
  `icon_image` varchar(2000) DEFAULT NULL,
  `description` varchar(2000) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `webhooks` (
  `id` varchar(191) NOT NULL,
  `event` varchar(50) NOT NULL,
  `target_url` varchar(2000) NOT NULL,
  `name` varchar(191) DEFAULT NULL,
  `secret` varchar(191) DEFAULT NULL,
  `api_version` varchar(50) NOT NULL DEFAULT 'v2',
  `integration_id` varchar(191) NOT NULL,
  `last_triggered_at` varchar(32) DEFAULT NULL,
  `last_triggered_status` varchar(50) DEFAULT NULL,
  `last_triggered_error` varchar(50) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `webhooks_integration_id_fk` (`integration_id`),
  CONSTRAINT `webhooks_integration_id_fk` FOREIGN KEY (`integration_id`) REFERENCES `integrations` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `api_keys` (
  `id` varchar(191) NOT NULL,
  `type` varchar(50) NOT NULL,
  `secret` varchar(191) NOT NULL,
  `role_id` varchar(24) DEFAULT NULL,
  `integration_id` varchar(191) DEFAULT NULL,
  `user_id` varchar(24) DEFAULT NULL,
  `last_seen_at` varchar(32) DEFAULT NULL,
  `last_seen_version` varchar(50) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `secret` (`secret`),
  KEY `api_keys_integration_id_fk` (`integration_id`),
  CONSTRAINT `api_keys_integration_id_fk` FOREIGN KEY (`integration_id`) REFERENCES `integrations` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `email_verifications` (
  `token_hash` varchar(191) NOT NULL,
  `resource_type` varchar(1000) NOT NULL,
  `resource_id` varchar(1000) NOT NULL,
  `field` varchar(1000) NOT NULL,
  `value` varchar(4000) NOT NULL,
  `expires_at` varchar(32) NOT NULL,
  PRIMARY KEY (`token_hash`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `app_installations` (
  `id` varchar(191) NOT NULL,
  `manifest` varchar(4000) NOT NULL,
  `status` varchar(191) NOT NULL DEFAULT 'active',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `app_id` varchar(191) DEFAULT NULL,
  `manifest_url` varchar(1000) DEFAULT NULL,
  `digest` varchar(1000) DEFAULT NULL,
  `revision` bigint NOT NULL DEFAULT '0',
  `app_installations_app_active` varchar(191) GENERATED ALWAYS AS (if((`status` <> _utf8mb4'uninstalled'),`app_id`,NULL)) VIRTUAL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `app_installations_app` (`app_installations_app_active`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `analytics_jobs` (
  `id` varchar(191) NOT NULL,
  `email_id` varchar(191) NOT NULL,
  `begin_at` varchar(32) NOT NULL,
  `end_at` varchar(32) NOT NULL,
  `status` varchar(191) NOT NULL DEFAULT 'pending',
  `cursor` varchar(1000) DEFAULT NULL,
  `error` varchar(1000) DEFAULT NULL,
  `updated_at` varchar(32) NOT NULL,
  `attempts` bigint NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`),
  KEY `analytics_jobs_email_id_fk` (`email_id`),
  CONSTRAINT `analytics_jobs_email_id_fk` FOREIGN KEY (`email_id`) REFERENCES `emails` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `app_manifest_history` (
  `id` varchar(191) NOT NULL,
  `installation_id` varchar(191) NOT NULL,
  `manifest_url` varchar(1000) NOT NULL,
  `manifest` varchar(4000) NOT NULL,
  `digest` varchar(1000) NOT NULL,
  `source` varchar(4000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `app_manifest_history_installation_id_fk` (`installation_id`),
  CONSTRAINT `app_manifest_history_installation_id_fk` FOREIGN KEY (`installation_id`) REFERENCES `app_installations` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
