-- security: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE firewall_rules (
    id TEXT PRIMARY KEY NOT NULL,
    action TEXT(10) NOT NULL DEFAULT 'block',
    scope TEXT(10) NOT NULL DEFAULT 'admin',
    pattern TEXT(60) NOT NULL,
    note TEXT(200) NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    created_by TEXT(24),
    expires_at TEXT,
    hits INTEGER NOT NULL DEFAULT 0,
    last_hit_at TEXT
);
CREATE UNIQUE INDEX firewall_rules_scope_pattern
    ON firewall_rules (scope, pattern);
CREATE INDEX firewall_rules_expires ON firewall_rules (expires_at);
