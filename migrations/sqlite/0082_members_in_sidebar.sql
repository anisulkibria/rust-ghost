-- Settings → Membership → "Show Members in the sidebar". Off by default: the
-- members list is reached from Membership settings and Team & People; the
-- Owner can also put it in the admin's sidebar.
INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'members','members_in_sidebar','false','boolean',datetime('now'),datetime('now'));
