-- The Institute app's notices move to Tools → Notice board, and ims_notices
-- is dropped (see the SQLite twin for where each notice goes).

UPDATE ims_notices SET audience = 'public' WHERE audience NOT IN ('students', 'staff');
UPDATE ims_notices SET category = 'general' WHERE category NOT IN ('general', 'admission', 'exam', 'academic', 'holiday', 'event');

CREATE TEMPORARY TABLE ims_audience_board (
  audience VARCHAR(16), path VARCHAR(80), name VARCHAR(120), visible INTEGER, label VARCHAR(160), sort_order INTEGER
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT INTO ims_audience_board VALUES
  ('public',   'notices',         'Notices',         1, '',                     0),
  ('students', 'student-notices', 'Student notices', 0, 'Students & guardians', 90),
  ('staff',    'staff-notices',   'Staff notices',   0, 'Staff',                91);

CREATE TEMPORARY TABLE ims_category_map (
  category VARCHAR(16), name VARCHAR(120), slug VARCHAR(120), tint VARCHAR(16), sort_order INTEGER
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT INTO ims_category_map VALUES
  ('general',   'General',         'general',       'slate',  0),
  ('admission', 'Admissions',      'admissions',    'blue',   1),
  ('exam',      'Exams & results', 'exams-results', 'purple', 2),
  ('academic',  'Academic',        'academic',      'teal',   3),
  ('holiday',   'Holidays',        'holidays',      'green',  4),
  ('event',     'Events',          'events',        'amber',  5);

-- the boards
INSERT INTO notice_boards (id, name, path, intro, visible, archive, show_counts, per_page, new_days, deadline, sort_order, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), a.name, a.path, '', a.visible, 1, 0, 20, 7, 'valid', a.sort_order,
       DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s')
FROM ims_audience_board a
WHERE EXISTS (SELECT 1 FROM ims_notices n WHERE n.audience = a.audience)
  AND NOT EXISTS (SELECT 1 FROM notice_boards b WHERE b.path = a.path);

-- the categories each board needs
INSERT INTO notice_categories (id, board_id, name, slug, description, tint, sort_order, created_at, updated_at)
SELECT lower(hex(RANDOM_BYTES(12))), b.id, m.name, m.slug, '', m.tint, m.sort_order,
       DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s'), DATE_FORMAT(UTC_TIMESTAMP(), '%Y-%m-%d %H:%i:%s')
FROM (SELECT DISTINCT audience, category FROM ims_notices) u
JOIN ims_audience_board a ON a.audience = u.audience
JOIN notice_boards b ON b.path = a.path
JOIN ims_category_map m ON m.category = u.category
WHERE NOT EXISTS (SELECT 1 FROM notice_categories c WHERE c.board_id = b.id AND c.slug = m.slug);

-- the notices
INSERT INTO notices (id, title, slug, board_id, summary, body, category_id, reference, issued_by, audience, priority, pinned, status, published_at, expires_on, views, created_at, updated_at)
SELECT n.id, n.title,
       CASE WHEN EXISTS (SELECT 1 FROM notices x WHERE x.slug = n.slug) THEN CONCAT(n.slug, '-', SUBSTRING(n.id, 1, 6)) ELSE n.slug END,
       b.id, n.summary, n.body, COALESCE(c.id, ''), '', '', a.label, 'normal', n.pinned, n.status,
       COALESCE(n.published_at, ''), '', 0, n.created_at, n.updated_at
FROM ims_notices n
JOIN ims_audience_board a ON a.audience = n.audience
JOIN notice_boards b ON b.path = a.path
JOIN ims_category_map m ON m.category = n.category
LEFT JOIN notice_categories c ON c.board_id = b.id AND c.slug = m.slug
WHERE NOT EXISTS (SELECT 1 FROM notices y WHERE y.id = n.id);

-- an attachment link becomes the notice's file, its type read from the address
INSERT INTO notice_files (id, notice_id, name, ext, family, size, path, url, downloads, sort_order, created_at)
SELECT lower(hex(RANDOM_BYTES(12))), n.id, 'Attachment',
       CASE WHEN n.u LIKE '%.pdf' THEN 'pdf' WHEN n.u LIKE '%.docx' THEN 'docx' WHEN n.u LIKE '%.doc' THEN 'doc'
            WHEN n.u LIKE '%.xlsx' THEN 'xlsx' WHEN n.u LIKE '%.xls' THEN 'xls' WHEN n.u LIKE '%.csv' THEN 'csv'
            WHEN n.u LIKE '%.pptx' THEN 'pptx' WHEN n.u LIKE '%.ppt' THEN 'ppt'
            WHEN n.u LIKE '%.jpg' THEN 'jpg' WHEN n.u LIKE '%.jpeg' THEN 'jpeg' WHEN n.u LIKE '%.png' THEN 'png'
            WHEN n.u LIKE '%.zip' THEN 'zip' WHEN n.u LIKE '%.txt' THEN 'txt' ELSE '' END,
       CASE WHEN n.u LIKE '%.pdf' THEN 'pdf' WHEN n.u LIKE '%.doc' OR n.u LIKE '%.docx' THEN 'doc'
            WHEN n.u LIKE '%.xls' OR n.u LIKE '%.xlsx' OR n.u LIKE '%.csv' THEN 'sheet'
            WHEN n.u LIKE '%.ppt' OR n.u LIKE '%.pptx' THEN 'slides'
            WHEN n.u LIKE '%.jpg' OR n.u LIKE '%.jpeg' OR n.u LIKE '%.png' THEN 'image'
            WHEN n.u LIKE '%.zip' THEN 'archive' WHEN n.u LIKE '%.txt' THEN 'text' ELSE 'file' END,
       0, '', n.attachment, 0, 0, n.created_at
FROM (SELECT id, attachment, created_at, LOWER(attachment) AS u FROM ims_notices WHERE attachment <> '') n
WHERE EXISTS (SELECT 1 FROM notices x WHERE x.id = n.id)
  AND NOT EXISTS (SELECT 1 FROM notice_files y WHERE y.notice_id = n.id);

DROP TEMPORARY TABLE ims_audience_board;
DROP TEMPORARY TABLE ims_category_map;
DROP TABLE ims_notices;
