-- email: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `newsletters` (
  `id` varchar(191) NOT NULL,
  `uuid` varchar(36) DEFAULT NULL,
  `name` varchar(191) NOT NULL,
  `description` varchar(2000) DEFAULT NULL,
  `feedback_enabled` smallint NOT NULL DEFAULT '0',
  `slug` varchar(191) NOT NULL,
  `sender_name` varchar(191) DEFAULT NULL,
  `sender_email` varchar(191) DEFAULT NULL,
  `sender_reply_to` varchar(191) NOT NULL DEFAULT 'newsletter',
  `status` varchar(50) NOT NULL DEFAULT 'active',
  `visibility` varchar(50) NOT NULL DEFAULT 'members',
  `subscribe_on_signup` smallint NOT NULL DEFAULT '1',
  `sort_order` bigint unsigned NOT NULL DEFAULT '0',
  `header_image` varchar(2000) DEFAULT NULL,
  `show_header_icon` smallint NOT NULL DEFAULT '1',
  `show_header_title` smallint NOT NULL DEFAULT '1',
  `show_excerpt` smallint NOT NULL DEFAULT '0',
  `show_feature_image` smallint NOT NULL DEFAULT '1',
  `footer_content` varchar(4000) DEFAULT NULL,
  `show_badge` smallint NOT NULL DEFAULT '1',
  `show_header_name` smallint NOT NULL DEFAULT '1',
  `show_post_title_section` smallint NOT NULL DEFAULT '1',
  `show_comment_cta` smallint NOT NULL DEFAULT '1',
  `show_subscription_details` smallint NOT NULL DEFAULT '0',
  `show_latest_posts` smallint NOT NULL DEFAULT '0',
  `show_share_button` smallint NOT NULL DEFAULT '0',
  `background_color` varchar(50) NOT NULL DEFAULT 'light',
  `post_title_color` varchar(50) DEFAULT NULL,
  `header_background_color` varchar(50) NOT NULL DEFAULT 'transparent',
  `section_title_color` varchar(50) DEFAULT NULL,
  `divider_color` varchar(50) DEFAULT NULL,
  `button_color` varchar(50) DEFAULT 'accent',
  `link_color` varchar(50) DEFAULT 'accent',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  `title_font_category` varchar(191) NOT NULL DEFAULT 'sans_serif',
  `title_alignment` varchar(191) NOT NULL DEFAULT 'center',
  `title_font_weight` varchar(50) NOT NULL DEFAULT 'bold',
  `body_font_category` varchar(191) NOT NULL DEFAULT 'sans_serif',
  `link_style` varchar(50) NOT NULL DEFAULT 'underline',
  `button_style` varchar(50) NOT NULL DEFAULT 'fill',
  `button_corners` varchar(50) NOT NULL DEFAULT 'rounded',
  `image_corners` varchar(50) NOT NULL DEFAULT 'square',
  PRIMARY KEY (`id`),
  UNIQUE KEY `name` (`name`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `members_newsletters` (
  `id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `newsletter_id` varchar(191) NOT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'confirmed',
  PRIMARY KEY (`id`),
  KEY `members_newsletters_member_id_fk` (`member_id`),
  KEY `members_newsletters_newsletter_id_fk2` (`newsletter_id`),
  CONSTRAINT `members_newsletters_member_id_fk` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE,
  CONSTRAINT `members_newsletters_newsletter_id_fk2` FOREIGN KEY (`newsletter_id`) REFERENCES `newsletters` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `emails` (
  `id` varchar(191) NOT NULL,
  `post_id` varchar(24) NOT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'pending',
  `recipient_filter` mediumtext,
  `error` varchar(2000) DEFAULT NULL,
  `error_data` mediumtext,
  `email_count` bigint unsigned NOT NULL DEFAULT '0',
  `delivered_count` bigint unsigned NOT NULL DEFAULT '0',
  `opened_count` bigint unsigned NOT NULL DEFAULT '0',
  `failed_count` bigint unsigned NOT NULL DEFAULT '0',
  `subject` varchar(300) DEFAULT NULL,
  `from` varchar(2000) DEFAULT NULL,
  `reply_to` varchar(2000) DEFAULT NULL,
  `html` mediumtext,
  `plaintext` mediumtext,
  `source` mediumtext,
  `track_opens` smallint NOT NULL DEFAULT '0',
  `track_clicks` smallint NOT NULL DEFAULT '0',
  `feedback_enabled` smallint NOT NULL DEFAULT '0',
  `submitted_at` varchar(32) DEFAULT NULL,
  `newsletter_id` varchar(191) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  `uuid` varchar(36) DEFAULT NULL,
  `source_type` varchar(50) DEFAULT NULL,
  `candidate_count` bigint unsigned DEFAULT NULL,
  `preflight_email_count` bigint unsigned DEFAULT NULL,
  `preparation_excluded_count` bigint unsigned DEFAULT NULL,
  `prepared_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `post_id` (`post_id`),
  KEY `emails_newsletter_id_fk` (`newsletter_id`),
  CONSTRAINT `emails_newsletter_id_fk` FOREIGN KEY (`newsletter_id`) REFERENCES `newsletters` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `email_batches` (
  `id` varchar(191) NOT NULL,
  `email_id` varchar(191) NOT NULL,
  `provider_id` varchar(191) DEFAULT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'submitted',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  `member_segment` varchar(2000) DEFAULT NULL,
  `recipient_count` bigint unsigned NOT NULL DEFAULT '0',
  `submitted_count` bigint unsigned NOT NULL DEFAULT '0',
  `error_status_code` bigint DEFAULT NULL,
  `error_message` varchar(2000) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `email_batches_email_idx` (`email_id`),
  CONSTRAINT `email_batches_email_id_fk` FOREIGN KEY (`email_id`) REFERENCES `emails` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `email_recipients` (
  `id` varchar(191) NOT NULL,
  `email_id` varchar(191) NOT NULL,
  `member_id` varchar(24) DEFAULT NULL,
  `batch_id` varchar(24) DEFAULT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'pending',
  `delivered_at` varchar(32) DEFAULT NULL,
  `opened_at` varchar(32) DEFAULT NULL,
  `failed_at` varchar(32) DEFAULT NULL,
  `error_code` bigint DEFAULT NULL,
  `error` varchar(2000) DEFAULT NULL,
  `email_address` varchar(191) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  `member_uuid` varchar(36) DEFAULT NULL,
  `mailgun_message_id` varchar(191) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `email_recipients_email_member_idx` (`email_id`,`member_id`),
  KEY `email_recipients_uuid_idx` (`email_id`,`member_uuid`),
  KEY `email_recipients_provider_idx` (`mailgun_message_id`),
  KEY `email_recipients_batch_idx` (`batch_id`),
  CONSTRAINT `email_recipients_email_id_fk` FOREIGN KEY (`email_id`) REFERENCES `emails` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `email_recipient_failures` (
  `id` varchar(191) NOT NULL,
  `email_id` varchar(191) NOT NULL,
  `email_recipient_id` varchar(24) DEFAULT NULL,
  `member_id` varchar(24) DEFAULT NULL,
  `message` varchar(2000) DEFAULT NULL,
  `failed_at` varchar(32) DEFAULT NULL,
  `batch_id` varchar(24) DEFAULT NULL,
  `code` bigint DEFAULT NULL,
  `enhanced_code` varchar(50) DEFAULT NULL,
  `severity` varchar(50) DEFAULT NULL,
  `event_id` varchar(191) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `email_recipient_failures_event_idx` (`event_id`),
  KEY `email_recipient_failures_email_idx` (`email_id`),
  CONSTRAINT `email_recipient_failures_email_id_fk` FOREIGN KEY (`email_id`) REFERENCES `emails` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `email_suppressions` (
  `email` varchar(191) NOT NULL,
  `reason` varchar(1000) NOT NULL,
  `provider` varchar(191) NOT NULL DEFAULT 'local',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`email`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `email_delivery_events` (
  `id` varchar(191) NOT NULL,
  `event_type` varchar(1000) NOT NULL,
  `email` varchar(1000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `newsletter_links` (
  `id` varchar(191) NOT NULL,
  `post_id` varchar(191) NOT NULL,
  `from_url` varchar(191) NOT NULL,
  `to_url` varchar(1000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `post_id` (`post_id`,`from_url`),
  CONSTRAINT `newsletter_links_post_id_fk` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `newsletter_clicks` (
  `id` varchar(191) NOT NULL,
  `link_id` varchar(191) NOT NULL,
  `member_uuid` varchar(1000) NOT NULL,
  `created_at` varchar(191) NOT NULL,
  `email_id` varchar(24) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `newsletter_clicks_link` (`link_id`,`created_at`),
  CONSTRAINT `newsletter_clicks_link_id_fk` FOREIGN KEY (`link_id`) REFERENCES `newsletter_links` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `mail_send_events` (
  `id` varchar(64) NOT NULL,
  `period_start` varchar(40) NOT NULL,
  `kind` varchar(32) NOT NULL,
  `provider` varchar(32) NOT NULL,
  `recipient_count` bigint NOT NULL,
  `status` varchar(32) NOT NULL,
  `created_at` varchar(40) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `mail_send_events_created` (`created_at`),
  KEY `mail_send_events_period` (`period_start`,`status`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `mail_send_periods` (
  `period_start` varchar(40) NOT NULL,
  `sent` bigint NOT NULL DEFAULT '0',
  `reserved` bigint NOT NULL DEFAULT '0',
  PRIMARY KEY (`period_start`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `email_design_settings` (
  `id` varchar(191) NOT NULL,
  `settings` varchar(4000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
