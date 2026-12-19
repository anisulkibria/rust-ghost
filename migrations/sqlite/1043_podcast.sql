-- podcast: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE podcast_shows (
  id               TEXT PRIMARY KEY,
  slug             TEXT NOT NULL UNIQUE,
  title            TEXT NOT NULL,
  subtitle         TEXT NOT NULL DEFAULT '',
  description      TEXT NOT NULL DEFAULT '',
  artwork          TEXT NOT NULL DEFAULT '',
  banner           TEXT NOT NULL DEFAULT '',
  author           TEXT NOT NULL DEFAULT '',
  owner_name       TEXT NOT NULL DEFAULT '',
  owner_email      TEXT NOT NULL DEFAULT '',
  category         TEXT NOT NULL DEFAULT '',
  category2        TEXT NOT NULL DEFAULT '',
  language         TEXT NOT NULL DEFAULT 'en',
  explicit         INTEGER NOT NULL DEFAULT 0,
  show_type        TEXT NOT NULL DEFAULT 'episodic',
  copyright        TEXT NOT NULL DEFAULT '',
  links            TEXT NOT NULL DEFAULT '',
  funding_url      TEXT NOT NULL DEFAULT '',
  funding_label    TEXT NOT NULL DEFAULT '',
  guid             TEXT NOT NULL DEFAULT '',
  locked           INTEGER NOT NULL DEFAULT 0,
  complete         INTEGER NOT NULL DEFAULT 0,
  new_feed_url     TEXT NOT NULL DEFAULT '',
  tint             TEXT NOT NULL DEFAULT 'purple',
  status           TEXT NOT NULL DEFAULT 'active',
  sort_order       INTEGER NOT NULL DEFAULT 0,
  seo_title        TEXT NOT NULL DEFAULT '',
  seo_description  TEXT NOT NULL DEFAULT '',
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL
);

CREATE TABLE podcast_episodes (
  id               TEXT PRIMARY KEY,
  show_id          TEXT NOT NULL,
  slug             TEXT NOT NULL,
  title            TEXT NOT NULL,
  summary          TEXT NOT NULL DEFAULT '',
  notes            TEXT NOT NULL DEFAULT '',
  notes_lexical    TEXT NOT NULL DEFAULT '',
  notes_html       TEXT NOT NULL DEFAULT '',
  audio_url        TEXT NOT NULL DEFAULT '',
  audio_type       TEXT NOT NULL DEFAULT 'audio/mpeg',
  audio_bytes      INTEGER NOT NULL DEFAULT 0,
  duration         INTEGER NOT NULL DEFAULT 0,
  video_url        TEXT NOT NULL DEFAULT '',
  artwork          TEXT NOT NULL DEFAULT '',
  season           INTEGER NOT NULL DEFAULT 0,
  number           INTEGER NOT NULL DEFAULT 0,
  episode_type     TEXT NOT NULL DEFAULT 'full',
  explicit         INTEGER NOT NULL DEFAULT 0,
  access           TEXT NOT NULL DEFAULT 'public',
  status           TEXT NOT NULL DEFAULT 'draft',
  published_at     TEXT,
  transcript       TEXT NOT NULL DEFAULT '',
  chapters         TEXT NOT NULL DEFAULT '',
  guid             TEXT NOT NULL DEFAULT '',
  featured         INTEGER NOT NULL DEFAULT 0,
  downloads        INTEGER NOT NULL DEFAULT 0,
  seo_title        TEXT NOT NULL DEFAULT '',
  seo_description  TEXT NOT NULL DEFAULT '',
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL,
  UNIQUE (show_id, slug)
);
CREATE INDEX podcast_episodes_show_idx ON podcast_episodes (show_id, status, published_at);

CREATE TABLE podcast_credits (
  owner_kind  TEXT NOT NULL,
  owner_id    TEXT NOT NULL,
  person_id   TEXT NOT NULL,
  role        TEXT NOT NULL DEFAULT 'guest',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (owner_kind, owner_id, person_id)
);
CREATE INDEX podcast_credits_person_idx ON podcast_credits (person_id);

CREATE TABLE podcast_sponsors (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  tagline     TEXT NOT NULL DEFAULT '',
  url         TEXT NOT NULL DEFAULT '',
  logo        TEXT NOT NULL DEFAULT '',
  promo_code  TEXT NOT NULL DEFAULT '',
  active      INTEGER NOT NULL DEFAULT 1,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE podcast_episode_sponsors (
  episode_id  TEXT NOT NULL,
  sponsor_id  TEXT NOT NULL,
  PRIMARY KEY (episode_id, sponsor_id)
);

CREATE TABLE podcast_downloads (
  id          TEXT PRIMARY KEY,
  episode_id  TEXT NOT NULL,
  show_id     TEXT NOT NULL,
  day         TEXT NOT NULL,
  listener    TEXT NOT NULL,
  app         TEXT NOT NULL DEFAULT 'Other',
  country     TEXT NOT NULL DEFAULT '',
  source      TEXT NOT NULL DEFAULT 'feed',
  created_at  TEXT NOT NULL,
  UNIQUE (episode_id, day, listener)
);
CREATE INDEX podcast_downloads_day_idx ON podcast_downloads (day, show_id);

CREATE TABLE podcast_requests (
  id          TEXT PRIMARY KEY,
  show_id     TEXT,
  kind        TEXT NOT NULL DEFAULT 'question',
  name        TEXT NOT NULL,
  email       TEXT NOT NULL,
  topic       TEXT NOT NULL DEFAULT '',
  message     TEXT NOT NULL DEFAULT '',
  link        TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'new',
  note        TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX podcast_requests_status_idx ON podcast_requests (status, created_at);
