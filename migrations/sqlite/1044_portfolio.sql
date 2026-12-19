-- portfolio: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE portfolio_projects (
  id               TEXT PRIMARY KEY,
  slug             TEXT NOT NULL UNIQUE,
  title            TEXT NOT NULL,
  subtitle         TEXT NOT NULL DEFAULT '',
  summary          TEXT NOT NULL DEFAULT '',
  body             TEXT NOT NULL DEFAULT '',
  body_lexical     TEXT NOT NULL DEFAULT '',
  body_html        TEXT NOT NULL DEFAULT '',
  cover            TEXT NOT NULL DEFAULT '',
  gallery          TEXT NOT NULL DEFAULT '',
  video_url        TEXT NOT NULL DEFAULT '',
  client_id        TEXT,
  client_name      TEXT NOT NULL DEFAULT '',
  year             INTEGER NOT NULL DEFAULT 0,
  duration         TEXT NOT NULL DEFAULT '',
  role             TEXT NOT NULL DEFAULT '',
  industry         TEXT NOT NULL DEFAULT '',
  location         TEXT NOT NULL DEFAULT '',
  tools            TEXT NOT NULL DEFAULT '',
  live_url         TEXT NOT NULL DEFAULT '',
  repo_url         TEXT NOT NULL DEFAULT '',
  metrics          TEXT NOT NULL DEFAULT '',
  credits          TEXT NOT NULL DEFAULT '',
  testimonial_id   TEXT,
  accent           TEXT NOT NULL DEFAULT '',
  layout           TEXT NOT NULL DEFAULT 'case_study',
  featured         INTEGER NOT NULL DEFAULT 0,
  status           TEXT NOT NULL DEFAULT 'draft',
  password_hash    TEXT NOT NULL DEFAULT '',
  sort_order       INTEGER NOT NULL DEFAULT 0,
  views            INTEGER NOT NULL DEFAULT 0,
  published_at     TEXT,
  seo_title        TEXT NOT NULL DEFAULT '',
  seo_description  TEXT NOT NULL DEFAULT '',
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL
);
CREATE INDEX portfolio_projects_status_idx ON portfolio_projects (status, sort_order);

CREATE TABLE portfolio_project_categories (
  project_id   TEXT NOT NULL,
  category_id  TEXT NOT NULL,
  PRIMARY KEY (project_id, category_id)
);

CREATE TABLE portfolio_project_services (
  project_id  TEXT NOT NULL,
  service_id  TEXT NOT NULL,
  PRIMARY KEY (project_id, service_id)
);

CREATE TABLE portfolio_services (
  id            TEXT PRIMARY KEY,
  slug          TEXT NOT NULL UNIQUE,
  name          TEXT NOT NULL,
  summary       TEXT NOT NULL DEFAULT '',
  description   TEXT NOT NULL DEFAULT '',
  image         TEXT NOT NULL DEFAULT '',
  icon          TEXT NOT NULL DEFAULT 'spark',
  price_from    INTEGER NOT NULL DEFAULT 0,
  price_note    TEXT NOT NULL DEFAULT '',
  deliverables  TEXT NOT NULL DEFAULT '',
  status        TEXT NOT NULL DEFAULT 'active',
  featured      INTEGER NOT NULL DEFAULT 0,
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE portfolio_clients (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  logo        TEXT NOT NULL DEFAULT '',
  url         TEXT NOT NULL DEFAULT '',
  industry    TEXT NOT NULL DEFAULT '',
  featured    INTEGER NOT NULL DEFAULT 1,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE portfolio_entries (
  id            TEXT PRIMARY KEY,
  kind          TEXT NOT NULL DEFAULT 'work',
  title         TEXT NOT NULL,
  organisation  TEXT NOT NULL DEFAULT '',
  location      TEXT NOT NULL DEFAULT '',
  url           TEXT NOT NULL DEFAULT '',
  date_from     TEXT NOT NULL DEFAULT '',
  date_to       TEXT NOT NULL DEFAULT '',
  ongoing       INTEGER NOT NULL DEFAULT 0,
  description   TEXT NOT NULL DEFAULT '',
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE portfolio_skills (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  grp         TEXT NOT NULL DEFAULT '',
  level       INTEGER NOT NULL DEFAULT 0,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL
);

CREATE TABLE portfolio_enquiries (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  email       TEXT NOT NULL,
  company     TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  budget      TEXT NOT NULL DEFAULT '',
  timeline    TEXT NOT NULL DEFAULT '',
  services    TEXT NOT NULL DEFAULT '',
  project     TEXT NOT NULL DEFAULT '',
  message     TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'new',
  note        TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX portfolio_enquiries_status_idx ON portfolio_enquiries (status, created_at);
