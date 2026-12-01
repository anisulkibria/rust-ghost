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
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  description TEXT NOT NULL DEFAULT '',
  tint        TEXT NOT NULL DEFAULT 'blue',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS job_companies (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  tagline     TEXT NOT NULL DEFAULT '',
  description TEXT,
  logo        TEXT NOT NULL DEFAULT '',
  website     TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  industry    TEXT NOT NULL DEFAULT '',
  size        TEXT NOT NULL DEFAULT '',
  location    TEXT NOT NULL DEFAULT '',
  linkedin    TEXT NOT NULL DEFAULT '',
  twitter     TEXT NOT NULL DEFAULT '',
  featured    INTEGER NOT NULL DEFAULT 0,
  status      TEXT NOT NULL DEFAULT 'active',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS jobs (
  id                  TEXT PRIMARY KEY,
  slug                TEXT NOT NULL UNIQUE,
  title               TEXT NOT NULL,
  status              TEXT NOT NULL DEFAULT 'draft',
  company_id          TEXT,
  category_id         TEXT,
  job_types           TEXT NOT NULL DEFAULT '',
  workplace           TEXT NOT NULL DEFAULT 'onsite',
  city                TEXT NOT NULL DEFAULT '',
  region              TEXT NOT NULL DEFAULT '',
  country             TEXT NOT NULL DEFAULT '',
  remote_region       TEXT NOT NULL DEFAULT '',
  salary_min_cents    INTEGER NOT NULL DEFAULT 0,
  salary_max_cents    INTEGER NOT NULL DEFAULT 0,
  salary_period       TEXT NOT NULL DEFAULT 'year',
  salary_hidden       INTEGER NOT NULL DEFAULT 0,
  experience          TEXT NOT NULL DEFAULT '',
  positions           INTEGER NOT NULL DEFAULT 1,
  summary             TEXT NOT NULL DEFAULT '',
  description         TEXT,
  description_lexical TEXT,
  description_html    TEXT,
  skills              TEXT NOT NULL DEFAULT '',
  benefits            TEXT,
  questions           TEXT,
  apply_method        TEXT NOT NULL DEFAULT 'form',
  apply_email         TEXT NOT NULL DEFAULT '',
  apply_url           TEXT NOT NULL DEFAULT '',
  deadline            TEXT NOT NULL DEFAULT '',
  expires_at          TEXT NOT NULL DEFAULT '',
  featured            INTEGER NOT NULL DEFAULT 0,
  filled              INTEGER NOT NULL DEFAULT 0,
  views               INTEGER NOT NULL DEFAULT 0,
  applications        INTEGER NOT NULL DEFAULT 0,
  submitter_name      TEXT NOT NULL DEFAULT '',
  submitter_email     TEXT NOT NULL DEFAULT '',
  keywords            TEXT NOT NULL DEFAULT '',
  seo_title           TEXT NOT NULL DEFAULT '',
  seo_description     TEXT NOT NULL DEFAULT '',
  published_at        TEXT,
  created_at          TEXT NOT NULL,
  updated_at          TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS jobs_status_idx ON jobs (status, expires_at);
CREATE INDEX IF NOT EXISTS jobs_company_idx ON jobs (company_id);
CREATE INDEX IF NOT EXISTS jobs_category_idx ON jobs (category_id);
CREATE INDEX IF NOT EXISTS jobs_published_idx ON jobs (published_at);

CREATE TABLE IF NOT EXISTS job_applications (
  id            TEXT PRIMARY KEY,
  job_id        TEXT,
  company_id    TEXT,
  status        TEXT NOT NULL DEFAULT 'new',
  name          TEXT NOT NULL,
  email         TEXT NOT NULL,
  phone         TEXT NOT NULL DEFAULT '',
  location      TEXT NOT NULL DEFAULT '',
  linkedin      TEXT NOT NULL DEFAULT '',
  portfolio     TEXT NOT NULL DEFAULT '',
  cover_letter  TEXT,
  answers       TEXT,
  resume_path   TEXT NOT NULL DEFAULT '',
  resume_name   TEXT NOT NULL DEFAULT '',
  resume_type   TEXT NOT NULL DEFAULT '',
  resume_size   INTEGER NOT NULL DEFAULT 0,
  rating        INTEGER NOT NULL DEFAULT 0,
  note          TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS job_applications_status_idx ON job_applications (status, created_at);
CREATE INDEX IF NOT EXISTS job_applications_job_idx ON job_applications (job_id);
CREATE INDEX IF NOT EXISTS job_applications_email_idx ON job_applications (email);

CREATE TABLE IF NOT EXISTS job_alerts (
  id           TEXT PRIMARY KEY,
  email        TEXT NOT NULL,
  keywords     TEXT NOT NULL DEFAULT '',
  category_id  TEXT,
  job_type     TEXT NOT NULL DEFAULT '',
  workplace    TEXT NOT NULL DEFAULT '',
  location     TEXT NOT NULL DEFAULT '',
  frequency    TEXT NOT NULL DEFAULT 'daily',
  status       TEXT NOT NULL DEFAULT 'pending',
  token        TEXT NOT NULL UNIQUE,
  last_sent_at TEXT,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS job_alerts_status_idx ON job_alerts (status, last_sent_at);
CREATE INDEX IF NOT EXISTS job_alerts_email_idx ON job_alerts (email);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'jobs','jobs_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_per_page','20','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_base_path','jobs','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_submissions','off','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_duration_days','30','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_applications','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_resume','optional','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_candidate_email','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_show_salary','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_hide_filled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_alerts','true','boolean',datetime('now'),datetime('now'));
