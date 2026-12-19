-- staff: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE users (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL,
    slug TEXT(191) NOT NULL UNIQUE,
    password TEXT(60) NOT NULL,
    email TEXT(191) NOT NULL UNIQUE,
    profile_image TEXT(2000),
    cover_image TEXT(2000),
    bio TEXT(2000),
    website TEXT(2000),
    location TEXT(150),
    facebook TEXT(2000),
    twitter TEXT(2000),
    threads TEXT(191),
    bluesky TEXT(191),
    mastodon TEXT(191),
    tiktok TEXT(191),
    youtube TEXT(191),
    instagram TEXT(191),
    linkedin TEXT(191),
    accessibility TEXT,
    status TEXT(50) NOT NULL DEFAULT 'active',
    locale TEXT(6),
    visibility TEXT(50) NOT NULL DEFAULT 'public',
    meta_title TEXT(300),
    meta_description TEXT(500),
    tour TEXT,
    last_seen TEXT,
    comment_notifications INTEGER NOT NULL DEFAULT 1,
    free_member_signup_notification INTEGER NOT NULL DEFAULT 1,
    paid_subscription_started_notification INTEGER NOT NULL DEFAULT 1,
    paid_subscription_canceled_notification INTEGER NOT NULL DEFAULT 0,
    mention_notifications INTEGER NOT NULL DEFAULT 1,
    recommendation_notifications INTEGER NOT NULL DEFAULT 1,
    milestone_notifications INTEGER NOT NULL DEFAULT 1,
    donation_notifications INTEGER NOT NULL DEFAULT 1,
    gift_subscription_notifications INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE roles (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(50) NOT NULL UNIQUE,
    description TEXT(2000),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE roles_users (
    id TEXT PRIMARY KEY NOT NULL,
    role_id TEXT(24) NOT NULL,
    user_id TEXT(24) NOT NULL
);

CREATE TABLE permissions (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(50) NOT NULL UNIQUE,
    object_type TEXT(50) NOT NULL,
    action_type TEXT(50) NOT NULL,
    object_id TEXT(24),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE permissions_users (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT(24) NOT NULL,
    permission_id TEXT(24) NOT NULL
);

CREATE TABLE permissions_roles (
    id TEXT PRIMARY KEY NOT NULL,
    role_id TEXT(24) NOT NULL,
    permission_id TEXT(24) NOT NULL
);

CREATE TABLE sessions (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT(32) NOT NULL UNIQUE,
    user_id TEXT(24) NOT NULL,
    session_data TEXT(2000) NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE actions (
    id TEXT PRIMARY KEY NOT NULL,
    resource_id TEXT(24),
    resource_type TEXT(50) NOT NULL,
    actor_id TEXT(24) NOT NULL,
    actor_type TEXT(50) NOT NULL,
    event TEXT(50) NOT NULL,
    context TEXT,
    created_at TEXT NOT NULL
);
CREATE INDEX actions_resource_idx ON actions (resource_type, resource_id);

CREATE TABLE invites (
    id TEXT PRIMARY KEY NOT NULL,
    role_id TEXT(24) NOT NULL,
    token TEXT(191) NOT NULL UNIQUE,
    expires BIGINT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT
, email TEXT(191) NOT NULL DEFAULT '', status TEXT(50) NOT NULL DEFAULT 'pending');
CREATE UNIQUE INDEX invites_email_unique ON invites (email);

CREATE TABLE brute (
    key TEXT(191) PRIMARY KEY NOT NULL,
    firstRequest BIGINT,
    lastRequest BIGINT,
    lifetime BIGINT,
    count INTEGER
);

CREATE TABLE tokens (
    id TEXT PRIMARY KEY NOT NULL,
    token TEXT(64) NOT NULL,
    uuid TEXT(36) UNIQUE,
    data TEXT(2000),
    created_at TEXT NOT NULL,
    updated_at TEXT,
    first_used_at TEXT,
    used_count INTEGER UNSIGNED NOT NULL DEFAULT 0,
    otc_used_count INTEGER UNSIGNED NOT NULL DEFAULT 0
);
CREATE INDEX tokens_token_idx ON tokens (token);

CREATE TABLE staff_password_resets (
    token_hash TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE staff_roles (
  slug        TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  base_role   TEXT NOT NULL DEFAULT 'Editor',
  color       TEXT NOT NULL DEFAULT 'blue',
  grants      TEXT,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE staff_role_assignments (
  user_id     TEXT PRIMARY KEY,
  role_slug   TEXT NOT NULL,
  assigned_at TEXT NOT NULL
);
CREATE INDEX staff_role_assignments_role_idx ON staff_role_assignments (role_slug);

CREATE TABLE staff_user_overrides (
  user_id    TEXT PRIMARY KEY,
  overrides  TEXT,
  note       TEXT NOT NULL DEFAULT '',
  updated_at TEXT NOT NULL
);
