-- Table consolidation step 2.6 (docs/table-consolidation.md).
--
-- The institute's grade scale is configuration (a handful of rows edited
-- as one list on the IMS settings screen), so it moves from the
-- `ims_grades` table to one `site_settings` row, `ims_grade_scale`: a JSON
-- array of {letter, min_percent, point, remark}, highest first. No row (or
-- an empty array) still means "the default scale for this kind of
-- institute". Marks store scores, never grade ids, so nothing pointed at
-- the old rows.
INSERT INTO site_settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'ims', 'ims_grade_scale',
       json_group_array(json_object('letter', letter, 'min_percent', min_percent, 'point', point, 'remark', remark)),
       'array', datetime('now'), datetime('now')
FROM (SELECT letter, min_percent, point, remark FROM ims_grades ORDER BY min_percent DESC)
HAVING COUNT(*) > 0;
DROP TABLE ims_grades;
