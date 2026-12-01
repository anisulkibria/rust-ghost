-- ============================================================================
-- 0057_jobs.sql — Tools → Job Boards & Recruitment
-- ============================================================================
--
-- What WP Job Manager, Simple Job Board and JobSearch have in common: jobs
-- that companies post, the categories they are browsed by, the applications
-- candidates send, and the alerts people sign up for. The rules for every
-- column are `vuuut_core::jobs`.
--
-- `job_categories` — Engineering, Design, Sales… how the board is browsed.
--
-- `job_companies` — the employer a job is posted by.
--   status   active | hidden | pending (sent in with a public job post and
--            not yet approved; shown nowhere until it is)
--
-- `jobs` — one vacancy.
--   status           draft | pending | published | closed
--                    (pending = sent in from the site and waiting for review;
--                    closed = taken down by hand). Expiry is not a status: a
--                    job whose `expires_at` has passed is simply not listed,
--                    so nothing has to run at midnight to take it down.
--   job_types        comma-separated keys: full_time, part_time, contract…
--   workplace        onsite | remote | hybrid
--   salary_*_cents   hundredths of the site currency per `salary_period`
--                    (year | month | week | day | hour); 0 = not given
--   questions        screening questions, one per line
--   apply_method     form (on this site) | email | url
--   deadline         YYYY-MM-DD, applications close after this day
--   expires_at       YYYY-MM-DD, the listing leaves the board after this day
--   filled           the position has been filled (stays listed, marked)
--   submitter_*      who sent it in, for jobs posted from the site
--
-- `job_applications` — what candidates send.
--   status           new | reviewing | shortlisted | interview | offered |
--                    hired | rejected
--   answers          JSON [{"q","a"}] — the screening questions as asked
--   resume_path      relative to content/data/job-resumes/, never served
--                    publicly; staff download it through the admin
--   rating           0 (unrated) … 5
--   This is personal data: staff (Editor and above) only, never public.
--
-- `job_alerts` — "email me new jobs like these".
--   status           pending (confirmation sent) | active
--   token            the secret in the confirm and unsubscribe links
--   frequency        daily | weekly
--
-- Ships switched off: no public board until somebody turns it on.

