-- people: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE people (
  id          TEXT PRIMARY KEY,
  slug        TEXT NOT NULL UNIQUE,
  name        TEXT NOT NULL,
  title       TEXT NOT NULL DEFAULT '',
  bio         TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  website     TEXT NOT NULL DEFAULT '',
  links       TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'active',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX people_status_idx ON people(status, sort_order);

CREATE TABLE people_roles (
  id             TEXT PRIMARY KEY,
  person_id      TEXT NOT NULL,
  app            TEXT NOT NULL,
  status         TEXT NOT NULL DEFAULT 'active',
  sort_order     INTEGER NOT NULL DEFAULT 0,
  -- IMS: the department, and teaching / non-teaching (both filtered on).
  department_id  TEXT,
  kind           TEXT NOT NULL DEFAULT '',
  -- What only the app uses: booking {tint, hours}, properties {agency,
  -- mobile, license, languages}, ims {qualifications, specialisation,
  -- joined_on, public}.
  data           TEXT NOT NULL DEFAULT '{}',
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX people_roles_person_idx ON people_roles (person_id);
CREATE INDEX people_roles_app_idx ON people_roles (app, status, sort_order);
CREATE INDEX people_roles_department_idx ON people_roles (department_id);
