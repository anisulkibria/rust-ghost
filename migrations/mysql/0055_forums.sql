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
