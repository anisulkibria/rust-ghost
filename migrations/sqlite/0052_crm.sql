-- ============================================================================
-- 0052_crm.sql — Tools → CRM & Marketing Automation
-- ============================================================================
--
-- The CRM owns no lead capture of its own. Members, form submissions, popup
-- leads, shop customers and orders, bookings, enquiries (portfolio, property,
-- podcast) and newsletter opens already land in their own tables; the CRM
-- reads them into one contact per email address and one timeline per contact.
--
-- `crm_contacts` — one person, keyed by lower-cased email.
--   member_id       the members row with this email, if any
--   stage           lifecycle: subscriber | lead | mql | sql | opportunity
--                   | customer | evangelist | other
--   score           lead score: the sum of crm_events.points (+ manual)
--   tags            comma list, each trimmed, lower-cased
--   owner_id        users.id of the staff member who owns the relationship
--   unsubscribed    1 = no journey email goes to them
--   unsub_token     random, the address of the one-click unsubscribe link
--
-- `crm_companies` — accounts. Contacts and deals point at one.
--
-- `crm_deals` — the pipeline. stage is a key from the pipeline in crm_config;
--   status open | won | lost. value in minor units (cents).
--
-- `crm_activities` — what staff did or must do: kind note | call | meeting |
--   email | task. A task has due_at and, once done, done_at.
--
-- `crm_events` — the timeline, and the queue journeys are triggered from.
--   kind/ref is unique: ref is the source row's id, so re-reading a source
--   never records the same thing twice. System events (stage_changed,
--   tag_added, deal_won, …) carry a fresh id as their ref.
--   processed = 1 once journeys have looked at it.
--
-- `crm_segments` — saved audiences: rules JSON, see vuuut_core::crm::Segment.
--
-- `crm_journeys` — marketing automation: a trigger and a list of steps,
--   both JSON (vuuut_core::crm::{Trigger, Step}). status draft | active | paused.
--
-- `crm_journey_runs` — one contact's way through one journey: the step it is
--   on and when it wakes. status waiting | done | exited | failed.
--   (journey_id, contact_id) is unique: a contact goes through once.
--   attempts counts failed tries at the current step (mail outages retry).
--
-- `crm_config` — one row: the pipeline stages and the scoring table, JSON.
CREATE TABLE IF NOT EXISTS crm_contacts (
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
CREATE INDEX IF NOT EXISTS crm_contacts_stage_idx ON crm_contacts (stage);
CREATE INDEX IF NOT EXISTS crm_contacts_company_idx ON crm_contacts (company_id);
CREATE INDEX IF NOT EXISTS crm_contacts_owner_idx ON crm_contacts (owner_id);
CREATE INDEX IF NOT EXISTS crm_contacts_member_idx ON crm_contacts (member_id);
CREATE INDEX IF NOT EXISTS crm_contacts_unsub_idx ON crm_contacts (unsub_token);

CREATE TABLE IF NOT EXISTS crm_companies (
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
CREATE INDEX IF NOT EXISTS crm_companies_domain_idx ON crm_companies (domain);

CREATE TABLE IF NOT EXISTS crm_deals (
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
CREATE INDEX IF NOT EXISTS crm_deals_stage_idx ON crm_deals (status, stage, position);
CREATE INDEX IF NOT EXISTS crm_deals_contact_idx ON crm_deals (contact_id);
CREATE INDEX IF NOT EXISTS crm_deals_company_idx ON crm_deals (company_id);

CREATE TABLE IF NOT EXISTS crm_activities (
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
CREATE INDEX IF NOT EXISTS crm_activities_contact_idx ON crm_activities (contact_id, created_at);
CREATE INDEX IF NOT EXISTS crm_activities_deal_idx ON crm_activities (deal_id);
CREATE INDEX IF NOT EXISTS crm_activities_company_idx ON crm_activities (company_id);
CREATE INDEX IF NOT EXISTS crm_activities_task_idx ON crm_activities (kind, done_at, due_at);

CREATE TABLE IF NOT EXISTS crm_events (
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
CREATE UNIQUE INDEX IF NOT EXISTS crm_events_ref_idx ON crm_events (kind, ref);
CREATE INDEX IF NOT EXISTS crm_events_contact_idx ON crm_events (contact_id, occurred_at);
CREATE INDEX IF NOT EXISTS crm_events_queue_idx ON crm_events (processed, created_at);

CREATE TABLE IF NOT EXISTS crm_segments (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  rules       TEXT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS crm_journeys (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'draft',
  trigger_def TEXT NULL,
  steps       TEXT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS crm_journey_runs (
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
CREATE UNIQUE INDEX IF NOT EXISTS crm_journey_runs_once_idx ON crm_journey_runs (journey_id, contact_id);
CREATE INDEX IF NOT EXISTS crm_journey_runs_due_idx ON crm_journey_runs (status, wake_at);

CREATE TABLE IF NOT EXISTS crm_config (
  id          INTEGER PRIMARY KEY,
  data        TEXT NULL,
  updated_at  TEXT NOT NULL
);
