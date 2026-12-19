-- forums: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `forum_forums` (
  `id` varchar(24) NOT NULL,
  `parent_id` varchar(24) DEFAULT NULL,
  `kind` varchar(20) NOT NULL DEFAULT 'forum',
  `slug` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL,
  `description` mediumtext,
  `icon` varchar(32) NOT NULL DEFAULT '',
  `tint` varchar(20) NOT NULL DEFAULT 'blue',
  `position` bigint NOT NULL DEFAULT '0',
  `read_access` varchar(20) NOT NULL DEFAULT 'everyone',
  `post_access` varchar(20) NOT NULL DEFAULT 'members',
  `layout` varchar(20) NOT NULL DEFAULT 'discussion',
  `locked` smallint NOT NULL DEFAULT '0',
  `moderation` varchar(20) NOT NULL DEFAULT 'inherit',
  `topic_count` bigint NOT NULL DEFAULT '0',
  `post_count` bigint NOT NULL DEFAULT '0',
  `last_topic_id` varchar(24) DEFAULT NULL,
  `last_post_id` varchar(24) DEFAULT NULL,
  `last_member_id` varchar(24) DEFAULT NULL,
  `last_post_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`),
  KEY `forum_forums_parent_idx` (`parent_id`,`position`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `forum_topics` (
  `id` varchar(24) NOT NULL,
  `forum_id` varchar(24) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `title` varchar(191) NOT NULL,
  `slug` varchar(191) NOT NULL,
  `tags` varchar(500) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'published',
  `sticky` smallint NOT NULL DEFAULT '0',
  `locked` smallint NOT NULL DEFAULT '0',
  `solved_post_id` varchar(24) DEFAULT NULL,
  `view_count` bigint NOT NULL DEFAULT '0',
  `reply_count` bigint NOT NULL DEFAULT '0',
  `like_count` bigint NOT NULL DEFAULT '0',
  `last_number` bigint NOT NULL DEFAULT '1',
  `first_post_id` varchar(24) DEFAULT NULL,
  `last_post_id` varchar(24) DEFAULT NULL,
  `last_member_id` varchar(24) DEFAULT NULL,
  `last_post_at` varchar(32) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`),
  KEY `forum_topics_forum_idx` (`forum_id`,`status`,`sticky`,`last_post_at`),
  KEY `forum_topics_latest_idx` (`status`,`last_post_at`),
  KEY `forum_topics_member_idx` (`member_id`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `forum_posts` (
  `id` varchar(24) NOT NULL,
  `topic_id` varchar(24) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `number` bigint NOT NULL DEFAULT '1',
  `reply_to_id` varchar(24) DEFAULT NULL,
  `body` mediumtext,
  `status` varchar(20) NOT NULL DEFAULT 'published',
  `like_count` bigint NOT NULL DEFAULT '0',
  `edit_count` bigint NOT NULL DEFAULT '0',
  `edited_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `forum_posts_topic_idx` (`topic_id`,`number`),
  KEY `forum_posts_member_idx` (`member_id`,`created_at`),
  KEY `forum_posts_status_idx` (`status`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `forum_reads` (
  `member_id` varchar(24) NOT NULL,
  `topic_id` varchar(24) NOT NULL,
  `last_number` bigint NOT NULL DEFAULT '0',
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`member_id`,`topic_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `forum_subscriptions` (
  `member_id` varchar(24) NOT NULL,
  `target_kind` varchar(20) NOT NULL,
  `target_id` varchar(24) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`member_id`,`target_kind`,`target_id`),
  KEY `forum_subscriptions_target_idx` (`target_kind`,`target_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `forum_bookmarks` (
  `member_id` varchar(24) NOT NULL,
  `post_id` varchar(24) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`member_id`,`post_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
