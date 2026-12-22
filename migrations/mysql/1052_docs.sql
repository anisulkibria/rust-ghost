-- Apps → Docs & Updates: documentation, help articles and product updates. See
-- the SQLite file of the same name for what each column is for.

CREATE TABLE `docs_spaces` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `path` varchar(120) NOT NULL,
  `intro` varchar(600) NOT NULL DEFAULT '',
  `kind` varchar(12) NOT NULL DEFAULT 'guide',
  `visible` smallint NOT NULL DEFAULT '1',
  `access` varchar(12) NOT NULL DEFAULT 'public',
  `search_hint` varchar(120) NOT NULL DEFAULT '',
  `contact_text` varchar(400) NOT NULL DEFAULT '',
  `contact_label` varchar(60) NOT NULL DEFAULT '',
  `contact_url` varchar(500) NOT NULL DEFAULT '',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `path` (`path`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `docs_articles` (
  `id` varchar(24) NOT NULL,
  `space_id` varchar(24) NOT NULL,
  `section_id` varchar(24) NOT NULL DEFAULT '',
  `title` varchar(191) NOT NULL,
  `slug` varchar(120) NOT NULL,
  `summary` varchar(400) NOT NULL DEFAULT '',
  `content_lexical` mediumtext,
  `content_html` mediumtext,
  `content_text` mediumtext,
  `keywords` varchar(400) NOT NULL DEFAULT '',
  `version` varchar(40) NOT NULL DEFAULT '',
  `labels` varchar(120) NOT NULL DEFAULT '',
  `status` varchar(12) NOT NULL DEFAULT 'draft',
  `featured` smallint NOT NULL DEFAULT '0',
  `sort_order` int NOT NULL DEFAULT '0',
  `seo_title` varchar(191) NOT NULL DEFAULT '',
  `seo_description` varchar(400) NOT NULL DEFAULT '',
  `views` bigint NOT NULL DEFAULT '0',
  `helpful` bigint NOT NULL DEFAULT '0',
  `unhelpful` bigint NOT NULL DEFAULT '0',
  `published_at` varchar(32) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `docs_articles_space_slug` (`space_id`, `slug`),
  KEY `docs_articles_order_idx` (`space_id`, `section_id`, `sort_order`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `docs_feedback` (
  `id` varchar(24) NOT NULL,
  `article_id` varchar(24) NOT NULL,
  `helpful` smallint NOT NULL DEFAULT '0',
  `comment` varchar(2000) NOT NULL,
  `email` varchar(191) NOT NULL DEFAULT '',
  `status` varchar(12) NOT NULL DEFAULT 'new',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `docs_feedback_status_idx` (`status`, `created_at`),
  KEY `docs_feedback_article_idx` (`article_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `docs_searches` (
  `id` varchar(24) NOT NULL,
  `space_id` varchar(24) NOT NULL,
  `query` varchar(120) NOT NULL,
  `results` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `docs_searches_when_idx` (`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'docs', 'docs_enabled', 'false', 'boolean', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'docs_enabled');
INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'docs', 'docs_in_sidebar', 'false', 'boolean', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'docs_in_sidebar');
INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'docs', 'docs_feedback', 'true', 'boolean', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'docs_feedback');
INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'docs', 'docs_log_searches', 'true', 'boolean', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'docs_log_searches');
INSERT INTO `site_settings` (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'docs', 'docs_notify_email', '', 'string', NULL, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM `site_settings` WHERE `key` = 'docs_notify_email');
