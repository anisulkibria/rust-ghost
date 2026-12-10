-- ============================================================================
-- 0071_announcements_comments.sql — many announcements; finer comment rules
-- ============================================================================
--
-- `announcements` — Tools → Announcement keeps a list instead of one bar.
--   title       what staff call it; never shown on the site
--   content     Markdown, shown in the bar
--   background  dark | light | accent (Ghost's three)
--   visibility  JSON array of visitors | free_members | paid_members
--   starts_at   UTC; NULL = as soon as it is on
--   ends_at     UTC; NULL = until it is switched off. Expiry is not a status:
--               a bar past its end is simply not live.
--   status      on | off (switched off by hand)
--   priority    higher wins when several are live for the same visitor
-- vuuut_api::announcements keeps Ghost's announcement_* settings in step
-- with the top live one, so themes and the Admin API see what is showing.
-- The single announcement a site already had becomes the first row.
CREATE TABLE IF NOT EXISTS announcements (
  id          VARCHAR(24) PRIMARY KEY,
  title       VARCHAR(191) NOT NULL,
  content     TEXT NOT NULL,
  background  VARCHAR(16) NOT NULL DEFAULT 'dark',
  visibility  VARCHAR(191) NOT NULL DEFAULT '[]',
  starts_at   VARCHAR(32),
  ends_at     VARCHAR(32),
  status      VARCHAR(16) NOT NULL DEFAULT 'on',
  priority    BIGINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);
CREATE INDEX IF NOT EXISTS announcements_status ON announcements (status);

INSERT INTO announcements (id,title,content,background,visibility,status,priority,created_at,updated_at)
SELECT lower(hex(randomblob(12))),'Announcement',c.value,
  COALESCE((SELECT value FROM settings WHERE key='announcement_background'),'dark'),
  COALESCE((SELECT value FROM settings WHERE key='announcement_visibility'),'[]'),
  'on',0,datetime('now'),datetime('now')
FROM settings c WHERE c.key='announcement_content' AND c.value IS NOT NULL AND c.value <> '';

-- Comments: which paid tiers may comment when commenting is "paid" (empty =
-- every paid member), and who may read comments at all:
-- everyone | members | paid.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'comments','comments_tiers','[]','array',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'comments','comments_visibility','everyone','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'comments','comments_last_audience','all','string',datetime('now'),datetime('now'));
