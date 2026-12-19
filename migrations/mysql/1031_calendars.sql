-- calendars: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `calendars` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `slug` varchar(120) NOT NULL,
  `description` varchar(500) NOT NULL DEFAULT '',
  `tint` varchar(16) NOT NULL DEFAULT 'blue',
  `public` smallint NOT NULL DEFAULT '1',
  `default_view` varchar(10) NOT NULL DEFAULT 'month',
  `week_start` int NOT NULL DEFAULT '1',
  `events` smallint NOT NULL DEFAULT '0',
  `app` varchar(20) NOT NULL DEFAULT '',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `calendar_entries` (
  `id` varchar(24) NOT NULL,
  `calendar_id` varchar(24) NOT NULL,
  `title` varchar(200) NOT NULL,
  `kind` varchar(20) NOT NULL DEFAULT 'event',
  `starts_on` varchar(10) NOT NULL,
  `ends_on` varchar(10) NOT NULL DEFAULT '',
  `start_time` varchar(5) NOT NULL DEFAULT '',
  `end_time` varchar(5) NOT NULL DEFAULT '',
  `location` varchar(300) NOT NULL DEFAULT '',
  `url` varchar(500) NOT NULL DEFAULT '',
  `summary` varchar(2000) NOT NULL DEFAULT '',
  `recur` varchar(10) NOT NULL DEFAULT 'none',
  `recur_until` varchar(10) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `recurrence` varchar(500) NOT NULL DEFAULT '',
  `exdates` varchar(6000) NOT NULL DEFAULT '',
  `timezone` varchar(64) NOT NULL DEFAULT '',
  PRIMARY KEY (`id`),
  KEY `calendar_entries_cal_idx` (`calendar_id`,`starts_on`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
