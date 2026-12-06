-- ============================================================================
-- 0067_mega_menus.sql — Tools → Navigations & Menus → Mega menus
-- ============================================================================
--
-- The MySQL twin of migrations/sqlite/0067_mega_menus.sql; see there.

CREATE TABLE IF NOT EXISTS mega_menus (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  items       BIGINT NOT NULL DEFAULT 0,
  data        MEDIUMTEXT NOT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL,
  INDEX mega_menus_updated (updated_at)
);

INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'site','mega_menu_primary','','string',UTC_TIMESTAMP(),UTC_TIMESTAMP());
