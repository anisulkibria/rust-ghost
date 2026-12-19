-- support: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE support_visitors (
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
CREATE INDEX support_visitors_ip_idx ON support_visitors (ip_hash);

CREATE TABLE support_conversations (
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
CREATE INDEX support_conversations_status_idx ON support_conversations (status, last_message_at);
CREATE INDEX support_conversations_visitor_idx ON support_conversations (visitor_id);
CREATE INDEX support_conversations_assignee_idx ON support_conversations (assignee_id);

CREATE TABLE support_messages (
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

CREATE TABLE support_canned (
  id         TEXT PRIMARY KEY,
  shortcut   TEXT NOT NULL UNIQUE,
  title      TEXT NOT NULL,
  body       TEXT NOT NULL,
  uses       INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE support_articles (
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

CREATE TABLE support_presence (
  user_id      TEXT PRIMARY KEY,
  away         INTEGER NOT NULL DEFAULT 0,
  last_seen_at TEXT NOT NULL
);
