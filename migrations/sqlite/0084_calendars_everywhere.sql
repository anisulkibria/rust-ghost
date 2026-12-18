-- ============================================================================
-- 0084_calendars_everywhere.sql — Tools → Calendars & Schedules for every app
-- ============================================================================
--
-- Like tags: a calendar is made in the tool or from an app's editor, and an
-- app's entry is filed in one. What is filed in a calendar shows on it.
--
-- * The Events app kept calendars of its own (`event_calendars`) to file
--   events in. They move into `calendars`, keeping their ids, so
--   `events.calendar_id` still points at them. A slug the tool already uses
--   gets `-events` added. The old table is dropped.
-- * A booking is filed in a calendar (`booking_bookings.calendar_id`, '' =
--   none), and a service names the calendar its bookings go in by default
--   (`booking_services.calendar_id`). Only the service and the time show on
--   a calendar, never the customer.
INSERT INTO calendars (id, name, slug, description, tint, public, sort_order, created_at, updated_at)
SELECT e.id, e.name,
       CASE WHEN EXISTS (SELECT 1 FROM calendars c WHERE c.slug = e.slug) THEN e.slug || '-events' ELSE e.slug END,
       e.description, e.tint, e.public, e.sort_order, e.created_at, e.updated_at
FROM event_calendars e
WHERE NOT EXISTS (SELECT 1 FROM calendars c WHERE c.id = e.id);

DROP TABLE IF EXISTS event_calendars;

ALTER TABLE booking_bookings ADD COLUMN calendar_id TEXT NOT NULL DEFAULT '';
ALTER TABLE booking_services ADD COLUMN calendar_id TEXT NOT NULL DEFAULT '';
CREATE INDEX IF NOT EXISTS booking_bookings_calendar_idx ON booking_bookings (calendar_id, starts_at);
