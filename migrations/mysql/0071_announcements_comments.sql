-- ============================================================================
-- 0071_announcements_comments.sql — many announcements; finer comment rules
-- ============================================================================
--
-- See the SQLite copy for what each column means.
CREATE TABLE IF NOT EXISTS announcements (
  id          VARCHAR(24) PRIMARY KEY,
  title       VARCHAR(191) NOT NULL,
  content     MEDIUMTEXT NOT NULL,
  background  VARCHAR(16) NOT NULL DEFAULT 'dark',
  visibility  VARCHAR(191) NOT NULL DEFAULT '[]',
  starts_at   VARCHAR(32),
  ends_at     VARCHAR(32),
  status      VARCHAR(16) NOT NULL DEFAULT 'on',
  priority    BIGINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX announcements_status (status)
);

INSERT INTO announcements (id,title,content,background,visibility,status,priority,created_at,updated_at)
SELECT lower(hex(RANDOM_BYTES(12))),'Announcement',c.value,
  COALESCE((SELECT b.value FROM settings b WHERE b.`key`='announcement_background'),'dark'),
  COALESCE((SELECT v.value FROM settings v WHERE v.`key`='announcement_visibility'),'[]'),
  'on',0,UTC_TIMESTAMP(),UTC_TIMESTAMP()
FROM settings c WHERE c.`key`='announcement_content' AND c.value IS NOT NULL AND c.value <> '';

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'comments','comments_tiers','[]','array',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'comments','comments_visibility','everyone','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'comments','comments_last_audience','all','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());
