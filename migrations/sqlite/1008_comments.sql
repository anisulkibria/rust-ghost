-- comments: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE comments (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    member_id TEXT(24) REFERENCES members(id) ON DELETE SET NULL,
    parent_id TEXT(24) REFERENCES comments(id) ON DELETE CASCADE,
    in_reply_to_id TEXT(24) REFERENCES comments(id) ON DELETE SET NULL,
    status TEXT(50) NOT NULL DEFAULT 'published',
    html TEXT,
    edited_at TEXT,
    pinned_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX comments_post_id_idx ON comments (post_id, status);
CREATE INDEX comments_parent_id_idx ON comments (parent_id, status);
CREATE INDEX comments_in_reply_to_id_idx ON comments (in_reply_to_id, status);
CREATE INDEX comments_member_id_idx ON comments (member_id, status);
CREATE INDEX comments_created_at_idx ON comments (created_at, id);

CREATE TABLE comment_likes (
    id TEXT PRIMARY KEY NOT NULL,
    comment_id TEXT(24) NOT NULL REFERENCES comments(id) ON DELETE CASCADE,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL
, score INTEGER NOT NULL DEFAULT 1);
CREATE UNIQUE INDEX comment_likes_unique ON comment_likes (comment_id, member_id);
CREATE INDEX comment_likes_comment_id_idx ON comment_likes (comment_id);

CREATE TABLE comment_reports (
    id TEXT PRIMARY KEY NOT NULL,
    comment_id TEXT(24) NOT NULL REFERENCES comments(id) ON DELETE CASCADE,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX comment_reports_unique ON comment_reports (comment_id, member_id);
CREATE INDEX comment_reports_comment_id_idx ON comment_reports (comment_id);

CREATE TABLE moderation_marks (
  id          TEXT PRIMARY KEY,
  source      TEXT NOT NULL,
  target_id   TEXT NOT NULL,
  status      TEXT NOT NULL DEFAULT 'resolved',
  note        TEXT NOT NULL DEFAULT '',
  updated_at  TEXT NOT NULL
);
CREATE UNIQUE INDEX moderation_marks_target ON moderation_marks (source, target_id);
