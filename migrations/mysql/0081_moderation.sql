-- Tools → Moderation & Reports: one queue for what readers report in the
-- Forums, Social Networking and the comments. See the SQLite twin.
CREATE TABLE IF NOT EXISTS moderation_marks (
  id          VARCHAR(24) NOT NULL PRIMARY KEY,
  source      VARCHAR(20) NOT NULL,
  target_id   VARCHAR(24) NOT NULL,
  status      VARCHAR(20) NOT NULL DEFAULT 'resolved',
  note        VARCHAR(500) NOT NULL DEFAULT '',
  updated_at  VARCHAR(32) NOT NULL,
  UNIQUE KEY moderation_marks_target (source, target_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
