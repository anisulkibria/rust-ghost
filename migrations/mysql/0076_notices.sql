-- ============================================================================
-- 0076_notices.sql — Tools → Notice board
-- ============================================================================
--
-- A notice board for any site that publishes circulars: a school's notices,
-- a ministry's orders, an NGO's tenders. Separate from the Institute app's
-- own `ims_notices` (which serves its portal audiences).
--
-- notice_boards      a site can have several boards — Notices, Tenders,
--                    Recruitment — each at its own address (`path`, one to
--                    three segments: "notices", "tenders", "about/circulars")
--                    with its own introduction and settings. A hidden board
--                    shows nowhere.
-- notices            one row per notice, on one board.
--                      status       draft | published
--                      published_at UTC 'YYYY-MM-DD HH:MM:SS'; in the future =
--                                   scheduled (shown from then on)
--                      expires_on   'YYYY-MM-DD' or ''; after it the notice
--                                   moves to the archive
--                      priority     normal | important | urgent
--                      reference    the memo / circular number, free text
--                      issued_by    the office or person issuing it
--                      audience     who it is for, free text ("Parents")
-- notice_categories  a board's sections, with a tint.
-- notice_files       the downloads on a notice. The bytes are in
--                    content/files/ (the media library's file family); the
--                    row keeps the visitor-facing name, type, size and a
--                    download count. `family` (pdf, doc, sheet, slides,
--                    image, archive, text) is what the list filters on.
--
-- Counts are BIGINT on MySQL and added up in Rust, never with SUM().

CREATE TABLE IF NOT EXISTS notice_boards (
  id           VARCHAR(24) PRIMARY KEY,
  name         VARCHAR(120) NOT NULL,
  path         VARCHAR(80) NOT NULL UNIQUE,
  intro        VARCHAR(500) NOT NULL DEFAULT '',
  visible      BIGINT NOT NULL DEFAULT 1,
  archive      BIGINT NOT NULL DEFAULT 1,
  show_counts  BIGINT NOT NULL DEFAULT 0,
  per_page     BIGINT NOT NULL DEFAULT 20,
  new_days     BIGINT NOT NULL DEFAULT 7,
  sort_order   BIGINT NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS notice_categories (
  id           VARCHAR(24) PRIMARY KEY,
  board_id     VARCHAR(24) NOT NULL DEFAULT '',
  name         VARCHAR(120) NOT NULL,
  slug         VARCHAR(120) NOT NULL,
  description  VARCHAR(500) NOT NULL DEFAULT '',
  tint         VARCHAR(16) NOT NULL DEFAULT 'blue',
  sort_order   BIGINT NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE INDEX notice_categories_board ON notice_categories(board_id, slug);

CREATE TABLE IF NOT EXISTS notices (
  id            VARCHAR(24) PRIMARY KEY,
  title         VARCHAR(191) NOT NULL,
  slug          VARCHAR(191) NOT NULL UNIQUE,
  board_id      VARCHAR(24) NOT NULL DEFAULT '',
  summary       VARCHAR(500) NOT NULL DEFAULT '',
  body          MEDIUMTEXT,
  category_id   VARCHAR(24) NOT NULL DEFAULT '',
  reference     VARCHAR(120) NOT NULL DEFAULT '',
  issued_by     VARCHAR(160) NOT NULL DEFAULT '',
  audience      VARCHAR(160) NOT NULL DEFAULT '',
  priority      VARCHAR(16) NOT NULL DEFAULT 'normal',
  pinned        BIGINT NOT NULL DEFAULT 0,
  status        VARCHAR(16) NOT NULL DEFAULT 'draft',
  published_at  VARCHAR(32) NOT NULL DEFAULT '',
  expires_on    VARCHAR(10) NOT NULL DEFAULT '',
  views         BIGINT NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX notices_live ON notices(board_id, status, published_at);
CREATE INDEX notices_category ON notices(category_id);

CREATE TABLE IF NOT EXISTS notice_files (
  id          VARCHAR(24) PRIMARY KEY,
  notice_id   VARCHAR(24) NOT NULL,
  name        VARCHAR(191) NOT NULL,
  ext         VARCHAR(12) NOT NULL DEFAULT '',
  family      VARCHAR(16) NOT NULL DEFAULT 'file',
  size        BIGINT NOT NULL DEFAULT 0,
  path        VARCHAR(400) NOT NULL DEFAULT '',
  url         VARCHAR(500) NOT NULL,
  downloads   BIGINT NOT NULL DEFAULT 0,
  sort_order  BIGINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX notice_files_notice ON notice_files(notice_id, sort_order);
CREATE INDEX notice_files_family ON notice_files(family);
