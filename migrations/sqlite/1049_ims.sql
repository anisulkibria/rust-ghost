-- ims: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE ims_sessions (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  starts_on   TEXT NOT NULL DEFAULT '',
  ends_on     TEXT NOT NULL DEFAULT '',
  is_current  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE ims_departments (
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

CREATE TABLE ims_programs (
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
CREATE INDEX ims_programs_department_idx ON ims_programs (department_id);

CREATE TABLE ims_sections (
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
CREATE INDEX ims_sections_program_idx ON ims_sections (program_id, session_id);

CREATE TABLE ims_subjects (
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
CREATE INDEX ims_subjects_program_idx ON ims_subjects (program_id);

CREATE TABLE ims_students (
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
CREATE INDEX ims_students_section_idx ON ims_students (section_id, status);
CREATE INDEX ims_students_program_idx ON ims_students (program_id, status);
CREATE INDEX ims_students_email_idx ON ims_students (email);
CREATE INDEX ims_students_guardian_idx ON ims_students (guardian_email);

CREATE TABLE ims_applications (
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
CREATE INDEX ims_applications_status_idx ON ims_applications (status, created_at);
CREATE INDEX ims_applications_email_idx ON ims_applications (email);

CREATE TABLE ims_timetable (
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
CREATE INDEX ims_timetable_section_idx ON ims_timetable (section_id, day);

CREATE TABLE ims_attendance (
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
CREATE INDEX ims_attendance_section_idx ON ims_attendance (section_id, day);

CREATE TABLE ims_exams (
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

CREATE TABLE ims_marks (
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
CREATE INDEX ims_marks_student_idx ON ims_marks (student_id);

CREATE TABLE ims_fee_plans (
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

CREATE TABLE ims_invoices (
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
CREATE INDEX ims_invoices_student_idx ON ims_invoices (student_id, status);
CREATE INDEX ims_invoices_status_idx ON ims_invoices (status, due_on);

CREATE TABLE ims_payments (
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
CREATE INDEX ims_payments_invoice_idx ON ims_payments (invoice_id);
CREATE INDEX ims_payments_paid_idx ON ims_payments (paid_on);
