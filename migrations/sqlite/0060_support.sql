-- ============================================================================
-- 0060_support.sql — Tools → Live Chat & Customer Support
-- ============================================================================
--
-- A chat widget on the public site and an inbox in the admin — what
-- Chatway, Tawk.to, Tidio, Chatwoot and LiveChat do. The rules for every
-- column are `vuuut_core::support`.
--
-- `support_visitors` — somebody who opened the widget and wrote.
--   token_hash   sha-256 of the random token in their `vuuut-chat` cookie;
--                the token itself is never stored
--   member_id    the site member, when they were signed in
--   blocked      1: their messages are refused (and anyone on the same
--                ip_hash who has no cookie yet)
--   ip_hash      salted hash, never the address itself
--
-- `support_conversations` — one thread between a visitor and the team.
--   number       #1, #2… for people to refer to
--   channel      chat (live) | form (a message left while away)
--   status       open | pending (waiting on the visitor) | resolved
--   assignee_id  the staff user it belongs to, or NULL
--   unread_agent visitor messages no agent has opened yet
--   last_from    visitor | agent — who spoke last
--   rating       1 good, -1 bad, 0 not rated
--   *_typing_at  the last keystroke each side reported
--   emailed_at   the last time the visitor was emailed a reply they missed
--
-- `support_messages` — one message. `seq` counts up within a conversation,
--   and is what the widget and the inbox poll "after".
--   author       visitor | agent | note (private, staff only) | system
--
-- `support_canned` — saved replies, inserted with /shortcut.
-- `support_articles` — help articles the widget can search.
-- `support_presence` — when each agent's inbox last checked in.
--
-- Ships switched off: no widget on any page until somebody turns it on.

CREATE TABLE IF NOT EXISTS support_visitors (
  id            TEXT PRIMARY KEY,
  token_hash    TEXT NOT NULL UNIQUE,
  name          TEXT NOT NULL DEFAULT '',
  email         TEXT NOT NULL DEFAULT '',
  member_id     TEXT,
  blocked       INTEGER NOT NULL DEFAULT 0,
  ip_hash       TEXT NOT NULL DEFAULT '',
  user_agent    TEXT NOT NULL DEFAULT '',
  last_page     TEXT NOT NULL DEFAULT '',
  first_seen_at TEXT NOT NULL,
  last_seen_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS support_visitors_ip_idx ON support_visitors (ip_hash);

CREATE TABLE IF NOT EXISTS support_conversations (
  id                TEXT PRIMARY KEY,
  number            INTEGER NOT NULL UNIQUE,
  visitor_id        TEXT NOT NULL,
  channel           TEXT NOT NULL DEFAULT 'chat',
  status            TEXT NOT NULL DEFAULT 'open',
  assignee_id       TEXT,
  page_url          TEXT NOT NULL DEFAULT '',
  referrer          TEXT NOT NULL DEFAULT '',
  labels            TEXT NOT NULL DEFAULT '',
  unread_agent      INTEGER NOT NULL DEFAULT 0,
  last_from         TEXT NOT NULL DEFAULT 'visitor',
  last_preview      TEXT NOT NULL DEFAULT '',
  last_message_at   TEXT NOT NULL,
  first_response_at TEXT,
  resolved_at       TEXT,
  rating            INTEGER NOT NULL DEFAULT 0,
  rating_comment    TEXT NOT NULL DEFAULT '',
  visitor_seen_at   TEXT,
  visitor_typing_at TEXT,
  agent_typing_at   TEXT,
  agent_typing_name TEXT NOT NULL DEFAULT '',
  emailed_at        TEXT,
  created_at        TEXT NOT NULL,
  updated_at        TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS support_conversations_status_idx ON support_conversations (status, last_message_at);
CREATE INDEX IF NOT EXISTS support_conversations_visitor_idx ON support_conversations (visitor_id);
CREATE INDEX IF NOT EXISTS support_conversations_assignee_idx ON support_conversations (assignee_id);

CREATE TABLE IF NOT EXISTS support_messages (
  id              TEXT PRIMARY KEY,
  conversation_id TEXT NOT NULL,
  seq             INTEGER NOT NULL,
  author          TEXT NOT NULL,
  user_id         TEXT,
  author_name     TEXT NOT NULL DEFAULT '',
  body            TEXT NOT NULL,
  created_at      TEXT NOT NULL,
  UNIQUE (conversation_id, seq)
);

CREATE TABLE IF NOT EXISTS support_canned (
  id         TEXT PRIMARY KEY,
  shortcut   TEXT NOT NULL UNIQUE,
  title      TEXT NOT NULL,
  body       TEXT NOT NULL,
  uses       INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS support_articles (
  id         TEXT PRIMARY KEY,
  title      TEXT NOT NULL,
  body       TEXT NOT NULL,
  category   TEXT NOT NULL DEFAULT '',
  status     TEXT NOT NULL DEFAULT 'published',
  position   INTEGER NOT NULL DEFAULT 0,
  views      INTEGER NOT NULL DEFAULT 0,
  helpful    INTEGER NOT NULL DEFAULT 0,
  unhelpful  INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS support_presence (
  user_id      TEXT PRIMARY KEY,
  away         INTEGER NOT NULL DEFAULT 0,
  last_seen_at TEXT NOT NULL
);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'support','support_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_greeting','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_reply_time','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_away_message','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_color','#FF1A75','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_position','right','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_prechat','optional','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_availability','auto','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_offline','form','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_hours_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_hours_days','1,2,3,4,5','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_hours_open','09:00','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_hours_close','17:00','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_timezone','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_rating','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_articles','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_email_replies','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_auto_close_hours','24','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_hide_paths','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_sound','true','boolean',datetime('now'),datetime('now'));
