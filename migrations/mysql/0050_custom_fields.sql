-- ============================================================================
-- 0050_custom_fields.sql — Tools → Custom fields (MySQL twin; see the SQLite
-- file for what each column means). MEDIUMTEXT columns are read through
-- `types::long_opt`, like `posts.lexical`.
-- ============================================================================
ALTER TABLE posts ADD COLUMN `custom_fields` MEDIUMTEXT;

CREATE TABLE IF NOT EXISTS custom_field_groups (
  `id`          VARCHAR(191) PRIMARY KEY NOT NULL,
  `name`        VARCHAR(191) NOT NULL,
  `description` VARCHAR(500) NOT NULL DEFAULT '',
  `location`    VARCHAR(10) NOT NULL DEFAULT 'post',
  `tag`         VARCHAR(191) NOT NULL DEFAULT '',
  `fields`      MEDIUMTEXT NOT NULL,
  `active`      SMALLINT NOT NULL DEFAULT 1,
  `sort_order`  INT NOT NULL DEFAULT 0,
  `source`      VARCHAR(191) NOT NULL DEFAULT '',
  `created_at`  VARCHAR(30) NOT NULL,
  `updated_at`  VARCHAR(30) NOT NULL
);
