-- 0086_calendar_dates_repeat_like_events.sql — the MySQL twin of
-- sqlite/0086; the notes are there.
ALTER TABLE calendar_entries ADD COLUMN recurrence VARCHAR(500) NOT NULL DEFAULT '';
ALTER TABLE calendar_entries ADD COLUMN exdates VARCHAR(6000) NOT NULL DEFAULT '';
ALTER TABLE calendar_entries ADD COLUMN timezone VARCHAR(64) NOT NULL DEFAULT '';
