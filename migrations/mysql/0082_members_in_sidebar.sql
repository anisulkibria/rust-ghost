-- Settings → Membership → "Show Members in the sidebar". See the SQLite twin.
INSERT IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(RANDOM_BYTES(12))),'members','members_in_sidebar','false','boolean',UTC_TIMESTAMP(),UTC_TIMESTAMP());
