-- content: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE posts (
    id TEXT PRIMARY KEY NOT NULL,
    uuid TEXT(36),
    title TEXT,
    slug TEXT NOT NULL,
    mobiledoc TEXT,
    lexical TEXT,
    html TEXT,
    comment_id TEXT(50),
    plaintext TEXT,
    feature_image TEXT(2000),
    featured INTEGER NOT NULL DEFAULT 0,
    type TEXT(50) NOT NULL DEFAULT 'post',
    status TEXT(50) NOT NULL DEFAULT 'draft',
    locale TEXT(6),
    visibility TEXT(50) NOT NULL DEFAULT 'public',
    email_recipient_filter TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT,
    published_at TEXT,
    published_by TEXT(24),
    custom_excerpt TEXT(2000),
    auto_excerpt TEXT(500),
    reading_time INTEGER UNSIGNED,
    codeinjection_head TEXT,
    codeinjection_foot TEXT,
    custom_template TEXT(100),
    canonical_url TEXT(2000),
    newsletter_id TEXT(24) REFERENCES newsletters(id),
    show_title_and_feature_image INTEGER NOT NULL DEFAULT 1
, markdown TEXT, newsletter_audience_filter TEXT, newsletter_include_preview INTEGER NOT NULL DEFAULT 0, translation_group TEXT(24), custom_fields TEXT);
CREATE INDEX posts_uuid_idx ON posts (uuid);
CREATE INDEX posts_published_at_idx ON posts (published_at);
CREATE INDEX posts_updated_at_idx ON posts (updated_at);
CREATE INDEX posts_type_status_idx ON posts (type, status, updated_at);
CREATE UNIQUE INDEX posts_slug_type_unique ON posts (slug, type);
CREATE INDEX posts_translation_group_idx ON posts (translation_group);
CREATE INDEX posts_locale_idx ON posts (locale);

CREATE TABLE posts_meta (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL UNIQUE REFERENCES posts(id) ON DELETE CASCADE,
    og_image TEXT(2000),
    og_title TEXT(300),
    og_description TEXT(500),
    twitter_image TEXT(2000),
    twitter_title TEXT(300),
    twitter_description TEXT(500),
    meta_title TEXT(300),
    meta_description TEXT(500),
    email_subject TEXT(300),
    email_only INTEGER NOT NULL DEFAULT 0,
    email_preview TEXT(300),
    frontmatter TEXT,
    feature_image_alt TEXT(2000),
    feature_image_caption TEXT
);

CREATE TABLE tags (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL,
    slug TEXT(191) NOT NULL UNIQUE,
    description TEXT(500),
    feature_image TEXT(2000),
    parent_id TEXT(24),
    visibility TEXT(50) NOT NULL DEFAULT 'public',
    og_image TEXT(2000),
    og_title TEXT(300),
    og_description TEXT(500),
    twitter_image TEXT(2000),
    twitter_title TEXT(300),
    twitter_description TEXT(500),
    meta_title TEXT(300),
    meta_description TEXT(500),
    codeinjection_head TEXT,
    codeinjection_foot TEXT,
    canonical_url TEXT(2000),
    accent_color TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
, locale TEXT(6));

CREATE TABLE posts_tags (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    tag_id TEXT(24) NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0
);
CREATE INDEX posts_tags_post_id_tag_id_idx ON posts_tags (post_id, tag_id);

CREATE TABLE posts_authors (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    author_id TEXT(24) NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0
);
CREATE INDEX posts_authors_post_id_author_id_idx ON posts_authors (post_id, author_id);

CREATE TABLE snippets (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL UNIQUE,
    mobiledoc TEXT NOT NULL,
    lexical TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE custom_theme_settings (
    id TEXT PRIMARY KEY NOT NULL,
    theme TEXT(191) NOT NULL,
    key TEXT(191) NOT NULL,
    value TEXT
);
CREATE UNIQUE INDEX custom_theme_settings_theme_key_unique ON custom_theme_settings (theme, key);

CREATE TABLE mobiledoc_revisions (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL,
    mobiledoc TEXT,
    created_at_ts BIGINT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX mobiledoc_revisions_post_idx ON mobiledoc_revisions (post_id);

CREATE TABLE post_revisions (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL,
    lexical TEXT,
    created_at_ts BIGINT NOT NULL,
    created_at TEXT NOT NULL,
    author_id TEXT(24) REFERENCES users(id),
    reason TEXT(50),
    feature_image TEXT(2000),
    feature_image_caption TEXT
, snapshot TEXT);
CREATE INDEX post_revisions_post_idx ON post_revisions (post_id);

CREATE TABLE milestones (
    id TEXT PRIMARY KEY NOT NULL,
    type TEXT(50) NOT NULL,
    value TEXT(191) NOT NULL,
    unit TEXT(50) NOT NULL,
    reached_at TEXT NOT NULL
);

CREATE TABLE saved_views (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    resource TEXT NOT NULL,
    name TEXT NOT NULL,
    filter TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE(user_id, resource, name)
);

CREATE TABLE export_requests (
    id TEXT PRIMARY KEY NOT NULL,
    -- The component map as submitted, e.g. {"content":true,"media":false}.
    components TEXT NOT NULL,
    requested_by TEXT(24) REFERENCES users(id) ON DELETE SET NULL,
    -- pending | running | finished | failed
    status TEXT(50) NOT NULL DEFAULT 'pending',
    -- Name of the archive under content/exports/, once there is one.
    filename TEXT(191),
    size_bytes BIGINT,
    error TEXT(2000),
    created_at TEXT NOT NULL,
    started_at TEXT,
    finished_at TEXT
);
CREATE INDEX export_requests_status_index ON export_requests (status);
CREATE INDEX export_requests_requested_by_index ON export_requests (requested_by);

CREATE TABLE announcements (
  id          VARCHAR(24) PRIMARY KEY,
  title       VARCHAR(191) NOT NULL,
  content     TEXT NOT NULL,
  background  VARCHAR(16) NOT NULL DEFAULT 'dark',
  visibility  VARCHAR(191) NOT NULL DEFAULT '[]',
  starts_at   VARCHAR(32),
  ends_at     VARCHAR(32),
  status      VARCHAR(16) NOT NULL DEFAULT 'on',
  priority    BIGINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);
CREATE INDEX announcements_status ON announcements (status);
