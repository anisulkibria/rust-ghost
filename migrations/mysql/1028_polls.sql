-- polls: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `polls` (
  `id` varchar(24) NOT NULL,
  `name` varchar(191) NOT NULL,
  `slug` varchar(80) NOT NULL,
  `status` varchar(16) NOT NULL DEFAULT 'draft',
  `kind` varchar(16) NOT NULL DEFAULT 'single',
  `starts_at` varchar(32) NOT NULL DEFAULT '',
  `ends_at` varchar(32) NOT NULL DEFAULT '',
  `votes` bigint NOT NULL DEFAULT '0',
  `last_vote_at` varchar(32) NOT NULL DEFAULT '',
  `data` mediumtext NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`),
  KEY `polls_updated` (`updated_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `poll_votes` (
  `id` varchar(24) NOT NULL,
  `poll_id` varchar(24) NOT NULL,
  `voter` varchar(64) NOT NULL,
  `member_id` varchar(24) NOT NULL DEFAULT '',
  `net` varchar(64) NOT NULL DEFAULT '',
  `answer` varchar(2000) NOT NULL DEFAULT '',
  `page` varchar(191) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `poll_votes_voter` (`poll_id`,`voter`),
  KEY `poll_votes_net` (`poll_id`,`net`),
  KEY `poll_votes_time` (`poll_id`,`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `poll_picks` (
  `vote_id` varchar(24) NOT NULL,
  `poll_id` varchar(24) NOT NULL,
  `choice` varchar(16) NOT NULL,
  `position` bigint NOT NULL DEFAULT '0',
  KEY `poll_picks_poll` (`poll_id`,`choice`),
  KEY `poll_picks_vote` (`vote_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
