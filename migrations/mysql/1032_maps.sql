-- maps: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `maps` (
  `id` varchar(24) NOT NULL,
  `name` varchar(120) NOT NULL,
  `slug` varchar(120) NOT NULL,
  `status` varchar(10) NOT NULL DEFAULT 'active',
  `style` varchar(16) NOT NULL DEFAULT '',
  `height` int NOT NULL DEFAULT '420',
  `zoom` int NOT NULL DEFAULT '0',
  `center_lat` varchar(24) NOT NULL DEFAULT '',
  `center_lng` varchar(24) NOT NULL DEFAULT '',
  `source` varchar(16) NOT NULL DEFAULT 'places',
  `source_filter` varchar(120) NOT NULL DEFAULT '',
  `show_list` smallint NOT NULL DEFAULT '1',
  `search` smallint NOT NULL DEFAULT '0',
  `scroll_zoom` smallint NOT NULL DEFAULT '0',
  `pin_tint` varchar(16) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `slug` (`slug`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `map_places` (
  `id` varchar(24) NOT NULL,
  `map_id` varchar(24) NOT NULL,
  `title` varchar(160) NOT NULL,
  `latitude` varchar(24) NOT NULL DEFAULT '',
  `longitude` varchar(24) NOT NULL DEFAULT '',
  `address` varchar(300) NOT NULL DEFAULT '',
  `description` varchar(1000) NOT NULL DEFAULT '',
  `url` varchar(500) NOT NULL DEFAULT '',
  `phone` varchar(60) NOT NULL DEFAULT '',
  `image` varchar(500) NOT NULL DEFAULT '',
  `tint` varchar(16) NOT NULL DEFAULT '',
  `category` varchar(80) NOT NULL DEFAULT '',
  `sort_order` int NOT NULL DEFAULT '0',
  `created_at` varchar(32) NOT NULL,
  `updated_at` varchar(32) NOT NULL,
  `app` varchar(20) NOT NULL DEFAULT '',
  `item_id` varchar(24) NOT NULL DEFAULT '',
  PRIMARY KEY (`id`),
  KEY `map_places_map_idx` (`map_id`,`sort_order`),
  KEY `map_places_item_idx` (`app`,`item_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
