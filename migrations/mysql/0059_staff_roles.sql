-- ============================================================================
-- 0059_staff_roles.sql — Tools → User Roles & Permissions (MySQL twin)
-- ============================================================================
-- See the SQLite file for what each table is for.

CREATE TABLE IF NOT EXISTS staff_roles (
  slug        VARCHAR(60) PRIMARY KEY,
  name        VARCHAR(80) NOT NULL,
  description VARCHAR(300) NOT NULL DEFAULT '',
  base_role   VARCHAR(20) NOT NULL DEFAULT 'Editor',
  color       VARCHAR(20) NOT NULL DEFAULT 'blue',
  grants      MEDIUMTEXT NULL,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS staff_role_assignments (
  user_id     VARCHAR(24) PRIMARY KEY,
  role_slug   VARCHAR(60) NOT NULL,
  assigned_at VARCHAR(32) NOT NULL,
  INDEX staff_role_assignments_role_idx (role_slug)
);

CREATE TABLE IF NOT EXISTS staff_user_overrides (
  user_id    VARCHAR(24) PRIMARY KEY,
  overrides  MEDIUMTEXT NULL,
  note       VARCHAR(500) NOT NULL DEFAULT '',
  updated_at VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS permission_events (
  id         VARCHAR(24) PRIMARY KEY,
  actor_id   VARCHAR(24) NOT NULL DEFAULT '',
  actor_name VARCHAR(191) NOT NULL DEFAULT '',
  action     VARCHAR(40) NOT NULL,
  subject    VARCHAR(191) NOT NULL DEFAULT '',
  detail     VARCHAR(1000) NOT NULL DEFAULT '',
  created_at VARCHAR(32) NOT NULL,
  INDEX permission_events_created_idx (created_at)
);
