-- Tools → Moderation & Reports: one queue for what readers report in the
-- Forums, Social Networking and the comments.
--
-- Forum and network reports keep their own rows and statuses
-- (forum_reports, community_reports). Ghost's comment_reports is only "who
-- reported which comment", with no status, and stays exactly as Ghost has
-- it (it is exported and imported as Ghost data). What staff decided about
-- a reported comment lives here instead: a report newer than the mark
-- opens it again.
CREATE TABLE IF NOT EXISTS moderation_marks (
  id          TEXT PRIMARY KEY,
  source      TEXT NOT NULL,
  target_id   TEXT NOT NULL,
  status      TEXT NOT NULL DEFAULT 'resolved',
  note        TEXT NOT NULL DEFAULT '',
  updated_at  TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS moderation_marks_target ON moderation_marks (source, target_id);
