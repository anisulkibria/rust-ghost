-- 0052_crm.sql — Tools → CRM & Marketing Automation. See the SQLite twin for
-- what each column is for. Long text is MEDIUMTEXT NULL (no DEFAULT allowed)
-- and read through COALESCE; booleans are SMALLINT.

CREATE TABLE IF NOT EXISTS crm_contacts (
  id               VARCHAR(24) PRIMARY KEY,
  email            VARCHAR(191) NOT NULL UNIQUE,
  name             VARCHAR(191) NOT NULL DEFAULT '',
  phone            VARCHAR(50) NOT NULL DEFAULT '',
  job_title        VARCHAR(120) NOT NULL DEFAULT '',
  company_id       VARCHAR(24) NULL,
  member_id        VARCHAR(24) NULL,
  owner_id         VARCHAR(24) NULL,
  stage            VARCHAR(20) NOT NULL DEFAULT 'lead',
  score            INT NOT NULL DEFAULT 0,
  manual_score     INT NOT NULL DEFAULT 0,
  source           VARCHAR(40) NOT NULL DEFAULT '',
  tags             VARCHAR(500) NOT NULL DEFAULT '',
  city             VARCHAR(100) NOT NULL DEFAULT '',
  country          VARCHAR(100) NOT NULL DEFAULT '',
  website          VARCHAR(300) NOT NULL DEFAULT '',
  notes            MEDIUMTEXT NULL,
  unsubscribed     SMALLINT NOT NULL DEFAULT 0,
  unsub_token      VARCHAR(64) NOT NULL,
  last_activity_at VARCHAR(32) NULL,
  created_at       VARCHAR(32) NOT NULL,
  updated_at       VARCHAR(32) NOT NULL,
  INDEX crm_contacts_stage_idx (stage),
  INDEX crm_contacts_company_idx (company_id),
  INDEX crm_contacts_owner_idx (owner_id),
  INDEX crm_contacts_member_idx (member_id),
  INDEX crm_contacts_unsub_idx (unsub_token)
);

CREATE TABLE IF NOT EXISTS crm_companies (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  domain      VARCHAR(191) NOT NULL DEFAULT '',
  industry    VARCHAR(100) NOT NULL DEFAULT '',
  size        VARCHAR(40) NOT NULL DEFAULT '',
  phone       VARCHAR(50) NOT NULL DEFAULT '',
  city        VARCHAR(100) NOT NULL DEFAULT '',
  country     VARCHAR(100) NOT NULL DEFAULT '',
  owner_id    VARCHAR(24) NULL,
  notes       MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX crm_companies_domain_idx (domain)
);

CREATE TABLE IF NOT EXISTS crm_deals (
  id             VARCHAR(24) PRIMARY KEY,
  title          VARCHAR(191) NOT NULL,
  value_cents    BIGINT NOT NULL DEFAULT 0,
  currency       VARCHAR(3) NOT NULL DEFAULT 'USD',
  stage          VARCHAR(40) NOT NULL,
  status         VARCHAR(10) NOT NULL DEFAULT 'open',
  contact_id     VARCHAR(24) NULL,
  company_id     VARCHAR(24) NULL,
  owner_id       VARCHAR(24) NULL,
  expected_close VARCHAR(32) NULL,
  lost_reason    VARCHAR(300) NOT NULL DEFAULT '',
  position       INT NOT NULL DEFAULT 0,
  notes          MEDIUMTEXT NULL,
  closed_at      VARCHAR(32) NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL,
  INDEX crm_deals_stage_idx (status, stage, position),
  INDEX crm_deals_contact_idx (contact_id),
  INDEX crm_deals_company_idx (company_id)
);

CREATE TABLE IF NOT EXISTS crm_activities (
  id          VARCHAR(24) PRIMARY KEY,
  kind        VARCHAR(20) NOT NULL,
  subject     VARCHAR(300) NOT NULL DEFAULT '',
  body        MEDIUMTEXT NULL,
  contact_id  VARCHAR(24) NULL,
  company_id  VARCHAR(24) NULL,
  deal_id     VARCHAR(24) NULL,
  owner_id    VARCHAR(24) NULL,
  created_by  VARCHAR(24) NULL,
  due_at      VARCHAR(32) NULL,
  done_at     VARCHAR(32) NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX crm_activities_contact_idx (contact_id, created_at),
  INDEX crm_activities_deal_idx (deal_id),
  INDEX crm_activities_company_idx (company_id),
  INDEX crm_activities_task_idx (kind, done_at, due_at)
);

CREATE TABLE IF NOT EXISTS crm_events (
  id          VARCHAR(24) PRIMARY KEY,
  contact_id  VARCHAR(24) NOT NULL,
  kind        VARCHAR(40) NOT NULL,
  ref         VARCHAR(80) NOT NULL,
  title       VARCHAR(300) NOT NULL DEFAULT '',
  detail      VARCHAR(500) NOT NULL DEFAULT '',
  link        VARCHAR(300) NOT NULL DEFAULT '',
  points      INT NOT NULL DEFAULT 0,
  processed   SMALLINT NOT NULL DEFAULT 0,
  occurred_at VARCHAR(32) NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  UNIQUE INDEX crm_events_ref_idx (kind, ref),
  INDEX crm_events_contact_idx (contact_id, occurred_at),
  INDEX crm_events_queue_idx (processed, created_at)
);

CREATE TABLE IF NOT EXISTS crm_segments (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  rules       MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS crm_journeys (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(120) NOT NULL,
  description VARCHAR(300) NOT NULL DEFAULT '',
  status      VARCHAR(10) NOT NULL DEFAULT 'draft',
  trigger_def MEDIUMTEXT NULL,
  steps       MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS crm_journey_runs (
  id          VARCHAR(24) PRIMARY KEY,
  journey_id  VARCHAR(24) NOT NULL,
  contact_id  VARCHAR(24) NOT NULL,
  step        INT NOT NULL DEFAULT 0,
  status      VARCHAR(10) NOT NULL DEFAULT 'waiting',
  wake_at     VARCHAR(32) NOT NULL,
  last_error  VARCHAR(500) NOT NULL DEFAULT '',
  attempts    INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  UNIQUE INDEX crm_journey_runs_once_idx (journey_id, contact_id),
  INDEX crm_journey_runs_due_idx (status, wake_at)
);

CREATE TABLE IF NOT EXISTS crm_config (
  id          INT PRIMARY KEY,
  data        MEDIUMTEXT NULL,
  updated_at  VARCHAR(32) NOT NULL
);
