-- notices: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE notice_boards (
  id           VARCHAR(24) PRIMARY KEY,
  name         VARCHAR(120) NOT NULL,
  path         VARCHAR(80) NOT NULL UNIQUE,
  intro        VARCHAR(500) NOT NULL DEFAULT '',
  visible      INTEGER NOT NULL DEFAULT 1,
  archive      INTEGER NOT NULL DEFAULT 1,
  show_counts  INTEGER NOT NULL DEFAULT 0,
  per_page     INTEGER NOT NULL DEFAULT 20,
  new_days     INTEGER NOT NULL DEFAULT 7,
  sort_order   INTEGER NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
, deadline TEXT NOT NULL DEFAULT 'valid');

CREATE TABLE notices (
  id            VARCHAR(24) PRIMARY KEY,
  title         VARCHAR(191) NOT NULL,
  slug          VARCHAR(191) NOT NULL UNIQUE,
  board_id      VARCHAR(24) NOT NULL DEFAULT '',
  summary       VARCHAR(500) NOT NULL DEFAULT '',
  body          TEXT,
  category_id   VARCHAR(24) NOT NULL DEFAULT '',
  reference     VARCHAR(120) NOT NULL DEFAULT '',
  issued_by     VARCHAR(160) NOT NULL DEFAULT '',
  audience      VARCHAR(160) NOT NULL DEFAULT '',
  priority      VARCHAR(16) NOT NULL DEFAULT 'normal',
  pinned        INTEGER NOT NULL DEFAULT 0,
  status        VARCHAR(16) NOT NULL DEFAULT 'draft',
  published_at  VARCHAR(32) NOT NULL DEFAULT '',
  expires_on    VARCHAR(10) NOT NULL DEFAULT '',
  views         INTEGER NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL
, issued_on TEXT NOT NULL DEFAULT '');
CREATE INDEX notices_live ON notices(board_id, status, published_at);
CREATE INDEX notices_category ON notices(category_id);

CREATE TABLE notice_files (
  id          VARCHAR(24) PRIMARY KEY,
  notice_id   VARCHAR(24) NOT NULL,
  name        VARCHAR(191) NOT NULL,
  ext         VARCHAR(12) NOT NULL DEFAULT '',
  family      VARCHAR(16) NOT NULL DEFAULT 'file',
  size        INTEGER NOT NULL DEFAULT 0,
  path        VARCHAR(400) NOT NULL DEFAULT '',
  url         VARCHAR(500) NOT NULL,
  downloads   INTEGER NOT NULL DEFAULT 0,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL
);
CREATE INDEX notice_files_notice ON notice_files(notice_id, sort_order);
CREATE INDEX notice_files_family ON notice_files(family);
