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
  id             TEXT PRIMARY KEY,
  person_id      TEXT NOT NULL,
  app            TEXT NOT NULL,
  status         TEXT NOT NULL DEFAULT 'active',
  sort_order     INTEGER NOT NULL DEFAULT 0,
  -- IMS: the department, and teaching / non-teaching (both filtered on).
  department_id  TEXT,
  kind           TEXT NOT NULL DEFAULT '',
  -- What only the app uses: booking {tint, hours}, properties {agency,
  -- mobile, license, languages}, ims {qualifications, specialisation,
  -- joined_on, public}.
  data           TEXT NOT NULL DEFAULT '{}',
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX people_roles_person_idx ON people_roles (person_id);
CREATE INDEX people_roles_app_idx ON people_roles (app, status, sort_order);
CREATE INDEX people_roles_department_idx ON people_roles (department_id);

-- 1. Every app row gets a person. An unlinked row (or one linked to a
--    person that no longer exists) becomes a person with the row's id;
--    its slug gets the id appended if `people` already uses it.
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN a.slug || '-' || a.id ELSE a.slug END,
         a.name, a.title, COALESCE(a.bio, ''), a.photo, LOWER(a.email), a.phone, '', '',
         'active', 0, a.created_at, a.updated_at
  FROM booking_staff a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE booking_staff SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN a.slug || '-' || a.id ELSE a.slug END,
         a.name, a.title, COALESCE(a.bio, ''), a.photo, LOWER(a.email), a.phone, a.website, '',
         'active', 0, a.created_at, a.updated_at
  FROM property_agents a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE property_agents SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN a.slug || '-' || a.id ELSE a.slug END,
         a.name, a.title, COALESCE(a.bio, ''), a.photo, '', '', a.website, COALESCE(a.links, ''),
         'active', 0, a.created_at, a.updated_at
  FROM podcast_people a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE podcast_people SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN a.slug || '-' || a.id ELSE a.slug END,
         a.name, a.role, COALESCE(a.bio, ''), a.photo, LOWER(a.email), '', '', COALESCE(a.links, ''),
         'active', 0, a.created_at, a.updated_at
  FROM portfolio_team a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE portfolio_team SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN a.slug || '-' || a.id ELSE a.slug END,
         a.name, a.designation, COALESCE(a.bio, ''), a.photo, LOWER(a.email), a.phone, '', '',
         'active', 0, a.created_at, a.updated_at
  FROM ims_staff a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE ims_staff SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);

-- 2. One role per app row, with the old row's id.
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'booking', status, sort_order, NULL, '', json_object('tint', tint, 'hours', COALESCE(hours, '')), created_at, updated_at FROM booking_staff;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'properties', status, sort_order, NULL, '', json_object('agency', agency, 'mobile', mobile, 'license', license, 'languages', languages), created_at, updated_at FROM property_agents;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'podcast', 'active', 0, NULL, '', '{}', created_at, updated_at FROM podcast_people;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'portfolio', status, sort_order, NULL, '', '{}', created_at, updated_at FROM portfolio_team;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'ims', status, sort_order, department_id, kind, json_object('qualifications', qualifications, 'specialisation', specialisation, 'joined_on', joined_on, 'public', public), created_at, updated_at FROM ims_staff;

-- 3. The copies go. Demo-content ledger rows follow the ids.
UPDATE dummy_items SET item_id = 'people_roles:' || SUBSTR(item_id, 15) WHERE kind = 'tool_row' AND item_id LIKE 'booking_staff:%';
UPDATE dummy_items SET item_id = 'people_roles:' || SUBSTR(item_id, 17) WHERE kind = 'tool_row' AND item_id LIKE 'property_agents:%';
UPDATE dummy_items SET item_id = 'people_roles:' || SUBSTR(item_id, 16) WHERE kind = 'tool_row' AND item_id LIKE 'podcast_people:%';
UPDATE dummy_items SET item_id = 'people_roles:' || SUBSTR(item_id, 16) WHERE kind = 'tool_row' AND item_id LIKE 'portfolio_team:%';
UPDATE dummy_items SET item_id = 'people_roles:' || SUBSTR(item_id, 11) WHERE kind = 'tool_row' AND item_id LIKE 'ims_staff:%';
DROP TABLE booking_staff;
DROP TABLE property_agents;
DROP TABLE podcast_people;
DROP TABLE portfolio_team;
DROP TABLE ims_staff;
