-- ============================================================================
-- 0060_support.sql (MySQL) — Tools → Live Chat & Customer Support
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
  id            VARCHAR(24) PRIMARY KEY,
  token_hash    VARCHAR(64) NOT NULL UNIQUE,
  name          VARCHAR(120) NOT NULL DEFAULT '',
  email         VARCHAR(191) NOT NULL DEFAULT '',
  member_id     VARCHAR(24) NULL,
  blocked       SMALLINT NOT NULL DEFAULT 0,
  ip_hash       VARCHAR(64) NOT NULL DEFAULT '',
  user_agent    VARCHAR(500) NOT NULL DEFAULT '',
  last_page     VARCHAR(500) NOT NULL DEFAULT '',
  first_seen_at VARCHAR(32) NOT NULL,
  last_seen_at  VARCHAR(32) NOT NULL,
  INDEX support_visitors_ip_idx (ip_hash)
);

CREATE TABLE IF NOT EXISTS support_conversations (
  id                VARCHAR(24) PRIMARY KEY,
  number            BIGINT NOT NULL UNIQUE,
  visitor_id        VARCHAR(24) NOT NULL,
  channel           VARCHAR(20) NOT NULL DEFAULT 'chat',
  status            VARCHAR(20) NOT NULL DEFAULT 'open',
  assignee_id       VARCHAR(24) NULL,
  page_url          VARCHAR(500) NOT NULL DEFAULT '',
  referrer          VARCHAR(500) NOT NULL DEFAULT '',
  labels            VARCHAR(300) NOT NULL DEFAULT '',
  unread_agent      BIGINT NOT NULL DEFAULT 0,
  last_from         VARCHAR(20) NOT NULL DEFAULT 'visitor',
  last_preview      VARCHAR(300) NOT NULL DEFAULT '',
  last_message_at   VARCHAR(32) NOT NULL,
  first_response_at VARCHAR(32) NULL,
  resolved_at       VARCHAR(32) NULL,
  rating            BIGINT NOT NULL DEFAULT 0,
  rating_comment    VARCHAR(500) NOT NULL DEFAULT '',
  visitor_seen_at   VARCHAR(32) NULL,
  visitor_typing_at VARCHAR(32) NULL,
  agent_typing_at   VARCHAR(32) NULL,
  agent_typing_name VARCHAR(120) NOT NULL DEFAULT '',
  emailed_at        VARCHAR(32) NULL,
  created_at        VARCHAR(32) NOT NULL,
  updated_at        VARCHAR(32) NOT NULL,
  INDEX support_conversations_status_idx (status, last_message_at),
  INDEX support_conversations_visitor_idx (visitor_id),
  INDEX support_conversations_assignee_idx (assignee_id)
);

CREATE TABLE IF NOT EXISTS support_messages (
  id              VARCHAR(24) PRIMARY KEY,
  conversation_id VARCHAR(24) NOT NULL,
  seq             BIGINT NOT NULL,
  author          VARCHAR(20) NOT NULL,
  user_id         VARCHAR(24) NULL,
  author_name     VARCHAR(120) NOT NULL DEFAULT '',
  body            VARCHAR(4000) NOT NULL,
  created_at      VARCHAR(32) NOT NULL,
  UNIQUE KEY support_messages_seq (conversation_id, seq)
);

CREATE TABLE IF NOT EXISTS support_canned (
  id         VARCHAR(24) PRIMARY KEY,
  shortcut   VARCHAR(40) NOT NULL UNIQUE,
  title      VARCHAR(160) NOT NULL,
  body       VARCHAR(4000) NOT NULL,
  uses       BIGINT NOT NULL DEFAULT 0,
  created_at VARCHAR(32) NOT NULL,
  updated_at VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS support_articles (
  id         VARCHAR(24) PRIMARY KEY,
  title      VARCHAR(160) NOT NULL,
  body       VARCHAR(10000) NOT NULL,
  category   VARCHAR(60) NOT NULL DEFAULT '',
  status     VARCHAR(20) NOT NULL DEFAULT 'published',
  position   BIGINT NOT NULL DEFAULT 0,
  views      BIGINT NOT NULL DEFAULT 0,
  helpful    BIGINT NOT NULL DEFAULT 0,
  unhelpful  BIGINT NOT NULL DEFAULT 0,
  created_at VARCHAR(32) NOT NULL,
  updated_at VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS support_presence (
  user_id      VARCHAR(24) PRIMARY KEY,
  away         SMALLINT NOT NULL DEFAULT 0,
  last_seen_at VARCHAR(32) NOT NULL
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'support','support_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_greeting','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_reply_time','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_away_message','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_color','#FF1A75','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_position','right','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_prechat','optional','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_availability','auto','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_offline','form','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_hours_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_hours_days','1,2,3,4,5','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_hours_open','09:00','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_hours_close','17:00','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_timezone','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_rating','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_articles','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_email_replies','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_auto_close_hours','24','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_hide_paths','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'support','support_sound','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());
