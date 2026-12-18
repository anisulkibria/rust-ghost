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
