-- Apps → Docs & Updates: documentation, help articles and product updates.
--
-- A site has as many spaces as it needs (Documentation at /docs/, Helpdesk at
-- /helpdesk/, Updates at /updates/). A space's sections are rows of the shared `categories` table
-- (app = 'docs', board_id = the space). Nothing shows while `docs_enabled`
-- is off.

CREATE TABLE docs_spaces (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  -- the address, one to three segments without slashes at the ends
  path          TEXT NOT NULL UNIQUE,
  intro         TEXT NOT NULL DEFAULT '',
  -- guide: documentation, contents beside every page; help: one answer at a
  -- time; updates: what changed, newest first
  kind          TEXT NOT NULL DEFAULT 'guide',
  visible       INTEGER NOT NULL DEFAULT 1,
  -- public | members | paid
  access        TEXT NOT NULL DEFAULT 'public',
  search_hint   TEXT NOT NULL DEFAULT '',
  -- the "Still stuck?" box under every page; empty text hides it
  contact_text  TEXT NOT NULL DEFAULT '',
  contact_label TEXT NOT NULL DEFAULT '',
  contact_url   TEXT NOT NULL DEFAULT '',
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE docs_articles (
  id              TEXT PRIMARY KEY,
  space_id        TEXT NOT NULL,
  -- a `categories` row, or '' for an article above the sections
  section_id      TEXT NOT NULL DEFAULT '',
  title           TEXT NOT NULL,
  slug            TEXT NOT NULL,
  summary         TEXT NOT NULL DEFAULT '',
  content_lexical TEXT,
  content_html    TEXT,
  -- the words of the body, for search
  content_text    TEXT,
  -- extra words people search with, never shown
  keywords        TEXT NOT NULL DEFAULT '',
  -- an update's version ("2.4") and what is in it: new,improved,fixed,…
  version         TEXT NOT NULL DEFAULT '',
  labels          TEXT NOT NULL DEFAULT '',
  -- draft | published
  status          TEXT NOT NULL DEFAULT 'draft',
  featured        INTEGER NOT NULL DEFAULT 0,
  sort_order      INTEGER NOT NULL DEFAULT 0,
  seo_title       TEXT NOT NULL DEFAULT '',
  seo_description TEXT NOT NULL DEFAULT '',
  views           INTEGER NOT NULL DEFAULT 0,
  helpful         INTEGER NOT NULL DEFAULT 0,
  unhelpful       INTEGER NOT NULL DEFAULT 0,
  published_at    TEXT NOT NULL DEFAULT '',
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);
CREATE UNIQUE INDEX docs_articles_space_slug ON docs_articles (space_id, slug);
CREATE INDEX docs_articles_order_idx ON docs_articles (space_id, section_id, sort_order);

-- "Was this helpful?" with something written under it. Plain yes and no
-- answers are only counted on the article.
CREATE TABLE docs_feedback (
  id         TEXT PRIMARY KEY,
  article_id TEXT NOT NULL,
  helpful    INTEGER NOT NULL DEFAULT 0,
  comment    TEXT NOT NULL,
  email      TEXT NOT NULL DEFAULT '',
  -- new | done
  status     TEXT NOT NULL DEFAULT 'new',
  created_at TEXT NOT NULL
);
CREATE INDEX docs_feedback_status_idx ON docs_feedback (status, created_at);
CREATE INDEX docs_feedback_article_idx ON docs_feedback (article_id);

-- What readers searched for: the words and how many pages answered, no
-- visitor. Kept for 90 days.
CREATE TABLE docs_searches (
  id         TEXT PRIMARY KEY,
  space_id   TEXT NOT NULL,
  query      TEXT NOT NULL,
  results    INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
CREATE INDEX docs_searches_when_idx ON docs_searches (created_at);

INSERT INTO site_settings (id, `group`, key, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'docs', 'docs_enabled', 'false', 'boolean', NULL, datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM site_settings WHERE key = 'docs_enabled');
INSERT INTO site_settings (id, `group`, key, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'docs', 'docs_in_sidebar', 'false', 'boolean', NULL, datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM site_settings WHERE key = 'docs_in_sidebar');
INSERT INTO site_settings (id, `group`, key, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'docs', 'docs_feedback', 'true', 'boolean', NULL, datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM site_settings WHERE key = 'docs_feedback');
INSERT INTO site_settings (id, `group`, key, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'docs', 'docs_log_searches', 'true', 'boolean', NULL, datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM site_settings WHERE key = 'docs_log_searches');
INSERT INTO site_settings (id, `group`, key, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'docs', 'docs_notify_email', '', 'string', NULL, datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM site_settings WHERE key = 'docs_notify_email');
