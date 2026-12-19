-- lms: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE lms_courses (
  id                  TEXT PRIMARY KEY,
  slug                TEXT NOT NULL UNIQUE,
  title               TEXT NOT NULL,
  subtitle            TEXT NOT NULL DEFAULT '',
  description         TEXT NOT NULL DEFAULT '',
  description_lexical TEXT NOT NULL DEFAULT '',
  description_html    TEXT NOT NULL DEFAULT '',
  image               TEXT NOT NULL DEFAULT '',
  intro_video         TEXT NOT NULL DEFAULT '',
  category_id         TEXT,
  instructor_id       TEXT,
  level               TEXT NOT NULL DEFAULT 'all',
  language            TEXT NOT NULL DEFAULT '',
  duration_minutes    INTEGER NOT NULL DEFAULT 0,
  status              TEXT NOT NULL DEFAULT 'draft',
  access              TEXT NOT NULL DEFAULT 'free',
  price_cents         INTEGER NOT NULL DEFAULT 0,
  compare_cents       INTEGER NOT NULL DEFAULT 0,
  product_id          TEXT,
  tier_ids            TEXT NOT NULL DEFAULT '',
  outcomes            TEXT NOT NULL DEFAULT '',
  requirements        TEXT NOT NULL DEFAULT '',
  audience            TEXT NOT NULL DEFAULT '',
  keywords            TEXT NOT NULL DEFAULT '',
  featured            INTEGER NOT NULL DEFAULT 0,
  sequential          INTEGER NOT NULL DEFAULT 0,
  certificate         INTEGER NOT NULL DEFAULT 1,
  capacity            INTEGER NOT NULL DEFAULT 0,
  access_days         INTEGER NOT NULL DEFAULT 0,
  opens_at            TEXT,
  closes_at           TEXT,
  seo_title           TEXT NOT NULL DEFAULT '',
  seo_description     TEXT NOT NULL DEFAULT '',
  views               INTEGER NOT NULL DEFAULT 0,
  sort_order          INTEGER NOT NULL DEFAULT 0,
  published_at        TEXT,
  created_at          TEXT NOT NULL,
  updated_at          TEXT NOT NULL
);
CREATE INDEX lms_courses_status_idx ON lms_courses (status, published_at);
CREATE INDEX lms_courses_category_idx ON lms_courses (category_id);
CREATE INDEX lms_courses_product_idx ON lms_courses (product_id);

CREATE TABLE lms_sections (
  id          TEXT PRIMARY KEY,
  course_id   TEXT NOT NULL,
  title       TEXT NOT NULL,
  summary     TEXT NOT NULL DEFAULT '',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX lms_sections_course_idx ON lms_sections (course_id, sort_order);

CREATE TABLE lms_lessons (
  id               TEXT PRIMARY KEY,
  course_id        TEXT NOT NULL,
  section_id       TEXT,
  slug             TEXT NOT NULL,
  title            TEXT NOT NULL,
  kind             TEXT NOT NULL DEFAULT 'lesson',
  status           TEXT NOT NULL DEFAULT 'published',
  summary          TEXT NOT NULL DEFAULT '',
  content_lexical  TEXT NOT NULL DEFAULT '',
  content_html     TEXT NOT NULL DEFAULT '',
  video_url        TEXT NOT NULL DEFAULT '',
  duration_minutes INTEGER NOT NULL DEFAULT 0,
  preview          INTEGER NOT NULL DEFAULT 0,
  drip_days        INTEGER NOT NULL DEFAULT 0,
  attachments      TEXT NOT NULL DEFAULT '',
  pass_mark        INTEGER NOT NULL DEFAULT 70,
  attempts         INTEGER NOT NULL DEFAULT 0,
  time_limit       INTEGER NOT NULL DEFAULT 0,
  shuffle          INTEGER NOT NULL DEFAULT 0,
  reveal           INTEGER NOT NULL DEFAULT 1,
  points           INTEGER NOT NULL DEFAULT 100,
  sort_order       INTEGER NOT NULL DEFAULT 0,
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL,
  UNIQUE (course_id, slug)
);
CREATE INDEX lms_lessons_section_idx ON lms_lessons (section_id, sort_order);

CREATE TABLE lms_questions (
  id          TEXT PRIMARY KEY,
  lesson_id   TEXT NOT NULL,
  kind        TEXT NOT NULL DEFAULT 'single',
  prompt      TEXT NOT NULL,
  options     TEXT NOT NULL DEFAULT '',
  answer      TEXT NOT NULL DEFAULT '',
  explanation TEXT NOT NULL DEFAULT '',
  points      INTEGER NOT NULL DEFAULT 1,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX lms_questions_lesson_idx ON lms_questions (lesson_id, sort_order);

CREATE TABLE lms_enrollments (
  id               TEXT PRIMARY KEY,
  course_id        TEXT NOT NULL,
  member_id        TEXT NOT NULL,
  status           TEXT NOT NULL DEFAULT 'active',
  source           TEXT NOT NULL DEFAULT 'free',
  order_id         TEXT,
  progress         INTEGER NOT NULL DEFAULT 0,
  last_lesson_id   TEXT,
  certificate_code TEXT,
  enrolled_at      TEXT NOT NULL,
  completed_at     TEXT,
  expires_at       TEXT,
  last_active_at   TEXT,
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL,
  UNIQUE (course_id, member_id)
);
CREATE INDEX lms_enrollments_member_idx ON lms_enrollments (member_id);
CREATE INDEX lms_enrollments_cert_idx ON lms_enrollments (certificate_code);

CREATE TABLE lms_progress (
  id            TEXT PRIMARY KEY,
  enrollment_id TEXT NOT NULL,
  lesson_id     TEXT NOT NULL,
  completed_at  TEXT NOT NULL,
  UNIQUE (enrollment_id, lesson_id)
);

CREATE TABLE lms_attempts (
  id            TEXT PRIMARY KEY,
  enrollment_id TEXT NOT NULL,
  lesson_id     TEXT NOT NULL,
  score         INTEGER NOT NULL DEFAULT 0,
  points        INTEGER NOT NULL DEFAULT 0,
  max_points    INTEGER NOT NULL DEFAULT 0,
  passed        INTEGER NOT NULL DEFAULT 0,
  answers       TEXT NOT NULL DEFAULT '',
  started_at    TEXT,
  submitted_at  TEXT NOT NULL
);
CREATE INDEX lms_attempts_idx ON lms_attempts (enrollment_id, lesson_id);

CREATE TABLE lms_submissions (
  id            TEXT PRIMARY KEY,
  enrollment_id TEXT NOT NULL,
  lesson_id     TEXT NOT NULL,
  body          TEXT NOT NULL DEFAULT '',
  link          TEXT NOT NULL DEFAULT '',
  status        TEXT NOT NULL DEFAULT 'submitted',
  grade         INTEGER NOT NULL DEFAULT 0,
  feedback      TEXT NOT NULL DEFAULT '',
  submitted_at  TEXT NOT NULL,
  reviewed_at   TEXT,
  reviewed_by   TEXT,
  UNIQUE (enrollment_id, lesson_id)
);
CREATE INDEX lms_submissions_status_idx ON lms_submissions (status, submitted_at);
