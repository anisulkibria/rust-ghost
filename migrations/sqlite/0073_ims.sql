-- ============================================================================
-- 0073_ims.sql — Apps → Institute Management System
-- ============================================================================
--
-- One institute — a school, a college or a university — run from the admin
-- and shown on the site. The rules for every column are `vuuut_core::ims`.
--
-- `ims_sessions` — academic years ("2026–27"). One is `current`.
--
-- `ims_departments` — faculties and departments (a school uses them for its
--   subject departments). `parent_id` nests a department under a faculty.
--   kind        faculty | department | office
--
-- `ims_programs` — what a student is admitted to: a class or grade at a
--   school ("Grade 6"), a programme at a college or university ("BSc
--   Computer Science"). `admissions_open` puts it on the admissions form;
--   `public` on the site.
--
-- `ims_sections` — a program's group for one session: "Grade 6 · A",
--   "BSc CS · 2026 batch". `teacher_id` is the class teacher or adviser.
--
-- `ims_subjects` — subjects (school) or courses (college, university).
--   `lms_course_id` links one to a course in Apps → LMS, which is how its
--   online lessons reach the student portal.
--
-- `ims_staff` — teachers, faculty and office staff. `public` puts a person
--   in the site's faculty directory.
--
-- `ims_students` — enrolled students. Personal data: staff only, never
--   public. A student reaches their own record through the portal by signing
--   in as a member with the student's or guardian's email. `member_id` is
--   set when staff give portal access from the admin.
--   status      active | graduated | left | suspended
--
-- `ims_applications` — admission applications sent from the site.
--   status      new | reviewing | accepted | rejected | enrolled
--   ref         the applicant's application number (APP-2026-0001)
--
-- `ims_timetable` — one weekly period: day 1 (Monday) … 7, HH:MM times.
--
-- `ims_attendance` — one student on one day (YYYY-MM-DD).
--   status      present | absent | late | excused
--
-- `ims_exams`, `ims_marks` — an exam (a term test, a midterm, a final) and
--   the score each student got in each subject. `published` shows results
--   in the portal and the public result lookup.
--
-- `ims_grades` — the grade scale: a letter from a minimum percentage, with
--   a grade point.
--
-- `ims_fee_plans`, `ims_invoices`, `ims_payments` — fees. A plan can be
--   linked to a store product (`product_id`, Apps → E-commerce): a paid
--   order for that product from a student's or guardian's email settles
--   that student's oldest open invoice of the plan.
--   invoice status   unpaid | partial | paid | void
--
-- `ims_notices` — the notice board. audience: public | students | staff.
--
-- `ims_calendar` — the academic calendar: terms, holidays, exams, events.
--
-- Ships switched off: no public pages until somebody turns them on.

CREATE TABLE IF NOT EXISTS ims_sessions (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  starts_on   TEXT NOT NULL DEFAULT '',
  ends_on     TEXT NOT NULL DEFAULT '',
  is_current  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_departments (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  kind        TEXT NOT NULL DEFAULT 'department',
  parent_id   TEXT,
  head_id     TEXT,
  summary     TEXT NOT NULL DEFAULT '',
  description TEXT,
  image       TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_programs (
  id              TEXT PRIMARY KEY,
  name            TEXT NOT NULL,
  slug            TEXT NOT NULL UNIQUE,
  code            TEXT NOT NULL DEFAULT '',
  department_id   TEXT,
  level           TEXT NOT NULL DEFAULT '',
  duration        TEXT NOT NULL DEFAULT '',
  credits         INTEGER NOT NULL DEFAULT 0,
  seats           INTEGER NOT NULL DEFAULT 0,
  fee_label       TEXT NOT NULL DEFAULT '',
  summary         TEXT NOT NULL DEFAULT '',
  description     TEXT,
  eligibility     TEXT,
  image           TEXT NOT NULL DEFAULT '',
  admissions_open INTEGER NOT NULL DEFAULT 1,
  public          INTEGER NOT NULL DEFAULT 1,
  sort_order      INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_programs_department_idx ON ims_programs (department_id);

CREATE TABLE IF NOT EXISTS ims_sections (
  id          TEXT PRIMARY KEY,
  program_id  TEXT NOT NULL,
  session_id  TEXT,
  name        TEXT NOT NULL,
  room        TEXT NOT NULL DEFAULT '',
  teacher_id  TEXT,
  capacity    INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_sections_program_idx ON ims_sections (program_id, session_id);

CREATE TABLE IF NOT EXISTS ims_subjects (
  id            TEXT PRIMARY KEY,
  code          TEXT NOT NULL DEFAULT '',
  name          TEXT NOT NULL,
  program_id    TEXT,
  credits       INTEGER NOT NULL DEFAULT 0,
  kind          TEXT NOT NULL DEFAULT 'core',
  teacher_id    TEXT,
  lms_course_id TEXT,
  summary       TEXT NOT NULL DEFAULT '',
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_subjects_program_idx ON ims_subjects (program_id);

CREATE TABLE IF NOT EXISTS ims_staff (
  id             TEXT PRIMARY KEY,
  name           TEXT NOT NULL,
  slug           TEXT NOT NULL UNIQUE,
  designation    TEXT NOT NULL DEFAULT '',
  department_id  TEXT,
  kind           TEXT NOT NULL DEFAULT 'teaching',
  email          TEXT NOT NULL DEFAULT '',
  phone          TEXT NOT NULL DEFAULT '',
  photo          TEXT NOT NULL DEFAULT '',
  bio            TEXT,
  qualifications TEXT NOT NULL DEFAULT '',
  specialisation TEXT NOT NULL DEFAULT '',
  joined_on      TEXT NOT NULL DEFAULT '',
  status         TEXT NOT NULL DEFAULT 'active',
  public         INTEGER NOT NULL DEFAULT 1,
  sort_order     INTEGER NOT NULL DEFAULT 0,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_staff_department_idx ON ims_staff (department_id);

CREATE TABLE IF NOT EXISTS ims_students (
  id                TEXT PRIMARY KEY,
  admission_no      TEXT NOT NULL UNIQUE,
  roll_no           TEXT NOT NULL DEFAULT '',
  name              TEXT NOT NULL,
  email             TEXT NOT NULL DEFAULT '',
  phone             TEXT NOT NULL DEFAULT '',
  dob               TEXT NOT NULL DEFAULT '',
  gender            TEXT NOT NULL DEFAULT '',
  blood_group       TEXT NOT NULL DEFAULT '',
  photo             TEXT NOT NULL DEFAULT '',
  address           TEXT NOT NULL DEFAULT '',
  guardian_name     TEXT NOT NULL DEFAULT '',
  guardian_relation TEXT NOT NULL DEFAULT '',
  guardian_phone    TEXT NOT NULL DEFAULT '',
  guardian_email    TEXT NOT NULL DEFAULT '',
  program_id        TEXT,
  section_id        TEXT,
  session_id        TEXT,
  status            TEXT NOT NULL DEFAULT 'active',
  admitted_on       TEXT NOT NULL DEFAULT '',
  member_id         TEXT,
  notes             TEXT,
  created_at        TEXT NOT NULL,
  updated_at        TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_students_section_idx ON ims_students (section_id, status);
CREATE INDEX IF NOT EXISTS ims_students_program_idx ON ims_students (program_id, status);
CREATE INDEX IF NOT EXISTS ims_students_email_idx ON ims_students (email);
CREATE INDEX IF NOT EXISTS ims_students_guardian_idx ON ims_students (guardian_email);

CREATE TABLE IF NOT EXISTS ims_applications (
  id              TEXT PRIMARY KEY,
  ref             TEXT NOT NULL UNIQUE,
  program_id      TEXT,
  session_id      TEXT,
  name            TEXT NOT NULL,
  email           TEXT NOT NULL,
  phone           TEXT NOT NULL DEFAULT '',
  dob             TEXT NOT NULL DEFAULT '',
  gender          TEXT NOT NULL DEFAULT '',
  address         TEXT NOT NULL DEFAULT '',
  guardian_name   TEXT NOT NULL DEFAULT '',
  guardian_phone  TEXT NOT NULL DEFAULT '',
  guardian_email  TEXT NOT NULL DEFAULT '',
  previous_school TEXT NOT NULL DEFAULT '',
  previous_result TEXT NOT NULL DEFAULT '',
  message         TEXT,
  status          TEXT NOT NULL DEFAULT 'new',
  student_id      TEXT,
  note            TEXT,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_applications_status_idx ON ims_applications (status, created_at);
CREATE INDEX IF NOT EXISTS ims_applications_email_idx ON ims_applications (email);

CREATE TABLE IF NOT EXISTS ims_timetable (
  id          TEXT PRIMARY KEY,
  section_id  TEXT NOT NULL,
  day         INTEGER NOT NULL,
  starts      TEXT NOT NULL,
  ends        TEXT NOT NULL,
  subject_id  TEXT,
  teacher_id  TEXT,
  room        TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_timetable_section_idx ON ims_timetable (section_id, day);

CREATE TABLE IF NOT EXISTS ims_attendance (
  id          TEXT PRIMARY KEY,
  section_id  TEXT,
  student_id  TEXT NOT NULL,
  day         TEXT NOT NULL,
  status      TEXT NOT NULL DEFAULT 'present',
  note        TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL,
  UNIQUE (student_id, day)
);
CREATE INDEX IF NOT EXISTS ims_attendance_section_idx ON ims_attendance (section_id, day);

CREATE TABLE IF NOT EXISTS ims_exams (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  session_id  TEXT,
  program_id  TEXT,
  term        TEXT NOT NULL DEFAULT '',
  starts_on   TEXT NOT NULL DEFAULT '',
  ends_on     TEXT NOT NULL DEFAULT '',
  max_marks   INTEGER NOT NULL DEFAULT 100,
  weight      INTEGER NOT NULL DEFAULT 100,
  published   INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_marks (
  id          TEXT PRIMARY KEY,
  exam_id     TEXT NOT NULL,
  student_id  TEXT NOT NULL,
  subject_id  TEXT NOT NULL,
  score       REAL NOT NULL DEFAULT 0,
  absent      INTEGER NOT NULL DEFAULT 0,
  remark      TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL,
  UNIQUE (exam_id, student_id, subject_id)
);
CREATE INDEX IF NOT EXISTS ims_marks_student_idx ON ims_marks (student_id);

CREATE TABLE IF NOT EXISTS ims_grades (
  id          TEXT PRIMARY KEY,
  letter      TEXT NOT NULL,
  min_percent INTEGER NOT NULL DEFAULT 0,
  point       REAL NOT NULL DEFAULT 0,
  remark      TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_fee_plans (
  id           TEXT PRIMARY KEY,
  name         TEXT NOT NULL,
  program_id   TEXT,
  amount_cents INTEGER NOT NULL DEFAULT 0,
  frequency    TEXT NOT NULL DEFAULT 'term',
  product_id   TEXT,
  summary      TEXT NOT NULL DEFAULT '',
  active       INTEGER NOT NULL DEFAULT 1,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_invoices (
  id           TEXT PRIMARY KEY,
  number       TEXT NOT NULL UNIQUE,
  student_id   TEXT NOT NULL,
  plan_id      TEXT,
  title        TEXT NOT NULL,
  amount_cents INTEGER NOT NULL DEFAULT 0,
  paid_cents   INTEGER NOT NULL DEFAULT 0,
  issued_on    TEXT NOT NULL DEFAULT '',
  due_on       TEXT NOT NULL DEFAULT '',
  status       TEXT NOT NULL DEFAULT 'unpaid',
  note         TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_invoices_student_idx ON ims_invoices (student_id, status);
CREATE INDEX IF NOT EXISTS ims_invoices_status_idx ON ims_invoices (status, due_on);

CREATE TABLE IF NOT EXISTS ims_payments (
  id           TEXT PRIMARY KEY,
  invoice_id   TEXT NOT NULL,
  student_id   TEXT NOT NULL,
  amount_cents INTEGER NOT NULL DEFAULT 0,
  method       TEXT NOT NULL DEFAULT 'cash',
  reference    TEXT NOT NULL DEFAULT '',
  paid_on      TEXT NOT NULL DEFAULT '',
  order_id     TEXT,
  note         TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_payments_invoice_idx ON ims_payments (invoice_id);
CREATE INDEX IF NOT EXISTS ims_payments_paid_idx ON ims_payments (paid_on);

CREATE TABLE IF NOT EXISTS ims_notices (
  id           TEXT PRIMARY KEY,
  title        TEXT NOT NULL,
  slug         TEXT NOT NULL UNIQUE,
  category     TEXT NOT NULL DEFAULT 'general',
  summary      TEXT NOT NULL DEFAULT '',
  body         TEXT,
  audience     TEXT NOT NULL DEFAULT 'public',
  pinned       INTEGER NOT NULL DEFAULT 0,
  attachment   TEXT NOT NULL DEFAULT '',
  status       TEXT NOT NULL DEFAULT 'published',
  published_at TEXT,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_notices_published_idx ON ims_notices (status, published_at);

CREATE TABLE IF NOT EXISTS ims_calendar (
  id          TEXT PRIMARY KEY,
  title       TEXT NOT NULL,
  kind        TEXT NOT NULL DEFAULT 'event',
  starts_on   TEXT NOT NULL,
  ends_on     TEXT NOT NULL DEFAULT '',
  summary     TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_calendar_starts_idx ON ims_calendar (starts_on);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'ims','ims_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_type','school','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_name','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_tagline','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_about','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_logo','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_cover','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_established','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_accreditation','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_address','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_phone','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_head_name','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_head_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_head_photo','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_head_message','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_base_path','institute','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_admissions','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_results','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_portal','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_show_staff','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_pass_percent','40','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_applicant_email','true','boolean',datetime('now'),datetime('now'));
