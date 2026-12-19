-- popups: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `popups` (
  `id` varchar(24) NOT NULL,
  `name` varchar(191) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'draft',
  `kind` varchar(20) NOT NULL DEFAULT 'modal',
  `heading` varchar(191) NOT NULL DEFAULT '',
  `body` varchar(1000) NOT NULL DEFAULT '',
  `button_label` varchar(100) NOT NULL DEFAULT '',
  `button_url` varchar(500) NOT NULL DEFAULT '',
  `success_message` varchar(500) NOT NULL DEFAULT '',
  `capture_email` smallint NOT NULL DEFAULT '1',
  `capture_name` smallint NOT NULL DEFAULT '0',
  `trigger_kind` varchar(20) NOT NULL DEFAULT 'delay',
  `trigger_value` int NOT NULL DEFAULT '5',
  `frequency` varchar(20) NOT NULL DEFAULT 'once',
  `frequency_days` int NOT NULL DEFAULT '0',
  `audience` varchar(20) NOT NULL DEFAULT 'logged_out',
  `targeting` varchar(20) NOT NULL DEFAULT 'everywhere',
  `paths` varchar(4000) NOT NULL DEFAULT '',
  `starts_at` varchar(32) DEFAULT NULL,
  `ends_at` varchar(32) DEFAULT NULL,
  `impressions` bigint NOT NULL DEFAULT '0',
  `submissions` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `surface` varchar(20) NOT NULL DEFAULT 'any',
  PRIMARY KEY (`id`),
  KEY `popups_status_idx` (`status`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `popup_leads` (
  `id` varchar(24) NOT NULL,
  `popup_id` varchar(24) NOT NULL,
  `email` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL DEFAULT '',
  `source_url` varchar(500) NOT NULL DEFAULT '',
  `member_id` varchar(24) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `popup_leads_popup_idx` (`popup_id`,`created_at`),
  KEY `popup_leads_email_idx` (`popup_id`,`email`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
