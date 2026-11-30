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
