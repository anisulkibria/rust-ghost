-- ============================================================================
-- 0054_community.sql — Tools → Community & Social Networking
-- ============================================================================
--
-- What BuddyPress, BuddyBoss Platform and PeepSo share, built on the site's
-- own members (sign-in stays with Portal): profiles, an activity stream with
-- comments and likes, groups, following, private messages, notifications,
-- blocking and reporting.
--
-- `community_profiles` — a member who has joined the community.
--   handle      @name, unique, lower-case [a-z0-9_], 3–30
--   fields      JSON {"key": "value"} for the profile fields in settings
--   status      active | suspended (can read, cannot post, message or join)
--   messages    everyone | following (people they follow) | none
--
-- `community_groups`
--   privacy     public (anyone joins) | private (join on request; posts
--               visible to members only) | hidden (invite only, unlisted)
--   status      active | archived (read only)
--
-- `community_group_members`
--   role        owner | admin | moderator | member
--   status      active | pending (asked to join) | invited | banned
--
-- `community_posts` — an activity update, or (with parent_id) a comment.
--   group_id    the group it was posted in; NULL = the main feed
--   kind        status | joined_group | new_member (generated activity)
--   status      published | pending (awaiting moderation) | hidden
--
-- `community_threads`, `community_thread_members`, `community_messages` —
--   private conversations; last_read_at gives unread counts.
-- `community_notifications` — kind: like | comment | reply | mention |
--   follow | group_request | group_approved | group_invite | message
-- `community_reports` — target_kind: post | member | group;
--   status: open | resolved | dismissed
-- `community_blocks` — the blocker no longer sees the blocked, and they
--   cannot message or follow each other.
--
-- Ships switched off.
CREATE TABLE IF NOT EXISTS community_profiles (
  member_id     TEXT PRIMARY KEY,
  handle        TEXT NOT NULL UNIQUE,
  display_name  TEXT NOT NULL,
  headline      TEXT NOT NULL DEFAULT '',
  bio           TEXT NOT NULL DEFAULT '',
  avatar        TEXT NOT NULL DEFAULT '',
  cover         TEXT NOT NULL DEFAULT '',
  location      TEXT NOT NULL DEFAULT '',
  website       TEXT NOT NULL DEFAULT '',
  fields        TEXT NOT NULL DEFAULT '',
  status        TEXT NOT NULL DEFAULT 'active',
  messages      TEXT NOT NULL DEFAULT 'everyone',
  post_count    INTEGER NOT NULL DEFAULT 0,
  follower_count INTEGER NOT NULL DEFAULT 0,
  following_count INTEGER NOT NULL DEFAULT 0,
  last_active_at TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS community_groups (
  id            TEXT PRIMARY KEY,
  slug          TEXT NOT NULL UNIQUE,
  name          TEXT NOT NULL,
  description   TEXT NOT NULL DEFAULT '',
  avatar        TEXT NOT NULL DEFAULT '',
  cover         TEXT NOT NULL DEFAULT '',
  tint          TEXT NOT NULL DEFAULT 'blue',
  privacy       TEXT NOT NULL DEFAULT 'public',
  status        TEXT NOT NULL DEFAULT 'active',
  created_by    TEXT,
  member_count  INTEGER NOT NULL DEFAULT 0,
  post_count    INTEGER NOT NULL DEFAULT 0,
  featured      INTEGER NOT NULL DEFAULT 0,
  last_active_at TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS community_group_members (
  group_id    TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  role        TEXT NOT NULL DEFAULT 'member',
  status      TEXT NOT NULL DEFAULT 'active',
  created_at  TEXT NOT NULL,
  PRIMARY KEY (group_id, member_id)
);
CREATE INDEX IF NOT EXISTS community_group_members_member_idx ON community_group_members (member_id, status);

CREATE TABLE IF NOT EXISTS community_posts (
  id            TEXT PRIMARY KEY,
  member_id     TEXT NOT NULL,
  group_id      TEXT,
  parent_id     TEXT,
  kind          TEXT NOT NULL DEFAULT 'status',
  body          TEXT NOT NULL DEFAULT '',
  image         TEXT NOT NULL DEFAULT '',
  link_url      TEXT NOT NULL DEFAULT '',
  status        TEXT NOT NULL DEFAULT 'published',
  pinned        INTEGER NOT NULL DEFAULT 0,
  like_count    INTEGER NOT NULL DEFAULT 0,
  comment_count INTEGER NOT NULL DEFAULT 0,
  edited_at     TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS community_posts_feed_idx ON community_posts (parent_id, status, created_at);
CREATE INDEX IF NOT EXISTS community_posts_group_idx ON community_posts (group_id, created_at);
CREATE INDEX IF NOT EXISTS community_posts_member_idx ON community_posts (member_id, created_at);

CREATE TABLE IF NOT EXISTS community_likes (
  post_id     TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (post_id, member_id)
);

CREATE TABLE IF NOT EXISTS community_follows (
  follower_id TEXT NOT NULL,
  followed_id TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (follower_id, followed_id)
);
CREATE INDEX IF NOT EXISTS community_follows_followed_idx ON community_follows (followed_id);

CREATE TABLE IF NOT EXISTS community_blocks (
  blocker_id  TEXT NOT NULL,
  blocked_id  TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (blocker_id, blocked_id)
);

CREATE TABLE IF NOT EXISTS community_threads (
  id              TEXT PRIMARY KEY,
  subject         TEXT NOT NULL DEFAULT '',
  created_by      TEXT NOT NULL,
  last_message_at TEXT NOT NULL,
  created_at      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS community_thread_members (
  thread_id     TEXT NOT NULL,
  member_id     TEXT NOT NULL,
  last_read_at  TEXT,
  left_at       TEXT,
  PRIMARY KEY (thread_id, member_id)
);
CREATE INDEX IF NOT EXISTS community_thread_members_member_idx ON community_thread_members (member_id);

CREATE TABLE IF NOT EXISTS community_messages (
  id          TEXT PRIMARY KEY,
  thread_id   TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  body        TEXT NOT NULL,
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS community_messages_thread_idx ON community_messages (thread_id, created_at);

CREATE TABLE IF NOT EXISTS community_notifications (
  id          TEXT PRIMARY KEY,
  member_id   TEXT NOT NULL,
  actor_id    TEXT,
  kind        TEXT NOT NULL,
  post_id     TEXT,
  group_id    TEXT,
  thread_id   TEXT,
  read_at     TEXT,
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS community_notifications_member_idx ON community_notifications (member_id, read_at, created_at);

CREATE TABLE IF NOT EXISTS community_reports (
  id           TEXT PRIMARY KEY,
  reporter_id  TEXT NOT NULL,
  target_kind  TEXT NOT NULL,
  target_id    TEXT NOT NULL,
  reason       TEXT NOT NULL DEFAULT '',
  status       TEXT NOT NULL DEFAULT 'open',
  note         TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  resolved_at  TEXT
);
CREATE INDEX IF NOT EXISTS community_reports_status_idx ON community_reports (status, created_at);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'community','community_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_base_path','community','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_visibility','public','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_who_can_join','members','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_moderation','off','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_group_creation','members','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_messaging','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_blocked_words','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_profile_fields','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_guidelines','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_notify_email','','string',datetime('now'),datetime('now'));
