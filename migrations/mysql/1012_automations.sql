-- automations: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `automations` (
  `id` varchar(191) NOT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'inactive',
  `name` varchar(191) NOT NULL,
  `description` varchar(2000) NOT NULL DEFAULT '',
  `slug` varchar(191) DEFAULT NULL,
  `trigger_tier_scope` varchar(50) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`),
  KEY `automations_status_idx` (`status`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `automation_trigger_tiers` (
  `automation_id` varchar(191) NOT NULL,
  `product_id` varchar(191) NOT NULL,
  UNIQUE KEY `automation_trigger_tiers_unique` (`automation_id`,`product_id`),
  KEY `automation_trigger_tiers_product_id_fk2` (`product_id`),
  CONSTRAINT `automation_trigger_tiers_automation_id_fk` FOREIGN KEY (`automation_id`) REFERENCES `automations` (`id`) ON DELETE CASCADE,
  CONSTRAINT `automation_trigger_tiers_product_id_fk2` FOREIGN KEY (`product_id`) REFERENCES `products` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `automation_actions` (
  `id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `deleted_at` varchar(32) DEFAULT NULL,
  `automation_id` varchar(191) NOT NULL,
  `type` varchar(50) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `automation_actions_automation_idx` (`automation_id`,`deleted_at`),
  CONSTRAINT `automation_actions_automation_id_fk` FOREIGN KEY (`automation_id`) REFERENCES `automations` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `automation_action_revisions` (
  `id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `action_id` varchar(191) NOT NULL,
  `wait_hours` bigint unsigned DEFAULT NULL,
  `email_subject` varchar(300) DEFAULT NULL,
  `email_lexical` mediumtext,
  `email_design_setting_id` varchar(24) DEFAULT NULL,
  `email_sent_count` bigint unsigned DEFAULT NULL,
  `email_opened_count` bigint unsigned DEFAULT NULL,
  `email_clicked_count` bigint unsigned DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `automation_action_revisions_unique` (`created_at`,`action_id`),
  KEY `automation_action_revisions_action_idx` (`action_id`,`created_at`),
  CONSTRAINT `automation_action_revisions_action_id_fk` FOREIGN KEY (`action_id`) REFERENCES `automation_actions` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `automation_action_edges` (
  `source_action_id` varchar(191) NOT NULL,
  `target_action_id` varchar(191) NOT NULL,
  PRIMARY KEY (`source_action_id`,`target_action_id`),
  KEY `automation_action_edges_target_idx` (`target_action_id`),
  CONSTRAINT `automation_action_edges_source_action_id_fk` FOREIGN KEY (`source_action_id`) REFERENCES `automation_actions` (`id`),
  CONSTRAINT `automation_action_edges_target_action_id_fk2` FOREIGN KEY (`target_action_id`) REFERENCES `automation_actions` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `automation_runs` (
  `id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `automation_id` varchar(191) NOT NULL,
  `member_id` varchar(191) DEFAULT NULL,
  `member_email` varchar(191) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `automation_runs_automation_idx` (`automation_id`,`created_at`),
  KEY `automation_runs_member_idx` (`member_id`),
  KEY `automation_runs_updated_idx` (`updated_at`),
  CONSTRAINT `automation_runs_automation_id_fk` FOREIGN KEY (`automation_id`) REFERENCES `automations` (`id`),
  CONSTRAINT `automation_runs_member_id_fk2` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `automation_run_steps` (
  `id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `automation_run_id` varchar(191) NOT NULL,
  `automation_action_revision_id` varchar(191) NOT NULL,
  `ready_at` varchar(32) NOT NULL,
  `step_attempts` bigint unsigned NOT NULL DEFAULT '0',
  `started_at` varchar(32) DEFAULT NULL,
  `finished_at` varchar(32) DEFAULT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'pending',
  `locked_by` varchar(191) DEFAULT NULL,
  `locked_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `automation_run_steps_ready_idx` (`status`,`ready_at`,`created_at`,`id`),
  KEY `automation_run_steps_run_idx` (`automation_run_id`,`created_at`),
  KEY `automation_run_steps_updated_idx` (`updated_at`),
  KEY `automation_run_steps_automation_action_revision_id_fk2` (`automation_action_revision_id`),
  CONSTRAINT `automation_run_steps_automation_action_revision_id_fk2` FOREIGN KEY (`automation_action_revision_id`) REFERENCES `automation_action_revisions` (`id`),
  CONSTRAINT `automation_run_steps_automation_run_id_fk` FOREIGN KEY (`automation_run_id`) REFERENCES `automation_runs` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `automated_email_recipients` (
  `id` varchar(191) NOT NULL,
  `automated_email_id` varchar(24) DEFAULT NULL,
  `automation_action_revision_id` varchar(191) DEFAULT NULL,
  `automation_run_step_id` varchar(191) DEFAULT NULL,
  `member_id` varchar(24) NOT NULL,
  `member_uuid` varchar(36) NOT NULL,
  `member_email` varchar(191) NOT NULL,
  `member_name` varchar(191) DEFAULT NULL,
  `mailgun_message_id` varchar(1000) DEFAULT NULL,
  `delivered_at` varchar(32) DEFAULT NULL,
  `opened_at` varchar(32) DEFAULT NULL,
  `clicked_at` varchar(32) DEFAULT NULL,
  `track_opens` smallint NOT NULL DEFAULT '0',
  `track_clicks` smallint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `automated_email_recipients_member_idx` (`member_id`),
  KEY `automated_email_recipients_revision_idx` (`automation_action_revision_id`),
  KEY `automated_email_recipients_automation_run_step_id_fk2` (`automation_run_step_id`),
  CONSTRAINT `automated_email_recipients_automation_action_revision_id_fk` FOREIGN KEY (`automation_action_revision_id`) REFERENCES `automation_action_revisions` (`id`),
  CONSTRAINT `automated_email_recipients_automation_run_step_id_fk2` FOREIGN KEY (`automation_run_step_id`) REFERENCES `automation_run_steps` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `automation_tracking` (
  `token` varchar(191) NOT NULL,
  `revision_id` varchar(191) NOT NULL,
  `member_uuid` varchar(191) NOT NULL,
  `send_id` varchar(191) NOT NULL DEFAULT '',
  `opened_at` varchar(32) DEFAULT NULL,
  `clicked_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`token`),
  UNIQUE KEY `revision_id` (`revision_id`,`member_uuid`,`send_id`),
  CONSTRAINT `automation_tracking_revision_id_fk` FOREIGN KEY (`revision_id`) REFERENCES `automation_action_revisions` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `automation_links` (
  `id` varchar(191) NOT NULL,
  `revision_id` varchar(191) NOT NULL,
  `url` varchar(191) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `revision_id` (`revision_id`,`url`),
  CONSTRAINT `automation_links_revision_id_fk` FOREIGN KEY (`revision_id`) REFERENCES `automation_action_revisions` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `automation_link_clicks` (
  `link_id` varchar(191) NOT NULL,
  `token` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`link_id`,`token`),
  KEY `automation_link_clicks_token_fk2` (`token`),
  CONSTRAINT `automation_link_clicks_link_id_fk` FOREIGN KEY (`link_id`) REFERENCES `automation_links` (`id`),
  CONSTRAINT `automation_link_clicks_token_fk2` FOREIGN KEY (`token`) REFERENCES `automation_tracking` (`token`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
