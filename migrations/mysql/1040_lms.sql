-- lms: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `lms_courses` (
  `id` varchar(24) NOT NULL,
  `slug` varchar(100) NOT NULL,
  `title` varchar(160) NOT NULL,
  `subtitle` varchar(240) NOT NULL DEFAULT '',
  `description` mediumtext,
  `description_lexical` mediumtext,
  `description_html` mediumtext,
  `image` varchar(500) NOT NULL DEFAULT '',
  `intro_video` varchar(500) NOT NULL DEFAULT '',
  `category_id` varchar(24) DEFAULT NULL,
  `instructor_id` varchar(24) DEFAULT NULL,
  `level` varchar(20) NOT NULL DEFAULT 'all',
  `language` varchar(40) NOT NULL DEFAULT '',
  `duration_minutes` int NOT NULL DEFAULT '0',
  `status` varchar(20) NOT NULL DEFAULT 'draft',
  `access` varchar(20) NOT NULL DEFAULT 'free',
  `price_cents` bigint NOT NULL DEFAULT '0',
  `compare_cents` bigint NOT NULL DEFAULT '0',
  `product_id` varchar(24) DEFAULT NULL,
  `tier_ids` varchar(500) NOT NULL DEFAULT '',
  `outcomes` mediumtext,
  `requirements` mediumtext,
  `audience` mediumtext,
  `keywords` varchar(200) NOT NULL DEFAULT '',
  `featured` smallint NOT NULL DEFAULT '0',
  `sequential` smallint NOT NULL DEFAULT '0',
  `certificate` smallint NOT NULL DEFAULT '1',
  `capacity` int NOT NULL DEFAULT '0',
  `access_days` int NOT NULL DEFAULT '0',
  `opens_at` varchar(32) DEFAULT NULL,
  `closes_at` varchar(32) DEFAULT NULL,
  `seo_title` varchar(70) NOT NULL DEFAULT '',
  `seo_description` varchar(320) NOT NULL DEFAULT '',
  `views` bigint NOT NULL DEFAULT '0',
  `sort_order` int NOT NULL DEFAULT '0',
  `published_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`),
  KEY `lms_courses_status_idx` (`status`,`published_at`),
  KEY `lms_courses_category_idx` (`category_id`),
  KEY `lms_courses_product_idx` (`product_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `lms_sections` (
  `id` varchar(24) NOT NULL,
  `course_id` varchar(24) NOT NULL,
  `title` varchar(160) NOT NULL,
  `summary` varchar(300) NOT NULL DEFAULT '',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `lms_sections_course_idx` (`course_id`,`sort_order`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `lms_lessons` (
  `id` varchar(24) NOT NULL,
  `course_id` varchar(24) NOT NULL,
  `section_id` varchar(24) DEFAULT NULL,
  `slug` varchar(100) NOT NULL,
  `title` varchar(160) NOT NULL,
  `kind` varchar(20) NOT NULL DEFAULT 'lesson',
  `status` varchar(20) NOT NULL DEFAULT 'published',
  `summary` varchar(300) NOT NULL DEFAULT '',
  `content_lexical` mediumtext,
  `content_html` mediumtext,
  `video_url` varchar(500) NOT NULL DEFAULT '',
  `duration_minutes` int NOT NULL DEFAULT '0',
  `preview` smallint NOT NULL DEFAULT '0',
  `drip_days` int NOT NULL DEFAULT '0',
  `attachments` mediumtext,
  `pass_mark` int NOT NULL DEFAULT '70',
  `attempts` int NOT NULL DEFAULT '0',
  `time_limit` int NOT NULL DEFAULT '0',
  `shuffle` smallint NOT NULL DEFAULT '0',
  `reveal` smallint NOT NULL DEFAULT '1',
  `points` int NOT NULL DEFAULT '100',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `lms_lessons_slug_uq` (`course_id`,`slug`),
  KEY `lms_lessons_section_idx` (`section_id`,`sort_order`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `lms_questions` (
  `id` varchar(24) NOT NULL,
  `lesson_id` varchar(24) NOT NULL,
  `kind` varchar(20) NOT NULL DEFAULT 'single',
  `prompt` varchar(1000) NOT NULL,
  `options` mediumtext,
  `answer` varchar(300) NOT NULL DEFAULT '',
  `explanation` varchar(1000) NOT NULL DEFAULT '',
  `points` int NOT NULL DEFAULT '1',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `lms_questions_lesson_idx` (`lesson_id`,`sort_order`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `lms_enrollments` (
  `id` varchar(24) NOT NULL,
  `course_id` varchar(24) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `source` varchar(20) NOT NULL DEFAULT 'free',
  `order_id` varchar(24) DEFAULT NULL,
  `progress` int NOT NULL DEFAULT '0',
  `last_lesson_id` varchar(24) DEFAULT NULL,
  `certificate_code` varchar(40) DEFAULT NULL,
  `enrolled_at` varchar(32) NOT NULL,
  `completed_at` varchar(32) DEFAULT NULL,
  `expires_at` varchar(32) DEFAULT NULL,
  `last_active_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `lms_enrollments_uq` (`course_id`,`member_id`),
  KEY `lms_enrollments_member_idx` (`member_id`),
  KEY `lms_enrollments_cert_idx` (`certificate_code`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `lms_progress` (
  `id` varchar(24) NOT NULL,
  `enrollment_id` varchar(24) NOT NULL,
  `lesson_id` varchar(24) NOT NULL,
  `completed_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `lms_progress_uq` (`enrollment_id`,`lesson_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `lms_attempts` (
  `id` varchar(24) NOT NULL,
  `enrollment_id` varchar(24) NOT NULL,
  `lesson_id` varchar(24) NOT NULL,
  `score` int NOT NULL DEFAULT '0',
  `points` int NOT NULL DEFAULT '0',
  `max_points` int NOT NULL DEFAULT '0',
  `passed` smallint NOT NULL DEFAULT '0',
  `answers` mediumtext,
  `started_at` varchar(32) DEFAULT NULL,
  `submitted_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `lms_attempts_idx` (`enrollment_id`,`lesson_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `lms_submissions` (
  `id` varchar(24) NOT NULL,
  `enrollment_id` varchar(24) NOT NULL,
  `lesson_id` varchar(24) NOT NULL,
  `body` mediumtext,
  `link` varchar(500) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'submitted',
  `grade` int NOT NULL DEFAULT '0',
  `feedback` varchar(2000) NOT NULL DEFAULT '',
  `submitted_at` varchar(32) NOT NULL,
  `reviewed_at` varchar(32) DEFAULT NULL,
  `reviewed_by` varchar(24) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `lms_submissions_uq` (`enrollment_id`,`lesson_id`),
  KEY `lms_submissions_status_idx` (`status`,`submitted_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
