-- ============================================================================
-- 0080_people.sql — Tools → Team & People
-- ============================================================================
--
-- The MySQL twin of sqlite/0080; the column notes are there. Five apps kept
-- their own people (Booking staff, Real Estate agents, podcast hosts and
-- guests, the portfolio team, Institute staff). The profile now lives once
-- in `people`; each app row links to it with person_id and keeps its own
-- columns as a copy the person's saves refresh.
--
-- Text read back is VARCHAR (the Any driver reads no TEXT): a bio is capped
-- at 5,000 characters and the links at 2,000.

CREATE TABLE IF NOT EXISTS people (
  id          VARCHAR(24) PRIMARY KEY,
  slug        VARCHAR(191) NOT NULL UNIQUE,
  name        VARCHAR(191) NOT NULL,
  title       VARCHAR(160) NOT NULL DEFAULT '',
  bio         VARCHAR(5000) NOT NULL DEFAULT '',
  photo       VARCHAR(500) NOT NULL DEFAULT '',
  email       VARCHAR(191) NOT NULL DEFAULT '',
  phone       VARCHAR(40) NOT NULL DEFAULT '',
  website     VARCHAR(500) NOT NULL DEFAULT '',
  links       VARCHAR(2000) NOT NULL DEFAULT '',
  status      VARCHAR(20) NOT NULL DEFAULT 'active',
  sort_order  INT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE INDEX people_status_idx ON people(status, sort_order);

ALTER TABLE booking_staff ADD COLUMN person_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE property_agents ADD COLUMN person_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE podcast_people ADD COLUMN person_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE portfolio_team ADD COLUMN person_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE ims_staff ADD COLUMN person_id VARCHAR(24) NOT NULL DEFAULT '';

INSERT IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, designation, LEFT(COALESCE(bio, ''), 5000), photo, email, phone, '', '', 'active', sort_order, created_at, updated_at FROM ims_staff;
INSERT IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, title, LEFT(COALESCE(bio, ''), 5000), photo, email, phone, '', '', 'active', sort_order, created_at, updated_at FROM booking_staff;
INSERT IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, title, LEFT(COALESCE(bio, ''), 5000), photo, email, phone, website, '', 'active', sort_order, created_at, updated_at FROM property_agents;
INSERT IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, role, LEFT(COALESCE(bio, ''), 5000), photo, email, '', '', LEFT(COALESCE(links, ''), 2000), 'active', sort_order, created_at, updated_at FROM portfolio_team;
INSERT IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, LEFT(title, 160), LEFT(COALESCE(bio, ''), 5000), photo, '', '', website, LEFT(COALESCE(links, ''), 2000), 'active', 0, created_at, updated_at FROM podcast_people;

UPDATE ims_staff SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = ims_staff.id), (SELECT p.id FROM people p WHERE p.slug = ims_staff.slug), '');
UPDATE booking_staff SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = booking_staff.id), (SELECT p.id FROM people p WHERE p.slug = booking_staff.slug), '');
UPDATE property_agents SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = property_agents.id), (SELECT p.id FROM people p WHERE p.slug = property_agents.slug), '');
UPDATE portfolio_team SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = portfolio_team.id), (SELECT p.id FROM people p WHERE p.slug = portfolio_team.slug), '');
UPDATE podcast_people SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = podcast_people.id), (SELECT p.id FROM people p WHERE p.slug = podcast_people.slug), '');

CREATE INDEX booking_staff_person_idx ON booking_staff(person_id);
CREATE INDEX property_agents_person_idx ON property_agents(person_id);
CREATE INDEX podcast_people_person_idx ON podcast_people(person_id);
CREATE INDEX portfolio_team_person_idx ON portfolio_team(person_id);
CREATE INDEX ims_staff_person_idx ON ims_staff(person_id);
