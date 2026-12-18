-- Table consolidation step 2.6 (docs/table-consolidation.md).
--
-- The institute's grade scale is configuration (a handful of rows edited
-- as one list on the IMS settings screen), so it moves from the
-- `ims_grades` table to one `site_settings` row, `ims_grade_scale`: a JSON
-- array of {letter, min_percent, point, remark}. No row (or an empty
-- array) still means "the default scale for this kind of institute". The
-- reader sorts highest first. Marks store scores, never grade ids, so
-- nothing pointed at the old rows.
INSERT INTO site_settings (`id`, `group`, `key`, `value`, `type`, `created_at`, `updated_at`)
SELECT LOWER(HEX(RANDOM_BYTES(12))), 'ims', 'ims_grade_scale',
       CAST(JSON_ARRAYAGG(JSON_OBJECT('letter', letter, 'min_percent', min_percent, 'point', point, 'remark', remark)) AS CHAR),
       'array', DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s')
FROM ims_grades
HAVING COUNT(*) > 0;
DROP TABLE ims_grades;
