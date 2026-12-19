-- automations: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE automations (
    id TEXT PRIMARY KEY NOT NULL,
    status TEXT(50) NOT NULL DEFAULT 'inactive',
    name TEXT(191) NOT NULL,
    description TEXT(2000) NOT NULL DEFAULT '',
    -- Ghost's built-in welcome emails claim reserved slugs; a user-made
    -- automation has none, hence nullable rather than derived from the name.
    slug TEXT(191) UNIQUE,
    trigger_tier_scope TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE INDEX automations_status_idx ON automations (status);

CREATE TABLE automation_trigger_tiers (
    automation_id TEXT(24) NOT NULL REFERENCES automations(id) ON DELETE CASCADE,
    product_id TEXT(24) NOT NULL REFERENCES products(id)
);
CREATE UNIQUE INDEX automation_trigger_tiers_unique
    ON automation_trigger_tiers (automation_id, product_id);

CREATE TABLE automation_actions (
    id TEXT PRIMARY KEY NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    -- Soft delete: a finished run still references the revisions of a node
    -- the author has since removed from the chain.
    deleted_at TEXT,
    automation_id TEXT(24) NOT NULL REFERENCES automations(id),
    type TEXT(50) NOT NULL
);
CREATE INDEX automation_actions_automation_idx
    ON automation_actions (automation_id, deleted_at);

CREATE TABLE automation_action_revisions (
    id TEXT PRIMARY KEY NOT NULL,
    created_at TEXT NOT NULL,
    action_id TEXT(24) NOT NULL REFERENCES automation_actions(id),
    wait_hours INTEGER UNSIGNED,
    email_subject TEXT(300),
    email_lexical TEXT,
    -- Ghost points this at its `email_design_settings` table. This port keeps
    -- email design on `newsletters`, so the column is carried for import
    -- fidelity and left null; the sender resolves design from the newsletter.
    email_design_setting_id TEXT(24),
    email_sent_count INTEGER UNSIGNED,
    email_opened_count INTEGER UNSIGNED,
    email_clicked_count INTEGER UNSIGNED
);
CREATE UNIQUE INDEX automation_action_revisions_unique
    ON automation_action_revisions (created_at, action_id);
CREATE INDEX automation_action_revisions_action_idx
    ON automation_action_revisions (action_id, created_at);

CREATE TABLE automation_action_edges (
    source_action_id TEXT(24) NOT NULL REFERENCES automation_actions(id),
    target_action_id TEXT(24) NOT NULL REFERENCES automation_actions(id),
    PRIMARY KEY (source_action_id, target_action_id)
);
CREATE INDEX automation_action_edges_target_idx
    ON automation_action_edges (target_action_id);

CREATE TABLE automation_runs (
    id TEXT PRIMARY KEY NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    automation_id TEXT(24) NOT NULL REFERENCES automations(id),
    -- Null once the member is deleted; the run stays as history.
    member_id TEXT(24) REFERENCES members(id) ON DELETE SET NULL,
    -- The address at entry. Historical record only — a send always re-reads
    -- the member's current address.
    member_email TEXT(191) NOT NULL
);
CREATE INDEX automation_runs_automation_idx ON automation_runs (automation_id, created_at);
CREATE INDEX automation_runs_member_idx ON automation_runs (member_id);
CREATE INDEX automation_runs_updated_idx ON automation_runs (updated_at);

CREATE TABLE automation_run_steps (
    id TEXT PRIMARY KEY NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    automation_run_id TEXT(24) NOT NULL REFERENCES automation_runs(id),
    automation_action_revision_id TEXT(24) NOT NULL REFERENCES automation_action_revisions(id),
    ready_at TEXT NOT NULL,
    step_attempts INTEGER UNSIGNED NOT NULL DEFAULT 0,
    started_at TEXT,
    finished_at TEXT,
    -- pending | finished | failed | automation disabled
    --         | member changed status | member unsubscribed
    status TEXT(50) NOT NULL DEFAULT 'pending',
    -- Claimed by one worker for the duration of an attempt. A lock older than
    -- the timeout is treated as abandoned.
    locked_by TEXT(191),
    locked_at TEXT
);
CREATE INDEX automation_run_steps_ready_idx
    ON automation_run_steps (status, ready_at, created_at, id);
CREATE INDEX automation_run_steps_run_idx
    ON automation_run_steps (automation_run_id, created_at);
CREATE INDEX automation_run_steps_updated_idx
    ON automation_run_steps (updated_at);

CREATE TABLE automated_email_recipients (
    id TEXT PRIMARY KEY NOT NULL,
    automated_email_id TEXT(24),
    automation_action_revision_id TEXT(24) REFERENCES automation_action_revisions(id),
    automation_run_step_id TEXT(24) REFERENCES automation_run_steps(id),
    member_id TEXT(24) NOT NULL,
    member_uuid TEXT(36) NOT NULL,
    member_email TEXT(191) NOT NULL,
    member_name TEXT(191),
    mailgun_message_id TEXT(1000),
    delivered_at TEXT,
    opened_at TEXT,
    clicked_at TEXT,
    track_opens INTEGER NOT NULL DEFAULT 0,
    track_clicks INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE INDEX automated_email_recipients_member_idx
    ON automated_email_recipients (member_id);
CREATE INDEX automated_email_recipients_revision_idx
    ON automated_email_recipients (automation_action_revision_id);

CREATE TABLE automation_tracking (
 token TEXT PRIMARY KEY,
 revision_id TEXT NOT NULL REFERENCES automation_action_revisions(id),
 member_uuid TEXT NOT NULL,
 send_id TEXT NOT NULL DEFAULT '',
 opened_at TEXT,
 clicked_at TEXT,
 UNIQUE(revision_id,member_uuid,send_id)
);

CREATE TABLE automation_links (
 id TEXT PRIMARY KEY,
 revision_id TEXT NOT NULL REFERENCES automation_action_revisions(id),
 url TEXT NOT NULL,
 UNIQUE(revision_id,url)
);

CREATE TABLE automation_link_clicks (
 link_id TEXT NOT NULL REFERENCES automation_links(id),
 token TEXT NOT NULL REFERENCES automation_tracking(token),
 created_at TEXT NOT NULL,
 PRIMARY KEY(link_id,token)
);
