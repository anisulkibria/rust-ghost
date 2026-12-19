-- forums: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE forum_forums (
  id             TEXT PRIMARY KEY,
  parent_id      TEXT,
  kind           TEXT NOT NULL DEFAULT 'forum',
  slug           TEXT NOT NULL UNIQUE,
  name           TEXT NOT NULL,
  description    TEXT,
  icon           TEXT NOT NULL DEFAULT '',
  tint           TEXT NOT NULL DEFAULT 'blue',
  position       INTEGER NOT NULL DEFAULT 0,
  read_access    TEXT NOT NULL DEFAULT 'everyone',
  post_access    TEXT NOT NULL DEFAULT 'members',
  layout         TEXT NOT NULL DEFAULT 'discussion',
  locked         INTEGER NOT NULL DEFAULT 0,
  moderation     TEXT NOT NULL DEFAULT 'inherit',
  topic_count    INTEGER NOT NULL DEFAULT 0,
  post_count     INTEGER NOT NULL DEFAULT 0,
  last_topic_id  TEXT,
  last_post_id   TEXT,
  last_member_id TEXT,
  last_post_at   TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX forum_forums_parent_idx ON forum_forums (parent_id, position);

CREATE TABLE forum_topics (
  id              TEXT PRIMARY KEY,
  forum_id        TEXT NOT NULL,
  member_id       TEXT NOT NULL,
  title           TEXT NOT NULL,
  slug            TEXT NOT NULL UNIQUE,
  tags            TEXT NOT NULL DEFAULT '',
  status          TEXT NOT NULL DEFAULT 'published',
  sticky          INTEGER NOT NULL DEFAULT 0,
  locked          INTEGER NOT NULL DEFAULT 0,
  solved_post_id  TEXT,
  view_count      INTEGER NOT NULL DEFAULT 0,
  reply_count     INTEGER NOT NULL DEFAULT 0,
  like_count      INTEGER NOT NULL DEFAULT 0,
  last_number     INTEGER NOT NULL DEFAULT 1,
  first_post_id   TEXT,
  last_post_id    TEXT,
  last_member_id  TEXT,
  last_post_at    TEXT NOT NULL,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);
CREATE INDEX forum_topics_forum_idx ON forum_topics (forum_id, status, sticky, last_post_at);
CREATE INDEX forum_topics_latest_idx ON forum_topics (status, last_post_at);
CREATE INDEX forum_topics_member_idx ON forum_topics (member_id, created_at);

CREATE TABLE forum_posts (
  id           TEXT PRIMARY KEY,
  topic_id     TEXT NOT NULL,
  member_id    TEXT NOT NULL,
  number       INTEGER NOT NULL DEFAULT 1,
  reply_to_id  TEXT,
  body         TEXT,
  status       TEXT NOT NULL DEFAULT 'published',
  like_count   INTEGER NOT NULL DEFAULT 0,
  edit_count   INTEGER NOT NULL DEFAULT 0,
  edited_at    TEXT,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX forum_posts_topic_idx ON forum_posts (topic_id, number);
CREATE INDEX forum_posts_member_idx ON forum_posts (member_id, created_at);
CREATE INDEX forum_posts_status_idx ON forum_posts (status, created_at);

CREATE TABLE forum_reads (
  member_id    TEXT NOT NULL,
  topic_id     TEXT NOT NULL,
  last_number  INTEGER NOT NULL DEFAULT 0,
  updated_at   TEXT NOT NULL,
  PRIMARY KEY (member_id, topic_id)
);

CREATE TABLE forum_subscriptions (
  member_id    TEXT NOT NULL,
  target_kind  TEXT NOT NULL,
  target_id    TEXT NOT NULL,
  created_at   TEXT NOT NULL,
  PRIMARY KEY (member_id, target_kind, target_id)
);
CREATE INDEX forum_subscriptions_target_idx ON forum_subscriptions (target_kind, target_id);

CREATE TABLE forum_bookmarks (
  member_id   TEXT NOT NULL,
  post_id     TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (member_id, post_id)
);
