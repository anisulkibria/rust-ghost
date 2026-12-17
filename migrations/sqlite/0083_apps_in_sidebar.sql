-- Each App's "Show in sidebar" switch, on its settings page (`crate::tools::APP_PINS`).
-- Off by default, like Members (0082).
INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'apps','booking_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','directories_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','ecom_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','events_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','forums_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','ims_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','jobs_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','lms_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','podcast_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','portfolio_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','properties_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','communities_in_sidebar','false','boolean',datetime('now'),datetime('now'));
