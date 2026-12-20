-- Demo content batch labels: a tool sample's batch is `tool:<key>`, and keys
-- such as `events-university` and `notices-university` are longer than the
-- 20 characters MySQL allowed. SQLite's TEXT has no length, so nothing
-- changes here; the file exists so both engines share one ledger.
SELECT 1;
