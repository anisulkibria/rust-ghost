-- ims: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `ims_sessions` (
  `id` varchar(24) NOT NULL,
  `name` varchar(191) NOT NULL,
  `starts_on` varchar(12) NOT NULL DEFAULT '',
  `ends_on` varchar(12) NOT NULL DEFAULT '',
  `is_current` smallint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_departments` (
  `id` varchar(24) NOT NULL,
  `name` varchar(191) NOT NULL,
  `slug` varchar(191) NOT NULL,
  `kind` varchar(20) NOT NULL DEFAULT 'department',
  `parent_id` varchar(24) DEFAULT NULL,
  `head_id` varchar(24) DEFAULT NULL,
  `summary` varchar(400) NOT NULL DEFAULT '',
  `description` mediumtext,
  `image` varchar(500) NOT NULL DEFAULT '',
  `email` varchar(191) NOT NULL DEFAULT '',
  `phone` varchar(40) NOT NULL DEFAULT '',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_programs` (
  `id` varchar(24) NOT NULL,
  `name` varchar(191) NOT NULL,
  `slug` varchar(191) NOT NULL,
  `code` varchar(40) NOT NULL DEFAULT '',
  `department_id` varchar(24) DEFAULT NULL,
  `level` varchar(80) NOT NULL DEFAULT '',
  `duration` varchar(60) NOT NULL DEFAULT '',
  `credits` int NOT NULL DEFAULT '0',
  `seats` int NOT NULL DEFAULT '0',
  `fee_label` varchar(120) NOT NULL DEFAULT '',
  `summary` varchar(400) NOT NULL DEFAULT '',
  `description` mediumtext,
  `eligibility` mediumtext,
  `image` varchar(500) NOT NULL DEFAULT '',
  `admissions_open` smallint NOT NULL DEFAULT '1',
  `public` smallint NOT NULL DEFAULT '1',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`),
  KEY `ims_programs_department_idx` (`department_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_sections` (
  `id` varchar(24) NOT NULL,
  `program_id` varchar(24) NOT NULL,
  `session_id` varchar(24) DEFAULT NULL,
  `name` varchar(191) NOT NULL,
  `room` varchar(60) NOT NULL DEFAULT '',
  `teacher_id` varchar(24) DEFAULT NULL,
  `capacity` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `ims_sections_program_idx` (`program_id`,`session_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_subjects` (
  `id` varchar(24) NOT NULL,
  `code` varchar(40) NOT NULL DEFAULT '',
  `name` varchar(191) NOT NULL,
  `program_id` varchar(24) DEFAULT NULL,
  `credits` int NOT NULL DEFAULT '0',
  `kind` varchar(20) NOT NULL DEFAULT 'core',
  `teacher_id` varchar(24) DEFAULT NULL,
  `lms_course_id` varchar(24) DEFAULT NULL,
  `summary` varchar(400) NOT NULL DEFAULT '',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `ims_subjects_program_idx` (`program_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_students` (
  `id` varchar(24) NOT NULL,
  `admission_no` varchar(64) NOT NULL,
  `roll_no` varchar(40) NOT NULL DEFAULT '',
  `name` varchar(191) NOT NULL,
  `email` varchar(191) NOT NULL DEFAULT '',
  `phone` varchar(40) NOT NULL DEFAULT '',
  `dob` varchar(12) NOT NULL DEFAULT '',
  `gender` varchar(20) NOT NULL DEFAULT '',
  `blood_group` varchar(8) NOT NULL DEFAULT '',
  `photo` varchar(500) NOT NULL DEFAULT '',
  `address` varchar(400) NOT NULL DEFAULT '',
  `guardian_name` varchar(120) NOT NULL DEFAULT '',
  `guardian_relation` varchar(40) NOT NULL DEFAULT '',
  `guardian_phone` varchar(40) NOT NULL DEFAULT '',
  `guardian_email` varchar(191) NOT NULL DEFAULT '',
  `program_id` varchar(24) DEFAULT NULL,
  `section_id` varchar(24) DEFAULT NULL,
  `session_id` varchar(24) DEFAULT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `admitted_on` varchar(12) NOT NULL DEFAULT '',
  `member_id` varchar(24) DEFAULT NULL,
  `notes` mediumtext,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `admission_no` (`admission_no`),
  KEY `ims_students_section_idx` (`section_id`,`status`),
  KEY `ims_students_program_idx` (`program_id`,`status`),
  KEY `ims_students_email_idx` (`email`),
  KEY `ims_students_guardian_idx` (`guardian_email`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_applications` (
  `id` varchar(24) NOT NULL,
  `ref` varchar(40) NOT NULL,
  `program_id` varchar(24) DEFAULT NULL,
  `session_id` varchar(24) DEFAULT NULL,
  `name` varchar(191) NOT NULL,
  `email` varchar(191) NOT NULL,
  `phone` varchar(40) NOT NULL DEFAULT '',
  `dob` varchar(12) NOT NULL DEFAULT '',
  `gender` varchar(20) NOT NULL DEFAULT '',
  `address` varchar(400) NOT NULL DEFAULT '',
  `guardian_name` varchar(120) NOT NULL DEFAULT '',
  `guardian_phone` varchar(40) NOT NULL DEFAULT '',
  `guardian_email` varchar(191) NOT NULL DEFAULT '',
  `previous_school` varchar(200) NOT NULL DEFAULT '',
  `previous_result` varchar(120) NOT NULL DEFAULT '',
  `message` mediumtext,
  `status` varchar(20) NOT NULL DEFAULT 'new',
  `student_id` varchar(24) DEFAULT NULL,
  `note` varchar(400) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `ref` (`ref`),
  KEY `ims_applications_status_idx` (`status`,`created_at`),
  KEY `ims_applications_email_idx` (`email`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_timetable` (
  `id` varchar(24) NOT NULL,
  `section_id` varchar(24) NOT NULL,
  `day` int NOT NULL,
  `starts` varchar(8) NOT NULL,
  `ends` varchar(8) NOT NULL,
  `subject_id` varchar(24) DEFAULT NULL,
  `teacher_id` varchar(24) DEFAULT NULL,
  `room` varchar(60) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `ims_timetable_section_idx` (`section_id`,`day`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_attendance` (
  `id` varchar(24) NOT NULL,
  `section_id` varchar(24) DEFAULT NULL,
  `student_id` varchar(24) NOT NULL,
  `day` varchar(12) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'present',
  `note` varchar(400) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `ims_attendance_uq` (`student_id`,`day`),
  KEY `ims_attendance_section_idx` (`section_id`,`day`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_exams` (
  `id` varchar(24) NOT NULL,
  `name` varchar(191) NOT NULL,
  `session_id` varchar(24) DEFAULT NULL,
  `program_id` varchar(24) DEFAULT NULL,
  `term` varchar(80) NOT NULL DEFAULT '',
  `starts_on` varchar(12) NOT NULL DEFAULT '',
  `ends_on` varchar(12) NOT NULL DEFAULT '',
  `max_marks` int NOT NULL DEFAULT '100',
  `weight` int NOT NULL DEFAULT '100',
  `published` smallint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_marks` (
  `id` varchar(24) NOT NULL,
  `exam_id` varchar(24) NOT NULL,
  `student_id` varchar(24) NOT NULL,
  `subject_id` varchar(24) NOT NULL,
  `score` double NOT NULL DEFAULT '0',
  `absent` smallint NOT NULL DEFAULT '0',
  `remark` varchar(200) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `ims_marks_uq` (`exam_id`,`student_id`,`subject_id`),
  KEY `ims_marks_student_idx` (`student_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_fee_plans` (
  `id` varchar(24) NOT NULL,
  `name` varchar(191) NOT NULL,
  `program_id` varchar(24) DEFAULT NULL,
  `amount_cents` bigint NOT NULL DEFAULT '0',
  `frequency` varchar(20) NOT NULL DEFAULT 'term',
  `product_id` varchar(24) DEFAULT NULL,
  `summary` varchar(400) NOT NULL DEFAULT '',
  `active` smallint NOT NULL DEFAULT '1',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_invoices` (
  `id` varchar(24) NOT NULL,
  `number` varchar(40) NOT NULL,
  `student_id` varchar(24) NOT NULL,
  `plan_id` varchar(24) DEFAULT NULL,
  `title` varchar(191) NOT NULL,
  `amount_cents` bigint NOT NULL DEFAULT '0',
  `paid_cents` bigint NOT NULL DEFAULT '0',
  `issued_on` varchar(12) NOT NULL DEFAULT '',
  `due_on` varchar(12) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'unpaid',
  `note` varchar(400) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `number` (`number`),
  KEY `ims_invoices_student_idx` (`student_id`,`status`),
  KEY `ims_invoices_status_idx` (`status`,`due_on`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `ims_payments` (
  `id` varchar(24) NOT NULL,
  `invoice_id` varchar(24) NOT NULL,
  `student_id` varchar(24) NOT NULL,
  `amount_cents` bigint NOT NULL DEFAULT '0',
  `method` varchar(20) NOT NULL DEFAULT 'cash',
  `reference` varchar(120) NOT NULL DEFAULT '',
  `paid_on` varchar(12) NOT NULL DEFAULT '',
  `order_id` varchar(24) DEFAULT NULL,
  `note` varchar(400) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `ims_payments_invoice_idx` (`invoice_id`),
  KEY `ims_payments_paid_idx` (`paid_on`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
