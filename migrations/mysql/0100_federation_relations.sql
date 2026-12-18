-- Table consolidation step 2.12: federation_followers, federation_following
-- and federation_blocks → federation_relations. All three key on the remote
-- `actor`; `kind` says which list a row is on:
--   'follower'  somebody follows this site     (inbox, follow_id)
--   'following' this site follows somebody      (inbox, follow_id, accepted)
--   'block'     this site blocked somebody
-- See docs/table-consolidation.md.
CREATE TABLE federation_relations (
  `kind`        VARCHAR(16) NOT NULL,
  `actor`       VARCHAR(191) NOT NULL,
  `inbox`       VARCHAR(1000) NOT NULL DEFAULT '',
  `follow_id`   VARCHAR(1000) NOT NULL DEFAULT '',
  `accepted`    SMALLINT NOT NULL DEFAULT 0,
  `created_at`  VARCHAR(32) NOT NULL,
  PRIMARY KEY (`kind`, `actor`),
  INDEX federation_relations_created_idx (`kind`, `created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT INTO federation_relations (kind, actor, inbox, follow_id, accepted, created_at)
  SELECT 'follower', actor, inbox, follow_id, 1, created_at FROM federation_followers;
INSERT INTO federation_relations (kind, actor, inbox, follow_id, accepted, created_at)
  SELECT 'following', actor, inbox, follow_id, accepted, created_at FROM federation_following;
INSERT INTO federation_relations (kind, actor, created_at)
  SELECT 'block', actor, created_at FROM federation_blocks;

DROP TABLE federation_followers;
DROP TABLE federation_following;
DROP TABLE federation_blocks;
