-- ============================================================================
-- 0074_polls.sql — Tools → Polls
-- ============================================================================
--
-- polls        one row per poll. The question, answers and every setting
--              are one JSON document in `data`, read and made safe by
--              `vuuut_core::polls::{parse, normalise}`. `kind`, `starts_at`,
--              `ends_at` and `votes` are copies kept so the list can sort and
--              count without parsing JSON.
--                status   draft (shows nowhere) | active | closed (stopped by
--                         hand; shows what "after it ends" says)
--                starts_at / ends_at  UTC 'YYYY-MM-DD HH:MM:SS', '' = none
-- poll_votes   one row per ballot: who (a hash — of the member's id, or of
--              a random browser cookie — never the address or the cookie
--              itself), the network hash used for "one vote per network",
--              any written answer, and the page it came from.
-- poll_picks   one row per answer chosen on a ballot (a ranking keeps each
--              answer's position), so results are a GROUP BY.
--
-- Posts and pages keep only a placeholder naming the poll
-- (<div class="kg-card kg-poll-card" data-poll="…">).

CREATE TABLE IF NOT EXISTS polls (
  id            VARCHAR(24) PRIMARY KEY,
  name          VARCHAR(191) NOT NULL,
  slug          VARCHAR(80) NOT NULL UNIQUE,
  status        VARCHAR(16) NOT NULL DEFAULT 'draft',
  kind          VARCHAR(16) NOT NULL DEFAULT 'single',
  starts_at     VARCHAR(32) NOT NULL DEFAULT '',
  ends_at       VARCHAR(32) NOT NULL DEFAULT '',
  votes         BIGINT NOT NULL DEFAULT 0,
  last_vote_at  VARCHAR(32) NOT NULL DEFAULT '',
  data          MEDIUMTEXT NOT NULL,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL,
  INDEX polls_updated (updated_at)
);

CREATE TABLE IF NOT EXISTS poll_votes (
  id          VARCHAR(24) PRIMARY KEY,
  poll_id     VARCHAR(24) NOT NULL,
  voter       VARCHAR(64) NOT NULL,
  member_id   VARCHAR(24) NOT NULL DEFAULT '',
  net         VARCHAR(64) NOT NULL DEFAULT '',
  answer      VARCHAR(2000) NOT NULL DEFAULT '',
  page        VARCHAR(191) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL,
  INDEX poll_votes_voter (poll_id, voter),
  INDEX poll_votes_net (poll_id, net),
  INDEX poll_votes_time (poll_id, created_at)
);

CREATE TABLE IF NOT EXISTS poll_picks (
  vote_id   VARCHAR(24) NOT NULL,
  poll_id   VARCHAR(24) NOT NULL,
  choice    VARCHAR(16) NOT NULL,
  position  BIGINT NOT NULL DEFAULT 0,
  INDEX poll_picks_poll (poll_id, choice),
  INDEX poll_picks_vote (vote_id)
);
