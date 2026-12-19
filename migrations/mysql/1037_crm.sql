-- crm: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `crm_contacts` (
  `id` varchar(24) NOT NULL,
  `email` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL DEFAULT '',
  `phone` varchar(50) NOT NULL DEFAULT '',
  `job_title` varchar(120) NOT NULL DEFAULT '',
  `company_id` varchar(24) DEFAULT NULL,
  `member_id` varchar(24) DEFAULT NULL,
  `owner_id` varchar(24) DEFAULT NULL,
  `stage` varchar(20) NOT NULL DEFAULT 'lead',
  `score` int NOT NULL DEFAULT '0',
  `manual_score` int NOT NULL DEFAULT '0',
  `source` varchar(40) NOT NULL DEFAULT '',
  `tags` varchar(500) NOT NULL DEFAULT '',
  `city` varchar(100) NOT NULL DEFAULT '',
  `country` varchar(100) NOT NULL DEFAULT '',
  `website` varchar(300) NOT NULL DEFAULT '',
  `notes` mediumtext,
  `unsubscribed` smallint NOT NULL DEFAULT '0',
  `unsub_token` varchar(64) NOT NULL,
  `last_activity_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `email` (`email`),
  KEY `crm_contacts_stage_idx` (`stage`),
  KEY `crm_contacts_company_idx` (`company_id`),
  KEY `crm_contacts_owner_idx` (`owner_id`),
  KEY `crm_contacts_member_idx` (`member_id`),
  KEY `crm_contacts_unsub_idx` (`unsub_token`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `crm_companies` (
  `id` varchar(24) NOT NULL,
  `name` varchar(191) NOT NULL,
  `domain` varchar(191) NOT NULL DEFAULT '',
  `industry` varchar(100) NOT NULL DEFAULT '',
  `size` varchar(40) NOT NULL DEFAULT '',
  `phone` varchar(50) NOT NULL DEFAULT '',
  `city` varchar(100) NOT NULL DEFAULT '',
  `country` varchar(100) NOT NULL DEFAULT '',
  `owner_id` varchar(24) DEFAULT NULL,
  `notes` mediumtext,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `crm_companies_domain_idx` (`domain`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `crm_deals` (
  `id` varchar(24) NOT NULL,
  `title` varchar(191) NOT NULL,
  `value_cents` bigint NOT NULL DEFAULT '0',
  `currency` varchar(3) NOT NULL DEFAULT 'USD',
  `stage` varchar(40) NOT NULL,
  `status` varchar(10) NOT NULL DEFAULT 'open',
  `contact_id` varchar(24) DEFAULT NULL,
  `company_id` varchar(24) DEFAULT NULL,
  `owner_id` varchar(24) DEFAULT NULL,
  `expected_close` varchar(32) DEFAULT NULL,
  `lost_reason` varchar(300) NOT NULL DEFAULT '',
  `position` int NOT NULL DEFAULT '0',
  `notes` mediumtext,
  `closed_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `crm_deals_stage_idx` (`status`,`stage`,`position`),
  KEY `crm_deals_contact_idx` (`contact_id`),
  KEY `crm_deals_company_idx` (`company_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `crm_activities` (
  `id` varchar(24) NOT NULL,
  `kind` varchar(20) NOT NULL,
  `subject` varchar(300) NOT NULL DEFAULT '',
  `body` mediumtext,
  `contact_id` varchar(24) DEFAULT NULL,
  `company_id` varchar(24) DEFAULT NULL,
  `deal_id` varchar(24) DEFAULT NULL,
  `owner_id` varchar(24) DEFAULT NULL,
  `created_by` varchar(24) DEFAULT NULL,
  `due_at` varchar(32) DEFAULT NULL,
  `done_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `crm_activities_contact_idx` (`contact_id`,`created_at`),
  KEY `crm_activities_deal_idx` (`deal_id`),
  KEY `crm_activities_company_idx` (`company_id`),
  KEY `crm_activities_task_idx` (`kind`,`done_at`,`due_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `crm_events` (
  `id` varchar(24) NOT NULL,
  `contact_id` varchar(24) NOT NULL,
  `kind` varchar(40) NOT NULL,
  `ref` varchar(80) NOT NULL,
  `title` varchar(300) NOT NULL DEFAULT '',
  `detail` varchar(500) NOT NULL DEFAULT '',
  `link` varchar(300) NOT NULL DEFAULT '',
  `points` int NOT NULL DEFAULT '0',
  `processed` smallint NOT NULL DEFAULT '0',
  `occurred_at` varchar(32) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `crm_events_ref_idx` (`kind`,`ref`),
  KEY `crm_events_contact_idx` (`contact_id`,`occurred_at`),
  KEY `crm_events_queue_idx` (`processed`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `crm_segments` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `rules` mediumtext,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `crm_journeys` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `description` varchar(300) NOT NULL DEFAULT '',
  `status` varchar(10) NOT NULL DEFAULT 'draft',
  `trigger_def` mediumtext,
  `steps` mediumtext,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `crm_journey_runs` (
  `id` varchar(24) NOT NULL,
  `journey_id` varchar(24) NOT NULL,
  `contact_id` varchar(24) NOT NULL,
  `step` int NOT NULL DEFAULT '0',
  `status` varchar(10) NOT NULL DEFAULT 'waiting',
  `wake_at` varchar(32) NOT NULL,
  `last_error` varchar(500) NOT NULL DEFAULT '',
  `attempts` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `crm_journey_runs_once_idx` (`journey_id`,`contact_id`),
  KEY `crm_journey_runs_due_idx` (`status`,`wake_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
