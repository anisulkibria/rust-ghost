-- ============================================================================
-- 0075_ims_weekend.sql — Apps → Institute: the school week
-- ============================================================================
--
-- ims_weekend  the weekly days off, Monday = 1 … Sunday = 7, comma-separated
--              ("6,7" Saturday and Sunday; "5,6" Friday and Saturday; "none"
--              for a seven-day week). Read by `vuuut_core::ims::parse_weekend`;
--              the timetable, registers, portal and sample data follow it.
--              The default keeps the behaviour from before the setting.

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'ims','ims_weekend','6,7','string',datetime('now'),datetime('now'));
