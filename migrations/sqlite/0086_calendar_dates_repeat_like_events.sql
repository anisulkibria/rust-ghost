-- 0086_calendar_dates_repeat_like_events.sql — a calendar's own dates get
-- the same "When" as an event: the full repeat rule (every N days / weeks on
-- chosen weekdays / months / years, until a day or N times), days to skip,
-- and a time zone. `recur` / `recur_until` stay, written alongside, so an
-- older reader still understands the plain cases; the rule is the authority.
ALTER TABLE calendar_entries ADD COLUMN recurrence TEXT NOT NULL DEFAULT '';
ALTER TABLE calendar_entries ADD COLUMN exdates TEXT NOT NULL DEFAULT '';
ALTER TABLE calendar_entries ADD COLUMN timezone TEXT NOT NULL DEFAULT '';
