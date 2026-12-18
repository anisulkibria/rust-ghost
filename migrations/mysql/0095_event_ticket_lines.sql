-- Table consolidation step 2.5 (docs/table-consolidation.md).
--
-- `lines` is a reserved word in MySQL, so the events repo couldn't read or
-- write registrations there. The column keeps its meaning (JSON: what each
-- registration bought, per ticket type) under a name MySQL accepts.
ALTER TABLE event_registrations RENAME COLUMN `lines` TO ticket_lines;
