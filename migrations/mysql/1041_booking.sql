-- booking: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `booking_services` (
  `id` varchar(24) NOT NULL,
  `slug` varchar(100) NOT NULL,
  `name` varchar(160) NOT NULL,
  `category_id` varchar(24) DEFAULT NULL,
  `summary` varchar(240) NOT NULL DEFAULT '',
  `description` mediumtext,
  `description_lexical` mediumtext,
  `description_html` mediumtext,
  `image` varchar(500) NOT NULL DEFAULT '',
  `tint` varchar(20) NOT NULL DEFAULT 'blue',
  `duration_minutes` int NOT NULL DEFAULT '60',
  `buffer_before` int NOT NULL DEFAULT '0',
  `buffer_after` int NOT NULL DEFAULT '0',
  `slot_interval` int NOT NULL DEFAULT '0',
  `capacity` int NOT NULL DEFAULT '1',
  `price_cents` bigint NOT NULL DEFAULT '0',
  `payment` varchar(20) NOT NULL DEFAULT 'none',
  `location_type` varchar(20) NOT NULL DEFAULT 'in_person',
  `location` varchar(300) NOT NULL DEFAULT '',
  `staff_mode` varchar(20) NOT NULL DEFAULT 'any',
  `approval` smallint NOT NULL DEFAULT '0',
  `min_notice` int NOT NULL DEFAULT '120',
  `max_advance` int NOT NULL DEFAULT '60',
  `external_url` varchar(500) NOT NULL DEFAULT '',
  `questions` mediumtext,
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `featured` smallint NOT NULL DEFAULT '0',
  `seo_title` varchar(70) NOT NULL DEFAULT '',
  `seo_description` varchar(320) NOT NULL DEFAULT '',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `calendar_id` varchar(24) NOT NULL DEFAULT '',
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`),
  KEY `booking_services_status_idx` (`status`,`sort_order`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `booking_service_staff` (
  `service_id` varchar(24) NOT NULL,
  `staff_id` varchar(24) NOT NULL,
  PRIMARY KEY (`service_id`,`staff_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `booking_time_off` (
  `id` varchar(24) NOT NULL,
  `staff_id` varchar(24) DEFAULT NULL,
  `starts_at` varchar(32) NOT NULL,
  `ends_at` varchar(32) NOT NULL,
  `reason` varchar(200) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `booking_time_off_idx` (`starts_at`,`ends_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `booking_bookings` (
  `id` varchar(24) NOT NULL,
  `ref` varchar(20) NOT NULL,
  `token` varchar(64) NOT NULL,
  `service_id` varchar(24) NOT NULL,
  `staff_id` varchar(24) DEFAULT NULL,
  `starts_at` varchar(32) NOT NULL,
  `ends_at` varchar(32) NOT NULL,
  `seats` int NOT NULL DEFAULT '1',
  `status` varchar(20) NOT NULL DEFAULT 'confirmed',
  `name` varchar(120) NOT NULL,
  `email` varchar(191) NOT NULL,
  `phone` varchar(40) NOT NULL DEFAULT '',
  `notes` mediumtext,
  `answers` mediumtext,
  `timezone` varchar(64) NOT NULL DEFAULT '',
  `price_cents` bigint NOT NULL DEFAULT '0',
  `payment_status` varchar(20) NOT NULL DEFAULT 'none',
  `payment_ref` varchar(120) NOT NULL DEFAULT '',
  `member_id` varchar(24) DEFAULT NULL,
  `source` varchar(20) NOT NULL DEFAULT 'site',
  `cancel_reason` varchar(300) NOT NULL DEFAULT '',
  `internal_note` mediumtext,
  `reminded_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `calendar_id` varchar(24) NOT NULL DEFAULT '',
  PRIMARY KEY (`id`),
  UNIQUE KEY `ref` (`ref`),
  UNIQUE KEY `token` (`token`),
  KEY `booking_bookings_time_idx` (`starts_at`,`status`),
  KEY `booking_bookings_staff_idx` (`staff_id`,`starts_at`),
  KEY `booking_bookings_email_idx` (`email`),
  KEY `booking_bookings_calendar_idx` (`calendar_id`,`starts_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
