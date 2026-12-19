-- content: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `posts` (
  `id` varchar(191) NOT NULL,
  `uuid` varchar(36) DEFAULT NULL,
  `title` varchar(1000) DEFAULT NULL,
  `slug` varchar(191) NOT NULL,
  `mobiledoc` mediumtext,
  `lexical` mediumtext,
  `html` mediumtext,
  `comment_id` varchar(50) DEFAULT NULL,
  `plaintext` mediumtext,
  `feature_image` varchar(2000) DEFAULT NULL,
  `featured` smallint NOT NULL DEFAULT '0',
  `type` varchar(50) NOT NULL DEFAULT 'post',
  `status` varchar(50) NOT NULL DEFAULT 'draft',
  `locale` varchar(6) DEFAULT NULL,
  `visibility` varchar(50) NOT NULL DEFAULT 'public',
  `email_recipient_filter` mediumtext,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  `published_at` varchar(32) DEFAULT NULL,
  `published_by` varchar(24) DEFAULT NULL,
  `custom_excerpt` varchar(2000) DEFAULT NULL,
  `auto_excerpt` varchar(500) DEFAULT NULL,
  `reading_time` bigint unsigned DEFAULT NULL,
  `codeinjection_head` mediumtext,
  `codeinjection_foot` mediumtext,
  `custom_template` varchar(100) DEFAULT NULL,
  `canonical_url` varchar(2000) DEFAULT NULL,
  `newsletter_id` varchar(191) DEFAULT NULL,
  `show_title_and_feature_image` smallint NOT NULL DEFAULT '1',
  `markdown` mediumtext,
  `newsletter_audience_filter` mediumtext,
  `newsletter_include_preview` smallint NOT NULL DEFAULT '0',
  `translation_group` varchar(24) DEFAULT NULL,
  `custom_fields` mediumtext,
  PRIMARY KEY (`id`),
  UNIQUE KEY `posts_slug_type_unique` (`slug`,`type`),
  KEY `posts_uuid_idx` (`uuid`),
  KEY `posts_published_at_idx` (`published_at`),
  KEY `posts_updated_at_idx` (`updated_at`),
  KEY `posts_type_status_idx` (`type`,`status`,`updated_at`),
  KEY `posts_newsletter_id_fk` (`newsletter_id`),
  KEY `posts_translation_group_idx` (`translation_group`),
  KEY `posts_locale_idx` (`locale`),
  CONSTRAINT `posts_newsletter_id_fk` FOREIGN KEY (`newsletter_id`) REFERENCES `newsletters` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `posts_meta` (
  `id` varchar(191) NOT NULL,
  `post_id` varchar(191) NOT NULL,
  `og_image` varchar(2000) DEFAULT NULL,
  `og_title` varchar(300) DEFAULT NULL,
  `og_description` varchar(500) DEFAULT NULL,
  `twitter_image` varchar(2000) DEFAULT NULL,
  `twitter_title` varchar(300) DEFAULT NULL,
  `twitter_description` varchar(500) DEFAULT NULL,
  `meta_title` varchar(300) DEFAULT NULL,
  `meta_description` varchar(500) DEFAULT NULL,
  `email_subject` varchar(300) DEFAULT NULL,
  `email_only` smallint NOT NULL DEFAULT '0',
  `email_preview` varchar(300) DEFAULT NULL,
  `frontmatter` mediumtext,
  `feature_image_alt` varchar(2000) DEFAULT NULL,
  `feature_image_caption` varchar(1000) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `post_id` (`post_id`),
  CONSTRAINT `posts_meta_post_id_fk` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `tags` (
  `id` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL,
  `slug` varchar(191) NOT NULL,
  `description` varchar(500) DEFAULT NULL,
  `feature_image` varchar(2000) DEFAULT NULL,
  `parent_id` varchar(24) DEFAULT NULL,
  `visibility` varchar(50) NOT NULL DEFAULT 'public',
  `og_image` varchar(2000) DEFAULT NULL,
  `og_title` varchar(300) DEFAULT NULL,
  `og_description` varchar(500) DEFAULT NULL,
  `twitter_image` varchar(2000) DEFAULT NULL,
  `twitter_title` varchar(300) DEFAULT NULL,
  `twitter_description` varchar(500) DEFAULT NULL,
  `meta_title` varchar(300) DEFAULT NULL,
  `meta_description` varchar(500) DEFAULT NULL,
  `codeinjection_head` mediumtext,
  `codeinjection_foot` mediumtext,
  `canonical_url` varchar(2000) DEFAULT NULL,
  `accent_color` varchar(50) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  `locale` varchar(6) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `posts_tags` (
  `id` varchar(191) NOT NULL,
  `post_id` varchar(191) NOT NULL,
  `tag_id` varchar(191) NOT NULL,
  `sort_order` bigint unsigned NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`),
  KEY `posts_tags_post_id_tag_id_idx` (`post_id`,`tag_id`),
  KEY `posts_tags_tag_id_fk2` (`tag_id`),
  CONSTRAINT `posts_tags_post_id_fk` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE,
  CONSTRAINT `posts_tags_tag_id_fk2` FOREIGN KEY (`tag_id`) REFERENCES `tags` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `posts_authors` (
  `id` varchar(191) NOT NULL,
  `post_id` varchar(191) NOT NULL,
  `author_id` varchar(191) NOT NULL,
  `sort_order` bigint unsigned NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`),
  KEY `posts_authors_post_id_author_id_idx` (`post_id`,`author_id`),
  KEY `posts_authors_author_id_fk2` (`author_id`),
  CONSTRAINT `posts_authors_author_id_fk2` FOREIGN KEY (`author_id`) REFERENCES `users` (`id`) ON DELETE CASCADE,
  CONSTRAINT `posts_authors_post_id_fk` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `snippets` (
  `id` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL,
  `mobiledoc` mediumtext NOT NULL,
  `lexical` mediumtext,
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `name` (`name`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `custom_theme_settings` (
  `id` varchar(191) NOT NULL,
  `theme` varchar(191) NOT NULL,
  `key` varchar(191) NOT NULL,
  `value` mediumtext,
  PRIMARY KEY (`id`),
  UNIQUE KEY `custom_theme_settings_theme_key_unique` (`theme`,`key`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `mobiledoc_revisions` (
  `id` varchar(191) NOT NULL,
  `post_id` varchar(24) NOT NULL,
  `mobiledoc` mediumtext,
  `created_at_ts` bigint NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `mobiledoc_revisions_post_idx` (`post_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `post_revisions` (
  `id` varchar(191) NOT NULL,
  `post_id` varchar(24) NOT NULL,
  `lexical` mediumtext,
  `created_at_ts` bigint NOT NULL,
  `created_at` varchar(32) NOT NULL,
  `author_id` varchar(191) DEFAULT NULL,
  `reason` varchar(50) DEFAULT NULL,
  `feature_image` varchar(2000) DEFAULT NULL,
  `feature_image_caption` varchar(1000) DEFAULT NULL,
  `snapshot` mediumtext,
  PRIMARY KEY (`id`),
  KEY `post_revisions_post_idx` (`post_id`),
  KEY `post_revisions_author_id_fk` (`author_id`),
  CONSTRAINT `post_revisions_author_id_fk` FOREIGN KEY (`author_id`) REFERENCES `users` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `milestones` (
  `id` varchar(191) NOT NULL,
  `type` varchar(50) NOT NULL,
  `value` varchar(191) NOT NULL,
  `unit` varchar(50) NOT NULL,
  `reached_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `saved_views` (
  `id` varchar(191) NOT NULL,
  `user_id` varchar(191) NOT NULL,
  `resource` varchar(191) NOT NULL,
  `name` varchar(191) NOT NULL,
  `filter` varchar(4000) NOT NULL,
  `created_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `user_id` (`user_id`,`resource`,`name`),
  CONSTRAINT `saved_views_user_id_fk` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `export_requests` (
  `id` varchar(191) NOT NULL,
  `components` varchar(4000) NOT NULL,
  `requested_by` varchar(191) DEFAULT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'pending',
  `filename` varchar(191) DEFAULT NULL,
  `size_bytes` bigint DEFAULT NULL,
  `error` varchar(2000) DEFAULT NULL,
  `created_at` varchar(32) NOT NULL,
  `started_at` varchar(32) DEFAULT NULL,
  `finished_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `export_requests_status_index` (`status`),
  KEY `export_requests_requested_by_index` (`requested_by`),
  CONSTRAINT `export_requests_requested_by_fk` FOREIGN KEY (`requested_by`) REFERENCES `users` (`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `announcements` (
  `id` varchar(24) NOT NULL,
  `title` varchar(191) NOT NULL,
  `content` mediumtext NOT NULL,
  `background` varchar(16) NOT NULL DEFAULT 'dark',
  `visibility` varchar(191) NOT NULL DEFAULT '[]',
  `starts_at` varchar(32) DEFAULT NULL,
  `ends_at` varchar(32) DEFAULT NULL,
  `status` varchar(16) NOT NULL DEFAULT 'on',
  `priority` bigint NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `announcements_status` (`status`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
