-- crm: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE crm_contacts (
  id               TEXT PRIMARY KEY,
  email            TEXT NOT NULL UNIQUE,
  name             TEXT NOT NULL DEFAULT '',
  phone            TEXT NOT NULL DEFAULT '',
  job_title        TEXT NOT NULL DEFAULT '',
  company_id       TEXT NULL,
  member_id        TEXT NULL,
  owner_id         TEXT NULL,
  stage            TEXT NOT NULL DEFAULT 'lead',
  score            INTEGER NOT NULL DEFAULT 0,
  manual_score     INTEGER NOT NULL DEFAULT 0,
  source           TEXT NOT NULL DEFAULT '',
  tags             TEXT NOT NULL DEFAULT '',
  city             TEXT NOT NULL DEFAULT '',
  country          TEXT NOT NULL DEFAULT '',
  website          TEXT NOT NULL DEFAULT '',
  notes            TEXT NULL,
  unsubscribed     INTEGER NOT NULL DEFAULT 0,
  unsub_token      TEXT NOT NULL,
  last_activity_at TEXT NULL,
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL
);
CREATE INDEX crm_contacts_stage_idx ON crm_contacts (stage);
CREATE INDEX crm_contacts_company_idx ON crm_contacts (company_id);
CREATE INDEX crm_contacts_owner_idx ON crm_contacts (owner_id);
CREATE INDEX crm_contacts_member_idx ON crm_contacts (member_id);
CREATE INDEX crm_contacts_unsub_idx ON crm_contacts (unsub_token);

CREATE TABLE crm_companies (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  domain      TEXT NOT NULL DEFAULT '',
  industry    TEXT NOT NULL DEFAULT '',
  size        TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  city        TEXT NOT NULL DEFAULT '',
  country     TEXT NOT NULL DEFAULT '',
  owner_id    TEXT NULL,
  notes       TEXT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX crm_companies_domain_idx ON crm_companies (domain);

CREATE TABLE crm_deals (
  id             TEXT PRIMARY KEY,
  title          TEXT NOT NULL,
  value_cents    INTEGER NOT NULL DEFAULT 0,
  currency       TEXT NOT NULL DEFAULT 'USD',
  stage          TEXT NOT NULL,
  status         TEXT NOT NULL DEFAULT 'open',
  contact_id     TEXT NULL,
  company_id     TEXT NULL,
  owner_id       TEXT NULL,
  expected_close TEXT NULL,
  lost_reason    TEXT NOT NULL DEFAULT '',
  position       INTEGER NOT NULL DEFAULT 0,
  notes          TEXT NULL,
  closed_at      TEXT NULL,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX crm_deals_stage_idx ON crm_deals (status, stage, position);
CREATE INDEX crm_deals_contact_idx ON crm_deals (contact_id);
CREATE INDEX crm_deals_company_idx ON crm_deals (company_id);

CREATE TABLE crm_activities (
  id          TEXT PRIMARY KEY,
  kind        TEXT NOT NULL,
  subject     TEXT NOT NULL DEFAULT '',
  body        TEXT NULL,
  contact_id  TEXT NULL,
  company_id  TEXT NULL,
  deal_id     TEXT NULL,
  owner_id    TEXT NULL,
  created_by  TEXT NULL,
  due_at      TEXT NULL,
  done_at     TEXT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX crm_activities_contact_idx ON crm_activities (contact_id, created_at);
CREATE INDEX crm_activities_deal_idx ON crm_activities (deal_id);
CREATE INDEX crm_activities_company_idx ON crm_activities (company_id);
CREATE INDEX crm_activities_task_idx ON crm_activities (kind, done_at, due_at);

CREATE TABLE crm_events (
  id          TEXT PRIMARY KEY,
  contact_id  TEXT NOT NULL,
  kind        TEXT NOT NULL,
  ref         TEXT NOT NULL,
  title       TEXT NOT NULL DEFAULT '',
  detail      TEXT NOT NULL DEFAULT '',
  link        TEXT NOT NULL DEFAULT '',
  points      INTEGER NOT NULL DEFAULT 0,
  processed   INTEGER NOT NULL DEFAULT 0,
  occurred_at TEXT NOT NULL,
  created_at  TEXT NOT NULL
);
CREATE UNIQUE INDEX crm_events_ref_idx ON crm_events (kind, ref);
CREATE INDEX crm_events_contact_idx ON crm_events (contact_id, occurred_at);
CREATE INDEX crm_events_queue_idx ON crm_events (processed, created_at);

CREATE TABLE crm_segments (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  rules       TEXT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE crm_journeys (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'draft',
  trigger_def TEXT NULL,
  steps       TEXT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE crm_journey_runs (
  id          TEXT PRIMARY KEY,
  journey_id  TEXT NOT NULL,
  contact_id  TEXT NOT NULL,
  step        INTEGER NOT NULL DEFAULT 0,
  status      TEXT NOT NULL DEFAULT 'waiting',
  wake_at     TEXT NOT NULL,
  last_error  TEXT NOT NULL DEFAULT '',
  attempts    INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE UNIQUE INDEX crm_journey_runs_once_idx ON crm_journey_runs (journey_id, contact_id);
CREATE INDEX crm_journey_runs_due_idx ON crm_journey_runs (status, wake_at);
