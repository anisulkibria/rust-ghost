-- support: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `support_visitors` (
  `id` varchar(24) NOT NULL,
  `token_hash` varchar(64) NOT NULL,
  `name` varchar(120) NOT NULL DEFAULT '',
  `email` varchar(191) NOT NULL DEFAULT '',
  `member_id` varchar(24) DEFAULT NULL,
  `blocked` smallint NOT NULL DEFAULT '0',
  `ip_hash` varchar(64) NOT NULL DEFAULT '',
  `user_agent` varchar(500) NOT NULL DEFAULT '',
  `last_page` varchar(500) NOT NULL DEFAULT '',
  `first_seen_at` varchar(32) NOT NULL,
  `last_seen_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `token_hash` (`token_hash`),
  KEY `support_visitors_ip_idx` (`ip_hash`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `support_conversations` (
  `id` varchar(24) NOT NULL,
  `number` bigint NOT NULL,
  `visitor_id` varchar(24) NOT NULL,
  `channel` varchar(20) NOT NULL DEFAULT 'chat',
  `status` varchar(20) NOT NULL DEFAULT 'open',
  `assignee_id` varchar(24) DEFAULT NULL,
  `page_url` varchar(500) NOT NULL DEFAULT '',
  `referrer` varchar(500) NOT NULL DEFAULT '',
  `labels` varchar(300) NOT NULL DEFAULT '',
  `unread_agent` bigint NOT NULL DEFAULT '0',
  `last_from` varchar(20) NOT NULL DEFAULT 'visitor',
  `last_preview` varchar(300) NOT NULL DEFAULT '',
  `last_message_at` varchar(32) NOT NULL,
  `first_response_at` varchar(32) DEFAULT NULL,
  `resolved_at` varchar(32) DEFAULT NULL,
  `rating` bigint NOT NULL DEFAULT '0',
  `rating_comment` varchar(500) NOT NULL DEFAULT '',
  `visitor_seen_at` varchar(32) DEFAULT NULL,
  `visitor_typing_at` varchar(32) DEFAULT NULL,
  `agent_typing_at` varchar(32) DEFAULT NULL,
  `agent_typing_name` varchar(120) NOT NULL DEFAULT '',
  `emailed_at` varchar(32) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `number` (`number`),
  KEY `support_conversations_status_idx` (`status`,`last_message_at`),
  KEY `support_conversations_visitor_idx` (`visitor_id`),
  KEY `support_conversations_assignee_idx` (`assignee_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `support_messages` (
  `id` varchar(24) NOT NULL,
  `conversation_id` varchar(24) NOT NULL,
  `seq` bigint NOT NULL,
  `author` varchar(20) NOT NULL,
  `user_id` varchar(24) DEFAULT NULL,
  `author_name` varchar(120) NOT NULL DEFAULT '',
  `body` varchar(4000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `support_messages_seq` (`conversation_id`,`seq`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `support_canned` (
  `id` varchar(24) NOT NULL,
  `shortcut` varchar(40) NOT NULL,
  `title` varchar(160) NOT NULL,
  `body` varchar(4000) NOT NULL,
  `uses` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `shortcut` (`shortcut`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `support_articles` (
  `id` varchar(24) NOT NULL,
  `title` varchar(160) NOT NULL,
  `body` varchar(10000) NOT NULL,
  `category` varchar(60) NOT NULL DEFAULT '',
  `status` varchar(20) NOT NULL DEFAULT 'published',
  `position` bigint NOT NULL DEFAULT '0',
  `views` bigint NOT NULL DEFAULT '0',
  `helpful` bigint NOT NULL DEFAULT '0',
  `unhelpful` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `support_presence` (
  `user_id` varchar(24) NOT NULL,
  `away` smallint NOT NULL DEFAULT '0',
  `last_seen_at` varchar(32) NOT NULL,
  PRIMARY KEY (`user_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
