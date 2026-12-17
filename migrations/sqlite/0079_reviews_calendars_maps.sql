-- ============================================================================
-- 0079_reviews_calendars_maps.sql — Tools → Reviews, Calendars and Maps
-- ============================================================================
--
-- Several apps kept their own reviews, calendar and maps: LMS course reviews,
-- podcast listener reviews, portfolio testimonials, the Institute's academic
-- calendar, and a map embed of their own in Directory, Properties and Events.
-- Three tools now do those jobs for every kind of site, and the apps use them.
--
-- reviews            one row per review or testimonial, about one subject:
--                      subject     site | course | show | project | product |
--                                  listing | property | service | event
--                                  (site = the business as a whole)
--                      subject_id  the course, show, project… id; '' for site
--                      member_id   set when a signed-in member wrote it
--                      rating      1–5, or 0 for a quote without stars
--                      source      where it was written: site, google,
--                                  facebook, trustpilot, yelp, apple,
--                                  spotify, email, social, direct, other
--                      status      pending | published | hidden | spam
--                      reply       the owner's public answer, plain text
--                      ip_hash     a salted hash, to limit one visitor's
--                                  reviews; never the address itself
-- calendars          a calendar shown on the site (Academic calendar,
--                    Opening hours & holidays…).
--                      default_view  month | list | agenda
--                      week_start    0 Sunday, 1 Monday
--                      events        1 = also shows the Events app's sessions
--                      app           '' or the app that reads it ('ims' is
--                                    the Institute's academic calendar)
-- calendar_entries   a dated entry on one calendar. Dates are 'YYYY-MM-DD',
--                    times 'HH:MM' in the site's zone ('' = all day).
--                      recur        none | weekly | monthly | yearly
--                      recur_until  'YYYY-MM-DD' or '' (no end)
-- maps               a map shown on the site.
--                      style        '' (the site's default) | streets |
--                                   light | dark | voyager | satellite
--                      zoom         0 = fit every place
--                      source       places (its own) | listings | properties
--                                   | venues — the last three read the apps
--                      source_filter  a category / type / city slug, or ''
-- map_places         a pin on a map: decimal degrees as text.
--
-- And `event_venues` gains latitude/longitude so a venue can be drawn.
--
-- What moves, and where:
--   lms_reviews             → reviews (subject course; author from members)
--   podcast_reviews         → reviews (subject show)
--   portfolio_testimonials  → reviews (subject project when it names one,
--                             else site; the quote is the body)
--   ims_calendar            → "Academic calendar" (app ims), made only when
--                             there is something to move
--   lms_reviews / lms_moderate_reviews settings → reviews_courses /
--                             reviews_moderate
-- Each row keeps its id and dates. The old tables are dropped.

CREATE TABLE IF NOT EXISTS reviews (
  id          TEXT PRIMARY KEY,
  subject     TEXT NOT NULL DEFAULT 'site',
  subject_id  TEXT NOT NULL DEFAULT '',
  member_id   TEXT NOT NULL DEFAULT '',
  author      TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  role        TEXT NOT NULL DEFAULT '',
  company     TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  rating      INTEGER NOT NULL DEFAULT 5,
  title       TEXT NOT NULL DEFAULT '',
  body        TEXT NOT NULL DEFAULT '',
  source      TEXT NOT NULL DEFAULT 'site',
  status      TEXT NOT NULL DEFAULT 'published',
  featured    INTEGER NOT NULL DEFAULT 0,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  reply       TEXT NOT NULL DEFAULT '',
  replied_at  TEXT NOT NULL DEFAULT '',
  ip_hash     TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS reviews_subject_idx ON reviews (subject, subject_id, status);
CREATE INDEX IF NOT EXISTS reviews_status_idx ON reviews (status, created_at);

CREATE TABLE IF NOT EXISTS calendars (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  slug          TEXT NOT NULL UNIQUE,
  description   TEXT NOT NULL DEFAULT '',
  tint          TEXT NOT NULL DEFAULT 'blue',
  public        INTEGER NOT NULL DEFAULT 1,
  default_view  TEXT NOT NULL DEFAULT 'month',
  week_start    INTEGER NOT NULL DEFAULT 1,
  events        INTEGER NOT NULL DEFAULT 0,
  app           TEXT NOT NULL DEFAULT '',
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS calendar_entries (
  id           TEXT PRIMARY KEY,
  calendar_id  TEXT NOT NULL,
  title        TEXT NOT NULL,
  kind         TEXT NOT NULL DEFAULT 'event',
  starts_on    TEXT NOT NULL,
  ends_on      TEXT NOT NULL DEFAULT '',
  start_time   TEXT NOT NULL DEFAULT '',
  end_time     TEXT NOT NULL DEFAULT '',
  location     TEXT NOT NULL DEFAULT '',
  url          TEXT NOT NULL DEFAULT '',
  summary      TEXT NOT NULL DEFAULT '',
  recur        TEXT NOT NULL DEFAULT 'none',
  recur_until  TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS calendar_entries_cal_idx ON calendar_entries (calendar_id, starts_on);

CREATE TABLE IF NOT EXISTS maps (
  id             TEXT PRIMARY KEY,
  name           TEXT NOT NULL,
  slug           TEXT NOT NULL UNIQUE,
  status         TEXT NOT NULL DEFAULT 'active',
  style          TEXT NOT NULL DEFAULT '',
  height         INTEGER NOT NULL DEFAULT 420,
  zoom           INTEGER NOT NULL DEFAULT 0,
  center_lat     TEXT NOT NULL DEFAULT '',
  center_lng     TEXT NOT NULL DEFAULT '',
  source         TEXT NOT NULL DEFAULT 'places',
  source_filter  TEXT NOT NULL DEFAULT '',
  show_list      INTEGER NOT NULL DEFAULT 1,
  search         INTEGER NOT NULL DEFAULT 0,
  scroll_zoom    INTEGER NOT NULL DEFAULT 0,
  pin_tint       TEXT NOT NULL DEFAULT '',
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS map_places (
  id           TEXT PRIMARY KEY,
  map_id       TEXT NOT NULL,
  title        TEXT NOT NULL,
  latitude     TEXT NOT NULL DEFAULT '',
  longitude    TEXT NOT NULL DEFAULT '',
  address      TEXT NOT NULL DEFAULT '',
  description  TEXT NOT NULL DEFAULT '',
  url          TEXT NOT NULL DEFAULT '',
  phone        TEXT NOT NULL DEFAULT '',
  image        TEXT NOT NULL DEFAULT '',
  tint         TEXT NOT NULL DEFAULT '',
  category     TEXT NOT NULL DEFAULT '',
  sort_order   INTEGER NOT NULL DEFAULT 0,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS map_places_map_idx ON map_places (map_id, sort_order);

ALTER TABLE event_venues ADD COLUMN latitude TEXT NOT NULL DEFAULT '';
ALTER TABLE event_venues ADD COLUMN longitude TEXT NOT NULL DEFAULT '';

-- ---------------------------------------------------------------------------
-- reviews from the apps
-- ---------------------------------------------------------------------------

INSERT INTO reviews (id, subject, subject_id, member_id, author, email, rating, title, body, source, status, created_at, updated_at)
SELECT r.id, 'course', r.course_id, r.member_id, COALESCE(NULLIF(m.name, ''), 'A student'), COALESCE(m.email, ''),
       r.rating, r.title, COALESCE(r.body, ''), 'site',
       CASE WHEN r.status IN ('pending', 'published', 'hidden') THEN r.status ELSE 'hidden' END,
       r.created_at, r.updated_at
FROM lms_reviews r
LEFT JOIN members m ON m.id = r.member_id
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = r.id);

INSERT INTO reviews (id, subject, subject_id, author, rating, title, body, source, status, featured, created_at, updated_at)
SELECT p.id, 'show', p.show_id, p.author, p.rating, p.title, COALESCE(p.body, ''),
       CASE WHEN p.source IN ('apple', 'spotify', 'email', 'social') THEN p.source ELSE 'other' END,
       'published', p.featured, p.created_at, p.created_at
FROM podcast_reviews p
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = p.id);

INSERT INTO reviews (id, subject, subject_id, author, role, company, photo, rating, body, source, status, featured, sort_order, created_at, updated_at)
SELECT t.id,
       CASE WHEN COALESCE(t.project_id, '') <> '' THEN 'project' ELSE 'site' END,
       COALESCE(t.project_id, ''), t.author, t.role, t.company, t.photo, t.rating, COALESCE(t.quote, ''),
       'direct', 'published', t.featured, t.sort_order, t.created_at, t.updated_at
FROM portfolio_testimonials t
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = t.id);

-- ---------------------------------------------------------------------------
-- the Institute's academic calendar
-- ---------------------------------------------------------------------------

INSERT INTO calendars (id, name, slug, description, tint, public, default_view, week_start, events, app, sort_order, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'Academic calendar',
       CASE WHEN EXISTS (SELECT 1 FROM calendars c WHERE c.slug = 'academic-calendar') THEN 'academic-calendar-' || lower(hex(randomblob(2))) ELSE 'academic-calendar' END,
       'Term dates, exams, holidays and admissions.', 'purple', 1, 'list', 1, 0, 'ims', 0,
       strftime('%Y-%m-%d %H:%M:%S', 'now'), strftime('%Y-%m-%d %H:%M:%S', 'now')
WHERE EXISTS (SELECT 1 FROM ims_calendar)
  AND NOT EXISTS (SELECT 1 FROM calendars c WHERE c.app = 'ims');

INSERT INTO calendar_entries (id, calendar_id, title, kind, starts_on, ends_on, summary, created_at, updated_at)
SELECT e.id, c.id, e.title,
       CASE WHEN e.kind IN ('term', 'exam', 'holiday', 'event', 'admission') THEN e.kind ELSE 'event' END,
       e.starts_on, CASE WHEN e.ends_on = e.starts_on THEN '' ELSE e.ends_on END, e.summary, e.created_at, e.updated_at
FROM ims_calendar e
JOIN calendars c ON c.app = 'ims'
WHERE NOT EXISTS (SELECT 1 FROM calendar_entries x WHERE x.id = e.id);

-- ---------------------------------------------------------------------------
-- settings
-- ---------------------------------------------------------------------------

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'reviews','reviews_collect','anyone','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'reviews','reviews_moderate','visitors','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'reviews','reviews_courses','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maps','maps_style','voyager','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maps','maps_pin','red','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maps','maps_scroll_zoom','false','boolean',datetime('now'),datetime('now'));

UPDATE settings SET value = COALESCE((SELECT s.value FROM settings s WHERE s.`key` = 'lms_reviews'), 'true') WHERE `key` = 'reviews_courses';
UPDATE settings SET value = 'all' WHERE `key` = 'reviews_moderate'
  AND EXISTS (SELECT 1 FROM settings s WHERE s.`key` = 'lms_moderate_reviews' AND s.value = 'true');
DELETE FROM settings WHERE `key` IN ('lms_reviews', 'lms_moderate_reviews');

DROP INDEX IF EXISTS lms_reviews_course_idx;
DROP TABLE IF EXISTS lms_reviews;
DROP TABLE IF EXISTS podcast_reviews;
DROP TABLE IF EXISTS portfolio_testimonials;
DROP INDEX IF EXISTS ims_calendar_starts_idx;
DROP TABLE IF EXISTS ims_calendar;
