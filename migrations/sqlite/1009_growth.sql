-- growth: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE recommendations (
    id TEXT PRIMARY KEY NOT NULL,
    url TEXT(2000) NOT NULL,
    title TEXT(191) NOT NULL,
    description TEXT(2000),
    one_click_subscribe INTEGER NOT NULL DEFAULT 0,
    featured INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT
, excerpt TEXT(2000), featured_image TEXT(2000), favicon TEXT(2000));

CREATE TABLE recommendation_click_events (
    id TEXT PRIMARY KEY NOT NULL,
    recommendation_id TEXT(24) NOT NULL REFERENCES recommendations(id) ON DELETE CASCADE,
    member_id TEXT(24),
    created_at TEXT NOT NULL
);

CREATE TABLE recommendation_subscribe_events (
    id TEXT PRIMARY KEY NOT NULL,
    recommendation_id TEXT(24) NOT NULL REFERENCES recommendations(id) ON DELETE CASCADE,
    member_id TEXT(24),
    created_at TEXT NOT NULL
);

CREATE TABLE mentions (
    id TEXT PRIMARY KEY NOT NULL,
    source TEXT(2000) NOT NULL,
    source_title TEXT(2000),
    source_site_title TEXT(2000),
    source_excerpt TEXT(2000),
    source_author TEXT(2000),
    source_featured_image TEXT(2000),
    source_favicon TEXT(2000),
    target TEXT(2000) NOT NULL,
    resource_id TEXT(24),
    resource_type TEXT(50),
    payload TEXT,
    -- A mention the source page no longer makes. Kept rather than removed so
    -- a flapping source does not come back as a new mention each time.
    deleted INTEGER NOT NULL DEFAULT 0,
    -- Whether the source page was fetched and really does link here. An
    -- unverified mention is somebody claiming a link that is not there.
    verified INTEGER NOT NULL DEFAULT 0,
    revalidation_failure_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX mentions_source_target_idx ON mentions (source, target);
CREATE INDEX mentions_resource_idx ON mentions (resource_type, resource_id);
CREATE INDEX mentions_created_idx ON mentions (created_at);

CREATE TABLE mention_sends (
    id TEXT PRIMARY KEY NOT NULL,
    source TEXT(2000) NOT NULL,
    target TEXT(2000) NOT NULL,
    endpoint TEXT(2000),
    status TEXT(50) NOT NULL DEFAULT 'pending',
    error TEXT(2000),
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE UNIQUE INDEX mention_sends_pair_idx ON mention_sends (source, target);
