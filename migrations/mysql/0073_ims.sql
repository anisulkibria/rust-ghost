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
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  starts_on   VARCHAR(12) NOT NULL DEFAULT '',
  ends_on     VARCHAR(12) NOT NULL DEFAULT '',
  is_current  SMALLINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_departments (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(191) NOT NULL UNIQUE,
  kind        VARCHAR(20) NOT NULL DEFAULT 'department',
  parent_id   VARCHAR(24) NULL,
  head_id     VARCHAR(24) NULL,
  summary     VARCHAR(400) NOT NULL DEFAULT '',
  description MEDIUMTEXT NULL,
  image       VARCHAR(500) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  phone       VARCHAR(40) NOT NULL DEFAULT '',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_programs (
  id              VARCHAR(24) PRIMARY KEY,
  name            VARCHAR(191) NOT NULL,
  slug            VARCHAR(191) NOT NULL UNIQUE,
  code            VARCHAR(40) NOT NULL DEFAULT '',
  department_id   VARCHAR(24) NULL,
  level           VARCHAR(80) NOT NULL DEFAULT '',
  duration        VARCHAR(60) NOT NULL DEFAULT '',
  credits         INT NOT NULL DEFAULT 0,
  seats           INT NOT NULL DEFAULT 0,
  fee_label       VARCHAR(120) NOT NULL DEFAULT '',
  summary         VARCHAR(400) NOT NULL DEFAULT '',
  description     MEDIUMTEXT NULL,
  eligibility     MEDIUMTEXT NULL,
  image           VARCHAR(500) NOT NULL DEFAULT '',
  admissions_open SMALLINT NOT NULL DEFAULT 1,
  public          SMALLINT NOT NULL DEFAULT 1,
  sort_order      INT NOT NULL DEFAULT 0,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL,
  INDEX ims_programs_department_idx (department_id)
);

CREATE TABLE IF NOT EXISTS ims_sections (
  id          VARCHAR(24) PRIMARY KEY,
  program_id  VARCHAR(24) NOT NULL,
  session_id  VARCHAR(24) NULL,
  name        VARCHAR(191) NOT NULL,
  room        VARCHAR(60) NOT NULL DEFAULT '',
  teacher_id  VARCHAR(24) NULL,
  capacity    INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX ims_sections_program_idx (program_id, session_id)
);

CREATE TABLE IF NOT EXISTS ims_subjects (
  id            VARCHAR(24) PRIMARY KEY,
  code          VARCHAR(40) NOT NULL DEFAULT '',
  name          VARCHAR(191) NOT NULL,
  program_id    VARCHAR(24) NULL,
  credits       INT NOT NULL DEFAULT 0,
  kind          VARCHAR(20) NOT NULL DEFAULT 'core',
  teacher_id    VARCHAR(24) NULL,
  lms_course_id VARCHAR(24) NULL,
  summary       VARCHAR(400) NOT NULL DEFAULT '',
  sort_order    INT NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX ims_subjects_program_idx (program_id)
);

CREATE TABLE IF NOT EXISTS ims_staff (
  id             VARCHAR(24) PRIMARY KEY,
  name           VARCHAR(191) NOT NULL,
  slug           VARCHAR(191) NOT NULL UNIQUE,
  designation    VARCHAR(120) NOT NULL DEFAULT '',
  department_id  VARCHAR(24) NULL,
  kind           VARCHAR(20) NOT NULL DEFAULT 'teaching',
  email          VARCHAR(191) NOT NULL DEFAULT '',
  phone          VARCHAR(40) NOT NULL DEFAULT '',
  photo          VARCHAR(500) NOT NULL DEFAULT '',
  bio            MEDIUMTEXT NULL,
  qualifications VARCHAR(300) NOT NULL DEFAULT '',
  specialisation VARCHAR(200) NOT NULL DEFAULT '',
  joined_on      VARCHAR(12) NOT NULL DEFAULT '',
  status         VARCHAR(20) NOT NULL DEFAULT 'active',
  public         SMALLINT NOT NULL DEFAULT 1,
  sort_order     INT NOT NULL DEFAULT 0,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL,
  INDEX ims_staff_department_idx (department_id)
);

CREATE TABLE IF NOT EXISTS ims_students (
  id                VARCHAR(24) PRIMARY KEY,
  admission_no      VARCHAR(64) NOT NULL UNIQUE,
  roll_no           VARCHAR(40) NOT NULL DEFAULT '',
  name              VARCHAR(191) NOT NULL,
  email             VARCHAR(191) NOT NULL DEFAULT '',
  phone             VARCHAR(40) NOT NULL DEFAULT '',
  dob               VARCHAR(12) NOT NULL DEFAULT '',
  gender            VARCHAR(20) NOT NULL DEFAULT '',
  blood_group       VARCHAR(8) NOT NULL DEFAULT '',
  photo             VARCHAR(500) NOT NULL DEFAULT '',
  address           VARCHAR(400) NOT NULL DEFAULT '',
  guardian_name     VARCHAR(120) NOT NULL DEFAULT '',
  guardian_relation VARCHAR(40) NOT NULL DEFAULT '',
  guardian_phone    VARCHAR(40) NOT NULL DEFAULT '',
  guardian_email    VARCHAR(191) NOT NULL DEFAULT '',
  program_id        VARCHAR(24) NULL,
  section_id        VARCHAR(24) NULL,
  session_id        VARCHAR(24) NULL,
  status            VARCHAR(20) NOT NULL DEFAULT 'active',
  admitted_on       VARCHAR(12) NOT NULL DEFAULT '',
  member_id         VARCHAR(24) NULL,
  notes             MEDIUMTEXT NULL,
  created_at        VARCHAR(32) NOT NULL,
  updated_at        VARCHAR(32) NOT NULL,
  INDEX ims_students_section_idx (section_id, status),
  INDEX ims_students_program_idx (program_id, status),
  INDEX ims_students_email_idx (email),
  INDEX ims_students_guardian_idx (guardian_email)
);

CREATE TABLE IF NOT EXISTS ims_applications (
  id              VARCHAR(24) PRIMARY KEY,
  ref             VARCHAR(40) NOT NULL UNIQUE,
  program_id      VARCHAR(24) NULL,
  session_id      VARCHAR(24) NULL,
  name            VARCHAR(191) NOT NULL,
  email           VARCHAR(191) NOT NULL,
  phone           VARCHAR(40) NOT NULL DEFAULT '',
  dob             VARCHAR(12) NOT NULL DEFAULT '',
  gender          VARCHAR(20) NOT NULL DEFAULT '',
  address         VARCHAR(400) NOT NULL DEFAULT '',
  guardian_name   VARCHAR(120) NOT NULL DEFAULT '',
  guardian_phone  VARCHAR(40) NOT NULL DEFAULT '',
  guardian_email  VARCHAR(191) NOT NULL DEFAULT '',
  previous_school VARCHAR(200) NOT NULL DEFAULT '',
  previous_result VARCHAR(120) NOT NULL DEFAULT '',
  message         MEDIUMTEXT NULL,
  status          VARCHAR(20) NOT NULL DEFAULT 'new',
  student_id      VARCHAR(24) NULL,
  note            VARCHAR(400) NULL,
  created_at      VARCHAR(32) NOT NULL,
  updated_at      VARCHAR(32) NOT NULL,
  INDEX ims_applications_status_idx (status, created_at),
  INDEX ims_applications_email_idx (email)
);

CREATE TABLE IF NOT EXISTS ims_timetable (
  id          VARCHAR(24) PRIMARY KEY,
  section_id  VARCHAR(24) NOT NULL,
  day         INT NOT NULL,
  starts      VARCHAR(8) NOT NULL,
  ends        VARCHAR(8) NOT NULL,
  subject_id  VARCHAR(24) NULL,
  teacher_id  VARCHAR(24) NULL,
  room        VARCHAR(60) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  INDEX ims_timetable_section_idx (section_id, day)
);

CREATE TABLE IF NOT EXISTS ims_attendance (
  id          VARCHAR(24) PRIMARY KEY,
  section_id  VARCHAR(24) NULL,
  student_id  VARCHAR(24) NOT NULL,
  day         VARCHAR(12) NOT NULL,
  status      VARCHAR(20) NOT NULL DEFAULT 'present',
  note        VARCHAR(400) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  UNIQUE KEY ims_attendance_uq (student_id, day),
  INDEX ims_attendance_section_idx (section_id, day)
);

CREATE TABLE IF NOT EXISTS ims_exams (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  session_id  VARCHAR(24) NULL,
  program_id  VARCHAR(24) NULL,
  term        VARCHAR(80) NOT NULL DEFAULT '',
  starts_on   VARCHAR(12) NOT NULL DEFAULT '',
  ends_on     VARCHAR(12) NOT NULL DEFAULT '',
  max_marks   INT NOT NULL DEFAULT 100,
  weight      INT NOT NULL DEFAULT 100,
  published   SMALLINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_marks (
  id          VARCHAR(24) PRIMARY KEY,
  exam_id     VARCHAR(24) NOT NULL,
  student_id  VARCHAR(24) NOT NULL,
  subject_id  VARCHAR(24) NOT NULL,
  score       DOUBLE NOT NULL DEFAULT 0,
  absent      SMALLINT NOT NULL DEFAULT 0,
  remark      VARCHAR(200) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  UNIQUE KEY ims_marks_uq (exam_id, student_id, subject_id),
  INDEX ims_marks_student_idx (student_id)
);

CREATE TABLE IF NOT EXISTS ims_grades (
  id          VARCHAR(24) PRIMARY KEY,
  letter      VARCHAR(8) NOT NULL,
  min_percent INT NOT NULL DEFAULT 0,
  point       DOUBLE NOT NULL DEFAULT 0,
  remark      VARCHAR(200) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_fee_plans (
  id           VARCHAR(24) PRIMARY KEY,
  name         VARCHAR(191) NOT NULL,
  program_id   VARCHAR(24) NULL,
  amount_cents BIGINT NOT NULL DEFAULT 0,
  frequency    VARCHAR(20) NOT NULL DEFAULT 'term',
  product_id   VARCHAR(24) NULL,
  summary      VARCHAR(400) NOT NULL DEFAULT '',
  active       SMALLINT NOT NULL DEFAULT 1,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_invoices (
  id           VARCHAR(24) PRIMARY KEY,
  number       VARCHAR(40) NOT NULL UNIQUE,
  student_id   VARCHAR(24) NOT NULL,
  plan_id      VARCHAR(24) NULL,
  title        VARCHAR(191) NOT NULL,
  amount_cents BIGINT NOT NULL DEFAULT 0,
  paid_cents   BIGINT NOT NULL DEFAULT 0,
  issued_on    VARCHAR(12) NOT NULL DEFAULT '',
  due_on       VARCHAR(12) NOT NULL DEFAULT '',
  status       VARCHAR(20) NOT NULL DEFAULT 'unpaid',
  note         VARCHAR(400) NOT NULL DEFAULT '',
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL,
  INDEX ims_invoices_student_idx (student_id, status),
  INDEX ims_invoices_status_idx (status, due_on)
);

CREATE TABLE IF NOT EXISTS ims_payments (
  id           VARCHAR(24) PRIMARY KEY,
  invoice_id   VARCHAR(24) NOT NULL,
  student_id   VARCHAR(24) NOT NULL,
  amount_cents BIGINT NOT NULL DEFAULT 0,
  method       VARCHAR(20) NOT NULL DEFAULT 'cash',
  reference    VARCHAR(120) NOT NULL DEFAULT '',
  paid_on      VARCHAR(12) NOT NULL DEFAULT '',
  order_id     VARCHAR(24) NULL,
  note         VARCHAR(400) NOT NULL DEFAULT '',
  created_at   VARCHAR(32) NOT NULL,
  INDEX ims_payments_invoice_idx (invoice_id),
  INDEX ims_payments_paid_idx (paid_on)
);

CREATE TABLE IF NOT EXISTS ims_notices (
  id           VARCHAR(24) PRIMARY KEY,
  title        VARCHAR(191) NOT NULL,
  slug         VARCHAR(191) NOT NULL UNIQUE,
  category     VARCHAR(20) NOT NULL DEFAULT 'general',
  summary      VARCHAR(400) NOT NULL DEFAULT '',
  body         MEDIUMTEXT NULL,
  audience     VARCHAR(20) NOT NULL DEFAULT 'public',
  pinned       SMALLINT NOT NULL DEFAULT 0,
  attachment   VARCHAR(500) NOT NULL DEFAULT '',
  status       VARCHAR(20) NOT NULL DEFAULT 'published',
  published_at VARCHAR(32) NULL,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL,
  INDEX ims_notices_published_idx (status, published_at)
);

CREATE TABLE IF NOT EXISTS ims_calendar (
  id          VARCHAR(24) PRIMARY KEY,
  title       VARCHAR(191) NOT NULL,
  kind        VARCHAR(20) NOT NULL DEFAULT 'event',
  starts_on   VARCHAR(12) NOT NULL,
  ends_on     VARCHAR(12) NOT NULL DEFAULT '',
  summary     VARCHAR(400) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX ims_calendar_starts_idx (starts_on)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'ims','ims_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_type','school','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_name','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_tagline','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_about','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_logo','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_cover','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_established','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_accreditation','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_address','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_phone','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_head_name','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_head_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_head_photo','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_head_message','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_base_path','institute','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_admissions','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_results','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_portal','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_show_staff','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_pass_percent','40','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'ims','ims_applicant_email','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());
