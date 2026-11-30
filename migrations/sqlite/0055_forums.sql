-- ============================================================================
-- 0055_forums.sql — Tools → Forums & Discussion Boards
-- ============================================================================
--
-- What Discourse, phpBB, bbPress, wpForo and Asgaros Forum have in common,
-- built on the site's own members (sign-in stays with Portal): a board of
-- categories and forums, topics made of numbered Markdown posts, and the
-- reading and moderation tools around them.
--
-- `forum_forums` — the board's structure, two kinds in one tree:
--   kind         category (a heading, top level only) | forum
--   parent_id    a forum's category, or its parent forum (a subforum)
--   read_access  everyone | members | paid | moderators
--   post_access  members | paid | moderators (starting topics and replying)
--   layout       discussion | qa (a topic's starter can accept an answer)
--   locked       1 = read only for everyone but moderators
--   moderation   inherit (the board's setting) | off | all
--   last_*       the newest visible post, for the board index
--
-- `forum_topics`
--   slug         unique, the topic's address
--   tags         ",tag,other," — commas round every tag so LIKE '%,x,%' finds one
--   status       published | pending (awaiting moderation) | hidden
--   sticky       0 normal | 1 sticky in its forum | 2 announcement (on every forum)
--   locked       1 = closed to new replies
--   solved_post_id  the accepted answer (Q&A forums)
--   last_number  the highest published post number, for unread counts
--
-- `forum_posts` — every post in a topic; number 1 is the opening post.
--   reply_to_id  the post this one answers, for "in reply to"
--   body         Markdown as typed; HTML only through `forums::render_markdown`
--   status       published | pending | hidden
--
-- `forum_profiles` — a member who has posted or set up their forum identity.
--   username     unique, lower-case [a-z0-9_.-], 3–30, the @mention
--   role         member | moderator (moderates every forum)
--   status       active | suspended (can read, cannot post, like or report)
--
-- `forum_reads` — the highest post number a member has seen, per topic.
-- `forum_subscriptions` — target_kind topic | forum: watching.
-- `forum_notifications` — kind: reply | mention | quote | like | solved |
--   watching (a new topic or reply in something watched) | moved
-- `forum_reports` — a post flagged to the moderators; status open |
--   resolved | dismissed.
--
-- Ships switched off.
CREATE TABLE IF NOT EXISTS forum_forums (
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
CREATE INDEX IF NOT EXISTS forum_forums_parent_idx ON forum_forums (parent_id, position);

CREATE TABLE IF NOT EXISTS forum_topics (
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
CREATE INDEX IF NOT EXISTS forum_topics_forum_idx ON forum_topics (forum_id, status, sticky, last_post_at);
CREATE INDEX IF NOT EXISTS forum_topics_latest_idx ON forum_topics (status, last_post_at);
CREATE INDEX IF NOT EXISTS forum_topics_member_idx ON forum_topics (member_id, created_at);

CREATE TABLE IF NOT EXISTS forum_posts (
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
CREATE INDEX IF NOT EXISTS forum_posts_topic_idx ON forum_posts (topic_id, number);
CREATE INDEX IF NOT EXISTS forum_posts_member_idx ON forum_posts (member_id, created_at);
CREATE INDEX IF NOT EXISTS forum_posts_status_idx ON forum_posts (status, created_at);

CREATE TABLE IF NOT EXISTS forum_likes (
  post_id     TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (post_id, member_id)
);

CREATE TABLE IF NOT EXISTS forum_profiles (
  member_id      TEXT PRIMARY KEY,
  username       TEXT NOT NULL UNIQUE,
  display_name   TEXT NOT NULL,
  avatar         TEXT NOT NULL DEFAULT '',
  title          TEXT NOT NULL DEFAULT '',
  signature      TEXT,
  role           TEXT NOT NULL DEFAULT 'member',
  status         TEXT NOT NULL DEFAULT 'active',
  email_replies  INTEGER NOT NULL DEFAULT 1,
  topic_count    INTEGER NOT NULL DEFAULT 0,
  post_count     INTEGER NOT NULL DEFAULT 0,
  likes_received INTEGER NOT NULL DEFAULT 0,
  solutions      INTEGER NOT NULL DEFAULT 0,
  last_seen_at   TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS forum_reads (
  member_id    TEXT NOT NULL,
  topic_id     TEXT NOT NULL,
  last_number  INTEGER NOT NULL DEFAULT 0,
  updated_at   TEXT NOT NULL,
  PRIMARY KEY (member_id, topic_id)
);

CREATE TABLE IF NOT EXISTS forum_subscriptions (
  member_id    TEXT NOT NULL,
  target_kind  TEXT NOT NULL,
  target_id    TEXT NOT NULL,
  created_at   TEXT NOT NULL,
  PRIMARY KEY (member_id, target_kind, target_id)
);
CREATE INDEX IF NOT EXISTS forum_subscriptions_target_idx ON forum_subscriptions (target_kind, target_id);

CREATE TABLE IF NOT EXISTS forum_bookmarks (
  member_id   TEXT NOT NULL,
  post_id     TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (member_id, post_id)
);

CREATE TABLE IF NOT EXISTS forum_notifications (
  id          TEXT PRIMARY KEY,
  member_id   TEXT NOT NULL,
  actor_id    TEXT,
  kind        TEXT NOT NULL,
  topic_id    TEXT,
  post_id     TEXT,
  read_at     TEXT,
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS forum_notifications_member_idx ON forum_notifications (member_id, read_at, created_at);

CREATE TABLE IF NOT EXISTS forum_reports (
  id           TEXT PRIMARY KEY,
  reporter_id  TEXT NOT NULL,
  post_id      TEXT NOT NULL,
  reason       TEXT NOT NULL DEFAULT '',
  status       TEXT NOT NULL DEFAULT 'open',
  note         TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  resolved_at  TEXT
);
CREATE INDEX IF NOT EXISTS forum_reports_status_idx ON forum_reports (status, created_at);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'forums','forums_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_base_path','forums','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_visibility','public','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_who_can_post','members','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_moderation','off','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_edit_window','0','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_per_page','20','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_signatures','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_email_replies','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_blocked_words','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_guidelines','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_notify_email','','string',datetime('now'),datetime('now'));
