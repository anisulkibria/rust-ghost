-- jobs: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE job_companies (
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

CREATE TABLE jobs (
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
CREATE INDEX jobs_status_idx ON jobs (status, expires_at);
CREATE INDEX jobs_company_idx ON jobs (company_id);
CREATE INDEX jobs_category_idx ON jobs (category_id);
CREATE INDEX jobs_published_idx ON jobs (published_at);

CREATE TABLE job_applications (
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
CREATE INDEX job_applications_status_idx ON job_applications (status, created_at);
CREATE INDEX job_applications_job_idx ON job_applications (job_id);
CREATE INDEX job_applications_email_idx ON job_applications (email);

CREATE TABLE job_alerts (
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
CREATE INDEX job_alerts_status_idx ON job_alerts (status, last_sent_at);
CREATE INDEX job_alerts_email_idx ON job_alerts (email);
