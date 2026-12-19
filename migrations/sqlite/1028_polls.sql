-- polls: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE polls (
  id            VARCHAR(24) PRIMARY KEY,
  name          VARCHAR(191) NOT NULL,
  slug          VARCHAR(80) NOT NULL UNIQUE,
  status        VARCHAR(16) NOT NULL DEFAULT 'draft',
  kind          VARCHAR(16) NOT NULL DEFAULT 'single',
  starts_at     VARCHAR(32) NOT NULL DEFAULT '',
  ends_at       VARCHAR(32) NOT NULL DEFAULT '',
  votes         INTEGER NOT NULL DEFAULT 0,
  last_vote_at  VARCHAR(32) NOT NULL DEFAULT '',
  data          TEXT NOT NULL,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX polls_updated ON polls(updated_at);

CREATE TABLE poll_votes (
  id          VARCHAR(24) PRIMARY KEY,
  poll_id     VARCHAR(24) NOT NULL,
  voter       VARCHAR(64) NOT NULL,
  member_id   VARCHAR(24) NOT NULL DEFAULT '',
  net         VARCHAR(64) NOT NULL DEFAULT '',
  answer      VARCHAR(2000) NOT NULL DEFAULT '',
  page        VARCHAR(191) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL
);
CREATE INDEX poll_votes_voter ON poll_votes(poll_id, voter);
CREATE INDEX poll_votes_net ON poll_votes(poll_id, net);
CREATE INDEX poll_votes_time ON poll_votes(poll_id, created_at);

CREATE TABLE poll_picks (
  vote_id   VARCHAR(24) NOT NULL,
  poll_id   VARCHAR(24) NOT NULL,
  choice    VARCHAR(16) NOT NULL,
  position  INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX poll_picks_poll ON poll_picks(poll_id, choice);
CREATE INDEX poll_picks_vote ON poll_picks(vote_id);
