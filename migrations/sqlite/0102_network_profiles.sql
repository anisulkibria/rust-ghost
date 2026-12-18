-- Table consolidation step 2.16 (docs/table-consolidation.md).
--
-- community_profiles + forum_profiles -> network_profiles, one row per app
-- per member: key (app, member_id), app 'community' | 'forums'. A member's
-- status (a suspension), public handle and counters stay per app; only the
-- shape is shared. forum username -> handle, last_seen_at -> last_active_at.
-- Columns only one app uses keep their defaults in the other app's rows.

CREATE TABLE network_profiles (
  app             TEXT NOT NULL,
  member_id       TEXT NOT NULL,
  handle          TEXT NOT NULL,
  display_name    TEXT NOT NULL,
  avatar          TEXT NOT NULL DEFAULT '',
  status          TEXT NOT NULL DEFAULT 'active',
  post_count      INTEGER NOT NULL DEFAULT 0,
  last_active_at  TEXT,
  -- Social network
  headline        TEXT NOT NULL DEFAULT '',
  bio             TEXT NOT NULL DEFAULT '',
  cover           TEXT NOT NULL DEFAULT '',
  location        TEXT NOT NULL DEFAULT '',
  website         TEXT NOT NULL DEFAULT '',
  fields          TEXT NOT NULL DEFAULT '',
  messages        TEXT NOT NULL DEFAULT 'everyone',
  follower_count  INTEGER NOT NULL DEFAULT 0,
  following_count INTEGER NOT NULL DEFAULT 0,
  -- Forums
  title           TEXT NOT NULL DEFAULT '',
  signature       TEXT,
  role            TEXT NOT NULL DEFAULT 'member',
  email_replies   INTEGER NOT NULL DEFAULT 1,
  topic_count     INTEGER NOT NULL DEFAULT 0,
  likes_received  INTEGER NOT NULL DEFAULT 0,
  solutions       INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL,
  PRIMARY KEY (app, member_id),
  UNIQUE (app, handle)
);
CREATE INDEX network_profiles_member_idx ON network_profiles (member_id);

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
