-- Table consolidation step 2.11: community_follows + community_blocks
-- → community_relations. Both were (member, member, created_at); `kind`
-- says which ('follow' | 'block'). See docs/table-consolidation.md.
CREATE TABLE community_relations (
  kind        VARCHAR(16) NOT NULL,
  from_id     VARCHAR(24) NOT NULL,
  to_id       VARCHAR(24) NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  PRIMARY KEY (kind, from_id, to_id),
  INDEX community_relations_to_idx (kind, to_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT INTO community_relations (kind, from_id, to_id, created_at)
  SELECT 'follow', follower_id, followed_id, created_at FROM community_follows;
INSERT INTO community_relations (kind, from_id, to_id, created_at)
  SELECT 'block', blocker_id, blocked_id, created_at FROM community_blocks;

DROP TABLE community_follows;
DROP TABLE community_blocks;
