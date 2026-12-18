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
