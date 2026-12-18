-- 0084_calendars_everywhere.sql — Calendars & Schedules for every app.
-- The MySQL twin of sqlite/0084; the notes are there.
INSERT INTO calendars (id, name, slug, description, tint, public, sort_order, created_at, updated_at)
SELECT e.id, e.name,
       CASE WHEN EXISTS (SELECT 1 FROM calendars c WHERE c.slug = e.slug) THEN CONCAT(e.slug, '-events') ELSE e.slug END,
       e.description, e.tint, e.public, e.sort_order, e.created_at, e.updated_at
FROM event_calendars e
WHERE NOT EXISTS (SELECT 1 FROM calendars c WHERE c.id = e.id);

DROP TABLE IF EXISTS event_calendars;

ALTER TABLE booking_bookings ADD COLUMN calendar_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE booking_services ADD COLUMN calendar_id VARCHAR(24) NOT NULL DEFAULT '';
CREATE INDEX booking_bookings_calendar_idx ON booking_bookings (calendar_id, starts_at);
