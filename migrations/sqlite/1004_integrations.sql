-- integrations: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE integrations (
    id TEXT PRIMARY KEY NOT NULL,
    type TEXT(50) NOT NULL DEFAULT 'custom',
    name TEXT(191) NOT NULL,
    slug TEXT(191) NOT NULL UNIQUE,
    icon_image TEXT(2000),
    description TEXT(2000),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE webhooks (
    id TEXT PRIMARY KEY NOT NULL,
    event TEXT(50) NOT NULL,
    target_url TEXT(2000) NOT NULL,
    name TEXT(191),
    secret TEXT(191),
    api_version TEXT(50) NOT NULL DEFAULT 'v2',
    integration_id TEXT(24) NOT NULL REFERENCES integrations(id) ON DELETE CASCADE,
    last_triggered_at TEXT,
    last_triggered_status TEXT(50),
    last_triggered_error TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE api_keys (
    id TEXT PRIMARY KEY NOT NULL,
    type TEXT(50) NOT NULL,
    secret TEXT(191) NOT NULL UNIQUE,
    role_id TEXT(24),
    integration_id TEXT(24) REFERENCES integrations(id) ON DELETE CASCADE,
    user_id TEXT(24),
    last_seen_at TEXT,
    last_seen_version TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE email_verifications (
 token_hash TEXT PRIMARY KEY,
 resource_type TEXT NOT NULL,
 resource_id TEXT NOT NULL,
 field TEXT NOT NULL,
 value TEXT NOT NULL,
 expires_at TEXT NOT NULL
);

CREATE TABLE app_installations (
 id TEXT PRIMARY KEY,
 manifest TEXT NOT NULL,
 status TEXT NOT NULL DEFAULT 'active',
 created_at TEXT NOT NULL,
 updated_at TEXT NOT NULL
, app_id TEXT, manifest_url TEXT, digest TEXT, revision INTEGER NOT NULL DEFAULT 0);
CREATE UNIQUE INDEX app_installations_app ON app_installations(app_id) WHERE status!='uninstalled';

CREATE TABLE analytics_jobs (
 id TEXT PRIMARY KEY,
 email_id TEXT NOT NULL REFERENCES emails(id) ON DELETE CASCADE,
 begin_at TEXT NOT NULL,
 end_at TEXT NOT NULL,
 status TEXT NOT NULL DEFAULT 'pending',
 cursor TEXT,
 error TEXT,
 updated_at TEXT NOT NULL
, attempts INTEGER NOT NULL DEFAULT 0);

CREATE TABLE app_manifest_history (
 id TEXT PRIMARY KEY,
 installation_id TEXT NOT NULL REFERENCES app_installations(id),
 manifest_url TEXT NOT NULL,
 manifest TEXT NOT NULL,
 digest TEXT NOT NULL,
 source TEXT NOT NULL,
 created_at TEXT NOT NULL
);
