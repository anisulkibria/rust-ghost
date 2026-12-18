-- Table consolidation step 2.13 (docs/table-consolidation.md).
--
-- Likes, reports and notifications meant the same thing in the Social
-- network app and in Forums, so each pair becomes one shared `network_*`
-- table with an `app` column ('community' | 'forums'). Ids are kept.
-- A forum report is target_kind 'post', target_id = the forum post.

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
