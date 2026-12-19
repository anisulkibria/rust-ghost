-- comments: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `comments` (
  `id` varchar(191) NOT NULL,
  `post_id` varchar(191) NOT NULL,
  `member_id` varchar(191) DEFAULT NULL,
  `parent_id` varchar(191) DEFAULT NULL,
  `in_reply_to_id` varchar(191) DEFAULT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'published',
  `html` mediumtext,
  `edited_at` varchar(32) DEFAULT NULL,
  `pinned_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `comments_post_id_idx` (`post_id`,`status`),
  KEY `comments_parent_id_idx` (`parent_id`,`status`),
  KEY `comments_in_reply_to_id_idx` (`in_reply_to_id`,`status`),
  KEY `comments_member_id_idx` (`member_id`,`status`),
  KEY `comments_created_at_idx` (`created_at`,`id`),
  CONSTRAINT `comments_in_reply_to_id_fk4` FOREIGN KEY (`in_reply_to_id`) REFERENCES `comments` (`id`) ON DELETE SET NULL,
  CONSTRAINT `comments_member_id_fk2` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE SET NULL,
  CONSTRAINT `comments_parent_id_fk3` FOREIGN KEY (`parent_id`) REFERENCES `comments` (`id`) ON DELETE CASCADE,
  CONSTRAINT `comments_post_id_fk` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `comment_likes` (
  `id` varchar(191) NOT NULL,
  `comment_id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `score` bigint NOT NULL DEFAULT '1',
  PRIMARY KEY (`id`),
  UNIQUE KEY `comment_likes_unique` (`comment_id`,`member_id`),
  KEY `comment_likes_member_id_fk2` (`member_id`),
  KEY `comment_likes_comment_id_idx` (`comment_id`),
  CONSTRAINT `comment_likes_comment_id_fk` FOREIGN KEY (`comment_id`) REFERENCES `comments` (`id`) ON DELETE CASCADE,
  CONSTRAINT `comment_likes_member_id_fk2` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `comment_reports` (
  `id` varchar(191) NOT NULL,
  `comment_id` varchar(191) NOT NULL,
  `member_id` varchar(191) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `comment_reports_unique` (`comment_id`,`member_id`),
  KEY `comment_reports_member_id_fk2` (`member_id`),
  KEY `comment_reports_comment_id_idx` (`comment_id`),
  CONSTRAINT `comment_reports_comment_id_fk` FOREIGN KEY (`comment_id`) REFERENCES `comments` (`id`) ON DELETE CASCADE,
  CONSTRAINT `comment_reports_member_id_fk2` FOREIGN KEY (`member_id`) REFERENCES `members` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `moderation_marks` (
  `id` varchar(24) NOT NULL,
  `source` varchar(20) NOT NULL,
  `target_id` varchar(24) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'resolved',
  `note` varchar(500) NOT NULL DEFAULT '',
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `moderation_marks_target` (`source`,`target_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
