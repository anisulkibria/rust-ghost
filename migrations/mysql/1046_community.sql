-- community: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `community_groups` (
  `id` varchar(24) NOT NULL,
  `slug` varchar(160) NOT NULL,
  `name` varchar(120) NOT NULL,
  `description` mediumtext,
  `avatar` varchar(500) NOT NULL DEFAULT '',
  `cover` varchar(500) NOT NULL DEFAULT '',
  `tint` varchar(20) NOT NULL DEFAULT 'blue',
  `privacy` varchar(20) NOT NULL DEFAULT 'public',
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `created_by` varchar(24) DEFAULT NULL,
  `member_count` int NOT NULL DEFAULT '0',
  `post_count` int NOT NULL DEFAULT '0',
  `featured` smallint NOT NULL DEFAULT '0',
  `last_active_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `community_group_members` (
  `group_id` varchar(24) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `role` varchar(20) NOT NULL DEFAULT 'member',
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`group_id`,`member_id`),
  KEY `community_group_members_member_idx` (`member_id`,`status`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `community_posts` (
  `id` varchar(24) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `group_id` varchar(24) DEFAULT NULL,
  `parent_id` varchar(24) DEFAULT NULL,
  `kind` varchar(20) NOT NULL DEFAULT 'status',
  `body` mediumtext,
  `image` varchar(500) NOT NULL DEFAULT '',
  `link_url` varchar(500) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'published',
  `pinned` smallint NOT NULL DEFAULT '0',
  `like_count` int NOT NULL DEFAULT '0',
  `comment_count` int NOT NULL DEFAULT '0',
  `edited_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `community_posts_feed_idx` (`parent_id`,`status`,`created_at`),
  KEY `community_posts_group_idx` (`group_id`,`created_at`),
  KEY `community_posts_member_idx` (`member_id`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `community_threads` (
  `id` varchar(24) NOT NULL,
  `subject` varchar(160) NOT NULL DEFAULT '',
  `created_by` varchar(24) NOT NULL,
  `last_message_at` varchar(32) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `community_thread_members` (
  `thread_id` varchar(24) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `last_read_at` varchar(32) DEFAULT NULL,
  `left_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`thread_id`,`member_id`),
  KEY `community_thread_members_member_idx` (`member_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `community_messages` (
  `id` varchar(24) NOT NULL,
  `thread_id` varchar(24) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `body` mediumtext,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `community_messages_thread_idx` (`thread_id`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `community_relations` (
  `kind` varchar(16) NOT NULL,
  `from_id` varchar(24) NOT NULL,
  `to_id` varchar(24) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`kind`,`from_id`,`to_id`),
  KEY `community_relations_to_idx` (`kind`,`to_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `network_likes` (
  `app` varchar(16) NOT NULL,
  `post_id` varchar(24) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`app`,`post_id`,`member_id`),
  KEY `network_likes_member_idx` (`member_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `network_reports` (
  `id` varchar(24) NOT NULL,
  `app` varchar(16) NOT NULL,
  `reporter_id` varchar(24) NOT NULL,
  `target_kind` varchar(20) NOT NULL,
  `target_id` varchar(30) NOT NULL,
  `reason` varchar(500) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'open',
  `note` varchar(500) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `resolved_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `network_reports_status_idx` (`app`,`status`,`created_at`),
  KEY `network_reports_target_idx` (`app`,`target_kind`,`target_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `network_notifications` (
  `id` varchar(24) NOT NULL,
  `app` varchar(16) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `actor_id` varchar(24) DEFAULT NULL,
  `kind` varchar(30) NOT NULL,
  `post_id` varchar(24) DEFAULT NULL,
  `topic_id` varchar(24) DEFAULT NULL,
  `group_id` varchar(24) DEFAULT NULL,
  `thread_id` varchar(24) DEFAULT NULL,
  `read_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `network_notifications_member_idx` (`app`,`member_id`,`read_at`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `network_profiles` (
  `app` varchar(16) NOT NULL,
  `member_id` varchar(24) NOT NULL,
  `handle` varchar(40) NOT NULL,
  `display_name` varchar(191) NOT NULL,
  `avatar` varchar(500) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'active',
  `post_count` bigint NOT NULL DEFAULT '0',
  `last_active_at` varchar(32) DEFAULT NULL,
  `headline` varchar(160) NOT NULL DEFAULT '',
  `bio` mediumtext,
  `cover` varchar(500) NOT NULL DEFAULT '',
  `location` varchar(120) NOT NULL DEFAULT '',
  `website` varchar(500) NOT NULL DEFAULT '',
  `fields` mediumtext,
  `messages` varchar(20) NOT NULL DEFAULT 'everyone',
  `follower_count` bigint NOT NULL DEFAULT '0',
  `following_count` bigint NOT NULL DEFAULT '0',
  `title` varchar(80) NOT NULL DEFAULT '',
  `signature` mediumtext,
  `role` varchar(20) NOT NULL DEFAULT 'member',
  `email_replies` smallint NOT NULL DEFAULT '1',
  `topic_count` bigint NOT NULL DEFAULT '0',
  `likes_received` bigint NOT NULL DEFAULT '0',
  `solutions` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`app`,`member_id`),
  UNIQUE KEY `app` (`app`,`handle`),
  KEY `network_profiles_member_idx` (`member_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
