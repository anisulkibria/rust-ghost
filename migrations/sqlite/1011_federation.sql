-- federation: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE signing_keys (
    id TEXT PRIMARY KEY NOT NULL,
    private_pem TEXT NOT NULL,
    public_pem TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE federation_activities (
    id TEXT PRIMARY KEY,
    activity_type TEXT NOT NULL,
    object_id TEXT,
    body TEXT NOT NULL,
    created_at TEXT NOT NULL
, undone INTEGER NOT NULL DEFAULT 0);

CREATE TABLE federation_received (
    id TEXT PRIMARY KEY,
    actor TEXT NOT NULL,
    activity_type TEXT NOT NULL,
    body TEXT NOT NULL,
    created_at TEXT NOT NULL
, read_at TEXT, undone INTEGER NOT NULL DEFAULT 0);

CREATE TABLE federation_objects (
    id TEXT PRIMARY KEY,
    actor TEXT NOT NULL,
    object_type TEXT NOT NULL,
    content TEXT NOT NULL,
    url TEXT NOT NULL,
    in_reply_to TEXT,
    published_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    local INTEGER NOT NULL DEFAULT 0,
    deleted INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX federation_reader ON federation_objects(published_at);
CREATE INDEX federation_objects_replies ON federation_objects(in_reply_to);

CREATE TABLE federation_deliveries (
    id TEXT PRIMARY KEY,
    activity_id TEXT NOT NULL REFERENCES federation_activities(id),
    inbox TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    next_attempt_at TEXT NOT NULL,
    delivered_at TEXT,
    last_error TEXT,
    UNIQUE(activity_id,inbox)
);

CREATE TABLE federation_actors (
 actor TEXT PRIMARY KEY,
 handle TEXT NOT NULL,
 name TEXT,
 avatar TEXT,
 summary TEXT,
 url TEXT,
 followers INTEGER,
 following INTEGER,
 posts INTEGER,
 fetched_at TEXT NOT NULL
);

CREATE TABLE federation_interactions (
 id TEXT PRIMARY KEY,
 actor TEXT NOT NULL,
 object TEXT NOT NULL,
 kind TEXT NOT NULL,
 activity TEXT NOT NULL,
 created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX federation_interactions_unique ON federation_interactions(actor, object, kind);
CREATE INDEX federation_interactions_object ON federation_interactions(object, kind);

CREATE TABLE federation_relations (
  kind        TEXT NOT NULL,
  actor       TEXT NOT NULL,
  inbox       TEXT NOT NULL DEFAULT '',
  follow_id   TEXT NOT NULL DEFAULT '',
  accepted    INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (kind, actor)
);
CREATE INDEX federation_relations_created_idx ON federation_relations (kind, created_at);
