-- ============================================================================
-- 0059_staff_roles.sql — Tools → User Roles & Permissions
-- ============================================================================
--
-- What User Role Editor, Members and PublishPress Capabilities add to a
-- site's fixed roles. The built-in roles' grants stay in the `permissions`
-- setting (0018); this adds the rest. Rules: `vuuut_core::permissions`.
--
-- `staff_roles` — a custom role: "Shop manager", "SEO editor"…
--   slug        unique, never a built-in role's name
--   base_role   Administrator | Editor | Author | Contributor — the built-in
--               role its holders keep in `roles_users`, which decides
--               everything this module does not (staff management, the
--               Admin API). The custom role decides tools, settings and
--               content.
--   grants      JSON, the same shape as one role in the `permissions` setting
--
-- `staff_role_assignments` — who holds a custom role. Ignored (the person
--   falls back to their built-in role) whenever their built-in role is no
--   longer the custom role's base — e.g. changed under Settings → Staff —
--   so a stale assignment can never widen anything.
--
-- `staff_user_overrides` — per-person exceptions on top of their role:
--   JSON {"tools":{key:access}, "settings":{…}, "posts", "pages", "tags"}.
--
-- `permission_events` — who changed what, when.

CREATE TABLE IF NOT EXISTS staff_roles (
  slug        TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  base_role   TEXT NOT NULL DEFAULT 'Editor',
  color       TEXT NOT NULL DEFAULT 'blue',
  grants      TEXT,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS staff_role_assignments (
  user_id     TEXT PRIMARY KEY,
  role_slug   TEXT NOT NULL,
  assigned_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS staff_role_assignments_role_idx ON staff_role_assignments (role_slug);

CREATE TABLE IF NOT EXISTS staff_user_overrides (
  user_id    TEXT PRIMARY KEY,
  overrides  TEXT,
  note       TEXT NOT NULL DEFAULT '',
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS permission_events (
  id         TEXT PRIMARY KEY,
  actor_id   TEXT NOT NULL DEFAULT '',
  actor_name TEXT NOT NULL DEFAULT '',
  action     TEXT NOT NULL,
  subject    TEXT NOT NULL DEFAULT '',
  detail     TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS permission_events_created_idx ON permission_events (created_at);
