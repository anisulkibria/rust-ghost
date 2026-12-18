-- Table consolidation step 2.10 (docs/table-consolidation.md).
--
-- Seven per-app category tables had the same shape and meaning, so they
-- become one shared `categories` table with an `app` column:
--   booking_categories -> app 'booking'      directory_categories -> 'directory'
--   job_categories     -> app 'jobs'         lms_categories       -> 'lms'
--   portfolio_categories -> app 'portfolio'  property_types       -> 'properties'
--   notice_categories  -> app 'notices' (the only app with `board_id`: a
--                         notice board's sections are unique per board)
-- Ids are kept, so every category_id / type_id still points at its row. No
-- foreign key pointed at these tables, so dropping them touches no other
-- row. A slug is unique per (app, board); other apps' board_id is ''.
-- Notice categories had no unique constraint, so a duplicate slug within a
-- board (if any) gets its id appended.
-- Demo content records a tool row as `table:id` in dummy_items; those are
-- rewritten to `categories:id` so removing an old demo batch still works.
CREATE TABLE categories (
    `id`          VARCHAR(24) PRIMARY KEY,
    `app`         VARCHAR(16) NOT NULL,
    `board_id`    VARCHAR(24) NOT NULL DEFAULT '',
    `name`        VARCHAR(120) NOT NULL,
    `slug`        VARCHAR(120) NOT NULL,
    `description` VARCHAR(600) NOT NULL DEFAULT '',
    `tint`        VARCHAR(20) NOT NULL DEFAULT 'blue',
    `image`       VARCHAR(500) NOT NULL DEFAULT '',
    `sort_order`  BIGINT NOT NULL DEFAULT 0,
    `created_at`  VARCHAR(32) NOT NULL,
    `updated_at`  VARCHAR(32) NOT NULL,
    UNIQUE KEY categories_app_board_slug (`app`, `board_id`, `slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'booking', '', name, slug, description, tint, '', sort_order, created_at, updated_at FROM booking_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'directory', '', name, slug, description, tint, image, sort_order, created_at, updated_at FROM directory_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'jobs', '', name, slug, description, tint, '', sort_order, created_at, updated_at FROM job_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'lms', '', name, slug, description, tint, image, sort_order, created_at, updated_at FROM lms_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'portfolio', '', name, slug, description, tint, '', sort_order, created_at, updated_at FROM portfolio_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'properties', '', name, slug, description, tint, image, sort_order, created_at, updated_at FROM property_types;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT n.id, 'notices', n.board_id, n.name, CASE WHEN EXISTS (SELECT 1 FROM notice_categories d WHERE d.board_id = n.board_id AND d.slug = n.slug AND d.id < n.id) THEN CONCAT(n.slug, '-', n.id) ELSE n.slug END, n.description, n.tint, '', n.sort_order, n.created_at, n.updated_at
    FROM notice_categories n;
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 20)) WHERE kind = 'tool_row' AND item_id LIKE 'booking_categories:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 22)) WHERE kind = 'tool_row' AND item_id LIKE 'directory_categories:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 16)) WHERE kind = 'tool_row' AND item_id LIKE 'job_categories:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 16)) WHERE kind = 'tool_row' AND item_id LIKE 'lms_categories:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 22)) WHERE kind = 'tool_row' AND item_id LIKE 'portfolio_categories:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 16)) WHERE kind = 'tool_row' AND item_id LIKE 'property_types:%';
UPDATE dummy_items SET item_id = CONCAT('categories:', SUBSTRING(item_id, 19)) WHERE kind = 'tool_row' AND item_id LIKE 'notice_categories:%';
DROP TABLE booking_categories;
DROP TABLE directory_categories;
DROP TABLE job_categories;
DROP TABLE lms_categories;
DROP TABLE portfolio_categories;
DROP TABLE property_types;
DROP TABLE notice_categories;
