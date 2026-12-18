-- Table consolidation step 2.17 (docs/table-consolidation.md).
--
-- `people` becomes the only profile. booking_staff, ims_staff,
-- podcast_people, portfolio_team and property_agents each kept a copy of the
-- person's profile (name, slug, title, bio, photo, email, phone, website,
-- links), kept in step by repos/people.rs ("mirror"). They become rows of
-- people_roles: what only the app knows, linked by person_id. Each role keeps
-- its old app row's id, so booking_bookings.staff_id, ims_*.teacher_id,
-- properties.agent_id, podcast_credits.person_id ... keep working.
--
-- Where the copy and `people` differ, `people` wins (it was the source the
-- mirror copied from). App rows never linked to a person get one first.
-- App-only fields that nothing filters on go in `data` (JSON).

CREATE TABLE people_roles (
  id             VARCHAR(24) PRIMARY KEY,
  person_id      VARCHAR(24) NOT NULL,
  app            VARCHAR(16) NOT NULL,
  status         VARCHAR(20) NOT NULL DEFAULT 'active',
  sort_order     BIGINT NOT NULL DEFAULT 0,
  -- IMS: the department, and teaching / non-teaching (both filtered on).
  department_id  VARCHAR(24) NULL,
  kind           VARCHAR(20) NOT NULL DEFAULT '',
  -- What only the app uses: booking {tint, hours}, properties {agency,
  -- mobile, license, languages}, ims {qualifications, specialisation,
  -- joined_on, public}.
  data           MEDIUMTEXT NULL,
  created_at     VARCHAR(32) NOT NULL,
  updated_at     VARCHAR(32) NOT NULL,
  INDEX people_roles_person_idx (person_id),
  INDEX people_roles_app_idx (app, status, sort_order),
  INDEX people_roles_department_idx (department_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- 1. Every app row gets a person. An unlinked row (or one linked to a
--    person that no longer exists) becomes a person with the row's id;
--    its slug gets the id appended if `people` already uses it.
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN CONCAT(a.slug, '-', a.id) ELSE a.slug END,
         a.name, a.title, LEFT(COALESCE(a.bio, ''), 5000), a.photo, LOWER(a.email), a.phone, '', '',
         'active', 0, a.created_at, a.updated_at
  FROM booking_staff a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE booking_staff SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN CONCAT(a.slug, '-', a.id) ELSE a.slug END,
         a.name, a.title, LEFT(COALESCE(a.bio, ''), 5000), a.photo, LOWER(a.email), a.phone, a.website, '',
         'active', 0, a.created_at, a.updated_at
  FROM property_agents a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE property_agents SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN CONCAT(a.slug, '-', a.id) ELSE a.slug END,
         a.name, a.title, LEFT(COALESCE(a.bio, ''), 5000), a.photo, '', '', a.website, LEFT(COALESCE(a.links, ''), 2000),
         'active', 0, a.created_at, a.updated_at
  FROM podcast_people a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE podcast_people SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN CONCAT(a.slug, '-', a.id) ELSE a.slug END,
         a.name, a.role, LEFT(COALESCE(a.bio, ''), 5000), a.photo, LOWER(a.email), '', '', LEFT(COALESCE(a.links, ''), 2000),
         'active', 0, a.created_at, a.updated_at
  FROM portfolio_team a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE portfolio_team SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN CONCAT(a.slug, '-', a.id) ELSE a.slug END,
         a.name, a.designation, LEFT(COALESCE(a.bio, ''), 5000), a.photo, LOWER(a.email), a.phone, '', '',
         'active', 0, a.created_at, a.updated_at
  FROM ims_staff a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE ims_staff SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);

-- 2. One role per app row, with the old row's id.
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'booking', status, sort_order, NULL, '', JSON_OBJECT('tint', tint, 'hours', COALESCE(hours, '')), created_at, updated_at FROM booking_staff;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'properties', status, sort_order, NULL, '', JSON_OBJECT('agency', agency, 'mobile', mobile, 'license', license, 'languages', languages), created_at, updated_at FROM property_agents;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'podcast', 'active', 0, NULL, '', '{}', created_at, updated_at FROM podcast_people;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'portfolio', status, sort_order, NULL, '', '{}', created_at, updated_at FROM portfolio_team;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'ims', status, sort_order, department_id, kind, JSON_OBJECT('qualifications', qualifications, 'specialisation', specialisation, 'joined_on', joined_on, 'public', public), created_at, updated_at FROM ims_staff;

-- 3. The copies go. Demo-content ledger rows follow the ids.
UPDATE dummy_items SET item_id = CONCAT('people_roles:', SUBSTR(item_id, 15)) WHERE kind = 'tool_row' AND item_id LIKE 'booking_staff:%';
UPDATE dummy_items SET item_id = CONCAT('people_roles:', SUBSTR(item_id, 17)) WHERE kind = 'tool_row' AND item_id LIKE 'property_agents:%';
UPDATE dummy_items SET item_id = CONCAT('people_roles:', SUBSTR(item_id, 16)) WHERE kind = 'tool_row' AND item_id LIKE 'podcast_people:%';
UPDATE dummy_items SET item_id = CONCAT('people_roles:', SUBSTR(item_id, 16)) WHERE kind = 'tool_row' AND item_id LIKE 'portfolio_team:%';
UPDATE dummy_items SET item_id = CONCAT('people_roles:', SUBSTR(item_id, 11)) WHERE kind = 'tool_row' AND item_id LIKE 'ims_staff:%';
DROP TABLE booking_staff;
DROP TABLE property_agents;
DROP TABLE podcast_people;
DROP TABLE portfolio_team;
DROP TABLE ims_staff;
