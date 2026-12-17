-- ============================================================================
-- 0080_people.sql — Tools → Team & People
-- ============================================================================
--
-- Five apps each kept their own list of people: Booking's staff, Real
-- Estate's agents, the podcast's hosts and guests, the portfolio's team and
-- the Institute's staff. One person — the dentist who also writes for the
-- blog, the agent who hosts the podcast — had to be typed in up to five
-- times. Team & People now holds the profile once, and each app keeps only
-- what is its own (Booking's hours, an agent's licence, a teacher's
-- department).
--
-- people             the profile, the one place it is edited.
--                      title   the job title shown with the name
--                      links   one https:// address per line
--                      status  active | hidden (hidden: kept, not shown)
--
-- booking_staff, property_agents, podcast_people, portfolio_team, ims_staff
--   gain person_id. Their name, slug, title, bio, photo, email, phone,
--   website and links columns stay, as a copy the person's every save
--   refreshes, so every page and theme that reads them keeps working.
--
-- Each existing row becomes a person with the same id. Two rows with the
-- same slug in different apps (the same name) become one person: the first
-- copied wins, in the order Institute, Booking, Real Estate, Portfolio,
-- Podcast.

CREATE TABLE IF NOT EXISTS people (
  id          TEXT PRIMARY KEY,
  slug        TEXT NOT NULL UNIQUE,
  name        TEXT NOT NULL,
  title       TEXT NOT NULL DEFAULT '',
  bio         TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  website     TEXT NOT NULL DEFAULT '',
  links       TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'active',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS people_status_idx ON people(status, sort_order);

ALTER TABLE booking_staff ADD COLUMN person_id TEXT NOT NULL DEFAULT '';
ALTER TABLE property_agents ADD COLUMN person_id TEXT NOT NULL DEFAULT '';
ALTER TABLE podcast_people ADD COLUMN person_id TEXT NOT NULL DEFAULT '';
ALTER TABLE portfolio_team ADD COLUMN person_id TEXT NOT NULL DEFAULT '';
ALTER TABLE ims_staff ADD COLUMN person_id TEXT NOT NULL DEFAULT '';

INSERT OR IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, designation, COALESCE(bio, ''), photo, email, phone, '', '', 'active', sort_order, created_at, updated_at FROM ims_staff;
INSERT OR IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, title, COALESCE(bio, ''), photo, email, phone, '', '', 'active', sort_order, created_at, updated_at FROM booking_staff;
INSERT OR IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, title, COALESCE(bio, ''), photo, email, phone, website, '', 'active', sort_order, created_at, updated_at FROM property_agents;
INSERT OR IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, role, COALESCE(bio, ''), photo, email, '', '', COALESCE(links, ''), 'active', sort_order, created_at, updated_at FROM portfolio_team;
INSERT OR IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, title, COALESCE(bio, ''), photo, '', '', website, COALESCE(links, ''), 'active', 0, created_at, updated_at FROM podcast_people;

UPDATE ims_staff SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = ims_staff.id), (SELECT p.id FROM people p WHERE p.slug = ims_staff.slug), '');
UPDATE booking_staff SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = booking_staff.id), (SELECT p.id FROM people p WHERE p.slug = booking_staff.slug), '');
UPDATE property_agents SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = property_agents.id), (SELECT p.id FROM people p WHERE p.slug = property_agents.slug), '');
UPDATE portfolio_team SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = portfolio_team.id), (SELECT p.id FROM people p WHERE p.slug = portfolio_team.slug), '');
UPDATE podcast_people SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = podcast_people.id), (SELECT p.id FROM people p WHERE p.slug = podcast_people.slug), '');

CREATE INDEX IF NOT EXISTS booking_staff_person_idx ON booking_staff(person_id);
CREATE INDEX IF NOT EXISTS property_agents_person_idx ON property_agents(person_id);
CREATE INDEX IF NOT EXISTS podcast_people_person_idx ON podcast_people(person_id);
CREATE INDEX IF NOT EXISTS portfolio_team_person_idx ON portfolio_team(person_id);
CREATE INDEX IF NOT EXISTS ims_staff_person_idx ON ims_staff(person_id);
