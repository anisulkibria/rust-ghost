-- The mysql migrations 0001-0105, as they were before the phase 3 squash
-- (docs/table-consolidation.md). vuuut_db::pool replays the ones an older
-- database lacks, then moves its ledger to the squashed files.
-- Each migration follows a marker line giving its version, name and exact
-- length in bytes. Do not edit: the bytes are what sqlx checksums.

-- legacy: 0001 init 31778
-- Ghost-rust initial schema.
-- Column names/types mirror Ghost's server/data/schema/schema.js so that a
-- real Ghost SQLite database can be imported via INSERT INTO ... SELECT.
-- PKs are app-generated 24-hex ObjectIds; booleans are 0/1; dates are
-- TEXT 'YYYY-MM-DD HH:mm:ss' UTC.

CREATE TABLE IF NOT EXISTS posts (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `uuid` VARCHAR(36) ,
    `title` VARCHAR(1000) ,
    `slug` VARCHAR(191) NOT NULL,
    `mobiledoc` MEDIUMTEXT ,
    `lexical` MEDIUMTEXT ,
    `html` MEDIUMTEXT ,
    `comment_id` VARCHAR(50) ,
    `plaintext` MEDIUMTEXT ,
    `feature_image` VARCHAR(2000) ,
    `featured` SMALLINT NOT NULL DEFAULT 0,
    `type` VARCHAR(50) NOT NULL DEFAULT 'post',
    `status` VARCHAR(50) NOT NULL DEFAULT 'draft',
    `locale` VARCHAR(6) ,
    `visibility` VARCHAR(50) NOT NULL DEFAULT 'public',
    `email_recipient_filter` MEDIUMTEXT ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32) ,
    `published_at` VARCHAR(32) ,
    `published_by` VARCHAR(24) ,
    `custom_excerpt` VARCHAR(2000) ,
    `auto_excerpt` VARCHAR(500) ,
    `reading_time` BIGINT UNSIGNED,
    `codeinjection_head` MEDIUMTEXT ,
    `codeinjection_foot` MEDIUMTEXT ,
    `custom_template` VARCHAR(100) ,
    `canonical_url` VARCHAR(2000) ,
    `newsletter_id` VARCHAR(191) ,
    `show_title_and_feature_image` SMALLINT NOT NULL DEFAULT 1
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX posts_uuid_idx ON posts (`uuid`);
CREATE INDEX posts_published_at_idx ON posts (`published_at`);
CREATE INDEX posts_updated_at_idx ON posts (`updated_at`);
CREATE INDEX posts_type_status_idx ON posts (`type`, `status`, `updated_at`);
CREATE UNIQUE INDEX posts_slug_type_unique ON posts (`slug`, `type`);

CREATE TABLE IF NOT EXISTS posts_meta (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `post_id` VARCHAR(191) NOT NULL UNIQUE ,
    `og_image` VARCHAR(2000) ,
    `og_title` VARCHAR(300) ,
    `og_description` VARCHAR(500) ,
    `twitter_image` VARCHAR(2000) ,
    `twitter_title` VARCHAR(300) ,
    `twitter_description` VARCHAR(500) ,
    `meta_title` VARCHAR(300) ,
    `meta_description` VARCHAR(500) ,
    `email_subject` VARCHAR(300) ,
    `email_only` SMALLINT NOT NULL DEFAULT 0,
    `email_preview` VARCHAR(300) ,
    `frontmatter` MEDIUMTEXT ,
    `feature_image_alt` VARCHAR(2000) ,
    `feature_image_caption` VARCHAR(1000)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS users (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `name` VARCHAR(191) NOT NULL,
    `slug` VARCHAR(191) NOT NULL UNIQUE,
    `password` VARCHAR(60) NOT NULL,
    `email` VARCHAR(191) NOT NULL UNIQUE,
    `profile_image` VARCHAR(2000) ,
    `cover_image` VARCHAR(2000) ,
    `bio` VARCHAR(2000) ,
    `website` VARCHAR(2000) ,
    `location` VARCHAR(150) ,
    `facebook` VARCHAR(2000) ,
    `twitter` VARCHAR(2000) ,
    `threads` VARCHAR(191) ,
    `bluesky` VARCHAR(191) ,
    `mastodon` VARCHAR(191) ,
    `tiktok` VARCHAR(191) ,
    `youtube` VARCHAR(191) ,
    `instagram` VARCHAR(191) ,
    `linkedin` VARCHAR(191) ,
    `accessibility` MEDIUMTEXT ,
    `status` VARCHAR(50) NOT NULL DEFAULT 'active',
    `locale` VARCHAR(6) ,
    `visibility` VARCHAR(50) NOT NULL DEFAULT 'public',
    `meta_title` VARCHAR(300) ,
    `meta_description` VARCHAR(500) ,
    `tour` MEDIUMTEXT ,
    `last_seen` VARCHAR(32) ,
    `comment_notifications` SMALLINT NOT NULL DEFAULT 1,
    `free_member_signup_notification` SMALLINT NOT NULL DEFAULT 1,
    `paid_subscription_started_notification` SMALLINT NOT NULL DEFAULT 1,
    `paid_subscription_canceled_notification` SMALLINT NOT NULL DEFAULT 0,
    `mention_notifications` SMALLINT NOT NULL DEFAULT 1,
    `recommendation_notifications` SMALLINT NOT NULL DEFAULT 1,
    `milestone_notifications` SMALLINT NOT NULL DEFAULT 1,
    `donation_notifications` SMALLINT NOT NULL DEFAULT 1,
    `gift_subscription_notifications` SMALLINT NOT NULL DEFAULT 1,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS tags (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `name` VARCHAR(191) NOT NULL,
    `slug` VARCHAR(191) NOT NULL UNIQUE,
    `description` VARCHAR(500) ,
    `feature_image` VARCHAR(2000) ,
    `parent_id` VARCHAR(24) ,
    `visibility` VARCHAR(50) NOT NULL DEFAULT 'public',
    `og_image` VARCHAR(2000) ,
    `og_title` VARCHAR(300) ,
    `og_description` VARCHAR(500) ,
    `twitter_image` VARCHAR(2000) ,
    `twitter_title` VARCHAR(300) ,
    `twitter_description` VARCHAR(500) ,
    `meta_title` VARCHAR(300) ,
    `meta_description` VARCHAR(500) ,
    `codeinjection_head` MEDIUMTEXT ,
    `codeinjection_foot` MEDIUMTEXT ,
    `canonical_url` VARCHAR(2000) ,
    `accent_color` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS posts_tags (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `post_id` VARCHAR(191) NOT NULL ,
    `tag_id` VARCHAR(191) NOT NULL ,
    `sort_order` BIGINT UNSIGNED NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX posts_tags_post_id_tag_id_idx ON posts_tags (`post_id`, `tag_id`);

CREATE TABLE IF NOT EXISTS posts_authors (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `post_id` VARCHAR(191) NOT NULL ,
    `author_id` VARCHAR(191) NOT NULL ,
    `sort_order` BIGINT UNSIGNED NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX posts_authors_post_id_author_id_idx ON posts_authors (`post_id`, `author_id`);

CREATE TABLE IF NOT EXISTS roles (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `name` VARCHAR(50) NOT NULL UNIQUE,
    `description` VARCHAR(2000) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS roles_users (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `role_id` VARCHAR(24) NOT NULL,
    `user_id` VARCHAR(24) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS permissions (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `name` VARCHAR(50) NOT NULL UNIQUE,
    `object_type` VARCHAR(50) NOT NULL,
    `action_type` VARCHAR(50) NOT NULL,
    `object_id` VARCHAR(24) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS permissions_users (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `user_id` VARCHAR(24) NOT NULL,
    `permission_id` VARCHAR(24) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS permissions_roles (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `role_id` VARCHAR(24) NOT NULL,
    `permission_id` VARCHAR(24) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS settings (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `group` VARCHAR(50) NOT NULL DEFAULT 'core',
    `key` VARCHAR(50) NOT NULL UNIQUE,
    `value` MEDIUMTEXT ,
    `type` VARCHAR(50) NOT NULL DEFAULT 'string',
    `flags` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS sessions (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `session_id` VARCHAR(32) NOT NULL UNIQUE,
    `user_id` VARCHAR(24) NOT NULL,
    `session_data` VARCHAR(2000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS integrations (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `type` VARCHAR(50) NOT NULL DEFAULT 'custom',
    `name` VARCHAR(191) NOT NULL,
    `slug` VARCHAR(191) NOT NULL UNIQUE,
    `icon_image` VARCHAR(2000) ,
    `description` VARCHAR(2000) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS webhooks (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `event` VARCHAR(50) NOT NULL,
    `target_url` VARCHAR(2000) NOT NULL,
    `name` VARCHAR(191) ,
    `secret` VARCHAR(191) ,
    `api_version` VARCHAR(50) NOT NULL DEFAULT 'v2',
    `integration_id` VARCHAR(191) NOT NULL ,
    `last_triggered_at` VARCHAR(32) ,
    `last_triggered_status` VARCHAR(50) ,
    `last_triggered_error` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS api_keys (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `type` VARCHAR(50) NOT NULL,
    `secret` VARCHAR(191) NOT NULL UNIQUE,
    `role_id` VARCHAR(24) ,
    `integration_id` VARCHAR(191) ,
    `user_id` VARCHAR(24) ,
    `last_seen_at` VARCHAR(32) ,
    `last_seen_version` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS actions (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `resource_id` VARCHAR(24) ,
    `resource_type` VARCHAR(50) NOT NULL,
    `actor_id` VARCHAR(24) NOT NULL,
    `actor_type` VARCHAR(50) NOT NULL,
    `event` VARCHAR(50) NOT NULL,
    `context` VARCHAR(4000) ,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX actions_resource_idx ON actions (`resource_type`, `resource_id`);

CREATE TABLE IF NOT EXISTS invites (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `role_id` VARCHAR(24) NOT NULL,
    `token` VARCHAR(191) NOT NULL UNIQUE,
    `expires` BIGINT NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS brute (
    `key` VARCHAR(191) PRIMARY KEY NOT NULL,
    `firstRequest` BIGINT ,
    `lastRequest` BIGINT ,
    `lifetime` BIGINT ,
    `count` BIGINT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS tokens (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `token` VARCHAR(64) NOT NULL,
    `uuid` VARCHAR(36) UNIQUE,
    `data` VARCHAR(2000) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32) ,
    `first_used_at` VARCHAR(32) ,
    `used_count` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `otc_used_count` BIGINT UNSIGNED NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX tokens_token_idx ON tokens (`token`);

CREATE TABLE IF NOT EXISTS snippets (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `name` VARCHAR(191) NOT NULL UNIQUE,
    `mobiledoc` MEDIUMTEXT NOT NULL,
    `lexical` MEDIUMTEXT ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS custom_theme_settings (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `theme` VARCHAR(191) NOT NULL,
    `key` VARCHAR(191) NOT NULL,
    `value` MEDIUMTEXT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE UNIQUE INDEX custom_theme_settings_theme_key_unique ON custom_theme_settings (`theme`, `key`);

-- ---------------------------------------------------------------------------
-- Deferred-phase tables (members/newsletters/emails/comments/offers/tiers).
-- Schema-only so future phases and Ghost DB imports have somewhere to land.
-- ---------------------------------------------------------------------------

CREATE TABLE IF NOT EXISTS members (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `uuid` VARCHAR(36) UNIQUE,
    `transient_id` VARCHAR(191) NOT NULL UNIQUE,
    `email` VARCHAR(191) NOT NULL UNIQUE,
    `status` VARCHAR(50) NOT NULL DEFAULT 'free',
    `name` VARCHAR(191) ,
    `expertise` VARCHAR(50) ,
    `note` VARCHAR(2000) ,
    `geolocation` VARCHAR(2000) ,
    `enable_comment_notifications` SMALLINT NOT NULL DEFAULT 1,
    `enable_updates_and_announcements` SMALLINT ,
    `email_count` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `email_opened_count` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `email_open_rate` BIGINT UNSIGNED,
    `email_disabled` SMALLINT NOT NULL DEFAULT 0,
    `last_seen_at` VARCHAR(32) ,
    `last_commented_at` VARCHAR(32) ,
    `commenting` VARCHAR(4000) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_created_at_idx ON members (`created_at`, `id`);
CREATE INDEX members_email_disabled_idx ON members (`email_disabled`);

CREATE TABLE IF NOT EXISTS products (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `name` VARCHAR(191) NOT NULL,
    `slug` VARCHAR(191) NOT NULL UNIQUE,
    `active` SMALLINT NOT NULL DEFAULT 1,
    `welcome_page_url` VARCHAR(2000) ,
    `visibility` VARCHAR(50) NOT NULL DEFAULT 'none',
    `trial_days` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `description` VARCHAR(191) ,
    `type` VARCHAR(50) NOT NULL DEFAULT 'paid',
    `currency` VARCHAR(50) ,
    `monthly_price` BIGINT UNSIGNED,
    `yearly_price` BIGINT UNSIGNED,
    `monthly_price_id` VARCHAR(24) ,
    `yearly_price_id` VARCHAR(24) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS members_products (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `product_id` VARCHAR(191) NOT NULL ,
    `sort_order` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `expiry_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS posts_products (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `post_id` VARCHAR(191) NOT NULL ,
    `product_id` VARCHAR(191) NOT NULL ,
    `sort_order` BIGINT UNSIGNED NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS benefits (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `name` VARCHAR(191) NOT NULL,
    `slug` VARCHAR(191) NOT NULL UNIQUE,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS products_benefits (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `product_id` VARCHAR(191) NOT NULL ,
    `benefit_id` VARCHAR(191) NOT NULL ,
    `sort_order` BIGINT UNSIGNED NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS offers (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `active` SMALLINT NOT NULL DEFAULT 0,
    `name` VARCHAR(191) NOT NULL UNIQUE,
    `code` VARCHAR(191) NOT NULL UNIQUE,
    `product_id` VARCHAR(191) NOT NULL ,
    `stripe_coupon_id` VARCHAR(255) UNIQUE,
    `interval` VARCHAR(50) ,
    `currency` VARCHAR(50) ,
    `discount_type` VARCHAR(50) ,
    `discount_amount` BIGINT ,
    `duration` VARCHAR(50) ,
    `duration_in_months` BIGINT ,
    `portal_title` VARCHAR(191) ,
    `portal_description` VARCHAR(2000) ,
    `redemption_type` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS newsletters (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `uuid` VARCHAR(36) ,
    `name` VARCHAR(191) NOT NULL UNIQUE,
    `description` VARCHAR(2000) ,
    `feedback_enabled` SMALLINT NOT NULL DEFAULT 0,
    `slug` VARCHAR(191) NOT NULL UNIQUE,
    `sender_name` VARCHAR(191) ,
    `sender_email` VARCHAR(191) ,
    `sender_reply_to` VARCHAR(191) NOT NULL DEFAULT 'newsletter',
    `status` VARCHAR(50) NOT NULL DEFAULT 'active',
    `visibility` VARCHAR(50) NOT NULL DEFAULT 'members',
    `subscribe_on_signup` SMALLINT NOT NULL DEFAULT 1,
    `sort_order` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `header_image` VARCHAR(2000) ,
    `show_header_icon` SMALLINT NOT NULL DEFAULT 1,
    `show_header_title` SMALLINT NOT NULL DEFAULT 1,
    `show_excerpt` SMALLINT NOT NULL DEFAULT 0,
    `show_feature_image` SMALLINT NOT NULL DEFAULT 1,
    `footer_content` VARCHAR(4000) ,
    `show_badge` SMALLINT NOT NULL DEFAULT 1,
    `show_header_name` SMALLINT NOT NULL DEFAULT 1,
    `show_post_title_section` SMALLINT NOT NULL DEFAULT 1,
    `show_comment_cta` SMALLINT NOT NULL DEFAULT 1,
    `show_subscription_details` SMALLINT NOT NULL DEFAULT 0,
    `show_latest_posts` SMALLINT NOT NULL DEFAULT 0,
    `show_share_button` SMALLINT NOT NULL DEFAULT 0,
    `background_color` VARCHAR(50) NOT NULL DEFAULT 'light',
    `post_title_color` VARCHAR(50) ,
    `header_background_color` VARCHAR(50) NOT NULL DEFAULT 'transparent',
    `section_title_color` VARCHAR(50) ,
    `divider_color` VARCHAR(50) ,
    `button_color` VARCHAR(50) DEFAULT 'accent',
    `link_color` VARCHAR(50) DEFAULT 'accent',
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS members_newsletters (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `newsletter_id` VARCHAR(191) NOT NULL ,
    `status` VARCHAR(50) NOT NULL DEFAULT 'confirmed'
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS emails (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `post_id` VARCHAR(24) NOT NULL UNIQUE,
    `status` VARCHAR(50) NOT NULL DEFAULT 'pending',
    `recipient_filter` MEDIUMTEXT ,
    `error` VARCHAR(2000) ,
    `error_data` MEDIUMTEXT ,
    `email_count` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `delivered_count` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `opened_count` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `failed_count` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `subject` VARCHAR(300) ,
    `from` VARCHAR(2000) ,
    `reply_to` VARCHAR(2000) ,
    `html` MEDIUMTEXT ,
    `plaintext` MEDIUMTEXT ,
    `source` MEDIUMTEXT ,
    `track_opens` SMALLINT NOT NULL DEFAULT 0,
    `track_clicks` SMALLINT NOT NULL DEFAULT 0,
    `feedback_enabled` SMALLINT NOT NULL DEFAULT 0,
    `submitted_at` VARCHAR(32) ,
    `newsletter_id` VARCHAR(191) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS email_batches (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `email_id` VARCHAR(191) NOT NULL ,
    `provider_id` VARCHAR(191) ,
    `status` VARCHAR(50) NOT NULL DEFAULT 'submitted',
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS email_recipients (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `email_id` VARCHAR(191) NOT NULL ,
    `member_id` VARCHAR(24) ,
    `batch_id` VARCHAR(24) ,
    `status` VARCHAR(50) NOT NULL DEFAULT 'pending',
    `delivered_at` VARCHAR(32) ,
    `opened_at` VARCHAR(32) ,
    `failed_at` VARCHAR(32) ,
    `error_code` BIGINT ,
    `error` VARCHAR(2000) ,
    `email_address` VARCHAR(191) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX email_recipients_email_member_idx ON email_recipients (`email_id`, `member_id`);

CREATE TABLE IF NOT EXISTS email_recipient_failures (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `email_id` VARCHAR(191) NOT NULL ,
    `email_recipient_id` VARCHAR(24) ,
    `member_id` VARCHAR(24) ,
    `message` VARCHAR(2000) ,
    `failed_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS comments (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `post_id` VARCHAR(191) NOT NULL ,
    `member_id` VARCHAR(191) ,
    `parent_id` VARCHAR(191) ,
    `in_reply_to_id` VARCHAR(191) ,
    `status` VARCHAR(50) NOT NULL DEFAULT 'published',
    `html` MEDIUMTEXT ,
    `edited_at` VARCHAR(32) ,
    `pinned_at` VARCHAR(32) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX comments_post_id_idx ON comments (`post_id`, `status`);

CREATE TABLE IF NOT EXISTS comment_likes (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `comment_id` VARCHAR(191) NOT NULL ,
    `member_id` VARCHAR(191) NOT NULL ,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE UNIQUE INDEX comment_likes_unique ON comment_likes (`comment_id`, `member_id`);

CREATE TABLE IF NOT EXISTS comment_reports (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `comment_id` VARCHAR(191) NOT NULL ,
    `member_id` VARCHAR(191) NOT NULL ,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE UNIQUE INDEX comment_reports_unique ON comment_reports (`comment_id`, `member_id`);

CREATE TABLE IF NOT EXISTS labels (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `name` VARCHAR(191) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE UNIQUE INDEX labels_name_unique ON labels (`name`);

CREATE TABLE IF NOT EXISTS members_labels (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `label_id` VARCHAR(191) NOT NULL ,
    `member_id` VARCHAR(191) NOT NULL ,
    `sort_order` BIGINT UNSIGNED NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE UNIQUE INDEX members_labels_unique ON members_labels (`member_id`, `label_id`);

CREATE TABLE IF NOT EXISTS mobiledoc_revisions (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `post_id` VARCHAR(24) NOT NULL,
    `mobiledoc` MEDIUMTEXT ,
    `created_at_ts` BIGINT NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX mobiledoc_revisions_post_idx ON mobiledoc_revisions (`post_id`);

CREATE TABLE IF NOT EXISTS post_revisions (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `post_id` VARCHAR(24) NOT NULL,
    `lexical` MEDIUMTEXT ,
    `created_at_ts` BIGINT NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    `author_id` VARCHAR(191) ,
    `reason` VARCHAR(50) ,
    `feature_image` VARCHAR(2000) ,
    `feature_image_caption` VARCHAR(1000)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX post_revisions_post_idx ON post_revisions (`post_id`);

CREATE TABLE IF NOT EXISTS milestones (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `type` VARCHAR(50) NOT NULL,
    `value` VARCHAR(191) NOT NULL,
    `unit` VARCHAR(50) NOT NULL,
    `reached_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS recommendations (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `url` VARCHAR(2000) NOT NULL,
    `title` VARCHAR(191) NOT NULL,
    `description` VARCHAR(2000) ,
    `one_click_subscribe` SMALLINT NOT NULL DEFAULT 0,
    `featured` SMALLINT NOT NULL DEFAULT 0,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS recommendation_click_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `recommendation_id` VARCHAR(191) NOT NULL ,
    `member_id` VARCHAR(24) ,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS recommendation_subscribe_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `recommendation_id` VARCHAR(191) NOT NULL ,
    `member_id` VARCHAR(24) ,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS members_created_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(24) NOT NULL,
    `source` VARCHAR(50) NOT NULL DEFAULT 'admin',
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_created_events_idx ON members_created_events (`member_id`, `source`);

CREATE TABLE IF NOT EXISTS members_stripe_customers (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `customer_id` VARCHAR(191) NOT NULL UNIQUE,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS subscriptions (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `customer_id` VARCHAR(191) NOT NULL,
    `subscription_id` VARCHAR(191) NOT NULL UNIQUE,
    `status` VARCHAR(50) ,
    `cancel_at_period_end` SMALLINT ,
    `current_period_end` VARCHAR(32) ,
    `start_date` VARCHAR(32) ,
    `default_payment_card_last4` VARCHAR(4) ,
    `stripe_price_id` VARCHAR(255) ,
    `plan_id` VARCHAR(191) ,
    `plan_interval` VARCHAR(50) ,
    `plan_currency` VARCHAR(50) ,
    `plan_nickname` VARCHAR(50) ,
    `plan_amount` BIGINT ,
    `mrr` DOUBLE ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS stripe_products (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `stripe_product_id` VARCHAR(255) NOT NULL UNIQUE,
    `product_id` VARCHAR(191) NOT NULL ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS stripe_prices (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `stripe_price_id` VARCHAR(255) NOT NULL UNIQUE,
    `stripe_product_id` VARCHAR(255) NOT NULL,
    `active` SMALLINT NOT NULL DEFAULT 1,
    `nickname` VARCHAR(50) ,
    `amount` BIGINT ,
    `currency` VARCHAR(50) ,
    `interval` VARCHAR(50) ,
    `type` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE posts ADD CONSTRAINT posts_newsletter_id_fk FOREIGN KEY (`newsletter_id`) REFERENCES newsletters(`id`);
ALTER TABLE posts_meta ADD CONSTRAINT posts_meta_post_id_fk FOREIGN KEY (`post_id`) REFERENCES posts(`id`) ON DELETE CASCADE;
ALTER TABLE posts_tags ADD CONSTRAINT posts_tags_post_id_fk FOREIGN KEY (`post_id`) REFERENCES posts(`id`) ON DELETE CASCADE;
ALTER TABLE posts_tags ADD CONSTRAINT posts_tags_tag_id_fk2 FOREIGN KEY (`tag_id`) REFERENCES tags(`id`) ON DELETE CASCADE;
ALTER TABLE posts_authors ADD CONSTRAINT posts_authors_post_id_fk FOREIGN KEY (`post_id`) REFERENCES posts(`id`) ON DELETE CASCADE;
ALTER TABLE posts_authors ADD CONSTRAINT posts_authors_author_id_fk2 FOREIGN KEY (`author_id`) REFERENCES users(`id`) ON DELETE CASCADE;
ALTER TABLE webhooks ADD CONSTRAINT webhooks_integration_id_fk FOREIGN KEY (`integration_id`) REFERENCES integrations(`id`) ON DELETE CASCADE;
ALTER TABLE api_keys ADD CONSTRAINT api_keys_integration_id_fk FOREIGN KEY (`integration_id`) REFERENCES integrations(`id`) ON DELETE CASCADE;
ALTER TABLE members_products ADD CONSTRAINT members_products_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_products ADD CONSTRAINT members_products_product_id_fk2 FOREIGN KEY (`product_id`) REFERENCES products(`id`) ON DELETE CASCADE;
ALTER TABLE posts_products ADD CONSTRAINT posts_products_post_id_fk FOREIGN KEY (`post_id`) REFERENCES posts(`id`) ON DELETE CASCADE;
ALTER TABLE posts_products ADD CONSTRAINT posts_products_product_id_fk2 FOREIGN KEY (`product_id`) REFERENCES products(`id`) ON DELETE CASCADE;
ALTER TABLE products_benefits ADD CONSTRAINT products_benefits_product_id_fk FOREIGN KEY (`product_id`) REFERENCES products(`id`) ON DELETE CASCADE;
ALTER TABLE products_benefits ADD CONSTRAINT products_benefits_benefit_id_fk2 FOREIGN KEY (`benefit_id`) REFERENCES benefits(`id`) ON DELETE CASCADE;
ALTER TABLE offers ADD CONSTRAINT offers_product_id_fk FOREIGN KEY (`product_id`) REFERENCES products(`id`) ON DELETE CASCADE;
ALTER TABLE members_newsletters ADD CONSTRAINT members_newsletters_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_newsletters ADD CONSTRAINT members_newsletters_newsletter_id_fk2 FOREIGN KEY (`newsletter_id`) REFERENCES newsletters(`id`) ON DELETE CASCADE;
ALTER TABLE emails ADD CONSTRAINT emails_newsletter_id_fk FOREIGN KEY (`newsletter_id`) REFERENCES newsletters(`id`);
ALTER TABLE email_batches ADD CONSTRAINT email_batches_email_id_fk FOREIGN KEY (`email_id`) REFERENCES emails(`id`) ON DELETE CASCADE;
ALTER TABLE email_recipients ADD CONSTRAINT email_recipients_email_id_fk FOREIGN KEY (`email_id`) REFERENCES emails(`id`) ON DELETE CASCADE;
ALTER TABLE email_recipient_failures ADD CONSTRAINT email_recipient_failures_email_id_fk FOREIGN KEY (`email_id`) REFERENCES emails(`id`) ON DELETE CASCADE;
ALTER TABLE comments ADD CONSTRAINT comments_post_id_fk FOREIGN KEY (`post_id`) REFERENCES posts(`id`) ON DELETE CASCADE;
ALTER TABLE comments ADD CONSTRAINT comments_member_id_fk2 FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE SET NULL;
ALTER TABLE comments ADD CONSTRAINT comments_parent_id_fk3 FOREIGN KEY (`parent_id`) REFERENCES comments(`id`) ON DELETE CASCADE;
ALTER TABLE comments ADD CONSTRAINT comments_in_reply_to_id_fk4 FOREIGN KEY (`in_reply_to_id`) REFERENCES comments(`id`) ON DELETE SET NULL;
ALTER TABLE comment_likes ADD CONSTRAINT comment_likes_comment_id_fk FOREIGN KEY (`comment_id`) REFERENCES comments(`id`) ON DELETE CASCADE;
ALTER TABLE comment_likes ADD CONSTRAINT comment_likes_member_id_fk2 FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE comment_reports ADD CONSTRAINT comment_reports_comment_id_fk FOREIGN KEY (`comment_id`) REFERENCES comments(`id`) ON DELETE CASCADE;
ALTER TABLE comment_reports ADD CONSTRAINT comment_reports_member_id_fk2 FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_labels ADD CONSTRAINT members_labels_label_id_fk FOREIGN KEY (`label_id`) REFERENCES labels(`id`) ON DELETE CASCADE;
ALTER TABLE members_labels ADD CONSTRAINT members_labels_member_id_fk2 FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE post_revisions ADD CONSTRAINT post_revisions_author_id_fk FOREIGN KEY (`author_id`) REFERENCES users(`id`);
ALTER TABLE recommendation_click_events ADD CONSTRAINT recommendation_click_events_recommendation_id_fk FOREIGN KEY (`recommendation_id`) REFERENCES recommendations(`id`) ON DELETE CASCADE;
ALTER TABLE recommendation_subscribe_events ADD CONSTRAINT recommendation_subscribe_events_recommendation_id_fk FOREIGN KEY (`recommendation_id`) REFERENCES recommendations(`id`) ON DELETE CASCADE;
ALTER TABLE members_stripe_customers ADD CONSTRAINT members_stripe_customers_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE subscriptions ADD CONSTRAINT subscriptions_plan_id_fk FOREIGN KEY (`plan_id`) REFERENCES products(`id`);
ALTER TABLE stripe_products ADD CONSTRAINT stripe_products_product_id_fk FOREIGN KEY (`product_id`) REFERENCES products(`id`) ON DELETE CASCADE;

-- legacy: 0002 analytics 3195
-- Web analytics: page views, their attribution columns, and the Tinybird sync log.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- page_views  (was 0003_page_views.sql)
-- ============================================================================

-- Lightweight page-view analytics (this port's take on Ghost's web analytics).
-- One row per HTML page view; `viewer` is the anonymous cookie id used to
-- approximate unique visitors. Gated on the `web_analytics` setting.
CREATE TABLE IF NOT EXISTS page_views (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `path` VARCHAR(2000) NOT NULL,
    `viewer` VARCHAR(64) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX page_views_created_at_idx ON page_views (`created_at`);
CREATE INDEX page_views_viewer_idx ON page_views (`viewer`);

-- ============================================================================
-- page_view_attribution  (was 0011_page_view_attribution.sql)
-- ============================================================================

-- Page views gain the two dimensions Ghost's native analytics breaks traffic
-- down by: where the visit came from, and which audience it belongs to.
--
-- `referrer` holds the referring host, already reduced to a source
-- ("google.com", "t.co") rather than a full URL — the admin never needs the
-- path, and keeping it out means no query strings land in the table.
-- NULL means the visit arrived with no referrer, which reads as Direct.
--
-- `audience` is 'public', 'free' or 'paid' as of the moment of the view, so a
-- member upgrading later does not rewrite their own history.
ALTER TABLE page_views ADD COLUMN `referrer` VARCHAR(191);
ALTER TABLE page_views ADD COLUMN `audience` VARCHAR(20) NOT NULL DEFAULT 'public';

CREATE INDEX page_views_referrer_idx ON page_views (`referrer`);

-- ============================================================================
-- tinybird_syncs  (was 0033_tinybird_syncs.sql)
-- ============================================================================

-- Where the Tinybird sync got to, per table.
--
-- The sync is incremental and resumable: each run picks up from the last row
-- it confirmed delivered rather than re-reading the table. The cursor is a
-- pair because `updated_at` alone is not unique — two rows written in the
-- same second would make the watermark either skip one or resend it forever,
-- so the row id breaks the tie.
--
-- Matches Ghost's `tinybird_syncs` (`core/server/data/schema/schema.js`) so a
-- database moved between the two carries its position with it.
CREATE TABLE IF NOT EXISTS tinybird_syncs (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `table_name` VARCHAR(191) NOT NULL UNIQUE,
    `last_synced_updated_at` VARCHAR(32) NOT NULL,
    `last_synced_id` VARCHAR(24) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- legacy: 0003 publishing 13553
-- Site and publishing: the editor's markdown source, staff invites, the site name,
-- publishing workflows, gift links, recommendations, exports and integration roles.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- editor_markdown  (was 0002_editor_markdown.sql)
-- ============================================================================

-- Markdown source for posts authored in the built-in editor (round-trip).
-- Ghost itself stores editor state in mobiledoc/lexical; ghost-rust's admin
-- editor is markdown-first so it keeps the source here. Extra columns don't
-- affect INSERT INTO ... SELECT imports from a real Ghost database.
ALTER TABLE posts ADD COLUMN `markdown` MEDIUMTEXT;

-- ============================================================================
-- invites_email_status  (was 0006_invites_email_status.sql)
-- ============================================================================

-- Staff invites need an email and a status.
--
-- The initial schema carried only `role_id`, `token` and `expires`, which is
-- enough to *redeem* an invite but not to show one: Settings → Staff lists
-- pending invitations by address, and resending one has to know where to send
-- it. Ghost's own `invites` table has both columns (status is
-- 'pending' | 'sent'), so this brings the table in line.
--
-- SQLite's ALTER TABLE ADD COLUMN cannot add a UNIQUE column, so uniqueness
-- on email is enforced by a separate index — which is what we want anyway:
-- one outstanding invite per address.
ALTER TABLE invites ADD COLUMN `email` VARCHAR(191) NOT NULL DEFAULT '';
ALTER TABLE invites ADD COLUMN `status` VARCHAR(50) NOT NULL DEFAULT 'pending';

CREATE UNIQUE INDEX invites_email_unique ON invites (`email`);

-- ============================================================================
-- site_name  (was 0018_site_name.sql)
-- ============================================================================

-- Keep the short publication name separate from its title. A blank name
-- falls back to the current title in themes and the admin UI.
INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'site', 'name', '', 'string', UTC_TIMESTAMP(), UTC_TIMESTAMP()
WHERE NOT EXISTS (SELECT 1 FROM settings WHERE `key` = 'name');

-- ============================================================================
-- publishing_workflows  (was 0019_publishing_workflows.sql)
-- ============================================================================

-- Persistent workflows shared by the admin UI, public endpoints and APIs.
ALTER TABLE post_revisions ADD COLUMN `snapshot` MEDIUMTEXT;
CREATE TABLE email_suppressions (
    `email` VARCHAR(191) PRIMARY KEY,
    `reason` VARCHAR(1000) NOT NULL,
    `provider` VARCHAR(191) NOT NULL DEFAULT 'local',
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE email_delivery_events (
    `id` VARCHAR(191) PRIMARY KEY,
    `event_type` VARCHAR(1000) NOT NULL,
    `email` VARCHAR(1000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE newsletter_links (
    `id` VARCHAR(191) PRIMARY KEY,
    `post_id` VARCHAR(191) NOT NULL ,
    `from_url` VARCHAR(191) NOT NULL,
    `to_url` VARCHAR(1000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32) NOT NULL,
    UNIQUE(post_id, from_url)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE newsletter_clicks (
    `id` VARCHAR(191) PRIMARY KEY,
    `link_id` VARCHAR(191) NOT NULL ,
    `member_uuid` VARCHAR(1000) NOT NULL,
    `created_at` VARCHAR(191) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX newsletter_clicks_link ON newsletter_clicks (`link_id`, `created_at`);
CREATE TABLE saved_views (
    `id` VARCHAR(191) PRIMARY KEY,
    `user_id` VARCHAR(191) NOT NULL ,
    `resource` VARCHAR(191) NOT NULL,
    `name` VARCHAR(191) NOT NULL,
    `filter` VARCHAR(4000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    UNIQUE(user_id, resource, name)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE article_gift_links (
    `id` VARCHAR(191) PRIMARY KEY,
    `post_id` VARCHAR(191) NOT NULL UNIQUE ,
    `token_hash` VARCHAR(191) NOT NULL UNIQUE,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE staff_password_resets (
    `token_hash` VARCHAR(191) PRIMARY KEY,
    `user_id` VARCHAR(191) NOT NULL ,
    `expires_at` VARCHAR(32) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE scheduled_gift_deliveries (
    `token` VARCHAR(191) PRIMARY KEY,
    `deliver_at` VARCHAR(32) NOT NULL,
    `sent_at` VARCHAR(32) ,
    `attempts` BIGINT NOT NULL DEFAULT 0,
    `last_error` VARCHAR(1000)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
ALTER TABLE labels ADD COLUMN `slug` VARCHAR(1000);
UPDATE labels SET slug=lower(replace(name,' ','-')) WHERE slug IS NULL;
CREATE TRIGGER labels_slug_on_insert BEFORE INSERT ON labels FOR EACH ROW
SET NEW.slug = IFNULL(NEW.slug, LOWER(REPLACE(NEW.name, ' ', '-')));
ALTER TABLE page_views ADD COLUMN `device` VARCHAR(191) NOT NULL DEFAULT 'unknown';
ALTER TABLE page_views ADD COLUMN `browser` VARCHAR(191) NOT NULL DEFAULT 'unknown';
CREATE INDEX page_views_realtime ON page_views (`created_at`, `viewer`);
ALTER TABLE scheduled_gift_deliveries ADD COLUMN `last_attempt_at` VARCHAR(32);
ALTER TABLE posts ADD COLUMN `newsletter_audience_filter` MEDIUMTEXT;
ALTER TABLE posts ADD COLUMN `newsletter_include_preview` SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE members_products ADD COLUMN `subscription_id` VARCHAR(191);
CREATE INDEX members_products_subscription ON members_products (`subscription_id`);
-- Existing recurring grants can be attributed where their price mapping is known.
UPDATE members_products SET subscription_id=(
    SELECT s.subscription_id FROM subscriptions s
    JOIN members_stripe_customers c ON c.customer_id=s.customer_id
    JOIN products p ON p.id=members_products.product_id
    WHERE c.member_id=members_products.member_id AND s.status IN ('active','trialing')
      AND (p.monthly_price_id=s.stripe_price_id OR p.yearly_price_id=s.stripe_price_id)
    ORDER BY s.created_at DESC LIMIT 1
) WHERE expiry_at IS NULL;
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at)
VALUES (lower(hex(RANDOM_BYTES(12))),'email','mailgun_webhook_signing_key','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE newsletter_links ADD CONSTRAINT newsletter_links_post_id_fk FOREIGN KEY (`post_id`) REFERENCES posts(`id`) ON DELETE CASCADE;
ALTER TABLE newsletter_clicks ADD CONSTRAINT newsletter_clicks_link_id_fk FOREIGN KEY (`link_id`) REFERENCES newsletter_links(`id`) ON DELETE CASCADE;
ALTER TABLE saved_views ADD CONSTRAINT saved_views_user_id_fk FOREIGN KEY (`user_id`) REFERENCES users(`id`) ON DELETE CASCADE;
ALTER TABLE article_gift_links ADD CONSTRAINT article_gift_links_post_id_fk FOREIGN KEY (`post_id`) REFERENCES posts(`id`) ON DELETE CASCADE;
ALTER TABLE staff_password_resets ADD CONSTRAINT staff_password_resets_user_id_fk FOREIGN KEY (`user_id`) REFERENCES users(`id`) ON DELETE CASCADE;

-- ============================================================================
-- article_gift_history  (was 0030_article_gift_history.sql)
-- ============================================================================

-- The live association is separate from historical tokens, as in Ghost 6.73.
-- Legacy hashed links remain valid until their post's next reset/revocation.
CREATE TABLE gift_links (
    `token` VARCHAR(191) NOT NULL PRIMARY KEY,
    `post_id` VARCHAR(191) NOT NULL ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX gift_links_post_id ON gift_links (`post_id`);
CREATE TABLE post_gift_links (
    `post_id` VARCHAR(191) NOT NULL UNIQUE ,
    `gift_link_token` VARCHAR(191) NOT NULL PRIMARY KEY ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE gift_links ADD CONSTRAINT gift_links_post_id_fk FOREIGN KEY (`post_id`) REFERENCES posts(`id`) ON DELETE CASCADE;
ALTER TABLE post_gift_links ADD CONSTRAINT post_gift_links_post_id_fk FOREIGN KEY (`post_id`) REFERENCES posts(`id`) ON DELETE CASCADE;
ALTER TABLE post_gift_links ADD CONSTRAINT post_gift_links_gift_link_token_fk2 FOREIGN KEY (`gift_link_token`) REFERENCES gift_links(`token`) ON DELETE CASCADE;

-- ============================================================================
-- recommendation_metadata  (was 0031_recommendation_metadata.sql)
-- ============================================================================

-- Recommendation display metadata.
--
-- `POST /recommendations/check` already reads a candidate publication's
-- favicon, social image and excerpt out of its HTML, but there was nowhere to
-- keep them, so every saved recommendation rendered as a bare title and link.
-- Ghost stores all three on the row (`core/server/data/schema/schema.js`,
-- `recommendations`) and its theme helper and Portal list both read them.
ALTER TABLE recommendations ADD COLUMN `excerpt` VARCHAR(2000);
ALTER TABLE recommendations ADD COLUMN `featured_image` VARCHAR(2000);
ALTER TABLE recommendations ADD COLUMN `favicon` VARCHAR(2000);

-- ============================================================================
-- export_requests  (was 0032_export_requests.sql)
-- ============================================================================

-- Asynchronous site exports.
--
-- `POST /exports` answers 202 and builds the archive afterwards, because a
-- full export with media in it can take minutes and run to gigabytes — long
-- past any sensible request timeout, and far too large to hold in memory
-- while a browser waits. The row is how a caller finds the finished file, and
-- how the requester is told where to collect it.
CREATE TABLE IF NOT EXISTS export_requests (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    -- The component map as submitted, e.g. {"content":true,"media":false}.
    `components` VARCHAR(4000) NOT NULL,
    `requested_by` VARCHAR(191) ,
    -- pending | running | finished | failed
    `status` VARCHAR(50) NOT NULL DEFAULT 'pending',
    -- Name of the archive under content/exports/, once there is one.
    `filename` VARCHAR(191) ,
    `size_bytes` BIGINT ,
    `error` VARCHAR(2000) ,
    `created_at` VARCHAR(32) NOT NULL,
    `started_at` VARCHAR(32) ,
    `finished_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE INDEX export_requests_status_index ON export_requests (`status`);
CREATE INDEX export_requests_requested_by_index ON export_requests (`requested_by`);

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE export_requests ADD CONSTRAINT export_requests_requested_by_fk FOREIGN KEY (`requested_by`) REFERENCES users(`id`) ON DELETE SET NULL;

-- ============================================================================
-- internal_integration_roles  (was 0034_internal_integration_roles.sql)
-- ============================================================================

-- Least privilege for the two internal integrations.
--
-- Both were seeded with the broad "Admin Integration" role, which grants
-- almost everything: posts, members, settings, themes, users, webhooks. The
-- scheduler needs to publish a post. The backup needs to read and export.
-- Neither needs the rest, and both keys are readable from the database and
-- visible on the integrations screen — so the difference is the blast radius
-- if one gets out.
--
-- These are Ghost's own roles for these integrations
-- (`services/permissions/permissions-data.js`). Matched here so a key that
-- leaks can do only what its integration was ever for.
--
-- Scoped by integration slug, so a custom integration an operator
-- deliberately gave the admin role keeps it.
UPDATE api_keys
SET role_id = (SELECT id FROM roles WHERE name = 'Scheduler Integration'),
    updated_at = UTC_TIMESTAMP()
WHERE type = 'admin'
  AND integration_id IN (SELECT id FROM integrations WHERE slug = 'ghost-scheduler')
  AND EXISTS (SELECT 1 FROM roles WHERE name = 'Scheduler Integration');

UPDATE api_keys
SET role_id = (SELECT id FROM roles WHERE name = 'DB Backup Integration'),
    updated_at = UTC_TIMESTAMP()
WHERE type = 'admin'
  AND integration_id IN (SELECT id FROM integrations WHERE slug = 'ghost-backup')
  AND EXISTS (SELECT 1 FROM roles WHERE name = 'DB Backup Integration');

-- legacy: 0004 email 13253
-- Email: transport settings, newsletter design, open tracking, batching, SES and
-- the send-volume ledger.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- mail_settings  (was 0004_mail_settings.sql)
-- ============================================================================

-- Mail configuration, held in settings rather than a config file.
--
-- Ghost keeps the transactional transport in `config.<env>.json` under `mail`
-- and the bulk provider under `bulkEmail`, so changing either means editing a
-- file and restarting. This port edits both from Settings → Email and
-- Settings → Bulk email, which means they have to be rows.
--
-- `SettingsCache::set` is an UPDATE, not an upsert — an unknown key is a
-- hard error — so every key the UI writes must exist up front, including the
-- ones whose default is empty.
--
-- `mailgun_*` already exist from the initial schema; only the new keys are
-- inserted here. Credential rows are plain strings and are masked by the
-- Admin API, absent from the theme/Content API allowlist, and never rendered
-- back into the settings form.
INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), g, k, v, 'string', UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM (
    SELECT 'email' AS g, 'mail_transport'          AS k, ''    AS v UNION ALL
    SELECT 'email',       'mail_smtp_host',               ''         UNION ALL
    SELECT 'email',       'mail_smtp_port',               '587'      UNION ALL
    SELECT 'email',       'mail_smtp_security',           'starttls' UNION ALL
    SELECT 'email',       'mail_smtp_user',               ''         UNION ALL
    SELECT 'email',       'mail_smtp_pass',               ''         UNION ALL
    SELECT 'email',       'mail_from_address',            ''         UNION ALL
    SELECT 'email',       'mail_from_name',               ''         UNION ALL
    SELECT 'email',       'mail_reply_to',                ''         UNION ALL
    SELECT 'bulk_email',  'bulk_email_from_address',      ''
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.`key` = defaults.k);

-- ============================================================================
-- mail_transport_direct  (was 0005_mail_transport_direct.sql)
-- ============================================================================

-- Default the transactional transport to Direct, matching Ghost.
--
-- Ghost's mailer reads `config.get('mail').transport || 'direct'`, so a site
-- with no mail block sends via nodemailer's direct transport: an MX lookup
-- on the recipient's domain, then SMTP straight to their mail server with no
-- relay and no credentials. This port now does the same, so the stored
-- setting should say so rather than being blank.
--
-- Only blank rows are touched — a site that has already chosen SMTP keeps it.
UPDATE settings
SET value = 'Direct', updated_at = UTC_TIMESTAMP()
WHERE `key` = 'mail_transport' AND (value IS NULL OR trim(value) = '');

-- ============================================================================
-- newsletter_design  (was 0007_newsletter_design.sql)
-- ============================================================================

-- Newsletter design settings.
--
-- 0001 created `newsletters` with the columns Ghost had at the time. Ghost 6
-- added typography and shape settings on top, and the email template reads
-- all of them, so the table needs the rest of the set. Names, types and
-- defaults are copied from `core/server/data/schema/schema.js` so a real
-- Ghost database still imports cleanly.
--
-- SQLite's ALTER TABLE ADD COLUMN is cheap and does not rewrite the table.
-- There is no IF NOT EXISTS for it, which is fine: sqlx records the migration
-- and never reruns it.

-- Typography. `title_*` covers the post title and headings; `body_*` the
-- post body.
ALTER TABLE newsletters ADD COLUMN `title_font_category` VARCHAR(191) NOT NULL DEFAULT 'sans_serif';
ALTER TABLE newsletters ADD COLUMN `title_alignment` VARCHAR(191) NOT NULL DEFAULT 'center';
ALTER TABLE newsletters ADD COLUMN `title_font_weight` VARCHAR(50) NOT NULL DEFAULT 'bold';
ALTER TABLE newsletters ADD COLUMN `body_font_category` VARCHAR(191) NOT NULL DEFAULT 'sans_serif';

-- Links and buttons. `link_color`/`button_color` already exist and hold
-- either the sentinel 'accent' or a '#rrggbb' value; these add the styling
-- that goes with them.
ALTER TABLE newsletters ADD COLUMN `link_style` VARCHAR(50) NOT NULL DEFAULT 'underline';
ALTER TABLE newsletters ADD COLUMN `button_style` VARCHAR(50) NOT NULL DEFAULT 'fill';
ALTER TABLE newsletters ADD COLUMN `button_corners` VARCHAR(50) NOT NULL DEFAULT 'rounded';

-- Image corners: 'square' or 'rounded'.
ALTER TABLE newsletters ADD COLUMN `image_corners` VARCHAR(50) NOT NULL DEFAULT 'square';

-- ============================================================================
-- newsletter_named_after_site  (was 0008_newsletter_named_after_site.sql)
-- ============================================================================

-- Name the default newsletter after the site.
--
-- Ghost's fixture calls it "Default Newsletter" and ships with
-- `show_header_name` off, so upstream nobody ever reads that name. This port
-- shows it in the email header, where "Default Newsletter" under the site
-- title is plainly a leftover from a fixture file — a subscriber should see
-- the publication they subscribed to.
--
-- From here on the name is derived from the site title (see
-- `repos::newsletters::default_name`, and `SettingsCache::set`, which keeps
-- the two in step when the title changes). This brings existing installs in
-- line; a newsletter anyone has already named is matched by neither
-- condition and keeps its name.

UPDATE newsletters
SET name = CONCAT(TRIM(COALESCE((SELECT value FROM settings WHERE `key` = 'title'), '')), ' Newsletter'),
    updated_at = DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s')
WHERE name = 'Default Newsletter'
  -- An empty or missing title would leave the name as " Newsletter", which
  -- is worse than the fixture name it replaces.
  AND TRIM(COALESCE((SELECT value FROM settings WHERE `key` = 'title'), '')) <> '';

-- ============================================================================
-- email_open_tracking  (was 0024_email_open_tracking.sql)
-- ============================================================================

-- Per-recipient newsletter delivery records.
--
-- `email_recipients` has been in the schema since the first migration but
-- nothing ever wrote to it, so the open rate and delivered counts the
-- Analytics → Newsletters tab reads out of it were always zero. Sending now
-- writes a row per recipient, and these columns are what the open pixel and
-- the Mailgun webhook match that row on.
--
-- `member_uuid` is stored rather than joined for, as Ghost stores it: the
-- pixel is identified by uuid, and the record should survive the member being
-- deleted. `mailgun_message_id` is Ghost's name for the provider's id for the
-- message; Ghost keeps it on `email_batches` because it sends in batches of a
-- thousand, while this port sends one request per recipient, so the id
-- belongs to the recipient row here.
ALTER TABLE email_recipients ADD COLUMN `member_uuid` VARCHAR(36);
ALTER TABLE email_recipients ADD COLUMN `mailgun_message_id` VARCHAR(191);

CREATE INDEX email_recipients_uuid_idx ON email_recipients (`email_id`, `member_uuid`);
CREATE INDEX email_recipients_provider_idx ON email_recipients (`mailgun_message_id`);

-- ============================================================================
-- email_batching  (was 0025_email_batching.sql)
-- ============================================================================

-- Batched newsletter sending, and the records that make a send inspectable.
--
-- `email_batches` and `email_recipient_failures` have been in the schema
-- since the first migration with nothing reading or writing them, because
-- sending was one synchronous Mailgun request per recipient. These columns
-- are the ones Ghost's own batch sending keeps, so a send can be reported on
-- and the recipients it missed can be retried.
--
-- Not added: `emails.csd_email_count`. It counts messages sent through a
-- custom sending domain while that domain is being warmed up, which belongs
-- to a domain-warming service this port does not have.

-- A send progresses pending → submitting → submitted/failed, and the counts
-- say how many recipients were considered at each step: `candidate_count`
-- before access and suppression rules, `preflight_email_count` after them,
-- `preparation_excluded_count` the difference.
ALTER TABLE emails ADD COLUMN `uuid` VARCHAR(36);
ALTER TABLE emails ADD COLUMN `source_type` VARCHAR(50);
ALTER TABLE emails ADD COLUMN `candidate_count` BIGINT UNSIGNED;
ALTER TABLE emails ADD COLUMN `preflight_email_count` BIGINT UNSIGNED;
ALTER TABLE emails ADD COLUMN `preparation_excluded_count` BIGINT UNSIGNED;
ALTER TABLE emails ADD COLUMN `prepared_at` VARCHAR(32);

-- One row per provider request. `member_segment` records which body variant
-- the batch carried, since a paywalled post goes out as more than one.
ALTER TABLE email_batches ADD COLUMN `member_segment` VARCHAR(2000);
ALTER TABLE email_batches ADD COLUMN `recipient_count` BIGINT UNSIGNED NOT NULL DEFAULT 0;
ALTER TABLE email_batches ADD COLUMN `submitted_count` BIGINT UNSIGNED NOT NULL DEFAULT 0;
ALTER TABLE email_batches ADD COLUMN `error_status_code` BIGINT;
ALTER TABLE email_batches ADD COLUMN `error_message` VARCHAR(2000);

-- Why a particular recipient did not get the email. `severity` is Mailgun's
-- `permanent`/`temporary`: a temporary failure is worth retrying, a
-- permanent one is not.
ALTER TABLE email_recipient_failures ADD COLUMN `batch_id` VARCHAR(24);
ALTER TABLE email_recipient_failures ADD COLUMN `code` BIGINT;
ALTER TABLE email_recipient_failures ADD COLUMN `enhanced_code` VARCHAR(50);
ALTER TABLE email_recipient_failures ADD COLUMN `severity` VARCHAR(50);
ALTER TABLE email_recipient_failures ADD COLUMN `event_id` VARCHAR(191);

CREATE INDEX email_batches_email_idx ON email_batches (`email_id`);
CREATE INDEX email_recipient_failures_email_idx ON email_recipient_failures (`email_id`);
CREATE UNIQUE INDEX email_recipient_failures_event_idx ON email_recipient_failures (`event_id`);
CREATE INDEX email_recipients_batch_idx ON email_recipients (`batch_id`);

-- ============================================================================
-- ses_mail  (was 0035_ses_mail.sql)
-- ============================================================================

-- SES SMTP configuration and explicit newsletter provider selection.
INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), g, k, v, 'string', UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM (
    SELECT 'email' AS g, 'ses_region' AS k, '' AS v UNION ALL
    SELECT 'email', 'ses_smtp_user', '' UNION ALL
    SELECT 'email', 'ses_smtp_pass', '' UNION ALL
    SELECT 'email', 'ses_max_send_rate', '1' UNION ALL
    SELECT 'bulk_email', 'newsletter_transport', 'auto'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.`key` = defaults.k);

-- ============================================================================
-- email_volume  (was 0036_email_volume.sql)
-- ============================================================================

-- Actual provider submissions, shared by transactional and newsletter mail.
CREATE TABLE mail_send_events (
    id VARCHAR(64) PRIMARY KEY,
    period_start VARCHAR(40) NOT NULL,
    kind VARCHAR(32) NOT NULL,
    provider VARCHAR(32) NOT NULL,
    recipient_count BIGINT NOT NULL,
    status VARCHAR(32) NOT NULL,
    created_at VARCHAR(40) NOT NULL
);
CREATE INDEX mail_send_events_created ON mail_send_events(created_at);
CREATE INDEX mail_send_events_period ON mail_send_events(period_start, status);
CREATE TABLE mail_send_periods (
    period_start VARCHAR(40) PRIMARY KEY,
    sent BIGINT NOT NULL DEFAULT 0,
    reserved BIGINT NOT NULL DEFAULT 0
);
-- Preserve known newsletter submissions; historical transactional mail was not logged.
INSERT INTO mail_send_events (id,period_start,kind,provider,recipient_count,status,created_at)
SELECT CONCAT('legacy-', id), '', 'newsletter', 'legacy', delivered_count, 'sent', DATE_FORMAT(created_at, '%Y-%m-%dT%H:%i:%sZ')
FROM emails WHERE delivered_count > 0 AND created_at IS NOT NULL;

-- ============================================================================
-- ses_endpoint  (was 0037_ses_endpoint.sql)
-- ============================================================================

-- Mail Manager SMTP endpoint; blank keeps regional SES SMTP behavior.
INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'email', 'ses_smtp_endpoint', '', 'string', UTC_TIMESTAMP(), UTC_TIMESTAMP()
WHERE NOT EXISTS (SELECT 1 FROM settings WHERE `key` = 'ses_smtp_endpoint');

-- legacy: 0005 members 17552
-- Members: offer redemptions, metafields, post feedback, and the member event
-- tables with their attribution.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- offer_redemptions  (was 0012_offer_redemptions.sql)
-- ============================================================================

-- Which offer a member signed up through.
--
-- Ghost keeps redemptions in their own table so one member can redeem several
-- offers over time. A member here can only arrive through the one offer that
-- was on their first paid checkout, which is what the Offers screen counts, so
-- the link lives on the member row.
ALTER TABLE members ADD COLUMN `offer_id` VARCHAR(191);
ALTER TABLE members ADD CONSTRAINT members_offer_id_fk FOREIGN KEY (`offer_id`) REFERENCES offers(`id`) ON DELETE SET NULL;

CREATE INDEX members_offer_id_index ON members (`offer_id`);

-- ============================================================================
-- member_metafields  (was 0013_member_metafields.sql)
-- ============================================================================

-- Member metafields: the custom fields a publisher defines on their members.
--
-- Ghost 6.72's schema, kept whole (core/server/data/schema/schema.js). The
-- feature was called "custom fields" until 6.63 renamed the tables; these are
-- the post-rename names.

-- The definitions. One row per field a site has declared.
CREATE TABLE IF NOT EXISTS members_metafields (
    `id` VARCHAR(24) PRIMARY KEY NOT NULL,
    -- The stable handle. Values reference this rather than the id, so a field
    -- can be renamed without rewriting every value.
    `key` VARCHAR(191) NOT NULL UNIQUE,
    `name` VARCHAR(191) NOT NULL UNIQUE,
    -- short_text | long_text | address
    `type` VARCHAR(50) NOT NULL,
    -- active | archived
    `status` VARCHAR(50) NOT NULL DEFAULT 'active',
    -- none | read | write — what the member themselves may do with it
    `member_access` VARCHAR(50) NOT NULL DEFAULT 'none',
    -- The publisher's order. Only the relative order carries meaning: creates
    -- append past the highest rank and deletes leave gaps, so reads tie-break
    -- on created_at.
    `sort_order` BIGINT NOT NULL DEFAULT 0,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- One row per leaf: a scalar field stores its value under the empty path, a
-- record stores one row per part the member filled in.
CREATE TABLE IF NOT EXISTS members_metafield_values (
    `id` VARCHAR(24) PRIMARY KEY NOT NULL,
    -- The field's key, not its id: a value is addressed by key everywhere it
    -- matters, so the row carries it directly and reads skip a join.
    `metafield_key` VARCHAR(191) NOT NULL ,
    `member_id` VARCHAR(191) NOT NULL ,
    -- Which part of the value this row carries; '' for a scalar.
    `path` VARCHAR(191) NOT NULL DEFAULT '',
    -- A part a member has not filled in has no row at all.
    `value_text` VARCHAR(4000) ,
    -- Who wrote what is here now. Shaped like `actions`: a type and an id, and
    -- no foreign key, because provenance has to outlive its cause.
    `written_by_type` VARCHAR(50) NOT NULL,
    `written_by_id` VARCHAR(24) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE UNIQUE INDEX members_metafield_values_leaf_unique ON members_metafield_values (`member_id`, `metafield_key`, `path`);
-- What a segment filter looks up: every member holding a value for a given
-- part of a given field.
CREATE INDEX members_metafield_values_key_path_index ON members_metafield_values (`metafield_key`, `path`);

-- Where an external source's data lands. Several ports may route into one
-- field, so the key is indexed rather than unique.
CREATE TABLE IF NOT EXISTS members_metafield_bindings (
    `id` VARCHAR(24) PRIMARY KEY NOT NULL,
    `port` VARCHAR(191) NOT NULL UNIQUE,
    `metafield_key` VARCHAR(191) NOT NULL ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE INDEX members_metafield_bindings_key_index ON members_metafield_bindings (`metafield_key`);

-- A member's activity feed entry for a change to their fields.
CREATE TABLE IF NOT EXISTS members_metafield_change_events (
    `id` VARCHAR(24) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `written_by_type` VARCHAR(50) NOT NULL,
    `written_by_id` VARCHAR(24) ,
    -- Where the change was made (admin, portal, import…). Separate from who
    -- made it: a member can supply values somewhere other than their account.
    `source` VARCHAR(50) NOT NULL,
    -- The fields changed, as JSON carrying each field's namespace, key and the
    -- name it had at the time — copied rather than joined, so an entry still
    -- reads after a field is renamed or deleted.
    `metafields` VARCHAR(4000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE INDEX members_metafield_change_events_member_id_index ON members_metafield_change_events (`member_id`);

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE members_metafield_values ADD CONSTRAINT members_metafield_values_metafield_key_fk FOREIGN KEY (`metafield_key`) REFERENCES members_metafields(`key`) ON DELETE CASCADE;
ALTER TABLE members_metafield_values ADD CONSTRAINT members_metafield_values_member_id_fk2 FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_metafield_bindings ADD CONSTRAINT members_metafield_bindings_metafield_key_fk FOREIGN KEY (`metafield_key`) REFERENCES members_metafields(`key`) ON DELETE CASCADE;
ALTER TABLE members_metafield_change_events ADD CONSTRAINT members_metafield_change_events_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;

-- ============================================================================
-- members_feedback  (was 0015_members_feedback.sql)
-- ============================================================================

-- Audience feedback. The "More like this / Less like this" buttons a
-- newsletter carries when its `feedback_enabled` switch is on link to
-- `#/feedback/{post}/{score}`, and Portal posts the click to
-- `/members/api/feedback`. Without somewhere to put it the link opened a modal
-- that could only fail, so the toggle in Settings → Membership promised
-- something the site could not keep.
--
-- Ghost's `members_feedback`, same columns. One row per member per post: a
-- reader changing their mind replaces their score rather than adding a second
-- one, which is what the unique index enforces.
CREATE TABLE IF NOT EXISTS members_feedback (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `score` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `member_id` VARCHAR(191) NOT NULL ,
    `post_id` VARCHAR(191) NOT NULL ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE UNIQUE INDEX members_feedback_member_post_idx ON members_feedback (`member_id`, `post_id`);

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE members_feedback ADD CONSTRAINT members_feedback_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_feedback ADD CONSTRAINT members_feedback_post_id_fk2 FOREIGN KEY (`post_id`) REFERENCES posts(`id`) ON DELETE CASCADE;

-- ============================================================================
-- member_events_and_attribution  (was 0026_member_events_and_attribution.sql)
-- ============================================================================

-- Member event history, signup attribution, and a location for a page view.
--
-- Of Ghost's eleven member event tables this schema had one,
-- `members_created_events`, and that one recorded only a bare `source`. So
-- the member detail page had no activity feed to show, the `/members/events`
-- feed had almost nothing to merge, and "which post brought this member in"
-- could not be answered at all.
--
-- The columns are Ghost's, so the same questions can be asked of the same
-- names. `attribution_*` is the resource a signup is credited to — a post, a
-- tag, the homepage — while `referrer_*` and `utm_*` are where the visitor
-- came from before that.

ALTER TABLE members_created_events ADD COLUMN `attribution_id` VARCHAR(24);
ALTER TABLE members_created_events ADD COLUMN `attribution_type` VARCHAR(50);
ALTER TABLE members_created_events ADD COLUMN `attribution_url` VARCHAR(2000);
ALTER TABLE members_created_events ADD COLUMN `referrer_source` VARCHAR(191);
ALTER TABLE members_created_events ADD COLUMN `referrer_medium` VARCHAR(191);
ALTER TABLE members_created_events ADD COLUMN `referrer_url` VARCHAR(2000);
ALTER TABLE members_created_events ADD COLUMN `utm_source` VARCHAR(191);
ALTER TABLE members_created_events ADD COLUMN `utm_medium` VARCHAR(191);
ALTER TABLE members_created_events ADD COLUMN `utm_campaign` VARCHAR(191);
ALTER TABLE members_created_events ADD COLUMN `utm_term` VARCHAR(191);
ALTER TABLE members_created_events ADD COLUMN `utm_content` VARCHAR(191);
CREATE INDEX members_created_events_attribution_idx ON members_created_events (`attribution_type`, `attribution_id`);

CREATE TABLE IF NOT EXISTS members_login_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_login_events_member_idx ON members_login_events (`member_id`, `created_at`);

-- Free → paid and back. `from_status` is null for the first one, which is the
-- signup itself.
CREATE TABLE IF NOT EXISTS members_status_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `from_status` VARCHAR(50) ,
    `to_status` VARCHAR(50) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_status_events_member_idx ON members_status_events (`member_id`, `created_at`);

CREATE TABLE IF NOT EXISTS members_email_change_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `from_email` VARCHAR(191) ,
    `to_email` VARCHAR(191) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_email_change_events_member_idx ON members_email_change_events (`member_id`, `created_at`);

-- Subscribing and unsubscribing from one newsletter. `subscribed` is which
-- way it went, so an unsubscribe is an event rather than an absence.
CREATE TABLE IF NOT EXISTS members_subscribe_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `newsletter_id` VARCHAR(24) ,
    `subscribed` SMALLINT NOT NULL DEFAULT 1,
    `source` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_subscribe_events_member_idx ON members_subscribe_events (`member_id`, `created_at`);

-- A paid subscription starting, carrying the same attribution as a signup:
-- the question "which post sold this subscription" is the same shape as
-- "which post brought this member in".
CREATE TABLE IF NOT EXISTS members_subscription_created_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `subscription_id` VARCHAR(24) ,
    `attribution_id` VARCHAR(24) ,
    `attribution_type` VARCHAR(50) ,
    `attribution_url` VARCHAR(2000) ,
    `referrer_source` VARCHAR(191) ,
    `referrer_medium` VARCHAR(191) ,
    `referrer_url` VARCHAR(2000) ,
    `utm_source` VARCHAR(191) ,
    `utm_medium` VARCHAR(191) ,
    `utm_campaign` VARCHAR(191) ,
    `utm_term` VARCHAR(191) ,
    `utm_content` VARCHAR(191) ,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_subscription_created_events_member_idx ON members_subscription_created_events (`member_id`, `created_at`);
CREATE INDEX members_subscription_created_events_attribution_idx ON members_subscription_created_events (`attribution_type`, `attribution_id`);

-- A paid subscription changing: started, updated, canceled, expired.
-- `mrr_delta` is what the change did to monthly recurring revenue, which is
-- what makes an MRR series addable rather than recomputable.
CREATE TABLE IF NOT EXISTS members_paid_subscription_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `type` VARCHAR(50) NOT NULL,
    `subscription_id` VARCHAR(24) ,
    `from_plan` VARCHAR(191) ,
    `to_plan` VARCHAR(191) ,
    `from_status` VARCHAR(50) ,
    `to_status` VARCHAR(50) ,
    `currency` VARCHAR(3) ,
    `source` VARCHAR(50) ,
    `mrr_delta` BIGINT NOT NULL DEFAULT 0,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_paid_subscription_events_member_idx ON members_paid_subscription_events (`member_id`, `created_at`);
CREATE INDEX members_paid_subscription_events_created_idx ON members_paid_subscription_events (`created_at`);

CREATE TABLE IF NOT EXISTS members_payment_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `amount` BIGINT NOT NULL DEFAULT 0,
    `currency` VARCHAR(3) ,
    `source` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_payment_events_member_idx ON members_payment_events (`member_id`, `created_at`);

-- A tier being added to or removed from a member.
CREATE TABLE IF NOT EXISTS members_product_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `product_id` VARCHAR(24) ,
    `action` VARCHAR(50) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_product_events_member_idx ON members_product_events (`member_id`, `created_at`);

CREATE TABLE IF NOT EXISTS members_cancel_events (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `member_id` VARCHAR(191) NOT NULL ,
    `subscription_id` VARCHAR(24) ,
    `from_plan` VARCHAR(191) ,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX members_cancel_events_member_idx ON members_cancel_events (`member_id`, `created_at`);

-- Where a page view came from, beyond the referring host already stored:
-- the source and medium it resolves to, the campaign tags on the URL, and
-- the country, which the analytics page has no dimension for without it.
ALTER TABLE page_views ADD COLUMN `referrer_source` VARCHAR(191);
ALTER TABLE page_views ADD COLUMN `referrer_medium` VARCHAR(191);
ALTER TABLE page_views ADD COLUMN `utm_source` VARCHAR(191);
ALTER TABLE page_views ADD COLUMN `utm_medium` VARCHAR(191);
ALTER TABLE page_views ADD COLUMN `utm_campaign` VARCHAR(191);
ALTER TABLE page_views ADD COLUMN `country` VARCHAR(2);
CREATE INDEX page_views_country_idx ON page_views (`country`);
CREATE INDEX page_views_path_idx ON page_views (`path`(191), `created_at`);

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE members_login_events ADD CONSTRAINT members_login_events_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_status_events ADD CONSTRAINT members_status_events_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_email_change_events ADD CONSTRAINT members_email_change_events_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_subscribe_events ADD CONSTRAINT members_subscribe_events_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_subscription_created_events ADD CONSTRAINT members_subscription_created_events_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_paid_subscription_events ADD CONSTRAINT members_paid_subscription_events_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_payment_events ADD CONSTRAINT members_payment_events_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_product_events ADD CONSTRAINT members_product_events_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;
ALTER TABLE members_cancel_events ADD CONSTRAINT members_cancel_events_member_id_fk FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE CASCADE;

-- legacy: 0006 payments 6413
-- Payments: donation and Stripe checkout settings, the paid-members switch, and
-- machine payments.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- donation_price_settings  (was 0014_donation_price_settings.sql)
-- ============================================================================

-- The Stripe price a tip lands on. Ghost caches its donation price in the
-- `stripe_prices` table; this port has no such table, so the ids live in
-- settings where SettingsCache can read them without a query.
--
-- `SettingsCache::set` is an UPDATE, not an upsert — an unknown key is a
-- hard error — so every key the checkout writes must exist up front.
INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), g, k, v, 'string', UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM (
    SELECT 'members' AS g, 'donations_product_id' AS k, '' AS v UNION ALL
    SELECT 'members',       'donations_price_id',         ''
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.`key` = defaults.k);

-- ============================================================================
-- paid_members_enabled_setting  (was 0016_paid_members_enabled_setting.sql)
-- ============================================================================

-- `paid_members_enabled` had no row to update.
--
-- Connecting Stripe writes this flag, and `SettingsCache::set` is an UPDATE
-- that errors on an unknown key — so the write silently never landed and the
-- flag stayed false on every install. Portal reads it to decide whether paid
-- membership exists at all, which made `#/portal/signup/monthly`,
-- `#/portal/signup/<tier>/<cadence>`, `#/portal/account/plans`,
-- `#/portal/gift` and `#/portal/support` all refuse to open even with Stripe
-- connected and tiers priced.
--
-- Seeded from the connection that is already there, rather than false: a site
-- that connected Stripe before this migration should not have to reconnect.
INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'members', 'paid_members_enabled',
       CASE WHEN EXISTS (
           SELECT 1 FROM settings
           WHERE `key` IN ('stripe_secret_key', 'stripe_connect_secret_key')
             AND value IS NOT NULL AND trim(value) <> ''
       ) THEN 'true' ELSE 'false' END,
       'boolean', UTC_TIMESTAMP(), UTC_TIMESTAMP()
WHERE NOT EXISTS (SELECT 1 FROM settings WHERE `key` = 'paid_members_enabled');

-- ============================================================================
-- stripe_checkout_setup_error  (was 0017_stripe_checkout_setup_error.sql)
-- ============================================================================

-- Checkout keeps an owner-facing setup diagnostic while Portal receives a
-- message it knows how to translate. SettingsCache only updates known keys.
INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'members', 'stripe_checkout_setup_error', '', 'string', UTC_TIMESTAMP(), UTC_TIMESTAMP()
WHERE NOT EXISTS (SELECT 1 FROM settings WHERE `key` = 'stripe_checkout_setup_error');

-- ============================================================================
-- machine_payments  (was 0021_machine_payments.sql)
-- ============================================================================

CREATE TABLE machine_payment_attempts (
    `credential_hash` VARCHAR(191) PRIMARY KEY,
    `post_id` VARCHAR(1000) NOT NULL,
    `resource` VARCHAR(1000) NOT NULL,
    `protocol` VARCHAR(191) NOT NULL,
    `method` VARCHAR(1000) NOT NULL,
    `amount` BIGINT NOT NULL,
    `currency` VARCHAR(1000) NOT NULL,
    `status` VARCHAR(191) NOT NULL DEFAULT 'pending',
    `reference` VARCHAR(191) ,
    `created_at` VARCHAR(191) NOT NULL,
    `updated_at` VARCHAR(32) NOT NULL,
    UNIQUE(protocol,reference)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX machine_payment_attempts_time ON machine_payment_attempts (`created_at`);
CREATE TABLE machine_payment_replay_store (
    `key` VARCHAR(191) PRIMARY KEY,
    `value` VARCHAR(4000) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_amount','100','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_currency','USD','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_secret','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_stripe_profile_id','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_deposit_address','{}','object',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_x402_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_x402_network','eip155:8453','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_x402_facilitator','https://facilitator.xpay.sh','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_tempo_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'machine_payments','machine_payments_tempo_testnet','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- ============================================================================
-- checkout_design  (was 0023_checkout_design.sql)
-- ============================================================================

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at)
VALUES (lower(hex(RANDOM_BYTES(12))),'stripe','stripe_checkout_config','{"design":{"customize":false}}','object',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0007 social 10965
-- Conversation and the social web: comments, mentions, signing keys and federation.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- comments  (was 0009_comments.sql)
-- ============================================================================

-- Comments: the indexes the thread queries lean on.
--
-- The `comments` / `comment_likes` / `comment_reports` tables were created in
-- 0001 as schema-only placeholders, with just the `(post_id, status)` index
-- Ghost has. Reading a thread also walks the table by `parent_id` (replies),
-- by `in_reply_to_id` (the direct-reply count) and by `member_id` (the
-- moderation screen's per-member view), and each of those is a full scan
-- without an index — on a busy post that is the whole comments table per
-- rendered page.
CREATE INDEX comments_parent_id_idx ON comments (`parent_id`, `status`);
CREATE INDEX comments_in_reply_to_id_idx ON comments (`in_reply_to_id`, `status`);
CREATE INDEX comments_member_id_idx ON comments (`member_id`, `status`);
CREATE INDEX comments_created_at_idx ON comments (`created_at`, `id`);

-- The unique indexes from 0001 cover `(comment_id, member_id)` lookups, but
-- not the `comment_id`-only counts that every listed comment needs.
CREATE INDEX comment_likes_comment_id_idx ON comment_likes (`comment_id`);
CREATE INDEX comment_reports_comment_id_idx ON comment_reports (`comment_id`);

-- ============================================================================
-- mentions_identity_and_dislikes  (was 0027_mentions_identity_and_dislikes.sql)
-- ============================================================================

-- Webmentions, signing keys, and the other half of a comment reaction.
--
-- Three unrelated gaps that happen to need schema:
--
-- * `mentions` — Ghost's webmention store. Another site links to a post, tells
--   this one about it, and the mention is kept with enough of the source page
--   to show who it was. The same table is where incoming recommendations come
--   from: a recommendation is a mention whose source is another Ghost site's
--   `/.well-known/recommendations.json`.
-- * `signing_keys` — the keypair behind `/ghost/api/admin/identities` and
--   `/.well-known/jwks.json`, so another service can verify a token this site
--   issued. Kept apart from `federation_keys`, which is the publication's
--   ActivityPub identity and should not be reused for a different purpose.
-- * `comment_likes.score` — a reaction is +1 or -1. The table has held only
--   likes, so a dislike had nowhere to go.

CREATE TABLE IF NOT EXISTS mentions (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `source` VARCHAR(2000) NOT NULL,
    `source_title` VARCHAR(2000) ,
    `source_site_title` VARCHAR(2000) ,
    `source_excerpt` VARCHAR(2000) ,
    `source_author` VARCHAR(2000) ,
    `source_featured_image` VARCHAR(2000) ,
    `source_favicon` VARCHAR(2000) ,
    `target` VARCHAR(2000) NOT NULL,
    `resource_id` VARCHAR(24) ,
    `resource_type` VARCHAR(50) ,
    `payload` MEDIUMTEXT ,
    -- A mention the source page no longer makes. Kept rather than removed so
    -- a flapping source does not come back as a new mention each time.
    `deleted` SMALLINT NOT NULL DEFAULT 0,
    -- Whether the source page was fetched and really does link here. An
    -- unverified mention is somebody claiming a link that is not there.
    `verified` SMALLINT NOT NULL DEFAULT 0,
    `revalidation_failure_count` BIGINT NOT NULL DEFAULT 0,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
-- One mention per source/target pair: a source that sends the same webmention
-- twice is updating the one it already sent.
CREATE UNIQUE INDEX mentions_source_target_idx ON mentions (`source`(191), `target`(191));
CREATE INDEX mentions_resource_idx ON mentions (`resource_type`, `resource_id`);
CREATE INDEX mentions_created_idx ON mentions (`created_at`);

-- Webmentions this site has sent, so a republish does not re-notify every
-- link in the post and a failed send can be retried.
CREATE TABLE IF NOT EXISTS mention_sends (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `source` VARCHAR(2000) NOT NULL,
    `target` VARCHAR(2000) NOT NULL,
    `endpoint` VARCHAR(2000) ,
    `status` VARCHAR(50) NOT NULL DEFAULT 'pending',
    `error` VARCHAR(2000) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE UNIQUE INDEX mention_sends_pair_idx ON mention_sends (`source`(191), `target`(191));

CREATE TABLE IF NOT EXISTS signing_keys (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `private_pem` VARCHAR(4000) NOT NULL,
    `public_pem` VARCHAR(4000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- +1 for a like, -1 for a dislike. Existing rows are likes, which is what
-- the default says.
ALTER TABLE comment_likes ADD COLUMN `score` BIGINT NOT NULL DEFAULT 1;

-- ============================================================================
-- native_federation  (was 0020_native_federation.sql)
-- ============================================================================

CREATE TABLE federation_keys (
    `id` VARCHAR(191) PRIMARY KEY,
    `private_pem` VARCHAR(4000) NOT NULL,
    `public_pem` VARCHAR(4000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE federation_followers (
    `actor` VARCHAR(191) PRIMARY KEY,
    `inbox` VARCHAR(1000) NOT NULL,
    `follow_id` VARCHAR(1000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE federation_following (
    `actor` VARCHAR(191) PRIMARY KEY,
    `inbox` VARCHAR(1000) NOT NULL,
    `follow_id` VARCHAR(1000) NOT NULL,
    `accepted` SMALLINT NOT NULL DEFAULT 0,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE federation_activities (
    `id` VARCHAR(191) PRIMARY KEY,
    `activity_type` VARCHAR(1000) NOT NULL,
    `object_id` VARCHAR(1000) ,
    `body` VARCHAR(4000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE federation_received (
    `id` VARCHAR(191) PRIMARY KEY,
    `actor` VARCHAR(1000) NOT NULL,
    `activity_type` VARCHAR(1000) NOT NULL,
    `body` VARCHAR(4000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE federation_objects (
    `id` VARCHAR(191) PRIMARY KEY,
    `actor` VARCHAR(1000) NOT NULL,
    `object_type` VARCHAR(1000) NOT NULL,
    `content` VARCHAR(4000) NOT NULL,
    `url` VARCHAR(1000) NOT NULL,
    `in_reply_to` VARCHAR(191) ,
    `published_at` VARCHAR(191) NOT NULL,
    `updated_at` VARCHAR(32) NOT NULL,
    `local` SMALLINT NOT NULL DEFAULT 0,
    `deleted` SMALLINT NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX federation_reader ON federation_objects (`published_at`);
CREATE TABLE federation_deliveries (
    `id` VARCHAR(191) PRIMARY KEY,
    `activity_id` VARCHAR(191) NOT NULL ,
    `inbox` VARCHAR(191) NOT NULL,
    `attempts` BIGINT NOT NULL DEFAULT 0,
    `next_attempt_at` VARCHAR(32) NOT NULL,
    `delivered_at` VARCHAR(32) ,
    `last_error` VARCHAR(1000) ,
    UNIQUE(activity_id,inbox)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT IGNORE INTO settings (id,`key`,value,type,`group`,created_at,updated_at)
VALUES ('native-social-enabled','social_web_enabled','false','boolean','social_web',UTC_TIMESTAMP(),UTC_TIMESTAMP());
ALTER TABLE federation_activities ADD COLUMN `undone` SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE federation_received ADD COLUMN `read_at` VARCHAR(32);
CREATE TABLE federation_blocks (
    `actor` VARCHAR(191) PRIMARY KEY,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
ALTER TABLE federation_received ADD COLUMN `undone` SMALLINT NOT NULL DEFAULT 0;

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE federation_deliveries ADD CONSTRAINT federation_deliveries_activity_id_fk FOREIGN KEY (`activity_id`) REFERENCES federation_activities(`id`);

-- ============================================================================
-- federation_profiles  (was 0029_federation_profiles.sql)
-- ============================================================================

-- Remote actor profiles, cached.
--
-- Everything the social web screens show about somebody — their handle, their
-- display name, their avatar — lives on their own server, behind a fetch. The
-- admin cannot make that fetch while rendering a list of fifty accounts, so
-- what it has been showing instead is the raw actor URL. This is where a
-- profile is kept once it has been fetched, so a handle can be rendered from
-- the database at list speed.
--
-- `fetched_at` is what makes a row refreshable rather than permanent: a
-- display name and an avatar change, and a cache with no age cannot tell a
-- current profile from a three-year-old one.
CREATE TABLE federation_actors (
 `actor` VARCHAR(191) PRIMARY KEY,
 `handle` VARCHAR(1000) NOT NULL,
 `name` VARCHAR(1000) ,
 `avatar` VARCHAR(1000) ,
 `summary` VARCHAR(4000) ,
 `url` VARCHAR(1000) ,
 `followers` BIGINT ,
 `following` BIGINT ,
 `posts` BIGINT ,
 `fetched_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Likes and reposts arriving for a local note.
--
-- The inbox already authenticates and stores these as raw activities, but a
-- note's like count cannot be a JSON scan over every activity ever received.
-- One row per (actor, object, kind), so a double Like from a retrying server
-- counts once and an Undo can delete exactly one thing.
CREATE TABLE federation_interactions (
 `id` VARCHAR(191) PRIMARY KEY,
 `actor` VARCHAR(191) NOT NULL,
 `object` VARCHAR(191) NOT NULL,
 `kind` VARCHAR(191) NOT NULL,
 `activity` VARCHAR(4000) NOT NULL,
 `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE UNIQUE INDEX federation_interactions_unique ON federation_interactions (`actor`, `object`, `kind`);
CREATE INDEX federation_interactions_object ON federation_interactions (`object`, `kind`);

-- Replies are looked up by what they answer, which is the one query a thread
-- view makes.
CREATE INDEX federation_objects_replies ON federation_objects (`in_reply_to`);

-- legacy: 0008 automations 12117
-- Automations: the workflow tables, their email designs, and open and click tracking.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- automations  (was 0010_automations.sql)
-- ============================================================================

-- Automations: a chain of wait/send-email steps a member walks after signup.
--
-- Column names, types and nullability follow Ghost 6.72's
-- `core/server/data/schema/schema.js` so a Ghost export lands here unchanged.
-- Two shapes in that schema are worth knowing before reading the rest:
--
-- * **Actions are versioned.** `automation_actions` is the stable identity of
--   a node; `automation_action_revisions` holds its contents at a point in
--   time. Editing an automation writes a new revision rather than updating
--   the old one, and a run in flight keeps pointing at the revision it
--   started with — so changing an email tomorrow does not rewrite what was
--   sent today. Deleting a node is a soft delete for the same reason.
--
-- * **The chain is stored as a graph.** `automation_action_edges` holds
--   source→target pairs rather than a sort order. Ghost only accepts a single
--   linear path today, but the storage is already shaped for branches, and
--   matching it means a future Ghost automation imports without a rewrite.

CREATE TABLE IF NOT EXISTS automations (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `status` VARCHAR(50) NOT NULL DEFAULT 'inactive',
    `name` VARCHAR(191) NOT NULL,
    `description` VARCHAR(2000) NOT NULL DEFAULT '',
    -- Ghost's built-in welcome emails claim reserved slugs; a user-made
    -- automation has none, hence nullable rather than derived from the name.
    `slug` VARCHAR(191) UNIQUE,
    `trigger_tier_scope` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX automations_status_idx ON automations (`status`);

-- Which paid tiers start a `selected_paid` automation.
CREATE TABLE IF NOT EXISTS automation_trigger_tiers (
    `automation_id` VARCHAR(191) NOT NULL ,
    `product_id` VARCHAR(191) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE UNIQUE INDEX automation_trigger_tiers_unique ON automation_trigger_tiers (`automation_id`, `product_id`);

CREATE TABLE IF NOT EXISTS automation_actions (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32) NOT NULL,
    -- Soft delete: a finished run still references the revisions of a node
    -- the author has since removed from the chain.
    `deleted_at` VARCHAR(32) ,
    `automation_id` VARCHAR(191) NOT NULL ,
    `type` VARCHAR(50) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX automation_actions_automation_idx ON automation_actions (`automation_id`, `deleted_at`);

CREATE TABLE IF NOT EXISTS automation_action_revisions (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    `action_id` VARCHAR(191) NOT NULL ,
    `wait_hours` BIGINT UNSIGNED,
    `email_subject` VARCHAR(300) ,
    `email_lexical` MEDIUMTEXT ,
    -- Ghost points this at its `email_design_settings` table. This port keeps
    -- email design on `newsletters`, so the column is carried for import
    -- fidelity and left null; the sender resolves design from the newsletter.
    `email_design_setting_id` VARCHAR(24) ,
    `email_sent_count` BIGINT UNSIGNED,
    `email_opened_count` BIGINT UNSIGNED,
    `email_clicked_count` BIGINT UNSIGNED
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
-- Ghost's uniqueness constraint. It is also what makes "the latest revision"
-- well defined: two revisions of one action cannot share a timestamp.
CREATE UNIQUE INDEX automation_action_revisions_unique ON automation_action_revisions (`created_at`, `action_id`);
CREATE INDEX automation_action_revisions_action_idx ON automation_action_revisions (`action_id`, `created_at`);

CREATE TABLE IF NOT EXISTS automation_action_edges (
    `source_action_id` VARCHAR(191) NOT NULL ,
    `target_action_id` VARCHAR(191) NOT NULL ,
    PRIMARY KEY (source_action_id, target_action_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX automation_action_edges_target_idx ON automation_action_edges (`target_action_id`);

-- One member's journey through one automation.
CREATE TABLE IF NOT EXISTS automation_runs (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32) NOT NULL,
    `automation_id` VARCHAR(191) NOT NULL ,
    -- Null once the member is deleted; the run stays as history.
    `member_id` VARCHAR(191) ,
    -- The address at entry. Historical record only — a send always re-reads
    -- the member's current address.
    `member_email` VARCHAR(191) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX automation_runs_automation_idx ON automation_runs (`automation_id`, `created_at`);
CREATE INDEX automation_runs_member_idx ON automation_runs (`member_id`);
CREATE INDEX automation_runs_updated_idx ON automation_runs (`updated_at`);

CREATE TABLE IF NOT EXISTS automation_run_steps (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32) NOT NULL,
    `automation_run_id` VARCHAR(191) NOT NULL ,
    `automation_action_revision_id` VARCHAR(191) NOT NULL ,
    `ready_at` VARCHAR(32) NOT NULL,
    `step_attempts` BIGINT UNSIGNED NOT NULL DEFAULT 0,
    `started_at` VARCHAR(32) ,
    `finished_at` VARCHAR(32) ,
    -- pending | finished | failed | automation disabled
    --         | member changed status | member unsubscribed
    `status` VARCHAR(50) NOT NULL DEFAULT 'pending',
    -- Claimed by one worker for the duration of an attempt. A lock older than
    -- the timeout is treated as abandoned.
    `locked_by` VARCHAR(191) ,
    `locked_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX automation_run_steps_ready_idx ON automation_run_steps (`status`, `ready_at`, `created_at`, `id`);
CREATE INDEX automation_run_steps_run_idx ON automation_run_steps (`automation_run_id`, `created_at`);
CREATE INDEX automation_run_steps_updated_idx ON automation_run_steps (`updated_at`);

-- One row per automation email actually sent, which is where the per-action
-- sent/opened/clicked counts come from.
CREATE TABLE IF NOT EXISTS automated_email_recipients (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `automated_email_id` VARCHAR(24) ,
    `automation_action_revision_id` VARCHAR(191) ,
    `automation_run_step_id` VARCHAR(191) ,
    `member_id` VARCHAR(24) NOT NULL,
    `member_uuid` VARCHAR(36) NOT NULL,
    `member_email` VARCHAR(191) NOT NULL,
    `member_name` VARCHAR(191) ,
    `mailgun_message_id` VARCHAR(1000) ,
    `delivered_at` VARCHAR(32) ,
    `opened_at` VARCHAR(32) ,
    `clicked_at` VARCHAR(32) ,
    `track_opens` SMALLINT NOT NULL DEFAULT 0,
    `track_clicks` SMALLINT NOT NULL DEFAULT 0,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX automated_email_recipients_member_idx ON automated_email_recipients (`member_id`);
CREATE INDEX automated_email_recipients_revision_idx ON automated_email_recipients (`automation_action_revision_id`);

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE automation_trigger_tiers ADD CONSTRAINT automation_trigger_tiers_automation_id_fk FOREIGN KEY (`automation_id`) REFERENCES automations(`id`) ON DELETE CASCADE;
ALTER TABLE automation_trigger_tiers ADD CONSTRAINT automation_trigger_tiers_product_id_fk2 FOREIGN KEY (`product_id`) REFERENCES products(`id`);
ALTER TABLE automation_actions ADD CONSTRAINT automation_actions_automation_id_fk FOREIGN KEY (`automation_id`) REFERENCES automations(`id`);
ALTER TABLE automation_action_revisions ADD CONSTRAINT automation_action_revisions_action_id_fk FOREIGN KEY (`action_id`) REFERENCES automation_actions(`id`);
ALTER TABLE automation_action_edges ADD CONSTRAINT automation_action_edges_source_action_id_fk FOREIGN KEY (`source_action_id`) REFERENCES automation_actions(`id`);
ALTER TABLE automation_action_edges ADD CONSTRAINT automation_action_edges_target_action_id_fk2 FOREIGN KEY (`target_action_id`) REFERENCES automation_actions(`id`);
ALTER TABLE automation_runs ADD CONSTRAINT automation_runs_automation_id_fk FOREIGN KEY (`automation_id`) REFERENCES automations(`id`);
ALTER TABLE automation_runs ADD CONSTRAINT automation_runs_member_id_fk2 FOREIGN KEY (`member_id`) REFERENCES members(`id`) ON DELETE SET NULL;
ALTER TABLE automation_run_steps ADD CONSTRAINT automation_run_steps_automation_run_id_fk FOREIGN KEY (`automation_run_id`) REFERENCES automation_runs(`id`);
ALTER TABLE automation_run_steps ADD CONSTRAINT automation_run_steps_automation_action_revision_id_fk2 FOREIGN KEY (`automation_action_revision_id`) REFERENCES automation_action_revisions(`id`);
ALTER TABLE automated_email_recipients ADD CONSTRAINT automated_email_recipients_automation_action_revision_id_fk FOREIGN KEY (`automation_action_revision_id`) REFERENCES automation_action_revisions(`id`);
ALTER TABLE automated_email_recipients ADD CONSTRAINT automated_email_recipients_automation_run_step_id_fk2 FOREIGN KEY (`automation_run_step_id`) REFERENCES automation_run_steps(`id`);

-- ============================================================================
-- automation_email_designs  (was 0022_automation_email_designs.sql)
-- ============================================================================

CREATE TABLE email_design_settings (
    `id` VARCHAR(191) PRIMARY KEY,
    `settings` VARCHAR(4000) NOT NULL,
    `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ============================================================================
-- parity_workflows  (was the automation tracking part of 0028_parity_workflows.sql)
-- ============================================================================

CREATE TABLE automation_tracking (
 `token` VARCHAR(191) PRIMARY KEY,
 `revision_id` VARCHAR(191) NOT NULL ,
 `member_uuid` VARCHAR(191) NOT NULL,
 `send_id` VARCHAR(191) NOT NULL DEFAULT '',
 `opened_at` VARCHAR(32) ,
 `clicked_at` VARCHAR(32) ,
 UNIQUE(revision_id,member_uuid,send_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE automation_links (
 `id` VARCHAR(191) PRIMARY KEY,
 `revision_id` VARCHAR(191) NOT NULL ,
 `url` VARCHAR(191) NOT NULL,
 UNIQUE(revision_id,url)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE automation_link_clicks (
 `link_id` VARCHAR(191) NOT NULL ,
 `token` VARCHAR(191) NOT NULL ,
 `created_at` VARCHAR(32) NOT NULL,
 PRIMARY KEY(link_id,token)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE automation_tracking ADD CONSTRAINT automation_tracking_revision_id_fk FOREIGN KEY (`revision_id`) REFERENCES automation_action_revisions(`id`);
ALTER TABLE automation_links ADD CONSTRAINT automation_links_revision_id_fk FOREIGN KEY (`revision_id`) REFERENCES automation_action_revisions(`id`);
ALTER TABLE automation_link_clicks ADD CONSTRAINT automation_link_clicks_link_id_fk FOREIGN KEY (`link_id`) REFERENCES automation_links(`id`);
ALTER TABLE automation_link_clicks ADD CONSTRAINT automation_link_clicks_token_fk2 FOREIGN KEY (`token`) REFERENCES automation_tracking(`token`);

-- legacy: 0009 apps 3611
-- Apps and background work: app installations and their manifest history,
-- email analytics jobs, gift reminders, email verification, and the last two
-- page-view UTM columns.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- parity_workflows  (was the apps and jobs part of 0028_parity_workflows.sql)
-- ============================================================================

CREATE TABLE gift_reminders (
 `token` VARCHAR(191) PRIMARY KEY,
 `due_at` VARCHAR(32) NOT NULL,
 `sent_at` VARCHAR(32) ,
 `claimed_at` VARCHAR(32) ,
 `attempts` BIGINT NOT NULL DEFAULT 0,
 `last_error` VARCHAR(1000)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE email_verifications (
 `token_hash` VARCHAR(191) PRIMARY KEY,
 `resource_type` VARCHAR(1000) NOT NULL,
 `resource_id` VARCHAR(1000) NOT NULL,
 `field` VARCHAR(1000) NOT NULL,
 `value` VARCHAR(4000) NOT NULL,
 `expires_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE app_installations (
 `id` VARCHAR(191) PRIMARY KEY,
 `manifest` VARCHAR(4000) NOT NULL,
 `status` VARCHAR(191) NOT NULL DEFAULT 'active',
 `created_at` VARCHAR(32) NOT NULL,
 `updated_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE analytics_jobs (
 `id` VARCHAR(191) PRIMARY KEY,
 `email_id` VARCHAR(191) NOT NULL ,
 `begin_at` VARCHAR(32) NOT NULL,
 `end_at` VARCHAR(32) NOT NULL,
 `status` VARCHAR(191) NOT NULL DEFAULT 'pending',
 `cursor` VARCHAR(1000) ,
 `error` VARCHAR(1000) ,
 `updated_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
ALTER TABLE page_views ADD COLUMN `utm_term` VARCHAR(1000);
ALTER TABLE page_views ADD COLUMN `utm_content` VARCHAR(1000);
ALTER TABLE app_installations ADD COLUMN `app_id` VARCHAR(191);
ALTER TABLE app_installations ADD COLUMN `manifest_url` VARCHAR(1000);
ALTER TABLE app_installations ADD COLUMN `digest` VARCHAR(1000);
ALTER TABLE app_installations ADD COLUMN `revision` BIGINT NOT NULL DEFAULT 0;
-- MySQL has no partial index. This generated column is NULL
-- unless the condition holds, and NULLs do not collide in a
-- unique index -- which is exactly what `WHERE status!='uninstalled'` means.
ALTER TABLE app_installations ADD COLUMN `app_installations_app_active` VARCHAR(191) GENERATED ALWAYS AS (IF(status!='uninstalled', `app_id`, NULL)) VIRTUAL;
CREATE UNIQUE INDEX app_installations_app ON app_installations (`app_installations_app_active`);
CREATE TABLE app_manifest_history (
 `id` VARCHAR(191) PRIMARY KEY,
 `installation_id` VARCHAR(191) NOT NULL ,
 `manifest_url` VARCHAR(1000) NOT NULL,
 `manifest` VARCHAR(4000) NOT NULL,
 `digest` VARCHAR(1000) NOT NULL,
 `source` VARCHAR(4000) NOT NULL,
 `created_at` VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
ALTER TABLE analytics_jobs ADD COLUMN `attempts` BIGINT NOT NULL DEFAULT 0;

-- Foreign keys are added after the tables they point at.
-- SQLite resolves a reference lazily and accepts a forward one;
-- MySQL requires the referenced table to exist already.
ALTER TABLE analytics_jobs ADD CONSTRAINT analytics_jobs_email_id_fk FOREIGN KEY (`email_id`) REFERENCES emails(`id`) ON DELETE CASCADE;
ALTER TABLE app_manifest_history ADD CONSTRAINT app_manifest_history_installation_id_fk FOREIGN KEY (`installation_id`) REFERENCES app_installations(`id`);

-- legacy: 0010 click 8942
-- The Click connector: its connection row, outbox and the triggers that feed it.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- click_connector  (was 0038_click_connector.sql)
-- ============================================================================

-- Private connector state is deliberately outside settings and public APIs.
CREATE TABLE click_connection (
 id INTEGER PRIMARY KEY,
 config LONGTEXT NOT NULL,
 capture INTEGER NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT INTO click_connection(id,config) VALUES(1,'null');
CREATE TABLE click_outbox (
 id VARCHAR(191) PRIMARY KEY,
 kind VARCHAR(50) NOT NULL,
 amount_minor BIGINT,
 currency VARCHAR(3),
 occurred_at VARCHAR(40) NOT NULL,
 state VARCHAR(20) NOT NULL DEFAULT 'pending',
 attempts INTEGER NOT NULL DEFAULT 0,
 available_at VARCHAR(40) NOT NULL,
 last_error VARCHAR(100)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX click_outbox_due ON click_outbox(state,available_at);
CREATE TRIGGER click_member_created AFTER INSERT ON members FOR EACH ROW
BEGIN
 IF (1=1) AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES(CONCAT('member:',NEW.id),'member_signup',NULL,NULL,COALESCE(NEW.created_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'));
 END IF;
END;
CREATE TRIGGER click_subscription_created AFTER INSERT ON subscriptions FOR EACH ROW
BEGIN
 IF (NEW.status IN ('active','trialing')) AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES(CONCAT('subscription:',NEW.id,':start'),'subscription_started',NULL,NULL,COALESCE(NEW.created_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'));
 END IF;
END;
CREATE TRIGGER click_subscription_active AFTER UPDATE ON subscriptions FOR EACH ROW
BEGIN
 IF (NEW.status IN ('active','trialing') AND COALESCE(OLD.status,'') NOT IN ('active','trialing')) AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES(CONCAT('subscription:',REPLACE(UUID(),'-','')),'subscription_started',NULL,NULL,COALESCE(NEW.updated_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'));
 END IF;
END;
CREATE TRIGGER click_subscription_cancelled AFTER UPDATE ON subscriptions FOR EACH ROW
BEGIN
 IF (NEW.status='canceled' AND COALESCE(OLD.status,'')<>'canceled') AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES(CONCAT('cancel:',REPLACE(UUID(),'-','')),'subscription_cancelled',NULL,NULL,COALESCE(NEW.updated_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'));
 END IF;
END;
CREATE TRIGGER click_payment AFTER INSERT ON members_payment_events FOR EACH ROW
BEGIN
 IF (NEW.amount>0) AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES(CONCAT('payment:',NEW.id),'payment',NEW.amount,upper(NEW.currency),COALESCE(NEW.created_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'));
 END IF;
END;
CREATE TRIGGER click_refund AFTER INSERT ON members_payment_events FOR EACH ROW
BEGIN
 IF (NEW.amount<0) AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES(CONCAT('refund:',NEW.id),'refund',-NEW.amount,upper(NEW.currency),COALESCE(NEW.created_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'));
 END IF;
END;
CREATE TRIGGER click_newsletter_sent AFTER INSERT ON email_recipients FOR EACH ROW
BEGIN
 IF (NEW.status='sent') AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES(CONCAT('sent:',NEW.id),'newsletter_sent',NULL,NULL,COALESCE(NEW.created_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'));
 END IF;
END;
CREATE TRIGGER click_newsletter_open AFTER UPDATE ON email_recipients FOR EACH ROW
BEGIN
 IF (NEW.opened_at IS NOT NULL AND OLD.opened_at IS NULL) AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES(CONCAT('open:',NEW.id),'newsletter_open',NULL,NULL,COALESCE(NEW.opened_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'));
 END IF;
END;
CREATE TRIGGER click_newsletter_click AFTER INSERT ON newsletter_clicks FOR EACH ROW
BEGIN
 IF (1=1) AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES(CONCAT('click:',NEW.link_id,':',NEW.member_uuid),'newsletter_click',NULL,NULL,COALESCE(NEW.created_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'));
 END IF;
END;

-- ============================================================================
-- click_target  (was 0039_click_target.sql)
-- ============================================================================

-- A restored managed site may have a fresh analytics mapping. Never replay
-- pending records from its old website into the new mapping.
ALTER TABLE click_connection ADD COLUMN target_website VARCHAR(36) NOT NULL DEFAULT '';

-- ============================================================================
-- click_newsletters  (was 0040_click_newsletters.sql)
-- ============================================================================

-- Edition-bound newsletter facts; legacy facts remain explicitly unassigned.
ALTER TABLE newsletter_clicks ADD COLUMN email_id VARCHAR(24);
ALTER TABLE click_outbox ADD COLUMN edition_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE click_outbox ADD COLUMN recipient_id VARCHAR(36) NOT NULL DEFAULT '';
DROP TRIGGER click_newsletter_sent;
DROP TRIGGER click_newsletter_open;
DROP TRIGGER click_newsletter_click;
CREATE TRIGGER click_newsletter_sent AFTER INSERT ON email_recipients FOR EACH ROW
BEGIN
 IF (NEW.status='sent') AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at,edition_id,recipient_id)
 VALUES(CONCAT('sent:',NEW.id),'newsletter_sent',NULL,NULL,COALESCE(NEW.created_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'),NEW.email_id,COALESCE(NEW.member_uuid,NEW.id));
 END IF;
END;
CREATE TRIGGER click_newsletter_open AFTER UPDATE ON email_recipients FOR EACH ROW
BEGIN
 IF (NEW.opened_at IS NOT NULL AND OLD.opened_at IS NULL) AND (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at,edition_id,recipient_id)
 VALUES(CONCAT('open:',NEW.id),'newsletter_open',NULL,NULL,COALESCE(NEW.opened_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'),NEW.email_id,COALESCE(NEW.member_uuid,NEW.id));
 END IF;
END;
CREATE TRIGGER click_newsletter_click AFTER INSERT ON newsletter_clicks FOR EACH ROW
BEGIN
 IF (SELECT capture FROM click_connection WHERE id=1)=1 THEN
 INSERT IGNORE INTO click_outbox(id,kind,occurred_at,available_at,edition_id,recipient_id)
 VALUES(CONCAT('click:',CASE WHEN NEW.email_id IS NULL THEN '' ELSE CONCAT(NEW.email_id,':') END,NEW.link_id,':',NEW.member_uuid),'newsletter_click',COALESCE(NEW.created_at,DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s')),DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'),(SELECT CASE WHEN COUNT(DISTINCT r.email_id)=1 THEN MIN(r.email_id) ELSE '' END FROM email_recipients r JOIN emails e ON e.id=r.email_id JOIN newsletter_links l ON l.post_id=e.post_id WHERE l.id=NEW.link_id AND r.member_uuid=NEW.member_uuid AND r.status='sent' AND (NEW.email_id IS NULL OR e.id=NEW.email_id)),(SELECT CASE WHEN COUNT(DISTINCT r.email_id)=1 THEN MIN(r.member_uuid) ELSE '' END FROM email_recipients r JOIN emails e ON e.id=r.email_id JOIN newsletter_links l ON l.post_id=e.post_id WHERE l.id=NEW.link_id AND r.member_uuid=NEW.member_uuid AND r.status='sent' AND (NEW.email_id IS NULL OR e.id=NEW.email_id)));
 END IF;
END;

-- legacy: 0011 forms 3485
-- The Forms module.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- forms  (was 0041_forms.sql)
-- ============================================================================

-- Forms: reusable contact-style forms, embedded in posts and pages by the
-- editor's form card, and the responses visitors send through them.
CREATE TABLE forms (
 id VARCHAR(24) PRIMARY KEY,
 name VARCHAR(191) NOT NULL,
 -- 'active' accepts responses; 'closed' renders a notice and refuses them.
 status VARCHAR(20) NOT NULL DEFAULT 'active',
 -- The field definitions, as JSON. See ghost_core::forms::Field.
 fields MEDIUMTEXT NOT NULL,
 submit_label VARCHAR(100) NOT NULL DEFAULT 'Send',
 success_message VARCHAR(500) NOT NULL DEFAULT '',
 -- Comma-separated addresses told about each response. Empty falls back to
 -- the site-wide list in forms_config.
 notify_emails VARCHAR(1000) NOT NULL DEFAULT '',
 created_at VARCHAR(32) NOT NULL,
 updated_at VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE form_submissions (
 id VARCHAR(24) PRIMARY KEY,
 form_id VARCHAR(24) NOT NULL,
 -- The form's name when the response arrived, so a rename does not relabel
 -- history.
 form_name VARCHAR(191) NOT NULL,
 -- The answers, as JSON, each carrying the label it was asked under.
 data MEDIUMTEXT NOT NULL,
 -- 'new', 'read' or 'spam'.
 status VARCHAR(20) NOT NULL DEFAULT 'new',
 -- The single-use token this response spent. UNIQUE is what makes a replayed
 -- request fail instead of filing the same response twice.
 nonce VARCHAR(32) NOT NULL UNIQUE,
 ip VARCHAR(64),
 user_agent VARCHAR(300),
 page_path VARCHAR(500),
 member_id VARCHAR(24),
 created_at VARCHAR(32) NOT NULL,
 CONSTRAINT form_submissions_form_fk FOREIGN KEY (form_id) REFERENCES forms(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX form_submissions_form ON form_submissions(form_id, created_at);
CREATE INDEX form_submissions_status ON form_submissions(status, created_at);
CREATE INDEX form_submissions_created ON form_submissions(created_at);

-- Site-wide forms settings: one row. Kept out of `settings` so nothing here is
-- ever serialised by the settings APIs — `secret` signs the submission tokens.
CREATE TABLE forms_config (
 id INTEGER PRIMARY KEY,
 notify_enabled INTEGER NOT NULL DEFAULT 1,
 notify_emails VARCHAR(1000) NOT NULL DEFAULT '',
 store_ip INTEGER NOT NULL DEFAULT 1,
 retention_days INTEGER NOT NULL DEFAULT 0,
 secret VARCHAR(64) NOT NULL DEFAULT ''
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT INTO forms_config(id) VALUES(1);

-- ============================================================================
-- form_success_action  (was 0042_form_success_action.sql)
-- ============================================================================

-- What a form does once a response is accepted: show its message
-- ('message'), show the message with a link to a URL or file ('link'), or
-- send the visitor on to a URL ('redirect').
ALTER TABLE forms ADD COLUMN success_action VARCHAR(20) NOT NULL DEFAULT 'message';
ALTER TABLE forms ADD COLUMN success_url VARCHAR(2000) NOT NULL DEFAULT '';
ALTER TABLE forms ADD COLUMN success_link_label VARCHAR(100) NOT NULL DEFAULT '';

-- legacy: 0012 media 2072
-- The Media module. MySQL twin of migrations/sqlite/0012_media.sql.
--
-- The library itself is the filesystem: `content/images`, `content/media` and
-- `content/files` are the record of what exists, and the media manager reads
-- them directly. That is deliberate — an install that has been publishing for
-- years already has files there with no row to their name, and a table that
-- claimed to be the index would have been wrong about every one of them from
-- the moment it was created.
--
-- This table holds only what the filesystem cannot: the words put beside a
-- file. A file with nothing written about it has no row here at all, which is
-- the ordinary case.

CREATE TABLE media_meta (
 -- The stored path, family directory included: `images/2026/11/cover-ab12.jpg`.
 -- The key rather than a surrogate id, because the file is the thing being
 -- described and its path is what identifies it. Bounded by
 -- ghost_core::media::MAX_PATH, and only ever written in the form
 -- ghost_core::media::Location::path composes. 400 utf8mb4 characters is
 -- 1,600 bytes, inside InnoDB's 3,072-byte index key limit.
 path VARCHAR(400) PRIMARY KEY,
 -- Which of the three families the path begins with: 'images', 'media' or
 -- 'files'. Stored so the library can read every title for one family in a
 -- single query instead of filtering on a path prefix.
 kind VARCHAR(10) NOT NULL,
 -- A human name for the file, shown instead of the file name. Empty means
 -- "use the file name".
 title VARCHAR(191) NOT NULL DEFAULT '',
 -- Alternative text, for an image used in a post. Empty means none was
 -- written; it is not the same as a deliberately empty alt on a decorative
 -- image, and the editor's own card still owns that choice per use.
 alt VARCHAR(300) NOT NULL DEFAULT '',
 caption VARCHAR(500) NOT NULL DEFAULT '',
 created_at VARCHAR(32) NOT NULL,
 updated_at VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- The library lists one family at a time, newest first.
CREATE INDEX media_meta_kind ON media_meta(kind);

-- legacy: 0013 seo 4255
-- ============================================================================
-- 0013_seo.sql — the SEO module's settings
-- ============================================================================
--
-- The module has **no table of its own**. The report it renders is computed
-- from `posts` every time it is asked for, so there is nothing to store and
-- nothing that can go stale; see crates/ghost-db/src/repos/seo.rs for why
-- that is the only honest arrangement. What is here is the seven settings
-- rows the module writes.
--
-- They are rows rather than absent keys because `SettingsCache::set` only
-- ever UPDATEs: a key with no row is refused as "unknown setting", so a site
-- that upgraded into this module would show a settings page whose Save button
-- always failed. The same keys are in `crates/ghost-db/assets/
-- default-settings.json` for a brand-new install; this file is what carries
-- them onto a database that already exists.
--
-- Every default reproduces the behaviour the site had before the module
-- existed, so applying this migration changes nothing on its own:
--
--   seo_structured_data      true   Ghost emits Open Graph, Twitter cards and
--                                   schema.org JSON-LD unless privacy config
--                                   turns structured data off.
--   seo_append_site_title    false  Ghost titles a post with its own title and
--                                   nothing appended. On, it becomes
--                                   "A post - My Site"; archives carry the
--                                   site title either way, which is Ghost's
--                                   own behaviour and not configurable.
--   seo_sitemap_images       true   Feature images are listed in the post and
--                                   page sitemaps, as Ghost does.
--   seo_noindex_tag_pages    false  A tag archive is a legitimate landing
--   seo_noindex_author_pages false  page; hiding one is a choice, not a fix.
--   seo_noindex_paged_pages  false  `follow` is kept in all three cases.
--   seo_referrer_policy      ''     Empty reads as Ghost's default,
--                                   `no-referrer-when-downgrade`, through
--                                   ghost_core::seo::referrer_policy, which
--                                   also refuses any value we do not offer.
--   seo_robots_txt           ''     Empty means "serve the built-in file",
--                                   which names the sitemap and disallows
--                                   only /ghost/ and the machinery. Anything
--                                   stored here replaces it completely.
--
-- `indexnow_api_key` is not here: it exists already from the initial schema.
-- Settings → SEO is simply the first screen that offers it.
--
-- The boolean rows carry type 'boolean' and the two text rows 'string',
-- because `SettingsCache` reads the stored type to decide how to parse the
-- value. A boolean stored as a string still reads correctly —
-- ghost_core::seo::flag accepts "true"/"false" for exactly that reason — but
-- the Admin API serializes settings from this column, so getting it wrong
-- would hand an API client a string where it expects a boolean.

INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'seo', k, v, 'boolean', UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM (
    SELECT 'seo_structured_data'      AS k, 'true'  AS v UNION ALL
    SELECT 'seo_append_site_title',         'false'      UNION ALL
    SELECT 'seo_sitemap_images',            'true'       UNION ALL
    SELECT 'seo_noindex_tag_pages',         'false'      UNION ALL
    SELECT 'seo_noindex_author_pages',      'false'      UNION ALL
    SELECT 'seo_noindex_paged_pages',       'false'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.`key` = defaults.k);

INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'seo', k, '', 'string', UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM (
    SELECT 'seo_referrer_policy' AS k UNION ALL
    SELECT 'seo_robots_txt'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.`key` = defaults.k);

-- legacy: 0014 multilingual 5570
-- ============================================================================
-- 0014_multilingual.sql — publishing in more than one language
-- ============================================================================
--
-- The port already had `posts.locale` and `users.locale` from the initial
-- schema (Ghost carries both and reads neither). Nothing wrote them and
-- nothing read them, so a site had exactly one language: the `locale`
-- setting, which chose which `<theme>/locales/*.json` to load. That is
-- internationalisation — one site, one language, translated theme strings.
--
-- What was missing to make it *multilingual* is here: a way to say which
-- language an entry is in, a way to say that two entries are the same thing
-- in different languages, and a language for a tag.
--
-- ---------------------------------------------------------------------------
-- posts.translation_group — "these are the same entry"
-- ---------------------------------------------------------------------------
--
-- Every translation of one entry shares a group id; an entry with no
-- translations has NULL. A column rather than a join table because the
-- question asked of it is always "what else is in this group", never
-- "what groups is this in" — an entry is one thing in one language, so the
-- relationship is genuinely single-valued and a join table would only add a
-- second row to keep consistent.
--
-- The id is minted from the first entry that gets a sibling, so it is an
-- ordinary 24-character ObjectID like every other id here. Nothing reads it
-- as a reference, so there is no foreign key: a group is whatever rows carry
-- the value, and deleting the last sibling leaves a harmless orphan group of
-- one rather than a dangling pointer.
--
-- ---------------------------------------------------------------------------
-- posts.locale — NULL means the default language
-- ---------------------------------------------------------------------------
--
-- Not backfilled, deliberately. The default language is the `locale`
-- *setting*, which SQL here cannot read, and writing today's value into
-- every row would freeze it: changing the publication language later would
-- silently relabel every existing post as a translation into the old one.
-- So NULL is read as "the site's default language" everywhere
-- (`ghost_core::locales`), and every existing post stays correct through a
-- change of default.
--
-- ---------------------------------------------------------------------------
-- tags.locale — NULL means every language
-- ---------------------------------------------------------------------------
--
-- A tag with no locale is shown in all of them, which is what a site wants
-- for something like `#featured` or a brand name. A tag with a locale
-- appears only in that language's archives and only in that language's tag
-- pickers — the third of the three issues this migration exists for.
--
-- ---------------------------------------------------------------------------
-- The settings rows
-- ---------------------------------------------------------------------------
--
-- `SettingsCache::set` only ever UPDATEs and refuses a key with no row, so a
-- settings screen for a brand-new key has a Save button that always fails.
-- These are the rows behind Settings → Languages.
--
--   locales_enabled               []    Languages besides the default. Empty
--                                       means a single-language site, which
--                                       is what every existing install is —
--                                       so applying this migration changes
--                                       nothing a visitor can see.
--   navigation_locales            {}    locale → navigation array, for the
--   secondary_navigation_locales  {}    languages that want their own menu.
--                                       A language absent from the map falls
--                                       back to the site-wide `navigation`,
--                                       so adding a language does not empty
--                                       its menu.
--   locale_hreflang             true    Emit the `rel=alternate hreflang`
--                                       block. On, because it is the whole
--                                       point of publishing translations: it
--                                       is how a search engine learns that
--                                       two URLs are one page in two
--                                       languages rather than duplicates.

ALTER TABLE posts ADD COLUMN translation_group VARCHAR(24) NULL;
CREATE INDEX posts_translation_group_idx ON posts (translation_group);
-- The locale column already exists; this is what makes "every German post"
-- cheap enough to run on an archive page.
CREATE INDEX posts_locale_idx ON posts (locale);

ALTER TABLE tags ADD COLUMN locale VARCHAR(6) NULL;

INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'multilingual', k, v, t, UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM (
    SELECT 'locales_enabled'              AS k, '[]'   AS v, 'array'   AS t UNION ALL
    SELECT 'navigation_locales',                 '{}',       'object'        UNION ALL
    SELECT 'secondary_navigation_locales',       '{}',       'object'        UNION ALL
    SELECT 'locale_hreflang',                    'true',     'boolean'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.`key` = defaults.k);

-- legacy: 0015 security 10783
-- ============================================================================
-- 0015_security.sql — the Security module's settings
-- ============================================================================
--
-- The module has **no table of its own**, and this time that is not a
-- preference but the point. Everything it reports already exists and already
-- has an owner: `sessions` is who is signed in, `brute` is who is locked out,
-- `api_keys` and `webhooks` are the ways in that are not a password, `invites`
-- is who has been offered one, `users` is who there is, and `actions` is the
-- audit log. A security report holding its own copy of any of that would be a
-- second answer to a question the database already answers, and the two would
-- disagree the first time somebody changed something by another route — at
-- which point the report would be telling an administrator that the site is
-- safe on the strength of a stale row. See
-- crates/ghost-db/src/repos/security.rs.
--
-- What is here is the eight `settings` rows the module writes. They are rows
-- rather than absent keys because `SettingsCache::set` only ever UPDATEs: a
-- key with no row is refused as "unknown setting", so a site that upgraded
-- into this module would show a settings page whose Save button always
-- failed. The same keys are in crates/ghost-db/assets/default-settings.json
-- for a brand-new install; this file is what carries them onto a database
-- that already exists.
--
-- `require_email_mfa` is not here: it exists already. Settings → Security is
-- simply the first screen that offers it, and the Security report the first
-- thing that says what it is worth.
--
-- ----------------------------------------------------------------------------
-- These defaults are not all "whatever the site did before"
-- ----------------------------------------------------------------------------
--
-- The SEO module's migration makes a point of every default reproducing the
-- prior behaviour, so that installing it changes nothing. That rule is right
-- for a module whose settings are editorial preferences and wrong for one
-- whose settings are defences: a hardening switch that ships off is hardening
-- nobody has. The line drawn here is **can this break a working site**, and
-- the reasoning for each is in ghost_core::security's module doc. In short:
--
--   security_headers                     true   `nosniff`, `SAMEORIGIN`,
--                                               `frame-ancestors 'self'`, a
--                                               referrer policy and `no-store`
--                                               on admin responses. The admin
--                                               is never framed by another
--                                               origin and never relies on
--                                               content sniffing, so there is
--                                               no configuration in which
--                                               these break it. CHANGES
--                                               BEHAVIOUR, safely.
--   security_admin_referrer_policy  same-origin An admin URL carries post and
--                                               member ids in its path. Only
--                                               values that never send a path
--                                               off-origin are offered.
--   security_hsts                        false  A browser holds the promise
--                                               for two years and cannot be
--                                               told to forget it quickly. A
--                                               site that later loses its
--                                               certificate is unreachable,
--                                               not merely insecure. Somebody
--                                               has to choose this.
--   security_trust_proxy                 true   Believe `X-Forwarded-For`.
--                                               This IS the old behaviour and
--                                               it is the one case where the
--                                               permissive default wins: off,
--                                               on a proxied site, every
--                                               visitor shares one rate-limit
--                                               budget and the site locks
--                                               itself out — and nothing
--                                               inside the process can tell
--                                               whether there is a proxy. The
--                                               report flags it as critical
--                                               instead, because served
--                                               directly it makes every
--                                               brute-force budget in the
--                                               application advisory.
--   security_private_fetch               true   Refuse to fetch a URL that
--                                               resolves inside this server's
--                                               own network. The only thing it
--                                               stops is a bookmark or embed
--                                               card reading localhost or a
--                                               cloud metadata service, which
--                                               the webmention receiver has
--                                               refused since it shipped.
--                                               CHANGES BEHAVIOUR, safely.
--   security_session_days                '7'    How long a staff session may
--                                               live. 7 is the `Max-Age` the
--                                               session cookie has always
--                                               carried, so a browser was
--                                               already dropping it on this
--                                               schedule; what changes is that
--                                               the row behind it expires too,
--                                               so an id copied out of the
--                                               database stops working when
--                                               the cookie would have.
--   security_session_idle_minutes        '0'    No idle timeout, which is what
--                                               the site did. On, it signs
--                                               somebody out of a tab they
--                                               left open — a real improvement
--                                               and somebody's choice.
--   security_min_password_length        '10'    Ghost's own minimum, and what
--                                               every password path in this
--                                               application already enforces.
--   security_revoke_on_password_change   true   Sign an account out of its
--                                               other sessions when its
--                                               password changes. Two of the
--                                               three password paths already
--                                               did this; the switch exists so
--                                               the behaviour is visible.
--
-- The three numeric settings are stored as **strings** with type 'string',
-- not as numbers. `ghost_core::security::choice` reduces whatever is stored to
-- one of the values the screen offered and falls back to the default
-- otherwise, so a hand-edited row cannot produce a one-character password
-- floor or a session that never expires; storing them as text keeps the form
-- post, the stored row and the offered list all the same shape, which is what
-- makes that reduction a single comparison rather than three.
--
-- The boolean rows carry type 'boolean' because `SettingsCache` reads the
-- stored type to decide how to parse the value, and the Admin API serializes
-- settings from that column — getting it wrong would hand an API client a
-- string where it expects a boolean.

INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'security', k, v, 'boolean', UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM (
    SELECT 'security_headers'                   AS k, 'true'  AS v UNION ALL
    SELECT 'security_hsts',                           'false'      UNION ALL
    SELECT 'security_trust_proxy',                    'true'       UNION ALL
    SELECT 'security_private_fetch',                  'true'       UNION ALL
    SELECT 'security_revoke_on_password_change',      'true'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.`key` = defaults.k);

INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'security', k, v, 'string', UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM (
    SELECT 'security_admin_referrer_policy' AS k, 'same-origin' AS v UNION ALL
    SELECT 'security_session_days',               '7'                UNION ALL
    SELECT 'security_session_idle_minutes',       '0'                UNION ALL
    SELECT 'security_min_password_length',        '10'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.`key` = defaults.k);

-- ----------------------------------------------------------------------------
-- Two things the module's own report would otherwise open by reporting
-- ----------------------------------------------------------------------------
--
-- Both are consequences of the session policy this module introduces, and
-- both are cheaper to fix once here than to show an administrator as a
-- finding they have to click.
--
-- A session belonging to a suspended account. Suspending somebody has never
-- revoked their sessions — `verify_password` refuses a new sign-in, but a
-- browser that was already signed in carried on — so a database arriving at
-- this migration may well hold one, and the module's `suspended_sessions`
-- finding is Critical. The admin now revokes on suspension; this clears what
-- was already there.
DELETE FROM sessions WHERE user_id IN (SELECT id FROM users WHERE status <> 'active');

-- A session whose user no longer exists. `sessions.user_id` has no foreign
-- key, so deleting a staff member has always left the rows behind.
DELETE FROM sessions WHERE user_id NOT IN (SELECT id FROM users);

-- legacy: 0016 firewall 6937
-- ============================================================================
-- 0016_firewall.sql — the firewall's rules, and the spam switches
-- ============================================================================
--
-- The Security module's first table, and the reason it needed one: unlike the
-- posture report — which is computed from sessions, keys, staff and settings
-- that already exist — a list of barred addresses is not derivable from
-- anything. Somebody has to write it down. See
-- crates/ghost-db/src/repos/firewall.rs.
--
-- ----------------------------------------------------------------------------
-- What a rule is
-- ----------------------------------------------------------------------------
--
--   action     'block' | 'allow'. An allow is an exception somebody wrote
--              deliberately and beats a block, so a hole can be punched in a
--              range. Anything unrecognised is read as 'block' by
--              ghost_core::firewall::Action::parse — the safe reading of a
--              row nobody can parse, because a corrupted rule that refuses a
--              request is visible and fixable and one that admits a request
--              is neither.
--
--   scope      'site' | 'admin'. A site rule covers the admin too; an admin
--              rule leaves the publication readable, which is the point of
--              having two. Anything unrecognised is read as 'admin' — the
--              narrower of the two, because a rule meant for /ghost/ that
--              instead took the site down would hurt a reader who did
--              nothing.
--
--   pattern    A single address or a CIDR range, v4 or v6, stored
--              **normalized** by ghost_core::firewall::Pattern — '10.0.0.0/8'
--              and never '10.1.2.3/8'. Normalizing on the way in is what lets
--              the unique index below mean "one rule per range": without it
--              the same range spelled two ways is two rules that cannot both
--              be right.
--
--   expires_at NULL for a permanent rule. Most blocks should not be: an
--              address that attacked the site in March is usually somebody
--              else's by June, and a blocklist nobody prunes eventually
--              refuses a customer. An expired rule is filtered out on read
--              and swept at boot.
--
--   hits /     Updated when a rule actually refuses somebody, so the screen
--   last_hit_at can show which rules are doing anything. Deliberately NOT on
--              the hot path for a rule that matches nothing: only a block
--              that fired costs a write.
--
-- The unique index is on (scope, pattern) rather than on pattern alone: the
-- same address can legitimately be barred from the admin and allowed on the
-- site. It does not include `action`, so saving an allow for a range that is
-- already blocked at the same scope *replaces* it rather than producing two
-- contradictory rules — which is what somebody changing their mind means.

CREATE TABLE IF NOT EXISTS firewall_rules (
    id VARCHAR(24) PRIMARY KEY NOT NULL,
    action VARCHAR(10) NOT NULL DEFAULT 'block',
    scope VARCHAR(10) NOT NULL DEFAULT 'admin',
    pattern VARCHAR(60) NOT NULL,
    note VARCHAR(200) NOT NULL DEFAULT '',
    created_at VARCHAR(32) NOT NULL,
    created_by VARCHAR(24),
    expires_at VARCHAR(32),
    hits INTEGER NOT NULL DEFAULT 0,
    last_hit_at VARCHAR(32),
    UNIQUE KEY firewall_rules_scope_pattern (scope, pattern),
    -- Read on every request when the firewall is on, filtered by expiry.
    KEY firewall_rules_expires (expires_at)
);

-- ----------------------------------------------------------------------------
-- The switches
-- ----------------------------------------------------------------------------
--
-- **Every one of these ships off**, which is a different rule from the one
-- 0015_security.sql argued for. There, two defences shipped on because no
-- configuration existed in which they broke a working site. Each of these
-- refuses somebody, and a site that starts silently turning away signups or
-- requests because a module was installed has had a decision made for it that
-- it cannot see being made.
--
--   firewall_enabled             false  Enforce firewall_rules at all. The
--                                       admin screen turns it on when the
--                                       first rule is saved, so an empty
--                                       firewall costs nothing and the switch
--                                       is never the thing somebody forgot.
--   spam_block_disposable_email  false  Refuse member signups from the
--                                       built-in disposable-address list
--                                       (ghost_core::firewall::
--                                       DISPOSABLE_DOMAINS), on top of
--                                       whatever is in Settings → Membership
--                                       → Spam filters.
--   spam_block_user_agents       false  Refuse requests whose User-Agent
--                                       matches spam_blocked_user_agents.
--   spam_signup_same_origin      false  Require a member signup to carry this
--                                       site's origin, as the forms endpoint
--                                       already does. Off by default because
--                                       a site that embeds its signup form
--                                       elsewhere has a legitimate reason for
--                                       cross-origin signups.
--   spam_blocked_user_agents     ''     One fragment per line, matched
--                                       case-insensitively as a substring.
--                                       Fragments and not patterns: a regular
--                                       expression evaluated against a header
--                                       on every request is a denial of
--                                       service somebody can write into their
--                                       own settings by accident.

INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'security', k, 'false', 'boolean', UTC_TIMESTAMP(), UTC_TIMESTAMP()
FROM (
    SELECT 'firewall_enabled'            AS k UNION ALL
    SELECT 'spam_block_disposable_email'      UNION ALL
    SELECT 'spam_block_user_agents'           UNION ALL
    SELECT 'spam_signup_same_origin'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.`key` = defaults.k);

INSERT INTO settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'security', 'spam_blocked_user_agents', '', 'string', UTC_TIMESTAMP(), UTC_TIMESTAMP()
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.`key` = 'spam_blocked_user_agents');

-- legacy: 0017 backups 701
-- ============================================================================
-- 0017_backups.sql — when the site backs itself up
-- ============================================================================
--
-- Backups themselves are files under content/backups/ (see
-- crates/ghost-api/src/backups.rs), not rows: a backup has to survive the
-- database being replaced by an older one, which is what restoring does.
-- What lives here is only the schedule: 'off' | 'daily' | 'weekly' | 'monthly'.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'backups','backup_schedule','off','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0018 permissions 647
-- ============================================================================
-- 0018_permissions.sql — what each staff role is allowed to reach
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0018_permissions.sql; read that one for
-- why this is a single settings row holding the whole role × resource matrix
-- as JSON, why it ships empty, and why the Owner is not in it.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'permissions','permissions','{}','object',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0019 popups 2655
-- ============================================================================
-- 0019_popups.sql — popups, and the leads they capture
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0019_popups.sql; read that one for why
-- the counters live on the popup row and why `member_id` is nullable and not
-- a foreign key.
--
-- Every column that SQLite leaves as unbounded TEXT is sized here, because a
-- MySQL index cannot cover an unbounded column and because `paths` and
-- `body` are the only two that need room. Both stay inside the row rather
-- than becoming MEDIUMTEXT, so nothing here has to be read through
-- `ghost_db::types::Text`.
CREATE TABLE IF NOT EXISTS popups (
  id              VARCHAR(24) PRIMARY KEY,
  name            VARCHAR(191) NOT NULL,
  status          VARCHAR(20) NOT NULL DEFAULT 'draft',
  kind            VARCHAR(20) NOT NULL DEFAULT 'modal',
  heading         VARCHAR(191) NOT NULL DEFAULT '',
  body            VARCHAR(1000) NOT NULL DEFAULT '',
  button_label    VARCHAR(100) NOT NULL DEFAULT '',
  button_url      VARCHAR(500) NOT NULL DEFAULT '',
  success_message VARCHAR(500) NOT NULL DEFAULT '',
  -- SMALLINT, not TINYINT/BOOLEAN: sqlx's `Any` driver maps only SMALLINT,
  -- INT and BIGINT from MySQL, and a TINYINT column fails at READ time —
  -- the migration applies and the insert succeeds, and the first page that
  -- reads it breaks. Read as i64 and compared `!= 0`.
  capture_email   SMALLINT NOT NULL DEFAULT 1,
  capture_name    SMALLINT NOT NULL DEFAULT 0,
  trigger_kind    VARCHAR(20) NOT NULL DEFAULT 'delay',
  trigger_value   INT NOT NULL DEFAULT 5,
  frequency       VARCHAR(20) NOT NULL DEFAULT 'once',
  frequency_days  INT NOT NULL DEFAULT 0,
  audience        VARCHAR(20) NOT NULL DEFAULT 'logged_out',
  targeting       VARCHAR(20) NOT NULL DEFAULT 'everywhere',
  paths           VARCHAR(4000) NOT NULL DEFAULT '',
  starts_at       VARCHAR(32) NULL,
  ends_at         VARCHAR(32) NULL,
  impressions     BIGINT NOT NULL DEFAULT 0,
  submissions     BIGINT NOT NULL DEFAULT 0,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL,
  INDEX popups_status_idx (status)
);

CREATE TABLE IF NOT EXISTS popup_leads (
  id         VARCHAR(24) PRIMARY KEY,
  popup_id   VARCHAR(24) NOT NULL,
  email      VARCHAR(191) NOT NULL,
  name       VARCHAR(191) NOT NULL DEFAULT '',
  source_url VARCHAR(500) NOT NULL DEFAULT '',
  member_id  VARCHAR(24) NULL,
  created_at VARCHAR(32) NOT NULL,
  INDEX popup_leads_popup_idx (popup_id, created_at),
  INDEX popup_leads_email_idx (popup_id, email)
);

-- legacy: 0020 popup_surface 520
-- ============================================================================
-- 0020_popup_surface.sql — which KIND of page a popup belongs on
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0020_popup_surface.sql; read that one
-- for why this is a second migration rather than an edit to 0019, and why it
-- is ANDed with the path rules rather than replacing them.
ALTER TABLE popups ADD COLUMN surface VARCHAR(20) NOT NULL DEFAULT 'any';

-- legacy: 0021 popup_settings 875
-- ============================================================================
-- 0021_popup_settings.sql — Settings → Popups
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0021_popup_settings.sql; read that one
-- for why each default reproduces the module as it was.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'popups','popups_enabled','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'popups','popups_hide_on_mobile','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'popups','popups_cooldown_hours','0','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'popups','popups_consent_text','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0022 image_settings 926
-- ============================================================================
-- 0022_image_settings.sql — Settings → Images
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0022_image_settings.sql; read that one
-- for why optimisation ships OFF while its three details ship at the values
-- the screen recommends.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'images','images_optimize','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'images','images_max_dimension','2000','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'images','images_jpeg_quality','82','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'images','images_strip_metadata','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0023 cookies 2894
-- ============================================================================
-- 0023_cookies.sql — Cookie consent & privacy compliance
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0023_cookies.sql; read that one for
-- what each column holds and why the log stores no address or user agent.
-- VARCHAR throughout (sqlx `Any` cannot read TEXT back from MySQL) and
-- SMALLINT for the one flag (it cannot read TINYINT either).
CREATE TABLE IF NOT EXISTS cookie_declarations (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(100) NOT NULL,
  provider    VARCHAR(100) NOT NULL DEFAULT '',
  category    VARCHAR(20) NOT NULL DEFAULT 'necessary',
  duration    VARCHAR(40) NOT NULL DEFAULT '',
  purpose     VARCHAR(300) NOT NULL DEFAULT '',
  tracker_key VARCHAR(40) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS cookie_consents (
  id         VARCHAR(24) PRIMARY KEY,
  consent_id VARCHAR(36) NOT NULL,
  action     VARCHAR(20) NOT NULL,
  categories VARCHAR(80) NOT NULL,
  revision   INT NOT NULL DEFAULT 1,
  gpc        SMALLINT NOT NULL DEFAULT 0,
  page       VARCHAR(300) NOT NULL DEFAULT '',
  created_at VARCHAR(32) NOT NULL,
  INDEX cookie_consents_created_idx (created_at),
  INDEX cookie_consents_consent_idx (consent_id)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_mode','opt_in','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_layout','box','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_message','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_policy_url','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_revision','1','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_expiry_months','12','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_honour_gpc','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_block_embeds','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_reopen','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_log','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'cookies','cookies_log_days','365','number',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0024 site_search 3348
-- ============================================================================
-- 0024_site_search.sql — Tools → Search and Filtering
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0024_site_search.sql. VARCHAR, not
-- TEXT, because sqlx `Any` cannot read TEXT back from MySQL.
--
-- One table and seventeen settings rows.
--
-- `search_queries` is the insights log: one row per search a visitor settled
-- on (the visitor script sends it after a pause or a click, not on every
-- keystroke). It holds the query in its normalised form and how many results
-- it found — no address, no cookie, no member id — and rows older than 90
-- days are deleted by the tool itself. A zero in `results` is the useful
-- part: it is a reader asking for something the site does not have.
--
-- Every setting reproduces the search as it was before this tool existed:
-- Ghost's Sodo Search, posts only, members-only posts listed by title and
-- excerpt, authors and tags shown. Applying this changes nothing a visitor
-- sees. `ghost_core::site_search::Settings::read` also treats a missing row
-- as that default.
CREATE TABLE IF NOT EXISTS search_queries (
  id         VARCHAR(24) PRIMARY KEY,
  query      VARCHAR(120) NOT NULL,
  results    INT NOT NULL DEFAULT 0,
  created_at VARCHAR(32) NOT NULL,
  INDEX search_queries_created_idx (created_at)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'search','search_engine','string','sodo',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_include_pages','boolean','false',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_include_members','boolean','true',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_exclude_tags','string','',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_full_text','boolean','false',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_show_authors','boolean','true',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_show_tags','boolean','true',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_weight_title','number','8',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_weight_excerpt','number','4',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_weight_tags','number','3',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_weight_body','number','1',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_order','string','relevance',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_limit','number','20',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_synonyms','string','',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_placeholder','string','',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_shortcut','boolean','true',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'search','search_log','boolean','true',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0025 ads 4687
-- ============================================================================
-- 0025_ads.sql — Tools → Advertising & Ad Management
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0025_ads.sql.
--
-- Three tables and five settings rows.
--
-- `ad_advertisers` — who an ad is for: the name on the report and an address
-- to send it to. An ad need not have one (house ads promote the site itself).
--
-- `ads` — one creative and everything that decides where it runs.
--   status     draft | live | paused
--   kind       image | text | code      (code = an ad network's tag)
--   placement  post_top | post_paragraph | post_bottom | sticky | slot
--   audience   everyone | visitors | free | not_paid
--   device     all | desktop | mobile   (decided in CSS, not by sniffing)
--   targeting  everywhere | only | except, over `rules`: one path prefix or
--              `tag:slug` per line
--   weight     relative share when several ads compete for one placement
--   max_*      caps; 0 means none. Checked against the running totals below.
--   cpm/cpc    prices in cents, for the revenue estimate only
--   impressions, clicks  running totals, so a cap is one column read rather
--              than a SUM over the daily table on every page view
--
-- `ad_daily` — the same two counts per ad per day, for the charts and the
-- advertiser report. One row per (ad, day), incremented in place.
--
-- An impression is counted by the visitor script once half the ad has been
-- on screen for a second (the IAB viewability rule), not when the page was
-- rendered, so a report does not sell ads nobody could have seen.
--
-- The settings ship OFF: no ad anywhere, no script, and /ads.txt keeps
-- answering 404 until somebody writes one.
CREATE TABLE IF NOT EXISTS ad_advertisers (
  id         VARCHAR(24) PRIMARY KEY,
  name       VARCHAR(120) NOT NULL,
  email      VARCHAR(191) NOT NULL DEFAULT '',
  website    VARCHAR(500) NOT NULL DEFAULT '',
  notes      VARCHAR(1000) NOT NULL DEFAULT '',
  created_at VARCHAR(32) NOT NULL,
  updated_at VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ads (
  id              VARCHAR(24) PRIMARY KEY,
  advertiser_id   VARCHAR(24) NULL,
  name            VARCHAR(120) NOT NULL,
  status          VARCHAR(20) NOT NULL DEFAULT 'draft',
  kind            VARCHAR(20) NOT NULL DEFAULT 'image',
  placement       VARCHAR(20) NOT NULL DEFAULT 'post_bottom',
  paragraph       INT NOT NULL DEFAULT 3,
  slot            VARCHAR(40) NOT NULL DEFAULT '',
  image           VARCHAR(1000) NOT NULL DEFAULT '',
  link            VARCHAR(1000) NOT NULL DEFAULT '',
  alt             VARCHAR(200) NOT NULL DEFAULT '',
  headline        VARCHAR(90) NOT NULL DEFAULT '',
  body            VARCHAR(280) NOT NULL DEFAULT '',
  cta             VARCHAR(30) NOT NULL DEFAULT '',
  -- VARCHAR, not TEXT: sqlx `Any` cannot read TEXT back from MySQL. 6,000
  -- characters is 24,000 bytes of the 65,535-byte row under utf8mb4.
  code            VARCHAR(6000) NOT NULL DEFAULT '',
  audience        VARCHAR(20) NOT NULL DEFAULT 'everyone',
  device          VARCHAR(20) NOT NULL DEFAULT 'all',
  targeting       VARCHAR(20) NOT NULL DEFAULT 'everywhere',
  rules           VARCHAR(2000) NOT NULL DEFAULT '',
  weight          INT NOT NULL DEFAULT 1,
  starts_at       VARCHAR(32) NULL,
  ends_at         VARCHAR(32) NULL,
  max_impressions BIGINT NOT NULL DEFAULT 0,
  max_clicks      BIGINT NOT NULL DEFAULT 0,
  cpm_cents       BIGINT NOT NULL DEFAULT 0,
  cpc_cents       BIGINT NOT NULL DEFAULT 0,
  impressions     BIGINT NOT NULL DEFAULT 0,
  clicks          BIGINT NOT NULL DEFAULT 0,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL,
  INDEX ads_status_idx (status),
  INDEX ads_advertiser_idx (advertiser_id)
);

CREATE TABLE IF NOT EXISTS ad_daily (
  ad_id       VARCHAR(24) NOT NULL,
  day         VARCHAR(10) NOT NULL,
  impressions BIGINT NOT NULL DEFAULT 0,
  clicks      BIGINT NOT NULL DEFAULT 0,
  PRIMARY KEY (ad_id, day),
  INDEX ad_daily_day_idx (day)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'ads','ads_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ads','ads_label','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ads','ads_hide_paid','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ads','ads_max_in_content','3','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ads','ads_txt','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0026 workflows 3325
-- ============================================================================
-- 0026_workflows.sql — Tools → Workflow & Editorial Management
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0026_workflows.sql.
--
-- Four tables and five settings rows. Nothing here duplicates a post: every
-- table is keyed by `post_id` and says only what the post itself cannot —
-- where it is in the editorial pipeline and what people said about it.
--
-- `workflow_items` — one row per post or page that has been placed on the
-- board. A draft with no row sits in the second stage (writing); scheduled
-- and published entries are shown by their own status, not by `stage`.
--   stage      a key from the `workflow_stages` setting
--   due_on     YYYY-MM-DD, or NULL
--   priority   low | normal | high | urgent
--
-- `workflow_checks` — the manual checklist's ticks, one row per item ticked.
--   check_key  a slug of the checklist line, so renaming a line resets it
--
-- `workflow_notes` — editorial notes: internal, never on the site.
--
-- `workflow_events` — the item's history: created, moved, assigned, noted.
--   kind       created | moved | assigned | due | priority | checked | note
--
-- The settings ship with the approval gate OFF: installing this changes no
-- one's ability to publish.
CREATE TABLE IF NOT EXISTS workflow_items (
  post_id     VARCHAR(24) PRIMARY KEY,
  stage       VARCHAR(30) NOT NULL,
  assignee_id VARCHAR(24) NULL,
  reviewer_id VARCHAR(24) NULL,
  due_on      VARCHAR(10) NULL,
  priority    VARCHAR(10) NOT NULL DEFAULT 'normal',
  updated_at  VARCHAR(32) NOT NULL,
  INDEX workflow_items_assignee_idx (assignee_id),
  INDEX workflow_items_due_idx (due_on)
);

CREATE TABLE IF NOT EXISTS workflow_checks (
  post_id   VARCHAR(24) NOT NULL,
  check_key VARCHAR(80) NOT NULL,
  done_by   VARCHAR(24) NOT NULL DEFAULT '',
  done_at   VARCHAR(32) NOT NULL,
  PRIMARY KEY (post_id, check_key)
);

CREATE TABLE IF NOT EXISTS workflow_notes (
  id         VARCHAR(24) PRIMARY KEY,
  post_id    VARCHAR(24) NOT NULL,
  author_id  VARCHAR(24) NOT NULL,
  body       VARCHAR(2000) NOT NULL,
  created_at VARCHAR(32) NOT NULL,
  INDEX workflow_notes_post_idx (post_id, created_at)
);

CREATE TABLE IF NOT EXISTS workflow_events (
  id         VARCHAR(24) PRIMARY KEY,
  post_id    VARCHAR(24) NOT NULL,
  actor_id   VARCHAR(24) NOT NULL,
  kind       VARCHAR(20) NOT NULL,
  detail     VARCHAR(300) NOT NULL DEFAULT '',
  created_at VARCHAR(32) NOT NULL,
  INDEX workflow_events_post_idx (post_id, created_at)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'workflows','workflow_stages','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'workflows','workflow_require_approval','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'workflows','workflow_approval_stage','ready','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'workflows','workflow_admins_bypass','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'workflows','workflow_checklist','Facts checked\nLinks checked\nRead aloud once','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0027 social_media 3855
-- ============================================================================
-- 0027_social_media.sql — Tools → Social → Social media
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0027_social_media.sql.
--
-- The accounts this site posts to on other platforms, and every share it has
-- made or will make. Not the social web (ActivityPub), which lives in the
-- federation tables: that makes the site itself an account; this posts to
-- accounts the site holds elsewhere.
--
-- `social_accounts` — one connected account.
--   network      x | bluesky | mastodon | threads | linkedin | facebook |
--                telegram | discord
--   credentials  JSON of what that network needs (tokens, keys, ids). Kept
--                here and NOT in `settings`, because the settings APIs
--                serialize every row and these are secrets. Never sent back
--                to a browser.
--   auto_share   1 = share every newly published post
--   template     this account's own text template; '' uses the site's
--   status       untested | ok | error, from the last test or share
--
-- `social_shares` — one post shared to one account, once.
--   status       scheduled | queued | sending | sent | failed
--   trigger      auto (on publish) | manual (composed by staff)
--   send_at      when a scheduled share is due
--   remote_url   the post on the other platform, when it says where
--
-- Seven settings rows: the default template, campaign tags, hashtags, and
-- the share buttons under posts — which ship OFF.
CREATE TABLE IF NOT EXISTS social_accounts (
  id              VARCHAR(24) PRIMARY KEY,
  network         VARCHAR(20) NOT NULL,
  name            VARCHAR(191) NOT NULL DEFAULT '',
  credentials     VARCHAR(4000) NOT NULL,
  auto_share      SMALLINT NOT NULL DEFAULT 0,
  template        VARCHAR(1000) NOT NULL DEFAULT '',
  status          VARCHAR(20) NOT NULL DEFAULT 'untested',
  last_error      VARCHAR(500) NOT NULL DEFAULT '',
  last_checked_at VARCHAR(32) NULL,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS social_shares (
  id           VARCHAR(24) PRIMARY KEY,
  account_id   VARCHAR(24) NOT NULL,
  post_id      VARCHAR(24) NOT NULL,
  body         VARCHAR(5000) NOT NULL,
  status       VARCHAR(20) NOT NULL DEFAULT 'queued',
  trigger_kind VARCHAR(20) NOT NULL DEFAULT 'manual',
  send_at      VARCHAR(32) NULL,
  sent_at      VARCHAR(32) NULL,
  remote_id    VARCHAR(191) NOT NULL DEFAULT '',
  remote_url   VARCHAR(500) NOT NULL DEFAULT '',
  error        VARCHAR(500) NOT NULL DEFAULT '',
  attempts     INT NOT NULL DEFAULT 0,
  created_by   VARCHAR(24) NOT NULL DEFAULT '',
  created_at   VARCHAR(32) NOT NULL,
  INDEX social_shares_status_idx (status, send_at),
  INDEX social_shares_post_idx (post_id),
  INDEX social_shares_created_idx (created_at)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'social','social_share_buttons','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'social','social_share_networks','x,facebook,linkedin,bluesky,threads,whatsapp,email,copy','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'social','social_share_position','bottom','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'social','social_share_label','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'social','social_default_template','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'social','social_utm','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'social','social_hashtags','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0028 caching 2764
-- ============================================================================
-- 0028_caching.sql — Tools → Caching & Performance
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0028_caching.sql.
--
-- Twelve settings rows and one table.
--
-- The page cache itself is in memory, not here: a cached page is worth
-- keeping only as long as the process that rendered it, and a restart is
-- exactly when it should be empty. What is stored is the configuration —
-- every switch OFF, so installing this changes no response — and the CDN
-- connection.
--
-- `cdn_config` — one row (`id = 'default'`) for the CDN the site sits
-- behind, so the tool can tell it to forget pages when content changes.
--   provider  cloudflare (the only one, for now)
--   zone      the Cloudflare zone id
--   token     an API token with Zone → Cache Purge. A secret: kept here and
--             NOT in `settings`, which the settings APIs serialize. Never
--             sent back to a browser.
CREATE TABLE IF NOT EXISTS cdn_config (
  id         VARCHAR(24) PRIMARY KEY,
  provider   VARCHAR(20) NOT NULL DEFAULT 'cloudflare',
  zone       VARCHAR(64) NOT NULL DEFAULT '',
  token      VARCHAR(200) NOT NULL DEFAULT '',
  last_purge VARCHAR(32) NULL,
  last_error VARCHAR(300) NOT NULL DEFAULT '',
  updated_at VARCHAR(32) NOT NULL
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'caching','cache_pages','boolean','false',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','cache_ttl','number','300',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','cache_max_pages','number','500',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','cache_exclude','string','',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','cache_browser_ttl','number','0',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','cache_cdn_ttl','number','0',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','cache_etag','boolean','false',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','cache_gzip','boolean','false',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','perf_lazy_images','boolean','false',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','perf_speculation','string','off',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','perf_preconnect','string','',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'caching','cache_cdn_auto_purge','boolean','false',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0029 directory 4480
-- ============================================================================
-- 0029_directory.sql — Tools → Directory & Classified Listings
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0029_directory.sql.
--
-- Two tables and ten settings rows.
--
-- `directory_categories` — how listings are grouped on the public directory.
--   tint      one of the admin's tints, for the category's chip
--
-- `directory_listings` — one entry. Directory entries and classifieds share
-- the table; a classified has a price and an `expires_at`.
--   kind        directory | classified
--   status      pending | published | rejected | draft
--   description plain text; never stored as HTML. Blank lines become
--               paragraphs when it is shown, escaped.
--   price_type  none | fixed | negotiable | free | on_request
--   submitter_* who sent it from the public form (blank for staff entries).
--               Personal data: shown only to staff, never on the site.
--   views, contact_clicks  running counts, approximate by design
--
-- The settings ship with the public directory OFF and submissions OFF:
-- installing this adds no page to the site.
CREATE TABLE IF NOT EXISTS directory_categories (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(80) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  description VARCHAR(300) NOT NULL DEFAULT '',
  tint        VARCHAR(20) NOT NULL DEFAULT 'blue',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS directory_listings (
  id              VARCHAR(24) PRIMARY KEY,
  slug            VARCHAR(100) NOT NULL UNIQUE,
  title           VARCHAR(120) NOT NULL,
  kind            VARCHAR(20) NOT NULL DEFAULT 'directory',
  status          VARCHAR(20) NOT NULL DEFAULT 'pending',
  category_id     VARCHAR(24) NULL,
  summary         VARCHAR(240) NOT NULL DEFAULT '',
  -- VARCHAR, not TEXT: sqlx `Any` cannot read TEXT back from MySQL.
  description     VARCHAR(5000) NOT NULL DEFAULT '',
  image           VARCHAR(500) NOT NULL DEFAULT '',
  website         VARCHAR(500) NOT NULL DEFAULT '',
  email           VARCHAR(191) NOT NULL DEFAULT '',
  phone           VARCHAR(40) NOT NULL DEFAULT '',
  address         VARCHAR(120) NOT NULL DEFAULT '',
  location        VARCHAR(80) NOT NULL DEFAULT '',
  price_cents     BIGINT NOT NULL DEFAULT 0,
  price_type      VARCHAR(20) NOT NULL DEFAULT 'none',
  keywords        VARCHAR(200) NOT NULL DEFAULT '',
  featured        SMALLINT NOT NULL DEFAULT 0,
  submitter_name  VARCHAR(80) NOT NULL DEFAULT '',
  submitter_email VARCHAR(191) NOT NULL DEFAULT '',
  member_id       VARCHAR(24) NULL,
  reject_reason   VARCHAR(300) NOT NULL DEFAULT '',
  views           BIGINT NOT NULL DEFAULT 0,
  contact_clicks  BIGINT NOT NULL DEFAULT 0,
  expires_at      VARCHAR(32) NULL,
  published_at    VARCHAR(32) NULL,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL,
  INDEX directory_listings_status_idx (status, published_at),
  INDEX directory_listings_category_idx (category_id),
  INDEX directory_listings_submitter_idx (submitter_email, created_at)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'directory','directory_enabled','boolean','false',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'directory','directory_title','string','',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'directory','directory_intro','string','',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'directory','directory_submissions','boolean','false',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'directory','directory_members_only','boolean','false',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'directory','directory_moderate','boolean','true',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'directory','directory_classified_days','number','30',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'directory','directory_per_page','number','24',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'directory','directory_show_contact','boolean','true',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'directory','directory_currency','string','USD',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0030 builder 2746
-- ============================================================================
-- 0030_builder.sql — Tools → Page Builder & Visual Editor
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0030_builder.sql; see there for the why.
-- `data` and `html` are MEDIUMTEXT (a layout outgrows any VARCHAR) and are
-- read through ghost_db::types::Text, which takes MySQL's blob form.
CREATE TABLE IF NOT EXISTS builder_layouts (
  post_id     VARCHAR(191) PRIMARY KEY,
  data        MEDIUMTEXT NOT NULL,
  html        MEDIUMTEXT NOT NULL,
  active      SMALLINT NOT NULL DEFAULT 1,
  updated_by  VARCHAR(24) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  CONSTRAINT builder_layouts_post_fk FOREIGN KEY (post_id) REFERENCES posts(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS builder_revisions (
  id          VARCHAR(24) PRIMARY KEY,
  post_id     VARCHAR(191) NOT NULL,
  data        MEDIUMTEXT NOT NULL,
  created_by  VARCHAR(24) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  CONSTRAINT builder_revisions_post_fk FOREIGN KEY (post_id) REFERENCES posts(id) ON DELETE CASCADE
);
CREATE INDEX builder_revisions_post_idx ON builder_revisions (post_id, created_at);

CREATE TABLE IF NOT EXISTS builder_templates (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  kind        VARCHAR(16) NOT NULL DEFAULT 'section',
  data        MEDIUMTEXT NOT NULL,
  created_by  VARCHAR(24) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'builder','builder_enabled','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_post_types','all','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_who','everyone','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_container_width','1140','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_section_space','80','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_radius','8','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_palette',',#7c4dff,#15171a,#6b7280,#f5f5f7,#ffffff','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_heading_font','theme','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_animations','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0031 builder_theme 1901
-- ============================================================================
-- 0031_builder_theme.sql — Page Builder: Theme Builder, global widgets, kit
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0031_builder_theme.sql; see there.
-- `options` is VARCHAR (read as a plain string); `html` is MEDIUMTEXT, read
-- through ghost_db::types::Text, and nullable because MySQL gives a
-- MEDIUMTEXT no literal default.
ALTER TABLE builder_templates ADD COLUMN options VARCHAR(4000) NOT NULL DEFAULT '{}';
ALTER TABLE builder_templates ADD COLUMN active SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE builder_templates ADD COLUMN html MEDIUMTEXT NULL;
CREATE INDEX builder_templates_kind_idx ON builder_templates (kind, active);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'builder','builder_body_font','theme','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_google_fonts','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_custom_font_name','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_custom_font_url','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_theme_header_selector','#gh-head, .gh-head, .site-header, body > header, body > nav','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_theme_footer_selector','.gh-foot, .gh-footer, .site-footer, body > footer','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_maintenance','off','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'builder','builder_maintenance_page','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0032 ecom 12806
-- ============================================================================
-- 0032_ecom.sql — Tools → E-commerce & Online Stores
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0032_ecom.sql. VARCHAR, not TEXT, for
-- anything read back (sqlx `Any`); flags are SMALLINT; money is BIGINT.
--
-- The store: a catalogue, the people who buy from it and what they bought.
--
-- `ecom_products` — one product. Its description is edited in Koenig, so the
--   Lexical document is kept (to reopen) beside the HTML it renders to (to
--   show). `options` is JSON: up to three `{name, values[]}`; `images` is a
--   JSON array of URLs, the first one the product's main image; `tags` is a
--   comma-separated list.
--   status   active | draft | archived — only active is on the storefront
--
-- `ecom_variants` — what is actually sold. Every product has at least one;
--   a product without options has exactly one, titled "Default Title".
--   Money is integer minor units (cents). `inventory` only means anything
--   when `track_inventory` is on.
--
-- `ecom_collections` + `ecom_collection_products` — groupings. A manual
--   collection lists its products; a smart one (`kind = 'smart'`) holds
--   every product matching `rules` (JSON), and the join table is unused.
--
-- `ecom_customers` — keyed on email. Linked to a member when one exists.
--   Totals are computed from orders, never stored, so they cannot drift.
--
-- `ecom_orders` + `ecom_order_items` + `ecom_order_events` — an order is a
--   frozen copy: titles, prices and addresses are copied in at checkout, so
--   editing or deleting a product never rewrites history. The events table
--   is the order's timeline.
--   financial_status   pending | paid | partially_refunded | refunded | voided
--   fulfillment_status unfulfilled | fulfilled
--   status             open | archived | cancelled
--
-- `ecom_discounts` — codes. kind percent (value = whole percent) | fixed
--   (value = cents) | free_shipping.
--
-- `ecom_shipping_rates` — what checkout offers, filtered by country and by
--   the order's subtotal.
--
-- `ecom_carts` — a visitor's cart, keyed by the random token in its cookie.
--   One with an email and no order after an hour is an abandoned checkout.
--
-- The settings ship with the storefront OFF: installing this adds no page
-- to the site.
CREATE TABLE IF NOT EXISTS ecom_products (
  id                  VARCHAR(24) PRIMARY KEY,
  handle              VARCHAR(120) NOT NULL UNIQUE,
  title               VARCHAR(255) NOT NULL,
  status              VARCHAR(20) NOT NULL DEFAULT 'draft',
  description_lexical MEDIUMTEXT NOT NULL,
  description_html    MEDIUMTEXT NOT NULL,
  excerpt             VARCHAR(500) NOT NULL DEFAULT '',
  vendor              VARCHAR(120) NOT NULL DEFAULT '',
  product_type        VARCHAR(120) NOT NULL DEFAULT '',
  tags                VARCHAR(500) NOT NULL DEFAULT '',
  images              VARCHAR(4000) NOT NULL DEFAULT '[]',
  options             VARCHAR(3000) NOT NULL DEFAULT '[]',
  seo_title           VARCHAR(120) NOT NULL DEFAULT '',
  seo_description     VARCHAR(320) NOT NULL DEFAULT '',
  requires_shipping   SMALLINT NOT NULL DEFAULT 1,
  taxable             SMALLINT NOT NULL DEFAULT 1,
  featured            SMALLINT NOT NULL DEFAULT 0,
  published_at        VARCHAR(32) NULL,
  created_at          VARCHAR(32) NOT NULL,
  updated_at          VARCHAR(32) NOT NULL,
  INDEX ecom_products_status_idx (status, published_at)
);

CREATE TABLE IF NOT EXISTS ecom_variants (
  id               VARCHAR(24) PRIMARY KEY,
  product_id       VARCHAR(24) NOT NULL,
  title            VARCHAR(255) NOT NULL DEFAULT 'Default Title',
  option1          VARCHAR(80) NOT NULL DEFAULT '',
  option2          VARCHAR(80) NOT NULL DEFAULT '',
  option3          VARCHAR(80) NOT NULL DEFAULT '',
  sku              VARCHAR(80) NOT NULL DEFAULT '',
  barcode          VARCHAR(80) NOT NULL DEFAULT '',
  price_cents      BIGINT NOT NULL DEFAULT 0,
  compare_at_cents BIGINT NOT NULL DEFAULT 0,
  cost_cents       BIGINT NOT NULL DEFAULT 0,
  track_inventory  SMALLINT NOT NULL DEFAULT 1,
  inventory        BIGINT NOT NULL DEFAULT 0,
  allow_backorder  SMALLINT NOT NULL DEFAULT 0,
  weight_grams     BIGINT NOT NULL DEFAULT 0,
  image            VARCHAR(500) NOT NULL DEFAULT '',
  position         INT NOT NULL DEFAULT 0,
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL,
  INDEX ecom_variants_product_idx (product_id, position)
);

CREATE TABLE IF NOT EXISTS ecom_collections (
  id              VARCHAR(24) PRIMARY KEY,
  handle          VARCHAR(120) NOT NULL UNIQUE,
  title           VARCHAR(255) NOT NULL,
  description     VARCHAR(2000) NOT NULL DEFAULT '',
  image           VARCHAR(500) NOT NULL DEFAULT '',
  kind            VARCHAR(20) NOT NULL DEFAULT 'manual',
  rules           VARCHAR(2000) NOT NULL DEFAULT '[]',
  match_all       SMALLINT NOT NULL DEFAULT 1,
  sort            VARCHAR(20) NOT NULL DEFAULT 'manual',
  published       SMALLINT NOT NULL DEFAULT 1,
  seo_title       VARCHAR(120) NOT NULL DEFAULT '',
  seo_description VARCHAR(320) NOT NULL DEFAULT '',
  position        INT NOT NULL DEFAULT 0,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ecom_collection_products (
  collection_id VARCHAR(24) NOT NULL,
  product_id    VARCHAR(24) NOT NULL,
  position      INT NOT NULL DEFAULT 0,
  PRIMARY KEY (collection_id, product_id),
  INDEX ecom_collection_products_product_idx (product_id)
);

CREATE TABLE IF NOT EXISTS ecom_customers (
  id                VARCHAR(24) PRIMARY KEY,
  email             VARCHAR(191) NOT NULL UNIQUE,
  first_name        VARCHAR(80) NOT NULL DEFAULT '',
  last_name         VARCHAR(80) NOT NULL DEFAULT '',
  phone             VARCHAR(40) NOT NULL DEFAULT '',
  accepts_marketing SMALLINT NOT NULL DEFAULT 0,
  note              VARCHAR(2000) NOT NULL DEFAULT '',
  tags              VARCHAR(500) NOT NULL DEFAULT '',
  address           VARCHAR(1500) NOT NULL DEFAULT '{}',
  member_id         VARCHAR(24) NULL,
  created_at        VARCHAR(32) NOT NULL,
  updated_at        VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ecom_orders (
  id                 VARCHAR(24) PRIMARY KEY,
  number             BIGINT NOT NULL UNIQUE,
  token              VARCHAR(64) NOT NULL UNIQUE,
  customer_id        VARCHAR(24) NULL,
  email              VARCHAR(191) NOT NULL DEFAULT '',
  phone              VARCHAR(40) NOT NULL DEFAULT '',
  status             VARCHAR(20) NOT NULL DEFAULT 'open',
  financial_status   VARCHAR(24) NOT NULL DEFAULT 'pending',
  fulfillment_status VARCHAR(24) NOT NULL DEFAULT 'unfulfilled',
  currency           VARCHAR(8) NOT NULL DEFAULT 'USD',
  subtotal_cents     BIGINT NOT NULL DEFAULT 0,
  discount_cents     BIGINT NOT NULL DEFAULT 0,
  shipping_cents     BIGINT NOT NULL DEFAULT 0,
  tax_cents          BIGINT NOT NULL DEFAULT 0,
  total_cents        BIGINT NOT NULL DEFAULT 0,
  refunded_cents     BIGINT NOT NULL DEFAULT 0,
  tax_included       SMALLINT NOT NULL DEFAULT 0,
  discount_code      VARCHAR(60) NOT NULL DEFAULT '',
  shipping_method    VARCHAR(120) NOT NULL DEFAULT '',
  shipping_address   VARCHAR(1500) NOT NULL DEFAULT '{}',
  payment_method     VARCHAR(20) NOT NULL DEFAULT 'manual',
  payment_ref        VARCHAR(255) NOT NULL DEFAULT '',
  note               VARCHAR(1000) NOT NULL DEFAULT '',
  staff_note         VARCHAR(2000) NOT NULL DEFAULT '',
  tracking_company   VARCHAR(80) NOT NULL DEFAULT '',
  tracking_number    VARCHAR(120) NOT NULL DEFAULT '',
  tracking_url       VARCHAR(500) NOT NULL DEFAULT '',
  source             VARCHAR(20) NOT NULL DEFAULT 'web',
  restocked          SMALLINT NOT NULL DEFAULT 0,
  paid_at            VARCHAR(32) NULL,
  fulfilled_at       VARCHAR(32) NULL,
  cancelled_at       VARCHAR(32) NULL,
  created_at         VARCHAR(32) NOT NULL,
  updated_at         VARCHAR(32) NOT NULL,
  INDEX ecom_orders_created_idx (created_at),
  INDEX ecom_orders_customer_idx (customer_id),
  INDEX ecom_orders_email_idx (email)
);

CREATE TABLE IF NOT EXISTS ecom_order_items (
  id            VARCHAR(24) PRIMARY KEY,
  order_id      VARCHAR(24) NOT NULL,
  product_id    VARCHAR(24) NULL,
  variant_id    VARCHAR(24) NULL,
  title         VARCHAR(255) NOT NULL,
  variant_title VARCHAR(255) NOT NULL DEFAULT '',
  sku           VARCHAR(80) NOT NULL DEFAULT '',
  image         VARCHAR(500) NOT NULL DEFAULT '',
  unit_cents    BIGINT NOT NULL DEFAULT 0,
  quantity      BIGINT NOT NULL DEFAULT 1,
  total_cents   BIGINT NOT NULL DEFAULT 0,
  requires_shipping SMALLINT NOT NULL DEFAULT 1,
  position      INT NOT NULL DEFAULT 0,
  INDEX ecom_order_items_order_idx (order_id, position),
  INDEX ecom_order_items_product_idx (product_id)
);

CREATE TABLE IF NOT EXISTS ecom_order_events (
  id         VARCHAR(24) PRIMARY KEY,
  order_id   VARCHAR(24) NOT NULL,
  kind       VARCHAR(30) NOT NULL,
  message    VARCHAR(1000) NOT NULL,
  actor      VARCHAR(120) NOT NULL DEFAULT '',
  created_at VARCHAR(32) NOT NULL,
  INDEX ecom_order_events_order_idx (order_id, created_at)
);

CREATE TABLE IF NOT EXISTS ecom_discounts (
  id                 VARCHAR(24) PRIMARY KEY,
  code               VARCHAR(60) NOT NULL UNIQUE,
  kind               VARCHAR(20) NOT NULL DEFAULT 'percent',
  value              BIGINT NOT NULL DEFAULT 0,
  min_subtotal_cents BIGINT NOT NULL DEFAULT 0,
  usage_limit        BIGINT NOT NULL DEFAULT 0,
  once_per_customer  SMALLINT NOT NULL DEFAULT 0,
  used_count         BIGINT NOT NULL DEFAULT 0,
  active             SMALLINT NOT NULL DEFAULT 1,
  starts_at          VARCHAR(32) NULL,
  ends_at            VARCHAR(32) NULL,
  created_at         VARCHAR(32) NOT NULL,
  updated_at         VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ecom_shipping_rates (
  id                 VARCHAR(24) PRIMARY KEY,
  name               VARCHAR(120) NOT NULL,
  price_cents        BIGINT NOT NULL DEFAULT 0,
  min_subtotal_cents BIGINT NOT NULL DEFAULT 0,
  max_subtotal_cents BIGINT NOT NULL DEFAULT 0,
  countries          VARCHAR(1000) NOT NULL DEFAULT '',
  position           INT NOT NULL DEFAULT 0,
  created_at         VARCHAR(32) NOT NULL,
  updated_at         VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ecom_carts (
  id            VARCHAR(64) PRIMARY KEY,
  email         VARCHAR(191) NOT NULL DEFAULT '',
  items         VARCHAR(8000) NOT NULL DEFAULT '[]',
  discount_code VARCHAR(60) NOT NULL DEFAULT '',
  order_id      VARCHAR(24) NULL,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX ecom_carts_updated_idx (updated_at)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_store_name','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_currency','USD','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_tax_rate','0','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_tax_included','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_tax_shipping','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_pay_manual','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_pay_bank','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_bank_details','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_pay_stripe','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_per_page','24','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_low_stock','5','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_send_receipts','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_countries','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_require_phone','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_policy_refund','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_policy_shipping','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0033 ecom_downloads 2015
-- ============================================================================
-- 0033_ecom_downloads.sql — Tools → E-commerce: digital downloads
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0033_ecom_downloads.sql (see there).
CREATE TABLE IF NOT EXISTS ecom_files (
  id           VARCHAR(24) PRIMARY KEY,
  product_id   VARCHAR(24) NOT NULL,
  name         VARCHAR(200) NOT NULL,
  filename     VARCHAR(200) NOT NULL,
  `stored`     VARCHAR(24) NOT NULL,
  size_bytes   BIGINT NOT NULL DEFAULT 0,
  content_type VARCHAR(120) NOT NULL DEFAULT 'application/octet-stream',
  position     INT NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  INDEX ecom_files_product_idx (product_id, position)
);

ALTER TABLE ecom_products ADD COLUMN download_limit BIGINT NOT NULL DEFAULT 0;
ALTER TABLE ecom_products ADD COLUMN download_days BIGINT NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS ecom_downloads (
  id               VARCHAR(24) PRIMARY KEY,
  order_id         VARCHAR(24) NOT NULL,
  order_item_id    VARCHAR(24) NOT NULL UNIQUE,
  product_id       VARCHAR(24) NOT NULL,
  title            VARCHAR(255) NOT NULL,
  email            VARCHAR(191) NOT NULL,
  member_id        VARCHAR(24) NULL,
  download_count   BIGINT NOT NULL DEFAULT 0,
  download_limit   BIGINT NOT NULL DEFAULT 0,
  expires_at       VARCHAR(32) NULL,
  revoked          SMALLINT NOT NULL DEFAULT 0,
  last_download_at VARCHAR(32) NULL,
  created_at       VARCHAR(32) NOT NULL,
  INDEX ecom_downloads_email_idx (email, created_at),
  INDEX ecom_downloads_order_idx (order_id)
);

CREATE TABLE IF NOT EXISTS ecom_download_log (
  id         VARCHAR(24) PRIMARY KEY,
  grant_id   VARCHAR(24) NOT NULL,
  file_id    VARCHAR(24) NOT NULL,
  member_id  VARCHAR(24) NULL,
  ip         VARCHAR(64) NOT NULL DEFAULT '',
  user_agent VARCHAR(300) NOT NULL DEFAULT '',
  created_at VARCHAR(32) NOT NULL,
  INDEX ecom_download_log_grant_idx (grant_id, created_at)
);

-- legacy: 0034 ecom_paths 387
-- 0034_ecom_paths.sql — MySQL twin of migrations/sqlite/0034_ecom_paths.sql.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_base_path','shop','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_product_path','shop/products','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0035 repair_search_settings 1470
-- 0024 inserted the setting type into value and the default into type.
-- Match the malformed seed rows exactly so saved preferences are preserved.
UPDATE settings
SET value = type,
    type = CASE
        WHEN `key` IN ('search_include_pages', 'search_include_members', 'search_full_text',
                       'search_show_authors', 'search_show_tags', 'search_shortcut', 'search_log')
            THEN 'boolean'
        WHEN `key` IN ('search_weight_title', 'search_weight_excerpt', 'search_weight_tags',
                       'search_weight_body', 'search_limit')
            THEN 'number'
        ELSE 'string'
    END
WHERE `group` = 'search'
  AND (`key`, value, type) IN (
      ('search_engine', 'string', 'sodo'),
      ('search_include_pages', 'boolean', 'false'),
      ('search_include_members', 'boolean', 'true'),
      ('search_exclude_tags', 'string', ''),
      ('search_full_text', 'boolean', 'false'),
      ('search_show_authors', 'boolean', 'true'),
      ('search_show_tags', 'boolean', 'true'),
      ('search_weight_title', 'number', '8'),
      ('search_weight_excerpt', 'number', '4'),
      ('search_weight_tags', 'number', '3'),
      ('search_weight_body', 'number', '1'),
      ('search_order', 'string', 'relevance'),
      ('search_limit', 'number', '20'),
      ('search_synonyms', 'string', ''),
      ('search_placeholder', 'string', ''),
      ('search_shortcut', 'boolean', 'true'),
      ('search_log', 'boolean', 'true')
  );

-- legacy: 0036 repair_caching_directory_settings 1721
-- Repair only the reversed seed rows from 0028 and 0029. Leave correctly
-- stored site settings and all directory content intact.
UPDATE settings
SET value = type,
    type = CASE
        WHEN `key` IN ('directory_classified_days', 'directory_per_page', 'cache_ttl', 'cache_max_pages', 'cache_browser_ttl', 'cache_cdn_ttl')
            THEN 'number'
        WHEN `key` IN ('directory_enabled', 'directory_submissions', 'directory_members_only', 'directory_moderate', 'directory_show_contact', 'cache_pages', 'cache_etag', 'cache_gzip', 'perf_lazy_images', 'cache_cdn_auto_purge')
            THEN 'boolean'
        ELSE 'string'
    END
WHERE `group` IN ('caching', 'directory')
  AND (`key`, value, type) IN (
      ('directory_enabled', 'boolean', 'false'),
      ('directory_title', 'string', ''),
      ('directory_intro', 'string', ''),
      ('directory_submissions', 'boolean', 'false'),
      ('directory_members_only', 'boolean', 'false'),
      ('directory_moderate', 'boolean', 'true'),
      ('directory_classified_days', 'number', '30'),
      ('directory_per_page', 'number', '24'),
      ('directory_show_contact', 'boolean', 'true'),
      ('directory_currency', 'string', 'USD'),
      ('cache_pages', 'boolean', 'false'),
      ('cache_ttl', 'number', '300'),
      ('cache_max_pages', 'number', '500'),
      ('cache_exclude', 'string', ''),
      ('cache_browser_ttl', 'number', '0'),
      ('cache_cdn_ttl', 'number', '0'),
      ('cache_etag', 'boolean', 'false'),
      ('cache_gzip', 'boolean', 'false'),
      ('perf_lazy_images', 'boolean', 'false'),
      ('perf_speculation', 'string', 'off'),
      ('perf_preconnect', 'string', ''),
      ('cache_cdn_auto_purge', 'boolean', 'false')
  );

-- legacy: 0037 directory_paths 395
-- Keep existing directory URLs as the defaults for new and upgraded sites.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'directory','directory_base_path','directory','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'directory','directory_listing_path','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0038 ecom_page_size_default 188
-- Replace the original seed value and preserve page sizes saved by merchants.
UPDATE settings SET value = '10'
WHERE `key` = 'ecom_per_page' AND value = '24' AND created_at = updated_at;

-- legacy: 0039 directory_page_size_default 189
-- Replace the original seed value and preserve page sizes saved by staff.
UPDATE settings SET value = '10'
WHERE `key` = 'directory_per_page' AND value = '24' AND created_at = updated_at;

-- legacy: 0040 payment_providers 1489
CREATE TABLE IF NOT EXISTS ecom_payment_products (
    product_id VARCHAR(24) PRIMARY KEY NOT NULL,
    polar_product VARCHAR(191) NOT NULL DEFAULT '',
    gumroad_product VARCHAR(191) NOT NULL DEFAULT '',
    FOREIGN KEY (product_id) REFERENCES ecom_products(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS ecom_hosted_payments (
    order_id VARCHAR(24) PRIMARY KEY NOT NULL,
    provider VARCHAR(12) NOT NULL,
    product_id VARCHAR(191) NOT NULL,
    checkout_id VARCHAR(191) NOT NULL DEFAULT '',
    checkout_url VARCHAR(2083) NOT NULL DEFAULT '',
    receipt_id VARCHAR(191) NULL,
    UNIQUE(provider, receipt_id),
    FOREIGN KEY (order_id) REFERENCES ecom_orders(id) ON DELETE CASCADE
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'payments','payments_polar_api_key','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'payments','payments_polar_webhook_secret','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'payments','payments_polar_sandbox','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'payments','payments_polar_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'payments','payments_gumroad_api_key','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'payments','payments_gumroad_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0041 admin_address 301
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'core','admin_path','vuuut','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'core','admin_default_redirect','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0042 ecom_product_links 555
-- ============================================================================
-- 0042_ecom_product_links.sql — Tools → E-commerce: a product's outside links
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0042_ecom_product_links.sql (see there).
-- VARCHAR, not TEXT: the Any driver cannot read TEXT back on MySQL.
ALTER TABLE ecom_products ADD COLUMN demo_url VARCHAR(500) NOT NULL DEFAULT '';
ALTER TABLE ecom_products ADD COLUMN purchase_url VARCHAR(500) NOT NULL DEFAULT '';

-- legacy: 0043 dummies 987
-- ============================================================================
-- 0043_dummies.sql — Tools → Dummy content: what it generated
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0043_dummies.sql (see there).
-- VARCHAR, not TEXT: the Any driver cannot read TEXT back on MySQL.
CREATE TABLE IF NOT EXISTS dummy_batches (
  id          VARCHAR(24) PRIMARY KEY,
  label       VARCHAR(20) NOT NULL,
  summary     VARCHAR(300) NOT NULL,
  created_by  VARCHAR(24) NULL,
  created_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS dummy_items (
  id          VARCHAR(24) PRIMARY KEY,
  batch_id    VARCHAR(24) NOT NULL,
  kind        VARCHAR(20) NOT NULL,
  item_id     VARCHAR(600) NOT NULL,
  fingerprint VARCHAR(191) NOT NULL,
  created_at  VARCHAR(32) NOT NULL
);
CREATE INDEX dummy_items_batch_idx ON dummy_items (batch_id);
CREATE INDEX dummy_items_kind_idx ON dummy_items (kind, item_id(191));

-- legacy: 0044 directory_rich_listings 2335
-- ============================================================================
-- 0044_directory_rich_listings.sql — Tools → Directory: real listings
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0044_directory_rich_listings.sql (see there).
-- The editor's Lexical and HTML, the gallery, hours and socials are
-- MEDIUMTEXT like ecom_products' description (they do not count toward the
-- row size); everything else is VARCHAR. MEDIUMTEXT cannot take a DEFAULT,
-- so those columns are nullable and the repo reads them through COALESCE.
ALTER TABLE directory_listings ADD COLUMN description_lexical MEDIUMTEXT NULL;
ALTER TABLE directory_listings ADD COLUMN description_html MEDIUMTEXT NULL;
ALTER TABLE directory_listings ADD COLUMN logo VARCHAR(500) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN gallery MEDIUMTEXT NULL;
ALTER TABLE directory_listings ADD COLUMN region VARCHAR(80) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN postal_code VARCHAR(20) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN country VARCHAR(80) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN latitude VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN longitude VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN booking_url VARCHAR(500) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN video_url VARCHAR(500) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN hours MEDIUMTEXT NULL;
ALTER TABLE directory_listings ADD COLUMN hours_note VARCHAR(160) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN price_level SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE directory_listings ADD COLUMN amenities VARCHAR(1000) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN payments VARCHAR(300) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN socials MEDIUMTEXT NULL;
ALTER TABLE directory_listings ADD COLUMN established VARCHAR(10) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN seo_title VARCHAR(70) NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN seo_description VARCHAR(320) NOT NULL DEFAULT '';
ALTER TABLE directory_categories ADD COLUMN image VARCHAR(500) NOT NULL DEFAULT '';

-- legacy: 0045 lms 9020
-- ============================================================================
-- 0045_lms.sql — Tools → LMS & Online Courses
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0045_lms.sql (see there for every column).
-- Long text — the editor's Lexical and HTML, line lists, quiz options and
-- answers, assignment bodies — is MEDIUMTEXT, nullable because MEDIUMTEXT
-- cannot take a DEFAULT; the repo reads those columns through COALESCE.
CREATE TABLE IF NOT EXISTS lms_categories (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(80) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  description VARCHAR(300) NOT NULL DEFAULT '',
  tint        VARCHAR(20) NOT NULL DEFAULT 'blue',
  image       VARCHAR(500) NOT NULL DEFAULT '',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS lms_courses (
  id                  VARCHAR(24) PRIMARY KEY,
  slug                VARCHAR(100) NOT NULL UNIQUE,
  title               VARCHAR(160) NOT NULL,
  subtitle            VARCHAR(240) NOT NULL DEFAULT '',
  description         MEDIUMTEXT NULL,
  description_lexical MEDIUMTEXT NULL,
  description_html    MEDIUMTEXT NULL,
  image               VARCHAR(500) NOT NULL DEFAULT '',
  intro_video         VARCHAR(500) NOT NULL DEFAULT '',
  category_id         VARCHAR(24) NULL,
  instructor_id       VARCHAR(24) NULL,
  level               VARCHAR(20) NOT NULL DEFAULT 'all',
  language            VARCHAR(40) NOT NULL DEFAULT '',
  duration_minutes    INT NOT NULL DEFAULT 0,
  status              VARCHAR(20) NOT NULL DEFAULT 'draft',
  access              VARCHAR(20) NOT NULL DEFAULT 'free',
  price_cents         BIGINT NOT NULL DEFAULT 0,
  compare_cents       BIGINT NOT NULL DEFAULT 0,
  product_id          VARCHAR(24) NULL,
  tier_ids            VARCHAR(500) NOT NULL DEFAULT '',
  outcomes            MEDIUMTEXT NULL,
  requirements        MEDIUMTEXT NULL,
  audience            MEDIUMTEXT NULL,
  keywords            VARCHAR(200) NOT NULL DEFAULT '',
  featured            SMALLINT NOT NULL DEFAULT 0,
  sequential          SMALLINT NOT NULL DEFAULT 0,
  certificate         SMALLINT NOT NULL DEFAULT 1,
  capacity            INT NOT NULL DEFAULT 0,
  access_days         INT NOT NULL DEFAULT 0,
  opens_at            VARCHAR(32) NULL,
  closes_at           VARCHAR(32) NULL,
  seo_title           VARCHAR(70) NOT NULL DEFAULT '',
  seo_description     VARCHAR(320) NOT NULL DEFAULT '',
  views               BIGINT NOT NULL DEFAULT 0,
  sort_order          INT NOT NULL DEFAULT 0,
  published_at        VARCHAR(32) NULL,
  created_at          VARCHAR(32) NOT NULL,
  updated_at          VARCHAR(32) NOT NULL,
  INDEX lms_courses_status_idx (status, published_at),
  INDEX lms_courses_category_idx (category_id),
  INDEX lms_courses_product_idx (product_id)
);

CREATE TABLE IF NOT EXISTS lms_sections (
  id          VARCHAR(24) PRIMARY KEY,
  course_id   VARCHAR(24) NOT NULL,
  title       VARCHAR(160) NOT NULL,
  summary     VARCHAR(300) NOT NULL DEFAULT '',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX lms_sections_course_idx (course_id, sort_order)
);

CREATE TABLE IF NOT EXISTS lms_lessons (
  id               VARCHAR(24) PRIMARY KEY,
  course_id        VARCHAR(24) NOT NULL,
  section_id       VARCHAR(24) NULL,
  slug             VARCHAR(100) NOT NULL,
  title            VARCHAR(160) NOT NULL,
  kind             VARCHAR(20) NOT NULL DEFAULT 'lesson',
  status           VARCHAR(20) NOT NULL DEFAULT 'published',
  summary          VARCHAR(300) NOT NULL DEFAULT '',
  content_lexical  MEDIUMTEXT NULL,
  content_html     MEDIUMTEXT NULL,
  video_url        VARCHAR(500) NOT NULL DEFAULT '',
  duration_minutes INT NOT NULL DEFAULT 0,
  preview          SMALLINT NOT NULL DEFAULT 0,
  drip_days        INT NOT NULL DEFAULT 0,
  attachments      MEDIUMTEXT NULL,
  pass_mark        INT NOT NULL DEFAULT 70,
  attempts         INT NOT NULL DEFAULT 0,
  time_limit       INT NOT NULL DEFAULT 0,
  shuffle          SMALLINT NOT NULL DEFAULT 0,
  reveal           SMALLINT NOT NULL DEFAULT 1,
  points           INT NOT NULL DEFAULT 100,
  sort_order       INT NOT NULL DEFAULT 0,
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL,
  UNIQUE KEY lms_lessons_slug_uq (course_id, slug),
  INDEX lms_lessons_section_idx (section_id, sort_order)
);

CREATE TABLE IF NOT EXISTS lms_questions (
  id          VARCHAR(24) PRIMARY KEY,
  lesson_id   VARCHAR(24) NOT NULL,
  kind        VARCHAR(20) NOT NULL DEFAULT 'single',
  prompt      VARCHAR(1000) NOT NULL,
  options     MEDIUMTEXT NULL,
  answer      VARCHAR(300) NOT NULL DEFAULT '',
  explanation VARCHAR(1000) NOT NULL DEFAULT '',
  points      INT NOT NULL DEFAULT 1,
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX lms_questions_lesson_idx (lesson_id, sort_order)
);

CREATE TABLE IF NOT EXISTS lms_enrollments (
  id               VARCHAR(24) PRIMARY KEY,
  course_id        VARCHAR(24) NOT NULL,
  member_id        VARCHAR(24) NOT NULL,
  status           VARCHAR(20) NOT NULL DEFAULT 'active',
  source           VARCHAR(20) NOT NULL DEFAULT 'free',
  order_id         VARCHAR(24) NULL,
  progress         INT NOT NULL DEFAULT 0,
  last_lesson_id   VARCHAR(24) NULL,
  certificate_code VARCHAR(40) NULL,
  enrolled_at      VARCHAR(32) NOT NULL,
  completed_at     VARCHAR(32) NULL,
  expires_at       VARCHAR(32) NULL,
  last_active_at   VARCHAR(32) NULL,
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL,
  UNIQUE KEY lms_enrollments_uq (course_id, member_id),
  INDEX lms_enrollments_member_idx (member_id),
  INDEX lms_enrollments_cert_idx (certificate_code)
);

CREATE TABLE IF NOT EXISTS lms_progress (
  id            VARCHAR(24) PRIMARY KEY,
  enrollment_id VARCHAR(24) NOT NULL,
  lesson_id     VARCHAR(24) NOT NULL,
  completed_at  VARCHAR(32) NOT NULL,
  UNIQUE KEY lms_progress_uq (enrollment_id, lesson_id)
);

CREATE TABLE IF NOT EXISTS lms_attempts (
  id            VARCHAR(24) PRIMARY KEY,
  enrollment_id VARCHAR(24) NOT NULL,
  lesson_id     VARCHAR(24) NOT NULL,
  score         INT NOT NULL DEFAULT 0,
  points        INT NOT NULL DEFAULT 0,
  max_points    INT NOT NULL DEFAULT 0,
  passed        SMALLINT NOT NULL DEFAULT 0,
  answers       MEDIUMTEXT NULL,
  started_at    VARCHAR(32) NULL,
  submitted_at  VARCHAR(32) NOT NULL,
  INDEX lms_attempts_idx (enrollment_id, lesson_id)
);

CREATE TABLE IF NOT EXISTS lms_submissions (
  id            VARCHAR(24) PRIMARY KEY,
  enrollment_id VARCHAR(24) NOT NULL,
  lesson_id     VARCHAR(24) NOT NULL,
  body          MEDIUMTEXT NULL,
  link          VARCHAR(500) NOT NULL DEFAULT '',
  status        VARCHAR(20) NOT NULL DEFAULT 'submitted',
  grade         INT NOT NULL DEFAULT 0,
  feedback      VARCHAR(2000) NOT NULL DEFAULT '',
  submitted_at  VARCHAR(32) NOT NULL,
  reviewed_at   VARCHAR(32) NULL,
  reviewed_by   VARCHAR(24) NULL,
  UNIQUE KEY lms_submissions_uq (enrollment_id, lesson_id),
  INDEX lms_submissions_status_idx (status, submitted_at)
);

CREATE TABLE IF NOT EXISTS lms_reviews (
  id          VARCHAR(24) PRIMARY KEY,
  course_id   VARCHAR(24) NOT NULL,
  member_id   VARCHAR(24) NOT NULL,
  rating      INT NOT NULL DEFAULT 5,
  title       VARCHAR(120) NOT NULL DEFAULT '',
  body        VARCHAR(2000) NOT NULL DEFAULT '',
  status      VARCHAR(20) NOT NULL DEFAULT 'published',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  UNIQUE KEY lms_reviews_uq (course_id, member_id),
  INDEX lms_reviews_course_idx (course_id, status)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'lms','lms_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'lms','lms_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'lms','lms_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'lms','lms_base_path','courses','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'lms','lms_per_page','12','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'lms','lms_currency','USD','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'lms','lms_reviews','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'lms','lms_moderate_reviews','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'lms','lms_certificates','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'lms','lms_certificate_signer','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'lms','lms_show_students','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0046 booking 6648
-- ============================================================================
-- 0046_booking.sql — Tools → Booking & Appointment Scheduling
-- ============================================================================
--
-- MySQL twin of migrations/sqlite/0046_booking.sql (see there for every
-- column). Long text — the editor's Lexical and HTML, plain descriptions,
-- questions, answers, notes, a staff member's hours and bio — is MEDIUMTEXT,
-- nullable because MEDIUMTEXT cannot take a DEFAULT; the repo reads those
-- columns through COALESCE.
CREATE TABLE IF NOT EXISTS booking_categories (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(80) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  description VARCHAR(300) NOT NULL DEFAULT '',
  tint        VARCHAR(20) NOT NULL DEFAULT 'blue',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS booking_services (
  id                  VARCHAR(24) PRIMARY KEY,
  slug                VARCHAR(100) NOT NULL UNIQUE,
  name                VARCHAR(160) NOT NULL,
  category_id         VARCHAR(24) NULL,
  summary             VARCHAR(240) NOT NULL DEFAULT '',
  description         MEDIUMTEXT NULL,
  description_lexical MEDIUMTEXT NULL,
  description_html    MEDIUMTEXT NULL,
  image               VARCHAR(500) NOT NULL DEFAULT '',
  tint                VARCHAR(20) NOT NULL DEFAULT 'blue',
  duration_minutes    INT NOT NULL DEFAULT 60,
  buffer_before       INT NOT NULL DEFAULT 0,
  buffer_after        INT NOT NULL DEFAULT 0,
  slot_interval       INT NOT NULL DEFAULT 0,
  capacity            INT NOT NULL DEFAULT 1,
  price_cents         BIGINT NOT NULL DEFAULT 0,
  payment             VARCHAR(20) NOT NULL DEFAULT 'none',
  location_type       VARCHAR(20) NOT NULL DEFAULT 'in_person',
  location            VARCHAR(300) NOT NULL DEFAULT '',
  staff_mode          VARCHAR(20) NOT NULL DEFAULT 'any',
  approval            SMALLINT NOT NULL DEFAULT 0,
  min_notice          INT NOT NULL DEFAULT 120,
  max_advance         INT NOT NULL DEFAULT 60,
  external_url        VARCHAR(500) NOT NULL DEFAULT '',
  questions           MEDIUMTEXT NULL,
  status              VARCHAR(20) NOT NULL DEFAULT 'active',
  featured            SMALLINT NOT NULL DEFAULT 0,
  seo_title           VARCHAR(70) NOT NULL DEFAULT '',
  seo_description     VARCHAR(320) NOT NULL DEFAULT '',
  sort_order          INT NOT NULL DEFAULT 0,
  created_at          VARCHAR(32) NOT NULL,
  updated_at          VARCHAR(32) NOT NULL,
  INDEX booking_services_status_idx (status, sort_order)
);

CREATE TABLE IF NOT EXISTS booking_staff (
  id          VARCHAR(24) PRIMARY KEY,
  slug        VARCHAR(100) NOT NULL UNIQUE,
  name        VARCHAR(120) NOT NULL,
  title       VARCHAR(120) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  phone       VARCHAR(40) NOT NULL DEFAULT '',
  bio         MEDIUMTEXT NULL,
  photo       VARCHAR(500) NOT NULL DEFAULT '',
  tint        VARCHAR(20) NOT NULL DEFAULT 'blue',
  hours       MEDIUMTEXT NULL,
  status      VARCHAR(20) NOT NULL DEFAULT 'active',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS booking_service_staff (
  service_id  VARCHAR(24) NOT NULL,
  staff_id    VARCHAR(24) NOT NULL,
  PRIMARY KEY (service_id, staff_id)
);

CREATE TABLE IF NOT EXISTS booking_time_off (
  id          VARCHAR(24) PRIMARY KEY,
  staff_id    VARCHAR(24) NULL,
  starts_at   VARCHAR(32) NOT NULL,
  ends_at     VARCHAR(32) NOT NULL,
  reason      VARCHAR(200) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  INDEX booking_time_off_idx (starts_at, ends_at)
);

CREATE TABLE IF NOT EXISTS booking_bookings (
  id             VARCHAR(24) PRIMARY KEY,
  ref            VARCHAR(20) NOT NULL UNIQUE,
  token          VARCHAR(64) NOT NULL UNIQUE,
  service_id     VARCHAR(24) NOT NULL,
  staff_id       VARCHAR(24) NULL,
  starts_at      VARCHAR(32) NOT NULL,
  ends_at        VARCHAR(32) NOT NULL,
  seats          INT NOT NULL DEFAULT 1,
  status         VARCHAR(20) NOT NULL DEFAULT 'confirmed',
  name           VARCHAR(120) NOT NULL,
  email          VARCHAR(191) NOT NULL,
  phone          VARCHAR(40) NOT NULL DEFAULT '',
  notes          MEDIUMTEXT NULL,
  answers        MEDIUMTEXT NULL,
  timezone       VARCHAR(64) NOT NULL DEFAULT '',
  price_cents    BIGINT NOT NULL DEFAULT 0,
  payment_status VARCHAR(20) NOT NULL DEFAULT 'none',
  payment_ref    VARCHAR(120) NOT NULL DEFAULT '',
  member_id      VARCHAR(24) NULL,
  source         VARCHAR(20) NOT NULL DEFAULT 'site',
  cancel_reason  VARCHAR(300) NOT NULL DEFAULT '',
  internal_note  MEDIUMTEXT NULL,
  reminded_at    VARCHAR(32) NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL,
  INDEX booking_bookings_time_idx (starts_at, status),
  INDEX booking_bookings_staff_idx (staff_id, starts_at),
  INDEX booking_bookings_email_idx (email)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'booking','booking_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_base_path','book','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_timezone','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_hours','{"mon":"09:00-17:00","tue":"09:00-17:00","wed":"09:00-17:00","thu":"09:00-17:00","fri":"09:00-17:00","sat":"closed","sun":"closed"}','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_cancel_hours','24','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_reminder_hours','24','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_currency','USD','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_require_phone','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_terms','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'booking','booking_address','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0047 properties 7601
-- ============================================================================
-- 0047_properties.sql — Tools → Real Estate & Property Listings (MySQL)
-- ============================================================================
--
-- The twin of migrations/sqlite/0047_properties.sql; the column notes are
-- there. Long text (descriptions, the gallery, floor plans, open houses,
-- messages, notes, a bio) is MEDIUMTEXT, nullable because MEDIUMTEXT cannot
-- take a DEFAULT; the repo reads those columns through COALESCE. Booleans
-- are SMALLINT and dates VARCHAR, as everywhere in this schema.

CREATE TABLE IF NOT EXISTS property_types (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  slug        VARCHAR(120) NOT NULL UNIQUE,
  description VARCHAR(600) NOT NULL DEFAULT '',
  image       VARCHAR(500) NOT NULL DEFAULT '',
  tint        VARCHAR(20) NOT NULL DEFAULT 'blue',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS property_agents (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  slug        VARCHAR(120) NOT NULL UNIQUE,
  title       VARCHAR(120) NOT NULL DEFAULT '',
  agency      VARCHAR(120) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  phone       VARCHAR(40) NOT NULL DEFAULT '',
  mobile      VARCHAR(40) NOT NULL DEFAULT '',
  photo       VARCHAR(500) NOT NULL DEFAULT '',
  bio         MEDIUMTEXT NULL,
  website     VARCHAR(500) NOT NULL DEFAULT '',
  license     VARCHAR(60) NOT NULL DEFAULT '',
  languages   VARCHAR(120) NOT NULL DEFAULT '',
  status      VARCHAR(20) NOT NULL DEFAULT 'active',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS properties (
  id                   VARCHAR(24) PRIMARY KEY,
  slug                 VARCHAR(191) NOT NULL UNIQUE,
  title                VARCHAR(200) NOT NULL,
  status               VARCHAR(20) NOT NULL DEFAULT 'draft',
  purpose              VARCHAR(10) NOT NULL DEFAULT 'sale',
  market               VARCHAR(20) NOT NULL DEFAULT 'available',
  type_id              VARCHAR(24) NULL,
  agent_id             VARCHAR(24) NULL,
  reference            VARCHAR(40) NOT NULL DEFAULT '',
  price_cents          BIGINT NOT NULL DEFAULT 0,
  price_poa            SMALLINT NOT NULL DEFAULT 0,
  price_prefix         VARCHAR(40) NOT NULL DEFAULT '',
  rent_period          VARCHAR(10) NOT NULL DEFAULT '',
  deposit_cents        BIGINT NOT NULL DEFAULT 0,
  service_charge_cents BIGINT NOT NULL DEFAULT 0,
  tax_cents            BIGINT NOT NULL DEFAULT 0,
  summary              VARCHAR(300) NOT NULL DEFAULT '',
  description          MEDIUMTEXT NULL,
  description_lexical  MEDIUMTEXT NULL,
  description_html     MEDIUMTEXT NULL,
  image                VARCHAR(500) NOT NULL DEFAULT '',
  gallery              MEDIUMTEXT NULL,
  bedrooms             INT NOT NULL DEFAULT 0,
  bathrooms            INT NOT NULL DEFAULT 0,
  half_baths           INT NOT NULL DEFAULT 0,
  rooms                INT NOT NULL DEFAULT 0,
  parking              INT NOT NULL DEFAULT 0,
  area                 BIGINT NOT NULL DEFAULT 0,
  lot_area             BIGINT NOT NULL DEFAULT 0,
  year_built           INT NOT NULL DEFAULT 0,
  floors               INT NOT NULL DEFAULT 0,
  energy_rating        VARCHAR(10) NOT NULL DEFAULT '',
  available_from       VARCHAR(12) NOT NULL DEFAULT '',
  address              VARCHAR(200) NOT NULL DEFAULT '',
  neighborhood         VARCHAR(80) NOT NULL DEFAULT '',
  city                 VARCHAR(80) NOT NULL DEFAULT '',
  region               VARCHAR(80) NOT NULL DEFAULT '',
  postal_code          VARCHAR(20) NOT NULL DEFAULT '',
  country              VARCHAR(60) NOT NULL DEFAULT '',
  latitude             VARCHAR(20) NOT NULL DEFAULT '',
  longitude            VARCHAR(20) NOT NULL DEFAULT '',
  hide_address         SMALLINT NOT NULL DEFAULT 0,
  features             VARCHAR(600) NOT NULL DEFAULT '',
  extra_features       MEDIUMTEXT NULL,
  floor_plans          MEDIUMTEXT NULL,
  open_houses          MEDIUMTEXT NULL,
  video_url            VARCHAR(500) NOT NULL DEFAULT '',
  tour_url             VARCHAR(500) NOT NULL DEFAULT '',
  brochure_url         VARCHAR(500) NOT NULL DEFAULT '',
  featured             SMALLINT NOT NULL DEFAULT 0,
  keywords             VARCHAR(200) NOT NULL DEFAULT '',
  seo_title            VARCHAR(80) NOT NULL DEFAULT '',
  seo_description      VARCHAR(320) NOT NULL DEFAULT '',
  views                BIGINT NOT NULL DEFAULT 0,
  enquiries            BIGINT NOT NULL DEFAULT 0,
  published_at         VARCHAR(32) NULL,
  closed_at            VARCHAR(32) NULL,
  created_at           VARCHAR(32) NOT NULL,
  updated_at           VARCHAR(32) NOT NULL,
  INDEX properties_status_idx (status, purpose, market),
  INDEX properties_type_idx (type_id),
  INDEX properties_agent_idx (agent_id),
  INDEX properties_city_idx (city),
  INDEX properties_price_idx (price_cents)
);

CREATE TABLE IF NOT EXISTS property_enquiries (
  id             VARCHAR(24) PRIMARY KEY,
  property_id    VARCHAR(24) NULL,
  agent_id       VARCHAR(24) NULL,
  kind           VARCHAR(10) NOT NULL DEFAULT 'info',
  status         VARCHAR(20) NOT NULL DEFAULT 'new',
  name           VARCHAR(120) NOT NULL,
  email          VARCHAR(191) NOT NULL,
  phone          VARCHAR(40) NOT NULL DEFAULT '',
  message        MEDIUMTEXT NULL,
  preferred_date VARCHAR(12) NOT NULL DEFAULT '',
  preferred_time VARCHAR(12) NOT NULL DEFAULT '',
  note           MEDIUMTEXT NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL,
  INDEX property_enquiries_status_idx (status, created_at),
  INDEX property_enquiries_property_idx (property_id),
  INDEX property_enquiries_email_idx (email)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'properties','properties_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_per_page','12','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_area_unit','sqft','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_enquiries','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_show_agent_contact','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_mortgage','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_mortgage_rate','6.5','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_mortgage_term','25','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_mortgage_deposit','20','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_show_sold','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_base_path','properties','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0048 podcast 7353
-- 0048_podcast.sql — Tools → Podcast. See the SQLite twin for what each
-- column is for.
CREATE TABLE IF NOT EXISTS podcast_shows (
  id               VARCHAR(24) PRIMARY KEY,
  slug             VARCHAR(100) NOT NULL UNIQUE,
  title            VARCHAR(160) NOT NULL,
  subtitle         VARCHAR(255) NOT NULL DEFAULT '',
  description      MEDIUMTEXT NULL,
  artwork          VARCHAR(500) NOT NULL DEFAULT '',
  banner           VARCHAR(500) NOT NULL DEFAULT '',
  author           VARCHAR(160) NOT NULL DEFAULT '',
  owner_name       VARCHAR(160) NOT NULL DEFAULT '',
  owner_email      VARCHAR(191) NOT NULL DEFAULT '',
  category         VARCHAR(80) NOT NULL DEFAULT '',
  category2        VARCHAR(80) NOT NULL DEFAULT '',
  language         VARCHAR(10) NOT NULL DEFAULT 'en',
  explicit         SMALLINT NOT NULL DEFAULT 0,
  show_type        VARCHAR(20) NOT NULL DEFAULT 'episodic',
  copyright        VARCHAR(200) NOT NULL DEFAULT '',
  links            MEDIUMTEXT NULL,
  funding_url      VARCHAR(500) NOT NULL DEFAULT '',
  funding_label    VARCHAR(80) NOT NULL DEFAULT '',
  guid             VARCHAR(80) NOT NULL DEFAULT '',
  locked           SMALLINT NOT NULL DEFAULT 0,
  complete         SMALLINT NOT NULL DEFAULT 0,
  new_feed_url     VARCHAR(500) NOT NULL DEFAULT '',
  tint             VARCHAR(20) NOT NULL DEFAULT 'purple',
  status           VARCHAR(20) NOT NULL DEFAULT 'active',
  sort_order       INT NOT NULL DEFAULT 0,
  seo_title        VARCHAR(70) NOT NULL DEFAULT '',
  seo_description  VARCHAR(320) NOT NULL DEFAULT '',
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS podcast_episodes (
  id               VARCHAR(24) PRIMARY KEY,
  show_id          VARCHAR(24) NOT NULL,
  slug             VARCHAR(100) NOT NULL,
  title            VARCHAR(200) NOT NULL,
  summary          VARCHAR(400) NOT NULL DEFAULT '',
  notes            MEDIUMTEXT NULL,
  notes_lexical    MEDIUMTEXT NULL,
  notes_html       MEDIUMTEXT NULL,
  audio_url        VARCHAR(1000) NOT NULL DEFAULT '',
  audio_type       VARCHAR(40) NOT NULL DEFAULT 'audio/mpeg',
  audio_bytes      BIGINT NOT NULL DEFAULT 0,
  duration         INT NOT NULL DEFAULT 0,
  video_url        VARCHAR(500) NOT NULL DEFAULT '',
  artwork          VARCHAR(500) NOT NULL DEFAULT '',
  season           INT NOT NULL DEFAULT 0,
  number           INT NOT NULL DEFAULT 0,
  episode_type     VARCHAR(20) NOT NULL DEFAULT 'full',
  explicit         SMALLINT NOT NULL DEFAULT 0,
  access           VARCHAR(20) NOT NULL DEFAULT 'public',
  status           VARCHAR(20) NOT NULL DEFAULT 'draft',
  published_at     VARCHAR(32) NULL,
  transcript       MEDIUMTEXT NULL,
  chapters         MEDIUMTEXT NULL,
  guid             VARCHAR(300) NOT NULL DEFAULT '',
  featured         SMALLINT NOT NULL DEFAULT 0,
  downloads        BIGINT NOT NULL DEFAULT 0,
  seo_title        VARCHAR(70) NOT NULL DEFAULT '',
  seo_description  VARCHAR(320) NOT NULL DEFAULT '',
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL,
  UNIQUE KEY podcast_episodes_slug (show_id, slug),
  INDEX podcast_episodes_show_idx (show_id, status, published_at)
);

CREATE TABLE IF NOT EXISTS podcast_people (
  id          VARCHAR(24) PRIMARY KEY,
  slug        VARCHAR(100) NOT NULL UNIQUE,
  name        VARCHAR(120) NOT NULL,
  title       VARCHAR(160) NOT NULL DEFAULT '',
  bio         MEDIUMTEXT NULL,
  photo       VARCHAR(500) NOT NULL DEFAULT '',
  website     VARCHAR(500) NOT NULL DEFAULT '',
  links       MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS podcast_credits (
  owner_kind  VARCHAR(10) NOT NULL,
  owner_id    VARCHAR(24) NOT NULL,
  person_id   VARCHAR(24) NOT NULL,
  role        VARCHAR(20) NOT NULL DEFAULT 'guest',
  sort_order  INT NOT NULL DEFAULT 0,
  PRIMARY KEY (owner_kind, owner_id, person_id),
  INDEX podcast_credits_person_idx (person_id)
);

CREATE TABLE IF NOT EXISTS podcast_sponsors (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  tagline     VARCHAR(240) NOT NULL DEFAULT '',
  url         VARCHAR(500) NOT NULL DEFAULT '',
  logo        VARCHAR(500) NOT NULL DEFAULT '',
  promo_code  VARCHAR(40) NOT NULL DEFAULT '',
  active      SMALLINT NOT NULL DEFAULT 1,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS podcast_episode_sponsors (
  episode_id  VARCHAR(24) NOT NULL,
  sponsor_id  VARCHAR(24) NOT NULL,
  PRIMARY KEY (episode_id, sponsor_id)
);

CREATE TABLE IF NOT EXISTS podcast_downloads (
  id          VARCHAR(24) PRIMARY KEY,
  episode_id  VARCHAR(24) NOT NULL,
  show_id     VARCHAR(24) NOT NULL,
  day         VARCHAR(10) NOT NULL,
  listener    VARCHAR(40) NOT NULL,
  app         VARCHAR(40) NOT NULL DEFAULT 'Other',
  country     VARCHAR(2) NOT NULL DEFAULT '',
  source      VARCHAR(10) NOT NULL DEFAULT 'feed',
  created_at  VARCHAR(32) NOT NULL,
  UNIQUE KEY podcast_downloads_once (episode_id, day, listener),
  INDEX podcast_downloads_day_idx (day, show_id)
);

CREATE TABLE IF NOT EXISTS podcast_requests (
  id          VARCHAR(24) PRIMARY KEY,
  show_id     VARCHAR(24) NULL,
  kind        VARCHAR(20) NOT NULL DEFAULT 'question',
  name        VARCHAR(120) NOT NULL,
  email       VARCHAR(191) NOT NULL,
  topic       VARCHAR(200) NOT NULL DEFAULT '',
  message     MEDIUMTEXT NULL,
  link        VARCHAR(500) NOT NULL DEFAULT '',
  status      VARCHAR(20) NOT NULL DEFAULT 'new',
  note        MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX podcast_requests_status_idx (status, created_at)
);

CREATE TABLE IF NOT EXISTS podcast_reviews (
  id          VARCHAR(24) PRIMARY KEY,
  show_id     VARCHAR(24) NOT NULL,
  author      VARCHAR(120) NOT NULL DEFAULT '',
  rating      INT NOT NULL DEFAULT 5,
  title       VARCHAR(160) NOT NULL DEFAULT '',
  body        MEDIUMTEXT NULL,
  source      VARCHAR(20) NOT NULL DEFAULT 'other',
  featured    SMALLINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS podcast_config (
  id          INT PRIMARY KEY,
  secret      VARCHAR(64) NOT NULL,
  salt        VARCHAR(32) NOT NULL
);
INSERT IGNORE INTO podcast_config (id, secret, salt) VALUES (1, lower(hex(RANDOM_BYTES(32))), lower(hex(RANDOM_BYTES(16))));

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'podcast','podcast_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'podcast','podcast_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'podcast','podcast_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'podcast','podcast_base_path','podcast','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'podcast','podcast_count_downloads','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'podcast','podcast_per_page','12','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'podcast','podcast_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'podcast','podcast_requests','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0049 portfolio 9142
-- 0049_portfolio.sql — Tools → Portfolio. See the SQLite twin for what each
-- column is for. 

CREATE TABLE IF NOT EXISTS portfolio_categories (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(80) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  description VARCHAR(300) NOT NULL DEFAULT '',
  tint        VARCHAR(20) NOT NULL DEFAULT 'slate',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_projects (
  id               VARCHAR(24) PRIMARY KEY,
  slug             VARCHAR(100) NOT NULL UNIQUE,
  title            VARCHAR(200) NOT NULL,
  subtitle         VARCHAR(240) NOT NULL DEFAULT '',
  summary          VARCHAR(400) NOT NULL DEFAULT '',
  body             MEDIUMTEXT NULL,
  body_lexical     MEDIUMTEXT NULL,
  body_html        MEDIUMTEXT NULL,
  cover            VARCHAR(500) NOT NULL DEFAULT '',
  gallery          MEDIUMTEXT NULL,
  video_url        VARCHAR(500) NOT NULL DEFAULT '',
  client_id        VARCHAR(24) NULL,
  client_name      VARCHAR(120) NOT NULL DEFAULT '',
  year             INT NOT NULL DEFAULT 0,
  duration         VARCHAR(60) NOT NULL DEFAULT '',
  role             VARCHAR(160) NOT NULL DEFAULT '',
  industry         VARCHAR(80) NOT NULL DEFAULT '',
  location         VARCHAR(120) NOT NULL DEFAULT '',
  tools            VARCHAR(1500) NOT NULL DEFAULT '',
  live_url         VARCHAR(500) NOT NULL DEFAULT '',
  repo_url         VARCHAR(500) NOT NULL DEFAULT '',
  metrics          MEDIUMTEXT NULL,
  credits          MEDIUMTEXT NULL,
  testimonial_id   VARCHAR(24) NULL,
  accent           VARCHAR(7) NOT NULL DEFAULT '',
  layout           VARCHAR(20) NOT NULL DEFAULT 'case_study',
  featured         SMALLINT NOT NULL DEFAULT 0,
  status           VARCHAR(20) NOT NULL DEFAULT 'draft',
  password_hash    VARCHAR(120) NOT NULL DEFAULT '',
  sort_order       INT NOT NULL DEFAULT 0,
  views            BIGINT NOT NULL DEFAULT 0,
  published_at     VARCHAR(32) NULL,
  seo_title        VARCHAR(70) NOT NULL DEFAULT '',
  seo_description  VARCHAR(320) NOT NULL DEFAULT '',
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL,
  INDEX portfolio_projects_status_idx (status, sort_order)
);

CREATE TABLE IF NOT EXISTS portfolio_project_categories (
  project_id   VARCHAR(24) NOT NULL,
  category_id  VARCHAR(24) NOT NULL,
  PRIMARY KEY (project_id, category_id)
);

CREATE TABLE IF NOT EXISTS portfolio_project_services (
  project_id  VARCHAR(24) NOT NULL,
  service_id  VARCHAR(24) NOT NULL,
  PRIMARY KEY (project_id, service_id)
);

CREATE TABLE IF NOT EXISTS portfolio_services (
  id            VARCHAR(24) PRIMARY KEY,
  slug          VARCHAR(100) NOT NULL UNIQUE,
  name          VARCHAR(120) NOT NULL,
  summary       VARCHAR(300) NOT NULL DEFAULT '',
  description   MEDIUMTEXT NULL,
  image         VARCHAR(500) NOT NULL DEFAULT '',
  icon          VARCHAR(20) NOT NULL DEFAULT 'spark',
  price_from    BIGINT NOT NULL DEFAULT 0,
  price_note    VARCHAR(60) NOT NULL DEFAULT '',
  deliverables  MEDIUMTEXT NULL,
  status        VARCHAR(20) NOT NULL DEFAULT 'active',
  featured      SMALLINT NOT NULL DEFAULT 0,
  sort_order    INT NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_clients (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  logo        VARCHAR(500) NOT NULL DEFAULT '',
  url         VARCHAR(500) NOT NULL DEFAULT '',
  industry    VARCHAR(80) NOT NULL DEFAULT '',
  featured    SMALLINT NOT NULL DEFAULT 1,
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_testimonials (
  id          VARCHAR(24) PRIMARY KEY,
  quote       MEDIUMTEXT NOT NULL,
  author      VARCHAR(120) NOT NULL,
  role        VARCHAR(120) NOT NULL DEFAULT '',
  company     VARCHAR(120) NOT NULL DEFAULT '',
  photo       VARCHAR(500) NOT NULL DEFAULT '',
  rating      INT NOT NULL DEFAULT 0,
  project_id  VARCHAR(24) NULL,
  featured    SMALLINT NOT NULL DEFAULT 0,
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_team (
  id          VARCHAR(24) PRIMARY KEY,
  slug        VARCHAR(100) NOT NULL UNIQUE,
  name        VARCHAR(120) NOT NULL,
  role        VARCHAR(120) NOT NULL DEFAULT '',
  bio         MEDIUMTEXT NULL,
  photo       VARCHAR(500) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  links       MEDIUMTEXT NULL,
  status      VARCHAR(20) NOT NULL DEFAULT 'active',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_entries (
  id            VARCHAR(24) PRIMARY KEY,
  kind          VARCHAR(20) NOT NULL DEFAULT 'work',
  title         VARCHAR(160) NOT NULL,
  organisation  VARCHAR(160) NOT NULL DEFAULT '',
  location      VARCHAR(120) NOT NULL DEFAULT '',
  url           VARCHAR(500) NOT NULL DEFAULT '',
  date_from     VARCHAR(7) NOT NULL DEFAULT '',
  date_to       VARCHAR(7) NOT NULL DEFAULT '',
  ongoing       SMALLINT NOT NULL DEFAULT 0,
  description   MEDIUMTEXT NULL,
  sort_order    INT NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_skills (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(80) NOT NULL,
  grp         VARCHAR(60) NOT NULL DEFAULT '',
  level       INT NOT NULL DEFAULT 0,
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_enquiries (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  email       VARCHAR(191) NOT NULL,
  company     VARCHAR(120) NOT NULL DEFAULT '',
  phone       VARCHAR(40) NOT NULL DEFAULT '',
  budget      VARCHAR(60) NOT NULL DEFAULT '',
  timeline    VARCHAR(80) NOT NULL DEFAULT '',
  services    VARCHAR(1500) NOT NULL DEFAULT '',
  project     VARCHAR(200) NOT NULL DEFAULT '',
  message     MEDIUMTEXT NULL,
  status      VARCHAR(20) NOT NULL DEFAULT 'new',
  note        MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX portfolio_enquiries_status_idx (status, created_at)
);

CREATE TABLE IF NOT EXISTS portfolio_config (
  id      INT PRIMARY KEY,
  secret  VARCHAR(64) NOT NULL
);
INSERT IGNORE INTO portfolio_config (id, secret) VALUES (1, lower(hex(RANDOM_BYTES(32))));

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_base_path','portfolio','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_mode','personal','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_name','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_headline','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_about','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_portrait','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_location','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_availability','hidden','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_availability_note','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_phone','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_resume_url','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_socials','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_founded','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_enquiries','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_budgets','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_currency','USD','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'portfolio','portfolio_per_page','24','number',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0050 custom_fields 959
-- ============================================================================
-- 0050_custom_fields.sql — Tools → Custom fields (MySQL twin; see the SQLite
-- file for what each column means). MEDIUMTEXT columns are read through
-- `types::long_opt`, like `posts.lexical`.
-- ============================================================================
ALTER TABLE posts ADD COLUMN `custom_fields` MEDIUMTEXT;

CREATE TABLE IF NOT EXISTS custom_field_groups (
  `id`          VARCHAR(191) PRIMARY KEY NOT NULL,
  `name`        VARCHAR(191) NOT NULL,
  `description` VARCHAR(500) NOT NULL DEFAULT '',
  `location`    VARCHAR(10) NOT NULL DEFAULT 'post',
  `tag`         VARCHAR(191) NOT NULL DEFAULT '',
  `fields`      MEDIUMTEXT NOT NULL,
  `active`      SMALLINT NOT NULL DEFAULT 1,
  `sort_order`  INT NOT NULL DEFAULT 0,
  `source`      VARCHAR(191) NOT NULL DEFAULT '',
  `created_at`  VARCHAR(30) NOT NULL,
  `updated_at`  VARCHAR(30) NOT NULL
);

-- legacy: 0051 custom_field_themes 233
-- 0051_custom_field_themes.sql — Tools → Custom fields: which themes use a
-- group (MySQL twin; see the SQLite file). '' means every theme.
ALTER TABLE custom_field_groups ADD COLUMN `themes` VARCHAR(1000) NOT NULL DEFAULT '';

-- legacy: 0052 crm 5550
-- 0052_crm.sql — Tools → CRM & Marketing Automation. See the SQLite twin for
-- what each column is for. Long text is MEDIUMTEXT NULL (no DEFAULT allowed)
-- and read through COALESCE; booleans are SMALLINT.

CREATE TABLE IF NOT EXISTS crm_contacts (
  id               VARCHAR(24) PRIMARY KEY,
  email            VARCHAR(191) NOT NULL UNIQUE,
  name             VARCHAR(191) NOT NULL DEFAULT '',
  phone            VARCHAR(50) NOT NULL DEFAULT '',
  job_title        VARCHAR(120) NOT NULL DEFAULT '',
  company_id       VARCHAR(24) NULL,
  member_id        VARCHAR(24) NULL,
  owner_id         VARCHAR(24) NULL,
  stage            VARCHAR(20) NOT NULL DEFAULT 'lead',
  score            INT NOT NULL DEFAULT 0,
  manual_score     INT NOT NULL DEFAULT 0,
  source           VARCHAR(40) NOT NULL DEFAULT '',
  tags             VARCHAR(500) NOT NULL DEFAULT '',
  city             VARCHAR(100) NOT NULL DEFAULT '',
  country          VARCHAR(100) NOT NULL DEFAULT '',
  website          VARCHAR(300) NOT NULL DEFAULT '',
  notes            MEDIUMTEXT NULL,
  unsubscribed     SMALLINT NOT NULL DEFAULT 0,
  unsub_token      VARCHAR(64) NOT NULL,
  last_activity_at VARCHAR(32) NULL,
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL,
  INDEX crm_contacts_stage_idx (stage),
  INDEX crm_contacts_company_idx (company_id),
  INDEX crm_contacts_owner_idx (owner_id),
  INDEX crm_contacts_member_idx (member_id),
  INDEX crm_contacts_unsub_idx (unsub_token)
);

CREATE TABLE IF NOT EXISTS crm_companies (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  domain      VARCHAR(191) NOT NULL DEFAULT '',
  industry    VARCHAR(100) NOT NULL DEFAULT '',
  size        VARCHAR(40) NOT NULL DEFAULT '',
  phone       VARCHAR(50) NOT NULL DEFAULT '',
  city        VARCHAR(100) NOT NULL DEFAULT '',
  country     VARCHAR(100) NOT NULL DEFAULT '',
  owner_id    VARCHAR(24) NULL,
  notes       MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX crm_companies_domain_idx (domain)
);

CREATE TABLE IF NOT EXISTS crm_deals (
  id             VARCHAR(24) PRIMARY KEY,
  title          VARCHAR(191) NOT NULL,
  value_cents    BIGINT NOT NULL DEFAULT 0,
  currency       VARCHAR(3) NOT NULL DEFAULT 'USD',
  stage          VARCHAR(40) NOT NULL,
  status         VARCHAR(10) NOT NULL DEFAULT 'open',
  contact_id     VARCHAR(24) NULL,
  company_id     VARCHAR(24) NULL,
  owner_id       VARCHAR(24) NULL,
  expected_close VARCHAR(32) NULL,
  lost_reason    VARCHAR(300) NOT NULL DEFAULT '',
  position       INT NOT NULL DEFAULT 0,
  notes          MEDIUMTEXT NULL,
  closed_at      VARCHAR(32) NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL,
  INDEX crm_deals_stage_idx (status, stage, position),
  INDEX crm_deals_contact_idx (contact_id),
  INDEX crm_deals_company_idx (company_id)
);

CREATE TABLE IF NOT EXISTS crm_activities (
  id          VARCHAR(24) PRIMARY KEY,
  kind        VARCHAR(20) NOT NULL,
  subject     VARCHAR(300) NOT NULL DEFAULT '',
  body        MEDIUMTEXT NULL,
  contact_id  VARCHAR(24) NULL,
  company_id  VARCHAR(24) NULL,
  deal_id     VARCHAR(24) NULL,
  owner_id    VARCHAR(24) NULL,
  created_by  VARCHAR(24) NULL,
  due_at      VARCHAR(32) NULL,
  done_at     VARCHAR(32) NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX crm_activities_contact_idx (contact_id, created_at),
  INDEX crm_activities_deal_idx (deal_id),
  INDEX crm_activities_company_idx (company_id),
  INDEX crm_activities_task_idx (kind, done_at, due_at)
);

CREATE TABLE IF NOT EXISTS crm_events (
  id          VARCHAR(24) PRIMARY KEY,
  contact_id  VARCHAR(24) NOT NULL,
  kind        VARCHAR(40) NOT NULL,
  ref         VARCHAR(80) NOT NULL,
  title       VARCHAR(300) NOT NULL DEFAULT '',
  detail      VARCHAR(500) NOT NULL DEFAULT '',
  link        VARCHAR(300) NOT NULL DEFAULT '',
  points      INT NOT NULL DEFAULT 0,
  processed   SMALLINT NOT NULL DEFAULT 0,
  occurred_at VARCHAR(32) NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  UNIQUE INDEX crm_events_ref_idx (kind, ref),
  INDEX crm_events_contact_idx (contact_id, occurred_at),
  INDEX crm_events_queue_idx (processed, created_at)
);

CREATE TABLE IF NOT EXISTS crm_segments (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  rules       MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS crm_journeys (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  description VARCHAR(300) NOT NULL DEFAULT '',
  status      VARCHAR(10) NOT NULL DEFAULT 'draft',
  trigger_def MEDIUMTEXT NULL,
  steps       MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS crm_journey_runs (
  id          VARCHAR(24) PRIMARY KEY,
  journey_id  VARCHAR(24) NOT NULL,
  contact_id  VARCHAR(24) NOT NULL,
  step        INT NOT NULL DEFAULT 0,
  status      VARCHAR(10) NOT NULL DEFAULT 'waiting',
  wake_at     VARCHAR(32) NOT NULL,
  last_error  VARCHAR(500) NOT NULL DEFAULT '',
  attempts    INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  UNIQUE INDEX crm_journey_runs_once_idx (journey_id, contact_id),
  INDEX crm_journey_runs_due_idx (status, wake_at)
);

CREATE TABLE IF NOT EXISTS crm_config (
  id          INT PRIMARY KEY,
  data        MEDIUMTEXT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

-- legacy: 0053 events 6569
-- 0053_events.sql — Tools → Event Management & Calendars (MySQL twin).
-- Column meanings are documented in migrations/sqlite/0053_events.sql.
CREATE TABLE IF NOT EXISTS event_calendars (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  slug        VARCHAR(120) NOT NULL UNIQUE,
  description VARCHAR(400) NOT NULL DEFAULT '',
  tint        VARCHAR(20) NOT NULL DEFAULT 'blue',
  public      SMALLINT NOT NULL DEFAULT 1,
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS event_venues (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(160) NOT NULL,
  slug        VARCHAR(160) NOT NULL UNIQUE,
  address     VARCHAR(300) NOT NULL DEFAULT '',
  city        VARCHAR(120) NOT NULL DEFAULT '',
  country     VARCHAR(120) NOT NULL DEFAULT '',
  map_url     VARCHAR(500) NOT NULL DEFAULT '',
  website     VARCHAR(500) NOT NULL DEFAULT '',
  capacity    INT NOT NULL DEFAULT 0,
  notes       MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS events (
  id                  VARCHAR(24) PRIMARY KEY,
  slug                VARCHAR(191) NOT NULL UNIQUE,
  title               VARCHAR(200) NOT NULL,
  calendar_id         VARCHAR(24) NULL,
  venue_id            VARCHAR(24) NULL,
  summary             VARCHAR(300) NOT NULL DEFAULT '',
  description         MEDIUMTEXT NULL,
  description_lexical MEDIUMTEXT NULL,
  description_html    MEDIUMTEXT NULL,
  image               VARCHAR(500) NOT NULL DEFAULT '',
  starts_at           VARCHAR(32) NOT NULL,
  ends_at             VARCHAR(32) NOT NULL,
  all_day             SMALLINT NOT NULL DEFAULT 0,
  timezone            VARCHAR(64) NOT NULL DEFAULT '',
  recurrence          MEDIUMTEXT NULL,
  exdates             MEDIUMTEXT NULL,
  mode                VARCHAR(20) NOT NULL DEFAULT 'in_person',
  location            VARCHAR(300) NOT NULL DEFAULT '',
  online_url          VARCHAR(500) NOT NULL DEFAULT '',
  registration        VARCHAR(20) NOT NULL DEFAULT 'rsvp',
  external_url        VARCHAR(500) NOT NULL DEFAULT '',
  capacity            INT NOT NULL DEFAULT 0,
  waitlist            SMALLINT NOT NULL DEFAULT 1,
  approval            SMALLINT NOT NULL DEFAULT 0,
  max_per_order       INT NOT NULL DEFAULT 4,
  reg_opens_at        VARCHAR(32) NULL,
  reg_closes_at       VARCHAR(32) NULL,
  questions           MEDIUMTEXT NULL,
  organizer_name      VARCHAR(160) NOT NULL DEFAULT '',
  organizer_email     VARCHAR(191) NOT NULL DEFAULT '',
  status              VARCHAR(20) NOT NULL DEFAULT 'draft',
  visibility          VARCHAR(20) NOT NULL DEFAULT 'public',
  featured            SMALLINT NOT NULL DEFAULT 0,
  cancel_reason       VARCHAR(300) NOT NULL DEFAULT '',
  seo_title           VARCHAR(70) NOT NULL DEFAULT '',
  seo_description     VARCHAR(320) NOT NULL DEFAULT '',
  created_at          VARCHAR(32) NOT NULL,
  updated_at          VARCHAR(32) NOT NULL,
  INDEX events_time_idx (status, starts_at),
  INDEX events_calendar_idx (calendar_id)
);

CREATE TABLE IF NOT EXISTS event_tickets (
  id            VARCHAR(24) PRIMARY KEY,
  event_id      VARCHAR(24) NOT NULL,
  name          VARCHAR(120) NOT NULL,
  description   VARCHAR(300) NOT NULL DEFAULT '',
  price_cents   BIGINT NOT NULL DEFAULT 0,
  quantity      INT NOT NULL DEFAULT 0,
  sales_start   VARCHAR(32) NULL,
  sales_end     VARCHAR(32) NULL,
  sort_order    INT NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX event_tickets_event_idx (event_id, sort_order)
);

CREATE TABLE IF NOT EXISTS event_registrations (
  id             VARCHAR(24) PRIMARY KEY,
  ref            VARCHAR(20) NOT NULL UNIQUE,
  token          VARCHAR(64) NOT NULL UNIQUE,
  event_id       VARCHAR(24) NOT NULL,
  occurrence     VARCHAR(32) NOT NULL,
  ticket_id      VARCHAR(24) NULL,
  quantity       INT NOT NULL DEFAULT 1,
  `lines`        MEDIUMTEXT NULL,
  status         VARCHAR(20) NOT NULL DEFAULT 'confirmed',
  name           VARCHAR(120) NOT NULL,
  email          VARCHAR(191) NOT NULL,
  phone          VARCHAR(40) NOT NULL DEFAULT '',
  answers        MEDIUMTEXT NULL,
  price_cents    BIGINT NOT NULL DEFAULT 0,
  payment_status VARCHAR(20) NOT NULL DEFAULT 'none',
  payment_ref    VARCHAR(120) NOT NULL DEFAULT '',
  member_id      VARCHAR(24) NULL,
  source         VARCHAR(20) NOT NULL DEFAULT 'site',
  checked_in     INT NOT NULL DEFAULT 0,
  checked_in_at  VARCHAR(32) NULL,
  internal_note  MEDIUMTEXT NULL,
  reminded_at    VARCHAR(32) NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL,
  INDEX event_registrations_event_idx (event_id, occurrence, status),
  INDEX event_registrations_email_idx (email),
  INDEX event_registrations_created_idx (created_at)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'events','events_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_base_path','events','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_timezone','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_currency','USD','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_default_view','list','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_week_start','1','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_show_past','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_reminder_hours','24','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_cancel_hours','2','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_require_phone','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_show_attendees','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'events','events_terms','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0054 community 6954
-- 0054_community.sql — Tools → Community & Social Networking (MySQL twin).
-- Column meanings are documented in migrations/sqlite/0054_community.sql.
CREATE TABLE IF NOT EXISTS community_profiles (
  member_id     VARCHAR(24) PRIMARY KEY,
  handle        VARCHAR(30) NOT NULL UNIQUE,
  display_name  VARCHAR(120) NOT NULL,
  headline      VARCHAR(160) NOT NULL DEFAULT '',
  bio           MEDIUMTEXT NULL,
  avatar        VARCHAR(500) NOT NULL DEFAULT '',
  cover         VARCHAR(500) NOT NULL DEFAULT '',
  location      VARCHAR(120) NOT NULL DEFAULT '',
  website       VARCHAR(500) NOT NULL DEFAULT '',
  fields        MEDIUMTEXT NULL,
  status        VARCHAR(20) NOT NULL DEFAULT 'active',
  messages      VARCHAR(20) NOT NULL DEFAULT 'everyone',
  post_count    INT NOT NULL DEFAULT 0,
  follower_count INT NOT NULL DEFAULT 0,
  following_count INT NOT NULL DEFAULT 0,
  last_active_at VARCHAR(32) NULL,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS community_groups (
  id            VARCHAR(24) PRIMARY KEY,
  slug          VARCHAR(160) NOT NULL UNIQUE,
  name          VARCHAR(120) NOT NULL,
  description   MEDIUMTEXT NULL,
  avatar        VARCHAR(500) NOT NULL DEFAULT '',
  cover         VARCHAR(500) NOT NULL DEFAULT '',
  tint          VARCHAR(20) NOT NULL DEFAULT 'blue',
  privacy       VARCHAR(20) NOT NULL DEFAULT 'public',
  status        VARCHAR(20) NOT NULL DEFAULT 'active',
  created_by    VARCHAR(24) NULL,
  member_count  INT NOT NULL DEFAULT 0,
  post_count    INT NOT NULL DEFAULT 0,
  featured      SMALLINT NOT NULL DEFAULT 0,
  last_active_at VARCHAR(32) NULL,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS community_group_members (
  group_id    VARCHAR(24) NOT NULL,
  member_id   VARCHAR(24) NOT NULL,
  role        VARCHAR(20) NOT NULL DEFAULT 'member',
  status      VARCHAR(20) NOT NULL DEFAULT 'active',
  created_at  VARCHAR(32) NOT NULL,
  PRIMARY KEY (group_id, member_id),
  INDEX community_group_members_member_idx (member_id, status)
);

CREATE TABLE IF NOT EXISTS community_posts (
  id            VARCHAR(24) PRIMARY KEY,
  member_id     VARCHAR(24) NOT NULL,
  group_id      VARCHAR(24) NULL,
  parent_id     VARCHAR(24) NULL,
  kind          VARCHAR(20) NOT NULL DEFAULT 'status',
  body          MEDIUMTEXT NULL,
  image         VARCHAR(500) NOT NULL DEFAULT '',
  link_url      VARCHAR(500) NOT NULL DEFAULT '',
  status        VARCHAR(20) NOT NULL DEFAULT 'published',
  pinned        SMALLINT NOT NULL DEFAULT 0,
  like_count    INT NOT NULL DEFAULT 0,
  comment_count INT NOT NULL DEFAULT 0,
  edited_at     VARCHAR(32) NULL,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX community_posts_feed_idx (parent_id, status, created_at),
  INDEX community_posts_group_idx (group_id, created_at),
  INDEX community_posts_member_idx (member_id, created_at)
);

CREATE TABLE IF NOT EXISTS community_likes (
  post_id     VARCHAR(24) NOT NULL,
  member_id   VARCHAR(24) NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  PRIMARY KEY (post_id, member_id)
);

CREATE TABLE IF NOT EXISTS community_follows (
  follower_id VARCHAR(24) NOT NULL,
  followed_id VARCHAR(24) NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  PRIMARY KEY (follower_id, followed_id),
  INDEX community_follows_followed_idx (followed_id)
);

CREATE TABLE IF NOT EXISTS community_blocks (
  blocker_id  VARCHAR(24) NOT NULL,
  blocked_id  VARCHAR(24) NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  PRIMARY KEY (blocker_id, blocked_id)
);

CREATE TABLE IF NOT EXISTS community_threads (
  id              VARCHAR(24) PRIMARY KEY,
  subject         VARCHAR(160) NOT NULL DEFAULT '',
  created_by      VARCHAR(24) NOT NULL,
  last_message_at VARCHAR(32) NOT NULL,
  created_at      VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS community_thread_members (
  thread_id     VARCHAR(24) NOT NULL,
  member_id     VARCHAR(24) NOT NULL,
  last_read_at  VARCHAR(32) NULL,
  left_at       VARCHAR(32) NULL,
  PRIMARY KEY (thread_id, member_id),
  INDEX community_thread_members_member_idx (member_id)
);

CREATE TABLE IF NOT EXISTS community_messages (
  id          VARCHAR(24) PRIMARY KEY,
  thread_id   VARCHAR(24) NOT NULL,
  member_id   VARCHAR(24) NOT NULL,
  body        MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  INDEX community_messages_thread_idx (thread_id, created_at)
);

CREATE TABLE IF NOT EXISTS community_notifications (
  id          VARCHAR(24) PRIMARY KEY,
  member_id   VARCHAR(24) NOT NULL,
  actor_id    VARCHAR(24) NULL,
  kind        VARCHAR(30) NOT NULL,
  post_id     VARCHAR(24) NULL,
  group_id    VARCHAR(24) NULL,
  thread_id   VARCHAR(24) NULL,
  read_at     VARCHAR(32) NULL,
  created_at  VARCHAR(32) NOT NULL,
  INDEX community_notifications_member_idx (member_id, read_at, created_at)
);

CREATE TABLE IF NOT EXISTS community_reports (
  id           VARCHAR(24) PRIMARY KEY,
  reporter_id  VARCHAR(24) NOT NULL,
  target_kind  VARCHAR(20) NOT NULL,
  target_id    VARCHAR(30) NOT NULL,
  reason       VARCHAR(500) NOT NULL DEFAULT '',
  status       VARCHAR(20) NOT NULL DEFAULT 'open',
  note         VARCHAR(500) NOT NULL DEFAULT '',
  created_at   VARCHAR(32) NOT NULL,
  resolved_at  VARCHAR(32) NULL,
  INDEX community_reports_status_idx (status, created_at)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'community','community_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_base_path','community','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_visibility','public','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_who_can_join','members','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_moderation','off','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_group_creation','members','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_messaging','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_blocked_words','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_profile_fields','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_guidelines','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'community','community_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0055 forums 7121
-- 0055_forums.sql — Tools → Forums & Discussion Boards (MySQL; written by
-- hand from migrations/sqlite/0055_forums.sql, which documents the tables).
CREATE TABLE IF NOT EXISTS forum_forums (
  id             VARCHAR(24) PRIMARY KEY,
  parent_id      VARCHAR(24) NULL,
  kind           VARCHAR(20) NOT NULL DEFAULT 'forum',
  slug           VARCHAR(191) NOT NULL UNIQUE,
  name           VARCHAR(191) NOT NULL,
  description    MEDIUMTEXT NULL,
  icon           VARCHAR(32) NOT NULL DEFAULT '',
  tint           VARCHAR(20) NOT NULL DEFAULT 'blue',
  position       BIGINT NOT NULL DEFAULT 0,
  read_access    VARCHAR(20) NOT NULL DEFAULT 'everyone',
  post_access    VARCHAR(20) NOT NULL DEFAULT 'members',
  layout         VARCHAR(20) NOT NULL DEFAULT 'discussion',
  locked         SMALLINT NOT NULL DEFAULT 0,
  moderation     VARCHAR(20) NOT NULL DEFAULT 'inherit',
  topic_count    BIGINT NOT NULL DEFAULT 0,
  post_count     BIGINT NOT NULL DEFAULT 0,
  last_topic_id  VARCHAR(24) NULL,
  last_post_id   VARCHAR(24) NULL,
  last_member_id VARCHAR(24) NULL,
  last_post_at   VARCHAR(32) NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL,
  INDEX forum_forums_parent_idx (parent_id, position)
);

CREATE TABLE IF NOT EXISTS forum_topics (
  id              VARCHAR(24) PRIMARY KEY,
  forum_id        VARCHAR(24) NOT NULL,
  member_id       VARCHAR(24) NOT NULL,
  title           VARCHAR(191) NOT NULL,
  slug            VARCHAR(191) NOT NULL UNIQUE,
  tags            VARCHAR(500) NOT NULL DEFAULT '',
  status          VARCHAR(20) NOT NULL DEFAULT 'published',
  sticky          SMALLINT NOT NULL DEFAULT 0,
  locked          SMALLINT NOT NULL DEFAULT 0,
  solved_post_id  VARCHAR(24) NULL,
  view_count      BIGINT NOT NULL DEFAULT 0,
  reply_count     BIGINT NOT NULL DEFAULT 0,
  like_count      BIGINT NOT NULL DEFAULT 0,
  last_number     BIGINT NOT NULL DEFAULT 1,
  first_post_id   VARCHAR(24) NULL,
  last_post_id    VARCHAR(24) NULL,
  last_member_id  VARCHAR(24) NULL,
  last_post_at    VARCHAR(32) NOT NULL,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL,
  INDEX forum_topics_forum_idx (forum_id, status, sticky, last_post_at),
  INDEX forum_topics_latest_idx (status, last_post_at),
  INDEX forum_topics_member_idx (member_id, created_at)
);

CREATE TABLE IF NOT EXISTS forum_posts (
  id           VARCHAR(24) PRIMARY KEY,
  topic_id     VARCHAR(24) NOT NULL,
  member_id    VARCHAR(24) NOT NULL,
  number       BIGINT NOT NULL DEFAULT 1,
  reply_to_id  VARCHAR(24) NULL,
  body         MEDIUMTEXT NULL,
  status       VARCHAR(20) NOT NULL DEFAULT 'published',
  like_count   BIGINT NOT NULL DEFAULT 0,
  edit_count   BIGINT NOT NULL DEFAULT 0,
  edited_at    VARCHAR(32) NULL,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL,
  INDEX forum_posts_topic_idx (topic_id, number),
  INDEX forum_posts_member_idx (member_id, created_at),
  INDEX forum_posts_status_idx (status, created_at)
);

CREATE TABLE IF NOT EXISTS forum_likes (
  post_id     VARCHAR(24) NOT NULL,
  member_id   VARCHAR(24) NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  PRIMARY KEY (post_id, member_id)
);

CREATE TABLE IF NOT EXISTS forum_profiles (
  member_id      VARCHAR(24) PRIMARY KEY,
  username       VARCHAR(40) NOT NULL UNIQUE,
  display_name   VARCHAR(191) NOT NULL,
  avatar         VARCHAR(500) NOT NULL DEFAULT '',
  title          VARCHAR(80) NOT NULL DEFAULT '',
  signature      MEDIUMTEXT NULL,
  role           VARCHAR(20) NOT NULL DEFAULT 'member',
  status         VARCHAR(20) NOT NULL DEFAULT 'active',
  email_replies  SMALLINT NOT NULL DEFAULT 1,
  topic_count    BIGINT NOT NULL DEFAULT 0,
  post_count     BIGINT NOT NULL DEFAULT 0,
  likes_received BIGINT NOT NULL DEFAULT 0,
  solutions      BIGINT NOT NULL DEFAULT 0,
  last_seen_at   VARCHAR(32) NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS forum_reads (
  member_id    VARCHAR(24) NOT NULL,
  topic_id     VARCHAR(24) NOT NULL,
  last_number  BIGINT NOT NULL DEFAULT 0,
  updated_at   VARCHAR(32) NOT NULL,
  PRIMARY KEY (member_id, topic_id)
);

CREATE TABLE IF NOT EXISTS forum_subscriptions (
  member_id    VARCHAR(24) NOT NULL,
  target_kind  VARCHAR(20) NOT NULL,
  target_id    VARCHAR(24) NOT NULL,
  created_at   VARCHAR(32) NOT NULL,
  PRIMARY KEY (member_id, target_kind, target_id),
  INDEX forum_subscriptions_target_idx (target_kind, target_id)
);

CREATE TABLE IF NOT EXISTS forum_bookmarks (
  member_id   VARCHAR(24) NOT NULL,
  post_id     VARCHAR(24) NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  PRIMARY KEY (member_id, post_id)
);

CREATE TABLE IF NOT EXISTS forum_notifications (
  id          VARCHAR(24) PRIMARY KEY,
  member_id   VARCHAR(24) NOT NULL,
  actor_id    VARCHAR(24) NULL,
  kind        VARCHAR(30) NOT NULL,
  topic_id    VARCHAR(24) NULL,
  post_id     VARCHAR(24) NULL,
  read_at     VARCHAR(32) NULL,
  created_at  VARCHAR(32) NOT NULL,
  INDEX forum_notifications_member_idx (member_id, read_at, created_at)
);

CREATE TABLE IF NOT EXISTS forum_reports (
  id           VARCHAR(24) PRIMARY KEY,
  reporter_id  VARCHAR(24) NOT NULL,
  post_id      VARCHAR(24) NOT NULL,
  reason       VARCHAR(500) NOT NULL DEFAULT '',
  status       VARCHAR(20) NOT NULL DEFAULT 'open',
  note         VARCHAR(500) NOT NULL DEFAULT '',
  created_at   VARCHAR(32) NOT NULL,
  resolved_at  VARCHAR(32) NULL,
  INDEX forum_reports_status_idx (status, created_at)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'forums','forums_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_base_path','forums','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_visibility','public','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_who_can_post','members','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_moderation','off','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_edit_window','0','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_per_page','20','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_signatures','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_email_replies','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_blocked_words','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_guidelines','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'forums','forums_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0056 property_idx 3849
-- 0056_property_idx.sql — Tools → Properties: IDX (MySQL; written by hand
-- from migrations/sqlite/0056_property_idx.sql, which documents the tables).
ALTER TABLE properties ADD COLUMN source VARCHAR(20) NOT NULL DEFAULT 'manual';
ALTER TABLE properties ADD COLUMN feed_id VARCHAR(24) NULL;
ALTER TABLE properties ADD COLUMN listing_key VARCHAR(120) NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN mls_number VARCHAR(60) NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_office VARCHAR(191) NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_agent VARCHAR(191) NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_date VARCHAR(32) NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN mls_updated_at VARCHAR(40) NOT NULL DEFAULT '';
CREATE INDEX properties_feed_idx ON properties (feed_id, listing_key);
CREATE INDEX properties_source_idx ON properties (source, status);

CREATE TABLE IF NOT EXISTS property_feeds (
  id               VARCHAR(24) PRIMARY KEY,
  name             VARCHAR(191) NOT NULL,
  kind             VARCHAR(20) NOT NULL DEFAULT 'reso',
  url              VARCHAR(500) NOT NULL,
  token            VARCHAR(2000) NOT NULL DEFAULT '',
  resource         VARCHAR(60) NOT NULL DEFAULT 'Property',
  odata_filter           VARCHAR(1000) NOT NULL DEFAULT '',
  office_id        VARCHAR(60) NOT NULL DEFAULT '',
  mls_name         VARCHAR(191) NOT NULL DEFAULT '',
  mls_logo         VARCHAR(500) NOT NULL DEFAULT '',
  disclaimer       MEDIUMTEXT NULL,
  auto_publish     SMALLINT NOT NULL DEFAULT 1,
  include_closed   SMALLINT NOT NULL DEFAULT 0,
  sync_minutes     BIGINT NOT NULL DEFAULT 360,
  status           VARCHAR(20) NOT NULL DEFAULT 'active',
  last_sync_at     VARCHAR(32) NULL,
  last_full_at     VARCHAR(32) NULL,
  last_status      VARCHAR(20) NOT NULL DEFAULT '',
  last_message     VARCHAR(1000) NOT NULL DEFAULT '',
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS property_idx_runs (
  id           VARCHAR(24) PRIMARY KEY,
  feed_id      VARCHAR(24) NOT NULL,
  full_sync    SMALLINT NOT NULL DEFAULT 0,
  started_at   VARCHAR(32) NOT NULL,
  finished_at  VARCHAR(32) NULL,
  added        BIGINT NOT NULL DEFAULT 0,
  updated      BIGINT NOT NULL DEFAULT 0,
  removed      BIGINT NOT NULL DEFAULT 0,
  skipped      BIGINT NOT NULL DEFAULT 0,
  status       VARCHAR(20) NOT NULL DEFAULT 'running',
  message      VARCHAR(1000) NOT NULL DEFAULT '',
  INDEX property_idx_runs_feed_idx (feed_id, started_at)
);

CREATE TABLE IF NOT EXISTS property_saved_searches (
  id               VARCHAR(24) PRIMARY KEY,
  member_id        VARCHAR(24) NOT NULL,
  name             VARCHAR(191) NOT NULL,
  query            VARCHAR(1000) NOT NULL DEFAULT '',
  frequency        VARCHAR(20) NOT NULL DEFAULT 'daily',
  last_checked_at  VARCHAR(32) NULL,
  last_sent_at     VARCHAR(32) NULL,
  created_at       VARCHAR(32) NOT NULL,
  INDEX property_saved_searches_member_idx (member_id)
);

CREATE TABLE IF NOT EXISTS property_alerts (
  search_id    VARCHAR(24) NOT NULL,
  property_id  VARCHAR(24) NOT NULL,
  sent_at      VARCHAR(32) NOT NULL,
  PRIMARY KEY (search_id, property_id)
);

CREATE TABLE IF NOT EXISTS property_favorites (
  member_id    VARCHAR(24) NOT NULL,
  property_id  VARCHAR(24) NOT NULL,
  created_at   VARCHAR(32) NOT NULL,
  PRIMARY KEY (member_id, property_id)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'properties','properties_idx_registration','0','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_idx_alerts','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'properties','properties_map','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0057 jobs 9447
-- ============================================================================
-- 0057_jobs.sql — Tools → Job Boards & Recruitment
-- ============================================================================
--
-- What WP Job Manager, Simple Job Board and JobSearch have in common: jobs
-- that companies post, the categories they are browsed by, the applications
-- candidates send, and the alerts people sign up for. The rules for every
-- column are `vuuut_core::jobs`.
--
-- `job_categories` — Engineering, Design, Sales… how the board is browsed.
--
-- `job_companies` — the employer a job is posted by.
--   status   active | hidden | pending (sent in with a public job post and
--            not yet approved; shown nowhere until it is)
--
-- `jobs` — one vacancy.
--   status           draft | pending | published | closed
--                    (pending = sent in from the site and waiting for review;
--                    closed = taken down by hand). Expiry is not a status: a
--                    job whose `expires_at` has passed is simply not listed,
--                    so nothing has to run at midnight to take it down.
--   job_types        comma-separated keys: full_time, part_time, contract…
--   workplace        onsite | remote | hybrid
--   salary_*_cents   hundredths of the site currency per `salary_period`
--                    (year | month | week | day | hour); 0 = not given
--   questions        screening questions, one per line
--   apply_method     form (on this site) | email | url
--   deadline         YYYY-MM-DD, applications close after this day
--   expires_at       YYYY-MM-DD, the listing leaves the board after this day
--   filled           the position has been filled (stays listed, marked)
--   submitter_*      who sent it in, for jobs posted from the site
--
-- `job_applications` — what candidates send.
--   status           new | reviewing | shortlisted | interview | offered |
--                    hired | rejected
--   answers          JSON [{"q","a"}] — the screening questions as asked
--   resume_path      relative to content/data/job-resumes/, never served
--                    publicly; staff download it through the admin
--   rating           0 (unrated) … 5
--   This is personal data: staff (Editor and above) only, never public.
--
-- `job_alerts` — "email me new jobs like these".
--   status           pending (confirmation sent) | active
--   token            the secret in the confirm and unsubscribe links
--   frequency        daily | weekly
--
-- Ships switched off: no public board until somebody turns it on.

CREATE TABLE IF NOT EXISTS job_categories (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  slug        VARCHAR(120) NOT NULL UNIQUE,
  description VARCHAR(600) NOT NULL DEFAULT '',
  tint        VARCHAR(20) NOT NULL DEFAULT 'blue',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS job_companies (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(160) NOT NULL,
  slug        VARCHAR(160) NOT NULL UNIQUE,
  tagline     VARCHAR(200) NOT NULL DEFAULT '',
  description MEDIUMTEXT NULL,
  logo        VARCHAR(500) NOT NULL DEFAULT '',
  website     VARCHAR(500) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  phone       VARCHAR(40) NOT NULL DEFAULT '',
  industry    VARCHAR(120) NOT NULL DEFAULT '',
  size        VARCHAR(40) NOT NULL DEFAULT '',
  location    VARCHAR(120) NOT NULL DEFAULT '',
  linkedin    VARCHAR(500) NOT NULL DEFAULT '',
  twitter     VARCHAR(500) NOT NULL DEFAULT '',
  featured    SMALLINT NOT NULL DEFAULT 0,
  status      VARCHAR(20) NOT NULL DEFAULT 'active',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS jobs (
  id                  VARCHAR(24) PRIMARY KEY,
  slug                VARCHAR(191) NOT NULL UNIQUE,
  title               VARCHAR(160) NOT NULL,
  status              VARCHAR(20) NOT NULL DEFAULT 'draft',
  company_id          VARCHAR(24) NULL,
  category_id         VARCHAR(24) NULL,
  job_types           VARCHAR(200) NOT NULL DEFAULT '',
  workplace           VARCHAR(20) NOT NULL DEFAULT 'onsite',
  city                VARCHAR(80) NOT NULL DEFAULT '',
  region              VARCHAR(80) NOT NULL DEFAULT '',
  country             VARCHAR(60) NOT NULL DEFAULT '',
  remote_region       VARCHAR(120) NOT NULL DEFAULT '',
  salary_min_cents    BIGINT NOT NULL DEFAULT 0,
  salary_max_cents    BIGINT NOT NULL DEFAULT 0,
  salary_period       VARCHAR(12) NOT NULL DEFAULT 'year',
  salary_hidden       SMALLINT NOT NULL DEFAULT 0,
  experience          VARCHAR(20) NOT NULL DEFAULT '',
  positions           INT NOT NULL DEFAULT 1,
  summary             VARCHAR(300) NOT NULL DEFAULT '',
  description         MEDIUMTEXT NULL,
  description_lexical MEDIUMTEXT NULL,
  description_html    MEDIUMTEXT NULL,
  skills              VARCHAR(400) NOT NULL DEFAULT '',
  benefits            MEDIUMTEXT NULL,
  questions           MEDIUMTEXT NULL,
  apply_method        VARCHAR(12) NOT NULL DEFAULT 'form',
  apply_email         VARCHAR(191) NOT NULL DEFAULT '',
  apply_url           VARCHAR(500) NOT NULL DEFAULT '',
  deadline            VARCHAR(12) NOT NULL DEFAULT '',
  expires_at          VARCHAR(12) NOT NULL DEFAULT '',
  featured            SMALLINT NOT NULL DEFAULT 0,
  filled              SMALLINT NOT NULL DEFAULT 0,
  views               BIGINT NOT NULL DEFAULT 0,
  applications        BIGINT NOT NULL DEFAULT 0,
  submitter_name      VARCHAR(120) NOT NULL DEFAULT '',
  submitter_email     VARCHAR(191) NOT NULL DEFAULT '',
  keywords            VARCHAR(200) NOT NULL DEFAULT '',
  seo_title           VARCHAR(70) NOT NULL DEFAULT '',
  seo_description     VARCHAR(320) NOT NULL DEFAULT '',
  published_at        VARCHAR(32) NULL,
  created_at          VARCHAR(32) NOT NULL,
  updated_at          VARCHAR(32) NOT NULL,
  INDEX jobs_status_idx (status, expires_at),
  INDEX jobs_company_idx (company_id),
  INDEX jobs_category_idx (category_id),
  INDEX jobs_published_idx (published_at)
);

CREATE TABLE IF NOT EXISTS job_applications (
  id            VARCHAR(24) PRIMARY KEY,
  job_id        VARCHAR(24) NULL,
  company_id    VARCHAR(24) NULL,
  status        VARCHAR(20) NOT NULL DEFAULT 'new',
  name          VARCHAR(120) NOT NULL,
  email         VARCHAR(191) NOT NULL,
  phone         VARCHAR(40) NOT NULL DEFAULT '',
  location      VARCHAR(120) NOT NULL DEFAULT '',
  linkedin      VARCHAR(500) NOT NULL DEFAULT '',
  portfolio     VARCHAR(500) NOT NULL DEFAULT '',
  cover_letter  MEDIUMTEXT NULL,
  answers       MEDIUMTEXT NULL,
  resume_path   VARCHAR(200) NOT NULL DEFAULT '',
  resume_name   VARCHAR(200) NOT NULL DEFAULT '',
  resume_type   VARCHAR(100) NOT NULL DEFAULT '',
  resume_size   BIGINT NOT NULL DEFAULT 0,
  rating        INT NOT NULL DEFAULT 0,
  note          MEDIUMTEXT NULL,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX job_applications_status_idx (status, created_at),
  INDEX job_applications_job_idx (job_id),
  INDEX job_applications_email_idx (email)
);

CREATE TABLE IF NOT EXISTS job_alerts (
  id           VARCHAR(24) PRIMARY KEY,
  email        VARCHAR(191) NOT NULL,
  keywords     VARCHAR(100) NOT NULL DEFAULT '',
  category_id  VARCHAR(24) NULL,
  job_type     VARCHAR(20) NOT NULL DEFAULT '',
  workplace    VARCHAR(20) NOT NULL DEFAULT '',
  location     VARCHAR(80) NOT NULL DEFAULT '',
  frequency    VARCHAR(12) NOT NULL DEFAULT 'daily',
  status       VARCHAR(20) NOT NULL DEFAULT 'pending',
  token        VARCHAR(64) NOT NULL UNIQUE,
  last_sent_at VARCHAR(32) NULL,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL,
  INDEX job_alerts_status_idx (status, last_sent_at),
  INDEX job_alerts_email_idx (email)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_per_page','20','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_base_path','jobs','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_submissions','off','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_duration_days','30','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_applications','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_resume','optional','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_candidate_email','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_show_salary','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_hide_filled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_alerts','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0058 affiliates 8493
-- ============================================================================
-- 0058_affiliates.sql — Tools → Affiliate Marketing & Management
-- ============================================================================
--
-- What AffiliateWP (an affiliate programme) and Pretty Links /
-- ThirstyAffiliates (short, tracked links to other sites) have in common.
-- The rules for every column are `vuuut_core::affiliates`.
--
-- `affiliates` — a member of the site who promotes it for a commission.
--   member_id     the site member the affiliate signs in as (one each)
--   code          what goes in their links: /?ref=code
--   status        pending | active | inactive | rejected
--   rate_type     default | percentage | flat   (default = the programme's)
--   rate          hundredths of a percent, or cents, by rate_type
--
-- `affiliate_visits` — somebody arrived through an affiliate's link.
--   ip_hash       salted hash, never the address itself
--   referral_id   set when the visit turned into a referral
--
-- `affiliate_referrals` — something an affiliate is owed for.
--   kind          sale (a store order) | signup (a new member) |
--                 subscription (a referred member's payment) | manual
--   reference     the order, member or payment it is for; unique per kind,
--                 so a replayed webhook or a reloaded page cannot pay twice
--   status        pending (waiting for approval) | unpaid (approved, owed) |
--                 paid | rejected
--   amount_cents  what the customer paid; commission_cents what is owed
--
-- `affiliate_orders` — a store order placed by a referred visitor, held
--   until it is paid (then it becomes a referral) or never is.
-- `affiliate_payouts` — money sent to an affiliate, and the referrals it paid.
-- `affiliate_creatives` — banners and text the portal offers affiliates.
--
-- `affiliate_links` — cloaked links: /go/slug → somewhere else, counted.
--   redirect      301 | 302 | 307
--   forward_params pass the visitor's query string on
-- `affiliate_link_clicks` — clicks per link per day (one row each).
--
-- Ships switched off: no portal and no tracking until somebody turns it on.

CREATE TABLE IF NOT EXISTS affiliates (
  id            VARCHAR(24) PRIMARY KEY,
  member_id     VARCHAR(24) NOT NULL UNIQUE,
  code          VARCHAR(64) NOT NULL UNIQUE,
  name          VARCHAR(120) NOT NULL,
  email         VARCHAR(191) NOT NULL,
  status        VARCHAR(20) NOT NULL DEFAULT 'pending',
  rate_type     VARCHAR(20) NOT NULL DEFAULT 'default',
  rate          BIGINT NOT NULL DEFAULT 0,
  payment_email VARCHAR(191) NOT NULL DEFAULT '',
  website       VARCHAR(500) NOT NULL DEFAULT '',
  promotion     MEDIUMTEXT NULL,
  notes         MEDIUMTEXT NULL,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX affiliates_status_idx (status)
);

CREATE TABLE IF NOT EXISTS affiliate_visits (
  id           VARCHAR(24) PRIMARY KEY,
  affiliate_id VARCHAR(24) NOT NULL,
  url          VARCHAR(500) NOT NULL DEFAULT '',
  referrer     VARCHAR(500) NOT NULL DEFAULT '',
  campaign     VARCHAR(100) NOT NULL DEFAULT '',
  ip_hash      VARCHAR(64) NOT NULL DEFAULT '',
  referral_id  VARCHAR(24) NULL,
  created_at   VARCHAR(32) NOT NULL,
  INDEX affiliate_visits_affiliate_idx (affiliate_id, created_at),
  INDEX affiliate_visits_created_idx (created_at)
);

CREATE TABLE IF NOT EXISTS affiliate_referrals (
  id               VARCHAR(24) PRIMARY KEY,
  affiliate_id     VARCHAR(24) NOT NULL,
  visit_id         VARCHAR(24) NULL,
  kind             VARCHAR(20) NOT NULL,
  reference        VARCHAR(191) NOT NULL,
  description      VARCHAR(300) NOT NULL DEFAULT '',
  amount_cents     BIGINT NOT NULL DEFAULT 0,
  commission_cents BIGINT NOT NULL DEFAULT 0,
  currency         VARCHAR(10) NOT NULL DEFAULT 'USD',
  status           VARCHAR(20) NOT NULL DEFAULT 'pending',
  payout_id        VARCHAR(24) NULL,
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL,
  UNIQUE KEY affiliate_referrals_ref (kind, reference),
  INDEX affiliate_referrals_affiliate_idx (affiliate_id, status),
  INDEX affiliate_referrals_status_idx (status, created_at)
);

CREATE TABLE IF NOT EXISTS affiliate_orders (
  order_id     VARCHAR(24) PRIMARY KEY,
  affiliate_id VARCHAR(24) NOT NULL,
  visit_id     VARCHAR(24) NULL,
  created_at   VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS affiliate_payouts (
  id           VARCHAR(24) PRIMARY KEY,
  affiliate_id VARCHAR(24) NOT NULL,
  amount_cents BIGINT NOT NULL,
  currency     VARCHAR(10) NOT NULL DEFAULT 'USD',
  method       VARCHAR(20) NOT NULL DEFAULT 'manual',
  reference    VARCHAR(191) NOT NULL DEFAULT '',
  note         VARCHAR(500) NOT NULL DEFAULT '',
  referrals    INT NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  INDEX affiliate_payouts_affiliate_idx (affiliate_id, created_at)
);

CREATE TABLE IF NOT EXISTS affiliate_creatives (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  kind        VARCHAR(20) NOT NULL DEFAULT 'image',
  image       VARCHAR(500) NOT NULL DEFAULT '',
  text        VARCHAR(1000) NOT NULL DEFAULT '',
  url         VARCHAR(500) NOT NULL DEFAULT '',
  status      VARCHAR(20) NOT NULL DEFAULT 'active',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS affiliate_links (
  id             VARCHAR(24) PRIMARY KEY,
  slug           VARCHAR(120) NOT NULL UNIQUE,
  title          VARCHAR(160) NOT NULL DEFAULT '',
  target_url     VARCHAR(1000) NOT NULL,
  redirect       INT NOT NULL DEFAULT 307,
  nofollow       SMALLINT NOT NULL DEFAULT 1,
  sponsored      SMALLINT NOT NULL DEFAULT 1,
  forward_params SMALLINT NOT NULL DEFAULT 0,
  category       VARCHAR(80) NOT NULL DEFAULT '',
  notes          VARCHAR(500) NOT NULL DEFAULT '',
  status         VARCHAR(20) NOT NULL DEFAULT 'active',
  clicks         BIGINT NOT NULL DEFAULT 0,
  last_click_at  VARCHAR(32) NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS affiliate_link_clicks (
  link_id VARCHAR(24) NOT NULL,
  day     VARCHAR(10) NOT NULL,
  clicks  BIGINT NOT NULL DEFAULT 0,
  PRIMARY KEY (link_id, day)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_terms','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_base_path','affiliates','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_param','ref','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_cookie_days','30','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_credit','last','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_rate_type','percentage','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_rate','20','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_signup_commission','0','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_recurring','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_auto_approve','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_auto_approve_referrals','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_min_payout','50','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_links_enabled','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'affiliates','affiliates_link_prefix','go','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0059 staff_roles 1481
-- ============================================================================
-- 0059_staff_roles.sql — Tools → User Roles & Permissions (MySQL twin)
-- ============================================================================
-- See the SQLite file for what each table is for.

CREATE TABLE IF NOT EXISTS staff_roles (
  slug        VARCHAR(60) PRIMARY KEY,
  name        VARCHAR(80) NOT NULL,
  description VARCHAR(300) NOT NULL DEFAULT '',
  base_role   VARCHAR(20) NOT NULL DEFAULT 'Editor',
  color       VARCHAR(20) NOT NULL DEFAULT 'blue',
  grants      MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS staff_role_assignments (
  user_id     VARCHAR(24) PRIMARY KEY,
  role_slug   VARCHAR(60) NOT NULL,
  assigned_at VARCHAR(32) NOT NULL,
  INDEX staff_role_assignments_role_idx (role_slug)
);

CREATE TABLE IF NOT EXISTS staff_user_overrides (
  user_id    VARCHAR(24) PRIMARY KEY,
  overrides  MEDIUMTEXT NULL,
  note       VARCHAR(500) NOT NULL DEFAULT '',
  updated_at VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS permission_events (
  id         VARCHAR(24) PRIMARY KEY,
  actor_id   VARCHAR(24) NOT NULL DEFAULT '',
  actor_name VARCHAR(191) NOT NULL DEFAULT '',
  action     VARCHAR(40) NOT NULL,
  subject    VARCHAR(191) NOT NULL DEFAULT '',
  detail     VARCHAR(1000) NOT NULL DEFAULT '',
  created_at VARCHAR(32) NOT NULL,
  INDEX permission_events_created_idx (created_at)
);

-- legacy: 0060 support 7787
-- ============================================================================
-- 0060_support.sql (MySQL) — Tools → Live Chat & Customer Support
-- ============================================================================
--
-- A chat widget on the public site and an inbox in the admin — what
-- Chatway, Tawk.to, Tidio, Chatwoot and LiveChat do. The rules for every
-- column are `vuuut_core::support`.
--
-- `support_visitors` — somebody who opened the widget and wrote.
--   token_hash   sha-256 of the random token in their `vuuut-chat` cookie;
--                the token itself is never stored
--   member_id    the site member, when they were signed in
--   blocked      1: their messages are refused (and anyone on the same
--                ip_hash who has no cookie yet)
--   ip_hash      salted hash, never the address itself
--
-- `support_conversations` — one thread between a visitor and the team.
--   number       #1, #2… for people to refer to
--   channel      chat (live) | form (a message left while away)
--   status       open | pending (waiting on the visitor) | resolved
--   assignee_id  the staff user it belongs to, or NULL
--   unread_agent visitor messages no agent has opened yet
--   last_from    visitor | agent — who spoke last
--   rating       1 good, -1 bad, 0 not rated
--   *_typing_at  the last keystroke each side reported
--   emailed_at   the last time the visitor was emailed a reply they missed
--
-- `support_messages` — one message. `seq` counts up within a conversation,
--   and is what the widget and the inbox poll "after".
--   author       visitor | agent | note (private, staff only) | system
--
-- `support_canned` — saved replies, inserted with /shortcut.
-- `support_articles` — help articles the widget can search.
-- `support_presence` — when each agent's inbox last checked in.
--
-- Ships switched off: no widget on any page until somebody turns it on.

CREATE TABLE IF NOT EXISTS support_visitors (
  id            VARCHAR(24) PRIMARY KEY,
  token_hash    VARCHAR(64) NOT NULL UNIQUE,
  name          VARCHAR(120) NOT NULL DEFAULT '',
  email         VARCHAR(191) NOT NULL DEFAULT '',
  member_id     VARCHAR(24) NULL,
  blocked       SMALLINT NOT NULL DEFAULT 0,
  ip_hash       VARCHAR(64) NOT NULL DEFAULT '',
  user_agent    VARCHAR(500) NOT NULL DEFAULT '',
  last_page     VARCHAR(500) NOT NULL DEFAULT '',
  first_seen_at VARCHAR(32) NOT NULL,
  last_seen_at  VARCHAR(32) NOT NULL,
  INDEX support_visitors_ip_idx (ip_hash)
);

CREATE TABLE IF NOT EXISTS support_conversations (
  id                VARCHAR(24) PRIMARY KEY,
  number            BIGINT NOT NULL UNIQUE,
  visitor_id        VARCHAR(24) NOT NULL,
  channel           VARCHAR(20) NOT NULL DEFAULT 'chat',
  status            VARCHAR(20) NOT NULL DEFAULT 'open',
  assignee_id       VARCHAR(24) NULL,
  page_url          VARCHAR(500) NOT NULL DEFAULT '',
  referrer          VARCHAR(500) NOT NULL DEFAULT '',
  labels            VARCHAR(300) NOT NULL DEFAULT '',
  unread_agent      BIGINT NOT NULL DEFAULT 0,
  last_from         VARCHAR(20) NOT NULL DEFAULT 'visitor',
  last_preview      VARCHAR(300) NOT NULL DEFAULT '',
  last_message_at   VARCHAR(32) NOT NULL,
  first_response_at VARCHAR(32) NULL,
  resolved_at       VARCHAR(32) NULL,
  rating            BIGINT NOT NULL DEFAULT 0,
  rating_comment    VARCHAR(500) NOT NULL DEFAULT '',
  visitor_seen_at   VARCHAR(32) NULL,
  visitor_typing_at VARCHAR(32) NULL,
  agent_typing_at   VARCHAR(32) NULL,
  agent_typing_name VARCHAR(120) NOT NULL DEFAULT '',
  emailed_at        VARCHAR(32) NULL,
  created_at        VARCHAR(32) NOT NULL,
  updated_at        VARCHAR(32) NOT NULL,
  INDEX support_conversations_status_idx (status, last_message_at),
  INDEX support_conversations_visitor_idx (visitor_id),
  INDEX support_conversations_assignee_idx (assignee_id)
);

CREATE TABLE IF NOT EXISTS support_messages (
  id              VARCHAR(24) PRIMARY KEY,
  conversation_id VARCHAR(24) NOT NULL,
  seq             BIGINT NOT NULL,
  author          VARCHAR(20) NOT NULL,
  user_id         VARCHAR(24) NULL,
  author_name     VARCHAR(120) NOT NULL DEFAULT '',
  body            VARCHAR(4000) NOT NULL,
  created_at      VARCHAR(32) NOT NULL,
  UNIQUE KEY support_messages_seq (conversation_id, seq)
);

CREATE TABLE IF NOT EXISTS support_canned (
  id         VARCHAR(24) PRIMARY KEY,
  shortcut   VARCHAR(40) NOT NULL UNIQUE,
  title      VARCHAR(160) NOT NULL,
  body       VARCHAR(4000) NOT NULL,
  uses       BIGINT NOT NULL DEFAULT 0,
  created_at VARCHAR(32) NOT NULL,
  updated_at VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS support_articles (
  id         VARCHAR(24) PRIMARY KEY,
  title      VARCHAR(160) NOT NULL,
  body       VARCHAR(10000) NOT NULL,
  category   VARCHAR(60) NOT NULL DEFAULT '',
  status     VARCHAR(20) NOT NULL DEFAULT 'published',
  position   BIGINT NOT NULL DEFAULT 0,
  views      BIGINT NOT NULL DEFAULT 0,
  helpful    BIGINT NOT NULL DEFAULT 0,
  unhelpful  BIGINT NOT NULL DEFAULT 0,
  created_at VARCHAR(32) NOT NULL,
  updated_at VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS support_presence (
  user_id      VARCHAR(24) PRIMARY KEY,
  away         SMALLINT NOT NULL DEFAULT 0,
  last_seen_at VARCHAR(32) NOT NULL
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'support','support_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_greeting','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_reply_time','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_away_message','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_color','#FF1A75','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_position','right','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_prechat','optional','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_availability','auto','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_offline','form','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_hours_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_hours_days','1,2,3,4,5','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_hours_open','09:00','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_hours_close','17:00','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_timezone','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_rating','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_articles','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_email_replies','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_auto_close_hours','24','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_hide_paths','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_sound','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0061 sliders 1630
-- ============================================================================
-- 0061_sliders.sql — Tools → Slider & Carousel
-- ============================================================================
--
-- One row per slider. Everything about it — kind, source, layout, motion,
-- navigation, style and the slides themselves — is one JSON document in
-- `data`, read and made safe by `vuuut_core::sliders::{parse, normalise}`.
-- Keeping it one document means a save is one write: a slider can never be
-- half old settings and half new slides.
--
--   name    what staff call it in the admin
--   slug    the handle themes use: {{slider "spring-sale"}}; unique
--   status  active (shown wherever it is placed) | draft (shows nothing)
--   kind    slider | carousel | ticker | gallery | coverflow — a copy of
--           data.kind, kept so the list can show it without parsing JSON
--   data    the document (MEDIUMTEXT here, TEXT on SQLite; read through
--           `types::Text`)
--
-- Posts and pages keep only a placeholder naming the slider
-- (<div class="kg-card kg-slider-card" data-slider="…">), so editing a
-- slider updates every page it is on, and deleting one removes it everywhere.

CREATE TABLE IF NOT EXISTS sliders (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  status      VARCHAR(16) NOT NULL DEFAULT 'active',
  kind        VARCHAR(16) NOT NULL DEFAULT 'slider',
  data        MEDIUMTEXT NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX sliders_updated (updated_at)
);

-- legacy: 0062 images_webp 492
-- ============================================================================
-- 0062_images_webp.sql — Settings → Images → Convert uploads to WebP
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0062_images_webp.sql.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'images','images_webp','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0063 ecom_documents 2929
-- ============================================================================
-- 0063_ecom_documents.sql — Store → Invoices & packing slips
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0063_ecom_documents.sql.
--
-- ecom_invoices: one row per order that has had an invoice made. The number
-- is its own gap-free sequence (`seq`, unique, so two invoices made at the
-- same instant cannot share one), spelled out once in `number` with the
-- prefix in force when it was issued, and never changed after. Not a column
-- on ecom_orders: most orders never need one, and an order's own insert stays
-- as it was.
--
-- The settings rows exist so `SettingsCache::set` has something to UPDATE;
-- their values are the ones vuuut_core::ecom_docs reads as defaults.
CREATE TABLE IF NOT EXISTS ecom_invoices (
  order_id    VARCHAR(24) NOT NULL PRIMARY KEY,
  seq         BIGINT NOT NULL,
  number      VARCHAR(80) NOT NULL,
  issued_at   VARCHAR(32) NOT NULL,
  UNIQUE KEY ecom_invoices_seq (seq)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_company','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_address','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_tax_label','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_tax_id','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_contact','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_logo','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_footer','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_prefix','INV-','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_suffix','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_padding','5','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_start','1','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_paper','a4','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_accent','#984059','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_show_sku','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_slip_prices','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_attach','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ecom','ecom_doc_customer','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0064 maintenance 1597
-- ============================================================================
-- 0064_maintenance.sql — Tools → Maintenance & Coming soon
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0064_maintenance.sql.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_mode','off','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_design','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_ends_at','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_auto_off','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_key','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_allow_paths','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_allow_ips','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_frame','full','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_retry_hours','1','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maintenance','maintenance_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());
DELETE FROM settings WHERE `key` IN ('builder_maintenance', 'builder_maintenance_page');

-- legacy: 0065 tables 1545
-- ============================================================================
-- 0065_tables.sql — Tools → Tables
-- ============================================================================
--
-- One row per table. Columns, rows of cells, features, style and responsive
-- behaviour are one JSON document in `data`, read and made safe by
-- `vuuut_core::tables::{parse, normalise}`, so a save is one write.
--
--   name    what staff call it in the admin
--   slug    the handle themes use: {{table "price-list"}}; unique
--   status  active (shown wherever it is placed) | draft (shows nothing)
--   cols    how many columns, rows how many rows — copies kept so the list
--           can show them without parsing JSON
--   data    the document (MEDIUMTEXT here, TEXT on SQLite; read through `types::Text`)
--
-- The name is data_tables because TABLES is a MySQL keyword.
--
-- Posts and pages keep only a placeholder naming the table
-- (<div class="kg-card kg-table-card" data-table="…">), so editing a table
-- updates every page it is on, and deleting one removes it everywhere.

CREATE TABLE IF NOT EXISTS data_tables (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  status      VARCHAR(16) NOT NULL DEFAULT 'active',
  cols        BIGINT NOT NULL DEFAULT 0,
  rows_count  BIGINT NOT NULL DEFAULT 0,
  data        MEDIUMTEXT NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX data_tables_updated (updated_at)
);

-- legacy: 0066 network_address 344
-- 0066_network_address.sql — Social Networking's public pages move from
-- /community/ to /network/ by default. Only sites still on the old default
-- move; a chosen address is left alone. Old links redirect.
UPDATE settings SET value = 'network' WHERE `key` = 'community_base_path' AND (value = 'community' OR value = '' OR value IS NULL);

-- legacy: 0067 mega_menus 848
-- ============================================================================
-- 0067_mega_menus.sql — Tools → Navigations & Menus → Mega menus
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0067_mega_menus.sql; see there.

CREATE TABLE IF NOT EXISTS mega_menus (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  items       BIGINT NOT NULL DEFAULT 0,
  data        MEDIUMTEXT NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX mega_menus_updated (updated_at)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'site','mega_menu_primary','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0068 menu_options 385
-- Tools → Navigations & Menus, two more settings (see the SQLite twin).
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'multilingual','navigation_locales_shared','[]','array',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'site','navigation_extra','[]','array',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0069 collection_parent 215
-- Store collections in two levels (see the SQLite twin).
ALTER TABLE ecom_collections ADD COLUMN parent_id VARCHAR(24) NOT NULL DEFAULT '';
CREATE INDEX ecom_collections_parent_idx ON ecom_collections (parent_id);

-- legacy: 0070 backup_keep 543
-- ============================================================================
-- 0070_backup_keep.sql — how many backups are kept
-- ============================================================================
--
-- Until now always ten (vuuut_api::backups::MAX_BACKUPS); Backup & Migration
-- lets the site choose. Read by vuuut_api::backups::keep.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'backups','backup_keep','10','number',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0071 announcements_comments 1717
-- ============================================================================
-- 0071_announcements_comments.sql — many announcements; finer comment rules
-- ============================================================================
--
-- See the SQLite copy for what each column means.
CREATE TABLE IF NOT EXISTS announcements (
  id          VARCHAR(24) PRIMARY KEY,
  title       VARCHAR(191) NOT NULL,
  content     MEDIUMTEXT NOT NULL,
  background  VARCHAR(16) NOT NULL DEFAULT 'dark',
  visibility  VARCHAR(191) NOT NULL DEFAULT '[]',
  starts_at   VARCHAR(32),
  ends_at     VARCHAR(32),
  status      VARCHAR(16) NOT NULL DEFAULT 'on',
  priority    BIGINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX announcements_status (status)
);

INSERT INTO announcements (id,title,content,background,visibility,status,priority,created_at,updated_at)
SELECT lower(hex(RANDOM_BYTES(12))),'Announcement',c.value,
  COALESCE((SELECT b.value FROM settings b WHERE b.`key`='announcement_background'),'dark'),
  COALESCE((SELECT v.value FROM settings v WHERE v.`key`='announcement_visibility'),'[]'),
  'on',0,UTC_TIMESTAMP(),UTC_TIMESTAMP()
FROM settings c WHERE c.`key`='announcement_content' AND c.value IS NOT NULL AND c.value <> '';

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'comments','comments_tiers','[]','array',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'comments','comments_visibility','everyone','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'comments','comments_last_audience','all','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0072 builder_vbuilder_rename 1074
-- The page builder's imported-layout metadata was keyed "elementor" and its
-- opaque widget kind was "elementor-widget"; both are now "vbuilder". Cached
-- HTML is redrawn on start (the style marker moved to data-vb-vbuilder="7"),
-- so only the class name of the opaque widget is patched here.
UPDATE builder_layouts SET data = REPLACE(REPLACE(data, '"elementor-widget"', '"vbuilder-widget"'), '"elementor":', '"vbuilder":')
 WHERE data LIKE '%elementor%';
UPDATE builder_layouts SET html = REPLACE(html, 'vb-w-elementor-widget', 'vb-w-vbuilder-widget')
 WHERE html LIKE '%vb-w-elementor-widget%';
UPDATE builder_templates SET data = REPLACE(REPLACE(data, '"elementor-widget"', '"vbuilder-widget"'), '"elementor":', '"vbuilder":')
 WHERE data LIKE '%elementor%';
UPDATE builder_templates SET html = REPLACE(html, 'vb-w-elementor-widget', 'vb-w-vbuilder-widget')
 WHERE html LIKE '%vb-w-elementor-widget%';
UPDATE builder_revisions SET data = REPLACE(REPLACE(data, '"elementor-widget"', '"vbuilder-widget"'), '"elementor":', '"vbuilder":')
 WHERE data LIKE '%elementor%';

-- legacy: 0073 ims 16822
-- ============================================================================
-- 0073_ims.sql — Apps → Institute Management System
-- ============================================================================
--
-- One institute — a school, a college or a university — run from the admin
-- and shown on the site. The rules for every column are `vuuut_core::ims`.
--
-- `ims_sessions` — academic years ("2026–27"). One is `current`.
--
-- `ims_departments` — faculties and departments (a school uses them for its
--   subject departments). `parent_id` nests a department under a faculty.
--   kind        faculty | department | office
--
-- `ims_programs` — what a student is admitted to: a class or grade at a
--   school ("Grade 6"), a programme at a college or university ("BSc
--   Computer Science"). `admissions_open` puts it on the admissions form;
--   `public` on the site.
--
-- `ims_sections` — a program's group for one session: "Grade 6 · A",
--   "BSc CS · 2026 batch". `teacher_id` is the class teacher or adviser.
--
-- `ims_subjects` — subjects (school) or courses (college, university).
--   `lms_course_id` links one to a course in Apps → LMS, which is how its
--   online lessons reach the student portal.
--
-- `ims_staff` — teachers, faculty and office staff. `public` puts a person
--   in the site's faculty directory.
--
-- `ims_students` — enrolled students. Personal data: staff only, never
--   public. A student reaches their own record through the portal by signing
--   in as a member with the student's or guardian's email. `member_id` is
--   set when staff give portal access from the admin.
--   status      active | graduated | left | suspended
--
-- `ims_applications` — admission applications sent from the site.
--   status      new | reviewing | accepted | rejected | enrolled
--   ref         the applicant's application number (APP-2026-0001)
--
-- `ims_timetable` — one weekly period: day 1 (Monday) … 7, HH:MM times.
--
-- `ims_attendance` — one student on one day (YYYY-MM-DD).
--   status      present | absent | late | excused
--
-- `ims_exams`, `ims_marks` — an exam (a term test, a midterm, a final) and
--   the score each student got in each subject. `published` shows results
--   in the portal and the public result lookup.
--
-- `ims_grades` — the grade scale: a letter from a minimum percentage, with
--   a grade point.
--
-- `ims_fee_plans`, `ims_invoices`, `ims_payments` — fees. A plan can be
--   linked to a store product (`product_id`, Apps → E-commerce): a paid
--   order for that product from a student's or guardian's email settles
--   that student's oldest open invoice of the plan.
--   invoice status   unpaid | partial | paid | void
--
-- `ims_notices` — the notice board. audience: public | students | staff.
--
-- `ims_calendar` — the academic calendar: terms, holidays, exams, events.
--
-- Ships switched off: no public pages until somebody turns them on.

CREATE TABLE IF NOT EXISTS ims_sessions (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  starts_on   VARCHAR(12) NOT NULL DEFAULT '',
  ends_on     VARCHAR(12) NOT NULL DEFAULT '',
  is_current  SMALLINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_departments (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(191) NOT NULL UNIQUE,
  kind        VARCHAR(20) NOT NULL DEFAULT 'department',
  parent_id   VARCHAR(24) NULL,
  head_id     VARCHAR(24) NULL,
  summary     VARCHAR(400) NOT NULL DEFAULT '',
  description MEDIUMTEXT NULL,
  image       VARCHAR(500) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  phone       VARCHAR(40) NOT NULL DEFAULT '',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_programs (
  id              VARCHAR(24) PRIMARY KEY,
  name            VARCHAR(191) NOT NULL,
  slug            VARCHAR(191) NOT NULL UNIQUE,
  code            VARCHAR(40) NOT NULL DEFAULT '',
  department_id   VARCHAR(24) NULL,
  level           VARCHAR(80) NOT NULL DEFAULT '',
  duration        VARCHAR(60) NOT NULL DEFAULT '',
  credits         INT NOT NULL DEFAULT 0,
  seats           INT NOT NULL DEFAULT 0,
  fee_label       VARCHAR(120) NOT NULL DEFAULT '',
  summary         VARCHAR(400) NOT NULL DEFAULT '',
  description     MEDIUMTEXT NULL,
  eligibility     MEDIUMTEXT NULL,
  image           VARCHAR(500) NOT NULL DEFAULT '',
  admissions_open SMALLINT NOT NULL DEFAULT 1,
  public          SMALLINT NOT NULL DEFAULT 1,
  sort_order      INT NOT NULL DEFAULT 0,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL,
  INDEX ims_programs_department_idx (department_id)
);

CREATE TABLE IF NOT EXISTS ims_sections (
  id          VARCHAR(24) PRIMARY KEY,
  program_id  VARCHAR(24) NOT NULL,
  session_id  VARCHAR(24) NULL,
  name        VARCHAR(191) NOT NULL,
  room        VARCHAR(60) NOT NULL DEFAULT '',
  teacher_id  VARCHAR(24) NULL,
  capacity    INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX ims_sections_program_idx (program_id, session_id)
);

CREATE TABLE IF NOT EXISTS ims_subjects (
  id            VARCHAR(24) PRIMARY KEY,
  code          VARCHAR(40) NOT NULL DEFAULT '',
  name          VARCHAR(191) NOT NULL,
  program_id    VARCHAR(24) NULL,
  credits       INT NOT NULL DEFAULT 0,
  kind          VARCHAR(20) NOT NULL DEFAULT 'core',
  teacher_id    VARCHAR(24) NULL,
  lms_course_id VARCHAR(24) NULL,
  summary       VARCHAR(400) NOT NULL DEFAULT '',
  sort_order    INT NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX ims_subjects_program_idx (program_id)
);

CREATE TABLE IF NOT EXISTS ims_staff (
  id             VARCHAR(24) PRIMARY KEY,
  name           VARCHAR(191) NOT NULL,
  slug           VARCHAR(191) NOT NULL UNIQUE,
  designation    VARCHAR(120) NOT NULL DEFAULT '',
  department_id  VARCHAR(24) NULL,
  kind           VARCHAR(20) NOT NULL DEFAULT 'teaching',
  email          VARCHAR(191) NOT NULL DEFAULT '',
  phone          VARCHAR(40) NOT NULL DEFAULT '',
  photo          VARCHAR(500) NOT NULL DEFAULT '',
  bio            MEDIUMTEXT NULL,
  qualifications VARCHAR(300) NOT NULL DEFAULT '',
  specialisation VARCHAR(200) NOT NULL DEFAULT '',
  joined_on      VARCHAR(12) NOT NULL DEFAULT '',
  status         VARCHAR(20) NOT NULL DEFAULT 'active',
  public         SMALLINT NOT NULL DEFAULT 1,
  sort_order     INT NOT NULL DEFAULT 0,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL,
  INDEX ims_staff_department_idx (department_id)
);

CREATE TABLE IF NOT EXISTS ims_students (
  id                VARCHAR(24) PRIMARY KEY,
  admission_no      VARCHAR(64) NOT NULL UNIQUE,
  roll_no           VARCHAR(40) NOT NULL DEFAULT '',
  name              VARCHAR(191) NOT NULL,
  email             VARCHAR(191) NOT NULL DEFAULT '',
  phone             VARCHAR(40) NOT NULL DEFAULT '',
  dob               VARCHAR(12) NOT NULL DEFAULT '',
  gender            VARCHAR(20) NOT NULL DEFAULT '',
  blood_group       VARCHAR(8) NOT NULL DEFAULT '',
  photo             VARCHAR(500) NOT NULL DEFAULT '',
  address           VARCHAR(400) NOT NULL DEFAULT '',
  guardian_name     VARCHAR(120) NOT NULL DEFAULT '',
  guardian_relation VARCHAR(40) NOT NULL DEFAULT '',
  guardian_phone    VARCHAR(40) NOT NULL DEFAULT '',
  guardian_email    VARCHAR(191) NOT NULL DEFAULT '',
  program_id        VARCHAR(24) NULL,
  section_id        VARCHAR(24) NULL,
  session_id        VARCHAR(24) NULL,
  status            VARCHAR(20) NOT NULL DEFAULT 'active',
  admitted_on       VARCHAR(12) NOT NULL DEFAULT '',
  member_id         VARCHAR(24) NULL,
  notes             MEDIUMTEXT NULL,
  created_at        VARCHAR(32) NOT NULL,
  updated_at        VARCHAR(32) NOT NULL,
  INDEX ims_students_section_idx (section_id, status),
  INDEX ims_students_program_idx (program_id, status),
  INDEX ims_students_email_idx (email),
  INDEX ims_students_guardian_idx (guardian_email)
);

CREATE TABLE IF NOT EXISTS ims_applications (
  id              VARCHAR(24) PRIMARY KEY,
  ref             VARCHAR(40) NOT NULL UNIQUE,
  program_id      VARCHAR(24) NULL,
  session_id      VARCHAR(24) NULL,
  name            VARCHAR(191) NOT NULL,
  email           VARCHAR(191) NOT NULL,
  phone           VARCHAR(40) NOT NULL DEFAULT '',
  dob             VARCHAR(12) NOT NULL DEFAULT '',
  gender          VARCHAR(20) NOT NULL DEFAULT '',
  address         VARCHAR(400) NOT NULL DEFAULT '',
  guardian_name   VARCHAR(120) NOT NULL DEFAULT '',
  guardian_phone  VARCHAR(40) NOT NULL DEFAULT '',
  guardian_email  VARCHAR(191) NOT NULL DEFAULT '',
  previous_school VARCHAR(200) NOT NULL DEFAULT '',
  previous_result VARCHAR(120) NOT NULL DEFAULT '',
  message         MEDIUMTEXT NULL,
  status          VARCHAR(20) NOT NULL DEFAULT 'new',
  student_id      VARCHAR(24) NULL,
  note            VARCHAR(400) NULL,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL,
  INDEX ims_applications_status_idx (status, created_at),
  INDEX ims_applications_email_idx (email)
);

CREATE TABLE IF NOT EXISTS ims_timetable (
  id          VARCHAR(24) PRIMARY KEY,
  section_id  VARCHAR(24) NOT NULL,
  day         INT NOT NULL,
  starts      VARCHAR(8) NOT NULL,
  ends        VARCHAR(8) NOT NULL,
  subject_id  VARCHAR(24) NULL,
  teacher_id  VARCHAR(24) NULL,
  room        VARCHAR(60) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  INDEX ims_timetable_section_idx (section_id, day)
);

CREATE TABLE IF NOT EXISTS ims_attendance (
  id          VARCHAR(24) PRIMARY KEY,
  section_id  VARCHAR(24) NULL,
  student_id  VARCHAR(24) NOT NULL,
  day         VARCHAR(12) NOT NULL,
  status      VARCHAR(20) NOT NULL DEFAULT 'present',
  note        VARCHAR(400) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  UNIQUE KEY ims_attendance_uq (student_id, day),
  INDEX ims_attendance_section_idx (section_id, day)
);

CREATE TABLE IF NOT EXISTS ims_exams (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  session_id  VARCHAR(24) NULL,
  program_id  VARCHAR(24) NULL,
  term        VARCHAR(80) NOT NULL DEFAULT '',
  starts_on   VARCHAR(12) NOT NULL DEFAULT '',
  ends_on     VARCHAR(12) NOT NULL DEFAULT '',
  max_marks   INT NOT NULL DEFAULT 100,
  weight      INT NOT NULL DEFAULT 100,
  published   SMALLINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_marks (
  id          VARCHAR(24) PRIMARY KEY,
  exam_id     VARCHAR(24) NOT NULL,
  student_id  VARCHAR(24) NOT NULL,
  subject_id  VARCHAR(24) NOT NULL,
  score       DOUBLE NOT NULL DEFAULT 0,
  absent      SMALLINT NOT NULL DEFAULT 0,
  remark      VARCHAR(200) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  UNIQUE KEY ims_marks_uq (exam_id, student_id, subject_id),
  INDEX ims_marks_student_idx (student_id)
);

CREATE TABLE IF NOT EXISTS ims_grades (
  id          VARCHAR(24) PRIMARY KEY,
  letter      VARCHAR(8) NOT NULL,
  min_percent INT NOT NULL DEFAULT 0,
  point       DOUBLE NOT NULL DEFAULT 0,
  remark      VARCHAR(200) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_fee_plans (
  id           VARCHAR(24) PRIMARY KEY,
  name         VARCHAR(191) NOT NULL,
  program_id   VARCHAR(24) NULL,
  amount_cents BIGINT NOT NULL DEFAULT 0,
  frequency    VARCHAR(20) NOT NULL DEFAULT 'term',
  product_id   VARCHAR(24) NULL,
  summary      VARCHAR(400) NOT NULL DEFAULT '',
  active       SMALLINT NOT NULL DEFAULT 1,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_invoices (
  id           VARCHAR(24) PRIMARY KEY,
  number       VARCHAR(40) NOT NULL UNIQUE,
  student_id   VARCHAR(24) NOT NULL,
  plan_id      VARCHAR(24) NULL,
  title        VARCHAR(191) NOT NULL,
  amount_cents BIGINT NOT NULL DEFAULT 0,
  paid_cents   BIGINT NOT NULL DEFAULT 0,
  issued_on    VARCHAR(12) NOT NULL DEFAULT '',
  due_on       VARCHAR(12) NOT NULL DEFAULT '',
  status       VARCHAR(20) NOT NULL DEFAULT 'unpaid',
  note         VARCHAR(400) NOT NULL DEFAULT '',
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL,
  INDEX ims_invoices_student_idx (student_id, status),
  INDEX ims_invoices_status_idx (status, due_on)
);

CREATE TABLE IF NOT EXISTS ims_payments (
  id           VARCHAR(24) PRIMARY KEY,
  invoice_id   VARCHAR(24) NOT NULL,
  student_id   VARCHAR(24) NOT NULL,
  amount_cents BIGINT NOT NULL DEFAULT 0,
  method       VARCHAR(20) NOT NULL DEFAULT 'cash',
  reference    VARCHAR(120) NOT NULL DEFAULT '',
  paid_on      VARCHAR(12) NOT NULL DEFAULT '',
  order_id     VARCHAR(24) NULL,
  note         VARCHAR(400) NOT NULL DEFAULT '',
  created_at   VARCHAR(32) NOT NULL,
  INDEX ims_payments_invoice_idx (invoice_id),
  INDEX ims_payments_paid_idx (paid_on)
);

CREATE TABLE IF NOT EXISTS ims_notices (
  id           VARCHAR(24) PRIMARY KEY,
  title        VARCHAR(191) NOT NULL,
  slug         VARCHAR(191) NOT NULL UNIQUE,
  category     VARCHAR(20) NOT NULL DEFAULT 'general',
  summary      VARCHAR(400) NOT NULL DEFAULT '',
  body         MEDIUMTEXT NULL,
  audience     VARCHAR(20) NOT NULL DEFAULT 'public',
  pinned       SMALLINT NOT NULL DEFAULT 0,
  attachment   VARCHAR(500) NOT NULL DEFAULT '',
  status       VARCHAR(20) NOT NULL DEFAULT 'published',
  published_at VARCHAR(32) NULL,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL,
  INDEX ims_notices_published_idx (status, published_at)
);

CREATE TABLE IF NOT EXISTS ims_calendar (
  id          VARCHAR(24) PRIMARY KEY,
  title       VARCHAR(191) NOT NULL,
  kind        VARCHAR(20) NOT NULL DEFAULT 'event',
  starts_on   VARCHAR(12) NOT NULL,
  ends_on     VARCHAR(12) NOT NULL DEFAULT '',
  summary     VARCHAR(400) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX ims_calendar_starts_idx (starts_on)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'ims','ims_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_type','school','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_name','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_tagline','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_about','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_logo','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_cover','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_established','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_accreditation','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_address','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_phone','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_head_name','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_head_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_head_photo','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_head_message','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_base_path','institute','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_admissions','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_results','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_portal','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_show_staff','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_pass_percent','40','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_applicant_email','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0074 polls 2701
-- ============================================================================
-- 0074_polls.sql — Tools → Polls
-- ============================================================================
--
-- polls        one row per poll. The question, answers and every setting
--              are one JSON document in `data`, read and made safe by
--              `vuuut_core::polls::{parse, normalise}`. `kind`, `starts_at`,
--              `ends_at` and `votes` are copies kept so the list can sort and
--              count without parsing JSON.
--                status   draft (shows nowhere) | active | closed (stopped by
--                         hand; shows what "after it ends" says)
--                starts_at / ends_at  UTC 'YYYY-MM-DD HH:MM:SS', '' = none
-- poll_votes   one row per ballot: who (a hash — of the member's id, or of
--              a random browser cookie — never the address or the cookie
--              itself), the network hash used for "one vote per network",
--              any written answer, and the page it came from.
-- poll_picks   one row per answer chosen on a ballot (a ranking keeps each
--              answer's position), so results are a GROUP BY.
--
-- Posts and pages keep only a placeholder naming the poll
-- (<div class="kg-card kg-poll-card" data-poll="…">).

CREATE TABLE IF NOT EXISTS polls (
  id            VARCHAR(24) PRIMARY KEY,
  name          VARCHAR(191) NOT NULL,
  slug          VARCHAR(80) NOT NULL UNIQUE,
  status        VARCHAR(16) NOT NULL DEFAULT 'draft',
  kind          VARCHAR(16) NOT NULL DEFAULT 'single',
  starts_at     VARCHAR(32) NOT NULL DEFAULT '',
  ends_at       VARCHAR(32) NOT NULL DEFAULT '',
  votes         BIGINT NOT NULL DEFAULT 0,
  last_vote_at  VARCHAR(32) NOT NULL DEFAULT '',
  data          MEDIUMTEXT NOT NULL,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX polls_updated (updated_at)
);

CREATE TABLE IF NOT EXISTS poll_votes (
  id          VARCHAR(24) PRIMARY KEY,
  poll_id     VARCHAR(24) NOT NULL,
  voter       VARCHAR(64) NOT NULL,
  member_id   VARCHAR(24) NOT NULL DEFAULT '',
  net         VARCHAR(64) NOT NULL DEFAULT '',
  answer      VARCHAR(2000) NOT NULL DEFAULT '',
  page        VARCHAR(191) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  INDEX poll_votes_voter (poll_id, voter),
  INDEX poll_votes_net (poll_id, net),
  INDEX poll_votes_time (poll_id, created_at)
);

CREATE TABLE IF NOT EXISTS poll_picks (
  vote_id   VARCHAR(24) NOT NULL,
  poll_id   VARCHAR(24) NOT NULL,
  choice    VARCHAR(16) NOT NULL,
  position  BIGINT NOT NULL DEFAULT 0,
  INDEX poll_picks_poll (poll_id, choice),
  INDEX poll_picks_vote (vote_id)
);

-- legacy: 0075 ims_weekend 802
-- ============================================================================
-- 0075_ims_weekend.sql — Apps → Institute: the school week
-- ============================================================================
--
-- ims_weekend  the weekly days off, Monday = 1 … Sunday = 7, comma-separated
--              ("6,7" Saturday and Sunday; "5,6" Friday and Saturday; "none"
--              for a seven-day week). Read by `vuuut_core::ims::parse_weekend`;
--              the timetable, registers, portal and sample data follow it.
--              The default keeps the behaviour from before the setting.

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'ims','ims_weekend','6,7','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0076 notices 4864
-- ============================================================================
-- 0076_notices.sql — Tools → Notice board
-- ============================================================================
--
-- A notice board for any site that publishes circulars: a school's notices,
-- a ministry's orders, an NGO's tenders. Separate from the Institute app's
-- own `ims_notices` (which serves its portal audiences).
--
-- notice_boards      a site can have several boards — Notices, Tenders,
--                    Recruitment — each at its own address (`path`, one to
--                    three segments: "notices", "tenders", "about/circulars")
--                    with its own introduction and settings. A hidden board
--                    shows nowhere.
-- notices            one row per notice, on one board.
--                      status       draft | published
--                      published_at UTC 'YYYY-MM-DD HH:MM:SS'; in the future =
--                                   scheduled (shown from then on)
--                      expires_on   'YYYY-MM-DD' or ''; after it the notice
--                                   moves to the archive
--                      priority     normal | important | urgent
--                      reference    the memo / circular number, free text
--                      issued_by    the office or person issuing it
--                      audience     who it is for, free text ("Parents")
-- notice_categories  a board's sections, with a tint.
-- notice_files       the downloads on a notice. The bytes are in
--                    content/files/ (the media library's file family); the
--                    row keeps the visitor-facing name, type, size and a
--                    download count. `family` (pdf, doc, sheet, slides,
--                    image, archive, text) is what the list filters on.
--
-- Counts are BIGINT on MySQL and added up in Rust, never with SUM().

CREATE TABLE IF NOT EXISTS notice_boards (
  id           VARCHAR(24) PRIMARY KEY,
  name         VARCHAR(120) NOT NULL,
  path         VARCHAR(80) NOT NULL UNIQUE,
  intro        VARCHAR(500) NOT NULL DEFAULT '',
  visible      BIGINT NOT NULL DEFAULT 1,
  archive      BIGINT NOT NULL DEFAULT 1,
  show_counts  BIGINT NOT NULL DEFAULT 0,
  per_page     BIGINT NOT NULL DEFAULT 20,
  new_days     BIGINT NOT NULL DEFAULT 7,
  sort_order   BIGINT NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS notice_categories (
  id           VARCHAR(24) PRIMARY KEY,
  board_id     VARCHAR(24) NOT NULL DEFAULT '',
  name         VARCHAR(120) NOT NULL,
  slug         VARCHAR(120) NOT NULL,
  description  VARCHAR(500) NOT NULL DEFAULT '',
  tint         VARCHAR(16) NOT NULL DEFAULT 'blue',
  sort_order   BIGINT NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE INDEX notice_categories_board ON notice_categories(board_id, slug);

CREATE TABLE IF NOT EXISTS notices (
  id            VARCHAR(24) PRIMARY KEY,
  title         VARCHAR(191) NOT NULL,
  slug          VARCHAR(191) NOT NULL UNIQUE,
  board_id      VARCHAR(24) NOT NULL DEFAULT '',
  summary       VARCHAR(500) NOT NULL DEFAULT '',
  body          MEDIUMTEXT,
  category_id   VARCHAR(24) NOT NULL DEFAULT '',
  reference     VARCHAR(120) NOT NULL DEFAULT '',
  issued_by     VARCHAR(160) NOT NULL DEFAULT '',
  audience      VARCHAR(160) NOT NULL DEFAULT '',
  priority      VARCHAR(16) NOT NULL DEFAULT 'normal',
  pinned        BIGINT NOT NULL DEFAULT 0,
  status        VARCHAR(16) NOT NULL DEFAULT 'draft',
  published_at  VARCHAR(32) NOT NULL DEFAULT '',
  expires_on    VARCHAR(10) NOT NULL DEFAULT '',
  views         BIGINT NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX notices_live ON notices(board_id, status, published_at);
CREATE INDEX notices_category ON notices(category_id);

CREATE TABLE IF NOT EXISTS notice_files (
  id          VARCHAR(24) PRIMARY KEY,
  notice_id   VARCHAR(24) NOT NULL,
  name        VARCHAR(191) NOT NULL,
  ext         VARCHAR(12) NOT NULL DEFAULT '',
  family      VARCHAR(16) NOT NULL DEFAULT 'file',
  size        BIGINT NOT NULL DEFAULT 0,
  path        VARCHAR(400) NOT NULL DEFAULT '',
  url         VARCHAR(500) NOT NULL,
  downloads   BIGINT NOT NULL DEFAULT 0,
  sort_order  BIGINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX notice_files_notice ON notice_files(notice_id, sort_order);
CREATE INDEX notice_files_family ON notice_files(family);

-- legacy: 0077 notice_dates 240
-- Tools → Notice board: memo dates and deadline wording (see the SQLite twin).
ALTER TABLE notices ADD COLUMN issued_on VARCHAR(10) NOT NULL DEFAULT '';
ALTER TABLE notice_boards ADD COLUMN deadline VARCHAR(16) NOT NULL DEFAULT 'valid';

-- legacy: 0078 ims_notices_to_notice_board 5143
-- The Institute app's notices move to Tools → Notice board, and ims_notices
-- is dropped (see the SQLite twin for where each notice goes).

UPDATE ims_notices SET audience = 'public' WHERE audience NOT IN ('students', 'staff');
UPDATE ims_notices SET category = 'general' WHERE category NOT IN ('general', 'admission', 'exam', 'academic', 'holiday', 'event');

CREATE TEMPORARY TABLE ims_audience_board (
  audience VARCHAR(16), path VARCHAR(80), name VARCHAR(120), visible INTEGER, label VARCHAR(160), sort_order INTEGER
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT INTO ims_audience_board VALUES
  ('public',   'notices',         'Notices',         1, '',                     0),
  ('students', 'student-notices', 'Student notices', 0, 'Students & guardians', 90),
  ('staff',    'staff-notices',   'Staff notices',   0, 'Staff',                91);

CREATE TEMPORARY TABLE ims_category_map (
  category VARCHAR(16), name VARCHAR(120), slug VARCHAR(120), tint VARCHAR(16), sort_order INTEGER
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT INTO ims_category_map VALUES
  ('general',   'General',         'general',       'slate',  0),
  ('admission', 'Admissions',      'admissions',    'blue',   1),
  ('exam',      'Exams & results', 'exams-results', 'purple', 2),
  ('academic',  'Academic',        'academic',      'teal',   3),
  ('holiday',   'Holidays',        'holidays',      'green',  4),
  ('event',     'Events',          'events',        'amber',  5);

-- the boards
INSERT INTO notice_boards (id, name, path, intro, visible, archive, show_counts, per_page, new_days, deadline, sort_order, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), a.name, a.path, '', a.visible, 1, 0, 20, 7, 'valid', a.sort_order,
       DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s')
FROM ims_audience_board a
WHERE EXISTS (SELECT 1 FROM ims_notices n WHERE n.audience = a.audience)
  AND NOT EXISTS (SELECT 1 FROM notice_boards b WHERE b.path = a.path);

-- the categories each board needs
INSERT INTO notice_categories (id, board_id, name, slug, description, tint, sort_order, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), b.id, m.name, m.slug, '', m.tint, m.sort_order,
       DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s')
FROM (SELECT DISTINCT audience, category FROM ims_notices) u
JOIN ims_audience_board a ON a.audience = u.audience
JOIN notice_boards b ON b.path = a.path
JOIN ims_category_map m ON m.category = u.category
WHERE NOT EXISTS (SELECT 1 FROM notice_categories c WHERE c.board_id = b.id AND c.slug = m.slug);

-- the notices
INSERT INTO notices (id, title, slug, board_id, summary, body, category_id, reference, issued_by, audience, priority, pinned, status, published_at, expires_on, views, created_at, updated_at)
SELECT n.id, n.title,
       CASE WHEN EXISTS (SELECT 1 FROM notices x WHERE x.slug = n.slug) THEN CONCAT(n.slug, '-', SUBSTRING(n.id, 1, 6)) ELSE n.slug END,
       b.id, n.summary, n.body, COALESCE(c.id, ''), '', '', a.label, 'normal', n.pinned, n.status,
       COALESCE(n.published_at, ''), '', 0, n.created_at, n.updated_at
FROM ims_notices n
JOIN ims_audience_board a ON a.audience = n.audience
JOIN notice_boards b ON b.path = a.path
JOIN ims_category_map m ON m.category = n.category
LEFT JOIN notice_categories c ON c.board_id = b.id AND c.slug = m.slug
WHERE NOT EXISTS (SELECT 1 FROM notices y WHERE y.id = n.id);

-- an attachment link becomes the notice's file, its type read from the address
INSERT INTO notice_files (id, notice_id, name, ext, family, size, path, url, downloads, sort_order, created_at)
SELECT lower(hex(RANDOM_BYTES(12))), n.id, 'Attachment',
       CASE WHEN n.u LIKE '%.pdf' THEN 'pdf' WHEN n.u LIKE '%.docx' THEN 'docx' WHEN n.u LIKE '%.doc' THEN 'doc'
            WHEN n.u LIKE '%.xlsx' THEN 'xlsx' WHEN n.u LIKE '%.xls' THEN 'xls' WHEN n.u LIKE '%.csv' THEN 'csv'
            WHEN n.u LIKE '%.pptx' THEN 'pptx' WHEN n.u LIKE '%.ppt' THEN 'ppt'
            WHEN n.u LIKE '%.jpg' THEN 'jpg' WHEN n.u LIKE '%.jpeg' THEN 'jpeg' WHEN n.u LIKE '%.png' THEN 'png'
            WHEN n.u LIKE '%.zip' THEN 'zip' WHEN n.u LIKE '%.txt' THEN 'txt' ELSE '' END,
       CASE WHEN n.u LIKE '%.pdf' THEN 'pdf' WHEN n.u LIKE '%.doc' OR n.u LIKE '%.docx' THEN 'doc'
            WHEN n.u LIKE '%.xls' OR n.u LIKE '%.xlsx' OR n.u LIKE '%.csv' THEN 'sheet'
            WHEN n.u LIKE '%.ppt' OR n.u LIKE '%.pptx' THEN 'slides'
            WHEN n.u LIKE '%.jpg' OR n.u LIKE '%.jpeg' OR n.u LIKE '%.png' THEN 'image'
            WHEN n.u LIKE '%.zip' THEN 'archive' WHEN n.u LIKE '%.txt' THEN 'text' ELSE 'file' END,
       0, '', n.attachment, 0, 0, n.created_at
FROM (SELECT id, attachment, created_at, LOWER(attachment) AS u FROM ims_notices WHERE attachment <> '') n
WHERE EXISTS (SELECT 1 FROM notices x WHERE x.id = n.id)
  AND NOT EXISTS (SELECT 1 FROM notice_files y WHERE y.notice_id = n.id);

DROP TEMPORARY TABLE ims_audience_board;
DROP TEMPORARY TABLE ims_category_map;
DROP TABLE ims_notices;

-- legacy: 0079 reviews_calendars_maps 9768
-- ============================================================================
-- 0079_reviews_calendars_maps.sql — Tools → Reviews, Calendars and Maps
-- ============================================================================
--
-- The MySQL twin of sqlite/0079; the column notes are there. Several apps
-- kept their own reviews, calendar and maps (LMS course reviews, podcast
-- listener reviews, portfolio testimonials, the Institute's academic
-- calendar, a map embed of their own in Directory, Properties and Events).
-- Three tools now do those jobs and the apps use them.
--
-- Booleans are SMALLINT and text read back is VARCHAR (the Any driver reads
-- neither TINYINT nor TEXT). A review's body is capped at 5,000 characters;
-- longer quotes from portfolio_testimonials are cut there.

CREATE TABLE IF NOT EXISTS reviews (
  id          VARCHAR(24) PRIMARY KEY,
  subject     VARCHAR(20) NOT NULL DEFAULT 'site',
  subject_id  VARCHAR(24) NOT NULL DEFAULT '',
  member_id   VARCHAR(24) NOT NULL DEFAULT '',
  author      VARCHAR(120) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  role        VARCHAR(120) NOT NULL DEFAULT '',
  company     VARCHAR(120) NOT NULL DEFAULT '',
  photo       VARCHAR(500) NOT NULL DEFAULT '',
  rating      INT NOT NULL DEFAULT 5,
  title       VARCHAR(160) NOT NULL DEFAULT '',
  body        VARCHAR(5000) NOT NULL DEFAULT '',
  source      VARCHAR(20) NOT NULL DEFAULT 'site',
  status      VARCHAR(20) NOT NULL DEFAULT 'published',
  featured    SMALLINT NOT NULL DEFAULT 0,
  sort_order  INT NOT NULL DEFAULT 0,
  reply       VARCHAR(2000) NOT NULL DEFAULT '',
  replied_at  VARCHAR(32) NOT NULL DEFAULT '',
  ip_hash     VARCHAR(64) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX reviews_subject_idx ON reviews(subject, subject_id, status);
CREATE INDEX reviews_status_idx ON reviews(status, created_at);

CREATE TABLE IF NOT EXISTS calendars (
  id            VARCHAR(24) PRIMARY KEY,
  name          VARCHAR(120) NOT NULL,
  slug          VARCHAR(120) NOT NULL UNIQUE,
  description   VARCHAR(500) NOT NULL DEFAULT '',
  tint          VARCHAR(16) NOT NULL DEFAULT 'blue',
  public        SMALLINT NOT NULL DEFAULT 1,
  default_view  VARCHAR(10) NOT NULL DEFAULT 'month',
  week_start    INT NOT NULL DEFAULT 1,
  events        SMALLINT NOT NULL DEFAULT 0,
  app           VARCHAR(20) NOT NULL DEFAULT '',
  sort_order    INT NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS calendar_entries (
  id           VARCHAR(24) PRIMARY KEY,
  calendar_id  VARCHAR(24) NOT NULL,
  title        VARCHAR(200) NOT NULL,
  kind         VARCHAR(20) NOT NULL DEFAULT 'event',
  starts_on    VARCHAR(10) NOT NULL,
  ends_on      VARCHAR(10) NOT NULL DEFAULT '',
  start_time   VARCHAR(5) NOT NULL DEFAULT '',
  end_time     VARCHAR(5) NOT NULL DEFAULT '',
  location     VARCHAR(300) NOT NULL DEFAULT '',
  url          VARCHAR(500) NOT NULL DEFAULT '',
  summary      VARCHAR(2000) NOT NULL DEFAULT '',
  recur        VARCHAR(10) NOT NULL DEFAULT 'none',
  recur_until  VARCHAR(10) NOT NULL DEFAULT '',
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX calendar_entries_cal_idx ON calendar_entries(calendar_id, starts_on);

CREATE TABLE IF NOT EXISTS maps (
  id             VARCHAR(24) PRIMARY KEY,
  name           VARCHAR(120) NOT NULL,
  slug           VARCHAR(120) NOT NULL UNIQUE,
  status         VARCHAR(10) NOT NULL DEFAULT 'active',
  style          VARCHAR(16) NOT NULL DEFAULT '',
  height         INT NOT NULL DEFAULT 420,
  zoom           INT NOT NULL DEFAULT 0,
  center_lat     VARCHAR(24) NOT NULL DEFAULT '',
  center_lng     VARCHAR(24) NOT NULL DEFAULT '',
  source         VARCHAR(16) NOT NULL DEFAULT 'places',
  source_filter  VARCHAR(120) NOT NULL DEFAULT '',
  show_list      SMALLINT NOT NULL DEFAULT 1,
  search         SMALLINT NOT NULL DEFAULT 0,
  scroll_zoom    SMALLINT NOT NULL DEFAULT 0,
  pin_tint       VARCHAR(16) NOT NULL DEFAULT '',
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS map_places (
  id           VARCHAR(24) PRIMARY KEY,
  map_id       VARCHAR(24) NOT NULL,
  title        VARCHAR(160) NOT NULL,
  latitude     VARCHAR(24) NOT NULL DEFAULT '',
  longitude    VARCHAR(24) NOT NULL DEFAULT '',
  address      VARCHAR(300) NOT NULL DEFAULT '',
  description  VARCHAR(1000) NOT NULL DEFAULT '',
  url          VARCHAR(500) NOT NULL DEFAULT '',
  phone        VARCHAR(60) NOT NULL DEFAULT '',
  image        VARCHAR(500) NOT NULL DEFAULT '',
  tint         VARCHAR(16) NOT NULL DEFAULT '',
  category     VARCHAR(80) NOT NULL DEFAULT '',
  sort_order   INT NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX map_places_map_idx ON map_places(map_id, sort_order);

ALTER TABLE event_venues ADD COLUMN latitude VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE event_venues ADD COLUMN longitude VARCHAR(24) NOT NULL DEFAULT '';

-- reviews from the apps

INSERT INTO reviews (id, subject, subject_id, member_id, author, email, rating, title, body, source, status, created_at, updated_at)
SELECT r.id, 'course', r.course_id, r.member_id, COALESCE(NULLIF(m.name, ''), 'A student'), COALESCE(m.email, ''),
       r.rating, r.title, LEFT(COALESCE(r.body, ''), 5000), 'site',
       CASE WHEN r.status IN ('pending', 'published', 'hidden') THEN r.status ELSE 'hidden' END,
       r.created_at, r.updated_at
FROM lms_reviews r
LEFT JOIN members m ON m.id = r.member_id
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = r.id);

INSERT INTO reviews (id, subject, subject_id, author, rating, title, body, source, status, featured, created_at, updated_at)
SELECT p.id, 'show', p.show_id, p.author, p.rating, LEFT(p.title, 160), LEFT(COALESCE(p.body, ''), 5000),
       CASE WHEN p.source IN ('apple', 'spotify', 'email', 'social') THEN p.source ELSE 'other' END,
       'published', p.featured, p.created_at, p.created_at
FROM podcast_reviews p
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = p.id);

INSERT INTO reviews (id, subject, subject_id, author, role, company, photo, rating, body, source, status, featured, sort_order, created_at, updated_at)
SELECT t.id,
       CASE WHEN COALESCE(t.project_id, '') <> '' THEN 'project' ELSE 'site' END,
       COALESCE(t.project_id, ''), t.author, t.role, t.company, t.photo, t.rating, LEFT(COALESCE(t.quote, ''), 5000),
       'direct', 'published', t.featured, t.sort_order, t.created_at, t.updated_at
FROM portfolio_testimonials t
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = t.id);

-- the Institute's academic calendar

INSERT INTO calendars (id, name, slug, description, tint, public, default_view, week_start, events, app, sort_order, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'Academic calendar',
       CASE WHEN EXISTS (SELECT 1 FROM (SELECT slug FROM calendars) c WHERE c.slug = 'academic-calendar') THEN CONCAT('academic-calendar-', lower(hex(RANDOM_BYTES(2)))) ELSE 'academic-calendar' END,
       'Term dates, exams, holidays and admissions.', 'purple', 1, 'list', 1, 0, 'ims', 0,
       DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s')
FROM DUAL
WHERE EXISTS (SELECT 1 FROM ims_calendar)
  AND NOT EXISTS (SELECT 1 FROM (SELECT app FROM calendars) c WHERE c.app = 'ims');

INSERT INTO calendar_entries (id, calendar_id, title, kind, starts_on, ends_on, summary, created_at, updated_at)
SELECT e.id, c.id, LEFT(e.title, 200),
       CASE WHEN e.kind IN ('term', 'exam', 'holiday', 'event', 'admission') THEN e.kind ELSE 'event' END,
       e.starts_on, CASE WHEN e.ends_on = e.starts_on THEN '' ELSE e.ends_on END, LEFT(e.summary, 2000), e.created_at, e.updated_at
FROM ims_calendar e
JOIN calendars c ON c.app = 'ims'
WHERE NOT EXISTS (SELECT 1 FROM calendar_entries x WHERE x.id = e.id);

-- settings

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'reviews','reviews_collect','anyone','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'reviews','reviews_moderate','visitors','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'reviews','reviews_courses','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maps','maps_style','voyager','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maps','maps_pin','red','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maps','maps_scroll_zoom','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- MySQL will not read the table an UPDATE writes, except through a derived table.
UPDATE settings SET value = COALESCE((SELECT v FROM (SELECT value AS v FROM settings WHERE `key` = 'lms_reviews') old), 'true') WHERE `key` = 'reviews_courses';
UPDATE settings SET value = 'all' WHERE `key` = 'reviews_moderate'
  AND EXISTS (SELECT 1 FROM (SELECT value FROM settings WHERE `key` = 'lms_moderate_reviews') old WHERE old.value = 'true');
DELETE FROM settings WHERE `key` IN ('lms_reviews', 'lms_moderate_reviews');

DROP TABLE IF EXISTS lms_reviews;
DROP TABLE IF EXISTS podcast_reviews;
DROP TABLE IF EXISTS portfolio_testimonials;
DROP TABLE IF EXISTS ims_calendar;

-- legacy: 0080 people 4598
-- ============================================================================
-- 0080_people.sql — Tools → Team & People
-- ============================================================================
--
-- The MySQL twin of sqlite/0080; the column notes are there. Five apps kept
-- their own people (Booking staff, Real Estate agents, podcast hosts and
-- guests, the portfolio team, Institute staff). The profile now lives once
-- in `people`; each app row links to it with person_id and keeps its own
-- columns as a copy the person's saves refresh.
--
-- Text read back is VARCHAR (the Any driver reads no TEXT): a bio is capped
-- at 5,000 characters and the links at 2,000.

CREATE TABLE IF NOT EXISTS people (
  id          VARCHAR(24) PRIMARY KEY,
  slug        VARCHAR(191) NOT NULL UNIQUE,
  name        VARCHAR(191) NOT NULL,
  title       VARCHAR(160) NOT NULL DEFAULT '',
  bio         VARCHAR(5000) NOT NULL DEFAULT '',
  photo       VARCHAR(500) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  phone       VARCHAR(40) NOT NULL DEFAULT '',
  website     VARCHAR(500) NOT NULL DEFAULT '',
  links       VARCHAR(2000) NOT NULL DEFAULT '',
  status      VARCHAR(20) NOT NULL DEFAULT 'active',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX people_status_idx ON people(status, sort_order);

ALTER TABLE booking_staff ADD COLUMN person_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE property_agents ADD COLUMN person_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE podcast_people ADD COLUMN person_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE portfolio_team ADD COLUMN person_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE ims_staff ADD COLUMN person_id VARCHAR(24) NOT NULL DEFAULT '';

INSERT IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, designation, LEFT(COALESCE(bio, ''), 5000), photo, email, phone, '', '', 'active', sort_order, created_at, updated_at FROM ims_staff;
INSERT IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, title, LEFT(COALESCE(bio, ''), 5000), photo, email, phone, '', '', 'active', sort_order, created_at, updated_at FROM booking_staff;
INSERT IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, title, LEFT(COALESCE(bio, ''), 5000), photo, email, phone, website, '', 'active', sort_order, created_at, updated_at FROM property_agents;
INSERT IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, role, LEFT(COALESCE(bio, ''), 5000), photo, email, '', '', LEFT(COALESCE(links, ''), 2000), 'active', sort_order, created_at, updated_at FROM portfolio_team;
INSERT IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, LEFT(title, 160), LEFT(COALESCE(bio, ''), 5000), photo, '', '', website, LEFT(COALESCE(links, ''), 2000), 'active', 0, created_at, updated_at FROM podcast_people;

UPDATE ims_staff SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = ims_staff.id), (SELECT p.id FROM people p WHERE p.slug = ims_staff.slug), '');
UPDATE booking_staff SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = booking_staff.id), (SELECT p.id FROM people p WHERE p.slug = booking_staff.slug), '');
UPDATE property_agents SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = property_agents.id), (SELECT p.id FROM people p WHERE p.slug = property_agents.slug), '');
UPDATE portfolio_team SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = portfolio_team.id), (SELECT p.id FROM people p WHERE p.slug = portfolio_team.slug), '');
UPDATE podcast_people SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = podcast_people.id), (SELECT p.id FROM people p WHERE p.slug = podcast_people.slug), '');

CREATE INDEX booking_staff_person_idx ON booking_staff(person_id);
CREATE INDEX property_agents_person_idx ON property_agents(person_id);
CREATE INDEX podcast_people_person_idx ON podcast_people(person_id);
CREATE INDEX portfolio_team_person_idx ON portfolio_team(person_id);
CREATE INDEX ims_staff_person_idx ON ims_staff(person_id);

-- legacy: 0081 moderation 574
-- Tools → Moderation & Reports: one queue for what readers report in the
-- Forums, Social Networking and the comments. See the SQLite twin.
CREATE TABLE IF NOT EXISTS moderation_marks (
  id          VARCHAR(24) NOT NULL PRIMARY KEY,
  source      VARCHAR(20) NOT NULL,
  target_id   VARCHAR(24) NOT NULL,
  status      VARCHAR(20) NOT NULL DEFAULT 'resolved',
  note        VARCHAR(500) NOT NULL DEFAULT '',
  updated_at  VARCHAR(32) NOT NULL,
  UNIQUE KEY moderation_marks_target (source, target_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- legacy: 0082 members_in_sidebar 283
-- Settings → Membership → "Show Members in the sidebar". See the SQLite twin.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'members','members_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0083 apps_in_sidebar 1465
-- Each App's "Show in sidebar" switch. See the SQLite twin.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'apps','booking_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','directories_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','ecom_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','events_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','forums_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','ims_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','jobs_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','lms_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','podcast_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','portfolio_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','properties_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'apps','communities_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0084 calendars_everywhere 841
-- 0084_calendars_everywhere.sql — Calendars & Schedules for every app.
-- The MySQL twin of sqlite/0084; the notes are there.
INSERT INTO calendars (id, name, slug, description, tint, public, sort_order, created_at, updated_at)
SELECT e.id, e.name,
       CASE WHEN EXISTS (SELECT 1 FROM calendars c WHERE c.slug = e.slug) THEN CONCAT(e.slug, '-events') ELSE e.slug END,
       e.description, e.tint, e.public, e.sort_order, e.created_at, e.updated_at
FROM event_calendars e
WHERE NOT EXISTS (SELECT 1 FROM calendars c WHERE c.id = e.id);

DROP TABLE IF EXISTS event_calendars;

ALTER TABLE booking_bookings ADD COLUMN calendar_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE booking_services ADD COLUMN calendar_id VARCHAR(24) NOT NULL DEFAULT '';
CREATE INDEX booking_bookings_calendar_idx ON booking_bookings (calendar_id, starts_at);

-- legacy: 0085 maps_in_apps 330
-- 0085_maps_in_apps.sql — Maps for every app's located things.
-- The MySQL twin of sqlite/0085; the notes are there.
ALTER TABLE map_places ADD COLUMN app VARCHAR(20) NOT NULL DEFAULT '';
ALTER TABLE map_places ADD COLUMN item_id VARCHAR(24) NOT NULL DEFAULT '';
CREATE INDEX map_places_item_idx ON map_places (app, item_id);

-- legacy: 0086 calendar_dates_repeat_like_events 355
-- 0086_calendar_dates_repeat_like_events.sql — the MySQL twin of
-- sqlite/0086; the notes are there.
ALTER TABLE calendar_entries ADD COLUMN recurrence VARCHAR(500) NOT NULL DEFAULT '';
ALTER TABLE calendar_entries ADD COLUMN exdates VARCHAR(6000) NOT NULL DEFAULT '';
ALTER TABLE calendar_entries ADD COLUMN timezone VARCHAR(64) NOT NULL DEFAULT '';

-- legacy: 0087 maps_from_the_apps 273
-- 0087_maps_from_the_apps.sql — the MySQL twin of sqlite/0087; the notes are there.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'maps','maps_app_maps','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- legacy: 0088 demo_settings 386
-- 0088_demo_settings.sql — demo content records the settings it changes
-- (a mega menu put in place of the main menu, extra menus, theme settings,
-- the directory switched on…) so removing the demo puts them back. The
-- value before and after doesn't fit the 191-character fingerprint, so it
-- goes in its own column.
ALTER TABLE dummy_items ADD COLUMN detail MEDIUMTEXT NULL;

-- legacy: 0089 site_settings 7038
-- ============================================================================
-- 0089_site_settings.sql (MySQL twin) — table consolidation, phase 1a
-- ============================================================================
--
-- `settings` keeps exactly the 129 keys Ghost 6.73 defines
-- (default-settings.json). Every key vuuut added moves, row for row with its
-- id, to `site_settings`, which has the same columns. Code routes by key
-- through `vuuut_db::settings_store`; readers see both tables as one.
--
-- From here on a migration that adds a vuuut setting inserts it into
-- `site_settings`, not `settings`.
--
-- See docs/table-consolidation.md.

CREATE TABLE IF NOT EXISTS site_settings (
    `id` VARCHAR(191) PRIMARY KEY NOT NULL,
    `group` VARCHAR(50) NOT NULL DEFAULT 'core',
    `key` VARCHAR(50) NOT NULL UNIQUE,
    `value` MEDIUMTEXT ,
    `type` VARCHAR(50) NOT NULL DEFAULT 'string',
    `flags` VARCHAR(50) ,
    `created_at` VARCHAR(32) NOT NULL,
    `updated_at` VARCHAR(32)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT INTO site_settings (`id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at`)
SELECT `id`, `group`, `key`, `value`, `type`, `flags`, `created_at`, `updated_at` FROM settings
WHERE `key` NOT IN (
  'accent_color', 'active_theme', 'admin_session_secret', 'announcement_background', 'announcement_content', 'announcement_visibility',
  'blocked_email_domains', 'bluesky', 'body_font', 'codeinjection_foot', 'codeinjection_head', 'comments_enabled',
  'cover_image', 'db_hash', 'default_content_visibility', 'default_content_visibility_tiers', 'description', 'donations_currency',
  'donations_suggested_amount', 'editor_default_email_recipients', 'editor_default_email_recipients_filter', 'email_track_clicks', 'email_track_opens', 'email_verification_required',
  'explore_ping', 'explore_ping_growth', 'facebook', 'firstpromoter', 'firstpromoter_id', 'ghost_next_private_key',
  'ghost_previous_public_key', 'ghost_private_key', 'ghost_public_key', 'heading_font', 'icon', 'indexnow_api_key',
  'instagram', 'is_private', 'labs', 'last_mentions_report_email_timestamp', 'linkedin', 'llms_enabled',
  'locale', 'logo', 'machine_payments_amount', 'machine_payments_currency', 'machine_payments_deposit_address', 'machine_payments_enabled',
  'machine_payments_secret', 'machine_payments_stripe_profile_id', 'mailgun_api_key', 'mailgun_base_url', 'mailgun_domain', 'mastodon',
  'members_email_auth_secret', 'members_monthly_price_id', 'members_next_private_key', 'members_otc_secret', 'members_previous_public_key', 'members_private_key',
  'members_public_key', 'members_signup_access', 'members_stripe_webhook_id', 'members_stripe_webhook_secret', 'members_support_address', 'members_track_sources',
  'members_yearly_price_id', 'meta_description', 'meta_title', 'navigation', 'next_update_check', 'notifications',
  'og_description', 'og_image', 'og_title', 'outbound_link_tagging', 'password', 'pintura',
  'pintura_css_url', 'pintura_js_url', 'portal_account_gift_promotion', 'portal_button', 'portal_button_icon', 'portal_button_signup_text',
  'portal_button_style', 'portal_default_plan', 'portal_name', 'portal_plans', 'portal_products', 'portal_signup_checkbox_required',
  'portal_signup_gift_promotion', 'portal_signup_terms_html', 'public_hash', 'recommendations_enabled', 'require_email_mfa', 'secondary_navigation',
  'shared_views', 'site_uuid', 'slack_url', 'slack_username', 'social_web', 'stripe_billing_portal_configuration_id',
  'stripe_connect_account_id', 'stripe_connect_display_name', 'stripe_connect_livemode', 'stripe_connect_publishable_key', 'stripe_connect_secret_key', 'stripe_plans',
  'stripe_publishable_key', 'stripe_secret_key', 'theme_session_secret', 'threads', 'tiktok', 'timezone',
  'title', 'transistor', 'transistor_portal_button_text', 'transistor_portal_description', 'transistor_portal_enabled', 'transistor_portal_heading',
  'transistor_portal_url_template', 'twitter', 'twitter_description', 'twitter_image', 'twitter_title', 'unsplash',
  'version_notifications', 'web_analytics', 'youtube'
);

DELETE FROM settings WHERE `key` NOT IN (
  'accent_color', 'active_theme', 'admin_session_secret', 'announcement_background', 'announcement_content', 'announcement_visibility',
  'blocked_email_domains', 'bluesky', 'body_font', 'codeinjection_foot', 'codeinjection_head', 'comments_enabled',
  'cover_image', 'db_hash', 'default_content_visibility', 'default_content_visibility_tiers', 'description', 'donations_currency',
  'donations_suggested_amount', 'editor_default_email_recipients', 'editor_default_email_recipients_filter', 'email_track_clicks', 'email_track_opens', 'email_verification_required',
  'explore_ping', 'explore_ping_growth', 'facebook', 'firstpromoter', 'firstpromoter_id', 'ghost_next_private_key',
  'ghost_previous_public_key', 'ghost_private_key', 'ghost_public_key', 'heading_font', 'icon', 'indexnow_api_key',
  'instagram', 'is_private', 'labs', 'last_mentions_report_email_timestamp', 'linkedin', 'llms_enabled',
  'locale', 'logo', 'machine_payments_amount', 'machine_payments_currency', 'machine_payments_deposit_address', 'machine_payments_enabled',
  'machine_payments_secret', 'machine_payments_stripe_profile_id', 'mailgun_api_key', 'mailgun_base_url', 'mailgun_domain', 'mastodon',
  'members_email_auth_secret', 'members_monthly_price_id', 'members_next_private_key', 'members_otc_secret', 'members_previous_public_key', 'members_private_key',
  'members_public_key', 'members_signup_access', 'members_stripe_webhook_id', 'members_stripe_webhook_secret', 'members_support_address', 'members_track_sources',
  'members_yearly_price_id', 'meta_description', 'meta_title', 'navigation', 'next_update_check', 'notifications',
  'og_description', 'og_image', 'og_title', 'outbound_link_tagging', 'password', 'pintura',
  'pintura_css_url', 'pintura_js_url', 'portal_account_gift_promotion', 'portal_button', 'portal_button_icon', 'portal_button_signup_text',
  'portal_button_style', 'portal_default_plan', 'portal_name', 'portal_plans', 'portal_products', 'portal_signup_checkbox_required',
  'portal_signup_gift_promotion', 'portal_signup_terms_html', 'public_hash', 'recommendations_enabled', 'require_email_mfa', 'secondary_navigation',
  'shared_views', 'site_uuid', 'slack_url', 'slack_username', 'social_web', 'stripe_billing_portal_configuration_id',
  'stripe_connect_account_id', 'stripe_connect_display_name', 'stripe_connect_livemode', 'stripe_connect_publishable_key', 'stripe_connect_secret_key', 'stripe_plans',
  'stripe_publishable_key', 'stripe_secret_key', 'theme_session_secret', 'threads', 'tiktok', 'timezone',
  'title', 'transistor', 'transistor_portal_button_text', 'transistor_portal_description', 'transistor_portal_enabled', 'transistor_portal_heading',
  'transistor_portal_url_template', 'twitter', 'twitter_description', 'twitter_image', 'twitter_title', 'unsplash',
  'version_notifications', 'web_analytics', 'youtube'
);

-- legacy: 0090 config_tables_to_settings 5663
-- ============================================================================
-- 0090_config_tables_to_settings.sql (MySQL twin) — table consolidation, phase 1b
-- ============================================================================
--
-- Five one-row config tables become rows of `site_settings`. Their
-- secrets are flagged SECRET, which keeps them out of the settings cache,
-- the Admin API's settings list and themes; each tool's repo reads them by
-- key through `vuuut_db::settings_store`. `click_connection` stays: its
-- triggers on core tables depend on its row lock.
--
-- See docs/table-consolidation.md.

-- Forms
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'forms', 'forms_notify_enabled', CASE WHEN notify_enabled <> 0 THEN 'true' ELSE 'false' END, 'boolean', NULL, DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'forms', 'forms_notify_emails', COALESCE(notify_emails, ''), 'string', NULL, DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'forms', 'forms_store_ip', CASE WHEN store_ip <> 0 THEN 'true' ELSE 'false' END, 'boolean', NULL, DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'forms', 'forms_retention_days', CAST(retention_days AS CHAR), 'number', NULL, DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'forms', 'forms_signing_secret', secret, 'string', 'SECRET', DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM forms_config WHERE id = 1 AND secret <> '';

-- CRM: the pipeline and scoring table, one JSON document
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'crm', 'crm_config', data, 'object', NULL, DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM crm_config WHERE id = 1 AND data IS NOT NULL AND data <> '';

-- Podcast: private-feed signing secret and listener-hash salt
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'podcast', 'podcast_feed_secret', secret, 'string', 'SECRET', DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM podcast_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'podcast', 'podcast_listener_salt', salt, 'string', 'SECRET', DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM podcast_config WHERE id = 1;

-- Portfolio: the secret that signs unlock cookies
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'portfolio', 'portfolio_unlock_secret', secret, 'string', 'SECRET', DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM portfolio_config WHERE id = 1;

-- Caching: the CDN connection, only if one was made
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'caching', 'cdn_provider', provider, 'string', NULL, DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'caching', 'cdn_zone', zone, 'string', NULL, DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'caching', 'cdn_token', token, 'string', 'SECRET', DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'caching', 'cdn_last_purge', COALESCE(last_purge, ''), 'string', NULL, DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'caching', 'cdn_last_error', COALESCE(last_error, ''), 'string', NULL, DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(),'%Y-%m-%d %H:%i:%s') FROM cdn_config WHERE id = 'default';

DROP TABLE forms_config;
DROP TABLE crm_config;
DROP TABLE podcast_config;
DROP TABLE portfolio_config;
DROP TABLE cdn_config;

-- legacy: 0091 one_signing_keys_table 594
-- Table consolidation step 2.1 (docs/table-consolidation.md).
--
-- `signing_keys` and `federation_keys` had the same columns and held one key
-- pair each: 'identity' (tokens, /.well-known/jwks.json) and 'publication'
-- (the ActivityPub identity). They are still two separate key pairs, one row
-- each, read by id, so neither purpose can pick up the other's key. They
-- just live in one table now.
INSERT IGNORE INTO signing_keys (`id`, `private_pem`, `public_pem`, `created_at`)
    SELECT `id`, `private_pem`, `public_pem`, `created_at` FROM federation_keys;
DROP TABLE federation_keys;

-- legacy: 0092 drop_article_gift_links 617
-- Table consolidation step 2.2 (docs/table-consolidation.md).
--
-- `article_gift_links` held gift links from vuuut's first, native
-- implementation, stored only as a SHA-256 hash. Nothing has written to it
-- since 2026-10-31, when gift links moved to Ghost's own `gift_links` +
-- `post_gift_links`; the table was only still read as a fallback. Every
-- known site was created after that (production from 2026-11-23) and holds
-- no rows, and the portable export never carried it. Its rows can't be
-- moved: only the hash is known, so they could never be shown again as a
-- link.
DROP TABLE article_gift_links;

-- legacy: 0093 gift_jobs 1315
-- Table consolidation step 2.3 (docs/table-consolidation.md).
--
-- Two queues of the same shape, keyed by the same gift token, become one:
-- kind 'deliver' (was scheduled_gift_deliveries: email the gift on its
-- delivery date) and kind 'remind' (was gift_reminders: "your gift ends
-- soon"). `deliver_at` becomes `due_at`, and the deliveries' `last_attempt_at`
-- becomes `claimed_at`: both record when a worker last took the job.
CREATE TABLE gift_jobs (
    `token` VARCHAR(191) NOT NULL,
    `kind` VARCHAR(16) NOT NULL,
    `due_at` VARCHAR(32) NOT NULL,
    `sent_at` VARCHAR(32),
    `claimed_at` VARCHAR(32),
    `attempts` BIGINT NOT NULL DEFAULT 0,
    `last_error` VARCHAR(1000),
    PRIMARY KEY (`token`, `kind`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT INTO gift_jobs (`token`, `kind`, `due_at`, `sent_at`, `claimed_at`, `attempts`, `last_error`)
    SELECT `token`, 'deliver', `deliver_at`, `sent_at`, `last_attempt_at`, `attempts`, `last_error`
    FROM scheduled_gift_deliveries;
INSERT INTO gift_jobs (`token`, `kind`, `due_at`, `sent_at`, `claimed_at`, `attempts`, `last_error`)
    SELECT `token`, 'remind', `due_at`, `sent_at`, `claimed_at`, `attempts`, `last_error`
    FROM gift_reminders;
DROP TABLE scheduled_gift_deliveries;
DROP TABLE gift_reminders;

-- legacy: 0094 ecom_side_tables 2135
-- Table consolidation step 2.4 (docs/table-consolidation.md).
--
-- Two one-to-one side tables become columns on their parent:
-- * ecom_payment_products (a product's Polar / Gumroad product ids)
--   -> ecom_products.polar_product, gumroad_product
-- * ecom_hosted_payments (an order's hosted-checkout state)
--   -> ecom_orders.hosted_provider, hosted_product_id, hosted_checkout_id,
--      hosted_checkout_url, hosted_receipt_id. The unique (provider,
--      receipt) pair that makes settling a receipt happen once stays, as a
--      unique index; orders that never used a hosted checkout leave both
--      NULL, which a unique index allows on both engines.
--
-- ecom_invoices stays a table on purpose: an invoice outlives its order, so
-- that a deleted order's number is never handed out again.
--
-- Also: ecom_files.stored -> stored_name. `stored` is reserved in MySQL.
ALTER TABLE ecom_products ADD COLUMN `polar_product` VARCHAR(191) NOT NULL DEFAULT '';
ALTER TABLE ecom_products ADD COLUMN `gumroad_product` VARCHAR(191) NOT NULL DEFAULT '';
UPDATE ecom_products pr JOIN ecom_payment_products p ON p.product_id = pr.id
    SET pr.polar_product = p.polar_product, pr.gumroad_product = p.gumroad_product;

ALTER TABLE ecom_orders ADD COLUMN `hosted_provider` VARCHAR(12) NULL;
ALTER TABLE ecom_orders ADD COLUMN `hosted_product_id` VARCHAR(191) NULL;
ALTER TABLE ecom_orders ADD COLUMN `hosted_checkout_id` VARCHAR(191) NOT NULL DEFAULT '';
ALTER TABLE ecom_orders ADD COLUMN `hosted_checkout_url` VARCHAR(2083) NOT NULL DEFAULT '';
ALTER TABLE ecom_orders ADD COLUMN `hosted_receipt_id` VARCHAR(191) NULL;
UPDATE ecom_orders o JOIN ecom_hosted_payments h ON h.order_id = o.id
    SET o.hosted_provider = h.provider, o.hosted_product_id = h.product_id,
        o.hosted_checkout_id = h.checkout_id, o.hosted_checkout_url = h.checkout_url,
        o.hosted_receipt_id = h.receipt_id;
CREATE UNIQUE INDEX ecom_orders_hosted_receipt ON ecom_orders (`hosted_provider`, `hosted_receipt_id`);

DROP TABLE ecom_payment_products;
DROP TABLE ecom_hosted_payments;

ALTER TABLE ecom_files RENAME COLUMN `stored` TO `stored_name`;

-- legacy: 0095 event_ticket_lines 358
-- Table consolidation step 2.5 (docs/table-consolidation.md).
--
-- `lines` is a reserved word in MySQL, so the events repo couldn't read or
-- write registrations there. The column keeps its meaning (JSON: what each
-- registration bought, per ticket type) under a name MySQL accepts.
ALTER TABLE event_registrations RENAME COLUMN `lines` TO ticket_lines;

-- legacy: 0096 ims_grade_scale_setting 995
-- Table consolidation step 2.6 (docs/table-consolidation.md).
--
-- The institute's grade scale is configuration (a handful of rows edited
-- as one list on the IMS settings screen), so it moves from the
-- `ims_grades` table to one `site_settings` row, `ims_grade_scale`: a JSON
-- array of {letter, min_percent, point, remark}. No row (or an empty
-- array) still means "the default scale for this kind of institute". The
-- reader sorts highest first. Marks store scores, never grade ids, so
-- nothing pointed at the old rows.
INSERT INTO site_settings (`id`, `group`, `key`, `value`, `type`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'ims', 'ims_grade_scale',
       CAST(JSON_ARRAYAGG(JSON_OBJECT('letter', letter, 'min_percent', min_percent, 'point', point, 'remark', remark)) AS CHAR),
       'array', DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s')
FROM ims_grades
HAVING COUNT(*) > 0;
DROP TABLE ims_grades;

-- legacy: 0097 logs_into_actions 1210
-- Table consolidation step 2.8 (docs/table-consolidation.md).
--
-- Two private audit logs move into the site's audit log, Ghost's `actions`
-- table, keeping their ids and times:
-- * workflow_events (a post's editorial history) -> resource_type
--   'workflow', resource_id = the post, event = the kind, context
--   {"detail": …}
-- * permission_events (the Permissions tool's change log) -> resource_type
--   'staff_role', event = the action, context {"actor_name", "subject",
--   "detail"}; the name is kept because the user may since have gone.
INSERT IGNORE INTO actions (`id`, `resource_id`, `resource_type`, `actor_id`, `actor_type`, `event`, `context`, `created_at`)
    SELECT id, post_id, 'workflow', actor_id, 'user', kind, CAST(JSON_OBJECT('detail', detail) AS CHAR), created_at
    FROM workflow_events;
INSERT IGNORE INTO actions (`id`, `resource_id`, `resource_type`, `actor_id`, `actor_type`, `event`, `context`, `created_at`)
    SELECT id, NULL, 'staff_role', actor_id, 'user', action,
           CAST(JSON_OBJECT('actor_name', actor_name, 'subject', subject, 'detail', detail) AS CHAR), created_at
    FROM permission_events;
DROP TABLE workflow_events;
DROP TABLE permission_events;

-- legacy: 0098 categories 4830
-- Table consolidation step 2.10 (docs/table-consolidation.md).
--
-- Seven per-app category tables had the same shape and meaning, so they
-- become one shared `categories` table with an `app` column:
--   booking_categories -> app 'booking'      directory_categories -> 'directory'
--   job_categories     -> app 'jobs'         lms_categories       -> 'lms'
--   portfolio_categories -> app 'portfolio'  property_types       -> 'properties'
--   notice_categories  -> app 'notices' (the only app with `board_id`: a
--                         notice board's sections are unique per board)
-- Ids are kept, so every category_id / type_id still points at its row. No
-- foreign key pointed at these tables, so dropping them touches no other
-- row. A slug is unique per (app, board); other apps' board_id is ''.
-- Notice categories had no unique constraint, so a duplicate slug within a
-- board (if any) gets its id appended.
-- Demo content records a tool row as `table:id` in dummy_items; those are
-- rewritten to `categories:id` so removing an old demo batch still works.
CREATE TABLE categories (
    `id`          VARCHAR(24) PRIMARY KEY,
    `app`         VARCHAR(16) NOT NULL,
    `board_id`    VARCHAR(24) NOT NULL DEFAULT '',
    `name`        VARCHAR(120) NOT NULL,
    `slug`        VARCHAR(120) NOT NULL,
    `description` VARCHAR(600) NOT NULL DEFAULT '',
    `tint`        VARCHAR(20) NOT NULL DEFAULT 'blue',
    `image`       VARCHAR(500) NOT NULL DEFAULT '',
    `sort_order`  BIGINT NOT NULL DEFAULT 0,
    `created_at`  VARCHAR(32) NOT NULL,
    `updated_at`  VARCHAR(32) NOT NULL,
    UNIQUE KEY categories_app_board_slug (`app`, `board_id`, `slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'booking', '', name, slug, description, tint, '', sort_order, created_at, updated_at FROM booking_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'directory', '', name, slug, description, tint, image, sort_order, created_at, updated_at FROM directory_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'jobs', '', name, slug, description, tint, '', sort_order, created_at, updated_at FROM job_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'lms', '', name, slug, description, tint, image, sort_order, created_at, updated_at FROM lms_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'portfolio', '', name, slug, description, tint, '', sort_order, created_at, updated_at FROM portfolio_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'properties', '', name, slug, description, tint, image, sort_order, created_at, updated_at FROM property_types;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT n.id, 'notices', n.board_id, n.name, CASE WHEN EXISTS (SELECT 1 FROM notice_categories d WHERE d.board_id = n.board_id AND d.slug = n.slug AND d.id < n.id) THEN CONCAT(n.slug, '-', n.id) ELSE n.slug END, n.description, n.tint, '', n.sort_order, n.created_at, n.updated_at
    FROM notice_categories n;
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 20)) WHERE kind = 'tool_row' AND item_id LIKE 'booking_categories:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 22)) WHERE kind = 'tool_row' AND item_id LIKE 'directory_categories:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 16)) WHERE kind = 'tool_row' AND item_id LIKE 'job_categories:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 16)) WHERE kind = 'tool_row' AND item_id LIKE 'lms_categories:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 22)) WHERE kind = 'tool_row' AND item_id LIKE 'portfolio_categories:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 16)) WHERE kind = 'tool_row' AND item_id LIKE 'property_types:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 19)) WHERE kind = 'tool_row' AND item_id LIKE 'notice_categories:%';
DROP TABLE booking_categories;
DROP TABLE directory_categories;
DROP TABLE job_categories;
DROP TABLE lms_categories;
DROP TABLE portfolio_categories;
DROP TABLE property_types;
DROP TABLE notice_categories;

-- legacy: 0099 community_relations 900
-- Table consolidation step 2.11: community_follows + community_blocks
-- → community_relations. Both were (member, member, created_at); `kind`
-- says which ('follow' | 'block'). See docs/table-consolidation.md.
CREATE TABLE community_relations (
  kind        VARCHAR(16) NOT NULL,
  from_id     VARCHAR(24) NOT NULL,
  to_id       VARCHAR(24) NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  PRIMARY KEY (kind, from_id, to_id),
  INDEX community_relations_to_idx (kind, to_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT INTO community_relations (kind, from_id, to_id, created_at)
  SELECT 'follow', follower_id, followed_id, created_at FROM community_follows;
INSERT INTO community_relations (kind, from_id, to_id, created_at)
  SELECT 'block', blocker_id, blocked_id, created_at FROM community_blocks;

DROP TABLE community_follows;
DROP TABLE community_blocks;

-- legacy: 0100 federation_relations 1465
-- Table consolidation step 2.12: federation_followers, federation_following
-- and federation_blocks → federation_relations. All three key on the remote
-- `actor`; `kind` says which list a row is on:
--   'follower'  somebody follows this site     (inbox, follow_id)
--   'following' this site follows somebody      (inbox, follow_id, accepted)
--   'block'     this site blocked somebody
-- See docs/table-consolidation.md.
CREATE TABLE federation_relations (
  `kind`        VARCHAR(16) NOT NULL,
  `actor`       VARCHAR(191) NOT NULL,
  `inbox`       VARCHAR(1000) NOT NULL DEFAULT '',
  `follow_id`   VARCHAR(1000) NOT NULL DEFAULT '',
  `accepted`    SMALLINT NOT NULL DEFAULT 0,
  `created_at`  VARCHAR(32) NOT NULL,
  PRIMARY KEY (`kind`, `actor`),
  INDEX federation_relations_created_idx (`kind`, `created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT INTO federation_relations (kind, actor, inbox, follow_id, accepted, created_at)
  SELECT 'follower', actor, inbox, follow_id, 1, created_at FROM federation_followers;
INSERT INTO federation_relations (kind, actor, inbox, follow_id, accepted, created_at)
  SELECT 'following', actor, inbox, follow_id, accepted, created_at FROM federation_following;
INSERT INTO federation_relations (kind, actor, created_at)
  SELECT 'block', actor, created_at FROM federation_blocks;

DROP TABLE federation_followers;
DROP TABLE federation_following;
DROP TABLE federation_blocks;

-- legacy: 0101 network_tables 3302
-- Table consolidation step 2.13 (docs/table-consolidation.md).
--
-- Likes, reports and notifications meant the same thing in the Social
-- network app and in Forums, so each pair becomes one shared `network_*`
-- table with an `app` column ('community' | 'forums'). Ids are kept.
-- A forum report is target_kind 'post', target_id = the forum post.

CREATE TABLE network_likes (
  app         VARCHAR(16) NOT NULL,
  post_id     VARCHAR(24) NOT NULL,
  member_id   VARCHAR(24) NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  PRIMARY KEY (app, post_id, member_id),
  INDEX network_likes_member_idx (member_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE network_reports (
  id           VARCHAR(24) PRIMARY KEY,
  app          VARCHAR(16) NOT NULL,
  reporter_id  VARCHAR(24) NOT NULL,
  target_kind  VARCHAR(20) NOT NULL,
  target_id    VARCHAR(30) NOT NULL,
  reason       VARCHAR(500) NOT NULL DEFAULT '',
  status       VARCHAR(20) NOT NULL DEFAULT 'open',
  note         VARCHAR(500) NOT NULL DEFAULT '',
  created_at   VARCHAR(32) NOT NULL,
  resolved_at  VARCHAR(32) NULL,
  INDEX network_reports_status_idx (app, status, created_at),
  INDEX network_reports_target_idx (app, target_kind, target_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE network_notifications (
  id          VARCHAR(24) PRIMARY KEY,
  app         VARCHAR(16) NOT NULL,
  member_id   VARCHAR(24) NOT NULL,
  actor_id    VARCHAR(24) NULL,
  kind        VARCHAR(30) NOT NULL,
  post_id     VARCHAR(24) NULL,
  topic_id    VARCHAR(24) NULL,
  group_id    VARCHAR(24) NULL,
  thread_id   VARCHAR(24) NULL,
  read_at     VARCHAR(32) NULL,
  created_at  VARCHAR(32) NOT NULL,
  INDEX network_notifications_member_idx (app, member_id, read_at, created_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT INTO network_likes (app, post_id, member_id, created_at)
  SELECT 'community', post_id, member_id, created_at FROM community_likes;
INSERT INTO network_likes (app, post_id, member_id, created_at)
  SELECT 'forums', post_id, member_id, created_at FROM forum_likes;

INSERT INTO network_reports (id, app, reporter_id, target_kind, target_id, reason, status, note, created_at, resolved_at)
  SELECT id, 'community', reporter_id, target_kind, target_id, reason, status, note, created_at, resolved_at FROM community_reports;
INSERT INTO network_reports (id, app, reporter_id, target_kind, target_id, reason, status, note, created_at, resolved_at)
  SELECT id, 'forums', reporter_id, 'post', post_id, reason, status, note, created_at, resolved_at FROM forum_reports;

INSERT INTO network_notifications (id, app, member_id, actor_id, kind, post_id, group_id, thread_id, read_at, created_at)
  SELECT id, 'community', member_id, actor_id, kind, post_id, group_id, thread_id, read_at, created_at FROM community_notifications;
INSERT INTO network_notifications (id, app, member_id, actor_id, kind, post_id, topic_id, read_at, created_at)
  SELECT id, 'forums', member_id, actor_id, kind, post_id, topic_id, read_at, created_at FROM forum_notifications;

DROP TABLE community_likes;
DROP TABLE forum_likes;
DROP TABLE community_reports;
DROP TABLE forum_reports;
DROP TABLE community_notifications;
DROP TABLE forum_notifications;

-- legacy: 0102 network_profiles 2848
-- Table consolidation step 2.16 (docs/table-consolidation.md).
--
-- community_profiles + forum_profiles -> network_profiles, one row per app
-- per member: key (app, member_id), app 'community' | 'forums'. A member's
-- status (a suspension), public handle and counters stay per app; only the
-- shape is shared. forum username -> handle, last_seen_at -> last_active_at.
-- Columns only one app uses keep their defaults in the other app's rows.

CREATE TABLE network_profiles (
  app             VARCHAR(16) NOT NULL,
  member_id       VARCHAR(24) NOT NULL,
  handle          VARCHAR(40) NOT NULL,
  display_name    VARCHAR(191) NOT NULL,
  avatar          VARCHAR(500) NOT NULL DEFAULT '',
  status          VARCHAR(20) NOT NULL DEFAULT 'active',
  post_count      BIGINT NOT NULL DEFAULT 0,
  last_active_at  VARCHAR(32) NULL,
  -- Social network
  headline        VARCHAR(160) NOT NULL DEFAULT '',
  bio             MEDIUMTEXT NULL,
  cover           VARCHAR(500) NOT NULL DEFAULT '',
  location        VARCHAR(120) NOT NULL DEFAULT '',
  website         VARCHAR(500) NOT NULL DEFAULT '',
  fields          MEDIUMTEXT NULL,
  messages        VARCHAR(20) NOT NULL DEFAULT 'everyone',
  follower_count  BIGINT NOT NULL DEFAULT 0,
  following_count BIGINT NOT NULL DEFAULT 0,
  -- Forums
  title           VARCHAR(80) NOT NULL DEFAULT '',
  signature       MEDIUMTEXT NULL,
  role            VARCHAR(20) NOT NULL DEFAULT 'member',
  email_replies   SMALLINT NOT NULL DEFAULT 1,
  topic_count     BIGINT NOT NULL DEFAULT 0,
  likes_received  BIGINT NOT NULL DEFAULT 0,
  solutions       BIGINT NOT NULL DEFAULT 0,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL,
  PRIMARY KEY (app, member_id),
  UNIQUE (app, handle),
  INDEX network_profiles_member_idx (member_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT INTO network_profiles (app, member_id, handle, display_name, avatar, status, post_count, last_active_at,
    headline, bio, cover, location, website, fields, messages, follower_count, following_count, created_at, updated_at)
  SELECT 'community', member_id, handle, display_name, avatar, status, post_count, last_active_at,
    headline, bio, cover, location, website, fields, messages, follower_count, following_count, created_at, updated_at
  FROM community_profiles;
INSERT INTO network_profiles (app, member_id, handle, display_name, avatar, status, post_count, last_active_at,
    title, signature, role, email_replies, topic_count, likes_received, solutions, created_at, updated_at)
  SELECT 'forums', member_id, username, display_name, avatar, status, post_count, last_seen_at,
    title, signature, role, email_replies, topic_count, likes_received, solutions, created_at, updated_at
  FROM forum_profiles;

DROP TABLE community_profiles;
DROP TABLE forum_profiles;

-- legacy: 0103 people_roles 7722
-- Table consolidation step 2.17 (docs/table-consolidation.md).
--
-- `people` becomes the only profile. booking_staff, ims_staff,
-- podcast_people, portfolio_team and property_agents each kept a copy of the
-- person's profile (name, slug, title, bio, photo, email, phone, website,
-- links), kept in step by repos/people.rs ("mirror"). They become rows of
-- people_roles: what only the app knows, linked by person_id. Each role keeps
-- its old app row's id, so booking_bookings.staff_id, ims_*.teacher_id,
-- properties.agent_id, podcast_credits.person_id ... keep working.
--
-- Where the copy and `people` differ, `people` wins (it was the source the
-- mirror copied from). App rows never linked to a person get one first.
-- App-only fields that nothing filters on go in `data` (JSON).

CREATE TABLE people_roles (
  id             VARCHAR(24) PRIMARY KEY,
  person_id      VARCHAR(24) NOT NULL,
  app            VARCHAR(16) NOT NULL,
  status         VARCHAR(20) NOT NULL DEFAULT 'active',
  sort_order     BIGINT NOT NULL DEFAULT 0,
  -- IMS: the department, and teaching / non-teaching (both filtered on).
  department_id  VARCHAR(24) NULL,
  kind           VARCHAR(20) NOT NULL DEFAULT '',
  -- What only the app uses: booking {tint, hours}, properties {agency,
  -- mobile, license, languages}, ims {qualifications, specialisation,
  -- joined_on, public}.
  data           MEDIUMTEXT NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL,
  INDEX people_roles_person_idx (person_id),
  INDEX people_roles_app_idx (app, status, sort_order),
  INDEX people_roles_department_idx (department_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- 1. Every app row gets a person. An unlinked row (or one linked to a
--    person that no longer exists) becomes a person with the row's id;
--    its slug gets the id appended if `people` already uses it.
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN CONCAT(a.slug, '-', a.id) ELSE a.slug END,
         a.name, a.title, LEFT(COALESCE(a.bio, ''), 5000), a.photo, LOWER(a.email), a.phone, '', '',
         'active', 0, a.created_at, a.updated_at
  FROM booking_staff a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE booking_staff SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN CONCAT(a.slug, '-', a.id) ELSE a.slug END,
         a.name, a.title, LEFT(COALESCE(a.bio, ''), 5000), a.photo, LOWER(a.email), a.phone, a.website, '',
         'active', 0, a.created_at, a.updated_at
  FROM property_agents a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE property_agents SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN CONCAT(a.slug, '-', a.id) ELSE a.slug END,
         a.name, a.title, LEFT(COALESCE(a.bio, ''), 5000), a.photo, '', '', a.website, LEFT(COALESCE(a.links, ''), 2000),
         'active', 0, a.created_at, a.updated_at
  FROM podcast_people a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE podcast_people SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN CONCAT(a.slug, '-', a.id) ELSE a.slug END,
         a.name, a.role, LEFT(COALESCE(a.bio, ''), 5000), a.photo, LOWER(a.email), '', '', LEFT(COALESCE(a.links, ''), 2000),
         'active', 0, a.created_at, a.updated_at
  FROM portfolio_team a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE portfolio_team SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN CONCAT(a.slug, '-', a.id) ELSE a.slug END,
         a.name, a.designation, LEFT(COALESCE(a.bio, ''), 5000), a.photo, LOWER(a.email), a.phone, '', '',
         'active', 0, a.created_at, a.updated_at
  FROM ims_staff a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE ims_staff SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);

-- 2. One role per app row, with the old row's id.
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'booking', status, sort_order, NULL, '', JSON_OBJECT('tint', tint, 'hours', COALESCE(hours, '')), created_at, updated_at FROM booking_staff;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'properties', status, sort_order, NULL, '', JSON_OBJECT('agency', agency, 'mobile', mobile, 'license', license, 'languages', languages), created_at, updated_at FROM property_agents;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'podcast', 'active', 0, NULL, '', '{}', created_at, updated_at FROM podcast_people;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'portfolio', status, sort_order, NULL, '', '{}', created_at, updated_at FROM portfolio_team;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'ims', status, sort_order, department_id, kind, JSON_OBJECT('qualifications', qualifications, 'specialisation', specialisation, 'joined_on', joined_on, 'public', public), created_at, updated_at FROM ims_staff;

-- 3. The copies go. Demo-content ledger rows follow the ids.
UPDATE dummy_items SET item_id = CONCAT('people_roles:', SUBSTR(item_id, 15)) WHERE kind = 'tool_row' AND item_id LIKE 'booking_staff:%';
UPDATE dummy_items SET item_id = CONCAT('people_roles:', SUBSTR(item_id, 17)) WHERE kind = 'tool_row' AND item_id LIKE 'property_agents:%';
UPDATE dummy_items SET item_id = CONCAT('people_roles:', SUBSTR(item_id, 16)) WHERE kind = 'tool_row' AND item_id LIKE 'podcast_people:%';
UPDATE dummy_items SET item_id = CONCAT('people_roles:', SUBSTR(item_id, 16)) WHERE kind = 'tool_row' AND item_id LIKE 'portfolio_team:%';
UPDATE dummy_items SET item_id = CONCAT('people_roles:', SUBSTR(item_id, 11)) WHERE kind = 'tool_row' AND item_id LIKE 'ims_staff:%';
DROP TABLE booking_staff;
DROP TABLE property_agents;
DROP TABLE podcast_people;
DROP TABLE portfolio_team;
DROP TABLE ims_staff;

-- legacy: 0104 vuuut_integrations 651
-- Step 2.18 (docs/table-consolidation.md): the four built-in integrations
-- carry Vuuut's name. Code finds them by slug
-- (repos::integrations::BUILTIN_RENAMES does the same after a restore).
UPDATE integrations SET slug = 'vuuut-internal-frontend', name = 'Vuuut Internal Frontend' WHERE slug = 'ghost-internal-frontend';
UPDATE integrations SET slug = 'vuuut-core-content', name = 'Vuuut Core Content API' WHERE slug = 'ghost-core-content';
UPDATE integrations SET slug = 'vuuut-scheduler', name = 'Vuuut Scheduler' WHERE slug = 'ghost-scheduler';
UPDATE integrations SET slug = 'vuuut-backup', name = 'Vuuut Backup' WHERE slug = 'ghost-backup';

-- legacy: 0105 vuuut_settings_defaults 515
-- Vuuut is its own CMS: seeded settings stop pointing at Ghost's accounts
-- and CDN. Only rows still holding the old seed value change.
UPDATE settings SET value = '' WHERE `key` = 'cover_image' AND value = 'https://static.ghost.org/v5.0.0/images/publication-cover.jpg';
UPDATE settings SET value = '' WHERE `key` = 'facebook' AND value = 'ghost';
UPDATE settings SET value = '' WHERE `key` = 'twitter' AND value = '@ghost';
UPDATE settings SET value = 'Vuuut' WHERE `key` = 'slack_username' AND value = 'Ghost';

