-- security: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.
SET FOREIGN_KEY_CHECKS = 0;

CREATE TABLE `firewall_rules` (
  `id` varchar(24) NOT NULL,
  `action` varchar(10) NOT NULL DEFAULT 'block',
  `scope` varchar(10) NOT NULL DEFAULT 'admin',
  `pattern` varchar(60) NOT NULL,
  `note` varchar(200) NOT NULL DEFAULT '',
  `created_at` varchar(32) NOT NULL,
  `created_by` varchar(24) DEFAULT NULL,
  `expires_at` varchar(32) DEFAULT NULL,
  `hits` int NOT NULL DEFAULT '0',
  `last_hit_at` varchar(32) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `firewall_rules_scope_pattern` (`scope`,`pattern`),
  KEY `firewall_rules_expires` (`expires_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

SET FOREIGN_KEY_CHECKS = 1;