CREATE TABLE IF NOT EXISTS job_categories (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  slug        VARCHAR(120) NOT NULL UNIQUE,
  description VARCHAR(600) NOT NULL DEFAULT '',
  tint        VARCHAR(20) NOT NULL DEFAULT 'blue',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS job_companies (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(160) NOT NULL,
  slug        VARCHAR(160) NOT NULL UNIQUE,
  tagline     VARCHAR(200) NOT NULL DEFAULT '',
  description MEDIUMTEXT NULL,
  logo        VARCHAR(500) NOT NULL DEFAULT '',
  website     VARCHAR(500) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  phone       VARCHAR(40) NOT NULL DEFAULT '',
  industry    VARCHAR(120) NOT NULL DEFAULT '',
  size        VARCHAR(40) NOT NULL DEFAULT '',
  location    VARCHAR(120) NOT NULL DEFAULT '',
  linkedin    VARCHAR(500) NOT NULL DEFAULT '',
  twitter     VARCHAR(500) NOT NULL DEFAULT '',
  featured    SMALLINT NOT NULL DEFAULT 0,
  status      VARCHAR(20) NOT NULL DEFAULT 'active',
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS jobs (
  id                  VARCHAR(24) PRIMARY KEY,
  slug                VARCHAR(191) NOT NULL UNIQUE,
  title               VARCHAR(160) NOT NULL,
  status              VARCHAR(20) NOT NULL DEFAULT 'draft',
  company_id          VARCHAR(24) NULL,
  category_id         VARCHAR(24) NULL,
  job_types           VARCHAR(200) NOT NULL DEFAULT '',
  workplace           VARCHAR(20) NOT NULL DEFAULT 'onsite',
  city                VARCHAR(80) NOT NULL DEFAULT '',
  region              VARCHAR(80) NOT NULL DEFAULT '',
  country             VARCHAR(60) NOT NULL DEFAULT '',
  remote_region       VARCHAR(120) NOT NULL DEFAULT '',
  salary_min_cents    BIGINT NOT NULL DEFAULT 0,
  salary_max_cents    BIGINT NOT NULL DEFAULT 0,
  salary_period       VARCHAR(12) NOT NULL DEFAULT 'year',
  salary_hidden       SMALLINT NOT NULL DEFAULT 0,
  experience          VARCHAR(20) NOT NULL DEFAULT '',
  positions           INT NOT NULL DEFAULT 1,
  summary             VARCHAR(300) NOT NULL DEFAULT '',
  description         MEDIUMTEXT NULL,
  description_lexical MEDIUMTEXT NULL,
  description_html    MEDIUMTEXT NULL,
  skills              VARCHAR(400) NOT NULL DEFAULT '',
  benefits            MEDIUMTEXT NULL,
  questions           MEDIUMTEXT NULL,
  apply_method        VARCHAR(12) NOT NULL DEFAULT 'form',
  apply_email         VARCHAR(191) NOT NULL DEFAULT '',
  apply_url           VARCHAR(500) NOT NULL DEFAULT '',
  deadline            VARCHAR(12) NOT NULL DEFAULT '',
  expires_at          VARCHAR(12) NOT NULL DEFAULT '',
  featured            SMALLINT NOT NULL DEFAULT 0,
  filled              SMALLINT NOT NULL DEFAULT 0,
  views               BIGINT NOT NULL DEFAULT 0,
  applications        BIGINT NOT NULL DEFAULT 0,
  submitter_name      VARCHAR(120) NOT NULL DEFAULT '',
  submitter_email     VARCHAR(191) NOT NULL DEFAULT '',
  keywords            VARCHAR(200) NOT NULL DEFAULT '',
  seo_title           VARCHAR(70) NOT NULL DEFAULT '',
  seo_description     VARCHAR(320) NOT NULL DEFAULT '',
  published_at        VARCHAR(32) NULL,
  created_at          VARCHAR(32) NOT NULL,
  updated_at          VARCHAR(32) NOT NULL,
  INDEX jobs_status_idx (status, expires_at),
  INDEX jobs_company_idx (company_id),
  INDEX jobs_category_idx (category_id),
  INDEX jobs_published_idx (published_at)
);

CREATE TABLE IF NOT EXISTS job_applications (
  id            VARCHAR(24) PRIMARY KEY,
  job_id        VARCHAR(24) NULL,
  company_id    VARCHAR(24) NULL,
  status        VARCHAR(20) NOT NULL DEFAULT 'new',
  name          VARCHAR(120) NOT NULL,
  email         VARCHAR(191) NOT NULL,
  phone         VARCHAR(40) NOT NULL DEFAULT '',
  location      VARCHAR(120) NOT NULL DEFAULT '',
  linkedin      VARCHAR(500) NOT NULL DEFAULT '',
  portfolio     VARCHAR(500) NOT NULL DEFAULT '',
  cover_letter  MEDIUMTEXT NULL,
  answers       MEDIUMTEXT NULL,
  resume_path   VARCHAR(200) NOT NULL DEFAULT '',
  resume_name   VARCHAR(200) NOT NULL DEFAULT '',
  resume_type   VARCHAR(100) NOT NULL DEFAULT '',
  resume_size   BIGINT NOT NULL DEFAULT 0,
  rating        INT NOT NULL DEFAULT 0,
  note          MEDIUMTEXT NULL,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX job_applications_status_idx (status, created_at),
  INDEX job_applications_job_idx (job_id),
  INDEX job_applications_email_idx (email)
);

CREATE TABLE IF NOT EXISTS job_alerts (
  id           VARCHAR(24) PRIMARY KEY,
  email        VARCHAR(191) NOT NULL,
  keywords     VARCHAR(100) NOT NULL DEFAULT '',
  category_id  VARCHAR(24) NULL,
  job_type     VARCHAR(20) NOT NULL DEFAULT '',
  workplace    VARCHAR(20) NOT NULL DEFAULT '',
  location     VARCHAR(80) NOT NULL DEFAULT '',
  frequency    VARCHAR(12) NOT NULL DEFAULT 'daily',
  status       VARCHAR(20) NOT NULL DEFAULT 'pending',
  token        VARCHAR(64) NOT NULL UNIQUE,
  last_sent_at VARCHAR(32) NULL,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL,
  INDEX job_alerts_status_idx (status, last_sent_at),
  INDEX job_alerts_email_idx (email)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_enabled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_title','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_intro','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_per_page','20','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_base_path','jobs','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_submissions','off','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_duration_days','30','number',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_applications','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_resume','optional','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_notify_email','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_candidate_email','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_show_salary','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_hide_filled','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP()),
(lower(hex(RANDOM_BYTES(12))),'jobs','jobs_alerts','true','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());
