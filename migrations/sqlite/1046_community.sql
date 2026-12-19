-- community: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE community_groups (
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

CREATE TABLE community_group_members (
  group_id    TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  role        TEXT NOT NULL DEFAULT 'member',
  status      TEXT NOT NULL DEFAULT 'active',
  created_at  TEXT NOT NULL,
  PRIMARY KEY (group_id, member_id)
);
CREATE INDEX community_group_members_member_idx ON community_group_members (member_id, status);

CREATE TABLE community_posts (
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
CREATE INDEX community_posts_feed_idx ON community_posts (parent_id, status, created_at);
CREATE INDEX community_posts_group_idx ON community_posts (group_id, created_at);
CREATE INDEX community_posts_member_idx ON community_posts (member_id, created_at);

CREATE TABLE community_threads (
  id              TEXT PRIMARY KEY,
  subject         TEXT NOT NULL DEFAULT '',
  created_by      TEXT NOT NULL,
  last_message_at TEXT NOT NULL,
  created_at      TEXT NOT NULL
);

CREATE TABLE community_thread_members (
  thread_id     TEXT NOT NULL,
  member_id     TEXT NOT NULL,
  last_read_at  TEXT,
  left_at       TEXT,
  PRIMARY KEY (thread_id, member_id)
);
CREATE INDEX community_thread_members_member_idx ON community_thread_members (member_id);

CREATE TABLE community_messages (
  id          TEXT PRIMARY KEY,
  thread_id   TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  body        TEXT NOT NULL,
  created_at  TEXT NOT NULL
);
CREATE INDEX community_messages_thread_idx ON community_messages (thread_id, created_at);

CREATE TABLE community_relations (
  kind        TEXT NOT NULL,
  from_id     TEXT NOT NULL,
  to_id       TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (kind, from_id, to_id)
);
CREATE INDEX community_relations_to_idx ON community_relations (kind, to_id);

CREATE TABLE network_likes (
  app         TEXT NOT NULL,
  post_id     TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (app, post_id, member_id)
);
CREATE INDEX network_likes_member_idx ON network_likes (member_id);

CREATE TABLE network_reports (
  id           TEXT PRIMARY KEY,
  app          TEXT NOT NULL,
  reporter_id  TEXT NOT NULL,
  target_kind  TEXT NOT NULL,
  target_id    TEXT NOT NULL,
  reason       TEXT NOT NULL DEFAULT '',
  status       TEXT NOT NULL DEFAULT 'open',
  note         TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  resolved_at  TEXT
);
CREATE INDEX network_reports_status_idx ON network_reports (app, status, created_at);
CREATE INDEX network_reports_target_idx ON network_reports (app, target_kind, target_id);

CREATE TABLE network_notifications (
  id          TEXT PRIMARY KEY,
  app         TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  actor_id    TEXT,
  kind        TEXT NOT NULL,
  post_id     TEXT,
  topic_id    TEXT,
  group_id    TEXT,
  thread_id   TEXT,
  read_at     TEXT,
  created_at  TEXT NOT NULL
);
CREATE INDEX network_notifications_member_idx ON network_notifications (app, member_id, read_at, created_at);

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
