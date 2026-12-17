-- ============================================================================
-- 0079_reviews_calendars_maps.sql — Tools → Reviews, Calendars and Maps
-- ============================================================================
--
-- The MySQL twin of sqlite/0079; the column notes are there. Several apps
-- kept their own reviews, calendar and maps (LMS course reviews, podcast
-- listener reviews, portfolio testimonials, the Institute's academic
-- calendar, a map embed of their own in Directory, Properties and Events).
-- Three tools now do those jobs and the apps use them.
--
-- Booleans are SMALLINT and text read back is VARCHAR (the Any driver reads
-- neither TINYINT nor TEXT). A review's body is capped at 5,000 characters;
-- longer quotes from portfolio_testimonials are cut there.

CREATE TABLE IF NOT EXISTS reviews (
  id          VARCHAR(24) PRIMARY KEY,
  subject     VARCHAR(20) NOT NULL DEFAULT 'site',
  subject_id  VARCHAR(24) NOT NULL DEFAULT '',
  member_id   VARCHAR(24) NOT NULL DEFAULT '',
  author      VARCHAR(120) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  role        VARCHAR(120) NOT NULL DEFAULT '',
  company     VARCHAR(120) NOT NULL DEFAULT '',
  photo       VARCHAR(500) NOT NULL DEFAULT '',
  rating      INT NOT NULL DEFAULT 5,
  title       VARCHAR(160) NOT NULL DEFAULT '',
  body        VARCHAR(5000) NOT NULL DEFAULT '',
  source      VARCHAR(20) NOT NULL DEFAULT 'site',
  status      VARCHAR(20) NOT NULL DEFAULT 'published',
  featured    SMALLINT NOT NULL DEFAULT 0,
  sort_order  INT NOT NULL DEFAULT 0,
  reply       VARCHAR(2000) NOT NULL DEFAULT '',
  replied_at  VARCHAR(32) NOT NULL DEFAULT '',
  ip_hash     VARCHAR(64) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX reviews_subject_idx ON reviews(subject, subject_id, status);
CREATE INDEX reviews_status_idx ON reviews(status, created_at);

CREATE TABLE IF NOT EXISTS calendars (
  id            VARCHAR(24) PRIMARY KEY,
  name          VARCHAR(120) NOT NULL,
  slug          VARCHAR(120) NOT NULL UNIQUE,
  description   VARCHAR(500) NOT NULL DEFAULT '',
  tint          VARCHAR(16) NOT NULL DEFAULT 'blue',
  public        SMALLINT NOT NULL DEFAULT 1,
  default_view  VARCHAR(10) NOT NULL DEFAULT 'month',
  week_start    INT NOT NULL DEFAULT 1,
  events        SMALLINT NOT NULL DEFAULT 0,
  app           VARCHAR(20) NOT NULL DEFAULT '',
  sort_order    INT NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS calendar_entries (
  id           VARCHAR(24) PRIMARY KEY,
  calendar_id  VARCHAR(24) NOT NULL,
  title        VARCHAR(200) NOT NULL,
  kind         VARCHAR(20) NOT NULL DEFAULT 'event',
  starts_on    VARCHAR(10) NOT NULL,
  ends_on      VARCHAR(10) NOT NULL DEFAULT '',
  start_time   VARCHAR(5) NOT NULL DEFAULT '',
  end_time     VARCHAR(5) NOT NULL DEFAULT '',
  location     VARCHAR(300) NOT NULL DEFAULT '',
  url          VARCHAR(500) NOT NULL DEFAULT '',
  summary      VARCHAR(2000) NOT NULL DEFAULT '',
  recur        VARCHAR(10) NOT NULL DEFAULT 'none',
  recur_until  VARCHAR(10) NOT NULL DEFAULT '',
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX calendar_entries_cal_idx ON calendar_entries(calendar_id, starts_on);

CREATE TABLE IF NOT EXISTS maps (
  id             VARCHAR(24) PRIMARY KEY,
  name           VARCHAR(120) NOT NULL,
  slug           VARCHAR(120) NOT NULL UNIQUE,
  status         VARCHAR(10) NOT NULL DEFAULT 'active',
  style          VARCHAR(16) NOT NULL DEFAULT '',
  height         INT NOT NULL DEFAULT 420,
  zoom           INT NOT NULL DEFAULT 0,
  center_lat     VARCHAR(24) NOT NULL DEFAULT '',
  center_lng     VARCHAR(24) NOT NULL DEFAULT '',
  source         VARCHAR(16) NOT NULL DEFAULT 'places',
  source_filter  VARCHAR(120) NOT NULL DEFAULT '',
  show_list      SMALLINT NOT NULL DEFAULT 1,
  search         SMALLINT NOT NULL DEFAULT 0,
  scroll_zoom    SMALLINT NOT NULL DEFAULT 0,
  pin_tint       VARCHAR(16) NOT NULL DEFAULT '',
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS map_places (
  id           VARCHAR(24) PRIMARY KEY,
  map_id       VARCHAR(24) NOT NULL,
  title        VARCHAR(160) NOT NULL,
  latitude     VARCHAR(24) NOT NULL DEFAULT '',
  longitude    VARCHAR(24) NOT NULL DEFAULT '',
  address      VARCHAR(300) NOT NULL DEFAULT '',
  description  VARCHAR(1000) NOT NULL DEFAULT '',
  url          VARCHAR(500) NOT NULL DEFAULT '',
  phone        VARCHAR(60) NOT NULL DEFAULT '',
  image        VARCHAR(500) NOT NULL DEFAULT '',
  tint         VARCHAR(16) NOT NULL DEFAULT '',
  category     VARCHAR(80) NOT NULL DEFAULT '',
  sort_order   INT NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX map_places_map_idx ON map_places(map_id, sort_order);

ALTER TABLE event_venues ADD COLUMN latitude VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE event_venues ADD COLUMN longitude VARCHAR(24) NOT NULL DEFAULT '';

-- reviews from the apps

INSERT INTO reviews (id, subject, subject_id, member_id, author, email, rating, title, body, source, status, created_at, updated_at)
SELECT r.id, 'course', r.course_id, r.member_id, COALESCE(NULLIF(m.name, ''), 'A student'), COALESCE(m.email, ''),
       r.rating, r.title, LEFT(COALESCE(r.body, ''), 5000), 'site',
       CASE WHEN r.status IN ('pending', 'published', 'hidden') THEN r.status ELSE 'hidden' END,
       r.created_at, r.updated_at
FROM lms_reviews r
LEFT JOIN members m ON m.id = r.member_id
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = r.id);

INSERT INTO reviews (id, subject, subject_id, author, rating, title, body, source, status, featured, created_at, updated_at)
SELECT p.id, 'show', p.show_id, p.author, p.rating, LEFT(p.title, 160), LEFT(COALESCE(p.body, ''), 5000),
       CASE WHEN p.source IN ('apple', 'spotify', 'email', 'social') THEN p.source ELSE 'other' END,
       'published', p.featured, p.created_at, p.created_at
FROM podcast_reviews p
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = p.id);

INSERT INTO reviews (id, subject, subject_id, author, role, company, photo, rating, body, source, status, featured, sort_order, created_at, updated_at)
SELECT t.id,
       CASE WHEN COALESCE(t.project_id, '') <> '' THEN 'project' ELSE 'site' END,
       COALESCE(t.project_id, ''), t.author, t.role, t.company, t.photo, t.rating, LEFT(COALESCE(t.quote, ''), 5000),
       'direct', 'published', t.featured, t.sort_order, t.created_at, t.updated_at
FROM portfolio_testimonials t
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = t.id);

-- the Institute's academic calendar

INSERT INTO calendars (id, name, slug, description, tint, public, default_view, week_start, events, app, sort_order, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), 'Academic calendar',
       CASE WHEN EXISTS (SELECT 1 FROM (SELECT slug FROM calendars) c WHERE c.slug = 'academic-calendar') THEN CONCAT('academic-calendar-', lower(hex(RANDOM_BYTES(2)))) ELSE 'academic-calendar' END,
       'Term dates, exams, holidays and admissions.', 'purple', 1, 'list', 1, 0, 'ims', 0,
       DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s')
FROM DUAL
WHERE EXISTS (SELECT 1 FROM ims_calendar)
  AND NOT EXISTS (SELECT 1 FROM (SELECT app FROM calendars) c WHERE c.app = 'ims');

INSERT INTO calendar_entries (id, calendar_id, title, kind, starts_on, ends_on, summary, created_at, updated_at)
SELECT e.id, c.id, LEFT(e.title, 200),
       CASE WHEN e.kind IN ('term', 'exam', 'holiday', 'event', 'admission') THEN e.kind ELSE 'event' END,
       e.starts_on, CASE WHEN e.ends_on = e.starts_on THEN '' ELSE e.ends_on END, LEFT(e.summary, 2000), e.created_at, e.updated_at
FROM ims_calendar e
JOIN calendars c ON c.app = 'ims'
WHERE NOT EXISTS (SELECT 1 FROM calendar_entries x WHERE x.id = e.id);

-- settings

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'reviews','reviews_collect','anyone','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'reviews','reviews_moderate','visitors','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'reviews','reviews_courses','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maps','maps_style','voyager','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maps','maps_pin','red','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'maps','maps_scroll_zoom','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());

-- MySQL will not read the table an UPDATE writes, except through a derived table.
UPDATE settings SET value = COALESCE((SELECT v FROM (SELECT value AS v FROM settings WHERE `key` = 'lms_reviews') old), 'true') WHERE `key` = 'reviews_courses';
UPDATE settings SET value = 'all' WHERE `key` = 'reviews_moderate'
  AND EXISTS (SELECT 1 FROM (SELECT value FROM settings WHERE `key` = 'lms_moderate_reviews') old WHERE old.value = 'true');
DELETE FROM settings WHERE `key` IN ('lms_reviews', 'lms_moderate_reviews');

DROP TABLE IF EXISTS lms_reviews;
DROP TABLE IF EXISTS podcast_reviews;
DROP TABLE IF EXISTS portfolio_testimonials;
DROP TABLE IF EXISTS ims_calendar;
